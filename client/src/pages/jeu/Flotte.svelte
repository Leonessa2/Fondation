<script lang="ts">
  // La page d'une flotte (D545, D547). D'abord son résumé : ses véhicules, sa route, sa soute ; c'est
  // la flotte qui va sur la carte. Un clic sur un véhicule ouvre sa vue Composant (maquettes Vehicule
  // et MobileVehicule) : ses équipements, leur stockage, leurs niveaux. Emplacement libre : on y
  // choisit un ou plusieurs véhicules actifs du Spatioport.
  import { afficher, agir, fiche as ficheObjet, jeu, nomObjet, quantiteCourte, resumeVehicule } from '../../lib/base.svelte';
  import { coordonnees } from '../../lib/carte';
  import { cheminFlotte, cheminSurface, cheminVue } from '../../lib/ecrans';
  import {
    apports,
    avancee,
    caracteristiques,
    carburantTropFort,
    carburantUtilisable,
    contenuKg,
    coutAmelioration,
    destination,
    escale,
    estA,
    dureeSaut,
    fenetreSaut,
    planetesASauter,
    frein,
    prixReparationFlotte,
    ficheEquipement,
    ficheVaisseau,
    armureVehicule,
    manquants,
    moteurDe,
    nomManque,
    PROPULSION,
    masseFlotte,
    portanceDe,
    munitionsABord,
    munitionsAuPoste,
    munitionsFlotte,
    munitionsMax,
    partager,
    melangePossible,
    domaineVaisseau,
    nomNumerote, nomVaisseau,
    niveauDe,
    nomFlotte,
    nomLieu,
    placeDe,
    porteeCarburant,
    porteeRations,
    allures,
    aSec,
    marcheurs,
    liquides,
    reservoirMax,
    rangementDe,
    refusDepart,
    soute,
    souteMax,
    souteVehicule,
    surchargePct,
    porteVehicule,
    reservoirVehicule,
    vole,
    CUVE,
    stockageKg,
    debitQuai,
    finQuai,
    QUAI,
    tourellesAcceptees,
    masseVehicule,
    vitesseRoute,
    vitessesRoute,
  } from '../../lib/flottes';
  import { statutOuvrage } from '../../lib/points';
  import { aller } from '../../lib/etat.svelte';
  import { duree, mw, nombre, poids, rebours, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { dessinObjet, SIGNES } from '../../lib/icones';
  import { IMAGES, photoObjet } from '../../lib/images';
  import { basculer as ouvrirFiche, estSelection, ui } from '../../lib/interface.svelte';
  import { actif, effetEquipier, epuise, ficheEquipier, formeDe, gainNavigation } from '../../lib/equipage';
  import { lireTourelle } from '../../lib/tourelles';
  import JaugeStockage from './circuit/JaugeStockage.svelte';
  import Lien from '../../lib/Lien.svelte';
  import MarqueFlotte from './MarqueFlotte.svelte';
  import ImageObjet from './ImageObjet.svelte';
  import Repere from '../../lib/Repere.svelte';
  import { nomCouvert, nomStructure, nomVille } from '../../lib/villes';
  import { mesVols } from '../../lib/tirs';
  import { attente, montre, planeteVisee, pret, TUTO, visio } from '../../lib/visio.svelte';
  import MarqueBatiment from '../../lib/MarqueBatiment.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import { effetObjet } from '../../lib/batiments';
  import Entretien from './Entretien.svelte';
  import Ordres from './Ordres.svelte';
  import Attaque from './Attaque.svelte';
  import Saut from './Saut.svelte';
  import ZoneStockage from './ZoneStockage.svelte';
  import EtalStation from './EtalStation.svelte';
  import type { Flotte } from '../../types/Flotte';
  import type { Vaisseau } from '../../types/Vaisseau';

  // `vehicule` : le véhicule ouvert (aucun : le résumé de la flotte).
  let { vue, numero, vehicule: choix }: { vue: VueBase; numero: number; vehicule: number | null } = $props();

  const t = textes.jeu.flotte;
  const ts = textes.jeu.saut;
  const planetes: Record<string, string> = textes.jeu.planetes;
  const tv = textes.jeu.vehicule;
  const types: Record<string, string> = tv.types;
  const annonces: Record<string, { titre: string }> = textes.jeu.missions;
  const base = $derived(vue.base);
  const etape = $derived(vue.etat.tutoriel);
  const libre = $derived(etape >= TUTO.LIBRE);
  const tesc = textes.jeu.escorte;

  const flotte = $derived.by(() => {
    const trouvee = vue.etat.flottes[numero];
    return trouvee && trouvee.vaisseaux.length > 0 ? trouvee : null;
  });
  const nom = $derived(nomFlotte(vue, numero));
  const vol = $derived(mesVols(vue).find((v) => v.emplacement === numero) ?? null);
  const but = $derived(flotte ? destination(flotte) : null);
  const aLaBase = $derived(flotte !== null && estA(flotte, base));
  // Prise par la marée (D695) : elle attend que la mer change, ou le remorquage.
  const prise = $derived(vue.prises_maree.find((p) => p.flotte === numero) ?? null);
  /** D981 : le genre de la station de la flotte, s'il y en a une. */
  const genreStation = $derived(flotte?.vaisseaux.map((v) => jeu.catalogue!.flottes.vaisseau.find((f) => f.id === v.modele)?.station).find((g) => g != null) ?? null);
  /** D1775 : ce que ses Quais mettent encore à charger ou à décharger, en secondes. */
  const auQuai = $derived(flotte && !flotte.saut ? Math.max(0, finQuai(flotte) - vue.maintenant) : 0);
  const reste = $derived(flotte?.trajet ? Math.max(0, flotte.trajet.arrivee - vue.maintenant) : 0);
  /** À l'étape du déchargement, la flotte n'est peut-être pas encore rentrée. */
  const attendRetour = $derived(etape === TUTO.DECHARGER && flotte?.trajet != null);
  $effect(() => {
    ui.flotte = numero;
  });
  // Ce que l'IA encadre vient sous les yeux, même si la page était descendue.
  let page = $state<HTMLElement | null>(null);
  $effect(() => {
    const geste = pret() && (etape === TUTO.MONTER || (etape === TUTO.DECHARGER && aLaBase));
    if (visio.file[0]?.montre === undefined && !geste) return;
    page?.querySelector(geste ? '.clignote' : '.encadre')?.scrollIntoView({ block: 'center', behavior: 'smooth' });
  });

  // --- Le véhicule ouvert ------------------------------------------------------------------------
  const rang = $derived(choix ?? 0);
  /** D1421 (Preda, 21/12 : le résumé « ne devrait pas exister quand on n'a qu'un seul véhicule ») : une flotte d'un seul
   *  véhicule ouvre sa page tout de suite, avec la route, les ordres et le saut de la flotte. */
  const solo = $derived(flotte !== null && flotte.vaisseaux.length === 1);
  const vehicule = $derived(choix === null ? (solo ? (flotte?.vaisseaux[0] ?? null) : null) : (flotte?.vaisseaux[choix] ?? null));
  /** D1197 : le nom en cours de saisie (null : on ne renomme pas). */
  let nouveauNom = $state<string | null>(null);
  async function renommer() {
    if (vehicule === null || nouveauNom === null) return;
    const ok = await agir({ type: 'renommer_vaisseau', flotte: numero, position: rang, nom: nouveauNom }, textes.jeu.vehicule.renomme);
    if (ok) nouveauNom = null;
  }
  const c = $derived(vehicule ? caracteristiques(vehicule) : null);
  // D1112 : le résumé de combat, le même que celui des structures (puissance cadence comprise, part du blindage).
  const rv = $derived(vehicule ? resumeVehicule(vehicule) : null);
  const manque = $derived(vehicule ? manquants(vehicule) : []);
  /** D1768 (Preda, 25/12) : l'ordre des équipements, celui qui manque à sa place ; le Quai toujours en bas. Un Marine garde le sien. */
  const ORDRE = ['veh_poste', 'veh_generateur', 'soute', 'veh_cuve', 'veh_atelier', 'veh_combat', 'veh_structure', 'veh_moteur', 'veh_turbine', PROPULSION];
  const ordreDe = (id: string) => (id === 'veh_quai' ? ORDRE.length + 1 : ORDRE.includes(id) ? ORDRE.indexOf(id) : ORDRE.length);
  const rangees = $derived.by((): string[] => {
    if (!vehicule) return [];
    if (ficheVaisseau(vehicule.modele)?.unite) return [...vehicule.equipements, 'marine', 'soute', ...manque];
    // D2035 : le moteur qui manque se montre dans son Propulseur ou son Moteur.
    const absents = manque.filter((m) => m === PROPULSION || ficheEquipement(m));
    return [...vehicule.equipements, 'soute', ...absents].sort((a, b) => ordreDe(a) - ordreDe(b));
  });
  /** D1438 : la surcharge de la soute coûte de l'état, donc de la vitesse. */
  const surcharge = $derived(flotte ? surchargePct(flotte) : 0);
  const etat = $derived(vehicule && c && flotte ? Math.max(0, c.capacite - vehicule.degats_pct - surchargePct(flotte, rang)) : 0);
  const place = $derived(flotte ? (soute(flotte) / Math.max(1, souteMax(flotte))) * 100 : 0);
  /** D1424 : l'objet du stockage de ce véhicule qu'on passe à un autre, et ce qui tient chez lui. */
  let passeObjet = $state('');
  /** D1467 : les objets du Stockage de ce véhicule, et les liquides de sa Cuve : jamais les uns dans la liste des autres. */
  // D2018 (Preda, 28/12) : ses munitions sont dans son Poste de combat ; seul le trop-plein est au Stockage.
  const partage = $derived(partager(vehicule?.soute ?? {}, vehicule ? munitionsAuPoste(vehicule) : 0));
  const portes = $derived(partage.stockage);
  const solides = $derived(portes.filter(([o]) => !estLiquide(o) || !vehicule?.equipements.includes(CUVE)));
  const enCuve = $derived(portes.filter(([o]) => estLiquide(o)));
  const objetPasse = $derived(solides.some(([o]) => o === passeObjet) ? passeObjet : (solides[0]?.[0] ?? ''));
  function aPasser(vers: number, objetPasse: string): number {
    const autre = flotte?.vaisseaux[vers];
    const f = jeu.catalogue!.objets.objet.find((o) => o.id === objetPasse);
    if (!autre || !f) return 0;
    const poste = objetPasse.startsWith('munitions_') ? munitionsMax(autre) - munitionsAuPoste(autre) : 0;
    const libre = f.liquide ? reservoirVehicule(autre) - porteVehicule(autre, true) : souteVehicule(autre) - porteVehicule(autre) + poste;
    const n = Math.min(vehicule?.soute?.[objetPasse] ?? 0, f.poids_kg > 0 ? Math.max(0, libre) / f.poids_kg : Infinity);
    return f.vrac ? n : Math.floor(n + 1e-6);
  }
  /** D1432 : un seul choix « à qui » ; d'office, le premier qui a la place. */
  let passeVers = $state(-1);
  const autres = $derived((flotte?.vaisseaux ?? []).map((_, i) => i).filter((i) => i !== rang));
  const versQui = $derived(autres.includes(passeVers) ? passeVers : (autres.find((i) => aPasser(i, objetPasse || (enCuve[0]?.[0] ?? '')) > 0) ?? autres[0] ?? -1));
  async function passer(vers: number, objet: string): Promise<void> {
    if (vers < 0 || objet === '') return;
    await agir(
      { type: 'passer_stock', flotte: numero, de: rang, vers, objet, quantite: aPasser(vers, objet) },
      remplir(textes.jeu.vehicule.passe, { objet: nomObjet(objet), nom: nomNumerote(flotte!.vaisseaux[vers], vers) }),
    );
  }
  const ratio = (a: number, b: number) => (b > 0 ? (a / b) * 100 : a > 0 ? 100 : 0);
  const masse = $derived(flotte ? masseFlotte(flotte) : { masse: 0, portance: 0 });
  /** La flotte va à la vitesse de son véhicule le plus lent. */
  // D671 : la vitesse de route suit l'état et la charge (D976 : le carburant ne la pousse plus).
  const vitesseFlotte = $derived(flotte ? vitesseRoute(flotte) : 0);
  const sec = $derived(flotte ? aSec(flotte) : false);
  /** D1431 : les rations de ses Marines, leur carburant ; null sans Marine qui marche. */
  const rations = $derived(flotte && marcheurs(flotte).length > 0 ? porteeRations(flotte) : null);
  const pas = $derived(flotte ? allures(flotte) : new Map<number, number>());
  const allure = $derived(Math.min(1, ...pas.values()));
  const vitesseNeuve = $derived(flotte ? Math.min(...flotte.vaisseaux.map((v) => caracteristiques(v).vitesse)) : 0);
  const reservoir = $derived(flotte ? carburantUtilisable(flotte) : null);
  const tropFort = $derived(flotte ? carburantTropFort(flotte) : null);
  // D1432 : l'état de la flotte en une phrase, et ce qui le règle quand elle est à la base. Le seuil n'est qu'un seuil
  // d'affichage : sous lui, le véhicule tombe à la prochaine salve ou presque.
  const PRESQUE_DETRUIT_PCT = 10;
  const enDanger = $derived((flotte?.vaisseaux ?? []).filter((v) => 100 - v.degats_pct < PRESQUE_DETRUIT_PCT).length);
  const lent = $derived(flotte && libre && !sec ? frein(flotte) : null);
  const reparation = $derived(flotte && libre && aLaBase ? prixReparationFlotte(flotte) : 0);
  /** D2017 (Preda, 28/12) : ce que l'Entrepôt mettrait dans la flotte : carburant, munitions, rations. */
  const plein = $derived(flotte && libre && aLaBase ? Object.entries(vue.pleins[numero] ?? {}).map(([o, q]): [string, number] => [o, q ?? 0]) : []);
  /** D2038 : les véhicules à qui il manque des pièces que la colonie possède : un geste monte tout, puis fait le plein. */
  const aEquiper = $derived(
    flotte && libre && aLaBase
      ? flotte.vaisseaux.flatMap((v, position) => {
          const pieces = vue.utiles[numero]?.[position] ?? [];
          const arme = pieces.some((o) => (jeu.catalogue!.flottes.apport.find((a) => a.objet === o)?.puissance ?? 0) > 0);
          return pieces.length === 0 ? [] : [{ v, position, pieces, armer: arme && manquants(v).length === 0 }];
        })
      : [],
  );
  /** D2016 : ses véhicules se réparent seuls à la base ; le temps qu'il reste au plus abîmé. */
  const reparee = $derived(flotte && libre && aLaBase && !flotte.trajet && vue.reparation_pct_h > 0 ? (Math.max(0, ...flotte.vaisseaux.filter((v) => !ficheVaisseau(v.modele)?.unite).map((v) => v.degats_pct)) / vue.reparation_pct_h) * 3600 : 0);
  // D1467 (Preda, 21/12) : l'hyperespace est un bouton, à côté de la carte ; grisé tant que la flotte ne peut pas sauter, il
  // dit pourquoi quand on le touche. Allumé, il ouvre ses destinations juste dessous.
  let sautOuvert = $state(false);
  const sansSaut = $derived.by((): string | null => {
    if (!flotte) return null;
    if (genreStation) return textes.jeu.refus.station_sans_saut;
    if (flotte.vaisseaux.some((v) => jeu.catalogue!.capitale.iris.vehicules.includes(v.modele))) return ts.sans_hyperespace;
    if (!vole(flotte)) return ts.ne_vole_pas;
    if (flotte.trajet) return ts.en_route;
    return null;
  });
  /** D1563 : une planète voisine toute proche en ce moment : le bouton le dit, c'est l'heure du raid. */
  const sautCourt = $derived(
    sansSaut === null && flotte && !flotte.saut
      ? (planetesASauter()
          .map((p) => ({ p, d: dureeSaut(p, vue.maintenant) ?? 0, f: fenetreSaut(p, vue.maintenant) }))
          .filter((x) => x.f?.ouverte)
          .sort((a, b) => a.d - b.d)[0] ?? null)
      : null,
  );
  $effect(() => {
    if (sansSaut !== null || flotte?.saut) sautOuvert = false;
  });
  /** « Renvoyer au hangar » se confirme dans son bouton. */
  let rendreSur = $state(false);
  $effect(() => {
    void rang;
    void numero;
    rendreSur = false;
  });
  /** Le navigateur au poste (D609) : toute la flotte roule plus vite. */
  const gain = $derived(flotte ? gainNavigation(jeu.catalogue!, vue, numero) : 0);
  // Prise en main : sur le résumé, le véhicule à ouvrir clignote ; dans le véhicule, le retour à la
  // flotte clignote quand l'IA demande la carte ou le déchargement.
  const viserVehicule = $derived(attente() === 'vehicule' || (etape === TUTO.MONTER && pret()));
  const viserFlotte = $derived(
    attente() === 'planete' || planeteVisee(etape) || (etape === TUTO.DECHARGER && pret() && aLaBase),
  );
  /** Ce que donnent les objets qu'un équipement accepte : CPU, MW, puissance. */
  function donne(equipement: string) {
    const liste = jeu.catalogue!.flottes.apport.filter((a) => ficheEquipement(equipement)?.accepte.includes(a.objet));
    return {
      cpu: liste.some((a) => a.cpu > 0),
      mw: liste.some((a) => a.mw > 0),
      puissance: liste.some((a) => a.puissance > 0),
    };
  }
  /** D969 (Preda, 14/12) : un clic sur une pièce ouvre le panneau « Installer » (ou « Activer ») ; rien ne
   *  s'installe d'office. */
  function monter(objet: string) {
    if (!vehicule) return;
    ouvrirFiche({ genre: 'installer', flotte: numero, position: rang, objet });
  }
  /** D1356 (audit de la prise en main : « environ 30 clics pour monter le Fox ») : les pièces de la soute qui vont dans ce
   *  véhicule. « Tout installer » les pose toutes, les équipements d'abord (les cellules et les moteurs se rangent dedans) :
   *  les mêmes gestes que pièce par pièce, enchaînés. */
  const aInstallerTout = $derived(vehicule && flotte ? Object.entries(flotte.soute).filter(([o, q]) => (q ?? 0) > 0 && installable(vehicule, o)) : []);
  async function toutInstaller() {
    for (let n = 0; n < 40; n++) {
      const v = vehicule;
      const f = flotte;
      if (!v || !f) return;
      const libres = Object.entries(f.soute).filter(([o, q]) => (q ?? 0) > 0 && installable(v, o)).map(([o]) => o);
      const objet = libres.find((o) => ficheEquipement(o)) ?? libres[0];
      if (objet === undefined) return;
      const dans = ficheEquipement(objet) ? null : rangementDe(v, objet);
      const message = dans ? remplir(tv.range, { nom: nomObjet(objet), dans: nomObjet(dans) }) : remplir(tv.monte, { nom: nomObjet(objet) });
      if (!(await agir({ type: 'monter_equipement', flotte: numero, position: rang, objet }, message))) return;
    }
  }
  /** D2035 : le moteur va dans son Propulseur en un clic, pris à bord ou à l'Entrepôt. */
  async function installerMoteur(objet: string) {
    if ((flotte?.soute[objet] ?? 0) < 1 && !(await agir({ type: 'charger_soute', flotte: numero, objet, quantite: 1, position: rang }))) return;
    const dans = vehicule && rangementDe(vehicule, objet);
    await agir({ type: 'monter_equipement', flotte: numero, position: rang, objet }, remplir(tv.range, { nom: nomObjet(objet), dans: nomObjet(dans ?? 'veh_turbine') }));
  }
  /** D969 : les types d'attaque du véhicule (ce que portent ses équipements : tourelles, armes de bord) et son
   *  armure (celle de son type, D841). */
  const typesAttaque = $derived.by((): string[] => {
    if (!vehicule) return [];
    const types = new Set<string>();
    for (const id of vehicule.equipements) {
      for (const [objet, q] of Object.entries(vehicule.contenus[id] ?? {})) {
        const puissance = jeu.catalogue!.flottes.apport.find((a) => a.objet === objet)?.puissance ?? 0;
        if ((q ?? 0) > 0 && puissance > 0) types.add(lireTourelle(jeu.catalogue!, objet)?.famille.attaque ?? 'normale');
      }
    }
    return [...types];
  });
  const armure = $derived(vehicule ? armureVehicule(vehicule).armure : null);
  const chassis = $derived(vehicule ? (ficheVaisseau(vehicule.modele) ?? null) : null);
  const famillesNoms: Record<string, string> = textes.jeu.armes.familles;
  /** D969 : les passifs d'équipage qui agissent (équipier à bord de ce véhicule, compétence allumée, en forme). */
  const passifs = $derived(
    vehicule
      ? jeu.catalogue!.flottes.equipier.filter(
          (e) =>
            actif(vue, e.id) &&
            !epuise(jeu.catalogue!, vue, e.id) &&
            vehicule!.equipements.some((id) => (vehicule!.contenus[id]?.[e.id] ?? 0) > 0.5),
        )
      : [],
  );
  const attaquesNoms: Record<string, string> = textes.jeu.armes.attaques;
  const armuresNoms: Record<string, string> = textes.jeu.armes.armures;
  const competences: Record<string, string> = textes.jeu.equipage.competences;
  /** Vrai si cette pièce de la soute s'installe dans ce véhicule : un équipement qu'il n'a pas,
   *  ou ce qui se range dans l'un de ses équipements (D546). */
  function installable(v: Vaisseau, objet: string): boolean {
    if (flotte?.trajet !== null) return false;
    // D1114 : on ne monte pas de propulsion sur une escouade de Prédaciens : elle marche.
    // D1116 : un Bâtiment-Unité ne va que sur une unité, un Bâtiment-Véhicule jamais sur une unité.
    const e = ficheEquipement(objet);
    if (e) return !v.equipements.includes(objet) && !!e.unite === !!ficheVaisseau(v.modele)?.unite;
    return rangementDe(v, objet) !== null;
  }

  // --- La composition ----------------------------------------------------------------------------
  // D1152 (Preda : « ça ne sert à rien de voir 8 fois l'image du véhicule identique ; ce qui nous intéresse, c'est son
  // état, à quelle vitesse il va, sa puissance et son poids ») : les véhicules regroupés par modèle, une image par
  // modèle, une ligne par véhicule.
  const vitesses = $derived(flotte ? vitessesRoute(flotte) : new Map<number, number>());
  const groupes = $derived.by(() => {
    const parModele = new Map<string, number[]>();
    for (const [i, v] of (flotte?.vaisseaux ?? []).entries()) parModele.set(v.modele, [...(parModele.get(v.modele) ?? []), i]);
    return [...parModele];
  });
  /** Faux si ce véhicule ne peut pas rejoindre la flotte (terre et air). */
  function compatible(position: number): boolean {
    return melangePossible([...(flotte?.vaisseaux ?? []), vue.etat.hangar[position]]);
  }
  /** D1417 : à la base, ce que l'Entrepôt a pour équiper ce Marine (nu, il n'a pas de sac où le charger). */
  const pourMarine = $derived(
    vehicule && aLaBase && ficheVaisseau(vehicule.modele)?.unite
      ? Object.entries(vue.etat.entrepot).filter(([o, q]) => (q ?? 0) >= 1 - 1e-9 && !ficheEquipement(o) && !flotte?.soute[o] && rangementDe(vehicule, o) !== null)
      : [],
  );
  const estLiquide = (o: string) => jeu.catalogue!.objets.objet.find((x) => x.id === o)?.liquide ?? false;
</script>

{#snippet image(objet: string, taille: number)}
  {@const dessin = dessinObjet(objet, ficheObjet(objet)?.categorie ?? '')}
  {#if photoObjet(objet)}
    <img src={photoObjet(objet)} alt="" />
  {:else}
    <Icone trace={dessin.trace} couleur={dessin.couleur} {taille} />
  {/if}
{/snippet}

<!-- D1438 : un objet de la soute : un clic ouvre sa fiche, pour en jeter. -->
{#snippet porte(objet: string, quantite: number)}
  <button class="tuile" class:choisie={estSelection({ genre: 'soute', flotte: numero, position: null, objet })} title={nomObjet(objet)} disabled={!libre} onclick={() => ouvrirFiche({ genre: 'soute', flotte: numero, position: null, objet })}>
    <span class="mini">{@render image(objet, 28)}</span>
    <span><b>{nomObjet(objet)}</b><small>{quantiteCourte(objet, quantite)}</small></span>
  </button>
{/snippet}

<!-- D1424 : passer un objet du stockage de ce véhicule à celui d'un autre ; D1467 : ou le carburant, de Cuve à Cuve. -->
{#snippet passage(flotte: Flotte, objet: string, liste: [string, number][] = [])}
  <div class="passer">
    {#if liste.length > 0}
      <select aria-label={tv.stock} value={objet} onchange={(e) => (passeObjet = e.currentTarget.value)}>
        {#each liste as [o] (o)}<option value={o}>{nomObjet(o)}</option>{/each}
      </select>
    {/if}
    <select aria-label={tv.vers_vehicule} value={versQui} onchange={(e) => (passeVers = Number(e.currentTarget.value))}>
      {#each autres as i (i)}<option value={i}>{remplir(tv.passer_a, { nom: nomNumerote(flotte.vaisseaux[i], i) })}</option>{/each}
    </select>
    <button class="btn sm" disabled={jeu.occupe || aPasser(versQui, objet) <= 0} onclick={() => void passer(versQui, objet)}>{tv.passer}</button>
  </div>
{/snippet}

{#snippet jauge(libelle: string, valeur: string, pct: number, couleur = '#43d1ff')}
  <div class="jauge">
    <p><span>{libelle}</span><b>{valeur}</b></p>
    <span class="fil"><span style:width="{Math.min(100, pct)}%" style:background={couleur}></span></span>
  </div>
{/snippet}

{#snippet actionsEquipement(id: string)}
  {#if libre && flotte !== null && vehicule !== null && flotte.trajet === null}
    {@const cout = coutAmelioration(vehicule, id)}
    {@const sel = { genre: 'equipement' as const, flotte: numero, position: rang, equipement: id }}
    <!-- Les boutons ouvrent la fiche dans le visiophone : prix, effet, confirmation (D548). -->
    <!-- D969 (Preda, 14/12) : un seul bouton « Équipement » ; le panneau améliore ou démonte. -->
    <div class="actions">
        <button class="btn sm" class:plein={estSelection(sel)} title={cout === null ? (ficheEquipement(id)?.stockage_kg === 0 ? undefined : tv.niveau_max) : remplir(tv.ameliorer, { n: niveauDe(vehicule, id) + 1 })} onclick={() => ouvrirFiche(sel)}>
          {id === 'soute' ? tv.bouton_stockage : remplir(tv.regler, { nom: nomObjet(id) })}
        </button>
    </div>
  {/if}
{/snippet}

{#snippet hangar()}
  <section class="carte">
    <h3>{t.hangar}</h3>
    <ul class="parc">
      {#each vue.etat.hangar as v, position (position)}
        {@const pris = estSelection({ genre: 'vaisseau', position })}
        <li>
          <!-- D1151 : le véhicule ouvre sa fiche dans le visiophone, qui le met dans une flotte. -->
          <button
            class="appareil"
            class:pris
            class:carcasse={manquants(v).length > 0}
            class:clignote={etape === TUTO.FORMER_FLOTTE && pret() && !pris && position === 0}
            aria-pressed={pris}
            disabled={jeu.occupe || (!libre && etape !== TUTO.FORMER_FLOTTE) || !compatible(position)}
            onclick={() => ouvrirFiche({ genre: 'vaisseau', position })}
          >
            {@render image(v.modele, 60)}
            <span class="pied">
              <b>{nomVaisseau(v)}</b>
              <span>{manquants(v).length > 0 ? tv.carcasse : types[domaineVaisseau(v) ?? 'terre']}</span>
            </span>
            <span class="coche"><Icone trace={pris ? 'M5 12l5 5 9-10' : SIGNES.plus} taille={16} /></span>
          </button>
        </li>
      {:else}
        <li class="note">{t.aucun}</li>
      {/each}
    </ul>
    <p class="note">{t.regle}</p>
  </section>
{/snippet}

<!-- D1432 : ce qui ne va pas, et de quoi le régler à la base, avant tout le reste. -->
{#snippet verdict(flotte: Flotte)}
  {#if enDanger > 0 || reparation > 0 || plein.length > 0 || aEquiper.length > 0}
    <section class="carte verdict" class:danger={enDanger > 0}>
      {#if enDanger > 0}<p><b>{remplir(enDanger > 1 ? t.presque_detruits_n : t.presque_detruit_1, { n: enDanger })}</b></p>{/if}
      {#each aEquiper as e (e.position)}
        <div class="boutons">
          <button class="btn sm plein" disabled={jeu.occupe} onclick={() => void agir({ type: 'equiper_vehicule', flotte: numero, position: e.position }, remplir(e.armer ? t.arme : t.monte, { nom: nomNumerote(e.v, e.position) }))}>
            {remplir(e.armer ? t.armer : t.monter, { nom: nomNumerote(e.v, e.position) })}
          </button>
          <span class="note">{[...new Set(e.pieces)].map(nomObjet).join(', ')}</span>
        </div>
      {/each}
      {#if reparation > 0 || plein.length > 0}
        <div class="boutons">
          {#if reparation > 0}
            <button
              class="btn sm"
              class:plein={enDanger > 0}
              disabled={jeu.occupe || vue.etat.tx < reparation}
              title={vue.etat.tx < reparation ? textes.jeu.refus.tx_insuffisants : undefined}
              onclick={() => void agir({ type: 'reparer_vehicules', flotte: numero }, textes.jeu.combat.repares)}
            >
              {remplir(t.reparer, { tx: nombre(reparation) })}
            </button>
            {#if reparee > 0}<span class="note">{remplir(t.reparee_seule, { temps: duree(reparee) })}</span>{/if}
          {/if}
          {#if plein.length > 0}
            <button class="btn sm" class:plein={sec} disabled={jeu.occupe} onclick={() => void agir({ type: 'remplir_reservoir', flotte: numero }, t.reservoir_rempli)}>
              {t.plein_complet}
            </button>
            <span class="note">{plein.map(([o, q]) => `${nomObjet(o)} ${quantiteCourte(o, q)}`).join(', ')}</span>
          {/if}
        </div>
      {/if}
      {#if reparation > vue.etat.tx}<p class="note manque">{textes.jeu.refus.tx_insuffisants}</p>{/if}
    </section>
  {/if}
{/snippet}

<!-- D1861, D1862 : à la base : l'entretien par un Logistic, et pour un Support, l'offre d'escorte. -->
{#snippet contrats(flotte: Flotte)}
  {#if libre && estA(flotte, vue.base)}
    {#if vue.etat.ligue === 'support' && !flotte.saut}
      <section class="carte offre">
        <div>
          <h3>{tesc.titre}</h3>
          <p class="note">{tesc.aide}</p>
        </div>
        <div class="boutons">
          {#each jeu.catalogue!.metiers.support.escorte.parts_pct as part (part)}
            {@const oui = flotte.escorte?.part_pct === part}
            <button class="btn sm" class:plein={oui} aria-pressed={oui} disabled={jeu.occupe} onclick={() => void agir({ type: 'proposer_escorte', flotte: numero, part_pct: part })}>{nombre(part)} %</button>
          {/each}
          {#if flotte.escorte}<button class="btn sm ghost" disabled={jeu.occupe} onclick={() => void agir({ type: 'proposer_escorte', flotte: numero, part_pct: null })}>{tesc.retirer}</button>{/if}
        </div>
      </section>
    {/if}
    <Entretien {vue} cote="client" />
  {/if}
{/snippet}

<!-- D1421 : où est la flotte, ce qu'on lui ordonne en route, et son carburant : sur le résumé, ou sur la page de son seul
     véhicule. -->
{#snippet route(flotte: Flotte)}
    <section class="carte route" class:roule={but !== null}>
      <p class="ordre">
        <span class="point"></span>
        {#if flotte.saut}
          <!-- Le saut (D598) : la flotte n'est plus sur la carte de Teide. -->
          {@const ville = flotte.saut.ville}
          {@const planete = planetes[jeu.catalogue!.metropole.planete.find((p) => p.villes.includes(ville))?.id ?? ''] ?? ''}
          {#if flotte.saut.raid?.demi_tour != null}
            <!-- Demi-tour (D693) : elle rentre à son escale. -->
            {remplir(flotte.saut.raid.charge ? ts.statut_retour_charge : flotte.saut.raid.eclaireur && flotte.saut.raid.demi_tour >= flotte.saut.raid.arrivee ? textes.jeu.raid.eclaireur.statut_retour : ts.statut_demi_tour, { ville: nomVille(ville) })}
            <b>{rebours(Math.max(0, 2 * flotte.saut.raid.demi_tour - flotte.saut.raid.depart - vue.maintenant))}</b>
          {:else if flotte.saut.raid}
            {remplir(flotte.saut.raid.eclaireur ? textes.jeu.raid.eclaireur.statut : ts.statut_raid, { nom: flotte.saut.raid.nom, planete })}
            <b>{rebours(Math.max(0, flotte.saut.raid.arrivee - vue.maintenant))}</b>
          {:else if escale(flotte, vue.maintenant)}
            {remplir(ts.escale, { ville: nomVille(ville), planete })}
          {:else}
            {flotte.saut.retour ? (flotte.saut.iris ? ts.statut_retour_iris : ts.statut_retour) : remplir(ts.statut_vol, { ville: nomVille(ville), planete })}
            <b>{rebours(Math.max(0, flotte.saut.arrivee - vue.maintenant))}</b>
          {/if}
        {:else if flotte.poursuite && flotte.poursuite.rencontre > vue.maintenant}
          <!-- Partie couper la route d'un pillard (D688). -->
          {remplir(textes.jeu.interception.statut, { pillard: flotte.poursuite.pillard })}
          <b>{rebours(flotte.poursuite.rencontre - vue.maintenant)}</b>
        {:else if flotte.escorte?.fin}
          <!-- D1862 : partie avec le train d'un Logistic. -->
          {remplir(tesc.statut, { logistic: vue.etat.escortes?.find((m) => m.flotte === numero)?.logistic ?? '' })}
          <b>{rebours(Math.max(0, flotte.escorte.fin - vue.maintenant))}</b>
        {:else if flotte.horde != null}
          <!-- D1420 : partie couper la route d'une horde de l'Essaim. -->
          {textes.jeu.hordes.statut}
          {#if flotte.trajet}<b>{rebours(reste)}</b>{/if}
        {:else if flotte.couverture}
          <!-- Partie couvrir un voisin (D689), ou en soutien d'une structure (D1122). -->
          {#if flotte.couverture.structure}
            {remplir(flotte.trajet ? textes.jeu.soutien.en_route : textes.jeu.soutien.en_poste, { nom: nomCouvert(flotte.couverture) })}
          {:else}
            {remplir(flotte.trajet ? textes.jeu.couverture.en_route : textes.jeu.couverture.en_poste, { base: flotte.couverture.nom })}
          {/if}
          {#if flotte.trajet}<b>{rebours(reste)}</b>{/if}
        {:else if auQuai > 0}
          <!-- D1775 : elle charge ou décharge ; un départ déjà donné attend la fin. -->
          {tv.au_quai}{but && flotte.trajet ? ` › ${nomLieu(vue, but)}` : ''}
          <b>{rebours(auQuai)}</b>
        {:else if flotte.course && flotte.trajet}
          <!-- D1877 : un médicament à bord : le temps qui reste au blessé. -->
          {remplir(textes.jeu.ouvrage.course, { lieu: nomStructure(flotte.course.structure, jeu.planete) })}
          <b>{rebours(Math.max(0, flotte.course.avant - vue.maintenant))}</b>
        {:else if but && flotte.trajet}
          {remplir(t.en_route, { lieu: nomLieu(vue, but) })}
          {#if flotte.trajet.barrage === null}<b>{rebours(reste)}</b>{/if}
        {:else if prise}
          {remplir(t.prise_maree, { lieu: nomLieu(vue, flotte.position) })}
          <b>{rebours(Math.max(0, prise.liberation - vue.maintenant))}</b>
        {:else if flotte.chantier}
          <!-- D1170 : ses Réparateurs travaillent au Chantier d'une structure d'État. -->
          {remplir(textes.jeu.chantier_etat.colon_flotte, { lieu: nomStructure(flotte.chantier) })}
        {:else if flotte.ouvrage}
          <!-- D1873, D1876 : elle extrait un filon, ou répare pour l'État. -->
          {statutOuvrage(flotte.ouvrage)}
          <b>{rebours(Math.max(0, flotte.ouvrage.fin - vue.maintenant))}</b>
        {:else if flotte.deployee}
          <!-- D981 : la station déployée sert, mais ne bouge plus. -->
          {remplir(genreStation === 'radar' ? t.station_radar_deployee : t.station_marchande_deployee, { lieu: nomLieu(vue, flotte.position) })}
        {:else}
          {remplir(t.a_larret, { lieu: nomLieu(vue, flotte.position) })}
        {/if}
      </p>
      {#if flotte.survivants_avant}
        <!-- D2074 : le temps qui reste pour déposer les survivants. -->
        <p class="ordre survivants"><span class="point"></span>{t.survivants_a_bord} <b>{rebours(Math.max(0, flotte.survivants_avant - vue.maintenant))}</b></p>
      {/if}
      {#if flotte.trajet}
        <span class="fil"><span style:width="{avancee(flotte.trajet, vue.maintenant) * 100}%"></span></span>
      {/if}
      {#if libre && !flotte.trajet && !flotte.saut}
        <!-- D1746 : un Poste de combat de plus, et le Fox ne part plus : la jauge seule ne le disait pas. -->
        {@const bloque = refusDepart(flotte)}
        {#if bloque === 'energie_insuffisante' || bloque === 'trop_lourd'}<p class="portee sec" role="status">{textes.jeu.refus[bloque]}</p>{/if}
        <!-- D2027 : ce qui manque se dit par son nom. -->
        {#if bloque === 'vehicule_incomplet'}<p class="portee sec" role="status">{remplir(textes.jeu.hangar.incomplet, { liste: [...new Set(flotte.vaisseaux.flatMap(manquants))].map(nomManque).join(', ') })}</p>{/if}
      {/if}
      {#if !flotte.saut}
      <div class="boutons">
        <Lien vers={cheminVue('planete', { genre: 'flotte', numero })} classe="btn sm">{t.carte}</Lien>
        {#if libre}
          <button
            class="btn sm hyper"
            class:eteint={sansSaut !== null}
            class:plein={sautOuvert}
            class:court={sautCourt !== null}
            aria-disabled={sansSaut !== null}
            aria-expanded={sautOuvert}
            title={sansSaut ?? ts.titre_aide}
            onclick={() => (sansSaut !== null ? afficher({ genre: 'erreur', texte: sansSaut }) : (sautOuvert = !sautOuvert))}
          >
            {ts.titre}{#if sautCourt}{' · '}{remplir(ts.court_vers, { planete: (textes.jeu.planetes as Record<string, string>)[sautCourt.p] ?? sautCourt.p, temps: duree(sautCourt.d) })}{/if}
          </button>
        {/if}
        {#if flotte.trajet && !flotte.escorte?.fin && (libre || etape === TUTO.ARRETER)}
          <button
            class="btn sm"
            class:clignote={etape === TUTO.ARRETER && pret()}
            disabled={jeu.occupe}
            onclick={() => void agir({ type: 'arreter', flotte: numero })}
          >
            {t.arreter}
          </button>
        {/if}
        <!-- D1152 : plus de bouton Remorquage ; à sec ou enlisée, l'Aide de camp propose les solutions dans le visiophone. -->
        {#if libre && !aLaBase && !flotte.deployee && !flotte.escorte?.fin && !prise && !(sec && !flotte.trajet)}
          <button
            class="btn sm"
            disabled={jeu.occupe}
            onclick={() => void agir({ type: 'deplacer', flotte: numero, x: base[0], y: base[1] })}
          >
            {t.rentrer}
          </button>
        {/if}
        {#if genreStation && !flotte.trajet}
          <!-- D981 : une station ne sert que déployée ; repliée, elle peut bouger. -->
          <button
            class="btn sm"
            class:plein={!flotte.deployee}
            disabled={jeu.occupe}
            onclick={() => void agir({ type: flotte.deployee ? 'replier_station' : 'deployer_station', flotte: numero })}
          >
            {flotte.deployee ? t.replier : t.deployer}
          </button>
        {/if}
      </div>
      <!-- D1438 (Preda, 21/12) : « Ramasser en soute » et les autres gestes sur place, avec l'arrêt, au-dessus des équipements. -->
      <div class="ordres"><Ordres {vue} {numero} /></div>
      {/if}
      {#if libre && !flotte.saut}
        <!-- D1431 : les rations font marcher les Marines ; sans elles, ils avancent moins vite. -->
        {#if rations}
          <div class="reservoir" class:actif={allure === 1} class:sec={allure < 1}>
            <ImageObjet objet={jeu.catalogue!.flottes.unites.repas.objet} />
            <div>
              <b>{t.rations}</b>
              <span>{allure === 1 ? remplir(t.rations_plein, { n: nombre(rations.n), km: nombre(rations.km) }) : remplir(t.rations_vide, { n: nombre(allure * 100), min: nombre(jeu.catalogue!.flottes.unites.repas.etat_min_pct) })}</span>
            </div>
          </div>
        {/if}
        <!-- D976 : le carburant du Réservoir fait rouler la flotte ; il se brûle au km. D1129 : à sec, elle ne part pas (remorquage).
             D1431 : pas pour des Marines seuls. -->
        <!-- D1462 (Preda, 21/12 : « le réservoir doit être un équipement des véhicules ») : sur la page d’un véhicule, il se lit
             dans sa Cuve, avec ses équipements ; ici, seulement quand la flotte n’a pas de quoi rouler. -->
        {#if !solo && reservoir === null && (!rations || marcheurs(flotte).length < flotte.vaisseaux.length)}
        <div class="reservoir" class:sec>
          <ImageObjet objet="carburant" />
          <div>
            <b>{t.reservoir}</b>
            {#if tropFort}
              <span>{remplir(t.reservoir_niveau, { nom: nomObjet(tropFort.objet), n: tropFort.niveau_min })}</span>
            {:else}
              <span>{sec ? t.reservoir_vide : t.reservoir_tuto}</span>
            {/if}
          </div>
        </div>
        {/if}
      {/if}
    </section>
    {#if sautOuvert && sansSaut === null && !flotte.saut}<Saut {vue} {numero} />{/if}
{/snippet}

<!-- D1421 : tous ses véhicules à un clic, en haut du résumé et de chaque véhicule. -->
{#snippet bande(flotte: Flotte)}
  <nav class="bande" aria-label={t.composition}>
    <Lien vers={cheminFlotte(numero)} classe={`puce${vehicule === null ? ' ici' : ''}${viserFlotte && vehicule !== null ? ' clignote' : ''}`}>{t.resume_court}</Lien>
    {#each flotte.vaisseaux as v, position (position)}
      {@const casse = manquants(v).length > 0}
      <Lien vers={cheminFlotte(numero, position)} classe={`puce${vehicule !== null && rang === position ? ' ici' : ''}`}>
        {nomNumerote(v, position)}{#if casse || v.degats_pct > 0}<span class="mal" title={casse ? tv.carcasse : remplir(t.degats_de, { n: nombre(v.degats_pct) })}></span>{/if}
      </Lien>
    {/each}
  </nav>
{/snippet}

<div class="page-flotte" bind:this={page} class:etroit={ui.etroit}>
  <!-- D1432 : au téléphone, la base et les flottes sont dans la rangée des lieux (Lieux.svelte) : pas de seconde rangée. -->

  {#if vol}
    <!-- D1844 : l'emplacement est pris par une salve, jusqu'à son arrivée. -->
    <section class="carte vide">
      <h1>{nom}</h1>
      <p class="note">{vol.cible}{vol.planete === jeu.planete ? '' : ` · ${planetes[vol.planete] ?? vol.planete}`} · {rebours(Math.max(0, vol.arrivee - vue.maintenant))}</p>
      <Lien vers={vol.entree > vue.maintenant && vol.planete !== jeu.planete ? cheminVue('espace', { genre: 'base' }) : cheminSurface(vol.planete)} classe="btn">{textes.jeu.tirs.voir}</Lien>
    </section>
  {:else if flotte === null}
    <section class="carte vide">
      <h1>{nom}</h1>
      <p class="note">{t.libre} · {t.libre_aide}</p>
    </section>
    {@render hangar()}
  {:else if vehicule === null}
    <!-- Le résumé de la flotte (D547) : ses véhicules, sa route, sa soute. C'est elle qui voyage. -->
    {@render bande(flotte)}
    {@render verdict(flotte)}
    <section class="carte tete">
      <div class="titre-flotte">
        <p class="famille"><MarqueFlotte {numero} taille={14} /> {t.resume}</p>
        <h1>{nom}</h1>
        <p class="note">{remplir(flotte.vaisseaux.length > 1 ? t.vehicules_n : t.vehicule_1, { n: flotte.vaisseaux.length })}</p>
      </div>
      <div class="mesures-flotte">
        {@render jauge(tv.masse, `${poids(masse.masse)} / ${poids(masse.portance)}`, ratio(masse.masse, masse.portance), masse.masse > masse.portance ? '#ff6b6b' : '#43d1ff')}
        {@render jauge(tv.stock, `${nombre(soute(flotte))} / ${poids(souteMax(flotte))} · ${nombre(ratio(soute(flotte), souteMax(flotte)))} %`, place, surcharge > 0 ? '#ff6b6b' : '#43d1ff')}
        {#if munitionsFlotte(flotte).max > 0}
          {@const m = munitionsFlotte(flotte)}
          {@render jauge(textes.jeu.stockage.munitions, `${nombre(m.kg)} / ${poids(m.max)}`, ratio(m.kg, m.max))}
        {/if}
        {@render jauge(t.reservoir, `${nombre(liquides(flotte))} / ${poids(reservoirMax(flotte))}${libre && reservoir ? ` · ${nombre(porteeCarburant(flotte))} km` : ''}`, ratio(liquides(flotte), reservoirMax(flotte)), sec ? '#ffb347' : '#43d1ff')}
        <p class="vitesse"><span>{tv.vitesse}</span><b>{remplir(t.kmh, { n: nombre(vitesseFlotte * (1 + gain / 100)) })}</b>{#if gain > 0}<em class="gain" title={textes.jeu.equipage.effets.navigation.replace('{pct}', nombre(gain, 1))}>+{nombre((vitesseFlotte * gain) / 100)}</em>{/if}</p>
        {#if surcharge > 0}
          <p class="note lente">{remplir(t.surchargee, { n: nombre(surcharge) })}</p>
        {:else if lent !== null && allure === 1}
          {@const v = flotte.vaisseaux[lent]}
          <p class="note lente">
            {remplir(v.degats_pct > 0 ? t.freinee_degats : t.freinee_charge, { nom: nomNumerote(v, lent), pct: nombre(100 - v.degats_pct), n: nombre(vitesseNeuve) })}
          </p>
        {:else if libre && !sec && allure === 1 && vitesseRoute(flotte) < vitesseNeuve - 0.5}
          <p class="note lente">{remplir(t.vitesse_reduite, { n: nombre(vitesseNeuve) })}</p>
        {/if}
      </div>
    </section>

    {@render route(flotte)}
    {@render contrats(flotte)}
    <!-- D1452 : en saut, en escale ou en raid, c'est ce qu'il y a à faire : tout de suite sous l'état. -->
    {#if libre && flotte.saut}<Saut {vue} {numero} />{/if}

    <!-- Les véhicules : un clic ouvre la vue Composant de l'un d'eux. -->
    <section class="carte">
      <div class="tete-compo">
        <h3>{t.composition} · {flotte.vaisseaux.length}</h3>
        <!-- D1152 : répartir le chargement pour que le plus lent aille le plus vite possible. -->
        <label class="repartir" title={t.repartir_aide}>
          <input
            type="checkbox"
            checked={flotte.repartir}
            disabled={jeu.occupe}
            onchange={(e) => void agir({ type: 'repartir_chargement', flotte: numero, actif: e.currentTarget.checked })}
          />
          {t.repartir}
        </label>
      </div>
      <!-- D1421 : toute la rangée ouvre le véhicule ; ce que portent ses stockages (D968) y est écrit. -->
      <div class="compo">
        <p class="titres" aria-hidden="true"><span>{t.vehicule}</span><span>{tv.etat}</span><span>{t.vitesse}</span><span>{tv.puissance}</span><span>{t.poids}</span><span></span></p>
        {#each groupes as [modele, positions] (modele)}
          <p class="modele"><span class="mini-v">{@render image(modele, 28)}</span><b>{nomObjet(modele)}</b>{#if positions.length > 1}<span class="fois">&nbsp;×{positions.length}</span>{/if}</p>
          {#each positions as position (position)}
            {@const v = flotte.vaisseaux[position]}
            {@const cv = caracteristiques(v)}
            {@const ev = Math.max(0, cv.capacite - v.degats_pct - surchargePct(flotte, position))}
            {@const kmh = vitesses.get(position)}
            {@const casse = manquants(v).length > 0}
            {@const porte = [v.soute ?? {}, ...Object.values(v.contenus)].flatMap((x) => Object.entries(x ?? {})).filter(([o, q]) => (q ?? 0) > 0 && !estLiquide(o))}
            <Lien vers={cheminFlotte(numero, position)} classe={`rang${casse ? ' carcasse' : ''}${viserVehicule && position === 0 ? ' clignote' : ''}`}>
              <span class="qui">
                <b>{nomNumerote(v, position)}{#if casse} · <span class="manque">{tv.carcasse}</span>{/if}</b>
                <small>{remplir(t.part_soute, { porte: nombre(porteVehicule(v)), kg: poids(souteVehicule(v)) })}{reservoirVehicule(v) > 0 ? ` · ${remplir(t.part_cuve, { porte: nombre(porteVehicule(v, true)), kg: poids(reservoirVehicule(v)) })}` : ''}{porte.length > 0 ? ` · ${porte.map(([o, q]) => `${nomObjet(o)} ${quantiteCourte(o, q ?? 0)}`).join(', ')}` : ''}</small>
              </span>
              <span class="n" class:bas={ev < 100}><i>{tv.etat}</i>{nombre(ev)} %</span>
              <span class="n" class:bas={kmh !== undefined && kmh <= vitesseFlotte + 0.05 && vitesses.size > 1}><i>{t.vitesse}</i>{kmh === undefined ? t.en_soute : remplir(t.kmh, { n: nombre(kmh) })}</span>
              <span class="n"><i>{tv.puissance}</i>{nombre(resumeVehicule(v)?.puissance ?? cv.puissance)}</span>
              <span class="n"><i>{t.poids}</i>{poids(masseVehicule(v))}</span>
              <span class="ouvrir" aria-hidden="true">›</span>
            </Lien>
          {/each}
        {/each}
      </div>
    </section>
    <!-- D1151 : plus de case « + place » : à la base, les véhicules du Spatioport sont là, chacun ouvre sa fiche. -->
    {#if aLaBase && libre && vue.etat.hangar.length > 0}{@render hangar()}{/if}

    <!-- D1424 : chaque véhicule a son stockage ; ici, tout ce que porte la flotte. -->
    {@const tout = partager(flotte.soute, munitionsFlotte(flotte).kg)}
    <section class="carte soute-flotte">
      <!-- D1196 (Preda, 18/12) : deux catégories, l'Entrepôt (les objets physiques) et la Cuve (les liquides). -->
      <h3>{tv.soute} · {nombre(soute(flotte))} / {poids(souteMax(flotte))}</h3>
      <div class="deux-soutes">
      <div>
      <h4 class="par-vehicule-titre">{textes.jeu.chargement.entrepot}</h4>
      <div class="contenu">
        {#if flotte.mission}
          <span class="tuile">
            <span class="mini"><Repere couche="mission" /></span>
            <span><b>{annonces[flotte.mission].titre}</b></span>
          </span>
        {/if}
        {#each tout.stockage.filter(([o]) => !estLiquide(o)) as [objet, quantite] (objet)}{@render porte(objet, quantite)}{/each}
        {#if !flotte.mission && !tout.stockage.some(([o]) => !estLiquide(o))}<span class="note">{tv.vide}</span>{/if}
      </div>
      </div>
      {#if munitionsFlotte(flotte).max > 0}
        <div>
          <h4 class="par-vehicule-titre">{textes.jeu.stockage.munitions} · {nombre(munitionsFlotte(flotte).kg)} / {poids(munitionsFlotte(flotte).max)}</h4>
          <div class="contenu">
            {#each tout.poste as [objet, quantite] (objet)}{@render porte(objet, quantite)}{:else}<span class="note">{textes.jeu.stockage.vide}</span>{/each}
          </div>
        </div>
      {/if}
      <div>
      <h4 class="par-vehicule-titre">{textes.jeu.chargement.cuve} · {nombre(liquides(flotte))} / {poids(reservoirMax(flotte))}</h4>
      <div class="contenu">
        {#each Object.entries(flotte.soute).filter(([o]) => estLiquide(o)) as [objet, quantite] (objet)}{@render porte(objet, quantite ?? 0)}{:else}
          <span class="note">{textes.jeu.chargement.rien_cuve}</span>
        {/each}
      </div>
      </div>
      </div>
      {#if Object.keys(flotte.soute).some((o) => flotte.vaisseaux.some((v) => installable(v, o)))}
        <p class="note">{t.installer_dans}</p>
      {/if}
      {#if attendRetour}<p class="note">{remplir(t.attend_retour, { temps: rebours(reste) })}</p>{/if}
    </section>
    {#if libre}<Attaque {vue} {numero} />{/if}
  {:else}
    <!-- La vue Composant d'un véhicule (D547) : il ne voyage qu'avec sa flotte. -->
    {#if solo}
      {@render verdict(flotte)}
    {:else}
      {@render bande(flotte)}
      {@render verdict(flotte)}
      {#if flotte.trajet}<nav class="retour"><span class="jeton mono roule">{remplir(t.en_route, { lieu: nomLieu(vue, but ?? flotte.position) })}</span></nav>{/if}
    {/if}

    <section class="hero">
      <div class="photo" class:carcasse={manque.length > 0}>
        {@render image(vehicule.modele, 180)}
        {#if manque.length > 0}<span class="etiquette">{tv.carcasse}</span>{/if}
      </div>
      <div class="identite">
        <!-- D1197 (Preda, 18/12) : on renomme ses véhicules. -->
        {#if nouveauNom === null}
          <div class="nommer">
            <h1 class:encadre={montre('vehicule:nom')}>{solo ? nomVaisseau(vehicule) : nomNumerote(vehicule, rang)}{#if nomVaisseau(vehicule) !== nomObjet(vehicule.modele)}<small class="du-modele"> ({nomObjet(vehicule.modele)})</small>{/if}</h1>
            {#if etape >= TUTO.LIBRE}
              <button class="btn sm ghost" onclick={() => (nouveauNom = vehicule.nom ?? '')}>{tv.renommer}</button>
            {/if}
          </div>
        {:else}
          <form
            class="nommer"
            onsubmit={(e) => {
              e.preventDefault();
              void renommer();
            }}
          >
            <!-- svelte-ignore a11y_autofocus -->
            <input bind:value={nouveauNom} maxlength="24" placeholder={nomObjet(vehicule.modele)} aria-label={tv.renommer} autofocus />
            <button class="btn sm" type="submit" disabled={jeu.occupe}>{tv.renommer_ok}</button>
            <button class="btn sm ghost" type="button" onclick={() => (nouveauNom = null)}>{tv.renommer_annuler}</button>
          </form>
        {/if}
        <dl>
          <div class:encadre={montre('vehicule:niveau')}><dt>{tv.niveau}</dt><dd>{c!.niveau}</dd></div>
          <div class="vert" class:encadre={montre('vehicule:combat')}><dt>{tv.puissance}</dt><dd>{nombre(rv?.puissance ?? c!.puissance)}</dd></div>
          <div class="vert" class:encadre={montre('vehicule:combat')}><dt>{tv.blindage}</dt><dd>{rv ? remplir(textes.jeu.resume_combat.blindage_valeur, { points: nombre(rv.blindage), pct: nombre(rv.blindage_pct) }) : nombre(c!.blindage)}</dd></div>
          <div class="vert"><dt>{tv.vitesse}</dt><dd>{remplir(t.kmh, { n: nombre(solo && !sec ? vitesseFlotte * (1 + gain / 100) : c!.vitesse) })}</dd></div>
          <div><dt>{tv.type}</dt><dd>{ficheVaisseau(vehicule.modele)?.unite ? tv.types_unite[domaineVaisseau(vehicule) ?? 'aucun'] : types[domaineVaisseau(vehicule) ?? 'terre']}</dd></div>
          <div><dt>{tv.position}</dt><dd>{coordonnees(placeDe(flotte, vue.maintenant), 1)}</dd></div>
          <!-- D969 : ses types d'attaque et de défense. -->
          <div><dt>{tv.attaque}</dt><dd>{typesAttaque.length > 0 ? typesAttaque.map((a) => attaquesNoms[a] ?? a).join(', ') : tv.sans_arme}</dd></div>
          <div><dt>{tv.armure}</dt><dd>{armure ? (armuresNoms[armure] ?? armure) : '—'}</dd></div>
          {#if chassis}
            <!-- D975 : le code de la nomenclature (classe, environnement, génération : IN-T10). -->
            <div><dt>{tv.code}</dt><dd class="mono">{chassis.code}-{domaineVaisseau(vehicule) === 'air' ? 'A' : 'T'}10</dd></div>
            <div><dt>{tv.points}</dt><dd>{nombre(chassis.attaque_points)} / {nombre(chassis.defense_points)}</dd></div>
            <!-- D973 : ce que le châssis permet. -->
            <div><dt>{tv.pv}</dt><dd>{nombre(chassis.pv)}</dd></div>
            <div><dt>{tv.cadence}</dt><dd>× {nombre(chassis.cadence, 2)}</dd></div>
            <div class="large"><dt>{tv.tourelles_possibles}</dt><dd>{chassis.tourelles.length === 0 ? '—' : chassis.tourelles.map((f) => famillesNoms[f] ?? f).join(', ')}</dd></div>
            <div class="large"><dt>{tv.protections_possibles}</dt><dd>{chassis.protections.length === 0 ? tv.aucune : chassis.protections.map((a) => armuresNoms[a] ?? a).join(', ')}</dd></div>
          {/if}
        </dl>
        {#if passifs.length > 0}
          <!-- D969 : le passif d'un équipier allumé à bord (Cartographe…) est dit avec les chiffres du véhicule. -->
          <ul class="passifs">
            {#each passifs as e (e.id)}
              <li><b>{remplir(tv.passif, { competence: competences[e.competence] ?? e.competence, nom: nomObjet(e.id) })}</b> {effetEquipier(jeu.catalogue!, e.id)}</li>
            {/each}
          </ul>
        {/if}
      </div>
      <div class="mesures">
        <div class:encadre={montre('vehicule:usage')}>
          <h3>{tv.usage}</h3>
          {@render jauge(tv.energie, `${nombre(c!.mw, 1)} / ${mw(c!.mwFourni)}`, ratio(c!.mw, c!.mwFourni), c!.mw > c!.mwFourni + 1e-9 ? '#ff6b6b' : '#43d1ff')}
          {@render jauge(tv.taches, `${c!.cpu} / ${c!.cpuFourni}`, ratio(c!.cpu, c!.cpuFourni), c!.cpu > c!.cpuFourni ? '#ff6b6b' : '#43d1ff')}
          {@render jauge(tv.stock, `${nombre(porteVehicule(vehicule))} / ${poids(souteVehicule(vehicule))} · ${nombre(ratio(porteVehicule(vehicule), souteVehicule(vehicule)))} %`, ratio(porteVehicule(vehicule), souteVehicule(vehicule)), surchargePct(flotte, rang) > 0 ? '#ff6b6b' : '#43d1ff')}
          {#if reservoirVehicule(vehicule) > 0}
            {@render jauge(t.reservoir, `${nombre(porteVehicule(vehicule, true))} / ${poids(reservoirVehicule(vehicule))}`, ratio(porteVehicule(vehicule, true), reservoirVehicule(vehicule)), sec ? '#ffb347' : '#43d1ff')}
          {/if}
          <div class:encadre={montre('vehicule:masse')}>
            {@render jauge(
              tv.masse,
              `${poids(masse.masse)} / ${poids(masse.portance)}`,
              ratio(masse.masse, masse.portance),
              masse.masse > masse.portance ? '#ff6b6b' : '#43d1ff',
            )}
          </div>
        </div>
        <div class:encadre={montre('vehicule:etat')}>
          <h3>{tv.etat} <b class="global" class:bas={etat < 100}>{nombre(etat)} %</b></h3>
          {@render jauge(tv.capacite, `${nombre(c!.capacite)} %`, c!.capacite, etat < 100 ? '#ffb547' : '#5fe0a0')}
          {@render jauge(tv.degats, `${nombre(vehicule.degats_pct)} %`, vehicule.degats_pct, '#ff6b6b')}
          {#if surchargePct(flotte, rang) > 0}
            {@render jauge(tv.surcharge, `−${nombre(surchargePct(flotte, rang))} %`, surchargePct(flotte, rang), '#ff6b6b')}
          {/if}
          {#if rations && ficheVaisseau(vehicule.modele)?.unite}
            <!-- D1431 : ses rations : les km qu'elles lui font marcher à pleine vitesse. -->
            {@const mienne = pas.get(rang) ?? 1}
            {@render jauge(
              tv.repas,
              mienne === 1 ? remplir(tv.repas_km, { km: nombre(rations.km) }) : tv.repas_sans,
              mienne === 1 ? Math.min(100, ratio(rations.km, 10 * jeu.catalogue!.flottes.unites.repas.km)) : 0,
              mienne === 1 ? '#5fe0a0' : '#ff6b6b',
            )}
          {/if}
        </div>
      </div>
    </section>

    <!-- D1440 (Preda, 21/12) : « À l'arrêt » et ses gestes, sous la fiche du véhicule, au-dessus des équipements. -->
    {#if solo}{@render route(flotte)}{@render contrats(flotte)}{/if}

    <!-- Les équipements : un véhicule en est fait comme une base est faite de bâtiments. -->
    <section class="equipements" class:encadre={montre('vehicule:equipements')}>
      <h3>{tv.equipements}</h3>
      {#each rangees as id (id)}
        {#if id === 'soute'}
          <article class="soute">
            <span class="vue"><img src={IMAGES.soute} alt="" /></span>
            <div class="nom">
              <!-- D1116 : le stockage d'une unité est son Sac à dos. -->
              <b>{ficheVaisseau(vehicule.modele)?.unite ? tv.sac_a_dos : tv.soute}</b>
              <span>{#if !ficheVaisseau(vehicule.modele)?.unite}{tv.niveau} {niveauDe(vehicule, 'soute')} · {/if}{poids(souteVehicule(vehicule))}</span>
            </div>
            {#if souteVehicule(vehicule) > 0}<div class="plein-soute"><JaugeStockage kg={porteVehicule(vehicule)} max={souteVehicule(vehicule)} couleur="#43d1ff" /></div>{/if}
            <div class="contenu">
              {#if flotte.mission && solo}
                <span class="tuile">
                  <span class="mini"><Repere couche="mission" /></span>
                  <span><b>{annonces[flotte.mission].titre}</b></span>
                </span>
              {/if}
              {#each solides as [objet, quantite] (objet)}
                <button
                  class="tuile"
                  class:clignote={etape === TUTO.MONTER && pret() && aInstallerTout.length <= 1 && installable(vehicule, objet)}
                  disabled={(!installable(vehicule, objet) && !libre) || jeu.occupe}
                  title={installable(vehicule, objet) ? remplir(tv.installer, { nom: nomObjet(objet) }) : nomObjet(objet)}
                  onclick={() => (vehicule !== null && installable(vehicule, objet) ? monter(objet) : ouvrirFiche({ genre: 'soute', flotte: numero, position: rang, objet }))}
                >
                  <span class="mini">{@render image(objet, 28)}</span>
                  <span><b>{nomObjet(objet)}</b><small>{quantiteCourte(objet, quantite ?? 0)}</small></span>
                </button>
              {/each}
              {#if !(flotte.mission && solo) && solides.length === 0}<span class="note">{tv.vide}</span>{/if}
              {#if !solo && !flotte.trajet && solides.length > 0}{@render passage(flotte, objetPasse, solides)}{/if}
            </div>
            {#if aInstallerTout.length > 1}
              <button class="btn sm plein tout-installer" class:clignote={etape === TUTO.MONTER && pret()} disabled={jeu.occupe} onclick={() => void toutInstaller()}>
                {tv.tout_installer}
              </button>
            {/if}
            {#if !ficheVaisseau(vehicule.modele)?.unite}{@render actionsEquipement('soute')}{/if}
          </article>
        {:else if id === 'marine'}
          {#if aLaBase}
            <!-- D1417 : ses armes, son armure, son sac, ses bottes ou son réacteur, pris à l'Entrepôt. -->
            <article class="soute">
              <span class="vue">{@render image('uni_armement', 34)}</span>
              <div class="nom"><b>{tv.entrepot_marine}</b><span>{tv.entrepot_marine_aide}</span></div>
              <div class="contenu">
                {#each pourMarine as [objet, quantite] (objet)}
                  <button class="tuile" disabled={jeu.occupe} title={remplir(tv.installer, { nom: nomObjet(objet) })} onclick={() => monter(objet)}>
                    <span class="mini">{@render image(objet, 28)}</span>
                    <span><b>{nomObjet(objet)}</b><small>{quantiteCourte(objet, quantite ?? 0)}</small></span>
                  </button>
                {/each}
                {#if pourMarine.length === 0}<span class="note">{tv.entrepot_marine_vide}</span>{/if}
              </div>
            </article>
          {/if}
        {:else if manque.includes(id)}
          <article class="absent">
            <span class="vue">{@render image(id, 34)}</span>
            <div class="nom"><b>{nomObjet(id)} <MarqueBatiment objet={id} /></b><span>{tv.manque}</span></div>
            {#if installable(vehicule, id) && flotte.soute[id]}
              <button class="btn sm" disabled={jeu.occupe} onclick={() => monter(id)}>{textes.jeu.fiche.installer}…</button>
            {:else}
              <p class="note">{ficheVaisseau(vehicule.modele)?.unite ? tv.manque_marine : tv.manque_quai}</p>
            {/if}
          </article>
        {:else}
          {@const e = ficheEquipement(id)}
          {#if e}
            {@const a = apports(vehicule, id)}
            {@const sorte = donne(id)}
            <article>
              <span class="vue">{@render image(id, 34)}</span>
              <div class="nom"><b>{id === CUVE ? tv.cuve_reservoir : nomObjet(id)}</b><span>{tv.niveau} {niveauDe(vehicule, id)}</span></div>
              <div class="apports">
                <!-- Vide, un équipement ne donne rien : une Navigation sans personne, 0 CPU (D547). -->
                {#if sorte.cpu}<span class:ok={a.cpu > 0} class:wa={a.cpu === 0}>{remplir(tv.fournit, { v: `${a.cpu} CPU` })}</span>{/if}
                {#if sorte.mw}<span class:ok={a.mw > 0} class:wa={a.mw === 0}>{remplir(tv.fournit, { v: mw(a.mw) })}</span>{/if}
                {#if e.portance_kg > 0}<span class="ok">{remplir(tv.souleve, { v: poids(portanceDe(vehicule, id)) })}</span>{/if}
                {#if sorte.puissance}<span class:ok={a.puissance > 0}>{remplir(tv.puissance_de, { v: nombre(a.puissance) })}</span>{/if}
                {#if id === QUAI}<span class="ok">{remplir(tv.quai_debit, { v: nombre(debitQuai(niveauDe(vehicule, id)), 0) })}</span>{/if}
                {#if e.propulsion}<span class="ok">{types[e.propulsion]}</span>{/if}
                {#if e.mw > 0}<span>{remplir(tv.prend, { v: mw(e.mw) })}</span>{/if}
                {#if e.cpu > 0}<span>{remplir(tv.prend, { v: `${e.cpu} CPU` })}</span>{/if}
              </div>
              {#if id === CUVE}
                <!-- D1450 : le carburant du véhicule est dans sa Cuve, pas dans son stockage. -->
                <div class="stock">
                  <ZoneStockage
                    contenu={enCuve}
                    charge={porteVehicule(vehicule, true)}
                    capacite={reservoirVehicule(vehicule)}
                    aide={nomObjet('carburant')}
                    sortir={libre ? (objet) => ouvrirFiche({ genre: 'soute', flotte: numero, position: rang, objet }) : null}
                  />
                  <!-- D1462 : ce que le carburant fait faire à la flotte, ou pourquoi elle ne part pas. -->
                  {#if libre && !flotte.saut}
                    <span class="portee" class:sec={reservoir === null}>
                      {#if reservoir}{remplir(solo ? t.cuve_portee : t.cuve_portee_flotte, { km: nombre(porteeCarburant(flotte)) })}
                      {:else if tropFort}{remplir(t.reservoir_niveau, { nom: nomObjet(tropFort.objet), n: tropFort.niveau_min })}
                      {:else}{sec ? t.reservoir_vide : t.reservoir_tuto}{/if}
                    </span>
                  {/if}
                  {#if !solo && !flotte.trajet && enCuve.length > 0}{@render passage(flotte, enCuve[0][0])}{/if}
                </div>
              {/if}
              {#if e.munitions_kg > 0 && libre}
                <!-- D2018 : ses munitions sont ici, pas dans son stockage. -->
                {@const munition = partage.poste.some(([o]) => o === passeObjet) ? passeObjet : (partage.poste[0]?.[0] ?? '')}
                <div class="stock">
                  <span class="note">{textes.jeu.stockage.munitions}</span>
                  <ZoneStockage
                    contenu={partage.poste}
                    charge={munitionsAuPoste(vehicule)}
                    capacite={munitionsMax(vehicule)}
                    sortir={(objet) => ouvrirFiche({ genre: 'soute', flotte: numero, position: rang, objet })}
                  />
                  {#if !solo && !flotte.trajet && munition}{@render passage(flotte, munition, partage.poste.length > 1 ? partage.poste : [])}{/if}
                </div>
              {/if}
              <!-- Son stockage : ce qui le fait marcher (D546). D1439 : le Quai n'en a pas ; D1450 : dans la Cuve, l'eau des feux. -->
              {#if e.stockage_kg > 0 && (id !== CUVE || contenuKg(vehicule, id) > 0)}
                <div class="stock">
                  <ZoneStockage
                    contenu={Object.entries(vehicule.contenus[id] ?? {}).map(([o, q]): [string, number] => [o, q ?? 0])}
                    charge={contenuKg(vehicule, id)}
                    capacite={stockageKg(vehicule, id)}
                    aide={(id === 'veh_combat' && tourellesAcceptees(vehicule)) || e.accepte.slice(0, 3).map(nomObjet).join(', ')}
                    encadre={montre('vehicule:stockage') && id === 'veh_poste'}
                    sortir={libre ? (objet) => ouvrirFiche({ genre: 'contenu', flotte: numero, position: rang, equipement: id, objet }) : null}
                    etiquette={(objet) => (ficheEquipier(jeu.catalogue!, objet) ? `${nombre(formeDe(vue, objet))} %` : null)}
                    choisi={ui.selection?.genre === 'contenu' && ui.selection.flotte === numero && ui.selection.position === rang && ui.selection.equipement === id ? ui.selection.objet : null}
                  />
                  <!-- D1432 : le nom de l'objet choisi, que la case ne donne qu'au survol. -->
                  {#if ui.selection?.genre === 'contenu' && ui.selection.flotte === numero && ui.selection.position === rang && ui.selection.equipement === id}
                    <b class="nom-choisi">{nomObjet(ui.selection.objet)}</b>
                  {/if}
                  <!-- D2035 (Preda) : le Moteur A8 est un objet à placer dans le Propulseur : il manque ici, et s'installe d'ici. -->
                  {#if moteurDe(vehicule, id)}
                    {@const moteur = moteurDe(vehicule, id)!}
                    <span class="portee sec" role="status">{remplir(textes.jeu.hangar.incomplet, { liste: nomObjet(moteur) })}</span>
                    {#if (flotte.soute[moteur] ?? 0) >= 1 || (aLaBase && (vue.etat.entrepot[moteur] ?? 0) >= 1)}
                      <button class="btn sm plein au-moteur" class:clignote={etape === TUTO.MONTER && pret()} disabled={jeu.occupe} onclick={() => void installerMoteur(moteur)}>{textes.jeu.fiche.installer}</button>
                    {/if}
                  {/if}
                  <!-- D1746 : vide, le Poste de combat dit quelles tourelles il prend ; armé, ce qu'il lui reste à tirer. -->
                  {#if id === 'veh_combat' && contenuKg(vehicule, id) === 0 && tourellesAcceptees(vehicule)}
                    <span class="note">{tv.tourelles_possibles} : {tourellesAcceptees(vehicule)}</span>
                  {/if}
                  {#if (id === 'veh_combat' || id === 'uni_armement') && contenuKg(vehicule, id) > 0 && etape >= TUTO.LIBRE}
                    {#each munitionsABord(flotte, rang) as m (m.objet)}
                      <span class="portee munitions" class:sec={m.a < m.kg - 1e-6}>
                        {remplir(tv.munitions_bord, { nom: nomObjet(m.objet), a: poids(m.a), kg: poids(m.kg) })}
                      </span>
                    {/each}
                  {/if}
                </div>
              {:else if id !== CUVE || !libre}
                <div class="stock note">{effetObjet(jeu.catalogue!, id)}</div>
              {/if}
              {@render actionsEquipement(id)}
            </article>
          {/if}
        {/if}
      {/each}
    </section>

    {#if genreStation === 'marchande'}<EtalStation {vue} {numero} />{/if}
    {#if solo}
      {#if attendRetour}<p class="note">{remplir(t.attend_retour, { temps: rebours(reste) })}</p>{/if}
      {#if libre}<Attaque {vue} {numero} />{/if}
      {#if aLaBase && libre && vue.etat.hangar.length > 0}{@render hangar()}{/if}
    {/if}
    {#if aLaBase && libre}
      <section class="carte">
        <button
          class="btn sm {rendreSur ? 'warn' : 'ghost'}"
          disabled={jeu.occupe || vue.etat.hangar.length >= vue.places.vaisseaux}
          onblur={() => (rendreSur = false)}
          onclick={async () => {
            if (!rendreSur) {
              rendreSur = true;
              return;
            }
            rendreSur = false;
            if (await agir({ type: 'rendre_vaisseau', flotte: numero, position: rang }, remplir(t.rendu, { nom: nomObjet(vehicule.modele) }))) {
              aller(cheminFlotte(numero));
            }
          }}
        >
          {rendreSur ? remplir(t.rendre_sur, { nom: nomNumerote(vehicule, rang) }) : `${t.rendre} · ${nomNumerote(vehicule, rang)}`}
        </button>
        <!-- D1475 (Preda : « ranger mon Fox dans mon Spatioport et mettre à la place un autre vaisseau »). -->
        {#each vue.etat.hangar as autre, hangar (hangar)}
          {#if melangePossible(flotte.vaisseaux.map((x, i) => (i === rang ? autre : x)))}
            <button
              class="btn sm"
              disabled={jeu.occupe}
              onclick={() =>
                void agir(
                  { type: 'echanger_vaisseau', flotte: numero, position: rang, hangar },
                  remplir(textes.jeu.hangar.echange, { nom: nomVaisseau(autre), autre: nomVaisseau(vehicule) }),
                )}
            >
              {remplir(t.remplacer_par, { nom: nomVaisseau(autre) })}
            </button>
          {/if}
        {/each}
        {#if vue.etat.hangar.length >= vue.places.vaisseaux}<p class="note">{remplir(t.hangar_plein, { n: vue.places.vaisseaux })}</p>{/if}
      </section>
    {/if}
  {/if}
</div>

<style>
  .portee {
    display: block;
    margin-top: 6px;
    font-size: 13px;
    line-height: 1.4;
    color: #5fe0a0;
  }
  .portee.sec {
    color: #ffb547;
  }
  .portee.munitions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 12px;
  }
  .page-flotte {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 22px 18px 28px;
  }
  .page-flotte.etroit {
    padding: 8px 10px 16px;
    gap: 10px;
  }
  .carte,
  .hero {
    background: rgba(4, 10, 22, 0.78);
    border: 1px solid rgba(120, 190, 255, 0.14);
  }
  .carte {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 10px;
    padding: 12px 14px;
  }
  .carte.offre {
    flex-flow: row wrap;
    align-items: center;
    justify-content: space-between;
  }
  .offre .note {
    margin: 4px 0 0;
  }
  .carte.vide {
    border: 1px dashed rgba(67, 209, 255, 0.45);
  }
  h1 {
    justify-self: start;
    font-size: clamp(22px, 3vw, 30px);
    line-height: 1.1;
    letter-spacing: 4px;
  }
  h3 {
    font: 700 12px var(--titre);
    letter-spacing: 3px;
    color: #8fb0d3;
    text-transform: uppercase;
  }

  /* --- La fiche --- */
  .hero {
    display: grid;
    grid-template-columns: minmax(220px, 1.15fr) minmax(210px, 1fr) minmax(210px, 1fr);
  }
  @container (max-width: 760px) {
    .hero {
      grid-template-columns: 1fr 1fr;
    }
    .photo {
      grid-column: 1 / -1;
      max-height: 210px;
    }
  }
  .page-flotte {
    container-type: inline-size;
  }
  .photo {
    position: relative;
    display: grid;
    place-items: center;
    min-height: 190px;
    overflow: hidden;
    background: #02060e;
  }
  .photo img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .carcasse img {
    filter: grayscale(0.85) brightness(0.6);
  }
  .etiquette {
    position: absolute;
    left: 10px;
    top: 10px;
    padding: 3px 10px;
    background: #ffb547;
    color: #1c1002;
    font: 700 12px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
  }
  .identite,
  .mesures {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 14px;
    min-width: 0;
  }
  .identite {
    align-items: flex-start;
  }
  dl {
    align-self: stretch;
    margin: 0;
  }
  dl div {
    display: flex;
    justify-content: space-between;
    gap: 10px;
    padding: 4px 0;
    border-bottom: 1px solid rgba(120, 190, 255, 0.1);
    font-size: 14px;
  }
  dt {
    color: #9db6d8;
  }
  dd {
    margin: 0;
    color: #e8f3ff;
    font-weight: 600;
    text-align: right;
  }
  .vert dt {
    color: #5fe0a0;
  }
  .mesures > div {
    display: flex;
    flex-direction: column;
    gap: 7px;
  }
  .global {
    margin-left: 8px;
    font-size: 18px;
    letter-spacing: 0;
    color: #5fe0a0;
  }
  .global.bas {
    color: #ffb547;
  }
  .jauge p {
    display: flex;
    justify-content: space-between;
    gap: 6px;
    font: 12px var(--mono);
    color: #9db6d8;
  }
  .jauge b {
    font-weight: 400;
    color: #e8f3ff;
  }
  .fil {
    display: block;
    height: 6px;
    background: rgba(120, 190, 255, 0.14);
  }
  .fil span {
    display: block;
    height: 100%;
    background: #43d1ff;
    transition: width 0.6s;
  }

  /* D1432 : le verdict, en tête. */
  .verdict {
    flex-direction: row;
    flex-wrap: wrap;
    align-items: center;
  }
  .verdict.danger {
    border-color: rgba(255, 107, 107, 0.6);
    box-shadow: inset 3px 0 0 #ff6b6b;
  }
  .verdict p b {
    color: #ff9a9a;
    font: 700 15px var(--titre);
    letter-spacing: 1px;
  }
  .du-modele {
    font: 600 16px var(--titre);
    letter-spacing: 1px;
    color: #9db6d8;
    white-space: nowrap;
  }
  .nom-choisi {
    font: 600 13px var(--corps);
    color: #7fe8ff;
  }

  /* --- Le trajet --- */
  /* Grisé, il se touche encore : il dit pourquoi. */
  /* D1563 : une planète est toute proche : le bouton passe au vert, comme son trait dans la vue Espace. */
  .hyper.court:not(.plein) {
    border-color: rgba(95, 224, 160, 0.65);
    color: #5fe0a0;
  }
  .hyper.eteint {
    border-color: rgba(140, 160, 185, 0.35);
    color: #7f93ab;
    cursor: help;
  }
  .route {
    flex-direction: row;
    flex-wrap: wrap;
    align-items: center;
  }
  .route.roule {
    border-color: rgba(67, 209, 255, 0.45);
  }
  .route .fil {
    flex: 1 1 120px;
  }
  .ordre {
    display: flex;
    align-items: center;
    gap: 8px;
    font: 14px var(--mono);
    color: #c9dbef;
  }
  .roule .ordre {
    color: #43d1ff;
  }
  .point {
    width: 7px;
    height: 7px;
    background: currentColor;
  }
  .boutons {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-left: auto;
  }

  /* --- Les véhicules --- */
  .parc {
    align-self: stretch;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 8px;
  }
  .appareil {
    position: relative;
    display: grid;
    place-items: center;
    width: 100%;
    height: 104px;
    overflow: hidden;
    border: 1px solid rgba(120, 190, 255, 0.25);
    background: rgba(2, 6, 14, 0.8);
    color: #c9dbef;
    cursor: pointer;
  }
  .appareil:hover:not(:disabled),
  .appareil.pris {
    border-color: #43d1ff;
    box-shadow: inset 0 0 0 1px #43d1ff;
  }
  .appareil:disabled {
    opacity: 0.45;
  }
  .appareil img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .pied {
    position: absolute;
    inset: auto 0 0;
    display: flex;
    justify-content: space-between;
    gap: 8px;
    padding: 5px 8px;
    background: rgba(2, 6, 14, 0.86);
    font-size: 12px;
  }
  .pied b {
    color: #e8f3ff;
  }
  .coche {
    position: absolute;
    right: 6px;
    top: 6px;
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    border: 1px solid #43d1ff;
    background: rgba(2, 6, 14, 0.85);
    color: #43d1ff;
  }
  .pris .coche {
    background: #43d1ff;
    color: #03101c;
  }

  /* --- Les équipements --- */
  .equipements {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  article {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 16px;
    padding: 0 14px 0 0;
    background: rgba(4, 10, 22, 0.82);
    border: 1px solid rgba(120, 190, 255, 0.16);
  }
  .vue {
    flex: none;
    display: grid;
    place-items: center;
    width: var(--item);
    height: var(--item);
    overflow: hidden;
    background: #02060e;
  }
  .vue img,
  .mini img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .nom {
    flex: 0 1 190px;
    display: flex;
    flex-direction: column;
    font: 12px var(--mono);
    color: #7fe8ff;
  }
  .nom b {
    font: 700 16px var(--titre);
    letter-spacing: 1px;
    color: #e8f3ff;
  }
  .apports {
    flex: 1 1 160px;
    display: flex;
    flex-wrap: wrap;
    gap: 2px 14px;
    padding: 4px 0;
    font-size: 13px;
    color: #c9dbef;
  }
  .ok {
    color: #5fe0a0;
  }
  .etroit .apports,
  .plein-soute {
    flex: 1 1 100%;
    order: 9;
    padding: 0 12px 10px;
    box-sizing: border-box;
  }
  .etroit .contenu {
    padding-left: 10px;
  }
  .au-moteur {
    align-self: flex-start;
  }
  .stock {
    flex: 1 1 220px;
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 6px 0;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 8px;
    margin-left: auto;
    padding: 6px 0;
  }
  /* D1467 : sur un écran large, les colonnes des équipements s'alignent d'une ligne à l'autre. */
  @container (min-width: 900px) {
    .equipements article:not(.soute) {
      display: grid;
      grid-template-columns: var(--item) 180px minmax(0, 1fr) minmax(0, 360px) 190px;
    }
    .equipements article:not(.soute) > .nom {
      grid-column: 2;
    }
    .equipements article:not(.soute) > .apports {
      grid-column: 3;
    }
    .equipements article:not(.soute) > .stock {
      grid-column: 4;
    }
    .equipements article:not(.soute) > .actions {
      grid-column: 5;
      grid-row: 1;
      justify-content: flex-end;
    }
  }
  /* Plus étroit, le stockage passe à la ligne : il ne colle pas au bord. */
  @container (max-width: 899px) {
    .equipements article:not(.soute) > .stock {
      padding-left: 12px;
    }
  }
  .wa {
    color: #ffb547;
  }
  .contenu {
    flex: 1 1 200px;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    padding: 8px 0;
  }
  .tuile {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 48px;
    padding: 3px 12px 3px 3px;
    border: 1px solid rgba(67, 209, 255, 0.4);
    background: rgba(67, 209, 255, 0.07);
    color: #e8f3ff;
    font-size: 13px;
    text-align: left;
  }
  button.tuile:not(:disabled) {
    cursor: pointer;
  }
  .tuile.choisie {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.2);
  }
  .tuile b {
    display: block;
  }
  small {
    font: 12px var(--mono);
    color: #7fe8ff;
  }
  .mini {
    display: grid;
    place-items: center;
    width: var(--vignette);
    height: var(--vignette);
    overflow: hidden;
  }
  .ordres:empty {
    display: none;
  }
  /* D1438 : sa propre ligne sous « À l'arrêt », jamais sous le visiophone. */
  .ordres {
    flex: 1 1 100%;
    display: grid;
    justify-items: start;
    gap: 6px;
  }
  .ordres :global(.geste) {
    margin-top: 0;
    min-width: min(100%, 280px);
  }
  /* Le bouton garde sa taille sous une longue phrase. */
  .ordres :global(.geste .btn.bloc) {
    justify-self: start;
    width: min(100%, 280px);
  }
  .absent {
    border: 1px dashed rgba(255, 181, 71, 0.6);
    background: rgba(4, 10, 22, 0.6);
  }
  .absent img {
    filter: grayscale(1) brightness(0.45);
  }
  .absent .nom {
    color: #ffb547;
  }

  /* --- Le résumé de la flotte (D547) --- */
  .tete {
    flex-direction: row;
    flex-wrap: wrap;
    align-items: stretch;
    gap: 14px 28px;
  }
  .titre-flotte {
    flex: 1 1 240px;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .famille {
    font: 700 11px var(--titre);
    letter-spacing: 3px;
    color: #7fe8ff;
    text-transform: uppercase;
  }
  .mesures-flotte {
    flex: 1 1 260px;
    display: flex;
    flex-direction: column;
    gap: 7px;
  }
  .vitesse {
    display: flex;
    justify-content: space-between;
    font: 12px var(--mono);
    color: #9db6d8;
  }
  .vitesse b {
    margin-left: auto;
    font-weight: 400;
    color: #e8f3ff;
  }
  .tete-compo {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    justify-content: space-between;
    gap: 6px 16px;
  }
  .passer {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    width: 100%;
  }
  .passer select {
    min-height: 32px;
    padding: 4px 8px;
    background: #0a1626;
    border: 1px solid rgba(120, 190, 255, 0.25);
    color: #e8f3ff;
    font: inherit;
  }
  .repartir {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 13px;
    color: #c9dbef;
    cursor: pointer;
  }
  .compo {
    align-self: stretch;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .compo .titres,
  .compo :global(.rang) {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 70px 90px 90px 80px 20px;
    align-items: center;
    gap: 10px;
    padding: 0 12px;
  }
  .compo .titres {
    font: 600 11px var(--titre);
    letter-spacing: 1.5px;
    color: #9db6d8;
    text-transform: uppercase;
    text-align: right;
  }
  .compo .titres span:first-child {
    text-align: left;
  }
  .compo :global(.rang) {
    min-height: 46px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(4, 10, 22, 0.6);
    color: #e8f3ff;
    text-decoration: none;
  }
  .compo :global(.rang:hover),
  .compo :global(.rang:focus-visible) {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.08);
  }
  .compo :global(.rang.carcasse) {
    color: #8fa3bd;
  }
  .qui {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .qui b {
    font: 600 15px var(--corps);
  }
  .qui small {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: #8fb0d3;
  }
  .n {
    font: 13px var(--mono);
    text-align: right;
    white-space: nowrap;
  }
  .n i {
    display: none;
  }
  .n.bas {
    color: #ffb547;
  }
  .ouvrir {
    font-size: 20px;
    color: #43d1ff;
    text-align: right;
  }
  .modele {
    display: flex;
    align-items: center;
    margin-top: 6px;
    font: 700 14px var(--titre);
    letter-spacing: 1px;
    color: #e8f3ff;
  }
  /* Étroit : le nom sur une ligne, ses chiffres dessous, chacun avec son mot. */
  @container (max-width: 620px) {
    .compo .titres {
      display: none;
    }
    .compo :global(.rang) {
      grid-template-columns: repeat(4, minmax(0, 1fr));
      gap: 4px 8px;
      padding: 8px 10px;
    }
    .qui {
      grid-column: 1 / -1;
    }
    .n {
      display: flex;
      flex-direction: column;
      font-size: 12px;
      text-align: left;
    }
    .n i {
      display: block;
      font: 600 10px var(--titre);
      letter-spacing: 1px;
      color: #9db6d8;
      text-transform: uppercase;
    }
    .ouvrir {
      display: none;
    }
  }
  .bande {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .bande :global(.puce) {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    min-height: 36px;
    padding: 0 14px;
    border: 1px solid rgba(120, 190, 255, 0.25);
    background: rgba(4, 10, 22, 0.8);
    color: #c9dbef;
    font: 700 13px var(--titre);
    letter-spacing: 1px;
    text-decoration: none;
  }
  .bande :global(.puce:hover) {
    border-color: #43d1ff;
  }
  .bande :global(.puce.ici) {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.14);
    color: #e8f3ff;
  }
  .mal {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: #ffb547;
  }
  .deux-soutes {
    align-self: stretch;
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
    gap: 4px 28px;
  }
  .deux-soutes .par-vehicule-titre {
    margin-top: 0;
  }
  .route .reservoir {
    flex: 1 1 100%;
    margin-top: 0;
  }
  .mini-v {
    display: inline-grid;
    place-items: center;
    width: 28px;
    height: 28px;
    margin-right: 8px;
    vertical-align: middle;
    overflow: hidden;
  }
  .mini-v :global(img) {
    width: 28px;
    height: 28px;
    object-fit: cover;
  }
  .fois {
    color: #7fe8ff;
  }
  .manque {
    color: #ffb547;
  }
  /* Le réservoir (D671). */
  .reservoir {
    display: grid;
    grid-template-columns: 56px 1fr auto;
    gap: 12px;
    align-items: center;
    margin-top: 12px;
    padding: 8px 10px;
    background: rgba(6, 13, 26, 0.6);
    border: 1px solid rgba(120, 190, 255, 0.14);
  }
  .reservoir.actif {
    border-color: rgba(255, 176, 61, 0.55);
    box-shadow: inset 3px 0 0 #ffb03d;
  }
  .reservoir div {
    display: grid;
    gap: 2px;
  }
  .reservoir b {
    color: #ffd98a;
    font: 700 13px/1.1 Rajdhani, sans-serif;
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }
  .reservoir span {
    color: #c9d8ea;
    font-size: 12px;
  }
  .lente {
    color: #ffb03d;
  }
  .par-vehicule-titre {
    margin: 14px 0 6px;
    color: #8fb0d3;
    font: 700 11px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
  }
  .soute-flotte .contenu {
    align-self: stretch;
  }

  /* --- La vue d'un véhicule --- */
  .retour {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .retour :global(.jeton),
  .retour .jeton {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-height: 34px;
    padding: 0 12px;
    border: 1px solid rgba(120, 190, 255, 0.25);
    background: rgba(4, 10, 22, 0.8);
    color: #e8f3ff;
    font: 700 13px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
    text-decoration: none;
  }
  .retour .mono {
    font: 12px var(--mono);
    letter-spacing: 0;
    text-transform: none;
    color: #9db6d8;
  }
  .retour .roule {
    color: #43d1ff;
  }
  .gain {
    margin-left: 6px;
    font: 700 11px var(--mono);
    font-style: normal;
    color: #5fe0a0;
  }
  .passifs {
    display: grid;
    gap: 4px;
    margin: 10px 0 0;
    padding: 8px 10px;
    list-style: none;
    border-left: 2px solid #5fe0a0;
    background: rgba(95, 224, 160, 0.07);
    color: #cfe9dc;
    font-size: 12px;
    line-height: 1.4;
  }
  .passifs b {
    color: #5fe0a0;
  }
  /* D1432, téléphone : une rangée pour les véhicules, qui défile. */
  .etroit .bande {
    flex-wrap: nowrap;
    overflow-x: auto;
    overscroll-behavior-x: contain;
    scrollbar-width: none;
  }
  .etroit .bande :global(.puce) {
    flex: none;
    min-height: 44px;
    white-space: nowrap;
  }
  .etroit :global(.rang) {
    min-height: 44px;
  }
  .etroit :global(.btn),
  .etroit .passer select {
    min-height: 44px;
  }
  .etroit .passer select,
  .etroit .nommer input {
    font-size: 16px;
  }
  .etroit .nommer input {
    min-width: 0;
    width: 100%;
    height: 44px;
  }
  .etroit .repartir {
    min-height: 44px;
  }
  .etroit .n i,
  .etroit .famille,
  .etroit .par-vehicule-titre {
    font-size: 12px;
  }
  /* D1197 : renommer un véhicule. */
  .nommer {
    display: flex;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
  }
  .nommer input {
    height: 40px;
    min-width: 260px;
    padding: 0 10px;
    border: 1px solid #43d1ff;
    background: rgba(2, 6, 14, 0.85);
    color: #e8f3ff;
    font: 700 22px var(--titre);
    letter-spacing: 1px;
  }
</style>
