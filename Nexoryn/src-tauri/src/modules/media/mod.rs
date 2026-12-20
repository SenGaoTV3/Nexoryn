pub mod lyrics;
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};
use std::{
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};
use windows::{
    core::Result as WinResult,
    Media::Control::{
        GlobalSystemMediaTransportControlsSession as Session,
        GlobalSystemMediaTransportControlsSessionManager as Manager,
        GlobalSystemMediaTransportControlsSessionMediaProperties as Properties,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
    },
    Storage::Streams::DataReader,
};

#[derive(Default)]
pub struct Media(Mutex<Option<Manager>>, Mutex<shared::Cache>);
mod shared;
impl Media {
    pub fn release(&self) {
        if let Ok(mut cache) = self.1.lock() {
            *cache = shared::Cache::default();
            if let Ok(mut manager) = self.0.lock() {
                *manager = None
            }
            super::system_monitor::runtime::PLAYING
                .store(false, std::sync::atomic::Ordering::Relaxed);
        }
    }
}
impl Media {
    fn session(&self) -> Result<Option<Session>, String> {
        let mut manager = self.0.lock().map_err(|_| "SMTC chưa sẵn sàng")?;
        if manager.is_none() {
            *manager = Some(
                Manager::RequestAsync()
                    .and_then(|op| op.join())
                    .map_err(|_| "Không có quyền truy cập SMTC")?,
            );
        }
        let mgr = manager.as_ref().unwrap();
        // During the isolated browser test never start, pause, or seek a user's session.
        #[cfg(debug_assertions)]
        if std::env::var("NEXORYN_TEST").is_ok_and(|v| v.starts_with("fixture")) {
            let list = mgr
                .GetSessions()
                .map_err(|_| "Không đọc được danh sách phiên")?;
            for index in 0..list.Size().unwrap_or(0) {
                let Ok(s) = list.GetAt(index) else { continue };
                let source = s.SourceAppUserModelId().unwrap_or_default().to_string();
                if source.to_lowercase().contains("-test.html.testchrome.") {
                    return Ok(Some(s));
                }
            }
            return Ok(None);
        }
        if let Ok(session) = mgr.GetCurrentSession() {
            return Ok(Some(session));
        }
        // Windows returns a null object if there is no current session.
        match mgr.GetSessions() {
            Ok(list) => Ok(list.GetAt(0).ok()),
            Err(_) => {
                *manager = None;
                Err("Không đọc được phiên phát".into())
            }
        }
    }
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    id: String,
    source: String,
    title: String,
    artist: String,
    album: String,
    cover: Option<String>,
    playing: bool,
    rate: f64,
    position: i64,
    duration: i64,
    stamp: i64,
    previous: bool,
    next: bool,
    toggle: bool,
    seek: bool,
    min: i64,
    max: i64,
}

fn thumbnail(props: &Properties) -> WinResult<Option<String>> {
    let stream = props.Thumbnail()?.OpenReadAsync()?.join()?;
    let len = stream.Size()?;
    if len == 0 || len > 2 * 1024 * 1024 {
        return Ok(None);
    }
    let reader = DataReader::CreateDataReader(&stream.GetInputStreamAt(0)?)?;
    let n = reader.LoadAsync(len as u32)?.join()?;
    let mut bytes = vec![0; n as usize];
    reader.ReadBytes(&mut bytes)?;
    let _ = reader.Close();
    let _ = stream.Close();
    let mime = match bytes.as_slice() {
        [0x89, b'P', b'N', b'G', ..] => "image/png",
        [0xff, 0xd8, ..] => "image/jpeg",
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => "image/webp",
        [b'B', b'M', ..] => "image/bmp",
        _ => return Ok(None),
    };
    Ok(Some(format!(
        "data:{mime};base64,{}",
        STANDARD.encode(bytes)
    )))
}

