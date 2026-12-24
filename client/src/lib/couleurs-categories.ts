// D971 (Preda, 14/12 : « un système de couleur discret pour identifier facilement à quel groupe appartient
// l'item ») : une teinte par catégorie d'objet, la même partout (Entrepôt, Wiki). Discrète : un liseré et une
// pastille, jamais un fond plein.
const TEINTES: Record<string, string> = {
  ressource: '#d9a441',
  roche: '#a8876a',
  vivre: '#7fd36a',
  piece: '#9fb3c8',
  combustible: '#e0703a',
  munition: '#e05555',
  equipement: '#43d1ff',
  robot: '#5fe0a0',
  mecha: '#5fe0a0',
  baie: '#6f8cff',
  personnel: '#b48cff',
  equipage: '#f08cc0',
  ia: '#7fe8ff',
  outil: '#c8cf6a',
  module: '#e8c05a',
  vehicule: '#3fc0b0',
  vaisseau: '#4aa8ff',
  defense: '#ff8a5a',
  kit: '#c98a5a',
  kit_vehicule: '#d9a07a',
  document: '#e8e0c8',
  machine: '#8a96a6',
  train: '#b0a090',
  plan: '#d6d6a0',
};

/** La teinte d'une catégorie d'objet ; gris pour une catégorie inconnue. */
export function teinteCategorie(categorie: string): string {
  return TEINTES[categorie] ?? '#8a96a6';
}
