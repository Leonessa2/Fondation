<script lang="ts">
  // D1500 : la grille du plan de défense. Trois temps en colonnes, cinq ordres en lignes : une case touchée donne l'ordre.
  // En tête de chaque colonne, la manœuvre de l'Essaim quand on la connaît. Rien n'est calculé ici. À l'étroit, un temps par
  // bloc : ses cinq ordres en boutons, et ce que fait celui qui est choisi.
  import Icone from '../../lib/Icone.svelte';
  import { COULEURS_MANOEUVRES, contreOrdre, effetManoeuvre, effetOrdre, ficheOrdre, placer, regles, TRACES_MANOEUVRES, TRACES_ORDRES, type Ordres } from '../../lib/plan.svelte';
  import textes from '../../textes/fr.json';
  import type { Manoeuvre } from '../../types/Manoeuvre';

  let {
    ordres,
    manoeuvres = null,
    raid = false,
    occupe = false,
    changer,
  }: {
    ordres: Ordres;
    /** Les manœuvres connues, dans l'ordre des temps ; null : aucune horde en vue (le plan permanent). */
    manoeuvres?: Manoeuvre[] | null;
    /** D1528 : ce plan sert aussi dans un raid : dire quel ordre annule quel autre. */
    raid?: boolean;
    occupe?: boolean;
    changer: (ordres: Ordres) => void;
  } = $props();

  const t = textes.jeu.plan;
  const liste = regles().ordre;
  let large = $state(0);
  const etroit = $derived(large > 0 && large < 520);
  function donner(temps: number, id: Ordres[number]): void {
    const neufs = placer(ordres, temps, id);
    if (neufs.some((o, k) => o !== ordres[k])) changer(neufs);
  }
</script>

