<script lang="ts">
  // D1432 (audit, O7) : les deux gestes d'un gérant sur ce qu'une structure d'État garde à l'Entrepôt : renvoyer une
  // unité, en installer une. Chaque bouton dit quoi ; éteint, il dit pourquoi. Bastions, Superviseurs, villes.
  import { jeu } from '../../lib/base.svelte';
  import textes from '../../textes/fr.json';

  let {
    sorte,
    enPlace,
    auDepot,
    onrenvoyer,
    oninstaller,
  }: {
    sorte: 'robots' | 'tourelles' | 'escouades';
    enPlace: number;
    auDepot: number;
    onrenvoyer: () => void;
    oninstaller: () => void;
  } = $props();

  const t = $derived(textes.jeu.gestion_etat.gestes[sorte]);
</script>

<span class="gestes">
  <button class="btn sm ghost" disabled={jeu.occupe || enPlace < 1} onclick={onrenvoyer}>{enPlace < 1 ? t.rien_en_place : t.renvoyer}</button>
  <button class="btn sm" disabled={jeu.occupe || auDepot < 1} onclick={oninstaller}>{auDepot < 1 ? t.rien_au_depot : t.installer}</button>
</span>

<style>
  .gestes {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  @media (max-width: 900px) {
    .gestes .btn {
      flex: 1 1 220px;
      height: auto;
      min-height: 44px;
      white-space: normal;
    }
  }
</style>
