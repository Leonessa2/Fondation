<script lang="ts">
  // D1549 : une épreuve de ligue ouverte, en plein écran : à gauche le jeu de la ligue, à droite les trois étoiles et ce que
  // vaut la réponse en cours. « Présenter » passe par le serveur, qui la juge de la même façon ; un colon d'une autre ligue
  // essaie sans présenter.
  import { agirPour, jeu } from '../../lib/base.svelte';
  import { COULEURS, maSemaine, mots, NOMS, titre } from '../../lib/epreuves-ligue';
  import { nombre, remplir } from '../../lib/format';
  import { ui } from '../../lib/interface.svelte';
  import type { Moteur } from '../../lib/moteur';
  import { monnaie } from '../../lib/monnaie.svelte';
  import textes from '../../textes/fr.json';
  import type { EpreuveSemaine } from '../../types/EpreuveSemaine';
  import type { Jugement } from '../../types/Jugement';
  import type { Reponse } from '../../types/Reponse';
  import type { VueBase } from '../../types/VueBase';
  import EpreuveAssaut from './EpreuveAssaut.svelte';
  import EpreuveCouverture from './EpreuveCouverture.svelte';
  import EpreuveRoute from './EpreuveRoute.svelte';
  import EtoilesLigue from './EtoilesLigue.svelte';

  let { vue, epreuve, moteur, instant, depart, relire, fermer }: { vue: VueBase; epreuve: EpreuveSemaine; moteur: Moteur; instant: number; depart: Reponse | null; relire: () => Promise<unknown>; fermer: () => void } = $props();

  const t = textes.jeu.epreuves_ligue;
  const sienne = $derived(vue.etat.ligue === epreuve.ligue);
  const juger = (r: Reponse): Jugement | null => moteur.jugerEpreuve(epreuve.ligue, instant, r);

  let reponse = $state.raw<Reponse | null>(null);
  let jugement = $state.raw<Jugement | null>(null);
  let dit = $state('');
  let gain = $state(0);
  let retenue = $state(false);
  let jeuOuvert = $state<{ effacer: () => void } | null>(null);
  const rendre = (r: Reponse | null, j: Jugement | null): void => {
    reponse = r;
    jugement = j;
    dit = '';
    retenue = false;
  };
  async function presenter(): Promise<void> {
    if (!reponse || !jugement?.reussie) return;
    const etoiles = jugement.etoiles.filter(Boolean).length;
    const avant = vue.etat.semaine_ligue?.semaine === epreuve.semaine ? vue.etat.semaine_ligue.payees : 0;
    const r = await agirPour({ type: 'presenter_epreuve_ligue', reponse });
    if (!r.ok) {
      dit = r.texte;
      return;
    }
    const ici = jeu.vue ? maSemaine(jeu.vue, epreuve) : null;
    gain = Math.max(0, (ici?.payees ?? avant) - avant) * jeu.catalogue!.epreuves_ligue.etoile_tx;
    dit = remplir(t.retenue, { n: etoiles });
    retenue = true;
    void relire();
  }
  function touche(e: KeyboardEvent): void {
    if (e.key === 'Escape') fermer();
  }
  /** Posé sous <body>, hors des cadres flous de la page (comme MontageEpreuve). */
  function portail(n: HTMLElement) {
    document.body.appendChild(n);
    return { destroy: () => n.remove() };
  }
</script>

<svelte:window onkeydown={touche} />

