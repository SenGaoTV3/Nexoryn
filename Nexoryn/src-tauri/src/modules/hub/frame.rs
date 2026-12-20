//! Tao may restore its cached overlapped-window styles on show, focus or
//! topmost changes. Keep the strip, desktop and Docks frameless for their lifetime.
use tauri::WebviewWindow;
use windows::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, WPARAM},
    UI::{
        Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass},
        WindowsAndMessaging::*,
    },
};
const ID: usize = 0x4e44;
fn without_frame(index: i32, style: u32) -> u32 {
    if index == GWL_STYLE.0 {
        style & !(WS_CAPTION | WS_THICKFRAME | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX).0
    } else if index == GWL_EXSTYLE.0 {
        style & !(WS_EX_WINDOWEDGE | WS_EX_CLIENTEDGE | WS_EX_DLGMODALFRAME | WS_EX_STATICEDGE).0
    } else {
        style
    }
}
unsafe extern "system" fn frame(
    hwnd: HWND,
    msg: u32,
    wp: WPARAM,
    lp: LPARAM,
    _: usize,
    _: usize,
) -> LRESULT {
    match msg {
        WM_STYLECHANGING if lp.0 != 0 => {
            // STYLESTRUCT is writable only for WM_STYLECHANGING.
            let styles = &mut *(lp.0 as *mut STYLESTRUCT);
            styles.styleNew = without_frame(wp.0 as i32, styles.styleNew);
        }
        WM_NCPAINT => return LRESULT(0),
        WM_NCACTIVATE => return LRESULT(1),
        WM_NCDESTROY => {
            let _ = RemoveWindowSubclass(hwnd, Some(frame), ID);
        }
        _ => {}
    }
    DefSubclassProc(hwnd, msg, wp, lp)
}
pub fn install(w: &WebviewWindow) -> tauri::Result<()> {
    let handle = w.hwnd()?.0 as usize;
    w.run_on_main_thread(move || unsafe {
        let hwnd = HWND(handle as _);
        if !SetWindowSubclass(hwnd, Some(frame), ID, 0).as_bool() {
            eprintln!("Nexoryn: không giữ được kiểu cửa sổ không viền");
        }
        for index in [GWL_STYLE, GWL_EXSTYLE] {
            let old = GetWindowLongW(hwnd, index) as u32;
            let new = without_frame(index.0, old);
            if new != old {
                SetWindowLongW(hwnd, index, new as i32);
            }
        }
        let _ = SetWindowPos(
            hwnd,
            None,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOZORDER | SWP_FRAMECHANGED,
        );
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frame_is_removed_without_losing_visibility_or_topmost() {
        assert_eq!(without_frame(GWL_STYLE.0, 0x14cb0000), 0x14000000);
        assert_eq!(without_frame(GWL_EXSTYLE.0, 0x40118), 0x40018);
        let flags = (WS_EX_TOPMOST | WS_EX_TRANSPARENT | WS_EX_LAYERED | WS_EX_NOACTIVATE).0;
        assert_eq!(
            without_frame(GWL_EXSTYLE.0, flags | WS_EX_WINDOWEDGE.0),
            flags
        );
    }
}
