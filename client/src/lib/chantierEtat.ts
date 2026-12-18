// D1167 (Jonathan, 17/12) : le Chantier des structures d'État (bastions, Superviseurs, Métropoles, Capitale,
// infrastructures) : seules, elles reviennent à 100 % en 24 h ; leurs robots ouvriers y ajoutent leur travail en posant
// les plaques de la structure. Le même texte sur chaque page.
import { dureeJeuReel, nombre, remplir } from './format';
import textes from '../textes/fr.json';
import { jeu } from './base.svelte';
import type { FlotteReparatrice } from '../types/FlotteReparatrice';

export type ChantierVu = {
  robots: number;
  plaques: number;
  plaques_par_pct: number;
  seule_pct_h: number;
  robot_pct_h: number;
  /** D1169 : les flottes de Réparateurs de l'État envoyées sur place. */
  reparateurs?: FlotteReparatrice[];
};

/** D1169 : les robots que valent ses Réparateurs au travail à l'instant `t` (avec des plaques en soute). */
function robotsReparateurs(c: ChantierVu, t: number): number {
  const r = jeu.catalogue!.capitale.ateliers_capitale.reparateurs;
  return (c.reparateurs ?? [])
    .filter((f) => f.arrive_le <= t && f.repart_le === null && f.plaques > 1e-6)
    .reduce((n, f) => n + f.vaisseaux * r.robots_par_vaisseau, 0);
}

/** D1169 : où en est chacune de ses flottes de Réparateurs (une ligne chacune). */
export function textesFlottes(c: ChantierVu, t: number): string[] {
  const tc = textes.jeu.chantier_etat;
  const r = jeu.catalogue!.capitale.ateliers_capitale.reparateurs;
  return (c.reparateurs ?? []).map((f) => {
    const n = f.vaisseaux;
    const q = nombre(f.plaques);
    // D1170 : la flotte d'un colon (déjà sur place, elle ne rentre pas à la Capitale).
    if (f.colon) return `${remplir(tc.colon_nom, { nom: f.colon.nom })} : ${remplir(tc.flotte_travail, { n, q, v: nombre(n * r.robots_par_vaisseau * c.robot_pct_h, 2) })}`;
    if (f.repart_le !== null) return remplir(tc.flotte_retour, { n });
    if (f.arrive_le > t) return remplir(tc.flotte_route, { n, q, temps: dureeJeuReel(f.arrive_le - t) });
    return remplir(tc.flotte_travail, { n, q, v: nombre(n * r.robots_par_vaisseau * c.robot_pct_h, 2) });
  });
}

/** Sa vitesse en ce moment (points par heure) : seule, plus ses robots s'ils ont des plaques à poser, plus ses
 * Réparateurs au travail (D1169). */
export function vitesseChantier(c: ChantierVu, t = 0): number {
  const robots = c.plaques > 1e-6 || c.plaques_par_pct <= 0 ? c.robots * c.robot_pct_h : 0;
  return c.seule_pct_h + robots + robotsReparateurs(c, t) * c.robot_pct_h;
}

/** Ce que fait son Chantier, en une ligne (parties séparées par « · ») : vitesses, plaques, retour à 100 %. */
export function texteChantier(c: ChantierVu, etatPct: number, source: 'gare' | 'capitale' | 'depot', instant = 0): string {
  const t = textes.jeu.chantier_etat;
  const sources = { gare: t.source_gare, capitale: t.source_capitale, depot: t.source_depot };
  const parties = [
    remplir(t.seule, { v: nombre(c.seule_pct_h, 2), h: nombre(c.seule_pct_h > 0 ? 100 / c.seule_pct_h : 0) }),
    remplir(t.avec, { v: nombre(c.robots * c.robot_pct_h, 2), p: nombre(c.plaques_par_pct, 2) }),
    c.plaques > 1e-6 ? remplir(t.plaques, { q: nombre(c.plaques), source: sources[source] }) : t.sans_plaques,
  ];
  const manque = 100 - etatPct;
  const v = vitesseChantier(c, instant);
  parties.push(manque <= 0.05 ? t.intacte : v > 0 ? remplir(t.retour, { temps: dureeJeuReel((manque / v) * 3600) }) : '');
  parties.push(...textesFlottes(c, instant));
  return parties.filter(Boolean).join(' · ');
}
