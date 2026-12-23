// D1124 : les lignes de la Façonneuse, côté interface (comme `moteur::faconneuse`) : combien de lignes, ce que donne une
// ligne sauvegardée, son temps par coulée, les machines et les moules du colon.
import type { Donnees } from '../types/Donnees';
import type { IdBatiment } from '../types/IdBatiment';
import type { LigneSauvee } from '../types/LigneSauvee';
import type { VueBase } from '../types/VueBase';

/** Le préfixe de la recette d'une ligne : `ligne:0` pour la première. */
export const PREFIXE = 'ligne:';

/** D1590 : ce que le niveau fait au débit d'une machine (comme `ReglesNiveaux::debit` du moteur). */
export function facteurNiveau(catalogue: Donnees, parNiveau: number, niveau: number): number {
  const { plein_jusqu_au: plein, part_ensuite: part } = catalogue.production.niveaux;
  return 1 + parNiveau * (Math.min(niveau, plein) - 1 + part * Math.max(0, niveau - plein));
}

/** D339, D341 : une ligne tous les 10 niveaux (niveau 1 : une ligne), 11 au plus. */
export function nbLignesFaconneuse(niveau: number): number {
  return Math.min(11, 1 + Math.floor(Math.max(0, niveau) / 10));
}

/** D1148 : les postes de coulée de la Fonderie, un par ligne de la Façonneuse ; sans Façonneuse, un seul. */
export function nbPostesFonderie(vue: VueBase): number {
  return vue.etat.installes.includes('faconneuse') ? nbLignesFaconneuse(vue.etat.batiments.faconneuse?.niveau ?? 0) : 1;
}

/** La ligne sauvegardée de rang `i`, ou rien. */
export function ligneSauvee(vue: VueBase, i: number): LigneSauvee | null {
  return vue.etat.lignes_faconneuse?.[i] ?? null;
}

/** Le rang de la ligne qui produit, ou rien (la Façonneuse fait un assemblage, ou rien). */
/** D1185 (Q-K281) : le CPU d'une ligne qui produit : 1 par machine qui travaille, ni les convoyeurs (tapis, pont, tuyau)
 *  ni la Poubelle (comme le moteur). */
export function cpuLigne(catalogue: Donnees, l: LigneSauvee): number {
  const compte = (k: string) => {
    const m = catalogue.faconneuse_lignes.machine.find((x) => x.id === k);
    return !!m && m.famille !== 'tapis' && m.famille !== 'poubelle' && m.id !== 'tuyau';
  };
  return l.montage.plan.grille.filter((c) => !c.de && compte(c.k)).length;
}

/** D1183 : le compteur de la commande d'une ligne en parallèle. */
export function cleCommandeLigne(n: number): string {
  return `faconneuse:#commande:${PREFIXE}${n}`;
}

/** D1183 : la ligne n tourne-t-elle en même temps que la principale (sa commande pas encore faite) ? */
export function enParallele(vue: VueBase, n: number): boolean {
  const m = (vue.etat.faconneuse_paralleles ?? []).find((x) => x.recette === `${PREFIXE}${n}`);
  return !!m && !(m.quantite && (vue.etat.entrepot[cleCommandeLigne(n)] ?? 0) <= 1e-9);
}

export function ligneEnMarche(vue: VueBase): number | null {
  const r = vue.etat.faconneuse.recette;
  return r?.startsWith(PREFIXE) ? Number(r.slice(PREFIXE.length)) : null;
}

/** Les pièces d'une coulée (un lingot), en moyenne sur le test. */
export function piecesParCoulee(l: LigneSauvee): number {
  const n = Object.values(l.mesures.produits).reduce((s: number, q) => s + (q ?? 0), 0);
  return n / Math.max(1, l.mesures.coulees);
}

/** D1183 : les pièces par heure de chaque ligne du bâtiment ; plusieurs peuvent tourner en même temps. */
export function piecesParLigne(vue: VueBase): number[] {
  const marche = ligneEnMarche(vue);
  return Array.from({ length: nbLignesFaconneuse(vue.etat.batiments.faconneuse?.niveau ?? 0) }, (_, i) => {
    const l = ligneSauvee(vue, i);
    if (!l) return 0;
    const machine =
      marche === i ? vue.bilan.machines.faconneuse : vue.bilan.lignes_paralleles.find((x) => x.recette === `${PREFIXE}${i}`)?.machine;
    return (machine?.debit_h ?? 0) * piecesParCoulee(l);
  });
}

