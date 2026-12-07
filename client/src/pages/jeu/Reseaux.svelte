<script lang="ts">
  // La Régie des réseaux de la Capitale (D697) : brancher sa Centrale au réseau d'électricité, d'eau et
  // de gaz de ville, par abonnement à la semaine. Le confort contre la marge : produire soi-même revient
  // moins cher. Chaque réseau en une carte : ce qu'il apporte, son prix pour cette base, son état.
  import { agir, jeu } from '../../lib/base.svelte';
  import { duree, nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.reseaux;
  const fiches: Record<string, { nom: string; apport: string }> = t.fiches;

  const heure = new Intl.DateTimeFormat('fr-FR', { hour: '2-digit', minute: '2-digit' });

  function apport(r: VueBase['reseaux'][number]): string {
    return remplir(fiches[r.id]?.apport ?? '', { mw: nombre(r.mw), m3h: nombre(r.m3h_par_ligne) });
  }
</script>

<section class="reseaux">
  <p class="aide">{t.aide}</p>
  {#if vue.blackout}
    <!-- D811 : un Blackout coupe l'électricité et le gaz de ville. -->
    <p class="blackout">{remplir(t.blackout, { heure: heure.format(new Date(vue.blackout * 1000)) })}</p>
  {/if}
  <div class="cartes">
    {#each vue.reseaux as r (r.id)}
      {@const branche = r.fin != null}
      <article class="carte" class:branche>
        <header>
          <h3>{fiches[r.id]?.nom ?? r.id}</h3>
          <span class="etat">
            <span class="point"></span>
            {branche ? remplir(t.branche, { temps: duree(Math.max(0, r.fin! - vue.maintenant)) }) : t.coupe}
          </span>
        </header>
        <p class="apport">{apport(r)}</p>
        <p class="prix"><b>{nombre(r.prix_tx)}</b> {t.par_semaine}</p>
        <button
          class="btn plein"
          disabled={jeu.occupe || vue.etat.tx < r.prix_tx}
          onclick={() => void agir({ type: 'abonner_reseau', reseau: r.id }, branche ? t.prolonge : t.abonne)}
        >
          {remplir(branche ? t.prolonger : t.abonner, { tx: nombre(r.prix_tx) })}
        </button>
      </article>
    {/each}
  </div>
  <p class="note">{t.note}</p>
</section>

<style>
  .reseaux {
    display: flex;
    flex-direction: column;
    gap: 16px;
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
