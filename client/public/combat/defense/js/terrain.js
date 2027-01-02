// Le terrain : des tuiles hexagonales que l'on creuse une ou deux à la fois. Une douve entoure la colonie, six tranchées en partent ; elles se rejoignent, se percent, et font un labyrinthe.
import { atan2, cos, dix, hypot, racine10, sin } from './calcul.js';
/** La taille des engins et des bêtes, celle des hommes et de leur bunker : petits devant la colonie. */
export const ECH = .60, HOM = .65;
export const P = 3.95, RP = P / Math.sqrt(3), RAYON = 54, GX = 2 * RAYON + 1, NB = GX * GX, DZ = P * Math.sqrt(3) / 2, ROUTE = .90, MUR = .22, FOND = .92;
/** L'anneau : l'hexagone de route autour de la colonie, où roulent ses véhicules. A : son bord du dehors ; de : celui de la colonie ; n : l'arrondi de ses angles. */
export const DOUVE = { A: 7.75, de: 5.85, n: 10 };
/** La colonie et son anneau sont en terre pleine, au niveau du sol (HAUT : 0, ni creusés ni surélevés) ; de t0 à t1, comptés depuis la colonie, une rampe descend dans chacune des six tranchées. */
export const HAUT = 0, RAMPES = { t0: 8.3, t1: 13.5, fin: 13.825 };
const NORM = [0, 1, 2, 3, 4, 5].map((k) => [cos((k + .5) * Math.PI / 3), sin((k + .5) * Math.PI / 3)]);
/** À quelle distance du milieu passe l'hexagone arrondi qui contient le point (x, z), compté depuis la colonie. */
export const hexa = (x, z) => { let s = 0, m = 0; for (const [a, b] of NORM) { const d = x * a + z * b; if (d > 0) { s += dix(d); m = Math.max(m, d); } } return racine10(s, m * 1.2); };
export const BASE = { x: 0, z: 1, k: 3.6, r: 5.04, dome: 6.95, sol: 6.32 };
/** Les six côtés d'une tuile, dans l'ordre où l'on tourne : est, sud-est, sud-ouest, ouest, nord-ouest, nord-est. */
export const DIR = [0, 1, 2, 3, 4, 5].map((k) => [cos(k * Math.PI / 3), sin(k * Math.PI / 3)]);
const AX = [[1, 0], [0, 1], [-1, 1], [-1, 0], [0, -1], [1, -1]], H = P / 2;
/** Le terrain est un grand hexagone : 54 anneaux de tuiles autour de la colonie. Une case se range par sa ligne r et son rang q. */
const num = (q, r) => (Math.max(Math.abs(q), Math.abs(r), Math.abs(q + r)) > RAYON ? -1 : (r + RAYON) * GX + q + RAYON);
const QR = Array.from({ length: NB }, (_, c) => [c % GX - RAYON, ((c / GX) | 0) - RAYON]);
export const VALIDE = QR.map(([q, r], c) => num(q, r) === c);
/** À combien de tuiles de la colonie est une case. */
export const ANNEAU = Uint8Array.from(QR, ([q, r]) => Math.max(Math.abs(q), Math.abs(r), Math.abs(q + r)));
export const rang = (c) => QR[c], caseDe = num;
export const mil = (c) => { const [q, r] = QR[c]; return [BASE.x + P * (q + r / 2), BASE.z + DZ * r]; };
export const cel = (x, z) => { const r = (z - BASE.z) / DZ, q = (x - BASE.x) / P - r / 2, s = -q - r; let a = Math.round(q), b = Math.round(r); const c = Math.round(s), dq = Math.abs(a - q), dr = Math.abs(b - r), ds = Math.abs(c - s); if (dq > dr && dq > ds) a = -b - c; else if (dr > ds) b = -a - c; return num(a, b); };
const VOIS = new Int16Array(NB * 6).fill(-1); QR.forEach(([q, r], c) => { if (VALIDE[c]) for (let d = 0; d < 6; d++) VOIS[c * 6 + d] = num(q + AX[d][0], r + AX[d][1]); });
export const voisine = (c, d) => VOIS[c * 6 + d];
const tourneM = (m, r) => { for (; r > 0; r--) m = ((m << 1) | (m >> 5)) & 63; return m; }, tourneQ = ([q, r], n) => { for (; n > 0; n--) [q, r] = [-r, q + r]; return [q, r]; };
/** Les six portes : la tuile devant, et le côté de cette tuile qui touche la colonie. */
export const PORTES = ['Est', 'Sud-est', 'Sud-ouest', 'Ouest', 'Nord-ouest', 'Nord-est'].map((nom, k) => ({ nom, k, c: num(AX[k][0] * 3, AX[k][1] * 3), d: (k + 3) % 6 }));
/** Les douze cases de la douve : seules les six tranchées de départ y débouchent. */
export const DOUVES = []; for (let c = 0; c < NB; c++) if (VALIDE[c] && ANNEAU[c] === 2) DOUVES.push(c);
/** Les rochers : des tuiles où l'on ne creuse pas. Toujours les mêmes, par petits amas ; jamais près de la colonie, ni sur les six lignes droites qui en partent. */
const tire = (a, b) => { let t = Math.imul(a * 374761393 + b * 668265263 + 97, 0x5bd1e995); t = Math.imul(t ^ (t >>> 15), 1274126177); return ((t ^ (t >>> 13)) >>> 0) / 4294967296; };
export const ROCS = (() => { const L = new Set(), met = (q, r) => { const c = num(q, r); if (c >= 0 && ANNEAU[c] > 4 && q && r && q + r) L.add(c); }; for (let c = 0; c < NB; c++) { if (!VALIDE[c]) continue; const [q, r] = QR[c]; if (tire(q, r) > .018) continue; met(q, r); for (let k = 0; k < 6; k++) if (tire(q * 7 + k, r * 5 - k) < .30) met(q + AX[k][0], r + AX[k][1]); } return [...L]; })();
/** L'ennemi garde toujours au moins ce nombre d'arrivées : on peut en raccorder, jamais tout fermer. */
export const AXES = 3;

