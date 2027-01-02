// Le « portrait » de chaque bâtiment pour la vue Composant : statut, phrase d'état, chiffre clé,
// jauge. Tout est lu dans la vue calculée par le moteur ; ici on ne fait que choisir les mots.

import { effetModuleTir, effetTourelle, lireTourelle } from './tourelles';
import { lignesCuisine, VERBES } from './cuisine';
import { OBJET, phraseObjet } from './excavation';
import { facteurNiveau, ligneEnMarche, ligneSauvee, nbLignesFaconneuse, nomPieces, piecesParLigne } from './faconneuse';
import textes from '../textes/fr.json';
import type { Combustible } from '../types/Combustible';
import type { Donnees } from '../types/Donnees';
import type { IdBatiment } from '../types/IdBatiment';
import type { Ligne } from '../types/Ligne';
import type { Piece } from '../types/Piece';
import type { VueBase } from '../types/VueBase';
import type { VueBatiment } from '../types/VueBatiment';
import { arrivees } from './arrivees';
import { enStock, jeu, nomObjet } from './base.svelte';
import { vagueReperee } from './combat.svelte';
import { cheminBatiment, cheminFlotte, cheminVue } from './ecrans';
import { effetEquipier, ficheEquipier } from './equipage';
import { estA, ficheVaisseau, nomFlotte } from './flottes';
import { duree, mw, nombre, poids, remplir } from './format';
import type { Sorte } from './interface.svelte';
import { TUTO } from './visio.svelte';

const t = textes.jeu;
const freins: Record<string, string> = t.freins;

/** ok = rien à dire · travail = produit · attention / danger = à regarder. */
export type Statut = 'ok' | 'travail' | 'attention' | 'danger';

/** Couleurs d'un statut (maquette) : pastille, texte, liseré. */
export const TEINTES: Record<Statut, { point: string; texte: string; bord: string }> = {
  // D2041 : vert tourne, gris arrêté, orange à surveiller, rouge bloqué.
  ok: { point: 'transparent', texte: '#c9dbef', bord: 'rgba(255,255,255,0.08)' },
  travail: { point: '#5fe0a0', texte: '#9fdcff', bord: 'rgba(67,209,255,0.35)' },
  attention: { point: '#ffb547', texte: '#ffcf7a', bord: 'rgba(255,181,71,0.4)' },
  danger: { point: '#ff6b6b', texte: '#ff9a9a', bord: 'rgba(255,107,107,0.55)' },
};

/** Une machine à l'arrêt, sans que rien ne la bloque. */
export const ARRET = '#7f93ad';

export const ORDRE_FAMILLES = ['essentiel', 'logistique', 'production', 'industrie', 'craft', 'flottes', 'defense'];

export type Portrait = {
  id: IdBatiment;
  nom: string;
  famille: string;
  niveau: number;
  etat: number;
  statut: Statut;
  /** Phrase d'état sous le nom. */
  texte: string;
  /** Grand chiffre de la bannière, et son unité. */
  chiffre: string;
  unite: string;
  /** Jauge d'utilisation, de 0 à 100 (absente si elle n'a pas de sens). */
  usage: number | null;
  libelleUsage: string;
  /** Petite ligne sous le chiffre. */
  pied: string;
  fiche: VueBatiment;
  /** D917 : la phrase d'état ne dit que le niveau et la consommation : pas de ligne d'état sur la page. */
  banal?: boolean;
};

function tonnes(kg: number): string {
  return nombre(kg / 1000, 1);
}

function debitMachine(valeur: number): string {
  return nombre(valeur, valeur < 10 && valeur % 1 !== 0 ? 1 : 0);
}

