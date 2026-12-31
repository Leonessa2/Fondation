// Les flottes à l'écran (D544) : où elles sont à l'instant même, ce qu'elles portent. Les règles et
// les trajets viennent du moteur ; ici on ne fait que lire un trajet déjà calculé.

import textes from '../textes/fr.json';
import type { Blessures } from '../types/Blessures';
import type { ReglesSaut } from '../types/ReglesSaut';
import type { Domaine } from '../types/Domaine';
import type { Flotte } from '../types/Flotte';
import type { RaidEnRoute } from '../types/RaidEnRoute';
import type { Trajet } from '../types/Trajet';
import type { Vaisseau } from '../types/Vaisseau';
import type { VueBase } from '../types/VueBase';
import { fiche, jeu, nomObjet } from './base.svelte';
import { TUTO } from './visio.svelte';
import { distanceCarte, ecart, nomPoint, type Point } from './carte';
import { poids, remplir } from './format';
import { lireTourelle } from './tourelles';

export type FlotteFormee = { numero: number; flotte: Flotte };

/** Les flottes formées, avec leur numéro d'emplacement (0 = « Flotte 1 »). */
export function flottesFormees(vue: VueBase): FlotteFormee[] {
  return vue.etat.flottes
    .map((flotte, numero) => ({ numero, flotte }))
    .filter(({ flotte }) => flotte.vaisseaux.length > 0);
}

/** D2075 (Preda : « reconnaître les flottes d'un coup d'œil ») : une couleur par emplacement, pour son signe et son trait. Le
 *  rouge reste aux ennemis. */
const COULEURS_FLOTTES = ['#43d1ff', '#ffa23d', '#ff7ad9', '#b4ec51', '#a995ff', '#f4f7fa', '#ffe45c', '#35d99a', '#d9a06b'];
export const couleurFlotte = (numero: number): string => COULEURS_FLOTTES[numero % COULEURS_FLOTTES.length];

function boucler(x: number, y: number): Point {
  const { largeur, hauteur } = jeu.catalogue!.carte;
  return [((x % largeur) + largeur) % largeur, ((y % hauteur) + hauteur) % hauteur];
}

/** La longueur du trajet (le temps des terrains lents compris). */
function longueur(trajet: Trajet): number {
  return trajet.points.at(-1)?.[2] ?? 0;
}

/** La part du trajet déjà faite, de 0 à 1. */
export function avancee(trajet: Trajet, instant: number): number {
  const total = longueur(trajet);
  const entre = (x: number, a: number, b: number) => Math.max(0, Math.min(1, (x - a) / Math.max(1, b - a)));
  let part = entre(instant, trajet.depart, trajet.arrivee);
  // Le pilote s'épuise en route (D609), des unités n'ont plus de rations (D1431) : d'un changement d'allure au suivant.
  if ((trajet.elan || trajet.elans?.length) && total > 0) {
    let avant = [trajet.depart, 0];
    let apres = [trajet.arrivee, total];
    for (const e of [...(trajet.elan ? [trajet.elan] : []), ...(trajet.elans ?? [])]) {
      if (instant <= e[0]) {
        apres = e;
        break;
      }
      avant = e;
    }
    part = (avant[1] + (apres[1] - avant[1]) * entre(instant, avant[0], apres[0])) / total;
  }
  return trajet.barrage === null || total <= 0 ? part : Math.min(part, trajet.barrage / total);
}

/** Où se trouve la flotte à cet instant. */
export function placeDe(flotte: Flotte, instant: number): Point {
  const trajet = flotte.trajet;
  if (trajet === null) return flotte.position;
  const fait = avancee(trajet, instant) * longueur(trajet);
  for (let i = 1; i < trajet.points.length; i++) {
    const a = trajet.points[i - 1];
    const b = trajet.points[i];
    if (fait >= b[2]) continue;
    const part = Math.max(0, (fait - a[2]) / (b[2] - a[2]));
    return boucler(a[0] + (b[0] - a[0]) * part, a[1] + (b[1] - a[1]) * part);
  }
  return destination(flotte) ?? flotte.position;
}

/** Où va la flotte (aucun : elle est arrêtée). */
export function destination(flotte: Flotte): Point | null {
  const fin = flotte.trajet?.points.at(-1);
  return fin ? boucler(fin[0], fin[1]) : null;
}

/** Vrai si ces deux points sont le même endroit. */
export function surPlace(a: Point, b: Point): boolean {
  return Math.hypot(...ecart(a, b)) <= jeu.catalogue!.flottes.regles.portee_u;
}

/** Vrai si la flotte est arrêtée à cet endroit. */
export function estA(flotte: Flotte, lieu: Point): boolean {
  return flotte.vaisseaux.length > 0 && flotte.trajet === null && !flotte.saut && surPlace(flotte.position, lieu);
}

// --- Le saut vers une autre planète (D598) -----------------------------------------------------

/** D1563 : les deux orbites d'un saut, de la planète du joueur à celle-ci. Aucune : elle n'est pas à portée. */
function orbites(planete: string) {
  const s = jeu.catalogue!.flottes.saut;
  const de = s.orbite.find((o) => o.planete === s.depuis);
  const vers = s.orbite.find((o) => o.planete === planete);
  return de && vers && planete !== s.depuis ? { de, vers, s } : null;
}

/** Les planètes où l'on peut sauter. */
export function planetesASauter(): string[] {
  const s = jeu.catalogue!.flottes.saut;
  return s.orbite.map((o) => o.planete).filter((p) => p !== s.depuis);
}

/** Durée d'un saut vers cette planète (secondes) pour un départ à cet instant : la distance entre les
 *  deux planètes (même calcul que le moteur). Aucune : la planète n'est pas à portée. */
export function dureeSaut(planete: string, instant: number): number | null {
  const o = orbites(planete);
  if (!o) return null;
  const tour = (x: { periode_h: number; phase: number }) => instant / 3600 / x.periode_h + x.phase;
  const angle = 2 * Math.PI * (tour(o.vers) - tour(o.de));
  const [a, b] = [o.de.rayon_u, o.vers.rayon_u];
  return Math.round(Math.sqrt(a * a + b * b - 2 * a * b * Math.cos(angle)) * o.s.heures_par_u * 3600);
}

/** D1563 : la fenêtre de saut court vers une planète. Les deux planètes se croisent à intervalle fixe ; autour de ce
 *  moment, le saut reste court pendant quelques heures. */
export interface FenetreSaut {
  /** Le saut est court maintenant. */
  ouverte: boolean;
  /** Secondes avant son ouverture (0 si elle est ouverte). */
  dans: number;
  /** Secondes avant sa fermeture. */
  ferme: number;
  /** Durée du saut le plus court, en secondes. */
  mini: number;
  /** D1755 : où en est la fenêtre ouverte : −1 à l'ouverture, 0 au plus près, 1 à la fermeture. */
  avance: number;
}

export function fenetreSaut(planete: string, instant: number): FenetreSaut | null {
  const s = jeu.catalogue!.flottes.saut;
  return planete === s.depuis ? null : fenetreEntre(s.depuis, planete, instant, s);
}

