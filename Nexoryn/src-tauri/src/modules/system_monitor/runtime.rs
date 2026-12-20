use super::*;
use crate::modules::{audio::events::Endpoint, hub};
use std::sync::atomic::{AtomicBool, Ordering};
use windows::Win32::{
    Foundation::RECT,
    Graphics::Gdi::*,
    System::{Com::*, Power::*, SystemInformation::GetTickCount64, Threading::*},
    UI::WindowsAndMessaging::*,
};

pub static UNFOLDED: AtomicBool = AtomicBool::new(false);
pub static PLAYING: AtomicBool = AtomicBool::new(false);
pub static SPECTRUM: AtomicBool = AtomicBool::new(true);
pub struct Plan {
    pub wall_media: bool,
    pub wall_flags: [bool; 3],
    pub visible: bool,
    pub flags: [bool; 3],
    pub desktop: bool,
    pub control: bool,
    pub gpu: Option<u8>,
    pub storage: bool,
    pub uptime: bool,
    pub profile: String,
    pub auto_game: bool,
    pub games: String,
    pub battery: String,
    pub media: bool,
    pub active: String,
}
fn foreground(games: &str) -> (bool, bool) {
    unsafe {
        let h = GetForegroundWindow();
        if h.is_invalid() || h == GetShellWindow() || h == GetDesktopWindow() {
            return (false, false);
        }
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        if pid == std::process::id() {
            return (false, false);
        }
        let mut class = [0u16; 64];
        let n = GetClassNameW(h, &mut class);
        if matches!(
            String::from_utf16_lossy(&class[..n as usize]).as_str(),
            "WorkerW" | "Progman" | "Shell_TrayWnd"
        ) {
            return (false, false);
        }
        let mut r = RECT::default();
        let mut monitor = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let full = GetWindowRect(h, &mut r).is_ok()
            && GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut monitor)
                .as_bool()
            && r == monitor.rcMonitor;
        if !games.is_empty() {
            if let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
                let mut name = [0u16; 1024];
                let mut n = name.len() as u32;
                let ok = QueryFullProcessImageNameW(
                    p,
                    PROCESS_NAME_WIN32,
                    windows::core::PWSTR(name.as_mut_ptr()),
                    &mut n,
                );
                let _ = windows::Win32::Foundation::CloseHandle(p);
                if ok.is_ok() {
                    let name = String::from_utf16_lossy(&name[..n as usize]);
                    let exe = name.rsplit('\\').next().unwrap_or("");
                    return (
                        full,
                        games.split(',').any(|v| v.trim().eq_ignore_ascii_case(exe)),
                    );
                }
            }
        }
        (full, false)
    }
}
fn disk() -> Option<u64> {
    let (mut bytes, mut free) = (0u64, 0u64);
    unsafe {
        windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(
            windows::core::w!("D:\\"),
            None,
            Some(&mut bytes),
            Some(&mut free),
        )
        .ok()?
    };
    (bytes > 0).then(|| 100 * (bytes - free) / bytes)
}
pub fn run(app: AppHandle) {
    let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
    let mut endpoint = None;
    let mut bind = Instant::now();
    let mut last_peak = 0;
    let mut monitor = Monitor::default();
    let mut gpu = None;
    let mut previous = Value::Null;
    let mut next = Instant::now();
    let mut perf = String::new();
    let mut status = Value::Null;
    let mut guard = Instant::now();
    let mut pulse = false;
    let mut wall_peak = false;
    let mut strip_peak = false;
    let mut last_strip = Value::Null;
    while let Some(state) = app.try_state::<Hub>() {
        if guard <= Instant::now() {
            guard = Instant::now() + Duration::from_millis(1500);
            if app.state::<super::super::taskbar::Taskbar>().finished() {
                hub::dispatch(&app, hub::Action::GuardEnded)
            }
        }
        if WAKE.swap(false, Ordering::Relaxed) || Instant::now() >= next {
            let Some(p) = state.plan() else { break };
            let mut power = SYSTEM_POWER_STATUS::default();
            let ok = unsafe { GetSystemPowerStatus(&mut power) }.is_ok();
            let ac = !ok || power.ACLineStatus != 0;
            let battery =
                (ok && power.BatteryLifePercent <= 100).then_some(power.BatteryLifePercent);
            let (full, game) = if p.auto_game {
                foreground(&p.games)
            } else {
                (false, false)
            };
            let effective = super::super::theme::effective(
                &p.profile,
                p.auto_game,
                &p.battery,
                full || game,
                ac,
                battery,
            );
            if effective != perf || effective != p.active {
                perf = effective.clone();
                hub::dispatch(&app, hub::Action::Runtime(perf.clone()));
            }
            let balanced = perf == "balanced";
            strip_peak = p.visible && p.media && balanced;
            wall_peak = p.wall_media && balanced;
            pulse = strip_peak || wall_peak;
            SPECTRUM.store(balanced, Ordering::Relaxed);
            let cadence = match perf.as_str() {
                "balanced" => 1500,
                "performance" => 3000,
                "gaming" => 5500,
                _ => 4500,
            };
            next = Instant::now() + Duration::from_millis(cadence);
            if !p.visible && !p.control {
                monitor = Monitor::default();
                gpu = None;
                previous = Value::Null;
                endpoint = None;
            } else {
                if com && Instant::now() >= bind {
                    if endpoint.as_ref().is_none_or(|v: &Endpoint| !v.current()) {
                        endpoint = Endpoint::bind(&app).ok()
                    }
                    bind = Instant::now() + Duration::from_secs(10)
                }
                let covered = p.desktop && super::super::desktop::obscured();
                let flags: [bool; 3] =
                    std::array::from_fn(|i| p.flags[i] || (!covered && p.wall_flags[i]));
                let mut out = if flags.iter().any(|v| *v) {
                    monitor.sample(flags)
                } else {
                    monitor = Monitor::default();
                    json!({})
                };
                if let Some(index) = p
                    .gpu
                    .filter(|_| !covered && (balanced || perf == "performance"))
                {
                    if gpu.is_none() {
                        gpu = super::gpu::Gpu::new()
                    }
                    out["gpu"] = json!(gpu.as_ref().and_then(|g| g.sample(index)));
                } else if p.gpu.is_none() || !balanced {
                    gpu = None
                }
                if covered {
                    out["suspended"] = json!(true)
                }
                if !covered && p.storage {
                    out["disk"] = json!(disk())
                }
                if !covered && p.uptime {
                    out["minutes"] = json!(unsafe { GetTickCount64() } / 60000)
                }
                out["power"] =
                    json!({"battery":battery,"ac":ac,"charging":ok&& power.BatteryFlag&8!=0});
                if out != previous {
                    if p.visible {
                        // The desktop plots and network counters don't repaint a hidden topbar meter.
                        let mut strip =
                            json!({"power":out["power"],"connection":out["connection"]});
                        if p.flags[0] {
                            strip["cpu"] = out["cpu"].clone()
                        }
                        if p.flags[1] {
                            strip["ram"] = out["ram"].clone()
                        }
                        if p.flags[2] {
                            strip["up"] = out["up"].clone();
                            strip["down"] = out["down"].clone()
                        }
                        if strip != last_strip {
                            let _ = app.emit_to("hub", "monitor", &strip);
                            last_strip = strip
                        }
                    }
                    for (target, active) in
                        [("desktop", p.desktop && !covered), ("control", p.control)]
                    {
                        if active {
                            let _ = app.emit_to(target, "monitor", &out);
                        }
                    }
                    if let Ok(mut latest) = super::LATEST.lock() {
                        *latest = out.clone();
                    }
                    previous = out;
                }
                let desktops = super::super::workspace::read();
                if desktops != status {
                    let _ = app.emit_to("hub", "workspaces", &desktops);
                    status = desktops;
                }
            }
        }
        let active = pulse
            && (wall_peak || UNFOLDED.load(Ordering::Relaxed))
            && PLAYING.load(Ordering::Relaxed);
        if active {
            let peak = endpoint.as_ref().and_then(Endpoint::peak).unwrap_or(0);
            if peak != last_peak {
                if strip_peak && UNFOLDED.load(Ordering::Relaxed) {
                    let _ = app.emit_to("hub", "audio-peak", peak);
                }
                if wall_peak {
                    let _ = app.emit_to("desktop", "audio-peak", peak);
                }
                last_peak = peak
            }
        }
        std::thread::park_timeout(if active {
            Duration::from_millis(165)
        } else {
            next.saturating_duration_since(Instant::now())
                .min(Duration::from_millis(1500))
        });
    }
    drop(endpoint);
    if com {
        unsafe { CoUninitialize() }
    }
}
static WAKE: AtomicBool = AtomicBool::new(false);
pub static WORKER: std::sync::OnceLock<std::thread::Thread> = std::sync::OnceLock::new();
pub fn wake() {
    WAKE.store(true, Ordering::Relaxed);
    if let Some(t) = WORKER.get() {
        t.unpark()
    }
}
