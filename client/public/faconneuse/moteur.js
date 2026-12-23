// Moteur des deux mini-jeux d'ingénierie (atelier d'idées, v2 du 14/12/2026).
// Façonneuse : usine à tapis ; les pièces sont faites de cases et d’étages sur un plateau qui suit leur moule (v18).
// Assembleuse : bras à vérin sur rail, programmés sur une ligne de temps ; les outils travaillent seuls.
// Pur calcul, sans dessin : marche dans le navigateur (window.Moteur) et sous Node (require).
(function (racine) {
  'use strict';
  const DX = [1, 0, -1, 0], DY = [0, 1, 0, -1]; // 0 = est, 1 = sud, 2 = ouest, 3 = nord
  const cle = (x, y) => x + ',' + y;
  const xy = k => k.split(',').map(Number);

  // ───────────────────────── FAÇONNEUSE ─────────────────────────
  // v16 (D382) : les règles de shapez2 (gravité, émail, tenons, coupe, empilage, peinture et mélange des bains), avec les noms
  // et le dessin de Fondation. v17 (D384–D385) : plateau rectangulaire, lingot à deux étages, pièces de l'Assembleuse.
  // v18 (14/12, D386–D388, Preda) :
  // - les formes de shapez2 (rond, carré, étoile, moulin) sont des MOULES de la Fonderie, à côté du lingot ;
  // - chaque moule donne 16 cubes de métal (8 cases par étage, 2 étages) : la perte se compte toujours sur 16 ;
  // - le plateau suit la forme de départ : rectangle pour le lingot (4 colonnes × 2 rangées), sinon rond, carré, étoile ou
  //   moulin, coupé en 8 secteurs de 45° (depuis le nord, dans le sens horaire) ;
  // - peu de machines, beaucoup de réglages : Coupeuse, Tourneuse, Empileuse, Peintre (Gen. 1 et Gen. 2), plus les tapis,
  //   l'Aiguilleur, les bains (Pompe, Tuyau, Mélangeur) et la Poubelle.
  // Code d'une pièce : les étages du bas vers le haut, séparés par « : » ; chaque case en deux lettres (forme, teinte),
  // « -- » = vide. Lingot : rangée nord « / » rangée sud (4 cases chacune). Rond : les 8 secteurs à la suite.
  // La perte (D381) : chaque cube de métal qui ne finit pas dans une pièce livrée est perdu (débris).
  // Chiffres PROVISOIRES (questions Q-ING) : temps en cycles, puissance en MW.
  // v21 (D391) : le plateau du lingot fait 8 colonnes × 4 rangées (32 cases) ; un rond garde 8 secteurs.
  const NQ = 8, COUCHES_MAX = 4, NC = 8, NR = 4, NQR = NC * NR;
  const colQ = i => i % NC, rangQ = i => Math.floor(i / NC), idxQ = (c, r) => r * NC + c;
  const TOUT = [...Array(NQ).keys()], TOUTR = [...Array(NQR).keys()];
  const GEO = {
    rect: { N: NQR, TOUT: TOUTR, EST: TOUTR.filter(i => colQ(i) >= NC / 2), NORD: TOUTR.filter(i => rangQ(i) < NR / 2),
      VOISINS: TOUTR.map(i => [[1, 0], [-1, 0], [0, 1], [0, -1]].map(([dc, dr]) => [colQ(i) + dc, rangQ(i) + dr]).filter(([c, r]) => c >= 0 && c < NC && r >= 0 && r < NR).map(([c, r]) => idxQ(c, r))) },
    rond: { N: NQ, TOUT, EST: [0, 1, 2, 3], NORD: [6, 7, 0, 1], VOISINS: TOUT.map(i => [(i + 1) % NQ, (i + NQ - 1) % NQ]) },
  };
  const FORMES = { R: { nom: 'carré' }, C: { nom: 'rond' }, S: { nom: 'étoile' }, W: { nom: 'moulin' }, P: { nom: 'tenon' }, c: { nom: 'émail' } };
  const TEINTES = { u: 'brut', r: 'rouge', g: 'vert', b: 'bleu', c: 'cyan', m: 'magenta', y: 'jaune', w: 'blanc', k: 'noir' };
  // Table des mélanges (deux bains interchangeables) : lignes = bain 1, colonnes = bain 2, dans l'ordre r g b c m y w k u.
  const ORDRE_T = 'rgbcmywku', TABLE_T = ['rymwrrrrr', 'ygcgwgggg', 'mcbbbwbbb', 'wgbcwwccc', 'rwbwmwmmm', 'rgwwwyyyy', 'rgbcmykuw', 'rgbcmyukk', 'rgbcmywku'];
  const melange = (a, b) => (TABLE_T[ORDRE_T.indexOf(a)] || '')[ORDRE_T.indexOf(b)] || null;
  const BAINS_BASE = ['r', 'g', 'b']; // ce que donnent les pompes ; le reste se mélange

  // ── Les moules de la Fonderie : tous donnent 16 cubes (D387).
  const MOULES = {
    lingot: { nom: 'Lingot', g: 'rect', t: 'R', dims: '4 × 2 × 2', role: 'le moule de base : un rectangle de 4 × 2 cubes sur deux étages, au milieu d’un plateau de 8 × 4' },
    disque: { nom: 'Disque', g: 'rond', t: 'C', dims: '8 secteurs × 2', role: 'un disque de 8 secteurs sur deux étages' },
    carre:  { nom: 'Carré', g: 'rond', t: 'R', dims: '8 secteurs × 2', role: 'un carré de 8 secteurs (coins pleins) sur deux étages' },
    etoile: { nom: 'Étoile', g: 'rond', t: 'S', dims: '8 branches × 2', role: 'une étoile de 8 branches sur deux étages' },
    moulin: { nom: 'Moulin', g: 'rond', t: 'W', dims: '8 pales × 2', role: 'un moulin de 8 pales sur deux étages' },
  };
  const couche = (t, c = 'u', ids = TOUT) => TOUT.map(i => ids.includes(i) ? (t === 'P' ? { t, c: '-' } : { t, c }) : null);
  for (const id in MOULES) MOULES[id].f = id === 'lingot' ? null : [couche(MOULES[id].t), couche(MOULES[id].t)];
  const formeMoule = plan => MOULES[(plan.entree && plan.entree.moule) || 'lingot'] || MOULES.lingot;
  const geoDe = o => (MOULES[o.pl] || MOULES.lingot).g;

  // ── Pièces
  const vide = (g = 'rect') => Array(GEO[g].N).fill(null);
  const copie = f => f.map(l => l.map(p => p ? { ...p } : null));
  const geoCode = code => code.includes('/') ? 'rect' : 'rond';
  function lire(code) { return code.split(':').map(e => { const l = e.replace(/\//g, ''), r = []; for (let i = 0; i < l.length / 2; i++) { const t = l[i * 2], c = l[i * 2 + 1]; r.push(!t || t === '-' ? null : { t, c: t === 'P' ? '-' : c }); } return r; }); }
  const ecrire1 = p => p ? p.t + (p.t === 'P' ? '-' : p.c) : '--';
  const ecrire = (f, g = 'rect') => f.map(l => g === 'rect' ? [...Array(NR).keys()].map(r => l.slice(r * NC, r * NC + NC).map(ecrire1).join('')).join('/') : l.map(ecrire1).join('')).join(':');
  const estMetal = p => !!p && p.t !== 'P' && p.t !== 'c';
  const nbMetal = f => f.reduce((a, l) => a + l.filter(estMetal).length, 0);
  const nbParts = f => f.reduce((a, l) => a + l.filter(Boolean).length, 0);
  const relie = (a, b) => !!a && !!b && a.t !== 'P' && b.t !== 'P'; // liés côte à côte (un tenon ne lie rien)
  // L'émail se brise : tout l'émail qui le touche (côte à côte ou dessus-dessous) part avec lui.
  function briser(L, depart, bilan, V) {
    const pile = depart.slice();
    while (pile.length) {
      const [z, i] = pile.pop(), p = L[z] && L[z][i];
      if (!p || p.t !== 'c') continue;
      L[z][i] = null; bilan.brises++;
      for (const j of V[i]) pile.push([z, j]); pile.push([z + 1, i], [z - 1, i]);
    }
  }
  function soutiens(L, V) {
    const s = L.map(l => l.map(() => false));
    for (let ch = true; ch;) {
      ch = false;
      for (let z = 0; z < L.length; z++) for (let i = 0; i < L[z].length; i++) {
        const p = L[z][i]; if (!p || s[z][i]) continue;
        let ok = z === 0 || (!!L[z - 1][i] && s[z - 1][i]);
        if (!ok) for (const j of V[i]) if (s[z][j] && relie(p, L[z][j])) ok = true;
        if (!ok && p.t === 'c' && z + 1 < L.length && L[z + 1][i] && L[z + 1][i].t === 'c' && s[z + 1][i]) ok = true;
        if (ok) { s[z][i] = true; ch = true; }
      }
    }
    return s;
  }
  function groupes(L, z, garde, V) {
    const vu = new Set(), G = [];
    for (let i = 0; i < L[z].length; i++) {
      if (!L[z][i] || vu.has(i) || !garde(i)) continue;
      const g = [], pile = [i]; vu.add(i);
      while (pile.length) { const a = pile.pop(); g.push(a); for (const b of V[a]) if (!vu.has(b) && L[z][b] && garde(b) && relie(L[z][a], L[z][b])) { vu.add(b); pile.push(b); } }
      G.push(g);
    }
    return G;
  }
  // Gravité : étage par étage depuis le bas, chaque groupe sans appui tombe jusqu'à reposer sur une case ;
  // l'émail d'un groupe qui tombe se brise.
  function gravite(L, bilan, g = 'rect') {
    const V = GEO[g].VOISINS;
    for (let tour = 0; tour < 60; tour++) {
      const s = soutiens(L, V); let z0 = -1;
      for (let z = 0; z < L.length && z0 < 0; z++) for (let i = 0; i < L[z].length; i++) if (L[z][i] && !s[z][i]) { z0 = z; break; }
      if (z0 < 0) break;
      const gs = groupes(L, z0, i => !s[z0][i], V);
      let brise = false;
      for (const gr of gs) for (const i of gr) if (L[z0][i] && L[z0][i].t === 'c') { briser(L, [[z0, i]], bilan, V); brise = true; }
      if (brise) continue;
      for (const gr of gs) {
        const parts = gr.map(i => [i, L[z0][i]]); gr.forEach(i => { L[z0][i] = null; });
        let z = z0; while (z > 0 && gr.every(i => !L[z - 1][i])) z--;
        parts.forEach(([i, p]) => { L[z][i] = p; });
      }
    }
    while (L.length && L[L.length - 1].every(p => !p)) L.pop();
    return L;
  }
  // Couper entre deux moitiés (A et le reste) brise tout bloc d'émail à cheval sur la coupe.
  function fendre(f, bilan, A, g) {
    const L = copie(f), vu = new Set(), V = GEO[g].VOISINS;
    for (let z = 0; z < L.length; z++) for (let i = 0; i < L[z].length; i++) {
      if (!L[z][i] || L[z][i].t !== 'c' || vu.has(z + ',' + i)) continue;
      const comp = [], pile = [[z, i]];
      while (pile.length) { const [a, b] = pile.pop(), k = a + ',' + b; if (vu.has(k) || !L[a] || !L[a][b] || L[a][b].t !== 'c') continue; vu.add(k); comp.push([a, b]); for (const j of V[b]) pile.push([a, j]); pile.push([a + 1, b], [a - 1, b]); }
      if (comp.some(([, b]) => A.includes(b)) && comp.some(([, b]) => !A.includes(b))) briser(L, comp, bilan, V);
    }
    return L;
  }
  const moitie = (L, garde) => L.map(l => l.map((p, i) => garde.includes(i) ? p : null));
  // Tourner de n huitièmes de tour (sens horaire). Un rond tourne secteur par secteur ; un rectangle ne fait qu'un demi-tour (n = 4).
  function tourner(f, n, g = 'rect') {
    n = ((n % NQ) + NQ) % NQ;
    if (g === 'rond') return f.map(l => { const r = vide('rond'); l.forEach((p, i) => { r[(i + n) % NQ] = p; }); return r; });
    if (n !== 4) return copie(f);
    return f.map(l => { const r = vide(); l.forEach((p, i) => { r[idxQ(NC - 1 - colQ(i), NR - 1 - rangQ(i))] = p; }); return r; });
  }
  const decaler = (f, dc, dr = 0) => f.map(l => { const r = vide(); l.forEach((p, i) => { const c = colQ(i) + dc, q = rangQ(i) + dr; if (p && c >= 0 && c < NC && q >= 0 && q < NR) r[idxQ(c, q)] = p; }); return r; });
  function boite(f) { let c0 = NC, c1 = -1, r0 = NR, r1 = -1; f.forEach(l => l.forEach((p, i) => { if (!p) return; c0 = Math.min(c0, colQ(i)); c1 = Math.max(c1, colQ(i)); r0 = Math.min(r0, rangQ(i)); r1 = Math.max(r1, rangQ(i)); })); return c1 < 0 ? { c0: 0, r0: 0, a: 0, b: 0, c: 0 } : { c0, r0, a: c1 - c0 + 1, b: r1 - r0 + 1, c: f.length }; }
  const normale = f => { const B = boite(f); return decaler(f, -B.c0, -B.r0); };
  // Forme de référence : un rectangle ramené dans son coin nord-ouest, un rond dans sa rotation la plus petite (D384, D386).
  const canon = (f, g) => g === 'rect' ? ecrire(normale(f), 'rect') : TOUT.map(n => ecrire(tourner(f, n, 'rond'), 'rond')).sort()[0];
  const memeForme = (o, cmd) => geoDe(o) === cmd.g && canon(o.f, cmd.g) === cmd.code;
  // Centrer (Tourneuse Gen. 2, lingot) : la pièce glisse au milieu du plateau.
  const centrer = f => { const B = boite(f); if (!B.a) return f; return decaler(f, Math.floor((NC - B.a) / 2) - B.c0, Math.floor((NR - B.b) / 2) - B.r0); };
  // Presse (D391) : l'étage du haut s'écrase dans celui du dessous ; chaque cube va dans la case libre la plus proche,
  // dans la même colonne (axe 'largeur', vers le nord ou le sud) ou la même rangée ('longueur', vers l'ouest ou l'est),
  // en s'écartant du milieu. Un cube qui ne trouve pas de place sort du plateau (débris).
  function presser(f, axe) {
    const L = copie(f); if (L.length < 2) return L;
    const haut = L.pop(), bas = L[L.length - 1], large = axe !== 'longueur', mil = large ? (NR - 1) / 2 : (NC - 1) / 2;
    const pos = i => large ? rangQ(i) : colQ(i), autre = i => large ? colQ(i) : rangQ(i), id = (a, p) => large ? idxQ(a, p) : idxQ(p, a), lim = large ? NR : NC;
    const ordre = haut.map((p, i) => [i, p]).filter(([, p]) => p).sort((a, b) => Math.abs(pos(b[0]) - mil) - Math.abs(pos(a[0]) - mil));
    for (const [i, p] of ordre) {
      const p0 = pos(i), sens = p0 <= mil ? -1 : 1;
      for (let d = 0; d < lim * 2; d++) {
        const cands = d === 0 ? [p0] : [p0 + sens * d, p0 - sens * d];
        const ok = cands.find(q => q >= 0 && q < lim && !bas[id(autre(i), q)]);
        if (ok != null) { bas[id(autre(i), ok)] = p; break; }
      }
    }
    return L;
  }
  // Marier (D391) : la pièce venue du côté se pose contre celle venue de l'arrière, bout à bout (à l'est) ou côte à côte (au sud),
  // étage par étage ; ce qui dépasse du plateau part en débris. Le tout est recentré.
  function marier(f1, f2, axe) {
    const A = normale(f1), BA = boite(A), B2 = normale(f2), n = Math.max(A.length, B2.length), L = [];
    for (let z = 0; z < n; z++) {
      const l = A[z] ? A[z].slice() : vide('rect');
      (B2[z] || []).forEach((p, i) => { if (!p) return; const c = colQ(i) + (axe === 'large' ? 0 : BA.a), r = rangQ(i) + (axe === 'large' ? BA.b : 0); if (c < NC && r < NR && !l[idxQ(c, r)]) l[idxQ(c, r)] = p; });
      L.push(l);
    }
    return centrer(L);
  }
  const bloc = (cols, rangs, etages, t = 'R', c = 'u') => Array.from({ length: etages }, () => { const l = vide(); for (const r of rangs) for (const q of cols) l[idxQ(q, r)] = { t, c }; return l; });
  MOULES.lingot.f = bloc([2, 3, 4, 5], [1, 2], 2);
  function plafond(L, bilan, g) {
    while (L.length > COUCHES_MAX) {
      const haut = L.pop();
      haut.forEach((p, i) => { if (!p) return; if (estMetal(p)) bilan.jete += 1; else if (p.t === 'c') { bilan.brises++; if (L[L.length - 1][i] && L[L.length - 1][i].t === 'c') briser(L, [[L.length - 1, i]], bilan, GEO[g].VOISINS); } });
    }
    return L;
  }
  const BILAN0 = () => ({ jete: 0, brises: 0 });

  // ── Les machines (D388) : peu de machines, chacune à plusieurs réglages. Gen. 1 perd ce qu'elle coupe ; Gen. 2 garde tout.
  const R_AIG2 = { alterne: { nom: 'Une sur deux', court: '1 / 2', role: 'une pièce sur deux tout droit, l’autre sur le côté' }, trier: { nom: 'Trier', court: 'TRI', tri: true, role: 'la pièce attendue à la sortie passe tout droit, le reste part sur le côté (pour une boucle)' } };
  const R_COUPE1 = { est: { nom: 'Garder l’est', court: 'GARDE EST', A: 'EST', role: 'coupe entre ouest et est, garde l’est ; l’ouest part en débris' }, nord: { nom: 'Garder le nord', court: 'GARDE NORD', A: 'NORD', role: 'coupe entre nord et sud, garde le nord ; le sud part en débris' } };
  const R_COUPE2 = { oe: { nom: 'Ouest | est', court: 'OUEST | EST', A: 'EST', role: 'coupe entre ouest et est : l’est sort tout droit, l’ouest par la seconde case' }, ns: { nom: 'Nord | sud', court: 'NORD | SUD', A: 'NORD', role: 'coupe entre nord et sud : le nord sort tout droit, le sud par la seconde case' }, echange: { nom: 'Échanger l’ouest', court: 'ÉCHANGE', echange: true, role: 'prend une pièce par case et échange leurs moitiés ouest' } };
  const R_TOURNE1 = { quart: { nom: '¼ de tour', court: '↻ 90°', n: 2, rond: true, role: 'une pièce ronde tourne d’un quart de tour dans le sens horaire' }, demi: { nom: 'Demi-tour', court: '180°', n: 4, role: 'la pièce fait un demi-tour : l’ouest passe à l’est, le nord au sud' } };
  const R_TOURNE2 = { ...R_TOURNE1, anti: { nom: '¼ de tour anti-horaire', court: '↺ 90°', n: 6, rond: true, role: 'une pièce ronde tourne d’un quart de tour dans l’autre sens' }, huit: { nom: '⅛ de tour', court: '↻ 45°', n: 1, rond: true, role: 'une pièce ronde tourne d’un secteur' }, centre: { nom: 'Centrer', court: '→ MILIEU ←', centre: true, role: 'une pièce du lingot tout entière d’un côté glisse d’une colonne vers le milieu' } };
  const R_EMPILE1 = { depiler: { nom: 'Dépiler', court: 'DÉPILE', depile: true, role: 'l’étage du bas sort devant, le reste sur le côté choisi' }, empiler: { nom: 'Empiler', court: 'EMPILE', deux: true, role: 'garde la première pièce, puis pose la suivante (identique) dessus ; ce qui ne repose sur rien tombe' }, marier: { nom: 'Marier bout à bout', court: 'MARIE ↔', deux: true, marier: 'long', role: 'garde la première pièce, puis pose la suivante (identique) à son bout, à l’est : deux lingots font 8 × 2 × 2' } };
  const R_EMPILE2 = { ...R_EMPILE1, marier_l: { nom: 'Marier côte à côte', court: 'MARIE ↕', deux: true, marier: 'large', role: 'garde la première pièce, puis pose la suivante (identique) contre elle, au sud' }, tenons: { nom: 'Tenons', court: 'TENONS', tenons: true, role: 'glisse un tenon sous chaque case du bas : la pièce monte d’un étage' } };
  // Formeuse (D389) : une matrice = une forme ; n cubes pressés, pris par le haut ; la pièce prend le plateau de la matrice.
  // Formeuse (D389, D394) : une matrice = une empreinte. Elle presse d'abord les cubes qui tombent dans l'empreinte, puis les
  // plus hauts. La pièce garde la forme de ses cubes : des cubes ronds font un engrenage rond, des cubes carrés un engrenage carré.
  const MATRICES = { disque: { n: 8, pl: 'disque', cmd: 'disque' }, plaque: { n: 32, pl: 'lingot', cmd: 'plaque' }, barre: { n: 4, pl: 'lingot', cmd: 'barre' }, vis: { n: 1, pl: 'lingot', cmd: 'vis' }, engrenage: { n: 12, pl: 'disque', cmd: 'engrenage' }, croisillon: { n: 8, pl: 'etoile', cmd: 'croisillon' }, helice: { n: 8, pl: 'moulin', cmd: 'helice' } };
  const QUOI_M = { disque: ['Matrice Disque', 'DISQUE', '8 cubes en disque'], plaque: ['Matrice Plaque', 'PLAQUE', '32 cubes en plaque (8 × 4 × 1)'], barre: ['Matrice Barre', 'BARRE', '4 cubes en barre (ou en fil)'], vis: ['Matrice Vis', 'VIS', '1 cube en vis, sur son tenon'], engrenage: ['Matrice Engrenage', 'ENGRENAGE', '12 cubes en engrenage (un disque et 4 dents)'], croisillon: ['Matrice Croisillon', 'CROISILLON', '8 cubes en croisillon (4 branches sur deux étages)'], helice: ['Matrice Hélice', 'HÉLICE', '8 cubes en hélice'] };
  const R_FORME = (ids, reste) => Object.fromEntries(ids.map(id => [id, { nom: QUOI_M[id][0], court: QUOI_M[id][1], matrice: id, role: 'met en forme ' + QUOI_M[id][2] + ', depuis une pièce aux mêmes dimensions ; ce qui dépasse ' + (reste ? 'sort par le rejet' : 'part au rejet (en débris si le rejet ne donne sur rien)') + '. La pièce garde la forme de ses cubes' }]));
  const R_FORME1 = R_FORME(['disque', 'plaque', 'barre', 'vis'], false), R_FORME2 = R_FORME(['disque', 'plaque', 'barre', 'vis', 'engrenage', 'croisillon', 'helice'], true);
  const R_PRESSE = { largeur: { nom: 'Étaler en largeur', court: 'EN LARGEUR', axe: 'largeur', role: 'l’étage du haut s’écrase dans celui du dessous, en s’étalant vers le nord et le sud' }, longueur: { nom: 'Étaler en longueur', court: 'EN LONGUEUR', axe: 'longueur', role: 'l’étage du haut s’écrase dans celui du dessous, en s’étalant vers l’ouest et l’est' } };
  const R_PEINT1 = { dessus: { nom: 'Le dessus', court: 'DESSUS', role: 'teint l’étage du dessus avec le bain qui arrive par un côté' } };
  const R_PEINT2 = { ...R_PEINT1, tout: { nom: 'Tout', court: 'TOUT', tout: true, role: 'teint tous les étages' }, email: { nom: 'Émailler', court: 'ÉMAIL', email: true, role: 'remplit d’émail, de la couleur du bain, chaque vide et chaque tenon jusqu’à l’étage du dessus' } };
  const R_POMPE = { r: { nom: 'Bain rouge', court: 'Rouge', t: 'r', role: 'pompe un bain rouge' }, g: { nom: 'Bain vert', court: 'Vert', t: 'g', role: 'pompe un bain vert' }, b: { nom: 'Bain bleu', court: 'Bleu', t: 'b', role: 'pompe un bain bleu' } };
  // deux : prend deux pièces. cote : un côté choisi (Aiguilleur, Empileuse). bain : se nourrit d'un bain par un côté.
  const F_OUTILS = {
    tapis:       { nom: 'Tapis', fam: 'tapis', gen: 1, mw: .1, cout: 1, t: 0, e: 0, larg: 1, role: 'Avance d’une case par cycle. Prend par l’arrière et par les côtés.' },
    tapis2:      { nom: 'Tapis rapide', fam: 'tapis', gen: 2, mw: .25, cout: 3, t: 0, e: 0, larg: 1, tapis: true, vite: 2, role: 'Avance de deux cases par cycle : pour les longs retours de boucle.' },
    pont:        { nom: 'Pont', fam: 'tapis', gen: 2, mw: .2, cout: 8, t: 0, e: 0, larg: 1, tapis: true, role: 'Deux voies qui se croisent : une pièce traverse tout droit, sans se mêler à l’autre flux.' },
    aiguilleur:  { nom: 'Aiguilleur', fam: 'aiguilleur', gen: 1, mw: .3, cout: 6, t: 0, e: 0, larg: 1, tapis: true, cote: true, role: 'Envoie une pièce sur deux tout droit, l’autre sur le côté choisi (si une voie est prise, il prend l’autre).' },
    aiguilleur2: { nom: 'Aiguilleur', fam: 'aiguilleur', gen: 2, mw: .4, cout: 10, t: 0, e: 0, larg: 1, tapis: true, cote: true, role: 'Comme la Gen. 1, ou il trie : la pièce attendue passe tout droit, le reste part sur le côté.', reglages: R_AIG2 },
    coupeuse:    { nom: 'Coupeuse', fam: 'coupeuse', gen: 1, mw: .8, cout: 8, t: 2, e: 1, larg: 1, rejet: true, role: 'Coupe la pièce en deux et garde une moitié : simple et rapide, mais l’autre moitié part en débris.', reglages: R_COUPE1 },
    coupeuse2:   { nom: 'Coupeuse', fam: 'coupeuse', gen: 2, mw: 1.2, cout: 16, t: 3, e: 1, larg: 2, role: 'Coupe la pièce en deux et garde les deux moitiés, ou échange les moitiés ouest de deux pièces.', reglages: R_COUPE2 },
    formeuse:    { nom: 'Formeuse', fam: 'formeuse', gen: 1, mw: 1.5, cout: 15, t: 2, e: 1, larg: 1, rejet: true, role: 'Met en forme une pièce aux dimensions exactes de sa matrice : la forme sort devant, ce qui dépasse part au rejet.', reglages: R_FORME1 },
    formeuse2:   { nom: 'Formeuse', fam: 'formeuse', gen: 2, mw: 2, cout: 26, t: 2, e: 1, larg: 1, rejet: true, cote: true, reste: true, role: 'Plus de matrices ; ce qui dépasse sort toujours par le rejet, sur le côté choisi : rien de perdu.', reglages: R_FORME2 },
    presse:      { nom: 'Presse', fam: 'presse', gen: 1, mw: 1.8, cout: 16, t: 3, e: 2, larg: 1, rejet: true, role: 'Écrase l’étage du haut dans celui du dessous : les cubes s’étalent dans la largeur ou dans la longueur. Pièces du lingot seulement.', reglages: R_PRESSE },
    tourneuse:   { nom: 'Tourneuse', fam: 'tourneuse', gen: 1, mw: .5, cout: 6, t: 1, e: 0, larg: 1, rejet: true, role: 'Fait tourner la pièce sur son plateau. Un rond tourne d’un quart ; un rectangle ne fait qu’un demi-tour.', reglages: R_TOURNE1 },
    tourneuse2:  { nom: 'Tourneuse', fam: 'tourneuse', gen: 2, mw: .7, cout: 12, t: 1, e: 0, larg: 1, rejet: true, role: 'Tourne dans les deux sens, d’un huitième ou d’un quart, ou recentre une pièce du lingot.', reglages: R_TOURNE2 },
    empileuse:   { nom: 'Empileuse', fam: 'empileuse', gen: 1, mw: 1.2, cout: 12, t: 3, e: 1, larg: 1, rejet: true, cote: true, role: 'Dépile (le bas devant, le reste sur le côté), empile ou marie bout à bout. Pour empiler ou marier, elle garde la première pièce jusqu’à recevoir la même, par l’arrière. 4 étages au plus.', reglages: R_EMPILE1 },
    empileuse2:  { nom: 'Empileuse', fam: 'empileuse', gen: 2, mw: 1.6, cout: 20, t: 3, e: 1, larg: 1, rejet: true, cote: true, role: 'Comme la Gen. 1, et marie aussi côte à côte, ou glisse des tenons sous la pièce.', reglages: R_EMPILE2 },
    peintre:     { nom: 'Peintre', fam: 'peintre', gen: 1, mw: 1, cout: 12, t: 3, e: 1, larg: 1, rejet: true, bain: true, role: 'Teint l’étage du dessus avec le bain qui l’alimente par un côté (tenons et émail ne prennent pas la teinte).', reglages: R_PEINT1 },
    peintre2:    { nom: 'Peintre', fam: 'peintre', gen: 2, mw: 1.6, cout: 22, t: 4, e: 2, larg: 1, rejet: true, bain: true, role: 'Teint le dessus ou tous les étages, ou émaille la pièce (l’émail est fragile).', reglages: R_PEINT2 },
    pompe:       { nom: 'Pompe', fam: 'bain', gen: 1, mw: .4, cout: 6, t: 0, e: 0, larg: 1, fluide: true, role: 'Pompe un bain de base (rouge, vert ou bleu) dans les tuyaux qui la touchent.', reglages: R_POMPE },
    tuyau:       { nom: 'Tuyau', fam: 'bain', gen: 1, mw: 0, cout: 1, t: 0, e: 0, larg: 1, fluide: true, role: 'Porte un bain vers les cases voisines. Deux bains différents ne se mêlent pas dans un tuyau.' },
    melangeur:   { nom: 'Mélangeur', fam: 'bain', gen: 2, mw: .6, cout: 14, t: 0, e: 0, larg: 1, fluide: true, role: 'Prend un bain par chaque côté et rend leur mélange devant lui (rouge + vert = jaune…).' },
    poubelle:    { nom: 'Poubelle', fam: 'poubelle', gen: 1, mw: .2, cout: 5, t: 0, e: 0, larg: 1, role: 'Prend tout, par n’importe quel côté, et le jette : le métal part en débris.' },
  };
  const FAM = k => (F_OUTILS[k] && F_OUTILS[k].fam) || k;
  const surTapis = k => k === 'tapis' || !!(F_OUTILS[k] && F_OUTILS[k].tapis);
  const estFluide = k => !!(F_OUTILS[k] && F_OUTILS[k].fluide);
  const estAig = k => FAM(k) === 'aiguilleur';
  const reglage = c => { const r = F_OUTILS[c.k] && F_OUTILS[c.k].reglages; return r ? r[c.r] || r[Object.keys(r)[0]] : null; };
  const reglage2 = () => null;
  const mode = c => ({ ...F_OUTILS[c.k], ...(reglage(c) || {}) }); // la machine et son réglage
  const cote = c => (c.d + (c.s === 'g' ? 3 : 1)) % 4;
  // D398 : la sortie rejet, sur le côté choisi (sur l'autre côté pour l'Empileuse qui dépile : le haut part déjà sur le sien).
  // Elle reçoit les pièces que la machine refuse et les cubes en trop. Si elle ne donne sur rien : un refus arrête la ligne et
  // les cubes en trop partent en débris, comme avant.
  const rej = c => (mode(c).depile ? (c.d + (c.s === 'g' ? 1 : 3)) % 4 : cote(c));
  const aRejet = c => !!(F_OUTILS[c.k] && F_OUTILS[c.k].rejet);
  function rejetBranche(plan, k, c) { if (!aRejet(c)) return false; const [x, y] = xy(k), r = rej(c), q = fCaseP(plan, x + DX[r], y + DY[r]); return q.k !== 'sol' && q.k !== 'hors'; }
  const ART = { presse: 'la presse', formeuse: 'la formeuse', formeuse2: 'la formeuse', coupeuse: 'la coupeuse', coupeuse2: 'la coupeuse', tourneuse: 'la tourneuse', tourneuse2: 'la tourneuse', empileuse: 'l’empileuse', empileuse2: 'l’empileuse', peintre: 'le peintre', peintre2: 'le peintre', poubelle: 'la poubelle', aiguilleur: 'l’aiguilleur', aiguilleur2: 'l’aiguilleur', pompe: 'la pompe', tuyau: 'un tuyau', melangeur: 'le mélangeur' };
  const F_MATIERES = { fer: { nom: 'Fer', court: 'fer' }, cuivre: { nom: 'Cuivre', court: 'cuivre' }, alliage: { nom: 'Alliage', court: 'alliage' } };
  // Produits (D386, PROVISOIRES Q-ING57) : les pièces de l'Assembleuse (lingot), et des pièces rondes tirées des autres moules.
  // chemins = façons connues, avec leurs machines (ex = le montage d'exemple, moule = celui qu'il demande).
  const R_ = (f) => canon(f, 'rect'), O_ = (f) => canon(f, 'rond');
  const F_COMMANDES = [
    { id: 'plaque', nom: 'Plaques', un: 'une plaque', dims: '8 × 4 × 1', g: 'rect', code: R_(bloc([0, 1, 2, 3, 4, 5, 6, 7], [0, 1, 2, 3], 1)), des: 'des plaques (8 de long, 4 de large, 1 de haut)', matieres: ['fer', 'alliage'], moule: 'lingot', chemins: [
      { machines: ['presse', 'empileuse'], ex: 'plaques_presse', txt: 'La Presse étale chaque lingot en 4 × 4 × 1, puis l’Empileuse en marie deux bout à bout' },
      { machines: ['empileuse', 'presse'], ex: 'plaques_marier', txt: 'L’Empileuse marie deux lingots bout à bout (8 × 2 × 2), puis la Presse les étale en largeur' },
      { machines: ['empileuse', 'empileuse', 'empileuse2'], ex: 'plaques_tranche', txt: 'Marier deux lingots, couper dans la tranche (dépiler), puis remarier les deux moitiés côte à côte : sans Presse' },
      { retire: 1, machines: ['empileuse', 'formeuse'], ex: 'plaques_formeuse', txt: 'Marier deux lingots, puis la Formeuse (matrice Plaque) les presse en plaque : avec le stock du début' }] },
    { id: 'barre', nom: 'Barres', un: 'une barre', dims: '4 × 1 × 1', g: 'rect', code: R_(bloc([0, 1, 2, 3], [0], 1)), des: 'des barres (4 × 1 × 1)', matieres: ['fer', 'alliage'], moule: 'lingot', chemins: [
      { machines: ['coupeuse', 'empileuse'], ex: 'barres_g1', txt: 'Coupeuse Gen. 1 (garder le nord), puis dépiler : deux barres par lingot, la moitié en débris' },
      { machines: ['coupeuse2', 'empileuse'], ex: 'barres_g2', txt: 'Coupeuse Gen. 2 (nord | sud), puis dépiler les deux moitiés : quatre barres, rien de perdu' },
      { retire: 1, machines: ['formeuse'], ex: 'barres_forme1', txt: 'Formeuse Gen. 1 (matrice Barre) : une barre par lingot, les trois quarts en débris' }] },
    { id: 'fil', nom: 'Fils', un: 'un fil', dims: '4 × 1 × 1', g: 'rect', code: R_(bloc([0, 1, 2, 3], [0], 1)), des: 'des fils de cuivre (4 × 1 × 1)', matieres: ['cuivre'], moule: 'lingot', chemins: [
      { machines: ['coupeuse2', 'empileuse'], ex: 'fils', txt: 'Lingot de cuivre : Coupeuse Gen. 2 (nord | sud), puis dépiler : quatre fils' }] },
    { id: 'vis', nom: 'Vis', un: 'une vis', dims: '1 cube sur un tenon', g: 'rect', code: R_([bloc([0], [0], 1, 'P')[0].map(p => p ? { t: 'P', c: '-' } : null), bloc([0], [0], 1)[0]]), des: 'des vis (un cube sur un tenon)', matieres: ['fer'], moule: 'lingot', chemins: [
      { machines: ['coupeuse', 'empileuse', 'tourneuse2', 'empileuse2'], ex: 'vis_g1', txt: 'Coupeuses Gen. 1 : deux vis par lingot, presque tout en débris' },
      { machines: ['coupeuse2', 'empileuse', 'tourneuse2', 'empileuse2'], ex: 'vis_g2', txt: 'Les mêmes gestes en Gen. 2, chaque fois les deux moitiés sur la même ligne : seize vis, rien de perdu' }] },
    { id: 'disque', nom: 'Disques', un: 'un disque', dims: '8 secteurs × 1', g: 'rond', code: O_([couche('C')]), des: 'des disques (un étage)', matieres: ['fer', 'alliage'], moule: 'disque', chemins: [
      { machines: ['empileuse'], ex: 'disques', moule: 'disque', txt: 'Moule « disque » à la Fonderie, puis dépiler : deux disques, rien de perdu' }] },
    { id: 'demi', nom: 'Demi-disques', un: 'un demi-disque', dims: '4 secteurs × 2', g: 'rond', code: O_([couche('C', 'u', [0, 1, 2, 3]), couche('C', 'u', [0, 1, 2, 3])]), des: 'des demi-disques (4 secteurs sur deux étages)', matieres: ['fer', 'alliage'], moule: 'disque', chemins: [
      { machines: ['coupeuse'], ex: 'demi_g1', moule: 'disque', txt: 'Coupeuse Gen. 1 : un demi-disque par disque, la moitié en débris' },
      { machines: ['coupeuse2'], ex: 'demi_g2', moule: 'disque', txt: 'Coupeuse Gen. 2 : deux demi-disques, rien de perdu' }] },
    { id: 'engrenage', nom: 'Engrenages', un: 'un engrenage', dims: 'disque + 4 dents', g: 'rond', code: O_([couche('C'), couche('C', 'u', [0, 2, 4, 6])]), des: 'des engrenages (un disque rond et 4 dents rondes au-dessus)', matieres: ['fer'], moule: 'disque', chemins: [
      { machines: ['formeuse2', 'poubelle'], ex: 'engrenages', moule: 'disque', txt: 'Moule « disque », puis la Formeuse Gen. 2 (matrice Engrenage) : un engrenage par coulée, 4 cubes de reste' }] },
    { id: 'helice', nom: 'Hélices', un: 'une hélice', dims: '8 pales × 1', g: 'rond', code: O_([couche('W')]), des: 'des hélices de cuivre (un moulin d’un étage)', matieres: ['cuivre'], moule: 'moulin', chemins: [
      { machines: ['empileuse'], ex: 'helices', moule: 'moulin', txt: 'Moule « moulin » en cuivre, puis dépiler : deux hélices' }] },
    { id: 'plaque_r', nom: 'Plaques rouges', un: 'une plaque rouge', dims: '8 × 4 × 1, rouge', g: 'rect', code: R_(bloc([0, 1, 2, 3, 4, 5, 6, 7], [0, 1, 2, 3], 1, 'R', 'r')), des: 'des plaques rouges', matieres: ['fer'], moule: 'lingot', bains: ['r'], chemins: [
      { machines: ['empileuse', 'presse', 'peintre', 'pompe', 'tuyau'], ex: 'plaques_rouges', txt: 'Deux lingots mariés puis pressés, puis un Peintre nourri par une pompe rouge' }] },
    { id: 'disque_j', nom: 'Disques jaunes', un: 'un disque jaune', dims: '8 secteurs × 1, jaune', g: 'rond', code: O_([couche('C', 'y')]), des: 'des disques jaunes', matieres: ['cuivre'], moule: 'disque', bains: ['r', 'g'], chemins: [
      { machines: ['empileuse', 'peintre', 'pompe', 'tuyau', 'melangeur'], ex: 'disques_jaunes', moule: 'disque', txt: 'Disques de cuivre, puis un Peintre nourri par un Mélangeur : rouge + vert = jaune' }] },
    // v23 (D394) : au moins une pièce où chaque moule est le meilleur départ
    { id: 'cable_b', nom: 'Câbles bleus', un: 'un câble bleu', dims: '4 × 1 × 1, bleu', g: 'rect', code: R_(bloc([0, 1, 2, 3], [0], 1, 'R', 'b')), des: 'des câbles bleus (fil de cuivre peint)', matieres: ['cuivre'], moule: 'lingot', bains: ['b'], chemins: [
      { machines: ['coupeuse2', 'empileuse', 'peintre', 'pompe', 'tuyau'], ex: 'cables_bleus', txt: 'Les fils de la Coupeuse Gen. 2, puis un Peintre nourri par une pompe bleue' }] },
    { id: 'cable_r', nom: 'Câbles rouges', un: 'un câble rouge', dims: '4 × 1 × 1, rouge', g: 'rect', code: R_(bloc([0, 1, 2, 3], [0], 1, 'R', 'r')), des: 'des câbles rouges (fil de cuivre peint)', matieres: ['cuivre'], moule: 'lingot', bains: ['r'], chemins: [
      { machines: ['coupeuse2', 'empileuse', 'peintre', 'pompe', 'tuyau'], ex: 'cables_rouges', txt: 'Les fils de la Coupeuse Gen. 2, puis un Peintre nourri par une pompe rouge' }] },
    { id: 'poutre', nom: 'Poutres', un: 'une poutre', dims: '8 × 1 × 2', g: 'rect', code: R_(bloc([0, 1, 2, 3, 4, 5, 6, 7], [0], 2)), des: 'des poutres (8 de long, 1 de large, 2 de haut)', matieres: ['fer', 'alliage'], moule: 'lingot', chemins: [
      { machines: ['presse', 'coupeuse2', 'tourneuse2', 'empileuse'], ex: 'poutres', txt: 'Presse en longueur (8 × 2 × 1), couper nord | sud, recentrer, puis empiler les deux moitiés : une poutre par lingot, rien de perdu' }] },
    { id: 'rouleau_b', nom: 'Rouleaux de câble bleu', un: 'un rouleau bleu', dims: '8 secteurs × 2, bleu', g: 'rond', code: O_([couche('C', 'b'), couche('C', 'b')]), des: 'des rouleaux de câble bleu (un disque de cuivre entier, peint)', matieres: ['cuivre'], moule: 'disque', bains: ['b'], chemins: [
      { machines: ['peintre2', 'pompe', 'tuyau'], ex: 'rouleaux_bleus', moule: 'disque', txt: 'Le moule « disque » en cuivre, peint tout entier (Peintre Gen. 2) par une pompe bleue' }] },
    { id: 'rouleau_r', nom: 'Rouleaux de câble rouge', un: 'un rouleau rouge', dims: '8 secteurs × 2, rouge', g: 'rond', code: O_([couche('C', 'r'), couche('C', 'r')]), des: 'des rouleaux de câble rouge (un disque de cuivre entier, peint)', matieres: ['cuivre'], moule: 'disque', bains: ['r'], chemins: [
      { machines: ['peintre2', 'pompe', 'tuyau'], ex: 'rouleaux_rouges', moule: 'disque', txt: 'Le moule « disque » en cuivre, peint tout entier (Peintre Gen. 2) par une pompe rouge' }] },
    { id: 'ecrou', nom: 'Écrous', un: 'un écrou', dims: '8 secteurs carrés × 1', g: 'rond', code: O_([couche('R')]), des: 'des écrous (un carré d’un étage)', matieres: ['fer'], moule: 'carre', chemins: [
      { machines: ['empileuse'], ex: 'ecrous', moule: 'carre', txt: 'Moule « carré », puis dépiler : deux écrous, rien de perdu' },
      { retire: 1, machines: ['formeuse'], ex: 'ecrous_forme', txt: 'Sans moule carré : une Formeuse Gen. 1 (matrice Disque) presse 8 cubes du lingot ; carrés, ils font un écrou. La moitié part en débris' }] },
    { id: 'croisillon', nom: 'Croisillons', un: 'un croisillon', dims: '4 branches × 2', g: 'rond', code: O_([couche('S', 'u', [0, 2, 4, 6]), couche('S', 'u', [0, 2, 4, 6])]), des: 'des croisillons (4 branches d’étoile sur deux étages)', matieres: ['fer', 'alliage'], moule: 'etoile', chemins: [
      { machines: ['formeuse2'], ex: 'croisillons', moule: 'etoile', txt: 'Moule « étoile », puis la Formeuse Gen. 2 (matrice Croisillon) : le reste est un croisillon tourné d’un huitième, deux par coulée, rien de perdu' }] },
  ];
  for (const c of F_COMMANDES) c.chemins = c.chemins.filter(q => !q.retire); // D398
  const F_TEST = 12; // coulées passées dans le prototype avant de le valider
  const QUARTS = Object.fromEntries(F_COMMANDES.map(c => [c.id, nbMetal(lire(c.code))]));
  const CUBES = QUARTS, CUBES_LINGOT = 16; // chaque moule donne 16 cubes (D387)
  const PROD0 = () => Object.fromEntries(F_COMMANDES.map(c => [c.id, 0]));
  const maj1 = t => t.charAt(0).toUpperCase() + t.slice(1);
  function nomForme(f, pl = 'lingot') {
    const g = (MOULES[pl] || MOULES.lingot).g, n = canon(f, g), cmd = F_COMMANDES.find(c => c.g === g && c.code === n);
    if (cmd) return cmd.un + ' (' + cmd.dims + ')';
    if (n === canon(MOULES[pl].f, g)) return pl === 'lingot' ? 'un lingot (4 × 2 × 2)' : 'un ' + MOULES[pl].nom.toLowerCase() + ' brut';
    if (g === 'rect') { const B = boite(f); return 'un bloc ' + B.a + ' × ' + B.b + ' × ' + B.c + (nbParts(f) < B.a * B.b * B.c ? ' évidé' : ''); }
    const s = new Set(); f.forEach(l => l.forEach((p, i) => { if (p) s.add(i); }));
    return 'un morceau ' + (/^[aeéèiouh]/i.test(MOULES[pl].nom) ? 'd’' : 'de ') + MOULES[pl].nom.toLowerCase() + ' (' + s.size + ' secteur' + (s.size > 1 ? 's' : '') + ' × ' + f.length + ')';
  }
  const NOM_OBJ = o => nomForme(o.f, o.pl);

  // ── Le plateau
  const fSec = (x, y, d) => { const r = (d + 1) % 4; return { x: x + DX[r], y: y + DY[r] }; };
  const fSpecial = (plan, x, y) => (x === plan.entree.x && y === plan.entree.y) || (x === plan.sortie.x && y === plan.sortie.y);
  function fDansPlan(plan, x, y) { return x >= 0 && y >= 0 && x < plan.W && y < plan.H && !fSpecial(plan, x, y); }
  function fRetirer(plan, x, y) {
    const k = cle(x, y), c = plan.grille[k];
    if (!c) return false;
    const km = c.de || k, cm = plan.grille[km];
    delete plan.grille[km];
    if (cm && F_OUTILS[cm.k].larg === 2) { const [mx, my] = xy(km); const s = fSec(mx, my, cm.d); delete plan.grille[cle(s.x, s.y)]; }
    return true;
  }
  function fOutils(plan) { return Object.values(plan.grille).filter(c => !surTapis(c.k) && !c.de && c.k !== 'tuyau').length; }
  function fPoser(plan, x, y, k, d, r, r2, sc) {
    const o = F_OUTILS[k];
    if (!o) return 'Machine inconnue.';
    if (!fDansPlan(plan, x, y)) return fSpecial(plan, x, y) ? 'Cette case est l’entrée ou la sortie : déplace-la d’abord.' : 'Hors de la ligne.';
    const s = o.larg === 2 ? fSec(x, y, d) : null;
    if (s && !fDansPlan(plan, s.x, s.y)) return 'Pas la place pour les deux cases de la ' + o.nom + '.';
    fRetirer(plan, x, y); if (s) fRetirer(plan, s.x, s.y);
    plan.grille[cle(x, y)] = o.reglages ? { k, d, r: o.reglages[r] ? r : Object.keys(o.reglages)[0] } : { k, d };
    if (o.cote || o.rejet) plan.grille[cle(x, y)].s = sc === 'g' ? 'g' : 'd';
    if (s) plan.grille[cle(s.x, s.y)] = { k, d, de: cle(x, y) };
    return null;
  }
  function fRegler(plan, x, y, r) { const c = plan.grille[cle(x, y)]; if (!c) return; const cm = c.de ? plan.grille[c.de] : c; const R = F_OUTILS[cm.k].reglages; if (R && R[r]) cm.r = r; }
  function fDeplacer(plan, quoi, x, y, d) {
    if (x < 0 || y < 0 || x >= plan.W || y >= plan.H) return 'Hors de la ligne.';
    const autre = quoi === 'entree' ? plan.sortie : plan.entree;
    if (autre.x === x && autre.y === y) return 'L’entrée et la sortie ne peuvent pas être sur la même case.';
    if (plan.grille[cle(x, y)]) return 'Case occupée : retire d’abord ce qui s’y trouve.';
    plan[quoi] = quoi === 'entree' ? { ...plan.entree, x, y, d: d == null ? plan.entree.d : d } : { x, y };
    return null;
  }
  function fCaseP(p, x, y) {
    if (x < 0 || y < 0 || x >= p.W || y >= p.H) return { k: 'hors' };
    if (x === p.sortie.x && y === p.sortie.y) return { k: 'sortie' };
    if (x === p.entree.x && y === p.entree.y) return { k: 'entree', d: p.entree.d };
    return p.grille[cle(x, y)] || { k: 'sol' };
  }
  const fCase = (S, x, y) => fCaseP(S.plan, x, y);

  // ── Les bains : réseaux de tuyaux et de pompes, mélangeurs, et le bain de chaque Peintre.
  // Rend { reseau: case → teinte, machine: case → teinte, pb: [problèmes] }.
  function fBains(plan) {
    const G = plan.grille, est = k => G[k] && (G[k].k === 'tuyau' || G[k].k === 'pompe'), res = {}, lst = [];
    for (const k in G) {
      if (!est(k) || res[k] != null) continue;
      const id = lst.length, cases = [], pile = [k]; res[k] = id;
      while (pile.length) { const q = pile.pop(); cases.push(q); const [x, y] = xy(q); for (let d = 0; d < 4; d++) { const n = cle(x + DX[d], y + DY[d]); if (est(n) && res[n] == null) { res[n] = id; pile.push(n); } } }
      lst.push({ cases, teintes: new Set() });
    }
    for (const R of lst) for (const q of R.cases) if (G[q].k === 'pompe') R.teintes.add(reglage(G[q]).t);
    const mel = {}, pb = [];
    const arrive = (x, y, vers) => {
      const n = cle(x, y), c = G[n];
      if (!c) return null;
      if (est(n)) { const t = [...lst[res[n]].teintes]; return t.length === 1 ? t[0] : null; }
      if (c.k === 'melangeur' && x + DX[c.d] === vers.x && y + DY[c.d] === vers.y) return mel[n] || null;
      return null;
    };
    for (let tour = 0; tour < 8; tour++) {
      let ch = false;
      for (const k in G) {
        const c = G[k]; if (c.k !== 'melangeur') continue;
        const [x, y] = xy(k), g = (c.d + 3) % 4, dr = (c.d + 1) % 4;
        const a = arrive(x + DX[g], y + DY[g], { x, y }), b = arrive(x + DX[dr], y + DY[dr], { x, y });
        const t = a && b ? melange(a, b) : null;
        if (t !== (mel[k] || null)) { mel[k] = t; ch = true; }
        const fx = x + DX[c.d], fy = y + DY[c.d], f = cle(fx, fy);
        if (t && est(f) && !lst[res[f]].teintes.has(t)) { lst[res[f]].teintes.add(t); ch = true; }
      }
      if (!ch) break;
    }
    const reseau = {}, machine = {};
    for (const R of lst) {
      const t = [...R.teintes];
      if (t.length > 1) { const [x, y] = xy(R.cases[0]); pb.push({ x, y, txt: 'Deux bains différents (' + t.map(q => TEINTES[q]).join(' et ') + ') se mêlent dans les mêmes tuyaux : sépare-les, ou passe par un Mélangeur.' }); }
      for (const q of R.cases) reseau[q] = t.length === 1 ? t[0] : t.length ? '!' : null;
    }
    for (const k in G) {
      const c = G[k], [x, y] = xy(k);
      if (c.k === 'melangeur') {
        reseau[k] = mel[k] || null;
        if (!mel[k]) pb.push({ x, y, txt: 'Le mélangeur n’a pas ses deux bains : il en prend un par chaque côté.' });
        else { const f = fCaseP(plan, x + DX[c.d], y + DY[c.d]); if (!est(cle(x + DX[c.d], y + DY[c.d])) && !(F_OUTILS[f.k] && F_OUTILS[f.k].bain)) pb.push({ x, y, txt: 'Le mélangeur ne donne sur rien : mets un tuyau ou un Peintre devant lui.' }); }
      }
      if (!F_OUTILS[c.k] || !F_OUTILS[c.k].bain || c.de) continue;
      const ts = new Set();
      for (const s of [(c.d + 1) % 4, (c.d + 3) % 4]) { const t = arrive(x + DX[s], y + DY[s], { x, y }); if (t) ts.add(t); }
      if (ts.size === 1) machine[k] = [...ts][0];
      else pb.push({ x, y, txt: ts.size ? 'Le peintre reçoit deux bains différents par ses côtés : un seul à la fois.' : 'Le peintre n’a pas de bain : relie un de ses côtés à une Pompe par des tuyaux.' });
    }
    return { reseau, machine, pb };
  }

  // Ce qu'une machine pense d'une pièce : null si elle la prend, sinon la raison du refus.
  // D398 : la Formeuse ne prend qu'une pièce aux dimensions exactes de son empreinte (longueur, largeur et hauteur pour le lingot,
  // dans un sens ou dans l'autre ; nombre d'étages pour le rond) et assez de cubes pour la remplir. Ce qui dépasse part au rejet.
  function dimsF(f, g) {
    const h = f.filter(l => l.some(estMetal)).length;
    if (g === 'rond') return [h];
    let c0 = 99, c1 = -1, r0 = 99, r1 = -1;
    f.forEach(l => l.forEach((p, i) => { if (!estMetal(p)) return; const c = colQ(i), r = rangQ(i); c0 = Math.min(c0, c); c1 = Math.max(c1, c); r0 = Math.min(r0, r); r1 = Math.max(r1, r); }));
    const a = c1 - c0 + 1, b = r1 - r0 + 1; return [Math.max(a, b), Math.min(a, b), h];
  }
  const txtDims = (d, g) => g === 'rond' ? d[0] + ' étage' + (d[0] > 1 ? 's' : '') : d.join(' × ');
  function refusMatrice(md, o, g) {
    const X = MATRICES[md.matrice], cm = F_COMMANDES.find(q => q.id === X.cmd);
    if (cm.g !== g) return 'la ' + md.nom.toLowerCase() + ' ne prend qu’une pièce ' + (cm.g === 'rond' ? 'ronde' : 'du lingot');
    let f = lire(cm.code); if (cm.g === 'rect') f = centrer(f);
    const voulu = dimsF(f, g), recu = dimsF(o.f, g);
    if (voulu.join() !== recu.join()) return 'la ' + md.nom.toLowerCase() + ' ne prend qu’une pièce de ' + txtDims(voulu, g) + ' (reçue : ' + txtDims(recu, g) + ')';
    const n = nbMetal(o.f); if (n < X.n) return 'il manque des cubes : la ' + md.nom.toLowerCase() + ' en demande ' + X.n + ', il n’y en a que ' + n;
    return null;
  }
  function fRefus(c, o, m) {
    const md = mode(c), g = geoDe(o);
    if (FAM(c.k) === 'tourneuse') {
      if (md.rond && g !== 'rond') return 'la tourneuse refuse ' + NOM_OBJ(o) + ' : une pièce du lingot ne tourne que d’un demi-tour (règle-la sur « Demi-tour »)';
      if (md.centre && g !== 'rect') return 'la tourneuse refuse ' + NOM_OBJ(o) + ' : elle ne recentre que les pièces du lingot';
    }
    if (md.axe && g !== 'rect') return 'la presse refuse ' + NOM_OBJ(o) + ' : elle n’écrase que les pièces du lingot';
    if (md.axe && o.f.length < 2) return 'la presse refuse ' + NOM_OBJ(o) + ' : un seul étage, rien à écraser';
    if (md.marier && g !== 'rect') return 'l’empileuse refuse ' + NOM_OBJ(o) + ' : on ne marie que des pièces du lingot';
    if (md.matrice) { const r = refusMatrice(md, o, g); if (r) return 'la formeuse refuse ' + NOM_OBJ(o) + ' : ' + r; }
    if (md.echange && m) { const q = m.entree || m.attente; if (q && geoDe(q) !== g) return maj1(ART[c.k]) + ' refuse ' + NOM_OBJ(o) + ' : on ne mêle pas une pièce ronde et une pièce du lingot'; }
    // D392 : l'Empileuse n'accumule que des pièces identiques (même forme, même nombre de cubes, même métal)
    if (md.deux && m) { const q = m.entree || m.attente; if (q && (geoDe(q) !== g || canon(q.f, g) !== canon(o.f, g) || q.m !== o.m)) return maj1(ART[c.k]) + ' refuse ' + NOM_OBJ(o) + ' : elle garde ' + NOM_OBJ(q) + ' et n’accumule que des pièces identiques'; }
    return null;
  }
  // Ce que pense la case (x, y) d'une pièce o qui arrive en allant dans la direction d :
  // 'ok', 'occupe' (elle attendra) ou la raison d'un refus définitif (cause d'arrêt).
  function fAvis(S, x, y, d, o) {
    const c = fCaseP(S.plan, x, y);
    if (c.k === 'hors' || c.k === 'sol') return 'ne donne sur rien';
    if (c.k === 'entree') return 'donne sur l’entrée';
    if (c.k === 'sortie') {
      if (!o) return 'ok';
      const cmd = S.commande;
      if (memeForme(o, cmd)) return 'ok';
      return 'la sortie refuse ' + NOM_OBJ(o) + ' : elle ne prend que ' + cmd.des;
    }
    if (c.k === 'poubelle') return 'ok';
    if (estFluide(c.k)) return 'donne sur ' + (c.k === 'tuyau' ? 'un tuyau' : ART[c.k]) + ' (les bains ne prennent pas de pièces)';
    if (c.k === 'pont') return S.objets && S.objets[voiePont(x, y, d)] ? 'occupe' : 'ok';
    if (surTapis(c.k)) {
      if (c.d === (d + 2) % 4) return 'donne sur l’avant ' + ({ tapis: 'd’un tapis', tapis2: 'd’un tapis rapide' }[c.k] || 'd’un aiguilleur');
      if (S.objets && S.objets[cle(x, y)]) return 'occupe';
      const B = S.boucles && S.boucles[cle(x, y)];
      if (B && o) { let ks = cle(x - DX[d], y - DY[d]); const q = S.plan.grille[ks]; if (q && q.de) ks = q.de; if (!B.has(ks) && boucleChargee(S, B)) return 'occupe'; }
      return 'ok';
    }
    const cm = c.de ? S.plan.grille[c.de] : c, km = c.de || cle(x, y), md = mode(cm);
    const m = S.machines && S.machines[km];
    if (c.de && !md.echange) return 'donne sur la deuxième case de ' + ART[cm.k] + ', qui ne prend que par sa première case';
    if (d !== cm.d) return 'entre par le côté ou l’avant de ' + ART[cm.k] + ', qui ne prend que par l’arrière';
    if (o) { const r = fRefus(cm, o, m); if (r) { if (!rejetBranche(S.plan, km, cm)) return r; return m && (m.sorties.length || m.rejet) ? 'occupe' : 'ok'; } }
    if (!m) return 'ok';
    if (m.pret || m.sorties.length) return 'occupe';
    if (md.deux) return m.entree && m.attente ? 'occupe' : 'ok';
    if (md.echange) return (c.de ? m.attente : m.entree) ? 'occupe' : 'ok';
    return m.entree ? 'occupe' : 'ok';
  }
  // Les directions par lesquelles une case rend des pièces.
  function fSortiesCase(plan, x, y) {
    const c = fCaseP(plan, x, y);
    if (c.k === 'tapis') return [c.d];
    if (c.k === 'pont') return [0, 1, 2, 3].filter(d => { const q = fCaseP(plan, x - DX[d], y - DY[d]); return q.k !== 'sol' && q.k !== 'hors' && q.k !== 'sortie'; });
    if (estAig(c.k)) return [c.d, cote(c)];
    if (surTapis(c.k)) return [c.d];
    if (!F_OUTILS[c.k] || c.k === 'poubelle' || estFluide(c.k)) return [];
    if (!c.de && (mode(c).depile || mode(c).reste)) return [c.d, cote(c)];
    return [c.d];
  }
  // Vérification du montage avant le test : chaque sortie doit donner sur quelque chose qui peut prendre ; les bains arrivent.
  function fVerifier(plan) {
    const pb = [], S0 = { plan, commande: { code: '', des: '' } };
    const voir = (x, y, d, qui) => { const r = fAvis(S0, x + DX[d], y + DY[d], d, null); if (r !== 'ok' && r !== 'occupe') pb.push({ x, y, txt: qui + ' ' + r + '.' }); };
    voir(plan.entree.x, plan.entree.y, plan.entree.d, 'L’entrée');
    for (const k in plan.grille) {
      const c = plan.grille[k], [x, y] = xy(k);
      if (c.k === 'poubelle' || c.k === 'pont' || estFluide(c.k)) continue;
      const cg = c.s === 'g' ? 'gauche' : 'droite';
      if (c.k === 'tapis') voir(x, y, c.d, 'Un tapis');
      else if (estAig(c.k)) { voir(x, y, c.d, 'L’aiguilleur (tout droit)'); voir(x, y, cote(c), 'L’aiguilleur (sur sa ' + cg + ')'); }
      else if (c.k === 'tapis2') voir(x, y, c.d, 'Un tapis rapide');
      else if (c.de) voir(x, y, c.d, 'La deuxième sortie de ' + ART[plan.grille[c.de].k]);
      else if (mode(c).reste) { voir(x, y, c.d, 'La formeuse (la forme, devant)'); voir(x, y, cote(c), 'La formeuse (le reste, sur sa ' + cg + ')'); }
      else if (mode(c).depile) { voir(x, y, c.d, 'L’empileuse (le bas, devant)'); voir(x, y, cote(c), 'L’empileuse (le reste, sur sa ' + cg + ')'); }
      else voir(x, y, c.d, F_OUTILS[c.k].larg === 2 ? 'La première sortie de ' + ART[c.k] : maj1(ART[c.k]));
    }
    return pb.concat(fBains(plan).pb);
  }

  // Boucles : un tapis de jonction nourri par une boucle qui revient sur lui la sert d'abord.
  function fBoucles(plan) {
    const B = {}, nourrit = (ux, uy, vx, vy) => fSortiesCase(plan, ux, uy).some(d => ux + DX[d] === vx && uy + DY[d] === vy);
    for (const kt in plan.grille) {
      const t = plan.grille[kt]; if (!surTapis(t.k) || t.k === 'pont') continue;
      const [tx, ty] = xy(kt), feeders = [];
      for (let d = 0; d < 4; d++) { const nx = tx + DX[d], ny = ty + DY[d]; if (plan.grille[cle(nx, ny)] && nourrit(nx, ny, tx, ty)) feeders.push(cle(nx, ny)); }
      const parEntree = plan.entree && plan.entree.x + DX[plan.entree.d] === tx && plan.entree.y + DY[plan.entree.d] === ty;
      if (feeders.length + (parEntree ? 1 : 0) < 2) continue;
      const aval = fSortiesCase(plan, tx, ty).map(d => cle(tx + DX[d], ty + DY[d]));
      const tout = new Set();
      for (const kn of feeders) {
        const set = new Set([kn]), pile = [kn];
        while (pile.length && set.size < 80) {
          const [x, y] = xy(pile.pop());
          for (let d = 0; d < 4; d++) { const ux = x + DX[d], uy = y + DY[d], ku = cle(ux, uy); if (ku === kt || set.has(ku) || !plan.grille[ku] || !nourrit(ux, uy, x, y)) continue; set.add(ku); pile.push(ku); }
        }
        if (aval.some(k => set.has(k))) for (const k of set) { tout.add(k); const q = plan.grille[k]; if (q && q.de) tout.add(q.de); }
      }
      if (tout.size) B[kt] = tout;
    }
    return B;
  }
  function boucleChargee(S, set) { for (const k of set) { if (S.objets[k] || S.objets[k + '|h'] || S.objets[k + '|v']) return true; const m = S.machines[k]; if (m && (m.entree || m.attente || m.sorties.length)) return true; } return false; }
  function fDepart(plan, commande) {
    const S = {
      plan, commande, tick: 0, ids: 0, objets: {}, machines: {}, livres: [], evts: [], gestes: [], livraisons: [],
      lingots: 0, entre: 0, prod: PROD0(), chute: 0, brises: 0, jetes: 0, restes: 0, energie: 0, bainsUses: {}, ouvre: -9,
      fini: false, bloque: false, raison: null, conforme: false, calme: 0, cadence: (plan.entree && plan.entree.cad) || 4, max: F_TEST, hors: {},
    };
    for (const k in plan.grille) { const c = plan.grille[k]; if (!surTapis(c.k) && c.k !== 'poubelle' && !c.de && !estFluide(c.k)) S.machines[k] = { entree: null, attente: null, pret: false, t: 0, sorties: [] }; }
    S.boucles = fBoucles(plan); S.aig = {};
    S.bains = fBains(plan);
    S.verif = fVerifier(plan);
    if (S.verif.length) { S.bloque = true; S.raison = S.verif[0]; }
    return S;
  }
  const voiePont = (x, y, d) => cle(x, y) + (d % 2 ? '|v' : '|h');
  function perdre(S, o, x, y, quoi) { const v = nbMetal(o.f); S.chute += v; if (v) S.evts.push({ x, y, v, jete: quoi !== 'rogne', rogne: quoi === 'rogne', f: copie(o.f), pl: o.pl, m: o.m }); }
  function fPose(S, o, x, y, d) {
    const c = fCase(S, x, y);
    o.x = x; o.y = y;
    if (c.k === 'pont') { o.dir = d; S.objets[voiePont(x, y, d)] = o; return; }
    if (c.k === 'sortie') { S.prod[S.commande.id]++; S.livraisons.push(S.tick); o.livre = true; S.livres.push(o); return; }
    if (c.k === 'poubelle') { perdre(S, o, x, y, 'jete'); S.jetes++; o.jete = true; S.livres.push(o); return; }
    if (surTapis(c.k)) { S.objets[cle(x, y)] = o; return; }
    const km = c.de || cle(x, y), cm = S.plan.grille[km], m = S.machines[km], md = mode(cm);
    { const r = fRefus(cm, o, m); if (r) { o.rejet = r; m.sorties.push({ o, x: o.x, y: o.y, d: rej(cm) }); S.rejets = (S.rejets || 0) + 1; return; } } // D398 : au rejet
    if (md.deux) { if (!m.entree) m.entree = o; else m.attente = o; }
    else if (md.echange) { if (c.de) m.attente = o; else m.entree = o; }
    else m.entree = o;
    if (!(md.deux || md.echange) || (m.entree && m.attente)) { m.pret = true; m.t = md.t; m.t0 = md.t; }
  }
  function fTraite(S, k, c, m) {
    const md = mode(c), [x, y] = xy(k), d = c.d, o = m.entree, b = BILAN0(), g = geoDe(o), Gg = GEO[g];
    const nouvelle = (f, sx, sy) => ({ id: ++S.ids, f, m: o.m, pl: o.pl, ne: o.ne, x: sx, y: sy, px: sx, py: sy });
    const sortir = (ob, sx, sy, dd = d) => { if (ob.f.length) m.sorties.push({ o: ob, x: sx, y: sy, d: dd }); };
    const geste = { x, y, k: c.k, d, quoi: '', avant: copie(o.f), pl: o.pl, m: o.m };
    m.pret = false; m.entree = null; m.attente = null;
    S.energie += md.e;
    const avant = nbMetal(o.f);
    let rogne = 0;
    if (md.A) {
      const A = Gg[md.A], B = Gg.TOUT.filter(i => !A.includes(i)), L = fendre(o.f, b, A, g);
      geste.quoi = 'coupe'; geste.A = md.A;
      if (md.larg === 2) { const s = fSec(x, y, d), w = nouvelle(gravite(moitie(L, B), b, g), s.x, s.y); o.f = gravite(moitie(L, A), b, g); sortir(o, x, y); sortir(w, s.x, s.y); geste.deux = true; }
      else { const perdue = moitie(L, B); o.f = gravite(moitie(L, A), b, g); sortir(o, x, y); if (rejetBranche(S.plan, k, c)) sortir(nouvelle(gravite(perdue, b, g), x, y), x, y, rej(c)); else { rogne = nbMetal(perdue); if (rogne) { S.chute += rogne; S.evts.push({ x, y, v: rogne, rogne: true, f: perdue, pl: o.pl, m: o.m }); } } }
    } else if (md.echange) {
      const s = fSec(x, y, d), q = m.sauve, E = Gg.EST, A = fendre(o.f, b, E, g), B2 = fendre(q.f, b, E, g);
      const mix = (P, Q) => { const n = Math.max(P.length, Q.length), L = []; for (let z = 0; z < n; z++) L.push(Gg.TOUT.map(i => (E.includes(i) ? (P[z] || vide(g))[i] : (Q[z] || vide(g))[i]) || null)); return gravite(L, b, g); };
      o.f = mix(A, B2); q.f = mix(B2, A); q.x = q.px = s.x; q.y = q.py = s.y;
      sortir(o, x, y); sortir(q, s.x, s.y); geste.quoi = 'echange';
    } else if (FAM(c.k) === 'tourneuse') {
      if (md.centre) { o.f = centrer(o.f); geste.quoi = 'centre'; }
      else { o.f = tourner(o.f, md.n, g); geste.quoi = 'tourne'; geste.n = g === 'rond' ? md.n : 4; }
      sortir(o, x, y);
    } else if (md.depile) {
      const w = nouvelle(gravite(copie(o.f.slice(1)), b, g), x, y);
      o.f = o.f.slice(0, 1);
      sortir(o, x, y); sortir(w, x, y, cote(c)); geste.quoi = 'depile';
    } else if (md.marier) {
      const q = m.sauve, L = marier(o.f, q.f, md.marier);
      geste.quoi = 'marie'; geste.axe = md.marier; geste.haut = copie(q.f);
      o.f = gravite(L, b, g); sortir(o, x, y);
    } else if (md.axe) {
      o.f = gravite(presser(o.f, md.axe), b, g); geste.quoi = 'presse'; geste.axe = md.axe; sortir(o, x, y);
    } else if (md.deux) {
      const haut = m.sauve, L = copie(o.f).concat([vide(g)], copie(haut.f));
      geste.haut = copie(haut.f); geste.quoi = 'empile';
      o.f = plafond(gravite(L, b, g), b, g); sortir(o, x, y);
    } else if (md.tenons) {
      const L = [o.f[0] ? o.f[0].map(p => p ? { t: 'P', c: '-' } : null) : vide(g)].concat(copie(o.f));
      o.f = gravite(plafond(L, b, g), b, g); sortir(o, x, y); geste.quoi = 'tenons';
    } else if (md.matrice) {
      const X = MATRICES[md.matrice], cm = F_COMMANDES.find(q => q.id === X.cmd), L = copie(o.f), pris = [], memeG = cm.g === g;
      let f = lire(cm.code); if (cm.g === 'rect') f = centrer(f);
      let n = X.n, col = null, mixte = false, forme = null;
      const prendre = (z, i) => { const p = L[z] && L[z][i]; if (!n || !estMetal(p)) return; const t = p.c || 'u'; if (col === null) col = t; else if (t !== col) mixte = true; if (!forme) forme = p.t; pris.push([z, i]); L[z][i] = null; n--; };
      if (memeG) f.forEach((l, z) => l.forEach((q, i) => { if (estMetal(q)) prendre(z, i); })); // l'empreinte d'abord
      for (let z = L.length - 1; z >= 0 && n; z--) for (let i = 0; i < L[z].length && n; i++) prendre(z, i);
      for (const l of f) for (const p of l) if (estMetal(p)) { if (forme) p.t = forme; if (col && col !== 'u' && !mixte) p.c = col; } // D394 : la forme des cubes reste
      const w = { ...nouvelle(f, x, y), pl: memeG ? o.pl : X.pl, ne: S.tick }, reste = gravite(L, b, g);
      geste.quoi = 'forme'; geste.matrice = md.matrice; geste.pris = pris;
      sortir(w, x, y);
      if (md.reste || rejetBranche(S.plan, k, c)) { o.f = reste; sortir(o, x, y, rej(c)); }
      else { rogne = nbMetal(reste); if (rogne) { S.chute += rogne; S.evts.push({ x, y, v: rogne, rogne: true, f: reste, pl: o.pl, m: o.m }); } }
    } else if (md.bain) {
      const t = S.bains.machine[k] || 'u', L = copie(o.f);
      S.bainsUses[t] = (S.bainsUses[t] || 0) + 1;
      if (md.email) { for (const l of L) for (let i = 0; i < l.length; i++) if (!l[i] || l[i].t === 'P') l[i] = { t: 'c', c: t }; }
      else if (md.tout) { for (const l of L) for (const p of l) if (estMetal(p)) p.c = t; }
      else if (L.length) for (const p of L[L.length - 1]) if (estMetal(p)) p.c = t;
      o.f = L; sortir(o, x, y); geste.quoi = 'peint'; geste.t = t;
    }
    geste.apres = m.sorties.map(s => ({ f: copie(s.o.f), d: s.d, x: s.x, y: s.y }));
    S.gestes.push(geste);
    // ce qui disparaît en route (étages en trop, chutes de la gravité) est perdu
    const apres = m.sorties.reduce((a, s) => a + nbMetal(s.o.f), 0), perdu = avant + (m.sauveMetal || 0) - apres - rogne;
    if (perdu > 0) { S.chute += perdu; S.evts.push({ x, y, v: perdu, jete: true }); }
    if (b.brises) { S.brises += b.brises; S.evts.push({ x, y, v: b.brises, brise: true }); }
    m.sauve = null; m.sauveMetal = 0;
  }
  function fArret(S, o, txt) { if (S.bloque) return; S.bloque = true; S.raison = { x: o.x, y: o.y, txt: (/refuse/.test(txt) ? maj1(txt) : maj1(NOM_OBJ(o)) + ' ne peut pas avancer : la case suivante ' + txt) + '.' }; }
  function fPas(S) {
    if (S.fini || S.bloque) return;
    S.tick++;
    let bouge = false;
    const prec = o => { o.px = o.x; o.py = o.y; o.monte = false; o.sort = null; };
    for (const k in S.objets) prec(S.objets[k]);
    for (const k in S.machines) { const m = S.machines[k]; if (m.entree) prec(m.entree); if (m.attente) prec(m.attente); for (const s of m.sorties) { s.o.px = s.x; s.o.py = s.y; s.o.x = s.x; s.o.y = s.y; } }
    S.livres = []; S.evts = []; S.gestes = [];
    // 1. Les machines travaillent.
    for (const k in S.machines) {
      const m = S.machines[k];
      if (m.pret && m.sorties.length === 0) {
        m.t--; bouge = true;
        if (m.t <= 0) { m.sauve = m.attente; m.sauveMetal = m.attente ? nbMetal(m.attente.f) : 0; fTraite(S, k, S.plan.grille[k], m); }
      }
    }
    // 2. Tout ce qui peut avancer avance (plusieurs passes : une file entière avance d'un coup) ; un refus arrête la ligne.
    const fait = new Set();
    for (let passe = 0, encore = true; encore && passe < 99 && !S.bloque; passe++) {
      encore = false;
      const ke0 = cle(S.plan.entree.x, S.plan.entree.y);
      for (const k of Object.keys(S.objets).sort((p, q) => (p === ke0) - (q === ke0))) {
        const o = S.objets[k];
        if (fait.has(o.id)) continue;
        const c = fCase(S, o.x, o.y);
        let d = c.k === 'aiguilleur2' && mode(c).tri && !memeForme(o, S.commande) ? cote(c) : c.d;
        const alterne = estAig(c.k) && !(c.k === 'aiguilleur2' && mode(c).tri);
        if (alterne && S.aig[k]) d = cote(c);
        if (c.k === 'pont') d = o.dir;
        let nx = o.x + DX[d], ny = o.y + DY[d], av = fAvis(S, nx, ny, d, o);
        if (alterne && av === 'occupe') { const d2 = d === c.d ? cote(c) : c.d, a2 = fAvis(S, o.x + DX[d2], o.y + DY[d2], d2, o); if (a2 === 'ok') { d = d2; nx = o.x + DX[d]; ny = o.y + DY[d]; av = a2; } }
        if (av === 'ok') {
          if (alterne) S.aig[k] = d === c.d;
          delete S.objets[k];
          if (c.k === 'tapis2' && o.saut !== S.tick) o.saut = S.tick; else fait.add(o.id);
          fPose(S, o, nx, ny, d); encore = bouge = true;
        }
        else if (av !== 'occupe') fArret(S, o, av);
      }
      for (const k in S.machines) {
        const m = S.machines[k];
        for (let i = 0; i < m.sorties.length; i++) {
          const s = m.sorties[i];
          if (fait.has(s.o.id)) continue;
          const nx = s.x + DX[s.d], ny = s.y + DY[s.d], av = fAvis(S, nx, ny, s.d, s.o);
          if (av === 'ok') { m.sorties.splice(i, 1); i--; fait.add(s.o.id); s.o.px = s.x; s.o.py = s.y; s.o.sort = k; fPose(S, s.o, nx, ny, s.d); encore = bouge = true; }
          else if (av !== 'occupe') fArret(S, s.o, av);
        }
      }
    }
    if (S.bloque) return;
    // 3. Une coulée monte par le sas de l'entrée.
    const e = S.plan.entree, ke = cle(e.x, e.y);
    if (S.tick % S.cadence === 1 && !S.objets[ke] && S.lingots < S.max) {
      const mo = formeMoule(S.plan), pl = (e.moule && MOULES[e.moule]) ? e.moule : 'lingot';
      S.objets[ke] = { id: ++S.ids, f: copie(mo.f), m: S.plan.mat || 'fer', pl, ne: S.tick, x: e.x, y: e.y, px: e.x, py: e.y, monte: true };
      S.lingots++; S.entre += nbMetal(mo.f); S.ouvre = S.tick; bouge = true;
    }
    // 4. Les coulées du test sont toutes passées et la ligne est vide ? Ce qui attend encore sur une Empileuse est un reste.
    if (S.lingots >= S.max && !Object.keys(S.objets).length && Object.values(S.machines).every(m => !m.pret && !m.sorties.length)) {
      for (const k in S.machines) { const m = S.machines[k]; for (const q of [m.entree, m.attente]) if (q) { const v = nbMetal(q.f); S.restes += v; S.chute += v; } m.entree = m.attente = null; }
      S.fini = true;
      S.conforme = Object.values(S.prod).some(n => n > 0);
      return;
    }
    const charge = Object.keys(S.objets).length || Object.values(S.machines).some(m => m.pret || m.sorties.length);
    S.calme = bouge || !charge ? 0 : S.calme + 1;
    if (S.calme > 12) { S.bloque = true; S.raison = { x: e.x, y: e.y, txt: Object.values(S.plan.grille).some(c => c.k === 'aiguilleur2' && mode(c).tri) ? 'La ligne n’avance plus : la boucle de l’aiguilleur qui trie est pleine. Allonge la boucle ou ralentis l’entrée.' : 'La ligne n’avance plus : les pièces tournent en rond ou s’attendent.' }; }
  }
  function fMesuresPlan(plan) {
    let cout = 0, surface = 0, mw = 0;
    for (const k in plan.grille) { const c = plan.grille[k]; surface++; if (!c.de) { cout += F_OUTILS[c.k].cout; mw += F_OUTILS[c.k].mw; } }
    return { cout, surface, mw: Math.round(mw * 10) / 10, outils: fOutils(plan) };
  }
  function fMesures(S) {
    const m = fMesuresPlan(S.plan);
    let pieces = 0, n = 0; for (const t in S.prod) { pieces += S.prod[t] * QUARTS[t]; n += S.prod[t]; } // en cubes de métal
    const L = S.livraisons, cad = L.length > 4 ? (L.length - 1) / Math.max(1, L[L.length - 1] - L[0]) : 0, entre = S.entre, parL = CUBES_LINGOT;
    return Object.assign(m, {
      cycles: S.tick, energie: S.energie, energieParPiece: n ? S.energie / n : 0,
      rendement: pieces + S.chute ? pieces / (pieces + S.chute) : 0, perte: pieces + S.chute ? S.chute / (pieces + S.chute) : 0,
      cadence: cad, lingots: S.lingots, chute: S.chute, brises: S.brises, bains: { ...S.bainsUses }, entre,
      piecesParLingot: S.lingots ? n / S.lingots : 0, debrisParLingot: S.lingots ? S.chute / parL / S.lingots : 0, cubesParLingot: parL,
      cyclesParLingot: S.lingots ? S.tick / S.lingots : 0, parLingot: Object.fromEntries(Object.keys(S.prod).map(t => [t, S.lingots ? S.prod[t] / S.lingots : 0])),
    });
  }

  // ───────────────────────── ASSEMBLEUSE ─────────────────────────
  // Un bras est un vérin posé sur une case et tourné vers un côté : sa pince est à 1, 2 ou 3 cases devant lui.
  // Posé sur un rail, il glisse le long du rail. Les outils travaillent seuls la pièce posée sur leur case.
  const A_OUTILS = {
    bras:      { nom: 'Bras à vérin', mw: 1.5, cpu: 1, cout: 40, e: 0, role: 'Saisit et pose ; s’allonge jusqu’à 3 cases devant lui.' },
    rail:      { nom: 'Rail',       mw: 0, cout: 5,  e: 0, role: 'Un bras posé dessus avance ou recule le long du rail.' },
    tapis:     { nom: 'Tapis',      mw: .1, cout: 2,  e: 0, role: 'Avance d’une case à chaque pas.' },
    perceuse:  { nom: 'Perceuse',   mw: 2, cout: 30, e: 2, role: 'Perce une plaque posée seule.' },
    soudeuse:  { nom: 'Soudeuse',   mw: 3, cout: 35, e: 3, role: 'Soude ce qu’on pose sur la pièce (pas les vis ni les fixations).' },
    visseuse:  { nom: 'Visseuse',   mw: 1, cout: 25, e: 1, role: 'Visse une vis ou une fixation posée sur la pièce.' },
    trefile:   { nom: 'Tréfileuse', mw: 2, cout: 25, e: 3, role: 'Une barre posée seule devient un fil.' },
    // D397 : fluides et couleur à l'Assembleuse. PROVISOIRE : 5 de carburant par pas, 20 au plus ; un seul fluide pour l'instant.
    remplisseuse: { nom: 'Remplisseuse', mw: 1.5, cout: 30, e: 1, role: 'Verse 5 de carburant par pas dans la pièce posée sur elle (20 au plus) : la recette en demande une dose exacte.' },
    peintre:   { nom: 'Peintre', mw: 1.5, cout: 30, e: 1, role: 'Peint toute la pièce posée sur lui, de sa couleur (clique-le avec le Peintre en main pour en changer).' },
  };
  const A_OUTILS_AUTO = ['perceuse', 'soudeuse', 'visseuse', 'trefile', 'remplisseuse', 'peintre'];
  const A_COULEURS = ['r', 'b', 'g', 'y'], A_COUL_NOM = { r: 'rouge', b: 'bleu', g: 'vert', y: 'jaune' };
  // D395 : les pièces de la Façonneuse (catalogue D394) et les pièces intermédiaires de l'Assembleuse. Prix PROVISOIRES.
  const A_PIECES = {
    plaque: { nom: 'Plaque', prix: 6 }, fil: { nom: 'Fil', prix: 4 }, barre: { nom: 'Barre', prix: 2 }, vis: { nom: 'Vis', prix: 1 },
    poutre: { nom: 'Poutre', prix: 5 }, cable_b: { nom: 'Câble bleu', prix: 5 }, cable_r: { nom: 'Câble rouge', prix: 5 },
    disque: { nom: 'Disque', prix: 3 }, demi: { nom: 'Demi-disque', prix: 3 }, engrenage: { nom: 'Engrenage', prix: 5 },
    rouleau_b: { nom: 'Rouleau bleu', prix: 8 }, rouleau_r: { nom: 'Rouleau rouge', prix: 8 }, ecrou: { nom: 'Écrou', prix: 2 },
    croisillon: { nom: 'Croisillon', prix: 3 }, helice: { nom: 'Hélice', prix: 4 }, plaque_r: { nom: 'Plaque rouge', prix: 8 },
    disque_j: { nom: 'Disque jaune', prix: 5 }, fixation: { nom: 'Fixation', prix: 3 }, circuit: { nom: 'Circuit électronique', prix: 20 },
    faisceau: { nom: 'Faisceau électrique', prix: 22 }, pompe: { nom: 'Pompe Gen I', prix: 60 }, chaudiere: { nom: 'Chaudière Gen I', prix: 70 }, turbine: { nom: 'Turbine Gen I', prix: 80 }, missile_1: { nom: 'Missile d’assaut I', prix: 40 }, contre_mesure_1: { nom: 'Contre-mesure I', prix: 30 },
  };
  // Produits de l'Assembleuse, PROVISOIRES (Q-ING9) : une pièce de base posée dessous, puis les pièces fixées dessus.
  // D395, D396 : les produits de la liste validée (PRODUITS-ASSEMBLEUSE.md v2). Une ligne par produit :
  // [id, nom, pluriel, féminin, catégorie, pièce de base, percée, [[pièce, combien, 's' soudée | 'v' vissée], …]].
  // Quantités PROVISOIRES. Hors maquette : les Gen II et le châssis de train (il leur faut un plan), le carburant du missile.
  const A_LISTE_P = [
    ['circuit', 'Circuit électronique', 'circuits électroniques', 0, 'Pièces intermédiaires', 'plaque', 1, [['cable_b', 2, 's'], ['vis', 2, 'v']]],
    ['faisceau', 'Faisceau électrique', 'faisceaux électriques', 0, 'Pièces intermédiaires', 'rouleau_b', 0, [['rouleau_r', 1, 's'], ['croisillon', 1, 's']]],
    ['fixation', 'Fixation', 'fixations', 1, 'Pièces intermédiaires', 'ecrou', 0, [['vis', 1, 'v']]],
    ['munitions', 'Munitions (bastions)', 'lots de munitions', 1, 'Munitions', 'plaque', 0, [['vis', 2, 'v']]],
    ['munitions_normale', 'Munitions normales', 'lots de munitions normales', 1, 'Munitions', 'plaque', 0, [['vis', 2, 'v']]],
    ['munitions_siege', 'Munitions de siège', 'lots de munitions de siège', 1, 'Munitions', 'plaque', 0, [['poutre', 1, 's']]],
    ['munitions_percante', 'Munitions perçantes', 'lots de munitions perçantes', 1, 'Munitions', 'plaque', 0, [['barre', 1, 's'], ['fil', 2, 's']]],
    ['munitions_magique', 'Munitions magiques', 'lots de munitions magiques', 1, 'Munitions', 'plaque', 0, [['circuit', 1, 's']]],
    ['munitions_chaos', 'Munitions du chaos', 'lots de munitions du chaos', 1, 'Munitions', 'plaque', 0, [['plaque', 1, 's'], ['demi', 2, 's'], ['croisillon', 1, 's']]],
    ['munitions_heros', 'Munitions de héros', 'lots de munitions de héros', 1, 'Munitions', 'plaque', 0, [['plaque', 1, 's'], ['circuit', 1, 's'], ['disque_j', 1, 's']]],
    ['module_vidage', 'Module de vidage', 'modules de vidage', 0, 'Modules de ligne', 'plaque', 0, [['plaque', 2, 's'], ['engrenage', 1, 's'], ['circuit', 1, 's'], ['vis', 4, 'v']]],
    ['module_ravitaillement', 'Module de ravitaillement', 'modules de ravitaillement', 0, 'Modules de ligne', 'plaque', 0, [['plaque', 2, 's'], ['helice', 1, 's'], ['circuit', 1, 's'], ['vis', 4, 'v']]],
    ['pompe', 'Pompe Gen I', 'pompes Gen I', 1, 'Équipements Gen I', 'plaque', 0, [['plaque', 1, 's'], ['helice', 1, 's'], ['engrenage', 1, 's'], ['cable_r', 2, 's'], ['fixation', 2, 'v']]],
    ['chaudiere', 'Chaudière Gen I', 'chaudières Gen I', 1, 'Équipements Gen I', 'plaque', 0, [['plaque', 3, 's'], ['poutre', 2, 's'], ['cable_r', 2, 's'], ['vis', 6, 'v']]],
    ['turbine', 'Turbine Gen I', 'turbines Gen I', 1, 'Équipements Gen I', 'plaque', 0, [['plaque', 1, 's'], ['helice', 3, 's'], ['barre', 1, 's'], ['rouleau_r', 2, 's'], ['fixation', 2, 'v']]],
    ['moteur_rail', 'Moteur rail', 'moteurs rail', 0, 'Train', 'plaque', 0, [['plaque', 5, 's'], ['engrenage', 4, 's'], ['rouleau_r', 2, 's'], ['circuit', 2, 's'], ['fixation', 4, 'v']]],
    ['wagon', 'Wagon', 'wagons', 0, 'Train', 'plaque', 0, [['plaque', 11, 's'], ['poutre', 4, 's'], ['disque', 4, 's'], ['fixation', 4, 'v']]],
    ['missile_1', 'Missile d’assaut I', 'missiles d’assaut I', 0, 'Raiders', 'plaque_r', 0, [['demi', 2, 's'], ['circuit', 1, 's']], { fluide: ['carburant', 10] }],
    ['missile_2', 'Missile d’assaut II', 'missiles d’assaut II', 0, 'Raiders', 'missile_1', 0, [['plaque_r', 1, 's'], ['circuit', 2, 's']]],
    ['contre_mesure_1', 'Contre-mesure I', 'contre-mesures I', 1, 'Raiders', 'plaque', 0, [['circuit', 1, 's'], ['cable_r', 1, 's']]],
    ['contre_mesure_2', 'Contre-mesure II', 'contre-mesures II', 1, 'Raiders', 'contre_mesure_1', 0, [['plaque', 1, 's'], ['circuit', 2, 's']]],
    ['m_tapis', 'Tapis (lot de 4)', 'lots de 4 tapis', 0, 'Machines des lignes', 'plaque', 0, [['plaque', 1, 's'], ['barre', 2, 's'], ['disque', 2, 's'], ['vis', 4, 'v']]],
    ['m_aiguilleur', 'Aiguilleur', 'aiguilleurs', 0, 'Machines des lignes', 'plaque', 0, [['engrenage', 1, 's'], ['circuit', 1, 's']]],
    ['coupeuse', 'Coupeuse', 'coupeuses', 1, 'Machines des lignes', 'plaque', 0, [['plaque', 1, 's'], ['engrenage', 1, 's'], ['circuit', 1, 's'], ['vis', 4, 'v']]],
    ['m_formeuse', 'Formeuse', 'formeuses', 1, 'Machines des lignes', 'plaque', 0, [['plaque', 2, 's'], ['poutre', 1, 's'], ['circuit', 1, 's'], ['fixation', 2, 'v']]],
    ['m_matrice', 'Matrice de Formeuse', 'matrices', 1, 'Machines des lignes', 'plaque', 0, [['barre', 2, 's']]],
    ['m_presse', 'Presse', 'presses', 1, 'Machines des lignes', 'plaque', 0, [['plaque', 3, 's'], ['poutre', 2, 's'], ['circuit', 1, 's'], ['fixation', 4, 'v']]],
    ['m_tourneuse', 'Tourneuse', 'tourneuses', 1, 'Machines des lignes', 'plaque', 0, [['disque', 1, 's'], ['engrenage', 1, 's'], ['circuit', 1, 's']]],
    ['m_empileuse', 'Empileuse', 'empileuses', 1, 'Machines des lignes', 'plaque', 0, [['plaque', 1, 's'], ['barre', 2, 's'], ['croisillon', 1, 's'], ['circuit', 1, 's']]],
    ['m_peintre', 'Peintre', 'peintres', 0, 'Machines des lignes', 'plaque', 0, [['helice', 1, 's'], ['cable_b', 1, 's'], ['circuit', 1, 's']]],
    ['m_pompe_bain', 'Pompe de bain', 'pompes de bain', 1, 'Machines des lignes', 'plaque', 0, [['helice', 1, 's'], ['circuit', 1, 's']]],
    ['m_poubelle', 'Poubelle', 'poubelles', 1, 'Machines des lignes', 'plaque', 0, [['plaque', 2, 's'], ['vis', 2, 'v']]],
    ['m_bras', 'Bras à vérin', 'bras à vérin', 0, 'Machines des lignes', 'plaque', 0, [['plaque', 1, 's'], ['barre', 2, 's'], ['faisceau', 1, 's'], ['circuit', 1, 's'], ['vis', 4, 'v']]],
    ['moule_disque', 'Moule disque', 'moules disque', 0, 'Moules de la Fonderie', 'plaque', 0, [['plaque', 1, 's'], ['disque', 1, 's'], ['fixation', 2, 'v']]],
    ['moule_carre', 'Moule carré', 'moules carrés', 0, 'Moules de la Fonderie', 'plaque', 0, [['plaque', 1, 's'], ['ecrou', 1, 's'], ['fixation', 2, 'v']]],
    ['moule_etoile', 'Moule étoile', 'moules étoile', 0, 'Moules de la Fonderie', 'plaque', 0, [['plaque', 1, 's'], ['croisillon', 1, 's'], ['fixation', 2, 'v']]],
    ['moule_moulin', 'Moule moulin', 'moules moulin', 0, 'Moules de la Fonderie', 'plaque', 0, [['plaque', 1, 's'], ['helice', 1, 's'], ['fixation', 2, 'v']]],
    // D398 : les Gen. II demandent leur plan : sans lui, la recette est fermée, même si on connaît la composition.
    ['pompe_g2', 'Pompe Gen II', 'pompes Gen II', 1, 'Équipements Gen II (plan)', 'pompe', 0, [['pompe', 2, 's'], ['plaque', 2, 's'], ['faisceau', 1, 's']], { plan: true }],
    ['chaudiere_g2', 'Chaudière Gen II', 'chaudières Gen II', 1, 'Équipements Gen II (plan)', 'chaudiere', 0, [['chaudiere', 2, 's'], ['plaque', 2, 's'], ['faisceau', 1, 's']], { plan: true }],
    ['turbine_g2', 'Turbine Gen II', 'turbines Gen II', 1, 'Équipements Gen II (plan)', 'turbine', 0, [['turbine', 2, 's'], ['plaque', 2, 's'], ['faisceau', 1, 's']], { plan: true }],
    // D397 : exemple d'une commande de marque (D393) : la même pompe, peinte aux couleurs de la marque. PROVISOIRE.
    ['pompe_bleue', 'Pompe Gen I bleue', 'pompes Gen I bleues', 1, 'Commandes de marques', 'plaque', 0, [['plaque', 1, 's'], ['helice', 1, 's'], ['engrenage', 1, 's'], ['cable_r', 2, 's'], ['fixation', 2, 'v']], { couleur: 'b' }],
  ];
  const A_PRODUITS = {};
  for (const [id, nom, pl, fem, cat, base, perce, autres, plus] of A_LISTE_P) {
    const fixes = []; for (const [t, n, l] of autres) for (let q = 0; q < n; q++) fixes.push([t, l === 'v' ? 'vis' : 'soudure']);
    A_PRODUITS[id] = { nom, pl, fem: !!fem, cat, cible: 6, base: perce ? 'plaque_percee' : base, brut: base, perce: !!perce, autres, fixes, entrees: [base, ...autres.map(a => a[0])], fluide: plus && plus.fluide, couleur: plus && plus.couleur, plan: !!(plus && plus.plan) };
  }
  const VISSE = t => t === 'vis' || t === 'fixation'; // ce que la Visseuse fixe ; la Soudeuse soude tout le reste
  const LIENS = { soudure: 'soudé', vis: 'vissé' };
  const A_CMDS = { P: 'Saisir', L: 'Lâcher', E: 'Allonger', T: 'Raccourcir', '+': 'Avancer sur le rail', '-': 'Reculer sur le rail' };
  const A_LONG_MAX = 2; // allongement : 0, 1 ou 2 → pince à 1, 2 ou 3 cases

  function aDepart(plan) {
    const S = { plan, pas: 0, objets: {}, bras: [], energie: 0, prod: 0, pieces: {}, livraisons: [], journal: [],
      erreur: null, erreurCase: null, fini: false, vues: new Set(), sorties: [], travaux: [] };
    for (const b of plan.bras) S.bras.push({ id: b.id, x: b.x, y: b.y, d: b.d, depart: b.depart || 0, e: b.e || 0, px: b.x, py: b.y, pe: b.e || 0, tenu: null, action: '' });
    for (const e of plan.entrees) S.vues.add(cle(e.x, e.y));
    S.vues.add(cle(plan.sortie.x, plan.sortie.y));
    return S;
  }
  const main = b => ({ x: b.x + DX[b.d] * (1 + b.e), y: b.y + DY[b.d] * (1 + b.e) });
  function aPrendre(S, x, y) {
    const k = cle(x, y), o = S.objets[k];
    if (!o) return null;
    for (let i = o.parts.length - 1; i > 0; i--) {
      if (!o.parts[i].fixe) { const p = o.parts.splice(i, 1)[0]; return { parts: [{ t: p.t, fixe: true }] }; }
    }
    delete S.objets[k]; return o;
  }
  function nomPart(t) {
    return t === 'plaque_percee' ? 'plaque percée' : A_PIECES[t] ? A_PIECES[t].nom.charAt(0).toLowerCase() + A_PIECES[t].nom.slice(1) : t;
  }
  const FEM = { plaque: 1, plaque_percee: 1, barre: 1, vis: 1, poutre: 1, helice: 1, plaque_r: 1, fixation: 1, contre_mesure_1: 1 };
  function lie(t, l) { return nomPart(t) + ' ' + LIENS[l] + (FEM[t] ? 'e' : ''); }
  // « 2 × câble bleu soudé » : les pièces identiques sont regroupées.
  const deFluide = pr => 'de ' + (pr.fluide ? pr.fluide[0] : 'carburant');
  function decrire(pr) { const plus = (pr.fluide ? ', ' + pr.fluide[1] + ' ' + deFluide(pr) : '') + (pr.couleur ? ', peinte en ' + A_COUL_NOM[pr.couleur] : ''); const n = {}; for (const [t, l] of pr.fixes) n[t + '|' + l] = (n[t + '|' + l] || 0) + 1; return [nomPart(pr.base) + ' dessous'].concat(Object.entries(n).map(([k, q]) => { const [t, l] = k.split('|'); return (q > 1 ? q + ' × ' : '') + lie(t, l); })).join(', ') + plus; }
  function aConforme(o, pr) {
    const voulu = [pr.base].concat(pr.fixes.map(x => x[0])).sort().join('+');
    if (o.parts.map(p => p.t).sort().join('+') !== voulu) return 'il faut ' + decrire(pr) + ' (reçu : ' + o.parts.map(p => nomPart(p.t)).join(', ') + ').';
    if (o.parts[0].t !== pr.base) return nomPart(pr.base) + ' doit être en dessous.';
    for (let i = 1; i < o.parts.length; i++) {
      const p = o.parts[i], lien = pr.fixes.find(x => x[0] === p.t)[1];
      if (!p.fixe) return nomPart(p.t) + ' pas fixé' + (FEM[p.t] ? 'e.' : '.');
      if (p.lien !== lien) return nomPart(p.t) + ' doit être ' + LIENS[lien] + (FEM[p.t] ? 'e.' : '.');
    }
    const qf = o.fluide ? o.fluide.q : 0, qv = pr.fluide ? pr.fluide[1] : 0;
    if (qf !== qv) return qv ? 'il faut ' + qv + ' ' + deFluide(pr) + ', ni plus ni moins (reçu : ' + qf + ').' : 'la pièce ne doit rien contenir.';
    if (pr.couleur && o.couleur !== pr.couleur) return 'il faut la peindre en ' + A_COUL_NOM[pr.couleur] + (o.couleur ? ' (reçue en ' + A_COUL_NOM[o.couleur] + ').' : '.');
    return null;
  }
  function stop(S, msg, x, y) { S.erreur = msg; S.erreurI = S.iCourant; S.erreurCase = x == null ? null : { x, y }; }
  const dedans = (p, x, y) => x >= 0 && y >= 0 && x < p.W && y < p.H;
  const ordreCases = (a, b) => { const [ax, ay] = a.split(',').map(Number), [bx, by] = b.split(',').map(Number); return ay - by || ax - bx; };
  function aPas(S) {
    if (S.fini || S.erreur) return;
    const p = S.plan, L = p.longueur, i = S.pas % L;
    S.iCourant = i; S.sorties = []; S.travaux = [];
    for (const k in S.objets) { S.objets[k].px = S.objets[k].x; S.objets[k].py = S.objets[k].y; }
    // 1. Les entrées se remplissent.
    for (const e of p.entrees) {
      const k = cle(e.x, e.y);
      if (!S.objets[k]) { S.objets[k] = { parts: [{ t: e.piece, fixe: true }], x: e.x, y: e.y, px: e.x, py: e.y }; S.pieces[e.piece] = (S.pieces[e.piece] || 0) + 1; }
    }
    // 2. Les bras exécutent leur ordre du pas.
    const bases = new Set(S.bras.map(b => cle(b.x, b.y)));
    for (const b of S.bras) {
      b.px = b.x; b.py = b.y; b.pe = b.e;
      // D1632 : un bras peut attendre quelques tours : les pièces qu'il reprend n'arrivent pas au premier.
      const cmd = S.pas < b.depart * L ? '' : (p.prog[b.id] || [])[i] || '';
      b.action = cmd;
      if (cmd === 'E') { if (b.e >= A_LONG_MAX) return stop(S, 'Le bras ' + b.id + ' est déjà allongé au maximum.', b.x, b.y); b.e++; }
      else if (cmd === 'T') { if (b.e <= 0) return stop(S, 'Le bras ' + b.id + ' est déjà raccourci.', b.x, b.y); b.e--; }
      else if (cmd === '+' || cmd === '-') {
        const r = p.grille[cle(b.x, b.y)];
        if (!r || r.k !== 'rail') return stop(S, 'Le bras ' + b.id + ' n’est pas sur un rail.', b.x, b.y);
        const s = cmd === '+' ? 1 : -1, nx = b.x + (r.d % 2 === 0 ? s : 0), ny = b.y + (r.d % 2 === 1 ? s : 0);
        const r2 = p.grille[cle(nx, ny)];
        if (!r2 || r2.k !== 'rail' || r2.d % 2 !== r.d % 2) return stop(S, 'Le rail du bras ' + b.id + ' s’arrête là.', b.x, b.y);
        if (bases.has(cle(nx, ny))) return stop(S, 'Deux bras se heurtent sur le rail.', nx, ny);
        bases.delete(cle(b.x, b.y)); b.x = nx; b.y = ny; bases.add(cle(nx, ny));
      }
      else if (cmd === 'P' && !b.tenu) { const h = main(b); b.tenu = aPrendre(S, h.x, h.y); }
      else if (cmd === 'L' && b.tenu) {
        const h = main(b), k = cle(h.x, h.y);
        if (bases.has(k)) return stop(S, 'Le bras ' + b.id + ' lâche sa pièce sur un autre bras.', h.x, h.y);
        S.vues.add(k);
        const sous = S.objets[k];
        if (sous) for (const q of b.tenu.parts) sous.parts.push({ t: q.t, fixe: false });
        else { S.objets[k] = b.tenu; Object.assign(b.tenu, { x: h.x, y: h.y, px: h.x, py: h.y }); }
        b.tenu = null;
      }
      S.vues.add(cle(b.x, b.y));
    }
    // 3. Collisions : pince hors du plateau, sur un bras, ou deux bras chargés au même endroit.
    const mains = {};
    for (const b of S.bras) {
      const h = main(b), k = cle(h.x, h.y);
      if (!dedans(p, h.x, h.y)) return stop(S, 'Le bras ' + b.id + ' sort de la ligne.', b.x, b.y);
      if (bases.has(k)) return stop(S, 'Le bras ' + b.id + ' heurte un autre bras.', h.x, h.y);
      if (b.tenu) { if (mains[k]) return stop(S, 'Deux bras chargés se heurtent.', h.x, h.y); mains[k] = 1; S.vues.add(k); }
    }
    // 4. Les outils travaillent seuls la pièce posée sur leur case.
    for (const k in p.grille) {
      const c = p.grille[k], o = S.objets[k];
      if (!o || !A_OUTILS_AUTO.includes(c.k)) continue;
      let fait = false;
      if (c.k === 'perceuse' && o.parts.length === 1 && o.parts[0].t === 'plaque') { o.parts[0].t = 'plaque_percee'; fait = true; }
      if (c.k === 'trefile' && o.parts.length === 1 && o.parts[0].t === 'barre') { o.parts[0].t = 'fil'; fait = true; }
      if (c.k === 'soudeuse') for (const q of o.parts) if (!q.fixe && !VISSE(q.t)) { q.fixe = true; q.lien = 'soudure'; fait = true; }
      if (c.k === 'visseuse') for (const q of o.parts) if (!q.fixe && VISSE(q.t)) { q.fixe = true; q.lien = 'vis'; fait = true; }
      if (c.k === 'remplisseuse') { const q = o.fluide ? o.fluide.q : 0; if (q < 20) { o.fluide = { t: 'carburant', q: q + 5 }; fait = true; } }
      if (c.k === 'peintre' && o.couleur !== (c.r || 'r')) { o.couleur = c.r || 'r'; fait = true; }
      if (fait) { S.energie += A_OUTILS[c.k].e; S.travaux.push({ k, outil: c.k }); S.journal.push({ pas: S.pas, i, outil: c.k }); }
    }
    // 5. Les tapis avancent d'une case.
    const fait = new Set();
    for (let passe = 0, encore = true; encore && passe < 40; passe++) {
      encore = false;
      // D1632 : de haut en bas puis de gauche à droite, comme le serveur (programmes.rs), qui rejoue le programme.
      for (const k of Object.keys(S.objets).sort(ordreCases)) {
        const c = p.grille[k], o = S.objets[k];
        if (!c || c.k !== 'tapis' || fait.has(o)) continue;
        const nx = o.x + DX[c.d], ny = o.y + DY[c.d], nk = cle(nx, ny);
        if (!dedans(p, nx, ny) || S.objets[nk] || bases.has(nk)) continue;
        if (p.entrees.some(e => e.x === nx && e.y === ny)) continue;
        delete S.objets[k]; o.x = nx; o.y = ny; S.objets[nk] = o; fait.add(o); S.vues.add(nk); encore = true;
      }
    }
    // 6. La sortie contrôle la pièce posée sur elle.
    const ks = cle(p.sortie.x, p.sortie.y), o = S.objets[ks];
    S.pas++;
    if (o) {
      const err = aConforme(o, A_PRODUITS[p.produit]);
      if (err) return stop(S, 'Pièce refusée à la sortie : ' + err, p.sortie.x, p.sortie.y);
      delete S.objets[ks]; S.prod++; S.sorties.push(o); S.livraisons.push(S.pas);
      if (S.prod >= A_PRODUITS[p.produit].cible) S.fini = true;
    }
  }
  function aMesuresPlan(plan) {
    let cout = 0, mw = 0;
    for (const k in plan.grille) { cout += A_OUTILS[plan.grille[k].k].cout; mw += A_OUTILS[plan.grille[k].k].mw; }
    cout += plan.bras.length * A_OUTILS.bras.cout; mw += plan.bras.length * A_OUTILS.bras.mw;
    return { cout, mw: Math.round(mw * 10) / 10, cpu: plan.bras.length * A_OUTILS.bras.cpu, nbBras: plan.bras.length, piecesParPiece: plan.entrees.reduce((t, e) => t + A_PIECES[e.piece].prix, 0) };
  }
  function aMesures(S) {
    const m = aMesuresPlan(S.plan), n = Math.max(1, S.prod);
    const vues = new Set(S.vues); for (const k in S.plan.grille) vues.add(k);
    const L = S.livraisons, rythme = L.length > 1 ? (L[L.length - 1] - L[0]) / (L.length - 1) : 0;
    // Énergie d'un stator en régime établi : ce que les outils ont dépensé entre la première et la dernière livraison.
    let ePiece = S.energie / n;
    if (L.length > 1) { let e = 0; for (const j of S.journal) if (j.pas >= L[0] && j.pas < L[L.length - 1]) e += A_OUTILS[j.outil].e; ePiece = e / (L.length - 1); }
    return Object.assign(m, { cycles: S.pas, surface: vues.size, energie: S.energie, energieParPiece: ePiece, rythme });
  }

  // D1632 : la recette de l'Assembleuse que le jeu ouvre (modèle de programmes.rs) devient un produit de la planche, et ses
  // programmes, des plans. `outils/essai-programmes.mjs` vérifie que la planche et le serveur comptent pareil.
  function aDuJeu(jeu) {
    const m = jeu.modele, [base, ...autres] = m.pieces;
    for (const p of m.pieces) A_PIECES[p.objet] = { nom: jeu.noms[p.objet], prix: 0 };
    A_PRODUITS[jeu.recette] = {
      nom: jeu.nom, pl: 'objets', cat: '', cible: jeu.essai, base: m.percee ? 'plaque_percee' : base.objet, brut: base.objet, perce: m.percee, autres: [],
      fixes: autres.flatMap(p => Array.from({ length: p.prises }, () => [p.objet, p.vissee ? 'vis' : 'soudure'])),
      entrees: m.pieces.map(p => p.objet), fluide: m.dose ? [m.vrac.map(o => jeu.noms[o].toLowerCase()).join(' et de '), m.dose] : undefined,
    };
  }
  function aDepuisJeu(jeu, taille, p) {
    const grille = {}, prog = {};
    for (const c of p.cases) grille[cle(c.x, c.y)] = { k: c.k, d: c.d };
    const bras = p.bras.map((b, i) => { const id = 'ABCDEFGH'[i]; prog[id] = [...b.ordres].map(o => o === '.' ? '' : o); return { id, x: b.x, y: b.y, d: b.d, e: 0, depart: b.depart }; });
    return { W: taille.W, H: taille.H, produit: jeu.recette, entrees: p.entrees.map((e, i) => ({ nom: String(i + 1), x: e.x, y: e.y, piece: jeu.modele.pieces[i].objet })), sortie: { x: p.sortie.x, y: p.sortie.y }, grille, bras, prog, longueur: p.longueur };
  }
  function aVersJeu(p) {
    const cases = Object.entries(p.grille).map(([q, c]) => { const [x, y] = xy(q); return { x, y, k: c.k, d: c.d }; }).sort((a, b) => a.y - b.y || a.x - b.x);
    const bras = p.bras.map(b => ({ x: b.x, y: b.y, d: b.d, depart: b.depart || 0, ordres: Array.from({ length: p.longueur }, (_, i) => (p.prog[b.id] || [])[i] || '.').join('') }));
    return { entrees: p.entrees.map(e => ({ x: e.x, y: e.y })), sortie: { x: p.sortie.x, y: p.sortie.y }, cases, bras, longueur: p.longueur };
  }

  const Moteur = { DX, DY, cle, xy, FAM, surTapis, estFluide, estAig, reglage2, cote, voiePont, lire, ecrire, NC, NR, NQ, GEO, geoDe, geoCode, canon, mode, couche, MOULES, formeMoule, normale, boite, memeForme, centrer, presser, marier, NQR, decaler, nbMetal, nbParts, FORMES, TEINTES, BAINS_BASE, melange, gravite, tourner, nomForme, fBains,
    rej, aRejet, rejetBranche, dimsF, refusMatrice, MATRICES, F_OUTILS, F_COMMANDES, F_MATIERES, F_TEST, QUARTS, CUBES, CUBES_LINGOT, NOM_OBJ, reglage, fRegler, fSec, fDansPlan, fPoser, fRetirer, fDeplacer, fVerifier, fAvis, fOutils, fDepart, fPas, fCase, fMesures, fMesuresPlan,
    A_OUTILS, A_OUTILS_AUTO, A_PIECES, A_PRODUITS, A_LISTE_P, A_COULEURS, A_COUL_NOM, A_CMDS, decrire, lie, A_LONG_MAX, aDepart, aPas, aMesures, aMesuresPlan, aDuJeu, aDepuisJeu, aVersJeu, main, nomPart };
  if (typeof module !== 'undefined' && module.exports) module.exports = Moteur;
  else racine.Moteur = Moteur;
})(typeof window !== 'undefined' ? window : globalThis);
