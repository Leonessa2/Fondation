<script lang="ts">
  // La Métropole en jeu libre, sur la maquette v4 (D577, D586) : la ville ne montre que ses trois
  // quartiers ; chaque quartier a sa page, avec ses enseignes en vitrines illustrées. Les paniers en
  // cours se voient sur les cartes et dans le visiophone. Pendant la prise en main, la rue d'avant
  // reste (Metropole.svelte) : l'IA y fait clignoter l'enseigne où elle envoie le joueur.
  import { jeu } from '../../lib/base.svelte';
  import { cheminCompagnie, cheminVille } from '../../lib/ecrans';
  import { IMAGES_ENSEIGNES, QUARTIERS, type Enseigne } from '../../lib/enseignes';
  import { nombre, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { IMAGES } from '../../lib/images';
  import Lien from '../../lib/Lien.svelte';
  import { comptePanier, enseignesAvecPanier } from '../../lib/ventes.svelte';
  import { nomVille, sousVille, trajet } from '../../lib/villes';
  import textes from '../../textes/fr.json';
  import type { Ville } from '../../types/Ville';
  import type { VueBase } from '../../types/VueBase';

  let {
    vue,
    ville,
    quartier,
    toutes,
    ouvertes,
    conseil,
    delai,
  }: {
    vue: VueBase;
    ville: Ville;
    /** null : la page de la ville. */
    quartier: string | null;
    toutes: Enseigne[];
    ouvertes: Enseigne[];
    conseil: (quartier: string) => string | null;
    /** Le temps d'un cargo depuis cette ville (s). */
    delai: number;
  } = $props();

  const t = textes.jeu.metropole;
  const tq = t.v4;
  const compagnies: Record<string, { nom: string; metier: string; slogan: string }> = textes.jeu.compagnies;
  const noms: Record<string, { nom: string; devise: string }> = t.quartiers;
  const planetes: Record<string, string> = textes.jeu.planetes;
  const planete = $derived(planetes[jeu.planete] ?? jeu.planete);
  const de = $derived(/^[aeiouyâéèêîôû]/i.test(planete) ? 'd’' : 'de ');

  const ici = $derived(QUARTIERS.find((q) => q.id === quartier) ?? null);
  const dans = (id: string) => toutes.filter((e) => e.quartier === id);
  /** Les paniers en cours d'un quartier. */
  function paniersDe(id: string): string[] {
    return enseignesAvecPanier().filter((e) => toutes.some((x) => x.id === e && x.quartier === id));
  }
  function nEnseignes(n: number): string {
    return n === 1 ? tq.enseigne_1 : remplir(tq.enseignes_n, { n });
  }
  function nPaniers(n: number): string {
    return n === 1 ? tq.panier_1 : remplir(tq.paniers_n, { n });
  }
  function etiquettePanier(id: string): string | null {
    const compte = comptePanier(vue, jeu.catalogue!, id, ville.id);
    if (compte.lignes.length === 0) return null;
    return remplir(tq.panier, { n: compte.lignes.length, tx: nombre(compte.total) });
  }
</script>

<!-- Dans un quartier, le visiophone n’est pas posé sur la page : pas de place à lui garder (D629). -->
<div class="ville" style:--q={ici?.couleur ?? '#43d1ff'} style:--droite={ici ? '28px' : null}>
  <img class="decor" src={ici?.image ?? IMAGES.metropole} alt="" />
  <div class="voile" class:fort={ici !== null}></div>

  {#if ici === null}
    <header class="tete">
      <div class="titres">
        <p class="surtitre">
          {remplir(t.surtitre_planete, { de, planete })}{sousVille(ville.id) ? ` · ${sousVille(ville.id)}` : ''}
        </p>
        <h1>{nomVille(ville.id)}</h1>
      </div>
      <dl class="chiffres">
        <div><dt>{tq.enseignes}</dt><dd>{toutes.length}</dd></div>
        <div><dt>{tq.livraison}</dt><dd>{trajet(delai)}</dd></div>
        <div><dt>{tq.taxe}</dt><dd>{jeu.catalogue!.metropole.regles.taxe_pct} <small>%</small></dd></div>
      </dl>
    </header>

    <div class="cartes trois">
      {#each QUARTIERS as q (q.id)}
        {@const boutiques = dans(q.id)}
        {@const aide = conseil(q.id)}
        {@const encours = paniersDe(q.id).length}
        {#if boutiques.length > 0}
          <div class="tenue" style:--q={q.couleur}>
            <Lien vers={cheminCompagnie(q.id, ville.id)} classe="quartier">
              <span class="image">{#if q.image}<img src={q.image} alt="" />{/if}</span>
              <span class="etiquettes">
                {#if aide}<span class="pastille"><span class="point"></span>{aide}</span>{/if}
                {#if encours > 0}<span class="pastille panier">{nPaniers(encours)}</span>{/if}
              </span>
              <span class="bas">
                <span class="nombre">{nEnseignes(boutiques.length)}</span>
                <span class="nom">{noms[q.id]?.nom}</span>
                <span class="devise">{noms[q.id]?.devise}</span>
                <span class="entrer">{tq.entrer_quartier} <Icone trace={SIGNES.droite} taille={12} /></span>
              </span>
            </Lien>
          </div>
        {/if}
      {/each}
    </div>
    <p class="note">{t.note}</p>
  {:else}
    <nav class="quartiers-fil" aria-label={tq.quartiers}>
      <Lien vers={cheminVille(ville.id)} classe="vers-ville">
        <Icone trace={SIGNES.gauche} taille={12} />
        {nomVille(ville.id)}
      </Lien>
      {#each QUARTIERS as q (q.id)}
        {@const encours = paniersDe(q.id).length}
        {#if dans(q.id).length > 0}
          <span class="onglet" class:actif={q.id === ici.id} style:--q={q.couleur}>
            <Lien vers={cheminCompagnie(q.id, ville.id)} classe="vers-quartier">
              <span class="carre"></span>
              {noms[q.id]?.nom}
              {#if encours > 0}<span class="compte">· {encours}</span>{/if}
            </Lien>
          </span>
        {/if}
      {/each}
    </nav>

    <header class="tete quartier-tete">
      <div class="titres">
        <h1><span class="carre"></span>{noms[ici.id]?.nom}</h1>
        <p class="devise-q">{noms[ici.id]?.devise}</p>
      </div>
      <dl class="chiffres">
        <div><dt>{tq.enseignes}</dt><dd>{dans(ici.id).length}</dd></div>
        {#if conseil(ici.id)}<div class="ici"><dt>{tq.ici}</dt><dd>{conseil(ici.id)}</dd></div>{/if}
      </dl>
    </header>

    {@const vitrines = dans(ici.id)}
    <div class="cartes" style:--n={Math.min(4, Math.max(2, vitrines.length))}>
      {#each vitrines as e (e.id)}
        {@const ouverte = ouvertes.includes(e)}
        {@const image = IMAGES_ENSEIGNES[e.id]}
        {@const panier = etiquettePanier(e.id)}
        <div class="tenue" style:--vif={e.vif}>
          {#snippet contenu()}
            <span class="bandeau">
              <span class="sigle">{e.sigle.charAt(0)}</span>
              <span class="nom-e">{compagnies[e.id]?.nom ?? e.id}</span>
            </span>
            <span class="image">
              {#if image}<img src={image} alt="" />{/if}
              {#if e.id === ville.acheteur}<span class="marque">{tq.ton_acheteur}</span>
              {:else if panier}<span class="marque panier">{panier}</span>{/if}
            </span>
            <span class="bas">
              <span class="metier">{compagnies[e.id]?.metier}</span>
              <span class="slogan">« {compagnies[e.id]?.slogan} »</span>
              {#if ouverte}
                <span class="entrer">{tq.entrer} <Icone trace={SIGNES.droite} taille={12} /></span>
              {:else}
                <span class="entrer ferme"><Icone trace={SIGNES.cadenas} taille={12} /> {t.ferme}</span>
              {/if}
            </span>
          {/snippet}
          {#if ouverte}
            <Lien vers={cheminCompagnie(e.id, ville.id)} classe="vitrine">{@render contenu()}</Lien>
          {:else}
            <div class="vitrine fermee">{@render contenu()}</div>
          {/if}
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .ville {
    position: relative;
    isolation: isolate;
    min-height: 100%;
    display: flex;
    flex-direction: column;
    gap: 18px;
    /* La colonne des vues passe sur le décor ; le visiophone est posé à droite (D561). */
    --haut: 22px;
    --droite: calc(var(--place-visio, 286px) + 20px);
    --gauche: 80px;
    padding: var(--haut) var(--droite) 22px var(--gauche);
    color: #e8f3ff;
  }
  .decor,
  .voile {
    position: absolute;
    inset: 0;
    z-index: -1;
    width: 100%;
    height: 100%;
  }
  .decor {
    object-fit: cover;
    object-position: center top;
  }
  .voile {
    background:
      linear-gradient(90deg, rgba(2, 6, 14, 0.75), rgba(2, 6, 14, 0.2) 55%, rgba(2, 6, 14, 0.35)),
      linear-gradient(0deg, rgba(2, 6, 14, 0.95), rgba(2, 6, 14, 0.4) 50%, rgba(2, 6, 14, 0.2));
  }
  .voile.fort {
    background:
      linear-gradient(90deg, rgba(2, 6, 14, 0.88), rgba(2, 6, 14, 0.55) 60%, rgba(2, 6, 14, 0.7)),
      linear-gradient(0deg, rgba(2, 6, 14, 0.96), rgba(2, 6, 14, 0.6));
  }

  /* --- En-tête : le titre à gauche, les chiffres à droite --------------------------------- */
  .tete {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    justify-content: space-between;
    gap: 16px 32px;
    min-height: 220px;
  }
  .quartier-tete {
    min-height: 0;
    padding-top: 26px;
  }
  .surtitre {
    margin: 0 0 10px;
    font: 600 11px var(--titre);
    letter-spacing: 3px;
    color: #c9dbef;
    text-transform: uppercase;
  }
  h1 {
    display: flex;
    align-items: center;
    gap: 16px;
    margin: 0;
    font-size: clamp(38px, 5.4vw, 86px);
    line-height: 1;
    letter-spacing: clamp(4px, 0.7vw, 10px);
    color: #f4f8ff;
    text-shadow: 0 2px 18px rgba(0, 0, 0, 0.6);
  }
  .quartier-tete h1 {
    font-size: clamp(28px, 3vw, 52px);
  }
  .carre {
    flex: none;
    width: 0.24em;
    height: 0.24em;
    background: var(--q);
  }
  .devise-q {
    margin: 8px 0 0;
    font-size: 15px;
    color: #c9dbef;
  }
  .chiffres {
    display: flex;
    margin: 0;
  }
  .chiffres div {
    padding: 0 18px;
    border-left: 1px solid rgba(120, 190, 255, 0.25);
  }
  .chiffres dt {
    font: 600 10px var(--titre);
    letter-spacing: 2px;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  .chiffres dd {
    margin: 6px 0 0;
    font: 26px var(--mono);
    color: #f4f8ff;
  }
  .chiffres dd small {
    font-size: 13px;
  }
  .chiffres .ici dd {
    font: 15px var(--corps);
  }

  /* --- Fil des quartiers ------------------------------------------------------------------ */
  /* D628 : le fil des quartiers reste en haut quand la page défile, comme la barre des bâtiments
     (D623) : on repart vers la ville ou un autre quartier sans remonter. */
  .quartiers-fil {
    position: sticky;
    top: 0;
    z-index: 6;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 6px;
    /* Sur toute la largeur de la page, bord à bord, malgré les marges de la ville. */
    margin: calc(-1 * var(--haut)) calc(-1 * var(--droite)) 0 calc(-1 * var(--gauche));
    padding: 8px var(--droite) 0 var(--gauche);
    border-bottom: 1px solid rgba(120, 190, 255, 0.14);
    background: rgba(2, 6, 14, 0.97);
  }
  .quartiers-fil::after {
    content: '';
    position: absolute;
    top: 100%;
    right: 0;
    left: 0;
    height: 40px;
    background: linear-gradient(rgba(2, 6, 14, 0.85), transparent);
    pointer-events: none;
  }
  .quartiers-fil :global(.vers-ville) {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 10px 14px 10px 0;
    color: #c9dbef;
    font: 700 11px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
  }
  .onglet :global(.vers-quartier) {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    padding: 10px 16px;
    color: #9fc4ea;
    font-size: 15px;
    border-bottom: 2px solid transparent;
  }
  .onglet .carre {
    width: 8px;
    height: 8px;
  }
  .onglet.actif :global(.vers-quartier) {
    color: #f4f8ff;
    font-weight: 600;
    border-bottom-color: #f4f8ff;
  }
  .compte {
    color: #5fe0a0;
    font: 12px var(--mono);
  }

  /* --- Cartes ----------------------------------------------------------------------------- */
  .cartes {
    flex: 1;
    display: grid;
    grid-template-columns: repeat(var(--n, 3), minmax(0, 1fr));
    gap: 18px;
    min-height: 420px;
  }
  .cartes.trois {
    --n: 3;
  }
  .tenue {
    display: flex;
    /* Les noms se règlent sur la largeur de leur carte, pas sur celle de l'écran. */
    container-type: inline-size;
  }
  .tenue :global(.quartier),
  .tenue :global(.vitrine) {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-width: 0;
    background: rgba(6, 12, 24, 0.92);
    border: 1px solid color-mix(in srgb, var(--q) 40%, rgba(120, 190, 255, 0.18));
    color: #e8f3ff;
    text-decoration: none;
    transition: border-color 0.15s ease;
  }
  .tenue :global(.quartier) {
    position: relative;
    border-top: 3px solid var(--q);
  }
  .tenue :global(.vitrine) {
    border-color: color-mix(in srgb, var(--vif) 55%, transparent);
  }
  .tenue :global(.quartier:hover),
  .tenue :global(.vitrine:not(.fermee):hover) {
    border-color: var(--q);
  }
  .tenue :global(.vitrine:not(.fermee):hover) {
    border-color: var(--vif);
  }
  .image {
    position: relative;
    flex: 1;
    min-height: 180px;
    overflow: hidden;
    background: #050a14;
  }
  .image img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  :global(.quartier) .image::after,
  :global(.vitrine) .image::after {
    content: '';
    position: absolute;
    inset: 0;
    background: linear-gradient(0deg, rgba(6, 12, 24, 0.95), transparent 45%);
  }
  .etiquettes {
    position: absolute;
    z-index: 1;
    top: 16px;
    left: 16px;
    right: 16px;
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .pastille {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    padding: 6px 10px;
    background: rgba(2, 6, 14, 0.85);
    border: 1px solid rgba(255, 255, 255, 0.16);
    font-size: 13px;
  }
  .pastille.panier,
  .marque.panier {
    border-color: rgba(95, 224, 160, 0.5);
    color: #5fe0a0;
  }
  .point {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--q);
  }
  .bas {
    position: relative;
    z-index: 1;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 0 22px 20px;
    margin-top: -64px;
  }
  .nombre {
    font: 13px var(--mono);
    color: var(--q);
  }
  .nom {
    font: 700 clamp(18px, 6.5cqi, 30px) var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
    color: #f4f8ff;
  }
  .devise {
    padding-bottom: 14px;
    border-bottom: 1px solid rgba(120, 190, 255, 0.16);
    font-size: 15px;
    color: #c9dbef;
  }
  .entrer {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    margin-top: 4px;
    font: 700 12px var(--titre);
    letter-spacing: 2.5px;
    text-transform: uppercase;
    color: var(--q);
  }
  :global(.vitrine) .entrer {
    color: var(--vif);
  }
  .entrer.ferme {
    color: #7d95b8;
    letter-spacing: 1px;
    text-transform: none;
    font: 13px var(--corps);
  }
  .note {
    margin: 0;
    font-size: 13px;
    color: #8fb0d3;
  }

  /* --- Vitrines d'enseigne ---------------------------------------------------------------- */
  .bandeau {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 14px 18px;
    background: var(--vif);
    color: #0b0b0b;
  }
  .sigle {
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    background: #0b0b0b;
    color: var(--vif);
    font: 700 18px var(--titre);
  }
  .nom-e {
    min-width: 0;
    font: 700 clamp(14px, 7.5cqi, 26px) var(--titre);
    line-height: 1.15;
    letter-spacing: 1px;
    text-transform: uppercase;
    overflow-wrap: break-word;
  }
  .marque {
    position: absolute;
    z-index: 1;
    top: 14px;
    right: 14px;
    padding: 5px 10px;
    background: rgba(2, 6, 14, 0.85);
    border: 1px solid color-mix(in srgb, var(--vif) 70%, transparent);
    font-size: 13px;
    color: var(--vif);
  }
  :global(.vitrine) .bas {
    margin-top: -40px;
  }
  .metier {
    font-size: 16px;
    font-weight: 600;
    color: #f4f8ff;
  }
  .slogan {
    font-size: 14px;
    line-height: 1.5;
    color: color-mix(in srgb, var(--vif) 55%, #c9dbef);
  }
  .tenue :global(.vitrine.fermee) {
    opacity: 0.6;
  }

  /* --- Écrans moyens et téléphone --------------------------------------------------------- */
  @media (max-width: 1280px) {
    .cartes:not(.trois) {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }
  :global(.etroit) .ville {
    --haut: 14px;
    --droite: 12px;
    --gauche: 12px;
    padding: var(--haut) var(--droite) 20px var(--gauche);
  }
  :global(.etroit) .tete {
    min-height: 0;
  }
  :global(.etroit) .cartes {
    grid-template-columns: 1fr;
    min-height: 0;
  }
  :global(.etroit) .image {
    min-height: 150px;
  }
  :global(.etroit) .chiffres div {
    padding: 0 14px;
  }
  :global(.etroit) .chiffres div:first-child {
    padding-left: 0;
    border-left: 0;
  }
</style>
