//! Register only the persistent strip with Explorer. Do not overwrite the
//! system work area: other appbars (and the native taskbar) own their edges.
use std::cell::Cell;
use tauri::{Manager, WebviewWindow};
use windows::{
    core::w,
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM},
        Graphics::Gdi::{
            GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
        },
        UI::{Shell::*, WindowsAndMessaging::*},
    },
};

#[derive(Default, Copy, Clone)]
struct Registration {
    callback: u32,
    restart: u32,
    enabled: bool,
    registered: bool,
    busy: bool,
    extra: i32,
}
thread_local! {static APP:std::cell::RefCell<Option<tauri::AppHandle>>=const{std::cell::RefCell::new(None)};static BAR:Cell<Registration>=Cell::new(Registration::default());}
fn data(hwnd: HWND) -> APPBARDATA {
    APPBARDATA {
        cbSize: std::mem::size_of::<APPBARDATA>() as u32,
        hWnd: hwnd,
        uEdge: ABE_TOP,
        uCallbackMessage: BAR.get().callback,
        ..Default::default()
    }
}
unsafe fn remove(hwnd: HWND) {
    let old = BAR.replace(Registration {
        enabled: false,
        registered: false,
        ..BAR.get()
    });
    if old.registered {
        SHAppBarMessage(ABM_REMOVE, &mut data(hwnd));
    }
}
unsafe fn arrange(hwnd: HWND) {
    let old = BAR.get();
    if !old.enabled || old.busy {
        return;
    }
    BAR.set(Registration { busy: true, ..old });
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let mut rect = RECT::default();
    let mut request = data(hwnd);
    if GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut info).as_bool()
        && GetWindowRect(hwnd, &mut rect).is_ok()
    {
        let height = rect.bottom - rect.top - old.extra;
        if !old.registered && SHAppBarMessage(ABM_NEW, &mut request) != 0 {
            BAR.set(Registration {
                registered: true,
                ..BAR.get()
            });
        }
        if BAR.get().registered && height > 0 {
            request.rc = info.rcMonitor;
            request.rc.bottom = request.rc.top + height;
            SHAppBarMessage(ABM_QUERYPOS, &mut request);
            request.rc.bottom = request.rc.top + height;
            SHAppBarMessage(ABM_SETPOS, &mut request);
            let mut r = request.rc;
            r.bottom += old.extra;
            if rect != r {
                let _ = SetWindowPos(
                    hwnd,
                    None,
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SWP_NOACTIVATE | SWP_NOZORDER,
                );
            }
        }
    }
    BAR.set(Registration {
        busy: false,
        ..BAR.get()
    });
}
unsafe extern "system" fn proc(
    hwnd: HWND,
    msg: u32,
    wp: WPARAM,
    lp: LPARAM,
    _: usize,
    _: usize,
) -> LRESULT {
    let s = BAR.get();
    if msg == WM_NCDESTROY || msg == WM_DESTROY {
        remove(hwnd);
        if msg == WM_NCDESTROY {
            let _ = RemoveWindowSubclass(hwnd, Some(proc), 1);
        }
    } else if msg == s.restart && msg != 0 {
        BAR.set(Registration {
            registered: false,
            ..s
        });
        arrange(hwnd);
    } else if msg == s.callback && msg != 0 {
        if wp.0 == ABN_POSCHANGED as usize {
            arrange(hwnd);
        }
        return LRESULT(0);
    }
    if msg == WM_POWERBROADCAST || msg == WM_TIMECHANGE {
        crate::modules::system_monitor::runtime::wake()
    }
    if matches!(msg, WM_DISPLAYCHANGE | WM_DPICHANGED)
        || msg == s.restart
        || (msg == WM_POWERBROADCAST && wp.0 == 18)
    {
        APP.with_borrow(|app| {
            if let Some(a) = app {
                super::dispatch(a, super::Action::Reflow)
            }
        })
    }
    let result = DefSubclassProc(hwnd, msg, wp, lp);
    if matches!(msg, WM_DISPLAYCHANGE | WM_DPICHANGED) {
        arrange(hwnd)
    }
    result
}
pub fn extension(w: &WebviewWindow, extra: i32) -> tauri::Result<()> {
    w.run_on_main_thread(move || BAR.set(Registration { extra, ..BAR.get() }))
}
pub fn install(w: &WebviewWindow) -> tauri::Result<()> {
    APP.replace(Some(w.app_handle().clone()));
    let hwnd = w.hwnd()?;
    unsafe {
        let callback = RegisterWindowMessageW(w!("Nexoryn.AppBar.v1"));
        let restart = RegisterWindowMessageW(w!("TaskbarCreated"));
        BAR.set(Registration {
            callback,
            restart,
            ..Default::default()
        });
        SetWindowSubclass(hwnd, Some(proc), 1, 0)
            .ok()
            .map_err(std::io::Error::from)?;
    }
    Ok(())
}
pub fn reserve(w: &WebviewWindow, enabled: bool) -> tauri::Result<()> {
    let handle = w.hwnd()?.0 as usize;
    w.run_on_main_thread(move || unsafe {
        let hwnd = HWND(handle as _);
        if enabled {
            BAR.set(Registration {
                enabled: true,
                ..BAR.get()
            });
            arrange(hwnd);
        } else {
            remove(hwnd)
        }
    })
}
