// Registra las páginas del notch. El orden visible lo deciden los ajustes (ver order.ts).
import { registerPage } from './registry';
import { PAGE_META } from './meta';
import HomePage from './home/HomePage.svelte';

registerPage({ id: 'home', ...PAGE_META.home, component: HomePage });
