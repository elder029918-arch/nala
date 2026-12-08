//! Avisos de red (Wi‑Fi, internet) y de auriculares Bluetooth.

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum AlertEvent {
    WifiConnected { name: String },
    NoInternet,
    InternetBack,
    BluetoothAudio { name: String },
}

/// Estado de red leído de Windows.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct NetSample {
    pub internet: bool,
    /// Nombre de la red Wi‑Fi si la conexión actual es Wi‑Fi.
    pub wifi: Option<String>,
}

/// Dispositivo de salida de audio por defecto.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AudioDevice {
    pub id: String,
    pub name: String,
    pub bluetooth: bool,
}

/// Cambios de red; la primera muestra no emite.
#[derive(Default)]
pub struct NetTracker {
    last: Option<NetSample>,
}

impl NetTracker {
    pub fn update(&mut self, cur: &NetSample) -> Option<AlertEvent> {
        let prev = self.last.replace(cur.clone())?;
        let new_wifi = cur.wifi.as_ref().filter(|w| prev.wifi.as_ref() != Some(*w));
        match (prev.internet, cur.internet) {
            (true, false) => Some(AlertEvent::NoInternet),
            (false, true) => Some(match new_wifi {
                Some(name) => AlertEvent::WifiConnected { name: name.clone() },
                None => AlertEvent::InternetBack,
            }),
            (true, true) => new_wifi.map(|name| AlertEvent::WifiConnected { name: name.clone() }),
            (false, false) => None,
        }
    }
}

/// Avisa cuando el nuevo dispositivo de salida por defecto es Bluetooth; la primera muestra no emite.
#[derive(Default)]
pub struct AudioTracker {
    last: Option<Option<String>>,
}

impl AudioTracker {
    pub fn update(&mut self, cur: Option<&AudioDevice>) -> Option<AlertEvent> {
        let id = cur.map(|d| d.id.clone());
        let prev = self.last.replace(id.clone())?;
        match cur {
            Some(d) if d.bluetooth && prev != id => Some(AlertEvent::BluetoothAudio { name: d.name.clone() }),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn net(internet: bool, wifi: Option<&str>) -> NetSample {
        NetSample { internet, wifi: wifi.map(String::from) }
    }

    #[test]
    fn first_net_sample_silent() {
        let mut t = NetTracker::default();
        assert_eq!(t.update(&net(true, Some("Casa"))), None);
    }

    #[test]
    fn wifi_join_emits_name() {
        let mut t = NetTracker::default();
        t.update(&net(false, None));
        assert_eq!(t.update(&net(true, Some("Casa"))), Some(AlertEvent::WifiConnected { name: "Casa".into() }));
    }

    #[test]
    fn internet_lost_then_back() {
        let mut t = NetTracker::default();
        t.update(&net(true, Some("Casa")));
        assert_eq!(t.update(&net(false, Some("Casa"))), Some(AlertEvent::NoInternet));
        assert_eq!(t.update(&net(false, Some("Casa"))), None);
        assert_eq!(t.update(&net(true, Some("Casa"))), Some(AlertEvent::InternetBack));
    }

    #[test]
    fn switching_wifi_network_emits_new_name() {
        let mut t = NetTracker::default();
        t.update(&net(true, Some("Casa")));
        assert_eq!(t.update(&net(true, Some("Oficina"))), Some(AlertEvent::WifiConnected { name: "Oficina".into() }));
    }

    fn dev(id: &str, bt: bool) -> AudioDevice {
        AudioDevice { id: id.into(), name: format!("Disp {id}"), bluetooth: bt }
    }

    #[test]
    fn first_audio_sample_silent() {
        let mut t = AudioTracker::default();
        assert_eq!(t.update(Some(&dev("bt", true))), None);
    }

    #[test]
    fn bt_default_device_emits() {
        let mut t = AudioTracker::default();
        t.update(Some(&dev("spk", false)));
        assert_eq!(t.update(Some(&dev("bt", true))), Some(AlertEvent::BluetoothAudio { name: "Disp bt".into() }));
        assert_eq!(t.update(Some(&dev("bt", true))), None);
    }

    #[test]
    fn non_bt_device_silent() {
        let mut t = AudioTracker::default();
        t.update(Some(&dev("bt", true)));
        assert_eq!(t.update(Some(&dev("spk", false))), None);
        assert_eq!(t.update(None), None);
    }
}