/** D1755 : la même fenêtre, entre deux planètes quelconques. */
export function fenetreEntre(depuis: string, planete: string, instant: number, s: ReglesSaut): FenetreSaut | null {
  const de = s.orbite.find((x) => x.planete === depuis);
  const vers = s.orbite.find((x) => x.planete === planete);
  if (!de || !vers) return null;
  const o = { de, vers, s };
  const [a, b] = [o.de.rayon_u, o.vers.rayon_u];
  const pres = Math.abs(a - b);
  // La part de tour, de chaque côté du croisement, où la distance reste sous court_facteur × la plus petite.
  const limite = pres * o.s.court_facteur;
  const part = Math.acos(Math.max(-1, Math.min(1, (a * a + b * b - limite * limite) / (2 * a * b)))) / (2 * Math.PI);
  const croise = Math.abs(1 / o.vers.periode_h - 1 / o.de.periode_h);
  // Où en est le tour de l'une par rapport à l'autre : un entier quand elles se croisent, toujours vers l'avant.
  const sens = 1 / o.vers.periode_h > 1 / o.de.periode_h ? 1 : -1;
  const tour = sens * ((instant / 3600) * (1 / o.vers.periode_h - 1 / o.de.periode_h) + o.vers.phase - o.de.phase);
  const reste = tour - Math.floor(tour);
  const ouverte = reste <= part || reste >= 1 - part;
  const secondes = (tours: number) => (tours / croise) * 3600;
  return {
    ouverte,
    dans: ouverte ? 0 : secondes(1 - part - reste),
    ferme: secondes(reste <= part ? part - reste : 1 + part - reste),
    mini: Math.round(pres * o.s.heures_par_u * 3600),
    avance: (reste <= 0.5 ? reste : reste - 1) / part,
  };
}

/** Carburant (kg) que la flotte brûle pendant un saut de cette durée. */
export function carburantSaut(flotte: Flotte, duree: number): number {
  return Math.ceil(moteurs(flotte).length * jeu.catalogue!.flottes.saut.carburant_kg_h * (duree / 3600));
}

/** Ce qu'il faut à bord pour partir : l'aller, et le retour s'il repartait dès l'arrivée. */
export function carburantAllerRetour(flotte: Flotte, planete: string, instant: number): number {
  const aller = dureeSaut(planete, instant) ?? 0;
  const { charge_s, approche_s } = jeu.catalogue!.flottes.saut;
  const retour = dureeSaut(planete, instant + charge_s + aller + approche_s) ?? 0;
  // D1152 : le vol d'approche brûle aussi.
  return carburantSaut(flotte, aller + approche_s) + carburantSaut(flotte, retour);
}

/** L'exotique d'une autre planète que `planete` dans la soute, en kg (D284). */
export function exotiqueEtrangerKg(flotte: Flotte, planete: string): number {
  return jeu
    .catalogue!.metropole.planete.filter((p) => p.id !== planete)
    .reduce((kg, p) => kg + (flotte.soute[p.exotique] ?? 0), 0);
}

/** D1174 : la part de la chance normale des Superviseurs de la repérer (tout en Furtif : très basse). */
export function facteurReperage(flotte: Flotte): number {
  const furtive = flotte.vaisseaux.length > 0 && flotte.vaisseaux.every((v) => v.modele === 'furtif');
  return furtive ? Math.min(100, Math.max(0, jeu.catalogue!.flottes.saut.furtif_reperage_pct)) / 100 : 1;
}

/** Vrai si l'arrivée sur `planete` y déclenche l'alerte : exotique d'ailleurs, pas tout en Furtif. */
export function donneLAlerte(flotte: Flotte, planete: string): boolean {
  return !flotte.vaisseaux.every((v) => v.modele === 'furtif') && exotiqueEtrangerKg(flotte, planete) > 1e-6;
}

/** Le risque (%) d'être interceptée par les bots de `planete` à l'approche (D599, même calcul
 *  que le moteur). */
export function risqueInterception(flotte: Flotte, planete: string): number {
  if (!donneLAlerte(flotte, planete)) return 0;
  const r = jeu.catalogue!.flottes.saut;
  const brut = Math.min(
    r.interception_max_pct,
    r.interception_base_pct + r.interception_par_tonne_pct * (exotiqueEtrangerKg(flotte, planete) / 1000),
  );
  const puissance = flotte.vaisseaux.reduce((p, v) => p + apports(v).puissance, 0);
  return (brut * r.puissance_moitie) / (r.puissance_moitie + Math.max(0, puissance));
}

/** D1417 : les Bâtiments-Unités Sac et Sol ou Air, comme le moteur (`flottes::SAC`, `DEPLACEMENT`). */
export const SAC = 'uni_sac';
export const DEPLACEMENT = 'uni_deplacement';

/** D1417 : ce qui fait marcher ou voler une unité (ses bottes ou son réacteur dorsal), s'il y en a. */
export function deplacementUnite(v: Vaisseau) {
  return jeu.catalogue!.flottes.unites.deplacement.find((p) => (v.contenus[DEPLACEMENT]?.[p.id] ?? 0) >= 1 - 1e-9) ?? null;
}

/** D840 : un véhicule roule ou vole selon sa propulsion montée (Moteur : terre, Propulseur : air), comme le moteur. */
export function domaineVaisseau(v: Vaisseau): Domaine | null {
  // D1417 : une unité marche avec ses bottes, vole avec son réacteur dorsal.
  if (ficheVaisseau(v.modele)?.unite) return deplacementUnite(v)?.domaine ?? null;
  for (const id of v.equipements) {
    const p = ficheEquipement(id)?.propulsion;
    if (p) return p;
  }
  return null;
}

/** Vrai si ce véhicule vole (un Propulseur monté). */
export function voleSeul(v: Vaisseau): boolean {
  return domaineVaisseau(v) === 'air';
}

/** D840 : le nom d'un véhicule selon sa propulsion (un Stockeur à moteur est un Camion, à propulseur un X38). */
export function nomVaisseau(v: Vaisseau): string {
  // D1197 : le nom que le joueur lui a donné.
  if (v.nom) return v.nom;
  const variantes: Record<string, Partial<Record<Domaine, string>>> = textes.jeu.variantes_vaisseaux;
  const domaine = domaineVaisseau(v);
  return (domaine && variantes[v.modele]?.[domaine]) || nomObjet(v.modele);
}

/** D1197 : le nom d’un véhicule dans sa flotte : le sien s’il en a un, sinon « Fox 2 ». */
export function nomNumerote(v: Vaisseau, position: number): string {
  return v.nom || `${nomVaisseau(v)} ${position + 1}`;
}

/** Vrai si la flotte peut sauter : elle vole, ses terrestres tiennent dans les soutes. */
export function vole(flotte: Flotte): boolean {
  return flotte.vaisseaux.some(voleSeul) && melangePossible(flotte.vaisseaux);
}

/** La Métropole d'une autre planète où la flotte est en escale à cet instant (partie raider : aucune, D685). */
export function escale(flotte: Flotte, instant: number): string | null {
  const s = flotte.saut;
  return s && !s.retour && !s.raid && s.arrivee <= instant ? s.ville : null;
}

/** Le raid que mène la flotte depuis son escale (D685), s'il y en a un. */
export function raidDe(flotte: Flotte): RaidEnRoute | null {
  return flotte.saut?.raid ?? null;
}

/** Une route de raid : celle d'un raid à soi ou d'un pillard vu sur la carte (D688). */
type Route = { depart: number; arrivee: number; demi_tour?: number | null };

/** L'heure où le raid finit : à la colonie, ou de retour à l'escale après un demi-tour (D693). */
export function finRaid(r: Route): number {
  return r.demi_tour != null ? 2 * r.demi_tour - r.depart : r.arrivee;
}

/** Où en est le raid sur sa route, de 0 (l'escale) à 1 (la colonie) : il revient après un demi-tour. */
export function partRaid(r: Route, instant: number): number {
  const duree = Math.max(1, r.arrivee - r.depart);
  const part = r.demi_tour != null ? (finRaid(r) - instant) / duree : (instant - r.depart) / duree;
  return Math.min(1, Math.max(0, part));
}

