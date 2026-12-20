//! Read Explorer's saved PNGs, but only show entries the live shell confirms.
//! A registry record alone can outlive the app by months.
use super::super::config::TrayIcon;
use base64::{engine::general_purpose::STANDARD, Engine};
use std::{collections::HashMap, path::Path};
use windows::{
    core::{BOOL, GUID},
    Win32::{
        Foundation::{CloseHandle, HWND, LPARAM, RECT},
        System::Diagnostics::ToolHelp::*,
        UI::{
            Shell::{Shell_NotifyIconGetRect, NOTIFYICONIDENTIFIER},
            WindowsAndMessaging::*,
        },
    },
};
use winreg::{enums::HKEY_CURRENT_USER, RegKey};

pub struct Entry {
    pub icon: TrayIcon,
    pub rect: RECT,
    id: NOTIFYICONIDENTIFIER,
}
impl Entry {
    pub fn location(&self) -> Option<RECT> {
        unsafe { Shell_NotifyIconGetRect(&self.id).ok() }
    }
}

type Windows = HashMap<u32, Vec<HWND>>;
unsafe extern "system" fn collect(h: HWND, data: LPARAM) -> BOOL {
    let mut pid = 0;
    GetWindowThreadProcessId(h, Some(&mut pid));
    let map = &mut *(data.0 as *mut Windows);
    map.entry(pid).or_default().push(h);
    BOOL(1)
}

fn owners() -> HashMap<String, Vec<HWND>> {
    let mut windows = Windows::new();
    let mut apps = HashMap::<String, Vec<HWND>>::new();
    unsafe {
        let param = LPARAM((&mut windows as *mut Windows) as isize);
        let _ = EnumWindows(Some(collect), param);
        // Some apps register their icon against a message-only window.
        let mut last = None;
        while let Ok(h) = FindWindowExW(Some(HWND_MESSAGE), last, None, None) {
            if last == Some(h) {
                break;
            }
            let _ = collect(h, param);
            last = Some(h);
        }
        let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return apps;
        };
        let mut p = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut ok = Process32FirstW(snapshot, &mut p).is_ok();
        while ok {
            if let Some(handles) = windows.remove(&p.th32ProcessID) {
                let end = p
                    .szExeFile
                    .iter()
                    .position(|&x| x == 0)
                    .unwrap_or(p.szExeFile.len());
                let name = String::from_utf16_lossy(&p.szExeFile[..end]).to_lowercase();
                apps.entry(name).or_default().extend(handles);
            }
            ok = Process32NextW(snapshot, &mut p).is_ok();
        }
        let _ = CloseHandle(snapshot);
    }
    apps
}

fn identify(key: &RegKey, handles: &[HWND]) -> Option<(NOTIFYICONIDENTIFIER, RECT)> {
    let mut id = NOTIFYICONIDENTIFIER {
        cbSize: std::mem::size_of::<NOTIFYICONIDENTIFIER>() as u32,
        ..Default::default()
    };
    if let Ok(guid) = key.get_value::<String, _>("IconGuid") {
        id.guidItem = GUID::try_from(guid.trim_matches(['{', '}'])).ok()?;
        return unsafe { Shell_NotifyIconGetRect(&id).ok().map(|r| (id, r)) };
    }
    id.uID = key.get_value("UID").ok()?;
    for &hwnd in handles {
        id.hWnd = hwnd;
        if let Ok(rect) = unsafe { Shell_NotifyIconGetRect(&id) } {
            return Some((id, rect));
        }
    }
    None
}

pub fn read() -> Vec<Entry> {
    let Ok(root) =
        RegKey::predef(HKEY_CURRENT_USER).open_subkey(r"Control Panel\NotifyIconSettings")
    else {
        return vec![];
    };
    let windows = owners();
    let mut entries = vec![];
    for key in root
        .enum_keys()
        .flatten()
        .filter_map(|k| root.open_subkey(k).ok())
    {
        let Ok(path) = key.get_value::<String, _>("ExecutablePath") else {
            continue;
        };
        let Some(exe) = Path::new(&path).file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        let filename = exe.to_lowercase();
        let handles = windows
            .get(&filename)
            .map(Vec::as_slice)
            .unwrap_or_default();
        let Some((id, rect)) = identify(&key, handles) else {
            continue;
        };
        let Ok(data) = key.get_raw_value("IconSnapshot") else {
            continue;
        };
        if data.bytes.len() > 48_000 || !data.bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
            continue;
        }
        let tooltip = key
            .get_value::<String, _>("InitialTooltip")
            .unwrap_or_default();
        let name = match filename.as_str() {
            "evkey64.exe" | "evkey.exe" => "EVKey".into(),
            "steam.exe" => "Steam".into(),
            "chrome.exe" => "Google Chrome".into(),
            "securityhealthsystray.exe" => "Windows Security".into(),
            "vgtray.exe" => "Riot Vanguard".into(),
            "explorer.exe" if id.guidItem.data1 == 0x6da68f06 => "Bluetooth".into(),
            "explorer.exe" if id.guidItem.data1 == 0x7820ae78 => "Tháo thiết bị an toàn".into(),
            _ => tooltip
                .lines()
                .next()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| exe.trim_end_matches(".exe"))
                .to_owned(),
        };
        let image = format!("data:image/png;base64,{}", STANDARD.encode(data.bytes));
        entries.push(Entry {
            icon: TrayIcon { name, image },
            id,
            rect,
        });
    }
    entries.sort_by_cached_key(|e| e.icon.name.to_lowercase());
    entries
}
