mod appbar;
pub mod bench;
mod frame;
mod panels;
use super::{
    config::{self, Appearance, Config},
    services::{options::Options, Mode},
    tray::Controls,
};
pub use panels::style_frame;
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, sync::Mutex};
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};
use tauri_plugin_global_shortcut::GlobalShortcutExt;

pub const WIDTH: f64 = 1150.;
pub const HEIGHT: f64 = 40.;

#[derive(Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
enum View {
    Compact,
    Settings,
    Calendar,
    Forecast,
    Specs,
    Control,
    Launcher,
    Player,
    Mixer,
    Overflow,
    Service,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    config: Config,
    registered: bool,
    view: View,
    settings_page: Option<String>,
    service: Option<Mode>,
    launcher_registered: bool,
    visible: bool,
    performance: String,
    open: Vec<String>,
    taskbar_active: bool,
    #[serde(skip)]
    panels: panels::Panels,
    warning: String,
}
pub struct Hub {
    dir: PathBuf,
    current: Mutex<Snapshot>,
    controls: Controls,
}
impl Hub {
    pub fn new(
        dir: PathBuf,
        config: Config,
        registered: bool,
        launcher_registered: bool,
        recovered: bool,
        controls: Controls,
    ) -> Self {
        let warning = if recovered {
            "config.json lỗi. Giữ tệp gốc và dùng cấu hình tạm."
        } else {
            ""
        }
        .to_owned();
        Self {
            dir,
            controls,
            current: Mutex::new(Snapshot {
                config,
                registered,
                view: View::Compact,
                settings_page: None,
                service: None,
                launcher_registered,
                visible: true,
                performance: "balanced".into(),
                open: vec![],
                taskbar_active: false,
                panels: Default::default(),
                warning,
            }),
        }
    }
    pub fn profile(&self) -> PathBuf {
        self.dir.join("WebView2")
    }
    pub fn plan(&self) -> Option<super::system_monitor::runtime::Plan> {
        let s = self.current.lock().ok()?;
        let c = &s.config;
        let d = &c.desktop;
        let m = &c.modules;
        let desktop = super::desktop::enabled(c, s.visible, &s.performance);
        let control = s.panels.contains_key("control");
        let active = s.strip() || desktop;
        let t = &d.theme;
        let on_strip = |key: &str| {
            s.strip()
                && (t.classic()
                    || t.layout.iter().any(|slot| {
                        slot.split_once(':').is_some_and(|(side, id)| {
                            id == key && matches!(side, "left" | "right" | "center" | "icon")
                        })
                    }))
        };
        let meters = on_strip("meters") || control;
        let network = on_strip("network") || control;
        let wall_media = desktop && m.media && (d.song || t.has("desktop:media"));
        Some(super::system_monitor::runtime::Plan {
            visible: active,
            desktop,
            control,
            flags: [
                m.cpu && meters,
                m.ram && meters,
                (m.network && network) || on_strip("link"),
            ],
            wall_flags: [
                m.cpu && desktop && d.meters && t.has("desktop:meters"),
                m.ram && desktop && d.meters && t.has("desktop:meters"),
                desktop && (d.traffic || t.has("desktop:network")),
            ],
            wall_media,
            gpu: (desktop && d.meters && d.gpu && d.theme.has("desktop:meters"))
                .then_some(d.adapter),
            storage: desktop && d.storage,
            uptime: desktop && d.uptime,
            profile: d.profile.clone(),
            active: s.performance.clone(),
            auto_game: d.auto_game,
            games: d.game_apps.clone(),
            battery: d.auto_battery.clone(),
            media: m.media
                && m.media_mode != "icon"
                && t.has("center:media")
                && !t.classic()
                && s.strip(),
        })
    }
    fn publish(&self, w: &WebviewWindow, state: &Snapshot) {
        if bench::enabled() {
            return;
        }
        if !state.config.modules.media
            || (!state.strip()
                && !state.panels.contains_key("control")
                && !state.panels.contains_key("player")
                && !super::desktop::enabled(&state.config, state.visible, &state.performance))
        {
            w.state::<super::media::Media>().release()
        }
        let _ = self.controls.click.set_checked(state.config.click_through);
        let _ = self.controls.top.set_checked(state.config.always_on_top);
        super::running_apps::foreground::sync(
            w.app_handle(),
            state.visible && (state.config.services.running_apps || state.config.desktop.auto_game),
        );
        let mut bar = state.clone();
        bar.visible = state.strip();
        let _ = w.emit_to("hub", "hub-state", &bar);
        if let Err(e) = super::desktop::sync(w, &state.config, state.visible, &state.performance) {
            eprintln!("desktop {e}")
        }
        if let Some(layer) = w.get_webview_window("desktop") {
            let _ = layer.emit_to("desktop", "hub-state", state);
        }
        for target in ["dock", "windows-dock"] {
            let _ = w.emit_to(target, "activity", (&state.open, &state.performance));
        }
        super::system_monitor::runtime::wake();
        for label in state.panels.keys() {
            let _ = w.emit_to(label.as_str(), "hub-state", state.local(label));
        }
        let _ = super::dock::sync(
            w,
            &state.config,
            state.visible && state.performance != "gaming",
        );
    }
}

