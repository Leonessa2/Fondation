<script lang="ts">
  // Le rail de gauche (maquette NavRail) : les lieux du joueur, puis les quatre vues.
  import { jeu } from '../../lib/base.svelte';
  import { CHEMIN_METROPOLE, CHEMIN_PLANETE, CHEMIN_RESUME, type Lieu } from '../../lib/ecrans';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES, VUES } from '../../lib/icones';
  import { IMAGES } from '../../lib/images';
  import Lien from '../../lib/Lien.svelte';
  import { ui } from '../../lib/interface.svelte';
  import { nomVille, villesConnues } from '../../lib/villes';
  import { attente, batimentVise, choixVille, metropoleVisee, montre, planeteOuverte, planeteVisee, pret, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Villes from './Villes.svelte';

  let { lieu, vue }: { lieu: Lieu; vue: VueBase } = $props();

  // Les lieux s'ouvrent un à un pendant la prise en main (D529).
  const etape = $derived(vue.etat.tutoriel);
  // Depuis la Métropole, c'est le bouton de la base qui clignote quand l'IA y attend le joueur.
  const viseBase = $derived(
    lieu.vue !== 'composant' && ((pret() && batimentVise(etape) !== null) || montre('base')),
  );
  const ailleurs = $derived(
    lieu.vue !== 'metropole' || (etape === TUTO.REVENDRE && lieu.ville !== vue.etat.metropole),
  );
  const viseMetro = $derived(choixVille() ? !ui.villes : ailleurs && metropoleVisee(etape) && pret());

  // La souris posée sur MÉTRO une seconde ouvre la liste des Métropoles (D539).
  const plusieurs = $derived(villesConnues(vue).length > 1);
  let minuterie: ReturnType<typeof setTimeout> | undefined;
  function entrer(evenement: PointerEvent) {
    if (evenement.pointerType === 'touch' || !plusieurs) return;
    clearTimeout(minuterie);
    minuterie = setTimeout(() => (ui.villes = true), 1000);
  }
  function sortir(evenement: PointerEvent) {
    if (evenement.pointerType === 'touch') return;
    clearTimeout(minuterie);
    minuterie = setTimeout(() => (ui.villes = false), 350);
  }
  function cliquer() {
    // Un clic ouvre la favorite : pas de liste par-dessus, sauf si l'IA est en train de la montrer.
    if (attente() !== 'villes') clearTimeout(minuterie);
  }
  $effect(() => () => clearTimeout(minuterie));

  const t = textes.jeu.cadre;
  const VUES_AVANT = ['espace', 'planete', 'lieu'] as const;
</script>

<nav class="rail" class:sur-carte={lieu.vue === 'planete'} aria-label={t.lieux}>
  <div class="lieux">
    <Lien
      vers={CHEMIN_RESUME}
      classe={`vignette${lieu.vue === 'composant' ? ' actif' : ''}${viseBase ? ' clignote' : ''}`}
    >
      <img src={IMAGES.base} alt="" />
      <span class="bandeau">{t.base}</span>
      <span class="hors-ecran">{jeu.nom}</span>
    </Lien>
    <span class="verrou" title={t.flotte_verrou}>
      <Icone trace={SIGNES.cadenas} taille={18} />
      <span class="hors-ecran">{t.flotte_verrou}</span>
    </span>

    <span class="vide"></span>
    <span class="trait"></span>

    <!-- La Métropole n'apparaît qu'au message où l'IA y envoie le joueur (D531). -->
    {#if etape > TUTO.OUVRIR_METROPOLE || (etape === TUTO.OUVRIR_METROPOLE && pret())}
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <div class="metro" onpointerenter={entrer} onpointerleave={sortir} onclick={cliquer}>
        <Lien
          vers={CHEMIN_METROPOLE}
          classe={`vignette${lieu.vue === 'metropole' ? ' actif' : ''}${viseMetro ? ' clignote' : ''}`}
        >
          <img src={IMAGES.metropole} alt="" />
          <span class="bandeau">{t.metro}</span>
          <span class="hors-ecran">{nomVille(vue.etat.metropole)}</span>
        </Lien>
        {#if plusieurs}
          <!-- Au clavier ou au doigt, sans souris à poser : une flèche ouvre la même liste. -->
          <button
            class="deplier"
            aria-label={textes.jeu.villes_liste.ouvrir}
            aria-expanded={ui.villes}
            onclick={() => (ui.villes = !ui.villes)}
          >
            <Icone trace={SIGNES.droite} taille={14} />
          </button>
          {#if ui.villes}<div class="liste"><Villes {vue} /></div>{/if}
        {/if}
      </div>
    {/if}
  </div>

  <div class="vues" class:dessus={lieu.vue === 'planete'}>
    {#each VUES_AVANT as vue (vue)}
      {#if vue === 'planete' && planeteOuverte(etape)}
        <Lien
          vers={CHEMIN_PLANETE}
          classe={`vue${lieu.vue === 'planete' ? ' active' : planeteVisee(etape) ? ' clignote' : ''}`}
        >
          <Icone trace={VUES.planete} taille={20} />
          <span class="hors-ecran">{t.vues.planete}</span>
        </Lien>
      {:else}
        <span class="vue fermee" title="{t.vues[vue]} · {t.bientot}">
          <Icone trace={VUES[vue]} taille={20} />
          <span class="hors-ecran">{t.vues[vue]} ({t.bientot})</span>
        </span>
      {/if}
    {/each}
    <!-- Les vues sont celles du lieu choisi au-dessus : la Métropole a aussi sa vue Composant. -->
    <Lien
      vers={lieu.vue === 'metropole' ? CHEMIN_METROPOLE : CHEMIN_RESUME}
      classe={lieu.vue === 'planete' ? 'vue' : 'vue active'}
    >
      <Icone trace={VUES.composant} taille={20} />
      <span class="hors-ecran">{t.vues.composant}</span>
    </Lien>
  </div>
</nav>

<style>
  .rail {
    position: relative;
    z-index: 5;
    flex: none;
    display: flex;
    width: 112px;
  }
  .rail.sur-carte {
    pointer-events: none;
  }
  .rail.sur-carte .lieux {
    pointer-events: auto;
  }
  .hors-ecran {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  /* Colonne des lieux : la base, les flottes (plus tard), la Métropole. */
  .lieux {
    width: 66px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    padding: 12px 0;
    background: rgba(4, 10, 22, 0.55);
    backdrop-filter: blur(14px);
    border-right: 1px solid rgba(120, 190, 255, 0.1);
  }
  .lieux :global(.vignette) {
    position: relative;
    display: block;
    width: 52px;
    height: 52px;
    border: 1px solid rgba(120, 190, 255, 0.22);
    overflow: hidden;
    transition:
      border-color 0.15s,
      box-shadow 0.15s;
  }
  .lieux :global(.vignette img) {
    width: 100%;
    height: 100%;
    object-fit: cover;
    filter: saturate(0.85) brightness(0.85);
  }
  .lieux :global(.vignette:hover),
  .lieux :global(.vignette.actif) {
    border-color: #43d1ff;
    box-shadow: 0 0 14px rgba(67, 209, 255, 0.3);
  }
  .lieux :global(.vignette.actif)::before {
    content: '';
    position: absolute;
    left: 0;
    top: 0;
    bottom: 0;
    width: 3px;
    background: #43d1ff;
    z-index: 1;
  }
  .bandeau {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    padding: 1px 0;
    background: rgba(2, 6, 14, 0.85);
    color: #e8f3ff;
    font: 700 9px var(--titre);
    letter-spacing: 0.5px;
    text-align: center;
    text-transform: uppercase;
  }
  .verrou {
    display: grid;
    place-items: center;
    width: 52px;
    height: 52px;
    border: 1px dashed rgba(120, 190, 255, 0.22);
    color: #5c7a9c;
  }
  .metro {
    position: relative;
  }
  .liste {
    position: absolute;
    left: 58px;
    bottom: -6px;
    z-index: 30;
    width: 290px;
  }
  .deplier {
    position: absolute;
    top: 0;
    right: -7px;
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    border: 1px solid #43d1ff;
    background: #04101f;
    color: #e8f3ff;
    cursor: pointer;
  }
  @media (hover: hover) {
    .deplier:not(:focus-visible) {
      opacity: 0;
      pointer-events: none;
    }
  }
  .vide {
    flex: 1;
  }
  .trait {
    width: 36px;
    height: 1px;
    background: rgba(120, 190, 255, 0.2);
  }

  /* Colonne des vues. */
  .vues {
    width: 46px;
    display: flex;
    flex-direction: column;
    align-items: center;
    /* En haut du rail (retour de Jonathan, D524), pas au milieu. */
    justify-content: flex-start;
    padding-top: 12px;
    gap: 10px;
  }
  .vues :global(.vue) {
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    border-radius: 50%;
    border: 1px solid rgba(120, 190, 255, 0.18);
    background: rgba(4, 10, 22, 0.6);
    color: #8fb0d3;
  }
  .vues :global(.vue.active) {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.14);
    color: #43d1ff;
  }
  .vue.fermee {
    opacity: 0.4;
  }
  /* Posée sur la carte : seuls les boutons se voient, et la carte se fait glisser entre eux. */
  .vues.dessus {
    pointer-events: none;
  }
  .vues.dessus :global(.vue) {
    pointer-events: auto;
    background: rgba(4, 10, 22, 0.82);
  }
  .vues.dessus .vue.fermee {
    opacity: 0.6;
  }
</style>
