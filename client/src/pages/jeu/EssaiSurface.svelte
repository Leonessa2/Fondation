<script module lang="ts">
  type Onglet = 'effets' | 'hordes' | 'marais' | 'eclipse';
  /** D'une planète à l'autre, la page est refaite : l'onglet ouvert et l'endroit à montrer passent par ici. */
  let dernier: Onglet = 'effets';
  let aVoir: { p: [number, number]; z: number } | null = null;
</script>

<script lang="ts">
  // Panneau d'essai de la carte Surface, pour que Preda juge les effets, les marais et l'éclipse sur la vraie carte.
  // Développement seulement (`/planete?essai`) : absent du jeu construit. À retirer quand l'aspect est tranché.
  import { onMount } from 'svelte';
  import { aller } from '../../lib/etat.svelte';
  import textes from '../../textes/fr.json';
  import type { Danger } from '../../types/Danger';
  import type { TerrainGL } from '../../lib/terrain-gl';

  type Point = [number, number];
  let {
    planete,
    hordes,
    etat,
    moteur,
    viser,
    poser,
    vers,
    eclipse,
    halo,
  }: {
    planete: string;
    hordes: Point[];
    etat: string;
    moteur: () => TerrainGL | null;
    viser: (p: Point, zoom: number) => void;
    poser: (l: Danger[] | null) => void;
    vers: (p: Point | null) => void;
    eclipse: (a: number | null) => void;
    halo: (oui: boolean) => void;
  } = $props();

  /** Des places tirées par le jeu lui-même sur Teide (sauf neige, impact, vers : choisies sur un terrain qui leur va). */
  const EFFETS: [string, Point][] = [
    ['tempete', [3006, 1289]],
    ['cyclone', [1080, 356]],
    ['nuage_magnetique', [1150, 1211]],
    ['brouillard', [692, 1607]],
    ['fumees', [505, 1326]],
    ['pluie', [1633, 1800]],
    ['neige', [2330, 1600]],
    ['vent', [956, 182]],
    ['aurore', [162, 423]],
    ['incendie', [1263, 1036]],
    ['explosion', [2530, 1691]],
    ['impact', [2150, 1150]],
    ['coulee', [2944, 999]],
    ['eboulement', [2550, 1750]],
    ['seisme', [1330, 1130]],
    ['radiation', [2326, 1957]],
    ['inondation', [2413, 2351]],
    ['vers', [1700, 1730]],
    ['ver_surgi', [1700, 1730]],
  ];
  const MARAIS: [string, Point, number][] = [
    ['teide', [1060, 1980], 10],
    ['jademe', [2400, 2640], 9],
    ['celean', [600, 1100], 6],
    ['veyra', [440, 1540], 6],
    ['thalys', [1520, 920], 7],
    ['ossane', [4020, 960], 7],
    ['naesepe', [600, 480], 7],
    ['aliare', [160, 560], 7],
  ];
  const noms = textes.jeu.planete.dangers as Record<string, { nom: string }>;
  const planetes = textes.jeu.planetes as Record<string, string>;
  const nomEffet = (s: string) => (s === 'ver_surgi' ? 'Ver sorti' : (noms[s]?.nom ?? s));

  let ouvert = $state(true);
  let onglet = $state<Onglet>(dernier);
  $effect(() => {
    dernier = onglet;
  });
  let choisi = $state<number | null>(null);
  let montre = $state(true);
  let zoom = $state(6.5);
  let ici = $state<Point | null>(null);
  let marais = $state(true);
  let avecHalo = $state(true);
  let ombre = $state<number | null>(null);
  let joue = $state(false);

  /** La visite : un effet après l'autre, six secondes chacun ; ouverte d'elle-même avec `?essai=visite`. */
  let visite = $state(new URLSearchParams(location.search).get('essai') === 'visite');
  $effect(() => {
    if (!visite) return;
    let i = 0;
    const suivant = () => effet(i++ % EFFETS.length);
    const debut = setTimeout(suivant, 1500);
    const minuteur = setInterval(suivant, 6000);
    return () => {
      clearTimeout(debut);
      clearInterval(minuteur);
    };
  });

  function effet(i: number): void {
    choisi = i;
    montre = true;
    const [sorte, p] = EFFETS[i];
    // Les effets se jugent de jour, même si une éclipse est en cours dans le jeu.
    if (ombre === null) regler(-1);
    ici = p;
    afficher(sorte, p);
    viser(p, zoom);
  }
  function afficher(sorte: string, p: Point): void {
    const t = Date.now() / 1000;
    vers(sorte === 'ver_surgi' ? p : null);
    poser(sorte === 'ver_surgi' ? [] : [{ id: `essai-${sorte}`, sorte, point: p, debut: t - 4000, fin: t + 80000 }]);
  }
  function basculer(): void {
    montre = !montre;
    if (choisi === null) return;
    if (montre) afficher(...EFFETS[choisi]);
    else {
      vers(null);
      poser([]);
    }
  }
  function tous(): void {
    choisi = null;
    vers(null);
    const t = Date.now() / 1000;
    poser(EFFETS.filter(([s]) => s !== 'ver_surgi' && s !== 'vers').map(([sorte, point]) => ({ id: `essai-${sorte}`, sorte, point, debut: t - 4000, fin: t + 80000 })));
    ici = [2000, 1300];
    zoom = 1;
    viser(ici, 1);
  }
  function changerZoom(z: number): void {
    zoom = z;
    if (ici) viser(ici, z);
  }

  /** Plusieurs hordes partent souvent du même nid : une seule entrée par place. */
  const places = $derived(hordes.filter((p, i) => hordes.findIndex((q) => Math.hypot(q[0] - p[0], q[1] - p[1]) < 30) === i).slice(0, 8));

  let cases: Record<string, Record<string, string>> | null = null;
  /** Les marais de la planète montrée, dans l'état de la saison et de la marée en cours. */
  async function poserMarais(p: string, e: string, oui: boolean): Promise<void> {
    cases ??= ((await import('../../lib/essai-marais.local.json')) as unknown as { default: Record<string, Record<string, string>> }).default;
    const b = cases[p]?.[e];
    const m = moteur();
    if (m === null) return;
    if (!oui || b === undefined) return m.poserMarais(null);
    const octets = atob(b);
    const c = new Uint8Array(480 * 300);
    for (let i = 0; i < c.length; i++) if ((octets.charCodeAt(i >> 3) >> (i & 7)) & 1) c[i] = 255;
    m.poserMarais(c, p);
  }
  $effect(() => {
    const [p, e, oui] = [planete, etat, marais];
    const minuteur = setTimeout(() => void poserMarais(p, e, oui), 400);
    return () => clearTimeout(minuteur);
  });
  const lieuMarais = $derived(MARAIS.find(([p]) => p === planete));
  function voirMarais(p: string): void {
    marais = true;
    const m = MARAIS.find(([q]) => q === p)!;
    if (p !== planete) {
      aVoir = { p: m[1], z: m[2] };
      return aller(p === 'teide' ? '/planete' : `/surface/${p}`);
    }
    ici = m[1];
    zoom = m[2];
    viser(m[1], m[2]);
  }
  onMount(() => {
    const v = aVoir;
    aVoir = null;
    if (v === null) return;
    const minuteur = setTimeout(() => {
      ici = v.p;
      zoom = v.z;
      viser(v.p, v.z);
    }, 700);
    return () => clearTimeout(minuteur);
  });

  function regler(a: number | null): void {
    ombre = a;
    eclipse(a);
  }
  $effect(() => {
    if (!joue) return;
    const depart = performance.now() - ((ombre ?? -1) + 1) * 12_000;
    const minuteur = setInterval(() => {
      const a = (performance.now() - depart) / 12_000 - 1;
      if (a >= 1) joue = false;
      regler(a >= 1 ? 1 : a);
    }, 60);
    return () => clearInterval(minuteur);
  });
