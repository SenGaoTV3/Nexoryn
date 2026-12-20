pub mod foreground;
pub(crate) mod image;
use serde::Serialize;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

#[derive(Serialize)]
pub struct Delta {
    changed: Vec<Entry>,
    removed: Vec<String>,
}
use windows::{
    core::BOOL,
    Win32::{
        Foundation::{HWND, LPARAM},
        Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED},
        UI::WindowsAndMessaging::*,
    },
};

#[derive(Serialize)]
pub struct Entry {
    id: String,
    title: String,
    revision: String,
    active: bool,
    icon: Option<String>,
}

fn describe(h: HWND) -> Option<Entry> {
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        if pid == 0
            || pid == std::process::id()
            || !IsWindowVisible(h).as_bool()
            || h == GetShellWindow()
        {
            return None;
        }
        let style = WINDOW_EX_STYLE(GetWindowLongW(h, GWL_EXSTYLE) as u32);
        if !style.contains(WS_EX_APPWINDOW)
            && (style.contains(WS_EX_TOOLWINDOW)
                || style.contains(WS_EX_NOACTIVATE)
                || GetWindow(h, GW_OWNER).is_ok())
        {
            return None;
        }
        let mut cloaked = 0u32;
        let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, (&mut cloaked as *mut u32).cast(), 4);
        if cloaked != 0 {
            return None;
        }
        let mut title = [0u16; 256];
        let len = GetWindowTextW(h, &mut title);
        if len <= 0 {
            return None;
        }
        let title = String::from_utf16_lossy(&title[..len as usize]);
        if title.trim().is_empty() || title == "Program Manager" {
            return None;
        }
        let mut revision = DefaultHasher::new();
        title.hash(&mut revision);
        let active = h == GetForegroundWindow();
        active.hash(&mut revision);
        Some(Entry {
            revision: revision.finish().to_string(),
            id: format!("{}-{pid}", h.0 as usize),
            title,
            active,
            icon: None,
        })
    }
}
unsafe extern "system" fn collect(h: HWND, param: LPARAM) -> BOOL {
    let list = &mut *(param.0 as *mut Vec<HWND>);
    list.push(h);
    BOOL(1)
}
#[tauri::command]
pub async fn running_windows(
    window: tauri::WebviewWindow,
    mut known: HashMap<String, String>,
) -> Result<Delta, String> {
    if !matches!(window.label(), "hub" | "dock" | "windows-dock" | "control") {
        return Err("Chỉ dùng trên thanh chính".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        let mut handles = Vec::<HWND>::new();
        unsafe {
            EnumWindows(
                Some(collect),
                LPARAM((&mut handles as *mut Vec<HWND>) as isize),
            )
            .map_err(|e| e.to_string())?;
        }
        let mut items = vec![];
        for h in handles {
            if let Some(mut entry) = describe(h) {
                match known.remove(&entry.id) {
                    Some(v) if v == entry.revision => continue,
                    None => entry.icon = image::read(h),
                    _ => {}
                }
                items.push(entry);
            }
        }
        Ok(Delta {
            changed: items,
            removed: known.into_keys().collect(),
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn select_window(
    window: tauri::WebviewWindow,
    id: String,
    minimize: bool,
) -> Result<(), String> {
    if !matches!(window.label(), "hub" | "dock" | "windows-dock" | "control") {
        return Err("Chỉ dùng trên thanh chính".into());
    }
    let n = id
        .split_once('-')
        .and_then(|(h, _)| h.parse::<usize>().ok())
        .ok_or("Cửa sổ không hợp lệ")?;
    let h = HWND(n as _);
    if !describe(h).is_some_and(|entry| entry.id == id) {
        return Err("Cửa sổ không còn mở".into());
    }
    unsafe {
        if minimize && !IsIconic(h).as_bool() {
            let _ = ShowWindowAsync(h, SW_MINIMIZE);
        } else {
            if IsIconic(h).as_bool() {
                let _ = ShowWindowAsync(h, SW_RESTORE);
            }
            if !SetForegroundWindow(h).as_bool() {
                return Err("Windows chưa cho phép chuyển cửa sổ".into());
            }
        }
    }
    Ok(())
}
