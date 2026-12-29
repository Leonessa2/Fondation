<script lang="ts">
  // D2052 : annoncer une absence : ni abandon, ni attaque d'un autre joueur jusqu'au retour. Un second toucher confirme.
  import { agir, jeu } from '../../lib/base.svelte';
  import { remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';

  const t = textes.jeu.vacances;
  const regles = $derived(jeu.catalogue?.metropole.peuplement.vacances);
  let ouvert = $state(false);
  let jours = $state(7);
</script>

{#if regles}
  {#if ouvert}
    <div class="vacances">
      <label><span>{t.duree}</span><b>{remplir(t.jours, { n: jours })}</b>
        <input type="range" min={regles.jours_min} max={regles.jours_max} step="1" bind:value={jours} />
      </label>
      <p>{t.effet}</p>
      <button class="btn bloc" disabled={jeu.occupe} onclick={() => void agir({ type: 'partir_en_vacances', jours }, t.parti)}>{t.partir}</button>
      <button class="btn ghost bloc" onclick={() => (ouvert = false)}>{t.rester}</button>
    </div>
  {:else}
    <button class="btn ghost bloc" onclick={() => (ouvert = true)}>{t.ouvrir}</button>
  {/if}
{/if}

<style>
  .vacances {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  label {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 6px;
  }
  input {
    grid-column: 1 / -1;
    width: 100%;
    accent-color: #43d1ff;
  }
  p {
    margin: 0;
    font-size: 13px;
    line-height: 1.45;
    color: #c9dbef;
  }
</style>
