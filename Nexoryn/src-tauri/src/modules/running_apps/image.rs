use base64::{engine::general_purpose::STANDARD, Engine};
use windows::{
    core::{PCWSTR, PWSTR},
    Win32::{
        Foundation::{CloseHandle, HWND, LPARAM, WPARAM},
        Graphics::Gdi::*,
        System::Threading::*,
        UI::{Shell::SHDefExtractIconW, WindowsAndMessaging::*},
    },
};

// Up to 40 logical pixels × 1.6 magnification × 2 display scale.
const LARGE: i32 = 128;
// Prefer the multi-resolution icon over a tiny title bar icon (including
// browser badges). Hosted applications need the icon of the window itself.
pub fn read(h: HWND) -> Option<String> {
    unsafe {
        if let Some(image) = executable_icon(h) {
            return Some(image);
        }
        let mut raw = 0usize;
        let _ = SendMessageTimeoutW(
            h,
            WM_GETICON,
            WPARAM(ICON_BIG as usize),
            LPARAM((LARGE * 96 / 32) as isize),
            SMTO_ABORTIFHUNG | SMTO_BLOCK,
            40,
            Some(&mut raw),
        );
        if raw == 0 {
            raw = GetClassLongPtrW(h, GCLP_HICON)
        }
        if raw == 0 {
            raw = GetClassLongPtrW(h, GCLP_HICONSM)
        }
        if raw != 0 {
            if let Some(icon) = encode(HICON(raw as _)) {
                return Some(icon);
            }
        }
        None
    }
}
unsafe fn executable_icon(h: HWND) -> Option<String> {
    let mut pid = 0;
    GetWindowThreadProcessId(h, Some(&mut pid));
    let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
    let mut path = [0u16; 1024];
    let mut len = path.len() as u32 - 1;
    let query = QueryFullProcessImageNameW(
        process,
        PROCESS_NAME_FORMAT(0),
        PWSTR(path.as_mut_ptr()),
        &mut len,
    );
    let _ = CloseHandle(process);
    query.ok()?;
    let mut icon = HICON::default();
    let filename = String::from_utf16_lossy(&path[..len as usize]);
    let exe = filename.rsplit('\\').next()?.to_ascii_lowercase();
    if matches!(
        exe.as_str(),
        "applicationframehost.exe"
            | "rundll32.exe"
            | "dllhost.exe"
            | "msedgewebview2.exe"
            | "javaw.exe"
            | "pythonw.exe"
            | "electron.exe"
            | "conhost.exe"
    ) {
        return None;
    }
    if SHDefExtractIconW(
        PCWSTR(path.as_ptr()),
        0,
        0,
        Some(&mut icon),
        None,
        LARGE as u32,
    )
    .is_err()
        || icon.is_invalid()
    {
        return None;
    }
    let image = render(icon, LARGE);
    let _ = DestroyIcon(icon);
    image
}

pub(crate) unsafe fn encode(icon: HICON) -> Option<String> {
    let mut details = ICONINFO::default();
    if GetIconInfo(icon, &mut details).is_err() {
        return render(icon, 32);
    }
    let mut bitmap = BITMAP::default();
    let _ = GetObjectW(
        details.hbmColor.into(),
        std::mem::size_of::<BITMAP>() as i32,
        Some((&mut bitmap as *mut BITMAP).cast()),
    );
    for handle in [details.hbmColor, details.hbmMask] {
        if !handle.is_invalid() {
            let _ = DeleteObject(handle.into());
        }
    }
    render(
        icon,
        if bitmap.bmWidth > 0 {
            bitmap.bmWidth.min(LARGE)
        } else {
            32
        },
    )
}
unsafe fn render(icon: HICON, size: i32) -> Option<String> {
    let byte_count = (size * size * 4) as usize;
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: size,
            biHeight: -size,
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits = std::ptr::null_mut();
    let bmp = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0).ok()?;
    let dc = CreateCompatibleDC(None);
    if dc.is_invalid() {
        let _ = DeleteObject(bmp.into());
        return None;
    }
    let old = SelectObject(dc, bmp.into());
    // Composite twice to recover coverage for both legacy masks and RGBA icons.
    let draw = |bg: u8| -> Option<Vec<u8>> {
        std::ptr::write_bytes(bits.cast::<u8>(), bg, byte_count);
        DrawIconEx(dc, 0, 0, icon, size, size, 0, None, DI_NORMAL).ok()?;
        let _ = GdiFlush();
        Some(std::slice::from_raw_parts(bits.cast::<u8>(), byte_count).to_vec())
    };
    let layers = (draw(0), draw(255));
    SelectObject(dc, old);
    let _ = DeleteDC(dc);
    let _ = DeleteObject(bmp.into());
    let mut rgba = layers.0?;
    for (p, q) in rgba
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(layers.1?.as_chunks::<4>().0.iter())
    {
        let alpha = 255 - q[1].saturating_sub(p[1]);
        p.swap(0, 2);
        p[3] = alpha;
        if alpha > 0 {
            for channel in &mut p[..3] {
                *channel = ((*channel as u16 * 255) / alpha as u16).min(255) as u8;
            }
        }
    }
    if rgba.as_chunks::<4>().0.iter().all(|p| p[3] == 0) {
        return None;
    }
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, size as u32, size as u32);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::Fast);
        let mut writer = encoder.write_header().ok()?;
        writer.write_image_data(&rgba).ok()?;
        writer.finish().ok()?;
    }
    Some(format!("data:image/png;base64,{}", STANDARD.encode(bytes)))
}
