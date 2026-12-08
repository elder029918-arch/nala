// Anillo de estado actual (lo usan el notch cerrado y la página de inicio).
import { derived } from 'svelte/store';
import { settings } from '../lib/settings';
import { power } from '../lib/power';
import { now } from '../lib/clock';
import { water } from '../features/water/store';
import { todos } from '../features/todo/store';
import { today } from '../features/water/model';
import { doneToday, todayList } from '../features/todo/model';
import { ringValue } from './ringValue';

export const ring = derived([settings, power, now, water, todos], ([$s, $p, $n, $w, $t]) => {
  const ms = $n.getTime();
  return ringValue($s.ring, {
    hasBattery: $p.hasBattery,
    percent: $p.percent,
    ac: $p.ac,
    waterMl: today($w, ms),
    goalMl: $s.water.goalMl,
    done: doneToday($t, ms),
    total: todayList($t, ms).length,
  });
});