export function portrait(vue: VueBase, catalogue: Donnees, fiche: VueBatiment): Portrait {
  const b = vue.bilan;
  const c = t.composant;
  const id = fiche.id;
  const commun = {
    id,
    nom: t.batiments[id].nom,
    famille: fiche.famille,
    niveau: fiche.niveau,
    etat: fiche.etat_pct,
    fiche,
  };

  // Pris par l'Essaim (D694) : à l'arrêt jusqu'à la reprise.
  if (fiche.corrompu) {
    return {
      ...commun,
      statut: 'danger',
      texte: c.corrompu_etat,
      chiffre: '0',
      unite: '%',
      usage: null,
      libelleUsage: c.consommation,
      pied: c.corrompu_pied,
    };
  }

  if (id === 'commandement') {
    return {
      ...commun,
      statut: b.cpu_utilise > b.cpu_total ? 'danger' : 'ok',
      texte: remplir(c.commandement_etat, {
        cpu: `${b.cpu_utilise} / ${b.cpu_total}`,
        personnel: `${vue.etat.commandement.personnel.length + vue.etat.commandement.baies.length} / ${vue.places.personnel}`,
      }),
      chiffre: `${b.cpu_utilise}/${b.cpu_total}`,
      unite: 'CPU',
      usage: b.cpu_total > 0 ? (b.cpu_utilise / b.cpu_total) * 100 : 0,
      libelleUsage: c.cpu_utilise,
      pied: c.cpu_pied,
    };
  }

  if (id === 'centrale') {
    const centrale = vue.etat.centrale;
    const deficit = b.alimentation < 0.999;
    const aSec = b.centrale.lignes.some((ligne) => ligne.chaudieres_a_sec > 0);
    const reglage = centrale.mode === 'auto' ? c.mode_auto : remplir(c.mode_manuel, { n: centrale.charge_pct });
    let texte = c.centrale_arret;
    if (deficit) {
      texte = remplir(c.centrale_deficit, { net: nombre(b.centrale.net_mw + b.reseau_mw), demande: nombre(b.demande_mw) });
    } else if (aSec) {
      texte = c.centrale_a_sec;
    } else if (b.centrale.combustible_kg_h > 0) {
      texte = remplir(c.centrale_marche, { kg: nombre(b.centrale.combustible_kg_h) });
    } else if (b.centrale.net_mw > 0) {
      texte = c.centrale_origine;
    }
    return {
      ...commun,
      etat: b.etat_centrale_pct,
      statut: deficit ? 'danger' : aSec || b.etat_centrale_pct < 90 ? 'attention' : 'ok',
      texte,
      chiffre: nombre(b.centrale.net_mw),
      unite: 'MW',
      usage: null,
      libelleUsage: c.production,
      pied: remplir(c.centrale_pied, { reglage, demande: nombre(b.demande_mw) }),
    };
  }

  if (id === 'entrepot') {
    const part = b.entrepot_capacite_kg > 0 ? b.entrepot_kg / b.entrepot_capacite_kg : 0;
    const trop = Math.max(0, b.entrepot_kg - b.entrepot_capacite_kg);
    let texte = c.entrepot_range;
    if (b.entrepot_bloque) texte = c.entrepot_sature;
    else if (trop > 0) texte = remplir(c.entrepot_surcharge, { trop: tonnes(trop) });
    else if (part >= 0.9) texte = c.entrepot_presque;
    return {
      ...commun,
      statut: b.entrepot_bloque ? 'danger' : trop > 0 || part >= 0.9 ? 'attention' : 'ok',
      texte,
      chiffre: `${tonnes(b.entrepot_kg)}/${tonnes(b.entrepot_capacite_kg)}`,
      unite: 'T',
      usage: part * 100,
      libelleUsage: c.remplissage,
      pied: trop > 0 ? remplir(c.entrepot_pied_trop, { trop: tonnes(trop) }) : c.entrepot_pied,
    };
  }

  if (id === 'spatioport') {
    const places = `${vue.etat.hangar.length}/${vue.places.vaisseaux}`;
    return {
      ...commun,
      statut: 'ok',
      texte: remplir(c.spatioport_etat, { places: `${vue.etat.hangar.length} / ${vue.places.vaisseaux}` }),
      chiffre: places,
      unite: c.unite_vaisseaux,
      usage: null,
      libelleUsage: '',
      pied: c.spatioport_pied,
    };
  }

  const machine = b.machines[id];
  if (machine) {
    const regles = catalogue.production;
    // D1607 : l'Assembleuse et le Constructeur comptent ce qu'ils assemblent, pas des kilos.
    const plan = id === 'assembleuse' || id === 'constructeur' ? regles[id].recette.find((r) => r.id === vue.etat[id].recette) : undefined;
    const pieces = id === 'faconneuse' || id === 'assembleuse' || id === 'constructeur';
    const unite = pieces ? c.unite_pieces : id === 'cuisine' ? textes.jeu.cuisine.unite.toUpperCase() : 'KG/H';
    // D1124 : une ligne de la Façonneuse compte ses coulées ; on montre ses pièces.
    const enLigne = id === 'faconneuse' ? ligneSauvee(vue, ligneEnMarche(vue) ?? -1) : null;
    const debit = debitMachine(enLigne ? piecesParLigne(vue).reduce((s, x) => s + x, 0) : machine.debit_h * (plan ? plan.quantite : 1));
    let quoi = t.batiments[id].nom;
    if (id === 'foreuse') {
      const n = vue.etat.foreuse.robots.length;
      quoi = remplir(n === 1 ? c.foreuse_marche_un : c.foreuse_marche, { n });
    } else if (id === 'raffinerie') {
      quoi = remplir(c.raffinerie_marche, { nom: nomObjet(regles.raffinerie.entree) });
    } else if (id === 'fonderie' || id === 'faconneuse') {
      const choisie = vue.etat[id].recette;
      const recette = regles[id].recette.find((r) => r.id === choisie);
      quoi = enLigne ? nomPieces(catalogue, enLigne.montage.piece) : recette ? nomObjet(recette.sortie) : c.sans_recette;
    } else if (plan) {
      quoi = nomObjet(plan.sortie);
    } else if (id === 'recycleur') {
      quoi = remplir(c.recycleur_marche, { nom: nomObjet(regles.recycleur.objet).toLowerCase() });
    }
    const frein = machine.frein;
    // V5 (16) : « Commande terminée » n'est plus un état à surveiller.
    const discret = frein === 'sans_recette' || frein === 'sans_robot' || frein === 'commande_finie';
    // D1558 : rien ne se fabrique au Chantier : c'est l'équipe de maintenance qui compte, pas une recette.
    if (id === 'chantier' && discret && machine.debit_h <= 0) {
      const n = vue.etat.commandement.maintenance.length;
      const degats = vue.etat.degats_pct;
      const v = textes.jeu.page_batiment.verdicts;
      return {
        ...commun,
        statut: n > 0 && degats >= 1 ? 'travail' : 'ok',
        texte: n === 0 ? v.chantier_sans_equipe : remplir(n === 1 ? v.chantier_equipe_un : v.chantier_equipe, { n }),
        chiffre: nombre(degats),
        unite: '%',
        usage: Math.min(100, degats),
        libelleUsage: c.degats,
        pied: c.degats,
      };
    }
    return {
      ...commun,
      statut:
        frein === null
          ? machine.debit_h > 0
            ? 'travail'
            : 'ok'
          : discret
            ? 'ok'
            : frein === 'entrepot_plein' || frein === 'sans_energie'
              ? 'danger'
              : 'attention',
      texte:
        frein === null
          ? quoi
          : machine.debit_h > 0
            ? `${quoi} · ${texteFrein(vue, catalogue, id, frein)}`
            : texteFrein(vue, catalogue, id, frein),
      chiffre: debit,
      unite,
      usage: machine.capacite_h > 0 ? (machine.debit_h / machine.capacite_h) * 100 : 0,
      libelleUsage: id === 'foreuse' ? c.extraction : c.utilisation,
      // Sous le grand chiffre : ce qu'il mesure (l'état est déjà dans la phrase du statut, D548).
      pied: id === 'foreuse' ? c.extraction : c.production,
    };
  }

  // Le Chantier raccourcit les améliorations de toute la base (D546).
  if (id === 'chantier') {
    const r = catalogue.batiments.regles;
    const n = fiche.niveau * r.chantier_vitesse_par_niveau * 100;
    return {
      ...commun,
      statut: 'ok',
      texte: remplir(c.autre_etat, { n: fiche.niveau, mw: mw(fiche.consommation_mw) }),
      banal: true,
      chiffre: nombre(fiche.consommation_mw, fiche.consommation_mw % 1 === 0 ? 0 : 1),
      unite: 'MW',
      usage: null,
      libelleUsage: c.consommation,
      pied: remplir(t.stockage.chantier, { n: nombre(n) }),
    };
  }

  // Bâtiments dont le rôle arrive avec les prochains jalons (carte, flottes, craft, combat).
  return {
    ...commun,
    statut: 'ok',
    texte: remplir(c.autre_etat, { n: fiche.niveau, mw: mw(fiche.consommation_mw) }),
    banal: true,
    chiffre: nombre(fiche.consommation_mw, fiche.consommation_mw % 1 === 0 ? 0 : 1),
    unite: 'MW',
    usage: null,
    libelleUsage: c.consommation,
    pied: c.role_a_venir,
  };
}

export function portraits(vue: VueBase, catalogue: Donnees): Portrait[] {
  // Un bâtiment pas encore reconnecté (prise en main, D524) n'apparaît pas.
  // D913 (Preda) : la Tour de drones est retirée de l'interface pour l'instant.
  return vue.batiments.filter((fiche) => fiche.connecte && fiche.id !== 'tour_drones').map((fiche) => portrait(vue, catalogue, fiche));
}

export function nomFamille(famille: string): string {
  const noms: Record<string, string> = t.familles;
  return noms[famille] ?? famille;
}

/** Les bâtiments rangés par famille, dans l'ordre de la bannière. */
export function parFamille(liste: Portrait[]): { famille: string; nom: string; batiments: Portrait[] }[] {
  return ORDRE_FAMILLES.map((famille) => ({
    famille,
    nom: nomFamille(famille),
    batiments: liste.filter((p) => p.famille === famille),
  })).filter((groupe) => groupe.batiments.length > 0);
}