/**
 * D1803 : où est le raid à cet instant, de son escale (`depuis`) à la colonie : tout droit, ou par les points de sa route
 * discrète. Miroir de `RaidEnRoute::position`.
 */
export function placeRaid(depuis: Point, r: Route & { point: Point; detour?: Point[] }, instant: number): Point {
  const points = [depuis, ...(r.detour ?? []), r.point];
  const longueurs = points.slice(1).map((p, i) => distanceCarte(points[i], p));
  let reste = partRaid(r, instant) * longueurs.reduce((n, l) => n + l, 0);
  for (let i = 0; i < longueurs.length; i++) {
    if (reste <= longueurs[i] || i === longueurs.length - 1) {
      const part = longueurs[i] > 0 ? Math.min(1, reste / longueurs[i]) : 1;
      const [dx, dy] = ecart(points[i], points[i + 1]);
      return [points[i][0] + dx * part, points[i][1] + dy * part];
    }
    reste -= longueurs[i];
  }
  return depuis;
}

/**
 * Les poursuites que le radar de bord de la flotte `numero` a vu venir sur ce raid (D692) et qui
 * comptent encore : rencontre à venir, et avant son retour si elle a fait demi-tour (D693).
 */
export function poursuivantes(vue: VueBase, numero: number, r: RaidEnRoute, instant: number) {
  return vue.etat.journal.flatMap((m) =>
    m.quoi.type === 'poursuivie' &&
    m.quoi.flotte === numero &&
    m.instant >= r.depart &&
    m.quoi.rencontre > instant &&
    (r.demi_tour == null || m.quoi.rencontre <= finRaid(r))
      ? [m.quoi]
      : [],
  );
}

/** La Métropole où la flotte est arrêtée (aucune : elle est ailleurs). */
export function villeDe(flotte: Flotte): string | null {
  return Object.entries(jeu.catalogue!.carte.villes).find(([, point]) => estA(flotte, point!))?.[0] ?? null;
}

export function ficheVaisseau(id: string) {
  return jeu.catalogue!.flottes.vaisseau.find((v) => v.id === id);
}

/**
 * D851, D1199 : le rayon (u) où la flotte voit passer une flotte ennemie : celui de son meilleur vaisseau (une station
 * seulement déployée, D981), multiplié quand un radar de bord marche (D692, D840), et encore pour un Support (D1839 :
 * `portee_x`, du bilan). Miroir de `veille::detection_u`.
 */
export function detectionDe(flotte: Flotte, portee_x: number): number {
  let rayon = 0;
  for (const v of flotte.vaisseaux) {
    const fiche = ficheVaisseau(v.modele);
    if (fiche && (fiche.station === null || flotte.deployee)) rayon = Math.max(rayon, fiche.detection_u);
  }
  // D1794 : le meilleur Radar à bord multiplie cette vue.
  const dedans = flotte.vaisseaux.filter((v) => v.equipements.includes('veh_atelier')).map((v) => v.contenus['veh_atelier'] ?? {});
  const radars = jeu.catalogue!.production.perimetre.radar.filter((r) => dedans.some((c) => (c[r.id] ?? 0) >= 1 - 1e-9));
  return rayon * Math.max(1, ...radars.map((r) => r.vue_x)) * (radars.length > 0 || flotte.deployee ? portee_x : 1);
}

/** D1837 : la flotte porte un détecteur de radar dans un Atelier. */
export function porteDetecteur(flotte: Flotte): boolean {
  return flotte.vaisseaux.some((v) => v.equipements.includes('veh_atelier') && Object.entries(v.contenus['veh_atelier'] ?? {}).some(([o, q]) => o.startsWith('detecteur_radar_') && (q ?? 0) >= 1 - 1e-9));
}

/** Le niveau d'un emplacement du véhicule : un équipement, ou la soute (D547). */
export function niveauDe(v: Vaisseau, id: string): number {
  return v.niveaux[id] ?? ficheEquipement(id)?.niveau ?? 1;
}

/** Ce que le niveau d'un emplacement fait à sa contenance (D1606 : plus doux au-delà de `niveau_doux`, comme le moteur). */
export function croissance(niveau: number): number {
  const r = jeu.catalogue!.flottes.regles;
  const n = Math.max(1, niveau);
  return r.croissance_stockage ** (Math.min(n, r.niveau_doux) - 1) * (1 + r.stockage_doux * Math.max(0, n - r.niveau_doux));
}

/** La recharge après l'amélioration vers ce niveau, en secondes réelles, avant l'aide du Spatioport. */
export function rechargeVers(atteint: number): number {
  const r = jeu.catalogue!.flottes.regles;
  const n = Math.max(2, atteint);
  return r.amelioration_recharge_s * r.croissance_recharge ** (Math.min(n, r.niveau_doux) - 2) * r.croissance_recharge_douce ** Math.max(0, n - r.niveau_doux);
}

/** Capacité du stockage d'un équipement, à son niveau. */
export function stockageKg(v: Vaisseau, equipement: string): number {
  return (ficheEquipement(equipement)?.stockage_kg ?? 0) * croissance(niveauDe(v, equipement));
}

/** Capacité de la soute d'un véhicule, à son niveau. */
export function souteVehicule(v: Vaisseau): number {
  // D1417 : une unité porte ce que tient son sac à dos, au niveau de son Sac.
  if (ficheVaisseau(v.modele)?.unite) {
    const sac = jeu.catalogue!.flottes.unites.sac.find((s) => (v.contenus[SAC]?.[s.id] ?? 0) >= 1 - 1e-9);
    return (sac?.soute_kg ?? 0) * croissance(niveauDe(v, SAC));
  }
  return (ficheVaisseau(v.modele)?.soute_kg ?? 0) * croissance(niveauDe(v, 'soute'));
}

/** D1775 : le Quai d'un véhicule : son niveau dit à quelle vitesse il charge et décharge. */
export const QUAI = 'veh_quai';

/** Ce que passe un Quai de ce niveau, en kg par seconde. Miroir de `Vaisseau::quai_kg_s`. */
export function debitQuai(niveau: number): number {
  return jeu.catalogue!.flottes.regles.quai_kg_s * croissance(niveau);
}

/** Ce que passer ces kg prend au Quai de ce véhicule, en secondes. */
export function tempsQuai(v: Vaisseau, kg: number): number {
  return kg > 1e-6 ? Math.ceil(kg / debitQuai(niveauDe(v, QUAI))) : 0;
}

/** L'heure où tous les Quais de la flotte ont fini (0 : rien n'est passé). */
export function finQuai(flotte: Flotte): number {
  return Math.max(0, ...flotte.vaisseaux.map((v) => v.quai ?? 0));
}

/** Prix de l'amélioration au niveau suivant (null : niveau maximal). */
export function coutAmelioration(v: Vaisseau, id: string): number | null {
  const r = jeu.catalogue!.flottes.regles;
  const niveau = Math.max(1, niveauDe(v, id));
  // Sans stockage, rien à améliorer ; D1775 : sauf le Quai, qui charge et décharge plus vite.
  if (id !== QUAI && ficheEquipement(id)?.stockage_kg === 0) return null;
  if (niveau >= r.niveau_max) return null;
  return Math.round(r.amelioration_tx * r.croissance_cout ** (Math.min(niveau, r.niveau_doux) - 1) * r.croissance_cout_douce ** Math.max(0, niveau - r.niveau_doux));
}

