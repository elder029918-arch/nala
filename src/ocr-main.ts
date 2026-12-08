import { mount } from 'svelte';
import Overlay from './ocr/Overlay.svelte';

mount(Overlay, { target: document.getElementById('app')! });
