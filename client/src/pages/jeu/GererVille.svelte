<script lang="ts">
  // D1303 (Jonathan, 19/12, Q-K302 : « Contenus des villes ») : l'Enceinte (ses tourelles), la Caserne (ses escouades
  // de Prédaciens) et le Dépôt (ce qu'on y a rangé) d'une Métropole ou de la Capitale. Un compte admin range au Dépôt
  // ou réinstalle ; sans gérant, tout est en place. Un sabotage ne trouve que ce qui est en place.
  import { gererStructure, jeu } from '../../lib/base.svelte';
  import { tourellesStructure } from '../../lib/batimentsEtat';
  import { session } from '../../lib/etat.svelte';
  import { remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { ChantierEtat } from '../../types/ChantierEtat';
  import type { GesteStructure } from '../../types/GesteStructure';
  import type { GestionStructure } from '../../types/GestionStructure';

  let {
    id,
    chantier,
    partie,
    onrendu,
  }: {
    id: string;
    chantier: ChantierEtat | null;
    partie: 'enceinte' | 'caserne' | 'depot';
    onrendu: (r: { gestion: GestionStructure; robots: number }) => void;
  } = $props();

  const tg = textes.jeu.gestion_etat;
  const sorte = $derived(id === 'capitale' ? 'capitale' : 'metropole');
  const gestion = $derived<GestionStructure>(chantier?.gestion ?? { reserve_robots: 0 });
  const admin = $derived(session.moi?.admin ?? false);
  const total = $derived(partie === 'enceinte' ? tourellesStructure(sorte).length : (jeu.catalogue!.front.escouades_villes[sorte] ?? 0));
  const auDepot = $derived(partie === 'enceinte' ? (gestion.reserve_tourelles ?? 0) : (gestion.reserve_escouades ?? 0));
  const enPlace = $derived(Math.max(0, total - auDepot));
  const gestes = $derived(partie === 'enceinte' ? (['poser_tourelles', 'retirer_tourelles'] as const) : (['affecter_escouades', 'retirer_escouades'] as const));
  const reserves = $derived(
    [
      gestion.reserve_tourelles ? remplir(tg.r_tourelles, { n: gestion.reserve_tourelles }) : null,
      gestion.reserve_robots ? remplir(tg.r_robots, { n: gestion.reserve_robots }) : null,
      gestion.reserve_escouades ? remplir(tg.r_escouades, { n: gestion.reserve_escouades }) : null,
    ].filter((x): x is string => x !== null),
  );

  async function geste(g: GesteStructure, message: string) {
    const r = await gererStructure(id, g, message);
    if (r) onrendu(r);
  }
</script>

{#if chantier}
  <div class="ville">
    {#if partie === 'depot'}
      <span class={reserves.length > 0 ? 'reserve' : 'calme'}>{reserves.length > 0 ? `${tg.reserve} ${reserves.join(' · ')}` : tg.depot_vide}</span>
    {:else}
      <span class="compte">
        {remplir(partie === 'enceinte' ? tg.tourelles_en_place : tg.escouades_en_place, { n: enPlace, total })}
        {#if auDepot > 0}<em>· {remplir(tg.au_depot_n, { n: auDepot })}</em>{/if}
      </span>
      {#if admin && total > 0}
        <span class="gerer">
          <button class="btn sm ghost" disabled={jeu.occupe || enPlace < 1} onclick={() => geste({ geste: gestes[1], nombre: 1 }, tg.au_depot)}>{tg.vers_depot}</button>
          <button class="btn sm" disabled={jeu.occupe || auDepot < 1} onclick={() => geste({ geste: gestes[0], nombre: 1 }, tg.installe)}>{tg.depuis_depot}</button>
        </span>
      {/if}
    {/if}
  </div>
{/if}

<style>
  .ville {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin-top: 6px;
    font-size: 12px;
  }
  .compte {
    color: #cfe3f7;
  }
  .compte em {
    font-style: normal;
    color: #ffb347;
  }
  .reserve {
    color: #ffb347;
  }
  .calme {
    color: #8fb0d3;
  }
  .gerer {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
</style>