/** D976 : les liquides de la flotte (eau, carburant), au Réservoir, en kg. */
export function liquides(flotte: Flotte): number {
  return Object.entries(flotte.soute)
    .filter(([objet]) => fiche(objet)?.liquide)
    .reduce((total, [objet, quantite]) => total + (quantite ?? 0) * (fiche(objet)?.poids_kg ?? 1), 0);
}

/** D976 : la contenance du Réservoir : les réservoirs de bord et les équipements Réservoir. */
export function reservoirMax(flotte: Flotte): number {
  return flotte.vaisseaux.reduce((total, v) => total + reservoirVehicule(v), 0);
}

/** Ce que la flotte peut porter, en kg. */
export function souteMax(flotte: Flotte): number {
  return flotte.vaisseaux.reduce((total, v) => total + souteVehicule(v), 0);
}

/** Les munitions d'une famille de tourelles (pas celles des bastions du front). */
export function estMunition(objet: string): boolean {
  return jeu.catalogue!.flottes.tourelles.famille.some((f) => objet === `munitions_${f.id}`);
}

const kgMunitions = (contenu: Partial<Record<string, number>>) =>
  Object.entries(contenu).reduce((s, [o, q]) => (estMunition(o) ? s + (q ?? 0) * poidsKg(o) : s), 0);

/** D2018 : la place des munitions dans le Poste de combat de ce véhicule, à son niveau (0 sans lui). */
export function munitionsMax(v: Vaisseau): number {
  return v.equipements.reduce((s, e) => s + (ficheEquipement(e)?.munitions_kg ?? 0) * croissance(niveauDe(v, e)), 0);
}

/** D2018 : les munitions de ce véhicule rangées dans son Poste de combat, en kg ; le trop-plein est au Stockage. */
export function munitionsAuPoste(v: Vaisseau): number {
  return Math.min(kgMunitions(v.soute ?? {}), munitionsMax(v));
}

/** D2018 : pour toute la flotte (comme `Flotte::munitions_au_poste_kg`). */
export function munitionsFlotte(flotte: Flotte): { kg: number; max: number } {
  const max = flotte.vaisseaux.reduce((s, v) => s + munitionsMax(v), 0);
  const kg = flotte.repartir ? Math.min(kgMunitions(flotte.soute), max) : flotte.vaisseaux.reduce((s, v) => s + munitionsAuPoste(v), 0);
  return { kg, max };
}

/** D2018 : ce contenu en deux : les munitions du Poste de combat (`kg` en tout), et le reste, au Stockage. */
export function partager(contenu: Partial<Record<string, number>>, kg: number): { poste: [string, number][]; stockage: [string, number][] } {
  const part = kg > 1e-6 ? Math.min(1, kg / Math.max(1e-9, kgMunitions(contenu))) : 0;
  const tout = Object.entries(contenu).map(([o, q]): [string, number, number] => [o, q ?? 0, estMunition(o) ? part : 0]);
  return {
    poste: tout.map(([o, q, p]): [string, number] => [o, q * p]).filter(([, q]) => q > 1e-6),
    stockage: tout.map(([o, q, p]): [string, number] => [o, q * (1 - p)]).filter(([, q]) => q > 1e-6),
  };
}

/** Ce qu'elle porte en soute, en kg (D976 : sans les liquides, qui sont au Réservoir ; D2018 : ni les munitions des Postes). */
export function soute(flotte: Flotte): number {
  const objets = Object.entries(flotte.soute)
    .filter(([objet]) => !fiche(objet)?.liquide)
    .reduce((total, [objet, quantite]) => total + (quantite ?? 0) * (fiche(objet)?.poids_kg ?? 1), 0);
  return objets - munitionsFlotte(flotte).kg + (jeu.catalogue!.missions.mission.find((m) => m.id === flotte.mission)?.poids_kg ?? 0);
}

/** D1424 : ce que porte ce véhicule-là (la soute de la flotte en est la somme), en kg : le fret, ou les liquides. */
export function porteVehicule(v: Vaisseau, liquide = false): number {
  const tout = Object.entries(v.soute ?? {})
    .filter(([objet]) => (fiche(objet)?.liquide ?? false) === liquide)
    .reduce((total, [objet, quantite]) => total + (quantite ?? 0) * (fiche(objet)?.poids_kg ?? 1), 0);
  return liquide ? tout : tout - munitionsAuPoste(v);
}

/** D1450 : la Cuve d'un véhicule : son carburant s'y range et s'y brûle ; sans elle, il ne part pas. */
export const CUVE = 'veh_cuve';

/** D1424, D1450 : la contenance de la Cuve de ce véhicule, selon son châssis et son niveau ; sans Cuve, rien. */
export function reservoirVehicule(v: Vaisseau): number {
  if (!v.equipements.includes(CUVE)) return 0;
  return (ficheVaisseau(v.modele)?.reservoir_kg ?? 0) * croissance(niveauDe(v, CUVE));
}

/** D1424 : le fret de chaque véhicule, avec la marchandise de la mission dans celui qui a le plus de place (comme le
 *  moteur, `frets_kg`). */
export function fretsVehicules(flotte: Flotte): number[] {
  const frets = flotte.vaisseaux.map((v) => porteVehicule(v));
  let reste = Math.max(0, soute(flotte) - frets.reduce((s, x) => s + x, 0));
  for (let k = 0; k < frets.length && reste > 1e-6; k++) {
    const places = flotte.vaisseaux.map((v, i) => souteVehicule(v) - frets[i]);
    const n = places.lastIndexOf(Math.max(...places));
    const pris = Math.min(reste, Math.max(0, places[n]));
    frets[n] += pris;
    reste -= pris;
  }
  if (frets.length > 0) frets[0] += reste;
  return frets;
}

/** D1197, D1424 : un véhicule porte plus que son stockage (en mode équilibré, les autres prennent le trop-plein). */
export function deborde(flotte: Flotte): boolean {
  if (flotte.repartir) return soute(flotte) > souteMax(flotte) + 1e-6;
  return fretsVehicules(flotte).some((kg, i) => kg > souteVehicule(flotte.vaisseaux[i]) + 1e-6);
}

/** D1438 : les points d'état que coûte la surcharge de la soute, comme un bâtiment (comme `Flotte::surcharge_pct`) ; pour un
 * seul véhicule si `position` est donné. */
export function surchargePct(flotte: Flotte, position?: number): number {
  const r = jeu.catalogue!.batiments.regles;
  const malus = (kg: number, max: number) => {
    if (max <= 0) return kg > 1e-6 ? 100 : 0;
    return kg <= max ? 0 : Math.min(100, r.surcharge_malus_pct * Math.ceil((kg / max - 1) / r.surcharge_tranche - 1e-9));
  };
  if (flotte.repartir) return malus(soute(flotte), souteMax(flotte));
  const tous = fretsVehicules(flotte).map((kg, i) => malus(kg, souteVehicule(flotte.vaisseaux[i])));
  return position !== undefined ? (tous[position] ?? 0) : Math.max(0, ...tous);
}

/** D1432 : le nom d'un modèle de véhicule, accordé : « 2 Chasseurs », « 8 Fox ». */
export function nomModele(modele: string, n: number): string {
  const nom = nomObjet(modele);
  if (n < 2) return nom;
  const pluriels: Record<string, string> = textes.jeu.pluriels_vaisseaux;
  return pluriels[modele] ?? (/[sxz]$/.test(nom) ? nom : `${nom}s`);
}

