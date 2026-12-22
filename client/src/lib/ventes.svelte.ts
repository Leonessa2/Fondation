// Ventes en lot (D571) et paniers par enseigne (D574) : ce que le joueur a coché ou mis au panier,
// et les comptes qui vont avec. Le moteur refait les mêmes calculs au moment de l'action
// (crates/moteur/src/actions.rs : `vendre`, `commander_panier`).

import { attendu, enStock, fiche } from './base.svelte';
import { baissePortPct, metropoleProche } from './batimentsEtat';
import { cheminCompagnie } from './ecrans';
import { venduEnMetropole } from './enseignes';
import { aller } from './etat.svelte';
import { TUTO } from './visio.svelte';
import textes from '../textes/fr.json';
import type { Article } from '../types/Article';
import type { Commande } from '../types/Commande';
import type { Donnees } from '../types/Donnees';
import type { Materiau } from '../types/Materiau';
import type { Ville } from '../types/Ville';
import type { VueBase } from '../types/VueBase';

// --- Cours du jour et taxe sur les combustibles (D582) --------------------------------------------

/** Le cours du jour d'un objet dans une Métropole : un facteur sur le prix de base (1 s'il ne bouge pas). */
export function cours(vue: VueBase, ville: string, objet: string): number {
  return vue.cours.find((c) => c.ville === ville && c.objet === objet)?.facteur ?? 1;
}

/** La tendance du cours sur la dernière heure, en % (positive : le prix monte) ; null s'il ne bouge pas. */
export function tendance(vue: VueBase, ville: string, objet: string): number | null {
  const c = vue.cours.find((x) => x.ville === ville && x.objet === objet);
  return c === undefined || c.avant <= 0 ? null : (c.facteur / c.avant - 1) * 100;
}

/** Le prix d'un article d'enseigne aujourd'hui dans cette Métropole (TX par kg ou par unité). */
export function achatDuJour(vue: VueBase, article: Article, ville: string): number {
  return (article.achat ?? 0) * cours(vue, ville, article.objet);
}

/** La taxe de l'Imperium sur des combustibles achetés aux enseignes ; aucune pendant la prise en main. */
export function taxeCombustible(vue: VueBase, catalogue: Donnees, montant: number): number {
  if (vue.etat.tutoriel < TUTO.LIBRE) return 0;
  return Math.floor((montant * catalogue.metropole.regles.taxe_combustible_pct) / 100);
}

/** Une course ou une livraison, moins les frais de port de la ligue du joueur (Trader, D584). */
export function fraisPort(vue: VueBase, catalogue: Donnees, tx: number): number {
  const pct = catalogue.ligues.ligue.find((l) => l.id === vue.etat.ligue)?.frais_port_pct ?? 0;
  // D892 : le Port des cargos des Métropoles baisse aussi les frais de port (miroir de actions::frais_port) ; D937 :
  // celui de la Métropole la plus proche de la base.
  const ville = metropoleProche(catalogue, vue.base as [number, number]);
  const reste = (100 - pct) * (1 - baissePortPct(catalogue, vue.etat.chantiers, ville) / 100);
  return Math.floor((tx * reste) / 100);
}

/** Ce que coûte un achat d'un coup (sans livraison) : le prix du jour, plus la taxe si c'est un combustible. */
export function coutAchat(vue: VueBase, catalogue: Donnees, article: Article, ville: string, quantite: number): number {
  const montant = prixAchat(quantite, achatDuJour(vue, article, ville));
  return montant + (fiche(article.objet)?.categorie === 'combustible' ? taxeCombustible(vue, catalogue, montant) : 0);
}

// --- Lot de vente (D571) ------------------------------------------------------------------------

/** Le lot en préparation : la compagnie qui rachète et les objets cochés. D1432 : `quantites` ne garde que ceux dont
 * le joueur ne vend qu'une partie ; les autres partent en entier. */
export const lot = $state<{ compagnie: string | null; objets: string[]; quantites: Record<string, number>; ouvert: boolean }>({
  compagnie: null,
  objets: [],
  quantites: {},
  ouvert: false,
});

/** Ce qu'une compagnie donne d'un objet (TX par kg ou par unité), si elle le rachète. */
export function rachat(catalogue: Donnees, objet: string, compagnie: string): number | undefined {
  const article = catalogue.metropole.article.find((a) => a.objet === objet && a.compagnie === compagnie)?.vente;
  return article ?? rachatEtranger(catalogue, objet, compagnie);
}

