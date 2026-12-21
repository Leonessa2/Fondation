<script lang="ts">
  // D1351 : l'arrivée du colon, avant son premier geste (audit de la prise en main : « aucune promesse dans les cinq
  // premières minutes »). Quatre plans d'environ six secondes, faits des images du jeu : la planète vue d'en haut, son
  // paysage, la base en ruine, puis le noir et l'appel. Les textes reprennent ceux du jeu (description de la planète à
  // l'inscription, constat de l'IA en E1M3), rien d'inventé. Passable à tout moment ([Échap], [Entrée] ou le bouton),
  // montrée une seule fois par compte. Rien que des images et des transformations CSS : aucun coût pour les petites
  // configurations (D1220), et sans mouvement si le joueur l'a demandé (prefers-reduced-motion).
  import { onMount } from 'svelte';
  import { fondDe } from '../../lib/images-carte';
  import { IMAGES } from '../../lib/images';
  import { remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';

  // D1352 : après le prologue (capsule écrasée), l’arrivée reprend à la base en ruine (depuis = 2).
  let { planete, fin, depuis = 0 }: { planete: string; fin: () => void; depuis?: number } = $props();

  const t = textes.jeu.arrivee;
  const nomPlanete = $derived((textes.jeu.planetes as Record<string, string>)[planete] ?? planete);
  const description = $derived((textes.inscription.planetes as Record<string, string>)[planete] ?? '');

  type Plan = { image: string; classe: string; surtitre?: string; titre?: string; texte: string };
  const plans: Plan[] = $derived([
    { image: fondDe(planete) ?? IMAGES.fond, classe: 'planete', surtitre: t.systeme, titre: nomPlanete, texte: description },
    { image: IMAGES.fond, classe: 'paysage', texte: t.essaim },
    { image: IMAGES.base, classe: 'base', texte: remplir(t.base, { de_planete: /^[aeiouyéèêâîôû]/i.test(nomPlanete) ? `d’${nomPlanete}` : `de ${nomPlanete}` }) },
    { image: '', classe: 'noir', texte: t.appel },
  ].slice(depuis));
  /** Durée d'un plan (ms) ; le dernier s'efface plus vite. */
  const DUREE = 6200;

  let rang = $state(0);
  let sortie = $state(false);

  function terminer() {
    if (sortie) return;
    sortie = true;
    // Le temps du fondu au noir, puis le jeu (écran gris, première réplique de l'IA).
    setTimeout(fin, 700);
  }

  onMount(() => {
    const minuterie = setInterval(() => {
      if (rang < plans.length - 1) rang += 1;
      else {
        clearInterval(minuterie);
        terminer();
      }
    }, DUREE);
    const touche = (e: KeyboardEvent) => {
      if (e.key === 'Escape' || e.key === 'Enter' || e.key === ' ') {
        e.preventDefault();
        terminer();
      }
    };
    window.addEventListener('keydown', touche);
    return () => {
      clearInterval(minuterie);
      window.removeEventListener('keydown', touche);
    };
  });
</script>

<div class="arrivee" class:sortie role="dialog" aria-modal="true" aria-label={t.titre}>
  {#each plans as p, i (i)}
    <div class="plan {p.classe}" class:vu={i === rang} aria-hidden={i !== rang}>
      {#if p.image}<img src={p.image} alt="" />{/if}
      <span class="voile"></span>
      <div class="legende">
        {#if p.surtitre}<p class="surtitre">{p.surtitre}</p>{/if}
        {#if p.titre}<h1>{p.titre}</h1>{/if}
        <p class="texte">{p.texte}</p>
      </div>
    </div>
  {/each}
  <span class="bandes" aria-hidden="true"></span>
  <div class="avance" aria-hidden="true">
    {#each plans as _, i (i)}<span class:fait={i < rang} class:en-cours={i === rang}></span>{/each}
  </div>
  <button class="passer" onclick={terminer}>{t.passer} <kbd>[Échap]</kbd></button>
</div>

<style>
  .arrivee {
    position: fixed;
    inset: 0;
    z-index: 200;
    background: #000;
    overflow: hidden;
    transition: opacity 0.7s ease;
  }
  .arrivee.sortie {
    opacity: 0;
  }
  .plan {
    position: absolute;
    inset: 0;
    opacity: 0;
    transition: opacity 1.4s ease;
  }
  .plan.vu {
    opacity: 1;
  }
  .plan img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    transform: scale(1.04);
    filter: saturate(0.9) contrast(1.05);
  }
  /* Chaque plan bouge lentement, comme une caméra (Ken Burns) ; seulement quand il est à l'écran. */
  .plan.vu img {
    animation: 7s ease-out forwards var(--mouvement, approche);
  }
  .planete {
    --mouvement: descente;
  }
  .paysage {
    --mouvement: travelling;
  }
  .base {
    --mouvement: approche;
  }
  @keyframes descente {
    from {
      transform: scale(1.02) translate(0, 0);
    }
    to {
      transform: scale(1.35) translate(-3%, 4%);
    }
  }
  @keyframes travelling {
    from {
      transform: scale(1.12) translateX(3%);
    }
    to {
      transform: scale(1.12) translateX(-3%);
    }
  }
  @keyframes approche {
    from {
      transform: scale(1.04);
    }
    to {
      transform: scale(1.22) translateY(-2%);
    }
  }
  .voile {
    position: absolute;
    inset: 0;
    background:
      radial-gradient(ellipse at 50% 45%, transparent 35%, rgba(0, 0, 0, 0.75) 100%),
      linear-gradient(to top, rgba(0, 0, 0, 0.85) 0%, transparent 45%);
  }
  .noir .voile {
    background: #000;
  }
  /* Bandes de cinéma, haut et bas. */
  .bandes {
    position: absolute;
    inset: 0;
    pointer-events: none;
    box-shadow:
      inset 0 7vh 0 #000,
      inset 0 -7vh 0 #000;
  }
  .legende {
    position: absolute;
    left: 8vw;
    right: 8vw;
    bottom: 15vh;
    color: #e6f1ff;
    opacity: 0;
    transform: translateY(12px);
    transition:
      opacity 1s ease 0.6s,
      transform 1s ease 0.6s;
  }
  .vu .legende {
    opacity: 1;
    transform: none;
  }
  .noir .legende {
    bottom: auto;
    top: 50%;
    transform: translateY(-50%);
    text-align: center;
  }
  .surtitre {
    margin: 0 0 6px;
    font: 700 12px var(--titre);
    letter-spacing: 0.35em;
    text-transform: uppercase;
    color: #43d1ff;
  }
  h1 {
    margin: 0 0 10px;
    font: 700 clamp(48px, 9vw, 112px) / 0.95 var(--titre);
    letter-spacing: 0.14em;
    text-transform: uppercase;
    text-shadow: 0 0 42px rgba(67, 209, 255, 0.35);
  }
  .texte {
    margin: 0;
    max-width: 38ch;
    font: 400 clamp(17px, 2.1vw, 24px) / 1.4 var(--corps);
    text-shadow: 0 2px 12px rgba(0, 0, 0, 0.9);
  }
  .noir .texte {
    max-width: none;
    font: 700 clamp(26px, 4vw, 48px) / 1.2 var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: #43d1ff;
    text-shadow: 0 0 36px rgba(67, 209, 255, 0.45);
  }
  .avance {
    position: absolute;
    left: 8vw;
    bottom: calc(7vh + 18px);
    display: flex;
    gap: 6px;
  }
  .avance span {
    width: 34px;
    height: 2px;
    background: rgba(230, 241, 255, 0.2);
  }
  .avance span.fait,
  .avance span.en-cours {
    background: #43d1ff;
  }
  .passer {
    position: absolute;
    right: 4vw;
    bottom: calc(7vh + 10px);
    padding: 8px 14px;
    border: 1px solid rgba(120, 190, 255, 0.35);
    background: rgba(2, 6, 14, 0.6);
    color: #c9dbef;
    font: 700 11px var(--titre);
    letter-spacing: 0.2em;
    text-transform: uppercase;
    cursor: pointer;
  }
  .passer:hover {
    border-color: #43d1ff;
    color: #fff;
  }
  .passer kbd {
    margin-left: 6px;
    font: inherit;
    color: #8fa6bf;
  }
  @media (prefers-reduced-motion: reduce) {
    .plan.vu img {
      animation: none;
    }
    .legende {
      transition: opacity 0.4s ease;
      transform: none;
    }
  }
  @media (max-width: 900px) {
    .passer {
      min-height: 44px;
      font-size: 12px;
    }
  }
  @media (max-width: 700px) {
    .legende {
      left: 6vw;
      right: 6vw;
      bottom: 18vh;
    }
    .passer kbd {
      display: none;
    }
  }
</style>
