// Bourse : le poste d'un trader, dans une salle ronde et usée. Un seul grand écran courbe suit une valeur en bougies, qui avancent pour de vrai ; au mur, sur les ailes et
// sur le bureau défilent les cours des seize matériaux et des huit entreprises du jeu, avec leurs images et leurs symboles. Quand l'or s'envole, les deux ailes se
// resserrent autour du poste ; au sommet l'ordre part : une onde verte court du poste au plafond. Demandes de Preda (« un setup de trader », « un seul écran », « les cours »).
import { Forge, mat, v3 } from './forge.js';
import { cl, doux, etincelles, fumees, mix, ph, souple } from './gestes.js';
import { M as M0, MATIERES } from './matieres.js';
import { coulee } from './embleme.js';

const T = 32, TAU = 2 * Math.PI, D = Math.PI / 180, deux = [-1, 1], AV = -Math.PI / 2; // AV : le fond de la salle, dans les tours
// les graphiques et les laques prennent, pour cette scène seule, la place des aliments de la Cuisine. Motif 28 : voir nuances.js
const PROPRES = { chair0: ['grand', [1, 1, 1, 0.2], [0, 0, 28, 0]], chair1: ['cotes', [1, 1, 1, 0.2], [0, 0, 28, 1]], chair2: ['tuiles', [1, 1, 1, 0.2], [0, 0, 28, 2]], chair3: ['fiche', [1, 1, 1, 0.2], [0, 0, 28, 3]], soupe: ['ruban', [1, 1, 1, 0.2], [0, 0, 28, 4]], verdure: ['dalle', [1, 1, 1, 0.2], [0, 0, 28, 6]], racine: ['voyant', [1, 1, 1, 0.3], [0, 0, 27, 8]], pleurote: ['laque', [0.205, 0.216, 0.230, 0.48], [0.05, 1, 2, 0]], cornue: ['laque2', [0.092, 0.104, 0.122, 0.48], [0.25, 1, 2, 0]], filet: ['cuir', [0.026, 0.028, 0.032, 0.55], [0, 0.8, 2, 0]] };
const M = { ...M0 }, TABLE = { B: MATIERES.B.slice(), P: MATIERES.P.slice() }; for (const [k, [n, b, p]] of Object.entries(PROPRES)) { M[n] = M0[k]; TABLE.B.set(b, M0[k] * 4); TABLE.P.set(p, M0[k] * 4); }

const RM = 5.6, HP = 2.62, CZ = 1.0, RE = 1.35, AE = 0.853, YE = 1.135, HE = 0.90, ECART = 75 * D, SERRE = 64 * D; // le mur, le plafond, l'arc du grand écran (demi-angle, bas, hauteur : les mêmes dans nuances.js, motif 28), les ailes
const SUIVIS = [[0, 9], [6.0, 4], [20.4, 16], [26.4, 1]]; // ce que suit le grand écran : diamants, or, une compagnie, cuivre
const JOINDRE = [5.6, 7.4], ORDRE = 14.4, RENDRE = [20.4, 22.4]; // les cours avancent de 48 bougies par cycle ; la flambée va de la onzième à la vingt et unième

// les huit entreprises cotées : couleur et symbole de leur enseigne (client/src/lib/enseignes.ts, D1788)
const COTEES = [['#5fe0a0', 'M12 2c4 3 5 8 4 13H8C7 10 8 5 12 2z M8 15l-3 4h4 M16 15l3 4h-4 M10.4 9a1.6 1.6 0 1 0 3.2 0a1.6 1.6 0 1 0-3.2 0'], ['#c9a0ff', 'M3 4h18l-7 8v6l-4 2v-8z M16.4 17.5a2.6 2.6 0 1 0 5.2 0a2.6 2.6 0 1 0-5.2 0'], ['#dfe6ee', 'M4 12a4 4 0 1 0 8 0a4 4 0 1 0-8 0 M12 12h9 M18 12v3 M21 12v2'], ['#ffb547', 'M12 1.8a10.2 10.2 0 1 0 0 20.4a10.2 10.2 0 1 0 0-20.4 M13 5.5l-5.4 7.6h4.2l-.6 5.4 5.2-7.4h-4z'], ['#ff4d5e', 'M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z M8 11l4-3 4 3 M8 15l4-3 4 3'], ['#43d1ff', 'M12 2v4 M8 6h8l-1 6H9z M9 12l-2 10h10l-2-10 M5 22h14 M5 3a7 7 0 0 0 0 6 M19 3a7 7 0 0 1 0 6'], ['#ff5f9e', 'M3 9l9-5 9 5v11H3z M12 9.5s3.4 3.6 3.4 5.9a3.4 3.4 0 0 1-6.8 0c0-2.3 3.4-5.9 3.4-5.9z'], ['#ffe14a', 'M9 2h6v5H9z M8 7h8l-2 6h-4z M10 13l2 9 2-9 M2 17h5 M17 17h5']];
let IMAGES = null;

