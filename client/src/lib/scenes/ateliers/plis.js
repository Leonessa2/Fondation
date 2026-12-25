// Maillages compacts : chaque triangle se décrit par l'arête qu'il partage avec un triangle récent, chaque point par son écart à ce que
// cette arête laisse prévoir. Écrit en texte simple : le serveur le compresse trois fois mieux que des octets bruts.
const A = 35, B = 90, NF = 24; // premier caractère, nombre de caractères sûrs, arêtes gardées en mémoire
export const PAS = 2500; // points par unité

const zig = (v) => (v < 0 ? -2 * v - 1 : 2 * v), zag = (v) => (v & 1 ? -(v + 1) / 2 : v / 2);
const lettre = (v) => { const c = A + v; return String.fromCharCode(c >= 92 ? c + 1 : c); }, chiffre = (s, i) => { const c = s.charCodeAt(i); return (c > 92 ? c - 1 : c) - A; };
const ecrire = (v) => { let s = ''; while (v >= B / 2) { s += lettre(B / 2 + (v % (B / 2))); v = Math.floor(v / (B / 2)); } return s + lettre(v); };
const lecteur = (s) => { let i = 0; return () => { let v = 0, k = 1, c; while ((c = chiffre(s, i++)) >= B / 2) { v += (c - B / 2) * k; k *= B / 2; } return v + c * k; }; };

/** Parcourt les triangles dans un ordre où presque chacun touche le précédent. `aretes(i)` : arête numéro i en partant de la plus récente. */
class File { constructor() { this.f = []; } mettre(a, b, c) { this.f.push([b, a, c], [c, b, a], [a, c, b]); if (this.f.length > NF) this.f.splice(0, this.f.length - NF); } arete(i) { return this.f[this.f.length - 1 - i]; } }

/** S : points [[x, y, z], [nx, ny, nz], matière, ombre] ; I : triangles. */
export function plier(S, I) {
  const nt = I.length / 3, par = new Map(), cle = (a, b) => a * 65536 + b; for (let t = 0; t < nt; t++) for (let k = 0; k < 3; k++) { const c = cle(I[t * 3 + k], I[t * 3 + ((k + 1) % 3)]); if (!par.has(c)) par.set(c, []); par.get(c).push(t); }
  const fait = new Uint8Array(nt), num = new Map(), Q = S.map(([p, n, m, e]) => [...p.map((v) => Math.round(v * PAS)), ...n.map((v) => Math.round(v * 31)), m, Math.round(e * 63)]), T = ['', ''], C = Array(8).fill(''), F = new File(), ordre = []; let suite = 0;
  const point = (v, d) => { if (num.has(v)) { T[1] += ecrire(ordre.length - num.get(v)); return; } T[1] += ecrire(0); num.set(v, ordre.length); ordre.push(v); Q[v].forEach((x, k) => { C[k] += ecrire(zig(x - (d ? d[k] : 0))); }); };
  const moyen = (a, b) => Q[a].map((x, k) => (k < 6 ? (x + Q[b][k]) >> 1 : x));
  for (let n = 0; n < nt; n++) {
    let e = -1, t = -1; for (let i = 0; i < F.f.length && t < 0; i++) { const [a, b] = F.arete(i), l = (par.get(cle(a, b)) || []).find((x) => !fait[x]); if (l !== undefined) { t = l; e = i; } }
    if (t < 0) { while (fait[suite]) suite++; t = suite; const [a, b, c] = I.slice(t * 3, t * 3 + 3); T[0] += ecrire(NF); point(a, null); point(b, Q[a]); point(c, moyen(a, b)); F.mettre(a, b, c); }
    else { const [a, b] = F.arete(e), k = [0, 1, 2].find((q) => I[t * 3 + q] === a && I[t * 3 + ((q + 1) % 3)] === b), c = I[t * 3 + ((k + 2) % 3)]; T[0] += ecrire(e); point(c, moyen(a, b)); F.mettre(a, b, c); }
    fait[t] = 1;
  }
  return [nt, ...T, ...C];
}

export function deplier([nt, ts, vs, ...cs]) {
  const T = lecteur(ts), V = lecteur(vs), C = cs.map(lecteur), Q = [], I = [], F = new File(), moyen = (a, b) => Q[a].map((x, k) => (k < 6 ? (x + Q[b][k]) >> 1 : x));
  const point = (d) => { const v = V(); if (v) return Q.length - v; const p = d(); Q.push(C.map((l, k) => zag(l()) + (p ? p[k] : 0))); return Q.length - 1; };
  for (let n = 0; n < nt; n++) { const e = T(); let a, b, c; if (e === NF) { a = point(() => null); b = point(() => Q[a]); c = point(() => moyen(a, b)); } else { [a, b] = F.arete(e); c = point(() => moyen(a, b)); } F.mettre(a, b, c); I.push(a, b, c); }
  return { S: Q.map((q) => [q.slice(0, 3).map((v) => v / PAS), q.slice(3, 6).map((v) => v / 31), q[6], q[7] / 63]), I };
}
