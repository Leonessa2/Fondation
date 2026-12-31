// Le combat contre l'Essaim (D603) : la ruche où se trouve une flotte, sa horde, et le replay.
// D1463 : le replay est une scène en 3D (public/combat/cinema.html), ouverte dans un cadre avec le combat calculé par le
// moteur. Un appareil qui ne peut pas la montrer passe de lui-même à l'ancien replay (public/combat/replay.html).

import textes from '../textes/fr.json';
import type { AttaqueStructure } from '../types/AttaqueStructure';
import type { Combat } from '../types/Combat';
import type { Defense } from '../types/Defense';
import type { IssueRaid } from '../types/IssueRaid';
import type { IssueCamp } from '../types/IssueCamp';
import type { IssueInterception } from '../types/IssueInterception';
import type { IssueTrain } from '../types/IssueTrain';
import type { Vague } from '../types/Vague';
import type { Flotte } from '../types/Flotte';
import type { VueBase } from '../types/VueBase';
import { jeu, niveauCouveeStructure, nomObjet, publics } from './base.svelte';
import { niveauAge, niveauDe, niveauMaxCouvee } from './couvees';
import { apports, estA, ficheVaisseau, nomFlotte } from './flottes';
import { dureeJeuReel, nombre, remplir } from './format';
import { betes, campDuJoueur, cibleInterceptee, modeleUnite, nomTrain } from './rapport';
import { titreStructure } from './villes';

/** Le replay ouvert : l'adresse du cadre. */
export const replay = $state<{ adresse: string | null; instant: number | null; defense: Combat | null; subi: boolean; tranchees: 'chantier' | Combat | null }>({
  adresse: null,
  instant: null,
  defense: null,
  subi: false,
  // D2061 : la défense de la colonie dans ses tranchées : son chantier, ou une attaque qui se revoit.
  tranchees: null,
});

/** Où est une couvée : une ruche de la carte, ou une couvée née d'un nid qui a éclos (D683). */
export function lieuRuche(ruche: number, vue: VueBase | null = jeu.vue ?? null): [number, number] | null {
  const p = jeu.catalogue!.carte.ruches[ruche] ?? vue?.etat.couvees?.[ruche]?.point;
  return p ? [p[0], p[1]] : null;
}

/** Toutes les couvées de la planète, avec leur place : les ruches de la carte, puis celles des nids (D683). */
export function toutesRuches(vue: VueBase | null = jeu.vue ?? null): { ruche: number; point: [number, number]; nid: boolean }[] {
  const carte = jeu.catalogue!.carte.ruches.map((p, ruche) => ({ ruche, point: [p[0], p[1]] as [number, number], nid: false }));
  const nids = Object.entries(vue?.etat.couvees ?? {})
    .filter(([, c]) => c.point)
    .map(([r, c]) => ({ ruche: Number(r), point: [c.point![0], c.point![1]] as [number, number], nid: true }));
  return [...carte, ...nids];
}

/** La ruche où la flotte est arrêtée, s'il y en a une. */
export function rucheIci(flotte: Flotte): number | null {
  return toutesRuches().find((r) => estA(flotte, r.point))?.ruche ?? null;
}

/** Ce qui reste de santé à une couvée (D682), entamée par tous les colons de la planète : de 0 à 1. */
export function santeRuche(ruche: number, vue: VueBase | null = jeu.vue ?? null): number {
  return vue?.etat.couvees?.[ruche]?.sante ?? 1;
}

/** Le nombre de véhicules qui combattraient : en état, armés, au sol ou en vol (comme `combat::combattants` du moteur). */
export function combattants(flotte: Flotte): number {
  const attaque = (modele: string) => jeu.catalogue!.flottes.vaisseau.find((f) => f.id === modele)?.attaque_points ?? 0;
  return flotte.vaisseaux.filter(
    (v) =>
      v.degats_pct < 100 &&
      // Une arme rangée dans ses équipements, ou l'arme de bord de son châssis (D975).
      (apports(v).puissance > 0 || (attaque(v.modele) > 0 && v.equipements.some((e) => e === 'veh_combat' || e === 'uni_armement'))),
  ).length;
}

/** Le niveau d'une couvée de l'Essaim à cet instant (D654, D674), comme le moteur : un niveau tous
 * les `palier_s` depuis sa naissance ; détruite, elle renaît jeune à sa repousse. */
export function niveauRuche(ruche: number, vue: VueBase | null = jeu.vue ?? null, instant?: number): number {
  const r = jeu.catalogue!.flottes.combat;
  const n = Math.max(1, r.niveaux);
  if (!vue) return 1;
  const palier = Math.max(1, r.palier_s);
  // D682 : la couvée partagée de la planète, telle que le serveur l'a donnée.
  const partagee = vue.etat.couvees?.[ruche];
  const detruite = vue.etat.ruches_detruites?.[ruche];
  const naissance = partagee
    ? partagee.nee_le
    : detruite !== undefined
      ? detruite + r.repousse_s
      : vue.etat.couvees_depuis - (ruche % n) * palier;
  return niveauAge((instant ?? vue.maintenant) - naissance);
}

