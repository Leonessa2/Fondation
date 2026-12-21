<script lang="ts">
  // D1339 (Preda, 20/12 : « le lance-missiles peut frapper une couvée et même une horde ») : ses missiles chargés, sa
  // portée, et les couvées à portée, à frapper une par une. Contre une horde qui attaque la colonie, ses missiles partent
  // d'eux-mêmes au début du combat.
  import { agir, jeu } from '../../lib/base.svelte';
  import { ecart } from '../../lib/carte';
  import { niveauCouvee, santeRuche, toutesRuches } from '../../lib/combat.svelte';
  import { cheminVue, SUJET_BASE } from '../../lib/ecrans';
  import { aller } from '../../lib/etat.svelte';
  import { ui } from '../../lib/interface.svelte';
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
  /** B-MIS (D1432) : vers où, sur la carte (le nord est en haut). */
  const direction = (dx: number, dy: number) => t.directions[(Math.round(Math.atan2(dy, dx) / (Math.PI / 4)) + 8) % 8];
  function voir(ruche: number) {
    ui.ouvrirLieu = `essaim${ruche}`;
    aller(cheminVue('planete', SUJET_BASE));
  }
  const cibles = $derived(
    toutesRuches(vue)
      .filter((r) => (vue.etat.couvees?.[r.ruche]?.nee_le ?? 0) <= vue.maintenant)
      .map((r) => {
        const [dx, dy] = ecart(vue.base as [number, number], r.point);
        return { ...r, loin: Math.hypot(dx, dy), vers: direction(dx, dy) };
      })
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
            <b>{remplir(t.ou, { km: nombre(r.loin * kmParU, 1), vers: r.vers })}</b>
            <span>{remplir(t.detail, { n: niveauCouvee(r.ruche), pct: nombre(santeRuche(r.ruche, vue) * 100) })}</span>
          </div>
          <button class="btn sm ghost" onclick={() => voir(r.ruche)}>{t.voir}</button>
          {#if aPortee && assaut === 0}
            <em class="wa">{t.sans_missile}</em>
          {:else if aPortee}
            <button class="btn sm" disabled={jeu.occupe} onclick={() => void agir({ type: 'tirer_missile', ruche: r.ruche }, t.tire)}>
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
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 12px;
  }
  li > div {
    margin-right: auto;
  }
  :global(.fd.etroit) li .btn {
    min-height: 44px;
  }
  li div {
    display: grid;
  }
  li span {
    color: #9fb6cf;
    font-size: 12px;
  }
  .note {
    margin: 0;
    color: #9fb6cf;
    font-size: 12px;
  }
  .wa {
    color: #ffc46b;
    font-size: 12px;
    font-style: normal;
  }
</style>
