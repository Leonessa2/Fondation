<script lang="ts">
  // Le Centre de recyclage, enseigne de la Métropole (BIBLE §8.4, D646 ; à ne pas confondre avec le Recycleur de la base) : il rachète l'occasion (vaisseaux, véhicules, robots,
  // équipements), payée tout de suite ; et revend d'occasion ce que les colons de la planète lui ont
  // cédé, livré par cargo.
  import { onMount } from 'svelte';
  import { api } from '../../lib/api';
  import { agir, demander, fiche, jeu, libelleQuantite, nomObjet } from '../../lib/base.svelte';
  import { nombre, poids, remplir } from '../../lib/format';
  import ImageObjet from './ImageObjet.svelte';
  import { fraisPort } from '../../lib/ventes.svelte';
  import { trajet } from '../../lib/villes';
  import textes from '../../textes/fr.json';
  import type { Occasion } from '../../types/Occasion';
  import type { VueBase } from '../../types/VueBase';

  // D746 (44) : les kilos de déchets à faire enlever, pour l'encadré de la page.
  let { vue, kg = $bindable(0) }: { vue: VueBase; kg?: number } = $props();
  const tv = textes.jeu.ville_v5.recyclage;
  const compagnies: Record<string, { nom: string }> = textes.jeu.compagnies;

  const t = textes.jeu.centre_recyclage;
  const catalogue = jeu.catalogue!;
  const regles = catalogue.recyclage;
  const taxe = catalogue.metropole.regles.taxe_pct;
  const delai = $derived(
    (catalogue.metropole.ville.find((v) => v.id === vue.etat.metropole) ?? catalogue.metropole.ville[0]).delai_s,
  );

  /** Le prix neuf : le plus haut des enseignes qui le vendent (comme le moteur). */
  function prixNeuf(objet: string): number | null {
    const prix = catalogue.metropole.article.filter((a) => a.objet === objet && a.achat != null).map((a) => a.achat!);
    return prix.length > 0 ? Math.max(...prix) : null;
  }
  function reprend(objet: string): boolean {
    const f = fiche(objet);
    return !!f && !f.vrac && regles.categories.includes(f.categorie) && prixNeuf(objet) !== null;
  }
  const rachat = (objet: string, q: number) => {
    const montant = Math.floor(((prixNeuf(objet) ?? 0) * q * regles.rachat_pct) / 100);
    return montant - Math.floor((montant * taxe) / 100);
  };
  const occasion = (objet: string, q: number) =>
    Math.max(1, Math.ceil(((prixNeuf(objet) ?? 0) * q * regles.revente_pct) / 100));

  let stock = $state<Occasion[] | null>(null);
  function charger() {
    api
      .recyclage()
      .then((r) => (stock = r.stock))
      .catch(() => (stock = []));
  }
  onMount(charger);

  // Ce que l'Entrepôt peut céder.
  const cessibles = $derived(
    Object.entries(vue.etat.entrepot as Record<string, number>)
      .filter(([objet, q]) => q >= 1 && reprend(objet))
      .map(([objet, q]) => ({ objet, quantite: Math.floor(q) }))
      .sort((a, b) => nomObjet(a.objet).localeCompare(nomObjet(b.objet))),
  );

  // L'enlèvement légal des déchets de l'Entrepôt (D664) : le prix au kg plus la course ; la facture
  // compte pour le contrôleur de la Capitale (D658).
  const dechets = $derived(
    catalogue.capitale.inspection.dechets
      .map((objet) => ({ objet, kg: (vue.etat.entrepot as Record<string, number>)[objet] ?? 0 }))
      // D750 (Q14) : le Centre n'enlève que les déchets ; la ferraille se vend chez l'acheteur de la Métropole.
      .filter((d) => d.kg > 0 && d.objet !== 'ferraille'),
  );
  const ferraille = $derived((vue.etat.entrepot as Record<string, number>).ferraille ?? 0);
  const acheteur = $derived(
    (catalogue.metropole.ville.find((v) => v.id === vue.etat.metropole) ?? catalogue.metropole.ville[0]).acheteur,
  );
  const kgDechets = $derived(dechets.reduce((s, d) => s + d.kg, 0));
  $effect(() => {
    kg = kgDechets;
  });
  const course = $derived(
    fraisPort(
      vue,
      catalogue,
      (catalogue.metropole.ville.find((v) => v.id === vue.etat.metropole) ?? catalogue.metropole.ville[0]).course_tx,
    ),
  );
  const prixEnlevement = $derived(Math.ceil(kgDechets * regles.enlevement_kg_tx) + course);
  async function enlever() {
    await agir(
      { type: 'enlever_dechets', flotte: null },
      remplir(t.enleve, { kg: nombre(Math.round(kgDechets)), tx: nombre(prixEnlevement) }),
    );
  }

  async function ceder(objet: string) {
    const fait = await demander(
      () => api.cederRecyclage({ objet, quantite: 1 }),
      remplir(t.cede, { nom: nomObjet(objet), tx: nombre(rachat(objet, 1)) }),
    );
    if (fait) charger();
  }
  async function acheter(objet: string) {
    await demander(
      () => api.acheterRecyclage({ objet, quantite: 1 }),
      remplir(t.achete, { nom: nomObjet(objet), temps: trajet(delai) }),
    );
    charger();
  }
