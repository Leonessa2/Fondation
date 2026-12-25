<script lang="ts">
  import { monnaie } from '../../lib/monnaie.svelte';
  // Floresance (D985 ; Preda, 14/12, N4 : « prêt de TX à taux d'intérêt variable ; le joueur devra en contracter un
  // au tuto ; il se rembourse sur la vente de minerai ») : le prêt de départ, un prêt à la semaine (un à la fois), les
  // offres des Traders de la planète (Q12 : deux prêteurs concurrents) et les prêts en cours, remboursables à la main.
  import { api } from '../../lib/api';
  import { agir, demander, jeu } from '../../lib/base.svelte';
  import { nombre, remplir } from '../../lib/format';
  import { attente, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { Prets } from '../../types/Prets';
  import type { VueBase } from '../../types/VueBase';
  import Panneau from './circuit/Panneau.svelte';
  import Placement from './Placement.svelte';
  import { echeance } from './institutions';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.floresance;
  const r = jeu.catalogue!.capitale.prets;
  const f = $derived(vue.floresance);

  const chezFloresance = $derived(vue.etat.prets.some((p) => p.preteur.genre === 'floresance' && p.taux_pct > 0));
  const depart = $derived(!vue.etat.pret_depart);
  // D1191 (Preda, 18/12 : griser ce qu'on ne peut pas encore faire) : pendant la prise en main, seul le prêt de départ.
  const debutTuto = $derived(vue.etat.tutoriel < TUTO.LIBRE);
  /** Ce que le joueur rembourse à la main, par prêt. */
  let versements = $state<Record<number, number>>({});

  let prets = $state<Prets | null>(null);
  async function charger() {
    try {
      prets = await api.prets();
    } catch {
      prets = null;
    }
  }
  $effect(() => {
    void vue.etat.prets.length;
    void charger();
  });

  const du = (capital: number, taux: number) => Math.ceil(capital * (1 + taux / 100) - 1e-9);
  const nomPreteur = (p: (typeof vue.etat.prets)[number]) => (p.preteur.genre === 'floresance' ? t.nom : p.preteur.nom);

  async function emprunterTrader(offre: number) {
    await demander(() => api.emprunterPret({ offre }), t.emprunte);
    void charger();
  }
</script>

<!-- D1432 (A6) : les marges et le fond des autres services. -->
<div class="cadre">
<Panneau titre={t.titre} badge={remplir(t.changent, { temps: echeance(f.fin_jour - vue.maintenant) })}>
  <p class="intro">{t.aide}</p>
  {#if depart}
    <div class="depart">
      <p>{remplir(t.depart, { tx: nombre(r.depart_tx), taux: nombre(r.depart_taux_pct) })}</p>
      <button class="btn plein" class:clignote={attente() === 'pret_depart'} disabled={jeu.occupe} onclick={() => void agir({ type: 'emprunter_depart' }, t.emprunte)}>{t.prendre_depart}</button>
    </div>
  {/if}

  <!-- D1191 (Preda, 18/12) : des montants selon la taille de la colonie, au taux du jour, sans durée. -->
  <h3>{remplir(t.du_jour, { taux: nombre(f.taux_pct, 1) })}</h3>
  {#if chezFloresance}
    <p class="note">{t.un_a_la_fois}</p>
  {:else}
    <div class="durees">
      {#each f.propositions_tx as somme (somme)}
        <div class="duree">
          <b>{nombre(somme)} {monnaie.sigle}</b>
          <span class="taux">{nombre(f.taux_pct, 1)} %</span>
          <small>{remplir(t.rendre, { tx: nombre(du(somme, f.taux_pct)) })}</small>
          <button
            class="btn sm"
            disabled={jeu.occupe || debutTuto}
            onclick={() => void agir({ type: 'emprunter_floresance', montant: somme }, t.emprunte)}
          >
            {debutTuto ? t.apres_tuto : t.emprunter}
          </button>
        </div>
      {/each}
    </div>
  {/if}

  <!-- D1350 : pendant la prise en main, ni les offres des autres colons ni le remboursement à la main : le prêt de départ seul. -->
  {#if !debutTuto}
  <h3>{t.traders}</h3>
  {#if prets === null || prets.offres.filter((o) => !o.mienne).length === 0}
    <p class="note">{t.aucune_offre}</p>
  {:else}
    <table>
      <thead><tr><th>{t.preteur}</th><th>{t.montant}</th><th>{t.taux}</th><th>{t.duree}</th><th>{t.a_rendre}</th><th></th></tr></thead>
      <tbody>
        {#each prets.offres.filter((o) => !o.mienne) as o (o.id)}
          <tr>
            <td><b>{o.preteur}</b></td>
            <td class="nb" data-lib={t.montant}>{nombre(o.montant_tx)} {monnaie.sigle}</td>
            <td class="nb" data-lib={t.taux}>{nombre(o.taux_pct, 1)} %</td>
            <td class="nb" data-lib={t.duree}>{remplir(t.jours, { n: o.jours })}</td>
            <td class="nb" data-lib={t.a_rendre}>{nombre(du(o.montant_tx, o.taux_pct))} {monnaie.sigle}</td>
            <td><button class="btn sm" disabled={jeu.occupe || debutTuto} onclick={() => void emprunterTrader(o.id)}>{t.emprunter}</button></td>
          </tr>
        {/each}
      </tbody>
    </table>
  {/if}

  {/if}

  {#if !debutTuto}
  {#if vue.etat.ligue !== 'trader'}
    <h3>{textes.jeu.placement.titre}</h3>
    <Placement {vue} cote="client" />
  {/if}

  <h3>{t.en_cours}</h3>
  {#if vue.etat.prets.length === 0}
    <p class="note">{t.aucun_pret}</p>
  {:else}
    <table>
      <thead><tr><th>{t.preteur}</th><th>{t.capital}</th><th>{t.reste}</th><th>{t.echeance}</th><th>{t.rembourser}</th></tr></thead>
      <tbody>
        {#each vue.etat.prets as p, i (i)}
          {@const retard = p.echeance != null && vue.maintenant > p.echeance}
          {@const tx = Math.max(1, Math.min(p.du_tx, Math.floor(versements[i] ?? p.du_tx)))}
          <tr>
            <td><b>{nomPreteur(p)}</b> <small>{nombre(p.taux_pct, 1)} %</small></td>
            <td class="nb" data-lib={t.capital}>{nombre(p.capital_tx)} {monnaie.sigle}</td>
            <td class="nb" data-lib={t.reste}>{nombre(p.du_tx)} {monnaie.sigle}</td>
            <td class="nb" data-lib={t.echeance} class:retard>{p.echeance == null ? t.sans_echeance : retard ? t.en_retard : remplir(t.dans, { temps: echeance(p.echeance - vue.maintenant) })}</td>
            <td class="ordre">
              <input
                type="number"
                min="1"
                max={p.du_tx}
                aria-label={t.rembourser}
                value={tx}
                oninput={(e) => (versements[i] = Number((e.currentTarget as HTMLInputElement).value))}
              />
              <button
                class="btn sm"
                disabled={jeu.occupe || vue.etat.tx < tx}
                onclick={() => void agir({ type: 'rembourser', pret: i, tx }, t.rembourse)}
              >
                {t.rembourser}
              </button>
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  {/if}
  {/if}
  <p class="note">{remplir(t.note, { part: nombre(r.part_ventes_pct), credit: nombre(r.depart_part_pct), penalite: nombre(r.penalite_pct) })}</p>
</Panneau>
</div>

<style>
  .cadre {
    display: flow-root;
    margin: 0 14px 0 18px;
    padding: 16px 18px 18px;
    background: rgba(4, 10, 22, 0.9);
    border: 1px solid rgba(120, 190, 255, 0.16);
  }
  .intro {
    max-width: 90ch;
    margin: 0;
    font-size: 14px;
    line-height: 1.45;
    color: #c9dbef;
  }
  h3 {
    margin: 18px 0 8px;
    font: 600 12px var(--titre);
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: #8fe3a8;
  }
  .depart {
    display: flex;
    gap: 16px;
    align-items: center;
    justify-content: space-between;
    padding: 12px 14px;
    border: 1px solid rgba(143, 227, 168, 0.45);
    border-radius: 8px;
    background: rgba(143, 227, 168, 0.07);
  }
  .depart p {
    margin: 0;
  }

  .durees {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(160px, 1fr));
    gap: 10px;
  }
  .duree {
    display: grid;
    gap: 4px;
    padding: 10px 12px;
    background: rgba(255, 255, 255, 0.03);
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 6px;
  }
  /* D1464 : « Après la prise en main » tient dans sa carte. */
  .duree .btn {
    min-width: 0;
    white-space: normal;
  }
  .taux {
    font: 20px var(--mono);
    color: #8fe3a8;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 13px;
  }
  th {
    text-align: left;
    font: 600 11px var(--titre);
    letter-spacing: 0.06em;
    text-transform: uppercase;
    opacity: 0.7;
    padding: 6px 8px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.1);
  }
  td {
    padding: 6px 8px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.05);
  }
  .nb {
    font-family: var(--mono);
    white-space: nowrap;
  }
  .retard {
    color: #ff6b6b;
  }
  .ordre {
    display: flex;
    gap: 6px;
    align-items: center;
  }
  input {
    width: 90px;
    font: 13px var(--mono);
    color: inherit;
    background: rgba(0, 0, 0, 0.3);
    border: 1px solid rgba(255, 255, 255, 0.15);
    border-radius: 4px;
    padding: 4px 6px;
  }
  .note {
    margin-top: 10px;
    font-size: 12px;
    opacity: 0.75;
  }
  @media (max-width: 900px) {
    .cadre {
      margin: 0 12px;
      padding: 14px 12px;
    }
    .depart {
      flex-direction: column;
      align-items: stretch;
    }
    .durees {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
    /* Chaque prêt s'empile : son nom, puis chaque valeur avec son libellé. */
    table,
    tbody,
    tr,
    td {
      display: block;
    }
    thead {
      display: none;
    }
    tr {
      padding: 10px 0;
      border-top: 1px solid rgba(255, 255, 255, 0.12);
    }
    td {
      padding: 4px 0;
      border: 0;
    }
    td[data-lib] {
      display: flex;
      justify-content: space-between;
      gap: 12px;
    }
    td[data-lib]::before {
      content: attr(data-lib);
      color: #8fb0d3;
      font-family: var(--corps);
    }
    td.ordre {
      display: flex;
    }
    td small,
    .cadre :global(.badge) {
      font-size: 12px;
    }
    td .btn {
      flex: 1;
      width: 100%;
    }
    input {
      width: 120px;
      height: 44px;
      box-sizing: border-box;
      font-size: 16px;
    }
  }
</style>
