//! Persistent desktop strip and independent panels. All coordinates for a
//! monitor are physical pixels, including negative virtual desktop origins.
use super::{Hub, Mode, Snapshot, View};
use std::collections::BTreeMap;
use tauri::{
    window::{Effect, EffectsBuilder},
    AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};
pub type Panels = BTreeMap<String, Option<Mode>>;

pub fn view(label: &str) -> View {
    match label {
        "settings" => View::Settings,
        "calendar" => View::Calendar,
        "forecast" => View::Forecast,
        "specs" => View::Specs,
        "control" => View::Control,
        "launcher" => View::Launcher,
        "player" => View::Player,
        "mixer" => View::Mixer,
        "overflow" => View::Overflow,
        "youtube" | "facebook" | "discord" => View::Service,
        _ => View::Compact,
    }
}
impl Snapshot {
    pub(super) fn strip(&self) -> bool {
        self.visible && !(self.performance == "gaming" && self.config.desktop.game_hide)
    }
    pub(super) fn local(&self, label: &str) -> Self {
        let mut out = self.clone();
        if label == "hub" {
            out.visible = self.strip()
        }
        out.view = view(label);
        out.service = self.panels.get(label).copied().flatten();
        if out.view != View::Compact {
            out.visible = self.panels.contains_key(label)
        }
        out
    }
}
fn monitor(w: &WebviewWindow, c: &super::Config) -> tauri::Result<Option<tauri::Monitor>> {
    let selected = w.available_monitors()?.into_iter().find(|m| {
        let p = m.position();
        let size = m.size();
        c.bar_position.is_some_and(|[x, y]| {
            x >= p.x && y >= p.y && x < p.x + size.width as i32 && y < p.y + size.height as i32
        })
    });
    Ok(selected.or(w.primary_monitor()?).or(w.current_monitor()?))
}
fn height(c: &super::Config) -> f64 {
    if c.desktop.theme.classic() {
        super::HEIGHT + f64::from(c.appearance.font_size.saturating_sub(14)) * 2.
    } else {
        f64::from(c.desktop.theme.height + c.desktop.theme.margin)
    }
}
pub(super) fn anchor(w: &WebviewWindow, c: &super::Config) -> tauri::Result<()> {
    let Some(m) = monitor(w, c)? else {
        return Ok(());
    };
    let pos = *m.position();
    let extra = if c.desktop.theme.classic() { 0. } else { 64. };
    super::appbar::extension(w, (extra * m.scale_factor()).round() as i32)?;
    let size = PhysicalSize::new(
        m.size().width,
        ((height(c) + extra) * m.scale_factor()).round() as u32,
    );
    if w.outer_position()? != pos {
        w.set_position(pos)?
    }
    if w.outer_size()? != size {
        w.set_size(size)?
    }
    Ok(())
}
fn geometry(
    w: &WebviewWindow,
    s: &Snapshot,
    label: &str,
    mode: Option<Mode>,
    new: bool,
) -> tauri::Result<()> {
    let Some(m) = monitor(w, &s.config)? else {
        return w.center();
    };
    let scale = m.scale_factor();
    let area = m.work_area();
    let top = (m.position().y + (height(&s.config) * scale).round() as i32).max(area.position.y);
    let left = area.position.x;
    let usable = (area.position.y + area.size.height as i32 - top).max(1) as u32;
    let (ww, hh) = match label {
        "settings" => (810., 620.),
        "overflow" => (366., 386.),
        "calendar" => (518., 540.),
        "forecast" => (548., 566.),
        "specs" => (568., 666.),
        "launcher" => (620., 470.),
        "control" => (436., 722.),
        "player" if !s.config.desktop.theme.classic() => (496., 576.),
        "player" => (750., 440.),
        "mixer" => (448., 438.),
        _ => mode.unwrap_or(Mode::Discord).size(&s.config.services),
    };
    let width = ((ww * scale).round() as u32).min(area.size.width);
    let height = ((hh * scale).round() as u32).min(usable);
    let dx = (area.size.width - width) as i32;
    let dy = (usable - height) as i32;
    let gap = (8. * scale).round() as i32;
    let (x, y) = if !new {
        let p = w.outer_position()?;
        (p.x, p.y)
    } else {
        let offset = (s.panels.len() % 5) as i32 * 32;
        match label {
            "player" if !s.config.desktop.theme.classic() => {
                (left + dx / 2, top + gap + (62. * scale) as i32)
            }
            "calendar" | "forecast" | "control" => (left + dx - gap, top + gap),
            "overflow" => (left + dx - gap - 380, top + gap),
            "mixer" => (left + dx - gap, top + gap + offset),
            "settings" | "specs" => (left + gap + 70, top + gap),
            "youtube" => (left + 80, top + gap),
            "facebook" => (left + dx - gap, top + dy - gap),
            _ => (left + dx / 2 + offset, top + dy / 2 + offset),
        }
    };
    let preferred = (x.clamp(left, left + dx), y.clamp(top, top + dy));
    let (x, y) = if new {
        // Prefer a free slot next to existing panels. Never move a window
        // the user already placed to make room for a new one.
        let occupied: Vec<_> = s
            .panels
            .keys()
            .filter_map(|name| {
                let other = w.get_webview_window(name)?;
                let p = other.outer_position().ok()?;
                let size = other.outer_size().ok()?;
                Some((p.x, p.y, p.x + size.width as i32, p.y + size.height as i32))
            })
            .collect();
        let (ww, hh) = (width as i32, height as i32);
        let mut xs = vec![preferred.0, left + dx, left];
        let mut ys = vec![preferred.1, top + dy, top];
        for &(l, t, r, b) in &occupied {
            xs.extend([l - ww - gap, r + gap]);
            ys.extend([t - hh - gap, b + gap]);
        }
        xs.iter()
            .flat_map(|&x| ys.iter().map(move |&y| (x, y)))
            .filter(|(x, y)| (left..=left + dx).contains(x) && (top..=top + dy).contains(y))
            .min_by_key(|&(x, y)| {
                let overlap: i64 = occupied
                    .iter()
                    .map(|&(l, t, r, b)| {
                        let width = ((x + ww).min(r) - x.max(l)).max(0);
                        let height = ((y + hh).min(b) - y.max(t)).max(0);
                        i64::from(width) * i64::from(height)
                    })
                    .sum();
                (overlap, x.abs_diff(preferred.0) + y.abs_diff(preferred.1))
            })
            .unwrap_or(preferred)
    } else {
        preferred
    };
    w.set_position(PhysicalPosition::new(x, y))?;
    w.set_size(PhysicalSize::new(width, height))?;
    Ok(())
}

