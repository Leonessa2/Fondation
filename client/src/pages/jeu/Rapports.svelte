<script lang="ts">
  // D1448 : les rapports de combat, avec leur issue, ce qu'ils ont rapporté et la marque « Nouveau » de ceux qui n'ont pas
  // été ouverts. Sans `tous`, seulement les nouveaux (le visiophone, sur toutes les pages).
  import { cheminRapport } from '../../lib/ecrans';
  import { remplir } from '../../lib/format';
  import Lien from '../../lib/Lien.svelte';
  import { issue } from '../../lib/rapport';
  import { attaquesSubies, gains, lire, nouveau, nouveaux, rapportsDe, titre } from '../../lib/rapports.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  // `subis` (D1475) : au Périmètre, toutes les attaques que la base a subies.
  let { vue, tous = false, ouvert = null, subis = false }: { vue: VueBase; tous?: boolean; ouvert?: number | null; subis?: boolean } = $props();
  const t = textes.jeu.rapport;
  /** Le visiophone n'en montre que quelques-uns ; l'historique les a tous. */
  const MAX = 3;
  const neufs = $derived(subis ? attaquesSubies(vue).filter(nouveau) : nouveaux(vue));
  const liste = $derived(subis ? attaquesSubies(vue) : tous ? rapportsDe(vue) : neufs.slice(0, MAX));
  const heure = new Intl.DateTimeFormat('fr-FR', { day: '2-digit', month: '2-digit', hour: '2-digit', minute: '2-digit' });
</script>

{#if liste.length > 0}
  <section class="rapports" class:tous={tous || subis} aria-label={subis ? t.subies : t.titres}>
    <header>
      <h2>{subis ? t.subies : t.titres}</h2>
      {#if neufs.length > 0}
        <span class="neuf">{neufs.length === 1 ? t.un_nouveau : remplir(t.n_nouveaux, { n: neufs.length })}</span>
        <button onclick={() => lire(vue, neufs.map((c) => c.instant))}>{t.tout_lu}</button>
      {/if}
    </header>
    <ul>
      {#each liste as c, i (`${c.instant}-${i}`)}
        {@const fin = issue(c)}
        {@const recu = gains(vue, c)}
        <li class={fin.ton} class:ici={c.instant === ouvert}>
          <Lien vers={cheminRapport(c.instant)} classe="ouvrir">
            <span class="haut">
              <b>{titre(c)}</b>
              {#if nouveau(c)}<span class="neuf">{t.nouveau}</span>{/if}
            </span>
            <span class="bas">
              <span class="fin">{fin.texte}</span>
              <time>{heure.format(new Date(c.instant * 1000))}</time>
              {#each recu as g (g.nom + g.valeur)}<span class:perte={g.perte} class="gain">{g.valeur} {g.nom}</span>{/each}
            </span>
          </Lien>
        </li>
      {/each}
    </ul>
    {#if !tous && !subis && neufs.length > MAX}<p>{remplir(t.autres, { n: neufs.length - MAX })}</p>{/if}
  </section>
{:else if subis}
  <p class="aucune">{t.aucune_subie}</p>
{/if}

<style>
  .rapports {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px 14px;
    border-top: 1px solid rgba(120, 190, 255, 0.14);
  }
  .rapports.tous {
    padding: 12px 14px;
    border: 1px solid rgba(120, 190, 255, 0.2);
    background: rgba(4, 10, 22, 0.78);
  }
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 10px;
  }
  h2 {
    margin: 0;
    font: 700 12px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  header button {
    margin-left: auto;
    padding: 4px 0;
    border: 0;
    background: none;
    color: #43d1ff;
    font-size: 12px;
    cursor: pointer;
  }
  header button:hover {
    color: #fff;
  }
  .neuf {
    padding: 2px 7px;
    background: #43d1ff;
    color: #03101c;
    font: 700 10px var(--titre);
    letter-spacing: 1px;
    text-transform: uppercase;
    white-space: nowrap;
  }
  ul {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .tous ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 290px), 1fr));
  }
  li {
    --ton: #5fe0a0;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(10, 22, 42, 0.6);
  }
  li.defaite {
    --ton: #ff7a7a;
  }
  li.repli {
    --ton: #ffb547;
  }
  li.ici {
    border-color: #43d1ff;
  }
  li:hover {
    border-color: rgba(120, 190, 255, 0.5);
  }
  li :global(.ouvrir) {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 8px 10px;
    color: #e8f3ff;
    text-decoration: none;
  }
  .haut {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 8px;
    font-size: 14px;
  }
  .bas {
    display: flex;
    flex-wrap: wrap;
    gap: 2px 10px;
    font-size: 12px;
    color: #b9c9dc;
  }
  .fin {
    color: var(--ton);
    font-weight: 700;
  }
  .gain {
    color: #5fe0a0;
  }
  .gain.perte {
    color: #ff7a7a;
  }
  p {
    margin: 0;
    font-size: 12px;
    color: #b9c9dc;
  }
  .aucune {
    font-size: 14px;
    color: #8fb0d3;
  }
</style>
