// La mine : la roche, le chantier d'étage, le mécha, la faune. Aucun affichage ici : outils/mines-excavation.mjs s'en sert sans navigateur.
import { SAS, COL, L, H, SOL, AXE, PUITS, HAUT, AILE, CALE, VIDE, TUF, ROCHE, BASALTE, DALLE, BLOC, CREUX, POCHE, DURETE, RIEN, TEIDITE, CUIVRE, FER, TITANE, CAISSE, GAZ, MINERAIS, ETAGES, KG_M3, ROBX_KG_H, LIGNES, ROCHE_TX, LOYER, POSES, MECHA, RETENUE, DANGER, BETES, CHASSIS, SONAR, DEPART, PLACES, REMORQUE, MUNITIONS, GALERIE, hasard } from './regles.js';
import * as MC from './mecha.js';
import { Salle } from './salle.js';
import { SUITE } from './galeries.js';
import { Registre, ROC } from './registre.js';
const V4 = [[1, 0], [-1, 0], [0, 1], [0, -1]], cl = (v, a, b) => Math.max(a, Math.min(b, v)), N = L * H, R = 1.43, GARDE = ['bas', 'chantier', 'cfg', 'etat', 'degats', 'hs', 'tx', 'heures', 'pieces', 'robx', 'places', 'trouves', 'compte', 'stock', 'munitions', 'def', 'sas', 'intrus', 'journal'];
export const idx = (x, y) => y * L + x;
function bruit2(g) {
  const a = hasard(g), T = Float32Array.from({ length: 4096 }, a), h = (x, y) => T[((x * 73 + y * 151) & 4095)], s = (t) => t * t * (3 - 2 * t);
  return (x, y) => { const X = Math.floor(x), Y = Math.floor(y), u = s(x - X), v = s(y - Y); return (h(X, Y) * (1 - u) + h(X + 1, Y) * u) * (1 - v) + (h(X, Y + 1) * (1 - u) + h(X + 1, Y + 1) * u) * v; };
}
/** Le plan d'un étage : ce qu'il faut décaisser, et ce qu'il faut poser. */
const PLANS = {};
export function plan(e) {
  if (PLANS[e]) return PLANS[e]; const s = ETAGES[e].sol, h = ETAGES[e - 1].sol + CALE, P = { e, s, h, puits: [], gauche: [], droite: [], poses: [] };
  for (let y = h + COL; y < s; y++) for (let x = PUITS[0]; x <= PUITS[1]; x++) P.puits.push(idx(x, y));
  for (let k = 0; k < AILE; k++) for (let y = s - HAUT; y < s; y++) { P.gauche.push(idx(PUITS[0] - 1 - k, y)); P.droite.push(idx(PUITS[1] + 1 + k, y)); }
  const pose = (g, x, y, cases) => P.poses.push({ k: `${e}${g[0]}${x}`, g, x, y, cases }), col = (x, a, b) => { const C = []; for (let y = a; y < b; y++) C.push(idx(x, y)); return C; };
  for (const c of [-1, 1]) { const X = (d) => AXE + c * (3 + d); for (const d of [2, 7, 12]) { const x = X(d); pose('etai', x, s - 3, [...col(x - 1, s - HAUT, s), ...col(x, s - HAUT, s)]); } for (let k = 0; k < AILE / 2; k++) { const x = X(1 + 2 * k); pose('dalle', x, s, [...col(x - 1, s - 2, s), ...col(x, s - 2, s)]); } for (const d of [4.5, 9.5, 13.4]) { const x = X(d), a = Math.floor(x); pose('lampe', x, s - HAUT, [...col(a, s - HAUT, s - HAUT + 2)]); } }
  P.total = P.puits.length + P.gauche.length + P.droite.length + P.poses.reduce((t, p) => t + POSES[p.g].poids, 0); return (PLANS[e] = P);
}
export class Mine {
  constructor(graine = 7) {
    this.graine = graine; this.alea = hasard(graine * 31 + 5); this.t = new Uint8Array(N).fill(DALLE); this.q = new Uint8Array(N); for (const k of ['deg', 'vu', 'veine', 'echo', 'halo', 'gaz', 'lave', 'ageL']) this[k] = new Float32Array(N); this.vtype = new Uint8Array(N);
    this.bas = 0; this.chantier = null; this.cfg = MC.neuf(); this.etat = 100; this.degats = 0; this.hs = false; this.tx = DEPART.tx; this.pieces = { ...DEPART.pieces }; this.robx = DEPART.robx; this.reg = null; this.sorti = new Uint8Array(N); this.heures = 0; this.places = []; this.trouves = []; this.compte = { cases: 0, betes: 0, descentes: 0 };
    this.betes = []; this.tirs = []; this.chutes = []; this.caisses = []; this.ev = []; this.creux = []; this.mode = 'repos'; this.temps = 0; this.horloge = 0; this.version = 1; this.trappe = 0; this.tremble = 0; this.sonarT = 0;
    this.pepites = []; this.balles = []; this.stock = { roche: 0, teidite: 0, cuprite: 0, ferrite: 0, titane: 0 }; this.munitions = MUNITIONS.depart; this.def = { tourelle: 1, sas: 1, garde: 1 }; this.sas = 100; this.intrus = 0; this.journal = []; this.lum = new Float32Array(N); this.tours = [{ a: 1.2, tir: 0 }, { a: 1.9, tir: 0 }];
    this.exo = { x: AXE, y: this.quai(), vx: 0, vy: 0, dir: 1, fore: [], pousse: [0, 0], base: true, choc: 0, cible: null, soute: this.vide() }; this.amenager(0); this.regler(); this.salle = new Salle(this); this.reperer();
  }
  /** À bord : le matériel à poser, les caisses et les cubes de roche brute, par leur numéro au registre. */
  vide() { return { mat: {}, caisses: [], cubes: [] }; }
  regler() { this.S = MC.bilan(this.cfg); }
  // ——— Terrain ———
  dans(x, y) { return x >= 0 && y >= 0 && x < L && y < H; }
  type(x, y) { return this.dans(x, y) ? this.t[idx(x, y)] : DALLE; }
  plein(x, y) { return this.type(x, y) !== VIDE; }
  sol(e = this.bas) { return ETAGES[e].sol; }
  /** Où le mécha se gare : dans sa cale, sous la plateforme de l'étage le plus bas. */
  quai(e = this.bas) { return ETAGES[e].sol + CALE - R - 0.08; }
  metres(y) { return Math.max(0, (y - SOL) * 2); }
  change() { this.version++; this.sale = true; }
  /** Un étage ouvert : son puits, sa salle, la cale du mécha dessous. */
  amenager(e) { const s = ETAGES[e].sol, p = (x, y) => { const i = idx(x, y); this.t[i] = VIDE; this.q[i] = RIEN; this.deg[i] = 0; this.lave[i] = 0; this.gaz[i] = 0; }; for (let y = SOL; y < s + CALE; y++) for (let x = PUITS[0]; x <= PUITS[1]; x++) p(x, y); for (let y = s - HAUT; y < s; y++) for (let x = PUITS[0] - AILE; x <= PUITS[1] + AILE; x++) p(x, y); this.change(); }
  /** La roche entre l'étage ouvert et celui que la recherche vise. */
  semer(e, g) {
    const E = ETAGES[e], P = plan(e), y0 = ETAGES[e - 1].sol, y1 = P.s - 1, a = hasard(g * 97 + 3), n = bruit2(g + 11), n2 = bruit2(g + 57), duP = new Set([...P.puits, ...P.gauche, ...P.droite]), socle = (x, y) => (y < y0 + 2 && x >= PUITS[0] - AILE - 1 && x <= PUITS[1] + AILE + 1) || (y < y0 + CALE + COL && x >= PUITS[0] - 1 && x <= PUITS[1] + 1);
    this.betes = []; this.caisses = []; this.creux = []; const libre = (x, y) => x >= 2 && x < L - 2 && y >= y0 && y <= y1 && !socle(x, y);
    for (let y = y0; y <= y1; y++) for (let x = 0; x < L; x++) { const i = idx(x, y); if (this.t[i] === VIDE && y < y0 + CALE) continue; for (const k of ['deg', 'vu', 'veine', 'echo', 'halo', 'gaz', 'lave']) this[k][i] = 0; this.q[i] = RIEN; if (!libre(x, y)) { this.t[i] = DALLE; continue; } const d = 0.62 * n(x * 0.21, y * 0.42) + 0.38 * n2(x * 0.55, y * 0.6) + ((y - y0) / (y1 - y0) - 0.5) * 0.12; this.t[i] = d < E.dur[0] ? TUF : d < E.dur[1] * 0.8 || (y < y0 + CALE + 4 && x >= PUITS[0] && x <= PUITS[1]) ? ROCHE : BASALTE; }
    for (let y = y0 + CALE; y < y0 + CALE + COL; y++) for (let x = PUITS[0]; x <= PUITS[1]; x++) this.t[idx(x, y)] = VIDE;
    // Les cavernes de la faune et les poches de lave. Les premières touchent le chantier : on les rencontre en décaissant.
    const place = (x, y, w, h) => { for (let v = -2; v < h + 2; v++) for (let u = -2; u < w + 2; u++) if (this.type(x + u, y + v) === CREUX || this.type(x + u, y + v) === POCHE) return false; for (let v = 0; v < h; v++) for (let u = 0; u < w; u++) if (!libre(x + u, y + v)) return false; return true; };
    const evider = (x, y, w, h, t) => { const C = []; for (let v = 0; v < h; v++) for (let u = 0; u < w; u++) { if (h > 2 && w > 4 && v === 0 && (u === 0 || u === w - 1)) continue; const i = idx(x + u, y + v); this.t[i] = t; this.q[i] = RIEN; C.push(i); } for (let v = -4; v < h + 4; v++) for (let u = -4; u < w + 4; u++) { const X = x + u, Y = y + v; if (!libre(X, Y)) continue; const d = Math.hypot(Math.max(0, -u, u - w + 1), Math.max(0, -v, v - h + 1)), i = idx(X, Y); if (t === POCHE) this.halo[i] = Math.max(this.halo[i], 1 - d / 2.8); else if (d < 4 && 1 - d / 4.4 > this.veine[i]) { this.veine[i] = 1 - d / 4.4; this.vtype[i] = 10; } } return C; };
    const nid = (x, y, w, h, B, don, gal) => { if (!place(x, y, w, h)) return false; const k = this.creux.length; this.creux.push({ x, y, w, h, ouvert: false, ...(gal ? { gal: 1, t: 0 } : {}) }); evider(x, y, w, h, CREUX); B.forEach((g, i) => this.naitre(g, x + 0.7 + ((w - 1.4) * (i + 0.5)) / B.length, y + h - 0.5, k)); if (don) this.caisses.push({ x: x + w / 2, y: y + h - 0.5, don, k: D.indexOf(don), nid: k }); return true; };
    const c = a() < 0.5 ? -1 : 1, mur = (s, w) => (s < 0 ? PUITS[0] - w : PUITS[1] + 1), bout = (s, w) => (s < 0 ? PUITS[0] - AILE - w : PUITS[1] + AILE + 1), D = this.dons(e), yh = P.h, hP = P.s - HAUT - yh;
    if (e === 1) { nid(mur(c, 5), yh + 4, 5, 3, ['gru', 'gru'], null, 1); nid(bout(-c, 4), P.s - 4, 4, 3, ['gru'], null, 1); nid(c < 0 ? 6 : 33, yh + 3, 7, 4, ['cra', 'gru', 'gru'], D[0]); nid(-c < 0 ? PUITS[0] - 9 : PUITS[1] + 5, yh + 9, 5, 3, ['gru', 'cra'], null, 1); }
    else { nid(mur(c, 5), yh + 6, 5, 2, ['gru', 'gru', 'gru']); nid(mur(-c, 5), yh + 17, 5, 3, ['cra', 'gru', 'gru'], D[0], 1); nid(mur(c, 7), yh + 28, 7, 4, ['beh', 'gru', 'gru'], D[1]); nid(bout(-c, 3), P.s - 3, 3, 3, ['gru', 'cra']); nid(bout(c, 4), P.s - 4, 4, 3, ['gru', 'gru'], null, 1); nid(c < 0 ? PUITS[0] - 9 : PUITS[1] + 5, yh + 14, 5, 3, ['gru', 'cra'], null, 1); nid(-c < 0 ? 5 : 34, yh + 25, 7, 4, ['beh', 'cra', 'cra'], D[2]); }
    const poche = (x, y, w, h) => place(x, y, w, h) && this.creux.push({ x, y, w, h, lave: 1, cases: evider(x, y, w, h, POCHE) });
    for (let k = 0, g2 = 0; k < (e === 1 ? 1 : 2) && g2 < 60; g2++) { const s = k ? -c : c, x = s < 0 ? PUITS[0] - 3 - Math.floor(a() * 8) : PUITS[1] + 1 + Math.floor(a() * 8); if (poche(x, P.s - HAUT - 2, 3, 2)) k++; } for (let k = 0, g2 = 0; k < (e === 1 ? 1 : 3) && g2 < 200; g2++) if (poche(3 + Math.floor(a() * 38), yh + 1 + Math.floor(a() * (hP - 3)), 3, 2)) k++;
    // Rochers instables, gaz, minerais, semés. Le premier gaz est dans le puits.
    const vierge = (x, y) => libre(x, y) && this.q[idx(x, y)] === RIEN && this.t[idx(x, y)] >= TUF && this.t[idx(x, y)] <= BASALTE, semer = (nb, f) => { for (let i = 0, g2 = 0; i < nb && g2 < 6000; g2++) { const x = 2 + Math.floor(a() * (L - 4)), y = y0 + 2 + Math.floor(a() * (y1 - y0 - 1)); if (vierge(x, y) && f(x, y) !== false) i++; } }, gaz = (x, y) => { this.q[idx(x, y)] = GAZ; if (this.t[idx(x, y)] === BASALTE) this.t[idx(x, y)] = ROCHE; }, k = (y1 - y0) / 25;
    for (let v = yh + 9; v < P.s - HAUT; v += 14) for (const x of [21, 23, 22, 24, 20]) if (vierge(x, v)) { gaz(x, v); break; }
    semer(Math.round(4 * k), (x, y) => (y < yh + 3 ? false : gaz(x, y))); semer(Math.round(5 * k), (x, y) => (!duP.has(idx(x, y)) || y < yh + 2 || y > P.s - 3 ? false : void (this.t[idx(x, y)] = BLOC))); semer(Math.round(7 * k), (x, y) => (y > P.s - 2 ? false : void (this.t[idx(x, y)] = BLOC)));
    // Les minerais, au compte exact de l'étage, par filons d'un à quatre cubes.
    MINERAIS.forEach((T, s) => { let r = E.minerais[T?.id] ?? 0; for (let g2 = 0; r > 0 && g2 < 20000; g2++) { const x = 2 + Math.floor(a() * (L - 4)), y = y0 + 2 + Math.floor(a() * (y1 - y0 - 1)); if (!vierge(x, y)) continue; const V = [[x, y]]; for (const [u, v] of V4) if (V.length < Math.min(4, r) && a() < 0.6 && vierge(x + u, y + v)) V.push([x + u, y + v]); for (const [u, v] of V) { this.q[idx(u, v)] = s; if (this.t[idx(u, v)] === BASALTE && a() < 0.6) this.t[idx(u, v)] = ROCHE; } r -= V.length; } });
    this.compter(e, y0, y1, n, D); this.change(); this.reperer();
  }
  /** Le compte exact de l'étage : les cubes en trop, sur les bords, deviennent de la roche morte. Puis le registre s'ouvre ; il ne changera plus. */
  compter(e, y0, y1, n, dons) {
    const E = ETAGES[e], I = [], C = new Uint8Array(N); for (let i = y0 * L; i < (y1 + 1) * L; i++) if ((this.t[i] >= TUF && this.t[i] <= BASALTE) || this.t[i] === BLOC) I.push(i); const bord = (i) => Math.min(i % L, L - 1 - (i % L)) + 1.6 * n((i % L) * 0.4, ((i / L) | 0) * 0.3);
    const trop = new Set(I.filter((i) => this.q[i] === RIEN && this.t[i] !== BLOC && ((i / L) | 0) >= y0 + 2).sort((a, b) => bord(a) - bord(b)).slice(0, Math.max(0, I.length - E.cubes))); for (const i of I) if (trop.has(i)) this.t[i] = DALLE; else C[i] = this.q[i] >= TEIDITE && this.q[i] <= TITANE ? this.q[i] : ROC; this.reg = new Registre(e, C, dons); this.sorti.fill(0);
  }
  /** Ce que contiennent les caisses : le même matériel pour tout le monde. */
  dons(e) { return [...ETAGES[e].caisses]; }
  naitre(g, x, y, nid) { const B = BETES[g]; this.betes.push({ id: `${g}${this.betes.length}_${this.graine}`, g, x, y, pv: B.pv, etat: 'dort', t: this.alea() * 9, nid, dir: this.alea() < 0.5 ? -1 : 1, vx: 0, vy: 0, coup: 0, s: this.alea() }); }
  perce(x, y, muet) {
    const i = idx(x, y), t = this.t[i], q = this.q[i]; this.t[i] = VIDE; this.q[i] = RIEN; this.deg[i] = 0; this.change(); this.ev.push({ t: 'perce', x: x + 0.5, y: y + 0.5, m: t, q, muet });
    if (q === GAZ && !muet) { this.gaz[i] = DANGER.gaz.souffle; this.ev.push({ t: 'gaz', x: x + 0.5, y: y + 0.5 }); }
    if (!muet) for (const [u, v] of V4) { const n = this.type(x + u, y + v); if (n === CREUX || n === POCHE) this.decouvrir(x + u, y + v); } return q;
  }
  /** Une caverne s'ouvre d'un coup ; ses habitants se réveillent. Une poche laisse couler sa lave. */
  decouvrir(x, y) {
    const T = this.type(x, y), P = [[x, y]]; if (T !== CREUX && T !== POCHE) return; let n = 0, sx = 0, sy = 0; while (P.length) { const [a, b] = P.pop(); if (this.type(a, b) !== T) continue; const i = idx(a, b); this.t[i] = VIDE; if (T === POCHE) { this.lave[i] = 1; this.ageL[i] = 0; } n++; sx += a + 0.5; sy += b + 0.5; for (let v = -1; v <= 1; v++) for (let u = -1; u <= 1; u++) if (this.dans(a + u, b + v)) { this.vu[idx(a + u, b + v)] = 1; if (!u || !v) P.push([a + u, b + v]); } }
    this.change(); if (T === POCHE) { this.ev.push({ t: 'lave', x: sx / n, y: sy / n }); return; } const k = this.creux.findIndex((c) => !c.lave && x >= c.x && x < c.x + c.w && y >= c.y && y < c.y + c.h); if (k >= 0) { this.creux[k].ouvert = true; if (this.creux[k].gal) this.percee(this.creux[k]); } let nb = 0; for (const b of this.betes) if (b.nid === k && b.etat === 'dort') { b.etat = 'leve'; b.t = -0.35 - 0.4 * nb++; } this.ev.push({ t: 'caverne', gal: k >= 0 && !!this.creux[k].gal, x: sx / n, y: sy / n, nb, gros: this.betes.some((b) => b.nid === k && b.g === 'beh' && b.pv > 0) });
  }
  // ——— Chemins ———
  /** Distance en cases depuis un point, par le vide. bas : sans entrer dans la cale ni l'étage. */
  carte(sx, sy, bas = true) {
    const D = new Float32Array(N).fill(1e9), y0 = bas ? this.sol() + CALE : 0; if (!this.dans(sx, sy)) return D; D[idx(sx, sy)] = 0;
    // Une bête suit les parois : traverser le vide lui coûte quatre fois plus.
    const F = [[idx(sx, sy)]]; for (let d = 0; d < F.length; d++) for (const i of F[d] ?? []) { if (D[i] !== d) continue; const x = i % L, y = (i / L) | 0; for (const [u, v] of V4) { const a = x + u, b = y + v; if (!this.dans(a, b) || b < y0) continue; const j = idx(a, b); if (this.t[j] !== VIDE) continue; const n = d + (this.appui(a, b) ? 1 : 4); if (n < D[j]) { D[j] = n; (F[n] ??= []).push(j); } } } return D;
  }
  /** Une case où une bête a prise : la roche la touche, par un côté ou par un coin. */
  appui(x, y) { for (let v = -1; v < 2; v++) for (let u = -1; u < 2; u++) if ((u || v) && this.plein(x + u, y + v)) return true; return false; }
  /** Le mécha tient-il autour de cette case ? Il occupe trois cases sur trois. */
  tient(x, y) { for (let v = -1; v < 2; v++) for (let u = -1; u < 2; u++) if (this.plein(x + u, y + v)) return false; return true; }
  /** Le chemin du mécha jusqu'à sa cale, de case en case. */
  retour() {
    const e = this.exo, but = idx(AXE, Math.floor(this.quai())), D = new Map([[but, 0]]), Q = [but]; for (let k = 0; k < Q.length; k++) { const i = Q[k], x = i % L, y = (i / L) | 0; for (const [u, v] of V4) { const j = idx(x + u, y + v); if (!D.has(j) && this.tient(x + u, y + v)) { D.set(j, D.get(i) + 1); Q.push(j); } } }
    let x = Math.floor(e.x), y = Math.floor(e.y), d = 1e9, b = null; for (let v = -1; v <= 1; v++) for (let u = -1; u <= 1; u++) { const k = D.get(idx(x + u, y + v)); if (k !== undefined && k + Math.hypot(u, v) < d) { d = k + Math.hypot(u, v); b = [x + u, y + v]; } } if (!b) return null;
    const C = [b]; [x, y] = b; while (D.get(idx(x, y)) > 0 && C.length < 500) { const [u, v] = V4.reduce((m, [p, q]) => ((D.get(idx(x + p, y + q)) ?? 1e9) < (D.get(idx(x + m[0], y + m[1])) ?? 1e9) ? [p, q] : m)); x += u; y += v; C.push([x, y]); } return [...C.map(([a, c]) => [a + 0.5, c + 0.5]), [AXE, this.quai()]];
  }
  // ——— Labo ———
  recherche(e = this.bas + 1) { return ETAGES[e]?.recherche ?? null; }
  manque(e = this.bas + 1) { const r = this.recherche(e), M = {}; if (!r) return { tx: 1e9 }; if (this.tx < r.tx) M.tx = r.tx - this.tx; for (const k in r.pieces) if ((this.pieces[k] ?? 0) < r.pieces[k]) M[k] = r.pieces[k] - (this.pieces[k] ?? 0); return M; }
  /** Payer la recherche ouvre le chantier : la roche visée se dévoile, son contenu est compté. */
  payer(e = this.bas + 1) { const r = this.recherche(e); if (this.chantier || e > 2 || !r || e !== this.bas + 1 || Object.keys(this.manque(e)).length) return false; this.tx -= r.tx; for (const k in r.pieces) this.pieces[k] -= r.pieces[k]; this.chantier = { e, equipe: null, h: 0, credit: 0, depuis: 0, loyer: 0 }; this.semer(e, this.graine + e * 101); this.ev.push({ t: 'recherche', e }); return true; }
  // ——— Chantier ———
  fait(p) { return this.places.includes(p.k); }
  pret(p) { return !this.fait(p) && p.cases.every((i) => this.t[i] === VIDE && this.lave[i] < 0.05); }
  /** Où en est le chantier : ses heures, et les cubes de l'étage. Rien de ce que creuse le mécha ne change les heures ni le loyer. */
  suivi() { const c = this.chantier; if (!c) return null; const r = this.recherche(c.e), t = this.reg.total.cubes, p = this.reg.pris.cubes; return { e: c.e, part: c.h / r.h, reste: r.h - c.h, robots: r.robots, loyer: r.robots * LOYER, cubes: t, pris: p, bord: this.exo.soute.cubes.length + this.tires() }; }
  /** L'équipe se loue en entier, ou vient en entier des ROBX libres de l'Entrepôt (D994). Lancé, le chantier va à son terme. */
  lancable(q) { const c = this.chantier, r = c && this.recherche(c.e); return !!c && !c.equipe && this.mode === 'repos' && (q === 'louee' ? this.tx >= r.robots * LOYER : q === 'entrepot' && this.robx >= r.robots); }
  lancer(q) { if (!this.lancable(q)) return false; const c = this.chantier, r = this.recherche(c.e); if (q === 'louee') { c.loyer = r.robots * LOYER; this.tx -= c.loyer; } else this.robx -= r.robots; c.equipe = q; this.salle.poster(); this.ev.push({ t: 'equipe', q }); return true; }
  /** L'équipe décaisse et pose jusqu'au dernier jour, à la mesure de ce qui reste, sans ouvrir les cavernes. Le chantier finit à l'heure, jamais avant. */
  avancer(h) {
    const c = this.chantier, P = plan(c.e), r = this.recherche(c.e), avant = r.h - c.h; c.h += h; if (c.h >= r.h - 1e-6) { this.ouvrir(); return; }
    const file = [...P.puits, ...P.gauche.flatMap((i, k) => [i, P.droite[k]])].filter((i) => this.t[i] !== VIDE), poses = P.poses.filter((p) => !this.fait(p)); c.credit += (h / avant) * (file.length + poses.reduce((s, p) => s + POSES[p.g].poids, 0)); let k = 0;
    while (k < file.length && c.credit >= 1) { const i = file[k++]; this.lave[i] = 0; this.perce(i % L, (i / L) | 0, true); this.sorti[i] = 1; this.vu[i] = 1; c.credit--; }
    if (k >= file.length) for (const g of ['etai', 'dalle', 'lampe']) for (const p of poses) { if (p.g !== g) continue; if (c.credit < POSES[g].poids) break; this.places.push(p.k); c.credit -= POSES[g].poids; }
    if (k) this.reperer();
  }
  /** L'étage s'ouvre : tout ce que le mécha n'a pas remonté est donné d'un coup, comme s'il avait tout creusé. */
  ouvrir() {
    const c = this.chantier, r = this.recherche(c.e), la = this.mode === 'pilote' || this.mode === 'rentre', toi = JSON.parse(JSON.stringify(this.reg.pris)), reste = this.reg.solder(); this.crediter(reste, c.e); this.dernier = { e: c.e, toi, reste, total: this.reg.total }; if (c.equipe === 'entrepot') this.robx += r.robots;
    this.pepites = []; this.balles = []; this.betes = []; this.chutes = []; this.tirs = []; this.caisses = []; this.lave.fill(0); this.gaz.fill(0); this.sas = 100; this.bas = c.e; this.chantier = null; this.places = this.places.filter((k) => !k.startsWith(`${c.e}`)); this.q.fill(RIEN, 0, this.sol() * L); this.amenager(c.e); this.salle.ouvrir(); this.reperer(); this.exo.soute = this.vide();
    if (la) { this.ouvre = 0; this.mode = 'ouvre'; } else { this.salle = new Salle(this); this.mode = 'repos'; } Object.assign(this.exo, { x: AXE, y: this.quai(), vx: 0, vy: 0, base: true, fore: [], cible: null, chemin: null, plein: 0 }); this.ev.push({ t: 'etage', e: c.e });
  }
  // ——— Ce qui entre à l'Entrepôt ———
  /** Le seul endroit où une ressource de la mine entre dans le stock : un lot accepté par le registre. */
  crediter(lot, e) { this.stock.roche += lot.roche * ETAGES[e].kg; for (const o of MINERAIS) if (o?.kg) this.stock[o.id] += (lot.minerais[o.id] ?? 0) * o.kg; for (const t of lot.caisses) { MC.ajouter(this.cfg, t); this.trouves.push(t); this.ev.push({ t: 'don', id: t }); } }
  /** À la cale : tout ce qui est à bord passe au registre, d'un coup. */
  livrer() {
    const s = this.exo.soute, P = this.pepites.filter((p) => p.tire && !p.livre), c = this.chantier; if (!c || !(P.length + s.cubes.length + s.caisses.length)) return; const envoi = { cubes: [...s.cubes, ...P.map((p) => p.i)], caisses: [...s.caisses] }, r = this.reg.remonter(envoi, { place: this.S.benne + this.S.soute, fore: this.S.fore, secondes: c.depuis });
    c.depuis = 0; for (const p of P) p.livre = true; s.cubes = []; s.caisses = []; if (r.refus) { this.ev.push({ t: 'refus', pourquoi: r.refus }); return; } this.crediter(r.lot, c.e); this.ev.push({ t: 'remonte', lot: r.lot, e: c.e, ...envoi });
  }
  // ——— Rendement et temps qui passe ———
  robots() { return LIGNES; }
  /** La règle du jeu (recherches::repartition) : chaque ligne va là où il reste le plus à prendre. Rend les kg/h de chaque étage ouvert. */
  repartir() { const R = ETAGES.slice(0, this.bas + 1).map((E) => E.plafond * KG_M3), P = R.map(() => 0); for (let k = 0; k < LIGNES; k++) { const e = R.indexOf(Math.max(...R)), v = Math.min(ROBX_KG_H, R[e]); R[e] -= v; P[e] += v; } return P.map((v) => v * (1 - this.malus())); }
  debit() { return this.repartir().reduce((s, v) => s + v, 0); }
  /** Les heures passées depuis le début du chantier, à l'horloge du serveur (jeu.js). */
  heure() { return this.chantier.h; }
  reparer(h) { if (this.degats <= 0 || (this.mode !== 'repos' && this.mode !== 'ouvre')) return; const d = Math.min(this.degats, (100 / MECHA.heures) * h, Math.max(0, this.tx) / MECHA.txPoint); this.degats -= d; this.tx -= d * MECHA.txPoint; if (this.degats <= 1e-6) { this.degats = 0; if (this.hs) { this.hs = false; this.ev.push({ t: 'repare' }); } } if (!this.hs) this.etat = 100 - this.degats; }
  // ——— Atelier du mécha ———
  acheter(t) { const o = CHASSIS.find((c) => c.id === t) ?? MC.EQ[t]; if (!o || this.tx < o.prix || !o.prix || (o.apres && !this.cfg.stock.some((x) => x.t === o.apres))) return null; if (o.libres !== undefined) { if (this.cfg.garage.includes(t)) return null; this.cfg.garage.push(t); this.tx -= o.prix; MC.changer(this.cfg, t); this.regler(); return t; } this.tx -= o.prix; const n = MC.ajouter(this.cfg, t); this.ev.push({ t: 'achat' }); return n; }
  ameliorer(id) { const o = MC.objet(this.cfg, id), p = o && MC.prixNiveau(o); if (!p || this.tx < p) return false; this.tx -= p; o.n++; this.regler(); this.ev.push({ t: 'achat' }); return true; }
  monter(place, id) { const ok = MC.monter(this.cfg, place, id); if (ok) { this.regler(); this.ev.push({ t: 'monte' }); } return ok; }
  changer(id) { const ok = MC.changer(this.cfg, id); if (ok) { this.regler(); this.ev.push({ t: 'monte' }); } return ok; }
  // ——— Prendre les commandes, rendre la main ———
  libre() { return this.mode === 'repos' && !!this.chantier?.equipe && !this.hs && this.S.mw <= this.S.mwMax + 1e-6; }
  prendre() { if (!this.libre()) return false; this.mode = 'eveil'; this.temps = 0; this.chantier.depuis = 0; this.compte.descentes++; Object.assign(this.exo, { x: AXE, y: this.quai(), vx: 0, vy: 0, dir: 1, fore: [], base: true, soute: this.vide(), choc: 0, chemin: null, pose: 0, coups: 0, plein: 0, auSol: false }); this.recharger(); this.trace = []; this.sonarT = 0; this.ev.push({ t: 'eveil' }); return true; }
  rendre() { if (this.mode !== 'pilote') return false; this.mode = 'rentre'; this.exo.chemin = this.exo.base ? [] : this.retour(); this.exo.fore = []; this.ev.push({ t: 'rentre' }); return true; }
  poids() { const s = this.exo.soute; return this.tires() * REMORQUE.place + Object.entries(s.mat).reduce((a, [g, n]) => a + n * PLACES[g], 0) + s.caisses.length * PLACES.caisse; }
  place() { return this.S.soute - this.poids(); }
  /** Ce que pèsent la soute et la benne, de 0 à 1. */
  charge() { return cl(0.5 * (this.poids() / this.S.soute) + 0.5 * (this.exo.soute.cubes.length / this.S.benne), 0, 1); }
  abime() { return 1 - MECHA.frein * (this.degats / 100); }
  vitesse() { return this.S.vit * this.abime() * (1 - MECHA.charge * this.charge()); }
  /** En panne, la roche à bord est perdue pour le mécha : elle reste due, et sera donnée à la fin du chantier. Le minerai et les caisses retombent au sol. */
  /** Un coup : l'état baisse, une part reste en dégâts. À zéro, le mécha s'éteint. */
  heurter(d, x, y, brut) { const e = this.exo; if (this.mode !== 'pilote' || e.base) return; const k = brut ? d : d * this.S.encaisse; this.etat -= k; this.degats = Math.min(95, this.degats + k * MECHA.garde); this.etat = Math.min(this.etat, 100 - this.degats); if (!brut) { e.choc = 1; const n = Math.hypot(e.x - x, e.y - y) || 1; e.vx += ((e.x - x) / n) * 3.4; e.vy += ((e.y - y) / n) * 2; this.ev.push({ t: 'heurt', x: e.x + (x - e.x) * 0.5, y: e.y + (y - e.y) * 0.5, d: k }); } if (this.etat <= 0) this.tomber(); }
  tomber() { this.etat = 0; this.degats = 100; this.hs = true; this.mode = 'panne'; this.panneT = 0; this.exo.fore = []; for (const k of this.exo.soute.caisses) Object.assign(this.caisses.find((o) => o.k === k), { pris: false, x: this.exo.x, y: Math.floor(this.exo.y) + 1.5 }); this.exo.soute = this.vide(); for (const p of this.pepites) p.tire = false; this.ev.push({ t: 'panne' }); }
  garer() { const e = this.exo; Object.assign(e, { x: AXE, y: this.quai(), vx: 0, vy: 0, base: true, chemin: null, fore: [], cible: null }); this.mode = 'repos'; const R = this.betes.filter((b) => b.pv > 0 && b.raid); this.betes = this.betes.filter((b) => !R.includes(b)); if (R.length) this.assaut(R.map((b) => b.g)); for (const b of this.betes) if (b.pv > 0 && b.etat !== 'dort') { b.etat = 'veille'; } this.tirs = []; this.balles = []; if (!this.hs) this.etat = 100 - this.degats; this.ev.push({ t: 'garde' }); }