/** D892 : dans combien de secondes la couvée prend son prochain niveau (null au dernier). */
export function prochainNiveauRuche(ruche: number, vue: VueBase): number | null {
  const r = jeu.catalogue!.flottes.combat;
  const n = niveauRuche(ruche, vue);
  if (n >= niveauMaxCouvee()) return null;
  const palier = Math.max(1, r.palier_s);
  // Le niveau monte à chaque palier depuis sa naissance : on cherche le prochain, de minute en minute au plus.
  let bas = 0;
  let haut = palier;
  while (haut - bas > 60) {
    const m = Math.floor((bas + haut) / 2);
    if (niveauRuche(ruche, vue, vue.maintenant + m) > n) haut = m;
    else bas = m;
  }
  return haut;
}

/** Le niveau de la couvée au moment d'un combat (les anciens comptes rendus : celui d'aujourd'hui), en somme des niveaux
 * de ses bâtiments (D1151). */
export function niveauCombat(combat: Combat): number {
  return niveauCouveeStructure(combat.niveau || niveauRuche(combat.ruche, jeu.vue ?? null, combat.instant));
}

/** D1151 : le niveau d'une couvée, comme celui d'une base ou d'un bastion : la somme des niveaux de ses bâtiments (5 à 25). */
export function niveauCouvee(ruche: number, vue: VueBase | null = jeu.vue ?? null, instant?: number): number {
  return niveauCouveeStructure(niveauRuche(ruche, vue, instant));
}

/** La horde d'une couvée : genre → nombre (la couvée elle-même comprise). */
export function horde(ruche: number): [string, number][] {
  // D1152 : la horde suit le niveau de l'Essaimoir.
  const n = niveauDe(niveauRuche(ruche), 'essaimoir');
  return jeu
    .catalogue!.flottes.combat.essaim.map((g): [string, number] => [g.genre, n < g.des_niveau ? 0 : g.nombre + g.par_niveau * (n - g.des_niveau)])
    .filter(([, q]) => q > 0);
}

/** Vrai si la ruche est détruite et pas encore repoussée ; sinon null. Le temps qui reste avant qu'elle repousse ;
 *  D1322 : 0 quand elle attend un essaimage (elle ne repousse plus d'elle-même). */
export function repousse(vue: VueBase, ruche: number): number | null {
  const t = vue.etat.ruches_detruites?.[ruche];
  if (t === undefined) return null;
  const fin = t + jeu.catalogue!.flottes.combat.repousse_s;
  if (fin > vue.maintenant) return fin - vue.maintenant;
  return vue.etat.couvees?.[ruche]?.detruite ? 0 : null;
}

/** D1322 : quand une voisine pourra refonder une ruche détruite : « dans … », ou « à tout moment » une fois le délai passé. */
export function quandRepousse(reste: number): string {
  const t = textes.jeu.combat;
  return reste > 0 ? remplir(t.repousse_dans, { duree: dureeJeuReel(reste) }) : t.repousse_essaimage;
}

/** La vague de l'Essaim que le Superviseur a repérée (D607) : seulement dans les dernières heures. */
export function vagueReperee(vue: VueBase): Vague | null {
  const v = vue.etat.vague;
  if (!v) return null;
  const reste = v.arrivee - vue.maintenant;
  // D1588 : le nid qu'il a réveillé lui-même, il sait quand sa horde arrive.
  return reste > 0 && (v.toxine !== undefined || reste <= jeu.catalogue!.flottes.combat.defense.annonce_s) ? v : null;
}

/** Le Superviseur le plus proche d'une ruche : c'est lui qui repère sa vague (D605, D607). */
export function superviseurDe(ruche: number): string {
  const carte = jeu.catalogue!.carte;
  const [x, y] = lieuRuche(ruche) ?? carte.ruches[0];
  let meilleur = 0;
  carte.superviseurs.forEach(([a, b], i) => {
    const [c, d] = carte.superviseurs[meilleur];
    if ((a - x) ** 2 + (b - y) ** 2 < (c - x) ** 2 + (d - y) ** 2) meilleur = i;
  });
  return remplir(textes.jeu.planete.superviseur, { n: meilleur + 1 });
}

/** La horde d'une vague : une part de celle de sa ruche, sans la ruche (comme le moteur, D607). */
export function hordeVague(ruche: number): [string, number][] {
  const part = jeu.catalogue!.flottes.combat.defense.part_horde;
  return horde(ruche)
    .filter(([g]) => g !== 'ruche')
    .map(([g, n]): [string, number] => [g, Math.ceil(n * part - 1e-9)])
    .filter(([, n]) => n > 0);
}