/** Couleur d'un pourcentage d'état (maquette) : bleu, orange, rouge. */
export function couleurEtat(pct: number): string {
  return pct >= 90 ? '#43d1ff' : pct >= 60 ? '#ffb547' : '#ff6b6b';
}

// --- À faire ---------------------------------------------------------------------------------

/** `cle` : la situation (D1171), quand le texte change avec ses chiffres ; sinon le texte lui-même. */
export type Alerte = {
  texte: string;
  grave: boolean;
  vers: string;
  action: string;
  cle?: string;
  /** D1432 : ce que cette cause entraîne, écrit dessous plutôt que compté à part. */
  suite?: string;
};

/** D1435 : les munitions des tourelles posées que le Périmètre n'a pas pour un combat. */
export function munitionsManquantes(vue: VueBase): string[] {
  return munitionsDuCombat(vue).filter((m) => m.a < m.kg - 1e-6).map((m) => m.objet);
}

/** D1543 : ce que les tourelles posées tirent dans un combat, et ce que le Périmètre en a. */
export function munitionsDuCombat(vue: VueBase): { objet: string; kg: number; a: number }[] {
  const c = jeu.catalogue!;
  const dedans = vue.batiments.find((b) => b.id === 'perimetre')?.stockage?.contenu ?? {};
  const besoins = new Map<string, number>();
  for (const o of vue.etat.tourelles) {
    const f = lireTourelle(c, o)?.famille.id;
    if (f) besoins.set(`munitions_${f}`, (besoins.get(`munitions_${f}`) ?? 0) + c.flottes.tourelles.munitions_kg);
  }
  return [...besoins].map(([objet, kg]) => ({ objet, kg, a: dedans[objet] ?? 0 }));
}

/** D1522 : les roches que la Raffinerie peut traiter, en kg : à l'Entrepôt, et encore dans le stockage de l'Excavation. */
export function rochesEnAttente(vue: VueBase, catalogue: Donnees): { entrepot: number; excavation: number } {
  const roches = catalogue.objets.objet.filter((o) => o.categorie === 'roche' && accepte(catalogue, 'raffinerie', o.id));
  const mine = vue.batiments.find((x) => x.id === 'foreuse' && x.connecte)?.stockage?.contenu ?? {};
  const kg = (stock: Partial<Record<string, number>>) => roches.reduce((n, o) => n + (stock[o.id] ?? 0) * o.poids_kg, 0);
  return { entrepot: kg(vue.etat.entrepot), excavation: kg(mine) };
}

/** D1524 : en dessous, l'autonomie de la Centrale mérite un coup d'œil avant de partir : elle ne passera pas la nuit. */
export const AUTONOMIE_COURTE_H = 12;

/** D1524 : ce que l'Entrepôt peut encore donner à la Centrale, dans l'ordre où elle brûle. Trop peu ne compte pas, et le
 *  carburant non plus : c'est celui des véhicules, il se brûle depuis la page de la Centrale, en le voulant. */
export function combustibleEnReserve(vue: VueBase): { combustible: Combustible; kg: number } | null {
  const place = Math.max(0, vue.bilan.capacite_combustible_kg - vue.bilan.stock_combustible_kg);
  const minimum = vue.bilan.capacite_combustible_kg * 0.02;
  const combustible = vue.etat.centrale.priorites.find((c) => c !== 'carburant' && enStock(c) >= minimum);
  return combustible === undefined || place < 1 ? null : { combustible, kg: Math.floor(Math.min(enStock(combustible), place)) };
}

/** D1543 : dans combien de secondes un cargo apporte du combustible à l'Entrepôt ; aucun : rien en route. */
function combustibleEnRoute(vue: VueBase): number | null {
  const brule: string[] = vue.etat.centrale.priorites.filter((c) => c !== 'carburant');
  const arrivees = vue.etat.commandes
    .filter((c) => c.achat && (c.lignes.length > 0 ? c.lignes : [c]).some((l) => brule.includes(l.objet)))
    .map((c) => c.arrivee - vue.maintenant);
  return arrivees.length > 0 ? Math.max(0, Math.min(...arrivees)) : null;
}

/** L'Excavation n'a plus de place : tout s'y arrête. */
export function excavationPleine(vue: VueBase): boolean {
  const s = vue.batiments.find((b) => b.id === 'foreuse')?.stockage;
  return !!s && s.capacite_kg > 0 && s.poids_kg >= s.capacite_kg - 1e-6;
}

/** D2041 : ce qui fait vraiment baisser l'état de la base, et où le régler : un bâtiment poussé trop loin (il pèse six fois),
 *  les dégâts, puis l'usure. */
export function causeEtat(vue: VueBase): { ou: IdBatiment; cause: string } {
  const b = vue.bilan;
  const c = t.alertes.etat_causes;
  const surcharge = (Object.entries(b.surcharges) as [IdBatiment, number][]).sort((x, y) => y[1] - x[1])[0];
  if (surcharge && surcharge[1] >= vue.etat.degats_pct) {
    const [ou] = surcharge;
    if (ou === 'centrale' && b.alimentation < 0.999) return { ou, cause: c.courant };
    if (ou === 'commandement') return { ou, cause: remplir(c.cpu, { n: b.cpu_utilise, max: b.cpu_total }) };
    return { ou, cause: remplir(c.stock, { nom: t.batiments[ou].nom }) };
  }
  if (vue.etat.degats_pct >= 1) return { ou: 'chantier', cause: c.degats };
  const pire = vue.batiments.filter((x) => x.connecte).sort((x, y) => x.etat_pct - y.etat_pct)[0];
  return pire ? { ou: pire.id, cause: remplir(c.usure, { nom: t.batiments[pire.id].nom, pct: nombre(pire.etat_pct) }) } : { ou: 'chantier', cause: c.degats };
}

