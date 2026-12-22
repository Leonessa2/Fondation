// D1527 : le courant de la base quand on prévoit (monter un niveau, allumer le bouclier). Les machines au ralenti tirent
// moins : on compte avec ce que la base demande quand tout tourne, et avec ce que la Centrale peut donner. À la main,
// c'est ce qu'elle donne à sa charge ; en automatique, elle suit la demande : c'est son maximum.
import type { VueBase } from '../types/VueBase';

export function courantPossible(vue: VueBase): number {
  const b = vue.bilan;
  return vue.etat.centrale.mode === 'auto' ? b.capacite_mw : b.centrale.net_mw + b.reseau_mw;
}

/** Vrai si `mw` de plus dépasseraient ce que la Centrale peut donner, toutes machines en marche. */
export function tropDeCourant(vue: VueBase, mw: number): boolean {
  return vue.bilan.demande_pleine_mw + mw > courantPossible(vue) + 1e-9;
}
