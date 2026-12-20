use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Appearance {
    pub opacity: u8,
    pub font: String,
    pub font_size: u8,
    #[serde(flatten)]
    extra: BTreeMap<String, Value>,
}
impl Default for Appearance {
    fn default() -> Self {
        Self {
            opacity: 78,
            font: "Segoe UI".into(),
            font_size: 14,
            extra: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum IslandMode {
    Auto,
    Always,
    #[default]
    #[serde(other)]
    Playing,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Modules {
    pub cpu: bool,
    pub ram: bool,
    pub network: bool,
    pub clock: bool,
    pub weather: bool,
    pub launcher: bool,
    pub media: bool,
    pub mixer: bool,
    pub media_mode: String,
    pub island_mode: IslandMode,
    pub lyrics_offset: i32,
    pub city: String,
    pub launcher_shortcut: String,
    #[serde(flatten)]
    extra: BTreeMap<String, Value>,
}
impl Default for Modules {
    fn default() -> Self {
        Self {
            cpu: true,
            ram: true,
            network: true,
            clock: true,
            weather: true,
            launcher: true,
            media: true,
            mixer: true,
            media_mode: "mini".into(),
            island_mode: IslandMode::default(),
            lyrics_offset: 0,
            city: "Cần Thơ".into(),
            launcher_shortcut: "Ctrl+Space".into(),
            extra: Default::default(),
        }
    }
}
pub const LAUNCHER_KEYS: [&str; 5] = [
    "Ctrl+Space",
    "Alt+Space",
    "Ctrl+Alt+Space",
    "Ctrl+Shift+Space",
    "Alt+Shift+Space",
];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct TaskbarConfig {
    // Saved opt-in. The watchdog owns the actual state for this session.
    pub hidden: bool,
    pub pins: Vec<TrayIcon>,
    #[serde(flatten)]
    extra: BTreeMap<String, Value>,
}
impl Default for TaskbarConfig {
    fn default() -> Self {
        Self {
            hidden: false,
            pins: vec![],
            extra: Default::default(),
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct TrayIcon {
    pub name: String,
    pub image: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Config {
    pub desktop: super::theme::Desktop,
    pub services: super::services::options::Options,
    pub taskbar: TaskbarConfig,
    pub bar_position: Option<[i32; 2]>,
    pub appearance: Appearance,
    #[serde(alias = "click_through")]
    pub click_through: bool,
    pub always_on_top: bool,
    pub shortcut: String,
    pub position: Option<[i32; 2]>,
    pub pinned: Vec<String>,
    pub modules: Modules,
    #[serde(flatten)]
    extra: BTreeMap<String, Value>,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            desktop: Default::default(),
            appearance: Appearance::default(),
            click_through: false,
            always_on_top: true,
            shortcut: "Ctrl+Shift+H".into(),
            position: None,
            bar_position: None,
            pinned: vec![],
            taskbar: Default::default(),
            services: Default::default(),
            modules: Default::default(),
            extra: Default::default(),
        }
    }
}

impl Config {
    pub fn validate(&mut self) {
        self.services.validate();
        self.modules.lyrics_offset = self.modules.lyrics_offset.clamp(-5000, 5000);
        if !matches!(self.modules.media_mode.as_str(), "icon" | "mini" | "lyrics") {
            self.modules.media_mode = Modules::default().media_mode;
        }
        if !LAUNCHER_KEYS.contains(&self.modules.launcher_shortcut.as_str()) {
            self.modules.launcher_shortcut = Modules::default().launcher_shortcut;
        }
        if self.modules.city.trim().is_empty() || self.modules.city.chars().count() > 80 {
            self.modules.city = Modules::default().city;
        }
        self.appearance.opacity = self.appearance.opacity.clamp(20, 95);
        self.appearance.font_size = self.appearance.font_size.clamp(12, 17);
        if ![
            "Segoe UI",
            "Segoe UI Variable",
            "Inter",
            "SF Pro",
            "Arial",
            "Tahoma",
            "Consolas",
        ]
        .contains(&self.appearance.font.as_str())
        {
            self.appearance.font = Appearance::default().font;
        }
        if !self
            .shortcut
            .strip_prefix("Ctrl+Shift+")
            .is_some_and(|k| k.len() == 1 && k.as_bytes()[0].is_ascii_uppercase())
        {
            self.shortcut = Self::default().shortcut;
        }
    }
}

// The portable build lives in Nexoryn/target/{debug,release}. Do not use
// the current working directory, which may be on the Windows drive.
pub fn project_root() -> io::Result<PathBuf> {
    let exe = std::env::current_exe()?;
    let path = exe
        .ancestors()
        .find(|p| p.join("dev-env.ps1").is_file() && p.join("Nexoryn/src-tauri").is_dir())
        .ok_or_else(|| io::Error::other("Không tìm thấy thư mục dự án Nexoryn"))?;
    if !path
        .to_string_lossy()
        .to_ascii_lowercase()
        .starts_with("d:\\")
    {
        return Err(io::Error::other("Nexoryn cần chạy trong dự án trên ổ D"));
    }
    Ok(path.to_owned())
}

pub fn load(dir: &Path) -> io::Result<(Config, bool)> {
    let path = dir.join("config.json");
    let mut recovered = false;
    let mut cfg = match fs::read(&path) {
        Ok(bytes) => match serde_json::from_slice::<Config>(
            bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&bytes),
        ) {
            Ok(value) if value.desktop.valid() => value,
            _ => {
                // Keep the original bytes if a previous version wrote an incompatible file.
                let backup = (0..)
                    .map(|i| dir.join(format!("config.invalid-{i}.json")))
                    .find(|p| !p.exists())
                    .unwrap();
                fs::copy(&path, backup)?;
                recovered = true;
                Config::default()
            }
        },
        Err(e) if e.kind() == io::ErrorKind::NotFound => Config::default(),
        Err(e) => return Err(e),
    };
    cfg.validate();
    if !recovered {
        save(dir, &cfg)?;
    }
    Ok((cfg, recovered))
}

pub fn save(dir: &Path, cfg: &Config) -> io::Result<()> {
    // A corrupt file may belong to a newer build. Never overwrite it.
    if let Ok(old) = fs::read(dir.join("config.json")) {
        if serde_json::from_slice::<Config>(old.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&old))
            .map_or(true, |c| !c.desktop.valid())
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "config.json lỗi, thay đổi chỉ có hiệu lực trong phiên này",
            ));
        }
    }
    let tmp = dir.join("config.tmp");
    let mut f = fs::File::create(&tmp)?;
    serde_json::to_writer_pretty(&mut f, cfg)?;
    f.sync_all()?;
    drop(f);
    fs::rename(tmp, dir.join("config.json"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn stage_four_dock_migration() {
        let c:Config=serde_json::from_str(r#"{"taskbar":{"pins":[{"name":"app","image":"bmp"}]},"modules":{"media":false},"pinned":["legacy"]}"#).unwrap();
        assert_eq!(c.services.pins.len(), 4);
        assert!(c.services.dock);
        assert_eq!(c.taskbar.pins[0].name, "app");
        assert!(!c.modules.media);
        assert_eq!(c.pinned, ["legacy"]);
    }
    #[test]
    fn legacy_taskbar_and_unknown_fields() {
        let mut cfg: Config =
            serde_json::from_str(r#"{"modules":{"media":false},"pinned":["old"],"next":1}"#)
                .unwrap();
        assert!(!cfg.taskbar.hidden && cfg.taskbar.pins.is_empty() && !cfg.modules.media);
        cfg.taskbar.pins.push(TrayIcon {
            name: "Test".into(),
            image: "data:image/bmp;base64,AA".into(),
        });
        let json = serde_json::to_value(&cfg).unwrap();
        assert_eq!(json["next"], 1);
        assert_eq!(json["pinned"][0], "old");
        assert_eq!(serde_json::from_value::<Config>(json).unwrap(), cfg);
    }
    use super::*;
    #[test]
    fn migrates_missing_fields_and_preserves_extensions() {
        let mut c: Config = serde_json::from_str(
            r#"{"click_through":true,"appearance":{"opacity":255,"custom":1},"legacy":42}"#,
        )
        .unwrap();
        c.validate();
        assert!(c.click_through);
        assert_eq!(c.appearance.opacity, 95);
        assert_eq!(c.appearance.font_size, 14);
        assert_eq!(c.shortcut, "Ctrl+Shift+H");
        let v = serde_json::to_value(c).unwrap();
        assert_eq!(v["legacy"], 42);
        assert_eq!(v["appearance"]["custom"], 1);
    }

    #[test]
    fn stage_one_config_keeps_existing_values() {
        let c:Config=serde_json::from_str(r#"{"modules":{"future":{"show":false}},"appearance":{"fontSize":16},"position":[400,50],"shortcut":"Ctrl+Shift+B"}"#).unwrap();
        assert!(c.modules.clock && c.modules.cpu && c.modules.launcher);
        assert_eq!(c.modules.city, "Cần Thơ");
        assert_eq!(c.position, Some([400, 50]));
        assert_eq!(c.appearance.font_size, 16);
        assert_eq!(c.shortcut, "Ctrl+Shift+B");
        assert_eq!(
            serde_json::to_value(c).unwrap()["modules"]["future"]["show"],
            false
        );
    }
    #[test]
    fn stage_two_media_defaults() {
        let mut cfg:Config=serde_json::from_str(r#"{"barPosition":[12,8],"modules":{"clock":false,"city":"Huế","launcherShortcut":"Alt+Space"}}"#).unwrap();
        cfg.validate();
        assert_eq!(cfg.modules.city, "Huế");
        assert!(!cfg.modules.clock);
        assert!(cfg.modules.media && cfg.modules.mixer);
        assert_eq!(cfg.modules.media_mode, "mini");
        assert_eq!(cfg.modules.island_mode, IslandMode::Playing);
        assert_eq!(cfg.modules.lyrics_offset, 0);
        cfg.modules.lyrics_offset = 100000;
        cfg.validate();
        assert_eq!(cfg.modules.lyrics_offset, 5000);
    }
    #[test]
    fn island_mode_preserves_media_and_other_settings() {
        for mode in ["auto", "playing", "always", "unknown"] {
            let modules: Modules = serde_json::from_value(serde_json::json!({
                "islandMode": mode, "mediaMode": "lyrics", "future": 42
            }))
            .unwrap();
            let saved = serde_json::to_value(modules).unwrap();
            let expected = if mode == "unknown" { "playing" } else { mode };
            assert_eq!(saved["islandMode"], expected);
            assert_eq!(saved["mediaMode"], "lyrics");
            assert_eq!(saved["future"], 42);
        }
    }
    #[test]
    fn round_trip_and_recovery() {
        let dir = std::env::temp_dir().join(format!("nexoryn-test-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let (mut c, was_bad) = load(&dir).unwrap();
        assert!(!was_bad);
        c.position = Some([-320, 120]);
        c.click_through = true;
        save(&dir, &c).unwrap();
        assert_eq!(load(&dir).unwrap().0, c);
        c.taskbar.hidden = true;
        save(&dir, &c).unwrap();
        assert!(load(&dir).unwrap().0.taskbar.hidden);
        c.taskbar.hidden = false;
        save(&dir, &c).unwrap();
        assert!(!load(&dir).unwrap().0.taskbar.hidden);
        fs::write(dir.join("config.json"), b"{broken").unwrap();
        assert!(load(&dir).unwrap().1);
        assert!(save(&dir, &c).is_err());
        assert_eq!(fs::read(dir.join("config.json")).unwrap(), b"{broken");
        assert_eq!(
            fs::read(dir.join("config.invalid-0.json")).unwrap(),
            b"{broken"
        );
        fs::remove_dir_all(dir).unwrap();
    }
}
