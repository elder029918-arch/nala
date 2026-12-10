//! Captura de una región de la pantalla en BGRA (GDI), en píxeles físicos.
use windows::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC, GetDIBits, ReleaseDC, SelectObject,
    BITMAPINFO, BITMAPINFOHEADER, BI_RGB, CAPTUREBLT, DIB_RGB_COLORS, SRCCOPY,
};

/// Píxeles BGRA (de arriba abajo) de la región `x, y, w, h` del escritorio virtual.
pub fn capture(x: i32, y: i32, w: i32, h: i32) -> Option<Vec<u8>> {
    grab(x, y, w, h, false)
}

/// Igual que [`capture`], pero con el puntero del mouse dibujado encima (GDI no lo incluye).
pub fn capture_with_cursor(x: i32, y: i32, w: i32, h: i32) -> Option<Vec<u8>> {
    grab(x, y, w, h, true)
}

/// Dónde dibujar el icono del puntero dentro de la región: su posición menos el punto activo
/// del icono (la punta de la flecha) y menos el origen de la región.
pub fn cursor_origin(pos: (i32, i32), hotspot: (i32, i32), region: (i32, i32)) -> (i32, i32) {
    (pos.0 - hotspot.0 - region.0, pos.1 - hotspot.1 - region.1)
}

/// Dibuja el puntero actual en `dc` (cuyo origen es `region` en la pantalla).
unsafe fn draw_cursor(dc: windows::Win32::Graphics::Gdi::HDC, region: (i32, i32)) {
    use windows::Win32::UI::WindowsAndMessaging::{DrawIconEx, GetCursorInfo, GetIconInfo, CURSORINFO, CURSOR_SHOWING, DI_NORMAL, HICON, ICONINFO};
    unsafe {
        let mut ci = CURSORINFO { cbSize: std::mem::size_of::<CURSORINFO>() as u32, ..Default::default() };
        if GetCursorInfo(&mut ci).is_err() || ci.flags.0 & CURSOR_SHOWING.0 == 0 || ci.hCursor.is_invalid() {
            return;
        }
        let icon = HICON(ci.hCursor.0);
        let mut info = ICONINFO::default();
        let hotspot = if GetIconInfo(icon, &mut info).is_ok() {
            if !info.hbmMask.is_invalid() {
                let _ = DeleteObject(info.hbmMask.into());
            }
            if !info.hbmColor.is_invalid() {
                let _ = DeleteObject(info.hbmColor.into());
            }
            (info.xHotspot as i32, info.yHotspot as i32)
        } else {
            (0, 0)
        };
        let (cx, cy) = cursor_origin((ci.ptScreenPos.x, ci.ptScreenPos.y), hotspot, region);
        let _ = DrawIconEx(dc, cx, cy, icon, 0, 0, 0, None, DI_NORMAL);
    }
}

fn grab(x: i32, y: i32, w: i32, h: i32, cursor: bool) -> Option<Vec<u8>> {
    if w <= 0 || h <= 0 {
        return None;
    }
    unsafe {
        let screen = GetDC(None);
        let mem = CreateCompatibleDC(Some(screen));
        let bmp = CreateCompatibleBitmap(screen, w, h);
        let old = SelectObject(mem, bmp.into());
        let ok = BitBlt(mem, 0, 0, w, h, Some(screen), x, y, SRCCOPY | CAPTUREBLT).is_ok();
        if ok && cursor {
            draw_cursor(mem, (x, y));
        }
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h, // negativo: filas de arriba abajo
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut px = vec![0u8; (w * h * 4) as usize];
        SelectObject(mem, old);
        let lines = if ok { GetDIBits(mem, bmp, 0, h as u32, Some(px.as_mut_ptr().cast()), &mut info, DIB_RGB_COLORS) } else { 0 };
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mem);
        ReleaseDC(None, screen);
        if lines != h {
            return None;
        }
        // GDI deja el alfa a 0: el OCR espera píxeles opacos.
        for a in px.iter_mut().skip(3).step_by(4) {
            *a = 255;
        }
        Some(px)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn cursor_is_drawn_at_its_tip() {
        // Puntero en (500, 300) con la punta 2 px dentro del icono, región desde (100, 0).
        assert_eq!(super::cursor_origin((500, 300), (2, 2), (100, 0)), (398, 298));
        assert_eq!(super::cursor_origin((0, 0), (0, 0), (0, 0)), (0, 0));
    }

    #[test]
    #[ignore = "captura junto al puntero real (no guarda nada)"]
    fn real_cursor_appears_in_the_capture() {
        use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
        let mut p = Default::default();
        unsafe { GetCursorPos(&mut p).unwrap() };
        let (x, y) = (p.x - 16, p.y - 16);
        let plain = super::capture(x, y, 64, 64).unwrap();
        let with = super::capture_with_cursor(x, y, 64, 64).unwrap();
        let changed = plain.chunks(4).zip(with.chunks(4)).filter(|(a, b)| a != b).count();
        println!("píxeles cambiados por el puntero: {changed}");
        assert!(changed > 20);
    }
}
