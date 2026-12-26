<script lang="ts">
  // Le Comptoir (BIBLE §8.4, D645) : des objets à prix fixe entre colons de la planète. On achète une
  // annonce (livrée par cargo, un Quai occupé), on retire la sienne, ou on met en vente depuis
  // l'Entrepôt : l'objet le quitte aussitôt, le premier qui paie l'emporte.
  import { onMount } from 'svelte';
  import { api } from '../../lib/api';
  import { demander, fiche, jeu, libelleQuantite, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { passager } from '../../lib/depots';
  import { nombre, pourMille, remplir } from '../../lib/format';
  import { ui } from '../../lib/interface.svelte';
  import FormulaireAnnonce from './AnnonceComptoir.svelte';
  import ImageObjet from './ImageObjet.svelte';
  import { trajet } from '../../lib/villes';
  import { annonce, fraisPort } from '../../lib/ventes.svelte';
  import textes from '../../textes/fr.json';
  import type { AnnonceComptoir } from '../../types/AnnonceComptoir';
  import type { VueBase } from '../../types/VueBase';

  // D746 (44) : le nombre de tes annonces en cours, pour l'encadré de la page.
  let { vue, miennes = $bindable(0) }: { vue: VueBase; miennes?: number } = $props();
  const tv = textes.jeu.ville_v5.comptoir;

  const t = textes.jeu.comptoir;
  const catalogue = jeu.catalogue!;
  const taxe = catalogue.metropole.regles.taxe_pct;
  // D807 : la taxe des Superviseurs votée au Parlement de la planète, en pour mille, au Trésor public.
  const superviseurs = $derived(vue.etat.lois[vue.etat.planete]?.taxe_superviseurs_pm ?? 0);
  const delai = $derived(
    (catalogue.metropole.ville.find((v) => v.id === vue.etat.metropole) ?? catalogue.metropole.ville[0]).delai_s,
  );

  // Un marché surveillé : ni humains, ni équipage, ni contrebande (D664) ; seulement les objets connus
  // (pas les stocks internes des bâtiments).
  const interdit = (o: string) =>
    !fiche(o) ||
    o === 'humain' ||
    passager(o) ||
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
  // Une annonce mise en vente depuis le visiophone : on relit les annonces.
  let vue_version = 0;
  $effect(() => {
    if (annonce.version !== vue_version) {
      vue_version = annonce.version;
      charger();
    }
  });
  $effect(() => {
    miennes = (annonces ?? []).filter((a) => a.a_moi).length;
  });

  // Ce que l'Entrepôt peut mettre en vente.
  const enStock = $derived(
    Object.entries(vue.etat.entrepot as Record<string, number>)
      .filter(([o, q]) => q >= 1 - 1e-9 && !interdit(o))
      .map(([objet]) => objet)
      .sort((a, b) => nomObjet(a).localeCompare(nomObjet(b))),
  );
  // L'objet choisi ici ; la quantité et le prix se règlent dans le visiophone (AnnonceComptoir).
  const choisi = $derived(enStock.includes(annonce.objet) ? annonce.objet : (enStock[0] ?? ''));
  $effect(() => {
    if (annonce.objet !== choisi) annonce.objet = choisi;
  });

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
  <!-- D748 : pas de titre « Annonces de la planète » tant qu'il n'y en a aucune. -->
  {#if annonces !== null && annonces.length > 0}
    <h2>{t.titre}</h2>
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
            <!-- D746 : « Il te manque N TX » en orange quand le solde ne suffit pas (un seul modèle de bouton). -->
            <button
              class="cta"
              class:manque={vue.etat.tx < a.prix_tx + livraison}
              disabled={jeu.occupe || vue.etat.tx < a.prix_tx + livraison}
              onclick={() => void acheter(a)}
            >
              {vue.etat.tx < a.prix_tx + livraison
                ? remplir(textes.jeu.ville_v5.manque, { tx: nombre(a.prix_tx + livraison - vue.etat.tx) })
                : remplir(t.acheter, { tx: nombre(a.prix_tx), livraison: nombre(livraison) })}
            </button>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}

  <h2>{t.vendre_titre}</h2>
  <p class="vide">
    {remplir(tv.vendre_texte, { pct: taxe })}
    {#if superviseurs > 0}{remplir(t.taxe_superviseurs, { pct: pourMille(superviseurs) })}{/if}
  </p>
  {#if enStock.length === 0}
    <p class="vide">{t.entrepot_vide}</p>
  {:else}
    <!-- L'objet à vendre se choisit en cartes illustrées, comme à l'Entrepôt (07/12 : « toujours très visuel »). -->
    <ul class="choix" aria-label={t.objet}>
      {#each enStock as o (o)}
        <li>
          <button class="carte" aria-pressed={o === choisi} onclick={() => (annonce.objet = o)}>
            <ImageObjet objet={o} taille={64} />
            <span class="nom">{nomObjet(o)}</span>
            <span class="combien">{quantiteCourte(o, (vue.etat.entrepot as Record<string, number>)[o] ?? 0)}</span>
          </button>
        </li>
        <!-- D1432 (M1, Z1) : au téléphone, pas de colonne de droite : l'annonce se prépare sous l'objet choisi. -->
        {#if ui.etroit && o === choisi}<li class="formulaire"><FormulaireAnnonce {vue} /></li>{/if}
      {/each}
    </ul>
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
  .vide {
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
    border: 1px solid #f0b429;
    color: #f0b429;
  }
  .cta:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
  @media (max-width: 900px) {
    .comptoir {
      padding: 14px 12px;
    }
    .annonces {
      grid-template-columns: minmax(0, 1fr);
    }
    .annonces li {
      grid-template-columns: 56px minmax(0, 1fr);
    }
    .annonces .cta {
      grid-column: 1 / -1;
    }
    .cta {
      min-height: 44px;
    }
    .choix {
      grid-template-columns: repeat(3, minmax(0, 1fr));
      grid-auto-flow: dense;
    }
    .carte .nom {
      overflow-wrap: anywhere;
    }
    .formulaire {
      grid-column: 1 / -1;
      background: rgba(4, 10, 22, 0.94);
      border: 1px solid var(--vif);
    }
  }
</style>
