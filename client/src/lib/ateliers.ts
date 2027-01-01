// D1607 : ce que l'écran d'un atelier (Façonneuse, Assembleuse, Constructeur) lit dans les données du jeu : ses recettes, ce
// que la colonie possède, et d'où vient chaque matière. D1610 : à la Façonneuse, une recette est une pièce de son carnet de
// plans dans un métal (« plaque:alliage »).
import textes from '../textes/fr.json';
import type { Donnees } from '../types/Donnees';
import type { IdBatiment } from '../types/IdBatiment';
import type { LigneSauvee } from '../types/LigneSauvee';
import type { PieceLigne } from '../types/PieceLigne';
import type { RecetteFaconneuse } from '../types/RecetteFaconneuse';
import type { VueBase } from '../types/VueBase';
import { nomObjet, plansMontage, programmesBras } from './base.svelte';
import { cheminBatiment, CHEMIN_METROPOLE } from './ecrans';
import { monnaie } from './monnaie.svelte';
import { enParallele, facteurNiveau, ligneEnMarche, ligneSauvee, nbLignesFaconneuse, piecesParCoulee, PREFIXE, tempsCoulee } from './faconneuse';

export type Atelier = 'faconneuse' | 'assembleuse' | 'constructeur';
/** Les bâtiments qui ont une file de commandes et des consignes (D1607, D1610, D1611). */
export type AvecFile = Atelier | 'fonderie';
/** Une recette d'atelier ; à la Façonneuse, avec sa pièce, son métal et son plan (aucun : à monter). */
export type Fiche = RecetteFaconneuse & { piece?: PieceLigne; metal?: string; plan?: LigneSauvee | null };

/** Ce qui range des objets dans sa Sortie, que le joueur ramène à l'Entrepôt. */
const SORTIES: IdBatiment[] = ['raffinerie', 'fonderie', 'faconneuse', 'assembleuse', 'constructeur', 'chantier', 'fusionneur'];

/** Les recettes de l'atelier. À la Façonneuse, une par pièce, dans le métal choisi (`metaux`) ou celui qu'on a. */
export function recettesDe(c: Donnees, vue: VueBase, atelier: Atelier, metaux: Record<string, string> = {}): Fiche[] {
  if (atelier !== 'faconneuse') return c.production[atelier].recette;
  return c.faconneuse_lignes.piece.map((p) => {
    const fiches = p.metaux.map((m) => fichePiece(vue, p, m));
    return (
      fiches.find((f) => f.metal === metaux[p.id]) ??
      fiches.reduce((a, b) => (possede(vue, atelier, b.entrees[0].objet) > possede(vue, atelier, a.entrees[0].objet) ? b : a))
    );
  });
}

function fichePiece(vue: VueBase, p: PieceLigne, metal: string): Fiche {
  const plan = vue.etat.plans_faconneuse?.[p.id] ?? null;
  const moule = plan?.montage.moule ?? p.moule;
  return {
    id: `${p.id}:${metal}`,
    sortie: p.id,
    quantite: plan ? piecesParCoulee(plan) : 1,
    entrees: [{ objet: moule === 'lingot' ? `lingot_${metal}` : `coulee_${moule}_${metal}`, quantite: 1 }],
    rayon: p.metaux.includes('alliage') ? 'structure' : p.metaux.includes('cuivre') ? 'cuivre' : 'mecanique',
    piece: p,
    metal,
    plan,
  };
}

/** L'objet que donne une commande : `ligne:0` et `plaque:alliage` à la Façonneuse, une coulée à la Fonderie. */
export function sortieDe(c: Donnees, vue: VueBase, batiment: AvecFile, recette: string): string {
  if (batiment === 'faconneuse')
    return recette.startsWith(PREFIXE) ? (ligneSauvee(vue, Number(recette.slice(PREFIXE.length)))?.montage.piece ?? recette) : recette.split(':')[0];
  if (batiment === 'fonderie') return c.production.fonderie.recette.find((r) => r.id === recette)?.sortie ?? recette;
  return c.production[batiment].recette.find((r) => r.id === recette)?.sortie ?? recette;
}

