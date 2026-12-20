pub mod audio;
pub mod config;
pub mod control;
pub mod desktop;
pub mod discord;
pub mod dock;
mod http;
pub mod hub;
pub mod launcher;
pub mod media;
pub mod running_apps;
pub mod services;
pub mod system_info;
pub mod system_monitor;
pub mod taskbar;
pub mod theme;
pub mod tray;
pub mod weather;
pub mod workspace;
pub mod youtube;

// Keep blocking WinRT/COM calls off the WebView thread. Balance apartment
// initialization on the same worker even when a Windows call fails.
async fn windows_task<T: Send + 'static>(
    job: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    use windows::Win32::System::WinRT::{RoInitialize, RoUninitialize, RO_INIT_MULTITHREADED};
    struct Apartment;
    impl Drop for Apartment {
        fn drop(&mut self) {
            unsafe { RoUninitialize() }
        }
    }
    tauri::async_runtime::spawn_blocking(move || {
        unsafe { RoInitialize(RO_INIT_MULTITHREADED) }
            .map_err(|_| "Windows không khởi tạo được dịch vụ".to_string())?;
        let _apartment = Apartment;
        job()
    })
    .await
    .map_err(|_| "Dịch vụ Windows chưa phản hồi".to_string())?
}
