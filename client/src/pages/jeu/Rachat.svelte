<script lang="ts">
  import { monnaie } from '../../lib/monnaie.svelte';
  // L'acheteur d'une Métropole en jeu libre, maquette V5 (D746, 37 ; D747 ; D748) : en haut, la flotte à quai
  // et sa soute, vendue sur place ; puis la fenêtre « Dans ton Entrepôt », une case à cocher par objet (le lot
  // coché se règle dans le visiophone et part en un seul cargo, D571) ; puis tout ce que l'acheteur rachète,
  // ce que le joueur possède en jaune et en tête. L'onglet Services : le contrat de transport (D554).
  import { abonnementsOuverts } from '../../lib/abonnements';
  import { pasEncoreRenouvelable } from '../../lib/renouvellement';
  import { agir, attendu, jeu, nomObjet, quantiteCourte, unites } from '../../lib/base.svelte';
  import { contenuCargo } from '../../lib/base.svelte';
  import { nombre, remplir, taux } from '../../lib/format';
  import { echeance } from './institutions';
  import Icone from '../../lib/Icone.svelte';
  import { dessinObjet } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import { deMarque, type Enseigne } from '../../lib/enseignes';
  import { basculer } from '../../lib/interface.svelte';
  import {
    cocher,
    cocherTout,
    coches,
    compteLot,
    derniereVente,
    lot,
    noterVente,
    quantiteDerniere,
    quantiteLibre,
    quantiteLot,
    rachatDuJour,
    reglerLot,
    reprendreVente,
    tendance,
    valeur,
    viderLot,
  } from '../../lib/ventes.svelte';
  import { trajet } from '../../lib/villes';
  import { flottesFormees, nomFlotte, villeDe } from '../../lib/flottes';
  import { pret, TUTO } from '../../lib/visio.svelte';
  import Tendance from './Tendance.svelte';
  import textes from '../../textes/fr.json';
  import type { Ville } from '../../types/Ville';
  import type { VueBase } from '../../types/VueBase';

  let {
    vue,
    ville,
    enseigne,
    onglet = 'rachat',
  }: { vue: VueBase; ville: Ville; enseigne: Enseigne; onglet?: 'rachat' | 'services' } = $props();

  const t = textes.jeu.ventes;
  const tm = textes.jeu.metropole;
  const tv = textes.jeu.ville_v5.sellr;
  const compagnies: Record<string, { nom: string }> = textes.jeu.compagnies;
  const catalogue = jeu.catalogue!;
  const taxePct = catalogue.metropole.regles.taxe_pct;
  /** Lignes montrées avant « Afficher les n autres objets » (maquette). */
  const VISIBLES = 13;

  const nom = $derived(compagnies[enseigne.id]?.nom ?? enseigne.id);
  // D870 : pendant la prise en main, on ne vend que le minerai brut, une fois, en cochant sa ligne.
  const libre = $derived(vue.etat.tutoriel >= TUTO.LIBRE);
  const viser = $derived((vue.etat.tutoriel === TUTO.VENDRE_MINERAI || vue.etat.tutoriel === TUTO.REVENDRE) && pret());
  const vrac = (objet: string) => catalogue.objets.objet.find((o) => o.id === objet)?.vrac ?? false;
  const offres = $derived(catalogue.metropole.article.filter((a) => a.compagnie === enseigne.id && a.vente != null));
  const lignes = $derived(
    offres
      .map((a) => {
        const quantite = unites(a.objet, vue.etat.entrepot[a.objet] ?? 0);
        // Au cours du jour de la Métropole (D582).
        const cours = rachatDuJour(vue, catalogue, a.objet, enseigne.id) ?? 0;
        return { objet: a.objet, cours, quantite, valeur: Math.round(quantite * cours) };
      })
      .filter((l) => l.quantite >= 1 - 1e-9 && (libre || l.objet === 'minerai_brut'))
      .sort((a, b) => b.valeur - a.valeur || a.objet.localeCompare(b.objet)),
  );
  let tout = $state(false);
  const montrees = $derived(tout ? lignes : lignes.slice(0, VISIBLES));
  const reste = $derived(lignes.slice(montrees.length));
  const choisis = $derived(coches(enseigne.id));
  /** D1617 : « tout cocher » laisse ce que les ateliers et les compagnies attendent en entier. */
  const vendables = $derived(lignes.filter((l) => quantiteLibre(l.objet) >= 1));
  const toutCoche = $derived(vendables.length > 0 && vendables.every((l) => choisis.includes(l.objet)));

  function basculerObjet(objet: string) {
    cocher(enseigne.id, objet);
    // D1432 (Z5) : en jeu libre, quantités et total sont dans la liste ; le visiophone garde le lot de la prise en main.
    lot.ouvert = !libre && lot.objets.length > 0;
  }
  function basculerTout() {
    cocherTout(enseigne.id, toutCoche ? [] : vendables.map((l) => l.objet));
    lot.ouvert = !libre && lot.objets.length > 0;
  }

  const compte = $derived(libre && choisis.length > 0 ? compteLot(vue, catalogue, enseigne.id, choisis) : null);
  /** « La même vente » (1.4) : les objets se cochent, le joueur valide. */
  const derniers = $derived(libre && choisis.length === 0 ? derniereVente(catalogue, enseigne.id) : []);
  function reprendre() {
    reprendreVente(catalogue, enseigne.id);
    tout = true;
  }
  function changer(objet: string, champ: HTMLInputElement) {
    reglerLot(objet, Number(champ.value));
    champ.value = String(quantiteLot(objet));
  }
  async function vendreLot() {
    if (compte === null) return;
    const objets = [...choisis];
    const quantites = { ...lot.quantites };
    const ok = await agir(
      { type: 'vendre_lot', compagnie: enseigne.id, articles: compte.articles },
      remplir(t.fait, { compagnie: nom, tx: nombre(compte.net), temps: trajet(compte.delai) }),
    );
    if (!ok) return;
    noterVente(enseigne.id, objets, quantites);
    viderLot();
  }

  /** Tout ce que l'acheteur rachète, en trois familles ; ce que le joueur possède d'abord (D746, 37). */
  /** D554 : le contrat de transport de cet acheteur. */
  const finContrat = $derived(vue.etat.contrats?.[enseigne.id] ?? 0);
  const contratActif = $derived(finContrat > vue.maintenant);
  /** Les flottes arrêtées dans cette ville, avec ce que l'acheteur rachète dans leur soute (D630). */
  const flottesIci = $derived(
    enseigne.id === ville.acheteur
      ? flottesFormees(vue)
          .filter((f) => villeDe(f.flotte) === ville.id)
          .map((f) => {
            const objets = Object.entries(f.flotte.soute)
              .filter(([o, q]) => o !== 'carburant' && (q ?? 0) > 1e-9)
              .map(([o, q]) => ({ objet: o, quantite: q ?? 0, valeur: valeur(vue, catalogue, o, enseigne.id, q ?? 0) }))
              .filter((x) => x.valeur !== undefined);
            const brut = Math.floor(objets.reduce((s, x) => s + (x.valeur ?? 0), 0));
            const taxe = Math.floor((brut * taxePct) / 100);
            return { ...f, objets, taxe, net: brut - taxe };
          })
      : [],
  );
  function vendreSoute(numero: number, net: number) {
    void agir({ type: 'vendre_escale', flotte: numero }, remplir(t.soute_vendue, { nom: nomFlotte(vue, numero), tx: nombre(net) }));
  }
  function souscrire() {
    void agir({ type: 'souscrire_contrat', compagnie: enseigne.id }, remplir(tm.contrat.fait, { nom }));
  }
