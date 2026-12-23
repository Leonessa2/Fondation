<script lang="ts">
  // Le stockage d'une machine, au bout du circuit (maquette v4, D589) : sa jauge (D1559), ce qu'il garde, et « Vider vers
  // l'Entrepôt » (D572). D1557 (Preda, 23/12 : « dans Excavation, pas de bouton Charger dans la Raffinerie »).
  import { agir, jeu, nomObjet, quantiteCourte } from '../../../lib/base.svelte';
  import { remplir } from '../../../lib/format';
  import { photoObjet } from '../../../lib/images';
  import textes from '../../../textes/fr.json';
  import type { IdBatiment } from '../../../types/IdBatiment';
  import type { Partie } from '../../../types/Partie';
  import type { VueBase } from '../../../types/VueBase';
  import JaugeStockage from './JaugeStockage.svelte';

  // `partie` (D1475) : l'Entrée ou la Sortie seule d'un bâtiment qui transforme.
  let { vue, batiment, col = 5, partie = null }: { vue: VueBase; batiment: IdBatiment; col?: number; partie?: Partie | null } = $props();

  const t = textes.jeu.production;
  const noms: Record<string, { nom: string }> = textes.jeu.batiments;
  const entier = $derived(vue.batiments.find((b) => b.id === batiment)?.stockage ?? null);
  const s = $derived(partie ? (entier?.[partie] ?? null) : entier);
  const contenu = $derived(
    s
      ? Object.entries(s.contenu)
          .map(([o, q]): [string, number] => [o, q ?? 0])
          .filter(([, q]) => q > 1e-6)
          .sort((a, b) => b[1] - a[1])
      : [],
  );
</script>

{#if s}
  <div class="boite" style:--col={col}>
    <JaugeStockage kg={s.poids_kg} max={s.capacite_kg} />
    {#if contenu.length}
      <ul>
        {#each contenu as [objet, q] (objet)}
          <li>
            <span class="nom">
              {#if photoObjet(objet)}<img src={photoObjet(objet)} alt="" />{:else}<span class="carre"></span>{/if}
              {nomObjet(objet)}
            </span>
            <span class="q">{quantiteCourte(objet, q)}</span>
          </li>
        {/each}
      </ul>
      <button
        class="btn sm ghost"
        disabled={jeu.occupe}
        onclick={() => void agir({ type: 'vider', batiment, partie }, remplir(t.vide_fait, { nom: noms[batiment].nom }))}
      >
        {partie === 'entree' ? t.reprendre : t.vider}
      </button>
    {:else}
      <p class="vide">{partie === 'entree' ? t.entree_vide : partie === 'sortie' ? t.sortie_vide : t.stockage_vide}</p>
    {/if}
  </div>
{/if}

<style>
  .boite {
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-width: 0;
    padding: 14px 14px 12px;
    border: 1px solid rgba(180, 140, 255, 0.4);
    background: linear-gradient(180deg, rgba(180, 140, 255, 0.1), rgba(4, 10, 22, 0.8) 60%);
  }
  ul {
    display: flex;
    flex-direction: column;
  }
  li {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
    padding: 4px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.08);
    font-size: 13px;
    color: #c9dbef;
  }
  .nom {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }
  img,
  .carre {
    flex: none;
    width: 18px;
    height: 18px;
    object-fit: cover;
    background: rgba(120, 190, 255, 0.12);
  }
  .q {
    font-family: var(--mono);
    white-space: nowrap;
  }
  .vide {
    font-size: 13px;
    color: #6f88ad;
  }
  button {
    width: 100%;
  }
</style>
