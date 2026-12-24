<script lang="ts">
  // D1804, D1816, D1844 : tirer une salve de mon Lance-missiles sur ce que montre une fiche (une colonie, une structure de l'État
  // ennemi ; pour un Support, D1845 : une flotte, des missiles ou une horde qui arrivent) : la génération, et un bouton par cible.
  import { jeu } from '../../lib/base.svelte';
  import { remplir } from '../../lib/format';
  import { gen } from '../../lib/missiles';
  import { prets, tirer } from '../../lib/tirs';
  import textes from '../../textes/fr.json';
  import type { CibleTir } from '../../types/CibleTir';
  import type { Ligue } from '../../types/Ligue';
  import type { VueBase } from '../../types/VueBase';
  import ChoixMissile from './ChoixMissile.svelte';

  let {
    vue,
    ligue = 'raider',
    cibles,
    effet,
  }: {
    vue: VueBase;
    /** À qui sont ces missiles : la longue distance au Raider, la courte au Support. */
    ligue?: Ligue;
    /** `mot` : sous le bouton, à la place du nombre de missiles. */
    cibles: { libelle: string; cible: CibleTir; mot?: string }[];
    /** Ce qu'un missile de cette génération lui ôte ; nul : rien à en dire. */
    effet?: ((generation: number) => string) | null;
  } = $props();

  const t = textes.jeu.tirs;
  let voulue = $state<number | null>(null);
  const pret = $derived(vue.etat.ligue === ligue ? prets(vue, voulue) : null);
</script>

{#if pret && cibles.length > 0}
  {#if !pret.tir}
    <p class="note">{t.vide}</p>
  {:else if !pret.libre}
    <p class="note">{t.plein}</p>
  {:else}
    {@const g = pret.tir.generation}
    {#if effet || pret.charges.filter((x) => x.n > 0).length > 1}<ChoixMissile charges={pret.charges} choisie={g} {effet} onchoix={(x) => (voulue = x)} />{/if}
    <div class="choix">
      {#each cibles as c (c.libelle)}
        <button class="btn" class:rouge={ligue === 'support'} disabled={jeu.occupe} onclick={() => void tirer(c.cible, g)}>{c.libelle}<small>{c.mot ?? remplir(t.salve_de, { n: pret.salve, gen: gen(g) })}</small></button>
      {/each}
    </div>
  {/if}
{/if}

<style>
  .note {
    margin: 0;
    color: #9fb6cf;
    font-size: 12px;
  }
  .choix {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(130px, 1fr));
    gap: 6px;
  }
  .btn {
    display: grid;
    gap: 2px;
    justify-items: center;
    height: auto;
    min-height: 44px;
    padding: 6px 8px;
    line-height: 1.2;
    white-space: normal;
  }
  small {
    font: 400 12px var(--mono, monospace);
    letter-spacing: 0;
    text-transform: none;
    opacity: 0.85;
  }
</style>
