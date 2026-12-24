import type { OutilMontage } from '../../types/OutilMontage';
import type { TempsBras } from '../../types/TempsBras';

export type PlanHall = { pistes: TempsBras[][]; total: number; allume: number };
export type PoseBras = { pt: [number, number, number]; etape?: { id: string }; outil?: OutilMontage };
export class Hall {
  constructor(toile: HTMLCanvasElement, ombre?: number);
  /** Faux : pas de WebGL 2. */
  readonly pret: boolean;
  cam: { a: number; h: number; d: number };
  charger(gabarit: string, objet: string, etapes: { id: string; outil: OutilMontage }[], bras: number): boolean;
  dessiner(t: number, plan: PlanHall, o: { surligne?: string | null; vif?: number; dpr?: number; holo?: boolean }): PoseBras[] | null;
  /** Où tombe un point du hall sur la toile, en pixels CSS. */
  ecran(p: [number, number, number]): [number, number];
  fermer(): void;
}