/** Le nom d'une commande, avec le métal quand la pièce se fait en plusieurs. */
export function nomCommande(c: Donnees, vue: VueBase, batiment: AvecFile, recette: string): string {
  const sortie = sortieDe(c, vue, batiment, recette);
  if (batiment !== 'faconneuse') return nomObjet(sortie);
  const metal = recette.startsWith(PREFIXE) ? ligneSauvee(vue, Number(recette.slice(PREFIXE.length)))?.montage.metal : recette.split(':')[1];
  const plusieurs = (c.faconneuse_lignes.piece.find((p) => p.id === sortie)?.metaux.length ?? 1) > 1;
  const metaux: Record<string, string> = textes.jeu.faconneuse.metaux;
  return plusieurs && metal ? `${nomObjet(sortie)} · ${metaux[metal] ?? metal}` : nomObjet(sortie);
}

/** Combien de cet objet l'atelier a encore à faire : la commande en cours et la file. */
export function commande(c: Donnees, vue: VueBase, batiment: AvecFile, objet: string): number {
  const m = vue.etat[batiment];
  const suite = (m.suite ?? []).filter((x) => sortieDe(c, vue, batiment, x.recette) === objet).reduce((s, x) => s + x.quantite, 0);
  const stock = vue.etat.entrepot;
  const reste = (r: string | null | undefined, cle: string) => (r && sortieDe(c, vue, batiment, r) === objet ? (stock[cle] ?? 0) : 0);
  const lignes = batiment === 'faconneuse' ? (vue.etat.faconneuse_paralleles ?? []) : [];
  const enCours = lignes.reduce((s, l) => s + reste(l.recette, `faconneuse:#commande:${l.recette}`), reste(m.recette, `${batiment}:#commande`));
  return Math.ceil(suite + enCours - 1e-6);
}

/** Ce que prend un assemblage (ou une coulée) de cette commande, et ce qu'il donne. */
function entrees(c: Donnees, vue: VueBase, batiment: AvecFile, recette: string): { e: { objet: string; quantite: number }[]; donne: number } {
  const f = c.production.fonderie;
  if (batiment === 'fonderie') {
    const r = f.recette.find((x) => x.id === recette);
    return { e: r ? [{ objet: r.entree, quantite: r.kg ?? f.minerai_par_lingot }] : [], donne: 1 };
  }
  if (batiment !== 'faconneuse') {
    const r = c.production[batiment].recette.find((x) => x.id === recette);
    return { e: r?.entrees ?? [], donne: r?.quantite ?? 1 };
  }
  const l = recette.startsWith(PREFIXE) ? ligneSauvee(vue, Number(recette.slice(PREFIXE.length))) : null;
  const [id, metal] = l ? [l.montage.piece, l.montage.metal] : recette.split(':');
  const p = c.faconneuse_lignes.piece.find((x) => x.id === id);
  if (!p || !metal) return { e: [], donne: 1 };
  const fiche = fichePiece(vue, p, metal);
  return { e: fiche.entrees, donne: fiche.quantite };
}

/** D2079 (Preda, 01/01 : « je peux mettre en file 5 autres alors que je n'ai pas ces ressources ») : ce que la commande en cours
 *  et la file de cet atelier vont encore prendre de cet objet. */
export function promis(c: Donnees, vue: VueBase, batiment: AvecFile, objet: string): number {
  const m = vue.etat[batiment];
  const stock = vue.etat.entrepot;
  const besoin = (recette: string | null | undefined, reste: number): number => {
    if (!recette || reste <= 1e-6) return 0;
    const { e, donne } = entrees(c, vue, batiment, recette);
    return e.filter((x) => x.objet === objet).reduce((s, x) => s + x.quantite * (batiment === 'fonderie' ? reste : Math.ceil(reste / donne - 1e-6)), 0);
  };
  const lignes = batiment === 'faconneuse' ? (vue.etat.faconneuse_paralleles ?? []) : [];
  return (
    besoin(m.recette, m.quantite ? (stock[`${batiment}:#commande`] ?? 0) : 0) +
    lignes.reduce((s, l) => s + besoin(l.recette, stock[`faconneuse:#commande:${l.recette}`] ?? 0), 0) +
    (m.suite ?? []).reduce((s, x) => s + besoin(x.recette, x.quantite - (x.fait ?? 0)), 0)
  );
}

