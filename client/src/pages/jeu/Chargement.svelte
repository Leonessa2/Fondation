<script lang="ts">
  // Le chargement d'une flotte au Quai (D545) : de l'Entrepôt vers sa soute. Elle doit être posée à
  // la base. Pendant la prise en main, on n'y voit que les pièces du véhicule à remonter.
  import { agir, enStock, jeu, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { estA, flottesFormees, nomFlotte, soute, souteMax } from '../../lib/flottes';
  import { nombre, poids, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { dessinObjet } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import { ui } from '../../lib/interface.svelte';
  import { pret, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.chargement;
  const tf = textes.jeu.flotte;
  const etape = $derived(vue.etat.tutoriel);
  const debut = $derived(etape < TUTO.LIBRE);
  const flottes = $derived(flottesFormees(vue).filter((f) => estA(f.flotte, jeu.catalogue!.carte.base)));
  const choisie = $derived(flottes.find((f) => f.numero === ui.flotte) ?? flottes[0] ?? null);
  const place = $derived(choisie ? souteMax(choisie.flotte) - soute(choisie.flotte) : 0);

  /** Ce qui se charge : tout, sauf les véhicules, l'IA et ce qui est déjà dans une machine. */
  const objets = $derived(
    jeu.catalogue!.objets.objet.filter(
      (o) =>
        !['vaisseau', 'ia', 'machine'].includes(o.categorie) &&
        (!debut || (o.categorie === 'vehicule' && etape === TUTO.CHARGER_PIECES)) &&
        (vue.etat.entrepot[o.id] ?? 0) >= 1 - 1e-9,
    ),
  );
  /** Les quantités choisies par le joueur (par défaut : tout ce qui tient). */
  let choix = $state<Record<string, number>>({});
  function possible(objet: string, poidsUnite: number): number {
    return Math.max(0, Math.min(enStock(objet), Math.floor(place / poidsUnite + 1e-6)));
  }
  function charger(objet: string, quantite: number) {
    void agir(
      { type: 'charger_soute', flotte: choisie!.numero, objet, quantite },
      remplir(t.charge, { nom: nomObjet(objet) }),
    );
  }
</script>

{#snippet vignette(objet: string, categorie: string)}
  {@const dessin = dessinObjet(objet, categorie)}
  <span class="vignette">
    {#if photoObjet(objet)}<img src={photoObjet(objet)} alt="" />{:else}<Icone trace={dessin.trace} couleur={dessin.couleur} taille={28} />{/if}
  </span>
{/snippet}

<section class="chargement">
  <h3>{t.titre}</h3>
  {#if choisie === null}
    <p class="note">{t.aucune}</p>
  {:else}
    {#if flottes.length > 1}
      <div class="flottes">
        {#each flottes as f (f.numero)}
          <button class="btn sm" aria-pressed={f.numero === choisie.numero} onclick={() => (ui.flotte = f.numero)}>
            {nomFlotte(vue, f.numero)}
          </button>
        {/each}
      </div>
    {/if}
    <div class="cotes">
      <div>
        <p class="lab">{t.entrepot}</p>
        <ul>
          {#each objets as o (o.id)}
            {@const max = possible(o.id, o.poids_kg)}
            {@const combien = Math.max(1, Math.min(max, choix[o.id] ?? max))}
            <li>
              {@render vignette(o.id, o.categorie)}
              <span class="quoi">
                <b>{nomObjet(o.id)}</b>
                <span class="mono">{quantiteCourte(o.id, enStock(o.id))}{o.vrac ? '' : ` · ${poids(o.poids_kg)}`}</span>
                {#if max > 1}
                  <input
                    type="range"
                    min="1"
                    {max}
                    value={combien}
                    aria-label={t.quantite}
                    oninput={(e) => (choix[o.id] = e.currentTarget.valueAsNumber)}
                  />
                {/if}
              </span>
              <button
                class="btn sm"
                class:plein={etape === TUTO.CHARGER_PIECES}
                class:clignote={etape === TUTO.CHARGER_PIECES && pret() && o.id === objets[0].id}
                disabled={jeu.occupe || max < 1}
                onclick={() => charger(o.id, combien)}
              >
                {t.charger}{max > 1 ? ` ${quantiteCourte(o.id, combien)}` : ''}
              </button>
            </li>
          {:else}
            <li class="note">{t.rien}</li>
          {/each}
        </ul>
      </div>
      <div>
        <p class="lab">
          {remplir(t.soute, { nom: nomFlotte(vue, choisie.numero) })}
          <span class="mono">{nombre(soute(choisie.flotte))} / {poids(souteMax(choisie.flotte))}</span>
        </p>
        <ul>
          {#each Object.entries(choisie.flotte.soute) as [objet, quantite] (objet)}
            <li>
              {@render vignette(objet, jeu.catalogue!.objets.objet.find((o) => o.id === objet)?.categorie ?? '')}
              <span class="quoi"><b>{nomObjet(objet)}</b><span class="mono">{quantiteCourte(objet, quantite ?? 0)}</span></span>
            </li>
          {:else}
            <li class="note">{textes.jeu.vehicule.vide}</li>
          {/each}
        </ul>
        {#if !debut && Object.keys(choisie.flotte.soute).length > 0}
          <button
            class="btn sm"
            disabled={jeu.occupe}
            onclick={() => void agir({ type: 'decharger', flotte: choisie.numero }, tf.decharge)}
          >
            {t.vider}
          </button>
        {/if}
      </div>
    </div>
  {/if}
</section>

<style>
  .chargement {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 12px;
    background: rgba(4, 10, 22, 0.6);
    border: 1px solid rgba(120, 190, 255, 0.14);
  }
  h3 {
    font-size: 12px;
    letter-spacing: 3px;
    color: #8fb0d3;
  }
  .flottes {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .cotes {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
    gap: 16px;
  }
  .cotes > div {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 8px;
  }
  ul {
    align-self: stretch;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  li {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 56px;
    padding: 4px 8px 4px 4px;
    border: 1px solid rgba(120, 190, 255, 0.16);
  }
  li.note {
    padding-left: 12px;
  }
  .vignette {
    flex: none;
    display: grid;
    place-items: center;
    width: 62px;
    height: 46px;
    overflow: hidden;
    background: rgba(2, 6, 14, 0.8);
  }
  .vignette img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .quoi {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    font-size: 14px;
  }
  .quoi input {
    width: 100%;
  }
  .mono {
    font: 12px var(--mono);
    color: #7fe8ff;
  }
</style>