export function alertes(vue: VueBase): Alerte[] {
  const b = vue.bilan;
  const a = t.alertes;
  const liste: Alerte[] = [];
  // D1560 (Preda, 23/12) : aucun bouton de la base ne pousse vers les boutiques.
  const ravitailler = { vers: cheminBatiment('centrale'), action: t.batiments.centrale.nom };
  const centrale = cheminBatiment('centrale');
  const route = combustibleEnRoute(vue);
  const enRoute = route === null ? undefined : remplir(a.combustible_en_route, { temps: duree(route) });
  const aSec = b.centrale.lignes.some((ligne) => ligne.chaudieres_a_sec > 0);
  const manque =
    b.alimentation < 0.999
      ? remplir(a.energie, {
          net: nombre(b.centrale.net_mw + b.reseau_mw),
          demande: nombre(b.demande_mw),
          part: nombre(b.alimentation * 100),
        })
      : undefined;
  if (aSec) {
    // D1432 : une seule cause, une seule ligne : le courant manque parce que la Centrale est à sec.
    liste.push({ texte: a.combustible_vide, grave: true, ...ravitailler, suite: enRoute ?? manque });
  } else if (b.autonomie_h !== undefined && b.autonomie_h < (vue.etat.tutoriel >= TUTO.LIBRE ? AUTONOMIE_COURTE_H : 2)) {
    liste.push({
      cle: 'combustible_bas',
      texte: remplir(a.combustible_bas, { duree: duree(b.autonomie_h * 3600) }),
      suite: enRoute,
      grave: false,
      ...ravitailler,
    });
  }
  if (manque && !aSec) {
    liste.push({
      cle: 'energie',
      texte: manque,
      grave: true,
      vers: centrale,
      action: t.batiments.centrale.nom,
    });
  }
  if (b.entrepot_bloque) {
    liste.push({ texte: a.entrepot_bloque, grave: true, vers: cheminBatiment('entrepot'), action: a.ranger });
  } else if (b.entrepot_surcharge_pct > 0) {
    liste.push({ texte: a.entrepot_surcharge, grave: false, vers: cheminBatiment('entrepot'), action: a.ranger });
  }
  // D1475 : tous les robots tournent ; ce qui dépasse le CPU use le Commandement et ralentit toute la colonie.
  if (b.cpu_utilise > b.cpu_total && vue.etat.tutoriel >= TUTO.LIBRE) {
    liste.push({
      texte: remplir(a.cpu_depasse, { n: b.cpu_utilise - b.cpu_total }),
      grave: true,
      vers: cheminBatiment('commandement'),
      action: t.batiments.commandement.nom,
    });
  }
  for (const fiche of vue.batiments) {
    if (!fiche.corrompu) continue;
    liste.push({
      cle: `corrompu:${fiche.id}`,
      texte: remplir(a.corrompu, { nom: t.batiments[fiche.id].nom }),
      grave: true,
      vers: cheminBatiment(fiche.id),
      action: a.reprendre,
    });
  }
  // D1543, D1558 : ce qui répare vraiment : l'équipe du Chantier (toute seule), ou la colonie.
  const reparation = vue.etat.commandement.maintenance.length === 0 ? a.se_repare : a.equipe_y_va;
  const vague = vagueReperee(vue);
  if (vague) {
    liste.push({
      cle: 'vague',
      // D1588 : le nid qu'il a réveillé avec la toxine.
      texte: remplir(vague.toxine ? a.vague_toxine : a.vague, { temps: duree(vague.arrivee - vue.maintenant) }),
      grave: true,
      vers: cheminBatiment('perimetre'),
      action: t.batiments.perimetre.nom,
    });
  }
  // D1435 : les tourelles tirent les munitions du Périmètre ; sans, la base est sans défense.
  const sansMunitions = vue.etat.tutoriel >= TUTO.LIBRE ? munitionsManquantes(vue) : [];
  if (sansMunitions.length > 0) {
    liste.push({
      cle: 'munitions',
      texte: remplir(a.munitions, { noms: sansMunitions.map((m) => nomObjet(m)).join(', ') }),
      grave: false,
      vers: cheminBatiment('perimetre'),
      action: t.batiments.perimetre.nom,
    });
  }
  // D1416 : les dégâts reçus, à part : c'est la maintenance du Chantier qui les répare, pas un réglage de bâtiment.
  const degats = vue.etat.degats_pct;
  if (vue.etat.tutoriel >= TUTO.LIBRE && degats >= 1) {
    liste.push({
      cle: 'degats',
      texte: remplir(a.degats, { pct: nombre(degats) }),
      suite: reparation,
      grave: degats >= 25,
      vers: cheminBatiment('chantier'),
      action: t.batiments.chantier.nom,
    });
  }
  // D1543 : une flotte rentrée avec un véhicule abîmé d'un quart : elle se répare depuis sa page (D604).
  if (vue.etat.tutoriel >= TUTO.LIBRE) {
    vue.etat.flottes.forEach((f, i) => {
      const pire = Math.max(0, ...f.vaisseaux.filter((v) => !ficheVaisseau(v.modele)?.unite).map((v) => v.degats_pct));
      if (pire < 25 || !estA(f, vue.base)) return;
      liste.push({
        cle: `vehicules_abimes:${i}`,
        texte: remplir(a.vehicules_abimes, { nom: nomFlotte(vue, i), pct: nombre(pire) }),
        grave: false,
        vers: cheminFlotte(i),
        action: nomFlotte(vue, i),
      });
    });
  }
  if (b.etat_base_pct < 60) {
    const { ou, cause } = causeEtat(vue);
    liste.push({
      cle: 'etat_bas',
      texte: remplir(a.etat_bas, { pct: nombre(b.etat_base_pct), cause }),
      suite: b.etat_base_pct < 50 ? a.etat_bloque : undefined,
      grave: b.etat_base_pct < 50,
      vers: cheminBatiment(ou),
      action: t.batiments[ou].nom,
    });
  }
  // D2002 : l'Excavation pleine s'arrête, vis comprise.
  if (vue.etat.tutoriel >= TUTO.LIBRE && excavationPleine(vue)) {
    liste.push({
      cle: 'excavation_pleine',
      texte: a.excavation_pleine,
      grave: false,
      vers: cheminBatiment('foreuse'),
      action: t.batiments.foreuse.nom,
    });
  }
  // D2090 : tant que la première mine n'est pas libre, la colonie n'a que sa Vis de forage.
  if (vue.etat.tutoriel >= TUTO.LIBRE && (vue.etat.tranchees?.mines ?? []).length > 0 && minesVidees(jeu.catalogue!, vue) === 0) {
    liste.push({
      cle: 'premiere_mine',
      texte: a.premiere_mine,
      grave: false,
      vers: cheminBatiment('perimetre'),
      action: t.batiments.perimetre.nom,
    });
  }
  // D1522 : la Raffinerie est à l'arrêt et au moins une heure de travail l'attend (moins, ce serait du bruit).
  const raffinerie = b.machines.raffinerie;
  if (vue.etat.tutoriel >= TUTO.LIBRE && raffinerie?.frein === 'rien_a_charger') {
    const roches = rochesEnAttente(vue, jeu.catalogue!);
    const kg = roches.entrepot + roches.excavation;
    if (raffinerie.capacite_h > 0 && kg >= raffinerie.capacite_h) {
      liste.push({
        cle: 'raffinerie_attend',
        texte: remplir(a.raffinerie_attend, { kg: poids(kg) }),
        grave: false,
        vers: cheminBatiment('raffinerie'),
        action: t.batiments.raffinerie.nom,
      });
    }
  }
  // D1747 : ce que des alliés ont déposé attend une réponse au Quai.
  for (const p of vue.etat.depots ?? []) {
    liste.push({
      cle: `depot:${p.base}`,
      texte: remplir(t.depots.a_faire, { nom: p.de }),
      grave: false,
      vers: cheminBatiment('quai'),
      action: t.batiments.quai.nom,
    });
  }
  // D1521 : une flotte arrivée attend un geste : sans cette ligne, l'accueil disait « Rien à signaler ».
  for (const x of arrivees(vue)) {
    liste.push({
      cle: `arrivee:${x.numero}`,
      texte: x.texte,
      grave: false,
      vers: cheminVue('planete', { genre: 'flotte', numero: x.numero }),
      action: a.carte,
    });
  }
  // D1432 : l'attaque d'abord, puis ce qui est grave.
  const rang = (x: Alerte) => (x.cle === 'vague' ? 0 : x.grave ? 1 : 2);
  return liste.sort((x, y) => rang(x) - rang(y));
}

