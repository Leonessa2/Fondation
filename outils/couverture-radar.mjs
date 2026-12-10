// La couverture radar des Superviseurs (D326, D844) : le relief de montagne masque leurs ondes.
// Pour chaque case de 1 km de la grille du jeu (480 × 300), écrit quels Superviseurs y voient une flotte au sol et
// une flotte aérienne, dans donnees/radar_<planète>.bin. Le calcul de ligne de vue est celui du banc validé par
// Jonathan (maquettes/atelier-idees/relief-radar/radar.js, fonction champ), repris tel quel.
//
//   node outils/couverture-radar.mjs <planète>
//
// Le relief vient du paquet des Cartes (cartes-jeu/<planète>/relief.png, D1013 : 1 200 × 750, relief borné à 0..1,25
// sur 8 bits, le même que le banc). À refaire si les cartes ou les Superviseurs changent (après outils/carte-planete.mjs).
//
// Format : des suites de cases (de gauche à droite, puis de haut en bas) : nombre de cases (u16), Superviseurs qui
// voient le sol (u32, bit = rang), Superviseurs qui voient les airs (u32) ; petit-boutiste.
import fs from 'fs';

import { lirePngGris } from './png-gris.mjs';

const [planete] = process.argv.slice(2);
if (!planete) throw new Error('usage : node outils/couverture-radar.mjs <planète>');
const TOML = planete === 'teide' ? 'carte.toml' : `carte_${planete}.toml`;

// Les chiffres du banc (radar.js, 08/12) : relief 1 pixel = 4 u, grille 1 case = 10 u.
const RW = 1200, RH = 750, PX = 4, GW = 480, GH = 300, CU = 10;
const R = {
  metresParUnite: 5000, // 1 unité de relief des cartes v3 = 5 000 m
  seuilMontagne: 0.26, // seules les cases de montagne coupent les ondes
  superviseur: { mat: 80, rayon: 600 }, // antenne à 80 m du sol ; rayon 600 u = 60 km
  ombreMax: 150, // une montagne cache sur 15 km derrière elle, pas plus
  cibles: {
    sol: (z) => z + 5,
    air: (z) => Math.max(z + 60, 3000), // une seule hauteur de vol : 3 000 m, plus haut au-dessus des sommets
  },
};

// Le relief (0..255 pour 0..1,25 unité de relief), et les seules montagnes, qui coupent les ondes.
const relief = lirePngGris(new URL(`../../cartes-jeu/${planete}/relief.png`, import.meta.url));
if (relief.largeur !== RW || relief.hauteur !== RH) throw new Error(`relief de ${relief.largeur} × ${relief.hauteur}`);
const Z = new Float32Array(RW * RH), O = new Float32Array(RW * RH);
const k = (1.25 / 255) * R.metresParUnite, seuil = R.seuilMontagne * R.metresParUnite;
for (let i = 0; i < RW * RH; i++) {
  Z[i] = relief.px[i] * k;
  O[i] = Z[i] > seuil ? Z[i] : 0;
}

const mod = (a, n) => ((a % n) + n) % n;
const ip = (x, y) => mod(Math.round(y), RH) * RW + mod(Math.round(x), RW);

// Ce que voit une antenne en (x, y) pour la cible : 1 dans vis (repris de radar.js, sans perche ni forêt).
function champ(x, y, cible, vis) {
  const cx = x / PX, cy = y / PX, r = R.superviseur.rayon / PX, R2 = Math.ceil(r);
  const z0 = Z[ip(cx, cy)] + R.superviseur.mat, h = R.cibles[cible];
  const W = R.ombreMax / PX, qd = new Float64Array(2 * R2 + 4), qs = new Float64Array(2 * R2 + 4);
  vis[ip(cx, cy)] = 1;
  for (let s = -R2; s <= R2; s++)
    for (const [tx, ty] of [[s, -R2], [s, R2], [-R2, s], [R2, s]]) {
      const n = Math.ceil(Math.hypot(tx, ty));
      let t0 = 0, t1 = 0;
      for (let k = 1; k <= n; k++) {
        const fx = (tx * k) / n, fy = (ty * k) / n, d = Math.hypot(fx, fy);
        if (d > R2) break;
        while (t1 > t0 && d - qd[t0] > W) t0++;
        const maxs = t1 > t0 ? qs[t0] : -1e9, i = ip(cx + fx, cy + fy), dm = d * PX * 100;
        if (d <= r && (h(Z[i]) - z0) / dm >= maxs) vis[i] = 1;
        if (O[i] > 0) {
          const sg = (O[i] - z0) / dm;
          while (t1 > t0 && qs[t1 - 1] <= sg) t1--;
          qd[t1] = d;
          qs[t1] = sg;
          t1++;
        }
      }
    }
}

// Les Superviseurs du jeu, dans l'ordre de la carte (leur rang).
const texte = fs.readFileSync(new URL(`../donnees/${TOML}`, import.meta.url), 'utf8');
const bloc = /^superviseurs = \[([\s\S]*?)^\]/m.exec(texte)[1];
const sups = [...bloc.matchAll(/\[([-\d.]+),\s*([-\d.]+)\]/g)].map((m) => [+m[1], +m[2]]);
if (sups.length > 32) throw new Error('plus de 32 Superviseurs : passer à u64');

const sol = new Uint32Array(GW * GH), air = new Uint32Array(GW * GH);
sups.forEach(([x, y], rang) => {
  for (const [cible, masque] of [['sol', sol], ['air', air]]) {
    const vis = new Uint8Array(RW * RH);
    champ(x, y, cible, vis);
    for (let cy = 0; cy < GH; cy++)
      for (let cx = 0; cx < GW; cx++) if (vis[ip((cx * CU + 5) / PX, (cy * CU + 5) / PX)]) masque[cy * GW + cx] |= 1 << rang;
  }
});

const suites = [];
for (let i = 0; i < GW * GH; ) {
  let n = 1;
  while (i + n < GW * GH && n < 65535 && sol[i + n] === sol[i] && air[i + n] === air[i]) n++;
  const s = Buffer.alloc(10);
  s.writeUInt16LE(n, 0);
  s.writeUInt32LE(sol[i] >>> 0, 2);
  s.writeUInt32LE(air[i] >>> 0, 6);
  suites.push(s);
  i += n;
}
const sortie = new URL(`../donnees/radar_${planete}.bin`, import.meta.url);
fs.writeFileSync(sortie, Buffer.concat(suites));
const part = (m) => (m.filter((v) => v).length / m.length) * 100;
console.log(`${planete} : ${sups.length} Superviseurs, ${suites.length} suites (${suites.length * 10} octets) ;`,
  `cases vues au sol ${part(sol).toFixed(1)} %, dans les airs ${part(air).toFixed(1)} %`);
