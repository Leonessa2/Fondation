<script lang="ts">
  // Le registre de l'État (D1154), maquette T8 (D1164, D1165) : chaque mouvement d'un stock de l'État, les plus récents
  // en tête, filtré par objet, lieu, cause et durée ; le bilan de la Capitale dit si son stock vaut ce que le registre y a
  // fait entrer et sortir. Dans le panneau d'essai (/admin) et, pour la ligue Logistic, dans l'Entrepôt de la Capitale.
  import { api, ErreurApi } from '../../lib/api';
  import { nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { RegistreEtat } from '../../types/RegistreEtat';

  let { planete, lieu = '' }: { planete: string; lieu?: string } = $props();

  const t = textes.jeu.registre_etat;
  const causes: Record<string, string> = t.causes;
  const durees: Record<string, string> = t.durees;
  const planetes: Record<string, string> = textes.jeu.planetes;

  let objet = $state('');
  let cause = $state('');
  let heures = $state(24);
  let ou = $state('');
  $effect(() => {
    ou = lieu;
  });

  let registre = $state<RegistreEtat | null>(null);
  let etat = $state<'charge' | 'ok' | 'refus' | 'erreur'>('charge');
  $effect(() => {
    const filtre = { objet, lieu: ou, cause, heures };
    etat = 'charge';
    api
      .registreEtat(filtre)
      .then((r) => {
        registre = r;
        etat = 'ok';
      })
      .catch((e: unknown) => (etat = e instanceof ErreurApi && e.statut === 403 ? 'refus' : 'erreur'));
  });

  const quand = (instant: number) =>
    new Date(instant * 1000).toLocaleString('fr-FR', { day: '2-digit', month: '2-digit', hour: '2-digit', minute: '2-digit' });
  const ecarts = $derived(registre ? Object.entries(registre.ecarts).filter(([, e]) => Math.abs(e) > 1e-6) : []);
</script>

<section class="registre">
  <h3>{remplir(t.titre, { planete: planetes[planete] ?? planete })}</h3>
  <p class="aide">{t.aide}</p>
  {#if etat === 'refus'}
    <p class="note">{t.refus}</p>
  {:else if etat === 'erreur'}
    <p class="note">{t.erreur}</p>
  {:else}
    <div class="filtres">
      <label>
        <span>{t.objet}</span>
        <select bind:value={objet}>
          <option value="">{t.tous}</option>
          {#each registre?.objets ?? [] as o (o)}<option value={o}>{nomObjet(o)}</option>{/each}
        </select>
      </label>
      <label>
        <span>{t.lieu}</span>
        <input type="text" bind:value={ou} placeholder={t.tous} spellcheck="false" />
      </label>
      <label>
        <span>{t.cause}</span>
        <select bind:value={cause}>
          <option value="">{t.toutes}</option>
          {#each registre?.causes ?? [] as c (c)}<option value={c}>{causes[c] ?? c}</option>{/each}
        </select>
      </label>
      <label>
        <span>{t.duree}</span>
        <select bind:value={heures}>
          {#each Object.entries(durees) as [h, nom] (h)}<option value={Number(h)}>{nom}</option>{/each}
        </select>
      </label>
      {#if registre}
        <span class="bilan" class:ecart={ecarts.length > 0}>
          {ecarts.length === 0 ? t.bilan_ok : remplir(t.bilan_ecart, { objets: ecarts.map(([o, e]) => `${nomObjet(o)} ${nombre(e, 2)}`).join(', ') })}
        </span>
      {/if}
    </div>
    {#if etat === 'charge' && registre === null}
      <p class="note">{t.charge}</p>
    {:else if registre && registre.lignes.length === 0}
      <p class="note">{t.vide}</p>
    {:else if registre}
      <div class="tableau" role="table">
        <div class="ligne tete" role="row">
          {#each Object.values(t.cols) as c (c)}<span role="columnheader">{c}</span>{/each}
        </div>
        {#each registre.lignes as l, i (i)}
          <div class="ligne" role="row">
            <span class="mono" role="cell">{quand(l.instant)}</span>
            <span role="cell">{nomObjet(l.objet)}</span>
            <span class="mono" role="cell">{quantiteCourte(l.objet, l.quantite)}</span>
            <span class="mono discret" role="cell">{l.de}</span>
            <span class="mono discret" role="cell">{l.vers}</span>
            <span class="discret" class:rouge={l.cause === 'pillage'} role="cell">{causes[l.cause] ?? l.cause}</span>
            <span class="discret" role="cell">{l.reference ?? ''}</span>
          </div>
        {/each}
      </div>
      {#if registre.coupe}<p class="note">{remplir(t.coupe, { n: registre.lignes.length })}</p>{/if}
    {/if}
  {/if}
</section>

<style>
  .registre {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  h3 {
    margin: 0;
    font: 700 14px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
    color: #43d1ff;
  }
  .aide,
  .note {
    margin: 0;
    max-width: 860px;
    font-size: 13px;
    color: #c9dbef;
  }
  .note {
    color: #8fb0d3;
  }
  .filtres {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: 8px 12px;
  }
  .filtres label {
    display: flex;
    flex-direction: column;
    gap: 3px;
    font-size: 11px;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: #a9bcd3;
  }
  .filtres select,
  .filtres input {
    min-height: 32px;
    padding: 4px 8px;
    border: 1px solid rgba(120, 190, 255, 0.25);
    background: rgba(4, 10, 22, 0.74);
    color: #e8f3ff;
    font: 13px var(--corps);
  }
  .filtres input {
    width: 150px;
    font-family: var(--mono);
  }
  .bilan {
    margin-left: auto;
    align-self: center;
    font: 12px var(--mono);
    color: #5fe0a0;
  }
  .bilan.ecart {
    color: #ffb547;
  }
  .tableau {
    padding: 0 12px 4px;
    border: 1px solid rgba(120, 190, 255, 0.2);
    background: rgba(4, 10, 22, 0.74);
    max-height: 420px;
    overflow: auto;
  }
  .ligne.tete {
    position: sticky;
    top: 0;
    background: rgb(6, 12, 24);
  }
  .ligne {
    display: grid;
    grid-template-columns: 96px minmax(100px, 1fr) 80px minmax(130px, 1.2fr) minmax(150px, 1.4fr) 130px minmax(100px, 1fr);
    gap: 10px;
    padding: 5px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.08);
    font-size: 13px;
    color: #e8f3ff;
  }
  .ligne.tete {
    border-top: none;
    padding: 8px 0;
    font: 700 11px/1 var(--corps);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: #a9bcd3;
  }
  .ligne span {
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .mono {
    font-family: var(--mono);
  }
  .discret {
    color: #8fb0d3;
  }
  .rouge {
    color: #ff5f5f;
  }
</style>
