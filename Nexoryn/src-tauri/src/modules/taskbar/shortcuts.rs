use windows::Win32::UI::Input::KeyboardAndMouse::*;

fn key(vk: VIRTUAL_KEY, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                dwFlags: flags,
                ..Default::default()
            },
        },
    }
}

#[tauri::command]
pub fn open_shell(target: &str) -> Result<(), String> {
    let second = match target {
        "start" => None,
        "desktops" => Some(VK_TAB),
        "search" => Some(VK_S),
        "notifications" => Some(VK_N),
        "quick" => Some(VK_A),
        _ => return Err("Lối tắt không hợp lệ".into()),
    };
    let mut keys = vec![VK_LWIN];
    if let Some(k) = second {
        keys.push(k)
    }
    chord(&keys)
}
pub fn chord(keys: &[VIRTUAL_KEY]) -> Result<(), String> {
    let mut input = Vec::new();
    for &k in keys {
        input.push(key(k, KEYBD_EVENT_FLAGS(0)))
    }
    for &k in keys.iter().rev() {
        input.push(key(k, KEYEVENTF_KEYUP))
    }
    unsafe {
        if [VK_MENU, VK_CONTROL, VK_SHIFT, VK_LWIN, VK_RWIN]
            .into_iter()
            .any(|k| GetAsyncKeyState(k.0 as i32) < 0)
        {
            return Err("Thả các phím bổ trợ rồi thử lại".into());
        }
        if SendInput(&input, std::mem::size_of::<INPUT>() as i32) != input.len() as u32 {
            return Err("Windows không nhận phím tắt".into());
        }
    }
    Ok(())
}
