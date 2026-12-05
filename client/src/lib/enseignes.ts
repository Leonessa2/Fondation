// Les enseignes des compagnies (maquettes Metropole et Compagnie) : sigle et couleurs.

/** Fond de l'enseigne, encre, couleur vive. */
export type Enseigne = { id: string; sigle: string; fond: string; encre: string; vif: string; quartier: string };

/** Les annonces de missions (D541). */
export const ANNONCES = 'preums';

export const ENSEIGNES: Enseigne[] = [
  { id: 'repair', sigle: 'RE', fond: '#ff7a2f', encre: '#0b0b0b', vif: '#ff7a2f', quartier: 'marchand' },
  { id: 'sellr', sigle: 'SE', fond: '#ffc414', encre: '#0b0b0b', vif: '#ffc414', quartier: 'marchand' },
  { id: 'orebay', sigle: 'OB', fond: '#2f6bff', encre: '#f4f8ff', vif: '#6f9dff', quartier: 'marchand' },
  { id: 'cashcaillou', sigle: 'CC', fond: '#1f8f4d', encre: '#f1ffe0', vif: '#4fd68a', quartier: 'marchand' },
  { id: 'coop_miniere', sigle: 'CM', fond: '#0a0d07', encre: '#c8ff00', vif: '#c8ff00', quartier: 'industrie' },
  { id: 'agency', sigle: 'AG', fond: '#1d1b22', encre: '#ff4f8b', vif: '#ff4f8b', quartier: 'industrie' },
  { id: 'latter_electronics', sigle: 'LE', fond: '#d4ff2a', encre: '#0b0d05', vif: '#d4ff2a', quartier: 'industrie' },
  { id: 'total', sigle: 'LP', fond: '#e3221b', encre: '#0a0a0a', vif: '#ff5a52', quartier: 'promenade' },
  { id: ANNONCES, sigle: 'PR', fond: '#6a2cff', encre: '#f6f1ff', vif: '#b48cff', quartier: 'promenade' },
];

/** L'enseigne d'une compagnie ; Sellr par défaut (une ancienne commande, par exemple). */
export function enseigneDe(compagnie: string): Enseigne {
  return ENSEIGNES.find((e) => e.id === compagnie) ?? ENSEIGNES[1];
}
