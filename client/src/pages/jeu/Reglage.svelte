<script lang="ts">
  // Les chiffres d'un bâtiment (fiche technique), lus dans le bilan calculé par le moteur. Ce qui
  // entre et sort se lit dans le circuit de chaque machine (D589, D590).
  import { ligneEnMarche } from '../../lib/faconneuse';
  import { type Portrait } from '../../lib/batiments';
  import { debit, duree, mw, nombre, poids, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  // `partie` (D550) : « fonction » = recette et ce qui entre et sort ; « details » = la fiche technique.
  let {
    vue,
    portrait,
    partie,
    compact = false,
  }: { vue: VueBase; portrait: Portrait; partie: 'fonction' | 'details'; compact?: boolean } = $props();

  const t = textes.jeu.reglage;

  const id = $derived(portrait.id);
  const b = $derived(vue.bilan);
  const machine = $derived(b.machines[id]);

  // --- Chiffres du bâtiment --------------------------------------------------------------------

  type Ligne = { cle: string; valeur: string; ton?: 'wa' | 'ba' };

  const lignes = $derived.by((): Ligne[] => {
    const f = portrait.fiche;
    const rangs: Ligne[] = [];
    if (machine) {
      const unite = id === 'faconneuse' ? (ligneEnMarche(vue) !== null ? t.unite_coulees : t.unite_pieces) : 'kg/h';
      rangs.push({ cle: t.capacite, valeur: `${nombre(machine.capacite_h, machine.capacite_h < 10 ? 1 : 0)} ${unite}` });
    }
    if (id === 'entrepot') {
      rangs.push({ cle: t.poids, valeur: `${poids(b.entrepot_kg)} / ${poids(b.entrepot_capacite_kg)}` });
      rangs.push({ cle: t.variation, valeur: debit(b.entrepot_kg_h, 'kg') });
      if (b.entrepot_kg_h > 1e-6 && b.entrepot_kg < b.entrepot_capacite_kg) {
        const secondes = ((b.entrepot_capacite_kg - b.entrepot_kg) / b.entrepot_kg_h) * 3600;
        rangs.push({ cle: t.plein_dans, valeur: duree(secondes) });
      }
      if (b.entrepot_surcharge_pct > 0) {
        rangs.push({ cle: t.surcharge, valeur: `+${nombre(b.entrepot_surcharge_pct)} %`, ton: b.entrepot_bloque ? 'ba' : 'wa' });
      }
    }
    if (id === 'commandement') {
      rangs.push({ cle: t.cpu_base, valeur: `${b.cpu_utilise} / ${b.cpu_total}`, ton: b.cpu_utilise > b.cpu_total ? 'ba' : undefined });
      rangs.push({
        cle: t.robots_actifs,
        valeur: `${b.robots_actifs} / ${vue.etat.foreuse.robots.length}`,
        ton: b.robots_actifs < vue.etat.foreuse.robots.length ? 'wa' : undefined,
      });
    }
    rangs.push({ cle: t.energie, valeur: mw(f.consommation_mw) });
    if (f.consommation_suivante_mw !== undefined) {
      rangs.push({ cle: t.energie_suivante, valeur: mw(f.consommation_suivante_mw) });
    }
    rangs.push({
      cle: t.cpu,
      valeur: f.cpu_suivant !== f.cpu ? remplir(t.puis, { avant: f.cpu, apres: f.cpu_suivant }) : String(f.cpu),
    });
    return rangs;
  });

</script>

<div class="reglage" class:compact>
{#if partie === 'fonction'}
  <!-- Le plan et le nombre voulu se choisissent dans l'Atelier (D572). -->

  <!-- Ce qui entre et sort se lit dans le circuit de chaque machine (D589, D590). -->

{:else}
  <dl class="kvl lignes">
    {#each lignes as ligne (ligne.cle)}
      <dt>{ligne.cle}</dt>
      <dd class={ligne.ton}>{ligne.valeur}</dd>
    {/each}
  </dl>

{/if}
</div>

<style>
  .reglage {
    display: flex;
    flex-direction: column;
    gap: 12px;
    max-width: 860px;
  }

  .lignes {
    padding: 10px 14px;
    background: rgba(255, 255, 255, 0.025);
    border: 1px solid rgba(120, 190, 255, 0.14);
  }

</style>