  /** Un pas de simulation. c : { x, y, poser, sonar, rendre }. */
  pas(dt, c = {}) {
    this.horloge += dt; for (let i = 0; i < N; i++) if (this.echo[i] > 0) this.echo[i] = Math.max(0, this.echo[i] - dt / SONAR.duree); this.salle.pas(dt); this.tremble = Math.max(0, this.tremble - dt); this.exo.choc = Math.max(0, this.exo.choc - dt * 1.7); const M = this.mode, e = this.exo, actif = M === 'pilote' || M === 'rentre' || M === 'panne';
    { const ferme = M === 'repos' || M === 'ouvre' || M === 'amarre' || (M === 'eveil' && this.temps < MECHA.sas), seuil = this.sol() + CALE + SAS, but = ferme || e.y > seuil + (this.betes.some((b) => b.raid && b.pv > 0 && b.y < seuil + 4) ? 2.2 : 3.6) || Math.abs(e.x - AXE) > 3.4 ? 0 : 1; this.trappe += cl(but - this.trappe, -dt * 1.6, dt * (M === 'eveil' ? 2.9 : 2.6)); }
    if (M === 'pilote') { this.passerReel = (this.passerReel ?? 0) + dt; if (this.passerReel > 5) { this.passerReel = 0; const h = this.heure() - this.chantier.h; if (h > 0) this.avancer(h); if (this.mode !== M) return; } }
    if (M === 'ouvre') { this.ouvre += dt; if (this.ouvre > 9) { this.ouvre = null; this.garer(); } }
    if (M === 'eveil') { const av = this.temps; this.temps += dt; for (const [q, n] of MECHA.actes) if (av < q && this.temps >= q) this.ev.push({ t: 'acte', n }); if (this.temps > MECHA.lache - 0.16 && this.temps <= MECHA.lache) e.y = this.quai() + 0.20 * Math.min(1, (this.temps - MECHA.lache + 0.16) / 0.09) ** 2; if (this.temps > MECHA.lache && !e.auSol) { /* les pinces s'ouvrent : il tombe jusqu'au sol ; sur un vide, ses tuyères l'arrêtent */ const f = this.fond(), y = e.y, a = f === null ? cl(-(y - this.quai() - RETENUE) * 90 - e.vy * 9, -150, 27) : 27; /* une tuyère pousse, elle ne tire pas : sous lui, jamais plus que la pesanteur */ e.jet = f === null && (e.freine || a < 20) ? cl((27 - a) / 75, 0, 1.4) : 0; if (e.jet > 0 && !e.freine) { e.freine = 1; this.ev.push({ t: 'acte', n: 'freine' }); } e.vy = Math.min(13, e.vy + a * dt); e.y += e.vy * dt; if (f !== null && e.y >= f) { e.y = f; e.auSol = true; e.jet = 0; this.ev.push({ t: 'acte', n: 'atterrit', f: Math.min(1, e.vy / 9) }); e.vy = 0; } } if (this.temps >= MECHA.eveil || c.passe) { if (this.temps < MECHA.sas) this.ev.push({ t: 'acte', n: 'ouvre' }); this.mode = 'pilote'; this.temps = 0; e.jet = 0; e.freine = 0; this.trappe = Math.max(this.trappe, 0.9); this.charger(); this.ev.push({ t: 'pret' }); } return; }
    if (M === 'amarre') { const av = this.temps; this.temps += dt; for (const [q, n] of MECHA.ranges) if (av < q && this.temps >= q) this.ev.push({ t: 'acte', n }); if (this.temps >= MECHA.amarre || c.passe) this.garer(); return; }
    if (!actif) { if (this.sale) { this.sale = false; this.reperer(); } return; }
    this.temps += dt; this.pasChutes(dt); this.pasGaz(dt); this.pasLave(dt); this.pasBetes(dt); this.pasTirs(dt); this.pasGaleries(dt); this.pasSas(dt); this.pasPepites(dt); this.pasBalles(dt); this.pasLueur(dt);
    if (M === 'panne') { this.panneT += dt; e.vy = Math.min(9, e.vy + 14 * dt); e.vx *= 1 - dt * 3; e.fore = []; this.glisser(0, dt); this.glisser(1, dt); if (this.panneT > 3.2) this.garer(); return; }
    if (this.mode === 'rentre') { this.pasRetour(dt); return; }
    if (this.mode !== 'pilote') return; this.chantier.depuis += dt; e.plein = (e.plein ?? 0) + cl(e.soute.cubes.length / this.S.benne - (e.plein ?? 0), -dt * 0.6, dt * 2); this.sonarT = Math.max(0, this.sonarT - dt); if (c.rendre) { this.rendre(); return; } if (c.sonar) this.sonner();
    this.bouger(dt, c.x || 0, c.y || 0); const av = e.base; e.base = e.y < this.sol() + CALE - R + 0.35 && Math.abs(e.x - AXE) < 2.2; if (e.base && !av) { this.ev.push({ t: 'entre' }); this.livrer(); } if (!e.base && av) this.ev.push({ t: 'sort' });
    this.pasArme(dt, c); if (e.base) this.pasBase(dt); else { if (this.S.soude) this.etat = Math.min(100 - this.degats, this.etat + dt * this.S.soude); this.pasPose(dt, c.poser); this.pasPlafond(dt); for (const o of this.caisses) if (!o.pris && this.creux[o.nid]?.ouvert && Math.hypot(o.x - e.x, o.y - e.y) < 2.3) { o.pris = true; e.soute.caisses.push(o.k); this.ev.push({ t: 'trouve', x: o.x, y: o.y, m: CAISSE }); } }
    this.peut = (this.peut ?? 0) - dt; if (this.peut <= 0) { this.peut = 0.1; this.voir(); if (this.sale) { this.sale = false; this.reperer(); } }
  }
  pasRetour(dt) { const e = this.exo, C = e.chemin; if (!C || e.long > 40) { e.long = 0; this.verser(); this.garer(); return; } e.long = (e.long ?? 0) + dt; let v = Math.max(5.5, this.vitesse()) * 1.35 * dt; while (v > 0 && C.length) { const [x, y] = C[0], by = C.length === 1 ? this.quai() : y, dx = x - e.x, dy = by - e.y, d = Math.hypot(dx, dy); if (d <= v) { e.x = x; e.y = by; v -= d; C.shift(); } else { e.vx = (dx / d) * 6; e.vy = (dy / d) * 6; e.x += (dx / d) * v; e.y += (dy / d) * v; if (Math.abs(dx) > 0.1) e.dir = Math.sign(dx); v = 0; } } this.voir(); if (!C.length) { e.long = 0; this.verser(); this.amarrer(); } }
  /** De retour : le sas se referme dessous, les pinces le reprennent, la cale s'éteint. */
  amarrer() { const e = this.exo; Object.assign(e, { x: AXE, y: this.quai(), vx: 0, vy: 0, base: true, chemin: null, fore: [], cible: null }); this.mode = 'amarre'; this.temps = 0; }
  /** La hauteur du mécha posé au fond, sous la cale ; rien si le vide est trop profond. */
  fond() { const a = this.sol() + CALE + 2; for (let y = a; y < a + 6; y++) for (const u of [-1.3, 0, 1.3]) if (this.plein(Math.floor(AXE + u), y)) return y - R - 0.001; return null; }
  /** Le mécha se gare : tout est livré, et ce qui montait encore est arrivé. */
  verser() { this.livrer(); this.pepites = this.pepites.filter((p) => !p.tire && p.monte === undefined); this.exo.soute = this.vide(); this.exo.plein = 0; }
  pasBase(dt) {
    const e = this.exo; this.etat = Math.min(100 - this.degats, this.etat + dt * MECHA.soin); e.verse = (e.verse ?? 0) - dt; if (e.verse > 0) return; e.verse = 0.09; this.livrer();
    if (e.plein > 0.02) this.ev.push({ t: 'verse', x: e.x, y: e.y }); const p = this.pepites.find((o) => o.tire); if (p) { p.tire = false; p.monte = 0; p.x0 = p.x; p.y0 = p.y; return; } this.recharger(); this.charger();
  }
  /** Le matériel se charge seul : deux étais et deux lumières au plus s'il y a où les poser, un sceau si une galerie est ouverte. Les dalles sont l'affaire de l'équipe. */
  charger() { if (!this.chantier) return; const s = this.exo.soute, P = plan(this.chantier.e); let n = 0; for (const g of ['etai', 'lampe']) { const L2 = Math.min(2, P.poses.filter((p) => p.g === g && this.pret(p)).length); while ((s.mat[g] ?? 0) < L2 && this.place() - PLACES[g] >= 6) { s.mat[g] = (s.mat[g] ?? 0) + 1; n++; } } if (!s.mat.sceau && this.ouvertes().length && this.place() >= PLACES.sceau) { s.mat.sceau = 1; n++; } if (n) this.ev.push({ t: 'charge', n }); }
  /** La pose la plus proche que le mécha peut faire d'ici, avec ce qu'il a à bord. */
  posable() { const e = this.exo; if (!this.chantier || this.mode !== 'pilote' || e.base) return null; const g0 = e.soute.mat.sceau && this.scellable(); if (g0) return g0; let b = null, d = 1e9; for (const p of plan(this.chantier.e).poses) { if (!(e.soute.mat[p.g] > 0)) continue; const dx = Math.abs(p.x - e.x), dy = p.g === 'etai' ? 0 : Math.abs(p.y - e.y); if (dx > (p.g === 'dalle' ? 2.4 : 2.2) || dy > (p.g === 'lampe' ? 4.1 : 3.1) || e.y < p.y - 4 || dx + dy * 0.3 > d || !this.pret(p)) continue; d = dx + dy * 0.3; b = p; } return b; }
  pasPose(dt, oui) { const e = this.exo, p = this.posable(); e.but = p; if (!oui || !p) { e.pose = Math.max(0, (e.pose ?? 0) - dt * 3); return; } e.pose = (e.pose ?? 0) + dt / (p.g === 'sceau' ? GALERIE.sceau : MECHA.pose); if (e.pose < 1) return; e.pose = 0; e.soute.mat[p.g]--; if (!e.soute.mat[p.g]) delete e.soute.mat[p.g]; if (p.g === 'sceau') { this.sceller(p.c); return; } this.places.push(p.k); this.ev.push({ t: 'pose', g: p.g, x: p.x, y: p.y }); }
  // ——— Le mécha se déplace et fore ———
  glisser(d, dt) { const e = this.exo, K = d ? 'y' : 'x', O = d ? 'x' : 'y', V = d ? 'vy' : 'vx', s = Math.sign(e[V]); if (!s) return false; const q = e[K] + e[V] * dt, c = Math.floor(q + s * R), A = Math.floor(e[O] - R + 0.05), B = Math.floor(e[O] + R - 0.05); for (let l = A; l <= B; l++) if (d ? this.plein(l, c) : this.plein(c, l)) { e[K] = s > 0 ? Math.min(q, Math.max(e[K], c - R - 0.001)) : Math.max(q, Math.min(e[K], c + 1 + R + 0.001)); e[V] = 0; return [c, A, B]; } e[K] = q; return false; }
  bouger(dt, ix, iy) {
    const e = this.exo, n = Math.hypot(ix, iy); if (n > 1) { ix /= n; iy /= n; } const v = this.vitesse(), k = Math.min(1, dt * 7.5); e.vx += (ix * v - e.vx) * k; e.vy += (iy * v + (!iy && this.ras() ? 2 : 0) - e.vy) * k; e.pousse = [ix, iy]; e.fore = []; if (Math.abs(ix) > 0.2) e.dir = Math.sign(ix); this.corps(dt); const h = Math.abs(ix) >= Math.abs(iy); this.axe(0, dt, ix, h); this.axe(1, dt, iy, !h);
    if (this.lave[idx(cl(Math.floor(e.x), 0, L - 1), cl(Math.floor(e.y), 0, H - 1))] > 0 || !this.tientIci()) this.degager();
  }
  /** À moins d'une demi-case du sol, sans rien demander : le mécha se repose. */
  ras() { const e = this.exo, y = e.y + R + 0.55; for (const u of [-1, 0, 1]) if (this.plein(Math.floor(e.x + u), Math.floor(y))) return true; return false; }
  /** Au contact : une petite bête recule sous la poussée, le Broyeur arrête le mécha. Aucun ne passe au travers de l'autre. */
  corps(dt) { const e = this.exo; for (const b of this.betes) { if (b.pv <= 0) { /* une petite bête tuée est projetée, puis poussée par les jambes */ if (b.g === 'beh') continue; const d = b.x - e.x; if (Math.abs(d) < 1.0 && Math.abs(b.y - e.y) < 1.9 && e.vx * d > 0) b.glisse = e.vx; if (b.glisse) { const x = b.x + b.glisse * dt, s = Math.sign(b.glisse), Y = Math.floor(b.y); if (!this.plein(Math.floor(x + s * 0.7), Y) && this.plein(Math.floor(x), Y + 1)) b.x = x; else b.glisse = 0; b.glisse *= Math.exp(-dt * 5); if (Math.abs(b.glisse) < 0.05) b.glisse = 0; } continue; } if (b.etat === 'dort' || b.sas) continue; const r = BETES[b.g].corps, dx = b.x - e.x, q = r - Math.abs(dx); if (q <= 0 || Math.abs(b.y - e.y) > 1.5 + r * 0.35) continue; const s = Math.sign(dx) || e.dir; if (b.g === 'beh') { if (e.vx * s > 0) e.vx = 0; e.vx -= s * Math.min(3, q * 6); } else { if (e.vx * s > 0) e.vx *= 0.85; const x = b.x + s * Math.min(q, dt * 3.2); if (!this.plein(Math.floor(x + s * 0.3), Math.floor(b.y))) b.x = x; } } }
  tientIci() { const e = this.exo; for (const u of [-1.3, 0, 1.3]) for (const v of [-1.3, 0, 1.3]) if (this.plein(Math.floor(e.x + u), Math.floor(e.y + v))) return false; return true; }
  /** Coincé dans une case qui vient de se remplir : le mécha la brise. */
  degager() { const e = this.exo; for (const u of [-1.3, 0, 1.3]) for (const v of [-1.3, 0, 1.3]) { const x = Math.floor(e.x + u), y = Math.floor(e.y + v), t = this.type(x, y); if (t !== VIDE && t !== DALLE) this.perce(x, y); } }
  axe(d, dt, i, principal) {
    const e = this.exo, O = d ? 'x' : 'y', s = Math.sign(d ? e.vy : e.vx), r = this.glisser(d, dt); if (!r || Math.abs(i) < 0.3 || Math.sign(i) !== s) return; const [c] = r, m = Math.floor(e[O]) + 0.5, n = Math.floor(e[O]), mur = (l) => (d ? this.plein(l, c) : this.plein(c, l)); if (!principal) return; if (Math.abs(e[O] - m) > 0.01) e[O] += cl(m - e[O], -dt * 4.4, dt * 4.4);
    for (const l of [n - 1, n, n + 1]) if (mur(l)) this.forer(d ? l : c, d ? c : l, dt);
  }
  forer(x, y, dt) {
    const i = idx(x, y), t = this.type(x, y), e = this.exo, dur = !this.dans(x, y) || t === DALLE || y < this.sol(); if (e.mord > 0) return; e.fore.push({ x, y, t, bloque: dur }); if (dur) return; this.vu[i] = Math.max(this.vu[i], 0.9); this.deg[i] += (dt * this.S.fore * this.abime()) / DURETE[t]; if (this.deg[i] < 1) return;
    const q = this.perce(x, y); this.compte.cases++; this.etat = Math.max(1, this.etat - MECHA.usure); this.extraire(i, q, x, y);
  }
  /** Un cube creusé. Il ne sort qu'une fois : la lave durcie au même endroit ne redonne rien. Benne pleine, la roche reste en bas, et reste due. */
  extraire(i, q, x, y) { const s = this.exo.soute; if (!this.reg.cases[i] || this.sorti[i]) return; if (q >= TEIDITE && q <= TITANE) { this.sorti[i] = 1; this.detacher(q, x + 0.5, y + 0.5, i); } else if (s.cubes.length < this.S.benne) { this.sorti[i] = 1; s.cubes.push(i); if (s.cubes.length >= this.S.benne) this.ev.push({ t: 'comble' }); } }
  // ——— Dangers ———
  pasChutes(dt) {
    if (this.verDanger !== this.version) { this.verDanger = this.version; for (let i = 0; i < N - L; i++) if (this.t[i] === BLOC && this.t[i + L] === VIDE && !this.chutes.some((c) => c.i === i)) { this.chutes.push({ i, x: (i % L) + 0.5, y: Math.floor(i / L) + 0.5, t: DANGER.tremble, vy: 0, a: 0, mal: DANGER.bloc }); this.vu[i] = 1; this.ev.push({ t: 'craque', x: (i % L) + 0.5, y: Math.floor(i / L) + 0.5 }); } }
    const e = this.exo; for (const c of this.chutes) {
      if (c.t > 0) { c.t -= dt; if (c.i >= 0) { if (this.t[c.i] !== BLOC) c.fini = true; else if (c.t <= 0) { this.t[c.i] = VIDE; this.q[c.i] = RIEN; this.deg[c.i] = 0; this.change(); c.i = -1; } } continue; }
      c.vy = Math.min(17, c.vy + 26 * dt); c.y += c.vy * dt; c.a += dt * 0.7; if (!c.touche && Math.abs(e.x - c.x) < 1.75 && Math.abs(e.y - c.y) < 1.7) { c.touche = true; this.heurter(c.mal, c.x, c.y); } for (const b of this.betes) if (b.pv > 0 && b.etat !== 'dort' && Math.hypot(b.x - c.x, b.y - c.y) < 0.9) this.blesser(b, 45);
      if (this.plein(Math.floor(c.x), Math.floor(c.y + 0.45))) { c.fini = true; this.ev.push({ t: 'ecrase', x: c.x, y: Math.floor(c.y + 0.45) }); }
    } this.chutes = this.chutes.filter((c) => !c.fini);
  }
  /** Un plafond sans étai s'effrite au-dessus du mécha. */
  pasPlafond(dt) { const e = this.exo, P = plan(this.chantier.e), y = P.s - HAUT, dedans = e.y > y && Math.abs(e.x - AXE) > 3.4; this.effrite = (this.effrite ?? 4) - (dedans ? dt : 0); if (this.effrite > 0) return; this.effrite = 2.4 + this.alea() * 3.4; const x = Math.floor(e.x + e.vx * 0.7 + (this.alea() - 0.5) * 5), nu = (u) => this.type(u, y) === VIDE && this.type(u, y - 1) !== VIDE, tenu = P.poses.some((p) => p.g === 'etai' && this.fait(p) && Math.abs(p.x - x - 0.5) < 2.8); if (!nu(x) || tenu || (x >= PUITS[0] && x <= PUITS[1])) return; this.chutes.push({ i: -2, x: x + 0.5, y: y + 0.45, t: 0.85, vy: 0, a: 0, mal: DANGER.plafond, petit: 1 }); this.ev.push({ t: 'craque', x: x + 0.5, y: y - 0.3 }); }
  /** Le gaz se répand de vide en vide, puis s'estompe. */
  pasGaz(dt) {
    this.gT = (this.gT ?? 0) + dt; if (this.gT >= 0.08) { const D = this.gT, G = this.gaz; this.gT = 0; let vif = 0; for (let i = L; i < N - L; i++) { if (G[i] < 0.012) { G[i] = 0; continue; } vif++; for (const d of [1, -1, L, -L]) { const j = i + d; if (this.t[j] !== VIDE) continue; const f = (G[i] - G[j]) * 0.17; if (f > 0) { G[i] -= f; G[j] += f; } } G[i] *= 1 - DANGER.gaz.perte * D; } this.gazVif = vif; }
    if (this.gazVif && this.mode === 'pilote' && !this.exo.base) { const e = this.exo; let c = 0; for (const u of [-1.1, 0, 1.1]) for (const v of [-1.1, 0, 1.1]) c = Math.max(c, this.gaz[idx(Math.floor(e.x + u), Math.floor(e.y + v))] ?? 0); this.exo.gaz = Math.min(1, c * 1.5); if (c > 0.12) this.heurter(DANGER.gaz.mal * Math.min(1, c * 1.5) * dt, 0, 0, true); } else this.exo.gaz = 0;
  }
  /** La lave coule, s'étale, puis refroidit en basalte. */
  pasLave(dt) {
    this.lT = (this.lT ?? 0) + dt; const V = this.lave, A = this.ageL, e = this.exo; if (this.lT >= 0.07) { const D = this.lT; this.lT = 0; let vif = 0, fige = 0; const passe = (i, j, f) => { if (f <= 0) return; A[j] = V[j] > 0.01 ? Math.max(A[j], A[i]) : A[i]; V[i] -= f; V[j] += f; this.vu[j] = 1; };
      for (let i = N - L - 1; i >= L; i--) { if (V[i] <= 0) continue; vif++; A[i] += D; if (V[i] < 0.03) { V[i] = 0; continue; } if (this.t[i + L] === VIDE && V[i + L] < 1 && Math.floor(i / L) + 1 < H) passe(i, i + L, Math.min(V[i], 1 - V[i + L], 0.45)); else for (const d of this.alea() < 0.5 ? [1, -1] : [-1, 1]) if (this.t[i + d] === VIDE && V[i] - V[i + d] > 0.06) passe(i, i + d, (V[i] - V[i + d]) * 0.30); if (A[i] > DANGER.lave.vie + (i % 7) * 0.25) { const x = i % L, y = (i / L) | 0; if (V[i] > 0.38 && !(Math.abs(x + 0.5 - e.x) < 2.1 && Math.abs(y + 0.5 - e.y) < 2.1)) { this.t[i] = BASALTE; this.q[i] = RIEN; this.deg[i] = 0; this.vu[i] = 1; fige++; } V[i] = 0; } }
      if (fige) { this.change(); this.ev.push({ t: 'fige', n: fige }); } this.laveVif = vif; }
    if (this.laveVif && this.mode === 'pilote' && !e.base) { let c = 0; for (const u of [-1.2, 0, 1.2]) for (const v of [-1.2, 0, 1.3]) c = Math.max(c, V[idx(Math.floor(e.x + u), Math.floor(e.y + v))] ?? 0); e.brule = c > 0.12 ? Math.min(1, c * 2) : 0; if (e.brule) this.heurter(DANGER.lave.mal * e.brule * dt * this.S.encaisse, 0, 0, true); } else e.brule = 0;
  }
  // ——— La faune ———
  vue(ax, ay, bx, by) { const n = Math.ceil(Math.hypot(bx - ax, by - ay) * 2.5); for (let k = 1; k < n; k++) if (this.plein(Math.floor(ax + ((bx - ax) * k) / n), Math.floor(ay + ((by - ay) * k) / n))) return false; return true; }
  blesser(b, d) { if (b.pv <= 0) return; b.pv -= d; b.touche = 1; if (b.etat === 'dort' || b.etat === 'veille') b.etat = 'court'; if (b.pv <= 0) { b.pv = 0; b.etat = 'mort'; b.t = 0; b.vx = 0; b.glisse = b.g === 'beh' ? 0 : (Math.sign(b.x - this.exo.x) || this.exo.dir) * 3.4; this.compte.betes++; this.ev.push({ t: 'tue', x: b.x, y: b.y, g: b.g }); } }
  pasBetes(dt) {
    const e = this.exo, vivantes = this.betes.some((b) => b.pv > 0 && b.etat !== 'dort'), chasse = this.mode === 'pilote' && !e.base; if (vivantes && chasse) { this.dT = (this.dT ?? 0) - dt; if (this.dT <= 0 || !this.D) { this.dT = 0.22; this.D = this.carte(cl(Math.floor(e.x), 0, L - 1), cl(Math.floor(e.y), 0, H - 1)); } }
    for (const b of this.betes) {
      b.t += dt; b.touche = Math.max(0, (b.touche ?? 0) - dt * 5); const B = BETES[b.g], coule = this.lave[idx(Math.floor(b.x), Math.floor(b.y))] > 0.2; /* dans la lave, une bête prend feu et noircit ; morte, elle s'y enfonce */ if (coule && !(b.feu > 0)) this.ev.push({ t: 'flambe', x: b.x, y: b.y }); if (coule) b.feu = Math.min(1, (b.feu ?? 0) + dt * 0.8); b.coule = coule; if (b.pv <= 0) { if (coule && b.t > (b.g === 'beh' ? 3 : 1.8)) b.t = Math.max(b.t, 21); this.poser(b, dt); continue; } if (b.etat === 'dort') continue; if (coule) this.blesser(b, 60 * dt); if (b.etat === 'leve') { if (b.t > 0.75) { b.etat = 'court'; b.t = 0; } continue; } b.coup = Math.max(0, b.coup - dt);
      const assaut = b.raid && !(chasse && Math.hypot(e.x - b.x, e.y - b.y) < 5 && this.vue(b.x, b.y, e.x, e.y)), dx = (assaut ? b.but : e.x) - b.x, dy = (assaut ? this.sol() + CALE + SAS : e.y) - b.y, D0 = Math.hypot(dx, dy) || 1, d = assaut ? D0 : Math.max(0.05, D0 - 0.5);
      // pousser vers une bête, c'est la mordre, qu'elle marche ou qu'elle frappe
      const F = e.pousse, n = Math.hypot(...F); if (n > 0.4 && chasse && !assaut && d < 1.95 && (dx * -F[0] + dy * -F[1]) / (D0 * n) > 0.55) { this.blesser(b, 38 * this.S.fore * dt); e.mord = 0.12; e.bras = [-dx / D0, -dy / D0]; e.allonge = Math.min(1.9, D0 + 0.1); if (b.pv <= 0) continue; }
      if (b.etat === 'frappe') { const p = b.t / (b.g === 'gru' ? 0.6 : b.g === 'cra' ? 1.05 : 1.3); if (!b.porte && p >= B.frappe) { b.porte = true; if (b.sas) this.entamer(B.mal, b.x); else if (B.tir) { const n = D0; this.tirs.push({ x: b.x, y: b.y - 0.35, vx: (dx / n) * B.tir, vy: ((dy + 0.2) / n) * B.tir - 1.2, t: 0, mal: B.mal }); this.ev.push({ t: 'crache', x: b.x, y: b.y }); } else if (d < B.portee + 0.5) this.heurter(B.mal, b.x, b.y); } if (p >= 1) { b.etat = 'court'; b.t = 0; } if (!b.sas) this.poser(b, dt); continue; }
      if (assaut) { const haut = this.sol() + CALE + SAS - 0.5; b.sas = d < 0.45 || (b.sas && d < 0.8); if (!b.sas && b.y < haut + 2.2 && b.x > PUITS[0] && b.x < PUITS[1] + 1) { const q = (B.v * 0.8 * dt) / (d || 1); b.x += dx * Math.min(1, q); b.y += dy * Math.min(1, q); b.v = B.v; b.dir = Math.sign(dx) || 1; b.etat = 'court'; continue; } if (b.sas) { b.v = 0; b.dir = Math.sign(AXE - b.x) || 1; if (this.sas <= 0) b.entre = true; else if (b.coup <= 0) { b.etat = 'frappe'; b.t = 0; b.porte = false; b.coup = B.cadence; } continue; } } else b.sas = false;
      if (!chasse && !assaut) { b.etat = 'veille'; this.poser(b, dt); continue; } b.etat = 'court'; if (!assaut && d < B.portee && b.coup <= 0 && (d < 1.9 || this.vue(b.x, b.y, e.x, e.y))) { b.etat = 'frappe'; b.t = 0; b.porte = false; b.coup = B.cadence; b.dir = Math.sign(dx) || b.dir; continue; }
      if (!assaut && d < B.portee * 0.8 && (!B.tir || this.vue(b.x, b.y, e.x, e.y))) { b.v = 0; this.poser(b, dt); continue; }
      const x = cl(Math.floor(b.x), 0, L - 1), y = cl(Math.floor(b.y), 0, H - 1), D = assaut ? this.Ds : this.D; let m = null, k = D?.[idx(x, y)] ?? 1e9; if (k < 1e8) for (const [u, v] of V4) { const j = this.dans(x + u, y + v) ? D[idx(x + u, y + v)] : 1e9; if (j < k) { k = j; m = [x + u + 0.5, y + v + 0.5]; } } if (!m) { b.v = 0; this.poser(b, dt); continue; }
      const mx = m[0] - b.x, my = m[1] - b.y, l = Math.hypot(mx, my) || 1, v = B.v * (0.9 + 0.2 * b.s) * dt; let px = 0, py = 0; for (const o of this.betes) if (o !== b && o.pv > 0) { const ax = b.x - o.x, ay = b.y - o.y, q = Math.hypot(ax, ay); if (q < 0.9 && q > 0.01) { px += (ax / q) * (0.9 - q); py += (ay / q) * (0.9 - q); } } const nx = b.x + (mx / l) * v + px * dt * 3, ny = b.y + (my / l) * v + py * dt * 3; if (!this.plein(Math.floor(nx), Math.floor(b.y))) b.x = nx; const sur = this.plein(x, y + 1), prise = this.appui(x, y); if (b.saut > 0) b.saut -= dt; if (!assaut && (!prise || b.saut > 0)) { b.vy = Math.min(12, (b.vy || 0) + 22 * dt); const zy = b.y + b.vy * dt; if (this.plein(Math.floor(b.x), Math.floor(zy + (b.vy > 0 ? 0.5 : -0.4)))) { if (b.vy > 0) b.y = Math.floor(zy + 0.5) - 0.5; b.vy = 0; b.saut = 0; } else b.y = zy; } else if (!assaut && sur && b.g === 'gru' && my < -0.3 && !this.appui(x, y - 1)) { b.vy = -8.2; b.saut = 0.75; b.y -= 0.02; } else { b.vy = 0; if (!this.plein(Math.floor(b.x), Math.floor(ny))) b.y = ny; } b.v = B.v; if (Math.abs(mx) > 0.12) b.dir = Math.sign(mx);
    } this.exo.mord = Math.max(0, (this.exo.mord ?? 0) - dt); this.exo.brandi = Math.max(0, (this.exo.brandi ?? 0) - dt); for (const b of this.betes) if (b.entre) this.penetrer(b.g); this.betes = this.betes.filter((b) => !b.entre && (b.pv > 0 || b.t < 26));
  }
  /** Sans appui autour d'elle, une bête retombe. */
  poser(b, dt) { const x = Math.floor(b.x), y = Math.floor(b.y), appui = b.pv > 0 && (this.plein(x - 1, y) || this.plein(x + 1, y) || this.plein(x, y - 1)); if (this.plein(x, y + 1) || appui) { if (this.plein(x, y + 1)) { b.y += (y + 0.5 - b.y) * Math.min(1, dt * 10); b.vy = 0; } return; } b.vy = Math.min(12, (b.vy || 0) + 22 * dt); const ny = b.y + b.vy * dt; if (this.plein(x, Math.floor(ny + 0.5))) { b.y = Math.floor(ny + 0.5) - 0.5; b.vy = 0; } else b.y = ny; }
  pasTirs(dt) { const e = this.exo; for (const s of this.tirs) { s.t += dt; s.vy += 3 * dt; s.x += s.vx * dt; s.y += s.vy * dt; if (Math.abs(s.x - e.x) < 1.5 && Math.abs(s.y - e.y) < 1.55) { s.fini = true; this.heurter(s.mal, s.x, s.y); this.ev.push({ t: 'acide', x: s.x, y: s.y }); } else if (s.t > 2.5 || this.plein(Math.floor(s.x), Math.floor(s.y))) { s.fini = true; this.ev.push({ t: 'acide', x: s.x, y: s.y }); } } this.tirs = this.tirs.filter((s) => !s.fini); }
  // ——— Voir ———
  sonner() { if (this.sonarT > 0 || !this.S.sonar) return; this.sonarT = SONAR.recharge; const { x, y } = this.exo; for (let v = 0; v < H; v++) for (let u = 0; u < L; u++) { const i = idx(u, v), d = Math.hypot(u + 0.5 - x, v + 0.5 - y); if (d < this.S.sonar && (this.q[i] !== RIEN || this.t[i] === CREUX || this.t[i] === POCHE)) this.echo[i] = 1.15 - (0.5 * d) / this.S.sonar; } this.ev.push({ t: 'sonar', x, y }); }
  voir() { const e = this.exo, X = Math.floor(e.x), Y = Math.floor(e.y), P = this.S.vue, r = Math.ceil(P + 2); for (let v = -r; v <= r; v++) for (let u = -r; u <= r; u++) { const x = X + u, y = Y + v; if (!this.dans(x, y)) continue; const d = Math.max(0, Math.hypot(x + 0.5 - e.x, y + 0.5 - e.y) - 1.1), k = cl(1 + (P - d) / 1.4, 0, 1), i = idx(x, y); if (k > this.vu[i]) this.vu[i] = k; } }
  /** Tout ce qui borde un vide est connu. */
  reperer() { for (let y = 0; y < H; y++) for (let x = 0; x < L; x++) if (this.t[idx(x, y)] === VIDE) for (let v = -1; v <= 1; v++) for (let u = -1; u <= 1; u++) if (this.dans(x + u, y + v)) this.vu[idx(x + u, y + v)] = 1; }
  // ——— Garder d'une visite à l'autre : ce qui était à bord n'est pas remonté, il reste dû ———
  garder() { const b = (A) => Array.from(A).join(','), S = {}; for (const k of GARDE) S[k] = this[k]; S.pepites = this.pepites.filter((p) => !p.livre).map(({ m, i, x, y }) => ({ m, i, x, y })); return JSON.stringify({ v: 7, g: this.graine, reg: this.reg?.garder(), so: this.sorti.join(''), t: b(this.t), q: b(this.q), vu: Array.from(this.vu, (x) => Math.round(x * 9)).join(''), h: Array.from(this.halo, (x) => Math.round(Math.max(0, x) * 9)).join(''), ve: Array.from(this.veine, (x) => Math.round(x * 9)).join(''), S, betes: this.betes.filter((o) => o.pv > 0 && !o.raid).map(({ id, g, x, y, pv, etat, nid, dir, s }) => ({ id, g, x, y, pv, nid, dir, s, etat: etat === 'dort' ? 'dort' : 'veille' })), caisses: this.caisses, creux: this.creux }); }
  static reprendre(s) {
    const o = JSON.parse(s); if (o.v !== 7) return null; const m = new Mine(o.g); m.t.set(o.t.split(',').map(Number)); m.q.set(o.q.split(',').map(Number)); [['vu', 'vu'], ['h', 'halo'], ['ve', 'veine']].forEach(([k, c]) => [...o[k]].forEach((x, i) => { m[c][i] = x / 9; })); m.vtype.fill(10); m.reg = Registre.reprendre(o.reg); m.sorti.set([...o.so].map(Number)); o.S.pepites = (o.S.pepites ?? []).map((p, i) => ({ ...p, vx: 0, vy: 0, t: 1, tire: false, g: (0.13 + i * 0.37) % 1 })); Object.assign(m, o.S);
    m.betes = o.betes.map((b) => ({ ...b, t: b.s * 9, vx: 0, vy: 0, coup: 0 })); m.caisses = o.caisses.map((k) => ({ ...k, pris: k.pris && !m.reg?.caisses[k.k]?.du })); m.creux = o.creux; m.exo.y = m.quai(); if (!m.hs) m.etat = 100 - m.degats; m.regler(); m.salle = new Salle(m); m.change(); m.reperer(); return m;
  }
}
Object.assign(Mine.prototype, SUITE, { lampesPosees() { const e = this.chantier.e; if (this.lpE !== e) { this.lpE = e; this.lp = Object.fromEntries(plan(e).poses.filter((p) => p.g === 'lampe').map((p) => [p.k, p])); } return this.lp; } });
