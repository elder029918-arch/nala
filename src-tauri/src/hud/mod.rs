//! HUD: volumen, brillo, Bloq Mayús e idioma del teclado; también vigila la salida de audio
//! (auriculares Bluetooth) y la red para los avisos.

pub mod model;
#[cfg(windows)]
mod win;

use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

fn emit<T: serde::Serialize + Clone + std::fmt::Debug>(app: &AppHandle, event: &str, payload: T) {
    #[cfg(debug_assertions)]
    eprintln!("[nala] {event}: {payload:?}");
    let _ = app.emit(event, payload);
}

/// Arranca los hilos de HUD (250 ms), brillo (1 s) y red (3 s).
/// Último volumen leído (0..=100); `u8::MAX` si aún no se sabe o no hay salida de audio.
static VOLUME: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(u8::MAX);

/// Volumen actual del sistema (para la página del móvil). Silenciado cuenta como 0.
pub fn current_volume() -> Option<u8> {
    Some(VOLUME.load(std::sync::atomic::Ordering::Relaxed)).filter(|v| *v <= 100)
}

/// Volumen del sistema para el asistente.
pub fn set_volume(action: &crate::assistant::intent::VolumeAction) {
    #[cfg(windows)]
    win::set_volume(action.clone());
    #[cfg(not(windows))]
    let _ = action;
}

pub fn spawn(app: AppHandle) {
    #[cfg(windows)]
    {
        use crate::alerts::{AudioTracker, NetTracker};
        use model::{BrightnessTracker, HudTracker};

        let a = app.clone();
        thread::spawn(move || {
            crate::media::init_com_thread();
            let mut audio = win::Audio::new().ok();
            let mut hud = HudTracker::default();
            let mut bt = AudioTracker::default();
            let mut tick: u64 = 0;
            loop {
                if tick % 8 == 0 {
                    let dev = audio.as_mut().and_then(|x| x.refresh_device());
                    if let Some(ev) = bt.update(dev.as_ref()) {
                        emit(&a, "nala://alert", ev);
                    }
                }
                let sample = win::sample(audio.as_ref());
                let level = sample.volume.map(|v| if sample.muted { 0 } else { (v * 100.0).round() as u8 }).unwrap_or(u8::MAX);
                VOLUME.store(level, std::sync::atomic::Ordering::Relaxed);
                for ev in hud.update(&sample) {
                    emit(&a, "nala://hud", ev);
                }
                tick += 1;
                thread::sleep(Duration::from_millis(250));
            }
        });

        let a = app.clone();
        thread::spawn(move || {
            let probe = win::Brightness::new();
            let mut tracker = BrightnessTracker::default();
            while tracker.active() {
                if let Some(ev) = tracker.update(probe.read()) {
                    emit(&a, "nala://hud", ev);
                }
                thread::sleep(Duration::from_secs(1));
            }
            #[cfg(debug_assertions)]
            eprintln!("[nala] brillo no disponible: se deja de consultar");
        });

        thread::spawn(move || {
            crate::media::init_com_thread();
            let mut net = NetTracker::default();
            loop {
                if let Some(ev) = net.update(&win::net_sample()) {
                    emit(&app, "nala://alert", ev);
                }
                thread::sleep(Duration::from_secs(3));
            }
        });
    }
    #[cfg(not(windows))]
    let _ = app;
}

/// Sonda manual de las APIs reales: `cargo test probe_windows -- --ignored --nocapture`.
#[cfg(all(test, windows))]
mod probe {
    use super::win;

    #[test]
    #[ignore]
    fn probe_windows() {
        crate::media::init_com_thread();
        let mut audio = win::Audio::new().ok();
        let dev = audio.as_mut().and_then(|a| a.refresh_device());
        println!("audio: {dev:?}");
        println!("hud: {:?}", win::sample(audio.as_ref()));
        println!("brillo: {:?}", win::Brightness::new().read());
        println!("red: {:?}", win::net_sample());
        println!("media: {:?}", crate::media::probe_read());
    }
}
