// D1651 : la descente. Le jeu (Descente.svelte) donne l'étage en chantier, le mécha et l'horloge ; cette page joue, puis dit au
// serveur ce que le mécha remonte. Le serveur tient les comptes (crates/moteur/src/excavation.rs) : ici, rien n'est payé.
import { Mine, plan } from './mine.js';
import { Effets } from './effets.js';
import { Rendu2D } from './rendu2d.js';
import * as Vues from './vues.js';
import { Sons, arrives } from './sons.js';
import { Affichage } from './affichage.js';
import { Oeil, OeilPlat, PLONGEE } from './camera.js';
import { ETAGES, EQUIPEMENTS, CHASSIS, FAMILLES, MINERAIS, VIDE, RIEN, AXE, SOL, L } from './regles.js';

const lien = window.parent.__excavation;
const $ = (s) => document.querySelector(s), cl = (v, a, b) => Math.max(a, Math.min(b, v)), mel = (a, b, t) => a + (b - a) * t, lis = (a, b, v) => { const t = cl((v - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); };
const lire = (k) => { try { return localStorage.getItem(k); } catch { return null; } }, ecrire = (k, v) => { try { if (v === null) localStorage.removeItem(k); else localStorage.setItem(k, v); } catch { /* navigation privée : rien ne se garde */ } };

// ——— Les valeurs du jeu : donnees/excavation.toml fait foi ———
{
  const c = lien.catalogue;
  for (const f of c.famille) if (FAMILLES[f.id]) FAMILLES[f.id].pas = f.par_niveau;
  for (const o of c.equipement) Object.assign(EQUIPEMENTS.find((e) => e.id === o.id) ?? {}, { v: o.effet, mw: o.mw, ...(o.frein ? { frein: o.frein } : {}), ...(o.coups ? { portee: o.portee, cad: o.cadence, vb: o.vitesse_balle, coups: o.coups } : {}) });
  for (const o of c.chassis) Object.assign(CHASSIS.find((e) => e.id === o.id) ?? {}, { libres: o.libres, vit: o.vitesse, fore: o.forage, soute: o.soute, armure: o.armure, refuse: o.refuse });
  for (const o of c.etage) { const E = ETAGES.find((e) => e.m === o.m); if (E?.recherche) { E.kg = o.kg_cube; E.caisses = o.caisses; } }
  for (const M of MINERAIS) if (M?.kg) M.kg = c.kg_minerai[M.id] ?? M.kg;
}

// ——— La mine : celle du serveur, telle qu'on l'avait laissée sur cet appareil ———
const rang = ETAGES.findIndex((e) => e.m === lien.etage.m), CLE = `fondation-excavation-${lien.etage.m}-${lien.etage.debut}`, KG_COUP = lien.catalogue.kg_coup;
/** Les cubes déjà remontés, tels que le serveur les garde : un bit par cube plein, dans l'ordre de la mine. */
const bits = (pris) => [...pris].flatMap((c) => { const q = parseInt(c, 16); return [q & 1, (q >> 1) & 1, (q >> 2) & 1, (q >> 3) & 1]; });
/** L'équipement du mécha, comme le lit mecha.js. */
function monture() {
  const u = lien.mecha, stock = u.equipements.map((e) => ({ id: e.id, t: e.objet, n: e.niveau })), fixes = {}, libres = [];
  for (const e of u.equipements) if (e.monte) { const f = EQUIPEMENTS.find((o) => o.id === e.objet).f; if (FAMILLES[f].fixe) fixes[f] = e.id; else libres.push(e.id); }
  const n = CHASSIS.find((c) => c.id === u.chassis).libres; while (libres.length < n) libres.push(0);
  return { chassis: u.chassis, garage: [u.chassis], fixes, libres, stock, suivant: 1 + Math.max(0, ...stock.map((o) => o.id)) };
}
function neuve() {
  const v = lien.etage.mine, m = new Mine(v); if (rang > 1) { m.bas = rang - 1; m.amenager(rang - 1); } m.semer(rang, v + rang * 101);
  m.chantier = { e: rang, equipe: 'louee', h: 0, credit: 0, depuis: 0, loyer: 0 }; return m;
}
function preparer() {
  ETAGES[rang].recherche = { ...ETAGES[rang].recherche, h: (lien.fin - lien.etage.debut) / 3600, robots: lien.robots };
  const plein = [...neuve().reg.cases].map((c, i) => (c ? i : -1)).filter((i) => i >= 0), B = bits(lien.etage.pris); let m = null;
  // L'entraînement (D2011) part toujours d'une mine neuve et ne garde rien sur l'appareil.
  try { const s = lien.entrainement ? null : lire(CLE); m = s ? Mine.reprendre(s) : null; } catch { m = null; } if (!m || m.chantier?.e !== rang) m = neuve();
  m.heure = () => (lien.maintenant() - lien.etage.debut) / 3600; m.mode = 'repos'; m.cfg = monture(); m.regler(); m.degats = lien.degats; m.hs = false; m.etat = 100 - m.degats; m.munitions = Math.floor(lien.munitions / KG_COUP); m.sas = 100; m.intrus = 0;
  // Ce que le serveur a déjà reçu n'est plus dans la roche, même si on creusait sur un autre appareil.
  plein.forEach((i, k) => { if (!B[k] || !m.reg.cases[i]) return; m.reg.cases[i] = 0; m.reg.pris.cubes++; if (m.t[i] !== VIDE) { m.t[i] = VIDE; m.q[i] = RIEN; m.sorti[i] = 1; } }); m.reg.pris.cubes = lien.etage.cubes_pris; m.reg.permis = Math.max(m.reg.permis, lien.etage.permis);
  for (const k of lien.etage.caisses) if (m.reg.caisses[k]) { m.reg.caisses[k].du = false; const c = m.caisses.find((o) => o.k === k); if (c) c.pris = true; }
  // L'équipe a continué sans nous.
  const h = Math.min(m.heure(), ETAGES[rang].recherche.h - 1e-3) - m.chantier.h; if (h > 0) m.avancer(h); m.change(); m.reperer(); m.ev.length = 0; return m;
}
const m = preparer(), garder = () => { if (!lien.entrainement) ecrire(CLE, m.garder()); };
if (!lien.entrainement) try { for (const k of Object.keys(localStorage)) if (k.startsWith('fondation-excavation-') && k !== CLE) localStorage.removeItem(k); } catch { /* rien à ranger */ }

// ——— Le serveur : une remontée après l'autre, dans l'ordre ———
let coups0 = 0, entres = 0, file = Promise.resolve(), ferme = false; const bilan = { cubes: 0, roche: 0, minerai: 0 };
const tirs = () => { const n = m.munitions + (m.exo.coups ?? 0), k = Math.max(0, Math.round(coups0 - n)); coups0 = n; return k; };
function envoyer(cubes, caisses, fini) {
  const r = { cubes, caisses, coups: tirs(), degats: Math.round(m.degats * 10) / 10, entres, fini }; entres = 0;
  file = file.then(async () => { const { ok, texte, code } = await lien.remonter(r); if (ok) { for (const i of cubes) compter(i); return; } if (code === 'etage_fini') { if (m.chantier && m.mode === 'pilote') m.ouvrir(); } else ui.mot('Remontée refusée', '#ff5f5f', 5, texte); });
}
const contenu = [...neuve().reg.cases];
function compter(i) { const M = MINERAIS[contenu[i]]; bilan.cubes++; if (M?.kg) bilan.minerai += M.kg; else bilan.roche += ETAGES[rang].kg; }
async function sortir() { if (ferme) return; ferme = true; $('#jeu').hidden = true; envoyer([], [], true); garder(); await file; if (!m.chantier) ecrire(CLE, null); lien.fermer(bilan); }

// ——— L'image : la qualité suit la machine ———
const LENT = matchMedia('(prefers-reduced-motion: reduce)').matches;
const fx = new Effets(), sons = new Sons(); let cam = new Oeil();
let gele = false, avant = 0, reste = 0, T = 0, loupe = 1, demandes = {}; const touches = new Set(), tenus = new Set();
const MARCHES = [['haute', 1], ['haute', 0.8], ['moyenne', 1], ['moyenne', 0.8], ['basse', 1], ['basse', 0.8], ['basse', 0.62]]; let marche = 0, toile = $('#mine'), rendu = null, qualite = 'haute', images = [], tour = 0, pret = false, perdu = 0, attendu = null, sans = false, plat = false, carte = true;
/** Par où commencer : le nom de la carte graphique dit presque tout. Sans carte, −1 : la descente se fait en 2D ; une petite carte intégrée ou un téléphone, une marche plus bas. */
function depart() {
  try {
    const g = document.createElement('canvas').getContext('webgl2'); if (!g) return -1; const d = g.getExtension('WEBGL_debug_renderer_info'), n = String(g.getParameter(d ? d.UNMASKED_RENDERER_WEBGL : g.RENDERER)); g.getExtension('WEBGL_lose_context')?.loseContext(); const doigt = matchMedia('(pointer: coarse)').matches;
    if (/swiftshader|llvmpipe|software|basic render/i.test(n)) return -1; if (/adreno[^0-9]*[2-5]\d\d\b|mali-(4|t|g[1-6]\d\b)|powervr|videocore|\bgma\b/i.test(n)) return 5;
    if (/intel/i.test(n) && !/iris|arc/i.test(n)) return 4; if (/geforce (gt |mx)?\d{3}m?x?\b|radeon (hd|r[2-5])/i.test(n)) return 4; if (/iris|vega|radeon\(tm\) graphics|radeon graphics|adreno|mali|apple/i.test(n) || doigt) return 2; return 0;
  } catch { return 2; }
}
/** Prépare une image à côté, puis la met en place : rien ne se fige. */
async function affichage(q, neuve = false) {
  const moi = ++tour; qualite = q; images = [];
  try {
    /* la 3D ne se charge que si elle sert : en 2D, rien de tout cela n'occupe la mémoire */ const { Rendu3D, QUALITES } = await import('./rendu3d.js'); if (moi !== tour) return; fx.nb = QUALITES[q].nb;
    if (rendu && !neuve) { await rendu.qualite(q); images = []; if (moi === tour) pret = true; return; } const t = toile.cloneNode(false), r = await (attendu = new Rendu3D(t, q)).qualite(q); if (moi !== tour) { r.M.g.getExtension('WEBGL_lose_context')?.loseContext(); return; }
    poser(t, r); r.finesse = MARCHES[marche][1]; Vues.essaie(true);
    // la carte graphique a lâché : le jeu attend, l'image se refait une fois, au plus léger
    t.addEventListener('webglcontextlost', (e) => { e.preventDefault(); if (rendu !== r) return; rendu = null; pret = false; if (perdu++) return changer(true, 'auto', 'La carte graphique ne répond plus'); marche = 4; affichage('basse'); });
  } catch (e) { console.warn('Image en 3D indisponible :', e.message); if (moi === tour) changer(true, 'auto'); }
}
/** Met une toile en place, et rend la mémoire de l'ancienne. */
function poser(t, r) { const vieux = rendu; t.style.opacity = 1; toile.replaceWith(t); toile = t; rendu = r; pret = true; images = []; patience = 50; cam = r.nom === '2D' ? new OeilPlat(cam.o ?? cam) : (cam.o ?? cam); if (vieux && vieux !== r && vieux.nom === '3D') vieux.M.g.getExtension('WEBGL_lose_context')?.loseContext(); }
/** La vue en 2D (D2087) : la même mine, les mêmes gestes, sans carte graphique. */
async function enPlat() { const moi = ++tour, t = toile.cloneNode(false), r = (attendu = new Rendu2D(t)); await r.qualite(); if (moi !== tour) return; /* sans carte graphique, la version sobre tout de suite */ if (!carte) r.marche(2); fx.nb = r.q.nb; poser(t, r); Vues.essaie(false); }
/** Change de vue, même en pleine descente : la partie ne s'arrête pas. garde : '2d' ou '3d', choisi par le joueur ; 'auto', l'appareil peine. */
function changer(v, garde, pourquoi = '') { if (garde && !(garde === 'auto' && Vues.vue() === '2d')) Vues.garde(garde); if (v === plat && (pret || tour)) return; plat = v; bouton(); if (pourquoi) ui.mot('Vue en 2D', '#43d1ff', 5, pourquoi); if (!v) { perdu = 0; marche = Math.max(0, depart()); return affichage(MARCHES[marche][0], true); } if (m.mode === 'eveil') m.temps = Math.max(0, m.temps); return enPlat(); }
function bouton() { $('#vue').hidden = !carte; document.body.dataset.plat = plat ? 1 : 0; }
$('#vue').onclick = (e) => { e.currentTarget.blur(); changer(!plat, plat ? '3d' : '2d'); };
/** Pas d'image, pas de descente : le chantier continue tout seul. */
function impossible(pourquoi) { sans = true; rendu = null; pret = false; $('#jeu').hidden = true; const a = $('#attente'); a.hidden = false; a.className = 'non'; a.innerHTML = `${pourquoi}<small>Le chantier continue sans le mécha</small>`; if (m.mode !== 'repos') { m.garer(); m.ev.length = 0; envoyer([], [], true); garder(); } }
/** Ce que coûte vraiment une image, carte graphique comprise, en millisecondes. */
function cout() { const g = rendu?.M?.g; if (!g) return 0; const px = new Uint8Array(4), C = []; for (let i = 0; i < 3; i++) { const t = performance.now(); image(0); g.bindFramebuffer(g.FRAMEBUFFER, null); g.readPixels(0, 0, 1, 1, g.RGBA, g.UNSIGNED_BYTE, px); C.push(performance.now() - t); } return C.sort((a, b) => a - b)[1]; }
/** Une seconde d'images trop lentes, et par notre faute : on descend d'une marche, d'abord moins de points, puis moins d'effets ; de plusieurs si on est loin du compte. Un ordinateur occupé ailleurs ne fait rien perdre. */
let patience = 50;
function surveiller(dt) { if (plat && pret && dt > 0 && dt < 0.25 && !document.hidden) { /* en 2D, trente images par seconde suffisent */ images.push(dt); /* une petite machine s'allège en deux secondes */ const N = rendu.rang ? 50 : 24; if (images.length < N) return; const M = images.sort((a, b) => a - b)[Math.floor(N * 0.7)]; images = []; if (M > 0.036 && rendu.rang < 3) { rendu.marche(rendu.rang + (M > 0.07 ? 2 : 1)); fx.nb = rendu.q.nb; } return; } if (!pret || dt <= 0 || dt > 0.25 || document.hidden) return; images.push(dt); if (images.length < patience) return; const M = images.sort((a, b) => a - b)[Math.floor(patience * 0.7)]; images = []; /* aux dernières marches, trente images par seconde suffisent */ const bas = marche > 3; if (M <= (bas ? 0.034 : 0.0245)) { patience = 50; return; } const c = cout(); if (c > (bas ? 27 : 14)) { patience = 50; descendre(c > 60 ? 4 : c > 34 ? 2 : 1); } else patience = 600; }
function descendre(n) { if (marche === MARCHES.length - 1) { if (Vues.vue() !== '3d') changer(true, 'auto', 'Cet appareil peine en 3D'); return; } marche = Math.min(MARCHES.length - 1, marche + n); const [q, f] = MARCHES[marche]; if (rendu) rendu.finesse = f; if (q !== qualite) affichage(q); }

// ——— Commandes ———
function geste(g, oui) { sons.reveiller(); if (g === 'poser' || g === 'tirer') { if (oui) tenus.add(g); else tenus.delete(g); } else if (oui && g === 'son') { sons.muter(); ecrire('fondation-descente-muet', sons.muet ? '1' : null); ui.muet(sons.muet); } else if (oui) demandes[g] = true; }
const ui = new Affichage(geste, lien.nom); if (lire('fondation-descente-muet')) { sons.muter(); ui.muet(true); }
const SENS = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1], KeyA: [-1, 0], KeyD: [1, 0], KeyW: [0, -1], KeyS: [0, 1] };
addEventListener('keydown', (e) => {
  if (e.ctrlKey || e.metaKey || e.altKey) return; sons.reveiller(); const c = e.code, k = e.key.toLowerCase();
  if (e.key === 'Escape') { e.preventDefault(); if (m.mode === 'repos') { if (sans) lien.fermer(bilan); else if (!ferme) { ferme = true; lien.fermer(bilan); } } else if (m.mode === 'pilote') demandes.rendre = true; else if (m.mode === 'amarre') demandes.passe = true; return; }
  if (m.mode === 'repos') return; if (SENS[c]) { touches.add(c); e.preventDefault(); return; } if (k === 'e' || k === 'f') { tenus.add(k === 'e' ? 'poser' : 'tirer'); return; } if (c === 'Space') { e.preventDefault(); if (!e.repeat) geste('sonar', true); return; } if (e.repeat) return; if (k === 'm') geste('son', true); else if (k === 'v') { if (carte) $('#vue').click(); } else if (e.key === 'Enter') { e.preventDefault(); demandes.passe = true; }
});
addEventListener('keyup', (e) => { touches.delete(e.code); const k = e.key.toLowerCase(); if (k === 'e') tenus.delete('poser'); else if (k === 'f') tenus.delete('tirer'); }); addEventListener('blur', () => { touches.clear(); tenus.clear(); souris.tir = false; });
// À la souris : elle vise, le clic gauche tire, ou frappe à la foreuse. [F] vise tout seul la créature la plus proche.
const souris = { u: 0.5, v: 0.5, la: false, tir: false }, libre = (e) => !e.target.closest?.('button'), viser = (e) => { if (e.pointerType !== 'mouse') return; souris.u = e.clientX / (innerWidth || 1); souris.v = e.clientY / (innerHeight || 1); souris.la = true; };
addEventListener('pointermove', viser); addEventListener('pointerup', (e) => { if (e.pointerType === 'mouse' && e.button === 0) souris.tir = false; });
addEventListener('pointerdown', (e) => { if (e.pointerType !== 'mouse' || m.mode !== 'pilote' || !libre(e)) return; viser(e); if (e.button === 0) { souris.tir = true; e.preventDefault(); } });
// Au doigt : glisser dirige le mécha.
let manche = null; const M = $('#manche');
addEventListener('pointerdown', (e) => { sons.reveiller(); if (e.target.closest?.('#vue')) return; if (m.mode === 'eveil' || m.mode === 'amarre') demandes.passe = true; if (!libre(e) || e.pointerType === 'mouse' || m.mode !== 'pilote' || manche) return; manche = { id: e.pointerId, x: e.clientX, y: e.clientY, dx: 0, dy: 0 }; });
addEventListener('pointermove', (e) => { if (manche?.id !== e.pointerId) return; let dx = e.clientX - manche.x, dy = e.clientY - manche.y; const d = Math.hypot(dx, dy); if (d > 9 && M.hidden) { M.hidden = false; M.style.left = manche.x + 'px'; M.style.top = manche.y + 'px'; } if (d > 54) { dx *= 54 / d; dy *= 54 / d; } manche.dx = d < 9 ? 0 : dx / 54; manche.dy = d < 9 ? 0 : dy / 54; M.firstChild.style.transform = `translate(${dx}px,${dy}px)`; });
for (const n of ['pointerup', 'pointercancel']) addEventListener(n, (e) => { if (manche?.id !== e.pointerId) return; manche = null; M.hidden = true; });
addEventListener('wheel', (e) => { loupe = cl(loupe * (e.deltaY > 0 ? 1.13 : 0.885), 0.75, 1.8); }, { passive: true }); addEventListener('contextmenu', (e) => { if (libre(e)) e.preventDefault(); });
function commande() { let x = 0, y = 0; for (const t of touches) { x += SENS[t][0]; y += SENS[t][1]; } if (manche) { x += manche.dx; y += manche.dy; } const c = { x: cl(x, -1, 1), y: cl(y, -1, 1), poser: tenus.has('poser'), tir: souris.tir || tenus.has('tirer'), ...demandes }; if (souris.la && !tenus.has('tirer') && m.mode === 'pilote' && rendu) c.vise = rendu.vise(souris.u, souris.v, -1.15); demandes = {}; return c; }