/** L'exotique d'une autre planète chez l'acheteur d'une Métropole : le prix d'ailleurs, stock vide (D287, D601). */
function rachatEtranger(catalogue: Donnees, objet: string, compagnie: string): number | undefined {
  const m = catalogue.metropole;
  const ville = m.ville.find((v) => v.acheteur === compagnie);
  const ici = ville ? m.planete.find((p) => p.villes.includes(ville.id)) : undefined;
  if (!ici || ici.exotique === objet || !m.planete.some((p) => p.exotique === objet)) return undefined;
  return Math.max(m.exotique.plancher_tx, m.exotique.ailleurs_tx);
}

/** La quantité vendue d'un objet coché : tout son stock, en unités entières (kg entiers pour le vrac). */
export function quantiteVendue(objet: string): number {
  return Math.floor(enStock(objet) + 1e-9);
}

/** D1617 : ce qui peut se vendre sans rien prendre à ce que les ateliers et les compagnies attendent. */
export function quantiteLibre(objet: string): number {
  return Math.max(0, Math.floor(enStock(objet) - attendu(objet) + 1e-9));
}

/** D1617 : coché, un objet attendu ne part que pour ce qui est libre ; s'il est attendu en entier, tout son stock (le
 * joueur l'a voulu). */
function parts(objets: string[]): Record<string, number> {
  return Object.fromEntries(
    objets.map((o): [string, number] => [o, quantiteLibre(o)]).filter(([o, q]) => q >= 1 && q < quantiteVendue(o)),
  );
}

/** D1432 : ce que le lot vend d'un objet coché : la part choisie, au plus le stock ; sinon tout. */
export function quantiteLot(objet: string): number {
  return Math.min(quantiteVendue(objet), lot.quantites[objet] ?? Infinity);
}

/** D1432 : règle la part vendue d'un objet coché (tout le stock, ou plus : pas de part). */
export function reglerLot(objet: string, quantite: number): void {
  const q = Math.floor(quantite);
  if (Number.isFinite(q) && q >= 1 && q < quantiteVendue(objet)) lot.quantites[objet] = q;
  else delete lot.quantites[objet];
}

/** Coche ou décoche un objet pour un lot chez cette compagnie (un lot ne va qu'à une compagnie). */
export function cocher(compagnie: string, objet: string): void {
  if (lot.compagnie !== compagnie) {
    lot.compagnie = compagnie;
    lot.objets = [];
    lot.quantites = {};
  }
  delete lot.quantites[objet];
  if (!lot.objets.includes(objet)) Object.assign(lot.quantites, parts([objet]));
  lot.objets = lot.objets.includes(objet) ? lot.objets.filter((o) => o !== objet) : [...lot.objets, objet];
  if (lot.objets.length === 0) lot.ouvert = false;
}

/** Remplace la sélection d'un coup (« Tout cocher »). */
export function cocherTout(compagnie: string, objets: string[]): void {
  lot.compagnie = compagnie;
  lot.objets = objets;
  lot.quantites = parts(objets);
  if (objets.length === 0) lot.ouvert = false;
}

export function viderLot(): void {
  lot.compagnie = null;
  lot.objets = [];
  lot.quantites = {};
  lot.ouvert = false;
}

/** Les objets cochés pour cette compagnie (aucun si le lot en prépare une autre). */
export function coches(compagnie: string): string[] {
  return lot.compagnie === compagnie ? lot.objets : [];
}

/** Ce qu'une compagnie donne d'un objet aujourd'hui : au cours de sa Métropole (D582). */
export function rachatDuJour(vue: VueBase, catalogue: Donnees, objet: string, compagnie: string): number | undefined {
  const prix = rachat(catalogue, objet, compagnie);
  return prix === undefined ? undefined : prix * cours(vue, villeDe(catalogue, compagnie).id, objet) * bonusVictoire(vue, catalogue, objet);
}

