// D1464 : au téléphone, les barres du haut (ressources, lieux) se rangent quand le joueur descend dans une page, et reviennent
// dès qu'il remonte, change de page, ou qu'un geste l'attend dans l'une d'elles.
export const barres = $state({ rangees: false });

/** Un geste de la prise en main attend dans les barres : elles restent. */
const visees = () => document.querySelector('.cadre .rangee .clignote, .cadre .bande .encadre, .cadre .haut .clignote') !== null;

export function deplierBarres(): void {
  barres.rangees = false;
}

/** Suit le défilement d'une page. */
export function tasser(page: HTMLElement, actif: boolean) {
  let suivi = actif;
  let haut = 0;
  let sens = 0;
  /** Ranger les barres change la hauteur de la page : le défilement que cela provoque ne compte pas. */
  let muet = 0;
  function ranger(oui: boolean): void {
    if (barres.rangees === oui) return;
    barres.rangees = oui;
    muet = performance.now() + 350;
    sens = 0;
  }
  function defiler(): void {
    const y = page.scrollTop;
    const pas = y - haut;
    haut = y;
    if (!suivi || performance.now() < muet) return;
    if (y < 24) return ranger(false);
    sens = Math.sign(pas) === Math.sign(sens) ? sens + pas : pas;
    // Une page à peine plus haute que l'écran ne range rien : elle n'aurait plus de quoi défiler.
    if (sens > 48 && page.scrollHeight - page.clientHeight > 220 && !visees()) ranger(true);
    else if (sens < -24) ranger(false);
  }
  page.addEventListener('scroll', defiler, { passive: true });
  return {
    update(a: boolean) {
      suivi = a;
      if (!a) barres.rangees = false;
    },
    destroy() {
      page.removeEventListener('scroll', defiler);
    },
  };
}
