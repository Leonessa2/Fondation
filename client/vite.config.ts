import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vite';

// Construction de l'interface. Le résultat (dist/) est servi par le serveur Rust.
export default defineConfig({
  plugins: [svelte()],
  build: {
    target: 'es2022',
    sourcemap: false,
  },
  server: {
    // En développement, l'API est le serveur Rust lancé à côté.
    proxy: { '/api': 'http://localhost:8080' },
  },
});
