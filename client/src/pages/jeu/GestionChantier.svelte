<script lang="ts">
  // D1301 (Preda, 18/12 : « en tant que compte admin je dois pouvoir gérer les items dans les Superviseurs / Métro /
  // Capitale / infrastructures du gouvernement… comme si un joueur était en charge de ces bâtiments, avec un
  // fonctionnement automatique si personne ne s'en charge ») : qui gère le Chantier d'une structure d'État, ce que garde
  // son Dépôt ; un compte admin y range des robots ouvriers ou les installe, la prend en charge ou la rend à
  // l'automatique. Comme les bastions (D1198).
  import { gererStructure, jeu } from '../../lib/base.svelte';
  import { gereEtat } from '../../lib/etat.svelte';
  import { remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import GestesEntrepot from './GestesEntrepot.svelte';
  import type { ChantierEtat } from '../../types/ChantierEtat';
  import type { GesteStructure } from '../../types/GesteStructure';
  import type { GestionStructure } from '../../types/GestionStructure';
  import type { VueBase } from '../../types/VueBase';

  let {
    vue,
    id,
    chantier,
    planete = jeu.planete,
    onrendu,
  }: {
    vue: VueBase;
    id: string;
    chantier: ChantierEtat | null;
    /** D1412 : la planète de la structure, si ce n'est pas celle de la base. */
    planete?: string;
    // D1303 : la page garde la gestion à jour pour ses autres lignes (Enceinte, Caserne, Dépôt d'une ville).
    onrendu?: (r: { gestion: GestionStructure; robots: number }) => void;
  } = $props();

  const tg = textes.jeu.gestion_etat;
  // Ce que le serveur a rendu après un geste, en attendant la prochaine lecture des Chantiers.
  let rendu = $state<{ gestion: GestionStructure; robots: number } | null>(null);
  $effect(() => {
    void chantier;
    rendu = null;
  });
  const gestion = $derived<GestionStructure>(rendu?.gestion ?? chantier?.gestion ?? { reserve_robots: 0 });
  const robots = $derived(rendu?.robots ?? chantier?.robots ?? 0);
  const gere = $derived(
    gestion.gerant != null && gestion.gere_le != null && vue.maintenant - gestion.gere_le < jeu.catalogue!.front.gestion_abandon_h * 3600,
  );
  // D1407 : un compte admin, ou qui mène le Gouvernement de la planète.
  const admin = $derived(gereEtat(planete));

  async function geste(g: GesteStructure, message: string) {
    const r = await gererStructure(id, g, message, planete);
    if (r) {
      rendu = r;
      onrendu?.(r);
    }
  }
</script>

{#if chantier}
  <div class="gestion" class:geree={gere}>
    <span class="qui">
      <b>{gere ? remplir(tg.gere_par, { nom: gestion.gerant ?? '' }) : tg.automatique}</b>
      <small>{gere ? tg.gere_texte : tg.chantier_auto}</small>
      {#if admin && !gere}<small>{tg.prendre_effet}</small>{/if}
    </span>
    {#if gestion.reserve_robots > 0}
      <span class="reserve">{tg.reserve} {remplir(tg.r_robots, { n: gestion.reserve_robots })}</span>
    {/if}
    {#if admin}
      <span class="gerer">
        <GestesEntrepot
          sorte="robots"
          enPlace={robots}
          auDepot={gestion.reserve_robots}
          onrenvoyer={() => geste({ geste: 'retirer_robots', nombre: 1 }, tg.au_depot)}
          oninstaller={() => geste({ geste: 'affecter_robots', nombre: 1 }, tg.installe)}
        />
        {#if gere}
          <button class="btn sm ghost" disabled={jeu.occupe} onclick={() => geste({ geste: 'rendre_automatique' }, tg.rendu_structure)}>{tg.rendre}</button>
        {:else}
          <button class="btn sm ghost" disabled={jeu.occupe} onclick={() => geste({ geste: 'prendre_en_charge' }, tg.pris_structure)}>{tg.prendre}</button>
        {/if}
      </span>
    {/if}
  </div>
{/if}

<style>
  .gestion {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin-top: 6px;
    padding: 8px 10px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(4, 10, 22, 0.6);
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
  .qui small {
    font-size: 12px;
    color: #8fb0d3;
  }
  .reserve {
    font-size: 12px;
    color: #ffb347;
  }
  .gerer {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  @media (max-width: 900px) {
    .gerer > .btn {
      flex: 1 1 100%;
      height: 44px;
    }
  }
</style>
