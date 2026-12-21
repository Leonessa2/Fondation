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
  import { montre, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { Partie } from '../../types/Partie';
  import type { VueBase } from '../../types/VueBase';
  import Circuit from './circuit/Circuit.svelte';
  import ColonneTete from './circuit/ColonneTete.svelte';
  import FlecheFlux from './circuit/FlecheFlux.svelte';
  import Panneau from './circuit/Panneau.svelte';

  // `partie` (D1475) : un bâtiment qui transforme montre son Entrée, puis sa Sortie.
  let { vue, batiment, partie = null }: { vue: VueBase; batiment: IdBatiment; partie?: Partie | null } = $props();

  const t = textes.jeu.stockage;
  const tp = textes.jeu.production;
  const noms: Record<string, { nom: string }> = textes.jeu.batiments;
  const accepte: Record<string, string> = t.accepte;
  /** Toujours au moins autant de cases, pour qu'on voie la place qui reste. */
  const CASES = 8;
  const entier = $derived(vue.batiments.find((b) => b.id === batiment)?.stockage ?? null);
  const s = $derived(partie ? (entier?.[partie] ?? null) : entier);
  /** Le Chantier raccourcit les améliorations de toute la base. */
  const reduction = $derived.by(() => {
    const r = jeu.catalogue!.batiments.regles;
    const niveau = vue.etat.batiments.chantier?.niveau ?? 0;
    return niveau * r.chantier_vitesse_par_niveau * 100;
  });
  const contenu = $derived(
    s
      ? Object.entries(s.contenu)
          .map(([o, q]): [string, number] => [o, q ?? 0])
          .filter(([, q]) => q > 1e-6)
          .sort((a, b) => b[1] - a[1])
      : [],
  );
  const part = $derived(s && s.capacite_kg > 0 ? (s.poids_kg / s.capacite_kg) * 100 : 0);
  const couleur = $derived(part > 100 ? '#ff6b6b' : part > 90 ? '#ffb547' : '#b48cff');
</script>

{#if s}
  <div class="stockage" class:encadre={montre('batiment:stockage')}>
    <Panneau
      titre={partie ? t[partie] : t.son_stockage}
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
            <li class="case">
              <span class="photo">
                {#if photoObjet(objet)}<img src={photoObjet(objet)} alt="" />{:else}<Icone
                    trace={dessin.trace}
                    couleur={dessin.couleur}
                    taille={24}
                  />{/if}
              </span>
              <span class="nom">{nomObjet(objet)}</span>
              <span class="q">{quantiteCourte(objet, q)}</span>
            </li>
          {/each}
          {#each { length: Math.max(0, CASES - contenu.length) }, i (i)}
            <li class="case vide" title={accepte[batiment] ?? ''}></li>
          {/each}
        </ul>
        <FlecheFlux haut={34} col={2} />

        <ColonneTete titre={t.rempli} valeur={nombre(part)} unite="%" couleur="#b48cff" col={3} />
        <div class="boite" style:--col={3}>
          <span class="gros">{nombre(s.poids_kg, s.poids_kg < 10 && s.poids_kg % 1 !== 0 ? 1 : 0)}<small>
              kg / {poids(s.capacite_kg)}</small
            ></span>
          <span class="fil"><span style:width="{Math.min(100, part)}%" style:background={couleur}></span></span>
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
  }
  .case.vide {
    border-style: dashed;
    border-color: rgba(120, 190, 255, 0.28);
    background: rgba(4, 10, 22, 0.35);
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
  .gros {
    font: 30px var(--mono);
    color: #e8f3ff;
  }
  .gros small {
    font-size: 13px;
    color: #8fb0d3;
  }
  .fil {
    height: 6px;
    background: rgba(120, 190, 255, 0.12);
  }
  .fil span {
    display: block;
    height: 100%;
  }
  .boite button {
    width: 100%;
  }
</style>
