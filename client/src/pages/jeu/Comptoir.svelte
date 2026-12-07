<script lang="ts">
  // Le Comptoir (BIBLE §8.4, D645) : des objets à prix fixe entre colons de la planète. On achète une
  // annonce (livrée par cargo, un Quai occupé), on retire la sienne, ou on met en vente depuis
  // l'Entrepôt : l'objet le quitte aussitôt, le premier qui paie l'emporte.
  import { onMount } from 'svelte';
  import { api } from '../../lib/api';
  import { demander, fiche, jeu, libelleQuantite, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { nombre, pourMille, remplir } from '../../lib/format';
  import ImageObjet from './ImageObjet.svelte';
  import { trajet } from '../../lib/villes';
  import { fraisPort } from '../../lib/ventes.svelte';
  import textes from '../../textes/fr.json';
  import type { AnnonceComptoir } from '../../types/AnnonceComptoir';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.comptoir;
  const catalogue = jeu.catalogue!;
  const taxe = catalogue.metropole.regles.taxe_pct;
  // D807 : la taxe des Superviseurs votée au Parlement de la planète, en pour mille, au Trésor public.
  const superviseurs = $derived(vue.etat.lois[vue.etat.planete]?.taxe_superviseurs_pm ?? 0);
  const net = (p: number) => p - Math.floor((p * taxe) / 100) - Math.floor((p * superviseurs) / 1000);
  const delai = $derived(
    (catalogue.metropole.ville.find((v) => v.id === vue.etat.metropole) ?? catalogue.metropole.ville[0]).delai_s,
  );

  // Un marché surveillé : ni humains, ni équipage, ni contrebande (D664) ; seulement les objets connus
  // (pas les stocks internes des bâtiments).
  const interdit = (o: string) =>
    !fiche(o) ||
    o === 'humain' ||
    o === 'survivant' ||
    fiche(o)?.categorie === 'equipage' ||
    catalogue.marche_noir.article.some((a) => a.prohibe && a.objet === o);
  // La livraison d'un achat : la course de la Métropole favorite, moins les frais de port de la ligue (D664).
  const livraison = $derived(
    fraisPort(
      vue,
      catalogue,
      (catalogue.metropole.ville.find((v) => v.id === vue.etat.metropole) ?? catalogue.metropole.ville[0]).course_tx,
    ),
  );

  let annonces = $state<AnnonceComptoir[] | null>(null);
  function charger() {
    api
      .comptoir()
      .then((r) => (annonces = r.annonces))
      .catch(() => (annonces = []));
  }
  onMount(charger);

  // Ce que l'Entrepôt peut mettre en vente.
  const enStock = $derived(
    Object.entries(vue.etat.entrepot as Record<string, number>)
      .filter(([o, q]) => q > 0 && !interdit(o))
      .map(([objet]) => objet)
      .sort((a, b) => nomObjet(a).localeCompare(nomObjet(b))),
  );
  let objet = $state('');
  let quantite = $state(1);
  let prix = $state(100);
  const choisi = $derived(enStock.includes(objet) ? objet : (enStock[0] ?? ''));
  const max = $derived((vue.etat.entrepot as Record<string, number>)[choisi] ?? 0);
  const vrac = $derived(fiche(choisi)?.vrac ?? false);
  const quantiteOk = $derived(quantite > 0 && quantite <= max + 1e-9 && (vrac || Number.isInteger(quantite)));
  const prixOk = $derived(Number.isInteger(prix) && prix >= 1);

  async function vendre() {
    const fait = await demander(
      () => api.vendreComptoir({ objet: choisi, quantite, prix_tx: prix }),
      remplir(t.mis_en_vente, { quoi: libelleQuantite(choisi, quantite) }),
    );
    if (fait) charger();
  }
  async function acheter(a: AnnonceComptoir) {
    await demander(
      () => api.acheterComptoir({ annonce: a.id }),
      remplir(t.achete, { quoi: libelleQuantite(a.objet, a.quantite), temps: trajet(delai) }),
    );
    charger();
  }
  async function retirer(a: AnnonceComptoir) {
    await demander(
      () => api.retirerComptoir({ annonce: a.id }),
      remplir(t.retire, { quoi: libelleQuantite(a.objet, a.quantite) }),
    );
    charger();
  }
</script>

<section class="comptoir">
  <h2>{t.titre}</h2>
  {#if annonces === null}
    <p class="vide" role="status">{t.charge}</p>
  {:else if annonces.length === 0}
    <p class="vide">{t.aucune}</p>
  {:else}
    <ul class="annonces">
      {#each annonces as a (a.id)}
        <li class:a-moi={a.a_moi}>
          <ImageObjet objet={a.objet} />
          <div class="quoi">
            <h3>{libelleQuantite(a.objet, a.quantite)}</h3>
            <p>{a.a_moi ? t.a_moi : remplir(t.par, { colon: a.vendeur })}</p>
          </div>
          {#if a.a_moi}
            <button class="cta discret" disabled={jeu.occupe} onclick={() => void retirer(a)}>{t.retirer}</button>
          {:else}
            <button class="cta" disabled={jeu.occupe || vue.etat.tx < a.prix_tx + livraison} onclick={() => void acheter(a)}>
              {remplir(t.acheter, { tx: nombre(a.prix_tx), livraison: nombre(livraison) })}
            </button>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}

  <h2>{t.vendre_titre}</h2>
  <p class="vide">
    {remplir(t.vendre_texte, { pct: taxe })}
    {#if superviseurs > 0}{remplir(t.taxe_superviseurs, { pct: pourMille(superviseurs) })}{/if}
  </p>
  {#if enStock.length === 0}
    <p class="vide">{t.entrepot_vide}</p>
  {:else}
    <!-- L'objet à vendre se choisit en cartes illustrées, comme à l'Entrepôt (07/12 : « toujours très visuel »). -->
    <ul class="choix" aria-label={t.objet}>
      {#each enStock as o (o)}
        <li>
          <button class="carte" aria-pressed={o === choisi} onclick={() => (objet = o)}>
            <ImageObjet objet={o} taille={64} />
            <span class="nom">{nomObjet(o)}</span>
            <span class="combien">{quantiteCourte(o, (vue.etat.entrepot as Record<string, number>)[o] ?? 0)}</span>
          </button>
        </li>
      {/each}
    </ul>
    <div class="vente">
      <div class="retenu">
        <ImageObjet objet={choisi} taille={40} />
        <span>{nomObjet(choisi)}</span>
      </div>
      <label>
        <span>{t.quantite}</span>
        <input type="number" min="1" max={max} step={vrac ? 'any' : 1} bind:value={quantite} />
      </label>
      <label>
        <span>{t.prix}</span>
        <input type="number" min="1" step="1" bind:value={prix} />
      </label>
      <button class="cta" disabled={jeu.occupe || !choisi || !quantiteOk || !prixOk} onclick={() => void vendre()}>
        {t.vendre}
      </button>
    </div>
    {#if prixOk}
      <p class="net">{remplir(t.net, { tx: nombre(net(prix)) })}</p>
    {/if}
  {/if}
</section>

<style>
  .comptoir {
    display: grid;
    gap: 12px;
    padding: 18px;
  }
  h2 {
    margin: 6px 0 0;
    color: var(--vif);
    font: 700 18px/1.2 Rajdhani, sans-serif;
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }
  .vide,
  .net {
    margin: 0;
    color: #c9d8ea;
    font-size: 14px;
  }
  .annonces {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(320px, 1fr));
    gap: 10px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .annonces li {
    display: grid;
    grid-template-columns: 56px 1fr auto;
    align-items: center;
    gap: 12px;
    padding: 10px 12px;
    background: rgba(6, 13, 26, 0.7);
    border: 1px solid rgba(120, 190, 255, 0.2);
    border-top: 2px solid var(--vif);
  }
  .annonces li.a-moi {
    border-top-color: #f0b429;
  }
  .choix {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(118px, 1fr));
    gap: 8px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .carte {
    display: grid;
    justify-items: center;
    gap: 6px;
    width: 100%;
    padding: 10px 6px 8px;
    background: rgba(6, 13, 26, 0.7);
    border: 1px solid rgba(120, 190, 255, 0.2);
    color: #e8f3ff;
    cursor: pointer;
  }
  .carte:hover {
    border-color: rgba(120, 190, 255, 0.55);
  }
  .carte[aria-pressed='true'] {
    border-color: var(--vif);
    box-shadow: inset 0 0 0 1px var(--vif);
  }
  .carte .nom {
    font: 700 14px/1.15 Rajdhani, sans-serif;
    text-align: center;
  }
  .carte .combien {
    color: #8fb0d3;
    font: 12px/1 var(--mono);
  }
  .retenu {
    display: flex;
    align-items: center;
    gap: 8px;
    color: #e8f3ff;
    font: 700 16px/1.2 Rajdhani, sans-serif;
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
  .vente {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: 12px;
  }
  label {
    display: grid;
    gap: 4px;
    color: #8fb0d3;
    font-size: 13px;
  }
  input {
    min-width: 140px;
    padding: 6px 8px;
    background: rgba(6, 13, 26, 0.85);
    border: 1px solid rgba(120, 190, 255, 0.35);
    color: #f2f6fb;
    font: inherit;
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
    border: 1px solid #f0b429;
    color: #f0b429;
  }
  .cta:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
</style>