<div class="ouverte fd" class:etroit={ui.etroit} use:portail role="dialog" aria-modal="true" aria-label={titre(epreuve)} style:--c={COULEURS[epreuve.ligue]}>
  <header>
    <div>
      <p>{NOMS[epreuve.ligue].nom}</p>
      <h2>{titre(epreuve)}</h2>
    </div>
    <button class="btn ghost" onclick={fermer}>{t.fermer} <kbd>[Échap]</kbd></button>
  </header>
  <div class="corps">
    <main>
      {#if epreuve.enonce.genre === 'assaut'}
        <EpreuveAssaut bind:this={jeuOuvert} {vue} enonce={epreuve.enonce} {depart} {juger} {rendre} />
      {:else if epreuve.enonce.genre === 'couverture'}
        <EpreuveCouverture bind:this={jeuOuvert} enonce={epreuve.enonce} {depart} {juger} {rendre} />
      {:else if epreuve.enonce.genre === 'tournee' || epreuve.enonce.genre === 'convoi'}
        <EpreuveRoute bind:this={jeuOuvert} enonce={epreuve.enonce} {depart} {juger} {rendre} />
      {/if}
    </main>
    <aside>
      <p class="quoi">{mots(epreuve.ligue).quoi}</p>
      <EtoilesLigue {epreuve} gagnees={jugement?.reussie ? jugement.etoiles : [false, false, false]} valeurs={jugement?.valeurs ?? null} />
      <div class="gestes">
        {#if sienne}
          <button class="btn plein bloc" disabled={!jugement?.reussie || retenue || jeu.occupe} onclick={presenter}>{jugement && !jugement.reussie ? t.pas_encore : t.presenter}</button>
        {:else}
          <p class="essai">{remplir(t.essai, { ligue: NOMS[epreuve.ligue].nom })}</p>
        {/if}
        <button class="btn ghost bloc" onclick={() => jeuOuvert?.effacer()}>{t.effacer}</button>
        {#if dit}<p class="dit" class:bon={retenue} aria-live="polite">{dit}{#if retenue && gain > 0}{' '}<b>+ {nombre(gain)} {monnaie.sigle}</b>{/if}</p>{/if}
      </div>
    </aside>
  </div>
</div>

<style>
  .ouverte {
    position: fixed;
    inset: 0;
    z-index: 900;
    display: flex;
    flex-direction: column;
    background: radial-gradient(circle at 20% -10%, color-mix(in srgb, var(--c) 14%, transparent), transparent 45%), #050b17;
    color: #e8f3ff;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: calc(12px + env(safe-area-inset-top, 0px)) 24px 12px;
    border-bottom: 1px solid color-mix(in srgb, var(--c) 40%, transparent);
  }
  header p {
    margin: 0;
    font-size: 14px;
    color: var(--c);
  }
  h2 {
    margin: 0;
    font: 700 28px/1.1 var(--titre);
    color: #fff;
  }
  kbd {
    font: 500 12px var(--mono);
    letter-spacing: 0;
    text-transform: none;
  }
  .corps {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 320px;
    flex: 1;
    min-height: 0;
  }
  main {
    min-width: 0;
    padding: 22px 24px 28px;
    overflow-y: auto;
  }
  aside {
    display: flex;
    flex-direction: column;
    gap: 20px;
    padding: 22px 24px;
    overflow-y: auto;
    border-left: 1px solid rgba(120, 190, 255, 0.14);
    background: rgba(8, 16, 32, 0.6);
  }
  .quoi {
    margin: 0;
    font-size: 15px;
    line-height: 1.5;
    color: #c9dbef;
  }
  .gestes {
    display: flex;
    flex-direction: column;
    gap: 10px;
    margin-top: auto;
  }
  .gestes .btn {
    min-height: 46px;
  }
  .essai,
  .dit {
    margin: 0;
    font-size: 14px;
    line-height: 1.45;
    color: #ffe0b0;
  }
  .bon {
    color: #7fe0a8;
  }
  .dit b {
    color: #ffd97a;
  }
  @media (max-width: 900px) {
    header {
      padding: calc(8px + env(safe-area-inset-top, 0px)) 14px 8px;
    }
    h2 {
      font-size: 22px;
    }
    header .btn {
      min-height: 44px;
    }
    kbd {
      display: none;
    }
    .corps {
      display: block;
      overflow-y: auto;
    }
    main {
      padding: 16px 12px;
      overflow: visible;
    }
    aside {
      padding: 18px 14px calc(22px + env(safe-area-inset-bottom, 0px));
      border-top: 1px solid rgba(120, 190, 255, 0.18);
      border-left: 0;
      overflow: visible;
    }
  }
</style>
