<script lang="ts">
  // Les locations des enseignes (D986 ; Preda, N8) : Sellr loue des ROBX, posés tout de suite sur la Foreuse et
  // rendus à la fin ; Open Security loue des tourelles armées ; Agency loue une équipe d'ouvriers à la mission. Une
  // durée au choix (D963 : pas une fin au changement de saison).
  import { pasEncoreRenouvelable } from '../../lib/renouvellement';
  import { agir, jeu, nomObjet } from '../../lib/base.svelte';
  import { nombre, remplir } from '../../lib/format';
  import { TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { VueBase } from '../../types/VueBase';
  import { echeance } from './institutions';

  let { vue, compagnie }: { vue: VueBase; compagnie: 'sellr' | 'open_security' | 'agency' } = $props();

  const t = textes.jeu.locations;
  const noms: Record<string, { nom: string }> = textes.jeu.batiments;
  const r = jeu.catalogue!.metropole.locations;
  const libre = $derived(vue.etat.tutoriel >= TUTO.LIBRE);

  let duree = $state(0);
  let nombres = $state<Record<string, number>>({});
  const n = (cle: string) => Math.max(1, Math.floor(nombres[cle] ?? 1));
  const jours = $derived(r.durees_j[duree] ?? 1);
  /** D1191 : la fin la plus lointaine des locations de cette chose (comme `locations::fin_location`). */
  function finLocation(genre: string, cle: string | number): number {
    return Math.max(
      0,
      ...vue.etat.locations
        .filter((l) => l.loue.genre === genre && (genre === 'robot' ? 'generation' in l.loue && l.loue.generation === cle : 'objet' in l.loue && l.loue.objet === cle))
        .map((l) => l.fin),
    );
  }

  // Les places libres de la Foreuse (comme `places_robots` du moteur).
  const places = $derived.by(() => {
    const f = jeu.catalogue!.production.foreuse;
    const niveau = vue.etat.batiments.foreuse?.niveau ?? 0;
    const total = niveau === 0 ? f.places_niveau_0 : (f.cases_base + Math.floor(niveau / f.cases_tous_les)) * f.robots_par_case;
    return Math.max(0, total - vue.etat.foreuse.robots.length);
  });
  const louees = $derived(
    vue.etat.locations
      .filter((l) => l.fin > vue.maintenant)
      .filter((l) =>
        compagnie === 'sellr' ? l.loue.genre === 'robot' : compagnie === 'open_security' ? l.loue.genre === 'tourelle' : l.loue.genre === 'equipe',
      ),
  );
  const tourellesLouees = $derived(
    vue.etat.locations.filter((l) => l.loue.genre === 'tourelle' && l.fin > vue.maintenant).reduce((s, l) => s + l.nombre, 0),
  );
  /** Les bâtiments qui attendent après une amélioration (l'équipe d'Agency peut écourter l'attente). */
  const enAttente = $derived(
    Object.entries(vue.etat.batiments)
      .filter(([, b]) => b.fin_recharge > vue.maintenant)
      .map(([id, b]) => ({ id: id as IdBatiment, reste: b.fin_recharge - vue.maintenant, niveau: b.niveau })),
  );
  const equipeAuChantier = $derived(louees.length > 0);

  /** D1432 (Z7) : un bouton éteint dit pourquoi : déjà loué, plus de place, ou pas assez de TX. */
  function raison(fin: number, reste: number, veut: number, prix: number, plein: string): string | null {
    const attente = pasEncoreRenouvelable(vue, fin);
    if (attente !== null) return attente;
    if (reste < 1) return plein;
    if (veut > reste) return remplir(reste === 1 ? t.reste_une : t.reste_n, { n: reste });
    return manque(prix);
  }
  function manque(prix: number): string | null {
    return vue.etat.tx < prix ? remplir(textes.jeu.ville_v5.manque, { tx: nombre(prix - vue.etat.tx) }) : null;
  }

  function libelle(l: (typeof vue.etat.locations)[number]): string {
    if (l.loue.genre === 'robot') return remplir(t.robx, { n: l.nombre, gen: l.loue.generation });
    if (l.loue.genre === 'tourelle') return `${l.nombre} × ${nomObjet(l.loue.objet)}`;
    return t.equipe_chantier;
  }
</script>

{#if libre}
  <section class="locations">
    <header>
      <h3>{t.titre}</h3>
      {#if compagnie !== 'agency'}
        <div class="durees" role="radiogroup" aria-label={t.duree}>
          {#each r.durees_j as j, i (j)}
            <button role="radio" aria-checked={duree === i} class:choisi={duree === i} onclick={() => (duree = i)}>
              {remplir(j > 1 ? t.jours : t.jour, { n: j })}
            </button>
          {/each}
        </div>
      {/if}
    </header>

    {#if compagnie === 'sellr'}
      <p class="aide">{remplir(t.aide_sellr, { places })}</p>
      {#each r.robot as robot (robot.generation)}
        {@const cle = `robot${robot.generation}`}
        {@const prix = robot.prix_jour_tx * jours * n(cle)}
        {@const non = raison(finLocation('robot', robot.generation), places, n(cle), prix, t.plus_de_place)}
        <div class="ligne">
          <b>{remplir(t.robx_nom, { gen: robot.generation })}</b>
          <span>{remplir(t.par_jour, { tx: nombre(robot.prix_jour_tx) })}</span>
          <input type="number" min="1" max={Math.max(1, places)} aria-label={t.nombre} value={n(cle)} oninput={(e) => (nombres[cle] = Number((e.currentTarget as HTMLInputElement).value))} />
          <button
            class="btn sm"
            disabled={jeu.occupe || non !== null}
            onclick={() => void agir({ type: 'louer_robots', generation: robot.generation, nombre: n(cle), duree }, t.loue)}
          >
            {non ?? remplir(t.louer, { tx: nombre(prix) })}
          </button>
        </div>
      {/each}
    {:else if compagnie === 'open_security'}
      <p class="aide">{remplir(t.aide_securite, { n: tourellesLouees, max: r.tourelles_max })}</p>
      {#each r.tourelle as tour (tour.objet)}
        {@const prix = tour.prix_jour_tx * jours * n(tour.objet)}
        {@const non = raison(finLocation('tourelle', tour.objet), r.tourelles_max - tourellesLouees, n(tour.objet), prix, t.plus_de_tourelle)}
        <div class="ligne">
          <b>{nomObjet(tour.objet)}</b>
          <span>{remplir(t.par_jour, { tx: nombre(tour.prix_jour_tx) })}</span>
          <input type="number" min="1" max={r.tourelles_max} aria-label={t.nombre} value={n(tour.objet)} oninput={(e) => (nombres[tour.objet] = Number((e.currentTarget as HTMLInputElement).value))} />
          <button
            class="btn sm"
            disabled={jeu.occupe || non !== null}
            onclick={() => void agir({ type: 'louer_tourelles', objet: tour.objet, nombre: n(tour.objet), duree }, t.loue)}
          >
            {non ?? remplir(t.louer, { tx: nombre(prix) })}
          </button>
        </div>
      {/each}
    {:else}
      <p class="aide">{remplir(t.aide_agency, { pct: nombre(r.equipe_pct) })}</p>
      {#if enAttente.length === 0}
        <p class="vide">{t.aucune_attente}</p>
      {/if}
      {#each enAttente as b (b.id)}
        {@const prix = r.equipe_tx + r.equipe_par_niveau_tx * b.niveau}
        <div class="ligne">
          <b>{noms[b.id]?.nom ?? b.id}</b>
          <span>{remplir(t.attente, { temps: echeance(b.reste) })}</span>
          <button
            class="btn sm"
            disabled={jeu.occupe || vue.etat.tx < prix}
            onclick={() => void agir({ type: 'equipe_batiment', batiment: b.id }, t.equipe_envoyee)}
          >
            {manque(prix) ?? remplir(t.envoyer, { tx: nombre(prix) })}
          </button>
        </div>
      {/each}
      <div class="ligne">
        <b>{t.equipe_chantier}</b>
        <span>{remplir(t.chantier_detail, { pct: nombre(r.equipe_chantier_pct), h: nombre(r.equipe_chantier_h) })}</span>
        <button
          class="btn sm"
          disabled={jeu.occupe || equipeAuChantier || vue.etat.tx < r.equipe_chantier_tx}
          onclick={() => void agir({ type: 'equipe_chantier' }, t.equipe_envoyee)}
        >
          {equipeAuChantier ? t.deja_envoyee : (manque(r.equipe_chantier_tx) ?? remplir(t.envoyer, { tx: nombre(r.equipe_chantier_tx) }))}
        </button>
      </div>
    {/if}

    {#if louees.length > 0}
      <ul class="en-cours">
        {#each louees as l, i (i)}
          <li>{libelle(l)} · <span>{remplir(t.fin, { temps: echeance(l.fin - vue.maintenant) })}</span></li>
        {/each}
      </ul>
    {/if}
  </section>
{/if}

<style>
  .locations {
    display: grid;
    gap: 8px;
    /* Sous la carte de l'en-tête de l'enseigne, qui déborde un peu sur le contenu. */
    margin: 26px 0 16px;
    padding: 12px 14px;
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 8px;
    background: rgba(255, 255, 255, 0.03);
  }
  header {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
    align-items: center;
    justify-content: space-between;
  }
  h3 {
    margin: 0;
    font: 600 12px var(--titre);
    letter-spacing: 0.1em;
    text-transform: uppercase;
  }
  .durees {
    display: flex;
    gap: 4px;
  }
  .durees button {
    padding: 3px 10px;
    font: 12px var(--mono);
    color: inherit;
    background: transparent;
    border: 1px solid rgba(255, 255, 255, 0.18);
    border-radius: 4px;
    cursor: pointer;
  }
  .durees button.choisi {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.12);
  }
  .aide,
  .vide {
    margin: 0;
    font-size: 12px;
    opacity: 0.8;
  }
  .ligne {
    display: grid;
    grid-template-columns: minmax(140px, 1fr) auto auto auto;
    gap: 10px;
    align-items: center;
    font-size: 13px;
  }
  .ligne span {
    font-family: var(--mono);
    opacity: 0.85;
  }
  input {
    width: 60px;
    font: 13px var(--mono);
    color: inherit;
    background: rgba(0, 0, 0, 0.3);
    border: 1px solid rgba(255, 255, 255, 0.15);
    border-radius: 4px;
    padding: 4px 6px;
  }
  .en-cours {
    margin: 4px 0 0;
    padding: 0;
    list-style: none;
    font-size: 12px;
  }
  .en-cours span {
    font-family: var(--mono);
    color: #5be49b;
  }
  /* D1432 (Z18, M14) : au téléphone, chaque location s'empile. */
  @media (max-width: 900px) {
    .locations {
      margin-inline: 12px;
    }
    .durees {
      width: 100%;
    }
    .durees button {
      flex: 1;
      min-height: 44px;
      padding: 3px 4px;
    }
    .ligne {
      grid-template-columns: minmax(0, 1fr) 80px;
      padding-top: 10px;
      border-top: 1px solid rgba(255, 255, 255, 0.1);
    }
    .ligne b {
      grid-column: 1;
    }
    .ligne span {
      grid-column: 1;
      grid-row: 2;
    }
    .ligne input {
      grid-column: 2;
      grid-row: 1 / span 2;
      width: 100%;
      height: 44px;
      font-size: 16px;
    }
    .ligne .btn {
      font-size: 13px;
      grid-column: 1 / -1;
      height: auto;
      min-height: 44px;
      white-space: normal;
    }
  }
</style>
