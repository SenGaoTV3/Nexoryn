//! Send only explicitly configured desktop Discord keybinds.
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::{Foundation::CloseHandle, System::Diagnostics::ToolHelp::*};

fn chord(value: &str) -> Result<Vec<VIRTUAL_KEY>, String> {
    let mut keys = vec![];
    let mut parts = value
        .split('+')
        .map(|v| v.trim().to_ascii_uppercase())
        .peekable();
    while let Some(s) = parts.next() {
        let key = match s.as_str() {
            "CTRL" if parts.peek().is_some() => VK_CONTROL,
            "ALT" if parts.peek().is_some() => VK_MENU,
            "SHIFT" if parts.peek().is_some() => VK_SHIFT,
            _ if !keys.is_empty()
                && parts.peek().is_none()
                && s.len() == 1
                && s.as_bytes()[0].is_ascii_alphanumeric() =>
            {
                VIRTUAL_KEY(s.as_bytes()[0] as u16)
            }
            _ => {
                return Err(
                    "Nhập Ctrl, Shift hoặc Alt cùng một chữ hay số, ví dụ Ctrl+Shift+M.".into(),
                )
            }
        };
        if keys.contains(&key) {
            return Err("Phím bổ trợ bị lặp.".into());
        }
        keys.push(key);
    }
    Ok(keys)
}
pub fn validate(mic: &str, deafen: &str, hub_key: &str) -> Result<(), String> {
    let mut used = vec![chord(hub_key)?];
    for value in [mic, deafen] {
        if value.is_empty() {
            continue;
        }
        let k = chord(value)?;
        if used
            .iter()
            .any(|old| old.len() == k.len() && old.iter().all(|x| k.contains(x)))
        {
            return Err("Phím Discord trùng nhau hoặc trùng phím bấm xuyên.".into());
        }
        used.push(k)
    }
    Ok(())
}
fn running() -> bool {
    unsafe {
        let Ok(h) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return false;
        };
        let mut p = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut ok = Process32FirstW(h, &mut p).is_ok();
        while ok {
            let n = p
                .szExeFile
                .iter()
                .position(|&x| x == 0)
                .unwrap_or(p.szExeFile.len());
            let name = String::from_utf16_lossy(&p.szExeFile[..n]).to_lowercase();
            if matches!(
                name.as_str(),
                "discord.exe" | "discordptb.exe" | "discordcanary.exe"
            ) {
                break;
            }
            ok = Process32NextW(h, &mut p).is_ok();
        }
        let _ = CloseHandle(h);
        ok
    }
}
pub fn send(value: &str) -> Result<(), String> {
    if value.is_empty() {
        return Err("Đặt phím tắt trùng với Discord trong Cài đặt → Dock và dịch vụ.".into());
    }
    let keys = chord(value)?;
    if !running() {
        return Err("Chưa phát hiện Discord desktop đang chạy.".into());
    }
    unsafe {
        if [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN]
            .iter()
            .chain(keys.iter())
            .any(|k| GetAsyncKeyState(k.0 as i32) < 0)
        {
            return Err("Thả phím đang giữ rồi thử lại.".into());
        }
        let inputs: Vec<_> = keys
            .iter()
            .map(|&k| (k, KEYBD_EVENT_FLAGS(0)))
            .chain(keys.iter().rev().map(|&k| (k, KEYEVENTF_KEYUP)))
            .map(|(k, flags)| INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: k,
                        dwFlags: flags,
                        ..Default::default()
                    },
                },
            })
            .collect();
        if SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) != inputs.len() as u32 {
            return Err("Windows từ chối phím tắt.".into());
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_invalid_and_conflicting_chords() {
        assert!(validate("ctrl+shift+m", "Alt+D", "Ctrl+Shift+H").is_ok());
        for bad in [
            "",
            "F",
            "Win+R",
            "Alt+Tab",
            "Ctrl+Ctrl+A",
            "Ctrl+Shift+",
            "Ctrl+A+B",
        ] {
            assert!(chord(bad).is_err())
        }
        assert!(validate("Shift+Ctrl+H", "", "Ctrl+Shift+H").is_err());
        assert!(validate("Alt+M", "alt+m", "Ctrl+Shift+H").is_err());
    }
}
