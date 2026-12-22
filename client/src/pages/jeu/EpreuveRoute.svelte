<script lang="ts">
  // D1549 : l'épreuve des Traders (une tournée de marchés) et celle des Logistics (le convoi d'un train), sur la même petite
  // carte. On touche un lieu pour y aller ; chaque lieu dit d'avance ce que l'étape coûterait et rapporterait.
  import { nomObjet } from '../../lib/base.svelte';
  import { enHeures, type Juger } from '../../lib/epreuves-ligue';
  import { nombre, remplir } from '../../lib/format';
  import { photoObjet } from '../../lib/images';
  import { monnaie } from '../../lib/monnaie.svelte';
  import textes from '../../textes/fr.json';
  import type { Enonce } from '../../types/Enonce';
  import type { Etape } from '../../types/Etape';
  import type { Jugement } from '../../types/Jugement';
  import type { Reponse } from '../../types/Reponse';

  let { enonce, depart, juger, rendre }: { enonce: Extract<Enonce, { genre: 'tournee' | 'convoi' }>; depart: Reponse | null; juger: Juger; rendre: (r: Reponse | null, j: Jugement | null) => void } = $props();

  const t = textes.jeu.epreuves_ligue.route;
  const lettre = (i: number) => String.fromCharCode(64 + i);
  const marches = $derived(enonce.genre === 'tournee' ? enonce : null);
  const gares = $derived(enonce.genre === 'convoi' ? enonce : null);
  const nom = (i: number) => (i === 0 ? (marches ? t.depart : t.capitale) : remplir(marches ? t.marche : t.gare, { l: lettre(i) }));

  // Le trajet : les lieux dans l'ordre, le départ d'abord ; `vides` : les étapes d'où l'on repart sans charger.
  // svelte-ignore state_referenced_locally
  let trajet = $state<number[]>(depart?.genre === 'tournee' ? depart.etapes.map((e) => e.lieu) : depart?.genre === 'convoi' ? [0, ...depart.arrets] : [0]);
  // svelte-ignore state_referenced_locally
  let vides = $state<number[]>(depart?.genre === 'tournee' ? depart.etapes.filter((e, i) => !e.charge && i < depart.etapes.length - 1).map((e) => e.lieu) : []);
  const ici = $derived(trajet[trajet.length - 1]);

  const etapes = (dernier: boolean): Etape[] => trajet.map((lieu, i) => ({ lieu, charge: !vides.includes(lieu) && (dernier || i < trajet.length - 1) }));
  const reponse = $derived<Reponse>(marches ? { genre: 'tournee', etapes: etapes(false) } : { genre: 'convoi', arrets: trajet.slice(1) });
  const jugement = $derived(juger(reponse));
  /** Où en est la tournée si l'on charge ici : ce qu'il y a en soute pour l'étape suivante. */
  const suite = $derived(marches ? juger({ genre: 'tournee', etapes: etapes(true) }) : null);
  const pas = $derived((suite ?? jugement)?.pas ?? []);
  const la = $derived(marches ? pas.at(-1) : undefined);
  $effect(() => rendre(reponse, jugement));

  export function effacer(): void {
    trajet = [0];
    vides = [];
  }
  function annuler(): void {
    if (trajet.length > 1) trajet = trajet.slice(0, -1);
    vides = vides.filter((l) => trajet.includes(l));
  }
  const dangereuse = (a: number, b: number) => marches?.risques.some(([x, y]) => (x === a && y === b) || (x === b && y === a)) ?? false;

  /** Les wagons encore dans le train : ceux qu'il peut encore promettre avant de repasser à la Capitale. */
  const places = $derived.by(() => {
    if (!gares) return 0;
    const depuis = trajet.slice(trajet.lastIndexOf(0) + 1);
    return gares.wagons_max - depuis.reduce((s, g) => s + gares.lieux[g].wagons, 0);
  });
  /** Ce que le train porte vraiment : jamais plus que ce qui reste à livrer. */
  const bord = $derived(gares ? Math.min(places, gares.lieux.reduce((s, g, i) => (i === 0 || trajet.includes(i) ? s : s + g.wagons), 0)) : 0);
  const heures = $derived(marches ? (la?.heures ?? 0) : (jugement?.pas.at(-1)?.heures ?? 0));

  /** Ce que donnerait l'étape vers ce lieu ; aucune : on ne peut pas y aller. */
  function apercu(i: number): { heures: number; vente: number; danger: boolean; retard: boolean; plein: boolean } | null {
    if (i === ici) return null;
    const h = enonce.heures[ici][i];
    if (marches) {
      if (trajet.includes(i) || trajet.length > marches.etapes_max) return null;
      const prix = marches.lieux[i].achete.find((a) => a.objet === la?.objet)?.prix;
      return { heures: h, vente: prix ? Math.round(prix * (la?.quantite ?? 0)) : 0, danger: dangereuse(ici, i), retard: false, plein: false };
    }
    if (i !== 0 && trajet.includes(i)) return null;
    if (i === 0 && gares!.lieux.every((_, g) => g === 0 || trajet.includes(g))) return null;
    return { heures: h, vente: 0, danger: false, retard: i !== 0 && heures + h > gares!.lieux[i].avant_h + 1e-6, plein: i !== 0 && gares!.lieux[i].wagons > places };
  }
  function aller(i: number): void {
    const a = apercu(i);
    if (a && !a.plein) trajet = [...trajet, i];
    else if (i === ici && i !== 0) annuler();
  }
  function touche(e: KeyboardEvent): void {
    if (e.key === 'Backspace') annuler();
  }
  const reste = $derived(gares ? gares.lieux.length - 1 - new Set(trajet.filter((g) => g !== 0)).size : 0);
  const sigle = $derived(monnaie.sigle);
