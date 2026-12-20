use super::hub::{dispatch, Action};
use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    App, Wry,
};

pub struct Controls {
    pub click: CheckMenuItem<Wry>,
    pub top: CheckMenuItem<Wry>,
}

pub fn install(app: &App) -> tauri::Result<Controls> {
    let item = |id, text| MenuItem::with_id(app, id, text, true, None::<&str>);
    let settings = item("settings", "Mở Cài đặt và tắt bấm xuyên")?;
    let show = item("show", "Hiện / ẩn hub")?;
    let click = CheckMenuItem::with_id(app, "click", "Bấm xuyên", true, false, None::<&str>)?;
    let top = CheckMenuItem::with_id(app, "top", "Luôn nổi trên cùng", true, false, None::<&str>)?;
    let reset = item("reset", "Đưa thanh về màn hình chính")?;
    let restore = item("restore-taskbar", "Khôi phục taskbar ngay")?;
    let quit = item("quit", "Thoát Nexoryn")?;
    let menu = Menu::with_items(
        app,
        &[
            &settings,
            &show,
            &PredefinedMenuItem::separator(app)?,
            &click,
            &top,
            &reset,
            &restore,
            &PredefinedMenuItem::separator(app)?,
            &quit,
        ],
    )?;
    TrayIconBuilder::with_id("nexoryn")
        .icon(app.default_window_icon().expect("bundled icon").clone())
        .tooltip("Nexoryn • Bấm để mở Cài đặt")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                dispatch(tray.app_handle(), Action::Settings);
            }
        })
        .on_menu_event(|app, event| {
            let action = match event.id.as_ref() {
                "settings" => Action::Settings,
                "show" => Action::ToggleVisible,
                "click" => Action::ToggleClick,
                "top" => Action::ToggleTop,
                "reset" => Action::Center,
                "restore-taskbar" => Action::RestoreTaskbar,
                "quit" => Action::Quit,
                _ => return,
            };
            dispatch(app, action);
        })
        .build(app)?;
    Ok(Controls { click, top })
}
