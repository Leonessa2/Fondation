// Ce que les vues Espace et Galaxie cinématiques ont en commun dans le jeu (D816) : la taille de l'écran,
// les liens des moteurs qui changent d'écran sans recharger la page, et l'arrêt propre du rendu WebGL2.

import { aller } from '../etat.svelte';
import { STYLE, type Moteur } from './cinematique';

/** En dessous de cette largeur, la mise en page mobile des planches (390 × 844). */
const MOBILE = 700;

export type Taille = { w: number; h: number; mob: boolean };

/** Suit la taille d'un élément ; le moteur est relancé à la nouvelle taille quand elle se stabilise. */
export function suivreTaille(el: HTMLElement, rappel: (taille: Taille) => void): () => void {
  let minuterie: ReturnType<typeof setTimeout> | undefined;
  const lire = () => {
    const w = Math.round(el.clientWidth);
    const h = Math.round(el.clientHeight);
    if (w > 0 && h > 0) rappel({ w, h, mob: w < MOBILE });
  };
  const observateur = new ResizeObserver(() => {
    clearTimeout(minuterie);
    minuterie = setTimeout(lire, 200);
  });
  observateur.observe(el);
  lire();
  return () => {
    clearTimeout(minuterie);
    observateur.disconnect();
  };
}

/** Le DOM d'une planche, à la taille de l'écran. */
export function domA(dom: { pc: string; mob: string }, taille: Taille): string {
  return (taille.mob ? dom.mob : dom.pc).replaceAll('__W__', String(taille.w)).replaceAll('__H__', String(taille.h));
}

/** Un lien des moteurs (VUE SURFACE, GALAXIE, ↩ HÉLIA) mène à un écran du jeu, sans recharger la page ;
 *  le moteur le retient d'abord (preventDefault) le temps de son animation, puis le clique lui-même. */
export function suivreLien(evenement: MouseEvent) {
  if (evenement.defaultPrevented || evenement.button !== 0 || evenement.ctrlKey || evenement.metaKey || evenement.shiftKey) return;
  const lien = (evenement.target as Element | null)?.closest?.('a');
  const vers = lien?.getAttribute('href');
  if (!vers || !vers.startsWith('/')) return;
  evenement.preventDefault();
  aller(vers);
}

/** Lance un moteur sur sa racine ; la fonction rendue l'arrête et rend le contexte WebGL2 au navigateur. */
export function lancer<M extends Moteur>(moteur: M, racine: HTMLElement): () => void {
  // Le grain animé des planches (ses images clés), posé une fois dans la page.
  if (!document.getElementById('cinema-style')) {
    const style = document.createElement('style');
    style.id = 'cinema-style';
    style.textContent = STYLE;
    document.head.append(style);
  }
  moteur.componentDidMount();
  return () => {
    moteur.componentWillUnmount();
    for (const toile of racine.querySelectorAll('canvas')) {
      const gl = toile.getContext('webgl2');
      gl?.getExtension('WEBGL_lose_context')?.loseContext();
    }
  };
}
