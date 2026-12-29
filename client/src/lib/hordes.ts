// Les hordes de l'Essaim en marche (D896) côté client : où elles sont sur leur chemin, et ce qu'on en dit. Le serveur
// les lance et les tient ; ici, on suit le moteur (hordes.rs, Horde::ou).

import textes from '../textes/fr.json';
import type { Horde } from '../types/Horde';
import { jeu } from './base.svelte';
import { distanceCarte, type Point } from './carte';
import type { VueBase } from '../types/VueBase';
import { rayonPlateforme } from './arrivees';
import { detectionDe, flottesFormees, placeDe } from './flottes';
import { nomGenre } from './combat.svelte';
import { bastions } from './front';
import { nomInfra } from './infrastructures';
import { dureeJeuReel, nombre, remplir } from './format';

type Chemin = Array<[number, number, number]>;

export function longueur(chemin: Chemin): number {
  return chemin.length > 0 ? chemin[chemin.length - 1][2] : 0;
}

/** Le point du chemin après `cout` (sans le ramener dans la carte : le chemin est déroulé). */
export function pointA(chemin: Chemin, cout: number): Point {
  if (chemin.length === 0) return [0, 0];
  for (let i = 1; i < chemin.length; i++) {
    const [a, b] = [chemin[i - 1], chemin[i]];
    if (b[2] >= cout) {
      const part = Math.min(1, Math.max(0, (cout - a[2]) / Math.max(1e-9, b[2] - a[2])));
      return [a[0] + (b[0] - a[0]) * part, a[1] + (b[1] - a[1]) * part];
    }
  }
  const fin = chemin[chemin.length - 1];
  return [fin[0], fin[1]];
}

/** Ce qu'elle a parcouru de son chemin à cet instant. */
export function fait(h: Horde, instant: number): number {
  const part = Math.min(1, Math.max(0, (instant - h.depart) / Math.max(1, h.arrivee - h.depart)));
  return longueur(h.chemin) * part;
}

export function ouEst(h: Horde, instant: number): Point {
  return pointA(h.chemin, fait(h, instant));
}

/**
 * D1773 (Preda, 25/12 : « je ne dois pas voir les hordes terrestres si elles ne sont pas dans le radar de mes flottes ou
 * colonie ») : une horde au sol ne se voit que dans un des cercles de la carte : la colonie, une flotte, une plateforme de
 * surveillance. Une horde aérienne se voit toujours.
 */
export function hordeVue(vue: VueBase, h: Horde, instant: number): boolean {
  if (h.aerienne) return true;
  // D2032 : un groupe signalé par un Superviseur se voit tant que sa mission court ; ses flottes le voient d'un peu plus loin.
  if (h.mission) return true;
  const guet = h.maraude ? jeu.catalogue!.front.maraudes.guet_u : 0;
  const ici = ouEst(h, instant);
  const dans = (centre: Point, rayon: number) => rayon > 0 && distanceCarte(centre, ici) <= rayon;
  return (
    dans(vue.base, vue.bilan.vue_u) ||
    flottesFormees(vue).some((f) => !f.flotte.saut && dans(placeDe(f.flotte, instant), Math.max(guet, detectionDe(f.flotte, vue.bilan.portee_radar_x)))) ||
    (vue.etat.plateformes ?? []).some((p) => p.fin > instant && dans(p.point as Point, rayonPlateforme(p)))
  );
}

/**
 * D1300 (Preda, 18/12 : « le rayon de la horde doit dépendre de sa composition ») : le rayon (u) du disque qu'elle
 * couvre : la place au sol de toutes ses unités selon leur classe, jamais moins que le minimum. Miroir de
 * `hordes::rayon_u`.
 */
export function rayonHorde(h: Horde): number {
  const c = jeu.catalogue!;
  const regles = c.front.hordes;
  const surface = h.unites.reduce((s, [genre, n]) => {
    const classe = c.flottes.combat.essaim.find((g) => g.genre === genre)?.classe;
    return s + (classe ? (regles.emprise_u2[classe] ?? 0) : 0) * n;
  }, 0);
  return Math.max(regles.rayon_min_u, Math.sqrt(surface / Math.PI));
}

export function nombreUnites(h: Horde): number {
  return h.unites.reduce((s, [, n]) => s + n, 0);
}

export function cibleEnMots(h: Horde): string {
  const t = textes.jeu.hordes;
  if (h.vers_moi) return t.cible_moi;
  // D1120 : coupée de toute cible, elle rentre à sa couvée.
  if (h.retour) return t.cible_retour;
  if (h.bastion != null) return remplir(t.cible_bastion, { nom: bastions()[h.bastion]?.nom ?? String(h.bastion + 1) });
  // D1322, D1420 : un essaimage va refonder une couvée détruite.
  if (h.essaimage != null) return remplir(t.cible_essaimage, { n: h.essaimage + 1 });
  // D938 : très rarement, une horde frappe un Superviseur.
  if (h.superviseur != null) return remplir(t.cible_superviseur, { n: h.superviseur + 1 });
  if (h.infra != null) return nomInfra(h.infra);
  return remplir(t.cible_base, { nom: h.base ?? '' });
}

/** D1767 : `but` : dire aussi où elle va et quand (celui qu'elle vise, et la ligue Support). */
export function texteHorde(h: Horde, instant: number, but = true): string {
  const t = textes.jeu.hordes;
  if (h.maraude) {
    const m = h.mission;
    const mission = !m
      ? ''
      : m.mienne
        ? remplir(t.mission_mienne, { temps: dureeJeuReel(Math.max(0, h.arrivee - instant)), tx: nombre(m.prime_tx) })
        : m.prise_par
          ? remplir(t.mission_prise, { nom: m.prise_par })
          : remplir(t.mission, { n: m.superviseur + 1, tx: nombre(m.prime_tx), temps: dureeJeuReel(Math.max(0, m.expire_le - instant)) });
    return `${remplir(t.maraude, { unites: remplir(t.unites, { n: nombre(nombreUnites(h), 0) }), detail: h.unites.map(([g, n]) => `${n} ${nomGenre(g, n)}`).join(', ') })} ${mission}`.trim();
  }
  return remplir(but ? t.texte : t.texte_sans_but, {
    unites: remplir(t.unites, { n: nombre(nombreUnites(h), 0) }),
    detail: h.unites.map(([g, n]) => `${n} ${nomGenre(g, n)}`).join(', '),
    cible: cibleEnMots(h),
    temps: dureeJeuReel(Math.max(0, h.arrivee - instant)),
  });
}
