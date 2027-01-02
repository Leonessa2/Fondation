<script lang="ts">
  // D1432 : les réglages du joueur, les mêmes au téléphone (menu du compte) et sur PC (smartphone du colon).
  import { activerConseils, ui } from '../../lib/interface.svelte';
  import { musique, reglerVolume } from '../../lib/musique.svelte';
  import { choisir, choix, type Choix } from '../../lib/qualite-carte';
  import { choisirTaille, reglages, reglerAnimations, reglerVibrations, TAILLES } from '../../lib/reglages.svelte';
  import { alertes, IPHONE, reglerAlertes } from '../../lib/alertes.svelte';
  import { session } from '../../lib/etat.svelte';
  import { DES_EFFETS, effets, reglerEffets, sonner } from '../../lib/son.svelte';
  import { VIBRE } from '../../lib/vibration';
  import { choisirVueTerrain, type Vue, vueTerrain } from '../../lib/vue-terrain';
  import textes from '../../textes/fr.json';
  import Inviter from './Inviter.svelte';
  import SuppressionCompte from './SuppressionCompte.svelte';
  import Vacances from './Vacances.svelte';

  const t = textes.jeu.reglages;
  let qualite = $state<Choix>(choix());
  let terrain = $state<Vue>(vueTerrain());
  function changerQualite(q: Choix) {
    qualite = q;
    choisir(q);
  }
</script>

<div class="reglages">
  <label class="ligne">
    <span>{t.musique}</span>
    <input type="range" min="0" max="1" step="0.05" value={musique.volume} oninput={(e) => reglerVolume(Number(e.currentTarget.value))} />
  </label>
  {#if DES_EFFETS}
    <label class="ligne">
      <span>{textes.jeu.smartphone.effets}</span>
      <input type="range" min="0" max="1" step="0.05" value={effets.volume} oninput={(e) => reglerEffets(Number(e.currentTarget.value))} onchange={() => sonner('succes')} />
    </label>
  {/if}
  <label class="ligne">
    <span>{t.carte}</span>
    <select value={qualite} onchange={(e) => changerQualite(e.currentTarget.value as Choix)}>
      {#each Object.entries(t.qualites) as [id, nom] (id)}<option value={id}>{nom}</option>{/each}
    </select>
  </label>
  <label class="ligne">
    <span>{t.terrain}</span>
    <select
      value={terrain}
      onchange={(e) => {
        terrain = e.currentTarget.value as Vue;
        choisirVueTerrain(terrain);
      }}
    >
      {#each Object.entries(t.terrains) as [id, nom] (id)}<option value={id}>{nom}</option>{/each}
    </select>
  </label>
  <label class="ligne">
    <span>{t.animations}</span>
    <input type="checkbox" checked={reglages.animations} onchange={(e) => reglerAnimations(e.currentTarget.checked)} />
  </label>
  <label class="ligne">
    <span>{t.texte}</span>
    <select value={reglages.texte} onchange={(e) => choisirTaille(Number(e.currentTarget.value))}>
      {#each TAILLES as n (n)}<option value={n}>{n} %</option>{/each}
    </select>
  </label>
  <label class="ligne">
    <span>{textes.jeu.conseils.reglage}</span>
    <input type="checkbox" checked={ui.conseils} onchange={(e) => activerConseils(e.currentTarget.checked)} />
  </label>
  {#if VIBRE}
    <label class="ligne">
      <span>{t.vibrations}</span>
      <input type="checkbox" checked={reglages.vibrations} onchange={(e) => reglerVibrations(e.currentTarget.checked)} />
    </label>
  {/if}
  <!-- D1444 : coupées au départ ; un choix par appareil. -->
  <label class="ligne">
    <span>{t.alertes}</span>
    <input
      type="checkbox"
      checked={alertes.etat === 'actives'}
      disabled={alertes.occupe}
      onchange={async (e) => {
        const c = e.currentTarget;
        await reglerAlertes(c.checked, session.moi?.pseudo ?? '');
        c.checked = alertes.etat === 'actives';
      }}
    />
  </label>
  <p class="note" role="status" class:rouge={alertes.etat !== 'coupees' && alertes.etat !== 'actives'}>
    {alertes.etat === 'impossibles' && IPHONE ? t.alertes_iphone : t.alertes_etats[alertes.etat]}
  </p>
  {#if !ui.etroit}
    <dl>
      {#each t.touches as touche (touche.quoi)}<div><dt>{touche.touche}</dt><dd>{touche.quoi}</dd></div>{/each}
    </dl>
  {/if}
  <Inviter />
  <Vacances />
  <SuppressionCompte />
</div>

<style>
  .reglages {
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: 13px;
    color: #c9dbef;
  }
  .ligne {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    min-height: 44px;
  }
  .ligne > span {
    flex: 1;
  }
  input[type='range'] {
    width: 110px;
    accent-color: #43d1ff;
  }
  input[type='checkbox'] {
    width: 22px;
    height: 22px;
    accent-color: #43d1ff;
  }
  select {
    height: 36px;
    max-width: 130px;
    padding: 0 8px;
    border: 1px solid rgba(120, 190, 255, 0.3);
    background: #07111f;
    color: #e8f3ff;
    font: 14px var(--corps, inherit);
  }
  .note {
    margin-top: -8px;
    font-size: 12px;
    color: #8fb0d3;
  }
  .note.rouge {
    color: #ffb3b3;
  }
  dl {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding-top: 8px;
    border-top: 1px solid rgba(120, 190, 255, 0.12);
  }
  dl div {
    display: flex;
    gap: 10px;
  }
  dt {
    flex: 0 0 74px;
    font: 12px var(--mono);
    color: #9fdcff;
  }
  dd {
    margin: 0;
    font-size: 12px;
  }
</style>
