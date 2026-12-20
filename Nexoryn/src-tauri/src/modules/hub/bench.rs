//! Opt-in Release harness. Runs against BenchData only, with no shell registration,
//! global shortcuts, existing service cookies or foreground activation.
use super::{Action, Hub};
use crate::modules::services::Mode;
use std::{fs::OpenOptions, io::Write, thread::sleep, time::Duration};
use tauri::{AppHandle, Manager};
pub fn enabled() -> bool {
    matches!(
        std::env::var("NEXORYN_TEST").as_deref(),
        Ok("obsidian-cycles" | "obsidian-services")
    )
}
pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        let hub = app.state::<Hub>();
        let services = std::env::var("NEXORYN_TEST").as_deref() == Ok("obsidian-services");
        let Ok(mut log) = OpenOptions::new()
            .append(true)
            .create(true)
            .open(hub.dir.join(if services {
                "services.txt"
            } else {
                "cycles.txt"
            }))
        else {
            return;
        };
        let _ = writeln!(log, "start {}", std::process::id());
        sleep(Duration::from_secs(6));
        let cases = if services {
            [("launcher", 0), ("settings", 0), ("web", 4)]
        } else {
            [("launcher", 50), ("settings", 50), ("web", 20)]
        };
        for (name, count) in cases {
            for i in 1..=count {
                let (action, label, delay) = match name {
                    "launcher" => (Action::Launcher, "launcher", 620),
                    "settings" => (Action::Settings, "settings", 620),
                    _ => match i % 4 {
                        1 => (Action::Service(Mode::Youtube), "youtube", 3100),
                        2 => (Action::Service(Mode::Stream), "discord", 3100),
                        3 => (Action::Service(Mode::Facebook), "facebook", 3100),
                        _ => (Action::Service(Mode::Messenger), "facebook", 3100),
                    },
                };
                let result = super::execute(app.clone(), "hub", action);
                if services {
                    let _ = writeln!(log, "open {i} windows={}", app.webview_windows().len());
                    sleep(Duration::from_secs(26));
                } else {
                    sleep(Duration::from_millis(delay));
                }
                let opened = result.is_ok_and(|s| s.warning.is_empty())
                    && app.get_webview_window(label).is_some();
                let ready = super::bench::READY.swap(false, std::sync::atomic::Ordering::Relaxed);
                let _ = super::execute(app.clone(), label, Action::Compact);
                sleep(Duration::from_millis(if name == "web" { 700 } else { 180 }));
                let closed = app.get_webview_window(label).is_none();
                let _ = writeln!(
                    log,
                    "{name} {i} opened={opened} ready={ready} closed={closed}"
                );
                if !closed {
                    break;
                }
                if services {
                    let _ = writeln!(log, "close {i} windows={}", app.webview_windows().len());
                    sleep(Duration::from_secs(20))
                }
                if i % 10 == 0 {
                    sleep(Duration::from_secs(5))
                }
            }
        }
        sleep(Duration::from_secs(10));
        let _ = writeln!(log, "done");
        app.exit(0);
    });
}
static READY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
#[tauri::command]
pub fn panel_ready(window: tauri::WebviewWindow) {
    if enabled() && window.label() != "hub" {
        READY.store(true, std::sync::atomic::Ordering::Relaxed)
    }
}
