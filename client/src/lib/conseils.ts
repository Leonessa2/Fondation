// D1152 (Preda, 17/12 : « pas de bouton remorquage : cela doit être suggéré par l'Aide de camp via le visiophone,
// seulement si la flotte est enlisée ; pareil si la flotte est à sec, l'Aide de camp doit suggérer les solutions
// possibles. Il faut appliquer ce principe à tout, et que ce soit un réglage désactivable par le joueur ») : les conseils
// de l'Aide de camp. Un problème de la base ou d'une flotte devient un conseil dans le visiophone, avec les solutions en
// boutons ; les pages ne portent plus de bouton de dépannage. Le joueur les coupe dans le menu de son compte.

import type { Action } from '../types/Action';
import type { VueBase } from '../types/VueBase';
import textes from '../textes/fr.json';
import { jeu } from './base.svelte';
import { alertes } from './batiments';
import { CHEMIN_PLANETE, cheminCompagnie, cheminFlotte } from './ecrans';
import { allures, aSec, estA, finRaid, nomFlotte, nomLieu } from './flottes';
import { nombre, rebours, remplir } from './format';
import { menaces } from './menaces.svelte';
import { TUTO } from './visio.svelte';

/** Une solution : une action à jouer, ou une page où aller. */
export type Solution = { libelle: string; action?: Action; reussite?: string; vers?: string; /** Le lieu à ouvrir sur la carte. */ lieu?: string; /** Ce qu'elle coûte (TX). */ prix?: number };
export type Conseil = { id: string; texte: string; grave: boolean; solutions: Solution[] };

const t = textes.jeu.conseils;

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
        solutions: [{ libelle: t.acheter_rations, vers: cheminCompagnie('defense_steel') }, voir],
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
    } else if (aSec(flotte) && !flotte.trajet && !flotte.saut && !estA(flotte, vue.base)) {
      liste.push({
        id: `a_sec:${numero}`,
        texte: remplir(t.a_sec, { nom, lieu: nomLieu(vue, flotte.position) }),
        grave: true,
        solutions: [remorquer(numero), voir],
      });
    }
  }
  // D1429 (Preda, Q-ERG4) : les points à régler de la base restent dans « À faire » ; ici, seulement l'attaque annoncée.
  // D1366 : la première horde a son panneau, en tête de la base.
  for (const a of alertes(vue).filter((x) => x.cle === 'vague' && !vue.etat.vague?.premiere)) {
    liste.push({ id: `base:${a.cle ?? a.texte}`, texte: a.texte, grave: a.grave, solutions: [{ libelle: a.action, vers: a.vers }] });
  }
  return liste;
}
