// Registro de páginas del notch. Cada función nueva = una página registrada aquí.
import type { Component } from 'svelte';

export interface NalaPage {
  id: string;
  title: string;
  icon: string;
  component: Component;
  compact?: Component;
}

const registered: NalaPage[] = [];

export function registerPage(p: NalaPage): void {
  if (registered.some((r) => r.id === p.id)) {
    throw new Error(`Página duplicada: ${p.id}`);
  }
  registered.push(p);
}

export function pages(): NalaPage[] {
  return [...registered];
}