/** Ce que les commandes en file attendent pour partir : les objets dont l'Entrepôt n'a pas de quoi faire un seul assemblage. */
export function attentes(c: Donnees, vue: VueBase, batiment: AvecFile): string[] {
  const a = (o: string) => (vue.etat.entrepot[o] ?? 0) + (vue.etat.entrepot[`${batiment}:${o}`] ?? 0);
  const manques = (vue.etat[batiment].suite ?? []).flatMap((x) => entrees(c, vue, batiment, x.recette).e.filter((e) => a(e.objet) < e.quantite - 1e-6));
  return [...new Set(manques.map((e) => e.objet))];
}

/** Ce que l'atelier donne par assemblage (ou par coulée) pour sa commande en cours. */
export function parLot(c: Donnees, vue: VueBase, batiment: AvecFile): number {
  const recette = vue.etat[batiment]?.recette;
  if (!recette || batiment === 'fonderie') return 1;
  if (batiment === 'faconneuse') {
    const l = ligneEnMarche(vue) === null ? null : ligneSauvee(vue, ligneEnMarche(vue)!);
    return l ? piecesParCoulee(l) : 1;
  }
  return c.production[batiment].recette.find((r) => r.id === recette)?.quantite ?? 1;
}

/** D1610 : une ligne de la Façonneuse est au repos pendant que la principale produit. */
export function ligneLibre(vue: VueBase): boolean {
  const n = nbLignesFaconneuse(vue.etat.batiments.faconneuse?.niveau ?? 0);
  return Array.from({ length: n }, (_, i) => i).some((i) => i !== ligneEnMarche(vue) && !enParallele(vue, i));
}

/** Les assemblages qu'il faut pour cette quantité. */
export function lotsPour(r: RecetteFaconneuse, quantite: number): number {
  return Math.ceil(quantite / r.quantite - 1e-9);
}

/** Ce qui attend à la Sortie des autres bâtiments : [bâtiment, quantité]. */
export function auxSorties(vue: VueBase, objet: string, sauf: IdBatiment): [IdBatiment, number][] {
  return SORTIES.filter((b) => b !== sauf)
    .map((b): [IdBatiment, number] => [b, vue.batiments.find((x) => x.id === b)?.stockage?.sortie?.contenu[objet] ?? 0])
    .filter(([, q]) => q > 0.05);
}

/** Ce que l'atelier peut utiliser tout de suite : l'Entrepôt, ce qu'il contient déjà, les autres Sorties. */
export function possede(vue: VueBase, atelier: IdBatiment, objet: string): number {
  return (
    (vue.etat.entrepot[objet] ?? 0) +
    (vue.etat.entrepot[`${atelier}:${objet}`] ?? 0) +
    auxSorties(vue, objet, atelier).reduce((s, [, q]) => s + q, 0)
  );
}

/** Combien d'objets cette recette donnerait avec ce que la colonie possède et que l'atelier n'a pas déjà promis (D2079). */
export function faisables(c: Donnees, vue: VueBase, atelier: Atelier, r: Fiche): number {
  if (r.piece && !r.plan) return 0;
  const lots = Math.min(...r.entrees.map((e) => Math.floor(Math.max(0, possede(vue, atelier, e.objet) - promis(c, vue, atelier, e.objet)) / e.quantite + 1e-9)));
  return Number.isFinite(lots) ? Math.floor(lots * r.quantite + 1e-9) : 0;
}

/** Les bâtiments dont il faut d'abord ramener la Sortie pour faire `quantite` de cette recette. */
export function aRamener(vue: VueBase, atelier: IdBatiment, r: RecetteFaconneuse, quantite: number): IdBatiment[] {
  const lots = lotsPour(r, quantite);
  const liste = new Set<IdBatiment>();
  for (const e of r.entrees) {
    let manque = lots * e.quantite - (vue.etat.entrepot[e.objet] ?? 0) - (vue.etat.entrepot[`${atelier}:${e.objet}`] ?? 0);
    for (const [b, q] of auxSorties(vue, e.objet, atelier)) {
      if (manque <= 1e-6) break;
      liste.add(b);
      manque -= q;
    }
  }
  return [...liste];
}

/** Heures (réelles) pour un assemblage de cette recette, à la cadence actuelle de l'atelier. */
export function dureeLot(c: Donnees, vue: VueBase, atelier: Atelier, r: Fiche): number | null {
  if (atelier === 'faconneuse') return r.plan ? tempsCoulee(c, vue, r.plan).s / 3600 : null;
  const machine = vue.bilan.machines[atelier];
  if (!machine || machine.capacite_h <= 0) return null;
  // La cadence du bilan est celle du plan choisi : on la ramène à un assemblage ordinaire.
  const choisi = c.production[atelier].recette.find((x) => x.id === vue.etat[atelier]?.recette);
  return ((r.duree ?? 1) * partMontage(vue, atelier, r.id)) / (machine.capacite_h * (choisi?.duree ?? 1) * partMontage(vue, atelier, choisi?.id));
}

