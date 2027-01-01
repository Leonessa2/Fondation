// Aux commandes : l'état du mécha, sa charge, la profondeur, ce que le chantier attend encore. Aucun conseil : des mesures et des touches.
import { ETAGES, MINERAIS, POSES, SONAR } from './regles.js';
const $ = (s) => document.querySelector(s), FR = [0, 1, 2].map((d) => new Intl.NumberFormat('fr-FR', { maximumFractionDigits: d, minimumFractionDigits: 0 })), nb = (v, d = 0) => FR[d].format(v), s = (n) => (n > 1 ? 's' : ''), pc = (v) => `${nb(Math.max(0, v))} %`;
const heures = (h) => { const m = Math.max(1, Math.round(h * 60)); return m >= 600 ? `${nb(Math.round(m / 60))} h` : m >= 60 ? `${Math.floor(m / 60)} h${m % 60 ? ` ${String(m % 60).padStart(2, '0')}` : ''}` : `${m} min`; }, pose = (el, h) => { if (el._h !== h) { el._h = h; el.innerHTML = h; } }, barre = (v, c = '', w = 0) => `<div class="barre ${c}"><i style="width:${v * 100}%"></i>${w ? `<u style="left:${v * 100}%;width:${w * 100}%"></u>` : ''}</div>`;
const kilos = (lot, e) => ({ roche: lot.roche * ETAGES[e].kg, minerai: MINERAIS.reduce((n, M) => n + (M?.kg ? (lot.minerais[M.id] ?? 0) * M.kg : 0), 0) });
export class Affichage {
  /** geste(g, oui) : une touche de l'écran. nom(id) : le nom d'un équipement du mécha. */
  constructor(geste, nom) {
    this.mots = []; this.lot = null; this.lotT = 0; this.nom = nom;
    for (const b of document.querySelectorAll('#gestes [data-geste]')) { const g = b.dataset.geste; b.onpointerdown = (e) => { e.preventDefault(); e.stopPropagation(); try { b.setPointerCapture(e.pointerId); } catch { /* déjà relâché */ } geste(g, true); }; b.onpointerup = b.onpointercancel = (e) => { e.stopPropagation(); geste(g, false); }; b.onclick = (e) => { if (!e.detail && g !== 'poser' && g !== 'tirer') geste(g, true); }; }
  }
  muet(oui) { $('[data-geste=son]').firstChild.data = oui ? 'Son coupé ' : 'Son '; }
  mot(t, c = '#43d1ff', d = 3.2, q = '') { if (this.mots.some((m) => m.t === t)) return; const el = document.createElement('div'); el.style.setProperty('--c', c); el.innerHTML = t + (q ? `<small>${q}</small>` : ''); $('#mots').append(el); this.mots.push({ t, el, d }); while (this.mots.length > 2) this.mots.shift().el.remove(); }
  oublier(t) { for (const m of this.mots) if (m.t === t) m.d = 0; }
  pas(dt) { for (const m of this.mots) { m.d -= dt; if (m.d < 0.3) m.el.style.opacity = Math.max(0, m.d / 0.3); if (m.d <= 0) m.el.remove(); } this.mots = this.mots.filter((m) => m.d > 0); if (this.lot && (this.lotT -= dt) <= 0) { const { cubes, roche, minerai } = this.lot; this.lot = null; if (cubes) this.mot(`+${nb(cubes)} cube${s(cubes)} remonté${s(cubes)}`, '#ffc247', 3.4, [roche && `${nb(roche)} kg de roche brute`, minerai && `${nb(minerai)} kg de minerai`].filter(Boolean).join(' · ')); } }
  /** Ce qui vient de se passer, en deux ou trois mots. */
  evenement(e, m) {
    const mot = (...a) => this.mot(...a), R = '#ff5f5f', V = '#5fe0a0', O = '#ffb547';
    switch (e.t) {
      case 'garde': this.oublier('Des créatures montent vers le sas'); this.oublier('Galerie ouverte'); break;
      case 'remonte': { const k = kilos(e.lot, e.e), T = (this.lot ??= { cubes: 0, roche: 0, minerai: 0 }); T.cubes += e.lot.cubes; T.roche += k.roche; T.minerai += k.minerai; this.lotT = 0.5; break; }
      case 'refus': mot('Remontée refusée', R, 4, e.pourquoi); break;
      case 'comble': mot('Benne pleine', O, 3, 'la roche creusée reste en bas'); break;
      case 'plein': mot('Soute pleine', O, 2.4); break;
      case 'vide': mot('Plus de munitions', O, 2.2); break;
      case 'galerie': mot('Galerie ouverte', R, 3.4, m.exo.soute.mat.sceau ? 'sceau à bord' : 'un sceau attend à la cale'); break;
      case 'sortie': mot('Des créatures montent vers le sas', R, 3.4); break;
      case 'entrees': mot('Une créature est entrée dans l’étage', R, 4.5, 'dégâts de la colonie +1 %'); break;
      case 'assaut': mot(e.entres ? 'Des créatures sont entrées dans l’étage' : 'Attaque du sas repoussée', e.entres ? R : V, 5, e.entres ? `dégâts de la colonie +${e.entres} %` : ''); break;
      case 'pose': if (e.g === 'sceau') { this.oublier('Galerie ouverte'); mot('Galerie fermée', V, 2.6); } break;
      case 'caverne': if (!e.gal) mot('Caverne habitée', R, 2.6, e.nb ? `${e.nb} créature${s(e.nb)}` : 'vide'); break;
      case 'gaz': mot('Poche de gaz', '#a8ff5f', 2); break;
      case 'lave': mot('Poche de lave', '#ff8a3c', 2.2); break;
      case 'trouve': mot('Caisse ramassée', '#ffc247', 3, 'à rapporter à la cale'); break;
      case 'don': mot(this.nom(e.id), '#ffc247', 5, 'en réserve'); break;
      case 'panne': mot('Mécha hors service', R, 4.5); break;
      case 'etage': mot(`Étage −${ETAGES[e.e].m} m ouvert`, V, 6); break;
    }
  }
  /** Aux commandes : l'état, les dégâts, la soute, la profondeur, les travaux. Rien à acheter ici. */
  pilote(m, S, W, H, jauges = true) {
    if (jauges) this.jauges(m); this.reperes(m, S, W, H);
  }
  /** Les chiffres et les barres : huit fois par seconde suffisent en 2D. */
  jauges(m) {
    const e = m.exo, so = e.soute, v = m.suivi(), pl = m.poids(), min = Object.entries(m.remorque()).map(([k, n]) => { const M = MINERAIS.find((x) => x?.id === k); return `<span class="min"><i class="pt" style="--c:${M.c}"></i>${n}</span>`; }).join(''), mat = Object.entries(so.mat).map(([g, n]) => `<span class="min">${n} ${g === 'sceau' ? 'sceau' : `${POSES[g].un}${s(n)}`}</span>`).join('');
    // Ce qu'un coup vient d'ôter reste en blanc sur la jauge, puis s'efface.
    const t = performance.now(), dt = Math.min(0.1, (t - (this.t ?? t)) / 1000); this.t = t; if (this.vu === undefined || m.etat > this.vu) this.vu = m.etat; else if (m.etat < (this.der ?? m.etat) - 0.3) this.tient = 0.45; this.der = m.etat; if ((this.tient = (this.tient ?? 0) - dt) <= 0) this.vu = Math.max(m.etat, this.vu - dt * 45); const perdu = Math.round((this.vu - m.etat) * 2) / 200;
    pose($('#etat'), `<div class="jauge2"><span>État</span><b>${pc(Math.ceil(m.etat))}</b>${barre(m.etat / 100, m.etat < 30 ? 'mal' : m.etat < 60 ? 'use' : 'ok', perdu)}</div>${m.degats >= 1 ? `<div class="jauge2"><span>Dégâts</span><b>${pc(m.degats)}</b>${barre(m.degats / 100, 'mal')}</div>` : ''}<div class="jauge2 ${so.cubes.length >= m.S.benne ? 'vide' : ''}"><span>Roche</span><b>${nb(so.cubes.length)}/${nb(m.S.benne)}</b>${barre(Math.min(1, so.cubes.length / m.S.benne), 'soute')}</div><div class="jauge2"><span>Soute</span><b>${nb(pl)}/${nb(m.S.soute)}</b>${barre(Math.min(1, pl / m.S.soute), 'soute')}</div>${m.S.tir ? `<div class="jauge2 ${e.coups <= 0 ? 'vide' : ''}"><span>Munitions</span><b>${nb(e.coups ?? 0)}/${nb(m.S.coups)}</b>${barre((e.coups ?? 0) / m.S.coups, 'soute')}</div>` : ''}<div class="rang">${mat}${min}${so.caisses.length ? `<span class="min"><i class="pt" style="--c:#ffc247"></i>${so.caisses.length} caisse${s(so.caisses.length)}</span>` : ''}</div>`);
    pose($('#fond'), `<b>−${nb(m.metres(e.y + 0.9))} m</b>${v ? `<span>${nb(v.pris)}/${nb(v.cubes)} cubes</span><span>${window.parent.__excavation?.entrainement ? 'entraînement' : `ouvre dans ${heures(v.reste)}`}</span>` : ''}`);
    const raid = m.betes.some((b) => b.pv > 0 && b.raid), garde = m.sas < 99.5 || raid; pose($('#sas'), garde ? `<div class="jauge2"><span>Sas de l’étage</span><b>${pc(Math.ceil(m.sas))}</b>${barre(m.sas / 100, m.sas < 30 ? 'mal' : m.sas < 60 ? 'use' : 'ok')}</div>` : ''); $('#sas').hidden = !garde;
  }
  /** Ce qui suit la vue : la pose, les touches, les flèches, le voile. */
  reperes(m, S, W, H) {
    const e = m.exo, actif = m.mode === 'pilote', tel = W < 700, raid = m.betes.filter((b) => b.pv > 0 && b.raid);
    const but = actif ? e.but : null, c = $('#cible'); c.hidden = !but; if (but) { const [x, y] = S(but.x, but.g === 'etai' ? but.y + 0.6 : but.y); c.style.transform = `translate(${Math.round(Math.max(90, Math.min(W - 90, x)))}px, ${Math.round(Math.max(tel ? 190 : 120, y - 26))}px)`; pose(c.children[0], `<span class="clavier">[E] </span>${but.g === 'sceau' ? 'fermer la galerie' : `poser ${but.g === 'etai' ? 'l’étai' : but.g === 'dalle' ? 'la dalle' : 'la lumière'}`}`); c.children[1].style.transform = `scaleX(${e.pose ?? 0})`; }
    for (const b of $('#gestes').children) { const g = b.dataset.geste, i = b.querySelector('i'); b.hidden = !actif || (g === 'poser' ? !but : g === 'sonar' ? !m.S.sonar : false); if (g === 'tirer') { const n = m.S.tir && e.coups > 0 ? 'Tirer ' : 'Foreuse '; if (b.firstChild.data !== n) b.firstChild.data = n; } if (g === 'sonar') { i.style.transform = `scaleX(${1 - m.sonarT / SONAR.recharge})`; b.classList.toggle('pret', m.sonarT <= 0); } else if (g === 'poser') i.style.transform = `scaleX(${e.pose ?? 0})`; }
    // Deux flèches : la cale, et les créatures en route vers le sas, quand elles sortent de l'écran.
    const fleche = (f, bx, by, mot) => { const [x, y] = bx === null ? [W / 2, H / 2] : S(bx, by); f.hidden = !actif || (x > 30 && x < W - 30 && y > 30 && y < H - 30); if (f.hidden) return; const a = Math.atan2(y - H / 2, x - W / 2), mx = W / 2 - 46, my = H / 2 - (y < H / 2 ? (tel ? 200 : H < 500 ? 70 : 150) : 90), k = Math.min(mx / Math.abs(Math.cos(a) || 1e-6), my / Math.abs(Math.sin(a) || 1e-6)), px = W / 2 + Math.cos(a) * k, py = H / 2 + Math.sin(a) * k; /* jamais sur les jauges */ f.style.transform = `translate(${px}px, ${!tel && H >= 500 && px < 290 && py < 205 ? 205 : py}px)`; f.children[0].style.transform = `rotate(${a}rad)`; f.children[1].style.left = -Math.cos(a) * 58 + 'px'; f.children[1].style.top = -Math.sin(a) * 26 + 'px'; pose(f.children[1], mot(Math.hypot(bx - e.x, by - e.y) * 2)); };
    let pr = null, dm = 1e9; for (const b of raid) { const d = Math.hypot(b.x - e.x, b.y - e.y); if (d < dm) { dm = d; pr = b; } } fleche($('#fleche'), 23, m.quai(), (d) => `cale ${nb(d)} m`); fleche($('#fleche-e'), pr ? pr.x : null, pr?.y, () => `${raid.length} créature${s(raid.length)}`);
    const mal = Math.max((e.choc ?? 0) * 0.7, e.brule ? 0.55 : 0, m.mode === 'panne' ? 0.8 : 0, m.etat < 25 && actif ? 0.22 : 0), vert = e.gaz > 0.1 && !e.choc; $('#voile').style.opacity = Math.max(mal, vert ? 0.5 * e.gaz : 0); $('#voile').classList.toggle('gaz', vert);
  }

}
