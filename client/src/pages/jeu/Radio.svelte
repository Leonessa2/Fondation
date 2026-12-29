<script lang="ts">
  import { untrack } from 'svelte';
  // Le Canal Radio (maquette CanalRadio) : le journal de la base, noté par le moteur même hors
  // connexion (D610), ce que le joueur a fait pendant la session, et le tchat des colons de la planète
  // (D806), relu toutes les 10 s tant que le canal est ouvert. Filtres Tous / Tchat / Base / Planète de
  // la maquette. Pas de sourdine de l'Ambassade : la politique passe par les votes (D806).
  import { annoncer, contenuCargo, fiche, jeu, marquerLu, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { lire, type Ligne } from '../../lib/journal';
  import { api, ErreurApi, texteErreur } from '../../lib/api';
  import type { MessageTchat } from '../../types/MessageTchat';
  import { choisirFrequence, faireTaire, FREQUENCES, frequenceAOuvrir, marquerFrequenceLue, nouveaux, radio, recents, recevoirTchat, totalNouveaux } from '../../lib/radio.svelte';
  import Lien from '../../lib/Lien.svelte';
  import { de, nombre, poids, rebours, remplir } from '../../lib/format';
  import { cheminVue } from '../../lib/ecrans';
  import { nomCible, nomPetite, nomStructure, nomVille, villeDeCompagnie } from '../../lib/villes';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { suivreLien, ui } from '../../lib/interface.svelte';
  import { pret, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const compagnies: Record<string, { nom: string }> = textes.jeu.compagnies;
  const prixFormat = new Intl.NumberFormat('fr-FR', { maximumFractionDigits: 2 });
  const etape = $derived(vue.etat.tutoriel);
  const viser = $derived(etape === TUTO.OUVRIR_RADIO && pret());

  const t = textes.jeu.radio;
  const heure = new Intl.DateTimeFormat('fr-FR', { hour: '2-digit', minute: '2-digit' });
  const jour = new Intl.DateTimeFormat('fr-FR', { day: '2-digit', month: '2-digit' });
  /** L'heure d'un message ; un autre jour qu'aujourd'hui, la date avant (D610). */
  function quand(instant: number): string {
    const d = new Date(instant * 1000);
    const memeJour = jour.format(d) === jour.format(new Date(vue.maintenant * 1000));
    return memeJour ? heure.format(d) : `${jour.format(d)} ${heure.format(d)}`;
  }

  // L'IA montre d'abord la ligne de la commande : le canal ne se referme qu'ensuite (D538).
  const retenu = $derived(etape === TUTO.FERMER_RADIO && !pret());
  function fermer() {
    if (!retenu) ui.radio = false;
  }

  // Ce qui est affiché est lu.
  $effect(() => {
    // En jeu libre, les événements de la base se lisent dans l'Historique (D1432).
    if (ui.radio && !citoyen && jeu.non_lus > 0) marquerLu();
  });

  // Le tchat de la planète (D806), pour les citoyens (prise en main finie, comme le Parlement).
  const citoyen = $derived(etape >= TUTO.LIBRE);
  // D1432 : relu par `lib/radio.svelte.ts`, même radio fermée (la pastille).
  const tchat = $derived(radio.tchat);
  let saisie = $state('');
  let envoi = $state(false);
  let refus = $state('');
  const nNouveaux = $derived(citoyen ? totalNouveaux() : jeu.non_lus);
  const planetes: Record<string, string> = textes.jeu.planetes;
  const nomPlanete = $derived(planetes[vue.etat.planete] ?? vue.etat.planete);
  const erreurs: Record<string, string> = t.erreurs;
  const erreurTchat = (e: unknown) => (e instanceof ErreurApi ? erreurs[e.code] : undefined) ?? texteErreur(e);
  async function parler(e: SubmitEvent) {
    e.preventDefault();
    const texte = saisie.trim();
    if (!texte || envoi) return;
    envoi = true;
    refus = '';
    try {
      recevoirTchat(await api.parler(texte, onglet === 'ligue', onglet === 'prive' ? (ami ?? undefined) : undefined));
      saisie = '';
    } catch (err) {
      refus = erreurTchat(err);
    } finally {
      envoi = false;
    }
  }

  // D967 (Preda, 14/12) : en jeu libre, trois fréquences : la planète (son tchat), la ligue (son tchat, toutes
  // planètes), les infos (NNN, PNN, l'Effort, le Trésor, les vibrations). Les actions de la base passent dans le
  // Dossier militaire (Historique). Pendant la prise en main, le canal reste le journal de bord (l'IA s'en sert).
  type Groupe = 'tchat' | 'ligue' | 'prive' | 'base' | 'planete';
  const ONGLETS = FREQUENCES;
  type Onglet = (typeof ONGLETS)[number];
  const nomsOnglets: Record<Onglet, string> = t.onglets;
  let onglet = $state<Onglet>('planete');
  // D1432 : elle s'ouvre sur la fréquence qui a du nouveau, sinon sur la dernière écoutée.
  let ouverte = false;
  $effect(() => {
    if (ui.radio && !ouverte) untrack(() => (onglet = frequenceAOuvrir()));
    ouverte = ui.radio;
  });
  // D2051 : les messages privés, une conversation à la fois : la plus récente d'abord, ou celle qu'on vient d'ouvrir.
  const contacts = $derived([...new Set([...(ui.ecrire ? [ui.ecrire] : []), ...[...(tchat?.messages_prives ?? [])].reverse().map((m) => m.pseudo)])].filter((p) => p === ui.ecrire || !radio.tus.includes(p)));
  const ami = $derived(ui.ecrire ?? contacts[0] ?? null);
  $effect(() => {
    if (ui.ecrire !== null) untrack(() => choisirOnglet('prive'));
  });
  function choisirOnglet(o: Onglet) {
    onglet = o;
    choisirFrequence(o);
  }
  $effect(() => {
    if (ui.radio && radio.visible && citoyen && radio.tchat) marquerFrequenceLue(onglet);
  });
  let liste = $state<HTMLElement | null>(null);
  const enBas = $derived(citoyen);
  let colle = true;
  $effect(() => {
    void fil;
    void onglet;
    if (enBas && colle && liste) liste.scrollTop = liste.scrollHeight;
  });
  /** Les longues annonces dépliées. */
  let deplies = $state<string[]>([]);
  /** Le colon touché : le citer ou le faire taire. */
  let vise = $state<number | null>(null);
  let champ = $state<HTMLInputElement | null>(null);
  /** Le message qu'on s'apprête à signaler. */
  let aSignaler = $state<number | null>(null);
  let envoiSignal = $state(false);
  $effect(() => {
    if (vise === null || vise !== aSignaler) aSignaler = null;
  });
  async function signaler(message: number) {
    envoiSignal = true;
    refus = '';
    try {
      await api.signaler({ message });
      vise = null;
      annoncer({ genre: 'succes', texte: t.signale });
    } catch (e) {
      refus = erreurTchat(e);
    } finally {
      envoiSignal = false;
    }
  }
  function citer(pseudo: string) {
    vise = null;
    saisie = `@${pseudo} ${saisie}`;
    champ?.focus();
  }
  let pres = $state(false);
  /** « Près de ma base » : 50 km. */
  const PRES_U = 500;
  const longue = (l: LigneRadio) => l.groupe === 'planete' && l.texte.length > 110;
  const cleLigne = (l: LigneRadio) => `${l.instant}:${l.source}:${l.texte.length}`;
  /** Les mêmes annonces, à leurs chiffres près. */
  const modele = (l: LigneRadio) => `${l.source}|${l.texte.replace(/[\d\s.,]+/g, '')}`;
  /** « NNN » n'est écrit qu'une fois. */
  const sansSource = (l: LigneRadio) => (l.source && l.texte.toUpperCase().startsWith(`${l.source.toUpperCase()} :`) ? l.texte.slice(l.source.length + 2).trim() : l.texte);
  const ligues: Record<string, { nom: string }> = textes.jeu.ligues.liste;
  const nomLigue = $derived(tchat?.ligue ? (ligues[tchat.ligue]?.nom ?? tchat.ligue) : '');
  const tj = textes.jeu.journal;
  const PLANETE = new Set([tj.saison, tj.effort, textes.jeu.parlement.tresor, tj.blackout_source].map((x) => x.toUpperCase()));
  type LigneRadio = Ligne & { groupe: Groupe; message?: MessageTchat; fois?: number };

  /** Le journal du moteur, celui de la session et le tchat, du plus récent au plus ancien. */
  const fil = $derived.by((): LigneRadio[] => {
    const base = (vue.etat.journal ?? []).map((m): LigneRadio => {
      const l = lire(vue, m);
      return { ...l, groupe: PLANETE.has(l.source) ? 'planete' : 'base' };
    });
    const session = jeu.journal.map((m): LigneRadio => ({
      instant: m.instant,
      source: '',
      ton: m.genre === 'erreur' ? 'alerte' : 'ok',
      texte: m.texte,
      groupe: 'base',
    }));
    const entendu = (m: MessageTchat) => m.moi || !radio.tus.includes(m.pseudo);
    const paroles = (tchat?.messages ?? []).filter(entendu).map((m): LigneRadio => ({
      instant: m.instant,
      source: m.pseudo,
      ton: 'ok',
      texte: m.texte,
      groupe: 'tchat',
      message: m,
    }));
    const parolesLigue = (tchat?.messages_ligue ?? []).filter(entendu).map((m): LigneRadio => ({
      instant: m.instant,
      source: m.pseudo,
      ton: 'ok',
      texte: m.texte,
      groupe: 'ligue',
      message: m,
    }));
    const prives = (tchat?.messages_prives ?? []).filter((m) => m.pseudo === ami).map((m): LigneRadio => ({
      instant: m.instant,
      source: m.moi ? t.moi : m.pseudo,
      ton: 'ok',
      texte: m.texte,
      groupe: 'prive',
      message: { ...m, base: '' },
    }));
    // D817 : les nouvelles de PNN (Preda Network News) : les attaques venues d'une autre planète.
    const nouvelles = (tchat?.nouvelles ?? []).map((n): LigneRadio => ({
      instant: n.instant,
      source: n.genre === 'bulletin' ? t.gouvernement : t.pnn,
      ton: n.genre === 'bulletin' || n.genre === 'faillite' ? 'info' : n.genre === 'rachat' ? 'ok' : n.genre === 'defense' || n.genre === 'reprise' || (n.genre === 'operation_reussie' && n.origine === jeu.planete) || (n.genre === 'operation_tenue' && n.defenseur === jeu.planete) ? 'ok' : 'alerte',
      texte:
        // D1179 (G7) : un bulletin du Gouvernement de la planète.
        n.genre === 'bulletin'
          ? n.cible ?? ''
          : n.genre === 'sabotage' && n.cible
          ? remplir(t.pnn_sabotage_structure, { de_planete: de(planetes[n.origine] ?? n.origine), pillard: n.pillard, cible: nomStructure(n.cible, jeu.planete), pct: n.etat_pct ?? 0 })
          : n.genre === 'defense' || n.genre === 'reprise'
          ? remplir(n.genre === 'reprise' ? t.pnn_reprise : t.pnn_defense, { de_planete: de(planetes[n.origine] ?? n.origine), pillard: n.pillard, cible: nomCible(n.cible ?? '', jeu.planete), defenseur: n.defenseur ?? '' })
          : n.genre === 'operation_reussie' || n.genre === 'operation_tenue'
          ? remplir(n.genre === 'operation_reussie' ? t.pnn_operation_reussie : t.pnn_operation_tenue, { attaquante: planetes[n.origine] ?? n.origine, visee: planetes[n.defenseur ?? ''] ?? '', cible: nomStructure(n.cible ?? '', n.defenseur) })
          : n.genre === 'missiles'
          ? remplir(t.pnn_missiles, { de_planete: de(planetes[n.origine] ?? n.origine), pillard: n.pillard, cible: nomStructure(n.cible ?? '', jeu.planete) })
          : n.genre === 'rachat' || n.genre === 'faillite'
          ? remplir(n.genre === 'rachat' ? t.pnn_rachat : t.pnn_faillite, { nom: nomPetite(n.cible ?? '') ?? '', ville: nomVille(villeDeCompagnie(n.cible ?? '')) })
          : n.genre === 'bastion_tombe'
          ? remplir(t.pnn_bastion, { cible: n.cible ?? '' })
          : n.genre === 'structure_prise'
          ? remplir(t.pnn_structure_prise, { de_planete: de(planetes[n.origine] ?? n.origine), cible: nomStructure(n.cible ?? '', jeu.planete) })
          : n.genre === 'structure_reprise'
          ? remplir(t.pnn_structure_reprise, { cible: nomStructure(n.cible ?? '', jeu.planete) })
          : n.genre === 'planete_perdue'
          ? remplir(t.pnn_planete_perdue, { planete: planetes[n.cible ?? ''] ?? n.cible ?? '' })
          : n.genre === 'predamillion'
          ? remplir(n.pillard ? t.pnn_predamillion_gagne : t.pnn_predamillion, { numeros: n.cible ?? '', tx: nombre(Number(n.origine) || 0), noms: n.pillard })
          : n.genre === 'invasion'
          ? remplir(t.pnn_invasion, { de_planete: de(planetes[n.origine] ?? n.origine) })
          : n.genre === 'sabotage'
          ? remplir(t.pnn_sabotage, { de_planete: de(planetes[n.origine] ?? n.origine), pillard: n.pillard, n: (n.superviseur ?? 0) + 1, pct: n.etat_pct ?? 0 })
          : remplir(t.pnn_raid, { de_planete: de(planetes[n.origine] ?? n.origine), pillard: n.pillard, cible: n.cible ?? '' }),
      lien: { chemin: cheminVue('planete', { genre: 'base' }), libelle: tj.carte },
      groupe: 'planete',
    }));
    // D828 : les vers des sables qui ont surgi près de la base, pour n'importe quel colon : on sent leurs
    // vibrations.
    const kmParU = jeu.catalogue?.flottes.regles.km_par_u ?? 1;
    const vers = (tchat?.vers ?? []).map((v): LigneRadio => ({
      instant: v.instant,
      source: t.vibrations,
      ton: 'alerte',
      texte: remplir(v.moi ? t.ver_moi : t.ver_proche, { km: nombre(v.distance_u * kmParU) }),
      lien: { chemin: cheminVue('planete', { genre: 'base' }), libelle: tj.carte },
      groupe: 'planete',
    }));
    const voulu: Groupe[] = !citoyen ? ['base', 'planete'] : onglet === 'planete' ? ['tchat'] : onglet === 'ligue' ? ['ligue'] : onglet === 'prive' ? ['prive'] : ['planete'];
    const triees = [...base, ...session, ...paroles, ...parolesLigue, ...prives, ...nouvelles, ...vers]
      .filter((l) => voulu.includes(l.groupe))
      .sort((a, b) => b.instant - a.instant);
    if (!citoyen) return recents(triees).slice(0, 80);
    // D1432 : ce qui se répète (la marée) tient en une ligne, la plus récente, avec le nombre de fois.
    const vues = new Map<string, LigneRadio>();
    const retenues: LigneRadio[] = [];
    for (const l of triees) {
      if (onglet === 'infos') {
        if (pres && !(l.source === t.vibrations || (l.point && Math.hypot(l.point[0] - vue.base[0], l.point[1] - vue.base[1]) <= PRES_U))) continue;
        const deja = vues.get(modele(l));
        if (deja) {
          deja.fois = (deja.fois ?? 1) + 1;
          continue;
        }
        vues.set(modele(l), l);
      }
      retenues.push(l);
      if (retenues.length >= 80) break;
    }
    return onglet === 'prive' ? retenues.reverse() : recents(retenues).reverse();
  });
</script>

{#if ui.radio}
  {#if ui.etroit}
    <button class="fond" aria-label={t.fermer} onclick={fermer}></button>
  {/if}
  <section class="radio" class:tiroir={ui.etroit} aria-label={t.titre}>
    <header>
      <h2>{t.titre}</h2>
      <span class="direct"><span class="point"></span>{t.direct}</span>
      <button
        class="replier"
        class:clignote={etape === TUTO.FERMER_RADIO && pret()}
        aria-label={t.fermer}
        disabled={retenu}
        onclick={fermer}
      >
        <Icone trace={ui.etroit ? SIGNES.croix : SIGNES.gauche} taille={18} />
      </button>
    </header>
    <!-- D1191 (Preda, 18/12) : plus de ligne « Fréquence de … · tchats et infos » ni de lien vers l'historique en jeu libre :
         de la place gagnée (l'historique reste dans le Dossier). -->
    {#if !citoyen}<p class="frequence">{t.frequence}</p>{/if}
    {#if citoyen}
      <div class="filtres">
        {#each ONGLETS as o (o)}
          <button class:choisi={onglet === o} aria-pressed={onglet === o} onclick={() => choisirOnglet(o)}>
            {nomsOnglets[o]}{#if o !== onglet && nouveaux(o) > 0}<span class="badge">{nouveaux(o)}</span>{/if}
          </button>
        {/each}
      </div>
    {/if}

    {#if citoyen && onglet === 'prive' && contacts.length > 1}
      <div class="contacts">
        {#each contacts as p (p)}<button class:choisi={p === ami} aria-pressed={p === ami} onclick={() => (ui.ecrire = p)}>{p}</button>{/each}
      </div>
    {/if}
    {#if citoyen && onglet === 'infos'}
      <label class="pres"><input type="checkbox" bind:checked={pres} />{t.pres}</label>
    {/if}
    <ol class="messages" bind:this={liste} onscroll={(e) => (colle = e.currentTarget.scrollHeight - e.currentTarget.scrollTop - e.currentTarget.clientHeight < 40)}>
      <!-- Les commandes en cours : chaque communication avec une compagnie est consignée ici. -->
      {#each !citoyen ? vue.etat.commandes : [] as c (c.depart + c.objet)}
        <li class="commande" class:pulse={etape === TUTO.OUVRIR_RADIO || (etape === TUTO.FERMER_RADIO && !pret())}>
          <span class="quand">{quand(c.depart)}</span>
          {c.compagnie === 'repair' ? remplir(t.commande_repair, { points: nombre(c.quantite) }) : c.lignes.length > 1 ? remplir(c.achat ? t.commande_panier : t.commande_lot, {
            compagnie: compagnies[c.compagnie]?.nom ?? c.compagnie,
            contenu: contenuCargo(c.lignes),
            tx: nombre(c.achat ? c.brut_tx + c.taxe_tx + c.course_tx : c.brut_tx),
          }) : c.achat ? remplir(t.commande_achat, {
            compagnie: compagnies[c.compagnie]?.nom ?? c.compagnie,
            quantite: quantiteCourte(c.objet, c.quantite),
            objet: nomObjet(c.objet).toLowerCase(),
            tx: nombre(c.brut_tx + c.taxe_tx + c.course_tx),
          }) : remplir(t.commande, {
            compagnie: compagnies[c.compagnie]?.nom ?? c.compagnie,
            quantite: fiche(c.objet)?.vrac
              ? `${poids(c.quantite)} de ${nomObjet(c.objet).toLowerCase()}`
              : `${nombre(c.quantite)} × ${nomObjet(c.objet)}`,
            taux: prixFormat.format(c.quantite > 0 ? c.brut_tx / c.quantite : 0),
            unite: fiche(c.objet)?.vrac ? t.unite_kg : t.unite_piece,
          })}
          <span class="route">
            {c.scripte ? t.en_cours : remplir(t.en_route, { temps: rebours(Math.max(0, c.arrivee - vue.maintenant)) })}
          </span>
        </li>
      {/each}
      {#each fil as message, i (i)}
        {@const j = jour.format(new Date(message.instant * 1000))}
        {#if citoyen && j !== jour.format(new Date((fil[i - 1]?.instant ?? vue.maintenant) * 1000))}<li class="jour">{j}</li>{/if}
        <li
          class:court={longue(message) && !deplies.includes(cleLigne(message))}
          class:erreur={message.ton === 'alerte'}
          class:info={message.ton === 'info'}
          class:tchat={message.groupe === 'tchat'}
          class:planete={message.groupe === 'planete'}
        >
          <span class="quand">{citoyen ? heure.format(new Date(message.instant * 1000)) : quand(message.instant)}</span>
          {#if message.message && !message.message.moi}
            {@const m = message.message}
            <button class="source nom" aria-expanded={vise === m.id} onclick={() => (vise = vise === m.id ? null : m.id)}>{m.pseudo}</button>
            {#if vise === m.id}
              <span class="gestes">
                {#if onglet !== 'prive'}
                  <button onclick={() => citer(m.pseudo)}>{t.citer}</button>
                  <button onclick={() => { vise = null; ui.ecrire = m.pseudo; }}>{textes.jeu.dossier.ecrire}</button>
                {/if}
                <button onclick={() => { vise = null; ui.colon = m.pseudo; }}>{t.dossier}</button>
                <button onclick={() => { vise = null; faireTaire(m.pseudo, true); }}>{t.taire}</button>
                <!-- D1444 : le message part aux responsables du jeu ; un second toucher confirme. -->
                <button class="signaler" disabled={envoiSignal} onclick={() => (aSignaler === m.id ? void signaler(m.id) : (aSignaler = m.id))}>{aSignaler === m.id ? t.signaler_sur : t.signaler}</button>
              </span>
            {/if}
          {:else if message.source}<b class="source" class:moi={message.message?.moi}>{message.source}</b>{/if}
          {#if message.fois}<span class="fois">× {message.fois}</span>{/if}
          {#if message.point && message.position && message.texte.includes(message.position)}
            <!-- D966 : les coordonnées citées sont cliquables : la carte s'y centre. -->
            {@const [avant, ...apres] = sansSource(message).split(message.position)}
            {avant}<button class="coords" onclick={() => suivreLien({ chemin: message.lien?.chemin ?? cheminVue('planete', { genre: 'base' }), point: message.point })}>{message.position}</button>{apres.join(message.position)}
          {:else if longue(message)}
            {@const cle = cleLigne(message)}
            <button class="annonce" aria-expanded={deplies.includes(cle)} onclick={() => (deplies = deplies.includes(cle) ? deplies.filter((c) => c !== cle) : [...deplies, cle])}>{sansSource(message)}</button>
          {:else}
            {sansSource(message)}
          {/if}
          {#if message.lien?.point && message.position && message.texte.includes(message.position)}
            <!-- D1432 : ses coordonnées sont déjà touchables : pas de second lien. -->
          {:else if message.lien?.point}
            <button class="aller" onclick={() => message.lien && suivreLien(message.lien)}>{message.lien.libelle} ›</button>
          {:else if message.lien}<Lien vers={message.lien.chemin} classe="aller">{message.lien.libelle} ›</Lien>{/if}
        </li>
      {:else}
        {#if citoyen || vue.etat.commandes.length === 0}<li class="silence">{citoyen ? t.vides[onglet] : t.vide}</li>{/if}
      {/each}
    </ol>
    {#if citoyen && onglet !== 'infos' && radio.tus.length > 0}
      <p class="tus">{t.muets} {#each radio.tus as p (p)}<button title={t.entendre} onclick={() => faireTaire(p, false)}>{p} ✕</button>{/each}</p>
    {/if}
    {#if citoyen && onglet !== 'infos'}
      <form class="parler" onsubmit={parler}>
        {#if onglet === 'ligue' && tchat !== null && !tchat.ligue}
          <!-- D967 : pas de ligue, pas de fréquence de ligue. -->
          <p class="muet">{t.sans_ligue}</p>
        {:else if onglet === 'prive' && ami === null}
          <p class="muet">{t.prive_aide}</p>
        {:else if tchat?.hors_service}
          <!-- D817 : le Superviseur de la région est à 0 %. -->
          {@const hs = tchat.hors_service}
          <p class="muet">
            {remplir(hs.infeste ? t.hors_service_infeste : t.hors_service_court, { n: hs.superviseur + 1 })}
          </p>
        {:else}
          <input
            type="text"
            bind:value={saisie}
            bind:this={champ}
            maxlength={tchat?.longueur_max ?? 200}
            placeholder={onglet === 'prive' ? remplir(t.placeholder_prive, { nom: ami ?? '' }) : onglet === 'ligue' ? remplir(t.placeholder_ligue, { ligue: nomLigue }) : remplir(t.placeholder, { planete: nomPlanete })}
            aria-label={t.parler}
            disabled={envoi}
          />
          <button type="submit" disabled={envoi || !saisie.trim()}>{t.envoyer}</button>
        {/if}
        {#if refus}<p class="refus" role="alert">{refus}</p>{/if}
      </form>
    {/if}
  </section>
{:else if !ui.etroit}
  <button class="languette" class:jaune={viser} aria-label={t.ouvrir} onclick={() => (ui.radio = true)}>
    <Icone trace={SIGNES.radio} taille={18} />
    {#if nNouveaux > 0}<span class="badge">{nNouveaux > 9 ? '9+' : nNouveaux}</span>{/if}
    <span class="vertical">{t.titre}</span>
  </button>
{/if}

<style>
  /* En bleu : le jaune est réservé à ce que la prise en main demande de cliquer (D538). */
  .messages .commande {
    border-left-color: #43d1ff;
  }
  .route {
    display: block;
    margin-top: 3px;
    color: #43d1ff;
    font: 700 11px var(--mono);
  }
  .radio {
    position: relative;
    z-index: 5;
    flex: none;
    width: 300px;
    display: flex;
    flex-direction: column;
    min-height: 0;
    background: rgba(2, 6, 14, 0.72);
    backdrop-filter: blur(14px);
    border-right: 1px solid rgba(120, 190, 255, 0.12);
  }
  .radio.tiroir {
    position: absolute;
    left: 0;
    top: 0;
    bottom: 0;
    z-index: 50;
    width: min(320px, 88vw);
    background: rgba(2, 6, 14, 0.97);
    box-shadow: 12px 0 40px rgba(0, 0, 0, 0.7);
  }
  .fond {
    position: absolute;
    inset: 0;
    z-index: 49;
    border: 0;
    background: rgba(0, 0, 0, 0.55);
  }
  header {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 12px 8px 4px 14px;
  }
  h2 {
    font-size: 15px;
    letter-spacing: 4px;
  }
  .direct {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    font: 700 10px var(--titre);
    letter-spacing: 2px;
    color: #5fe0a0;
  }
  .point {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: #5fe0a0;
    animation: pouls 1.6s ease-in-out infinite;
  }
  @keyframes pouls {
    50% {
      opacity: 0.3;
    }
  }
  .replier {
    display: grid;
    place-items: center;
    width: 40px;
    height: 40px;
    margin-left: auto;
    border: 0;
    background: transparent;
    color: #8fb0d3;
    cursor: pointer;
  }
  .replier:disabled {
    opacity: 0.3;
    cursor: default;
  }
  .replier:hover:not(:disabled) {
    color: #43d1ff;
  }
  .frequence {
    padding: 0 14px 10px;
    border-bottom: 1px solid rgba(120, 190, 255, 0.1);
    font: 11px var(--mono);
    color: #6f88ad;
  }
  .messages {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 12px 12px 12px 14px;
  }
  .messages li {
    padding: 3px 0 3px 9px;
    border-left: 2px solid #5fe0a0;
    font: 12px/1.5 var(--mono);
    color: #c9dbef;
    overflow-wrap: anywhere;
  }
  .messages li.erreur {
    border-left-color: #ffb547;
    color: #ffcf7a;
  }
  .messages li.silence {
    border-left-color: rgba(120, 190, 255, 0.25);
    color: #6f88ad;
  }
  .quand {
    margin-right: 6px;
    color: #6f88ad;
  }
  /* La source et le bouton qui mène où agir (maquette CanalRadio, D610). */
  .source {
    margin-right: 6px;
    font: 700 12px var(--titre);
    letter-spacing: 1px;
    color: #e8f3ff;
  }
  .messages li.info {
    border-left-color: #43d1ff;
  }
  /* Les couleurs de la maquette CanalRadio : le tchat en gris bleu, la planète en violet. */
  .messages li.tchat {
    border-left-color: #6f8fb3;
    background: rgba(111, 143, 179, 0.06);
    color: #e8f3ff;
  }
  .messages li.planete {
    border-left-color: #b998ff;
    background: rgba(185, 152, 255, 0.07);
  }
  .source.moi {
    color: #43d1ff;
  }
  .filtres {
    display: flex;
    gap: 2px;
    padding: 6px 10px 0;
    border-bottom: 1px solid rgba(120, 190, 255, 0.1);
  }
  .filtres button {
    flex: 1;
    padding: 6px 0;
    border: 0;
    border-bottom: 2px solid transparent;
    background: none;
    font: 700 11px var(--titre);
    letter-spacing: 2px;
    color: #6f88ad;
    text-transform: uppercase;
    cursor: pointer;
  }
  .filtres button.choisi {
    border-bottom-color: #43d1ff;
    color: #e8f3ff;
  }
  .parler {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    padding: 10px 12px 12px 14px;
    border-top: 1px solid rgba(120, 190, 255, 0.1);
  }
  .parler input {
    flex: 1;
    min-width: 0;
    height: 36px;
    padding: 0 10px;
    background: rgba(120, 190, 255, 0.06);
    border: 1px solid rgba(120, 190, 255, 0.12);
    color: #e8f3ff;
    font: 14px var(--texte, inherit);
  }
  .parler button {
    height: 36px;
    padding: 0 12px;
    border: 1px solid #43d1ff;
    background: rgba(67, 209, 255, 0.14);
    font: 700 12px var(--titre);
    letter-spacing: 2px;
    color: #e8f3ff;
    text-transform: uppercase;
    cursor: pointer;
  }
  .parler button:disabled {
    opacity: 0.4;
    cursor: default;
  }
  .muet,
  .refus {
    flex-basis: 100%;
    font: 12px var(--mono);
    color: #ffb547;
  }
  .messages .coords {
    padding: 0;
    border: 0;
    background: none;
    color: #43d1ff;
    font: inherit;
    text-decoration: underline dotted;
    cursor: pointer;
  }
  .messages button.aller {
    padding: 0;
    border: 0;
    background: none;
    cursor: pointer;
  }
  .radio :global(.historique) {
    align-self: flex-end;
    margin: 0 14px 6px;
    color: #8fb0d3;
    font: 700 11px var(--titre);
    letter-spacing: 1px;
    text-transform: uppercase;
    text-decoration: none;
  }
  .messages :global(.aller) {
    display: inline-block;
    margin-left: 6px;
    font: 700 11px var(--titre);
    letter-spacing: 1px;
    color: #43d1ff;
    text-transform: uppercase;
    white-space: nowrap;
  }

  /* D1432 : les jours, les noms touchables, les annonces en une ligne. */
  .messages li.jour {
    padding: 4px 0;
    border: 0;
    text-align: center;
    color: #6f88ad;
  }
  .messages li.court .annonce {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 1;
    line-clamp: 1;
    overflow: hidden;
  }
  .annonce,
  .nom {
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .source.nom {
    font: 700 12px var(--titre);
    color: #e8f3ff;
  }
  .source.nom:hover {
    color: #43d1ff;
  }
  .fois {
    margin-right: 6px;
    color: #b998ff;
  }
  .gestes {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin: 4px 0;
  }
  .gestes button {
    white-space: nowrap;
  }
  .contacts {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    max-height: 84px;
    overflow-y: auto;
    padding: 8px 14px 0;
  }
  .contacts button.choisi {
    border-color: #43d1ff;
    color: #e8f3ff;
  }
  .tiroir .contacts button {
    min-height: 44px;
  }
  .gestes button,
  .contacts button,
  .tus button {
    min-height: 32px;
    padding: 0 10px;
    border: 1px solid rgba(120, 190, 255, 0.3);
    background: none;
    color: #9fdcff;
    font: 600 12px var(--titre);
    cursor: pointer;
  }
  .tus {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    padding: 6px 14px;
    font-size: 12px;
    color: #6f88ad;
  }
  .pres {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 36px;
    padding: 0 14px;
    font-size: 12px;
    color: #9fb6d1;
    cursor: pointer;
  }
  .filtres .badge {
    display: inline-block;
    margin-left: 5px;
    letter-spacing: 0;
  }
  .tiroir .filtres button,
  .tiroir .parler button,
  .tiroir .gestes button {
    min-height: 44px;
  }
  .tiroir .parler input {
    height: 44px;
    font-size: 16px;
  }
  .tiroir .replier {
    width: 44px;
    height: 44px;
  }

  /* Replié : une languette sur le bord gauche. */
  .languette {
    position: relative;
    z-index: 5;
    flex: none;
    width: 36px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
    padding: 14px 0;
    border: 0;
    border-right: 1px solid rgba(120, 190, 255, 0.12);
    background: rgba(2, 6, 14, 0.72);
    backdrop-filter: blur(14px);
    color: #9fdcff;
    cursor: pointer;
  }
  /* Prise en main : la barre s'allume en jaune par intermittence pour se faire remarquer. */
  .languette.jaune {
    animation: appel 1.1s ease-in-out infinite;
  }
  @keyframes appel {
    50% {
      background: rgba(255, 196, 20, 0.85);
      box-shadow: 0 0 22px rgba(255, 196, 20, 0.6);
    }
  }
  .commande.pulse {
    animation: battement 2.6s ease-in-out infinite;
  }
  @keyframes battement {
    50% {
      background: rgba(67, 209, 255, 0.16);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .languette.jaune {
      animation: none;
      background: rgba(255, 196, 20, 0.6);
    }
    .commande.pulse {
      animation: none;
      background: rgba(67, 209, 255, 0.12);
    }
  }
  .languette:hover {
    background: rgba(67, 209, 255, 0.1);
  }
  .vertical {
    writing-mode: vertical-rl;
    transform: rotate(180deg);
    font: 700 11px var(--titre);
    letter-spacing: 4px;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  .badge {
    min-width: 18px;
    height: 18px;
    padding: 0 4px;
    border-radius: 9px;
    background: #ffb547;
    color: #03101c;
    font: 11px/18px var(--mono);
    text-align: center;
  }
</style>
