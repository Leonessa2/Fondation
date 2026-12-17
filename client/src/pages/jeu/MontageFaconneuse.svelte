<script lang="ts">
  // D1124 : le montage d'une ligne de la Façonneuse ; D1147 (Jonathan, 17/12 : « quand je configure la ligne, je dois voir ça
  // dans l'interface du jeu, pas une nouvelle page qui n'a rien à voir avec le jeu ») : dans la zone de contenu du jeu,
  // sous la barre des bâtiments et au-dessus de l'inventaire ; la barre du haut et les colonnes restent. C'est la page de la maquette de l'atelier (v27, la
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

  /** Posé sous <body>, hors des cadres flous de la page (qui retiennent un élément « fixed »), mais à la place exacte du
   *  contenu de la page : sous la barre des bâtiments, au-dessus de l'inventaire, à gauche du visiophone. */
  let zone = $state({ left: 0, top: 0, width: 0, height: 0 });
  function placer() {
    const main = document.querySelector('main');
    if (!main) return;
    const m = main.getBoundingClientRect();
    const barre = main.querySelector('.barre-cadre')?.getBoundingClientRect();
    const inventaire = main.querySelector('.inventaire')?.getBoundingClientRect();
    const top = barre ? barre.bottom : m.top;
    const bas = inventaire && inventaire.height > 0 ? inventaire.top : m.bottom;
    zone = { left: m.left, top, width: m.width, height: Math.max(0, bas - top) };
  }
  function portail(n: HTMLElement) {
    document.body.appendChild(n);
    placer();
    const main = document.querySelector('main');
    const suivre = new ResizeObserver(placer);
    if (main) suivre.observe(main);
    addEventListener('resize', placer);
    return {
      destroy: () => {
        suivre.disconnect();
        removeEventListener('resize', placer);
        n.remove();
      },
    };
  }

  function touche(e: KeyboardEvent) {
    if (e.key === 'Escape' && e.target === document.body) fermer();
  }
</script>

<svelte:window onkeydown={touche} />

<div
  class="montage"
  use:portail
  style:left="{zone.left}px"
  style:top="{zone.top}px"
  style:width="{zone.width}px"
  style:height="{zone.height}px"
  role="dialog" aria-modal="true" aria-label={textes.jeu.faconneuse.montage}>
  <iframe src="/faconneuse/index.html" title={textes.jeu.faconneuse.montage}></iframe>
</div>

<style>
  .montage {
    position: fixed;
    z-index: 900;
    background: #02060d;
  }
  iframe {
    width: 100%;
    height: 100%;
    border: 0;
    display: block;
  }
</style>
