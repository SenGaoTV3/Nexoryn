use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct Theme {
    pub neutral: bool,
    pub preset: String,
    pub accent: String,
    pub background: String,
    pub text: String,
    pub border: u8,
    pub blur: u8,
    pub shadow: bool,
    pub radius: u16,
    pub height: u8,
    pub margin: u8,
    pub dock_width: u8,
    pub dock_edge: String,
    pub icon: u8,
    pub magnify: u8,
    pub island: u16,
    pub speed: u16,
    pub motion: String,
    pub widget_scale: u16,
    pub widget_opacity: u8,
    pub layout: Vec<String>,
}
impl Default for Theme {
    fn default() -> Self {
        Self {
            neutral: true,
            preset: "obsidian".into(),
            accent: "#00e5ff".into(),
            background: "#0c0e12".into(),
            text: "#f2f5f8".into(),
            border: 15,
            blur: 16,
            shadow: true,
            radius: 999,
            height: 46,
            margin: 0,
            dock_width: 64,
            dock_edge: "left".into(),
            icon: 30,
            magnify: 135,
            island: 414,
            speed: 100,
            motion: "balanced".into(),
            widget_scale: 100,
            widget_opacity: 100,
            layout: [
                "left:workspace",
                "left:search",
                "right:weather",
                "right:link",
                "right:volume",
                "right:battery",
                "center:media",
                "desktop:clock",
                "desktop:meters",
                "panel:network",
                "panel:running",
                "panel:tray",
                "panel:specs",
            ]
            .map(String::from)
            .to_vec(),
        }
    }
}
pub fn color(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|b| b.is_ascii_hexdigit())
}
impl Theme {
    pub fn classic(&self) -> bool {
        self.preset == "classic"
    }
    pub fn has(&self, slot: &str) -> bool {
        self.layout.iter().any(|s| s == slot)
    }
    pub fn valid(&self) -> bool {
        let defaults = Self::default().layout;
        let layout_ok = defaults.len() == self.layout.len()
            && defaults.iter().all(|default| {
                let key = default.split_once(':').unwrap().1;
                self.layout.iter().any(|x| {
                    x.split_once(':').is_some_and(|(side, id)| {
                        id == key
                            && match side {
                                "left" | "right" | "panel" | "hidden" | "icon" => true,
                                "center" => true,
                                "desktop" => matches!(id, "clock" | "meters" | "network" | "media"),
                                _ => false,
                            }
                    })
                })
            });
        layout_ok
            && [&self.accent, &self.background, &self.text]
                .into_iter()
                .all(|s| color(s))
            && matches!(self.preset.as_str(), "classic" | "obsidian" | "minimal")
            && matches!(
                self.motion.as_str(),
                "full" | "balanced" | "reduced" | "none"
            )
            && matches!(self.dock_edge.as_str(), "left" | "right" | "bottom")
            && self.blur <= 20
            && self.border <= 50
            && self.radius <= 999
            && (40..=64).contains(&self.height)
            && self.margin <= 16
            && (56..=88).contains(&self.dock_width)
            && (22..=40).contains(&self.icon)
            && (100..=160).contains(&self.magnify)
            && (340..=500).contains(&self.island)
            && (50..=200).contains(&self.speed)
            && (60..=160).contains(&self.widget_scale)
            && (20..=100).contains(&self.widget_opacity)
    }
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Desktop {
    pub theme: Theme,
    pub profile: String,
    pub auto_game: bool,
    pub game_apps: String,
    pub game_hide: bool,
    pub auto_battery: String,
    pub split_dock: bool,
    pub shortcuts: Vec<String>,
    pub dock_mode: String,
    pub custom_apps: Vec<String>,
    pub widgets: bool,
    pub clock: bool,
    pub meters: bool,
    pub song: bool,
    pub gpu: bool,
    pub adapter: u8,
    pub seconds: bool,
    pub hour12: bool,
    pub lunar: bool,
    pub holidays: bool,
    pub traffic: bool,
    pub storage: bool,
    pub battery: bool,
    pub uptime: bool,
    pub grid: u8,
    pub through: bool,
    pub locked: bool,
    pub positions: BTreeMap<String, [i32; 2]>,
    pub workspaces: u8,
    pub names: Vec<String>,
    #[serde(flatten)]
    extra: BTreeMap<String, serde_json::Value>,
}
impl Default for Desktop {
    fn default() -> Self {
        Self {
            theme: Theme::default(),
            profile: "balanced".into(),
            auto_game: false,
            game_apps: String::new(),
            game_hide: false,
            auto_battery: "off".into(),
            split_dock: true,
            shortcuts: vec![],
            dock_mode: "normal".into(),
            custom_apps: vec![],
            widgets: true,
            clock: true,
            meters: true,
            song: false,
            gpu: true,
            adapter: 0,
            seconds: false,
            hour12: false,
            lunar: false,
            holidays: false,
            traffic: false,
            storage: false,
            battery: false,
            uptime: false,
            grid: 8,
            through: false,
            locked: true,
            positions: Default::default(),
            workspaces: 4,
            names: vec![],
            extra: Default::default(),
        }
    }
}
impl Desktop {
    pub fn valid(&self) -> bool {
        self.theme.valid()
            && matches!(
                self.profile.as_str(),
                "balanced" | "performance" | "gaming" | "battery"
            )
            && matches!(self.auto_battery.as_str(), "off" | "low" | "unplugged")
            && matches!(self.dock_mode.as_str(), "normal" | "smart" | "fullscreen")
            && self.workspaces > 0
            && self.workspaces <= 12
            && self.names.len() <= 12
            && self.names.iter().all(|x| x.chars().count() <= 20)
            && self.shortcuts.len() <= 24
            && self
                .shortcuts
                .iter()
                .all(|n| !n.is_empty() && n.len() <= 150)
            && self.game_apps.len() < 1024
            && self.grid <= 64
            && self.custom_apps.len() <= 12
            && self.custom_apps.iter().all(|v| v.len() < 256)
            && self.positions.len() <= 512
            && self.positions.keys().all(|k| k.len() <= 256)
    }
    #[cfg(test)]
    pub fn effective(&self, fullscreen: bool, game: bool, ac: bool, battery: Option<u8>) -> String {
        effective(
            &self.profile,
            self.auto_game,
            &self.auto_battery,
            fullscreen || game,
            ac,
            battery,
        )
    }
}
pub fn effective(
    profile: &str,
    auto_game: bool,
    auto: &str,
    full: bool,
    ac: bool,
    battery: Option<u8>,
) -> String {
    if auto_game && full {
        "gaming".into()
    } else if profile != "gaming"
        && !ac
        && (auto == "unplugged" || auto == "low" && battery.is_some_and(|p| p <= 20))
    {
        "battery".into()
    } else {
        profile.into()
    }
}
#[tauri::command]
pub fn theme_file(window: tauri::WebviewWindow, theme: Option<Theme>) -> Result<Theme, String> {
    if window.label() != "settings" {
        return Err("Chỉ dùng trong Cài đặt".into());
    }
    let Some(t) = theme else {
        return Ok(Theme::default());
    };
    if !t.valid() {
        return Err("Theme không hợp lệ".into());
    }
    let dir = super::config::project_root()
        .map_err(|e| e.to_string())?
        .join("Themes");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let f = std::fs::File::create_new(dir.join(format!("nexoryn-{stamp}.json")))
        .map_err(|e| e.to_string())?;
    serde_json::to_writer_pretty(f, &t).map_err(|e| e.to_string())?;
    Ok(t)
}
#[tauri::command]
pub fn parse_theme(text: String) -> Result<Theme, String> {
    if text.len() > 16384 {
        return Err("Theme quá lớn".into());
    }
    let t: Theme = serde_json::from_str(&text).map_err(|_| "Sai định dạng theme")?;
    if !t.valid() {
        return Err("Giá trị nằm ngoài giới hạn".into());
    }
    Ok(t)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn theme_data_only() {
        assert!(Theme::default().valid());
        for s in [
            r##"{"accent":"url(file:)"}"##,
            r#"{"js":"exec"}"#,
            r#"{"speed":0}"#,
            r#"{"layout":["left:media"]}"#,
        ] {
            assert!(parse_theme(s.into()).is_err())
        }
    }
    #[test]
    fn profile_is_temporary() {
        let mut d = Desktop {
            auto_game: true,
            auto_battery: "low".into(),
            ..Default::default()
        };
        assert_eq!(d.effective(true, false, false, Some(5)), "gaming");
        assert_eq!(d.effective(false, false, false, Some(19)), "battery");
        d.profile = "performance".into();
        assert_eq!(d.effective(false, false, true, None), "performance");
    }
    #[test]
    fn layout_roundtrip() {
        let mut d = Desktop::default();
        d.theme.layout.swap(0, 1);
        d.positions.insert("display1-clock".into(), [-99, 100]);
        assert_eq!(
            serde_json::from_value::<Desktop>(serde_json::to_value(&d).unwrap()).unwrap(),
            d
        );
    }
}
