<script lang="ts">
  // D967 (Jonathan, 14/12) : l'historique des actions de la base, sous-page du Dossier militaire. Le Canal Radio garde
  // les tchats et les infos de la planète ; ici, le journal de bord : cargos, flottes, combats, chantiers, et ce que la
  // session a fait. Les positions citées mènent à la carte (D966).
  import { jeu } from '../../lib/base.svelte';
  import { CHEMIN_DOSSIER, cheminVue } from '../../lib/ecrans';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { suivreLien } from '../../lib/interface.svelte';
  import { lire, type Ligne } from '../../lib/journal';
  import Lien from '../../lib/Lien.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();
  const t = textes.jeu.historique;
  const tj = textes.jeu.journal;
  /** Les sources des nouvelles de la planète : elles restent dans le Canal Radio (Infos NNN). */
  const PLANETE = new Set([tj.saison, tj.effort, textes.jeu.parlement.tresor, tj.blackout_source].map((x) => x.toUpperCase()));

  type Filtre = 'tout' | 'alertes';
  let filtre = $state<Filtre>('tout');

  const lignes = $derived.by((): Ligne[] => {
    const base = (vue.etat.journal ?? []).map((m) => lire(vue, m)).filter((l) => !PLANETE.has(l.source));
    const session = jeu.journal.map(
      (m): Ligne => ({ instant: m.instant, source: '', ton: m.genre === 'erreur' ? 'alerte' : 'ok', texte: m.texte }),
    );
    return [...base, ...session]
      .filter((l) => filtre === 'tout' || l.ton === 'alerte')
      .sort((a, b) => b.instant - a.instant);
  });

  const heure = new Intl.DateTimeFormat('fr-FR', { day: '2-digit', month: '2-digit', hour: '2-digit', minute: '2-digit' });
  const quand = (instant: number) => heure.format(new Date(instant * 1000));
</script>

<div class="historique">
  <Lien vers={CHEMIN_DOSSIER} classe="retour">
    <Icone trace={SIGNES.gauche} taille={14} />
    {t.retour}
  </Lien>
  <header>
    <h1>{t.titre}</h1>
    <p>{t.texte}</p>
    <div class="filtres" role="group" aria-label={t.titre}>
      <button aria-pressed={filtre === 'tout'} onclick={() => (filtre = 'tout')}>{t.tout}</button>
      <button aria-pressed={filtre === 'alertes'} onclick={() => (filtre = 'alertes')}>{t.alertes}</button>
    </div>
  </header>

  <ol>
    {#each lignes as l, i (i)}
      <li class:alerte={l.ton === 'alerte'} class:info={l.ton === 'info'}>
        <span class="quand">{quand(l.instant)}</span>
        {#if l.source}<b class="source">{l.source}</b>{/if}
        <span class="texte">
          {#if l.point && l.position && l.texte.includes(l.position)}
            {@const [avant, ...apres] = l.texte.split(l.position)}
            {avant}<button class="coords" onclick={() => suivreLien({ chemin: cheminVue('planete', { genre: 'base' }), point: l.point })}>{l.position}</button>{apres.join(l.position)}
          {:else}
            {l.texte}
          {/if}
          {#if l.lien?.point}
            <button class="aller" onclick={() => l.lien && suivreLien(l.lien)}>{l.lien.libelle} ›</button>
          {:else if l.lien}<Lien vers={l.lien.chemin} classe="aller">{l.lien.libelle} ›</Lien>{/if}
        </span>
      </li>
    {:else}
      <li class="vide">{t.vide}</li>
    {/each}
  </ol>
</div>

<style>
  .historique {
    display: flex;
    flex-direction: column;
    gap: 14px;
    max-width: 980px;
    padding: 18px 22px 40px;
  }
  .historique :global(.retour) {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: #8fb0d3;
    font: 700 11px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
    text-decoration: none;
  }
  h1 {
    margin: 0;
    font-size: 48px;
    line-height: 1;
    letter-spacing: 4px;
    text-transform: uppercase;
  }
  header p {
    margin: 8px 0 12px;
    color: #b9c9dc;
    font-size: 14px;
  }
  .filtres {
    display: flex;
    gap: 6px;
  }
  .filtres button {
    padding: 5px 12px;
    border: 1px solid rgba(120, 190, 255, 0.3);
    background: rgba(4, 10, 22, 0.6);
    color: #9fb6cf;
    font: 700 11px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
    cursor: pointer;
  }
  .filtres button[aria-pressed='true'] {
    border-color: #43d1ff;
    color: #43d1ff;
  }
  ol {
    display: grid;
    gap: 2px;
    margin: 0;
    padding: 0;
    list-style: none;
    background: rgba(4, 10, 22, 0.74);
    border: 1px solid rgba(120, 190, 255, 0.15);
  }
  li {
    display: grid;
    grid-template-columns: 96px auto 1fr;
    gap: 10px;
    align-items: baseline;
    padding: 8px 14px;
    border-left: 2px solid rgba(95, 224, 160, 0.5);
    border-bottom: 1px solid rgba(120, 190, 255, 0.08);
    color: #dfe8f5;
    font-size: 13px;
    line-height: 1.45;
  }
  li.info {
    border-left-color: rgba(67, 209, 255, 0.5);
  }
  li.alerte {
    border-left-color: rgba(255, 181, 71, 0.7);
  }
  li.vide {
    display: block;
    color: #8fa6c0;
  }
  .quand {
    color: #8fb0d3;
    font: 12px var(--mono);
  }
  .source {
    color: #9fdcff;
    font: 700 11px var(--titre);
    letter-spacing: 1px;
    text-transform: uppercase;
  }
  li:not(:has(.source)) .texte {
    grid-column: 2 / 4;
  }
  .coords,
  button.aller {
    padding: 0;
    border: 0;
    background: none;
    color: #43d1ff;
    font: inherit;
    cursor: pointer;
  }
  .coords {
    text-decoration: underline dotted;
  }
  .texte :global(.aller) {
    margin-left: 6px;
    color: #43d1ff;
    font: 700 11px var(--titre);
    letter-spacing: 1px;
    text-transform: uppercase;
    white-space: nowrap;
    text-decoration: none;
  }
</style>