#[derive(Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "camelCase")]
pub enum Action {
    ToggleClick,
    ToggleTop,
    ToggleVisible,
    Settings,
    SettingsPage(String),
    Compact,
    Hide,
    Quit,
    Center,
    Remember,
    #[serde(skip)]
    Runtime(String),
    #[serde(skip)]
    Reflow,
    Display([i32; 2]),
    MoveWidget(String),
    DesktopShortcut(String),
    WidgetLock,
    Desktop(Box<super::theme::Desktop>),
    Appearance(Appearance),
    Shortcut(String),
    Calendar,
    Forecast,
    Specs,
    Control,
    Launcher,
    ToggleModule(String),
    City(String),
    LauncherShortcut(String),
    RefreshCatalog,
    Player,
    ShowPlayer,
    Mixer,
    MediaMode(String),
    IslandMode(config::IslandMode),
    LyricsOffset(i32),
    Overflow,
    SetTaskbar(bool),
    RestoreTaskbar,
    #[serde(skip)]
    ResumeTaskbar,
    #[serde(skip)]
    GuardEnded,
    PinTray(config::TrayIcon),
    DockPins(Vec<String>),
    Service(Mode),
    ServiceOptions(Options),
    DiscordKey(String),
}

pub fn start(app: &AppHandle, w: &WebviewWindow) -> tauri::Result<()> {
    let hub = app.state::<Hub>();
    let mut s = hub.current.lock().unwrap();
    appbar::install(w)?;
    panels::anchor(w, &s.config)?;
    appbar::reserve(w, true)?;
    let requested = s.config.click_through;
    s.config.click_through &= s.registered;
    if w.set_ignore_cursor_events(s.config.click_through).is_err() {
        s.config.click_through = false;
        s.warning = "Windows không cho phép bấm xuyên.".into();
    }
    if requested != s.config.click_through {
        if let Err(e) = config::save(&hub.dir, &s.config) {
            s.warning = format!("Chưa lưu được cấu hình: {e}");
        }
    }
    panels::backdrop(w, &s);
    if let Some(d) = app.get_webview_window("dock") {
        panels::backdrop(&d, &s)
    }
    hub.publish(w, &s);
    w.show()?;
    if s.config.taskbar.hidden {
        // Prepare Explorer and start the watchdog off the UI thread, only
        // after the hub and its recovery controls are available.
        dispatch(app, Action::ResumeTaskbar);
    }
    Ok(())
}

#[tauri::command]
pub async fn snapshot(app: AppHandle, window: WebviewWindow) -> Result<Snapshot, String> {
    let label = window.label().to_owned();
    tauri::async_runtime::spawn_blocking(move || {
        let hub = app.state::<Hub>();
        let state = hub
            .current
            .lock()
            .map_err(|_| "Không đọc được cấu hình".to_string())?;
        Ok(state.local(&label))
    })
    .await
    .map_err(|e| e.to_string())?
}

fn hide_taskbar(app: &AppHandle, s: &mut Snapshot) -> Result<(), String> {
    if !s.taskbar_active {
        app.state::<super::taskbar::overflow::Worker>().prepare();
        app.state::<super::taskbar::Taskbar>().hide()?;
        s.taskbar_active = true;
    }
    Ok(())
}

