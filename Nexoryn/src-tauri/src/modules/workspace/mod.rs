//! Windows 11 may omit this read-only Explorer inventory. Never create desktops.
use serde_json::{json, Value};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use winreg::{enums::HKEY_CURRENT_USER, RegKey};
fn state() -> Option<(usize, usize)> {
    let cu = RegKey::predef(HKEY_CURRENT_USER);
    let root = cu
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops")
        .ok()?;
    let version = winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE)
        .open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
        .ok()?;
    let build: String = version.get_value("CurrentBuildNumber").ok()?;
    if build.parse::<u32>().ok()? < 22000 {
        return None;
    }
    let all = root.get_raw_value("VirtualDesktopIDs").ok()?.bytes;
    let current = root.get_raw_value("CurrentVirtualDesktop").ok()?.bytes;
    if current.len() != 16 || all.len() % 16 != 0 {
        return None;
    }
    Some((
        all.len() / 16,
        all.as_chunks::<16>()
            .0
            .iter()
            .position(|v| v == &current[..])?,
    ))
}
pub fn read() -> Value {
    json!(state())
}
#[tauri::command]
pub fn workspace(index: Option<i32>) -> Result<Value, String> {
    let Some(i) = index else { return Ok(read()) };
    let task = || super::taskbar::shortcuts::open_shell("desktops");
    let Some((count, current)) = state() else {
        return task().map(|_| read());
    };
    if i < 0 || i >= count as i32 {
        return task().map(|_| read());
    }
    for _ in 0..i.abs_diff(current as i32).min(12) {
        let arrow = if i > current as i32 {
            VK_RIGHT
        } else {
            VK_LEFT
        };
        super::taskbar::shortcuts::chord(&[VK_LWIN, VK_CONTROL, arrow])?;
    }
    Ok(read())
}
