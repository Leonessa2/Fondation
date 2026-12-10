<script lang="ts">
  // D887 : les réglages d'une ligne de l'Excavation, ouverts par son bouton « Réglages » : ce que la ligne
  // excave. Le sous-sol de la planète (des roches brutes au hasard) ou l'un des gisements de l'emplacement de
  // la base (D277, D279), qui ne donne que sa roche. Un changement bloque la ligne un moment (D838).
  import { agir, jeu, nomObjet } from '../../lib/base.svelte';
  import { dureeJeuReel, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { BANNIERES, photoObjet } from '../../lib/images';
  import { TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue, ligne }: { vue: VueBase; ligne: number } = $props();

  const t = textes.jeu.mine;
  const SOUS_SOL = 'sous_sol';
  const delai = jeu.catalogue!.production.foreuse.delai_source_s;
  const libre = $derived(vue.etat.tutoriel >= TUTO.LIBRE);
  const actuelle = $derived(vue.etat.foreuse.sources[ligne] ?? SOUS_SOL);
  const attente = $derived(Math.max(0, (vue.etat.foreuse.changements?.[ligne] ?? 0) - vue.maintenant));
  const choix = $derived([SOUS_SOL, ...(libre ? (vue.etat.foreuse.gisements ?? []) : [])]);
  const nom = (id: string) => (id === SOUS_SOL ? t.sources.sous_sol : nomObjet(id));
  const detail = (id: string) => (id === SOUS_SOL ? t.melange : t.gisement_seul);

  let visee = $state<string | null>(null);
  $effect(() => {
    void ligne;
    visee = null;
  });
  function valider() {
    if (visee === null) return;
    const source = visee;
    visee = null;
    void agir({ type: 'choisir_source', ligne, source }, remplir(t.choisie, { n: ligne + 1, nom: nom(source) }));
  }
</script>

<p class="lab">{t.excave}</p>
<ul class="choix">
  {#each choix as id (id)}
    {@const prise = id === actuelle}
    <li>
      <button
        class="source"
        class:prise
        class:visee={visee === id}
        aria-pressed={prise}
        disabled={jeu.occupe || !libre || prise || attente > 0}
        onclick={() => (visee = visee === id ? null : id)}
      >
        <img src={id === SOUS_SOL ? BANNIERES.foreuse : (photoObjet(id) ?? BANNIERES.foreuse)} alt="" />
        <span class="texte">
          <b>{nom(id)}</b>
          <span>{detail(id)}</span>
        </span>
        {#if prise}<span class="etat">{t.en_cours}</span>{/if}
      </button>
    </li>
  {/each}
</ul>

{#if !libre}
  <p class="note">{t.aucun_gisement_court}</p>
{:else if choix.length === 1}
  <p class="note">{t.aucun_gisement}</p>
{/if}

{#if visee !== null}
  <div class="valider" role="alertdialog" aria-label={t.excave}>
    <p><b>{remplir(t.changer_vers, { n: ligne + 1, nom: nom(visee) })}</b></p>
    <p>{remplir(t.changer_delai, { temps: dureeJeuReel(delai) })}</p>
    <button class="btn plein bloc" disabled={jeu.occupe} onclick={valider}>{t.valider}</button>
    <button class="btn sm ghost bloc" onclick={() => (visee = null)}>{t.annuler}</button>
  </div>
{:else if attente > 0}
  <p class="note wa"><Icone trace={SIGNES.cadenas} taille={12} /> {remplir(t.attente_source, { temps: dureeJeuReel(attente) })}</p>
{/if}

<style>
  .lab {
    margin: 0 0 8px;
    font: 600 11px var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  .choix {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin: 0 0 10px;
    padding: 0;
    list-style: none;
  }
  .source {
    position: relative;
    display: grid;
    grid-template-columns: 64px minmax(0, 1fr);
    align-items: center;
    gap: 10px;
    width: 100%;
    padding: 6px;
    border: 1px solid rgba(120, 190, 255, 0.25);
    background: rgba(4, 10, 22, 0.7);
    color: #e8f3ff;
    text-align: left;
    cursor: pointer;
  }
  .source img {
    width: 64px;
    height: 48px;
    object-fit: cover;
  }
  .texte {
    display: flex;
    flex-direction: column;
    gap: 2px;
    font-size: 12.5px;
    color: #9fb6cf;
  }
  .texte b {
    font: 600 14px var(--corps);
    color: #e8f3ff;
  }
  .source:hover:not(:disabled),
  .source.visee {
    border-color: #43d1ff;
  }
  .source.prise {
    border-color: #5fe0a0;
    cursor: default;
  }
  .source:disabled:not(.prise) {
    opacity: 0.55;
    cursor: not-allowed;
  }
  .etat {
    position: absolute;
    top: 6px;
    right: 8px;
    font: 600 10px var(--titre);
    letter-spacing: 1.2px;
    text-transform: uppercase;
    color: #5fe0a0;
  }
  .valider {
    padding: 10px;
    border: 1px solid rgba(67, 209, 255, 0.4);
    background: rgba(67, 209, 255, 0.06);
    font-size: 13px;
    color: #c9dbef;
  }
  .valider p {
    margin: 0 0 6px;
  }
  .note {
    font-size: 12.5px;
    color: #9fb6cf;
  }
  .note.wa {
    color: #ffcf7a;
  }
  .bloc {
    width: 100%;
    margin-top: 6px;
  }
</style>
