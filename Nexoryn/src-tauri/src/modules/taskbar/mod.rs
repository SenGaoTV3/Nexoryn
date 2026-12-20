mod bars;
mod capture;
mod catalog;
pub mod overflow;
pub mod shortcuts;

use std::{
    os::windows::process::CommandExt,
    process::{Child, Command},
    sync::Mutex,
    time::Duration,
};
use windows::Win32::{
    Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE},
    System::Threading::{CreateEventW, SetEvent, CREATE_NO_WINDOW},
};

#[derive(Default)]
pub struct Taskbar(Mutex<Option<Watch>>);
struct Watch {
    child: Child,
    stop: usize,
    before: Vec<bars::Bar>,
}
impl Drop for Watch {
    fn drop(&mut self) {
        let event = HANDLE(self.stop as _);
        unsafe {
            let _ = SetEvent(event);
        }
        for _ in 0..50 {
            if self.child.try_wait().ok().flatten().is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        // Also covers the case where the helper itself was terminated.
        bars::restore(&self.before);
        unsafe {
            let _ = CloseHandle(event);
        }
    }
}
impl Taskbar {
    pub fn hide(&self) -> Result<(), String> {
        let mut guard = self
            .0
            .lock()
            .map_err(|_| "Không khóa được trạng thái taskbar")?;
        if guard.is_some() {
            return Ok(());
        }
        let before = bars::enumerate();
        if !before.iter().any(|bar| bar.visible) {
            return Err("Không tìm thấy taskbar đang hiện".into());
        }
        let exe = std::env::current_exe()
            .map_err(|e| e.to_string())?
            .with_file_name("nexoryn-guard.exe");
        let stop =
            unsafe { CreateEventW(None, true, false, bars::RESTORE) }.map_err(|e| e.to_string())?;
        if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
            unsafe {
                let _ = CloseHandle(stop);
            }
            return Err("Đã có phiên quản lý taskbar".into());
        }
        let child = Command::new(exe)
            .arg(std::process::id().to_string())
            .creation_flags(CREATE_NO_WINDOW.0)
            .spawn();
        let child = match child {
            Ok(c) => c,
            Err(e) => {
                unsafe {
                    let _ = CloseHandle(stop);
                }
                return Err(format!("Không chạy được tiến trình khôi phục: {e}"));
            }
        };
        let mut running = Watch {
            child,
            stop: stop.0 as usize,
            before,
        };
        for _ in 0..60 {
            std::thread::sleep(Duration::from_millis(20));
            if running
                .child
                .try_wait()
                .map_err(|e| e.to_string())?
                .is_some()
            {
                break;
            }
            let bars = bars::enumerate();
            if !bars.is_empty() && bars.iter().all(|b| !b.visible) {
                *guard = Some(running);
                return Ok(());
            }
        }
        Err("Không thể ẩn an toàn. Đã yêu cầu khôi phục taskbar.".into())
    }
    pub fn restore(&self) {
        if let Ok(mut guard) = self.0.lock() {
            drop(guard.take());
        }
    }
    pub fn finished(&self) -> bool {
        self.0
            .lock()
            .ok()
            .and_then(|mut w| w.as_mut()?.child.try_wait().ok().flatten())
            .is_some()
    }
}
