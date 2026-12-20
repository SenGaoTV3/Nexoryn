use super::config::Config;
use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tauri::{
    App, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};
use windows::Win32::{
    Foundation::{HWND, POINT},
    UI::{
        Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON},
        WindowsAndMessaging::*,
    },
};

#[derive(Clone, Copy)]
struct Zone {
    left: i32,
    top: i32,
    bottom: i32,
    edge: i32,
    dock_top: i32,
    dock_bottom: i32,
    dock_right: i32,
}
impl Zone {
    fn reveal(self, p: POINT) -> bool {
        (self.left..self.edge).contains(&p.x) && (self.top..self.bottom).contains(&p.y)
    }
    fn keep(self, p: POINT) -> bool {
        self.reveal(p)
            || ((self.left..self.dock_right).contains(&p.x)
                && (self.dock_top..self.dock_bottom).contains(&p.y))
    }
}
#[derive(Clone, Copy)]
struct Policy {
    zone: Zone,
    edge: u8,
    mode: u8,
    width: i32,
    height: i32,
}
impl Policy {
    fn at(self, p: POINT) -> POINT {
        match self.edge {
            1 => POINT {
                x: self.width - 1 - p.x,
                y: p.y,
            },
            2 => POINT {
                x: self.height - 1 - p.y,
                y: p.x,
            },
            _ => p,
        }
    }
    fn should_show(self, hwnd: HWND) -> bool {
        if self.mode == 0 {
            return false;
        }
        unsafe {
            let fg = GetForegroundWindow();
            let mut rect = Default::default();
            let mut target = Default::default();
            let mut pid = 0;
            GetWindowThreadProcessId(fg, Some(&mut pid));
            if pid == std::process::id()
                || fg == GetShellWindow()
                || GetWindowRect(fg, &mut rect).is_err()
                || GetWindowRect(hwnd, &mut target).is_err()
            {
                return true;
            }
            if self.mode == 2 {
                use windows::Win32::Graphics::Gdi::*;
                let mut m = MONITORINFO {
                    cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                    ..Default::default()
                };
                return !GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut m)
                    .as_bool()
                    || rect != m.rcMonitor;
            }
            !(rect.left < target.right
                && rect.right > target.left
                && rect.top < target.bottom
                && rect.bottom > target.top)
        }
    }
}
#[derive(Default, Clone)]
struct Hover(Arc<Mutex<Option<Policy>>>);
fn watch(hover: Hover, handle: usize) {
    let hwnd = HWND(handle as _);
    let mut last = Instant::now();
    loop {
        let p = hover.0.lock().ok().and_then(|v| *v);
        std::thread::sleep(Duration::from_millis(if p.is_some() { 95 } else { 650 }));
        let Ok(state) = hover.0.lock() else { break };
        if !unsafe { IsWindow(Some(hwnd)).as_bool() } {
            break;
        }
        let Some(policy) = *state else { continue };
        let zone = policy.zone;
        unsafe {
            let mut cur = POINT::default();
            if GetCursorPos(&mut cur).is_err() {
                continue;
            }
            let cur = policy.at(cur);
            let open = IsWindowVisible(hwnd).as_bool();
            let show = policy.should_show(hwnd);
            if show || (!open && zone.reveal(cur)) {
                last = Instant::now();
                if !open {
                    let _ = ShowWindowAsync(hwnd, SW_SHOWNOACTIVATE);
                }
            } else if open {
                if zone.keep(cur) || GetAsyncKeyState(VK_LBUTTON.0 as i32) < 0 {
                    last = Instant::now()
                } else if last.elapsed() >= Duration::from_millis(380) {
                    let _ = ShowWindowAsync(hwnd, SW_HIDE);
                }
            }
        }
    }
}
#[derive(Default)]
struct WindowsHover(Hover);
pub fn install(app: &App, profile: &std::path::Path) -> tauri::Result<()> {
    let hover = Hover::default();
    app.manage(hover.clone());
    app.manage(WindowsHover::default());
    create(app.handle(), "dock", profile, hover)?;
    Ok(())
}
fn create(
    app: &tauri::AppHandle,
    label: &str,
    profile: &std::path::Path,
    hover: Hover,
) -> tauri::Result<WebviewWindow> {
    let dock = WebviewWindowBuilder::new(app, label, WebviewUrl::default())
        .title(if label == "dock" {
            "Nexoryn Dock"
        } else {
            "Nexoryn Windows Dock"
        })
        .inner_size(64., 262.)
        .transparent(true)
        .decorations(false)
        .resizable(false)
        .shadow(false)
        .focused(false)
        .skip_taskbar(true)
        .visible(false)
        .data_directory(profile.to_owned())
        .build()?;
    super::hub::style_frame(&dock)?;
    // The Dock hosts only local controls. Preserve the live service pages.
    dock.with_webview(|v| unsafe {
        use webview2_com::Microsoft::Web::WebView2::Win32::*;
        use windows::core::Interface;
        if let Ok(web) = v
            .controller()
            .CoreWebView2()
            .and_then(|c| c.cast::<ICoreWebView2_19>())
        {
            let _ = web.SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW);
        }
    })?;

    let handle = dock.hwnd()?.0 as usize;
    std::thread::spawn(move || watch(hover, handle));
    Ok(dock)
}
pub fn sync(hub: &WebviewWindow, c: &Config, visible: bool) -> tauri::Result<()> {
    let split = c.desktop.split_dock && !c.desktop.theme.classic();
    let windows = hub.get_webview_window("windows-dock");
    let hover = hub.state::<WindowsHover>();
    if split && visible && c.services.dock {
        let win = match windows {
            Some(w) => w,
            None => create(
                hub.app_handle(),
                "windows-dock",
                &hub.state::<super::hub::Hub>().profile(),
                hover.0.clone(),
            )?,
        };
        place(hub, c, visible, win, &hover.0, true, true)?;
    } else if let Some(w) = windows {
        *hover.0 .0.lock().unwrap() = None;
        w.destroy()?;
    }
    let Some(d) = hub.get_webview_window("dock") else {
        return Ok(());
    };
    place(hub, c, visible, d, &hub.state::<Hover>(), false, split)
}
fn place(
    hub: &WebviewWindow,
    c: &Config,
    visible: bool,
    d: WebviewWindow,
    hover: &Hover,
    windows: bool,
    split: bool,
) -> tauri::Result<()> {
    if !visible || !c.services.dock {
        *hover.0.lock().unwrap() = None;
        return d.hide();
    }
    let Some(m) = hub.current_monitor()?.or(hub.primary_monitor()?) else {
        return Ok(());
    };
    let area = m.work_area();
    let scale = m.scale_factor();
    let desktop = &c.desktop;
    let t = &desktop.theme;
    let modern = !t.classic();
    let edge = if split {
        u8::from(!windows)
    } else {
        match t.dock_edge.as_str() {
            "right" if modern => 1,
            "bottom" if modern => 2,
            _ => 0,
        }
    };
    let horizontal = edge == 2;
    let slots = if modern && c.services.running_apps && (windows || !split) {
        if split {
            8
        } else {
            3
        }
    } else {
        0
    };
    let apps = if windows || !split {
        desktop.custom_apps.len()
    } else {
        0
    };
    let pins = if windows { 0 } else { c.services.pins.len() };
    let long = if modern {
        74 + (pins + slots + apps) * 48 + if slots > 0 { 10 } else { 0 }
    } else {
        54 + 52 * pins
    };
    let long = (long as f64 * scale).round() as u32;
    let short = ((if modern { f64::from(t.dock_width) } else { 64. }) * scale).round() as u32;
    let (width, height) = if horizontal {
        (long.min(area.size.width), short)
    } else {
        (short, long.min(area.size.height))
    };
    let size = PhysicalSize::new(width, height);
    let l = area.position.x;
    let top = area.position.y;
    let right = l + area.size.width as i32;
    let bottom = top + area.size.height as i32;
    let gap = if split {
        0
    } else {
        (12. * scale).round() as i32
    };
    let pos = PhysicalPosition::new(
        match edge {
            2 => l + ((area.size.width - width) / 2) as i32,
            1 => right - gap - width as i32,
            _ => l + gap,
        },
        if horizontal {
            bottom - gap - height as i32
        } else {
            top + ((area.size.height - height) / 2) as i32
        },
    );
    if d.outer_size()? != size {
        d.set_size(size)?
    }
    if d.outer_position()? != pos {
        d.set_position(pos)?
    }
    let mode = match desktop.dock_mode.as_str() {
        "smart" if modern => 1,
        "fullscreen" if modern => 2,
        _ => 0,
    };
    let auto = c.services.dock_auto_hide || mode != 0;
    let topmost = auto || c.always_on_top;
    if d.is_always_on_top()? != topmost {
        d.set_always_on_top(topmost)?
    }
    d.set_ignore_cursor_events(c.click_through)?;
    d.emit_to(d.label(), "dock-state", c)?;
    let x = if edge == 0 { m.position().x } else { 0 };
    let y = if horizontal { pos.x } else { pos.y };
    let zone = Zone {
        left: x,
        edge: x + (4. * scale).ceil() as i32,
        top: if horizontal { l } else { top },
        bottom: if horizontal { right } else { bottom },
        dock_top: y - 8,
        dock_bottom: y
            + if horizontal {
                width as i32
            } else {
                height as i32
            }
            + 8,
        dock_right: x + short as i32 + gap + 8,
    };
    *hover.0.lock().unwrap() = auto.then_some(Policy {
        zone,
        mode,
        edge,
        width: right,
        height: bottom,
    });
    if !auto && !d.is_visible()? {
        d.show()?
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dock_edge_and_gap_on_left_monitor() {
        let z = Zone {
            left: -1920,
            top: 54,
            bottom: 1080,
            edge: -1916,
            dock_top: 390,
            dock_bottom: 690,
            dock_right: -1840,
        };
        assert!(z.reveal(POINT { x: -1920, y: 500 }));
        assert!(!z.reveal(POINT { x: -1919, y: 32 }));
        assert!(z.keep(POINT { x: -1912, y: 480 }));
        assert!(!z.keep(POINT { x: 0, y: 480 }));
    }
}
