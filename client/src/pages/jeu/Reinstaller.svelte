<script lang="ts">
  // D1188 (Jonathan, 18/12, Q-K280 : « à l'emplacement que le colon choisit ») : la colonie détruite pendant l'absence de
  // son colon attend qu'il choisisse un emplacement libre de la planète, où elle repart réparée.
  import { onMount } from 'svelte';
  import { api, texteErreur } from '../../lib/api';
  import { jeu, nomObjet, reinstaller } from '../../lib/base.svelte';
  import { nombre, remplir } from '../../lib/format';
  import { nomVille } from '../../lib/villes';
  import textes from '../../textes/fr.json';
  import type { EmplacementLibre } from '../../types/EmplacementLibre';

  let { quitter, sortie }: { quitter: () => void; sortie: boolean } = $props();

  const t = textes.jeu;
  let libres = $state<EmplacementLibre[] | null>(null);
  let erreur = $state('');

  /** Les emplacements, par Métropole de rattachement (1 à 3, dans l'ordre des villes du catalogue). */
  const groupes = $derived.by(() => {
    const villes = jeu.catalogue?.metropole.ville ?? [];
    const parVille = new Map<number, EmplacementLibre[]>();
    for (const e of libres ?? []) parVille.set(e.metropole, [...(parVille.get(e.metropole) ?? []), e]);
    return [...parVille.entries()]
      .sort((a, b) => a[0] - b[0])
      .map(([rang, liste]) => ({ ville: villes[rang - 1] ? nomVille(villes[rang - 1].id) : `${rang}`, liste }));
  });

  async function charger(): Promise<void> {
    try {
      libres = await api.emplacementsLibres();
      erreur = '';
    } catch (e) {
      erreur = texteErreur(e);
    }
  }

  async function choisir(lieu: number): Promise<void> {
    // Pris entre-temps : la liste est relue.
    if (!(await reinstaller(lieu))) await charger();
  }

  onMount(() => void charger());
</script>

<div class="panne detruite" role="alert">
  <p class="lab">{t.detruite_k}</p>
  <h1>{t.detruite_titre}</h1>
  <p class="note">{t.detruite_texte}</p>
  {#if erreur}
    <p class="note">{erreur}</p>
    <button class="btn plein" onclick={() => void charger()}>{t.reessayer}</button>
  {:else if libres === null}
    <p class="lab attente" role="status">{t.ouverture}</p>
  {:else if libres.length === 0}
    <p class="note">{t.detruite_aucune}</p>
    <button class="btn plein" onclick={() => void charger()}>{t.reessayer}</button>
  {:else}
    <div class="liste">
      {#each groupes as g (g.ville)}
        <p class="lab">{remplir(t.detruite_metropole, { ville: g.ville })}</p>
        {#each g.liste as e (e.lieu)}
          <div class="place">
            <div>
              <b>{remplir(t.detruite_place, { ordre: e.ordre })}</b>
              <span class="note">{remplir(t.detruite_distance, { km: nombre(e.distance_u / 10, 1) })}</span>
              {#if e.gisements.length > 0}
                <span class="note">{remplir(t.detruite_gisements, { roches: e.gisements.map((r) => nomObjet(r)).join(', ') })}</span>
              {/if}
            </div>
            <button class="btn plein" disabled={jeu.occupe} onclick={() => void choisir(e.lieu)}>{t.detruite_choisir}</button>
          </div>
        {/each}
      {/each}
    </div>
  {/if}
  <button class="btn ghost" onclick={quitter} disabled={sortie}>{t.quitter}</button>
</div>

<style>
  .panne {
    position: relative;
    margin: auto;
    width: min(92vw, 520px);
    max-height: 90vh;
    display: flex;
    flex-direction: column;
    gap: 14px;
    padding: 24px;
    background: rgba(4, 10, 22, 0.78);
    border: 1px solid rgba(120, 190, 255, 0.16);
    backdrop-filter: blur(12px);
  }
  .panne h1 {
    font-size: 22px;
    letter-spacing: 4px;
  }
  .detruite > .lab {
    color: #e0569a;
  }
  .panne > :not(.liste),
  .liste > * {
    flex-shrink: 0;
  }
  .liste {
    flex: 1 1 auto;
    display: flex;
    flex-direction: column;
    gap: 8px;
    overflow-y: auto;
    min-height: 0;
  }
  .place {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 8px 10px;
    border: 1px solid rgba(120, 190, 255, 0.12);
  }
  .place div {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
</style>
