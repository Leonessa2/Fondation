<script lang="ts">
  // D1170 (Preda, 17/12 : « les joueurs peuvent aider à réparer en envoyant une flotte de vaisseaux réparateurs pour
  // agir comme des robots ouvriers, mais il faut aussi avoir des plaques en soute ») : dans le Chantier d'une structure
  // d'État, les flottes du colon qui ont des Réparateurs : celles arrêtées sur place se mettent au Chantier, celles qui
  // y travaillent se rappellent.
  import { agir, jeu } from '../../lib/base.svelte';
  import { estA, nomFlotte } from '../../lib/flottes';
  import { nombre, remplir } from '../../lib/format';
  import { voirStructureSurCarte } from '../../lib/lieu-carte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue, cible, point, abimee }: { vue: VueBase; cible: string; point: [number, number] | null; abimee: boolean } = $props();
  const t = textes.jeu.chantier_etat;
  const r = jeu.catalogue!.capitale.ateliers_capitale.reparateurs;

  const reparatrices = $derived(
    vue.etat.flottes
      .map((f, n) => ({ f, n, reparateurs: f.vaisseaux.filter((v) => v.modele === r.vaisseau).length }))
      .filter((x) => x.reparateurs > 0),
  );
  const auChantier = $derived(reparatrices.filter((x) => x.f.chantier === cible));
  const surPlace = $derived(reparatrices.filter((x) => !x.f.chantier && point !== null && estA(x.f, point)));

  // D1441 : une flotte de Réparateurs ailleurs : la carte s'ouvre sur ce lieu, d'où on l'envoie.
  const libre = $derived(reparatrices.find((x) => !x.f.chantier && !x.f.trajet) ?? null);

  async function reparer(n: number) {
    await agir({ type: 'reparer_structure', flotte: n, cible }, remplir(t.colon_fait, { flotte: nomFlotte(vue, n) }));
  }
  async function rappeler(n: number) {
    await agir({ type: 'quitter_chantier', flotte: n }, remplir(t.colon_rappelee, { flotte: nomFlotte(vue, n) }));
  }
</script>

<!-- D1432 (audit, O8) : rien quand la structure est intacte et qu'aucune flotte n'y travaille. -->
{#if abimee || auChantier.length > 0}
<div class="colon">
  <b>{t.colon_titre}</b>
  {#each auChantier as x (x.n)}
    <p>
      <span>{remplir(t.colon_au_travail, { flotte: nomFlotte(vue, x.n), n: x.reparateurs })}</span>
      <button class="btn" disabled={jeu.occupe} onclick={() => void rappeler(x.n)}>{t.colon_rappeler}</button>
    </p>
  {/each}
  {#each surPlace as x (x.n)}
    <p>
      <span>{remplir(t.colon_sur_place, { flotte: nomFlotte(vue, x.n), n: x.reparateurs, q: nombre(Math.floor(x.f.soute.plaque ?? 0)), c: nombre(r.carburant_kg_h * x.reparateurs) })}</span>
      <button class="btn plein" disabled={jeu.occupe || !abimee || (x.f.soute.plaque ?? 0) < 1} onclick={() => void reparer(x.n)}>{t.colon_reparer}</button>
    </p>
  {/each}
  {#if auChantier.length === 0 && surPlace.length === 0}
    <p class="discret">
      <span>{t.colon_aide}</span>
      {#if libre && point !== null}{@const n = libre.n}<button class="btn sm" onclick={() => voirStructureSurCarte(cible, n)}>{remplir(t.colon_envoyer, { flotte: nomFlotte(vue, n) })}</button>{/if}
    </p>
  {/if}
</div>
{/if}

<style>
  .colon {
    display: grid;
    gap: 4px;
    margin-top: 8px;
    font-size: 13px;
  }
  .colon p {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    margin: 0;
  }
  .discret {
    color: #8fa5bd;
  }
</style>
