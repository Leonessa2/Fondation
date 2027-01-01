<script lang="ts">
  // D2082 (Preda, 01/01 : « il faut pouvoir allouer des Robx dans Chantier pour qui s’occupe du craft des pièges, creuser les
  // tuiles et installer ou démonter les tourelles ») : trois équipes, leurs Robx et ce qu'elles font en ce moment. Un Robx
  // sans travail aide les autres, et un travail sans équipe prend un Robx ailleurs (moteur, `chantier::repartir`).
  import { agir, enStock, generationsEnStock, jeu, nomObjet } from '../../lib/base.svelte';
  import { ouvrirDefense } from '../../lib/combat.svelte';
  import { enReserve, METIERS, metierDe } from '../../lib/defense';
  import { duree, nombre, remplir } from '../../lib/format';
  import { photoObjet } from '../../lib/images';
  import textes from '../../textes/fr.json';
  import type { Metier } from '../../types/Metier';
  import type { OrdreTranchees } from '../../types/OrdreTranchees';
  import type { VueBase } from '../../types/VueBase';
  import Panneau from './circuit/Panneau.svelte';
  import ImageObjet from './ImageObjet.svelte';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.robx_defense;
  const catalogue = jeu.catalogue!;
  const regles = catalogue.tranchees;
  const x = $derived(vue.etat.tranchees);
  const e = $derived(vue.equipe_defense);
  const worker = $derived(vue.etat.ligue === 'worker');
  const metiers = $derived(METIERS.filter((m) => m !== 'fabriquer' || worker || (x.atelier?.length ?? 0) > 0));
  const libres = $derived(generationsEnStock('robx').reduce((n, g) => n + enStock(`robx_${g}`), 0));
  const equipe = (m: Metier) => x.robx.filter((_, i) => metierDe(x, i) === m);
  const ordonner = (ordre: OrdreTranchees, dit?: string) => void agir({ type: 'tranchees', ...ordre }, dit);
  function affecter(metier: Metier): void {
    const generation = Math.max(...generationsEnStock('robx'));
    ordonner({ ordre: 'affecter', generation, metier });
  }
  const rappeler = (metier: Metier) => ordonner({ ordre: 'rappeler', generation: Math.min(...equipe(metier)), metier });

  interface Travail {
    cle: string;
    objet: string;
    part: number;
    bras: number;
    heures: number;
    ote?: boolean;
  }
  /** Ce qu'on monte, démonte ou répare. */
  const montages = $derived.by((): Travail[] => {
    if (!e) return [];
    const tours = (x.tours ?? []).map((q, k) => ({ cle: `t${q.i}`, objet: vue.etat.tourelles[q.i], part: q.f, bras: e.partage.tours[k] ?? 0, heures: q.ote ? regles.demonte_h : regles.tourelle_h, ote: q.ote }));
    const pieges = x.monte.map((q, k) => {
      const [genre, gen] = [q.k.replace(/\d+$/, ''), Number(/(\d+)$/.exec(q.k)?.[1] ?? 1)];
      return { cle: `p${q.c}${q.l}`, objet: `piege_${genre}_${gen}`, part: q.f, bras: e.partage.monteurs[k] ?? 0, heures: regles.pose_h[gen - 1] ?? 4 };
    });
    const bunkers = e.partage.bunkers.map(([c, bras]) => ({ cle: `b${c}`, objet: 'bunker', part: x.bunkers[c]?.part ?? 0, bras, heures: x.bunkers[c]?.fait === 'repare' ? regles.bunker.repare_h : regles.bunker.mieux_h }));
    return [...tours, ...bunkers, ...pieges];
  });
  const reste = (q: Travail) => (q.bras > 0 && e ? duree((((1 - q.part) * q.heures) / (q.bras * e.allure)) * 3600) : '');
  const nom = (o: string) => (o === 'bunker' ? t.bunker : nomObjet(o));

  // ---- l'atelier des pièges ----
  const recettes = catalogue.production.constructeur.recette.filter((r) => r.rayon === 'pieges');
  const recette = (objet: string) => recettes.find((r) => r.sortie === objet);
  const atelier = $derived(
    (x.atelier ?? []).map((q, k) => ({ cle: `a${k}`, objet: q.objet, part: q.f, bras: k === 0 ? (e?.partage.atelier ?? 0) : 0, heures: (recette(q.objet)?.duree ?? 1) * regles.fabrique_h })),
  );
  let choix = $state(false);
  let gen = $state(1);
  let vise = $state<number | null>(null);
  const niveau = $derived(vue.etat.batiments.chantier?.niveau ?? 0);
  const plein = $derived((x.atelier?.length ?? 0) >= regles.atelier_max);
  const proposes = $derived(recettes.filter((r) => r.sortie.endsWith(`_${gen}`)));
  const niveauGen = (g: number) => recettes.find((r) => r.sortie.endsWith(`_${g}`))?.niveau ?? 0;
  const assez = (r: (typeof recettes)[number]) => r.entrees.every((i) => enReserve(vue, i.objet) + 1e-6 >= i.quantite);
  const tuiles = $derived(e?.a_creuser ?? 0);
