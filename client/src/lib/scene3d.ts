// D1501, D1503 : la scène 3D des combats (public/combat/cinema.html, D1463) montrée par le jeu. La page est de la même
// origine : on cache son tableau de bord pour mettre le nôtre, et on peut prendre son horloge (`__pas`). Sans 3D sur
// l'appareil, elle passe d'elle-même à l'ancien replay : `prendre` rend alors null, et le jeu montre autre chose.

import textes from '../textes/fr.json';

type Vecteur = [number, number, number];

export interface Scene {
  B: { t: number; n: number; fin: number; INTRO: number; SAL: number; s?: { x: number; y: number; z: number; r: number; h: number } };
  M: { niveau: number };
  cam: { oeil: Vecteur; vise: Vecteur; fov: number; map: number; sujet: Vecteur; ouv: number };
  avance(dt: number): void;
  camera(dt: number): void;
  dessine(): void;
  lance(combat: unknown): Promise<void>;
  saut(t: number): void;
}
type Fenetre = Window & { __cine?: Scene; __pas?: number; __fixe?: number };

/** Ce que le jeu dessine lui-même par-dessus : le tableau de bord du replay ne se montre pas. */
const HABILLAGE = '.side,.mid,.logo,.ctl,.tabs,.res,.fx,.voile{display:none!important}';

/** Attend que la scène soit prête et cache son tableau de bord. `horloge` : le jeu décide de l'instant montré. Rend null si
 *  l'appareil ne peut pas la montrer. */
export async function prendre(cadre: HTMLIFrameElement, horloge = false, delai_ms = 25_000): Promise<Scene | null> {
  const debut = performance.now();
  let habillee = false;
  while (performance.now() - debut < delai_ms) {
    if (!cadre.isConnected) return null;
    const f = cadre.contentWindow as Fenetre | null;
    const doc = cadre.contentDocument;
    if (f && doc?.body && f.location.pathname.endsWith('/replay.html')) return null;
    if (f && doc?.head && f.location.pathname.endsWith('/cinema.html')) {
      // `__fixe` : la page ne juge plus elle-même sa vitesse ; c'est le jeu qui règle la qualité.
      if (horloge) f.__pas = f.__fixe = 1;
      if (!habillee) {
        const style = doc.createElement('style');
        style.textContent = HABILLAGE;
        doc.head.append(style);
        habillee = true;
      }
      if (doc.body?.dataset.erreur) return null;
      if (doc.body?.dataset.pret && f.__cine?.B) return f.__cine;
    }
    await new Promise((r) => setTimeout(r, 60));
  }
  return null;
}

/** D1512 : dans tout replay, le bleu est au joueur et le rouge à l'adversaire, même quand c'est lui qui se défend ; et le
 *  bilan parle clair (« état restant » plutôt que « conservé »). */
export function auxCouleursDuJoueur(cadre: HTMLIFrameElement, subi: boolean): void {
  const doc = cadre.contentDocument;
  if (!doc?.head || !cadre.contentWindow?.location.pathname.endsWith('/cinema.html')) return;
  if (subi) {
    const style = doc.createElement('style');
    style.textContent = INVERSE;
    doc.head.append(style);
  }
  const carte = doc.getElementById('card');
  if (!carte) return;
  const observateur = new MutationObserver(() => {
    for (const h of carte.querySelectorAll('.cmp h4')) {
      if (h.textContent?.endsWith(' · conservé')) h.textContent = h.textContent.replace(' · conservé', ` · ${textes.jeu.combat.etat_restant}`);
    }
  });
  observateur.observe(carte, { childList: true, subtree: true });
}
const INVERSE = `
.A .who,.A .lab,.cmp .a h4{color:var(--red)}.D .who,.D .lab,.cmp .d h4{color:var(--blue)}
.A .lab{border-left-color:var(--dl)}.D .lab{border-right-color:rgba(86,189,255,.6)}
.A .val i{background:linear-gradient(90deg,var(--d1),var(--d2))}
.D .val i{background:linear-gradient(270deg,rgba(25,105,185,.95),rgba(40,140,230,.72))}
.A .tac{color:#ffd0d5}.A .tac em{background:var(--d1)}.D .tac{color:#bfe5ff}.D .tac em{background:rgba(40,130,220,.55)}`;

