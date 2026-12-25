// Les lieux du jeu et leur adresse (maquette : vue Composant, Métropole, dossier du colon).

import type { IdBatiment } from '../types/IdBatiment';

export const TOUS_BATIMENTS: IdBatiment[] = [
  'commandement',
  'centrale',
  // D913 : la Tour de drones est retirée pour l'instant (ni page, ni recherche).
  'entrepot',
  'quai',
  'spatioport',
  'foreuse',
  'raffinerie',
  'fonderie',
  'faconneuse',
  // D1149 : l'Assembleuse (ses recettes de la maquette, comme un atelier).
  'assembleuse',
  // D1142 : le Constructeur, dernier maillon de la chaîne (mini-jeu à venir).
  'constructeur',
  'chantier',
  // D1332 : le Labo (les recherches). D1328 : plus d'Atelier des véhicules.
  'labo',
  'fusionneur',
  'recycleur',
  'bourse',
  'perimetre',
  // D1333 : la Caserne, le Radar, la Gare et le Lance-missiles de la colonie (en kit).
  'caserne',
  'radar',
  'gare',
  'lance_missiles',
  // D1433 : la Cuisine des rations (en kit, aux Workers).
  'cuisine',
];

/** Ce que le joueur possède dans la colonne de gauche (D569) : la base (bâtiment fixe), une flotte
 *  (bâtiment mobile), une Métropole. Les vues Espace, Planète et Composant sont toujours celles de ce sujet :
 *  la carte se centre sur lui, la vue Composant l'ouvre. (Capitale et BlackMarket viendront s'y ajouter.) */
export type Sujet = { genre: 'base' } | { genre: 'flotte'; numero: number } | { genre: 'metropole'; ville: string | null };

export const SUJET_BASE: Sujet = { genre: 'base' };

export type Lieu =
  /** Vue Composant de la base : le résumé (aucun bâtiment) ou un bâtiment ouvert. */
  | { vue: 'composant'; batiment: IdBatiment | null }
  /** Une Métropole (aucune : la favorite) : la rue des enseignes, ou une compagnie ouverte. */
  | { vue: 'metropole'; ville: string | null; compagnie: string | null }
  /** La carte de la planète (D541), centrée sur le sujet (D569). */
  | { vue: 'planete'; sujet: Sujet }
  /** La surface d'une autre planète, visitée depuis la vue Espace (D570) : on regarde, on n'y agit pas. */
  | { vue: 'surface'; planete: string }
  /** Le secteur Hélia vu de l'espace, centré sur la planète du sujet (D569). */
  | { vue: 'espace'; sujet: Sujet }
  /** La galaxie, ouverte depuis la vue Espace (D114, D710, D816) ; le retour ramène à la vue Espace du même sujet. */
  | { vue: 'galaxie'; sujet: Sujet }
  /** Un emplacement de flotte (D544) ; le premier porte le numéro 0 et l'adresse /flotte/1. Sans
   *  véhicule : le résumé de la flotte ; avec : la vue Composant de ce véhicule (D547). */
  | { vue: 'flotte'; numero: number; vehicule: number | null }
  /** La Capitale (D77, D628) : ses institutions, ou un service ouvert (la Chambre de Commerce, D626). */
  | { vue: 'capitale'; service: string | null; composant?: string | null }
  /** Le dossier militaire du joueur, avec le classement des colons (D84, D540). */
  | { vue: 'dossier'; page?: 'historique' | 'transactions' }
  /** Le wiki technique de l'administration (D549). */
  | { vue: 'wiki' }
  /** Le panneau admin des serveurs d'essai (D830). */
  | { vue: 'admin' }
  /** Le rapport d'un combat, désigné par son heure (D608). */
  | { vue: 'rapport'; instant: number }
  /** Un bastion du front de l'Essaim (D861), par son rang dans la carte ; l'adresse le compte à partir de 1. */
  | { vue: 'bastion'; numero: number }
  /** D891 : un Superviseur de la planète en vue Composant (ses bâtiments), par son rang ; l'adresse compte à partir de 1. */
  | { vue: 'superviseur'; numero: number }
  /** D892 : une couvée de l'Essaim en vue Composant (ses organes), par son numéro de ruche ; l'adresse compte à partir de 1. */
  | { vue: 'couvee'; numero: number }
  /** D897 (essai) : le camp de marché noir de la planète, ses bâtiments à venir. */
  | { vue: 'marchenoir' }
  /** D1157 : les infrastructures de la carte (mines, raffineries pétrolières, usines de munitions, habitations) ; une
   *  seule, sa fiche. */
  | { vue: 'infrastructures' }
  /** D1405 : la page de qui mène le Gouvernement de la planète. */
  | { vue: 'gouvernement' }
  | { vue: 'infrastructure'; id: string }
  /** D888 : la distribution des Superviseurs ou des Bastions de la planète, les plus proches de la base en tête. */
  | { vue: 'reseau'; sorte: 'superviseurs' | 'bastions' | 'couvees' };

