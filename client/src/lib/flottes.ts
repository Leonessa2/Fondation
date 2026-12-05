// Les flottes à l'écran (D544) : où elles sont à l'instant même, ce qu'elles portent. Les règles et
// les trajets viennent du moteur ; ici on ne fait que lire un trajet déjà calculé.

import textes from '../textes/fr.json';
import type { Flotte } from '../types/Flotte';
import type { Trajet } from '../types/Trajet';
import type { Vaisseau } from '../types/Vaisseau';
import type { VueBase } from '../types/VueBase';
import { fiche, jeu, nomObjet } from './base.svelte';
import { ecart, nomPoint, type Point } from './carte';
import { remplir } from './format';

export type FlotteFormee = { numero: number; flotte: Flotte };

/** Les flottes formées, avec leur numéro d'emplacement (0 = « Flotte 1 »). */
export function flottesFormees(vue: VueBase): FlotteFormee[] {
  return vue.etat.flottes
    .map((flotte, numero) => ({ numero, flotte }))
    .filter(({ flotte }) => flotte.vaisseaux.length > 0);
}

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
  const part = Math.max(0, Math.min(1, (instant - trajet.depart) / Math.max(1, trajet.arrivee - trajet.depart)));
  const total = longueur(trajet);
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
  return flotte.vaisseaux.length > 0 && flotte.trajet === null && surPlace(flotte.position, lieu);
}

/** La Métropole où la flotte est arrêtée (aucune : elle est ailleurs). */
export function villeDe(flotte: Flotte): string | null {
  return Object.entries(jeu.catalogue!.carte.villes).find(([, point]) => estA(flotte, point!))?.[0] ?? null;
}

export function ficheVaisseau(id: string) {
  return jeu.catalogue!.flottes.vaisseau.find((v) => v.id === id);
}

/** Le niveau d'un emplacement du véhicule : un équipement, ou la soute (D547). */
export function niveauDe(v: Vaisseau, id: string): number {
  return v.niveaux[id] ?? ficheEquipement(id)?.niveau ?? 1;
}

function croissance(niveau: number): number {
  return jeu.catalogue!.flottes.regles.croissance_stockage ** (Math.max(1, niveau) - 1);
}

/** Capacité du stockage d'un équipement, à son niveau. */
export function stockageKg(v: Vaisseau, equipement: string): number {
  return (ficheEquipement(equipement)?.stockage_kg ?? 0) * croissance(niveauDe(v, equipement));
}

/** Capacité de la soute d'un véhicule, à son niveau. */
export function souteVehicule(v: Vaisseau): number {
  return (ficheVaisseau(v.modele)?.soute_kg ?? 0) * croissance(niveauDe(v, 'soute'));
}

/** Prix de l'amélioration au niveau suivant (null : niveau maximal). */
export function coutAmelioration(v: Vaisseau, id: string): number | null {
  const r = jeu.catalogue!.flottes.regles;
  const niveau = Math.max(1, niveauDe(v, id));
  return niveau >= r.niveau_max ? null : Math.round(r.amelioration_tx * r.croissance_cout ** (niveau - 1));
}

/** Ce que la flotte peut porter, en kg. */
export function souteMax(flotte: Flotte): number {
  return flotte.vaisseaux.reduce((total, v) => total + souteVehicule(v), 0);
}

/** Ce qu'elle porte, en kg. */
export function soute(flotte: Flotte): number {
  const objets = Object.entries(flotte.soute).reduce(
    (total, [objet, quantite]) => total + (quantite ?? 0) * (fiche(objet)?.poids_kg ?? 1),
    0,
  );
  return objets + (jeu.catalogue!.missions.mission.find((m) => m.id === flotte.mission)?.poids_kg ?? 0);
}

/** Le nom d'une flotte : celui de ses véhicules (D545), ou « Flotte 2 » tant qu'elle est vide. */
export function nomFlotte(vue: VueBase, numero: number): string {
  const nombres: Record<string, number> = {};
  for (const v of vue.etat.flottes[numero]?.vaisseaux ?? []) nombres[v.modele] = (nombres[v.modele] ?? 0) + 1;
  const noms = Object.entries(nombres).map(([modele, n]) => (n > 1 ? `${n} ${nomObjet(modele)}` : nomObjet(modele)));
  return noms.join(' + ') || remplir(textes.jeu.flotte.titre, { n: numero + 1 });
}

export function ficheEquipement(id: string) {
  return jeu.catalogue!.flottes.equipement.find((e) => e.id === id);
}

