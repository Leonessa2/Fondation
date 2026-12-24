<script lang="ts">
  // D967 (Preda, 14/12) : l'historique des actions de la base, sous-page du Dossier militaire. Le Canal Radio garde
  // les tchats et les infos de la planète ; ici, le journal de bord : cargos, flottes, combats, chantiers, et ce que la
  // session a fait. Les positions citées mènent à la carte (D966).
  import { jeu } from '../../lib/base.svelte';
  import { CHEMIN_DOSSIER, CHEMIN_RESUME, cheminVue } from '../../lib/ecrans';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { suivreLien } from '../../lib/interface.svelte';
  import { lire, type Ligne } from '../../lib/journal';
  import Lien from '../../lib/Lien.svelte';
  import { ouvrirSalve, seRejoue } from '../../lib/salves';
  import Rapports from './Rapports.svelte';
  import textes from '../../textes/fr.json';
  import type { Evenement } from '../../types/Evenement';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();
  const t = textes.jeu.historique;
  const tj = textes.jeu.journal;
  /** Les sources des nouvelles de la planète : elles restent dans le Canal Radio (Infos NNN). */
  const PLANETE = new Set([tj.saison, tj.effort, textes.jeu.parlement.tresor, tj.blackout_source].map((x) => x.toUpperCase()));

  // D1432 (audit, D2) : la commande du jour revient chaque jour, elle ne s'écrit plus ici ; trois filtres de plus.
  type Type = Evenement['type'];
  const COMBATS = new Set<Type>([
    'combat', 'rencontre_horde', 'vague', 'nid_reveille', 'vague_arretee', 'interception', 'raid_subi', 'raid_mene', 'raid_annule', 'raid_repousse',
    'train_pille', 'train_attaque', 'abandonnee_attaquee', 'interception_menee', 'interceptee', 'raid_intercepte', 'sabotage', 'demi_tour',
    'pillard_echappe', 'poursuivie', 'alerte_superviseur', 'couverture_combat', 'unites_mortes', 'nettoyage', 'desinfection',
    'frappe_menee', 'structure_frappee', 'frappe_subie', 'tir_perdu', 'couvee_frappee', 'tir_court', 'missiles_abattus', 'flotte_frappee', 'salve_arretee', 'mine_pillee', 'reconnaissance', 'observee', 'prime_defense', 'prime_bastion', 'etoile_operation',
    'bandits', 'drapeau_pris', 'drapeau_vole', 'drapeaux_perdus', 'ver_attaque',
  ]);
  const LIVRAISONS = new Set<Type>([
    'cargo', 'ravitaillement', 'prime_front', 'plein_automatique', 'vente_comptoir', 'colis_depose', 'colis_perdu', 'commande_remplie', 'depannage_mene', 'depannage_recu',
  ]);
  type Filtre = 'tout' | 'alertes' | 'combats' | 'livraisons' | 'flottes';
  const FILTRES: Filtre[] = ['tout', 'alertes', 'combats', 'livraisons', 'flottes'];
  /** Un combat de flotte est à la fois un combat et une affaire de flotte. */
  function garde(q: Evenement | null, ton: Ligne['ton']): boolean {
    if (filtre === 'tout') return true;
    if (filtre === 'alertes') return ton === 'alerte';
    if (q === null) return false;
    return filtre === 'combats' ? COMBATS.has(q.type) : filtre === 'livraisons' ? LIVRAISONS.has(q.type) : 'flotte' in q;
  }
  let filtre = $state<Filtre>('tout');

  const lignes = $derived.by((): Ligne[] => {
    const base = (vue.etat.journal ?? [])
      .filter((m) => m.quoi.type !== 'commandes_publiees')
      .map((m) => ({ q: m.quoi, l: lire(vue, m) }))
      .filter(({ q, l }) => !PLANETE.has(l.source) && garde(q, l.ton))
      .map(({ l }) => l);
    const session = jeu.journal.map(
      (m): Ligne => ({ instant: m.instant, source: '', ton: m.genre === 'erreur' ? 'alerte' : 'ok', texte: m.texte }),
    );
    return [...base, ...session.filter((l) => garde(null, l.ton))]
      .sort((a, b) => b.instant - a.instant);
  });

  const heure = new Intl.DateTimeFormat('fr-FR', { day: '2-digit', month: '2-digit', hour: '2-digit', minute: '2-digit' });
  const quand = (instant: number) => heure.format(new Date(instant * 1000));
</script>

<div class="historique">
  <nav class="retours">
    <Lien vers={CHEMIN_DOSSIER} classe="retour">
      <Icone trace={SIGNES.gauche} taille={14} />
      {t.retour}
    </Lien>
    <!-- D1432 (audit, D1) : ouvert depuis l'avant-poste, il y ramène d'un clic. -->
    <Lien vers={CHEMIN_RESUME} classe="retour">{textes.jeu.dossier.retour}</Lien>
  </nav>
  <header>
    <h1>{t.titre}</h1>
    <p>{t.texte}</p>
    <div class="filtres" role="group" aria-label={t.titre}>
      {#each FILTRES as f (f)}<button aria-pressed={filtre === f} onclick={() => (filtre = f)}>{t[f]}</button>{/each}
    </div>
  </header>

  <!-- D1448 : les rapports gardés, avec leurs gains et la marque de ceux qui n'ont pas été ouverts. -->
  {#if filtre === 'tout' || filtre === 'combats'}<Rapports {vue} tous />{/if}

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
          {#if l.salve && seRejoue(l.salve)}<button class="aller" onclick={() => l.salve && ouvrirSalve(vue, l.salve)}>{textes.jeu.raid.salve.revoir} ›</button>{/if}
        </span>
      </li>
    {:else}
      <li class="vide">{filtre === 'tout' ? t.vide : t.vide_filtre}</li>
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
  .retours {
    display: flex;
    gap: 22px;
  }
  .filtres {
    display: flex;
    flex-wrap: wrap;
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
  @media (max-width: 900px) {
    .historique {
      padding: 8px 10px 24px;
    }
    .historique :global(.retour) {
      min-height: 44px;
      font-size: 12px;
    }
    h1 {
      font-size: 36px;
      letter-spacing: 3px;
    }
    .filtres button {
      min-height: 44px;
      font-size: 12px;
      letter-spacing: 1px;
    }
    li {
      grid-template-columns: auto 1fr;
      gap: 2px 10px;
      padding: 10px 12px;
    }
    .texte,
    li:not(:has(.source)) .texte {
      grid-column: 1 / -1;
    }
    .source {
      font-size: 12px;
    }
    .texte :global(.aller),
    .coords {
      display: inline-flex;
      align-items: center;
      min-height: 44px;
      font-size: 13px;
    }
    .texte :global(.aller) {
      display: flex;
      margin-left: 0;
    }
  }
</style>
