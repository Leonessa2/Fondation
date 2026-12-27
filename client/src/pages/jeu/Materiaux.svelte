<script lang="ts">
  // D1624, D1625 : des matériaux demandés (une amélioration, une recherche) : ce qu'on en a, et d'où vient ce qui manque.
  // Un clic mène à l'atelier qui le fait, sur la bonne recette ; l'enseigne qui le vend est écrite, sans bouton (D1560).
  import MarqueBatiment from '../../lib/MarqueBatiment.svelte';
  import { jeu, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { type Source, sources } from '../../lib/ateliers';
  import { aller } from '../../lib/etat.svelte';
  import { remplir } from '../../lib/format';
  import { viser } from '../../lib/viser.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  // `libre` : la prise en main guide déjà le joueur, sans liens vers les ateliers.
  let { vue, liste, libre = true }: { vue: VueBase; liste: { objet: string; quantite: number; a: number }[]; libre?: boolean } = $props();

  const t = textes.jeu.materiaux;
  const la = (s: Source) => !s.batiment || vue.batiments.some((b) => b.id === s.batiment && b.connecte);
  /** L'atelier de la base d'abord, puis l'enseigne. */
  const ou = (objet: string) => {
    const s = sources(jeu.catalogue!, 'constructeur', objet).filter(la);
    return [s.find((x) => x.batiment), s.find((x) => !x.batiment)].filter((x) => x !== undefined);
  };
  function suivre(s: Source, objet: string, manque: number) {
    if (s.batiment) viser(s.batiment, objet, manque);
    if (s.chemin) aller(s.chemin);
  }
</script>

<ul class="materiaux">
  {#each liste as m (m.objet)}
    {@const manque = m.quantite - m.a}
    <li class:manque={manque > 1e-6}>
      <span class="nom">{nomObjet(m.objet)}</span>
      <span class="n" title={t.aide}>
        {remplir(t.sur, { a: quantiteCourte(m.objet, Math.min(m.a, m.quantite)), n: quantiteCourte(m.objet, m.quantite) })}
      </span>
      {#if manque > 1e-6 && libre}
        {@const chemins = ou(m.objet)}
        {#if chemins.length > 0}
          <span class="ou">
            {#each chemins as s (s.nom)}{#if s.batiment}<button onclick={() => suivre(s, m.objet, manque)}>{s.nom}</button>{:else}<span><MarqueBatiment objet={m.objet} /> {s.nom}</span>{/if}{/each}
          </span>
        {/if}
      {/if}
    </li>
  {/each}
</ul>

<style>
  .materiaux {
    display: grid;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
    font-size: 13px;
  }
  li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 2px 12px;
  }
  .nom {
    color: #8fb0d3;
  }
  .n {
    font-family: var(--mono);
    color: #5be49b;
    text-align: right;
  }
  .manque .n {
    color: #ffb547;
  }
  .ou {
    display: flex;
    flex-wrap: wrap;
    grid-column: 1 / -1;
    gap: 4px 12px;
  }
  .ou span {
    padding: 2px 0;
    color: #8fb0d3;
    font-size: 12px;
  }
  .ou button {
    padding: 2px 0;
    border: 0;
    background: none;
    color: #43d1ff;
    font: 12px var(--corps);
    text-align: left;
    text-decoration: underline;
    text-underline-offset: 3px;
    cursor: pointer;
  }
  :global(.fd.etroit) .ou button {
    min-height: 40px;
  }
</style>
