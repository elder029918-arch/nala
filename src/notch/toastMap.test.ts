import { hudToast, alertToast, batteryToast, screenToast } from './toastMap';

test('aviso cuando el móvil empieza y deja de ver la pantalla', () => {
  expect(screenToast(true, 0)).toMatchObject({ kind: 'screen', icon: '📱', text: 'Tu móvil está viendo la pantalla', until: 4000 });
  expect(screenToast(false, 0).text).toBe('El móvil dejó de ver la pantalla');
});

test('volumen con barra y silencio', () => {
  const v = hudToast({ kind: 'volume', value: 0.42, muted: false }, 0)!;
  expect(v.setting).toBe('volume');
  expect(v.toast).toMatchObject({ kind: 'volume', text: 'Volumen 42 %', value: 0.42, until: 1500 });
  expect(hudToast({ kind: 'volume', value: 0.42, muted: true }, 0)!.toast.text).toBe('Silencio');
});

test('brillo, mayúsculas e idioma', () => {
  expect(hudToast({ kind: 'brightness', value: 70 }, 0)!.toast).toMatchObject({ text: 'Brillo 70 %', value: 0.7 });
  expect(hudToast({ kind: 'capsLock', on: true }, 0)!.toast.text).toBe('Bloq Mayús activado');
  expect(hudToast({ kind: 'keyboardLayout', label: 'EN' }, 0)!.toast.text).toBe('Teclado: EN');
  expect(hudToast({ kind: 'keyboardLayout', label: 'EN' }, 0)!.setting).toBe('keyboardLayout');
});

test('avisos de red y bluetooth duran 3 s', () => {
  const w = alertToast({ kind: 'wifiConnected', name: 'Casa' }, 100)!;
  expect(w).toMatchObject({ setting: 'wifi', toast: { kind: 'net', text: 'Conectado a Casa', until: 3100 } });
  expect(alertToast({ kind: 'noInternet' }, 0)!.toast.text).toBe('Sin internet');
  expect(alertToast({ kind: 'internetBack' }, 0)!.toast.text).toBe('Internet de vuelta');
  expect(alertToast({ kind: 'bluetoothAudio', name: 'Buds' }, 0)).toMatchObject({ setting: 'bluetooth', toast: { text: 'Buds conectado' } });
});

test('batería: un aviso por evento', () => {
  expect(batteryToast('Low', 0)!.toast.text).toBe('Batería baja');
  expect(batteryToast('Critical', 0)!.toast.text).toBe('Batería crítica');
  expect(batteryToast('Plugged', 0)!.toast.text).toBe('Cargador conectado');
  expect(batteryToast('Unplugged', 0)!.toast.text).toBe('Cargador desconectado');
  expect(batteryToast('Full', 0)).toMatchObject({ setting: 'battery', toast: { kind: 'battery', text: 'Batería llena' } });
});

test('evento desconocido se ignora', () => {
  expect(hudToast({ kind: 'otro' } as never, 0)).toBeNull();
});