</script>

<aside class="essai" class:plie={!ouvert}>
  <header>
    <b>Essai de la carte</b>
    <button onclick={() => (ouvert = !ouvert)}>{ouvert ? 'Replier' : 'Ouvrir'}</button>
  </header>
  {#if ouvert}
    <nav>
      {#each [['effets', 'Effets'], ['hordes', 'Hordes'], ['marais', 'Marais'], ['eclipse', 'Éclipse']] as const as [id, nom] (id)}
        <button class:actif={onglet === id} onclick={() => (onglet = id)}>{nom}</button>
      {/each}
    </nav>
    {#if onglet === 'effets'}
      <div class="grille">
        {#each EFFETS as [sorte], i (sorte)}<button class:actif={choisi === i} onclick={() => { visite = false; effet(i); }}>{nomEffet(sorte)}</button>{/each}
      </div>
      <div class="ligne">
        <button class:actif={visite} onclick={() => (visite = !visite)}>{visite ? 'Arrêter la visite' : 'Tout voir, un par un'}</button>
        <button disabled={choisi === null} onclick={basculer}>{montre ? 'Sans l’effet' : 'Avec l’effet'}</button>
        <button onclick={() => { visite = false; tous(); }}>Tous à la fois</button>
      </div>
    {:else if onglet === 'hordes'}
      <div class="ligne">
        {#each places as p, i (i)}<button onclick={() => { ici = p; viser(p, zoom); }}>Horde {i + 1}</button>{:else}<span>Aucune horde sur cette planète.</span>{/each}
      </div>
      <div class="ligne"><button class:actif={avecHalo} onclick={() => halo((avecHalo = true))}>Avec le halo rouge</button><button class:actif={!avecHalo} onclick={() => halo((avecHalo = false))}>Sans</button></div>
    {:else if onglet === 'marais'}
      <div class="grille">
        {#each MARAIS as [p] (p)}<button class:actif={planete === p} onclick={() => voirMarais(p)}>{planetes[p] ?? p}</button>{/each}
      </div>
      {#if lieuMarais}<div class="ligne"><button class:actif={marais} onclick={() => (marais = true)}>Avec les marais</button><button class:actif={!marais} onclick={() => (marais = false)}>Aujourd’hui</button></div>{/if}
    {:else}
      <div class="ligne">
        <button class:actif={joue} onclick={() => { if (!joue && ombre !== null && ombre > 0.98) regler(-1); joue = !joue; }}>{joue ? 'Pause' : 'Jouer l’éclipse'}</button>
        <button class:actif={ombre === 0} onclick={() => { joue = false; regler(0); }}>Totale</button>
        <button class:actif={ombre === -1} onclick={() => { joue = false; regler(-1); }}>Plein jour</button>
        <button class:actif={ombre === null} onclick={() => { joue = false; regler(null); }}>En ce moment</button>
      </div>
      <input type="range" min="-1" max="1" step="0.01" value={ombre ?? -1} oninput={(e) => { joue = false; regler(Number(e.currentTarget.value)); }} aria-label="Avancement de l’éclipse" />
    {/if}
    <div class="ligne zoom">
      <span>Zoom</span>
      {#each [[1, 'K'], [2.6, 'K4'], [6.5, 'K42'], [18, 'Au plus près']] as const as [z, nom] (nom)}<button class:actif={zoom === z} onclick={() => changerZoom(z)}>{nom}</button>{/each}
    </div>
  {/if}
</aside>

<style>
  .essai {
    position: fixed;
    right: 12px;
    bottom: 12px;
    z-index: 900;
    display: grid;
    gap: 10px;
    width: 348px;
    max-height: calc(100vh - 226px);
    padding: 12px;
    overflow: auto;
    background: rgba(5, 10, 20, 0.95);
    border: 1px solid rgba(120, 190, 255, 0.35);
    color: #d9e6f2;
    font-size: 13px;
  }
  .plie {
    width: auto;
  }
  header,
  .ligne,
  nav {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }
  header {
    justify-content: space-between;
  }
  .grille {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 6px;
  }
  button {
    min-height: 28px;
    padding: 3px 9px;
    background: rgba(120, 190, 255, 0.08);
    border: 1px solid rgba(120, 190, 255, 0.22);
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  button:hover {
    border-color: #43d1ff;
  }
  button:disabled {
    opacity: 0.4;
    cursor: default;
  }
  button.actif {
    background: rgba(67, 209, 255, 0.22);
    border-color: #43d1ff;
    color: #fff;
  }
  input {
    width: 100%;
  }
</style>
