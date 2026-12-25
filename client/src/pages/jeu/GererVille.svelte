<script lang="ts">
  // D1303 (Preda, 19/12, Q-K302 : « Contenus des villes ») : l'Enceinte (ses tourelles), la Caserne (ses escouades
  // de Prédaciens) et le Dépôt (ce qu'on y a rangé) d'une Métropole ou de la Capitale. Un compte admin range au Dépôt
  // ou réinstalle ; sans gérant, tout est en place. Un sabotage ne trouve que ce qui est en place.
  import { fiche, gererStructure, jeu, nomObjet } from '../../lib/base.svelte';
  import { nombre } from '../../lib/format';
  import GestesEntrepot from './GestesEntrepot.svelte';
  import ZoneStockage from './ZoneStockage.svelte';
  import { tourellesStructure } from '../../lib/batimentsEtat';
  import { voitEtat } from '../../lib/acces';
  import { gereEtat } from '../../lib/etat.svelte';
  import { remplir } from '../../lib/format';
  import { etatEscouades } from '../../lib/flottes';
  import textes from '../../textes/fr.json';
  import type { ChantierEtat } from '../../types/ChantierEtat';
  import type { GesteStructure } from '../../types/GesteStructure';
  import type { GestionStructure } from '../../types/GestionStructure';

  let {
    id,
    chantier,
    partie,
    planete = jeu.planete,
    onrendu,
    capitale = null,
    onstock,
  }: {
    id: string;
    chantier: ChantierEtat | null;
    partie: 'enceinte' | 'caserne' | 'depot';
    /** D1412 : la planète de la ville, si ce n'est pas celle de la base. */
    planete?: string;
    onrendu: (r: { gestion: GestionStructure; robots: number }) => void;
    /** D1304 : le Chantier de la Capitale (son stock, d'où une Métropole fait venir). */
    capitale?: ChantierEtat | null;
    /** D1304 : après un transfert, la page relit les stocks. */
    onstock?: () => void;
  } = $props();

  const tg = textes.jeu.gestion_etat;
  const sorte = $derived(id === 'capitale' ? 'capitale' : 'metropole');
  const gestion = $derived<GestionStructure>(chantier?.gestion ?? { reserve_robots: 0 });
  // D1407 : un compte admin, ou qui mène le Gouvernement de la planète.
  const admin = $derived(gereEtat(planete));
  const total = $derived(partie === 'enceinte' ? tourellesStructure(sorte).length : (jeu.catalogue!.front.escouades_villes[sorte] ?? 0));
  const auDepot = $derived(partie === 'enceinte' ? (gestion.reserve_tourelles ?? 0) : (gestion.reserve_escouades ?? 0));
  // D1304 : les escouades mortes au combat manquent jusqu'à ce que la Caserne les reforme.
  // D1305 : une morte est morte : seule une nouvelle, envoyée par la Capitale, prend sa place.
  const perdues = $derived(partie === 'caserne' ? Math.ceil(gestion.escouades_perdues ?? 0) : 0);
  const enPlace = $derived(Math.max(0, total - auDepot - perdues));
  /** D1431 : l'état de ses escouades, blessées aux combats. */
  const etatTroupes = $derived(partie === 'caserne' ? etatEscouades(gestion.blesses, jeu.vue?.maintenant ?? 0) : 100);
  // D1304 : son stock, en deux : le Dépôt (objets) et la Cuve (liquides).
  const ts = textes.jeu.gestion_etat;
  const stock = $derived(Object.entries(chantier?.stock ?? {}) as [string, number][]);
  const solides = $derived(stock.filter(([o]) => !fiche(o)?.liquide));
  const liquides = $derived(stock.filter(([o]) => fiche(o)?.liquide));
  const kg = (l: [string, number][]) => l.reduce((s, [o, q]) => s + q * (fiche(o)?.poids_kg ?? 1), 0);
  const metropole = $derived(id.startsWith('metropole:'));
  const deLaCapitale = $derived(Object.entries(capitale?.stock ?? {}) as [string, number][]);
  // D1305 : ce qui est en route vers elle (train puis convoi), et la place de son Dépôt et de sa Cuve.
  const enRoute = $derived(Object.entries(chantier?.en_route ?? {}) as [string, number][]);
  const capDepot = $derived(chantier?.capacite_depot_kg ?? 0);
  const capCuve = $derived(chantier?.capacite_cuve_kg ?? 0);
  let objetVenir = $state('');
  let objetRenvoi = $state('');
  let quantite = $state(1);
  async function transferer(objet: string, versVille: boolean) {
    if (!objet || !(quantite > 0)) return;
    const r = await gererStructure(id, { geste: 'transferer', objet, quantite, vers_ville: versVille }, versVille ? ts.venu : ts.renvoye, planete);
    if (r) {
      onrendu(r);
      onstock?.();
    }
  }
  const gestes = $derived(partie === 'enceinte' ? (['poser_tourelles', 'retirer_tourelles'] as const) : (['affecter_escouades', 'retirer_escouades'] as const));
  const reserves = $derived(
    [
      gestion.reserve_tourelles ? remplir(tg.r_tourelles, { n: gestion.reserve_tourelles }) : null,
      gestion.reserve_robots ? remplir(tg.r_robots, { n: gestion.reserve_robots }) : null,
      gestion.reserve_escouades ? remplir(tg.r_escouades, { n: gestion.reserve_escouades }) : null,
    ].filter((x): x is string => x !== null),
  );

  async function geste(g: GesteStructure, message: string) {
    const r = await gererStructure(id, g, message, planete);
    if (r) onrendu(r);
  }
