//! Envoltorios finos sobre Win32. Sin lógica: se verifican a mano.

use super::geometry::Rect;
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GetClassNameW, GetCursorPos, GetForegroundWindow, GetWindowLongPtrW,
    GetWindowRect, SetWindowLongPtrW, WS_EX_APPWINDOW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
};

/// Ventana en primer plano: su rect, su clase y su handle crudo.
pub fn foreground() -> Option<(Rect, String, isize)> {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return None;
        }
        let mut r = RECT::default();
        GetWindowRect(hwnd, &mut r).ok()?;
        let mut buf = [0u16; 256];
        let n = GetClassNameW(hwnd, &mut buf);
        let class = String::from_utf16_lossy(&buf[..n.max(0) as usize]);
        Some((
            Rect { x: r.left, y: r.top, w: r.right - r.left, h: r.bottom - r.top },
            class,
            hwnd.0 as isize,
        ))
    }
}

/// Posición del cursor en píxeles físicos de pantalla.
pub fn cursor_pos() -> (i32, i32) {
    let mut p = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    (p.x, p.y)
}

/// Evita que la ventana robe el foco y la saca de Alt+Tab.
pub fn make_no_activate(raw_hwnd: isize) {
    let hwnd = HWND(raw_hwnd as *mut core::ffi::c_void);
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let style = (style | WS_EX_NOACTIVATE.0 as isize | WS_EX_TOOLWINDOW.0 as isize)
            & !(WS_EX_APPWINDOW.0 as isize);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style);
    }
}

/// Permite (o vuelve a impedir) que la ventana reciba el foco del teclado para escribir.
pub fn set_activatable(raw_hwnd: isize, on: bool) {
    use windows::Win32::UI::WindowsAndMessaging::SetForegroundWindow;
    let hwnd = HWND(raw_hwnd as *mut core::ffi::c_void);
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let style = if on {
            style & !(WS_EX_NOACTIVATE.0 as isize)
        } else {
            style | WS_EX_NOACTIVATE.0 as isize
        };
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style);
        if on {
            let _ = SetForegroundWindow(hwnd);
        }
    }
}

/// Estado de energía crudo: (ACLineStatus, BatteryFlag, BatteryLifePercent, SystemStatusFlag).
pub fn power_status() -> Option<(u8, u8, u8, u8)> {
    use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    let mut st = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut st).ok()? };
    Some((st.ACLineStatus, st.BatteryFlag, st.BatteryLifePercent, st.SystemStatusFlag))
}
