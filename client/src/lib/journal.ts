// Le journal du Canal Radio (D610) : ce que le moteur a noté, même hors connexion, mis en phrases
// comme la maquette CanalRadio (heure, source, message, bouton qui mène où agir).

import textes from '../textes/fr.json';
import type { Commande } from '../types/Commande';
import type { Message } from '../types/Message';
import type { VueBase } from '../types/VueBase';
import { voitEtat } from './acces';
import { metalBadge, texteBadge } from './badges';
import { nomRecherche } from './batiments';
import { aide, nomBut } from './carnet.svelte';
import { contenuCargo, jeu, nomObjet, objetCompte, quantiteCourte } from './base.svelte';
import { CHEMIN_DOSSIER, cheminBastion, cheminBatiment, cheminFlotte, cheminRapport, cheminSurface, cheminVue } from './ecrans';
import { direBesoins, nomAppel } from './depannages.svelte';
import { nomBastion } from './front';
import { texteEtape, texteMetier, texteQuete } from './points';
import { coordonnees, type Point } from './carte';
import { nomFlotte } from './flottes';
import { nomMonnaie } from './monnaie.svelte';
import { de, duree, dureeJeuReel, nombre, poids, remplir } from './format';
import { texteSalve, type Salve } from './salves';
import { nomCible, nomStructure, titreStructure, nomVille } from './villes';

const t = textes.jeu.radio;
const tj = textes.jeu.journal;
const compagnies: Record<string, { nom: string }> = textes.jeu.compagnies;
const planetes: Record<string, string> = textes.jeu.planetes;

/** Un message prêt à afficher. `ton` : vert (bien), orange (alerte), bleu (information). */
export type Ligne = {
  instant: number;
  source: string;
  ton: 'ok' | 'alerte' | 'info';
  texte: string;
  /** D966 : le lien peut viser un point de la carte (la carte s'y centre et l'ouvre). */
  lien?: { chemin: string; libelle: string; point?: Point };
  /** D966 : la position citée dans le texte (cliquable dans le Canal Radio), et ses coordonnées écrites. */
  point?: Point;
  position?: string;
  /** D1720 : la salve de missiles que cette ligne raconte (son replay). */
  salve?: Salve;
};

/** D966 : une ligne qui cite une position y mène : ses coordonnées et son lien ouvrent la carte sur ce point. */
function auPoint(l: Ligne, point: Point): Ligne {
  return {
    ...l,
    point,
    position: coordonnees(point, 2),
    lien: { chemin: cheminVue('planete', { genre: 'base' }), libelle: tj.carte, point },
  };
}

function nomCompagnie(id: string): string {
  return compagnies[id]?.nom ?? id;
}

/** Ce qu'un cargo arrivé a fait : vente payée, achat livré, réparation (D529, D553, D571, D574). */
/** D1426 : ce qu'un combat a laissé (biomasse, débris), à la suite de la phrase. */
const restes = (texte: string, kg: number) => (kg >= 1 ? remplir(texte, { kg: poids(kg) }) : '');

/** D1173 (Q-K216) : le minerai volé repris au pillard abattu, chargé dans la soute de l'intercepteur. */
function avecRepris(texte: string, repris: Partial<Record<string, number>> | undefined): string {
  const lignes = Object.entries(repris ?? {}).filter((l): l is [string, number] => (l[1] ?? 0) > 0);
  if (lignes.length === 0) return texte;
  const contenu = lignes.map(([objet, q]) => `${quantiteCourte(objet, q)} ${nomObjet(objet)}`).join(', ');
  return remplir(tj.repris, { texte, contenu });
}

export function texteCargo(c: Commande): string {
  const compagnie = nomCompagnie(c.compagnie);
  if (c.compagnie === 'repair') return remplir(t.repare, { points: nombre(c.quantite) });
  // D950 : le cargo qui a porté un colis à la gare est rentré.
  if (c.compagnie === 'gare' && c.objet === 'colis' && !c.achat) return t.colis_porte;
  if (c.lignes.length > 1) {
    return remplir(c.achat ? t.livre_panier : t.paye_lot, { compagnie, contenu: contenuCargo(c.lignes), tx: nombre(c.net_tx) });
  }
  if (c.achat) {
    return remplir(t.livre, { compagnie, quantite: quantiteCourte(c.objet, c.quantite), objet: nomObjet(c.objet) });
  }
  return remplir(t.paye, { compagnie, quantite: nombre(c.quantite), objet: nomObjet(c.objet).toLowerCase(), tx: nombre(c.net_tx) });
}

/** D1767 : la page d'un bastion ne s'ouvre qu'à la ligue Logistic. */
function lienBastion(vue: VueBase, rang: number): Ligne['lien'] {
  return voitEtat(vue) ? { chemin: cheminBastion(rang), libelle: textes.jeu.front.carte } : undefined;
}

