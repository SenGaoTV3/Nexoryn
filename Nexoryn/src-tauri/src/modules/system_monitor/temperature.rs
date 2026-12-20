use serde::Serialize;
use windows::{
    core::{w, PCWSTR},
    Win32::System::Performance::*,
};
use winreg::{enums::HKEY_CURRENT_USER, RegKey};

#[derive(Serialize)]
pub struct Reading {
    source: String,
    celsius: f64,
    cpu: bool,
}

fn plausible(c: f64) -> bool {
    (-30.0..=130.0).contains(&c)
}

// Some machines expose no package sensor to normal user processes.
// Prefer explicitly labelled sensors shared by HWiNFO if available.
fn package() -> Option<Reading> {
    let sensors = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(r"Software\HWiNFO64\VSB")
        .ok()?;
    for (key, _) in sensors.enum_values().flatten() {
        let Some(i) = key.strip_prefix("Label") else {
            continue;
        };
        let Ok(name) = sensors.get_value::<String, _>(&key) else {
            continue;
        };
        if !matches!(
            name.trim().to_ascii_lowercase().as_str(),
            "cpu package" | "cpu (tctl/tdie)" | "cpu die (average)"
        ) {
            continue;
        }
        let Ok(text) = sensors.get_value::<String, _>(format!("Value{i}")) else {
            continue;
        };
        let Some(num) = text.trim().strip_suffix("°C") else {
            continue;
        };
        let Ok(celsius) = num.trim().replace(',', ".").parse::<f64>() else {
            continue;
        };
        if plausible(celsius) {
            return Some(Reading {
                source: name,
                celsius,
                cpu: true,
            });
        }
    }
    None
}

fn zone(name: &str, raw: f64) -> Option<Reading> {
    // PDH high-precision thermal readings are in tenths of a kelvin.
    let celsius = raw / 10.0 - 273.15;
    let source = name.rsplit('.').next()?.to_ascii_uppercase();
    if !plausible(celsius) || source.is_empty() || source == "_TOTAL" {
        return None;
    }
    let cpu = source.starts_with("CPU") || source.starts_with("TCPU");
    Some(Reading {
        source,
        celsius,
        cpu,
    })
}

fn thermal() -> Option<Reading> {
    unsafe {
        let mut query = PDH_HQUERY::default();
        if PdhOpenQueryW(PCWSTR::null(), 0, &mut query) != 0 {
            return None;
        }
        let result = sample(query);
        PdhCloseQuery(query);
        result
    }
}

unsafe fn sample(query: PDH_HQUERY) -> Option<Reading> {
    let mut counter = PDH_HCOUNTER::default();
    if PdhAddEnglishCounterW(
        query,
        w!("\\Thermal Zone Information(*)\\High Precision Temperature"),
        0,
        &mut counter,
    ) != 0
        || PdhCollectQueryData(query) != 0
    {
        return None;
    }
    let (mut bytes, mut count) = (0, 0);
    if PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut bytes, &mut count, None)
        != PDH_MORE_DATA
        || bytes == 0
        || bytes > 1024 * 1024
    {
        return None;
    }
    // PDH appends the instance strings after the aligned array of records.
    let mut buf = vec![
        PDH_FMT_COUNTERVALUE_ITEM_W::default();
        (bytes as usize).div_ceil(std::mem::size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>())
    ];
    if PdhGetFormattedCounterArrayW(
        counter,
        PDH_FMT_DOUBLE,
        &mut bytes,
        &mut count,
        Some(buf.as_mut_ptr()),
    ) != 0
    {
        return None;
    }
    buf.iter()
        .take(count as usize)
        .filter_map(|item| {
            if item.FmtValue.CStatus > 1 || item.szName.is_null() {
                return None;
            }
            zone(
                &item.szName.to_string().ok()?,
                item.FmtValue.Anonymous.doubleValue,
            )
        })
        .max_by_key(|r| (r.cpu, r.source == "TZ01"))
}

#[tauri::command]
pub async fn read_temperature() -> Option<Reading> {
    tauri::async_runtime::spawn_blocking(|| package().or_else(thermal))
        .await
        .ok()
        .flatten()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn generic_thermal_zone_is_not_a_cpu_sensor() {
        let reading = zone(r"\_TZ.TZ01", 3422.).unwrap();
        assert!(!reading.cpu);
        assert!((reading.celsius - 69.05).abs() < 0.001);
        assert!(zone("CPU0", 3400.).unwrap().cpu);
        assert!(zone("TZ01", 0.).is_none());
    }
}
