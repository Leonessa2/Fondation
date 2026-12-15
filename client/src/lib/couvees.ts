// D902, D903 : les bâtiments d'une couvée de l'Essaim, comme ceux d'une base (même calcul que le moteur,
// crates/moteur/src/couvees.rs) : la Couveuse et ses reines, l'Essaimoir, la Frontière.
import { jeu } from './base.svelte';
import type { VueBase } from '../types/VueBase';

/** Une reine de la Couveuse. */
export type ReineCouvee = { place: number; nee_le: number; generation: number; larves_h: number };

const regles = () => jeu.catalogue!.front.couvee;
const auNiveau = (base: number, parNiveau: number, niveau: number) => base + parNiveau * Math.max(0, Math.max(1, niveau) - 1);

/**
 * D934 (Jonathan, Q-K132 : « Couvée N° court ») : le numéro montré d'une couvée. Les ruches de la carte gardent le leur
 * (rang + 1) ; celles nées d'un nid ou d'une invasion (rangs au-delà du million) suivent, dans l'ordre de naissance.
 */
export function numeroCouvee(ruche: number, vue: VueBase): number {
  const carte = jeu.catalogue!.carte.ruches.length;
  if (ruche < carte) return ruche + 1;
  const nees = Object.entries(vue.etat.couvees ?? {})
    .map(([r, c]) => ({ r: Number(r), nee: c?.nee_le ?? 0, point: c?.point }))
    .filter((c) => c.r >= carte && c.point)
    .sort((a, b) => a.nee - b.nee || a.r - b.r);
  const rang = nees.findIndex((c) => c.r === ruche);
  return carte + 1 + (rang < 0 ? nees.length : rang);
}

/** Quand la couvée est née (heure du jeu), comme niveauRuche. */
export function naissanceRuche(ruche: number, vue: VueBase): number {
  const r = jeu.catalogue!.flottes.combat;
  const n = Math.max(1, r.niveaux);
  const palier = Math.max(1, r.palier_s);
  const partagee = vue.etat.couvees?.[ruche];
  const detruite = vue.etat.ruches_detruites?.[ruche];
  return partagee ? partagee.nee_le : detruite !== undefined ? detruite + r.repousse_s : vue.etat.couvees_depuis - (ruche % n) * palier;
}

function niveauDepuis(nee: number, instant: number): number {
  const r = jeu.catalogue!.flottes.combat;
  return Math.min(Math.max(1, r.niveaux), 1 + Math.floor(Math.max(0, instant - nee) / Math.max(1, r.palier_s)));
}

/** D939 : où en est la horde d'une Couveuse (0 à 1) ; inactive (`pause`), elle pond au ralenti (moteur :
 *  `couvees::avancement_horde`). */
export function avancementHorde(c: { detruite: boolean; depuis?: number; pause?: number; plein_s: number }, instant: number): number {
  if (c.detruite || c.depuis === undefined) return 0;
  const actif = Math.min(c.pause ?? instant, instant) - c.depuis;
  const lent = c.pause === undefined ? 0 : Math.max(0, instant - c.pause) * regles().rythme_inactive;
  return Math.min(1, Math.max(0, (actif + lent) / Math.max(1, c.plein_s)));
}

export const placesReines = (niveau: number) => auNiveau(regles().reines_base, regles().reines_par_niveau, niveau);
export const hordesMax = (niveau: number) => regles().hordes_base + Math.floor(Math.max(0, Math.max(1, niveau) - 1) / Math.max(1, regles().hordes_tous_les));
export const capacite = (niveau: number) => auNiveau(regles().unites_base, regles().unites_par_niveau, niveau);
export const aiguillons = (niveau: number) => auNiveau(regles().aiguillons_base, regles().aiguillons_par_niveau, niveau);
export const sporuleurs = (niveau: number) => auNiveau(regles().sporuleurs_base, regles().sporuleurs_par_niveau, niveau);

/** D1109 : les tourelles de la Frontière de la couvée n° `ruche` à ce niveau, Aiguillons puis Sporuleurs : leur genre et
 *  leur objet de tourelle (moteur : `couvees::tourelles`). */
export function tourellesCouvee(ruche: number, niveau: number): { genre: 'aiguillon' | 'sporuleur'; objet: string }[] {
  const r = regles().tourelles;
  const generation = niveau >= r.generation_ii_niveau ? 2 : 1;
  const liste: { genre: 'aiguillon' | 'sporuleur'; objet: string }[] = [];
  for (const [genre, contre, n] of [['aiguillon', 'sol', aiguillons(niveau)], ['sporuleur', 'air', sporuleurs(niveau)]] as const) {
    const familles = r.familles.filter((f) => jeu.catalogue!.flottes.tourelles.famille.some((t) => t.id === f && t.contre.includes(contre)));
    if (!familles.length) continue;
    for (let k = 0; k < n; k++) liste.push({ genre, objet: `tourelle_${familles[(ruche + k) % familles.length]}_${contre}_${generation}` });
  }
  return liste;
}

