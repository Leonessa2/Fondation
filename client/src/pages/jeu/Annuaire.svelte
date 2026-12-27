<script lang="ts">
  import { monnaie } from '../../lib/monnaie.svelte';
  // La Métropole en jeu libre, maquette V5 (D740, D741, D746 à D748) : plus de page de quartier, toutes les
  // enseignes sur une page, en cartes rangées par quartier ; chacune s'ouvre d'un clic. Le visiophone est posé
  // sur la page et liste les paniers, chacun avec son bouton « Commander » (Visio). Pendant la prise en main,
  // la rue d'avant reste (Metropole.svelte).
  import { agir, fiche, jeu, nomObjet } from '../../lib/base.svelte';
  import { attente, TUTO } from '../../lib/visio.svelte';
  import { cheminCompagnie, cheminVille } from '../../lib/ecrans';
  import { ecart } from '../../lib/carte';
  import { objetsManquants } from '../../lib/besoins';
  import MarqueBatiment from '../../lib/MarqueBatiment.svelte';
  import {
    allumee,
    compteARebours,
    ETEINTE,
    illustrationVitrine,
    ouvreDans,
    PICTOS,
    QUARTIERS,
    SIGNES_ENSEIGNES,
    varsMarque,
    vignetteEnseigne,
    venduEnMetropole,
    type Enseigne,
  } from '../../lib/enseignes';
  import { nombre, remplir, taux } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { IMAGES } from '../../lib/images';
  import { ui } from '../../lib/interface.svelte';
  import Lien from '../../lib/Lien.svelte';
  import { achatDuJour, cherche, comptePanier, enseignesAvecPanier } from '../../lib/ventes.svelte';
  import { nomVille, sousVille, villeProche, villesConnues } from '../../lib/villes';
  import textes from '../../textes/fr.json';
  import type { Ville } from '../../types/Ville';
  import type { VueBase } from '../../types/VueBase';

  let {
    vue,
    ville,
    toutes,
    ouvertes,
    cible = null,
    restreint = false,
    porteClose = null,
  }: {
    vue: VueBase;
    ville: Ville;
    toutes: Enseigne[];
    ouvertes: Enseigne[];
    /** D1435 : l'enseigne demandée par son adresse alors qu'elle est fermée. */
    porteClose?: Enseigne | null;
    /** Pendant la prise en main : l'enseigne où l'IA envoie le joueur clignote (D870). */
    cible?: string | null;
    /** D875 : pendant la prise en main, les enseignes fermées sont en « Accès restreint ». */
    restreint?: boolean;
  } = $props();


  const t = textes.jeu.metropole;
  const tq = t.v4;
  const tv = textes.jeu.ville_v5;
  const compagnies: Record<string, { nom: string }> = textes.jeu.compagnies;
  const noms: Record<string, { nom: string; devise: string }> = t.quartiers;
  const planetes: Record<string, string> = textes.jeu.planetes;
  const planete = $derived(planetes[jeu.planete] ?? jeu.planete);
  const de = $derived(/^[aeiouyâéèêîôû]/i.test(planete) ? 'd’' : 'de ');
  const regles = jeu.catalogue!.metropole.regles;

  // D864 : un menu rapide vers les autres Métropoles, à leur distance de la base (à vol d'oiseau) ; seulement
  // celles que le joueur connaît déjà (pendant le début de la prise en main, il n'en a qu'une).
  const autres = $derived(
    villesConnues(vue)
      .filter((v) => v.id !== ville.id)
      .map((v) => {
        const p = jeu.catalogue!.carte.villes[v.id];
        const [dx, dy] = p ? ecart(vue.base, p) : [0, 0];
        return { id: v.id, km: Math.hypot(dx, dy) * jeu.catalogue!.flottes.regles.km_par_u };
      }),
  );

  // D1191 (Preda, 18/12 : « on ajoutera plutôt un bouton favori dans chaque Métropole, et celui qu'enclenchera le
  // joueur définira le raccourci ») : la Métropole qui s'ouvre d'un clic sur MÉTRO se choisit ici (plus au survol).
  const favorite = $derived(vue.etat.metropole === ville.id);
  const debutTuto = $derived(vue.etat.tutoriel < TUTO.LIBRE);
  const visePort = $derived(attente() === 'villes');

  /** L'heure réelle de l'appareil, relue à chaque battement du jeu : les horaires du Tiki Bar (D742). */
  const heure = $derived((void vue.maintenant, new Date()));

  const paniersOuverts = $derived(
    enseignesAvecPanier().map((id) => ({ id, compte: comptePanier(vue, jeu.catalogue!, id, ville.id) })),
  );
  const totalPaniers = $derived(paniersOuverts.reduce((s, p) => s + p.compte.total, 0));

  // --- D1432 (Y2) : « Où trouver… », qui vend quoi dans la rue -----------------------------------
  const categories: Record<string, string> = textes.jeu.categories;
  const simple = (s: string) => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase();
  let recherche = $state('');
  const MONTRES = 12;
  const trouves = $derived.by(() => {
    const mots = simple(recherche).split(/\s+/).filter((m) => m.length > 0);
    if (mots.join('').length < 2) return null;
    return jeu.catalogue!.metropole.article
      .filter((a) => a.achat != null && ouvertes.some((e) => e.id === a.compagnie) && venduEnMetropole(a.objet, a.compagnie))
      .filter((a) => {
        const texte = simple(`${nomObjet(a.objet)} ${a.objet.replaceAll('_', ' ')} ${categories[fiche(a.objet)?.categorie ?? ''] ?? ''}`);
        return mots.every((m) => texte.includes(m) || (m.length > 3 && m.endsWith('s') && texte.includes(m.slice(0, -1))));
      })
      .slice(0, MONTRES);
  });

  /** D1790 : les enseignes qui vendent ce qui manque à la colonie en ce moment portent un point lumineux. */
  const attendues = $derived.by(() => {
    if (debutTuto) return new Set<string>();
    const manque = objetsManquants(vue, jeu.catalogue!);
    return new Set(jeu.catalogue!.metropole.article.filter((a) => a.achat != null && manque.has(a.objet)).map((a) => a.compagnie));
  });

  /** Les cargos d'achat en route, par enseigne : la carte dit « En route » (D748, 42). */
  function enRoute(id: string): number | null {
    const c = vue.etat.commandes.filter((x) => x.achat && x.compagnie === id).sort((a, b) => a.arrivee - b.arrivee)[0];
    return c ? Math.max(0, c.arrivee - vue.maintenant) : null;
  }
  /** « 1 min 30 », puis « 1 h 08 » : le temps d'un cargo. */
  function court(secondes: number): string {
    if (secondes < 3600) {
      const m = Math.floor(secondes / 60);
      const s = Math.floor(secondes % 60);
      return m === 0 ? `${s} s` : `${m} min ${String(s).padStart(2, '0')}`;
    }
    return compteARebours(secondes);
  }
