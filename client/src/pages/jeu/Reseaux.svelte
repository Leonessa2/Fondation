<script lang="ts">
  import { monnaie } from '../../lib/monnaie.svelte';
  // La Régie des réseaux de la Capitale (D697, D860) : brancher sa Centrale au réseau d'électricité, d'eau et
  // de gaz de ville. Le confort contre la marge : produire soi-même revient bien moins cher. D860 : la création
  // de l'abonnement, son renouvellement chaque semaine, et la consommation chaque jour, payée d'avance au plus
  // (le trop-perçu revient le lendemain). Chaque réseau en une carte : ce qu'il apporte, son tarif, son compte.
  // D746, D747 (maquette V5) : un abonnement au-delà du solde dit « Il te manque N TX » ; dessous, la sortie
  // vers Sellr dit ce que la vente de l'Entrepôt rapporterait et si elle suffit.
  import { pasEncoreRenouvelable } from '../../lib/renouvellement';
  import { agir, jeu } from '../../lib/base.svelte';
  import { cheminCompagnie } from '../../lib/ecrans';
  import { dureeJeuReel, nombre, remplir, taux } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import Lien from '../../lib/Lien.svelte';
  import { venteEntrepot, villeDe } from '../../lib/ventes.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import { echeance } from './institutions';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.reseaux;
  const tc = textes.jeu.capitale;
  const fiches: Record<string, { nom: string; apport: string }> = t.fiches;
  const catalogue = jeu.catalogue!;

  // Ce qui manque pour chaque abonnement, et ce que l'Entrepôt vendu chez Sellr rapporterait (taxe et course
  // déduites, au cours du jour : le compte de la page de Sellr, D747).
  const manques = $derived(
    vue.reseaux.filter((r) => vue.etat.tx < r.prix_tx).map((r) => ({ nom: fiches[r.id]?.nom ?? r.id, tx: r.prix_tx - vue.etat.tx })),
  );
  const vente = $derived(venteEntrepot(vue, catalogue, 'sellr'));
  const suffit = $derived.by(() => {
    const net = vente.net;
    const non = manques.filter((m) => m.tx > net);
    const oui = manques.filter((m) => m.tx <= net);
    if (non.length === 0) return tc.sellr.couvre;
    if (manques.length === 1) return remplir(tc.sellr.manquerait_un, { tx: nombre(non[0].tx - net) });
    const liste = non.map((m) => remplir(tc.sellr.pour, { tx: nombre(m.tx - net), nom: m.nom })).join(', ');
    const debut = oui.length > 0 ? remplir(tc.sellr.assez_pour, { noms: oui.map((m) => m.nom).join(', ') }) + ' ' : '';
    return debut + remplir(tc.sellr.manquerait, { liste });
  });

  const taxe = catalogue.capitale.regles_reseaux.taxe_pct;
  const jourS = catalogue.capitale.regles_reseaux.facture_s;
  const unites: Record<string, string> = t.unites;
  /** Le prix d'une consommation, taxe comprise (comme le moteur, D860). */
  const cout = (r: VueBase['reseaux'][number], q: number) => Math.max(0, Math.ceil(q * r.tx_unite * (1 + taxe / 100) - 1e-9));

  /** D1432 (A11) : ce que l'abonnement change pour cette Centrale, avant toute explication. */
  function couvre(r: VueBase['reseaux'][number]): string | null {
    if (r.id === 'electricite') {
      const d = vue.bilan.demande_mw;
      if (d <= 0) return null;
      return r.mw >= d ? remplir(t.couvre_tout, { d: nombre(d) }) : remplir(t.couvre, { mw: nombre(r.mw), d: nombre(d) });
    }
    if (r.id === 'gaz') {
      const brule = (vue.bilan.centrale.combustibles_kg_h as Record<string, number | undefined>).gaz ?? 0;
      return brule > 0 ? remplir(t.couvre_gaz, { kg: nombre(Math.min(brule, r.kg_h)), d: nombre(brule) }) : null;
    }
    if (r.id === 'eau') {
      // D1437 : ce que ses chaudières peuvent chauffer, et ce que ses pompes ne donnent pas.
      const lignes = vue.bilan.centrale.lignes;
      const boit = lignes.reduce((s, l) => s + l.chaudiere_m3h, 0);
      if (boit <= 0) return null;
      const manque = lignes.reduce((s, l) => s + Math.max(0, l.chaudiere_m3h - l.eau_pompes_m3h), 0);
      return manque < 0.5
        ? remplir(t.eau_suffit, { d: nombre(boit) })
        : remplir(t.couvre_eau, { m: nombre(Math.min(manque, r.m3h)), manque: nombre(manque), d: nombre(boit) });
    }
    return null;
  }

  function apport(r: VueBase['reseaux'][number]): string {
    return remplir(fiches[r.id]?.apport ?? '', { mw: nombre(r.mw), m3h: nombre(r.m3h), kg: nombre(r.kg_h) });
  }
