<script lang="ts">
  // Le contenu de l'Entrepôt en jeu libre (maquette v4, planche « Entrepôt · Contenu », D577) : des filtres
  // par famille, puis les objets en cartes (D626 : plus visuel qu'un tableau), triés par catégorie (D971 : plus de valeur en TX ; une teinte discrète par catégorie). Un clic
  // sur une carte ouvre sa fiche dans le visiophone. On ne vend rien d'ici (D626) : on passe commande à la
  // Métropole, ou on charge une flotte au Quai pour aller vendre.
  import { tick } from 'svelte';
  import { aCharger } from '../../lib/a-charger.svelte';
  import { agir, jeu, lot, nomObjet, quantiteCourte, unites } from '../../lib/base.svelte';
  import { accepte, cuveMax } from '../../lib/batiments';
  import { cheminBatiment, cheminCompagnie } from '../../lib/ecrans';
  import { aller } from '../../lib/etat.svelte';
  import { estA, flottesFormees } from '../../lib/flottes';
  import { cocherTout, rachat } from '../../lib/ventes.svelte';
  import { villeOuverte, villesConnues } from '../../lib/villes';
  import MarqueBatiment from '../../lib/MarqueBatiment.svelte';
  import Icone from '../../lib/Icone.svelte';
  import { dessinObjet, SIGNES } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import { basculer, estSelection, selectionner, ui } from '../../lib/interface.svelte';
  import { teinteCategorie } from '../../lib/couleurs-categories';
  import { examinable, montre, repertorie, TUTO } from '../../lib/visio.svelte';
  import { poids, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import JaugeStockage from './circuit/JaugeStockage.svelte';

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
    if (choix !== null) {
      choix = choix.includes(objet) ? choix.filter((o) => o !== objet) : [...choix, objet];
      return;
    }
    if (examinable(etape, objet)) basculer({ genre: 'objet', objet });
  }

  // D1432 (B-ENT2) : le plus lourd d'abord (la surcharge se règle par là), et une recherche par le nom.
  let lourd = $state(false);
  let cherche = $state('');
  const poidsDe = (o: { fiche: { poids_kg: number }; quantite: number }) => o.quantite * o.fiche.poids_kg;
  const simple = (mot: string) => mot.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase().trim();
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
          (lourd ? poidsDe(b) - poidsDe(a) : 0) ||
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
  const maxCuve = $derived(cuveMax(catalogue, vue));
  const lignesMax = $derived(Math.min(regleEntrepot.cuve_lignes_max, regleEntrepot.cuve_lignes + Math.floor(niveauEntrepot / Math.max(1, regleEntrepot.cuve_palier))));
  const cuve = $derived(objets.filter((o) => o.fiche.liquide));
  const cuveKg = $derived(cuve.reduce((s, o) => s + (vue.etat.entrepot[o.fiche.id] ?? 0) * o.fiche.poids_kg, 0));
  let filtre = $state<string | null>(null);
  /** D1432 (B-ENT2) : en jeu libre, les familles présentes, les plus fournies d'abord ; les petites dans « Autres ». */
  const AUTRES = 'autres';
  const NB_FILTRES = 5;
  const presentes = $derived.by(() => {
    const n: Record<string, number> = {};
    for (const o of objets) if (!o.fiche.liquide) n[o.fiche.categorie] = (n[o.fiche.categorie] ?? 0) + 1;
    return Object.entries(n)
      .sort((a, b) => b[1] - a[1])
      .map(([famille, nb]) => ({ famille, nb }));
  });
  const grandes = $derived(presentes.length > NB_FILTRES + 1 ? presentes.slice(0, NB_FILTRES) : presentes);
  const petites = $derived(presentes.slice(grandes.length));
  function dansFiltre(famille: string): boolean {
    // Les filtres ne sont pas montrés dans la Cuve : ils n'y valent pas.
    if (filtre === null || filtre === famille || (!debut && onglet === 'cuve')) return true;
    return filtre === AUTRES && petites.some((p) => p.famille === famille);
  }
  const trouve = (o: { fiche: { id: string } }) => simple(cherche) === '' || simple(nomObjet(o.fiche.id)).includes(simple(cherche));
  const liste = $derived(objets.filter((o) => dansFiltre(o.fiche.categorie) && trouve(o)));

  // --- Plusieurs objets à la fois (D1432, B-ENT3) ------------------------------------------------
  /** Les objets cochés ; null : on ne choisit pas, un clic ouvre la fiche. */
  let choix = $state<string[] | null>(null);
  const pris = $derived(objets.filter((o) => choix?.includes(o.fiche.id)));
  const prisKg = $derived(pris.reduce((s, o) => s + poidsDe(o), 0));
  function selection() {
    choix = choix === null ? [] : null;
    if (choix !== null) selectionner(null);
  }
  /** La compagnie qui reprend le plus de ces objets, la Métropole favorite à égalité (D1770, D1785 : Sellr prend le minerai et les coulées, les
   *  autres enseignes reprennent le reste). On ne vend rien d'ici (D626) : le lot
   *  se prépare, et se valide chez lui. */
  const acheteur = $derived.by(() => {
    const favorite = villeOuverte(vue, null, null);
    const villes = [favorite, ...villesConnues(vue).filter((v) => v.id !== favorite.id)];
    let mieux: { ville: string; compagnie: string; objets: string[] } | null = null;
    const autres = [...new Set(catalogue.metropole.article.filter((a) => a.vente != null).map((a) => a.compagnie))].filter((c) => !catalogue.metropole.ville.some((v) => v.acheteur === c));
    const lieux = [...villes.map((v) => ({ ville: v.id, compagnie: v.acheteur })), ...autres.map((c) => ({ ville: favorite.id, compagnie: c }))];
    for (const l of lieux) {
      const repris = pris.map((o) => o.fiche.id).filter((o) => rachat(catalogue, o, l.compagnie) !== undefined);
      if (repris.length > (mieux?.objets.length ?? 0)) mieux = { ...l, objets: repris };
    }
    return mieux;
  });
  function vendre() {
    if (acheteur === null) return;
    const { compagnie, ville, objets: repris } = acheteur;
    const lot = catalogue.metropole.ville.some((v) => v.acheteur === compagnie);
    if (lot) cocherTout(compagnie, repris);
    aller(cheminCompagnie(compagnie, ville));
    // Une enseigne à catalogue reprend un objet à la fois : l'offre du premier s'ouvre.
    if (!lot) void tick().then(() => ([ui.acheteur, ui.offre] = [compagnie, repris[0]]));
  }
  const flottesIci = $derived(flottesFormees(vue).filter((f) => estA(f.flotte, vue.base)).length);
  function charger() {
    aCharger.objets = pris.map((o) => o.fiche.id);
    aller(cheminBatiment('quai'));
  }
  /** Le rebut : ce que le Recycleur broie, tant qu'il a de la place. */
  const recycleur = $derived(vue.batiments.find((b) => b.id === 'recycleur' && b.connecte)?.stockage ?? null);
  const placeRecycleur = $derived(recycleur ? Math.max(0, recycleur.capacite_kg - recycleur.poids_kg) : 0);
  const rebut = $derived(pris.filter((o) => accepte(catalogue, 'recycleur', o.fiche.id)));
  const refusRebut = $derived(recycleur === null ? t.rebut_sans : rebut.length === 0 ? t.rebut_rien : placeRecycleur < 1 ? t.rebut_plein : '');
  async function jeter() {
    const fait = await agir(
      lot(rebut.map((o) => ({ type: 'charger', batiment: 'recycleur', objet: o.fiche.id, quantite: o.quantite }))),
      t.rebut_fait,
    );
    if (fait) choix = null;
  }
  // D1196 (Preda, 18/12) : deux catégories, l'Entrepôt (les objets physiques) et la Cuve (les liquides).
  const solides = $derived(liste.filter((o) => !o.fiche.liquide));
  const liquides = $derived(liste.filter((o) => o.fiche.liquide));
  const tc = textes.jeu.chargement;
  /** D1197 (Preda, 18/12 : « Entrepôt et Cuve doivent être dissociés ») : deux onglets. */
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
        class:ouvert={choix === null ? estSelection({ genre: 'objet', objet: o.fiche.id }) : choix.includes(o.fiche.id)}
        aria-pressed={choix === null ? undefined : choix.includes(o.fiche.id)}
        class:fige={!examinable(etape, o.fiche.id)}
        class:encadre={o.fiche.id === 'robx_1' && montre('robots')}
        title={categories[o.fiche.categorie] ?? o.fiche.categorie}
        onclick={() => choisir(o.fiche.id)}
      >
        <span class="image" style:--teinte={dessin.couleur ?? '#e0803a'}>
          {#if photo}<img src={photo} alt="" loading="lazy" />{:else}<Icone trace={dessin.trace} couleur={dessin.couleur} taille={26} />{/if}
          <!-- D965 : combien, sur l'illustration, comme dans les stockages des véhicules. -->
          <span class="combien mono">{quantiteCourte(o.fiche.id, o.quantite)}</span>
          {#if !debut}<MarqueBatiment objet={o.fiche.id} coin />{/if}
          {#if choix !== null}<span class="coche" aria-hidden="true">{#if choix.includes(o.fiche.id)}<Icone trace={SIGNES.coche} taille={12} />{/if}</span>{/if}
        </span>
        <span class="nom">{nomObjet(o.fiche.id)}</span>
        {#if lourd && !o.fiche.vrac}<span class="mono lourd">{poids(poidsDe(o))}</span>{/if}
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
    {#if !debut}
      <div class="outils">
        <input type="search" placeholder={t.chercher_objet} aria-label={t.chercher_objet} bind:value={cherche} />
        <button aria-pressed={lourd} onclick={() => (lourd = !lourd)}>{t.plus_lourd}</button>
        <button aria-pressed={choix !== null} onclick={selection}>{choix === null ? t.selection : t.selection_fin}</button>
      </div>
    {/if}
    {#if !debut && onglet === 'entrepot'}
    <div class="filtres" role="group" aria-label={textes.jeu.inventaire.titre}>
      <button aria-pressed={filtre === null} onclick={() => (filtre = null)}>{t.tout} · {objets.length - cuve.length}</button>
      {#each grandes as g (g.famille)}
        <button aria-pressed={filtre === g.famille} onclick={() => (filtre = filtre === g.famille ? null : g.famille)}>
          <span class="pastille" style:background={teinteCategorie(g.famille)}></span>
          {categories[g.famille] ?? g.famille} · {g.nb}
        </button>
      {/each}
      {#if petites.length > 0}
        <button aria-pressed={filtre === AUTRES} onclick={() => (filtre = filtre === AUTRES ? null : AUTRES)}>{t.autres_familles} · {petites.reduce((s, p) => s + p.nb, 0)}</button>
      {/if}
    </div>
    {:else if debut}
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

  {#if choix !== null}
    <div class="lot">
      <span class="mono">{remplir(pris.length === 1 ? t.pris_un : t.pris, { n: pris.length, kg: poids(prisKg) })}</span>
      <button class="btn sm" disabled={acheteur === null} onclick={vendre}>
        {acheteur !== null && acheteur.objets.length < pris.length ? remplir(t.vendre_part, { n: acheteur.objets.length, total: pris.length }) : t.vendre_choix}
      </button>
      <button class="btn sm ghost" disabled={pris.length === 0 || flottesIci === 0} onclick={charger}>{t.charger_choix}</button>
      <button class="btn sm ghost" disabled={jeu.occupe || refusRebut !== ''} onclick={() => void jeter()}>{t.rebut}</button>
      <!-- Un bouton éteint dit sa raison. -->
      {#if pris.length > 0}
        {#if acheteur === null}<small>{t.vendre_personne}</small>{/if}
        {#if flottesIci === 0}<small>{t.charger_sans_flotte}</small>{/if}
        {#if refusRebut}<small>{refusRebut}</small>{/if}
      {:else}
        <small>{t.pris_aucun}</small>
      {/if}
    </div>
  {/if}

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
    <div class="cuve"><JaugeStockage nom={tc.entrepot} kg={vue.bilan.entrepot_kg} max={vue.bilan.entrepot_capacite_kg} /></div>
    <ul class="objets">
      {@render cartes(solides)}
      {#if solides.length === 0}<li class="vide">{objets.length > 0 ? t.rien_trouve : textes.jeu.inventaire.vide}</li>{/if}
    </ul>
  {:else}
    <div class="cuve" aria-label={tf.cuve}>
      <JaugeStockage nom={tf.cuve} kg={cuveKg} max={maxCuve} couleur="#43d1ff" />
      <span class="mono">{remplir(tf.cuve_lignes, { lignes: cuve.length, lignes_max: lignesMax })}</span>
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
  .outils {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .outils input {
    width: 170px;
    height: 34px;
    padding: 0 10px;
    border: 1px solid rgba(120, 190, 255, 0.25);
    background: rgba(2, 6, 14, 0.6);
    color: #e8f3ff;
    font: 13px var(--corps);
  }
  .outils button {
    height: 34px;
    padding: 0 12px;
    border: 1px solid rgba(120, 190, 255, 0.25);
    background: transparent;
    color: #c9dbef;
    font: 500 13px var(--corps);
    cursor: pointer;
  }
  .outils button[aria-pressed='true'] {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.12);
    color: #e8f3ff;
  }
  .lot {
    position: sticky;
    top: 0;
    z-index: 2;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 8px;
    padding: 10px 12px;
    border-bottom: 1px solid rgba(67, 209, 255, 0.35);
    background: rgba(6, 18, 34, 0.96);
  }
  .lot .mono {
    margin-right: 6px;
  }
  .lot small {
    font-size: 12px;
    color: #8fb0d3;
  }
  .coche {
    position: absolute;
    top: 4px;
    left: 4px;
    display: grid;
    place-items: center;
    width: 18px;
    height: 18px;
    border: 1px solid #43d1ff;
    background: rgba(2, 6, 14, 0.85);
    color: #43d1ff;
  }
  .mono.lourd {
    color: #8fb0d3;
  }
  :global(.fd.etroit) .outils {
    width: 100%;
  }
  :global(.fd.etroit) .outils input {
    flex: 1 1 100%;
    height: 44px;
    font-size: 16px;
  }
  :global(.fd.etroit) .outils button,
  :global(.fd.etroit) .filtres button,
  :global(.fd.etroit) .onglets button {
    height: 44px;
  }
  :global(.fd.etroit) .lot .btn {
    min-height: 44px;
  }
  .filtres {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  /* D1441 : au téléphone, une seule rangée qui se fait glisser. */
  :global(.fd.etroit) .filtres {
    flex-wrap: nowrap;
    max-width: 100%;
    overflow-x: auto;
    scrollbar-width: none;
  }
  :global(.fd.etroit) .filtres button {
    flex: none;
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
  /* D1441 : au téléphone, trois objets par rangée, sans hauteur vide. */
  :global(.fd.etroit) .objets {
    grid-template-columns: repeat(auto-fill, minmax(84px, 1fr));
    gap: 6px;
    padding: 8px;
  }
  :global(.fd.etroit) .objet {
    width: 100%;
    min-height: 0;
    height: 100%;
    padding: 4px;
  }
  :global(.fd.etroit) .objet .image {
    height: 56px;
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
    gap: 6px 12px;
    margin-bottom: 12px;
    padding: 8px 12px;
    border: 1px solid rgba(120, 190, 255, 0.18);
    background: rgba(4, 10, 22, 0.5);
  }
  .cuve small {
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
