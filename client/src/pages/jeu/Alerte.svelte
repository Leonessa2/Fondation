<script lang="ts">
  // D1360 (Preda, 21/12 : « ajoute l'alerte de l'Essaim au chapitre 4 ») : la première rencontre avec l'Essaim, sans rien
  // à perdre. 1. L'alerte : les bords de l'écran rougeoient, un bandeau l'annonce, l'IA demande de couper le courant.
  // 2. Le noir : la base vue du ciel s'éteint lampe après lampe, la nuée passe au-dessus et son ombre court sur le sol.
  // 3. Les lampes se rallument, l'IA reprend. Tout se joue dans le navigateur : aucune règle, aucun dégât.
  // Le dessin : une image du jeu et un canevas 2D (vignettes préparées une fois), léger pour les petites configurations
  // (D1220) ; sans mouvement si le joueur l'a demandé (prefers-reduced-motion). Passable ([Échap] ou le bouton).
  import { IMAGES } from '../../lib/images';
  import { sonner } from '../../lib/son.svelte';
  import { alerte, attente, finAlerte } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';

  const t = textes.jeu.alerte;
  const contact = $derived(attente() === 'silence');
  const noir = $derived(contact && alerte.noir);

  /** Les lampes de la base : place en % de l'image, taille en % de sa largeur. */
  const LAMPES = [
    [41.6, 50.8, 1.5], [57.4, 50.9, 1.7], [47.2, 32.6, 1.1], [58.8, 30.4, 0.9], [52.5, 32.9, 0.8], [37.2, 44.6, 0.9], [45.8, 54.8, 1],
    [62.8, 47.2, 1], [65.4, 84.5, 1.2], [63.9, 78.8, 0.9], [34.2, 73.2, 1.2], [14.2, 80.6, 1.1], [18.2, 27.5, 1.1], [18.9, 36.5, 0.8],
    [97.6, 41, 1], [75.6, 28.2, 0.9], [38.2, 21.6, 0.7], [70.6, 91.8, 1.3], [56.2, 84, 0.8], [25.5, 51.6, 0.8],
  ];
  /** Le passage, en millisecondes. */
  const RETOUR = 7600;
  const FIN = 9000;

  let retour = $state(false);
  let toile = $state<HTMLCanvasElement | null>(null);
  function rallumer() {
    retour = true;
    sonner('rallumage');
  }

  $effect(() => {
    if (contact && !noir) sonner('alerte');
  });
  $effect(() => {
    if (!noir) return;
    sonner('coupure');
    retour = false;
    const calme = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    const minuteries = [setTimeout(rallumer, calme ? 3600 : RETOUR), setTimeout(finAlerte, calme ? 4600 : FIN)];
    const touche = (e: KeyboardEvent) => {
      if (e.key !== 'Escape') return;
      e.preventDefault();
      e.stopPropagation();
      finAlerte();
    };
    window.addEventListener('keydown', touche, true);
    const arreter = calme || !toile ? () => {} : nuee(toile);
    return () => {
      for (const m of minuteries) clearTimeout(m);
      window.removeEventListener('keydown', touche, true);
      arreter();
    };
  });

  // --- La nuée --------------------------------------------------------------------------------------------
  const COTE = 160;
  /** Un insecte vu du dessus, tête vers le haut : lourd, sombre, les ailes couchées vers l'arrière. `ouverture` : le
   *  battement des ailes (0 à 1). */
  function dessiner(c: CanvasRenderingContext2D, ouverture: number, ombre: boolean) {
    const m = COTE / 2;
    c.translate(m, m - 6);
    c.lineCap = 'round';
    c.lineJoin = 'round';
    for (const cote of [-1, 1]) {
      c.save();
      c.scale(cote, 1);
      // Les pattes : trois paires coudées, les premières tendues vers la proie.
      c.strokeStyle = ombre ? '#000' : '#0b0910';
      for (const [y, x1, y1, x2, y2, trait] of [[-20, 15, -34, 11, -52, 3.2], [-13, 24, -14, 34, 2, 2.6], [-6, 21, 8, 27, 32, 2.6]]) {
        c.lineWidth = trait;
        c.beginPath();
        c.moveTo(5, y);
        c.lineTo(x1, y1);
        c.lineTo(x2, y2);
        c.stroke();
      }
      // Les ailes : longues, étroites, rabattues vers l'arrière.
      for (const [y, long, large, repos] of [[-16, 66, 11, 0.42], [-8, 48, 10, 0.86]]) {
        c.save();
        c.translate(6, y);
        c.rotate(repos + (0.5 - ouverture) * 0.7);
        c.beginPath();
        c.moveTo(0, -2);
        c.bezierCurveTo(long * 0.35, -large, long * 0.8, -large * 0.9, long, 0);
        c.bezierCurveTo(long * 0.8, large * 0.75, long * 0.3, large * 0.7, 0, 3);
        c.closePath();
        c.fillStyle = ombre ? 'rgba(0,0,0,0.8)' : 'rgba(34,32,46,0.62)';
        c.fill();
        if (!ombre) {
          c.strokeStyle = 'rgba(168,178,205,0.34)';
          c.lineWidth = 0.9;
          c.stroke();
          c.lineWidth = 0.6;
          for (const v of [-0.45, 0, 0.4]) {
            c.beginPath();
            c.moveTo(2, 0);
            c.quadraticCurveTo(long * 0.45, large * v * 1.3, long * 0.9, large * v * 0.4);
            c.stroke();
          }
        }
        c.restore();
      }
      // Les mandibules.
      c.lineWidth = 3;
      c.beginPath();
      c.moveTo(4, -40);
      c.quadraticCurveTo(11, -49, 3, -56);
      c.stroke();
      c.restore();
    }
    const matiere = (r: number) => {
      if (ombre) return '#000';
      const g = c.createLinearGradient(-r, 0, r, 0);
      g.addColorStop(0, '#56607c');
      g.addColorStop(0.22, '#23212f');
      g.addColorStop(0.6, '#0c0a12');
      g.addColorStop(1, '#060509');
      return g;
    };
    // L'abdomen : segmenté, terminé par un dard.
    c.fillStyle = matiere(12);
    c.beginPath();
    c.moveTo(-4, -2);
    c.bezierCurveTo(-15, 8, -13, 38, 0, 66);
    c.bezierCurveTo(13, 38, 15, 8, 4, -2);
    c.closePath();
    c.fill();
    if (!ombre) {
      c.lineWidth = 1.3;
      for (const [y, r] of [[8, 9.5], [17, 11], [26, 10.5], [35, 8.5], [44, 6]]) {
        c.strokeStyle = 'rgba(128,140,175,0.32)';
        c.beginPath();
        c.moveTo(-r, y - 2);
        c.quadraticCurveTo(0, y + 5, r, y - 2);
        c.stroke();
      }
    }
    const ovale = (y: number, rx: number, ry: number) => {
      c.fillStyle = matiere(rx);
      c.beginPath();
      c.ellipse(0, y, rx, ry, 0, 0, Math.PI * 2);
      c.fill();
    };
    ovale(-14, 10, 13);
    ovale(-34, 8.5, 8);
    if (!ombre) {
      // Les yeux, seule couleur de la bête : le violet de l'Essaim sur la carte.
      for (const cote of [-1, 1]) {
        c.fillStyle = 'rgba(190,96,255,0.95)';
        c.beginPath();
        c.ellipse(cote * 6, -37, 2.1, 3.4, cote * 0.5, 0, Math.PI * 2);
        c.fill();
      }
    }
  }
  function vignette(ouverture: number, ombre: boolean, flou = 0): HTMLCanvasElement {
    const v = document.createElement('canvas');
    v.width = v.height = COTE;
    const c = v.getContext('2d')!;
    if (flou > 0) c.filter = `blur(${flou}px)`;
    dessiner(c, ouverture, ombre);
    return v;
  }

  /** Fait passer la nuée sur la toile, du fond de l'image vers nous ; rend de quoi l'arrêter. */
  function nuee(cible: HTMLCanvasElement): () => void {
    const c = cible.getContext('2d');
    if (!c) return () => {};
    const ratio = Math.min(window.devicePixelRatio || 1, 1.5);
    const L = cible.clientWidth;
    const H = cible.clientHeight;
    cible.width = Math.round(L * ratio);
    cible.height = Math.round(H * ratio);
    const ouvertures = [0, 0.35, 0.8, 1, 0.6, 0.2];
    const ailes = ouvertures.map((o) => vignette(o, false));
    const ombres = ouvertures.map((o) => vignette(o, true, 2.5));
    const proches = ouvertures.map((o) => vignette(o, false, 1.4));
    const taille = Math.max(L, H * 1.2) / 1366;
    const nombre = L < 700 ? 70 : 130;
    const insectes = Array.from({ length: nombre }, (_, i) => ({
      depart: 1300 + (i / nombre) * 3000 + Math.random() * 500,
      duree: 2300 + Math.random() * 700,
      ecart: (Math.random() + Math.random() - 1) * 0.95,
      echelle: 0.75 + Math.random() * 0.5,
      phase: Math.random() * 6,
      onde: 6 + Math.random() * 16,
      proche: false,
    }));
    // Trois passent tout près de nous : la peur vient d'eux.
    for (const [depart, ecart, echelle] of [[2500, -0.1, 3.4], [3500, 0.5, 4.6], [4300, -0.5, 3.9]]) {
      insectes.push({ depart, duree: 1700, ecart, echelle, phase: Math.random() * 6, onde: 10, proche: true });
    }
    const debut = performance.now();
    let image = 0;
    const lieu = (k: (typeof insectes)[number], p: number) => {
      // Le fond de l'image est loin : on avance d'abord lentement, puis de plus en plus vite.
      const q = p ** 1.7;
      const e = 0.2 + 1.25 * q;
      return {
        x: L * (0.68 - 0.3 * q) + k.ecart * L * (0.16 + 0.55 * q) + Math.sin(p * 9 + k.phase) * k.onde * e,
        y: -0.1 * H + 1.35 * H * q,
        e: e * k.echelle * taille * (k.proche ? 1 : 0.66),
      };
    };
    const tour = (instant: number) => {
      const temps = instant - debut;
      c.setTransform(ratio, 0, 0, ratio, 0, 0);
      c.clearRect(0, 0, L, H);
      const poses = insectes
        .map((k) => ({ k, p: (temps - k.depart) / k.duree }))
        .filter(({ p }) => p > 0 && p < 1)
        .map(({ k, p }) => {
          const ici = lieu(k, p);
          const apres = lieu(k, p + 0.01);
          const battement = Math.floor((temps / 38 + k.phase) % 6);
          return { k, ici, cap: Math.atan2(apres.y - ici.y, apres.x - ici.x) + Math.PI / 2, battement, p };
        })
        .sort((a, b) => a.ici.e - b.ici.e);
      const poser = (v: HTMLCanvasElement, x: number, y: number, e: number, cap: number, alpha: number) => {
        c.globalAlpha = alpha;
        c.setTransform(ratio * e * Math.cos(cap), ratio * e * Math.sin(cap), -ratio * e * Math.sin(cap), ratio * e * Math.cos(cap), ratio * x, ratio * y);
        c.drawImage(v, -COTE / 2, -COTE / 2);
      };
      // Les ombres d'abord, plus loin et plus petites que ceux qui volent.
      for (const { ici, cap, battement, p } of poses) poser(ombres[battement], ici.x + 62 * ici.e, ici.y + 118 * ici.e, ici.e * 0.86, cap, 0.62 * Math.min(1, p * 5));
      for (const { k, ici, cap, battement, p } of poses) poser((k.proche ? proches : ailes)[battement], ici.x, ici.y, ici.e, cap, Math.min(1, p * 5));
      c.globalAlpha = 1;
      if (temps < FIN) image = requestAnimationFrame(tour);
    };
    image = requestAnimationFrame(tour);
    return () => cancelAnimationFrame(image);
  }
