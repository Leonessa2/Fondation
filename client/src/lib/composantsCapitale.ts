// D1163, D1164, D1165 (lot T8) : les composants de la Capitale, présentés comme les bâtiments d'une colonie. Ses ateliers
// (Foreuse à Assembleuse) sont ceux du moteur (capitale_production) ; la Centrale, l'Entrepôt, la Résidence, la Caserne
// et le Périmètre rassemblent ce que la page Usines montrait. Sans Gare (D1164 : ses trains partent d'elle-même).
import { BATIMENTS, COMBUSTIBLES, PIECES } from './icones';
import { BANNIERES, IMAGES, photoObjet } from './images';
import munitions from '../images/obj_munitions.webp';

export type IdComposant =
  | 'centrale'
  | 'eaux'
  | 'usine_gaz'
  | 'entrepot'
  | 'foreuse'
  | 'raffinerie'
  | 'fonderie'
  | 'faconneuse'
  | 'assembleuse'
  | 'caserne'
  | 'perimetre'
  | 'chantier';

export type Composant = {
  id: IdComposant;
  /** Sa famille dans la barre (un filet entre deux familles, comme la colonie). */
  famille: number;
  icone: { trace: string; couleur: string };
  image: string | undefined;
  /** Un atelier du moteur (`PlanCapitale.batiments`). */
  atelier: boolean;
};

// PROVISOIRE (D1165) : la Résidence et la Caserne prennent le symbole du Commandement, en attendant les leurs.
export const COMPOSANTS: Composant[] = [
  // D1400 (Preda, 20/12) : les Bâtiments-Capital : le Réacteur Elec (ex-Centrale), la Station des eaux, l'Usine à gaz.
  { id: 'centrale', famille: 0, icone: BATIMENTS.centrale, image: BANNIERES.centrale, atelier: false },
  // D1409 : chacun son symbole et sa photo.
  { id: 'eaux', famille: 0, icone: PIECES.pompe, image: photoObjet('eau') ?? BANNIERES.centrale, atelier: false },
  { id: 'usine_gaz', famille: 0, icone: COMBUSTIBLES.gaz, image: photoObjet('gaz') ?? BANNIERES.centrale, atelier: false },
  { id: 'entrepot', famille: 1, icone: BATIMENTS.entrepot, image: BANNIERES.entrepot, atelier: false },
  { id: 'foreuse', famille: 2, icone: BATIMENTS.foreuse, image: BANNIERES.foreuse, atelier: true },
  { id: 'raffinerie', famille: 2, icone: BATIMENTS.raffinerie, image: BANNIERES.raffinerie, atelier: true },
  { id: 'fonderie', famille: 2, icone: BATIMENTS.fonderie, image: BANNIERES.fonderie, atelier: true },
  { id: 'faconneuse', famille: 3, icone: BATIMENTS.faconneuse, image: BANNIERES.faconneuse, atelier: true },
  { id: 'assembleuse', famille: 3, icone: BATIMENTS.assembleuse, image: munitions, atelier: true },
  // D1402 : la Résidence n'est plus un bâtiment de la Capitale : ce sont les Résidences de la carte (infrastructures).
  { id: 'caserne', famille: 4, icone: BATIMENTS.commandement, image: IMAGES.predaciens, atelier: false },
  { id: 'perimetre', famille: 5, icone: BATIMENTS.perimetre, image: BANNIERES.perimetre, atelier: false },
  // D1167 : son Chantier, ses robots ouvriers qui la réparent.
  { id: 'chantier', famille: 5, icone: BATIMENTS.chantier, image: BANNIERES.chantier, atelier: false },
];

export const composant = (id: string | null): Composant | null => COMPOSANTS.find((c) => c.id === id) ?? null;

/** Les familles de la barre, dans l'ordre. */
export function familles(): Composant[][] {
  const groupes: Composant[][] = [];
  for (const c of COMPOSANTS) (groupes[c.famille] ??= []).push(c);
  return groupes.filter(Boolean);
}

/** L'ordre des objets de son stock : la chaîne, puis le reste. */
export const ORDRE_STOCK = [
  'roche_profonde',
  'petrole',
  'charbon',
  'ferrite',
  'lingot_fer',
  'plaque',
  'vis',
  'tourelle_garnison',
  'munitions_normale',
  'carburant',
  'habitant',
  'escouade',
];
export const rangStock = (o: string) => (ORDRE_STOCK.indexOf(o) < 0 ? ORDRE_STOCK.length : ORDRE_STOCK.indexOf(o));