fn restore_taskbar(app: &AppHandle, s: &mut Snapshot) {
    app.state::<super::taskbar::Taskbar>().restore();
    s.taskbar_active = false;
}

fn toggle_target(origin: &str, action: &Action) -> Option<&'static str> {
    match (origin, action) {
        ("hub" | "dock", Action::Player) => Some("player"),
        ("hub", Action::Settings) | ("dock" | "windows-dock", Action::SettingsPage(_)) => {
            Some("settings")
        }
        ("hub", Action::Calendar) => Some("calendar"),
        ("hub", Action::Forecast) => Some("forecast"),
        ("hub", Action::Control) => Some("control"),
        ("hub", Action::Specs) => Some("specs"),
        ("hub", Action::Mixer) => Some("mixer"),
        ("hub", Action::Overflow) => Some("overflow"),
        ("dock", Action::Service(mode)) => Some(mode.label()),
        _ => None,
    }
}

fn apply(
    app: &AppHandle,
    w: &WebviewWindow,
    s: &mut Snapshot,
    action: Action,
    origin: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    // Test the actual panel state under the same lock as open/close. This
    // also handles a panel opened by a different button or closed with X.
    let toggle_origin = if matches!(origin, "desktop" | "control") {
        "hub"
    } else {
        origin
    };
    if let Some(label) =
        toggle_target(toggle_origin, &action).filter(|label| s.panels.contains_key(*label))
    {
        if let Some(w) = app
            .get_webview_window(label)
            .filter(|w| w.is_minimized().unwrap_or_default())
        {
            w.unminimize()?;
            w.set_focus()?
        } else {
            panels::close(app, s, label)?;
        }
        return Ok(());
    }
    match action {
        Action::DockPins(pins) => {
            s.config.services.pins = pins;
            s.config.services.validate();
        }
        Action::ServiceOptions(mut opts) => {
            opts.validate();
            super::discord::validate(&opts.mic, &opts.deafen, &s.config.shortcut)?;
            s.config.services = opts;
        }
        Action::DiscordKey(which) => {
            if origin != "discord" || s.panels.get(origin) != Some(&Some(Mode::Discord)) {
                return Err("Mở bảng Discord trước.".into());
            }
            let o = &s.config.services;
            super::discord::validate(&o.mic, &o.deafen, &s.config.shortcut)?;
            super::discord::send(match which.as_str() {
                "mic" => &o.mic,
                "deafen" => &o.deafen,
                _ => return Err("Phím không hợp lệ".into()),
            })?;
        }
        Action::ResumeTaskbar => {
            if !bench::enabled() && s.visible && s.config.taskbar.hidden {
                hide_taskbar(app, s)?;
            }
        }
        Action::SetTaskbar(true) => {
            if origin != "settings" || !s.panels.contains_key(origin) {
                return Err("Chỉ bật được từ Cài đặt".into());
            }
            if s.visible {
                hide_taskbar(app, s)?;
            }
            s.config.taskbar.hidden = true;
        }
        Action::GuardEnded | Action::SetTaskbar(false) | Action::RestoreTaskbar => {
            let guard = app.state::<super::taskbar::Taskbar>();
            if matches!(action, Action::GuardEnded) && !guard.finished() {
                return Ok(());
            }
            restore_taskbar(app, s);
            s.config.taskbar.hidden = false;
        }
        Action::PinTray(item) => {
            let pins = &mut s.config.taskbar.pins;
            if let Some(i) = pins.iter().position(|p| p.name == item.name) {
                pins.remove(i);
            } else if (item.image.starts_with("data:image/png;base64,iVBORw0KGgo")
                || item.image.starts_with("data:image/bmp;base64,Qk"))
                && item.image.len() < 65536
                && !item.name.is_empty()
                && item.name.len() <= 1024
            {
                pins.push(item)
            } else {
                return Err("Không thể ghim biểu tượng".into());
            }
        }
        Action::Service(mode) => {
            panels::open(app, s, mode.label(), Some(mode), origin == mode.label())?;
        }
        Action::Launcher => {
            if s.panels.contains_key("launcher") {
                panels::close(app, s, "launcher")?;
            } else if s.config.modules.launcher {
                panels::open(app, s, "launcher", None, false)?;
            }
        }
        Action::SettingsPage(page) => {
            apply(app, w, s, Action::Settings, origin)?;
            s.settings_page = Some(page);
        }
        Action::Overflow
        | Action::Settings
        | Action::Calendar
        | Action::Forecast
        | Action::Control
        | Action::Specs
        | Action::Player
        | Action::ShowPlayer
        | Action::Mixer => {
            let label = match action {
                Action::Settings => {
                    s.settings_page = None;
                    w.set_ignore_cursor_events(false)?;
                    s.config.click_through = false;
                    if !s.visible && !bench::enabled() {
                        appbar::reserve(w, true)?;
                        w.show()?;
                        s.visible = true;
                        if s.config.taskbar.hidden {
                            if let Err(e) = hide_taskbar(app, s) {
                                s.warning = e;
                            }
                        }
                    }
                    "settings"
                }
                Action::Calendar => "calendar",
                Action::Forecast => "forecast",
                Action::Specs => "specs",
                Action::Control => "control",
                Action::Player | Action::ShowPlayer => "player",
                Action::Mixer => "mixer",
                _ => "overflow",
            };
            panels::open(app, s, label, None, false)?;
        }
        Action::Compact => panels::close(app, s, origin)?,
        Action::Center => {
            s.config.bar_position = None;
            panels::anchor(w, &s.config)?;
            appbar::reserve(w, s.strip())?;
        }
        Action::MediaMode(mode) => {
            if !matches!(mode.as_str(), "icon" | "mini" | "lyrics") {
                return Err("Chế độ không hợp lệ".into());
            }
            s.config.modules.media_mode = mode;
        }
        Action::IslandMode(mode) => s.config.modules.island_mode = mode,
        Action::LyricsOffset(offset) => s.config.modules.lyrics_offset = offset.clamp(-5000, 5000),
        Action::City(city) => {
            let city = city.trim();
            if city.is_empty() || city.chars().count() > 80 {
                return Err("Nhập tên địa điểm từ 1 đến 80 ký tự.".into());
            }
            s.config.modules.city = city.into();
        }
        Action::RefreshCatalog => super::launcher::refresh(app.clone()),
        Action::ToggleModule(name) => {
            let m = &mut s.config.modules;
            let flag = match name.as_str() {
                "cpu" => &mut m.cpu,
                "ram" => &mut m.ram,
                "network" => &mut m.network,
                "weather" => &mut m.weather,
                "clock" => &mut m.clock,
                "media" => &mut m.media,
                "mixer" => &mut m.mixer,
                "launcher" => {
                    if m.launcher {
                        if s.launcher_registered {
                            app.global_shortcut()
                                .unregister(m.launcher_shortcut.as_str())?;
                        }
                        s.launcher_registered = false;
                    } else {
                        s.launcher_registered = app
                            .global_shortcut()
                            .register(m.launcher_shortcut.as_str())
                            .is_ok();
                        super::launcher::refresh(app.clone());
                    }
                    &mut m.launcher
                }
                _ => return Err("Mục không hợp lệ".into()),
            };
            *flag = !*flag;
            if name == "weather" && !*flag {
                panels::close(app, s, "forecast")?;
            }
        }
        Action::LauncherShortcut(key) => {
            if !config::LAUNCHER_KEYS.contains(&key.as_str()) {
                return Err("Phím tắt không hợp lệ".into());
            }
            let m = &mut s.config.modules;
            if m.launcher && (key != m.launcher_shortcut || !s.launcher_registered) {
                app.global_shortcut()
                    .register(key.as_str())
                    .map_err(|_| "Phím Launcher đang được dùng. Hãy chọn tổ hợp khác.")?;
                if s.launcher_registered
                    && app
                        .global_shortcut()
                        .unregister(m.launcher_shortcut.as_str())
                        .is_err()
                {
                    let _ = app.global_shortcut().unregister(key.as_str());
                    return Err("Không thể gỡ phím tắt cũ".into());
                }
                s.launcher_registered = true;
            }
            m.launcher_shortcut = key;
        }
        Action::ToggleClick => {
            let on = !s.config.click_through;
            w.set_ignore_cursor_events(on)?;
            s.config.click_through = on;
        }
        Action::ToggleTop => {
            let on = !s.config.always_on_top;
            w.set_always_on_top(on)?;
            for label in s.panels.keys() {
                if let Some(panel) = app.get_webview_window(label) {
                    panel.set_always_on_top(on)?
                }
            }
            s.config.always_on_top = on;
        }
        Action::Hide | Action::ToggleVisible => {
            if matches!(action, Action::Hide) && s.panels.contains_key(origin) {
                panels::close(app, s, origin)?;
            } else if matches!(action, Action::Hide) || s.visible {
                restore_taskbar(app, s);
                appbar::reserve(w, false)?;
                w.hide()?;
                s.visible = false;
            } else {
                panels::anchor(w, &s.config)?;
                appbar::reserve(w, true)?;
                w.show()?;
                s.visible = true;
                if s.config.taskbar.hidden {
                    hide_taskbar(app, s)?;
                }
            }
        }
        Action::Quit => {
            restore_taskbar(app, s);
            appbar::reserve(w, false)?;
            for label in s.panels.keys().cloned().collect::<Vec<_>>() {
                panels::close(app, s, &label)?;
            }
        }
        Action::Remember => {}
        Action::Runtime(profile) => {
            s.performance = profile;
            if let Some(video) = app.get_webview_window("youtube") {
                let mut opts = s.config.services.clone();
                opts.spectrum &= s.performance == "balanced";
                super::services::sync(&video, s.panels.get("youtube").copied().flatten(), &opts)?;
            }
        }
        Action::Reflow => {
            panels::reflow(w, s)?;
        }
        Action::Display(position) => {
            s.config.bar_position = Some(position);
            panels::reflow(w, s)?;
        }
        Action::WidgetLock => {
            let d = &mut s.config.desktop;
            d.locked = !d.locked;
            if !d.locked {
                d.widgets = true;
            }
        }
        Action::DesktopShortcut(name) => {
            let d = &mut s.config.desktop;
            if let Some(i) = d.shortcuts.iter().position(|n| *n == name) {
                d.shortcuts.remove(i);
            } else {
                if d.shortcuts.len() >= 24 || name.is_empty() || name.len() > 150 {
                    return Err("Tối đa 24 lối tắt, mỗi tên tối đa 150 byte".into());
                }
                if d.theme.classic() {
                    return Err(
                        "Chuyển sang Obsidian Glass hoặc Minimal để dùng lối tắt desktop".into(),
                    );
                }
                d.shortcuts.push(name);
                d.widgets = true;
            }
        }
        Action::MoveWidget(text) => {
            if origin != "desktop" || s.config.desktop.locked {
                return Ok(());
            }
            let (key, pos): (String, [i32; 2]) = serde_json::from_str(&text)?;
            if key.len() < 256
                && (s.config.desktop.positions.len() < 512
                    || s.config.desktop.positions.contains_key(&key))
            {
                s.config.desktop.positions.insert(key, pos);
            }
        }
        Action::Desktop(d) => {
            if !d.valid() {
                return Err("Tùy chỉnh không hợp lệ".into());
            }
            s.config.desktop = *d;
            panels::anchor(w, &s.config)?;
            appbar::reserve(w, s.strip())?;
        }
        Action::Appearance(a) => {
            // Only update fields owned by the editor. Preserve future extensions.
            s.config.appearance.font = a.font;
            s.config.appearance.font_size = a.font_size;
            s.config.appearance.opacity = a.opacity;
            s.config.validate();
            panels::anchor(w, &s.config)?;
            appbar::reserve(w, s.strip())?;
        }
        Action::Shortcut(key) => {
            let mut candidate = s.config.clone();
            candidate.shortcut = key.clone();
            candidate.validate();
            if candidate.shortcut != key {
                return Err("Phím tắt không hợp lệ".into());
            }
            super::discord::validate(&s.config.services.mic, &s.config.services.deafen, &key)?;
            if key != s.config.shortcut || !s.registered {
                // Keep the old shortcut active if another application owns this key.
                app.global_shortcut()
                    .register(key.as_str())
                    .map_err(|_| "Phím tắt đang được dùng. Hãy chọn chữ cái khác.")?;
                if s.registered
                    && app
                        .global_shortcut()
                        .unregister(s.config.shortcut.as_str())
                        .is_err()
                {
                    let _ = app.global_shortcut().unregister(key.as_str());
                    return Err("Không thể gỡ phím tắt cũ".into());
                }
                s.config.shortcut = key;
                s.registered = true;
            }
        }
    }
    Ok(())
}

