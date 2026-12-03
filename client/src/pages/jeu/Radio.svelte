<script lang="ts">
  // Le Canal Radio (maquette CanalRadio) : pour l'instant le journal de ce que fait la base
  // pendant la session. Le tchat entre colons arrivera plus tard.
  import { jeu } from '../../lib/base.svelte';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { ui } from '../../lib/interface.svelte';
  import textes from '../../textes/fr.json';

  const t = textes.jeu.radio;
  const heure = new Intl.DateTimeFormat('fr-FR', { hour: '2-digit', minute: '2-digit' });

  // Ce qui est affiché est lu.
  $effect(() => {
    if (ui.radio && jeu.non_lus > 0) jeu.non_lus = 0;
  });
</script>

{#if ui.radio}
  {#if ui.etroit}
    <button class="fond" aria-label={t.fermer} onclick={() => (ui.radio = false)}></button>
  {/if}
  <section class="radio" class:tiroir={ui.etroit} aria-label={t.titre}>
    <header>
      <h2>{t.titre}</h2>
      <span class="direct"><span class="point"></span>{t.direct}</span>
      <button class="replier" aria-label={t.fermer} onclick={() => (ui.radio = false)}>
        <Icone trace={ui.etroit ? SIGNES.croix : SIGNES.gauche} taille={18} />
      </button>
    </header>
    <p class="frequence">{t.frequence}</p>

    <ol class="messages">
      {#each jeu.journal as message (message.instant + message.texte)}
        <li class:erreur={message.genre === 'erreur'}>
          <span class="quand">{heure.format(new Date(message.instant * 1000))}</span>
          {message.texte}
        </li>
      {:else}
        <li class="silence">{t.vide}</li>
      {/each}
    </ol>

    <label class="parler">
      <span class="lab">{t.parler_aide}</span>
      <input type="text" placeholder={t.parler} disabled />
    </label>
  </section>
{:else if !ui.etroit}
  <button class="languette" aria-label={t.ouvrir} onclick={() => (ui.radio = true)}>
    <Icone trace={SIGNES.radio} taille={18} />
    {#if jeu.non_lus > 0}<span class="badge">{jeu.non_lus > 9 ? '9+' : jeu.non_lus}</span>{/if}
    <span class="vertical">{t.titre}</span>
  </button>
{/if}

<style>
  .radio {
    position: relative;
    z-index: 5;
    flex: none;
    width: 300px;
    display: flex;
    flex-direction: column;
    min-height: 0;
    background: rgba(2, 6, 14, 0.72);
    backdrop-filter: blur(14px);
    border-right: 1px solid rgba(120, 190, 255, 0.12);
  }
  .radio.tiroir {
    position: absolute;
    left: 0;
    top: 0;
    bottom: 0;
    z-index: 50;
    width: min(320px, 88vw);
    background: rgba(2, 6, 14, 0.97);
    box-shadow: 12px 0 40px rgba(0, 0, 0, 0.7);
  }
  .fond {
    position: absolute;
    inset: 0;
    z-index: 49;
    border: 0;
    background: rgba(0, 0, 0, 0.55);
  }
  header {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 12px 8px 4px 14px;
  }
  h2 {
    font-size: 15px;
    letter-spacing: 4px;
  }
  .direct {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    font: 700 10px var(--titre);
    letter-spacing: 2px;
    color: #5fe0a0;
  }
  .point {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: #5fe0a0;
    animation: pouls 1.6s ease-in-out infinite;
  }
  @keyframes pouls {
    50% {
      opacity: 0.3;
    }
  }
  .replier {
    display: grid;
    place-items: center;
    width: 40px;
    height: 40px;
    margin-left: auto;
    border: 0;
    background: transparent;
    color: #8fb0d3;
    cursor: pointer;
  }
  .replier:hover {
    color: #43d1ff;
  }
  .frequence {
    padding: 0 14px 10px;
    border-bottom: 1px solid rgba(120, 190, 255, 0.1);
    font: 11px var(--mono);
    color: #6f88ad;
  }
  .messages {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 12px 12px 12px 14px;
  }
  .messages li {
    padding: 3px 0 3px 9px;
    border-left: 2px solid #5fe0a0;
    font: 12px/1.5 var(--mono);
    color: #c9dbef;
    overflow-wrap: anywhere;
  }
  .messages li.erreur {
    border-left-color: #ffb547;
    color: #ffcf7a;
  }
  .messages li.silence {
    border-left-color: rgba(120, 190, 255, 0.25);
    color: #6f88ad;
  }
  .quand {
    margin-right: 6px;
    color: #6f88ad;
  }
  .parler {
    display: flex;
    flex-direction: column;
    gap: 5px;
    padding: 10px 14px 14px;
    border-top: 1px solid rgba(120, 190, 255, 0.1);
  }
  .parler input {
    height: 36px;
    padding: 0 10px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(0, 0, 0, 0.4);
    color: #8fb0d3;
    font: 12px var(--mono);
  }

  /* Replié : une languette sur le bord gauche. */
  .languette {
    position: relative;
    z-index: 5;
    flex: none;
    width: 36px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
    padding: 14px 0;
    border: 0;
    border-right: 1px solid rgba(120, 190, 255, 0.12);
    background: rgba(2, 6, 14, 0.72);
    backdrop-filter: blur(14px);
    color: #9fdcff;
    cursor: pointer;
  }
  .languette:hover {
    background: rgba(67, 209, 255, 0.1);
  }
  .vertical {
    writing-mode: vertical-rl;
    transform: rotate(180deg);
    font: 700 11px var(--titre);
    letter-spacing: 4px;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  .badge {
    min-width: 18px;
    height: 18px;
    padding: 0 4px;
    border-radius: 9px;
    background: #ffb547;
    color: #03101c;
    font: 11px/18px var(--mono);
    text-align: center;
  }
</style>
