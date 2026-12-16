// Lignes d'exemple des deux mini-jeux (chargées par la page et par les essais Node).
// Elles servent aussi de repères dans les mesures.
(function (racine) {
  'use strict';
  const M = typeof module !== 'undefined' && module.exports ? require('./moteur.js') : racine.Moteur;
  const E = 0, S = 1, O = 2, N = 3;
  const ligne = (x0, x1, y, k, d) => { const r = []; for (let x = x0; x <= x1; x++) r.push([x, y, k, d]); return r; };

  // ── Façonneuse : grille 16 × 12 ; entrée (0, 4) vers l'est et sortie (15, 4) par défaut, toutes deux déplaçables (D348).
  const F = { W: 15, H: 14, entree: { x: 0, y: 7, d: 0 }, sortie: { x: 14, y: 7 }, mat: 'fer' }; // v9 : 12 rangées, la vue à 35° tasse le sol
  function fPlan(liste, sortie) {
    const plan = { ...F, sortie: sortie || F.sortie, grille: {} };
    for (const [x, y, k, d, mx, m2, sc] of liste) { const err = M.fPoser(plan, x, y, k, d || 0, mx, m2, sc); if (err) throw new Error(x + ',' + y + ' ' + k + ' : ' + err); }
    return plan.grille;
  }
  const faconneuse = {
    // v18 : chaque moule donne 16 cubes (D387) ; Coupeuse, Tourneuse, Empileuse et Peintre ont des réglages (D388).
    // Le tuto : Coupeuse Gen. 1 (garder l'est), la moitié ouest du lingot en débris (D381).
    // v21 (D391) : une plaque fait 8 de long, 4 de large, 1 de haut (32 cubes) : deux lingots. Plusieurs façons, selon les machines.
    plaques_presse: { nom: 'Plaques · Presse puis marier', court: 'Presse', commande: 'plaque', sortie: { x: 4, y: 7 },
      note: 'La Presse étale chaque lingot en largeur (4 × 4 × 1) ; l’Empileuse en garde un, puis marie le suivant à son bout : une plaque pour deux lingots, rien de perdu.',
      grille: fPlan([[1, 7, 'presse', E, 'largeur'], [2, 7, 'empileuse', E, 'marier'], [3, 7, 'tapis', E]], { x: 4, y: 7 }) },
    plaques_marier: { nom: 'Plaques · marier puis Presse', court: 'Marier', commande: 'plaque', sortie: { x: 4, y: 7 },
      note: 'L’Empileuse marie deux lingots bout à bout (8 × 2 × 2), puis la Presse écrase l’étage du haut en largeur : 8 × 4 × 1. Rien de perdu.',
      grille: fPlan([[1, 7, 'empileuse', E, 'marier'], [2, 7, 'presse', E, 'largeur'], [3, 7, 'tapis', E]], { x: 4, y: 7 }) },
    plaques_tranche: { nom: 'Plaques · couper dans la tranche', court: 'Tranche', commande: 'plaque', sortie: { x: 6, y: 7 },
      note: 'Sans Presse : marier deux lingots, les dépiler (couper dans la tranche : deux 8 × 2 × 1), puis remarier les deux moitiés côte à côte (Empileuse Gen. 2).',
      grille: fPlan([[1, 7, 'empileuse', E, 'marier'], [2, 7, 'empileuse', E, 'depiler', null, 'd'], [3, 7, 'tapis', E], [2, 8, 'tapis', E], [3, 8, 'tapis', N], [4, 7, 'empileuse2', E, 'marier_l'], [5, 7, 'tapis', E]], { x: 6, y: 7 }) },
    barres_g1: { nom: 'Barres · Gen. 1', court: 'Gen. 1', commande: 'barre', sortie: { x: 4, y: 7 },
      note: 'La Coupeuse Gen. 1 réglée sur « garder le nord », puis dépiler : deux barres par lingot, la moitié en débris.',
      grille: fPlan([[1, 7, 'coupeuse', E, 'nord'], [2, 7, 'empileuse', E, 'depiler', null, 'd'], [3, 7, 'tapis', E], [2, 8, 'tapis', E], [3, 8, 'tapis', N]], { x: 4, y: 7 }) },
    barres_g2: { nom: 'Barres · Gen. 2', court: 'Gen. 2', commande: 'barre', sortie: { x: 5, y: 7 },
      note: 'La même Coupeuse Gen. 2, réglée sur « nord | sud » : quatre barres par lingot, rien de perdu.',
      grille: fPlan([[1, 7, 'coupeuse2', E, 'ns'], [2, 7, 'tapis', E], [2, 8, 'tapis', N], [3, 7, 'empileuse', E, 'depiler', null, 'd'], [4, 7, 'tapis', E], [3, 8, 'tapis', E], [4, 8, 'tapis', N]], { x: 5, y: 7 }) },
    fils: { nom: 'Fils de cuivre', court: 'Fils', commande: 'fil', sortie: { x: 5, y: 7 },
      note: 'Un lingot de cuivre, coupé nord | sud puis dépilé : quatre fils, rien de perdu.',
      grille: fPlan([[1, 7, 'coupeuse2', E, 'ns'], [2, 7, 'tapis', E], [2, 8, 'tapis', N], [3, 7, 'empileuse', E, 'depiler', null, 'd'], [4, 7, 'tapis', E], [3, 8, 'tapis', E], [4, 8, 'tapis', N]], { x: 5, y: 7 }) },
    vis_g1: { nom: 'Vis · Gen. 1', court: 'Gen. 1', commande: 'vis', sortie: { x: 9, y: 7 },
      note: 'Deux Coupeuses Gen. 1 (est, puis nord), dépiler, recentrer, recouper, poser sur un tenon : deux vis par lingot, presque tout en débris.',
      grille: fPlan([[1, 7, 'coupeuse', E, 'est'], [2, 7, 'coupeuse', E, 'nord'], [3, 7, 'empileuse', E, 'depiler', null, 'd'], [4, 7, 'tapis', E], [3, 8, 'tapis', E], [4, 8, 'tapis', N],
        [5, 7, 'tourneuse2', E, 'centre'], [6, 7, 'coupeuse', E, 'est'], [7, 7, 'empileuse2', E, 'tenons'], [8, 7, 'tapis', E]], { x: 9, y: 7 }) },
    vis_g2: { nom: 'Vis · Gen. 2', court: 'Gen. 2', commande: 'vis', sortie: { x: 12, y: 7 },
      note: 'Les mêmes gestes avec des Coupeuses Gen. 2, chaque fois les deux moitiés sur la même ligne : seize vis par lingot, rien de perdu.',
      grille: fPlan([[1, 7, 'coupeuse2', E, 'oe'], [2, 7, 'tapis', E], [2, 8, 'tapis', N], [3, 7, 'coupeuse2', E, 'ns'], [4, 7, 'tapis', E], [4, 8, 'tapis', N], [5, 7, 'empileuse', E, 'depiler', null, 'd'], [6, 7, 'tapis', E], [5, 8, 'tapis', E], [6, 8, 'tapis', N],
        [7, 7, 'tourneuse2', E, 'centre'], [8, 7, 'coupeuse2', E, 'oe'], [9, 7, 'tapis', E], [9, 8, 'tapis', N], [10, 7, 'empileuse2', E, 'tenons'], [11, 7, 'tapis', E]], { x: 12, y: 7 }) },
    disques: { nom: 'Disques', court: 'Disques', commande: 'disque', moule: 'disque', sortie: { x: 3, y: 7 },
      note: 'La Fonderie coule un disque (8 secteurs × 2 étages, 16 cubes) : il suffit de le dépiler. Deux disques, rien de perdu.',
      grille: fPlan([[1, 7, 'empileuse', E, 'depiler', null, 'd'], [2, 7, 'tapis', E], [1, 8, 'tapis', E], [2, 8, 'tapis', N]], { x: 3, y: 7 }) },
    demi_g1: { nom: 'Demi-disques · Gen. 1', court: 'Gen. 1', commande: 'demi', moule: 'disque', sortie: { x: 3, y: 7 },
      note: 'La Coupeuse Gen. 1 garde la moitié est du disque : un demi-disque par coulée, la moitié en débris.',
      grille: fPlan([[1, 7, 'coupeuse', E, 'est'], [2, 7, 'tapis', E]], { x: 3, y: 7 }) },
    demi_g2: { nom: 'Demi-disques · Gen. 2', court: 'Gen. 2', commande: 'demi', moule: 'disque', sortie: { x: 3, y: 7 },
      note: 'La Coupeuse Gen. 2 garde les deux moitiés : la sortie prend un demi-disque dans n’importe quel sens. Rien de perdu.',
      grille: fPlan([[1, 7, 'coupeuse2', E, 'oe'], [2, 7, 'tapis', E], [2, 8, 'tapis', N]], { x: 3, y: 7 }) },
    helices: { nom: 'Hélices de cuivre', court: 'Hélices', commande: 'helice', moule: 'moulin', sortie: { x: 3, y: 7 },
      note: 'Le moule « moulin » en cuivre, dépilé : deux hélices, rien de perdu.',
      grille: fPlan([[1, 7, 'empileuse', E, 'depiler', null, 'd'], [2, 7, 'tapis', E], [1, 8, 'tapis', E], [2, 8, 'tapis', N]], { x: 3, y: 7 }) },
    // v19 (D389) : la Formeuse presse le lingot dans sa matrice ; en Gen. 2 le reste sort sur le côté.
    // v23 (D394) : une pièce au moins où chaque moule est le meilleur départ
    cables_bleus: { nom: 'Câbles bleus', court: 'Bleus', commande: 'cable_b', sortie: { x: 7, y: 7 },
      note: 'Les fils de cuivre de la Coupeuse Gen. 2, puis un Peintre nourri par une pompe bleue (un tuyau sur son côté nord).',
      grille: fPlan([[1, 7, 'coupeuse2', E, 'ns'], [2, 7, 'tapis', E], [2, 8, 'tapis', N], [3, 7, 'empileuse', E, 'depiler', null, 'd'], [4, 7, 'tapis', E], [3, 8, 'tapis', E], [4, 8, 'tapis', N], [5, 7, 'peintre', E, 'dessus'], [6, 7, 'tapis', E], [5, 6, 'tuyau', E], [5, 5, 'pompe', E, 'b']], { x: 7, y: 7 }) },
    cables_rouges: { nom: 'Câbles rouges', court: 'Rouges', commande: 'cable_r', sortie: { x: 7, y: 7 },
      note: 'Les mêmes fils, peints par une pompe rouge.',
      grille: fPlan([[1, 7, 'coupeuse2', E, 'ns'], [2, 7, 'tapis', E], [2, 8, 'tapis', N], [3, 7, 'empileuse', E, 'depiler', null, 'd'], [4, 7, 'tapis', E], [3, 8, 'tapis', E], [4, 8, 'tapis', N], [5, 7, 'peintre', E, 'dessus'], [6, 7, 'tapis', E], [5, 6, 'tuyau', E], [5, 5, 'pompe', E, 'r']], { x: 7, y: 7 }) },
    poutres: { nom: 'Poutres', court: 'Poutres', commande: 'poutre', sortie: { x: 7, y: 7 },
      note: 'La Presse étale le lingot en longueur (8 × 2 × 1), la Coupeuse Gen. 2 le coupe nord | sud, la Tourneuse recentre chaque moitié, l’Empileuse les empile : une poutre 8 × 1 × 2 par lingot, rien de perdu.',
      grille: fPlan([[1, 7, 'presse', E, 'longueur'], [2, 7, 'coupeuse2', E, 'ns'], [3, 7, 'tapis', E], [3, 8, 'tapis', N], [4, 7, 'tourneuse2', E, 'centre'], [5, 7, 'empileuse', E, 'empiler'], [6, 7, 'tapis', E]], { x: 7, y: 7 }) },
    engrenages: { nom: 'Engrenages', court: 'Engrenages', commande: 'engrenage', moule: 'disque', sortie: { x: 3, y: 7 },
      note: 'Le moule « disque » : la Formeuse Gen. 2 (matrice Engrenage) presse le disque et ses 4 dents ; les 4 cubes de reste vont à la poubelle. Depuis une étoile ou un lingot, l’engrenage sortirait en étoile ou carré : la sortie le refuse.',
      grille: fPlan([[1, 7, 'formeuse2', E, 'engrenage', null, 'd'], [2, 7, 'tapis', E], [1, 8, 'poubelle', E]], { x: 3, y: 7 }) },
    rouleaux_bleus: { nom: 'Rouleaux de câble bleu', court: 'Bleus', commande: 'rouleau_b', moule: 'disque', sortie: { x: 3, y: 7 },
      note: 'Le moule « disque » en cuivre, tel quel, peint tout entier par un Peintre Gen. 2 nourri par une pompe bleue.',
      grille: fPlan([[1, 7, 'peintre2', E, 'tout'], [2, 7, 'tapis', E], [1, 6, 'tuyau', E], [1, 5, 'pompe', E, 'b']], { x: 3, y: 7 }) },
    rouleaux_rouges: { nom: 'Rouleaux de câble rouge', court: 'Rouges', commande: 'rouleau_r', moule: 'disque', sortie: { x: 3, y: 7 },
      note: 'Le même, avec une pompe rouge.',
      grille: fPlan([[1, 7, 'peintre2', E, 'tout'], [2, 7, 'tapis', E], [1, 6, 'tuyau', E], [1, 5, 'pompe', E, 'r']], { x: 3, y: 7 }) },
    ecrous: { nom: 'Écrous', court: 'Écrous', commande: 'ecrou', moule: 'carre', sortie: { x: 3, y: 7 },
      note: 'Le moule « carré » (8 secteurs carrés × 2), dépilé : deux écrous, rien de perdu.',
      grille: fPlan([[1, 7, 'empileuse', E, 'depiler', null, 'd'], [2, 7, 'tapis', E], [1, 8, 'tapis', E], [2, 8, 'tapis', N]], { x: 3, y: 7 }) },
    croisillons: { nom: 'Croisillons', court: 'Croisillons', commande: 'croisillon', moule: 'etoile', sortie: { x: 4, y: 7 },
      note: 'Le moule « étoile » : la Formeuse Gen. 2 (matrice Croisillon) presse une branche sur deux ; le reste, sur le côté, est un croisillon tourné d’un huitième. Deux par coulée, rien de perdu.',
      grille: fPlan([[1, 7, 'formeuse2', E, 'croisillon', null, 'd'], [2, 7, 'tapis', E], [3, 7, 'tapis', E], [1, 8, 'tapis', E], [2, 8, 'tapis', E], [3, 8, 'tapis', N]], { x: 4, y: 7 }) },
    plaques_rouges: { nom: 'Plaques rouges', court: 'Rouges', commande: 'plaque_r', sortie: { x: 5, y: 7 },
      note: 'Deux lingots mariés puis pressés, puis un Peintre nourri par une pompe rouge (un tuyau sur son côté nord).',
      grille: fPlan([[1, 7, 'empileuse', E, 'marier'], [2, 7, 'presse', E, 'largeur'], [3, 7, 'peintre', E, 'dessus'], [4, 7, 'tapis', E], [3, 6, 'tuyau', E], [3, 5, 'pompe', E, 'r']], { x: 5, y: 7 }) },
    disques_jaunes: { nom: 'Disques jaunes', court: 'Jaunes', commande: 'disque_j', moule: 'disque', sortie: { x: 5, y: 7 },
      note: 'Disques de cuivre dépilés, puis un Peintre. Le jaune n’existe pas en pompe : un Mélangeur reçoit le rouge et le vert par ses côtés et rend du jaune.',
      grille: fPlan([[1, 7, 'empileuse', E, 'depiler', null, 'd'], [2, 7, 'tapis', E], [1, 8, 'tapis', E], [2, 8, 'tapis', N], [3, 7, 'peintre', E, 'dessus'], [4, 7, 'tapis', E],
        [3, 6, 'melangeur', S], [2, 6, 'pompe', E, 'r'], [4, 6, 'pompe', E, 'g']], { x: 5, y: 7 }) },
  };



  // ── Assembleuse : grille 12 × 8, entrées 1 (0, 2), 2 (0, 4), 3 (0, 6), sortie en (11, 3).
  const A = { W: 12, H: 8, sortie: { x: 11, y: 3 } };
  const entrees = (a, b, c) => [
    { nom: '1', x: 0, y: 2, piece: a }, { nom: '2', x: 0, y: 4, piece: b }, { nom: '3', x: 0, y: 6, piece: c }];
  function aGrille(liste) { const r = {}; for (const [x, y, k, d, rg] of liste) r[x + ',' + y] = rg ? { k, d: d || 0, r: rg } : { k, d: d || 0 }; return r; }
  const base = (fil) => [
    ...ligne(2, 8, 1, 'rail', E),
    [0, 2, 'tapis', E], [1, 2, 'tapis', E], [2, 2, 'perceuse'],
    ...ligne(0, 3, 4, 'tapis', E), ...(fil ? [] : [[4, 4, 'trefile']]),
    [4, 3, 'soudeuse'], [6, 3, 'visseuse'],
    ...ligne(0, 5, 6, 'tapis', E), [6, 6, 'tapis', N], [6, 5, 'tapis', N],
    ...ligne(8, 10, 3, 'tapis', E),
  ];
  function prog(L, pistes) {
    const r = {};
    for (const id in pistes) { const a = new Array(L).fill(''); for (const [i, c] of pistes[id]) a[i] = c; r[id] = a; }
    return r;
  }
  // Un bras seul fait tout, l'un après l'autre (le tour commence par 3 pas d'attente de la première plaque).
  const seul = [[3, 'P'], [4, '+'], [5, '+'], [6, 'E'], [7, 'L'], [8, 'E'], [9, 'P'], [10, 'T'], [11, 'L'], [12, 'P'],
    [13, '+'], [14, '+'], [15, 'L'], [16, 'E'], [17, 'P'], [18, 'T'], [19, 'L'], [20, 'P'], [21, '+'], [22, '+'], [23, 'L'],
    [24, 'T'], [25, '-'], [26, '-'], [27, '-'], [28, '-'], [29, '-'], [30, '-']];
  // Bobine et support : une pièce de base et deux pièces fixées dessus, une de chaque entrée (2 et 3).
  const deuxPieces = (outilArrivee, outilTravail) => [
    ...ligne(2, 8, 1, 'rail', E),
    [0, 2, 'tapis', E], [1, 2, 'tapis', E], ...(outilArrivee ? [[2, 2, outilArrivee]] : []),
    ...ligne(0, 3, 4, 'tapis', E), [4, 3, outilTravail],
    ...ligne(0, 5, 6, 'tapis', E), [6, 6, 'tapis', N], [6, 5, 'tapis', N],
    ...ligne(8, 10, 3, 'tapis', E),
  ];
  const deux = decal => [[2, 'P'], [3, '+'], [4, '+'], [5, 'E'], [6, 'L'], [7, 'E'], [8, 'P'], [9, 'T'], [10, 'L'], [11, '+'], [12, '+'],
    [13, 'E'], [14, 'P'], [15, 'T'], [16, '-'], [17, '-'], [18, 'L'], [19, 'P'], [20, '+'], [21, '+'], [22, '+'], [23, '+'], [24, 'L'],
    [25, 'T'], [26, '-'], [27, '-'], [28, '-'], [29, '-'], [30, '-'], [31, '-']].map(([i, c]) => [i + decal, c]);
  // D395 : un montage d'Assembleuse généré depuis sa recette. La pièce de base arrive par l'entrée 1 (à gauche), percée ou non ;
  // les autres entrées arrivent par le bas, une colonne chacune. Un bras sur rail pose la base sur la Soudeuse, y soude les
  // pièces, la porte à la Visseuse, y visse vis et fixations, puis la pose sur le tapis de la sortie.
  const COLS = [3, 5, 7, 8, 9];
  function montageA(produit, perce, autres, note, nom, court, base = 'plaque', plus = {}) {
    // autres : [[pièce, combien, 's' | 'v'], …], une entrée par ligne
    const grille = [...ligne(1, 10, 1, 'rail', E), [0, 2, 'tapis', E], [1, 2, 'tapis', E], ...(perce ? [[2, 2, 'perceuse']] : []),
      [4, 3, 'soudeuse'], [6, 3, 'visseuse'], ...ligne(8, 10, 3, 'tapis', E), ...(plus.couleur ? [[5, 3, 'peintre', 0, plus.couleur]] : []), ...(plus.fluide ? [[7, 3, 'remplisseuse']] : [])];
    const ents = [{ nom: '1', x: 0, y: 2, piece: base }];
    autres.forEach(([t], k) => { const x = COLS[k]; ents.push({ nom: String(k + 2), x, y: 7, piece: t }); grille.push([x, 7, 'tapis', N], [x, 6, 'tapis', N], [x, 5, 'tapis', N]); });
    const c = ['', '', '']; let x = 2, e = 0;
    const va = (tx, te) => { while (e < te) { c.push('E'); e++; } while (e > te) { c.push('T'); e--; } while (x < tx) { c.push('+'); x++; } while (x > tx) { c.push('-'); x--; } };
    c.push('P'); va(4, 1); c.push('L');
    autres.forEach(([, n, l], k) => { if (l === 's') for (let q = 0; q < n; q++) { va(COLS[k], 2); c.push('P'); va(4, 1); c.push('L'); } });
    if (plus.couleur) { c.push('P'); va(5, 1); c.push('L'); } // le Peintre peint la pièce le pas où elle arrive
    c.push('P'); va(6, 1); c.push('L');
    autres.forEach(([, n, l], k) => { if (l === 'v') for (let q = 0; q < n; q++) { va(COLS[k], 2); c.push('P'); va(6, 1); c.push('L'); } });
    if (plus.fluide) { c.push('P'); va(7, 1); c.push('L'); for (let q = 5; q < plus.fluide[1]; q += 5) c.push(''); } // 5 de carburant par pas : la dose exacte
    c.push('P'); va(8, 1); c.push('L'); va(2, 0);
    const L = c.length;
    return { produit, nom, court, note: note + ' ' + L + ' pas par pièce.', entrees: ents, longueur: L, grille: aGrille(grille),
      bras: [{ id: 'A', x: 2, y: 1, d: S, e: 0 }], prog: prog(L, { A: c.map((q, n) => [n, q]).filter(([, q]) => q) }) };
  }
  // D396 : un montage par produit de la liste, généré depuis sa recette (racine.Moteur ou require, selon le cas).
  const MO = typeof module !== 'undefined' && module.exports ? require('./moteur.js') : racine.Moteur;
  const NOTES_A = { circuit: 'La plaque est percée à l’arrivée ; le bras y soude deux câbles bleus, puis y visse deux vis :' };
  const assembleuse = {};
  for (const [id, nom, , , , base, perce, autres] of MO.A_LISTE_P) {
    const note = NOTES_A[id] || MO.decrire(MO.A_PRODUITS[id]).replace(/^./, c => c.toUpperCase()) + ' :';
    const pr = MO.A_PRODUITS[id];
    assembleuse[id === 'circuit' ? 'seul' : id] = montageA(id, perce, autres, note, nom + ' · un bras', nom, base, { fluide: pr.fluide, couleur: pr.couleur });
  }


  const Exemples = { F, A, faconneuse, assembleuse };
  if (typeof module !== 'undefined' && module.exports) module.exports = Exemples;
  else racine.Exemples = Exemples;
})(typeof window !== 'undefined' ? window : globalThis);
