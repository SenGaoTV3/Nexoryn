use serde_json::{json, Value};
use std::{collections::HashMap, sync::OnceLock};
use windows::{
    core::{w, PCWSTR},
    Win32::{Graphics::Dxgi::*, System::Performance::*},
};

struct Adapter {
    name: String,
    key: String,
    bytes: usize,
}
fn list() -> &'static [Adapter] {
    static ADAPTERS: OnceLock<Vec<Adapter>> = OnceLock::new();
    ADAPTERS.get_or_init(|| unsafe {
        let mut out = vec![];
        if let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory1>() {
            for i in 0..16 {
                let Ok(a) = factory.EnumAdapters1(i) else {
                    break;
                };
                let Ok(d) = a.GetDesc1() else { continue };
                if d.Flags & 2 != 0 {
                    continue;
                }
                let name = String::from_utf16_lossy(&d.Description)
                    .trim_end_matches('\0')
                    .to_owned();
                let key = format!(
                    "luid_0x{:08x}_0x{:08x}_",
                    d.AdapterLuid.HighPart, d.AdapterLuid.LowPart
                );
                out.push(Adapter {
                    name,
                    key,
                    bytes: d.DedicatedVideoMemory,
                });
            }
        }
        out.sort_by_key(|d| d.bytes);
        out
    })
}
#[tauri::command]
pub async fn adapters() -> Vec<String> {
    tauri::async_runtime::spawn_blocking(|| list().iter().map(|d| d.name.clone()).collect())
        .await
        .unwrap_or_default()
}
pub struct Gpu {
    q: PDH_HQUERY,
    engines: PDH_HCOUNTER,
    ram: PDH_HCOUNTER,
}
impl Drop for Gpu {
    fn drop(&mut self) {
        unsafe {
            PdhCloseQuery(self.q);
        }
    }
}
fn values(c: PDH_HCOUNTER, key: &str, mut accept: impl FnMut(String, f64)) {
    unsafe {
        let (mut bytes, mut count) = (0, 0);
        if c.0.is_null()
            || PdhGetFormattedCounterArrayW(c, PDH_FMT_DOUBLE, &mut bytes, &mut count, None)
                != PDH_MORE_DATA
            || bytes == 0
            || bytes > 8_388_608
        {
            return;
        }
        let mut buf = vec![
            PDH_FMT_COUNTERVALUE_ITEM_W::default();
            (bytes as usize)
                .div_ceil(std::mem::size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>())
        ];
        if PdhGetFormattedCounterArrayW(
            c,
            PDH_FMT_DOUBLE,
            &mut bytes,
            &mut count,
            Some(buf.as_mut_ptr()),
        ) != 0
        {
            return;
        }
        for v in buf.iter().take(count as usize) {
            if v.FmtValue.CStatus > 1 || v.szName.is_null() {
                continue;
            }
            if let Ok(mut s) = v.szName.to_string() {
                s.make_ascii_lowercase();
                if let Some((_, id)) = s.split_once(key) {
                    accept(id.to_string(), v.FmtValue.Anonymous.doubleValue)
                }
            }
        }
    }
}
impl Gpu {
    pub fn new() -> Option<Self> {
        unsafe {
            let mut q = PDH_HQUERY::default();
            if PdhOpenQueryW(PCWSTR::null(), 0, &mut q) != 0 {
                return None;
            }
            let mut gpu = Self {
                q,
                engines: Default::default(),
                ram: Default::default(),
            };
            if PdhAddEnglishCounterW(
                q,
                w!("\\GPU Engine(*)\\Utilization Percentage"),
                0,
                &mut gpu.engines,
            ) != 0
            {
                return None;
            }
            PdhAddEnglishCounterW(
                q,
                w!("\\GPU Adapter Memory(*)\\Dedicated Usage"),
                0,
                &mut gpu.ram,
            );
            Some(gpu)
        }
    }
    pub fn sample(&self, index: u8) -> Option<Value> {
        let a = list().get(index as usize)?;
        if unsafe { PdhCollectQueryData(self.q) } != 0 {
            return None;
        }
        let mut engines = HashMap::<String, f64>::new();
        let mut ram = None;
        values(self.engines, &a.key, |k, n| {
            *engines.entry(k).or_default() += n
        });
        values(self.ram, &a.key, |_, n| {
            ram = Some((n / 1048576.).round() as u64)
        });
        let load = engines
            .into_values()
            .reduce(f64::max)
            .map(|n| n.round().clamp(0., 100.) as u8);
        Some(json!({"name":a.name,"load":load,"used":ram,"total":a.bytes/1048576}))
    }
}
#[cfg(test)]
mod tests {
    #[test]
    #[ignore = "Windows GPU counters"]
    fn device() {
        let gpu = super::Gpu::new().unwrap();
        gpu.sample(0);
        std::thread::sleep(std::time::Duration::from_millis(500));
        let s = gpu.sample(0).unwrap();
        println!("{s}");
        assert!(s["load"].as_u64().is_some_and(|v| v <= 100));
    }
}
