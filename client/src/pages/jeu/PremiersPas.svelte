<script lang="ts">
  // Les premiers pas d'une base neuve : quatre gestes, cochés tout seuls d'après l'état de la base.
  // Le bloc disparaît quand tout est fait.
  import { CHEMINS, type Ecran } from '../../lib/ecrans';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import Lien from '../../lib/Lien.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.pas;

  const pas = $derived.by((): { texte: string; fait: boolean; vers: Ecran }[] => {
    const etat = vue.etat;
    return [
      { texte: t.centrale, fait: (etat.batiments.centrale?.niveau ?? 0) >= 1, vers: 'base' },
      {
        texte: t.ligne,
        fait: etat.centrale.lignes.some(
          (ligne) => (ligne.pompe ?? 0) >= 1 && (ligne.chaudiere ?? 0) >= 1 && (ligne.turbine ?? 0) >= 1,
        ),
        vers: 'centrale',
      },
      { texte: t.recette, fait: etat.fonderie.recette !== null, vers: 'production' },
      { texte: t.robot, fait: etat.foreuse.robots.length >= 3, vers: 'metropole' },
    ];
  });
  const prochain = $derived(pas.findIndex((etape) => !etape.fait));
</script>

{#if prochain !== -1}
  <section class="pas">
    <header>
      <h2>{t.titre}</h2>
      <p class="aide">{t.intro}</p>
    </header>
    <ol>
      {#each pas as etape, i (etape.texte)}
        <li class:fait={etape.fait} class:prochain={i === prochain}>
          <span class="coche" aria-hidden="true">
            {#if etape.fait}<Icone trace={SIGNES.coche} taille={16} couleur="var(--ok)" />{:else}{i + 1}{/if}
          </span>
          <span class="texte">
            {etape.texte}
            {#if etape.fait}<span class="discret">— {t.fait}</span>{/if}
          </span>
          {#if i === prochain && etape.vers !== 'base'}
            <Lien vers={CHEMINS[etape.vers]} classe="aller">{textes.jeu.onglets[etape.vers]}</Lien>
          {/if}
        </li>
      {/each}
    </ol>
    <p class="discret">{t.suite}</p>
  </section>
{/if}

<style>
  .pas {
    display: flex;
    flex-direction: column;
    gap: 0.7rem;
    padding: 1rem 1.1rem 1.1rem;
    background: rgba(67, 209, 255, 0.05);
    border: 1px solid var(--lisere-fort);
    border-left: 3px solid var(--accent);
  }
  header {
    display: flex;
    align-items: baseline;
    gap: 0.4rem 1rem;
    flex-wrap: wrap;
  }
  h2 {
    font-size: 1rem;
    letter-spacing: 0.22em;
    text-transform: uppercase;
    color: var(--accent);
  }
  ol {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
  }
  li {
    display: flex;
    align-items: center;
    gap: 0.7rem;
    min-height: 36px;
    color: var(--secondaire);
  }
  li.prochain {
    color: var(--texte);
  }
  .coche {
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    flex: none;
    border: 1px solid var(--lisere-fort);
    font: 0.85rem var(--mono);
  }
  li.prochain .coche {
    border-color: var(--accent);
    color: var(--accent);
  }
  li.fait .coche {
    border-color: rgba(95, 224, 160, 0.5);
  }
  .texte {
    flex: 1;
    min-width: 0;
  }
  li :global(.aller) {
    font: 600 0.8rem var(--titre);
    letter-spacing: 0.16em;
    text-transform: uppercase;
    padding: 0.5rem 0.2rem;
    white-space: nowrap;
  }
</style>
