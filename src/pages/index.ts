// Registra las páginas del notch en orden.
import { registerPage } from './registry';
import HomePage from './home/HomePage.svelte';

registerPage({ id: 'home', title: 'Inicio', icon: '🏠', component: HomePage });