export const CHEMIN_RESUME = '/';
export const CHEMIN_METROPOLE = '/metropole';
export const CHEMIN_CAPITALE = '/capitale';
/** D1163, D1165 : la sous-page Composants de la Capitale (ses bâtiments, comme une colonie), et la page de l'un d'eux. */
export const CHEMIN_COMPOSANTS = '/capitale/composants';
export const cheminComposantCapitale = (id: string | null): string => (id === null ? CHEMIN_COMPOSANTS : `${CHEMIN_COMPOSANTS}/${id}`);
export const CHEMIN_PLANETE = '/planete';
export const CHEMIN_ESPACE = '/espace';
export const CHEMIN_GALAXIE = '/galaxie';

/** Les neuf planètes du secteur Hélia ; le colon vit sur Teide, Aliare ou Celean (D145, D400, D684). */
export const PLANETES = ['teide', 'aliare', 'celean', 'jademe', 'veyra', 'ossane', 'meride', 'naesepe', 'thalys'];

/** La surface d'une planète (la sienne s'y montre comme sur la vue Planète, D684). */
export function cheminSurface(planete: string): string {
  return `/surface/${planete}`;
}

/** Le morceau d'adresse d'un sujet, après /planete, /espace ou /galaxie : rien pour la base. */
function suffixe(sujet: Sujet): string {
  if (sujet.genre === 'flotte') return `/flotte/${sujet.numero + 1}`;
  if (sujet.genre === 'metropole') return sujet.ville ? `/metropole/${sujet.ville}` : '/metropole';
  return '';
}

/** L'adresse d'une vue (Espace, Galaxie, Planète, Composant) pour un sujet de la colonne. */
export function cheminVue(vue: 'espace' | 'galaxie' | 'planete' | 'composant', sujet: Sujet): string {
  if (vue === 'planete') return CHEMIN_PLANETE + suffixe(sujet);
  if (vue === 'espace') return CHEMIN_ESPACE + suffixe(sujet);
  if (vue === 'galaxie') return CHEMIN_GALAXIE + suffixe(sujet);
  if (sujet.genre === 'flotte') return cheminFlotte(sujet.numero);
  if (sujet.genre === 'metropole') return sujet.ville ? cheminVille(sujet.ville) : CHEMIN_METROPOLE;
  return CHEMIN_RESUME;
}

/** Le sujet d'un lieu ; aucun pour le dossier et le wiki (on garde alors le précédent). */
export function sujetDe(lieu: Lieu): Sujet | null {
  switch (lieu.vue) {
    case 'composant':
      return SUJET_BASE;
    case 'flotte':
      return { genre: 'flotte', numero: lieu.numero };
    case 'metropole':
      return { genre: 'metropole', ville: lieu.ville };
    case 'planete':
    case 'espace':
    case 'galaxie':
      return lieu.sujet;
    default:
      return null;
  }
}

/** Deux sujets désignent la même possession (la Métropole sans ville = la favorite, toutes confondues). */
export function memeSujet(a: Sujet | null, b: Sujet | null): boolean {
  if (a === null || b === null || a.genre !== b.genre) return false;
  return a.genre !== 'flotte' || a.numero === (b as { numero: number }).numero;
}

