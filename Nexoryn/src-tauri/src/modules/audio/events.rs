use super::*;
use tauri::{AppHandle, Emitter};
use windows::core::implement;
use windows::Win32::Media::Audio::Endpoints::*;

#[implement(IAudioEndpointVolumeCallback)]
struct VolumeChanged(AppHandle);
impl IAudioEndpointVolumeCallback_Impl for VolumeChanged_Impl {
    fn OnNotify(&self, data: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> WinResult<()> {
        if let Some(v) = unsafe { data.as_ref() } {
            let _ = self
                .0
                .emit("level", (percent(v.fMasterVolume), v.bMuted.as_bool()));
        }
        Ok(())
    }
}
// Keep apartment-bound pointers on the sampling thread only.
pub struct Endpoint {
    volume: IAudioEndpointVolume,
    callback: IAudioEndpointVolumeCallback,
    peak: IAudioMeterInformation,
    id: String,
}
impl Endpoint {
    pub fn bind(app: &AppHandle) -> WinResult<Self> {
        unsafe {
            let devices: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let device = devices.GetDefaultAudioEndpoint(eRender, eMultimedia)?;
            let volume: IAudioEndpointVolume = device.Activate(CLSCTX_ALL, None)?;
            let peak: IAudioMeterInformation = device.Activate(CLSCTX_ALL, None)?;
            let callback: IAudioEndpointVolumeCallback = VolumeChanged(app.clone()).into();
            let id = take_string(device.GetId()?);
            volume.RegisterControlChangeNotify(&callback)?;
            Ok(Self {
                volume,
                peak,
                callback,
                id,
            })
        }
    }
    pub fn current(&self) -> bool {
        unsafe {
            let Ok(devices): WinResult<IMMDeviceEnumerator> =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
            else {
                return false;
            };
            devices
                .GetDefaultAudioEndpoint(eRender, eMultimedia)
                .and_then(|d| d.GetId())
                .is_ok_and(|s| take_string(s) == self.id)
        }
    }
    pub fn peak(&self) -> Option<u8> {
        unsafe { self.peak.GetPeakValue().ok().map(percent) }
    }
}
impl Drop for Endpoint {
    fn drop(&mut self) {
        unsafe {
            let _ = self.volume.UnregisterControlChangeNotify(&self.callback);
        }
    }
}
#[tauri::command]
pub async fn master_level(value: Option<u8>, muted: Option<bool>) -> Result<(u8, bool), String> {
    super::super::windows_task(move || unsafe {
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
            .map_err(|_| "Thiếu Core Audio")?;
        let device = devices
            .GetDefaultAudioEndpoint(eRender, eMultimedia)
            .map_err(|_| "Không có đầu ra")?;
        let volume: IAudioEndpointVolume = device
            .Activate(CLSCTX_ALL, None)
            .map_err(|_| "Không có âm lượng")?;
        if let Some(v) = value {
            volume
                .SetMasterVolumeLevelScalar(scalar(v.min(100)), null())
                .map_err(|_| "Không chỉnh được âm lượng")?
        }
        if let Some(m) = muted {
            volume
                .SetMute(m, null())
                .map_err(|_| "Không thể tắt tiếng")?
        }
        Ok((
            percent(volume.GetMasterVolumeLevelScalar().map_err(|_| "N/A")?),
            volume.GetMute().map_err(|_| "N/A")?.as_bool(),
        ))
    })
    .await
}