// --- Emplacements des bâtiments (ROBX, personnel, baies) --------------------------------------

export type Groupe = {
  generation: number;
  nombre: number;
  nom: string;
  detail: string;
  /** Vrai : ne peut pas être retiré (les humains du Commandement). */
  fixe: boolean;
  alerte?: string;
};

export type Rangee = {
  sorte: Sorte;
  titre: string;
  aide: string;
  occupes: number;
  total: number;
  groupes: Groupe[];
};

function grouper(
  generations: number[],
  nom: (generation: number) => string,
  detail: (generation: number) => string,
  fixe: (generation: number) => boolean,
): Groupe[] {
  const comptes = new Map<number, number>();
  for (const generation of generations) comptes.set(generation, (comptes.get(generation) ?? 0) + 1);
  return [...comptes.entries()]
    .sort((x, y) => x[0] - y[0])
    .map(([generation, n]) => ({
      generation,
      nombre: n,
      nom: nom(generation),
      detail: detail(generation),
      fixe: fixe(generation),
    }));
}

/** Ce que compte la cadence d'un bâtiment : des kg, des coulées ou des pièces à la Façonneuse, des assemblages aux ateliers à plans. */
export function uniteCadence(vue: VueBase, id: IdBatiment): string {
  const t = textes.jeu.reglage;
  if (id === 'faconneuse') return ligneEnMarche(vue) !== null ? t.unite_coulees : t.unite_pieces;
  return ['assembleuse', 'constructeur', 'chantier'].includes(id) ? t.unite_assemblages : 'kg/h';
}

/** D1557 : ce que tire un ROBX de cette génération au niveau de l'Excavation (comme `facteur_niveau` du moteur). */
export function kgRobot(catalogue: Donnees, vue: VueBase | null, generation: number): number {
  const r = catalogue.production.foreuse;
  const niveau = vue?.etat.batiments.foreuse?.niveau ?? 0;
  const facteur = niveau === 0 ? r.part_niveau_0 : facteurNiveau(catalogue, r.robot_par_niveau, niveau);
  return (r.robx[generation - 1]?.kg_h ?? 0) * facteur;
}

/** Ce qu'apporte un objet posé : « 25 kg/h · 1 GPU · 3 MW », « +4 CPU »… */
export function apport(catalogue: Donnees, sorte: Sorte, generation: number): string {
  const regles = catalogue.production;
  const p = t.production;
  if (sorte === 'robots') {
    const robx = regles.foreuse.robx[generation - 1];
    return robx ? remplir(p.robot_fiche, { kg: nombre(kgRobot(catalogue, jeu.vue, generation)), mw: nombre(robx.mw) }) : '';
  }
  if (sorte === 'baies') {
    return `${remplir(p.donne_cpu, { n: regles.commandement.baie_cpu[generation - 1] ?? 0 })} · ${mw(regles.commandement.baie_mw)}`;
  }
  const cpu = generation === 0 ? regles.commandement.humain_cpu : (regles.commandement.androide_cpu[generation - 1] ?? 0);
  return remplir(p.donne_cpu, { n: cpu });
}

/** La racine d'objet d'une sorte d'emplacement : « robx », « baie », « androide ». */
export const RACINE: Record<Sorte, string> = { robots: 'robx', baies: 'baie', personnel: 'androide' };

export function nomPose(sorte: Sorte, generation: number): string {
  if (sorte === 'personnel' && generation === 0) return nomObjet('humain');
  return nomObjet(`${RACINE[sorte]}_${generation}`);
}

export function rangees(vue: VueBase, catalogue: Donnees, id: IdBatiment): Rangee[] {
  const p = t.production;
  if (id === 'foreuse') {
    const robots = vue.etat.foreuse.robots;
    const groupes = grouper(
      robots,
      (g) => nomPose('robots', g),
      (g) => apport(catalogue, 'robots', g),
      () => false,
    );
    return [
      {
        sorte: 'robots',
        titre: p.robots,
        aide: '',
        occupes: robots.length,
        total: vue.places.robots,
        groupes,
      },
    ];
  }
  if (id === 'commandement') {
    const { personnel, baies } = vue.etat.commandement;
    // D1475 : les mêmes places pour les opérateurs et les baies de calcul.
    return [
      {
        sorte: 'personnel',
        titre: p.personnel,
        aide: p.cpu_aide,
        occupes: personnel.length + baies.length,
        total: vue.places.personnel,
        groupes: grouper(
          personnel,
          (g) => nomPose('personnel', g),
          (g) => apport(catalogue, 'personnel', g),
          (g) => g === 0,
        ),
      },
      ...(baies.length > 0
        ? [
            {
              sorte: 'baies' as const,
              titre: p.baies,
              aide: p.cpu_aide,
              occupes: baies.length,
              total: baies.length,
              groupes: grouper(
                baies,
                (g) => nomPose('baies', g),
                (g) => apport(catalogue, 'baies', g),
                () => false,
              ),
            },
          ]
        : []),
    ];
  }
  return [];
}

/** Le bâtiment où se pose une catégorie d'objet (aucun : il reste à l'Entrepôt). */
export function destination(categorie: string): IdBatiment | null {
  if (categorie === 'robot' || categorie === 'mecha') return 'foreuse';
  if (categorie === 'baie' || categorie === 'personnel' || categorie === 'ia') return 'commandement';
  if (categorie === 'combustible' || categorie === 'equipement' || categorie === 'outil') return 'centrale';
  if (categorie === 'vaisseau') return 'spatioport';
  if (categorie === 'defense') return 'perimetre';
  return null;
}

// --- Ce que fait un objet ---------------------------------------------------------------------

/** La sorte d'emplacement d'un objet « robx_2 », « baie_1 », « androide_3 » (aucune sinon). */
export function sorteDe(objet: string): { sorte: Sorte; generation: number } | null {
  const trouve = /^(robx|baie|androide)_(\d)$/.exec(objet);
  if (!trouve) return null;
  const sorte = (Object.keys(RACINE) as Sorte[]).find((cle) => RACINE[cle] === trouve[1]);
  return sorte ? { sorte, generation: Number(trouve[2]) } : null;
}

/** Capacité d'un équipement de Centrale : « 50 m³/h · 2 MW », « 40 t/h »… */
export function capacitePiece(catalogue: Donnees, piece: Piece, generation: number): string {
  const g = catalogue.centrale.generation[generation];
  if (!g) return '';
  if (piece === 'pompe') return `${nombre(g.pompe_m3h)} m³/h · ${mw(g.pompe_mw)}`;
  if (piece === 'chaudiere') return `${nombre(g.chaudiere_m3h)} m³/h → ${nombre(g.chaudiere_m3h * g.vapeur_par_m3)} t/h`;
  return `${nombre(g.turbine_th)} t/h · ${nombre(g.mw_par_th, 1)} MW/t`;
}

