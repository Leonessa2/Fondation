<script lang="ts">
  // D887 : les réglages d'une ligne de l'Excavation, ouverts par son bouton « Réglages » : ce que la ligne
  // excave. Le sous-sol de la planète (des roches brutes au hasard) ou l'un des gisements de l'emplacement de
  // la base (D277, D279), qui ne donne que sa roche. Un changement bloque la ligne un moment (D838).
  // D993 (Preda : « je dois choisir ce que je veux excaver, puis à quelle profondeur, selon ce que j'ai débloqué ») :
  // la source, puis sa profondeur parmi celles ouvertes par les recherches ; le plafond d'une profondeur est partagé
  // par les lignes qui y creusent la même source. Un seul délai pour les deux (5 min).
  import { agir, jeu, lot, nomObjet } from '../../lib/base.svelte';
  import { duree, dureeJeuReel, nombre, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { dansLaMine, nombreLignes, profondeurLigne } from '../../lib/batiments';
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
  const tr = textes.jeu.recherches;
  const nomsRecherches: Record<string, { nom: string }> = tr.liste;
  const prof = jeu.catalogue!.production.foreuse.profondeur;
  /** Les profondeurs d'une source, de la moins profonde à la plus profonde. */
  const niveaux = (id: string) => [...(id === SOUS_SOL ? prof.sous_sol : prof.gisement)].sort((a, b) => a.m - b.m);
  const ouverte = (r: string | null | undefined) => !r || vue.etat.recherches.includes(reglee === SOUS_SOL ? dansLaMine(r, ligne) : r);
  const ici = (m: number) => (m === 0 ? tr.surface : remplir(tr.a_m, { m }));
  /** La profondeur où creuse la ligne : celle choisie si elle est ouverte, sinon la moins profonde. */
  const mActuel = $derived(profondeurLigne(jeu.catalogue!, vue, ligne));

  /** La source qu'on règle (d'abord celle de la ligne), puis la profondeur visée. */
  let source = $state<string | null>(null);
  let visee = $state<{ source: string; m: number } | null>(null);
  const reglee = $derived(source ?? actuelle);
  $effect(() => {
    void ligne;
    source = null;
    visee = null;
  });
  const libelle = (v: { source: string; m: number }) =>
    niveaux(v.source).length > 1 ? `${nom(v.source)} · ${ici(v.m)}` : nom(v.source);
  /** Les lignes qui peuvent passer sur ce choix : pas déjà dessus, pas verrouillées. */
  const ensemble = $derived.by(() => {
    const v = visee;
    if (v === null) return [];
    return Array.from({ length: nombreLignes(jeu.catalogue!, vue, 'foreuse') }, (_, i) => i).flatMap((i) => {
      const libreIci = (vue.etat.foreuse.changements?.[i] ?? 0) <= vue.maintenant;
      const pareil = (vue.etat.foreuse.sources[i] ?? SOUS_SOL) === v.source && profondeurLigne(jeu.catalogue!, vue, i) === v.m;
      return libreIci && !pareil ? [i] : [];
    });
  });
  function valider(lignes: number[]) {
    if (visee === null) return;
    const v = visee;
    visee = null;
    source = null;
    void agir(
      lot(lignes.map((i) => ({ type: 'choisir_source', ligne: i, source: v.source, profondeur: v.m }))),
      lignes.length === 1 ? remplir(t.choisie, { n: ligne + 1, nom: libelle(v) }) : textes.jeu.centrale.marche.toutes_fait,
    );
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
        class:visee={reglee === id && !prise}
        aria-pressed={prise}
        disabled={jeu.occupe || !libre || attente > 0}
        onclick={() => {
          source = id;
          visee = null;
        }}
      >
        <img src={id === SOUS_SOL ? BANNIERES.foreuse : (photoObjet(id) ?? BANNIERES.foreuse)} alt="" />
        <span class="texte">
          <b>{nom(id)}</b>
          <span>{detail(id)}</span>
          {#if prise}<span class="etat">{t.en_cours}</span>{/if}
        </span>
      </button>
    </li>
  {/each}
</ul>

<!-- D993 : la profondeur de la source réglée, parmi celles ouvertes par les recherches. -->
{#if libre && niveaux(reglee).length > 0}
  <p class="lab">{remplir(t.profondeur_de, { nom: nom(reglee) })}</p>
  <ul class="profondeurs">
    {#each niveaux(reglee) as n (n.m)}
      {@const prise = reglee === actuelle && n.m === mActuel}
      {@const libreIci = ouverte(n.recherche)}
      <li>
        <button
          class="profondeur"
          class:prise
          class:visee={visee?.source === reglee && visee.m === n.m}
          disabled={jeu.occupe || prise || !libreIci || attente > 0}
          onclick={() => (visee = { source: reglee, m: n.m })}
        >
          <b>{ici(n.m)}</b>
          <span>{remplir(t.plafond_partage, { m3: nombre(n.plafond_m3h), kg: nombre(n.plafond_m3h * prof.kg_par_m3) })}</span>
          {#if prise}<em class="ok">{t.en_cours}</em>{:else if !libreIci}<em class="wa">{remplir(t.apres_recherche, { nom: nomsRecherches[n.recherche ?? '']?.nom ?? '' })}</em>{/if}
        </button>
      </li>
    {/each}
  </ul>
{/if}

<!-- D1543 : sans gisement sous la base (D1107), la prise en main n'en promet pas. -->
{#if (vue.etat.foreuse.gisements ?? []).length === 0}
  <p class="note">{t.aucun_gisement}</p>
{:else if !libre}
  <p class="note">{t.aucun_gisement_court}</p>
{/if}

{#if visee !== null}
  <div class="valider" role="alertdialog" aria-label={t.excave}>
    <p><b>{remplir(t.changer_vers, { n: ligne + 1, nom: libelle(visee) })}</b></p>
    <!-- D1432 (K2, K5) : le verrou est dit dans le bouton ; le même choix peut valoir pour toutes les lignes libres. -->
    <button class="btn plein bloc" disabled={jeu.occupe} onclick={() => valider([ligne])}>{remplir(textes.jeu.centrale.verrou_bouton, { temps: duree(delai) })}</button>
    {#if ensemble.length > 1}
      <button class="btn sm ghost bloc" disabled={jeu.occupe} onclick={() => valider(ensemble)}>{remplir(textes.jeu.centrale.marche.n_lignes, { n: ensemble.length })}</button>
    {/if}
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
  .texte .etat {
    font: 600 max(11px, var(--texte-min, 0px)) var(--titre);
    letter-spacing: 1.2px;
    text-transform: uppercase;
    color: #5fe0a0;
  }
  .profondeurs {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin: 0 0 10px;
    padding: 0;
    list-style: none;
  }
  .profondeur {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: 4px 10px;
    width: 100%;
    padding: 8px 10px;
    border: 1px solid rgba(120, 190, 255, 0.25);
    background: rgba(4, 10, 22, 0.7);
    color: #e8f3ff;
    text-align: left;
    font-size: 12.5px;
    cursor: pointer;
  }
  .profondeur b {
    font: 600 14px var(--mono);
  }
  .profondeur span {
    grid-column: 1 / -1;
    grid-row: 2;
    color: #9fb6cf;
  }
  .profondeur em {
    font: 600 max(11px, var(--texte-min, 0px)) var(--titre);
    font-style: normal;
    letter-spacing: 1.2px;
    text-transform: uppercase;
  }
  .profondeur .ok {
    color: #5fe0a0;
  }
  .profondeur .wa {
    color: #ffcf7a;
    text-transform: none;
    letter-spacing: 0;
  }
  .profondeur:hover:not(:disabled),
  .profondeur.visee {
    border-color: #43d1ff;
  }
  .profondeur.prise {
    border-color: #5fe0a0;
    cursor: default;
  }
  .profondeur:disabled:not(.prise) {
    opacity: 0.6;
    cursor: not-allowed;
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
