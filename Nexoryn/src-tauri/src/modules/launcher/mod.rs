use super::hub::{self, Action};
use std::{
    collections::BTreeMap,
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
};
use tauri::{AppHandle, Emitter, Manager};
use windows::{
    core::{w, HSTRING},
    Win32::{
        System::Com::*,
        UI::{Shell::*, WindowsAndMessaging::SW_SHOWNORMAL},
    },
};

#[derive(Clone, serde::Serialize)]
pub struct Entry {
    name: String,
    #[serde(skip)]
    target: String,
}
#[derive(Default)]
pub struct Catalog {
    entries: Mutex<Vec<Entry>>,
    scanning: AtomicBool,
}
type Index = BTreeMap<String, Entry>;

fn insert(map: &mut Index, name: String, target: String) {
    let key = name.to_lowercase();
    if !key.is_empty() && !key.starts_with("uninstall") && !key.starts_with("gỡ cài đặt") {
        map.entry(key).or_insert(Entry { name, target });
    }
}

fn scan_links(dir: &Path, map: &mut Index, depth: u8) {
    if depth == 0 {
        return;
    }
    let Ok(files) = dir.read_dir() else { return };
    for file in files.flatten() {
        let path = file.path();
        let Ok(kind) = file.file_type() else { continue };
        if kind.is_dir() {
            scan_links(&path, map, depth - 1)
        } else if kind.is_file()
            && path
                .extension()
                .is_some_and(|v| v.eq_ignore_ascii_case("lnk"))
        {
            if let Some(name) = path.file_stem() {
                insert(
                    map,
                    name.to_string_lossy().into_owned(),
                    path.to_string_lossy().into_owned(),
                );
            }
        }
    }
}

fn shell_name(item: &IShellItem, kind: SIGDN) -> Option<String> {
    unsafe {
        let raw = item.GetDisplayName(kind).ok()?;
        let s = raw.to_string().ok();
        CoTaskMemFree(Some(raw.0.cast()));
        s
    }
}
fn scan_shell(map: &mut Index) -> windows::core::Result<()> {
    // Explorer's virtual Applications folder includes packaged Windows apps.
    unsafe {
        let folder: IShellItem = SHCreateItemFromParsingName(w!("shell:AppsFolder"), None)?;
        let items: IEnumShellItems = folder.BindToHandler(None, &BHID_EnumItems)?;
        let mut slot = [None];
        while items.Next(&mut slot, None).is_ok() {
            let Some(item) = slot[0].take() else { break };
            if let (Some(name), Some(id)) = (
                shell_name(&item, SIGDN_NORMALDISPLAY),
                shell_name(&item, SIGDN_PARENTRELATIVEPARSING),
            ) {
                if !id.is_empty() {
                    insert(map, name, format!(r"shell:AppsFolder\{id}"))
                }
            }
        }
    }
    Ok(())
}
fn scan() -> Vec<Entry> {
    let mut map = Index::new();
    for base in ["APPDATA", "PROGRAMDATA"] {
        if let Some(path) = std::env::var_os(base) {
            scan_links(
                &Path::new(&path).join(r"Microsoft\Windows\Start Menu\Programs"),
                &mut map,
                12,
            );
        }
    }
    unsafe {
        if CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok() {
            let _ = scan_shell(&mut map);
            CoUninitialize();
        }
    }
    map.into_values().collect()
}
pub fn refresh(app: AppHandle) {
    if app.state::<Catalog>().scanning.swap(true, Ordering::AcqRel) {
        return;
    }
    std::thread::spawn(move || {
        let entries = scan();
        let state = app.state::<Catalog>();
        if let Ok(mut cache) = state.entries.lock() {
            *cache = entries;
        }
        state.scanning.store(false, Ordering::Release);
        for name in ["launcher", "desktop", "settings"] {
            let _ = app.emit_to(name, "catalog-ready", ());
        }
    });
}
#[tauri::command]
pub fn catalog(state: tauri::State<'_, Catalog>) -> Result<Vec<Entry>, String> {
    state
        .entries
        .lock()
        .map(|c| c.clone())
        .map_err(|_| "Chưa đọc được danh sách ứng dụng".into())
}
#[tauri::command]
pub async fn shortcut_icon(app: AppHandle, name: String) -> Option<String> {
    let state = app.state::<Catalog>();
    let target = state
        .entries
        .lock()
        .ok()?
        .iter()
        .find(|e| e.name == name)?
        .target
        .clone();
    tauri::async_runtime::spawn_blocking(move || unsafe {
        let com = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        let mut info = SHFILEINFOW::default();
        let ok = SHGetFileInfoW(
            &HSTRING::from(target),
            Default::default(),
            Some(&mut info),
            std::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        );
        let icon = if ok != 0 && !info.hIcon.is_invalid() {
            let result = super::running_apps::image::encode(info.hIcon);
            let _ = windows::Win32::UI::WindowsAndMessaging::DestroyIcon(info.hIcon);
            result
        } else {
            None
        };
        if com {
            CoUninitialize()
        }
        icon
    })
    .await
    .ok()
    .flatten()
}
#[tauri::command]
pub fn launch(app: AppHandle, window: tauri::WebviewWindow, name: String) -> Result<(), String> {
    // Only resolve a name already in our native catalog. Never execute typed input.
    let state = app.state::<Catalog>();
    let entry = state
        .entries
        .lock()
        .map_err(|_| "Thử lại sau")?
        .iter()
        .find(|e| e.name == name)
        .cloned()
        .ok_or("Ứng dụng không còn trong danh sách")?;
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &HSTRING::from(entry.target),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
    if result.0 as isize <= 32 {
        return Err("Windows không mở được ứng dụng này.".into());
    }
    if window.label() == "launcher" {
        hub::dispatch_from(&app, "launcher", Action::Compact);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_catalog() {
        let items = scan();
        println!(
            "{} apps, {} packaged/shell entries",
            items.len(),
            items
                .iter()
                .filter(|e| e.target.starts_with("shell:"))
                .count()
        );
        assert!(!items.is_empty());
        assert!(items
            .windows(2)
            .all(|pair| pair[0].name.to_lowercase() < pair[1].name.to_lowercase()));
        assert!(serde_json::to_value(&items[0])
            .unwrap()
            .get("target")
            .is_none());
    }
}
