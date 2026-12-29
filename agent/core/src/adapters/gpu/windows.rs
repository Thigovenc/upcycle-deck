//! The readings the Task Manager shows, for cards of any brand and without administrator rights.

use std::time::Duration;

use anyhow::{Context, ensure};
use windows::Wdk::Graphics::Direct3D::{
    D3DKMT_ADAPTER_PERFDATA, D3DKMT_CLOSEADAPTER, D3DKMT_OPENADAPTERFROMLUID, D3DKMT_QUERYADAPTERINFO,
    D3DKMTCloseAdapter, D3DKMTOpenAdapterFromLuid, D3DKMTQueryAdapterInfo, KMTQAITYPE_ADAPTERPERFDATA,
};
use windows::Win32::Foundation::LUID;
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, DXGI_ADAPTER_DESC1, DXGI_ADAPTER_FLAG_SOFTWARE, IDXGIFactory1,
};
use windows::Win32::System::Performance::{
    PDH_CSTATUS_NEW_DATA, PDH_CSTATUS_VALID_DATA, PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE, PDH_HCOUNTER,
    PDH_HQUERY, PDH_MORE_DATA, PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW,
    PdhOpenQueryW,
};
use windows::core::{PCWSTR, w};

use crate::domain::stats::{Gpu, GpuSnapshot, busiest_engine};
use crate::ports::StatsSource;

/// Cards with less memory of their own use the computer's.
const INTEGRATED: usize = 512 * 1024 * 1024;

#[derive(Default)]
pub struct WindowsGpu {
    card: Option<Card>,
}

struct Card {
    name: String,
    luid: LUID,
    /// How the counters call it.
    id: String,
    integrated: bool,
    memory: u64,
    counters: Counters,
}

impl StatsSource for WindowsGpu {
    type Reading = GpuSnapshot;

    fn sample(&mut self) -> anyhow::Result<GpuSnapshot> {
        if self.card.is_none() {
            self.card = Card::find()?;
        }
        let Some(card) = &self.card else {
            return Ok(GpuSnapshot { gpu: None });
        };
        let reading = card.read();
        if reading.is_err() {
            // The driver may have restarted, and then the card has another id.
            self.card = None;
        }
        Ok(GpuSnapshot { gpu: Some(reading?) })
    }
}

impl Card {
    fn find() -> anyhow::Result<Option<Self>> {
        // SAFETY: takes no input.
        let factory: IDXGIFactory1 = unsafe { CreateDXGIFactory1() }.context("could not list the graphics cards")?;
        let mut best: Option<DXGI_ADAPTER_DESC1> = None;
        // SAFETY: the factory is valid, and the list ends with an error.
        for desc in (0..).map_while(|i| unsafe { factory.EnumAdapters1(i).and_then(|a| a.GetDesc1()) }.ok()) {
            let software = desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0;
            if !software && best.is_none_or(|b| desc.DedicatedVideoMemory > b.DedicatedVideoMemory) {
                best = Some(desc);
            }
        }
        let Some(desc) = best else { return Ok(None) };
        let luid = desc.AdapterLuid;
        let integrated = desc.DedicatedVideoMemory < INTEGRATED;
        let shared = if integrated { desc.SharedSystemMemory } else { 0 };
        let name = String::from_utf16_lossy(&desc.Description);
        Ok(Some(Self {
            name: name.trim_end_matches('\0').trim().to_string(),
            luid,
            id: format!("luid_0x{:08x}_0x{:08x}_", luid.HighPart, luid.LowPart),
            integrated,
            memory: (desc.DedicatedVideoMemory + shared) as u64,
            counters: Counters::open()?,
        }))
    }

    fn read(&self) -> anyhow::Result<Gpu> {
        let temperature = self.temperature()?;
        self.counters.collect()?;
        let mine = |counter| -> anyhow::Result<Vec<(String, f64)>> {
            let mut values = self.counters.values(counter)?;
            values.retain(|(name, _)| name.contains(&self.id));
            Ok(values)
        };
        let bytes = |counter| anyhow::Ok(mine(counter)?.iter().map(|(_, value)| *value).sum::<f64>() as u64);
        let shared = if self.integrated {
            bytes(self.counters.shared)?
        } else {
            0
        };
        Ok(Gpu {
            name: self.name.clone(),
            usage: busiest_engine(&mine(self.counters.engines)?),
            memory_used: bytes(self.counters.dedicated)? + shared,
            memory_total: self.memory,
            temperature,
        })
    }