</script>

<!-- D748 : l'enlèvement des déchets d'abord, chaque bloc sur un panneau sombre. -->
<section class="recyclage">
  <h2>{t.enlever_titre}</h2>
  <p class="note">{remplir(tv.enlever_texte, { prix: String(regles.enlevement_kg_tx).replace('.', ',') })}</p>
  {#if dechets.length === 0}
    <p class="note fine">
      {tv.aucun_dechet}{#if ferraille > 0}
        {remplir(tv.ferraille, { kg: poids(ferraille), nom: compagnies[acheteur]?.nom ?? acheteur })}{/if}
    </p>
  {:else}
    <ul class="objets">
      {#each dechets as d (d.objet)}
        <li>
          <ImageObjet objet={d.objet} />
          <div class="quoi">
            <h3>{libelleQuantite(d.objet, d.kg)}</h3>
            <p>{t.dans_entrepot}</p>
          </div>
        </li>
      {/each}
    </ul>
    <div class="enlever">
      <button
        class="cta"
        class:manque={vue.etat.tx < prixEnlevement}
        disabled={jeu.occupe || vue.etat.tx < prixEnlevement}
        onclick={() => void enlever()}
      >
        {vue.etat.tx < prixEnlevement
          ? remplir(textes.jeu.ville_v5.manque, { tx: nombre(prixEnlevement - vue.etat.tx) })
          : remplir(tv.enlever, { tx: nombre(prixEnlevement) })}
      </button>
      <p class="note fine">{remplir(tv.dont_course, { tx: nombre(course) })}</p>
    </div>
  {/if}
</section>

<section class="recyclage">
  <h2>{t.occasion_titre}</h2>
  <p class="note">{remplir(tv.occasion_texte, { pct: regles.revente_pct })}</p>
  {#if stock === null}
    <p class="note" role="status">{t.charge}</p>
  {:else if stock.length === 0}
    <p class="note">{t.vide}</p>
  {:else}
    <ul class="objets">
      {#each stock as o (o.objet)}
        <li>
          <ImageObjet objet={o.objet} />
          <div class="quoi">
            <h3>{nomObjet(o.objet)}</h3>
            <p>{remplir(t.en_stock, { n: nombre(Math.floor(o.quantite)) })}</p>
          </div>
          <button
            class="cta"
            disabled={jeu.occupe || vue.etat.tx < occasion(o.objet, 1)}
            onclick={() => void acheter(o.objet)}
          >
            {remplir(t.acheter, { tx: nombre(occasion(o.objet, 1)) })}
          </button>
        </li>
      {/each}
    </ul>
  {/if}


  <h2>{t.ceder_titre}</h2>
  <p class="note">{remplir(t.ceder_texte, { pct: regles.rachat_pct, taxe })}</p>
  {#if cessibles.length === 0}
    <p class="note">{t.rien}</p>
  {:else}
    <ul class="objets">
      {#each cessibles as c (c.objet)}
        <li>
          <ImageObjet objet={c.objet} />
          <div class="quoi">
            <h3>{libelleQuantite(c.objet, c.quantite)}</h3>
            <p>{t.dans_entrepot}</p>
          </div>
          <button class="cta discret" disabled={jeu.occupe} onclick={() => void ceder(c.objet)}>
            {remplir(t.ceder, { tx: nombre(rachat(c.objet, 1)) })}
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  .recyclage {
    display: grid;
    gap: 12px;
    margin: 0 0 12px;
    padding: 16px 18px;
    background: rgba(4, 10, 22, 0.86);
    border: 1px solid rgba(255, 255, 255, 0.08);
  }
  .fine {
    font-size: 12px;
    color: #a9bfdc;
  }
  .enlever {
    display: grid;
    gap: 6px;
    max-width: 444px;
  }
  .enlever .cta {
    width: 100%;
    padding: 10px 14px;
  }
  h2 {
    margin: 6px 0 0;
    color: var(--vif);
    font: 700 18px/1.2 Rajdhani, sans-serif;
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }
  .note {
    margin: 0;
    color: #c9d8ea;
    font-size: 14px;
  }
  .objets {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(320px, 1fr));
    gap: 10px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .objets li {
    display: grid;
    grid-template-columns: 56px 1fr auto;
    align-items: center;
    gap: 12px;
    padding: 10px 12px;
    background: rgba(6, 13, 26, 0.7);
    border: 1px solid rgba(120, 190, 255, 0.2);
    border-top: 2px solid var(--vif);
  }
  h3 {
    margin: 0;
    color: #e8f3ff;
    font: 700 16px/1.2 Rajdhani, sans-serif;
  }
  .quoi p {
    margin: 2px 0 0;
    color: #8fb0d3;
    font-size: 13px;
  }
  .cta {
    padding: 7px 14px;
    background: var(--vif);
    border: 0;
    color: #04101c;
    font: 700 13px/1 Rajdhani, sans-serif;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    cursor: pointer;
  }
  .cta.discret {
    background: none;
    border: 1px solid var(--vif);
    color: var(--vif);
  }
  .cta:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
</style>