</script>

{#snippet travail(q: Travail)}
  <li class="travail" class:attend={q.bras === 0} title={nom(q.objet)}>
    <ImageObjet objet={q.objet === 'bunker' ? regles.bunker.objet : q.objet} taille={44} />
    <span class="quoi">
      <b>{q.ote ? remplir(t.demonte, { nom: nom(q.objet) }) : nom(q.objet)}</b>
      <span class="barre" class:ote={q.ote}><i style:width="{Math.min(100, q.part * 100)}%"></i></span>
    </span>
    <span class="temps">{q.bras > 0 ? reste(q) : t.attend}</span>
  </li>
{/snippet}

{#if x.ouvertes && e}
  <Panneau titre={t.titre} badge="{x.robx.length} / {regles.robx_max}" ton={x.robx.length > 0 ? 'vert' : 'neutre'} droite={remplir(libres === 1 ? t.libre : t.libres, { n: libres })}>
    <div class="equipes">
      {#each metiers as m (m)}
        {@const siens = equipe(m)}
        <section class="equipe {m}" aria-label={t.metiers[m]}>
          <header>
            <h4>{t.metiers[m]}</h4>
            <span class="regle">
              <button aria-label={t.moins} disabled={jeu.occupe || siens.length === 0} onclick={() => rappeler(m)}>−</button>
              <b>{siens.length}</b>
              <button aria-label={t.plus} disabled={jeu.occupe || libres < 1 || x.robx.length >= regles.robx_max} onclick={() => affecter(m)}>+</button>
            </span>
          </header>
          <div class="robots">
            {#each siens as g, i (i)}<img src={photoObjet(`robx_${g}`) ?? photoObjet('robx_1')} alt="" title={nomObjet(`robx_${g}`)} />{/each}
          </div>
          <ul>
            {#if m === 'creuser'}
              {#if tuiles > 0}
                <li class="tuiles">
                  <span class="hexas" aria-hidden="true">
                    {#each { length: Math.min(12, tuiles) }, i (i)}
                      {@const part = Math.min(1, Math.max(0, x.fait - i))}
                      <svg viewBox="0 0 20 22"><path d="M10 1l8.7 5v10L10 21l-8.7-5V6z" /><path class="creuse" d="M10 1l8.7 5v10L10 21l-8.7-5V6z" style:clip-path="inset({(1 - part) * 100}% 0 0 0)" /></svg>
                    {/each}
                  </span>
                  <span class="temps">{e.creuse_h !== undefined ? duree(e.creuse_h * 3600) : t.attend}</span>
                </li>
              {:else}<li class="rien">{t.rien_creuser}</li>{/if}
            {:else if m === 'monter'}
              {#each montages.slice(0, 4) as q (q.cle)}{@render travail(q)}{:else}<li class="rien">{t.rien_monter}</li>{/each}
              {#if montages.length > 4}<li class="rien">+ {montages.length - 4}</li>{/if}
            {:else}
              {#each atelier.slice(0, 1) as q (q.cle)}{@render travail(q)}{:else}<li class="rien">{t.rien_fabriquer}</li>{/each}
              {#if atelier.length > 0}
                <li class="suite">
                  {#each atelier as q, k (q.cle)}
                    <button class:choisie={vise === k} title={nom(q.objet)} aria-pressed={vise === k} onclick={() => (vise = vise === k ? null : k)}><ImageObjet objet={q.objet} taille={36} /></button>
                  {/each}
                </li>
              {/if}
              {#if vise !== null && atelier[vise]}
                {@const k = vise}
                <li><button class="btn sm warn" disabled={jeu.occupe} onclick={() => { ordonner({ ordre: 'renoncer_piege', rang: k }, t.rendu); vise = null; }}>{remplir(t.renoncer, { nom: nom(atelier[k].objet) })}</button></li>
              {/if}
            {/if}
          </ul>
          {#if m === 'fabriquer' && worker}
            <button class="btn sm geste" class:plein={atelier.length === 0} aria-expanded={choix} onclick={() => (choix = !choix)}>{t.fabriquer}</button>
          {:else if m === 'creuser'}
            <button class="btn sm geste" class:plein={tuiles === 0} onclick={ouvrirDefense}>{t.terrain}</button>
          {/if}
        </section>
      {/each}
    </div>

    {#if choix && worker}
      <div class="choix">
        <div class="gens" role="tablist" aria-label={t.generation}>
          {#each [1, 2, 3] as g (g)}
            <button class="btn sm" role="tab" aria-selected={gen === g} disabled={niveau < niveauGen(g)} title={niveau < niveauGen(g) ? remplir(t.niveau, { n: niveauGen(g) }) : undefined} onclick={() => (gen = g)}>{remplir(t.gen, { n: ['I', 'II', 'III'][g - 1] })}</button>
          {/each}
        </div>
        <ul class="pieges">
          {#each proposes as r (r.id)}
            {@const ok = assez(r)}
            <li>
              <button class="piege" class:manque={!ok} disabled={jeu.occupe || !ok || plein} onclick={() => ordonner({ ordre: 'fabriquer_piege', objet: r.sortie }, remplir(t.lance, { nom: nomObjet(r.sortie) }))}>
                <ImageObjet objet={r.sortie} taille={64} />
                <b>{nomObjet(r.sortie)}</b>
                <span class="prix">
                  {#each r.entrees as i (i.objet)}
                    <span class:rouge={enReserve(vue, i.objet) + 1e-6 < i.quantite} title={nomObjet(i.objet)}><ImageObjet objet={i.objet} taille={22} />{nombre(i.quantite)}</span>
                  {/each}
                </span>
              </button>
            </li>
          {/each}
        </ul>
      </div>
    {/if}
  </Panneau>
{/if}

<style>
  .equipes {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 250px), 1fr));
    gap: 12px;
  }
  .equipe {
    --c: #43d1ff;
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-width: 0;
    padding: 14px;
    border: 1px solid color-mix(in srgb, var(--c) 35%, transparent);
    background: linear-gradient(180deg, color-mix(in srgb, var(--c) 9%, transparent), rgba(4, 10, 22, 0.8) 55%);
  }
  .equipe.creuser {
    --c: #ffb547;
  }
  .equipe.fabriquer {
    --c: #5fe0a0;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  h4 {
    margin: 0;
    font: 700 14px var(--titre);
    color: var(--c);
  }
  .regle {
    display: flex;
    align-items: center;
    gap: 4px;
  }
  .regle b {
    min-width: 26px;
    font: 18px var(--mono);
    text-align: center;
    color: #e8f3ff;
  }
  .regle button {
    position: relative;
    width: 34px;
    height: 34px;
    border: 1px solid rgba(120, 190, 255, 0.35);
    background: rgba(4, 10, 22, 0.9);
    color: #e8f3ff;
    font: 20px/1 var(--mono);
    cursor: pointer;
  }
  .regle button::after {
    position: absolute;
    inset: -5px -2px;
    content: '';
  }
  .regle button:hover:not(:disabled) {
    border-color: #43d1ff;
  }
  .regle button:disabled {
    opacity: 0.35;
    cursor: default;
  }
  .robots {
    display: flex;
    flex-wrap: wrap;
    gap: 2px;
    min-height: 54px;
  }
  .robots img {
    width: 54px;
    height: 54px;
    object-fit: contain;
  }
  ul {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .equipe > ul {
    flex: 1;
  }
  .travail,
  .tuiles {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .travail.attend {
    opacity: 0.65;
  }
  .quoi {
    display: grid;
    flex: 1;
    gap: 5px;
    min-width: 0;
  }
  .quoi b {
    overflow: hidden;
    font: 400 13px var(--corps);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .barre {
    height: 5px;
    background: rgba(120, 190, 255, 0.15);
  }
  .barre i {
    display: block;
    height: 100%;
    background: var(--c);
  }
  .barre.ote i {
    background: #ff8a6c;
  }
  .temps {
    flex: none;
    font: 13px var(--mono);
    color: #c9dbef;
  }
  .hexas {
    display: flex;
    flex: 1;
    flex-wrap: wrap;
    gap: 3px;
  }
  .hexas svg {
    width: 26px;
    fill: none;
    stroke: rgba(255, 181, 71, 0.55);
    stroke-width: 1.5;
  }
  .hexas .creuse {
    fill: #ffb547;
    stroke: none;
  }
  .rien {
    font-size: 13px;
    color: #8fb0d3;
  }
  .suite {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .suite button {
    padding: 3px;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: none;
    cursor: pointer;
  }
  .suite button:hover,
  .suite .choisie {
    border-color: #43d1ff;
  }
  .geste {
    min-height: 40px;
  }
  .choix {
    display: grid;
    gap: 12px;
    padding-top: 14px;
    border-top: 1px solid rgba(95, 224, 160, 0.3);
  }
  .gens {
    display: flex;
    gap: 6px;
  }
  .gens [aria-selected='true'] {
    border-color: #5fe0a0;
    color: #5fe0a0;
  }
  .pieges {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(132px, 1fr));
  }
  .piege {
    display: grid;
    align-content: start;
    justify-items: center;
    gap: 6px;
    width: 100%;
    height: 100%;
    padding: 10px 6px;
    border: 1px solid rgba(95, 224, 160, 0.4);
    background: rgba(4, 10, 22, 0.9);
    color: #e8f3ff;
    font: inherit;
    cursor: pointer;
  }
  .piege:hover:not(:disabled) {
    border-color: #5fe0a0;
    background: rgba(95, 224, 160, 0.1);
  }
  .piege.manque {
    border-color: rgba(120, 190, 255, 0.18);
    cursor: default;
  }
  .piege.manque > :global(.image),
  .piege.manque b {
    opacity: 0.55;
  }
  .piege b {
    font: 400 13px/1.25 var(--corps);
    text-align: center;
  }
  .prix {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 4px 8px;
    font: 12px var(--mono);
  }
  .prix span {
    display: inline-flex;
    align-items: center;
    gap: 3px;
  }
  .prix .rouge {
    color: #ff8a95;
  }
</style>
