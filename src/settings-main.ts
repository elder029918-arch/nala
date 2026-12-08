import { mount } from 'svelte';
import SettingsApp from './settings/SettingsApp.svelte';

export default mount(SettingsApp, { target: document.getElementById('app')! });
