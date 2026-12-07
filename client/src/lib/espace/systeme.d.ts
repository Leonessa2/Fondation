// Types du moteur de la vue Espace (systeme.js, repris de la maquette).

export type LigneFiche = { k: string; v: string; c: string };
export type ValeursEspace = {
  clock: string;
  cursor: string;
  playLabel: string;
  playIcon: string;
  cardDisp: string;
  systems: { n: string; c: string; tip: string; on: boolean; go: () => void }[];
  pl: { name: string; tag: string; color: string; info: string; rows: LigneFiche[]; btn: string; link: number };
  togglePlay: () => void;
  resetView: () => void;
  followSel: () => void;
};

export class Systeme {
  constructor(props: Record<string, unknown>);
  state: { sel: string | null; sys: string; playing: boolean };
  wrap: HTMLElement;
  cv: HTMLCanvasElement;
  card: HTMLElement;
  follow: string | null;
  /** La planète du colon (D684). */
  chezSoi: string;
  focus: string;
  camT: { yaw: number; pitch: number; dist: number };
  changed: (() => void) | undefined;
  /** Les flottes en saut (D600), dessinées en routes animées. Temps du jeu en secondes. */
  routes: { de: string; vers: string; depart: number; arrivee: number; decalage: number; label: string }[];
  componentDidMount(): void;
  componentWillUnmount(): void;
  setState(o: Record<string, unknown>): void;
  renderVals(): ValeursEspace;
}
