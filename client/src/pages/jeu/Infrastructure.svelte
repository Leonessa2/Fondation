<script lang="ts">
  // D1157 : la fiche d'une infrastructure de la carte (« ils sont tous une armure, fortifiés ; même système que les
  // Superviseurs ») : son état, ce qu'elle fait perdre à la Capitale quand elle est abîmée, ses fortifications, et le
  // stock qu'elle vend (à part de celui de la Capitale).
  import { voitEtat } from '../../lib/acces';
  import { api } from '../../lib/api';
  import { agir, jeu } from '../../lib/base.svelte';
  import { CHEMIN_INFRASTRUCTURES } from '../../lib/ecrans';
  import { dureeJeuReel, nombre, poids, remplir } from '../../lib/format';
  import { imageInfra, nomAtelier, nomInfra, nomSorteInfra } from '../../lib/infrastructures';
  import { nomObjet } from '../../lib/base.svelte';
  import Lien from '../../lib/Lien.svelte';
  import { magasinEtat } from '../../lib/missiles';
  import textes from '../../textes/fr.json';
  import type { FicheInfrastructure } from '../../types/FicheInfrastructure';
  import type { VueBase } from '../../types/VueBase';
  import type { ChantierEtat } from '../../types/ChantierEtat';
  import { texteChantier } from '../../lib/chantierEtat';
  import GestionChantier from './GestionChantier.svelte';
  import ReparerAvecFlotte from './ReparerAvecFlotte.svelte';
  import LignesBatiments from './LignesBatiments.svelte';
  import { lignesInfrastructure } from '../../lib/infraEtat';

  let { vue, id }: { vue: VueBase; id: string } = $props();
  const t = textes.jeu.infra;

  let liste = $state<FicheInfrastructure[] | null>(null);
  let erreur = $state(false);
  let essai = $state(0);
  $effect(() => {
    void essai;
    void vue.maintenant;
    api
      .infrastructures(jeu.planete)
      .then((r) => {
        liste = r;
        erreur = false;
      })
      .catch(() => (erreur = true));
  });
  const fiche = $derived(liste?.find((f) => f.id === id) ?? null);

  /** D1767 : ce qu'elle produit pour la Capitale, ses stocks et ses contre-mesures : la ligue Logistic, et qui la gère. */
  const vu = $derived(voitEtat(vue));
  const contre = $derived(vu ? magasinEtat(vue, `infra:${id}`) : null);

  // D1166 (D1164) : sa réparation ; un colon peut donner des plaques de son Entrepôt (autant qu'il en manque).
  const rr = $derived(jeu.catalogue!.capitale.ateliers_capitale.reparation);
  const plaques = $derived(vue.etat.entrepot.plaque ?? 0);
  const manque = $derived(fiche ? Math.max(0, (100 - fiche.etat_pct) * rr.plaques_par_pct) : 0);
  let don = $state(0);
  $effect(() => {
    don = Math.floor(Math.min(plaques, Math.ceil(manque)));
  });
  // D1167 : son Chantier (ses robots ouvriers, les plaques de la Capitale).
  let chantier = $state<ChantierEtat | null>(null);
  $effect(() => {
    const planete = jeu.planete;
    const cible = `infra:${id}`;
    void vue.maintenant;
    api
      .chantiersEtat(planete)
      .then((r) => (chantier = r.find((c) => c.id === cible) ?? null))
      .catch(() => (chantier = null));
  });
  async function donner() {
    if (!fiche || don <= 0) return;
    const ok = await agir({ type: 'donner_plaques_infra', infra: fiche.id, plaques: don }, remplir(t.don_fait, { q: nombre(Math.min(don, manque)) }));
    if (ok) liste = await api.infrastructures(jeu.planete).catch(() => liste);
  }
</script>

