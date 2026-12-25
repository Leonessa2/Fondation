<script lang="ts">
  // D1142 (Lot 21, applique D1220) : la scène animée en tête de l'onglet Fonctionnement (Fonderie, Façonneuse,
  // Constructeur), portée telle quelle de la maquette d'ingénierie v48. L'image fixe s'affiche tout de suite ; le moteur
  // (lib/scenes/moteur.js pour la Fonderie, lib/scenes/ateliers pour les autres, D1230) n'est chargé qu'à la première ouverture, et le rendu 3D remplace
  // l'image dès qu'il est prêt. La qualité se choisit seule par mesure (bouton en haut à droite pour la forcer) ; en
  // quittant la page, le contexte WebGL est libéré. PROVISOIRE (Q-K223) : avec « animations réduites », l'image fixe.
  import { onMount } from 'svelte';
  import { chargerMoteur } from '../../lib/scenes/choix';
  import type { CleScene } from '../../lib/scenes/moteur';
  import imageO from '../../images/scenes/scene-o.webp';
  import imageSf from '../../images/scenes/scene-sf.webp';
  import imageSc from '../../images/scenes/scene-sc.webp';
  import imageSa from '../../images/scenes/scene-sa.webp';

  // D1144 : le poste de coulée montre le moule et le métal de la recette choisie à la Fonderie.
  let {
    cle,
    coule = false,
    moule = 'lingot',
    metal = 'fer',
  }: { cle: CleScene; coule?: boolean; moule?: string; metal?: string } = $props();

  const IMAGES: Partial<Record<CleScene, string>> = { o: imageO, sf: imageSf, sa: imageSa, sc: imageSc };
  let hote: HTMLDivElement;
  let moteur: typeof import('../../lib/scenes/moteur') | null = $state(null);

  $effect(() => {
    // La Fonderie coule quand elle produit, dans le moule et le métal de sa recette.
    moteur?.regler(moule, metal, coule);
  });

  onMount(() => {
    if (matchMedia('(prefers-reduced-motion: reduce)').matches) return;
    let fini = false;
    let image = 0;
    let pause: ReturnType<typeof setTimeout> | undefined;
    const scene = cle;
    chargerMoteur(scene).then((m) => {
      if (fini) return;
      moteur = m;
      m.regler(moule, metal, coule);
      // `?cyc=0.42` dans l'adresse fige le cycle, comme dans la maquette, pour comparer des captures.
      const cyc = new URLSearchParams(location.search).get('cyc');
      m.figer(cyc === null ? null : Number(cyc));
      hote.replaceChildren(m.creer(scene, IMAGES[scene] ?? ''));
      // D1915 : le moteur dessine trente images par seconde. Entre deux, la page dort au lieu de se réveiller à chaque
      // rafraîchissement de l'écran pour rien.
      let dernier = 0;
      const boucle = (t: number) => {
        if (t - dernier < 31) {
          image = requestAnimationFrame(boucle);
          return;
        }
        dernier = t;
        m.dessiner(scene, t);
        pause = setTimeout(() => (image = requestAnimationFrame(boucle)), 18);
      };
      image = requestAnimationFrame(boucle);
    });
    return () => {
      fini = true;
      cancelAnimationFrame(image);
      clearTimeout(pause);
      moteur?.liberer(scene);
    };
  });
</script>

<div class="sc-bloc">
  <div class="hote" bind:this={hote}>
    <img src={IMAGES[cle]} alt="" width="1396" height="404" />
  </div>
</div>

<style>
  /* Deux fois la classe : la page donne une marge intérieure à ses blocs, la scène n'en veut pas (bande noire au téléphone). */
  .sc-bloc.sc-bloc {
    padding: 0;
    overflow: hidden;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: #03070d;
  }
  .hote,
  .hote img {
    display: block;
    width: 100%;
    height: auto;
    aspect-ratio: 1396 / 404;
  }
  /* Le cadre du moteur (maquette v48, .sc-bloc .fo-vue). */
  .hote :global(.fo-vue) {
    position: relative;
    width: 100%;
    height: auto;
    aspect-ratio: 1396 / 404;
    background: #03070d;
    overflow: hidden;
  }
  .hote :global(.fo-vue canvas) {
    position: absolute;
    left: 0;
    top: 0;
    width: 100%;
    height: 100%;
    display: block;
  }
  .hote :global(.fo-qual) {
    position: absolute;
    right: 8px;
    top: 8px;
    z-index: 2;
    font: 600 11px Rajdhani, sans-serif;
    letter-spacing: 0.04em;
    color: rgba(143, 176, 211, 0.75);
    background: rgba(3, 7, 13, 0.6);
    border: 1px solid rgba(143, 176, 211, 0.2);
    padding: 2px 8px;
    cursor: pointer;
  }
  /* M10 (D1432) : 44 px au doigt. */
  :global(.fd.etroit) .hote :global(.fo-qual) {
    min-height: 44px;
    padding: 2px 12px;
    font-size: 12px;
  }
  .hote :global(.fo-qual:hover) {
    color: #cfe3f7;
    border-color: rgba(143, 176, 211, 0.5);
  }
</style>
