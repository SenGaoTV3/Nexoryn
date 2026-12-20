#![windows_subsystem = "windows"]
mod modules;

use modules::{audio, config, hub, launcher, media, system_monitor, taskbar, tray, weather};
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = config::project_root()?;
    let data = root.join(if hub::bench::enabled() {
        "BenchData"
    } else if std::env::var_os("NEXORYN_TEST").is_some() {
        "TestData"
    } else {
        "Data"
    });
    let profile = data.join("WebView2");
    let temp = root.join(".tools/temp");
    std::fs::create_dir_all(&profile)?;
    std::fs::create_dir_all(&temp)?;
    // Before Tauri starts any threads, enforce the same paths on direct EXE launch.
    for key in ["TEMP", "TMP", "TMPDIR"] {
        std::env::set_var(key, &temp);
    }
    // WebView2's environment override wins over explicit per-browser paths.
    // Both local views and the disposable service browser receive absolute D: paths.
    std::env::remove_var("WEBVIEW2_USER_DATA_FOLDER");

    let lock = std::fs::File::create(data.join("hub.lock"))?;
    if lock.try_lock().is_err() {
        return Ok(());
    }
    let (cfg, recovered) = config::load(&data)?;
    tauri::Builder::default()
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, key, event| {
                    if event.state() == ShortcutState::Pressed {
                        hub::dispatch(
                            app,
                            if key.key == tauri_plugin_global_shortcut::Code::Space {
                                hub::Action::Launcher
                            } else {
                                hub::Action::ToggleClick
                            },
                        );
                    }
                })
                .build(),
        )
        .manage(taskbar::Taskbar::default())
        .manage(taskbar::overflow::Worker::default())
        .manage(media::Media::default())
        .manage(modules::services::Profile(data.join("WebView2-Services")))
        .invoke_handler(tauri::generate_handler![
            hub::snapshot,
            hub::bench::panel_ready,
            modules::control::system_page,
            modules::control::power_action,
            modules::workspace::workspace,
            modules::desktop::clip_surface,
            modules::desktop::screen_info,
            modules::desktop::panel_action,
            system_monitor::gpu::adapters,
            system_monitor::latest,
            modules::theme::theme_file,
            modules::theme::parse_theme,
            modules::system_info::system_info,
            system_monitor::temperature::read_temperature,
            modules::running_apps::running_windows,
            modules::running_apps::select_window,
            modules::services::web_navigation,
            taskbar::shortcuts::open_shell,
            taskbar::overflow::tray_icons,
            taskbar::overflow::tray_click,
            hub::change,
            launcher::catalog,
            launcher::shortcut_icon,
            launcher::launch,
            media::lyrics::lyrics,
            media::media_state,
            media::media_control,
            audio::audio_channels,
            audio::events::master_level,
            weather::weather
        ])
        .setup(move |app| {
            let w = WebviewWindowBuilder::new(app, "hub", WebviewUrl::default())
                .title(if hub::bench::enabled() {
                    "Nexoryn Bench"
                } else {
                    "Nexoryn"
                })
                .inner_size(hub::WIDTH, hub::HEIGHT)
                .center()
                .decorations(false)
                .transparent(true)
                .shadow(false)
                .resizable(false)
                .skip_taskbar(true)
                .visible(false)
                .focused(false)
                .always_on_top(cfg.always_on_top)
                .data_directory(profile.clone())
                .build()?;
            hub::style_frame(&w)?;
            let controls = tray::install(app)?;
            let registered = !hub::bench::enabled()
                && app
                    .global_shortcut()
                    .register(cfg.shortcut.as_str())
                    .is_ok();
            app.manage(launcher::Catalog::default());
            let launch_registered = !hub::bench::enabled()
                && cfg.modules.launcher
                && app
                    .global_shortcut()
                    .register(cfg.modules.launcher_shortcut.as_str())
                    .is_ok();
            if cfg.modules.launcher {
                launcher::refresh(app.handle().clone());
            }
            let state = hub::Hub::new(
                data,
                cfg,
                registered,
                launch_registered,
                recovered,
                controls,
            );
            app.manage(state);
            if hub::bench::enabled() {
                hub::bench::start(app.handle().clone());
                return Ok(());
            }
            modules::dock::install(app, &profile)?;
            hub::start(app.handle(), &w)?;
            system_monitor::start(app.handle().clone());
            Ok(())
        })
        .on_window_event(|w, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let action = if matches!(w.label(), "hub" | "dock" | "windows-dock" | "desktop") {
                    hub::Action::Hide
                } else {
                    hub::Action::Compact
                };
                hub::dispatch_from(w.app_handle(), w.label(), action);
            }
        })
        .run(tauri::generate_context!())?;
    Ok(())
}