/** La horde d'une vague, en mots. */
export function hordeEnMots(ruche: number, unites?: Array<[string, number]>): string {
  // D896 : la horde lancée par le serveur vient avec ses unités, à la mesure de la base.
  return (unites && unites.length > 0 ? unites : hordeVague(ruche))
    .map(([g, n]) => `${n} ${nomGenre(g, n)}`)
    .join(', ');
}

/** PROVISOIRE (D842) : le replay dessine six unités de l'Essaim, dont trois ailées (D1466, D1499), et ses tourelles (D1430) ;
 *  les autres prennent le dessin le plus proche. */
const DESSIN_REPLAY: Record<string, string> = {
  aiguillon: 'aig',
  sporuleur: 'spo',
  predaciens: 'inf',
  soutien: 'tank',
  garde: 'inf',
  train: 'tank',
  chancre: 'gru',
  vermine: 'gru',
  gru_aile: 'ail',
  cra_aile: 'cral',
  cafard: 'cra',
  cafard_aile: 'cral',
  beh_aile: 'beha',
};

/** D1463 : le véhicule que le replay dessine pour chaque modèle ; sans modèle connu (la flotte d'en face) ou
 *  pour un Destroyer, un blindé. */
const DESSIN_MODELE: Record<string, string> = {
  predaciens: 'inf',
  buggy: 'fox',
  reparateur: 'fox',
  maraudeur: 'ravageur',
  cuirasse: 'ravageur',
  chasseur: 'faucon',
  furtif: 'faucon',
  bombardier: 'frelon',
  eclaireur: 'faucon',
  logistique: 'frelon',
  station_radar: 'frelon',
  station_marchande: 'frelon',
  cargo: 'frelon',
  ravitailleur: 'frelon',
  extracteur: 'frelon',
  porte_vaisseaux: 'valkyrie',
};

/** D2037 : les pillards d'un camp de bandits, sous le dessin le plus proche. */
const DESSIN_BANDITS: Record<string, { type: string; modele?: string }> = {
  pillard: { type: 'inf' },
  technique: { type: 'tank', modele: 'fox' },
  blinde: { type: 'tank', modele: 'ravageur' },
};

/** Les unités pour le replay : les gardes Open Security y sont de l'infanterie. */
function unitesReplay(vue: VueBase, combat: Combat) {
  // D1847 : les flottes d'autres colons en couverture sont hors du bouclier ; elles sont rangées juste avant la base.
  const bat = combat.unites.findIndex((u) => u.camp === 'defenseur' && u.genre === 'bat');
  const premier = bat - (combat.raid?.renforts ?? []).reduce((n, r) => n + r.vaisseaux.length, 0);
  return combat.unites.map((u, i) => {
    const bandit = combat.camp && DESSIN_BANDITS[u.genre];
    if (bandit) return { camp: 'D', ...bandit };
    const type = DESSIN_REPLAY[u.genre] ?? u.genre;
    // D1836 : le modèle gardé par le combat, pour les deux camps ; un combat d'avant ne connaît que ceux du joueur.
    const vehicule = type === 'tank' ? (u.modele ?? modeleUnite(vue, combat, i) ?? '') : '';
    // D1719 : le type d'attaque de son châssis donne à son tir son départ, son trajet et son impact.
    return { camp: u.camp === 'assaillant' ? 'A' : 'D', type, modele: DESSIN_MODELE[vehicule], attaque: ficheVaisseau(vehicule)?.attaque, ...(i >= premier && i < bat ? { dehors: true as const } : {}) };
  });
}

/** D1445 : la base est un seul bloc (ses tourelles et sa structure ne se séparent pas) ; seul son bouclier dôme est à
 *  part, et il encaisse d'abord, comme le compte le moteur. Rend la part de santé de la base et du bouclier au début de
 *  chaque salve. `garde_pct` : ce que la base a vraiment perdu (une vague est plafonnée). */
function baseEtBouclier(combat: Combat, garde_pct: number, arrete_pct: number, pv?: [number, number]) {
  const i = combat.unites.findIndex((u) => u.camp === 'defenseur' && u.genre === 'bat');
  const debut = combat.sante[0]?.[i] ?? 1;
  const perdus = combat.sante.map((s) => Math.min((debut - (s[i] ?? debut)) * 100, garde_pct + arrete_pct));
  const arrondi = (x: number) => Math.round(Math.min(1, Math.max(0, x)) * 1000) / 1000;
  // Un combat d'avant D1445 ne garde pas les PV du bouclier : on ne le montre que s'il est tombé (il a tout donné).
  const [avant, max] = pv ?? (arrete_pct > 0 && garde_pct > 0 ? [arrete_pct, arrete_pct] : [0, 0]);
  return {
    sante_base: perdus.map((p) => arrondi(debut - Math.max(0, p - arrete_pct) / 100)),
    bouclier: max > 0 ? perdus.map((p) => arrondi((avant - Math.min(p, arrete_pct)) / max)) : undefined,
  };
}

