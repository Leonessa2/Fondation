<script lang="ts">
  // Ce que les compagnies demandent à un atelier, en une ligne : la commande spéciale de la semaine (D1636) et leurs
  // commandes (D1616). Chacune se déplie d'un clic ; ce qui est prêt se livre d'ici. La liste des produits et « Fabriquer »
  // passent avant (audit des pages PC, 24/12).
  import { agir, enStock, jeu, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { duree, nombre, remplir } from '../../lib/format';
  import { monnaie } from '../../lib/monnaie.svelte';
  import { specialeDe } from '../../lib/speciales';
  import textes from '../../textes/fr.json';
  import type { CommandeJour } from '../../types/CommandeJour';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { VueBase } from '../../types/VueBase';
  import CommandeSpeciale from './CommandeSpeciale.svelte';
  import CommandesClients from './CommandesClients.svelte';
  import EtoilesMontage from './EtoilesMontage.svelte';

  let { vue, batiment }: { vue: VueBase; batiment: IdBatiment } = $props();

  const t = textes.jeu.commandes_worker;
  const ts = textes.jeu.speciales;
  const s = $derived(specialeDe(jeu.catalogue!, vue, batiment));
  const attendues = $derived((vue.etat.commandes_jour?.liste ?? []).filter((c) => !c.livree));
  const pretes = $derived(attendues.filter((c) => enStock(c.objet) + 1e-6 >= c.quantite));
  let ouverte = $state<'speciale' | 'clients' | null>(null);
  const ouvrir = (x: 'speciale' | 'clients') => (ouverte = ouverte === x ? null : x);

  /** Ce qui sera payé, la taxe de la vente retirée. */
  const net = (c: CommandeJour) => c.prix_tx - Math.floor((c.prix_tx * jeu.catalogue!.metropole.regles.taxe_pct) / 100);
  function livrer(c: CommandeJour) {
    const lot = c.lot ? ` + ${quantiteCourte(c.lot.objet, c.lot.quantite)} ${nomObjet(c.lot.objet)}` : '';
    void agir({ type: 'livrer_commande_jour', objet: c.objet }, remplir(t.livree, { nom: nomObjet(c.objet), gain: `${nombre(net(c))} ${monnaie.sigle}${lot}` }));
  }
</script>

{#if s || attendues.length > 0}
  <div class="demandes">
    {#if s}
      <button class="demande or" class:finie={s.ouverte.etoiles === 3} aria-expanded={ouverte === 'speciale'} onclick={() => ouvrir('speciale')}>
        <b>{ts.titre}</b>
        <span>{nomObjet(s.sortie)}</span>
        <EtoilesMontage n={s.ouverte.etoiles} taille={12} />
        <span class="mono">{duree(Math.max(0, s.ouverte.fin - vue.maintenant))}</span>
        <i aria-hidden="true">{ouverte === 'speciale' ? '▴' : '▾'}</i>
      </button>
    {/if}
    {#if attendues.length > 0}
      <button class="demande" aria-expanded={ouverte === 'clients'} onclick={() => ouvrir('clients')}>
        <b>{t.titre}</b>
        <span class="mono">{attendues.length}</span>
        <i aria-hidden="true">{ouverte === 'clients' ? '▴' : '▾'}</i>
      </button>
      {#if ouverte !== 'clients'}
        {#each pretes as c (c.rang)}
          <button class="btn sm" disabled={jeu.occupe} onclick={() => livrer(c)}>{t.livrer} {nombre(c.quantite)} × {nomObjet(c.objet)} · {nombre(net(c))} {monnaie.sigle}</button>
        {/each}
      {/if}
    {/if}
  </div>
  {#if ouverte === 'speciale'}<CommandeSpeciale {vue} {batiment} />{:else if ouverte === 'clients'}<CommandesClients {vue} />{/if}
{/if}

<style>
  .demandes {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  .demande {
    display: inline-flex;
    align-items: center;
    gap: 10px;
    min-height: 34px;
    padding: 0 12px;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: rgba(4, 10, 22, 0.6);
    color: #c9dbef;
    font: 13px var(--corps);
    cursor: pointer;
  }
  .demande:hover,
  .demande[aria-expanded='true'] {
    border-color: rgba(67, 209, 255, 0.6);
  }
  .demande b {
    font-weight: 600;
    color: #e8f3ff;
  }
  .demande.or {
    border-color: rgba(255, 207, 122, 0.45);
    background: rgba(62, 44, 12, 0.55);
  }
  .demande.or:hover,
  .demande.or[aria-expanded='true'] {
    border-color: #ffcf7a;
  }
  .demande.or b {
    color: #ffcf7a;
  }
  .demande.finie {
    opacity: 0.65;
  }
  .demande i {
    font-style: normal;
    color: #8fb0d3;
  }
  .mono {
    font-family: var(--mono);
  }
  :global(.fd.etroit) :is(.demande, .btn) {
    min-height: 44px;
  }
</style>
