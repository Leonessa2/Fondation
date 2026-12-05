<script lang="ts">
  // Le stockage d'un bâtiment (D546, D547) : sa zone de cases, et ce qu'on peut y ranger. On n'y
  // range que ce qui lui est destiné ; l'Entrepôt prend tout.
  import { jeu } from '../../lib/base.svelte';
  import { nombre, remplir } from '../../lib/format';
  import { montre } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { VueBase } from '../../types/VueBase';
  import ZoneStockage from './ZoneStockage.svelte';

  let { vue, batiment }: { vue: VueBase; batiment: IdBatiment } = $props();

  const t = textes.jeu.stockage;
  const accepte: Record<string, string> = t.accepte;
  const s = $derived(vue.batiments.find((b) => b.id === batiment)?.stockage ?? null);
  /** Le Chantier raccourcit les améliorations de toute la base. */
  const reduction = $derived.by(() => {
    const r = jeu.catalogue!.batiments.regles;
    const niveau = vue.etat.batiments.chantier?.niveau ?? 0;
    return Math.min(r.chantier_reduction_max, niveau * r.chantier_reduction_par_niveau) * 100;
  });
  const contenu = $derived(s ? Object.entries(s.contenu).map(([o, q]): [string, number] => [o, q ?? 0]) : []);
</script>

{#if s}
  <div class="stockage">
    <ZoneStockage
      {contenu}
      charge={s.poids_kg}
      capacite={s.capacite_kg}
      aide={accepte[batiment] ?? ''}
      encadre={montre('batiment:stockage')}
      titre={false}
    />
    <p class="note">
      {accepte[batiment] ?? ''}
      {#if batiment === 'chantier'}<br />{remplir(t.chantier, { n: nombre(reduction) })}{/if}
    </p>
  </div>
{/if}

<style>
  .stockage {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .note {
    flex: none;
    margin: 0;
  }
</style>
