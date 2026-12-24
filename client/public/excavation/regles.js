// D1651 : les règles de la descente. Ce qui compte pour la colonie (cubes, minerais, équipements, châssis) est dans donnees/excavation.toml ;
// la page le reprend à l'ouverture (jeu.js). Une case : 2 m.
export const L = 46, H = 112, PUITS = [20, 25], SOL = 3, AXE = 23, HAUT = 6, AILE = 14, CALE = 4;
/** Les cases. DALLE : la roche sous le palier, hors recherche. BLOC : rocher instable. CREUX : caverne pas encore ouverte. POCHE : lave enfermée. */
export const VIDE = 0, TUF = 1, ROCHE = 2, BASALTE = 3, DALLE = 4, BLOC = 6, CREUX = 7, POCHE = 8;
/** Secondes de forage par case, avec une foreuse de force 1. */
export const DURETE = [0, 0.50, 0.95, 1.9, Infinity, Infinity, 1.0, 0.3, 0.3];
/** Ce que porte une case. */
export const RIEN = 0, TEIDITE = 1, CUIVRE = 2, FER = 3, TITANE = 5, CAISSE = 6, GAZ = 9;
export const MINERAIS = [
  null,
  { id: 'teidite', nom: 'Teidite', kg: 16, tx: 1.5, c: '#ff7fa8' },
  { id: 'cuprite', nom: 'Cuprite', kg: 16, tx: 1.6, c: '#43d8ac' },
  { id: 'ferrite', nom: 'Ferrite', kg: 20, tx: 1.0, c: '#f08a3c' },
  null,
  { id: 'titane', nom: 'Titane', kg: 16, tx: 3.0, c: '#b7d2ff' },
  { id: 'caisse', nom: 'Caisse', kg: 0, tx: 0, c: '#ffc247' },
];
/** Les étages jouables ; le jeu continue jusqu'à −1000 m, la maquette s'arrête à −200. Plafonds et recherches du jeu (production.toml, D994). sol : la ligne du plancher. h : heures de chantier. robots : l'équipe.
 *  cubes : ce que l'étage contient à creuser, le même nombre pour tout le monde ; minerais : combien en sont ; kg : ce que pèse un cube de roche brute (l'étage entier vaut une demi-journée de son plafond). */