/** Ses véhicules, en mots (vide : aucun). */
function composition(flotte: Flotte | undefined): string {
  const nombres: Record<string, number> = {};
  for (const v of flotte?.vaisseaux ?? []) nombres[v.modele] = (nombres[v.modele] ?? 0) + 1;
  return Object.entries(nombres)
    .map(([modele, n]) => (n > 1 ? `${n} ${nomModele(modele, n)}` : nomObjet(modele)))
    .join(' + ');
}

/** Le nom d'une flotte : celui de ses véhicules (D545), ou « Flotte 2 » tant qu'elle est vide. D1432 : deux flottes
 *  pareilles gardent chacune leur numéro (« 8 Fox · F2 »), et ce nom est le même partout, carte comprise. */
export function nomFlotte(vue: VueBase, numero: number): string {
  if (vue.etat.flottes[numero]?.tir) return textes.jeu.tirs.nom;
  const nom = composition(vue.etat.flottes[numero]);
  if (nom === '') return remplir(textes.jeu.flotte.titre, { n: numero + 1 });
  const pareille = vue.etat.flottes.some((f, i) => i !== numero && f.vaisseaux.length > 0 && composition(f) === nom);
  return pareille ? remplir(textes.jeu.flotte.nom_numero, { nom, n: numero + 1 }) : nom;
}

/** D1835 : ce nom là où la place manque (la vignette de la colonne) : « 8 Fox » y tient, « 2 Bombardiers + 2 Chasseurs »
 *  devient « Flotte 2 ». */
export function nomCourt(vue: VueBase, numero: number): string {
  const nom = nomFlotte(vue, numero);
  const tient = nom.length <= 14 && nom.split(' ').every((mot) => mot.length <= 10);
  return tient ? nom : remplir(textes.jeu.flotte.titre, { n: numero + 1 });
}

export function ficheEquipement(id: string) {
  return jeu.catalogue!.flottes.equipement.find((e) => e.id === id);
}

/** Les équipements sans lesquels ce véhicule ne part pas, et qu'il n'a pas. */
export function manquants(v: Vaisseau): string[] {
  // D1116, D1417 : à une unité, il ne faut que ses bottes ou son réacteur dorsal.
  if (ficheVaisseau(v.modele)?.unite) return deplacementUnite(v) ? [] : [PAS];
  const requis = jeu.catalogue!.flottes.equipement.filter((e) => e.requis && !v.equipements.includes(e.id)).map((e) => e.id);
  // D840 : il lui faut aussi une propulsion, Moteur ou Propulseur.
  if (domaineVaisseau(v) === null) return [...requis, PROPULSION];
  // D2027 : un Propulseur ou un Moteur vide ne marche pas : il lui faut son Moteur A8 ou M4.
  const vide = v.equipements.map(ficheEquipement).find((e) => e?.propulsion && !e.accepte.some((o) => (v.contenus[e.id]?.[o] ?? 0) >= 1 - 1e-9));
  return vide ? [...requis, vide.accepte[0]] : requis;
}
/** Ce qui manque quand ni Moteur ni Propulseur n'est monté. */
export const PROPULSION = 'propulsion';
/** D1417 : de même pour une unité sans bottes ni réacteur dorsal. */
export const PAS = 'bottes_ou_reacteur';

function poidsKg(objet: string): number {
  return fiche(objet)?.poids_kg ?? 0;
}

/** Poids de ce que contient un équipement (D546). */
export function contenuKg(v: Vaisseau, equipement: string): number {
  return Object.entries(v.contenus[equipement] ?? {}).reduce((t, [o, q]) => t + (q ?? 0) * poidsKg(o), 0);
}

/** Ce que fournit le contenu d'un équipement (ou de tous). */
export function apports(v: Vaisseau, equipement?: string) {
  const total = { cpu: 0, mw: 0, puissance: 0 };
  for (const e of v.equipements) {
    if (equipement !== undefined && e !== equipement) continue;
    for (const [objet, q] of Object.entries(v.contenus[e] ?? {})) {
      const a = jeu.catalogue!.flottes.apport.find((x) => x.objet === objet);
      if (!a) continue;
      total.cpu += a.cpu * (q ?? 0);
      total.mw += a.mw * (q ?? 0);
      total.puissance += a.puissance * (q ?? 0);
    }
  }
  return total;
}

/** Masse d'un véhicule : carcasse, équipements et leur contenu, sans la soute. */
export function masseVehicule(v: Vaisseau): number {
  return (
    poidsKg(v.modele) +
    v.equipements.reduce((t, e) => t + poidsKg(e) + contenuKg(v, e), 0)
  );
}

/** Ce que soulève un Propulseur ou un Moteur, à son niveau (D2027). */
export const portanceDe = (v: Vaisseau, equipement: string): number => (ficheEquipement(equipement)?.portance_kg ?? 0) * croissance(niveauDe(v, equipement));

/** Ce qu'il soulève : sa propulsion et son châssis (D1114) ; D2019 : au niveau de son Stockage. */
function portanceVehicule(v: Vaisseau): number {
  const f = ficheVaisseau(v.modele);
  return v.equipements.reduce((t, e) => t + portanceDe(v, e), 0) + (f?.porte_kg ?? 0) * (f?.unite ? 1 : croissance(niveauDe(v, 'soute')));
}

/** Masse de la flotte (soute comprise) et ce que ses turbines soulèvent. */
/** D853 : la masse que la propulsion doit soulever, sans les structures (elles portent leur propre poids). */
export function masseFlotte(flotte: Flotte): { masse: number; portance: number } {
  return {
    masse: flotte.vaisseaux.reduce((t, v) => t + masseVehicule(v) - poidsKg(v.modele), 0) + soute(flotte) + munitionsFlotte(flotte).kg + liquides(flotte),
    portance: flotte.vaisseaux.reduce((t, v) => t + portanceVehicule(v), 0),
  };
}

/** L'équipement monté où cet objet irait (aucun : il ne s'y range pas, ou plus de place). */
export function rangementDe(v: Vaisseau, objet: string): string | null {
  if (!chassisPorte(v, objet)) return null;
  for (const e of v.equipements) {
    const f = ficheEquipement(e);
    // D1417 : une unité n'a qu'un sac, et des bottes ou un réacteur dorsal.
    if ((e === SAC || e === DEPLACEMENT) && contenuKg(v, e) > 0) continue;
    // D2019 : une seule baie de calcul par Navigation.
    if (objet.startsWith('baie_') && Object.entries(v.contenus[e] ?? {}).some(([o, q]) => o.startsWith('baie_') && (q ?? 0) > 0)) continue;
    if (f?.accepte.includes(objet) && contenuKg(v, e) + poidsKg(objet) <= stockageKg(v, e) + 1e-9) return e;
  }
  return null;
}

/** D973 : vrai si le châssis porte cet objet (une tourelle d'une famille permise, une plaque d'une armure acceptée). */
export function chassisPorte(v: Vaisseau, objet: string): boolean {
  const c = jeu.catalogue!;
  const fiche = ficheVaisseau(v.modele);
  if (!fiche) return true;
  // D1746 : les tourelles n'ont plus « sol » ni « air » dans leur nom (D1326) ; l'arme d'un Marine suit la même règle.
  const famille = familleArme(objet);
  if (famille) return fiche.tourelles.length === 0 || fiche.tourelles.includes(famille);
  const plaque = c.flottes.plaque.find((p) => p.id === objet);
  return plaque ? fiche.protections.includes(plaque.armure) : true;
}

