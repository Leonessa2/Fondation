<script lang="ts">
  // D877 : le programme d'aide aux nouveaux colons (D876), lu à la Centrale. Tant qu'il court, la
  // Capitale offre l'électricité et l'eau ; la jauge montre les points du colon face au palier voté
  // par le Parlement. Pendant le préavis, le temps qui reste. D1369 : après la prise en main seulement.
  import { jeu } from '../../lib/base.svelte';
  import { duree, nombre, remplir } from '../../lib/format';
  import { TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();
  const t = textes.jeu.reseaux;

  // La même règle que `reseaux::offert` côté moteur.
  const fin = $derived(vue.etat.sortie_aide ?? null);
  const actif = $derived(vue.etat.tutoriel >= TUTO.LIBRE && (fin === null || vue.maintenant < fin));
  const palier = $derived(
    vue.etat.lois[vue.etat.planete]?.aide_nouveaux_points ?? jeu.catalogue!.flottes.combat.raid.points_major,
  );
  const part = $derived(Math.min(1, vue.points / Math.max(1, palier)));
</script>

{#if actif}
  <div class="programme" class:preavis={fin !== null}>
    {#if fin === null}
      <p>{t.aide_programme}</p>
      <div class="jauge" role="img" aria-label={remplir(t.aide_jauge, { points: nombre(vue.points), palier: nombre(palier) })}>
        <span style:width="{part * 100}%"></span>
      </div>
      <p class="chiffres">{remplir(t.aide_jauge, { points: nombre(vue.points), palier: nombre(palier) })}</p>
    {:else}
      <p>{remplir(t.aide_preavis, { temps: duree(Math.max(0, fin - vue.maintenant)) })}</p>
    {/if}
  </div>
{/if}

<style>
  .programme {
    display: flex;
    flex-direction: column;
    gap: 6px;
    max-width: 560px;
    padding: 10px 12px;
    border-left: 2px solid #5fe0a0;
    background: rgba(4, 10, 22, 0.6);
    font-size: 13px;
    line-height: 1.45;
    color: #c9dbef;
  }
  .programme.preavis {
    border-left-color: #ffb547;
    color: #ffcf7a;
  }
  .jauge {
    height: 6px;
    background: rgba(120, 190, 255, 0.14);
  }
  .jauge span {
    display: block;
    height: 100%;
    background: linear-gradient(90deg, #2fa874, #5fe0a0);
  }
  .chiffres {
    font: 12px var(--mono);
    color: #9fdcff;
  }
</style>
