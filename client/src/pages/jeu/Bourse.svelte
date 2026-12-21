<script lang="ts">
  import { monnaie, nomMonnaie } from '../../lib/monnaie.svelte';
  // La Bourse des Traders (D983), en sous-pages (D996 ; Preda : « il faut améliorer le bâtiment Bourse avec des
  // sous-pages car sinon trop compliqué, il faut pouvoir voir les graphiques des compagnies ainsi qu'un historique des
  // actions entreprises ») : Marché, Compagnie (graphique et ordre), Portefeuille, Historique, Prêts, Change. Les cours
  // et les courbes viennent du moteur (vue.bourse, serieBourse), les mêmes partout.
  import { api } from '../../lib/api';
  import { agir, demander, jeu, serieBourse } from '../../lib/base.svelte';
  import { nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { GesteBourse } from '../../types/GesteBourse';
  import type { Prets } from '../../types/Prets';
  import type { VueBase } from '../../types/VueBase';
  import Panneau from './circuit/Panneau.svelte';
  import Change from './Change.svelte';
  import Courbe from './Courbe.svelte';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.bourse;
  const planetes: Record<string, string> = textes.jeu.planetes;
  const compagnies: Record<string, { nom: string }> = textes.jeu.compagnies;
  const nomCompagnie = (id: string) => compagnies[id]?.nom ?? id;
  const nomPlanete = (id: string) => planetes[id] ?? id;

  type Onglet = 'marche' | 'compagnie' | 'portefeuille' | 'historique' | 'prets' | 'change';
  const ONGLETS: Onglet[] = ['portefeuille', 'marche', 'compagnie', 'historique', 'prets', 'change'];
  // B-BOU (D1432) : un colon qui a des actions arrive sur les siennes.
  // svelte-ignore state_referenced_locally
  let onglet = $state<Onglet>(Object.keys(vue.etat.portefeuille).length > 0 ? 'portefeuille' : 'marche');

  const PERIODES = [
    { id: 'j1', s: 86_400 },
    { id: 'j7', s: 7 * 86_400 },
    { id: 'j30', s: 30 * 86_400 },
  ] as const;
  let periode = $state<(typeof PERIODES)[number]['id']>('j1');
  const dureePeriode = $derived(PERIODES.find((p) => p.id === periode)?.s ?? 86_400);
  const nomPeriode = $derived((t.periodes as Record<string, string>)[periode] ?? periode);

  const bourse = $derived(vue.bourse ?? null);
  const listees = $derived(bourse?.planetes ?? []);
  let choisie = $state('');
  const planete = $derived(listees.includes(choisie) ? choisie : (listees[0] ?? ''));
  const lignes = $derived(bourse?.cours.filter((c) => c.planete === planete) ?? []);
  let compagnieChoisie = $state('');
  const compagnie = $derived(lignes.some((c) => c.compagnie === compagnieChoisie) ? compagnieChoisie : (lignes[0]?.compagnie ?? ''));
  const coursChoisi = $derived(lignes.find((c) => c.compagnie === compagnie) ?? null);
  /** Le nombre d'actions de chaque ordre, par compagnie. */
  let quantites = $state<Record<string, number>>({});

  // Les courbes suivent l'heure du jeu (une nouvelle vue, une courbe à jour).
  const courbeIndice = $derived.by(() => {
    void vue.maintenant;
    return planete ? serieBourse(planete, '', dureePeriode) : [];
  });
  const courbeCompagnie = $derived.by(() => {
    void vue.maintenant;
    return planete && compagnie ? serieBourse(planete, compagnie, dureePeriode) : [];
  });

  function signe(pct: number): string {
    return `${pct >= 0 ? '+' : ''}${nombre(pct, 2)} %`;
  }
  // D987 : les actions d'une autre planète se paient dans sa monnaie.
  const etrangere = $derived(planete !== vue.etat.planete);
  const caisse = $derived(etrangere ? (vue.etat.devises[planete] ?? 0) : vue.etat.tx);
  const unite = $derived(nomMonnaie(planete));
  function position(compagnie: string) {
    return vue.etat.portefeuille[`${planete}:${compagnie}`] ?? null;
  }
  function quantite(compagnie: string): number {
    return Math.max(1, Math.floor(quantites[compagnie] ?? 10));
  }
  function ouvrir(c: string) {
    compagnieChoisie = c;
    onglet = 'compagnie';
  }

  // Le portefeuille, toutes planètes.
  const positions = $derived(
    Object.entries(vue.etat.portefeuille).map(([cle, p]) => {
      const [pl, co] = cle.split(':');
      const prix = bourse?.cours.find((c) => c.planete === pl && c.compagnie === co)?.prix ?? 0;
      return { cle, planete: pl, compagnie: co, nombre: p.nombre, cout: p.cout_tx, valeur: p.nombre * prix };
    }),
  );

  // L'historique, le plus récent d'abord.
  const historique = $derived([...(vue.etat.historique_bourse ?? [])].reverse());
  const date = (s: number) =>
    new Date(s * 1000).toLocaleString('fr-FR', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' });
  function detail(g: GesteBourse): string {
    const h = t.historique;
    switch (g.genre) {
      case 'achat':
      case 'vente':
        return remplir(h.ordre, { n: nombre(g.nombre), nom: nomCompagnie(g.compagnie), planete: nomPlanete(g.planete), prix: nombre(g.prix, 2) });
      case 'pret_offert':
        return remplir(h.offre, { taux: nombre(g.taux_pct ?? 0, 1), jours: g.jours ?? 0 });
      case 'change':
        return remplir(h.change, { de: nomMonnaie(g.planete), recu: nombre(g.nombre), vers: nomMonnaie(g.compagnie) });
      default:
        return '';
    }
  }
  const sortant = (g: GesteBourse) => g.genre === 'achat' || g.genre === 'pret_offert' || g.genre === 'change';
  const uniteGeste = (g: GesteBourse) => (['change', 'achat', 'vente'].includes(g.genre) ? nomMonnaie(g.planete) : monnaie.sigle);

  // D985 : le Trader prête ses TX ; ses offres paraissent chez Floresance.
  const tp = textes.jeu.prets_trader;
  const rp = jeu.catalogue!.capitale.prets;
  let prets = $state<Prets | null>(null);
  async function chargerPrets() {
    try {
      prets = await api.prets();
    } catch {
      prets = null;
    }
  }
  $effect(() => {
    void chargerPrets();
  });
  const miennes = $derived(prets?.offres.filter((o) => o.mienne) ?? []);
  let offre = $state({ montant: 5000, taux: 10, jours: 7 });
  /** D1447 : la prime d'assurance du prêt proposé (comme le moteur). */
  const prime = $derived(Math.ceil((Math.max(0, offre.montant || 0) * rp.assurance_pct) / 100 - 1e-9));
  async function offrir() {
    const demande = { montant_tx: Math.floor(offre.montant), taux_pct: offre.taux, jours: Math.floor(offre.jours) };
    await demander(() => api.offrirPret(demande), tp.offert);
    void chargerPrets();
  }
  async function retirer(id: number) {
    await demander(() => api.retirerPret({ offre: id }), tp.retire);
    void chargerPrets();
  }

  function ordre(achat: boolean, compagnie: string) {
    const n = quantite(compagnie);
    void agir(
      { type: achat ? 'acheter_actions' : 'vendre_actions', planete, compagnie, nombre: n },
      remplir(achat ? t.achete : t.vendu, { n, nom: nomCompagnie(compagnie) }),
    );
  }
</script>

{#snippet periodes()}
  <div class="periodes" role="group" aria-label={t.periode}>
    {#each PERIODES as p (p.id)}
      <button class="btn sm ghost" class:choisi={p.id === periode} aria-pressed={p.id === periode} onclick={() => (periode = p.id)}>
        {(t.periodes as Record<string, string>)[p.id]}
      </button>
    {/each}
  </div>
{/snippet}

{#snippet indices()}
  <div class="planetes" role="tablist">
    {#each listees as p (p)}
      {@const variation = bourse?.variations_indices[p] ?? 0}
      <button role="tab" aria-selected={p === planete} class="indice" class:choisi={p === planete} onclick={() => (choisie = p)}>
        <span>{remplir(t.indice, { planete: nomPlanete(p) })}</span>
        <b>{nombre(bourse?.indices[p] ?? 0, 1)}</b>
        <em class:hausse={variation >= 0} class:baisse={variation < 0}>{signe(variation)}</em>
      </button>
    {/each}
  </div>
{/snippet}

{#if bourse}
  <Panneau titre={t.titre} badge={remplir(t.frais, { pct: nombre(bourse.frais_pct, 2) })} droite={t.aide}>
    <div class="onglets" role="tablist" aria-label={t.titre}>
      {#each ONGLETS as o (o)}
        <button role="tab" aria-selected={o === onglet} class:choisi={o === onglet} onclick={() => (onglet = o)}>
          {(t.onglets as Record<string, string>)[o]}
        </button>
      {/each}
    </div>

    {#if onglet === 'marche'}
      {@render indices()}
      <table>
        <thead>
          <tr><th>{t.compagnie}</th><th>{t.cours}</th><th>{t.jour}</th><th>{t.detenues}</th><th></th></tr>
        </thead>
        <tbody>
          {#each lignes as c (c.compagnie)}
            {@const p = position(c.compagnie)}
            <tr class="cliquable" onclick={() => ouvrir(c.compagnie)}>
              <td><b>{nomCompagnie(c.compagnie)}</b></td>
              <td class="nb">{nombre(c.prix, 2)} {unite}</td>
              <td class="nb" class:hausse={c.variation_pct >= 0} class:baisse={c.variation_pct < 0}>{signe(c.variation_pct)}</td>
              <td class="nb">{p ? nombre(p.nombre) : '—'}</td>
              <td><button class="btn sm ghost" onclick={(e) => { e.stopPropagation(); ouvrir(c.compagnie); }}>{t.voir}</button></td>
            </tr>
          {/each}
        </tbody>
      </table>
      <div class="tete">
        <h4>{remplir(t.courbe_indice, { planete: nomPlanete(planete), periode: nomPeriode })}</h4>
        {@render periodes()}
      </div>
      <Courbe points={courbeIndice} />
      <p class="note">{t.note_marche}</p>
    {:else if onglet === 'compagnie'}
      {@render indices()}
      <div class="compagnies" role="tablist">
        {#each lignes as c (c.compagnie)}
          <button role="tab" aria-selected={c.compagnie === compagnie} class="btn sm ghost" class:choisi={c.compagnie === compagnie} onclick={() => (compagnieChoisie = c.compagnie)}>
            {nomCompagnie(c.compagnie)}
          </button>
        {/each}
      </div>
      {#if coursChoisi}
        {@const p = position(compagnie)}
        {@const valeur = p ? p.nombre * coursChoisi.prix : 0}
        <div class="tete">
          <h4>{remplir(t.courbe_compagnie, { nom: nomCompagnie(compagnie), planete: nomPlanete(planete), periode: nomPeriode })}</h4>
          <span><b>{nombre(coursChoisi.prix, 2)}</b> {unite} <em class:hausse={coursChoisi.variation_pct >= 0} class:baisse={coursChoisi.variation_pct < 0}>{signe(coursChoisi.variation_pct)} · {t.jour}</em></span>
        </div>
        <div class="chiffres">
          <span><small>{t.detenues}</small><b>{p ? nombre(p.nombre) : '—'}</b></span>
          <span><small>{t.paye}</small><b>{p ? `${nombre(p.cout_tx)} ${unite}` : '—'}</b></span>
          <span><small>{t.valeur}</small><b>{p ? `${nombre(valeur)} ${unite}` : '—'}</b></span>
          {#if p}<span><small>{t.gain}</small><b class:hausse={valeur >= p.cout_tx} class:baisse={valeur < p.cout_tx}>{signe((valeur / Math.max(1, p.cout_tx) - 1) * 100)}</b></span>{/if}
        </div>
        <div class="ordre grand">
          <input
            type="number"
            min="1"
            step="1"
            aria-label={t.nombre}
            value={quantite(compagnie)}
            oninput={(e) => (quantites[compagnie] = Number((e.currentTarget as HTMLInputElement).value))}
          />
          <button class="btn sm" disabled={jeu.occupe || caisse < coursChoisi.prix * quantite(compagnie)} onclick={() => ordre(true, compagnie)}>
            {remplir(t.acheter_pour, { tx: nombre(Math.ceil(coursChoisi.prix * quantite(compagnie) * (1 + bourse.frais_pct / 100))), unite })}
          </button>
          <button class="btn sm" disabled={jeu.occupe || !p || p.nombre < quantite(compagnie)} onclick={() => ordre(false, compagnie)}>
            {remplir(t.vendre_pour, { tx: nombre(Math.floor(coursChoisi.prix * quantite(compagnie) * (1 - bourse.frais_pct / 100))), unite })}
          </button>
        </div>
        {#if etrangere}<p class="note">{remplir(t.caisse_etrangere, { tx: nombre(caisse), unite })}</p>{/if}
        {@render periodes()}
        <Courbe points={courbeCompagnie} {unite} />
        <p class="note">{t.note}</p>
      {/if}
    {:else if onglet === 'portefeuille'}
      {#if positions.length === 0}
        <p class="note">{t.portefeuille_vide}</p>
      {:else}
        <table>
          <thead>
            <tr><th>{t.compagnie}</th><th>{t.planete}</th><th>{t.detenues}</th><th>{t.paye}</th><th>{t.valeur}</th><th>{t.gain}</th></tr>
          </thead>
          <tbody>
            {#each positions as p (p.cle)}
              <tr class="cliquable" onclick={() => { choisie = p.planete; ouvrir(p.compagnie); }}>
                <td><b>{nomCompagnie(p.compagnie)}</b></td>
                <td>{nomPlanete(p.planete)}</td>
                <td class="nb">{nombre(p.nombre)}</td>
                <td class="nb">{nombre(p.cout)} {nomMonnaie(p.planete)}</td>
                <td class="nb">{nombre(p.valeur)} {nomMonnaie(p.planete)}</td>
                <td class="nb" class:hausse={p.valeur >= p.cout} class:baisse={p.valeur < p.cout}>
                  {p.valeur - p.cout >= 0 ? '+' : ''}{nombre(p.valeur - p.cout)} {nomMonnaie(p.planete)}
                  <small>{signe((p.valeur / Math.max(1, p.cout) - 1) * 100)}</small>
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
        <p class="note">{t.note_portefeuille}</p>
      {/if}
    {:else if onglet === 'historique'}
      {#if historique.length === 0}
        <p class="note">{t.historique.vide}</p>
      {:else}
        <table>
          <thead>
            <tr><th>{t.historique.date}</th><th>{t.historique.geste}</th><th>{t.historique.detail}</th><th>{t.historique.montant}</th><th>{t.historique.frais}</th><th>{t.gain}</th></tr>
          </thead>
          <tbody>
            {#each historique as g, i (i)}
              <tr>
                <td class="nb">{date(g.le)}</td>
                <td><b>{(t.historique.genres as Record<string, string>)[g.genre] ?? g.genre}</b></td>
                <td>{detail(g)}</td>
                <td class="nb" class:baisse={sortant(g)} class:hausse={!sortant(g)}>{sortant(g) ? '−' : '+'}{nombre(g.montant_tx)} {uniteGeste(g)}</td>
                <td class="nb">{g.frais_tx ? `${nombre(g.frais_tx)} ${uniteGeste(g)}` : '—'}</td>
                <td class="nb" class:hausse={(g.gain_tx ?? 0) >= 0} class:baisse={(g.gain_tx ?? 0) < 0}>
                  {g.gain_tx != null ? `${g.gain_tx >= 0 ? '+' : ''}${nombre(g.gain_tx)} ${uniteGeste(g)}` : '—'}
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
        <p class="note">{remplir(t.historique.note, { n: jeu.catalogue!.ligues.bourse.historique_max })}</p>
      {/if}
    {:else if onglet === 'prets'}
      <p class="note">{tp.aide}</p>
      <div class="offre">
        <label>{tp.montant} <input type="number" min="1" max={rp.trader_montant_max_tx} step="100" bind:value={offre.montant} /></label>
        <label>{tp.taux} <input type="number" min={rp.trader_taux_min_pct} max={rp.trader_taux_max_pct} step="0.5" bind:value={offre.taux} /></label>
        <label>{tp.jours} <input type="number" min="1" max={rp.trader_jours_max} step="1" bind:value={offre.jours} /></label>
        <button
          class="btn sm"
          disabled={jeu.occupe || miennes.length >= rp.trader_offres_max || vue.etat.tx < offre.montant + prime || offre.taux < rp.trader_taux_min_pct}
          onclick={() => void offrir()}
        >
          {tp.offrir}
        </button>
      </div>
      <!-- D1447 : la prime d'assurance, payée avec le prêt. -->
      <p class="note">{remplir(tp.total, { total: nombre(offre.montant + prime), prime: nombre(prime), pct: nombre(rp.assurance_pct, 1) })}</p>
      <h4>{tp.mes_offres} · {remplir(tp.offres, { n: miennes.length, max: rp.trader_offres_max })}</h4>
      {#if miennes.length === 0}
        <p class="note">{tp.aucune}</p>
      {:else}
        <ul class="liste">
          {#each miennes as o (o.id)}
            <li>
              {remplir(tp.ligne, { montant: nombre(o.montant_tx), taux: nombre(o.taux_pct, 1), jours: o.jours })}
              <button class="btn sm" disabled={jeu.occupe} onclick={() => void retirer(o.id)}>{tp.retirer}</button>
            </li>
          {/each}
        </ul>
      {/if}
      {#if prets && prets.accordes.length > 0}
        <h4>{tp.accordes}</h4>
        <table>
          <thead><tr><th>{tp.emprunteur}</th><th>{tp.montant}</th><th>{tp.taux}</th><th>{tp.verse}</th><th>{tp.assure}</th></tr></thead>
          <tbody>
            {#each prets.accordes as a, i (i)}
              <tr>
                <td><b>{a.emprunteur}</b></td>
                <td class="nb">{nombre(a.montant_tx)} {monnaie.sigle}</td>
                <td class="nb">{nombre(a.taux_pct, 1)} %</td>
                <td class="nb">{nombre(a.verse_tx)} {monnaie.sigle}</td>
                <td class="nb">{a.assure_tx ? `${nombre(a.assure_tx)} ${monnaie.sigle}` : '—'}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      {/if}
    {:else if onglet === 'change'}
      {#if vue.change.frais_bourse_pct != null}<Change {vue} bourse />{:else}<p class="note">{t.change_ferme}</p>{/if}
    {/if}
  </Panneau>
{/if}

<style>
  .planetes {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-bottom: 12px;
  }
  .indice {
    display: grid;
    gap: 2px;
    min-width: 140px;
    padding: 8px 12px;
    text-align: left;
    color: inherit;
    background: rgba(255, 255, 255, 0.03);
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 6px;
    cursor: pointer;
  }
  .indice.choisi {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.08);
  }
  .indice span {
    font: 600 11px var(--titre);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    opacity: 0.75;
  }
  .indice b {
    font: 18px var(--mono);
  }
  .indice em {
    font: normal 12px var(--mono);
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
  .nb small {
    display: block;
    font-size: 11px;
  }
  .hausse {
    color: #5be49b;
  }
  .baisse {
    color: #ff6b6b;
  }
  .ordre {
    display: flex;
    gap: 6px;
    align-items: center;
  }
  .ordre input {
    width: 64px;
    font: 13px var(--mono);
    color: inherit;
    background: rgba(0, 0, 0, 0.3);
    border: 1px solid rgba(255, 255, 255, 0.15);
    border-radius: 4px;
    padding: 4px 6px;
  }
  .offre {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
    align-items: center;
    font-size: 13px;
  }
  .offre input {
    width: 90px;
    margin-left: 4px;
    font: 13px var(--mono);
    color: inherit;
    background: rgba(0, 0, 0, 0.3);
    border: 1px solid rgba(255, 255, 255, 0.15);
    border-radius: 4px;
    padding: 4px 6px;
  }
  h4 {
    margin: 14px 0 6px;
    font: 600 11px var(--titre);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    opacity: 0.75;
  }
  .liste {
    display: grid;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .liste li {
    display: flex;
    gap: 12px;
    align-items: center;
    font: 13px var(--mono);
  }
  .note {
    margin-top: 10px;
    font-size: 12px;
    opacity: 0.75;
  }
  .onglets {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin-bottom: 14px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.1);
  }
  .onglets button {
    padding: 8px 14px;
    color: inherit;
    background: none;
    border: none;
    border-bottom: 2px solid transparent;
    font: 600 12px var(--titre);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    opacity: 0.7;
    cursor: pointer;
  }
  .onglets button.choisi {
    opacity: 1;
    border-bottom-color: #43d1ff;
  }
  .periodes {
    display: flex;
    gap: 6px;
    margin: 4px 0 8px;
  }
  .periodes button.choisi {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.12);
  }
  .tete {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    justify-content: space-between;
    gap: 10px;
    margin-bottom: 6px;
  }
  .tete h4 {
    margin: 0;
  }
  .tete b {
    font: 20px var(--mono);
  }
  .compagnies {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-bottom: 12px;
  }
  .compagnies button.choisi {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.12);
  }
  tr.cliquable {
    cursor: pointer;
  }
  tr.cliquable:hover td {
    background: rgba(67, 209, 255, 0.05);
  }
  .ordre.grand {
    margin-top: 12px;
    flex-wrap: wrap;
  }
  .chiffres {
    display: flex;
    flex-wrap: wrap;
    gap: 18px;
    margin: 10px 0 0;
    font-size: 13px;
  }
  .chiffres span {
    display: grid;
    gap: 2px;
  }
  .chiffres small {
    opacity: 0.7;
    font-size: 11px;
  }
  .chiffres b {
    font: 15px var(--mono);
  }
  :global(.fd.etroit) table {
    display: block;
    overflow-x: auto;
  }
  :global(.fd.etroit) :is(.onglets button, .btn) {
    min-height: 44px;
  }
  :global(.fd.etroit) :is(.ordre, .offre) input {
    height: 44px;
    font-size: 16px;
  }
  :global(.fd.etroit) :is(th, h4, .indice span, .nb small, .chiffres small) {
    font-size: 12px;
  }
</style>
