<script lang="ts">
  // Une jauge horizontale. `repere` trace un trait (par exemple la demande d'énergie, ou 100 %
  // de la capacité quand la jauge va jusqu'à 130 %).
  let {
    part,
    repere,
    ton = 'accent',
    libelle,
  }: { part: number; repere?: number; ton?: 'accent' | 'ok' | 'attention' | 'danger'; libelle: string } = $props();

  const largeur = $derived(`${Math.min(100, Math.max(0, part * 100)).toFixed(1)}%`);
</script>

<div class="jauge {ton}" role="img" aria-label={libelle}>
  <div class="plein" style:width={largeur}></div>
  {#if repere !== undefined}
    <div class="repere" style:left="{Math.min(100, Math.max(0, repere * 100)).toFixed(1)}%"></div>
  {/if}
</div>

<style>
  .jauge {
    position: relative;
    height: 8px;
    background: rgba(120, 190, 255, 0.12);
    overflow: hidden;
  }
  .plein {
    height: 100%;
    background: var(--accent);
    transition: width 0.4s ease-out;
  }
  .ok .plein {
    background: var(--ok);
  }
  .attention .plein {
    background: var(--attention);
  }
  .danger .plein {
    background: var(--danger);
  }
  .repere {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 2px;
    margin-left: -1px;
    background: var(--texte);
  }
</style>
