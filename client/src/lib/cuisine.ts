// D1433 : la Cuisine des rations. Le même calcul que `moteur::cuisine`, sans les codes des denrées : le serveur ne les
// envoie jamais. Ce que donne une combinaison vient du carnet du joueur, sinon elle est inconnue.
import { jeu, nomObjet } from './base.svelte';
import { de, remplir } from './format';
import textes from '../textes/fr.json';
import type { EntreeCuisine } from '../types/EntreeCuisine';
import type { EtatCuisine } from '../types/EtatCuisine';
import type { FicheRation } from '../types/FicheRation';
import type { Fonction } from '../types/Fonction';
import type { LigneCuisine } from '../types/LigneCuisine';
import type { MachineCuisine } from '../types/MachineCuisine';
import type { MontageCuisine } from '../types/MontageCuisine';
import type { VueBase } from '../types/VueBase';

const t = textes.jeu.cuisine;
export const VERBES = t.verbes as Record<Fonction, string>;
const VIDE: EtatCuisine = { lignes: [], carnet: [], gouts: 0, livre: {}, lots: {} };

/** Les deux tableaux du carnet : les saveurs, puis les nutriments, trois lignes chacun. */
export const SAVEURS = ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L'];
export const NUTRIMENTS = ['4', '3', '2', '1', '8', '7', '6', '5', '12', '11', '10', '9'];
const RANG = [...SAVEURS, ...NUTRIMENTS];
export const estSaveur = (s: string) => SAVEURS.includes(s);
export const trier = (code: string[]) => [...code].sort((a, b) => RANG.indexOf(a) - RANG.indexOf(b));

export const cat = () => jeu.catalogue!.cuisine;
export const etatCuisine = (vue: VueBase): EtatCuisine => vue.etat.cuisine ?? VIDE;
export const niveauCuisine = (vue: VueBase) => vue.etat.batiments.cuisine?.niveau ?? 0;
export const ligneCuisine = (vue: VueBase, i: number): LigneCuisine => etatCuisine(vue).lignes[i] ?? {};
export const enStock = (vue: VueBase, objet: string) => vue.etat.entrepot[objet] ?? 0;

const machines = new Map<string, MachineCuisine>();
export function machineCuisine(id: string): MachineCuisine {
  if (machines.size === 0) for (const m of cat().machine) machines.set(m.id, m);
  return machines.get(id)!;
}
export const ficheRation = (id: string): FicheRation => cat().ration.find((r) => r.id === id)!;
export const nomMachine = (id: string) => nomObjet(id);
export const possede = (vue: VueBase, m: MachineCuisine) => m.achat === undefined || enStock(vue, m.id) >= 1;

export const lignesCuisine = (niveau: number) => Math.min(cat().regles.lignes_max, 1 + Math.floor(niveau / cat().regles.lignes_niveaux));
export const machinesMax = (niveau: number) => cat().regles.machines_base + Math.floor(niveau / cat().regles.machines_niveaux);
export const entreesMax = (niveau: number) => cat().regles.entrees_base + Math.floor(niveau / cat().regles.entrees_niveaux);
export const machinesPosees = (m: MontageCuisine) => m.entrees.reduce((n, e) => n + e.machines.length, 0);

/** Ce que donne une entrée du plan : son code si le carnet le connaît. */
export type Resultat = {
  cle: string;
  code: string[] | null;
  temps_s: number;
  mw: number;
  eau: number;
  /** L'entrée du dessus qui la prend dans son mixeur. */
  dans: number | null;
  /** Une machine à mixer attend une entrée au-dessous. */
  manque: boolean;
};

export function calculer(vue: VueBase, m: MontageCuisine): Resultat[] {
  const carnet = new Map(etatCuisine(vue).carnet.map((n) => [n.cle, n.code]));
  const sorties: Resultat[] = [];
  for (let i = m.entrees.length - 1; i >= 0; i--) {
    const e = m.entrees[i];
    let { prepa_s: temps_s } = cat().regles;
    let mw = 0;
    let eau = 0;
    let cle = e.objet;
    let manque = false;
    for (const id of e.machines) {
      const x = machineCuisine(id);
      if (x.famille === 'mixer') {
        const dessous = sorties[i + 1];
        if (dessous) {
          dessous.dans = i;
          mw += dessous.mw;
          eau += dessous.eau;
          temps_s = Math.max(temps_s, dessous.temps_s);
          manque ||= dessous.manque;
        } else manque = true;
        cle += `>mixer(${dessous?.cle ?? ''})`;
      } else cle += `>${x.famille}`;
      temps_s += x.temps_s;
      mw += x.mw;
      if (x.famille === 'diluer') eau += 1;
    }
    sorties[i] = { cle, code: carnet.get(cle) ?? null, temps_s, mw, eau, dans: null, manque };
  }
  return sorties;
}

