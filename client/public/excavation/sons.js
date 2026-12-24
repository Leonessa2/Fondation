// Les bruits du jeu : de vrais enregistrements (enregistres.js), un écho de caverne, la distance.
import { ENREGISTRES } from './enregistres.js';
const cl = (v, a, b) => Math.max(a, Math.min(b, v));
/** Ce qui sert d'abord : les pages, puis l'éveil et la descente ; le reste suit. */
const ORDRE = [...new Set(['bip', 'verrou', 'reussite', 'refus', 'allumage', 'porte', 'treuil', 'depose', 'caverne', 'foret', 'mord1', 'roc', 'poussee', ...Object.keys(ENREGISTRES)])];
/** Du base64 aux échantillons : ADPCM IMA, quatre bits par échantillon. */
const PAS = [7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66, 73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449, 494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272, 2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493, 10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767], IDX = [-1, -1, -1, -1, 2, 4, 6, 8];
export function lire(b64) { const s = atob(b64), d = new Float32Array(s.length * 2); let p = 0, i = 0; for (let n = 0; n < d.length; n++) { const o = s.charCodeAt(n >> 1), q = n & 1 ? o >> 4 : o & 15, t = PAS[i], v = (t >> 3) + (q & 4 ? t : 0) + (q & 2 ? t >> 1 : 0) + (q & 1 ? t >> 2 : 0); p = cl(p + (q & 8 ? -v : v), -32768, 32767); i = cl(i + IDX[q & 7], 0, 88); d[n] = p / 32768; } return d; }
/** L'écho d'une galerie : quelques parois proches, puis une traîne sombre. */
function echo(sr, s = 2.1) { const n = Math.floor(sr * s), L = [new Float32Array(n), new Float32Array(n)]; for (const d of L) { let l = 0; for (let i = 0; i < n; i++) { const u = i / n, k = 0.55 - 0.49 * Math.min(1, u * 2.2); l += (Math.random() * 2 - 1 - l) * k; d[i] = l * Math.exp(-u * 6.2) * Math.min(1, i / (sr * 0.018)); } for (let q = 0; q < 7; q++) d[Math.floor(sr * (0.012 + Math.random() * 0.078))] += (0.25 + Math.random() * 0.45) * (q & 1 ? -1 : 1); } return L; }
/** Événement → sons : [nom, force, hauteur, écho, retard]. */
const A = {
  prend: [['gravats', 0.20, 1.25, 0.2], ['verrou', 0.08, 1.7, 0.1]], vend: [['bip', 0.16, 1.2, 0]], verse: [['gravats', 0.22, 0.9, 0.3]], plein: [['refus', 0.30, 1, 0]], refus: [['refus', 0.30, 0.9, 0]], lache: [['gravats', 0.16, 1.2, 0.3]], touche: [['chair', 0.34, 1, 0.25]], impact: [['ricochet', 0.26, 1, 0.4]], vide: [['verrou', 0.20, 2.3, 0.1]],
  galerie: [['eboulement', 0.8, 1, 0.6], ['grogne', 0.45, 0.9, 0.8, 0.5]], sortie: [['cri', 0.42, 0.9, 0.7], ['grogne', 0.34, 1.1, 0.8, 0.3]], sas: [['choc', 0.55, 0.8, 0.5]], entrees: [['alarme', 0.34, 1, 0.1]], benne: [['depose', 0.40, 1, 0.5]], comble: [['eboulement', 0.4, 1.2, 0.5]],
  sonar: [['sonar', 0.42, 1, 0.9]], trouve: [['reussite', 0.34, 1, 0.2]], don: [['reussite', 0.34, 1, 0.2]], crache: [['crache', 0.42, 1, 0.4]], acide: [['acide', 0.30, 1, 0.3]], craque: [['ricochet', 0.5, 0.45, 0.6], ['gravats', 0.45, 0.7, 0.5, 0.16]], ecrase: [['eboulement', 0.8, 1.25, 0.5], ['rocdur', 0.8, 0.8, 0.5]],
  heurt: [['choc', 0.65, 1, 0.35]], gaz: [['vapeur', 0.42, 1, 0.4]], lave: [['lave', 0.75, 1, 0.4], ['vapeur', 0.22, 0.8, 0.4]], fige: [['vapeur', 0.16, 1.3, 0.3]], flambe: [['vapeur', 0.34, 0.72, 0.4], ['lave', 0.22, 1.35, 0.4]], pose: [['verrou', 0.55, 0.85, 0.4], ['choc', 0.30, 1.3, 0.4, 0.1]], eveil: [], pret: [], branche: [['verrou', 0.40, 1.25, 0.2], ['allumage', 0.60, 1, 0.25, 0.05]], debranche: [['vapeur', 0.30, 1.15, 0.35], ['verrou', 0.26, 1.6, 0.2]], avance: [['treuil', 0.30, 1.2, 0.35]], mors: [['verrou', 0.60, 0.72, 0.45]], ouvre: [['porte', 0.65, 1, 0.5], ['vapeur', 0.20, 0.8, 0.4, 0.05]], butee: [['choc', 0.42, 0.62, 0.5]], lache: [['depose', 0.50, 1.15, 0.4], ['verrou', 0.36, 0.95, 0.3]], panne: [['extinction', 0.70, 1, 0.4], ['alarme', 0.24, 0.8, 0.2, 0.5]], rentre: [['bip', 0.20, 0.8, 0]],
  pfpose: [['depose', 0.6, 0.85, 0.5]], pfmonte: [['treuil', 0.34, 1, 0.5]], etage: [['eboulement', 0.5, 0.8, 0.7], ['reussite', 0.40, 0.75, 0.4, 1.2]], recherche: [['reussite', 0.30, 1, 0]], achat: [['bip', 0.18, 1, 0]], monte: [['verrou', 0.24, 1.2, 0]], equipe: [['bip', 0.18, 1, 0]], repare: [['verrou', 0.26, 1, 0]], charge: [['verrou', 0.20, 1.5, 0.2]], entre: [['choc', 0.26, 0.7, 0.5]], sort: [['choc', 0.18, 0.9, 0.5]],
};
export class Sons {
  constructor() { this.muet = false; this.c = null; this.banque = new Map(); this.der = {}; this.pose = 0; }
  reveiller() {
    if (this.c) { if (this.c.state === 'suspended') this.c.resume(); return; } if (navigator.userActivation && !navigator.userActivation.hasBeenActive) return; const K = window.AudioContext || window.webkitAudioContext; if (!K) return; const c = (this.c = new K());
    this.m = c.createGain(); this.m.gain.value = this.muet ? 0 : 0.8; const p = c.createDynamicsCompressor(); p.threshold.value = -16; p.ratio.value = 5; p.attack.value = 0.004; p.release.value = 0.22; this.f = c.createBiquadFilter(); this.f.type = 'lowpass'; this.f.frequency.value = 20000; this.f.Q.value = 0.4; this.m.connect(this.f).connect(p).connect(c.destination);
    this.e = c.createGain(); this.e.gain.value = 0.9; this.tenues = {}; const L = [...ORDRE];
    const suite = () => { const n = L.shift(); if (n) { this.prendre(n); setTimeout(suite, 24); } }; setTimeout(suite, 30);
    setTimeout(() => { const E = echo(c.sampleRate), b = c.createBuffer(2, E[0].length, c.sampleRate), v = c.createConvolver(); E.forEach((d, i) => b.copyToChannel(d, i)); v.buffer = b; this.e.connect(v).connect(this.m); }, 120);
  }
  /** Les variantes d'un son, ramenées à la même force. */
  prendre(n) {
    let B = this.banque.get(n); if (B) return B; const [sr, ...V] = ENREGISTRES[n]; B = V.map((u) => { const d = lire(u), b = this.c.createBuffer(1, d.length, sr); b.copyToChannel(d, 0); let f = 0; const w = Math.floor(sr * 0.12); for (let i = 0; i < d.length; i += w) { let e = 0; for (let k = i; k < Math.min(d.length, i + w); k++) e += d[k] * d[k]; f = Math.max(f, e / w); } b.force = Math.sqrt(f); return b; });
    const moy = B.reduce((a, b) => a + b.force, 0) / B.length; B.g = B.map((b) => cl(moy / b.force, 0.6, 1.6)); this.banque.set(n, B); return B;
  }
  muter() { this.muet = !this.muet; if (this.m) this.m.gain.value = this.muet ? 0 : 0.8; }
  /** Joue un son. v : force, h : hauteur, ec : part d'écho, r : retard, x, y : d'où il vient, en cases, depuis l'oreille. */
  jouer(n, v, h = 1, ec = 0.3, r = 0, x = 0, y = 0) {
    const c = this.c; if (!c || c.state !== 'running') return; const t = c.currentTime + r, d = Math.hypot(x, y), B = this.banque.get(n); if (!B || d > 34 || t - (this.der[n] ?? -1) < 0.035) return; this.der[n] = t; let k = Math.floor(Math.random() * B.length); if (B.length > 1 && k === B.k) k = (k + 1) % B.length; B.k = k;
    const s = c.createBufferSource(), g = c.createGain(), f = c.createBiquadFilter(), p = c.createStereoPanner?.(); s.buffer = B[k]; s.playbackRate.value = h * (0.94 + Math.random() * 0.12); f.type = 'lowpass'; f.frequency.value = 12000 / (1 + d * 0.22); g.gain.value = (v * B.g[k]) / (1 + d * 0.12); s.connect(f).connect(g); let fin = g; if (p) { p.pan.value = cl(x / 14, -0.8, 0.8); g.connect(p); fin = p; } fin.connect(this.m); if (ec) { const q = c.createGain(); q.gain.value = ec * (0.6 + Math.min(1, d * 0.08)); fin.connect(q).connect(this.e); } s.start(t);
  }
  /** Un son qui dure : on n'en change que la force et la hauteur. */
  tenir(n, v, h = 1, vite = 0.08, ec = 0) { const c = this.c; let o = this.tenues[n]; if (!o) { const B = this.banque.get(n); if (v < 0.002 || !B) return; const s = c.createBufferSource(), g = c.createGain(); s.buffer = B[0]; s.loop = true; g.gain.value = 0; s.connect(g).connect(this.m); if (ec) { const q = c.createGain(); q.gain.value = ec; g.connect(q).connect(this.e); } s.start(); o = this.tenues[n] = { s, g }; } o.g.gain.setTargetAtTime(v, c.currentTime, vite); o.s.playbackRate.setTargetAtTime(h, c.currentTime, vite); if (v < 0.002) { o.fin ??= c.currentTime + vite * 8; if (c.currentTime > o.fin) { o.s.stop(); delete this.tenues[n]; } } else o.fin = undefined; }
  /** La foreuse : le moteur s'élance et retombe, la mèche mord. mord : 0 arrêtée, 0,12 sur une roche trop dure, 1 en plein travail ; t : dureté. */
  forer(mord, t = 1) { this.tenir('foret', mord ? 0.17 : 0, mord ? (mord < 0.5 ? 1.3 : 1.08 - t * 0.04) : 0.55, mord ? 0.09 : 0.2, 0.15); this.tenir('mord1', mord * 0.42, 1.06 - t * 0.05, mord ? 0.04 : 0.07, 0.22); }
  evenement(e, m) {
    if (!this.c) return; const t = e.t === 'acte' ? e.n : e.t, o = m?.exo, x = o && e.x !== undefined ? e.x - o.x : 0, y = o && e.y !== undefined ? e.y - o.y : 0, J = (n, v, h, ec, r = 0) => this.jouer(n, v, h, ec, r, x, y);
    if (t === 'heurt' && (e.d ?? 0) > 6) this.sonner();
    if (t === 'perce') { if (e.muet) return; if (e.q >= 1 && e.q <= 5) J('minerai', 0.6, 1, 0.35); else if ((e.m ?? 1) >= 3) J('rocdur', 0.6, 1, 0.35); else J('roc', 0.55, 1, 0.35); }
    else if (t === 'tir') J(e.laser ? 'laser' : 'tir', 0.42, 1, 0.4); else if (t === 'caverne') { J('eboulement', 0.6, 0.9, 0.7); if (e.nb) J(e.gros ? 'grogne' : 'cri', 0.36, 0.9, 0.9, 0.4); } else if (t === 'tue') { J(e.g === 'beh' ? 'grogne' : 'cri', 0.45, e.g === 'beh' ? 0.8 : 1.15, 0.5); J('chair', 0.4, 0.8, 0.3); /* la masse qui touche terre, après le ralenti */ if (e.g === 'beh') { J('choc', 0.8, 0.5, 0.6, 0.98); J('eboulement', 0.5, 0.85, 0.6, 1.0); } } else for (const [n, v, h, ec, r] of A[t] ?? []) J(n, v, h, ec, r);
  }
  /** Un gros coup : les oreilles bourdonnent, le son revient en une seconde. */
  sonner() { const f = this.f?.frequency, t = this.c?.currentTime; if (!f) return; f.cancelScheduledValues(t); f.setValueAtTime(520, t); f.exponentialRampToValueAtTime(20000, t + 1.1); }
  /** La mine vit au loin : des gravats qui roulent, une paroi qui travaille, et la bête endormie la plus proche, du côté où elle est. */
  lointain(m) {
    const c = this.c, o = m.exo; if (c.currentTime < (this.loin ?? 0)) return; const neuf = this.loin === undefined; this.loin = c.currentTime + 4 + Math.random() * 9; if (neuf) return; let b = null, d = 15; for (const q of m.betes) { if (q.pv <= 0 || (q.etat !== 'dort' && q.etat !== 'veille')) continue; const l = Math.hypot(q.x - o.x, q.y - o.y); if (l < d) { d = l; b = q; } }
    if (b && Math.random() < 0.6) return this.jouer(b.g === 'beh' ? 'grogne' : 'cri', b.g === 'beh' ? 0.24 : 0.13, b.g === 'beh' ? 0.62 : 0.55, 1, 0, b.x - o.x, b.y - o.y); const x = (Math.random() < 0.5 ? -1 : 1) * (8 + Math.random() * 12), y = -4 + Math.random() * 10; if (Math.random() < 0.72) { this.jouer('gravats', 0.20, 0.6 + Math.random() * 0.3, 1, 0, x, y); this.jouer('gravats', 0.12, 0.8, 1, 0.4 + Math.random() * 0.5, x, y); } else this.jouer('eboulement', 0.15, 0.55, 1, 0, x * 1.2, y);
  }
  /** L'écho suit la place : sec dans une galerie, long dans une caverne. */
  salle(m) { const o = m.exo, X = Math.floor(o.x), Y = Math.floor(o.y); let n = 0; for (const [u, v] of [[1, 0], [-1, 0], [0, -1], [0, 1], [1, -1], [-1, -1]]) for (let k = 2; k < 10 && !m.plein(X + u * k, Y + v * k); k++) n++; this.e.gain.setTargetAtTime(0.55 + 0.75 * Math.min(1, n / 26), this.c.currentTime, 0.5); }
  /** Ce qui s'entend en continu. Sur les pages, rien : le silence. */
  suivre(m, pose = 0, chute = null) {
    const va = m.mode === 'pilote' ? Math.min(1, Math.abs(m.exo.vx) / 6) : 0; if (pose !== this.pose) { this.pose = pose; if (m.mode === 'pilote') { this.jouer('pas', 0.26 + 0.14 * va, pose & 1 ? 0.96 : 1.05, 0.3); this.jouer('gravats', 0.035 + 0.05 * va, 1.35, 0.2, 0.03); } }
    if (chute && chute[0] !== this.chute) { this.chute = chute[0]; const f = chute[1]; if (m.mode === 'pilote') { this.jouer('pas', 0.3 + 0.3 * f, 0.78, 0.4); this.jouer('choc', 0.45 * f, 0.62, 0.45); this.jouer('gravats', 0.22 * f, 0.9, 0.3, 0.06); } }
    if (!this.c) return; if (m.mode === 'pilote' && this.c.state === 'running') { this.lointain(m); if ((this.tour = (this.tour ?? 0) + 1) % 20 === 0) this.salle(m); } const la = m.mode !== 'repos', jeu = m.mode === 'pilote', e = m.exo, f = jeu ? e.fore[0] : null, v = Math.hypot(e.vx, e.vy);
    this.tenir('caverne', la ? 0.13 : 0, 1, 0.6, 0.25); this.forer(f ? (f.bloque ? 0.12 : 1) : 0, f ? Math.min(4, f.t ?? 1) : 0); /* au sol, le moteur ronronne ; en l'air, les tuyères poussent */ const sol = jeu && [-0.7, 0.7].some((q) => m.plein(Math.floor(e.x + q), Math.floor(e.y + 1.56))); this.tenir('poussee', !jeu || e.base ? 0 : sol ? 0.022 + Math.min(1, v / 6) * 0.03 : 0.07 + Math.min(1, v / 5) * 0.09, sol ? 0.55 + Math.min(1, v / 6) * 0.15 : 0.85 + Math.min(1, v / 6) * 0.35, 0.12, 0.1); this.tenir('gronde', la && (m.laveVif || m.tremble > 0.05) ? 0.45 : 0, 1, 0.25);
  }
}
