use serde_json::{json, Value};
use std::collections::HashMap;
use winreg::{enums::HKEY_LOCAL_MACHINE, RegKey};
use wmi::{Variant, WMIConnection};

// Read a snapshot on demand. A missing WMI provider only affects its own rows.
fn read_specs() -> Result<Value, String> {
    let wmi = WMIConnection::new().map_err(|_| "Không mở được dịch vụ WMI của Windows")?;
    let query =
        |sql: &str| -> Vec<HashMap<String, Variant>> { wmi.raw_query(sql).unwrap_or_default() };
    let version = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
        .ok();
    let release = version
        .as_ref()
        .and_then(|k| k.get_value::<String, _>("DisplayVersion").ok());
    let revision = version
        .as_ref()
        .and_then(|k| k.get_value::<u32, _>("UBR").ok());
    Ok(json!({
        "release": release,
        "revision": revision,
        "os": query("SELECT Caption, OSArchitecture, BuildNumber, TotalVisibleMemorySize, FreePhysicalMemory FROM Win32_OperatingSystem"),
        "computer": query("SELECT Manufacturer, Model FROM Win32_ComputerSystem"),
        "cpu": query("SELECT Name, NumberOfCores, NumberOfLogicalProcessors FROM Win32_Processor"),
        "gpu": query("SELECT Name, DriverVersion, CurrentHorizontalResolution, CurrentVerticalResolution, CurrentRefreshRate FROM Win32_VideoController"),
        "ram": query("SELECT Capacity, Manufacturer, ConfiguredClockSpeed, SMBIOSMemoryType FROM Win32_PhysicalMemory"),
        "board": query("SELECT Manufacturer, Product FROM Win32_BaseBoard"),
        "bios": query("SELECT SMBIOSBIOSVersion FROM Win32_BIOS"),
        "disks": query("SELECT Model, Size FROM Win32_DiskDrive"),
        "volumes": query("SELECT DeviceID, FileSystem, Size, FreeSpace FROM Win32_LogicalDisk WHERE DriveType=3"),
    }))
}

#[tauri::command]
pub async fn system_info(
    window: tauri::WebviewWindow,
    refresh: Option<bool>,
) -> Result<Value, String> {
    if window.label() != "specs" {
        return Err("Chỉ đọc được từ bảng thông tin máy tính".into());
    }
    super::windows_task(move || {
        static CACHE: std::sync::Mutex<Option<(Value, std::time::Instant)>> =
            std::sync::Mutex::new(None);
        let mut saved = CACHE.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((data, time)) = saved.as_ref() {
            if refresh != Some(true) && time.elapsed().as_secs() < 45 {
                return Ok(data.clone());
            }
        }
        let result = read_specs()?;
        *saved = Some((result.clone(), std::time::Instant::now()));
        Ok(result)
    })
    .await
}

#[cfg(test)]
mod tests {
    #[test]
    #[ignore = "requires a Windows desktop with WMI"]
    fn live_inventory() {
        let info = super::read_specs().unwrap();
        for (group, field) in [
            ("os", "Caption"),
            ("computer", "Model"),
            ("cpu", "Name"),
            ("gpu", "Name"),
            ("ram", "Capacity"),
            ("volumes", "Size"),
            ("disks", "Model"),
        ] {
            assert!(!info[group][0][field].is_null(), "missing {group}.{field}");
        }
    }
}