export type Mesures = {
  temps_s: number;
  mw: number;
  pertes: number;
  rations: number;
  eau: number;
  epluchures: number;
  /** MJ par ration. */
  energie: number;
  productivite: number;
  consommation: number;
};

export function mesurer(vue: VueBase, m: MontageCuisine): Mesures {
  const r = cat().regles;
  const fiche = ficheRation(m.ration);
  const servies = calculer(vue, m).filter((x) => x.dans === null);
  const pertes = m.entrees.flatMap((e) => e.machines).reduce((s, id) => s + machineCuisine(id).pertes, 0);
  const rations = Math.max(1, Math.min(r.rations_max, r.rations_precise - Math.ceil(pertes - fiche.ref_pertes - 1e-6)));
  const temps_s = Math.max(0, ...servies.map((x) => x.temps_s)) + r.dressage_s + (m.huile ? r.huile_s : 0);
  const mw = Math.round(servies.reduce((s, x) => s + x.mw, 0) * 10) / 10;
  const kg = Object.values(fiche.fournee).reduce((s, q) => s + (q ?? 0), 0);
  // Les étoiles se comptent sans l'huile : l'énergie d'une ration, comparée à celle de la recette précise.
  const energie = (mw * (temps_s - (m.huile ? r.huile_s : 0))) / rations;
  const k = energie / fiche.ref_energie;
  return {
    temps_s,
    mw,
    pertes,
    rations,
    eau: r.eau_l * servies.reduce((s, x) => s + x.eau, 0),
    epluchures: Math.round(kg * Math.min(r.epluchures_max, pertes * r.epluchures_part)),
    energie,
    productivite: Math.max(1, Math.min(5, rations)),
    consommation: k <= 0.7 ? 5 : k <= 0.9 ? 4 : k <= 1.15 ? 3 : k <= 1.6 ? 2 : 1,
  };
}

export type Comparaison = { signe: string; demande: number; obtenu: number };
export type Plat = {
  voies: Resultat[];
  signes: string[];
  inconnues: number;
  manque: boolean;
  lignes: Comparaison[];
  /** Les denrées de la ration qui ne sont pas sur le plan, et celles qui sont en trop. */
  absentes: string[];
  intruses: string[];
  bonsSignes: boolean;
  conforme: boolean;
};

/** Le plat du plan de travail, d'après le carnet, comparé à la ration visée. */
export function evaluer(vue: VueBase, m: MontageCuisine): Plat {
  const fiche = ficheRation(m.ration);
  const voies = calculer(vue, m);
  const servies = voies.filter((x) => x.dans === null);
  const inconnues = servies.filter((x) => !x.code).length;
  const manque = voies.some((x) => x.manque);
  const signes = trier(servies.flatMap((x) => x.code ?? []));
  const compter = (l: string[], s: string) => l.filter((x) => x === s).length;
  const lignes = trier([...new Set([...fiche.code, ...signes])]).map((signe) => ({
    signe,
    demande: compter(fiche.code, signe),
    obtenu: compter(signes, signe),
  }));
  const posees = new Set(m.entrees.map((e) => e.objet));
  const absentes = Object.keys(fiche.fournee).filter((o) => !posees.has(o));
  const intruses = [...posees].filter((o) => !(o in fiche.fournee));
  const bonsSignes = lignes.every((l) => l.demande === l.obtenu);
  return {
    voies,
    signes,
    inconnues,
    manque,
    lignes,
    absentes,
    intruses,
    bonsSignes,
    conforme: m.entrees.length > 0 && !inconnues && !manque && bonsSignes && !absentes.length && !intruses.length,
  };
}

/** Ce que prend une fournée. */
export function besoins(vue: VueBase, m: MontageCuisine): [string, number][] {
  const r = cat().regles;
  const x = mesurer(vue, m);
  const b = Object.entries(ficheRation(m.ration).fournee).map(([o, q]) => [o, q ?? 0] as [string, number]);
  if (x.eau > 0) b.push([r.eau, x.eau]);
  if (m.huile) b.push([r.huile, x.rations]);
  return b;
}
/** Ce que prend un goût : un de chaque entrée, et un d'eau par passage à Diluer. */
export function echantillon(m: MontageCuisine): [string, number][] {
  const b = new Map<string, number>();
  const prendre = (o: string) => b.set(o, (b.get(o) ?? 0) + 1);
  for (const e of m.entrees) {
    prendre(e.objet);
    for (const id of e.machines) if (machineCuisine(id).famille === 'diluer') prendre(cat().regles.eau);
  }
  return [...b];
}
export const assez = (vue: VueBase, b: [string, number][]) => b.every(([o, q]) => enStock(vue, o) + 1e-6 >= q);
export const fourneesPossibles = (vue: VueBase, b: [string, number][]) =>
  Math.min(cat().regles.fournees_max, ...b.map(([o, q]) => Math.floor((enStock(vue, o) + 1e-6) / q)));

