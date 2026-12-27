// D917 : l'état de chaque ligne d'un bâtiment à lignes (Excavation, Raffinerie, Chantier), partagé par le résumé
// « Fonctionnement » (ResumeLignes) et les onglets « Ligne N » de la page (point orange quand la ligne est à l'arrêt).
import { nomObjet } from './base.svelte';
import { enMaintenance, kgRobot, nombreLignes, placesMaintenance } from './batiments';
import { nombre, remplir } from './format';
import { besoins, ficheRation, ligneCuisine, lireBrouillon, mesurer, quantites } from './cuisine';
import { ligneSauvee, nomPieces, piecesParCoulee, piecesParLigne } from './faconneuse';

const piecesTexte = (n: number) => nombre(n, n % 1 ? 1 : 0);
import { TUTO } from './visio.svelte';
import textes from '../textes/fr.json';
import type { Donnees } from '../types/Donnees';
import type { IdBatiment } from '../types/IdBatiment';
import type { VueBase } from '../types/VueBase';

/** `a_part` : ce qu'elle fait ne se compte pas avec les autres lignes (l'équipe qui répare la base). */
export type RangeeLigne = { i: number; quoi: string; detail: string; kg: number; ton: 'vert' | 'orange' | 'neutre'; etat: string; unite?: string; a_part?: boolean };

/** Le stockage de l'Excavation est plein : plus rien n'en sort. */
export function excavationPleine(vue: VueBase): boolean {
  const s = vue.batiments.find((b) => b.id === 'foreuse')?.stockage;
  return !!s && s.capacite_kg > 0 && s.poids_kg >= s.capacite_kg - 1e-6;
}

