use windows::{
    core::{w, HSTRING},
    Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::*},
};

#[tauri::command]
pub fn system_page(page: &str) -> Result<(), String> {
    let uri = match page {
        "wifi" => "network-wifi",
        "ethernet" => "network-ethernet",
        "bluetooth" => "bluetooth",
        "air" => "network-airplanemode",
        "brightness" => "display",
        "night" => "nightlight",
        "battery" => "batterysaver",
        "energy" => "powersleep",
        "audio" => "sound",
        "mic" => "sound",
        "silent" => "notifications",
        "settings" => "",
        "network" => "network",
        _ => return Err("Trang không được hỗ trợ".into()),
    };
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &HSTRING::from(format!("ms-settings:{uri}")),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
    if result.0 as isize <= 32 {
        Err("Không thể mở Windows Settings".into())
    } else {
        Ok(())
    }
}
#[tauri::command]
pub async fn power_action(window: tauri::WebviewWindow, action: String) -> Result<(), String> {
    if window.label() != "control" {
        return Err("Chỉ dùng ở Trung tâm điều khiển".into());
    }
    let name = match action.as_str() {
        "lock" => "Khóa màn hình",
        "sleep" => "Đưa máy vào chế độ ngủ",
        "restart" => "Khởi động lại",
        "shutdown" => "Tắt máy",
        _ => return Err("Thao tác không hợp lệ".into()),
    };
    let h = window.hwnd().map_err(|e| e.to_string())?.0 as usize;
    tauri::async_runtime::spawn_blocking(move || unsafe {
        let text = HSTRING::from(format!(
            "{name} ngay bây giờ? Hãy lưu công việc trước khi tiếp tục."
        ));
        if MessageBoxW(
            Some(windows::Win32::Foundation::HWND(h as _)),
            &text,
            w!("Nexoryn"),
            MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2,
        ) != IDYES
        {
            return Ok(());
        }
        #[link(name = "user32")]
        extern "system" {
            fn LockWorkStation() -> i32;
        }
        #[link(name = "powrprof")]
        extern "system" {
            fn SetSuspendState(hibernate: u8, force: u8, disable_wake: u8) -> u8;
        }
        let ok = match action.as_str() {
            "lock" => LockWorkStation() != 0,
            "sleep" => SetSuspendState(0, 0, 0) != 0,
            _ => {
                use std::os::windows::process::CommandExt;
                let dir = std::env::var_os("SystemRoot").ok_or("Không tìm thấy Windows")?;
                std::process::Command::new(
                    std::path::PathBuf::from(dir).join("System32/shutdown.exe"),
                )
                .args([if action == "restart" { "/r" } else { "/s" }, "/t", "0"])
                .creation_flags(0x08000000)
                .status()
                .is_ok_and(|v| v.success())
            }
        };
        if ok {
            Ok(())
        } else {
            Err("Windows từ chối thao tác".to_owned())
        }
    })
    .await
    .map_err(|e| e.to_string())?
}
