<script lang="ts">
  // D1503 : la base vivante. Derrière le résumé de l'avant-poste, la vraie base du joueur, en 3D, à l'heure du jeu : ses
  // tourelles, son bouclier, le soleil de sa planète, la nuit et ses étoiles. C'est la scène des replays (scene3d.ts), sans
  // combat. L'image du décor reste dessous : elle se voit pendant le chargement, et partout où la 3D ne passe pas.
  import { onDestroy, untrack } from 'svelte';
  import { baseVivanteLente } from '../../lib/reglages.svelte';
  import { replay } from '../../lib/combat.svelte';
  import { ciel, habiter, preparerBase, type BaseHabitee } from '../../lib/scene3d';
  import { jeu } from '../../lib/base.svelte';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  let cadre = $state<HTMLIFrameElement | null>(null);
  let visible = $state(false);
  let scene = $state.raw<BaseHabitee | null>(null);

  // Ce qui se voit de la base : si cela change, la scène se refait.
  const bouclier = $derived(vue.etat.bouclier && vue.etat.bouclier_pv > 0);
  const cle = $derived(`${jeu.planete}/${vue.etat.tourelles.length}/${bouclier}/${vue.etat.degats_pct >= 50}`);
  const donnees = $derived.by(() => {
    void cle;
    return preparerBase(jeu.planete, vue.etat.tourelles.length, bouclier, Math.max(0.02, 1 - vue.etat.degats_pct / 100));
  });
  // L'adresse ne change plus ensuite : la scène se refait sans recharger sa page.
  const premiere = untrack(() => cle);
  const adresse = untrack(() => `/combat/cinema.html?integre&niveau=1#reel=${encodeURIComponent(JSON.stringify(donnees))}`);
  const heure = $derived(vue.date.heure + vue.date.minute / 60);

  /** On laisse d'abord la page s'ouvrir : le décor vient après. */
  let partie = $state(false);
  const attente = setTimeout(() => (partie = true), 900);

  let faite = '';
  $effect(() => {
    const f = cadre;
    if (!f) return;
    void habiter(f).then((s) => {
      if (!f.isConnected) return;
      if (!s) return baseVivanteLente();
      scene = s;
      faite = premiere;
      s.poser(untrack(() => ciel(jeu.planete, heure)));
      visible = true;
    });
  });
  $effect(() => scene?.poser(ciel(jeu.planete, heure)));
  $effect(() => {
    if (cle === faite || !scene || !visible) return;
    faite = cle;
    // D1540 : le temps de la refaire, l'image du décor reprend sa place.
    visible = false;
    void scene.refaire(donnees).then(
      () => (visible = true),
      () => perdue(),
    );
  });

  // La caméra tourne très lentement autour de la base, à 30 images par seconde ; rien ne se dessine si la page est cachée ou
  // si un replay est ouvert par-dessus. Le mouvement réduit du système donne une image fixe.
  const FIXE = matchMedia('(prefers-reduced-motion: reduce)').matches;
  let der = 0;
  const page = $derived(cadre?.parentElement?.querySelector('.defile'));
  let posee = 0;
  // D1220 : la qualité suit la machine. On juge sur le temps entre deux images de l'écran (la médiane de 45) : au-dessus de
  // 26 ms, un cran de moins ; au-dessus de 62 ms au plus bas, l'image fixe. Un trou (page au second plan) ne compte pas.
  let avant = 0;
  let durees: number[] = [];
  function juger(ici: number): void {
    const d = ici - avant;
    avant = ici;
    if (d > 250) {
      durees = [];
      return;
    }
    durees.push(d);
    if (durees.length < 45) return;
    const mediane = durees.sort((a, b) => a - b)[22];
    durees = [];
    if (mediane > 26 && !scene!.alleger() && mediane > 62) {
      scene = null;
      baseVivanteLente();
    }
  }
  /** D1540 : la scène est perdue : on la rouvre une fois ; la fois d'après, l'image du décor suffit. */
  let reprises = 0;
  function perdue(): void {
    scene = null;
    visible = false;
    if (reprises > 0) return baseVivanteLente();
    reprises += 1;
    partie = false;
    setTimeout(() => (partie = true), 1500);
  }
  let image = requestAnimationFrame(battre);
  function battre(ici: number): void {
    image = requestAnimationFrame(battre);
    if (!scene || document.hidden || replay.adresse || (page?.scrollTop ?? 0) > 420 || (FIXE && posee > 40)) return;
    juger(ici);
    if (!scene || ici - der < 31) return;
    posee += 1;
    const dt = Math.min(0.05, (ici - der) / 1000);
    der = ici;
    try {
      if (!scene.vivre(dt, ici / 1000)) perdue();
    } catch {
      perdue();
    }
  }
  onDestroy(() => {
    cancelAnimationFrame(image);
    clearTimeout(attente);
  });
</script>

{#if partie}
  <iframe bind:this={cadre} class:visible src={adresse} title="" tabindex="-1" aria-hidden="true"></iframe>
{/if}

<style>
  iframe {
    position: absolute;
    inset: 0 0 auto;
    z-index: -1;
    width: 100%;
    height: clamp(420px, 66%, 760px);
    border: 0;
    pointer-events: none;
    opacity: 0;
  }
  /* Elle vient en fondu ; elle part d'un coup, avant d'être noire. */
  iframe.visible {
    opacity: 1;
    transition: opacity 1.6s ease;
  }
</style>
