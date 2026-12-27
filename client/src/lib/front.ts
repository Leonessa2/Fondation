// Le front de l'Essaim côté client (D848, D861, D862) : l'état des bastions tel que le serveur l'a donné, avancé à
// l'heure du jeu, leur couleur sur la carte, la prime d'une livraison, le coût d'acheminement, les missions de la
// Capitale. Le serveur fait foi ; ici, une estimation qui suit le moteur (front.rs).

import type { EtatBastion } from '../types/EtatBastion';
import { regionBastion, reglesFront } from './batimentsEtat';
import type { FicheBastion } from '../types/FicheBastion';
import type { ReglesFront } from '../types/ReglesFront';
import type { VueBase } from '../types/VueBase';
import { jeu } from './base.svelte';
import { ecart, type Point } from './carte';
import { moteurs } from './flottes';
import { regionDe } from './regions';
import type { Flotte } from '../types/Flotte';
import { JEU_PAR_REEL } from './format';

/** La couleur d'un bastion (maquette, planche 1) : tenu, faible, à sec ; infecté (D862) ; nettoyé, en ruine à
 *  rebâtir ; un repli en réserve. */
export type StatutBastion = 'ok' | 'faible' | 'sec' | 'infecte' | 'ruine' | 'reserve';
export const COULEURS_FRONT: Record<StatutBastion, string> = {
  ok: '#5fe0a0',
  faible: '#ffb547',
  sec: '#ff6b78',
  infecte: '#c06bff',
  ruine: '#6f7d92',
  reserve: '#b7bcc4',
};

/** Les règles du front de la planète du joueur, ses bâtiments de bastion au niveau des chantiers (D891) ; D937 :
 *  celles du bastion `rang`, ses bâtiments au niveau de sa région. */
export function regles(rang?: number): ReglesFront {
  return reglesFront(rang == null ? undefined : regionBastion(rang));
}

/** D1436 : le carburant qu'une flotte garde pour rentrer quand elle livre un bastion (kg ; `front::reserve_retour`). */
export function reserveRetour(flotte: Flotte, rang: number): number {
  return regles(rang).reserve_retour_kg * moteurs(flotte).length;
}

export function bastions(): FicheBastion[] {
  return jeu.catalogue!.carte.bastion ?? [];
}

/** Un bastion pas encore connu du serveur (hors ligne, ou avant le premier passage). */
function neuf(r: ReglesFront, instant: number): EtatBastion {
  const part = r.depart_pct / 100;
  return {
    munitions_kg: r.munitions_kg * part,
    carburant_kg: r.carburant_kg * part,
    plaques: r.plaques * part,
    etat_pct: 100,
    maj_le: instant,
    coupe: false,
    tourelles: r.garnison.emplacements,
  };
}

/** D896 : un bastion actif ou du grand nid n'est en service que proche du grand nid ; les autres sont en réserve. */
export function procheDuNid(fiche: FicheBastion): boolean {
  const [dx, dy] = ecart(fiche.point as Point, jeu.catalogue!.carte.nid as Point);
  return fiche.genre !== 'repli' && Math.hypot(dx, dy) <= regles().hordes.rayon_nid_u;
}

/** En service : un actif ou un bastion du grand nid s'il est proche du grand nid (D896) ; un repli quand l'un des
 *  actifs qu'il couvre s'apprête à tomber (sous chute_pct) ou est tombé (D862). */
export function enService(vue: VueBase, rang: number): boolean {
  const fiche = bastions()[rang];
  if (!fiche) return false;
  if (fiche.genre !== 'repli') return procheDuNid(fiche);
  return fiche.couvre.some((n) => {
    const b = vue.etat.bastions?.[n - 1];
    return b != null && (b.tombe_le != null || b.etat_pct < regles().chute_pct);
  });
}

export function infecte(b: EtatBastion): boolean {
  return b.tombe_le != null && b.nettoye_le == null;
}

