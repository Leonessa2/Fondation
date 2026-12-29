// D1152 (Preda, 17/12 : « pas de bouton remorquage : cela doit être suggéré par l'Aide de camp via le visiophone,
// seulement si la flotte est enlisée ; pareil si la flotte est à sec, l'Aide de camp doit suggérer les solutions
// possibles. Il faut appliquer ce principe à tout, et que ce soit un réglage désactivable par le joueur ») : les conseils
// de l'Aide de camp. Un problème de la base ou d'une flotte devient un conseil dans le visiophone, avec les solutions en
// boutons ; les pages ne portent plus de bouton de dépannage. Le joueur les coupe dans le menu de son compte.

import type { Action } from '../types/Action';
import type { VueBase } from '../types/VueBase';
import { nomCible, nomVille } from './villes';
import textes from '../textes/fr.json';
import { jeu } from './base.svelte';
import { alertes } from './batiments';
import { combattants } from './combat.svelte';
import { CHEMIN_PLANETE, cheminFlotte, cheminSurface } from './ecrans';
import { allures, aSec, enPanne, escale, estA, finRaid, nomFlotte, nomLieu } from './flottes';
import { nombre, rebours, remplir } from './format';
import { appelsDe, cleAppel, direAppel, nomAppel, peutAider, prixAu } from './depannages.svelte';
import { bastions, etatBastion } from './front';
import { hordeVue } from './hordes';
import { menaces } from './menaces.svelte';
import { TUTO } from './visio.svelte';

/** Une solution : une action à jouer, ou une page où aller. */
export type Solution = { libelle: string; action?: Action; reussite?: string; vers?: string; /** Le lieu à ouvrir sur la carte. */ lieu?: string; /** Ce qu'elle coûte (TX). */ prix?: number };
export type Conseil = { id: string; texte: string; grave: boolean; solutions: Solution[] };

const t = textes.jeu.conseils;

/** D1813 : le bastion que la Capitale demande au Support de secourir. */
function appelCapitale(vue: VueBase): { bastion: number; nom: string; pct: number; arrivee: number } | null {
  const appels = (vue.etat.hordes ?? []).flatMap((h) => {
    const b = h.bastion;
    if (b == null || h.arrivee <= vue.maintenant || vue.etat.flottes.some((f) => f?.couverture?.base === `bastion:${b}`)) return [];
    const e = etatBastion(vue, b, vue.maintenant);
    return e && e.tombe_le == null ? [{ bastion: b, nom: bastions()[b]?.nom ?? '', pct: e.etat_pct, arrivee: h.arrivee }] : [];
  });
  return appels.sort((a, b) => a.pct - b.pct || a.arrivee - b.arrivee)[0] ?? null;
}

