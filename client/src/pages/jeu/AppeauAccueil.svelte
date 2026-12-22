<script lang="ts">
  // D1534 : l'Appeau se voit dès l'accueil, une fois la première horde passée : le palier du moment, ce qu'il paie, et le
  // geste qui y mène. Rien tant qu'une première horde est en route, ni sans tourelle.
  import { nombre, remplir } from '../../lib/format';
  import { ouvrirAppeau } from '../../lib/onglets.svelte';
  import { appeauPret, palierOuvert, regles } from '../../lib/plan.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.plan.appeau;
  const r = regles().appeau;
  const etoiles = $derived(vue.etat.appeau?.etoiles ?? []);
  const palier = $derived(palierOuvert(etoiles));
  const total = $derived(etoiles.reduce((s, e) => s + e, 0));
  const prime = $derived(3 * (r.prime_tx + r.prime_par_palier_tx * (palier - 1)));
</script>

{#if appeauPret(vue)}
  <section class="appeau">
    <div class="mots">
      <h3>{t.titre} <span>{remplir(t.palier, { n: palier })}</span></h3>
      <p>{total === 0 ? t.accueil_debut : t.accueil} <b>{remplir(t.accueil_prime, { tx: nombre(prime) })}</b></p>
    </div>
    {#if total > 0}<span class="total">{remplir(total > 1 ? t.total : t.total_1, { n: nombre(total) })}</span>{/if}
    <button class="btn sm plein" onclick={ouvrirAppeau}>{t.choisir}</button>
  </section>
{/if}

<style>
  .appeau {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px 16px;
    padding: 12px 14px 12px 16px;
    background: linear-gradient(90deg, rgba(60, 34, 6, 0.78), rgba(4, 10, 22, 0.86) 70%);
    border: 1px solid rgba(255, 181, 71, 0.38);
    border-left: 3px solid #ffb547;
  }
  .mots {
    flex: 1 1 220px;
    min-width: 0;
  }
  h3 {
    font: 700 14px var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: #ffcf7a;
  }
  h3 span {
    margin-left: 6px;
    color: #e8f3ff;
  }
  p {
    margin-top: 3px;
    font-size: 13.5px;
    line-height: 1.4;
    color: #c9dbef;
  }
  p b {
    font-weight: 600;
    color: #ffd36b;
  }
  .total {
    font: 600 15px var(--titre);
    color: #ffd36b;
  }
</style>