/** Il tient (ravitaillé au-dessus du seuil) : il se répare. D1121 : plus de renfort tout ou rien des colons. */
export function tient(b: EtatBastion, rang?: number): { tient: boolean } {
  const r = regles(rang);
  return { tient: !aSec(b) && ravitaillement(b, rang) + 1e-6 >= r.seuil_pct };
}

/** Ce qu'il puise dans son dépôt par heure : munitions, carburant. D1114 : plus de munitions à l'heure, sa garnison
 *  les tire à chaque combat (`munitions_tourelle_kg` par tourelle). D1158 : tout son carburant vient de son dépôt. */
export function puiseH(_b: EtatBastion, rang?: number): [number, number] {
  return [0, regles(rang).carburant_kg_h];
}

/** Ce que la Capitale lui envoie par heure (munitions, carburant), par ses trains d'État de gare en gare (D864, D1155), la
 *  chaîne tenant. Ils arrivent dans le dépôt, d'où il puise. D1114 : les munitions, au plus, et seulement ce qui manque
 *  après un combat. */
export function fourniH(b: EtatBastion, rang?: number): [number, number] {
  const r = regles(rang);
  return b.coupe ? [0, 0] : [r.munitions_kg_h, r.carburant_kg_h];
}

/** D1167 : les robots ouvriers du Chantier d'un bastion (aucun dit : ceux de départ). */
export function robotsBastion(b: EtatBastion): number {
  return b.robots ?? jeu.catalogue!.front.chantier.robots_depart;
}

/** Sa réparation par heure (points d'état) : D1167, seul `tenue_pct_h` (100 % en 24 h), plus ses robots tant qu'il a
 *  des plaques à poser (elles arrivent par les trains). Ce sont les hordes qui l'abîment, par de vrais combats (D1113). */
export function bilanH(b: EtatBastion, rang?: number): number {
  const r = regles(rang);
  if (b.etat_pct >= 100) return 0;
  const robots = b.plaques > 1e-6 || r.plaques_par_pct <= 0 ? robotsBastion(b) * r.chantier.robot_pct_h : 0;
  return r.tenue_pct_h + robots;
}

/** L'état d'un bastion à `instant` : le dernier connu du serveur, avec les livraisons de la base pas encore
 *  comptées, puis l'heure écoulée depuis (pas à pas, comme le moteur). */
export function etatBastion(vue: VueBase, rang: number, instant: number): EtatBastion {
  const r = regles(rang);
  const connu = vue.etat.bastions?.[rang];
  const b: EtatBastion = connu ? { ...connu } : neuf(r, instant);
  for (const l of vue.etat.livraisons_bastions ?? []) {
    if (l.bastion !== rang) continue;
    if (l.nettoyage && infecte(b)) b.nettoye_le = l.arrivee;
    const [pm, pc, pp] = place(b, rang);
    b.munitions_kg += Math.min(pm, l.munitions_kg);
    b.carburant_kg += Math.min(pc, l.carburant_kg);
    b.plaques += Math.min(pp, l.plaques);
  }
  if (b.tombe_le != null || !enService(vue, rang)) return b;
  let t = b.maj_le;
  while (t < instant && b.tombe_le == null) {
    const dt = Math.min(300, instant - t);
    t += dt;
    const h = dt / 3600;
    const [m, c] = puiseH(b, rang);
    // D1115 : la Caserne reforme ses escouades mortes.
    b.munitions_kg = Math.max(0, b.munitions_kg - m * h);
    b.carburant_kg = Math.max(0, b.carburant_kg - c * h);
    // D1167 : seul, tenue_pct_h ; ses robots posent en plus plaques_par_pct plaques par point (comme le moteur).
    b.etat_pct = Math.min(100, b.etat_pct + Math.max(0, Math.min(r.tenue_pct_h * h, 100 - b.etat_pct)));
    const possible = r.plaques_par_pct > 0 ? b.plaques / r.plaques_par_pct : Infinity;
    const gain = Math.max(0, Math.min(robotsBastion(b) * r.chantier.robot_pct_h * h, possible, 100 - b.etat_pct));
    b.plaques = Math.max(0, b.plaques - gain * r.plaques_par_pct);
    b.etat_pct = Math.min(100, b.etat_pct + gain);
    if (b.etat_pct <= 0) {
      b.etat_pct = 0;
      b.tombe_le = t;
      b.munitions_kg = 0;
      b.carburant_kg = 0;
      b.plaques = 0;
      b.tourelles = 0;
    }
  }
  b.maj_le = Math.max(b.maj_le, instant);
  return b;
}

