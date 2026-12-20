use super::http::fetch;
use serde_json::{json, Value};
use std::{
    sync::Mutex,
    time::{Duration, Instant},
};

// A single shared report serves the strip and detail panel.
struct Cached {
    city: String,
    time: Instant,
    report: Value,
}
static CACHE: Mutex<Option<Cached>> = Mutex::new(None);
#[tauri::command]
pub async fn weather(city: String, refresh: Option<bool>) -> Result<Value, String> {
    if city.trim().is_empty() || city.chars().count() > 80 {
        return Err("Địa điểm không hợp lệ".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        let mut cache = CACHE
            .lock()
            .map_err(|_| "Không đọc được thời tiết".to_string())?;
        if let Some(saved) = cache.as_ref() {
            if saved.city == city
                && !refresh.unwrap_or(false)
                && saved.time.elapsed() < Duration::from_secs(14 * 60)
            {
                return Ok(saved.report.clone());
            }
        }
        let report = forecast(&city)?;
        *cache = Some(Cached {
            city,
            time: Instant::now(),
            report: report.clone(),
        });
        Ok(report)
    })
    .await
    .map_err(|_| "Không tải được thời tiết".to_string())?
}
fn forecast(city: &str) -> Result<Value, String> {
    #[cfg(debug_assertions)]
    if std::env::var("NEXORYN_TEST").as_deref() == Ok("weather-offline") {
        return Err(std::io::Error::from(std::io::ErrorKind::NetworkUnreachable).to_string());
    }
    let places = fetch(
        "https://geocoding-api.open-meteo.com/v1/search",
        &[("name", city), ("count", "1"), ("language", "vi")],
    )?;
    let p = &places["results"][0];
    if p.is_null() {
        return Err("Không tìm thấy địa điểm".into());
    }
    let day = fetch(
        "https://api.open-meteo.com/v1/forecast",
        &[
            ("latitude", &p["latitude"].to_string()),
            ("longitude", &p["longitude"].to_string()),
            ("timezone", "auto"),
            ("forecast_days", "2"),
            ("current", "temperature_2m,weather_code,is_day,relative_humidity_2m,apparent_temperature,surface_pressure,wind_speed_10m,wind_direction_10m,wind_gusts_10m,precipitation,cloud_cover,visibility,uv_index"),
            ("hourly", "temperature_2m,weather_code,is_day,precipitation_probability"),
            ("daily", "temperature_2m_min,temperature_2m_max,weather_code,precipitation_probability_max,uv_index_max,sunrise,sunset"),
        ],
    )?;
    if !day["current"]["temperature_2m"].is_number() {
        return Err("Thiếu dữ liệu thời tiết".into());
    }
    Ok(
        json!({"city":p["name"],"current":day["current"],"hourly":day["hourly"],"daily":day["daily"]}),
    )
}