export const memesEntrees = (a: EntreeCuisine[], b: EntreeCuisine[]) =>
  a.length === b.length && a.every((e, i) => e.objet === b[i].objet && e.machines.join() === b[i].machines.join());
export const memeMontage = (a: MontageCuisine, b: MontageCuisine) =>
  a.ration === b.ration && a.huile === b.huile && memesEntrees(a.entrees, b.entrees);

/** Les versions d'une ration au livre, la plus productive d'abord, puis la plus sobre. */
export function versions(vue: VueBase, ration: string) {
  return (etatCuisine(vue).livre[ration] ?? [])
    .map((v) => ({ ...v, x: mesurer(vue, { ration, entrees: v.entrees, huile: false }) }))
    .sort((a, b) => b.x.productivite - a.x.productivite || b.x.consommation - a.x.consommation);
}

/** « fraises>secher » : « Fraises › Sécher ». */
export function texteCle(cle: string): string {
  return cle
    .replace(/[a-z_]+/g, (m) => (VERBES as Record<string, string>)[m] ?? nomObjet(m))
    .replace(/>/g, ' › ')
    .replace(/\(/g, ' (');
}
export const quantites = (b: [string, number][], n = 1) =>
  b.map(([o, q]) => remplir(o === cat().regles.eau ? t.litres : t.quantite, { q: Math.round(q * n).toLocaleString('fr-FR'), nom: de(nomObjet(o).toLowerCase()) })).join(', ');

/** L'objet que produit la ration, avec ou sans huile. */
export const produit = (m: MontageCuisine) => (m.huile ? `${m.ration}_sup` : m.ration);

// --- Le brouillon du plan de travail, gardé dans ce navigateur -------------------------------------
const cleBrouillon = (ligne: number) => `fondation-cuisine-${jeu.nom}-${ligne}`;
export function lireBrouillon(vue: VueBase, ligne: number): MontageCuisine {
  const copie = (m: MontageCuisine): MontageCuisine => ({ ration: m.ration, huile: !!m.huile, entrees: m.entrees.map((e) => ({ objet: e.objet, machines: [...e.machines] })) });
  try {
    const lu = JSON.parse(localStorage.getItem(cleBrouillon(ligne)) ?? 'null') as MontageCuisine | null;
    const connu = (e: EntreeCuisine) => cat().denree.some((d) => d.objet === e.objet) && e.machines.every((id) => !!machineCuisine(id));
    if (lu && cat().ration.some((r) => r.id === lu.ration) && lu.entrees.every(connu)) return copie(lu);
  } catch {
    // Pas de brouillon lisible : on repart de la recette de la ligne.
  }
  const recette = ligneCuisine(vue, ligne).recette;
  return recette ? copie(recette) : { ration: cat().ration[0].id, entrees: [], huile: false };
}
export function garderBrouillon(ligne: number, m: MontageCuisine) {
  try {
    localStorage.setItem(cleBrouillon(ligne), JSON.stringify(m));
  } catch {
    // Stockage refusé par le navigateur : le brouillon dure le temps de la page.
  }
}

// --- La fraîcheur ------------------------------------------------------------------------------------
/** Ce qui périt dans l'heure, et le temps qui reste au lot le plus vieux (en s) ; rien pour ce qui ne périt pas. */
export function fraicheur(vue: VueBase, objet: string): { bientot: number; reste_s: number } | null {
  const lots = etatCuisine(vue).lots[objet] ?? [];
  if (!lots.length) return null;
  const reste = (l: { perit_le: number }) => l.perit_le - vue.maintenant;
  return {
    bientot: lots.filter((l) => reste(l) < 3600).reduce((s, l) => s + l.kg, 0),
    reste_s: Math.max(0, Math.min(...lots.map(reste))),
  };
}
export const perissable = (objet: string) => cat().denree.find((d) => d.objet === objet)?.frais_j !== undefined;
/** Vrai si une ferme de la carte la cultive en ce moment. */
export function ferme(vue: VueBase, objet: string): { nom: string; ouverte: boolean } | null {
  const mines = jeu.catalogue!.capitale.mine.filter((m) => m.article.some((a) => a.objet === objet));
  if (!mines.length) return null;
  const noms = textes.jeu.planete.mines as Record<string, string>;
  return { nom: noms[mines[0].id] ?? mines[0].id, ouverte: mines[0].article.some((a) => a.objet === objet && a.saison === vue.saison) };
}
