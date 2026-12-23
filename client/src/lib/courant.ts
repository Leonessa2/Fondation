// Le courant de la base quand on prévoit (monter un niveau, allumer le bouclier) : ce que la Centrale peut donner. À la
// main, ce qu'elle donne à sa charge ; en automatique, elle suit la demande : son maximum.
import type { VueBase } from '../types/VueBase';

export function courantPossible(vue: VueBase): number {
  const b = vue.bilan;
  return vue.etat.centrale.mode === 'auto' ? b.capacite_mw : b.centrale.net_mw + b.reseau_mw;
}

/** Vrai si `mw` de plus dépasseraient ce que la Centrale peut donner. */
export function tropDeCourant(vue: VueBase, mw: number): boolean {
  return vue.bilan.demande_mw + mw > courantPossible(vue) + 1e-9;
}