/** La famille d'une tourelle ou d'une arme de Marine (celle de ses munitions) ; null : cet objet ne tire pas. */
function familleArme(objet: string): string | null {
  const c = jeu.catalogue!;
  const tourelle = lireTourelle(c, objet);
  if (tourelle) return tourelle.famille.id;
  const arme = /^arme_([a-z]+)_\d+$/.exec(objet)?.[1];
  return arme && c.flottes.tourelles.famille.some((f) => f.id === arme) ? arme : null;
}

/** D1746 : les familles de tourelles que ce châssis accepte, en mots ; vide s'il les prend toutes. */
export function tourellesAcceptees(v: Vaisseau): string {
  const noms: Record<string, string> = textes.jeu.armes.familles;
  return (ficheVaisseau(v.modele)?.tourelles ?? []).map((f) => noms[f] ?? f).join(', ');
}

/** D1746 : pourquoi cet objet de la soute ne se monte pas sur ce véhicule ; null : il se monte, ou il n'y a rien à dire. */
export function refusMontage(v: Vaisseau, objet: string): string | null {
  const t = textes.jeu.vehicule;
  if (ficheEquipement(objet)) return v.equipements.includes(objet) ? t.deja_monte : null;
  const unite = !!ficheVaisseau(v.modele)?.unite;
  const va = jeu.catalogue!.flottes.equipement.filter((e) => !!e.unite === unite && e.accepte.includes(objet));
  if (va.length === 0 || fiche(objet)?.liquide || rangementDe(v, objet) !== null) return null;
  if (!chassisPorte(v, objet)) {
    const liste = tourellesAcceptees(v);
    return lireTourelle(jeu.catalogue!, objet) && liste ? `${t.chassis_refuse} ${t.tourelles_possibles} : ${liste}.` : t.chassis_refuse;
  }
  const monte = va.find((e) => v.equipements.includes(e.id));
  if (!monte) return remplir(t.il_faut, { nom: nomObjet(va[0].id) });
  return remplir(t.plein, { nom: nomObjet(monte.id), porte: poids(contenuKg(v, monte.id)), max: poids(stockageKg(v, monte.id)) });
}

/** D1746 : les munitions que tirent les armes de ce véhicule, ce qu'il en faut par combat et ce qu'il y en a à bord. Une
 *  flotte équilibrée (ou d'un seul véhicule) les met en commun ; sinon, chacun a les siennes (D1425). */
export function munitionsABord(flotte: Flotte, rang: number): { objet: string; kg: number; a: number }[] {
  const r = jeu.catalogue!.flottes;
  const besoins = (v: Vaisseau) => {
    const kg = new Map<string, number>();
    for (const e of v.equipements) {
      for (const [objet, q] of Object.entries(v.contenus[e] ?? {})) {
        const famille = familleArme(objet);
        if (!famille) continue;
        const parArme = objet.startsWith('arme_') ? r.unites.munitions_kg : r.tourelles.munitions_kg;
        kg.set(`munitions_${famille}`, (kg.get(`munitions_${famille}`) ?? 0) + parArme * (q ?? 0));
      }
    }
    return kg;
  };
  const v = flotte.vaisseaux[rang];
  if (!v) return [];
  const commune = flotte.repartir || flotte.vaisseaux.length < 2;
  const stock = commune ? flotte.soute : (v.soute ?? {});
  const tous = (commune ? flotte.vaisseaux : [v]).map(besoins);
  return [...besoins(v).keys()].map((objet) => ({
    objet,
    kg: tous.reduce((s, b) => s + (b.get(objet) ?? 0), 0),
    a: stock[objet] ?? 0,
  }));
}

/** D973 : l'armure du véhicule (la plaque la plus lourde posée, sinon celle de son type) et les points de ses plaques. */
export function armureVehicule(v: Vaisseau): { armure: string; points: number } {
  const ordre = ['sans_armure', 'legere', 'moyenne', 'lourde', 'fortifiee', 'heros'];
  let armure: string | null = null;
  let points = 0;
  for (const e of v.equipements) {
    for (const [objet, q] of Object.entries(v.contenus[e] ?? {})) {
      const p = jeu.catalogue!.flottes.plaque.find((x) => x.id === objet);
      if (!p) continue;
      points += p.points * (q ?? 0);
      if (armure === null || ordre.indexOf(p.armure) > ordre.indexOf(armure)) armure = p.armure;
    }
  }
  return { armure: armure ?? ficheVaisseau(v.modele)?.armure ?? 'moyenne', points };
}

/** Pourquoi la flotte ne peut pas partir (la même règle que dans le moteur) ; null : elle peut. */
export function refusDepart(flotte: Flotte): string | null {
  for (const v of flotte.vaisseaux) {
    if (manquants(v).length > 0) return 'vehicule_incomplet';
    const c = caracteristiques(v);
    if (c.mwFourni + 1e-9 < c.mw) return 'energie_insuffisante';
    if (c.cpuFourni < c.cpu) return 'cpu_insuffisant';
  }
  const { masse, portance } = masseFlotte(flotte);
  if (masse > portance + 1e-6) return 'trop_lourd';
  // D1129 : à sec, elle ne part pas.
  return moteurs(flotte).length > 0 && aSec(flotte) ? 'a_sec' : null;
}

/** D2035 : un de ses véhicules ne marche plus (moteur, énergie ou pilote manquant) : loin de la base, elle se remorque. */
export function enPanne(flotte: Flotte): boolean {
  return ['vehicule_incomplet', 'energie_insuffisante', 'cpu_insuffisant'].includes(refusDepart(flotte) ?? '');
}

/** D2035 (Preda) : un Moteur A8 ou M4 n'est pas une pièce à part : il se range dans le Propulseur ou le Moteur. */
export const moteurDe = (v: Vaisseau, equipement: string): string | null => {
  const f = ficheEquipement(equipement);
  return f?.propulsion && !f.unite && contenuKg(v, equipement) === 0 ? f.accepte[0] : null;
};
/** Ce qui manque à un véhicule, par son nom ; un moteur dit où il se range. */
export function nomManque(id: string): string {
  const ou = jeu.catalogue!.flottes.equipement.find((e) => e.propulsion && e.accepte.includes(id));
  return ou ? remplir(textes.jeu.vehicule.dans_le, { nom: nomObjet(id), ou: nomObjet(ou.id) }) : nomObjet(id);
}

/** D332 : les véhicules de la flotte qui portent une cuve, et combien sont pleines (une cuve pleine = un largage). */
export function cuves(flotte: Flotte): { cuves: number; pleines: number } {
  const eau = jeu.catalogue!.dangers.tempete_solaire?.eau;
  if (!eau) return { cuves: 0, pleines: 0 };
  const avec = flotte.vaisseaux.filter((v) => v.equipements.includes(eau.cuve));
  const pleines = avec.filter((v) => contenuKg(v, eau.cuve) + poidsKg(eau.objet) > stockageKg(v, eau.cuve) - 1e-6).length;
  return { cuves: avec.length, pleines };
}

/** D332 : à portée de largage du feu (rayon `rayon`) : en vol au-dessus de lui, au sol arrêtée à son bord. */
export function aPorteeDuFeu(flotte: Flotte, centre: Point, rayon: number): boolean {
  const eau = jeu.catalogue!.dangers.tempete_solaire?.eau;
  const portee = vole(flotte) ? rayon : rayon + (eau?.portee_u ?? 0);
  return !flotte.trajet && Math.hypot(flotte.position[0] - centre[0], flotte.position[1] - centre[1]) <= portee + 1e-6;
}

