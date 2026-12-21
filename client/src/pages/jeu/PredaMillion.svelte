<script lang="ts">
  // D1101, D1102 : PredaMillion, la loterie au Tiki Bar, commune à toutes les planètes. On coche 4 numéros sur 20 (D1103 ; ou au hasard), un ticket
  // coûte 50 TX, 5 par semaine au plus ; tirage chaque lundi, annoncé par PNN ; les rangs se partagent la cagnotte.
  import Panne from './Panne.svelte';
  import { onMount } from 'svelte';
  import { api } from '../../lib/api';
  import { jeu, jouerPredaMillion } from '../../lib/base.svelte';
  import { nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { Loterie } from '../../types/Loterie';
  import type { VueBase } from '../../types/VueBase';

  let { vue, ferme = null }: { vue: VueBase; ferme?: string | null } = $props();
  const t = textes.jeu.predamillion;
  const r = jeu.catalogue!.tiki.predamillion;

  let loterie = $state<Loterie | null>(null);
  let erreur = $state(false);
  let coches = $state<number[]>([]);

  function charger() {
    return api
      .loterie()
      .then((l) => {
        loterie = l;
        erreur = false;
      })
      .catch(() => (erreur = true));
  }
  onMount(() => void charger());

  const numeros = Array.from({ length: r.numeros_max }, (_, i) => i + 1);
  const semaine = $derived(loterie?.semaine ?? 0);
  const cetteSemaine = $derived((loterie?.mes_tickets ?? []).filter((k) => k.semaine === semaine));
  const passes = $derived((loterie?.mes_tickets ?? []).filter((k) => k.semaine !== semaine));
  const reste = $derived(r.tickets_semaine - cetteSemaine.length);
  const pret = $derived(coches.length === r.choix);

  function cocher(n: number) {
    if (coches.includes(n)) coches = coches.filter((x) => x !== n);
    else if (coches.length < r.choix) coches = [...coches, n].sort((a, b) => a - b);
  }
  function auHasard() {
    const urne = [...numeros];
    const tires: number[] = [];
    while (tires.length < r.choix) tires.push(urne.splice(Math.floor(Math.random() * urne.length), 1)[0]);
    coches = tires.sort((a, b) => a - b);
  }
  async function jouer() {
    if (await jouerPredaMillion(coches, remplir(t.joue, { numeros: coches.join(' · ') }))) {
      coches = [];
      charger();
    }
  }

  /** « lundi 20 h », à l'heure du joueur. */
  function quand(s: number): string {
    return new Date(s * 1000).toLocaleString('fr-FR', { weekday: 'long', hour: '2-digit', minute: '2-digit' });
  }
  function rangTexte(k: number | undefined | null): string {
    return k == null ? '' : remplir(t.rang, { n: k + 1, bons: r.choix - k });
  }
</script>

<section class="loterie">
  <header>
    <h2>{t.titre}</h2>
    {#if loterie}
      <p class="cagnotte">
        <span>{t.cagnotte}</span>
        <b>{nombre(loterie.cagnotte_tx)} TX</b>
        <small>{remplir(t.tirage, { quand: quand(loterie.tirage_le), n: loterie.tickets_semaine })}</small>
      </p>
    {/if}
  </header>

  {#if erreur}
    <Panne texte={t.erreur} relire={charger} />
  {:else if !loterie}
    <p class="vide" role="status">{t.charge}</p>
  {:else}
    <div class="corps">
      <div class="grille-bloc">
        <p class="aide">{remplir(t.aide, { choix: r.choix, max: r.numeros_max, tx: nombre(r.prix_tx) })}</p>
        <div class="grille" role="group" aria-label={t.grille}>
          {#each numeros as n (n)}
            <button
              class="num"
              class:coche={coches.includes(n)}
              aria-pressed={coches.includes(n)}
              disabled={!coches.includes(n) && coches.length >= r.choix}
              onclick={() => cocher(n)}>{n}</button
            >
          {/each}
        </div>
        <div class="actions">
          <button class="sec" onclick={auHasard}>{t.hasard}</button>
          <button class="sec" disabled={coches.length === 0} onclick={() => (coches = [])}>{t.effacer}</button>
          <button
            class="cta"
            class:off={ferme !== null}
            disabled={jeu.occupe || ferme !== null || !pret || reste <= 0 || vue.etat.tx < r.prix_tx}
            onclick={() => void jouer()}
          >
            {ferme !== null
              ? remplir(textes.jeu.ville_v5.tiki.ouvre, { temps: ferme })
              : reste <= 0
                ? t.epuise
                : vue.etat.tx < r.prix_tx
                  ? remplir(textes.jeu.ville_v5.manque, { tx: nombre(r.prix_tx - vue.etat.tx) })
                  : pret
                    ? remplir(t.jouer, { tx: nombre(r.prix_tx) })
                    : remplir(t.encore, { n: r.choix - coches.length })}
          </button>
        </div>
        <p class="reste">{remplir(t.reste, { n: Math.max(reste, 0), max: r.tickets_semaine })}</p>
      </div>

      <div class="cote">
        <h3>{t.mes_tickets}</h3>
        {#if cetteSemaine.length === 0}
          <p class="vide">{t.aucun}</p>
        {:else}
          <ul class="tickets">
            {#each cetteSemaine as k, i (i)}<li><span class="boules">{#each k.numeros as n (n)}<i>{n}</i>{/each}</span></li>{/each}
          </ul>
        {/if}

        <h3>{t.rangs}</h3>
        <table>
          <tbody>
            {#each r.rangs_pct as pct, k (k)}
              <tr><td>{rangTexte(k)}</td><td>{nombre(pct)} %</td></tr>
            {/each}
          </tbody>
        </table>
        <p class="note">{remplir(t.regle, { pct: nombre(r.cagnotte_pct), max: nombre(r.gain_max_tx) })}</p>

        {#if loterie.dernier}
          {@const d = loterie.dernier}
          <h3>{t.dernier}</h3>
          <p class="boules grand">{#each d.numeros as n (n)}<i>{n}</i>{/each}</p>
          <table>
            <tbody>
              {#each d.gagnants as g, k (k)}
                <tr>
                  <td>{rangTexte(k)}</td>
                  <td>{g === 0 ? t.personne : remplir(t.gagnants, { n: g, tx: nombre(d.gain_par_rang[k]) })}</td>
                </tr>
              {/each}
            </tbody>
          </table>
          {#if d.premiers.length > 0}<p class="note">{remplir(t.premiers, { noms: d.premiers.join(', ') })}</p>{/if}
          {#if d.report_tx > 0}<p class="note">{remplir(t.report, { tx: nombre(d.report_tx) })}</p>{/if}
        {/if}

        {#if passes.length > 0}
          <h3>{t.passes}</h3>
          <ul class="tickets">
            {#each passes as k, i (i)}
              <li>
                <span class="boules">{#each k.numeros as n (n)}<i class:bon={loterie.dernier?.semaine === k.semaine && loterie.dernier.numeros.includes(n)}>{n}</i>{/each}</span>
                <small class:gagne={k.gain_tx}>{k.gain_tx ? `${rangTexte(k.rang)} · +${nombre(k.gain_tx)} TX` : k.semaine < semaine ? t.perdu : ''}</small>
              </li>
            {/each}
          </ul>
        {/if}
      </div>
    </div>
  {/if}
</section>

<style>
  .loterie {
    display: grid;
    gap: 14px;
    padding: 18px;
  }
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    justify-content: space-between;
    gap: 12px;
  }
  h2 {
    margin: 0;
    color: var(--vif);
    font: 700 18px/1.2 Rajdhani, sans-serif;
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }
  h3 {
    margin: 6px 0 0;
    color: #ffe0b8;
    font: 700 15px/1.2 Rajdhani, sans-serif;
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }
  .cagnotte {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 10px;
    margin: 0;
    color: #c9d8ea;
  }
  .cagnotte b {
    color: #ffd27a;
    font: 700 26px/1 var(--mono);
  }
  .cagnotte small {
    font-size: 13px;
  }
  .corps {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(260px, 340px);
    gap: 18px;
    align-items: start;
  }
  .grille-bloc,
  .cote {
    display: grid;
    gap: 10px;
    padding: 14px;
    background: rgba(6, 13, 26, 0.7);
    border: 1px solid var(--vif);
  }
  .aide,
  .reste,
  .note,
  .vide {
    margin: 0;
    color: #c9d8ea;
    font-size: 13px;
  }
  .grille {
    display: grid;
    grid-template-columns: repeat(5, 52px);
    gap: 8px;
  }
  .num {
    height: 44px;
    background: rgba(255, 255, 255, 0.04);
    border: 1px solid rgba(255, 181, 71, 0.45);
    color: #f2f6fb;
    font: 700 18px/1 var(--mono);
    cursor: pointer;
  }
  .num:hover:not(:disabled) {
    border-color: var(--vif);
  }
  .num.coche {
    background: var(--vif);
    color: #1a0b05;
  }
  .num:disabled {
    opacity: 0.35;
    cursor: not-allowed;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .sec,
  .cta {
    padding: 7px 12px;
    font: 700 13px/1 Rajdhani, sans-serif;
    cursor: pointer;
  }
  .sec {
    background: transparent;
    border: 1px solid rgba(255, 181, 71, 0.6);
    color: #ffd8a0;
  }
  .cta {
    background: var(--vif);
    border: 0;
    color: #1a0b05;
  }
  .cta:disabled,
  .sec:disabled {
    cursor: not-allowed;
    opacity: 0.6;
  }
  .cta.off {
    background: transparent;
    color: #ffb547;
    border: 1px dashed rgba(255, 181, 71, 0.6);
  }
  .tickets {
    display: grid;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .tickets li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  .tickets small {
    color: #8fa3bd;
    font-size: 12px;
  }
  .tickets small.gagne {
    color: #5be49b;
  }
  .boules {
    display: inline-flex;
    gap: 4px;
    margin: 0;
  }
  .boules i {
    display: inline-grid;
    place-items: center;
    width: 26px;
    height: 26px;
    border-radius: 50%;
    background: rgba(255, 181, 71, 0.15);
    border: 1px solid rgba(255, 181, 71, 0.55);
    color: #ffe0b8;
    font: 700 12px/1 var(--mono);
    font-style: normal;
  }
  .boules i.bon {
    background: #5be49b;
    border-color: #5be49b;
    color: #04210f;
  }
  .boules.grand i {
    width: 34px;
    height: 34px;
    background: var(--vif);
    color: #1a0b05;
    font-size: 15px;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    color: #c9d8ea;
    font-size: 13px;
  }
  td {
    padding: 3px 0;
    border-bottom: 1px solid rgba(255, 255, 255, 0.06);
  }
  td:last-child {
    text-align: right;
    font-family: var(--mono);
  }
  @media (max-width: 900px) {
    .corps {
      grid-template-columns: 1fr;
    }
  }
</style>
