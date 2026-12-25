<script lang="ts">
  // La scène d'un atelier derrière le titre de sa page, à la place de sa photo. L'image fixe d'abord ; le rendu 3D ne se
  // charge qu'une fois la page prête, seulement si l'atelier produit et si la machine le peut (`imageFixe`), et il
  // s'arrête dès qu'on ne le voit plus ou qu'on ne touche plus à rien. À l'arrêt : l'image fixe, froide (Batiment.svelte).
  import { untrack } from 'svelte';
  import { chargerMoteur, imageFixe, tientEnHaute } from '../../lib/scenes/choix';
  import type { CleScene } from '../../lib/scenes/moteur';
  import imageO from '../../images/scenes/scene-o.webp';
  import imageSf from '../../images/scenes/scene-sf.webp';
  import imageSc from '../../images/scenes/scene-sc.webp';
  import imageSa from '../../images/scenes/scene-sa.webp';

  let { cle, marche, moule, metal }: { cle: CleScene; marche: boolean; moule: string; metal: string } = $props();

  const IMAGES: Record<CleScene, string> = { o: imageO, sf: imageSf, sa: imageSa, sc: imageSc };
  /** Sans geste depuis ce temps, l'image se fige. PROVISOIRE. */
  const REPOS_MS = 90_000;
  let hote: HTMLDivElement;
  let moteur = $state<typeof import('../../lib/scenes/moteur') | null>(null);
  /** Le rendu a dessiné ses premières images : il prend la place de l'image fixe. */
  let montree = $state(false);
  /** Premier moteur en qualité Moyenne : ses bords sont en escalier, on l'adoucit. */
  let doux = $state(true);

  $effect(() => moteur?.regler(moule, metal, marche));

  $effect(() => {
    if (!marche || untrack(() => imageFixe(cle))) return;
    const scene = cle;
    let fini = false;
    let vue = true;
    let geste = performance.now();
    let endormie = false;
    let image = 0;
    let pause: ReturnType<typeof setTimeout> | undefined;
    let boucle: ((t: number) => void) | null = null;
    const reprendre = () => {
      cancelAnimationFrame(image);
      clearTimeout(pause);
      endormie = false;
      if (boucle && vue && !document.hidden) image = requestAnimationFrame(boucle);
    };
    // Le jeu reste ouvert des heures sans qu'on y touche : la scène se fige alors, et repart au premier geste.
    const bouger = () => {
      geste = performance.now();
      if (endormie) reprendre();
    };
    const GESTES = ['pointermove', 'pointerdown', 'wheel', 'keydown'] as const;
    for (const g of GESTES) window.addEventListener(g, bouger, { passive: true });
    const vigie = new IntersectionObserver(([e]) => {
      vue = e.isIntersecting;
      reprendre();
    });
    vigie.observe(hote);
    document.addEventListener('visibilitychange', reprendre);
    const demarrer = async () => {
      const m = await chargerMoteur(scene);
      if (fini) return;
      // Le moteur des ateliers choisit seul sa qualité, « Haute » au mieux ; le premier part de « Moyenne ».
      const premier = scene === 'o';
      m.plafonner(premier ? 2 : 1);
      doux = premier;
      m.regler(moule, metal, true);
      // `?cyc=0.42` dans l'adresse fige le cycle, pour comparer des captures (D1142).
      const cyc = new URLSearchParams(location.search).get('cyc');
      m.figer(cyc === null ? null : Number(cyc));
      moteur = m;
      const cadre = m.creer(scene, IMAGES[scene]);
      hote.append(cadre);
      let images = 0;
      let dernier = 0;
      boucle = (t) => {
        if (t - dernier < 40) {
          image = requestAnimationFrame(boucle!);
          return;
        }
        dernier = t;
        m.dessiner(scene, t);
        if (!montree && cadre.dataset.etat === 'prêt' && ++images > 8) {
          // Le moteur a chronométré ses premières images : trop lourd ici, l'image fixe reste.
          if (imageFixe(scene)) {
            boucle = null;
            m.liberer(scene);
            return;
          }
          if (premier && tientEnHaute(scene)) {
            m.plafonner(1);
            doux = false;
          }
          montree = true;
        }
        if (montree && t - geste > REPOS_MS) {
          endormie = true;
          return;
        }
        // Vingt-quatre images par seconde : entre deux, la page dort (D1915).
        pause = setTimeout(() => (image = requestAnimationFrame(boucle!)), 28);
      };
      reprendre();
    };
    // Après tout le reste de la page.
    const calme = window.requestIdleCallback ?? ((f: () => void) => setTimeout(f, 800));
    const attente = setTimeout(() => calme(() => void (fini || demarrer())), 900);
    return () => {
      fini = true;
      clearTimeout(attente);
      clearTimeout(pause);
      cancelAnimationFrame(image);
      vigie.disconnect();
      for (const g of GESTES) window.removeEventListener(g, bouger);
      document.removeEventListener('visibilitychange', reprendre);
      moteur?.liberer(scene);
      moteur = null;
      montree = false;
      doux = true;
    };
  });
</script>

<div class="scene" class:montree class:doux bind:this={hote}><img src={IMAGES[cle]} alt="" width="1396" height="404" /></div>

<style>
  /* Couvre la bannière (420 px de haut) sans déformer la scène : le bord gauche reste celui de la scène. */
  .scene {
    position: absolute;
    left: 0;
    top: 50%;
    width: max(100%, 1452px);
    aspect-ratio: 1396 / 404;
    transform: translateY(-50%);
  }
  .scene > img,
  .scene > :global(.fo-vue),
  .scene :global(.fo-vue canvas) {
    position: absolute;
    inset: 0;
    display: block;
    width: 100%;
    height: 100%;
  }
  .scene > :global(.fo-vue) {
    opacity: 0;
    transition: opacity 0.9s ease-out;
  }
  .montree > :global(.fo-vue) {
    opacity: 1;
  }
  .doux > :global(.fo-vue canvas) {
    filter: blur(0.6px);
  }
  .scene :global(.fo-qual) {
    display: none;
  }
</style>