/** Ce qu'un équipement de Centrale laisse passer par heure : c'est ce qui se compare dans une ligne. */
export function forcePiece(catalogue: Donnees, piece: Piece, generation: number): number {
  const g = catalogue.centrale.generation[generation];
  if (!g) return 0;
  return piece === 'pompe' ? g.pompe_m3h : piece === 'chaudiere' ? g.chaudiere_m3h : g.turbine_th;
}

/** Les trois étages d'une ligne de Centrale, dans l'ordre de l'eau (D578). */
export const PIECES_LIGNE: Piece[] = ['pompe', 'chaudiere', 'turbine'];

/** Les emplacements d'un étage d'une ligne (les derniers, vides, peuvent manquer). */
export function etageDe(ligne: Ligne, piece: Piece): (number | null)[] {
  return piece === 'pompe' ? ligne.pompes : piece === 'chaudiere' ? ligne.chaudieres : ligne.turbines;
}

/** Ce que laisse passer un étage : la somme de ses pièces (D578). */
export function forceEtage(catalogue: Donnees, ligne: Ligne, piece: Piece): number {
  return etageDe(ligne, piece).reduce(
    (total: number, generation) => total + (generation === null ? 0 : forcePiece(catalogue, piece, generation)),
    0,
  );
}

/**
 * Performance d'une ligne (D537, D578) : la capacité de l'étage le plus faible par rapport au plus
 * fort, et les étages qui la brident. Aucune si un étage est vide. D905 : les turbines se comptent en eau (la
 * vapeur qu'elles prennent, ramenée à l'eau qui la donne).
 */
export function performance(catalogue: Donnees, ligne: Ligne): { pct: number; freins: Piece[] } | null {
  const forces = PIECES_LIGNE.map((piece) => forceEtage(catalogue, ligne, piece));
  const vapeurMax = ligne.chaudieres.reduce(
    (total: number, g) => total + (g === null ? 0 : (catalogue.centrale.generation[g]?.chaudiere_m3h ?? 0) * (catalogue.centrale.generation[g]?.vapeur_par_m3 ?? 0)),
    0,
  );
  if (vapeurMax > 0) forces[2] = (forces[2] * forces[1]) / vapeurMax;
  if (forces.some((force) => force <= 0)) return null;
  const mini = Math.min(...forces);
  const maxi = Math.max(...forces);
  return {
    pct: maxi > 0 ? (mini / maxi) * 100 : 0,
    freins: mini < maxi ? PIECES_LIGNE.filter((_, i) => forces[i] === mini) : [],
  };
}

/** Ce que fait un objet, en une ligne chiffrée (vide s'il n'y a rien de chiffré à dire). */
export function effetObjet(catalogue: Donnees, objet: string): string {
  if (ficheEquipier(catalogue, objet)) return effetEquipier(catalogue, objet);
  if (objet.startsWith('tourelle_')) return effetTourelle(catalogue, objet);
  if (objet.startsWith(OBJET)) return phraseObjet(catalogue.excavation, objet);
  const tir = effetModuleTir(catalogue, objet);
  if (tir) return tir;
  const place = sorteDe(objet);
  if (place) return apport(catalogue, place.sorte, place.generation);
  const piece = /^(pompe|chaudiere|turbine)_(\d)$/.exec(objet);
  if (piece) return capacitePiece(catalogue, piece[1] as Piece, Number(piece[2]));
  const nef = catalogue.flottes.vaisseau.find((v) => v.id === objet);
  if (nef) {
    const j = textes.jeu;
    const classes: Record<string, string> = j.classes_vaisseaux;
    return (
      remplir(j.vaisseau_fiche, {
        classe: classes[objet] ?? '',
        soute: `${nombre(nef.soute_kg)} kg`,
        blindage: nombre(nef.blindage),
      }) +
      (nef.transporte === 1
        ? j.vaisseau_embarque_un
        : nef.transporte > 1
          ? remplir(j.vaisseau_embarque, { n: nef.transporte })
          : '') +
      remplir(j.armes.armure_de, { armure: (j.armes.armures as Record<string, string>)[nef.armure].toLowerCase() })
    );
  }
  // D1417 : les sacs à dos, les bottes et le réacteur dorsal d'un Marine.
  const u = textes.jeu.effets_unite;
  const sac = catalogue.flottes.unites.sac.find((x) => x.id === objet);
  if (sac) return remplir(u.sac, { kg: nombre(sac.soute_kg) });
  const pas = catalogue.flottes.unites.deplacement.find((x) => x.id === objet);
  if (pas) return remplir(pas.domaine === 'air' ? u.air : u.sol, { n: nombre(pas.vitesse_kmh) });
  // D1431 : la ration, carburant des Marines.
  const { repas } = catalogue.flottes.unites;
  // D1433 : ce que fait une machine de la Cuisine.
  const cuisine = catalogue.cuisine.machine.find((m) => m.id === objet);
  if (cuisine) return `${VERBES[cuisine.famille]} · ${remplir(textes.jeu.cuisine.machine_detail, { g: 'I'.repeat(cuisine.gen), p: nombre(cuisine.pertes, 1), s: nombre(cuisine.temps_s), mw: nombre(cuisine.mw, 1) })}`;
  // D1433 : les plats de la Cuisine en sont aussi, plus nourrissants.
  const km = objet === repas.objet ? repas.km : repas.plats.find((p) => p.objet === objet)?.km;
  if (km) return remplir(u.ration, { km: nombre(km), pct: nombre((repas.ration_pct * km) / repas.km) });
  // D1439 : le Quai d'un véhicule, indispensable ; D1775 : il règle la vitesse de chargement.
  if (objet === 'veh_quai') return textes.jeu.vehicule.quai_aide;
  // D1450 : sa Cuve aussi : son carburant s'y range et s'y brûle.
  if (objet === 'veh_cuve') return textes.jeu.vehicule.cuve_aide;
  const outils: Record<string, string> = t.outils;
  return outils[objet] ?? '';
}

// --- Les bâtiments de production et leur stockage (D572) -------------------------------------

/** Les bâtiments qu'on charge depuis l'Entrepôt, et qu'on vide vers lui. */
export const PRODUCTION: IdBatiment[] = ['raffinerie', 'fonderie', 'faconneuse', 'assembleuse', 'constructeur', 'chantier', 'recycleur', 'fusionneur'];

/** Les bâtiments réservés à la ligue Worker (D572), quand les ligues existeront. */
export const LIGUE_WORKER: IdBatiment[] = ['fonderie', 'faconneuse', 'assembleuse', 'constructeur', 'fusionneur'];

/** Ce qu'il y a de cet objet dans le stockage du bâtiment. */
export function dansBatiment(vue: VueBase, batiment: IdBatiment, objet: string): number {
  return vue.etat.entrepot[`${batiment}:${objet}`] ?? 0;
}

/** Ce qui reste à fabriquer de la commande d'une machine. */
export function resteCommande(vue: VueBase, batiment: IdBatiment): number {
  return vue.etat.entrepot[`${batiment}:#commande`] ?? 0;
}

