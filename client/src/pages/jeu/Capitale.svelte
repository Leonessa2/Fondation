<script lang="ts">
  // La Capitale (D77, D628), maquette V5 (D742, D743, D746) : le décor en grand, le titre en blanc et deux
  // comptes à rebours (le vote au Parlement, la commande du jour), puis les institutions en cartes, quatre par
  // ligne, comme les enseignes de la Métropole. Le visiophone est posé sur la page : sa place n'est réservée
  // que sur sa hauteur, les cartes prennent toute la largeur. Un clic ouvre l'institution (BatimentCapitale,
  // D697), avec la barre des institutions en haut.
  import { untrack } from 'svelte';
  import { regieOuverte } from '../../lib/abonnements';
  import { api } from '../../lib/api';
  import { commandesVille, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { niveauStructure } from '../../lib/batimentsEtat';
  import { CAPITALE } from '../../lib/regions';
  import ResumeStructure from './ResumeStructure.svelte';
  import { nombre, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { IMAGES } from '../../lib/images';
  import { ui } from '../../lib/interface.svelte';
  import Lien from '../../lib/Lien.svelte';
  import { attente, pret, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { Parlement as SessionParlement } from '../../types/Parlement';
  import type { VueBase } from '../../types/VueBase';
  import Ligues from './Ligues.svelte';
  import Commandes from './Commandes.svelte';
  import Parlement from './Parlement.svelte';
  import Chantiers from './Chantiers.svelte';
  import BatimentCapitale from './BatimentCapitale.svelte';
  import { aller } from '../../lib/etat.svelte';
  import Reseaux from './Reseaux.svelte';
  import Usines from './Usines.svelte';
  import Annonces from './Annonces.svelte';
  import AvisRecherche from './AvisRecherche.svelte';
  import Floresance from './Floresance.svelte';
  import Change from './Change.svelte';
  import Decrets from './Decrets.svelte';
  import Effort from './Effort.svelte';
  import EpreuvesLigue from './EpreuvesLigue.svelte';
  import { CHEMIN_OPERATION } from '../../lib/operation.svelte';
  import Operation from './Operation.svelte';
  import Classements from './Classements.svelte';
  import CapitaleComposants from './CapitaleComposants.svelte';
  import { CHEMIN_COMPOSANTS } from '../../lib/ecrans';
  import { echeance, INSTITUTIONS, ouverteAuTuto, SECTIONS, SIGNES_INSTITUTIONS } from './institutions';

  let { vue, service, composant = null }: { vue: VueBase; service: string | null; composant?: string | null } = $props();
  const tc = textes.jeu.composants_capitale;

  const t = textes.jeu.capitale;
  const s: Record<string, { nom: string; carte: string }> = t.services;
  const libre = $derived(vue.etat.tutoriel >= TUTO.LIBRE);
  const etape = $derived(vue.etat.tutoriel);
  const sections: Record<string, string> = t.sections;
  /** D984 : Preum's ouvre dès l'étape des annonces de la prise en main ; le reste, en jeu libre. */
  const ouverte = (id: string, vers: string | undefined) =>
    vers !== undefined && (libre || (ouverteAuTuto(id) && etape >= TUTO.OUVRIR_ANNONCES));
  /** D1435 : la Régie n'apparaît qu'avec les abonnements. */
  const montree = (id: string) => id !== 'reseaux' || regieOuverte(vue);
  const preums = $derived(ouverte('preums', '/capitale/preums'));
  /** Preum's : les missions, ou la commande du jour (jeu libre). */
  let commandes = $state(false);
  $effect(() => {
    commandes = service === 'commandes';
  });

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
  const commandesJour = $derived(commandesVille(vue.etat.metropole));
  const commande = $derived(commandesJour[0]);

  // D1432 (A5) : « À faire ici » : seulement ce qui attend un geste du joueur.
  type Tache = { id: string; quoi: string; detail: string; vers: string };
  const taches = $derived.by((): Tache[] => {
    const liste: Tache[] = [];
    if (session !== null && session.p.vote_ouvert && vote !== null) {
      const n = session.p.lois.filter((l) => l.mon_vote == null).length;
      if (n > 0) liste.push({ id: 'vote', quoi: n === 1 ? t.faire.vote_une : remplir(t.faire.vote, { n }), detail: vote.dd, vers: '/capitale/parlement' });
    }
    const livrees = vue.etat.commandes_livrees ?? {};
    // D1576 : la commande du jour est taillée pour douze bases : elle n’est « à faire » que si ce qui manque sort de l’Excavation
    // en un jour. Elle reste ouverte à tous sur sa page.
    const manque = commandesJour.reduce((s, c) => s + Math.max(0, c.quantite_kg - (vue.etat.entrepot[c.objet] ?? 0)), 0);
    const portee = manque <= 24 * (vue.bilan.machines.foreuse?.capacite_h ?? 0) + 1e-6;
    if (commande && portee && commandesJour.every((c) => (livrees[c.id] ?? 0) <= 1e-6)) {
      const valeur = Math.floor(commandesJour.reduce((s, c) => s + c.quantite_kg * c.prix_tx_kg, 0) + 1e-9);
      liste.push({
        id: 'commande',
        quoi: remplir(t.faire.commande, { tx: nombre(valeur) }),
        detail: commandesJour.map((c) => `${nomObjet(c.objet)} ${quantiteCourte(c.objet, c.quantite_kg)}`).join(' · '),
        vers: '/capitale/commandes',
      });
    }
    const besoins = (vue.etat.besoins_capitale ?? []).filter(
      (b) => b.debut <= vue.maintenant && vue.maintenant < b.fin && (livrees[b.id] ?? 0) <= 1e-6 && (vue.etat.entrepot[b.objet] ?? 0) + 1e-6 >= b.quantite,
    );
    if (besoins.length > 0) liste.push({ id: 'besoins', quoi: remplir(t.faire.besoins, { tx: nombre(besoins.reduce((s, b) => s + Math.floor(b.quantite * (b.prix_tx + b.prime_tx) + 1e-9), 0)) }), detail: besoins.map((b) => nomObjet(b.objet)).join(' · '), vers: '/capitale/commandes' });
    if (vue.etat.prets.length > 0) {
      const fins = vue.etat.prets.flatMap((p) => (p.echeance == null ? [] : [p.echeance]));
      const proche = fins.length > 0 ? Math.min(...fins) : null;
      const tf = textes.jeu.floresance;
      liste.push({
        id: 'pret',
        quoi: remplir(t.faire.pret, { tx: nombre(vue.etat.prets.reduce((s, p) => s + p.du_tx, 0)) }),
        detail: proche === null ? tf.sans_echeance : proche < vue.maintenant ? tf.en_retard : remplir(tf.dans, { temps: echeance(proche - vue.maintenant) }),
        vers: '/capitale/floresance',
      });
    }
    return liste;
  });
</script>

{#if service === 'composants' && libre}
  <!-- D1163, D1165 (lot T8) : la sous-page Composants, ses bâtiments comme une colonie. -->
  <CapitaleComposants {vue} id={composant} />
{:else if service === 'chambre' && libre}
  <BatimentCapitale {vue} id="chambre"><Ligues {vue} /></BatimentCapitale>
{:else if (service === 'preums' || service === 'commandes') && preums}
  <BatimentCapitale {vue} id="preums">
    {#if libre}
      <div class="onglets-preums" role="tablist">
        <button role="tab" aria-selected={!commandes} class:choisi={!commandes} onclick={() => (commandes = false)}>{t.preums.missions}</button>
        <button role="tab" aria-selected={commandes} class:choisi={commandes} onclick={() => (commandes = true)}>{t.preums.commande}</button>
      </div>
    {/if}
    {#if commandes && libre}<Commandes {vue} />{:else}<Annonces {vue} />{/if}
  </BatimentCapitale>
{:else if service === 'floresance' && ouverte('floresance', '/capitale/floresance')}
  <BatimentCapitale {vue} id="floresance"><Floresance {vue} /></BatimentCapitale>
{:else if service === 'change' && libre}
  <BatimentCapitale {vue} id="change"><Change {vue} /></BatimentCapitale>
{:else if service === 'avis' && libre}
  <BatimentCapitale {vue} id="avis"><AvisRecherche {vue} /></BatimentCapitale>
{:else if service === 'parlement' && libre}
  <BatimentCapitale {vue} id="parlement"><Parlement /></BatimentCapitale>
{:else if service === 'decrets' && libre}
  <BatimentCapitale {vue} id="decrets"><Decrets /></BatimentCapitale>
{:else if (service === 'effort' || service === 'epreuves' || service === 'operation') && libre}
  <!-- D1550 (Preda : « l'épreuve de ligue ne doit pas remplacer la guerre des drapeaux, elle doit être en plus ») : l'EDG, ses deux
       compétitions de la semaine. D1829 : l'opération de la semaine, en premier. -->
  <BatimentCapitale {vue} id="effort">
    <div class="onglets-preums" role="tablist">
      <button role="tab" aria-selected={service === 'operation'} class:choisi={service === 'operation'} onclick={() => aller(CHEMIN_OPERATION)}>{textes.jeu.operation.onglet}</button>
      <button role="tab" aria-selected={service === 'epreuves'} class:choisi={service === 'epreuves'} onclick={() => aller('/capitale/epreuves')}>{t.services.effort.epreuves}</button>
      <button role="tab" aria-selected={service === 'effort'} class:choisi={service === 'effort'} onclick={() => aller('/capitale/effort')}>{t.services.effort.drapeaux}</button>
    </div>
    {#if service === 'operation'}<Operation {vue} />{:else if service === 'effort'}<Effort {vue} />{:else}<EpreuvesLigue {vue} />{/if}
  </BatimentCapitale>
{:else if service === 'classements' && libre}
  <BatimentCapitale {vue} id="classements"><Classements /></BatimentCapitale>
{:else if service === 'chantiers' && libre}
  <BatimentCapitale {vue} id="chantiers"><Chantiers {vue} /></BatimentCapitale>
{:else if service === 'reseaux' && regieOuverte(vue) && ouverte('reseaux', '/capitale/reseaux')}
  <BatimentCapitale {vue} id="reseaux"><Reseaux {vue} /></BatimentCapitale>
{:else if service === 'usines' && libre}
  <BatimentCapitale {vue} id="usines"><Usines {vue} /></BatimentCapitale>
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
        <!-- D1112 : son résumé de combat, comme un véhicule (son niveau : ses Remparts et ses usines). -->
        <!-- D1345 : pas pendant la prise en main. -->
        {#if !ui.etroit}
          <ResumeStructure sorte="capitale" niveau={niveauStructure('capitale', CAPITALE)} cible="capitale" forme="bandeau" />
        {/if}
      {/if}
    </header>

    <!-- D984 (I20) : les institutions rangées en menus. -->
    <!-- D1163, D1165 : ses deux sous-pages, Services (ici) et Composants ; les onglets remplacent le titre « Services ». -->
    {#if libre}
      <nav class="onglets-cap" aria-label={tc.onglets_aide}>
        <span class="onglet choisi" aria-current="page">{tc.onglets.services}</span>
        <Lien vers={CHEMIN_COMPOSANTS} classe="onglet">{tc.onglets.composants}</Lien>
      </nav>
    {/if}
    {#if libre && taches.length > 0}
      <section class="faire" aria-label={t.faire.titre}>
        <h2 class="section">{t.faire.titre}</h2>
        <ul>
          {#each taches as x (x.id)}
            <li>
              <Lien vers={x.vers} classe="tache">
                <b>{x.quoi}</b>
                <span>{x.detail}</span>
                <Icone trace={SIGNES.droite} taille={16} />
              </Lien>
            </li>
          {/each}
        </ul>
      </section>
    {/if}
    {#each SECTIONS.filter((section) => libre || INSTITUTIONS.some((i) => i.section === section && ouverte(i.id, i.vers))) as section, rang (section)}
      {#if !(libre && rang === 0)}<h2 class="section">{sections[section]}</h2>{/if}
      <div class="cartes">
        <!-- D1191 (Preda, 18/12) : pendant la prise en main, seulement les institutions où l'IA envoie le joueur ;
             celle qu'elle attend clignote. -->
        {#each INSTITUTIONS.filter((i) => i.section === section && montree(i.id) && (libre || ouverte(i.id, i.vers))) as i (i.id)}
          {@const ok = ouverte(i.id, i.vers)}
          {@const vise = attente() === `service:${i.id}` || (i.id === 'preums' && etape === TUTO.OUVRIR_ANNONCES && pret() && attente() === null)}
          {#snippet contenu()}
            <span class="image">{#if i.image}<img src={i.image} alt="" />{/if}</span>
            {#if !ok}<span class="pastille">{libre || i.vers === undefined ? t.bientot : t.restreint}</span>{/if}
            <span class="bas">
              <!-- D1568 : le même symbole que dans le menu rapide. -->
              <span class="nom"><Icone trace={SIGNES_INSTITUTIONS[i.id].trace} couleur={SIGNES_INSTITUTIONS[i.id].couleur} taille={18} />{s[i.id].nom}</span>
              {#if ok}<span class="entrer" aria-hidden="true"><Icone trace={SIGNES.droite} taille={18} /></span>{/if}
              <span class="desc">{s[i.id].carte}</span>
            </span>
          {/snippet}
          {#if ok}
            <Lien vers={i.vers!} classe={vise ? 'institution clignote' : 'institution'}>{@render contenu()}</Lien>
          {:else}
            <div class="institution fermee">{@render contenu()}</div>
          {/if}
        {/each}
      </div>
    {/each}

  </div>
{/if}

<style>
  .onglets-cap {
    display: flex;
    gap: 26px;
    margin: 6px 0 14px;
    border-bottom: 1px solid rgba(120, 190, 255, 0.2);
  }
  .onglets-cap .onglet,
  .onglets-cap :global(.onglet) {
    padding: 0 2px 9px;
    font: 600 17px/1 var(--titre);
    color: #8fb0d3;
    text-decoration: none;
  }
  .onglets-cap :global(.onglet:hover) {
    color: #e8f3ff;
  }
  .onglets-cap .choisi {
    color: #fff;
    box-shadow: inset 0 -2px 0 #43d1ff;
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
  .section {
    clear: both;
    position: relative;
    margin: 22px 0 10px;
    font: 700 12px/1 var(--titre);
    letter-spacing: 0.16em;
    text-transform: uppercase;
    color: #9fb3cf;
  }
  .faire {
    margin-bottom: 26px;
  }
  .faire .section {
    margin-top: 0;
    clear: none;
    color: #ffcf7a;
  }
  .faire ul {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .faire li {
    min-width: 0;
  }
  .faire :global(.tache) {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: 3px 14px;
    height: 100%;
    box-sizing: border-box;
    padding: 10px 14px;
    background: rgba(4, 10, 22, 0.88);
    border: 1px solid rgba(255, 207, 122, 0.45);
    color: #c9dbef;
    font: 400 13px/1.3 var(--corps);
    text-decoration: none;
  }
  .faire :global(.tache:hover) {
    border-color: #ffcf7a;
    background: rgba(30, 24, 12, 0.92);
  }
  .faire :global(.tache b) {
    grid-column: 1;
    font-weight: 600;
    font-size: 15px;
    color: #fff;
  }
  .faire :global(.tache span) {
    grid-column: 1;
  }
  .faire :global(.tache svg) {
    grid-column: 2;
    grid-row: 1 / span 2;
  }
  .onglets-preums {
    display: flex;
    gap: 8px;
    /* La marge du titre, comme les autres services. */
    margin: 0 14px 14px 18px;
  }
  .onglets-preums button {
    padding: 8px 14px;
    font: 700 12px/1 var(--corps);
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: #c9d6ea;
    background: rgba(4, 10, 22, 0.6);
    border: 1px solid rgba(255, 255, 255, 0.14);
    cursor: pointer;
  }
  .onglets-preums button.choisi {
    color: #b48cff;
    border-color: #b48cff;
  }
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
    display: flex;
    align-items: center;
    gap: 9px;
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
  /* L'image suit la hauteur du bandeau, elle ne la fixe pas. */
  .cartes :global(.institution:last-child:nth-child(4n + 1) .image img) {
    position: absolute;
    inset: 0;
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
  @media (max-width: 900px) {
    /* D1432 (M16) : deux institutions par rangée ; les comptes à rebours sont dans « À faire ici » et sur leurs pages. */
    .cartes,
    :global(.etroit) .cartes {
      grid-template-columns: repeat(2, minmax(0, 1fr));
      gap: 10px;
    }
    .chiffres {
      display: none;
    }
    .surtitre {
      font-size: 12px;
      letter-spacing: 1.5px;
    }
    .faire li {
      flex: 1 1 100%;
    }
    .onglets-cap .onglet,
    .onglets-cap :global(.onglet),
    .onglets-preums button {
      display: inline-flex;
      align-items: center;
      min-height: 44px;
      box-sizing: border-box;
    }
    .onglets-preums {
      margin-inline: 12px;
    }
    .onglets-preums button {
      flex: 1;
      justify-content: center;
    }
    .bas {
      padding: 9px 10px 11px;
    }
    .nom {
      font-size: 15px;
      overflow-wrap: anywhere;
    }
  }
</style>
