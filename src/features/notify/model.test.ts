import { describe, expect, it } from 'vitest';
import { addNotif, notifLine, type Notif } from './model';

const n = (id: number, over: Partial<Notif> = {}): Notif => ({ id, app: 'WhatsApp', aumid: 'W!App', title: 'Ana', body: 'Hola', at: id, ...over });

describe('lista de notificaciones', () => {
  it('la más reciente primero, sin duplicados y como mucho 50', () => {
    let list: Notif[] = [];
    for (let i = 1; i <= 60; i++) list = addNotif(list, n(i));
    list = addNotif(list, n(60));
    expect(list).toHaveLength(50);
    expect(list[0].id).toBe(60);
    expect(list.filter((x) => x.id === 60)).toHaveLength(1);
  });
});

describe('texto de la píldora', () => {
  it('sin vista previa no expone el cuerpo; sin título usa la app', () => {
    expect(notifLine(n(1), true)).toEqual({ who: 'Ana', text: 'Hola' });
    expect(notifLine(n(1), false)).toEqual({ who: 'Ana', text: '' });
    expect(notifLine(n(1, { title: '' }), true)).toEqual({ who: 'WhatsApp', text: 'Hola' });
  });
});
