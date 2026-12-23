// La suite de la mine : le minerai à la remorque, le tir, les galeries et leurs sorties, la défense de l'étage, la lumière. Aucun affichage ici.
import { BRUTE, FORET, NIVEAU, L, H, AXE, PUITS, HAUT, AILE, CALE, SOL, VIDE, MINERAIS, ETAGES, BETES, REMORQUE, LUEUR, MUNITIONS, GALERIE, SORTIES, DEFENSE, SAS, POIDS_BETE } from './regles.js';
const cl = (v, a, b) => Math.max(a, Math.min(b, v)), GROS = { gru: 0.62, cra: 0.7, beh: 1.15 };
export const SUITE = {
  // ——— Le minerai ———
  /** Un filon brisé lâche un morceau ; il tombe, et attend qu'on le prenne. i : le cube d'où il vient, pour le registre. */
  detacher(m, x, y, i = -1) { this.pepites.push({ m, i, x, y, vx: (this.alea() - 0.5) * 2.4, vy: -1.6, t: 0, tire: false, g: this.alea() }); this.ev.push({ t: 'lache', x, y, m }); },
  tires() { let n = 0; for (const p of this.pepites) if (p.tire) n++; return n; },
  /** Ce qui est à la remorque : combien de chaque minerai. */
  remorque() { const o = {}; for (const p of this.pepites) if (p.tire) { const k = MINERAIS[p.m].id; o[k] = (o[k] ?? 0) + 1; } return o; },
  valeur() { return MINERAIS.reduce((s, M) => s + (M?.kg ? this.stock[M.id] * M.tx : 0), this.stock.roche * BRUTE.tx); },
  /** À la Métropole : la roche brute et tout le minerai de l'Entrepôt, au cours. */
  vendre() { const v = this.valeur(); if (v <= 0) return 0; this.tx += v; for (const k in this.stock) this.stock[k] = 0; return v; },
  pasPepites(dt) {
    const e = this.exo, T = (this.trace ??= []), prend = this.mode === 'pilote'; if (!T.length || Math.hypot(T[0][0] - e.x, T[0][1] - e.y) > 0.2) { T.unshift([e.x, e.y]); if (T.length > 130) T.length = 130; } let k = 0, fini = false;
    for (const p of this.pepites) {
      p.t += dt; if (p.monte !== undefined) { p.monte += dt / 0.75; const u = Math.min(1, p.monte), h = this.sol() - 0.9; p.x = p.x0 + (AXE + (p.x0 < AXE ? -1.7 : 1.7) - p.x0) * u; p.y = p.y0 + (h - p.y0) * u * u; if (u >= 1) { p.fini = fini = true; this.ev.push({ t: 'vend', m: p.m, x: p.x, y: p.y }); } continue; }
      if (p.tire) { const q = T[Math.min(T.length - 1, Math.round((REMORQUE.tete + REMORQUE.file * k++) / 0.2))], tx = q[0] + (p.g - 0.5) * 0.35, ty = q[1] + 0.25 + Math.sin(this.horloge * 2.2 + p.g * 9) * 0.08; p.vx += ((tx - p.x) * 85 - p.vx * 13) * dt; p.vy += ((ty - p.y) * 85 - p.vy * 13) * dt; p.x += p.vx * dt; p.y += p.vy * dt; continue; }
      p.vy = Math.min(12, p.vy + 22 * dt); const nx = p.x + p.vx * dt, ny = p.y + p.vy * dt; if (!this.plein(Math.floor(nx + Math.sign(p.vx) * 0.2), Math.floor(p.y))) p.x = nx; else p.vx *= -0.3; if (!this.plein(Math.floor(p.x), Math.floor(ny + (p.vy > 0 ? 0.24 : -0.2)))) p.y = ny; else { if (p.vy > 0) p.y = Math.floor(ny + 0.24) - 0.24; p.vy *= p.vy > 2 ? -0.3 : 0; p.vx *= 0.6; }
      if (prend && p.t > 0.3 && !e.base && this.place() >= REMORQUE.place && Math.hypot(p.x - e.x, p.y - e.y) < REMORQUE.prise) { p.tire = true; this.ev.push({ t: 'prend', x: p.x, y: p.y, m: p.m }); if (this.place() < REMORQUE.place) this.ev.push({ t: 'plein' }); }
    }
    if (fini) this.pepites = this.pepites.filter((p) => !p.fini);
  },
  // ——— Le tir ———
  /** Au quai, le mécha refait le plein de munitions sur le stock de l'Entrepôt. */
  recharger() { const e = this.exo, n = Math.min(this.S.coups - (e.coups ?? 0), Math.floor(this.munitions)); if (n > 0) { e.coups = (e.coups ?? 0) + n; this.munitions -= n; } },
  /** Sans viseur, l'arme prend la créature la plus proche qu'elle voit. */
  proche(x, y, r) { let d = r, c = null; for (const b of this.betes) { if (b.pv <= 0 || b.etat === 'dort') continue; const k = Math.hypot(b.x - x, b.y - y); if (k < d && this.vue(x, y, b.x, b.y)) { d = k; c = b; } } return c; },
  /** c.vise : le point visé, en cases ; c.tir : la détente. */
  pasArme(dt, c) {
    const e = this.exo, S = this.S; e.tirT = Math.max(0, (e.tirT ?? 0) - dt); e.vise = null; if (!S.tir || (c.tir && e.coups <= 0)) { if (S.tir && e.tirT <= 0) { e.tirT = 3; this.ev.push({ t: 'vide' }); } this.pasForet(dt, c); return; } const oy = e.y - 0.65; let v = c.vise; if (!v) { const b = this.proche(e.x, oy, S.portee); if (b) v = [b.x, b.y - 0.1]; } if (v) { e.vise = v; e.arme = Math.atan2(v[1] - oy, v[0] - e.x); } if (!c.tir || e.tirT > 0 || !v || e.base) return;
    e.coups--; e.tirT = S.cad; const a = e.arme + (this.alea() - 0.5) * (S.laser ? 0.02 : 0.07), x = Math.cos(a), y = Math.sin(a); this.balles.push({ x: e.x + x * 0.95, y: oy + y * 0.75, vx: x * S.vb, vy: y * S.vb, t: 0, d: S.tir * S.cad, laser: S.laser }); this.ev.push({ t: 'tir', x: e.x + x, y: oy + y, laser: S.laser });
  },
  /** Sans tourelle, ou sans munitions, le mécha se défend à la foreuse : elle mord la bête la plus proche, à bout de bras. */
  pasForet(dt, c) {
    const e = this.exo; if (!c.tir || e.base) return; const b = this.proche(e.x, e.y, FORET.portee), v = b ? [b.x - e.x, b.y - e.y] : c.vise ? [c.vise[0] - e.x, c.vise[1] - e.y] : [e.dir, 0.1], l = Math.hypot(...v) || 1; e.bras = [v[0] / l, v[1] / l]; e.allonge = b ? Math.max(1.2, l - 0.45 * GROS[b.g]) : 2; e.brandi = 0.12; if (Math.abs(v[0]) > 0.3) e.dir = Math.sign(v[0]); if (!b) return; if (l > FORET.fente) for (const [k, q] of [['vx', 0], ['vy', 1]]) e[k] += (v[q] / l) * FORET.elan * dt; this.blesser(b, FORET.degats * this.S.fore * dt); e.mord = 0.12;
  },
  pasBalles(dt) {
    for (const b of this.balles) { b.t += dt; const l = Math.hypot(b.vx, b.vy) * dt, n = Math.ceil(l / 0.3); for (let k = 0; k < n && !b.fini; k++) { b.x += (b.vx * dt) / n; b.y += (b.vy * dt) / n; for (const o of this.betes) if (o.pv > 0 && Math.hypot(o.x - b.x, o.y - b.y) < GROS[o.g]) { this.blesser(o, b.d); b.fini = true; this.ev.push({ t: 'touche', x: b.x, y: b.y, laser: b.laser }); break; } if (!b.fini && this.plein(Math.floor(b.x), Math.floor(b.y))) { b.fini = true; this.ev.push({ t: 'impact', x: b.x - (b.vx * dt) / n, y: b.y - (b.vy * dt) / n, laser: b.laser }); } } if (b.t > 0.7) b.fini = true; } this.balles = this.balles.filter((b) => !b.fini);
  },
  // ——— Les galeries ———
  ouvertes() { return this.creux.filter((c) => c.gal && c.ouvert && !c.scelle); },
  bouche(c) { return [c.x + c.w / 2, c.y + c.h - 1.15]; },
  percee(c) { const [a, b] = GALERIE.attente; c.t = a + this.alea() * (b - a); const [x, y] = this.bouche(c); this.ev.push({ t: 'galerie', x, y }); },
  groupe() { const S = SORTIES[Math.min(2, this.chantier?.e ?? this.bas + 1)]; return S[Math.floor(this.alea() * S.length)]; },
  /** De temps en temps, des bêtes sortent d'une galerie ouverte ; elles vont au sas de l'étage. */
  pasGaleries(dt) {
    for (const c of this.ouvertes()) { c.t -= dt; if (c.t > 0) continue; const [a, b] = GALERIE.pause; c.t = a + this.alea() * (b - a); if (this.betes.filter((o) => o.pv > 0 && o.raid).length >= GALERIE.max || this.mode === 'panne') continue; const [x, y] = this.bouche(c); this.groupe().forEach((g, i) => { this.naitre(g, x + (i - 1) * 0.5, y + 0.6, -1); const o = this.betes[this.betes.length - 1]; Object.assign(o, { id: `r${(this.nR = (this.nR ?? 0) + 1)}_${this.graine}`, raid: true, etat: 'leve', t: -0.45 * i, but: (i & 1 ? PUITS[1] + 0.35 : PUITS[0] + 0.65) + (this.alea() - 0.5) * 0.3 }); }); this.ev.push({ t: 'sortie', x, y }); }
    if (this.betes.some((b) => b.raid) && (this.vDs !== this.version || !this.Ds)) { this.vDs = this.version; this.Ds = this.carte(AXE, this.sol() + CALE); }
  },
  /** La galerie que le mécha peut fermer d'ici. */
  scellable() { const e = this.exo; for (const c of this.ouvertes()) { const [x, y] = this.bouche(c); if (Math.hypot(x - e.x, y - e.y) < GALERIE.prise) return { g: 'sceau', x, y: y - 0.2, c }; } return null; },
  sceller(c) { c.scelle = true; this.lumV = -1; const [x, y] = this.bouche(c); this.ev.push({ t: 'pose', g: 'sceau', x, y }); },
  // ——— La défense de l'étage ———
  vaut(k, n = this.def[k]) { const D = DEFENSE.systemes[k]; return D.v * (1 + D.pas) ** (n - 1); },
  /** Un niveau de plus à un système de défense, au prix d'un équipement du mécha. */
  prixDef(k) { return this.def[k] < NIVEAU.max ? NIVEAU.prix(this.def[k]) : 0; },
  renforcer(k) { const p = this.prixDef(k); if (!p || this.tx < p) return false; this.tx -= p; this.def[k]++; this.ev.push({ t: 'achat' }); return true; },
  malus() { return Math.min(DEFENSE.plafond, Math.ceil(this.intrus - 1e-6) * DEFENSE.malus); },
  /** Un coup sur le sas, en points ; le sas est noté en %. */
  entamer(d, x) { this.sas = Math.max(0, this.sas - (d * 100) / this.vaut('sas')); this.ev.push({ t: 'sas', x, y: this.sol() + CALE + SAS - 0.4 }); },
  penetrer(g) { this.intrus += POIDS_BETE[g]; const j = this.journal[0]; if (j && this.heures - j.h < 0.02 && j.n) j.entres++; else this.noter(1, 0, 1); this.ev.push({ t: 'entrees', n: 1 }); },
  noter(n, tues, entres) { this.journal.unshift({ h: this.heures, n, tues, entres }); this.journal.length = Math.min(4, this.journal.length); },
  /** Les deux tourelles, pendues aux consoles du col, sous la porte. */
  tourelles() { const y = this.sol() + CALE + SAS + 0.8; return [[PUITS[0] + 0.55, y], [PUITS[1] + 0.45, y]]; },
  pasSas(dt) {
    const D = DEFENSE.systemes.tourelle; this.tourelles().forEach(([x, y], i) => { const t = this.tours[i], b = this.munitions > 0 ? this.proche(x, y, D.portee) : null; t.tir = b ? 1 : 0; if (!b) { t.cible = null; return; } t.cible = [b.x, b.y]; t.a = Math.atan2(b.y - y, b.x - x); this.blesser(b, this.vaut('tourelle') * dt); this.munitions = Math.max(0, this.munitions - MUNITIONS.tourelle * dt); });
  },
  /** Le joueur est à la base, pas aux commandes : la même attaque, calculée d'un coup. */
  assaut(groupe) {
    let feu = this.munitions > 0 ? 2 * this.vaut('tourelle') * DEFENSE.feu : 0, tues = 0; const R = []; this.munitions = Math.max(0, this.munitions - 2 * MUNITIONS.tourelle * DEFENSE.feu); for (const g of groupe) { if (feu >= BETES[g].pv) { feu -= BETES[g].pv; tues++; } else { R.push(g); feu = 0; } }
    for (const g of R) this.sas = Math.max(0, this.sas - (BETES[g].mal * 9 * 100) / this.vaut('sas')); const entres = this.sas <= 0 ? R.length : 0; if (entres) for (const g of R) this.intrus += POIDS_BETE[g]; this.noter(groupe.length, groupe.length - entres, entres); this.ev.push({ t: 'assaut', n: groupe.length, entres });
  },
  /** L'heure qui passe : la chasse aux intrus, le sas remis en état, et les sorties seulement si le joueur est là. */
  garde(h, present) { if (this.mode !== 'repos') return; if (present) for (const c of this.ouvertes()) if (this.alea() < 1 - Math.exp(-GALERIE.heure * h)) this.assaut(this.groupe()); this.intrus = Math.max(0, this.intrus - this.vaut('garde') * h); if (this.intrus <= 0) this.sas = Math.min(100, this.sas + DEFENSE.repare * h); },
  // ——— La lumière ———
  /** Ce qui est éclairé sans le mécha : les étages, les lampes posées, les sceaux, la lave. De 0 à 1, case par case. */
  pasLueur(dt) {
    this.lumT = (this.lumT ?? 0) - dt; const cle = this.version * 1000 + this.places.length; if (this.lumV === cle && (!this.laveVif || this.lumT > 0)) return; this.lumV = cle; this.lumT = 0.15; const V = this.lum; V.fill(0); const rect = (x0, y0, x1, y1) => { for (let y = Math.max(0, y0); y <= Math.min(H - 1, y1); y++) for (let x = Math.max(0, x0); x <= Math.min(L - 1, x1); x++) V[y * L + x] = 1; }, rond = (cx, cy, r) => { const q = Math.ceil(r); for (let y = Math.floor(cy) - q; y <= cy + q; y++) for (let x = Math.floor(cx) - q; x <= cx + q; x++) if (this.dans(x, y)) { const k = cl((r - Math.hypot(x + 0.5 - cx, y + 0.5 - cy)) / LUEUR.flou, 0, 1); if (k > V[y * L + x]) V[y * L + x] = k; } };
    for (let e = 0; e <= this.bas; e++) { const s = ETAGES[e].sol; rect(PUITS[0] - AILE - 2, s - HAUT - 2, PUITS[1] + AILE + 2, s + 1); } rect(PUITS[0] - 2, 0, PUITS[1] + 2, this.sol() + CALE + 1); rond(AXE, this.sol() + CALE + 1, 5); if (this.chantier) for (const k of this.places) { const p = this.lampesPosees()[k]; if (p) rond(p.x, p.y + 1.6, LUEUR.lampe); } for (const c of this.creux) if (c.scelle) { const [x, y] = this.bouche(c); rond(x, y, LUEUR.sceau); } if (this.laveVif) for (let i = L; i < L * H - L; i++) if (this.lave[i] > 0.15 && (i & 1) === ((i / L) & 1)) rond((i % L) + 0.5, Math.floor(i / L) + 0.5, LUEUR.lave * (1 - 0.6 * cl(this.ageL[i] / 13, 0, 1)));
  },
  /** Le mécha voit-il cette case ? */
  visible(x, y) { const e = this.exo, i = Math.floor(y) * L + Math.floor(x); return this.lum[i] > 0.3 || Math.hypot(x - e.x, y - e.y) < this.S.vue + 1.1; },
};
