<script lang="ts">
  // La vue Planète (maquette Planete, D78 à D90, D541) : la carte de Teide, ses repères, les trois
  // niveaux de zoom, les coordonnées, les filtres et la légende. Les bords de la carte sont reliés.
  import { untrack } from 'svelte';
  import { agir, apercuTrajet, heure, jeu, nomObjet } from '../../lib/base.svelte';
  import {
    coordonnees,
    COUCHES,
    coucheVisible,
    ecart,
    NIVEAUX,
    niveauDe,
    nomPoint,
    Z_MAX,
    type Couche,
    type Point,
  } from '../../lib/carte';
  import { CHEMIN_RESUME, cheminVille, cheminVue, SUJET_BASE, type Sujet } from '../../lib/ecrans';
  import AUTRES from '../../lib/planetes-carte.json';
  import { destination, estA, flottesFormees, kilometres, nomFlotte, refusDepart, nomLieu, placeDe } from '../../lib/flottes';
  import { nombre, pourcent, rebours, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { dessinObjet, SIGNES } from '../../lib/icones';
  import { fondDe, MAREE_TEIDE, tuilesDe } from '../../lib/images-carte';
  import { ui } from '../../lib/interface.svelte';
  import Lien from '../../lib/Lien.svelte';
  import Repere from '../../lib/Repere.svelte';
  import { nomVille, sousVille, trajet as temps } from '../../lib/villes';
  import { attente, lieuVise, montre, pret, repliqueSuivante, TUTO, visio } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import { api } from '../../lib/api';
  import type { Trajet } from '../../types/Trajet';
  import type { Voisin } from '../../types/Voisin';
  import type { VueBase } from '../../types/VueBase';
  import MarcheVille from './MarcheVille.svelte';
  import Ordres from './Ordres.svelte';

  // `sujet` : la possession choisie dans la colonne ; la carte se centre sur elle (D569).
  // `planete` : une autre planète que Teide se visite depuis la vue Espace (D570) : on la regarde,
  // sans flotte ni ordre ; ses ruches suivent la même règle (visibles en K42).
  let { vue, sujet = SUJET_BASE, planete = 'teide' }: { vue: VueBase; sujet?: Sujet; planete?: string } = $props();
  const visite = $derived(planete !== 'teide');
  type Autre = { capitale: Point; metropoles: Point[]; superviseurs: Point[]; ruches: Point[] };
  const autre = $derived(visite ? ((AUTRES as unknown as Record<string, Autre>)[planete] ?? null) : null);
  const nomPlanete = $derived((textes.jeu.planetes as Record<string, string>)[planete] ?? planete);
  /** Les noms des Métropoles de la planète visitée, dans l'ordre de sa carte (D585). */
  const villesAutre = $derived(jeu.catalogue!.metropole.planete.find((p) => p.id === planete)?.villes ?? []);

  const t = textes.jeu.planete;
  const refusTextes: Record<string, string> = textes.jeu.refus;
  const tf = textes.jeu.flotte;
  const missions: Record<string, { titre: string; texte: string }> = textes.jeu.missions;
  const couches: Record<Couche, string> = t.couches;
  const details: Record<Couche, string> = t.details;
  const carte = jeu.catalogue!.carte;
  /** Les bases des autres colons (D583), demandées une fois en jeu libre. */
  let voisins = $state<Voisin[]>([]);
  const libreCarte = $derived(vue.etat.tutoriel >= TUTO.LIBRE);
  $effect(() => {
    if (visite || !libreCarte) return;
    void api
      .voisins()
      .then((r) => (voisins = r.voisins))
      .catch(() => (voisins = []));
  });
  const etape = $derived(vue.etat.tutoriel);
  const guide = $derived(etape < TUTO.LIBRE);

  /** `acquis` : un gisement déjà prospecté (D555). */
  type Lieu = { id: string; couche: Couche; nom: string; point: Point; texte: string; acquis?: boolean };
  const mission = $derived(visite ? null : (jeu.catalogue!.missions.mission.find((m) => m.id === vue.etat.mission) ?? null));
  // --- Les flottes (D544) ------------------------------------------------------------------------
  // Une flotte en saut ou en escale n'est sur aucune carte de surface (D598).
  const flottes = $derived(visite ? [] : flottesFormees(vue).filter((f) => !f.flotte.saut));
  /** Celle à qui l'on donne des ordres. */
  const menee = $derived(flottes.find((f) => f.numero === ui.flotte) ?? flottes[0] ?? null);
  /** La marchandise de la mission est déjà dans une soute : il n'y a plus rien à aller chercher. */
  const chargee = $derived(flottes.some((f) => f.flotte.mission !== null && f.flotte.mission === vue.etat.mission));

  const lieux = $derived.by((): Lieu[] => {
    if (autre !== null) {
      return [
        ...autre.ruches.map((point, i) => ({ id: `essaim${i}`, couche: 'essaim' as const, nom: t.ruche, point, texte: details.essaim })),
        ...autre.superviseurs.map((point, i) => ({
          id: `superviseur${i}`,
          couche: 'superviseur' as const,
          nom: remplir(t.superviseur, { n: i + 1 }),
          point,
          texte: details.superviseur,
        })),
        { id: 'capitale', couche: 'capitale', nom: couches.capitale, point: autre.capitale, texte: details.capitale },
        ...autre.metropoles.map((point, i) => ({
          id: villesAutre[i] ?? `metropole${i}`,
          couche: 'metropole' as const,
          nom: villesAutre[i] === undefined ? remplir(t.visite_metropole, { n: i + 1 }) : nomVille(villesAutre[i]),
          point,
          texte: t.visite_texte,
        })),
      ];
    }
    const liste: Lieu[] = [
      ...carte.ruches.map((point, i) => ({
        id: `essaim${i}`,
        couche: 'essaim' as const,
        nom: t.ruche,
        point,
        texte: details.essaim,
      })),
      ...carte.superviseurs.map((point, i) => ({
        id: `superviseur${i}`,
        couche: 'superviseur' as const,
        nom: remplir(t.superviseur, { n: i + 1 }),
        point,
        texte: details.superviseur,
      })),
      {
        id: 'capitale',
        couche: 'capitale',
        nom: couches.capitale,
        point: carte.capitale,
        texte: details.capitale,
      },
      ...Object.entries(carte.villes).map(([id, point]) => ({
        id,
        couche: 'metropole' as const,
        nom: nomVille(id),
        point: point!,
        texte: sousVille(id),
      })),
      ...carte.gisement.map((g) => {
        const acquis = vue.etat.foreuse.gisements.includes(g.roche);
        return {
          id: `gisement_${g.roche}`,
          couche: 'gisement' as const,
          nom: remplir(t.gisement, { roche: nomObjet(g.roche) }),
          point: g.point,
          texte: acquis ? t.gisement_acquis : details.gisement,
          acquis,
        };
      }),
      ...voisins.map((v, i) => ({ id: `colon${i}`, couche: 'colon' as const, nom: v.nom, point: v.point, texte: details.colon })),
      { id: 'base', couche: 'base', nom: jeu.nom, point: vue.base, texte: details.base },
    ];
    if (vue.etat.horde !== null) {
      liste.push({ id: 'horde', couche: 'essaim', nom: t.horde, point: vue.etat.horde, texte: t.horde_texte });
    }
    if (mission !== null && !chargee) {
      liste.push({
        id: 'mission',
        couche: 'mission',
        nom: missions[mission.id].titre,
        point: mission.retrait,
        texte: missions[mission.id].texte,
      });
    }
    return liste;
  });

  // --- Le point de vue : centre de l'écran et zoom -----------------------------------------------
  let largeur = $state(0);
  let hauteur = $state(0);
  let centre = $state<Point>([2400, 1500]);
  let z = $state(1);
  const echelle = $derived(Math.max(largeur / carte.largeur, hauteur / carte.hauteur) * z);
  const niveau = $derived(niveauDe(z));
  $effect(() => {
    ui.zoom = niveau;
  });

  /** L'IA n'a pas encore parlé du zoom : la carte reste en K (demande de Jonathan). */
  const bloque = $derived(
    guide &&
      (etape < TUTO.DECOUVRIR_CARTE || visio.etape !== etape || visio.file.slice(1).some((r) => r.attend === 'zoom:1')),
  );
  /** Sur PC, le visiophone est posé sur la droite de la carte. */
  const libre = $derived(ui.etroit ? largeur : largeur - 298);

  function boucler([x, y]: Point): Point {
    const dans = (v: number, taille: number) => ((v % taille) + taille) % taille;
    return [dans(x, carte.largeur), dans(y, carte.hauteur)];
  }
  /** Change de zoom en gardant sous le curseur le même endroit de la carte. */
  function zoomer(vers: number, sx = largeur / 2, sy = hauteur / 2) {
    if (bloque) return;
    arreter();
    const avant = echelle;
    const x = centre[0] + (sx - largeur / 2) / avant;
    const y = centre[1] + (sy - hauteur / 2) / avant;
    z = Math.max(1, Math.min(Z_MAX, vers));
    centre = boucler([x - (sx - largeur / 2) / echelle, y - (sy - hauteur / 2) / echelle]);
  }

  // Le voyage vers un lieu : la carte glisse jusqu'à lui.
  let voyage = 0;
  let enVoyage = $state(false);
  function arreter() {
    enVoyage = false;
    cancelAnimationFrame(voyage);
  }
  function voyager(vers: Point, zoom: number) {
    arreter();
    const depart = untrack(() => centre);
    const z0 = untrack(() => z);
    const [dx, dy] = ecart(depart, vers);
    const debut = performance.now();
    // Un long voyage prend plus de temps : le joueur voit où il va.
    const route = Math.hypot(dx, dy) / carte.largeur + Math.abs(Math.log(zoom / z0)) / 4;
    const duree = window.matchMedia('(prefers-reduced-motion: reduce)').matches ? 1 : 900 + Math.min(1, route * 2) * 1400;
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
  $effect(() => () => cancelAnimationFrame(voyage));

  /** Cadre plusieurs points dans la partie libre de la carte (`bas` : hauteur cachée en bas). */
  function cadrer(points: Point[], bas = 0) {
    if (largeur === 0 || hauteur === 0 || points.length === 0) return;
    const ecarts = points.map((p) => ecart(points[0], p));
    const xs = ecarts.map((e) => e[0]);
    const ys = ecarts.map((e) => e[1]);
    const [x0, x1, y0, y1] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
    const plein = Math.max(largeur / carte.largeur, hauteur / carte.hauteur);
    const tient = Math.min((libre - 180) / Math.max(1, x1 - x0), (hauteur - bas - 230) / Math.max(1, y1 - y0)) / plein;
    const zoom = Math.max(1, Math.min(NIVEAUX[2].z, tient));
    const decale = (largeur - libre) / 2 / (plein * zoom);
    voyager([points[0][0] + (x0 + x1) / 2 + decale, points[0][1] + (y0 + y1) / 2 + bas / 2 / (plein * zoom)], zoom);
  }

  // --- Le sujet (D569) : la base, une flotte ou une Métropole ; en jeu libre, la carte s'ouvre sur lui,
  // au zoom de référence K4, et y retourne quand on choisit une autre possession dans la colonne.
  function pointDu(s: Sujet): Point {
    if (s.genre === 'flotte') {
      const flotte = vue.etat.flottes[s.numero];
      return flotte ? placeDe(flotte, heure()) : vue.base;
    }
    if (s.genre === 'metropole') return carte.villes[s.ville ?? vue.etat.metropole] ?? vue.base;
    return vue.base;
  }
  const cleSujet = $derived(JSON.stringify(sujet));
  let sujetVu: string | null = null;
  $effect(() => {
    const cle = cleSujet;
    if (largeur === 0) return;
    if (autre !== null) {
      // Une planète visitée s'ouvre en K4 (zoom de référence), sur sa Capitale.
      if (sujetVu === planete) return;
      untrack(() => {
        arreter();
        const point = autre!.capitale;
        z = NIVEAUX[1].z;
        centre = boucler([point[0] + (largeur - libre) / 2 / (Math.max(largeur / carte.largeur, hauteur / carte.hauteur) * z), point[1]]);
      });
      sujetVu = planete;
      return;
    }
    if (guide || cle === sujetVu) return;
    untrack(() => {
      // La flotte choisie est celle qui reçoit les ordres.
      if (sujet.genre === 'flotte' && flottes.some((f) => f.numero === sujet.numero)) ui.flotte = sujet.numero;
      // Le visiophone couvre la droite de la carte sur PC : le sujet se place au milieu de la partie libre.
      const point = pointDu(sujet);
      const vers: Point = [point[0] + (largeur - libre) / 2 / (Math.max(largeur / carte.largeur, hauteur / carte.hauteur) * NIVEAUX[1].z), point[1]];
      if (sujetVu === null) {
        arreter();
        z = NIVEAUX[1].z;
        centre = boucler(vers);
      } else voyager(vers, NIVEAUX[1].z);
      sujetVu = cle;
    });
  });

  // L'IA présente un élément : la carte s'arrange pour qu'on le voie.
  const presente = $derived(visio.file[0]?.montre?.startsWith('carte:') ? visio.file[0].montre.slice(6) : null);
  $effect(() => {
    if (presente === null) return;
    untrack(() => {
      if (presente === 'coordonnees') return;
      if (presente === 'maree') return voyager(vue.base, 1.8);
      if (presente === 'horde') return viser();
      filtres = true;
      // La légende se replie pour ne pas recouvrir la mission à cliquer.
      legende = presente !== 'mission';
      if (presente === 'base') return voyager(vue.base, NIVEAUX[1].z);
      if (presente === 'mission' && mission) return voyager(milieu(vue.base, mission.retrait), NIVEAUX[2].z);
      // L'Essaim : son plus grand nid vu de loin, puis de tout près (D545).
      if (presente === 'essaim') return voyager(carte.nid, NIVEAUX[1].z);
      if (presente === 'nid') return voyager(carte.nid, NIVEAUX[2].z);
      // Les trois Métropoles, l'une après l'autre : la carte voyage de l'une à l'autre.
      const ville = carte.villes[presente];
      if (ville) return voyager(ville, 2.2);
      // Les autres éléments sont partout : on regarde la planète entière, autour du plus proche.
      const memes = lieux.filter((l) => l.couche === presente);
      const loin = (l: Lieu) => Math.hypot(...ecart(vue.base, l.point));
      const proche = memes.sort((a, b) => loin(a) - loin(b))[0];
      if (proche) voyager(proche.point, presente === 'capitale' ? 1 : 1.3);
    });
  });
  // La marée monte et descend sur la carte le temps que l'IA en parle (D545).
  let maree = $state(0);
  $effect(() => {
    if (presente !== 'maree') {
      maree = 0;
      return;
    }
    const debut = performance.now();
    let image = 0;
    const pas = (maintenant: number) => {
      // Un aller-retour en 5 secondes, avec un arrêt de chaque côté pour comparer.
      const onde = 0.5 - Math.cos(((maintenant - debut) / 5000) * 2 * Math.PI) * 0.9;
      maree = Math.max(0, Math.min(1, onde));
      image = requestAnimationFrame(pas);
    };
    image = requestAnimationFrame(pas);
    return () => cancelAnimationFrame(image);
  });

  // Les flottes en route avancent en continu, pas une fois par seconde.
  let instant = $state(heure());
  const roule = $derived(flottes.some((f) => f.flotte.trajet !== null));
  $effect(() => {
    instant = heure();
    if (!roule) return;
    let image = 0;
    const pas = () => {
      instant = heure();
      image = requestAnimationFrame(pas);
    };
    image = requestAnimationFrame(pas);
    return () => cancelAnimationFrame(image);
  });

  /** La ligne de la légende d'un lieu que l'IA présente par son nom. */
  function coucheDe(nom: string | null): Couche | null {
    if (nom === 'nid') return 'essaim';
    return nom !== null && nom in carte.villes ? 'metropole' : null;
  }
  function milieu(a: Point, b: Point): Point {
    const [dx, dy] = ecart(a, b);
    return [a[0] + dx / 2, a[1] + dy / 2];
  }

  // --- Le dessin du terrain ----------------------------------------------------------------------
  let toile = $state<HTMLCanvasElement | null>(null);
  /** Chaque image qui finit de charger demande un nouveau dessin. */
  let arrivees = $state(0);
  const images: Record<string, HTMLImageElement> = {};
  function image(adresse: string): HTMLImageElement | null {
    let im = images[adresse];
    if (im === undefined) {
      im = new Image();
      im.decoding = 'async';
      im.onload = () => (arrivees += 1);
      im.src = adresse;
      images[adresse] = im;
    }
    return im.complete && im.naturalWidth > 0 ? im : null;
  }

  /** L'endroit de l'écran où se dessine le point le plus proche du centre. */
  function ecran(point: Point): Point {
    const [dx, dy] = ecart(centre, point);
    return [largeur / 2 + dx * echelle, hauteur / 2 + dy * echelle];
  }

  $effect(() => {
    void arrivees;
    if (toile === null || largeur === 0 || hauteur === 0) return;
    const finesse = Math.min(2, window.devicePixelRatio || 1);
    const w = Math.round(largeur * finesse);
    const h = Math.round(hauteur * finesse);
    if (toile.width !== w || toile.height !== h) {
      toile.width = w;
      toile.height = h;
    }
    const ctx = toile.getContext('2d');
    if (ctx === null) return;
    ctx.setTransform(finesse, 0, 0, finesse, 0, 0);
    ctx.fillStyle = '#040c18';
    ctx.fillRect(0, 0, largeur, hauteur);
    ctx.imageSmoothingQuality = 'high';
    const tw = carte.largeur * echelle;
    const th = carte.hauteur * echelle;
    const x0 = largeur / 2 - centre[0] * echelle;
    const y0 = hauteur / 2 - centre[1] * echelle;
    const adresse = fondDe(planete);
    const fond = adresse ? image(adresse) : null;
    const tuiles = tuilesDe(planete);
    // Les bords sont reliés : la planète se répète autant de fois qu'il faut pour remplir l'écran.
    for (let ix = Math.floor(-x0 / tw); ix < Math.ceil((largeur - x0) / tw); ix++) {
      for (let iy = Math.floor(-y0 / th); iy < Math.ceil((hauteur - y0) / th); iy++) {
        const x = x0 + ix * tw;
        const y = y0 + iy * th;
        if (fond) ctx.drawImage(fond, x, y, tw + 0.5, th + 0.5);
        if (!visite && presente === 'maree') {
          const haute = image(MAREE_TEIDE);
          ctx.globalAlpha = maree;
          if (haute) ctx.drawImage(haute, x, y, tw + 0.5, th + 0.5);
          ctx.globalAlpha = 1;
          continue;
        }
        // De près, les tuiles fines, seulement celles qu'on voit.
        if (echelle * finesse <= 0.85) continue;
        const cw = tw / 8;
        const ch = th / 4;
        for (let r = 0; r < 4; r++) {
          for (let c = 0; c < 8; c++) {
            const tx = x + c * cw;
            const ty = y + r * ch;
            if (tx > largeur || ty > hauteur || tx + cw < 0 || ty + ch < 0) continue;
            const tuile = image(tuiles[r][c]);
            if (tuile) ctx.drawImage(tuile, tx, ty, cw + 0.5, ch + 0.5);
          }
        }
      }
    }
    // Le trajet de la mission : du retrait à la livraison.
    if (mission !== null && !chargee && coucheVisible('mission')) {
      const [ax, ay] = ecran(mission.retrait);
      const [dx, dy] = ecart(mission.retrait, mission.livraison);
      ctx.beginPath();
      ctx.moveTo(ax, ay);
      ctx.lineTo(ax + dx * echelle, ay + dy * echelle);
      ctx.setLineDash([7, 6]);
      ctx.lineWidth = 2;
      ctx.strokeStyle = 'rgba(255, 181, 71, 0.85)';
      ctx.stroke();
      ctx.setLineDash([]);
    }
    // Les trajets des flottes, et celui que l'IA propose.
    for (const { flotte } of flottes) if (flotte.trajet) tracer(ctx, flotte.trajet, false);
    if (apercu) tracer(ctx, apercu, true);
  });
  function tracer(ctx: CanvasRenderingContext2D, trajet: Trajet, propose: boolean) {
    const [premier] = trajet.points;
    const [x, y] = ecran([premier[0], premier[1]]);
    ctx.beginPath();
    for (const p of trajet.points) ctx.lineTo(x + (p[0] - premier[0]) * echelle, y + (p[1] - premier[1]) * echelle);
    ctx.lineJoin = 'round';
    ctx.lineWidth = 6;
    ctx.strokeStyle = 'rgba(2, 8, 18, 0.65)';
    ctx.stroke();
    ctx.setLineDash(propose ? [10, 6] : []);
    ctx.lineWidth = 3;
    ctx.strokeStyle = '#43d1ff';
    ctx.stroke();
    ctx.setLineDash([]);
  }

  // --- Les gestes : glisser, molette, pincer -----------------------------------------------------
  let curseur = $state<Point | null>(null);
  const choisi = $derived(ui.lieuCarte);
  const doigts: Record<number, Point> = {};
  let ecartement = 0;
  let parcouru = 0;
  let glisse = $state(false);
  function position(e: MouseEvent): Point {
    const cadre = toile!.getBoundingClientRect();
    return [e.clientX - cadre.left, e.clientY - cadre.top];
  }
  function appuyer(e: PointerEvent) {
    arreter();
    doigts[e.pointerId] = position(e);
    toile!.setPointerCapture(e.pointerId);
    parcouru = 0;
    glisse = true;
    ecartement = distance();
  }
  function distance(): number {
    const [a, b] = Object.values(doigts);
    return a && b ? Math.hypot(a[0] - b[0], a[1] - b[1]) : 0;
  }
  function bouger(e: PointerEvent) {
    const ici = position(e);
    curseur = boucler([
      centre[0] + (ici[0] - largeur / 2) / echelle,
      centre[1] + (ici[1] - hauteur / 2) / echelle,
    ]);
    const avant = doigts[e.pointerId];
    if (avant === undefined) return;
    doigts[e.pointerId] = ici;
    const [a, b] = Object.values(doigts);
    if (b !== undefined) {
      const d = distance();
      if (ecartement > 0 && d > 0) zoomer((z * d) / ecartement, (a[0] + b[0]) / 2, (a[1] + b[1]) / 2);
      ecartement = d;
      parcouru = 99;
      return;
    }
    parcouru += Math.abs(ici[0] - avant[0]) + Math.abs(ici[1] - avant[1]);
    centre = boucler([centre[0] - (ici[0] - avant[0]) / echelle, centre[1] - (ici[1] - avant[1]) / echelle]);
  }
  function lacher(e: PointerEvent) {
    // Un clic dans le vide ferme la fiche.
    if (e.type === 'pointerup' && parcouru < 6) ui.lieuCarte = null;
    if (parcouru > 60 && attente() === 'glisser') repliqueSuivante();
    delete doigts[e.pointerId];
    ecartement = 0;
    glisse = Object.keys(doigts).length > 0;
  }
  // La molette : écoutée « à la main » pour pouvoir empêcher la page de défiler.
  $effect(() => {
    const element = toile;
    if (element === null) return;
    const rouler = (e: WheelEvent) => {
      e.preventDefault();
      zoomer(z * Math.exp(-e.deltaY * 0.0015), ...position(e));
    };
    element.addEventListener('wheel', rouler, { passive: false });
    return () => element.removeEventListener('wheel', rouler);
  });

  // --- Les repères et la fiche -------------------------------------------------------------------
  const reperes = $derived(
    lieux
      .filter((l) => coucheVisible(l.couche))
      // Les ruches de l'Essaim ne se voient qu'en K42 (D569), sauf quand l'IA les présente.
      .filter((l) => !l.id.startsWith('essaim') || niveau === 2 || presente === 'essaim' || presente === 'nid')
      .map((l) => ({ ...l, place: ecran(l.point) }))
      .filter(({ place: [x, y] }) => x > -30 && y > -30 && x < largeur + 30 && y < hauteur + 30),
  );
  /** Le lieu que l'IA demande de cliquer. */
  const vise = $derived.by(() => {
    if (etape === TUTO.DECOUVRIR_CARTE) return presente === 'mission' ? 'mission' : null;
    // Sur téléphone, on entre dans la Métropole depuis sa fiche.
    if (attente() === 'metropole') return ui.etroit ? 'port_selene' : null;
    return pret() ? lieuVise(etape) : null;
  });
  // À chaque nouveau trajet, la carte montre la flotte et l'endroit où l'IA l'envoie.
  function viser() {
    const points = flottes.map((f) => placeDe(f.flotte, heure()));
    const lieu = lieux.find((l) => l.id === vise);
    if (lieu) points.push(lieu.point);
    if (vue.etat.horde) points.push(vue.etat.horde);
    cadrer(points);
  }
  const aMontrer = $derived(
    largeur > 0 && guide && etape > TUTO.DECOUVRIR_CARTE && (vise !== null || etape === TUTO.ARRETER) ? `${etape}` : null,
  );
  $effect(() => {
    if (aMontrer !== null) untrack(viser);
  });
  /** Le joueur a perdu de vue ce que l'IA lui montre : le bouton de recentrage clignote. */
  const perdu = $derived(vise !== null && !enVoyage && !reperes.some((l) => l.id === vise && l.place[0] < libre));
  function recentrer() {
    if (aMontrer !== null) viser();
    else if (vise === 'mission' && mission) voyager(milieu(vue.base, mission.retrait), NIVEAUX[2].z);
    else if (autre !== null) voyager(autre.capitale, 1);
    else if (!guide) {
      sujetVu = JSON.stringify(sujet);
      const point = pointDu(sujet);
      voyager([point[0] + (largeur - libre) / 2 / (Math.max(largeur / carte.largeur, hauteur / carte.hauteur) * NIVEAUX[1].z), point[1]], NIVEAUX[1].z);
    } else voyager(vue.base, bloque ? z : Math.max(z, NIVEAUX[1].z));
  }
  function choisir(lieu: Lieu) {
    ui.lieuCarte = lieu.id;
    if (lieu.couche === 'mission') ui.repereMission = true;
  }
  const fiche = $derived(lieux.find((l) => l.id === choisi && coucheVisible(l.couche)) ?? null);
  /** Le meilleur trajet vers le lieu ouvert : recalculé quand le lieu ou la flotte change, pas chaque seconde. */
  const ordonnable = $derived(!guide || (fiche !== null && fiche.id === vise));
  const ici = $derived(fiche !== null && menee !== null && estA(menee.flotte, fiche.point));
  const demande = $derived(
    fiche !== null && menee !== null && ordonnable && !ici
      ? JSON.stringify([menee.numero, fiche.id, menee.flotte.position, menee.flotte.trajet?.depart])
      : null,
  );
  const apercu = $derived.by(() => {
    if (demande === null) return null;
    return untrack(() => apercuTrajet(menee!.numero, fiche!.point));
  });
  // Sur téléphone, la fiche couvre le bas de la carte : le trajet proposé se montre au-dessus.
  $effect(() => {
    if (!ui.etroit || apercu === null) return;
    untrack(() => cadrer([placeDe(menee!.flotte, heure()), fiche!.point], 260));
  });
  async function envoyer() {
    if (fiche === null || menee === null) return;
    const [x, y] = fiche.point;
    if (await agir({ type: 'deplacer', flotte: menee.numero, x, y })) ui.lieuCarte = null;
  }
  /** Ce que la Raffinerie tire d'une roche, sans les déchets (D555). */
  function donne(roche: string): string {
    const sorties = jeu.catalogue!.roches.roche.find((r) => r.id === roche)?.sortie ?? [];
    return sorties
      .filter((s) => s.objet !== 'scories')
      .map((s) => `${nomObjet(s.objet)} ${pourcent(s.part * 100)}`)
      .join(' · ');
  }
  /** La fiche s'ouvre à côté du point, sans sortir de la carte. */
  const ancre = $derived.by(() => {
    if (fiche === null || ui.etroit) return '';
    const [x, y] = ecran(fiche.point);
    // Du côté opposé à la flotte, pour laisser voir le trajet proposé.
    const flotteADroite = apercu !== null && menee !== null && ecart(fiche.point, placeDe(menee.flotte, instant))[0] > 0;
    const droite = flotteADroite ? x - 304 < 110 : x + 24 + 280 < libre;
    const gauche = droite ? x + 24 : x - 304;
    return `left:${Math.max(8, gauche)}px;top:${Math.max(60, Math.min(hauteur - 360, y - 40))}px`;
  });

  let filtres = $state(false);
  let legende = $state(false);
  function basculerCouche(couche: Couche) {
    ui.couchesCachees = ui.couchesCachees.includes(couche)
      ? ui.couchesCachees.filter((c) => c !== couche)
      : [...ui.couchesCachees, couche];
  }
</script>

<div class="planete" class:etroit={ui.etroit} bind:clientWidth={largeur} bind:clientHeight={hauteur}>
  <canvas
    bind:this={toile}
    class:glisse
    aria-label={t.carte}
    onpointerdown={appuyer}
    onpointermove={bouger}
    onpointerup={lacher}
    onpointercancel={lacher}
    onpointerleave={() => (curseur = null)}
  ></canvas>

  {#each reperes as l (l.id)}
    <button
      class="repere"
      class:clignote={l.id === vise && l.id !== choisi}
      class:horde={l.id === 'horde'}
      class:neuf={guide && (presente === l.couche || presente === l.id || (presente === 'nid' && l.couche === 'essaim'))}
      class:choisi={l.id === choisi}
      style:transform="translate({l.place[0]}px, {l.place[1]}px) translate(-50%, -50%)"
      aria-label={l.nom}
      title={l.nom}
      onclick={() => choisir(l)}
    >
      <Repere couche={l.couche} horde={l.id === 'horde'} acquis={l.acquis} />
      {#if l.id === 'horde' || ['base', 'metropole', 'capitale', 'mission'].includes(l.couche)}<span class="nom">{l.nom}</span>{/if}
    </button>
  {/each}

  {#each flottes as f (f.numero)}
    {@const place = ecran(placeDe(f.flotte, instant))}
    {@const dessin = dessinObjet(f.flotte.vaisseaux[0].modele, 'vaisseau')}
    <!-- Arrivée, elle se range à côté du lieu pour qu'on puisse encore cliquer dessus. -->
    <button
      class="vehicule"
      class:menee={f.numero === menee?.numero}
      class:garee={lieux.some((l) => estA(f.flotte, l.point))}
      style:transform="translate({place[0]}px, {place[1]}px) translate(-50%, -50%)"
      aria-label={nomFlotte(vue, f.numero)}
      title={nomFlotte(vue, f.numero)}
      onclick={() => (ui.flotte = f.numero)}
    >
      <Icone trace={dessin.trace} couleur="#e8f3ff" taille={26} />
    </button>
  {/each}

  {#if presente === 'maree'}
    <p class="maree" class:haute={maree > 0.5}>{maree > 0.5 ? t.maree_haute : t.maree_calme}</p>
  {/if}
  {#if attente() === 'glisser'}
    <span class="main" aria-hidden="true"><Icone trace="M3 12h18 M7 8l-4 4 4 4 M17 8l4 4-4 4" taille={34} /></span>
  {/if}

  <div class="outils">
    <div class="barre">
      <span class="ici" class:encadre={montre('carte:coordonnees')} title={t.curseur}>
        {coordonnees(curseur ?? centre, niveau)}
      </span>
      <button aria-label={t.dezoomer} disabled={bloque} onclick={() => zoomer(z / 1.6)}><Icone trace={SIGNES.moins} taille={14} /></button>
      {#each NIVEAUX as n, i (n.nom)}
        <button
          class="niveau"
          class:actif={i === niveau}
          class:clignote={attente() === `zoom:${i}`}
          aria-pressed={i === niveau}
          disabled={bloque && i > 0}
          onclick={() => zoomer(n.z)}
        >
          {n.nom}
        </button>
      {/each}
      <button aria-label={t.zoomer} disabled={bloque} onclick={() => zoomer(z * 1.6)}><Icone trace={SIGNES.plus} taille={14} /></button>
      <button class="chezmoi" class:clignote={perdu} aria-label={t.ma_base} title={t.ma_base} onclick={recentrer}>
        <Icone trace="M12 3v4 M12 17v4 M3 12h4 M17 12h4 M12 9a3 3 0 100 6 3 3 0 000-6z" taille={16} />
      </button>
      <button class="filtres" class:actif={filtres} aria-pressed={filtres} aria-label={t.filtres} onclick={() => (filtres = !filtres)}>
        <Icone trace="M4 5h16l-6 7v6l-4 2v-8z" taille={14} />
        {#if !ui.etroit}{t.filtres}{/if}
      </button>
    </div>

    {#if filtres}
      {#if !guide}
        <div class="couches">
          {#each COUCHES as couche (couche)}
            <button
              class:actif={coucheVisible(couche)}
              aria-pressed={coucheVisible(couche)}
              onclick={() => basculerCouche(couche)}
            >
              {couches[couche]}
            </button>
          {/each}
          <button class:actif={legende} aria-pressed={legende} onclick={() => (legende = !legende)}>{t.legende}</button>
        </div>
      {/if}
      {#if legende}
        <div class="legende">
          <p class="lab">{t.legende}</p>
          {#each COUCHES.filter(coucheVisible) as couche (couche)}
            <p class="ligne" class:neuf={guide && (presente === couche || coucheDe(presente) === couche)}>
              <span class="signe"><Repere {couche} petit /></span>
              {couches[couche]}
            </p>
          {/each}
          {#if !ui.etroit}<p class="aide">{t.aide}</p>{/if}
        </div>
      {/if}
    {/if}
  </div>

  {#if fiche}
    <aside class="fiche" class:haute={flottes.length > 0} style={ancre}>
      <header>
        <strong>{fiche.nom}</strong>
        <span>{couches[fiche.couche]}</span>
        <button aria-label={t.fermer} onclick={() => (ui.lieuCarte = null)}><Icone trace={SIGNES.croix} taille={14} /></button>
      </header>
      <dl>
        <div>
          <dt>{t.position}</dt>
          <dd>{coordonnees(fiche.point, 2)}</dd>
        </div>
        {#if fiche.couche === 'mission' && mission}
          <div>
            <dt>{t.livraison}</dt>
            <dd>{nomPoint(mission.livraison)}</dd>
          </div>
          <div>
            <dt>{t.prime}</dt>
            <dd>{nombre(mission.prime_tx)} TX</dd>
          </div>
        {/if}
        {#if fiche.couche === 'gisement'}
          <div>
            <dt>{t.donne}</dt>
            <dd>{donne(fiche.id.slice('gisement_'.length))}</dd>
          </div>
          <div>
            <dt>{t.etat_gisement}</dt>
            <dd>{fiche.acquis ? t.acquis : t.a_prospecter}</dd>
          </div>
        {/if}
        {#if apercu}
          <div class="trajet">
            <dt>{tf.trajet}</dt>
            <dd>{remplir(tf.trajet_valeur, { km: nombre(kilometres(apercu)), temps: temps(apercu.arrivee - apercu.depart) })}</dd>
          </div>
        {/if}
      </dl>
      {#if !ui.etroit || apercu === null}<p>{fiche.texte}</p>{/if}
      {#if fiche.couche === 'metropole' && libreCarte && (!ui.etroit || apercu === null)}
        <MarcheVille {vue} ville={fiche.id} />
      {/if}
      {#if menee && ici}
        {#if !guide}<p class="aide">{remplir(tf.ici, { nom: nomFlotte(vue, menee.numero) })}</p>{/if}
        <Ordres {vue} numero={menee.numero} />
      {:else if menee && apercu}
        <button class="btn plein" class:clignote={fiche.id === vise} disabled={jeu.occupe} onclick={envoyer}>
          {remplir(tf.envoyer, { nom: nomFlotte(vue, menee.numero) })}
        </button>
      {:else if menee && demande}
        {@const refus = refusDepart(menee.flotte)}
        <span class="flotte">{refus ? refusTextes[refus] : tf.inaccessible}</span>
      {/if}
      {#if visite}
        <!-- Visite (D570) : on regarde seulement. -->
      {:else if guide && !(etape === TUTO.ACHETER_CARBURANT && fiche.id === 'port_selene')}
        <!-- Pendant la prise en main, les portes s'ouvrent quand l'IA y envoie le joueur. -->
      {:else if fiche.couche === 'base'}
        <Lien vers={CHEMIN_RESUME} classe="btn">{t.entrer}</Lien>
      {:else if fiche.couche === 'metropole'}
        <Lien vers={cheminVille(fiche.id)} classe={fiche.id === vise ? 'btn plein clignote' : 'btn'}>{t.entrer}</Lien>
      {:else if menee === null}
        <span class="flotte">{t.flotte_requise}</span>
      {/if}
    </aside>
  {/if}

  {#if visite}
    <div class="visite">
      <span class="mots"><b>{remplir(t.visite, { planete: nomPlanete })}</b>{t.visite_aide}</span>
      <Lien vers={cheminVue('planete', sujet)} classe="btn sm">{t.visite_retour}</Lien>
    </div>
  {/if}

  <div class="flottes" aria-label={tf.mes_flottes} hidden={visite}>
    {#each flottes as f (f.numero)}
      {@const but = destination(f.flotte)}
      <div class="ordre" class:menee={flottes.length > 1 && f.numero === menee?.numero}>
        <button class="qui" onclick={() => (ui.flotte = f.numero)}>{nomFlotte(vue, f.numero)}</button>
        <span class="quoi">
          {but ? remplir(tf.en_route, { lieu: nomLieu(vue, but) }) : remplir(tf.a_larret, { lieu: nomLieu(vue, f.flotte.position) })}
        </span>
        {#if f.flotte.trajet}
          {#if f.flotte.trajet.barrage === null}<b>{rebours(f.flotte.trajet.arrivee - instant)}</b>{/if}
          {#if !guide || etape === TUTO.ARRETER}
            <button
              class="btn sm"
              class:clignote={etape === TUTO.ARRETER && pret()}
              disabled={jeu.occupe}
              onclick={() => void agir({ type: 'arreter', flotte: f.numero })}
            >
              {tf.arreter}
            </button>
          {/if}
        {/if}
      </div>
    {:else}
      {#if !guide}<p class="ordre">{t.aucune_flotte}</p>{/if}
    {/each}
  </div>
</div>

<style>
  .flottes[hidden] {
    display: none;
  }
  .visite {
    position: absolute;
    left: 50%;
    bottom: 16px;
    z-index: 3;
    transform: translateX(-50%);
    display: flex;
    align-items: center;
    gap: 14px;
    max-width: calc(100% - 24px);
    padding: 8px 10px 8px 14px;
    background: rgba(4, 10, 22, 0.86);
    backdrop-filter: blur(12px);
    border: 1px solid rgba(120, 190, 255, 0.2);
    border-left: 2px solid #b998ff;
    font-size: 13px;
    color: #c9dbef;
  }
  .visite .mots {
    flex: 1 1 auto;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .etroit .visite {
    width: calc(100% - 24px);
    flex-wrap: wrap;
  }
  .visite b {
    font: 700 14px var(--titre);
    letter-spacing: 2px;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .planete {
    position: absolute;
    inset: 0;
    overflow: hidden;
    overflow: clip;
    background: #040c18;
  }
  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    cursor: grab;
    touch-action: none;
  }
  canvas.glisse {
    cursor: grabbing;
  }

  .maree {
    position: absolute;
    left: 50%;
    top: 74px;
    padding: 8px 18px;
    background: rgba(4, 10, 22, 0.88);
    border: 1px solid #43d1ff;
    color: #e8f3ff;
    font: 700 15px var(--titre);
    letter-spacing: 3px;
    text-transform: uppercase;
    transform: translateX(-50%);
    pointer-events: none;
  }
  .maree.haute {
    border-color: #ffb547;
    color: #ffb547;
  }

  .repere {
    position: absolute;
    left: 0;
    top: 0;
    display: grid;
    place-items: center;
    padding: 4px;
    background: none;
    border: 0;
    cursor: pointer;
  }
  .repere:hover,
  .repere.choisi {
    z-index: 2;
    filter: brightness(1.35) drop-shadow(0 0 6px rgba(255, 255, 255, 0.7));
  }
  .repere.neuf :global(svg) {
    animation: surgir 0.7s ease-out;
  }
  @keyframes surgir {
    from {
      transform: scale(3.4);
      opacity: 0;
    }
  }
  .nom {
    position: absolute;
    top: 100%;
    padding: 1px 7px;
    background: rgba(2, 8, 18, 0.78);
    border: 1px solid rgba(120, 190, 255, 0.2);
    color: #e8f3ff;
    font: 600 12px var(--titre);
    letter-spacing: 1px;
    white-space: nowrap;
    pointer-events: none;
  }

  .main {
    position: absolute;
    left: 50%;
    top: 50%;
    display: grid;
    place-items: center;
    width: 74px;
    height: 74px;
    margin: -37px;
    border: 2px solid #ffb547;
    border-radius: 50%;
    background: rgba(4, 10, 22, 0.8);
    color: #ffb547;
    pointer-events: none;
    animation: balader 2.2s ease-in-out infinite alternate;
  }
  @keyframes balader {
    from {
      transform: translateX(-70px);
    }
    to {
      transform: translateX(70px);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .main {
      animation: none;
    }
  }

  .outils {
    position: absolute;
    /* À droite de la colonne des vues, posée sur la carte. */
    left: 60px;
    top: 14px;
    z-index: 3;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 6px;
    max-width: calc(100% - 370px);
    pointer-events: none;
  }
  .outils > * {
    pointer-events: auto;
  }
  .barre,
  .legende {
    background: rgba(4, 10, 22, 0.74);
    backdrop-filter: blur(10px);
    border: 1px solid rgba(120, 190, 255, 0.14);
  }
  .barre {
    display: flex;
    align-items: center;
    gap: 2px;
    height: 38px;
    padding: 0 4px;
  }
  .barre button {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    min-width: 30px;
    height: 30px;
    padding: 0 7px;
    background: none;
    border: 0;
    color: #c9dbef;
    font: 12px 'Share Tech Mono', monospace;
    cursor: pointer;
  }
  .barre button:hover,
  .barre button.actif {
    background: rgba(67, 209, 255, 0.18);
    color: #fff;
  }
  .barre button:disabled {
    opacity: 0.35;
    background: none;
    cursor: default;
  }
  .barre .chezmoi {
    color: #43d1ff;
  }
  .barre .filtres {
    font: 600 11px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
  }
  .ici {
    min-width: 96px;
    padding: 4px 8px;
    color: #9fdcff;
    font: 13px 'Share Tech Mono', monospace;
    white-space: nowrap;
  }
  .ici.encadre {
    outline: 2px solid #ffc414;
    outline-offset: -2px;
  }

  .couches {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .couches button {
    height: 28px;
    padding: 0 10px;
    background: rgba(4, 10, 22, 0.74);
    border: 1px solid rgba(120, 190, 255, 0.14);
    color: #8fb0d3;
    font: 600 11px var(--titre);
    letter-spacing: 1px;
    text-transform: uppercase;
    cursor: pointer;
  }
  .couches button.actif {
    border-color: #43d1ff;
    color: #e8f3ff;
  }

  .legende {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 10px 12px;
    font-size: 13px;
  }
  .legende p {
    margin: 0;
  }
  .ligne {
    display: flex;
    align-items: center;
    gap: 8px;
    color: #c9dbef;
  }
  .ligne.neuf {
    outline: 2px solid #ffc414;
    outline-offset: 3px;
    color: #fff;
  }
  .signe {
    display: grid;
    place-items: center;
    width: 20px;
  }
  .legende .aide {
    color: #8fb0d3;
    font-size: 12px;
  }

  .fiche {
    position: absolute;
    z-index: 4;
    width: 280px;
    padding: 10px 12px 12px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    background: rgba(4, 10, 22, 0.86);
    backdrop-filter: blur(14px);
    border: 1px solid rgba(120, 190, 255, 0.2);
    font-size: 13px;
  }
  .fiche header {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .fiche strong {
    font: 700 16px var(--titre);
    letter-spacing: 1px;
  }
  .fiche header span {
    margin-left: auto;
    color: #9fdcff;
    font: 600 11px var(--titre);
    letter-spacing: 1px;
    text-transform: uppercase;
  }
  .fiche header button {
    display: grid;
    place-items: center;
    flex: none;
    width: 28px;
    height: 28px;
    background: none;
    border: 1px solid rgba(120, 190, 255, 0.2);
    color: #c9dbef;
    cursor: pointer;
  }
  .fiche p,
  .fiche dl,
  .fiche dd {
    margin: 0;
  }
  .fiche p {
    color: #c9dbef;
    line-height: 1.5;
  }
  .fiche dl div {
    display: flex;
    justify-content: space-between;
    gap: 10px;
    padding: 4px 0;
    border-bottom: 1px solid rgba(120, 190, 255, 0.1);
  }
  .fiche dt {
    color: #8fb0d3;
  }
  .flotte {
    padding: 10px;
    border: 1px dashed rgba(120, 190, 255, 0.35);
    color: #8fb0d3;
    font: 700 12px var(--titre);
    letter-spacing: 1.5px;
    text-align: center;
    text-transform: uppercase;
  }

  .flottes {
    position: absolute;
    left: 50%;
    bottom: 14px;
    transform: translateX(-50%);
    z-index: 3;
    display: flex;
    flex-direction: column;
    gap: 4px;
    max-width: calc(100% - 16px);
  }
  .ordre {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 38px;
    padding: 4px 14px;
    background: rgba(4, 10, 22, 0.88);
    border: 1px solid rgba(120, 190, 255, 0.2);
    color: #c9dbef;
    font: 600 13px var(--titre);
    letter-spacing: 1px;
  }
  .ordre.menee {
    border-color: #43d1ff;
  }
  .ordre .qui {
    padding: 0;
    background: none;
    border: 0;
    color: #43d1ff;
    font: 700 13px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
    white-space: nowrap;
    cursor: pointer;
  }
  .ordre .quoi {
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .ordre b {
    font: 14px var(--mono);
    color: #e8f3ff;
  }

  .vehicule {
    position: absolute;
    left: 0;
    top: 0;
    z-index: 1;
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    padding: 0;
    border: 2px solid #43d1ff;
    border-radius: 50%;
    background: rgba(6, 40, 66, 0.94);
    cursor: pointer;
  }
  .vehicule.garee {
    margin: -34px 0 0 -34px;
  }
  .repere.horde {
    z-index: 1;
  }
  .repere.horde::before {
    content: '';
    position: absolute;
    width: 60px;
    height: 60px;
    border: 2px solid #ff4d5e;
    border-radius: 50%;
    background: rgba(255, 77, 94, 0.2);
  }
  .repere.horde :global(svg) {
    position: relative;
  }

  .etroit .outils {
    left: 8px;
    top: 8px;
    max-width: calc(100% - 16px);
  }
  .etroit .legende {
    display: grid;
    grid-template-columns: repeat(3, auto);
    gap: 5px 12px;
    padding: 7px 9px;
    font-size: 12px;
  }
  .etroit .legende .lab {
    display: none;
  }
  .etroit .fiche {
    left: 8px;
    right: 8px;
    bottom: 8px;
    width: auto;
  }
  /* La barre des flottes reste visible sous la fiche. */
  .etroit .fiche.haute {
    bottom: 58px;
  }
  .etroit .flottes {
    left: 8px;
    right: 8px;
    bottom: 8px;
    transform: none;
  }
  .etroit .ordre {
    gap: 8px;
    padding: 4px 8px;
    font-size: 12px;
    letter-spacing: 0;
  }
  .etroit .ordre .quoi {
    flex: 1;
  }
</style>
