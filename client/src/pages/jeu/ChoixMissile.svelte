<script lang="ts">
  // D1816 (Preda, 23/12 : « les raiders auront des missiles de différentes générations ») : celle qui part. Chaque case dit
  // ce qui est chargé et ce qu'un missile ôte à un bouclier, ou à ce qu'il vise (`effet`, D1821).
  import { jeu } from '../../lib/base.svelte';
  import { nombre, remplir } from '../../lib/format';
  import { gen, pvBouclier, type Charge } from '../../lib/missiles';
  import textes from '../../textes/fr.json';

  const t = textes.jeu.lance_missiles;
  let {
    charges,
    choisie,
    onchoix,
    effet = (g) => remplir(t.effet_bouclier, { pv: nombre(pvBouclier(jeu.catalogue!, g)) }),
  }: { charges: Charge[]; choisie: number; onchoix: (generation: number) => void; effet?: ((generation: number) => string) | null } = $props();
</script>

<div class="generations" role="radiogroup" aria-label={t.generation}>
  {#each charges as c (c.objet)}
    <button class="btn" role="radio" aria-checked={c.generation === choisie} disabled={c.n === 0} onclick={() => onchoix(c.generation)}>
      {gen(c.generation)}
      <small>{remplir(c.n > 1 ? t.charges_n : t.charge_n, { n: c.n })}</small>
      {#if effet}<small>{effet(c.generation)}</small>{/if}
    </button>
  {/each}
</div>

<style>
  .generations {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(130px, 1fr));
    gap: 6px;
    max-width: 560px;
  }
  /* Deux fois « .btn » : plus fort que la hauteur fixe des boutons d'une fiche étroite (téléphone). */
  .generations .btn.btn {
    display: grid;
    gap: 2px;
    justify-items: center;
    height: auto;
    min-height: 44px;
    padding: 6px 8px;
    line-height: 1.2;
    white-space: normal;
  }
  /* La génération choisie se voit d'un coup d'œil : l'autre s'efface. */
  .btn[aria-checked='false'] {
    border-color: rgba(120, 190, 255, 0.3);
    background: rgba(4, 10, 22, 0.6);
    color: #b9cde4;
  }
  .btn[aria-checked='true'] {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.26);
    color: #fff;
  }
  small {
    font: 400 12px var(--mono, monospace);
    letter-spacing: 0;
    text-transform: none;
    opacity: 0.85;
  }
</style>