const V = (...L) => L.reduce((m, k) => m | (1 << k), 0);
/** Les pièces : une ou deux tuiles, jamais plus. Chaque tuile : [q, r, côtés ouverts, équipement]. rare : son poids au tirage. */
export const PIECES = {
  droite: { nom: 'Tranchée', L: [[0, 0, V(0, 3)]], rare: 6 }, longue: { nom: 'Longue', L: [[0, 0, V(0, 3)], [1, 0, V(0, 3)]], rare: 5 },
  virage: { nom: 'Courbe', L: [[0, 0, V(3, 1)]], rare: 7 }, lacet: { nom: 'Lacet', L: [[0, 0, V(3, 1)], [0, 1, V(4, 0)]], rare: 6 },
  epingle: { nom: 'Épingle', L: [[0, 0, V(3, 2)]], rare: 5 }, boucle: { nom: 'Demi-tour', L: [[0, 0, V(3, 1)], [0, 1, V(4, 2)]], rare: 6 },
  zigzag: { nom: 'Zigzag', L: [[0, 0, V(3, 2)], [-1, 1, V(5, 0)]], rare: 5 }, fourche: { nom: 'Fourche', L: [[0, 0, V(3, 1, 5)]], rare: 5 },
  branche: { nom: 'Embranchement', L: [[0, 0, V(0, 3, 1)]], rare: 5 }, croix: { nom: 'Croisement', L: [[0, 0, V(0, 3, 1, 4)]], rare: 4 },
  poste: { nom: 'Poste de tir', L: [[0, 0, 0, 'poste']], rare: 3 }, garde: { nom: 'Courbe et poste', L: [[0, 0, V(3, 1)], [1, -1, 0, 'poste']], rare: 3 },
  depot: { nom: 'Soute à munitions', L: [[0, 0, 0, 'depot']], rare: 3 },
  /* ne se tire pas au sort : il se bâtit quand on veut, contre du fer */ bunker: { nom: 'Bunker', L: [[0, 0, 0, 'bunker']], rare: 0 },
};
const cote = (a, b) => { const d = Math.abs(a - b) % 6; return Math.min(d, 6 - d); };
/** Le milieu de l'arc qui joint deux côtés : son centre et son rayon. */
const rond = (a, b) => { const X = DIR[a][0] + DIR[b][0], Z = DIR[a][1] + DIR[b][1], k = H / (1 + DIR[a][0] * DIR[b][0] + DIR[a][1] * DIR[b][1]); return [X * k, Z * k, hypot(X * k - DIR[a][0] * H, Z * k - DIR[a][1] * H)]; };
const PAIRES = Array.from({ length: 64 }, (_, m) => { const R = []; for (let a = 0; a < 6; a++) if ((m >> a) & 1) for (let b = a + 1; b < 6; b++) if ((m >> b) & 1) R.push(cote(a, b) === 3 ? [1, DIR[a][0], DIR[a][1]] : [0, ...rond(a, b)]); return R; });
/** Une carte donne un lot : tant de fois la même pièce. */
export const LOTS = { droite: 20, longue: 14, virage: 12, lacet: 10, epingle: 5, boucle: 8, zigzag: 8, fourche: 4, branche: 4, croix: 3, poste: 3, garde: 3, depot: 1 };
/** Les pièces qui vont droit, et celles qui tournent : la main garde toujours une de chaque. */
export const DROITES = ['longue', 'droite'], COURBES = ['virage', 'lacet', 'boucle', 'zigzag', 'epingle'];
/** À quelle distance du milieu de la tranchée se trouve le point (u, v) d'une tuile de côtés m. */
export function loin(m, u, v) { let d = 9; for (const p of PAIRES[m]) d = Math.min(d, p[0] ? Math.abs(u * p[2] - v * p[1]) : Math.abs(hypot(u - p[1], v - p[2]) - p[3])); return d; }
/** Au bord d'une tuile, à quelle distance du côté le plus proche. */
export const bordure = (u, v) => { let b = 9; for (const d of DIR) b = Math.min(b, H - u * d[0] - v * d[1]); return b; };
/** L'emplacement de tourelle d'une tuile : au bord de la tranchée, là où il reste le plus de place. */
const PLACE = new Map(), place = (m) => { if (PLACE.has(m)) return PLACE.get(m); let b = [0, 0], s = -9; for (let i = 0; i < 48; i++) for (let l = .4; l < 2; l += .06) { const a = i * Math.PI / 24, u = cos(a) * l, v = sin(a) * l, n = Math.min(loin(m, u, v) - ROUTE - .60, bordure(u, v) - .40); if (n > s + 1e-6) { s = n; b = [u, v]; } } /* un carrefour trop large n'a plus de bord où monter une tourelle */ if (s < -.42) b = null; else b = b.map((v) => Math.round(v * 1000) / 1000); PLACE.set(m, b); return b; };
/** Le milieu de la tranchée d'une tuile, son sens, et la paroi où se fixe un piège : en face de la tourelle, ou à l'extérieur d'un virage serré. */
export function milieu(m, e) {
  const p = PAIRES[m].find((q) => q[0]) || PAIRES[m][0], o = { u: 0, v: 0, c: 1, s: 0, nx: 0, nz: 0, w: ROUTE }; if (PAIRES[m].length > 1) { o.trois = 1; if (p[0]) { o.c = p[1]; o.s = p[2]; } o.nx = -o.s; o.nz = o.c; return o; }
  if (p[0]) { o.c = p[1]; o.s = p[2]; } else { const l = hypot(p[1], p[2]), k = (l - p[3]) / l; o.u = p[1] * k; o.v = p[2] * k; o.c = -p[2] / l; o.s = p[1] / l; o.R = p[3]; o.X = p[1]; o.Z = p[2]; } const g = (e ? (e[0] - o.u) * -o.s + (e[1] - o.v) * o.c > 0 : 1) ? -1 : 1, f = !p[0] && p[3] < H * 1.1 ? -g : g; o.nx = -o.s * f; o.nz = o.c * f; return o;
}
/** La pièce k tournée de r sixièmes de tour : ses tuiles, prêtes à poser. */
/** L'emplacement de tourelle d'une tuile. */
export const piece = (m, o) => (o === 'depot' || o === 'bunker' ? null : m ? place(m) : [0, 0]);
export const tournee = (k, r) => PIECES[k].L.map(([q, s, m0, o]) => { const [a, b] = tourneQ([q, s], r), m = tourneM(m0, r); return { q: a, r: b, m, o: o || '', e: o === 'depot' || o === 'bunker' ? null : m ? place(m) : [0, 0] }; });

