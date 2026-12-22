<script lang="ts">
  // La vue Composant sur PC (maquette « Base · vue Composant ») : bannière du bâtiment ouvert,
  // sélecteur de bâtiments par famille, contenu, puis l'inventaire en bas.
  import { jeu } from '../../lib/base.svelte';
  import { alertes, parFamille, portraits, TEINTES } from '../../lib/batiments';
  import { cheminBatiment } from '../../lib/ecrans';
  import { remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { BATIMENTS } from '../../lib/icones';
  import { BANNIERES, IMAGES } from '../../lib/images';
  import { aller } from '../../lib/etat.svelte';
  import Lien from '../../lib/Lien.svelte';
  import { batimentCache, batimentVise, pret, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { VueBase } from '../../types/VueBase';
  import BaseVivante from './BaseVivante.svelte';
  import { baseVivante } from '../../lib/reglages.svelte';
  import { nouveaux } from '../../lib/rapports.svelte';
  import Batiment from './Batiment.svelte';
  import BatimentAbsent from './BatimentAbsent.svelte';
  import Inventaire from './Inventaire.svelte';
  import Carnet from './Carnet.svelte';
  import Horde from './Horde.svelte';
  import { ui } from '../../lib/interface.svelte';
  import Resume from './Resume.svelte';

  let { vue, batiment }: { vue: VueBase; batiment: IdBatiment | null } = $props();

  const t = textes.jeu.composant;
  const planetes: Record<string, string> = textes.jeu.planetes;

  // Prise en main (D529) : pages allégées, et le bâtiment que l'IA montre clignote. Même présentation
  // qu'en jeu libre (D869) : seul le contenu de la page change, pas sa mise en page.
  const debut = $derived(vue.etat.tutoriel < TUTO.LIBRE);
  const etape = $derived(vue.etat.tutoriel);
  const vise = $derived(pret() ? batimentVise(etape) : null);
  // Un bâtiment n'apparaît qu'au message où l'IA l'annonce (D531).
  const cache = $derived(debut ? batimentCache(etape) : null);
  const liste = $derived(portraits(vue, jeu.catalogue!).filter((p) => p.id !== cache));
  const groupes = $derived(parFamille(liste));
  // D877 : tant que la base compte peu de bâtiments (prise en main, début de partie), chaque case a la
  // place d'écrire son nom, même sur un petit écran : l'Aide de camp peut dire « ouvre le Chantier ».
  const peu = $derived(liste.length <= 10);
  const ouvert = $derived(batiment === null ? null : (liste.find((p) => p.id === batiment) ?? null));
  const aFaire = $derived(alertes(vue));
  const nCombats = $derived(nouveaux(vue).length);
  const image = $derived(ouvert === null ? IMAGES.base : BANNIERES[ouvert.id]);
  // La page d'un bâtiment est aérée et prend toute la largeur (D558) ; celle de l'avant-poste aussi (D567).
  // Touches [ et ] : le bâtiment voisin (maquette v3, D560).
  const ordre = $derived(groupes.flatMap((g) => g.batiments.map((b) => b.id)));
  function voisin(evenement: KeyboardEvent) {
    if (ouvert === null || (evenement.key !== '[' && evenement.key !== ']')) return;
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

<section class="detail aeree">
  {#if image}
    <!-- Le bâtiment fait le décor de toute la page, jusque sous la colonne des vues (D558). -->
    <img class="decor" src={image} alt="" />
    {#if ouvert === null && baseVivante.active && !baseVivante.lente}<BaseVivante {vue} />{/if}
    <div class="voile" class:base={ouvert === null}></div>
  {/if}
  <div class="defile">
    <!-- D565 : la place du visiophone, seulement sur sa hauteur ; plus bas, la page prend toute la largeur. -->
    <div class="place-visio" aria-hidden="true"></div>
    {@render barreNoms()}
    <!-- D563–D565 : en haut des pages bâtiment, une barre sur UNE ligne : le symbole au-dessus du nom de
         chaque bâtiment (raccourci s'il manque de place), un trait entre les familles. Rien ne se déplie. -->
    {#snippet barreNoms()}
    <!-- D621 : sur un petit écran, les symboles seuls, dans des cases toutes de la même largeur. -->
    <div class="barre-cadre" class:peu>
    <nav class="barre-noms" aria-label={t.batiments}>
      {#each groupes as groupe (groupe.famille)}
        <div class="fam-noms" role="group" aria-label={groupe.nom} title={groupe.nom} style:--n={groupe.batiments.length}>
          {#each groupe.batiments as p (p.id)}
            <Lien vers={cheminBatiment(p.id)} classe={`nom${p.id === batiment ? ' ici' : p.statut === 'danger' ? ' danger' : ''}${p.id === vise && p.id !== batiment ? ' clignote' : ''}`}>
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

    <div class="contenu">
      {#if ouvert}
        <Batiment {vue} portrait={ouvert} {debut} />
      {:else}
        <!-- D1432 : un bâtiment que la base n'a pas : on dit pourquoi c'est le résumé qui s'ouvre. -->
        {#if batiment !== null}<BatimentAbsent {batiment} />{/if}
        <header class="tete-base">
          <p class="sur">{remplir(t.base_sur, { planete: planetes[jeu.planete] ?? jeu.planete })}</p>
          <h2>{jeu.nom}</h2>
          <p class="etat-base" style:color={teinte.texte}>
            <span class="pastille" style:background={aFaire.length > 0 ? teinte.point : nCombats > 0 ? '#43d1ff' : '#5fe0a0'}></span>
            {aFaire.length === 0
              ? nCombats === 0
                ? t.rien_a_signaler
                : nCombats === 1
                  ? t.un_combat
                  : remplir(t.n_combats, { n: nCombats })
              : aFaire.length === 1
                ? t.une_alerte
                : remplir(t.alertes, { n: aFaire.length })}
          </p>
        </header>
        <!-- D1432 : visiophone replié, le carnet de colonie (D1361) est dans la page : un nouveau joueur voit ses buts. -->
        <Horde {vue} />
        <Resume {vue}>{#if ui.colonneRepliee && vue.etat.tutoriel >= TUTO.LIBRE}<Carnet {vue} />{/if}</Resume>
      {/if}
    </div>
  </div>

  {#if debut ? (batiment === 'foreuse' && etape >= TUTO.POSER_ROBOTS) || batiment === 'chantier' || (batiment === 'perimetre' && etape >= TUTO.POSER_TOURELLES) || batiment === 'raffinerie' : batiment !== null && batiment !== 'entrepot'}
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
    font: 700 clamp(26px, 3.1vw, 48px) / 1.08 var(--titre);
    letter-spacing: 0.08em;
    text-wrap: balance;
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
  /* D1503 : la base se voit en grand à droite ; la page écrit à gauche, sur le sombre. */
  .voile.base {
    background:
      linear-gradient(90deg, rgba(2, 6, 14, 0.9) 0%, rgba(2, 6, 14, 0.62) 34%, transparent 62%),
      linear-gradient(180deg, #02060e 0, #02060e 56px, rgba(2, 6, 14, 0.62) 57px, transparent 20%, transparent 36%, rgba(2, 6, 14, 0.86) 62%, #02060e 68%);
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
    /* À droite, la place de l'onglet du visiophone replié. */
    padding: 8px var(--place-visio, 6px) 6px 64px;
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
  /* Le visiophone est posé sur la page (D561) : le contenu lui laisse sa place, le décor passe dessous. */
  .place-visio {
    float: right;
    width: var(--place-visio, 286px);
    /* D1521 : replié (hauteur 0), le visiophone ne garde plus de place : la barre du haut s’arrêtait 28 px avant le bord. */
    height: min(var(--haut-visio, 0px) * 2, var(--haut-visio, 0px) + 8px);
    /* D879 : un peu d'air entre le visiophone et ce qui le longe (« Flottes possibles » du Spatioport
       touchait son ombre). */
    margin-left: 14px;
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
    /* La bannière d'un bâtiment passe sous le visiophone : pas de défilement de côté pour autant. */
    overflow-x: hidden;
    overscroll-behavior: contain;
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
    /* D1432 : la page ouverte garde son nom, les autres leur symbole (nom au survol). */
    .barre-cadre:not(.peu) .fam-noms :global(.nom.ici) {
      flex: 0 0 auto;
      padding-inline: 6px;
    }
    .barre-cadre:not(.peu) .fam-noms :global(.nom:not(.ici) .nom-texte) {
      position: absolute;
      width: 1px;
      height: 1px;
      overflow: hidden;
      clip-path: inset(50%);
      white-space: nowrap;
    }
    .peu .symbole {
      height: 16px;
    }
    .peu .fam-noms :global(.nom) {
      padding: 2px 0 4px;
    }
  }
  /* D1360 (Preda : « toujours vérifier en 1024 × 768 ») : en 1024 de large, les noms restent, un peu plus serrés ;
     l'Aide de camp peut dire « ouvre l'Entrepôt ». */
  @container (max-width: 699.98px) {
    .peu .nom-texte {
      font-size: 10.5px;
      letter-spacing: -0.035em;
    }
    .peu .fam-noms {
      gap: 0;
      padding: 0 1px;
    }
  }
  /* Vraiment trop étroit : les symboles seuls, même avec peu de bâtiments. */
  @container (max-width: 519.98px) {
    .peu .nom-texte {
      position: absolute;
      width: 1px;
      height: 1px;
      overflow: hidden;
      clip-path: inset(50%);
      white-space: nowrap;
    }
  }
</style>