/** Le ravitaillement, en % : la moyenne des munitions et du carburant. */
export function ravitaillement(b: EtatBastion, rang?: number): number {
  const r = regles(rang);
  return 50 * (b.munitions_kg / r.munitions_kg + b.carburant_kg / r.carburant_kg);
}

export function aSec(b: EtatBastion): boolean {
  return b.munitions_kg <= 1e-6 || b.carburant_kg <= 1e-6;
}

/** Dans combien de secondes il sera à sec sans rien recevoir (null : déjà, ou jamais tant que la chaîne tient). */
export function aSecDans(b: EtatBastion, rang?: number): number | null {
  if (b.tombe_le != null || aSec(b)) return null;
  const [m, c] = puiseH(b, rang);
  const h = Math.min(m > 1e-6 ? b.munitions_kg / m : Infinity, c > 1e-6 ? b.carburant_kg / c : Infinity);
  return Number.isFinite(h) ? Math.round(h * 3600) : null;
}

export function statutBastion(vue: VueBase, rang: number, b: EtatBastion): StatutBastion {
  if (infecte(b)) return 'infecte';
  if (b.tombe_le != null) return 'ruine';
  if (!enService(vue, rang)) return 'reserve';
  if (aSec(b)) return 'sec';
  return ravitaillement(b, rang) < regles().seuil_pct || b.etat_pct < regles().chute_pct ? 'faible' : 'ok';
}

/** La place libre du dépôt : munitions, carburant, plaques. Infecté : rien ; nettoyé : des plaques pour le
 *  rebâtir. */
export function place(b: EtatBastion, rang?: number): [number, number, number] {
  const r = regles(rang);
  if (b.tombe_le != null) return [0, 0, b.nettoye_le != null ? Math.max(0, r.reconstruction_plaques - b.plaques) : 0];
  return [Math.max(0, r.munitions_kg - b.munitions_kg), Math.max(0, r.carburant_kg - b.carburant_kg), Math.max(0, r.plaques - b.plaques)];
}

/** Le prix d'une ressource à la Métropole (son achat, sinon ce qu'elle vaut, D1798), comme le moteur. */
export function prix(objet: string): number {
  const articles = jeu.catalogue!.metropole.article.filter((a) => a.objet === objet);
  return articles.find((a) => a.achat != null)?.achat ?? articles.find((a) => a.valeur != null)?.valeur ?? articles.find((a) => a.vente != null)?.vente ?? 0;
}

/** La valeur des ressources d'une livraison, aux prix de la Métropole. */
export function valeur(munitions: number, carburant: number, plaques: number): number {
  return munitions * prix('munitions_normale') + carburant * prix('carburant') + plaques * prix('plaque');
}

/** La prime du Trésor (la moitié de la valeur, D862) et le civisme d'une livraison (moteur, front::prime). */
export function prime(munitions: number, carburant: number, plaques: number): { tx: number; civisme: number } {
  const r = regles();
  const tonnes = (munitions + carburant) / 1000;
  const tx = (valeur(munitions, carburant, plaques) * r.prime_valeur_pct) / 100;
  const civisme = tonnes * r.civisme_par_t + (plaques / 100) * r.civisme_par_100_plaques;
  return { tx: Math.floor(tx + 1e-9), civisme: Math.round(civisme) };
}

/** Le coût d'acheminement d'un dépôt au Superviseur `depuis` jusqu'au bastion (D862) ; D937 : au tarif de la Douane
 *  de ce Superviseur, celle de sa région. */