/** La génération d'un objet « pompe_3 » (aucune s'il n'en a pas). */
export function generationDe(objet: string): { racine: string; generation: number } | null {
  const coupe = objet.lastIndexOf('_');
  const chiffre = objet.slice(coupe + 1);
  if (coupe < 0 || !/^[0-9]$/.test(chiffre)) return null;
  return { racine: objet.slice(0, coupe), generation: Number(chiffre) };
}

/** D1124 : les lingots que prennent les lignes de la Façonneuse : ceux des métaux de ses pièces ; D1144 : et les coulées
 *  des autres moules (« coulee_disque_fer »), comme le moteur. */
export function lingotDesLignes(catalogue: Donnees, objet: string): boolean {
  const c = /^coulee_([a-z]+)_([a-z]+)$/.exec(objet);
  const metal = objet.startsWith('lingot_') ? objet.slice(7) : c && catalogue.faconneuse_lignes.moule.some((m) => m.id === c[1]) ? c[2] : null;
  return metal !== null && catalogue.faconneuse_lignes.piece.some((p) => p.metaux.includes(metal));
}

/** Vrai si ce bâtiment prend cet objet dans son stockage, pour ses lignes (comme le moteur). */
export function accepte(catalogue: Donnees, batiment: IdBatiment, objet: string): boolean {
  const p = catalogue.production;
  switch (batiment) {
    case 'raffinerie':
      // D1153 : et les autres matières (le charbon → carburant).
      return objet === p.raffinerie.entree || catalogue.roches.roche.some((r) => r.id === objet) || (p.raffinerie.matiere ?? []).some((m) => m.entree === objet);
    // D1148 : la Fonderie prend son minerai à l'Entrepôt ; on ne la charge plus.
    case 'fonderie':
      return false;
    case 'faconneuse':
      return p.faconneuse.recette.some((r) => r.entrees.some((i) => i.objet === objet)) || lingotDesLignes(catalogue, objet);
    case 'chantier':
      return p.chantier.recette.some((r) => r.entrees.some((i) => i.objet === objet));
    // D1332 : le Labo réunit les composants des recherches.
    case 'labo':
      return p.recherche.some((r) => (r.materiaux ?? []).some((m) => m.objet === objet));
    // D1149 : l'Assembleuse, ses recettes de la maquette.
    case 'assembleuse':
      return p.assembleuse.recette.some((r) => r.entrees.some((i) => i.objet === objet));
    case 'constructeur':
      return p.constructeur.recette.some((r) => r.entrees.some((i) => i.objet === objet));
    // D1433 : la Cuisine puise dans l'Entrepôt : l'inventaire montre ce qui y sert.
    case 'cuisine':
      return catalogue.cuisine.denree.some((x) => x.objet === objet) || objet === catalogue.cuisine.regles.eau;
    case 'recycleur':
      return p.recycleur.broyables.includes(objet);
    // D1435 : le Périmètre garde les munitions de ses tourelles.
    case 'perimetre':
      return catalogue.flottes.tourelles.famille.some((f) => objet === `munitions_${f.id}`);
    case 'fusionneur':
      return generationDe(objet) !== null && catalogue.objets.objet.some((o) => o.id === objet && !o.vrac);
    default:
      return false;
  }
}

/** D1475 : un atelier à plans ne se charge que des matières du plan choisi (comme `demande` du moteur). */
export function demande(catalogue: Donnees, vue: VueBase, batiment: IdBatiment, objet: string): boolean {
  if (batiment !== 'chantier' && batiment !== 'assembleuse' && batiment !== 'constructeur') return true;
  const choisi = vue.etat[batiment]?.recette;
  return catalogue.production[batiment].recette.some((r) => r.id === choisi && r.entrees.some((e) => e.objet === objet));
}

/** Les bâtiments où se pose un module. D1607, D1612 : le Bras chargeur sert au Recycleur, à la Raffinerie et aux ateliers. */
export function batimentsDuModule(catalogue: Donnees, objet: string): IdBatiment[] {
  if (objet === catalogue.production.recycleur.module_auto) return ['recycleur', 'raffinerie', 'fonderie', 'faconneuse', 'assembleuse', 'constructeur'];
  if (catalogue.production.chantier.recette.some((r) => r.module === objet)) return ['chantier'];
  // D978 : le Packageur se pose au Chantier.
  if (objet === catalogue.production.chantier.packageur) return ['chantier'];
  return [];
}

/** D1120 : les places de générateurs du Dôme, une de plus tous les 10 niveaux du Périmètre. */
export function placesDome(catalogue: Donnees, vue: VueBase): number {
  const p = catalogue.production.perimetre;
  return p.dome_places + Math.floor((vue.etat.batiments.perimetre?.niveau ?? 0) / Math.max(1, p.dome_places_tous_les));
}

/** D2012 : les moules sont rangés à la Fonderie, dans son onglet Moules (`EtatBase::range_a_la_fonderie`). */
export function rangeALaFonderie(vue: VueBase, objet: string): boolean {
  return objet.startsWith('moule_') && vue.etat.installes.includes('fonderie');
}

/** D976 : ce que garde la Cuve de l'Entrepôt (les liquides), en kg. */
export function cuveMax(catalogue: Donnees, vue: VueBase): number {
  const r = catalogue.production.entrepot;
  const niveau = vue.etat.batiments.entrepot?.niveau ?? 0;
  return r.cuve_kg * (niveau === 0 ? 1 / r.croissance : r.croissance ** (niveau - 1));
}

/** Les lignes d'équipement du Chantier à son niveau ; la maintenance a la sienne, à part (D2001). */
export function lignesChantier(catalogue: Donnees, vue: VueBase): number {
  const c = catalogue.production.chantier;
  return c.places_base + Math.floor((vue.etat.batiments.chantier?.niveau ?? 0) / Math.max(1, c.places_tous_les));
}

/** D1558 : les ROBX que prend l'équipe de maintenance (comme `ReglesChantier::places_robots` du moteur). */
export function placesMaintenance(catalogue: Donnees, vue: VueBase): number {
  const c = catalogue.production.chantier;
  return c.robots_base + Math.floor((vue.etat.batiments.chantier?.niveau ?? 0) / Math.max(1, c.robots_tous_les));
}

/** Emplacements de modules d'un bâtiment à son niveau (0 : il n'en prend pas). */
export function placesModules(catalogue: Donnees, vue: VueBase, batiment: IdBatiment): number {
  if (batiment !== 'chantier') return batimentsDuModule(catalogue, catalogue.production.recycleur.module_auto).includes(batiment) ? 1 : 0;
  return lignesChantier(catalogue, vue);
}

/** D917 : les bâtiments rangés comme la Centrale, une sous-page Fonctionnement qui résume et une par ligne. */
export const A_LIGNES: IdBatiment[] = ['foreuse', 'raffinerie', 'faconneuse', 'chantier', 'cuisine'];

/** D993 : la profondeur (en m) où creuse une ligne de l'Excavation : celle choisie si ses recherches sont faites, sinon la
 *  moins profonde de sa source (comme `moteur::recherches::profondeur_ligne`). */
