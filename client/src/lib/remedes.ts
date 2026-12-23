// D1432 (P1c) : ce qui arrête un bâtiment, et le bouton qui le règle, réunis dans le bandeau de sa page. On agit sur
// place quand c'est possible (charger, vider), sinon le bouton mène là où ça se règle. Aucune règle ici : la cause vient
// du moteur (`Frein`, bilan de la Centrale), le geste est une action du jeu qui existe déjà.
import textes from '../textes/fr.json';
import type { Action } from '../types/Action';
import type { Combustible } from '../types/Combustible';
import type { Donnees } from '../types/Donnees';
import type { IdBatiment } from '../types/IdBatiment';
import type { VueBase } from '../types/VueBase';
import { accepte, dansBatiment, type Portrait, resteCommande, rochesEnAttente } from './batiments';
import { agir, enStock, lot, nomObjet } from './base.svelte';
import { cheminBatiment } from './ecrans';
import { aller } from './etat.svelte';
import { ligneEnMarche, ligneSauvee } from './faconneuse';
import { mw, nombre, poids, remplir } from './format';
import { selectionner } from './interface.svelte';
import { TUTO } from './visio.svelte';

const t = textes.jeu.page_batiment.remedes;
const noms: Record<string, { nom: string }> = textes.jeu.batiments;

export type Remede = { bouton: string; agir: () => void };

/** Mener au bâtiment où ça se règle, s'il est là (un bâtiment pas encore installé n'a pas de page). */
function mener(vue: VueBase, id: IdBatiment): Remede[] {
  return vue.batiments.some((b) => b.id === id && b.connecte)
    ? [{ bouton: remplir(t.ouvrir, { nom: noms[id].nom }), agir: () => aller(cheminBatiment(id)) }]
    : [];
}

/** La place qui reste dans le stockage d'un bâtiment, en kg. */
function place(vue: VueBase, id: IdBatiment): number {
  const entier = vue.batiments.find((b) => b.id === id)?.stockage;
  const s = entier?.entree ?? entier;
  return s ? Math.max(0, s.capacite_kg - s.poids_kg) : 0;
}

export function vider(id: IdBatiment): Remede {
  const partie = ['raffinerie', 'recycleur'].includes(id) ? ('sortie' as const) : null;
  return {
    bouton: textes.jeu.production.vider,
    agir: () => void agir({ type: 'vider', batiment: id, partie }, remplir(textes.jeu.production.vide_fait, { nom: noms[id].nom })),
  };
}

/** Tout le minerai de l'Entrepôt vers la Raffinerie (D1105), quand il y en a et qu'il reste de la place. D1522 : et celui
 *  qui est encore dans l'Excavation, vidée au passage : un clic au lieu de cinq, d'une page à l'autre. */
export function chargerMinerai(vue: VueBase, catalogue: Donnees): Remede[] {
  const roches = rochesEnAttente(vue, catalogue);
  // Pendant la prise en main, on apprend les deux gestes l'un après l'autre.
  const mine = vue.etat.tutoriel >= TUTO.LIBRE && roches.excavation >= 1;
  const kg = roches.entrepot + (mine ? roches.excavation : 0);
  if (kg < 1 || place(vue, 'raffinerie') < 1) return [];
  return [
    {
      bouton: remplir(mine && roches.entrepot < 1 ? t.charger_excavation : t.charger_minerai, { kg: poids(kg) }),
      agir: () =>
        void agir(
          lot([...(mine ? [{ type: 'vider', batiment: 'foreuse', partie: null } as Action] : []), { type: 'charger_minerai' }]),
          textes.jeu.inventaire.tout_charge,
        ),
    },
  ];
}

/** Les déchets de l'Entrepôt vers le Recycleur, ce que son stockage peut prendre. */
export function chargerDechets(vue: VueBase, catalogue: Donnees): Remede[] {
  const kg = Math.floor(Math.min(enStock(catalogue.production.recycleur.objet), place(vue, 'recycleur')));
  if (kg < 1) return [];
  return [
    {
      bouton: remplir(t.charger, { quoi: poids(kg) }),
      agir: () => void agir({ type: 'charger_recycleur', kg }, remplir(textes.jeu.fiche.donne_recycleur, { kg: poids(kg) })),
    },
  ];
}

