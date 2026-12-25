<script lang="ts">
  import { monnaie } from '../../lib/monnaie.svelte';
  // Les recherches et la profondeur (D988 ; Preda, R12) : chaque source de l'Excavation travaille à sa plus grande
  // profondeur ouverte, sous un plafond en m³/h ; une recherche (payée, une durée, une à la fois) creuse plus bas. Les
  // nappes profondes des pompes de la Centrale (D916) s'ouvrent de même.
  import { agir, jeu, lignesARepartir } from '../../lib/base.svelte';
  import { nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import { echeance } from './institutions';
  import Materiaux from './Materiaux.svelte';
  import { nombreLignes } from '../../lib/batiments';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { BANNIERES_RECHERCHES } from '../../lib/images';

  // D1332 : au Labo, toutes les recherches ; elles s'y choisissent (Labo au niveau 1 au moins).
  let { vue, batiment }: { vue: VueBase; batiment: 'foreuse' | 'centrale' | 'labo' } = $props();

  const t = textes.jeu.recherches;
  const noms: Record<string, { nom: string; effet: string }> = t.liste;
  const c = jeu.catalogue!;
  const p = c.production.foreuse.profondeur;
  /** D1624 : sans gisement dans la base (D1107), leur recherche ne servirait à rien : elle ne se propose pas. */
  const gisements = $derived((vue.etat.foreuse.gisements ?? []).length > 0);
  const ids = $derived(
    c.production.recherche
      .map((r) => r.id)
      .filter((id) => (gisements || !id.startsWith('gisement')) && (batiment === 'labo' || id.startsWith('nappe') === (batiment === 'centrale'))),
  );
  const faite = (id: string | null | undefined) => !id || vue.etat.recherches.includes(id);
  /** D1768 (Preda, 25/12) : une profondeur ne se montre qu'une fois celle d'avant faite. */
  const recherches = $derived(c.production.recherche.filter((r) => ids.includes(r.id) && (faite(r.avant) || faite(r.id) || vue.etat.recherche?.id === r.id)));
  const avant = (id: string | null | undefined) => c.production.recherche.find((r) => r.id === id)?.avant;

  /** D993 : combien de lignes creusent cette sorte de source (sous-sol ou gisement) à cette profondeur. */
  function lignesA(sousSol: boolean, niveaux: typeof p.sous_sol, m: number): number {
    const tries = [...niveaux].sort((a, b) => a.m - b.m);
    let total = 0;
    for (let l = 0; l < nombreLignes(c, vue, 'foreuse'); l++) {
      const source = vue.etat.foreuse.sources[l] ?? 'sous_sol';
      if ((source === 'sous_sol') !== sousSol) continue;
      const voulue = vue.etat.foreuse.profondeurs?.[l];
      const ici = (tries.find((x) => x.m === voulue && faite(x.recherche)) ?? tries[0])?.m;
      if (ici === m) total++;
    }
    return total;
  }
  const sources = $derived([
    { nom: t.sous_sol, niveaux: [...p.sous_sol].sort((a, b) => a.m - b.m), sousSol: true, chacun: false },
    ...(gisements ? [{ nom: t.gisements, niveaux: [...p.gisement].sort((a, b) => a.m - b.m), sousSol: false, chacun: true }] : []),
  ]);
  const aRepartir = $derived(batiment === 'foreuse' ? lignesARepartir(vue) : 0);
  /** D1332, D1624 : les composants d'une recherche, au Labo d'abord, puis à l'Entrepôt. */
  const composants = (r: (typeof recherches)[number]) =>
    (r.materiaux ?? []).map((m) => ({ ...m, a: (vue.etat.entrepot[`labo:${m.objet}`] ?? 0) + (vue.etat.entrepot[m.objet] ?? 0) }));
  const reunis = (r: (typeof recherches)[number]) => composants(r).every((m) => m.a + 1e-6 >= m.quantite);
  const enCours = $derived(vue.etat.recherche ?? null);
  /** D994 : une recherche se réalise au Chantier, avec des robots ouvriers (ceux de l'inventaire, ou loués à Agency). */
  const niveauChantier = $derived(vue.etat.batiments.chantier?.niveau ?? 0);
  const niveauLabo = $derived(vue.etat.batiments.labo?.niveau ?? 0);
  const robotsLibres = $derived(
    Object.entries(vue.etat.entrepot).reduce((n, [k, q]) => (/^robx_\d+$/.test(k) ? n + Math.floor(Number(q ?? 0)) : n), 0),
  );
  const duree = (d: number) => Math.round(d / (1 + niveauChantier * c.batiments.regles.chantier_vitesse_par_niveau));
  const location = (robots: number) => robots * c.metropole.locations.ouvrier_recherche_tx;
  /** La profondeur qu'ouvre une recherche, lue dans son nom. */
  const profondeur = (id: string): number => Number(/_(\d+)m$/.exec(id)?.[1] ?? 0);
  /** Ce qu'elle creuse : la profondeur, elle, est écrite en grand à côté. */
  const famille = (id: string): string => (id.startsWith('nappe') ? t.nappe : id.startsWith('gisement') ? t.gisements : t.sous_sol);
  /** La teinte de sa carte : l'eau est bleue ; la roche passe du froid au brûlant en descendant. */
  function chaleur(id: string): string {
    if (id.startsWith('nappe')) return '#5aa9ff';
    const m = profondeur(id);
    return m <= 100 ? '#43d1ff' : m <= 200 ? '#5fe0c0' : m <= 350 ? '#ffd36b' : m <= 500 ? '#ffab4a' : m <= 700 ? '#ff7d45' : '#ff5a4a';
  }
  /** Où en est la recherche en cours, en pour cent de sa durée. */
  const avance = (r: (typeof recherches)[number]): number =>
    enCours ? Math.max(2, Math.min(100, 100 - ((enCours.fin - vue.maintenant) / Math.max(1, duree(r.duree_s))) * 100)) : 0;
</script>

<section class="recherches">
  <h3>{batiment === 'labo' ? t.titre_labo : batiment === 'foreuse' ? t.titre_foreuse : t.titre_centrale}</h3>
  {#if batiment === 'foreuse'}
    <!-- D993 : chaque ligne choisit sa profondeur dans ses Réglages ; le plafond est partagé par les lignes qui y
         creusent la même source. -->
    <dl class="sources">
      {#each sources as s (s.nom)}
        {#each s.niveaux.filter((n) => faite(n.recherche) || faite(avant(n.recherche))) as n (n.m)}
          <dt>{s.nom} · {n.m === 0 ? t.surface : remplir(t.a_m, { m: n.m })}</dt>
          <dd>
            {remplir(s.chacun ? t.plafond_chacun : t.plafond, { m3: nombre(n.plafond_m3h), kg: nombre(n.plafond_m3h * p.kg_par_m3) })}
            · {faite(n.recherche) ? remplir(t.lignes, { n: lignesA(s.sousSol, s.niveaux, n.m) }) : t.fermee}
          </dd>
        {/each}
      {/each}
    </dl>
    {#if aRepartir > 0}
      <button class="btn sm repartir" disabled={jeu.occupe} onclick={() => void agir({ type: 'repartir_profondeurs' }, t.reparties)}>
        {remplir(t.repartir, { n: aRepartir })}
      </button>
    {/if}
  {/if}
  <!-- B-LAB, M14 (D1432) : une carte par recherche : son effet, ce qu'elle coûte, ce qui manque. D1562 (Preda, 23/12 :
       « plus jolies, avec une petite bannière pour chaque projet ») : sa bannière, sa profondeur en grand, la teinte de la
       roche qui chauffe en descendant, et l'avancement de celle qui se fait. -->
  <ul>
    {#each recherches as r (r.id)}
      {@const finie = faite(r.id)}
      {@const ici = enCours?.id === r.id}
      {@const loue = r.prix_tx + location(r.robots)}
      {@const ferme = !faite(r.avant)
        ? remplir(t.apres, { nom: noms[r.avant ?? '']?.nom ?? '' })
        : niveauLabo === 0
          ? niveauChantier === 0
            ? t.labo_chantier_requis
            : t.labo_requis
          : niveauChantier === 0
            ? t.chantier_requis
            : enCours !== null
              ? t.une_a_la_fois
              : ''}
      {@const bas = profondeur(r.id)}
      {@const attend = !finie && !ici && !faite(r.avant)}
      <li class:finie class:ici class:attend style:--teinte={chaleur(r.id)}>
        <div class="ban">
          <img src={BANNIERES_RECHERCHES[r.id]} alt="" loading="lazy" />
          <span class="etat-r">
            {#if finie}<Icone trace={SIGNES.coche} taille={13} />{t.faite}{:else if ici}{t.se_fait}{:else if attend}<Icone trace={SIGNES.cadenas} taille={13} />{t.verrouillee}{/if}
          </span>
          <span class="titre-r"><b>{bas ? famille(r.id) : (noms[r.id]?.nom ?? r.id)}</b></span>
          {#if bas}<span class="bas">−{bas}<small>m</small></span>{/if}
          {#if ici && enCours}<span class="avance"><span style:width="{avance(r)}%"></span></span>{/if}
        </div>
        <div class="corps">
        <span class="effet">{noms[r.id]?.effet ?? ''}</span>
        {#if finie}
          <!-- Faite : l'effet suffit, la bannière le dit. -->
        {:else if ici && enCours}
          <em>{remplir(t.en_cours, { temps: echeance(enCours.fin - vue.maintenant) })}</em>
        {:else if !faite(r.avant)}
          <!-- D1624 : une recherche qui en attend une autre se dit en deux lignes : son prix se lira le moment venu. -->
          <em class="wa">{ferme}</em>
        {:else}
          <dl>
            <dt>{t.cout}</dt>
            <dd class:wa={vue.etat.tx < r.prix_tx}>{nombre(r.prix_tx)} {monnaie.sigle}</dd>
            <dt>{t.ouvriers}</dt>
            <dd class:wa={robotsLibres < r.robots}>{remplir(t.sur_libres, { n: r.robots, libres: robotsLibres })}</dd>
            <dt>{t.duree}</dt>
            <dd>{echeance(duree(r.duree_s))}</dd>
          </dl>
          {#if (r.materiaux ?? []).length > 0}
            <p class="titre-mat">{t.composants}</p>
            <Materiaux {vue} liste={composants(r)} />
          {/if}
          {#if ferme}
            <em class="wa">{ferme}</em>
          {:else}
            <div class="lancer">
              <button
                class="btn sm"
                disabled={jeu.occupe || vue.etat.tx < r.prix_tx || robotsLibres < r.robots || !reunis(r)}
                onclick={() => void agir({ type: 'rechercher', recherche: r.id, louer: false }, t.lancee)}
              >
                {remplir(t.lancer_siens, { tx: nombre(r.prix_tx) })}
              </button>
              <button
                class="btn sm ghost"
                disabled={jeu.occupe || vue.etat.tx < loue || !reunis(r)}
                onclick={() => void agir({ type: 'rechercher', recherche: r.id, louer: true }, t.lancee)}
              >
                {remplir(t.lancer_loues, { tx: nombre(loue) })}
              </button>
              {#if vue.etat.tx < r.prix_tx}
                <em class="wa">{remplir(t.manque_tx, { tx: nombre(Math.ceil(r.prix_tx - vue.etat.tx)) })}</em>
              {:else if !reunis(r)}
                <em class="wa">{t.manque_composants}</em>
              {:else if robotsLibres < r.robots}
                <em class="wa">{remplir(t.manque_robots, { n: r.robots - robotsLibres })}</em>
              {/if}
            </div>
          {/if}
        {/if}
        </div>
      </li>
    {/each}
  </ul>
  {#if enCours && !ids.includes(enCours.id)}
    <p class="note">{remplir(t.ailleurs, { nom: noms[enCours.id]?.nom ?? enCours.id })}</p>
  {/if}
</section>

<style>
  .lancer {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    margin-top: auto;
  }
  .repartir {
    justify-self: start;
  }
  .titre-mat {
    margin: 0;
    color: #8fb0d3;
  }
  .recherches {
    display: grid;
    gap: 8px;
    margin-top: 14px;
    padding: 12px 14px;
    border: 1px solid rgba(255, 255, 255, 0.12);
    background: rgba(255, 255, 255, 0.03);
  }
  h3 {
    margin: 0;
    font: 600 12px var(--titre);
    letter-spacing: 0.1em;
    text-transform: uppercase;
  }
  .sources {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 4px 12px;
    margin: 0;
    font-size: 13px;
  }
  .sources dt {
    opacity: 0.75;
  }
  .sources dd {
    margin: 0;
    font-family: var(--mono);
  }
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 300px), 1fr));
    gap: 14px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    flex-direction: column;
    min-width: 0;
    overflow: hidden;
    border: 1px solid color-mix(in srgb, var(--teinte) 30%, rgba(120, 190, 255, 0.12));
    background: linear-gradient(180deg, color-mix(in srgb, var(--teinte) 7%, rgba(4, 10, 22, 0.9)), rgba(4, 10, 22, 0.9) 70%);
    font-size: 13px;
    transition: border-color 0.2s;
  }
  li:hover {
    border-color: color-mix(in srgb, var(--teinte) 65%, transparent);
  }
  .ban {
    position: relative;
    height: 112px;
    overflow: hidden;
    border-bottom: 2px solid var(--teinte);
    background: #02060e;
  }
  .ban img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    filter: saturate(0.55) contrast(1.1) brightness(0.8);
    transition: transform 0.6s ease;
  }
  li:hover .ban img {
    transform: scale(1.05);
  }
  /* La teinte de la profondeur, et l'ombre qui rend le titre lisible sur toutes les photos. */
  .ban::after {
    content: '';
    position: absolute;
    inset: 0;
    background:
      linear-gradient(0deg, rgba(2, 6, 14, 0.94), rgba(2, 6, 14, 0.25) 60%, rgba(2, 6, 14, 0.45)),
      linear-gradient(100deg, color-mix(in srgb, var(--teinte) 38%, transparent), transparent 75%);
  }
  .titre-r,
  .bas,
  .etat-r,
  .avance {
    position: absolute;
    z-index: 1;
  }
  .titre-r {
    left: 14px;
    right: 120px;
    bottom: 10px;
  }
  .titre-r b {
    font: 700 17px/1.15 var(--titre);
    letter-spacing: 0.04em;
    color: #f2f8ff;
    text-shadow: 0 1px 6px rgba(0, 0, 0, 0.9);
  }
  .bas {
    right: 12px;
    bottom: 6px;
    font: 700 34px/1 var(--titre);
    color: var(--teinte);
    text-shadow: 0 0 18px color-mix(in srgb, var(--teinte) 45%, transparent), 0 1px 4px rgba(0, 0, 0, 0.9);
    font-variant-numeric: tabular-nums;
  }
  .bas small {
    margin-left: 2px;
    font-size: 15px;
  }
  .etat-r {
    top: 10px;
    left: 14px;
    display: flex;
    align-items: center;
    gap: 6px;
    font: 700 11px var(--titre);
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: #cfe0f2;
    text-shadow: 0 1px 4px rgba(0, 0, 0, 0.95);
  }
  .avance {
    left: 0;
    right: 0;
    bottom: 0;
    height: 4px;
    background: rgba(2, 6, 14, 0.8);
  }
  .avance span {
    display: block;
    height: 100%;
    background: var(--teinte);
    box-shadow: 0 0 10px var(--teinte);
  }
  .corps {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 10px;
    padding: 12px 14px 14px;
  }
  li .effet {
    font-size: 14px;
    line-height: 1.4;
    color: #c4d5e8;
  }
  li.finie .etat-r {
    color: #5be49b;
  }
  li.finie .ban {
    border-bottom-color: #5be49b;
  }
  li.ici {
    border-color: var(--teinte);
    box-shadow: 0 0 22px color-mix(in srgb, var(--teinte) 22%, transparent);
  }
  li.ici .etat-r {
    color: var(--teinte);
  }
  li.attend .ban img {
    filter: grayscale(0.9) brightness(0.5);
  }
  li.attend .bas {
    opacity: 0.6;
  }
  li dl {
    display: grid;
    grid-template-columns: repeat(3, auto);
    grid-template-rows: auto auto;
    grid-auto-flow: column;
    justify-content: space-between;
    gap: 2px 12px;
    margin: 0;
    padding: 8px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.12);
    border-bottom: 1px solid rgba(120, 190, 255, 0.12);
  }
  li dt {
    font-size: 12px;
    color: #8fb0d3;
  }
  li dd {
    margin: 0;
    font: 700 15px var(--titre);
    color: #e8f3ff;
    white-space: nowrap;
  }
  li dd.wa {
    color: #ffb547;
  }
  @media (prefers-reduced-motion: reduce) {
    .ban img,
    li:hover .ban img {
      transform: none;
      transition: none;
    }
  }
  :global(.fd.etroit) .lancer .btn {
    flex: 1 1 100%;
    height: auto;
    min-height: 44px;
    white-space: normal;
  }
  :global(.fd.etroit) .sources {
    grid-template-columns: minmax(0, 1fr);
    gap: 0;
  }
  :global(.fd.etroit) .sources dd {
    margin-bottom: 6px;
  }
  em {
    font: normal 12px var(--mono);
  }
  .wa {
    color: #ffb547;
  }
  .note {
    margin: 0;
    font-size: 12px;
    opacity: 0.75;
  }
</style>
