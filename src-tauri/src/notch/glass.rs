//! Vidrio esmerilado detrás de la píldora, con alternativa opaca.
//!
//! `Acrylic` = la píldora se dibuja translúcida; `Fallback` = opaca. El desenfoque real
//! de Windows (acrylic) no se aplica: difuminaría también la zona de la mascota
//! (ver README, limitaciones conocidas).

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum GlassMode {
    Acrylic,
    Fallback,
}

/// Vidrio solo si el usuario lo quiere, Windows tiene la transparencia activada y no hay ahorro de batería.
pub fn glass_mode(enabled: bool, transparency_on: bool, battery_saver: bool) -> GlassMode {
    if enabled && transparency_on && !battery_saver {
        GlassMode::Acrylic
    } else {
        GlassMode::Fallback
    }
}

/// Lee `EnableTransparency` de la personalización de Windows; si no existe, se asume activada.
#[cfg(windows)]
pub fn transparency_on() -> bool {
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
    use windows::core::w;
    let mut value: u32 = 1;
    let mut size = std::mem::size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
            w!("EnableTransparency"),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut value as *mut u32 as *mut core::ffi::c_void),
            Some(&mut size),
        )
    };
    if status.is_err() { true } else { value != 0 }
}

#[cfg(not(windows))]
pub fn transparency_on() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acrylic_only_when_all_allow() {
        assert_eq!(glass_mode(true, true, false), GlassMode::Acrylic);
    }

    #[test]
    fn fallback_cases() {
        for (e, t, b) in [(false, true, false), (true, false, false), (true, true, true)] {
            assert_eq!(glass_mode(e, t, b), GlassMode::Fallback);
        }
    }
}