// ——— La boucle ———
function evenements() {
  for (const e of m.ev) {
    fx.evenement(e, m); sons.evenement(e, m); ui.evenement(e, m);
    if (e.t === 'entrees') entres++; else if (e.t === 'assaut') entres += e.entres; else if (e.t === 'remonte') { envoyer(e.cubes, e.caisses, false); garder(); } else if (e.t === 'garde') sortir();
  } m.ev.length = 0;
}
function pas(dt, c) { m.pas(dt, c); evenements(); fx.continu(m, dt, rendu?.pointe); fx.milieu(m, dt, rendu?.posee); fx.pas(dt, m); }
let jauge = 0, saute = 0;
const DOIGT = matchMedia('(hover: none) and (pointer: coarse)').matches;
const camera = (dt, W, H) => cam.suivre(m, fx, dt, W / H, { T, LENT, loupe });
function image(dt) {
  T += dt; $('#attente').hidden = pret && !sans; if (!pret && !sans) $('#attente').style.setProperty('--part', Math.round((attendu?.part || (attendu?.M?.fait ?? 0) * 0.7) * 100) + '%');
  const W = innerWidth, H = innerHeight, jeu = ['pilote', 'rentre', 'panne'].includes(m.mode); if (m.mode !== 'repos' && W > 2 && H > 2 && rendu) { const c = camera(dt, W, H); rendu.taille(Math.min(devicePixelRatio || 1, 1.5)); rendu.image(m, c, fx, T, dt); } sons.suivre(m, rendu?.poses, rendu?.posee); ui.pas(dt);
  document.body.classList.toggle('sobre', plat && !!rendu?.r?.sobre); $('#jeu').hidden = !jeu || !rendu || ferme; document.body.classList.toggle('arme', jeu && !!m.S.tir);
  if (jeu && rendu) ui.pilote(m, (x, y) => { const [u, v] = rendu.proj(x, y, -0.9); return [u * W, v * H]; }, W, H, !plat || (jauge -= dt) <= 0 && !!(jauge = 0.12)); else $('#voile').style.opacity = 0;
}
function tic(t) { requestAnimationFrame(tic); const brut = avant ? (t - avant) / 1000 : 0, dt = Math.min(0.1, brut); avant = t; if (gele) return; if (!pret || m.mode === 'repos') return image(0); surveiller(brut); /* un Broyeur qui tombe, une panne : le temps se retient un instant */ fx.ralenti = Math.max(0, fx.ralenti - dt); const vif = fx.ralenti > 0 && !LENT ? dt * 0.35 : dt; reste = Math.min(0.1, reste + vif); while (reste >= 1 / 60 && m.mode !== 'repos') { pas(1 / 60, commande()); reste -= 1 / 60; }
  /* la 2D est la vue économe : soixante images au plus sur un écran rapide, trente au doigt ou sur une petite machine */ saute += vif; if (plat && saute < (DOIGT || rendu?.r?.sobre ? 0.0265 : 0.0155)) return; image(saute); saute = 0; }