fn ms_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}
fn project(position: i64, elapsed: i64, rate: f64, playing: bool, duration: i64) -> i64 {
    let advance = if playing {
        (elapsed.max(0) as f64 * rate) as i64
    } else {
        0
    };
    position.saturating_add(advance).clamp(0, duration.max(0))
}
fn read(session: &Session, known: &str) -> WinResult<Track> {
    let props = session.TryGetMediaPropertiesAsync()?.join()?;
    let info = session.GetPlaybackInfo()?;
    let controls = info.Controls()?;
    let playing = info.PlaybackStatus()? == Status::Playing;
    let rate = info
        .PlaybackRate()
        .and_then(|v| v.Value())
        .ok()
        .filter(|r| r.is_finite() && *r > 0.)
        .unwrap_or(1.);
    let source = session.SourceAppUserModelId()?.to_string();
    let title = props.Title().unwrap_or_default().to_string();
    let artist = props.Artist().unwrap_or_default().to_string();
    let album = props.AlbumTitle().unwrap_or_default().to_string();
    let id = serde_json::json!([
        source,
        title,
        artist,
        album,
        props.TrackNumber().unwrap_or_default()
    ])
    .to_string();
    // At most one thumbnail travels to the UI per track; no disk cache.
    let cover = if id != known {
        thumbnail(&props).ok().flatten()
    } else {
        None
    };
    let (mut position, mut duration, mut min, mut max) = (0, 0, 0, 0);
    let stamp = ms_now();
    if let Ok(t) = session.GetTimelineProperties() {
        let start = t.StartTime()?.Duration / 10000;
        duration = (t.EndTime()?.Duration / 10000 - start).max(0);
        min = (t.MinSeekTime()?.Duration / 10000 - start).clamp(0, duration);
        max = (t.MaxSeekTime()?.Duration / 10000 - start).clamp(0, duration);
        if max == 0 {
            max = duration
        }
        // Windows DateTime ticks start in 1601. The SMTC position is a sample
        // at LastUpdatedTime, not necessarily the current playback time.
        let updated = t.LastUpdatedTime()?.UniversalTime / 10000 - 11644473600000;
        let elapsed = if updated > 0 { stamp - updated } else { 0 };
        position = project(
            t.Position()?.Duration / 10000 - start,
            elapsed,
            rate,
            playing,
            duration,
        );
    }
    let toggle = controls.IsPlayPauseToggleEnabled()?
        || if playing {
            controls.IsPauseEnabled()?
        } else {
            controls.IsPlayEnabled()?
        };
    Ok(Track {
        id,
        title,
        artist,
        source,
        album,
        cover,
        playing,
        rate,
        stamp,
        position,
        duration,
        min,
        max,
        seek: controls.IsPlaybackPositionEnabled()? && max > min,
        previous: controls.IsPreviousEnabled()?,
        next: controls.IsNextEnabled()?,
        toggle,
    })
}

#[tauri::command]
pub async fn media_state(app: tauri::AppHandle, known: String) -> Result<Option<Track>, String> {
    use tauri::Manager;
    super::windows_task(move || {
        let service = app.state::<Media>();
        let mut cache = service.1.lock().map_err(|_| "SMTC bận")?;
        cache.get(&service, &app, known)
    })
    .await
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Control {
    Play,
    Pause,
    Previous,
    Next,
    Seek,
}

fn control(s: &Session, id: &str, action: Control, position: i64) -> WinResult<bool> {
    let t = read(s, id)?;
    if t.id != id {
        return Ok(false);
    }
    let controls = s.GetPlaybackInfo()?.Controls()?;
    match action {
        Control::Play if !t.playing && controls.IsPlayEnabled()? => s.TryPlayAsync()?,
        Control::Pause if t.playing && controls.IsPauseEnabled()? => s.TryPauseAsync()?,
        Control::Play if !t.playing && t.toggle => s.TryTogglePlayPauseAsync()?,
        Control::Pause if t.playing && t.toggle => s.TryTogglePlayPauseAsync()?,
        Control::Previous if t.previous => s.TrySkipPreviousAsync()?,
        Control::Next if t.next => s.TrySkipNextAsync()?,
        Control::Seek if t.seek => {
            let start = s.GetTimelineProperties()?.StartTime()?.Duration;
            s.TryChangePlaybackPositionAsync(
                start.saturating_add(position.clamp(t.min, t.max).saturating_mul(10000)),
            )?
        }
        _ => return Ok(false),
    }
    .join()
}

#[tauri::command]
pub async fn media_control(
    app: tauri::AppHandle,
    id: String,
    action: Control,
    position: i64,
) -> Result<(), String> {
    use tauri::Manager;
    super::windows_task(move || {
        let Some(session) = app.state::<Media>().session()? else {
            return Err("Phiên đã đóng".into());
        };
        if control(&session, &id, action, position).unwrap_or(false) {
            shared::invalidate(&app);
            Ok(())
        } else {
            Err("Nguồn phát không nhận thao tác này".into())
        }
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timeline_respects_pause_rate_and_bounds() {
        assert_eq!(project(12000, 1500, 1.5, true, 60000), 14250);
        assert_eq!(project(12000, 9000, 1., false, 60000), 12000);
        assert_eq!(project(12000, -3000, 1., true, 60000), 12000);
        assert_eq!(project(59000, 4000, 1., true, 60000), 60000);
    }
}
