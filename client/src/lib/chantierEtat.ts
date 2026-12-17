// D1167 (Jonathan, 17/12) : le Chantier des structures d'État (bastions, Superviseurs, Métropoles, Capitale,
// infrastructures) : seules, elles reviennent à 100 % en 24 h ; leurs robots ouvriers y ajoutent leur travail en posant
// les plaques de la structure. Le même texte sur chaque page.
import { dureeJeuReel, nombre, remplir } from './format';
import textes from '../textes/fr.json';

export type ChantierVu = { robots: number; plaques: number; plaques_par_pct: number; seule_pct_h: number; robot_pct_h: number };

/** Sa vitesse en ce moment (points par heure) : seule, plus ses robots s'ils ont des plaques à poser. */
export function vitesseChantier(c: ChantierVu): number {
  const robots = c.plaques > 1e-6 || c.plaques_par_pct <= 0 ? c.robots * c.robot_pct_h : 0;
  return c.seule_pct_h + robots;
}

/** Ce que fait son Chantier, en une ligne (parties séparées par « · ») : vitesses, plaques, retour à 100 %. */
export function texteChantier(c: ChantierVu, etatPct: number, source: 'gare' | 'capitale' | 'depot'): string {
  const t = textes.jeu.chantier_etat;
  const sources = { gare: t.source_gare, capitale: t.source_capitale, depot: t.source_depot };
  const parties = [
    remplir(t.seule, { v: nombre(c.seule_pct_h, 2), h: nombre(c.seule_pct_h > 0 ? 100 / c.seule_pct_h : 0) }),
    remplir(t.avec, { v: nombre(c.robots * c.robot_pct_h, 2), p: nombre(c.plaques_par_pct, 2) }),
    c.plaques > 1e-6 ? remplir(t.plaques, { q: nombre(c.plaques), source: sources[source] }) : t.sans_plaques,
  ];
  const manque = 100 - etatPct;
  const v = vitesseChantier(c);
  parties.push(manque <= 0.05 ? t.intacte : v > 0 ? remplir(t.retour, { temps: dureeJeuReel((manque / v) * 3600) }) : '');
  return parties.filter(Boolean).join(' · ');
}
