use super::config::Config;
use serde_json::{json, Value};
use tauri::{Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use windows::Win32::{Graphics::Gdi::*, UI::WindowsAndMessaging::*};

// Sample the foreground bounds without creating hooks in Explorer. Only suppress
// background work if an opaque foreground window completely covers a widget.
type Bounds = windows::Win32::Foundation::RECT;
static MONITOR: std::sync::Mutex<Option<Bounds>> = std::sync::Mutex::new(None);
fn contains(a: Bounds, b: Bounds) -> bool {
    a.left <= b.left
        && a.right >= b.right
        && a.top <= b.top
        && a.bottom >= b.bottom
        && b.right > b.left
        && b.bottom > b.top
}
pub fn obscured() -> bool {
    let Some(bounds) = MONITOR.lock().ok().and_then(|v| *v) else {
        return false;
    };
    unsafe {
        let h = GetForegroundWindow();
        if h.is_invalid()
            || h == GetShellWindow()
            || h == GetDesktopWindow()
            || !IsWindowVisible(h).as_bool()
            || IsIconic(h).as_bool()
        {
            return false;
        }
        let mut name = [0; 64];
        let n = GetClassNameW(h, &mut name);
        if matches!(
            String::from_utf16_lossy(&name[..n as usize]).as_str(),
            "Progman" | "WorkerW"
        ) {
            return false;
        }
        if (GetWindowLongW(h, GWL_EXSTYLE) as u32) & (WS_EX_LAYERED.0 | WS_EX_TRANSPARENT.0) != 0 {
            return false;
        }
        let mut r = Bounds::default();
        GetWindowRect(h, &mut r).is_ok() && contains(r, bounds)
    }
}
pub fn enabled(c: &Config, visible: bool, profile: &str) -> bool {
    let d = &c.desktop;
    let t = &d.theme;
    visible
        && d.widgets
        && !t.classic()
        && profile != "gaming"
        && (!d.shortcuts.is_empty()
            || d.clock && t.has("desktop:clock") && c.modules.clock
            || d.meters && t.has("desktop:meters") && (c.modules.cpu || c.modules.ram || d.gpu)
            || d.song && c.modules.media
            || t.has("desktop:media") && c.modules.media
            || d.traffic
            || t.has("desktop:network")
            || d.battery
            || d.uptime
            || d.storage)
}
pub fn sync(hub: &WebviewWindow, c: &Config, visible: bool, profile: &str) -> tauri::Result<()> {
    let current = hub.get_webview_window("desktop");
    if !enabled(c, visible, profile) {
        if let Some(w) = current {
            w.destroy()?
        }
        if let Ok(mut r) = MONITOR.lock() {
            *r = None
        }
        return Ok(());
    }
    let Some(m) = hub.current_monitor()?.or(hub.primary_monitor()?) else {
        return Ok(());
    };
    let w = match current {
        Some(w) => w,
        None => {
            let dir = hub.state::<super::hub::Hub>().profile();
            let w = WebviewWindowBuilder::new(hub.app_handle(), "desktop", WebviewUrl::default())
                .title("Nexoryn · desktop")
                .data_directory(dir)
                .decorations(false)
                .resizable(false)
                .skip_taskbar(true)
                .shadow(false)
                .transparent(true)
                .visible(false)
                .focused(false)
                .focusable(false)
                .always_on_bottom(true)
                .build()?;
            super::hub::style_frame(&w)?;
            w.set_ignore_cursor_events(true)?;
            w
        }
    };
    let a = m.work_area();
    if w.outer_position()? != a.position {
        w.set_position(a.position)?
    }
    if w.outer_size()? != a.size {
        w.set_size(a.size)?
    }
    Ok(())
}
#[tauri::command]
pub fn screen_info(window: WebviewWindow) -> Result<Value, String> {
    let current = window.current_monitor().ok().flatten();
    let monitors = window.available_monitors().map_err(|e| e.to_string())?;
    let items:Vec<_>=monitors.iter().map(|m| json!({"key":m.name(),"x":m.position().x,"y":m.position().y,"width":m.size().width,"height":m.size().height})).collect();
    Ok(json!({"key":current.as_ref().and_then(|m|m.name()),"items":items}))
}
// Restrict native hit testing to the painted regions, including on other processes.
#[tauri::command]
pub fn clip_surface(
    window: WebviewWindow,
    rects: Vec<[f64; 5]>,
    through: bool,
    meter: Option<usize>,
) -> Result<(), String> {
    let desktop = window.label() == "desktop";
    if !(desktop
        || window.label() == "hub"
        || window.label() == "dock"
        || window.label() == "windows-dock")
        || rects.len() > 40
    {
        return Err("Vùng bấm không hợp lệ".into());
    }
    if window.label() == "hub" {
        super::system_monitor::runtime::UNFOLDED.store(
            rects.get(1).is_some_and(|v| v[3] > 40.),
            std::sync::atomic::Ordering::Relaxed,
        );
    }
    let scale = window.scale_factor().map_err(|e| e.to_string())?;
    let hwnd = window.hwnd().map_err(|e| e.to_string())?;
    unsafe {
        if rects.is_empty() && !desktop {
            SetWindowRgn(hwnd, None, true);
        } else {
            let total = CreateRectRgn(0, 0, 0, 0);
            if total.is_invalid() {
                return Err("Không tạo được vùng bấm".into());
            }
            for r in &rects {
                let [x, y, w, h, d] = r.map(|n| (scale * n).round().clamp(-32767., 32767.) as i32);
                if w <= 0 || h <= 0 {
                    continue;
                }
                // Extend the rounded edge beyond the client rectangle to leave the
                // attached corners square. Windows clips the outside portion.
                let (l, t, r) = match window.label() {
                    "hub" if d < 0 => (x, y + d, x + w),
                    "windows-dock" if d < 0 => (x + d, y, x + w),
                    "dock" if d < 0 => (x, y, x + w - d),
                    _ => (x, y, x + w),
                };
                let piece = if d == 0 {
                    CreateRectRgn(x, y, x + w, y + h)
                } else {
                    CreateRoundRectRgn(l, t, r + 1, y + h + 1, d.abs(), d.abs())
                };
                if !piece.is_invalid() {
                    let _ = CombineRgn(Some(total), Some(total), Some(piece), RGN_OR);
                    let _ = DeleteObject(piece.into());
                }
            }
            if SetWindowRgn(hwnd, Some(total), true) == 0 {
                let _ = DeleteObject(total.into());
                return Err("Không áp dụng được vùng bấm".into());
            }
        }
        if matches!(window.label(), "hub" | "windows-dock" | "dock") {
            // DWM can leave stale non-client pixels under a transparent WebView
            // after the hit region changes. Clear only the host surface.
            let dc = GetDC(Some(hwnd));
            if !dc.is_invalid() {
                let mut bounds = Default::default();
                if GetClientRect(hwnd, &mut bounds).is_ok() {
                    let _ = PatBlt(dc, 0, 0, bounds.right, bounds.bottom, BLACKNESS);
                }
                ReleaseDC(Some(hwnd), dc);
            }
        }
        if desktop {
            let mut area = Bounds::default();
            if GetWindowRect(hwnd, &mut area).is_ok() {
                let bounds = meter.and_then(|i| rects.get(i)).map(|rect| {
                    let [x, y, w, h, _] =
                        rect.map(|v| (v * scale).round().clamp(-32767., 32767.) as i32);
                    Bounds {
                        left: area.left + x,
                        top: area.top + y,
                        right: area.left + x + w,
                        bottom: area.top + y + h,
                    }
                });
                if let Ok(mut r) = MONITOR.lock() {
                    *r = bounds
                }
            }
            window
                .set_ignore_cursor_events(through)
                .map_err(|e| e.to_string())?;
            SetWindowPos(
                hwnd,
                Some(HWND_BOTTOM),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            )
            .map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}
#[tauri::command]
pub fn panel_action(window: WebviewWindow, action: &str) -> Result<(), String> {
    if matches!(window.label(), "desktop" | "dock" | "hub") {
        return Err("Không áp dụng".into());
    }
    match action {
        "pin" => window.set_always_on_top(!window.is_always_on_top().unwrap_or_default()),
        "min" => window.minimize(),
        _ => return Err("Không có tác vụ".into()),
    }
    .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn partial_cover_is_not_occlusion() {
        let widget = Bounds {
            left: -400,
            top: 60,
            right: -50,
            bottom: 245,
        };
        for scale in [1.0, 1.25, 1.5, 1.75, 2.0] {
            let full = Bounds {
                left: (-1280. * scale) as i32,
                top: 0,
                right: 0,
                bottom: 720,
            };
            assert!(contains(full, widget));
            assert!(!contains(
                Bounds {
                    bottom: 244,
                    ..full
                },
                widget
            ));
        }
    }
    #[test]
    fn stops_on_gaming_or_hidden() {
        let c = Config::default();
        assert!(enabled(&c, true, "balanced"));
        assert!(!enabled(&c, false, "balanced"));
        assert!(!enabled(&c, true, "gaming"));
    }
}
