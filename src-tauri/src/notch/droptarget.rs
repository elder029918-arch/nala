//! Destino de arrastre nativo (OLE) para el notch.
//!
//! WebView2 no registra destino en sus ventanas internas del notch (diagnosticado en la fase 9 con
//! la propiedad `OleDropTargetInterface`), así que Windows mostraba el cursor de prohibido. Nala
//! registra el suyo en la ventana y en todas sus hijas y avisa al frontend con eventos.

/// DROPEFFECT_COPY si lo que se arrastra son archivos; DROPEFFECT_NONE si no.
pub fn effect_for(has_files: bool) -> u32 {
    if has_files { 1 } else { 0 }
}

#[cfg(windows)]
pub use win::install;

#[cfg(not(windows))]
pub fn install(_app: &tauri::AppHandle) {}

#[cfg(windows)]
mod win {
    use std::collections::HashSet;
    use std::sync::{Mutex, OnceLock};

    use tauri::{AppHandle, Emitter};
    use windows::core::{implement, Ref, Result, BOOL};
    use windows::Win32::Foundation::{HWND, LPARAM, POINTL};
    use windows::Win32::System::Com::{IDataObject, DVASPECT_CONTENT, FORMATETC, TYMED_HGLOBAL};
    use windows::Win32::System::Ole::{
        IDropTarget, IDropTarget_Impl, OleInitialize, RegisterDragDrop, ReleaseStgMedium, RevokeDragDrop, CF_HDROP,
        DROPEFFECT,
    };
    use windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS;
    use windows::Win32::UI::Shell::{DragQueryFileW, HDROP};
    use windows::Win32::UI::WindowsAndMessaging::EnumChildWindows;

    use super::effect_for;

    /// Ventanas en las que ya hay un destino nuestro.
    fn registered() -> &'static Mutex<HashSet<isize>> {
        static R: OnceLock<Mutex<HashSet<isize>>> = OnceLock::new();
        R.get_or_init(|| Mutex::new(HashSet::new()))
    }

    fn hdrop_format() -> FORMATETC {
        FORMATETC {
            cfFormat: CF_HDROP.0,
            ptd: std::ptr::null_mut(),
            dwAspect: DVASPECT_CONTENT.0,
            lindex: -1,
            tymed: TYMED_HGLOBAL.0 as u32,
        }
    }

    fn has_files(data: &IDataObject) -> bool {
        unsafe { data.QueryGetData(&hdrop_format()).is_ok() }
    }

    fn paths(data: &IDataObject) -> Vec<String> {
        let mut out = Vec::new();
        unsafe {
            let Ok(mut medium) = data.GetData(&hdrop_format()) else { return out };
            let hdrop = HDROP(medium.u.hGlobal.0);
            let count = DragQueryFileW(hdrop, u32::MAX, None);
            for i in 0..count {
                let len = DragQueryFileW(hdrop, i, None) as usize;
                let mut buf = vec![0u16; len + 1];
                DragQueryFileW(hdrop, i, Some(&mut buf));
                out.push(String::from_utf16_lossy(&buf[..len]));
            }
            ReleaseStgMedium(&mut medium);
        }
        out
    }

    #[implement(IDropTarget)]
    struct Target {
        app: AppHandle,
        files: Mutex<bool>,
    }

    impl IDropTarget_Impl for Target_Impl {
        fn DragEnter(&self, data: Ref<'_, IDataObject>, _k: MODIFIERKEYS_FLAGS, _pt: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
            let files = data.as_ref().is_some_and(has_files);
            *self.files.lock().unwrap() = files;
            unsafe { *effect = DROPEFFECT(effect_for(files)) };
            if files {
                let _ = self.app.emit("nala://drop-enter", ());
            }
            Ok(())
        }

        fn DragOver(&self, _k: MODIFIERKEYS_FLAGS, _pt: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
            unsafe { *effect = DROPEFFECT(effect_for(*self.files.lock().unwrap())) };
            Ok(())
        }

        fn DragLeave(&self) -> Result<()> {
            let _ = self.app.emit("nala://drop-leave", ());
            Ok(())
        }

        fn Drop(&self, data: Ref<'_, IDataObject>, _k: MODIFIERKEYS_FLAGS, _pt: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
            let list = data.as_ref().map(paths).unwrap_or_default();
            unsafe { *effect = DROPEFFECT(effect_for(!list.is_empty())) };
            if list.is_empty() {
                let _ = self.app.emit("nala://drop-leave", ());
            } else {
                let _ = self.app.emit("nala://drop", list);
            }
            Ok(())
        }
    }

    unsafe extern "system" fn collect(child: HWND, l: LPARAM) -> BOOL {
        let v = unsafe { &mut *(l.0 as *mut Vec<HWND>) };
        v.push(child);
        BOOL(1)
    }

    fn register(hwnd: HWND, target: &IDropTarget) {
        let mut set = registered().lock().unwrap();
        if set.contains(&(hwnd.0 as isize)) {
            return;
        }
        unsafe {
            let _ = RevokeDragDrop(hwnd);
            if RegisterDragDrop(hwnd, target).is_ok() {
                set.insert(hwnd.0 as isize);
            }
        }
    }

    /// Registra el destino en la ventana del notch y en sus hijas nuevas. Hilo principal (OLE).
    pub fn install(app: &AppHandle) {
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || {
            let Some(win) = super::super::notch_window(&handle) else { return };
            let Ok(top) = win.hwnd() else { return };
            unsafe {
                let _ = OleInitialize(None);
            }
            static TARGET: OnceLock<usize> = OnceLock::new();
            // Un único objeto destino para todas las ventanas (vive lo que la app).
            let ptr = *TARGET.get_or_init(|| {
                let t: IDropTarget = Target { app: handle.clone(), files: Mutex::new(false) }.into();
                Box::into_raw(Box::new(t)) as usize
            });
            let target = unsafe { &*(ptr as *const IDropTarget) };
            let top = HWND(top.0);
            let mut children: Vec<HWND> = Vec::new();
            unsafe {
                let _ = EnumChildWindows(Some(top), Some(collect), LPARAM(&mut children as *mut _ as isize));
            }
            register(top, target);
            for c in children {
                register(c, target);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_are_copied_anything_else_is_refused() {
        assert_eq!(effect_for(true), 1);
        assert_eq!(effect_for(false), 0);
    }
}
