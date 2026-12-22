<script lang="ts">
  // D1124 : le montage d'une ligne de la Façonneuse ; D1147 (Preda, 17/12 : « quand je configure la ligne, je dois voir ça
  // dans l'interface du jeu, pas une nouvelle page qui n'a rien à voir avec le jeu ») : dans la zone de contenu du jeu,
  // sous la barre des bâtiments et au-dessus de l'inventaire ; D1432 (B-FAC2) : elle passe en plein écran, les textes y
  // étaient illisibles en 1366. C'est la page de la maquette de l'atelier (v27, la
  // maquette fait foi), servie par `client/public/faconneuse/` et ouverte dans un cadre ; elle lit ici la ligne, le niveau,
  // les machines libres et les moules, et « Sauvegarder » repasse par le serveur, qui rejoue les 12 coulées.
  import { onDestroy } from 'svelte';
  import { agirPour, jeu } from '../../lib/base.svelte';
  import { ligneSauvee, machinesARanger, machinesDuColon, machinesLibres, moulesDuColon } from '../../lib/faconneuse';
  import { remplir } from '../../lib/format';
  import { ui } from '../../lib/interface.svelte';
  import textes from '../../textes/fr.json';
  import type { Action } from '../../types/Action';
  import type { MontageLigne } from '../../types/MontageLigne';
  import type { VueBase } from '../../types/VueBase';

  // D1610 : `piece` : le montage s'ouvre depuis le carnet de plans, sur cette pièce ; sauvegarder garde son plan au carnet.
  type Piece = { id: string; metal: string; moule: string };
  let { vue, ligne = 0, piece, fermer }: { vue: VueBase; ligne?: number; piece?: Piece; fermer: () => void } = $props();

  const catalogue = jeu.catalogue!;
  type Lien = {
    ligne: number;
    niveau: number;
    stock: Record<string, number>;
    moules: string[];
    sauve: MontageLigne | null;
    piece?: Piece;
    sauvegarder: (m: MontageLigne) => Promise<{ ok: boolean; texte: string }>;
    fermer: () => void;
    /** D1432 (Q-MOB1) : au toucher, la page montre ses montages d'exemple et non la planche. */
    tactile: boolean;
  };
  const t = textes.jeu.faconneuse;
  const tactile = ui.etroit || matchMedia('(hover: none) and (pointer: coarse)').matches;
  // Le cadre lit ces données une fois, à son ouverture.
  // svelte-ignore state_referenced_locally
  const lien: Lien = {
    ligne,
    niveau: Math.max(1, vue.etat.batiments.faconneuse?.niveau ?? 1),
    piece,
    stock: piece ? machinesDuColon(catalogue, vue) : machinesLibres(catalogue, vue, ligne),
    moules: moulesDuColon(catalogue, vue),
    sauve: (piece ? vue.etat.plans_faconneuse?.[piece.id]?.montage : ligneSauvee(vue, ligne)?.montage) ?? null,
    sauvegarder: (montage) => {
      const sauver: Action = piece ? { type: 'sauvegarder_plan', montage } : { type: 'sauvegarder_ligne', ligne, montage };
      // Une machine tout juste fabriquée attend peut-être à la Sortie de son atelier : on la range d'abord.
      const ranger = jeu.vue ? machinesARanger(catalogue, jeu.vue).map((batiment): Action => ({ type: 'vider', batiment, partie: 'sortie' })) : [];
      return agirPour(ranger.length ? { type: 'lot', actions: [...ranger, sauver] } : sauver);
    },
    fermer: () => fermer(),
    tactile,
  };
  (window as unknown as { __faconneuse?: Lien }).__faconneuse = lien;
  onDestroy(() => {
    delete (window as unknown as { __faconneuse?: Lien }).__faconneuse;
  });

  /** Posé sous <body>, hors des cadres flous de la page (qui retiennent un élément « fixed »). D1432 (B-FAC2, M3) : en plein
   *  écran, sans radio ni visiophone : la planche de 1920 × 1080 y est la plus grande possible. */
  function portail(n: HTMLElement) {
    document.body.appendChild(n);
    return { destroy: () => n.remove() };
  }

  function touche(e: KeyboardEvent) {
    if (e.key === 'Escape' && e.target === document.body) fermer();
  }
</script>

<svelte:window onkeydown={touche} />

<div class="montage" class:tactile use:portail role="dialog" aria-modal="true" aria-label={t.montage}>
  {#if tactile}
    <header>
      <b>{piece ? textes.jeu.atelier.carnet : remplir(t.titre_ligne, { n: ligne + 1 })}</b>
      <button onclick={fermer}>{t.fermer}</button>
    </header>
  {/if}
  <iframe src="/faconneuse/index.html" title={t.montage}></iframe>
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
