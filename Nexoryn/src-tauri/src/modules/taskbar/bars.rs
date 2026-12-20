use windows::{
    core::{w, PCWSTR},
    Win32::{Foundation::HWND, UI::WindowsAndMessaging::*},
};
pub const RESTORE: PCWSTR = w!("Local\\Nexoryn.RestoreTaskbar.v1");
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bar {
    handle: usize,
    pid: u32,
    primary: bool,
    pub visible: bool,
}
impl Bar {
    fn same(self, other: Self) -> bool {
        self.handle == other.handle && self.pid == other.pid && self.primary == other.primary
    }
    fn show(self, on: bool) {
        unsafe {
            let h = HWND(self.handle as _);
            let mut pid = 0;
            GetWindowThreadProcessId(h, Some(&mut pid));
            // Always queue the restore behind a pending asynchronous hide,
            // even if the owner died before Explorer processed that hide.
            if pid == self.pid && pid != 0 {
                let _ = ShowWindowAsync(h, if on { SW_SHOWNA } else { SW_HIDE });
            }
        }
    }
}
pub fn enumerate() -> Vec<Bar> {
    let mut list = vec![];
    unsafe {
        for (class, primary) in [
            (w!("Shell_TrayWnd"), true),
            (w!("Shell_SecondaryTrayWnd"), false),
        ] {
            let mut after = None;
            while let Ok(h) = FindWindowExW(None, after, class, None) {
                if after == Some(h) || list.len() >= 64 {
                    break;
                }
                after = Some(h);
                let mut pid = 0;
                GetWindowThreadProcessId(h, Some(&mut pid));
                if pid != 0 {
                    list.push(Bar {
                        handle: h.0 as usize,
                        pid,
                        primary,
                        visible: IsWindowVisible(h).as_bool(),
                    });
                }
            }
        }
    }
    list
}
// Remember replacement windows as Explorer or monitor topology changes.
#[allow(dead_code)]
pub fn conceal(initial: &mut Vec<Bar>) {
    let bars = enumerate();
    initial.retain(|old| bars.iter().any(|bar| old.same(*bar)));
    for bar in bars {
        if !initial.iter().any(|old| old.same(bar)) {
            initial.push(bar);
        }
        if bar.visible {
            bar.show(false)
        }
    }
}
pub fn restore(initial: &[Bar]) {
    for bar in enumerate() {
        if let Some(old) = initial.iter().find(|old| old.same(bar)) {
            bar.show(old.visible)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recycled_window_handle_is_not_restored() {
        let a = Bar {
            handle: 17,
            pid: 42,
            primary: true,
            visible: true,
        };
        assert!(a.same(Bar {
            visible: false,
            ..a
        }));
        assert!(!a.same(Bar { pid: 43, ..a }));
        assert!(!a.same(Bar {
            primary: false,
            ..a
        }));
    }
}