</script>

{#if contact && !noir}
  <div class="contact" aria-hidden="true"></div>
  <div class="bandeau" role="alert">
    <b>{t.titre}</b>
    <span>{t.texte}</span>
  </div>
{/if}

{#if noir}
  <div class="noir" class:retour role="dialog" aria-modal="true" aria-label={t.noir}>
    <div class="scene">
      <img src={IMAGES.base} alt="" />
      <span class="nuit"></span>
      {#each LAMPES as [x, y, taille], i (i)}
        <span class="lampe" style:left="{x}%" style:top="{y}%" style:width="{taille * 3}%" style:--rang={i}></span>
      {/each}
    </div>
    <canvas bind:this={toile} aria-hidden="true"></canvas>
    <span class="bandes" aria-hidden="true"></span>
    {#key retour}<p class="legende">{retour ? t.passe : t.silence}</p>{/key}
    <button class="passer" onclick={finAlerte}>{t.passer} <kbd>[Échap]</kbd></button>
  </div>
{/if}

<style>
  .contact {
    position: fixed;
    inset: 0;
    z-index: 110;
    pointer-events: none;
    background: radial-gradient(ellipse at center, transparent 52%, rgba(255, 36, 48, 0.42) 100%);
    animation: pouls 1.8s ease-in-out infinite;
  }
  @keyframes pouls {
    50% {
      opacity: 0.35;
    }
  }
  .bandeau {
    position: fixed;
    z-index: 121;
    top: 134px;
    left: 50%;
    display: flex;
    align-items: baseline;
    gap: 14px;
    max-width: calc(100vw - 32px);
    box-sizing: border-box;
    padding: 9px 20px;
    transform: translateX(-50%);
    pointer-events: none;
    white-space: nowrap;
    color: #ffe3e3;
    background: rgba(44, 5, 10, 0.94);
    border: 1px solid rgba(255, 84, 92, 0.75);
    font: 600 15px var(--titre);
    letter-spacing: 0.06em;
    animation: entree 0.35s ease-out;
  }
  .bandeau b {
    color: #ff6b70;
    text-transform: uppercase;
    letter-spacing: 0.16em;
  }
  @keyframes entree {
    from {
      opacity: 0;
      transform: translate(-50%, -14px);
    }
  }
  .noir {
    position: fixed;
    inset: 0;
    z-index: 200;
    overflow: hidden;
    background: #02040a;
    animation: apparait 0.35s ease-out;
  }
  @keyframes apparait {
    from {
      opacity: 0;
    }
  }
  /* L'image couvre l'écran en gardant ses proportions : les lampes restent sur leurs fenêtres. */
  .scene {
    position: absolute;
    top: 50%;
    left: 50%;
    width: max(100vw, 160vh);
    height: max(62.5vw, 100vh);
    transform: translate(-50%, -50%);
  }
  .scene img {
    width: 100%;
    height: 100%;
    display: block;
    object-fit: cover;
    filter: brightness(1.05) contrast(1.12) saturate(0.45);
  }
  .nuit {
    position: absolute;
    inset: 0;
    background: radial-gradient(ellipse at 52% 42%, #6f8fc4 0%, #40609a 45%, #182a50 100%);
    mix-blend-mode: multiply;
  }
  .lampe {
    position: absolute;
    aspect-ratio: 1.25;
    transform: translate(-50%, -50%);
    border-radius: 50%;
    mix-blend-mode: screen;
    background: radial-gradient(closest-side, #fff0cf 0, rgba(255, 190, 104, 0.8) 7%, rgba(255, 150, 60, 0.26) 24%, rgba(255, 130, 40, 0.08) 55%, transparent 100%);
    animation: eteint 0.18s linear forwards;
    animation-delay: calc(0.35s + var(--rang) * 0.045s);
  }
  @keyframes eteint {
    to {
      opacity: 0;
    }
  }
  .retour .lampe {
    animation: rallume 0.3s ease-out backwards;
    animation-delay: calc(var(--rang) * 0.045s);
  }
  @keyframes rallume {
    from {
      opacity: 0;
    }
  }
  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }
  .bandes {
    position: absolute;
    inset: 0;
    pointer-events: none;
    background: linear-gradient(180deg, #000 0 8%, transparent 8% 74%, rgba(0, 0, 0, 0.6) 90%, #000 92%);
  }
  .legende {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 12%;
    margin: 0;
    padding: 0 20px;
    text-align: center;
    color: #eef4ff;
    font: 500 clamp(18px, 2.2vw, 28px) var(--titre);
    text-shadow: 0 2px 12px #000;
    animation: apparait 0.9s ease-out backwards;
    animation-delay: 1.3s;
  }
  .retour .legende {
    animation-delay: 0.2s;
  }
  .passer {
    position: absolute;
    right: 24px;
    bottom: calc(4% - 12px);
    padding: 8px 12px;
    color: #a9bdd6;
    background: none;
    border: 0;
    font: 500 13px var(--titre);
    cursor: pointer;
  }
  .passer:hover,
  .passer:focus-visible {
    color: #fff;
  }
  .passer kbd {
    font: inherit;
    opacity: 0.7;
  }
  @media (max-width: 700px) {
    .bandeau {
      top: 206px;
      font-size: 13px;
      gap: 10px;
      padding: 8px 14px;
    }
    .passer kbd {
      display: none;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .contact,
    .bandeau,
    .noir,
    .legende {
      animation: none;
    }
  }
</style>
