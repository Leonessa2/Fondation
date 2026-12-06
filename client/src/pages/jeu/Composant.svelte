<script lang="ts">
  // La vue Composant sur PC (maquette « Base · vue Composant ») : bannière du bâtiment ouvert,
  // sélecteur de bâtiments par famille, contenu, puis l'inventaire en bas.
  import { jeu } from '../../lib/base.svelte';
  import { alertes, couleurEtat, nomFamille, parFamille, portraits, TEINTES } from '../../lib/batiments';
  import { CHEMIN_RESUME, cheminBatiment } from '../../lib/ecrans';
  import { nombre, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { BATIMENTS, SIGNES } from '../../lib/icones';
  import { BANNIERES, IMAGES } from '../../lib/images';
  import { aller } from '../../lib/etat.svelte';
  import Lien from '../../lib/Lien.svelte';
  import { batimentCache, batimentVise, pret, statutDebut, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { VueBase } from '../../types/VueBase';
  import Centrale from './Centrale.svelte';
  import ActionDebut from './ActionDebut.svelte';
  import Batiment from './Batiment.svelte';
  import Debut from './Debut.svelte';
  import Inventaire from './Inventaire.svelte';
  import PageBatiment from './PageBatiment.svelte';
  import Resume from './Resume.svelte';
  import Travaux from './Travaux.svelte';

  let { vue, batiment }: { vue: VueBase; batiment: IdBatiment | null } = $props();

  const t = textes.jeu.composant;
  const planetes: Record<string, string> = textes.jeu.planetes;

  // Prise en main (D529) : pages allégées, et le bâtiment que l'IA montre clignote.
  const debut = $derived(vue.etat.tutoriel < TUTO.LIBRE);
  const etape = $derived(vue.etat.tutoriel);
  const vise = $derived(pret() ? batimentVise(etape) : null);
  // Un bâtiment n'apparaît qu'au message où l'IA l'annonce (D531).
  const cache = $derived(debut ? batimentCache(etape) : null);
  const liste = $derived(portraits(vue, jeu.catalogue!).filter((p) => p.id !== cache));
  const groupes = $derived(parFamille(liste));
  const ouvert = $derived(batiment === null ? null : (liste.find((p) => p.id === batiment) ?? null));
  const eteint = $derived(debut && ouvert !== null ? statutDebut(etape, ouvert.id) : null);
  const aFaire = $derived(alertes(vue));
  const image = $derived(ouvert === null ? IMAGES.base : BANNIERES[ouvert.id]);
  const etatBase = $derived(vue.bilan.etat_base_pct);
  // En jeu libre, la page d'un bâtiment est aérée et prend toute la largeur (D558).
  // D567 : la page de l'avant-poste prend la même mise en page que celles des bâtiments.
  const aeree = $derived(!debut);
  // Touches [ et ] : le bâtiment voisin (maquette v3, D560).
  const ordre = $derived(groupes.flatMap((g) => g.batiments.map((b) => b.id)));
  function voisin(evenement: KeyboardEvent) {
    if (!aeree || ouvert === null || (evenement.key !== '[' && evenement.key !== ']')) return;
    const cible = evenement.target as HTMLElement | null;
    if (cible && (cible.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(cible.tagName))) return;
    const i = ordre.indexOf(ouvert.id);
    const n = ordre.length;
    aller(cheminBatiment(ordre[(i + (evenement.key === ']' ? 1 : n - 1)) % n]));
    evenement.preventDefault();
  }
  const teinte = $derived(
    ouvert !== null
      ? TEINTES[ouvert.statut]
      : TEINTES[aFaire.some((a) => a.grave) ? 'danger' : aFaire.length > 0 ? 'attention' : 'ok'],
  );
</script>

<svelte:window onkeydown={voisin} />

<section class="detail" class:aeree>
  {#if aeree && image}
    <!-- Le bâtiment fait le décor de toute la page, jusque sous la colonne des vues (D558). -->
    <img class="decor" src={image} alt="" />
    <div class="voile"></div>
  {/if}
  <div class="defile">
    {#if aeree}
      <!-- D565 : la place du visiophone, seulement sur sa hauteur ; plus bas, la page prend toute la largeur. -->
      <div class="place-visio" aria-hidden="true"></div>
    {/if}
    {#if aeree}{@render barreNoms()}{/if}
    {#if !aeree}
    <div class="hero" class:sans-image={image === undefined}>
      {#if image}
        <img src={image} alt="" />
      {:else if ouvert}
        <span class="grand-picto">
          <Icone trace={BATIMENTS[ouvert.id].trace} couleur={BATIMENTS[ouvert.id].couleur} taille={150} />
        </span>
      {/if}
      <div class="ombre"></div>

      <div class="haut">
        {#if ouvert && !debut}
          <Lien vers={CHEMIN_RESUME} classe="jeton">
            <Icone trace={SIGNES.gauche} taille={14} />
            {t.type_base}
          </Lien>
        {/if}
      </div>

      <div class="milieu">
        <div class="identite">
          {#if ouvert}
            <p class="famille">{nomFamille(ouvert.famille)}</p>
            <!-- L'en-tête (D548) : famille, puis l'icône et le nom avec son niveau, puis une seule phrase d'état. -->
            <h2 class:long={ouvert.nom.length > 18}>
              <span class="picto-titre"><Icone trace={BATIMENTS[ouvert.id].trace} couleur={BATIMENTS[ouvert.id].couleur} taille={30} /></span>
              <span class="nom-bat">{ouvert.nom} <span class="niv">{remplir(t.niv, { n: ouvert.niveau })}</span></span>
            </h2>
            <p class="statut" style:color={eteint ? (eteint.ok ? '#5fe0a0' : TEINTES.attention.texte) : teinte.texte}>
              <span class="point" style:background={eteint ? (eteint.ok ? '#5fe0a0' : TEINTES.attention.point) : teinte.point}></span>
              {eteint?.texte ?? ouvert.texte}
            </p>
          {:else}
            <p class="famille">{remplir(t.base_sur, { planete: planetes[jeu.planete] ?? jeu.planete })}</p>
            <h2>{jeu.nom}</h2>
            <p class="statut" style:color={teinte.texte}>
              <span class="point" style:background={teinte.point}></span>
              {aFaire.length === 0
                ? t.rien_a_signaler
                : aFaire.length === 1
                  ? t.une_alerte
                  : remplir(t.alertes, { n: aFaire.length })}
            </p>
          {/if}
        </div>

        <div class="chiffre">
          {#if debut}
            <!-- Pas de chiffres tant que la base n'est pas remise en route. -->
          {:else if ouvert}
            <p>
              <span class="valeur">{ouvert.chiffre}</span>
              <span class="unite">{ouvert.unite}</span>
            </p>
            <p class="pied">{ouvert.pied}</p>
          {:else}
            <p>
              <span class="valeur" style:color={couleurEtat(etatBase)}>{nombre(etatBase)}</span>
              <span class="unite">%</span>
            </p>
            <p class="pied">{t.etat_base}</p>
          {/if}
        </div>

        <!-- En bas à droite de la bannière : « Retaper », ou pendant la prise en main le bouton de remise en route. -->
        {#if ouvert && debut && !(etape === TUTO.RETAPER && ouvert.id === 'foreuse')}
          <ActionDebut {vue} batiment={ouvert.id} />
        {:else if ouvert}
          <Travaux fiche={ouvert.fiche} vise={etape === TUTO.RETAPER && pret() && ouvert.id === batimentVise(etape)} />
        {/if}
      </div>
    </div>
    {@render familles()}
    {/if}

    <!-- D563–D565 : en haut des pages bâtiment, une barre sur UNE ligne : le symbole au-dessus du nom de
         chaque bâtiment (raccourci s'il manque de place), un trait entre les familles. Rien ne se déplie. -->
    {#snippet barreNoms()}
    <!-- D621 : sur un petit écran, les symboles seuls, dans des cases toutes de la même largeur. -->
    <div class="barre-cadre">
    <nav class="barre-noms" aria-label={t.batiments}>
      {#each groupes as groupe (groupe.famille)}
        <div class="fam-noms" role="group" aria-label={groupe.nom} title={groupe.nom} style:--n={groupe.batiments.length}>
          {#each groupe.batiments as p (p.id)}
            <Lien vers={cheminBatiment(p.id)} classe={`nom${p.id === batiment ? ' ici' : ''}`}>
              <span class="symbole" title={p.nom}>
                <Icone trace={BATIMENTS[p.id].trace} couleur={BATIMENTS[p.id].couleur} taille={16} />
                {#if p.statut === 'attention' || p.statut === 'danger'}
                  <span class="nom-point" style:background={TEINTES[p.statut].point}></span>
                {/if}
              </span>
              <span class="nom-texte" title={p.nom}>{p.nom}</span>
            </Lien>
          {/each}
        </div>
      {/each}
    </nav>
    </div>
    {/snippet}

    {#snippet familles()}
    <nav class="familles" aria-label={t.batiments}>
      {#each groupes as groupe (groupe.famille)}
        <div class="groupe">
          <p>{groupe.nom}</p>
          <div class="tuiles">
            {#each groupe.batiments as p (p.id)}
              <Lien
                vers={cheminBatiment(p.id === batiment && !debut ? null : p.id)}
                classe={`tuile${p.id === batiment ? ' choisie' : ''}${p.id === vise && p.id !== batiment ? ' clignote' : ''}`}
              >
                {#if BANNIERES[p.id]}
                  <img class="photo" src={BANNIERES[p.id]} alt="" />
                  <span class="pastille">
                    <Icone trace={BATIMENTS[p.id].trace} couleur={BATIMENTS[p.id].couleur} taille={13} />
                  </span>
                {:else}
                  <Icone
                    trace={BATIMENTS[p.id].trace}
                    couleur={p.id === batiment ? '#fff' : BATIMENTS[p.id].couleur}
                    taille={24}
                  />
                {/if}
                {#if aeree}<span class="niveau">{p.niveau}</span>{/if}
                {#if p.statut === 'attention' || p.statut === 'danger'}
                  <span class="alerte" style:background={TEINTES[p.statut].point}></span>
                {/if}
                <span class="hors-ecran">{p.nom}</span>
              </Lien>
            {/each}
          </div>
        </div>
      {/each}
    </nav>
    {/snippet}

    <div class="contenu">
      {#if aeree && ouvert}
        <Batiment {vue} portrait={ouvert} />
      {:else if ouvert === null}
        {#if aeree}
          <header class="tete-base">
            <p class="sur">{remplir(t.base_sur, { planete: planetes[jeu.planete] ?? jeu.planete })}</p>
            <h2>{jeu.nom}</h2>
            <p class="etat-base" style:color={teinte.texte}>
              <span class="pastille" style:background={teinte.point}></span>
              {aFaire.length === 0
                ? t.rien_a_signaler
                : aFaire.length === 1
                  ? t.une_alerte
                  : remplir(t.alertes, { n: aFaire.length })}
            </p>
          </header>
        {/if}
        <Resume {vue} />
      {:else if debut}
        <Debut {vue} batiment={ouvert.id} />
      {:else if ouvert.id === 'centrale'}
        <Centrale {vue} />
      {:else}
        <!-- La page du bâtiment, en parties séparées et colorées (D550). -->
        <PageBatiment {vue} portrait={ouvert} />
      {/if}
    </div>
  </div>

  {#if debut ? (batiment === 'foreuse' && etape >= TUTO.POSER_ROBOTS) || batiment === 'chantier' || (batiment === 'perimetre' && etape >= TUTO.POSER_TOURELLES) || batiment === 'raffinerie' || (batiment === 'recycleur' && etape > TUTO.RELANCER_RECYCLEUR) : batiment !== null && batiment !== 'entrepot'}
    <Inventaire {vue} {batiment} />
  {/if}
</section>

<style>
  .tete-base {
    margin-bottom: 18px;
    line-height: 1.15;
  }
  .tete-base .sur {
    font: 700 12px var(--titre);
    letter-spacing: 0.14em;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  .tete-base h2 {
    margin: 2px 0 4px;
    font: 700 26px var(--titre);
    letter-spacing: 0.1em;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .etat-base {
    display: flex;
    align-items: center;
    gap: 7px;
    font-size: 13px;
  }
  .pastille {
    width: 7px;
    height: 7px;
    border-radius: 50%;
  }
  .detail {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    background: rgba(4, 10, 22, 0.78);
    backdrop-filter: blur(12px);
    border: 1px solid rgba(120, 190, 255, 0.16);
    border-bottom: 0;
  }
  /* --- Page aérée (D558) : pas de cadre, le décor derrière, toute la largeur ---------------- */
  .detail.aeree {
    position: relative;
    isolation: isolate;
    background: radial-gradient(ellipse at 75% 40%, #0b1d38, #040b18 70%);
    backdrop-filter: none;
    border: 0;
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
    left: auto;
    right: 0;
    width: 80%;
    object-fit: cover;
    object-position: 70% center;
    opacity: 0.5;
    filter: grayscale(1) contrast(1.1) brightness(0.8);
    mask-image: linear-gradient(90deg, transparent 0%, #000 50%);
  }
  .voile {
    background:
      linear-gradient(90deg, rgba(2, 6, 14, 0.94) 0%, rgba(2, 6, 14, 0.7) 38%, rgba(2, 6, 14, 0.42) 100%),
      linear-gradient(180deg, rgba(2, 6, 14, 0.75) 0%, transparent 22%, transparent 68%, rgba(2, 6, 14, 0.92) 100%);
  }
  /* --- Barre des noms (D563–D565) : une seule ligne, symbole au-dessus du nom -------------------- */
  /* D623 : la barre reste en haut quand la page défile, pour changer de bâtiment sans remonter ;
     un fond sombre derrière elle, et un dégradé noir sous elle pour que la page passe dessous. */
  .barre-cadre {
    position: sticky;
    top: 0;
    z-index: 6;
    container-type: inline-size;
    background: rgba(2, 6, 14, 0.97);
  }
  .barre-cadre::after {
    content: '';
    position: absolute;
    left: 0;
    right: 0;
    top: 100%;
    height: 40px;
    background: linear-gradient(180deg, rgba(2, 6, 14, 0.95), rgba(2, 6, 14, 0.6) 45%, rgba(2, 6, 14, 0));
    pointer-events: none;
  }
  .barre-noms {
    position: relative;
    z-index: 6;
    display: flex;
    flex-wrap: nowrap;
    align-items: flex-start;
    padding: 8px 6px 6px 64px;
    border-bottom: 1px solid rgba(120, 190, 255, 0.12);
  }
  /* Chaque famille rétrécit avec ses noms ; un trait la sépare de la suivante. */
  /* D566 : des cases de même largeur, qui peuvent toujours rétrécir (Radio ouverte, petit écran) sans se chevaucher. */
  .fam-noms {
    flex: var(--n) 1 0;
    min-width: 0;
    max-width: calc(var(--n) * 116px + 12px);
    display: flex;
    gap: 2px;
    padding: 0 clamp(3px, 0.3vw, 6px);
  }
  .fam-noms + .fam-noms {
    border-left: 1px solid rgba(120, 190, 255, 0.16);
  }
  .fam-noms :global(.nom) {
    flex: 1 1 0;
    min-width: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    padding: 0 clamp(1px, 0.2vw, 4px) 3px;
    border-bottom: 2px solid transparent;
    color: #9fc0e3;
  }
  .fam-noms :global(.nom:hover),
  .fam-noms :global(.nom:focus-visible) {
    color: #f4f8ff;
  }
  .fam-noms :global(.nom.ici) {
    color: #f4f8ff;
    font-weight: 600;
    border-bottom-color: #e8f3ff;
  }
  .symbole {
    position: relative;
    display: flex;
    height: 16px;
  }
  .nom-texte {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    /* Le texte rapetisse avec l'écran (13 px en 1920, 11 px en 1280) avant d'être coupé. */
    font-size: clamp(11px, 0.68vw, 13px);
    line-height: 16px;
  }
  .nom-point {
    position: absolute;
    right: -6px;
    top: -2px;
    width: 7px;
    height: 7px;
    border-radius: 50%;
  }
  .aeree .familles {
    position: static;
    gap: 6px 22px;
    padding: 14px 18px 10px 64px;
    background: none;
    border: 0;
  }
  .aeree .tuiles :global(.tuile) {
    width: 62px;
    height: 56px;
  }
  .niveau {
    position: absolute;
    right: 3px;
    bottom: 1px;
    z-index: 1;
    font: 700 11px var(--mono);
    color: #e8f3ff;
    text-shadow: 0 1px 3px #000;
  }
  /* Le visiophone est posé sur la page (D561) : le contenu lui laisse sa place, le décor passe dessous. */
  .place-visio {
    float: right;
    width: var(--place-visio, 286px);
    height: calc(var(--haut-visio, 0px) + 8px);
  }
  .aeree > :global(.inventaire) {
    padding-right: var(--place-visio, 286px);
  }
  /* Des blocs simples (pas de flex) : chaque partie qui commence sous le visiophone prend toute la largeur. */
  .aeree .contenu {
    display: block;
    padding: 18px 24px 28px 64px;
  }
  .defile {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    overscroll-behavior: contain;
  }
  .hors-ecran {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  /* --- Bannière ------------------------------------------------------------------------------ */
  .hero {
    position: relative;
    min-height: 300px;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    overflow: hidden;
  }
  @media (max-height: 860px) {
    .hero {
      min-height: 230px;
    }
  }
  @media (max-height: 700px) {
    .hero {
      min-height: 180px;
    }
  }
  .hero > img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .hero.sans-image {
    background: radial-gradient(ellipse at 80% 40%, rgba(67, 209, 255, 0.12), transparent 60%);
  }
  .grand-picto {
    position: absolute;
    right: 6%;
    top: 50%;
    transform: translateY(-50%);
    opacity: 0.45;
  }
  .ombre {
    position: absolute;
    inset: 0;
    background:
      linear-gradient(90deg, rgba(4, 10, 22, 0.95) 0%, rgba(4, 10, 22, 0.6) 45%, rgba(4, 10, 22, 0.15) 75%),
      linear-gradient(0deg, rgba(4, 10, 22, 0.95), transparent 60%);
  }
  .haut {
    position: relative;
    display: flex;
    justify-content: space-between;
    gap: 10px;
    min-height: 28px;
    padding: 12px 14px 0;
  }
  .haut :global(.jeton) {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    height: 28px;
    padding: 0 10px;
    background: rgba(0, 0, 0, 0.6);
    border: 1px solid rgba(120, 190, 255, 0.2);
    color: #e8f3ff;
    font: 700 11px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
    white-space: nowrap;
  }
  .haut :global(a.jeton:hover) {
    border-color: #43d1ff;
  }
  .milieu {
    position: relative;
    display: flex;
    align-items: flex-end;
    flex-wrap: wrap;
    gap: 14px 20px;
    padding: 14px 20px 12px;
  }
  .identite {
    flex: 1 1 320px;
    min-width: 0;
  }
  .famille {
    font: 600 11px var(--titre);
    letter-spacing: 3px;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  h2 {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-top: 4px;
    font-size: 34px;
    line-height: 1.05;
    letter-spacing: 5px;
  }
  h2.long {
    font-size: 26px;
    letter-spacing: 3px;
  }
  .picto-titre {
    flex: none;
    display: flex;
  }
  .nom-bat {
    min-width: 0;
  }
  .niv {
    white-space: nowrap;
  }
  .niv {
    font-size: 15px;
    letter-spacing: 2px;
    color: #43d1ff;
  }
  .statut {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 8px;
    font-size: 13px;
  }
  .point {
    flex: none;
    width: 8px;
    height: 8px;
    border-radius: 50%;
  }
  .chiffre {
    text-align: right;
  }
  .valeur {
    font: 34px/1 var(--mono);
    color: #e8f3ff;
  }
  .unite {
    font: 14px var(--mono);
    color: #8fb0d3;
  }
  .pied {
    margin-top: 4px;
    font: 600 11px var(--titre);
    letter-spacing: 2px;
    color: #8fb0d3;
    text-transform: uppercase;
  }

  /* --- Sélecteur de bâtiments ---------------------------------------------------------------- */
  .familles {
    position: sticky;
    top: 0;
    z-index: 3;
    display: flex;
    flex-wrap: wrap;
    gap: 6px 16px;
    padding: 8px 14px 10px;
    background: rgba(2, 6, 14, 0.94);
    border-top: 1px solid rgba(120, 190, 255, 0.12);
    border-bottom: 1px solid rgba(120, 190, 255, 0.12);
  }
  .groupe p {
    margin-bottom: 4px;
    font: 700 9px var(--titre);
    letter-spacing: 2.5px;
    color: #6f88ad;
    text-transform: uppercase;
  }
  .tuiles {
    display: flex;
    gap: 4px;
  }
  .tuiles :global(.tuile) {
    position: relative;
    display: grid;
    place-items: center;
    width: 56px;
    height: 48px;
    overflow: hidden;
    background: rgba(255, 255, 255, 0.03);
    border: 1px solid rgba(120, 190, 255, 0.12);
    transition:
      border-color 0.15s,
      background 0.15s;
  }
  .tuiles :global(.tuile:hover) {
    border-color: rgba(67, 209, 255, 0.6);
  }
  .tuiles :global(.tuile.choisie) {
    background: rgba(67, 209, 255, 0.2);
    border-color: #43d1ff;
    box-shadow:
      inset 0 0 0 1px #43d1ff,
      0 0 14px rgba(67, 209, 255, 0.25);
  }
  .photo {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    filter: saturate(0.9) brightness(0.8);
  }
  .tuiles :global(.tuile:hover .photo),
  .tuiles :global(.tuile.choisie .photo) {
    filter: none;
  }
  .pastille {
    position: absolute;
    left: 0;
    bottom: 0;
    display: grid;
    place-items: center;
    width: 19px;
    height: 19px;
    background: rgba(2, 6, 14, 0.85);
  }
  .alerte {
    z-index: 1;
    box-shadow: 0 0 0 2px rgba(2, 6, 14, 0.85);
    position: absolute;
    top: 3px;
    right: 3px;
    width: 6px;
    height: 6px;
    border-radius: 50%;
  }

  /* --- Contenu ------------------------------------------------------------------------------- */
  .contenu {
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding: 16px 18px 20px;
  }
  /* D621 : petit écran : plus de nom sous le symbole (il reste lu par les lecteurs d'écran et en
     info-bulle), et toutes les cases de la même largeur, d'un bout à l'autre de la barre. */
  @container (max-width: 1299.98px) {
    .fam-noms {
      flex: var(--n) 1 0;
      max-width: none;
    }
    .fam-noms :global(.nom) {
      padding: 4px 0 6px;
    }
    .symbole {
      height: 20px;
      align-items: center;
    }
    .nom-texte {
      position: absolute;
      width: 1px;
      height: 1px;
      overflow: hidden;
      clip-path: inset(50%);
      white-space: nowrap;
    }
  }
</style>
