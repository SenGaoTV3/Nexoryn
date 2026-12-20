use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
pub const APPS: [&str; 4] = ["spotify", "discord", "youtube", "facebook"];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Options {
    pub dock: bool,
    pub dock_auto_hide: bool,
    pub running_apps: bool,
    pub pins: Vec<String>,
    pub youtube_width: u32,
    pub spectrum: bool,
    pub mic: String,
    pub deafen: String,
    pub messenger_first: bool,
    pub notifications: bool,
    #[serde(flatten)]
    extra: BTreeMap<String, serde_json::Value>,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            dock: true,
            dock_auto_hide: true,
            running_apps: true,
            pins: APPS.map(str::to_owned).to_vec(),
            youtube_width: 800,
            spectrum: true,
            mic: String::new(),
            deafen: String::new(),
            messenger_first: false,
            notifications: true,
            extra: Default::default(),
        }
    }
}
impl Options {
    pub fn validate(&mut self) {
        let mut seen = Vec::new();
        self.pins.retain(|v| {
            if let Some(&id) = APPS.iter().find(|&&k| k == v) {
                if !seen.contains(&id) {
                    seen.push(id);
                    return true;
                }
                false
            } else {
                false
            }
        });
        if ![560, 800, 1040, 1280].contains(&self.youtube_width) {
            self.youtube_width = 800
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filter_order_and_empty_dock() {
        let mut o: Options = serde_json::from_str(
            r#"{"pins":["youtube","unknown","discord","youtube"],"future":true}"#,
        )
        .unwrap();
        o.validate();
        assert_eq!(o.pins, ["youtube", "discord"]);
        assert!(o.spectrum);
        assert!(o.dock_auto_hide && o.running_apps);
        o.pins.clear();
        o.validate();
        assert!(o.pins.is_empty());
        assert_eq!(serde_json::to_value(o).unwrap()["future"], true);
    }
}
