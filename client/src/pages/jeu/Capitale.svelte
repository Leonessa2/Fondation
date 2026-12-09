<script lang="ts">
  // La Capitale (D77, D628), maquette V5 (D742, D743, D746) : le décor en grand, le titre en blanc et deux
  // comptes à rebours (le vote au Parlement, la commande du jour), puis les institutions en cartes, quatre par
  // ligne, comme les enseignes de la Métropole. Le visiophone est posé sur la page : sa place n'est réservée
  // que sur sa hauteur, les cartes prennent toute la largeur. Un clic ouvre l'institution (BatimentCapitale,
  // D697), avec la barre des institutions en haut.
  import { untrack } from 'svelte';
  import { api } from '../../lib/api';
  import { commandesVille, heure } from '../../lib/base.svelte';
  import { cheminBastion } from '../../lib/ecrans';
  import { nombre, poids, remplir } from '../../lib/format';
  import { COULEURS_FRONT, missions as missionsFront } from '../../lib/front';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { IMAGES } from '../../lib/images';
  import Lien from '../../lib/Lien.svelte';
  import { TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { Parlement as SessionParlement } from '../../types/Parlement';
  import type { VueBase } from '../../types/VueBase';
  import Ligues from './Ligues.svelte';
  import Commandes from './Commandes.svelte';
  import Parlement from './Parlement.svelte';
  import Chantiers from './Chantiers.svelte';
  import BatimentCapitale from './BatimentCapitale.svelte';
  import Reseaux from './Reseaux.svelte';
  import Usines from './Usines.svelte';
  import Office from './Office.svelte';
  import Decrets from './Decrets.svelte';
  import Effort from './Effort.svelte';
  import Classements from './Classements.svelte';
  import LivrerBastion from './LivrerBastion.svelte';
  import { echeance, INSTITUTIONS } from './institutions';

  let { vue, service }: { vue: VueBase; service: string | null } = $props();

  const t = textes.jeu.capitale;
  const s: Record<string, { nom: string; carte: string }> = t.services;
  const libre = $derived(vue.etat.tutoriel >= TUTO.LIBRE);

  // Le vote au Parlement (D649) : la session se lit une fois ; le compte à rebours suit l'heure du jeu.
  let session = $state<{ p: SessionParlement; recu: number } | null>(null);
  const surPlace = $derived(service === null);
  $effect(() => {
    if (!surPlace) return;
    const recu = untrack(() => vue.maintenant);
    api
      .parlement()
      .then((p) => (session = { p, recu }))
      .catch(() => (session = null));
  });
  const vote = $derived.by((): { dt: string; dd: string } | null => {
    if (session === null) return null;
    const { p, recu } = session;
    const passe = vue.maintenant - recu;
    // J1–J3 débat, J4–J6 vote, J7 promulgation (comme Parlement.svelte).
    if (p.jour < 3) return { dt: t.vote_ouvre, dd: remplir(t.dans, { temps: echeance(p.cloture - 3 * 86_400 - p.maintenant - passe) }) };
    if (p.jour < 6) return { dt: t.vote_en_cours, dd: remplir(t.cloture_dans, { temps: echeance(p.cloture - p.maintenant - passe) }) };
    return { dt: t.vote_prochain, dd: remplir(t.dans, { temps: echeance(p.fin - p.maintenant - passe) }) };
  });
  // PROVISOIRE (D750, Q-D750-7) : le serveur publie encore les commandes à la semaine ; le compte à rebours
  // est celui de la commande en cours, jusqu'à ce que la commande du jour existe.
  const commande = $derived(commandesVille(vue.etat.metropole)[0]);
  // D862 : les missions du front, ravitailler tel ou tel bastion (la prime : la moitié de la valeur livrée).
  const tf = textes.jeu.front;
  const missions = $derived(surPlace && libre ? missionsFront(vue, Math.floor(heure())).slice(0, 6) : []);
  let livrer = $state<number | null>(null);
</script>

{#if service === 'chambre' && libre}
  <BatimentCapitale {vue} id="chambre"><Ligues {vue} /></BatimentCapitale>
{:else if service === 'commandes' && libre}
  <BatimentCapitale {vue} id="commandes"><Commandes {vue} /></BatimentCapitale>
{:else if service === 'parlement' && libre}
  <BatimentCapitale {vue} id="parlement"><Parlement /></BatimentCapitale>
{:else if service === 'decrets' && libre}
  <BatimentCapitale {vue} id="decrets"><Decrets /></BatimentCapitale>
{:else if service === 'effort' && libre}
  <BatimentCapitale {vue} id="effort"><Effort {vue} /></BatimentCapitale>
{:else if service === 'classements' && libre}
  <BatimentCapitale {vue} id="classements"><Classements /></BatimentCapitale>
{:else if service === 'chantiers' && libre}
  <BatimentCapitale {vue} id="chantiers"><Chantiers {vue} /></BatimentCapitale>
{:else if service === 'reseaux' && libre}
  <BatimentCapitale {vue} id="reseaux"><Reseaux {vue} /></BatimentCapitale>
{:else if service === 'usines' && libre}
  <BatimentCapitale {vue} id="usines"><Usines {vue} /></BatimentCapitale>
{:else if service === 'office' && libre}
  <BatimentCapitale {vue} id="office"><Office {vue} /></BatimentCapitale>
{:else}
  <div class="ville">
    <img class="decor" src={IMAGES.capitale} alt="" />
    <div class="voile"></div>
    <!-- La place du visiophone posé sur la page, sur sa hauteur seulement (D742, D743). -->
    <div class="place-visio" aria-hidden="true"></div>

    <header class="tete">
      <p class="surtitre">{t.sur}</p>
      <h1>{t.titre}</h1>
      <p class="devise">{t.texte}</p>
      {#if libre}
        <dl class="chiffres">
          {#if vote}
            <div><dt>{vote.dt}</dt><dd>{vote.dd}</dd></div>
          {/if}
          <div>
            <dt>{t.commande_jour}</dt>
            <dd>{commande ? remplir(t.commande_nouvelle, { temps: echeance(commande.fin - vue.maintenant) }) : t.commande_aucune}</dd>
          </div>
        </dl>
      {/if}
    </header>

    <div class="cartes">
      {#each INSTITUTIONS as i (i.id)}
        {@const ouverte = libre && i.vers !== undefined}
        {#snippet contenu()}
          <span class="image">{#if i.image}<img src={i.image} alt="" />{/if}</span>
          {#if !ouverte}<span class="pastille">{t.bientot}</span>{/if}
          <span class="bas">
            <span class="nom">{s[i.id].nom}</span>
            {#if ouverte}<span class="entrer" aria-hidden="true"><Icone trace={SIGNES.droite} taille={18} /></span>{/if}
            <span class="desc">{s[i.id].carte}</span>
          </span>
        {/snippet}
        {#if ouverte}
          <Lien vers={i.vers!} classe="institution">{@render contenu()}</Lien>
        {:else}
          <div class="institution fermee">{@render contenu()}</div>
        {/if}
      {/each}
    </div>

    {#if libre}
      <section class="missions">
        <h2>{tf.missions}</h2>
        <p class="aide">{tf.missions_texte}</p>
        {#each missions as m (m.rang)}
          <div class="mission">
            <span class="puce" style:background={COULEURS_FRONT[m.statut]}></span>
            <Lien vers={cheminBastion(m.rang)}>{remplir(tf.mission, { nom: m.nom, pct: Math.round(m.ravitaillement), etat: Math.round(m.etat) })}</Lien>
            <span class="m">{poids(m.manque[0])} · {poids(m.manque[1])}</span>
            <span class="m vert">{remplir(tf.mission_prime, { tx: nombre(m.prime) })}</span>
            <button class="btn" onclick={() => (livrer = m.rang)}>{tf.livrer}</button>
          </div>
        {:else}
          <p class="aide">{tf.missions_vide}</p>
        {/each}
      </section>
    {/if}
  </div>
  {#if livrer !== null}<LivrerBastion {vue} numero={livrer} fermer={() => (livrer = null)} />{/if}
{/if}

<style>
  /* D862 : les missions du front, sous les institutions. */
  .missions {
    max-width: 980px;
    margin-top: 22px;
    padding: 16px 18px;
    background: rgba(6, 14, 28, 0.82);
    border: 1px solid rgba(120, 190, 255, 0.18);
  }
  .missions h2 {
    margin: 0 0 4px;
    font: 600 14px/1.2 var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  .missions .aide {
    margin: 0 0 10px;
    font-size: 14px;
    color: #c9dbef;
  }
  .mission {
    display: grid;
    grid-template-columns: 10px minmax(0, 1fr) auto auto auto;
    gap: 12px;
    align-items: center;
    padding: 8px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.12);
    font-size: 15px;
  }
  .puce {
    width: 10px;
    height: 10px;
    border-radius: 50%;
  }
  .mission .m {
    font-family: var(--mono, 'Share Tech Mono', monospace);
    white-space: nowrap;
  }
  .mission .vert {
    color: #5fe0a0;
  }
  /* Le dessin de la rue d'une Métropole (Quartiers.svelte), dans les couleurs du jeu (D743). */
  .ville {
    position: relative;
    isolation: isolate;
    min-height: 100%;
    padding: 22px 22px 22px 80px;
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
      linear-gradient(90deg, rgba(2, 6, 14, 0.78), rgba(2, 6, 14, 0.2) 55%, rgba(2, 6, 14, 0.35)),
      linear-gradient(0deg, rgba(2, 6, 14, 0.95), rgba(2, 6, 14, 0.4) 50%, rgba(2, 6, 14, 0.15));
  }
  /* Le visiophone posé sur la page (Jeu.svelte, .droite.dessus) : sa place, le long du bord droit. */
  .place-visio {
    display: none;
    float: right;
    width: calc(var(--place-visio, 286px) - 8px);
    height: calc(var(--haut-visio, 0px) - 22px);
  }
  :global(.corps:has(> .droite.dessus)) .place-visio {
    display: block;
  }

  .tete {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    padding-top: 22px;
    margin-bottom: 20px;
  }
  .surtitre {
    margin: 0 0 10px;
    font: 600 11px var(--titre);
    letter-spacing: 3px;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  h1 {
    margin: 0;
    font-size: clamp(38px, 5.4vw, 86px);
    line-height: 1;
    letter-spacing: clamp(4px, 0.7vw, 10px);
    color: #f4f8ff;
    text-transform: uppercase;
    text-shadow: 0 2px 18px rgba(0, 0, 0, 0.6);
  }
  .devise {
    max-width: 62ch;
    margin: 12px 0 0;
    font-size: 15px;
    line-height: 1.5;
    color: #dbe8f6;
  }
  .chiffres {
    display: flex;
    margin: 18px 0 0;
  }
  .chiffres div {
    padding: 0 18px;
    border-left: 1px solid rgba(201, 219, 239, 0.25);
  }
  .chiffres dt {
    font: 600 10px var(--titre);
    letter-spacing: 2px;
    color: #b4c6dc;
    text-transform: uppercase;
  }
  .chiffres dd {
    margin: 6px 0 0;
    font: 22px var(--mono);
    color: #f4f8ff;
    white-space: nowrap;
  }

  /* --- Les institutions en cartes, quatre par ligne (D742) --------------------------------- */
  .cartes {
    clear: both;
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 14px;
  }
  .cartes :global(.institution) {
    position: relative;
    display: flex;
    flex-direction: column;
    min-width: 0;
    overflow: hidden;
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 8px;
    background: rgba(8, 15, 28, 0.9);
    color: #e8f3ff;
    text-decoration: none;
    transition:
      border-color 0.2s ease-out,
      transform 0.2s ease-out;
  }
  .cartes :global(a.institution:hover),
  .cartes :global(a.institution:focus-visible) {
    border-color: #43d1ff;
    transform: translateY(-2px);
  }
  .image {
    position: relative;
    flex: none;
    display: block;
    height: 96px;
    overflow: hidden;
    background: #050a14;
  }
  .image img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
    transition: transform 0.4s cubic-bezier(0.22, 1, 0.36, 1);
  }
  .cartes :global(a.institution:hover .image img) {
    transform: scale(1.05);
  }
  .cartes :global(.institution.fermee .image img) {
    filter: grayscale(0.7) brightness(0.6);
  }
  .pastille {
    position: absolute;
    z-index: 1;
    top: 10px;
    left: 10px;
    padding: 4px 9px;
    border: 1px solid rgba(255, 255, 255, 0.16);
    background: rgba(2, 6, 14, 0.85);
    font-size: 12px;
    color: #c9dbef;
  }
  .bas {
    flex: 1;
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: start;
    gap: 4px 10px;
    padding: 11px 14px 13px;
    border-top: 2px solid rgba(67, 209, 255, 0.55);
  }
  .nom {
    font: 700 17px/1.1 var(--titre);
    letter-spacing: 0.03em;
    color: #eef3fb;
  }
  .cartes :global(a.institution:hover .nom) {
    color: #fff;
  }
  .entrer {
    display: flex;
    width: 18px;
    height: 18px;
    color: #c3cedd;
  }
  .desc {
    grid-column: 1 / -1;
    display: -webkit-box;
    overflow: hidden;
    font: 400 13px/1.35 var(--corps);
    color: #c3cedd;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
  }
  @media (prefers-reduced-motion: reduce) {
    .cartes :global(.institution),
    .image img {
      transition: none;
    }
    .cartes :global(a.institution:hover),
    .cartes :global(a.institution:hover .image img) {
      transform: none;
    }
  }

  /* D859 : quatre par rangée ; une carte seule sur la dernière rangée (l'Office, 9e) la prend en bandeau. */
  .cartes :global(.institution:last-child:nth-child(4n + 1)) {
    grid-column: 1 / -1;
    flex-direction: row;
  }
  .cartes :global(.institution:last-child:nth-child(4n + 1) .image) {
    flex: 0 0 calc((100% - 42px) / 4);
    height: auto;
    min-height: 96px;
  }
  .cartes :global(.institution:last-child:nth-child(4n + 1) .bas) {
    align-content: center;
    border-top: 0;
    border-left: 2px solid rgba(67, 209, 255, 0.55);
  }

  @media (max-width: 1100px) {
    .cartes {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }
  :global(.etroit) .ville {
    padding: 14px 12px 20px;
  }
  :global(.etroit) .cartes {
    grid-template-columns: 1fr;
  }
  /* Téléphone : le visiophone n'est pas posé sur la page, et la colonne des vues est en bas. */
  @media (max-width: 900px) {
    .ville {
      padding: 14px 12px 22px;
    }
    .place-visio {
      display: none;
    }
    .chiffres {
      flex-wrap: wrap;
      row-gap: 12px;
    }
    .cartes :global(.institution:last-child:nth-child(4n + 1)) {
      flex-direction: column;
    }
    .cartes :global(.institution:last-child:nth-child(4n + 1) .image) {
      flex: none;
      height: 96px;
    }
    .cartes :global(.institution:last-child:nth-child(4n + 1) .bas) {
      border-top: 2px solid rgba(67, 209, 255, 0.55);
      border-left: 0;
    }
  }
</style>
