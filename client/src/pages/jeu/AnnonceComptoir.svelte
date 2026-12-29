<script lang="ts">
  import { monnaie } from '../../lib/monnaie.svelte';
  // D748 (48) : au Comptoir, l'annonce se prépare dans le visiophone. La page choisit l'objet (en cartes) ;
  // ici, la quantité, le prix total, et ce que l'acheteur de la Métropole en donnerait, pour comparer.
  import { api } from '../../lib/api';
  import { bornesComptoir, demander, fiche, jeu, libelleQuantite, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { nombre, remplir, taux } from '../../lib/format';
  import { annonce, fraisPort, rachatDuJour } from '../../lib/ventes.svelte';
  import ImageObjet from './ImageObjet.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.comptoir;
  const tv = textes.jeu.ville_v5.comptoir;
  const compagnies: Record<string, { nom: string }> = textes.jeu.compagnies;
  const catalogue = jeu.catalogue!;
  const regles = catalogue.metropole.regles;

  const objet = $derived(annonce.objet);
  // D964 : des unités entières (le vrac en kg entiers) ; les miettes laissées par une vente ne se revendent pas.
  const max = $derived(Math.floor(((vue.etat.entrepot as Record<string, number>)[objet] ?? 0) + 1e-9));
  const vrac = $derived(fiche(objet)?.vrac ?? false);
  // Un nouvel objet : tout son stock par défaut (un vrac en kg entiers), à ce qu'il vaut (le milieu des bornes, de 0,2 à 5 fois).
  $effect(() => {
    void objet;
    annonce.quantite = Math.max(1, Math.floor(max + 1e-9));
    const b = objet ? bornesComptoir(objet, annonce.quantite) : null;
    if (b) annonce.prix = Math.round(Math.sqrt(b[0] * b[1]));
  });
  const quantiteOk = $derived(
    annonce.quantite >= 1 && annonce.quantite <= max && Number.isInteger(annonce.quantite),
  );
  const bornes = $derived(objet && quantiteOk ? bornesComptoir(objet, annonce.quantite) : null);
  const prixOk = $derived(Number.isInteger(annonce.prix) && bornes !== null && annonce.prix >= bornes[0] && annonce.prix <= bornes[1]);

  /** Chez l'acheteur de ta Métropole, au cours du jour, après la taxe et la course. */
  const ville = $derived(catalogue.metropole.ville.find((v) => v.id === vue.etat.metropole) ?? catalogue.metropole.ville[0]);
  const cours = $derived(objet ? rachatDuJour(vue, catalogue, objet, ville.acheteur) : undefined);
  const chezAcheteur = $derived.by(() => {
    if (cours === undefined || !quantiteOk) return null;
    const brut = Math.floor(annonce.quantite * cours + 1e-9);
    const taxe = Math.floor((brut * regles.taxe_pct) / 100);
    const contrat = (vue.etat.contrats?.[ville.acheteur] ?? 0) > vue.maintenant;
    const course = contrat ? 0 : Math.min(fraisPort(vue, catalogue, ville.course_tx), brut - taxe);
    return { brut, net: Math.max(0, brut - taxe - course) };
  });

  async function vendre() {
    const quantite = annonce.quantite;
    const fait = await demander(
      () => api.vendreComptoir({ objet, quantite, prix_tx: annonce.prix }),
      remplir(t.mis_en_vente, { quoi: libelleQuantite(objet, quantite) }),
    );
    if (fait) annonce.version += 1;
  }
</script>

{#if objet}
  <div class="annonce">
    <p class="lab">{tv.ton_annonce}</p>
    <div class="retenu">
      <ImageObjet {objet} taille={40} />
      <b>{nomObjet(objet)}</b>
    </div>
    <label>
      <span>{vrac ? tv.quantite_kg : t.quantite} <small>{remplir(tv.sur, { n: quantiteCourte(objet, max) })}</small></span>
      <input type="number" min="1" max={max} step="1" bind:value={annonce.quantite} />
    </label>
    <label>
      <span>{t.prix} {#if bornes}<small>{remplir(tv.de_a, { min: nombre(bornes[0]), max: nombre(bornes[1]) })}</small>{/if}</span>
      <input type="number" min={bornes?.[0] ?? 1} max={bornes?.[1]} step="1" bind:value={annonce.prix} />
    </label>
    <button class="vendre" disabled={jeu.occupe || !quantiteOk || !prixOk} onclick={() => void vendre()}>
      {remplir(tv.mettre_en_vente, { tx: nombre(prixOk ? annonce.prix : 0) })}
    </button>
    {#if chezAcheteur && cours !== undefined}
      <p class="compare">
        {remplir(tv.chez_acheteur, {
          nom: compagnies[ville.acheteur]?.nom ?? ville.acheteur,
          net: nombre(chezAcheteur.net),
          brut: nombre(chezAcheteur.brut),
          cours: taux(cours),
          unite: vrac ? `${monnaie.sigle}/kg` : monnaie.sigle,
        })}
      </p>
    {/if}
  </div>
{/if}

<style>
  .annonce {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 12px 12px 14px;
    border-top: 1px solid rgba(120, 190, 255, 0.12);
  }
  .lab {
    margin: 0;
    font: 700 11px/1 var(--corps);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: #a9bfdc;
  }
  .retenu {
    display: flex;
    align-items: center;
    gap: 10px;
    color: #f2f6fc;
    font: 700 14px/1.2 var(--corps);
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 6px;
    font: 500 13px/1.2 var(--corps);
    color: #cfdcec;
  }
  label small {
    color: #8fa6c2;
  }
  input {
    padding: 9px 10px;
    border: 1px solid rgba(120, 190, 255, 0.3);
    background: #070f1d;
    color: #f2f6fc;
    font: 500 14px/1.2 var(--corps);
  }
  .vendre {
    height: 36px;
    border: 1px solid #43d1ff;
    background: #43d1ff;
    color: #03121c;
    font: 700 12px/1 var(--corps);
    letter-spacing: 0.06em;
    text-transform: uppercase;
    cursor: pointer;
  }
  .vendre:hover:not(:disabled) {
    background: #7fe1ff;
  }
  .vendre:disabled {
    background: transparent;
    color: #a9bcd3;
    border: 1px dashed rgba(169, 188, 211, 0.55);
    cursor: not-allowed;
  }
  .compare {
    margin: 0;
    font: 400 12px/1.4 var(--corps);
    color: #b4cde6;
  }
  @media (max-width: 900px) {
    input {
      height: 44px;
      font-size: 16px;
    }
    .vendre {
      height: 46px;
      font-size: 14px;
    }
    .lab,
    label small {
      font-size: 12px;
    }
  }
</style>
