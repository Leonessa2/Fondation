// Entrée du moteur des scènes d'atelier (Fonderie, Façonneuse, Assembleuse, Constructeur). Même usage que l'ancien moteur du jeu : `creer`
// rend un cadre à placer dans la page, `dessiner` calcule une image, `figer` arrête le cycle, `plafonner` borne la qualité,
// `liberer` rend la carte graphique. La qualité se choisit seule d'après le coût mesuré, ou au bouton ; trop lent : image fixe.
import { Rendu, NIVEAUX, CADRE, grainer } from './rendu.js';
import { Etat } from './gestes.js';

const POSTE = { moule: 'lingot', metal: 'fer' }; // le poste de coulée : forme et métal de la recette
/** Chaque scène a son fichier, demandé seulement par la page qui la montre. */
const FICHIERS = {
  o: () => import('./fonderie.js').then((m) => () => m.fonderie(POSTE)), sf: () => import('./faconneuse.js').then((m) => m.faconneuse), sa: () => import('./assembleuse.js').then((m) => m.assembleuse), sc: () => import('./constructeur.js').then((m) => m.constructeur),
  ce: () => import('./centrale.js').then((m) => m.centrale), re: () => import('./recycleur.js').then((m) => m.recycleur), rf: () => import('./raffinerie.js').then((m) => m.raffinerie), fu: () => import('./fusionneur.js').then((m) => m.fusionneur),
  ch: () => import('./chantier.js').then((m) => m.chantier), cm: () => import('./commandement.js').then((m) => m.ciel()), en: () => import('./entrepot.js').then((m) => m.entrepot), cu: () => import('./cuisine.js').then((m) => m.cuisine), qu: () => import('./quai.js').then((m) => m.paysage()), ga: () => import('./gare.js').then((m) => m.gare), la: () => import('./labo.js').then((m) => m.labo), lm: () => import('./lance-missiles.js').then((m) => m.lanceMissiles), ex: () => import('./excavation.js').then((m) => m.excavation), pe: () => import('./perimetre.js').then((m) => m.perimetre), sp: () => import('./spatioport.js').then((m) => m.spatioport), ca: () => import('./caserne.js').then((m) => m.caserne), bo: () => import('./bourse.js').then((m) => m.tableaux()),
};
const VUES = {}; let FIGE = null, HORLOGE = null, PLAFOND = 0;
export { NIVEAUX, CADRE };

// ── qualité automatique
const FIXE = NIVEAUX.length, POIDS = [3.3, 2.1, 0.95, 0.62]; // coût relatif des quatre niveaux, mesuré
const BUDGET = 9, LIMITE = 24; // ms de carte graphique par image : visé, puis maximum supporté en « Basse » avant l'image fixe
const MEM = (() => { try { return JSON.parse(localStorage.getItem('fo-ateliers')) || {}; } catch { return {}; } })(); // { ms, le, choix } : coût en « Moyenne », quand, et niveau choisi au bouton
const garder = () => { try { localStorage.setItem('fo-ateliers', JSON.stringify(MEM)); } catch { /* navigation privée */ } };
const retenir = (ms) => { MEM.ms = Math.round(ms * 100) / 100; MEM.le = Date.now(); garder(); };
const choisir = (ms) => { for (let n = 0; n < FIXE; n++) if ((ms * POIDS[n]) / POIDS[2] <= BUDGET) return n; return (ms * POIDS[3]) / POIDS[2] <= LIMITE ? FIXE - 1 : FIXE; };
const auto = () => typeof MEM.choix !== 'number', lentConnu = () => MEM.ms && choisir(MEM.ms) === FIXE && Date.now() - MEM.le < 7 * 864e5; // on réessaie au bout d'une semaine
const niveauDe = (V) => V.force ?? Math.min(FIXE - 1, Math.max(PLAFOND, auto() ? V.niveau : MEM.choix));

export function creer(cle, image, niveau = null) {
  if (VUES[cle]) return VUES[cle].box;
  const box = document.createElement('div'); box.className = 'fo-vue'; const img = new Image(); img.src = image || ''; img.alt = ''; poser(img); box.append(img);
  const V = (VUES[cle] = { cle, box, force: niveau, E: new Etat(), sc: null, R: null });
  const b = (V.bouton = document.createElement('button')); b.type = 'button'; b.className = 'fo-qual'; b.title = 'Changer la qualité'; box.append(b);
  b.addEventListener('click', () => { MEM.choix = auto() ? PLAFOND : MEM.choix < FIXE ? MEM.choix + 1 : 'auto'; if (auto()) MEM.ms = 0; garder(); if (MEM.choix === FIXE) fixer(V, 'image fixe'); else if (!V.R) allumer(V); else if (auto()) { V.mesures = []; V.verif = false; } libeller(V); });
  if (niveau === null && (MEM.choix === FIXE || (auto() && lentConnu()))) fixer(V, 'image fixe'); else allumer(V);
  return box;
}
const poser = (e) => { e.style.cssText = 'position:absolute;inset:0;display:block;width:100%;height:100%'; };
function libeller(V) { const n = V.R ? NIVEAUX[niveauDe(V)].nom : 'Image fixe', t = 'Qualité : ' + (auto() ? 'auto, ' : '') + n.toLowerCase(); if (V.bouton.textContent !== t) V.bouton.textContent = t; }
/** Prend une carte graphique toute neuve : à la création, ou quand on quitte l'image fixe au bouton. */
function allumer(V) {
  V.can?.remove(); const can = (V.can = document.createElement('canvas')); poser(can); can.style.opacity = 0; V.bouton.before(can); V.box.dataset.etat = 'préparation';
  Object.assign(V, { niveau: MEM.ms ? Math.min(FIXE - 1, choisir(MEM.ms)) : 2, sc: null, brute: null, etape: 0, images: 0, mesures: [], verif: false, vu: true, tic: 0, ecart: 16.7, der: 0, ms: 0 });
  can.addEventListener('webglcontextlost', () => { if (V.can === can) fixer(V, 'image fixe'); });
  V.R = Rendu.creer(can); if (!V.R) return fixer(V, 'sans 3D');
  if (!V.faire) FICHIERS[V.cle]().then((f) => { V.faire = f; }, (e) => { console.warn('Scène ' + V.cle + ' :', e.message); fixer(V, 'échec'); });
  V.obs = new IntersectionObserver((e) => { V.vu = e[e.length - 1].isIntersecting; }); V.obs.observe(V.box); libeller(V);
}
/** L'image fixe reste seule à l'écran, et la carte graphique est rendue. */
function fixer(V, etat) { if (V.box.dataset.etat === 'échec') return; V.box.dataset.etat = etat; if (V.can) V.can.style.display = 'none'; V.obs?.disconnect(); const R = V.R; V.R = null; R?.liberer(); libeller(V); }

