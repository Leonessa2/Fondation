<script lang="ts">
  // Le rail de gauche (maquette NavRail) : les lieux du joueur, puis les quatre vues.
  import { jeu, voitSuperviseurs } from '../../lib/base.svelte';
  import { CHEMIN_BASTIONS, CHEMIN_COUVEES, CHEMIN_INFRASTRUCTURES, CHEMIN_MARCHE_NOIR, CHEMIN_SUPERVISEURS, cheminVue, memeSujet, SUJET_BASE, type Lieu, type Sujet } from '../../lib/ecrans';
  import { nomFlotte } from '../../lib/flottes';
  import Icone from '../../lib/Icone.svelte';
  import { dessinObjet, SIGNES, VUES } from '../../lib/icones';
  import { IMAGES, PHOTOS_ESSAIM, photoObjet } from '../../lib/images';
  import Lien from '../../lib/Lien.svelte';
  import { ui } from '../../lib/interface.svelte';
  import { nomVille, villesConnues } from '../../lib/villes';
  import { attente, baseVisee, capitaleVisee, choixVille, flottesOuvertes, flotteVisee, metropoleVisee, montre, planeteOuverte, planeteVisee, pret, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import { IMAGES_INFRA } from '../../lib/infrastructures';
  import type { VueBase } from '../../types/VueBase';
  import Villes from './Villes.svelte';

  let { lieu, vue }: { lieu: Lieu; vue: VueBase } = $props();

  // Les lieux s'ouvrent un à un pendant la prise en main (D529).
  const etape = $derived(vue.etat.tutoriel);
  /** La page aérée d'un bâtiment, en jeu libre (D558) : son décor passe sous la colonne des vues. */
  const pageAeree = $derived((lieu.vue === 'composant' && lieu.batiment !== null) || (lieu.vue === 'capitale' && lieu.service === null));
  // Depuis la Métropole, c'est le bouton de la base qui clignote quand l'IA y attend le joueur.
  const viseBase = $derived(lieu.vue !== 'composant' && (baseVisee(etape) || montre('base')));
  // D569 : la colonne choisit le sujet. D576 : un clic sur un sujet ouvre toujours d'abord sa vue Composant
  // (la base, la flotte, la Métropole) ; les vues Espace et Planète se choisissent ensuite, plus bas.
  const sujet = $derived(ui.sujet);
  const vers = (s: Sujet) => cheminVue('composant', s);
  // La Capitale a son propre bouton : le sujet d'avant (la Base, D745, ou la Métropole) ne reste pas allumé ;
  // seule la vignette du lieu où l'on est s'allume (bug du 08/12).
  const choisi = (s: Sujet) =>
    memeSujet(sujet, s) && !['dossier', 'wiki', 'admin', 'rapport', 'capitale', 'reseau', 'bastion', 'superviseur', 'couvee', 'marchenoir'].includes(lieu.vue);
  const surCarte = $derived(lieu.vue === 'planete' || lieu.vue === 'espace' || lieu.vue === 'galaxie' || lieu.vue === 'surface');
  const flottes = $derived(flottesOuvertes(etape) ? Math.max(1, vue.places.flottes) : 0);
  const ailleurs = $derived(
    lieu.vue !== 'metropole' || (etape === TUTO.REVENDRE && lieu.ville !== vue.etat.metropole),
  );
  const viseMetro = $derived(choixVille() ? !ui.villes : ailleurs && metropoleVisee(etape) && pret());
  const viseCapitale = $derived(capitaleVisee(etape) && pret() && lieu.vue !== 'capitale');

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

<!-- Sur la carte, dans la rue d'une Métropole (D557), le décor passe sous la colonne des vues. -->
<nav class="rail" class:sur-carte={surCarte || (lieu.vue === 'metropole' && !lieu.compagnie) || pageAeree} aria-label={t.lieux}>
  <div class="lieux">
    <Lien
      vers={vers(SUJET_BASE)}
      classe={`vignette${choisi(SUJET_BASE) ? ' actif' : ''}${viseBase && !surCarte ? ' clignote' : ''}`}
    >
      <img src={IMAGES.base} alt="" />
      <span class="bandeau">{t.base}</span>
      <span class="hors-ecran">{jeu.nom}</span>
    </Lien>
    <!-- Les emplacements de flotte (D544) : un par flotte permise par le Spatioport. -->
    {#each { length: flottes }, numero (numero)}
      {@const vehicule = vue.etat.flottes[numero]?.vaisseaux[0]?.modele}
      {@const ici = choisi({ genre: 'flotte', numero })}
      <Lien
        vers={vers({ genre: 'flotte', numero })}
        classe={`vignette emplacement${vehicule ? '' : ' libre'}${ici ? ' actif' : numero === 0 && flotteVisee(etape) ? ' clignote' : ''}`}
      >
        {#if vehicule && photoObjet(vehicule)}
          <img src={photoObjet(vehicule)} alt="" />
        {:else if vehicule}
          {@const dessin = dessinObjet(vehicule, 'vaisseau')}
          <Icone trace={dessin.trace} couleur={dessin.couleur} taille={30} />
        {/if}
        <span class="bandeau">{nomFlotte(vue, numero)}</span>
      </Lien>
    {/each}

    <span class="vide"></span>
    <span class="trait"></span>

    <!-- D888 : les Superviseurs et les Bastions de la planète, au-dessus de la Métropole et de la Capitale ; chacun ouvre
         sa page de distribution, les plus proches de la base en tête. Après la prise en main. -->
    <!-- D897 (essai seulement) : le camp de marché noir et la couvée la plus proche, au-dessus des Superviseurs, pour
         suivre leur production pendant le développement. -->
    {#if jeu.tempsReglable}
      <Lien vers={CHEMIN_MARCHE_NOIR} classe={`vignette essai${lieu.vue === 'marchenoir' ? ' actif' : ''}`}>
        <img src={IMAGES.campNoir} alt="" />
        <span class="bandeau">{t.marche_noir}</span>
        <span class="hors-ecran">{textes.jeu.marche_noir_essai.titre}</span>
      </Lien>
      <!-- D901 : toutes les couvées, comme la page des Bastions. -->
      <Lien
        vers={CHEMIN_COUVEES}
        classe={`vignette essai${lieu.vue === 'couvee' || (lieu.vue === 'reseau' && lieu.sorte === 'couvees') ? ' actif' : ''}`}
      >
        <img src={PHOTOS_ESSAIM.ruche ?? IMAGES.hordeTete} alt="" />
        <span class="bandeau">{t.couvee}</span>
        <span class="hors-ecran">{textes.jeu.reseau.couvees}</span>
      </Lien>
    {/if}
    {#if etape >= TUTO.LIBRE}
      {#if voitSuperviseurs(vue)}
      <Lien vers={CHEMIN_SUPERVISEURS} classe={`vignette${(lieu.vue === 'reseau' && lieu.sorte === 'superviseurs') || lieu.vue === 'superviseur' ? ' actif' : ''}`}>
        <img src={IMAGES.superviseur} alt="" />
        <span class="bandeau">{t.superviseurs}</span>
        <span class="hors-ecran">{textes.jeu.reseau.superviseurs}</span>
      </Lien>
      {/if}
      <Lien
        vers={CHEMIN_BASTIONS}
        classe={`vignette${(lieu.vue === 'reseau' && lieu.sorte === 'bastions') || lieu.vue === 'bastion' ? ' actif' : ''}`}
      >
        <img src={IMAGES.bastion} alt="" />
        <span class="bandeau">{t.bastions}</span>
        <span class="hors-ecran">{textes.jeu.reseau.bastions}</span>
      </Lien>
      <!-- D1157 : les infrastructures de la carte, leurs fiches. -->
      <Lien
        vers={CHEMIN_INFRASTRUCTURES}
        classe={`vignette${lieu.vue === 'infrastructures' || lieu.vue === 'infrastructure' ? ' actif' : ''}`}
      >
        <img src={IMAGES_INFRA.mine} alt="" />
        <span class="bandeau">{t.infra}</span>
        <span class="hors-ecran">{textes.jeu.infra.titre}</span>
      </Lien>
    {/if}
    <!-- La Métropole n'apparaît qu'au message où l'IA y envoie le joueur (D531). -->
    {#if etape > TUTO.OUVRIR_METROPOLE || (etape === TUTO.OUVRIR_METROPOLE && pret())}
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <div class="metro" onpointerenter={entrer} onpointerleave={sortir} onclick={cliquer}>
        <Lien
          vers={vers({ genre: 'metropole', ville: null })}
          classe={`vignette${choisi({ genre: 'metropole', ville: null }) ? ' actif' : ''}${viseMetro ? ' clignote' : ''}`}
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
    <!-- La Capitale (D628) : ses institutions, dont la Chambre de Commerce. D984 : dès l'étape des annonces (Preum's). -->
    {#if etape >= TUTO.OUVRIR_ANNONCES}
      <Lien vers="/capitale" classe={`vignette${lieu.vue === 'capitale' ? ' actif' : ''}${viseCapitale ? ' clignote' : ''}`}>
        <img src={IMAGES.capitale} alt="" />
        <span class="bandeau">{t.capitale}</span>
      </Lien>
    {/if}
  </div>

  <div class="vues" class:dessus={surCarte || (lieu.vue === 'metropole' && !lieu.compagnie) || pageAeree}>
    <!-- L'IA demande de changer de vue : une étiquette la nomme, à côté de son icône (D545). -->
    {#snippet etiquette(nom: string)}<span class="etiquette" aria-hidden="true">{nom}</span>{/snippet}
    {#each VUES_AVANT as vue (vue)}
      {#if vue === 'planete' && planeteOuverte(etape)}
        <Lien
          vers={cheminVue('planete', sujet)}
          classe={`vue${lieu.vue === 'planete' || lieu.vue === 'surface' ? ' active' : planeteVisee(etape) ? ' clignote' : ''}`}
        >
          <Icone trace={VUES.planete} taille={20} />
          <span class="hors-ecran">{t.vues.planete}</span>
          {#if lieu.vue !== 'planete' && planeteVisee(etape)}{@render etiquette(t.vues.planete)}{/if}
        </Lien>
      {:else if vue === 'espace' && etape >= TUTO.LIBRE}
        <Lien vers={cheminVue('espace', sujet)} classe={`vue${lieu.vue === 'espace' || lieu.vue === 'galaxie' ? ' active' : ''}`}>
          <Icone trace={VUES.espace} taille={20} />
          <span class="hors-ecran">{t.vues.espace}</span>
        </Lien>
      {:else}
        <span class="vue fermee" title="{t.vues[vue]} · {t.bientot}">
          <Icone trace={VUES[vue]} taille={20} />
          <span class="hors-ecran">{t.vues[vue]} ({t.bientot})</span>
        </span>
      {/if}
    {/each}
    <!-- Les vues sont celles du sujet choisi au-dessus (D534, D569) : la Métropole et les flottes ont aussi leur vue Composant. -->
    <Lien
      vers={surCarte && viseBase
        ? cheminVue('composant', SUJET_BASE)
        : cheminVue('composant', sujet) + (lieu.vue === 'flotte' && lieu.vehicule !== null ? `/${lieu.vehicule + 1}` : '')}
      classe={!surCarte ? 'vue active' : viseBase ? 'vue clignote' : 'vue'}
    >
      <Icone trace={VUES.composant} taille={20} />
      <span class="hors-ecran">{t.vues.composant}</span>
      {#if surCarte && viseBase}{@render etiquette(t.vues.composant)}{/if}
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
  /* D897 : les vignettes d'essai (marché noir, couvée) : bord en pointillé, pour ne pas les confondre avec le jeu. */
  .lieux :global(.vignette.essai) {
    border-style: dashed;
    border-color: rgba(255, 181, 71, 0.6);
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
    padding: 2px 0;
    background: rgba(2, 6, 14, 0.85);
    color: #e8f3ff;
    /* V5 (7) : 11 px au moins ; la forme du rail ne change pas. */
    font: 700 11px/1.1 var(--titre);
    letter-spacing: 0;
    text-align: center;
    text-transform: uppercase;
  }
  .lieux :global(.emplacement) {
    display: grid;
    place-items: start center;
    padding-top: 5px;
    background: radial-gradient(circle at 50% 40%, rgba(67, 209, 255, 0.2), rgba(2, 6, 14, 0.8));
    color: #8fb0d3;
  }
  .lieux :global(.emplacement.libre) {
    border-style: dashed;
    padding-top: 10px;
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
  .rail .vues :global(.vue.clignote) {
    position: relative;
    z-index: 2;
    background: #ffb547;
    border-color: #ffb547;
    color: #1c1002;
  }
  .etiquette {
    position: absolute;
    left: calc(100% + 14px);
    top: 50%;
    padding: 8px 14px 8px 16px;
    background: #ffb547;
    color: #1c1002;
    font: 700 15px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
    white-space: nowrap;
    clip-path: polygon(10px 0, 100% 0, 100% 100%, 10px 100%, 0 50%);
    transform: translateY(-50%);
    animation: appel 0.9s ease-in-out infinite alternate;
  }
  @keyframes appel {
    to {
      transform: translate(8px, -50%);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .etiquette {
      animation: none;
    }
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
