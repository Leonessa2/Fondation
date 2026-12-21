<script lang="ts">
  // La vue Galaxie (D114, D710, D717, D719, D725, D728, D816) : le plan cinématique de la maquette v4, ouvert depuis la vue
  // Espace (bouton GALAXIE, ou la molette au-delà du dézoom maximal) sur le système qu'elle regardait ; « ↩ HÉLIA » y
  // replonge. Le moteur et le DOM viennent tels quels des planches (lib/espace/cinematique.js, fabriqué par gen_client.js).
  import { cheminVue, type Sujet } from '../../lib/ecrans';
  import { DOM_GALAXIE, MoteurGalaxie } from '../../lib/espace/cinematique';
  import { domA, lancer, suivreLien, suivreTaille, type Taille } from '../../lib/espace/cinema';

  let { sujet }: { sujet: Sujet } = $props();

  let cadre = $state<HTMLDivElement | null>(null);
  let taille = $state<Taille | null>(null);

  $effect(() => {
    if (cadre === null) return;
    return suivreTaille(cadre, (nouvelle) => {
      if (taille === null || nouvelle.w !== taille.w || nouvelle.h !== taille.h || nouvelle.mob !== taille.mob) taille = nouvelle;
    });
  });

  /** L'arrivée ne se joue qu'à l'ouverture, pas quand la fenêtre change de taille. */
  let jouee = false;

  /** Une nouvelle vue à chaque taille d'écran : le moteur la fixe au départ. */
  const cle = $derived(taille ? `${taille.w}×${taille.h}·${taille.mob}` : '');

  function demarrer(racine: HTMLElement) {
    racine.querySelector('#gx-esp')?.setAttribute('href', cheminVue('espace', sujet));
    racine.dataset.fin = jouee ? '1' : '0';
    racine.addEventListener('click', suivreLien);
    // D1432 : l'étiquette « HÉLIA · VOUS ÊTES ICI » se touche et ramène au système, comme « ↩ HÉLIA ».
    const appel = racine.querySelector<HTMLElement>('#gx-call');
    if (appel) {
      appel.style.pointerEvents = 'auto';
      appel.style.cursor = 'pointer';
      const la = appel.querySelector('span');
      if (la) la.textContent += ' ›';
      appel.addEventListener('pointerdown', (e) => e.stopPropagation());
      appel.addEventListener('click', () => racine.querySelector<HTMLElement>('#gx-back')?.click());
    }
    const arreter = lancer(new MoteurGalaxie({}), racine);
    jouee = true;
    return {
      destroy() {
        racine.removeEventListener('click', suivreLien);
        arreter();
      },
    };
  }
</script>

<div class="galaxie" class:mob={taille?.mob} bind:this={cadre}>
  {#if taille}
    {#key cle}
      <div id="gx-root" data-w={taille.w} data-h={taille.h} data-mob={taille.mob ? '1' : '0'} data-planetes="1" style:width="{taille.w}px" style:height="{taille.h}px" use:demarrer>
        <!-- Le DOM de la planche (gen_galaxie.js), tel quel. -->
        {@html domA(DOM_GALAXIE, taille)}
      </div>
    {/key}
  {/if}
</div>

<style>
  .galaxie {
    position: absolute;
    inset: 0;
    overflow: hidden;
    background: #000;
  }
  /* La racine des planches (gen_galaxie.js). */
  .galaxie :global(#gx-root) {
    position: relative;
    overflow: hidden;
    background: #000;
    color: #e8f3ff;
    font: 14px/1.45 var(--corps);
    touch-action: none;
    user-select: none;
  }
  .galaxie :global(.m) {
    font-family: var(--mono);
    font-variant-numeric: tabular-nums;
  }
  /* D1432 (M10) : au doigt, un bouton de 40 px. */
  .galaxie.mob :global(#gx-bar a) {
    min-height: 40px;
  }
  /* Comme la vue Espace : la barre commence après la colonne des vues (Rail), sous l'en-tête. */
  .galaxie:not(.mob) :global(#gx-bar) {
    left: 74px !important;
    top: 16px !important;
  }
  @media (max-width: 900px) {
    .galaxie:not(.mob) :global(#gx-bar) {
      left: 10px !important;
    }
  }
</style>