/** La victoire de la planète à l'Effort de Guerre (D800) : l'exotique se rachète plus cher tant qu'elle dure. */
export function bonusVictoire(vue: VueBase, catalogue: Donnees, objet: string): number {
  const v = vue.etat.victoire;
  const exotique = catalogue.metropole.planete.some((p) => p.exotique === objet);
  const actif = v != null && v.debut <= vue.maintenant && vue.maintenant < v.fin;
  return exotique && actif ? 1 + catalogue.capitale.effort.exotique_pct / 100 : 1;
}

/** La Métropole d'une compagnie (celle dont elle est l'acheteur), sinon la plus proche. */
export function villeDe(catalogue: Donnees, compagnie: string): Ville {
  return catalogue.metropole.ville.find((v) => v.acheteur === compagnie) ?? catalogue.metropole.ville[0];
}

export type CompteLot = {
  articles: Materiau[];
  brut: number;
  taxe: number;
  course: number;
  net: number;
  /** Trajet du cargo, en secondes. */
  delai: number;
  contrat: boolean;
};

/** Le compte d'un lot, comme le moteur le fera : un seul arrondi, la taxe sur le total, une course. */
export function compteLot(
  vue: VueBase,
  catalogue: Donnees,
  compagnie: string,
  objets: string[],
  combien: (objet: string) => number = quantiteLot,
): CompteLot {
  const articles = objets
    .map((objet) => ({ objet, quantite: combien(objet) }))
    .filter((a) => a.quantite >= 1);
  const valeur = articles.reduce((s, a) => s + a.quantite * (rachatDuJour(vue, catalogue, a.objet, compagnie) ?? 0), 0);
  const brut = Math.floor(valeur + 1e-9);
  const taxe = Math.floor((brut * catalogue.metropole.regles.taxe_pct) / 100);
  const ville = villeDe(catalogue, compagnie);
  const contrat = (vue.etat.contrats?.[compagnie] ?? 0) > vue.maintenant;
  const course = contrat || articles.length === 0 ? 0 : Math.min(fraisPort(vue, catalogue, ville.course_tx), brut - taxe);
  // Pendant la prise en main, les cargos font la route plus vite (comme le serveur).
  const delai = vue.etat.tutoriel < TUTO.LIBRE ? ville.delai_tutoriel_s : ville.delai_s;
  return { articles, brut, taxe, course, net: brut - taxe - course, delai, contrat };
}

/** Valeur d'un objet au cours du jour chez cette compagnie, pour tout le stock (arrondie). */
export function valeur(
  vue: VueBase,
  catalogue: Donnees,
  objet: string,
  compagnie: string,
  quantite: number,
): number | undefined {
  const prix = rachatDuJour(vue, catalogue, objet, compagnie);
  return prix === undefined ? undefined : Math.round(quantite * prix);
}

// --- Paniers par enseigne (D574) ----------------------------------------------------------------

/** Les paniers ouverts : enseigne → objet → quantité. Gardés sur cet appareil (PROVISOIRE, D580). */
export const paniers = $state<Record<string, Record<string, number>>>({});
let cleCompte = '';

function cle(): string {
  return `fondation.paniers.${cleCompte}`;
}

/** Relit les paniers du compte ouvert (au chargement de la base). */
export function lirePaniers(compte: string): void {
  cleCompte = compte;
  lireDerniers();
  for (const id of Object.keys(paniers)) delete paniers[id];
  try {
    const lus = JSON.parse(localStorage.getItem(cle()) ?? '{}') as Record<string, Record<string, number>>;
    for (const [enseigne, contenu] of Object.entries(lus)) {
      const propre = Object.fromEntries(
        Object.entries(contenu).filter(([, q]) => typeof q === 'number' && Number.isFinite(q) && q > 0),
      );
      if (Object.keys(propre).length > 0) paniers[enseigne] = propre;
    }
  } catch {
    // Paniers illisibles : on repart à vide.
  }
}

function garder(): void {
  try {
    localStorage.setItem(cle(), JSON.stringify(paniers));
  } catch {
    // Stockage refusé : les paniers valent pour la session.
  }
}

// --- « La même vente », « le même panier » (D1432) ------------------------------------------------

/** La dernière commande de chaque enseigne, gardée sur cet appareil comme les paniers. Une vente note 0 pour un objet
 * parti en entier : la fois suivante, tout son stock part encore. */
type Derniers = {
  achats: Record<string, { depart: number; contenu: Record<string, number> }>;
  ventes: Record<string, Record<string, number>>;
};
const derniers = $state<Derniers>({ achats: {}, ventes: {} });

