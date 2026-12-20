//! One remote controller per open service, on the owning UI thread. Unlike
//! local Tauri windows it has no IPC handler or injected Tauri API.
pub mod options;
use options::Options;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
pub struct Profile(pub std::path::PathBuf);
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};
use webview2_com::{Microsoft::Web::WebView2::Win32::*, *};
use windows::{
    core::{Interface, HSTRING, PWSTR},
    Win32::Foundation::{HWND, RECT},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Mode {
    Youtube,
    Video,
    Discord,
    Stream,
    Facebook,
    Messenger,
}

impl Mode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Youtube | Self::Video => "youtube",
            Self::Discord | Self::Stream => "discord",
            Self::Facebook | Self::Messenger => "facebook",
        }
    }
    pub fn size(self, o: &Options) -> (f64, f64) {
        match self {
            Self::Video => {
                let w = o.youtube_width as f64;
                (w, w * 9. / 16. + 56. + if o.spectrum { 44. } else { 0. })
            }
            Self::Discord => (490., 308.),
            Self::Stream => (1150., 740.),
            Self::Messenger => (964., 696.),
            _ => (1120., 738.),
        }
    }
    fn url(self) -> Option<&'static str> {
        match self {
            Self::Youtube | Self::Video => Some("https://www.youtube.com/"),
            Self::Stream => Some("https://discord.com/app"),
            Self::Facebook => Some("https://www.facebook.com/"),
            Self::Messenger => Some("https://www.facebook.com/messages/"),
            Self::Discord => None,
        }
    }
    fn allows(self, uri: &str) -> bool {
        let Ok(url) = url::Url::parse(uri) else {
            return false;
        };
        if url.scheme() != "https" || url.port().is_some() {
            return false;
        }
        let host = url.host_str().unwrap_or_default();
        match self {
            Self::Youtube | Self::Video => matches!(
                host,
                "www.youtube.com"
                    | "youtube.com"
                    | "m.youtube.com"
                    | "accounts.google.com"
                    | "accounts.youtube.com"
                    | "consent.youtube.com"
                    | "consent.google.com"
            ),
            Self::Stream => matches!(host, "discord.com" | "www.discord.com"),
            Self::Facebook | Self::Messenger => matches!(
                host,
                "www.facebook.com"
                    | "web.facebook.com"
                    | "facebook.com"
                    | "m.facebook.com"
                    | "www.messenger.com"
                    | "messenger.com"
                    | "accountscenter.facebook.com"
            ),
            Self::Discord => false,
        }
    }
    fn youtube(self) -> bool {
        matches!(self, Self::Youtube | Self::Video)
    }
}
#[derive(Default)]
struct Host {
    generation: u64,
    // The loaded (or loading) page can outlive the selected Discord tab.
    mode: Option<Mode>,
    hidden: bool,
    controller: Option<ICoreWebView2Controller>,
    bounds: RECT,
    spectrum: bool,
    notify: bool,
}
impl Host {
    // Return true when no controller needs to be created or destroyed.
    fn select(&mut self, next: Option<Mode>, bounds: RECT) -> bool {
        if next == Some(Mode::Discord) {
            // Audio is local. Preserve the page and its full-size bounds,
            // including when WebView2 is still starting asynchronously.
            self.hidden = true;
            return true;
        }
        self.hidden = false;
        self.bounds = bounds;
        let reuse = next.is_some_and(|m| {
            Some(m) == self.mode || (m.youtube() && self.mode.is_some_and(Mode::youtube))
        });
        self.mode = next;
        if !reuse {
            self.generation = self.generation.wrapping_add(1);
        }
        reuse
    }
}
thread_local! {
 static YOUTUBE:RefCell<Host>=RefCell::new(Host::default());
 static DISCORD:RefCell<Host>=RefCell::new(Host::default());
 static FACEBOOK:RefCell<Host>=RefCell::new(Host::default());
}
type Slot = &'static std::thread::LocalKey<RefCell<Host>>;
fn slot(label: &str) -> Option<Slot> {
    match label {
        "youtube" => Some(&YOUTUBE),
        "discord" => Some(&DISCORD),
        "facebook" => Some(&FACEBOOK),
        _ => None,
    }
}
fn current(host: Slot, id: u64) -> bool {
    host.with_borrow(|s| s.generation == id)
}
fn status(app: &AppHandle, mode: Mode, text: &str) {
    let _ = app.emit_to(mode.label(), "service-status", text);
}
fn update_player(web: &ICoreWebView2) {
    let (mode, spectrum) = YOUTUBE.with_borrow(|s| (s.mode, s.spectrum));
    if let Some(mode) = mode.filter(|m| m.youtube()) {
        let _ = super::youtube::display(web, mode == Mode::Video, spectrum);
    }
}
fn unread(title: &str) -> u32 {
    title
        .trim_start()
        .strip_prefix('(')
        .and_then(|s| s.split_once(')'))
        .and_then(|(s, _)| s.trim_end_matches('+').parse().ok())
        .unwrap_or(0)
}
unsafe fn configure(
    web: &ICoreWebView2,
    app: &AppHandle,
    id: u64,
    mode: Mode,
) -> windows::core::Result<()> {
    let host = slot(mode.label()).expect("known service");
    let mut token = 0;
    let settings = web.Settings()?;
    if mode.youtube()
        && (super::hub::bench::enabled()
            || (cfg!(debug_assertions) && std::env::var("NEXORYN_TEST").as_deref() == Ok("stage5")))
    {
        web.cast::<ICoreWebView2_8>()?.SetIsMuted(true)?;
    }
    settings.SetAreDevToolsEnabled(false)?;
    settings.SetIsStatusBarEnabled(false)?;
    settings.SetIsWebMessageEnabled(false)?;
    settings.SetIsZoomControlEnabled(false)?;
    let handle = app.clone();
    web.add_NavigationStarting(
        &NavigationStartingEventHandler::create(Box::new(move |_, args| {
            if let Some(args) = args {
                let mut uri = PWSTR::null();
                args.Uri(&mut uri)?;
                let uri = CoTaskMemPWSTR::from(uri).to_string();
                if !current(host, id) || !mode.allows(&uri) {
                    args.SetCancel(true)?;
                    if current(host, id) {
                        status(&handle, mode, "Liên kết ngoài đã bị chặn.")
                    }
                }
            }
            Ok(())
        })),
        &mut token,
    )?;
    let handle = app.clone();
    web.add_NewWindowRequested(
        &NewWindowRequestedEventHandler::create(Box::new(move |_, args| {
            if let Some(a) = args {
                a.SetHandled(true)?
            }
            if current(host, id) {
                status(&handle, mode, "Trang yêu cầu mở cửa sổ ngoài.")
            }
            Ok(())
        })),
        &mut token,
    )?;
    if let Ok(v) = web.cast::<ICoreWebView2_4>() {
        v.add_DownloadStarting(
            &DownloadStartingEventHandler::create(Box::new(|_, args| {
                if let Some(a) = args {
                    a.SetCancel(true)?
                }
                Ok(())
            })),
            &mut token,
        )?;
    }
    let handle = app.clone();
    web.add_NavigationCompleted(
        &NavigationCompletedEventHandler::create(Box::new(move |web, args| {
            if !current(host, id) {
                return Ok(());
            }
            let mut ok = windows::core::BOOL::default();
            if let Some(a) = args {
                a.IsSuccess(&mut ok)?
            }
            if ok.as_bool() {
                status(&handle, mode, "");
                if mode.youtube() {
                    if let Some(web) = web {
                        update_player(&web)
                    }
                }
            } else {
                status(&handle, mode, "Không tải được trang. Hãy thử tải lại.")
            }
            Ok(())
        })),
        &mut token,
    )?;
    if matches!(mode, Mode::Facebook | Mode::Messenger) {
        let handle = app.clone();
        web.add_DocumentTitleChanged(
            &DocumentTitleChangedEventHandler::create(Box::new(move |web, _| {
                if current(host, id) && host.with_borrow(|s| s.notify) {
                    if let Some(web) = web {
                        let mut title = PWSTR::null();
                        web.DocumentTitle(&mut title)?;
                        let count = unread(&CoTaskMemPWSTR::from(title).to_string());
                        let _ = handle.emit_to(mode.label(), "service-unread", count);
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        if let Ok(v) = web.cast::<ICoreWebView2_24>() {
            let handle = app.clone();
            v.add_NotificationReceived(
                &NotificationReceivedEventHandler::create(Box::new(move |_, args| {
                    if current(host, id) && host.with_borrow(|s| s.notify) {
                        let _ = handle.emit_to(mode.label(), "service-alert", ());
                    } else if let Some(a) = args {
                        a.SetHandled(true)?
                    }
                    Ok(())
                })),
                &mut token,
            )?;
        }
    }
    web.Navigate(&HSTRING::from(mode.url().unwrap_or_default()))
}

// Wry owns a full-size child HWND. Keep it below the remote controller
// so that only the local toolbar remains exposed to clicks.
fn raise_service(hwnd: HWND) -> windows::core::Result<()> {
    use windows::{core::w, Win32::UI::WindowsAndMessaging::*};
    unsafe {
        let local = FindWindowExW(Some(hwnd), None, w!("WRY_WEBVIEW"), None)?;
        SetWindowPos(
            local,
            Some(HWND_BOTTOM),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        )
    }
}
fn replace(
    host: Slot,
    hwnd: HWND,
    mode: Option<Mode>,
    bounds: RECT,
    options: (bool, bool),
    app: AppHandle,
) {
    let (id, old, reuse) = host.with_borrow_mut(|s| {
        let reuse = s.select(mode, bounds);
        s.spectrum = options.0;
        s.notify = options.1;
        if reuse {
            return (s.generation, s.controller.clone(), true);
        }
        (s.generation, s.controller.take(), false)
    });
    unsafe {
        if let Some(controller) = old {
            if mode == Some(Mode::Discord) {
                let _ = controller.SetIsVisible(false);
            } else if reuse {
                let _ = controller.SetBounds(bounds);
                let _ = controller.SetIsVisible(true);
                let _ = raise_service(hwnd);
                if mode.is_some_and(Mode::youtube) {
                    if let Ok(web) = controller.CoreWebView2() {
                        update_player(&web)
                    }
                }
            } else {
                let _ = controller.Close();
            }
        }
        if reuse {
            return;
        }
        let Some(mode) = mode else { return };
        status(&app, mode, "Đang tải…");
        let handle = app.clone();
        let done = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(
            move |result, controller| {
                if !current(host, id) {
                    if let Some(c) = controller {
                        let _ = c.Close();
                    }
                    return Ok(());
                }
                let setup = || -> windows::core::Result<()> {
                    result?;
                    let c = controller
                        .as_ref()
                        .ok_or_else(windows::core::Error::from_thread)?;
                    c.SetIsVisible(false)?;
                    c.SetBounds(host.with_borrow(|s| s.bounds))?;
                    configure(&c.CoreWebView2()?, &handle, id, mode)?;
                    if !host.with_borrow(|s| s.hidden) {
                        c.SetIsVisible(true)?;
                        raise_service(hwnd)?;
                    }
                    Ok(())
                };
                if setup().is_err() {
                    if let Some(c) = controller {
                        let _ = c.Close();
                    }
                    host.with_borrow_mut(|s| s.mode = None);
                    status(&handle, mode, "Không thể mở WebView2. Đóng rồi mở lại.");
                } else {
                    host.with_borrow_mut(|s| s.controller = controller)
                }
                Ok(())
            },
        ));
        // A shared service profile lets Windows shut down the service
        // process tree when its last controller closes, including workers.
        let profile = HSTRING::from(app.state::<Profile>().0.as_os_str());
        let on_error = app.clone();
        let created =
            CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(move |result, env| {
                if !current(host, id) {
                    return Ok(());
                }
                if result.is_err()
                    || !env.is_some_and(|e| e.CreateCoreWebView2Controller(hwnd, &done).is_ok())
                {
                    host.with_borrow_mut(|s| s.mode = None);
                    status(&on_error, mode, "Không mở được hồ sơ dịch vụ WebView2.");
                }
                Ok(())
            }));
        if CreateCoreWebView2EnvironmentWithOptions(
            windows::core::PCWSTR::null(),
            &profile,
            None,
            &created,
        )
        .is_err()
        {
            host.with_borrow_mut(|s| s.mode = None);
            status(&app, mode, "Không thể tạo khung dịch vụ.");
        }
    }
}
pub fn sync(w: &WebviewWindow, mode: Option<Mode>, options: &Options) -> tauri::Result<()> {
    let Some(host) = slot(w.label()) else {
        return Ok(());
    };
    let size = w.inner_size()?;
    let top = (56. * w.scale_factor()?).round() as i32;
    let bounds = RECT {
        left: 0,
        top,
        right: size.width as i32,
        bottom: (size.height as i32).max(top + 1),
    };
    let hwnd = w.hwnd()?.0 as usize;
    let flags = (
        options.spectrum
            && super::system_monitor::runtime::SPECTRUM.load(std::sync::atomic::Ordering::Relaxed),
        options.notifications,
    );
    let app = w.app_handle().clone();
    w.with_webview(move |_| replace(host, HWND(hwnd as _), mode, bounds, flags, app))
}
#[tauri::command]
pub fn web_navigation(window: WebviewWindow, action: String) -> std::result::Result<(), String> {
    let host = slot(window.label()).ok_or("Cửa sổ không hợp lệ")?;
    window
        .with_webview(move |_| {
            if let Some(c) =
                host.with_borrow(|s| if s.hidden { None } else { s.controller.clone() })
            {
                unsafe {
                    if let Ok(w) = c.CoreWebView2() {
                        let _ = match action.as_str() {
                            "back" => w.GoBack(),
                            "reload" => w.Reload(),
                            _ => return,
                        };
                    }
                }
            }
        })
        .map_err(|e| e.to_string())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn discord_audio_is_lazy_and_preserves_a_loading_or_loaded_stream() {
        let mut host = Host::default();
        let audio = RECT::default();
        let stream = RECT {
            right: 1150,
            bottom: 740,
            ..audio
        };
        assert!(host.select(Some(Mode::Discord), audio));
        assert_eq!(host.mode, None);
        assert!(!host.select(Some(Mode::Stream), stream));
        let generation = host.generation;
        for _ in 0..3 {
            assert!(host.select(Some(Mode::Discord), audio));
            assert!(host.hidden);
            assert_eq!(host.bounds.right, stream.right);
            assert_eq!(host.mode, Some(Mode::Stream));
            assert!(host.select(Some(Mode::Stream), stream));
            assert!(!host.hidden);
            assert_eq!(host.generation, generation);
        }
        assert!(host.select(Some(Mode::Discord), audio));
        assert!(!host.select(None, audio));
        assert_ne!(host.generation, generation);
        assert_eq!(host.mode, None);
        assert!(!host.select(Some(Mode::Stream), stream));
    }
    #[test]
    fn limit_service_navigation() {
        assert!(Mode::Youtube.allows("https://www.youtube.com/watch?v=test"));
        for u in [
            "https://youtube.com.other.com",
            "file:///D:/",
            "https://www.youtube.com@outside.org",
            "http://www.youtube.com/",
        ] {
            assert!(!Mode::Youtube.allows(u))
        }
        assert!(!Mode::Discord.allows("https://discord.com/"));
        assert!(Mode::Messenger.allows(Mode::Messenger.url().unwrap()));
        assert!(Mode::Messenger.allows("https://web.facebook.com/messages/"));
        assert_eq!(unread("(12) Facebook"), 12);
        assert_eq!(unread("Facebook"), 0);
    }
}