function sol() { // une résine usée par les pas : taches, rayures, traces de roulettes, éclats
  const t = () => { const c = document.createElement('canvas'); c.width = c.height = 2048; return c; }, C = t(), P = t(), c = C.getContext('2d'), q = P.getContext('2d'), K = 2048 / 14;
  let g = 7; const H = () => (g = (g * 16807) % 2147483647) / 2147483647; c.fillStyle = 'rgb(84,87,91)'; c.fillRect(0, 0, 2048, 2048); q.fillStyle = 'rgb(52,128,0)'; q.fillRect(0, 0, 2048, 2048);
  for (const [r, l, s] of [[2.55, 0.10, 'rgb(26,29,34)'], [4.75, 0.16, 'rgb(26,29,34)'], [3.65, 0.012, 'rgb(80,86,94)']]) { c.strokeStyle = s; c.lineWidth = l * K; c.beginPath(); c.arc(1024, 1024, r * K, 0, 7); c.stroke(); }
  c.strokeStyle = 'rgb(26,29,34)'; c.lineWidth = 0.05 * K; for (let i = 0; i < 24; i++) { const a = (i / 24) * TAU; c.beginPath(); c.moveTo(1024 + 2.55 * K * Math.cos(a), 1024 + 2.55 * K * Math.sin(a)); c.lineTo(1024 + 4.75 * K * Math.cos(a), 1024 + 4.75 * K * Math.sin(a)); c.stroke(); }
  for (let i = 0; i < 260; i++) { const x = H() * 2048, y = H() * 2048, l = 20 + H() * 130, d = c.createRadialGradient(x, y, 0, x, y, l), n = H() < 0.7 ? '18,16,14' : H() < 0.5 ? '92,58,34' : '118,116,112', o = 0.10 + 0.26 * H(); d.addColorStop(0, `rgba(${n},${o})`); d.addColorStop(0.6, `rgba(${n},${o * 0.6})`); d.addColorStop(1, `rgba(${n},0)`); c.fillStyle = d; c.fillRect(x - l, y - l, 2 * l, 2 * l); if (i % 3 === 0) { q.fillStyle = 'rgba(150,128,0,0.20)'; q.beginPath(); q.arc(x, y, l * 0.6, 0, 7); q.fill(); } }
  for (let i = 0; i < 420; i++) { const x = H() * 2048, y = H() * 2048, a = H() * 7, l = 10 + H() * 90; c.strokeStyle = H() < 0.6 ? 'rgba(14,13,12,0.45)' : 'rgba(150,152,154,0.35)'; c.lineWidth = 0.8 + H() * 1.8; c.beginPath(); c.moveTo(x, y); c.lineTo(x + l * Math.cos(a), y + l * Math.sin(a)); c.stroke(); }
  for (let i = 0; i < 9; i++) { c.strokeStyle = 'rgba(12,11,10,0.34)'; c.lineWidth = 5; c.beginPath(); c.arc(1024 + (H() - 0.5) * 120, 1024 + K + (H() - 0.5) * 120, (0.7 + H() * 1.4) * K, H() * 7, H() * 7 + 1.4); c.stroke(); } // les roulettes du siège
  for (let i = 0; i < 150; i++) { const x = H() * 2048, y = H() * 2048; c.fillStyle = H() < 0.6 ? 'rgb(30,27,25)' : 'rgb(70,44,28)'; c.beginPath(); for (let k = 0; k < 7; k++) { const a = (k / 7) * TAU, l = 3 + H() * 10; c.lineTo(x + l * Math.cos(a), y + l * Math.sin(a)); } c.fill(); }
  // les images des écrans, dans deux coins que la salle ronde ne montre jamais : les matériaux à gauche ; à droite les entreprises, puis les chiffres (voir nuances.js, motif 28)
  c.fillStyle = 'rgb(18,28,46)'; c.fillRect(0, 0, 400, 400); if (IMAGES) c.drawImage(IMAGES, 0, 0); c.fillStyle = '#000'; c.fillRect(1620, 0, 428, 430);
  COTEES.forEach(([co, tr], i) => { const x = 1648 + (i % 4) * 100, y = Math.floor(i / 4) * 100; c.fillStyle = 'rgb(20,30,50)'; c.beginPath(); c.roundRect(x + 3, y + 3, 94, 94, 14); c.fill(); c.save(); c.translate(x + 14, y + 14); c.scale(3, 3); c.strokeStyle = co; c.lineWidth = 2.1; c.lineCap = c.lineJoin = 'round'; c.stroke(new Path2D(tr)); c.restore(); });
  c.fillStyle = '#fff'; c.textAlign = 'center'; c.textBaseline = 'alphabetic'; [...'0123456789,.+-%'].forEach((ch, i) => { c.font = `700 ${ch === '%' ? 52 : 84}px "Segoe UI", Roboto, Arial, sans-serif`; c.fillText(ch, 1673 + (i % 8) * 50, (ch === '%' ? 274 : 280) + Math.floor(i / 8) * 100, 48); });
  return { couleur: C, props: P, rect: [-7, -7, 14, 14] };
}

