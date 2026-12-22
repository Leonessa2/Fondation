import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vite';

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

// D1518 : la typographie française des textes du jeu. Un « : », un « ? », un guillemet fermant ou une unité (« 60 TX »)
// ne passe jamais seul à la ligne : son espace devient insécable. Fait ici, une fois, pour écrire fr.json au naturel.
const typographie = {
  name: 'typographie',
  enforce: 'pre' as const,
  transform(source: string, id: string) {
    if (!id.endsWith('/textes/fr.json')) return null;
    return source
      .replace(/(?<=\S) (?=[:;!?»])/g, '\u00a0')
      .replace(/« /g, '«\u00a0')
      .replace(/(?<=[\d}]) (?=(?:TX|Ax|kg|MW|km|CPU|%)(?![\wÀ-ÿ]))/g, '\u00a0');
  },
};

export default defineConfig({
  plugins: [typographie, svelte()],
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
