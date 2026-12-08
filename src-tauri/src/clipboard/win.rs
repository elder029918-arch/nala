//! Portapapeles de Windows y acciones de archivos de la estantería (Win32).
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HANDLE, HGLOBAL, POINT};
use windows::Win32::System::Com::IDataObject;
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, GetClipboardSequenceNumber, IsClipboardFormatAvailable,
    OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::System::Ole::DROPEFFECT_COPY;
use windows::Win32::UI::Shell::{BHID_DataObject, IShellItem, SHCreateItemFromParsingName, SHDoDragDrop, ShellExecuteW, DROPFILES};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

const CF_UNICODETEXT: u32 = 13;
const CF_HDROP: u32 = 15;

fn wide(s: &str) -> Vec<u16> {
    std::ffi::OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

pub fn sequence() -> u32 {
    unsafe { GetClipboardSequenceNumber() }
}

/// Cierra el portapapeles al salir del ámbito.
struct Open;
impl Open {
    fn new() -> Option<Self> {
        unsafe { OpenClipboard(None).ok().map(|_| Open) }
    }
}
impl Drop for Open {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseClipboard();
        }
    }
}

/// Texto actual del portapapeles. `Err(())` si no se pudo abrir (otra app lo tiene: reintentar).
/// `Ok(None)` si no hay texto o el contenido pide no ser vigilado (gestores de contraseñas).
pub fn read_text() -> Result<Option<String>, ()> {
    let _open = Open::new().ok_or(())?;
    unsafe {
        let exclude = RegisterClipboardFormatW(w!("ExcludeClipboardContentFromMonitorProcessing"));
        if exclude != 0 && IsClipboardFormatAvailable(exclude).is_ok() {
            return Ok(None);
        }
        if IsClipboardFormatAvailable(CF_UNICODETEXT).is_err() {
            return Ok(None);
        }
        let Ok(h) = GetClipboardData(CF_UNICODETEXT) else { return Ok(None) };
        let g = HGLOBAL(h.0);
        let p = GlobalLock(g) as *const u16;
        if p.is_null() {
            return Ok(None);
        }
        // El bloque puede no terminar en NUL: nunca leer más allá de su tamaño.
        let units = GlobalSize(g) / 2;
        let text = super::history::wide_until_nul(std::slice::from_raw_parts(p, units));
        let _ = GlobalUnlock(g);
        Ok(Some(text))
    }
}

/// Copia `bytes` a memoria global y la entrega al portapapeles (que pasa a ser su dueño).
unsafe fn set_global(format: u32, bytes: &[u8]) -> bool {
    unsafe {
        let Ok(g) = GlobalAlloc(GMEM_MOVEABLE, bytes.len()) else { return false };
        let p = GlobalLock(g) as *mut u8;
        if p.is_null() {
            return false;
        }
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len());
        let _ = GlobalUnlock(g);
        SetClipboardData(format, Some(HANDLE(g.0))).is_ok()
    }
}

fn u16_bytes(v: &[u16]) -> Vec<u8> {
    v.iter().flat_map(|c| c.to_le_bytes()).collect()
}

pub fn write_text(text: &str) -> bool {
    let Some(_open) = Open::new() else { return false };
    unsafe { EmptyClipboard().is_ok() && set_global(CF_UNICODETEXT, &u16_bytes(&wide(text))) }
}

/// Copia archivos como en el Explorador (CF_HDROP + efecto "copiar").
pub fn write_files(paths: &[String]) -> bool {
    if paths.is_empty() {
        return false;
    }
    let mut list: Vec<u16> = Vec::new();
    for p in paths {
        list.extend(std::ffi::OsStr::new(p).encode_wide());
        list.push(0);
    }
    list.push(0);
    let header = DROPFILES { pFiles: std::mem::size_of::<DROPFILES>() as u32, pt: POINT::default(), fNC: false.into(), fWide: true.into() };
    let mut bytes = unsafe {
        std::slice::from_raw_parts(&header as *const DROPFILES as *const u8, std::mem::size_of::<DROPFILES>()).to_vec()
    };
    bytes.extend(u16_bytes(&list));
    let Some(_open) = Open::new() else { return false };
    unsafe {
        if EmptyClipboard().is_err() || !set_global(CF_HDROP, &bytes) {
            return false;
        }
        let effect = RegisterClipboardFormatW(w!("Preferred DropEffect"));
        if effect != 0 {
            set_global(effect, &DROPEFFECT_COPY.0.to_le_bytes());
        }
    }
    true
}

/// Abre con la app predeterminada (o el Explorador si es carpeta).
pub fn open(path: &str) -> bool {
    let p = wide(path);
    let r = unsafe { ShellExecuteW(None, w!("open"), PCWSTR(p.as_ptr()), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL) };
    r.0 as isize > 32
}

/// Arrastra un archivo fuera de Nala. Debe llamarse en el hilo principal (STA con OLE) mientras
/// el botón del ratón sigue pulsado; vuelve cuando se suelta.
pub fn drag_out(path: &str) -> bool {
    if !Path::new(path).exists() {
        return false;
    }
    let p = wide(path);
    unsafe {
        let Ok(item) = SHCreateItemFromParsingName::<_, _, IShellItem>(PCWSTR(p.as_ptr()), None) else { return false };
        let Ok(data) = item.BindToHandler::<_, IDataObject>(None, &BHID_DataObject) else { return false };
        SHDoDragDrop(None, &data, None, DROPEFFECT_COPY).is_ok()
    }
}