function cleDerniers(): string {
  return `fondation.derniers.${cleCompte}`;
}

function lireDerniers(): void {
  derniers.achats = {};
  derniers.ventes = {};
  try {
    const lus = JSON.parse(localStorage.getItem(cleDerniers()) ?? '{}') as Partial<Derniers>;
    derniers.achats = lus.achats ?? {};
    derniers.ventes = lus.ventes ?? {};
  } catch {
    // Illisibles : rien à reprendre.
  }
}

function garderDerniers(): void {
  try {
    localStorage.setItem(cleDerniers(), JSON.stringify(derniers));
  } catch {
    // Stockage refusé : ils valent pour la session.
  }
}

/** Retient le contenu des achats partis des enseignes : on lit les cargos en route, d'où que vienne la commande. */
export function noterAchats(catalogue: Donnees, commandes: Commande[]): void {
  let change = false;
  for (const c of commandes) {
    if (!c.achat || c.plein || c.depart <= (derniers.achats[c.compagnie]?.depart ?? 0)) continue;
    const lignes = c.lignes.length > 0 ? c.lignes : [{ objet: c.objet, quantite: c.quantite }];
    const contenu = Object.fromEntries(lignes.filter((l) => auPanier(catalogue, c.compagnie, l.objet)).map((l) => [l.objet, l.quantite]));
    if (Object.keys(contenu).length === 0) continue;
    derniers.achats[c.compagnie] = { depart: c.depart, contenu };
    change = true;
  }
  if (change) garderDerniers();
}

/** Retient un panier emporté sur place par une flotte : aucun cargo n'en garde la trace. */
export function noterPanier(enseigne: string, depart: number): void {
  derniers.achats[enseigne] = { depart, contenu: { ...paniers[enseigne] } };
  garderDerniers();
}

/** Vrai si cette enseigne vend encore cet objet au panier (un bâtiment en kit se commande sur sa carte). */
function auPanier(catalogue: Donnees, enseigne: string, objet: string): boolean {
  return (
    fiche(objet)?.categorie !== 'kit' &&
    venduEnMetropole(objet, enseigne) &&
    catalogue.metropole.article.some((a) => a.compagnie === enseigne && a.objet === objet && a.achat != null)
  );
}

/** Le dernier panier commandé à cette enseigne, sans ce qu'elle ne vend plus. */
export function dernierPanier(catalogue: Donnees, enseigne: string): Materiau[] {
  return Object.entries(derniers.achats[enseigne]?.contenu ?? {})
    .filter(([objet, q]) => q >= 1 && auPanier(catalogue, enseigne, objet))
    .map(([objet, quantite]) => ({ objet, quantite }));
}

/** Remet le dernier panier de cette enseigne ; le joueur valide lui-même la commande. */
export function reprendrePanier(catalogue: Donnees, enseigne: string): void {
  for (const a of dernierPanier(catalogue, enseigne)) reglerPanier(enseigne, a.objet, a.quantite);
}

/** Retient le lot qui vient d'être vendu à cette compagnie. */
export function noterVente(compagnie: string, objets: string[], quantites: Record<string, number>): void {
  derniers.ventes[compagnie] = Object.fromEntries(objets.map((o) => [o, quantites[o] ?? 0]));
  garderDerniers();
}

/** Les objets de la dernière vente à cette compagnie que l'Entrepôt a encore. */
export function derniereVente(catalogue: Donnees, compagnie: string): string[] {
  return Object.keys(derniers.ventes[compagnie] ?? {}).filter(
    (o) => quantiteVendue(o) >= 1 && rachat(catalogue, o, compagnie) !== undefined,
  );
}

/** Ce qu'on revendrait d'un objet de la dernière vente : la même quantité, au plus le stock. */
export function quantiteDerniere(compagnie: string, objet: string): number {
  const q = derniers.ventes[compagnie]?.[objet] ?? 0;
  return q >= 1 ? Math.min(q, quantiteVendue(objet)) : quantiteVendue(objet);
}

/** Coche les objets de la dernière vente, aux mêmes quantités ; le joueur valide lui-même la vente. */
export function reprendreVente(catalogue: Donnees, compagnie: string): void {
  cocherTout(compagnie, derniereVente(catalogue, compagnie));
  for (const o of lot.objets) {
    const q = derniers.ventes[compagnie][o];
    if (q >= 1) reglerLot(o, Math.min(q, lot.quantites[o] ?? q));
  }
}

