<script lang="ts">
  // D1549 : l'épreuve des Supports. Un front en cases : chaque poste attend un ou deux appuis ; on choisit un appui, on touche une
  // case. La portée de l'appui en main se voit sous le curseur ; un poste servi s'allume.
  import type { Juger } from '../../lib/epreuves-ligue';
  import { remplir } from '../../lib/format';
  import { photoObjet } from '../../lib/images';
  import textes from '../../textes/fr.json';
  import type { Appui } from '../../types/Appui';
  import type { Enonce } from '../../types/Enonce';
  import type { Jugement } from '../../types/Jugement';
  import type { Pose } from '../../types/Pose';
  import type { Reponse } from '../../types/Reponse';

  let { enonce, depart, juger, rendre }: { enonce: Extract<Enonce, { genre: 'couverture' }>; depart: Reponse | null; juger: Juger; rendre: (r: Reponse | null, j: Jugement | null) => void } = $props();

  const t = textes.jeu.epreuves_ligue.couverture;
  const noms: Record<Appui, string> = t.appuis;
  const PHOTOS: Record<Appui, string | undefined> = { radar: photoObjet('radar_perimetre_1'), atelier: photoObjet('veh_atelier'), ravitailleur: photoObjet('ravitailleur') };
  // Le signe de chaque appui, dans sa couleur : rond, un poste l'attend ; carré, il est posé.
  const SIGNE: Record<Appui, string> = {
    radar: 'M5 19l4-4 M4 12a8 8 0 0 0 8 8z M12 4a8 8 0 0 1 8 8 M12 8a4 4 0 0 1 4 4',
    atelier: 'M14 4a4 4 0 0 0-3.8 5.2L4 15.4V20h4.6l6.2-6.2A4 4 0 0 0 20 10l-2.5 2.5-3-3L17 7a4 4 0 0 0-3-3z',
    ravitailleur: 'M2.5 6.5h11v9h-11z M13.5 9.5h4l4 3.5v2.5h-8z M7 18.2a1.8 1.8 0 1 0 0-3.6 1.8 1.8 0 0 0 0 3.6 M17.5 18.2a1.8 1.8 0 1 0 0-3.6 1.8 1.8 0 0 0 0 3.6',
  };
  const TEINTES: Record<Appui, string> = { radar: '#43d1ff', atelier: '#ffb547', ravitailleur: '#5fe0a0' };

  // svelte-ignore state_referenced_locally
  let poses = $state<Pose[]>(depart?.genre === 'couverture' ? [...depart.poses] : []);
  // svelte-ignore state_referenced_locally
  let outil = $state<Appui>(enonce.appuis[0].sorte);
  let survol = $state<[number, number] | null>(null);
  const portee = (s: Appui) => enonce.appuis.find((a) => a.sorte === s)?.portee ?? 0;
  const jugement = $derived(juger({ genre: 'couverture', poses }));
  $effect(() => rendre({ genre: 'couverture', poses }, jugement));

  export function effacer(): void {
    poses = [];
  }
  const meme = (c: [number, number], x: number, y: number) => c[0] === x && c[1] === y;
  const cases = $derived(
    Array.from({ length: enonce.rangees * enonce.colonnes }, (_, i) => {
      const [x, y] = [i % enonce.colonnes, Math.floor(i / enonce.colonnes)];
      const p = enonce.postes.findIndex((q) => q.x === x && q.y === y);
      return { x, y, poste: p < 0 ? null : p, base: meme(enonce.base, x, y), rocher: enonce.rochers.some((c) => meme(c, x, y)), feu: enonce.feu.some((c) => meme(c, x, y)) };
    }),
  );
  function toucher(x: number, y: number): void {
    const i = poses.findIndex((p) => p.sorte === outil && p.x === x && p.y === y);
    poses = i >= 0 ? poses.filter((_, k) => k !== i) : [...poses, { sorte: outil, x, y }];
  }
  /** Les cases que couvrirait l'appui en main sous le curseur, et celles que couvrent les siens déjà posés. */
  const loin = (ax: number, ay: number, x: number, y: number) => Math.abs(ax - x) + Math.abs(ay - y);
  const vise = (x: number, y: number) => survol !== null && loin(survol[0], survol[1], x, y) <= portee(outil);
  const couverte = (x: number, y: number) => poses.some((p) => p.sorte === outil && loin(p.x, p.y, x, y) <= portee(outil));
  const manque = (poste: number, b: Appui) => jugement?.manque.some(([i, s]) => i === poste && s === b) ?? true;
  function touche(e: KeyboardEvent): void {
    const a = enonce.appuis[Number(e.key) - 1];
    if (a) outil = a.sorte;
  }
