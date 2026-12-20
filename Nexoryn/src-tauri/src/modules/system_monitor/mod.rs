pub mod temperature;
use super::hub::Hub;
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager};
use windows::Win32::{
    Foundation::FILETIME,
    NetworkManagement::IpHelper::*,
    System::{
        SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX},
        Threading::GetSystemTimes,
    },
};

fn speed(rate: f64) -> String {
    if rate >= 1048576. {
        format!("{:.1} MB/s", rate / 1048576.)
    } else {
        format!("{:.0} KB/s", rate / 1024.)
    }
}
fn gb(bytes: u64) -> String {
    format!("{:.2}", bytes as f64 / 1073741824.)
}
pub mod gpu;
pub mod runtime;
static LATEST: std::sync::Mutex<Value> = std::sync::Mutex::new(Value::Null);
#[tauri::command]
pub fn latest() -> Value {
    LATEST.lock().map(|v| v.clone()).unwrap_or(Value::Null)
}
pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        let _ = runtime::WORKER.set(std::thread::current());
        runtime::run(app)
    });
}

#[derive(Default)]
pub struct Monitor {
    at: Option<Instant>,
    cpu: (u64, u64),
    bytes: HashMap<u64, (u64, u64)>,
}
fn ticks(t: FILETIME) -> u64 {
    ((t.dwHighDateTime as u64) << 32) + t.dwLowDateTime as u64
}
impl Monitor {
    pub fn sample(&mut self, [show_cpu, show_ram, show_net]: [bool; 3]) -> Value {
        let now = Instant::now();
        let sec = self
            .at
            .replace(now)
            .map(|t| (now - t).as_secs_f64())
            .unwrap_or(1.)
            .max(0.01);
        let (mut idle, mut kernel, mut user) = Default::default();
        let mut mem = MEMORYSTATUSEX {
            dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        let mut table = std::ptr::null_mut();
        let (mut down, mut up) = (0, 0);
        let mut cpu = None;
        let mut net_ok = false;
        let mut connection = "offline";
        if !show_net {
            self.bytes.clear();
        }
        if !show_cpu {
            self.cpu = (0, 0);
        }
        unsafe {
            if show_cpu
                && GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)).is_ok()
            {
                let total = ticks(kernel) + ticks(user);
                let diff = total.saturating_sub(self.cpu.0);
                if self.cpu.0 > 0 && diff > 0 {
                    cpu = Some(
                        diff.saturating_sub(ticks(idle).saturating_sub(self.cpu.1)) * 100 / diff,
                    )
                }
                self.cpu = (total, ticks(idle));
            }
            if show_ram {
                let _ = GlobalMemoryStatusEx(&mut mem);
            }
            if show_net && GetIfTable2(&mut table).is_ok() && !table.is_null() {
                net_ok = true;
                let count = (*table).NumEntries as usize;
                let rows = std::slice::from_raw_parts(
                    std::ptr::addr_of!((*table).Table).cast::<MIB_IF_ROW2>(),
                    count,
                );
                let mut active = HashMap::new();
                // Only count active hardware interfaces to avoid duplicate virtual/VPN traffic.
                for row in rows {
                    if row.OperStatus.0 != 1
                        || row.Type == 24
                        || row.InterfaceAndOperStatusFlags._bitfield & 1 == 0
                    {
                        continue;
                    }
                    if row.Type == 71 {
                        connection = "wifi"
                    } else if row.Type == 6 && connection == "offline" {
                        connection = "ethernet"
                    }
                    let id = row.InterfaceIndex as u64;
                    if let Some((rx, tx)) = self.bytes.get(&id) {
                        down += row.InOctets.saturating_sub(*rx);
                        up += row.OutOctets.saturating_sub(*tx)
                    }
                    active.insert(id, (row.InOctets, row.OutOctets));
                }
                self.bytes = active;
                FreeMibTable(table.cast());
            }
        }
        // Round before comparison so hidden fields and sub-display changes emit nothing.
        let mut out = json!({});
        if show_cpu {
            out["cpu"] = json!(cpu);
        }
        if show_ram {
            out["ram"] = if mem.ullTotalPhys > 0 {
                json!({"percent":mem.dwMemoryLoad,"used":gb(mem.ullTotalPhys.saturating_sub(mem.ullAvailPhys)),"available":gb(mem.ullAvailPhys),"total":gb(mem.ullTotalPhys)})
            } else {
                Value::Null
            };
        }
        if show_net {
            out["connection"] = json!(connection);
            out["down"] = json!(net_ok.then(|| speed(down as f64 / sec)));
            out["up"] = json!(net_ok.then(|| speed(up as f64 / sec)));
        }
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn display_precision_and_disabled_fields() {
        assert_eq!(speed(2048.), "2 KB/s");
        assert_eq!(speed(1572864.), "1.5 MB/s");
        assert_eq!(Monitor::default().sample([false, false, false]), json!({}));
    }
    #[test]
    fn windows_sample() {
        let mut mon = Monitor::default();
        mon.sample([true; 3]);
        std::thread::sleep(Duration::from_millis(250));
        let s = mon.sample([true; 3]);
        assert!(s["cpu"].as_u64().is_some_and(|v| v <= 100));
        assert!(s["ram"]["percent"].as_u64().is_some_and(|v| v <= 100));
        let gb = |field: &str| s["ram"][field].as_str().unwrap().parse::<f64>().unwrap();
        assert!((gb("used") + gb("available") - gb("total")).abs() < 0.011);
        assert!(s["down"].is_string());
    }
}