/** L'ennemi se montre à tant de tuiles d'un front. */
export const LARGE = 6;

const tuile = (m, o, e) => ({ m, o, e, f: '', p: '', g: '', h: '' });
export class Terrain {
  constructor() { this.d = Array(NB).fill(null); this.b = new Uint8Array(NB); this.m = new Float32Array(NB); for (let c = 0; c < NB; c++) this.b[c] = !VALIDE[c] ? 3 : ANNEAU[c] < 2 ? 2 : ANNEAU[c] === 2 ? 4 : 0; for (const c of ROCS) this.b[c] = 1; /* le premier hexagone autour de l'anneau reste plein : on ne creuse qu'au-delà, à partir des six tranchées */ for (let c = 0; c < NB; c++) if (VALIDE[c] && ANNEAU[c] === 3) this.b[c] = 5; for (const q of PORTES) { this.b[q.c] = 0; const s = tournee('droite', q.k)[0]; this.d[q.c] = tuile(s.m, '', s.e); } }
  /** Le terrain vient de changer : ce que l'on en avait déduit ne vaut plus. */
  neuf() { this.E_ = this.F_ = this.C_ = this.fer = null; }
  copie() { const t = Object.create(Terrain.prototype); t.d = this.d.map((q) => q && { ...q }); t.b = this.b; t.mi = this.mi; t.m = this.m.slice(); return t; }
  /** Ces cases portent une mine de l'Excavation : elles ne se creusent pas. */
  mines(L) { this.b = this.b.slice(); this.mi = L; for (const c of L) if (!this.d[c]) this.b[c] = 6; this.neuf(); return this; }
  /** Les tuiles couvertes par la pièce posée en c, ou rien si elle sort du terrain. */
  couvre(L, c) { const [q0, r0] = QR[c], R = []; for (const q of L) { const n = num(q0 + q.q, r0 + q.r); if (n < 0) return null; R.push([n, q]); } return R; }
  /** La terre que l'ennemi peut atteindre à pied depuis le large. */
  dehors() {
    if (this.E_) return this.E_; let h = 0; for (let c = 0; c < NB; c++) if (this.d[c] && ANNEAU[c] > h) h = ANNEAU[c]; const but = Math.min(RAYON, h + 1), E = new Uint8Array(NB), Q = []; for (let c = 0; c < NB; c++) if (!this.d[c] && !this.b[c] && ANNEAU[c] >= but) { E[c] = 1; if (ANNEAU[c] === but) Q.push(c); }
    for (let i = 0; i < Q.length; i++) for (let k = 0; k < 6; k++) { const v = voisine(Q[i], k); if (v < 0 || E[v] || this.d[v] || this.b[v]) continue; E[v] = 1; Q.push(v); } return (this.E_ = E);
  }
  /** Ce que deviendrait le terrain si l'on posait la pièce : ses tuiles, et celles qu'elle perce. Une tranchée qui en touche une autre par un bout s'y ouvre. Rien si c'est interdit. */
  plan(L, c) {
    const R = this.couvre(L, c); if (!R) return null; for (const [q] of R) if (this.b[q] || this.d[q]) return null; const neuf = new Map(R.map(([q, s]) => [q, { m: s.m, o: s.o, e: s.e }])), M = new Map(), de = []; let route = 0, touche = 0, suit = 0, liens = 0;
    for (const [q, s] of neuf) { const m0 = s.m; if (m0) route = 1; for (let k = 0; k < 6; k++) { const v = voisine(q, k), a = (m0 >> k) & 1, dos = (k + 3) % 6, in_ = v >= 0 && neuf.get(v), w = v >= 0 && !in_ ? this.d[v] : null; if (in_) { if (((in_.m >> dos) & 1) !== a) return null; continue; }
      if (w) { touche = 1; const o = (w.m >> dos) & 1; if ((a && !w.m) || (o && !m0)) return null; if (!a && !o) continue; if (a && o) suit++; else { liens++; if (o) s.m |= 1 << k; else { /* une rampe ne se perce pas */ if (w.f === 'barricade' || ANNEAU[v] === 3) return null; M.set(v, (M.get(v) ?? w.m) | (1 << dos)); } } de.push(v); continue; }
      if (v >= 0 && this.b[v] === 4) { touche = 1; if (a) { liens++; de.push(-1); } continue; } if (a && v >= 0 && this.b[v]) return null; } if (s.m !== m0) s.e = place(s.m); }
    if (route ? !de.length : !touche) return null; if (this.barre() && route) { const { D } = this.champ(0); if (!de.some((v) => v < 0 || D[v] < 1e8)) return null; }
    // combien d'arrivées resterait-il ? Si la pièce ne sépare rien autour d'elle, la terre libre ne change pas
    let E = this.dehors(); if (this.coupe(neuf)) { for (const [q, s] of neuf) this.d[q] = s; this.E_ = null; const A = this.dehors(); for (const [q] of neuf) this.d[q] = null; this.E_ = E; E = A; }
    let n = 0; for (const f of this.bouts()) if (!neuf.has(f.v) && (f.v < 0 || E[f.v])) n++; for (const [q, s] of neuf) for (let k = 0; k < 6; k++) if ((s.m >> k) & 1) { const v = voisine(q, k); if (v < 0 || (E[v] && !neuf.has(v) && !this.d[v])) n++; } return n < AXES ? null : { neuf, M, suit, liens };
  }
  /** Ces cases, une fois prises, séparent-elles la terre libre en plusieurs morceaux ? On ne regarde qu'autour. */
  coupe(N) { const V_ = []; for (const [q] of N) for (let k = 0; k < 6; k++) { const v = voisine(q, k); if (v >= 0 && !N.has(v) && !this.d[v] && !this.b[v] && !V_.includes(v)) V_.push(v); } if (V_.length < 2) return 0; const vu = [V_.pop()]; for (let i = 0; i < vu.length; i++) for (let k = 0; k < 6; k++) { const j = V_.indexOf(voisine(vu[i], k)); if (j >= 0) vu.push(...V_.splice(j, 1)); } return V_.length ? 1 : 0; }
  peut(L, c) { return !!this.plan(L, c); }
  /** Ce que l'on verrait : chaque tuile posée ou percée, telle qu'elle serait. */
  montre(P) { const R = new Map(); for (const [q, s] of P.neuf) R.set(q, tuile(s.m, s.o, s.e)); for (const [v, m] of P.M) { const w = this.d[v], t = { ...w, m, e: place(m) }; if (PAIRES[m].length > 1) t.p = t.g = t.h = ''; R.set(v, t); } return R; }
  /** Creuse. Un mur percé perd ses pièges de paroi : rend combien reviennent au stock. */
  pose(L, c) { const P = this.plan(L, c); if (!P) return 0; let n = 0; this.rendus = []; for (const [q, t] of this.montre(P)) { const w = this.d[q]; if (w) for (const l of ['p', 'g', 'h']) if (w[l] && !t[l]) { n++; this.rendus.push(enGen(w[l], w['n' + l] || 1)); } this.d[q] = t; } this.neuf(); return n; }
  /** Toutes les façons légales de poser la pièce k. suit : elle prolonge un bout. */
  possibles(k, seul = null, un = 0) {
    const R_ = [], vu = new Set(), route = PIECES[k].L.some((q) => q[2]), B = [], bord = new Set(); const libre = (v) => v >= 0 && !this.d[v] && !this.b[v];
    if (seul) { const v = voisine(seul.c, seul.k); if (v < 0) return R_; B.push([seul.c, seul.k, v]); } else { for (let c = 0; c < NB; c++) { const q = this.d[c]; if (q) for (let i = 0; i < 6; i++) { const v = voisine(c, i); if (libre(v)) { if (q.m) B.push([c, i, v]); bord.add(v); } } } for (const c of DOUVES) for (let i = 0; i < 6; i++) { const v = voisine(c, i); if (libre(v)) { B.push([c, i, v]); bord.add(v); } } }
    // on n'essaie que ce qui touche : une pièce de tranchée part d'un bout, d'un flanc ou de la douve ; un poste ou une soute se colle à ce qui est creusé
    for (let r = 0; r < 6; r++) { const L = tournee(k, r), E = new Set(); if (route) for (const [, i, v] of B) { for (const s of L) if ((s.m >> ((i + 3) % 6)) & 1) E.add(num(QR[v][0] - s.q, QR[v][1] - s.r)); } else for (const v of bord) E.add(v);
      for (const c of E) { if (c < 0) continue; const P = this.plan(L, c); if (!P) continue; let cle = ''; for (const q of [...P.neuf.keys()].sort((a, b) => a - b)) { const s = P.neuf.get(q); cle += q + ':' + s.m + s.o + '|'; } if (vu.has(cle)) continue; vu.add(cle); R_.push({ r, c, L, q: [...P.neuf.keys()], suit: P.suit, liens: P.liens }); if (un) return R_; } }
    // il ne manque qu'une tuile entre deux tranchées : la longue se raccourcit pour les joindre
    if (k === 'longue') R_.push(...this.possibles('droite', seul).filter((v) => v.suit + v.liens > 1)); return R_; }
  /** Chaque bout de tranchée ouvert sur la terre. */
  bouts() { if (this.F_) return this.F_; const F = []; for (let c = 0; c < NB; c++) { const q = this.d[c]; if (!q || !q.m) continue; for (let k = 0; k < 6; k++) { if (!((q.m >> k) & 1)) continue; const v = voisine(c, k); if (v >= 0 && (this.d[v] || this.b[v] === 4)) continue; const [x, z] = mil(c); F.push({ id: c * 6 + k, c, k, v, x: x + DIR[k][0] * H, z: z + DIR[k][1] * H }); } } return (this.F_ = F); }
  /** Les fronts : les bouts que l'on atteint du large. L'ennemi arrive par là ; un bout enfermé n'est qu'un cul-de-sac. */
  large() { const E = this.dehors(); return this.bouts().filter((f) => f.v < 0 || E[f.v]); }
  fronts() { const { V } = this.champ(); return this.large().filter((f) => V[f.c] >= 0); }
  /** Reste-t-il un chemin de chaque front à la douve, si la tuile x est fermée ? */
  mene(x = -1) { const vu = new Uint8Array(NB), Q = []; for (const c of DOUVES) for (let k = 0; k < 6; k++) { const v = voisine(c, k), q = v >= 0 && this.d[v]; if (q && v !== x && !vu[v] && q.f !== 'barricade' && (q.m >> ((k + 3) % 6)) & 1) { vu[v] = 1; Q.push(v); } } for (let i = 0; i < Q.length; i++) { const m = this.d[Q[i]].m; for (let k = 0; k < 6; k++) { if (!((m >> k) & 1)) continue; const v = voisine(Q[i], k), q = v >= 0 && this.d[v]; if (!q || v === x || vu[v] || q.f === 'barricade' || !((q.m >> ((k + 3) % 6)) & 1)) continue; vu[v] = 1; Q.push(v); } } return this.large().every((f) => vu[f.c]); }
  /** Une barricade ne ferme une tuile que s'il reste un autre passage. */
  fermable(c) { if (!this.fer) { this.fer = new Set(); for (let q = 0; q < NB; q++) if (this.d[q]?.m && this.mene(q)) this.fer.add(q); } return this.fer.has(c); }
  barre() { return this.d.some((q) => q?.f === 'barricade'); }
  /** Par où l'on arrive à un front : les dernières tuiles de terre avant lui, en venant du large. */
  approche(f) {
    const v0 = voisine(f.c, f.k); if (v0 < 0) return []; const but = Math.min(RAYON, ANNEAU[v0] + LARGE), de = new Map([[v0, -1]]), Q = [v0]; let fin = v0, m = -1;
    for (let i = 0; i < Q.length && i < 4000; i++) { const c = Q[i]; if (ANNEAU[c] > m) { m = ANNEAU[c]; fin = c; } if (m >= but) break; for (let j = 0; j < 6; j++) { const v = voisine(c, (f.k + [0, 1, 5, 2, 4, 3][j]) % 6); if (v < 0 || de.has(v) || this.d[v] || this.b[v]) continue; de.set(v, c); Q.push(v); } }
    const R = []; for (let c = fin; c >= 0; c = de.get(c)) R.push(c); return R;
  }
  /** Pour chaque tuile de tranchée, le côté qui mène à la douve par le plus court. sens : l'Essaim évite un peu là où il est tombé. W : ce que l'on fait peser en plus sur une tuile. */
  champ(sens = 0, W = null) { if (!sens && !W && this.C_) return this.C_; const D = new Float64Array(NB).fill(1e9), V_ = new Int8Array(NB).fill(-1), F = new Set(); for (const c of DOUVES) for (let k = 0; k < 6; k++) { const v = voisine(c, k), q = v >= 0 && this.d[v]; if (!q || q.f === 'barricade' || !((q.m >> ((k + 3) % 6)) & 1)) continue; const n = 1 + (W ? W[v] : 0); if (n < D[v]) { D[v] = n; V_[v] = (k + 3) % 6; F.add(v); } } while (F.size) { let c = -1; for (const q of F) if (c < 0 || D[q] < D[c]) c = q; F.delete(c); for (let k = 0; k < 6; k++) { if (!((this.d[c].m >> k) & 1)) continue; const v = voisine(c, k), q = v >= 0 && this.d[v]; if (!q || q.f === 'barricade' || !((q.m >> ((k + 3) % 6)) & 1)) continue; const n = D[c] + 1 + (sens ? Math.min(.8, this.m[v] * .012) : 0) + (W ? W[v] : 0); if (n < D[v] - 1e-6) { D[v] = n; V_[v] = (k + 3) % 6; F.add(v); } } } const C = { D, V: V_ }; if (!sens && !W) this.C_ = C; return C; }
  /** Dans un labyrinthe, une partie de la horde prend un autre passage : jusqu'à deux détours à partir d'un front, s'ils ne sont pas bien plus longs. */
  detours(f, R, A_) { if (!R.cases.some((c) => PAIRES[this.d[c].m].length > 1)) return []; const L = [R], W = new Float32Array(NB); for (let i = 0; i < 2; i++) { for (const c of L[i].cases) W[c] += 1.2; const A = this.route(f, 1, this.champ(1, W), A_), vu = new Set(L.flatMap((r) => r.cases)); if (A.L > R.L * 1.5 + 8 || A.cases.filter((c) => !vu.has(c)).length < 3) break; L.push(A); } return L.slice(1); }
  /** Par où sortent les bêtes d'un terrier : chaque bout de tranchée qu'elles gagnent à pied, le plus proche d'abord, et les tuiles de terre qui y mènent. Enfermées, elles percent la paroi de la tranchée dont la route est la plus longue. */
  sorties(mine) {
    const de = new Map([[mine, -1]]), pas = new Map([[mine, 0]]), Q = [mine]; for (let i = 0; i < Q.length; i++) for (let k = 0; k < 6; k++) { const v = voisine(Q[i], k); if (v < 0 || de.has(v) || this.d[v] || this.b[v]) continue; de.set(v, Q[i]); pas.set(v, pas.get(Q[i]) + 1); Q.push(v); }
    const { D, V } = this.champ(), L = this.bouts().filter((f) => f.v >= 0 && de.has(f.v) && V[f.c] >= 0).sort((a, b) => pas.get(a.v) - pas.get(b.v) || a.c - b.c || a.k - b.k); if (L.length) return L.map((f) => { const A = []; for (let c = f.v; c >= 0; c = de.get(c)) A.push(c); return [f, A.reverse()]; });
    let b = -1; for (const c of Q) for (let k = 0; k < 6; k++) { const v = voisine(c, k); if (v < 0 || !this.d[v]?.m || V[v] < 0) continue; if (b < 0 || D[v] > D[b] || (D[v] === D[b] && v < b)) b = v; } return b < 0 ? [] : [[{ gal: b }, []]];
  }
  /** La route complète d'un front (ou d'une galerie, qui s'ouvre au milieu d'une tuile) jusqu'au bouclier. */
  route(f, sens = 0, C = this.champ(sens), A_ = null) {
    const pas = [], L = [];
    if (f.gal === undefined) { const A = A_ || this.approche(f); if (A.length) { let a = -1; A.forEach((c, i) => { const n = i + 1 < A.length ? A[i + 1] : f.c; let b = 0; while (voisine(c, b) !== n) b++; if (a < 0) a = (b + 3) % 6; if (a !== b) arc(pas, c, a, b, 1); a = (b + 3) % 6; }); } else { const [x, z] = mil(f.c); pas.push([x + DIR[f.k][0] * (H + 5), z + DIR[f.k][1] * (H + 5), f.c, 1]); } let c = f.c, e = f.k; for (let g = 0; g < NB; g++) { const s = C.V[c]; arc(pas, c, e, s, 0); L.push(c); const n = voisine(c, s); if (n < 0 || this.b[n]) break; e = (s + 3) % 6; c = n; } }
    else { let c = f.gal, s = C.V[c]; const [x, z] = mil(c), o = milieu(this.d[c].m, this.d[c].e), bx = x + DIR[s][0] * H, bz = z + DIR[s][1] * H; for (let i = 0; i < 9; i++) pas.push([mel(x + o.u, bx, i / 8), mel(z + o.v, bz, i / 8), c, 0]); L.push(c); for (let g = 0; g < NB; g++) { const n = voisine(c, s); if (n < 0 || this.b[n]) break; const e = (s + 3) % 6; c = n; s = C.V[c]; arc(pas, c, e, s, 0); L.push(c); } }
    // de la tranchée à la douve, puis au bouclier par le plus court
    { const c = L[L.length - 1], s = C.V[c], [x, z] = mil(c), X = x + DIR[s][0] * H, Z = z + DIR[s][1] * H, a = atan2(Z - BASE.z, X - BASE.x), l = hypot(X - BASE.x, Z - BASE.z) - BASE.dome, k = Math.min(1.6, l * .6), u = X + DIR[s][0] * k, v = Z + DIR[s][1] * k, x1 = BASE.x + cos(a) * BASE.dome, z1 = BASE.z + sin(a) * BASE.dome; for (let i = 1; i <= 12; i++) { const t = i / 12, r = 1 - t; pas.push([X * r * r + 2 * u * r * t + x1 * t * t, Z * r * r + 2 * v * r * t + z1 * t * t, c, 1]); } }
    return new Chemin(pas, L);
  }
}
const mel = (a, b, u) => a + (b - a) * u;
/** Le trajet dans une tuile, du côté a au côté b : tout droit, ou un arc. */
function arc(R, c, a, b, w) { const [x, z] = mil(c), n = 14; if (cote(a, b) === 3) { for (let i = 0; i <= n; i++) { const t = H * (1 - 2 * i / n); R.push([x + DIR[a][0] * t, z + DIR[a][1] * t, c, w]); } return; } const [X, Z, r] = rond(a, b), t0 = atan2(DIR[a][1] * H - Z, DIR[a][0] * H - X); let d = atan2(DIR[b][1] * H - Z, DIR[b][0] * H - X) - t0; d -= Math.round(d / 6.283185) * 6.283185; for (let i = 0; i <= n; i++) { const t = t0 + d * i / n; R.push([x + X + cos(t) * r, z + Z + sin(t) * r, c, w]); } }
/** Une ligne que l'on suit : tant de cases depuis le départ donne le point, le sens et le virage. */
export class Chemin {
  constructor(L, cases) { this.cases = cases; const X = [L[0][0]], Z = [L[0][1]], C = [L[0][2]], W = [L[0][3]]; for (const [x, z, c, w] of L) { const n = X.length - 1, dx = x - X[n], dz = z - Z[n], l = hypot(dx, dz); if (l < 1e-3) continue; const k = Math.max(1, Math.ceil(l / .3)), x0 = X[n], z0 = Z[n]; for (let i = 1; i <= k; i++) { X.push(x0 + dx * i / k); Z.push(z0 + dz * i / k); C.push(c); W.push(w); } if (hypot(x - BASE.x, z - BASE.z) < BASE.dome + .12) break; }
    const n = X.length, A = new Float32Array(n), s = new Float32Array(n), K = new Float32Array(n); for (let i = 0; i < n; i++) { const a = Math.max(0, i - 1), b = Math.min(n - 1, i + 1); A[i] = atan2(Z[b] - Z[a], X[b] - X[a]); if (i) s[i] = s[i - 1] + hypot(X[i] - X[i - 1], Z[i] - Z[i - 1]); } for (let i = 1; i < n; i++) { let d = A[i] - A[i - 1]; d -= Math.round(d / 6.28319) * 6.28319; A[i] = A[i - 1] + d; } for (let i = 0; i < n; i++) { const a = Math.max(0, i - 2), b = Math.min(n - 1, i + 2); K[i] = (A[b] - A[a]) / ((s[b] - s[a]) || 1); }
    Object.assign(this, { X, Z, C, W, A, s, K, n, L: s[n - 1] }); let k = 0; while (k < n - 1 && W[k]) k++; /* où commence la tranchée */ this.d0 = s[k]; }
  i(s, g) { const S_ = this.s; let i = g; if (g === undefined || S_[g] > s + 2) { let a = 0, b = this.n - 2; while (a < b) { const m = (a + b + 1) >> 1; if (S_[m] < s) a = m; else b = m - 1; } return a; } while (i > 0 && S_[i] > s) i--; while (i < this.n - 2 && S_[i + 1] < s) i++; return i; }
  /** Le point à la distance s, décalé de lat sur la droite. */
  point(s, lat, g, o) { const i = this.i(s, g), a = this.s[i], u = Math.max(-20, Math.min(1, (s - a) / ((this.s[i + 1] - a) || 1))), t = this.A[i] + (this.A[i + 1] - this.A[i]) * Math.max(0, u), c = cos(t), n = sin(t); o.i = i; o.x = this.X[i] + (this.X[i + 1] - this.X[i]) * u - n * lat; o.z = this.Z[i] + (this.Z[i + 1] - this.Z[i]) * u + c * lat; o.t = t; o.k = this.K[i]; o.w = this.W[i]; o.c = this.C[i]; return o; }
}

