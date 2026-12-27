// Types du moteur des scènes d'atelier (D1230), copié de la maquette par outils/scenes-ateliers.mjs.

/** Les scènes : Fonderie, Façonneuse, Assembleuse, Constructeur, Centrale, Recycleur, Raffinerie, Fusionneur, Entrepôt, Cuisine, Quai, Gare, Labo, Lance-missiles, Excavation, Spatioport, Périmètre, Caserne, Bourse, Chantier, Commandement. */
export type CleScene = 'o' | 'sf' | 'sa' | 'sc' | 'ce' | 're' | 'rf' | 'fu' | 'en' | 'cu' | 'qu' | 'ga' | 'la' | 'lm' | 'ex' | 'sp' | 'pe' | 'ca' | 'bo' | 'ch' | 'cm';

export function creer(cle: CleScene, image: string): HTMLDivElement;
export function dessiner(cle: CleScene, t: number): boolean;
export function regler(moule: string, metal: string): void;
export function plafonner(n: number): void;
export function figer(cyc: number | null): void;
export function liberer(cle: CleScene): void;
