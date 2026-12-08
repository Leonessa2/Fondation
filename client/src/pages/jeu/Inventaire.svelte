<script lang="ts">
  // L'inventaire (maquette : dock « INVENTAIRE · N objets ») : tout ce que contient l'Entrepôt,
  // en tuiles. Un clic ouvre la fiche de l'objet. Les objets qui vont dans le bâtiment ouvert
  // sont mis en avant, les autres grisés.
  import { jeu, nomObjet, unites } from '../../lib/base.svelte';
  import { accepte, batimentDuModule, destination, PRODUCTION } from '../../lib/batiments';
  import { CHEMIN_METROPOLE } from '../../lib/ecrans';
  import Lien from '../../lib/Lien.svelte';
  import { nombre, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { COULEURS_GENERATION, dessinObjet } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import { basculer, estSelection } from '../../lib/interface.svelte';
  import { montre, pret, TUTO } from '../../lib/visio.svelte';
  import { VIEUX_STOCK } from '../../lib/tourelles';
  import textes from '../../textes/fr.json';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { VueBase } from '../../types/VueBase';

  let { vue, batiment, grand = false }: { vue: VueBase; batiment: IdBatiment | null; grand?: boolean } = $props();

  const t = textes.jeu.inventaire;
  const filtres: Record<string, string> = t.filtres;
  const catalogue = jeu.catalogue!;
  const ORDRE = ['ressource', 'piece', 'combustible', 'equipement', 'robot', 'baie', 'personnel', 'outil', 'module', 'defense', 'vehicule', 'vaisseau'];

  let filtre = $state<string | null>(null);

  // Prise en main (D529) : l'Entrepôt n'est pas répertorié. On n'y voit que le minerai brut, puis
  // les robots d'entretien quand l'IA les a retrouvés ; l'Hexatag, lui, reste dans la main du joueur.
  const etape = $derived(vue.etat.tutoriel);
  const debut = $derived(etape < TUTO.LIBRE);
  const INCONNUS = Array.from({ length: 11 }, (_, rang) => rang);
  function repertorie(objet: string): boolean {
    if (objet === 'hexatag') return false;
    // Après la Raffinerie, l'Entrepôt est répertorié en entier (chapitre des déchets, D552).
    if (!debut || etape >= TUTO.RELANCER_RECYCLEUR) return true;
    if (objet === 'robx_0') return etape >= TUTO.VOIR_ROBOTS;
    if (objet === VIEUX_STOCK) return etape >= TUTO.POSER_TOURELLES;
    return objet === 'minerai_brut' || jeu.catalogue!.objets.objet.find((o) => o.id === objet)?.categorie === 'vehicule';
  }
  /** Pendant la prise en main, seul ce qui se pose s'examine (sa fiche s'ouvre dans le visiophone). */
  function choisir(objet: string) {
    const utile =
      (objet === 'robx_0' && etape >= TUTO.POSER_ROBOTS) ||
      objet === VIEUX_STOCK ||
      (objet === 'minerai_brut' && etape === TUTO.RAFFINER) ||
      (objet === catalogue.production.recycleur.objet && etape === TUTO.CHARGER_SCORIES) ||
      (objet === catalogue.production.recycleur.module_auto && etape === TUTO.RECYCLAGE_AUTO);
    if (!debut || utile) basculer({ genre: 'objet', objet });
  }
  /** Vrai si la prise en main désigne cette tuile. */
  function designe(objet: string): boolean {
    if (!pret() || estSelection({ genre: 'objet', objet })) return false;
    if (objet === VIEUX_STOCK) return etape === TUTO.POSER_TOURELLES && batiment === 'perimetre';
    if (objet === 'minerai_brut') return etape === TUTO.RAFFINER && batiment === 'raffinerie';
    if (objet === catalogue.production.recycleur.objet) return etape === TUTO.CHARGER_SCORIES && batiment === 'recycleur';
    if (objet === catalogue.production.recycleur.module_auto) return etape === TUTO.RECYCLAGE_AUTO && batiment === 'recycleur' && !(vue.etat.modules?.recycleur ?? []).includes(objet);
    if (objet !== 'robx_0') return false;
    return (
      ((etape === TUTO.POSER_ROBOTS || etape === TUTO.REMETTRE_FOREUSE) && batiment === 'foreuse') ||
      (etape === TUTO.AFFECTER_MAINTENANCE && batiment === 'chantier')
    );
  }

  const objets = $derived(
    ORDRE.flatMap((categorie) =>
      catalogue.objets.objet
        .filter((fiche) => fiche.categorie === categorie)
        .map((fiche) => ({ fiche, quantite: vue.etat.entrepot[fiche.id] ?? 0 }))
        // Un reste de moins d'une unité ne se voit pas : ni tuile, ni image (D538).
        .filter((ligne) => ligne.quantite >= 1 - 1e-9)
        .filter((ligne) => repertorie(ligne.fiche.id)),
    ),
  );
  const categories = $derived(ORDRE.filter((categorie) => objets.some((o) => o.fiche.categorie === categorie)));
  const actif = $derived(filtre !== null && categories.includes(filtre) ? filtre : null);
  /** Vrai si l'objet se pose dans le bâtiment ouvert. */
  function compatible(categorie: string, objet?: string): boolean {
    // Les robots (d'entretien et ROBX) servent aussi au Chantier : équipe de maintenance (D533, D572).
    if (objet !== undefined && /^robx_\d$/.test(objet) && batiment === 'chantier') return true;
    // D572 : chaque bâtiment de production prend ce que ses lignes traitent, et ses modules.
    if (objet !== undefined && batiment !== null && PRODUCTION.includes(batiment)) {
      if (!debut) return accepte(catalogue, batiment, objet) || batimentDuModule(catalogue, objet) === batiment;
      if (batiment === 'raffinerie') return objet === catalogue.production.raffinerie.entree;
      if (batiment === 'recycleur') return objet === catalogue.production.recycleur.objet || objet === catalogue.production.recycleur.module_auto;
    }
    return batiment !== null && destination(categorie) === batiment;
  }
  // La barre du bas ne propose que ce qui sert dans le bâtiment ouvert (D524) ; sur le résumé de
  // la base et dans l'Entrepôt lui-même, on voit tout.
  const limiter = $derived(!grand && batiment !== null && batiment !== 'entrepot');
  const visibles = $derived(
    limiter
      ? objets.filter((o) => compatible(o.fiche.categorie, o.fiche.id))
      : actif === null
        ? objets
        : objets.filter((o) => o.fiche.categorie === actif),
  );
  const b = $derived(vue.bilan);
  const plein = $derived(b.entrepot_capacite_kg > 0 ? (b.entrepot_kg / b.entrepot_capacite_kg) * 100 : 0);

  /** Quantité en très court sur la tuile : « ×3 », « 850 », « 1,2k », « 12k ». */
  function court(objet: string, vrac: boolean, quantite: number): string {
    if (!vrac) return `×${unites(objet, quantite)}`;
    if (quantite < 1000) return nombre(quantite);
    if (quantite < 10_000) return `${nombre(quantite / 1000, 1)}k`;
    return `${nombre(quantite / 1000)}k`;
  }

  function generation(objet: string): number | null {
    const trouve = /_(\d)$/.exec(objet);
    return trouve ? Number(trouve[1]) : null;
  }

  const trier = $derived(batiment !== null && batiment !== 'entrepot');
</script>

<section class="inventaire" class:grand class:dock={!grand}>
  <div class="tete">
    <h3>
      {!grand && debut ? textes.jeu.tutoriel.foreuse.rapide : t.titre}
      {#if grand && !debut}
        <span class="compte">· {objets.length === 1 ? t.un_objet : remplir(t.objets, { n: objets.length })}</span>
      {/if}
    </h3>
    {#if grand && !debut}
      <!-- Le remplissage se lit sous le titre (D526). -->
      <p class="plein">
        <span class="fil">
          <span
            style:width="{Math.min(100, plein)}%"
            style:background={b.entrepot_bloque ? '#ff6b6b' : plein > 100 ? '#ffb547' : '#43d1ff'}
          ></span>
        </span>
        <span class="poids" class:ba={b.entrepot_bloque} class:wa={!b.entrepot_bloque && b.entrepot_surcharge_pct > 0}>
          {nombre(b.entrepot_kg / 1000, 1)} / {nombre(b.entrepot_capacite_kg / 1000, 1)} t · {nombre(plein)} %
        </span>
      </p>
    {/if}
    {#if grand && !debut && categories.length > 1}
      <div class="filtres" role="group" aria-label={t.filtrer}>
        <button aria-pressed={actif === null} onclick={() => (filtre = null)}>{t.tout}</button>
        {#each categories as categorie (categorie)}
          <button aria-pressed={actif === categorie} onclick={() => (filtre = categorie)}>
            {filtres[categorie] ?? categorie}
          </button>
        {/each}
      </div>
    {/if}
  </div>

  {#if visibles.length === 0 && !(grand && debut)}
    <p class="note vide">
      {#if batiment === 'centrale' && !debut}
        <!-- La Centrale se recharge depuis cette barre (D572) : sans combustible, on file en acheter. -->
        {t.sans_combustible}
        <Lien vers={CHEMIN_METROPOLE} classe="btn sm">{t.acheter_combustible}</Lien>
      {:else}
        {limiter && objets.length > 0 ? t.rien_ici : t.vide}
      {/if}
    </p>
  {:else}
    <div class="grille" class:deux={!grand && visibles.length > 14}>
      {#each visibles as { fiche, quantite } (fiche.id)}
        {@const dessin = dessinObjet(fiche.id, fiche.categorie)}
        {@const gen = generation(fiche.id)}
        <button
          class="tuile"
          class:pour-ici={trier && compatible(fiche.categorie, fiche.id)}
          class:ailleurs={trier && !compatible(fiche.categorie, fiche.id)}
          class:choisie={estSelection({ genre: 'objet', objet: fiche.id })}
          class:clignote={designe(fiche.id)}
          class:encadre={fiche.id === 'robx_0' && montre('robots')}
          title={nomObjet(fiche.id)}
          onclick={() => choisir(fiche.id)}
        >
          {#if photoObjet(fiche.id)}
            <img class="photo" src={photoObjet(fiche.id)} alt="" />
          {:else}
            <Icone trace={dessin.trace} couleur={dessin.couleur} taille={34} />
          {/if}
          <span class="quantite">{court(fiche.id, fiche.vrac, quantite)}</span>
          <span class="nom" style:color={gen === null ? undefined : COULEURS_GENERATION[gen]}>{nomObjet(fiche.id)}</span>
        </button>
      {/each}
      {#if grand && debut}
        {#each INCONNUS as rang (rang)}
          <span class="tuile inconnu" style:--rang={rang}><span class="nom">{textes.jeu.tutoriel.entrepot.inconnu}</span></span>
        {/each}
      {/if}
    </div>
    {#if grand && debut}<p class="note">{textes.jeu.tutoriel.entrepot.note}</p>{/if}
  {/if}
</section>

<style>
  .tuile.inconnu {
    cursor: default;
    border: 1px dashed rgba(120, 190, 255, 0.16);
    background: rgba(2, 6, 14, 0.5);
  }
  .tuile.inconnu .nom {
    z-index: 1;
    background: rgba(2, 6, 14, 0.85);
    color: #9db6d8;
  }
  /* Pas encore répertorié : une image de bruit, qui saute par moments (D539). */
  .tuile.inconnu::before,
  .tuile.inconnu::after {
    content: '';
    position: absolute;
    inset: 0;
    background: url('../../images/bruit.svg') 0 0 / 160px;
    animation:
      bruit 0.7s steps(1, end) infinite,
      saut 4.3s steps(1, end) infinite;
    animation-delay: calc(var(--rang) * -0.13s), calc(var(--rang) * -0.9s);
  }
  /* La même image, décalée et teintée : une tranche qui se décroche pendant un saut. */
  .tuile.inconnu::after {
    opacity: 0;
    filter: sepia(1) hue-rotate(140deg) saturate(3) brightness(1.8);
    animation-name: bruit, tranche;
  }
  @keyframes bruit {
    14% {
      background-position: 37px 91px;
    }
    28% {
      background-position: 112px 23px;
    }
    42% {
      background-position: 71px 140px;
    }
    57% {
      background-position: 9px 58px;
    }
    71% {
      background-position: 133px 104px;
    }
    85% {
      background-position: 54px 12px;
    }
  }
  @keyframes saut {
    88% {
      transform: translateX(-5px) skewX(-8deg);
      filter: brightness(1.7);
    }
    91% {
      transform: translateX(6px);
      filter: brightness(0.6);
    }
    94%,
    100% {
      transform: none;
      filter: none;
    }
  }
  @keyframes tranche {
    88% {
      opacity: 0.9;
      clip-path: inset(18% 0 62% 0);
      transform: translateX(12px);
    }
    91% {
      opacity: 0.9;
      clip-path: inset(58% 0 20% 0);
      transform: translateX(-14px);
    }
    94%,
    100% {
      opacity: 0;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .tuile.inconnu::before,
    .tuile.inconnu::after {
      animation: none;
    }
  }
  .inventaire {
    display: flex;
    gap: 14px;
    min-width: 0;
  }
  /* En bas de la vue Composant. */
  .dock {
    flex: none;
    padding: 7px 14px 8px 18px;
    background: rgba(2, 6, 14, 0.94);
    border-top: 1px solid rgba(120, 190, 255, 0.16);
  }
  /* Dans le bâtiment Entrepôt (et sur téléphone) : toute la place. */
  .grand {
    flex-direction: column;
    gap: 10px;
  }

  .tete {
    display: flex;
    flex-direction: column;
    gap: 5px;
    flex: none;
  }
  .dock .tete {
    justify-content: center;
  }
  h3 {
    font-size: 12px;
    letter-spacing: 3px;
  }
  .compte {
    color: #8fb0d3;
    letter-spacing: 1px;
  }
  .plein {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .plein .fil {
    flex: 1;
  }
  .poids {
    flex: none;
    font: 12px var(--mono);
    color: #9fdcff;
  }
  .filtres {
    display: flex;
    flex-wrap: wrap;
    gap: 3px;
  }
  .filtres button {
    height: 20px;
    padding: 0 6px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: transparent;
    color: #8fb0d3;
    font: 700 9.5px var(--titre);
    letter-spacing: 1px;
    text-transform: uppercase;
    cursor: pointer;
  }
  .filtres button[aria-pressed='true'] {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.16);
    color: #e8f3ff;
  }
  :global(.fd.etroit) .filtres button {
    height: 32px;
    padding: 0 10px;
    font-size: 11px;
  }
  .vide {
    align-self: center;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 12px;
  }

  .grille {
    flex: 1;
    min-width: 0;
    display: grid;
    grid-auto-flow: column;
    grid-auto-columns: var(--item);
    grid-template-rows: var(--item);
    gap: 4px;
    overflow-x: auto;
    padding-bottom: 2px;
    scrollbar-width: thin;
    scrollbar-color: rgba(120, 190, 255, 0.3) transparent;
  }
  .grille.deux {
    grid-template-rows: repeat(2, var(--item));
  }
  .grand .grille {
    grid-auto-flow: row;
    grid-template-columns: repeat(auto-fill, var(--item));
    grid-auto-rows: var(--item);
    gap: 6px;
    grid-template-rows: none;
    overflow: visible;
  }
  .tuile {
    position: relative;
    display: grid;
    place-items: center;
    padding: 0 0 14px;
    border: 1px solid rgba(120, 190, 255, 0.14);
    background: radial-gradient(circle at 50% 38%, rgba(120, 190, 255, 0.12), rgba(2, 6, 14, 0.6) 75%);
    cursor: pointer;
    overflow: hidden;
    transition:
      border-color 0.15s,
      filter 0.15s;
  }
  .tuile:hover {
    border-color: #43d1ff;
    filter: none;
  }
  .tuile.pour-ici {
    border-color: rgba(67, 209, 255, 0.55);
  }
  .tuile.ailleurs {
    filter: grayscale(1) brightness(0.5);
  }
  .tuile.choisie {
    border-color: #43d1ff;
    box-shadow: inset 0 0 0 1px #43d1ff;
    filter: none;
  }
  .photo {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .quantite {
    z-index: 1;
    padding: 0 3px;
    background: rgba(2, 6, 14, 0.75);
    position: absolute;
    top: 2px;
    right: 3px;
    font: 11px var(--mono);
    color: #e8f3ff;
    text-shadow: 0 0 4px #000;
  }
  .nom {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    height: 15px;
    padding: 0 2px;
    background: rgba(2, 6, 14, 0.85);
    color: #c9dbef;
    font: 600 10px/15px var(--titre);
    letter-spacing: 0.2px;
    text-align: center;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
