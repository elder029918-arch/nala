//! Reconocimiento de texto con el OCR integrado de Windows (sin conexión).
use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine;
use windows::Storage::Streams::DataWriter;

use super::geom;

#[derive(Debug, PartialEq)]
pub enum OcrError {
    NoLanguage,
    Failed,
}

/// Idiomas de OCR instalados (nombre visible).
pub fn languages() -> Vec<String> {
    let Ok(list) = OcrEngine::AvailableRecognizerLanguages() else { return vec![] };
    let n = list.Size().unwrap_or(0);
    (0..n).filter_map(|i| list.GetAt(i).ok()?.DisplayName().ok().map(|s| s.to_string())).collect()
}

/// Texto de una imagen BGRA. Escala la imagen para que el OCR lea mejor letras pequeñas.
pub fn recognize(bgra: &[u8], w: u32, h: u32) -> Result<String, OcrError> {
    let engine = OcrEngine::TryCreateFromUserProfileLanguages().map_err(|_| OcrError::NoLanguage)?;
    let max = OcrEngine::MaxImageDimension().unwrap_or(2600);
    let (px, w, h) = geom::resize_bgra(bgra, w, h, geom::scale_for_ocr(w, h, max));
    let run = || -> windows::core::Result<String> {
        let writer = DataWriter::new()?;
        writer.WriteBytes(&px)?;
        let buffer = writer.DetachBuffer()?;
        let bitmap = SoftwareBitmap::CreateCopyFromBuffer(&buffer, BitmapPixelFormat::Bgra8, w as i32, h as i32)?;
        let result = engine.RecognizeAsync(&bitmap)?.join()?;
        let lines = result.Lines()?;
        let texts: Vec<String> = (0..lines.Size()?).filter_map(|i| lines.GetAt(i).ok()?.Text().ok().map(|s| s.to_string())).collect();
        Ok(geom::join_lines(&texts))
    };
    run().map_err(|_| OcrError::Failed)
}
