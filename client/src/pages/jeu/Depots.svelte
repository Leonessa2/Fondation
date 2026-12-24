<script lang="ts">
  // D1747 (Preda, 24/12) : au Quai, ce que des alliés ont déposé attend une réponse, sans compter dans l'Entrepôt. On garde ou
  // on refuse, objet par objet ou d'un coup ; ce qui est refusé rentre chez le donneur.
  import { api } from '../../lib/api';
  import { agir, demander, jeu, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { poidsDe } from '../../lib/depots';
  import { poids, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { Depot } from '../../types/Depot';
  import type { VueBase } from '../../types/VueBase';
  import Panneau from './circuit/Panneau.svelte';
  import ImageObjet from './ImageObjet.svelte';
  import { echeance } from './institutions';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.depots;
  const depots = $derived(vue.etat.depots ?? []);

  const garder = (d: Depot, objet?: string) =>
    agir({ type: 'garder_depot', base: d.base, ...(objet ? { objet } : {}) }, remplir(t.garde, { nom: objet ? nomObjet(objet) : d.de }));
  const refuser = (d: Depot, objet?: string) =>
    demander(() => api.refuserDepot({ base: d.base, ...(objet ? { objet } : {}) }), remplir(t.refuse, { nom: d.de }));
</script>

{#if depots.length > 0}
  <Panneau titre={t.titre} badge={String(depots.length)} ton="orange" aide={t.aide}>
    {#each depots as d (d.base)}
      {@const lignes = Object.entries(d.objets)}
      <article>
        <header>
          <b>{d.de}</b>
          <span class="mono">{poids(poidsDe(d.objets))}</span>
          <small>{remplir(t.repart, { temps: echeance(d.jusqua - vue.maintenant) })}</small>
        </header>
        <ul>
          {#each lignes as [objet, q] (objet)}
            <li>
              <ImageObjet {objet} taille={40} />
              <span class="nom">{nomObjet(objet)} <small class="mono">{quantiteCourte(objet, q ?? 0)}</small></span>
              <span class="gestes">
                <button class="btn sm" disabled={jeu.occupe} onclick={() => void garder(d, objet)}>{t.garder}</button>
                <button class="btn sm ghost" disabled={jeu.occupe} onclick={() => void refuser(d, objet)}>{t.refuser}</button>
              </span>
            </li>
          {/each}
        </ul>
        {#if lignes.length > 1}
          <div class="tout">
            <button class="btn sm plein" disabled={jeu.occupe} onclick={() => void garder(d)}>{t.tout_garder}</button>
            <button class="btn sm ghost" disabled={jeu.occupe} onclick={() => void refuser(d)}>{t.tout_refuser}</button>
          </div>
        {/if}
      </article>
    {/each}
  </Panneau>
{/if}

<style>
  article {
    display: grid;
    gap: 8px;
    max-width: 620px;
  }
  article + article {
    margin-top: 14px;
    padding-top: 14px;
    border-top: 1px solid rgba(120, 190, 255, 0.16);
  }
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 4px 12px;
  }
  header b {
    font: 700 15px var(--titre);
    letter-spacing: 1px;
    color: #e8f3ff;
  }
  header small {
    margin-left: auto;
    font-size: 13px;
    color: #8fb0d3;
  }
  ul {
    display: grid;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 6px 10px 6px 6px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(4, 10, 22, 0.6);
  }
  .nom {
    flex: 1;
    min-width: 0;
    color: #e8f3ff;
  }
  .nom small {
    color: #8fb0d3;
    white-space: nowrap;
  }
  .gestes,
  .tout {
    display: flex;
    gap: 6px;
  }
  :global(.fd.etroit) li {
    flex-wrap: wrap;
  }
  :global(.fd.etroit) .gestes {
    width: 100%;
  }
  :global(.fd.etroit) .gestes .btn,
  :global(.fd.etroit) .tout .btn {
    flex: 1;
    min-height: 44px;
  }
</style>