/** Les tirs d'un combat tels que le replay les reçoit. D1716 : un missile le dit, et nomme l'unité dont une contre-mesure est
 *  partie à sa rencontre ; il est arrêté si `touche` est faux, il passe malgré elle sinon. */
type TirReplay = { de: number; vers: number; touche: boolean; degats: number; missile?: true; contre?: number };
const salvesReplay = (combat: Combat): TirReplay[][] =>
  combat.salves.map((s) =>
    s.map((x) => ({
      de: x.de,
      vers: x.vers,
      touche: x.touche,
      degats: Math.round(x.degats * 1000) / 1000,
      ...(x.missile ? { missile: true as const, ...(x.contremesure === undefined ? {} : { contre: x.contremesure }) } : {}),
    })),
  );

/** D1716 : ta colonie a son Lance-missiles : le replay le montre. Celui d'un autre ne se voit que s'il a tiré. */
export const aLanceMissiles = (vue: VueBase) => (vue.etat.batiments.lance_missiles?.niveau ?? 0) > 0;
/** D1720 : ma base a son système contre-mesure armé et chargé (D1817). */
const aContremesures = (vue: VueBase) => !vue.etat.contremesures_coupees && Object.values(vue.etat.contremesures ?? {}).some((n) => (n ?? 0) > 0);

/** D1454 : dans le calcul, la base tire d'une seule voix. Le replay lui rend ses tourelles : elles s'ajoutent au bout des
 *  unités et se partagent ses tirs, un chacune (la base elle-même ne tire que ses missiles). */
function avecTourelles<T extends { unites: { camp: string; type: string }[]; sante: number[][]; salves: { de: number }[][] }>(donnees: T, combat: Combat): T {
  const n = combat.defense?.tourelles ?? combat.raid?.tourelles ?? 0;
  // D1720 : le type d'attaque de celles qui tirent, les premières de la liste ; les autres, à court de munitions, se taisent.
  const attaques = combat.defense?.attaques ?? combat.raid?.attaques ?? [];
  const tireuses = attaques.length > 0 ? Math.min(attaques.length, n) : n;
  const bat = donnees.unites.findIndex((u) => u.camp === 'D' && u.type === 'bat');
  if (n < 1 || bat < 0) return donnees;
  const premiere = donnees.unites.length;
  return {
    ...donnees,
    unites: [...donnees.unites, ...Array.from({ length: n }, (_, i) => ({ camp: 'D', type: 'tour', attaque: attaques[i] }))],
    sante: donnees.sante.map((s) => [...s, ...Array.from({ length: n }, () => s[bat] ?? 1)]),
    salves: donnees.salves.map((salve, k) => {
      let rang = 0;
      return salve.map((x, i) => (x.de === bat && !combat.salves[k][i].missile ? { ...x, de: premiere + (rang++ % tireuses) } : x));
    }),
  };
}

/** L'adresse du replay d'un combat. `integre` : dans la page du rapport, à la place de la scène (sans ✕
 *  ni « Rapport détaillé »). */
export function adresseReplay(vue: VueBase, combat: Combat, integre = false): string {
  const donnees = combat.structure
    ? donneesStructure(vue, combat, combat.structure)
    : combat.camp
    ? donneesCamp(vue, combat, combat.camp)
    : combat.train
    ? donneesTrain(vue, combat, combat.train)
    : combat.raid
    ? donneesRaid(vue, combat, combat.raid)
    : combat.interception
      ? donneesInterception(vue, combat, combat.interception)
      : combat.horde
      ? donneesHorde(vue, combat, combat.horde.aneantie)
      : combat.defense
      ? donneesDefense(vue, combat, combat.defense)
      : donneesRuche(vue, combat);
  // D1863 : le joueur se défend : la 3D peint ses véhicules en bleu.
  if (campDuJoueur(combat) === 'defenseur') Object.assign(donnees, { subi: true });
  return `/combat/cinema.html${integre ? '?integre' : ''}#reel=${encodeURIComponent(JSON.stringify(donnees))}`;
}

/** D1549 : le combat d'une épreuve des Raiders : la flotte n'est pas au joueur, elle lui est prêtée. */
export function adresseEpreuve(vue: VueBase, combat: Combat, flotte: string): string {
  const donnees = donneesHorde(vue, combat, combat.horde?.aneantie ?? false);
  donnees.noms = [flotte, donnees.noms[1]];
  return `/combat/cinema.html?integre#reel=${encodeURIComponent(JSON.stringify(donnees))}`;
}

/** L'assaut d'une couvée par une flotte, et rien d'autre. */
const assautCouvee = (c: Combat) => !c.defense && !c.raid && !c.structure && !c.interception && !c.train && !c.horde && !c.camp;

