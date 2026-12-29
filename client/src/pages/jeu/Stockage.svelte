<script lang="ts">
  // Le stockage d'un bâtiment (D546, D547) : ce qu'il garde, et ce qu'on peut y ranger. On n'y range
  // que ce qui lui est destiné ; l'Entrepôt prend tout. Dessin de la maquette v4 (D592) : « Son
  // stockage » : ce qu'il garde (une case par matière) → « vider » → rempli, avec « Vider vers
  // l'Entrepôt ».
  import { agir, fiche, jeu, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { nombre, poids, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { dessinObjet } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import { basculer, estSelection } from '../../lib/interface.svelte';
  import { montre, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { Partie } from '../../types/Partie';
  import type { VueBase } from '../../types/VueBase';
  import Circuit from './circuit/Circuit.svelte';
  import ColonneTete from './circuit/ColonneTete.svelte';
  import FlecheFlux from './circuit/FlecheFlux.svelte';
  import JaugeStockage from './circuit/JaugeStockage.svelte';
  import Panneau from './circuit/Panneau.svelte';

  // `partie` (D1475) : un bâtiment qui transforme montre son Entrée, puis sa Sortie.
  let { vue, batiment, partie = null }: { vue: VueBase; batiment: IdBatiment; partie?: Partie | null } = $props();

  const t = textes.jeu.stockage;
  const tp = textes.jeu.production;
  const noms: Record<string, { nom: string }> = textes.jeu.batiments;
  const accepte: Record<string, string> = t.accepte;
  const entier = $derived(vue.batiments.find((b) => b.id === batiment)?.stockage ?? null);
  const s = $derived(partie ? (entier?.[partie] ?? null) : entier);
  /** Le Chantier raccourcit les améliorations de toute la base. */
  const reduction = $derived.by(() => {
    const r = jeu.catalogue!.batiments.regles;
    const niveau = vue.etat.batiments.chantier?.niveau ?? 0;
    return niveau * r.chantier_vitesse_par_niveau * 100;
  });
  const clic = $derived(batiment === 'perimetre' && vue.etat.tutoriel >= TUTO.LIBRE);
  const contenu = $derived(
    s
      ? Object.entries(s.contenu)
          .map(([o, q]): [string, number] => [o, q ?? 0])
          .filter(([, q]) => q > 1e-6)
          .sort((a, b) => b[1] - a[1])
      : [],
  );
</script>

{#if s}
  <div class="stockage" class:encadre={montre('batiment:stockage')}>
    <Panneau
      titre={partie ? t[partie] : batiment === 'perimetre' ? t.munitions : t.son_stockage}
      badge="{poids(s.poids_kg)} / {poids(s.capacite_kg)}"
      droite={partie ? t[`${partie}_aide`] : (accepte[batiment] ?? '')}
      aide={batiment !== 'chantier' || partie === 'entree' ? '' : reduction > 0 ? remplir(t.chantier, { n: nombre(reduction) }) : t.chantier_zero}
    >
      <Circuit colonnes="minmax(0, 860px) var(--fleche, 88px) minmax(220px, 260px) minmax(0, 1fr)">
        <ColonneTete
          titre={t.garde}
          valeur={String(contenu.length)}
          unite={contenu.length === 1 ? t.matiere : t.matieres}
          col={1}
        />
        <ul class="cases" style:--col={1}>
          {#each contenu as [objet, q] (objet)}
            {@const dessin = dessinObjet(objet, fiche(objet)?.categorie ?? '')}
            <!-- D2024 : au Périmètre, un clic ouvre la fiche de ces munitions, qui les retire. -->
            {@const choisie = clic && estSelection({ genre: 'munition', objet })}
            <li>
            <svelte:element
              this={clic ? 'button' : 'div'}
              class="case"
              class:clic
              class:choisie
              role={clic ? 'button' : undefined}
              aria-pressed={clic ? choisie : undefined}
              onclick={clic ? () => basculer({ genre: 'munition', objet }) : undefined}
            >
              <span class="photo">
                {#if photoObjet(objet)}<img src={photoObjet(objet)} alt="" />{:else}<Icone
                    trace={dessin.trace}
                    couleur={dessin.couleur}
                    taille={24}
                  />{/if}
              </span>
              <span class="nom">{nomObjet(objet)}</span>
              <span class="q">{quantiteCourte(objet, q)}</span>
            </svelte:element>
            </li>
          {/each}
          <!-- D1551 : seul ce qui est rangé se voit ; la jauge dit la place qui reste. -->
          {#if contenu.length === 0}<li class="rien">{partie === 'entree' ? tp.entree_vide : partie === 'sortie' ? tp.sortie_vide : tp.stockage_vide}</li>{/if}
        </ul>
        <FlecheFlux haut={34} col={2} />

        <ColonneTete titre={t.rempli} couleur="#b48cff" col={3} />
        <div class="boite" style:--col={3}>
          <JaugeStockage kg={s.poids_kg} max={s.capacite_kg} />
          {#if contenu.length > 0 && vue.etat.tutoriel >= TUTO.LIBRE}
            <button
              class="btn sm ghost"
              disabled={jeu.occupe}
              onclick={() => void agir({ type: 'vider', batiment, partie }, remplir(tp.vide_fait, { nom: noms[batiment].nom }))}
            >
              {partie === 'entree' ? tp.reprendre : tp.vider}
            </button>
          {/if}
        </div>
      </Circuit>
    </Panneau>
  </div>
{/if}

<style>
  .cases {
    display: grid;
    grid-template-columns: repeat(auto-fill, var(--item-largeur));
    gap: 8px;
  }
  .case {
    display: flex;
    flex-direction: column;
    width: var(--item-largeur);
    height: var(--item-hauteur);
    padding: 6px;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: rgba(4, 10, 22, 0.9);
    text-align: left;
  }
  .case.clic {
    cursor: pointer;
  }
  .case.clic:hover,
  .case.choisie {
    border-color: #43d1ff;
  }
  .rien {
    grid-column: 1 / -1;
    font-size: 14px;
    color: #8fb0d3;
  }
  .photo {
    display: grid;
    place-items: center;
    flex: none;
    height: var(--item-photo);
    overflow: hidden;
    background: radial-gradient(circle at 50% 45%, rgba(67, 209, 255, 0.12), rgba(4, 10, 22, 0.95) 70%);
  }
  .photo img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .nom {
    padding: 4px 0 0;
    font-size: 13px;
    color: #c9dbef;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .q {
    font: 12px var(--mono);
    color: #e8f3ff;
  }
  .boite {
    align-self: start;
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px;
    border: 1px solid rgba(180, 140, 255, 0.4);
    background: linear-gradient(180deg, rgba(180, 140, 255, 0.1), rgba(4, 10, 22, 0.8) 60%);
  }
  .boite button {
    width: 100%;
  }
</style>
