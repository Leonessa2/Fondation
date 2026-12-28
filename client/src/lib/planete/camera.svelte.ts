// Le point de vue de la carte Planète : centre de l'écran, zoom, glissé, élan et voyages d'un lieu à l'autre.
import { untrack } from 'svelte';
import { ecart, niveauDe, NIVEAUX, zoomMax, type Point } from '../carte';
import { ui } from '../interface.svelte';

/** `bloque` : la prise en main n'a pas encore ouvert le zoom. À créer pendant l'ouverture de la page. */
export function creerCamera(carte: { largeur: number; hauteur: number }, bloque: () => boolean) {
  let largeur = $state(0);
  let hauteur = $state(0);
  let centre = $state<Point>([2400, 1500]);
  let z = $state(1);
  const echelle = $derived(Math.max(largeur / carte.largeur, hauteur / carte.hauteur) * z);
  const niveau = $derived(niveauDe(z));
  $effect(() => {
    ui.zoom = niveau;
  });
  /** Sur PC, le visiophone est posé sur la droite de la carte. */
  const libre = $derived(ui.etroit ? largeur : largeur - 298);

  function boucler([x, y]: Point): Point {
    const dans = (v: number, taille: number) => ((v % taille) + taille) % taille;
    return [dans(x, carte.largeur), dans(y, carte.hauteur)];
  }
  const borneZ = (v: number) => Math.max(1, Math.min(zoomMax(Math.max(largeur / carte.largeur, hauteur / carte.hauteur)), v));
  const moinsDeMouvement = () => window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  /** Change de zoom en gardant sous le curseur le même endroit de la carte. */
  function zoomer(vers: number, sx = largeur / 2, sy = hauteur / 2) {
    if (bloque()) return;
    arreter();
    poserZoom(vers, sx, sy);
  }
  function poserZoom(vers: number, sx: number, sy: number) {
    const avant = echelle;
    const x = centre[0] + (sx - largeur / 2) / avant;
    const y = centre[1] + (sy - hauteur / 2) / avant;
    z = borneZ(vers);
    centre = boucler([x - (sx - largeur / 2) / echelle, y - (sy - hauteur / 2) / echelle]);
  }
  // D1752 : le zoom glisse jusqu'à sa cible au lieu de sauter d'un cran à l'autre ; un cran de plus en route la repousse.
  let approche = $state(false);
  let trameZoom = 0;
  let zVise = 1;
  let ancreZoom: Point = [0, 0];
  function approcher(facteur: number, sx = largeur / 2, sy = hauteur / 2) {
    if (bloque()) return;
    const depuis = approche ? zVise : z;
    if (moinsDeMouvement()) return zoomer(depuis * facteur, sx, sy);
    if (enVoyage || (elan && tenues.size === 0)) arreter();
    zVise = borneZ(depuis * facteur);
    ancreZoom = [sx, sy];
    if (approche) return;
    approche = true;
    let avant = performance.now();
    const pas = (t: number) => {
      const dt = Math.min(50, Math.max(0, t - avant));
      avant = t;
      const reste = Math.log(zVise / z);
      const fini = Math.abs(reste) < 0.002;
      poserZoom(fini ? zVise : z * Math.exp(reste * (1 - Math.exp(-dt / 65))), ...ancreZoom);
      if (fini) approche = false;
      else trameZoom = requestAnimationFrame(pas);
    };
    trameZoom = requestAnimationFrame(pas);
  }
  // D1752 : la carte lancée glisse encore un peu, et se déplace au clavier : flèches ou touches ZQSD (leur place sur le clavier).
  const SENS: Record<string, Point> = { ArrowLeft: [-1, 0], KeyA: [-1, 0], ArrowRight: [1, 0], KeyD: [1, 0], ArrowUp: [0, -1], KeyW: [0, -1], ArrowDown: [0, 1], KeyS: [0, 1] };
  const tenues = new Set<string>();
  let elan = $state(false);
  let trameElan = 0;
  /** En pixels par milliseconde. */
  let vitesse: Point = [0, 0];
  function pousser() {
    if (elan) return;
    elan = true;
    let avant = performance.now();
    const pas = (t: number) => {
      const dt = Math.min(50, Math.max(0, t - avant));
      avant = t;
      let [x, y] = [0, 0];
      for (const c of tenues) [x, y] = [x + SENS[c][0], y + SENS[c][1]];
      const n = Math.hypot(x, y) || 1;
      const k = 1 - Math.exp(-dt / (tenues.size > 0 ? 90 : 260));
      vitesse = [vitesse[0] + (x / n - vitesse[0]) * k, vitesse[1] + (y / n - vitesse[1]) * k];
      centre = boucler([centre[0] + (vitesse[0] * dt) / echelle, centre[1] + (vitesse[1] * dt) / echelle]);
      if (tenues.size === 0 && Math.hypot(...vitesse) < 0.02) elan = false;
      else trameElan = requestAnimationFrame(pas);
    };
    trameElan = requestAnimationFrame(pas);
  }

  // Le voyage vers un lieu : la carte glisse jusqu'à lui.
  let voyage = 0;
  let enVoyage = $state(false);
  // D2006 : un clic pendant que la carte allait vers ce que l'IA montre l'arrêtait en route, la cible sous le visiophone.
  let coupe = $state(false);
  function arreter() {
    if (enVoyage) coupe = true;
    enVoyage = approche = elan = false;
    vitesse = [0, 0];
    cancelAnimationFrame(voyage);
    cancelAnimationFrame(trameZoom);
    cancelAnimationFrame(trameElan);
  }
  function voyager(vers: Point, zoom: number) {
    arreter();
    coupe = false;
    const depart = untrack(() => centre);
    const z0 = untrack(() => z);
    const [dx, dy] = ecart(depart, vers);
    const debut = performance.now();
    // Un long voyage prend plus de temps : le joueur voit où il va.
    const route = Math.hypot(dx, dy) / carte.largeur + Math.abs(Math.log(zoom / z0)) / 4;
    const duree = moinsDeMouvement() ? 1 : 900 + Math.min(1, route * 2) * 1400;
    const pas = (maintenant: number) => {
      const brut = Math.min(1, Math.max(0, (maintenant - debut) / duree));
      const p = brut * brut * (3 - 2 * brut);
      z = z0 * (zoom / z0) ** p;
      centre = boucler([depart[0] + dx * p, depart[1] + dy * p]);
      if (brut < 1) voyage = requestAnimationFrame(pas);
      else enVoyage = false;
    };
    enVoyage = true;
    voyage = requestAnimationFrame(pas);
  }
  $effect(() => () => [voyage, trameZoom, trameElan].forEach(cancelAnimationFrame));

  /** Cadre plusieurs points dans la partie libre de la carte (`bas` : hauteur cachée en bas). */
  function cadrer(points: Point[], bas = 0, cote = 0) {
    if (largeur === 0 || hauteur === 0 || points.length === 0) return;
    const ecarts = points.map((p) => ecart(points[0], p));
    const xs = ecarts.map((e) => e[0]);
    const ys = ecarts.map((e) => e[1]);
    const [x0, x1, y0, y1] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
    const plein = Math.max(largeur / carte.largeur, hauteur / carte.hauteur);
    // D1518 : `cote`, ce que la fiche couvre à droite (téléphone couché) ; les marges y sont plus petites, la carte aussi.
    const [mx, my] = ui.couche ? [100, 130] : [180, 230];
    const tient = Math.min((libre - cote - mx) / Math.max(1, x1 - x0), (hauteur - bas - my) / Math.max(1, y1 - y0)) / plein;
    const zoom = Math.max(1, Math.min(NIVEAUX[2].z, tient));
    const decale = (largeur - libre + cote) / 2 / (plein * zoom);
    voyager([points[0][0] + (x0 + x1) / 2 + decale, points[0][1] + (y0 + y1) / 2 + bas / 2 / (plein * zoom)], zoom);
  }

  /** D1565 (un joueur, 23/12 : « sur mobile, désactiver le dézoom de la carte quand on veut envoyer quelqu'un ») : montre un
   *  point sans jamais toucher au zoom ; la carte glisse juste ce qu'il faut pour le sortir de dessous la fiche (`bas`,
   *  `cote` : ce qu'elle couvre en bas ou à droite), et ne bouge pas s'il est déjà bien en vue. */
  function degager(point: Point, bas = 0, cote = 0) {
    if (largeur === 0 || hauteur === 0) return;
    const echelle = Math.max(largeur / carte.largeur, hauteur / carte.hauteur) * z;
    const [dx, dy] = ecart(centre, point);
    const [x, y] = [largeur / 2 + dx * echelle, hauteur / 2 + dy * echelle];
    const borner = (v: number, de: number, a: number) => (a < de ? (de + a) / 2 : Math.min(a, Math.max(de, v)));
    const vx = borner(x, 60, libre - cote - 60);
    const vy = borner(y, ui.couche ? 70 : 110, hauteur - bas - 60);
    if (Math.hypot(vx - x, vy - y) < 2) return;
    voyager([centre[0] + (x - vx) / echelle, centre[1] + (y - vy) / echelle], z);
  }

  return {
    boucler,
    moinsDeMouvement,
    zoomer,
    approcher,
    pousser,
    arreter,
    voyager,
    cadrer,
    degager,
    SENS,
    tenues,
    get echelle() {
      return echelle;
    },
    get niveau() {
      return niveau;
    },
    get libre() {
      return libre;
    },
    get approche() {
      return approche;
    },
    get elan() {
      return elan;
    },
    get enVoyage() {
      return enVoyage;
    },
    /** Le dernier voyage a été arrêté avant son but. */
    get coupe() {
      return coupe;
    },
    get zVise() {
      return zVise;
    },
    get largeur() {
      return largeur;
    },
    set largeur(v) {
      largeur = v;
    },
    get hauteur() {
      return hauteur;
    },
    set hauteur(v) {
      hauteur = v;
    },
    get centre() {
      return centre;
    },
    set centre(v) {
      centre = v;
    },
    get z() {
      return z;
    },
    set z(v) {
      z = v;
    },
    get vitesse() {
      return vitesse;
    },
    set vitesse(v) {
      vitesse = v;
    },
  };
}