export function dessiner(cle, t) {
  const V = VUES[cle]; if (!V || !V.R) return false;
  if (V.R.gl.isContextLost()) { fixer(V, 'image fixe'); return false; } // carte perdue : sans cela, surface blanche à l'écran
  if (!V.sc) {
    try { // une étape par image, pour ne jamais figer la page : sculpter et lancer la compilation, peindre le grain, puis charger quand tout est compilé
      if (!V.faire) return false; const neuf = V.box.dataset.etat !== 'prêt'; if (!V.brute) { V.brute = V.faire(); V.R.preparer(V.brute); if (neuf) return false; } if (V.etape === 0) { grainer(); V.etape = 1; if (neuf) return false; } if (!V.R.pret()) return false;
      V.sc = V.brute; V.brute = null; V.R.charger(V.sc); V.box.dataset.etat = 'prêt'; } catch (e) { console.warn('Scène ' + cle + ' :', e.message); fixer(V, 'échec'); return false; }
  }
  if (FIGE === null && V.force === null) { // cadence : 60 à 75 images par seconde si l'image est légère, 30 à 36 sinon ; rien hors de l'écran
    if (!V.vu) return false; if (V.der) V.ecart += (Math.min(50, Math.max(4, t - V.der)) - V.ecart) * 0.05; V.der = t; const but = V.ms && V.ms < 4 ? 75 : 36, saut = Math.max(1, Math.ceil(1000 / V.ecart / but - 0.05)); if (V.images > 1 && V.tic++ % saut) return false;
  }
  const l = V.box.clientWidth * Math.min(2, devicePixelRatio || 1) || CADRE.L, n = niveauDe(V); V.R.regler(l, n);
  const s = (FIGE ?? (t / 1000 / V.sc.T) % 1) * V.sc.T, chrono = V.force === null && auto() && !document.hidden && V.images > 1 && (V.mesures.length < 6 || V.images % 300 === 0), a = chrono ? performance.now() : 0;
  V.E.raz(); V.sc.pose(s, V.E, t / 1000); V.R.dessiner(V.E, s, HORLOGE ?? (FIGE === null ? t / 1000 : s)); if (V.images++ === 1) V.can.style.opacity = 1;
  if (chrono) mesurer(V, n, a); libeller(V); return true;
}
/** Six images chronométrées au départ (on garde la plus rapide : une carte au repos démarre lentement), six autres au niveau
 *  choisi pour le vérifier, puis une de temps en temps. */
function mesurer(V, n, a) {
  V.R.attendre(); const d = performance.now() - a;
  if (V.mesures.length < 6) {
    V.mesures.push(d); if (V.mesures.length < 6) return; V.ms = Math.min(...V.mesures);
    if (V.verif) { retenir((V.ms * POIDS[2]) / POIDS[n]); if (V.ms > BUDGET * 1.5) { if (n < FIXE - 1) { V.niveau = n + 1; V.mesures = []; } else if (V.ms > LIMITE) fixer(V, 'image fixe'); } return; }
  }
  else { V.lents = d > LIMITE * 1.6 ? (V.lents || 0) + 1 : 0; if (V.lents < 2) return; V.lents = 0; V.ms = d; }
  const moyenne = (V.ms * POIDS[2]) / POIDS[n]; retenir(moyenne); const k = choisir(moyenne);
  if (k === FIXE) fixer(V, 'image fixe'); else { V.ms = (moyenne * POIDS[Math.max(k, PLAFOND)]) / POIDS[2]; V.niveau = k; V.verif = true; V.mesures = []; }
}
/** Fige le cycle à l'instant c (de 0 à 1), null pour repartir. `horloge` fige aussi écrans et air chaud. */
export function figer(c, horloge = null) { FIGE = c; HORLOGE = horloge; }
/** Borne la qualité : 0 pour « Très haute » permise, 1 pour « Haute » au mieux, 2 pour « Moyenne » au mieux. */
export function plafonner(n) { PLAFOND = Math.min(FIXE - 1, Math.max(0, n)); }
/** Le poste de coulée de la Fonderie : son moule et son métal ; la scène se refait si l'un des deux change. */
export function regler(moule, metal) { if (POSTE.moule === moule && POSTE.metal === metal) return; POSTE.moule = moule; POSTE.metal = metal; if (VUES.o) VUES.o.sc = null; }
export function vue(cle) { return VUES[cle]; }
export function liberer(cle) { const V = VUES[cle]; if (!V) return; V.obs?.disconnect(); const R = V.R; V.R = null; R?.liberer(); V.box.remove(); delete VUES[cle]; }
