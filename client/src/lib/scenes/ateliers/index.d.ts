// Types du moteur des scènes d'atelier (D1230), copié de la maquette par outils/scenes-ateliers.mjs.
import type { CleScene } from '../moteur';

export function creer(cle: CleScene, image: string): HTMLDivElement;
export function dessiner(cle: CleScene, t: number): boolean;
export function regler(moule: string, mat: string, coule: boolean): void;
export function plafonner(n: number): void;
export function figer(cyc: number | null): void;
export function liberer(cle: CleScene): void;
