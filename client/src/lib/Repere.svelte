<script lang="ts">
  // Le signe d'un lieu sur la carte, le même dans la légende (planche de la carte de Teide v3).
  import type { Couche } from './carte';

  let { couche, petit = false }: { couche: Couche; petit?: boolean } = $props();

  const TAILLES: Record<Couche, number> = {
    base: 26,
    metropole: 26,
    capitale: 34,
    superviseur: 19,
    essaim: 19,
    mission: 28,
  };
  const taille = $derived(petit ? 18 : TAILLES[couche]);
</script>

<svg width={taille} height={taille} viewBox="0 0 24 24" stroke-linejoin="round" aria-hidden="true">
  {#if couche === 'base'}
    <circle cx="12" cy="12" r="10.5" fill="#1677d2" stroke="#fff" stroke-width="2" />
    <path d="M12 5l2 4.6 5 .4-3.8 3.3 1.2 4.9L12 15.6l-4.4 2.6 1.2-4.9L5 10l5-.4z" fill="#fff" />
  {:else if couche === 'metropole'}
    <rect x="2" y="2" width="20" height="20" fill="#f4f8fc" stroke="#0a1428" stroke-width="2" />
    <path d="M6.5 17.5V6.5l5.5 6 5.5-6v11" fill="none" stroke="#0c162c" stroke-width="2.6" />
  {:else if couche === 'capitale'}
    <path d="M12 1l11 11-11 11L1 12z" fill="#f0b429" stroke="#fff" stroke-width="1.6" />
    <path d="M12 6l1.7 4.3L18 12l-4.3 1.7L12 18l-1.7-4.3L6 12l4.3-1.7z" fill="#221a08" />
  {:else if couche === 'superviseur'}
    <path d="M12 1.5l9 5.2v10.6l-9 5.2-9-5.2V6.7z" fill="#0e1016" stroke="#fafafc" stroke-width="2" />
    <path d="M9 18l1.4-8h3.2L15 18z" fill="#fff" />
    <circle cx="12" cy="7.5" r="2.2" fill="#fff" />
  {:else if couche === 'essaim'}
    <path d="M12 1l9 11-9 11L3 12z" fill="#2c0a34" stroke="#ec6edc" stroke-width="2.2" />
    <circle cx="12" cy="12" r="3.2" fill="#ff78e6" />
  {:else}
    <path d="M12 2l11 19H1z" fill="#ffb547" stroke="#201402" stroke-width="1.8" />
    <path d="M12 9v5.5 M12 17.6v.2" stroke="#201402" stroke-width="2.6" stroke-linecap="round" />
  {/if}
</svg>

<style>
  svg {
    display: block;
    overflow: visible;
  }
</style>
