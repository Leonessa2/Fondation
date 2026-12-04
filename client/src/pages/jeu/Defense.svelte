<script lang="ts">
  // Les tourelles du Périmètre (BIBLE §5.4.3, D544) : posées depuis l'Entrepôt, elles gardent la base.
  import { agir, jeu, nomObjet } from '../../lib/base.svelte';
  import { mw } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { CATEGORIES, COULEURS_GENERATION } from '../../lib/icones';
  import { TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.defense;
  const consommation = jeu.catalogue!.production.perimetre.tourelle_mw;
  const etape = $derived(vue.etat.tutoriel);
  const posees = $derived(vue.etat.tourelles);
  const libres = $derived(Math.max(0, vue.places.tourelles - posees.length));
</script>

<section class="defense">
  <p class="tete"><span class="lab">{t.titre}</span> <b>{posees.length} / {vue.places.tourelles}</b></p>
  <p class="note">{t.aide}</p>
  <ul>
    {#each posees as generation, position (position)}
      <li class="place">
        <Icone trace={CATEGORIES.defense.trace} couleur={COULEURS_GENERATION[generation]} taille={38} />
        <span>{nomObjet(`tourelle_${generation}`)}</span>
        <span class="mono">{mw(consommation[generation] ?? 0)}</span>
        {#if etape >= TUTO.LIBRE}
          <button class="btn sm ghost" disabled={jeu.occupe} onclick={() => void agir({ type: 'retirer_tourelle', position })}>
            {t.retirer}
          </button>
        {/if}
      </li>
    {/each}
    {#each { length: libres }, i (i)}<li class="place libre">{t.libre}</li>{/each}
  </ul>
</section>

<style>
  .defense {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 10px;
  }
  .tete b {
    margin-left: 8px;
    font: 13px var(--mono);
    color: #9fdcff;
  }
  ul {
    align-self: stretch;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(140px, 1fr));
    gap: 8px;
  }
  .place {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 5px;
    min-height: 106px;
    padding: 8px;
    border: 1px solid rgba(255, 77, 94, 0.45);
    background: rgba(255, 77, 94, 0.07);
    color: #e8f3ff;
    font-size: 13px;
    text-align: center;
  }
  .place.libre {
    border: 1px dashed rgba(120, 190, 255, 0.3);
    background: transparent;
    color: #8fb0d3;
  }
  .mono {
    font: 12px var(--mono);
    color: #7fe8ff;
  }
</style>
