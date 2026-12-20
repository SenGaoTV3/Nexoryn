//! Read only Explorer's own tray surfaces. Export only notification icon pixels.
use base64::{engine::general_purpose::STANDARD, Engine};
use windows::Win32::{
    Foundation::{HWND, RECT},
    Graphics::Gdi::*,
    Storage::Xps::{PrintWindow, PRINT_WINDOW_FLAGS},
    UI::WindowsAndMessaging::GetWindowRect,
};

pub struct Frame {
    rect: RECT,
    pixels: Vec<u8>,
}
impl Frame {
    pub fn from_shell(h: HWND) -> Option<Self> {
        unsafe {
            let mut rect = RECT::default();
            GetWindowRect(h, &mut rect).ok()?;
            let (w, height) = (rect.right - rect.left, rect.bottom - rect.top);
            if !(1..=16384).contains(&w)
                || !(1..=16384).contains(&height)
                || w * height > 4096 * 4096
            {
                return None;
            }
            let mut pixels = vec![0u8; (w * height * 4) as usize];
            let dc = GetDC(Some(h));
            if dc.is_invalid() {
                return None;
            }
            let mem = CreateCompatibleDC(Some(dc));
            let bmp = CreateCompatibleBitmap(dc, w, height);
            let mut info = BITMAPINFO::default();
            info.bmiHeader = BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            };
            let ok = if !mem.is_invalid() && !bmp.is_invalid() {
                let old = SelectObject(mem, bmp.into());
                let printed = PrintWindow(h, mem, PRINT_WINDOW_FLAGS(2)).as_bool();
                SelectObject(mem, old);
                printed
                    && GetDIBits(
                        dc,
                        bmp,
                        0,
                        height as u32,
                        Some(pixels.as_mut_ptr().cast()),
                        &mut info,
                        DIB_RGB_COLORS,
                    ) == height
            } else {
                false
            };
            let _ = DeleteObject(bmp.into());
            let _ = DeleteDC(mem);
            ReleaseDC(Some(h), dc);
            ok.then_some(Self { rect, pixels })
        }
    }
    pub fn taskbar_icon(&self, r: RECT) -> Option<String> {
        // The same 16 DIP glyph occupies a 32 DIP slot on the taskbar
        // and a 40 DIP slot in Explorer's overflow flyout.
        self.crop(r, (r.right - r.left + 1) / 2)
    }
    fn crop(&self, r: RECT, n: i32) -> Option<String> {
        let w = self.rect.right - self.rect.left;
        let x = r.left - self.rect.left + (r.right - r.left - n) / 2;
        let y = r.top - self.rect.top + (r.bottom - r.top - n) / 2;
        if !(8..=96).contains(&n)
            || x < 1
            || x + n >= w
            || y < 1
            || y + n >= self.rect.bottom - self.rect.top
        {
            return None;
        }
        let pixel = |u: i32, v: i32| {
            let i = ((v * w + u) * 4) as usize;
            [self.pixels[i + 2], self.pixels[i + 1], self.pixels[i]]
        };
        // Explorer composites the glyph on a slightly noisy panel. Sample
        // outside the glyph so even a square or dark icon keeps its own fill.
        let mut ring = Vec::with_capacity(4 * n as usize);
        for i in 0..n {
            ring.extend([
                pixel(x + i, y - 1),
                pixel(x + i, y + n),
                pixel(x - 1, y + i),
                pixel(x + n, y + i),
            ]);
        }
        let background: [u8; 3] = std::array::from_fn(|channel| {
            let mid = ring.len() / 2;
            ring.select_nth_unstable_by_key(mid, |p| p[channel]).1[channel]
        });
        let mut rgba = Vec::with_capacity((n * n * 4) as usize);
        for row in y..y + n {
            for col in x..x + n {
                let rgb = pixel(col, row);
                let matte = (0..3).all(|i| rgb[i].abs_diff(background[i]) <= 5);
                rgba.extend(if matte {
                    [0; 4]
                } else {
                    [rgb[0], rgb[1], rgb[2], 255]
                });
            }
        }
        if rgba.chunks_exact(4).all(|p| p[3] == 0) {
            return None;
        }
        let mut bytes = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut bytes, n as u32, n as u32);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            encoder.set_compression(png::Compression::Fast);
            let mut writer = encoder.write_header().ok()?;
            writer.write_image_data(&rgba).ok()?;
            writer.finish().ok()?;
        }
        Some(format!("data:image/png;base64,{}", STANDARD.encode(bytes)))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_empty_and_outside_icons() {
        let rect = RECT {
            left: -40,
            top: 0,
            right: 0,
            bottom: 40,
        };
        let mut frame = Frame {
            rect,
            pixels: vec![0; 6400],
        };
        assert!(frame.taskbar_icon(rect).is_none());
        frame.pixels[4 * 820] = 200;
        assert!(frame
            .taskbar_icon(rect)
            .unwrap()
            .starts_with("data:image/png;base64,iVBORw0KGgo"));
        assert!(frame
            .taskbar_icon(RECT {
                left: 10,
                right: 50,
                ..rect
            })
            .is_none());
    }

    #[test]
    fn tray_png_removes_explorer_noise_and_keeps_dark_and_colored_pixels() {
        let rect = RECT {
            left: -40,
            top: 0,
            right: 0,
            bottom: 40,
        };
        let mut frame = Frame {
            rect,
            pixels: [45, 45, 45, 0].repeat(40 * 40),
        };
        let start = (12 * 40 + 12) * 4;
        frame.pixels[start..start + 12]
            .copy_from_slice(&[43, 46, 45, 0, 32, 32, 32, 0, 41, 205, 18, 0]);
        let uri = frame.crop(rect, 16).unwrap();
        let data = STANDARD.decode(uri.split_once(',').unwrap().1).unwrap();
        let mut reader = png::Decoder::new(std::io::Cursor::new(data))
            .read_info()
            .unwrap();
        let mut rgba = [0; 16 * 16 * 4];
        let info = reader.next_frame(&mut rgba).unwrap();
        assert_eq!((info.width, info.height), (16, 16));
        assert_eq!(
            &rgba[..12],
            &[0, 0, 0, 0, 32, 32, 32, 255, 18, 205, 41, 255]
        );
    }
}