/** D2061 : la défense de la colonie, avec ses vraies flottes et ses vrais Robx. */
export function ouvrirDefense(): void {
  replay.instant = null;
  replay.defense = null;
  replay.subi = false;
  replay.tranchees = 'chantier';
  replay.adresse = '/combat/defense.html';
}

/** Ouvre le replay d'un combat, par-dessus tout le jeu. */
export function ouvrirReplay(vue: VueBase, combat: Combat): void {
  // D2061 : une horde venue dans les tranchées s'y revoit, avec les aménagements du moment.
  replay.tranchees = combat.tranchees ? combat : null;
  // D1501 : une défense de la base a son tableau de bord (ReplayDefense.svelte) : les jauges et le bilan.
  // D1516 : l'assaut d'une couvée aussi ; D1528 : un raid, mené ou subi.
  replay.defense = (combat.defense && !combat.structure) || assautCouvee(combat) || combat.raid ? combat : null;
  replay.adresse = adresseReplay(vue, combat, replay.defense !== null);
  replay.instant = combat.instant;
  // D1512 : le joueur se défend (raid subi, interception) : ses couleurs passent du côté du défenseur.
  replay.subi = campDuJoueur(combat) === 'defenseur';
}

/** Le décor du replay : la planète du combat, quand le replay en a un (Aliare, Celean ; sinon Teide). */
export const decor = (planete: string) => (planete === 'aliare' || planete === 'celean' ? planete : undefined);

/** Le replay d'un combat contre une ruche (D603). */
export function donneesRuche(vue: VueBase, combat: Combat) {
  const t = textes.jeu.combat;
  const issue = combat.ruche_detruite
    ? { k: t.issue.detruite_k, h: t.issue.detruite_h, txt: remplir(t.issue.detruite, { duree: dureeJeuReel(jeu.catalogue!.flottes.combat.repousse_s) }) }
    : combat.flotte_detruite
      ? { k: t.issue.repoussee_k, h: t.issue.tient_h, txt: t.issue.repoussee }
      : { k: t.issue.debout_k, h: t.issue.tient_h, txt: t.issue.debout };
  const donnees = {
    titre: t.titre_replay,
    lieu: decor(jeu.planete),
    noms: [nomFlotte(vue, combat.flotte), remplir(t.ruche_niveau, { n: niveauCombat(combat) })],
    position: combat.lieu ?? lieuRuche(combat.ruche, vue),
    unites: unitesReplay(vue, combat),
    sante: combat.sante.map((s) => s.map((h) => Math.round(h * 1000) / 1000)),
    salves: salvesReplay(combat),
    issue,
  };
  return donnees;
}

/** D1463, D1476, D1486 : la structure que le replay dessine ; une infrastructure se reconnaît au début de son identifiant. Un
 *  bastion est le fort de l'État ; le reste (un camp de marché noir) prend le repaire fortifié, « bastion » dans le replay. */
const DESSIN_STRUCTURE: Record<string, string> = { superviseur: 'superviseur', metropole: 'metropole', capitale: 'capitale', bastion: 'fort' };
const DESSIN_INFRA: [string, string][] = [
  ['barrage_', 'barrage'],
  ['mine_', 'mine'],
  ['raffinerie_', 'raffinerie'],
  ['usine_gaz', 'raffinerie'],
  ['usine_munitions', 'usine'],
  ['habitations_', 'residences'],
  ['arsenal_', 'arsenal'],
];
const dessinStructure = (s: { cible: string; sorte: string }) =>
  (s.cible.startsWith('infra:')
    ? DESSIN_INFRA.find(([debut]) => s.cible.slice('infra:'.length).startsWith(debut))?.[1]
    : DESSIN_STRUCTURE[s.sorte]) ?? 'bastion';
/** La même, de son seul identifiant (`bastion:3`, `capitale`, `infra:barrage_1`). */
export const dessinDe = (cible: string) => dessinStructure({ cible, sorte: cible.split(':')[0] });

/** D1463 : le replay de l'attaque d'une structure (un Superviseur, un fort, une Métropole, la Capitale, un bastion). Sa santé
 *  part de son état d'avant l'attaque et finit à celui où elle l'a laissée. */
