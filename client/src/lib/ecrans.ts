// Les écrans du jeu et leur adresse.

export const ECRANS = ['base', 'centrale', 'production', 'entrepot', 'metropole', 'classement'] as const;
export type Ecran = (typeof ECRANS)[number];

export const CHEMINS: Record<Ecran, string> = {
  base: '/',
  centrale: '/centrale',
  production: '/production',
  entrepot: '/entrepot',
  metropole: '/metropole',
  classement: '/classement',
};

/** L'écran de jeu qui correspond à une adresse (aucun si ce n'est pas une adresse du jeu). */
export function ecranDe(chemin: string): Ecran | null {
  return ECRANS.find((ecran) => CHEMINS[ecran] === chemin) ?? null;
}
