<script lang="ts">
  // Le contenu de l'Entrepôt en jeu libre (maquette v4, planche « Entrepôt · Contenu », D577) : des filtres
  // par famille, puis les objets en cartes (D626 : plus visuel qu'un tableau), triés par catégorie (D971 : plus de valeur en TX ; une teinte discrète par catégorie). Un clic
  // sur une carte ouvre sa fiche dans le visiophone. On ne vend rien d'ici (D626) : on passe commande à la
  // Métropole, ou on charge une flotte au Quai pour aller vendre.
  import { jeu, nomObjet, quantiteCourte, unites } from '../../lib/base.svelte';
  import Icone from '../../lib/Icone.svelte';
  import { dessinObjet } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import { basculer, estSelection } from '../../lib/interface.svelte';
  import { teinteCategorie } from '../../lib/couleurs-categories';
  import { examinable, montre, repertorie, TUTO } from '../../lib/visio.svelte';
  import { poids, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.ventes;
  const tf = textes.jeu.flotte;
  const categories: Record<string, string> = textes.jeu.categories;
  const filtres: Record<string, string> = textes.jeu.inventaire.filtres;
  const catalogue = jeu.catalogue!;
  /** Les familles toujours proposées en filtre, dans cet ordre (maquette) ; les autres s'ajoutent si présentes. */
  const FAMILLES = ['ressource', 'roche', 'piece', 'combustible', 'robot'];

  /** D971 : l'ordre des catégories du jeu, pour ranger les cartes par groupe. */
  const ORDRE = Object.keys(categories);
  const rangCategorie = (c: string) => (ORDRE.indexOf(c) + ORDRE.length + 1) % (ORDRE.length + 1);

  // D870 : pendant la prise en main, les mêmes cartes, mais seulement ce que l'IA a répertorié (D529) ; le
  // reste est en cartes brouillées, et seul ce qui se pose s'examine.
  const etape = $derived(vue.etat.tutoriel);
  const debut = $derived(etape < TUTO.LIBRE);
  const INCONNUS = Array.from({ length: 11 }, (_, rang) => rang);
  function choisir(objet: string) {
    if (examinable(etape, objet)) basculer({ genre: 'objet', objet });
  }

  const objets = $derived(
    catalogue.objets.objet
      .filter((f) => f.id !== 'hexatag' && repertorie(etape, f.id))
      .map((f) => {
        const quantite = unites(f.id, vue.etat.entrepot[f.id] ?? 0);
        return { fiche: f, quantite };
      })
      // Un reste de moins d'une unité ne se voit pas (D538).
      .filter((o) => o.quantite >= 1 - 1e-9)
      .sort(
        (a, b) =>
          rangCategorie(a.fiche.categorie) - rangCategorie(b.fiche.categorie) ||
          nomObjet(a.fiche.id).localeCompare(nomObjet(b.fiche.id), 'fr'),
      ),
  );
  const familles = $derived([
    ...FAMILLES,
    ...[...new Set(objets.map((o) => o.fiche.categorie))].filter((c) => !FAMILLES.includes(c)),
  ]);
  // D976 : la Cuve, les liquides de l'Entrepôt (un par ligne), avec sa contenance et ses lignes.
  const niveauEntrepot = $derived(vue.etat.batiments.entrepot?.niveau ?? 0);
  const regleEntrepot = catalogue.production.entrepot;
  const cuveMax = $derived((regleEntrepot.cuve_kg * (niveauEntrepot === 0 ? 1 / regleEntrepot.croissance : regleEntrepot.croissance ** (niveauEntrepot - 1))));
  const lignesMax = $derived(Math.min(regleEntrepot.cuve_lignes_max, regleEntrepot.cuve_lignes + Math.floor(niveauEntrepot / Math.max(1, regleEntrepot.cuve_palier))));
  const cuve = $derived(objets.filter((o) => o.fiche.liquide));
  const cuveKg = $derived(cuve.reduce((s, o) => s + (vue.etat.entrepot[o.fiche.id] ?? 0) * o.fiche.poids_kg, 0));
  let filtre = $state<string | null>(null);
  const liste = $derived(filtre === null ? objets : objets.filter((o) => o.fiche.categorie === filtre));
  // D1196 (Jonathan, 18/12) : deux catégories, l'Entrepôt (les objets physiques) et la Cuve (les liquides).
  const solides = $derived(liste.filter((o) => !o.fiche.liquide));
  const liquides = $derived(liste.filter((o) => o.fiche.liquide));
  const tc = textes.jeu.chargement;
  /** D1197 (Jonathan, 18/12 : « Entrepôt et Cuve doivent être dissociés ») : deux onglets. */
  let onglet = $state<'entrepot' | 'cuve'>('entrepot');
</script>

{#snippet cartes(groupe: typeof objets)}
  {#each groupe as o (o.fiche.id)}
    {@const photo = photoObjet(o.fiche.id)}
    {@const dessin = dessinObjet(o.fiche.id, o.fiche.categorie)}
    <li>
      <button
        class="objet"
        style:--groupe={teinteCategorie(o.fiche.categorie)}
        class:ouvert={estSelection({ genre: 'objet', objet: o.fiche.id })}
        class:fige={!examinable(etape, o.fiche.id)}
        class:encadre={o.fiche.id === 'robx_0' && montre('robots')}
        title={categories[o.fiche.categorie] ?? o.fiche.categorie}
        onclick={() => choisir(o.fiche.id)}
      >
        <span class="image" style:--teinte={dessin.couleur ?? '#e0803a'}>
          {#if photo}<img src={photo} alt="" loading="lazy" />{:else}<Icone trace={dessin.trace} couleur={dessin.couleur} taille={26} />{/if}
          <!-- D965 : combien, sur l'illustration, comme dans les stockages des véhicules. -->
          <span class="combien mono">{quantiteCourte(o.fiche.id, o.quantite)}</span>
        </span>
        <span class="nom">{nomObjet(o.fiche.id)}</span>
      </button>
    </li>
  {/each}
{/snippet}

<section class="contenu" aria-label={textes.jeu.inventaire.titre}>
  <div class="tete">
    {#if !debut}
      <div class="onglets" role="group" aria-label={textes.jeu.inventaire.titre}>
        <button aria-pressed={onglet === 'entrepot'} onclick={() => (onglet = 'entrepot')}>{tc.entrepot} · {solides.length}</button>
        <button aria-pressed={onglet === 'cuve'} onclick={() => (onglet = 'cuve')}>{tc.cuve} · {liquides.length}</button>
      </div>
    {/if}
    {#if debut || onglet === 'entrepot'}
    <div class="filtres" role="group" aria-label={textes.jeu.inventaire.titre}>
      <button aria-pressed={filtre === null} onclick={() => (filtre = null)}>{t.tout} · {objets.length}</button>
      {#each familles as famille (famille)}
        <button aria-pressed={filtre === famille} onclick={() => (filtre = filtre === famille ? null : famille)}>
          <span class="pastille" style:background={teinteCategorie(famille)}></span>
          {filtres[famille] ?? categories[famille] ?? famille} · {objets.filter((o) => o.fiche.categorie === famille).length}
        </button>
      {/each}
    </div>
    {/if}
  </div>

  {#if debut}
    <ul class="objets">
      {@render cartes(liste)}
      {#each INCONNUS as rang (rang)}
        <li>
          <span class="objet inconnu" style:--rang={rang}>
            <span class="image"></span>
            <span class="nom">{textes.jeu.tutoriel.entrepot.inconnu}</span>
          </span>
        </li>
      {/each}
    </ul>
  {:else if onglet === 'entrepot'}
    <ul class="objets">
      {@render cartes(solides)}
      {#if solides.length === 0}<li class="vide">{textes.jeu.inventaire.vide ?? ''}</li>{/if}
    </ul>
  {:else}
    <div class="cuve" aria-label={tf.cuve}>
      <span class="mono">{remplir(tf.cuve_detail, { kg: poids(cuveKg), max: poids(cuveMax), lignes: cuve.length, lignes_max: lignesMax })}</span>
      <span class="jauge"><span style:width="{cuveMax > 0 ? Math.min(100, (cuveKg / cuveMax) * 100) : 0}%"></span></span>
      {#if cuve.length === 0}<small>{tf.cuve_vide}</small>{/if}
    </div>
    {#if liquides.length > 0}
      <ul class="objets">
        {@render cartes(liquides)}
      </ul>
    {/if}
  {/if}
  {#if debut}<p class="note">{textes.jeu.tutoriel.entrepot.note}</p>{/if}
</section>

<style>
  .contenu {
    display: flex;
    flex-direction: column;
    background: rgba(4, 10, 22, 0.74);
    border: 1px solid rgba(120, 190, 255, 0.16);
    backdrop-filter: blur(10px);
  }
  .tete {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 8px 12px;
    padding: 10px 12px;
    border-bottom: 1px solid rgba(120, 190, 255, 0.16);
  }
  .filtres {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .filtres button {
    height: 32px;
    padding: 0 12px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: transparent;
    color: #8fb0d3;
    font: 500 13px var(--corps);
    cursor: pointer;
  }
  .filtres button[aria-pressed='true'] {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.12);
    color: #e8f3ff;
  }
  .pastille {
    display: inline-block;
    width: 7px;
    height: 7px;
    margin-right: 5px;
    border-radius: 50%;
    vertical-align: 1px;
    opacity: 0.85;
  }
  /* Les objets en cartes, toutes de la même taille (D626). */
  .objets {
    display: grid;
    grid-template-columns: repeat(auto-fill, var(--item-largeur));
    gap: 8px;
    padding: 12px;
  }
  .objet {
    display: flex;
    flex-direction: column;
    gap: 4px;
    width: var(--item-largeur);
    /* V5 (9) : la vignette s'allonge si le nom prend deux lignes. */
    min-height: var(--item-hauteur);
    padding: 6px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    /* D971 : le groupe de l'objet, en liseré discret en haut de la carte. */
    border-top: 2px solid color-mix(in srgb, var(--groupe, #8a96a6) 70%, transparent);
    background: rgba(255, 255, 255, 0.03);
    color: #c9dbef;
    text-align: left;
    cursor: pointer;
  }
  .objet:hover,
  .objet.ouvert {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.1);
  }
  .image {
    display: grid;
    place-items: center;
    flex: none;
    height: var(--item-photo);
    overflow: hidden;
    background: radial-gradient(circle, color-mix(in srgb, var(--teinte) 18%, transparent), rgba(2, 6, 14, 0.8) 70%);
    position: relative;
  }
  .combien {
    position: absolute;
    right: 4px;
    bottom: 4px;
    padding: 2px 6px;
    border: 1px solid rgba(120, 190, 255, 0.35);
    background: rgba(2, 6, 14, 0.85);
    font-weight: 700;
    line-height: 1.2;
  }
  .image img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .nom {
    /* V5 (9) : le nom en entier, sur deux lignes au plus. */
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow: hidden;
    font-size: 13px;
    line-height: 1.2;
    color: #e8f3ff;
  }
  .mono {
    font: 12px var(--mono);
    color: #e8f3ff;
  }
  .objet.fige {
    cursor: default;
  }
  .objet.inconnu {
    cursor: default;
    border-style: dashed;
    background: rgba(2, 6, 14, 0.5);
  }
  .objet.inconnu .nom {
    color: #9db6d8;
  }
  .inconnu .image {
    position: relative;
  }
  .note {
    margin: 0;
    padding: 0 12px 12px;
    font-size: 13px;
    color: #8fb0d3;
  }
  /* Pas encore répertorié : une image de bruit, qui saute par moments (D539). */
  .inconnu .image::before,
  .inconnu .image::after {
    content: '';
    position: absolute;
    inset: 0;
    background: url('../../images/bruit.svg') 0 0 / 160px;
    animation:
      bruit 0.7s steps(1, end) infinite,
      saut 4.3s steps(1, end) infinite;
    animation-delay: calc(var(--rang) * -0.13s), calc(var(--rang) * -0.9s);
  }
  /* La même image, décalée et teintée : une tranche qui se décroche pendant un saut. */
  .inconnu .image::after {
    opacity: 0;
    filter: sepia(1) hue-rotate(140deg) saturate(3) brightness(1.8);
    animation-name: bruit, tranche;
  }
  @keyframes bruit {
    14% {
      background-position: 37px 91px;
    }
    28% {
      background-position: 112px 23px;
    }
    42% {
      background-position: 71px 140px;
    }
    57% {
      background-position: 9px 58px;
    }
    71% {
      background-position: 133px 104px;
    }
    85% {
      background-position: 54px 12px;
    }
  }
  @keyframes saut {
    88% {
      transform: translateX(-5px) skewX(-8deg);
      filter: brightness(1.7);
    }
    91% {
      transform: translateX(6px);
      filter: brightness(0.6);
    }
    94%,
    100% {
      transform: none;
      filter: none;
    }
  }
  @keyframes tranche {
    88% {
      opacity: 0.9;
      clip-path: inset(18% 0 62% 0);
      transform: translateX(12px);
    }
    91% {
      opacity: 0.9;
      clip-path: inset(58% 0 20% 0);
      transform: translateX(-14px);
    }
    94%,
    100% {
      opacity: 0;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .inconnu .image::before,
    .inconnu .image::after {
      animation: none;
    }
  }
  .vide {
    grid-column: 1 / -1;
    padding: 12px;
    color: #8fb0d3;
  }
  .cuve {
    display: grid;
    grid-template-columns: auto auto minmax(80px, 1fr);
    gap: 6px 12px;
    align-items: center;
    margin-bottom: 12px;
    padding: 8px 12px;
    border: 1px solid rgba(120, 190, 255, 0.18);
    background: rgba(4, 10, 22, 0.5);
  }

  .cuve .jauge {
    height: 5px;
    background: rgba(120, 190, 255, 0.15);
  }
  .cuve .jauge span {
    display: block;
    height: 100%;
    background: #43d1ff;
  }
  .cuve small {
    grid-column: 1 / -1;
    color: #8fa6c8;
  }
  /* D1197 : l'Entrepôt et la Cuve, dissociés en deux onglets. */
  .onglets {
    display: flex;
    gap: 4px;
  }
  .onglets button {
    height: 34px;
    padding: 0 16px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: transparent;
    color: #8fb0d3;
    font: 700 12px var(--titre);
    letter-spacing: 0.14em;
    text-transform: uppercase;
    cursor: pointer;
  }
  .onglets button[aria-pressed='true'] {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.12);
    color: #e8f3ff;
  }
</style>
