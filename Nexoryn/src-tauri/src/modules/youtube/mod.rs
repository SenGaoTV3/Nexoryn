use webview2_com::Microsoft::Web::WebView2::Win32::*;
use windows::core::HSTRING;

pub fn display(web: &ICoreWebView2, compact: bool, spectrum: bool) -> windows::core::Result<()> {
    let js = format!("({})({compact},{spectrum})", include_str!("player.js"));
    unsafe { web.ExecuteScript(&HSTRING::from(js), None) }
}
