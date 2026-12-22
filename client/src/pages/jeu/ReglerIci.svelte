<script lang="ts">
  // D1432 : quand « À faire » peut se régler sur place, le bouton le fait : ici, charger la Centrale à sec avec le
  // combustible de l'Entrepôt, dans l'ordre où elle les brûle. D1521 : ou finir la course d'une flotte arrivée.
  import { arrivees } from '../../lib/arrivees';
  import { chargerMinerai } from '../../lib/remedes';
  import { type Alerte, combustibleEnReserve } from '../../lib/batiments';
  import { agir, jeu, nomObjet } from '../../lib/base.svelte';
  import { nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue, alerte }: { vue: VueBase; alerte: Alerte } = $props();

  const t = textes.jeu.resume;
  const charge = $derived(
    alerte.texte === textes.jeu.alertes.combustible_vide || alerte.cle === 'combustible_bas' ? combustibleEnReserve(vue) : null,
  );
  /** D1543 : une équipe de maintenance au repos : la brèche, la panne ou les dégâts se réparent d'ici. */
  const equipe = $derived(
    (alerte.cle === 'degats' || alerte.cle?.startsWith('breche:')) && vue.etat.commandement.maintenance.length > 0 && !vue.etat.commandement.reparation,
  );
  const arrivee = $derived(alerte.cle?.startsWith('arrivee:') ? arrivees(vue).find((a) => `arrivee:${a.numero}` === alerte.cle) : undefined);
</script>

{#if alerte.cle === 'raffinerie_attend'}
  {#each chargerMinerai(vue, jeu.catalogue!) as r (r.bouton)}
    <button class="btn sm plein" disabled={jeu.occupe} onclick={r.agir}>{textes.jeu.alertes.charger}</button>
  {/each}
{/if}
{#if equipe}
  <button class="btn sm plein" disabled={jeu.occupe} onclick={() => void agir({ type: 'reparer_base' })}>{textes.jeu.page_batiment.conseils.breche_envoyer}</button>
{/if}
{#if arrivee}
  <button class="btn sm plein" disabled={jeu.occupe} onclick={() => void arrivee!.faire()}>{arrivee.libelle}</button>
{/if}

{#if charge}
  <button class="btn sm plein" disabled={jeu.occupe} onclick={() => void agir({ type: 'ajouter_combustible', ...charge! }, t.charge)}>
    {remplir(t.charger, { kg: nombre(charge.kg), quoi: nomObjet(charge.combustible).toLowerCase() })}
  </button>
{/if}
