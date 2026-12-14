<script lang="ts">
  // Le contenu de l'Entrepôt en jeu libre (maquette v4, planche « Entrepôt · Contenu », D577) : des filtres
  // par famille, puis les objets en cartes (D626 : plus visuel qu'un tableau), triés par valeur. Un clic
  // sur une carte ouvre sa fiche dans le visiophone. On ne vend rien d'ici (D626) : on passe commande à la
  // Métropole, ou on charge une flotte au Quai pour aller vendre.
  import { jeu, nomObjet, quantiteCourte, unites } from '../../lib/base.svelte';
  import { nombre, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { dessinObjet } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import { basculer, estSelection } from '../../lib/interface.svelte';
  import { valeur } from '../../lib/ventes.svelte';
  import { examinable, montre, repertorie, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.ventes;
  const categories: Record<string, string> = textes.jeu.categories;
  const filtres: Record<string, string> = textes.jeu.inventaire.filtres;
  const compagnies: Record<string, { nom: string }> = textes.jeu.compagnies;
  const catalogue = jeu.catalogue!;
  /** Les familles toujours proposées en filtre, dans cet ordre (maquette) ; les autres s'ajoutent si présentes. */
  const FAMILLES = ['ressource', 'roche', 'piece', 'combustible', 'robot'];

  /** L'acheteur de la Métropole favorite : il donne la valeur indiquée (D539). */
  const acheteur = $derived(
    catalogue.metropole.ville.find((v) => v.id === vue.etat.metropole)?.acheteur ?? catalogue.metropole.ville[0].acheteur,
  );
  const nomAcheteur = $derived(compagnies[acheteur]?.nom ?? acheteur);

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
        return { fiche: f, quantite, valeur: valeur(vue, catalogue, f.id, acheteur, quantite) };
      })
      // Un reste de moins d'une unité ne se voit pas (D538).
      .filter((o) => o.quantite >= 1 - 1e-9)
      .sort((a, b) => (b.valeur ?? -1) - (a.valeur ?? -1) || a.fiche.id.localeCompare(b.fiche.id)),
  );
  const familles = $derived([
    ...FAMILLES,
    ...[...new Set(objets.map((o) => o.fiche.categorie))].filter((c) => !FAMILLES.includes(c)),
  ]);
  let filtre = $state<string | null>(null);
  const liste = $derived(filtre === null ? objets : objets.filter((o) => o.fiche.categorie === filtre));
</script>

<section class="contenu" aria-label={textes.jeu.inventaire.titre}>
  <div class="tete">
    <div class="filtres" role="group" aria-label={textes.jeu.inventaire.titre}>
      <button aria-pressed={filtre === null} onclick={() => (filtre = null)}>{t.tout} · {objets.length}</button>
      {#each familles as famille (famille)}
        <button aria-pressed={filtre === famille} onclick={() => (filtre = filtre === famille ? null : famille)}>
          {filtres[famille] ?? categories[famille] ?? famille} · {objets.filter((o) => o.fiche.categorie === famille).length}
        </button>
      {/each}
    </div>
    <span class="chez">{remplir(t.valeur_chez, { compagnie: nomAcheteur })}</span>
  </div>

  <ul class="objets">
    {#each liste as o (o.fiche.id)}
      {@const photo = photoObjet(o.fiche.id)}
      {@const dessin = dessinObjet(o.fiche.id, o.fiche.categorie)}
      <li>
        <button
          class="objet"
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
          <span class="bas">
            <span class="mono valeur">{o.valeur === undefined ? '—' : `${nombre(o.valeur)} TX`}</span>
          </span>
        </button>
      </li>
    {:else}
      {#if !debut}<li class="vide">{textes.jeu.inventaire.vide ?? ''}</li>{/if}
    {/each}
    {#if debut}
      {#each INCONNUS as rang (rang)}
        <li>
          <span class="objet inconnu" style:--rang={rang}>
            <span class="image"></span>
            <span class="nom">{textes.jeu.tutoriel.entrepot.inconnu}</span>
          </span>
        </li>
      {/each}
    {/if}
  </ul>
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
  .chez {
    font-size: 12px;
    color: #8fb0d3;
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
  .bas {
    display: flex;
    justify-content: space-between;
    gap: 6px;
  }
  .mono {
    font: 12px var(--mono);
    color: #e8f3ff;
  }
  .valeur {
    color: #9fdcff;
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
</style>