/** Le sujet écrit après /planete ou /espace (aucun : la base) ; null si l'adresse n'en est pas un. */
function sujetEcrit(reste: string): Sujet | null {
  if (reste === '' || reste === '/') return SUJET_BASE;
  const flotte = /^\/flotte\/([1-9])$/.exec(reste);
  if (flotte) return { genre: 'flotte', numero: Number(flotte[1]) - 1 };
  if (reste === '/metropole') return { genre: 'metropole', ville: null };
  const ville = /^\/metropole\/([a-z_]+)$/.exec(reste);
  if (ville && VILLES.includes(ville[1])) return { genre: 'metropole', ville: ville[1] };
  return null;
}
export const CHEMIN_DOSSIER = '/dossier';
/** D967 : l'historique des actions de la base, sous-page du Dossier militaire. */
export const CHEMIN_HISTORIQUE = '/dossier/historique';
/** D1768 : le relevé des TX. */
export const CHEMIN_TRANSACTIONS = '/dossier/transactions';
/** D888 : les pages de distribution des Superviseurs et des Bastions. */
export const CHEMIN_SUPERVISEURS = '/superviseurs';
export const CHEMIN_BASTIONS = '/bastions';
/** D1157 : les infrastructures de la carte. */
export const CHEMIN_INFRASTRUCTURES = '/infrastructures';

/** D1157 : la fiche d'une infrastructure de la carte. */
export function cheminInfrastructure(id: string): string {
  return `${CHEMIN_INFRASTRUCTURES}/${id}`;
}
/** D901 : toutes les couvées de la planète, actives et inactives (page d'essai pour l'instant). */
export const CHEMIN_COUVEES = '/couvees';
export const CHEMIN_WIKI = '/wiki';
export const CHEMIN_ADMIN = '/admin';
/** D1405 : la page du Gouvernement de la planète. */
export const CHEMIN_GOUVERNEMENT = '/gouvernement';
/** D897 (essai) : la page du camp de marché noir. */
export const CHEMIN_MARCHE_NOIR = '/marche-noir';

/** Le rapport d'un combat (D608). */
export function cheminRapport(instant: number): string {
  return `/rapport/${instant}`;
}

/** La page d'un bastion du front (D861). */
export function cheminBastion(numero: number): string {
  return `/bastion/${numero + 1}`;
}

/** La page d'une couvée de l'Essaim (D892). */
export function cheminCouvee(ruche: number): string {
  return `/couvee/${ruche + 1}`;
}

/** La page d'un Superviseur (D891). */
export function cheminSuperviseur(numero: number): string {
  return `/superviseur/${numero + 1}`;
}

export function cheminBatiment(batiment: IdBatiment | null): string {
  return batiment === null ? CHEMIN_RESUME : `/b/${batiment}`;
}

export function cheminFlotte(numero: number, vehicule: number | null = null): string {
  return vehicule === null ? `/flotte/${numero + 1}` : `/flotte/${numero + 1}/${vehicule + 1}`;
}

export function cheminVille(ville: string): string {
  return `${CHEMIN_METROPOLE}/${ville}`;
}

/** Sans Métropole précisée : celle de la compagnie, ou la favorite. */
export function cheminCompagnie(compagnie: string, ville?: string): string {
  return `${ville ? cheminVille(ville) : CHEMIN_METROPOLE}/${compagnie}`;
}

/** Les Métropoles de toutes les planètes ouvertes (`donnees/metropole.toml`, D684) : l'adresse est lue avant
 *  que la base ne dise où vit le colon. */
const VILLES = [
  'port_selene', 'hautbourg', 'val_nadir',
  'cendrelune', 'ferrocq', 'haute_rouille',
  'givremont', 'port_boreal', 'clairfrimas',
];

/** Anciennes adresses (première version des écrans) : elles mènent au bon endroit. */
const ANCIENNES: Record<string, Lieu> = {
  '/centrale': { vue: 'composant', batiment: 'centrale' },
  '/production': { vue: 'composant', batiment: 'foreuse' },
  '/entrepot': { vue: 'composant', batiment: 'entrepot' },
  '/classement': { vue: 'dossier' },
};