</script>

{#if chantier && jeu.vue && voitEtat(jeu.vue)}
  <!-- D1767 : ses troupes, ses tourelles et son stock (rations, contre-mesures), à la ligue Logistic et à qui la gère. -->
  <div class="ville">
    {#if partie === 'depot'}
      <span class={reserves.length > 0 ? 'reserve' : 'calme'}>{reserves.length > 0 ? `${tg.reserve} ${reserves.join(' · ')}` : tg.depot_vide}</span>
      <!-- D1304 : son stock d'objets (le Dépôt) et ses liquides (la Cuve). -->
      <b class="zone">{ts.son_depot}{#if capDepot > 0} · {nombre(Math.round(kg(solides)))} / {nombre(Math.round(capDepot))} kg{/if}</b>
      <ZoneStockage contenu={solides} charge={kg(solides)} capacite={capDepot > 0 ? capDepot : Math.max(1, kg(solides))} titre={false} />
      <b class="zone">{ts.sa_cuve}{#if capCuve > 0} · {nombre(Math.round(kg(liquides)))} / {nombre(Math.round(capCuve))} kg{/if}</b>
      <ZoneStockage contenu={liquides} charge={kg(liquides)} capacite={capCuve > 0 ? capCuve : Math.max(1, kg(liquides))} titre={false} />
      {#if enRoute.length > 0}
        <span class="route">{ts.en_route} {enRoute.map(([o, q]) => `${nomObjet(o)} ×${nombre(q)}`).join(' · ')}</span>
      {/if}
      {#if admin && metropole}
        <span class="gerer">
          <label>
            <span>{ts.quantite}</span>
            <input type="number" min="1" step="1" bind:value={quantite} />
          </label>
          <label>
            <span>{ts.de_la_capitale}</span>
            <select bind:value={objetVenir}>
              <option value="">—</option>
              {#each deLaCapitale as [o, q] (o)}<option value={o}>{nomObjet(o)} ({Math.floor(q)})</option>{/each}
            </select>
          </label>
          <button class="btn sm" disabled={jeu.occupe || !objetVenir} onclick={() => transferer(objetVenir, true)}>{ts.faire_venir}</button>
          <label>
            <span>{ts.vers_la_capitale}</span>
            <select bind:value={objetRenvoi}>
              <option value="">—</option>
              {#each stock as [o, q] (o)}<option value={o}>{nomObjet(o)} ({Math.floor(q)})</option>{/each}
            </select>
          </label>
          <button class="btn sm ghost" disabled={jeu.occupe || !objetRenvoi} onclick={() => transferer(objetRenvoi, false)}>{ts.renvoyer}</button>
        </span>
      {/if}
    {:else}
      <span class="compte">
        {remplir(partie === 'enceinte' ? tg.tourelles_en_place : tg.escouades_en_place, { n: enPlace, total })}
        {#if auDepot > 0}<em>· {remplir(tg.au_depot_n, { n: auDepot })}</em>{/if}
        {#if etatTroupes < 99.5}<em>{remplir(textes.jeu.front.escouades_etat, { n: nombre(etatTroupes) })}</em>{/if}
        {#if perdues > 0}<em class="mortes">· {remplir(tg.mortes_n, { n: perdues })}</em>{/if}
      </span>
      {#if admin && total > 0}
        <span class="gerer">
          <GestesEntrepot
            sorte={partie === 'enceinte' ? 'tourelles' : 'escouades'}
            {enPlace}
            {auDepot}
            onrenvoyer={() => geste({ geste: gestes[1], nombre: 1 }, tg.au_depot)}
            oninstaller={() => geste({ geste: gestes[0], nombre: 1 }, tg.installe)}
          />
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
  .route {
    color: #7fd3ff;
  }
  .compte em.mortes {
    color: #ff6b78;
  }
  .zone {
    margin-top: 4px;
    font: 700 11px var(--titre);
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 2px;
    font-size: 11px;
    color: #8fb0d3;
  }
  select,
  input {
    max-width: 170px;
    padding: 4px 6px;
    font-size: 12px;
    color: #e8f3ff;
    background: rgba(4, 10, 22, 0.85);
    border: 1px solid rgba(120, 190, 255, 0.25);
  }
  input {
    width: 70px;
  }
  @media (max-width: 900px) {
    label {
      flex: 1 1 100%;
      font-size: 12px;
    }
    select,
    input {
      width: 100%;
      max-width: none;
      min-height: 44px;
      font-size: 16px;
    }
    .gerer > .btn {
      flex: 1 1 100%;
      height: 44px;
    }
  }
  .gerer {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: 6px;
  }
</style>
