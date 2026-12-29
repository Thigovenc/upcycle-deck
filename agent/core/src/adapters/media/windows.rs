//! Any player that shows up next to the volume in Windows, and the volume of the default output.

use anyhow::{Context, ensure};
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session, GlobalSystemMediaTransportControlsSessionManager as Sessions,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
use windows::Storage::Streams::DataReader;
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{IMMDeviceEnumerator, MMDeviceEnumerator, eMultimedia, eRender};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, CoIncrementMTAUsage};
use windows::core::Result;

use super::LARGEST_COVER;
use crate::domain::media::{MediaCommand, MediaState, Track, Volume};
use crate::ports::MediaControl;

pub struct WindowsMedia {
    sessions: Option<Sessions>,
}

impl WindowsMedia {
    pub fn new() -> Self {
        // Lets every thread of the agent use COM, for as long as it runs.
        // SAFETY: takes no input, and the result is only needed to undo it.
        if let Err(err) = unsafe { CoIncrementMTAUsage() } {
            tracing::warn!(%err, "media and volume may not work");
        }
        Self { sessions: None }
    }

    /// The player Windows considers the current one.
    fn session(&mut self) -> Result<Session> {
        if self.sessions.is_none() {
            self.sessions = Some(Sessions::RequestAsync()?.join()?);
        }
        self.sessions.as_ref().unwrap().GetCurrentSession()
    }
}

impl Default for WindowsMedia {
    fn default() -> Self {
        Self::new()
    }
}

fn track(session: &Session) -> Result<Track> {
    let info = session.GetPlaybackInfo()?;
    let controls = info.Controls()?;
    let about = session.TryGetMediaPropertiesAsync()?.join()?;
    Ok(Track {
        title: about.Title()?.to_string(),
        artist: about.Artist()?.to_string(),
        playing: info.PlaybackStatus()? == Status::Playing,
        can_next: controls.IsNextEnabled()?,
        can_previous: controls.IsPreviousEnabled()?,
        cover: None,
    })
}

fn picture(session: &Session) -> Result<Vec<u8>> {
    let about = session.TryGetMediaPropertiesAsync()?.join()?;
    let stream = about.Thumbnail()?.OpenReadAsync()?.join()?;
    let size = stream.Size()?.min(LARGEST_COVER + 1) as u32;
    let reader = DataReader::CreateDataReader(&stream.GetInputStreamAt(0)?)?;
    let loaded = reader.LoadAsync(size)?.join()?;
    let mut bytes = vec![0; loaded as usize];
    reader.ReadBytes(&mut bytes)?;
    Ok(bytes)
}

/// Asked for every time, because the output changes when headphones are plugged in.
fn output() -> Result<IAudioEndpointVolume> {
    // SAFETY: plain COM calls; the `windows` crate checks and owns what they return.
    unsafe {
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        devices
            .GetDefaultAudioEndpoint(eRender, eMultimedia)?
            .Activate(CLSCTX_ALL, None)
    }
}

fn volume() -> Result<Volume> {
    let output = output()?;
    // SAFETY: as in `output`.
    unsafe {
        Ok(Volume {
            level: (output.GetMasterVolumeLevelScalar()? * 100.0).round() as u8,
            muted: output.GetMute()?.as_bool(),
        })
    }
}

impl MediaControl for WindowsMedia {
    fn read(&mut self) -> MediaState {
        MediaState {
            // An error here usually means that no player is open.
            track: self.session().and_then(|s| track(&s)).ok(),
            volume: volume().ok(),
        }
    }

    fn cover(&mut self) -> Option<Vec<u8>> {
        let bytes = self.session().and_then(|s| picture(&s)).ok()?;
        (bytes.len() as u64 <= LARGEST_COVER).then_some(bytes)
    }

    fn command(&mut self, command: MediaCommand) -> anyhow::Result<()> {
        let session = self.session().context("nothing is playing")?;
        let done = match command {
            MediaCommand::Toggle => session.TryTogglePlayPauseAsync()?,
            MediaCommand::Next => session.TrySkipNextAsync()?,
            MediaCommand::Previous => session.TrySkipPreviousAsync()?,
        };
        ensure!(done.join()?, "the player refused");
        Ok(())
    }

    fn set_volume(&mut self, level: u8) -> anyhow::Result<()> {
        // SAFETY: as in `output`; a null context is allowed.
        unsafe { output()?.SetMasterVolumeLevelScalar(f32::from(level) / 100.0, std::ptr::null())? };
        Ok(())
    }

    fn set_muted(&mut self, muted: bool) -> anyhow::Result<()> {
        // SAFETY: as in `output`; a null context is allowed.
        unsafe { output()?.SetMute(muted, std::ptr::null())? };
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Computers without sound or a player are fine too, so this only checks that reading works.
    #[test]
    fn reads_this_computer() {
        let state = WindowsMedia::new().read();
        assert!(state.volume.is_none_or(|v| v.level <= 100));
    }
}
