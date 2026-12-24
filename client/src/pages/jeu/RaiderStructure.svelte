<script lang="ts">
  // D1821 (Preda, 23/12 : « les Raiders auraient ainsi des cibles faciles et des cibles difficiles ») : une structure de l'État
  // d'une autre planète, vue d'un colon : son état, son système contre-mesure, et la salve du Lance-missiles d'un Raider dont
  // une flotte est en escale là-bas.
  import { api } from '../../lib/api';
  import { demander, jeu } from '../../lib/base.svelte';
  import { nombre, remplir } from '../../lib/format';
  import { gen } from '../../lib/missiles';
  import { ouvrirSalve, seRejoue, tirerEtMontrer } from '../../lib/salves';
  import { nomStructure } from '../../lib/villes';
  import textes from '../../textes/fr.json';
  import type { CibleVue } from '../../types/CibleVue';
  import type { VueBase } from '../../types/VueBase';
  import Salve from './Salve.svelte';

  let {
    vue,
    planete,
    structure,
    cible,
    observee,
  }: {
    vue: VueBase;
    planete: string;
    structure: string;
    cible: CibleVue;
    /** Une de mes flottes est en escale sur cette planète. */
    observee: boolean;
  } = $props();

  const t = textes.jeu.raid;
  const fiche = $derived(jeu.catalogue!.flottes.combat.missiles.cibles.find((c) => c.sorte === cible.sorte));
  const protection = $derived(!fiche || fiche.places === 0 ? t.structure_nue : cible.armee ? t.structure_armee : t.structure_vide);
  const debout = $derived(cible.etat_pct > 0);
  const auPlancher = $derived(fiche !== undefined && cible.etat_pct <= fiche.plancher_pct + 1e-6);
  const raider = $derived(vue.etat.ligue === 'raider' && vue.etat.installes.includes('lance_missiles') && observee && vue.grade === 'major');
  const derniere = $derived.by(() => {
    const m = vue.etat.journal.filter((x) => x.quoi.type === 'structure_frappee' && x.quoi.structure === structure && x.quoi.planete === planete).at(-1);
    return m && m.quoi.type === 'structure_frappee' && m.instant === vue.etat.frappe_le ? m.quoi : null;
  });
  const tirer = (generation: number) =>
    void tirerEtMontrer(() => demander(async () => (await api.frapperStructure({ planete, structure, generation })).base, remplir(t.salve_partie, { cible: nomStructure(structure, planete) })));
</script>

{#if debout}
  <p class="defense">
    <span>{remplir(t.etat_structure, { pct: nombre(cible.etat_pct) })}</span>
    <span class:armee={cible.armee}>{protection}</span>
  </p>
  {#if raider}
    {#if auPlancher}
      <p class="note">{t.structure_plancher}</p>
    {:else}
      <Salve {vue} cibles={[{ libelle: t.frapper_structure, tirer }]} effet={(g) => remplir(t.effet_structure, { pct: nombre(fiche?.pct[g - 1] ?? 0, 1) })} />
    {/if}
  {/if}
  {#if derniere}
    <p class="note">
      {remplir(t.derniere_structure, { n: derniere.issue.tires, gen: ` ${gen(derniere.issue.generation)}`, i: derniere.issue.interceptes, pct: nombre(derniere.issue.structure_pct, 1) })}
      {#if seRejoue(derniere)}<button class="btn sm ghost" onclick={() => ouvrirSalve(vue, derniere)}>{t.salve.revoir}</button>{/if}
    </p>
  {/if}
{/if}

<style>
  p {
    margin: 0;
  }
  .defense {
    display: flex;
    flex-wrap: wrap;
    gap: 2px 10px;
    font-size: 13px;
  }
  .armee {
    color: #ffb547;
  }
  .note .btn {
    display: block;
    margin-top: 8px;
  }
  .note {
    color: #9fb6cf;
    font-size: 12px;
  }
</style>