// Clip the entire composed window once, including any WebView2 child.
// A separate region or CSS radius can expose the acrylic at the edges.
pub fn style_frame(w: &WebviewWindow) -> tauri::Result<()> {
    use windows::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE,
        DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND, DWMWCP_ROUND,
    };
    let hwnd = w.hwnd()?;
    let corners = if matches!(w.label(), "hub" | "dock" | "windows-dock" | "desktop") {
        super::frame::install(w)?;
        DWMWCP_DONOTROUND // The desktop strip runs edge to edge.
    } else {
        DWMWCP_ROUND
    };
    let color = DWMWA_COLOR_NONE;
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&corners.0 as *const i32).cast(),
            std::mem::size_of_val(&corners.0) as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            (&color as *const u32).cast(),
            std::mem::size_of_val(&color) as u32,
        );
    }
    Ok(())
}
// Acrylic is a native, binary switch. The CSS radius only affects local layers.
pub(super) fn glass(s: &Snapshot) -> bool {
    let t = &s.config.desktop.theme;
    s.performance == "balanced" && t.preset != "minimal" && (t.classic() || t.blur > 0)
}
pub(super) fn backdrop(w: &WebviewWindow, s: &Snapshot) {
    let enabled = glass(s) && !matches!(w.label(), "hub" | "dock" | "windows-dock");
    let fx = enabled.then(|| {
        let effect = EffectsBuilder::new()
            .effect(Effect::Acrylic)
            .effect(Effect::Blur);
        if s.config.desktop.theme.classic() {
            effect.build()
        } else {
            effect.color(tauri::window::Color(0, 0, 0, 36)).build()
        }
    });
    let _ = w.set_effects(fx);
    let _ = style_frame(w);
}
pub(super) fn reflow(w: &WebviewWindow, s: &Snapshot) -> tauri::Result<()> {
    anchor(w, &s.config)?;
    super::appbar::reserve(w, s.strip())?;
    for (label, mode) in &s.panels {
        if let Some(p) = w.get_webview_window(label) {
            geometry(&p, s, label, *mode, false)?;
            if mode.is_some() {
                super::super::services::sync(&p, *mode, &s.config.services)?
            }
        }
    }
    Ok(())
}
pub(super) fn open(
    app: &AppHandle,
    s: &mut Snapshot,
    label: &'static str,
    mode: Option<Mode>,
    switch_mode: bool,
) -> tauri::Result<()> {
    let existing = app.get_webview_window(label);
    let new = existing.is_none();
    let w = if let Some(w) = existing {
        w
    } else {
        let profile = app.state::<Hub>().dir.join("WebView2");
        WebviewWindowBuilder::new(app, label, WebviewUrl::default())
            .title(if super::bench::enabled() {
                format!("Bench · {label}")
            } else {
                format!("Nexoryn · {label}")
            })
            .decorations(false)
            .transparent(true)
            .shadow(false)
            .resizable(false)
            .skip_taskbar(true)
            .visible(false)
            .focused(false)
            .focusable(!super::bench::enabled())
            .disable_drag_drop_handler()
            .always_on_top(s.config.always_on_top)
            .data_directory(profile)
            .build()?
    };
    if new {
        backdrop(&w, s);
    }
    let previous = s.panels.get(label).copied().flatten();
    let mode = if new || switch_mode {
        mode
    } else {
        previous.or(mode)
    };
    if new || mode != previous {
        geometry(&w, s, label, mode, new)?
    }
    s.panels.insert(label.into(), mode);
    if w.is_minimized()? {
        w.unminimize()?
    }
    if super::bench::enabled() {
        w.set_position(PhysicalPosition::new(-20000, -20000))?;
        unsafe {
            use windows::Win32::UI::WindowsAndMessaging::*;
            let _ = ShowWindow(w.hwnd()?, SW_SHOWNOACTIVATE);
        }
    } else {
        w.show()?;
    }
    if mode != previous {
        super::super::services::sync(&w, mode, &s.config.services)?
    }
    if super::bench::enabled() {
        Ok(())
    } else {
        w.set_focus()
    }
}

pub(super) fn close(app: &AppHandle, s: &mut Snapshot, label: &str) -> tauri::Result<()> {
    if !s.panels.contains_key(label) {
        return Ok(());
    }
    if let Some(w) = app.get_webview_window(label) {
        if view(label) == View::Service {
            super::super::services::sync(&w, None, &s.config.services)?;
        }
        w.destroy()?;
    }
    s.panels.remove(label);
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_service_windows_own_a_service() {
        assert!(view("hub") == View::Compact);
        assert!(view("calendar") == View::Calendar);
        assert!(view("specs") == View::Specs);
        for label in ["youtube", "discord", "facebook"] {
            assert!(view(label) == View::Service)
        }
    }
}
