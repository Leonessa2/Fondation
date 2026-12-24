import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vite';
// @ts-expect-error — des outils en JavaScript, sans types.
import { policesDevant } from './outils/polices-devant.mjs';
// @ts-expect-error — des outils en JavaScript, sans types.
import { textesSepares } from './outils/textes-separes.mjs';

// Construction de l'interface. Le résultat (dist/) est servi par le serveur Rust.
// `FONDATION_API` : un autre serveur Rust que celui du port 8080 (une copie de travail à part).
declare const process: { env: Record<string, string | undefined> };
const api = process.env.FONDATION_API ?? 'http://localhost:8080';

// D1432 (M13) : au téléphone, aucun texte sous 12 px. Chaque petite taille écrite dans les pages devient
// « au moins --texte-min », que styles posent à 12 px sur petit écran ; sur PC, rien ne change.
const petite = /(^|\s)((?:[1-9]|1[01])(?:\.\d+)?px)(?=$|[\s/])/;
const texteMinimal = {
  postcssPlugin: 'texte-minimal',
  Declaration(regle: { prop: string; value: string }) {
    if ((regle.prop === 'font-size' || regle.prop === 'font') && petite.test(regle.value)) {
      regle.value = regle.value.replace(petite, '$1max($2, var(--texte-min, 0px))');
    }
  },
};

export default defineConfig({
  plugins: [textesSepares, svelte(), policesDevant],
  css: { postcss: { plugins: [texteMinimal] } },
  build: {
    target: 'es2022',
    sourcemap: false,
  },
  server: {
    // En développement, l'API est le serveur Rust lancé à côté.
    proxy: { '/api': { target: api, ws: true }, '/cartes': api },
  },
});