/** Les chiffres d'un véhicule : la somme de ses équipements, et sa soute pour un niveau (D545). */
export function caracteristiques(v: Vaisseau) {
  const modele = ficheVaisseau(v.modele);
  const total = {
    niveau: niveauDe(v, 'soute'),
    puissance: 0,
    // D975, D1108 : le blindage du châssis et ses points de défense.
    blindage: (modele?.blindage ?? 0) + (modele?.defense_points ?? 0) * jeu.catalogue!.flottes.combat.blindage_point_chassis,
    vitesse: 0,
    mw: 0,
    mwFourni: 0,
    cpu: 0,
    cpuFourni: 0,
    capacite: 0,
  };
  for (const e of v.equipements.map(ficheEquipement)) {
    if (!e) continue;
    total.niveau += niveauDe(v, e.id);
    total.blindage += e.blindage;
    total.mw += e.mw;
    total.cpu += e.cpu;
  }
  // D840 : la vitesse est celle du type, sur terre ou dans les airs.
  const nef = ficheVaisseau(v.modele);
  const domaine = domaineVaisseau(v);
  total.vitesse = !nef || !domaine ? 0 : nef.unite ? (deplacementUnite(v)?.vitesse_kmh ?? 0) : domaine === 'air' ? nef.vitesse_air_kmh : nef.vitesse_terre_kmh;
  // Ce que fournissent les objets rangés dans les équipements (D546).
  const a = apports(v);
  total.puissance = a.puissance;
  total.mwFourni = a.mw;
  total.cpuFourni = a.cpu;
  // La soute compte : elle est toujours là.
  const requis = jeu.catalogue!.flottes.equipement.filter((e) => e.requis).length + 2;
  total.capacite = ((requis - manquants(v).length) / requis) * 100;
  return total;
}

/** Vrai si ces véhicules peuvent former une même flotte : la même règle que dans le moteur (D840 : ceux qui ne
 * volent pas comptent comme terrestres). */
export function melangePossible(vaisseaux: Vaisseau[]): boolean {
  const terrestres = vaisseaux.filter((v) => !voleSeul(v)).length;
  const places = vaisseaux.filter(voleSeul).reduce((n, v) => n + (ficheVaisseau(v.modele)?.transporte ?? 0), 0);
  return terrestres === vaisseaux.length || terrestres <= places;
}

/** Le nom d'un endroit de la carte : notre base, la mission en cours, une ville ou des coordonnées. */
export function nomLieu(vue: VueBase, point: Point): string {
  if (surPlace(point, vue.base)) return jeu.nom;
  const missions: Record<string, { titre: string }> = textes.jeu.missions;
  const mission = // D1364 : le lieu choisi pour cette base.
    vue.missions.find((m) => m.id === vue.etat.mission);
  // D1588 : la dose de toxine porte le nom de son nid, pas du laboratoire où elle se charge.
  if (mission && surPlace(point, mission.toxine ? mission.livraison : mission.retrait)) return missions[mission.id].titre;
  const ville = Object.values(jeu.catalogue!.carte.villes).find((p) => surPlace(point, p!));
  return nomPoint(ville ?? point);
}

/** La distance à parcourir sur le terrain, en km. */
export function kilometres(trajet: Trajet): number {
  let total = 0;
  for (let i = 1; i < trajet.points.length; i++) {
    const [a, b] = [trajet.points[i - 1], trajet.points[i]];
    total += Math.hypot(b[0] - a[0], b[1] - a[1]);
  }
  return total * jeu.catalogue!.flottes.regles.km_par_u;
}

/** Ceux qui roulent ou volent : les autres voyagent en soute (comme le moteur). D1151 : une unité (Prédaciens) marche,
 *  sans carburant. */
export function moteurs(flotte: Flotte): Vaisseau[] {
  const air = flotte.vaisseaux.some(voleSeul);
  return flotte.vaisseaux.filter((v) => (!air || voleSeul(v)) && !ficheVaisseau(v.modele)?.unite);
}

/** Le niveau d'un véhicule : la somme de ceux de ses équipements, soute comprise (D546). */
export function niveauVehicule(v: Vaisseau): number {
  return v.equipements.reduce((s, id) => s + niveauDe(v, id), 0) + Math.max(1, niveauDe(v, 'soute'));
}

/** D1425 : le carburant dont la flotte dispose : tout si elle est équilibrée ; sinon, elle s'arrête avec le premier à sec. */
export function carburantABord(flotte: Flotte, objet: string): number {
  const tout = flotte.soute[objet] ?? 0;
  const roulent = moteurs(flotte);
  if (flotte.repartir || roulent.length === 0) return tout;
  return Math.min(tout, Math.min(...roulent.map((v) => v.soute?.[objet] ?? 0)) * roulent.length);
}

/** Le carburant que la flotte peut brûler (D671) : le plus puissant de sa soute que tous ses
 * véhicules acceptent, selon leur niveau. */
export function carburantUtilisable(flotte: Flotte) {
  const roulent = moteurs(flotte);
  if (roulent.length === 0) return null;
  const niveau = Math.min(...roulent.map(niveauVehicule));
  const possibles = jeu.catalogue!.flottes.vitesse.carburant.filter(
    (c) => c.niveau_min <= niveau && carburantABord(flotte, c.objet) > 1e-9,
  );
  return possibles.sort((a, b) => a.kg_km - b.kg_km)[0] ?? null;
}

/** Le premier carburant qu'aucun véhicule de la flotte n'accepte pas encore (pour l'expliquer). */
export function carburantTropFort(flotte: Flotte) {
  const roulent = moteurs(flotte);
  if (roulent.length === 0) return null;
  const niveau = Math.min(...roulent.map(niveauVehicule));
  return jeu.catalogue!.flottes.vitesse.carburant.find((c) => c.niveau_min > niveau && (flotte.soute[c.objet] ?? 0) > 0) ?? null;
}

/** D976 : vrai si la flotte est à sec (après la prise en main, sans carburant au Réservoir) ; D1129 : elle ne bouge plus.
 * D1428 : jamais une flotte de Marines seuls, qui marchent sans carburant. */
export function aSec(flotte: Flotte): boolean {
  return moteurs(flotte).length > 0 && (jeu.vue?.etat.tutoriel ?? TUTO.LIBRE) >= TUTO.LIBRE && carburantUtilisable(flotte) === null;
}

/** D1431 : les positions des unités (des Marines) qui marchent : aucune dans une flotte qui vole. */
export function marcheurs(flotte: Flotte): number[] {
  if (flotte.vaisseaux.some(voleSeul)) return [];
  return flotte.vaisseaux.flatMap((v, i) => (ficheVaisseau(v.modele)?.unite ? [i] : []));
}

/** D1433 : tout ce qui nourrit une unité dans une soute : les km de chaque ration, la moins nourrissante d'abord (comme
 * `rations::ReglesRepas::aliments`). */
function rationsDe(soute: Partial<Record<string, number>>): number[] {
  const r = jeu.catalogue!.flottes.unites.repas;
  return [{ objet: r.objet, km: r.km }, ...r.plats].flatMap((p) => Array.from({ length: Math.min(5000, Math.floor((soute[p.objet] ?? 0) + 1e-6)) }, () => p.km));
}

/** D1431 : l'allure de chaque unité qui marche si la flotte partait maintenant (1 : nourrie, pleine vitesse), par position.
 * Comme le moteur (`rations::allures`). */