/** D1432 : l'article cherché depuis la Métropole (« Où trouver… ») : la page de l'enseigne s'y place en s'ouvrant. */
export const cherche = $state<{ objet: string | null }>({ objet: null });

/** Pas d'ajout au panier : 100 kg pour le vrac, une unité sinon. */
export function pasPanier(objet: string): number {
  return fiche(objet)?.vrac ? 100 : 1;
}

export function dansPanier(enseigne: string, objet: string): number {
  return paniers[enseigne]?.[objet] ?? 0;
}

/** Règle la quantité d'un article (0 : le retire du panier). */
export function reglerPanier(enseigne: string, objet: string, quantite: number): void {
  const contenu = { ...(paniers[enseigne] ?? {}) };
  if (quantite > 0) contenu[objet] = Math.floor(quantite);
  else delete contenu[objet];
  if (Object.keys(contenu).length > 0) paniers[enseigne] = contenu;
  else delete paniers[enseigne];
  garder();
}

export function ajouterPanier(enseigne: string, objet: string): void {
  reglerPanier(enseigne, objet, dansPanier(enseigne, objet) + pasPanier(objet));
}

/** D1524 : « Le plein » : ce que la Centrale peut encore prendre de ce combustible, sans dépasser la place de l'Entrepôt
 *  où il arrive, ni ce que le joueur peut payer (taxe et livraison comprises). */
export function pleinCentrale(vue: VueBase, catalogue: Donnees, article: Article, ville: string): number {
  if (!vue.etat.centrale.priorites.some((c) => c === article.objet)) return 0;
  const b = vue.bilan;
  const place = Math.min(
    b.capacite_combustible_kg - b.stock_combustible_kg - (vue.etat.entrepot[article.objet] ?? 0),
    b.entrepot_capacite_kg - b.entrepot_kg,
  );
  const kg = achatDuJour(vue, article, ville) * (1 + catalogue.metropole.regles.taxe_combustible_pct / 100);
  const bourse = vue.etat.tx - fraisPort(vue, catalogue, catalogue.metropole.regles.livraison_tx) - 2;
  return Math.max(0, Math.floor(Math.min(place, kg > 0 ? bourse / kg : 0) / 10) * 10);
}

/** D1543 : un combustible commandé s'arrête à l'Entrepôt (D1435) : le dire au moment de l'achat. */
export function suiteCombustible(vue: VueBase, lignes: { objet: string }[]): string {
  return lignes.some((l) => vue.etat.centrale.priorites.some((c) => c === l.objet && c !== 'carburant')) ? ` ${textes.jeu.ventes.commande_combustible}` : '';
}

export function viderPanier(enseigne: string): void {
  delete paniers[enseigne];
  garder();
}

/** Les articles d'un panier, dans l'ordre du catalogue de l'enseigne. */
export function articlesPanier(catalogue: Donnees, enseigne: string): Materiau[] {
  const contenu = paniers[enseigne] ?? {};
  return catalogue.metropole.article
    .filter((a) => a.compagnie === enseigne && a.achat != null && (contenu[a.objet] ?? 0) > 0)
    .map((a) => ({ objet: a.objet, quantite: contenu[a.objet] }));
}

/** Prix d'un achat, arrondi au TX du dessus (comme le moteur). */
export function prixAchat(quantite: number, prix: number): number {
  return Math.max(1, Math.ceil(quantite * prix - 1e-9));
}

export type ComptePanier = {
  lignes: { objet: string; quantite: number; prix: number }[];
  taxe: number;
  livraison: number;
  total: number;
};

/** Le compte d'un panier, comme le moteur : chaque ligne au cours du jour de la ville, arrondie ; s'il y
 * a des combustibles, la taxe sur leur montant et une livraison pour tout le panier (D544, D582). */