/** Le tirage des trois pièces : toujours le même pour la même partie, et chacune peut se poser. */
export function main(T, graine, sauf = []) { let g = graine * 7919 + 13; const r = () => { g |= 0; g = (g + 0x6D2B79F5) | 0; let t = Math.imul(g ^ (g >>> 15), 1 | g); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; }; const K = Object.keys(PIECES).filter((k) => PIECES[k].rare && !sauf.includes(k)), M = []; for (let e = 0; e < 60 && M.length < 3; e++) { const L = K.filter((k) => !M.includes(k)), s = L.reduce((a, k) => a + PIECES[k].rare, 0); let u = r() * s, k = L[0]; for (const q of L) if ((u -= PIECES[q].rare) < 0) { k = q; break; } if (T.possibles(k, null, 1).length) M.push(k); else if (e > 40) break; } return M; }

/* ------------------------------------------------------------------ les pièges : une tranchée a un fond, deux parois, et l'on peut jeter un portique par-dessus */
/** lieu : f au fond, p dans une paroi, h sur un portique. Une tuile en porte quatre : un au fond (f), un dans chaque paroi (p en face de la tourelle, g de l'autre côté), un au-dessus (h). Une clôture tient aux deux parois à la fois. Un carrefour n'a que son fond. */
export const PIEGES = {
  goudron: { nom: 'Goudron', lieu: 'f', dit: 'Englue. Le feu y brûle deux fois plus fort.' },
  pics: { nom: 'Pics', lieu: 'f', dit: 'Sortent du sol. Un blindé les casse.' },
  feu: { nom: 'Fosse à feu', lieu: 'f', dit: 'S’allume au passage. Éteinte par la pluie.' },
  gel: { nom: 'Gel', lieu: 'f', dit: 'Fige sur place. Un ennemi gelé casse mieux.' },
  acide: { nom: 'Acide', lieu: 'f', dit: 'Ronge les carapaces : tout le reste frappe plus fort.' },
  catapulte: { nom: 'Catapulte', lieu: 'f', dit: 'Renvoie trois tuiles en arrière. Un blindé ne bouge pas.' },
  machoires: { nom: 'Mâchoires', lieu: 'f', dit: 'Attrapent un blindé et le tiennent.' },
  baril: { nom: 'Baril', lieu: 'f', dit: 'Explose une seule fois par attaque.' },
  leurre: { nom: 'Leurre', lieu: 'f', dit: 'L’ennemi s’arrête pour le frapper.' },
  barricade: { nom: 'Barricade', lieu: 'f', dit: 'Ferme un passage, s’il en reste un autre.' },
  belier: { nom: 'Bélier', lieu: 'p', dit: 'Renvoie en arrière, sur tes autres pièges.' },
  broyeur: { nom: 'Broyeur', lieu: 'p', dit: 'Hache ce qui rase la paroi. Un blindé le casse.' },
  cloture: { nom: 'Clôture', lieu: 'p', dit: 'Foudroie et ralentit. Plus forte sous la pluie.' },
  dards: { nom: 'Dards', lieu: 'p', dit: 'Tirent tout le long de la tranchée droite.' },
  spores: { nom: 'Phéromones', lieu: 'p', dit: 'Les insectes se battent entre eux.' },
  pilon: { nom: 'Pilon', lieu: 'h', dit: 'Tombe d’en haut et écrase, blindés compris.' },
  fleau: { nom: 'Fléau', lieu: 'h', dit: 'Balance sans arrêt et repousse.' },
  laser: { nom: 'Laser', lieu: 'h', dit: 'Brûle deux ennemis à la fois.' },
};
/** Un piège a trois générations : « pics », « pics2 », « pics3 ». Le nom d'une génération renvoie à la même fiche, sans paraître dans la liste. La barricade n'en a qu'une. */
export const GENS = 3, gen = (k) => { const c = k.charCodeAt(k.length - 1); return c > 49 && c < 58 ? c - 48 : 1; }, sorte = (k) => (gen(k) > 1 ? k.slice(0, -1) : k), enGen = (k, g) => sorte(k) + (g > 1 ? g : ''), montable = (k) => sorte(k) !== 'barricade', alias = (O, f = (v) => v) => { for (const k of Object.keys(O)) if (montable(k)) for (let g = 2; g <= GENS; g++) Object.defineProperty(O, k + g, { value: f(O[k], g, k) }); return O; };
alias(PIEGES); export const TOUS = Object.keys(PIEGES).flatMap((k) => (montable(k) ? [k, k + 2, k + 3] : [k]));
/** Pas plus de vingt-quatre du même. */
export const MAX_PIEGE = 24;
/** Une tranchée simple, d'un côté à un autre ; sinon c'est un carrefour. */
export const simple = (q) => !!q?.m && PAIRES[q.m].length === 1;
/** Une tuile a deux parois où fixer un piège, sauf un virage trop serré. */
export const deux = (q) => { if (!simple(q)) return 0; const [A] = PAIRES[q.m]; return A[0] || A[3] >= H * 1.1 ? 1 : 0; };
/** Où irait le piège k dans la tuile c : f, p, g ou h. s : la paroi montrée, 1 pour celle de la tourelle. */
export const ou = (T, k, c, s = 0) => { const q = T.d[c], l = PIEGES[k].lieu; return l !== 'p' ? l : s && sorte(k) !== 'cloture' && q?.p !== 'cloture' && deux(q) ? 'g' : 'p'; };
/** Les places que le piège k prendrait, et celle qui est déjà prise : il faut d'abord démonter ce qui s'y trouve, sauf si k est le même en mieux. */
const prises = (T, k, c, s) => (sorte(k) === 'cloture' ? ['p', 'g'] : [ou(T, k, c, s)]); export const la = (T, c, l) => { const q = T.d[c]; return q?.[l] ? enGen(q[l], q['n' + l] || 1) : ''; };
export const occupe = (T, k, c, s = 0) => prises(T, k, c, s).find((l) => { const v = la(T, c, l); return v && !(sorte(v) === sorte(k) && gen(k) > gen(v)); }) || '';
/** Le piège k va-t-il dans la tuile c ? Un seul par place. */
export const accepte = (T, k, c, s = 0) => { const q = c >= 0 ? T.d[c] : null; if (!q?.m || ANNEAU[c] === 3 /* pas de piège sur une rampe */ || occupe(T, k, c, s) || (PIEGES[k].lieu !== 'f' && !simple(q)) || (PIEGES[k].lieu === 'h' && !deux(q)) || (k === 'barricade' && !T.fermable(c))) return false; return la(T, c, ou(T, k, c, s)) ? true : combien(T, k) < MAX_PIEGE; };
export function combien(T, k) { k = sorte(k); let n = 0; for (let c = 0; c < NB; c++) { const q = T.d[c]; if (q?.m) n += (q.f === k) + (q.p === k) + (q.g === k) + (q.h === k); } return n; }
/** Pose le piège k. Rend celui qu'il remplace, d'une génération plus basse, ou rien. */
export function piege(T, k, c, s = 0) { const q = T.d[c], l = ou(T, k, c, s), v = la(T, c, l); q[l] = sorte(k); q['n' + l] = gen(k); T.neuf(); return v; }
/** Retire ce qui est en l dans la tuile c. */
export function retire(T, c, l) { const k = la(T, c, l); T.d[c][l] = ''; T.neuf(); return k; }
/** Un point de la tranchée d'une tuile : a le long, l vers la paroi du piège. Il suit la courbe. */
export function long(o, a, l) { if (!o.R) return [o.u + o.c * a + o.nx * l, o.v + o.s * a + o.nz * l]; const U = (o.u - o.X) / o.R, W = (o.v - o.Z) / o.R, s = o.c * -W + o.s * U > 0 ? 1 : -1, n = o.nx * U + o.nz * W > 0 ? 1 : -1, t = a / o.R * s, c = cos(t), d = sin(t), r = o.R + n * l; return [o.X + (U * c - W * d) * r, o.Z + (U * d + W * c) * r]; }
/** De quel côté du milieu de la tranchée est le point (x, z) : 1 vers la paroi de la tourelle, 0 vers l'autre. */
export function paroi(T, c, x, z) { if (!T.d[c]?.m) return 0; const g = ouPiege(T, c); return (x - g.x) * g.nx + (z - g.z) * g.nz < 0 ? 1 : 0; }
/** Tous les pièges posés : leur place, le sens de la tranchée, et la paroi où ils sont fixés. */
export function ouPiege(T, c, l = 'p') { const q = T.d[c], o = milieu(q.m, q.e), [x, z] = mil(c); if (l === 'g') { o.nx = -o.nx; o.nz = -o.nz; } return { x: x + o.u, z: z + o.v, dx: o.c, dz: o.s, nx: o.nx, nz: o.nz, w: o.w, o, ex: x, ez: z }; }
export function pieges(T) { const R = []; for (let c = 0; c < NB; c++) { const q = T.d[c]; if (!q?.m) continue; for (const l of ['f', 'p', 'g', 'h']) if (q[l]) R.push({ c, k: q[l], n: q['n' + l] || 1, lieu: PIEGES[q[l]].lieu, ou: l, ...ouPiege(T, c, l) }); } return R; }