{#snippet manoeuvre(k: number)}
  {@const m = manoeuvres?.[k]}
  {#if manoeuvres !== null}
    {#if m}
      <span class="manoeuvre" class:annulee={ficheOrdre(ordres[k]).perce === m} style:--ton={COULEURS_MANOEUVRES[m]}><Icone trace={TRACES_MANOEUVRES[m]} taille={20} /><i>{t.manoeuvres[m].nom}</i></span>
    {:else}
      <span class="manoeuvre inconnue" title={t.inconnue_effet}><i class="signe" aria-hidden="true">?</i><i>{t.inconnue}</i></span>
    {/if}
  {/if}
{/snippet}

<div class="mesure" bind:clientWidth={large}></div>
{#if etroit}
  <div class="blocs" role="group" aria-label={t.titre}>
    {#each [0, 1, 2] as k (k)}
      {@const m = manoeuvres?.[k]}
      <section>
        <header><b>{t.temps[k]}</b>{@render manoeuvre(k)}</header>
        {#if m}<p>{effetManoeuvre(m)}</p>{/if}
        <div class="choix">
          {#each liste as o (o.id)}
            {@const choisi = ordres[k] === o.id}
            <button class:choisi class:perce={choisi && m !== undefined && o.perce === m} disabled={occupe} aria-pressed={choisi} onclick={() => donner(k, o.id)}>
              <Icone trace={TRACES_ORDRES[o.id]} taille={22} /><span>{t.ordres[o.id].court}</span>
            </button>
          {/each}
        </div>
        <p class="fait">{effetOrdre(ordres[k])}{#if raid}{' '}{contreOrdre(ordres[k], true)}{/if}</p>
      </section>
    {/each}
  </div>
{:else}
<div class="plan" role="group" aria-label={t.titre}>
  <div class="tete coin" class:vide={manoeuvres === null}>{manoeuvres === null ? '' : t.essaim}</div>
  {#each [0, 1, 2] as k (k)}
    {@const m = manoeuvres?.[k]}
    <div class="tete" title={m ? effetManoeuvre(m) : ''}>
      <b>{t.temps[k]}</b>
      {@render manoeuvre(k)}
    </div>
  {/each}
  {#each liste as o (o.id)}
    <div class="ordre" class:pris={ordres.includes(o.id)}>
      <span class="ic"><Icone trace={TRACES_ORDRES[o.id]} taille={22} /></span>
      <span class="mots"><b>{t.ordres[o.id].nom}</b><small>{effetOrdre(o.id)}{#if raid}{' '}{contreOrdre(o.id, true)}{/if}</small></span>
    </div>
    {#each [0, 1, 2] as k (k)}
      {@const choisi = ordres[k] === o.id}
      <button
        class="case"
        class:choisi
        class:perce={choisi && manoeuvres?.[k] !== undefined && o.perce === manoeuvres[k]}
        disabled={occupe}
        aria-pressed={choisi}
        aria-label="{t.temps[k]} : {t.ordres[o.id].nom}"
        onclick={() => donner(k, o.id)}
      >
        <span class="pastille">{#if choisi}<Icone trace={TRACES_ORDRES[o.id]} taille={20} />{/if}</span>
      </button>
    {/each}
  {/each}
</div>
{#if manoeuvres !== null && manoeuvres.length > 0}
  <ul class="effets">
    {#each [...new Set(manoeuvres)] as m (m)}
      <li style:--ton={COULEURS_MANOEUVRES[m]}><b>{t.manoeuvres[m].nom}</b> {effetManoeuvre(m)}</li>
    {/each}
  </ul>
{/if}
{/if}

<style>
  .plan {
    display: grid;
    grid-template-columns: minmax(0, 1fr) repeat(3, minmax(84px, 116px));
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(4, 10, 22, 0.5);
  }
  .plan > * {
    min-width: 0;
  }
  .tete {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    padding: 12px 4px;
    text-align: center;
    border-left: 1px solid rgba(120, 190, 255, 0.1);
    background: rgba(120, 190, 255, 0.05);
  }
  .tete b {
    font: 700 13px/1.15 var(--titre);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: #e8f3ff;
  }
  .coin {
    align-items: flex-start;
    justify-content: flex-end;
    padding-left: 14px;
    border-left: 0;
    font-size: 13px;
    color: #8fb0d3;
  }
  .manoeuvre {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    color: var(--ton);
    font-size: 13px;
    line-height: 1.1;
  }
  .manoeuvre i {
    font-style: normal;
  }
  .manoeuvre.annulee {
    color: #5fe0a0;
  }
  .manoeuvre.annulee i {
    text-decoration: line-through;
    text-decoration-thickness: 1px;
  }
  .inconnue {
    color: #8fb0d3;
  }
  .signe {
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    border: 1px dashed rgba(143, 176, 211, 0.6);
    border-radius: 50%;
    font-size: 12px;
  }
  .ordre {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 9px 12px 9px 14px;
    border-top: 1px solid rgba(120, 190, 255, 0.1);
    color: #8fb0d3;
  }
  .ordre.pris {
    color: #43d1ff;
  }
  .ic {
    flex: none;
  }
  .mots b {
    display: block;
    font: 600 15px/1.2 var(--titre);
    color: #e8f3ff;
  }
  .mots small {
    display: block;
    font-size: 12.5px;
    line-height: 1.35;
    color: #9fb6d1;
  }
  .case {
    display: grid;
    place-items: center;
    min-height: 48px;
    padding: 4px;
    border: 0;
    border-top: 1px solid rgba(120, 190, 255, 0.1);
    border-left: 1px solid rgba(120, 190, 255, 0.1);
    background: none;
    color: #03101c;
    cursor: pointer;
  }
  .pastille {
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    border-radius: 50%;
    border: 1px solid rgba(120, 190, 255, 0.28);
    transition:
      background 0.15s,
      border-color 0.15s,
      box-shadow 0.15s;
  }
  .case:hover:not(:disabled) .pastille {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.14);
  }
  .case.choisi .pastille {
    border-color: #43d1ff;
    background: #43d1ff;
    box-shadow: 0 0 18px rgba(67, 209, 255, 0.35);
  }
  .case.perce .pastille {
    border-color: #5fe0a0;
    background: #5fe0a0;
    box-shadow: 0 0 18px rgba(95, 224, 160, 0.35);
  }
  .case:disabled {
    cursor: default;
  }
  .case:disabled .pastille {
    opacity: 0.55;
    box-shadow: none;
  }
  .effets {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 20px;
    margin: 0;
    padding: 0;
    list-style: none;
    font-size: 13px;
    color: #9fb6d1;
  }
  .effets b {
    color: var(--ton);
    font-weight: 600;
  }
  .mesure {
    height: 0;
  }
  .blocs {
    display: grid;
    gap: 8px;
  }
  .blocs section {
    display: grid;
    gap: 7px;
    padding: 10px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(4, 10, 22, 0.6);
  }
  .blocs header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }
  .blocs header b {
    font: 700 15px var(--titre);
    color: #e8f3ff;
  }
  .blocs p {
    margin: 0;
    font-size: 12.5px;
    line-height: 1.35;
    color: #9fb6d1;
  }
  .blocs .fait {
    color: #cfe3f7;
  }
  .choix {
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    gap: 4px;
    margin: 0 -4px;
  }
  .choix button {
    display: grid;
    justify-items: center;
    gap: 3px;
    min-height: 56px;
    padding: 7px 0 5px;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: rgba(4, 10, 22, 0.6);
    color: #b9cbe0;
    font: 600 12px var(--titre);
    letter-spacing: -0.02em;
    white-space: nowrap;
    cursor: pointer;
  }
  .choix button.choisi {
    border-color: #43d1ff;
    background: #43d1ff;
    color: #03101c;
  }
  .choix button.perce {
    border-color: #5fe0a0;
    background: #5fe0a0;
  }
</style>
