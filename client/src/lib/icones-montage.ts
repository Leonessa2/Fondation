// D1628 : les quatre outils des bras du Constructeur (tracés de 24 × 24).
import type { OutilMontage } from '../types/OutilMontage';

export const TRACES: Record<OutilMontage, string> = {
  soudure: 'M4 20 13 11M11 9l4 4M15 13l4-7-7 3M4 14v-2M6 16H4M10 20v2',
  vissage: 'm12 2 8.5 5v10L12 22l-8.5-5V7zM15.6 12a3.6 3.6 0 1 1-7.2 0 3.6 3.6 0 0 1 7.2 0z',
  levage: 'M12 2v8M12 10a4.5 4.5 0 1 1-4.5 4.5M7 4h10',
  cablage: 'M8 3v5M16 3v5M6 8h12v3a6 6 0 0 1-12 0zM12 17v5',
};
export const OUTILS = Object.keys(TRACES) as OutilMontage[];