export function lire(vue: VueBase, m: Message): Ligne {
  const q = m.quoi;
  const ligne = (source: string, ton: Ligne['ton'], texte: string, lien?: Ligne['lien']): Ligne => ({
    instant: m.instant,
    source: source.toUpperCase(),
    ton,
    texte,
    lien,
  });
  const carte = (flotte: number) => ({ chemin: cheminVue('planete', { genre: 'flotte', numero: flotte }), libelle: tj.carte });
  const rapport = { chemin: cheminRapport(m.instant), libelle: tj.rapport };
  switch (q.type) {
    case 'cargo':
      return ligne(nomCompagnie(q.commande.compagnie), 'ok', texteCargo(q.commande), {
        chemin: cheminBatiment('entrepot'),
        libelle: tj.entrepot,
      });
    case 'flotte_arrivee':
      return ligne(nomFlotte(vue, q.flotte), 'info', tj.arrivee, carte(q.flotte));
    case 'route_coupee':
      return ligne(nomFlotte(vue, q.flotte), 'alerte', q.prise ? tj.route_coupee_prise : tj.route_coupee, {
        chemin: cheminFlotte(q.flotte),
        libelle: tj.flotte,
      });
    case 'prise_par_la_maree':
      return ligne(
        nomFlotte(vue, q.flotte),
        'alerte',
        remplir(tj.prise_maree, { temps: duree(Math.max(0, q.liberation - m.instant)) }),
        { chemin: cheminFlotte(q.flotte), libelle: tj.flotte },
      );
    case 'combat':
      return ligne(
        nomFlotte(vue, q.flotte),
        q.ruche_detruite ? 'ok' : 'alerte',
        q.ruche_detruite ? tj.ruche_detruite : q.flotte_detruite ? tj.flotte_detruite : tj.repli,
        rapport,
      );
    case 'rencontre_horde': {
      // D1420 : une horde en marche, combattue en route.
      const texte = q.flotte_detruite ? tj.horde_perdue : q.reste === 0 ? (q.maraude ? tj.groupe_aneanti : tj.horde_aneantie) : q.elle_attaque ? (q.maraude ? tj.groupe_attaque : tj.horde_attaque) : tj.horde_coupee;
      return ligne(nomFlotte(vue, q.flotte), q.reste === 0 ? 'ok' : 'alerte', remplir(texte, { tuees: nombre(q.tuees), reste: nombre(q.reste) }) + restes(tj.biomasse, q.biomasse_kg), rapport);
    }
    case 'affamees':
      // D1431 : des Marines marchent sans ration.
      return ligne(nomFlotte(vue, q.flotte), 'alerte', remplir(tj.affamees, { n: nombre(q.n) }));
    // D1433 : la Cuisine a fini une série ; des denrées ont péri.
    case 'rations_pretes':
      return ligne(textes.jeu.batiments.cuisine.nom, 'ok', remplir(tj.rations_pretes, { n: nombre(q.n), nom: nomObjet(q.objet).toLowerCase(), ligne: q.ligne + 1 }));
    case 'denrees_perimees':
      return ligne(textes.jeu.batiments.entrepot.nom, 'alerte', remplir(tj.denrees_perimees, { kg: nombre(Math.max(1, Math.round(q.kg))), nom: nomObjet(q.objet).toLowerCase() }));
    case 'unites_mortes':
      // D1115 : les Châssis-Units meurent à 0 % ; elles quittent la flotte.
      return ligne(nomFlotte(vue, q.flotte), 'alerte', remplir(q.videe ? tj.unites_mortes_toutes : tj.unites_mortes, { n: nombre(q.n) }));
    case 'vague':
      return ligne(
        tj.perimetre,
        q.repoussee ? 'ok' : 'alerte',
        q.repoussee
          ? tj.vague_repoussee + restes(tj.biomasse, q.biomasse_kg)
          : [
              remplir(tj.vague_passee, { pct: nombre(q.degats_pct, 1) }),
              ...((q.corrompus ?? []).length > 0
                ? [remplir(tj.vague_corrompus, { noms: q.corrompus.map((b) => textes.jeu.batiments[b].nom).join(', ') })]
                : []),
            ].join(' '),
        rapport,
      );
    case 'incident': {
      // D1537 : un imprévu, la réponse, et ce qui est arrivé.
      const i = (textes.jeu.incidents.liste as Record<string, { titre: string; options: Record<string, { nom: string; issues: string[] }> }>)[q.id];
      const o = i?.options[q.option];
      return ligne(textes.jeu.incidents.titre, 'ok', o ? remplir(tj.incident, { titre: i.titre, option: o.nom, issue: o.issues[q.issue] ?? '' }) : q.id);
    }
    case 'nid_reveille':
      // D1588 : la horde d'un nid réveillé par la toxine, et le bastion qui souffle.
      return ligne(
        tj.nid,
        q.repoussee ? 'ok' : 'alerte',
        remplir(q.repoussee ? tj.nid_repousse : tj.nid_passe, {
          etape: (textes.jeu.missions as Record<string, { titre: string }>)[q.mission ?? 'toxine_rappel'].titre,
          bastion: q.bastion === undefined ? '' : remplir(tj.nid_souffle, { bastion: titreStructure(`bastion:${q.bastion}`, jeu.planete) }),
        }),
        rapport,
      );
    case 'mine_ouverte':
      // D2089 : le terrier est vidé, les ROBX peuvent descendre.
      return ligne(textes.jeu.batiments.foreuse.nom, 'ok', remplir(tj.mine_ouverte, { n: q.ligne + 1 }), { chemin: cheminBatiment('foreuse'), libelle: textes.jeu.batiments.foreuse.nom });
    case 'vague_arretee':
      return ligne(tj.perimetre, 'ok', tj.vague_arretee);
    case 'interception':
      return ligne(nomFlotte(vue, q.flotte), 'alerte', remplir(tj.interception, { ville: nomVille(q.ville) }), {
        chemin: cheminFlotte(q.flotte),
        libelle: tj.flotte,
      });
    case 'equipage':
      return ligne(tj.equipage, 'ok', textes.jeu.equipage.radio_arrivee, { chemin: cheminBatiment('quai'), libelle: tj.quai });
    case 'gisement':
      return ligne(nomObjet(q.equipier), 'info', remplir(textes.jeu.equipage.radio_gisement, { roche: nomObjet(q.roche) }), {
        chemin: cheminBatiment('foreuse'),
        libelle: tj.mine,
      });
    case 'espionnage':
      // Le drone d'espionnage de CoyoTech est revenu (D648).
      return ligne(tj.saison, 'info', remplir(textes.jeu.coyotech.radio_rapport, { colon: q.cible }));
    case 'drone_repere':
      return ligne(tj.perimetre, 'alerte', remplir(textes.jeu.coyotech.radio_repere, { colon: q.de }));
    case 'exploration':
      return ligne(
        tj.carte,
        'ok',
        remplir(textes.jeu.coyotech.radio_exploration, { roche: nomObjet(q.roche), km: nombre(q.distance_km) }),
      );
    case 'aide_publique': {
      // Un versement du Trésor de la planète : la prime Support (D804).
      const ta = textes.jeu.parlement;
      const nom = (ta.aides as Record<string, { nom: string }>)[q.aide]?.nom ?? q.aide;
      return ligne(ta.tresor, 'ok', remplir(ta.radio_aide, { aide: nom, tx: nombre(q.tx) }));
    }
    case 'aide_developpement':
      // Un but du carnet de colonie (D1362).
      return ligne(textes.jeu.carnet.titre, 'ok', aide(q) === '' ? nomBut(q.but) : remplir(textes.jeu.carnet.radio, { but: nomBut(q.but), aide: aide(q) }));
    case 'ravitaillement': {
      // Une livraison à un bastion du front (D861).
      const tf = textes.jeu.front;
      const lignes = [
        { objet: 'munitions_normale', quantite: q.munitions_kg },
        { objet: 'carburant', quantite: q.carburant_kg },
        { objet: 'plaque', quantite: q.plaques },
      ].filter((l) => l.quantite > 0);
      const nom = nomBastion(q.bastion);
      const texte =
        q.voie === 'moi'
          ? remplir(tf.radio_moi, { nom, contenu: contenuCargo(lignes) })
          : q.voie === 'train'
            ? remplir(tf.radio_train, { nom, contenu: contenuCargo(lignes), temps: duree(Math.max(0, q.arrivee - m.instant)) })
            : remplir(tf.radio_sup, { nom, contenu: contenuCargo(lignes), temps: duree(Math.max(0, q.arrivee - m.instant)), tx: nombre(q.acheminement_tx) });
      return ligne(tf.source, 'ok', texte, lienBastion(vue, q.bastion));
    }
    case 'nettoyage': {
      // Une flotte armée a nettoyé un bastion infecté (D862).
      // D1113 : un vrai combat contre l'infection ; perdu, la flotte en garde les dégâts.
      const tf = textes.jeu.front;
      return ligne(tf.source, q.manque ? 'alerte' : 'ok', remplir(q.manque ? tf.radio_nettoyage_manque : tf.radio_nettoyage, { flotte: nomFlotte(vue, q.flotte), nom: nomBastion(q.bastion) }), lienBastion(vue, q.bastion));
    }
    case 'bandits': {
      // D1186 : un vrai combat contre un camp de bandits.
      const ts = textes.jeu.soutien;
      return ligne(
        ts.source,
        q.gagne ? 'ok' : 'alerte',
        remplir(q.gagne ? ts.radio_bandits_gagne : ts.radio_bandits_perdu, { flotte: nomFlotte(vue, q.flotte), niveau: q.niveau }),
      );
    }
    case 'desinfection': {
      // D1127 : une flotte s'est battue contre la horde en soutien sur une structure d'État infestée.
      const ts = textes.jeu.soutien;
      const cible = nomStructure(q.structure, jeu.planete);
      // D1181 : une part de l'infection enlevée, sans venir à bout de la horde.
      const texte = !q.manque ? ts.radio_desinfection : q.enleve_pct > 0.05 ? ts.radio_desinfection_part : ts.radio_desinfection_manque;
      return ligne(
        ts.source,
        q.manque ? 'alerte' : 'ok',
        remplir(texte, { flotte: nomFlotte(vue, q.flotte), cible, enleve: nombre(q.enleve_pct, 1), reste: nombre(q.reste_pct, 1) }),
      );
    }
    case 'prime_desinfection': {
      // D1181 : la part de la prime de désinfection, selon l'infection enlevée.
      const ts = textes.jeu.soutien;
      return ligne(
        textes.jeu.parlement.tresor,
        'ok',
        remplir(ts.radio_prime_desinfection, { cible: nomStructure(q.structure, jeu.planete), part: nombre(q.part_pct), tx: nombre(q.tx) }),
      );
    }
    case 'civisme_plaques':
      // D1427 : les plaques données ou posées sur les structures de l'État.
      return ligne(textes.jeu.parlement.tresor, 'ok', remplir(tj.civisme_plaques, { n: nombre(q.plaques), civisme: nombre(q.civisme) }));
    case 'prime_front': {
      const tf = textes.jeu.front;
      return ligne(textes.jeu.parlement.tresor, 'ok', remplir(tf.radio_prime, { nom: nomBastion(q.bastion), tx: nombre(q.tx), civisme: nombre(q.civisme) }), lienBastion(vue, q.bastion));
    }
    case 'plein_automatique':
      // LePlein fait le plein de la Centrale (D644).
      return ligne(
        tj.quai,
        'info',
        remplir(textes.jeu.metropole.plein.radio, { quoi: `${quantiteCourte(q.objet, q.quantite)} · ${nomObjet(q.objet)}` }),
      );
    case 'vente_comptoir':
      // Une annonce du Comptoir achetée par un autre colon (D645).
      return ligne(
        tj.quai,
        'ok',
        remplir(textes.jeu.comptoir.radio_vendu, {
          quoi: `${quantiteCourte(q.objet, q.quantite)} · ${nomObjet(q.objet)}`,
          colon: q.acheteur,
          tx: nombre(q.net_tx),
        }),
      );
    case 'vente_station':
      // D1461 : un colon a acheté à ma station marchande.
      return ligne(
        tj.quai,
        'ok',
        remplir(textes.jeu.etal.radio_vendu, {
          quoi: `${quantiteCourte(q.objet, q.quantite)} · ${nomObjet(q.objet)}`,
          colon: q.acheteur,
          net: nombre(q.net),
          monnaie: nomMonnaie(q.monnaie),
        }),
      );
    case 'rations_garnison':
      // D1460 : des rations laissées à une garnison de l'État.
      return ligne(tj.saison, 'ok', remplir(textes.jeu.vivres.radio, { n: nombre(q.rations), lieu: nomStructure(q.structure, jeu.planete), tx: nombre(q.tx) }));
    case 'contremesures_posees':
      // D1820 : des missiles contre-mesure posés sur une structure de l'État.
      return ligne(tj.saison, 'ok', remplir(q.tx > 0 ? textes.jeu.contremesures_etat.radio : textes.jeu.contremesures_etat.radio_sans, { n: q.nombre, lieu: nomStructure(q.structure, jeu.planete), tx: nombre(q.tx) }));
    case 'saison': {
      // La saison change sur Teide (D632).
      const tp = textes.jeu.planete;
      const nom = (tp.saisons as Record<string, string>)[q.saison] ?? q.saison;
      return ligne(tj.saison, 'info', remplir(tp.radio_saison, { saison: nom }), {
        chemin: cheminVue('planete', { genre: 'base' }),
        libelle: tj.carte,
      });
    }
    case 'eclosion':
      // Un nid de l'Essaim a éclos (D639).
      return auPoint(
        ligne(
          tj.saison,
          q.menace ? 'alerte' : 'info',
          remplir(q.menace ? textes.jeu.planete.radio_eclosion_proche : textes.jeu.planete.radio_eclosion, {
            position: coordonnees(q.point, 2),
          }),
        ),
        q.point,
      );
    case 'inspection': {
      // Une inspection de la Capitale à l'arrivée en ville (D640).
      const saisi = Object.entries(q.saisi)
        .map(([o, n]) => `${nomObjet(o)} ${quantiteCourte(o, n ?? 0)}`)
        .join(', ');
      return saisi
        ? ligne(tj.saison, 'alerte', remplir(textes.jeu.planete.radio_inspection, { n: q.flotte + 1, saisi, amende: q.amende_tx }))
        : ligne(tj.saison, 'info', remplir(textes.jeu.planete.radio_inspection_ok, { n: q.flotte + 1 }));
    }
    case 'cadeau_offert':
      return ligne(tj.saison, 'ok', remplir(textes.jeu.tiki_bar.radio_offert, { nom: textes.jeu.tiki_bar.cadeaux[q.cadeau as 'fleurs']?.nom ?? q.cadeau, colon: q.a }));
    case 'cadeau_recu':
      return ligne(tj.saison, 'ok', remplir(textes.jeu.tiki_bar.radio_recu, { nom: textes.jeu.tiki_bar.cadeaux[q.cadeau as 'fleurs']?.nom ?? q.cadeau, colon: q.de }));
    case 'depot_recu':
      // D1747 : un allié a laissé une cargaison au Quai.
      return ligne(tj.quai, 'info', remplir(textes.jeu.depots.radio_recu, { nom: q.de, kg: poids(q.kg) }), { chemin: cheminBatiment('quai'), libelle: tj.quai });
    case 'depot_rendu':
      return ligne(tj.quai, 'info', remplir(q.refuse ? textes.jeu.depots.radio_refuse : textes.jeu.depots.radio_sans_reponse, { nom: q.par, kg: poids(q.kg) }));
    case 'reputation': {
      // D1139 : la réputation gagnée par une tâche, ou perdue au casier.
      const motifs: Record<string, string> = tj.reputation_motifs;
      const motif = motifs[q.motif] ?? (textes.jeu.dossier.casier_motifs as Record<string, string>)[q.motif] ?? q.motif;
      return ligne(tj.saison, q.points > 0 ? 'ok' : 'alerte', remplir(q.points > 0 ? tj.reputation_gain : tj.reputation_perte, { n: nombre(Math.abs(q.points)), motif }));
    }
    case 'haut_fait': {
      // Un haut fait (D641).
      const nom = texteBadge(q.id).nom;
      const metal = metalBadge(q.niveau).toLowerCase();
      return ligne(tj.saison, 'ok', metal ? remplir(textes.jeu.planete.radio_haut_fait_metal, { nom, metal }) : remplir(textes.jeu.planete.radio_haut_fait, { nom }));
    }
    case 'camp_decouvert':
      // Un camp de marché noir découvert en passant (D638).
      return auPoint(ligne(tj.saison, 'info', remplir(textes.jeu.planete.radio_camp, { nom: nomFlotte(vue, q.flotte), position: coordonnees(q.point, 2) })), q.point);
    case 'camp_denonce':
      return ligne(tj.saison, 'ok', remplir(textes.jeu.planete.radio_camp_denonce, { prime: q.prime_tx }));
    case 'amende':
      // Les flottes restées au camp tombent à 0 % et perdent leur cargaison (D656).
      return ligne(
        tj.saison,
        'alerte',
        (q.flottes ?? 1) > 1
          ? remplir(textes.jeu.planete.radio_amende_n, { n: q.flottes, amende: q.amende_tx })
          : remplir(textes.jeu.planete.radio_amende, { amende: q.amende_tx }),
      );
    case 'mobilisation':
      // Un raid de la Capitale, dit à demi-mot à tous (D656).
      return ligne(tj.saison, 'info', textes.jeu.planete.radio_mobilisation);
    case 'inspection_base': {
      // L'inspection de la base (D657, D658) : contrebande saisie, déchets qui manquent.
      const saisi = Object.entries(q.saisi)
        .map(([o, n]) => `${nomObjet(o)} ${quantiteCourte(o, n ?? 0)}`)
        .join(', ');
      const t = textes.jeu.planete;
      if (!saisi && q.manque_kg <= 0) return ligne(tj.saison, 'info', t.radio_inspection_base_ok);
      const morceaux = [
        saisi ? remplir(t.radio_inspection_base_saisi, { saisi }) : '',
        q.manque_kg > 0 ? remplir(t.radio_inspection_base_dechets, { kg: Math.round(q.manque_kg) }) : '',
      ].filter(Boolean);
      return ligne(tj.saison, 'alerte', remplir(t.radio_inspection_base, { quoi: morceaux.join(' ; '), amende: q.amende_tx }), {
        chemin: CHEMIN_DOSSIER,
        libelle: t.voir_casier,
      });
    }
    case 'police_en_chasse':
      // La police de Teide prend une flotte en chasse (D672).
      return ligne(tj.saison, 'alerte', remplir(textes.jeu.planete.radio_police, { n: q.flotte + 1 }));
    case 'poursuite': {
      if (q.semee) return ligne(tj.saison, 'ok', remplir(textes.jeu.planete.radio_police_semee, { n: q.flotte + 1 }));
      const saisi = Object.entries(q.saisi)
        .map(([o, n]) => `${nomObjet(o)} ${quantiteCourte(o, n ?? 0)}`)
        .join(', ');
      return ligne(
        tj.saison,
        'alerte',
        remplir(saisi ? textes.jeu.planete.radio_police_prise : textes.jeu.planete.radio_police_prise_vide, {
          n: q.flotte + 1,
          saisi,
          amende: q.amende_tx,
        }),
      );
    }
    case 'raid_subi':
      // Un colon d'une autre planète a raidé la base (D685).
      return ligne(
        tj.raid,
        'alerte',
        remplir(q.pille_kg > 1e-6 ? tj.raid_subi_pille : tj.raid_subi, { attaquant: q.attaquant, pct: nombre(q.base_pct), kg: poids(q.pille_kg) }) + restes(tj.debris, q.debris_kg),
        rapport,
      );
    case 'abandonnee_attaquee': {
      // D1180 : une colonie abandonnée de la planète attaquée, pillée, peut-être détruite.
      const valeurs = { nom: nomFlotte(vue, q.flotte), cible: q.cible, kg: poids(q.pille_kg), pct: nombre(q.base_pct), debris: poids(q.debris_kg ?? 0) };
      const texte = q.flotte_detruite ? tj.abandonnee_repoussee : q.detruite ? tj.abandonnee_detruite : tj.abandonnee_attaquee;
      return ligne(tj.abandonnee, q.flotte_detruite ? 'alerte' : 'ok', remplir(texte, valeurs), rapport);
    }
    case 'reinstallee':
      // D1180 : la colonie détruite pendant l'absence du colon, réinstallée à son retour (D1188 : à la place qu'il a choisie).
      return ligne(tj.abandonnee, 'alerte', tj.reinstallee);
    case 'raid_mene': {
      // La flotte revient de son raid (D685) ; la prime d'un pillard raidé (D673).
      const valeurs = { nom: nomFlotte(vue, q.flotte), cible: q.cible, kg: poids(q.pille_kg) };
      const texte = remplir(
        q.flotte_detruite ? tj.raid_mene_detruite : q.retour != null ? tj.raid_mene_retour : q.pille_kg > 1e-6 ? tj.raid_mene_pille : tj.raid_mene,
        { ...valeurs, temps: duree(Math.max(0, (q.retour ?? m.instant) - m.instant)) },
      );
      return ligne(
        tj.raid,
        q.flotte_detruite ? 'alerte' : 'ok',
        q.prime_tx > 0 ? remplir(tj.raid_prime, { texte, tx: nombre(q.prime_tx) }) : texte,
        rapport,
      );
    }
    case 'colis_depose':
      return ligne(nomFlotte(vue, q.flotte), 'ok', remplir(tj.colis_depose, { nom: nomFlotte(vue, q.flotte), gare: nomStructure(q.gare) }));
    case 'colis_arrive': {
      const quand = new Date(q.limite * 1000).toLocaleString('fr-FR', { weekday: 'long', hour: '2-digit', minute: '2-digit' });
      return ligne(tj.colis, 'ok', remplir(q.de ? tj.colis_arrive_de : tj.colis_arrive, { de: q.de ?? '', gare: nomStructure(q.gare), quand }), {
        chemin: '/b/chantier?onglet=colis',
        libelle: tj.colis_lien,
      });
    }
    case 'placement_fini':
      return ligne(tj.placement, q.rendu_tx >= q.montant_tx ? 'ok' : 'info', remplir(tj.placement_fini, { trader: q.trader, rendu: nombre(q.rendu_tx), montant: nombre(q.montant_tx) }));
    case 'colis_perdu':
      return ligne(nomFlotte(vue, q.flotte), 'alerte', remplir(tj.colis_perdu, { nom: nomFlotte(vue, q.flotte) }));
    case 'train_pille': {
      // D952 : la flotte a rencontré le train.
      const valeurs = { nom: nomFlotte(vue, q.flotte), logistic: q.logistic, kg: poids(q.pille_kg) };
      return ligne(
        tj.raid,
        q.flotte_detruite ? 'alerte' : q.pille ? 'ok' : 'info',
        remplir(q.flotte_detruite ? tj.train_detruite : q.pille ? tj.train_pille : tj.train_repousse, valeurs),
        rapport,
      );
    }
    case 'tournee_finie':
      // D1859 : le train rentre de tournée.
      return ligne(
        textes.jeu.batiments.gare.nom,
        q.perdues > 0 ? 'alerte' : 'ok',
        remplir(q.perdues > 0 ? tj.tournee_pillee : tj.tournee_finie, { n: nombre(q.livrees), a_l_heure: nombre(q.a_l_heure), perdues: nombre(q.perdues), tx: nombre(q.paie_tx) }),
      );
    case 'train_attaque':
      // D1479 : le train du Logistic attaqué en route.
      return ligne(textes.jeu.batiments.gare.nom, q.pille ? 'alerte' : 'ok', remplir(q.pille ? tj.train_attaque_pille : tj.train_attaque_passe, { pilleur: q.pilleur }), rapport);
    case 'drapeau_pris':
      // L'Effort de Guerre (D699) : le drapeau voyage dans la soute jusqu'à la base.
      return ligne(tj.effort, 'ok', remplir(tj.drapeau_pris, { nom: nomFlotte(vue, q.flotte), colon: q.colon, cible: q.cible }), {
        chemin: '/capitale/effort',
        libelle: tj.effort,
      });
    case 'victoire':
      // D800 : la planète a gagné la semaine ; ses bonus commencent.
      return ligne(tj.effort, 'ok', remplir(tj.victoire, { n: q.semaine }), { chemin: '/capitale/effort', libelle: tj.effort });
    case 'drapeau_vole':
      return ligne(tj.effort, 'alerte', remplir(tj.drapeau_vole, { par: q.par, colon: q.colon }), {
        chemin: '/capitale/effort',
        libelle: tj.effort,
      });
    case 'drapeaux_deposes':
      return ligne(tj.effort, 'ok', remplir(tj.drapeaux_deposes, { nom: nomFlotte(vue, q.flotte), n: q.n }), {
        chemin: '/capitale/effort',
        libelle: tj.effort,
      });
    case 'drapeaux_perdus':
      return ligne(tj.effort, 'alerte', remplir(tj.drapeaux_perdus, { nom: nomFlotte(vue, q.flotte) }), {
        chemin: '/capitale/effort',
        libelle: tj.effort,
      });
    case 'recherche_finie':
      return ligne(tj.recherche, 'ok', remplir(tj.recherche_finie, { nom: nomRecherche(q.recherche) }));
    case 'etage_ouvert':
      // D1651 : l'étage est ouvert ; ce que le mécha n'avait pas remonté est donné.
      return ligne(textes.jeu.batiments.foreuse.nom, 'ok', Object.values(q.reste).some((kg) => (kg ?? 0) >= 0.5)
        ? remplir(tj.etage_ouvert, { m: q.m, lot: Object.entries(q.reste).filter(([, kg]) => (kg ?? 0) >= 0.5).map(([o, kg]) => `${poids(kg ?? 0)} ${nomObjet(o)}`).join(', ') })
        : remplir(tj.etage_ouvert_vide, { m: q.m }), { chemin: cheminBatiment('foreuse'), libelle: textes.jeu.batiments.foreuse.nom });
    case 'premiere_sortie':
      return ligne(textes.jeu.batiments[/_n(?!1$)\d+$/.test(q.objet) ? 'fusionneur' : 'constructeur'].nom, 'ok', remplir(tj.premiere_sortie, { nom: nomObjet(q.objet) }));
    case 'preparation_finie':
      return ligne(textes.jeu.batiments[q.batiment].nom, 'ok', remplir(tj.preparation_finie, { nom: textes.jeu.batiments[q.batiment].nom }), {
        chemin: cheminBatiment(q.batiment),
        libelle: textes.jeu.batiments[q.batiment].nom,
      });
    case 'location_finie':
      return ligne(tj.location, 'info', q.loue.genre === 'robot'
        ? remplir(tj.location_robots, { n: q.nombre })
        : q.loue.genre === 'tourelle'
          ? remplir(tj.location_tourelles, { n: q.nombre })
          : tj.location_equipe);
    case 'pret_rembourse':
      return ligne(tj.pret, 'ok', remplir(tj.pret_rembourse, { preteur: q.preteur, tx: nombre(q.capital_tx) }));
    case 'remboursements_recus':
      return ligne(tj.pret, 'ok', remplir(tj.remboursements_recus, { tx: nombre(q.tx) }));
    case 'assurance_pret':
      return ligne(tj.pret, 'ok', remplir(tj.assurance_pret, { tx: nombre(q.tx) }));
    case 'loterie_gagnee':
      return ligne(tj.predamillion, 'ok', remplir(tj.loterie_gagnee, { n: q.rang + 1, tx: nombre(q.tx) }));
    case 'raid_repousse':
      return ligne(tj.raid, 'alerte', remplir(tj.raid_repousse, { nom: nomFlotte(vue, q.flotte), cible: q.cible }), {
        chemin: cheminFlotte(q.flotte),
        libelle: tj.flotte,
      });
    case 'raid_annule':
      return ligne(tj.raid, 'info', remplir(tj.raid_annule, { nom: nomFlotte(vue, q.flotte), cible: q.cible }), {
        chemin: cheminFlotte(q.flotte),
        libelle: tj.flotte,
      });
    case 'interception_menee': {
      // Une flotte a coupé la route d'un pillard (D688) ; la prime touchée (D673).
      const valeurs = { nom: nomFlotte(vue, q.flotte), pillard: q.pillard };
      const texte = remplir(
        // D1831 : il rentrait déjà, chargé.
        q.flotte_detruite
          ? (q.pillard_detruit ? tj.interception_menee_double : tj.interception_menee_perdue)
          : q.charge
          ? (q.pillard_detruit ? tj.interception_menee_charge_detruit : tj.interception_menee_charge)
          : q.pillard_detruit ? tj.interception_menee_detruit : tj.interception_menee,
        valeurs,
      );
      return ligne(
        tj.source_interception,
        q.flotte_detruite ? 'alerte' : 'ok',
        // D1810 : la prime de la ligue Support s'ajoute à celle sur la tête du pillard.
        avecRepris(q.prime_tx + q.prime_ligue_tx > 0 ? remplir(q.soin_ligue_tx > 0 ? tj.raid_prime_soin : tj.raid_prime, { texte, tx: nombre(q.prime_tx + q.prime_ligue_tx), soin: nombre(q.soin_ligue_tx) }) : texte, q.repris),
        rapport,
      );
    }
    case 'interceptee':
      // En route pour raider, la flotte s'est fait couper la route (D688).
      return ligne(
        tj.source_interception,
        'alerte',
        remplir(q.charge ? (q.flotte_detruite ? tj.interceptee_charge_detruite : tj.interceptee_charge) : q.flotte_detruite ? tj.interceptee_detruite : tj.interceptee, { nom: nomFlotte(vue, q.flotte), intercepteur: q.intercepteur, cible: nomCible(q.cible) }),
        rapport,
      );
    case 'sabotage': {
      // D1463 : le rapport de l'attaque, tant que la base le garde.
      const garde = (vue.etat.combats ?? []).some((c) => c.instant === m.instant && c.structure);
      const lien = garde ? rapport : { chemin: cheminFlotte(q.flotte), libelle: tj.flotte };
      // D817 : la flotte a saboté un Superviseur d'une autre planète.
      // D822 : son globe riposte. D829 : une Métropole ou la Capitale.
      if (q.cible)
        return ligne(tj.raid, 'ok', remplir(tj.sabotage_structure, { nom: nomFlotte(vue, q.flotte), cible: nomStructure(q.cible, (vue.etat.combats ?? []).find((c) => c.instant === m.instant)?.structure?.planete), pct: q.etat_pct, riposte: q.riposte_pct }), lien);
      return ligne(tj.raid, 'ok', remplir(q.riposte_pct > 0 ? tj.sabotage_riposte : tj.sabotage, { nom: nomFlotte(vue, q.flotte), n: q.superviseur + 1, pct: q.etat_pct, riposte: q.riposte_pct }), lien);
    }
    case 'frappe_menee':
      // D1804 : la salve de son Lance-missiles sur une colonie d'une autre planète.
      return { ...ligne(tj.missiles, 'ok', texteSalve(q)), salve: q };
    case 'structure_frappee':
      // D1821 : la même sur une structure de l'État d'une autre planète.
      return { ...ligne(tj.missiles, 'ok', texteSalve(q)), salve: q };
    case 'frappe_subie':
      // D1804 : un Raider a tiré sur la base, ou sur la flotte qu'on a en renfort chez un autre colon.
      return { ...ligne(tj.missiles, 'alerte', texteSalve(q) + (q.a_sec ? ` ${tj.contremesures_a_sec}` : ''), q.renfort ? undefined : { chemin: cheminBatiment('perimetre'), libelle: textes.jeu.batiments.perimetre.nom }), salve: q };
    case 'tir_perdu':
      // D1844 : la cible était à l'abri, ou partie.
      return ligne(tj.missiles, 'info', remplir(q.cible ? tj.tir_perdu_cible : tj.tir_perdu, { cible: q.cible.startsWith('couvee:') ? textes.jeu.tirs.couvee : nomCible(q.cible, q.planete) }));
    case 'couvee_frappee':
      return ligne(tj.missiles, 'ok', remplir(tj.couvee_frappee, { pct: nombre(q.pct, 1) }));
    case 'tir_court': {
      // D1845 : mes missiles courte distance.
      const phrase = q.contre === 'missiles' ? tj.tir_missiles : q.contre === 'flotte' ? tj.tir_flotte : tj.tir_horde;
      return ligne(tj.missiles, 'ok', remplir(phrase, { nom: q.nom, touches: nombre(q.touches), reste: nombre(q.reste) }) + (q.tx > 0 ? ` ${remplir(tj.tir_prime, { tx: nombre(q.tx) })}` : ''));
    }
    case 'missiles_abattus':
      return ligne(tj.missiles, 'alerte', remplir(tj.missiles_abattus, { par: q.par, cible: nomCible(q.cible, q.planete), abattus: q.abattus, total: q.abattus + q.reste }));
    case 'flotte_frappee':
      return ligne(tj.missiles, 'alerte', remplir(tj.flotte_frappee, { par: q.par, nom: nomFlotte(vue, q.flotte), n: q.n, pct: nombre(q.points) }));
    case 'salve_arretee':
      return ligne(tj.missiles, 'ok', remplir(tj.salve_arretee, { attaquant: q.attaquant, par: q.par }));
    case 'prime_defense':
      // D1810 : la ligue Support paie ce que la flotte en renfort a ôté au pillard.
      return ligne(tj.source_interception, 'ok', remplir(q.soin > 0 ? tj.prime_defense_soin : tj.prime_defense, { base: nomCible(q.base, jeu.planete), pillard: q.pillard, pct: nombre(q.points), tx: nombre(q.tx), soin: nombre(q.soin) }), rapport);
    case 'etoile_operation':
      // D1829 : une étoile de l'opération de la semaine.
      return ligne(textes.jeu.operation.onglet, 'ok', remplir(q.etoiles === 1 ? tj.etoile_operation : tj.etoiles_operation, { n: q.etoiles, tx: nombre(q.tx) }), { chemin: '/capitale/operation', libelle: textes.jeu.operation.onglet });
    case 'prime_bastion':
      // D1813 : la Capitale paie le soutien d'un bastion attaqué, et ses réparations.
      return ligne(tj.source_soutien, 'ok', remplir(q.soin > 0 ? tj.prime_bastion_soin : tj.prime_bastion, { bastion: q.bastion, tx: nombre(q.tx), soin: nombre(q.soin) }), (vue.etat.combats ?? []).some((c) => c.instant === m.instant) ? rapport : undefined);
    case 'depannage_mene':
      // D1814 : cette flotte du Logistic a dépanné celle d'un voisin.
      return ligne(tj.source_depannage, 'ok', remplir(q.base.startsWith('convoi:') ? tj.depannage_convoi : tj.depannage_mene, { nom: nomFlotte(vue, q.flotte), base: nomAppel(q.base), quoi: direBesoins(q.fait), tx: nombre(q.fait.tx) }));
    case 'escorte_finie':
      // D1862 : l'escorte est rentrée.
      return ligne(tj.source_escorte, 'ok', remplir(tj.escorte_finie, { nom: nomFlotte(vue, q.flotte), logistic: q.logistic, tx: nombre(q.tx) }), { chemin: cheminFlotte(q.flotte), libelle: tj.flotte });
    case 'escorte_attaquee':
      return ligne(tj.source_escorte, q.pille || q.detruite ? 'alerte' : 'ok', remplir(q.pille ? tj.escorte_pille : tj.escorte_passe, { nom: nomFlotte(vue, q.flotte), logistic: q.logistic, pilleur: q.pilleur, tx: nombre(q.prime_tx) }), rapport);
    case 'entretien_mene':
      // D1861 : le contrat d'entretien, des deux côtés.
      return ligne(tj.source_entretien, 'ok', remplir(tj.entretien_mene, { base: q.base, quoi: direBesoins(q.fait), tx: nombre(q.fait.tx) }));
    case 'entretien_recu':
      return ligne(tj.source_entretien, 'ok', remplir(tj.entretien_recu, { nom: nomFlotte(vue, q.flotte), logistic: q.logistic, quoi: direBesoins(q.fait), tx: nombre(q.fait.tx) }), { chemin: cheminFlotte(q.flotte), libelle: tj.flotte });
    case 'depannage_recu':
      return ligne(tj.source_depannage, 'ok', remplir(tj.depannage_recu, { nom: nomFlotte(vue, q.flotte), logistic: q.logistic, quoi: direBesoins(q.fait), tx: nombre(q.fait.tx) }), {
        chemin: cheminFlotte(q.flotte),
        libelle: tj.flotte,
      });
    case 'mine_pillee':
      // D1805 : la flotte d'un Raider repart d'une mine ennemie avec son exotique.
      return ligne(tj.raid, 'ok', remplir(tj.mine_pillee, { nom: nomFlotte(vue, q.flotte), kg: poids(q.kg), objet: nomObjet(q.objet) }), {
        chemin: cheminFlotte(q.flotte),
        libelle: tj.flotte,
      });
    case 'reconnaissance':
      // D1830 : l'éclaireur d'un Raider a vu la colonie.
      return ligne(tj.raid, 'ok', remplir(tj.reconnaissance, { nom: nomFlotte(vue, q.flotte), base: q.base }), { chemin: cheminSurface(q.planete), libelle: tj.reconnaissance_lien });
    case 'observee':
      return ligne(tj.raid, 'alerte', remplir(tj.observee, { par: q.par }), { chemin: cheminBatiment('perimetre'), libelle: textes.jeu.batiments.perimetre.nom });
    case 'demi_tour':
      // Le pillard fait demi-tour sur la route de son raid (D693).
      return ligne(tj.raid, 'info', remplir(tj.demi_tour, { nom: nomFlotte(vue, q.flotte), cible: nomCible(q.cible), temps: duree(Math.max(0, q.retour - m.instant)) }), {
        chemin: cheminFlotte(q.flotte),
        libelle: tj.flotte,
      });
    case 'pillard_echappe':
      // Le pillard poursuivi a fait demi-tour à temps (D693).
      return ligne(tj.source_interception, 'info', remplir(tj.pillard_echappe, { nom: nomFlotte(vue, q.flotte), pillard: q.pillard }), carte(q.flotte));
    case 'mortier_mucus':
      // D814, retiré : seulement dans les anciens journaux.
      return ligne(textes.jeu.vers.nom, 'info', textes.jeu.vers.ancien_mortier);
    case 'ver_attaque':
      // D820 : un ver a attrapé la flotte ; ses véhicules à 0 %, elle rentre comme une flotte tombée.
      return ligne(textes.jeu.vers.nom, 'alerte', remplir(textes.jeu.vers.attaque, { nom: nomFlotte(vue, q.flotte) }), {
        chemin: cheminFlotte(q.flotte),
        libelle: tj.flotte,
      });
    case 'ver_seme':
      // D820 : un ver est sorti derrière la flotte, mais elle l'a semé.
      return ligne(textes.jeu.vers.nom, 'info', remplir(textes.jeu.vers.seme, { nom: nomFlotte(vue, q.flotte) }), {
        chemin: cheminFlotte(q.flotte),
        libelle: tj.flotte,
      });
    case 'tempete_solaire':
      // D815 : des feux partout, puis une pluie.
      return ligne(
        tj.saison,
        'alerte',
        remplir(tj.solaire, { planete: planetes[vue.etat.planete] ?? vue.etat.planete, duree: dureeJeuReel(Math.max(0, q.fin - m.instant)) }),
        { chemin: cheminVue('planete', { genre: 'base' }), libelle: tj.carte },
      );
    case 'stockage_presque_plein':
      // D917 : le stockage d'un bâtiment arrive à 90 % de sa capacité.
      return ligne(
        textes.jeu.batiments[q.batiment].nom,
        'alerte',
        remplir(tj.stockage_presque_plein, { nom: textes.jeu.batiments[q.batiment].nom, pct: nombre(q.pct) }),
        { chemin: cheminBatiment(q.batiment), libelle: textes.jeu.batiments[q.batiment].nom },
      );
    case 'blackout':
      // D811 : les structures énergétiques de la Capitale sont touchées.
      return ligne(
        tj.blackout_source,
        q.abonne ? 'alerte' : 'info',
        remplir(q.abonne ? tj.blackout_abonne : tj.blackout, { duree: dureeJeuReel(Math.max(0, q.fin - m.instant)) }),
        { chemin: '/capitale/reseaux', libelle: tj.blackout_source },
      );
    case 'blackout_annonce':
      // D1130 : la météo annonce l'orage qui fera tomber les réseaux de la Capitale, la veille.
      return ligne(
        tj.blackout_source,
        'alerte',
        remplir(tj.blackout_annonce, { dans: dureeJeuReel(Math.max(0, q.debut - m.instant)), duree: dureeJeuReel(q.fin - q.debut) }),
        { chemin: '/capitale/reseaux', libelle: tj.blackout_source },
      );
    case 'fin_aide_nouveaux':
      // D876 : le palier voté au Parlement est atteint ; la Capitale prévient la fin de ses réseaux offerts.
      return ligne(
        tj.blackout_source,
        'alerte',
        remplir(tj.fin_aide_nouveaux, { points: nombre(q.points), duree: dureeJeuReel(Math.max(0, q.fin - m.instant)) }),
        { chemin: '/capitale/reseaux', libelle: tj.blackout_source },
      );
    case 'facture_reseau': {
      // D860 : la facture du jour d'un réseau de la Capitale.
      const tr = textes.jeu.reseaux;
      const fiches: Record<string, { nom: string }> = tr.fiches;
      const unites: Record<string, string> = tr.unites;
      const valeurs = {
        reseau: fiches[q.reseau]?.nom ?? q.reseau,
        q: nombre(q.conso, 1),
        unite: unites[q.reseau] ?? '',
        cout: nombre(q.cout_tx),
        rendu: nombre(q.rendu_tx),
        avance: nombre(q.avance_tx),
      };
      const texte = q.coupe ? tj.facture_reseau_coupe : q.fin ? tj.facture_reseau_fin : tj.facture_reseau;
      return ligne(tj.blackout_source, q.coupe ? 'alerte' : 'info', remplir(texte, valeurs), { chemin: '/capitale/reseaux', libelle: tj.blackout_source });
    }
    case 'delestage': {
      // D864 : la Capitale sert ses bastions d'abord ; l'abonné ne reçoit plus qu'une part.
      const fiches: Record<string, { nom: string }> = textes.jeu.reseaux.fiches;
      const texte = remplir(tj.delestage, { reseau: fiches[q.reseau]?.nom ?? q.reseau, pct: nombre(q.pct) });
      return ligne(tj.blackout_source, 'alerte', texte, { chemin: '/capitale/composants', libelle: tj.usines });
    }
    case 'alerte_superviseur':
      // Le Superviseur qui a repéré un pillard d'une autre planète prévient la colonie visée (D605, D808).
      return ligne(
        remplir(textes.jeu.planete.superviseur, { n: q.superviseur + 1 }),
        'alerte',
        remplir(q.vehicules > 1 ? tj.alerte_superviseur_n : tj.alerte_superviseur, {
          pillard: q.pillard,
          planete: de(planetes[q.planete] ?? q.planete),
          n: q.vehicules,
          temps: duree(Math.max(0, q.arrivee - m.instant)),
        }),
        { chemin: cheminVue('planete', { genre: 'base' }), libelle: tj.carte },
      );
    case 'poursuivie':
      // Le radar de bord prévient la flotte qu'on la prend en chasse (D43, D692).
      return ligne(
        tj.radar,
        'alerte',
        remplir(tj.poursuivie, {
          nom: nomFlotte(vue, q.flotte),
          intercepteur: q.intercepteur,
          temps: duree(Math.max(0, q.rencontre - m.instant)),
        }),
        carte(q.flotte),
      );
    case 'couverture_combat':
      // La flotte en couverture chez un voisin a défendu sa base (D689).
      return ligne(
        tj.couverture,
        q.flotte_detruite ? 'alerte' : 'ok',
        remplir(q.flotte_detruite ? tj.couverture_perdue : q.repousse ? tj.couverture_repousse : tj.couverture_combat, {
          nom: nomFlotte(vue, q.flotte),
          base: nomCible(q.base, jeu.planete),
          attaquant: q.attaquant,
        }),
      );
    case 'raid_intercepte':
      return ligne(
        tj.source_interception,
        'ok',
        remplir(q.charge ? (q.pillard_detruit ? tj.raid_intercepte_charge_detruit : tj.raid_intercepte_charge) : q.pillard_detruit ? tj.raid_intercepte_detruit : tj.raid_intercepte, { intercepteur: q.intercepteur, pillard: q.pillard }),
      );
    case 'dechets_enleves':
      // Le Centre de recyclage a enlevé des déchets (D664) : la facture compte pour le contrôleur.
      return ligne(tj.saison, 'ok', remplir(textes.jeu.planete.radio_dechets_enleves, { kg: Math.round(q.kg), tx: q.tx }));
    case 'casier_efface':
      return ligne(tj.saison, 'ok', remplir(textes.jeu.planete.radio_casier_efface, { tx: q.tx }));
    case 'eau_chargee':
      // D827 : de l'eau gratuite en Métropole pendant la Tempête solaire.
      return ligne(tj.saison, 'ok', remplir(textes.jeu.planete.radio_eau, { litres: nombre(q.litres) }));
    case 'feu_eteint':
      // D827 : un feu (ou un brasier entier) éteint pour toute la planète.
      return ligne(tj.saison, 'ok', q.brasier ? textes.jeu.planete.radio_brasier : textes.jeu.planete.radio_feu);
    case 'survivants':
      // Des survivants ramenés dans une Métropole (D636).
      return ligne(tj.saison, 'ok', remplir(textes.jeu.planete.radio_survivants, { n: q.nombre, prime: q.prime_tx }));
    case 'survivants_repris':
      // D2074 : pas ramenés à temps : l'État est venu les chercher.
      return ligne(nomFlotte(vue, q.flotte), 'alerte', textes.jeu.planete.radio_survivants_repris);
    case 'ouvrage': {
      // D1873, D1874, D1876 : un filon extrait, un convoi ravitaillé, une réparation pour l'État.
      const to = textes.jeu.ouvrage;
      const quoi = Object.entries(q.contenu).map(([o, n]) => objetCompte(o, n ?? 0)).join(', ');
      const nom = nomFlotte(vue, q.flotte);
      if (q.prime_tx > 0) return ligne(nom, 'ok', remplir(q.sorte === 'convoi' ? to.radio_convoi : to.radio_reparation, { prime: nombre(q.prime_tx), quoi: quoi ? ` ${remplir(to.radio_laisse, { quoi })}` : '' }));
      return ligne(nom, 'ok', remplir(to.radio_extrait, { quoi }));
    }
    case 'fugitif':
      return ligne(nomFlotte(vue, q.flotte), q.gagne ? 'ok' : 'alerte', q.gagne ? textes.jeu.ouvrage.radio_fugitif : textes.jeu.ouvrage.fugitif_file);
    case 'course':
      // D1877 : un médicament livré à temps, ou trop tard.
      return ligne(nomFlotte(vue, q.flotte), q.livre ? 'ok' : 'alerte', remplir(q.livre ? textes.jeu.ouvrage.radio_course : textes.jeu.ouvrage.radio_course_perdue, { lieu: nomStructure(q.structure, jeu.planete), prime: nombre(q.prime_tx) }));
    case 'fugitif_livre':
      return ligne(textes.jeu.journal.saison, 'ok', remplir(textes.jeu.ouvrage.radio_livre, { prime: nombre(q.prime_tx) }));
    case 'annonce': {
      // Un événement public (D636), annoncé par NNN avec ses coordonnées.
      const radio: Record<string, string> = textes.jeu.planete.radio_butins;
      const texte = remplir(radio[q.sorte] ?? radio.crash, { position: coordonnees(q.point, 2) });
      // D1870 : un camp ou un sauvetage n'est d'abord qu'à lui : Savanah le signale, pas NNN.
      const prive = jeu.catalogue?.evenements.sorte.some((s) => s.id === q.sorte && s.prive_s > 0);
      return auPoint(ligne(prive ? nomObjet('charly') : tj.saison, q.sorte === 'attaque' ? 'alerte' : 'info', texte), q.point);
    }
    case 'commandes_publiees':
      // Les commandes du lundi (D289), au Bureau des commandes de la Capitale (D839).
      return ligne(tj.commandes_source, 'info', remplir(tj.commandes_publiees, { planete: planetes[jeu.planete] ?? jeu.planete }), {
        chemin: '/capitale/commandes',
        libelle: tj.commandes_voir,
      });
    case 'commande_remplie':
      return ligne(
        tj.commandes_source,
        'info',
        remplir(tj.commande_remplie, { objet: nomObjet(q.objet).toLowerCase(), pct: nombre(q.pct) }),
        { chemin: '/capitale/commandes', libelle: tj.commandes_voir },
      );
    case 'maree': {
      // La marée change (D299 : pleine d’un côté, mi-marée, pleine de l’autre ; avant les 12 états, haute ou basse).
      const p = textes.jeu.planete;
      const texte = q.maree
        ? (q.maree === 'mi' ? p.radio_maree_mi : p.radio_maree_pleine)
        : q.haute
          ? p.radio_maree_haute
          : p.radio_maree_basse;
      return ligne(tj.saison, 'info', texte, {
        chemin: cheminVue('planete', { genre: 'base' }),
        libelle: tj.carte,
      });
    }
    case 'point_interet': {
      // D2029 : un filon à nu, trouvaille très rare, porte son nom d'événement.
      const interets: Record<string, string> = { ...textes.jeu.planete.butins, ...textes.jeu.planete.interets };
      const texte = remplir(textes.jeu.equipage.radio_interet, {
        nom: (interets[q.sorte] ?? q.sorte).toLowerCase(),
        position: coordonnees(q.point, 2),
      });
      // D2076 : et de quelle flotte vient l'annonce : on sait où se trouve l'équipier.
      return auPoint(ligne(`${nomObjet(q.equipier)} · ${nomFlotte(vue, q.flotte)}`, 'info', texte), q.point);
    }
    case 'quete_ligue':
      // D2053 : une étape de la quête de métier est faite.
      return ligne(textes.jeu.ligues.liste[q.ligue].nom, 'ok', remplir(textes.jeu.quetes.metier_faite, { but: texteMetier(q.ligue, q.etape), aide: aide(q) }));
    case 'exode':
      // D2050 : la colonie a quitté une planète perdue.
      return ligne(tj.saison, 'info', remplir(textes.jeu.exode.radio, { planete: (textes.jeu.planetes as Record<string, string>)[q.depuis] ?? q.depuis }));
    case 'quete': {
      // D1871 : l'étape d'une quête, repérée par Savanah ; sans étape, la quête est finie.
      const etape = q.etape ? texteEtape(q.quete, q.etape) : undefined;
      if (!q.point || !etape?.radio) return ligne(tj.saison, 'ok', texteQuete(q.quete)?.fin ?? '');
      return auPoint(ligne(nomObjet('charly'), 'info', remplir(etape.radio, { position: coordonnees(q.point, 2) })), q.point);
    }
    case 'vibrations':
      // D1131 : un ver va surgir derrière la flotte.
      return ligne(textes.jeu.radio.vibrations, 'alerte', remplir(textes.jeu.radio.ver_teaser, { nom: nomFlotte(vue, q.flotte) }), carte(q.flotte));
    case 'danger_traverse': {
      // Une flotte arrivée après un danger (D615) : le temps perdu, l'état perdu par véhicule.
      const tp = textes.jeu.planete;
      const nom = (tp.dangers as Record<string, { nom: string }>)[q.sorte]?.nom ?? q.sorte;
      const effets = [
        q.retard_s > 0 ? remplir(tp.danger_retard, { temps: dureeJeuReel(q.retard_s) }) : '',
        q.degats_pct > 0 ? remplir(tp.danger_degats, { pct: nombre(q.degats_pct) }) : '',
      ].filter(Boolean);
      return ligne(nomFlotte(vue, q.flotte), q.degats_pct > 0 ? 'alerte' : 'info', remplir(tp.radio_danger, { danger: nom, effets: effets.join(', ') }), carte(q.flotte));
    }
  }
}
