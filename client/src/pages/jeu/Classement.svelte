<script lang="ts">
  // Le classement des colons, par points (ce qui a été construit).
  import { onMount } from 'svelte';
  import { api } from '../../lib/api';
  import { nombre } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { LigneClassement } from '../../types/LigneClassement';

  const t = textes.jeu.classement;

  let lignes = $state<LigneClassement[] | null>(null);
  let panne = $state(false);
  let lecture = $state(false);

  async function lire() {
    lecture = true;
    panne = false;
    try {
      lignes = (await api.classement()).lignes;
    } catch (erreur) {
      console.error('Lecture du classement impossible', erreur);
      panne = true;
    } finally {
      lecture = false;
    }
  }

  onMount(() => {
    void lire();
  });
</script>

<div class="classement">
  <p class="aide">{t.intro}</p>

  {#if panne}
    <p class="message erreur">{t.panne}</p>
  {:else if lignes === null}
    <p class="etiquette" role="status">{t.charge}</p>
  {:else}
    <table>
      <thead>
        <tr>
          <th scope="col" class="rang">{t.rang}</th>
          <th scope="col">{t.colon}</th>
          <th scope="col" class="points">{t.points}</th>
        </tr>
      </thead>
      <tbody>
        {#each lignes as ligne (ligne.rang + ligne.pseudo)}
          <tr class:moi={ligne.moi}>
            <td class="rang mono">{ligne.rang}</td>
            <td class="pseudo">
              {ligne.pseudo}
              {#if ligne.moi}<span class="puce ok">{t.toi}</span>{/if}
            </td>
            <td class="points mono">{nombre(ligne.points)}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  {/if}

  <button class="bouton fantome petit" disabled={lecture} onclick={() => void lire()}>{t.actualiser}</button>
</div>

<style>
  .classement {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 1rem;
    max-width: 640px;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    background: var(--verre);
    border: 1px solid var(--lisere);
  }
  th {
    padding: 0.6rem 0.9rem;
    text-align: left;
    color: var(--secondaire);
    font: 600 0.74rem var(--titre);
    letter-spacing: 0.18em;
    text-transform: uppercase;
    border-bottom: 1px solid var(--lisere-fort);
  }
  td {
    padding: 0.65rem 0.9rem;
    border-top: 1px solid var(--lisere);
  }
  .rang {
    width: 4.5rem;
    color: var(--secondaire);
  }
  .points {
    text-align: right;
  }
  .pseudo {
    overflow-wrap: anywhere;
  }
  .pseudo .puce {
    margin-left: 0.5rem;
  }
  tr.moi td {
    background: rgba(67, 209, 255, 0.08);
  }
  tr.moi .rang {
    color: var(--accent);
  }
</style>
