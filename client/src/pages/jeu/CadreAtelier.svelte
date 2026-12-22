<script lang="ts">
  // D1632 : le cadre des planches de l'atelier (Façonneuse, programme des bras de l'Assembleuse) : la page de la maquette,
  // servie par `client/public/faconneuse/`, lit `window.__faconneuse` à son ouverture. En plein écran, sans radio ni
  // visiophone (D1432, B-FAC2) : la planche de 1920 × 1080 y est la plus grande possible.
  import { onDestroy } from 'svelte';
  import textes from '../../textes/fr.json';

  let { lien, titre, tactile, fermer }: { lien: object; titre: string; tactile: boolean; fermer: () => void } = $props();

  const t = textes.jeu.faconneuse;
  const page = window as unknown as { __faconneuse?: object };
  // Le cadre lit ces données une fois, à son ouverture.
  // svelte-ignore state_referenced_locally
  page.__faconneuse = lien;
  onDestroy(() => {
    delete page.__faconneuse;
    // Le clavier était au cadre : il revient au jeu.
    window.focus();
  });

  /** Posé sous <body>, hors des cadres flous de la page (qui retiennent un élément « fixed »). */
  function portail(n: HTMLElement) {
    document.body.appendChild(n);
    return { destroy: () => n.remove() };
  }

  function touche(e: KeyboardEvent) {
    if (e.key === 'Escape' && e.target === document.body) fermer();
  }
</script>

<svelte:window onkeydown={touche} />

<div class="montage" class:tactile use:portail role="dialog" aria-modal="true" aria-label={titre}>
  {#if tactile}
    <header>
      <b>{titre}</b>
      <button onclick={fermer}>{t.fermer}</button>
    </header>
  {/if}
  <iframe src="/faconneuse/index.html" title={titre} onload={(e) => (e.currentTarget as HTMLIFrameElement).contentWindow?.focus()}></iframe>
</div>

<style>
  .montage {
    position: fixed;
    inset: 0;
    z-index: 900;
    display: flex;
    flex-direction: column;
    background: #02060d;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: calc(8px + env(safe-area-inset-top, 0px)) 14px 8px;
    border-bottom: 1px solid rgba(120, 190, 255, 0.25);
    color: #e8f3ff;
    font: 700 16px var(--titre, sans-serif);
    letter-spacing: 1px;
  }
  header button {
    min-width: 96px;
    min-height: 44px;
    border: 1px solid #43d1ff;
    background: rgba(67, 209, 255, 0.12);
    color: #e8f3ff;
    font: 700 15px var(--titre, sans-serif);
    cursor: pointer;
  }
  iframe {
    flex: 1;
    min-height: 0;
    width: 100%;
    border: 0;
    display: block;
  }
</style>