</script>

<svelte:window onkeydown={touche} />

{#snippet signe(s: Appui, classe: string)}
  <span class="signe {classe}" style:--sienne={TEINTES[s]}><svg viewBox="0 0 24 24" role="img" aria-label={noms[s]}><path d={SIGNE[s]} /></svg></span>
{/snippet}

<div class="couverture" style:--teinte={TEINTES[outil]}>
  <div class="outils" role="radiogroup">
    {#each enonce.appuis as a, i (a.sorte)}
      <button role="radio" aria-checked={outil === a.sorte} class:choisi={outil === a.sorte} style:--sienne={TEINTES[a.sorte]} onclick={() => (outil = a.sorte)}>
        <img src={PHOTOS[a.sorte]} alt="" />
        {@render signe(a.sorte, 'pose')}
        <span class="dit"><b>{noms[a.sorte]}</b><small>{remplir(t.portee, { n: a.portee })}</small></span>
        <kbd>[{i + 1}]</kbd>
      </button>
    {/each}
  </div>
  <div class="front" style:--colonnes={enonce.colonnes} role="grid" tabindex="-1" onpointerleave={() => (survol = null)}>
    {#each cases as c (c.y * enonce.colonnes + c.x)}
      {#if c.poste !== null}
        {@const p = c.poste}
        {@const besoins = enonce.postes[p].besoins}
        <div class="case poste" class:servi={besoins.every((b) => !manque(p, b))} class:vise={vise(c.x, c.y)} class:couverte={couverte(c.x, c.y)} title="{remplir(t.poste, { n: p + 1 })} · {remplir(t.attend, { liste: besoins.map((b) => noms[b]).join(', ') })}">
          {#each besoins as b (b)}{@render signe(b, manque(p, b) ? 'manque' : 'recu')}{/each}
        </div>
      {:else if c.base}
        <div class="case base" title={t.base}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 20h18M5 20v-6a7 7 0 0 1 14 0v6M9.5 20v-4h5v4M12 7V3.5" /></svg></div>
      {:else if c.rocher}
        <div class="case rocher" class:vise={vise(c.x, c.y)} class:couverte={couverte(c.x, c.y)} title={t.rocher}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 19l4-9 4-3 3 3 3-1 4 10zM7 10l3 4M14 10l-1 5M17 9l1 5" /></svg></div>
      {:else}
        {@const ici = poses.filter((p) => p.x === c.x && p.y === c.y)}
        <button class="case" class:feu={c.feu} class:vise={vise(c.x, c.y)} class:couverte={couverte(c.x, c.y)} title={c.feu ? t.feu : undefined} aria-label="{c.x + 1}, {c.y + 1}{ici.length ? ` : ${ici.map((p) => noms[p.sorte]).join(', ')}` : ''}" onpointerenter={() => (survol = [c.x, c.y])} onfocus={() => (survol = [c.x, c.y])} onclick={() => toucher(c.x, c.y)}>
          {#each ici as p (p.sorte)}{@render signe(p.sorte, 'pose')}{/each}
        </button>
      {/if}
    {/each}
  </div>
  <p class="etat" class:bon={jugement?.reussie} aria-live="polite">
    {poses.length === 0 ? t.aide : jugement?.reussie ? t.tout : (jugement?.manque.length ?? 0) === 1 ? t.manque_1 : remplir(t.manque_n, { n: jugement?.manque.length ?? 0 })}
    <span class="legende"><i></i>{t.feu}</span>
  </p>
</div>

<style>
  .couverture {
    display: flex;
    flex-direction: column;
    gap: 14px;
    max-width: 760px;
  }
  .outils {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 8px;
  }
  .outils button {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 60px;
    padding: 5px 12px 5px 5px;
    border: 1px solid rgba(120, 190, 255, 0.18);
    background: rgba(8, 16, 32, 0.8);
    color: #e8f3ff;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .outils button:hover {
    border-color: var(--sienne);
  }
  .outils .choisi {
    border-color: var(--sienne);
    box-shadow: inset 0 0 0 1px var(--sienne);
  }
  .outils img {
    flex: none;
    width: 64px;
    height: 48px;
    object-fit: cover;
  }
  .outils .dit {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .outils b {
    font: 600 16px/1.2 var(--corps);
  }
  small {
    font-size: 13px;
    color: #9db9d8;
  }
  kbd {
    margin-left: auto;
    font: 500 13px var(--mono);
    color: #8fb0d3;
  }
  .front {
    display: grid;
    grid-template-columns: repeat(var(--colonnes), minmax(0, 1fr));
    gap: 2px;
    padding: 2px;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: linear-gradient(rgba(3, 7, 15, 0.55), rgba(3, 7, 15, 0.72)), url('../../images/fond_volcan.webp') center / cover;
  }
  .case {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 3px;
    aspect-ratio: 1.35;
    min-width: 0;
    padding: 0;
    border: 1px solid rgba(143, 176, 211, 0.14);
    background: rgba(10, 20, 38, 0.42);
    color: inherit;
  }
  button.case {
    cursor: pointer;
  }
  .feu {
    border-color: rgba(255, 90, 70, 0.34);
    background: repeating-linear-gradient(135deg, rgba(255, 84, 60, 0.24) 0 5px, rgba(255, 84, 60, 0.1) 5px 10px);
  }
  .couverte::after,
  .vise::before {
    position: absolute;
    inset: 0;
    background: var(--teinte);
    content: '';
    pointer-events: none;
  }
  .couverte::after {
    opacity: 0.13;
  }
  .vise::before {
    opacity: 0.2;
  }
  button.case:hover,
  button.case:focus-visible {
    outline: 2px solid var(--teinte);
    outline-offset: -2px;
  }
  .signe {
    position: relative;
    z-index: 1;
    display: flex;
    flex: 0 1 34px;
    align-items: center;
    justify-content: center;
    aspect-ratio: 1;
    min-width: 0;
    border: 2px solid var(--sienne);
    border-radius: 50%;
  }
  .signe svg {
    width: 68%;
    fill: none;
    stroke: var(--sienne);
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .signe.pose {
    border-radius: 3px;
  }
  .signe.pose,
  .signe.recu {
    background: var(--sienne);
  }
  .signe.pose svg,
  .signe.recu svg {
    stroke: #04101c;
  }
  .outils .signe {
    flex: 0 0 auto;
    width: 30px;
  }
  .poste {
    background: rgba(4, 10, 22, 0.88);
    border-color: rgba(232, 243, 255, 0.5);
  }
  .servi {
    border-color: #7fe0a8;
    box-shadow: inset 0 0 0 1px #7fe0a8;
  }
  .rocher svg,
  .base svg {
    width: 62%;
    max-width: 44px;
    fill: rgba(143, 176, 211, 0.16);
    stroke: #6f88ad;
    stroke-width: 1.3;
    stroke-linejoin: round;
  }
  .base {
    border-color: #43d1ff;
    background: rgba(20, 60, 92, 0.75);
  }
  .base svg {
    stroke: #a9e6ff;
  }
  .etat {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 18px;
    margin: 0;
    font-size: 15px;
    line-height: 1.4;
    color: #c9dbef;
  }
  .bon {
    color: #7fe0a8;
  }
  .legende {
    display: flex;
    align-items: center;
    gap: 7px;
    margin-left: auto;
    font-size: 13px;
    color: #ffb0a4;
  }
  .legende i {
    width: 16px;
    height: 12px;
    background: repeating-linear-gradient(135deg, rgba(255, 84, 60, 0.7) 0 3px, rgba(255, 84, 60, 0.25) 3px 6px);
  }
  @media (max-width: 1200px) {
    .outils img {
      display: none;
    }
    .outils button {
      padding-left: 12px;
    }
  }
  @media (max-width: 640px) {
    .front {
      gap: 1px;
      padding: 1px;
    }
    .case {
      aspect-ratio: 1;
      min-height: 44px;
    }
    .outils button {
      flex-direction: column;
      align-items: flex-start;
      gap: 5px;
      padding: 7px;
    }
    .outils img {
      display: none;
    }
    .outils b {
      font-size: 14px;
    }
    kbd {
      display: none;
    }
  }
</style>