/** Les débris d'une coulée, en kg (16 cubes = un lingot = 1 kg). */
export function debrisParCoulee(catalogue: Donnees, l: LigneSauvee): number {
  return l.mesures.cubes_perdus / Math.max(1, catalogue.faconneuse_lignes.cubes_coulee) / Math.max(1, l.mesures.coulees);
}

/** D356 : le temps d'une coulée, en secondes, et ses facteurs. */
export function tempsCoulee(catalogue: Donnees, vue: VueBase, l: LigneSauvee): { s: number; base: number; surface: number; niveau: number } {
  const base = catalogue.faconneuse_lignes.piece.find((p) => p.id === l.montage.piece)?.base_s ?? 10;
  const niv = Math.max(1, vue.etat.batiments.faconneuse?.niveau ?? 1);
  const surface = 1 + l.mesures.cases / 100;
  // D1626 : comme le moteur (faconneuse::vitesse_niveau).
  const niveau = 1 / facteurNiveau(catalogue, catalogue.production.faconneuse.par_niveau, niv);
  return { s: Math.max(0.1, base * surface * niveau * piecesParCoulee(l)), base, surface, niveau };
}

/** Le nom de la pièce, au pluriel (« Barres »). */
export function nomPieces(catalogue: Donnees, piece: string): string {
  return catalogue.faconneuse_lignes.piece.find((p) => p.id === piece)?.nom ?? piece;
}

/** Les machines du colon, par sorte : le stock de départ et celles rangées à l'Entrepôt (comme le moteur). */
/** D1610 : une machine ou un moule neuf qui attend encore à la Sortie de l'atelier qui l'a fabriqué. */
const FABRIQUENT: IdBatiment[] = ['assembleuse', 'constructeur'];
const enSortie = (vue: VueBase, b: IdBatiment, objet: string) => vue.batiments.find((x) => x.id === b)?.stockage?.sortie?.contenu[objet] ?? 0;
const aLaBase = (vue: VueBase, objet: string) => (vue.etat.entrepot[objet] ?? 0) + FABRIQUENT.reduce((s, b) => s + enSortie(vue, b, objet), 0);

/** Les Sorties à ranger pour que la Façonneuse ait toutes ses machines et ses moules. */
export function machinesARanger(catalogue: Donnees, vue: VueBase): IdBatiment[] {
  const objets = [...catalogue.faconneuse_lignes.machine.map((m) => `machine_${m.id}`), ...catalogue.faconneuse_lignes.moule.map((m) => `moule_${m.id}`)];
  return FABRIQUENT.filter((b) => objets.some((o) => enSortie(vue, b, o) >= 1 - 1e-6));
}

export function machinesDuColon(catalogue: Donnees, vue: VueBase): Record<string, number> {
  const depart = catalogue.faconneuse_lignes.stock.debutant ?? {};
  const stock: Record<string, number> = {};
  for (const m of catalogue.faconneuse_lignes.machine) {
    if (m.id === 'poubelle') continue;
    stock[m.id] = (depart[m.id] ?? 0) + Math.max(0, Math.floor(aLaBase(vue, `machine_${m.id}`) + 1e-6));
  }
  return stock;
}

/** Les machines libres pour la ligne `i` : celles du colon, moins celles posées sur ses autres lignes (D349). */
export function machinesLibres(catalogue: Donnees, vue: VueBase, i: number): Record<string, number> {
  const libres = machinesDuColon(catalogue, vue);
  (vue.etat.lignes_faconneuse ?? []).forEach((l, j) => {
    if (!l || j === i) return;
    for (const c of l.montage.plan.grille) if (!c.de && c.k in libres) libres[c.k] = Math.max(0, libres[c.k] - 1);
  });
  return libres;
}

/** Les moules du colon : le lingot, et ceux rangés à l'Entrepôt. */
export function moulesDuColon(catalogue: Donnees, vue: VueBase): string[] {
  return catalogue.faconneuse_lignes.moule.map((m) => m.id).filter((m) => m === 'lingot' || aLaBase(vue, `moule_${m}`) >= 1 - 1e-6);
}
