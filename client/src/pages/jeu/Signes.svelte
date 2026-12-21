<script lang="ts">
  // D1433 : une suite de signes de la Cuisine : les saveurs en jaune, les nutriments en vert, « ??? » tant que la
  // combinaison n'a pas été goûtée.
  import { estSaveur } from '../../lib/cuisine';
  import textes from '../../textes/fr.json';

  type Signe = { s: string; trop?: boolean; manque?: boolean };
  let { code, taille = 'petit' }: { code: (string | Signe)[] | null; taille?: 'petit' | 'moyen' | 'grand' } = $props();
  const t = textes.jeu.cuisine;
  const signes = $derived(code?.map((x) => (typeof x === 'string' ? { s: x } : x) as Signe) ?? null);
</script>

<span class="signes {taille}">
  {#if signes === null}
    <i class="inconnu" title={t.jamais_goute}>???</i>
  {:else}
    {#each signes as x, i (i)}
      {#if x.s === '?'}<i class="inconnu" title={t.jamais_goute}>???</i>
      {:else}<i class={estSaveur(x.s) ? 's' : 'n'} class:trop={x.trop} class:manque={x.manque} title={x.trop ? t.signe_trop : x.manque ? t.signe_manque : undefined}>{x.s}</i>{/if}
    {:else}<small>{t.rien}</small>{/each}
  {/if}
</span>

<style>
  .signes {
    display: flex;
    flex-wrap: wrap;
    gap: 3px;
  }
  i {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-width: 20px;
    height: 22px;
    padding: 0 3px;
    border: 1px solid;
    font: 700 15px/1 var(--titre);
  }
  .moyen i {
    min-width: 26px;
    height: 28px;
    font-size: 19px;
  }
  .grand i {
    min-width: 32px;
    height: 36px;
    font-size: 24px;
  }
  .s {
    color: #ffd23f;
    background: #2d2604;
    border-color: #6b5a0a;
  }
  .n {
    color: #3ddc84;
    background: #082b1a;
    border-color: #17603a;
  }
  .inconnu {
    color: #a3b7cb;
    background: #1c2530;
    border: 1px dashed #4b5d72;
  }
  .manque {
    background: transparent;
    border-style: dashed;
    opacity: 0.8;
  }
  .trop {
    box-shadow: 0 0 0 2px #ff5f5f;
  }
  small {
    color: #8fa6c2;
    font-size: 12px;
  }
</style>