/** Les reines d'une couvée née à `nee`, à cet instant : une par place ouverte, la plus ancienne en premier. */
export function reines(nee: number, instant: number): ReineCouvee[] {
  const r = regles();
  const palier = Math.max(1, jeu.catalogue!.flottes.combat.palier_s);
  const derniere = Math.max(1, r.larves_h.length);
  return Array.from({ length: placesReines(niveauDepuis(nee, instant)) }, (_, place) => {
    const ouverte = place < r.reines_base ? 1 : 1 + Math.ceil((place + 1 - r.reines_base) / Math.max(1, r.reines_par_niveau));
    const nee_le = nee + palier * (ouverte - 1);
    const generation = Math.min(derniere, 1 + Math.floor(Math.max(0, instant - nee_le) / Math.max(1, r.generation_s)));
    return { place, nee_le, generation, larves_h: r.larves_h[generation - 1] ?? 0 };
  });
}

/** Le temps de faire une horde complète de l'Essaimoir, au rythme du Bassin génétique (secondes réelles). */
export function remplissage(nee: number, sante: number, instant: number): number {
  const rythme = Math.max(0.01, production(nee, sante, instant).unites_h);
  return Math.round((capacite(niveauDepuis(nee, instant)) / rythme) * 3600);
}

/** I, II, III… pour une génération. */
export const romain = (n: number) => ['I', 'II', 'III', 'IV', 'V', 'VI', 'VII', 'VIII'][n - 1] ?? String(n);

// --- D903 : pas de Cœur ; la couvée est faite de ses bâtiments, chacun avec sa barre de fonctionnement et de dégâts. ---

/** Les bâtiments d'une couvée, dans l'ordre de sa page. */
export const BATIMENTS_COUVEE = ['extracteur', 'couveuse', 'bassin', 'essaimoir', 'frontiere'] as const;
export type IdBatimentCouvee = (typeof BATIMENTS_COUVEE)[number];
export type BatimentCouvee = { id: IdBatimentCouvee; fonctionnement_pct: number; degats_pct: number };

/** Les dégâts de chaque bâtiment, la couvée ayant encore `sante` (0 à 1) : répartis selon leurs poids, 100 % au plus. */
export function degats(sante: number): Record<IdBatimentCouvee, number> {
  const poids = (id: string) => Math.max(0, regles().poids_degats.find(([b]) => b === id)?.[1] ?? 1);
  const n = BATIMENTS_COUVEE.length;
  let reste = Math.min(1, Math.max(0, 1 - sante)) * 100 * n;
  const pleins = new Set<string>();
  for (let i = 0; i < n; i++) {
    const somme = BATIMENTS_COUVEE.filter((b) => !pleins.has(b)).reduce((s, b) => s + poids(b), 0);
    if (somme <= 0) break;
    const k = reste / somme;
    const deborde = BATIMENTS_COUVEE.filter((b) => !pleins.has(b) && k * poids(b) > 100);
    if (deborde.length === 0) break;
    reste -= 100 * deborde.length;
    deborde.forEach((b) => pleins.add(b));
  }
  const somme = BATIMENTS_COUVEE.filter((b) => !pleins.has(b)).reduce((s, b) => s + poids(b), 0);
  const k = somme > 0 ? Math.max(0, reste) / somme : 0;
  return Object.fromEntries(BATIMENTS_COUVEE.map((b) => [b, pleins.has(b) ? 100 : Math.min(100, k * poids(b))])) as Record<IdBatimentCouvee, number>;
}

/** Ce que produit la couvée par heure réelle : larves, biomasse, ce que peut le Bassin génétique, les unités. */
export function production(nee: number, sante: number, instant: number) {
  const r = regles();
  const plus = Math.max(0, niveauDepuis(nee, instant) - 1);
  const d = degats(sante);
  const marche = (id: IdBatimentCouvee) => 1 - d[id] / 100;
  const larves_h = reines(nee, instant).reduce((s, q) => s + q.larves_h, 0) * marche('couveuse');
  const biomasse_h = (r.biomasse_base_h + r.biomasse_par_niveau_h * plus) * marche('extracteur');
  const bassin_h = (r.bassin_base_h + r.bassin_par_niveau_h * plus) * marche('bassin');
  const unites_h = Math.max(0, Math.min(larves_h, biomasse_h / Math.max(0.01, r.biomasse_par_unite), bassin_h));
  return { larves_h, biomasse_h, bassin_h, unites_h, bassin_intact: r.bassin_base_h + r.bassin_par_niveau_h * plus };
}

/** Les barres de chaque bâtiment ; le Bassin génétique fonctionne selon ce qu'il fait de ce qu'il pourrait faire intact. */
export function batiments(nee: number, sante: number, instant: number): BatimentCouvee[] {
  const d = degats(sante);
  const p = production(nee, sante, instant);
  return BATIMENTS_COUVEE.map((id) => ({
    id,
    degats_pct: d[id],
    fonctionnement_pct: id === 'bassin' ? (p.bassin_intact > 0 ? Math.min(100, (p.unites_h / p.bassin_intact) * 100) : 0) : 100 - d[id],
  }));
}

/** Les barres de la couvée : la moyenne du fonctionnement et des dégâts de ses bâtiments. */
export function etatCouvee(nee: number, sante: number, instant: number): { fonctionnement: number; degats: number } {
  const b = batiments(nee, sante, instant);
  const n = Math.max(1, b.length);
  return { fonctionnement: b.reduce((s, x) => s + x.fonctionnement_pct, 0) / n, degats: b.reduce((s, x) => s + x.degats_pct, 0) / n };
}

/** Les tourelles de la Frontière encore debout. */
export const debout = (n: number, sante: number) => Math.round(n * (1 - degats(sante).frontiere / 100));
