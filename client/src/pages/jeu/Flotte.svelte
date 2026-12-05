<script lang="ts">
  // La page d'une flotte (maquettes Vehicule et MobileVehicule, D545) : le véhicule ouvert et ses
  // équipements, ce que fait la flotte, sa composition. Emplacement libre : on y choisit un ou
  // plusieurs véhicules actifs du Spatioport.
  import { agir, fiche as ficheObjet, jeu, lot, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { coordonnees } from '../../lib/carte';
  import { CHEMIN_PLANETE, CHEMIN_RESUME, cheminFlotte } from '../../lib/ecrans';
  import {
    apports,
    avancee,
    caracteristiques,
    contenuKg,
    destination,
    estA,
    ficheEquipement,
    ficheVaisseau,
    manquants,
    masseFlotte,
    melangePossible,
    nomFlotte,
    nomLieu,
    placeDe,
    rangementDe,
    soute,
    souteMax,
  } from '../../lib/flottes';
  import { mw, nombre, poids, rebours, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { dessinObjet, SIGNES } from '../../lib/icones';
  import { IMAGES, photoObjet } from '../../lib/images';
  import { ui } from '../../lib/interface.svelte';
  import Lien from '../../lib/Lien.svelte';
  import Repere from '../../lib/Repere.svelte';
  import { montre, pret, TUTO, visio } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Ordres from './Ordres.svelte';

  let { vue, numero }: { vue: VueBase; numero: number } = $props();

  const t = textes.jeu.flotte;
  const tv = textes.jeu.vehicule;
  const types: Record<string, string> = tv.types;
  const annonces: Record<string, { titre: string }> = textes.jeu.missions;
  const base = jeu.catalogue!.carte.base;
  const etape = $derived(vue.etat.tutoriel);
  const libre = $derived(etape >= TUTO.LIBRE);

  const flotte = $derived.by(() => {
    const trouvee = vue.etat.flottes[numero];
    return trouvee && trouvee.vaisseaux.length > 0 ? trouvee : null;
  });
  const nom = $derived(nomFlotte(vue, numero));
  const but = $derived(flotte ? destination(flotte) : null);
  const aLaBase = $derived(flotte !== null && estA(flotte, base));
  const reste = $derived(flotte?.trajet ? Math.max(0, flotte.trajet.arrivee - vue.maintenant) : 0);
  /** À l'étape du déchargement, la flotte n'est peut-être pas encore rentrée. */
  const attendRetour = $derived(etape === TUTO.DECHARGER && flotte?.trajet != null);
  const emplacements = $derived(Math.max(1, vue.places.flottes));
  $effect(() => {
    ui.flotte = numero;
  });
  // Ce que l'IA encadre vient sous les yeux, même si la page était descendue.
  let page = $state<HTMLElement | null>(null);
  $effect(() => {
    const geste = pret() && (etape === TUTO.MONTER || (etape === TUTO.DECHARGER && aLaBase));
    if (visio.file[0]?.montre === undefined && !geste) return;
    page?.querySelector(geste ? '.equipements .clignote' : '.encadre')?.scrollIntoView({ block: 'center', behavior: 'smooth' });
  });

  // --- Le véhicule ouvert ------------------------------------------------------------------------
  let ouvert = $state(0);
  const rang = $derived(Math.min(ouvert, Math.max(0, (flotte?.vaisseaux.length ?? 1) - 1)));
  const vehicule = $derived(flotte?.vaisseaux[rang] ?? null);
  const c = $derived(vehicule ? caracteristiques(vehicule) : null);
  const manque = $derived(vehicule ? manquants(vehicule) : []);
  const etat = $derived(vehicule && c ? Math.max(0, c.capacite - vehicule.degats_pct) : 0);
  const place = $derived(flotte ? (soute(flotte) / Math.max(1, souteMax(flotte))) * 100 : 0);
  const ratio = (a: number, b: number) => (b > 0 ? (a / b) * 100 : a > 0 ? 100 : 0);
  const masse = $derived(flotte ? masseFlotte(flotte) : { masse: 0, portance: 0 });

  function monter(objet: string) {
    const dans = vehicule && !ficheEquipement(objet) ? rangementDe(vehicule, objet) : null;
    const message = dans
      ? remplir(tv.range, { nom: nomObjet(objet), dans: nomObjet(dans) })
      : remplir(tv.monte, { nom: nomObjet(objet) });
    void agir({ type: 'monter_equipement', flotte: numero, position: rang, objet }, message);
  }
  /** Vrai si cette pièce de la soute s'installe dans le véhicule ouvert : un équipement qu'il n'a
   *  pas, ou ce qui se range dans l'un de ses équipements (D546). */
  function installable(objet: string): boolean {
    if (vehicule === null || flotte?.trajet !== null) return false;
    if (ficheEquipement(objet)) return !vehicule.equipements.includes(objet);
    return rangementDe(vehicule, objet) !== null;
  }
  function sortir(equipement: string, objet: string) {
    void agir(
      { type: 'retirer_contenu', flotte: numero, position: rang, equipement, objet },
      remplir(tv.demonte, { nom: nomObjet(objet) }),
    );
  }

  // --- La composition ----------------------------------------------------------------------------
  let choisis = $state<number[]>([]);
  let ajout = $state(false);
  const modeles = $derived(choisis.flatMap((i) => vue.etat.hangar[i]?.modele ?? []));
  function basculer(position: number) {
    choisis = choisis.includes(position) ? choisis.filter((p) => p !== position) : [...choisis, position];
  }
  /** Faux si ce véhicule ne peut pas rejoindre ceux déjà choisis (terre et air). */
  function compatible(position: number): boolean {
    if (choisis.includes(position)) return true;
    const deja = (flotte?.vaisseaux ?? []).map((v) => v.modele);
    return melangePossible([...deja, ...modeles, vue.etat.hangar[position].modele]);
  }
  async function former() {
    // Du dernier au premier : en sortir un ne décale pas ceux qui restent.
    const positions = [...choisis].sort((a, b) => b - a);
    const noms = modeles.map(nomObjet).join(' + ');
    const actions = positions.map((position) => ({ type: 'former_flotte' as const, flotte: numero, position }));
    if (await agir(lot(actions), remplir(t.formee, { nom: noms }))) {
      choisis = [];
      ajout = false;
    }
  }
</script>

{#snippet image(objet: string, taille: number)}
  {@const dessin = dessinObjet(objet, ficheObjet(objet)?.categorie ?? '')}
  {#if photoObjet(objet)}
    <img src={photoObjet(objet)} alt="" />
  {:else}
    <Icone trace={dessin.trace} couleur={dessin.couleur} {taille} />
  {/if}
{/snippet}

{#snippet jauge(libelle: string, valeur: string, pct: number, couleur = '#43d1ff')}
  <div class="jauge">
    <p><span>{libelle}</span><b>{valeur}</b></p>
    <span class="fil"><span style:width="{Math.min(100, pct)}%" style:background={couleur}></span></span>
  </div>
{/snippet}

{#snippet hangar()}
  <section class="carte">
    <h3>{t.hangar}</h3>
    <ul class="parc">
      {#each vue.etat.hangar as v, position (position)}
        {@const pris = choisis.includes(position)}
        <li>
          <button
            class="appareil"
            class:pris
            class:carcasse={manquants(v).length > 0}
            class:clignote={etape === TUTO.FORMER_FLOTTE && pret() && choisis.length === 0}
            aria-pressed={pris}
            disabled={jeu.occupe || (!libre && etape !== TUTO.FORMER_FLOTTE) || !compatible(position)}
            onclick={() => basculer(position)}
          >
            {@render image(v.modele, 60)}
            <span class="pied">
              <b>{nomObjet(v.modele)}</b>
              <span>{manquants(v).length > 0 ? tv.carcasse : types[ficheVaisseau(v.modele)?.domaine ?? 'terre']}</span>
            </span>
            <span class="coche"><Icone trace={pris ? 'M5 12l5 5 9-10' : SIGNES.plus} taille={16} /></span>
          </button>
        </li>
      {:else}
        <li class="note">{t.aucun}</li>
      {/each}
    </ul>
    <p class="note">{t.regle}</p>
    {#if vue.etat.hangar.length > 0}
      <button
        class="btn plein"
        class:clignote={etape === TUTO.FORMER_FLOTTE && choisis.length > 0}
        disabled={jeu.occupe || choisis.length === 0}
        onclick={former}
      >
        {flotte ? t.ajouter : choisis.length > 1 ? remplir(t.former_n, { n: choisis.length }) : t.former}
      </button>
    {/if}
  </section>
{/snippet}

<div class="page-flotte" bind:this={page} class:etroit={ui.etroit}>
  {#if ui.etroit}
    <nav class="onglets" aria-label={textes.jeu.cadre.lieux}>
      <Lien vers={CHEMIN_RESUME} classe="onglet">{textes.jeu.cadre.base}</Lien>
      {#each { length: emplacements }, n (n)}
        <Lien vers={cheminFlotte(n)} classe={n === numero ? 'onglet actif' : 'onglet'}>{nomFlotte(vue, n)}</Lien>
      {/each}
    </nav>
  {/if}

  {#if flotte === null || vehicule === null || c === null}
    <section class="carte vide">
      <h1>{nom}</h1>
      <p class="note">{t.libre} · {t.libre_aide}</p>
    </section>
    {@render hangar()}
  {:else}
    <!-- La fiche du véhicule : ses chiffres, ce qu'il consomme, son état. -->
    <section class="hero">
      <div class="photo" class:carcasse={manque.length > 0}>
        {@render image(vehicule.modele, 180)}
        {#if manque.length > 0}<span class="etiquette">{tv.carcasse}</span>{/if}
      </div>
      <div class="identite">
        <h1 class:encadre={montre('vehicule:nom')}>{nom}</h1>
        <dl>
          <div class:encadre={montre('vehicule:niveau')}><dt>{tv.niveau}</dt><dd>{c.niveau}</dd></div>
          <div class="vert" class:encadre={montre('vehicule:combat')}><dt>{tv.puissance}</dt><dd>{nombre(c.puissance)}</dd></div>
          <div class="vert" class:encadre={montre('vehicule:combat')}><dt>{tv.blindage}</dt><dd>{nombre(c.blindage)}</dd></div>
          <div class="vert"><dt>{tv.vitesse}</dt><dd>{remplir(t.kmh, { n: nombre(c.vitesse) })}</dd></div>
          <div><dt>{tv.type}</dt><dd>{types[ficheVaisseau(vehicule.modele)?.domaine ?? 'terre']}</dd></div>
          <div><dt>{tv.position}</dt><dd>{coordonnees(placeDe(flotte, vue.maintenant), 1)}</dd></div>
        </dl>
      </div>
      <div class="mesures">
        <div class:encadre={montre('vehicule:usage')}>
          <h3>{tv.usage}</h3>
          {@render jauge(tv.energie, `${nombre(c.mw, 1)} / ${mw(c.mwFourni)}`, ratio(c.mw, c.mwFourni))}
          {@render jauge(tv.taches, `${c.cpu} / ${c.cpuFourni}`, ratio(c.cpu, c.cpuFourni))}
          {@render jauge(tv.stock, `${nombre(soute(flotte))} / ${poids(souteMax(flotte))}`, place)}
          <div class:encadre={montre('vehicule:masse')}>
            {@render jauge(
              tv.masse,
              `${poids(masse.masse)} / ${poids(masse.portance)}`,
              ratio(masse.masse, masse.portance),
              masse.masse > masse.portance ? '#ff6b6b' : '#43d1ff',
            )}
          </div>
        </div>
        <div class:encadre={montre('vehicule:etat')}>
          <h3>{tv.etat} <b class="global" class:bas={etat < 100}>{nombre(etat)} %</b></h3>
          {@render jauge(tv.capacite, `${nombre(c.capacite)} %`, c.capacite, etat < 100 ? '#ffb547' : '#5fe0a0')}
          {@render jauge(tv.degats, `${nombre(vehicule.degats_pct)} %`, vehicule.degats_pct, '#ff6b6b')}
        </div>
      </div>
    </section>

    <section class="carte route" class:roule={but !== null}>
      <p class="ordre">
        <span class="point"></span>
        {#if but && flotte.trajet}
          {remplir(t.en_route, { lieu: nomLieu(vue, but) })}
          {#if flotte.trajet.barrage === null}<b>{rebours(reste)}</b>{/if}
        {:else}
          {remplir(t.a_larret, { lieu: nomLieu(vue, flotte.position) })}
        {/if}
      </p>
      {#if flotte.trajet}
        <span class="fil"><span style:width="{avancee(flotte.trajet, vue.maintenant) * 100}%"></span></span>
      {/if}
      <div class="boutons">
        <Lien vers={CHEMIN_PLANETE} classe="btn sm">{t.carte}</Lien>
        {#if flotte.trajet && (libre || etape === TUTO.ARRETER)}
          <button
            class="btn sm"
            class:clignote={etape === TUTO.ARRETER && pret()}
            disabled={jeu.occupe}
            onclick={() => void agir({ type: 'arreter', flotte: numero })}
          >
            {t.arreter}
          </button>
        {/if}
        {#if libre && !aLaBase}
          <button
            class="btn sm"
            disabled={jeu.occupe}
            onclick={() => void agir({ type: 'deplacer', flotte: numero, x: base[0], y: base[1] })}
          >
            {t.rentrer}
          </button>
        {/if}
      </div>
    </section>

    <!-- La composition : un clic ouvre un véhicule ; on en ajoute quand la flotte est à la base. -->
    {#if libre || flotte.vaisseaux.length > 1}
      <section class="carte">
        <h3>{t.composition} · {flotte.vaisseaux.length}</h3>
        <ul class="parc">
          {#each flotte.vaisseaux as v, position (position)}
            <li>
              <button class="appareil" class:pris={position === rang} class:carcasse={manquants(v).length > 0} aria-pressed={position === rang} onclick={() => (ouvert = position)}>
                {@render image(v.modele, 60)}
                <span class="pied"><b>{nomObjet(v.modele)}</b><span>{tv.niveau} {caracteristiques(v).niveau}</span></span>
              </button>
            </li>
          {/each}
          {#if aLaBase && libre}
            <li>
              <button class="appareil ajout" aria-expanded={ajout} onclick={() => (ajout = !ajout)}>
                <Icone trace={SIGNES.plus} taille={26} />
                {t.place}
              </button>
            </li>
          {/if}
        </ul>
        {#if aLaBase && libre}
          <button
            class="btn sm ghost"
            disabled={jeu.occupe}
            onclick={() =>
              void agir(
                { type: 'rendre_vaisseau', flotte: numero, position: rang },
                remplir(t.rendu, { nom: nomObjet(vehicule.modele) }),
              )}
          >
            {t.rendre} · {nomObjet(vehicule.modele)}
          </button>
        {/if}
      </section>
      {#if ajout && aLaBase}{@render hangar()}{/if}
    {/if}

    <!-- Les équipements : un véhicule en est fait comme une base est faite de bâtiments. -->
    <section class="equipements" class:encadre={montre('vehicule:equipements')}>
      <h3>{tv.equipements}</h3>
      {#each vehicule.equipements as id (id)}
        {@const e = ficheEquipement(id)}
        {#if e}
          {@const a = apports(vehicule, id)}
          {@const kg = contenuKg(vehicule, id)}
          <article>
            <span class="vue">{@render image(id, 40)}</span>
            <div class="nom"><b>{nomObjet(id)}</b><span>{tv.niveau} {e.niveau}</span></div>
            <div class="apports">
              {#if a.mw > 0}<span class="ok">{remplir(tv.fournit, { v: mw(a.mw) })}</span>{/if}
              {#if a.cpu > 0}<span class="ok">{remplir(tv.fournit, { v: `${a.cpu} CPU` })}</span>{/if}
              {#if a.portance > 0}<span class="ok">{remplir(tv.souleve, { v: poids(a.portance) })}</span>{/if}
              {#if a.puissance > 0}<span class="ok">{remplir(tv.puissance_de, { v: nombre(a.puissance) })}</span>{/if}
              {#if e.vitesse_kmh > 0}<span class="ok">{remplir(t.kmh, { n: nombre(e.vitesse_kmh) })}</span>{/if}
              {#if e.mw > 0}<span>{remplir(tv.prend, { v: mw(e.mw) })}</span>{/if}
              {#if e.cpu > 0}<span>{remplir(tv.prend, { v: `${e.cpu} CPU` })}</span>{/if}
            </div>
            <!-- Son stockage : ce qui le fait marcher (D546). -->
            <div class="stock" class:encadre={montre('vehicule:stockage') && id === 'veh_poste'}>
              {@render jauge(tv.stockage, `${nombre(kg)} / ${poids(e.stockage_kg)}`, ratio(kg, e.stockage_kg))}
              <div class="dedans">
                {#each Object.entries(vehicule.contenus[id] ?? {}) as [objet, q] (objet)}
                  <button
                    class="tuile petite"
                    disabled={!libre || flotte.trajet !== null || jeu.occupe}
                    title={libre ? remplir(tv.sortir, { nom: nomObjet(objet) }) : nomObjet(objet)}
                    onclick={() => sortir(id, objet)}
                  >
                    <span class="mini">{@render image(objet, 22)}</span>
                    <span><b>{nomObjet(objet)}</b><small>{quantiteCourte(objet, q ?? 0)}</small></span>
                  </button>
                {:else}
                  <span class="note">{remplir(tv.attend, { liste: e.accepte.slice(0, 2).map(nomObjet).join(', ').toLowerCase() })}</span>
                {/each}
              </div>
            </div>
            {#if libre && flotte.trajet === null}
              <button
                class="btn sm ghost"
                disabled={jeu.occupe}
                onclick={() =>
                  void agir(
                    { type: 'demonter_equipement', flotte: numero, position: rang, objet: id },
                    remplir(tv.demonte, { nom: nomObjet(id) }),
                  )}
              >
                {tv.demonter}
              </button>
            {/if}
          </article>
        {/if}
      {/each}

      <article class="soute">
        <span class="vue"><img src={IMAGES.soute} alt="" /></span>
        <div class="nom">
          <b>{tv.soute}</b>
          <span>{tv.niveau} 1 · {nombre(soute(flotte))} / {poids(souteMax(flotte))}</span>
        </div>
        <div class="contenu">
          {#if flotte.mission}
            <span class="tuile">
              <span class="mini"><Repere couche="mission" /></span>
              <span><b>{annonces[flotte.mission].titre}</b></span>
            </span>
          {/if}
          {#each Object.entries(flotte.soute) as [objet, quantite] (objet)}
            <button
              class="tuile"
              class:clignote={etape === TUTO.MONTER && pret() && installable(objet)}
              disabled={!installable(objet) || jeu.occupe}
              title={installable(objet) ? remplir(tv.installer, { nom: nomObjet(objet) }) : nomObjet(objet)}
              onclick={() => monter(objet)}
            >
              <span class="mini">{@render image(objet, 26)}</span>
              <span><b>{nomObjet(objet)}</b><small>{quantiteCourte(objet, quantite ?? 0)}</small></span>
            </button>
          {/each}
          {#if !flotte.mission && Object.keys(flotte.soute).length === 0}<span class="note">{tv.vide}</span>{/if}
          {#if flotte.vaisseaux.length > 1}<span class="note">{tv.soute_flotte}</span>{/if}
        </div>
        {#if attendRetour}<p class="note">{remplir(t.attend_retour, { temps: rebours(reste) })}</p>{/if}
        <div class="ordres"><Ordres {vue} {numero} /></div>
      </article>

      {#each manque as id (id)}
        <article class="absent">
          <span class="vue">{@render image(id, 40)}</span>
          <div class="nom"><b>{nomObjet(id)}</b><span>{tv.manque}</span></div>
          {#if installable(id) && flotte.soute[id]}
            <button class="btn sm" disabled={jeu.occupe} onclick={() => monter(id)}>{textes.jeu.fiche.installer}</button>
          {:else}
            <p class="note">{tv.manque_quai}</p>
          {/if}
        </article>
      {/each}
      <p class="note">{tv.bientot}</p>
    </section>
  {/if}
</div>

<style>
  .page-flotte {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 22px 18px 28px;
  }
  .page-flotte.etroit {
    padding: 8px 10px 16px;
    gap: 10px;
  }
  .carte,
  .hero {
    background: rgba(4, 10, 22, 0.78);
    border: 1px solid rgba(120, 190, 255, 0.14);
  }
  .carte {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 10px;
    padding: 12px 14px;
  }
  .carte.vide {
    border: 1px dashed rgba(67, 209, 255, 0.45);
  }
  h1 {
    justify-self: start;
    font-size: clamp(22px, 3vw, 30px);
    line-height: 1.1;
    letter-spacing: 4px;
  }
  h3 {
    font: 700 12px var(--titre);
    letter-spacing: 3px;
    color: #8fb0d3;
    text-transform: uppercase;
  }

  /* --- La fiche --- */
  .hero {
    display: grid;
    grid-template-columns: minmax(220px, 1.15fr) minmax(210px, 1fr) minmax(210px, 1fr);
  }
  @container (max-width: 760px) {
    .hero {
      grid-template-columns: 1fr 1fr;
    }
    .photo {
      grid-column: 1 / -1;
      max-height: 210px;
    }
  }
  .page-flotte {
    container-type: inline-size;
  }
  .photo {
    position: relative;
    display: grid;
    place-items: center;
    min-height: 190px;
    overflow: hidden;
    background: #02060e;
  }
  .photo img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .carcasse img {
    filter: grayscale(0.85) brightness(0.6);
  }
  .etiquette {
    position: absolute;
    left: 10px;
    top: 10px;
    padding: 3px 10px;
    background: #ffb547;
    color: #1c1002;
    font: 700 12px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
  }
  .identite,
  .mesures {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 14px;
    min-width: 0;
  }
  .identite {
    align-items: flex-start;
  }
  dl {
    align-self: stretch;
    margin: 0;
  }
  dl div {
    display: flex;
    justify-content: space-between;
    gap: 10px;
    padding: 4px 0;
    border-bottom: 1px solid rgba(120, 190, 255, 0.1);
    font-size: 14px;
  }
  dt {
    color: #9db6d8;
  }
  dd {
    margin: 0;
    color: #e8f3ff;
    font-weight: 600;
    text-align: right;
  }
  .vert dt {
    color: #5fe0a0;
  }
  .mesures > div {
    display: flex;
    flex-direction: column;
    gap: 7px;
  }
  .global {
    margin-left: 8px;
    font-size: 18px;
    letter-spacing: 0;
    color: #5fe0a0;
  }
  .global.bas {
    color: #ffb547;
  }
  .jauge p {
    display: flex;
    justify-content: space-between;
    font: 12px var(--mono);
    color: #9db6d8;
  }
  .jauge b {
    font-weight: 400;
    color: #e8f3ff;
  }
  .fil {
    display: block;
    height: 6px;
    background: rgba(120, 190, 255, 0.14);
  }
  .fil span {
    display: block;
    height: 100%;
    background: #43d1ff;
    transition: width 0.6s;
  }

  /* --- Le trajet --- */
  .route {
    flex-direction: row;
    flex-wrap: wrap;
    align-items: center;
  }
  .route.roule {
    border-color: rgba(67, 209, 255, 0.45);
  }
  .route .fil {
    flex: 1 1 120px;
  }
  .ordre {
    display: flex;
    align-items: center;
    gap: 8px;
    font: 14px var(--mono);
    color: #c9dbef;
  }
  .roule .ordre {
    color: #43d1ff;
  }
  .point {
    width: 7px;
    height: 7px;
    background: currentColor;
  }
  .boutons {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-left: auto;
  }

  /* --- Les véhicules --- */
  .parc {
    align-self: stretch;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 8px;
  }
  .appareil {
    position: relative;
    display: grid;
    place-items: center;
    width: 100%;
    height: 104px;
    overflow: hidden;
    border: 1px solid rgba(120, 190, 255, 0.25);
    background: rgba(2, 6, 14, 0.8);
    color: #c9dbef;
    cursor: pointer;
  }
  .appareil:hover:not(:disabled),
  .appareil.pris {
    border-color: #43d1ff;
    box-shadow: inset 0 0 0 1px #43d1ff;
  }
  .appareil:disabled {
    opacity: 0.45;
  }
  .appareil img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .pied {
    position: absolute;
    inset: auto 0 0;
    display: flex;
    justify-content: space-between;
    gap: 8px;
    padding: 5px 8px;
    background: rgba(2, 6, 14, 0.86);
    font-size: 12px;
  }
  .pied b {
    color: #e8f3ff;
  }
  .coche {
    position: absolute;
    right: 6px;
    top: 6px;
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    border: 1px solid #43d1ff;
    background: rgba(2, 6, 14, 0.85);
    color: #43d1ff;
  }
  .pris .coche {
    background: #43d1ff;
    color: #03101c;
  }
  .ajout {
    align-content: center;
    gap: 6px;
    border-style: dashed;
    font-size: 13px;
  }

  /* --- Les équipements --- */
  .equipements {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  article {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 16px;
    padding: 0 14px 0 0;
    background: rgba(4, 10, 22, 0.82);
    border: 1px solid rgba(120, 190, 255, 0.16);
  }
  .vue {
    flex: none;
    display: grid;
    place-items: center;
    width: 132px;
    height: 78px;
    overflow: hidden;
    background: #02060e;
  }
  .etroit .vue {
    width: 88px;
    height: 64px;
  }
  .vue img,
  .mini img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .nom {
    flex: 0 1 190px;
    display: flex;
    flex-direction: column;
    font: 12px var(--mono);
    color: #7fe8ff;
  }
  .nom b {
    font: 700 16px var(--titre);
    letter-spacing: 1px;
    color: #e8f3ff;
  }
  .apports {
    flex: 1 1 160px;
    display: flex;
    flex-wrap: wrap;
    gap: 2px 14px;
    padding: 4px 0;
    font-size: 13px;
    color: #c9dbef;
  }
  .ok {
    color: #5fe0a0;
  }
  .etroit .apports,
  .etroit .contenu {
    padding-left: 10px;
  }
  .stock {
    flex: 1 1 220px;
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 6px 0;
  }
  .dedans {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .tuile.petite {
    min-height: 38px;
  }
  .tuile.petite .mini {
    width: 36px;
    height: 30px;
  }
  .contenu {
    flex: 1 1 200px;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    padding: 8px 0;
  }
  .tuile {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 48px;
    padding: 3px 12px 3px 3px;
    border: 1px solid rgba(67, 209, 255, 0.4);
    background: rgba(67, 209, 255, 0.07);
    color: #e8f3ff;
    font-size: 13px;
    text-align: left;
  }
  button.tuile:not(:disabled) {
    cursor: pointer;
  }
  .tuile b {
    display: block;
  }
  small {
    font: 12px var(--mono);
    color: #7fe8ff;
  }
  .mini {
    display: grid;
    place-items: center;
    width: 50px;
    height: 40px;
    overflow: hidden;
  }
  .ordres:empty {
    display: none;
  }
  .ordres {
    padding: 8px 0;
  }
  .absent {
    border: 1px dashed rgba(255, 181, 71, 0.6);
    background: rgba(4, 10, 22, 0.6);
  }
  .absent img {
    filter: grayscale(1) brightness(0.45);
  }
  .absent .nom {
    color: #ffb547;
  }

  .onglets {
    display: flex;
    gap: 8px;
  }
  .onglets :global(.onglet) {
    flex: 1;
    display: grid;
    place-items: center;
    height: 44px;
    border: 1px solid rgba(120, 190, 255, 0.2);
    background: rgba(4, 10, 22, 0.7);
    color: #c9dbef;
    font: 700 12px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
  }
  .onglets :global(.onglet.actif) {
    border-color: #43d1ff;
    color: #e8f3ff;
  }
</style>