</script>

<div class="ville">
  <img class="decor" src={IMAGES.metropole} alt="" />
  <div class="voile"></div>
  <!-- D747 (38) : le visiophone est posé sur la page ; la place qu'il occupe est gardée le long du bord droit. -->
  <div class="place-visio" aria-hidden="true"></div>

  <header class="tete">
    <p class="surtitre">
      {remplir(t.surtitre_planete, { de, planete })}{sousVille(ville.id) ? ` · ${sousVille(ville.id)}` : ''}
    </p>
    <h1>{nomVille(ville.id)}</h1>
    <!-- D1193 : ses enseignes, ou ses bâtiments (Composants), comme la Capitale. -->
    <nav class="onglets-page" aria-label={textes.jeu.batiments_etat.titre}>
      <span class="onglet choisi" aria-current="page">{textes.jeu.batiments_etat.onglet_enseignes}</span>
      <Lien vers={cheminCompagnie('composants', ville.id)} classe="onglet">{textes.jeu.batiments_etat.onglet_composants}</Lien>
    </nav>
    <div class="reglages">
    <button
      class="favori"
      class:actif={favorite}
      class:clignote={attente() === 'favori' && ville.id === villeProche().id && !favorite}
      aria-pressed={favorite}
      disabled={jeu.occupe || favorite || (debutTuto && ville.id !== villeProche().id)}
      onclick={() => void agir({ type: 'choisir_metropole', ville: ville.id })}
    >
      <Icone trace={SIGNES.coeur} taille={15} />
      {favorite ? tv.annuaire.favorite : tv.annuaire.rendre_favorite}
    </button>
    {#if autres.length > 0}
      <nav class="autres" aria-label={t.autres}>
        <span class="k">{t.autres}</span>
        {#each autres as a (a.id)}
          <Lien vers={cheminVille(a.id)} classe={`autre${visePort && a.id === villeProche().id ? ' clignote' : ''}`}>
            <b>{nomVille(a.id)}</b>
            <small>{remplir(t.autre_km, { km: nombre(a.km) })}</small>
            <Icone trace={SIGNES.droite} taille={14} />
          </Lien>
        {/each}
      </nav>
    {/if}
    </div>
    <!-- D1432 (Y3) : les paniers seulement s'il y en a, chacun menant à son enseigne. -->
    {#if paniersOuverts.length > 0}
      <nav class="autres paniers" aria-label={tv.annuaire.tes_paniers}>
        <span class="k">{tv.annuaire.tes_paniers}{#if paniersOuverts.length > 1}&nbsp;· {nombre(totalPaniers)}&nbsp;{monnaie.sigle}{/if}</span>
        {#each paniersOuverts as p (p.id)}
          <Lien vers={cheminCompagnie(p.id, ville.id)} classe="autre">
            <b>{compagnies[p.id]?.nom ?? p.id}</b>
            <small>{nombre(p.compte.total)}&nbsp;{monnaie.sigle}</small>
            <Icone trace={SIGNES.droite} taille={14} />
          </Lien>
        {/each}
      </nav>
    {/if}
    <!-- D1432 (Y1, M16) : les enseignes d'abord, sur PC aussi ; les chiffres de combat de la ville sont dans « Composants »,
         la taxe est sous les enseignes. -->
    <!-- D1193 : son Chantier et ses autres bâtiments sont sur sa sous-page Composants. -->
    {#if restreint}
      <p class="restreint">
        <Icone trace={SIGNES.cadenas} taille={16} couleur="#ffb547" />
        {tv.annuaire.restreint_note}
      </p>
    {/if}
  </header>

  {#if porteClose}
    {@const attente = ouvreDans(porteClose.id, heure)}
    <p class="porte-close" role="status">
      <Icone trace={SIGNES.cadenas} taille={16} couleur="#ffb547" />
      {remplir(attente > 0 ? tv.annuaire.porte_horaire : tv.annuaire.porte_close, {
        nom: compagnies[porteClose.id]?.nom ?? porteClose.id,
        temps: compteARebours(attente * 60),
      })}
    </p>
  {/if}

  <div class="annuaire">
    {#if !debutTuto}
      <div class="ou">
        <label>
          <span>{tv.annuaire.trouver}</span>
          <input type="search" bind:value={recherche} placeholder={tv.annuaire.trouver_aide} autocomplete="off" />
        </label>
        {#if trouves !== null}
          {#if trouves.length === 0}
            <p>{tv.annuaire.introuvable}</p>
          {:else}
            <ul>
              {#each trouves as a (`${a.compagnie}:${a.objet}`)}
                {@const photo = illustrationVitrine(a.objet)}
                <!-- La page de l'enseigne s'ouvre sur l'article (lib/ventes, `cherche`). -->
                <li onclickcapture={() => (cherche.objet = a.objet)}>
                  <Lien vers={cheminCompagnie(a.compagnie, ville.id)} classe="trouve">
                    <span class="photo">{#if photo}<img src={photo} alt="" loading="lazy" />{/if}</span>
                    <b>{nomObjet(a.objet)}</b>
                    <span><MarqueBatiment objet={a.objet} /> {remplir(tv.annuaire.chez, { nom: compagnies[a.compagnie]?.nom ?? a.compagnie })}</span>
                    <span class="cout">{taux(achatDuJour(vue, a, ville.id))}&nbsp;{fiche(a.objet)?.vrac ? `${monnaie.sigle}/kg` : monnaie.sigle}</span>
                    <Icone trace={SIGNES.droite} taille={14} />
                  </Lien>
                </li>
              {/each}
            </ul>
          {/if}
        {/if}
      </div>
    {/if}
    {#each QUARTIERS as q (q.id)}
      {@const ici = toutes.filter((e) => e.quartier === q.id)}
      {#if ici.length > 0}
        <section class="quartier" style:--q={q.couleur} aria-label={noms[q.id]?.nom}>
          <header>
            <span class="carre"></span>
            <h2>{noms[q.id]?.nom}</h2>
            <span class="nombre">{ici.length === 1 ? tq.enseigne_1 : remplir(tq.enseignes_n, { n: ici.length })}</span>
            <span class="devise">
              {noms[q.id]?.devise}
              <!-- La Gen I, dite une fois, sur la Zone industrielle (D746, 36). -->
              {#if q.id === 'industrie'}<b>{tv.annuaire.gen_i}</b>{tv.annuaire.gen_suite}{/if}
            </span>
          </header>
          <div class="liste">
            {#each ici as e (e.id)}
              {@const ouverte = ouvertes.includes(e)}
              {@const attente = ouvreDans(e.id, heure)}
              {@const n = paniersOuverts.find((p) => p.id === e.id)?.compte.lignes.length ?? 0}
              {@const route = n === 0 ? enRoute(e.id) : null}
              {@const ferme = !ouverte || attente > 0}
              {@const rond = e.id === 'avis' || e.id === 'astrocasse' || e.id === 'tiki_bar'}
              {@const eteinte = !debutTuto && !allumee(vue, e)}
              <div class="tenue" class:ferme class:rond class:eteinte data-ens={e.id} style={eteinte ? `${varsMarque(e.id)}; ${ETEINTE}` : varsMarque(e.id)}>
                {#snippet carte()}
                  <span class="image">
                    {#if vignetteEnseigne(e.id)}<img src={vignetteEnseigne(e.id)} alt="" loading="lazy" />{/if}
                    {#if ouverte && attente > 0}
                      <span class="pastille etat">
                        <Icone trace={PICTOS.horloge} taille={14} />
                        {remplir(tv.annuaire.ferme, { temps: compteARebours(attente * 60) })}
                      </span>
                    {:else if !ouverte && restreint}
                      <span class="pastille etat">
                        <Icone trace={SIGNES.cadenas} taille={14} />
                        {tv.annuaire.restreint}
                      </span>
                    {:else if n > 0}
                      <span class="pastille">{n === 1 ? tv.annuaire.panier_1 : remplir(tv.annuaire.panier_n, { n })}</span>
                    {:else if route !== null}
                      <span class="pastille route">{remplir(tv.annuaire.en_route, { temps: court(route) })}</span>
                    {/if}
                  </span>
                  <span class="pied">
                    <span class="signe"><Icone trace={SIGNES_ENSEIGNES[e.id] ?? ''} taille={22} />{#if attendues.has(e.id)}<i class="besoin" title={tv.annuaire.besoin}></i>{/if}</span>
                    <span class="qui">
                      <b class="marque">{compagnies[e.id]?.nom ?? e.id}</b>
                      <!-- D1788 : le bâtiment de la colonie qu'elle fournit, à sa couleur. -->
                      {#if e.batiment}<small>{textes.jeu.batiments[e.batiment].nom}</small>{/if}
                    </span>
                    <span class="fleche"><Icone trace={ferme ? SIGNES.cadenas : SIGNES.droite} taille={18} /></span>
                  </span>
                {/snippet}
                {#if !ferme}
                  <Lien vers={cheminCompagnie(e.id, ville.id)} classe={cible === e.id ? 'ens clignote' : 'ens'}>{@render carte()}</Lien>
                {:else}
                  <span class="ens" title={!ouverte && restreint ? tv.annuaire.restreint : t.ferme}>{@render carte()}</span>
                {/if}
              </div>
            {/each}
          </div>
        </section>
      {/if}
    {/each}
    {#if !ui.etroit || !debutTuto}{@render taxes()}{/if}
  </div>
</div>

{#snippet taxes()}
  <dl class="chiffres">
    <div class="taxe">
      <dt>{tq.taxe}</dt>
      <dd>
        {regles.taxe_pct}<small>{tv.annuaire.pct_ventes}</small>
        {regles.taxe_combustible_pct}<small>{tv.annuaire.pct_combustible}</small>
      </dd>
    </div>
  </dl>
{/snippet}

<style>
  .porte-close {
    display: flex;
    align-items: center;
    gap: 10px;
    width: fit-content;
    max-width: 100%;
    margin: 0 0 16px;
    padding: 10px 14px;
    border-left: 2px solid #ffb547;
    background: rgba(4, 10, 22, 0.85);
    font-size: 14px;
    color: #ffcf7a;
  }

  .ville {
    position: relative;
    isolation: isolate;
    min-height: 100%;
    /* La page passe sous la colonne des vues (main.rue) : le contenu commence après elle. */
    padding: 22px 22px 40px 80px;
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
  .place-visio {
    float: right;
    width: var(--place-visio, 286px);
    height: calc(var(--haut-visio, 0px) + 8px);
    margin-left: 14px;
  }

  /* --- En-tête --------------------------------------------------------------------------------- */
  .tete {
    display: flow-root;
    margin-bottom: 18px;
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
    margin: 0;
    font-size: clamp(38px, 5.4vw, 86px);
    line-height: 1;
    letter-spacing: clamp(4px, 0.7vw, 10px);
    color: #f4f8ff;
    text-shadow: 0 2px 18px rgba(0, 0, 0, 0.6);
  }  /* D1193 : Enseignes · Composants, comme la Capitale. */
  .onglets-page {
    margin: 4px 0 10px;
  }
  /* D875 : pendant la prise en main, une ligne dit pourquoi tant d'enseignes sont fermées. */
  .restreint {
    display: flex;
    align-items: center;
    gap: 10px;
    max-width: 640px;
    margin: 22px 0 0;
    padding: 12px 16px;
    background: rgba(4, 10, 22, 0.72);
    border: 1px solid rgba(255, 181, 71, 0.4);
    color: #f2dcb6;
    font: 500 14px/1.45 var(--corps);
  }
  .chiffres {
    display: flex;
    flex-wrap: wrap;
    margin: 28px 0 0;
  }
  /* D1191 : le bouton favori, sous le nom de la ville. */
  .favori {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    padding: 6px 12px;
    font: 600 12px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
    color: #e8f3ff;
    background: rgba(2, 6, 14, 0.6);
    border: 1px solid rgba(255, 105, 160, 0.45);
    cursor: pointer;
  }
  .favori:hover:not(:disabled) {
    background: rgba(255, 105, 160, 0.14);
  }
  .favori.actif {
    color: #ff8fbf;
    border-color: #ff69a0;
    cursor: default;
  }
  .favori:disabled:not(.actif) {
    opacity: 0.45;
    cursor: not-allowed;
  }
  /* D864 : les deux autres Métropoles, à côté du bouton favori. */
  .reglages {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px 26px;
    margin-top: 14px;
  }
  .autres {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  .paniers {
    margin-top: 12px;
  }
  .autres .k {
    font: 600 11px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
    color: #c9dbef;
  }
  .autres :global(.autre) {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    padding: 6px 10px;
    border: 1px solid rgba(67, 209, 255, 0.35);
    background: rgba(2, 6, 14, 0.6);
    color: #e8f3ff;
    text-decoration: none;
  }
  .autres :global(.autre:hover) {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.12);
  }
  .autres :global(.autre b) {
    font: 600 14px var(--titre);
    letter-spacing: 1px;
    text-transform: uppercase;
  }
  .autres :global(.autre small) {
    font-family: var(--mono, 'Share Tech Mono', monospace);
    font-size: 12px;
    color: #8fb0d3;
  }
  .paniers :global(.autre) {
    border-color: rgba(95, 224, 160, 0.5);
  }
  /* D1432 (Y2) : « Où trouver… ». */
  .ou {
    display: grid;
    gap: 8px;
    max-width: 640px;
    margin-bottom: 22px;
  }
  .ou label {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 0 14px;
    background: rgba(4, 10, 22, 0.86);
    border: 1px solid rgba(120, 190, 255, 0.3);
  }
  .ou label:focus-within {
    border-color: #43d1ff;
  }
  .ou label span {
    flex: none;
    font: 600 14px var(--titre);
    letter-spacing: 1px;
    color: #c9dbef;
  }
  .ou input {
    flex: 1;
    min-width: 0;
    height: 42px;
    background: none;
    border: 0;
    outline: 0;
    color: #f4f8ff;
    font: 400 14px/1 var(--corps);
  }
  .ou p {
    margin: 0;
    font: 400 14px/1.4 var(--corps);
    color: #c9dbef;
  }
  .ou ul {
    margin: 0;
    padding: 0;
    list-style: none;
    background: rgba(4, 10, 22, 0.9);
    border: 1px solid rgba(120, 190, 255, 0.2);
  }
  .ou li + li {
    border-top: 1px solid rgba(120, 190, 255, 0.1);
  }
  .ou :global(.trouve) {
    display: grid;
    grid-template-columns: 40px minmax(0, 1fr) auto auto auto;
    align-items: center;
    gap: 2px 12px;
    min-height: 48px;
    padding: 4px 12px 4px 4px;
    color: #c9dbef;
    text-decoration: none;
    font: 400 13px/1.2 var(--corps);
  }
  .ou :global(.trouve:hover) {
    background: rgba(67, 209, 255, 0.1);
  }
  .ou :global(.trouve b) {
    color: #fff;
    font-weight: 600;
    font-size: 14px;
  }
  .photo {
    width: 40px;
    height: 40px;
    background: #0b1220;
  }
  .photo img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .cout {
    font-family: var(--mono);
    color: #f4f8ff;
    white-space: nowrap;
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
    white-space: nowrap;
  }
  .chiffres .taxe dd {
    font-size: 22px;
  }
  .chiffres .taxe dd small {
    margin: 0 12px 0 3px;
    font-size: 12px;
    letter-spacing: 0.04em;
  }

  /* --- Les enseignes, par quartier ------------------------------------------------------------- */
  .quartier {
    display: flow-root;
    margin-bottom: 26px;
  }
  .quartier > header {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 6px 12px;
    margin-bottom: 12px;
  }
  .carre {
    align-self: center;
    width: 9px;
    height: 9px;
    flex: none;
    background: var(--q);
  }
  h2 {
    margin: 0;
    font: 700 18px/1 var(--titre);
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: #fff;
  }
  .nombre {
    font: 600 13px/1 var(--titre);
    letter-spacing: 0.08em;
    color: var(--q);
  }
  .devise {
    font: 400 13px/1.3 var(--corps);
    color: #9fb0c6;
  }
  .devise b {
    color: #eef3fb;
    font-weight: 600;
  }
  .liste {
    display: grid;
    grid-template-columns: repeat(auto-fill, 204px);
    gap: 14px;
  }
  .tenue :global(.ens) {
    display: flex;
    flex-direction: column;
    height: 100%;
    text-decoration: none;
    color: #eef3fb;
    background: rgba(8, 15, 28, 0.9);
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 8px;
    overflow: hidden;
    transition:
      border-color 0.2s ease-out,
      transform 0.2s ease-out;
  }
  .tenue :global(a.ens:hover) {
    border-color: var(--b-vif);
    transform: translateY(-2px);
  }
  .image {
    position: relative;
    display: block;
    height: 128px;
    overflow: hidden;
    background: #050b17;
  }
  .image img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
    transition: transform 0.4s cubic-bezier(0.22, 1, 0.36, 1);
  }
  .tenue :global(a.ens:hover .image img) {
    transform: scale(1.05);
  }
  .pastille {
    position: absolute;
    left: 10px;
    top: 10px;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 5px 10px;
    border-radius: 999px;
    font: 600 12px/1 var(--corps);
    background: rgba(4, 10, 22, 0.86);
    backdrop-filter: blur(6px);
    color: #43d1ff;
    border: 1px solid rgba(67, 209, 255, 0.55);
  }
  .pastille.etat {
    color: #ffb547;
    border-color: rgba(255, 181, 71, 0.5);
  }
  .pastille.route {
    color: #8ff0b2;
    border-color: rgba(98, 222, 140, 0.6);
  }
  .pied {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 66px;
    padding: 0 10px 0 12px;
    box-sizing: border-box;
    border-top: 2px solid var(--b-vif);
  }
  .signe {
    flex: none;
    width: 34px;
    height: 34px;
    display: grid;
    place-items: center;
    background: var(--b-encre);
    color: var(--b-fond);
    border-radius: var(--b-rayon);
    position: relative;
  }
  .besoin {
    position: absolute;
    top: -5px;
    right: -5px;
    width: 11px;
    height: 11px;
    border: 2px solid #08101c;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 0 9px 2px var(--b-vif);
  }
  .rond .signe {
    border-radius: 50%;
  }
  [data-ens='avis'] .signe {
    background: #c4161c;
    color: #e9e2d0;
  }
  .qui {
    flex: 1;
    min-width: 0;
    display: grid;
    gap: 3px;
  }
  .qui small {
    font: 600 12px/1 var(--corps);
    color: var(--b-vif);
  }
  .marque {
    font: 700 17px/1.05 var(--titre);
    letter-spacing: 0.03em;
    color: #eef3fb;
    text-wrap: balance;
  }
  .tenue :global(a.ens:hover .marque) {
    color: #fff;
  }
  .fleche {
    flex: none;
    display: grid;
    color: #c3cedd;
  }
  /* D1790 : la colonie n'a pas encore son bâtiment. Elle reste ouverte. */
  .eteinte .image img {
    filter: grayscale(1) brightness(0.6);
  }
  .eteinte :global(a.ens:hover .image img) {
    filter: grayscale(0.4) brightness(0.85);
  }
  .eteinte .marque {
    color: #b4bfcc;
  }
  .ferme .image img {
    filter: grayscale(0.85) brightness(0.55);
  }
  .ferme .pied {
    border-top-color: rgba(255, 255, 255, 0.14);
  }
  .ferme .qui,
  .ferme .signe {
    opacity: 0.55;
  }
  @media (prefers-reduced-motion: reduce) {
    .tenue :global(.ens),
    .image img {
      transition: none;
    }
    .tenue :global(a.ens:hover) {
      transform: none;
    }
  }
  /* Téléphone : le visiophone n'est pas posé sur la page, et la colonne des vues est en bas. */
  @media (max-width: 900px) {
    .ville {
      padding: 14px 12px 30px;
    }
    .place-visio {
      display: none;
    }
    /* D1432 (Y1, M16) : un en-tête court, puis deux enseignes par rangée. */
    .tete {
      margin-bottom: 14px;
      padding-top: 4px;
    }
    .surtitre,
    .autres .k,
    .chiffres dt {
      font-size: 12px;
    }
    .favori,
    .autres :global(.autre) {
      min-height: 44px;
      align-items: center;
      box-sizing: border-box;
    }
    /* Les autres Métropoles sur une ligne qui défile. */
    .autres:not(.paniers) {
      flex-wrap: nowrap;
      margin-right: -12px;
      padding-right: 12px;
      overflow-x: auto;
      scrollbar-width: none;
    }
    .autres:not(.paniers) .k,
    .autres:not(.paniers) :global(.autre) {
      flex: none;
    }
    .ou {
      margin-bottom: 16px;
    }
    .ou input {
      height: 46px;
      font-size: 16px;
    }
    .ou :global(.trouve) {
      grid-template-columns: 40px minmax(0, 1fr) auto auto;
    }
    .ou :global(.trouve > span:nth-of-type(2)) {
      grid-row: 2;
      grid-column: 2;
      font-size: 12px;
    }
    .ou :global(.trouve .photo) {
      grid-row: 1 / span 2;
    }
    .ou :global(.trouve .cout),
    .ou :global(.trouve svg) {
      grid-row: 1 / span 2;
    }
    .liste {
      grid-template-columns: repeat(2, minmax(0, 1fr));
      gap: 10px;
    }
    .image {
      height: 92px;
    }
    .pied {
      padding: 0 8px;
    }
    .marque {
      font-size: 15px;
      overflow-wrap: anywhere;
    }
    .pastille {
      left: 6px;
      top: 6px;
      padding: 5px 8px;
    }
  }
</style>