/** Le lieu qui correspond à une adresse (aucun si ce n'est pas une adresse du jeu). */
export function lieuDe(chemin: string): Lieu | null {
  if (chemin === CHEMIN_RESUME) return { vue: 'composant', batiment: null };
  if (chemin === CHEMIN_DOSSIER) return { vue: 'dossier' };
  if (chemin === CHEMIN_HISTORIQUE) return { vue: 'dossier', page: 'historique' };
  if (chemin === CHEMIN_TRANSACTIONS) return { vue: 'dossier', page: 'transactions' };
  if (chemin === CHEMIN_WIKI) return { vue: 'wiki' };
  if (chemin === CHEMIN_ADMIN) return { vue: 'admin' };
  if (chemin === CHEMIN_GOUVERNEMENT) return { vue: 'gouvernement' };
  if (chemin === CHEMIN_MARCHE_NOIR) return { vue: 'marchenoir' };
  if (chemin === CHEMIN_SUPERVISEURS) return { vue: 'reseau', sorte: 'superviseurs' };
  if (chemin === CHEMIN_BASTIONS) return { vue: 'reseau', sorte: 'bastions' };
  if (chemin === CHEMIN_COUVEES) return { vue: 'reseau', sorte: 'couvees' };
  if (chemin === CHEMIN_INFRASTRUCTURES) return { vue: 'infrastructures' };
  const infra = /^\/infrastructures\/([a-z0-9_]{1,40})$/.exec(chemin);
  if (infra) return { vue: 'infrastructure', id: infra[1] };
  const rapport = /^\/rapport\/([0-9]{1,15})$/.exec(chemin);
  if (rapport) return { vue: 'rapport', instant: Number(rapport[1]) };
  const bastion = /^\/bastion\/([0-9]{1,3})$/.exec(chemin);
  if (bastion && Number(bastion[1]) >= 1) return { vue: 'bastion', numero: Number(bastion[1]) - 1 };
  const couvee = /^\/couvee\/([0-9]{1,7})$/.exec(chemin);
  if (couvee && Number(couvee[1]) >= 1) return { vue: 'couvee', numero: Number(couvee[1]) - 1 };
  const sup = /^\/superviseur\/([0-9]{1,3})$/.exec(chemin);
  if (sup && Number(sup[1]) >= 1) return { vue: 'superviseur', numero: Number(sup[1]) - 1 };
  const surface = /^\/surface\/([a-z]+)$/.exec(chemin);
  if (surface) {
    return PLANETES.includes(surface[1]) ? { vue: 'surface', planete: surface[1] } : null;
  }
  for (const [vue, racine] of [['planete', CHEMIN_PLANETE], ['espace', CHEMIN_ESPACE], ['galaxie', CHEMIN_GALAXIE]] as const) {
    if (chemin === racine || chemin.startsWith(`${racine}/`)) {
      const sujet = sujetEcrit(chemin.slice(racine.length));
      return sujet ? { vue, sujet } : null;
    }
  }
  if (chemin === CHEMIN_CAPITALE) return { vue: 'capitale', service: null };
  const composant = /^\/capitale\/composants\/([a-z_]+)$/.exec(chemin);
  if (composant) return { vue: 'capitale', service: 'composants', composant: composant[1] };
  // La page Usines est fondue dans les Composants : son ancienne adresse y mène.
  if (chemin === '/capitale/usines') return { vue: 'capitale', service: 'composants', composant: null };
  const service = /^\/capitale\/([a-z_]+)$/.exec(chemin);
  if (service) return { vue: 'capitale', service: service[1] };
  if (chemin === CHEMIN_METROPOLE) return { vue: 'metropole', ville: null, compagnie: null };
  if (chemin.startsWith(`${CHEMIN_METROPOLE}/`)) {
    const morceaux = chemin.slice(CHEMIN_METROPOLE.length + 1).split('/');
    const ville = VILLES.includes(morceaux[0]) ? morceaux.shift()! : null;
    const compagnie = morceaux.shift() ?? null;
    if (morceaux.length > 0 || (compagnie !== null && !/^[a-z_]+$/.test(compagnie))) return null;
    // D740 : plus de page de quartier, leurs anciennes adresses mènent à la Métropole ; la Chambre de Commerce
    // est à la Capitale (D626, D743).
    if (compagnie === 'chambre') return { vue: 'capitale', service: 'chambre' };
    if (compagnie !== null && ['marchand', 'industrie', 'promenade'].includes(compagnie)) {
      return { vue: 'metropole', ville, compagnie: null };
    }
    return { vue: 'metropole', ville, compagnie };
  }
  const flotte = /^\/flotte\/([1-9])(?:\/([1-9][0-9]?))?$/.exec(chemin);
  if (flotte) {
    return { vue: 'flotte', numero: Number(flotte[1]) - 1, vehicule: flotte[2] ? Number(flotte[2]) - 1 : null };
  }
  if (chemin.startsWith('/b/')) {
    const batiment = TOUS_BATIMENTS.find((id) => id === chemin.slice(3));
    return batiment ? { vue: 'composant', batiment } : null;
  }
  return ANCIENNES[chemin] ?? null;
}
