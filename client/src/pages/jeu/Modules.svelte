<script lang="ts">
  // Les emplacements de modules d'un bâtiment (D572) : la presse au Chantier, le bras chargeur au
  // Recycleur. Un module se pose depuis la barre rapide de l'Entrepôt. D575 : un module posé se clique,
  // et c'est la fiche (panneau d'interaction) qui propose de le retirer vers l'Entrepôt.
  import { jeu, nomObjet } from '../../lib/base.svelte';
  import { placesModules } from '../../lib/batiments';
  import Icone from '../../lib/Icone.svelte';
  import { dessinObjet, SIGNES } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import { basculer, estSelection } from '../../lib/interface.svelte';
  import textes from '../../textes/fr.json';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { VueBase } from '../../types/VueBase';

  // `titre` : sans lui, le panneau qui l'accueille donne déjà le titre (D590).
  let { vue, batiment, titre = true }: { vue: VueBase; batiment: IdBatiment; titre?: boolean } = $props();

  const t = textes.jeu.modules;
  const aides: Record<string, string> = t.aides;
  const places = $derived(placesModules(jeu.catalogue!, vue, batiment));
  const poses = $derived(vue.etat.modules?.[batiment] ?? []);
</script>

{#if places > 0}
  <div class="modules">
    {#if titre}
    <p class="tete">
      <span class="titre">{t.titre}</span>
      <span class="compte">{poses.length} / {places}</span>
      <span class="note">{aides[batiment] ?? ''}</span>
    </p>
    {/if}
    <div class="cases">
      {#each poses as objet (objet)}
        {@const dessin = dessinObjet(objet, 'module')}
        {@const choisie = estSelection({ genre: 'module', batiment, objet })}
        <button class="case" class:choisie aria-pressed={choisie} onclick={() => basculer({ genre: 'module', batiment, objet })}>
          <span class="picto">
            {#if photoObjet(objet)}<img src={photoObjet(objet)} alt="" />{:else}<Icone trace={dessin.trace} couleur="#43d1ff" taille={26} />{/if}
          </span>
          <span class="nom">{nomObjet(objet)}</span>
        </button>
      {/each}
      {#each Array(Math.max(0, places - poses.length)) as _, i (i)}
        <div class="case libre">
          <Icone trace={SIGNES.plus} taille={18} />
          <span class="sub">{t.libre}</span>
        </div>
      {/each}
    </div>
  </div>
{/if}

<style>
  .modules {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .tete {
    display: flex;
    align-items: baseline;
    flex-wrap: wrap;
    gap: 4px 12px;
  }
  .titre {
    font: 700 12px var(--titre);
    letter-spacing: 3px;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .compte {
    font: 13px var(--mono);
    color: #9fdcff;
  }
  .cases {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .case {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 52px;
    padding: 4px 10px 4px 4px;
    border: 1px solid rgba(67, 209, 255, 0.45);
    background: rgba(67, 209, 255, 0.06);
  }
  button.case {
    font: inherit;
    cursor: pointer;
  }
  button.case:hover {
    border-color: rgba(67, 209, 255, 0.8);
  }
  .case.choisie {
    border-color: #43d1ff;
    box-shadow: 0 0 16px rgba(67, 209, 255, 0.4);
  }
  .picto {
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    overflow: hidden;
  }
  .picto img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .nom {
    font: 500 14px var(--corps);
    color: #e8f3ff;
  }
  .case.libre {
    padding: 0 14px;
    border-style: dashed;
    border-color: rgba(120, 190, 255, 0.3);
    background: transparent;
    color: #8fb0d3;
  }
  .sub {
    font: 12px var(--mono);
  }
</style>
