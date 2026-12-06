// Les enseignes des compagnies (maquettes Metropole et Compagnie) : sigle et couleurs.

import { BANNIERES, IMAGES, photoObjet } from './images';

/** Les quartiers d'une Métropole (D73, maquette v4 D577), chacun avec sa couleur et son image provisoire. */
export const QUARTIERS: { id: string; couleur: string; image: string | undefined }[] = [
  { id: 'marchand', couleur: '#43d1ff', image: BANNIERES.quai },
  { id: 'industrie', couleur: '#f0b429', image: BANNIERES.fonderie },
  { id: 'promenade', couleur: '#b48cff', image: BANNIERES.spatioport },
];

/** Une adresse /metropole/<ville>/<id> qui mène à un quartier plutôt qu'à une enseigne. */
export function estQuartier(id: string | null): boolean {
  return id !== null && QUARTIERS.some((q) => q.id === id);
}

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
  // Le Centre de recyclage (D646) : rachat d'occasion et revente. Pas de catalogue : il ouvre en jeu libre.
  { id: 'recyclage', sigle: 'RC', fond: '#13201a', encre: '#b8f5c8', vif: '#5fe08a', quartier: 'industrie' },
  // CoyoTech (D648) : drones d'espionnage et d'exploration. Violet « classifié » (D72).
  { id: 'coyotech', sigle: 'CT', fond: '#170d2b', encre: '#c9a6ff', vif: '#a66bff', quartier: 'industrie' },
  // Open Security (D647) : contrats de défense temporaire. Cyan sur marine (D72). Pas de catalogue.
  { id: 'open_security', sigle: 'OS', fond: '#0a1a33', encre: '#5fe6ff', vif: '#5fe6ff', quartier: 'industrie' },
  // Defense Steel (D643) : les lasers du Périmètre. Orange militaire (D72).
  { id: 'defense_steel', sigle: 'DS', fond: '#1c1d16', encre: '#ff8a1f', vif: '#ff8a1f', quartier: 'industrie' },
  { id: 'astrocasse', sigle: 'AC', fond: '#0e2a3d', encre: '#9ef0ff', vif: '#5fd8ff', quartier: 'industrie' },
  { id: 'total', sigle: 'LP', fond: '#e3221b', encre: '#0a0a0a', vif: '#ff5a52', quartier: 'promenade' },
  { id: ANNONCES, sigle: 'PR', fond: '#6a2cff', encre: '#f6f1ff', vif: '#b48cff', quartier: 'promenade' },
  // Le Comptoir (D645) : objets à prix fixe entre colons. Pas de catalogue : il ouvre en jeu libre.
  { id: 'comptoir', sigle: 'CO', fond: '#0b1a2b', encre: '#e8f3ff', vif: '#43d1ff', quartier: 'marchand' },
  // La Chambre de Commerce : les ligues (D584). Pas de catalogue : elle ouvre en jeu libre.
  { id: 'chambre', sigle: 'CH', fond: '#0c1a33', encre: '#f0b429', vif: '#f0b429', quartier: 'marchand' },
  // Le Tiki Bar (D642) : cadeaux à un autre colon. Pas de catalogue : il ouvre en jeu libre.
  { id: 'tiki_bar', sigle: 'TB', fond: '#2b0f1e', encre: '#ffb03d', vif: '#ff7a59', quartier: 'promenade' },
  // L'Avis de Recherche (D602) : affiche papier, encre rouge (D99, maquette « Compagnie »). Pas de catalogue.
  { id: 'avis', sigle: 'AR', fond: '#e9e2d0', encre: '#1a1210', vif: '#c4161c', quartier: 'promenade' },
];

/** L'image de la vitrine d'une enseigne (maquette v4) : des images déjà dans le jeu, provisoires. */
export const IMAGES_ENSEIGNES: Record<string, string | undefined> = {
  sellr: photoObjet('minerai_brut'),
  repair: IMAGES.metropole,
  orebay: photoObjet('ferrite'),
  cashcaillou: photoObjet('cuprite'),
  chambre: BANNIERES.commandement,
  avis: BANNIERES.perimetre,
  coop_miniere: photoObjet('robx'),
  agency: photoObjet('turbine'),
  latter_electronics: photoObjet('baie'),
  astrocasse: photoObjet('cargo'),
  comptoir: photoObjet('plaque'),
  recyclage: photoObjet('robx'),
  open_security: BANNIERES.perimetre,
  coyotech: photoObjet('buggy'),
  defense_steel: photoObjet('tourelle'),
  total: photoObjet('charbon'),
  [ANNONCES]: photoObjet('buggy'),
};

/** L'enseigne d'une compagnie ; Sellr par défaut (une ancienne commande, par exemple). */
export function enseigneDe(compagnie: string): Enseigne {
  return ENSEIGNES.find((e) => e.id === compagnie) ?? ENSEIGNES[1];
}
