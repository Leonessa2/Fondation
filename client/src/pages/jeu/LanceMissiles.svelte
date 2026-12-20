<script lang="ts">
  // D1339 (Preda, 20/12 : « le lance-missiles peut frapper une couvée et même une horde ») : ses missiles chargés, sa
  // portée, et les couvées à portée, à frapper une par une. Contre une horde qui attaque la colonie, ses missiles partent
  // d'eux-mêmes au début du combat.
  import { agir, jeu } from '../../lib/base.svelte';
  import { santeRuche, toutesRuches } from '../../lib/combat.svelte';
  import { nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.lance_missiles;
  const c = jeu.catalogue!;
  const m = c.flottes.combat.missiles;
  const kmParU = c.flottes.regles.km_par_u;
  const stock = (objet: string) => Math.floor(vue.etat.entrepot[`lance_missiles:${objet}`] ?? 0);
  const assaut = $derived(m.assaut.reduce((n, o) => n + stock(o), 0));
  const contre = $derived(m.contremesures.reduce((n, o) => n + stock(o), 0));
  const niveau = $derived(vue.etat.batiments.lance_missiles?.niveau ?? 0);
  const portee = $derived(c.batiments.regles.lance_missiles_portee_u + c.batiments.regles.lance_missiles_portee_par_niveau_u * niveau);
  const cibles = $derived(
    toutesRuches(vue)
      .filter((r) => (vue.etat.couvees?.[r.ruche]?.nee_le ?? 0) <= vue.maintenant)
      .map((r) => ({ ...r, loin: Math.hypot(r.point[0] - vue.base[0], r.point[1] - vue.base[1]) }))
      .sort((a, b) => a.loin - b.loin)
      .slice(0, 6),
  );
</script>

<section class="lance">
  <h3>{t.titre}</h3>
  <p class="note">{remplir(t.charges, { a: assaut, c: contre, km: nombre(portee * kmParU) })}</p>
  <p class="note">{t.horde}</p>
  {#if cibles.length === 0}
    <p class="note">{t.aucune}</p>
  {:else}
    <ul>
      {#each cibles as r (r.ruche)}
        {@const aPortee = r.loin <= portee}
        <li>
          <div>
            <b>{remplir(t.couvee, { n: r.ruche + 1 })}</b>
            <span>{remplir(t.detail, { km: nombre(r.loin * kmParU, 1), pct: nombre(santeRuche(r.ruche, vue) * 100) })}</span>
          </div>
          {#if aPortee}
            <button class="btn sm" disabled={jeu.occupe || assaut === 0} onclick={() => void agir({ type: 'tirer_missile', ruche: r.ruche }, t.tire)}>
              {t.tirer}
            </button>
          {:else}
            <em class="wa">{t.hors_portee}</em>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  .lance {
    display: grid;
    gap: 8px;
    margin-top: 14px;
    padding: 12px 14px;
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 8px;
    background: rgba(255, 255, 255, 0.03);
  }
  h3 {
    margin: 0;
    font: 600 12px var(--titre);
    letter-spacing: 0.1em;
    text-transform: uppercase;
  }
  ul {
    display: grid;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }
  li div {
    display: grid;
  }
  li span {
    color: #9fb6cf;
    font-size: 11px;
  }
  .note {
    margin: 0;
    color: #9fb6cf;
    font-size: 12px;
  }
  .wa {
    color: #ffc46b;
    font-size: 11px;
    font-style: normal;
  }
</style>
