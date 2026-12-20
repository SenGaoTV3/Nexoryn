use std::cell::RefCell;
use tauri::{AppHandle, Emitter};
use windows::Win32::{
    Foundation::HWND,
    UI::{Accessibility::*, WindowsAndMessaging::*},
};

// Out-of-context WinEvents run on the installing GUI thread. No code in other processes.
thread_local! {
 static LISTENER:RefCell<Option<(AppHandle,HWINEVENTHOOK)>>=const{RefCell::new(None)};
}
unsafe extern "system" fn changed(
    _: HWINEVENTHOOK,
    _: u32,
    _: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    LISTENER.with_borrow(|s| {
        if let Some((app, _)) = s {
            let _ = app.emit_to("hub", "window-dirty", ());
            super::super::system_monitor::runtime::wake();
        }
    });
}
pub fn sync(app: &AppHandle, active: bool) {
    let a = app.clone();
    let _ = app.run_on_main_thread(move || {
        LISTENER.with_borrow_mut(|slot| unsafe {
            if active && slot.is_none() {
                let handle = SetWinEventHook(
                    EVENT_SYSTEM_FOREGROUND,
                    EVENT_SYSTEM_FOREGROUND,
                    None,
                    Some(changed),
                    0,
                    0,
                    WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
                );
                if !handle.is_invalid() {
                    *slot = Some((a, handle))
                }
            }
            if !active {
                if let Some((_, handle)) = slot.take() {
                    let _ = UnhookWinEvent(handle);
                }
            }
        })
    });
}
