<script lang="ts">
  // L'inventaire (maquette : dock « INVENTAIRE · N objets ») : tout ce que contient l'Entrepôt,
  // en tuiles. Un clic ouvre la fiche de l'objet. Les objets qui vont dans le bâtiment ouvert
  // sont mis en avant, les autres grisés.
  import { agir, jeu, nomObjet, unites } from '../../lib/base.svelte';
  import { accepte, batimentsDuModule, demande, destination, PRODUCTION } from '../../lib/batiments';
  import { enReserve, estMunition, garde } from '../../lib/defense';
  import { nombre, poids, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { COULEURS_GENERATION, dessinObjet } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import { basculer, estSelection, ui } from '../../lib/interface.svelte';
  import { mesMissiles } from '../../lib/missiles';
  import { examinable, montre, pret, repertorie, TUTO } from '../../lib/visio.svelte';
  import { VIEUX_STOCK } from '../../lib/tourelles';
  import textes from '../../textes/fr.json';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { VueBase } from '../../types/VueBase';

  let { vue, batiment }: { vue: VueBase; batiment: IdBatiment | null } = $props();

  const t = textes.jeu.inventaire;
  const catalogue = jeu.catalogue!;
  // D889 : les roches brutes (vidées de l'Excavation) se voient, et se chargent dans la Raffinerie.
  const ORDRE = ['ressource', 'roche', 'vivre', 'piece', 'combustible', 'equipement', 'robot', 'mecha', 'baie', 'personnel', 'outil', 'module', 'defense', 'munition', 'vehicule', 'vaisseau'];

  const etape = $derived(vue.etat.tutoriel);
  const debut = $derived(etape < TUTO.LIBRE);
  function choisir(objet: string) {
    if (examinable(etape, objet)) basculer({ genre: 'objet', objet });
  }
  /** Vrai si la prise en main désigne cette tuile. */
  function designe(objet: string): boolean {
    if (!pret() || estSelection({ genre: 'objet', objet })) return false;
    if (objet === VIEUX_STOCK) return etape === TUTO.POSER_TOURELLES && batiment === 'perimetre';
    if (objet === 'minerai_brut') return etape === TUTO.RAFFINER && batiment === 'raffinerie';
    if (objet !== 'robx_1') return false;
    return (
      (etape === TUTO.POSER_ROBOTS && batiment === 'foreuse') ||
      (etape === TUTO.AFFECTER_MAINTENANCE && batiment === 'chantier')
    );
  }

  const objets = $derived(
    ORDRE.flatMap((categorie) =>
      catalogue.objets.objet
        .filter((fiche) => fiche.categorie === categorie)
        .map((fiche) => ({ fiche, quantite: batiment === 'perimetre' && !debut && !estMunition(catalogue, fiche.id) && garde(catalogue, fiche.id) ? enReserve(vue, fiche.id) : (vue.etat.entrepot[fiche.id] ?? 0) }))
        // Un reste de moins d'une unité ne se voit pas : ni tuile, ni image (D538).
        .filter((ligne) => ligne.quantite >= 1 - 1e-9)
        .filter((ligne) => repertorie(etape, ligne.fiche.id)),
    ),
  );
  /** Vrai si l'objet se pose dans le bâtiment ouvert. */
  function compatible(categorie: string, objet?: string): boolean {
    // Les robots (ROBX) servent aussi au Chantier : équipe de maintenance (D533, D572).
    if (objet !== undefined && /^robx_\d$/.test(objet) && batiment === 'chantier') return true;
    // D572 : chaque bâtiment de production prend ce que ses lignes traitent, et ses modules.
    if (objet !== undefined && batiment !== null && PRODUCTION.includes(batiment)) {
      if (!debut) return (accepte(catalogue, batiment, objet) && demande(catalogue, vue, batiment, objet)) || batimentsDuModule(catalogue, objet).includes(batiment);
      if (batiment === 'raffinerie') return objet === catalogue.production.raffinerie.entree;
      if (batiment === 'recycleur') return objet === catalogue.production.recycleur.objet || objet === catalogue.production.recycleur.module_auto;
    }
    // D1433 : la Cuisine puise ses denrées dans l'Entrepôt.
    if (objet !== undefined && batiment === 'cuisine') return accepte(catalogue, 'cuisine', objet);
    // D1435, D2081 : au Périmètre, tout ce que son stockage garde ; D2083 : le radar va au Commandement.
    if (objet?.startsWith('radar_perimetre_')) return batiment === 'commandement';
    if (objet !== undefined && batiment === 'perimetre' && !debut) return garde(catalogue, objet);
    // D1816, D1845 : au Lance-missiles, les missiles de sa ligue.
    if (objet !== undefined && batiment === 'lance_missiles') return mesMissiles(catalogue, vue).includes(objet);
    return batiment !== null && destination(categorie) === batiment;
  }
  // La barre du bas ne propose que ce qui sert dans le bâtiment ouvert (D524) ; sur le résumé de
  // la base et dans l'Entrepôt lui-même, on voit tout.
  const limiter = $derived(batiment !== null && batiment !== 'entrepot');
  /** D913 (Preda : « l'inventaire doit me proposer la chaudière Gen I quand je suis sur la page Chaudières, car
   *  c'est là qu'elle va ») : dans la Centrale, chaque sous-page ne propose que ce qui s'y pose. */
  function dansLOnglet(categorie: string, objet: string): boolean {
    if (batiment !== 'centrale' || debut || ui.onglet === null) return true;
    const piece = /^(pompe|chaudiere|turbine)_\d$/.exec(objet)?.[1];
    if (piece !== undefined) return ui.onglet === piece;
    if (categorie === 'combustible') return ui.onglet === 'chaudiere';
    // Outils et modules : dans le panneau des modules, sur Machines et les trois étages.
    return ['machines', 'pompe', 'chaudiere', 'turbine'].includes(ui.onglet);
  }
  const visibles = $derived(
    limiter ? objets.filter((o) => compatible(o.fiche.categorie, o.fiche.id) && dansLOnglet(o.fiche.categorie, o.fiche.id)) : objets,
  );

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

  // D1105 (Preda : « une option pour charger tout le minerai dans la Raffinerie dans la barre rapide ») : sur la page de
  // la Raffinerie, un bouton charge toutes les roches de l'Entrepôt d'un coup.
  const roches = $derived(batiment === 'raffinerie' && !debut ? visibles.filter((o) => o.fiche.categorie === 'roche') : []);
  const kgRoches = $derived(roches.reduce((n, o) => n + o.quantite * o.fiche.poids_kg, 0));
  function toutCharger() {
    void agir({ type: 'charger_minerai' }, remplir(t.tout_charge, { n: roches.length, kg: poids(kgRoches) }));
  }
</script>

<!-- D1432 (P1d) : rien ne sert ici, rien ne s'affiche. -->
{#if visibles.length > 0 || !limiter || debut}
<section class="inventaire dock">
  <div class="tete">
    <h3>{debut ? textes.jeu.tutoriel.foreuse.rapide : t.titre}</h3>
    {#if roches.length > 0}
      <button class="tout" disabled={jeu.occupe} title={remplir(t.tout_charger_titre, { n: roches.length, kg: poids(kgRoches) })} onclick={toutCharger}>{t.tout_charger}</button>
    {/if}
  </div>

  {#if visibles.length === 0}
    <p class="note vide">
      {#if batiment === 'centrale' && !debut && ui.onglet === 'chaudiere'}
        <!-- La Centrale se recharge depuis cette barre (D572). D908 : sans lien d'achat (Preda). -->
        {t.sans_combustible}
      {:else}
        {limiter && objets.length > 0 ? (batiment === 'centrale' && ui.onglet !== null ? t.rien_ici_onglet : t.rien_ici) : t.vide}
      {/if}
    </p>
  {:else}
    <!-- D998 (Preda : « les items de la barre rapide prennent trop de hauteur, on ne voit presque plus l'interface ») :
         une seule rangée de petites tuiles, qui défile de côté. -->
    <div class="grille">
      {#each visibles as { fiche, quantite } (fiche.id)}
        {@const dessin = dessinObjet(fiche.id, fiche.categorie)}
        {@const gen = generation(fiche.id)}
        <button
          class="tuile"
          class:pour-ici={trier && compatible(fiche.categorie, fiche.id)}
          class:ailleurs={trier && !compatible(fiche.categorie, fiche.id)}
          class:choisie={estSelection({ genre: 'objet', objet: fiche.id })}
          class:clignote={designe(fiche.id)}
          class:encadre={fiche.id === 'robx_1' && montre('robots')}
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
    </div>
  {/if}
</section>
{/if}

<style>
  .inventaire {
    display: flex;
    gap: 14px;
    min-width: 0;
  }
  /* En bas de la vue Composant. */
  .dock {
    --tuile: 52px;
    flex: none;
    padding: 5px 14px 5px 18px;
    background: rgba(2, 6, 14, 0.94);
    border-top: 1px solid rgba(120, 190, 255, 0.16);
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
  .tout {
    padding: 5px 8px;
    background: rgba(67, 209, 255, 0.12);
    border: 1px solid var(--cyan, #43d1ff);
    color: #dff6ff;
    font: 700 11px/1.1 Rajdhani, sans-serif;
    letter-spacing: 0.05em;
    text-transform: uppercase;
    white-space: nowrap;
    cursor: pointer;
  }
  :global(.fd.etroit) .tout {
    min-height: 44px;
    padding: 5px 14px;
    font-size: 13px;
  }
  .tout:hover:not(:disabled) {
    background: rgba(67, 209, 255, 0.25);
  }
  .tout:disabled {
    opacity: 0.5;
    cursor: wait;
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
    grid-auto-columns: var(--tuile);
    grid-template-rows: var(--tuile);
    gap: 4px;
    overflow-x: auto;
    padding-bottom: 2px;
    scrollbar-width: thin;
    scrollbar-color: rgba(120, 190, 255, 0.3) transparent;
  }
  .tuile {
    position: relative;
    display: grid;
    place-items: center;
    padding: 0 0 12px;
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
    font: 10px var(--mono);
    color: #e8f3ff;
    text-shadow: 0 0 4px #000;
  }
  .nom {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    height: 13px;
    padding: 0 2px;
    background: rgba(2, 6, 14, 0.85);
    color: #c9dbef;
    font: 600 10px/13px var(--titre);
    letter-spacing: 0.2px;
    text-align: center;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  /* V5 (6) : écran bas, la barre d'inventaire reste basse quand elle porte des objets. */
  @media (max-height: 860px) {
    .dock {
      max-height: 66px;
      overflow: hidden;
    }
  }
</style>