export function bourse() {
  const F = new Forge(), G = new Forge(), noms = {}; let np = 1; const N = (n) => (noms[n] ??= np++); F.sur(0);
  const UN = (H) => H.carre([0, 0, 0], [1, 0, 0], [0, 1, 0]), ECR = []; // un écran : le carré de -1 à 1 ; ECR : [nom, repère, force, valeur, décalage]
  const ecran = (n, m, P, l, h, f, va, dec = 0) => { UN(G.sur(N(n)).en(m)); ECR.push([n, mat.mul(P, mat.ech(l, h, 1)), f, va, dec]); };
  const arc = (r0, r1, h0, h1, m, o = {}) => F.en(m).tour([0, 0, 0], [[r0, h1], [r0, h0], [r1, h0], [r1, h1], [r0, h1]], { seg: 96, ch: 0.02, de: AV - 1.9, a: 3.8, ...o });
  const AU = (a, r = RM, y = 0) => mat.mul(mat.pos(Math.sin(a) * r, y, -Math.cos(a) * r), mat.ry(-a)); // au mur, tourné vers la salle

  // ── la salle : sol, soubassement, mur, voussure, plafond et son anneau de lumière
  F.en(M.sol).carre([0, 0, 0], [7, 0, 0], [0, 0, -7]);
  arc(RM, RM + 0.2, 0, HP, M.laque2, { ch: 0 }); arc(RM - 0.10, RM + 0.1, 0, 0.10, M.cuir); arc(RM - 0.075, RM, 0.125, 0.140, M.neon, { ch: 0 });
  F.en(M.laque).tour([0, 0, 0], [[RM - 0.62, HP + 0.05], [RM - 0.60, HP - 0.03], [RM - 0.36, HP - 0.07], [RM - 0.16, HP - 0.18], [RM - 0.08, HP - 0.32], [RM + 0.1, HP - 0.32]], { seg: 96, ch: 0.02, de: AV - 1.9, a: 3.8 });
  const R0 = 2.75, R1 = 3.45; arc(R1, RM - 0.3, HP, HP + 0.1, M.laque, { ch: 0 }); arc(0.02, R0, HP - 0.10, HP + 0.1, M.laque, { ch: 0.03, de: 0, a: TAU }); arc(R1 - 0.02, R1 + 0.10, HP - 0.05, HP + 0.05, M.laque2, { de: 0, a: TAU });
  F.en(M.cuir).tour([0, 0, 0], [[R0, HP + 0.10], [R1, HP + 0.10]].reverse(), { seg: 96, ch: 0, de: 0, a: TAU });
  const NA = 40; for (let i = 0; i < NA; i++) { const a = ((i + 0.5) / NA) * TAU; if (Math.cos(a) < -0.5) continue; G.sur(N('an' + i)).en(M.voyant).tour([0, 0, 0], [[R1 - 0.03, HP + 0.03], [R0 + 0.03, HP + 0.03]], { seg: 3, ch: 0, de: AV + a - (TAU / NA) * 0.44, a: (TAU / NA) * 0.88 }); }

  // ── le mur : baies de pupitres et panneaux de lumière en alternance
  const baie = (a0, k) => { for (let i = 0; i < 4; i++) { const a = a0 + (i - 1.5) * 0.155, P = AU(a, RM - 0.02), n = 'm' + k + i;
      F.dans(P, () => { F.en(M.cuir).boite([0, 1.90, 0.01], [0.435, 0.27, 0.05], 0.02); F.en(M.laque).boite([0, 2.21, 0.06], [0.45, 0.045, 0.10], 0.03).boite([0, 1.60, 0.06], [0.45, 0.045, 0.10], 0.03); F.en(M.neon).pave([0, 1.548, 0.10], [0.40, 0.006, 0.02], 0.003);
        F.en(M.cuir).boite([0, 1.22, 0.02], [0.44, 0.32, 0.06], 0.02); for (const s of deux) F.en(M.laque2).boite([s * 0.425, 1.20, 0.13], [0.026, 0.33, 0.14], 0.02);
        F.en(M.danger).pave([0, 0.10, 0.366], [0.43, 0.045, 0.004], 0.002); F.en(M.usine); for (const u of deux) for (const y of [0.18, 0.66]) F.cyl([u * 0.39, y, 0.362], 0.014, 0.008, { axe: 'z' }); F.en(M.laque).boite([0, 0.80, 0.30], [0.46, 0.045, 0.34], 0.03).boite([0, 0.42, 0.18], [0.45, 0.36, 0.18], 0.06); F.en(M.neon).pave([0, 0.742, 0.60], [0.42, 0.006, 0.014], 0.003); });
      ecran(n + 'h', M.ruban, mat.mul(P, mat.pos(0, 1.90, 0.064)), 0.425, 0.235, 1.0, k ? 16 : 0, i); const V = (k ? [[M.tuiles, 16, 4.173], [M.fiche, 19, 1.73], [M.cotes, 16, 4.173], [M.fiche, 21, 1.73]] : [[M.fiche, 13, 1.73], [M.cotes, 0, 4.173], [M.fiche, 5, 1.73], [M.tuiles, 8, 4.173]])[i]; ecran(n + 'b', V[0], mat.mul(P, mat.mul(mat.pos(0, 1.155, 0.104), mat.rx(-0.10))), 0.385, 0.222, 1.0, V[1], V[2]);
      ecran(n + 't', M.cotes, mat.mul(P, mat.mul(mat.pos(0, 0.850, 0.36), mat.rx(-Math.PI / 2))), 0.36, 0.17, 0.55, k ? 16 + 2 * i : 4 * i, 2.212); } };
  const croix = (a0, k) => F.dans(AU(a0, RM - 0.04), () => { // le grand X de l'image : quatre fenêtres de lumière dans une coque épaisse
    F.en(M.laque).boite([0, 1.32, 0], [0.86, 1.14, 0.10], 0.08); const vit = (p) => { const e = p.map(([x, y]) => [x * 1.07, y * 1.07]); return e; };
    for (const s of deux) { F.dans([s * 0.52, 1.32, 0.10], () => { const p = [[-0.24, -0.20], [0.20, -0.72], [0.24, -0.68], [0.24, 0.68], [0.20, 0.72], [-0.24, 0.20]].map(([x, y]) => [x * s, y]); if (s < 0) p.reverse(); F.en(M.neon).profil(p.map(([x, y]) => [x * 1.12, y * 1.06]), 0.006, 0.004); F.en(M.cuir).profil(p, 0.016, 0.008); F.en(M.laque2); for (let i = -5; i <= 5; i++) { const l = Math.abs(i) < 2 ? 0.215 : 0.215 - 0.030 * (Math.abs(i) - 1); F.pave([s * (0.225 - l), i * 0.115, 0.020], [l, 0.016, 0.006], 0.003); } });
      F.dans([0, 1.32 + s * 0.80, 0.10], () => { const p = [[-0.26, 0.17], [-0.05, -0.17], [0.05, -0.17], [0.26, 0.17]].map(([x, y]) => [x, y * s]); if (s < 0) p.reverse(); F.en(M.neon).profil(p.map(([x, y]) => [x * 1.10, y * 1.12]), 0.006, 0.004); F.en(M.cuir).profil(p, 0.016, 0.008); }); } });
  croix(-0.60, 0); croix(0.60, 1); baie(-1.10, 0); baie(1.10, 2); croix(-1.62, 2); croix(1.62, 3);
  // les dalles de lumière du sol
  for (let i = 0; i < 12; i++) { const a = (i / 24) * TAU - 1.44; G.sur(N('da' + i)).en(M.dalle).tour([0, 0, 0], [[4.55, 0.004], [2.75, 0.004]], { seg: 6, ch: 0, de: AV + a - 0.098, a: 0.196 }); }

  // ── le poste : un bureau en arc autour du siège
  const POSTE = mat.pos(0, 0, CZ), ab = (r0, r1, h0, h1, m, o = {}) => F.dans(POSTE, () => arc(r0, r1, h0, h1, m, { de: AV - 1.75, a: 3.5, seg: 72, ...o }));
  ab(0.86, 1.62, 0.735, 0.775, M.laque, { ch: 0.012 }); ab(0.850, 0.862, 0.744, 0.766, M.neon, { ch: 0 }); ab(1.18, 1.52, 0.10, 0.735, M.laque2, { ch: 0.05 }); ab(1.22, 1.56, 0, 0.10, M.cuir); ab(1.168, 1.182, 0.16, 0.235, M.ambre, { ch: 0.003 }); ab(1.172, 1.182, 0.40, 0.412, M.neon, { ch: 0 }); ab(0.93, 1.16, 0.774, 0.780, M.cuir, { de: AV - 1.1, a: 2.2 });
  // le rail en arc, sur quatre pieds pris dans le bureau
  ab(1.535, 1.60, 1.30, 1.37, M.laque2, { de: AV - 1.485, a: 2.97 }); ab(1.535, 1.60, 1.78, 1.85, M.laque2, { de: AV - 1.485, a: 2.97 }); ab(1.528, 1.536, 1.325, 1.345, M.poli, { ch: 0, de: AV - 1.47, a: 2.94 }); ab(1.528, 1.536, 1.805, 1.825, M.poli, { ch: 0, de: AV - 1.47, a: 2.94 });
  const EN = (a, r, y = 0) => mat.mul(POSTE, AU(a, r, y)); for (const s of deux) F.dans(mat.mul(EN(s * 1.50, 1.60), mat.ry(s * 1.15)), () => { F.en(M.laque).boite([0, 1.42, -0.02], [0.125, 0.66, 0.035], 0.03); F.en(M.usine).boite([0, 0.785, -0.02], [0.16, 0.012, 0.06], 0.008); F.en(M.neon); for (const u of deux) F.pave([u * 0.105, 1.42, 0.0155], [0.004, 0.58, 0.003], 0.002); if (s > 0) coulee(F, [0, 1.88, 0.017], 0.135, M.laque2); });
  for (const a of [-0.60, 0.60]) F.dans(EN(a, 1.585), () => { F.en(M.laque).boite([0, 1.31, -0.04], [0.05, 0.56, 0.03], 0.02); F.en(M.usine).boite([0, 0.79, -0.04], [0.09, 0.015, 0.06], 0.008); });

  // le grand écran : une dalle courbe d'un seul tenant dans sa coque, tenue au rail par trois bras
  const cadre = (H, l, h) => { H.en(M.cuir).boite([0, 0, -0.018], [l + 0.008, h + 0.008, 0.016], 0.008); H.en(M.laque).boite([0, 0, -0.045], [l - 0.03, h - 0.03, 0.014], 0.012); H.en(M.poli).boite([0, 0, -0.075], [0.05, 0.05, 0.02], 0.01); };
  const CH = (a) => EN(a, RE), arE = (e) => ({ de: AV - AE - e, a: 2 * (AE + e) });
  ab(RE + 0.002, RE + 0.030, YE - 0.012, YE + HE + 0.012, M.cuir, { ch: 0.006, ...arE(0.010) }); ab(RE + 0.026, RE + 0.062, YE + 0.05, YE + HE - 0.05, M.laque, { ch: 0.012, ...arE(-0.03) }); ab(RE - 0.014, RE + 0.034, YE - 0.030, YE - 0.010, M.laque2, { ch: 0.006, ...arE(0.012) }); ab(RE - 0.014, RE + 0.034, YE + HE + 0.010, YE + HE + 0.030, M.laque2, { ch: 0.006, ...arE(0.012) });
  for (const s of deux) F.dans(CH(s * (AE + 0.012)), () => F.en(M.usine).boite([0, YE + HE / 2, -0.008], [0.012, HE / 2 + 0.034, 0.026], 0.006));
  for (const a of [-0.60, 0, 0.60]) F.dans(EN(a, 1.475), () => { F.en(M.usine); for (const y of [1.335, 1.815]) F.boite([0, y, 0], [0.085, 0.040, 0.066], 0.010); F.en(M.poli); for (const y of [1.335, 1.815]) for (const s of deux) F.cyl([s * 0.055, y + 0.044, 0], 0.012, 0.005, { seg: 8 }); });
  G.sur(N('ge')).en(M.grand).tour([0, 0, 0], [[RE, YE + HE], [RE, YE]], { seg: 64, ch: 0, ...arE(0) });
  { const H = G.sur(N('gl')).en(M.voyant); for (const y of [YE - 0.020, YE + HE + 0.020]) H.tour([0, 0, 0], [[RE - 0.0155, y + 0.004], [RE - 0.0155, y - 0.004]], { seg: 64, ch: 0, ...arE(-0.01) }); }
  // les deux ailes : écrans hauts, sur leurs chariots aussi
  for (const s of deux) { const g = 'w' + (s > 0 ? 1 : 0), H = G.sur(N(g)); H.en(M.laque2).boite([0, 1.60, -0.115], [0.035, 0.36, 0.020], 0.012); H.en(M.usine); for (const y of [1.335, 1.815]) H.boite([0, y, -0.155], [0.075, 0.045, 0.022], 0.010); H.dans([0, 1.55, 0], () => cadre(H, 0.25, 0.40)); UN(G.sur(N(g + 'e')).en(M.cotes)); }
  // sur le bureau : clavier, pavé d'ordres, tablettes, tasse
  F.dans(EN(0, 1.03, 0.780), () => { F.en(M.laque2).boite([0, 0.010, 0], [0.24, 0.010, 0.080], 0.006); F.en(M.cuir); for (let j = 0; j < 4; j++) for (let i = 0; i < 14; i++) F.pave([-0.215 + i * 0.033, 0.024, -0.055 + j * 0.036], [0.0135, 0.005, 0.0145], 0.003); });
  { const H = G.sur(N('to')).en(M.voyant); H.dans(EN(0, 1.03, 0.780), () => { for (let j = 0; j < 4; j++) for (let i = 0; i < 14; i++) if ((i * 7 + j * 5) % 3) H.carre([-0.215 + i * 0.033, 0.0295, -0.055 + j * 0.036], [0.006, 0, 0], [0, 0, -0.003]); }); }
  F.dans(EN(0.42, 1.03, 0.780), () => { F.en(M.laque2).boite([0, 0.014, 0], [0.10, 0.014, 0.085], 0.008); F.en(M.usine).bague([0, 0.034, 0], 0.058, 0.046, 0.008); }); G.sur(N('bt')).en(M.voyant).cyl([0, 0, 0], 0.043, 0.012, { seg: 36 });
  for (const [i, a] of [[0, -0.42], [1, 0.82], [2, -0.86]]) { const P = mat.mul(EN(a, 1.04, 0.80), mat.rx(-1.25)); F.dans(P, () => F.en(M.cuir).boite([0, 0, -0.010], [0.125, 0.085, 0.009], 0.006)); ecran('ta' + i, [M.cotes, M.fiche, M.tuiles][i], P, 0.115, 0.075, 0.9, [6, 20, 16][i], [3.153, 1.53, 4.153][i]); }
  F.dans(EN(-1.15, 1.02, 0.775), () => { F.en(M.laque).tour([0, 0, 0], [[0.030, 0.095], [0.028, 0.012], [0, 0.012], [0, 0], [0.032, 0], [0.036, 0.095], [0.030, 0.095]].reverse(), { seg: 28, ch: 0.002 }); F.en(M.laque).tuyau([[0.034, 0.075, 0], [0.062, 0.070, 0], [0.060, 0.030, 0], [0.033, 0.025, 0]], 0.006); F.en(M.noir).cyl([0, 0.080, 0], 0.029, 0.002); });
  // le siège : une coque blanche, un baquet de cuir
  F.dans(mat.mul(mat.pos(-0.62, 0, CZ + 0.42), mat.ry(Math.PI + 0.55)), () => { F.en(M.usine).cyl([0, 0.02, 0], 0.27, 0.018, { seg: 48 }); F.en(M.poli).cyl([0, 0.22, 0], 0.035, 0.19); F.en(M.laque).boite([0, 0.43, 0], [0.26, 0.035, 0.25], 0.03); F.en(M.cuir).boite([0, 0.485, 0.02], [0.225, 0.035, 0.225], 0.03);
    F.dans([0, 0.50, -0.25], [-0.16, 0, 0], () => { const P = (k, e = 0) => [[-0.13, 0], [0.13, 0], [0.23, 0.14], [0.215, 0.40], [0.135, 0.56], [0.115, 0.72], [-0.115, 0.72], [-0.135, 0.56], [-0.215, 0.40], [-0.23, 0.14]].map(([x, y]) => [x * k, (y - 0.36) * k + 0.36 + e]); F.dans([0, 0, -0.03], () => F.en(M.laque).profil(P(1), 0.026, 0.020)); F.dans([0, 0, 0.015], () => F.en(M.cuir).profil(P(0.86), 0.026, 0.020)); F.dans([0, 0, -0.058], () => F.en(M.cuir).profil(P(0.52, -0.06), 0.006, 0.004)); F.en(M.neon).pave([0, 0.63, -0.0575], [0.075, 0.004, 0.003], 0.002); });
    for (const s of deux) { F.en(M.laque).boite([s * 0.275, 0.55, -0.02], [0.022, 0.13, 0.06], 0.018).boite([s * 0.275, 0.685, 0.06], [0.040, 0.018, 0.17], 0.016); } });
  if (np > 1020) throw new Error('trop de pièces : ' + np);

  // ── la vie
  const VERT = [0.10, 1.0, 0.42], BLEU = [0.60, 0.84, 1], BLANC = [0.80, 0.92, 1], lerp3 = (a, b, u) => a.map((x, i) => mix(x, b[i], u)), I = mat.pos(0, 0, 0);
  const cle = { dir: v3.nrm([0.30, 0.86, 0.42]), col: [1.5, 1.62, 1.78] }, teinte = [0.12, 0.145, 0.175], flaques = new Float32Array([0, -2.5, 6, 1.0, 0, 1.0, 4, 1.0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0.55, 0, 0, 0]);
  function pose(t, E) {
    const osc = (n, d = 0) => Math.sin((TAU * n * t) / T + d), sc = (t * 48) / T;
    const j = souple(ph(t, ...JOINDRE)) * (1 - souple(ph(t, ...RENDRE))), q = t - ORDRE, tir = q < 0 ? 0 : Math.exp(-q * 1.1), onde = (d) => { const x = q - d * 0.16; return x < 0 ? 0 : Math.exp(-x * 1.5); }; // l'ordre : une onde qui s'éloigne du poste
    const [, actif] = SUIVIS.reduce((p, x) => (t >= x[0] ? x : p)), noir = 1 - Math.max(...[...SUIVIS.map((x) => x[0]), T].map((x) => Math.exp(-(((t - x) / 0.13) ** 2)))); // un battement noir quand la valeur suivie change
    E.met(N('ge'), POSTE, [1.55 * noir * (1 + 0.45 * onde(0)), actif, sc, 0]).met(N('gl'), POSTE, [1.6 + 5 * onde(0), ...lerp3(BLEU, VERT, cl(1.4 * onde(0) + 0.5 * j))]);
    for (const s of deux) { const g = 'w' + (s > 0 ? 1 : 0), P = CH(s * mix(ECART, SERRE, j)); E.met(N(g), P).met(N(g + 'e'), mat.mul(P, mat.mul(mat.pos(0, 1.55, 0.0005), mat.ech(0.25, 0.40, 1))), [1.45 * (1 + 0.5 * onde(0.2)), s > 0 ? 16 : 0, sc, 8.0625]); }
    for (const [n, P, f, va, dec] of ECR) { const d = v3.len(v3.sub(mat.pt(P, [0, 0, 0]), [0, 1.2, CZ])); E.met(N(n), P, [f * (1.25 + 0.05 * osc(7 + (va % 5), va)) * (1 + 0.9 * onde(d)), va, sc, dec]); }
    for (let i = 0; i < NA; i++) if (noms['an' + i]) { const o = onde(2.6 + 1.6 * Math.abs(Math.sin(((i + 0.5) / NA) * Math.PI))); E.met(N('an' + i), I, [(i === 23 ? 0.25 : 2.1) + 1.2 * o, ...lerp3(BLANC, VERT, cl(1.1 * o))]); }
    for (let i = 0; i < 12; i++) E.met(N('da' + i), I, [(i === 3 ? 0.03 : [0.42, 0.30, 0.46, 0, 0.36, 0.44, 0.26, 0.40, 0.45, 0.32, 0.20, 0.42][i] + 0.45 * onde(2.5) + 0.03 * osc(3, i)) * (i === 10 ? 1 - 0.8 * Math.exp(-(((t - 9.2) / 0.06) ** 2)) - 0.7 * Math.exp(-(((t - 9.5) / 0.05) ** 2)) - 0.6 * Math.exp(-(((t - 25.3) / 0.08) ** 2)) : 1), 0, 0, 0]);
    const att = souple(ph(t, 11.0, 12.5)) * (q < 0 ? 0.55 + 0.45 * Math.sin((t - 11) * 7) : 0), enf = 0.007 * (Math.exp(-((q / 0.09) ** 2))); E.met(N('bt'), mat.mul(EN(0.42, 1.03, 0.780), mat.pos(0, 0.036 - enf, 0)), [1.0 + 3 * att + 7 * tir, ...lerp3(BLEU, VERT, Math.max(cl(2 * att), cl(2 * tir)))]);
    E.met(N('to'), I, [0.9 + 0.3 * osc(19) + 2 * tir, ...lerp3(BLEU, VERT, tir)]);
    // la lumière : l'anneau du plafond, les écrans, le mur
    const cl3 = lerp3(BLANC, VERT, 0.65 * onde(2.5)); E.lampe([0, 2.6, -2.9], 6.5, cl3, 14, 0); E.lampe([-3.4, 2.5, -0.6], 6, cl3, 12, 0); E.lampe([3.4, 2.5, -0.6], 6, cl3, 12, 0); E.lampe([0.2, 2.7, 2.6], 5, BLANC, 6, 0);
    E.lampe([0, 1.35, CZ - 0.75], 2.2, lerp3([0.45, 0.75, 1], VERT, cl(0.35 * j + tir)), 0.9 + 2.2 * tir, 0); E.lampe([-3.6, 1.5, -2.7], 3.4, [0.40, 0.70, 1], 2.4, 0); E.lampe([3.6, 1.5, -2.7], 3.4, [0.40, 0.70, 1], 2.4, 0);
  }
  return { T, noms, matieres: TABLE, dedans: true, vue: [0.05, -0.06], recul: 5, cible: [0.40, 1.14, 0], ech: 0.0056, fixe: F.fini(), mobile: G.fini(), sol: sol(), neon: [2.1, -900, 0], cle, froid: [0.40, 0.46, 0.54], brume: [0, 0.001], voile: 0.012, hautReflet: 3.2, boite: [-6, 6, 3.2, -6, 4], penombre: 0.10, rayonAO: 0.22, teinte, expo: 1.0, flaques, etincelles: etincelles(T, [], () => 0), fumees: fumees(T, []), pose };
}
/** Les images des matériaux, à charger avant la scène ; sans elles, les écrans gardent leurs prix et leurs tracés. */
export async function tableaux() { try { const i = new Image(); i.src = new URL('./decor-bourse.webp', import.meta.url).href; await i.decode(); IMAGES = i; } catch { IMAGES = null; } return bourse; }
