<script lang="ts">
  // Le signe d'un lieu sur la carte, le même dans la légende (planche de la carte de Teide v3).
  import type { Couche } from './carte';

  // `horde` : une horde sauvage de l'Essaim en marche (D548), une bête et non un lieu.
  // `acquis` : un gisement déjà prospecté (D555), la pierre pleine.
  let {
    couche,
    petit = false,
    horde = false,
    acquis = false,
  }: { couche: Couche; petit?: boolean; horde?: boolean; acquis?: boolean } = $props();

  const TAILLES: Record<Couche, number> = {
    base: 26,
    colon: 20,
    metropole: 26,
    capitale: 34,
    gisement: 24,
    superviseur: 19,
    essaim: 19,
    mission: 28,
  };
  const taille = $derived(petit ? 18 : horde ? 32 : TAILLES[couche]);
</script>

<svg width={taille} height={taille} viewBox="0 0 24 24" stroke-linejoin="round" aria-hidden="true">
  {#if horde}
    <g fill="none" stroke="#ff4d5e" stroke-width="1.6" stroke-linecap="round">
      <path d="M7.6 10.5L3 8 M7.2 13.5H2.4 M7.8 16.5l-4 3 M16.4 10.5L21 8 M16.8 13.5h4.8 M16.2 16.5l4 3" />
      <path d="M10 6.6L7.4 2.4 M14 6.6l2.6-4.2" stroke-width="1.9" />
    </g>
    <ellipse cx="12" cy="14" rx="5.2" ry="7" fill="#3a0b26" stroke="#ff4d5e" stroke-width="1.8" />
    <path d="M8 10.2Q12 5.4 16 10.2" fill="#5c1238" stroke="#ff4d5e" stroke-width="1.4" />
    <path d="M12 11.5v8 M9 15h6" stroke="#ff8a94" stroke-width="1" opacity="0.7" />
    <circle cx="10.4" cy="9.4" r="0.9" fill="#ffd166" />
    <circle cx="13.6" cy="9.4" r="0.9" fill="#ffd166" />
  {:else if couche === 'base'}
    <circle cx="12" cy="12" r="10.5" fill="#1677d2" stroke="#fff" stroke-width="2" />
    <path d="M12 5l2 4.6 5 .4-3.8 3.3 1.2 4.9L12 15.6l-4.4 2.6 1.2-4.9L5 10l5-.4z" fill="#fff" />
  {:else if couche === 'colon'}
    <circle cx="12" cy="12" r="10" fill="#1b2a40" stroke="#c9dbef" stroke-width="2" />
    <path d="M7 16.5v-5l5-3.5 5 3.5v5z" fill="#c9dbef" />
  {:else if couche === 'metropole'}
    <rect x="2" y="2" width="20" height="20" fill="#f4f8fc" stroke="#0a1428" stroke-width="2" />
    <path d="M6.5 17.5V6.5l5.5 6 5.5-6v11" fill="none" stroke="#0c162c" stroke-width="2.6" />
  {:else if couche === 'capitale'}
    <path d="M12 1l11 11-11 11L1 12z" fill="#f0b429" stroke="#fff" stroke-width="1.6" />
    <path d="M12 6l1.7 4.3L18 12l-4.3 1.7L12 18l-1.7-4.3L6 12l4.3-1.7z" fill="#221a08" />
  {:else if couche === 'gisement'}
    <path d="M12 2l9.5 6.6L18 21.5H6L2.5 8.6z" fill="none" stroke="#0b0603" stroke-width="4.2" />
    <path d="M12 2l9.5 6.6L18 21.5H6L2.5 8.6z" fill={acquis ? '#ff9f5a' : '#2a1606'} stroke={acquis ? '#fff' : '#ffb36b'} stroke-width="1.8" />
    <path d="M2.5 8.6h19 M8 8.6L12 21.5 16 8.6 M8 8.6L12 2l4 6.6" fill="none" stroke={acquis ? '#3a1c06' : '#ffc48a'} stroke-width="1.1" />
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
