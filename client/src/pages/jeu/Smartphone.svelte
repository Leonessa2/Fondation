<script lang="ts">
  // Le smartphone du colon (D743, D744, D746) : il s'ouvre sous son icône de la barre du haut, par-dessus
  // la page. Accueil (heure, morceau en cours, applis) et appli Playlist. Modèle : maquette v3.6
  // (`maquettes/principale/project/BarreBas.dc.html`), dans le style du jeu (tuiles à coin coupé, D746).
  // Seuls Journal (le Canal radio), Playlist et Tiki Bar s'ouvrent ; les autres applis sont « à venir ».
  // Provisoire (D745) : la Playlist n'a pas encore de morceaux, le lecteur est seulement visuel.
  import { cheminCompagnie } from '../../lib/ecrans';
  import { aller } from '../../lib/etat.svelte';
  import { ui } from '../../lib/interface.svelte';
  import { allerA, basculer, choisir, minutes, MORCEAUX, musique, precedent, reglerVolume, suivant } from '../../lib/musique.svelte';
  import { DES_EFFETS, effets, reglerEffets, sonner } from '../../lib/son.svelte';
  import textes from '../../textes/fr.json';
  import Reglages from './Reglages.svelte';

  let { jour, fermer }: { jour: number; fermer: () => void } = $props();

  // D1584 : l'heure du joueur, la vraie : celle du jeu courait treize fois plus vite que toutes les durées écrites.
  let maintenant = $state(new Date());
  $effect(() => {
    const minuteur = setInterval(() => (maintenant = new Date()), 5000);
    return () => clearInterval(minuteur);
  });
  const heure = $derived(maintenant.toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' }));

  const t = textes.jeu.smartphone;
  type Appli = 'bloc_note' | 'messages' | 'journal' | 'calculs' | 'playlist' | 'ag' | 'tiki_bar' | 'reglages';
  // Couleur et pictogramme de chaque appli (maquette V5).
  const APPLIS: { id: Appli; couleur: string; trace: string; prete: boolean }[] = [
    { id: 'bloc_note', couleur: '#2b6fd6', trace: 'M5 4h10l4 4v12H5zM8 12h8M8 16h5', prete: true },
    { id: 'messages', couleur: '#3fbf6f', trace: 'M3 6h18v12H3zM3 6l9 7 9-7', prete: false },
    { id: 'journal', couleur: '#5c6b80', trace: 'M3 12a9 9 0 103-6.7M3 4v4h4M12 8v4l3 2', prete: true },
    { id: 'calculs', couleur: '#e08a2e', trace: 'M6 3h12v18H6zM9 7h6M9 12h1M14 12h1M9 16h1M14 16h1', prete: false },
    { id: 'playlist', couleur: '#8a4fe0', trace: 'M4 9h16v11H4zM8 9l9-5M8 15a2 2 0 104 0 2 2 0 00-4 0M15 13h2M15 16h2', prete: true },
    { id: 'ag', couleur: '#f0b429', trace: 'M12 3l2.6 5.6 6 .7-4.5 4.1 1.2 6L12 16.5 6.7 19.4l1.2-6L3.4 9.3l6-.7z', prete: false },
    { id: 'tiki_bar', couleur: '#d6455c', trace: 'M8 3h8l-4 8zM12 11v9M8 21h8', prete: true },
    { id: 'reglages', couleur: '#7d8794', trace: 'M12 15a3 3 0 100-6 3 3 0 000 6zM4 12h2M18 12h2M12 4v2M12 18v2M6.3 6.3l1.4 1.4M16.3 16.3l1.4 1.4M6.3 17.7l1.4-1.4M16.3 7.7l1.4-1.4', prete: true },
  ];
  const aides: Partial<Record<Appli, string>> = t.aides;

  // D1432 : seules les applis qui s'ouvrent sont montrées ; Réglages et Bloc-note en font partie.
  let ecran = $state<'accueil' | 'playlist' | 'reglages' | 'bloc_note'>('accueil');
  const CLE_NOTES = 'fondation.bloc-note';
  let notes = $state(lireNotes());
  function lireNotes(): string {
    try {
      return localStorage.getItem(CLE_NOTES) ?? '';
    } catch {
      return '';
    }
  }
  function garderNotes() {
    try {
      localStorage.setItem(CLE_NOTES, notes);
    } catch {
      // Stockage refusé : les notes restent le temps de la visite.
    }
  }
  const morceau = $derived(MORCEAUX[musique.index]);

  function ouvrir(id: Appli) {
    if (id === 'playlist' || id === 'reglages' || id === 'bloc_note') {
      ecran = id;
    } else if (id === 'journal') {
      // Le journal de la base vit dans le Canal radio (D610).
      ui.radio = true;
      fermer();
    } else if (id === 'tiki_bar') {
      fermer();
      aller(cheminCompagnie('tiki_bar', 'port_selene'));
    }
  }
</script>

{#snippet trace(d: string, taille: number, couleur = 'currentColor', epaisseur = 1.7)}
  <svg viewBox="0 0 24 24" width={taille} height={taille} fill="none" stroke={couleur} stroke-width={epaisseur} stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d={d} /></svg>
{/snippet}
{#snippet lirePause(taille: number)}
  <svg viewBox="0 0 24 24" width={taille} height={taille} fill="currentColor" aria-hidden="true">
    <path d={musique.lecture ? 'M6 4h4v16H6zM14 4h4v16h-4z' : 'M7 4v16l13-8z'} />
  </svg>
{/snippet}

<div class="tel" role="dialog" aria-label={t.nom}>
  <div class="statut"><span>J{jour}</span><span>{heure}</span></div>

  {#if ecran === 'accueil'}
    <div class="accueil">
      <span class="grande-heure">{heure}</span>
      <span class="date">J{jour}</span>
      <div class="lecteur">
        <button class="ouvre" aria-label={t.ouvrir_playlist} onclick={() => (ecran = 'playlist')}>
          <img alt="" src={morceau.pochette} />
          <span class="deux"><b>{morceau.titre}</b><small>{morceau.artiste}</small></span>
        </button>
        <button class="lire" aria-label={musique.lecture ? t.pause : t.lire} onclick={basculer}>{@render lirePause(16)}</button>
      </div>
      <ul class="applis" aria-label={t.applis}>
        {#each APPLIS.filter((x) => x.prete) as a (a.id)}
          <li>
            <button
              class="appli"
              class:fermee={!a.prete}
              style:--c={a.couleur}
              disabled={!a.prete}
              title={a.prete ? (aides[a.id] ?? t.apps[a.id]) : `${t.apps[a.id]} · ${t.a_venir}`}
              onclick={() => ouvrir(a.id)}
            >
              <span class="tuile">{@render trace(a.trace, 24, a.couleur)}</span>
              <span class="nom">{t.apps[a.id]}</span>
              <!-- Maquette V5 (tel_accueil) : pas de mention sous l’icône ; « à venir » reste dans le titre. -->
            </button>
          </li>
        {/each}
      </ul>
    </div>
  {:else if ecran !== 'playlist'}
    <div class="playlist">
      <div class="tete">
        <button class="retour" aria-label={t.retour} title={t.retour} onclick={() => (ecran = 'accueil')}>‹</button>
        <h2>{t.apps[ecran]}</h2>
      </div>
      {#if ecran === 'reglages'}<div class="defile"><Reglages /></div>{:else}<textarea class="notes" aria-label={t.apps.bloc_note} bind:value={notes} oninput={garderNotes}></textarea>{/if}
    </div>
  {:else}
    <div class="playlist">
      <div class="tete">
        <button class="retour" aria-label={t.retour} title={t.retour} onclick={() => (ecran = 'accueil')}>‹</button>
        <h2>{t.apps.playlist}</h2>
      </div>
      <div class="pochette">
        <img alt="" src={morceau.pochette} />
        <span class="eq" class:joue={musique.lecture} aria-hidden="true"><i></i><i></i><i></i></span>
      </div>
      <div class="titre"><b>{morceau.titre}</b><span>{morceau.artiste}</span></div>
      <label class="avancee">
        <span>{minutes(musique.position)}</span>
        <input
          type="range"
          min="0"
          max={morceau.duree}
          step="1"
          value={musique.position}
          oninput={(e) => allerA(Number(e.currentTarget.value))}
          aria-label={t.progression}
          aria-valuetext="{minutes(musique.position)} / {minutes(morceau.duree)}"
          style:--part="{(musique.position / morceau.duree) * 100}%"
        />
        <span>{minutes(morceau.duree)}</span>
      </label>
      <div class="commandes">
        <button aria-label={t.precedent} title={t.precedent} onclick={precedent}>
          <svg viewBox="0 0 24 24" width="18" height="18" fill="currentColor" aria-hidden="true"><path d="M6 5h2v14H6zM20 5v14L9 12z" /></svg>
        </button>
        <button class="lire grand" aria-label={musique.lecture ? t.pause : t.lire} onclick={basculer}>{@render lirePause(18)}</button>
        <button aria-label={t.suivant} title={t.suivant} onclick={suivant}>
          <svg viewBox="0 0 24 24" width="18" height="18" fill="currentColor" aria-hidden="true"><path d="M16 5h2v14h-2zM4 5v14l11-7z" /></svg>
        </button>
      </div>
      <label class="volume">
        {@render trace('M4 9h4l5-4v14l-5-4H4zM16 9a4 4 0 010 6', 14, 'currentColor', 2)}
        <input type="range" min="0" max="1" step="0.05" value={musique.volume} oninput={(e) => reglerVolume(Number(e.currentTarget.value))} aria-label={t.volume} style:--part="{musique.volume * 100}%" />
      </label>
      {#if DES_EFFETS}
        <label class="volume effets">
          <span>{t.effets}</span>
          <input type="range" min="0" max="1" step="0.05" value={effets.volume} oninput={(e) => reglerEffets(Number(e.currentTarget.value))} onchange={() => sonner('succes')} aria-label={t.effets} style:--part="{effets.volume * 100}%" />
        </label>
      {/if}
      <ul class="pistes" aria-label={t.morceaux}>
        {#each MORCEAUX as m, i (m.titre)}
          <li>
            <button class:en-cours={i === musique.index} aria-current={i === musique.index} onclick={() => choisir(i)}>
              <img alt="" src={m.pochette} />
              <span>{m.titre}</span>
              <small>{minutes(m.duree)}</small>
            </button>
          </li>
        {/each}
      </ul>
    </div>
  {/if}

  <div class="bas">
    <button class="ranger" onclick={fermer}>{@render trace('M6 15l6-6 6 6', 14, 'currentColor', 2)}{t.ranger}</button>
  </div>
</div>

<style>
  .tel {
    position: absolute;
    top: calc(100% + 14px);
    right: -12px;
    z-index: 4;
    width: 300px;
    height: 600px;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    background: #02060e;
    border: 6px solid #121a28;
    border-radius: 22px;
    box-shadow:
      0 24px 60px rgba(0, 0, 0, 0.7),
      0 0 0 1px rgba(120, 190, 255, 0.22);
    color: #e8f3ff;
    font: 400 13px/1.35 var(--corps);
    text-align: left;
  }
  button {
    font-family: inherit;
    cursor: pointer;
  }
  .statut {
    display: flex;
    justify-content: space-between;
    padding: 12px 22px 6px;
    font: 12px var(--mono);
    color: #8fb0d3;
  }

  .notes {
    flex: 1;
    min-height: 0;
    padding: 10px;
    border: 1px solid rgba(120, 190, 255, 0.2);
    background: rgba(2, 6, 14, 0.6);
    color: #e8f3ff;
    font: 14px/1.5 var(--corps);
    resize: none;
  }
  /* --- Accueil -------------------------------------------------------------------------------- */
  .accueil {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: 14px;
    padding: 10px 18px 14px;
    background: #050c18;
  }
  .grande-heure {
    margin-top: 10px;
    text-align: center;
    font: 700 40px/1 var(--titre);
    letter-spacing: 0.02em;
  }
  .date {
    margin-top: -8px;
    text-align: center;
    font: 12px var(--mono);
    color: #8fb0d3;
  }
  .lecteur {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px;
    background: rgba(255, 255, 255, 0.06);
    border: 1px solid rgba(255, 255, 255, 0.08);
    clip-path: polygon(0 0, calc(100% - 10px) 0, 100% 10px, 100% 100%, 0 100%);
  }
  .ouvre {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0;
    border: 0;
    background: transparent;
    color: inherit;
    text-align: left;
  }
  .ouvre img {
    flex: none;
    width: 38px;
    height: 38px;
    object-fit: cover;
    border-radius: 4px;
  }
  .deux {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    line-height: 1.25;
  }
  .deux b,
  .deux small {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .deux b {
    font-weight: 600;
    font-size: 13px;
  }
  .deux small {
    font-size: 11px;
    color: #c3b8e0;
  }
  .lire {
    flex: none;
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    padding: 0;
    border: 0;
    border-radius: 2px;
    background: #43d1ff;
    color: #03101c;
  }
  .lire:hover {
    background: #7fe2ff;
  }
  .applis {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 14px 6px;
    margin: 4px 0 0;
    padding: 0;
    list-style: none;
  }
  .appli {
    width: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    padding: 0;
    border: 0;
    background: transparent;
    color: #e8f3ff;
    font-size: 12px;
    line-height: 1.1;
  }
  .tuile {
    display: grid;
    place-items: center;
    width: 54px;
    height: 54px;
    background: color-mix(in srgb, var(--c) 16%, #07111f);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--c) 60%, transparent);
    clip-path: polygon(0 0, calc(100% - 10px) 0, 100% 10px, 100% 100%, 10px 100%, 0 calc(100% - 10px));
    transition: background 0.15s;
  }
  .appli:not(:disabled):hover .tuile {
    background: color-mix(in srgb, var(--c) 32%, #07111f);
  }
  .appli:focus-visible {
    outline: none;
  }
  .appli:focus-visible .tuile {
    box-shadow: inset 0 0 0 2px #43d1ff;
  }
  .appli.fermee {
    cursor: default;
    color: #8fb0d3;
  }

  /* --- Playlist ------------------------------------------------------------------------------- */
  .playlist {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 8px 14px 6px;
    background: #0a0a1c;
  }
  /* D1714 : les Réglages dépassent l'écran quand on supprime son compte. */
  .defile {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
  }
  .tete {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .tete h2 {
    margin: 0;
    font: 700 20px var(--titre);
    letter-spacing: 0.04em;
    text-transform: none;
    color: #e8f3ff;
  }
  .retour {
    width: 34px;
    height: 34px;
    padding: 0;
    border: 1px solid rgba(120, 190, 255, 0.14);
    background: transparent;
    color: #43d1ff;
    font-size: 18px;
  }
  .retour:hover {
    background: rgba(67, 209, 255, 0.12);
  }
  .pochette {
    position: relative;
    flex: none;
    align-self: center;
    width: 164px;
    height: 164px;
    box-shadow: 0 14px 30px rgba(0, 0, 0, 0.6);
  }
  .pochette img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .eq {
    position: absolute;
    right: 8px;
    bottom: 8px;
    display: flex;
    align-items: flex-end;
    gap: 2px;
    height: 16px;
  }
  .eq i {
    width: 3px;
    height: 4px;
    background: #43d1ff;
  }
  .eq.joue i {
    animation: eq 0.9s ease-in-out infinite alternate;
  }
  .eq.joue i:nth-child(1) {
    height: 16px;
  }
  .eq.joue i:nth-child(2) {
    height: 9px;
    animation-delay: -0.3s;
  }
  .eq.joue i:nth-child(3) {
    height: 12px;
    animation-delay: -0.6s;
  }
  @keyframes eq {
    to {
      transform: scaleY(0.35);
    }
  }
  .eq i {
    transform-origin: bottom;
  }
  @media (prefers-reduced-motion: reduce) {
    .eq.joue i {
      animation: none;
    }
  }
  .titre {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    line-height: 1.25;
  }
  .titre b {
    font-weight: 600;
    font-size: 15px;
  }
  .titre span {
    font-size: 12px;
    color: #c3b8e0;
  }
  .avancee,
  .volume {
    display: flex;
    align-items: center;
    gap: 8px;
    font: 11px var(--mono);
    color: #8fb0d3;
  }
  .avancee {
    gap: 6px;
  }
  input[type='range'] {
    flex: 1;
    min-width: 0;
    height: 14px;
    margin: 0;
    background: transparent;
    appearance: none;
    cursor: pointer;
  }
  input[type='range']::-webkit-slider-runnable-track {
    height: 3px;
    background: linear-gradient(90deg, #43d1ff var(--part), rgba(255, 255, 255, 0.15) var(--part));
  }
  input[type='range']::-moz-range-track {
    height: 3px;
    background: linear-gradient(90deg, #43d1ff var(--part), rgba(255, 255, 255, 0.15) var(--part));
  }
  input[type='range']::-webkit-slider-thumb {
    width: 9px;
    height: 9px;
    margin-top: -3px;
    border: 0;
    background: #43d1ff;
    appearance: none;
    opacity: 0;
  }
  input[type='range']::-moz-range-thumb {
    width: 9px;
    height: 9px;
    border: 0;
    border-radius: 0;
    background: #43d1ff;
    opacity: 0;
  }
  input[type='range']:hover::-webkit-slider-thumb,
  input[type='range']:focus-visible::-webkit-slider-thumb {
    opacity: 1;
  }
  input[type='range']:hover::-moz-range-thumb,
  input[type='range']:focus-visible::-moz-range-thumb {
    opacity: 1;
  }
  input[type='range']:focus-visible {
    outline: 1px solid rgba(67, 209, 255, 0.5);
    outline-offset: 2px;
  }
  .commandes {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 18px;
  }
  .commandes button {
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    padding: 0;
    border: 0;
    background: transparent;
    color: #e8f3ff;
  }
  .commandes button:hover {
    color: #43d1ff;
  }
  .commandes .lire.grand {
    width: 50px;
    height: 50px;
    border-radius: 4px;
    background: #43d1ff;
    color: #03101c;
  }
  .commandes .lire.grand:hover {
    background: #7fe2ff;
    color: #03101c;
  }
  .pistes {
    min-height: 0;
    margin: 0;
    padding: 4px 0 0;
    list-style: none;
    border-top: 1px solid rgba(255, 255, 255, 0.08);
    overflow-y: auto;
    scrollbar-width: thin;
  }
  .pistes button {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 8px;
    border: 0;
    background: transparent;
    color: #e8f3ff;
    font-size: 12px;
    text-align: left;
  }
  .pistes button:hover {
    background: rgba(120, 190, 255, 0.08);
  }
  .pistes button.en-cours {
    background: rgba(67, 209, 255, 0.12);
    color: #43d1ff;
  }
  .pistes img {
    flex: none;
    width: 28px;
    height: 28px;
    object-fit: cover;
  }
  .pistes span {
    flex: 1;
    min-width: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .pistes small {
    font: 11px var(--mono);
    color: #9fb6d4;
  }

  /* --- Bas ------------------------------------------------------------------------------------ */
  .bas {
    flex: none;
    padding: 8px 14px 12px;
  }
  .ranger {
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    padding: 8px;
    border: 1px solid rgba(120, 190, 255, 0.28);
    background: transparent;
    color: #d6e6f7;
    font: 600 12px/1 var(--corps);
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }
  .ranger:hover {
    border-color: #43d1ff;
    color: #fff;
  }
</style>