export const ETAGES = [
  { m: 50, plafond: 50 },
  { m: 100, plafond: 100, dur: [0.40, 0.86], recherche: { tx: 6000, h: 24, robots: 3, pieces: {} }, cubes: 860, kg: 6, minerais: { ferrite: 21, cuprite: 15, teidite: 21, titane: 5 }, caisses: ['tir1'] },
  { m: 200, plafond: 200, dur: [0.24, 0.72], recherche: { tx: 20000, h: 48, robots: 6, pieces: { pompe: 6, faisceau: 20 } }, cubes: 1840, kg: 6, minerais: { ferrite: 32, cuprite: 25, teidite: 35, titane: 32 }, caisses: ['plaque2', 'tir2', 'soudeur'] },
].map((e) => ({ ...e, sol: SOL + e.m / 2 }));
export const PIECES = { pompe: 'Pompe Gen. 1', faisceau: 'Faisceau', turbine: 'Turbine Gen. 1', regulateur: 'Régulateur', refroidisseur: 'Refroidisseur', pompe2: 'Pompe Gen. 2', turbine2: 'Turbine Gen. 2', pompe3: 'Pompe Gen. 3', turbine3: 'Turbine Gen. 3' };
/** Les chiffres du jeu : 4 kg par m³ ; au niveau 40, cinq lignes, un ROBX par ligne, 494 kg/h chacun au plus (D1557, D1586). */
export const KG_M3 = 4, ROBX_KG_H = 494, LIGNES = 5, LOYER = 400;
/** Ce que vaut 1 kg de roche brute de Teide une fois raffiné (donnees/roches.toml). */
export const ROCHE_TX = 0.7 * 1.5 + 0.1 * 1.6 + 0.1 * 1.0 + 0.05 * 0.05;
/** La roche brute vendue telle quelle à la Métropole. */
export const BRUTE = { id: 'roche', nom: 'Roche brute', tx: 0.46, c: '#b9a48f' };
/** Ce que l'équipe pose après avoir décaissé. poids : le temps d'une pose, en cases. */
export const POSES = { etai: { nom: 'Étais', un: 'étai', poids: 4 }, dalle: { nom: 'Dalles de sol', un: 'dalle', poids: 3 }, lampe: { nom: 'Lumières', un: 'lumière', poids: 3 } };
/** L'état et les dégâts. garde : la part d'un coup qui reste en dégâts. frein : ce qu'un mécha très abîmé perd en vitesse et en forage (le plancher des véhicules est 75 %). */
/** L'entrée au-dessus d'un vide : où ses tuyères le retiennent, en cases sous le quai. */
export const RETENUE = 6.1;
export const MECHA = { garde: 0.34, frein: 0.25, usure: 0.045, soin: 34, heures: 5, txPoint: 3, sas: 1.96, lache: 2.26, eveil: 3.9, amarre: 2.0, actes: [[0.34, 'branche'], [0.66, 'yeux'], [1.08, 'debranche'], [1.20, 'foreuse'], [1.26, 'avance'], [1.86, 'mors'], [1.98, 'ouvre'], [2.10, 'cede'], [2.26, 'lache'], [3.16, 'lampe']], ranges: [[0.10, 'sasFerme'], [0.34, 'saisi'], [0.62, 'avance'], [1.42, 'eteint']], charge: 0.34, pose: 0.55 };
/** Ce que chaque chose portée occupe en soute ; un cube de minerai en prend une. sceau : la porte blindée qui ferme une galerie. */
export const PLACES = { etai: 2, lampe: 1, sceau: 2, caisse: 2 };
/** La roche brute va dans la benne : tant de cubes par place de soute. Benne pleine, la roche creusée reste en bas ; elle sera donnée à la fin du chantier. */
export const BENNE = 16;
/** L'arme de base : la foreuse, à bout de bras. Au-delà de fente, en cases, le mécha se porte vers la bête, d'un élan. */
export const FORET = { portee: 2.9, degats: 62, fente: 2.2, elan: 30 };
/** Le minerai se remorque : un faisceau tient chaque morceau, à la file derrière le mécha. place : ce qu'il compte en soute ; prise : à quelle distance il s'accroche. */
export const REMORQUE = { place: 1, prise: 2.4, tete: 1.85, file: 0.60 };
/** Dans le noir, on ne voit que ce que les phares, une lampe posée, un étage ou la lave éclairent. Rayons, en cases. */
export const LUEUR = { lampe: 5.4, sceau: 2.6, lave: 1.9, flou: 1.5 };
/** Les munitions, en coups : le stock de l'Entrepôt au départ, un lot livré, ce que tire une tourelle du sas en une seconde. */
export const MUNITIONS = { depart: 1200, lot: 600, tourelle: 4 };
/** Une galerie ouverte : secondes avant la première sortie, entre deux sorties ; sorties par heure quand le joueur est à la base, jamais en son absence (Preda, 23/12) ; bêtes dehors au plus. */
export const GALERIE = { attente: [9, 20], pause: [40, 85], heure: 0.5, max: 7, sceau: 2.4, prise: 3.1 };
export const SORTIES = [null, [['gru', 'gru'], ['gru', 'gru', 'gru'], ['gru', 'cra']], [['gru', 'gru', 'gru'], ['gru', 'gru', 'cra'], ['cra', 'cra', 'gru'], ['beh', 'gru']]];
/** La défense de l'étage. pas : le gain d'un niveau. Une bête entrée retire `malus` au travail des ROBX, jusqu'à `plafond`. */
/** Là où les bêtes frappent la porte du sas : son dessous, en cases sous le plancher de la cale. */
export const SAS = 1.35;
/** Le col d'acier sous la porte : trois rangs déjà creusés et blindés, que rien n'entame. Les tourelles y sont fixées. */
export const COL = 3;
export const DEFENSE = { malus: 0.12, plafond: 0.6, repare: 9, feu: 5, systemes: { tourelle: { nom: 'Tourelles du sas', v: 6.5, pas: 0.22, portee: 5.5 }, sas: { nom: 'Sas blindé', v: 115, pas: 0.25 }, garde: { nom: 'Drones de garde', v: 0.4, pas: 0.24 } } };
export const POIDS_BETE = { gru: 1, cra: 1, beh: 3 };
export const DANGER = { tremble: 1.0, bloc: 13, plafond: 9, gaz: { souffle: 15, perte: 0.13, mal: 6.5 }, lave: { mal: 15, vie: 13 } };
/** La faune du sous-sol : points de vie, vitesse (cases/s), portée, coup, secondes entre deux coups. e : taille du modèle, en cases ; corps : à quelle distance elle arrête le mécha. */
export const BETES = {
  gru: { nom: 'Fouisseur', pv: 26, v: 4.3, portee: 1.45, mal: 4.5, cadence: 1.15, frappe: 0.26, e: 0.92, corps: 1.15 },
  cra: { nom: 'Soufflard', pv: 40, v: 2.4, portee: 6.4, mal: 6, cadence: 2.3, frappe: 0.50, e: 1.10, tir: 9, corps: 1.15 },
  beh: { nom: 'Broyeur', pv: 300, v: 2.0, portee: 2.3, mal: 19, cadence: 2.5, frappe: 0.64, e: 1.35, corps: 1.95 },
};
/** Les châssis : comme ceux des véhicules, chacun décide de ses emplacements libres et de ce qu'il refuse. */
export const CHASSIS = [
  { id: 'polyvalent', nom: 'Polyvalent', prix: 0, libres: 3, vit: 5.6, fore: 1, soute: 8, armure: 0, refuse: [] },
  { id: 'porteur', nom: 'Porteur', prix: 1800, libres: 4, vit: 5.0, fore: 0.9, soute: 13, armure: 0, refuse: ['combat'] },
  { id: 'eclaireur', nom: 'Éclaireur', prix: 1800, libres: 2, vit: 7.6, fore: 1, soute: 6, armure: -15, refuse: ['structure'] },
  { id: 'foreur', nom: 'Foreur', prix: 2600, libres: 2, vit: 4.9, fore: 1.55, soute: 8, armure: 25, refuse: [] },
];
/** Les familles d'équipement. fixe : obligatoire. pas : ce que gagne chaque niveau. */
export const FAMILLES = {
  navigation: { nom: 'Navigation', fixe: 1, pas: 0.07, unite: (v) => `éclaire à ${nb(v * 2)} m` },
  generateur: { nom: 'Générateur', fixe: 1, pas: 0.1, unite: (v) => `${nb(v)} MW` },
  propulseur: { nom: 'Propulseur', fixe: 1, pas: 0.04, unite: (v) => `vitesse × ${nb(v)}` },
  foreuse: { nom: 'Foreuse', fixe: 1, pas: 0.12, unite: (v) => `forage × ${nb(v)}` },
  stockage: { nom: 'Stockage', pas: 0.12, unite: (v) => `+${Math.round(v)} de soute · +${Math.round(v) * BENNE} cubes de roche` },
  combat: { nom: 'Poste de combat', pas: 0.12, unite: (v, q) => `${nb(v)} dégâts/s · ${q.coups} coups` },
  structure: { nom: 'Structure', pas: 0.12, unite: (v) => `${Math.round(v)} de blindage` },
  atelier: { nom: 'Atelier', pas: 0.07, unite: (v, q) => (q.sonar ? `sonar à ${nb(v * 2)} m` : `rend ${nb(v)} % d’état/s`) },
};
const nb = (v) => (Math.round(v * 10) / 10).toLocaleString('fr-FR');
/** trouve : l'étage dont la caisse le contient ; il ne s'achète pas. apres : ce qu'il faut avoir pour l'acheter. v : l'effet au niveau 1. mw : ce qu'il consomme (le Générateur : v est ce qu'il donne). frein : ce qu'il coûte en vitesse. */
export const EQUIPEMENTS = [
  { id: 'phare1', f: 'navigation', nom: 'Phares', gen: 1, v: 3.6, mw: 1, prix: 0 },
  { id: 'phare2', f: 'navigation', nom: 'Phares longue portée', gen: 2, v: 5.4, mw: 2, prix: 1100 },
  { id: 'gene1', f: 'generateur', nom: 'Pile à carbure', gen: 1, v: 12, mw: 0, prix: 0 },
  { id: 'gene2', f: 'generateur', nom: 'Réacteur compact', gen: 2, v: 18, mw: 0, prix: 1900 },
  { id: 'prop1', f: 'propulseur', nom: 'Tuyères', gen: 1, v: 1, mw: 3, prix: 0 },
  { id: 'prop2', f: 'propulseur', nom: 'Tuyères vectorielles', gen: 2, v: 1.28, mw: 4, prix: 1500 },
  { id: 'fore1', f: 'foreuse', nom: 'Foreuse conique', gen: 1, v: 1, mw: 4, prix: 0 },
  { id: 'fore2', f: 'foreuse', nom: 'Foreuse à diamants', gen: 2, v: 1.7, mw: 6, prix: 1900 },
  { id: 'stock1', f: 'stockage', nom: 'Benne', gen: 1, v: 7, mw: 0, frein: 0.03, prix: 700 },
  { id: 'stock2', f: 'stockage', nom: 'Benne compactante', gen: 2, v: 12, mw: 1, frein: 0.04, prix: 1700 },
  { id: 'tir1', f: 'combat', nom: 'Tourelle à munitions', gen: 1, v: 24, mw: 3, portee: 9, cad: 0.09, vb: 30, coups: 240, frein: 0.02, prix: 0, trouve: 1 },
  { id: 'tir2', f: 'combat', nom: 'Canon à impulsion', gen: 2, v: 42, mw: 5, portee: 11, cad: 0.26, vb: 23, coups: 90, frein: 0.02, laser: 1, prix: 2200, apres: 'tir1' },
  { id: 'plaque1', f: 'structure', nom: 'Plaques moyennes', gen: 1, v: 35, mw: 0, frein: 0.06, prix: 600 },
  { id: 'plaque2', f: 'structure', nom: 'Plaques lourdes', gen: 2, v: 70, mw: 0, frein: 0.1, prix: 1400 },
  { id: 'sonar', f: 'atelier', nom: 'Sonar', gen: 1, v: 8, mw: 2, sonar: 1, prix: 900 },
  { id: 'soudeur', f: 'atelier', nom: 'Bras soudeur', gen: 2, v: 0.8, mw: 3, prix: 1600 },
];
/** Le prix d'un niveau : celui des équipements de véhicule (flottes.toml). */
export const NIVEAU = { prix: (n) => Math.round(120 * 1.6 ** (n - 1)), max: 10 };
export const SONAR = { recharge: 14, duree: 7 };
/** robx : ceux qui attendent, libres, à l'Entrepôt. */
export const DEPART = { tx: 9000, robx: 3, pieces: { pompe: 2, faisceau: 8 } };
export function hasard(g) {
  let s = (g * 2654435761) >>> 0 || 1;
  return () => { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; return s / 4294967296; };
}
