// Resultado del último OCR (lo manda Rust al terminar). Se descarta solo a los 20 s.
import { listen } from '@tauri-apps/api/event';
import { writable } from 'svelte/store';

export type OcrResult = { text: string | null; error: 'noLanguage' | 'noText' | 'failed' | null };

export const OCR_CARD_MS = 20_000;
export const ocr = writable<OcrResult | null>(null);
let timer: ReturnType<typeof setTimeout> | undefined;

export function dismissOcr(): void {
  clearTimeout(timer);
  ocr.set(null);
}

export async function initOcrStore(): Promise<void> {
  await listen<OcrResult>('nala://ocr', (e) => {
    clearTimeout(timer);
    ocr.set(e.payload);
    timer = setTimeout(() => ocr.set(null), OCR_CARD_MS);
  });
}