// --- D1503 : la base vivante ------------------------------------------------------------------------------------------

type Couleur = [number, number, number];
/** La lumière d'un lieu à une heure : ce que cinema.js appelle un ciel. */
export interface Ciel {
  soleil: Vecteur;
  solc: Couleur;
  haut: Couleur;
  bas: Couleur;
  terre: Couleur;
  brume: number;
  cirrus: number;
  etoiles: number;
  expo: number;
}

/** Une base au repos, telle que la scène la lit : ses tourelles, son bouclier, son usure ; personne en face. */
export function preparerBase(planete: string, tourelles: number, bouclier: boolean, sante: number): unknown {
  const unites = [{ camp: 'D', type: 'bat' }, ...Array.from({ length: tourelles }, () => ({ camp: 'D', type: 'tour' }))];
  return {
    base: true,
    lieu: planete,
    unites,
    salves: [[]],
    sante: [unites.map(() => 1), unites.map(() => 1)],
    sante_base: [sante, sante],
    bouclier: bouclier ? [1, 1] : undefined,
    titre: '',
    noms: ['', ''],
    issue: { k: '', h: '', txt: '' },
  };
}

/** Le plein jour de chaque planète (les autres prennent celui de Teide), comme dans cinema.js. */
const JOURS: Record<string, { solc: Couleur; haut: Couleur; bas: Couleur; terre: Couleur; brume: number; cirrus: number }> = {
  teide: { solc: [6.2, 4.7, 3.3], haut: [0.085, 0.2, 0.44], bas: [0.8, 0.62, 0.47], terre: [0.17, 0.115, 0.07], brume: 0.72, cirrus: 0.9 },
  aliare: { solc: [5.6, 3.8, 2.5], haut: [0.11, 0.14, 0.3], bas: [0.74, 0.47, 0.33], terre: [0.18, 0.095, 0.06], brume: 0.62, cirrus: 1 },
  celean: { solc: [5.4, 4.5, 3.6], haut: [0.06, 0.17, 0.36], bas: [0.56, 0.6, 0.62], terre: [0.1, 0.1, 0.095], brume: 0.9, cirrus: 0.9 },
};
/** Le soleil rasant, puis la nuit : sa lumière est celle d'une lune. */
const RASANT = { solc: [4.9, 2.1, 0.85] as Couleur, haut: [0.035, 0.06, 0.17] as Couleur, bas: [0.52, 0.25, 0.18] as Couleur, terre: [0.05, 0.036, 0.04] as Couleur };
const NUIT = { solc: [0.42, 0.56, 0.86] as Couleur, haut: [0.006, 0.012, 0.034] as Couleur, bas: [0.03, 0.05, 0.085] as Couleur, terre: [0.012, 0.015, 0.022] as Couleur };

