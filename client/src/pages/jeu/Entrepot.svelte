<script lang="ts">
  // L'Entrepôt : tout ce que la base possède, au poids, avec la variation de chaque objet.
  import { jeu, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import Bloc from '../../lib/Bloc.svelte';
  import { CHEMINS } from '../../lib/ecrans';
  import { debit, duree, nombre, poids, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { dessinObjet } from '../../lib/icones';
  import Jauge from '../../lib/Jauge.svelte';
  import Lien from '../../lib/Lien.svelte';
  import textes from '../../textes/fr.json';
  import type { FicheObjet } from '../../types/FicheObjet';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.entrepot;
  const categories: Record<string, string> = textes.jeu.categories;
  const catalogue = jeu.catalogue!;
  const blocage = 1 + catalogue.batiments.regles.surcharge_blocage;

  const ORDRE = ['ressource', 'piece', 'combustible', 'equipement', 'robot', 'baie', 'personnel', 'outil'];

  const bilan = $derived(vue.bilan);
  const remplissage = $derived(bilan.entrepot_capacite_kg > 0 ? bilan.entrepot_kg / bilan.entrepot_capacite_kg : 0);

  type Ligne = { fiche: FicheObjet; quantite: number; variation: number };

  const groupes = $derived(
    ORDRE.map((categorie) => ({
      categorie,
      lignes: catalogue.objets.objet
        .filter((fiche) => fiche.categorie === categorie)
        .map((fiche): Ligne => ({
          fiche,
          quantite: vue.etat.entrepot[fiche.id] ?? 0,
          variation: bilan.debits[fiche.id] ?? 0,
        }))
        .filter((ligne) => ligne.quantite > 1e-6 || Math.abs(ligne.variation) > 1e-6),
    })).filter((groupe) => groupe.lignes.length > 0),
  );

  const pleinDans = $derived(
    bilan.entrepot_kg_h > 1e-6 && bilan.entrepot_kg < bilan.entrepot_capacite_kg
      ? ((bilan.entrepot_capacite_kg - bilan.entrepot_kg) / bilan.entrepot_kg_h) * 3600
      : null,
  );
</script>

<div class="entrepot">
  <Bloc titre={t.poids} note="{poids(bilan.entrepot_kg)} / {poids(bilan.entrepot_capacite_kg)}">
    <div class="releve">
      <span
        class="mono chiffre"
        class:ton-danger={bilan.entrepot_bloque}
        class:ton-attention={!bilan.entrepot_bloque && remplissage > 1}
      >
        {nombre(remplissage * 100)} %
      </span>
      <span class="mono secondaire">
        {debit(bilan.entrepot_kg_h, 'kg')}{pleinDans !== null
          ? ` · ${remplir(t.plein_dans, { duree: duree(pleinDans) })}`
          : ''}
      </span>
    </div>
    <Jauge
      part={remplissage / blocage}
      repere={1 / blocage}
      ton={bilan.entrepot_bloque ? 'danger' : remplissage > 1 ? 'attention' : 'accent'}
      libelle={t.jauge}
    />
    <p class="aide">{t.surcharge_aide}</p>
  </Bloc>

  {#each groupes as groupe (groupe.categorie)}
    <section>
      <h2 class="etiquette">{categories[groupe.categorie] ?? groupe.categorie}</h2>
      <ul>
        {#each groupe.lignes as ligne (ligne.fiche.id)}
          {@const dessin = dessinObjet(ligne.fiche.id, ligne.fiche.categorie)}
          <li>
            <Icone trace={dessin.trace} couleur={dessin.couleur} />
            <span class="nom">{nomObjet(ligne.fiche.id)}</span>
            <span class="mono quantite">
              {quantiteCourte(ligne.fiche.id, ligne.quantite)}
              {#if !ligne.fiche.vrac}
                <span class="secondaire">· {poids(Math.floor(ligne.quantite + 1e-9) * ligne.fiche.poids_kg)}</span>
              {/if}
            </span>
            <span
              class="mono variation"
              class:ton-ok={ligne.variation > 1e-6}
              class:ton-attention={ligne.variation < -1e-6}
            >
              {Math.abs(ligne.variation) > 1e-6 ? debit(ligne.variation, ligne.fiche.vrac ? 'kg' : 'u.') : ''}
            </span>
          </li>
        {/each}
      </ul>
    </section>
  {:else}
    <p class="aide">{t.vide}</p>
  {/each}

  <Lien vers={CHEMINS.metropole} classe="bouton fantome petit">{t.vendre}</Lien>
</div>

<style>
  .entrepot {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: 1.2rem;
    max-width: 760px;
  }
  .entrepot > :global(a.bouton) {
    align-self: flex-start;
  }
  .releve {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 0.5rem 1rem;
    flex-wrap: wrap;
  }
  .chiffre {
    font-size: 2.4rem;
    line-height: 1;
  }
  section {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    background: var(--verre);
    border: 1px solid var(--lisere);
  }
  li {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto minmax(5.5rem, auto);
    align-items: center;
    gap: 0.75rem;
    min-height: 48px;
    padding: 0.4rem 0.9rem;
  }
  li + li {
    border-top: 1px solid var(--lisere);
  }
  .nom {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .quantite {
    text-align: right;
  }
  .variation {
    text-align: right;
    font-size: 0.86rem;
  }
  @media (max-width: 480px) {
    li {
      grid-template-columns: auto minmax(0, 1fr) auto;
      padding: 0.45rem 0.7rem;
      row-gap: 0;
    }
    .variation {
      grid-column: 2 / -1;
    }
    .variation:empty {
      display: none;
    }
  }
</style>
