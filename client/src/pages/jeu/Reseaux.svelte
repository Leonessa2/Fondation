<script lang="ts">
  // La Régie des réseaux de la Capitale (D697) : brancher sa Centrale au réseau d'électricité, d'eau et
  // de gaz de ville, par abonnement à la semaine. Le confort contre la marge : produire soi-même revient
  // moins cher. Chaque réseau en une carte : ce qu'il apporte, son prix pour cette base, son état.
  // D746, D747 (maquette V5) : un abonnement au-delà du solde dit « Il te manque N TX » ; dessous, la sortie
  // vers Sellr dit ce que la vente de l'Entrepôt rapporterait et si elle suffit.
  import { agir, jeu } from '../../lib/base.svelte';
  import { cheminCompagnie } from '../../lib/ecrans';
  import { dureeJeuReel, nombre, remplir } from '../../lib/format';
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

  function apport(r: VueBase['reseaux'][number]): string {
    return remplir(fiches[r.id]?.apport ?? '', { mw: nombre(r.mw), m3h: nombre(r.m3h_par_ligne) });
  }
</script>

<section class="reseaux">
  <p class="aide">{t.aide}</p>
  {#if vue.blackout}
    <!-- D811 : un Blackout coupe l'électricité et le gaz de ville. -->
    <p class="blackout">{remplir(t.blackout, { temps: dureeJeuReel(Math.max(0, vue.blackout - vue.maintenant)) })}</p>
  {/if}
  <div class="cartes">
    {#each vue.reseaux as r (r.id)}
      {@const branche = r.fin != null}
      <article class="carte" class:branche>
        <header>
          <h3>{fiches[r.id]?.nom ?? r.id}</h3>
          <span class="etat">
            <span class="point"></span>
            {branche ? remplir(t.branche, { temps: echeance(r.fin! - vue.maintenant) }) : t.coupe}
          </span>
        </header>
        <p class="apport">{apport(r)}</p>
        <p class="prix"><b>{nombre(r.prix_tx)}</b> {t.par_semaine}</p>
        {#if vue.etat.tx < r.prix_tx}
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
        <small>{remplir(tc.sellr.detail, { n: vente.objets, tx: nombre(vente.net) })}</small>
        <small class="suffit">{suffit}</small>
      </span>
      <Icone trace={SIGNES.droite} taille={16} />
    </Lien>
  {/if}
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
  .apport {
    font-size: 15px;
    line-height: 1.4;
    color: #dbe8f6;
  }
  .prix {
    font-size: 13px;
    color: #c9b48a;
  }
  .prix b {
    font: 22px var(--mono);
    color: #ffcf7a;
  }
  .btn {
    align-self: stretch;
    margin-top: auto;
    white-space: normal;
  }
</style>
