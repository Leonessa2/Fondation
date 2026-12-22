<script lang="ts">
  // La barre du bas sur téléphone (maquette MobileBas) : les vues Espace, Planète, Lieu et Composant. D1354 (Preda,
  // 20/12) : l’onglet Téléphone, qui ne menait nulle part, est retiré.
  import { cheminVue, type Lieu } from '../../lib/ecrans';
  import { ui } from '../../lib/interface.svelte';
  import Icone from '../../lib/Icone.svelte';
  import { VUES } from '../../lib/icones';
  import Lien from '../../lib/Lien.svelte';
  import { baseVisee, planeteOuverte, planeteVisee, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  // Les vues sont celles du lieu ouvert (Base, Métropole) : D534.
  let { lieu, vue: base }: { lieu: Lieu; vue: VueBase } = $props();
  const etape = $derived(base.etat.tutoriel);

  const t = textes.jeu.cadre;
  // D1432 : l'onglet « Lieu », fermé depuis le début, laisse sa place ; la base est dans la rangée des lieux, en haut.
  const AVANT = ['espace', 'planete'] as const;
  // D569 : les vues sont celles de la possession choisie (base, flotte, Métropole).
  const surCarte = $derived(lieu.vue === 'planete' || lieu.vue === 'espace' || lieu.vue === 'galaxie' || lieu.vue === 'surface');
</script>

<nav class="bas" aria-label={t.vues_titre}>
  {#each AVANT as vue (vue)}
    {#if vue === 'espace' && etape >= TUTO.LIBRE}
      <Lien vers={cheminVue('espace', ui.sujet)} classe={`onglet${lieu.vue === 'espace' || lieu.vue === 'galaxie' ? ' actif' : ''}`}>
        <Icone trace={VUES.espace} taille={22} />
        {t.vues.espace}
      </Lien>
    {:else if vue === 'planete' && planeteOuverte(etape)}
      <Lien
        vers={cheminVue('planete', ui.sujet)}
        classe={`onglet${lieu.vue === 'planete' || lieu.vue === 'surface' ? ' actif' : planeteVisee(etape) ? ' clignote' : ''}`}
      >
        <Icone trace={VUES.planete} taille={22} />
        {t.vues.planete}
      </Lien>
    {:else}
      <span class="onglet ferme" title={t.bientot}>
        <Icone trace={VUES[vue]} taille={22} />
        {t.vues[vue]}
      </span>
    {/if}
  {/each}
  <Lien
    vers={cheminVue('composant', ui.sujet) + (lieu.vue === 'flotte' && lieu.vehicule !== null ? `/${lieu.vehicule + 1}` : '')}
    classe={!surCarte ? 'onglet actif' : baseVisee(etape) ? 'onglet clignote' : 'onglet'}
  >
    <Icone trace={VUES.composant} taille={22} />
    {t.vues.composant}
  </Lien>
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
    font: 600 12px var(--titre);
    letter-spacing: 1px;
    text-transform: uppercase;
  }
  .bas :global(.onglet.actif) {
    border-top-color: #43d1ff;
    color: #43d1ff;
  }
  .bas :global(.onglet.clignote) {
    background: #ffb547;
    color: #1c1002;
  }
  /* D1508 : téléphone couché, une colonne à droite, sous le pouce. */
  @media (max-height: 480px) and (min-width: 600px) {
    .bas {
      flex-direction: column;
      height: auto;
      padding: 0 env(safe-area-inset-right) env(safe-area-inset-bottom) 0;
      border-top: 0;
      border-left: 1px solid rgba(120, 190, 255, 0.14);
    }
    .bas :global(.onglet) {
      border-top: 0;
      border-right: 2px solid transparent;
      font-size: 12px;
      letter-spacing: 0;
    }
    .bas :global(.onglet.actif) {
      border-right-color: #43d1ff;
    }
  }
  .onglet.ferme {
    opacity: 0.38;
  }
</style>