addEventListener('pagehide', garder);

/** L'image d'abord, puis le serveur, puis la descente. La première fois de la visite, on plonge depuis la colonie. */
async function ouvrir() {
  requestAnimationFrame(tic); const n = depart(); if (Vues.tombee() && Vues.vue() !== '2d') Vues.garde('auto'); carte = n >= 0; plat = !carte || ['2d', 'auto'].includes(Vues.vue()); bouton();
  if (plat) await enPlat(); else { qualite = MARCHES[(marche = n)][0]; await affichage(qualite); } while (!pret && !sans) await new Promise((r) => setTimeout(r, 50)); await arrives; if (sans || ferme) return; const { ok, texte } = await lien.descendre(); if (!ok) return impossible(texte); if (ferme) return;
  coups0 = m.munitions; if (!m.prendre()) return impossible('Le mécha demande plus d’énergie que son générateur n’en donne'); let vue = false; try { vue = !!sessionStorage.getItem('fondation-descente-vue'); sessionStorage.setItem('fondation-descente-vue', '1'); } catch { /* sans mémoire */ } if (!vue && !LENT && !plat) m.temps = -PLONGEE;
  if (lien.entrainement) setTimeout(() => ui.mot('Entraînement', '#5fe0a0', 7, 'Pour garder ce que tu creuses, ouvre un étage : Excavation, onglet Étages.'), (m.temps < 0 ? PLONGEE : 0) * 1000 + 600);
}
ouvrir();

/** Pour les essais : figer le temps, avancer pas à pas. */
window.Jeu = { plan, m, fx, get cam() { return cam; }, get plat() { return plat; }, changer, ui, sons, L, bilan, get rendu() { return rendu; }, get pret() { return pret; }, get sans() { return sans; }, get qualite() { return qualite; }, geler(v = true) { gele = v; }, avancer(s, c = {}) { for (let i = 0; i < Math.round(s * 60) && m.mode !== 'repos'; i++) { pas(1 / 60, typeof c === 'function' ? c(m) : c); T += 1 / 60; if (rendu) camera(1 / 60, innerWidth, innerHeight); } image(1 / 60); return { t: +m.temps.toFixed(1), x: +m.exo.x.toFixed(2), y: +m.exo.y.toFixed(2), etat: Math.round(m.etat), mode: m.mode }; }, image: () => image(1 / 60) };
