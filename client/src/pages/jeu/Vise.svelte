<script lang="ts">
  // D1536 : ce que vise la horde annoncée (la machine qui tire le plus de courant), et le risque qu'elle y ouvre une brèche
  // avec les ordres du moment.
  import { nombre, remplir } from '../../lib/format';
  import { dureeBreche } from '../../lib/plan.svelte';
  import textes from '../../textes/fr.json';

  let { nom, pct }: { nom: string; pct: number } = $props();

  const t = textes.jeu.combat.vague;
</script>

<p class="vise">
  {remplir(t.vise, { nom })}
  <b class:haut={pct >= 30} class:nul={pct < 1}>{pct < 1 ? t.breche_nulle : remplir(t.breche_risque, { pct: nombre(pct), temps: dureeBreche() })}</b>
</p>

<style>
  .vise {
    margin: 0;
    font-size: 14px;
    line-height: 1.4;
    color: #c9dbef;
  }
  b {
    font-weight: 600;
    color: #ffcf7a;
  }
  .haut {
    color: #ff8a95;
  }
  .nul {
    color: #5fe0a0;
  }
</style>
