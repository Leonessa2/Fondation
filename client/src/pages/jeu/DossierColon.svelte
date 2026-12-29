<script lang="ts">
  // D1444 : le dossier public d'un autre colon : nom, grade, ligue, faits d'armes et, depuis D1740, ses
  // six derniers badges. Rien d'autre ne sort du serveur.
  import { api, ErreurApi } from '../../lib/api';
  import { avatarDe } from '../../lib/avatar';
  import { texteBadge } from '../../lib/badges';
  import { nombre } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import ImageBadge from '../../lib/ImageBadge.svelte';
  import { SIGNES } from '../../lib/icones';
  import { ui } from '../../lib/interface.svelte';
  import { jeu } from '../../lib/base.svelte';
  import { session } from '../../lib/etat.svelte';
  import { TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { DossierPublic } from '../../types/DossierPublic';

  let { pseudo }: { pseudo: string } = $props();

  const t = textes.jeu.dossier;
  let dossier = $state<DossierPublic | null>(null);
  let erreur = $state<'' | 'panne' | 'absent'>('');
  let essai = $state(0);
  $effect(() => {
    void essai;
    let fini = false;
    dossier = null;
    erreur = '';
    api.colon(pseudo).then(
      (d) => {
        if (!fini) dossier = d;
      },
      (e) => {
        if (!fini) erreur = e instanceof ErreurApi && e.code === 'introuvable' ? 'absent' : 'panne';
      },
    );
    return () => (fini = true);
  });
  const faits = $derived(
    dossier
      ? [
          { nom: t.compteurs.raids, n: dossier.faits.raids },
          { nom: t.compteurs.victoires, n: dossier.faits.victoires },
          { nom: t.compteurs.interceptions, n: dossier.faits.interceptions },
          { nom: t.compteurs.vagues, n: dossier.faits.vagues },
        ]
      : [],
  );
  const fermer = () => (ui.colon = null);
  /** D2051 : écrire à ce colon : la radio s'ouvre sur sa conversation. */
  const peutEcrire = $derived((jeu.vue?.etat.tutoriel ?? 0) >= TUTO.LIBRE && pseudo.toLowerCase() !== session.moi?.pseudo.toLowerCase());
  function ecrire() {
    ui.ecrire = dossier?.pseudo ?? pseudo;
    ui.radio = true;
    fermer();
  }
  let croix = $state<HTMLButtonElement | null>(null);
  $effect(() => {
    const avant = document.activeElement;
    croix?.focus();
    return () => {
      if (avant instanceof HTMLElement) avant.focus();
    };
  });
  function touche(e: KeyboardEvent) {
    if (e.key !== 'Escape') return;
    e.preventDefault();
    e.stopPropagation();
    fermer();
  }
</script>

<svelte:window onkeydowncapture={touche} />
<div class="voile" role="presentation" onclick={fermer}></div>
<div class="fenetre" role="dialog" aria-modal="true" aria-label={`${t.titre} · ${pseudo}`}>
  <div class="tete">
    <span class="portrait"><img src={avatarDe(pseudo)} alt="" /></span>
    <div class="nom">
      <h2>{dossier?.pseudo ?? pseudo}</h2>
      {#if dossier}
        <p>{dossier.grade === 'major' ? t.major : t.recrue} · {dossier.ligue ? textes.jeu.ligues.liste[dossier.ligue].nom : t.sans_ligue}</p>
      {/if}
    </div>
    <button class="fermer" bind:this={croix} aria-label={textes.jeu.front.fermer} onclick={fermer}><Icone trace={SIGNES.croix} taille={18} /></button>
  </div>
  {#if erreur}
    <p class="note" role="alert">{erreur === 'absent' ? t.colon_absent : t.colon_panne}</p>
    {#if erreur === 'panne'}<button class="btn" onclick={() => (essai += 1)}>{textes.jeu.reessayer}</button>{/if}
  {:else if !dossier}
    <p class="note" role="status">{textes.jeu.reseau.charge}</p>
  {:else}
    <h3>{t.armes}</h3>
    <dl>
      {#each faits as f (f.nom)}<div><dt>{f.nom}</dt><dd>{nombre(f.n)}</dd></div>{/each}
    </dl>
    {#if peutEcrire}<button class="btn" onclick={ecrire}>{t.ecrire}</button>{/if}
    {#if dossier.badges.length > 0}
      <h3>{t.badges} · {dossier.badges_total}</h3>
      <ul>
        {#each dossier.badges as b, i (i)}<li><ImageBadge id={b.id} niveau={b.niveau} />{texteBadge(b.id).nom}</li>{/each}
      </ul>
    {/if}
  {/if}
</div>

<style>
  .voile {
    position: fixed;
    inset: 0;
    z-index: 60;
    background: rgba(2, 6, 14, 0.66);
  }
  .fenetre {
    position: fixed;
    z-index: 61;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    width: min(440px, calc(100vw - 24px));
    max-height: calc(100dvh - 24px);
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 14px;
    padding: 18px;
    background: rgba(6, 14, 28, 0.98);
    border: 1px solid rgba(120, 190, 255, 0.35);
  }
  .tete {
    display: flex;
    align-items: center;
    gap: 14px;
  }
  .portrait {
    flex: none;
    width: 64px;
    height: 64px;
    overflow: hidden;
    border: 1px solid rgba(120, 190, 255, 0.35);
  }
  .portrait img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .nom {
    flex: 1;
    min-width: 0;
  }
  h2 {
    margin: 0;
    font: 700 24px/1.1 var(--titre);
    letter-spacing: 0.06em;
    overflow-wrap: anywhere;
  }
  .nom p {
    margin: 4px 0 0;
    font-size: 14px;
    color: #9fdcff;
  }
  .fermer {
    align-self: flex-start;
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    margin: -10px -10px 0 0;
    border: 0;
    background: none;
    color: #8fb0d3;
    cursor: pointer;
  }
  h3 {
    margin: 0;
    font: 700 13px var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  dl {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
    margin: 0;
  }
  dl div {
    display: flex;
    flex-direction: column-reverse;
    gap: 2px;
    padding: 10px 12px;
    border: 1px solid rgba(120, 190, 255, 0.18);
  }
  dt {
    font-size: 13px;
    color: #a9bcd3;
  }
  dd {
    margin: 0;
    font: 22px var(--mono);
    color: #e8f3ff;
  }
  ul {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 10px 8px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: grid;
    justify-items: center;
    align-content: start;
    gap: 4px;
    min-width: 0;
    font-size: 13px;
    line-height: 1.2;
    text-align: center;
    color: #c9dbef;
    overflow-wrap: anywhere;
  }
  .note {
    margin: 0;
    font-size: 14px;
    color: #c9dbef;
  }
</style>
