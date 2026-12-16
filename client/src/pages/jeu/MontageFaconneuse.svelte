<script lang="ts">
  // D1124 : le montage d'une ligne de la Façonneuse, en plein écran. C'est la page de la maquette de l'atelier (v27, la
  // maquette fait foi), servie par `client/public/faconneuse/` et ouverte dans un cadre ; elle lit ici la ligne, le niveau,
  // les machines libres et les moules, et « Sauvegarder » repasse par le serveur, qui rejoue les 12 coulées.
  import { onDestroy } from 'svelte';
  import { agirPour, jeu } from '../../lib/base.svelte';
  import { ligneSauvee, machinesLibres, moulesDuColon } from '../../lib/faconneuse';
  import textes from '../../textes/fr.json';
  import type { MontageLigne } from '../../types/MontageLigne';
  import type { VueBase } from '../../types/VueBase';

  let { vue, ligne, fermer }: { vue: VueBase; ligne: number; fermer: () => void } = $props();

  const catalogue = jeu.catalogue!;
  type Lien = {
    ligne: number;
    niveau: number;
    stock: Record<string, number>;
    moules: string[];
    sauve: MontageLigne | null;
    sauvegarder: (m: MontageLigne) => Promise<{ ok: boolean; texte: string }>;
    fermer: () => void;
  };
  // Le cadre lit ces données une fois, à son ouverture.
  // svelte-ignore state_referenced_locally
  const lien: Lien = {
    ligne,
    niveau: Math.max(1, vue.etat.batiments.faconneuse?.niveau ?? 1),
    stock: machinesLibres(catalogue, vue, ligne),
    moules: moulesDuColon(catalogue, vue),
    sauve: ligneSauvee(vue, ligne)?.montage ?? null,
    sauvegarder: (montage) => agirPour({ type: 'sauvegarder_ligne', ligne, montage }),
    fermer: () => fermer(),
  };
  (window as unknown as { __faconneuse?: Lien }).__faconneuse = lien;
  onDestroy(() => {
    delete (window as unknown as { __faconneuse?: Lien }).__faconneuse;
  });

  /** Le montage passe par-dessus tout le jeu : posé sous <body>, hors des cadres flous de la page (qui retiennent un
   *  élément « fixed »). */
  function portail(n: HTMLElement) {
    document.body.appendChild(n);
    return { destroy: () => n.remove() };
  }

  function touche(e: KeyboardEvent) {
    if (e.key === 'Escape' && e.target === document.body) fermer();
  }
</script>

<svelte:window onkeydown={touche} />

<div class="montage" use:portail role="dialog" aria-modal="true" aria-label={textes.jeu.faconneuse.montage}>
  <iframe src="/faconneuse/index.html" title={textes.jeu.faconneuse.montage}></iframe>
</div>

<style>
  .montage {
    position: fixed;
    inset: 0;
    z-index: 1000;
    background: #02060d;
  }
  iframe {
    width: 100%;
    height: 100%;
    border: 0;
    display: block;
  }
</style>
