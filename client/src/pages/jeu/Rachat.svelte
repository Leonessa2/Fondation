<script lang="ts">
  // L'acheteur d'une Métropole en jeu libre (maquette v4, planche « Sellr · vendre en un lot » ; D571,
  // D577) : ce que le joueur a en stock et que la compagnie rachète, trié par valeur, une case à
  // cocher par objet. Le lot coché se règle dans le visiophone et part en un seul cargo. À droite,
  // le contrat de transport (D554). D630 : une flotte arrêtée dans la ville vend sa soute ici, sans
  // cargo ni Quai.
  import { agir, commandesVille, jeu, nomObjet, quantiteCourte, unites } from '../../lib/base.svelte';
  import { duree, nombre, poids, remplir, taux } from '../../lib/format';
  import { TUTO } from '../../lib/visio.svelte';
  import Icone from '../../lib/Icone.svelte';
  import { dessinObjet, SIGNES } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import type { Enseigne } from '../../lib/enseignes';
  import { basculer } from '../../lib/interface.svelte';
  import { cocher, cocherTout, coches, lot, rachatDuJour, tendance, valeur } from '../../lib/ventes.svelte';
  import { flottesFormees, nomFlotte, villeDe } from '../../lib/flottes';
  import Tendance from './Tendance.svelte';
  import textes from '../../textes/fr.json';
  import type { Ville } from '../../types/Ville';
  import type { VueBase } from '../../types/VueBase';

  let { vue, ville, enseigne }: { vue: VueBase; ville: Ville; enseigne: Enseigne } = $props();

  const t = textes.jeu.ventes;
  const tm = textes.jeu.metropole;
  const compagnies: Record<string, { nom: string }> = textes.jeu.compagnies;
  const catalogue = jeu.catalogue!;
  /** Lignes montrées avant « + n autres objets » (maquette). */
  const VISIBLES = 13;
  const prixFormat = { format: taux };

  const nom = $derived(compagnies[enseigne.id]?.nom ?? enseigne.id);
  const offres = $derived(catalogue.metropole.article.filter((a) => a.compagnie === enseigne.id && a.vente != null));
  const lignes = $derived(
    offres
      .map((a) => {
        const quantite = unites(a.objet, vue.etat.entrepot[a.objet] ?? 0);
        // Au cours du jour de la Métropole (D582).
        const cours = rachatDuJour(vue, catalogue, a.objet, enseigne.id) ?? 0;
        return { objet: a.objet, cours, quantite, valeur: Math.round(quantite * cours) };
      })
      .filter((l) => l.quantite >= 1 - 1e-9)
      .sort((a, b) => b.valeur - a.valeur || a.objet.localeCompare(b.objet)),
  );
  let tout = $state(false);
  let catalogueOuvert = $state(false);
  const montrees = $derived(tout ? lignes : lignes.slice(0, VISIBLES));
  const reste = $derived(lignes.slice(montrees.length));
  const choisis = $derived(coches(enseigne.id));
  const toutCoche = $derived(lignes.length > 0 && lignes.every((l) => choisis.includes(l.objet)));

  function basculerObjet(objet: string) {
    cocher(enseigne.id, objet);
    lot.ouvert = lot.objets.length > 0;
  }
  function basculerTout() {
    cocherTout(enseigne.id, toutCoche ? [] : lignes.map((l) => l.objet));
    lot.ouvert = lot.objets.length > 0;
  }

  /** Les commandes de la semaine de la Métropole (D289), chez son acheteur. */
  const commandes = $derived(enseigne.id === ville.acheteur && vue.etat.tutoriel >= TUTO.LIBRE ? commandesVille(ville.id) : []);
  function livrer(commande: string, objet: string, kg: number) {
    void agir({ type: 'livrer_commande', commande, quantite: kg }, remplir(t.livree, { quoi: poids(kg), objet: nomObjet(objet).toLowerCase() }));
  }

  /** D554 : le contrat de transport de cet acheteur. */
  const finContrat = $derived(vue.etat.contrats?.[enseigne.id] ?? 0);
  const contratActif = $derived(finContrat > vue.maintenant);
  /** Les flottes arrêtées dans cette ville, avec ce que l'acheteur rachète dans leur soute. */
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
            return { ...f, objets, net: brut - Math.floor((brut * catalogue.metropole.regles.taxe_pct) / 100) };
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