/** Une rangée par ligne : ce qu'elle traite, son débit (kg/h), son état. */
export function rangeesLignes(catalogue: Donnees, vue: VueBase, batiment: IdBatiment): RangeeLigne[] {
  const t = textes.jeu.resume_lignes;
  const n = nombreLignes(catalogue, vue, batiment);
  const debit = vue.bilan.machines[batiment]?.debit_h ?? 0;
  if (batiment === 'foreuse') {
    const r = catalogue.production.foreuse;
    const niveau = vue.etat.batiments.foreuse?.niveau ?? 0;
    const parLigne = niveau === 0 ? r.places_niveau_0 : r.robots_par_case;
    const kg_h = (g: number) => kgRobot(catalogue, vue, g);
    const actifs = vue.bilan.robots_actifs;
    const nominal = vue.etat.foreuse.robots.slice(0, actifs).reduce((s, g) => s + kg_h(g), 0);
    const libre = vue.etat.tutoriel >= TUTO.LIBRE;
    // D1432 (B-EXC3) : une ligne arrêtée dit pourquoi : le stockage plein.
    const plein = excavationPleine(vue);
    // D1880 : la grande vis a sa rangée à elle.
    const duRobx = Math.max(0, debit - (vue.bilan.vis_kg_h ?? 0));
    return Array.from({ length: n }, (_, i) => {
      const robots = vue.etat.foreuse.robots.slice(i * parLigne, (i + 1) * parLigne);
      const kgNominal = robots.slice(0, Math.max(0, actifs - i * parLigne)).reduce((s, g) => s + kg_h(g), 0);
      const kg = nominal > 0 ? (duRobx * kgNominal) / nominal : 0;
      const source = vue.etat.foreuse.sources[i] ?? 'sous_sol';
      const arret = plein ? t.arret_plein : t.a_l_arret;
      return {
        i,
        quoi: source === 'sous_sol' ? (libre ? textes.jeu.mine.sources.sous_sol : nomObjet(catalogue.production.foreuse.objet)) : nomObjet(source),
        detail: remplir(t.robots, { n: robots.length, total: parLigne }),
        kg,
        ton: kg > 1e-6 ? 'vert' : robots.length > 0 ? 'orange' : 'neutre',
        etat: kg > 1e-6 ? t.en_production : robots.length > 0 ? arret : t.en_attente,
      };
    });
  }
  if (batiment === 'raffinerie') {
    const regles = catalogue.production.raffinerie;
    const chargees: string[] = [];
    if ((vue.etat.entrepot[regles.charge] ?? 0) > 1e-9) chargees.push(regles.entree);
    for (const [cle, q] of Object.entries(vue.etat.entrepot)) {
      if (!cle.startsWith('raffinerie:') || (q ?? 0) <= 1e-9) continue;
      const objet = cle.slice('raffinerie:'.length);
      // D1153 : une autre matière (le charbon) seulement si le joueur l'a chargée (elle est dans la file).
      const matiere = (regles.matiere ?? []).some((m) => m.entree === objet) && vue.etat.raffinerie.ordre.includes(objet);
      if (objet === regles.entree || catalogue.roches.roche.some((r) => r.id === objet) || matiere) chargees.push(objet);
    }
    // D1416 : dans l'ordre de la file du joueur, comme le moteur et la page des lignes.
    const ordre = vue.etat.raffinerie.ordre ?? [];
    const rang = (o: string) => (ordre.includes(o) ? ordre.indexOf(o) : Number.MAX_SAFE_INTEGER);
    chargees.sort((x, y) => rang(x) - rang(y));
    // Toutes les lignes travaillent dès qu'une matière est chargée (la ligne i prend la matière i modulo leur nombre).
    const parLigne = debit / Math.max(1, n);
    return Array.from({ length: n }, (_, i) => {
      const objet = chargees.length > 0 ? chargees[i % chargees.length] : null;
      const kg = objet && debit > 1e-6 ? parLigne : 0;
      return {
        i,
        quoi: objet ? nomObjet(objet) : t.rien_charge,
        detail: objet ? t.raffine : t.charge_aide,
        kg,
        ton: kg > 1e-6 ? 'vert' : objet ? 'orange' : 'neutre',
        etat: kg > 1e-6 ? t.en_production : objet ? t.a_l_arret : t.en_attente,
      };
    });
  }
  // D1124 : la Façonneuse, une ligne montée par le colon ; plusieurs peuvent produire en même temps (D1183).
  if (batiment === 'faconneuse') {
    const f = textes.jeu.faconneuse;
    const parLigne = piecesParLigne(vue);
    return Array.from({ length: n }, (_, i) => {
      const l = ligneSauvee(vue, i);
      const pieces = parLigne[i] ?? 0;
      return {
        i,
        quoi: l ? remplir(f.produit, { piece: nomPieces(catalogue, l.montage.piece), metal: (f.metaux_de as Record<string, string>)[l.montage.metal] ?? l.montage.metal }) : t.vide,
        detail: l
          ? remplir(f.par_coulee, {
              n: piecesTexte(piecesParCoulee(l)),
              pieces: (piecesParCoulee(l) < 2 ? nomObjet(l.montage.piece) : nomPieces(catalogue, l.montage.piece)).toLowerCase(),
            })
          : f.a_configurer,
        kg: pieces,
        ton: pieces > 1e-6 ? 'vert' : l ? 'neutre' : 'orange',
        etat: pieces > 1e-6 ? t.en_production : l ? f.prete : f.a_configurer_court,
        unite: f.unite,
      };
    });
  }
  // D1433 : la Cuisine, une recette par ligne, toutes en même temps.
  if (batiment === 'cuisine') {
    const c = textes.jeu.cuisine;
    const f = textes.jeu.faconneuse;
    return Array.from({ length: n }, (_, i) => {
      const { recette, serie } = ligneCuisine(vue, i);
      const x = recette ? mesurer(vue, recette) : null;
      const marche = !!serie && vue.bilan.regime_cuisine > 0;
      const vise = recette ?? lireBrouillon(vue, i);
      return {
        i,
        quoi: recette || vise.entrees.length ? nomObjet(serie?.objet ?? vise.ration) : t.vide,
        detail: recette && x ? remplir(c.par_fournee_court, { q: x.rations, prend: quantites(besoins(vue, recette).filter(([o]) => o in ficheRation(recette.ration).fournee)) }) : c.a_configurer,
        kg: serie && marche ? (serie.rations * 3600 * vue.bilan.regime_cuisine) / serie.duree_s : 0,
        ton: serie ? (marche ? 'vert' : 'orange') : recette ? 'neutre' : 'orange',
        etat: serie ? (marche ? t.en_production : c.attend) : recette ? f.prete : f.a_configurer_court,
        unite: c.unite,
      };
    });
  }
  // Le Chantier : un équipement par ligne ; seule la première presse travaille (PROVISOIRE, LignesChantier). D1558 : de
  // base, la ligne 1 porte l'équipe de ROBX qui répare la base ; les équipements suivent.
  const poses = vue.etat.modules?.chantier ?? [];
  const presse = poses.indexOf('presse');
  const maintenance = enMaintenance(vue);
  return Array.from({ length: n }, (_, i) => {
    if (maintenance && i === 0) {
      const equipe = vue.etat.commandement.maintenance.length;
      const travaille = equipe > 0 && (vue.etat.degats_pct > 1e-6 || vue.batiments.some((b) => b.corrompu));
      return {
        i,
        quoi: t.maintenance,
        detail: remplir(t.robots, { n: equipe, total: placesMaintenance(catalogue, vue) }),
        kg: equipe * catalogue.production.commandement.maintenance_pct_h,
        ton: travaille ? 'vert' : 'neutre',
        etat: travaille ? t.repare : equipe > 0 ? t.prete : t.en_attente,
        unite: t.pct_h,
        a_part: true,
      };
    }
    const rang = i - (maintenance ? 1 : 0);
    const objet = poses[rang] ?? null;
    const marche = objet === 'presse' && rang === presse && debit > 1e-6;
    return {
      i,
      quoi: objet ? nomObjet(objet) : t.vide,
      detail: objet ? t.equipement : t.installer,
      kg: marche ? debit : 0,
      ton: marche ? 'vert' : objet ? 'orange' : 'neutre',
      etat: marche ? t.en_production : objet ? t.a_l_arret : t.vide,
    };
  });
}