/** Ce qui manque à la recette en cours et que l'Entrepôt possède : de quoi finir la commande, pas plus. */
function chargerRecette(vue: VueBase, catalogue: Donnees, id: 'assembleuse' | 'chantier' | 'faconneuse'): Remede[] {
  const p = catalogue.production;
  const choisie = vue.etat[id]?.recette;
  let voulus: { objet: string; quantite: number }[] = [];
  const reste = Math.max(1, resteCommande(vue, id));
  const rang = id === 'faconneuse' ? ligneEnMarche(vue) : null;
  if (rang !== null) {
    const m = ligneSauvee(vue, rang)?.montage;
    if (m) voulus = [{ objet: m.moule === 'lingot' ? `lingot_${m.metal}` : `coulee_${m.moule}_${m.metal}`, quantite: Infinity }];
  } else {
    const recette = (p[id].recette as { id: string; quantite: number; entrees: { objet: string; quantite: number }[] }[]).find((r) => r.id === choisie);
    voulus = (recette?.entrees ?? []).map((e) => ({
      objet: e.objet,
      quantite: Math.ceil((e.quantite * reste) / Math.max(1, recette!.quantite) - dansBatiment(vue, id, e.objet)),
    }));
  }
  const charges = voulus
    .map((v) => ({ objet: v.objet, quantite: Math.min(v.quantite, Math.floor(enStock(v.objet))) }))
    .filter((v) => v.quantite >= 1 && accepte(catalogue, id, v.objet));
  if (charges.length === 0 || place(vue, id) < 1) return [];
  const quoi =
    charges.length === 1 ? `${nombre(charges[0].quantite)} × ${nomObjet(charges[0].objet)}` : remplir(t.n_matieres, { n: charges.length });
  return [
    {
      bouton: remplir(t.charger, { quoi }),
      agir: () =>
        void agir(
          lot(charges.map((c): Action => ({ type: 'charger', batiment: id, ...c }))),
          remplir(t.charge_fait, { nom: noms[id].nom }),
        ),
    },
  ];
}

/** Le ou les boutons qui règlent ce qui freine ce bâtiment ; aucun quand rien ne peut le régler d'ici. */
export function remedes(vue: VueBase, catalogue: Donnees, id: IdBatiment, frein: string): Remede[] {
  switch (frein) {
    case 'rien_a_charger':
    case 'entree_manquante':
      if (id === 'raffinerie') {
        const charge = chargerMinerai(vue, catalogue);
        return charge.length > 0 ? charge : mener(vue, 'foreuse');
      }
      if (id === 'recycleur') return chargerDechets(vue, catalogue);
      if (id === 'fonderie') return mener(vue, 'raffinerie');
      if (id === 'assembleuse' || id === 'chantier' || id === 'faconneuse') {
        const charge = chargerRecette(vue, catalogue, id);
        return charge.length > 0 || id === 'chantier' ? charge : mener(vue, id === 'faconneuse' ? 'fonderie' : 'faconneuse');
      }
      return [];
    case 'stockage_plein':
      return [vider(id)];
    case 'entrepot_plein':
      // D1560 (Preda, 23/12) : aucun bouton de la base ne pousse vers les boutiques.
      return mener(vue, 'entrepot');
    case 'sans_energie':
      return mener(vue, 'centrale');
    case 'sans_cpu':
      return mener(vue, 'commandement');
    case 'etat_degrade':
      // D1625 : ce qui use la base se règle à sa source, le Chantier ne ferait que réparer en boucle.
      if (vue.bilan.cpu_utilise > vue.bilan.cpu_total) return mener(vue, 'commandement');
      if (vue.bilan.entrepot_surcharge_pct > 0) return mener(vue, 'entrepot');
      return id === 'chantier' ? [] : mener(vue, 'chantier');
    case 'plafond':
      return mener(vue, 'labo');
    default:
      return [];
  }
}

