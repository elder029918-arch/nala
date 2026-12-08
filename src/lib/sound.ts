// Sonido de recordatorio generado con WebAudio (sin archivos de audio).
let ctx: AudioContext | null = null;

/** Dos notas suaves. `kind` cambia el tono: foco/descanso, tareas, agua, eventos. */
export function chime(kind: 'pomo' | 'todo' | 'water' | 'event' = 'todo'): void {
  try {
    ctx ??= new AudioContext();
    const base = { pomo: 660, todo: 587, water: 523, event: 698 }[kind];
    [0, 0.18].forEach((delay, i) => {
      const osc = ctx!.createOscillator();
      const gain = ctx!.createGain();
      osc.type = 'sine';
      osc.frequency.value = base * (i ? 1.5 : 1);
      const t0 = ctx!.currentTime + delay;
      gain.gain.setValueAtTime(0, t0);
      gain.gain.linearRampToValueAtTime(0.18, t0 + 0.02);
      gain.gain.exponentialRampToValueAtTime(0.001, t0 + 0.6);
      osc.connect(gain).connect(ctx!.destination);
      osc.start(t0);
      osc.stop(t0 + 0.65);
    });
  } catch {
    // Sin audio disponible: el aviso visual basta.
  }
}