function donneesStructure(vue: VueBase, combat: Combat, s: AttaqueStructure) {
  const t = textes.jeu.rapport.structure;
  const nom = titreStructure(s.cible, s.planete);
  const i = combat.unites.findIndex((u) => u.genre === 'bat');
  // D1833 : une horde de l'Essaim contre un bastion.
  const horde = s.soutien?.horde;
  const valeurs = { cible: nom, pct: nombre(s.etat_pct, 1), degats: nombre(s.degats_pct, 1), attaquant: horde ? t.la_horde : (s.soutien?.attaquant ?? '') };
  const victoire = textes.jeu.rapport.victoire;
  // D1828 : la flotte venue la soutenir voit l'issue depuis son camp.
  const issue = s.soutien
    ? s.etat_pct <= 0
      ? { k: t.tombee_k, h: t.tombee_soutien_h, txt: remplir(t.tombee_soutien, valeurs) }
      : combat.flotte_detruite
        ? { k: horde ? textes.jeu.rapport.horde_detruite : t.arretee_k, h: victoire, txt: remplir(horde ? t.horde_tombee : t.arretee, valeurs) }
        : { k: t.tenue_k, h: t.tenue_h, txt: remplir(t.tenue, valeurs) }
    : s.etat_pct <= 0
      ? { k: t.tombee_k, h: textes.jeu.rapport.victoire, txt: remplir(t.tombee, valeurs) }
      : combat.flotte_detruite
        ? { k: t.repoussee_k, h: textes.jeu.rapport.defaite, txt: remplir(t.repoussee, valeurs) }
        : { k: t.touchee_k, h: t.touchee_h, txt: remplir(t.touchee, valeurs) };
  return {
    base: true,
    structure: dessinStructure(s),
    sante_base: combat.sante.map((x) => {
      const perdus = Math.min(s.degats_pct, (1 - (x[i] ?? 1)) * 100);
      return Math.round(Math.min(100, s.etat_pct + s.degats_pct - perdus) * 10) / 1000;
    }),
    titre: remplir(s.soutien ? t.titre_soutien : t.titre, { cible: nom }),
    lieu: decor(s.planete),
    who: [horde ? textes.jeu.rapport.essaim : s.soutien ? t.attaquant : t.ta_flotte, nom],
    noms: [horde ? remplir(t.horde, { n: nombre(betes(horde).venues) }) : (s.soutien?.attaquant ?? nomFlotte(vue, combat.flotte)), remplir(t.niveau, { n: nombre(s.niveau) })],
    position: null,
    unites: unitesReplay(vue, combat),
    sante: combat.sante.map((x) => x.map((h) => Math.round(h * 1000) / 1000)),
    salves: salvesReplay(combat),
    issue,
  };
}

/** D2037, D2070 : le replay de l'assaut d'un camp de bandits (des tentes et des tôles, sans tourelle), ou de la prise d'un fugitif : un
 *  duel sur la route, sans palissade. */
function donneesCamp(vue: VueBase, combat: Combat, camp: IssueCamp) {
  const t = textes.jeu.rapport.repaire;
  const r = textes.jeu.rapport;
  const bat = combat.unites.findIndex((u) => u.genre === 'bat');
  const fin = combat.sante.at(-1) ?? [];
  const issue = camp.pris
    ? { k: camp.fugitif ? t.fugitif_pris : t.pris, h: r.victoire, txt: '' }
    : { k: camp.fugitif ? t.fugitif_file : t.tient, h: r.defaite, txt: '' };
  const donnees = {
    titre: titreCamp(camp),
    lieu: decor(jeu.planete),
    who: [r.structure.ta_flotte, t.bandits],
    noms: [nomFlotte(vue, combat.flotte), titreCamp(camp)],
    position: null,
    unites: unitesReplay(vue, combat),
    sante: combat.sante.map((s) => s.map((h) => Math.round(h * 1000) / 1000)),
    salves: salvesReplay(combat),
    issue,
  };
  if (!camp.fugitif) {
    // La palissade part d'une fraction de la santé d'une structure : elle se montre entière.
    const debut = Math.max(1e-6, combat.sante[0]?.[bat] ?? 1);
    return { ...donnees, base: true, structure: 'campement', sante_base: combat.sante.map((s) => Math.round(((s[bat] ?? 0) / debut) * 1000) / 1000) };
  }
  // Le fugitif n'a pas de camp autour de lui : sa palissade d'un pour cent ne se montre pas (elle est la dernière unité).
  const sans = <T,>(s: T[]) => s.filter((_, i) => i !== bat);
  const salves = donnees.salves.map((s) => s.filter((x) => x.vers !== bat && x.de !== bat));
  while (salves.length > 1 && salves.at(-1)!.length === 0) salves.pop();
  const sante = donnees.sante.slice(0, salves.length + 1).map(sans);
  sante[sante.length - 1] = sans(fin);
  return { ...donnees, duel: true, unites: sans(donnees.unites), sante, salves };
}

/** Le nom d'un camp de bandits, ou d'un fugitif. */
export const titreCamp = (c: IssueCamp): string => remplir(c.fugitif ? textes.jeu.rapport.repaire.titre_fugitif : textes.jeu.rapport.repaire.titre, { n: c.niveau });

