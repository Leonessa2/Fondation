<script lang="ts">
  // La Métropole en jeu libre, maquette V5 (D740, D741, D746 à D748) : plus de page de quartier, toutes les
  // enseignes sur une page, en cartes rangées par quartier ; chacune s'ouvre d'un clic. Le visiophone est posé
  // sur la page et liste les paniers, chacun avec son bouton « Commander » (Visio). Pendant la prise en main,
  // la rue d'avant reste (Metropole.svelte).
  import { agir, jeu } from '../../lib/base.svelte';
  import { attente, TUTO } from '../../lib/visio.svelte';
  import { CHEMIN_RESUME, cheminCompagnie, cheminVille } from '../../lib/ecrans';
  import { ecart } from '../../lib/carte';
  import {
    compteARebours,
    IMAGES_ENSEIGNES,
    ouvreDans,
    PICTOS,
    QUARTIERS,
    SIGNES_ENSEIGNES,
    varsMarque,
    type Enseigne,
  } from '../../lib/enseignes';
  import { baissePortPct, niveauEtat, niveauMaxEtat, niveauStructure, PORT, REMPART, reparationVilles } from '../../lib/batimentsEtat';
  import ResumeStructure from './ResumeStructure.svelte';
  import { api } from '../../lib/api';
  import { texteChantier } from '../../lib/chantierEtat';
  import ReparerAvecFlotte from './ReparerAvecFlotte.svelte';
  import type { ChantierEtat } from '../../types/ChantierEtat';
  import { nombre, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { IMAGES } from '../../lib/images';
  import Lien from '../../lib/Lien.svelte';
  import { comptePanier, enseignesAvecPanier } from '../../lib/ventes.svelte';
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
    retour = false,
    restreint = false,
  }: {
    vue: VueBase;
    ville: Ville;
    toutes: Enseigne[];
    ouvertes: Enseigne[];
    /** Pendant la prise en main : l'enseigne où l'IA envoie le joueur clignote (D870). */
    cible?: string | null;
    /** Sur téléphone, quand l'IA renvoie le joueur à la base : un lien qui clignote. */
    retour?: boolean;
    /** D875 : pendant la prise en main, les enseignes fermées sont en « Accès restreint ». */
    restreint?: boolean;
  } = $props();

  // D1167 : le Chantier de la Métropole (ses robots ouvriers).
  let chantier = $state<ChantierEtat | null>(null);
  $effect(() => {
    const cible = `metropole:${ville.id}`;
    void vue.maintenant;
    api
      .chantiersEtat(jeu.planete)
      .then((liste) => (chantier = liste.find((c) => c.id === cible) ?? null))
      .catch(() => (chantier = null));
  });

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

  // D1191 (Jonathan, 18/12 : « on ajoutera plutôt un bouton favori dans chaque Métropole, et celui qu'enclenchera le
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
    {#if retour}
      <Lien vers={CHEMIN_RESUME} classe="retour clignote">
        <Icone trace={SIGNES.gauche} taille={14} />
        {t.retour_base}
      </Lien>
    {/if}
    <p class="surtitre">
      {remplir(t.surtitre_planete, { de, planete })}{sousVille(ville.id) ? ` · ${sousVille(ville.id)}` : ''}
    </p>
    <h1>{nomVille(ville.id)}</h1>
    <button
      class="favori"
      class:actif={favorite}
      class:clignote={attente() === 'favori' && ville.id === villeProche().id && !favorite}
      aria-pressed={favorite}
      title={tv.annuaire.favorite_aide}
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
    <dl class="chiffres">
      <div>
        <dt>{tv.annuaire.tes_paniers}</dt>
        <dd>
          {paniersOuverts.length}{#if paniersOuverts.length > 0}&nbsp;· {nombre(totalPaniers)}&nbsp;TX{/if}
        </dd>
      </div>
      <!-- D892 : les bâtiments d'État des Métropoles, au niveau de leurs chantiers à la Capitale ; D937 : ceux de la
           région de cette ville. -->
      <div>
        <dt>{remplir(tv.annuaire.port, { n: niveauEtat(PORT, ville.id) })} / {niveauMaxEtat(PORT)}</dt>
        <dd>{remplir(tv.annuaire.port_val, { pct: nombre(baissePortPct(jeu.catalogue!, vue.etat.chantiers, ville.id)) })}</dd>
      </div>
      <div>
        <dt>{remplir(tv.annuaire.remparts, { n: niveauEtat(REMPART, ville.id) })} / {niveauMaxEtat(REMPART)}</dt>
        <dd>{remplir(tv.annuaire.remparts_val, { v: nombre(reparationVilles(ville.id), 1) })}</dd>
      </div>
      <div class="taxe">
        <dt>{tq.taxe}</dt>
        <dd>
          {regles.taxe_pct}<small>{tv.annuaire.pct_ventes}</small>
          {regles.taxe_combustible_pct}<small>{tv.annuaire.pct_combustible}</small>
        </dd>
      </div>
    </dl>
    <!-- D1112 : le résumé de combat de la Métropole, comme un véhicule (son niveau : son Port et ses Remparts). -->
    <ResumeStructure sorte="metropole" niveau={niveauStructure('metropole', ville.id)} cible={`metropole:${ville.id}`} forme="bandeau" />
    <!-- D1167 : son Chantier, ses robots ouvriers et les plaques de la Capitale. -->
    {#if chantier}
      <p class="chantier-etat"><b>{textes.jeu.chantier_etat.nom}</b> · {remplir(textes.jeu.chantier_etat.robots, { n: chantier.robots })} · {texteChantier(chantier, chantier.etat_pct, 'capitale', vue.maintenant)}</p>
      <ReparerAvecFlotte {vue} cible={`metropole:${ville.id}`} point={(jeu.catalogue!.carte.villes as Record<string, [number, number]>)[ville.id] ?? null} abimee={chantier.etat_pct < 99.95} />
    {/if}
    {#if restreint}
      <p class="restreint">
        <Icone trace={SIGNES.cadenas} taille={16} couleur="#ffb547" />
        {tv.annuaire.restreint_note}
      </p>
    {/if}
  </header>

  <div class="annuaire">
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
              <div class="tenue" class:ferme class:rond data-ens={e.id} style={varsMarque(e.id)}>
                {#snippet carte()}
                  <span class="image">
                    {#if IMAGES_ENSEIGNES[e.id]}<img src={IMAGES_ENSEIGNES[e.id]} alt="" loading="lazy" />{/if}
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
                    <span class="signe"><Icone trace={SIGNES_ENSEIGNES[e.id] ?? ''} taille={16} /></span>
                    <b class="marque">{compagnies[e.id]?.nom ?? e.id}</b>
                    <span class="fleche"><Icone trace={ferme ? SIGNES.cadenas : SIGNES.droite} taille={18} /></span>
                  </span>
                {/snippet}
                {#if ouverte}
                  <Lien vers={cheminCompagnie(e.id, ville.id)} classe={cible === e.id ? 'ens clignote' : 'ens'}>{@render carte()}</Lien>
                {:else}
                  <span class="ens" title={restreint ? tv.annuaire.restreint : t.ferme}>{@render carte()}</span>
                {/if}
              </div>
            {/each}
          </div>
        </section>
      {/if}
    {/each}
  </div>
</div>

<style>
  .chantier-etat {
    margin: 6px 0 0;
    font-size: 13px;
    color: #c9dbef;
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
  .tete :global(.retour) {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    height: 32px;
    margin-bottom: 14px;
    padding: 0 12px 0 8px;
    background: rgba(0, 0, 0, 0.6);
    border: 1px solid rgba(120, 190, 255, 0.25);
    color: #e8f3ff;
    font: 700 11px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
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
    margin: 14px 0 0;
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
  /* D864 : les deux autres Métropoles, sous le titre. */
  .autres {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    margin: 16px 0 0;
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
    gap: 8px;
    height: 52px;
    padding: 0 10px 0 12px;
    box-sizing: border-box;
    border-top: 2px solid var(--b-vif);
  }
  .signe {
    flex: none;
    width: 28px;
    height: 28px;
    display: grid;
    place-items: center;
    background: var(--b-encre);
    color: var(--b-fond);
    border-radius: var(--b-rayon);
  }
  .rond .signe {
    border-radius: 50%;
  }
  [data-ens='avis'] .signe {
    background: #c4161c;
    color: #e9e2d0;
  }
  [data-ens='tiki_bar'] .signe {
    background: #ff7a59;
    color: #2b0f1e;
  }
  .marque {
    flex: 1;
    min-width: 0;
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
  .ferme .image img {
    filter: grayscale(0.85) brightness(0.55);
  }
  .ferme .pied {
    border-top-color: rgba(255, 255, 255, 0.14);
  }
  .ferme .marque,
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
  }
</style>
