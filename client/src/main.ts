import '@fontsource/rajdhani/latin-600.css';
import '@fontsource/rajdhani/latin-700.css';
import '@fontsource/exo-2/latin-400.css';
import '@fontsource/exo-2/latin-500.css';
import '@fontsource/exo-2/latin-600.css';
import '@fontsource/share-tech-mono/latin-400.css';
import './styles.css';

import { mount } from 'svelte';
import App from './App.svelte';

const cible = document.getElementById('app');
if (!cible) throw new Error("L'élément #app est introuvable.");

export default mount(App, { target: cible });
