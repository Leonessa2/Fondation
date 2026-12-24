<script lang="ts">
  // D1511 : derrière la page d'accueil, le jeu lui-même : une bataille en 3D (la scène des replays, D1463), puis une autre
  // quand elle finit. Une image du jeu la précède, et la remplace au téléphone, en économie de données, en mouvement réduit
  // ou sans 3D. Le bastion, la Métropole et la Capitale n'y sont pas : leur dessin attend la validation de Preda.
  import affiche from '../images/accueil_combat.webp';
  import { aDeLaReserve } from '../lib/puissance';
  import { prendre } from '../lib/scene3d';

  let { vivant = true }: { vivant?: boolean } = $props();

  const SCENES = ['base', 'couvee', 'flottes', 'raid'];
  const economie = (navigator as Navigator & { connection?: { saveData?: boolean } }).connection?.saveData === true;
  const possible = matchMedia('(min-width: 900px) and (min-height: 480px) and (prefers-reduced-motion: no-preference)').matches && !economie;

  let cadre = $state<HTMLIFrameElement | null>(null);
  let partie = $state(false);
  let visible = $state(false);

  const attendre = (ms: number) => new Promise((r) => setTimeout(r, ms));

  /** Une bataille après l'autre, avec un fondu sur l'image fixe entre les deux. */
  async function jouer(f: HTMLIFrameElement): Promise<void> {
    const s = await prendre(f);
    if (!s) {
      partie = false;
      return;
    }
    const page = f.contentWindow as Window & { __pas?: number };
    for (let rang = 1; f.isConnected; rang++) {
      visible = true;
      while (f.isConnected && s.B.t < s.B.fin - 0.4) {
        // Page cachée, ou descendue plus bas que la scène : plus rien ne se calcule.
        page.__pas = document.hidden || scrollY > innerHeight * 0.9 ? 1 : 0;
        // Trop lent pour cet appareil, la scène est passée à l'ancien replay : l'image fixe reste, seule.
        if (!page.location.pathname.endsWith('/cinema.html')) {
          partie = visible = false;
          return;
        }
        await attendre(200);
      }
      visible = false;
      await attendre(1300);
      const avant = s.B;
      f.contentDocument?.querySelector<HTMLButtonElement>(`[data-k="${SCENES[rang % SCENES.length]}"]`)?.click();
      for (let i = 0; i < 100 && f.isConnected && s.B === avant; i++) await attendre(100);
      if (s.B === avant) return;
      await attendre(500);
    }
  }
  $effect(() => {
    if (cadre) void jouer(cadre);
  });

  $effect(() => {
    if (!vivant || !possible) return;
    // La page d'abord, le décor ensuite, et seulement si l'appareil a de la réserve (D1908).
    let quitte = false;
    void aDeLaReserve().then((oui) => (partie = oui && !quitte));
    return () => {
      quitte = true;
      partie = visible = false;
    };
  });
</script>

<div class="fond" class:calme={!vivant}>
  <img src={affiche} alt="" fetchpriority="high" />
  {#if partie}
    <iframe bind:this={cadre} class:visible src="/combat/cinema.html?integre&niveau=1#base" title="" tabindex="-1" aria-hidden="true"></iframe>
  {/if}
  <div class="voile"></div>
</div>

<style>
  .fond {
    position: absolute;
    inset: 0;
    overflow: hidden;
    background: #04070e;
  }
  img,
  iframe {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    border: 0;
    object-fit: cover;
    object-position: 62% 50%;
    pointer-events: none;
  }
  iframe {
    opacity: 0;
    transition: opacity 1.2s ease;
  }
  iframe.visible {
    opacity: 1;
  }
  /* Le texte se lit à gauche et en bas ; la bataille reste nette à droite. */
  .voile {
    position: absolute;
    inset: 0;
    background:
      linear-gradient(90deg, rgba(2, 6, 14, 0.9) 0%, rgba(2, 6, 14, 0.66) 34%, rgba(2, 6, 14, 0.12) 66%, rgba(2, 6, 14, 0.2) 100%),
      linear-gradient(0deg, rgba(2, 6, 14, 0.94) 0%, rgba(2, 6, 14, 0) 34%), linear-gradient(180deg, rgba(2, 6, 14, 0.7) 0%, rgba(2, 6, 14, 0) 18%);
  }
  /* Derrière un formulaire : le même monde, très atténué. */
  .calme img {
    filter: blur(6px) saturate(0.8);
    transform: scale(1.04);
  }
  .calme .voile {
    background: rgba(2, 6, 14, 0.74);
  }
  @media (max-width: 700px) {
    img {
      object-position: 53% 50%;
    }
    .voile {
      background: linear-gradient(180deg, rgba(2, 6, 14, 0.6) 0%, rgba(2, 6, 14, 0.1) 22%, rgba(2, 6, 14, 0.78) 52%, rgba(2, 6, 14, 0.96) 80%);
    }
  }
</style>