const borne = (a: number, b: number, x: number): number => {
  const t = Math.min(1, Math.max(0, (x - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
const mele = (a: Couleur, b: Couleur, t: number): Couleur => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];

/** Le ciel d'une planète à une heure du jeu (0 à 24) : le soleil se lève à 6 h et se couche à 20 h, la lune prend la suite. */
export function ciel(planete: string, heure: number): Ciel {
  const j = JOURS[planete] ?? JOURS.teide;
  const jour = (heure - 6) / 14;
  const haut = Math.sin(jour * Math.PI);
  // 1 en plein jour, 0 quand le soleil touche l'horizon ; puis la nuit, elle, monte de 0 à 1.
  const clair = borne(0.05, 0.62, haut);
  const nuit = borne(0.02, -0.3, haut);
  const bas = 1 - clair;
  const a = -2.45 + (jour - 0.5) * 1.5;
  // La nuit, la lune éclaire de côté ; elle ne descend jamais sous l'horizon.
  const h = nuit > 0.5 ? 0.52 : Math.max(0.1, haut * 0.78);
  const angle = nuit > 0.5 ? -2.2 : a;
  const n = Math.hypot(Math.cos(angle), h, Math.sin(angle));
  const eteint = nuit > 0.5 ? borne(0.5, 1, nuit) : 1 - borne(0.1, 0.5, nuit);
  const solc = nuit > 0.5 ? NUIT.solc : mele(j.solc, RASANT.solc, bas);
  return {
    soleil: [Math.cos(angle) / n, h / n, Math.sin(angle) / n],
    solc: [solc[0] * eteint, solc[1] * eteint, solc[2] * eteint],
    haut: mele(mele(j.haut, RASANT.haut, bas), NUIT.haut, nuit),
    bas: mele(mele(j.bas, RASANT.bas, bas), NUIT.bas, nuit),
    terre: mele(mele(j.terre, RASANT.terre, bas), NUIT.terre, nuit),
    brume: j.brume + (1 - j.brume) * bas,
    cirrus: j.cirrus,
    etoiles: nuit,
    expo: 1 + 0.2 * bas + 0.35 * nuit,
  };
}

export interface BaseHabitee {
  /** L'heure change : la lumière aussi. */
  poser(c: Ciel): void;
  /** La base a changé (une tourelle, le bouclier) : la scène se refait. */
  refaire(donnees: unknown): Promise<void>;
  /** La machine peine : un cran de qualité en moins ; faux s'il n'y en a plus. */
  alleger(): boolean;
  /** Une image de plus ; faux si la scène n'est plus là. */
  vivre(dt: number, temps: number): boolean;
}

/** Prend la scène pour y montrer la base au repos : ni combat, ni tir, et une caméra qui en fait lentement le tour. */
export async function habiter(cadre: HTMLIFrameElement): Promise<BaseHabitee | null> {
  const s = await prendre(cadre, true);
  if (!s) return null;
  let c: Ciel | null = null;
  const M = s.M as { niveau: number; c: HTMLCanvasElement; dimensionne(l: number, h: number): void; rendu(o: Record<string, unknown>): void };
  const dessin = M.rendu.bind(M);
  M.rendu = (o) => dessin(c ? { ...o, ciel: { ...(o.ciel as object), ...c } } : o);
  const calmer = () => {
    const B = s.B as Scene['B'] & { ambiance(dt: number): void };
    B.INTRO = B.fin = 1e9;
    B.ambiance = () => {};
  };
  calmer();
  // D1540 : la carte graphique peut perdre la scène (un replay lourd ouvert par-dessus) ou ne plus rendre que du noir : de
  // temps en temps, huit pixels sur huit de l'image suffisent à le voir.
  const temoin = document.createElement('canvas');
  temoin.width = temoin.height = 8;
  const pixels = temoin.getContext('2d', { willReadFrequently: true });
  let perdue = false;
  M.c.addEventListener('webglcontextlost', () => (perdue = true));
  let regarde = 0;
  let noires = 0;
  const eteinte = (temps: number): boolean => {
    if (!pixels || temps - regarde < 1.2) return false;
    regarde = temps;
    pixels.drawImage(M.c, 0, 0, 8, 8);
    noires = pixels.getImageData(0, 0, 8, 8).data.some((v, i) => i % 4 !== 3 && v > 3) ? 0 : noires + 1;
    return noires >= 2;
  };
  return {
    poser: (x) => void (c = x),
    async refaire(d) {
      await s.lance(d);
      calmer();
    },
    alleger() {
      if (M.niveau >= 4) return false;
      M.niveau += 1;
      M.dimensionne(M.c.width, M.c.height);
      return true;
    },
    vivre(dt, temps) {
      if (perdue || !cadre.isConnected || !cadre.contentWindow || (cadre.contentWindow as Fenetre).__cine !== s) return false;
      const b = s.B.s;
      if (!b) return true;
      s.avance(dt);
      const a = 2.55 + 0.34 * Math.sin(temps / 47);
      const r = b.r * 2.1 + 1.2;
      s.cam.oeil = [b.x + Math.cos(a) * r, b.y + b.h * (0.62 + 0.1 * Math.sin(temps / 31)) + 0.7, b.z + Math.sin(a) * r];
      // La base se tient à droite de l'image : à gauche, la page écrit.
      const [ux, uz] = [-Math.sin(a), Math.cos(a)];
      const cote = b.r * 0.84;
      s.cam.vise = [b.x + ux * cote, b.y + b.h * 0.42, b.z + uz * cote];
      s.cam.sujet = [b.x, b.y + b.h * 0.3, b.z];
      s.cam.map = r;
      s.cam.ouv = 0;
      s.cam.fov = 0.5;
      (s.cam as unknown as { haut: Vecteur }).haut = [0, 1, 0];
      s.dessine();
      return !eteinte(temps);
    },
  };
}
