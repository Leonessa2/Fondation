<script lang="ts">
  // Une zone de stockage (D547) : petite, toujours de la même taille, avec ses cases. Une case vide
  // dit qu'on peut encore y ranger quelque chose ; une case pleine montre l'objet et sa quantité.
  import { fiche, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { nombre, poids } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { dessinObjet } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import textes from '../../textes/fr.json';

  let {
    contenu,
    charge,
    capacite,
    aide = '',
    encadre = false,
    sortir = null,
    choisi = null,
    titre = true,
    etiquette = null,
  }: {
    /** Ce qu'une case affiche au lieu de la quantité (la forme d'un équipier, D609). */
    etiquette?: ((objet: string) => string | null) | null;
    /** Objet → quantité. */
    contenu: [string, number][];
    charge: number;
    capacite: number;
    /** Afficher le titre, la jauge et le poids (pas dans une partie qui les montre déjà, D551). */
    titre?: boolean;
    /** Ce qu'on peut y ranger (bulle des cases vides). */
    aide?: string;
    encadre?: boolean;
    /** Un clic sur une case pleine ouvre sa fiche (D575 ; aucun : les cases ne se cliquent pas). */
    sortir?: ((objet: string) => void) | null;
    /** L'objet dont la fiche est ouverte (cadre cyan). */
    choisi?: string | null;
  } = $props();

  const t = textes.jeu.stockage;
  /** Toujours le même nombre de cases, quel que soit le bâtiment. */
  const CASES = 6;
  const pct = $derived(capacite > 0 ? (charge / capacite) * 100 : 0);
  const couleur = $derived(pct > 100 ? '#ff6b6b' : pct > 90 ? '#ffb547' : '#43d1ff');
  const surplus = $derived(Math.max(0, contenu.length - CASES));
  const montres = $derived(surplus > 0 ? contenu.slice(0, CASES - 1) : contenu);
</script>

<div class="zone" class:encadre>
  {#if titre}
  <p class="tete">
    <span class="lab">{t.titre}</span>
    <span class="fil"><span style:width="{Math.min(100, pct)}%" style:background={couleur}></span></span>
    <span class="mono">{nombre(pct)} %</span>
  </p>
  {/if}
  <ul class="cases" aria-label="{t.titre} · {poids(charge)} / {poids(capacite)}">
    {#each { length: CASES }, i (i)}
      {@const objet = montres[i]}
      <li>
        {#if objet}
          {@const dessin = dessinObjet(objet[0], fiche(objet[0])?.categorie ?? '')}
          <button
            class="case pleine"
            class:choisie={choisi === objet[0]}
            class:humain={fiche(objet[0])?.categorie === 'equipage'}
            aria-pressed={sortir ? choisi === objet[0] : undefined}
            disabled={sortir === null}
            title={nomObjet(objet[0])}
            aria-label="{nomObjet(objet[0])} · {quantiteCourte(objet[0], objet[1])}"
            onclick={() => sortir?.(objet[0])}
          >
            {#if photoObjet(objet[0])}
              <img src={photoObjet(objet[0])} alt="" />
            {:else}
              <Icone trace={dessin.trace} couleur={dessin.couleur} taille={26} />
            {/if}
            <small>{etiquette?.(objet[0]) ?? quantiteCourte(objet[0], objet[1])}</small>
          </button>
        {:else if surplus > 0 && i === CASES - 1}
          <span class="case plus" title={contenu.slice(CASES - 1).map(([o]) => nomObjet(o)).join(', ')}>+{surplus + 1}</span>
        {:else}
          <span class="case vide" title={aide ? `${t.libre} · ${aide}` : t.libre}></span>
        {/if}
      </li>
    {/each}
  </ul>
  {#if titre}<p class="poids mono">{poids(charge)} / {poids(capacite)}</p>{/if}
</div>

<style>
  .zone {
    width: max-content;
    max-width: 100%;
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .tete {
    display: flex;
    align-items: center;
    gap: 8px;
    font: 11px var(--mono);
    color: #9db6d8;
  }
  .lab {
    font: 700 11px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
  }
  .fil {
    flex: 1;
    height: 5px;
    background: rgba(120, 190, 255, 0.14);
  }
  .fil span {
    display: block;
    height: 100%;
    transition: width 0.6s;
  }
  .mono {
    font: 11px var(--mono);
    color: #c9dbef;
  }
  .cases {
    display: grid;
    grid-template-columns: repeat(6, var(--vignette));
    gap: 5px;
  }
  .case {
    position: relative;
    display: grid;
    place-items: center;
    width: var(--vignette);
    height: var(--vignette);
    overflow: hidden;
    padding: 0;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: rgba(2, 6, 14, 0.7);
    color: #c9dbef;
  }
  .vide {
    border-style: dashed;
    background: rgba(120, 190, 255, 0.03);
  }
  .pleine {
    border-color: rgba(67, 209, 255, 0.5);
  }
  .pleine.choisie {
    border-color: #43d1ff;
    box-shadow: 0 0 12px rgba(67, 209, 255, 0.45);
  }
  button.pleine:not(:disabled) {
    cursor: pointer;
  }
  button.pleine:not(:disabled):hover {
    border-color: #43d1ff;
    box-shadow: inset 0 0 0 1px #43d1ff;
  }
  .pleine:disabled {
    opacity: 1;
  }
  .pleine img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  small {
    position: absolute;
    right: 1px;
    bottom: 1px;
    padding: 0 3px;
    background: rgba(2, 6, 14, 0.85);
    font: 10px var(--mono);
    color: #7fe8ff;
  }
  .plus {
    font: 12px var(--mono);
  }
  .poids {
    color: #7fe8ff;
  }
  /* L'équipage : liseré vert, comme dans la maquette Véhicule (D609). */
  .case.humain {
    border-left: 3px solid #5fe0a0;
  }
  .case.humain img {
    object-position: 50% 20%;
  }
</style>
