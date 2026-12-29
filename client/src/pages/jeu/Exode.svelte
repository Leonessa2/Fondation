<script lang="ts">
  // D2050 : la planète est perdue : la colonie part s'installer sur une planète encore debout, avec ses biens.
  import { onMount } from 'svelte';
  import { api, texteErreur } from '../../lib/api';
  import { nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { PlanetePeuplee } from '../../types/PlanetePeuplee';

  const t = textes.jeu.exode;
  const planetes: Record<string, string> = textes.jeu.planetes;
  let libres = $state<PlanetePeuplee[] | null>(null);
  let erreur = $state('');
  let sur = $state('');
  let envoi = $state(false);

  async function charger() {
    try {
      libres = (await api.peuplement()).planetes.filter((p) => p.accueille);
      erreur = '';
    } catch (e) {
      erreur = texteErreur(e);
    }
  }
  onMount(() => void charger());

  async function partir(planete: string) {
    if (sur !== planete) {
      sur = planete;
      return;
    }
    envoi = true;
    try {
      await api.exode({ planete });
      // Le catalogue et la carte dépendent de la planète : tout se relit.
      window.location.assign('/');
    } catch (e) {
      sur = '';
      envoi = false;
      await charger();
      erreur = texteErreur(e);
    }
  }
</script>

{#if erreur}<p class="note" role="alert">{erreur}</p>{/if}
{#if libres === null}
  {#if erreur}<button class="btn plein" onclick={() => void charger()}>{textes.jeu.reessayer}</button>{/if}
{:else if libres.length === 0}
  <p class="note">{t.aucune}</p>
  <button class="btn" onclick={() => void charger()}>{textes.jeu.reessayer}</button>
{:else}
  <p class="note">{t.texte}</p>
  <div class="choix">
    {#each libres as p (p.id)}
      <button class="btn" class:plein={sur === p.id} disabled={envoi} onclick={() => void partir(p.id)}>
        {remplir(sur === p.id ? t.sur : t.partir, { planete: planetes[p.id] ?? p.id })}<small>{remplir(p.colons > 1 ? textes.jeu.prologue.colons : textes.jeu.prologue.colon, { n: nombre(p.colons) })}</small>
      </button>
    {/each}
  </div>
{/if}

<style>
  .choix {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
    gap: 10px;
  }
  .btn {
    min-height: 48px;
  }
  .choix .btn {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 2px;
    padding: 8px;
  }
  small {
    font-size: 12px;
    letter-spacing: 0;
    text-transform: none;
    opacity: 0.75;
  }
</style>
