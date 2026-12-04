<script lang="ts">
  // La barre du bas sur téléphone (maquette MobileBas) : les cinq vues. Seule la vue Composant
  // existe pour l'instant ; les autres arrivent avec la carte.
  import { CHEMIN_CAPITALE, CHEMIN_METROPOLE, CHEMIN_RESUME, type Lieu } from '../../lib/ecrans';
  import Icone from '../../lib/Icone.svelte';
  import { VUES } from '../../lib/icones';
  import Lien from '../../lib/Lien.svelte';
  import textes from '../../textes/fr.json';

  // Les vues sont celles du lieu ouvert (Base, Métropole, Capitale) : D534.
  let { lieu }: { lieu: Lieu } = $props();

  const t = textes.jeu.cadre;
  const AVANT = ['espace', 'planete', 'lieu'] as const;
</script>

<nav class="bas" aria-label={t.vues_titre}>
  {#each AVANT as vue (vue)}
    <span class="onglet ferme" title={t.bientot}>
      <Icone trace={VUES[vue]} taille={22} />
      {t.vues[vue]}
    </span>
  {/each}
  <Lien
    vers={lieu.vue === 'metropole' ? CHEMIN_METROPOLE : lieu.vue === 'capitale' ? CHEMIN_CAPITALE : CHEMIN_RESUME}
    classe="onglet actif"
  >
    <Icone trace={VUES.composant} taille={22} />
    {t.vues.composant}
  </Lien>
  <span class="onglet ferme" title={t.bientot}>
    <Icone trace={VUES.telephone} taille={22} />
    {t.vues.telephone}
  </span>
</nav>

<style>
  .bas {
    position: relative;
    z-index: 20;
    flex: none;
    display: flex;
    height: calc(62px + env(safe-area-inset-bottom));
    padding-bottom: env(safe-area-inset-bottom);
    background: #000;
    border-top: 1px solid rgba(120, 190, 255, 0.14);
  }
  .bas :global(.onglet) {
    flex: 1 1 0;
    min-width: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 4px;
    border-top: 2px solid transparent;
    color: #8fb0d3;
    font: 600 10px var(--titre);
    letter-spacing: 1px;
    text-transform: uppercase;
  }
  .bas :global(.onglet.actif) {
    border-top-color: #43d1ff;
    color: #43d1ff;
  }
  .onglet.ferme {
    opacity: 0.38;
  }
</style>
