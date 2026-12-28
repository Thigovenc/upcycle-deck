let audio: AudioContext | undefined;

/** Three rising notes. Made on the spot, so there is no sound file to load. */
export function chime(): void {
  try {
    audio ??= new AudioContext();
    // Browsers keep it silent until the page is touched; the app does not.
    void audio.resume();
    const start = audio.currentTime + 0.05;
    [523.25, 659.25, 783.99].forEach((pitch, i) => {
      const at = start + i * 0.22;
      const note = audio!.createOscillator();
      const volume = audio!.createGain();
      note.frequency.value = pitch;
      volume.gain.setValueAtTime(0, at);
      volume.gain.linearRampToValueAtTime(0.3, at + 0.02);
      volume.gain.exponentialRampToValueAtTime(0.001, at + 0.7);
      note.connect(volume).connect(audio!.destination);
      note.start(at);
      note.stop(at + 0.75);
    });
  } catch {
    // No sound on this device; the message on the screen is enough.
  }
}