/** D1173 (Q-K215) : ce que le colon paie de l'acheminement ; la Capitale paie le reste. */
export function partColon(acheminementTx: number, depuis: Point): number {
  const part = Math.min(100, Math.max(0, 100 - reglesFront(regionDe(depuis)).subvention_pct)) / 100;
  return Math.ceil(Math.max(0, acheminementTx) * part - 1e-9);
}

export function acheminement(depuis: Point, bastion: Point, munitions: number, carburant: number, plaques: number): number {
  const plaqueKg = jeu.catalogue!.objets.objet.find((o) => o.id === 'plaque')?.poids_kg ?? 1;
  const tonnes = (munitions + carburant + plaques * plaqueKg) / 1000;
  const ku = Math.hypot(depuis[0] - bastion[0], depuis[1] - bastion[1]) / 1000;
  return Math.max(0, Math.ceil(tonnes * ku * reglesFront(regionDe(depuis)).acheminement_tx_par_t_ku - 1e-9));
}

// D864 : la route d'un lot, comme le moteur (logistique.rs) : la Capitale passe par la Métropole la plus proche du
// bastion ; une Métropole ou un Superviseur relaie au Superviseur le plus proche parmi ceux plus près du bastion, ou
// livre lui-même s'il en est assez près (ou s'il n'y en a plus).

function loin(a: Point, b: Point): number {
  const e = ecart(a, b);
  return Math.hypot(e[0], e[1]);
}

/** La place d'un nœud du réseau : `capitale`, `metropole:ID`, `superviseur:N`. */
export function pointNoeud(id: string): Point | null {
  const carte = jeu.catalogue!.carte;
  if (id === 'capitale') return carte.capitale as Point;
  if (id.startsWith('metropole:')) return (carte.villes as Record<string, Point>)[id.slice('metropole:'.length)] ?? null;
  if (id.startsWith('superviseur:')) return (carte.superviseurs as Point[])[Number(id.slice('superviseur:'.length))] ?? null;
  return null;
}

/** D1155 : la gare qui livre un bastion, celle du Superviseur le plus proche (la Capitale s'il n'y en a pas). */
export function gareDuBastion(bastion: Point): string {
  const sups = jeu.catalogue!.carte.superviseurs as Point[];
  let mieux = -1;
  let d = Infinity;
  sups.forEach((p, rang) => {
    const l = loin(p, bastion);
    if (l < d) {
      d = l;
      mieux = rang;
    }
  });
  return mieux < 0 ? 'capitale' : `superviseur:${mieux}`;
}

/** D961, D1155 : le temps du train d'État entre deux points (s), au moins `plancher`. */
function dureeTrain(a: Point, b: Point, plancher: number): number {
  const c = jeu.catalogue!;
  const t = c.ligues.train;
  const uS = (t.vitesse_kmh * JEU_PAR_REEL) / c.flottes.regles.km_par_u / 3600;
  return Math.max(plancher, uS > 0 ? Math.ceil((loin(a, b) * t.detour) / uS) : 0);
}

/** D1155 : les gares que traverse le train d'État d'un envoi déposé à `depuis` (`capitale`, `superviseur:N`), jusqu'à
 *  celle qui livre le bastion, `depuis` compris : la route des courses (D953), le plus court chemin de tronçons d'au
 *  plus `portee_u`, sans panne. Même calcul que `trains_etat::route_estimee` du moteur. */
