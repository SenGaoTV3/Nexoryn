pub mod events;
use std::{path::Path, ptr::null};
use windows::{
    core::{Interface, Result as WinResult, PWSTR},
    Win32::{
        Foundation::CloseHandle,
        Media::Audio::{Endpoints::IAudioEndpointVolume, *},
        System::{
            Com::*,
            Threading::{
                OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
                PROCESS_QUERY_LIMITED_INFORMATION,
            },
        },
    },
};

#[derive(serde::Serialize)]
pub struct Channel {
    id: String,
    name: String,
    volume: u8,
    muted: bool,
}
#[derive(serde::Deserialize)]
pub struct Edit {
    id: String,
    volume: Option<u8>,
    muted: Option<bool>,
}

fn label(pid: u32) -> String {
    if pid == 0 {
        return "Âm thanh hệ thống".into();
    }
    unsafe {
        if let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
            let mut buf = [0u16; 1024];
            let mut n = buf.len() as u32;
            let result = QueryFullProcessImageNameW(
                process,
                PROCESS_NAME_WIN32,
                PWSTR(buf.as_mut_ptr()),
                &mut n,
            );
            let _ = CloseHandle(process);
            if result.is_ok() {
                let path = String::from_utf16_lossy(&buf[..n as usize]);
                if let Some(stem) = Path::new(&path).file_stem() {
                    return stem.to_string_lossy().into_owned();
                }
            }
        }
    }
    format!("Ứng dụng {pid}")
}

fn take_string(raw: PWSTR) -> String {
    unsafe {
        let s = raw.to_string().unwrap_or_default();
        CoTaskMemFree(Some(raw.0.cast()));
        s
    }
}
fn scalar(value: u8) -> f32 {
    value.min(100) as f32 / 100.
}
fn percent(value: f32) -> u8 {
    (value.clamp(0., 1.) * 100.).round() as u8
}

// Enumerate the current render endpoint on each request. Never keep stale
// COM handles when a headset disconnects or Windows changes the default.
fn mixer(edit: Option<&Edit>) -> WinResult<Vec<Channel>> {
    unsafe {
        let endpoints: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let device = endpoints.GetDefaultAudioEndpoint(eRender, eMultimedia)?;
        let master: IAudioEndpointVolume = device.Activate(CLSCTX_ALL, None)?;
        let id = format!("master:{}", take_string(device.GetId()?));
        if let Some(e) = edit.filter(|e| e.id == id) {
            if let Some(v) = e.volume {
                master.SetMasterVolumeLevelScalar(scalar(v), null())?
            }
            if let Some(m) = e.muted {
                master.SetMute(m, null())?
            }
        }
        let mut rows = vec![Channel {
            id,
            name: "Âm lượng tổng".into(),
            volume: percent(master.GetMasterVolumeLevelScalar()?),
            muted: master.GetMute()?.as_bool(),
        }];
        let Ok(manager): WinResult<IAudioSessionManager2> = device.Activate(CLSCTX_ALL, None)
        else {
            return Ok(rows);
        };
        let Ok(sessions) = manager.GetSessionEnumerator() else {
            return Ok(rows);
        };
        for i in 0..sessions.GetCount().unwrap_or(0) {
            let Ok(session) = sessions.GetSession(i) else {
                continue;
            };
            if session.GetState().ok() == Some(AudioSessionStateExpired) {
                continue;
            }
            let Ok(detail) = session.cast::<IAudioSessionControl2>() else {
                continue;
            };
            let Ok(audio) = session.cast::<ISimpleAudioVolume>() else {
                continue;
            };
            let Ok(raw) = detail.GetSessionInstanceIdentifier() else {
                continue;
            };
            let id = take_string(raw);
            if id.is_empty() {
                continue;
            }
            if let Some(e) = edit.filter(|e| e.id == id) {
                if let Some(v) = e.volume {
                    audio.SetMasterVolume(scalar(v), null())?
                }
                if let Some(m) = e.muted {
                    audio.SetMute(m, null())?
                }
            }
            let (Ok(volume), Ok(muted)) = (audio.GetMasterVolume(), audio.GetMute()) else {
                continue;
            };
            let name = detail
                .GetProcessId()
                .map(label)
                .unwrap_or_else(|_| "Ứng dụng".into());
            rows.push(Channel {
                id,
                name,
                volume: percent(volume),
                muted: muted.as_bool(),
            });
        }
        rows[1..].sort_by(|a, b| a.name.cmp(&b.name).then(a.id.cmp(&b.id)));
        Ok(rows)
    }
}

#[tauri::command]
pub async fn audio_channels(edit: Option<Edit>) -> Result<Vec<Channel>, String> {
    super::windows_task(move || {
        #[cfg(debug_assertions)]
        if std::env::var("NEXORYN_TEST").as_deref() == Ok("fixture-offline") {
            return Err("Chưa có thiết bị âm thanh".into());
        }
        let channels = mixer(edit.as_ref()).map_err(|_| "Không truy cập được thiết bị âm thanh")?;
        if edit.is_some_and(|e| !channels.iter().any(|c| c.id == e.id)) {
            return Err("Phiên âm thanh đã đóng".into());
        }
        Ok(channels)
    })
    .await
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn volume_roundtrip() {
        for i in 0..=100 {
            assert_eq!(percent(scalar(i)), i)
        }
        assert_eq!(percent(scalar(255)), 100);
    }
}
