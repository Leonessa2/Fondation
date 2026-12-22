// D1525 : l'éditeur de la Façonneuse pour une épreuve de l'Ordre des Bénédictrices. Il se charge avant `montage.js` : il
// réduit le plateau (`window.Exemples.F`) et pose `window.EPREUVE`, que `montage.js` appelle à quelques endroits. La page
// du jeu (MontageEpreuve.svelte) donne l'épreuve dans `window.__faconneuse.epreuve` : { fiche, etat, metal, moule, t }.
// Sur ordinateur, la planche de la Façonneuse, le plateau agrandi, trois médailles en direct à la place des mesures. Au
// doigt, le plateau vu de dessus, en cases carrées, avec ses machines dessous (la vue à 35° écrase trop les cases).
'use strict';
(function () {
  const J = window.JEU, E = J && J.epreuve;
  if (!E) return;
  const T = E.t, fiche = E.fiche, [W, H] = fiche.plateau, milieu = Math.floor(H / 2);
  Object.assign(window.Exemples.F, { W, H, entree: { x: 0, y: milieu, d: 0 }, sortie: { x: W - 1, y: milieu } });
  document.documentElement.classList.add('epreuve');

  let env = null, etat = E.etat, doigt = null;
  const remplir = (t, v) => t.replace(/\{(\w+)\}/g, (_, c) => v[c]);
  const pct = v => Math.round(v * 100).toLocaleString('fr-FR') + ' %';
  const ICONES = {
    cycles: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><circle cx="12" cy="13.5" r="7.5"/><path d="M12 9v4.5l3 2M9.5 2.8h5M12 2.8V6"/></svg>',
    perte: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/><path d="M4 7.5l8 4.5 8-4.5M12 12v9"/></svg>',
    cases: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><path d="M9 9h6v6H9z"/><path d="M3 8V3h5M21 8V3h-5M3 16v5h5M21 16v5h-5" stroke-linecap="round"/></svg>',
  };
  const MEDAILLES = [
    { cle: 'cycles', nom: T.rapide, cible: fiche.cycles, dit: v => remplir(T.cycles, { n: v }), de: P => P.S.tick },
    { cle: 'perte', nom: T.sans_perte, cible: fiche.perte, dit: v => remplir(T.perte, { n: pct(v) }), de: P => P.m.perte },
    { cle: 'cases', nom: T.compacte, cible: fiche.cases, dit: v => remplir(T.cases, { n: v }), de: P => P.m.surface },
  ];
  const tient = (m, v) => v <= m.cible + 1e-9;
  const objectif = m => remplir(m.cible === 0 ? T.zero : T.au_plus, { v: m.dit(m.cible) });

  /** Les trois médailles : gagnées, tenues par le montage posé, ou encore loin. */
  function tuiles(boite) {
    const P = env.FJ.prev, bon = P && P.S.fini && P.S.conforme;
    boite.innerHTML = MEDAILLES.map(m => {
      const v = bon ? m.de(P) : null, ici = bon && tient(m, v), acquise = !!etat && tient(m, etat[m.cle]);
      const mot = acquise ? T.gagnee : ici ? T.tenue : objectif(m);
      return `<div class="ep-med${acquise ? ' acquise' : ''}${ici ? ' ici' : ''}" title="${m.nom} : ${objectif(m)}"><span class="ep-ico">${ICONES[m.cle]}</span>`
        + `<span class="k">${m.nom}</span><b>${v == null ? '—' : m.dit(v)}</b><small>${acquise && !ici ? T.gagnee + ' · ' + objectif(m) : mot}</small></div>`;
    }).join('');
  }

  // Le montage en cours reste dans ce navigateur : une page fermée par erreur ne fait rien perdre.
  const CLE = 'fondation.epreuve.' + fiche.piece, dedans = q => q && q.x >= 0 && q.y >= 0 && q.x < W && q.y < H;
  function brouillon() {
    try {
      const b = JSON.parse(localStorage.getItem(CLE));
      return b && dedans(b.entree) && dedans(b.sortie) && Object.keys(b.grille).every(k => { const [x, y] = k.split(',').map(Number); return dedans({ x, y }); }) ? b : null;
    } catch (e) { return null; }
  }
  function garderBrouillon() {
    const { grille, entree, sortie } = env.FJ.plan;
    try { if (Object.keys(grille).length) localStorage.setItem(CLE, JSON.stringify({ grille, entree, sortie })); else localStorage.removeItem(CLE); } catch (e) { /* navigateur sans mémoire */ }
  }

  const EP = {
    /** Le métal, le moule et la pièce sont ceux de l'épreuve. Le brouillon revient sur le plateau, sinon le dernier montage présenté. */
    ligne(l) {
      const b = brouillon();
      if (!J.sauve) { Object.assign(l, { cmd: fiche.piece, mat: E.metal, etape: 2 }); l.entree.moule = E.moule; }
      if (b) Object.assign(l, { grille: b.grille, entree: { ...b.entree, moule: E.moule }, sortie: b.sortie });
    },
    manque: nom => remplir(T.manque, { machine: nom.toLowerCase() }),
    entete: { titre: T.titre, retour: T.retour, presenter: T.presenter, puces: { deja: T.presente, ok: T.pret, non: T.non_valide } },
    /** Ce que l'épreuve impose : la pièce ne se choisit pas ; l'entrée tourne d'un quart à chaque clic. */
    impose(quoi) {
      const FJ = env.FJ;
      FJ.sel = null;
      if (quoi === 'entree') { FJ.noter(); FJ.plan.entree = { ...FJ.plan.entree, d: (FJ.plan.entree.d + 1) % 4 }; FJ.change(); }
      else env.flash('f-bandeau', T.impose);
    },
    brancher(e) {
      env = e;
      const { $, el, FJ } = env;
      if (J.tactile) { doigt = pageAuDoigt(); return; }
      for (const id of ['f-ex', 'f-chemins']) { $(id).hidden = true; $(id).previousElementSibling.hidden = true; }
      $('f-aide').hidden = true;
      const ordre = el('div', 'ep-ordre', `<p>${E.mot}</p><small>${T.voix}</small>`);
      $('f-chemins').after(ordre);
      // Le plateau, petit, prend toute la place libre entre la barre d'outils et le test.
      const p = $('f-plateau'), l = p.offsetWidth, h = p.offsetHeight, z = Math.min(1240 / l, 730 / h, 1.8);
      p.style.transform = 'scale(' + z + ')'; p.style.left = 268 + (1296 - l) / 2 + 'px'; p.style.top = 50 + (760 - h) / 2 + 'px';
      p.style.setProperty('--ep-z', z);
      $('f-fond').hidden = true;
      FJ.vitesse = 4;
    },
    /** La fiche d'une machine se tient sous elle, sinon au-dessus (le bandeau y passe), toujours entre les outils et le test. */
    place(pop, poser) {
      const h = env.$('f-outils').getBoundingClientRect().bottom + 6, b = document.querySelector('.barre-test').getBoundingClientRect().top - 6;
      const deborde = d => { poser(d); const r = pop.getBoundingClientRect(); return Math.max(0, h - r.top) + Math.max(0, r.bottom - b); };
      pop.classList.remove('cote');
      if (deborde(true) === 0 || deborde(false) === 0) return;
      // Ni dessous ni dessus : à côté de la machine, dans la hauteur libre.
      const zone = env.$('f-outils').getBoundingClientRect(), r = pop.getBoundingClientRect(), cx = r.left + r.width / 2, ecart = r.width / 2 + env.$('f-plateau').getBoundingClientRect().width / W * .75;
      const bouge = (prop, cible, bord) => { const v = parseFloat(pop.style[prop]), a = pop.getBoundingClientRect()[bord]; pop.style[prop] = v + 100 + 'px'; const k = (pop.getBoundingClientRect()[bord] - a) / 100; pop.style[prop] = v + (cible - a) / k + 'px'; };
      bouge('left', cx + ecart + r.width / 2 <= zone.right ? cx + ecart - r.width / 2 : cx - ecart - r.width / 2, 'left');
      bouge('top', Math.max(h, Math.min(b - r.height, r.top + r.height * .35)), 'top');
      pop.classList.add('cote');
    },
    /** Après chaque changement : les médailles, et le bandeau d'un plateau vide. */
    maj() {
      if (!env) return;
      garderBrouillon();
      if (doigt) return doigt.maj();
      tuiles(env.$('f-cmp'));
      const b = env.$('f-bandeau');
      if (!Object.keys(env.FJ.plan.grille).length) { b.hidden = false; b.className = 'bandeau attente'; b.textContent = T.vide; }
    },
    construit() { if (doigt) doigt.construit(); },
    choisi() { if (doigt) doigt.construit(); },
    flash(t) { if (!doigt) return false; doigt.dire(t); return true; },
    dessine(t) { if (!doigt) return false; doigt.dessine(t); return true; },
    presente(r) { etat = r.etat || etat; EP.maj(); },
  };
  window.EPREUVE = EP;

  // ───────── Au doigt ─────────
  function pageAuDoigt() {
    const { M, FJ, $, el, ICO } = env, DX = M.DX, DY = M.DY;
    document.documentElement.classList.add('tactile-jeu');
    const page = el('div', 'dt'), zone = el('div', 'dt-zone'), can = el('canvas', 'dt-plateau'), cote = el('div', 'dt-cote');
    const mot = el('p', 'dt-mot'), meds = el('div', 'dt-meds'), bas = el('div', 'dt-bas'), act = el('div', 'dt-act');
    zone.appendChild(can); cote.append(meds, mot, bas, act); page.append(zone, cote, $('toast')); document.body.appendChild(page);
    FJ.vitesse = 4;
    const ctx = can.getContext('2d');
    let S = 40, dit = null, glisse = null;
    function taille() {
      const large = innerWidth > innerHeight, l = large ? innerWidth * .56 : innerWidth - 16, h = large ? innerHeight - 12 : innerHeight * .56;
      S = Math.max(28, Math.floor(Math.min(l / W, h / H)));
      const r = Math.min(3, devicePixelRatio || 1);
      can.width = W * S * r; can.height = H * S * r; can.style.width = W * S + 'px'; can.style.height = H * S + 'px';
      ctx.setTransform(r, 0, 0, r, 0, 0);
    }
    addEventListener('resize', taille); taille();

    // ─── Le plateau ───
    const milieuDe = (x, y) => [x * S + S / 2, y * S + S / 2];
    /** La case voisine envoie-t-elle dans celle-ci ? (tapis, entrée, sorties d'une machine) */
    function versIci(nx, ny, x, y) {
      const P = FJ.plan, d = [0, 1, 2, 3].find(k => nx + DX[k] === x && ny + DY[k] === y);
      if (nx === P.entree.x && ny === P.entree.y) return P.entree.d === d;
      const c = P.grille[nx + ',' + ny]; if (!c) return false;
      const m = c.de ? P.grille[c.de] : c;
      if (m.k === 'pont') return m.d % 2 === d % 2;
      if (m.d === d) return true;
      return (M.estAig(m.k) || M.mode(m).depile || M.mode(m).reste || M.aRejet(m)) && (M.cote(m) === d || (M.aRejet(m) && M.rej(m) === d));
    }
    function trait(x0, y0, x1, y1, l, col) { ctx.strokeStyle = col; ctx.lineWidth = l; ctx.beginPath(); ctx.moveTo(x0, y0); ctx.lineTo(x1, y1); ctx.stroke(); }
    function tapis(x, y, c, phase) {
      const [cx, cy] = milieuDe(x, y), d = c.d, r = S / 2, bord = (k, f = 1) => [cx + DX[k] * r * f, cy + DY[k] * r * f];
      let venues = [0, 1, 2, 3].filter(k => k !== d && versIci(x + DX[k], y + DY[k], x, y));
      if (c.k === 'pont') venues = [(d + 2) % 4, (d + 1) % 4, (d + 3) % 4];
      if (!venues.length) venues = [(d + 2) % 4];
      ctx.lineCap = 'butt'; ctx.lineJoin = 'round';
      for (const [l, col] of [[S * .7, '#2c6793'], [S * .58, '#0f2740']]) {
        for (const k of venues) { ctx.strokeStyle = col; ctx.lineWidth = l; ctx.beginPath(); ctx.moveTo(...bord(k)); ctx.lineTo(cx, cy); ctx.lineTo(...bord(d)); ctx.stroke(); }
      }
      // Les chevrons avancent dans le sens du tapis.
      ctx.save(); ctx.beginPath(); ctx.rect(x * S, y * S, S, S); ctx.clip(); ctx.translate(cx, cy); ctx.rotate(d * Math.PI / 2);
      ctx.strokeStyle = c.k === 'tapis2' ? '#ffd27a' : 'rgba(103,213,255,.75)'; ctx.lineWidth = Math.max(1.6, S * .05); ctx.lineCap = 'round';
      const droit = venues.includes((d + 2) % 4), pas = S / 2, a = S * .12;
      for (let k = droit ? -2 : 0; k < 2; k++) { const u = k * pas + (phase % 1) * pas; ctx.beginPath(); ctx.moveTo(u - a, -a * 1.3); ctx.lineTo(u + a * .4, 0); ctx.lineTo(u - a, a * 1.3); ctx.stroke(); }
      ctx.restore();
      if (M.estAig(c.k)) { const [ex, ey] = bord(M.cote(c), .8); ctx.lineCap = 'round'; trait(cx, cy, ex, ey, S * .09, '#ffb547'); ctx.fillStyle = '#ffb547'; ctx.beginPath(); ctx.arc(cx, cy, S * .12, 0, 7); ctx.fill(); }
    }
    function fleche(cx, cy, d, col) {
      ctx.save(); ctx.translate(cx, cy); ctx.rotate(d * Math.PI / 2); ctx.fillStyle = col; const r = S / 2, a = S * .13;
      ctx.beginPath(); ctx.moveTo(r - a - 1, -a * 1.2); ctx.lineTo(r - 1, 0); ctx.lineTo(r - a - 1, a * 1.2); ctx.closePath(); ctx.fill(); ctx.restore();
    }
    function machine(k, c, alpha = 1) {
      const [x, y] = M.xy(k), deux = M.F_OUTILS[c.k].larg === 2, s2 = deux ? M.fSec(x, y, c.d) : { x, y };
      const x0 = Math.min(x, s2.x) * S + 3, y0 = Math.min(y, s2.y) * S + 3, w = (Math.abs(s2.x - x) + 1) * S - 6, h = (Math.abs(s2.y - y) + 1) * S - 6, t = env.TEINTE[c.k] || '#6fb7ff';
      ctx.globalAlpha = alpha;
      const g = ctx.createLinearGradient(0, y0, 0, y0 + h); g.addColorStop(0, '#24507a'); g.addColorStop(1, '#0d2136');
      ctx.fillStyle = g; ctx.beginPath(); ctx.roundRect(x0, y0, w, h, S * .12); ctx.fill();
      ctx.strokeStyle = t; ctx.lineWidth = 1.6; ctx.stroke();
      env.picto(ctx, c.k, x0 + w / 2, y0 + h / 2, S * .6, c.r);
      ctx.globalAlpha = 1;
      if (['pompe', 'tuyau', 'poubelle'].includes(c.k)) return { x0, y0, w, h };
      const [cx, cy] = milieuDe(x, y);
      fleche(cx, cy, c.d, '#67d5ff');
      if (deux) { const [bx, by] = milieuDe(s2.x, s2.y); fleche(bx, by, c.d, '#67d5ff'); }
      if (M.mode(c).depile || M.mode(c).reste) fleche(cx, cy, M.cote(c), '#ffb547');
      if (M.aRejet(c) && !M.mode(c).reste && M.rejetBranche(FJ.plan, k, c)) fleche(cx, cy, M.rej(c), '#ff6f6f');
      return { x0, y0, w, h };
    }
    const objet = (o, x, y, R, a = 1) => { ctx.globalAlpha = a; env.dessineForme(ctx, o.f, x, y + R * .3, R, 'iso', true, o.m, o.pl); ctx.globalAlpha = 1; };
    function dessine(t) {
      const P = FJ.plan, s = FJ.S, fl = Math.min(1, FJ.frac), phase = s.tick + fl;
      ctx.fillStyle = '#06101d'; ctx.fillRect(0, 0, W * S, H * S);
      ctx.strokeStyle = 'rgba(120,190,255,.16)'; ctx.lineWidth = 1; ctx.beginPath();
      for (let x = 0; x <= W; x++) { ctx.moveTo(x * S + .5, 0); ctx.lineTo(x * S + .5, H * S); }
      for (let y = 0; y <= H; y++) { ctx.moveTo(0, y * S + .5); ctx.lineTo(W * S, y * S + .5); }
      ctx.stroke();
      for (const [q, col] of [[P.entree, '#43d1ff'], [P.sortie, '#5fe0a0']]) {
        ctx.fillStyle = col + '22'; ctx.fillRect(q.x * S + 2, q.y * S + 2, S - 4, S - 4); ctx.strokeStyle = col; ctx.lineWidth = 2; ctx.strokeRect(q.x * S + 2, q.y * S + 2, S - 4, S - 4);
      }
      { const [x, y] = milieuDe(P.sortie.x, P.sortie.y); env.dessineCmd(ctx, FJ.cmd, x, y - S * .04, S * .19); }
      { const [x, y] = milieuDe(P.entree.x, P.entree.y); if (!s.objets[P.entree.x + ',' + P.entree.y]) env.dessineForme(ctx, M.formeMoule(P).f, x, y - S * .04, S * .19, 'iso', true, P.mat, P.entree.moule || 'lingot'); fleche(x, y, P.entree.d, '#43d1ff'); }
      ctx.font = '700 12px Rajdhani, sans-serif'; ctx.textAlign = 'center'; ctx.textBaseline = 'alphabetic';
      for (const [q, col, nom] of [[P.entree, '#8be6ff', T.entree], [P.sortie, '#8ff0bf', T.sortie]]) { ctx.fillStyle = col; ctx.fillText(nom, q.x * S + S / 2, q.y * S + S - 5); }
      const cles = Object.keys(P.grille);
      for (const k of cles) if (M.surTapis(P.grille[k].k)) { const [x, y] = M.xy(k); tapis(x, y, P.grille[k], P.grille[k].k === 'tapis2' ? phase * 2 : phase); }
      for (const o of Object.values(s.objets)) {
        const [ax, ay] = milieuDe(o.px ?? o.x, o.py ?? o.y), [bx, by] = milieuDe(o.x, o.y);
        objet(o, ax + (bx - ax) * fl, ay + (by - ay) * fl, S * .2);
      }
      for (const k of cles) {
        const c = P.grille[k]; if (c.de || M.surTapis(c.k)) continue;
        const { x0, y0, w, h } = machine(k, c), m = s.machines[k];
        if (m && m.entree) objet(m.entree, x0 + w / 2, y0 + h * .42, S * .17, .9);
        if (m && m.pret) { const tot = M.F_OUTILS[c.k].t || 1, av = Math.min(1, (tot - m.t + fl) / tot); ctx.fillStyle = 'rgba(0,0,0,.75)'; ctx.fillRect(x0 + 5, y0 + h - 7, w - 10, 3.5); ctx.fillStyle = '#ffb547'; ctx.fillRect(x0 + 5, y0 + h - 7, (w - 10) * av, 3.5); }
      }
      for (const o of s.livres) { const [x, y] = milieuDe(o.x, o.y); objet(o, x, y - fl * S * .2, S * .2, 1 - fl); }
      // La machine choisie, ce qu'on va poser, et la case en faute.
      if (FJ.sel && P.grille[FJ.sel]) { const [x, y] = M.xy(FJ.sel), c = P.grille[FJ.sel], s2 = M.F_OUTILS[c.k].larg === 2 ? M.fSec(x, y, c.d) : { x, y }; ctx.setLineDash([6, 4]); ctx.lineDashOffset = -t / 40; ctx.strokeStyle = '#fff'; ctx.lineWidth = 2; ctx.strokeRect(Math.min(x, s2.x) * S + 1, Math.min(y, s2.y) * S + 1, (Math.abs(s2.x - x) + 1) * S - 2, (Math.abs(s2.y - y) + 1) * S - 2); ctx.setLineDash([]); }
      if (glisse && glisse.vers) {
        const { x, y } = glisse.vers;
        if (glisse.pose && !M.surTapis(FJ.outil)) machine(x + ',' + y, { k: FJ.outil, d: FJ.dir, r: FJ.reglage[FJ.outil], s: FJ.cote[FJ.outil] }, .6);
        ctx.strokeStyle = '#67d5ff'; ctx.lineWidth = 2; ctx.strokeRect(x * S + 1, y * S + 1, S - 2, S - 2);
      }
      const R = s.bloque ? s.raison : FJ.prev.S.bloque ? FJ.prev.S.raison : null;
      if (cles.length && R && R.x != null) { ctx.strokeStyle = `rgba(255,95,95,${.55 + .45 * Math.sin(t / 160)})`; ctx.lineWidth = 3.5; ctx.strokeRect(R.x * S + 2, R.y * S + 2, S - 4, S - 4); }
    }

    // ─── Le doigt : poser au lever (la machine suit le doigt), tracer les tapis, déplacer ───
    const sous = e => { const r = can.getBoundingClientRect(); return { x: Math.floor((e.clientX - r.left) / S), y: Math.floor((e.clientY - r.top) / S) }; };
    const continu = () => ['tapis', 'tuyau', 'gomme'].includes(FJ.outil);
    /** Un tapis qu'on trace part de l'entrée ou d'une machine, et s'arrête à la sortie, à une machine ou sur un tapis : rien n'y change. */
    const garde = (x, y) => { const P = FJ.plan; return FJ.outil !== 'gomme' && ((x === P.entree.x && y === P.entree.y) || (x === P.sortie.x && y === P.sortie.y) || !!P.grille[x + ',' + y]); };
    can.addEventListener('pointerdown', e => {
      e.preventDefault(); can.setPointerCapture(e.pointerId); dit = null;
      const { x, y } = sous(e), P = FJ.plan;
      const quoi = x === P.entree.x && y === P.entree.y ? 'entree' : x === P.sortie.x && y === P.sortie.y ? 'sortie' : null;
      if (FJ.outil && continu() && !(quoi && FJ.outil === 'gomme')) { glisse = { x, y, trace: true }; FJ.noter(); if (!garde(x, y)) env.poseF(x, y, FJ.outil, FJ.dir, false); return; }
      if (quoi) { glisse = { quoi, x, y }; return; }
      if (FJ.outil) { glisse = { x, y, pose: true, vers: { x, y } }; return; }
      const c = P.grille[x + ',' + y]; FJ.sel = c ? c.de || x + ',' + y : null; env.construitF();
      if (FJ.sel) glisse = { x, y, bouge: FJ.sel };
    });
    can.addEventListener('pointermove', e => {
      if (!glisse) return;
      const { x, y } = sous(e), dedans = x >= 0 && y >= 0 && x < W && y < H;
      if (glisse.trace) {
        if (!dedans) return;
        while (glisse.x !== x || glisse.y !== y) {
          const dx = Math.sign(x - glisse.x), dy = dx ? 0 : Math.sign(y - glisse.y), d = dx === 1 ? 0 : dy === 1 ? 1 : dx === -1 ? 2 : 3;
          if (FJ.outil === 'tapis') { const q = FJ.plan.grille[glisse.x + ',' + glisse.y]; if (q && q.k === 'tapis') q.d = d; FJ.dir = d; }
          glisse.x += dx; glisse.y += dy;
          if (garde(glisse.x, glisse.y)) FJ.change(); else env.poseF(glisse.x, glisse.y, FJ.outil, d, false);
        }
        return;
      }
      glisse.vers = dedans && (glisse.pose || x !== glisse.x || y !== glisse.y) ? { x, y } : null;
    });
    can.addEventListener('pointerup', () => {
      const g = glisse; glisse = null; if (!g) return;
      if (g.quoi) {
        if (!g.vers) return EP.impose(g.quoi);
        const P = FJ.plan, essai = { W: P.W, H: P.H, entree: P.entree, sortie: P.sortie, grille: P.grille }, err = M.fDeplacer(essai, g.quoi, g.vers.x, g.vers.y);
        if (err) return dire(err);
        FJ.noter(); P.entree = essai.entree; P.sortie = essai.sortie; FJ.change(); return;
      }
      if (g.pose && g.vers) {
        const k = g.vers.x + ',' + g.vers.y, outil = FJ.outil;
        env.poseF(g.vers.x, g.vers.y, outil, FJ.dir);
        const c = FJ.plan.grille[k];
        if (c && c.k === outil) { FJ.sel = k; FJ.outil = null; env.construitF(); }
      } else if (g.bouge && g.vers) { const [mx, my] = M.xy(g.bouge); env.deplacerMachine(g.bouge, mx + g.vers.x - g.x, my + g.vers.y - g.y); }
    });
    can.addEventListener('pointercancel', () => { glisse = null; });

    // ─── Dessous : les machines prêtées, ou les réglages de celle qu'on a choisie ───
    const bouton = (cls, html, clic, presse, off) => { const b = el('button', cls, html); b.onclick = clic; if (presse != null) b.setAttribute('aria-pressed', presse); b.disabled = !!off; return b; };
    function rayon() {
      const r = el('div', 'dt-rayon');
      const prendre = k => () => { FJ.sel = null; FJ.outil = FJ.outil === k ? null : k; dit = null; env.construitF(); };
      const sortes = env.sortes(), nomDe = k => M.F_OUTILS[k].nom, double = k => sortes.filter(q => nomDe(q) === nomDe(k)).length > 1;
      for (const k of sortes) {
        const n = env.reste(FJ, k), b = bouton('dt-machine', `<canvas width="56" height="40"></canvas><b>${M.F_OUTILS[k].nom}</b><small>${double(k) ? 'G' + M.F_OUTILS[k].gen + ' ' : ''}${isFinite(n) ? '× ' + Math.max(0, n) : '∞'}</small>`, prendre(k), FJ.outil === k, n <= 0 && FJ.outil !== k);
        r.appendChild(b); env.vignette(b.querySelector('canvas'), (c, w, h) => env.vignetteSorte(c, w, h, k));
      }
      r.classList.toggle('cinq', sortes.length > 7); // avec « Retirer », jamais plus de deux rangées
      r.appendChild(bouton('dt-machine gomme', `<span class="dt-ico">${ICO.gomme}</span><b>${T.retirer}</b>`, prendre('gomme'), FJ.outil === 'gomme'));
      return r;
    }
    function reglages(k) {
      const c = FJ.plan.grille[k], o = M.F_OUTILS[c.k], r = M.reglage(c), f = el('div', 'dt-fiche');
      f.appendChild(el('p', 'dt-nom', `<b>${o.nom}</b> ${r ? r.nom + ' : ' + r.role + '.' : o.role}`));
      const rang = el('div', 'dt-rang');
      for (const [id, q] of Object.entries(o.reglages || {})) {
        const b = bouton('dt-reglage', `<canvas width="40" height="30"></canvas>${env.COURT_R[id] || q.nom}`, () => env.reglerSel(id), r === q);
        rang.appendChild(b);
        env.vignette(b.querySelector('canvas'), (x, w, h) => {
          if (M.FAM(c.k) === 'formeuse') return env.dessineCmd(x, env.cmdDe(M.MATRICES[id].cmd), w / 2, h / 2 + 4, 8);
          if (c.k === 'aiguilleur2') return env.vignetteAiguilleur(x, w / 2, h / 2 - 3, 24);
          env.picto(x, c.k, w / 2, h / 2, 26, id);
        });
      }
      if (rang.childNodes.length) f.appendChild(rang);
      const bas2 = el('div', 'dt-rang');
      if (!['poubelle', 'pompe', 'tuyau'].includes(c.k)) for (let d = 0; d < 4; d++) bas2.appendChild(bouton('dt-carre', ICO.fl(d), () => env.orienterSel(d), c.d === d));
      if (o.cote || o.rejet) bas2.appendChild(bouton('dt-large', T.autre_cote, () => env.changerCote(c.s === 'g' ? 'd' : 'g')));
      bas2.appendChild(bouton('dt-large', T.retirer, () => { const [x, y] = M.xy(k); FJ.sel = null; env.poseF(x, y, 'gomme'); }));
      bas2.appendChild(bouton('dt-large ok', T.ok, () => { FJ.sel = null; env.construitF(); }));
      f.appendChild(bas2);
      return f;
    }
    function construit() {
      const vieux = bas.querySelector('.dt-rayon'), x = vieux ? vieux.scrollLeft : 0;
      bas.replaceChildren(FJ.sel && FJ.plan.grille[FJ.sel] ? reglages(FJ.sel) : rayon());
      const neuf = bas.querySelector('.dt-rayon'); if (neuf) neuf.scrollLeft = x;
      maj();
    }
    function dire(t) { dit = t; maj(); }
    function maj() {
      tuiles(meds);
      const deja = env.dejaSauve(), vide = !Object.keys(FJ.plan.grille).length, P = FJ.prev.S, bon = P.fini && P.conforme, tenu = FJ.outil && FJ.outil !== 'gomme' && M.F_OUTILS[FJ.outil];
      mot.className = 'dt-mot' + (dit ? ' err' : '');
      mot.textContent = dit || (tenu && (vide || FJ.outil !== 'tapis') ? tenu.nom + ' : ' + tenu.role : vide ? (E.rang > 1 ? E.mot : T.vide_doigt) : bon ? (deja ? T.presente : T.pret) : (P.bloque && P.raison && P.raison.txt) || T.rien_sort);
      const fin = FJ.termine() && FJ.S.tick > 0;
      act.replaceChildren(
        bouton('dt-large', FJ.joue ? T.pause : fin ? T.revoir : T.essayer, () => { if (FJ.termine()) FJ.reset(); FJ.joue = !FJ.joue; maj(); }, null, vide || (P.bloque && P.tick === 0)),
        bouton('dt-carre', ICO.annuler, () => { dit = null; FJ.annuler(); }, null, !FJ.hist.length),
        bouton('dt-carre', ICO.vider, () => { dit = null; FJ.vider(); }, null, vide),
        bouton('dt-large primaire', deja ? T.presente : T.presenter, () => env.sauvegarder(), null, !bon || deja),
      );
      act.children[1].setAttribute('aria-label', T.annuler); act.children[2].setAttribute('aria-label', T.vider);
    }
    return { dessine, construit, maj, dire };
  }
})();
