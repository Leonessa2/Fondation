<script lang="ts">
  // D1768 (Preda, 25/12 : « TX doit m'amener sur ma page historique transaction ») : le relevé des TX, le plus récent d'abord.
  import { nomObjet } from '../../lib/base.svelte';
  import { CHEMIN_DOSSIER, CHEMIN_RESUME } from '../../lib/ecrans';
  import { nombre, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import Lien from '../../lib/Lien.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();
  const t = textes.jeu.transactions;
  const motifs: Record<string, string> = t.motifs;
  const batiments: Record<string, { nom: string }> = textes.jeu.batiments;

  // D2034 : les primes que le Trésor, à court, paiera dès qu'il le pourra.
  const dues = $derived(Object.values(vue.etat.primes_dues ?? {}).reduce((a, b) => a + b, 0));

  type Filtre = 'tout' | 'gains' | 'depenses';
  const FILTRES: Filtre[] = ['tout', 'gains', 'depenses'];
  let filtre = $state<Filtre>('tout');
  const lignes = $derived(
    [...(vue.etat.transactions ?? [])].reverse().filter((l) => filtre === 'tout' || (filtre === 'gains') === l.tx > 0),
  );
  const heure = new Intl.DateTimeFormat('fr-FR', { day: '2-digit', month: '2-digit', hour: '2-digit', minute: '2-digit' });
</script>

<div class="transactions">
  <nav class="retours">
    <Lien vers={CHEMIN_DOSSIER} classe="retour"><Icone trace={SIGNES.gauche} taille={14} />{textes.jeu.historique.retour}</Lien>
    <Lien vers={CHEMIN_RESUME} classe="retour">{textes.jeu.dossier.retour}</Lien>
  </nav>
  <header>
    <h1>{t.titre}</h1>
    <p class="solde">{nombre(vue.etat.tx)} TX</p>
    {#if dues > 0}<p class="dues">{remplir(t.dues, { tx: nombre(dues) })}</p>{/if}
    <div class="filtres" role="group" aria-label={t.titre}>
      {#each FILTRES as f (f)}<button aria-pressed={filtre === f} onclick={() => (filtre = f)}>{t[f]}</button>{/each}
    </div>
  </header>

  {#if lignes.length === 0}
    <p class="vide">{t.vide}</p>
  {:else}
    <table>
      <thead><tr><th>{t.date}</th><th>{t.motif}</th><th class="n">{t.montant}</th><th class="n">{t.solde}</th></tr></thead>
      <tbody>
        {#each lignes as l, i (i)}
          <tr>
            <td class="quand">{heure.format(new Date(l.instant * 1000))}</td>
            <td>{motifs[l.motif] ?? motifs.divers}{#if l.objet}<small>{' · '}{batiments[l.objet]?.nom ?? nomObjet(l.objet)}</small>{/if}</td>
            <td class="n" class:gain={l.tx > 0} class:perte={l.tx < 0}>{l.tx > 0 ? '+' : '−'}{nombre(Math.abs(l.tx))}</td>
            <td class="n">{nombre(l.solde)}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  {/if}
</div>

<style>
  .transactions {
    display: flex;
    flex-direction: column;
    gap: 14px;
    max-width: 980px;
    padding: 18px 22px 40px;
  }
  .retours {
    display: flex;
    gap: 22px;
  }
  .transactions :global(.retour) {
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
  .solde {
    margin: 8px 0 12px;
    color: #f0b429;
    font: 700 20px var(--mono);
  }
  .dues {
    margin: -6px 0 12px;
    color: #8fb0d3;
    font: 600 13px var(--texte);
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
  table {
    width: 100%;
    border-collapse: collapse;
    background: rgba(4, 10, 22, 0.74);
    border: 1px solid rgba(120, 190, 255, 0.15);
    color: #dfe8f5;
    font-size: 13px;
  }
  th {
    padding: 8px 14px;
    color: #8fb0d3;
    font: 700 11px var(--titre);
    letter-spacing: 1.5px;
    text-align: left;
    text-transform: uppercase;
  }
  td {
    padding: 8px 14px;
    border-top: 1px solid rgba(120, 190, 255, 0.08);
  }
  small {
    color: #9fb6cf;
    font-size: 13px;
  }
  .quand {
    color: #8fb0d3;
    font: 12px var(--mono);
    white-space: nowrap;
  }
  th.n,
  td.n {
    text-align: right;
    white-space: nowrap;
  }
  td.n {
    font: 13px var(--mono);
  }
  .gain {
    color: #5fe0a0;
  }
  .perte {
    color: #ff9d8a;
  }
  .vide {
    padding: 12px 14px;
    border: 1px solid rgba(120, 190, 255, 0.15);
    background: rgba(4, 10, 22, 0.74);
    color: #8fa6c0;
  }
  @media (max-width: 640px) {
    .transactions {
      padding: 12px 12px 24px;
    }
    h1 {
      font-size: 32px;
    }
    .filtres button {
      min-height: 44px;
    }
    th,
    td {
      padding: 8px;
    }
  }
</style>
