<script lang="ts">
  // D1432 : les pages de l'État et de l'Essaim (droits d'administration ou de Gouvernement) sous une seule entrée « État »,
  // dans la colonne du PC et dans la rangée des lieux du téléphone, où elles n'avaient aucun lien.
  import { voitSuperviseurs } from '../../lib/base.svelte';
  import { CHEMIN_BASTIONS, CHEMIN_COUVEES, CHEMIN_GOUVERNEMENT, CHEMIN_INFRASTRUCTURES, CHEMIN_MARCHE_NOIR, CHEMIN_SUPERVISEURS, type Lieu } from '../../lib/ecrans';
  import { route } from '../../lib/etat.svelte';
  import { IMAGES, PHOTOS_ESSAIM } from '../../lib/images';
  import { IMAGES_INFRA } from '../../lib/infrastructures';
  import { vignette } from '../../lib/vignettes';
  import Lien from '../../lib/Lien.svelte';
  import { TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let {
    lieu,
    vue,
    admin,
    gouvernement,
    mene,
    couche = false,
  }: { lieu: Lieu; vue: VueBase; admin: boolean; gouvernement: boolean; mene: boolean; couche?: boolean } = $props();

  const t = textes.jeu.cadre;
  const libre = $derived(vue.etat.tutoriel >= TUTO.LIBRE);
  const sorte = $derived(lieu.vue === 'reseau' ? lieu.sorte : null);
  type Page = { vers: string; nom: string; image: string; ici: boolean };
  const pages = $derived.by((): Page[] => {
    const liste: Page[] = [];
    if (mene) liste.push({ vers: CHEMIN_GOUVERNEMENT, nom: textes.jeu.gouvernement.titre, image: vignette('rail_capitale', IMAGES.capitale), ici: lieu.vue === 'gouvernement' });
    if ((admin || gouvernement) && libre) {
      if (voitSuperviseurs(vue)) liste.push({ vers: CHEMIN_SUPERVISEURS, nom: textes.jeu.reseau.superviseurs, image: IMAGES.superviseur, ici: sorte === 'superviseurs' || lieu.vue === 'superviseur' });
      liste.push({ vers: CHEMIN_BASTIONS, nom: textes.jeu.reseau.bastions, image: vignette('rail_bastion_roc', IMAGES.bastion), ici: sorte === 'bastions' || lieu.vue === 'bastion' });
      liste.push({ vers: CHEMIN_INFRASTRUCTURES, nom: textes.jeu.infra.titre, image: IMAGES_INFRA.mine, ici: lieu.vue === 'infrastructures' || lieu.vue === 'infrastructure' });
    }
    if (admin) {
      liste.push({ vers: CHEMIN_COUVEES, nom: textes.jeu.reseau.couvees, image: PHOTOS_ESSAIM.ruche ?? IMAGES.hordeTete, ici: sorte === 'couvees' || lieu.vue === 'couvee' });
      liste.push({ vers: CHEMIN_MARCHE_NOIR, nom: textes.jeu.marche_noir_essai.titre, image: IMAGES.campNoir, ici: lieu.vue === 'marchenoir' });
    }
    return liste;
  });

  let ouvert = $state(false);
  $effect(() => {
    void route.chemin;
    ouvert = false;
  });
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && (ouvert = false)} />

{#if pages.length > 0}
  <div class="etat" class:couche>
    <button class="ouvrir" class:actif={pages.some((p) => p.ici)} aria-expanded={ouvert} onclick={() => (ouvert = !ouvert)}>
      {#if !couche}<img src={vignette('rail_bastion_roc', IMAGES.bastion)} alt="" />{/if}
      <span class="nom">{t.etat_vues}</span>
    </button>
    {#if ouvert}
      <button class="dehors" aria-label={t.fermer_menu} tabindex="-1" onclick={() => (ouvert = false)}></button>
      <div class="liste">
        {#each pages as p (p.vers)}
          <Lien vers={p.vers} classe={p.ici ? 'page ici' : 'page'}><img src={p.image} alt="" />{p.nom}</Lien>
        {/each}
      </div>
    {/if}
  </div>
{/if}

<style>
  .etat {
    position: relative;
    flex: none;
  }
  .ouvrir {
    position: relative;
    display: block;
    width: 52px;
    height: 52px;
    padding: 0;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: rgba(4, 10, 22, 0.7);
    overflow: hidden;
    cursor: pointer;
  }
  .ouvrir:hover,
  .ouvrir.actif,
  .ouvrir[aria-expanded='true'] {
    border-color: #43d1ff;
    box-shadow: 0 0 14px rgba(67, 209, 255, 0.3);
  }
  .ouvrir img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    filter: saturate(0.85) brightness(0.85);
  }
  .nom {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    padding: 2px 0;
    background: rgba(2, 6, 14, 0.85);
    color: #e8f3ff;
    font: 700 11px/1.1 var(--titre);
    text-align: center;
    text-transform: uppercase;
  }
  .couche .ouvrir {
    width: auto;
    height: 44px;
    padding: 0 12px;
    box-shadow: none;
  }
  .couche .nom {
    position: static;
    background: none;
    font-size: 12px;
    letter-spacing: 1px;
  }
  .dehors {
    position: fixed;
    inset: 0;
    z-index: 29;
    border: 0;
    background: transparent;
    cursor: default;
  }
  .liste {
    position: absolute;
    left: calc(100% + 10px);
    bottom: 0;
    z-index: 30;
    width: 230px;
    padding: 6px;
    background: rgba(4, 10, 22, 0.97);
    border: 1px solid rgba(120, 190, 255, 0.3);
    box-shadow: 0 16px 40px rgba(0, 0, 0, 0.7);
  }
  .couche .liste {
    left: auto;
    right: 0;
    top: calc(100% + 6px);
    bottom: auto;
  }
  .liste :global(.page) {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 44px;
    padding: 0 8px;
    color: #c9dbef;
    font: 600 13px var(--titre);
    letter-spacing: 1px;
  }
  .liste :global(.page:hover),
  .liste :global(.page.ici) {
    background: rgba(67, 209, 255, 0.12);
    color: #e8f3ff;
  }
  .liste :global(.page img) {
    width: 34px;
    height: 34px;
    flex: none;
    object-fit: cover;
  }
</style>
