<script lang="ts">
  import { monnaie } from '../../lib/monnaie.svelte';
  // Preum's (D541, D984) : les annonces de missions de la Capitale, « au premier qui l'accomplit ». Le détail
  // s'ouvre dans le visiophone. Pendant la prise en main, l'IA y fait ouvrir « Caisses perdues ». D1588 : au-dessus, la
  // quête de la toxine.
  import { jeu } from '../../lib/base.svelte';
  import { distanceCarte as distance, nomPoint } from '../../lib/carte';
  import { nombre, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { ui } from '../../lib/interface.svelte';
  import Repere from '../../lib/Repere.svelte';
  import { pret, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Toxine from './Toxine.svelte';

  let { vue }: { vue: VueBase } = $props();

  const a = textes.jeu.annonces;
  const annonces: Record<string, { titre: string; texte: string }> = textes.jeu.missions;
  const catalogue = jeu.catalogue!;
  // D1364 : les lieux choisis pour cette base, la plus proche d'abord.
  const missions = $derived(vue.missions.filter((m) => !m.toxine));
  const km = (m: (typeof vue.missions)[number]): string =>
    nombre((distance(vue.base, m.retrait) + distance(m.retrait, m.livraison)) * catalogue.flottes.regles.km_par_u);
  const etape = $derived(vue.etat.tutoriel);
  // D1432 (A7) : les missions à prendre d'abord ; les accomplies et celles qui ne se jouent pas encore se replient.
  const jouable = (m: (typeof missions)[number]) =>
    (!vue.etat.missions_faites.includes(m.id) && m.niveau <= catalogue.missions.niveau_jouable) ||
    (etape < TUTO.LIBRE && m.id === catalogue.missions.tutoriel);
  const dispo = $derived(missions.filter(jouable));
  const autres = $derived(missions.filter((m) => !jouable(m)));
  let deplie = $state(false);
</script>

{#snippet liste(montrees: typeof missions)}
<ul class="missions">
  {#each montrees as m (m.id)}
    {@const faite = vue.etat.missions_faites.includes(m.id)}
    <li class:faite>
      <p class="difficulte">
        <span>{remplir(a.niveau, { n: m.niveau })}</span>
        {#if faite}<span class="accomplie">{a.faite}</span>{:else if m.niveau > catalogue.missions.niveau_jouable}<span class="bientot" title={a.bientot_aide}>{a.bientot}</span>{/if}
      </p>
      <div class="produit">
        <span class="picto"><Repere couche="mission" /></span>
        <div>
          <h3>{annonces[m.id].titre}</h3>
          <p>{annonces[m.id].texte}</p>
        </div>
      </div>
      <p class="prix">{a.prime} <b>{nombre(m.prime_tx)}</b> {monnaie.sigle}</p>
      <p class="meta">{remplir(a.chemin, { depart: nomPoint(m.retrait), arrivee: nomPoint(m.livraison), km: km(m) })}</p>
      <button
        class="voir"
        class:clignote={etape === TUTO.OUVRIR_ANNONCES && pret() && m.id === catalogue.missions.tutoriel && ui.mission !== m.id}
        onclick={() => (ui.mission = m.id)}
      >
        {a.voir}
      </button>
      {#if !faite && vue.etat.mission === m.id}<p class="meta">{a.marquee}</p>{/if}
    </li>
  {/each}
</ul>
{/snippet}

<div class="page">
  {#if etape >= TUTO.LIBRE}<Toxine {vue} />{/if}
  {#if dispo.length > 0}{@render liste(dispo)}{:else}<p class="aucune">{a.aucune}</p>{/if}
  {#if autres.length > 0}
    <button class="plier" aria-expanded={deplie} onclick={() => (deplie = !deplie)}>
      {remplir(a.autres, { n: autres.length })}
      <Icone trace={deplie ? SIGNES.haut : SIGNES.bas} taille={14} />
    </button>
    {#if deplie}{@render liste(autres)}{/if}
  {/if}
</div>

<style>
  .page {
    display: grid;
    gap: 14px;
    padding: 0 14px 18px 18px;
  }
  .aucune {
    margin: 0;
    font-size: 14px;
    color: #c9dbef;
  }
  .plier {
    display: inline-flex;
    justify-self: start;
    align-items: center;
    gap: 10px;
    padding: 9px 14px;
    background: rgba(4, 10, 22, 0.82);
    border: 1px solid rgba(255, 255, 255, 0.16);
    color: #c9d6ea;
    font: 600 13px/1.2 var(--corps);
    cursor: pointer;
  }
  .plier:hover {
    border-color: #b48cff;
    color: #fff;
  }
  .missions {
    --clair: #b48cff;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
    gap: 12px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px 16px;
    background: rgba(4, 10, 22, 0.82);
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-top: 2px solid var(--clair);
    backdrop-filter: blur(12px);
  }
  li.faite {
    border-top-color: rgba(255, 255, 255, 0.12);
  }
  li.faite .produit,
  li.faite .prix {
    opacity: 0.55;
  }
  .difficulte {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin: 0;
    font: 700 11px/1 var(--corps);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: #a9bfdc;
  }
  /* D1347 : une mission pas encore jouable. */
  .bientot {
    padding: 3px 7px;
    border: 1px solid rgba(255, 181, 71, 0.6);
    color: #ffc46b;
  }
  .accomplie {
    padding: 3px 7px;
    border: 1px solid rgba(95, 224, 160, 0.6);
    color: #7ce0a8;
  }
  .produit {
    display: flex;
    gap: 12px;
  }
  .picto {
    flex: none;
    width: 34px;
    height: 34px;
    display: grid;
    place-items: center;
  }
  h3 {
    margin: 0 0 4px;
    font: 700 15px/1.2 var(--corps);
    color: #f2f6fc;
  }
  .produit p,
  .prix {
    margin: 0;
    font: 400 13px/1.4 var(--corps);
    color: #c9d6ea;
  }
  .prix b {
    font: 800 26px/1 'Barlow Condensed', sans-serif;
    color: var(--clair);
  }
  .meta {
    margin: 0;
    font-size: 12px;
    color: #a9bfdc;
  }
  .voir {
    align-self: flex-start;
    margin-top: auto;
    padding: 8px 14px;
    border: 1px solid var(--clair);
    background: transparent;
    color: var(--clair);
    font: 700 12px/1 var(--corps);
    letter-spacing: 0.06em;
    text-transform: uppercase;
    cursor: pointer;
  }
  .voir:hover {
    background: color-mix(in srgb, var(--clair) 14%, transparent);
  }
  @media (max-width: 900px) {
    .page {
      padding: 0 12px 18px;
    }
    .plier,
    .voir {
      min-height: 44px;
    }
    .plier {
      justify-self: stretch;
      justify-content: space-between;
    }
    .missions {
      grid-template-columns: minmax(0, 1fr);
    }
    .difficulte {
      font-size: 12px;
    }
  }
</style>
