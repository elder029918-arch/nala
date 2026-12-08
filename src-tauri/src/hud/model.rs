//! Decisiones puras del HUD: qué cambio merece un indicador.

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct HudSample {
    /// 0..1, `None` si no hay dispositivo de salida.
    pub volume: Option<f32>,
    pub muted: bool,
    pub caps: bool,
    /// Nombre corto del idioma del teclado ("ES", "EN"…).
    pub layout: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum HudEvent {
    Volume { value: f32, muted: bool },
    Brightness { value: u8 },
    CapsLock { on: bool },
    KeyboardLayout { label: String },
}

/// Cambio mínimo de volumen que se muestra (1 %).
const VOLUME_STEP: f32 = 0.01;
/// Fallos seguidos de lectura de brillo tras los que se deja de consultar.
const BRIGHTNESS_MAX_FAILURES: u8 = 3;

/// Compara muestras de volumen, Bloq Mayús e idioma; la primera no emite.
#[derive(Default)]
pub struct HudTracker {
    last: Option<HudSample>,
}

impl HudTracker {
    pub fn update(&mut self, cur: &HudSample) -> Vec<HudEvent> {
        let mut out = vec![];
        let Some(prev) = self.last.as_mut() else {
            self.last = Some(cur.clone());
            return out;
        };
        if let Some(v) = cur.volume {
            let moved = prev.volume.is_none_or(|p| (p - v).abs() >= VOLUME_STEP);
            if moved || prev.muted != cur.muted {
                out.push(HudEvent::Volume { value: v, muted: cur.muted });
                prev.volume = Some(v);
                prev.muted = cur.muted;
            }
        }
        if prev.caps != cur.caps {
            out.push(HudEvent::CapsLock { on: cur.caps });
            prev.caps = cur.caps;
        }
        if !cur.layout.is_empty() && prev.layout != cur.layout {
            if !prev.layout.is_empty() {
                out.push(HudEvent::KeyboardLayout { label: cur.layout.clone() });
            }
            prev.layout = cur.layout.clone();
        }
        out
    }
}

/// Brillo: la primera lectura no emite y tras 3 fallos seguidos se deja de consultar.
#[derive(Default)]
pub struct BrightnessTracker {
    last: Option<u8>,
    failures: u8,
}

impl BrightnessTracker {
    pub fn active(&self) -> bool {
        self.failures < BRIGHTNESS_MAX_FAILURES
    }

    pub fn update(&mut self, reading: Option<u8>) -> Option<HudEvent> {
        let Some(v) = reading else {
            self.failures = self.failures.saturating_add(1);
            return None;
        };
        self.failures = 0;
        let prev = self.last.replace(v);
        match prev {
            Some(p) if p != v => Some(HudEvent::Brightness { value: v }),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(vol: f32, muted: bool, caps: bool, layout: &str) -> HudSample {
        HudSample { volume: Some(vol), muted, caps, layout: layout.into() }
    }

    #[test]
    fn first_sample_silent() {
        let mut t = HudTracker::default();
        assert!(t.update(&s(0.5, false, false, "ES")).is_empty());
    }

    #[test]
    fn volume_change_emits() {
        let mut t = HudTracker::default();
        t.update(&s(0.5, false, false, "ES"));
        assert_eq!(t.update(&s(0.6, false, false, "ES")), vec![HudEvent::Volume { value: 0.6, muted: false }]);
        assert_eq!(t.update(&s(0.6, true, false, "ES")), vec![HudEvent::Volume { value: 0.6, muted: true }]);
    }

    #[test]
    fn tiny_volume_jitter_ignored() {
        let mut t = HudTracker::default();
        t.update(&s(0.5, false, false, "ES"));
        assert!(t.update(&s(0.505, false, false, "ES")).is_empty());
    }

    #[test]
    fn caps_toggle_emits() {
        let mut t = HudTracker::default();
        t.update(&s(0.5, false, false, "ES"));
        assert_eq!(t.update(&s(0.5, false, true, "ES")), vec![HudEvent::CapsLock { on: true }]);
    }

    #[test]
    fn layout_change_emits() {
        let mut t = HudTracker::default();
        t.update(&s(0.5, false, false, "ES"));
        assert_eq!(t.update(&s(0.5, false, false, "EN")), vec![HudEvent::KeyboardLayout { label: "EN".into() }]);
    }

    #[test]
    fn brightness_first_reading_silent_then_change_emits() {
        let mut b = BrightnessTracker::default();
        assert_eq!(b.update(Some(40)), None);
        assert_eq!(b.update(Some(40)), None);
        assert_eq!(b.update(Some(60)), Some(HudEvent::Brightness { value: 60 }));
    }

    #[test]
    fn brightness_disabled_after_three_failures() {
        let mut b = BrightnessTracker::default();
        assert!(b.active());
        b.update(None);
        b.update(None);
        assert!(b.active());
        b.update(None);
        assert!(!b.active());
    }

    #[test]
    fn brightness_failure_count_resets_on_success() {
        let mut b = BrightnessTracker::default();
        b.update(None);
        b.update(None);
        b.update(Some(50));
        b.update(None);
        assert!(b.active());
    }
}
