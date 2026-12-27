<script lang="ts">
  import { monnaie } from '../../lib/monnaie.svelte';
  // D1432 (Z3) : au téléphone, le panier de l'enseigne ouverte tient sur une ligne au bas de la page, « 1 article ·
  // 15 TX », qui se déplie : quantités, total, solde et commande. Sur PC, il reste dans le visiophone (Visio, D574),
  // avec les mêmes gestes.
  import { agir, fiche, jeu, nomObjet } from '../../lib/base.svelte';
  import { cheminCompagnie } from '../../lib/ecrans';
  import { flottesFormees, nomFlotte, soute, souteMax, villeDe } from '../../lib/flottes';
  import { nombre, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import Lien from '../../lib/Lien.svelte';
  import { comptePanier, enseignesAvecPanier, noterPanier, pasPanier, reglerPanier, suiteCombustible, viderPanier } from '../../lib/ventes.svelte';
  import { trajet } from '../../lib/villes';
  import MarqueBatiment from '../../lib/MarqueBatiment.svelte';
  import textes from '../../textes/fr.json';
  import type { Ville } from '../../types/Ville';
  import type { VueBase } from '../../types/VueBase';
  import QuantitePanier from './QuantitePanier.svelte';
  import VersSellr from './VersSellr.svelte';

  let { vue, ville, enseigne }: { vue: VueBase; ville: Ville; enseigne: string } = $props();

  const t = textes.jeu.ventes;
  const tv = textes.jeu.ville_v5;
  const compagnies: Record<string, { nom: string }> = textes.jeu.compagnies;
  const catalogue = jeu.catalogue!;
  const nom = (id: string) => compagnies[id]?.nom ?? id;

  let ouvert = $state(false);
  const compte = $derived(comptePanier(vue, catalogue, enseigne, ville.id));
  const autres = $derived(enseignesAvecPanier().filter((e) => e !== enseigne));
  const manque = $derived(compte.total - vue.etat.tx);
  const quaisPris = $derived(
    vue.etat.commandes.length >= catalogue.metropole.regles.quais_base + (vue.etat.batiments.quai?.niveau ?? 0),
  );
  // D964 : une flotte arrêtée dans la ville l'emporte dans sa soute, sans livraison.
  const flotte = $derived(flottesFormees(vue).find((f) => villeDe(f.flotte) === ville.id) ?? null);
  const poids = $derived(compte.lignes.reduce((s, l) => s + l.quantite * (fiche(l.objet)?.poids_kg ?? 1), 0));
  const libres = $derived(flotte === null ? 0 : souteMax(flotte.flotte) - soute(flotte.flotte));
  const sansLivraison = $derived(compte.total - compte.livraison);

  async function commander() {
    const ok = await agir(
      {
        type: 'commander_panier',
        compagnie: enseigne,
        articles: compte.lignes.map(({ objet, quantite }) => ({ objet, quantite })),
        ville: ville.id,
      },
      remplir(t.commande_faite, { compagnie: nom(enseigne), temps: trajet(ville.delai_s) }) + suiteCombustible(vue, compte.lignes),
    );
    if (ok) viderPanier(enseigne);
  }
  async function emporter() {
    if (flotte === null) return;
    const numero = flotte.numero;
    const ok = await agir(
      {
        type: 'lot',
        actions: compte.lignes.map(({ objet, quantite }) => ({ type: 'acheter_sur_place' as const, flotte: numero, objet, quantite })),
      },
      remplir(t.panier_emporte, { nom: nomFlotte(vue, numero) }),
    );
    if (!ok) return;
    noterPanier(enseigne, vue.maintenant);
    viderPanier(enseigne);
  }
</script>

{#if compte.lignes.length > 0}
  <section class="panier" aria-label={remplir(tv.visio.ton_panier_chez, { nom: nom(enseigne) })}>
    <button class="ligne" aria-expanded={ouvert} onclick={() => (ouvert = !ouvert)}>
      <b>{compte.lignes.length === 1 ? t.panier_un : remplir(t.panier_n, { n: compte.lignes.length })}</b>
      <span class="total">{nombre(compte.total)} {monnaie.sigle}</span>
      <Icone trace={ouvert ? SIGNES.bas : SIGNES.haut} taille={18} />
    </button>
    {#if ouvert}
      <div class="detail">
        <ul>
          {#each compte.lignes as l (l.objet)}
            {@const pas = pasPanier(l.objet)}
            <li>
              <span class="nom"><MarqueBatiment objet={l.objet} taille={16} /> {nomObjet(l.objet)}</span>
              <span class="prix">{nombre(l.prix)} {monnaie.sigle}</span>
              <span class="pas">
                <button aria-label={t.moins} onclick={() => reglerPanier(enseigne, l.objet, l.quantite - pas)}><Icone trace={SIGNES.moins} taille={14} /></button>
                <QuantitePanier {enseigne} objet={l.objet} quantite={l.quantite} />
                <button aria-label={t.plus} onclick={() => reglerPanier(enseigne, l.objet, l.quantite + pas)}><Icone trace={SIGNES.plus} taille={14} /></button>
              </span>
            </li>
          {/each}
        </ul>
        <dl>
          {#if compte.taxe > 0}
            <div><dt>{remplir(t.taxe_combustible, { pct: catalogue.metropole.regles.taxe_combustible_pct })}</dt><dd>{nombre(compte.taxe)} {monnaie.sigle}</dd></div>
          {/if}
          {#if compte.livraison > 0}<div><dt>{t.livraison}</dt><dd>{nombre(compte.livraison)} {monnaie.sigle}</dd></div>{/if}
          <div class="somme"><dt>{t.total}</dt><dd>{nombre(compte.total)} {monnaie.sigle}</dd></div>
          <div><dt>{tv.visio.ton_solde}</dt><dd>{nombre(vue.etat.tx)} {monnaie.sigle}</dd></div>
        </dl>
        {#if quaisPris}<p class="alerte">{textes.jeu.metropole.quais_occupes}</p>{/if}
        {#if manque > 0}
          <button class="btn plein manque" disabled>{remplir(tv.manque, { tx: nombre(manque) })}</button>
          <VersSellr {vue} {ville} manques={[['', manque]]} />
        {:else}
          {#if flotte !== null}
            <button class="btn plein" disabled={jeu.occupe || poids > libres + 1e-6} onclick={() => void emporter()}>
              {remplir(t.panier_emporter, { nom: nomFlotte(vue, flotte.numero), tx: nombre(sansLivraison) })}
            </button>
            {#if poids > libres + 1e-6}
              <p class="alerte">{remplir(t.panier_soute, { kg: nombre(Math.ceil(poids)), libres: nombre(Math.max(0, Math.floor(libres))) })}</p>
            {/if}
          {/if}
          <button class="btn" class:plein={flotte === null} disabled={jeu.occupe || quaisPris} onclick={() => void commander()}>
            {remplir(flotte === null ? t.commander : t.commander_base, { tx: nombre(compte.total) })}
          </button>
        {/if}
        {#if autres.length > 0}
          <p class="lab">{t.autres}</p>
          {#each autres as id (id)}
            <Lien vers={cheminCompagnie(id, ville.id)} classe="autre-panier">
              <b>{nom(id)}</b>
              <span>{nombre(comptePanier(vue, catalogue, id, ville.id).total)} {monnaie.sigle}</span>
              <Icone trace={SIGNES.droite} taille={14} />
            </Lien>
          {/each}
        {/if}
      </div>
    {/if}
  </section>
{/if}

<style>
  .panier {
    position: sticky;
    bottom: 0;
    z-index: 6;
    background: rgba(4, 10, 22, 0.97);
    border-top: 2px solid var(--b-clair, #43d1ff);
    color: #e8f3ff;
  }
  .ligne {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    min-height: 48px;
    padding: 0 14px;
    background: none;
    border: 0;
    color: inherit;
    font: 600 15px/1 var(--corps);
    cursor: pointer;
  }
  .total {
    margin-left: auto;
    font-family: var(--mono);
    color: var(--b-clair, #43d1ff);
  }
  .detail {
    display: grid;
    gap: 10px;
    max-height: 55vh;
    padding: 4px 14px 14px;
    overflow-y: auto;
    overscroll-behavior: contain;
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: 4px 10px;
    padding: 8px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.12);
    font-size: 14px;
  }
  .prix {
    font: 13px var(--mono);
    color: #a9bfdc;
  }
  .pas {
    grid-row: 1 / span 2;
    grid-column: 2;
    display: inline-flex;
    align-items: center;
    border: 1px solid rgba(120, 190, 255, 0.35);
  }
  .pas button {
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    background: none;
    border: 0;
    color: #e8f3ff;
    cursor: pointer;
  }
  dl {
    display: grid;
    gap: 6px;
    margin: 0;
    font-size: 13px;
  }
  dl div {
    display: flex;
    justify-content: space-between;
    gap: 12px;
  }
  dt {
    color: #a9bfdc;
  }
  dd {
    margin: 0;
    font-family: var(--mono);
    white-space: nowrap;
  }
  .somme {
    font-weight: 700;
    font-size: 15px;
  }
  .btn {
    height: auto;
    min-height: 44px;
    padding-block: 8px;
    white-space: normal;
  }
  .alerte {
    margin: 0;
    font-size: 13px;
    color: #ffb27a;
  }
  .lab {
    margin: 6px 0 0;
    font: 700 12px/1 var(--corps);
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: #a9bfdc;
  }
  .panier :global(.autre-panier) {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 44px;
    color: #e8f3ff;
    text-decoration: none;
    font-size: 14px;
  }
  .panier :global(.autre-panier span) {
    margin-left: auto;
    font-family: var(--mono);
  }
</style>
