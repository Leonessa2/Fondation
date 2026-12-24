// L'action principale de la page ouverte (« Fabriquer », « Couler »…) : la barre des onglets, qui reste en haut quand la
// page défile, la garde sous la main. La page l'annonce, la barre la montre (Batiment.svelte).
export type Principale = { bouton: string; agir: () => void };

let annoncee = $state.raw<Principale | null>(null);

export const principale = {
  get action(): Principale | null {
    return annoncee;
  },
};

/**
 * À l'ouverture d'une page : `lire` rend son action du moment, ou rien s'il n'y a rien à faire ; `place` rend l'endroit de la
 * page où se trouve son bouton : tant qu'il est sous l'écran, la barre des onglets le montre aussi.
 */
export function annoncerPrincipale(lire: () => Principale | null, place: () => HTMLElement | null = () => null): void {
  $effect(() => {
    const la = place();
    if (!la) return;
    const vu = new IntersectionObserver(([e]) => (cadre.cachee = !e.isIntersecting));
    vu.observe(la);
    return () => {
      vu.disconnect();
      cadre.cachee = false;
    };
  });
  $effect(() => {
    const mienne = lire();
    annoncee = mienne;
    return () => {
      // La page suivante a pu annoncer la sienne avant que celle-ci se ferme.
      if (annoncee === mienne) annoncee = null;
    };
  });
}

/**
 * La barre des bâtiments : sa hauteur ; si les onglets sont venus se coller dessous (la page a défilé) ; et si le bouton de
 * l'action principale est hors de l'écran.
 */
export const cadre = $state({ haut: 0, colle: false, cachee: false });
