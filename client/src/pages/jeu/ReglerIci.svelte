<script lang="ts">
  // D1432 : quand « À faire » peut se régler sur place, le bouton le fait : ici, charger la Centrale à sec avec le
  // combustible de l'Entrepôt, dans l'ordre où elle les brûle. D1521 : ou finir la course d'une flotte arrivée.
  import { arrivees } from '../../lib/arrivees';
  import type { Alerte } from '../../lib/batiments';
  import { agir, enStock, jeu, nomObjet } from '../../lib/base.svelte';
  import { nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue, alerte }: { vue: VueBase; alerte: Alerte } = $props();

  const t = textes.jeu.resume;
  const place = $derived(Math.max(0, vue.bilan.capacite_combustible_kg - vue.bilan.stock_combustible_kg));
  const charge = $derived.by(() => {
    if (alerte.texte !== textes.jeu.alertes.combustible_vide && alerte.cle !== 'combustible_bas') return null;
    const combustible = vue.etat.centrale.priorites.find((c) => enStock(c) >= 1);
    return combustible === undefined || place < 1 ? null : { combustible, kg: Math.floor(Math.min(enStock(combustible), place)) };
  });
  const arrivee = $derived(alerte.cle?.startsWith('arrivee:') ? arrivees(vue).find((a) => `arrivee:${a.numero}` === alerte.cle) : undefined);
</script>

{#if arrivee}
  <button class="btn sm plein" disabled={jeu.occupe} onclick={() => void arrivee!.faire()}>{arrivee.libelle}</button>
{/if}

{#if charge}
  <button class="btn sm plein" disabled={jeu.occupe} onclick={() => void agir({ type: 'ajouter_combustible', ...charge! }, t.charge)}>
    {remplir(t.charger, { kg: nombre(charge.kg), quoi: nomObjet(charge.combustible).toLowerCase() })}
  </button>
{/if}
