// Types des moteurs cinématiques (cinematique.js, fabriqué par maquettes/audit-ui/v4/sources/gen_client.js, D816).

/** Un point à l'écran, vu par la caméra de la vue Espace. */
export type PointEcran = { x: number; y: number; w: number; ok: boolean; k: number };

/** Ce que la vue Espace donne à chaque image à qui dessine par-dessus (les flottes en saut, D600). */
export type Image = {
  proj: (p: number[]) => PointEcran;
  /** La position d'une planète (son identifiant : teide, meride…) à l'heure de la vue. */
  pos: (id: string) => number[];
  /** L'opacité des repères (0 pendant l'arrivée et les voyages). */
  ui: number;
  now: number;
};

export type Fiche = { tag: string; info: string; rows?: string[][]; href?: string };

/** D757 : la préparation seule d'un moteur, d'avance et hors de la page (chauffe.ts). */
export type Preparation = {
  toile: HTMLCanvasElement;
  racine: { dataset: Record<string, string> };
  /** D'abord les calculs gardés d'une visite à l'autre, puis les programmes. */
  etape: 'calculs' | 'programmes';
  /** Les programmes à demander, un par un. */
  file: (() => unknown)[];
  /** Vrai quand la carte graphique a fini celui-ci. */
  pret?: (programme: unknown) => boolean;
  /** Machine trop limitée, ou sans carte graphique. */
  refus?: boolean;
};

/** Un moteur : on le crée, on l'ajuste, on le lance, on l'arrête. */
export declare class Moteur {
  constructor(props: Record<string, unknown>);
  componentDidMount(): void;
  componentWillUnmount(): void;
  start(): void;
  chauffe?: Preparation;
}

export declare class MoteurEspace extends Moteur {
  /** Les fiches des planètes et des portes, par identifiant. */
  FI: Record<string, Fiche>;
  parImage?: (image: Image) => void;
  /** D1432 : les lignes de saut de la fiche d'une planète (nom, valeur, couleur), à la place de l'horloge de la planche. */
  face?: (id: string) => string[][];
  /** D1563 : l'heure du jeu (heures réelles depuis l'instant zéro) : les planètes sont dessinées où elles sont. */
  heure?: () => number;
  /** Les planètes : rayon de l'orbite (a), tours par jour (N), part de tour à l'instant zéro (L0). */
  PM: Record<string, { a: number; N: number; L0: number }>;
}

export declare class MoteurGalaxie extends Moteur {}

export const DOM_ESPACE: { pc: string; mob: string };
export const DOM_GALAXIE: { pc: string; mob: string };
export const STYLE: string;