/** Les conseils du moment (vide pendant la prise en main : l'Aide de camp guide déjà). */
export function conseils(vue: VueBase): Conseil[] {
  if (vue.etat.tutoriel < TUTO.LIBRE) return [];
  const liste: Conseil[] = [];
  // D1452 : un pillard repéré vise la base (ou en repart chargé) : prévenir sur toutes les pages, pas seulement sur la carte.
  for (const m of menaces.liste) {
    const reste = finRaid(m) - vue.maintenant;
    if (!m.mienne || reste <= 0 || (m.demi_tour != null && !m.charge) || m.poursuivants.length > 0) continue;
    liste.push({
      id: `pillard:${m.id}`,
      texte: remplir(m.charge ? t.pillard_charge : t.pillard, { nom: m.pillard, temps: rebours(reste) }),
      grave: true,
      solutions: [{ libelle: t.voir_pillard, vers: CHEMIN_PLANETE, lieu: `pillard${m.id}` }],
    });
  }
  // D2032 : un groupe de l'Essaim repéré par une flotte : le contact qui vient, et de quoi passer au large.
  for (const r of vue.reperees) {
    const nom = nomFlotte(vue, r.flotte);
    const enRoute = vue.etat.flottes[r.flotte]?.trajet != null;
    const texte = r.contact == null ? t.groupe_passe : r.traque ? t.groupe_traque : enRoute ? t.groupe : t.groupe_arret;
    const solutions: Solution[] = [{ libelle: t.voir_groupe, vers: CHEMIN_PLANETE, lieu: `horde-${r.horde}` }];
    if (enRoute && r.contact != null && !r.traque) solutions.unshift({ libelle: t.contourner, action: { type: 'contourner', flotte: r.flotte }, reussite: remplir(t.contourne, { nom }) });
    liste.push({ id: `groupe:${r.horde}:${r.flotte}`, texte: remplir(texte, { nom, temps: rebours(Math.max(0, (r.contact ?? 0) - vue.maintenant)) }), grave: r.contact != null, solutions });
  }
  // Une mission d'extermination que personne n'a prise : la mieux payée, à qui a une flotte armée.
  const libre = (vue.etat.hordes ?? [])
    .filter((h) => h.mission && !h.mission.prise_par && h.mission.expire_le > vue.maintenant && hordeVue(vue, h, vue.maintenant))
    .sort((a, b) => b.mission!.prime_tx - a.mission!.prime_tx)[0];
  if (libre && !vue.etat.hordes?.some((h) => h.mission?.mienne) && vue.etat.flottes.some((f) => f && combattants(f) > 0)) {
    liste.push({
      id: `extermination:${libre.id}`,
      texte: remplir(t.extermination, { n: libre.mission!.superviseur + 1, tx: nombre(libre.mission!.prime_tx) }),
      grave: false,
      solutions: [{ libelle: t.voir_groupe, vers: CHEMIN_PLANETE, lieu: `horde-${libre.id}` }],
    });
  }
  // D1844 : des missiles viennent sur la base.
  for (const m of menaces.missiles) {
    // D1845 : un Support est prévenu de ceux qu'il peut abattre.
    if (m.courte || m.arrivee <= vue.maintenant || (!m.mienne && !((m.rencontre ?? 0) > vue.maintenant))) continue;
    const vise = m.structure ?? m.cible;
    const texte = m.mienne ? t.missiles : vise ? t.support_missiles : t.support_missiles_loin;
    liste.push({ id: `missiles:${m.id}`, texte: remplir(texte, { nom: m.tireur, cible: nomCible(vise ?? '', jeu.planete), temps: rebours(m.arrivee - vue.maintenant) }), grave: true, solutions: [{ libelle: textes.jeu.tirs.voir, vers: CHEMIN_PLANETE, lieu: `missiles${m.id}` }] });
  }
  // D1810, D1813 : un Support est prévenu des pillards qui visent les colonies des autres, et des bastions que la Capitale lui
  // demande de secourir : le plus abîmé de ceux sur qui une horde marche, tant qu'aucune de ses flottes n'y va.
  if (vue.etat.ligue === 'support') {
    for (const m of menaces.liste) {
      const reste = finRaid(m) - vue.maintenant;
      if (m.mienne || reste <= 0 || (m.demi_tour != null && !m.charge) || m.poursuivants.length > 0) continue;
      liste.push({
        id: `pillard:${m.id}`,
        // D1827 : il vise une colonie, ou une structure de l'État.
        texte: remplir(m.charge ? t.support_charge : m.structure ? t.support_attaque : t.support_pillard, { nom: m.pillard, cible: nomCible(m.structure ?? m.cible, jeu.planete), temps: rebours(reste) }),
        grave: true,
        solutions: [{ libelle: m.structure && !m.charge ? t.voir_attaque : t.voir_pillard, vers: CHEMIN_PLANETE, lieu: `pillard${m.id}` }],
      });
    }
    const appel = appelCapitale(vue);
    if (appel)
      liste.push({
        id: `appel:${appel.bastion}`,
        texte: remplir(t.appel, { nom: appel.nom, temps: rebours(appel.arrivee - vue.maintenant) }),
        grave: false,
        solutions: [{ libelle: t.voir_bastion, vers: CHEMIN_PLANETE, lieu: `bastion${appel.bastion}` }],
      });
  }
  // D1834 : un Raider dont une flotte armée attend dans une Métropole ennemie : ses cibles.
  if (vue.etat.ligue === 'raider') {
    const planetes = jeu.catalogue!.metropole.planete;
    for (const [numero, f] of vue.etat.flottes.entries()) {
      const ville = f && f.vaisseaux.length > 0 && combattants(f) > 0 ? escale(f, vue.maintenant) : null;
      const la = ville ? planetes.find((p) => p.villes.includes(ville)) : undefined;
      if (!ville || !la || la.id === jeu.planete) continue;
      liste.push({
        id: `cibles:${numero}:${ville}`,
        texte: remplir(t.raider_cibles, { nom: nomFlotte(vue, numero), ville: nomVille(ville) }),
        grave: false,
        solutions: [{ libelle: t.voir_cibles, vers: cheminSurface(la.id) }],
      });
    }
  }
  // D1814 : un Logistic est prévenu des flottes qui l'appellent.
  for (const a of appelsDe(vue)) {
    // Déjà à côté avec de quoi l'aider : le geste est dans « À faire » (arrivees.ts).
    if (vue.etat.flottes.some((f) => f && f.vaisseaux.length > 0 && !f.trajet && estA(f, a.point) && peutAider(f.soute, a))) continue;
    liste.push({
      id: cleAppel(a),
      texte: remplir(a.convoi === undefined ? textes.jeu.depannage.conseil : textes.jeu.depannage.conseil_convoi, { base: nomAppel(a.base), quoi: direAppel(a), tx: prixAu(a.besoins) }),
      grave: false,
      solutions: [{ libelle: a.convoi === undefined ? t.voir_flotte : textes.jeu.depannage.voir_convoi, vers: CHEMIN_PLANETE, lieu: cleAppel(a) }],
    });
  }
  const prix = jeu.catalogue!.flottes.regles.remorquage_tx;
  const tx = nombre(prix);
  const remorquer = (numero: number): Solution => ({
    libelle: remplir(t.remorquer, { tx }),
    prix,
    action: { type: 'remorquer', flotte: numero },
    reussite: textes.jeu.flotte.remorquee,
  });
  for (const [numero, flotte] of vue.etat.flottes.entries()) {
    if (!flotte || flotte.vaisseaux.length === 0) continue;
    const nom = nomFlotte(vue, numero);
    const voir: Solution = { libelle: t.voir_flotte, vers: cheminFlotte(numero) };
    // D1431 : des Marines sans rations : ils marchent moins vite, et leur état baisse.
    const allure = Math.min(1, ...allures(flotte).values());
    if (allure < 1 && !flotte.saut) {
      liste.push({
        id: `affames:${numero}`,
        texte: remplir(t.affames, { nom, n: nombre(allure * 100), min: nombre(jeu.catalogue!.flottes.unites.repas.etat_min_pct) }),
        grave: !estA(flotte, vue.base),
        solutions: [voir],
      });
    }
    const prise = vue.prises_maree.find((p) => p.flotte === numero);
    if (prise) {
      // Enlisée : la mer l'a prise ; elle attend, ou on la remorque.
      liste.push({
        id: `enlisee:${numero}`,
        texte: remplir(t.enlisee, { nom, lieu: nomLieu(vue, flotte.position), temps: rebours(Math.max(0, prise.liberation - vue.maintenant)) }),
        grave: true,
        solutions: [remorquer(numero), voir],
      });
    } else if ((aSec(flotte) || enPanne(flotte)) && !flotte.trajet && !flotte.saut && !estA(flotte, vue.base)) {
      liste.push({
        id: `a_sec:${numero}`,
        texte: remplir(enPanne(flotte) ? t.en_panne : t.a_sec, { nom, lieu: nomLieu(vue, flotte.position) }),
        grave: true,
        solutions: [remorquer(numero), voir],
      });
    }
  }
  // D1429 (Preda, Q-ERG4) : les points à régler de la base restent dans « À faire » ; ici, seulement l'attaque annoncée.
  for (const a of alertes(vue).filter((x) => x.cle === 'vague')) {
    liste.push({ id: `base:${a.cle ?? a.texte}`, texte: a.texte, grave: a.grave, solutions: [{ libelle: a.action, vers: a.vers }] });
  }
  return liste;
}
