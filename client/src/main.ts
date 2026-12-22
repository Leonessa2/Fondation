import '@fontsource/rajdhani/latin-600.css';
import '@fontsource/rajdhani/latin-700.css';
import '@fontsource/exo-2/latin-400.css';
import '@fontsource/exo-2/latin-500.css';
import '@fontsource/exo-2/latin-600.css';
import '@fontsource/exo-2/latin-700.css';
import '@fontsource/share-tech-mono/latin-400.css';
// Les polices des enseignes (maquette V5, D738), hébergées dans le jeu : aucun appel à Google.
// Ce paquet n'exporte ses feuilles que sans l'extension .css, que TypeScript ne sait pas typer : chemin direct.
import '../node_modules/@fontsource/big-shoulders-display/latin-900.css';
import '@fontsource/saira-stencil-one/latin-400.css';
import '@fontsource/fraunces/latin-700-italic.css';
import '@fontsource/rubik-mono-one/latin-400.css';
import '@fontsource/syne/latin-800.css';
import '@fontsource/space-grotesk/latin-700.css';
import '@fontsource/bricolage-grotesque/latin-800.css';
import '@fontsource/special-elite/latin-400.css';
import '@fontsource/oxanium/latin-700.css';
import '@fontsource/black-ops-one/latin-400.css';
import '@fontsource/bungee/latin-400.css';
import '@fontsource/anton/latin-400.css';
import '@fontsource/barlow-condensed/latin-800-italic.css';
import '@fontsource/pacifico/latin-400.css';
import '@fontsource/rye/latin-400.css';
import './styles.css';
import './lib/doigt';

import { mount } from 'svelte';
import App from './App.svelte';

const cible = document.getElementById('app');
if (!cible) throw new Error("L'élément #app est introuvable.");

export default mount(App, { target: cible });
