// D1651 : l'étage en chantier et le mécha, tels que la page les montre. Les comptes viennent du serveur
// (crates/moteur/src/excavation.rs) ; ici, on les additionne pour les afficher.
import type { CatalogueExcavation } from '../types/CatalogueExcavation';
import type { EquipementMecha } from '../types/EquipementMecha';
import type { FicheMecha } from '../types/FicheMecha';
import type { Mecha } from '../types/Mecha';
import type { VueBase } from '../types/VueBase';
import { nombre, remplir } from './format';
import textes from '../textes/fr.json';

const t = textes.jeu.excavation;
export const ROCHE = 'roche_brute';
/** D1652 : ses châssis et ses équipements sont des objets de l'Entrepôt : « mecha_ », puis leur nom d'ici. */
export const OBJET = 'mecha_';
export const court = (objet: string): string => objet.slice(OBJET.length);
/** « 24 », « 7,2 » : pas de zéro après la virgule. */
const net = (v: number): string => nombre(v, Math.abs(v - Math.round(v)) < 0.05 ? 0 : 1);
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
    f.famille === 'navigation' ? remplir(u.navigation, { v: net(v * 2) })
    : f.famille === 'generateur' ? remplir(u.generateur, { v: net(v) })
    : f.famille === 'propulseur' ? remplir(u.propulseur, { v: net(v) })
    : f.famille === 'foreuse' ? remplir(u.foreuse, { v: net(v) })
    : f.famille === 'stockage' ? remplir(u.stockage, { v: Math.round(v), cubes: Math.round(v) * c.benne_par_place })
    : f.famille === 'combat' ? remplir(u.combat, { v: net(v), n: f.coups })
    : f.famille === 'structure' ? remplir(u.structure, { v: Math.round(v) })
    : f.sonar ? remplir(u.sonar, { v: net(v * 2) })
    : remplir(u.soudeur, { v: net(v) });
  return f.mw > 0 ? `${dit} · ${net(f.mw)}\u00a0MW` : dit;
}

/** Ce que vaut un châssis nu. Une case de mine fait deux mètres. */
export function phraseChassis(c: CatalogueExcavation, id: string): string {
  const x = c.chassis.find((q) => q.id === id);
  if (!x) return '';
  return [
    remplir(t.chassis_dit, { libres: x.libres, soute: nombre(x.soute), forage: net(x.forage), vitesse: Math.round(x.vitesse * 2 * 3.6) }),
    ...(x.armure ? [remplir(t.chassis_blindage, { v: `${x.armure > 0 ? '+' : '−'}${nombre(Math.abs(x.armure))}` })] : []),
    ...x.refuse.map((f) => remplir(t.chassis_refuse, { famille: nomFamille(f).toLowerCase() })),
  ].join(' · ');
}

/** Ce que fait un objet « mecha_… », neuf. */
export const phraseObjet = (c: CatalogueExcavation, objet: string): string => (fiche(c, court(objet)) ? phrase(c, court(objet), 1) : phraseChassis(c, court(objet)));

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

/** D2079 : ce qu'une fouille a donné : les cubes remontés par matière, les caisses ouvertes, les coups tirés, l'usure. */
export type Fouille = { m: number; cubes: Record<string, number>; caisses: string[]; coups: number; usure: number };

/** Ce que l'étage a donné jusqu'ici, pour comparer avant et après la fouille. */
export function releve(c: CatalogueExcavation, vue: VueBase, m: number) {
  const exc = vue.etat.excavation;
  const enCours = exc?.etage?.m === m ? exc.etage : null;
  const fe = c.etage.find((e) => e.m === m);
  // Le chantier a pu finir pendant la fouille : le compte est alors dans son bilan, en kg.
  const fini = exc?.dernier?.m === m ? exc.dernier.mecha : {};
  const kg = (id: string) => (id === ROCHE ? (fe?.kg_cube ?? 1) : (c.kg_minerai[id] ?? 1));
  const cubes = Object.fromEntries(MATIERES.map(([id]) => [id, enCours ? (vue.remonte[id] ?? 0) : Math.round((fini[id] ?? 0) / kg(id))]));
  return { cubes, caisses: enCours?.caisses ?? [], munitions: vue.etat.entrepot[c.munition] ?? 0, degats: exc?.mecha ? degats(c, exc.mecha, vue.maintenant) : 0, enCours: !!enCours };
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

/** Vrai si cet équipement va à cet emplacement du mécha. */
function convient(c: CatalogueExcavation, m: Mecha, p: Emplacement, equipement: string): boolean {
  const f = fiche(c, equipement)?.famille;
  if (!f) return false;
  if (p.famille) return f === p.famille;
  return !c.famille.find((x) => x.id === f)?.fixe && !c.chassis.find((x) => x.id === m.chassis)?.refuse.includes(f);
}
/** Ce que la réserve peut mettre à cet emplacement. */
export const reserve = (c: CatalogueExcavation, m: Mecha, p: Emplacement): EquipementMecha[] => m.equipements.filter((e) => !e.monte && convient(c, m, p, e.objet));

/** Ce que l'Entrepôt peut y mettre : les objets, chacun une fois. */
export const aMonter = (c: CatalogueExcavation, m: Mecha, p: Emplacement, stock: Partial<Record<string, number>>): string[] =>
  c.equipement.filter((e) => (stock[OBJET + e.id] ?? 0) >= 1 && convient(c, m, p, e.id)).map((e) => OBJET + e.id);

/** Les châssis de l'Entrepôt, autres que le sien. */
export const autresChassis = (c: CatalogueExcavation, m: Mecha, stock: Partial<Record<string, number>>): string[] =>
  c.chassis.filter((x) => x.id !== m.chassis && (stock[OBJET + x.id] ?? 0) >= 1).map((x) => OBJET + x.id);

/** L'emplacement où monter tout de suite un objet de l'Entrepôt : celui de sa famille, sinon le premier qui est vide. */
export const ouMonter = (c: CatalogueExcavation, m: Mecha, objet: string): Emplacement | undefined =>
  emplacements(c, m).find((p) => convient(c, m, p, court(objet)) && (p.famille || !p.monte));

/** Ce que coûte le niveau suivant ; rien au dernier. */
export const prixNiveau = (c: CatalogueExcavation, niveau: number): number | null =>
  niveau < c.niveau_max ? Math.round(c.niveau_base_tx * c.niveau_croissance ** (niveau - 1)) : null;