<div class="rachat">
  {#each flottesIci as f (f.numero)}
    <section class="soute" style:--vif={enseigne.vif}>
      <div class="soute-tete">
        <h2>{remplir(t.soute_ici, { nom: nomFlotte(vue, f.numero) })}</h2>
        {#if f.objets.length > 0}
          <button class="btn plein" disabled={jeu.occupe} onclick={() => vendreSoute(f.numero, f.net)}>
            {remplir(t.vendre_soute, { tx: nombre(f.net) })}
          </button>
        {/if}
      </div>
      {#if f.objets.length === 0}
        <p class="vide">{remplir(t.soute_rien, { nom })}</p>
      {:else}
        <ul class="soute-objets">
          {#each f.objets as o (o.objet)}
            <li>
              <span>{nomObjet(o.objet)}</span>
              <span class="mono">{quantiteCourte(o.objet, o.quantite)}</span>
              <span class="mono doux">{nombre(((o.valeur ?? 0) * (100 - catalogue.metropole.regles.taxe_pct)) / 100)} TX</span>
            </li>
          {/each}
        </ul>
        <p class="note-soute">{remplir(t.soute_note, { taxe: catalogue.metropole.regles.taxe_pct })}</p>
      {/if}
    </section>
  {/each}
  {#if commandes.length > 0}
    <section class="commandes" aria-label={t.commandes} style:--vif={enseigne.vif}>
      <div class="tete">
        <h2>{t.commandes} <span>· {remplir(t.commandes_fin, { temps: duree(commandes[0].fin - vue.maintenant) })}</span></h2>
      </div>
      <ul>
        {#each commandes as c (c.id)}
          {@const fait = Math.min(c.quantite_kg, vue.etat.commandes_livrees?.[c.id] ?? 0)}
          {@const aLivrer = Math.min(vue.etat.entrepot[c.objet] ?? 0, c.quantite_kg - fait)}
          <li>
            <span class="objet">{nomObjet(c.objet)}{#if c.rare}<em>{t.rare}</em>{/if}</span>
            <span class="barre" role="progressbar" aria-valuemin={0} aria-valuemax={c.quantite_kg} aria-valuenow={fait}>
              <span style:width="{Math.min(100, (fait / c.quantite_kg) * 100)}%"></span>
            </span>
            <span class="mono">{remplir(t.commande_avance, { fait: poids(fait), total: poids(c.quantite_kg) })}</span>
            <span class="mono doux">{remplir(t.commande_prix, { prix: taux(c.prix_tx_kg) })}</span>
            {#if fait >= c.quantite_kg - 1e-6}
              <span class="remplie">{t.remplie}</span>
            {:else}
              <button class="btn sm plein" disabled={jeu.occupe || aLivrer < 0.001} onclick={() => livrer(c.id, c.objet, aLivrer)}>
                {aLivrer < 0.001 ? t.rien_a_livrer : remplir(t.livrer, { quoi: poids(aLivrer) })}
              </button>
            {/if}
          </li>
        {/each}
      </ul>
      <p class="note-commandes">{t.commandes_note}</p>
    </section>
  {/if}
  <section class="vendre" aria-label={t.a_vendre}>
    <div class="tete">
      <h2>
        {t.a_vendre}
        <span>· {lignes.length === 1 ? t.en_stock_un : remplir(t.en_stock_n, { n: lignes.length })}</span>
      </h2>
      {#if lignes.length > 0}
        <button class="lien" onclick={basculerTout}>{toutCoche ? t.tout_decocher : t.tout_cocher}</button>
      {/if}
    </div>
    {#if lignes.length === 0}
      <p class="vide">{t.rien_a_vendre}</p>
    {:else}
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
            <tr class:coche style:--vif={enseigne.vif}>
              <td class="choix">
                <input type="checkbox" checked={coche} aria-label={nomObjet(l.objet)} onchange={() => basculerObjet(l.objet)} />
              </td>
              <td>
                <button class="nom" onclick={() => basculer({ genre: 'objet', objet: l.objet })}>
                  <span class="vignette" style:--teinte={dessin.couleur ?? '#e0803a'}>
                    {#if photo}<img src={photo} alt="" loading="lazy" />{:else}<Icone trace={dessin.trace} couleur={dessin.couleur} taille={15} />{/if}
                  </span>
                  {nomObjet(l.objet)}
                </button>
              </td>
              <td class="nombre mono doux">
                {prixFormat.format(l.cours)} {catalogue.objets.objet.find((o) => o.id === l.objet)?.vrac ? 'TX/kg' : 'TX'}
                <Tendance pct={tendance(vue, ville.id, l.objet)} />
              </td>
              <td class="nombre mono">{quantiteCourte(l.objet, l.quantite)}</td>
              <td class="nombre mono doux">{nombre(l.valeur)} TX</td>
            </tr>
          {/each}
          {#if reste.length > 0}
            <tr class="reste">
              <td></td>
              <td><button class="lien" onclick={() => (tout = true)}>{remplir(t.autres_objets, { n: reste.length })}</button></td>
              <td></td>
              <td></td>
              <td class="nombre mono">{nombre(reste.reduce((s, l) => s + l.valeur, 0))} TX</td>
            </tr>
          {/if}
        </tbody>
      </table>
    {/if}
    <button class="catalogue" aria-expanded={catalogueOuvert} onclick={() => (catalogueOuvert = !catalogueOuvert)}>
      <span>{remplir(t.catalogue, { compagnie: nom, n: offres.length })}</span>
      <Icone trace={catalogueOuvert ? SIGNES.haut : SIGNES.bas} taille={16} />
    </button>
    {#if catalogueOuvert}
      <ul class="offres">
        {#each offres as a (a.objet)}
          <li>
            <span>{nomObjet(a.objet)}</span>
            <span class="mono doux">
              {prixFormat.format(rachatDuJour(vue, catalogue, a.objet, enseigne.id) ?? 0)} {catalogue.objets.objet.find((o) => o.id === a.objet)?.vrac ? 'TX/kg' : 'TX'}
            </span>
          </li>
        {/each}
      </ul>
    {/if}
  </section>

  <!-- Le contrat de transport (D554) : plus de course à payer sur les ventes, pendant quelques jours. -->
  <section class="contrat" aria-label={tm.contrat.titre} style:--vif={enseigne.vif} style:--fond={enseigne.fond}>
    <span class="ref">{enseigne.sigle}-PRO · {tm.contrat.titre}</span>
    <p>{remplir(tm.contrat.texte, { jours: ville.contrat_jours, course: nombre(ville.course_tx) })}</p>
    <span class="prix">{nombre(ville.contrat_tx)} TX</span>
    <button class="btn ghost" disabled={jeu.occupe || vue.etat.tx < ville.contrat_tx} onclick={souscrire}>
      {remplir(contratActif ? tm.contrat.prolonger : tm.contrat.souscrire, {
        tx: nombre(ville.contrat_tx),
        jours: ville.contrat_jours,
      })}
    </button>
    {#if contratActif}
      <span class="note">{remplir(tm.contrat.en_cours, { temps: duree(finContrat - vue.maintenant) })}</span>
    {:else if vue.etat.tx < ville.contrat_tx}
      <span class="manque">{remplir(t.manque, { tx: nombre(ville.contrat_tx - vue.etat.tx) })}</span>
    {/if}
  </section>
</div>

<style>
  .soute {
    grid-column: 1 / -1;
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 16px 18px;
    border: 1px solid color-mix(in srgb, var(--vif) 60%, transparent);
    background: color-mix(in srgb, var(--vif) 8%, rgba(4, 10, 22, 0.9));
  }
  .soute-tete {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 10px 18px;
  }
  .soute-tete h2 {
    font: 700 15px var(--titre);
    letter-spacing: 0.1em;
    color: #f4f8ff;
    text-transform: uppercase;
  }
  .soute-objets {
    display: flex;
    flex-direction: column;
  }
  .soute-objets li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto 90px;
    gap: 12px;
    padding: 6px 0;
    border-bottom: 1px solid rgba(120, 190, 255, 0.1);
    font-size: 14px;
    color: #c9dbef;
  }
  .soute-objets .mono {
    text-align: right;
  }
  .note-soute {
    font-size: 13px;
    color: #8fb0d3;
  }
  .rachat {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 300px;
    align-items: start;
    gap: 20px;
    padding: 0 20px;
  }
  .commandes {
    grid-column: 1 / -1;
    background: rgba(4, 10, 22, 0.74);
    border: 1px solid color-mix(in srgb, var(--vif, #ffc414) 40%, transparent);
  }
  .commandes ul {
    margin: 0;
    padding: 0 12px;
    list-style: none;
  }
  .commandes li {
    display: grid;
    grid-template-columns: minmax(120px, 1fr) minmax(120px, 2fr) auto auto 150px;
    align-items: center;
    gap: 12px;
    padding: 6px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.08);
    color: #e8f3ff;
  }
  .commandes em {
    margin-left: 6px;
    font-size: 11px;
    font-style: normal;
    color: #ffc414;
    text-transform: uppercase;
  }
  .barre {
    height: 8px;
    background: rgba(120, 190, 255, 0.12);
  }
  .barre span {
    display: block;
    height: 100%;
    background: var(--vif, #ffc414);
  }
  .remplie {
    color: #7be08a;
    text-align: center;
  }
  .note-commandes {
    margin: 0;
    padding: 8px 12px 12px;
    font-size: 13px;
    color: #8fb0d3;
  }
  .vendre {
    display: flex;
    flex-direction: column;
    background: rgba(4, 10, 22, 0.74);
    border: 1px solid rgba(120, 190, 255, 0.16);
  }
  .tete {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 12px;
    padding: 12px 12px 6px;
  }
  h2 {
    margin: 0;
    font: 600 20px var(--corps);
    color: #e8f3ff;
  }
  h2 span {
    font-size: 14px;
    color: #8fb0d3;
  }
  .vide {
    padding: 8px 12px 14px;
    color: #c9dbef;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 14px;
  }
  th {
    padding: 8px 12px;
    border-bottom: 1px solid rgba(120, 190, 255, 0.16);
    font: 700 11px var(--titre);
    letter-spacing: 2px;
    color: #8fb0d3;
    text-align: left;
    text-transform: uppercase;
  }
  td {
    padding: 5px 12px;
    color: #e8f3ff;
  }
  tr.coche {
    background: color-mix(in srgb, var(--vif) 7%, transparent);
  }
  .choix {
    width: 56px;
  }
  input[type='checkbox'] {
    width: 16px;
    height: 16px;
    accent-color: var(--vif, #ffc414);
    cursor: pointer;
  }
  .nom {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .nom:hover {
    color: #43d1ff;
  }
  .vignette {
    display: grid;
    place-items: center;
    flex: none;
    width: 30px;
    height: 30px;
    overflow: hidden;
    background: color-mix(in srgb, var(--teinte) 12%, transparent);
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
    color: #c9dbef;
  }
  .reste td {
    padding: 7px 12px;
    color: #8fb0d3;
  }
  .lien {
    padding: 0;
    border: 0;
    background: none;
    color: #43d1ff;
    font: 14px var(--corps);
    cursor: pointer;
  }
  .reste .lien {
    color: #8fb0d3;
  }
  .catalogue {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 10px 12px;
    border: 0;
    border-top: 1px solid rgba(120, 190, 255, 0.16);
    background: none;
    color: #c9dbef;
    font: 14px var(--corps);
    text-align: left;
    cursor: pointer;
  }
  .offres {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
    gap: 2px 18px;
    margin: 0;
    padding: 4px 12px 12px;
    list-style: none;
    font-size: 13px;
    color: #c9dbef;
  }
  .offres li {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    padding: 3px 0;
    border-bottom: 1px solid rgba(120, 190, 255, 0.08);
  }
  .contrat {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 16px;
    background: color-mix(in srgb, var(--vif) 6%, rgba(4, 10, 22, 0.9));
    border: 1px solid color-mix(in srgb, var(--vif) 35%, transparent);
  }
  .ref {
    font: 700 11px var(--titre);
    letter-spacing: 2px;
    color: var(--vif);
    text-transform: uppercase;
  }
  .contrat p {
    margin: 0;
    font-size: 14px;
    color: #c9dbef;
  }
  .contrat .prix {
    font: 24px var(--mono);
    color: var(--vif);
  }
  .note {
    font-size: 13px;
    color: #c9dbef;
  }
  .manque {
    font-size: 13px;
    color: #ffb547;
  }
  @media (max-width: 1100px) {
    .rachat {
      grid-template-columns: 1fr;
    }
  }
  @media (max-width: 900px) {
    .rachat {
      padding: 0 12px;
    }
    td,
    th {
      padding-inline: 8px;
    }
    .choix {
      width: 36px;
    }
  }
</style>