    /// `None` when the driver doesn't tell.
    fn temperature(&self) -> anyhow::Result<Option<f32>> {
        let mut open = D3DKMT_OPENADAPTERFROMLUID {
            AdapterLuid: self.luid,
            hAdapter: 0,
        };
        // SAFETY: the structures live through each call and their sizes are the real ones.
        unsafe {
            D3DKMTOpenAdapterFromLuid(&mut open)
                .ok()
                .context("the graphics card is gone")?;
            let mut data = D3DKMT_ADAPTER_PERFDATA::default();
            let mut query = D3DKMT_QUERYADAPTERINFO {
                hAdapter: open.hAdapter,
                Type: KMTQAITYPE_ADAPTERPERFDATA,
                pPrivateDriverData: (&raw mut data).cast(),
                PrivateDriverDataSize: size_of_val(&data) as u32,
            };
            let answer = D3DKMTQueryAdapterInfo(&mut query);
            let _ = D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER {
                hAdapter: open.hAdapter,
            });
            // It comes in tenths of a degree.
            Ok((answer.is_ok() && data.Temperature > 0).then_some(data.Temperature as f32 / 10.0))
        }
    }
}

struct Counters {
    query: PDH_HQUERY,
    engines: PDH_HCOUNTER,
    dedicated: PDH_HCOUNTER,
    shared: PDH_HCOUNTER,
}

// SAFETY: these handles may be used from any thread, one at a time, and `sample` takes `&mut self`.
unsafe impl Send for Counters {}

impl Counters {
    fn open() -> anyhow::Result<Self> {
        let mut counters = Self {
            query: PDH_HQUERY::default(),
            engines: PDH_HCOUNTER::default(),
            dedicated: PDH_HCOUNTER::default(),
            shared: PDH_HCOUNTER::default(),
        };
        // SAFETY: every pointer is to a field that outlives the call. Dropping `counters` closes the query.
        unsafe {
            check(PdhOpenQueryW(PCWSTR::null(), 0, &mut counters.query))?;
            for (path, counter) in [
                (w!(r"\GPU Engine(*)\Utilization Percentage"), &mut counters.engines),
                (w!(r"\GPU Adapter Memory(*)\Dedicated Usage"), &mut counters.dedicated),
                (w!(r"\GPU Adapter Memory(*)\Shared Usage"), &mut counters.shared),
            ] {
                check(PdhAddEnglishCounterW(counters.query, path, 0, counter))?;
            }
        }
        // Usage is measured between two readings, so take the first one now.
        counters.collect()?;
        std::thread::sleep(Duration::from_millis(250));
        Ok(counters)
    }

    fn collect(&self) -> anyhow::Result<()> {
        // SAFETY: the query is open until it is dropped.
        check(unsafe { PdhCollectQueryData(self.query) })
    }

    /// The value of each instance, with its name in lowercase.
    fn values(&self, counter: PDH_HCOUNTER) -> anyhow::Result<Vec<(String, f64)>> {
        let (mut bytes, mut count) = (0, 0);
        // SAFETY: the first call only asks for the size. The second writes into a buffer at least that
        // large, and the names it points at are inside the same buffer, which outlives the loop.
        unsafe {
            let status = PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut bytes, &mut count, None);
            if status != PDH_MORE_DATA {
                check(status)?;
                return Ok(Vec::new());
            }
            let room = bytes as usize / size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>() + 1;
            let mut items = vec![PDH_FMT_COUNTERVALUE_ITEM_W::default(); room];
            let buffer = Some(items.as_mut_ptr());
            check(PdhGetFormattedCounterArrayW(
                counter,
                PDH_FMT_DOUBLE,
                &mut bytes,
                &mut count,
                buffer,
            ))?;
            // A program that has just started has no value yet.
            let known = |status| status == PDH_CSTATUS_VALID_DATA || status == PDH_CSTATUS_NEW_DATA;
            let items = items.iter().take(count as usize);
            Ok(items
                .filter(|item| known(item.FmtValue.CStatus))
                .map(|item| {
                    let name = item.szName.to_string().unwrap_or_default().to_lowercase();
                    (name, item.FmtValue.Anonymous.doubleValue)
                })
                .collect())
        }
    }
}

impl Drop for Counters {
    fn drop(&mut self) {
        // SAFETY: nothing uses the query after this.
        unsafe { PdhCloseQuery(self.query) };
    }
}

fn check(status: u32) -> anyhow::Result<()> {
    ensure!(status == 0, "the performance counters answered {status:#x}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_this_computer() {
        // A virtual machine may have no card.
        if let Some(gpu) = WindowsGpu::default().sample().unwrap().gpu {
            assert!(!gpu.name.is_empty() && gpu.memory_total > 0);
            assert!((0.0..=100.0).contains(&gpu.usage));
            assert!(gpu.temperature.is_none_or(|t| (1.0..130.0).contains(&t)));
        }
    }
}
