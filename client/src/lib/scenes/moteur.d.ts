// Types du moteur des scènes du Fonctionnement (moteur.js, fabriqué par outils/scenes-fonctionnement.mjs, D1142).

/** Les scènes : poste de coulée de la Fonderie, Façonneuse, Assembleuse (portée, pas branchée), Constructeur. */
export type CleScene = 'o' | 'sf' | 'sa' | 'sc';

export function creer(cle: CleScene, image: string): HTMLDivElement;
export function dessiner(cle: CleScene, t: number): void;
export function regler(moule: string, mat: string, coule: boolean): void;
export function plafonner(n: number): void;
export function figer(cyc: number | null): void;
export function liberer(cle: CleScene): void;