export function routeLot(depuis: string, bastion: Point): string[] {
  const vers = gareDuBastion(bastion);
  const pa = pointNoeud(depuis);
  const pb = pointNoeud(vers);
  if (depuis === vers || !pa || !pb) return [depuis];
  const portee = jeu.catalogue!.ligues.lignes.portee_u;
  const noeuds: Array<{ id: string; p: Point }> = [
    { id: depuis, p: pa },
    { id: vers, p: pb },
  ];
  (jeu.catalogue!.carte.superviseurs as Point[]).forEach((p, rang) => {
    const id = `superviseur:${rang}`;
    if (id !== depuis && id !== vers) noeuds.push({ id, p });
  });
  const dist = noeuds.map(() => Infinity);
  const avant = noeuds.map(() => -1);
  const fait = noeuds.map(() => false);
  dist[0] = 0;
  for (;;) {
    let u = -1;
    for (let i = 0; i < noeuds.length; i++) if (!fait[i] && isFinite(dist[i]) && (u < 0 || dist[i] < dist[u])) u = i;
    if (u < 0) return [depuis, vers];
    if (u === 1) break;
    fait[u] = true;
    for (let v = 0; v < noeuds.length; v++) {
      const l = loin(noeuds[u].p, noeuds[v].p);
      if (!fait[v] && l <= portee && dist[u] + l < dist[v]) {
        dist[v] = dist[u] + l;
        avant[v] = u;
      }
    }
  }
  const chemin = [1];
  while (chemin[chemin.length - 1] !== 0) chemin.push(avant[chemin[chemin.length - 1]]);
  return chemin.reverse().map((i) => noeuds[i].id);
}

/** D1155 : le temps qu'il faut à un envoi déposé à `depuis` pour arriver au bastion : son train (chargement compris) de
 *  gare en gare, puis le convoi de la gare du bastion. */
export function dureeLot(depuis: string, bastion: Point): number {
  const l = regles().logistique;
  const route = routeLot(depuis, bastion);
  let total = route.length > 1 ? l.trains.chargement_s : 0;
  for (let i = 1; i < route.length; i++) {
    const a = pointNoeud(route[i - 1]);
    const b = pointNoeud(route[i]);
    total += a && b ? dureeTrain(a, b, l.relais_s) : l.relais_s;
  }
  const gare = pointNoeud(route[route.length - 1]);
  return total + (gare ? dureeTrain(gare, bastion, l.livraison_s) : l.livraison_s);
}

/** Le Superviseur le plus proche d'un point, et son numéro (à partir de 0). */
export function superviseurProche(point: Point): { numero: number; point: Point } | null {
  const sups = jeu.catalogue!.carte.superviseurs as Point[];
  let mieux: { numero: number; point: Point } | null = null;
  let d = Infinity;
  sups.forEach((s, numero) => {
    const e = Math.hypot(s[0] - point[0], s[1] - point[1]);
    if (e < d) {
      d = e;
      mieux = { numero, point: s };
    }
  });
  return mieux;
}

/** Le nom d'un bastion (« Halden »). */
export function nomBastion(rang: number): string {
  return bastions()[rang]?.nom ?? '';
}

/** Une mission de la Capitale (D862) : un bastion en service à ravitailler, ce qu'il lui manque, et la prime
 *  (la moitié de la valeur) si on le remplit. */
export interface MissionFront {
  rang: number;
  nom: string;
  statut: StatutBastion;
  etat: number;
  ravitaillement: number;
  manque: [number, number];
  prime: number;
}

/** Les missions du front affichées à la Capitale : les bastions en service ravitaillés sous mission_pct, les plus
 *  abîmés d'abord. */
export function missions(vue: VueBase, instant: number): MissionFront[] {
  const r = regles();
  const liste: MissionFront[] = [];
  bastions().forEach((fiche, rang) => {
    const b = etatBastion(vue, rang, instant);
    if (b.tombe_le != null || !enService(vue, rang)) return;
    const rav = ravitaillement(b, rang);
    if (rav >= r.mission_pct) return;
    const [pm, pc] = place(b, rang);
    liste.push({
      rang,
      nom: fiche.nom,
      statut: statutBastion(vue, rang, b),
      etat: b.etat_pct,
      ravitaillement: rav,
      manque: [pm, pc],
      prime: prime(pm, pc, 0).tx,
    });
  });
  return liste.sort((a, b) => a.etat - b.etat || a.ravitaillement - b.ravitaillement);
}
