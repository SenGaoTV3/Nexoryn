//! Windows 11 exposes the overflow flyout through UI Automation. The chevron
//! disappears from the UIA tree when Explorer is hidden. Keep a live reference
//! on a single MTA worker, and reacquire it whenever the taskbar is visible.
use super::{super::config::TrayIcon, capture::Frame, catalog};
use std::{
    sync::{mpsc, OnceLock},
    thread,
    time::{Duration, Instant},
};
use windows::{
    core::{w, Interface},
    Win32::{
        Foundation::{HWND, POINT, RECT},
        System::Com::*,
        UI::{Accessibility::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
};

type Reply = Result<Vec<TrayIcon>, String>;
enum Request {
    Prepare,
    Read,
    Click(String, bool),
}
type Job = (Request, Instant, mpsc::SyncSender<Reply>);
#[derive(Default)]
pub struct Worker(OnceLock<mpsc::Sender<Job>>);
const UNAVAILABLE: &str = "Windows chưa cung cấp khay ẩn. Hãy khôi phục taskbar rồi thử lại.";
impl Worker {
    fn run(&self, req: Request) -> Reply {
        let tx = self.0.get_or_init(|| {
            let (tx, rx) = mpsc::channel::<Job>();
            thread::spawn(move || unsafe {
                if CoInitializeEx(None, COINIT_MULTITHREADED).is_err() {
                    return;
                }
                if let Ok(ui) =
                    CoCreateInstance::<_, IUIAutomation>(&CUIAutomation, None, CLSCTX_INPROC_SERVER)
                {
                    let mut shell = Shell {
                        ui,
                        button: None,
                        direct: vec![],
                    };
                    for (req, deadline, out) in rx {
                        if Instant::now() < deadline {
                            let _ = out.send(shell.process(req, deadline));
                        }
                    }
                }
                CoUninitialize();
            });
            tx
        });
        let (out, rx) = mpsc::sync_channel(1);
        let timeout = if matches!(req, Request::Prepare) {
            900
        } else {
            4000
        };
        let duration = Duration::from_millis(timeout);
        tx.send((req, Instant::now() + duration, out))
            .map_err(|_| UNAVAILABLE)?;
        rx.recv_timeout(duration).map_err(|_| UNAVAILABLE)?
    }
    pub fn prepare(&self) {
        let _ = self.run(Request::Prepare);
    }
}
async fn submit(app: tauri::AppHandle, req: Request) -> Reply {
    use tauri::Manager;
    tauri::async_runtime::spawn_blocking(move || app.state::<Worker>().run(req))
        .await
        .map_err(|_| UNAVAILABLE)?
}
#[tauri::command]
pub async fn tray_icons(app: tauri::AppHandle) -> Reply {
    submit(app, Request::Read).await
}
#[tauri::command]
pub async fn tray_click(app: tauri::AppHandle, name: String, right: bool) -> Result<(), String> {
    submit(app, Request::Click(name, right)).await.map(|_| ())
}
struct Shell {
    ui: IUIAutomation,
    button: Option<IUIAutomationElement>,
    direct: Vec<(IUIAutomationElement, TrayIcon)>,
}

fn popup() -> Option<HWND> {
    unsafe {
        FindWindowW(w!("TopLevelWindowForOverflowXamlIsland"), None)
            .ok()
            .filter(|h| IsWindowVisible(*h).as_bool())
    }
}
fn first_line(s: &str) -> String {
    let name = s.lines().next().unwrap_or_default().trim();
    // EVKey changes its tooltip as the user switches input languages.
    if name.starts_with("EVKey - ") {
        "EVKey".into()
    } else {
        name.to_owned()
    }
}

fn notify_item(e: &IUIAutomationElement) -> Option<(String, RECT)> {
    unsafe {
        if e.CurrentAutomationId().ok()? != "NotifyItemIcon" {
            return None;
        }
        let name = first_line(&e.CurrentName().ok()?.to_string());
        let rect = e.CurrentBoundingRectangle().ok()?;
        (!name.is_empty() && rect.right > rect.left && rect.bottom > rect.top)
            .then_some((name, rect))
    }
}

impl Shell {
    fn elements(&self, h: HWND) -> windows::core::Result<Vec<IUIAutomationElement>> {
        unsafe {
            let list = self
                .ui
                .ElementFromHandle(h)?
                .FindAll(TreeScope_Descendants, &self.ui.CreateTrueCondition()?)?;
            Ok((0..list.Length()?)
                .filter_map(|i| list.GetElement(i).ok())
                .collect())
        }
    }
    fn remember(&mut self) {
        unsafe {
            let Ok(h) = FindWindowW(w!("Shell_TrayWnd"), None) else {
                return;
            };
            if !IsWindowVisible(h).as_bool() {
                return;
            }
            let Ok(elements) = self.elements(h) else {
                return;
            };
            let frame = Frame::from_shell(h);
            self.direct = elements
                .iter()
                .filter_map(|e| {
                    let (name, rect) = notify_item(e)?;
                    let image = frame.as_ref()?.taskbar_icon(rect)?;
                    Some((e.clone(), TrayIcon { name, image }))
                })
                .collect();
            self.button = elements.into_iter().find(|e| {
                let name = e
                    .CurrentName()
                    .unwrap_or_default()
                    .to_string()
                    .to_lowercase();
                e.CurrentClassName().unwrap_or_default() == "SystemTray.NormalButton"
                    && (name.contains("hidden icons")
                        || name.contains("biểu tượng ẩn")
                        || name.contains("biểu tượng bị ẩn"))
            });
        }
    }
    fn toggle(&self) -> Result<(), String> {
        unsafe {
            self.button
                .as_ref()
                .ok_or(UNAVAILABLE)?
                .GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId)
                .and_then(|p| p.Invoke())
                .map_err(|_| UNAVAILABLE.to_string())
        }
    }
    fn items(&self, h: HWND) -> Vec<(String, RECT)> {
        self.elements(h)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|e| notify_item(&e))
            .collect()
    }
    fn activate_direct(&self, name: &str, right: bool) -> Reply {
        let mut matches = self.direct.iter().filter(|(_, icon)| icon.name == name);
        let (element, _) = matches.next().ok_or(UNAVAILABLE)?;
        if matches.next().is_some() {
            return Err("Có nhiều biểu tượng trùng tên.".into());
        }
        unsafe {
            let current = element.CurrentName().map_err(|_| UNAVAILABLE)?;
            if first_line(&current.to_string()) != name {
                return Err(UNAVAILABLE.into());
            }
            // Never send mouse events to the old coordinates of a hidden bar.
            if right {
                element
                    .cast::<IUIAutomationElement3>()
                    .and_then(|e| e.ShowContextMenu())
                    .map_err(|_| "Windows không hỗ trợ menu chuột phải cho biểu tượng này.")?;
            } else {
                element
                    .GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId)
                    .and_then(|p| p.Invoke())
                    .map_err(|_| UNAVAILABLE)?;
            }
        }
        Ok(vec![])
    }
    fn process(&mut self, req: Request, deadline: Instant) -> Reply {
        self.remember();
        if matches!(req, Request::Prepare) {
            return Ok(vec![]);
        }
        if Instant::now() >= deadline {
            return Err(UNAVAILABLE.into());
        }
        let direct = |entry: &catalog::Entry| {
            self.direct.iter().any(|(element, icon)| {
                icon.name == entry.icon.name
                    || unsafe {
                        element
                            .CurrentBoundingRectangle()
                            .is_ok_and(|r| r == entry.rect)
                    }
            })
        };
        let entries: Vec<_> = catalog::read().into_iter().filter(|e| !direct(e)).collect();
        match req {
            Request::Read => {
                // No Invoke, ShowWindow or popup polling on the read path.
                let mut icons: Vec<_> = entries.into_iter().map(|e| e.icon).collect();
                icons.extend(self.direct.iter().map(|(_, icon)| icon.clone()));
                if icons.is_empty() {
                    return Err(UNAVAILABLE.into());
                }
                Ok(icons)
            }
            Request::Click(name, right) => {
                if self.direct.iter().any(|(_, icon)| icon.name == name) {
                    return self.activate_direct(&name, right);
                }
                let mut found = entries.iter().filter(|e| e.icon.name == name);
                let entry = found.next();
                if found.next().is_some() {
                    return Err("Có nhiều biểu tượng trùng tên.".into());
                }
                self.click_overflow(&name, entry, right, deadline)
            }
            Request::Prepare => Ok(vec![]),
        }
    }
    fn click_overflow(
        &self,
        name: &str,
        entry: Option<&catalog::Entry>,
        right: bool,
        deadline: Instant,
    ) -> Reply {
        if Instant::now() >= deadline {
            return Err(UNAVAILABLE.into());
        }
        let opened = popup().is_none();
        if opened {
            self.toggle()?;
            thread::sleep(Duration::from_millis(350));
        }
        let h = popup().ok_or(UNAVAILABLE)?;
        let items = self.items(h);
        // Re-query the live shell after expansion. While collapsed, many
        // icons return the same chevron rectangle, which is never clicked.
        let rect = entry
            .and_then(|e| e.location())
            .and_then(|r| {
                let x = (r.left + r.right) / 2;
                let y = (r.top + r.bottom) / 2;
                items
                    .iter()
                    .find(|(_, cell)| {
                        cell.left <= x && x < cell.right && cell.top <= y && y < cell.bottom
                    })
                    .map(|(_, cell)| *cell)
            })
            .or_else(|| unique_rect(&items, name));
        let result = match rect {
            Some(rect) if Instant::now() < deadline => click(h, rect, right),
            _ => Err("Biểu tượng đã đổi tên, trùng tên hoặc không còn trong khay.".into()),
        };
        if result.is_err() && opened && popup() == Some(h) {
            let _ = self.toggle();
        }
        result.map(|_| vec![])
    }
}
fn unique_rect(items: &[(String, RECT)], name: &str) -> Option<RECT> {
    let mut found = items.iter().filter(|(n, _)| n == name);
    let (_, rect) = found.next()?;
    found.next().is_none().then_some(*rect)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refuse_ambiguous_or_stale_pins() {
        let a = ("App".into(), RECT::default());
        let b = (
            "App".into(),
            RECT {
                left: 60,
                ..Default::default()
            },
        );
        assert!(unique_rect(&[a.clone(), b.clone()], "App").is_none());
        assert!(unique_rect(&[a], "Old").is_none());
        assert_eq!(unique_rect(&[b], "App").unwrap().left, 60);
        assert_eq!(first_line("Test\r\nChanging status"), "Test");
        assert_eq!(
            first_line("EVKey - Kích để mở bàn phím Tiếng Việt"),
            "EVKey"
        );
    }
}
fn click(h: HWND, r: RECT, right: bool) -> Result<(), String> {
    let p = POINT {
        x: (r.left + r.right) / 2,
        y: (r.top + r.bottom) / 2,
    };
    let flags = if right {
        [MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP]
    } else {
        [MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP]
    };
    let input = flags.map(|dwflags| INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dwFlags: dwflags,
                ..Default::default()
            },
        },
    });
    unsafe {
        let hit = || popup() == Some(h) && GetAncestor(WindowFromPoint(p), GA_ROOT) == h;
        if !hit() {
            return Err("Khay đang bị che.".into());
        }
        let mut old = POINT::default();
        GetCursorPos(&mut old).map_err(|_| UNAVAILABLE)?;
        SetCursorPos(p.x, p.y).map_err(|_| UNAVAILABLE)?;
        let mut actual = POINT::default();
        let ok = GetCursorPos(&mut actual).is_ok()
            && actual == p
            && hit()
            && SendInput(&input, std::mem::size_of::<INPUT>() as i32) == 2;
        if !right && actual == p {
            thread::sleep(Duration::from_millis(60));
            if GetCursorPos(&mut actual).is_ok() && actual == p {
                let _ = SetCursorPos(old.x, old.y);
            }
        }
        if !ok {
            return Err("Windows không nhận thao tác chuột.".into());
        }
    }
    Ok(())
}