</script>

{#if onglet === 'services' && abonnementsOuverts(vue, finContrat)}
  <!-- Le contrat de transport (D554) : plus de course à payer sur les ventes, pendant quelques jours. -->
  <div class="rachat">
    <section class="fenetre contrat" aria-label={tm.contrat.titre}>
      <h2>{tm.contrat.titre}</h2>
      <p>{remplir(tm.contrat.texte, { jours: ville.contrat_jours, course: nombre(ville.course_tx) })}</p>
      <p class="prix"><b>{nombre(ville.contrat_tx)}</b> {monnaie.sigle}</p>
      <button
        class="vendre"
        class:manque={vue.etat.tx < ville.contrat_tx}
        disabled={jeu.occupe || vue.etat.tx < ville.contrat_tx || pasEncoreRenouvelable(vue, finContrat) !== null}
        onclick={souscrire}
      >
        {pasEncoreRenouvelable(vue, finContrat) ?? (vue.etat.tx < ville.contrat_tx
          ? remplir(textes.jeu.ville_v5.manque, { tx: nombre(ville.contrat_tx - vue.etat.tx) })
          : remplir(contratActif ? tm.contrat.prolonger : tm.contrat.souscrire, {
              tx: nombre(ville.contrat_tx),
              jours: ville.contrat_jours,
            }))}
      </button>
      {#if contratActif}
        <p class="note">{remplir(tm.contrat.en_cours, { temps: echeance(finContrat - vue.maintenant) })}</p>
      {/if}
    </section>
  </div>
{:else}
  <div class="rachat">
    {#each flottesIci as f (f.numero)}
      <!-- La flotte à quai : sa soute se vend sur place, sans cargo (D630). -->
      <section class="fenetre quai" aria-label={nomFlotte(vue, f.numero)}>
        <header>
          <h2>{nomFlotte(vue, f.numero)} <span class="pilule">{tv.a_quai}</span></h2>
          <p>{tv.quai_texte}</p>
        </header>
        {#if f.objets.length === 0}
          <p class="vide">{remplir(t.soute_rien, { nom })}</p>
        {:else}
          <table>
            <thead>
              <tr>
                <th>{tv.dans_soute}</th>
                <th class="nombre">{t.colonnes.cours}</th>
                <th class="nombre">{t.colonnes.valeur}</th>
              </tr>
            </thead>
            <tbody>
              {#each f.objets as o (o.objet)}
                <tr>
                  <td>{nomObjet(o.objet)} <span class="doux">{quantiteCourte(o.objet, o.quantite)}</span></td>
                  <td class="nombre mono">
                    {taux(rachatDuJour(vue, catalogue, o.objet, enseigne.id) ?? 0)}&nbsp;{vrac(o.objet) ? `${monnaie.sigle}/kg` : monnaie.sigle}
                  </td>
                  <td class="nombre mono">{nombre(o.valeur ?? 0)}&nbsp;{monnaie.sigle}</td>
                </tr>
              {/each}
            </tbody>
          </table>
          <dl class="compte-soute">
            <div><dt>{remplir(tv.taxe, { pct: taxePct })}</dt><dd>− {nombre(f.taxe)} {monnaie.sigle}</dd></div>
            <div class="total"><dt>{tv.tu_recevras}</dt><dd>{nombre(f.net)} {monnaie.sigle}</dd></div>
          </dl>
          <!-- Un lot coché dans l'Entrepôt : la soute passe au second plan (D748). -->
          <button
            class="vendre"
            class:second={choisis.length > 0}
            disabled={jeu.occupe}
            onclick={() => vendreSoute(f.numero, f.net)}
          >
            {remplir(t.vendre_soute, { tx: nombre(f.net) })}
          </button>
        {/if}
      </section>
    {/each}

    <section class="fenetre entrepot" aria-label={tv.dans_entrepot}>
      <div class="tete">
        <h2>
          {tv.dans_entrepot}
          <span class="compte">{lignes.length === 1 ? tv.objet_un : remplir(tv.objets_n, { n: lignes.length })}</span>
        </h2>
        {#if lignes.length > 1}
          <button class="lien" onclick={basculerTout}>
            {toutCoche ? t.tout_decocher : remplir(tv.tout_cocher, { n: vendables.length })}
          </button>
        {/if}
      </div>
      {#if lignes.length === 0}
        <p class="vide">{t.rien_a_vendre}</p>
      {:else}
        <p class="sous">{remplir(tv.coche, { de: deMarque(nom) })}</p>
        {#if derniers.length > 0}
          <button class="memes" onclick={reprendre}>
            <b>{t.meme_vente}</b>
            <span>{contenuCargo(derniers.map((objet) => ({ objet, quantite: quantiteDerniere(enseigne.id, objet) })), true)}</span>
          </button>
        {/if}
        <table>
          <thead>
            <tr>
              <th scope="col" class="choix">{t.colonnes.lot}</th>
              <th scope="col">{t.colonnes.objet}</th>
              <th scope="col" class="nombre">{t.colonnes.cours}</th>
              <th scope="col" class="nombre">{t.colonnes.possede}</th>
              <th scope="col" class="nombre">{t.colonnes.valeur}</th>
            </tr>
          </thead>
          <tbody>
            {#each montrees as l (l.objet)}
              {@const photo = photoObjet(l.objet)}
              {@const dessin = dessinObjet(l.objet, catalogue.objets.objet.find((o) => o.id === l.objet)?.categorie ?? '')}
              {@const coche = choisis.includes(l.objet)}
              <tr class:coche>
                <td class="choix">
                  <input
                    type="checkbox"
                    id={`lot-${l.objet}`}
                    class:clignote={viser && !coche}
                    checked={coche}
                    aria-label={nomObjet(l.objet)}
                    onchange={() => basculerObjet(l.objet)}
                  />
                </td>
                <td class="quoi">
                  <!-- D1432 (Z4) : toute la ligne coche ; la vignette ouvre la fiche. -->
                  <button
                    class="vignette"
                    style:--teinte={dessin.couleur ?? '#e0803a'}
                    aria-label={remplir(tv.fiche, { nom: nomObjet(l.objet) })}
                    title={remplir(tv.fiche, { nom: nomObjet(l.objet) })}
                    onclick={() => basculer({ genre: 'objet', objet: l.objet })}
                  >
                      {#if photo}<img src={photo} alt="" loading="lazy" />{:else}<Icone
                          trace={dessin.trace}
                          couleur={dessin.couleur}
                          taille={15}
                        />{/if}
                  </button>
                  <label class="nom" for={`lot-${l.objet}`}>
                    {nomObjet(l.objet)}
                    {#if attendu(l.objet) >= 0.5}<small class="attendu">{remplir(tv.attendu, { n: quantiteCourte(l.objet, Math.min(l.quantite, attendu(l.objet))) })}</small>{/if}
                  </label>
                </td>
                <td class="nombre mono doux cours">
                  {taux(l.cours)}
                  {vrac(l.objet) ? `${monnaie.sigle}/kg` : monnaie.sigle}
                  <Tendance pct={tendance(vue, ville.id, l.objet)} />
                </td>
                <td class="nombre mono possede">
                  {#if libre && coche}
                    <span class="part">
                      <input
                        type="number"
                        inputmode="numeric"
                        min="1"
                        max={Math.floor(l.quantite)}
                        value={quantiteLot(l.objet)}
                        aria-label={`${t.colonnes.quantite} · ${nomObjet(l.objet)}`}
                        onchange={(e) => changer(l.objet, e.currentTarget)}
                      />
                      <span class="doux">/ {quantiteCourte(l.objet, l.quantite)}</span>
                    </span>
                  {:else}{quantiteCourte(l.objet, l.quantite)}{/if}
                </td>
                <td class="nombre mono doux valeur">
                  {nombre(libre && coche ? Math.round(quantiteLot(l.objet) * l.cours) : l.valeur)} {monnaie.sigle}
                </td>
              </tr>
            {/each}
            {#if reste.length > 0}
              <tr class="reste">
                <td></td>
                <td colspan="3">
                  <button class="lien" onclick={() => (tout = true)}>{remplir(tv.autres, { n: reste.length })}</button>
                </td>
                <td class="nombre mono">{nombre(reste.reduce((s, l) => s + l.valeur, 0))} {monnaie.sigle}</td>
              </tr>
            {/if}
          </tbody>
        </table>
        {#if compte !== null}
          <!-- D1432 (Z5) : le total du lot, collé au bas de la liste. -->
          <div class="total-lot">
            <dl>
              <div>
                <dt>{choisis.length === 1 ? t.lot_un : remplir(t.lot_n, { n: choisis.length })}</dt>
                <dd>{nombre(compte.brut)} {monnaie.sigle}</dd>
              </div>
              <div><dt>{remplir(tv.taxe, { pct: taxePct })}</dt><dd>− {nombre(compte.taxe)} {monnaie.sigle}</dd></div>
              <div>
                <dt>{compte.contrat ? t.course_contrat : t.course}</dt>
                <dd>{compte.contrat ? `0 ${monnaie.sigle}` : `− ${nombre(compte.course)} ${monnaie.sigle}`}</dd>
              </div>
              <div class="net"><dt>{t.net}</dt><dd>{nombre(compte.net)} {monnaie.sigle}</dd></div>
            </dl>
            <div class="gestes">
              <button class="lien" onclick={viderLot}>{t.vider_lot}</button>
              <button class="vendre" disabled={jeu.occupe || compte.articles.length === 0} onclick={() => void vendreLot()}>
                {remplir(textes.jeu.ville_v5.visio.vendre_lot, { tx: nombre(compte.net) })}
              </button>
            </div>
          </div>
        {/if}
      {/if}
    </section>
  </div>

{/if}

<style>
  .rachat {
    display: flow-root;
    padding: 14px 18px 0;
  }
  .fenetre {
    display: flow-root;
    margin-bottom: 14px;
    padding: 14px 16px;
    background: rgba(4, 10, 22, 0.86);
    border: 1px solid rgba(255, 255, 255, 0.1);
    backdrop-filter: blur(12px);
    color: #dfe8f5;
  }
  h2 {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 12px;
    margin: 0;
    font: 700 15px/1.2 var(--titre);
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: #f4f8ff;
  }
  .compte {
    font: 600 13px/1 var(--corps);
    letter-spacing: 0;
    text-transform: none;
    color: var(--b-clair);
  }
  .sous,
  .vide,
  .note {
    margin: 6px 0 10px;
    font: 400 13px/1.4 var(--corps);
    color: #b4c6dc;
  }

  /* --- La flotte à quai ---------------------------------------------------------------------- */
  .quai {
    display: grid;
    grid-template-columns: minmax(0, 1.05fr) minmax(0, 1.3fr) minmax(0, 1.05fr) auto;
    align-items: center;
    gap: 20px;
    border-color: rgba(67, 209, 255, 0.45);
  }
  .quai header p {
    margin: 6px 0 0;
    font: 400 13px/1.4 var(--corps);
    color: #b4c6dc;
  }
  .pilule {
    padding: 3px 8px;
    border-radius: 999px;
    border: 1px solid rgba(67, 209, 255, 0.55);
    color: #43d1ff;
    font: 600 12px/1 var(--corps);
    letter-spacing: 0;
    text-transform: none;
  }
  .compte-soute {
    display: grid;
    gap: 6px;
    margin: 0;
    font: 400 13px/1.3 var(--corps);
  }
  .compte-soute div {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    white-space: nowrap;
  }
  .compte-soute dt,
  .compte-soute dd {
    margin: 0;
  }
  .compte-soute .total {
    color: #5fe08a;
    font-weight: 700;
    font-size: 15px;
  }
  .vendre {
    padding: 11px 14px;
    border: 0;
    border-radius: 4px;
    background: #43d1ff;
    color: #031018;
    font: 700 14px/1 var(--corps);
    letter-spacing: 0.06em;
    text-transform: uppercase;
    white-space: nowrap;
    cursor: pointer;
  }
  .vendre.second {
    background: transparent;
    color: #43d1ff;
    border: 1px solid rgba(67, 209, 255, 0.6);
  }
  .vendre:disabled {
    cursor: not-allowed;
  }

  /* --- Les tableaux -------------------------------------------------------------------------- */
  .tete {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font: 400 13px/1.3 var(--corps);
    color: #dfe8f5;
  }
  th {
    padding: 6px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.1);
    text-align: left;
    font: 600 11px/1 var(--corps);
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: #9fb0c6;
    white-space: nowrap;
  }
  td {
    padding: 8px 6px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.06);
  }
  tr.coche td {
    background: rgba(255, 196, 20, 0.06);
  }
  .choix {
    width: 40px;
  }
  input[type='checkbox'] {
    width: 16px;
    height: 16px;
    accent-color: var(--b-clair);
  }
  .entrepot tbody tr {
    position: relative;
  }
  .nom {
    display: inline-block;
    margin-left: 10px;
    color: #eef3fb;
    font: 500 14px/1.2 var(--corps);
    vertical-align: middle;
    cursor: pointer;
  }
  .attendu {
    display: block;
    font: 12px/1.3 var(--corps);
    color: #ffcf7a;
  }
  /* Le libellé couvre sa ligne : elle coche où qu'on touche ; la vignette et la quantité restent au-dessus. */
  .nom::after {
    content: '';
    position: absolute;
    inset: 0;
  }
  .entrepot tbody tr:not(.reste):hover td {
    background: rgba(255, 255, 255, 0.04);
  }
  .vignette,
  .part input {
    position: relative;
    z-index: 1;
  }
  .part {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .part input {
    width: 92px;
    padding: 5px 8px;
    border: 1px solid rgba(255, 255, 255, 0.3);
    background: #070f1d;
    color: #f2f6fc;
    font: 500 13px/1.2 var(--mono);
    text-align: right;
  }
  .memes {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 4px 12px;
    margin: 0 0 12px;
    padding: 10px 14px;
    background: none;
    border: 1px solid var(--b-clair);
    color: #b4c6dc;
    font: 500 13px/1.35 var(--corps);
    text-align: left;
    cursor: pointer;
  }
  .memes b {
    color: var(--b-clair);
  }
  .memes:hover {
    background: rgba(255, 255, 255, 0.05);
  }
  .total-lot {
    position: sticky;
    bottom: 0;
    z-index: 3;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 10px 24px;
    margin: 0 -16px -14px;
    padding: 12px 16px;
    background: rgba(4, 10, 22, 0.97);
    border-top: 2px solid var(--b-clair);
  }
  .total-lot dl {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 22px;
    margin: 0;
    font: 400 13px/1.3 var(--corps);
  }
  .total-lot dt {
    color: #b4c6dc;
  }
  .total-lot dd {
    margin: 2px 0 0;
    font-family: var(--mono);
  }
  .total-lot .net dd {
    color: #5fe08a;
    font-weight: 700;
    font-size: 16px;
  }
  .gestes {
    display: flex;
    align-items: center;
    gap: 16px;
    margin-left: auto;
  }
  .vignette {
    width: 30px;
    height: 30px;
    padding: 0;
    border: 0;
    vertical-align: middle;
    cursor: pointer;
    display: inline-grid;
    place-items: center;
    overflow: hidden;
    background: color-mix(in srgb, var(--teinte) 14%, #0a1322);
  }
  .vignette img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .nombre {
    text-align: right;
    white-space: nowrap;
  }
  .mono {
    font-family: var(--mono);
  }
  .doux {
    color: #b4c6dc;
  }
  .lien {
    padding: 0;
    border: 0;
    background: none;
    color: #43d1ff;
    font: 500 13px/1.2 var(--corps);
    cursor: pointer;
  }
  .lien:hover {
    text-decoration: underline;
  }

  /* --- Services : le contrat ----------------------------------------------------------------- */
  .contrat {
    display: grid;
    gap: 8px;
    max-width: 560px;
    border-top: 2px solid var(--b-clair);
  }
  .contrat p {
    margin: 0;
    font: 400 13px/1.4 var(--corps);
    color: #c9d6ea;
  }
  .contrat .prix b {
    font-family: var(--b-police);
    font-weight: var(--b-poids);
    font-size: 26px;
    line-height: 1;
    color: var(--b-clair);
  }
  .contrat .vendre {
    justify-self: start;
  }
  /* Téléphone : un tableau plus large que l'écran défile dans sa fenêtre au lieu d'être coupé. */
  @media (max-width: 900px) {
    .rachat {
      padding: 14px 12px 0;
    }
    .quai {
      grid-template-columns: minmax(0, 1fr);
      gap: 12px;
      overflow-x: auto;
    }
    .vendre,
    .memes,
    .lien {
      min-height: 44px;
    }
    .vendre {
      white-space: normal;
    }
    /* D1432 (Z4, M10) : deux lignes par objet, sans défilement en largeur. */
    .entrepot {
      padding: 14px 12px;
    }
    .entrepot thead {
      display: none;
    }
    .entrepot table,
    .entrepot tbody {
      display: block;
    }
    .entrepot tbody tr {
      display: grid;
      grid-template-columns: 36px minmax(0, 1fr) auto;
      grid-template-areas: 'choix quoi valeur' 'choix possede cours';
      align-items: center;
      gap: 2px 8px;
      min-height: 64px;
      padding: 6px 0;
      border-bottom: 1px solid rgba(255, 255, 255, 0.08);
    }
    .entrepot tr.coche {
      background: rgba(255, 196, 20, 0.06);
    }
    /* Cochée, la quantité prend la largeur ; le cours passe dessous. */
    .entrepot tbody tr.coche {
      grid-template-areas: 'choix quoi valeur' 'choix possede possede' 'choix cours cours';
    }
    .entrepot tr.coche .cours {
      text-align: left;
    }
    .entrepot tbody td {
      padding: 0;
      border: 0;
      background: none;
    }
    .entrepot .choix {
      grid-area: choix;
      width: auto;
      text-align: center;
    }
    .entrepot .quoi {
      grid-area: quoi;
    }
    .entrepot .valeur {
      grid-area: valeur;
      color: #f2f6fc;
      font-size: 14px;
    }
    .entrepot .possede {
      grid-area: possede;
      text-align: left;
    }
    .entrepot .cours {
      grid-area: cours;
      font-size: 12px;
    }
    .entrepot tbody tr.reste {
      grid-template-columns: minmax(0, 1fr) auto;
      grid-template-areas: none;
    }
    .entrepot .reste td:first-child {
      display: none;
    }
    input[type='checkbox'] {
      width: 24px;
      height: 24px;
    }
    .part input {
      width: 96px;
      height: 44px;
      font-size: 16px;
    }
    .vignette {
      width: 44px;
      height: 44px;
    }
    .nom {
      display: inline-block;
      max-width: calc(100% - 60px);
    }
    .total-lot {
      margin: 0 -12px -14px;
      padding: 10px 12px;
    }
    .total-lot dl {
      width: 100%;
      gap: 2px;
      flex-direction: column;
    }
    .total-lot dl div {
      display: flex;
      justify-content: space-between;
      gap: 12px;
    }
    .total-lot dd {
      margin: 0;
      white-space: nowrap;
    }
    .gestes {
      width: 100%;
      justify-content: space-between;
    }
  }
</style>
