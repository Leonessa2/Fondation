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
  const recherches = $derived(c.production.recherche.filter((r) => ids.includes(r.id)));
  const faite = (id: string | null | undefined) => !id || vue.etat.recherches.includes(id);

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
</script>

<section class="recherches">
  <h3>{batiment === 'labo' ? t.titre_labo : batiment === 'foreuse' ? t.titre_foreuse : t.titre_centrale}</h3>
  {#if batiment === 'foreuse'}
    <!-- D993 : chaque ligne choisit sa profondeur dans ses Réglages ; le plafond est partagé par les lignes qui y
         creusent la même source. -->
    <p class="note">{t.choix_ligne}</p>
    <dl class="sources">
      {#each sources as s (s.nom)}
        {#each s.niveaux as n (n.m)}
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
  <!-- B-LAB, M14 (D1432) : une carte par recherche : son effet, ce qu'elle coûte, ce qui manque. -->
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
      <li class:finie class:ici>
        <b>{noms[r.id]?.nom ?? r.id}</b>
        <span class="effet">{noms[r.id]?.effet ?? ''}</span>
        {#if finie}
          <em class="ok">{t.faite}</em>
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
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 280px), 1fr));
    align-items: start;
    gap: 10px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-width: 0;
    padding: 12px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(4, 10, 22, 0.6);
    font-size: 13px;
  }
  li b {
    font: 600 15px var(--corps);
    color: #e8f3ff;
  }
  li .effet {
    color: #a9bfd8;
  }
  li.ici {
    border-color: rgba(67, 209, 255, 0.55);
  }
  li.finie {
    border-color: rgba(91, 228, 155, 0.35);
  }
  li dl {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: 3px 12px;
    margin: 0;
  }
  li dt {
    color: #8fb0d3;
  }
  li dd {
    margin: 0;
    font-family: var(--mono);
    text-align: right;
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
  .ok {
    color: #5be49b;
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
