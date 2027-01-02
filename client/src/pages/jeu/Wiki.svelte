<script lang="ts">
  // Le wiki technique (D549) : tout ce qui est dans le jeu, lu dans ses données (le catalogue du
  // moteur, les textes) : chaque version du jeu met les chiffres à jour.
  // D1442 (Preda, 21/12 : « il n'est pas à destination des joueurs ») : la référence de l'équipe. Rangé en chapitres et en
  // articles courts ; les numéros de décision sont à côté du titre ; ni mode d'emploi des écrans, ni histoire des règles.
  // D840 : rangé comme Preda décrit le jeu (Bâtiments-Colonie, Bâtiments-Véhicule, composants et leurs objets) ;
  // ce que le jeu ne fait pas encore est dit « pas encore dans le jeu ».
  // Réservé à l'administration : hors production seulement, en attendant les rôles.
  // Chaque ligne porte son illustration quand le jeu en a une (les mêmes images que dans la base).
  import { tick } from 'svelte';
  import ArbreValeurs from './ArbreValeurs.svelte';
  import { contenuCargo, descriptionObjet, jeu, nomEmplacement, nomObjet } from '../../lib/base.svelte';
  import { texteEtape, texteMetier, texteQuete } from '../../lib/points';
  import { AUTONOMIE_COURTE_H } from '../../lib/batiments';
  import { effetModuleTir } from '../../lib/tourelles';
  import { arret } from '../../lib/missiles';
  import { butinMine, primeBetes } from '../../lib/gainsMetiers';
  import { aide, voies } from '../../lib/carnet.svelte';
  import { session } from '../../lib/etat.svelte';
  import { nomMecha, OBJET as MECHA, phraseObjet } from '../../lib/excavation';
  import { ENSEIGNES } from '../../lib/enseignes';
  import { fenetreSaut } from '../../lib/flottes';
  import { duree, dureeJeuReel, nombre, pourcent, remplir, taux } from '../../lib/format';
  import { nomAtelier, nomSorteInfra } from '../../lib/infrastructures';
  import { BANNIERES, IMAGES, PHOTOS_ESSAIM, photoObjet } from '../../lib/images';
  import { fondDe } from '../../lib/images-carte';
  import { nomGenre } from '../../lib/combat.svelte';
  import { ouSUtilise, sertAFabriquer, usageObjet } from '../../lib/usages';
  import { teinteCategorie } from '../../lib/couleurs-categories';
  import type { Ligue } from '../../types/Ligue';
  import type { IdBatiment } from '../../types/IdBatiment';
  import textes from '../../textes/fr.json';
  /** D990 : le nom d'un haut fait. */
  const nomHautFait = (id: string) => (textes.jeu.dossier.hauts_faits as Record<string, { nom: string }>)[id]?.nom ?? id;
  import type { RecetteFaconneuse } from '../../types/RecetteFaconneuse';
  import type { Roche } from '../../types/Roche';
  import imagePompe from '../../images/cen_pompe.webp';
  import sceneConstructeur from '../../images/scenes/scene-sc.webp';
  import imageGaz from '../../images/obj_gaz.jpg';
  import imageMunitions from '../../images/obj_munitions.webp';

  const t = textes.jeu.wiki;
  const c = jeu.catalogue!;
  /** D854 : l'attente après l'amélioration vers le niveau n (secondes réelles), sans multiplicateur ni Chantier. */
  function attente(n: number): number {
    const r = c.batiments.regles;
    const table = r.recharges_s;
    return n <= table.length ? table[n - 1] : table[table.length - 1] + (n - table.length) * r.recharge_au_dela_s;
  }
  // D855 : préinstallé, ou kit de la Capitale (et sa ligue).
  function miseEnPlace(b: (typeof c.batiments.batiment)[number]): string {
    if (b.hors_places) return 'Hors places';
    if (!b.objet) return 'Préinstallé';
    const a = c.metropole.article.find((x) => x.objet === b.objet);
    return `Kit · ${nombre(a?.achat ?? 0)} TX${a?.ligue ? ` · ligue ${[a.ligue, ...(a.aussi ?? [])].join(' ou ')}` : ''}`;
  }
  // D1112 : le modèle commun des structures (son tableau).
  const nomsStructures: Record<string, string> = {
    capitale: 'Capitale',
    metropole: 'Métropole',
    bastion: 'Bastion',
    couvee: 'Couvée',
    superviseur: 'Superviseur',
    colonie: 'Colonie',
    marche_noir: 'Camp du marché noir',
  };
  const ciblesMissiles: Record<string, string> = {
    infrastructure: 'Mine, raffinerie, usine, habitations',
    superviseur: 'Superviseur',
    barrage: 'Barrage',
    bastion: 'Bastion',
    metropole: 'Métropole',
    capitale: 'Capitale',
    couvee: 'Couvée (de sa planète)',
  };
  const sourcesTourelles: Record<string, string> = {
    colonie: 'celles de son Périmètre',
    bastion: 'sa garnison',
    couvee: 'sa Frontière (aiguillons, sporuleurs)',
  };
  /** La part des dégâts qu'arrêtent tant de points de défense (en %), comme pour un véhicule. */
  function arretStructure(points: number): number {
    const r = c.flottes.combat;
    const b = points * r.blindage_point_chassis;
    return Math.min(r.blindage_max, b / (b + r.blindage_moitie)) * 100;
  }
  /** Les attentes écrites une à une ; au-delà, elles montent d'un pas égal. */
  const NIVEAUX = Array.from({ length: c.batiments.regles.recharges_s.length }, (_, i) => i + 1);
  const noms: Record<string, { nom: string; role?: string; ordre?: string }> = textes.jeu.batiments;
  const categories: Record<string, string> = textes.jeu.categories;
  const compagnies: Record<string, { nom: string; metier: string }> = textes.jeu.compagnies;
  const nomCompagnie = (id: string) => compagnies[id]?.nom ?? id;
  // D1853, D1854 : ce que l’équipe sait de la Bourse, et que les joueurs devinent.
  const FAITS_BOURSE: Record<string, string> = {
    mine: 'Mine de l’État touchée',
    raffinerie: 'Raffinerie touchée',
    usine_munitions: 'Usine de munitions touchée',
    arsenal: 'Arsenal touché',
    habitation: 'Résidence touchée',
    barrage: 'Barrage touché',
    attaque: 'Superviseur, fort ou bastion attaqué',
    defense: 'Attaque repoussée',
    bastion: 'Bastion tombé',
    raid: 'Colonie pillée',
  };
  const CARACTERES: Record<string, string> = {
    contraire: 'baisse quand les Traders en achètent, monte quand ils en vendent.',
    suiveuse: 'fait ce que {autre} a fait à la séance d’avant.',
    mesure: 'monte si les Traders y ont mis ni trop, ni trop peu de leur argent (la moitié à une fois et demie la part moyenne), baisse sinon.',
    rivale: 'monte si les Traders y ont mis plus que dans {autre}, baisse moitié moins fort sinon.',
    desordre: 'monte si des colons ont attaqué quelque chose depuis la dernière séance, baisse moitié moins fort sinon.',
    tendance: 'monte quand six compagnies sur dix viennent de monter, baisse moitié moins fort quand six sur dix viennent de baisser.',
    semaine: 'la même courbe chaque semaine, au plus haut le vendredi à 17 h UTC, quoi que fassent les Traders.',
  };
  const refus: Record<string, string> = textes.jeu.refus;
  const planetesNoms: Record<string, string> = textes.jeu.planetes;
  const classes: Record<string, string> = textes.jeu.classes_vaisseaux;
  const variantes: Record<string, { terre?: string; air?: string }> = textes.jeu.variantes_vaisseaux;
  /** Ce que chaque Bâtiment-Colonie accueille (Preda, 08/12). */
  const accueille: Record<string, string> = textes.jeu.wiki.accueille;
  const effets: Record<string, string> = { ...textes.jeu.outils, ...textes.jeu.wiki.effets_modules };
  // D841 : les armes et les armures.
  const armes = textes.jeu.armes;
  const attaques: Record<string, string> = armes.attaques;
  const armures: Record<string, string> = armes.armures;
  const contre: Record<string, string> = armes.contre;
  const familles: Record<string, string> = armes.familles;
  const tr = c.flottes.tourelles;
  const ATTAQUES = ['normale', 'percante', 'siege', 'magique', 'chaos', 'sorts', 'heros'] as const;
  const ARMURES = ['legere', 'moyenne', 'lourde', 'fortifiee', 'heros', 'sans_armure'] as const;
  const part = (a: (typeof ATTAQUES)[number], b: (typeof ARMURES)[number]) => c.flottes.combat.degats[a]?.[b] ?? 1;
  const estTourelle = (objet: string) => objet.startsWith('tourelle_');
  const classesEssaim: Record<string, string> = armes.classes_essaim;
  const portees: Record<string, string> = armes.portees;
  /** D842 : au corps à corps, seulement ce qui est à sa hauteur ; à distance, le sol et les airs. */
  const viseEssaim = (vole: boolean, portee: string) => (portee === 'distance' ? `${contre.sol}, ${contre.air}` : vole ? contre.air : contre.sol);
  /** Qui porte quelle armure, quelle attaque, et ce qu'il vise. */
  const unites = [
    ...c.flottes.vaisseau.map((v) => ({ nom: `Véhicule : ${nomObjet(v.id)}`, armure: v.armure, attaque: 'ses tourelles', vise: 'selon ses tourelles' })),
    { nom: 'La base, les tourelles du Périmètre', armure: c.flottes.combat.armure_batiments, attaque: 'ses tourelles', vise: 'selon ses tourelles' },
    {
      nom: 'Garde d’Open Security',
      armure: c.securite.garde.armure,
      attaque: attaques[c.securite.garde.attaque],
      vise: c.securite.garde.contre.map((x) => contre[x]).join(', '),
    },
  ];

  const permis = $derived(session.infos !== null && session.infos?.environnement !== 'prod');
  let filtre = $state('');
  const cherche = $derived(filtre.trim().toLowerCase());
  /** Une ligne de tableau reste visible si elle contient le texte cherché. */
  const garde = (...morceaux: (string | number | undefined)[]) =>
    cherche === '' || morceaux.join(' ').toLowerCase().includes(cherche);
  /** D970 : les objets, groupés par catégorie (l'ordre des catégories du jeu), filtrés par la recherche. */
  const objetsParCategorie = $derived.by(() => {
    const groupes = new Map<string, typeof c.objets.objet>();
    for (const cle of Object.keys(categories)) groupes.set(cle, []);
    for (const o of c.objets.objet.filter((o) => garde(o.id, nomObjet(o.id), categories[o.categorie] ?? o.categorie))) {
      if (!groupes.has(o.categorie)) groupes.set(o.categorie, []);
      groupes.get(o.categorie)!.push(o);
    }
    return [...groupes].filter(([, liste]) => liste.length > 0);
  });

  // --- Prix ---------------------------------------------------------------------------------------
  const TERRAINS = { montagne: 'une montagne', foret: 'une forêt', rive: 'une rive' };
  function vente(objet: string, compagnie = 'sellr'): number | undefined {
    return c.metropole.article.find((a) => a.objet === objet && a.compagnie === compagnie)?.vente;
  }
  const prixTexte = (objet: string) =>
    c.metropole.article
      .filter((a) => a.objet === objet)
      .map((a) => `${compagnies[a.compagnie]?.nom ?? a.compagnie} ${[a.achat != null ? `vend ${nombre(a.achat, 2)}` : '', a.vente != null ? `rachète ${nombre(a.vente, 2)}` : ''].filter(Boolean).join(', ')}`)
      .join(' · ');

  // --- Roches (D549) ------------------------------------------------------------------------------
  const valeur = (r: Roche) => r.sortie.reduce((s, p) => s + p.part * (vente(p.objet) ?? 0), 0);
  const simples = c.roches.roche.filter((r) => r.sorte === 'mono');
  const totalSousSol = c.roches.roche.reduce((s, r) => s + r.sous_sol, 0);
  function rapport(r: Roche): number | null {
    if (r.sorte === 'mono') return null;
    const minerais = r.sortie.map((p) => p.objet).filter((o) => o !== 'scories');
    const pairs = simples.filter((m) => m.sortie.some((p) => minerais.includes(p.objet)));
    if (pairs.length === 0) return null;
    return valeur(r) / (pairs.reduce((s, m) => s + valeur(m), 0) / pairs.length);
  }

  // --- Exotique (D287) et commandes (D289) -------------------------------------------------------------
  const ex = c.metropole.exotique;
  /** Le prix d'ailleurs pour un stock donné : a × k / (k + S), jamais sous le plancher. */
  const prixAilleurs = (stock: number) => Math.max(ex.plancher_tx, (ex.ailleurs_tx * ex.stock_moitie_kg) / (ex.stock_moitie_kg + stock));
  const cmd = c.metropole.commandes;
  const tiki = c.tiki;
  const cadeauxTiki: Record<string, { nom: string }> = textes.jeu.tiki_bar.cadeaux;
  const nomVille = (id: string) => textes.jeu.villes[id as keyof typeof textes.jeu.villes]?.nom ?? id;

  // D1442 : les chapitres et leurs articles. Un chapitre à la fois ; la recherche lit tous les chapitres.
  type Chapitre = { id: string; nom: string; articles: [string, string][] };
  const CHAPITRES: Chapitre[] = [
    {
      id: 'reperes',
      nom: 'Repères',
      articles: [
        ['schema', 'Un même schéma par race'],
        ['temps', 'Échelles et temps'],
        ['generations', 'Générations et plans'],
        ['grades', 'Rang et grade'],
        ['reputation', 'Réputation'],
        ['hauts-faits', 'Badges (hauts faits)'],
        ['choix', 'Choix de la prise en main'],
        ['carnet', 'Carnet de colonie'],
        ['transactions', 'Relevé des TX'],
        ['tchat', 'Signal du tchat'],
        ['alertes', 'Alertes, dossier public et signalements'],
        ['moderation', 'Modération'],
        ['saisons', 'Saisons de classement'],
        ['suppression', 'Suppression d’un compte'],
        ['ordre', 'Voix de l’Ordre'],
      ],
    },
    {
      id: 'colonie',
      nom: 'La colonie',
      articles: [
        ['batiments', 'Bâtiments-Colonie'],
        ['ameliorations', 'Améliorations'],
        ['places', 'Places et changement de ligue'],
        ['etat', 'État des bâtiments et de la colonie'],
        ['reparation', 'Dégâts, réparation, désinfection'],
        ['kits', 'Caserne, Radar, Gare, Lance-missiles'],
        ['dome', 'Bouclier du Dôme'],
        ['contremesures', 'Système contre-mesure'],
        ['contremesures-etat', 'Contre-mesures de l’État'],
        ['radar', 'Radar de la colonie'],
        ['lignes-perimetre', 'Lignes du Périmètre et modules de tir'],
        ['tranchees', 'Défense de la colonie'],
        ['modules', 'Modules'],
        ['cuve', 'Cuve de l’Entrepôt'],
        ['abandon', 'Colonies abandonnées'],
        ['vacances', 'Vacances'],
      ],
    },
    {
      id: 'production',
      nom: 'La production',
      articles: [
        ['centrale', 'Centrale'],
        ['reseaux', 'Réseaux de la Capitale'],
        ['excavation', 'Excavation'],
        ['etages', 'Étages et mécha'],
        ['roches', 'Roches brutes'],
        ['raffinerie', 'Raffinerie'],
        ['fonderie', 'Fonderie'],
        ['faconneuse', 'Façonneuse'],
        ['epreuves', 'Épreuves de l’Ordre'],
        ['assembleuse', 'Assembleuse'],
        ['constructeur', 'Constructeur'],
        ['fusionneur', 'Fusionneur'],
        ['cuisine', 'Cuisine des rations'],
      ],
    },
    {
      id: 'flottes',
      nom: 'Véhicules et flottes',
      articles: [
        ['chassis', 'Châssis-Véhicule-Terran'],
        ['composants', 'Bâtiments-Véhicule'],
        ['carburant', 'Carburant et Cuve'],
        ['stockage', 'Stockage, surcharge, chargement'],
        ['equipage', 'Équipiers'],
        ['marines', 'Marines (Châssis-Units-Terran)'],
        ['unites', 'Bâtiments-Unités'],
        ['eau', 'La Cuve contre les feux'],
        ['furtif', 'Furtif'],
        ['stations', 'Stations des ligues'],
      ],
    },
    {
      id: 'combat',
      nom: 'Le combat',
      articles: [
        ['armes', 'Armes et armures'],
        ['tourelles', 'Tourelles'],
        ['munitions', 'Munitions des tourelles'],
        ['imprevus', 'Imprévus'],
        ['toxine', 'Quête de la toxine'],
        ['missiles', 'Missiles'],
        ['equilibre', 'Équilibrage des classes'],
        ['structures', 'Modèle commun des structures'],
        ['attaque-structure', 'Attaquer une infrastructure'],
        ['rapports', 'Rapports de combat'],
        ['raids', 'Raids'],
        ['detection', 'Détection des étrangers'],
      ],
    },
    {
      id: 'commerce',
      nom: 'Métropoles et commerce',
      articles: [
        ['planetes', 'Planètes et exotiques'],
        ['compagnies', 'Compagnies'],
        ['regles-prix', 'Taxes, cours et LePlein'],
        ['entreprises', 'Qui fournit quel bâtiment'],
        ['open-security', 'Contrats d’Open Security'],
        ['commande', 'Commande du jour'],
        ['missions', 'Missions de Preum’s'],
        ['mines', 'Mines industrielles'],
        ['fermes', 'Fermes hydroponiques'],
        ['iris', 'Hyperespace'],
        ['bourse', 'Bourse'],
        ['monnaies', 'Monnaies et change'],
        ['prets', 'Prêts'],
        ['tiki', 'Tiki Bar'],
        ['loterie', 'PredaMillion'],
      ],
    },
    {
      id: 'ligues',
      nom: 'Ligues et trains',
      articles: [
        ['ligues', 'Les cinq ligues'],
        ['raider', 'Raider : attaquer et piller'],
        ['support', 'Support : intercepter et défendre'],
        ['depannage', 'Logistic : dépanner les flottes'],
        ['fret', 'Bourse de fret'],
        ['tournees', 'Logistic : les tournées du train'],
        ['train', 'Le train des Logisticiens'],
        ['lignes', 'Lignes des Superviseurs'],
        ['courses', 'Courses'],
        ['colis', 'Colis'],
        ['depot', 'Dépôt chez un allié'],
        ['pillage', 'Pillage des trains'],
        ['train-front', 'Le train ravitaille le front'],
      ],
    },
    {
      id: 'politique',
      nom: 'Politique et justice',
      articles: [
        ['parlement', 'Parlement'],
        ['chantiers', 'Chantiers planétaires'],
        ['operation', 'Opération de la semaine (EDG)'],
        ['epreuves-ligue', 'Épreuves de ligue (EDG)'],
        ['effort', 'Guerre des drapeaux (EDG)'],
        ['institutions', 'Institutions de la Capitale'],
        ['justice', 'Inspection, police, casier'],
        ['marche-noir', 'Camp de marché noir'],
        ['chefs', 'Les deux camps ont un chef'],
        ['gouvernement', 'Mener le Gouvernement'],
      ],
    },
    {
      id: 'etat',
      nom: 'L’État terran et le front',
      articles: [
        ['usines', 'Composants de la Capitale'],
        ['ateliers', 'Ateliers de la Capitale'],
        ['decideur', 'Ce que l’État décide seul'],
        ['population', 'Population et Caserne'],
        ['acheminement', 'Acheminement'],
        ['trains-etat', 'Trains d’État'],
        ['infrastructures', 'Infrastructures de la carte'],
        ['chantier-etat', 'Chantier des structures d’État'],
        ['superviseurs', 'Superviseurs'],
        ['batiments-etat', 'Niveaux des bâtiments d’État'],
        ['bastions', 'Bastions'],
        ['gestion', 'Prendre une structure en charge'],
        ['front', 'Équilibre du front'],
        ['chute', 'Chute et nettoyage d’un bastion'],
        ['dotation', 'Dotation et stocks d’un bastion'],
        ['ravitaillement', 'Ravitailler le front'],
      ],
    },
    {
      id: 'essaim',
      nom: 'L’Essaim',
      articles: [
        ['unites-zerg', 'Châssis-Units-Zerg'],
        ['couvee', 'Production d’une couvée'],
        ['stock-couvee', 'Stock et biomasse'],
        ['reines', 'Reines et essaimages'],
        ['hordes', 'Hordes en marche'],
        ['groupes', 'Petits groupes de l’Essaim'],
        ['cibles', 'Cibles des hordes'],
        ['ver', 'Ver de l’Essaim'],
        ['gestion-couvee', 'Prendre une couvée en charge'],
        ['essaims', 'Les Essaims'],
        ['prise', 'Prise des structures'],
        ['fin', 'Colonisation totale'],
        ['horloge', 'Le monde vit sans toi'],
      ],
    },
    {
      id: 'carte',
      nom: 'La carte et ses dangers',
      articles: [
        ['coordonnees', 'Coordonnées'],
        ['vue', 'Portée de vue'],
        ['saisons', 'Saisons et marées'],
        ['trajets', 'Trajets recalculés'],
        ['barrages', 'Barrages'],
        ['foret', 'Forêt dense'],
        ['dangers', 'Dangers'],
        ['meteo', 'Météo au combat'],
        ['vers', 'Vers des sables'],
        ['spots', 'Événements à ramasser'],
        ['butins', 'Butins'],
      ],
    },
    {
      id: 'objets',
      nom: 'Objets',
      articles: [
        ['objets', 'Tous les objets'],
      ],
    },
    {
      id: 'technique',
      nom: 'Technique',
      articles: [
        ['variables', 'Variables du serveur'],
        ['refus', 'Codes de refus'],
        ['table-butins', 'Table des butins'],
        ['valeurs', 'Toutes les valeurs'],
      ],
    },
  ];
  /** D1872 : la table des butins : pour tous, puis ce que chaque ligue trouve en plus. */
  const GROUPES_BUTINS: [Ligue | null, string][] = [
    [null, 'Tous les colons'],
    ...(['raider', 'trader', 'worker', 'support', 'logistic'] as Ligue[]).map((l): [Ligue, string] => [l, `Ligue ${textes.jeu.ligues.liste[l].nom}`]),
  ];
  const enListe = (o: Partial<Record<string, number>>): string =>
    contenuCargo(Object.entries(o).map(([objet, q]) => ({ objet, quantite: q ?? 0 })), true) || '—';
  let chapitre = $state(CHAPITRES[0].id);
  let corps = $state<HTMLElement>();
  let trouves = $state<string[]>([]);
  const montre = (id: string) => cherche !== '' || chapitre === id;
  async function ouvrir(id: string, article?: string) {
    filtre = '';
    chapitre = id;
    await tick();
    (article ? document.getElementById(`wiki-${article}`) : corps)?.scrollIntoView({ block: 'start' });
  }
  // La recherche ne garde que les articles qui contiennent le texte (leurs tableaux se filtrent ligne par ligne).
  $effect(() => {
    const texte = cherche;
    void chapitre;
    if (!corps) return;
    const gardes: string[] = [];
    for (const article of corps.querySelectorAll('article')) {
      const dedans = texte === '' || (article.textContent ?? '').toLowerCase().includes(texte);
      article.hidden = !dedans;
      if (dedans) gardes.push(article.id.slice(5));
    }
    for (const section of corps.querySelectorAll<HTMLElement>('.chapitre')) {
      section.hidden = texte !== '' && !section.querySelector('article:not([hidden])');
    }
    trouves = texte === '' ? [] : gardes;
  });

  // --- Les fiches lues dans les textes du jeu -----------------------------------------------------
  const fichesLigues: Record<string, { nom: string }> = textes.jeu.ligues.liste;
  const fichesLois: Record<string, { titre: string; texte: string }> = textes.jeu.parlement.lois;
  const fichesChantiers: Record<string, { nom: string; texte: string }> = textes.jeu.chantiers_planetaires.fiches;
  const dangers: Record<string, { nom: string; famille: string; effet: string }> = textes.jeu.planete.dangers;
  function optionLoi(id: string, options: number[], i: number): string {
    const v = options[i];
    const p = textes.jeu.parlement;
    const nommee = (p.valeurs as Record<string, Record<string, string>>)[id]?.[String(v)];
    if (nommee) return nommee;
    if (id === 'traders_etrangers') return v ? p.ouvertes : p.fermees;
    if (id === 'prime_support') return v ? `${nombre(v)} TX` : p.sans_prime;
    if (id === 'aide_nouveaux') return `${nombre(v)} points`;
    return `${nombre(id === 'taxe_superviseurs' ? v / 10 : v, 1)} %`;
  }
  /** Les réglages du serveur (`config.rs`) : jamais leurs valeurs, seulement leur rôle. */
  const VARIABLES: [string, string, string][] = [
    ['ENVIRONNEMENT', 'local, test ou prod : la production ferme tous les outils d’essai.', 'obligatoire'],
    ['DATABASE_URL', 'La base de données.', 'obligatoire'],
    ['PUBLIC_URL', 'L’adresse du site ; en https en production.', 'obligatoire'],
    ['BREVO_API_KEY', 'L’envoi des mails ; absente, ils s’écrivent dans le journal du serveur.', 'obligatoire'],
    ['MAIL_EXPEDITEUR', 'L’adresse d’expédition des mails, validée dans Brevo.', 'obligatoire'],
    ['MAIL_EXPEDITEUR_NOM', 'Le nom affiché de l’expéditeur.', 'oui'],
    ['CODE_INVITATION', 'Le code demandé à l’inscription ; absent, l’inscription est libre.', 'oui'],
    ['COMPTES_ADMIN', 'Les comptes d’administration : ce wiki, le camp de marché noir, les couvées, le panneau d’essai.', 'ignorée'],
    ['COMPTES_TEMPS', 'Les comptes qui règlent la vitesse du temps de leur base.', 'ignorée'],
    ['COMPTES_GOUVERNEMENT', 'Les comptes qui mènent le Gouvernement (adresse, ou adresse:planète).', 'oui'],
    ['RAPPORTS_CLE', 'La clé des rapports des deux camps, pour un stratège à côté du jeu.', 'oui'],
    ['ANIMATION_CLE', 'La clé de l’équipe d’animation : elle décerne des hauts faits.', 'oui'],
    ['HORLOGE_PLANETES_S', 'Toutes les combien de secondes les planètes avancent sans joueur (600 par défaut, 0 l’arrête).', 'oui'],
    ['REPERAGE_PCT', 'La chance qu’un Superviseur repère un pillard, pour les essais.', 'ignorée'],
    ['TIKI_TOUJOURS_OUVERT', 'Le Tiki Bar ouvert à toute heure, pour les essais.', 'ignorée'],
    ['CARTES_DOSSIER', 'Le dossier des cartes en haute définition.', 'oui'],
    ['CARTES_SOUS_DOSSIER', 'Le sous-dossier des rendus de chaque planète (k421 par défaut).', 'oui'],
    ['CARTES_ADRESSE', 'L’adresse des cartes hébergées ailleurs ; elle passe avant le dossier.', 'oui'],
  ];
  // --- Toutes les valeurs du catalogue ------------------------------------------------------------
  const VALEURS_MAX = 200;
  const valeurs = $derived.by(() => {
    const trouvees: [string, string][] = [];
    if (cherche.length < 2) return trouvees;
    const lire = (v: unknown, chemin: string): void => {
      if (trouvees.length >= VALEURS_MAX) return;
      if (v !== null && typeof v === 'object') for (const [k, x] of Object.entries(v)) lire(x, chemin ? `${chemin}.${k}` : k);
      else if (`${chemin} ${v}`.toLowerCase().includes(cherche)) trouvees.push([chemin, String(v)]);
    };
    lire(c, '');
    return trouvees;
  });
</script>

{#snippet sommaire()}
  {#each CHAPITRES as ch (ch.id)}
    <button class="chap" class:ici={cherche === '' && chapitre === ch.id} onclick={() => void ouvrir(ch.id)}>{ch.nom}</button>
    {#if cherche !== '' || chapitre === ch.id}
      <ul>
        {#each ch.articles.filter(([id]) => cherche === '' || trouves.includes(id)) as [id, titre] (id)}
          <li><button onclick={() => (cherche === '' ? void ouvrir(ch.id, id) : document.getElementById(`wiki-${id}`)?.scrollIntoView({ block: 'start' }))}>{titre}</button></li>
        {/each}
      </ul>
    {/if}
  {/each}
{/snippet}

<section class="wiki">
  <header class="entete">
    <p class="lab">{t.admin}</p>
    <h2>{t.titre}</h2>
    <p class="note">{t.sous_titre}</p>
  </header>

  {#if !permis}
    <p class="note">{t.admin}</p>
  {:else}
    {#snippet recettesAtelier(recettes: RecetteFaconneuse[])}
  {#each [...new Set(recettes.map((r) => r.rayon ?? 'divers'))] as rayon (rayon)}
    <table>
      <thead><tr><th></th><th>{(textes.jeu.atelier.rayons as Record<string, string>)[rayon] ?? rayon}</th><th>Matières</th><th>Durée</th><th>Niveau</th><th>Rachat</th></tr></thead>
      <tbody>
        {#each recettes.filter((r) => (r.rayon ?? 'divers') === rayon) as r (r.id)}
          {@const rachat = Math.max(0, ...c.metropole.article.filter((a) => a.objet === r.sortie).map((a) => a.vente ?? 0))}
          <tr>{@render vignette(photoObjet(r.sortie))}<td>{r.quantite > 1 ? `${nombre(r.quantite)} × ` : ''}{nomObjet(r.sortie)}</td><td class="petit">{r.entrees.map((e) => `${nombre(e.quantite)} ${nomObjet(e.objet).toLowerCase()}`).join(' + ')}</td><td>{nombre(r.duree ?? 1, 1)}</td><td>{r.niveau ?? '—'}</td><td>{rachat > 0 ? `${nombre(rachat * r.quantite)} TX` : '—'}</td></tr>
        {/each}
      </tbody>
    </table>
  {/each}
{/snippet}

{#snippet vignette(src: string | undefined)}
      <td class="vig">{#if src}<img {src} alt="" loading="lazy" />{/if}</td>
    {/snippet}

    <div class="deux">
      <aside class="outils">
        <input type="search" placeholder={t.chercher} aria-label={t.chercher} bind:value={filtre} />
        {#if cherche !== ''}<p class="note">{remplir(t.trouves, { n: trouves.length })}</p>{/if}
        <nav aria-label={t.sommaire} class:cherche={cherche !== ''}>{@render sommaire()}</nav>
      </aside>
      <div class="corps" bind:this={corps}>
      {#if montre('reperes')}
        <section class="chapitre" id="wiki-chapitre-reperes">
        <h3>Repères</h3>
        <article id="wiki-schema">
          <h4>Un même schéma par race<small>D973 · D991 · D994</small></h4>
          <p>Il y a huit familles de bâtiments : <b>Bâtiments-Colonie</b> (la base d’un colon), <b>Bâtiments-Véhicule</b> (ce qui compose un véhicule posé sur son châssis : Navigation, Quai, Générateur, Propulseur…), <b>Bâtiments-Bastion</b>, <b>Bâtiments-Superviseur</b>, <b>Bâtiments-Métropole</b>, <b>Bâtiments-Capitale</b>, <b>Bâtiments-Couvée</b> et <b>Bâtiments-Marché noir</b>. Tous les bâtiments d’une même race suivent <b>le même schéma</b> : seul le nom change d’une famille à l’autre.</p>
          <p>L’Entrepôt d’une colonie, l’Entrepôt d’un bastion, la Soute d’un véhicule, la Réserve d’une Métropole et le Stockage de la Capitale sont le même bâtiment ; une tourelle va aussi bien dans le Périmètre d’une colonie, le Périmètre d’un bastion ou le Poste de combat d’un véhicule.</p>
          <p>Les <b>objets</b> s’utilisent dans le bâtiment qui les accepte : sauf rare exception, un androïde ne s’active que dans un poste de commande (le Commandement d’une colonie ou d’un bastion, la Navigation d’un véhicule). Les <b>modules</b> sont des objets qui ajoutent une fonction à un bâtiment. Les autres races (l’Essaim, plus tard d’autres) peuvent fonctionner autrement : la couvée a son propre schéma (dernière colonne).</p>
          <table>
            <thead>
              <tr><th>Rôle</th><th>Colonie</th><th>Véhicule</th><th>Bastion</th><th>Superviseur</th><th>Métropole</th><th>Capitale</th><th>Couvée (Essaim)</th></tr>
            </thead>
            <tbody>
              <tr><td>Commandement (CPU, opérateurs, androïdes)</td><td>Commandement</td><td>Navigation</td><td>Commandement</td><td>—</td><td>Commandement</td><td>Commandement</td><td>—</td></tr>
              <tr><td>Énergie</td><td>Centrale</td><td>Générateur</td><td>Relais énergétique</td><td>—</td><td>—</td><td>Réacteur Elec</td><td>Extracteur (biomasse)</td></tr>
              <tr><td>Stockage</td><td>Entrepôt</td><td>Stockage</td><td>Entrepôt</td><td>Entrepôt (lots)</td><td>Entrepôt</td><td>Entrepôt</td><td>—</td></tr>
              <tr><td>Défense (tourelles)</td><td>Périmètre</td><td>Poste de combat</td><td>Périmètre</td><td>Périmètre</td><td>Périmètre</td><td>Périmètre</td><td>Frontière (Aiguillons, Sporuleurs)</td></tr>
              <tr><td>Extraction (robots)</td><td>Excavation</td><td>—</td><td>—</td><td>—</td><td>—</td><td>—</td><td>Couveuse (reines)</td></tr>
              <tr><td>Fabrication</td><td>Raffinerie, Fonderie, Façonneuse, Assembleuse, Constructeur, Fusionneur, Cuisine</td><td>—</td><td>—</td><td>—</td><td>—</td><td>Usines</td><td>Bassin génétique</td></tr>
              <tr><td>Véhicules, départ</td><td>Spatioport, Gare (kit)</td><td>Moteur ou Propulseur</td><td>—</td><td>Gare de transit (trains)</td><td>Quai des cargos</td><td>—</td><td>Essaimoir (hordes)</td></tr>
              <tr><td>Personnel</td><td>Caserne (kit)</td><td>—</td><td>Caserne</td><td>—</td><td>Caserne</td><td>Caserne</td><td>—</td></tr>
              <tr><td>Détection</td><td>Commandement, Radar (kit)</td><td>Atelier (Radar)</td><td>—</td><td>Périmètre (Radar)</td><td>Périmètre</td><td>Périmètre</td><td>—</td></tr>
              <tr><td>Réparation</td><td>Chantier</td><td>—</td><td>Chantier</td><td>Chantier</td><td>Chantier</td><td>Chantier</td><td>—</td></tr>
              <tr><td>Commerce, chargement</td><td>Quai</td><td>Quai</td><td>—</td><td>—</td><td>Quai des cargos</td><td>Chambre de Commerce</td><td>—</td></tr>
            </tbody>
          </table>
          <p>« — » : la famille n’a pas ce bâtiment. Les Bâtiments-Marché noir viendront avec le camp.</p>
          <p>Les châssis des colons s’appellent <b>Châssis-Véhicule-Terran</b> ; ceux de l’Essaim, <b>Châssis-Véhicule-Essaim</b>, sont ses unités (chapitre « L’Essaim »). <i>Prévu, pas encore codé</i> : l’Essaim joué par des humains, pour la guilde de l’animation.</p>
        </article>
        <article id="wiki-temps">
          <h4>Échelles et temps<small>D831</small></h4>
          <p>Une unité de carte (u) vaut {nombre(c.flottes.regles.km_par_u * 1000)} m. Une saison dure 7 jours réels et vaut 90 jours de jeu. Toutes les durées des données sont en secondes réelles. La marée fait un tour en 24 h. Les heures affichées ici sont des heures réelles, sauf mention contraire.</p>
        </article>
        <article id="wiki-generations">
          <h4>Générations et plans<small>D904 · D911 · D943 · D1149 · D1630</small></h4>
          <p>Les baies de calcul, les robots ROBX et les équipements de la Centrale (pompes, chaudières, turbines) vont de la Gen I à la Gen V. Le reste (androïdes, tourelles, reines de couvée…) s’arrête à la Gen II pendant le développement.</p>
          <table><thead><tr><th>Génération</th><th>Baie de calcul</th><th>ROBX</th><th>Ligne de la Centrale</th><th>Centrale</th><th>Constructeur</th></tr></thead><tbody>
            {#each ['I', 'II', 'III', 'IV', 'V'] as gen, i (gen)}
              {@const g = c.centrale.generation[i + 1]}
              <tr><td>Gen {gen}</td><td>{c.production.commandement.baie_cpu[i]} CPU</td><td>{nombre(c.production.foreuse.robx[i].kg_h)} kg/h · {nombre(c.production.foreuse.robx[i].gpu)} CPU · {nombre(c.production.foreuse.robx[i].mw)} MW</td><td>{nombre(Math.min(g.turbine_th, g.chaudiere_m3h * g.vapeur_par_m3) * g.mw_par_th, 1)} MW</td><td>niveau {g.niveau_requis}</td><td>{i === 0 ? '—' : i === 1 ? 'plan, à l’Assembleuse' : `niveau ${c.production.constructeur.recette.find((r) => r.id === `baie_${i + 1}`)?.niveau ?? 0}`}</td></tr>
            {/each}
          </tbody></table>
          <p><b>Gen III à V</b> : le Constructeur (ligue Worker) en monte une avec deux de la génération d’avant, des composants et des minerais rares (lithium, terres rares et uranium, puis or et platine, puis diamants). Les flottes en ramènent des cristaux, des météorites, des trésors et des camps ; Coop Minière en vend. Le Fusionneur s’en passe, mais demande {c.production.fusionneur.nombre} Gen I pour une Gen II, puis {c.production.fusionneur.nombre_ensuite} de la même génération pour la suivante. Les autres ligues achètent les Gen II et suivantes aux Workers, au Comptoir ; la Métropole vend la Gen I. <b>Gen II de secours</b> (D2045) : tant qu’aucun colon de la planète n’en propose une au Comptoir, la compagnie de sa Gen I la vend, à {nombre(c.metropole.regles.secours_x, 1)} fois sa valeur.</p>
          <p><b>Remplacer</b> : quand toutes les places sont prises, un ROBX ou une baie d’une meilleure génération prend celle du plus ancien, qui retourne à l’Entrepôt.</p>
          <p><b>Gen II</b> : chaque équipement qui a une Gen I et une Gen II a son plan, vendu en Métropole aux seuls Workers par la compagnie de sa Gen I ({c.production.assembleuse.plans.prix_pct} % du prix de la Gen I). Un plan est un consommable : à l’Assembleuse (ligue Worker), un plan, {c.production.assembleuse.plans.gen1} Gen I du même équipement, {c.production.assembleuse.plans.plaques} plaques et {c.production.assembleuse.plans.faisceaux} faisceau électrique donnent <b>une</b> Gen II.</p>
        </article>
        <article id="wiki-grades">
          <h4>Rang et grade<small>D687 · D750 · D751 · D878</small></h4>
          <p>Le niveau du joueur est son rang, gagné en accomplissant les chapitres du jeu ; la Chambre de Commerce affiche « Rang 25 requis ». « Recrue », « Major », « capitaine » sont des rangs.</p>
          <p><i>Pas encore dans le jeu</i> : le rang lui-même ; l’accès à la Chambre suit toujours le niveau du Commandement. En attendant, le grade <b>Major</b> (les abonnements et le drapeau ; il n’en faut plus pour raider) s’obtient dès la fin de la prise en main, avec {nombre(c.flottes.combat.raid.points_major)} points de classement.</p>
        </article>
        <article id="wiki-reputation">
          <h4>Réputation<small>D1174 · D1832</small></h4>
          <p>Chaque colon a des points de <b>réputation</b>, affichés dans son Dossier. Les tâches en rapportent : +{nombre(c.capitale.reputation.survivant)} par survivant ramené, +{nombre(c.capitale.reputation.feu)} par feu éteint, +{nombre(c.capitale.reputation.desinfection)} par structure désinfectée, +{nombre(c.capitale.reputation.interception)} par pillard arrêté, +{nombre(c.capitale.reputation.ravitaillement_par_t)} par tonne livrée à un bastion et +{nombre(c.capitale.reputation.soutien)} par combat d’une flotte en soutien d’un bastion ou d’une structure de l’État attaqués (contre un joueur : s’il repart avec des dégâts à réparer). Chaque inscription au casier en coûte : camp de marché noir −{nombre(c.capitale.reputation.pertes.camp ?? 0)}, contrebande −{nombre(c.capitale.reputation.pertes.contrebande ?? 0)}, déchets non justifiés −{nombre(c.capitale.reputation.pertes.dechets ?? 0)}, police −{nombre(c.capitale.reputation.pertes.police ?? 0)}. Elle ne descend pas sous {nombre(c.capitale.reputation.plancher)}. Effacer son casier ne la rend pas.</p>
        </article>
        <article id="wiki-hauts-faits">
          <h4>Badges (hauts faits)<small>D994 · D1129 · D1136 · D1740 · D1748 · D1749 · D1768 · D1779</small></h4>
          <p>Un badge s’obtient une fois ; un écran le présente, le Canal Radio l’annonce et le Dossier le montre, en tête. Ceux qui restent n’y sont plus listés. Le jeu en compte {c.capitale.haut_fait.length}. Un autre colon n’en voit que les six derniers, et rien d’un badge caché qu’il n’a pas lui-même.</p>
          <p><b>À paliers</b> (bronze, argent, or ; il compte une seule fois) : {c.capitale.haut_fait.filter((h) => h.seuils.length > 1).map((h) => `${nomHautFait(h.id)} (${h.seuils.map((s) => nombre(s)).join(', ')})`).join(', ')}.</p>
          <p><b>Du jeu</b> : {c.capitale.haut_fait.filter((h) => !h.equipe && !h.cache && h.seuils.length <= 1).map((h) => nomHautFait(h.id)).join(', ')}. Blabla à {nombre(c.capitale.badges.blabla_messages)} messages sur le Canal Radio, Anniversaire à {nombre(c.capitale.badges.anniversaire_j)} jours, Nocturne pour une action entre {c.capitale.badges.nocturne_de_h} h et {c.capitale.badges.nocturne_a_h} h, Général à {nombre(c.capitale.badges.general)} badges et cadeaux reçus, Galérien pour une flotte coincée par la marée depuis {duree(c.capitale.badges.galerien_s)} ou à sec, Prem’s au premier colon de la planète qui met en service un type de véhicule, Vintage pour un badge qui ne se décerne plus.</p>
          <p>Un badge gagné sur un geste ne tombe que si le jeu accepte ce geste, et jamais pendant la prise en main (sauf Mode d’emploi) ; Encore cinq minutes va de {c.capitale.badges.cinq_minutes_de_h} h à {c.capitale.badges.cinq_minutes_a_h} h, Cent jours compte {nombre(c.capitale.badges.cent_jours_j)} jours réels depuis l’inscription ; La photo récompense chaque jour les dix premiers de chaque classement, planète par planète ; Pile à l’heure ne compte pas une course pillée ; La place est prise suit la même photo, pour le premier ; les phrases du Canal Radio se lisent sans majuscules ni accents ; la pluie et le vent ne suffisent pas à Vous avez du feu ? ; Réponse courte demande que le raid de l’autre ait pris quelque chose ou fait tomber la colonie, moins de 24 h avant. Les dates et les heures sont celles de Paris.</p>
          <p><b>Cachés</b> : {c.capitale.haut_fait.filter((h) => h.cache).map((h) => nomHautFait(h.id)).join(', ')}. Grand air : {duree(c.capitale.badges.grand_air_s)} réelles sans jouer.</p>
          <p><b>De l’équipe d’animation</b>, donnés à la main ({c.capitale.haut_fait.filter((h) => h.equipe).length}) : {c.capitale.haut_fait.filter((h) => h.equipe).map((h) => nomHautFait(h.id)).join(', ')}. Le panneau d’essai (/admin, onglet Badges) donne et retire n’importe quel badge à un colon ; il n’existe pas en production.</p>
          <p>Au Tiki Bar, on offre {c.tiki.cadeau.map((x) => (textes.jeu.tiki_bar.cadeaux as Record<string, { nom: string }>)[x.id]?.nom ?? x.id).join(', ')}.</p>
        </article>
        <article id="wiki-choix">
          <h4>Choix de la prise en main<small>D1365, D1530, D1531, D2005, D2006</small></h4>
          <p>Le premier choix vient au troisième geste, dès que le courant revient : une salle à sauver sur trois, son contenu posé aussitôt (deux androïdes au Commandement, un générateur dans le Dôme, ou des matériaux à l’Entrepôt). Ensuite : une avance ou une plaque, le bâtiment à remettre à neuf, la charge de la Centrale, la prime du Fixer, et comment passer la horde. Aucune réponse n’est un piège : elles valent à peu près autant, mais servent une autre façon de jouer. L’Aide de camp s’en souvient.</p>
          <p><b>Fin de la prise en main</b> : le crédit pris, plus rien n’est débranché ; le Labo, toutes les enseignes de la Métropole et la surcadence de la Centrale s’ouvrent, et les cargos prennent leur vrai délai. <b>Passer la prise en main</b>, à n’importe quelle étape, laisse la même base que la finir : base réparée, robots à l’Excavation, un bâtiment au niveau 1, Centrale à {nombre(c.depart.arrivee.passee.charge_pct)} %, Fox remonté avec {nombre(c.depart.arrivee.passee.carburant_fox_kg)} kg de carburant, tourelles posées, {nombre(c.depart.arrivee.passee.tx)} TX de ventes et le crédit de départ. Seuls les cadeaux des choix manquent. Le Canal Radio s’ouvre avec le jeu libre. « N’éternuez pas » et « La mite » ne se gagnent pas avant ; les autres badges gagnés en route se montrent dès que le colon quitte le Résumé.</p>
        </article>
        {#if jeu.vue}
        <article id="wiki-carnet">
          <h4>Carnet de colonie<small>D1361 · D1362 · D1364 · D1520 · D1525 · D1588</small></h4>
          <p>Après la prise en main, trois voies au choix. Chaque but atteint vaut une aide au développement de la Capitale, versée une seule fois (sauf la toxine : rien n’est payé) ; le rang de la colonie monte tous les quatre buts ({textes.jeu.carnet.rangs.join(' › ')}). {#each voies(jeu.vue) as v (v.id)} <b>{textes.jeu.carnet.voies[v.id]}</b> : {v.buts.map((b) => `${b.nom.replace(/\.$/, '')}${aide(b) ? ` (${aide(b)})` : ''}`).join(' ; ')}.{' '} {/each} Trois trouvailles t’attendent autour de ta base, que toi seul vois pendant trois jours ; les courses de Preum’s partent de la Métropole et des Superviseurs les plus proches de chez toi.</p>
          <p><b>Quête de métier</b> (D2053) : dès l’entrée dans une ligue, trois étapes de plus dans le carnet, payées par le Trésor. {c.quetes.metier.map((m) => `${fichesLigues[m.ligue]?.nom ?? m.ligue} : ${m.etape.map((e) => `${texteMetier(m.ligue, e.id).replace(/\.$/, '')} (${nombre(e.tx)} TX)`).join(', ')}`).join(' ; ')}. Seul compte ce qui se fait pendant l’étape (les actions possédées et les commandes du jour comptent en l’état). Chaque métier ne se paie qu’une fois, même en changeant de ligue.</p>
          <p>Aucune horde ne vient à la sortie de la prise en main : le colon va réveiller la première lui-même (voir « Quête de la toxine »), ou il attend celle du jour.</p>
          <p>Au moins une horde par jour réel (voir « Hordes de l’Essaim ») : les premières sont plus petites, {pourcent(jeu.catalogue!.carnet.montee.part_debut * 100)} de leur taille normale, et elles y montent en {dureeJeuReel(jeu.catalogue!.carnet.montee.duree_s)}.</p>
        </article>
        {/if}
        <article id="wiki-transactions">
          <h4>Relevé des TX<small>D1768</small></h4>
          <p>Un clic sur les TX, en haut, ouvre les 60 derniers gains et dépenses, avec leur motif et le solde. Le moteur note l’écart du solde : rien ne manque ; deux mouvements semblables en moins d’une minute tiennent en une ligne. Le relevé commence à la première visite après la mise en ligne. Pendant la prise en main, les TX mènent encore à la Métropole.</p>
        </article>
        <article id="wiki-tchat">
          <h4>Signal du tchat<small>D1768</small></h4>
          <p>Chaque fréquence du Canal Radio garde ses dix derniers messages ; les plus anciens disparaissent au bout de 24 h.</p>
          <p>Un nouveau message du tchat (planète ou ligue) met un point rouge sur l’icône de l’onglet du navigateur, leur nombre devant son titre, et joue le son « message » au volume des effets, même si le jeu est dans un onglet caché. Ouvrir le Canal Radio vaut lecture. Le jeu relit le tchat toutes les 45 s (10 s canal ouvert).</p>
          <p><b>Messages privés</b> (D2051) : le bouton Écrire du dossier d’un colon, sur toutes les planètes ; ils se lisent dans l’onglet Privé et se signalent comme les autres. <b>Inviter un ami</b> (Réglages) donne un lien vers sa planète ; il ne rapporte rien.</p>
        </article>
        <article id="wiki-alertes">
          <h4>Alertes, dossier public et signalements<small>D1444 · D1740</small></h4>
          <p><b>Alertes jeu fermé</b> : réglées appareil par appareil, coupées au départ, à la déconnexion et pendant la prise en main. Seulement une attaque annoncée (une horde, ou un pillard repéré) et une flotte arrivée. L’envoi passe par le service du navigateur et ne porte aucun texte : l’appareil demande ensuite au serveur quoi dire. Sur iPhone, le jeu doit être ajouté à l’écran d’accueil.</p>
          <p><b>Dossier public</b> d’un colon : nom, grade, ligue, faits d’armes et six derniers badges ; rien d’autre ne sort du serveur.</p>
          <p><b>Signalement</b> d’un message : le serveur recopie lui-même le texte, et on ne signale que ce qu’on a pu lire. Gardé 90 jours.</p>
        </article>
        <article id="wiki-moderation">
          <h4>Modération<small>D2049 · D2055 · D2056</small></h4>
          <p>La page <b>/moderation</b> (menu du compte) est ouverte aux comptes de <code>COMPTES_MODERATION</code> et aux administrateurs. On y laisse ou on y retire un message signalé, on coupe la radio d’un colon, on suspend son compte, on change son pseudo. Chaque geste est inscrit. Radio coupée : le colon joue et lit, sans écrire. Compte suspendu : il ne se connecte plus jusqu’à la date.</p>
          <p><b>Comptes à surveiller</b> (D2055), sur 30 jours : même connexion internet ou même navigateur ; plus de 100 000 TX donnés sans contrepartie (dépôt, envoi, prix loin de la valeur) ; six raids sur le même colon. Rien n’est puni tout seul. « Rien à signaler » fait taire la paire 30 jours (une famille, une école). L’adresse n’est gardée que brouillée, 30 jours.</p>
          <p><b>Ouvrir sa partie</b> (D2056) : réservé aux comptes de <code>COMPTES_DEPANNAGE</code> et aux administrateurs. Une heure au plus, dans la partie du colon : ni son compte, ni son adresse, ni ses messages privés, ni rien qui touche un autre colon. Chaque ouverture est inscrite. On n’ouvre pas la partie d’un membre de l’équipe.</p>
        </article>
        <article id="wiki-saisons">
          <h4>Saisons de classement<small>D2053</small></h4>
          <p>Les classements des colons et des ligues se lisent <b>depuis toujours</b> ou sur la <b>saison</b> : quatre semaines, puis tout le monde repart de zéro. Les trois premiers de la saison passée restent affichés. Une saison ne donne aucun avantage en jeu.</p>
        </article>
        <article id="wiki-suppression">
          <h4>Suppression d’un compte<small>D1714</small></h4>
          <p>Dans les Réglages (dans le menu du compte pendant la prise en main), avec le mot de passe. Immédiate et définitive : le compte, la base, les messages du tchat, les votes et les classements s’effacent, un mail le confirme, l’adresse et le pseudo redeviennent libres. Le nom quitte aussi les nouvelles, les opérations de la semaine et l’historique des colis ; les journaux des autres colons le gardent dans leurs 50 derniers messages.</p>
          <p><b>Pour les autres colons</b> : une flotte partie raider la base est de retour à son escale, une flotte qui la couvrait, ou qui poursuivait son pillard ou l’une de ses attaques, est libre ; une salve tirée sur elle se perd. Un envoi de fret qui lui était adressé revient à son expéditeur ; un envoi déjà pris arrive. Ses convois arrivent aux bastions, ses attaques en route contre l’État s’annulent, les hordes en marche vers la base rentrent à leur couvée. Son emprunt est couvert par l’assurance au bout de {duree(c.metropole.peuplement.abandon_s)}.</p>
        </article>
        <article id="wiki-ordre">
          <h4>Voix de l’Ordre<small>D873 · D881</small></h4>
          <p>L’<b>Ordre des Bénédictrices</b>, les prêtresses des machines, appelle chaque machine par son « vrai nom » en -trice (la Centrale est la Génératrice, l’Excavation l’Excavatrice…). Pur décor, sans effet sur les règles ; les Bénédictrices parlent dans le journal quand une flotte tombe à 0 % ou qu’un bâtiment est pris par l’Essaim. Charte : docs/LANGUE-PREDACIENNE.md.</p>
        </article>
        </section>
      {/if}
      {#if montre('colonie')}
        <section class="chapitre" id="wiki-chapitre-colonie">
        <h3>La colonie</h3>
        <article id="wiki-batiments">
          <h4>Bâtiments-Colonie</h4>
          <table>
            <thead><tr><th></th><th>Bâtiment</th><th>Accueille</th><th>Rôle</th><th>MW (niv 0)</th><th>TX de base</th><th>Recharge</th><th>Stockage</th><th>Mise en place</th></tr></thead>
            <tbody>
              {#each c.batiments.batiment.filter((b) => garde(b.id, noms[b.id]?.nom, accueille[b.id])) as b (b.id)}
                <tr>
                  {@render vignette(BANNIERES[b.id as IdBatiment])}
                  <td>{noms[b.id]?.nom ?? b.id}<br /><span class="id">{b.id}</span></td><td>{accueille[b.id] ?? '—'}</td>
                  <td>{noms[b.id]?.role ?? b.role}{#if noms[b.id]?.ordre}<br /><span class="ordre">« {noms[b.id].ordre} »</span>{/if}</td><td>{nombre(b.c0_mw, 1)}</td><td>{nombre(b.base_tx)}</td>
                  <td>{nombre(b.recharge, 1)}</td><td>{b.stockage_kg > 0 ? `${nombre(b.stockage_kg)} kg` : '—'}</td><td>{miseEnPlace(b)}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        </article>
        <article id="wiki-ameliorations">
          <h4>Améliorations<small>D854 · D875 · D876 · D881 · D1143 · D1313 · D1328 · D1590 · D1625 · D1631</small></h4>
          <p>La base d’un colon. Chaque bâtiment accueille une sorte d’objets (colonne « Accueille »). Un bâtiment monte jusqu’au niveau {c.batiments.regles.niveau_max}. Coût d’amélioration : base_tx, puis + {nombre((c.batiments.regles.croissance_cout - 1) * 100)} % par niveau jusqu’au {c.batiments.regles.niveau_doux} et + {nombre((c.batiments.regles.croissance_cout_douce - 1) * 100)} % au-delà. Après chaque amélioration, le bâtiment attend avant la suivante, multipliée par sa « Recharge ». Le <b>Chantier</b> accélère toutes les améliorations : attente ÷ (1 + {nombre(c.batiments.regles.chantier_vitesse_par_niveau * 100)} % par niveau) (niveau 10 : 10 % plus vite).</p>
          <p><b>Ce qu’un niveau rapporte</b> : le débit d’une machine monte de son gain plein jusqu’au niveau {c.production.niveaux.plein_jusqu_au}, puis de {pourcent(c.production.niveaux.part_ensuite * 100)} de ce gain à chaque niveau. Les lignes de plus, tous les dix niveaux, multiplient déjà le tout : sans ce frein, une grande base s’envolait. Chaque niveau se sent encore, et l’écart entre les colonies reste raisonnable.</p>
          <p><b>Mettre les matériaux de côté</b> (fiche d’amélioration) : les ateliers et les améliorations se servent des mêmes lingots et des mêmes pièces. D’un clic, la base garde ceux du prochain niveau dès qu’ils arrivent à l’Entrepôt, avant tout atelier, et lance ce qui manque et qu’elle sait faire. Plusieurs bâtiments à la fois, servis dans l’ordre des demandes ; le Canal Radio prévient quand tout est réuni ; renoncer rend tout. Une pièce promise à un atelier et que la base ne sait pas encore refaire lui reste.</p>
          <p>CPU : 1 par tranche de {c.batiments.regles.cpu_tranche_niveaux} niveaux. Le CPU vient du Commandement : son module <b>Aide de camp</b> (l’assistante du joueur, {c.production.commandement.ia_cpu} CPU, sans prendre de place) ses opérateurs (humains, androïdes) et ses <b>baies de calcul</b> ({c.production.commandement.baie_cpu.map((n, i) => `Gen ${['I', 'II', 'III', 'IV', 'V'][i]} ${n} CPU`).join(', ')}, {nombre(c.production.commandement.baie_mw)} MW), qui se partagent les mêmes places. Le Commandement n’a pas de stockage : il a un emplacement pour ses modules et un pour ses opérateurs et ses baies. <b>Tous les robots posés tournent</b>, même sans assez de CPU : le dépassement use le Commandement, donc ralentit toute la colonie, jusqu’à ce que le joueur ajoute du CPU ou retire des robots. Rétrograder rend {pourcent(c.batiments.regles.part_retrogradation * 100)}.</p>
          <p>Le Spatioport <b>range des véhicules</b> : ceux d’une flotte n’y prennent pas de place, et les flottes en ont au plus autant qu’il a de places. À quai, un véhicule se range ou laisse sa place à un autre (fiche du véhicule rangé) ; ce que la flotte ne peut plus porter va à l’Entrepôt.</p>
          <p>Le <b>Spatioport</b> fait de même pour les améliorations des équipements des véhicules : recharge ÷ (1 + {nombre(c.batiments.regles.atelier_vitesse_par_niveau * 100)} % par niveau).</p>
          <p><b>Attente après chaque amélioration</b> (temps réel) : le niveau est gagné tout de suite, puis le bâtiment attend avant de pouvoir monter encore. Durées pour un bâtiment de recharge 1, sans Chantier ; avec un Chantier niveau 10, ÷ 1,1.</p>
          <div class="attentes">
            {#each NIVEAUX as n (n)}
              <span><b>{n}</b> {duree(attente(n))}</span>
            {/each}
          </div>
          <p>Au-delà du niveau {NIVEAUX.length} : {duree(c.batiments.regles.recharge_au_dela_s)} de plus par niveau ; {duree(attente(50))} au niveau 50, {duree(attente(c.batiments.regles.niveau_max))} au niveau {c.batiments.regles.niveau_max}.</p>
          <p><b>Ce qu’un niveau apporte</b> : la page Niveau et la fiche du visiophone listent « Tu gagnes » (places, lignes, débit, stockage, PV de la base), puis le prochain niveau qui ouvre une place ou une ligne ; calculé par moteur/src/gains.rs. L’énergie annoncée compte les robots, tourelles et machines déjà en place. Le niveau gagné, une carte le redit avec le bâtiment ; les TX reçus s’affichent dans l’en-tête. Au téléphone, une vibration courte les accompagne (Réglages).</p>
          <p><b>Premiers niveaux</b> : à la sortie de la prise en main, on monte vite : le niveau 1 d’un bâtiment coûte {nombre((c.batiments.regles.remise_premiers_niveaux?.[0] ?? 1) * 100)} % de son prix, le niveau 2 {nombre((c.batiments.regles.remise_premiers_niveaux?.[1] ?? 1) * 100)} %, et ils ne demandent que des TX.</p>
          <p><b>Matériaux des niveaux</b> : {c.batiments.materiau.map((m) => `${nomObjet(m.objet).toLowerCase()} dès le niveau ${m.depuis_niveau}`).join(', ')}. Les lingots viennent de la Fonderie ; les plaques et le fil, des épaves, des trésors des tempêtes, des Workers (Façonneuse, Comptoir) ou de Bricolr, qui les vend cher : {c.metropole.article.filter((a) => a.compagnie === 'bricolr' && (a.objet === 'plaque' || a.objet === 'fil')).map((a) => `${nomObjet(a.objet).toLowerCase()} ${nombre(a.achat ?? 0)} TX`).join(', ')}.</p>
        </article>
        <article id="wiki-places">
          <h4>Places et changement de ligue<small>D855 · D1146 · D1197 · D1418</small></h4>
          <p>{c.batiments.regles.places_base} places au départ, une de plus tous les {c.batiments.regles.places_niveaux} niveaux du Commandement. Les bâtiments <b>préinstallés</b> y comptent et ne se désinstallent pas. Un élément de bâtiment à installer (kit, module du Chantier, baie, machine de ligne) <b>ne pèse rien</b>. La Fonderie, le Recycleur et la Bourse s’achètent <b>en kit</b> chez Agency, à la Métropole ; la Façonneuse, l’Assembleuse, le Constructeur et le Fusionneur sont des bâtiments de ligue (kit réservé aux Workers, provisoire).</p>
          <p><b>Changer de ligue</b> : après un avertissement à accepter, les bâtiments de l’ancienne ligue sont désactivés et disparaissent de la colonie ; tout ce qu’ils contiennent va à l’Entrepôt et leurs commandes s’arrêtent. Ils gardent leur niveau, rendent leur place et reviennent si le colon retourne dans leur ligue. Le kit arrive par cargo à l’Entrepôt ; un clic dessus l’installe s’il reste une place.</p>
          <p>Un bâtiment en kit se désinstalle au niveau 0, vide : son kit revient à l’Entrepôt. Les drones et leur tour sont retirés pour l’instant.</p>
        </article>
        <article id="wiki-etat">
          <h4>État des bâtiments et de la colonie<small>D1450 · D1569</small></h4>
          <p>Chaque bâtiment a sa <b>barre d’état</b>. Poussé au-delà de ses capacités, il perd {nombre(c.batiments.regles.surcharge_malus_pct)} % d’état par tranche de {pourcent(c.batiments.regles.surcharge_tranche * 100)} en trop : un <b>stockage</b> qui déborde (tous les bâtiments), une <b>Centrale</b> à qui la colonie demande plus de courant qu’elle n’en reçoit (le réseau de la Capitale compte), un <b>Commandement</b> qui n’a pas assez de CPU. L’état revient dès que la surcharge cesse. Une flotte <b>décharge toujours</b> à la base, même un Entrepôt plein : il passe en surcharge ; les achats et les livraisons, eux, attendent de la place.</p>
          <p>L’<b>état de la colonie</b> est la moyenne de ses bâtiments installés : Commandement × {nombre(c.batiments.regles.poids_commandement)}, défense × {nombre(c.batiments.regles.poids_defense)}, un bâtiment surchargé × {nombre(c.batiments.regles.poids_surcharge)}, les autres × 1 ; les dégâts de la colonie s’en retirent. Le <b>rendement</b> vaut cet état au carré : à 80 %, les machines ne font plus que 64 % de leur travail. Sous {nombre(c.batiments.regles.etat_min_ameliorations_pct)} %, plus d’amélioration. La base n’écrit « Ralentie par l’état de la base » que sous 90 % du rendement normal. Pendant la prise en main, ni le courant ni le CPU ne pèsent.</p>
        </article>
        <article id="wiki-reparation">
          <h4>Dégâts, réparation, désinfection<small>D879 · D880 · D1127 · D1558 · D2001 · D2016</small></h4>
          <p><b>Repair</b> facture {nombre(c.metropole.repair.tx_par_point, 2)} TX le point, arrondi au TX inférieur (le tutoriel laisse donc 1 TX après la réparation). Plus la base est grosse (la somme des niveaux de ses bâtiments), plus le point coûte et plus les travaux durent : au-delà du niveau {c.metropole.repair.niveaux_offerts}, +{nombre(c.metropole.repair.hausse_pct_par_niveau)} % par niveau sur le prix et sur la durée ({nombre(c.metropole.repair.s_par_point)} s par point pour une petite base, après le trajet de l’équipe).</p>
          <p>Sans personne, une fois la prise en main finie, la base se répare <b>toute seule</b> : {nombre(c.production.commandement.reparation_seule_pct_h)} points de dégâts par heure, soit une base à 100 % réparée en {nombre(100 / c.production.commandement.reparation_seule_pct_h, 1)} h. Chaque robot de l’équipe de maintenance en répare {nombre(c.production.commandement.maintenance_pct_h)} de plus par heure, et Repair répare tout d’un coup.</p>
          <p>Les <b>véhicules</b> arrêtés à la base et ceux du Spatioport se réparent à la même cadence, avec l’aide des mêmes ROBX ; pas les Marines, soignés par leurs rations.</p>
          <p><b>L’équipe de maintenance</b> a sa ligne au <b>Chantier</b>, à part de celles des équipements : jusqu’à {c.production.chantier.robots_base} ROBX, un de plus tous les {c.production.chantier.robots_tous_les} niveaux. Ils se mettent au travail seuls dès que la base est touchée.</p>
          <p><b>Désinfecter</b> : une horde qui fait tomber la base à 0 % infeste un de ses bâtiments (jamais le Commandement, la Centrale ni l’Entrepôt) ; la colonie, elle, ne passe jamais à l’Essaim. Le bâtiment infesté ne fonctionne plus ; il ne se reprend pas contre des TX : l’équipe de maintenance remet d’abord la base en état, puis le désinfecte, lentement : {nombre(c.production.commandement.purge_pct_h)} points par heure et par robot.</p>
        </article>
        <article id="wiki-kits">
          <h4>Caserne, Radar, Gare, Lance-missiles<small>D1333 · D1337 · D1338 · D1339 · D1403 · D1818</small></h4>
          <p>Quatre bâtiments de colonie en kit, vendus à la Métropole. La Caserne pour toutes les colonies : elle forme {nombre(c.batiments.regles.caserne_recrues_h * 24, 1)} recrues par jour (+ {nombre(c.batiments.regles.caserne_recrues_par_niveau * 100)} % par niveau), en garde {nombre(c.batiments.regles.caserne_recrues_max)} (+ {nombre(c.batiments.regles.caserne_recrues_max_par_niveau)} par niveau), et un Marine en prend {nombre(c.batiments.regles.caserne_recrues_par_unite)}, le Radar et la Gare aux seuls Logisticiens (la Gare : leur train et leurs commandes de fret, en cours ou à prendre, se gèrent depuis elle et seulement elle ; le Quai garde les envois de chacun), le Lance-missiles aux seuls Raiders.</p>
          <p>Le Radar élargit le rayon de vue de la base. Le Lance-missiles sert aux Raiders (longue distance) et aux Supports (courte distance) : article des ligues.</p>
        </article>
        <article id="wiki-dome">
          <h4>Bouclier du Dôme<small>D627 · D974 · D1120 · D1728 · D1879</small></h4>
          <p>La catégorie Bouclier du Périmètre ; elle ne prend pas de ligne (D1548). Ses {c.production.perimetre.dome_places} places (une de plus tous les {c.production.perimetre.dome_places_tous_les} niveaux du Périmètre) reçoivent des <b>générateurs de bouclier</b> (Defense Steel) ; chacun donne des PV au bouclier, une recharge par heure et une consommation : {c.production.perimetre.generateur.map((g) => `${nomObjet(g.id)} ${nombre(g.pv)} PV, +${nombre(g.recharge_pv_h, 1)} PV/h, ${nombre(g.mw)} MW, ${nombre(g.achat)} TX`).join(' · ')}. Allumé, le bouclier prend les dégâts d’une horde ou d’un raid avant la base (1 PV = 1 point de dégâts), tant qu’il a des PV. Il se recharge toujours, {nombre(c.production.perimetre.recharge_eteint, 1)} fois plus vite <b>éteint</b>. La base arrive avec un générateur Gen I dans le Dôme. Dans le replay d’un combat (D1445), il a sa propre barre et reçoit les
      coups en premier.</p>
          <p><b>La base et ses tourelles ne font qu’un</b> (D1454) : une seule santé. Chaque tourelle du Périmètre y ajoute {nombre(c.flottes.combat.defense.pv_tourelle)} (la colonie seule : 18 à 120 selon son niveau) et tire tant que la base tient ; l’ennemi ne vise plus les tourelles à part, seulement le bouclier, puis la base (et les gardes). <b>Flottes rentrées</b> (D1879) : les flottes du colon arrêtées à sa colonie tirent sur un pilleur, mais rien ne les touche, au sol ou en vol, bouclier levé ou tombé. Les flottes d’autres joueurs en couverture restent exposées, hors du bouclier (D1847). Dans le replay (D1455), chaque unité est montrée par un groupe (un Grouillant : huit) qui se vide à mesure qu’elle perd sa santé ; le calcul, lui, compte toujours une unité. Chaque tourelle y tire selon son type d’attaque (D1719, D1720) ; à court de munitions, elle se tait.</p>
        </article>
        <article id="wiki-contremesures">
          <h4>Système contre-mesure<small>D1817 à D1819</small></h4>
          <p>La catégorie du Périmètre qui arrête les missiles des Raiders ; sans ligne, comme le bouclier, et présentée comme lui. Son magasin, à part des munitions des tourelles, tient {c.production.perimetre.contremesures.places} missiles contre-mesure, un de plus tous les {c.production.perimetre.contremesures.places_tous_les} niveaux du Périmètre. Gen I et II, faites à l’Assembleuse. Il se ravitaille depuis l’Entrepôt, d’un bouton ou depuis la fiche de la contre-mesure.</p>
          <p>Armé (de base) et chargé, il consomme {nombre(c.production.perimetre.contremesures.mw)} MW et part de lui-même : <b>une contre-mesure par missile</b> qui arrive, sur le bouclier ou sur les flottes en renfort, la plus haute génération d’abord. Il répond aussi aux missiles que porte une flotte venue raider la colonie. Vide ou désarmé, tout passe. Un Périmètre pris par l’Essaim ne tire pas.</p>
          <table>
            <thead><tr><th>Contre-mesure</th>{#each c.flottes.combat.missiles.assaut as m, i (m)}<th>contre un missile Gen {['I', 'II', 'III', 'IV', 'V'][i]}</th>{/each}</tr></thead>
            <tbody>
              {#each c.flottes.combat.missiles.contremesures as cm, j (cm)}
                <tr><td>Gen {['I', 'II', 'III', 'IV', 'V'][j]}</td>{#each c.flottes.combat.missiles.assaut as m, i (m)}<td>{nombre(arret(c, j + 1, i + 1))} %</td>{/each}</tr>
              {/each}
            </tbody>
          </table>
          <p>Le journal du défenseur dit ce qui a été arrêté, et prévient quand le magasin est à sec. Le Raider voit d’avance si le système est armé, pas ce qu’il contient. Contre une horde, il ne sert pas : elle ne tire pas de missile. PROVISOIRE : chiffres dans <b>donnees/production.toml</b> ([perimetre.contremesures]) et <b>donnees/flottes.toml</b> ([combat.missiles]).</p>
        </article>
        <article id="wiki-contremesures-etat">
          <h4>Contre-mesures de l’État<small>D1820 · D1821</small></h4>
          <p>Un Raider peut tirer ses salves sur les structures de l’État d’une autre planète. Bastions, Superviseurs, Métropoles, Capitale et barrages peuvent recevoir des contre-mesures ; mines, raffineries, usines et habitations restent <b>sans protection</b>. D’où des cibles faciles et des cibles difficiles. Ce qu’un missile ôte à chacune, l’état sous lequel les missiles ne peuvent plus rien, et les contre-mesures qu’elle peut tenir :</p>
          <table>
            <thead><tr><th>Cible</th>{#each c.flottes.combat.missiles.assaut as m, i (m)}<th>Gen {['I', 'II', 'III', 'IV', 'V'][i]}</th>{/each}<th>Seuil</th><th>Places</th></tr></thead>
            <tbody>
              {#each c.flottes.combat.missiles.cibles as x (x.sorte)}
                <tr><td>{ciblesMissiles[x.sorte] ?? x.sorte}</td>{#each x.pct as p, i (i)}<td>−{nombre(p, 1)} %</td>{/each}<td>{nombre(x.plancher_pct)} %</td><td>{x.places || 'aucune'}</td></tr>
              {/each}
            </tbody>
          </table>
          <p>Sous le seuil, il faut y envoyer une flotte. Un barrage ne cède donc jamais aux missiles seuls.</p>
          <p><b>Les poser</b> : une flotte arrêtée devant la structure y laisse ses missiles contre-mesure, tout ce qui tient, la plus haute génération d’abord. Le Trésor de la planète paie {c.flottes.combat.missiles.prime_tx.map((p, i) => `${nombre(Number(p))} TX par Gen ${['I', 'II', 'III', 'IV', 'V'][i]}`).join(', ')}, dans la limite de sa caisse. Elles sont à l’État : personne ne les reprend. Une structure tombée, infestée ou prise par l’Essaim ne tire pas.</p>
          <p>Le système part de lui-même, contre une salve comme contre les missiles d’une flotte qui attaque. Le Raider voit d’avance l’état de la cible et si elle est armée, pas combien elle en a. NNN annonce chaque salve à la planète visée. PROVISOIRE : chiffres dans <b>donnees/flottes.toml</b> ([[combat.missiles.cibles]]).</p>
        </article>
        <article id="wiki-tranchees">
          <h4>Défense de la colonie<small>D2057 à D2061 · D2080 à D2094</small></h4>
          <p>Bouton du Périmètre, dans la barre d’onglets, dès la fin de la prise en main. Autour de la colonie : des tranchées, des pièges, des bunkers et de vrais véhicules. <b>Tout est réel</b> : les ROBX, les pièges et les plaques viennent de l’Entrepôt, les véhicules des flottes présentes, les tourelles et les munitions du Périmètre. Une horde comme une flotte ennemie passent par les tranchées ; seule l’attaque de la prise en main garde l’ancien combat.</p>
          <p><b>Lignes</b> : chaque ligne du Périmètre est une zone. La 1 est la colonie ; la 2 couvre les 2 premiers hexagones après la route et ses rampes ; la 3, les hexagones 3 à 6 ; la 4, les 7 à 10 ; quatre de plus à chaque ligne. Tourelles, pièges et bunkers ne se posent que dans une ligne ouverte, et une tourelle dehors demande une tranchée creusée avec un emplacement libre. Sur la colonie, qui domine le terrain, une tourelle porte 30 % plus loin. Creuser reste libre partout. Le bord des lignes ouvertes se dessine au sol dès qu’on tient un piège ou un bunker. Ce qui était déjà posé plus loin reste en place.</p>
          <p><b>Creuser</b> : trois tuiles tirées au sort ; les tuiles refusées ne reviennent pas aussitôt. Aucune tuile ne s’achète. Une tuile demande {nombre(c.tranchees.tuile_h)} h à un ROBX Gen I, moins aux suivants ; {c.tranchees.equipe} au plus sur la même, {c.tranchees.prevu_max} tuiles prévues d’avance. L’anneau et six amorces de tranchée sont offerts.</p>
          <p><b>Robx de la défense</b> (page Chantier) : {c.tranchees.robx_max} au plus, pris à l’Entrepôt et répartis entre trois métiers. <b>Creuser</b> ouvre les tuiles. <b>Monter et démonter</b> s’occupe des pièges, des bunkers et des tourelles ({nombre(c.tranchees.tourelle_h)} h à poser, {nombre(c.tranchees.demonte_h)} h à retirer, pour un ROBX Gen I ; une tourelle en chantier ne tire pas). <b>Fabriquer les pièges</b> est réservé à la ligue Worker : {c.tranchees.atelier_max} commandes au plus, {nombre(c.tranchees.fabrique_h)} fois la durée de la recette. Un métier sans travail aide les autres.</p>
          <p><b>Pièges</b> : {c.tranchees.piege.length} sortes, trois générations (coups ×1, ×1,5, ×2,2). Trouvés sur les épaves, achetés à la compagnie des tourelles, ou fabriqués au Chantier par un Worker. Ils se gardent à l’Entrepôt ou au Périmètre. {c.tranchees.monteurs} ROBX au plus posent chacun : {c.tranchees.pose_h.map((h) => nombre(h)).join(' / ')} h selon la génération. Une place prise se démonte d’abord ; seul le même piège, d’une génération supérieure, le remplace, et l’ancien sert jusqu’à la fin.</p>
          <p><b>Bunker</b> : {nombre(c.tranchees.bunker.pose)} plaques. Seules des escouades y tiennent. Il se couvre puis s’enterre ({c.tranchees.bunker.mieux.map((p) => nombre(p)).join(' puis ')} plaques, {c.tranchees.bunker.bras} ROBX, {nombre(c.tranchees.bunker.mieux_h)} h) : enterré, l’ennemi ne le vise plus. Il perd {nombre(c.tranchees.bunker.use_jour, 1)} point par jour ; une plaque en rend {nombre(c.tranchees.bunker.repare_par_objet)}.</p>
          <p><b>Véhicules</b> : chacun se poste sur une voie, sur l’anneau, ou reste sous le bouclier, où il ne craint rien tant que le bouclier tient. Posté, il s’abîme et peut tomber. À plus de 60 % de dégâts, il reste à l’abri ; 60 au plus au combat. Le Buggy tire en roulant, le Maraudeur laisse une flaque toxique, le Destroyer se met en siège sur une voie, le Réparateur soigne les véhicules et les bunkers proches, l’Éclaireur désigne l’ennemi, même de nuit.</p>
          <p><b>La horde</b> : sa taille suit le niveau de la base, plus sa défense. Repoussée, la suivante est {nombre((c.tranchees.horde.tenue_x - 1) * 100)} % plus grosse ; passée, {nombre((1 - c.tranchees.horde.passee_x) * 100)} % plus petite ; toujours entre {pourcent(c.tranchees.horde.moral[0] * 100)} et {pourcent(c.tranchees.horde.moral[1] * 100)} de sa taille. Sous le niveau de base {nombre(c.tranchees.horde.colosse_des)}, aucun colosse ; au-delà de {nombre(c.tranchees.horde.foule_max)} bêtes, elles sont plus dures au lieu d’être plus nombreuses. Mesuré du 5e au 30e jour sur des joueurs simulés : une base qui creuse et s’arme tient environ huit attaques sur dix, contre sept sans chantier, face à des hordes environ deux fois plus grosses. Une défaite coûte {nombre(c.flottes.combat.defense.degats_max_pct)} points de dégâts au plus. Le Lance-missiles ne tire pas sur elle.</p>
          <p><b>Raid d’un autre colon</b> : ses véhicules au sol prennent les tranchées, en deux colonnes à partir de {c.tranchees.raid.colonnes_des} ; les autres viennent par le ciel. Chacun garde sa vraie solidité et ses vraies armes. Ses missiles partent avant lui. Pillage, seuils et dégâts suivent les règles des raids.</p>
          <p><b>Terriers et mines</b> : chaque ligne de l’Excavation a sa mine dehors, la première à 2 ou 3 hexagones de la colonie, la suivante à 4 ou 5, puis deux de plus à chaque ligne. Un terrier de l’Essaim dort dans chacune. Le joueur le réveille quand il veut, vague après vague : {c.tranchees.terrier.vagues.map((n) => nombre(n)).join(', ')} vagues de la ligne 1 à la {c.tranchees.terrier.vagues.length}. Le premier ne lâche que {c.tranchees.terrier.premier.map((n) => nombre(n)).join(', ')} petites bêtes ; Cracheurs dès la ligne {c.tranchees.terrier.cracheurs_des}, ailés dès la {c.tranchees.terrier.ailes_des}, colosses dès la {c.tranchees.terrier.colosse_des}. Une vague qui passe coûte {nombre(c.tranchees.terrier.degats_max)} points de dégâts au plus, et se rejoue. Terrier vidé, il s’effondre et la mine s’ouvre : treuil, tas et ROBX au travail. Les terriers se vident dans l’ordre. Une base d’avant garde les mines où ses ROBX travaillaient. PROVISOIRE (Q-TD88).</p>
          <p><b>Par où ils attaquent</b> : par le côté d’où ils arrivent vraiment sur la carte, horde comme flotte. Une fois l’ennemi repéré, une flèche montre ce côté au bord du terrain, sans dire quelle entrée.</p>
          <p><b>3D ou 2D</b> : au choix, dans la barre du haut, ou pour tous les terrains dans Réglages (Automatique, 3D, Mobile). Mêmes gestes, mêmes règles. Un appareil qui peine passe seul en 2D ; le choix reste sur l’appareil. Au téléphone, un doigt déplace la vue, un appui montre la tuile, ✓ la valide.</p>
          <p><b>Le film</b> : l’attaque se revoit, en 3D ou en 2D, avec les vrais aménagements. Le serveur calcule, l’écran rejoue exactement la même bataille ; aucun ordre pendant le combat. PROVISOIRE : chiffres dans <b>donnees/tranchees.toml</b> (Q-TD74).</p>
        </article>
        <article id="wiki-lignes-perimetre">
          <h4>Lignes du Périmètre et modules de tir<small>D1548 · D1551 · D2080 · D2081 · D2083</small></h4>
          <p>Une ligne tient {c.production.perimetre.par_ligne} tourelles et un <b>module de tir</b>. Les places suivent le niveau : {c.production.perimetre.places_base} au départ, une de plus tous les {c.production.perimetre.places_tous_les} niveaux ; une ligne s’ouvre quand la précédente est pleine de places (niveaux 4, 16, 28 et 40). Chaque ligne est une zone autour de la colonie (article « Défense de la colonie »). La page a trois panneaux. <b>Tourelles</b> : le plan vu de haut et une rangée par ligne, en orange celle qui n’a pas de munitions. <b>Réserve</b> : les munitions face aux tourelles qui les tirent, celles qui ne servent à aucune, puis les pièges, tourelles et modules gardés ici. <b>Protection</b> : bouclier et contre-mesures, coupés chacun de son côté. Tout se pose depuis l’inventaire, où la fiche demande la ligne quand plusieurs ont de la place.</p>
          <p>Un module change le tir des tourelles de sa ligne à chaque combat de la base, horde ou raid : il se choisit une fois, pas avant une attaque. Il occupe {c.production.perimetre.module_cpu} CPU et s’achète chez Defense Steel. Il ne fait jamais tomber la base. PROVISOIRE : chiffres dans <b>donnees/production.toml</b> ([[perimetre.module]]).</p>
          <ul>
            {#each c.production.perimetre.module as m (m.id)}
              <li><b>{nomObjet(m.id)}</b> ({nombre(m.achat)} TX) : {effetModuleTir(c, m.id)}</li>
            {/each}
          </ul>
        </article>
        <article id="wiki-radar">
          <h4>Radar de la colonie<small>D851 · D936 · D1189 · D1794 · D2083</small></h4>
          <p>Il se pose au Commandement : une seule place. Un radar (Defense Steel) n’a pas de portée à lui : il multiplie la vue de ce qui le porte, colonie, véhicule, escouade ou plateforme. Au Commandement, la colonie repère alors sûrement les pillards qui passent, même hors de portée des Superviseurs : ils s’affichent sur la carte et peuvent être interceptés, comme ceux qu’une flotte voit passer. Il consomme tant que le Commandement est relié : {c.production.perimetre.radar.map((r) => `${nomObjet(r.id)} × ${nombre(r.vue_x, 1)}, ${nombre(r.mw)} MW, ${nombre(r.achat)} TX`).join(' · ')}. Les radars des Superviseurs, eux, montent par le projet que la Capitale propose aux colons de financer (chantier « Radars des Superviseurs »).</p>
        </article>
        <article id="wiki-modules">
          <h4>Modules<small>D943</small></h4>
          <p>Des objets qui ajoutent une fonction à un bâtiment (économiseur, refroidisseur, régulateur…), dans toutes les familles. Dans le jeu aujourd’hui : les outils de la Centrale et les modules de bâtiment ci-dessous ; sur les véhicules, le <b>Radar</b>.</p>
          <table>
            <thead><tr><th></th><th>Module</th><th>Sorte</th><th>Effet</th></tr></thead>
            <tbody>
              {#each c.objets.objet.filter((o) => (o.categorie === 'outil' || o.categorie === 'module') && garde(o.id, nomObjet(o.id))) as o (o.id)}
                <tr>{@render vignette(photoObjet(o.id))}<td>{nomObjet(o.id)}</td><td>{categories[o.categorie] ?? o.categorie}</td><td class="petit">{effets[o.id] ?? (usageObjet(c, o.id) || '—')}</td></tr>
              {/each}
            </tbody>
          </table>
          <p><b>Modules de ligne</b> : fabriqués par les Workers à la Façonneuse et revendus au Comptoir. Chacun occupe {c.production.modules_ligne.cpu} CPU. Le <b>module de vidage</b> se pose dans une ligne de l’Excavation : dès que son stockage atteint {c.production.modules_ligne.vidage_pct} %, il le vide dans l’Entrepôt (autant que l’Entrepôt en tient). Le <b>module de ravitaillement</b> se pose dans une ligne de la Centrale (encart « Ravitaillement » de l’étage des chaudières) : quand le combustible de la ligne (le premier de son ordre que l’Entrepôt a) passe sous son seuil (en % de la capacité de la Centrale, {c.production.modules_ligne.seuil_pct} % au départ), il remplit le stock de la Centrale depuis l’Entrepôt, jusqu’à pleine capacité ou d’une quantité fixe.</p>
          <p>Aucun n’est là au départ : le module de ravitaillement se trouve dans les camps de bandits ou s’achète au marché noir.</p>
        </article>
        <article id="wiki-cuve">
          <h4>Cuve de l’Entrepôt</h4>
          <p>À l'Entrepôt, les liquides vont dans la <b>Cuve</b> : {nombre(c.production.entrepot.cuve_kg)} kg au niveau 1, puis la même croissance que l'Entrepôt ; {c.production.entrepot.cuve_lignes} ligne (un liquide par ligne), une de plus tous les {c.production.entrepot.cuve_palier} niveaux, jusqu'à {c.production.entrepot.cuve_lignes_max}.</p>
          <p>Le carburant <b>acheté</b> (à l’Enseigne de LePlein, au Comptoir, par colis ou retiré en gare) arrive aussi à la Cuve, et la place de la Cuve est vérifiée à la commande ; le plein automatique de LePlein aussi : la Centrale, c’est toi qui la ravitailles ; le module de ravitaillement d’une ligne ne prend que les combustibles solides de l’Entrepôt (le carburant reste à la Cuve pour les véhicules).</p>
        </article>
        <article id="wiki-abandon">
          <h4>Colonies abandonnées<small>D1180 · D1188 · D1423</small></h4>
          <p>Une colonie n’est sur la planète qu’une fois la prise en main finie. Son colon n’a rien fait depuis {nombre(c.metropole.peuplement.abandon_s / 86400)} jours : elle est <b>abandonnée</b>. Elle ne se répare plus seule et son équipe de maintenance s’arrête ; la carte la signale. Un colon de la planète peut l’attaquer avec une flotte armée arrêtée dessus (le combat d’un raid, sans forces de sécurité) et piller son minerai ; à 0 %, elle est <b>détruite</b> : pillée, retirée de la planète, son emplacement libéré.</p>
          <p>Celui qui la détruit pille en plus ses <b>débris</b> ({Object.entries(c.metropole.peuplement.debris_par_niveau).map(([o, kg]) => `${nombre(kg)} kg de ${nomObjet(o).toLowerCase()}`).join(' et ')} par niveau de la base, dans la place qui reste en soute). Quand son colon revient, il <b>choisit</b> l’emplacement libre où la réinstaller, sur la carte de la planète ; elle y repart réparée, avec tout ce qu’elle avait, sauf ce qui a été pillé. D’ici là, elle ne fait rien.</p>
          <p><b>Place cédée</b> (D2036) : plus un emplacement libre sur la planète, et un colon arrive ou revient : la colonie sans action depuis le plus longtemps lui laisse le sien, prise en main finie ou non. Elle ne perd rien et se réinstalle au retour de son colon.</p>
        </article>
        <article id="wiki-vacances">
          <h4>Vacances<small>D2052</small></h4>
          <p><b>Vacances</b> (Réglages) : de {c.metropole.peuplement.vacances.jours_min} à {c.metropole.peuplement.vacances.jours_max} jours, une fois tous les {nombre(c.metropole.peuplement.vacances.entre_deux_s / 86400)} jours, toutes les flottes à la base. Ni raid, ni missile d’un autre joueur, ni abandon ; l’Essaim attaque toujours. Rien ne se commande avant de rentrer. Le délai d’abandon repart au retour.</p>
        </article>
        </section>
      {/if}
      {#if montre('production')}
        <section class="chapitre" id="wiki-chapitre-production">
        <h3>La production</h3>
        <article id="wiki-centrale">
          <h4>Centrale<small>D905 · D906 · D914 · D916 · D932 · D1524</small></h4>
          <p>Chaque ligne enchaîne trois étages : les <b>pompes</b> donnent l’eau (m³/h) ; les <b>chaudières</b> en chauffent au plus leur capacité (le surplus d’eau ne leur sert à rien), en brûlant du combustible pour chaque m³, et en font de la vapeur ({c.centrale.generation.map((g) => nombre(g.vapeur_par_m3, 1)).join(' / ')} t par m³) ; les <b>turbines</b> se partagent la vapeur <b>à parts égales</b>, chacune en prend au plus sa capacité (le reste est perdu) et en fait des MW.</p>
          <p>Exemple : une pompe donne 10 m³, la chaudière en fait 22 t de vapeur, la turbine en prend 20 ; deux turbines en recevraient 11 chacune. Une ligne d’une seule génération : {c.centrale.generation .flatMap((g, n) => (n === 0 ? [] : [g])) .map((g, n) => `${'Gen ' + ['I', 'II', 'III', 'IV', 'V'][n]} ${nombre(g.pompe_m3h)} m³ → ${nombre(g.chaudiere_m3h * g.vapeur_par_m3, 1)} t → ${nombre(Math.min(g.turbine_th, g.chaudiere_m3h * g.vapeur_par_m3) * g.mw_par_th, 1)} MW`) .join(', ')}.</p>
          <p>Générations autorisées selon le niveau de la Centrale : {c.centrale.generation.flatMap((g, n) => (n === 0 ? [] : [`Gen ${['I', 'II', 'III', 'IV', 'V'][n - 1]} niveau ${g.niveau_requis}`])).join(', ')}.</p>
          <p><b>Nappe phréatique</b> : chaque ligne choisit la sienne, et ses pompes n’en tirent pas plus que son débit : {(c.centrale.nappe ?? []).map((n) => `${({ surface: 'nappe de surface', a_50m: 'nappe à 50 m', a_500m: 'nappe à 500 m' } as Record<string, string>)[n.id] ?? n.id} ${nombre(n.debit_m3h)} m³/h${n.recherche ? ' (après la recherche)' : ''}`).join(', ')}. Un changement bloque le suivant pendant {dureeJeuReel(c.centrale.delai_nappe_s)}.</p>
          <p><b>Autonomie</b> : les heures avant qu’une chaudière s’arrête. Chaque combustible compte à son propre débit, l’un après l’autre (D1543).</p>
          <p><b>Combustible</b> : toutes les lignes brûlent le stockage de la Centrale ({nombre(c.centrale.stock_kg_par_niveau)} kg par niveau, une journée d’une ligne Gen. I à pleine charge), chacune dans son ordre de priorité. Il ne se remplit jamais seul : le joueur le charge, ou un module de ravitaillement. « À faire » prévient à moins de {AUTONOMIE_COURTE_H} h d’autonomie ; si l’Entrepôt n’a rien à charger, son bouton ouvre LePlein, où « Le plein » met au panier ce que la Centrale peut prendre (D1524).</p>
          <p><b>Abonnements</b> : la part d’eau et de gaz de la Régie se règle ligne par ligne. L’eau complète celle des pompes ; le gaz brûle avant le combustible chargé, sans chauffer plus d’eau ; l’électricité ajoute ses MW. Chaque changement est immédiat, puis bloqué pendant {dureeJeuReel(c.centrale.delai_abonnement_s)}.</p>
        </article>
        <article id="wiki-reseaux">
          <h4>Réseaux de la Capitale<small>D811 · D875 · D876 · D881 · D882 · D905 · D1130 · D1191 · D1419 · D1435</small></h4>
          <p>La Régie des réseaux branche la Centrale à l’électricité ({nombre(c.capitale.reseau.find((r) => r.id === 'electricite')?.mw ?? 0)} MW au plus), à l’eau ({nombre(c.capitale.reseau.find((r) => r.id === 'eau')?.m3h ?? 0)} m³/h, partagés entre les lignes qui l’utilisent) et au gaz de ville ({nombre(c.capitale.reseau.find((r) => r.id === 'gaz')?.kg_h ?? 0)} kg/h). Sans le réseau, la ligne revient d’elle-même au forage et au combustible chargé. Tarifs : {c.capitale.reseau.map((r) => `${taux(r.tx_unite)} TX le ${({ electricite: 'MWh', eau: 'm³', gaz: 'kg' } as Record<string, string>)[r.id] ?? r.id}`).join(', ')}, plus {nombre(c.capitale.regles_reseaux.taxe_pct)} % de taxe. On paie la <b>création</b> ({nombre(c.capitale.regles_reseaux.creation_jours, 1)} jour de consommation maximale), le <b>renouvellement</b> chaque semaine ({nombre(c.capitale.regles_reseaux.renouvellement_pct)} % de la création) et la <b>consommation</b> chaque jour : on avance le plus que la base peut tirer en une journée, et le lendemain le trop-perçu est déduit de la nouvelle avance.</p>
          <p>Sans de quoi payer l’avance, le réseau est coupé ; à la fin de l’abonnement, le trop-perçu est rendu.</p>
          <p><b>Grade</b> : les abonnements (Régie, LePlein, contrat de transport, lignes) ne se montrent et ne se prennent qu’au grade Major ({nombre(c.flottes.combat.raid.points_major)} points) ; la Régie, aussi dès que la Capitale annonce la fin de son aide. Ce qui court se renouvelle toujours. <b>LePlein</b> surveille la réserve (la Centrale et l’Entrepôt) et livre, comme tout achat, à l’Entrepôt ou à la Cuve : la Centrale se ravitaille par le joueur ou par le module de ravitaillement d’une ligne.</p>
          <p>Produire soi-même revient bien moins cher, mais il faut régler et ravitailler la Centrale. Quand la Capitale ne produit pas assez pour tout le monde, elle <b>déleste</b> : chaque abonné ne reçoit plus qu’une part de son réseau (et ne paie que ce qu’il consomme). Un <b>Blackout</b> fait tomber ses réseaux quelques heures (les abonnés restent servis) ; la météo l’annonce au Canal Radio la veille.</p>
          <p><b>Programme d’aide aux nouveaux colons</b> : dès la prise en main, la Centrale se branche sur l’électricité et l’eau de la Capitale, sans abonnement ni facture, jusqu’au palier de points voté au Parlement à chaque saison (500, 1 000, 1 500 = Major ou 3 000 points ; 1 500 tant que rien n’est voté). Le colon qui l’atteint est prévenu par le Canal radio ; {nombre(c.capitale.regles_reseaux.preavis_aide_s / 3600)} h plus tard, il paie sa consommation ou se débrouille seul, pour toujours.</p>
          <p><b>S’abonner</b> à la Régie fait aussi quitter le programme, tout de suite et pour toujours. La prise en main ne fait plus prendre d’abonnement : on apprend d’abord à faire tourner sa Centrale.</p>
        </article>
        <article id="wiki-excavation">
          <h4>Excavation<small>D279 · D282 · D887 · D988 · D993 · D994 · D1107 · D1332 · D1557 · D1586 · D1624 · D1880 · D2002 · D2087</small></h4>
          <img class="banniere" src={BANNIERES.foreuse} alt="" loading="lazy" />
          <p>Lignes : {c.production.foreuse.cases_base} au départ, une de plus tous les {c.production.foreuse.cases_tous_les} niveaux ; <b>un ROBX par ligne</b>. Une ligne ne marche qu’une fois sa mine libérée du terrier qui la tient, à la défense de la colonie (D2089). Entre deux lignes, chaque niveau du bâtiment donne +{pourcent(c.production.foreuse.robot_par_niveau * 100)} de débit à tous ses robots jusqu’au niveau {c.production.niveaux.plein_jusqu_au}, +{pourcent(c.production.foreuse.robot_par_niveau * c.production.niveaux.part_ensuite * 100)} ensuite. Chaque ligne puise dans le sous-sol (tout le monde l’a) ou dans un des deux gisements de la base, ceux de son emplacement : un de volume, un rare (une roche chacun, inépuisables ; ceux des voisins restent secrets ; aucun pour l’instant).</p>
          <p><b>La grande vis de forage</b> tourne en permanence, avec ou sans ROBX : {nombre(c.production.foreuse.vis_kg_h)} kg/h de roche brute au niveau 1, avec le même gain par niveau que les robots, en plus des plafonds. C’est elle qui consomme quand aucune ligne ne travaille. Stockage plein, elle s’arrête et l’en-tête du jeu le dit. Elle est dans la colonie et marche dès que l’Excavation repart : au tout début, c’est la seule source de minerai (D2090).</p>
          <p><b>Contrôle mécha</b> mène toujours aux commandes (D2011). Sans étage à creuser, c’est un entraînement : rien n’est remonté, rien n’est usé, rien n’est dépensé.</p>
          <p>La quantité d’une ligne ne dépend que de ses robots. Chaque roche donne 40 % de minerai exotique, la roche brute du sous-sol 70 %.</p>
          <p><b>Profondeur</b> : chaque ligne choisit dans ses Réglages sa source, puis sa profondeur parmi celles ouvertes (un seul délai de {dureeJeuReel(c.production.foreuse.delai_source_s)} pour les deux). Chaque profondeur a un plafond, partagé par les lignes qui creusent le même gisement (un ROBX Gen I tire {nombre(c.production.foreuse.robx[0].kg_h / c.production.foreuse.profondeur.kg_par_m3)} m³/h, soit {nombre(c.production.foreuse.profondeur.kg_par_m3, 1)} kg par m³) : sous-sol {c.production.foreuse.profondeur.sous_sol.map((n) => `à −${n.m} m ${nombre(n.plafond_m3h)} m³/h`).join(', ')} (la même roche brute à tous les étages, 1 m³/h par mètre ; chaque mine a les siens et se creuse à part : D2091) ; chaque gisement {c.production.foreuse.profondeur.gisement.map((n) => `${n.m === 0 ? 'en surface' : `à −${n.m} m`} ${nombre(n.plafond_m3h)} m³/h`).join(', ')}.</p>
          <p>Une <b>recherche</b> (choisie au <b>Labo</b>, qu’il faut monter au niveau 1 ; ses composants s’y réunissent ; ou à l’Entrepôt ; aussi depuis l’onglet Niveau de l’Excavation ou depuis la Centrale ; une à la fois) se réalise au <b>Chantier</b> : il y faut des robots ouvriers, ceux de l’inventaire (rendus à la fin) ou, s’il en manque, des ROBX Gen I achetés neufs à la Coop Minière en la lançant, qui restent ensuite à la colonie (D2022) ; elle dure moins quand le Chantier monte de niveau.</p>
          <p>Elle ouvre une profondeur de plus dans <b>une</b> mine (le même mécha sert dans toutes), et les nappes profondes des pompes. Pendant la prise en main, pas de plafond, et le sous-sol donne du {nomObjet(c.production.foreuse.objet).toLowerCase()}. Chaque robot posé tourne et occupe 1 CPU ; il ne compte pas dans le stockage. <b>Répartir les lignes</b> (onglet Étages de l’Excavation) place d’un clic chaque ligne du sous-sol là où il reste le plus à prendre sous les plafonds, au débit que donne le niveau du bâtiment.</p>
          <table>
            <thead><tr><th>Recherche</th><th>Prix</th><th>Robots</th><th>Durée</th><th>Composants</th></tr></thead>
            <tbody>
              {#each c.production.recherche as r (r.id)}
                <tr><td>{(textes.jeu.recherches.liste as Record<string, { nom: string }>)[r.id]?.nom ?? r.id}</td><td>{nombre(r.prix_tx)} TX</td><td>{r.robots}</td><td>{duree(r.duree_s)}</td><td>{(r.materiaux ?? []).map((m) => `${nombre(m.quantite)} ${nomObjet(m.objet)}`).join(', ') || '·'}</td></tr>
              {/each}
            </tbody>
          </table>
          <p>Tout ce que fore l’Excavation va dans <b>son stockage</b> ({nombre(c.batiments.batiment.find((b) => b.id === 'foreuse')?.stockage_kg ?? 0)} kg au niveau 0) : plein, elle s’arrête. Le joueur le vide régulièrement vers l’Entrepôt.</p>
          <table>
            <thead><tr><th></th><th>Robot</th><th>kg/h</th><th>MW</th></tr></thead>
            <tbody>
              {#each c.production.foreuse.robx as r, i (i)}
                <tr>{@render vignette(photoObjet(`robx_${i + 1}`))}<td>{nomObjet(`robx_${i + 1}`)}</td><td>{nombre(r.kg_h)}</td><td>{nombre(r.mw, 1)}</td></tr>
              {/each}
            </tbody>
          </table>
        </article>
        <article id="wiki-etages">
          <h4>Étages et mécha<small>D1640 à D1654</small></h4>
          <p>Chaque recherche de profondeur du sous-sol est un <b>chantier d’étage</b>. L’étage contient un nombre fixe de cubes, le même pour tous. À la fin du chantier, tout ce qui n’a pas été remonté est donné au colon, caisses comprises. Le chantier garde le prix et la durée de sa recherche : creuser ne l’écourte pas.</p>
          <table>
            <thead><tr><th>Étage</th><th>Cubes</th><th>{nomObjet('roche_brute')}</th><th>Minerais</th><th>Caisses</th></tr></thead>
            <tbody>
              {#each c.excavation.etage as e (e.m)}
                {@const m = Object.entries(e.minerais)}
                <tr><td>−{e.m} m</td><td>{nombre(e.cubes)}</td><td>{nombre((e.cubes - m.reduce((n, [, q]) => n + (q ?? 0), 0)) * e.kg_cube)} kg</td><td>{m.map(([o, q]) => `${nombre((q ?? 0) * (c.excavation.kg_minerai[o] ?? 0))} kg ${nomObjet(o)}`).join(', ')}</td><td>{e.caisses.map(nomMecha).join(', ')}</td></tr>
              {/each}
            </tbody>
          </table>
          <p><b>Mécha</b> : offert avec le premier chantier qui se creuse ({c.excavation.etage.filter((e) => e.creuse).map((e) => `−${e.m} m`).join(', ')}). Aux commandes, il remonte une partie du contenu avant la fin. Le total ne change pas : descendre donne de l’avance, jamais plus. La descente se joue en 3D ou en 2D, au choix, avec les mêmes règles et les mêmes gains ; un appareil lent ou sans carte graphique passe seul en 2D (D2087).</p>
          <p><b>Créatures</b> : elles dorment dans les cavernes et sortent des galeries ouvertes, seulement quand quelqu’un est aux commandes. Pousser vers une créature la mord à la foreuse, qu’elle marche, attende ou frappe ; une tourelle la tient à distance. Les petites ralentissent le mécha et reculent, la plus grosse l’arrête. Un sceau referme une galerie.</p>
          <p><b>Comptes tenus par le serveur</b> : il connaît chaque mine, ne paie un cube qu’une fois, et refuse une remontée plus lourde que la benne ({c.excavation.benne_par_place} cubes de roche par place de soute) ou plus rapide que la foreuse ({nombre(c.excavation.cubes_par_s, 1)} cubes/s au plus pour un forage de 1). Un cube refusé reste dû à la fin.</p>
          <p><b>Équipement</b> : quatre familles obligatoires (navigation, générateur, propulseur, foreuse), puis les emplacements au choix du châssis. Les équipements montent jusqu’au niveau {c.excavation.niveau_max} contre des TX et gardent leur niveau en réserve. Le générateur doit couvrir la somme des MW.</p>
          <p><b>D’où viennent les pièces</b> : les caisses des étages, la Coop Minière à la Métropole, ou le Constructeur d’un Worker, qui peut aussi les vendre. Elles arrivent à l’Entrepôt et se montent depuis leur fiche ou depuis l’onglet Étages. Un châssis prend la place de l’ancien, qui retourne à l’Entrepôt ; ce que le nouveau châssis ne porte pas passe en réserve.</p>
          <table>
            <thead><tr><th>Pièce du mécha</th><th>Ce qu’elle fait</th><th>Achat</th><th>Revente</th><th>Constructeur</th></tr></thead>
            <tbody>
              {#each c.objets.objet.filter((o) => o.id.startsWith(MECHA)) as o (o.id)}
                {@const a = c.metropole.article.find((x) => x.objet === o.id)}
                {@const r = c.production.constructeur.recette.find((x) => x.sortie === o.id)}
                <tr><td>{nomObjet(o.id)}</td><td>{phraseObjet(c.excavation, o.id)}</td><td>{a?.achat ? `${nombre(a.achat)} TX` : 'offert au départ'}</td><td>{vente(o.id, 'recyclage') ? `${nombre(vente(o.id, 'recyclage')!)} TX` : '—'}</td><td>{r ? `niveau ${r.niveau}` : '—'}</td></tr>
              {/each}
            </tbody>
          </table>
          <p><b>Dégâts</b> : de 0 à 100, réparés tout seuls en {duree(c.excavation.reparation_s)} au plus. À 100, le mécha est hors service jusqu’à la réparation complète, et sa charge reste dans l’étage. Une créature entrée par le sas pendant la descente coûte 1 % de dégâts à la colonie ; aucune attaque sans le joueur.</p>
          <p><b>Arrivée à l’Entrepôt</b> : les minerais entrent d’abord, puis la roche brute jusqu’à {pourcent(c.excavation.entrepot_part * 100)} de l’Entrepôt. Le reste attend au pied du monte-charge et entre dès qu’il y a de la place.</p>
        </article>
        <article id="wiki-roches">
          <h4>Roches brutes<small>D988 · D1107</small></h4>
          <p>En jeu libre, le sous-sol donne la <b>roche brute</b> de la planète, à toutes ses profondeurs.</p>
          <p>C’est la <b>seule roche</b> du jeu pour l’instant : les autres reviendront une à une, avec les gisements des bases. Les mines industrielles vendent de la roche brute, et les commandes de la Capitale ne demandent que l’exotique, le fer, le cuivre et le calcaire. Valeur = ce que rapporte 1 kg raffiné, au prix de Sellr.</p>
          <table>
            <thead><tr><th></th><th>Code</th><th>Roche</th><th>Part du sous-sol</th><th>Sorties</th><th>Pertes</th><th>Valeur raffinée</th><th>Rachat brut</th><th>Équilibre</th></tr></thead>
            <tbody>
              {#each c.roches.roche.filter((r) => garde(r.code, r.id, nomObjet(r.id), ...r.sortie.map((p) => nomObjet(p.objet)))) as r (r.id)}
                {@const ratio = rapport(r)}
                {@const pertes = 1 - r.sortie.reduce((s, p) => s + p.part, 0)}
                <tr>
                  {@render vignette(photoObjet(r.id))}
                  <td class="id">{r.code}</td><td>{nomObjet(r.id)}</td>
                  <td>{pourcent((r.sous_sol / totalSousSol) * 100)}</td>
                  <td class="petit">{r.sortie.map((p) => `${nomObjet(p.objet)} ${pourcent(p.part * 100)}`).join(' · ')}</td>
                  <td>{pourcent(pertes * 100)}</td>
                  <td>{nombre(valeur(r), 2)} TX/kg</td>
                  <td>{vente(r.id) !== undefined ? `${nombre(vente(r.id) ?? 0, 2)} TX/kg` : '—'}</td>
                  <td class:wa={ratio !== null && (ratio < 0.8 || ratio > 1.15)}>{ratio === null ? 'simple' : `× ${nombre(ratio, 2)}`}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        </article>
        <article id="wiki-raffinerie">
          <h4>Raffinerie<small>D1100 · D1153 · D1197 · D1522 · D1612</small></h4>
          <img class="banniere" src={BANNIERES.raffinerie} alt="" loading="lazy" />
          <p><b>Entrée et Sortie</b> : les bâtiments qui transforment (Raffinerie, Façonneuse, Assembleuse, Constructeur, Chantier, Fusionneur, Recycleur) ont deux stockages de même capacité. L’Entrée se ravitaille depuis l’Entrepôt, la Sortie se vide vers lui ; Sortie pleine, la Raffinerie s’arrête. L’Assembleuse, le Constructeur et le Chantier ne prennent que les matières du plan lancé.</p>
          <p>Raffinerie : {nombre(c.production.raffinerie.base_kg_h)} kg/h par ligne au niveau 1, +{pourcent(c.production.raffinerie.par_niveau * 100)} par niveau ; une ligne de plus tous les {c.production.raffinerie.lignes_tous_les} niveaux. Chaque ligne traite une roche brute chargée ou le minerai brut chargé (une roche se traite à {pourcent(c.production.raffinerie.part_roches * 100)} du débit, bien plus lentement ; {c.production.raffinerie.sortie.map((p) => `${nomObjet(p.objet)} ${pourcent(p.part * 100)}`).join(', ')}). Elle traite aussi {(c.production.raffinerie.matiere ?? []).map((m) => `le ${nomObjet(m.entree).toLowerCase()} (${m.sortie.map((p) => `${nomObjet(p.objet)} ${pourcent(p.part * 100)}`).join(', ')})`).join(' ; ')} : c’est ainsi qu’on fabrique le carburant. Les minerais qui en sortent restent dans son stockage : on les vide vers l’Entrepôt. Les roches chargées forment une file, qu’on réordonne. Un <b>{nomObjet(c.production.file_ateliers.bras)}</b> posé ici recharge toute la roche de l’Entrepôt quand la file est finie, et range les minerais.</p>
          <p>À l’arrêt avec au moins une heure de roche en attente, elle apparaît dans « À faire » ; un clic y envoie la roche de l’Entrepôt et celle de l’Excavation (D1522).</p>
        </article>
        <article id="wiki-fonderie">
          <h4>Fonderie<small>D1148 · D1153 · D1176 · D1609 · D1610 · D2003 · D2079</small></h4>
          <p>Elle fond {nombre(c.production.fonderie.base_kg_h)} kg de minerai par heure (+{nombre(c.production.fonderie.par_niveau * 100)} % par niveau) sur chacune de ses lignes (une de plus tous les {c.production.fonderie.lignes_tous_les} niveaux), pris directement à l’Entrepôt ; ses coulées et ses déchets miniers y vont. Une coulée (un lingot) fait {c.faconneuse_lignes.cubes_coulee} cubes, soit {c.faconneuse_lignes.cubes_coulee} kg de métal : elle prend {nombre(c.production.fonderie.minerai_par_lingot)} kg de minerai et laisse {nombre(c.production.fonderie.dechets_par_lingot, 1)} kg de déchets. Recettes : {c.production.fonderie.recette.filter((r) => !r.moule).map((r) => `${nombre(r.kg ?? c.production.fonderie.minerai_par_lingot)} kg ${nomObjet(r.entree).toLowerCase()} → ${nomObjet(r.sortie)}`).join(' · ')}.</p>
          <p><b>Alliage</b> : le minerai propre à la planète, le plus abondant de la roche, donne le lingot d’alliage. La Façonneuse en fait les pièces de structure ({c.faconneuse_lignes.piece.filter((p) => p.metaux.includes('alliage')).map((p) => p.nom.toLowerCase()).join(', ')}) aussi bien qu’en fer. <b>Refonte</b> (sans moule) : la ferraille et les débris de la Façonneuse redeviennent des lingots.</p>
          <p>Sa page tient en un panneau : le métal, la matière à fondre (minerai, ferraille ou débris), la forme (le lingot, ou {c.faconneuse_lignes.moule.filter((m) => m.id !== 'lingot').map((m) => m.nom.toLowerCase()).join(', ')} si le colon a le moule), la quantité, puis <b>Couler</b>. Dessous, ce que prend chaque ligne de la Façonneuse, avec un bouton qui remplit le panneau. Une ligne ne prend que les coulées du moule de sa dernière sauvegarde.</p>
          <p>Les coulées et les refontes passent par la même <b>file</b> que les autres ateliers, avec les mêmes réserves (voir l’Assembleuse).</p>
          <p>L’onglet <b>Moules</b> dit, pour chacun, s’il est à toi, les pièces qu’il sert sans perte et d’où il vient (Constructeur, épaves, marché noir, Moolé). Les moules y sont rangés : ils ne prennent ni place ni poids à l’Entrepôt (D2012).</p>
        </article>
        <article id="wiki-faconneuse">
          <h4>Façonneuse<small>D1124 · D1153 · D1183 · D1185 · D1610 · D1623</small></h4>
          <img class="banniere" src={BANNIERES.faconneuse} alt="" loading="lazy" />
          <p>Le colon monte lui-même chaque ligne, une à la construction puis une de plus tous les 10 niveaux (11 au plus). <b>Configurer la ligne</b> ouvre le montage : des machines posées sur un plateau, où passent des coulées de {c.faconneuse_lignes.cubes_coulee} cubes venues de la Fonderie (un lingot = une coulée). {c.faconneuse_lignes.machine.length} machines en familles à réglages : {[...new Set(c.faconneuse_lignes.machine.map((m) => m.famille))].join(', ')}. Le test passe {c.faconneuse_lignes.coulees_test} coulées ; <b>Sauvegarder</b> ne s'allume que si seule la pièce voulue arrive à la sortie et que rien ne reste bloqué, et le serveur rejoue le test.</p>
          <p>Ensuite, <b>Produire</b> : chaque lingot donne les pièces de la ligne, et ses cubes perdus deviennent des débris de métal, au poids, que la Fonderie refond. Le temps d'une pièce : sa base × (1 + cases / 100), et chaque niveau du bâtiment rend ses lignes {nombre(c.production.faconneuse.par_niveau * 100)} % plus rapides ; la ligne tire les MW de ses machines.</p>
          <p>Une machine posée sur une ligne ne sert pas aux autres. Pièces : {c.faconneuse_lignes.piece.map((p) => `${p.nom.toLowerCase()} (${p.base_s} s)`).join(', ')}. Le débutant a {Object.entries(c.faconneuse_lignes.stock.debutant ?? {}).map(([k, n]) => `${n} ${nomObjet('machine_' + k).toLowerCase()}`).join(', ')} et le moule lingot ; les autres machines et les moules se fabriquent (Assembleuse, Constructeur), se trouvent dans les épaves, les trésors et les camps, ou s’achètent.</p>
          <p><b>Le carnet de plans</b> : un montage réussi s’y garde, un par pièce (le dernier remplace l’ancien). Ensuite la pièce se commande comme à l’Assembleuse, dans chaque métal qu’elle accepte ; ses machines et son moule doivent toujours être au colon. Une pièce jamais montée montre les machines qu’elle demande et d’où elles viennent.</p>
          <p><b>Plusieurs lignes en même temps</b> : si une ligne tourne déjà, <b>Produire en même temps</b> lance la suivante avec sa propre commande. Chaque ligne qui produit, la première comprise, coûte selon sa configuration et pendant toute la fabrication : les MW de ses machines et 1 CPU par machine qui travaille (les tapis, ponts, tuyaux et la Poubelle ne comptent pas) ; sa durée suit ses coulées et la quantité demandée. La page montre l’avancement de chacune. Deux lignes qui demandent la même machine attendent leur tour si le colon n’en a pas assez.</p>
          <p>S'il manque du CPU, les lignes ralentissent ; les robots de l'Excavation tournent toujours, et le Commandement s'use.</p>
        </article>
        <article id="wiki-epreuves">
          <h4>Montages des Workers<small>D1525 · D1529 · D1549</small></h4>
          <p>Les épreuves de la ligue Worker, à l’EDG de la Capitale : celle de la semaine est l’une d’elles, les autres servent d’entraînement. {c.epreuves.epreuve.length} pièces à sortir avec des machines prêtées, sur un petit plateau. Rien n’est produit et rien n’est consommé. Les {c.epreuves.ouvertes} premières épreuves non réussies sont ouvertes.</p>
          <p>Le serveur rejoue le test de la Façonneuse ({c.faconneuse_lignes.coulees_test} coulées). Trois médailles par épreuve : <b>rapide</b> (cycles), <b>sans perte</b> (métal perdu) et <b>compacte</b> (cases). La meilleure valeur de chacune compte, tous montages confondus : elles se gagnent en plusieurs fois.</p>
          <p>Réussite : {nombre(c.epreuves.epreuve[0].tx)} à {nombre(Math.max(...c.epreuves.epreuve.map((e) => e.tx)))} TX ; médaille : {nombre(c.epreuves.medaille_tx)} TX ; chacune payée une seule fois, {nombre(c.epreuves.epreuve.reduce((n, e) => n + e.tx + 3 * c.epreuves.medaille_tx, 0))} TX en tout. Les <b>records du système</b> : par épreuve réussie, la meilleure valeur de chaque mesure parmi tous les colons de toutes les planètes, et qui la tient. Rien n’est payé pour un record. Toutes les médailles sont gagnables avec les machines prêtées (vérifié par les tests).</p>
          <table>
            <thead><tr><th>Pièce</th><th>Plateau</th><th>Cycles</th><th>Perte</th><th>Cases</th><th>TX</th></tr></thead>
            <tbody>
              {#each c.epreuves.epreuve as e (e.piece)}
                <tr><td>{c.faconneuse_lignes.piece.find((p) => p.id === e.piece)?.nom ?? e.piece}</td><td>{e.plateau[0]} × {e.plateau[1]}</td><td>{e.cycles}</td><td>{pourcent(e.perte * 100)}</td><td>{e.cases}</td><td>{nombre(e.tx)}</td></tr>
              {/each}
            </tbody>
          </table>
        </article>
        <article id="wiki-assembleuse">
          <h4>Assembleuse<small>D1149 · D1157 · D1602 · D1607 · D1611 · D1613 · D1614 · D1616 à D1622 · D1632 à D1634 · D1636 · D1764</small></h4>
          <p>Le troisième maillon de la chaîne. En kit chez Agency (ligue Worker), {nombre(c.batiments.batiment.find((b) => b.id === 'assembleuse')?.c0_mw ?? 0)} MW. Elle assemble les pièces de la Façonneuse en composants, munitions, modules et machines : {nombre(c.production.assembleuse.base_par_h)} assemblages par heure (+{nombre(c.production.assembleuse.par_niveau * 100)} % par niveau) sur chacune de ses lignes, une de plus tous les {c.production.assembleuse.lignes_tous_les} niveaux. Un assemblage long compte pour plusieurs.</p>
          <p><b>Programme des bras</b> : chaque produit (sauf le composite) peut avoir le sien, sur un plateau de {c.programmes.regles.largeur} × {c.programmes.regles.hauteur} cases. Le joueur pose des bras, des rails, des tapis et des outils ({c.programmes.outils.rail} rails, {c.programmes.outils.tapis} tapis, {c.programmes.outils.soudeuse} Soudeuses, {c.programmes.outils.visseuse} Visseuses, {c.programmes.outils.perceuse} Perceuses, {c.programmes.outils.remplisseuse} Remplisseuses), puis donne à chaque bras un ordre par pas : saisir, lâcher, allonger, raccourcir, avancer ou reculer sur le rail. La pièce de base passe d’outil en outil ; les autres s’y soudent ou s’y vissent ; la Remplisseuse verse les matières en vrac. {c.programmes.regles.bras} bras, un de plus au niveau {c.programmes.regles.bras_aux_niveaux.join(', ')} ; un tour a {c.programmes.regles.longueur_max} pas au plus, et un bras peut commencer quelques tours après les autres. Le programme est accepté quand il sort {c.programmes.regles.essai} objets conformes d’affilée ; le serveur le rejoue.</p>
          <p>Sans programme, c’est le montage d’usine, à un seul bras. Le temps d’un objet suit le nombre de pas par pièce, comparé à l’usine, sans descendre sous {nombre(c.programmes.regles.temps_min * 100)} % de son temps. Un montage à deux bras tout prêt se pose d’un clic ; faire mieux demande de le monter soi-même. Étoiles : {c.programmes.regles.etoiles.map((x) => `${nombre(x * 100)} %`).join(', ')} du temps d’usine ; elles donnent {c.programmes.regles.objets_en_plus_pct.map((x) => `${nombre(x)} %`).join(', ')} d’objets en plus avec les mêmes pièces. Au téléphone, le joueur regarde la ligne tourner et choisit entre l’usine, les deux bras et son programme fait sur PC.</p>
          <p><b>Un geste</b> : choisir le produit, le nombre, lancer. Les matières viennent de l’Entrepôt et ce qui restait dans l’atelier y retourne. Chaque matière manquante dit d’où elle vient et y mène.</p>
          <p><b>La commande en chaîne</b> : la fiche d’un produit montre ce qui reste à préparer dans chaque atelier, du minerai à la pièce ; <b>Tout lancer</b> passe toutes ces commandes d’un coup. Le compte tient de ce que la base a déjà et de ce qui est déjà commandé. Une matière que la base ne fabrique pas est signalée : les commandes partent et l’attendent. Une pièce de la Façonneuse jamais montée arrête la chaîne ; si une compagnie vend tout fait l’objet qui la contient, la chaîne propose de l’acheter.</p>
          <p><b>La file</b> (Fonderie, Façonneuse, Assembleuse, Constructeur, Chantier) : {c.production.file_ateliers.places} commandes peuvent attendre leur tour, une de plus tous les {c.production.file_ateliers.tous_les} niveaux ; une commande en chaîne y entre entière dès qu’il reste une place. Ce qu’on ajoute à la file compte ce que les commandes d’avant vont déjà prendre (D2079). Elles avancent même en l’absence du colon et se rechargent à l’Entrepôt : une commande plus grosse que l’Entrée va au bout. À court de matières, une commande laisse passer la première qui peut avancer, et reprend sa place dès que ses matières arrivent (à la Fonderie, où tout prend les mêmes minerais, elle repart en fin de file). Deux commandes du même produit n’en font qu’une. À la Façonneuse, chaque ligne libre prend la suivante tant que le CPU suffit. <b>Refaire</b> garde les trois dernières fabrications de l’atelier et les relance d’un clic, avec ce que la base a en stock (liste propre à chaque appareil). Quand des pièces promises à une commande partent ailleurs, une livraison les fait refaire toute seule ; après une vente ou un chantier, l’atelier les signale et un bouton les refait. À l’arrêt avec des commandes en file, l’atelier nomme les matières qu’il attend.</p>
          <p><b>Qui rachète quoi</b> (D1785, D1798) : Sellr prend le minerai, la roche et ce que coule la Fonderie (lingots et coulées de forme, au même prix) ; OreBay et CashCaillou prennent le minerai et les coulées, un peu plus cher. Tout le reste ne se reprend qu’à la casse, <b>Kasstou</b>, à {c.recyclage.rachat_pct} % du prix neuf (sans prix neuf, de ce que l’objet vaut à la sortie de l’atelier), sauf les gens et les vivres.</p>
          <p><b>La vente et les ateliers</b> : chez Sellr, « Tout cocher » laisse à l’Entrepôt ce que les ateliers vont prendre, ce que les compagnies ont commandé et les réserves tenues par un Bras chargeur. Le colon peut toujours vendre ces objets en les cochant lui-même.</p>
          <p><b>{nomObjet(c.production.file_ateliers.bras)}</b> : posé à l’atelier, il range à l’Entrepôt ce qui est fini, au fur et à mesure. Les pièces de la Façonneuse servent alors à l’Assembleuse, et ses composants au Constructeur, sans personne. Sans lui, la Sortie se vide à la main.</p>
          <p><b>Commandes des compagnies</b> (ligue Worker) : {c.production.commandes_jour.rang.length} à la fois, sur la page de la Façonneuse, de l’Assembleuse et du Constructeur ({c.production.commandes_jour.rang.map((x) => `${x.jours} jour${x.jours > 1 ? 's' : ''}, ${nombre(x.prime_pct)} % de plus que Sellr`).join(' ; ')}). Elles ne demandent que ce que la base sait faire, et leur taille suit la roche que l’Excavation sort : pleine jusqu’à {nombre(c.production.commandes_jour.roche_pleine_kg_h)} kg/h, à {nombre(c.production.commandes_jour.part_au_dela_pct)} % au-delà (D2043). La plus longue ajoute un lot : {c.production.commandes_jour.lot.map((l) => `${nombre(l.quantite)} ${nomObjet(l.objet).toLowerCase()}`).join(', ')}. Livrée, une commande est remplacée à la publication suivante ({c.metropole.commandes.publication_h} h UTC) ; pas livrée, elle disparaît à son terme, sans pénalité.</p>
          <p><b>Commandes spéciales</b> (ligue Worker) : tous les {c.speciales.regles.jours} jours, une par atelier ({c.speciales.regles.ateliers.map((b) => noms[b]?.nom ?? b).join(', ')} : la Façonneuse a l’épreuve de ligue, D1585), les mêmes pour tous les Workers de la planète. Une compagnie prête son matériel et demande un prototype, avec une contrainte : machine en panne, métal imposé, aucune perte, un seul bras, plateau à moitié pris par une cuve. Rien n’est pris au colon et son montage sauvegardé ne bouge pas. Une, deux ou trois étoiles selon le résultat, chacune payée une seule fois : {c.speciales.regles.valeur_tx.map((v) => `${nombre(v)} TX`).join(', ')} par kilo de roche que l’Excavation sort en une heure. Le colon peut faire mieux jusqu’au terme ; pas rendue, elle disparaît sans pénalité. {c.speciales.speciale.filter((x) => c.speciales.regles.ateliers.includes(x.batiment)).length} commandes tournent ({c.speciales.regles.ateliers.map((b) => c.speciales.speciale.filter((x) => x.batiment === b).length).join(', ')}) ; un prototype à trois étoiles existe pour chacune. Au téléphone, seule celle du Constructeur se monte.</p>
          <p><b>Garder en stock</b> : avec un Bras chargeur, un atelier tient une réserve d’un produit. Quand le stock tombe sous {c.production.file_ateliers.consigne_pct} % de la réserve et que l’atelier est libre, il en refait. {c.production.file_ateliers.consignes} réserves par atelier, une de plus tous les {c.production.file_ateliers.consignes_tous_les} niveaux.</p>
          {@render recettesAtelier(c.production.assembleuse.recette.filter((r) => !r.id.startsWith('plan_')))}
        </article>
        <article id="wiki-constructeur">
          <h4>Constructeur<small>D1142 · D1176 · D1187 · D1220 · D1627 · D1628</small></h4>
          <img class="banniere" src={sceneConstructeur} alt="" loading="lazy" />
          <p>Le dernier maillon de la chaîne Fonderie › Façonneuse › Assembleuse › Constructeur. Il construit les objets les plus complexes à partir des composants de l’Assembleuse : châssis, tourelles, robots, androïdes, Bâtiments-Véhicule, kits de bâtiment et <b>kits de véhicule</b> (de niveau 1, à réunir au Fusionneur). En kit chez Agency (ligue Worker), {nombre(c.batiments.batiment.find((b) => b.id === 'constructeur')?.c0_mw ?? 0)} MW, {nombre(c.production.constructeur.base_par_h)} constructions ordinaires par heure (+{nombre(c.production.constructeur.par_niveau * 100)} % par niveau). Chaque objet a sa durée (en constructions ordinaires) et, pour les plus gros, le niveau qu’il demande. Même écran, même file et même bras chargeur que l’Assembleuse.</p>
          <p><b>Plan de montage</b> : monter un objet demande des étapes, chacune avec son outil, sa zone et ce qui doit être fini avant. Sans plan, c’est le montage d’usine : un seul bras, la durée de la recette. Le joueur peut donner chaque étape à un des bras du Constructeur ({c.montages.regles.bras}, puis un de plus au niveau {c.montages.regles.bras_aux_niveaux.join(', ')}). Un bras fait ses étapes dans l’ordre ; il attend celles dont la sienne dépend, ou que la zone se libère ; changer d’outil lui prend {nombre(c.montages.regles.outil * 100)} % d’une étape moyenne. Une étape dure plus longtemps quand elle pose plus de composants. Le plan sauvegardé vaut pour chaque exemplaire de l’objet, même pour la commande en cours, et n’est jamais plus lent que l’usine. Un objet sans plan ouvre d’abord celui d’un objet de sa famille. Étoiles : {c.montages.regles.etoiles.map((x) => `${nombre(x * 100)} %`).join(', ')} de ce que gagne le meilleur plan connu du moteur.</p>
          <table><thead><tr><th>Famille</th><th>Objets</th><th>Étapes</th></tr></thead><tbody>
            {#each c.montages.gabarit as g (g.id)}<tr><td>{g.id}</td><td>{g.objets.join(', ')}</td><td>{g.etapes.map((e) => e.nom.toLowerCase()).join(' › ')}</td></tr>{/each}
          </tbody></table>
          <p>Données : donnees/montages.toml ; règles : moteur/src/montages.rs ; hall en 3D : client/src/lib/hall (qualité automatique, photo de l’objet sans WebGL 2).</p>
          <p><b>Premières sorties</b> : la base retient la première fois qu’elle monte chacun des {c.production.constructeur.recette.length} objets du Constructeur, et la première fusion d’un kit à chaque niveau multiple de {c.production.fusionneur.kits.palier_fete}. Le joueur le voit une fois, en plein écran : les pièces qui composent l’objet, puis l’objet. Après une absence, un seul écran montre le plus marquant et nomme les autres. La page du Constructeur compte la collection et coche ce qui a déjà été monté.</p>
          {@render recettesAtelier(c.production.constructeur.recette)}
        </article>
        <article id="wiki-fusionneur">
          <h4>Fusionneur<small>D943 · D1605 · D1606</small></h4>
          <p><b>Équipements</b> : {c.production.fusionneur.nombre} équipements identiques de Gen I en donnent un de Gen II ; ensuite, {c.production.fusionneur.nombre_ensuite} suffisent, jusqu’à la Gen V pour ceux qui y vont.</p>
          <p><b>Kits de véhicule</b> : un kit met un emplacement (la soute ou un Bâtiment-Véhicule) à son niveau, sans TX ni recharge. Le Constructeur en fait de niveau 1 ; un kit de niveau n vaut n × (n + 1) ÷ 2 kits de niveau 1 (niveau 3 : 6 ; niveau 10 : 55 ; niveau {c.flottes.regles.niveau_max} : {nombre((c.flottes.regles.niveau_max * (c.flottes.regles.niveau_max + 1)) / 2)}). On choisit le niveau voulu : la fusion prend les plus gros kits d’abord, rend la monnaie en kits plus petits, et brûle une {nomObjet(c.production.fusionneur.kits.cellule)} par tranche de {c.production.fusionneur.kits.unites_par_cellule} kits de niveau 1 ajoutés. Le Fusionneur va jusqu’au niveau {c.production.fusionneur.kits.niveau_base} + son propre niveau.</p>
          <p>Kits : {c.production.fusionneur.kits.kit.map((k) => nomEmplacement(k.equipement).toLowerCase()).join(', ')}. Les épaves, les trésors et les camps en cachent de niveau 3 et 8. Ils se posent depuis la fiche de l’emplacement, véhicule à la base.</p>
        </article>
        <article id="wiki-cuisine">
          <h4>Cuisine des rations</h4>
          <p>En kit chez Agency (ligue Worker, {nombre(c.metropole.article.find((a) => a.objet === 'kit_cuisine')?.achat ?? 0)} TX), {nombre(c.batiments.batiment.find((b) => b.id === 'cuisine')?.c0_mw ?? 0)} MW. Elle fait des rations bien plus nourrissantes que celles d’Open Security. Une ligne à la construction, une de plus tous les {nombre(c.cuisine.regles.lignes_niveaux)} niveaux ({nombre(c.cuisine.regles.lignes_max)} au plus) ; toutes tournent en même temps, à la vitesse du courant reçu.</p>
          <p><b>Le jeu</b> : chaque denrée a des signes cachés (saveurs et nutriments) et chaque famille de machines les change à sa façon. On pose des denrées et des machines sur le plan de travail, on <b>goûte</b> (un échantillon de chaque denrée), et le résultat de chaque combinaison s’écrit au carnet. Un plat qui a exactement les signes de la ration, avec ses denrées, est la recette : elle entre au livre, se sauvegarde sur une ligne et produit par fournées. Les codes sont les mêmes pour tous ; seul le serveur les connaît.</p>
          <p><b>Rations par fournée</b> : la recette précise en donne {nombre(c.cuisine.regles.rations_precise)} ; chaque perte en trop en retire une (une au moins), chaque perte entière en moins, avec des machines Gen. II, en ajoute une ({nombre(c.cuisine.regles.rations_max)} au plus). Diluer prend {nombre(c.cuisine.regles.eau_l)} L d’eau par passage. Le plan prend {nombre(c.cuisine.regles.machines_base)} machines et {nombre(c.cuisine.regles.entrees_base)} entrées, puis une machine de plus tous les {nombre(c.cuisine.regles.machines_niveaux)} niveaux et une entrée de plus tous les {nombre(c.cuisine.regles.entrees_niveaux)}.</p>
          <p><b>Étoiles</b> : Productivité (rations par fournée) et Consommation (énergie par ration, comparée à la recette précise).</p>
          <table>
            <thead><tr><th></th><th>Ration</th><th>Une fournée</th><th>Niveau</th><th>Escouade à pleine vitesse</th></tr></thead>
            <tbody>
              {#each c.cuisine.ration as r (r.id)}
                <tr>{@render vignette(photoObjet(r.id))}<td>{nomObjet(r.id)}</td><td>{Object.entries(r.fournee).map(([o, q]) => `${nombre(q ?? 0)} kg ${nomObjet(o).toLowerCase()}`).join(', ')}</td><td>{nombre(r.niveau)}</td><td>{nombre(r.km)} km</td></tr>
              {/each}
            </tbody>
          </table>
          <table>
            <thead><tr><th></th><th>Machine</th><th>Verbe</th><th>Gen.</th><th>Pertes</th><th>Temps</th><th>MW</th><th>Prix chez Popotte</th></tr></thead>
            <tbody>
              {#each c.cuisine.machine as m (m.id)}
                <tr>{@render vignette(photoObjet(m.id))}<td>{nomObjet(m.id)}</td><td>{textes.jeu.cuisine.verbes[m.famille]}</td><td>{'I'.repeat(m.gen)}</td><td>{nombre(m.pertes, 1)}</td><td>{nombre(m.temps_s)} s</td><td>{nombre(m.mw, 1)}</td><td>{m.achat === undefined ? 'fournie' : `${nombre(m.achat)} TX`}</td></tr>
              {/each}
            </tbody>
          </table>
          <p><b>Denrées et fraîcheur</b> : les denrées de saison s’achètent avec une flotte aux fermes hydroponiques de la carte ; celles de synthèse chez Popotte, l’eau chez LePlein. À l’Entrepôt, elles périssent (temps de jeu) : {c.cuisine.denree.filter((d) => d.frais_j !== undefined).map((d) => `${nomObjet(d.objet).toLowerCase()} ${nombre(d.frais_j ?? 0)} j`).join(', ')} ; les plus vieilles servent d’abord, et ce qui périt devient du compost. Dans la soute d’une flotte, elles restent fraîches. Une flotte mange d’abord les rations les moins nourrissantes.</p>
          <p>Les rations, les denrées, le compost et les épluchures ne se revendent pas.</p>
        </article>
        </section>
      {/if}
      {#if montre('flottes')}
        <section class="chapitre" id="wiki-chapitre-flottes">
        <h3>Véhicules et flottes</h3>
        <article id="wiki-chassis">
          <h4>Châssis-Véhicule-Terran<small>D840 · D973 · D975 · D1108 · D1195</small></h4>
          <p>Un véhicule est un <b>châssis</b> d’un type défini (Maraudeur, Chasseur…), chacun avec ses caractéristiques (les Stockeurs ont une grosse soute, les Intercepteurs sont rapides…). Ce sont les <b>Bâtiments-Véhicule</b> qu’on y installe qui décident s’il est <b>terrestre</b> (un Moteur) ou <b>aérien</b> (un Propulseur). Exemple : une structure Cargo (Stockeur) avec un Moteur est un <b>Camion</b>, avec un Propulseur un <b>X38</b>.</p>
          <p>La vitesse est celle du type, sur terre ou dans les airs : aucun composant ne la donne. Une flotte roule ou vole, jamais les deux, sauf des terrestres embarqués dans des aériens qui ont la place.</p>
          <table>
            <thead><tr><th></th><th>Type</th><th>Classe</th><th>Terrestre</th><th>Aérien</th><th>Vitesse sol / air</th><th>Soute</th><th>Code</th><th>Attaque</th><th>Points att. / déf.</th><th>Blindage</th><th>Armure</th><th>Détection</th><th>Embarque</th><th>PV</th><th>Cadence</th><th>Tourelles</th><th>Plaques</th></tr></thead>
            <tbody>
              {#each c.flottes.vaisseau.filter((v) => !v.unite && garde(v.id, nomObjet(v.id), classes[v.id])) as v (v.id)}
                <tr>
                  {@render vignette(photoObjet(v.id))}
                  <td>{nomObjet(v.id)}<br /><span class="id">{v.id}</span></td><td class="petit">{classes[v.id] ?? '—'}</td>
                  <td>{variantes[v.id]?.terre ?? `${nomObjet(v.id)} terrestre`}</td><td>{variantes[v.id]?.air ?? `${nomObjet(v.id)} aérien`}</td>
                  <td>{nombre(v.vitesse_terre_kmh)} / {nombre(v.vitesse_air_kmh)} km/h</td><td>{nombre(v.soute_kg)} kg</td><td>{v.code}</td><td>{attaques[v.attaque]}</td><td>{nombre(v.attaque_points)} / {nombre(v.defense_points)}</td>
                  <td>{nombre(v.blindage)}</td>
                  <td>{armures[v.armure]}</td><td>{nombre(v.detection_u * c.flottes.regles.km_par_u, 1)} km</td><td>{v.transporte || '—'}</td>
                  <td>{nombre(v.pv)}</td><td>× {nombre(v.cadence, 2)}</td>
                  <td class="petit">{v.tourelles.map((f) => armes.familles[f as keyof typeof armes.familles] ?? f).join(', ') || 'toutes'}</td>
                  <td class="petit">{v.protections.map((a) => armures[a]).join(', ') || 'aucune'}</td>
                </tr>
              {/each}
            </tbody>
          </table>
          <p>Les quatorze classes : Intercepteur (IN, le Fox), Chasseur (CH), Maraudeur (MA), Bombardier (BO), Destroyer (DE), Cuirassé (CU), Furtif (FU), Éclaireur (EC), Porte-vaisseaux (PV), Stockeur (ST ; l'aérien s'appelle Cargo), Ravitailleur (RV), Logistique (LO), Réparateur (RE), Extracteur (EX). Chaque véhicule a un nom terrestre et un nom aérien, et un code : classe, environnement (T terrestre, A aérien ; plus tard M maritime, S souterrain), génération (10 pour la Gen I, 20 pour la Gen II) : <b>IN-T10</b> est un Fox de première génération.</p>
          <p>Le Fox de la prise en main reste terrestre (un Moteur). À la sortie de la prise en main, l’Aide de camp lui refait le plein : sa Cuve est pleine. Points d'attaque et de défense par défaut : l'arme de bord du châssis, de son type d'attaque, tire avec un Poste de combat monté ({nombre(c.flottes.combat.puissance_point_chassis)} de puissance par point ; elle vise le sol et les airs, sauf le Siège) ; chaque point de défense ajoute {nombre(c.flottes.combat.blindage_point_chassis)} au blindage (les six classes de combat n'ont pas d'autre blindage de châssis : leur défense, ce sont leurs points).</p>
          <p>Les classes de soutien n'ont pas de points d'attaque : le Chasseur prend l'ascendant sur elles.</p>
          <p><i>Pas encore dans le jeu</i> : le rôle de l’Éclaireur au-delà de sa grande détection, les environnements maritime et souterrain.</p>
          <p><b>Le châssis décide</b> : les familles de tourelles qu’il porte, les plaques de blindage qu’il accepte dans sa <b>Structure</b> (un Bâtiment-Véhicule vendu par Kaross), ses PV et sa cadence. La plaque la plus lourde posée donne au véhicule son armure, et toutes ajoutent leurs points au blindage. Les PV comptent au combat par rapport à {nombre(c.flottes.combat.pv_reference)} : 200 PV, c’est deux fois moins de dégâts reçus ; la cadence multiplie la puissance des tourelles.</p>
          <p>Plaques (Kaross) : {c.flottes.plaque.map((p) => `${armures[p.armure]} ${nombre(p.points)} points, ${nombre(p.poids_kg)} kg, ${nombre(p.achat)} TX`).join(' · ')}. Chaque classe a ses PV et sa cadence (le Fox 100 PV, cadence 1,2 ; le Cuirassé 400 PV, cadence 0,8).</p>
        </article>
        <article id="wiki-composants">
          <h4>Bâtiments-Véhicule<small>D968 · D969 · D971 · D1439 · D2019 · D2027</small></h4>
          <p>Ce qui compose un véhicule, posé sur son châssis, terran ou zerg : Navigation, Quai, Générateur, Propulseur… Chacun, sauf le Quai, accueille un objet qui le fait marcher (un androïde, par exemple, ne s’active que dans la Navigation).</p>
          <p><b>Communs</b> : Navigation (un objet CPU : Pilote automatique, Graham, Savanah, Androïde Gen I, ou une baie de calcul, une seule…), <b>Quai</b> (indispensable, le véhicule charge et décharge par lui ; ni stockage, ni MW, ni CPU ; son niveau règle la vitesse : {nombre(c.flottes.regles.quai_kg_s)} kg par seconde au niveau 1, et un départ donné pendant ce temps attend la fin, D1775), <b>Cuve</b> (indispensable, son carburant et son eau), Générateur (un objet MW : Cellule d’énergie), Poste de combat (une tourelle), Atelier (un Radar), Structure (des plaques).</p>
          <p>Un Bâtiment-Véhicule ne pèse rien. Un véhicule qui les a tous, avec deux cellules, un moteur et n’importe quel pilote, reste dans le vert, chargé à plein (un essai du moteur le vérifie pour chaque châssis) : le châssis porte une part de la charge, plus grande avec le niveau de son Stockage.</p>
          <p><b>Aérien</b> : Propulseur (Moteur A8). La charge d’un véhicule vient de son Propulseur ou de son Moteur ({nombre(c.flottes.equipement.find((e) => e.propulsion)?.portance_kg ?? 0)} kg au niveau 1, plus avec son niveau) et de son châssis. Le Moteur A8 se range dans le Propulseur, le Moteur M4 dans le Moteur ; sans lui, le véhicule est incomplet et ne part pas.</p>
          <p><b>Terrestre</b> : Moteur (Moteur M4). Un véhicule a un seul Moteur ou Propulseur. Le châssis porte son propre poids : le Moteur ou le Propulseur soulève le reste (Bâtiments-Véhicule, leur contenu, la soute). Amélioration d’un Bâtiment-Véhicule ou de la soute : {nombre(c.flottes.regles.amelioration_tx)} TX × {nombre(c.flottes.regles.croissance_cout, 2)}^(niveau − 1), stockage × {nombre(c.flottes.regles.croissance_stockage, 2)} par niveau. Au-delà du niveau {c.flottes.regles.niveau_doux}, la montée est plus douce (prix × {nombre(c.flottes.regles.croissance_cout_douce, 2)}, recharge × {nombre(c.flottes.regles.croissance_recharge_douce, 2)}, stockage +{nombre(c.flottes.regles.stockage_doux * 100)} % par niveau), jusqu’au niveau {c.flottes.regles.niveau_max}. Un <b>kit de véhicule</b> donne le niveau d’un coup (Fusionneur).</p>
          <p>Après chaque amélioration, l’emplacement se recharge avant la suivante (comme les bâtiments de la colonie) : {nombre(c.flottes.regles.amelioration_recharge_s)} s × {nombre(c.flottes.regles.croissance_recharge, 2)}^(niveau atteint − 2), divisé par la vitesse du Spatioport, prise en main comprise ; le véhicule roule et agit pendant la recharge. La fiche du véhicule dit son attaque (selon ce qu’il porte), son armure (celle de son type) et le passif des équipiers allumés à bord.</p>
          <p>Les véhicules d’une même flotte arrêtée s’échangent ce que portent leurs stockages.</p>
          <table>
            <thead><tr><th></th><th>Bâtiment-Véhicule</th><th>Groupe</th><th>Indispensable</th><th>Prend</th><th>Stockage</th><th>Accueille</th></tr></thead>
            <tbody>
              {#each c.flottes.equipement.filter((e) => !e.unite && garde(e.id, nomObjet(e.id))) as e (e.id)}
                <tr>
                  {@render vignette(photoObjet(e.id))}
                  <td>{nomObjet(e.id)}<br /><span class="id">{e.id}</span></td>
                  <td>{e.propulsion === 'air' ? 'Aérien' : e.propulsion === 'terre' ? 'Terrestre' : 'Commun'}</td>
                  <td>{e.requis ? 'oui' : e.propulsion ? 'oui (Moteur ou Propulseur)' : 'non'}</td>
                  <td>{[e.cpu ? `${e.cpu} CPU` : '', e.mw ? `${nombre(e.mw, 1)} MW` : ''].filter(Boolean).join(' · ') || '—'}</td>
                  <td>{nombre(e.stockage_kg)} kg</td>
                  <td class="petit">{e.accepte.some(estTourelle) ? 'toutes les tourelles (voir Armes et armures)' : e.accepte.map(nomObjet).join(', ') || '—'}</td>
                </tr>
              {/each}
            </tbody>
          </table>
          <table>
            <thead><tr><th></th><th>Objet qu’on y range</th><th>Donne CPU</th><th>Donne MW</th><th>Puissance</th></tr></thead>
            <tbody>
              {#each c.flottes.apport.filter((a) => !estTourelle(a.objet)) as a (a.objet)}
                <tr>{@render vignette(photoObjet(a.objet))}<td>{nomObjet(a.objet)}</td><td>{a.cpu || '—'}</td><td>{a.mw ? nombre(a.mw, 1) : '—'}</td><td>{a.puissance || '—'}</td></tr>
              {/each}
            </tbody>
          </table>
        </article>
        <article id="wiki-carburant">
          <h4>Carburant et Cuve<small>D976 · D1129 · D1151 · D1152 · D1171 · D1172 · D1340 · D1450 · D1462 · D2017 · D2035</small></h4>
          <p>Une flotte consomme du carburant pour rouler, {nombre(c.flottes.vitesse.carburant[0]?.kg_km ?? 0, 3)} kg par km et par véhicule qui roule ou vole (seuls les véhicules ; une escouade de Prédaciens marche, et le saut ne compte que ceux qui volent) ; il se brûle au départ. Tous les véhicules terrans en brûlent : le saut vers une autre planète {nombre(c.flottes.saut.carburant_kg_h)} kg par heure et par véhicule qui vole, vol d’approche compris ; le train d’un Logistic {nombre(c.ligues.train.carburant_kg_km, 2)} kg par km de ligne, pris à son réservoir ({nombre(c.ligues.train.reservoir_kg)} kg) : il fait le plein à chaque Métropole où il s’arrête (départ, arrivée ou gare où il attend), au prix de la Métropole ; sans assez à bord pour un tronçon, il ne part pas.</p>
          <p>Les convois de la Capitale, des Superviseurs et des Métropoles n’en brûlent pas (ce qui n'est pas parcouru revient à l'arrêt). <b>À sec</b>, elle ne bouge plus : sans assez de carburant pour tout le trajet, elle ne part pas ; elle agit encore là où elle est. On lui fait le plein (la Cuve de la base, ou en Métropole directement dans sa Cuve), ou on la fait remorquer jusqu'à la base ({nombre(c.flottes.regles.remorquage_tx)} TX) : l’Aide de camp le propose dans le visiophone. Une flotte en panne loin de la base (un moteur manque à son Propulseur, ou une pièce) se remorque aussi. Une flotte qui ne peut pas partir dit la vraie raison : carburant, pièce, marée, colis, ou trop de véhicules au sol pour ceux qui volent.</p>
          <p>Remorquée à sec, son colon gagne le haut fait Galérien. Rien ne se brûle pendant la prise en main. Le carburant d’un véhicule est dans sa <b>Cuve</b>, un Bâtiment-Véhicule indispensable, monté d’origine, et c’est là qu’il se brûle ; sa contenance dépend du châssis (500 kg ; {nombre(c.flottes.vaisseau.find((v) => v.id === 'chasseur')?.reservoir_kg ?? 0)} kg pour les vaisseaux de combat, de quoi faire l’aller-retour du plus long saut avec un tiers de marge ; le Ravitailleur 4 000 kg) et de son niveau. <b>Décharger à la base ne la vide pas</b>. Il ne se lit que là, jamais dans le Stockage ; entre deux véhicules d’une flotte à l’arrêt, il passe de Cuve à Cuve. Elle porte aussi {nombre(c.flottes.equipement.find((e) => e.id === 'veh_cuve')?.stockage_kg ?? 0)} kg d’eau contre les feux.</p>
          <p><b>Plein complet</b> : à la base, un bouton de la flotte et de chaque véhicule prend à l’Entrepôt le carburant qui remplit les Cuves, les munitions qui remplissent les Postes de combat (celles de leurs tourelles) et, pour chaque Marine, {nombre(c.flottes.unites.plein_rations)} rations et de quoi tirer {nombre(c.flottes.unites.plein_combats)} combats. Il dit ce qu’il prend.</p>
          <p>Sur la carte, avant d’envoyer une flotte, le jeu dit ce que brûle l’<b>aller</b>, ce qui reste à l’arrivée, s’il y a <b>assez pour rentrer</b> à la base, et le <b>plein le plus proche</b> de la destination (base, Métropole, ou infrastructure qui vend du carburant).</p>
        </article>
        <article id="wiki-stockage">
          <h4>Stockage, surcharge, chargement<small>D1424 · D1425 · D1438</small></h4>
          <p>Ce que la flotte reçoit va dans un seul véhicule, celui qui a le plus de place, et dans un autre seulement s’il n’y tient pas ; à l’arrêt, un objet se passe d’un véhicule à l’autre. Un véhicule plein ralentit la flotte. <b>« Équilibrer le chargement »</b>, enclenché de base, partage le poids en route sans changer ce qui est à chacun, et met en commun munitions et carburant : ceux que porte un seul véhicule servent à toute la flotte.</p>
          <p>Coupé, chacun tire et roule avec les siens : la flotte s’arrête avec le premier à sec, et le carburant reçu remplit chaque Cuve à parts égales. Une unité tuée perd ce qu’elle portait. En mode équilibré, la flotte roule à la vitesse du plus lent. Surchargée, elle va moins vite encore, répartie ou non.</p>
          <p>On peut <b>surcharger</b> la soute, jusqu’à {nombre(c.flottes.regles.surcharge_soute_pct ?? 0)} % de plus ; pleine, une flotte <b>ramasse</b> quand même, en surcharge. Comme un bâtiment, elle perd alors {nombre(c.batiments.regles.surcharge_malus_pct)} % d’état par tranche de {pourcent(c.batiments.regles.surcharge_tranche * 100)} en trop, et autant de vitesse (elle en garde au moins {nombre(c.flottes.vitesse.surcharge_plancher_pct)} %). La Cuve, elle, ne déborde jamais : le liquide en trop est perdu. Un clic sur un objet de la soute ouvre sa fiche : on en <b>jette</b> la quantité voulue, il est perdu ; les déchets, seulement loin de la base et des villes.</p>
        </article>
        <article id="wiki-equipage">
          <h4>Équipiers<small>D1449, D1564, D2076</small></h4>
          <p>Un équipier au poste de Navigation allume sa compétence pendant les trajets, et fatigue ; à 0 % de forme, elle s’éteint jusqu’au repos à la base ({nombre(c.flottes.equipage.repos_pct_h)} points par heure). Le pilote fait rouler la flotte {nombre(c.flottes.equipage.vitesse_pct)} % plus vite et perd {nombre(c.flottes.equipage.fatigue_navigation_pct_h)} points par heure ; le cartographe repère à {nombre(c.flottes.equipage.rayon_cartographie_u * c.flottes.regles.km_par_u, 1)} km du chemin et en perd {nombre(c.flottes.equipage.fatigue_cartographie_pct_h)}.</p>
          <p>Savanah tente sa chance tous les {nombre(c.flottes.interet.pas_u * c.flottes.regles.km_par_u)} km de trajet, {nombre(c.flottes.interet.chance_pct)} % à chaque fois, et chaque trouvaille la fatigue de {nombre(c.flottes.interet.fatigue_pct)} points : une sortie de 20 km donne un spot {nombre(100 * (1 - (1 - c.flottes.interet.chance_pct / 100) ** (20 / (c.flottes.interet.pas_u * c.flottes.regles.km_par_u))))} fois sur 100, une de 60 km {nombre(100 * (1 - (1 - c.flottes.interet.chance_pct / 100) ** (60 / (c.flottes.interet.pas_u * c.flottes.regles.km_par_u))))}. Les sortes ne sont pas à égalité (D2000) : {c.flottes.point_interet.filter((s) => s.poids > 0 && !s.tempete).map((s) => `${((textes.jeu.planete.interets as Record<string, string>)[s.id] ?? s.id).toLowerCase()} ${nombre((100 * s.poids) / c.flottes.point_interet.filter((x) => !x.tempete).reduce((n, x) => n + x.poids, 0))} %`).join(', ')}. Elle doit être <b>au poste de Navigation, compétence allumée</b>. Sous {nombre(c.flottes.interet.fatigue_pct)} % de forme, elle n’a plus de quoi payer une trouvaille : elle est épuisée et ne trouve rien (D1564). Ce que voient les autres colons porte leur nom, pas le sien. Le bouton « Équiper » d’un véhicule n’installe jamais un équipier : c’est au colon de le faire monter.</p>
          <p>Ce qu’il repère n’est qu’à lui pendant {duree(c.flottes.interet.prive_s)}, puis à tous, et disparaît après {duree(c.flottes.interet.duree_s)}. Une flotte arrêtée sur une trouvaille ou sur le lieu d’une mission apparaît dans « À faire » : un clic ramasse en soute, et la flotte reste sur place (D2073), ou charge et part livrer (D1521).</p>
          <table>
            <thead><tr><th></th><th>Équipier</th><th>Compétence</th></tr></thead>
            <tbody>
              {#each c.flottes.equipier as e (e.id)}<tr>{@render vignette(photoObjet(e.id))}<td>{nomObjet(e.id)}</td><td>{textes.jeu.equipage.competences[e.competence]}</td></tr>{/each}
            </tbody>
          </table>
        </article>
        <article id="wiki-marines">
          <h4>Marines (Châssis-Units-Terran)<small>D1114 · D1115 · D1159 · D1417 · D1431 · D1435</small></h4>
          <p>L’infanterie terrane, de classe <b>marine</b>, est un <b>Châssis-Unit</b>, pas un véhicule : une <b>escouade de dix Prédaciens</b> (Attaque Normale, armure Moyenne), qu’Open Security recrute à la Métropole avec dix recrues de la Caserne (à l’unité, au panier ou en escale). Elle sort nue : ses Bâtiments-Unités (Armement, Structure, Sac, Sol ou Air, Expérience ; article suivant) reçoivent des items, et ce sont eux qui font ses chiffres.</p>
          <p>Avec des <b>bottes</b>, c’est un <b>Preda-Sol</b>, au sol ; avec un <b>réacteur dorsal</b>, un <b>Preda-Air</b>, en l’air ; sans l’un ni l’autre, elle ne part pas. Elle porte elle-même son équipement ({nombre(c.flottes.vaisseau.find((v) => v.unite)?.porte_kg ?? 0)} kg). On compose une flotte avec elles, seules ou avec des véhicules terrestres. Les bastions en alignent aussi : les Prédaciens de leur Caserne.</p>
          <table>
            <thead><tr><th></th><th>Type</th><th>Classe</th><th>Vitesse</th><th>Porte</th><th>Sac à dos</th><th>Code</th><th>Attaque</th><th>Points att. / déf.</th><th>Armure</th><th>Détection</th><th>PV</th><th>Cadence</th><th>Armes</th><th>Armures</th></tr></thead>
            <tbody>
              {#each c.flottes.vaisseau.filter((v) => v.unite && garde(v.id, nomObjet(v.id), classes[v.id])) as v (v.id)}
                <tr>
                  {@render vignette(photoObjet(v.id))}
                  <td>{nomObjet(v.id)}<br /><span class="id">{v.id}</span></td><td class="petit">{classes[v.id] ?? '—'}</td>
                  <td>selon Sol ou Air</td><td>{nombre(v.porte_kg)} kg</td><td>selon son sac</td><td>{v.code}</td>
                  <td>{attaques[v.attaque]}</td><td>{nombre(v.attaque_points)} / {nombre(v.defense_points)}</td><td>{armures[v.armure]}</td>
                  <td>{nombre(v.detection_u * c.flottes.regles.km_par_u, 1)} km</td><td>{nombre(v.pv)}</td><td>× {nombre(v.cadence, 2)}</td>
                  <td class="petit">{v.tourelles.map((f) => armes.familles[f as keyof typeof armes.familles] ?? f).join(', ') || 'toutes'}</td>
                  <td class="petit">{v.protections.map((a) => armures[a]).join(', ') || 'aucune'}</td>
                </tr>
              {/each}
            </tbody>
          </table>
          <p><b>Rations</b> : le carburant des escouades. Une ration ({nombre(c.flottes.unites.repas.achat)} TX chez Open Security) fait marcher une escouade {nombre(c.flottes.unites.repas.km)} km à pleine vitesse ; elle la prend dans sa flotte (dans son seul sac si « Équilibrer le chargement » est coupé). Sans ration, elle avance quand même : à {nombre(c.flottes.unites.repas.allure_sans_pct)} % de sa vitesse, en perdant {nombre(c.flottes.unites.repas.perte_pct_km, 1)} point d’état par km, puis, à {nombre(c.flottes.unites.repas.etat_min_pct)} % d’état, à {nombre(c.flottes.unites.repas.allure_epuise_pct)} % de sa vitesse. Dans une flotte qui vole, elle ne marche pas.</p>
          <p><b>État et guérison</b> : les tirs d’une escouade suivent son état ; à 100 % de dégâts, elle meurt. Arrêtée, elle guérit seule de {nombre(c.flottes.unites.repas.repos_pct_h, 1)} point par heure réelle, ou de {nombre(c.flottes.unites.repas.ration_pct_h, 1)} avec des rations (une ration rend {nombre(c.flottes.unites.repas.ration_pct)} points). À la colonie, au Spatioport et près d’un Superviseur, d’une Métropole, de la Capitale, d’une infrastructure de la carte ou d’un bastion debout, elle est soignée : {nombre(c.flottes.unites.repas.soin_pct_h, 1)} points par heure, sans ration.</p>
          <p>Les escouades de l’État (Casernes des villes et des bastions) gardent aussi leurs blessures d’un combat à l’autre et guérissent au même rythme.</p>
          <p><b>Mort</b> : une unité dont l’état tombe à 0 % <b>meurt</b>. Elle quitte sa flotte avec son équipement, et le journal le dit ; une flotte qui n’a plus rien redevient un emplacement vide. Un véhicule, lui, est rapatrié à 0 % et se répare. Les escouades de la Caserne d’un bastion meurent aussi : elles manquent aux combats suivants, jusqu’à ce que la Caserne de la Capitale lui en renvoie.</p>
        </article>
        <article id="wiki-unites">
          <h4>Bâtiments-Unités<small>D1116</small></h4>
          <p>Une unité est formée avec les siens, sans MW ni CPU, et on ne les démonte pas. Pas de Poste (navigation), de Générateur, de Moteur ni de Propulseur, de radar ni de cuve. À la base, ses items se prennent à l’Entrepôt et y retournent, depuis sa page ; en route, ils viennent de son sac. Une unité formée ne se range pas en pièces à l’Entrepôt.</p>
          <table>
            <thead><tr><th>Bâtiment-Unité</th><th>Rôle</th><th>Place</th><th>Accepte</th></tr></thead>
            <tbody>
              {#each c.flottes.equipement.filter((e) => e.unite) as e (e.id)}
                <tr>
                  <td>{nomObjet(e.id)}<br /><span class="id">{e.id}</span></td>
                  <td class="petit">{e.id === 'uni_armement' ? 'ses armes, une par type d’attaque ; avec lui, l’attaque de son châssis' : e.id === 'uni_structure' ? 'ses équipements : son armure d’infanterie' : e.id === 'uni_sac' ? 'un seul sac à dos : ce qu’elle porte ; l’améliorer l’agrandit' : e.id === 'uni_deplacement' ? 'des bottes (elle marche) ou un réacteur dorsal (elle vole)' : 'son Expérience : « Recrue » à sa formation'}</td>
                  <td>{nombre(e.stockage_kg)} kg</td><td class="petit">{e.accepte.map(nomObjet).join(', ')}</td>
                </tr>
              {/each}
            </tbody>
          </table>
          <p><b>Armes d’infanterie</b> : une par type d’attaque ({c.flottes.unites.familles.map((f) => armes.familles[f as keyof typeof armes.familles] ?? f).join(', ')}), mêmes cibles et mêmes munitions que la tourelle du même type ; puissance {c.flottes.unites.puissance.map((p) => nombre(p)).join(' / ')} (Gen I / Gen II), {nombre(c.flottes.unites.munitions_kg)} kg de munitions par combat ; Open Security vend la Gen I ({nombre(c.flottes.unites.achat[0] ?? 0)} TX).</p>
          <p><b>Armures d’infanterie</b> : {c.flottes.plaque.filter((p) => p.id.startsWith('armure_inf_')).map((p) => `${armures[p.armure]} ${nombre(p.points)} points (${nombre(p.achat)} TX)`).join(', ')}.</p>
          <p><b>Sacs à dos</b> : {c.flottes.unites.sac.map((s) => `${nomObjet(s.id)} ${nombre(s.soute_kg)} kg (${nombre(s.achat)} TX)`).join(', ')}.</p>
          <p><b>Sol ou Air</b> : {c.flottes.unites.deplacement.map((p) => `${nomObjet(p.id)} ${nombre(p.vitesse_kmh)} km/h (${nombre(p.achat)} TX)`).join(', ')}.</p>
          <p><b>Expérience</b> : elle monte avec les combats survécus et multiplie les dégâts et la défense de l’unité : {c.flottes.unites.experience.map((e) => `${nomObjet(e.id).replace('Expérience : ', '')} × ${nombre(e.multiplicateur, 2)} (dès ${e.combats} combat${e.combats > 1 ? 's' : ''})`).join(', ')}.</p>
        </article>
        {#if c.dangers.tempete_solaire}
        {@const eau = c.dangers.tempete_solaire.eau}
        <article id="wiki-eau">
          <h4>La Cuve contre les feux<small>D332 · D334 · D1340</small></h4>
          <p>Un module pour tous les véhicules (Kaross). Tant qu’un feu brûle sur la planète, une Métropole la remplit d’eau gratuitement ({nombre(c.flottes.equipement.find((e) => e.id === eau.cuve)?.stockage_kg ?? 0)} L). Une cuve pleine = <b>un largage</b> : en vol, au-dessus du feu ; au sol, arrosé depuis son bord. Il éteint les flammes sur {nombre(eau.rayon_u * c.flottes.regles.km_par_u)} km autour du feu visé, pour toute la planète, et la forêt mouillée ne reprend pas feu pendant {nombre(eau.mouillee_s / 3600)} h.</p>
          <p>Le reste du feu brûle et avance : un brasier demande plusieurs largages, ou plusieurs flottes à cuve ; c’est son dernier feu, celui qui touche le Superviseur, qu’il faut éteindre pour le sauver. Plusieurs véhicules à cuve dans une flotte font plusieurs largages, puis retournent remplir leurs cuves.</p>
        </article>
        {/if}
        <article id="wiki-furtif">
          <h4>Furtif<small>D284 · D1174</small></h4>
          <p>Une flotte toute en Furtif n’est pas invisible aux Superviseurs, mais ils la repèrent avec {nombre(c.flottes.saut.furtif_reperage_pct)} % de leur chance normale, à l’approche d’un saut comme au retour avec de l’exotique d’ailleurs. Repérée, elle donne l’alerte comme une autre.</p>
        </article>
        <article id="wiki-stations">
          <h4>Stations des ligues<small>D981 · D1461</small></h4>
          <p>La <b>station radar</b> (Support) et la <b>station marchande</b> (Trader) s’achètent chez Kaross, aux seuls membres de la ligue. Une station prend une flotte à elle seule, avance très lentement ({nombre(c.flottes.vaisseau.find((v) => v.id === 'station_radar')?.vitesse_air_kmh ?? 0)} km/h) et ne saute jamais vers une autre planète. Elle ne sert que <b>déployée</b> (bouton de la page de la flotte) et se <b>replie</b> pour bouger. Déployée, la station radar voit loin ({nombre((c.flottes.vaisseau.find((v) => v.id === 'station_radar')?.detection_u ?? 0) / 10)} km) et répare les flottes du colon arrêtées à moins de {nombre(c.flottes.station.arrimage_u / 10, 1)} km (arrimées) : {nombre(c.flottes.station.reparation_pct_h)} points de dégâts par heure ; elle porte des tourelles.</p>
          <p>La station marchande déployée compte {c.flottes.station.quais_marchande} Quais de plus : ses cargos vont et viennent avec ceux de la base. Ses prix suivent les bornes du Comptoir, dans la monnaie choisie (D2054).</p>
          <p>Elle <b>vend aussi son stock</b> : depuis la page de la flotte, le Trader met un prix par unité à ce qu’elle a en soute, dans la monnaie d’une planète ou en Px. Déployée, elle se voit sur la carte de tous les colons de la planète. Ils y achètent avec une flotte arrêtée devant (rien de plus à payer), ou par cargo (la course en plus, comme au Comptoir). L’Imperium prend {nombre(c.metropole.regles.taxe_pct)} % au vendeur. Comme au Comptoir, ni humains ni contrebande. Ce qui a un prix reste dans la soute : le retirer ou replier la station arrête la vente.</p>
        </article>
        </section>
      {/if}
      {#if montre('combat')}
        <section class="chapitre" id="wiki-chapitre-combat">
        <h3>Le combat</h3>
        <article id="wiki-armes">
          <h4>Armes et armures<small>D841 · D1326</small></h4>
          <p>Le système de Warcraft 3 The Frozen Throne, tel quel. Chaque arme a un <b>type d’attaque</b>, chaque unité un <b>type d’armure</b> : le tableau dit quelle part des dégâts passe. Ensuite le blindage (les points d’armure) arrête b / (b + {nombre(c.flottes.combat.blindage_moitie)}) des dégâts, au plus {pourcent(c.flottes.combat.blindage_max * 100)} : la formule 0,06 × a / (1 + 0,06 × a), avec 1 point d’armure = 6 de blindage.</p>
          <p>Une arme d’unité vise <b>le sol</b> ou <b>les airs</b> selon sa classe ; les tourelles visent les deux. Une unité choisit d’autant plus une cible que son attaque y fait mal.</p>
          <table>
            <thead><tr><th>Attaque \ armure</th>{#each ARMURES as b (b)}<th>{armures[b]}</th>{/each}</tr></thead>
            <tbody>
              {#each ATTAQUES as a (a)}
                <tr>
                  <td>{attaques[a]}</td>
                  {#each ARMURES as b (b)}<td class:ok={part(a, b) > 1} class:wa={part(a, b) < 1}>{pourcent(part(a, b) * 100)}</td>{/each}
                </tr>
              {/each}
            </tbody>
          </table>
          <table>
            <thead><tr><th>Unité</th><th>Armure</th><th>Attaque</th><th>Vise</th></tr></thead>
            <tbody>
              {#each unites.filter((u) => garde(u.nom, armures[u.armure])) as u (u.nom)}
                <tr><td>{u.nom}</td><td>{armures[u.armure]}</td><td>{u.attaque}</td><td>{u.vise}</td></tr>
              {/each}
            </tbody>
          </table>
          <p><i>Pas encore dans le jeu</i> : les unités Héros de l’Essaim et l’attaque Sorts. Les photos des unités de l’Essaim (des insectes) sont provisoires.</p>
        </article>
        <article id="wiki-tourelles">
          <h4>Tourelles<small>D904 · D941 · D972 · D1326</small></h4>
          <p>Une seule catégorie, contre le sol et l’air, et six familles, une par type d’attaque : T-Normal, T-Perçante, T-Siège, T-Magique, T-Chaos, T-Héros, chacune avec ses munitions (M-Normal…). Chaque famille existe en Gen I et Gen II, vendue par Defense Steel ; la <b>T-Magique Gen 0</b> est celle trouvée à l’arrivée. Elles se montent dans le Poste de combat d’un véhicule (plusieurs familles à la fois) ou se posent au Périmètre.</p>
          <p>Puissance et prix par génération : les mêmes pour toutes les familles. Au Périmètre, un tir tue déjà une unité de l’Essaim : la génération compte par la cadence, {tr.tirs.map((n) => n).join(' · ')} tirs par salve de la Gen 0 à la Gen II.</p>
          <table>
            <thead><tr><th></th><th>Famille</th><th>Attaque</th><th>Vise</th><th>Puissance (Gen 0 à II)</th><th>Prix (Gen I et II)</th></tr></thead>
            <tbody>
              {#each tr.famille.filter((f) => garde(f.id, familles[f.id], attaques[f.attaque])) as f (f.id)}
                <tr>
                  {@render vignette(photoObjet(`tourelle_${f.id}`))}
                  <td>{familles[f.id] ?? f.id}<br /><span class="id">tourelle_{f.id}_…</span></td><td>{attaques[f.attaque]}</td>
                  <td>{armes.contre_tous}</td>
                  <td>{tr.puissance.map((p, g) => (g === 0 && !f.vieux_stock ? '—' : nombre(p))).join(' / ')}</td>
                  <td class="petit">{tr.achat.map((p) => nombre(p)).join(' / ')} TX</td>
                </tr>
              {/each}
            </tbody>
          </table>
        </article>
        <article id="wiki-munitions">
          <h4>Munitions des tourelles<small>D1435 · D1792 · D1799 · D2018 · D2024</small></h4>
          <p>Contre une horde, un nid ou un camp, une flotte ne compte que si elle peut tirer : un véhicule avec une tourelle et ses munitions, une escouade avec une arme et les siennes (D1792).</p>
          <p>Toutes les tourelles tirent des munitions de leur famille : {c.flottes.tourelles.famille.map((f) => nomObjet(`munitions_${f.id}`)).join(', ')}. Une tourelle en prend {nombre(c.flottes.tourelles.munitions_kg)} kg par combat, que le véhicule attaque ou défende (D2077). Celles de la base les prennent dans le stockage du <b>Périmètre</b> (celles de l’Entrepôt ne servent pas ; un bouton du Périmètre y charge tout ce que l’Entrepôt en a ; un clic sur un type de munitions l’en retire), celles d’un véhicule dans son <b>Poste de combat</b> ({nombre(c.flottes.equipement.find((e) => e.id === 'veh_combat')?.munitions_kg ?? 0)} kg au niveau 1, plus avec son niveau ; le trop-plein voyage au Stockage) ; sans, elle ne tire pas. Décharger la flotte les laisse à bord. La fiche d’une munition ou d’une tourelle, à l’Entrepôt, mène au Quai pour la charger dans un véhicule ; sous le Poste de combat (ou l’Armement d’un Marine), la page du véhicule dit ce qu’il reste à bord (D1746). Les <b>Workers</b> les fabriquent à l’Assembleuse ; Defense Steel en vend aussi à la Métropole, plus cher ({nombre(c.flottes.tourelles.munitions_achat, 1)} TX / kg).</p>
          <p>Les tourelles Gen 0 trouvées à l’arrivée ont encore {nombre(c.depart.arrivee.munitions_magique_kg)} kg de M-Magique. Les bastions du front tirent des {nomObjet('munitions_normale')}, les mêmes que celles des colons : il n’existe pas de munitions sans type (D1799).</p>
        </article>
        <article id="wiki-imprevus">
          <h4>Imprévus<small>D1537</small></h4>
          <p>Un par jour réel (heure de Paris), montré quand le joueur revient dans le jeu : à l’ouverture de la page, ou après dix minutes d’absence. Jamais empilés : absent trois jours, il en trouve un. Il attend sans date limite. Aucun pendant la prise en main ni avant la première horde.</p>
          <p>{c.incidents.incident.length} imprévus, deux ou trois réponses chacun. Le prix, le gain et les chances sont écrits sur le bouton ; une réponse au moins ne coûte rien. Un imprévu ne revient pas avant {c.incidents.souvenir} autres. Les montants en TX et en vrac montent de {pourcent(c.incidents.par_niveau * 100)} par niveau de bâtiment de la colonie.</p>
          <p>Le tirage est fait par le serveur au moment de la réponse. Chiffres dans <b>donnees/incidents.toml</b>, textes dans <b>fr.json</b> (jeu.incidents). PROVISOIRE.</p>
        </article>
        <article id="wiki-toxine">
          <h4>Quête de la toxine<small>D1588 · D1589 · D1545</small></h4>
          <p>Une quête secondaire, chez Preum’s et dans la voie « {textes.jeu.carnet.voies.defendre} » du carnet. Le colon charge une dose de toxine avec une flotte, la porte à un nid et la verse. Le nid se réveille {nombre(c.missions.toxine.reveil_s / 60)} minutes plus tard, et sa horde marche sur sa base. <b>Rien n’est payé</b>, ni avant ni après : il se défend avec ce qu’il a, ou il n’y va pas.</p>
          <ul>
            {#each c.missions.mission.filter((m) => m.toxine) as m (m.id)}
              <li><b>{(textes.jeu.missions as Record<string, { titre: string }>)[m.id].titre}</b> : {nombre(m.poids_kg)} kg ; {{ petit: 'la plus jeune des couvées proches de la base', front: 'la couvée qui presse le bastion le plus abîmé', mere: 'le grand nid' }[m.toxine!.nid]} ; {m.toxine!.force > 0 ? `horde de force ${nombre(m.toxine!.force, 1)}, la même pour tous` : 'une horde à la taille de la base, comme celle du jour'} ; +{nombre(m.toxine!.reputation)} de réputation.</li>
            {/each}
          </ul>
          <p>L’étape est faite quand la horde est repoussée, ou anéantie en route par une flotte ; sinon, la dose est à reporter. Les trois étapes faites, la dernière dose se reporte toutes les {nombre(c.missions.toxine.repos_h)} h. Les chances de la base sont écrites sur la carte de la quête et au-dessus du bouton « {textes.jeu.toxine.verser_ici} ».</p>
          <p>Les unités sortent du vrai stock du nid. La toxine les rend folles : elles courent {nombre(c.missions.toxine.course)} fois plus vite qu’une horde qui marche, et arrivent {nombre(c.missions.toxine.trajet_max_h)} h après leur départ au plus tard. Une seule horde à la fois ; elle compte comme l’attaque du jour. Pendant {nombre(c.missions.toxine.repit_h)} h, ce nid ne frappe plus son bastion. Chiffres dans <b>donnees/missions.toml</b>. PROVISOIRE.</p>
        </article>
        <article id="wiki-missiles">
          <h4>Missiles<small>D982 · D1816 · D1818 · D1844 à D1846</small></h4>
          <p>Le <b>Lance-missiles</b> de la colonie (kit réservé aux Raiders et aux Supports) tire des missiles faits à l’Assembleuse, <b>longue distance</b> pour le Raider, <b>courte distance</b> pour le Support, en deux générations : Gen I (puissance {nombre(c.flottes.combat.missiles.puissance[0])}) et Gen II (puissance {nombre(c.flottes.combat.missiles.puissance[1])}). Le joueur choisit celle qui part ; une salve est d’une seule génération. Dans le replay, elles se ressemblent.</p>
          <p>Quand la colonie est attaquée, chaque missile chargé part au début du combat sur l’ennemi debout le plus solide ({c.flottes.combat.missiles.puissance.map((p) => nombre(p)).join(' / ')} points de dégâts selon la génération, attaque {attaques[c.flottes.combat.missiles.attaque]}) ; il ne rate pas. Contre une horde, aucun ne part depuis les tranchées (D2061). Ceux qui visent une colonie ou une structure de l’État peuvent être arrêtés par son <b>système contre-mesure</b> (articles à part). Missiles tirés et contre-mesures parties sont perdus.</p>
        </article>
        <article id="wiki-equilibre">
          <h4>Équilibrage des classes<small>D1108 · D1111</small></h4>
          <p>Un banc du moteur fait combattre chaque classe contre chacune, à budget égal (châssis, Poste de combat et propulsion au prix de Kaross, prix inchangés), sur plusieurs budgets, une fois tous au sol et une fois tous en l’air, et mesure aussi les dégâts faits à un bâtiment pour 10 000 TX. L’arme de bord tire un coup par tranche de {nombre(c.flottes.combat.points_par_tir)} points d’attaque : un gros châssis répartit ses tirs.</p>
          <p>Un test vérifie que chaque classe de combat gagne de 35 à 65 % de ses combats, avec une proie et un prédateur. Le <b>cycle</b> : l’Intercepteur (perçante, légère) bat le Chasseur ; le Chasseur (normale, légère) bat le Maraudeur et le Bombardier ; le Maraudeur (magique, moyenne) bat le Destroyer et le Cuirassé ; le Destroyer (perçante, lourde) bat l’Intercepteur et le Chasseur ; le Cuirassé (siège, lourde) bat l’Intercepteur, le Chasseur et le Destroyer ; le Bombardier (siège, moyenne) est l’anti-infrastructure (cadence 1,2, 110 PV, sans point de défense ; pour son prix, il fait plus que le Cuirassé contre le Fortifié).</p>
          <p>Le Siège <b>ne tire pas en l’air</b> : en l’air, le Bombardier et le Cuirassé ont besoin d’une escorte. Le Furtif, l’Éclaireur et le Porte-vaisseaux ne sont pas faits pour combattre.</p>
        </article>
        <article id="wiki-structures">
          <h4>Modèle commun des structures<small>D1112 · D1125 · D1151 · D1152 · D1193</small></h4>
          <p>Une colonie, une couvée, un bastion, un Superviseur, une Métropole, la Capitale et un camp du marché noir se battent comme un véhicule. Chacune est <b>Fortifiée</b>, a des <b>points de défense</b> (chacun vaut {nombre(c.flottes.combat.blindage_point_chassis)} de blindage, comme ceux d'un châssis), une <b>santé</b> (en véhicules de référence de {nombre(c.flottes.combat.pv_reference)} PV) et des <b>tourelles</b>, qui font sa puissance.</p>
          <p>Ses points et sa santé montent avec son <b>niveau</b> : la somme des niveaux de ses bâtiments (la colonie : ceux du colon ; la couvée : ses cinq bâtiments, qui grandissent à tour de rôle et montent jusqu’au niveau {c.flottes.combat.niveau_batiment_max} comme ceux des Terrans ; sa force au combat s’arrête au niveau 25 pour l’instant ; un bastion, un Superviseur avec son Radar, une Métropole et la Capitale : leurs bâtiments d'État dans leur région ou leur ville, au combat comme sur leur page).</p>
          <p>Toutes, terranes ou zergs, ont le même modèle : le type de défense Fortifiée, des points de défense et des PV, ceux de la structure entière (pas de chaque bâtiment). Sa fiche ne garde que l’essentiel : une attaque, ou « Mixte » s’il y en a plusieurs (le détail au survol). La hiérarchie : Capitale &gt; Métropole &gt; bastion = couvée &gt; Superviseur &gt; colonie &gt; marché noir.</p>
          <p>Pas de plafond par attaque, chacune perd ce que le combat lui ôte, mais leur santé est telle qu'une flotte forte (8 Cuirassés) n'ôte qu'environ 10 % d'un Superviseur, 5 % d'une Métropole, 3 % de la Capitale : il faut l'attaque commune de plusieurs colons. La couvée garde ses blessures d'un colon à l'autre ; ses hordes restées chez elle la défendent avec ses tourelles.</p>
          <p>Le nid d'un bastion infecté reste à la portée d'une flotte assez forte. Chaque fiche montre ce résumé : niveau, puissance, blindage, défense, attaque, PV, état.</p>
          <table>
            <thead><tr><th>Structure</th><th>Niveaux</th><th>Points de défense</th><th>Blindage</th><th>Santé (véh. de réf.)</th><th>Tourelles</th></tr></thead>
            <tbody>
              {#each c.flottes.combat.structures as s (s.id)}
                <tr>
                  <td>{nomsStructures[s.id] ?? s.id}</td>
                  <td>{s.niveaux[0]} → {s.niveaux[1]}</td>
                  <td>{nombre(s.defense[0])} → {nombre(s.defense[1])}</td>
                  <td>{pourcent(arretStructure(s.defense[0]))} → {pourcent(arretStructure(s.defense[1]))}</td>
                  <td>{nombre(s.pv[0])} → {nombre(s.pv[1])}</td>
                  <td>{s.tourelles.length > 0 ? s.tourelles.map(nomObjet).join(', ') : (sourcesTourelles[s.id] ?? '—')}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        </article>
        <article id="wiki-attaque-structure">
          <h4>Attaquer une infrastructure<small>D1110 · D1112 · D1125 · D1127 · D1160 · D1167 · D1181 · D1463 · D1827</small></h4>
          <p><b>Attaquer une infrastructure</b> (un Superviseur, un fort, une Métropole, la Capitale, un bastion) est un vrai combat : la structure se bat avec le <b>modèle commun des structures</b> : Fortifiée, ses points de défense et sa santé à son niveau, ses tourelles qui la défendent et tombent d'abord ; les véhicules encaissent leurs tirs. Une attaque lui ôte ce que le combat lui prend (sans plafond) ; elle se répare seule de {nombre(c.flottes.combat.sabotage.reparation_pct_h, 2)} points par heure (100 % en 24 h), plus vite avec ses bâtiments d'État, et bien plus vite avec les robots de son <b>Chantier</b>, qui posent ses plaques (un Superviseur, celles de sa gare, {nombre(c.flottes.combat.sabotage.plaques_par_pct, 1)} plaques par point).</p>
          <p>Sa gare part avec de quoi reprendre {nombre(c.flottes.combat.sabotage.plaques_reserve_pct)} points ; la Capitale lui en envoie par ses trains (au plus {nombre(c.flottes.combat.sabotage.plaques_par_lot)} par lot), après les bastions. Les Métropoles et la Capitale se réparent encore d'elles-mêmes.</p>
          <p><b>Infestée</b> : tombée à 0 %, elle est prise par une horde de l'Essaim en soutien sur elle et ne se répare plus ; une flotte armée de sa planète, envoyée en soutien, la <b>désinfecte</b> sur place en détruisant cette horde et son cœur (un vrai combat, comme au bastion infecté) ; elle se répare ensuite. L'infection se réduit par morceaux, flotte après flotte (chacune se bat contre ce qu'il en reste ; sous {nombre(c.capitale.desinfection.reste_min_pct)} points, les restes s'enfuient).</p>
          <p>Désinfectée, le Trésor paie une prime ({nombre(c.capitale.desinfection.superviseur_tx)} TX pour un Superviseur, {nombre(c.capitale.desinfection.metropole_tx)} pour une Métropole, {nombre(c.capitale.desinfection.capitale_tx)} pour la Capitale, dans la limite de sa caisse), partagée selon la part d'infection que chaque colon a enlevée. Le Siège y fait le plus de dégâts (×1,5 contre le Fortifié), le Bombardier surtout pour son prix.</p>
          <p><b>En route</b> (D1827) : l’attaque roule jusqu’à sa cible et se joue à l’arrivée. Repérée comme un raid, elle s’affiche sur la carte avec son heure d’arrivée ; on peut l’intercepter, ou envoyer une flotte défendre la structure. L’attaquant peut faire demi-tour. NNN n’en parle qu’après le combat.</p>
          <p><b>Rapport</b> : l’attaque compte parmi les 5 derniers combats gardés, avec son replay ; l’Historique y mène. L’attaquant et les colons venus défendre la voient, chacun de son côté. Ni Expérience ni fait d’armes.</p>
        </article>
        <article id="wiki-rapports">
          <h4>Rapports de combat<small>D608 · D1448 · D1479</small></h4>
          <p>La base garde ses cinq derniers combats. Un rapport pas encore ouvert est <b>nouveau</b> : il s’annonce dans le visiophone sur toutes les pages, et l’onglet replié en porte le compte. L’ouvrir le marque comme lu, sur tous les appareils du compte.</p>
          <p>Chaque rapport dit d’abord ce que le combat a rapporté : la biomasse des bêtes tuées, les débris métalliques d’un assaillant, le pillage, le minerai repris, la prime ; et ce qu’un pillard a pris.</p>
        </article>
        <article id="wiki-raids">
          <h4>Raids<small>D35 · D673 · D980 · D1135 · D1173 · D1426 · D1452 · D1869</small></h4>
          <p>Une flotte armée en escale sur une autre planète raide une colonie, sans condition de grade. À l’abri (D2044) : la prise en main, puis {nombre(c.flottes.combat.raid.abri_debut_s / 3600)} h, ou jusqu’à la première attaque du colon contre une autre planète ; et les vacances. Les missiles suivent la même règle. Après {c.flottes.combat.raid.reussis_max} raids réussis d’affilée contre la même colonie, l’assaillant attend {duree(c.flottes.combat.raid.pause_s)}. La <b>minute du train</b> ({nombre(c.flottes.combat.raid.fenetre_s)} s) démarre au <b>premier passage</b> : d’autres colons (ou les mêmes, si leur flotte n’est pas à 0 %) enchaînent ; chaque passage trouve les tourelles et les gardes à l’état de la base, donc affaiblis par les précédents. Sous {nombre(c.flottes.combat.raid.seuil_pillage_pct)} % on pille le minerai (plus la base est bas et plus la flotte est en forme, plus on emporte), au plus {nombre(c.flottes.combat.raid.plafond_pillage_pct)} % du stock pour tout le train.</p>
          <p>Base à 0 % à la fin de la minute : les <b>forces de sécurité</b> de la planète la tiennent {nombre(c.flottes.combat.raid.securisee_s / 3600)} h et mettent à 0 % toute flotte qui arrive.</p>
          <p><b>Débris</b> : les véhicules de l’assaillant laissent à la base attaquée des débris de fer et de cuivre, {pourcent(100 * Object.values(c.flottes.combat.raid.debris_par_kg).reduce((n: number, q) => n + (q ?? 0), 0))} de leur masse pour 100 % d’état perdu, dans la place libre de l’Entrepôt.</p>
          <p><b>Retour chargé</b> : le pillard qui a pillé rentre à son escale, ralenti par le minerai volé ; en route, on peut encore lui couper la route. Mis à 0 %, il perd tout ; le minerai volé qu’il portait va à l’intercepteur, dans la place libre de sa soute (le reste est perdu). Arrivé à l’escale, il peut sauter chez lui.</p>
          <p><b>Interception</b> : la prime sur la tête du pillard va à l’intercepteur qui le touche et reste debout ; si les deux flottes tombent à 0 %, le raid est évité mais rien n’est payé. Un pillard repéré qui vise la base est annoncé par l’Aide de camp sur toutes les pages.</p>
        </article>
        <article id="wiki-detection">
          <h4>Détection des étrangers<small>D326 · D601 · D673 · D844 · D851 · D852 · D893 · D936 · D1010 · D1138 · D1329</small></h4>
          <p>Les Superviseurs voient à {nombre(c.flottes.combat.sabotage.rayon_u / 10)} km, mais seulement en ligne de vue depuis leur antenne : les montagnes cachent ce qui est derrière elles (sur 15 km au plus) ; une flotte aérienne vole à 3 000 m, plus haut au-dessus des sommets, et se cache moins qu’une flotte au sol. Une flotte d’une autre planète qu’un Superviseur en service a en vue a une chance d’être repérée, tirée une fois par Superviseur et par passage, selon le <b>Radar</b> du Superviseur.</p>
          <p>La planète est divisée en <b>régions</b>, une par Superviseur ; une base ou un bastion est de la région du Superviseur le plus proche. Le Radar de tous les Superviseurs d’une région part du niveau {c.flottes.combat.sabotage.radar_depart} ({pourcent(c.flottes.combat.sabotage.reperage_pct)}) ; chaque projet « Radars des Superviseurs » financé à la Capitale pour cette région le monte de {c.flottes.combat.sabotage.radar_par_projet} niveaux, jusqu’au niveau {c.flottes.combat.sabotage.radar_max} ({pourcent(c.flottes.combat.sabotage.reperage_max_pct)} : il reste toujours une chance d’échapper).</p>
          <p>Le Radar de la région de la base donne aussi la détection de l’exotique au retour des flottes. Repérée, elle est signalée : le sonar la montre et on peut l’intercepter ; un pillard caché ne s’intercepte pas. Après un saut, la flotte se pose à un point tiré au hasard sur la planète : posée, personne ne la voit ; elle n’est repérable qu’en volant jusqu’à la Métropole.</p>
          <p><b>Chaque vaisseau</b> voit aussi autour de lui : de 1,5 à 3,5 km selon le type, deux fois plus avec un Radar dans l’Atelier du véhicule (le même objet qu’au Commandement) ; un pillard qui passe dans ce rayon (arrêt, route, ou trajets qui se croisent, même s’il va plus vite) est vu, reste suivi, et s’intercepte. Aucune alerte n’est donnée aux habitants ; la prime sur la tête d’un pillard vient d’un délit (raid, sabotage).</p>
          <p>Une flotte <b>au sol</b> dans la forêt dense de la saison est cachée aux radars des Superviseurs.</p>
        </article>
        </section>
      {/if}
      {#if montre('commerce')}
        <section class="chapitre" id="wiki-chapitre-commerce">
        <h3>Métropoles et commerce</h3>
        <article id="wiki-planetes">
          <h4>Planètes et exotiques<small>D282 · D287 · D852 · D1141</small></h4>
          <img class="banniere" src={IMAGES.metropole} alt="" loading="lazy" />
          <p>{c.metropole.planete.length} planètes, chacune avec 3 Métropoles (noms différents) et 1 Capitale. Chaque planète a son minerai exotique (40 % de chaque roche) : il se vend aux Métropoles de sa planète, {nombre(ex.chez_soi_tx, 2)} TX/kg ; on peut aussi vendre aux Métropoles de sa planète l’exotique des autres. Le prix de l’exotique venu d’ailleurs a un cours qui suit le stock S de la Métropole : {nombre(ex.ailleurs_tx, 2)} × {nombre(ex.stock_moitie_kg / 1000)} t / ({nombre(ex.stock_moitie_kg / 1000)} t + S), jamais sous {nombre(ex.plancher_tx, 2)} TX/kg ; chaque Métropole en écoule {pourcent(ex.ecoulement_pct_h)} par heure.</p>
          <p>Le stock est commun à tous les colons. Un vendeur venu d’une autre planète se pose à un point tiré au hasard sur la planète, puis vole jusqu’à la Métropole.</p>
          <table>
            <thead><tr><th></th><th>Planète</th><th>Exotique</th><th>Métropoles</th></tr></thead>
            <tbody>
              {#each c.metropole.planete.filter((p) => garde(p.id, p.exotique, nomObjet(p.exotique))) as p (p.id)}
                <tr>{@render vignette(photoObjet(p.exotique))}<td>{p.id}</td><td>{nomObjet(p.exotique)}</td><td class="petit">{p.villes.map(nomVille).join(', ')}</td></tr>
              {/each}
            </tbody>
          </table>
          <table>
            <thead><tr><th>Stock de la Métropole</th>{#each [0, 5000, 10000, 20000, 40000] as s (s)}<th>{nombre(s / 1000)} t</th>{/each}</tr></thead>
            <tbody>
              <tr><td>Prix de l’exotique d’ailleurs</td>{#each [0, 5000, 10000, 20000, 40000] as s (s)}<td>{nombre(prixAilleurs(s), 2)} TX/kg</td>{/each}</tr>
            </tbody>
          </table>
          <table>
            <thead><tr><th>Métropole de Teide</th><th>Acheteur du minerai</th><th>Délai de livraison</th><th>Course</th></tr></thead>
            <tbody>
              {#each c.metropole.ville as v (v.id)}
                <tr><td>{nomVille(v.id)}</td><td>{compagnies[v.acheteur]?.nom ?? v.acheteur}</td><td>{Math.round(v.delai_s / 60)} min</td><td>{v.course_tx} TX</td></tr>
              {/each}
            </tbody>
          </table>
          <p><b>Systèmes</b> : une planète accueille au plus {nombre(c.metropole.peuplement.colons_max)} colons, un par emplacement. Une colonie sans action depuis {nombre(c.metropole.peuplement.abandon_s / 86400)} jours ne compte pas. Les planètes vont par systèmes de trois ({c.metropole.peuplement.systemes.map((s) => s.map((p) => (textes.jeu.planetes as Record<string, string>)[p] ?? p).join(', ')).join(' ; ')}) ; un nouveau colon s’installe dans le système ouvert, sur la planète de son choix si elle n’est pas pleine, sinon sur la moins peuplée. Quand les trois planètes d’un système sont pleines, on bascule sur le suivant.</p>
        </article>
        <article id="wiki-compagnies">
          <h4>Compagnies</h4>
          <table>
            <thead><tr><th>Compagnie</th><th>Métier</th><th>Vend</th><th>Rachète</th></tr></thead>
            <tbody>
              {#each Object.entries(compagnies).filter(([id, x]) => garde(id, x.nom, x.metier)) as [id, x] (id)}
                {@const articles = c.metropole.article.filter((a) => a.compagnie === id)}
                <tr><td>{x.nom}<br /><span class="id">{id}</span></td><td class="petit">{x.metier}</td><td class="petit">{articles.filter((a) => a.achat !== undefined).map((a) => nomObjet(a.objet)).join(', ') || '—'}</td><td class="petit">{articles.filter((a) => a.vente !== undefined).map((a) => nomObjet(a.objet)).join(', ') || '—'}</td></tr>
              {/each}
            </tbody>
          </table>
        </article>
        <article id="wiki-regles-prix">
          <h4>Taxes, cours et LePlein<small>D582 · D644 · D738 · D741 · D750 · D858 · D1128 · D1145 · D1176 · D1435 · D1444 · D1788 · D1790</small></h4>
          <p>La taxe de l’Imperium prend 20 % sur les ventes et 10 % sur le combustible, pour le Trésor public. Ce que le joueur paie est arrondi au TX inférieur.</p>
          <p>La zone industrielle ne vend que la <b>Gen I</b> (robots, pompes, chaudières, turbines, tourelles) : la suite est fabriquée par la ligue Worker (sauf la Gen II de secours, voir « Générations et plans »).</p>
          <p><b>Cours du jour</b> : le prix de ces catégories bouge d’au plus {nombre(c.metropole.cours.amplitude_pct)} % autour de sa base, avec un nouveau cap toutes les {duree(c.metropole.cours.periode_s)}, le même pour tous dans une Métropole : {c.metropole.cours.categories.map((x) => (categories[x] ?? x).toLowerCase()).join(', ')}. Les autres gardent leur prix.</p>
          <p><b>LePlein</b> : son contrat ({nombre(c.metropole.leplein.contrat_tx)} TX, {c.metropole.leplein.contrat_jours} jours) livre du carburant dès que la réserve passe sous {nombre(c.metropole.leplein.seuil_pct)} % de la capacité de la Centrale.</p>
          <p><b>Kasstou</b> enlève aussi les déchets ({c.recyclage.enleve.map((o) => nomObjet(o)).join(', ')}, {nombre(c.recyclage.enlevement_kg_tx, 1)} TX le kg) ; la ferraille, il la reprend, et le contrôleur de la Capitale la compte toujours comme déchet gardé à la base. Il ne revend rien d’occasion (D2021).</p>
          <p><b>Agency</b> ne vend que les bâtiments en kit, et ne montre pas ceux réservés à une autre ligue (D2025) ; <b>LePlein</b> les combustibles et l’eau. Les autres suivent leur bâtiment (tableau ci-dessous) : <b>Kaross</b> ne vend que des véhicules et ce qui se pose dessus, l’équipement des Marines est chez Open Security.</p>
        </article>
        <article id="wiki-entreprises">
          <h4>Qui fournit quel bâtiment<small>D1788 · D1789 · D1790 · D1798 · D2020</small></h4>
          <p>Une entreprise liée à un bâtiment prend sa couleur et son symbole, et vend ce dont il a besoin. Sans bâtiment, elle reste sans couleur.</p>
          <p>Celle d’un bâtiment réservé à une ligue ne se montre qu’à cette ligue, ou à qui a le bâtiment. Ce dont tout le monde a besoin (plaques, fil, faisceaux) est chez Bricolr.</p>
          <p>Elle est <b>en gris</b> tant que la colonie n’a pas ce bâtiment, mais reste ouverte ; LePlein, l’acheteur de minerai et la casse sont toujours allumés. Un <b>point lumineux</b> marque celle qui vend ce qui manque en ce moment (combustible, étage vide d’une ligne, munitions, robot, CPU, pièces d’une commande, denrées, équipement d’un véhicule), sauf si un cargo l’apporte déjà ; l’article passe devant dans la vitrine. Un objet qui s’achète porte partout la marque de son bâtiment.</p>
          <table>
            <thead><tr><th>Bâtiment</th><th>Entreprise</th><th>Rôle</th></tr></thead>
            <tbody>
              {#each ENSEIGNES.filter((e) => e.batiment) as e (e.id)}<tr><td style:color={e.vif}>{textes.jeu.batiments[e.batiment!].nom}</td><td>{(textes.jeu.compagnies as Record<string, { nom: string; metier: string }>)[e.id].nom}</td><td>{(textes.jeu.compagnies as Record<string, { nom: string; metier: string }>)[e.id].metier}</td></tr>{/each}
            </tbody>
          </table>
        </article>
        <article id="wiki-open-security">
          <h4>Contrats d’Open Security</h4>
          <p>Ses gardes tiennent le Périmètre avec les tourelles : {nombre(c.securite.garde.puissance)} de puissance chacun, attaque {attaques[c.securite.garde.attaque]}, armure {armures[c.securite.garde.armure]}. Signer pendant un contrat en cours prolonge sa fin et garde le plus grand nombre de gardes.</p>
          <table>
            <thead><tr><th>Contrat</th><th>Gardes</th><th>Durée</th><th>Prix</th></tr></thead>
            <tbody>
              {#each c.securite.contrat as k (k.id)}<tr><td>{(textes.jeu.open_security.contrats as Record<string, { nom: string }>)[k.id]?.nom ?? k.id}</td><td>{k.gardes}</td><td>{nombre(k.duree_h)} h</td><td>{nombre(k.prix_tx)} TX</td></tr>{/each}
            </tbody>
          </table>
        </article>
        <article id="wiki-commande">
          <h4>Commande du jour<small>D750 · D751 · D1576</small></h4>
          <p>Chaque jour à {cmd.publication_h} h (UTC), la <b>Capitale</b> de chaque planète publie chez Preum’s une <b>commande de {cmd.par_capitale} minerais</b>, valable {Math.round(cmd.periode_s / 3600)} h (provisoire) : au moins un minerai rare, les autres de volume, jamais deux jours de suite le même. Quantité de chacun : {cmd.bases} bases × {cmd.heures} h × une ligne de {nombre(cmd.ligne_kg_h)} kg/h sur la roche la plus riche. Prix : {nombre(cmd.facteur_volume, 1)} × le rachat de Sellr (volume), {nombre(cmd.facteur_rare, 1)} × (rare).</p>
          <p>La commande se livre <b>en entier</b>, tous ses minerais dans un seul cargo jusqu’à la Capitale (la taxe de la vente s’applique) : le <b>premier colon</b> qui la livre la remporte, elle est ensuite fermée jusqu’à la suivante. Le Canal Radio annonce la publication, puis la commande remportée. Elle ne paraît dans « À faire ici » que si ce qui manque à la base sort de son Excavation en 24 h ; sur sa page, elle reste ouverte à tous.</p>
          <table>
            <thead><tr><th></th><th>Volume</th></tr></thead>
            <tbody>
              {#each cmd.volume as o (o)}<tr>{@render vignette(photoObjet(o))}<td>{nomObjet(o)}</td></tr>{/each}
            </tbody>
          </table>
          <table>
            <thead><tr><th></th><th>Rares</th></tr></thead>
            <tbody>
              {#each cmd.rares as o (o)}<tr>{@render vignette(photoObjet(o))}<td>{nomObjet(o)}</td></tr>{/each}
            </tbody>
          </table>
        </article>
        <article id="wiki-missions">
          <h4>Missions de Preum’s</h4>
          <table>
            <thead><tr><th>Id</th><th>Niveau</th><th>Prime</th><th>Charge</th><th>Charbon</th></tr></thead>
            <tbody>
              {#each c.missions.mission.filter((m) => garde(m.id)) as m (m.id)}
                <tr><td class="id">{m.id}</td><td>{m.niveau}</td><td>{nombre(m.prime_tx)} TX</td><td>{nombre(m.poids_kg)} kg</td><td>{nombre(m.charbon_kg)} kg</td></tr>
              {/each}
            </tbody>
          </table>
        </article>
        <article id="wiki-mines">
          <h4>Mines industrielles<small>D989 · D994 · D1154 · D1157</small></h4>
          <p>Près de Superviseurs, un octogone noir à bloc blanc, visible en K42. Une flotte à quai y achète leur roche brute, 100 kg à la fois, plus cher que le rachat de Sellr. Chaque roche a un stock de {nombre(c.capitale.mine_stock.max_kg)} kg partagé par la planète, qui revient de {nombre(c.capitale.mine_stock.refait_kg_h)} kg par heure : {c.capitale.mine.filter((m) => !m.ferme && !m.sorte).map((m) => m.article.map((a) => `${nomObjet(a.objet)} ${nombre(a.prix_tx, 1)} TX/kg`).join(', ')).join(' ; ')}.</p>
          <p><b>Robots d’État</b> : {c.capitale.mine_stock.robots?.robots ?? 0} par mine, {nombre(c.capitale.mine_stock.robots?.robot_kg_h ?? 0)} kg/h chacun, sur {c.capitale.mine_stock.robots?.postes ?? 0} postes. Jusqu’à {c.capitale.mine_stock.robots?.optimal_par_poste ?? 0} robots par poste, chacun fait tout son débit ; le suivant n’en fait que {pourcent((c.capitale.mine_stock.robots?.rendement_surplus ?? 0) * 100)}, puis plus rien au-delà de {c.capitale.mine_stock.robots?.max_par_poste ?? 0}. Ce que paient les colons va au <b>Trésor</b> de la planète ; tout est inscrit au registre de l’État. Les mines ne livrent pas la Capitale.</p>
        </article>
        <article id="wiki-fermes">
          <h4>Fermes hydroponiques<small>D1104</small></h4>
          <p>Les <b>fermes hydroponiques</b>, elles aussi près de Superviseurs (un hexagone noir à liseré vert et une pousse, visible en K42) : chacune vend un <b>fruit ou un légume de saison</b>, 100 kg à la fois, à une flotte à quai ; chaque saison (chaque lundi) apporte de nouveaux produits, et hors saison la ferme ne le vend pas. Stock de {nombre(c.capitale.ferme_stock.max_kg)} kg par produit, partagé par la planète, qui revient de {nombre(c.capitale.ferme_stock.refait_kg_h)} kg par heure. Sellr les rachète à la Métropole.</p>
          <table>
            <thead><tr><th>Ferme</th>{#each ['printemps', 'ete', 'automne', 'hiver'] as s (s)}<th>{(textes.jeu.planete.saisons as Record<string, string>)[s]}</th>{/each}</tr></thead>
            <tbody>
              {#each c.capitale.mine.filter((m) => m.ferme) as m (m.id)}
                <tr>
                  <td>{(textes.jeu.planete.mines as Record<string, string>)[m.id] ?? m.id}</td>
                  {#each ['printemps', 'ete', 'automne', 'hiver'] as s (s)}
                    {@const a = m.article.find((x) => x.saison === s)}
                    <td>{a ? `${nomObjet(a.objet)} · ${nombre(a.prix_tx, 1)} TX/kg` : '—'}</td>
                  {/each}
                </tr>
              {/each}
            </tbody>
          </table>
        </article>
        <article id="wiki-iris">
          <h4>Hyperespace<small>D1563 · D1849</small></h4>
          <p><b>Hyperespace</b> : sur la page d’une flotte, ce bouton est à côté de « Voir sur la carte ». Il ouvre les destinations. Grisé, il dit pourquoi quand on le touche : rien à bord ne vole, un Logistique, une station, ou la flotte est en route.</p>
          <p><b>Saut court</b> (D1563) : les planètes tournent autour d’Hélia, et la vue Espace les montre à leur vraie place. La durée d’un saut est la distance entre les deux planètes au moment du départ. Quand elles se croisent, le saut est court : {duree(fenetreSaut('aliare', 0)?.mini ?? fenetreSaut('teide', 0)?.mini ?? 0)} au plus près, contre 2 à 3 h quand l’étoile les sépare. Teide croise Aliare toutes les 22 h et Celean toutes les 26 h ; Aliare et Celean se croisent toutes les 12 h, d’un peu plus loin. La fenêtre dure 3 à 4 h et se décale chaque jour : c’est le moment de partir piller, ou de se méfier. Le bouton Hyperespace de la flotte passe alors au vert. Dans la vue Espace, rien ne paraît d’avance (D1566) : le bouton « Sauts courts », à côté des systèmes, ouvre la liste des planètes voisines avec leur prochaine fenêtre et trace l’arc vert vers celles qui passent tout près.</p>
          <p>L’<b>Iris</b> de la Capitale est fermée (Preda, 24/12) : elle n’est plus sur la carte. Un véhicule Logistique ne quitte donc pas sa planète.</p>
        </article>
        <article id="wiki-bourse">
          <h4>Bourse<small>D983 · D996 · D1850 à D1858</small></h4>
          <p>Le métier du <b>Trader</b>. Un bâtiment en kit, vendu chez Agency aux seuls Traders. Chaque compagnie des Métropoles ({c.ligues.bourse.compagnie.length} cotées) a une action sur chaque planète, dans la monnaie de celle-ci.</p>
          <p><b>Les cours</b> : le serveur les change toutes les {duree(c.ligues.bourse.cloche_s)}, au hasard ; rien ne se calcule d’avance. Une compagnie a une valeur commune, dont chaque planète s’écarte de quelques pour cent (réglage : {nombre(c.ligues.bourse.ecart_pct)} %, plus l’effet des nouvelles) ; cet écart perd sa moitié en {nombre(c.ligues.bourse.ecart_demi_h)} h. Le tableau du Marché montre l’écart de chaque planète avec la moyenne des trois, monnaies comprises. L’<b>indice</b> d’une planète (le « S&amp;NP ») est la moyenne de ses {c.ligues.bourse.compagnie.length} grandes compagnies, en base 1 000 ; il s’achète aussi (D1856) : une action, une part égale de chacune, {nombre(c.ligues.bourse.fonds.dividende_pct, 1)} % de dividende par jour. C’est la voie facile.</p>
          <p><b>Les petites compagnies</b> (D1856) : une par Métropole, cotée sur sa seule planète, à {nombre(c.ligues.bourse.locales.prix)} l’action le jour où elle ouvre. Une grande revient toujours vers son prix ; une petite, non : elle suit un élan qui dure quelques jours (il perd sa moitié en {nombre(c.ligues.bourse.locales.elan_demi_h)} h). À −{nombre(c.ligues.bourse.locales.faillite_pct)} %, elle fait <b>faillite</b> et rend {nombre(c.ligues.bourse.locales.liquidation_pct)} % de son dernier cours ; à +{nombre(c.ligues.bourse.locales.rachat_pct)} %, elle est <b>rachetée</b>, avec {nombre(c.ligues.bourse.locales.prime_pct)} % de prime. Les actions sont payées d’office, une autre compagnie ouvre dans la ville, et NNN l’annonce à toute la planète (D1857). Elle est dite « fragile » à −{nombre(c.ligues.bourse.locales.fragile_pct)} %, « convoitée » à +{nombre(c.ligues.bourse.locales.convoitee_pct)} %. Pas de dividende ; un ordre y pèse plus que sur une grande. Une attaque sur sa Métropole, ou sur un Superviseur ou un bastion dont elle est la plus proche, la fait baisser {nombre(100 * c.ligues.bourse.locales.fait_chance)} fois sur 100, de {nombre(c.ligues.bourse.locales.fait_min_pct)} à {nombre(c.ligues.bourse.locales.fait_max_pct)} %.</p>
          <p><b>Les nouvelles</b> : environ {nombre(c.ligues.bourse.nouvelles_jour)} par jour et par planète ; {nombre(c.ligues.bourse.nouvelle_pct, 1)} % d’effet, {nombre(c.ligues.bourse.nouvelle_forte_pct, 1)} % pour une forte (deux flèches), dont {nombre(100 * c.ligues.bourse.nouvelle_choc)} % tout de suite et le reste en quelques heures.</p>
          <p><b>Les attaques</b> (D1854) : toucher une infrastructure de l’État, un Superviseur, un bastion ou une colonie peut faire bouger <b>une</b> compagnie sur cette planète, tirée au hasard, de {nombre(c.ligues.bourse.fait_min_pct, 1)} à {nombre(c.ligues.bourse.fait_max_pct, 1)} %. Par planète, le même genre de fait ne compte qu’une fois toutes les {nombre(c.ligues.bourse.fait_repos_h)} h, et une compagnie n’est touchée qu’une fois toutes les {nombre(c.ligues.bourse.fait_compagnie_repos_h)} h. Sur cent faits :</p>
          <table>
            <thead><tr><th>Fait</th><th>Effets possibles</th><th>Rien</th></tr></thead>
            <tbody>
              {#each c.ligues.bourse.fait as f (f.famille)}
                <tr>
                  <td>{FAITS_BOURSE[f.famille] ?? f.famille}</td>
                  <td>{f.suites.map((x) => `${nomCompagnie(x.compagnie)} ${x.hausse ? '▲' : '▼'} ${nombre(100 * x.chance)}`).join(' · ')}</td>
                  <td>{nombre(100 * (1 - f.suites.reduce((s, x) => s + x.chance, 0)))}</td>
                </tr>
              {/each}
            </tbody>
          </table>
          <p><b>Les caractères</b> (D1853), que les joueurs doivent deviner ; une rumeur en trahit un de temps en temps. Toutes les {nombre(c.ligues.bourse.seance_h)} h (0 h, 8 h, 16 h UTC), {nombre(100 * c.ligues.bourse.caractere_chance)} fois sur 100, la compagnie suit sa règle sur toutes les planètes, d’environ {nombre(c.ligues.bourse.caractere_pct, 1)} %, {nombre(c.ligues.bourse.caractere_max_pct, 1)} % au plus en tout (un tiers de plus pour les plus vives) :</p>
          <ul>
            {#each c.ligues.bourse.compagnie.filter((x) => x.caractere) as x (x.id)}
              <li><b>{nomCompagnie(x.id)}</b> : {(CARACTERES[x.caractere!] ?? '').replace('{autre}', nomCompagnie(x.regarde ?? ''))}</li>
            {/each}
          </ul>
          <p><b>Acheter et vendre</b> : au cours, plus ou moins les frais ({nombre(c.ligues.bourse.frais_pct, 1)} %, moins {nombre(10 * c.ligues.bourse.frais_par_niveau, 1)} tous les dix niveaux de la Bourse, jamais sous {nombre(c.ligues.bourse.frais_min_pct, 1)} %). Un gros ordre déplace le cours de son auteur (moins si sa Bourse est haute), et un peu celui des autres ; cet effet perd sa moitié en {nombre(c.ligues.bourse.poids_demi_h)} h. Le couper en morceaux n’y change rien, et deux colons qui s’entendent pour se renvoyer un cours y perdent toujours (D1855).</p>
          <p><b>Faire passer</b> des actions sur une autre planète prend le temps d’un saut qui part à cet instant, et coûte {nombre(c.ligues.bourse.passage_pct, 1)} % de leur valeur.</p>
          <p><b>Portefeuille</b> : {nombre(c.ligues.bourse.plafond_base_tx)} TX au prix de référence, plus {nombre(c.ligues.bourse.plafond_par_niveau_tx)} par niveau de la Bourse (la moitié passé le niveau {c.ligues.bourse.plafond_niveau_plein}). <b>Dividendes</b> : une action gardée 24 h verse {nombre(Math.min(...c.ligues.bourse.compagnie.map((x) => x.dividende_pct)), 1)} à {nombre(Math.max(...c.ligues.bourse.compagnie.map((x) => x.dividende_pct)), 1)} % de son prix de référence selon la compagnie, une fois par jour, à minuit UTC ; les plus calmes versent le plus. Une Bourse endormie (le colon a quitté la ligue) ne verse rien ; ses actions l’attendent (D1855).</p>
          <p><b>Ordres en attente</b> : {c.ligues.bourse.ordres_base}, plus un tous les {c.ligues.bourse.ordres_tous_les} niveaux. Le serveur les passe dès que le prix est atteint, même en l’absence du colon ; un achat impossible à payer attend encore. Une vente posée au moins 1 % sous le cours est un ordre de protection (D1858) : elle part si le cours tombe à ce prix.</p>
        </article>
        <article id="wiki-monnaies">
          <h4>Monnaies et change<small>D987 · D1446</small></h4>
          <p>Chaque planète a sa <b>monnaie</b>, au nom fait de sa première lettre et d’un x : {Object.entries(textes.jeu.monnaies).filter(([p]) => p !== 'px').map(([p, nom]) => `${nom} (${(textes.jeu.planetes as Record<string, string>)[p] ?? p})`).join(', ')} ; Thalys prend sa deuxième lettre, le T étant à Teide. Partout dans ce Wiki, « TX » est la monnaie de la planète du colon. Une monnaie vaut chaque jour un peu plus ou un peu moins d’un <b>Px</b>, la monnaie fixe de référence (environ {nombre(c.capitale.change.ecart_pct, 1)} % d’écart, qui perd sa moitié en {nombre(c.capitale.change.demi_h / 24)} jours). Le <b>Bureau de change</b> de la Capitale change la monnaie d’une planète contre celle d’une autre ou contre des Px, avec {nombre(c.capitale.change.frais_pct)} % de frais ; un Trader change à {nombre(c.capitale.change.frais_bourse_pct)} % dans sa Bourse. Les actions d’une autre planète se paient dans sa monnaie.</p>
        </article>
        <article id="wiki-prets">
          <h4>Prêts<small>D985 · D1191 · D1362 · D1419 · D1447 · D1714</small></h4>
          <p><b>Floresance</b>, à la Capitale, prête à tous les colons, un prêt à la fois, jusqu’à {nombre(c.capitale.prets.plafond_base_tx)} TX plus {nombre(c.capitale.prets.plafond_par_niveau_tx)} par niveau de la base ; elle propose {c.capitale.prets.propositions_pct.map((p) => `${nombre(p)} %`).join(', ')} de ce plafond (selon la taille de la colonie), <b>sans échéance</b>, au taux du jour ({nombre(c.capitale.prets.taux_pct, 1)} % de référence, qui s’en écarte chaque jour d’au plus {nombre(c.capitale.prets.variation_pct)} %) ; aucun autre prêt pendant la prise en main.</p>
          <p>À la fin de la prise en main, la horde repoussée, l’Aide de camp fait prendre le <b>crédit de développement</b> ({nombre(c.capitale.prets.depart_tx)} TX à {nombre(c.capitale.prets.depart_taux_pct)} %, sans échéance, une seule fois ; il ne compte pas dans « un prêt à la fois ») : de quoi enchaîner les premières améliorations, une Fonderie, un second véhicule (les abonnements de la Régie se prennent plus tard, une fois libre). {nombre(c.capitale.prets.part_ventes_pct)} % de chaque vente encaissée rembourse ({nombre(c.capitale.prets.depart_part_pct)} % pour le crédit de développement), le plus ancien prêt d’abord ; passé l’échéance d’un prêt de Trader, le reste dû prend {nombre(c.capitale.prets.penalite_pct)} % et toute vente y passe ; on peut aussi rembourser à la main.</p>
          <p>Un <b>Trader</b> qui a une Bourse prête aussi ses TX ({c.capitale.prets.trader_offres_max} offres au plus, jusqu’à {nombre(c.capitale.prets.trader_montant_max_tx)} TX, de {nombre(c.capitale.prets.trader_taux_min_pct)} à {nombre(c.capitale.prets.trader_taux_max_pct)} %, {c.capitale.prets.trader_jours_max} jours au plus) : ses offres paraissent chez Floresance, le montant quitte sa base dès l’offre, et les remboursements lui sont versés au fil des ventes de l’emprunteur.</p>
          <p><b>Assurance</b> : le Trader paie {nombre(c.capitale.prets.assurance_pct, 1)} % du prêt en l’offrant (rendus s’il retire l’offre), versés au Trésor quand le prêt est pris. Si l’emprunteur ne joue plus (colonie abandonnée ou compte supprimé, depuis {duree(c.metropole.peuplement.abandon_s)}), le Trésor rend au Trader le capital qui manque, sans l’intérêt et dans la limite de sa caisse. L’emprunteur doit toujours : ce qu’il rembourse à son retour va d’abord au Trésor.</p>
        </article>
        <article id="wiki-tiki">
          <h4>Tiki Bar<small>D751 · D1128</small></h4>
          <p>Ouvert de {tiki.regles.ouvre_h} h à {tiki.regles.ferme_h} h du matin, heure de Paris (été comme hiver) ; hors de ces heures, offrir est refusé. Les cadeaux sont des badges décoratifs payés en TX, un même cadeau à la même personne au plus une fois toutes les {Math.round(tiki.regles.delai_s / 3600)} h.</p>
          <table>
            <thead><tr><th>Cadeau du Tiki Bar</th><th>Prix</th></tr></thead>
            <tbody>
              {#each tiki.cadeau as k (k.id)}<tr><td>{cadeauxTiki[k.id]?.nom ?? k.id}</td><td>{nombre(k.prix_tx)} TX</td></tr>{/each}
            </tbody>
          </table>
        </article>
        <article id="wiki-loterie">
          <h4>PredaMillion<small>D1101 · D1102 · D1120</small></h4>
          <p><b>PredaMillion</b>, la loterie commune à toutes les planètes, au Tiki Bar : un ticket de {tiki.predamillion.choix} numéros de 1 à {tiki.predamillion.numeros_max} coûte {nombre(tiki.predamillion.prix_tx)} TX, {tiki.predamillion.tickets_semaine} tickets par semaine au plus. {nombre(tiki.predamillion.cagnotte_pct)} % du prix vont à une cagnotte unique pour tout Preda, le reste au Trésor public de la planète du joueur. Tirage chaque lundi à 20 h (heure réelle), annoncé par NNN sur toutes les planètes. Les numéros sont tirés au hasard à ce moment-là.</p>
          <p><b>Prix au Comptoir</b> (D2036) : de {nombre(c.metropole.regles.comptoir_prix[0], 1)} à {nombre(c.metropole.regles.comptoir_prix[1])} fois ce que vaut l’objet (à la vente ou neuf ; sinon ses matières, sinon son poids).</p>
          <p>Les rangs ({tiki.predamillion.choix}, puis un bon numéro de moins à chaque rang) se partagent {tiki.predamillion.rangs_pct.map((p) => nombre(p) + ' %').join(', ')} de la cagnotte, à parts égales entre leurs gagnants ; la part d’un rang sans gagnant est reportée à la semaine suivante. Un ticket gagne au plus {nombre(tiki.predamillion.gain_max_tx)} TX : la cagnotte n’est jamais gagnée, le reste est reporté. Le rang 1 vaut aussi le haut fait Légende.</p>
          <p>Les gains arrivent au prochain geste du gagnant. Chiffres provisoires (Q-K193).</p>
        </article>
        </section>
      {/if}
      {#if montre('ligues')}
        <section class="chapitre" id="wiki-chapitre-ligues">
        <h3>Ligues et trains</h3>
        <article id="wiki-ligues">
          <h4>Les cinq ligues<small>D944 · D1552</small></h4>
          <p>Le colon choisit la sienne à la Chambre de Commerce de la Capitale dès le Commandement <b>niveau {c.ligues.niveau_commandement}</b>, et peut en changer tous les {c.ligues.changement_jours} jours.</p>
          <table>
            <thead><tr><th>Ligue</th><th>Frais de port</th><th>Débit</th><th>Butin</th><th>Délai entre raids</th><th>Offert à l’adhésion</th></tr></thead>
            <tbody>
              {#each c.ligues.ligue.filter((l) => garde(l.id)) as l (l.id)}
                <tr><td>{fichesLigues[l.id]?.nom ?? l.id}</td><td>{l.frais_port_pct ? `−${nombre(l.frais_port_pct)} %` : '—'}</td><td>{l.debit_pct ? `+${nombre(l.debit_pct)} %` : '—'}</td><td>{l.butin_pct ? `+${nombre(l.butin_pct)} %` : '—'}</td><td>{l.delai_raid_pct ? `−${nombre(l.delai_raid_pct)} %` : '—'}</td><td class="petit">{l.cadeaux.map((k) => `${nombre(k.quantite)} ${nomObjet(k.objet)}`).join(', ') || '—'}</td></tr>
              {/each}
            </tbody>
          </table>
          <p>La cinquième ligue. « Trader finance, Worker crée, Logistique amène, Support protège, Raider attaque. » Les Superviseurs sont des gares ; le Logistic y fait rouler un train (une locomotive et des wagons, fabriqués par les Workers au Chantier) plus vite que tout véhicule.</p>
        </article>
        <article id="wiki-raider">
          <h4>Raider : attaquer et piller<small>D1800 à D1805 · D1816 · D1821 · D1822 · D1830 · D1831 · D1834 · D1837 · D1840 à D1842 · D1869</small></h4>
          <p>L’attaquant. Ses flottes portent <b>{nombre(c.metiers.raider.vehicules_pct)} % de véhicules de plus</b> que les places du Spatioport (arrondi au-dessus). Il vit du minerai exotique des autres planètes : en raid, il le charge d’abord, avant les autres minerais.</p>
          <p><b>Liste des cibles</b> (D1834) : sur la carte d’une autre planète, avec une flotte armée en escale, elle s’ouvre d’elle-même (au téléphone, par le bouton « Cibles ») : la cible de l’opération, les colonies, les mines qui ont de l’exotique, les huit structures de l’État les plus proches. Elle ne montre que ce que les fiches montrent déjà.</p>
          <p><b>Route tracée à la main</b> (D1840) : sur la fiche d’une cible (colonie ou structure de l’État), « Tracer la route » ouvre la carte. Toucher la carte pose une étape ({c.metiers.raider.route.etapes_max} au plus), la glisser la déplace, la toucher l’enlève, tirer sur le trait en ajoute une. Rien n’est calculé à sa place. La flotte garde son allure.</p>
          <p><b>Détecteur de radar</b> (D1837) : dans l’Atelier d’un véhicule (Gen I : {nombre(c.metiers.raider.detecteur[0].portee_u / 10)} km, {nombre(c.metiers.raider.detecteur[0].achat)} TX ; Gen II : {nombre(c.metiers.raider.detecteur[1].portee_u / 10)} km, {nombre(c.metiers.raider.detecteur[1].achat)} TX ; un Worker sait le fabriquer). Autour de la flotte en escale, la carte montre où les Superviseurs voient (rouge) et où personne ne voit (vert), et la chance d’être repéré par la route tracée. Il ne dit rien des plateformes du Support.</p>
          <p><b>Être repéré</b> (D1842) : la chance d’un Superviseur monte avec le chemin fait sous ses yeux ; elle est entière au bout de {nombre(c.flottes.combat.sabotage.pleine_vue_u / 10)} km.</p>
          <p><b>Couverture</b> (D1841) : au sol, les forêts, {c.dangers.sorte.filter((s) => s.couvert_sol_u > 0).map((s) => (dangers[s.id]?.nom ?? s.id).toLowerCase()).join(', ')} cachent une flotte ; en vol, {c.dangers.sorte.filter((s) => s.couvert_air_u > 0).map((s) => (dangers[s.id]?.nom ?? s.id).toLowerCase()).join(', ')}.</p>
          <p><b>Éclaireur</b> : avant un raid, une flotte armée en escale peut aller observer la colonie, par la même route. Elle ne tire pas : elle note l’état, le bouclier, les tourelles par type, les gardes, les véhicules et le stock (le minerai et l’exotique en ordre de grandeur), puis rentre à l’escale. Ce qu’elle a vu reste {duree(c.metiers.raider.eclaireur.garde_s)} sur la fiche de la colonie. En route, rien ne la distingue d’un raid : on peut l’intercepter, et elle n’a alors rien vu. La colonie n’apprend sa visite que si elle l’a repérée. Observer ne compte pas dans le délai entre deux raids.</p>
          <p><b>Missiles longue distance</b> (D1844) : ils partent du Lance-missiles de sa base, jamais d’une flotte. Cibles : une colonie d’une autre planète (son bouclier, ou les flottes en renfort), une structure de l’État ennemi, une couvée de sa propre planète. Une salve prend un emplacement de flotte jusqu’à son arrivée ; partie, rien ne la commande plus. {c.metiers.raider.frappe.salve} missiles, un de plus tous les {c.metiers.raider.frappe.salve_tous_les} niveaux. Le saut dure {nombre(c.metiers.raider.vol.saut_part * 100)} % de celui d’une flotte (visible dans la vue Espace), puis la salve traverse la planète à {nombre(c.metiers.raider.vol.vitesse_u_s, 1)} u/s sur {nombre(c.metiers.raider.vol.approche_u / 10)} km (visible sur la carte si un radar la voit). Un missile ôte {nombre(c.metiers.raider.frappe.bouclier_par_puissance, 1)} PV de bouclier par point de puissance ({c.flottes.combat.missiles.puissance.map((p, i) => `Gen ${['I', 'II', 'III', 'IV', 'V'][i]} : ${nombre(p * c.metiers.raider.frappe.bouclier_par_puissance)} PV`).join(', ')}) ; les contre-mesures en arrêtent. Le replay s’ouvre depuis l’Historique.</p>
          <p><b>Mine ennemie</b> : {nombre(c.metiers.raider.mine.kg)} kg d’exotique pour le premier point d’état ôté de la journée, puis un peu moins à chaque point : {[1, 5, 10, 30].map((p) => `${nombre(butinMine(c, p))} kg pour ${p}`).join(', ')}. Une petite flotte y gagne sa vie, une grosse ne creuse pas l’écart. Le compte est celui du joueur sur sa journée (heure de Paris) : attaquer avec une flotte ou avec cinq rapporte pareil. Dans la limite de la soute et de ce que la mine a en stock. <b>Le retour</b> (D1831) : la flotte rentre à son escale par la même route, chargée ; tant qu’elle n’y est pas, on peut lui reprendre l’exotique.</p>
        </article>
        <article id="wiki-support">
          <h4>Support : intercepter et défendre<small>D1810 à D1813 · D1823 · D1824 · D1827 · D1828 · D1831 à D1833 · D1838 · D1839</small></h4>
          <p>Le défenseur. Sa ligue lui paie <b>{nombre(c.metiers.support.prime_par_point_tx, 1)} TX par point d’état</b> ôté aux véhicules d’un pillard (100 points par véhicule), en interception, en renfort chez un voisin ou sur une structure de l’État attaquée ; rien quand il défend sa propre base. C’est moins que ce que la réparation coûte au pillard ({nombre(c.flottes.combat.reparation_tx_par_point)} TX) : deux joueurs d’accord y perdent. Elle paie aussi <b>ses réparations</b>, au prix de la base, sous la même condition. Une unité guérit seule : blessée, elle ne compte pas ; morte, si.</p>
          <p><b>Marchandise reprise</b> : après un raid ou une mine pillée, le pillard rentre par la route, chargé. S’il s’échappe, il en laisse la même part que l’état perdu. Détruit, il laisse tout, comme avec les autres ligues.</p>
          <p><b>Radars puissants</b> : tous ses radars (Commandement, Atelier d’un véhicule, station radar, plateformes) portent {nombre(c.metiers.support.radar.portee_x, 1)} fois plus loin que ceux des autres ligues, plus {nombre(100 * c.metiers.support.radar.portee_par_niveau)} % de leur portée de base par niveau de son bâtiment Radar, jusqu’à {nombre(c.metiers.support.radar.portee_max_x, 1)} fois. Une plateforme garde la portée du jour où elle est posée.</p>
          <p><b>Veille de la planète</b> : le bâtiment Radar, ouvert aux Logistics et aux Supports, montre au Support toute sa planète : ce que voient les Superviseurs, au sol et en vol, les angles morts hachurés, les plateformes de tous les Supports, les pillards repérés et la part de la planète surveillée. La même couche s’allume sur la carte, dans les filtres (« Veille radar »).</p>
          <p><b>Plateforme de surveillance</b> : arrêtée hors de la base, une flotte laisse un Radar de sa soute. Il voit les pillards dans son rayon pour toute la planète, et ceux qu’il voit s’interceptent. {c.metiers.support.plateforme.nombre_max} à la fois, {duree(c.metiers.support.plateforme.duree_s)} chacune, jamais à moins d’un demi-rayon l’une de l’autre ; le Radar est perdu à la fin.</p>
          <p><b>Appel de la Capitale</b> : sa flotte en soutien d’un bastion attaqué par une horde touche ses réparations, {nombre(c.metiers.support.bastion.tx_par_point)} TX par point d’état épargné au bastion, et une prime pour les bêtes de plus abattues dans sa journée : {[1, 10, 50, 200].map((n) => `${nombre(primeBetes(c, n))} TX pour ${n}`).join(', ')}. À plusieurs Supports, chacun touche pour les siennes. Le serveur rejoue le combat sans elle pour savoir ce qu’elle a changé. <b>Rapport et replay</b> (D1833) : toute flotte en soutien, de n’importe quelle ligue, revoit le combat du bastion. Une horde compte des centaines de bêtes : à l’image, une bête en représente plusieurs ; le bilan donne les vrais nombres.</p>
          <p><b>Missiles courte distance</b> (D1845) : ils partent du même bâtiment, sur sa planète seulement, à moins de {nombre(c.metiers.support.tir.portee_u / 10)} km (+ {nombre(c.metiers.support.tir.portee_par_niveau_u / 10)} km par niveau), deux fois plus vite que ceux des Raiders. Cibles, en route : une salve ennemie repérée, un pillard repéré, une horde. Un emplacement de flotte par salve, aucune commande une fois partie. Contre une salve, chacun abat un missile avec la chance d’une contre-mesure, et la ligue paie {c.metiers.support.tir.prime_missile_tx.map((x) => nombre(x)).join(' ou ')} TX par missile abattu (Gen I, Gen II) ; contre un pillard, elle paie ses points d’état comme en interception.</p>
        </article>
        <article id="wiki-escorte">
          <h4>Support : escorter un train<small>D1862</small></h4>
          <p>Un Support offre une flotte armée, à sa base, contre {c.metiers.support.escorte.parts_pct.map((x) => nombre(x)).join(', ')} % de la paie d’une tournée. Le Logistic la choisit en partant ; elle voyage sur son train, sans carburant ni ordre possible, puis rentre et s’offre de nouveau au même prix.</p>
          <p>La part est prise sur la paie de chaque livraison : l’État n’ajoute rien. Attaqué, le train se bat avec son escorte, qui protège la motrice comme ses tourelles. Le Support garde ses dégâts ; sa ligue lui verse la prime d’une interception, réparations comprises. Train pillé : plus rien pour personne après. Escorte détruite mais train passé : la part est due. Le pilleur voit le nombre de véhicules. Pas d’unités à pied.</p>
        </article>
        <article id="wiki-placement">
          <h4>Trader : l’argent des colons<small>D1865</small></h4>
          <p>Un colon confie de {nombre(c.metiers.trader.placements.min_tx)} à {nombre(c.metiers.trader.placements.max_tx)} TX (+ {nombre(c.metiers.trader.placements.max_par_niveau_tx)} par niveau de la Bourse du Trader, jusqu’au niveau {c.metiers.trader.placements.niveau_plein}) à un Trader de sa planète, chez Floresance, pour {c.metiers.trader.placements.jours} jours. Un seul placement à la fois ; il se reprend après {c.metiers.trader.placements.avant_reprise_h} h. Les Traders ne placent pas chez les Traders.</p>
          <p>L’argent n’est jamais dans la caisse du Trader. Il suit ce que sa Bourse gagne ou perd (actions, dividendes, frais), rapporté au portefeuille que son niveau permet : un portefeuille à moitié vide ne donne que la moitié. Il ne suit que {nombre(c.metiers.trader.placements.suivi_pct)} % de ce résultat, en gain comme en perte, et gagne {nombre(c.metiers.trader.placements.gain_max_pct)} % au plus. Les prêts et le change ne comptent pas. À la fin, le Trader touche {nombre(c.metiers.trader.placements.part_pct)} % du gain ; sur une perte, rien.</p>
          <p>Ce que ses propres ordres pèsent sur le cours est retiré du compte : gonfler un cours avant une sortie ne rapporte rien. {c.metiers.trader.placements.places} clients au plus, et un de plus tous les {c.metiers.trader.placements.places_tous_les} niveaux. S’il quitte le jeu, la mise revient au colon.</p>
        </article>
        <article id="wiki-entretien">
          <h4>Logistic : contrat d’entretien<small>D1861</small></h4>
          <p>Un colon signe pour {c.metiers.logistic.entretien.jours} jours avec un Logistic de sa planète. À chaque retour à la base (au plus une minute après), sa flotte est réparée et ravitaillée depuis l’Entrepôt du Logistic, au tarif du dépannage. C’est plus cher qu’à la main : le prix du confort. Rien n’est créé.</p>
          <p>Un entretien par sortie. Sans stock, la flotte garde son tour. Le Logistic a {c.metiers.logistic.entretien.clients} clients au plus, et un de plus tous les {c.metiers.logistic.entretien.clients_tous_les} niveaux de sa Gare. Un seul contrat par client ; il ne se renouvelle pas seul, et le client peut le rompre.</p>
        </article>
        <article id="wiki-depannage">
          <h4>Logistic : dépanner les flottes<small>D1814</small></h4>
          <p>Une flotte arrêtée loin de sa base, abîmée ou presque vide, peut <b>appeler un Logistic</b>. Le prix au plus est affiché avant l’appel. Les Logistic de la planète la voient sur la carte ; l’un d’eux la rejoint et la dépanne avec ce qu’il a en soute.</p>
          <p>Une plaque rend {nombre(c.metiers.logistic.depannage.points_par_plaque)} points d’état. La flotte paie {nombre(c.metiers.logistic.depannage.tx_par_point)} TX le point (contre {nombre(c.flottes.combat.reparation_tx_par_point)} à la base), {nombre(c.metiers.logistic.depannage.carburant_tx_kg, 1)} TX le kg de carburant, {nombre(c.metiers.logistic.depannage.munitions_tx_kg, 1)} TX le kg de munitions, jusqu’à {nombre(c.metiers.logistic.depannage.munitions_par_tourelle_kg)} kg par tourelle.</p>
          <p>Les TX passent d’un joueur à l’autre, rien n’est créé. D’abord les dégâts, puis le carburant, puis les munitions, tant que la flotte peut payer. Repartie, elle n’appelle plus.</p>
          <p><b>Convois en panne</b> (D1860) : toutes les {duree(c.metiers.logistic.pannes.periode_s)}, un convoi de l’État s’arrête sur la route entre deux Métropoles, si possible à moins de {nombre(c.metiers.logistic.pannes.portee_u / 10)} km de la colonie. L’appel dure {duree(c.metiers.logistic.pannes.duree_s)}, pour ce Logistic seulement. L’État paie au même tarif, une fois tout livré : de {nombre(c.metiers.logistic.pannes.palier[0].points)} points et {nombre(c.metiers.logistic.pannes.palier[0].carburant_kg)} kg de carburant au niveau 1 de la Gare à {nombre(c.metiers.logistic.pannes.palier.at(-1)!.points)} points et {nombre(c.metiers.logistic.pannes.palier.at(-1)!.carburant_kg)} kg au niveau {c.metiers.logistic.pannes.palier.at(-1)!.niveau}, à {nombre(c.metiers.logistic.pannes.ecart_pct)} % près.</p>
        </article>
        <article id="wiki-fret">
          <h4>Bourse de fret<small>D945</small></h4>
          <p>Un colon dépose un envoi pour un autre colon de la planète. La marchandise quitte son Entrepôt pour sa gare (le Superviseur le plus proche de sa base), et il paie d’avance le prix qu’il offre. Un Logistic met en service une locomotive et 1 à {c.ligues.train.wagons_max} wagons ({nombre(c.ligues.train.wagon_kg)} kg chacun), prend l’envoi et touche le prix ; son train file de gare en gare à {c.ligues.train.vitesse_kmh} km/h, plus vite que tout véhicule, ses courses à la suite.</p>
          <p>Personne ne l’a pris dans le délai ({c.ligues.train.delais_h.join(', ')} h) : les Superviseurs finissent la course, {c.ligues.train.relais_facteur} fois plus lentement, et le prix va au Trésor public. Jamais jusqu’à la base : arrivé, l’envoi attend à la gare du destinataire, qui le fait chercher (un cargo, un Quai). Un Logistic envoie aussi ses propres marchandises avec son train, sans prix.</p>
        </article>
        <article id="wiki-tournees">
          <h4>Logistic : les tournées du train<small>D1859</small></h4>
          <p>À sa Gare, un <b>carnet</b> de {c.ligues.tournees.carnet} demandes de l’État au plus (une de plus tous les {c.ligues.tournees.carnet_tous_les} niveaux), qui se remplit au fil du jour ; les plus vieilles s’en vont. Une part vient de vrais besoins : des plaques pour un Superviseur abîmé ou à court, une matière qui manque à la Capitale, un exotique d’une Métropole pleine vers une vide. Livrées, elles changent ces stocks ; des plaques à un Superviseur coupé rouvrent sa ligne. Les autres sont les marchandises des Métropoles.</p>
          <p>Il prend jusqu’à {c.ligues.tournees.demandes_max} demandes et choisit l’ordre des arrêts. Les wagons se suivent dans l’ordre où il les charge : la queue se décroche tout de suite, un wagon plus loin demande {duree(c.ligues.tournees.manoeuvre_s)} de manœuvre par wagon à écarter. Chaque arrêt prend {duree(c.ligues.tournees.arret_s)}.</p>
          <p><b>Paie</b> : {nombre(c.ligues.tournees.fixe_tx)} TX, plus {nombre(c.ligues.tournees.km_tx, 2)} TX par km et par wagon ; {nombre(c.ligues.tournees.ponctuel_pct)} % de plus à l’heure, {nombre(c.ligues.tournees.retard_pct)} % de moins en retard. Le délai court depuis le départ. À sa charge : les péages et le plein aux Métropoles.</p>
          <table>
            <thead><tr><th>Niveau de la Gare</th>{#each c.ligues.tournees.palier as p (p.niveau)}<th>{p.niveau}</th>{/each}</tr></thead>
            <tbody>
              <tr><td>Nouvelles demandes par jour</td>{#each c.ligues.tournees.palier as p (p.niveau)}<td>{nombre(p.par_jour, 1)}</td>{/each}</tr>
              <tr><td>Wagons de la plus grosse</td>{#each c.ligues.tournees.palier as p (p.niveau)}<td>{p.wagons}</td>{/each}</tr>
            </tbody>
          </table>
          <p><b>Ligne régulière</b> : la voie facile, {c.ligues.tournees.reguliere} demandes l’une après l’autre.</p>
          <p>En route et chargé, le train est vu des autres planètes et se pille (voir « Pillage des trains ») : ce qui est à bord est perdu, le reste de la tournée n’est pas payé. Le pilleur emporte au plus {nombre(c.ligues.tournees.pille_part * 100)} % de la valeur de cette paie : deux complices y perdent.</p>
        </article>
        <article id="wiki-train">
          <h4>Le train des Logisticiens<small>D951</small></h4>
          <p>Il est fait d’un châssis train (au Chantier, avec son plan : le cadeau d’adhésion Logistic) et d’un moteur rail (fabriqué par les Workers), plus ses wagons ; une ancienne locomotive vaut encore les deux. En service, il prend le dernier emplacement de flotte du Spatioport. Il file à {c.ligues.train.vitesse_kmh} km/h à vide et perd jusqu’à {c.ligues.train.charge_pct} % de sa vitesse plein ; ses tourelles (jusqu’à {c.ligues.train.tourelles_max}, montées en gare) comptent dans la charge.</p>
        </article>
        <article id="wiki-lignes">
          <h4>Lignes des Superviseurs<small>D953 · D955</small></h4>
          <p>Un Superviseur a {c.ligues.lignes.lignes_base} lignes, plus {c.ligues.lignes.lignes_par_niveau} par niveau de la Gare de sa région ; c’est le nombre de trains qu’il fait passer à la fois, dont {c.ligues.lignes.lignes_capitale} réservées aux trains de la Capitale (libres tant qu’elle n’en a pas besoin). Ses dégâts les ferment : à {c.ligues.lignes.coupure_degats_pct} % de dégâts, plus aucune ; entre les deux, en proportion. Les autres planètes sabotent ainsi la logistique ; un Superviseur ne se détruit pas, il se répare.</p>
          <p>Un train va de gare en gare par les Superviseurs ouverts (tronçons de {nombre(c.ligues.lignes.portee_u / 10)} km au plus) ; si un Superviseur de sa route est plein, il attend en gare une ligne libre ; sans route, la course ne se prend pas. Le Logistic paie {c.ligues.lignes.peage_tx} TX de péage par Superviseur traversé, versés au chantier de la Gare de sa région (les péages font monter ses lignes ; le surplus va au Trésor), moitié moins pour ses propres colis, rien s’il est abonné ({nombre(c.ligues.lignes.abonnement_tx)} TX, {c.ligues.lignes.abonnement_jours} jours). Le service public ne paie pas.</p>
        </article>
        <article id="wiki-courses">
          <h4>Courses<small>D950 · D959 · D960 · D1864 · D1866</small></h4>
          <p>L’expéditeur suit ses courses dans l’onglet <b>Colis</b> du Chantier ; le Logistic les prend à sa Gare, onglet <b>Fret</b>, sous le carnet de l’État.</p>
          <p>Une de tes flottes porte un colis prêt à la gare la plus proche (en route, elle ne va nulle part ailleurs ; tombée, le colis est perdu et le prix rendu ; les autres planètes la voient et peuvent la piller, flotte contre flotte, et le colis pillé n’est pas remboursé) ; tu paies d’avance selon l’urgence (prioritaire : 2 h pour qu’un Logistic la prenne, 1 h pour la livrer ; normale : 9 h et 3 h ; non urgente : 24 h et 3 h).</p>
          <p>Tu choisis la gare d’arrivée, qui peut retirer (toi, un colon, toute la planète, une ligue : modifiable jusqu’au bout) et à qui la confier (tout Logistic, un Logistic précis, ou le service public). Personne ne la prend à temps : le service public la porte, plus lentement, et le prix va au Trésor. Le Logistic qui la livre dans le délai est payé à sa prochaine action.</p>
          <p>Arrivé, le colis attend 24 h en gare. Le colon nommé, ou l’expéditeur, est prévenu (D1866) : journal, alerte sur l’appareil, point orange sur l’onglet ; pas une planète ni une ligue entière. Jamais retiré, il part à la seconde main, sans remboursement. Une course prise ne s’annule plus. Le front ne passe pas par la bourse.</p>
        </article>
        <article id="wiki-colis">
          <h4>Colis<small>D949 · D978 · D1132 · D1864</small></h4>
          <p>On achète un paquet et on y met ce qu’on veut de l’Entrepôt (tout ou rien), avec un <b>Packageur</b> posé au Chantier (un module vendu par Bricolr) ; le paquet est le plus petit des trois qui contient tout ({c.ligues.colis.taille.map((p) => `${p.id} ${nombre(p.poids_max_kg / 1000)} t, ${p.objets_max} objets, ${nombre(p.prix_tx)} TX`).join(' ; ')}) ; il pèse la somme de son contenu, que seul son propriétaire connaît. Tant qu’il est à la base, on peut le défaire : tout revient, le paquet est perdu. Chaque colis garde un historique complet.</p>
        </article>
        <article id="wiki-depot">
          <h4>Dépôt chez un allié<small>D1747</small></h4>
          <p>Une flotte arrêtée sur la colonie d’un autre colon de sa planète y laisse sa cargaison, ou un objet choisi dans son stockage. Elle attend au Quai du colon, sans compter dans son Entrepôt ; il garde ou refuse objet par objet. Ce qu’il refuse, ou laisse {nombre(c.flottes.regles.depot_attente_s / 86400)} jours sans réponse, rentre à l’Entrepôt du donneur : un dépôt ne fait pas disparaître des déchets. L’équipage, le personnel et les survivants ne se donnent pas ; une colonie abandonnée ou en prise en main ne reçoit rien.</p>
        </article>
        <article id="wiki-pillage">
          <h4>Pillage des trains<small>D952 · D957 · D961 · D1479</small></h4>
          <p>Un colon d’une autre planète voit, depuis sa carte, les trains chargés d’une course (leur ligne, leur poids, leurs tourelles, jamais leur contenu). Une flotte armée en escale part leur couper la route : elle doit atteindre un point de la ligne avant le train, qui est rapide. Les tourelles du train tirent avec les munitions à bord (jusqu’à {nombre(c.ligues.train.munitions_max_kg)} kg, réglées en gare) et gardent la motrice.</p>
          <p>Si elle tombe, la course est pillée à l’heure de la rencontre : l’expéditeur perd son colis sans remboursement, le Logistic n’est pas payé, et la flotte emporte ce qui tient dans sa soute. La planète du train (au sonar des Superviseurs, ou si une de ses flottes les a vus) voit les pilleurs en route sur sa carte : une flotte armée peut leur couper la route avant le train ; un pilleur tombé ne pille pas, et le colis continue.</p>
          <p>À l’heure de la rencontre, le pilleur et le Logistic reçoivent chacun le <b>rapport du combat</b> et son replay : le train file dans les airs, sur la ligne que les Superviseurs tirent d’un sommet à l’autre. La motrice tombe et le train s’arrête, ou elle tient et il passe. Le combat compte pour l’Expérience des unités du pilleur et pour les faits d’armes, comme les autres. Un pilleur abattu avant la rencontre n’attaque pas le train : le Logistic n’a pas de rapport. Pour un train d’État, seul le pilleur a le sien. L’attaque d’un convoi (une flotte qui porte un colis) ne donne pas encore de rapport au pilleur.</p>
        </article>
        <article id="wiki-train-front">
          <h4>Le train ravitaille le front<small>D946</small></h4>
          <p>Depuis le Quai, un Logistic charge munitions, carburant et plaques de son Entrepôt ; le train file à la gare du Superviseur le plus proche du bastion, qui le livre. Seul ce qui tient dans le dépôt part. Il touche la <b>prime entière</b> et le civisme, comme s’il l’avait portée lui-même, sans acheminement à payer.</p>
        </article>
        </section>
      {/if}
      {#if montre('politique')}
        <section class="chapitre" id="wiki-chapitre-politique">
        <h3>Politique et justice</h3>
        <article id="wiki-parlement">
          <h4>Parlement<small>D751 · D858 · D2034</small></h4>
          <p>Les colons votent les lois de leur planète par sessions de 7 jours : débat, vote, promulgation. Il faut {nombre(c.parlement.quorum_pct)} % des colons actifs pour qu’une loi change ; sans quorum, la règle en vigueur reste. </p>
          <p><b>Trésor public</b> (D2034) : l’argent payé à l’État y entre (niveaux de bâtiment, taxe de l’Imperium, taxes votées, amendes, réseaux, péages, déchets) et toutes les primes en sortent : points de la carte, missions, carnet, ligues, opérations, épreuves. Caisse vide, la prime attend et se verse dès que l’argent rentre ; le montant à venir est sur la page Transactions. Pendant la prise en main, la prime tombe toujours. L’Imperium dote chaque Trésor de 50 000 TX, une fois (D2036). Mesuré sur 14 jours : 5 050 TX de recettes et 3 510 TX de primes par jour et par colon.</p>
          <table>
            <thead><tr><th>Loi</th><th>Options</th><th>Au départ</th><th>Effet</th></tr></thead>
            <tbody>
              {#each c.parlement.loi.filter((l) => garde(l.id, fichesLois[l.id]?.titre)) as l (l.id)}
                <tr><td>{(fichesLois[l.id]?.titre ?? l.id).replace('{planete}', 'la planète')}<br /><span class="id">{l.id}</span></td><td class="petit">{l.options.map((_, i) => optionLoi(l.id, l.options, i)).join(' · ')}</td><td class="petit">{optionLoi(l.id, l.options, l.defaut)}</td><td class="petit">{(fichesLois[l.id]?.texte ?? '').replaceAll('{planete}', 'la planète')}</td></tr>
              {/each}
            </tbody>
          </table>
          <p>Le Trésor de la planète paie le montant voté (0 ou 150 TX, provisoire) au colon qui intercepte un pillard <b>en série</b> : 3 vols ou plus sans être arrêté, c’est-à-dire 3 primes en attente sur sa tête. Caisse trop courte : elle paie ce qu’elle a.</p>
        </article>
        <article id="wiki-chantiers">
          <h4>Chantiers planétaires<small>D1427 · D1761</small></h4>
          <p>Les colons financent ensemble des projets, en TX ou en pièces ; chacun y gagne {nombre(Number(c.chantiers.points_par_100_tx))} points de civisme par 100 TX donnés (une pièce compte pour son prix de rachat). Un projet de région financé demande {nombre(c.chantiers.travaux_s / 3600)} h réelles de travaux avant de prendre effet ; on finance le suivant après.</p>
          <table>
            <thead><tr><th>Projet</th><th>Par</th><th>Pièce</th><th>Niveaux</th><th>Premier niveau</th><th>Dernier niveau</th><th>Effet</th></tr></thead>
            <tbody>
              {#each c.chantiers.chantier.filter((k) => garde(k.id, fichesChantiers[k.id]?.nom)) as k (k.id)}
                {@const prix = (n: (typeof k.niveau)[number] | undefined) => (n ? `${nombre(n.tx)} TX, ${nombre(n.quantite)} ${nomObjet(k.objet).toLowerCase()}` : '—')}
                <tr><td>{fichesChantiers[k.id]?.nom ?? k.id}<br /><span class="id">{k.id}</span></td><td>{k.par_ville ? 'ville' : k.par_region ? 'région' : 'planète'}</td><td>{nomObjet(k.objet)}</td><td>{k.niveau.length}{k.projet_s ? ` (actif ${duree(k.projet_s)})` : ''}</td><td class="petit">{prix(k.niveau[0])}</td><td class="petit">{prix(k.niveau.at(-1))}</td><td class="petit">{fichesChantiers[k.id]?.texte ?? '—'}</td></tr>
              {/each}
            </tbody>
          </table>
        </article>
        <article id="wiki-effort">
          <h4>Guerre des drapeaux<small>D800 · D1422 · D1550</small></h4>
          <p>Le deuxième onglet de l’EDG, à la Capitale. Chaque semaine, les planètes s’affrontent à la <b>guerre des drapeaux</b>. Un raid réussi prend un drapeau, qui compte une fois rentré à la base. À la clôture, le Trésor public de chaque planète reçoit, de la première à la dernière : {c.capitale.effort.gains_tx.map((x) => nombre(x)).join(', ')} TX.</p>
        </article>
        <article id="wiki-operation">
          <h4>Opération de la semaine (EDG)<small>D1829</small></h4>
          <p>Le rendez-vous commun des Raider, Support et Logistic, sur la même semaine que les drapeaux. Chaque planète ouverte <b>attaque</b> un Superviseur désigné chez une voisine et <b>défend</b> le sien contre l’autre ; l’adversaire et la cible changent chaque semaine.</p>
          <p><b>Objectif</b> : les points d’état à ôter à la cible, additionnés sur la semaine, réparations ou non : {nombre(c.operation.objectif.par_colon)} par colon de la planète qui attaque venu jouer dans les sept derniers jours, entre {nombre(c.operation.objectif.min)} et {nombre(c.operation.objectif.max)}. Il est fixé à l’ouverture. Atteint, l’opération est gagnée tout de suite ; sinon la défense l’emporte à la clôture.</p>
          <p><b>Points de chacun</b> : {nombre(c.operation.points.degat)} par point ôté à la cible ; {nombre(c.operation.points.ote * 100)} par véhicule attaquant mis de 100 à 0 %, en route ou sur place ; {nombre(c.operation.points.repare * 100)} par véhicule engagé réparé de 0 à 100 % par un Logistic ; {nombre(c.operation.points.contremesure)} par contre-mesure chargée dans la cible. Trois étoiles, à {c.operation.etoiles.paliers.map((p) => nombre(p)).join(', ')} points, payées {c.operation.etoiles.tx.map((x) => nombre(x)).join(', ')} TX, une fois par semaine.</p>
          <p><b>Trésor public</b> : {nombre(c.operation.tresor.tx)} TX pour la planète qui l’emporte ; rien si personne n’a combattu. Mesuré au simulateur : une attaque et une défense du même niveau rapportent à peu près autant de points. Chiffres dans <b>donnees/operation.toml</b>.</p>
        </article>
        <article id="wiki-epreuves-ligue">
          <h4>Épreuves de ligue (EDG)<small>D1549 · D1550</small></h4>
          <p>En plus de la guerre des drapeaux, sur la même semaine. Du mardi au lundi, les cinq ligues ont leur épreuve en même temps, la même pour tous ses colons sur toutes les planètes. Le jeu la fabrique à partir du numéro de la semaine et calcule ses trois objectifs en cherchant la meilleure réponse : ils sont toujours atteignables. Une étoile par objectif ; elles peuvent se gagner en plusieurs réponses, la meilleure valeur de chacune compte.</p>
          <ul>
            <li><b>Raider</b> : une flotte prêtée ({c.epreuves_ligue.assaut.budget} points, {c.epreuves_ligue.assaut.vehicules_max} véhicules au plus) contre une horde en rase campagne. Peu de salves, sans perte, peu de points.</li>
            <li><b>Trader</b> : une tournée de {c.epreuves_ligue.tournee.etapes_max} marchés avec {nombre(c.epreuves_ligue.tournee.mise_tx)} TX et {nombre(c.epreuves_ligue.tournee.soute_kg)} kg de soute. Bénéfice, heures, routes dangereuses.</li>
            <li><b>Worker</b> : l’une des pièces de l’Ordre à monter. Cycles, perte, cases.</li>
            <li><b>Support</b> : radars, ateliers et ravitailleurs à placer pour couvrir les postes du front. Peu d’appuis, hors du feu, près de la base.</li>
            <li><b>Logistic</b> : un train de {c.epreuves_ligue.convoi.wagons_max} wagons et des gares à livrer. Heures, carburant, retards.</li>
          </ul>
          <p>Tout colon peut essayer les cinq ; seul un colon de la ligue présente sa réponse, que le serveur rejoue. Chaque étoile de la semaine paie {nombre(c.epreuves_ligue.etoile_tx)} TX, une fois. Les étoiles des {c.epreuves_ligue.meilleurs} meilleurs colons de chaque ligue font le total de la planète. À la clôture, le Trésor public de chacune reçoit, de la première à la dernière : {c.epreuves_ligue.gains_tx.map((x) => nombre(x)).join(', ')} TX (rangs partagés à égalité, rien sans étoile), en plus de la somme des drapeaux. Chiffres dans <b>donnees/epreuves_ligue.toml</b>.</p>
        </article>
        <article id="wiki-institutions">
          <h4>Institutions de la Capitale<small>D984 · D1422 · D1761</small></h4>
          <p>Ses institutions en trois menus. <i>Services</i> : Chambre de Commerce (les ligues), Floresance (les prêts), Régie des réseaux, Chantiers planétaires. <i>Service consultatif</i> : Preum’s (les missions et la commande du jour), Classements, Avis de recherche (les primes sur les pillards), EDG (les rendez-vous de la semaine : épreuves de ligue, guerre des drapeaux et opération de la semaine).</p>
          <p><i>Politique</i> : Parlement, Décrets et registre. Ses bâtiments sont dans l’onglet Composants. Les kits des bâtiments sont chez Agency, à la Métropole.</p>
        </article>
        <article id="wiki-justice">
          <h4>Inspection, police, casier<small>D656 · D658 · D672 · D750 · D934</small></h4>
          <p><b>Inspection de la base</b> : une possible toutes les {duree(c.capitale.inspection.periode_s)}, avec {nombre(c.capitale.inspection.chance_pct)} % de chance. Un objet interdit trouvé coûte {nombre(c.capitale.inspection.amende_tx)} TX. Le contrôleur suppose {nombre(c.capitale.inspection.taux_roche, 1)} kg de déchets par kg de roche brute vendue et {nombre(c.capitale.inspection.taux_raffine, 2)} kg par kg de minerai raffiné ; il en tolère {nombre(c.capitale.inspection.tolerance_pct)} % de moins, puis demande {nombre(c.capitale.inspection.amende_kg_tx, 1)} TX par kg manquant ({nombre(c.capitale.inspection.amende_dechets_min_tx)} TX au moins). Déchets comptés : {c.capitale.inspection.dechets.map((o) => nomObjet(o).toLowerCase()).join(', ')}.</p>
          <p><b>Police</b> : elle prend en chasse une flotte repérée avec une cargaison interdite {nombre(c.capitale.police.chance_pct)} fois sur 100, en partant de la Capitale {duree(c.capitale.police.preavis_s)} avant que la flotte ne se pose ; l’amende est de {nombre(c.capitale.police.amende_tx)} TX.</p>
          <p><b>Casier</b> : l’effacer coûte {nombre(c.marche_noir.regles.effacer_casier_tx)} TX au camp de marché noir. La réputation perdue ne revient pas pour autant.</p>
        </article>
        <article id="wiki-marche-noir">
          <h4>Camp de marché noir<small>D638 · D918 · D933</small></h4>
          <p>Un camp s’installe seulement à la marée d’équilibre, deux fois par cycle ({nombre(c.marche_noir.regles.chance_pct)} % de chance), à un endroit différent de la carte, sur une terre où l’on va depuis les Métropoles pendant cette marée, loin des villes ; il part quand la marée remonte. On le découvre en passant à moins de {nombre(c.marche_noir.regles.rayon_u / 10, 1)} km avec une flotte, et l’on n’y commerce qu’avec une flotte arrêtée dessus.</p>
          <p><b>Dénoncer ou profiter</b> : la Capitale paie {nombre(c.marche_noir.regles.prime_tx)} TX à qui dénonce le camp ; ses forces arrivent {duree(c.marche_noir.regles.raid_s)} plus tard, et une flotte encore sur place paie {nombre(c.marche_noir.regles.amende_tx)} TX d’amende.</p>
          <table>
            <thead><tr><th></th><th>Au camp de marché noir</th><th>Prix</th><th>Interdit</th></tr></thead>
            <tbody>
              {#each c.marche_noir.article as a (a.objet)}<tr>{@render vignette(photoObjet(a.objet))}<td>{nomObjet(a.objet)}</td><td>{nombre(a.prix_tx, 1)} TX</td><td>{a.prohibe ? 'oui' : 'non'}</td></tr>{/each}
            </tbody>
          </table>
        </article>
        <article id="wiki-chefs">
          <h4>Les deux camps ont un chef<small>D1177 · D1179</small></h4>
          <p>Chaque planète a un Esprit de l’Essaim et un Gouvernement. Chacun reçoit son rapport (l’Esprit ne voit des colons que des tranches et des comptes par région, jamais un nom) et peut donner des ordres bornés, pour un jour : l’Esprit désigne un <b>front principal</b> (les couvées attirées par ce bastion pondent encore {nombre(c.front.hordes.cadence_front)} fois plus vite), vise plus ou moins les Superviseurs et envoie plus ou moins de hordes par les airs (de ×0 à ×2) ; le Gouvernement choisit les bastions que la Capitale sert d’abord (après le secteur voté par le Parlement : les colons gardent le dernier mot) et publie des <b>bulletins</b> au Canal Radio (un par heure au plus).</p>
          <p>Sans ordre, les règles jouent. Ni l’un ni l’autre ne touche aux combats, à la taille des hordes, ni à l’argent des colons.</p>
        </article>
        <article id="wiki-gouvernement">
          <h4>Mener le Gouvernement<small>D1405 · D1406 · D1407 · D1412</small></h4>
          <p>Un compte peut mener le Gouvernement d’une planète (variable <code>COMPTES_GOUVERNEMENT</code> du serveur, valable en production ; hors production, les comptes d’administration aussi). Une vignette « Gouvernement » s’ajoute alors dans sa colonne : la page montre tout le rapport (les alertes d’abord : bastions à sec sous 12 h, tombés, structures prises ou menacées ; le Trésor, les trains, les hordes vues, le bilan de 24 h, le stock de la Capitale, les lois) et pose les ordres : jusqu’à 5 bastions servis d’abord, un bulletin, de 6 h à 3 jours, avec les mêmes bornes que les ordres de Claude.</p>
          <p>Il ne voit ni le rapport ni les ordres de l’Esprit. Il règle aussi le <b>seuil</b> sous lequel la Capitale envoie ses Réparateurs (de 50 à 95 %, 80 % sans réglage) et la <b>réserve</b> que vise sa chaîne (de 12 à 96 h, 48 h sans réglage) ; la page montre toute la flotte des trains d’État et signale une structure tenue à la main sans geste depuis 8 h.</p>
          <p>Ce que la Capitale envoie à une structure tenue à la main s’installe désormais quand même : son Dépôt ne garde que ce que le gérant y range. Il fait aussi, sur la planète de sa base, les gestes d’un compte admin sur les bastions et les structures (Périmètre, Chantier, Caserne, transferts vers une Métropole), et voit leurs vignettes dans sa colonne ; les couvées restent aux comptes admin.</p>
          <p>Qui mène plusieurs planètes en choisit une en haut de la page, et y fait aussi ses gestes (« Gérer à la main »), même sans y avoir de base.</p>
        </article>
        </section>
      {/if}
      {#if montre('etat')}
        <section class="chapitre" id="wiki-chapitre-etat">
        <h3>L’État terran et le front</h3>
        <article id="wiki-usines">
          <h4>Composants de la Capitale<small>D1163 · D1165 · D1761</small></h4>
          <div class="usines">
            {#each [{ src: BANNIERES.centrale, nom: 'Réacteur Elec' }, { src: imagePompe, nom: 'Station des eaux' }, { src: imageGaz, nom: 'Usine à gaz' }, { src: BANNIERES.raffinerie, nom: 'Raffinerie' }, { src: BANNIERES.fonderie, nom: 'Fonderie' }, { src: BANNIERES.faconneuse, nom: 'Façonneuse' }, { src: imageMunitions, nom: 'Assembleuse' }] as u (u.nom)}
              <figure><img src={u.src} alt="" loading="lazy" /><figcaption>{u.nom}</figcaption></figure>
            {/each}
          </div>
          <p>L’onglet <b>Composants</b> de la Capitale montre chacun de ses bâtiments : ce qu’il fait, ce qui le freine, ce qu’il sert. L’ancienne page Usines n’existe plus, son adresse y mène.</p>
          <p>Trois usines de la Capitale produisent pour la Régie : {c.capitale.usine.map((u) => `${u.id === 'centrale' ? 'le Réacteur Elec' : u.id === 'eaux' ? 'la Station des eaux' : 'l’Usine à gaz'} (${nombre(u.quantite_h)} ${({ electricite: 'MW', eau: 'm³ / h' } as Record<string, string>)[u.produit] ?? 'kg / h'})`).join(', ')}. Leur production suit l’état de la Capitale (les sabotages la réduisent). Elle sert <b>d’abord les bastions en service</b> : ses ateliers prennent leur électricité avant tout le monde ; <b>ensuite les abonnés</b> de la Régie. Ce qui manque se partage : c’est le délestage.</p>
          <p>L’État décide de ce que font les bâtiments de la Capitale, le colon agit par les lois du Parlement et en livrant ses besoins du jour. Le <b>registre de l’État</b> se lit dans l’onglet Registre de son Entrepôt, par la ligue <b>Logistic</b> seulement.</p>
        </article>
        <article id="wiki-ateliers">
          <h4>Ateliers de la Capitale<small>D1156 · D1157 · D1190</small></h4>
          <p>La Capitale fabrique les munitions, le carburant et les plaques du front avec <b>les mêmes bâtiments qu’une colonie</b>, toutes les recherches faites (jusqu’au niveau 500) et avec les meilleures recettes. Sa <b>Foreuse</b> descend à plusieurs kilomètres et tire la <b>roche profonde</b> ({nombre(c.capitale.ateliers_capitale.foreuse_base_kg_h)} kg/h la ligne au niveau 1, +{nombre(c.capitale.ateliers_capitale.foreuse_par_niveau * 100)} % par niveau, une ligne de plus tous les {c.capitale.ateliers_capitale.foreuse_lignes_tous_les} niveaux) : {(c.roches.roche.find((r) => r.id === c.capitale.ateliers_capitale.roche)?.sortie ?? []).map((x) => `${pourcent(x.part * 100)} de ${nomObjet(x.objet)}`).join(', ')}.</p>
          <p>La <b>Raffinerie</b> en garde le minerai de fer, le pétrole et le charbon (le reste est vendu) et change pétrole et charbon en carburant ; la <b>Fonderie</b> en fait des lingots ; la <b>Façonneuse</b> des plaques (2 lingots la plaque, qui pèse donc {nombre(c.objets.objet.find((o) => o.id === 'plaque')?.poids_kg ?? 0)} kg) et des vis (16 au lingot) ; l’<b>Assembleuse</b> des munitions (1 plaque et 2 vis pour 20 kg). Ses chantiers <i>Arsenal</i> (Fonderie, Façonneuse, Assembleuse) et <i>Raffinerie</i> les font aller plus vite. La commande du jour livrée par les colons entre dans son stock.</p>
          <p><b>Ses choix</b> : elle ne peut pas tout couvrir dès le départ. Chaque atelier part entre {nombre(c.capitale.ateliers_capitale.depart_min_pct)} et {nombre(c.capitale.ateliers_capitale.depart_max_pct)} % du besoin de ses bastions (tiré au sort par planète : l’une a une très bonne chaîne de munitions et peine sur les plaques, l’autre l’inverse), puis elle prend <b>un niveau toutes les {duree(c.capitale.ateliers_capitale.developpement_s)}</b> dans l’atelier le plus en retard, jusqu’à {nombre(c.capitale.ateliers_capitale.objectif_pct)} % du besoin.</p>
          <p>Elle vise <b>{nombre(c.capitale.ateliers_capitale.reserve_h)} heures de réserve</b> de chaque flux (sa dotation de départ). Tant qu’il lui en reste au moins {nombre(c.capitale.ateliers_capitale.reserve_min_h)} h, chaque envoi porte <b>{nombre(c.capitale.ateliers_capitale.marge_pct)} % de marge</b> ; quand elle manque, elle sert d’abord les <b>bastions les plus proches de la Capitale et des Métropoles</b> (ils sont la fin du jeu), en entier, et les autres attendent ; le secteur voté par le Parlement passe devant, puis les bastions que le Gouvernement désigne.</p>
        </article>
        <article id="wiki-decideur">
          <h4>Ce que l’État décide seul<small>D1161</small></h4>
          <p>Sans Claude, l'État décide par règles à chaque passage. Ses trains servent d'abord le bastion le plus entamé, ou ceux du secteur que le Parlement a voté (<b>front prioritaire</b> : nord, est, sud, ouest vus de la Capitale). Quand elle manque, la Capitale sert d'abord l'atelier voté (<b>priorité de la Capitale</b> : munitions ; carburant, sa Raffinerie traite le pétrole et le charbon avant la roche ; plaques, elle garde celles de ses envois ; réparations, en plus ses trains servent les gares des Superviseurs avant les bastions ; Caserne, ses escouades avant ses munitions).</p>
          <p>En <b>mobilisation</b> (effort de guerre), ses ateliers prennent leur électricité avant les abonnés ; en temps normal, les abonnés d'abord. Chaque jour, elle publie ses <b>besoins</b> à la page des commandes : au plus {c.capitale.ateliers_capitale.besoins.nombre} produits de son stock sous {nombre(c.capitale.ateliers_capitale.besoins.seuil_pct)} % de leur réserve, les plus bas d'abord ({nombre(c.capitale.ateliers_capitale.besoins.part_pct)} % du manque). Chacun se livre en entier, payé comme une vente, plus une prime du Trésor : la part de sa caisse votée au <b>budget du front</b> (au plus le prix). Le premier colon qui le livre le remporte.</p>
        </article>
        <article id="wiki-population">
          <h4>Population et Caserne<small>D1159 · D1402</small></h4>
          <p>La <b>Résidence</b> de la Capitale loge {nombre(c.capitale.ateliers_capitale.population.habitants_base)} habitants (plus {nombre(c.capitale.ateliers_capitale.population.habitants_par_niveau)} par projet de son chantier) et en fait naître {nombre(c.capitale.ateliers_capitale.population.naissances_h)} par heure (plus {nombre(c.capitale.ateliers_capitale.population.naissances_par_niveau, 1)} par projet), moins quand ses <b>Résidences</b> de la carte sont abîmées. Elle part avec {nombre(c.capitale.ateliers_capitale.population.habitants_depart)} habitants. Sa <b>Caserne</b> forme une escouade de dix Prédaciens avec {nombre(c.capitale.ateliers_capitale.population.escouade_habitants)} habitants, {nombre(c.capitale.ateliers_capitale.population.escouade_munitions_kg)} kg de munitions et {nombre(c.capitale.ateliers_capitale.population.escouade_plaques, 2)} plaque, en {duree(c.capitale.ateliers_capitale.population.escouade_s)} sur chacune de ses {c.capitale.ateliers_capitale.population.caserne_lignes} lignes.</p>
          <p>Ses trains portent les escouades aux bastions (au plus {nombre(c.capitale.ateliers_capitale.population.escouades_par_lot)} par lot) ; la Caserne d’un bastion est son <b>casernement</b> : combien il en loge. Plus de reformation gratuite : une escouade morte est perdue, avec ses habitants, et <b>une Capitale sans population ne forme plus personne</b>.</p>
        </article>
        <article id="wiki-acheminement">
          <h4>Acheminement<small>D1155 · D1158</small></h4>
          <p>Toutes les {duree(c.front.logistique.lot_toutes_s)}, la Capitale prépare un lot pour chaque bastion en service (munitions, carburant, plaques et tourelles, ce qui lui manque). Ses <b>trains d’État</b> le portent : {c.front.logistique.trains.nombre} trains par planète, chacun avec une locomotive et {c.ligues.train.wagons_max} wagons de {nombre(c.ligues.train.wagon_kg)} kg. Un train libre vient au quai où un lot attend, charge en {duree(c.front.logistique.trains.chargement_s)} tout ce qui va à la même gare (tant que ses wagons le tiennent), puis roule de gare en gare par la <b>route des courses</b> (le plus court chemin de tronçons d’au plus {nombre(c.ligues.lignes.portee_u)} u, par les Superviseurs ouverts).</p>
          <p>Il décharge à la <b>gare du bastion</b> : celle du Superviseur le plus proche. Les gares sont des <b>entrepôts de transit</b> : chacune tient au plus {c.front.logistique.capacite_lots} lots (à quai ou en route vers elle, selon le niveau de sa Gare) et livre le bastion de sa région par convoi, un lot à la fois ({duree(c.front.logistique.livraison_s)} au moins). <b>En panne</b>, une gare garde ses lots, le temps des réparations : le bastion qui les attend est coupé.</p>
          <p>Les dépôts des colons à une gare attendent un train de la même façon. Chaque chargement, passage en gare, déchargement, livraison et pillage est inscrit au <b>registre de l’État</b>.</p>
        </article>
        <article id="wiki-trains-etat">
          <h4>Trains d’État<small>D954 · D961 · D1155 · D1164 · D1165 · D1311 · D1337</small></h4>
          <p>Ce sont les trains d’État. Chacun prend une ligne à chaque Superviseur de sa route, de son chargement à son arrivée ; il attend qu’elles soient libres, et les deux de la réserve de la Capitale lui reviennent d’abord : ces lignes-là manquent alors aux joueurs. Ils ne paient pas de péage et ne brûlent pas de carburant. Un Superviseur sans ligne ouverte (75 % de dégâts ou plus) bloque aussi ses trains : saboter les Superviseurs coupe le ravitaillement des bastions.</p>
          <p>Les autres planètes les voient et les pillent comme ceux des Logistic (deux tourelles par train) ; pillé, le train perd toute sa cargaison (inscrite au registre) et finit son trajet à vide. Chaque tronçon dure le temps d’un train entre les deux gares.</p>
          <p><b>Trains d’État sur la carte</b> : sur ta planète, tu vois les trains d’État qui passent dans le champ de détection de ta base ({nombre(c.front.logistique.trains.detection_base_u)} u autour d’elle, × {nombre(1 + c.batiments.regles.radar_vue_base, 2)} avec un Radar installé, + {nombre(c.batiments.regles.radar_vue_par_niveau, 2)} par niveau) ou de tes véhicules, avec ce qu’ils portent. Tout ce qui roule ou vole sur ta planète se voit de même dans ce champ : les convois routiers des Métropoles, les Réparateurs de l’État, les trains, convois, flottes et cargos des autres colons.</p>
          <p>Les infrastructures se voient à tous les zooms ; une infrastructure abîmée a son liseré rouge.</p>
        </article>
        <article id="wiki-infrastructures">
          <h4>Infrastructures de la carte<small>D1157 · D1164 · D1166 · D1402 · D1404</small></h4>
          <p>Sur la carte, des mines, une raffinerie pétrolière, une usine de munitions, trois <b>Résidences</b> et l’<b>Arsenal</b>, qui vend des munitions, ne livrent pas la Capitale : leur <b>état</b> règle la productivité de ses ateliers. Chacune ôte {c.capitale.ateliers_capitale.infrastructure.map((r) => `${nomSorteInfra(r.sorte).toLowerCase()} : ${nombre(r.part_pct)} % ${r.ateliers.length ? `à ${r.ateliers.map(nomAtelier).join(', ')}` : 'à la population (à venir)'}`).join(' ; ')} (pour une infrastructure tombée), en proportion de ses dégâts (deux du même genre se cumulent). Toutes sont <b>fortifiées</b> (niveau {nombre(40)}, même système que les Superviseurs) : une flotte ennemie peut les attaquer pour déstabiliser la planète.</p>
          <p>Chacune vend ce qu’elle produit sur <b>son propre stock</b>, à part de celui de la Capitale.</p>
          <p><b>Dégâts et réparation</b> : une infrastructure est abîmée par les flottes d’autres planètes, par les <b>hordes de l’Essaim</b> (une horde qui viserait une base frappe parfois, à la place, le Superviseur ou l’infrastructure le plus proche) et par les <b>événements de la planète</b> qui la couvrent ({c.capitale.ateliers_capitale.reparation.evenements.map((e) => (textes.jeu.planete.dangers as Record<string, { nom: string }>)[e]?.nom ?? e).join(', ').toLowerCase()}) : {nombre(c.capitale.ateliers_capitale.reparation.evenement_pct_h)} % par heure. Elle se répare comme toute structure d'État (<b>Chantier</b>, plus bas), avec les plaques de la Capitale ({nombre(c.capitale.ateliers_capitale.reparation.plaques_par_pct)} par point), qui garde {nombre(c.capitale.ateliers_capitale.reparation.garde_pct)} % de sa réserve visée pour le front ; un colon peut en donner de son Entrepôt depuis la fiche de l’infrastructure (posées tout de suite, autant qu’il en manque, inscrites au registre de l’État).</p>
        </article>
        <article id="wiki-chantier-etat">
          <h4>Chantier des structures d’État<small>D1167 · D1168 · D1169 · D1170 · D1427</small></h4>
          <p>Un bastion, un Superviseur, une Métropole, la Capitale et chaque infrastructure ont un Chantier. <b>Seule</b>, sans robot ni plaque, une structure revient à 100 % en {nombre(c.front.chantier.seule_h)} heures (le Relais énergétique d'un bastion ou le Chantier d'une ville l'accélèrent). Les <b>robots ouvriers</b> de son Chantier y ajoutent chacun {nombre(c.front.chantier.robot_pct_h, 2)} points par heure, en posant ses plaques : son dépôt pour un bastion, sa gare pour un Superviseur, le stock de la Capitale pour les autres.</p>
          <p>Chacune part avec {c.front.chantier.robots_depart} robots ; le <b>Constructeur</b> de la Capitale en fabrique {nombre(c.capitale.ateliers_capitale.constructeur.robots_h, 2)} par heure au plus ({nombre(c.capitale.ateliers_capitale.constructeur.robot_plaques)} plaques et {nombre(c.capitale.ateliers_capitale.constructeur.robot_vis)} vis chacun) tant que sa réserve n'en a pas {nombre(c.capitale.ateliers_capitale.constructeur.reserve)}, et l'État les donne jusqu'à {c.capitale.ateliers_capitale.constructeur.robots_max} par Chantier, les moins pourvus d'abord : par les lots des bastions ({nombre(c.capitale.ateliers_capitale.constructeur.robots_par_lot)} au plus par lot), directement aux autres (inscrit au registre de l'État).</p>
          <p>Il fabrique aussi des <b>Réparateurs</b> : quand une structure passe sous {nombre(c.capitale.ateliers_capitale.reparateurs.seuil_pct)} %, la Capitale lui envoie une flotte (au plus {c.capitale.ateliers_capitale.reparateurs.par_flotte} Réparateurs) avec des plaques en soute et le carburant du trajet et du travail ; sur place, chaque Réparateur travaille comme {c.capitale.ateliers_capitale.reparateurs.robots_par_vaisseau} robot ouvrier, pose les plaques de sa soute et brûle {nombre(c.capitale.ateliers_capitale.reparateurs.carburant_kg_h)} kg de carburant par heure.</p>
          <p>Elle repart quand la structure est réparée ou quand sa soute est vide, et rentre à la Capitale avec ce qui lui reste.</p>
          <p><b>Civisme</b> : les plaques qu’un colon donne ou fait poser lui valent {nombre(c.front.civisme_par_100_plaques)} points les cent, comme au front.</p>
          <p><b>Un colon peut aider</b> : il arrête sur la structure une flotte avec des Réparateurs, des plaques et du carburant en soute, et la met au Chantier depuis la page de la structure (« Mettre au Chantier »). Ses Réparateurs y travaillent comme ceux de l'État : ses plaques se posent, son carburant brûle ; elle garde {nombre(c.capitale.ateliers_capitale.reparateurs.marge_retour)} fois le carburant de la ligne droite jusqu'à sa base pour rentrer.</p>
          <p>Elle ne bouge plus jusqu'à la fin du travail (structure réparée, soute vide, plus de carburant) ou jusqu'à ce qu'il la rappelle ; ce qui reste dans sa soute lui revient alors.</p>
        </article>
        <article id="wiki-superviseurs">
          <h4>Superviseurs<small>D601 · D817 · D828 · D1175 · D1193 · D1401</small></h4>
          <img class="banniere" src={IMAGES.supRelais} alt="" loading="lazy" />
          <p>Superviseur : <b>Gare de transit</b> (ses lignes : autant de trains qui roulent en même temps vers les autres Superviseurs), <b>Entrepôt</b> (les lots en attente d’être livrés qu’il peut garder, et ses réserves), <b>Périmètre</b> (ses tourelles et son radar, qui repère l’exotique d’ailleurs), son <b>Chantier</b> et ses deux modules (les frais d’acheminement des dépôts sont au tarif de base partout) : l’<b>Émetteur</b> (le projet contre les vers) et <b>{(textes.jeu.planetes as Record<string, string>)[c.planete] ?? c.planete} Network News</b> (sans niveau : le relais du Canal Radio et du tchat des bases à moins de {nombre(c.flottes.combat.sabotage.rayon_u)} u, coupé quand la tour est hors service).</p>
        </article>
        <article id="wiki-batiments-etat">
          <h4>Niveaux des bâtiments d’État<small>D891 · D892 · D1138 · D1193</small></h4>
          <p>Les Superviseurs et les bastions sont faits de bâtiments, comme une base. Chacun a un <b>niveau</b>, celui de sa <b>région</b> (une région par Superviseur ; un bastion est de la région du Superviseur le plus proche ; le Port et les Chantier se montent ville par ville). Il part du niveau {c.flottes.combat.sabotage.radar_depart} et gagne {c.flottes.combat.sabotage.radar_par_projet} niveaux à chaque <b>projet</b> de la Capitale (Chantiers) dans cette région, que les colons financent ensemble, jusqu’au niveau {c.flottes.combat.sabotage.radar_max} : un projet améliore le même bâtiment de tous les bastions ou de tous les Superviseurs de la région.</p>
          <p>Le niveau donne la place (ce qu’on peut y charger), les effectifs et le pouvoir du bâtiment.</p>
          <p>La Capitale, chaque Métropole et chaque infrastructure ont la même <b>infrastructure</b> : un <b>Chantier</b> (les réparations ; le Chantier d’une ville), un <b>Périmètre</b> (tourelles, bouclier, radar, munitions), une <b>Caserne</b> (les unités), un <b>Entrepôt</b> (objets et liquides) et un <b>Commandement</b> (des androïdes, pour le CPU). Ceux de la Capitale et des Métropoles se montent ville par ville par les chantiers de la Capitale (10 à 100) ; ceux d’une infrastructure ont un niveau fixe pour l’instant.</p>
          <p>Capitale : chaque <b>usine</b> (le Réacteur Elec, la Station des eaux et l’Usine à gaz, ses <b>Bâtiments-Capital</b> ; l’Arsenal, la Raffinerie) a son niveau, le même pour toute la planète (un projet par niveau), qui augmente sa production (moins de délestage, plus de lots pour les bastions) ; ses <b>Chantier</b>, comme ceux des Métropoles, accélèrent la réparation après un sabotage (ville par ville).</p>
          <p>Métropoles : le <b>Quai des cargos</b> (un par Métropole) baisse les frais de port des cargos (ventes, achats, livraisons), en plus de ta ligue ; c’est celui de la Métropole la plus proche de ta base qui compte.</p>
        </article>
        <article id="wiki-bastions">
          <h4>Bastions<small>D890 · D1114 · D1331 · D1767</small></h4>
          <p><b>Qui voit quoi</b> : l’état, le ravitaillement, les rations, les contre-mesures et la page d’un bastion ne se montrent qu’à la ligue <b>Logistic</b> et aux comptes d’administration ; de même pour les rations et les contre-mesures des Métropoles et des Superviseurs, et pour la production des structures de l’État. Un bastion infesté reste visible de tous. Les cours du jour d’une Métropole, sur la carte, sont à la ligue <b>Trader</b>. C’est l’interface qui les cache : le serveur les envoie encore.</p>
          <p>{c.carte.bastion.length} sur cette planète, posés par l’outil de cartes devant les couvées ({c.carte.bastion.filter((b) => b.genre === 'actif').length} tiennent une couvée, {c.carte.bastion.filter((b) => b.genre === 'nid').length} font face au grand nid, {c.carte.bastion.filter((b) => b.genre === 'repli').length} de repli). Le serveur tient leur état pour tous les colons.</p>
          <p><b>Entrepôt</b> : {nombre(c.front.carburant_kg)} kg de carburant, {nombre(c.front.plaques)} plaques ; les {nombre(c.front.munitions_kg)} kg de munitions sont dans le stockage du <b>Périmètre</b>. Ses composants : l’Entrepôt, le Commandement (des opérateurs), le Relais énergétique, le Périmètre (comme le Périmètre d’une base : des emplacements de tourelles, {c.front.garnison.emplacements} au niveau 0, et les munitions) et la Caserne (des Prédaciens en armure de combat, une escouade de dix au combat par dizaine).</p>
          <p>Chacun a un niveau, comme les bâtiments du joueur (voir « Niveaux des bâtiments d’État »). Un bastion brûle {nombre(c.front.carburant_kg_h)} kg / h de carburant ; ses <b>munitions</b> partent à chaque combat (chaque tourelle qui tire en prend {nombre(c.front.munitions_tourelle_kg)} kg ; sans assez, une partie seulement tire). La <b>Capitale</b> lui envoie son carburant et les munitions qui manquent après un combat ({nombre(c.front.munitions_kg_h)} kg / h au plus) en lots, de Superviseur en Superviseur (voir « Acheminement »), tant que la <b>chaîne de ravitaillement</b> tient (la Capitale, le Superviseur le plus proche du bastion, et aucun lot coincé à un Superviseur en panne).</p>
          <p>Bastion : <b>Entrepôt</b> (capacité en carburant et plaques), <b>Périmètre</b> (stockage des munitions, {c.front.garnison.emplacements_par_niveau} emplacements de tourelles de plus par projet), <b>Relais énergétique</b> (remise en état du bastion ; il reçoit son courant de la Capitale, qui sert les Relais de ses Métropoles, bastions, Superviseurs et infrastructures avant ses abonnés ; sous-alimenté, il répare moins vite), <b>Commandement</b> (opérateurs ; le renfort des colons suit leur nombre), <b>Caserne</b> (Prédaciens ; ils retiennent la pression de la couvée).</p>
        </article>
        <article id="wiki-gestion">
          <h4>Prendre une structure en charge<small>D1198 · D1301 · D1303 · D1306 · D1406</small></h4>
          <p>Un bastion est en <b>automatique</b> tant que personne ne s’en charge (ce que la Capitale envoie, tourelles, robots ouvriers, escouades, s’installe à l’arrivée). Un compte admin (ou le Gouvernement, par ses ordres) peut le <b>prendre en charge</b> comme un joueur : ce qui arrive s’installe quand même, et il range à l’Entrepôt, réinstalle ou retire lui-même les tourelles (Périmètre), les robots ouvriers (Chantier) et les escouades (Caserne).</p>
          <p>Sans geste pendant {nombre(c.front.gestion_abandon_h)} h, le bastion repasse en automatique et ce que garde son Entrepôt s’installe. De même pour le Chantier des Superviseurs, des Métropoles, de la Capitale et des infrastructures : pris en charge, les robots ouvriers que la Capitale envoie restent à leur Entrepôt, et le gérant les installe au Chantier ou les y range ; sans geste pendant {nombre(c.front.gestion_abandon_h)} h, l’automatique installe l’Entrepôt.</p>
          <p>Une Métropole et la Capitale ont aussi leur <b>Périmètre</b> (les tourelles de leur fiche de combat) et leur <b>Caserne</b> ({nombre(c.front.escouades_villes.metropole ?? 0)} escouades de Prédaciens par Métropole, {nombre(c.front.escouades_villes.capitale ?? 0)} à la Capitale) ; leur gérant en range à l’Entrepôt ou les réinstalle, et une flotte qui sabote la ville ne trouve que ce qui est en place. Les escouades (d’une ville comme d’un bastion) meurent au combat, face aux hordes comme aux flottes ; une morte est morte : la Caserne de la Capitale en forme de nouvelles (aussi pour remplacer les mortes des villes), qu’on envoie là où on veut (sans gérant, l’automatique remplace les mortes).</p>
          <p>L’Entrepôt d’une Métropole a un stock d’objets et une <b>Cuve</b> pour les liquides, chacun avec sa capacité ({nombre(c.front.depot_ville_kg)} et {nombre(c.front.cuve_ville_kg)} kg, plus avec le niveau de son Entrepôt) ; son gérant y fait venir un objet du stock de la Capitale, ou l’y renvoie. Rien n’arrive aussitôt : un train jusqu’à la gare la plus proche, puis un convoi routier (et l’inverse au retour).</p>
        </article>
        <article id="wiki-rations-garnisons">
          <h4>Rations des garnisons<small>D1460</small></h4>
          <p>Les escouades des bastions ({nombre(c.front.escouades)}), des Métropoles ({nombre(c.front.escouades_villes.metropole ?? 0)}) et de la Capitale ({nombre(c.front.escouades_villes.capitale ?? 0)}) mangent chacune {nombre(c.front.vivres.par_jour, 1)} ration par jour ; une garnison en garde au plus {nombre(c.front.vivres.jours)} jours. <b>Nourrie</b>, elle guérit de {nombre(c.front.vivres.soin_pct_h)} points de plus par heure et tire {nombre(c.front.vivres.force_pct)} % plus fort. Sans rations, elle se bat comme avant.</p>
          <p>On compte en rations simples : un plat de la Cuisine en vaut autant de fois qu’il fait marcher plus loin.</p>
          <p><b>Les livrer</b> : une flotte arrêtée devant la structure, rations en soute (« Livrer mes rations ») ; le Trésor paie {nombre(c.front.vivres.prime_pct)} % du prix de la ration, dans la limite de sa caisse. Ou par la <b>commande de la Capitale</b> : quand elle en manque, elle en demande jusqu’à {nombre(c.capitale.ateliers_capitale.besoins.max_rations)} par jour parmi ses besoins ; elle partage ce qu’elle reçoit entre ses villes et les bastions en service, sauf ceux dont la chaîne est coupée.</p>
        </article>
        <article id="wiki-front">
          <h4>Équilibre du front<small>D938 · D1113 · D1121 · D1122 · D1159 · D1167 · D1320</small></h4>
          <p>Un bastion ne perd rien à l'heure ; ce sont les <b>hordes</b> des couvées qui l'abîment, par de vrais combats. Une couvée attirée par un bastion pond ses hordes {nombre(c.front.hordes.cadence_bastion)} fois plus vite et y jette ses masses ({nombre(c.front.hordes.echelle_bastion, 1)} fois les unités de son Essaimoir, qu’elle produit {nombre(c.front.couvee.production_bastion_x, 1)} fois plus vite et prend sur son stock) ; chaque horde se bat contre le bastion (le modèle commun des structures, à son niveau), les tourelles de sa garnison qui ont leurs munitions et les <b>escouades de Prédaciens</b> de sa Caserne ({nombre(c.front.escouades)} sans Caserne connue, une par dizaine de ses Prédaciens, qui s'aguerrissent au fil des combats survécus), sans plafond : un vrai combat. À sec, sa garnison ne tire plus.</p>
          <p><b>Le front décline lentement</b> : il se répare seul de {nombre(c.front.tenue_pct_h, 2)} % / h (100 % en 24 h sans attaque, plus vite avec son Générateur), et les robots de son <b>Chantier</b> y ajoutent leur travail tant qu'il a des plaques, {nombre(c.front.plaques_par_pct)} par point d'état (moins avec le Commandement) ; la Capitale lui en envoie par ses trains au plus {nombre(c.front.plaques_capitale_h, 1)} par heure. Sans aide, le premier bastion tombe vers le 14e jour, quand sa couvée a atteint son plus haut niveau ; chaque plaque livrée par les colons compte, mais il faut une dizaine de joueurs pour retarder sa chute de quelques jours.</p>
          <p>Ses escouades mortes ne reviennent que par les trains de la Capitale. Il n'use plus les couvées : seules les flottes des colons les abattent.</p>
          <p><b>Soutien</b> : une flotte armée d'un colon part en soutien d'un bastion, d'un Superviseur, d'une Métropole ou de la Capitale de sa planète (bouton « Soutenir » de sa fiche sur la carte) ; sur place, elle se bat avec la structure contre les hordes et les attaques des autres planètes (on l'abat avant la structure), et ses véhicules en gardent les dégâts.</p>
          <p>Un autre ordre y met fin. Sous {nombre(c.front.chute_pct)} % d’état, il s’apprête à tomber : les <b>replis</b> qui le couvrent entrent en service.</p>
        </article>
        <article id="wiki-chute">
          <h4>Chute et nettoyage d’un bastion<small>D1158 · D1322 · D1444</small></h4>
          <p>Un sabotage des Superviseurs par les colons d’une autre planète coupe la chaîne (le bastion puise alors tout dans son dépôt, qui se vide en quelques heures) ; ils peuvent aussi attaquer le bastion lui-même (un vrai combat : contre le bastion à son niveau et sa garnison). À 0 %, il n’est pas retiré de la carte : il est <b>infecté</b>. Une flotte armée le <b>nettoie</b> en gagnant un vrai combat contre l'infection (la horde qui l'a pris, restée en <b>garnison</b>, et son nid naissant ; s'il est tombé autrement, une horde de la couvée qu'il tenait ; ses véhicules gardent les dégâts, gagné ou perdu ; +{nombre(c.front.nettoyage_civisme)} de civisme) ; ensuite {nombre(c.front.reconstruction_plaques)} plaques le rebâtissent, et il repart à {nombre(c.front.etat_releve_pct)} % dès que la chaîne est remise, <b>vide</b> : dépôt, munitions, tourelles et escouades (sa garnison meurt avec lui), c'est aux trains de la Capitale de le remplir.</p>
        </article>
        <article id="wiki-dotation">
          <h4>Dotation et stocks d’un bastion<small>D1158</small></h4>
          <p>Au départ du serveur, chaque bastion reçoit une seule fois sa <b>dotation initiale</b> ({nombre(c.front.depart_pct)} % de son dépôt, et toute sa garnison), inscrite au registre de l'État. Ensuite tout vient du stock de la Capitale par ses trains : à chaque lot, ce qui manque à son dépôt (moins ce qui est déjà en route), au plus {nombre(c.front.munitions_kg_h)} kg de munitions, {nombre(c.front.carburant_kg_h)} kg de carburant et {nombre(c.front.plaques_capitale_h, 1)} plaques par heure, avec la marge de la Capitale quand sa réserve le permet.</p>
          <p>Il brûle tout son carburant dans son dépôt. Les <b>tourelles de sa garnison</b> sont un stock : l'Assembleuse de la Capitale les assemble ({nombre(c.capitale.ateliers_capitale.tourelle_plaques)} plaques et {nombre(c.capitale.ateliers_capitale.tourelle_vis)} vis chacune, avant ses munitions), ses trains en portent au plus {nombre(c.front.tourelles_par_lot)} par lot ; seules les tourelles posées tirent, et il les perd quand il tombe.</p>
        </article>
        <article id="wiki-ravitaillement">
          <h4>Ravitailler le front<small>D889 · D1134 · D1173</small></h4>
          <p>La Capitale demande de ravitailler les bastions en service sous {nombre(c.front.mission_pct)} %. La prime du Trésor vaut {nombre(c.front.prime_valeur_pct)} % de la valeur des ressources livrées (prix de la Métropole), dans la limite de sa caisse ; +{nombre(c.front.civisme_par_t)} de civisme par tonne, +{nombre(c.front.civisme_par_100_plaques)} par 100 plaques.</p>
          <p><b>Livrer</b> : le carburant voyage dans la Cuve, et la flotte en garde {nombre(c.front.reserve_retour_kg)} kg par véhicule pour rentrer. Deux voies : soi-même jusqu’au bastion (la marge, le risque), ou au Superviseur le plus proche (le confort : un coût d’acheminement de {nombre(c.front.acheminement_tx_par_t_ku)} TX par tonne et par 1000 u de route ; le lot va de Superviseur en Superviseur comme ceux de la Capitale ; la Capitale subventionne la course, le colon n’a rien à payer : elle en paie {nombre(c.front.subvention_pct)} % au Trésor, après la prime, dans la limite de sa caisse).</p>
          <p><i>Pas encore dans le jeu</i> : le mucus qui avance et recule, les offensives, les commandes et réserves d’Alliance, le budget de la Capitale.</p>
        </article>
        </section>
      {/if}
      {#if montre('essaim')}
        <section class="chapitre" id="wiki-chapitre-essaim">
        <h3>L’Essaim</h3>
        <article id="wiki-unites-zerg">
          <h4>Châssis-Units-Zerg<small>D842 · D1115 · D1152</small></h4>
          <p>Cinq classes, chacune une unité au sol et une qui vole. Au <b>corps à corps</b>, une unité ne frappe que ce qui est à sa hauteur ; à <b>distance</b>, le sol et les airs. Le <b>Kamikaze</b> explose en touchant sa cible. Une couvée grandit : chacun de ses bâtiments prend un niveau tous les {dureeJeuReel(c.flottes.combat.palier_s)}, à tour de rôle ; sa horde suit le niveau de son Essaimoir : les unités arrivent à partir du niveau indiqué.</p>
          <table>
            <thead><tr><th></th><th>Classe</th><th>Unité</th><th>Sol / air</th><th>Portée</th><th>Armure</th><th>Attaque</th><th>Vise</th><th>Puissance</th><th>Blindage</th><th>Nombre</th></tr></thead>
            <tbody>
              {#each c.flottes.combat.essaim.filter((g) => garde(g.genre, nomGenre(g.genre, 1), classesEssaim[g.classe])) as g (g.genre)}
                <tr>
                  {@render vignette(PHOTOS_ESSAIM[g.genre])}
                  <td>{classesEssaim[g.classe] ?? g.classe}</td><td>{nomGenre(g.genre, 1)}<br /><span class="id">{g.genre}</span></td>
                  <td>{g.vole ? 'air' : 'sol'}</td><td>{portees[g.portee]}</td><td>{armures[g.armure]}</td>
                  <td>{g.puissance > 0 ? attaques[g.attaque] : '—'}</td><td>{g.puissance > 0 ? viseEssaim(g.vole, g.portee) : '—'}</td>
                  <td>{g.puissance > 0 ? nombre(g.puissance, 3) : '—'}</td><td>{pourcent(g.blindage * 100)}</td>
                  <td class="petit">{g.nombre} dès le niveau {g.des_niveau}{g.par_niveau ? `, +${g.par_niveau} par niveau` : ''}</td>
                </tr>
              {/each}
            </tbody>
          </table>
          <p>Une unité de l’Essaim meurt quand son état tombe à 0 %, comme une unité terrane. Les hordes viennent des couvées (voir « Hordes en marche ») ; contre un bastion, une couvée jette {nombre(c.front.hordes.echelle_bastion, 1)} fois les unités de son Essaimoir.</p>
        </article>
        <article id="wiki-couvee">
          <h4>Production d’une couvée<small>D901 · D902 · D903 · D939 · D1109 · D1151 · D1152</small></h4>
          <p>Une couvée a ses Bâtiments-Couvée, comme une base. Pas de Cœur : chaque bâtiment a sa barre de fonctionnement et sa barre de dégâts, et la couvée a les siennes (leur moyenne). Ses dégâts se répartissent sur ses bâtiments, la Frontière, devant, en prenant deux fois plus ; un bâtiment abîmé fonctionne d’autant moins. Son <b>Extracteur</b> produit la biomasse ({nombre(c.front.couvee.biomasse_base_h, 1)} par heure au niveau 1, {nombre(c.front.couvee.biomasse_par_niveau_h, 1)} de plus à chaque niveau).</p>
          <p>Sa <b>Couveuse</b> (comme l’Excavation) a des reines à la place des robots : {c.front.couvee.reines_base} place au niveau 1, {c.front.couvee.reines_par_niveau} de plus à chaque niveau. Chaque reine est de l’Essaim de sa couvée (reine de Teide, d’Aliare…) et pond ses larves ; elle prend une génération tous les {dureeJeuReel(c.front.couvee.generation_s)} et pond plus à chaque génération ({c.front.couvee.larves_h.map((x) => nombre(x, 2)).join(' · ')} larves par heure ; génération II au plus pendant le développement).</p>
          <p>Son <b>Bassin génétique</b> consomme une larve et {nombre(c.front.couvee.biomasse_par_unite)} de biomasse par unité, au plus {nombre(c.front.couvee.bassin_base_h, 1)} unité par heure au niveau 1 ({nombre(c.front.couvee.bassin_par_niveau_h, 1)} de plus à chaque niveau) : il va au rythme du plus lent des trois. Son <b>Essaimoir</b> (comme le Spatioport) dit combien de hordes elle a en marche en même temps ({c.front.couvee.hordes_base}, une de plus tous les {c.front.couvee.hordes_tous_les} niveaux) et combien d’unités dans chacune ({c.front.couvee.unites_base} au niveau 1, {c.front.couvee.unites_par_niveau} de plus à chaque niveau) : une horde part quand le Bassin génétique l’a faite.</p>
          <p>Sa <b>Frontière</b> (comme le Périmètre) la défend contre les flottes : ses Aiguillons visent ce qui roule, ses Sporuleurs ce qui vole (un de chaque de plus à chaque niveau), ceux encore debout selon ses dégâts, avec ses gardes. Ce sont des tourelles du <b>système terran</b>, Fortifiées : chacune a une famille (son type d'attaque : {c.front.couvee.tourelles.familles.join(', ')} ; le Siège ne vise pas l'air) et une génération (II dès le niveau {c.front.couvee.tourelles.generation_ii_niveau} ; puissance {c.front.couvee.tourelles.puissance.map((p) => nombre(p)).join(' puis ')}).</p>
          <p>Chaque couvée a son mélange de familles, visible sur sa page (survol de la Frontière) : à repérer avant d'attaquer.</p>
          <p><b>Essaim</b> : une couvée a ses Bâtiments-Couvée (Extracteur, Couveuse, Bassin génétique, Essaimoir, Frontière) ; le niveau de la couvée est la somme des leurs ; eux grandissent tout seuls, chacun à son tour, un niveau tous les {nombre(c.flottes.combat.palier_s / 86400)} jours chacun, sans projet de personne.</p>
          <p>Une couvée n’est <b>active</b> que si elle a de quoi attaquer : un bastion en service qui l’attire, ou une base à sa portée ({nombre(c.front.hordes.portee_u / 10)} km). Sinon elle est <b>inactive</b> : elle se développe très lentement, sa Couveuse pond à {pourcent(c.front.couvee.rythme_inactive * 100)} de son rythme, pour avoir une horde prête si une de ses sœurs tombe ; elle reprend son plein rythme dès qu’un colon s’installe près d’elle ou qu’un bastion entre en service.</p>
        </article>
        <article id="wiki-stock-couvee">
          <h4>Stock et biomasse<small>D1320 · D1321</small></h4>
          <p>Rien n’apparaît de nulle part. Sa Couveuse pond les larves, son Extracteur tire la biomasse, son Bassin génétique en fait des unités ({nombre(c.front.couvee.biomasse_par_unite)} de biomasse et une larve chacune) qui attendent dans son stock (au plus {nombre(c.front.couvee.stock_max_x)} hordes de son Essaimoir). Une horde ne part qu’avec des unités prises sur ce stock ; celles qui meurent au combat sont perdues, celles qui restent debout rentrent à la couvée (le temps du chemin du retour) et repartiront avec la horde suivante.</p>
          <p>Tuer les unités d’une horde, c’est donc vider la couvée : une couvée qui perd ses hordes met longtemps à en refaire une. Une couvée détruite ne reprend pas ses survivantes.</p>
          <p><b>Tout se paie en biomasse</b> : d’abord grandir ({pourcent(c.front.couvee.croissance_part * 100)} de ce que tire son Extracteur ; ce qu’elle ne peut pas payer, elle ne le grandit pas : une couvée endormie grandit environ deux fois moins vite, une couvée blessée moins encore), puis se soigner ({nombre(c.front.couvee.soin_pct_h, 1)} point de santé par heure au plus, {nombre(c.front.couvee.biomasse_par_pct, 1)} de biomasse chacun), puis refaire les tourelles de sa Frontière ({nombre(c.front.couvee.biomasse_par_tourelle)} de biomasse chacune), enfin ses unités.</p>
          <p>Sa <b>garde</b> est prise sur ses unités prêtes : ce que ta flotte tue chez elle est perdu pour elle, comme ses tourelles abattues. Rasée, elle perd tout son stock.</p>
        </article>
        <article id="wiki-reines">
          <h4>Reines et essaimages<small>D1322</small></h4>
          <p>Une couvée ne pond qu’avec ses reines, une par place de sa Couveuse. Seul le <b>grand nid</b> (la couvée de l’Essaim la plus proche du centre du nid) en fait : {nombre(c.front.couvee.reines_jour, 1)} par jour, {nombre(c.front.couvee.reserve_reines)} prêtes au plus, qu’il donne aux couvées de son Essaim (les plus proches d’abord). Sans grand nid, plus de nouvelles reines : l’Essaim s’éteint lentement. Une couvée détruite <b>ne repousse plus d’elle-même</b> : au plus tôt {nombre(c.flottes.combat.repousse_s / 86400)} jours après, la couvée de son Essaim la plus proche qui en a les moyens (au moins {nombre(c.front.couvee.essaimage_seuil_hordes + c.front.couvee.essaimage_hordes)} hordes de son Essaimoir en stock) y envoie un <b>essaimage</b> : une horde de {nombre(c.front.couvee.essaimage_hordes)} horde(s) d’unités, {nombre(c.front.couvee.essaimage_biomasse)} de biomasse et une reine du grand nid, que tu vois marcher sur la carte.</p>
          <p>Détruire la couvée qui l’envoie avant qu’il arrive l’arrête. Les nids des événements éclosent de la même façon : sans couvée pour les payer, ils n’éclosent pas.</p>
        </article>
        <article id="wiki-hordes">
          <h4>Hordes en marche<small>D720 · D940 · D1300 · D1320 · D1420 · D1426 · D1767 · D1773 · D1793 · D1795</small></h4>
          <p>Son trajet et sa cible ne se montrent qu’au colon visé et à la ligue <b>Support</b> ; les autres voient seulement la horde.</p>
          <p>Prête, la horde part vers sa cible. Sur la carte (couche Essaim), une horde <b>terrestre</b> ne se voit que dans le rayon de la colonie, d’une flotte ou d’une plateforme de surveillance ; une horde aérienne se voit partout. Elle se montre avec son chemin restant pour qui a le droit de le voir : la tête de bête dans son disque à pointes, la pointe vers où elle marche, son nom et son nombre d’unités dessous. Le cercle rouge autour est la zone qu’elle couvre : la place au sol de ses unités, selon leur classe ({Object.entries(c.front.hordes.emprise_u2).map(([k, v]) => `${k} ${nombre(v ?? 0)} u²`).join(', ')}), au moins {nombre(c.front.hordes.rayon_min_u / 10)} km de rayon ; plus pâle pour une horde aérienne.</p>
          <p><b>La croiser</b> : une horde terrestre qui passe sur une flotte au sol (à moins de {nombre(c.front.hordes.contact_u * 100)} m), arrêtée ou en route, l’attaque avec {nombre(c.front.hordes.attaque_pct)} % de chances, une seule fois. À côté de son chemin, même dans le cercle rouge, elle ne fait rien ; en vol non plus. Un vrai combat, avec son replay ; ses unités mortes manquent à sa cible.</p>
          <p><b>Biomasse</b> : chaque bête tuée en laisse de {nombre(c.front.hordes.biomasse_kg.kamikaze ?? 0, 1)} à {nombre(c.front.hordes.biomasse_kg.ruche ?? 0)} kg selon sa classe, dans la place libre de la flotte victorieuse, ou de l’Entrepôt quand la horde attaque la base.</p>
          <p><b>Lui couper la route</b> : depuis sa fiche sur la carte, une flotte armée part l’attendre sur son chemin et la combat à coup sûr, horde aérienne comprise. Un <b>essaimage</b> anéanti ne refonde pas sa couvée, et aucun autre ne part avant {dureeJeuReel(c.flottes.combat.repousse_s)}. Une horde sur {nombre(100 / c.front.hordes.part_aerienne_pct)} environ est <b>aérienne</b> (seulement les unités volantes de la couvée, dont une au moins frappe le sol, en ligne droite, que seules les montagnes détournent, {nombre(c.front.hordes.vitesse_air_u_h / 10)} km/h réels) ; les autres sont <b>terrestres</b> (les unités au sol, {nombre(c.front.hordes.vitesse_sol_u_h / 10)} km/h réels sur le coût des cases) et suivent les chemins de la saison, de la marée et des barrages, recalculés à chaque changement en route.</p>
          <p>Sans chemin au sol vers sa cible, seules les unités volantes de sa horde partent ; ses unités au sol restent dans son stock jusqu’à ce qu’un chemin existe. Une horde au sol qu’un barrage rompu coupe de sa cible <b>change de cible</b> : la plus proche qu’elle peut atteindre d’où elle est (un autre bastion en service si elle allait sur un bastion, sinon une autre base à sa portée, à sa mesure) ; s’il n’y en a aucune, elle passe quand même par son ancien chemin.</p>
        </article>
        <article id="wiki-groupes">
          <h4>Petits groupes de l’Essaim<small>D2032</small></h4>
          <p>De {c.front.maraudes.unites[0]} à {c.front.maraudes.unites[1]} bêtes, jamais un tank, prises sur les unités prêtes d’une vraie couvée (il lui en reste au moins {nombre(c.front.maraudes.garde_min)}) ; les survivantes y rentrent. Au plus {c.front.maraudes.max} dehors par planète, un départ toutes les {duree(c.front.maraudes.ecart_s)} au plus tôt. Elles rôdent à plus de {nombre(c.front.maraudes.ecart_u * c.flottes.regles.km_par_u)} km des colonies, des Superviseurs, des bastions, des Métropoles, de la Capitale et des infrastructures.</p>
          <p><b>La rencontre</b> : à moins de {nombre(c.front.maraudes.flair_u * c.flottes.regles.km_par_u)} km d’un véhicule au sol, le groupe lui court après pendant {nombre(c.front.maraudes.poursuite_s)} s ; une flotte rapide, ou qui passe assez loin, le distance. Une flotte attaquée s’arrête là : elle ne reprend pas sa route seule. Mesuré : deux trajets de 100 km sur cent finissent en attaque sans rien faire, un sur deux cents en contournant.</p>
          <p><b>L’alerte</b> : une flotte voit un groupe à {nombre(c.front.maraudes.guet_u * c.flottes.regles.km_par_u)} km au moins. Le colon lit le temps avant le contact ; <b>Contourner</b> refait la route au large, vers le même but. Une route choisie après l’alerte l’évite d’elle-même.</p>
          <p><b>Extermination</b> : le premier Superviseur qui voit le groupe offre une mission, {nombre(c.front.maraudes.prime_unite_tx)} TX par bête, mis de côté par le Trésor public. Une seule par groupe, même s’il sort et revient. Prise, elle dure jusqu’au retour du groupe ; sans preneur, elle disparaît après {duree(c.front.maraudes.mission_s)} et la prime revient au Trésor. PROVISOIRE (Q-K382).</p>
        </article>
        <article id="wiki-cibles">
          <h4>Cibles des hordes<small>D938 · D1437</small></h4>
          <p>Seuls les bastions à moins de {nombre(c.front.hordes.rayon_nid_u / 10)} km du grand nid sont <b>actifs</b> ; les autres attendent en réserve. Un bastion actif en service <b>attire</b> les attaques des couvées à moins de {nombre(c.front.hordes.rayon_attraction_u / 10)} km : leurs hordes marchent sur lui et lui ôtent jusqu’à {nombre(c.front.hordes.degats_bastion_pct)} points d’état (pour une horde de la force d’une horde du plus haut niveau ; la moitié s’il tient, le quart avec le renfort des colons).</p>
          <p>Attirée par un bastion, une couvée pond ses hordes {nombre(c.front.hordes.cadence_bastion)} fois plus vite. Une couvée <b>isolée</b> attaque la base d’un colon à moins de {nombre(c.front.hordes.portee_u / 10)} km (une à la fois, pas pendant la prise en main) ; une base dans le rayon d’un bastion actif ne reçoit que la horde du jour. Contre une base, la taille de la horde suit le niveau de la base, puis ses dernières attaques (voir « Défense de la colonie ») ; au moins {nombre(c.front.hordes.force_min, 1)} de puissance. Elle a toujours de quoi frapper au sol, et ôte au plus {nombre(c.flottes.combat.defense.degats_max_pct)} points d’état. <b>Au moins une par jour réel</b> : chaque horde arrive {nombre(c.front.hordes.attaque_h[0])} à {nombre(c.front.hordes.attaque_h[1])} h réelles après la précédente, à une heure tirée au sort sur l’horloge des planètes (la vitesse du panneau d’essai n’y change rien, D2048), jamais à moins de {nombre(c.front.hordes.ecart_min_h)} h d’elle ; si aucune couvée voisine ne la lance, la plus proche qui a des unités l’envoie.</p>
          <p>Elle devient la horde de la base : le Périmètre dit la chance de la repousser, et Open Security ce qu’un contrat y change ; détruire sa couvée avant l’arrivée l’arrête.</p>
          <p><b>Priorités</b> : les bastions d’abord, puis les bases des colons, et très rarement les Superviseurs : une horde sur {nombre(100 / c.front.hordes.superviseur_pct)} environ qui viserait une base frappe plutôt le Superviseur le plus proche à portée de sa couvée ; elle lui ôte jusqu’à {nombre(c.front.hordes.degats_superviseur_pct)} points d’état (horde du plus haut niveau), qu’il répare ensuite comme après un sabotage.</p>
        </article>
        <article id="wiki-ver">
          <h4>Ver de l’Essaim<small>D991 · D994</small></h4>
          <p>Dès le niveau {c.front.hordes.ver_niveau}, une couvée peut faire sortir ses hordes au sol par un ver, sur un point de base (un emplacement, libre ou pris) à moins de {nombre(c.front.hordes.ver_rayon_u / 10)} km d’elle, le plus proche de sa cible et jamais à moins de {nombre(c.front.hordes.ver_ecart_u / 10)} km de celle-ci : la horde arrive bien plus vite. Sur la carte, un cercle rouge à dents marque l’endroit. Les hordes volantes partent toujours de la couvée. Un cas rare : {c.front.hordes.ver_auto ? 'la couvée s’en sert d’elle-même' : 'aucune couvée ne s’en sert d’elle-même ; seule l’équipe d’animation le décide'}.</p>
        </article>
        <article id="wiki-gestion-couvee">
          <h4>Prendre une couvée en charge<small>D1302</small></h4>
          <p>Une couvée est en automatique tant que personne ne s’en charge (l’Essaim choisit ses cibles et lance ses hordes dès qu’elles sont prêtes). Un compte admin (ou l’Esprit de l’Essaim, par ses ordres) peut la prendre en charge : retenir ses hordes (la horde prête attend), leur choisir une cible (un bastion, un Superviseur, une base) et une voie (au sol ou par les airs, si elle a les unités pour). Sans geste pendant {nombre(c.front.gestion_abandon_h)} h, elle repasse en automatique.</p>
        </article>
        <article id="wiki-essaims">
          <h4>Les Essaims</h4>
          <table>
            <thead><tr><th></th><th>Essaim</th><th>Planète d’origine</th></tr></thead>
            <tbody>
              {#each c.front.essaims.liste as e (e.id)}
                <tr><td class="vig"><span class="pastille" style:background={e.couleur}></span></td><td>{e.nom}</td><td>{planetesNoms[e.planete] ?? e.planete}</td></tr>
              {/each}
            </tbody>
          </table>
          <p>Deux couvées d’Essaims différents à moins de {nombre(c.front.essaims.rivalite_u)} u se combattent ; chacune ôte {nombre(c.front.essaims.rivalite_h * 100, 1)} % de santé par heure à l’autre. Une couvée venue d’ailleurs porte les couleurs de son Essaim. <i>Chiffres provisoires</i> (Q-K117).</p>
        </article>
        <article id="wiki-prise">
          <h4>Prise des structures</h4>
          <p>L’Essaim ne détruit pas les Superviseurs, les Métropoles ni la Capitale, il les <b>prend</b>. Chacune est gardée par le bastion le plus proche ; quand ce bastion est infecté, elle est <b>menacée</b>, et au bout de {duree(c.front.essaims.prise_s)} elle est prise : hors service (plus de tchat ni d’infos dans sa région, plus de relais pour les lots, plus de chantiers pour la Capitale).</p>
          <p>Une structure prise menace à son tour celles à moins de {nombre(c.front.essaims.contagion_u)} u, de proche en proche. Dès que le bastion qui la garde est nettoyé, la contagion qui en partait s’éteint et ses structures sont <b>reprises</b>. Sur la carte, un anneau pointillé aux couleurs de l’Essaim les entoure ; NNN annonce chaque prise et chaque reprise.</p>
        </article>
        <article id="wiki-fin">
          <h4>Colonisation totale<small>D1322</small></h4>
          <p>Tous les bastions infectés et toutes les structures prises, la planète est <b>perdue</b>. Ses colons n’y jouent plus : les purificateurs de l’Impératrice viennent la détruire. Ils ne perdent pas leur partie (D2050) : l’Empire évacue leur colonie, avec tout ce qu’elle possède, vers la planète encore debout de leur choix. Son Essaim débarque alors sur chacune des autres planètes ({c.front.essaims.invasion_couvees} couvées, à {nombre(c.front.essaims.invasion_ecart_u)} u d’une couvée locale) : elles sont prises sur ses stocks ({pourcent(c.front.essaims.invasion_part * 100)} de ses unités, partagées entre elles, et une reine chacune) ; sans reine, pas d’invasion.</p>
        </article>
        <article id="wiki-horloge">
          <h4>Le monde vit sans toi<small>D1194</small></h4>
          <p>Toutes les 10 minutes, chaque planète habitée avance, même si aucun colon n’est connecté : ses bastions consomment, les trains de la Capitale partent et arrivent, ses ateliers produisent, les couvées pondent et les hordes marchent. Rien n’y est pris ni donné à ta base : tu retrouves seulement le front tel qu’il a vécu.</p>
        </article>
        </section>
      {/if}
      {#if montre('carte')}
        <section class="chapitre" id="wiki-chapitre-carte">
        <h3>La carte et ses dangers</h3>
        <article id="wiki-coordonnees">
          <h4>Coordonnées<small>D1137 · D1191</small></h4>
          <p>La carte est quadrillée en cases K de 30 km, une lettre de colonne (A à P) et une lettre de ligne (A à J) : « K / C ». De près, chaque case K se divise en 10 × 10 cases de 3 km (« G6 »). Les coordonnées sous le curseur se précisent avec le zoom : K / C, K4 / C2, K42 / C22. Les noms des infrastructures de l’État (mines, usines…) ne s’écrivent qu’en K42.</p>
        </article>
        <article id="wiki-carte-vivante">
          <h4>Carte animée<small>D1750 à D1759 · D2004</small></h4>
          <p>L’eau, le mucus, les nuages et les dangers sont animés par la carte graphique du joueur, à partir des images des planètes : le serveur n’envoie rien de plus. Trois qualités et une version fixe, choisies toutes seules ou avec [F3]. La végétation ne bouge pas. Le joueur peut couper les animations dans ses réglages : la carte montre alors une image fixe. Quittée pour une autre vue, elle reste en mémoire trois minutes : l’eau et les marais sont là au retour.</p>
          <p><b>Éclipse</b> : la nuit ne tombe que lorsque la planète s’aligne avec une autre. C’est le signal du saut court : l’ombre entre quand la fenêtre s’ouvre, couvre la planète pendant tout l’alignement, et ressort quand elle se ferme.</p>
          <p>Code : client/src/lib/surface ; ce qui est eau ou mucus : client/src/lib/matiere.worker.ts ; un effet par sorte de danger : client/src/lib/surface/dangers.ts ; l’éclipse : client/src/lib/eclipse.ts.</p>
        </article>
        <article id="wiki-vue">
          <h4>Portée de vue<small>D851 · D1189 · D1300 · D1329 · D1794</small></h4>
          <p>Sans radar, la colonie voit à {nombre(c.production.perimetre.vue_u / 10)} km, et un pillard qui passe dans ce cercle a {nombre(c.production.perimetre.vue_chance_pct)} % de chance d’être vu (tiré une fois par pillard) ; un radar posé au Commandement multiplie cette vue ({c.production.perimetre.radar.map((r) => `× ${nombre(r.vue_x, 1)}`).join(', ')}) et rien n’y passe inaperçu. Le cercle autour d’une flotte est sa vue : là où elle voit passer une flotte ennemie (celle de son meilleur véhicule, multipliée de même par son Radar).</p>
        </article>
        <article id="wiki-saisons">
          <h4>Saisons et marées<small>D632 · D1013 · D1575</small></h4>
          <img class="banniere" src={fondDe('teide')} alt="" loading="lazy" />
          <p>Chaque planète a <b>12 cartes de passage</b> : 4 saisons, une par semaine, et 3 temps de marée. La marée tourne sur <b>24 h, en miroir</b> : 9 h de marée haute d’un côté de la planète (l’autre côté est bas), 3 h de <b>mi-marée</b>, 9 h de marée haute de l’autre côté, puis 3 h de mi-marée. Le premier côté tourne avec la saison : <b>ouest</b> au printemps, <b>nord-ouest</b> en été, <b>est</b> en automne, <b>nord-est</b> en hiver ; la carte l’écrit en toutes lettres (D1575). Un changement de saison tombe toujours avec le début d’une marée du premier côté (le lundi à 0 h).</p>
          <p>Les cases sont libres, lentes (×2,5 : montagne, neige, haut-fond, glace, sous-bois) ou infranchissables (mer profonde, haute montagne, marais, fourré du printemps) ; les flottes qui volent ignorent la carte. Les marais dessinés sur la carte (D1780) sont un décor : on les traverse.</p>
        </article>
        <article id="wiki-trajets">
          <h4>Trajets recalculés<small>D695 · D894 · D896 · D942</small></h4>
          <p>À chaque changement de marée, de saison ou de barrage, un trajet au sol en route repart, depuis le point atteint, sur le meilleur chemin de la nouvelle carte. S’il n’y en a plus, la flotte s’arrête au bord de l’eau, ou reste prise dans l’eau jusqu’au changement de marée qui libère sa case (le remorquage la ramène à la base). Les hordes de l’Essaim n’attendent pas la marée : c’est elle qui leur ouvre ou leur ferme des chemins (voir « Hordes en marche »).</p>
          <p>Pendant la prise en main, la mer reste à mi-marée. Un barrage qui cède <b>pendant</b> un trajet déjà lancé le fait repartir lui aussi, depuis le point atteint quand il a cédé, vers le même but et avec la même mission (attaque, ravitaillement de bastion, poursuite, couverture) ; sans chemin, la route est coupée comme par la marée.</p>
        </article>
        <article id="wiki-barrages">
          <h4>Barrages<small>D1000 · D1004 · D1458</small></h4>
          <p>3 par planète, sur la carte avec leur état. Sous {nombre(50)} % d’état, un barrage <b>cède</b> : sa crue dure jusqu’à la fin de la saison, ou jusqu’à ce qu’il soit réparé à 100 %. Elle se voit en bleu sur la carte. Son canal et ses cours d’eau montent (eau basse, franchissable mais lente) et les rivières qu’ils rejoignent débordent jusqu’à la mer (fermées au printemps, en été et en automne, lentes en hiver quand la glace tient). Les trajets au sol roulent alors sur la carte de rupture du barrage, au temps de marée du moment.</p>
          <p><b>L’attaquer</b> : seulement par un colon d’une autre planète, comme un sabotage, avec une <b>Charge de brèche</b> en soute (camps de marché noir, {nombre(c.marche_noir.article.find((a) => a.objet === 'charge_breche')?.prix_tx ?? 0)} TX, interdite), perdue à l’attaque : elle ôte 25 points de plus que les armes de la flotte. Les hordes et les événements ne le touchent pas.</p>
          <p><b>Le réparer</b> : seulement par les plaques des colons, depuis sa fiche ; ni robots ouvriers, ni réparation seule. À la saison suivante, l’État l’a refait.</p>
        </article>
        <article id="wiki-foret">
          <h4>Forêt dense<small>D1002 · D1003 · D1010</small></h4>
          <p>Une par saison, à des endroits différents d’une saison à l’autre. Une flotte au sol qui y passe est cachée aux radars des Superviseurs (pas une flotte qui vole) et va <b>0,8 fois</b> moins vite (provisoire) : les trajets au sol en tiennent compte.</p>
        </article>
        <article id="wiki-dangers">
          <h4>Dangers<small>D811 · D815 · D827 · D1766 · D1795</small></h4>
          <p>Chacun naît sur son terrain : {c.dangers.sorte.filter((g) => g.terrain).map((g) => `${(dangers[g.id]?.nom ?? g.id).toLowerCase()} (${TERRAINS[g.terrain!]})`).join(', ')}. Sans ce terrain à portée, il n’a pas lieu.</p>
          <p>Toutes les {duree(c.dangers.regles.periode_s)}, la planète tire jusqu’à {nombre(c.dangers.regles.places)} dangers ({nombre(c.dangers.regles.chance_pct)} % de chance chacun). Un trajet n’ôte jamais plus de {nombre(c.dangers.regles.degats_max_pct)} % d’état à un véhicule.</p>
          <table>
            <thead><tr><th>Danger</th><th>Rayon</th><th>Durée</th><th>Effet</th></tr></thead>
            <tbody>
              {#each c.dangers.sorte.filter((g) => garde(g.id, dangers[g.id]?.nom, dangers[g.id]?.famille)) as g (g.id)}
                <tr><td>{dangers[g.id]?.nom ?? g.id}<br /><span class="id">{dangers[g.id]?.famille ?? g.famille}</span></td><td>{nombre(g.rayon_u * c.flottes.regles.km_par_u, 1)} km</td><td>{duree(g.duree_s)}</td><td class="petit">{dangers[g.id]?.effet ?? '—'}</td></tr>
              {/each}
            </tbody>
          </table>
          {#each c.dangers.sorte.filter((g) => g.pres_etat_pct > 0) as g (g.id)}
            <p><b>{dangers[g.id]?.nom ?? g.id}</b> : un nuage de {nombre(2 * g.rayon_u * c.flottes.regles.km_par_u)} km de large. Dedans, aucun Superviseur ne voit une flotte, au sol ou en vol : ce qui est dessiné est ce qui cache. {nombre(g.pres_etat_pct)} fois sur 100, il naît contre un Superviseur, une Métropole ou la Capitale, sans les recouvrir.</p>
          {/each}
          <p><b>Tempête solaire</b> : {nombre(c.dangers.tempete_solaire?.chance_pct ?? 0)} % de chance par jour, pendant {duree(c.dangers.tempete_solaire?.duree_s ?? 0)}. Elle allume {nombre(c.dangers.tempete_solaire?.feux ?? 0)} feux et {nombre(c.dangers.tempete_solaire?.brasiers.nombre ?? 0)} brasiers, qui avancent vers les Superviseurs et leur ôtent {nombre(c.dangers.tempete_solaire?.brasiers.degats_pct_h ?? 0)} points d’état par heure une fois dessus.</p>
          <p><b>Blackout</b> : {nombre(c.capitale.blackout.chance_pct)} % de chance par jour, pendant {duree(c.capitale.blackout.duree_s)} : les réseaux de la Capitale tombent, ses abonnés restent servis.</p>
        </article>
        <article id="wiki-meteo">
          <h4>Météo au combat<small>D810 · D1140</small></h4>
          <p>Un combat qui se joue dans un danger du ciel perd de la précision, pour les deux camps : {c.dangers.sorte.filter((g) => g.tirs_pct > 0).map((g) => `${((textes.jeu.planete.dangers as Record<string, { nom: string }>)[g.id]?.nom ?? g.id)} −${nombre(g.tirs_pct)} %`).join(', ')}. Dans plusieurs à la fois, celui qui gêne le plus compte. On peut attendre qu’il passe.</p>
        </article>
        {#if c.dangers.ver}
        <article id="wiki-vers">
          <h4>Vers des sables<small>D820 · D1131 · D1173</small></h4>
          <p>Sous terre, un ver ne se voit que de tout près (le sol vibre, en K42). Quand il va surgir derrière une de tes flottes au sol, le Canal Radio le dit {nombre(c.dangers.ver.teaser_s)} s avant, et le sol tremble autour d’elle sur la carte, à tous les zooms : c’est le moment de filer.</p>
        </article>
        {/if}
        <article id="wiki-spots">
          <h4>Événements à ramasser<small>D636 · D652 · D1178 · D1186 · D1318 · D1415 · D1438 · D1777 · D1778 · D1870 · D1878 · D2070 · D2074</small></h4>
          <p>Chaque heure, la planète reçoit des événements à ramasser, {nombre(c.evenements.regles.par_colon, 1)} par colon actif dans l’heure (au plus {nombre(c.evenements.regles.max_par_periode)}). Ils tombent <b>d’abord là où des colons jouent</b> (la carte est coupée en {c.evenements.regles.secteurs[0] * c.evenements.regles.secteurs[1]} secteurs) : être actif sur la carte rapporte. Sortes : {c.evenements.sorte.filter((s) => !s.planetaire && !s.prive_s).map((s) => (textes.jeu.planete.butins as Record<string, string>)[s.id] ?? s.id).join(', ')}. Une fois par jour, un événement de toute la planète : {c.evenements.sorte.filter((s) => s.planetaire).map((s) => (textes.jeu.planete.butins as Record<string, string>)[s.id] ?? s.id).join(', ').toLowerCase()}. Le premier qui arrête une flotte dessus l’emporte.</p>
          <p><b>Privés, puis publics</b> : {c.evenements.sorte.filter((s) => s.prive_s > 0 && s.poids > 0).map((s) => (textes.jeu.planete.butins as Record<string, string>)[s.id] ?? s.id).join(', ').toLowerCase()}. Ils naissent pour un colon, un toutes les {duree(c.evenements.appels.periode_s)}, de {nombre(c.evenements.appels.loin_u[0] * c.flottes.regles.km_par_u)} à {nombre(c.evenements.appels.loin_u[1] * c.flottes.regles.km_par_u)} km de sa base, {c.evenements.appels.max} au plus en même temps. Lui seul les voit pendant {duree(c.evenements.sorte.find((s) => s.id === 'bandits')?.prive_s ?? 0)} ; ensuite ils sont à tous, jusqu’à {duree(c.evenements.sorte.find((s) => s.id === 'bandits')?.duree_s ?? 0)} après leur apparition ({duree(c.evenements.sorte.find((s) => s.id === 'filon')?.duree_s ?? 0)} pour un astéroïde). Les points d’une quête restent au colon, sans limite de temps ; un butin perdu avant d’être livré remet son étape sur la carte (D2028).</p>
          <p>Les survivants d’un appel de détresse se déposent dans une Métropole, une Résidence ou à la Capitale ({nombre(c.evenements.regles.prime_survivant_tx)} TX chacun) dans les {duree(c.evenements.regles.delai_survivants_s)} qui suivent leur montée à bord, sinon l’État vient les chercher et la prime est perdue ; un camp de bandits ou un nid ne se nettoie qu’avec une flotte armée. Un camp de bandits se prend par un <b>vrai combat</b>, qui se revoit et a son rapport (D2037). C’est un campement de fortune, sans tourelle : des hommes à pied, et parfois un véhicule léger ({nombre(c.flottes.combat.bandits.find((b) => b.genre === 'technique')?.chance_pct ?? 0)} % des camps dès le niveau {c.flottes.combat.bandits.find((b) => b.genre === 'technique')?.des_niveau ?? 0}) ou un blindé ({nombre(c.flottes.combat.bandits.find((b) => b.genre === 'blinde')?.chance_pct ?? 0)} % dès le niveau {c.flottes.combat.bandits.find((b) => b.genre === 'blinde')?.des_niveau ?? 0}). Il se mesure au colon : ses pillards sont du niveau 1 + Commandement / {c.evenements.regles.bandits_niveaux} du colon qui attaque, à la mesure de ce que sa colonie peut remporter ; perdu, la flotte garde ses dégâts, le camp garde ses pertes et <b>s’en va au bout de {duree(c.evenements.appels.repasse_s)}</b> : le temps d’une seconde attaque, par une autre flotte. Le camp d’une quête attend.</p>
          <p>La flotte emporte <b>ce qui tient</b> dans sa soute, surcharge comprise, et sa Cuve (les objets entiers d’abord, puis le vrac), le reste est perdu ; une soute déjà pleine n’attaque pas. C’est vrai de tout ce qui se ramasse sur la carte, appels de détresse compris.</p>
        </article>
        <article id="wiki-ouvrages">
          <h4>Filons, convois, courses, fugitifs, réparations<small>D1873 à D1877 · D2029</small></h4>
          {#each c.evenements.sorte.filter((s) => s.minerais.length > 0) as s (s.id)}
            <p><b>{(textes.jeu.planete.butins as Record<string, string>)[s.id]}</b> : {nombre(s.quantite)} kg, d’un minerai selon le Commandement, le suivant tous les {s.minerais_niveaux} niveaux : {s.minerais.map((o) => nomObjet(o)).join(', ')}. {s.vole ? 'Il ne naît que pour un colon qui a un Extracteur volant, et seul un Extracteur volant l’extrait.' : `Jamais annoncé : l’équipier qui cartographie le trouve, une fois sur ${nombre(100 / s.trouvaille_pct)} trouvailles. Devenu public, chacun se sert dans ce qui reste.`}</p>
          {/each}
          <p><b>Extraire</b> prend du temps, sur place : {nombre(c.flottes.extraction.vaisseau_kg_s)} kg/s par Extracteur, {nombre(c.flottes.extraction.module_kg_s)} kg/s par véhicule avec une Foreuse de bord (elle occupe tout l’Atelier : c’est elle ou un Radar). La flotte prend ce qui tient ; arrêtée avant la fin, elle garde sa part et le reste retourne au filon du colon.</p>
          {#each c.evenements.sorte.filter((s) => s.id === 'convoi') as s (s.id)}
            <p><b>Convoi en panne sèche</b> : {nombre(s.besoin.carburant ?? 0)} kg de carburant contre {nombre(s.prime_tx)} TX et ce que donne la table des butins. Pour un colon qui a un Ravitailleur : {nombre((s.besoin.carburant ?? 0) * s.gros_x)} kg contre {nombre(s.prime_tx * s.gros_prime_x)} TX. La flotte garde toujours de quoi rentrer.</p>
          {/each}
          {#each c.evenements.sorte.filter((s) => s.course_marge > 0) as s (s.id)}
            <p><b>Course médicale</b> : très rare (D1797) ; un médicament à porter dans une Métropole, une Résidence ou à la Capitale, à {nombre(s.course_u[0] * c.flottes.regles.km_par_u)} à {nombre(s.course_u[1] * c.flottes.regles.km_par_u)} km. Il faut un Intercepteur. Prise, la flotte part et livre toute seule. Elle a le temps d’un Fox en bon état par la route, plus {pourcent((s.course_marge - 1) * 100)} : à l’heure, {nombre(s.prime_tx)} TX ; trop tard, le blessé meurt et rien n’est payé.</p>
          {/each}
          {#each c.evenements.sorte.filter((s) => s.haltes > 0) as s (s.id)}
            <p><b>Fugitif</b> (public) : {s.haltes} haltes de {duree(s.halte_s)}, dans un véhicule à {nombre(s.sante * 100)} % d’état. « Intercepter » envoie la flotte à la première halte qu’elle atteint à temps. Son véhicule tombé à 0 %, il monte à bord ; livré dans une Métropole ou à la Capitale, il vaut {nombre(c.evenements.regles.prime_fugitif_tx)} TX.</p>
          {/each}
          {#each c.evenements.sorte.filter((s) => s.travail_s > 0) as s (s.id)}
            <p><b>{(textes.jeu.planete.butins as Record<string, string>)[s.id]}</b> (public) : un Réparateur, {Object.entries(s.besoin).map(([o, q]) => `${nombre(q ?? 0)} × ${nomObjet(o)}`).join(', ')}, {duree(s.travail_s)} de travail (partagés entre les Réparateurs de la flotte), {nombre(s.prime_tx)} TX à la fin.</p>
          {/each}
        </article>
        <article id="wiki-butins">
          <h4>Butins<small>D631 · D977 · D1187 · D1826 · D1872 · D2078</small></h4>
          <p>Un butin se compte en <b>dizaines de kilos</b>, jamais en centaines : on avance petit à petit. Seuls un filon ou un astéroïde, qui demandent d’extraire sur place, donnent plus.</p>
          <p>Chaque butin donne en plus, parfois, un objet <b>qui sert à ce colon à cet instant</b> : ouvert à son niveau de Commandement et à sa ligue, et dont son Entrepôt manque. La liste complète est dans Technique, « Table des butins ».</p>
          <p><b>Ce qui manque</b> : {nombre(c.butins.besoin.chance)} % des butins donnent aussi {nombre(c.butins.besoin.part_pct)} % de ce qui manque à la pièce de sa quête ou, sans pièce à remonter, aux prochains niveaux de ses bâtiments ({nombre(c.butins.besoin.poids_max_kg)} kg au plus). Après {c.butins.besoin.camps_vides_max} camps sans rien d’utile, le suivant donne forcément.</p>
          <p><b>Épaves des événements</b> : le butin, le même pour tous sur la carte, se ramasse à la mesure du colon, comme les trouvailles de l'équipage.</p>
          <p><b>À la mesure du colon</b> : les matières montent de {nombre(c.flottes.interet.par_niveau * 100)} % par niveau du Commandement. Les équipements, comme les pompes d’un conteneur, montent de {nombre(c.flottes.interet.equipement_par_niveau * 100)} % par niveau (arrondi en dessous) et gagnent une génération tous les {c.flottes.interet.generation_tous} niveaux, jusqu’à la Gen {['', 'I', 'II', 'III', 'IV', 'V'][c.flottes.interet.generation_max]}. Au-dessus, ils se fabriquent ou s’achètent : ils ne se trouvent pas.</p>
        </article>
        </section>
      {/if}
      {#if montre('objets')}
        <section class="chapitre" id="wiki-chapitre-objets">
        <h3>Objets</h3>
        <article id="wiki-objets">
          <h4>Tous les objets</h4>
          <table>
            <thead><tr><th></th><th>Id</th><th>Nom</th><th>Compte</th><th>Poids</th><th>Prix</th><th>S’utilise</th></tr></thead>
            {#each objetsParCategorie as [categorie, liste] (categorie)}
              <tbody>
                <tr class="groupe"><th colspan="7"><span class="pastille" style:background={teinteCategorie(categorie)}></span>{categories[categorie] ?? categorie} ({liste.length})</th></tr>
                {#each liste as o (o.id)}
                  <tr>
                    {@render vignette(photoObjet(o.id))}
                    <td class="id">{o.id}</td><td>{nomObjet(o.id)}{#if descriptionObjet(o.id)}<br /><span class="petit humour">{descriptionObjet(o.id)}</span>{/if}{#if usageObjet(c, o.id)}<br /><span class="petit">{usageObjet(c, o.id)} {sertAFabriquer(c, o.id)}</span>{/if}</td>
                    <td>{o.vrac ? 'kg' : 'unités'}</td><td>{nombre(o.poids_kg, 1)} kg</td><td class="petit">{prixTexte(o.id) || '—'}</td>
                    <td class="petit">{ouSUtilise(c, o.id).join(' · ') || '—'}</td>
                  </tr>
                {/each}
              </tbody>
            {/each}
          </table>
        </article>
        </section>
      {/if}
      {#if montre('technique')}
        <section class="chapitre" id="wiki-chapitre-technique">
        <h3>Technique</h3>
        <article id="wiki-variables">
          <h4>Variables du serveur</h4>
          <table>
            <thead><tr><th>Variable du serveur</th><th>À quoi elle sert</th><th>En production</th></tr></thead>
            <tbody>
              {#each VARIABLES.filter(([nom, sert]) => garde(nom, sert)) as [nom, sert, prod] (nom)}<tr><td class="id">{nom}</td><td class="petit">{sert}</td><td>{prod}</td></tr>{/each}
            </tbody>
          </table>
        </article>
        <article id="wiki-refus">
          <h4>Codes de refus</h4>
          <table>
            <thead><tr><th>Code</th><th>Message au joueur</th></tr></thead>
            <tbody>
              {#each Object.entries(refus).filter(([k, v]) => garde(k, v)) as [code, message] (code)}
                <tr><td class="id">{code}</td><td>{message}</td></tr>
              {/each}
            </tbody>
          </table>
        </article>
        <article id="wiki-table-butins">
          <h4>Table des butins<small>D1187 · D1871 · D1872</small></h4>
          <p>Une ligne compte si le Commandement est dans ses niveaux, si le colon est de sa ligue, et tant que son Entrepôt a moins que « Utile sous ». La chance est tirée une fois par butin. S’y ajoute parfois ce qui manque au colon (chapitre La carte et ses dangers, « Butins »).</p>
          <table>
            <thead><tr><th></th><th>Objet</th><th>Quantité</th><th>Chance</th><th>Niveau</th><th>Utile sous</th><th>Où</th></tr></thead>
            {#each GROUPES_BUTINS as [ligue, nom] (nom)}
              {@const lignes = c.butins.ligne.filter((l) => (ligue === null ? l.ligues.length === 0 : l.ligues.includes(ligue)) && garde(l.objet, nomObjet(l.objet), nom)).sort((a, b) => a.niveau_min - b.niveau_min || b.chance - a.chance)}
              {#if lignes.length > 0}
                <tbody>
                  <tr class="groupe"><th colspan="7">{nom} ({lignes.length})</th></tr>
                  {#each lignes as l, i (i)}
                    {@const vrac = c.objets.objet.find((o) => o.id === l.objet)?.vrac ?? false}
                    <tr>
                      {@render vignette(photoObjet(l.objet))}
                      <td>{nomObjet(l.objet)}</td>
                      <td>{nombre(l.quantite)}{vrac ? ' kg' : ''}</td>
                      <td>{nombre(l.chance)} %</td>
                      <td>{l.niveau_max > 1000 ? `${l.niveau_min} et plus` : `${l.niveau_min} à ${l.niveau_max}`}</td>
                      <td>{nombre(l.jusqu_a ?? l.quantite * (vrac ? 10 : 2))}{vrac ? ' kg' : ''}</td>
                      <td class="petit">{l.sources.map((s) => (textes.jeu.planete.interets as Record<string, string>)[s] ?? (textes.jeu.planete.butins as Record<string, string>)[s] ?? s).join(', ')}</td>
                    </tr>
                  {/each}
                </tbody>
              {/if}
            {/each}
          </table>
          {#each c.quetes.quete as q (q.id)}
            <h5>Quête : {texteQuete(q.id)?.titre ?? q.id}</h5>
            <table>
              <thead><tr><th>Étape</th><th>Où</th><th>Le butin</th><th>À réunir</th><th>Pièce remontée</th></tr></thead>
              <tbody>
                {#each q.etape as e (e.id)}
                  <tr>
                    <td>{texteEtape(q.id, e.id)?.lieu ?? texteEtape(q.id, e.id)?.but ?? e.id}</td>
                    <td>{e.sorte ? `${nombre(e.loin_u * c.flottes.regles.km_par_u)} km` : '—'}{e.niveau ? `, camp de niveau ${e.niveau}` : ''}</td>
                    <td class="petit">{enListe({ ...e.contenu, ...e.remorque })}</td>
                    <td class="petit">{enListe(e.demande)}</td>
                    <td class="petit">{enListe(e.rend)}</td>
                  </tr>
                {/each}
              </tbody>
            </table>
          {/each}
        </article>
        <article id="wiki-valeurs">
          <h4>Toutes les valeurs</h4>
          <p>Tout ce que le moteur donne au jeu, tel quel : ce qui n’est pas décrit ailleurs est ici. Avec la recherche, les {VALEURS_MAX} premières valeurs dont le nom ou le contenu correspond s’affichent.</p>
          {#if cherche}
            <table>
              <thead><tr><th>Valeur</th><th>Contenu</th></tr></thead>
              <tbody>{#each valeurs as [chemin, valeur] (chemin)}<tr><td class="id">{chemin}</td><td>{valeur}</td></tr>{/each}</tbody>
            </table>
          {:else}
            <div class="arbre">{#each Object.entries(c) as [cle, valeur] (cle)}<ArbreValeurs nom={cle} {valeur} />{/each}</div>
          {/if}
        </article>
        </section>
      {/if}
      </div>
    </div>
  {/if}
</section>

<style>
  .wiki {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 18px 20px 40px;
    background: rgba(4, 10, 22, 0.86);
    border: 1px solid rgba(120, 190, 255, 0.16);
    color: #c9dbef;
  }
  h2 {
    font-size: 28px;
    letter-spacing: 4px;
  }
  .corps {
    min-width: 0;
    scroll-margin-top: 12px;
  }
  h3 {
    font: 700 22px var(--titre);
    letter-spacing: 1px;
    color: #fff;
  }
  .chapitre {
    display: flex;
    flex-direction: column;
    gap: 14px;
    margin-bottom: 28px;
  }
  .chapitre:global([hidden]),
  article:global([hidden]) {
    display: none;
  }
  article {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px 16px 16px;
    overflow-x: auto;
    background: rgba(8, 18, 34, 0.72);
    border: 1px solid rgba(120, 190, 255, 0.12);
    scroll-margin-top: 12px;
  }
  article > p {
    max-width: 92ch;
    margin: 0;
    font-size: 14px;
    line-height: 1.55;
  }
  article > p :global(b) {
    color: #f0f7ff;
  }
  h4 {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 2px 12px;
    margin: 0;
    font: 700 16px var(--titre);
    letter-spacing: 0.5px;
    color: #9fdcff;
  }
  h4 small {
    font: 11px var(--mono);
    color: #7f98ba;
  }
  .lab {
    font: 700 10px var(--titre);
    letter-spacing: 2px;
    color: #ffb547;
    text-transform: uppercase;
  }
  .deux {
    display: grid;
    grid-template-columns: 230px minmax(0, 1fr);
    gap: 24px;
    align-items: start;
  }
  .outils {
    position: sticky;
    top: 0;
    display: flex;
    flex-direction: column;
    gap: 10px;
    max-height: calc(100vh - 110px);
    padding: 8px 0;
    overflow-y: auto;
  }
  nav {
    display: flex;
    flex-direction: column;
    gap: 1px;
  }
  nav button {
    width: 100%;
    padding: 5px 8px;
    border: 0;
    background: none;
    color: #b4cde6;
    font-size: 13px;
    text-align: left;
    cursor: pointer;
  }
  nav button:hover {
    color: #fff;
    background: rgba(67, 209, 255, 0.08);
  }
  nav .chap {
    font: 700 13px var(--titre);
    letter-spacing: 0.5px;
    color: #e8f3ff;
  }
  nav .chap.ici {
    color: #43d1ff;
    background: rgba(67, 209, 255, 0.12);
  }
  nav ul {
    margin: 0 0 6px 8px;
    padding: 0;
    list-style: none;
  }
  input {
    min-height: 38px;
    width: 100%;
    padding: 0 10px;
    border: 1px solid rgba(120, 190, 255, 0.3);
    background: #07111f;
    color: #e8f3ff;
  }
  table {
    display: block;
    max-width: 100%;
    overflow-x: auto;
    border-collapse: collapse;
    font-size: 12px;
  }
  th,
  td {
    padding: 5px 10px 5px 0;
    border-bottom: 1px solid rgba(120, 190, 255, 0.08);
    text-align: left;
    vertical-align: top;
  }
  th {
    font: 700 10px var(--titre);
    letter-spacing: 1.5px;
    color: #6f88ad;
    text-transform: uppercase;
    white-space: nowrap;
  }
  td {
    color: #e8f3ff;
  }
  .ordre {
    font-style: italic;
    color: #e6cf94;
  }
  .id {
    font-family: var(--mono);
    color: #9fdcff;
    white-space: nowrap;
  }
  .petit {
    font-size: 11px;
    color: #c9dbef;
  }
  .wa {
    color: #ffb547;
  }
  .vig {
    width: 44px;
    padding-right: 8px;
  }
  /* D847 : la couleur d'un Essaim, celle de ses couvées sur la carte. */
  .pastille {
    display: block;
    width: 22px;
    height: 22px;
    margin: auto;
    border-radius: 50%;
    border: 2px solid rgba(10, 4, 12, 0.9);
    box-shadow: 0 0 0 1px rgba(255, 255, 255, 0.25);
  }
  .vig img {
    display: block;
    width: 40px;
    height: 40px;
    object-fit: cover;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: #07111f;
  }
  .banniere {
    width: 100%;
    max-width: 720px;
    height: 140px;
    object-fit: cover;
    border: 1px solid rgba(120, 190, 255, 0.16);
  }
  .attentes {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(110px, 1fr));
    gap: 4px 10px;
    margin: 6px 0 12px;
    font-size: 12px;
    color: #c8d6e8;
  }
  .attentes b {
    display: inline-block;
    min-width: 22px;
    color: #6fd3ff;
  }
  /* D864 : les cinq usines de la Capitale, en vignettes. */
  .usines {
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    gap: 10px;
    margin: 6px 0 10px;
  }
  .usines figure {
    margin: 0;
  }
  .usines img {
    width: 100%;
    height: 90px;
    object-fit: cover;
    filter: saturate(0.75) brightness(0.85);
  }
  .usines figcaption {
    font-size: 12px;
    color: #b4cde6;
  }
  tr.groupe th {
    padding-top: 14px;
    color: #9fdcff;
    font: 700 11px var(--titre);
    letter-spacing: 1.5px;
    text-align: left;
    text-transform: uppercase;
  }
  .humour {
    font-style: italic;
    color: #b9c9dc;
  }
  .pastille {
    display: inline-block;
    width: 8px;
    height: 8px;
    margin-right: 6px;
    border-radius: 50%;
  }
  @media (max-width: 900px) {
    .deux {
      grid-template-columns: minmax(0, 1fr);
      gap: 12px;
    }
    .outils {
      position: static;
      max-height: none;
    }
    nav:not(.cherche) {
      display: grid;
      grid-template-columns: 1fr 1fr;
    }
    nav:not(.cherche) ul {
      display: none;
    }
    nav button {
      min-height: 44px;
    }
    article {
      padding: 12px;
    }
  }
</style>