export function profondeurLigne(catalogue: Donnees, vue: VueBase, ligne: number): number {
  const source = vue.etat.foreuse.sources[ligne] ?? 'sous_sol';
  const p = catalogue.production.foreuse.profondeur;
  const niveaux = [...(source === 'sous_sol' ? p.sous_sol : p.gisement)].sort((a, b) => a.m - b.m);
  const voulue = vue.etat.foreuse.profondeurs?.[ligne];
  const ouverte = (r: string | null | undefined) => !r || vue.etat.recherches.includes(source === 'sous_sol' ? dansLaMine(r, ligne) : r);
  return (niveaux.find((n) => n.m === voulue && ouverte(n.recherche)) ?? niveaux[0])?.m ?? 0;
}

/** D2089 : les mines dont le terrier est vidé, dans l'ordre (comme `terriers::videes` du moteur). */
export function minesVidees(catalogue: Donnees, vue: VueBase): number {
  const mines = vue.etat.tranchees?.mines ?? [];
  const fin = mines.findIndex((m, i) => m.tenues < (catalogue.tranchees.terrier.vagues[i] ?? 1));
  return fin < 0 ? mines.length : fin;
}
/** Les lignes que le niveau de l'Excavation ouvre, terriers vidés ou non. */
export function lignesDuNiveau(catalogue: Donnees, vue: VueBase): number {
  const niveau = vue.etat.batiments.foreuse?.niveau ?? 0;
  const r = catalogue.production.foreuse;
  return niveau === 0 ? 1 : r.cases_base + Math.floor(niveau / r.cases_tous_les);
}
/** Les lignes de l'Excavation qui marchent (comme `terriers::lignes` du moteur). */
function lignesExcavation(catalogue: Donnees, vue: VueBase): number {
  const l = lignesDuNiveau(catalogue, vue);
  if ((vue.etat.tranchees?.mines ?? []).length > 0) return Math.min(l, minesVidees(catalogue, vue));
  // Pendant la prise en main, les mines sont à l'Essaim ; seules les bases arrêtées aux anciennes étapes y ont des ROBX.
  const e = vue.etat.tutoriel;
  return e >= TUTO.LIBRE || (e >= 12 && e <= 15) || vue.etat.foreuse.robots.length > 0 ? l : 0;
}
/** D2091 : la recherche d'une profondeur dans la mine de cette ligne (« sous_sol_100m#2 » pour la ligne 2). */
export const dansLaMine = (recherche: string, ligne: number): string => (ligne === 0 ? recherche : `${recherche}#${ligne + 1}`);
/** La même recherche sans son numéro de mine, et la ligne de cette mine. */
export function mineDe(recherche: string): { commune: string; ligne: number } {
  const [commune, n] = recherche.split('#');
  return { commune, ligne: n ? Number(n) - 1 : 0 };
}
/** Son nom, avec sa mine s'il le faut. */
export function nomRecherche(recherche: string): string {
  const { commune, ligne } = mineDe(recherche);
  const nom = (textes.jeu.recherches.liste as Record<string, { nom: string }>)[commune]?.nom ?? commune;
  return ligne > 0 ? `${nom} · ${remplir(textes.jeu.recherches.mine, { n: ligne + 1 })}` : nom;
}

/** D917 : le nombre de lignes ouvertes d'un bâtiment à son niveau. */
export function nombreLignes(catalogue: Donnees, vue: VueBase, batiment: IdBatiment): number {
  const niveau = vue.etat.batiments[batiment]?.niveau ?? 0;
  const p = catalogue.production;
  if (batiment === 'foreuse') return lignesExcavation(catalogue, vue);
  if (batiment === 'raffinerie') return 1 + Math.floor(niveau / Math.max(1, p.raffinerie.lignes_tous_les));
  if (batiment === 'chantier') return lignesChantier(catalogue, vue);
  // D1124 : une ligne tous les 10 niveaux.
  if (batiment === 'faconneuse') return nbLignesFaconneuse(niveau);
  if (batiment === 'cuisine') return lignesCuisine(niveau);
  // D1157 : l'Assembleuse aussi, une ligne tous les 10 niveaux dès le début.
  if (batiment === 'assembleuse') return 1 + Math.floor(niveau / Math.max(1, p.assembleuse.lignes_tous_les));
  return 0;
}

/** Un morceau de texte : simple, ou le nom d'un bâtiment (que l'on montre avec son symbole). */
export type Morceau = { texte: string; batiment?: IdBatiment };

const NOMS_BATIMENTS = (Object.entries(t.batiments) as [string, { nom?: string }][])
  .filter(([, b]) => typeof b?.nom === 'string')
  .map(([id, b]) => ({ id: id as IdBatiment, nom: b.nom as string }))
  .sort((a, b) => b.nom.length - a.nom.length);
const echapper = (s: string) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&').replace(/[’']/g, "['’]");
const MOTIF_BATIMENTS = new RegExp(
  `(?<!\\p{L})(${NOMS_BATIMENTS.map((b) => echapper(b.nom)).join('|')})(?!\\p{L})`,
  'gu',
);
const normaliser = (s: string) => s.replace(/'/g, '’');

/** D879 : coupe une réplique aux noms des bâtiments (« ouvre le Chantier »), pour poser leur symbole
 *  à côté comme repère : c'est le même symbole que dans la barre des bâtiments. */
export function morceauxAvecBatiments(texte: string): Morceau[] {
  const morceaux: Morceau[] = [];
  let debut = 0;
  for (const m of texte.matchAll(MOTIF_BATIMENTS)) {
    const i = m.index ?? 0;
    if (i > debut) morceaux.push({ texte: texte.slice(debut, i) });
    const nom = normaliser(m[0]);
    morceaux.push({ texte: m[0], batiment: NOMS_BATIMENTS.find((b) => normaliser(b.nom) === nom)?.id });
    debut = i + m[0].length;
  }
  if (debut < texte.length) morceaux.push({ texte: texte.slice(debut) });
  return morceaux;
}

/** D879 : le texte d'un frein. « Rien de chargé » ne renvoie à la barre rapide que si l'Entrepôt a
 *  de quoi remplir le bâtiment ; sinon il dit ce qu'on attend (la Raffinerie : le minerai brut de la mine). */
export function texteFrein(vue: VueBase, catalogue: Donnees, batiment: IdBatiment, frein: string): string {
  if (frein === 'rien_a_charger') {
    const dispo = Object.entries(vue.etat.entrepot).some(
      ([objet, n]) => (n ?? 0) >= 1 - 1e-9 && accepte(catalogue, batiment, objet),
    );
    if (!dispo) return batiment === 'raffinerie' ? freins.rien_a_charger_mine : freins.rien_a_charger_attente;
  }
  // D1614 : plus rien en cours, mais des commandes attendent leurs matières.
  if (frein === 'commande_finie' || frein === 'sans_recette') {
    const atelier = batiment === 'fonderie' || batiment === 'faconneuse' || batiment === 'assembleuse' || batiment === 'constructeur';
    if (atelier && (vue.etat[batiment].suite ?? []).length > 0) return freins.file_attend;
  }
  return freins[frein] ?? frein;
}