</script>

<svelte:window onkeydown={touche} />

<div class="route" class:tournee={marches !== null}>
<div class="gauche">
  <div class="carte">
    <svg viewBox="0 -7 100 88" preserveAspectRatio="none" aria-hidden="true">
      {#each marches?.risques ?? [] as [a, b] (`${a}-${b}`)}
        <line class="risque" x1={enonce.lieux[a].x} y1={enonce.lieux[a].y} x2={enonce.lieux[b].x} y2={enonce.lieux[b].y} />
      {/each}
      {#each trajet.slice(1) as b, i (i)}
        {@const a = trajet[i]}
        <line class="fait" class:danger={dangereuse(a, b)} x1={enonce.lieux[a].x} y1={enonce.lieux[a].y} x2={enonce.lieux[b].x} y2={enonce.lieux[b].y} />
      {/each}
    </svg>
    {#each enonce.lieux as l, i (i)}
      {@const a = apercu(i)}
      {@const m = marches?.lieux[i]}
      {@const g = gares?.lieux[i]}
      {@const rang = trajet.lastIndexOf(i)}
      <button class="lieu" class:ici={i === ici} class:passe={rang >= 0 && i !== ici && i !== 0} class:possible={a !== null && !a.plein} style:left="{l.x}%" style:top="{((l.y + 7) / 88) * 100}%" disabled={(a === null || a.plein) && !(i === ici && i !== 0)} title={nom(i)} aria-label={nom(i)} onclick={() => aller(i)}>
        <span class="rond">
          {#if m}<img src={photoObjet(m.vend.objet)} alt="" />{:else if g && g.wagons > 0}<span class="wagons">{#each { length: g.wagons }, k (k)}<i></i>{/each}</span>{:else}<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 21V9l4-3v15M8 21V4l8-2v19M16 21V8l4 2v11M2 21h20" /></svg>{/if}
          <b>{i === 0 ? '★' : lettre(i)}</b>
        </span>
        <span class="mot" class:mal={a?.danger || a?.retard} class:plein={a?.plein}>
          {#if a?.plein}
            <small>{t.plein}</small>
          {:else if a}
            {remplir(t.heures, { n: enHeures(marches ? a.heures : heures + a.heures) })}{#if a.vente > 0}&nbsp;<em>{remplir(t.vente, { n: nombre(a.vente) })}</em>{/if}
            {#if a.danger}<small>{t.danger}</small>{/if}
            {#if g && i !== 0}<small>{remplir(t.avant, { n: enHeures(g.avant_h) })}</small>{/if}
          {:else}{nom(i)}{/if}
        </span>
      </button>
    {/each}
  </div>

  <div class="bord">
    {#if marches && la}
      <dl>
        <div><dt>{t.en_main}</dt><dd>{nombre(la.compte)} <small>{sigle}</small></dd></div>
        <div><dt>{t.soute}</dt><dd>{#if la.objet}{nomObjet(la.objet)} <small>{remplir(t.kg, { n: nombre(la.quantite) })}</small>{:else}{t.vide}{/if}</dd></div>
      </dl>
      {#if trajet.length <= marches.etapes_max && (la.objet === undefined || la.objet === marches.lieux[ici].vend.objet)}
        <label class="charge"><input type="checkbox" checked={!vides.includes(ici)} onchange={() => (vides = vides.includes(ici) ? vides.filter((x) => x !== ici) : [...vides, ici])} />{remplir(t.charger, { objet: nomObjet(marches.lieux[ici].vend.objet) })}</label>
      {/if}
    {/if}
    {#if gares}
      <dl>
        <div><dt>{t.heure}</dt><dd>{remplir(t.heures, { n: enHeures(heures) })}</dd></div>
        <div><dt>{t.train}</dt><dd>{bord === 0 ? t.vide : bord === 1 ? t.wagons_1 : remplir(t.wagons_n, { n: bord })}</dd></div>
      </dl>
    {/if}
    <button class="btn sm ghost" disabled={trajet.length < 2} onclick={annuler}>{textes.jeu.epreuves_ligue.annuler}</button>
  </div>
  <p class="etat" class:bon={jugement?.reussie} aria-live="polite">
    {#if marches}
      {trajet.length === 1 ? t.aide_tournee : remplir(t.gain_min, { n: `${nombre(marches.gain_min)} ${sigle}` })}
    {:else}
      {trajet.length === 1 ? t.aide_convoi : reste === 0 ? t.tout : reste === 1 ? t.reste_1 : remplir(t.reste_n, { n: reste })}
    {/if}
  </p>

</div>
  {#if marches}
    <div class="prix">
      <table>
        <tbody>
          {#each marches.lieux as m, i (i)}
            <tr class:ici={i === ici} class:passe={trajet.includes(i) && i !== ici}>
              <th scope="row">{nom(i)}</th>
              <td class="vend">{t.vend} <b>{nomObjet(m.vend.objet)}</b> {remplir(t.tx_kg, { n: nombre(m.vend.prix, 1), sigle })}</td>
              <td>{t.achete} {#each m.achete as a, k (a.objet)}<span class="offre" class:porte={la?.objet === a.objet}>{nomObjet(a.objet)} <b>{nombre(a.prix, 1)}</b></span>{k < m.achete.length - 1 ? ' ' : ''}{/each}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</div>

<style>
  .route,
  .gauche {
    display: flex;
    flex-direction: column;
    gap: 14px;
    min-width: 0;
  }
  .route {
    max-width: 860px;
  }
  .carte {
    position: relative;
    aspect-ratio: 100 / 58;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: linear-gradient(rgba(3, 7, 15, 0.62), rgba(3, 7, 15, 0.78)), url('../../images/fond_volcan.webp') center / cover;
  }
  .carte > svg {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }
  line {
    vector-effect: non-scaling-stroke;
  }
  .risque {
    stroke: rgba(255, 96, 78, 0.6);
    stroke-width: 1.5;
    stroke-dasharray: 5 6;
  }
  .fait {
    stroke: #43d1ff;
    stroke-width: 3.5;
  }
  .danger {
    stroke: #ff6a55;
  }
  .lieu {
    position: absolute;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 3px;
    width: 116px;
    padding: 0;
    border: 0;
    background: none;
    color: #e8f3ff;
    font: inherit;
    transform: translate(-50%, -24px);
    cursor: pointer;
  }
  .lieu:disabled {
    cursor: default;
  }
  .rond {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: center;
    width: 48px;
    height: 48px;
    border: 2px solid #6f88ad;
    border-radius: 50%;
    background: #081020;
  }
  .rond img {
    width: 100%;
    height: 100%;
    border-radius: 50%;
    object-fit: cover;
  }
  .rond svg {
    width: 26px;
    fill: none;
    stroke: #c9dbef;
    stroke-width: 1.5;
  }
  .rond b {
    position: absolute;
    top: -8px;
    left: -8px;
    min-width: 22px;
    font: 700 14px/22px var(--corps);
    text-align: center;
    color: #fff;
    background: #14304e;
  }
  .wagons {
    display: flex;
    gap: 3px;
  }
  .wagons i {
    width: 9px;
    height: 16px;
    background: #c9a2ff;
  }
  .possible .rond {
    border-color: #43d1ff;
  }
  .possible:hover .rond,
  .possible:focus-visible .rond {
    box-shadow: 0 0 0 4px rgba(67, 209, 255, 0.35);
  }
  .ici .rond {
    border-color: #ffd97a;
    box-shadow: 0 0 0 4px rgba(255, 217, 122, 0.3);
  }
  .passe .rond {
    opacity: 0.5;
  }
  .mot {
    padding: 2px 7px;
    font-size: 13px;
    line-height: 1.25;
    text-align: center;
    background: rgba(3, 8, 18, 0.88);
  }
  .mot em {
    font-style: normal;
    font-weight: 600;
    color: #7fe0a8;
  }
  .mot small {
    display: block;
    font-size: 12px;
    color: #b9cbe0;
  }
  .plein small {
    color: #8fa9c6;
  }
  .mal,
  .mal small {
    color: #ff9c8e;
  }
  .bord {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 12px 28px;
  }
  .bord .btn {
    margin-left: auto;
  }
  dl {
    display: flex;
    gap: 28px;
    margin: 0;
  }
  dt {
    font-size: 13px;
    color: #9db9d8;
  }
  dd {
    margin: 1px 0 0;
    font: 700 20px/1.1 var(--titre);
    color: #fff;
  }
  dd small {
    font-size: 14px;
    font-weight: 500;
    color: #9db9d8;
  }
  .charge {
    display: flex;
    align-items: center;
    gap: 9px;
    min-height: 44px;
    font-size: 15px;
    color: #e8f3ff;
    cursor: pointer;
  }
  .charge input {
    width: 20px;
    height: 20px;
    accent-color: #43d1ff;
  }
  .etat {
    margin: 0;
    font-size: 15px;
    line-height: 1.4;
    color: #c9dbef;
  }
  .bon {
    color: #7fe0a8;
  }
  .prix {
    overflow-x: auto;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 14px;
    color: #b9cbe0;
  }
  th,
  td {
    padding: 8px 14px 8px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.14);
    text-align: left;
    vertical-align: top;
  }
  th {
    font-weight: 600;
    white-space: nowrap;
    color: #e8f3ff;
  }
  td b {
    font-weight: 600;
    color: #e8f3ff;
  }
  .vend {
    white-space: nowrap;
  }
  .offre {
    display: inline-block;
    padding-right: 10px;
    white-space: nowrap;
  }
  .porte,
  .porte b {
    color: #7fe0a8;
  }
  tr.passe {
    opacity: 0.45;
  }
  tr.ici th {
    color: #ffd97a;
  }
  /* Sur grand écran, les prix restent à côté de la carte : on choisit avec les deux sous les yeux. */
  @media (min-width: 1200px) {
    .tournee {
      display: grid;
      grid-template-columns: minmax(0, 1.25fr) minmax(320px, 1fr);
      gap: 26px;
      max-width: 1240px;
    }
    .tournee .carte {
      aspect-ratio: 100 / 84;
      max-height: calc(100vh - 290px);
    }
    .tournee tr {
      display: block;
      padding: 8px 0;
      border-top: 1px solid rgba(120, 190, 255, 0.14);
    }
    .tournee tr:first-child {
      padding-top: 0;
      border-top: 0;
    }
    .tournee th,
    .tournee td {
      display: inline-block;
      padding: 1px 12px 1px 0;
      border: 0;
    }
    .tournee td:last-child {
      display: block;
    }
  }
  @media (max-width: 640px) {
    .carte {
      aspect-ratio: 1 / 1.02;
    }
    .lieu {
      width: 92px;
    }
    .rond {
      width: 44px;
      height: 44px;
    }
    .mot {
      padding: 1px 4px;
      font-size: 12px;
    }
    tr {
      display: block;
      padding: 8px 0;
      border-top: 1px solid rgba(120, 190, 255, 0.14);
    }
    th,
    td {
      display: block;
      padding: 1px 0;
      border: 0;
    }
  }
</style>