// Run window creation outside WebView2's IPC callback. Serialize changes, but
// never wait for this mutex from a native window or tray event on the UI thread.
fn execute(app: AppHandle, origin: &str, action: Action) -> Result<Snapshot, String> {
    let w = app
        .get_webview_window("hub")
        .ok_or("Không tìm thấy cửa sổ")?;
    let hub = app.state::<Hub>();
    let mut state = hub.current.lock().map_err(|_| "Không đọc được cấu hình")?;
    let strip = state.strip();
    let glass = panels::glass(&state);
    let old = state.config.clone();
    let quit = matches!(action, Action::Quit);
    if matches!(action, Action::Remember) {
        return Ok(state.local(origin));
    }
    state.warning.clear();
    if let Err(e) = apply(&app, &w, &mut state, action, origin) {
        state.warning = e.to_string()
    }
    state.open = state.panels.keys().cloned().collect();
    if state.visible && strip != state.strip() {
        let _ = appbar::reserve(&w, state.strip());
        if state.strip() {
            let _ = w.show();
        } else {
            let _ = w.hide();
        }
    }
    if !bench::enabled()
        && (glass != panels::glass(&state)
            || old.desktop.theme.classic() != state.config.desktop.theme.classic())
    {
        panels::backdrop(&w, &state);
        if let Some(d) = app.get_webview_window("dock") {
            panels::backdrop(&d, &state)
        }
        for label in state.panels.keys() {
            if let Some(win) = app.get_webview_window(label) {
                panels::backdrop(&win, &state)
            }
        }
    }
    if old != state.config {
        if let Err(e) = config::save(&hub.dir, &state.config) {
            state.warning = format!("Chưa lưu được cấu hình: {e}")
        }
    }
    hub.publish(&w, &state);
    if quit {
        super::running_apps::foreground::sync(&app, false);
        app.exit(0)
    }
    Ok(state.local(origin))
}
#[tauri::command]
pub async fn change(
    app: AppHandle,
    window: WebviewWindow,
    action: Action,
) -> Result<Snapshot, String> {
    tauri::async_runtime::spawn_blocking(move || execute(app, window.label(), action))
        .await
        .map_err(|e| e.to_string())?
}
pub fn dispatch_from(app: &AppHandle, origin: &str, action: Action) {
    let app = app.clone();
    let origin = origin.to_owned();
    tauri::async_runtime::spawn_blocking(move || {
        if let Err(e) = execute(app, &origin, action) {
            eprintln!("{e}")
        }
    });
}
pub fn dispatch(app: &AppHandle, action: Action) {
    // Native tray commands must still reveal Settings and disable click-through.
    dispatch_from(app, "system", action)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn top_bar_toggles_only_on_explicit_panel_clicks() {
        for (action, label) in [
            (Action::Settings, "settings"),
            (Action::Calendar, "calendar"),
            (Action::Forecast, "forecast"),
            (Action::Specs, "specs"),
            (Action::Mixer, "mixer"),
            (Action::Overflow, "overflow"),
            (Action::Player, "player"),
        ] {
            assert_eq!(toggle_target("hub", &action), Some(label));
            assert_eq!(toggle_target("system", &action), None);
        }
        assert_eq!(toggle_target("hub", &Action::ShowPlayer), None);
        assert_eq!(
            toggle_target("discord", &Action::SettingsPage("voice".into())),
            None
        );
        assert_eq!(
            toggle_target("discord", &Action::Service(Mode::Stream)),
            None
        );
    }

    #[test]
    fn dock_targets_are_independent_of_the_active_tab() {
        for (mode, label) in [
            (Mode::Youtube, "youtube"),
            (Mode::Video, "youtube"),
            (Mode::Discord, "discord"),
            (Mode::Stream, "discord"),
            (Mode::Facebook, "facebook"),
            (Mode::Messenger, "facebook"),
        ] {
            assert_eq!(toggle_target("dock", &Action::Service(mode)), Some(label));
        }
        assert_eq!(toggle_target("dock", &Action::Player), Some("player"));
        assert_eq!(
            toggle_target("dock", &Action::SettingsPage("integrations".into())),
            Some("settings")
        );
        assert_eq!(toggle_target("dock", &Action::DockPins(vec![])), None);
    }
}
