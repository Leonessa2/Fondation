<script lang="ts">
  // D1516 : le plan d'assaut d'une flotte contre une couvée, dans la fiche de la couvée et sur la page de la flotte. Trois
  // temps côte à côte : ce que fera la couvée (si on le sait) et l'ordre donné ; dessous, les ordres du temps ouvert. Un
  // ordre donné ouvre le temps suivant : trois touches pour un plan entier. Les chances, à côté, viennent du moteur.
  // D1528 : contre un colon (`vus`), en face ce sont des ordres : ceux qu'il avait à mon dernier raid, sinon inconnus.
  import Icone from '../../lib/Icone.svelte';
  import { COULEURS_MANOEUVRES, effetManoeuvre, effetOrdre, ficheOrdre, placer, regles, TRACES_MANOEUVRES, TRACES_ORDRES, type Ordres } from '../../lib/plan.svelte';
  import textes from '../../textes/fr.json';
  import type { Manoeuvre } from '../../types/Manoeuvre';
  import type { OrdreTir } from '../../types/OrdreTir';

  let {
    ordres,
    manoeuvres = [],
    vus = null,
    occupe = false,
    changer,
  }: { ordres: Ordres; manoeuvres?: Manoeuvre[]; vus?: (OrdreTir | undefined)[] | null; occupe?: boolean; changer: (ordres: Ordres) => void } = $props();

  const t = textes.jeu.plan;
  let ouvert = $state(0);
  const raid = $derived(vus !== null);
  const pour = $derived(raid ? 'raid' : 'assaut');
  const m = $derived(manoeuvres[ouvert]);
  const vu = $derived(vus?.[ouvert]);
  /** Cet ordre annule ce qu'on sait d'en face, à ce temps. */
  const annule = (id: OrdreTir, k: number): boolean => {
    const { perce, contre } = ficheOrdre(id);
    return raid ? contre !== undefined && contre === vus?.[k] : perce !== undefined && perce === manoeuvres[k];
  };
  function donner(id: Ordres[number]): void {
    const neufs = placer(ordres, ouvert, id);
    if (neufs.some((o, k) => o !== ordres[k])) changer(neufs);
    if (ouvert < 2) ouvert += 1;
  }
</script>

<div class="plan" role="group" aria-label={raid ? t.raid.titre : t.assaut.titre}>
  <div class="temps">
    {#each [0, 1, 2] as k (k)}
      {@const eux = manoeuvres[k]}
      {@const face = vus?.[k]}
      <button class:ouvert={ouvert === k} aria-pressed={ouvert === k} onclick={() => (ouvert = k)}>
        <b>{t.temps[k]}</b>
        {#if eux}
          <span class="eux" class:annulee={annule(ordres[k], k)} style:--ton={COULEURS_MANOEUVRES[eux]}><Icone trace={TRACES_MANOEUVRES[eux]} taille={18} /><i>{t.manoeuvres[eux].nom}</i></span>
        {:else if face}
          <span class="eux" class:annulee={annule(ordres[k], k)} style:--ton="#ff9a7a"><Icone trace={TRACES_ORDRES[face]} taille={18} /><i>{t.ordres[face].court}</i></span>
        {:else}
          <span class="eux inconnue"><i class="signe" aria-hidden="true">?</i><i>{raid ? t.raid.inconnu : t.inconnue}</i></span>
        {/if}
        <span class="nous" class:donne={ordres[k] !== 'volonte'}><Icone trace={TRACES_ORDRES[ordres[k]]} taille={18} />{t.ordres[ordres[k]].court}</span>
      </button>
    {/each}
  </div>
  <p class="couvee">{raid ? (vu ? t.raid.vu : t.raid.inconnus) : m ? effetManoeuvre(m) : t.assaut.inconnue_effet}</p>
  <div class="choix">
    {#each regles().ordre as o (o.id)}
      {@const choisi = ordres[ouvert] === o.id}
      <button class:choisi class:perce={annule(o.id, ouvert)} disabled={occupe} aria-pressed={choisi} title={effetOrdre(o.id, pour)} onclick={() => donner(o.id)}>
        <Icone trace={TRACES_ORDRES[o.id]} taille={22} /><span>{t.ordres[o.id].court}</span>
      </button>
    {/each}
  </div>
  <p>{effetOrdre(ordres[ouvert], pour)}</p>
</div>

<style>
  .plan {
    align-self: stretch;
    display: grid;
    gap: 8px;
    padding-bottom: 10px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(4, 10, 22, 0.5);
  }
  .temps {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }
  button {
    border: 0;
    background: none;
    color: #c9dbef;
    cursor: pointer;
  }
  .temps button {
    display: grid;
    justify-items: center;
    align-content: start;
    gap: 6px;
    padding: 10px 2px 8px;
    border-bottom: 2px solid rgba(120, 190, 255, 0.14);
  }
  .temps button + button {
    border-left: 1px solid rgba(120, 190, 255, 0.1);
  }
  .temps button:hover {
    background: rgba(67, 209, 255, 0.06);
  }
  .temps .ouvert {
    border-bottom-color: #43d1ff;
    background: rgba(67, 209, 255, 0.1);
  }
  .temps b {
    font: 700 12px/1.15 var(--titre);
    letter-spacing: 0.04em;
    text-transform: uppercase;
    color: #e8f3ff;
  }
  .eux,
  .nous {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-size: 12.5px;
    line-height: 1.1;
  }
  .eux {
    color: var(--ton);
  }
  i {
    font-style: normal;
  }
  .annulee {
    color: #5fe0a0;
  }
  .annulee i {
    text-decoration: line-through;
    text-decoration-thickness: 1px;
  }
  .inconnue {
    color: #8fb0d3;
  }
  .signe {
    display: grid;
    place-items: center;
    width: 18px;
    height: 18px;
    border: 1px dashed rgba(143, 176, 211, 0.6);
    border-radius: 50%;
    font-size: 12px;
  }
  .nous {
    color: #9fb6d1;
  }
  .nous.donne {
    color: #7fd8ff;
  }
  p {
    margin: 0;
    padding: 0 10px;
    font-size: 13px;
    line-height: 1.4;
    color: #9fb6d1;
  }
  .choix {
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    gap: 4px;
    padding: 0 8px;
  }
  .choix button {
    display: grid;
    justify-items: center;
    align-content: center;
    gap: 4px;
    min-height: 54px;
    padding: 4px 0;
    border: 1px solid rgba(120, 190, 255, 0.2);
    font-size: 12px;
    line-height: 1.1;
  }
  .choix button:hover:not(:disabled) {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.12);
  }
  .choix .choisi {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.2);
    color: #e8f3ff;
  }
  .choix .choisi.perce {
    border-color: #5fe0a0;
    background: rgba(95, 224, 160, 0.18);
  }
  .choix button:disabled {
    cursor: default;
    opacity: 0.7;
  }
</style>