</script>

<section class="reseaux">
  {#if vue.blackout}
    <!-- D811 : un Blackout coupe l'électricité et le gaz de ville. -->
    <p class="blackout">{remplir(t.blackout, { temps: dureeJeuReel(Math.max(0, vue.blackout - vue.maintenant)) })}</p>
  {/if}
  <div class="cartes">
    {#each vue.reseaux as r (r.id)}
      {@const branche = r.fin != null}
      {@const tot = branche ? pasEncoreRenouvelable(vue, r.fin!) : null}
      <article class="carte" class:branche>
        <header>
          <h3>{fiches[r.id]?.nom ?? r.id}</h3>
          <span class="etat">
            <span class="point"></span>
            {branche ? remplir(t.branche, { temps: echeance(r.fin! - vue.maintenant) }) : t.coupe}
          </span>
        </header>
        {#if couvre(r)}<p class="couvre">{couvre(r)}</p>{/if}
        <p class="apport">{apport(r)}</p>
        {#if branche && (vue.etat.parts_reseaux?.[r.id] ?? 1) < 0.999}
          <!-- D864 : la Capitale déleste ses abonnés quand sa production ne suffit pas. -->
          <p class="deleste">{remplir(t.delestage, { pct: Math.round((vue.etat.parts_reseaux?.[r.id] ?? 1) * 100) })}</p>
        {/if}
        <p class="prix">{remplir(t.tarif, { tx: taux(r.tx_unite), unite: unites[r.id] ?? '', taxe })}</p>
        <dl class="compte">
          <div><dt>{t.avance}</dt><dd>{remplir(t.avance_val, { tx: nombre(r.avance_tx), q: nombre(r.capacite_h * (jourS / 3600)), unite: unites[r.id] ?? '' })}</dd></div>
          {#if r.compte}
            {@const c = cout(r, r.compte.conso)}
            <div><dt>{t.aujourdhui}</dt><dd>{remplir(t.aujourdhui_val, { q: nombre(r.compte.conso, 1), unite: unites[r.id] ?? '', tx: nombre(c) })}</dd></div>
            <div><dt>{t.trop_percu}</dt><dd>{nombre(Math.max(0, r.compte.avance_tx - c))} {monnaie.sigle}</dd></div>
            <div><dt>{t.facture}</dt><dd>{echeance(Math.min(r.compte.depuis + jourS, r.fin ?? Infinity) - vue.maintenant)}</dd></div>
          {/if}
          {#if branche}
            <div><dt>{t.renouvellement}</dt><dd>{nombre(r.renouvellement_tx)} {monnaie.sigle}</dd></div>
          {:else}
            <div><dt>{t.creation}</dt><dd>{nombre(r.creation_tx)} {monnaie.sigle}</dd></div>
          {/if}
        </dl>
        {#if tot !== null}
          <button class="btn" disabled>{tot}</button>
        {:else if vue.etat.tx < r.prix_tx}
          <button class="btn manque" disabled>{remplir(tc.manque_tx, { tx: nombre(r.prix_tx - vue.etat.tx) })}</button>
        {:else}
          <button
            class="btn plein"
            disabled={jeu.occupe}
            onclick={() => void agir({ type: 'abonner_reseau', reseau: r.id }, branche ? t.prolonge : t.abonne)}
          >
            {remplir(branche ? t.prolonger : t.abonner, { tx: nombre(r.prix_tx) })}
          </button>
        {/if}
      </article>
    {/each}
  </div>
  {#if manques.length > 0 && vente.objets > 0}
    <Lien vers={cheminCompagnie('sellr', villeDe(catalogue, 'sellr').id)} classe="vers-sellr">
      <span>
        <b>{tc.sellr.titre}</b>
        <small>{remplir(vente.objets === 1 ? tc.sellr.detail_un : tc.sellr.detail, { n: vente.objets, tx: nombre(vente.net) })}</small>
        <small class="suffit">{suffit}</small>
      </span>
      <Icone trace={SIGNES.droite} taille={16} />
    </Lien>
  {/if}
  <p class="aide">{t.aide}</p>
  <p class="note">{t.note}</p>
</section>

<style>
  .reseaux {
    display: flex;
    flex-direction: column;
    gap: 16px;
    /* Le visiophone est posé sur la page : une gouttière à droite, la marge du titre à gauche (D747). */
    padding: 0 14px 18px 18px;
  }
  .reseaux :global(.vers-sellr) {
    display: flex;
    align-items: center;
    gap: 10px;
    max-width: 420px;
    padding: 9px 12px;
    border: 1px solid rgba(67, 209, 255, 0.35);
    background: rgba(67, 209, 255, 0.08);
    color: #43d1ff;
    text-decoration: none;
  }
  .reseaux :global(.vers-sellr:hover) {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.14);
  }
  .reseaux :global(.vers-sellr > span) {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  .reseaux :global(.vers-sellr b) {
    font: 600 13px/1.2 var(--corps);
    color: #fff;
  }
  .reseaux :global(.vers-sellr small) {
    font-size: 12px;
    line-height: 1.4;
    color: #b4cde6;
  }
  .reseaux :global(.vers-sellr small.suffit) {
    margin-top: 3px;
    color: #ffcf9e;
  }
  .compte {
    display: flex;
    flex-direction: column;
    gap: 4px;
    margin: 0;
  }
  .compte div {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    font-size: 13px;
  }
  .compte dt {
    color: #8fb0d3;
  }
  .compte dd {
    margin: 0;
    font-family: var(--mono, 'Share Tech Mono', monospace);
    color: #e8f3ff;
    text-align: right;
  }
  .deleste {
    margin: 0;
    font-size: 13px;
    color: #ff6b78;
  }
  .blackout {
    max-width: 820px;
    margin: 0;
    padding: 10px 14px;
    font-size: 14px;
    color: #ffb547;
    background: rgba(255, 181, 71, 0.08);
    border-left: 3px solid #ffb547;
  }
  .aide,
  .note {
    max-width: 820px;
    font-size: 14px;
    color: #c9dbef;
  }
  .note {
    color: #8fb0d3;
  }
  .cartes {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
    gap: 14px;
  }
  .carte {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 16px;
    background: rgba(4, 10, 22, 0.72);
    border: 1px solid rgba(120, 190, 255, 0.16);
    backdrop-filter: blur(10px);
  }
  .carte.branche {
    border-color: rgba(95, 224, 160, 0.45);
  }
  header {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 10px;
  }
  h3 {
    font: 700 18px var(--titre);
    letter-spacing: 0.1em;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .etat {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 13px;
    color: #8fb0d3;
    white-space: nowrap;
  }
  .point {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: #5a6b80;
  }
  .branche .etat {
    color: #5fe0a0;
  }
  .branche .point {
    background: #5fe0a0;
  }
  .couvre {
    margin: 0;
    font: 600 17px/1.3 var(--corps);
    color: #7ce0a8;
  }
  .apport {
    font-size: 14px;
    line-height: 1.4;
    color: #dbe8f6;
  }
  .prix {
    font-size: 13px;
    color: #c9b48a;
  }
  .btn {
    align-self: stretch;
    margin-top: auto;
    white-space: normal;
  }
  @media (max-width: 900px) {
    .reseaux {
      padding: 0 12px 18px;
    }
    .cartes {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
