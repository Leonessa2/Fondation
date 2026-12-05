<script lang="ts">
  // Le stockage d'un bâtiment (D546) : ce qu'il contient, sur ce qu'il peut contenir. On n'y range
  // que ce qui lui est destiné ; l'Entrepôt prend tout.
  import { jeu, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { nombre, poids, remplir } from '../../lib/format';
  import { montre } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { VueBase } from '../../types/VueBase';

  let { vue, batiment }: { vue: VueBase; batiment: IdBatiment } = $props();

  const t = textes.jeu.stockage;
  const accepte: Record<string, string> = t.accepte;
  const s = $derived(vue.batiments.find((b) => b.id === batiment)?.stockage ?? null);
  const pct = $derived(s && s.capacite_kg > 0 ? (s.poids_kg / s.capacite_kg) * 100 : 0);
  const couleur = $derived(pct > 100 ? '#ff6b6b' : pct > 90 ? '#ffb547' : '#43d1ff');
  /** Le Chantier raccourcit les améliorations de toute la base. */
  const reduction = $derived.by(() => {
    const r = jeu.catalogue!.batiments.regles;
    const niveau = vue.etat.batiments.chantier?.niveau ?? 0;
    return Math.min(r.chantier_reduction_max, niveau * r.chantier_reduction_par_niveau) * 100;
  });
  const contenu = $derived(
    s ? Object.entries(s.contenu).map(([objet, q]) => `${nomObjet(objet)} (${quantiteCourte(objet, q ?? 0)})`) : [],
  );
</script>

{#if s}
  <div class="stockage" class:encadre={montre('batiment:stockage')}>
    <p class="ligne">
      <span class="lab">{t.titre}</span>
      <span class="fil"><span style:width="{Math.min(100, pct)}%" style:background={couleur}></span></span>
      <span class="mono">{nombre(pct)} %</span>
    </p>
    <p class="note">
      <span class="mono">{poids(s.poids_kg)} / {poids(s.capacite_kg)}</span>
      · {accepte[batiment] ?? ''}
      {#if batiment !== 'entrepot' && contenu.length > 0}<br />{remplir(t.contient, { liste: contenu.join(', ') })}{/if}
      {#if batiment === 'chantier'}<br />{remplir(t.chantier, { n: nombre(reduction) })}{/if}
    </p>
  </div>
{/if}

<style>
  .stockage {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .ligne {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .lab {
    width: 150px;
    flex: none;
    white-space: nowrap;
  }
  .fil {
    flex: 1;
    height: 6px;
    background: rgba(120, 190, 255, 0.14);
  }
  .fil span {
    display: block;
    height: 100%;
    transition: width 0.6s;
  }
  .ligne .mono {
    width: 52px;
    font: 13px var(--mono);
    color: #e8f3ff;
    text-align: right;
  }
  .note .mono {
    font: 12px var(--mono);
    color: #7fe8ff;
  }
</style>