/** Les équipements sans lesquels ce véhicule ne part pas, et qu'il n'a pas. */
export function manquants(v: Vaisseau): string[] {
  return jeu.catalogue!.flottes.equipement.filter((e) => e.requis && !v.equipements.includes(e.id)).map((e) => e.id);
}

function poidsKg(objet: string): number {
  return fiche(objet)?.poids_kg ?? 0;
}

/** Poids de ce que contient un équipement (D546). */
export function contenuKg(v: Vaisseau, equipement: string): number {
  return Object.entries(v.contenus[equipement] ?? {}).reduce((t, [o, q]) => t + (q ?? 0) * poidsKg(o), 0);
}

/** Ce que fournit le contenu d'un équipement (ou de tous). */
export function apports(v: Vaisseau, equipement?: string) {
  const total = { cpu: 0, mw: 0, portance: 0, puissance: 0 };
  for (const e of v.equipements) {
    if (equipement !== undefined && e !== equipement) continue;
    for (const [objet, q] of Object.entries(v.contenus[e] ?? {})) {
      const a = jeu.catalogue!.flottes.apport.find((x) => x.objet === objet);
      if (!a) continue;
      total.cpu += a.cpu * (q ?? 0);
      total.mw += a.mw * (q ?? 0);
      total.portance += a.portance_kg * (q ?? 0);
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

/** Masse de la flotte (soute comprise) et ce que ses turbines soulèvent. */
export function masseFlotte(flotte: Flotte): { masse: number; portance: number } {
  return {
    masse: flotte.vaisseaux.reduce((t, v) => t + masseVehicule(v), 0) + soute(flotte),
    portance: flotte.vaisseaux.reduce((t, v) => t + apports(v).portance, 0),
  };
}

/** L'équipement monté où cet objet irait (aucun : il ne s'y range pas, ou plus de place). */
export function rangementDe(v: Vaisseau, objet: string): string | null {
  for (const e of v.equipements) {
    const f = ficheEquipement(e);
    if (f?.accepte.includes(objet) && contenuKg(v, e) + poidsKg(objet) <= stockageKg(v, e) + 1e-9) return e;
  }
  return null;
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
  return masse > portance + 1e-6 ? 'trop_lourd' : null;
}

/** Les chiffres d'un véhicule : la somme de ses équipements, et sa soute pour un niveau (D545). */
export function caracteristiques(v: Vaisseau) {
  const modele = ficheVaisseau(v.modele);
  const total = {
    niveau: niveauDe(v, 'soute'),
    puissance: 0,
    blindage: modele?.blindage ?? 0,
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
    total.vitesse += e.vitesse_kmh;
    total.mw += e.mw;
    total.cpu += e.cpu;
  }
  // Ce que fournissent les objets rangés dans les équipements (D546).
  const a = apports(v);
  total.puissance = a.puissance;
  total.mwFourni = a.mw;
  total.cpuFourni = a.cpu;
  // La soute compte : elle est toujours là.
  const requis = jeu.catalogue!.flottes.equipement.filter((e) => e.requis).length + 1;
  total.capacite = ((requis - manquants(v).length) / requis) * 100;
  return total;
}

/** Vrai si ces modèles peuvent former une même flotte : la même règle que dans le moteur. */
export function melangePossible(modeles: string[]): boolean {
  const fiches = modeles.map(ficheVaisseau);
  const terrestres = fiches.filter((f) => f?.domaine === 'terre').length;
  return terrestres === modeles.length || terrestres <= fiches.reduce((n, f) => n + (f?.transporte ?? 0), 0);
}

/** Le nom d'un endroit de la carte : notre base, la mission en cours, une ville ou des coordonnées. */
export function nomLieu(vue: VueBase, point: Point): string {
  if (surPlace(point, jeu.catalogue!.carte.base)) return jeu.nom;
  const missions: Record<string, { titre: string }> = textes.jeu.missions;
  const mission = jeu.catalogue!.missions.mission.find((m) => m.id === vue.etat.mission);
  if (mission && surPlace(point, mission.retrait)) return missions[mission.id].titre;
  const ville = Object.values(jeu.catalogue!.carte.villes).find((p) => surPlace(point, p!));
  const gisement = jeu.catalogue!.carte.gisement.find((g) => surPlace(point, g.point));
  if (!ville && gisement) return remplir(textes.jeu.planete.gisement, { roche: nomObjet(gisement.roche) });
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