<section class="infra">
  <p class="retour"><Lien vers={CHEMIN_INFRASTRUCTURES}>← {t.retour}</Lien></p>
  {#if erreur && liste === null}
    <p class="note" role="alert">{t.erreur}</p>
    <button class="btn relire" onclick={() => (essai += 1)}>{textes.jeu.reessayer}</button>
  {:else if liste === null}
    <p class="note">{t.charge}</p>
  {:else if fiche === null}
    <p class="note">{t.inconnue}</p>
  {:else}
    {@const f = fiche}
    <div class="tete">
      <img src={imageInfra(f.id, f.sorte)} alt="" />
      <div>
        <h2>{nomInfra(f.id)}</h2>
        <p class="sorte">{nomSorteInfra(f.sorte)}</p>
        <div class="jauge"><span class:abimee={f.etat_pct < 100} style:width={`${Math.max(0, Math.min(100, f.etat_pct))}%`}></span></div>
        <p class="ligne"><span>{t.etat}</span><b>{nombre(f.etat_pct)} %</b></p>
      </div>
    </div>
    <div class="blocs">
      {#if vu || f.sorte === 'barrage'}<article>
        <h3>{f.sorte === 'barrage' ? t.barrage_effet : t.effet}</h3>
        {#if f.sorte === 'barrage'}
          <!-- D1458 : ce que fait un barrage, et sa crue s'il a cédé. -->
          {#if f.crue_fin != null}
            <p class="perte">{remplir(t.barrage_crue, { temps: dureeJeuReel(Math.max(0, f.crue_fin - vue.maintenant)) })}</p>
          {:else}
            <p class={f.etat_pct < 99.5 ? 'perte' : 'ok'}>{f.etat_pct < 99.5 ? t.barrage_abime : t.barrage_tient}</p>
          {/if}
          <p class="note">{t.barrage_aide}</p>
          {#if contre}
            <!-- D1820 : son système contre-mesure, contre les missiles des Raiders. -->
            <p class="ligne"><span>{textes.jeu.contremesures_etat.titre}</span><b>{remplir(textes.jeu.contremesures_etat.valeur, contre)}</b></p>
          {/if}
        {:else}
        <p class="ligne">
          <span>{t.sert}</span>
          <b>{f.ateliers.length ? f.ateliers.map(nomAtelier).join(', ') : t.sert_rien}</b>
        </p>
        {#if f.perte_pct > 0.05}
          <p class="perte">{remplir(t.effet_val, { p: nombre(f.perte_pct, 1) })}</p>
        {:else}
          <p class="ok">{t.intacte}</p>
        {/if}
        <p class="note">{remplir(t.effet_max, { p: nombre(f.part_pct) })}</p>
        {/if}
      </article>{/if}
      {#if f.resume}
        <article>
          <h3>{t.armure}</h3>
          <p class="ligne"><span>{remplir(t.niveau, { n: f.resume.niveau })}</span><b></b></p>
          <p class="ligne"><span>{t.defense}</span><b>{nombre(f.resume.defense_points)} · {nombre(f.resume.blindage_pct)} %</b></p>
          <p class="ligne"><span>{t.pv}</span><b>{nombre(f.resume.pv)}</b></p>
          <p class="ligne"><span>{t.puissance}</span><b>{nombre(f.resume.puissance)}</b></p>
        </article>
      {/if}
      <!-- D1166 (D1164) : la réparation, et le don de plaques d'un colon. -->
      <article>
        <h3>{textes.jeu.chantier_etat.nom}</h3>
        {#if chantier}
          <p class="ligne"><span>{remplir(textes.jeu.chantier_etat.robots, { n: chantier.robots })}</span><b></b></p>
          {#each texteChantier(chantier, f.etat_pct, vue.maintenant).split(' · ') as ligne (ligne)}<p class="note">{ligne}</p>{/each}
        {/if}
        {#if f.sorte !== 'barrage'}
        <ReparerAvecFlotte {vue} cible={`infra:${f.id}`} point={f.point} abimee={f.etat_pct < 99.95} />
        <GestionChantier {vue} id={`infra:${f.id}`} {chantier} />
        {/if}
        {#if f.etat_pct < 99.95}
          <p class="note">{remplir(t.manque, { q: nombre(Math.ceil(manque)), n: nombre(plaques) })}</p>
          <div class="don">
            <input type="number" min="1" step="1" max={Math.floor(plaques)} bind:value={don} aria-label={t.don_quantite} />
            <button class="btn plein" disabled={jeu.occupe || don <= 0 || plaques <= 0} onclick={() => void donner()}>{t.donner}</button>
          </div>
          <p class="note">{f.sorte === 'barrage' ? t.barrage_reparer : t.reparer_aide}</p>
        {:else if f.sorte === 'barrage'}
          <p class="note">{t.barrage_reparer}</p>
        {/if}
      </article>
      {#if f.sorte !== 'barrage'}
      <article>
        <h3>{vu ? t.stock : t.en_vente}</h3>
        {#if f.articles.length === 0}
          <p class="note">{t.rien_a_vendre}</p>
        {:else}
          {#each f.articles as a, i (a.objet)}
            <p class="ligne">
              <span>{nomObjet(a.objet)} · {remplir(t.prix, { p: nombre(a.prix_tx, 2) })}</span>
              <b>{vu ? remplir(t.stock_val, { q: poids(f.stock_kg[i] ?? 0), max: poids(f.stock_max_kg) }) : ''}</b>
            </p>
          {/each}
        {/if}
      </article>
      {/if}
    </div>
    <!-- D1193 (Preda, 18/12) : son infrastructure, Chantier, Enceinte, Caserne, Dépôt, Commandement ; un niveau fixe, le
         cinquième du sien (PROVISOIRE, Q-K291). -->
    {#if f.sorte !== 'barrage'}
    <div class="bat">
      <LignesBatiments
        titre={textes.jeu.batiments_etat.titre}
        lignes={lignesInfrastructure(f.id, {
          chantier,
          etatPct: f.etat_pct,
          maintenant: vue.maintenant,
          tourelles: 0,
          niveauFixe: Math.max(1, Math.round((f.resume?.niveau ?? 40) / 5)),
        })}
      />
    </div>
    {/if}
  {/if}
</section>

<style>
  .don {
    display: flex;
    gap: 8px;
    align-items: center;
  }
  .don input {
    width: 96px;
    min-height: 36px;
    padding: 4px 8px;
    border: 1px solid rgba(120, 190, 255, 0.25);
    background: rgba(4, 10, 22, 0.74);
    color: #e8f3ff;
    font: 14px var(--mono);
  }
  .relire {
    align-self: flex-start;
  }
  .infra {
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding: 0 14px 18px 18px;
  }
  .retour {
    margin: 0;
    font-size: 13px;
  }
  .note {
    margin: 0;
    font-size: 13px;
    color: #8fb0d3;
  }
  .tete {
    display: flex;
    gap: 18px;
    align-items: stretch;
  }
  .tete img {
    width: 260px;
    height: 150px;
    object-fit: cover;
    filter: saturate(0.75) brightness(0.85);
    border: 1px solid rgba(120, 190, 255, 0.18);
  }
  .tete > div {
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-width: 260px;
  }
  h2 {
    margin: 0;
    font: 600 24px/1.2 var(--corps);
    color: #fff;
  }
  .sorte {
    margin: 0;
    font-size: 12px;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  .jauge {
    height: 8px;
    background: rgba(120, 190, 255, 0.12);
  }
  .jauge span {
    display: block;
    height: 100%;
    background: #43d1ff;
  }
  .jauge span.abimee {
    background: #ffb547;
  }
  .blocs {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
    gap: 14px;
  }
  article {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 12px 14px 14px;
    border: 1px solid rgba(120, 190, 255, 0.18);
    background: rgba(8, 18, 32, 0.72);
  }
  h3 {
    margin: 0 0 4px;
    font: 600 14px/1.2 var(--corps);
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: #7fe8ff;
  }
  .ligne {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    margin: 0;
    font-size: 13px;
    color: #8fb0d3;
  }
  .ligne b {
    font-weight: 400;
    font-family: var(--mono, 'Share Tech Mono', monospace);
    color: #e8f3ff;
    text-align: right;
  }
  .perte {
    margin: 0;
    font-size: 13px;
    color: #ffb547;
  }
  .ok {
    margin: 0;
    font-size: 13px;
    color: #5fe0a0;
  }
  .bat {
    margin-top: 18px;
  }
  @media (max-width: 900px) {
    .infra {
      padding: 8px 10px 18px;
    }
    .retour :global(a) {
      display: inline-flex;
      align-items: center;
      min-height: 44px;
    }
    .tete {
      flex-direction: column;
      gap: 12px;
    }
    .tete img {
      width: 100%;
    }
    .tete > div {
      min-width: 0;
    }
    .blocs {
      grid-template-columns: minmax(0, 1fr);
    }
    .don input {
      min-height: 44px;
      font-size: 16px;
    }
    .don .btn {
      flex: 1;
      height: 44px;
    }
  }
</style>
