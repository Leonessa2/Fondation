<script lang="ts">
  // Le visiophone / minimap (maquette MiniCarte) : en veille il montre le plan de la base ;
  // quand quelqu'un appelle (l'IA du joueur, une compagnie), son visage prend l'écran et sa
  // réplique s'affiche dessous. Sous l'écran : l'objectif en cours de la prise en main.
  import { agir, jeu } from '../../lib/base.svelte';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { IMAGES } from '../../lib/images';
  import { objectif, repliqueSuivante, visio } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue, compact = false }: { vue: VueBase; compact?: boolean } = $props();

  const t = textes.jeu.tutoriel;
  const voix: Record<string, { nom: string; role: string }> = t.voix;

  const replique = $derived(visio.file[0] ?? null);
  const but = $derived(objectif(vue.etat.tutoriel));
  const reste = $derived(visio.file.length - 1);
</script>

{#if !compact || replique || but}
  <section class="visio" class:compact class:appel={replique !== null} aria-label={t.titre}>
    {#if !compact}
      <header>
        <span class="lab">{t.titre}</span>
        <span class="etat" class:actif={replique !== null}>{replique ? t.en_ligne : t.veille}</span>
      </header>
    {/if}

    <div class="ecran">
      {#if replique}
        <div class="visage {replique.voix}">
          {#if replique.voix === 'ia'}
            <span class="coeur"><Icone trace={SIGNES.hexagone} taille={compact ? 22 : 44} /></span>
          {:else}
            <span class="logo">SE</span>
          {/if}
        </div>
        <p class="qui">
          <strong>{voix[replique.voix].nom}</strong>
          <span>{voix[replique.voix].role}</span>
        </p>
      {:else}
        <img src={IMAGES.base} alt="" />
        <p class="qui">
          <strong>{jeu.nom}</strong>
          <span>{t.plan}</span>
        </p>
      {/if}
    </div>

    {#if replique}
      <div class="parole" aria-live="polite">
        <p>{replique.texte}</p>
        <button class="btn sm" onclick={repliqueSuivante}>
          {reste > 0 ? t.suite : t.compris}
          {#if reste > 0}<span class="reste">{reste}</span>{/if}
        </button>
      </div>
    {:else if but}
      <div class="but">
        <p class="lab">{t.objectif}</p>
        <p class="texte">{but}</p>
        <button class="passer" disabled={jeu.occupe} onclick={() => void agir({ type: 'passer_tutoriel' }, t.passe)}>
          {t.passer}
        </button>
      </div>
    {/if}
  </section>
{/if}

<style>
  .visio {
    flex: none;
    display: flex;
    flex-direction: column;
    background: rgba(4, 10, 22, 0.82);
    border: 1px solid rgba(120, 190, 255, 0.16);
    backdrop-filter: blur(12px);
  }
  .visio.appel {
    border-color: rgba(67, 209, 255, 0.55);
    box-shadow: 0 0 22px rgba(67, 209, 255, 0.14);
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 8px 12px;
    border-bottom: 1px solid rgba(120, 190, 255, 0.12);
  }
  .etat {
    font: 700 9.5px var(--titre);
    letter-spacing: 2px;
    color: #6f88ad;
    text-transform: uppercase;
  }
  .etat.actif {
    color: #5fe0a0;
    animation: pouls 1.4s ease-in-out infinite;
  }
  @keyframes pouls {
    50% {
      opacity: 0.4;
    }
  }

  /* L'écran : plan de la base en veille, visage de celui qui appelle sinon. */
  .ecran {
    position: relative;
    height: 150px;
    display: grid;
    place-items: center;
    overflow: hidden;
    background:
      repeating-linear-gradient(0deg, rgba(120, 190, 255, 0.05) 0 1px, transparent 1px 4px),
      radial-gradient(circle at 50% 40%, rgba(67, 209, 255, 0.16), rgba(2, 6, 14, 0.9) 72%);
  }
  .ecran img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    filter: saturate(0.5) brightness(0.55);
  }
  .qui {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 8px;
    padding: 5px 10px;
    background: rgba(2, 6, 14, 0.82);
  }
  .qui strong {
    font: 700 12px var(--titre);
    letter-spacing: 2px;
    color: #e8f3ff;
    text-transform: uppercase;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .qui span {
    flex: none;
    font: 10px var(--mono);
    color: #8fb0d3;
  }
  .visage {
    display: grid;
    place-items: center;
    width: 84px;
    height: 84px;
    margin-bottom: 22px;
    border-radius: 50%;
  }
  .visage.ia {
    color: #43d1ff;
    border: 1px solid rgba(67, 209, 255, 0.6);
    box-shadow:
      0 0 0 8px rgba(67, 209, 255, 0.08),
      0 0 30px rgba(67, 209, 255, 0.35);
  }
  .coeur {
    display: grid;
    animation: souffle 2.6s ease-in-out infinite;
  }
  @keyframes souffle {
    50% {
      transform: scale(1.12);
      opacity: 0.7;
    }
  }
  .visage.sellr {
    border-radius: 0;
    background: #ffc414;
    color: #0b0b0b;
    box-shadow: 0 0 30px rgba(255, 196, 20, 0.35);
  }
  .logo {
    font: 800 34px var(--titre);
    letter-spacing: 1px;
  }

  .parole,
  .but {
    display: flex;
    flex-direction: column;
    gap: 9px;
    padding: 11px 12px 12px;
  }
  .parole p,
  .texte {
    color: #e8f3ff;
    font-size: 13.5px;
    line-height: 1.45;
  }
  .parole .btn {
    align-self: flex-end;
  }
  .reste {
    margin-left: 8px;
    font-family: var(--mono);
    opacity: 0.7;
  }
  .but .lab {
    color: #ffb547;
  }
  .passer {
    align-self: flex-start;
    padding: 0;
    border: 0;
    background: none;
    color: #6f88ad;
    font: 11px var(--corps);
    text-decoration: underline;
    text-underline-offset: 3px;
    cursor: pointer;
  }
  .passer:hover {
    color: #c9dbef;
  }

  /* Téléphone : une bande au-dessus de la barre du bas. */
  .compact {
    flex-direction: row;
    align-items: stretch;
    border-width: 1px 0 0;
    background: rgba(2, 6, 14, 0.96);
  }
  .compact .ecran {
    flex: none;
    width: 64px;
    height: auto;
    min-height: 64px;
  }
  .compact .qui {
    display: none;
  }
  .compact .visage {
    width: 44px;
    height: 44px;
    margin: 0;
  }
  .compact .logo {
    font-size: 18px;
  }
  .compact .parole,
  .compact .but {
    flex: 1;
    min-width: 0;
    gap: 6px;
    padding: 8px 10px;
  }
  .compact .parole p,
  .compact .texte {
    font-size: 13px;
  }
  .compact .passer {
    min-height: 28px;
  }
  @media (prefers-reduced-motion: reduce) {
    .coeur,
    .etat.actif {
      animation: none;
    }
  }
</style>
