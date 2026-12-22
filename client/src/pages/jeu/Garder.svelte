<script lang="ts">
  // D1611 : « Garder en stock » : le Bras chargeur refait ce produit tout seul quand il en reste la moitié. Sans bras, rien.
  import { agir, jeu, nomObjet } from '../../lib/base.svelte';
  import type { AvecFile } from '../../lib/ateliers';
  import { nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue, batiment, recette, sortie, depart }: { vue: VueBase; batiment: AvecFile; recette: string; sortie: string; depart: number } = $props();

  const t = textes.jeu.atelier;
  const bras = $derived(vue.etat.modules?.[batiment]?.includes(jeu.catalogue!.production.file_ateliers.bras) ?? false);
  const consigne = $derived((vue.etat[batiment].consignes ?? []).find((c) => c.recette === recette));
  /** La quantité saisie, pour cette recette seulement. */
  let saisie = $state<{ recette: string; n: number } | null>(null);
  const garde = $derived(saisie?.recette === recette ? saisie.n : (consigne?.stock ?? depart));

  function garder() {
    void agir({ type: 'garder_en_stock', batiment, recette, stock: garde }, remplir(t.consigne_prise, { n: nombre(garde), nom: nomObjet(sortie) }));
    saisie = null;
  }
</script>

{#if bras}
  <form class="garder" onsubmit={(ev) => (ev.preventDefault(), garder())}>
    <label for="garder-{batiment}">{t.garder}</label>
    <input
      id="garder-{batiment}"
      type="number"
      min="1"
      max="1000000"
      value={garde}
      onchange={(ev) => (saisie = { recette, n: Math.min(1_000_000, Math.max(1, Math.round(Number(ev.currentTarget.value) || 1))) })}
    />
    <button class="btn sm" disabled={jeu.occupe || consigne?.stock === garde}>{consigne ? t.garder_changer : t.garder_ok}</button>
    <small>{t.garder_aide}</small>
  </form>
{/if}

<style>
  .garder {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 10px;
    padding-top: 12px;
    border-top: 1px solid rgba(120, 190, 255, 0.1);
    font-size: 14px;
    color: #c9dbef;
  }
  .garder input {
    width: 80px;
    height: 32px;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: rgba(4, 10, 22, 0.8);
    color: #e8f3ff;
    font: 15px var(--mono);
    text-align: center;
  }
  .garder small {
    flex: 1 1 200px;
    font-size: 13px;
    color: #8fb0d3;
  }
  :global(.fd.etroit) :is(.btn, input) {
    min-height: 44px;
  }
</style>