/** D1420 : le replay d'un combat contre une horde en marche : une flotte et la horde, en rase campagne. */
function donneesHorde(vue: VueBase, combat: Combat, aneantie: boolean) {
  const t = textes.jeu.combat;
  const r = textes.jeu.rapport;
  const reste = nombre(resteHorde(combat));
  return {
    ...donneesRuche(vue, combat),
    duel: true,
    titre: r.titre_horde,
    who: [textes.jeu.interception.replay.ta_flotte, r.essaim],
    noms: [nomFlotte(vue, combat.flotte), r.titre_horde],
    issue: aneantie
      ? { k: r.victoire, h: r.horde_detruite, txt: r.horde_detruite_d }
      : { k: combat.flotte_detruite ? r.defaite : r.repli, h: combat.flotte_detruite ? t.issue.tient_h : r.horde_debout, txt: remplir(r.horde_debout_d, { n: reste }) },
  };
}

/** D1420 : les unités de la horde encore debout à la fin du combat. */
export function resteHorde(combat: Combat): number {
  const fin = combat.sante.at(-1) ?? [];
  return combat.unites.filter((u, i) => u.camp === 'defenseur' && (fin[i] ?? 0) > 1e-9).length;
}

/** Le replay d'un raid d'un colon d'une autre planète (D685), vu par l'assaillant ou par la base attaquée. */
export function donneesRaid(vue: VueBase, combat: Combat, raid: IssueRaid) {
  const t = textes.jeu.raid;
  const assaillant = raid.attaquant === jeu.nom;
  const pille = Object.values(raid.pille).reduce((a: number, b) => a + (b ?? 0), 0);
  const valeurs = { avant: nombre(raid.base_avant_pct), apres: nombre(raid.base_apres_pct), kg: nombre(pille) };
  const issue = combat.flotte_detruite
    ? { k: t.replay.detruite_k, h: assaillant ? t.replay.defaite_h : t.replay.tenue_h, txt: remplir(t.replay.detruite, valeurs) }
    : pille > 1e-6
      ? { k: t.replay.pillee_k, h: assaillant ? t.replay.victoire_h : t.replay.pillee_h, txt: remplir(t.replay.pillee, valeurs) }
      : { k: t.replay.touchee_k, h: t.replay.touchee_h, txt: remplir(t.replay.touchee, valeurs) };
  const donnees = {
    base: true,
    ligue: ligueDeLaBase(vue, assaillant ? raid.cible : undefined),
    lance: !assaillant && aLanceMissiles(vue),
    contremesures: !assaillant && aContremesures(vue),
    ...baseEtBouclier(combat, raid.base_avant_pct - raid.base_apres_pct, raid.bouclier_pct ?? 0, raid.bouclier),
    titre: t.titre_replay,
    lieu: decor(raid.planete),
    who: assaillant ? [t.replay.ton_raid, t.replay.colonie] : [t.replay.assaillant, t.replay.ta_base],
    noms: [raid.attaquant, raid.cible],
    position: assaillant ? null : vue.base,
    unites: unitesReplay(vue, combat),
    sante: combat.sante.map((s) => s.map((h) => Math.round(h * 1000) / 1000)),
    salves: salvesReplay(combat),
    issue,
  };
  return avecTourelles(donnees, combat);
}

/** Le replay d'une interception (D688) : deux flottes face à face, sur la route du pillard. */
function donneesInterception(vue: VueBase, combat: Combat, i: IssueInterception) {
  const t = textes.jeu.interception;
  const intercepteur = i.intercepteur === jeu.nom;
  const valeurs = { cible: cibleInterceptee(combat) };
  const issue = i.pillard_detruit
    ? { k: t.replay.detruit_k, h: i.charge ? (intercepteur ? t.replay.repris_h : t.replay.repris_subi_h) : intercepteur ? t.replay.detruit_h : t.replay.detruit_subi_h, txt: remplir(i.charge ? t.replay.repris : t.replay.detruit, valeurs) }
    : combat.flotte_detruite
      ? { k: t.replay.perdue_k, h: intercepteur ? t.replay.perdue_h : t.replay.perdue_subi_h, txt: remplir(i.charge ? t.replay.perdue_charge : t.replay.perdue, valeurs) }
      : { k: t.replay.blesse_k, h: i.charge ? t.replay.blesse_charge_h : t.replay.blesse_h, txt: remplir(i.charge ? t.replay.blesse_charge : t.replay.blesse, valeurs) };
  return {
    duel: true,
    titre: t.titre_replay,
    lieu: decor(i.planete),
    who: intercepteur ? [t.replay.ta_flotte, t.replay.pillard] : [t.replay.intercepteur, t.replay.ta_flotte],
    noms: [i.intercepteur, i.pillard],
    position: combat.lieu ?? null,
    unites: unitesReplay(vue, combat),
    sante: combat.sante.map((s) => s.map((h) => Math.round(h * 1000) / 1000)),
    salves: salvesReplay(combat),
    issue,
  };
}