export type CauseCentrale = { titre: string; texte: string; grave: boolean; boutons: Remede[] };

/** B-CEN1 : pourquoi le courant manque à la Centrale, dans l'ordre où ça se règle : le combustible, sa coupure, la
 *  charge, puis seulement l'équipement. Rien si la base a son courant et que les chaudières brûlent. */
export function causeCentrale(vue: VueBase, ouvrir: (onglet: string) => void, surcharge = ''): CauseCentrale | null {
  const b = vue.bilan;
  const c = vue.etat.centrale;
  const net = b.centrale.net_mw + b.reseau_mw;
  const manque = b.demande_mw - net;
  const deficit = b.alimentation < 0.999;
  const effet = surcharge ? surcharge : deficit ? remplir(t.centrale_manque, { mw: nombre(manque, manque < 10 ? 1 : 0) }) : '';
  const aSec = b.centrale.lignes.findIndex((l) => l.chaudieres_a_sec > 0);
  const ligne = c.lignes[aSec];
  if (ligne && !ligne.combustible_coupe) {
    const ordre: Combustible[] = ligne.priorites ?? c.priorites;
    const combustible = ordre.find((x) => enStock(x) >= 1);
    const kg = combustible ? enStock(combustible) : 0;
    return {
      titre: t.centrale_a_sec,
      texte: [effet, combustible ? '' : textes.jeu.inventaire.sans_combustible].filter(Boolean).join(' '),
      grave: deficit,
      boutons: combustible
        ? [
            {
              bouton: remplir(t.charger, { quoi: `${poids(kg)} · ${nomObjet(combustible)}` }),
              agir: () => void agir({ type: 'ajouter_combustible', combustible, kg }, textes.jeu.centrale.charge_fait),
            },
          ]
        : [],
    };
  }
  if (!deficit) return null;
  if (c.lignes.some((l, i) => l.combustible_coupe && (b.centrale.lignes[i]?.vapeur_th ?? 0) <= 0)) {
    return { titre: t.centrale_coupe, texte: effet, grave: true, boutons: [{ bouton: t.voir_chaudieres, agir: () => ouvrir('chaudiere') }] };
  }
  if (c.mode === 'manuel' && c.charge_pct < 100) {
    return {
      titre: remplir(t.centrale_charge, { n: c.charge_pct }),
      texte: effet,
      grave: true,
      boutons: [{ bouton: textes.jeu.centrale.regler, agir: () => selectionner({ genre: 'puissance' }) }],
    };
  }
  return { titre: t.centrale_faible, texte: effet, grave: true, boutons: [{ bouton: t.voir_machines, agir: () => ouvrir('machines') }] };
}

/** D1414 : ce bâtiment est poussé au-delà de ses capacités : pourquoi, et ce que ça coûte ; vide sinon. */
export function texteSurcharge(vue: VueBase, portrait: Portrait): string {
  const tr = textes.jeu.reglage;
  const b = vue.bilan;
  const perte = b.surcharges[portrait.id] ?? 0;
  const causes: string[] = [];
  if (portrait.id === 'centrale' && b.demande_mw > b.centrale.net_mw + b.reseau_mw + 1e-9)
    causes.push(remplir(tr.trop_courant, { demande: mw(b.demande_mw), net: mw(b.centrale.net_mw + b.reseau_mw) }));
  if (portrait.id === 'commandement' && b.cpu_utilise > b.cpu_total) causes.push(remplir(tr.trop_cpu, { n: b.cpu_utilise, max: b.cpu_total }));
  const s = portrait.fiche.stockage;
  if (s && s.poids_kg > s.capacite_kg)
    causes.push(remplir(tr.trop_stock, { n: nombre(s.poids_kg / 1000, 1), max: nombre(s.capacite_kg / 1000, 1) }));
  return perte > 0 && causes.length > 0 ? remplir(tr.trop_effet, { causes: causes.join(' '), n: nombre(perte) }) : '';
}
