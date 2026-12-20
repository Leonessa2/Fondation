<script lang="ts">
  // Les recherches et la profondeur (D988 ; Preda, R12) : chaque source de l'Excavation travaille à sa plus grande
  // profondeur ouverte, sous un plafond en m³/h ; une recherche (payée, une durée, une à la fois) creuse plus bas. Les
  // nappes profondes des pompes de la Centrale (D916) s'ouvrent de même.
  import { agir, jeu } from '../../lib/base.svelte';
  import { nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import { echeance } from './institutions';
  import { nombreLignes } from '../../lib/batiments';

  // D1332 : au Labo, toutes les recherches ; elles s'y choisissent (Labo au niveau 1 au moins).
  let { vue, batiment }: { vue: VueBase; batiment: 'foreuse' | 'centrale' | 'labo' } = $props();

  const t = textes.jeu.recherches;
  const noms: Record<string, { nom: string; effet: string }> = t.liste;
  const c = jeu.catalogue!;
  const p = c.production.foreuse.profondeur;
  const ids = $derived(
    batiment === 'labo' ? c.production.recherche.map((r) => r.id) : batiment === 'foreuse' ? ['sous_sol_100m', 'gisement_50m'] : ['nappe_a_50m', 'nappe_a_500m'],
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
    { nom: t.gisements, niveaux: [...p.gisement].sort((a, b) => a.m - b.m), sousSol: false, chacun: true },
  ]);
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
        {:else if niveauLabo === 0}
          <em class="wa">{t.labo_requis}</em>
        {:else if niveauChantier === 0}
          <em class="wa">{t.chantier_requis}</em>
        {:else}
          <div class="lancer">
            <small>{remplir(t.au_chantier, { n: r.robots, libres: robotsLibres, temps: echeance(duree(r.duree_s)) })}</small>
            <button
              class="btn sm"
              disabled={jeu.occupe || enCours !== null || vue.etat.tx < r.prix_tx || robotsLibres < r.robots}
              onclick={() => void agir({ type: 'rechercher', recherche: r.id, louer: false }, t.lancee)}
            >
              {remplir(t.lancer_siens, { tx: nombre(r.prix_tx) })}
            </button>
            <button
              class="btn sm ghost"
              disabled={jeu.occupe || enCours !== null || vue.etat.tx < r.prix_tx + location(r.robots)}
              onclick={() => void agir({ type: 'rechercher', recherche: r.id, louer: true }, t.lancee)}
            >
              {remplir(t.lancer_loues, { tx: nombre(r.prix_tx + location(r.robots)) })}
            </button>
          </div>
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
    display: grid;
    justify-items: end;
    gap: 4px;
  }
  .lancer small {
    color: #9fb6cf;
    font-size: 11px;
    text-align: right;
  }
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