/** D1479 : le replay de l'attaque d'un train (D952), vu par le pilleur ou par le Logistic : la motrice, ses wagons et ses
 *  tourelles sur leur toit (la scène du train, D1477). */
function donneesTrain(vue: VueBase, combat: Combat, i: IssueTrain) {
  const t = textes.jeu.rapport.train;
  const pilleur = campDuJoueur(combat) === 'assaillant';
  const issue = i.pille
    ? { k: t.arrete_k, h: pilleur ? t.pris_h : t.pille_h, txt: pilleur ? t.pris_d : remplir(t.pille_d, { pilleur: i.pilleur }) }
    : combat.flotte_detruite
      ? { k: t.tombe_k, h: t.tombe_h, txt: t.tombe_d }
      : { k: t.passe_k, h: t.passe_h, txt: t.passe_d };
  return {
    duel: true,
    titre: remplir(t.titre, { train: nomTrain(i.logistic) }),
    lieu: decor(i.planete),
    who: pilleur ? [t.ta_flotte, t.le_train] : [t.le_pilleur, i.logistic === jeu.nom ? t.ton_train : t.le_train],
    noms: [pilleur ? nomFlotte(vue, combat.flotte) : i.pilleur, nomTrain(i.logistic)],
    position: combat.lieu ?? null,
    unites: unitesReplay(vue, combat).map((u, k) => {
      const genre = combat.unites[k].genre;
      return genre === 'train' ? { ...u, type: 'train' } : genre === 'tourelle' ? { ...u, type: 'tour' } : u;
    }),
    sante: combat.sante.map((s) => s.map((h) => Math.round(h * 1000) / 1000)),
    salves: salvesReplay(combat),
    issue,
  };
}

/** Ce que la scène reçoit d'une défense de la base. */
export type DonneesReplay = {
  unites: { camp: string; type: string; modele?: string }[];
  salves: TirReplay[][];
  sante: number[][];
  sante_base: number[];
  bouclier?: number[];
  titre: string;
  noms: string[];
  lieu?: string;
  /** D1710 : la ligue de la base montrée, « aucune » ou « inconnue ». */
  ligue?: string;
  /** D1716 : la base montrée a son Lance-missiles. */
  lance?: boolean;
  /** D1717, D1720 : le système contre-mesure de son Périmètre est armé et chargé. Chez un autre, on ne le sait pas (D700) : il se montre dès qu'une contre-mesure part. */
  contremesures?: boolean;
  issue: { k: string; h: string; txt: string };
};

/** D1710 : la ligue que la base du replay porte à ses lampes. La tienne : la tienne, ou « aucune ». Celle d'un autre : on ne la
 *  connaît pas (D700), sauf s'il est de ta ligue ; ses lampes restent alors éteintes. */
export function ligueDeLaBase(vue: VueBase, autre?: string): string {
  const mienne = vue.etat.ligue ?? 'aucune';
  if (autre === undefined) return mienne;
  return vue.etat.ligue && publics.abandonnees.some((v) => v.nom === autre && v.allie) ? mienne : 'inconnue';
}

/** Le replay d'une vague contre la base (D607). */
export function donneesDefense(vue: VueBase, combat: Combat, defense: Defense): DonneesReplay & { base: boolean; position: unknown } {
  const t = textes.jeu.combat.vague;
  const pct = nombre(defense.degats_pct, 1);
  const issue = defense.repoussee
    ? { k: t.repoussee_k, h: t.repoussee_h, txt: remplir(t.repoussee, { pct }) }
    : { k: t.passee_k, h: t.passee_h, txt: remplir(t.passee, { pct }) };
  const donnees = {
    base: true,
    ligue: ligueDeLaBase(vue),
    lance: aLanceMissiles(vue),
    contremesures: aContremesures(vue),
    ...baseEtBouclier(combat, defense.degats_pct, defense.bouclier_pct ?? 0, defense.bouclier),
    titre: t.titre_replay,
    lieu: decor(jeu.planete),
    // D1358 : la petite horde de la prise en main n’est pas « la ruche niveau 11 » : c’est son avant-garde.
    noms: [defense.tutoriel ? textes.jeu.combat.avant_garde : remplir(textes.jeu.combat.ruche_niveau, { n: niveauCombat(combat) }), jeu.nom],
    position: vue.base,
    unites: unitesReplay(vue, combat),
    sante: combat.sante.map((s) => s.map((h) => Math.round(h * 1000) / 1000)),
    salves: salvesReplay(combat),
    issue,
  };
  return avecTourelles(donnees, combat);
}

/** Le nom d'un genre de l'Essaim, au pluriel si besoin. */
export function nomGenre(genre: string, n: number): string {
  const noms: Record<string, string[]> = textes.jeu.combat.genres;
  return noms[genre]?.[n > 1 ? 1 : 0] ?? nomObjet(genre);
}
