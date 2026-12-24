// D1844, D1845 : les salves de missiles en vol : les miennes (un emplacement de flotte chacune) et celles que les radars voient ;
// où elles sont, ce qu'elles visent, et où mes missiles courte distance rejoindraient une cible. Miroir de `tirs.rs`.
import textes from '../textes/fr.json';
import type { CibleTir } from '../types/CibleTir';
import type { Horde } from '../types/Horde';
import type { Menace } from '../types/Menace';
import type { MissilesVus } from '../types/MissilesVus';
import type { VueBase } from '../types/VueBase';
import { api } from './api';
import { demander, jeu, relireBase } from './base.svelte';
import { distanceCarte, ecart, type Point } from './carte';
import { finRaid, placeRaid } from './flottes';
import { ouEst } from './hordes';
import { aTirer, silo, type Charge } from './missiles';
import { nomCible } from './villes';

export interface Vol {
  id: number;
  /** Elle est à moi : l'emplacement qu'elle occupe. */
  emplacement: number | null;
  tireur: string;
  origine: string;
  planete: string;
  courte: boolean;
  nombre: number;
  depart: number;
  entree: number;
  arrivee: number;
  /** Sur la planète visée seulement. */
  depuis?: Point;
  point?: Point;
  /** Ce qu'elle vise, en mots ; rien : on ne le sait pas encore. */
  cible: string;
  /** Elle vient sur ma colonie. */
  mienne: boolean;
  /** L'heure où mes courtes distances la rejoindraient. */
  rencontre: number | null;
}

const t = textes.jeu.tirs;

function cibleEnMots(cible: string, planete: string): string {
  if (cible.startsWith('couvee:')) return t.couvee_nom;
  return cible === '' ? t.horde_nom : nomCible(cible, planete);
}

/** Mes salves en vol. */
export const mesVols = (vue: VueBase): Vol[] =>
  vue.etat.flottes.flatMap((f, emplacement) =>
    f.tir ? [{ ...f.tir, emplacement, courte: f.tir.courte ?? false, tireur: jeu.nom, origine: jeu.planete, cible: cibleEnMots(f.tir.cible, f.tir.planete), mienne: false, rencontre: null }] : [],
  );

/** Celles des autres, vues des radars. */
export const volsVus = (missiles: MissilesVus[]): Vol[] =>
  missiles.map((m) => ({
    ...m,
    emplacement: null,
    cible: m.mienne ? t.ta_base : m.structure ? cibleEnMots(m.structure, m.planete) : m.cible != null ? cibleEnMots(m.cible, m.planete) : '',
    rencontre: m.rencontre ?? null,
  }));

/** Où est une salve sur la planète qu'elle vise ; rien avant qu'elle y entre, ni une fois arrivée. */
export function placeVol(v: Vol, instant: number): Point | null {
  if (!v.depuis || !v.point || instant < v.entree || instant >= v.arrivee) return null;
  const part = (instant - v.entree) / Math.max(1, v.arrivee - v.entree);
  const [dx, dy] = ecart(v.depuis, v.point);
  return [v.depuis[0] + dx * part, v.depuis[1] + dy * part];
}

/** Ce qu'il me faut pour tirer : les missiles de mon silo, ceux qui partiraient, et un emplacement de flotte libre. */
export function prets(vue: VueBase, voulue: number | null): { charges: Charge[]; tir?: Charge; salve: number; libre: boolean } | null {
  if (!vue.etat.installes.includes('lance_missiles') || (vue.etat.ligue !== 'raider' && vue.etat.ligue !== 'support')) return null;
  const regles = jeu.catalogue!.metiers.raider.frappe;
  const charges = silo(jeu.catalogue!, vue);
  const tir = aTirer(charges, voulue);
  const niveau = vue.etat.batiments.lance_missiles?.niveau ?? 0;
  const salve = Math.min(tir?.n ?? 0, regles.salve + Math.floor(niveau / Math.max(1, regles.salve_tous_les)));
  const libre = Array.from({ length: vue.places.flottes }, (_, k) => vue.etat.flottes[k]).some((f) => !f || (f.vaisseaux.length === 0 && !f.tir));
  return { charges, tir, salve, libre };
}

/** Une salve part ; plus rien ne la commande ensuite. */
export async function tirer(cible: CibleTir, generation: number): Promise<boolean> {
  const parti = await demander(() => api.tirer({ cible, generation }), t.parti);
  if (parti) await relireBase();
  return parti;
}

/** L'heure où une salve courte distance tirée à `instant` rejoindrait une cible ; nul : hors de portée. */
function rencontre(vue: VueBase, instant: number, fin: number, ou: (quand: number) => Point | null): number | null {
  const r = jeu.catalogue!.metiers.support.tir;
  const portee = r.portee_u + r.portee_par_niveau_u * (vue.etat.batiments.lance_missiles?.niveau ?? 0);
  const debut = Math.floor(instant);
  for (let quand = debut + 1; quand < fin; quand++) {
    const p = ou(quand);
    if (!p) continue;
    const loin = distanceCarte(vue.base as Point, p);
    if (loin <= portee && loin / r.vitesse_u_s <= quand - debut) return quand;
  }
  return null;
}
export const rencontrePillard = (vue: VueBase, m: Menace, instant: number) => rencontre(vue, instant, finRaid(m), (q) => placeRaid(m.depuis, m, q));
export const rencontreHorde = (vue: VueBase, h: Horde, instant: number) => rencontre(vue, instant, h.arrivee, (q) => ouEst(h, q));