export function allures(flotte: Flotte): Map<number, number> {
  const r = jeu.catalogue!.flottes.unites.repas;
  const commune = flotte.repartir || flotte.vaisseaux.length < 2;
  let reste = rationsDe(flotte.soute).length;
  return new Map(
    marcheurs(flotte).map((i) => {
      const v = flotte.vaisseaux[i];
      let nourrie = (v.repas?.reste_km ?? 0) > 1e-6;
      if (!nourrie && (commune ? reste : Math.min(reste, rationsDe(v.soute ?? {}).length)) >= 1) {
        nourrie = true;
        reste -= 1;
      }
      const epuisee = 100 - v.degats_pct <= r.etat_min_pct + 1e-6;
      return [i, nourrie ? 1 : (epuisee ? r.allure_epuise_pct : r.allure_sans_pct) / 100];
    }),
  );
}

/** D1431 : l'état moyen (en %) des unités de l'État d'une structure : leurs blessures au dernier combat, soignées depuis. */
export function etatEscouades(blesses: Blessures | undefined, instant: number): number {
  if (!blesses) return 100;
  const h = Math.max(0, instant - blesses.le) / 3600;
  return 100 - Math.max(0, blesses.degats_pct - jeu.catalogue!.flottes.unites.repas.soin_pct_h * h);
}

/** D1431 : les rations de la flotte et ce qu'elles lui font marcher à pleine vitesse, en km : jusqu'à la première unité
 * qui n'en a plus. */
export function porteeRations(flotte: Flotte): { n: number; km: number } {
  const rations = rationsDe(flotte.soute);
  const n = rations.length;
  const qui = marcheurs(flotte).map((i) => flotte.vaisseaux[i]);
  if (qui.length === 0) return { n, km: 0 };
  const entamees = qui.map((v) => v.repas?.reste_km ?? 0);
  if (!flotte.repartir && flotte.vaisseaux.length > 1) {
    return { n, km: Math.min(...qui.map((v, i) => entamees[i] + rationsDe(v.soute ?? {}).reduce((s, km) => s + km, 0))) };
  }
  // Chacune en prend une quand la sienne est finie : la première à qui il en manque ralentit la flotte.
  for (const km of rations.slice(0, 1000)) entamees[entamees.indexOf(Math.min(...entamees))] += km;
  return { n, km: Math.min(...entamees) };
}

/** D1152 : la vitesse de route de chacun de ceux qui roulent ou volent (km/h, par position dans la flotte), selon ce
 * qu'il porte (D1424), ou, en mode équilibré, le tout réparti pour que le plus lent aille le plus vite possible
 * (`repartir`, d'abord dans les véhicules portés en soute). Comme le moteur (`vitesse_route_kmh`). */
export function vitessesRoute(flotte: Flotte): Map<number, number> {
  // D1438 : surchargée, elle perd en plus un pour cent de vitesse par point d'état perdu, jusqu'à un plancher.
  const reste = Math.max(100 - surchargePct(flotte), jeu.catalogue!.flottes.vitesse.surcharge_plancher_pct) / 100;
  return new Map([...vitessesSansSurcharge(flotte)].map(([i, v]) => [i, v * reste]));
}

function vitessesSansSurcharge(flotte: Flotte): Map<number, number> {
  const r = jeu.catalogue!.flottes.vitesse;
  const plancher = r.plancher_pct / 100;
  const k = r.charge_pct / 100;
  const air = flotte.vaisseaux.some(voleSeul);
  const roulent = flotte.vaisseaux.map((v, i) => [v, i] as const).filter(([v]) => !air || voleSeul(v));
  // D1431 : une unité va selon ses rations, pas selon ses dégâts.
  const pas = allures(flotte);
  const fiches = roulent.map(([v, i]) => ({
    i,
    base: caracteristiques(v).vitesse * (pas.get(i) ?? 1),
    etat: ficheVaisseau(v.modele)?.unite ? 1 : 1 - (Math.min(100, Math.max(0, v.degats_pct)) / 100) * (1 - plancher),
    soute: souteVehicule(v),
  }));
  const vitesse = (f: (typeof fiches)[number], charge: number) => f.base * Math.max(plancher, f.etat * (1 - Math.min(1, Math.max(0, charge)) * k));
  const fret = Math.max(0, soute(flotte));
  const max = souteMax(flotte);
  const sortie = new Map<number, number>();
  if (!flotte.repartir || k <= 0) {
    const frets = fretsVehicules(flotte);
    for (const f of fiches) sortie.set(f.i, vitesse(f, f.soute > 0 ? frets[f.i] / f.soute : frets[f.i] > 0 ? 1 : 0));
    return sortie;
  }
  const reste = Math.max(0, fret - Math.max(0, max - fiches.reduce((t, f) => t + f.soute, 0)));
  const peut = (f: (typeof fiches)[number], cible: number): number | null => {
    if (cible <= f.base * plancher + 1e-12) return f.soute;
    if (cible > f.base * f.etat + 1e-12) return null;
    return Math.min(1, Math.max(0, (1 - cible / (f.base * f.etat)) / k)) * f.soute;
  };
  const possible = (cible: number) => {
    let t = 0;
    for (const f of fiches) {
      const x = peut(f, cible);
      if (x === null) return false;
      t += x;
    }
    return t + 1e-9 >= reste;
  };
  let bas = 0;
  let haut = Math.min(...fiches.map((f) => f.base * Math.max(plancher, f.etat)));
  if (!possible(haut)) {
    for (let n = 0; n < 60; n++) {
      const m = (bas + haut) / 2;
      if (possible(m)) bas = m;
      else haut = m;
    }
    haut = bas;
  }
  // Chacun prend la charge qui le met à cette vitesse (les plus rapides, pas plus qu'il n'en faut).
  let aPlacer = reste;
  for (const f of fiches) {
    const part = Math.min(aPlacer, peut(f, haut) ?? 0);
    aPlacer -= part;
    sortie.set(f.i, vitesse(f, f.soute > 0 ? part / f.soute : 0));
  }
  return sortie;
}

/** La vitesse de route de la flotte en km/h (D671) : le plus lent, ralenti par ses dégâts et sa charge jusqu'au plancher.
 * D1129 : à sec, elle ne roule plus du tout (la vitesse montrée reste celle du plein). Sans l'équipage. */
export function vitesseRoute(flotte: Flotte): number {
  const v = [...vitessesRoute(flotte).values()];
  return v.length === 0 ? 0 : Math.min(...v);
}

/** D1432 : le véhicule qui freine la flotte (le plus lent, le plus abîmé d'abord), s'il en retarde d'autres. */
export function frein(flotte: Flotte): number | null {
  const vitesses = [...vitessesRoute(flotte)];
  const lente = Math.min(...vitesses.map(([, v]) => v));
  if (!vitesses.some(([, v]) => v > lente + 0.5)) return null;
  const lents = vitesses.filter(([, v]) => v <= lente + 0.05).map(([i]) => i);
  return lents.sort((a, b) => flotte.vaisseaux[b].degats_pct - flotte.vaisseaux[a].degats_pct)[0] ?? null;
}

/** D1432 : le prix de la réparation des véhicules à la base (D604), comme le moteur ; 0 : rien à réparer. */
export function prixReparationFlotte(flotte: Flotte): number {
  const points = flotte.vaisseaux.reduce((s, v) => s + v.degats_pct, 0);
  return Math.ceil(points * jeu.catalogue!.flottes.combat.reparation_tx_par_point - 1e-9);
}

/** Ce que la flotte peut parcourir avec son carburant (D671), en km. */
export function porteeCarburant(flotte: Flotte): number {
  const c = carburantUtilisable(flotte);
  if (!c || c.kg_km <= 0) return 0;
  return carburantABord(flotte, c.objet) / (c.kg_km * moteurs(flotte).length);
}
