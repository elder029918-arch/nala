//! Envoltorios finos de Windows para el HUD y los avisos. Se verifican a mano.

use super::model::HudSample;
use crate::alerts::{AudioDevice, NetSample};
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::Globalization::{GetLocaleInfoW, LOCALE_SISO639LANGNAME};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator, eConsole, eRender};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, STGM_READ};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, GetKeyboardLayout, VK_CAPITAL};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
use windows::core::{GUID, Result};

/// PKEY_Device_FriendlyName y PKEY_Device_EnumeratorName ({A45C254E-…}, 14 y 24).
const DEVICE_FMTID: GUID = GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0);
const PKEY_FRIENDLY_NAME: PROPERTYKEY = PROPERTYKEY { fmtid: DEVICE_FMTID, pid: 14 };
const PKEY_ENUMERATOR_NAME: PROPERTYKEY = PROPERTYKEY { fmtid: DEVICE_FMTID, pid: 24 };

/// Salida de audio por defecto y su control de volumen.
pub struct Audio {
    enumerator: IMMDeviceEnumerator,
    device_id: Option<String>,
    volume: Option<IAudioEndpointVolume>,
}

impl Audio {
    pub fn new() -> Result<Self> {
        let enumerator: IMMDeviceEnumerator = unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)? };
        Ok(Self { enumerator, device_id: None, volume: None })
    }

    /// Relee el dispositivo por defecto; si cambió, vuelve a abrir su volumen.
    pub fn refresh_device(&mut self) -> Option<AudioDevice> {
        let device: IMMDevice = unsafe { self.enumerator.GetDefaultAudioEndpoint(eRender, eConsole).ok()? };
        let id = unsafe { device.GetId().ok()?.to_string().ok()? };
        if self.device_id.as_deref() != Some(id.as_str()) {
            self.volume = unsafe { device.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None).ok() };
            self.device_id = Some(id.clone());
        }
        let store = unsafe { device.OpenPropertyStore(STGM_READ).ok()? };
        let read = |key: &PROPERTYKEY| unsafe { store.GetValue(key).map(|v| v.to_string()).unwrap_or_default() };
        let enumerator = read(&PKEY_ENUMERATOR_NAME).to_uppercase();
        Some(AudioDevice {
            id,
            name: read(&PKEY_FRIENDLY_NAME),
            bluetooth: enumerator.starts_with("BTH"),
        })
    }

    fn volume(&self) -> (Option<f32>, bool) {
        let Some(v) = &self.volume else { return (None, false) };
        unsafe {
            let level = v.GetMasterVolumeLevelScalar().ok();
            let muted = v.GetMute().map(|b| b.as_bool()).unwrap_or(false);
            (level, muted)
        }
    }
}

/// Idioma del teclado de la ventana en primer plano ("ES", "EN"…).
fn keyboard_layout() -> String {
    unsafe {
        let hwnd = GetForegroundWindow();
        let tid = GetWindowThreadProcessId(hwnd, None);
        let hkl = GetKeyboardLayout(tid);
        let langid = (hkl.0 as usize & 0xffff) as u32;
        let mut buf = [0u16; 9];
        let n = GetLocaleInfoW(langid, LOCALE_SISO639LANGNAME, Some(&mut buf));
        if n <= 1 {
            return String::new();
        }
        String::from_utf16_lossy(&buf[..(n as usize - 1)]).to_uppercase()
    }
}

pub fn sample(audio: Option<&Audio>) -> HudSample {
    let (volume, muted) = audio.map(|a| a.volume()).unwrap_or((None, false));
    let caps = unsafe { GetKeyState(VK_CAPITAL.0 as i32) & 1 == 1 };
    HudSample { volume, muted, caps, layout: keyboard_layout() }
}

/// Brillo de la pantalla integrada por WMI (`None` si no hay o falla).
pub struct Brightness {
    conn: Option<wmi::WMIConnection>,
}

#[derive(serde::Deserialize)]
#[serde(rename = "WmiMonitorBrightness")]
#[serde(rename_all = "PascalCase")]
struct WmiMonitorBrightness {
    current_brightness: u8,
}

impl Brightness {
    pub fn new() -> Self {
        let conn = wmi::COMLibrary::new()
            .ok()
            .and_then(|com| wmi::WMIConnection::with_namespace_path("root\\WMI", com).ok());
        Self { conn }
    }

    pub fn read(&self) -> Option<u8> {
        let rows: Vec<WmiMonitorBrightness> = self.conn.as_ref()?.query().ok()?;
        rows.first().map(|r| r.current_brightness)
    }
}

/// Estado de internet y Wi‑Fi actual.
pub fn net_sample() -> NetSample {
    use windows::Networking::Connectivity::{NetworkConnectivityLevel, NetworkInformation};
    let Ok(profile) = NetworkInformation::GetInternetConnectionProfile() else {
        return NetSample::default();
    };
    let internet = profile
        .GetNetworkConnectivityLevel()
        .is_ok_and(|l| l == NetworkConnectivityLevel::InternetAccess);
    let wifi = if profile.IsWlanConnectionProfile().unwrap_or(false) {
        profile
            .WlanConnectionProfileDetails()
            .and_then(|d| d.GetConnectedSsid())
            .map(|s| s.to_string())
            .ok()
            .filter(|s| !s.is_empty())
    } else {
        None
    };
    NetSample { internet, wifi }
}

/// Cambia el volumen del sistema (lo usa el asistente). Hilo propio con COM inicializado.
pub fn set_volume(action: crate::assistant::intent::VolumeAction) {
    use crate::assistant::intent::VolumeAction;
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
    std::thread::spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let Ok(en) = CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL) else { return };
        let Ok(dev) = en.GetDefaultAudioEndpoint(eRender, eConsole) else { return };
        let Ok(v) = dev.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None) else { return };
        let cur = v.GetMasterVolumeLevelScalar().unwrap_or(0.5);
        let set = |x: f32| {
            let _ = v.SetMute(false, std::ptr::null());
            let _ = v.SetMasterVolumeLevelScalar(x.clamp(0.0, 1.0), std::ptr::null());
        };
        match action {
            VolumeAction::Up => set(cur + 0.1),
            VolumeAction::Down => set(cur - 0.1),
            VolumeAction::Set(n) => set(n as f32 / 100.0),
            VolumeAction::Mute => {
                let muted = v.GetMute().map(|b| b.as_bool()).unwrap_or(false);
                let _ = v.SetMute(!muted, std::ptr::null());
            }
        }
    });
}