export function comptePanier(vue: VueBase, catalogue: Donnees, enseigne: string, ville: string): ComptePanier {
  const lignes = articlesPanier(catalogue, enseigne).map((a) => {
    const article = catalogue.metropole.article.find((x) => x.objet === a.objet && x.compagnie === enseigne);
    return { ...a, prix: article === undefined ? 0 : prixAchat(a.quantite, achatDuJour(vue, article, ville)) };
  });
  const combustibles = lignes.filter((l) => fiche(l.objet)?.categorie === 'combustible').reduce((s, l) => s + l.prix, 0);
  const taxe = combustibles > 0 ? taxeCombustible(vue, catalogue, combustibles) : 0;
  const livraison = combustibles > 0 ? fraisPort(vue, catalogue, catalogue.metropole.regles.livraison_tx) : 0;
  return { lignes, taxe, livraison, total: lignes.reduce((s, l) => s + l.prix, 0) + taxe + livraison };
}

/** Les enseignes qui ont un panier en cours. */
export function enseignesAvecPanier(): string[] {
  return Object.keys(paniers).filter((id) => Object.keys(paniers[id]).length > 0);
}


// --- Maquette V5 (D746 à D748) ------------------------------------------------------------------

/** D746 (41) : tout l'Entrepôt vendu à l'acheteur d'une Métropole, après la taxe et la course : la sortie
 * proposée quand il manque des TX. */
export function venteEntrepot(vue: VueBase, catalogue: Donnees, compagnie: string): { objets: number; net: number } {
  const objets = catalogue.metropole.article
    .filter((a) => a.compagnie === compagnie && a.vente != null)
    .map((a) => a.objet)
    .filter((objet) => quantiteLibre(objet) >= 1);
  const compte = compteLot(vue, catalogue, compagnie, objets, quantiteLibre);
  return { objets: compte.articles.length, net: compte.net };
}

/** D748 (42) : les paniers commandés depuis la liste de la Métropole, montrés « envoyés » tant que leur cargo
 * roule. La clé : l'enseigne ; la valeur : ce qui a été payé. */
export const envois = $state<Record<string, number>>({});

/** D748 (48) : l'annonce du Comptoir se prépare dans le visiophone ; la page choisit l'objet, en cartes.
 * `version` change à chaque mise en vente : la page relit alors les annonces. */
export const annonce = $state<{ objet: string; quantite: number; prix: number; version: number }>({
  objet: '',
  quantite: 1,
  prix: 100,
  version: 0,
});

/** D859 : le niveau de la base, la somme des niveaux de ses bâtiments. */
export function niveauBase(vue: VueBase): number {
  return Object.values(vue.etat.batiments).reduce((somme, b) => somme + (b?.niveau ?? 0), 0);
}

/** D859 : la hausse de Repair (prix du point et durée des travaux) selon le niveau de la base, comme le moteur. */
function facteurRepair(vue: VueBase, catalogue: Donnees): number {
  const r = catalogue.metropole.repair;
  return 1 + (Math.max(0, niveauBase(vue) - r.niveaux_offerts) * r.hausse_pct_par_niveau) / 100;
}

/** Le prix d'un point chez Repair pour cette base. */
export function pointRepair(vue: VueBase, catalogue: Donnees): number {
  return catalogue.metropole.repair.tx_par_point * facteurRepair(vue, catalogue);
}

/** Le prix de `points` points, arrondi au TX inférieur (D750), comme le serveur. */
export function prixRepair(vue: VueBase, catalogue: Donnees, points: number): number {
  return Math.floor(points * pointRepair(vue, catalogue) + 1e-9);
}

/** La durée des travaux à la base, en secondes, après le trajet du cargo (D859) ; aucune pendant la prise en main. */
export function dureeRepair(vue: VueBase, catalogue: Donnees, points: number): number {
  if (vue.etat.tutoriel < TUTO.LIBRE) return 0;
  return Math.round(points * catalogue.metropole.repair.s_par_point * facteurRepair(vue, catalogue));
}

/** D1619 : ouvre l'enseigne qui vend cet objet le moins cher, la quantité déjà au panier. `false` : personne ne le vend. */
export function allerAcheter(catalogue: Donnees, objet: string, quantite: number): boolean {
  const vendeurs = catalogue.metropole.article.filter((a) => a.objet === objet && a.achat);
  const a = vendeurs.sort((x, y) => x.achat! - y.achat!)[0];
  if (!a) return false;
  reglerPanier(a.compagnie, objet, Math.max(dansPanier(a.compagnie, objet), Math.ceil(quantite)));
  cherche.objet = objet;
  aller(cheminCompagnie(a.compagnie));
  return true;
}