/** D1628, D1632 : ce que le plan de montage ou le programme des bras laisse du temps d'usine (1 : aucun, ou la Façonneuse). */
function partMontage(vue: VueBase, atelier: Atelier, recette?: string): number {
  if (!recette) return 1;
  return (atelier === 'constructeur' ? plansMontage(vue) : atelier === 'assembleuse' ? programmesBras(vue) : {})[recette]?.[0] ?? 1;
}

/** D1628 : secondes (réelles) d'un montage d'usine au Constructeur, sans plan ; à l'arrêt, celles de sa pleine cadence. */
export function dureeUsine(c: Donnees, vue: VueBase, recette: string): number {
  const r = c.production.constructeur.recette.find((x) => x.id === recette);
  if (!r) return 1;
  const lot = dureeLot(c, vue, 'constructeur', r as Fiche);
  if (lot !== null) return (lot / partMontage(vue, 'constructeur', recette)) * 3600;
  const p = c.production.constructeur;
  return ((r.duree ?? 1) / (p.base_par_h * facteurNiveau(c, p.par_niveau, Math.max(1, vue.etat.batiments.constructeur?.niveau ?? 1)))) * 3600;
}

/** Le meilleur rachat d'un objet en Métropole, en TX (0 : personne n'en veut). */
export function rachat(c: Donnees, objet: string): number {
  return c.metropole.article.filter((a) => a.objet === objet).reduce((m, a) => Math.max(m, a.vente ?? 0), 0);
}

/** `batiment` : l'atelier à ouvrir sur cette matière (lib/viser). */
export type Source = { nom: string; chemin?: string; recette?: string; batiment?: IdBatiment };


/** D'où vient cette matière : les ateliers qui la font, puis la Métropole. Les liens sont ceux du jeu. */
export function sources(c: Donnees, atelier: Atelier, objet: string): Source[] {
  const noms: Record<string, { nom: string }> = textes.jeu.batiments;
  const p = c.production;
  const liste: Source[] = [];
  const ajouter = (b: IdBatiment, recette?: string) => {
    if (!liste.some((s) => s.nom === noms[b].nom)) liste.push({ nom: noms[b].nom, chemin: cheminBatiment(b), recette, batiment: b });
  };
  const ici = atelier === 'faconneuse' ? undefined : p[atelier].recette.find((r) => r.sortie === objet);
  if (ici) ajouter(atelier, ici.id);
  for (const b of ['assembleuse', 'constructeur'] as const) if (p[b].recette.some((r) => r.sortie === objet)) ajouter(b);
  if (c.faconneuse_lignes.piece.some((x) => x.id === objet)) ajouter('faconneuse');
  if (p.fonderie.recette.some((r) => r.sortie === objet)) ajouter('fonderie');
  if (c.roches.roche.some((r) => r.sortie.some((s) => s.objet === objet)) || (p.raffinerie.matiere ?? []).some((m) => m.sortie.some((s) => s.objet === objet)))
    ajouter('raffinerie');
  if (/_2$/.test(objet)) ajouter('fusionneur');
  const vendu = c.metropole.article.find((a) => a.objet === objet && a.achat);
  if (vendu) {
    const compagnie = (textes.jeu.compagnies as Record<string, { nom: string }>)[vendu.compagnie]?.nom ?? vendu.compagnie;
    liste.push({ nom: `${compagnie} · ${vendu.achat} ${monnaie.sigle}`, chemin: CHEMIN_METROPOLE });
  }
  return liste;
}

const FILES: IdBatiment[] = ['fonderie', 'faconneuse', 'assembleuse', 'constructeur'];
/** Les bâtiments dont la page montre la bande « commande en cours, file, bras » (FileAtelier). */
export const aUneFile = (b: IdBatiment): b is AvecFile => FILES.includes(b);

/** Les ateliers dont la Sortie se range avant de lancer une chaîne (D1613). */
export const AVEC_SORTIE: IdBatiment[] = ['raffinerie', 'faconneuse', 'assembleuse', 'constructeur'];
