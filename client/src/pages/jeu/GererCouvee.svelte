<script lang="ts">
  // D1302 (Preda, 18/12 : « en tant que compte admin je dois pouvoir gérer … les couvées … comme si un joueur
  // était en charge de ces bâtiments, avec un fonctionnement automatique si personne ne s'en charge ; et l'Esprit zerg
  // se servira de tout ce système ») : qui gère la couvée et ses choix ; un compte admin retient ses hordes, leur
  // choisit une cible et une voie, la prend en charge ou la rend à l'automatique. Sans geste pendant 48 h,
  // l'automatique reprend.
  import { gererCouvee, jeu } from '../../lib/base.svelte';
  import { session } from '../../lib/etat.svelte';
  import { remplir } from '../../lib/format';
  import { bastions, nomBastion } from '../../lib/front';
  import textes from '../../textes/fr.json';
  import type { GesteCouvee } from '../../types/GesteCouvee';
  import type { VueBase } from '../../types/VueBase';

  let { vue, ruche }: { vue: VueBase; ruche: number } = $props();

  const tg = textes.jeu.gestion_etat;
  const tc = textes.jeu.gestion_couvee;
  const gestion = $derived(vue.etat.couvees?.[ruche]?.gestion ?? {});
  const gere = $derived(
    gestion.gerant != null && gestion.gere_le != null && vue.maintenant - gestion.gere_le < jeu.catalogue!.front.gestion_abandon_h * 3600,
  );
  const admin = $derived(session.moi?.admin ?? false);
  // Les cibles qu'on lui offre : les bastions, les Superviseurs, la base du compte.
  const cibles = $derived([
    ...bastions().map((_, rang) => ({ id: `bastion:${rang}`, nom: nomBastion(rang) })),
    ...(jeu.catalogue!.carte.superviseurs ?? []).map((_, k) => ({ id: `superviseur:${k}`, nom: remplir(tc.superviseur, { n: k + 1 }) })),
    ...(jeu.nom ? [{ id: `base:${jeu.nom}`, nom: jeu.nom }] : []),
  ]);
  const nomCible = (id: string) => cibles.find((c) => c.id === id)?.nom ?? id.replace(/^base:/, '');
  const voie = $derived(gestion.aerienne === true ? 'air' : gestion.aerienne === false ? 'sol' : 'auto');

  function geste(g: GesteCouvee, message: string) {
    void gererCouvee(ruche, g, message);
  }
  function viser(e: Event) {
    const id = (e.currentTarget as HTMLSelectElement).value;
    geste(id === '' ? { geste: 'viser_auto' } : { geste: 'viser', cible: id }, tc.vise);
  }
  function choisirVoie(e: Event) {
    const v = (e.currentTarget as HTMLSelectElement).value;
    geste({ geste: 'voie', aerienne: v === 'air' ? true : v === 'sol' ? false : undefined }, tc.voie_choisie);
  }
</script>

<div class="gestion" class:geree={gere}>
  <span class="qui">
    <b>{gere ? remplir(tg.gere_par, { nom: gestion.gerant ?? '' }) : tg.automatique}</b>
    <small>{gere ? tc.gere_texte : tc.automatique_texte}</small>
  </span>
  {#if gere}
    <span class="choix">
      {#if gestion.retenue}<span class="retenue">{tc.retenue}</span>{/if}
      <span>{tc.cible} : {gestion.cible ? nomCible(gestion.cible) : tc.auto}</span>
      <span>{tc.voie} : {voie === 'air' ? tc.air : voie === 'sol' ? tc.sol : tc.auto}</span>
    </span>
  {/if}
  {#if admin}
    <span class="gerer">
      {#if gere && gestion.retenue}
        <button class="btn sm" disabled={jeu.occupe} onclick={() => geste({ geste: 'relacher' }, tc.relachee)}>{tc.relacher}</button>
      {:else}
        <button class="btn sm ghost" disabled={jeu.occupe} onclick={() => geste({ geste: 'retenir' }, tc.retenue_faite)}>{tc.retenir}</button>
      {/if}
      <label>
        <span>{tc.cible}</span>
        <select disabled={jeu.occupe} value={gere ? (gestion.cible ?? '') : ''} onchange={viser}>
          <option value="">{tc.auto}</option>
          {#each cibles as c (c.id)}<option value={c.id}>{c.nom}</option>{/each}
        </select>
      </label>
      <label>
        <span>{tc.voie}</span>
        <select disabled={jeu.occupe} value={gere ? voie : 'auto'} onchange={choisirVoie}>
          <option value="auto">{tc.auto}</option>
          <option value="sol">{tc.sol}</option>
          <option value="air">{tc.air}</option>
        </select>
      </label>
      {#if gere}
        <button class="btn sm ghost" disabled={jeu.occupe} onclick={() => geste({ geste: 'rendre_automatique' }, tc.rendue)}>{tg.rendre}</button>
      {:else}
        <button class="btn sm ghost" disabled={jeu.occupe} onclick={() => geste({ geste: 'prendre_en_charge' }, tc.prise)}>{tg.prendre}</button>
      {/if}
    </span>
  {/if}
</div>

<style>
  .gestion {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin-top: 8px;
    padding: 8px 10px;
    border: 1px solid rgba(236, 91, 189, 0.22);
    background: rgba(18, 4, 16, 0.55);
  }
  .gestion.geree {
    border-color: #ffb347;
  }
  .qui {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .qui b {
    font: 700 12px var(--titre);
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: #e8f3ff;
  }
  .qui small,
  .choix {
    font-size: 12px;
    color: #c9a8c0;
  }
  .choix {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 12px;
  }
  .retenue {
    color: #ffb347;
    font-weight: 700;
  }
  .gerer {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: 6px;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 2px;
    font-size: 11px;
    color: #8fb0d3;
  }
  @media (max-width: 900px) {
    .gerer > .btn,
    .gerer label {
      flex: 1 1 100%;
    }
    .gerer > .btn {
      height: 44px;
    }
    .gerer label {
      font-size: 12px;
    }
    .gerer select {
      max-width: none;
      min-height: 44px;
      font-size: 16px;
    }
  }
  select {
    max-width: 180px;
    padding: 4px 6px;
    font-size: 12px;
    color: #e8f3ff;
    background: rgba(4, 10, 22, 0.85);
    border: 1px solid rgba(120, 190, 255, 0.25);
  }
</style>
