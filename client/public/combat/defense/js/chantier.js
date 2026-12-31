// Le chantier : la colonie se creuse et s'arme jour après jour. Des Robx creusent les tuiles prévues, les autres tirent du fer à l'Excavation ; le Constructeur d'un Worker monte les pièges avec ce fer.
import { PIECES, PIEGES, alias, enGen, gen, la, ou, piege, retire, sorte } from './terrain.js'; import { BUNKER } from './troupes.js';
/** Combien de Robx tiennent sur une même tuile : à plusieurs, elle est prête d'autant plus vite. */
export const EQUIPE = 4;
/** Les Robx de la base, ce que chacun fait en un jour (une demi-tuile creusée, ou tant de kilos de fer), les heures du Constructeur, les munitions du jour, et combien de tuiles on peut prévoir d'avance. */
export const ROBX = 12, TUILE_J = .5, FER_J = 20, HEURES = 24, MUN_J = 20, PREVU = 60, FILE = 6;
/** Monter un piège sur place : les journées de Robx selon la génération, et combien s'y mettent ensemble. */
export const POSE = [0, 2, 2, 4], MONTEURS = 2;
/** Ce que coûte un piège : le fer, les heures de Constructeur, et ses composants, tous déjà dans le jeu. */
export const PRIX = {
  goudron: [20, 2, 'une plaque, du carburant'], pics: [40, 4, '2 plaques, 6 barres'], feu: [50, 5, '2 plaques, du carburant, un circuit'], gel: [40, 4, '2 plaques, un refroidisseur'], acide: [40, 4, '2 plaques, un panneau composite'], catapulte: [50, 5, '2 plaques, un moteur électrique, 2 engrenages'],
  machoires: [40, 4, '2 plaques, 2 engrenages, 4 fixations'], baril: [30, 3, '2 demi-disques, du carburant'], leurre: [20, 2, 'une plaque, 4 barres'], barricade: [60, 3, '3 poutres, 3 plaques'], belier: [50, 5, '2 plaques, un moteur électrique, une poutre'], broyeur: [90, 9, '4 disques, 2 moteurs électriques, une poutre'],
  cloture: [130, 13, '2 câbles, une cellule d’énergie, 4 barres'], dards: [50, 5, '2 plaques, 12 barres, un capteur'], spores: [60, 6, '2 plaques, un capteur, un faisceau électrique'], pilon: [60, 6, '2 poutres, 3 plaques, un moteur électrique'], fleau: [90, 9, '2 poutres, une demi-tonne de lest, un moteur électrique'], laser: [110, 11, '2 poutres, un calculateur, une cellule d’énergie'],
};
/** Monter un piège d'une génération : le Constructeur prend celui de la génération d'avant, et y ajoute du fer et des heures. */
alias(PRIX, ([fer, h, L], g) => [Math.round(fer * (g > 2 ? 2.5 : 1.5) / 10) * 10, Math.round(h * (g > 2 ? 2.5 : 1.5)), 'le même en Gen ' + 'I'.repeat(g - 1)]); const dessous = (k) => (gen(k) > 1 ? enGen(k, gen(k) - 1) : '');
/** Tout le fer qu'un piège a coûté, générations comprises. */
export const valeur = (k) => { let s = 0; for (let g = gen(k); g > 0; g--) s += PRIX[enGen(k, g)][0]; return s; }, faisable = (C, k) => C.fer >= PRIX[k][0] && C.file.length < FILE && (!dessous(k) || C.pi[dessous(k)] > 0);
/** Ce qui est prêt au départ. */
export const NEUF = () => ({ robx: 4, fer: 240, prevu: [], fait: 0, monte: [], file: [], pi: { goudron: 2, pics: 3, baril: 1, barricade: 1, belier: 2, feu: 1 } });
export const reste = (C) => PREVU - C.prevu.reduce((s, p) => s + p.L.length, 0), aCreuser = (C) => PREVU - reste(C), prets = (C) => Object.values(C.pi).reduce((a, b) => a + b, 0);
export const copieC = (C) => ({ ...C, prevu: [...C.prevu], monte: C.monte.map((m) => ({ ...m })), file: C.file.map((f) => ({ ...f })), pi: { ...C.pi } });
/** Qui monte quoi aujourd'hui : [piège en cours, combien de Robx]. Les monteurs sont pris à l'Excavation : creuser ne s'arrête pas. */
export const monteurs = (C, n = ROBX - C.robx) => (C.part ? C.monte.map((m, i) => [m, C.part.monteurs[i] || 0]) : C.monte.map((m) => { const k = Math.min(MONTEURS, n, POSE[gen(m.k)] - m.f); n -= k; return [m, k]; })).filter((q) => q[1] > 0);
/** Donne un piège à monter en c. Celui d'avant reste en service jusqu'au bout. Rend ce qui revient tout de suite à la réserve. */
export function pose(T, C, k, c, s = 0) { const l = ou(T, k, c, s), v = la(T, c, l), i = C.monte.findIndex((m) => m.c === c && m.l === l), e = i >= 0 ? C.monte.splice(i, 1)[0] : null; if (e) C.pi[v] = (C.pi[v] || 0) + 1; piege(T, k, c, s); C.pi[k]--; C.monte.push({ c, l, k, f: 0, de: e ? e.de : v }); return e ? v : ''; }
/** Démonte ce qui est en l dans la tuile c ; si l'on montait mieux, l'ancien reste. */
export function ote(T, C, c, l) { const k = retire(T, c, l), i = C.monte.findIndex((m) => m.c === c && m.l === l), e = i >= 0 ? C.monte.splice(i, 1)[0] : null; C.pi[k] = (C.pi[k] || 0) + 1; if (e?.de) met(T, e); return k; }
const met = (T, m) => { const q = T.d[m.c]; q[m.l] = m.de ? sorte(m.de) : ''; q['n' + m.l] = m.de ? gen(m.de) : 0; T.neuf(); };
/** Ce qui ne sera pas monté dans j jours, avec les Robx d'aujourd'hui. */
export function encours(C, j = 0) { const D = { robx: C.robx, monte: C.monte.map((m) => ({ ...m, m })) }; for (; j > 0 && D.monte.length; j--) { for (const [m, k] of monteurs(D)) m.f += k; D.monte = D.monte.filter((m) => m.f < POSE[gen(m.k)]); } return D.monte.map((q) => q.m); }
/** Le terrain tel qu'il se battra dans j jours : un piège qu'on monte encore n'y est pas, ou bien c'est l'ancien. */
export function pret(T, C, j = 0) { const L = encours(C, j).filter((m) => la(T, m.c, m.l) === m.k); if (!L.length) return T; const t = T.copie(); for (const m of L) met(t, m); return t; }
/** Dans combien de jours tout ce qui est prévu sera creusé. */
export const delai = (C) => (C.robx ? Math.ceil((aCreuser(C) - C.fait) / (C.robx * TUILE_J)) : Infinity);
/** Le terrain tel qu'il sera, une fois tout creusé. Une pièce qui n'a plus sa place sort du plan. */
export function projet(T, C) { const t = T.copie(), L = []; for (const p of C.prevu) if (t.peut(p.L, p.c)) { t.pose(p.L, p.c); L.push(p); } if (L.length !== C.prevu.length) { for (const p of C.prevu) if (!L.includes(p) && p.L[0].o === 'bunker') C.fer += BUNKER.fer; /* un bunker qui n'a plus sa place rend son fer */ C.prevu = L; } return t; }
/** Demande un piège au Constructeur : le fer part tout de suite. */
export function commande(C, k) { const [fer, h] = PRIX[k], d = dessous(k); if (!faisable(C, k)) return 0; C.fer -= fer; if (d) C.pi[d]--; C.file.push({ k, h }); return 1; }
export function decommande(C, i) { const f = C.file[i]; if (!f || f.h < PRIX[f.k][1]) return 0; C.file.splice(i, 1); C.fer += PRIX[f.k][0]; if (dessous(f.k)) C.pi[dessous(f.k)] = (C.pi[dessous(f.k)] || 0) + 1; return 1; }
/** Un jour passe. Rend les pièces creusées, dans l'ordre, et les pièges montés. */
export function jour(T, C, bras = 0) {
  const creuse = [], montes = [], poses = []; const libre = Math.max(0, C.robx - bras); let pris = 0; for (const [m, k] of monteurs(C)) { m.f += k; pris += k; if (m.f >= POSE[gen(m.k)]) poses.push(m); } C.monte = C.monte.filter((m) => !poses.includes(m)); for (const m of poses) if (m.de) C.pi[m.de] = (C.pi[m.de] || 0) + 1;
  let main = Math.min(libre, EQUIPE * Math.ceil(aCreuser(C) - C.fait)); C.fait += main * TUILE_J;
  while (C.prevu.length && C.fait >= C.prevu[0].L.length) { const p = C.prevu.shift(); if (!T.peut(p.L, p.c)) continue; const q = T.couvre(p.L, p.c).map((x) => x[0]); T.pose(p.L, p.c); for (const k of T.rendus) C.pi[k] = (C.pi[k] || 0) + 1; C.fait -= p.L.length; creuse.push(q); }
  // un flanc percé emporte ce qu'on y montait
  C.monte = C.monte.filter((m) => { if (la(T, m.c, m.l) === m.k) return true; if (m.de) C.pi[m.de] = (C.pi[m.de] || 0) + 1; return false; });
  // plus rien à creuser : les Robx de trop finissent la journée à l'Excavation
  if (!C.prevu.length) { main -= C.fait / TUILE_J; C.fait = 0; } C.fer += Math.round(Math.max(0, ROBX - main - bras - pris) * FER_J);
  let h = HEURES; while (h > 0 && C.file.length) { const f = C.file[0], n = Math.min(h, f.h); f.h -= n; h -= n; if (f.h > 0) break; C.file.shift(); C.pi[f.k] = (C.pi[f.k] || 0) + 1; montes.push(f.k); } return { creuse, montes, poses };
}
