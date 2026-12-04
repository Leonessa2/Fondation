<script lang="ts">
  // La vue Planète (maquette Planete, D78 à D90, D541) : la carte de Teide, ses repères, les trois
  // niveaux de zoom, les coordonnées, les filtres et la légende. Les bords de la carte sont reliés.
  import { untrack } from 'svelte';
  import { jeu } from '../../lib/base.svelte';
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
  import { CHEMIN_RESUME, cheminVille } from '../../lib/ecrans';
  import { nombre, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { FOND_TEIDE, TUILES_TEIDE } from '../../lib/images-carte';
  import { ui } from '../../lib/interface.svelte';
  import Lien from '../../lib/Lien.svelte';
  import Repere from '../../lib/Repere.svelte';
  import { nomVille, sousVille } from '../../lib/villes';
  import { attente, montre, repliqueSuivante, TUTO, visio } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.planete;
  const missions: Record<string, { titre: string; texte: string }> = textes.jeu.missions;
  const couches: Record<Couche, string> = t.couches;
  const details: Record<Couche, string> = t.details;
  const carte = jeu.catalogue!.carte;
  const etape = $derived(vue.etat.tutoriel);
  const guide = $derived(etape < TUTO.LIBRE);

  type Lieu = { id: string; couche: Couche; nom: string; point: Point; texte: string };
  const mission = $derived(jeu.catalogue!.missions.mission.find((m) => m.id === vue.etat.mission) ?? null);
  const lieux = $derived.by((): Lieu[] => {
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
      { id: 'base', couche: 'base', nom: jeu.nom, point: carte.base, texte: details.base },
    ];
    if (mission !== null) {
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
  function arreter() {
    cancelAnimationFrame(voyage);
  }
  function voyager(vers: Point, zoom: number) {
    arreter();
    const depart = untrack(() => centre);
    const z0 = untrack(() => z);
    const [dx, dy] = ecart(depart, vers);
    const debut = performance.now();
    const duree = window.matchMedia('(prefers-reduced-motion: reduce)').matches ? 1 : 900;
    const pas = (maintenant: number) => {
      const brut = Math.min(1, Math.max(0, (maintenant - debut) / duree));
      const p = brut * brut * (3 - 2 * brut);
      z = z0 * (zoom / z0) ** p;
      centre = boucler([depart[0] + dx * p, depart[1] + dy * p]);
      if (brut < 1) voyage = requestAnimationFrame(pas);
    };
    voyage = requestAnimationFrame(pas);
  }
  $effect(() => arreter);

  // L'IA présente un élément : la carte s'arrange pour qu'on le voie.
  const presente = $derived(visio.file[0]?.montre?.startsWith('carte:') ? visio.file[0].montre.slice(6) : null);
  $effect(() => {
    if (presente === null) return;
    untrack(() => {
      if (presente === 'coordonnees') return;
      filtres = true;
      // La légende se replie pour ne pas recouvrir la mission à cliquer.
      legende = presente !== 'mission';
      if (presente === 'base') return voyager(carte.base, NIVEAUX[1].z);
      if (presente === 'mission' && mission) return voyager(milieu(carte.base, mission.retrait), NIVEAUX[2].z);
      // L'Essaim : droit sur son plus grand nid.
      if (presente === 'essaim') return voyager(carte.nid, NIVEAUX[1].z);
      // Les autres éléments sont partout : on regarde la planète entière, autour du plus proche.
      const memes = lieux.filter((l) => l.couche === presente);
      const loin = (l: Lieu) => Math.hypot(...ecart(carte.base, l.point));
      const proche = memes.sort((a, b) => loin(a) - loin(b))[0];
      if (proche) voyager(proche.point, presente === 'metropole' || presente === 'capitale' ? 1 : 1.3);
    });
  });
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
    const fond = image(FOND_TEIDE);
    // Les bords sont reliés : la planète se répète autant de fois qu'il faut pour remplir l'écran.
    for (let ix = Math.floor(-x0 / tw); ix < Math.ceil((largeur - x0) / tw); ix++) {
      for (let iy = Math.floor(-y0 / th); iy < Math.ceil((hauteur - y0) / th); iy++) {
        const x = x0 + ix * tw;
        const y = y0 + iy * th;
        if (fond) ctx.drawImage(fond, x, y, tw + 0.5, th + 0.5);
        // De près, les tuiles fines, seulement celles qu'on voit.
        if (echelle * finesse <= 0.85) continue;
        const cw = tw / 8;
        const ch = th / 4;
        for (let r = 0; r < 4; r++) {
          for (let c = 0; c < 8; c++) {
            const tx = x + c * cw;
            const ty = y + r * ch;
            if (tx > largeur || ty > hauteur || tx + cw < 0 || ty + ch < 0) continue;
            const tuile = image(TUILES_TEIDE[r][c]);
            if (tuile) ctx.drawImage(tuile, tx, ty, cw + 0.5, ch + 0.5);
          }
        }
      }
    }
    // Le trajet de la mission : du retrait à la livraison.
    if (mission !== null && coucheVisible('mission')) {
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
  });

  // --- Les gestes : glisser, molette, pincer -----------------------------------------------------
  let curseur = $state<Point | null>(null);
  let choisi = $state<string | null>(null);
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
    if (e.type === 'pointerup' && parcouru < 6) choisi = null;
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
      .map((l) => ({ ...l, place: ecran(l.point) }))
      .filter(({ place: [x, y] }) => x > -30 && y > -30 && x < largeur + 30 && y < hauteur + 30),
  );
  const viserMission = $derived(etape === TUTO.DECOUVRIR_CARTE && presente === 'mission');
  /** Le joueur a perdu de vue ce que l'IA lui montre : le bouton de recentrage clignote. */
  const perdu = $derived(viserMission && !reperes.some((l) => l.couche === 'mission' && l.place[0] < libre));
  function recentrer() {
    if (viserMission && mission) voyager(milieu(carte.base, mission.retrait), NIVEAUX[2].z);
    else voyager(carte.base, bloque ? z : Math.max(z, NIVEAUX[1].z));
  }
  function choisir(lieu: Lieu) {
    choisi = lieu.id;
    if (lieu.couche === 'mission') ui.repereMission = true;
  }
  const fiche = $derived(lieux.find((l) => l.id === choisi && coucheVisible(l.couche)) ?? null);
  /** La fiche s'ouvre à côté du point, sans sortir de la carte. */
  const ancre = $derived.by(() => {
    if (fiche === null || ui.etroit) return '';
    const [x, y] = ecran(fiche.point);
    const gauche = x + 24 + 280 < libre ? x + 24 : x - 304;
    return `left:${Math.max(8, gauche)}px;top:${Math.max(60, Math.min(hauteur - 300, y - 40))}px`;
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
      class:clignote={viserMission && l.couche === 'mission' && fiche === null}
      class:neuf={guide && presente === l.couche}
      class:choisi={l.id === choisi}
      style:transform="translate({l.place[0]}px, {l.place[1]}px) translate(-50%, -50%)"
      aria-label={l.nom}
      title={l.nom}
      onclick={() => choisir(l)}
    >
      <Repere couche={l.couche} />
      {#if ['base', 'metropole', 'capitale', 'mission'].includes(l.couche)}<span class="nom">{l.nom}</span>{/if}
    </button>
  {/each}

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
            <p class="ligne" class:neuf={guide && presente === couche}>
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
    <aside class="fiche" style={ancre}>
      <header>
        <strong>{fiche.nom}</strong>
        <span>{couches[fiche.couche]}</span>
        <button aria-label={t.fermer} onclick={() => (choisi = null)}><Icone trace={SIGNES.croix} taille={14} /></button>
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
      </dl>
      <p>{fiche.texte}</p>
      {#if guide}
        <!-- Pendant la prise en main, on regarde : les portes s'ouvrent avec le jeu libre. -->
      {:else if fiche.couche === 'base'}
        <Lien vers={CHEMIN_RESUME} classe="btn plein">{t.entrer}</Lien>
      {:else if fiche.couche === 'metropole'}
        <Lien vers={cheminVille(fiche.id)} classe="btn plein">{t.entrer}</Lien>
      {:else}
        <span class="flotte">{t.flotte_requise}</span>
      {/if}
    </aside>
  {/if}

  <p class="flottes">{t.aucune_flotte}</p>
</div>

<style>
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
    margin: 0;
    padding: 9px 18px;
    background: rgba(4, 10, 22, 0.84);
    border: 1px solid rgba(120, 190, 255, 0.14);
    color: #8fb0d3;
    font: 600 12px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
    white-space: nowrap;
    pointer-events: none;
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
  .etroit .flottes {
    bottom: 8px;
    font-size: 11px;
    letter-spacing: 1px;
  }
</style>
