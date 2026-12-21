<script lang="ts">
  // D1412 (Preda, 21/12 : « oui, continue ») : les gestes du Gouvernement depuis sa page, sur la planète choisie : un
  // bastion ou une structure à Chantier, et ce que leurs pages montrent (Enceinte, Chantier, Caserne, Dépôt). Les pages
  // des bastions et des structures ne montrent que la planète de la base ; ici, chaque planète qu'il mène. D1432 (audit,
  // O5) : ouvert sur la ligne du lieu, par son bouton « Gérer » ; plus de liste déroulante de tous les lieux.
  import { gererBastion, jeu } from '../../lib/base.svelte';
  import { nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { ChantierEtat } from '../../types/ChantierEtat';
  import type { GesteBastion } from '../../types/GesteBastion';
  import type { GestionStructure } from '../../types/GestionStructure';
  import type { RapportGouvernement } from '../../types/RapportGouvernement';
  import type { VueBase } from '../../types/VueBase';
  import GererVille from './GererVille.svelte';
  import GestesEntrepot from './GestesEntrepot.svelte';
  import GestionChantier from './GestionChantier.svelte';

  let {
    vue,
    planete,
    rapport,
    choix,
    chantiers,
    onrendu,
    onfait,
    onstock,
  }: {
    vue: VueBase;
    planete: string;
    rapport: RapportGouvernement;
    /** Ce qu'on gère : `bastion:<rang>`, ou l'id d'une structure. */
    choix: string;
    chantiers: ChantierEtat[];
    /** Le Chantier du lieu après un geste. */
    onrendu: (r: { gestion: GestionStructure; robots: number }) => void;
    onfait: () => void;
    /** Après un transfert : les stocks sont à relire. */
    onstock: () => void;
  } = $props();

  const t = textes.jeu.gouvernement.main;
  const tg = textes.jeu.gestion_etat;

  const tenus = $derived(new Set(rapport.gerees.map((g) => g.id)));
  const bastion = $derived(choix.startsWith('bastion:') ? (rapport.bastions.find((b) => !b.tombe && `bastion:${b.rang}` === choix) ?? null) : null);
  const structure = $derived(choix.startsWith('bastion:') ? null : (chantiers.find((c) => c.id === choix) ?? null));
  const ville = $derived(choix === 'capitale' || choix.startsWith('metropole:'));

  const lignes = $derived(
    bastion
      ? ([
          { nom: t.tourelles, sorte: 'tourelles', n: bastion.tourelles, depot: bastion.gestion.reserve_tourelles ?? 0, poser: 'poser_tourelles', retirer: 'retirer_tourelles' },
          { nom: t.robots, sorte: 'robots', n: bastion.robots, depot: bastion.gestion.reserve_robots ?? 0, poser: 'affecter_robots', retirer: 'retirer_robots' },
          { nom: t.escouades, sorte: 'escouades', n: bastion.escouades, depot: bastion.gestion.reserve_escouades ?? 0, poser: 'affecter_escouades', retirer: 'retirer_escouades' },
        ] as const)
      : [],
  );
  async function geste(g: GesteBastion, message: string) {
    if (bastion && (await gererBastion(bastion.rang, g, message, planete))) onfait();
  }
  function rendu(r: { gestion: GestionStructure; robots: number }) {
    onrendu(r);
    onfait();
  }
</script>

<div class="gerer-lieu">
  {#if bastion}
    <div class="qui" class:tenu={tenus.has(choix)}>
      <span>
        <b>{tenus.has(choix) ? remplir(tg.gere_par, { nom: bastion.gestion.gerant ?? '' }) : tg.automatique}</b>
        <small>{tenus.has(choix) ? tg.gere_texte : tg.automatique_texte}</small>
        {#if !tenus.has(choix)}<small>{tg.prendre_effet}</small>{/if}
      </span>
      {#if tenus.has(choix)}
        <button class="btn sm ghost" disabled={jeu.occupe} onclick={() => geste({ geste: 'rendre_automatique' }, tg.rendu)}>{tg.rendre}</button>
      {:else}
        <button class="btn sm" disabled={jeu.occupe} onclick={() => geste({ geste: 'prendre_en_charge' }, tg.pris)}>{tg.prendre}</button>
      {/if}
    </div>
    <ul>
      {#each lignes as l (l.nom)}
        <li>
          <span>{l.nom}</span>
          <span class="n">{remplir(t.en_place, { n: nombre(Math.floor(l.n)) })}{#if l.depot > 0}{' · '}<em>{remplir(tg.au_depot_n, { n: nombre(l.depot) })}</em>{/if}</span>
          <span class="gestes">
            <GestesEntrepot
              sorte={l.sorte}
              enPlace={l.n}
              auDepot={l.depot}
              onrenvoyer={() => geste({ geste: l.retirer, nombre: 1 }, tg.au_depot)}
              oninstaller={() => geste({ geste: l.poser, nombre: 1 }, tg.installe)}
            />
          </span>
        </li>
      {/each}
    </ul>
  {:else if structure}
    {#key choix}
      <GestionChantier {vue} id={choix} chantier={structure} {planete} onrendu={rendu} />
      {#if ville}
        <GererVille id={choix} chantier={structure} partie="enceinte" {planete} onrendu={rendu} />
        <GererVille id={choix} chantier={structure} partie="caserne" {planete} onrendu={rendu} />
        <GererVille
          id={choix}
          chantier={structure}
          partie="depot"
          {planete}
          onrendu={rendu}
          capitale={chantiers.find((c) => c.id === 'capitale') ?? null}
          {onstock}
        />
      {/if}
    {/key}
  {/if}
</div>

<style>
  .gerer-lieu {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 8px 10px 12px;
    border: 1px solid rgba(67, 209, 255, 0.35);
    background: rgba(4, 10, 22, 0.7);
    text-align: left;
  }
  .qui {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px 16px;
    padding: 8px 10px;
    border: 1px solid rgba(120, 190, 255, 0.16);
  }
  .qui.tenu {
    border-color: #ffb347;
  }
  .qui > span {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .qui b {
    font: 700 12px var(--titre);
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: #e8f3ff;
  }
  .qui small {
    font-size: 12px;
    color: #8fb0d3;
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: grid;
    grid-template-columns: minmax(120px, 1fr) minmax(160px, 1fr) auto;
    align-items: center;
    gap: 6px 16px;
    padding: 6px 0;
    border-bottom: 1px solid rgba(120, 190, 255, 0.1);
    font-size: 14px;
    color: #e8f3ff;
  }
  .n {
    font-variant-numeric: tabular-nums;
  }
  em {
    font-style: normal;
    color: #ffb347;
  }
  .gestes {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  @media (max-width: 760px) {
    li {
      grid-template-columns: 1fr 1fr;
    }
    .gestes {
      grid-column: 1 / -1;
    }
    .qui .btn {
      height: 44px;
    }
  }
</style>
