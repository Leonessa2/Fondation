<script lang="ts">
  // Les recherches et la profondeur (D988 ; Jonathan, R12) : chaque source de l'Excavation travaille à sa plus grande
  // profondeur ouverte, sous un plafond en m³/h ; une recherche (payée, une durée, une à la fois) creuse plus bas. Les
  // nappes profondes des pompes de la Centrale (D916) s'ouvrent de même.
  import { agir, jeu } from '../../lib/base.svelte';
  import { nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import { echeance } from './institutions';

  let { vue, batiment }: { vue: VueBase; batiment: 'foreuse' | 'centrale' } = $props();

  const t = textes.jeu.recherches;
  const noms: Record<string, { nom: string; effet: string }> = t.liste;
  const c = jeu.catalogue!;
  const p = c.production.foreuse.profondeur;
  const ids = $derived(batiment === 'foreuse' ? ['sous_sol_100m', 'gisement_50m'] : ['nappe_a_50m', 'nappe_a_500m']);
  const recherches = $derived(c.production.recherche.filter((r) => ids.includes(r.id)));
  const faite = (id: string | null | undefined) => !id || vue.etat.recherches.includes(id);

  /** La profondeur où travaille une source : la plus grande ouverte. */
  function profondeur(niveaux: typeof p.sous_sol) {
    return [...niveaux].filter((n) => faite(n.recherche)).sort((a, b) => b.m - a.m)[0];
  }
  const sousSol = $derived(profondeur(p.sous_sol));
  const gisement = $derived(profondeur(p.gisement));
  const enCours = $derived(vue.etat.recherche ?? null);
</script>

<section class="recherches">
  <h3>{batiment === 'foreuse' ? t.titre_foreuse : t.titre_centrale}</h3>
  {#if batiment === 'foreuse'}
    <dl class="sources">
      {#if sousSol}
        <dt>{t.sous_sol}</dt>
        <dd>{remplir(t.a_m, { m: sousSol.m })} · {remplir(t.plafond, { m3: nombre(sousSol.plafond_m3h), kg: nombre(sousSol.plafond_m3h * p.kg_par_m3) })}</dd>
      {/if}
      {#if gisement}
        <dt>{t.gisements}</dt>
        <dd>{gisement.m === 0 ? t.surface : remplir(t.a_m, { m: gisement.m })} · {remplir(t.plafond_chacun, { m3: nombre(gisement.plafond_m3h), kg: nombre(gisement.plafond_m3h * p.kg_par_m3) })}</dd>
      {/if}
    </dl>
  {/if}
  <ul>
    {#each recherches as r (r.id)}
      {@const finie = faite(r.id)}
      {@const ici = enCours?.id === r.id}
      <li class:finie>
        <div>
          <b>{noms[r.id]?.nom ?? r.id}</b>
          <span>{noms[r.id]?.effet ?? ''}</span>
        </div>
        {#if finie}
          <em class="ok">{t.faite}</em>
        {:else if ici && enCours}
          <em>{remplir(t.en_cours, { temps: echeance(enCours.fin - vue.maintenant) })}</em>
        {:else if !faite(r.avant)}
          <em class="wa">{remplir(t.apres, { nom: noms[r.avant ?? '']?.nom ?? '' })}</em>
        {:else}
          <button
            class="btn sm"
            disabled={jeu.occupe || enCours !== null || vue.etat.tx < r.prix_tx}
            onclick={() => void agir({ type: 'rechercher', recherche: r.id }, t.lancee)}
          >
            {remplir(t.lancer, { tx: nombre(r.prix_tx), temps: echeance(r.duree_s) })}
          </button>
        {/if}
      </li>
    {/each}
  </ul>
  {#if enCours && !ids.includes(enCours.id)}
    <p class="note">{remplir(t.ailleurs, { nom: noms[enCours.id]?.nom ?? enCours.id })}</p>
  {/if}
</section>

<style>
  .recherches {
    display: grid;
    gap: 8px;
    margin-top: 14px;
    padding: 12px 14px;
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 8px;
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
    gap: 8px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    gap: 12px;
    align-items: center;
    justify-content: space-between;
    font-size: 13px;
  }
  li div {
    display: grid;
    gap: 2px;
  }
  li span {
    font-size: 12px;
    opacity: 0.75;
  }
  li.finie b {
    opacity: 0.75;
  }
  em {
    font: normal 12px var(--mono);
    white-space: nowrap;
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
