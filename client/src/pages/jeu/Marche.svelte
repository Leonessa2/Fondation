<script lang="ts">
  // D1432 (K1, K4, K5) : la marche ou l'arrêt d'un étage d'une ligne de la Centrale. Dessous, ce que l'autre réglage
  // changerait aux MW nets de la ligne ; à côté, le même réglage pour toutes les lignes d'un coup.
  // `confirme` : ce bouton-là verrouille le réglage, il se confirme au second clic (le reste part tout de suite).
  import { agir, apercu, jeu, lot } from '../../lib/base.svelte';
  import { mw, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { Action } from '../../types/Action';
  import type { EtatBase } from '../../types/EtatBase';
  import type { Ligne } from '../../types/Ligne';
  import type { VueBase } from '../../types/VueBase';

  let {
    vue,
    ligne,
    nom,
    marche,
    arret,
    champ,
    action,
    disabled = false,
    confirme = '',
    toutes = true,
  }: {
    vue: VueBase;
    ligne: number;
    nom: string;
    marche: string;
    arret: string;
    champ: 'pompes_arretees' | 'combustible_coupe' | 'abo_eau_coupe';
    action: (ligne: number, arrete: boolean) => Action;
    disabled?: boolean;
    confirme?: string;
    toutes?: boolean;
  } = $props();

  const t = textes.jeu.centrale.marche;
  const lignes = $derived(vue.etat.centrale.lignes);
  const arrete = $derived(lignes[ligne]?.[champ] ?? false);

  function net(modifier: (l: Ligne) => void): number {
    const c = apercu((etat: EtatBase) => modifier(etat.centrale.lignes[ligne]))?.centrale.lignes[ligne];
    return (c?.mw ?? 0) - (c?.pompe_mw ?? 0);
  }
  const avant = $derived.by(() => {
    const c = vue.bilan.centrale.lignes[ligne];
    return (c?.mw ?? 0) - (c?.pompe_mw ?? 0);
  });
  const apres = $derived(disabled ? null : net((l) => (l[champ] = !arrete)));

  /** Les lignes réglées autrement que celle-ci. */
  const autres = $derived(toutes && !disabled ? lignes.flatMap((l, i) => (l[champ] === arrete ? [] : [i])) : []);

  let sur = $state(false);
  $effect(() => {
    void arrete;
    void ligne;
    sur = false;
  });
  function regler(valeur: boolean) {
    if (confirme && !sur) {
      sur = true;
      return;
    }
    sur = false;
    void agir(action(ligne, valeur));
  }
</script>

<div class="marche-bloc">
  <div class="marche" role="group" aria-label={nom}>
    {#each [false, true] as valeur (valeur)}
      {@const pris = arrete === valeur}
      <button class:pris class:coupe={valeur && champ !== 'pompes_arretees'} class:sur={sur && !pris} aria-pressed={pris} disabled={jeu.occupe || disabled || pris} onclick={() => regler(valeur)}>
        {sur && !pris ? confirme : valeur ? arret : marche}
      </button>
    {/each}
  </div>
  {#if apres !== null && Math.abs(apres - avant) > 0.05}
    <p class="effet"><span>{remplir(t.si, { etat: (arrete ? marche : arret).toLowerCase() })}</span><b>{mw(avant)} → {mw(apres)}</b></p>
  {/if}
  {#if autres.length > 0}
    <button class="toutes" disabled={jeu.occupe} onclick={() => void agir(lot(autres.map((i) => action(i, arrete))), t.toutes_fait)}>{t.toutes}</button>
  {/if}
</div>

<style>
  .marche-bloc {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .marche {
    display: flex;
    border: 1px solid rgba(120, 190, 255, 0.25);
  }
  .marche button {
    flex: 1;
    min-width: 0;
    padding: 6px 10px;
    border: 0;
    background: rgba(4, 10, 22, 0.6);
    color: #c9dbef;
    font: 600 max(11px, var(--texte-min, 0px)) var(--titre);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    cursor: pointer;
  }
  .marche button + button {
    border-left: 1px solid rgba(120, 190, 255, 0.25);
  }
  .marche button.pris {
    color: #04101c;
    background: #5fe0a0;
    cursor: default;
  }
  .marche button.pris.coupe {
    background: #ffb547;
  }
  .marche button.sur {
    color: #ffcf7a;
    box-shadow: inset 0 0 0 1px #ffb547;
  }
  .marche button:disabled:not(.pris) {
    color: #5d7590;
    cursor: not-allowed;
  }
  .effet {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 2px 10px;
    margin: 0;
    font-size: 12px;
    color: #a9bfd8;
  }
  .effet b {
    font: 400 12px var(--mono);
    color: #e8f3ff;
  }
  .toutes {
    align-self: flex-start;
    padding: 4px 0;
    border: 0;
    background: none;
    color: #43d1ff;
    font: 12px var(--corps);
    text-align: left;
    cursor: pointer;
  }
  .toutes:hover:not(:disabled) {
    text-decoration: underline;
  }
  :global(.fd.etroit) .marche button,
  :global(.fd.etroit) .toutes {
    min-height: 44px;
  }
</style>
