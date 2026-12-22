<script lang="ts">
  // La puissance générale de la Centrale, dans le visiophone (D538) : le mode, la charge, et ce qui
  // change avant de valider. Rien n'est appliqué tant que le joueur n'a pas validé.
  import { agir, apercu, jeu } from '../../lib/base.svelte';
  import { duree, mw, nombre, rebours, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { selectionner } from '../../lib/interface.svelte';
  import { pret, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { Bilan } from '../../types/Bilan';
  import type { Mode } from '../../types/Mode';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.centrale;
  const regles = jeu.catalogue!.centrale;
  const bilan = $derived(vue.bilan);
  const debut = $derived(vue.etat.tutoriel < TUTO.LIBRE);
  /** Pas de surcadence avant la fin de la prise en main (D540) : le curseur s'arrête à 100 %. */
  const chargeMax = $derived(vue.etat.tutoriel < TUTO.FINI ? 100 : regles.charge_max_pct);

  // Valeurs simples : elles ne « changent » que si le réglage enregistré change vraiment, et non
  // à chaque seconde quand la vue est recalculée.
  const modeActuel = $derived(vue.etat.centrale.mode);
  const chargeActuelle = $derived(vue.etat.centrale.charge_pct);
  const aRegulateur = $derived(vue.etat.centrale.outils.includes('regulateur'));
  const verrou = $derived(vue.centrale.verrou_restant_s);

  let modeVoulu = $state<Mode>('manuel');
  let chargeVoulue = $state(100);
  function annuler() {
    modeVoulu = modeActuel;
    chargeVoulue = Math.min(chargeActuelle, chargeMax);
  }
  $effect(annuler);

  const modifie = $derived(modeVoulu !== modeActuel || (modeVoulu === 'manuel' && chargeVoulue !== chargeActuelle));
  /** Pendant la prise en main, l'IA demande plus de puissance. */
  const hors = $derived(debut && chargeVoulue <= chargeActuelle);
  const prevu = $derived.by((): Bilan | null => {
    if (!modifie) return null;
    const mode = modeVoulu;
    const charge = chargeVoulue;
    return apercu((etat) => {
      etat.centrale.mode = mode;
      etat.centrale.charge_pct = charge;
    });
  });

  async function valider() {
    const fait = await agir({ type: 'regler_puissance', mode: modeVoulu, charge_pct: chargeVoulue }, t.regle);
    if (fait && debut) selectionner(null);
  }

  function autonomie(b: Bilan): string {
    return b.autonomie_h === undefined ? t.autonomie_infinie : duree(b.autonomie_h * 3600);
  }
  function combustible(b: Bilan): string {
    const kg = b.centrale.combustible_kg_h;
    return `${nombre(kg, kg < 10 ? 1 : 0)} kg/h`;
  }
  function usure(b: Bilan): string {
    return b.usure_pct_h > 0 ? remplir(t.usure_h, { pct: nombre(b.usure_pct_h, 1) }) : t.aucune_usure;
  }
  const surcadence = $derived((100 / chargeMax) * 100);
</script>

{#if !debut}
  <div class="seg" role="group" aria-label={t.reglage}>
    <button aria-pressed={modeVoulu === 'manuel'} disabled={verrou > 0} onclick={() => (modeVoulu = 'manuel')}>
      {t.manuel}
    </button>
    <button aria-pressed={modeVoulu === 'auto'} disabled={!aRegulateur || verrou > 0} onclick={() => (modeVoulu = 'auto')}>
      {t.auto}
    </button>
  </div>
  {#if !aRegulateur}<p class="note">{t.auto_sans_regulateur}</p>{/if}
{/if}

{#if modeVoulu === 'auto'}
  <p class="note">{remplir(t.auto_aide, { n: nombre(regles.auto_reserve_pct) })}</p>
{:else}
  <div class="charge">
    <span class="ligne-charge">
      <span class="lab">{t.charge}</span>
      <!-- D1432 (K3) : − et + de part et d'autre du chiffre. -->
      <span class="crans">
        <button aria-label={textes.jeu.lot.moins} disabled={verrou > 0 || chargeVoulue <= 0} onclick={() => (chargeVoulue = Math.max(0, chargeVoulue - 5))}>−</button>
        <span class="valeur" class:wa={chargeVoulue > 100}>{chargeVoulue} %</span>
        <button aria-label={textes.jeu.lot.plus} disabled={verrou > 0 || chargeVoulue >= chargeMax} onclick={() => (chargeVoulue = Math.min(chargeMax, chargeVoulue + 5))}>+</button>
      </span>
    </span>
    <span class="piste" class:clignote={debut && pret() && hors}>
      <span class="zones">{#if chargeMax > 100}<i style:left="{surcadence}%"></i>{/if}</span>
      <input type="range" min="0" max={chargeMax} step="5" aria-label={t.charge} disabled={verrou > 0} bind:value={chargeVoulue} />
    </span>
    <span class="graduations" aria-hidden="true">
      <span>0</span>
      <span style:left="{surcadence / 2}%">50</span>
      {#if chargeMax > 100}<span style:left="{surcadence}%">100</span>{/if}
      <span class="fin">{chargeMax} %</span>
    </span>
  </div>
  {#if debut && hors}
    <p class="note">{t.debut_monter}</p>
  {:else if chargeVoulue > 100}
    <p class="note wa">{t.charge_aide}</p>
  {/if}
{/if}

{#if prevu}
  <table class="prev">
    <caption class="lab">{t.si_valide}</caption>
    <thead>
      <tr>
        <td></td>
        <th scope="col">{t.maintenant}</th>
        <th scope="col">{t.apres}</th>
      </tr>
    </thead>
    <tbody>
      <tr>
        <th scope="row">{t.net}</th>
        <td>{mw(bilan.centrale.net_mw)}</td>
        <td class={prevu.alimentation < 0.999 ? 'ba' : 'ok'}>{mw(prevu.centrale.net_mw)}</td>
      </tr>
      <tr>
        <th scope="row">{t.combustible_h}</th>
        <td>{combustible(bilan)}</td>
        <td class:wa={prevu.centrale.combustible_kg_h > bilan.centrale.combustible_kg_h}>{combustible(prevu)}</td>
      </tr>
      <tr>
        <th scope="row">{t.autonomie}</th>
        <td>{autonomie(bilan)}</td>
        <td>{autonomie(prevu)}</td>
      </tr>
      {#if !debut}
        <tr>
          <th scope="row">{t.usure}</th>
          <td>{usure(bilan)}</td>
          <td class:wa={prevu.usure_pct_h > 0}>{usure(prevu)}</td>
        </tr>
      {/if}
    </tbody>
  </table>
  <button
    class="btn plein bloc"
    class:clignote={debut && pret() && !hors}
    disabled={jeu.occupe || verrou > 0 || hors}
    onclick={valider}
  >
    <!-- D1432 (K2) : ce que valider verrouille, dit dans le bouton. -->
    {debut ? t.valider : remplir(t.verrou_bouton, { temps: duree(regles.verrou_s) })}
  </button>
  <button class="btn sm ghost bloc" onclick={annuler}>{t.annuler}</button>
{/if}

{#if verrou > 0}
  <p class="verrou">
    <Icone trace={SIGNES.cadenas} taille={14} />
    {remplir(t.verrouille, { rebours: rebours(verrou) })}
  </p>
{/if}

<style>
  .seg {
    display: flex;
    align-self: flex-start;
    border: 1px solid rgba(120, 190, 255, 0.3);
  }
  .seg button {
    height: 32px;
    padding: 0 18px;
    border: 0;
    background: transparent;
    color: #8fb0d3;
    font: 700 12px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
    cursor: pointer;
  }
  .seg button[aria-pressed='true'] {
    background: #43d1ff;
    color: #03101c;
  }
  .seg button:disabled {
    cursor: not-allowed;
  }
  .seg button:disabled:not([aria-pressed='true']) {
    opacity: 0.4;
  }
  .charge {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .ligne-charge {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
  }
  .valeur {
    font: 20px/1 var(--mono);
    color: #e8f3ff;
  }
  .crans {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .crans .valeur {
    min-width: 62px;
    text-align: center;
  }
  .crans button {
    width: 30px;
    height: 30px;
    padding: 0;
    border: 1px solid rgba(120, 190, 255, 0.3);
    background: rgba(8, 18, 34, 0.8);
    color: #e8f3ff;
    font: 700 16px/1 var(--corps);
    cursor: pointer;
  }
  .crans button:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }
  .piste {
    position: relative;
    display: block;
    height: 28px;
  }
  .zones {
    position: absolute;
    left: 0;
    right: 0;
    top: 11px;
    height: 6px;
    background: rgba(120, 190, 255, 0.14);
    pointer-events: none;
  }
  .zones i {
    position: absolute;
    top: 0;
    bottom: 0;
    right: 0;
    background: rgba(255, 181, 71, 0.55);
  }
  input[type='range'] {
    position: relative;
    width: 100%;
    height: 28px;
    margin: 0;
    background: transparent;
    accent-color: #43d1ff;
    cursor: pointer;
    appearance: none;
  }
  input[type='range']::-webkit-slider-runnable-track {
    height: 6px;
    background: transparent;
  }
  input[type='range']::-moz-range-track {
    height: 6px;
    background: transparent;
  }
  input[type='range']::-webkit-slider-thumb {
    appearance: none;
    width: 14px;
    height: 22px;
    margin-top: -8px;
    border: 2px solid #03101c;
    background: #43d1ff;
    box-shadow: 0 0 8px rgba(67, 209, 255, 0.6);
  }
  input[type='range']::-moz-range-thumb {
    width: 12px;
    height: 20px;
    border: 2px solid #03101c;
    border-radius: 0;
    background: #43d1ff;
  }
  input[type='range']:disabled {
    cursor: not-allowed;
    opacity: 0.5;
  }
  .graduations {
    position: relative;
    display: block;
    height: 14px;
    font: 10px var(--mono);
    color: #6f88ad;
  }
  .graduations span {
    position: absolute;
    top: 0;
    transform: translateX(-50%);
  }
  .graduations span:first-child {
    transform: none;
  }
  .graduations .fin {
    right: 0;
    transform: none;
  }
  .prev {
    width: 100%;
    border-collapse: collapse;
    font-size: 11px;
  }
  .prev caption {
    padding-bottom: 6px;
    text-align: left;
  }
  .prev th,
  .prev td {
    padding: 5px 0 5px 5px;
    font-weight: 400;
    color: #8fb0d3;
    text-align: right;
  }
  .prev tbody td {
    font-family: var(--mono);
    color: #e8f3ff;
    white-space: nowrap;
  }
  .prev tbody td.ok {
    color: #5fe0a0;
  }
  .prev tbody td.wa {
    color: #ffb547;
  }
  .prev tbody td.ba {
    color: #ff6b6b;
  }
  .prev tbody th {
    padding-left: 0;
    text-align: left;
  }
  .prev tbody tr {
    border-top: 1px solid rgba(120, 190, 255, 0.12);
  }
  .verrou {
    display: flex;
    align-items: center;
    gap: 7px;
    font: 12px var(--mono);
    color: #ffcf7a;
  }
  :global(.fd.etroit) .seg button {
    height: 44px;
  }
  :global(.fd.etroit) .crans button {
    width: 44px;
    height: 44px;
  }
  :global(.fd.etroit) .piste,
  :global(.fd.etroit) input[type='range'] {
    height: 44px;
  }
  :global(.fd.etroit) .zones {
    top: 19px;
  }
  :global(.fd.etroit) .graduations,
  :global(.fd.etroit) .prev {
    font-size: 12px;
  }
</style>
