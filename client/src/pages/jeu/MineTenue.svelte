<script lang="ts">
  // D2089 (Preda, 02/01) : la mine de la ligne suivante est dehors, et un terrier de l'Essaim dort dedans. On la libère à la
  // défense de la colonie, vague après vague.
  import { jeu } from '../../lib/base.svelte';
  import { lignesDuNiveau, minesVidees } from '../../lib/batiments';
  import { ouvrirDefense } from '../../lib/combat.svelte';
  import { remplir } from '../../lib/format';
  import photo from '../../images/terrier.webp';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();
  const t = textes.jeu.mine;
  const ligne = $derived(minesVidees(jeu.catalogue!, vue));
  const mine = $derived(vue.etat.tranchees?.mines?.[ligne] ?? null);
  const vagues = $derived(jeu.catalogue!.tranchees.terrier.vagues[ligne] ?? 1);
  /** Son niveau l'ouvre : il ne manque que le terrier. */
  const manque = $derived(mine !== null && ligne < lignesDuNiveau(jeu.catalogue!, vue));
</script>

{#if mine && manque}
  <section class="tenue">
    <img src={photo} alt="" />
    <div class="corps">
      <h3>{remplir(t.ligne, { n: ligne + 1 })}</h3>
      <p>{t.terrier}</p>
      <span class="vagues" role="img" aria-label={remplir(t.vagues, { n: mine.tenues, total: vagues })}>{#each { length: vagues } as _, i (i)}<i class:fait={i < mine.tenues}></i>{/each}</span>
      <button class="btn" onclick={ouvrirDefense}>{textes.jeu.page_batiment.defendre}</button>
    </div>
  </section>
{/if}

<style>
  .tenue {
    display: grid;
    grid-template-columns: minmax(0, 380px) minmax(0, 1fr);
    max-width: 760px;
    border: 1px solid rgba(255, 107, 85, 0.4);
    background: rgba(28, 8, 10, 0.72);
  }
  img {
    display: block;
    width: 100%;
    height: 100%;
    min-height: 150px;
    object-fit: cover;
  }
  .corps {
    display: grid;
    align-content: center;
    justify-items: start;
    gap: 10px;
    padding: 16px 20px;
  }
  h3 {
    margin: 0;
    font: 700 20px var(--titre);
    letter-spacing: 1px;
  }
  p {
    margin: 0;
    font-size: 14px;
    color: #ffb3a5;
  }
  .vagues {
    display: flex;
    gap: 5px;
  }
  .vagues i {
    width: 24px;
    height: 7px;
    background: rgba(255, 120, 100, 0.3);
  }
  .vagues i.fait {
    background: #6fe0a0;
  }
  :global(.fd.etroit) .tenue {
    grid-template-columns: 1fr;
  }
  :global(.fd.etroit) img {
    height: 130px;
    min-height: 0;
  }
  :global(.fd.etroit) .corps {
    justify-items: stretch;
  }
</style>
