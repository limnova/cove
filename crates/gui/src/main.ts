import '@fontsource-variable/instrument-sans';
import '@fontsource-variable/jetbrains-mono';
import { mount } from 'svelte';
import './app.css';
import App from './lib/App.svelte';

const target = document.getElementById('app');
if (!target) throw new Error('missing #app mount point');

mount(App, { target });
