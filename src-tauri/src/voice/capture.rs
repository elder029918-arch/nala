//! Grabación del micrófono por defecto con cpal. Todo queda en memoria.
use super::audio::{self, Silence};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Sample, SampleFormat};

/// Graba hasta que `stop` se active, pasen `max` o (si `end_on_silence`) haya
/// 1,2 s de silencio tras oír voz. Devuelve PCM mono a 16 kHz.
pub fn record(
    stop: &AtomicBool,
    end_on_silence: bool,
    max: Duration,
    mut on_level: impl FnMut(f32),
) -> Result<Vec<i16>, &'static str> {
    const NO_MIC: &str = "No encuentro el micrófono";
    let host = cpal::default_host();
    let device = host.default_input_device().ok_or(NO_MIC)?;
    let supported = device.default_input_config().map_err(|_| NO_MIC)?;
    let format = supported.sample_format();
    let config: cpal::StreamConfig = supported.into();
    let channels = config.channels;
    let rate = config.sample_rate.0;

    let raw: Arc<Mutex<Vec<f32>>> = Arc::new(Mutex::new(Vec::new()));
    let err = |_e: cpal::StreamError| {};
    let stream = match format {
        SampleFormat::F32 => {
            let buf = raw.clone();
            device.build_input_stream(&config, move |d: &[f32], _: &_| buf.lock().unwrap().extend_from_slice(d), err, None)
        }
        SampleFormat::I16 => {
            let buf = raw.clone();
            device.build_input_stream(
                &config,
                move |d: &[i16], _: &_| buf.lock().unwrap().extend(d.iter().map(|s| s.to_sample::<f32>())),
                err,
                None,
            )
        }
        SampleFormat::U16 => {
            let buf = raw.clone();
            device.build_input_stream(
                &config,
                move |d: &[u16], _: &_| buf.lock().unwrap().extend(d.iter().map(|s| s.to_sample::<f32>())),
                err,
                None,
            )
        }
        _ => return Err(NO_MIC),
    }
    .map_err(|_| NO_MIC)?;
    stream.play().map_err(|_| NO_MIC)?;

    let started = Instant::now();
    // El audio original (mono, a la frecuencia del micrófono) se convierte al final con filtro;
    // lo de cada turno solo sirve para el nivel y para detectar el silencio.
    let mut native: Vec<f32> = Vec::new();
    let mut silence = Silence::new();
    let frame = channels.max(1) as usize;
    loop {
        std::thread::sleep(Duration::from_millis(60));
        let chunk: Vec<f32> = {
            let mut b = raw.lock().unwrap();
            // Solo marcos completos; el resto espera al siguiente turno.
            let take = b.len() / frame * frame;
            b.drain(..take).collect()
        };
        let mono = audio::to_mono_16k(&chunk, channels, rate);
        native.extend(audio::to_mono(&chunk, channels));
        if !mono.is_empty() {
            on_level(audio::level(&mono));
            let quiet = silence.push(&mono);
            if end_on_silence && quiet {
                break;
            }
        }
        if stop.load(Ordering::Relaxed) || started.elapsed() >= max {
            break;
        }
    }
    drop(stream);
    Ok(audio::resample_16k(&native, rate))
}
