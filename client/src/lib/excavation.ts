// D1651 : l'étage en chantier et le mécha, tels que la page les montre. Les comptes viennent du serveur
// (crates/moteur/src/excavation.rs) ; ici, on les additionne pour les afficher.
import type { CatalogueExcavation } from '../types/CatalogueExcavation';
import type { EquipementMecha } from '../types/EquipementMecha';
import type { FicheMecha } from '../types/FicheMecha';
import type { Mecha } from '../types/Mecha';
import { nombre, remplir } from './format';
import textes from '../textes/fr.json';

const t = textes.jeu.excavation;
export const ROCHE = 'roche_brute';
/** Ce qui se creuse, dans l'ordre du tableau, et sa teinte dans la mine. */
export const MATIERES: [string, string][] = [
  [ROCHE, '#9aa8b8'],
  ['ferrite', '#ff9a5c'],
  ['cuprite', '#5fe0c0'],
  ['teidite', '#43d1ff'],
  ['titane', '#c9b8ff'],
];

/** Un emplacement du mécha : une famille obligatoire, ou un numéro d'emplacement libre. */
export type Emplacement = { cle: string; famille: string | null; monte: EquipementMecha | null };

export const nomMecha = (id: string): string => (t.equipements as Record<string, string>)[id] ?? id;
export const nomFamille = (id: string): string => (t.familles as Record<string, string>)[id] ?? id;
export const nomChassis = (id: string): string => (t.chassis as Record<string, string>)[id] ?? id;

export const fiche = (c: CatalogueExcavation, objet: string): FicheMecha | undefined => c.equipement.find((e) => e.id === objet);

/** Son effet à ce niveau. */
export function effet(c: CatalogueExcavation, objet: string, niveau: number): number {
  const f = fiche(c, objet);
  return f ? f.effet * (1 + (c.famille.find((x) => x.id === f.famille)?.par_niveau ?? 0)) ** (niveau - 1) : 0;
}

/** « éclaire à 7,2 m · 1 MW » : ce qu'il fait, et ce qu'il demande au générateur. */
export function phrase(c: CatalogueExcavation, objet: string, niveau: number): string {
  const f = fiche(c, objet);
  if (!f) return '';
  const v = effet(c, objet, niveau);
  const u = t.unites;
  const dit =
    f.famille === 'navigation' ? remplir(u.navigation, { v: nombre(v * 2, 1) })
    : f.famille === 'generateur' ? remplir(u.generateur, { v: nombre(v, 1) })
    : f.famille === 'propulseur' ? remplir(u.propulseur, { v: nombre(v, 1) })
    : f.famille === 'foreuse' ? remplir(u.foreuse, { v: nombre(v, 1) })
    : f.famille === 'stockage' ? remplir(u.stockage, { v: Math.round(v), cubes: Math.round(v) * c.benne_par_place })
    : f.famille === 'combat' ? remplir(u.combat, { v: nombre(v, 1), n: f.coups })
    : f.famille === 'structure' ? remplir(u.structure, { v: Math.round(v) })
    : f.sonar ? remplir(u.sonar, { v: nombre(v * 2, 1) })
    : remplir(u.soudeur, { v: nombre(v, 1) });
  return f.mw > 0 ? `${dit} · ${nombre(f.mw, 1)} MW` : dit;
}

/** Les dégâts du mécha à cette heure : ils se réparent avec le temps. */
export const degats = (c: CatalogueExcavation, m: Mecha, instant: number): number =>
  Math.max(0, m.degats - (Math.max(0, instant - m.degats_le) * 100) / Math.max(1, c.reparation_s));

/** Ce que vaut le mécha tel qu'il est monté. */
export function bilan(c: CatalogueExcavation, m: Mecha) {
  const montes = m.equipements.filter((e) => e.monte);
  const somme = (famille: string) => montes.filter((e) => fiche(c, e.objet)?.famille === famille).reduce((n, e) => n + effet(c, e.objet, e.niveau), 0);
  const chassis = c.chassis.find((x) => x.id === m.chassis);
  const soute = Math.round((chassis?.soute ?? 0) + somme('stockage'));
  return {
    mw: montes.reduce((n, e) => n + (fiche(c, e.objet)?.mw ?? 0), 0),
    mwMax: somme('generateur'),
    forage: (chassis?.forage ?? 0) * somme('foreuse'),
    soute,
    benne: soute * c.benne_par_place,
    coups: montes.reduce((n, e) => n + (fiche(c, e.objet)?.coups ?? 0), 0),
  };
}

/** Les emplacements : les familles obligatoires, puis ceux que le châssis laisse au choix. */
export function emplacements(c: CatalogueExcavation, m: Mecha): Emplacement[] {
  const montes = m.equipements.filter((e) => e.monte);
  const famille = (e: EquipementMecha) => fiche(c, e.objet)?.famille ?? '';
  const fixes = c.famille.filter((f) => f.fixe).map((f) => ({ cle: f.id, famille: f.id, monte: montes.find((e) => famille(e) === f.id) ?? null }));
  const libres = montes.filter((e) => !fixes.some((f) => f.famille === famille(e)));
  const n = c.chassis.find((x) => x.id === m.chassis)?.libres ?? 0;
  return [...fixes, ...Array.from({ length: n }, (_, i) => ({ cle: `libre_${i}`, famille: null, monte: libres[i] ?? null }))];
}

/** Ce que la réserve peut mettre à cet emplacement. */
export function reserve(c: CatalogueExcavation, m: Mecha, p: Emplacement): EquipementMecha[] {
  const refuse = c.chassis.find((x) => x.id === m.chassis)?.refuse ?? [];
  return m.equipements.filter((e) => {
    const f = fiche(c, e.objet)?.famille ?? '';
    const fixe = !!c.famille.find((x) => x.id === f)?.fixe;
    return !e.monte && (p.famille ? f === p.famille : !fixe && !refuse.includes(f));
  });
}

/** Ce que coûte le niveau suivant ; rien au dernier. */
export const prixNiveau = (c: CatalogueExcavation, niveau: number): number | null =>
  niveau < c.niveau_max ? Math.round(c.niveau_base_tx * c.niveau_croissance ** (niveau - 1)) : null;
