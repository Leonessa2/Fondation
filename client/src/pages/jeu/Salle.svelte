<script lang="ts">
  // La Salle des machines de la Centrale, comme la maquette v4 (D578) : chaque ligne en trois étages,
  // pompes → chaudières → turbines, l'eau, la vapeur et l'électricité entre eux, la production au bout.
  // Un étage additionne ses pièces ; la ligne tourne au rythme du plus faible. D883 (maquette de Preda) :
  // chaque étage est une grande carte, dont le « Réglages » vaut pour toutes ses pièces de la ligne, et dessous
  // ses emplacements en petites cases. Les « Réglages généraux » ouvrent la puissance dans le visiophone (D538).
  // Pendant la prise en main, c'est la seule partie de la Centrale que l'IA montre, et seul ce bouton répond.
  // D905 (Preda) : en tête de chaque ligne, des boutons disent si elle utilise l'abonnement à l'eau, celui au gaz,
  // et si ses pompes tournent ; l'eau des pompes et de l'abonnement, la vapeur des chaudières, la part de chaque turbine.
  import { agir, jeu, nomObjet } from '../../lib/base.svelte';
  import { etageDe, forceEtage, forcePiece, performance, PIECES_LIGNE } from '../../lib/batiments';
  import { dureeJeuReel, mw, nombre, poids, rebours, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { COULEURS_GENERATION, SIGNES } from '../../lib/icones';
  import { PHOTOS_PIECES } from '../../lib/images';
  import { basculer, estSelection, ui } from '../../lib/interface.svelte';
  import { pret, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { Action } from '../../types/Action';
  import type { CalculLigne } from '../../types/CalculLigne';
  import type { Ligne } from '../../types/Ligne';
  import type { Piece } from '../../types/Piece';
  import type { VueBase } from '../../types/VueBase';

  // D908 (Preda : « l'affichage est trop complexe ; Machines sera un résumé des lignes, et des sous-pages Pompes,
  // Chaudières, Turbines avec toutes les lignes mais seulement leur colonne ») : `mode` = tout (prise en main),
  // resume (Machines) ou un étage ; `ouvrir` mène à la sous-page d'un étage.
  let {
    vue,
    mode = 'tout',
    ouvrir,
  }: { vue: VueBase; mode?: 'tout' | 'resume' | Piece; ouvrir?: (onglet: string) => void } = $props();
  const seul = $derived(mode !== 'tout' && mode !== 'resume');
  // D909 (Preda) : sur Chaudières et Turbines, chaque ligne a une colonne « ce qui est envoyé à l'étage ».
  const avecEntree = $derived(mode === 'chaudiere' || mode === 'turbine');
  const piecesVues = $derived(PIECES_LIGNE.filter((piece) => !seul || piece === mode));

  const t = textes.jeu.centrale;
  const tml = textes.jeu.modules_ligne;
  const generations = textes.jeu.generations;
  const catalogue = jeu.catalogue!;
  const UNITES: Record<Piece, string> = { pompe: 'm³/h', chaudiere: 'm³/h', turbine: 't/h' };
  const ta = t.abos;
  const tb = t.bilan_chaudiere;
  const te = t.entree;
  const INFO = 'M12 3a9 9 0 1 0 0 18a9 9 0 0 0 0-18z M12 11v5 M12 7.5v.5';

  const centrale = $derived(vue.etat.centrale);
  const bilan = $derived(vue.bilan);
  const debut = $derived(vue.etat.tutoriel < TUTO.LIBRE);
  const places = $derived(vue.centrale.emplacements_etage);



  // D883 : le réseau d'eau dessert-il la base (abonnement ou programme d'aide) ?
  const abonneEau = $derived(
    vue.reseaux.some((r) => r.id === 'eau' && r.fin != null && r.fin > vue.maintenant) ||
      (vue.etat.tutoriel > TUTO.ALLUMER_CENTRALE && (vue.etat.sortie_aide == null || vue.maintenant < vue.etat.sortie_aide)),
  );

  // D905 : l'abonnement au gaz court-il ? L'électricité de l'abonnement s'ajoute à celle des lignes.
  const abonneGaz = $derived(vue.reseaux.some((r) => r.id === 'gaz' && r.fin != null && r.fin > vue.maintenant));
  const libre = $derived(vue.etat.tutoriel >= TUTO.LIBRE);

  // D906 (Preda) : dans la colonne des pompes, un encart pour l'abonnement à l'eau ; dans celle des chaudières,
  // pour le gaz. Chacun règle la part de l'abonnement réservée à la ligne, au plus ce que les autres lignes laissent.
  type Abo = 'eau' | 'gaz';
  const UNITE_ABO: Record<Abo, string> = { eau: 'm³/h', gaz: 'kg/h' };
  const PAS_ABO: Record<Abo, number> = { eau: 1, gaz: 5 };
  const ficheAbo = (id: string) => vue.reseaux.find((r) => r.id === id);
  const capaciteAbo = (id: Abo) => (id === 'eau' ? (ficheAbo('eau')?.m3h ?? 0) : (ficheAbo('gaz')?.kg_h ?? 0));
  const abonne = (id: Abo) => (id === 'eau' ? abonneEau : abonneGaz);
  const partDe = (ligne: Ligne, id: Abo) => (id === 'eau' ? ligne.abo_eau_m3h : ligne.abo_gaz_kg_h);
  const alloue = (id: Abo) => centrale.lignes.reduce((total, l) => total + partDe(l, id), 0);
  const maxPour = (ligne: Ligne, id: Abo) => Math.max(0, capaciteAbo(id) - (alloue(id) - partDe(ligne, id)));
  const recuPar = (calcul: CalculLigne | undefined, id: Abo) => (id === 'eau' ? (calcul?.eau_reseau_m3h ?? 0) : (calcul?.gaz_reseau_kg_h ?? 0));
  /** La valeur du curseur pendant qu'on le fait glisser (envoyée au lâcher). */
  let brouillon = $state<Record<string, number>>({});
  function allouer(i: number, id: Abo, quantite: number) {
    delete brouillon[`${i}-${id}`];
    void agir({ type: 'allouer_abonnement', ligne: i, reseau: id, quantite });
  }
  const pompes = (i: number, arretees: boolean): Action => ({ type: 'arreter_pompes', ligne: i, arretees });

  /** D906 : la ligne qui résume les abonnements, colonne par colonne : ce qu'on reçoit et ce qu'on consomme. */
  const nomsNappes: Record<string, string> = ta.nappes;
  const resume = $derived([
    {
      id: 'eau',
      nom: ta.eau,
      actif: abonneEau,
      recoit: `${nombre(capaciteAbo('eau'))} m³/h`,
      reserve: `${nombre(alloue('eau'))} m³/h`,
      consomme: `${nombre(bilan.centrale.eau_reseau_m3h, 1)} m³/h`,
    },
    {
      id: 'gaz',
      nom: ta.gaz,
      actif: abonneGaz,
      recoit: `${nombre(capaciteAbo('gaz'))} kg/h`,
      reserve: `${nombre(alloue('gaz'))} kg/h`,
      consomme: `${nombre(bilan.centrale.gaz_reseau_kg_h, 1)} kg/h`,
    },
    {
      id: 'elec',
      nom: ta.elec_nom,
      actif: bilan.reseau_mw > 0,
      recoit: mw(bilan.reseau_mw),
      reserve: null,
      consomme: mw(Math.max(0, Math.min(bilan.reseau_mw, bilan.demande_mw))),
    },
  ]);

  /** D884 : la couleur de ce que donne chaque étage : l'eau, la vapeur, l'électricité. */
  const FLUX: Record<Piece, string> = { pompe: '#4fb8ff', chaudiere: '#dfe8f2', turbine: '#ffd166' };
  function fluxEntree(ligne: Ligne, calcul: CalculLigne | undefined, piece: Piece): string {
    if (piece === 'pompe') {
      const pompes = ligne.pompes_arretees ? t.f_pompes_arretees : remplir(t.f_forage, { mw: mw(calcul?.pompe_mw ?? 0) });
      const recu = calcul?.eau_reseau_m3h ?? 0;
      return recu > 0.05 ? pompes + remplir(t.f_abonnement, { n: nombre(recu, 1) }) : pompes;
    }
    if (piece === 'chaudiere') {
      const eau = remplir(t.f_eau, { n: nombre(calcul?.eau_m3h ?? 0, 1) });
      if (ligne.combustible_coupe && (!calcul?.combustible || (calcul.combustible_kg_h ?? 0) <= 0)) return eau + t.f_combustible_coupe;
      if (!calcul?.combustible || (calcul.combustible_kg_h ?? 0) <= 0) return eau;
      return eau + remplir(t.f_combustible, { kg: nombre(calcul.combustible_kg_h, 1), nom: nomObjet(calcul.combustible).toLowerCase() });
    }
    const perdue = (calcul?.vapeur_th ?? 0) - (calcul?.vapeur_utilisee_th ?? 0);
    const vapeur = remplir(t.f_vapeur, { n: nombre(calcul?.vapeur_th ?? 0, 1) });
    return perdue > 0.05 ? vapeur + remplir(t.f_perdue, { n: nombre(perdue, 1) }) : vapeur;
  }

  /** D905 : ce que donne chaque étage (le chiffre en grand) et sa charge (ce qui passe / sa capacité). */
  function passage(calcul: CalculLigne | undefined, piece: Piece, force: number): { donne: number; usage: number; cap: number } {
    if (!calcul) return { donne: 0, usage: 0, cap: force };
    const part = (n: number, cap: number) => (cap > 0 ? Math.min(1, n / cap) : 0);
    if (piece === 'pompe') {
      const cap = calcul.pompe_m3h + calcul.eau_reseau_m3h;
      return { donne: calcul.eau_m3h, usage: part(calcul.eau_m3h, cap), cap };
    }
    if (piece === 'chaudiere') return { donne: calcul.vapeur_th, usage: part(calcul.eau_m3h, calcul.chaudiere_m3h), cap: calcul.chaudiere_m3h };
    return { donne: calcul.mw, usage: part(calcul.vapeur_utilisee_th, calcul.turbine_th), cap: calcul.turbine_th };
  }

  /** D885 : l'équilibre de la ligne d'après le calcul (l'eau de l'abonnement compte avec les pompes ; D905 : les
   *  turbines en eau, la vapeur qu'elles prennent ramenée à l'eau qui la donne). */
  function perfDe(calcul: CalculLigne | undefined): { pct: number; freins: Piece[] } | null {
    if (!calcul) return null;
    const turbinesEnEau = calcul.vapeur_max_th > 0 ? (calcul.turbine_th * calcul.chaudiere_m3h) / calcul.vapeur_max_th : 0;
    const forces = [calcul.pompe_m3h + calcul.eau_reseau_m3h, calcul.chaudiere_m3h, turbinesEnEau];
    if (forces.some((force) => force <= 0)) return null;
    const mini = Math.min(...forces);
    const maxi = Math.max(...forces);
    return {
      pct: (mini / maxi) * 100,
      freins: mini < maxi - 1e-6 ? PIECES_LIGNE.filter((_, k) => forces[k] <= mini + 1e-6) : [],
    };
  }

  function etatLigne(calcul: CalculLigne | undefined): { puce: string; ton: 'ok' | 'wa' | 'ba'; detail: string } {
    if (calcul && calcul.chaudieres_a_sec > 0 && calcul.vapeur_th <= 0) {
      return { puce: t.sans_combustible, ton: 'ba', detail: t.sans_combustible_aide };
    }
    if (!calcul || calcul.vapeur_th <= 0) return { puce: t.a_l_arret, ton: 'wa', detail: t.ligne_incomplete };
    let detail = remplir(t.vapeur, { n: nombre(calcul.vapeur_th, 1) });
    if (calcul.combustible !== null) {
      detail += ` · ${remplir(t.brule, { kg: nombre(calcul.combustible_kg_h), nom: nomObjet(calcul.combustible) })}`;
    }
    if (calcul.chaudieres_a_sec > 0) {
      detail += ` · ${calcul.chaudieres_a_sec === 1 ? t.a_sec_1 : remplir(t.a_sec_n, { n: calcul.chaudieres_a_sec })}`;
    }
    return { puce: t.en_marche, ton: 'ok', detail };
  }

  function rabattre(ligne: number) {
    ui.lignesRabattues = ui.lignesRabattues.includes(ligne)
      ? ui.lignesRabattues.filter((autre) => autre !== ligne)
      : [...ui.lignesRabattues, ligne];
  }
</script>

{#snippet abonnements()}
  <!-- D906 (Preda : « une ligne qui résume les abonnements actifs par colonne avec ce qu'on reçoit et ce qu'on
       consomme ») : l'eau sous les pompes, le gaz sous les chaudières, l'électricité sous les turbines. -->
  <div class="etages resume" class:un={seul} class:trois={mode === 'resume'} role="group" aria-label={ta.resume}>
    {#each resume as r, e (r.id)}
      {#if !seul || PIECES_LIGNE[e] === mode}
      <div class="res {r.id}" class:actif={r.actif} style:--col={2 * e + 1} style:--etage={e + 1}>
        <p class="res-nom"><span class="voyant" aria-hidden="true"></span>{r.nom}</p>
        {#if r.actif}
          <p class="res-chiffres">
            <span>{ta.recoit} <b>{r.recoit}</b></span>
            {#if r.reserve !== null}<span>{ta.reserve} <b>{r.reserve}</b></span>{/if}
            <span>{ta.consomme} <b>{r.consomme}</b></span>
          </p>
        {:else}
          <p class="res-chiffres">{ta.aucun}</p>
        {/if}
      </div>
      {/if}
    {/each}
  </div>
{/snippet}

<!-- D915 (Preda : « dans Machines, la partie abonnement de la salle des machines doit aller dans une fenêtre dédiée qu'on
     appellera Abonnement ») : les trois abonnements de la Centrale. D916 : au-dessus de la salle des machines. -->
{#if mode === 'resume'}
<section class="panel abonnement">
  <div class="ph"><h3>{ta.fenetre}</h3></div>
  <div class="pb">{@render abonnements()}</div>
</section>
{/if}

<section class="panel salle">
  <div class="ph">
    <h3>{t.salle}</h3>
    <!-- D913 (Preda) : « Réglages généraux » seulement sur la sous-page Machines (et la salle entière de la prise en main). -->
    {#if mode === 'tout' || mode === 'resume'}
    <button
      class="btn sm ghost"
      class:clignote={vue.etat.tutoriel === TUTO.REGLER_CHARGE && pret() && !estSelection({ genre: 'puissance' })}
      aria-pressed={estSelection({ genre: 'puissance' })}
      onclick={() => basculer({ genre: 'puissance' })}
    >
      {t.reglages_generaux}
    </button>
    {/if}
  </div>
  <div class="pb">
    {#if mode !== 'resume'}{@render abonnements()}{/if}
    {#if mode === 'resume'}
      <!-- D908 : Machines, le résumé de chaque ligne ; un clic sur un étage ouvre sa sous-page. -->
      <ul class="rl-liste">
        {#each centrale.lignes as ligne, i (i)}
          {@const calcul = bilan.centrale.lignes[i]}
          {@const etat = etatLigne(calcul)}
          {@const perf = perfDe(calcul) ?? performance(catalogue, ligne)}
          {@const trait = !calcul || calcul.vapeur_th <= 0 ? 'ko' : perf && perf.freins.length === 0 ? 'ok' : 'moyen'}
          {@const attente = ligne.fin_installation - vue.maintenant}
          <li class="rl {trait}">
            <div class="rl-tete">
              <b class="rl-nom">{remplir(t.ligne, { n: i + 1 })}</b>
              <span class="puce {etat.ton}">{etat.puce}</span>
              {#if attente > 0}<span class="lsub"><Icone trace={SIGNES.cadenas} taille={12} /> {remplir(t.installation, { rebours: rebours(attente) })}</span>{/if}
              <p class="lsub">
                {#if perf && etat.ton !== 'ba'}
                  <span class={perf.freins.length > 0 ? 'wa' : ''}>
                    {remplir(t.performance, { pct: nombre(perf.pct) })}{#if perf.freins.length > 0}, {remplir(t.bridee, {
                        noms: perf.freins.map((piece) => t.etages[piece].toLowerCase()).join(' + '),
                      })}{/if}
                  </span> ·
                {/if}
                {etat.detail}
              </p>
            </div>
            <div class="rl-etages">
              {#each PIECES_LIGNE as piece, e (piece)}
                {@const flux = passage(calcul, piece, forceEtage(catalogue, ligne, piece))}
                {@const frein = perf?.freins.includes(piece) ?? false}
                {#if e > 0}<span class="rl-fl" style:color={FLUX[PIECES_LIGNE[e - 1]]} aria-hidden="true">›</span>{/if}
                <button class="rl-etage" class:frein style:--flux={FLUX[piece]} title={remplir(t.voir_etage, { nom: t.etages[piece].toLowerCase() })} onclick={() => ouvrir?.(piece)}>
                  <span class="k">{t.etages[piece]}</span>
                  <span class="rl-v"><b>{nombre(flux.donne, 1)}</b> {t.unites_flux[piece]}</span>
                  <span class="usage" class:frein><span style:width="{flux.usage * 100}%"></span></span>
                </button>
              {/each}
              <p class="rl-net">
                <b>{nombre((calcul?.mw ?? 0) - (calcul?.pompe_mw ?? 0), 1)}</b>
                <span class="k">{t.mw_nets}</span>
              </p>
            </div>
          </li>
        {/each}
      </ul>
    {:else}
    <div class="lignes" class:seul>
    {#each centrale.lignes as ligne, i (i)}
      {@const calcul = bilan.centrale.lignes[i]}
      {@const etat = etatLigne(calcul)}
      {@const perf = perfDe(calcul) ?? performance(catalogue, ligne)}
      {@const trait = !calcul || calcul.vapeur_th <= 0 ? 'ko' : perf && perf.freins.length === 0 ? 'ok' : 'moyen'}
      {@const forces = PIECES_LIGNE.map((piece) => forceEtage(catalogue, ligne, piece))}
      {@const ouverte = !ui.lignesRabattues.includes(i)}
      {@const attente = ligne.fin_installation - vue.maintenant}
      <!-- D885 : le trait de la ligne, vert si elle tourne au mieux, rouge si elle ne tourne pas, orange entre les deux. -->
      <article class="ligne {trait}">
        <header class="lh2">
          <h4>
            <button class="rabat" aria-expanded={ouverte} onclick={() => rabattre(i)}>
              <Icone trace={ouverte ? SIGNES.haut : SIGNES.bas} taille={14} />
              {remplir(t.ligne, { n: i + 1 })}
            </button>
          </h4>
          <span class="puce {etat.ton}">{etat.puce}</span>
          <p class="lsub">
            {#if perf && etat.ton !== 'ba'}
              <span class={perf.freins.length > 0 ? 'wa' : ''}>
                {remplir(t.performance, { pct: nombre(perf.pct) })}{#if perf.freins.length > 0}, {remplir(t.bridee, {
                    noms: perf.freins.map((piece) => t.etages[piece].toLowerCase()).join(' + '),
                  })}{/if}
              </span> ·
            {/if}
            {etat.detail}
          </p>
          {#if !ouverte}<span class="mwl">{mw((calcul?.mw ?? 0) - (calcul?.pompe_mw ?? 0))}</span>{/if}
        </header>
        {#if attente > 0}
          <p class="verrou">
            <Icone trace={SIGNES.cadenas} taille={14} />
            {remplir(t.installation, { rebours: rebours(attente) })}
          </p>
        {/if}
        {#if ouverte}
          <div class="etages" class:un={seul} class:avec-entree={avecEntree}>
            {#if avecEntree}
              <!-- D909 (Preda : « une colonne qui montre combien d'eau et de combustible, et lequel, lui est envoyé ;
                   même principe pour les turbines ») : ce que reçoit l'étage, d'où cela vient. -->
              <!-- D912 (Preda) : une boîte par envoyeur, pour savoir qui envoie quoi : les pompes (l'eau), le combustible
                   (avec le réglage de l'ordre de priorité) ; pour les turbines, les chaudières (la vapeur). -->
              <div class="entree">
                {#if mode === 'chaudiere'}
                  {@const eau = calcul?.eau_m3h ?? 0}
                  {@const abo = calcul?.eau_reseau_m3h ?? 0}
                  {@const kg = calcul?.combustible_kg_h ?? 0}
                  {@const gaz = calcul?.gaz_reseau_kg_h ?? 0}
                  {@const ordre = estSelection({ genre: 'combustibles', ligne: i })}
                  <section class="en-boite" style:--flux={FLUX.pompe}>
                    <p class="en-t">{te.des_pompes}</p>
                    <span class="en-v"><b>{nombre(eau, 1)}</b> {te.m3h_eau}</span>
                    <small>{remplir(te.detail_eau, { p: nombre(Math.max(0, eau - abo), 1), a: nombre(abo, 1) })}</small>
                  </section>
                  <section class="en-boite" style:--flux="#ffb547">
                    <p class="en-t">
                      {te.combustible}
                      <button class="en-regl" aria-pressed={ordre} title={te.ordre_aide} disabled={debut} onclick={() => basculer({ genre: 'combustibles', ligne: i })}>
                        {t.reglages_etage}
                      </button>
                    </p>
                    {#if calcul?.combustible && kg > 0}
                      <span class="en-nom">{nomObjet(calcul.combustible)}</span>
                      <span class="en-v"><b>{nombre(kg, 1)}</b> kg/h</span>
                      {#if gaz > 0}
                        <small>{remplir(te.detail_gaz, { a: nombre(gaz, 1), c: nombre(Math.max(0, kg - gaz), 1) })}</small>
                      {:else}
                        <small>{te.de_la_centrale}</small>
                      {/if}
                    {:else}
                      <span class="en-v"><b>{ligne.combustible_coupe ? te.coupe : te.aucun}</b></span>
                      {#if (calcul?.chaudieres_a_sec ?? 0) > 0}<small class="wa">{t.sans_combustible}</small>{/if}
                    {/if}
                    <small>{ligne.priorites === null ? te.ordre_general : te.ordre_ligne}</small>
                    <!-- D914 (Preda : « dans la partie Combustible de la ligne, je dois avoir le bouton activer ou désactiver ») :
                         la coupure de D907 quitte la carte des chaudières pour cette boîte. Désactivé, la ligne ne brûle que le gaz
                         de son abonnement. -->
                    <div class="marche" role="group" aria-label={t.sources.alimentation}>
                      {#each [false, true] as coupe (coupe)}
                        {@const pris = ligne.combustible_coupe === coupe}
                        <button class:pris class:coupe aria-pressed={pris} disabled={jeu.occupe || debut || pris} onclick={() => void agir({ type: 'couper_combustible', ligne: i, coupe })}>
                          {coupe ? te.desactive : te.active}
                        </button>
                      {/each}
                    </div>
                  </section>
                {:else}
                  {@const n = ligne.turbines.filter((g) => g !== null).length}
                  {@const vapeur = calcul?.vapeur_th ?? 0}
                  {@const prise = calcul?.vapeur_utilisee_th ?? 0}
                  <section class="en-boite" style:--flux={FLUX.chaudiere}>
                    <p class="en-t">{te.des_chaudieres}</p>
                    <span class="en-v"><b>{nombre(vapeur, 1)}</b> {te.th_vapeur}</span>
                    {#if n > 0}<small>{remplir(te.par_turbine, { n, v: nombre(vapeur / n, 1) })}</small>{/if}
                    <small>{remplir(te.prise_n, { v: nombre(prise, 1) })}</small>
                    {#if vapeur - prise > 0.05}<small class="wa">{remplir(te.perdue, { v: nombre(vapeur - prise, 1) })}</small>{/if}
                  </section>
                {/if}
              </div>
            {/if}
            {#each piecesVues as piece (piece)}
              {@const e = PIECES_LIGNE.indexOf(piece)}
              {@const etage = etageDe(ligne, piece)}
              {@const frein = perf?.freins.includes(piece) ?? false}
              {@const choisi = estSelection({ genre: 'etage', ligne: i, piece })}
              {@const flux = passage(calcul, piece, forces[e])}
              {@const cap = flux.cap}
              {@const usage = flux.usage}
              {@const arret = (calcul?.eau_m3h ?? 0) <= 0}
              <div class="corps" style:--col={2 * e + 1} style:--etage={e + 1}>
                <!-- D883 (maquette de Preda) : la grande carte est l'étage entier de la ligne ; son bouton
                     « Réglages » vaut pour toutes ses pièces. D906 : ses emplacements sont dans la carte, avec la marche
                     des pompes ; l'étiquette de génération sur la photo est retirée (Preda). -->
                <div class="piece etage" class:frein class:choisie={choisi}>
                <!-- D917 (Preda : « pas de bouton Réglages sur l'illustration de la chaudière, ça fait doublon ») : la carte des
                     chaudières n'ouvre rien ; leurs réglages sont dans la boîte Combustible. -->
                <svelte:element
                  this={piece === 'chaudiere' ? 'div' : 'button'}
                  class="ouvrir"
                  class:fixe={piece === 'chaudiere'}
                  aria-pressed={piece === 'chaudiere' ? undefined : choisi}
                  disabled={piece === 'chaudiere' ? undefined : debut}
                  onclick={piece === 'chaudiere' ? undefined : () => basculer({ genre: 'etage', ligne: i, piece })}
                  role={piece === 'chaudiere' ? undefined : 'button'}
                >
                  <span class="photo">
                    <img src={PHOTOS_PIECES[piece]} alt="" />
                    {#if piece !== 'chaudiere'}<span class="regl">{t.reglages_etage}</span>{/if}
                  </span>
                  <!-- D886 : d'abord ce que l'étage donne (le chiffre en grand, à la couleur de l'eau, de la vapeur ou
                       du courant), puis sa charge sur sa capacité, puis ce qu'il reçoit. -->
                  <span class="texte" style:--flux={FLUX[piece]}>
                    <span class="titre-etage">{t.etages[piece]}</span>
                    <span class="donne" class:arret>
                      <span class="gros">{nombre(flux.donne, 1)}</span>
                      <span class="unite">{t.unites_flux[piece]}</span>
                    </span>
                    <span class="usage" class:frein role="img" aria-label={remplir(t.usage, { pct: nombre(usage * 100), cap: nombre(cap), unite: UNITES[piece] })}>
                      <span style:width="{usage * 100}%"></span>
                    </span>
                    {#if piece === 'chaudiere'}
                      <!-- D917 (Preda) : ce que l'équipement consomme par rapport à ce qui est disponible (eau, combustible),
                           ce qu'il produit, et son efficacité par rapport à ce qu'il produirait au maximum, nourri à la
                           capacité de toutes ses chaudières. -->
                      {@const gens = ligne.chaudieres.flatMap((g) => (g === null ? [] : [catalogue.centrale.generation[g]]))}
                      {@const capEau = gens.reduce((somme, g) => somme + g.chaudiere_m3h, 0)}
                      {@const vmax = gens.reduce((somme, g) => somme + g.chaudiere_m3h * g.vapeur_par_m3, 0)}
                      {@const kg = calcul?.combustible_kg_h ?? 0}
                      {@const dispo = calcul?.combustible ? (centrale.stock[calcul.combustible] ?? 0) : 0}
                      {@const vapeur = calcul?.vapeur_th ?? 0}
                      <span class="bilan-ch">
                        <span class="r"><span class="fl">{tb.eau}</span><span class="v"><b>{nombre(calcul?.eau_m3h ?? 0, 1)}</b> / {nombre(capEau)} m³/h</span></span>
                        <span class="r">
                          <span class="fl">{tb.combustible}</span>
                          <span class="v">
                            {#if calcul?.combustible && kg > 0}
                              <b>{nombre(kg, 1)}</b> kg/h · {remplir(tb.dispo, { kg: poids(dispo) })}
                            {:else}
                              <b>0</b> kg/h · {ligne.combustible_coupe ? tb.coupe : tb.aucun}
                            {/if}
                          </span>
                        </span>
                        <span class="r"><span class="fl">{tb.produit}</span><span class="v"><b>{nombre(vapeur, 1)}</b> / {nombre(vmax, 1)} t/h</span></span>
                        <span class="r" class:wa={vmax > 0 && vapeur / vmax < 0.5}>
                          <span class="fl">{tb.efficacite}</span><span class="v"><b>{nombre(vmax > 0 ? (vapeur / vmax) * 100 : 0)} %</b></span>
                        </span>
                      </span>
                    {:else}
                    <span class="usage-txt" class:frein>
                      {#if frein}{t.bride} · {/if}{arret ? t.f_arret_court : remplir(t.usage, { pct: nombre(usage * 100), cap: nombre(cap), unite: UNITES[piece] })}
                    </span>
                    <span class="recoit"><span class="fl">{t.recoit}</span>{fluxEntree(ligne, calcul, piece)}</span>
                    {/if}
                  </span>
                </svelte:element>
                <!-- Dessous, ses emplacements : une case par pièce posée ou à poser, puis le prochain, fermé. -->
                <div class="cases">
                  {#each { length: places } as _, place (place)}
                    {@const generation = etage[place] ?? null}
                    {@const choisie = estSelection({ genre: 'piece', ligne: i, piece, place })}
                    {#if generation === null}
                      <!-- D885 : un emplacement libre n'ouvre rien ; on pose une pièce depuis sa fiche, dans l'inventaire. -->
                      <span class="case libre" title={remplir(t.emplacement_k, { n: place + 1 })}>
                        <span class="num">{place + 1}</span>
                        <Icone trace={SIGNES.plus} taille={16} />
                        <span class="cl">{t.case_libre}</span>
                      </span>
                    {:else}
                      <button
                        class="case"
                        class:choisie
                        title={remplir(t.emplacement_k, { n: place + 1 })}
                        disabled={debut}
                        onclick={() => basculer({ genre: 'piece', ligne: i, piece, place })}
                      >
                        <span class="num">{place + 1}</span>
                        <img src={PHOTOS_PIECES[piece]} alt="" />
                        <span class="cg" style:color={COULEURS_GENERATION[generation]}>{generations[generation]}</span>
                        <span class="cv">{nombre(forcePiece(catalogue, piece, generation))}<small> {UNITES[piece]}</small></span>
                      </button>
                    {/if}
                  {/each}
                  {#if vue.centrale.prochain_emplacement_niveau !== undefined}
                    <span class="case ferme" title={remplir(t.emplacement_ferme, { n: places + 1, niveau: vue.centrale.prochain_emplacement_niveau })}>
                      <span class="num">{places + 1}</span>
                      <Icone trace={SIGNES.cadenas} taille={15} />
                      <span class="cl">{remplir(t.case_niveau, { niveau: vue.centrale.prochain_emplacement_niveau })}</span>
                    </span>
                  {/if}
                </div>
                {#if piece === 'pompe'}
                  <!-- D906 : la marche des pompes, dans leur carte. -->
                  <div class="marche" role="group" aria-label={t.sources.marche}>
                    {#each [false, true] as arretees (arretees)}
                      {@const pris = ligne.pompes_arretees === arretees}
                      <button class:pris aria-pressed={pris} disabled={jeu.occupe || debut || pris} onclick={() => void agir(pompes(i, arretees))}>
                        {arretees ? t.sources.arretees : t.sources.en_marche}
                      </button>
                    {/each}
                  </div>
                {:else if piece === 'chaudiere' && mode !== 'chaudiere'}
                  <!-- D907 (Preda : « pour la chaudière je dois pouvoir couper l'alimentation en carburant ») : coupé,
                       les chaudières ne brûlent que le gaz de l'abonnement réservé à la ligne. -->
                  <div class="marche" role="group" aria-label={t.sources.alimentation}>
                    {#each [false, true] as coupe (coupe)}
                      {@const pris = ligne.combustible_coupe === coupe}
                      <button class:pris class:coupe aria-pressed={pris} disabled={jeu.occupe || debut || pris} onclick={() => void agir({ type: 'couper_combustible', ligne: i, coupe })}>
                        {coupe ? t.sources.combustible_coupe : t.sources.combustible_ouvert}
                      </button>
                    {/each}
                  </div>
                {/if}
                </div>
                {#if piece !== 'turbine' && abonne(piece === 'pompe' ? 'eau' : 'gaz')}
                  <!-- D906 (Preda : « un encart dédié à l'abonnement avec le réglage de combien je veux allouer par
                       rapport à la capacité que me permet mon abonnement ») : l'eau sous les pompes, le gaz sous les chaudières. -->
                  {@const id = piece === 'pompe' ? 'eau' : 'gaz'}
                  {@const cle = `${i}-${id}`}
                  {@const valeur = brouillon[cle] ?? partDe(ligne, id)}
                  {@const max = maxPour(ligne, id)}
                  <!-- D907 : l'encart n'apparaît qu'avec un abonnement en cours (Preda). -->
                  <div class="encart {id}" class:actif={partDe(ligne, id) > 0 && !(id === 'eau' && ligne.abo_eau_coupe)}>
                    <p class="et">
                      <span class="voyant" aria-hidden="true"></span>{id === 'eau' ? ta.eau : ta.gaz}
                      {#if id === 'eau'}
                        <button
                          class="en-regl"
                          aria-pressed={estSelection({ genre: 'abo_eau', ligne: i })}
                          disabled={debut}
                          onclick={() => basculer({ genre: 'abo_eau', ligne: i })}
                        >
                          {t.reglages_etage}
                        </button>
                      {/if}
                    </p>
                    {#if id === 'eau'}
                      <!-- D917 (Preda : « un bouton pour activer ou désactiver l'abonnement eau pour la ligne, et un réglage
                           pour choisir la quantité voulue, qui s'ouvre dans le panneau pour confirmer ») -->
                      <p class="enote">
                        {remplir(ta.part_ligne, { n: nombre(partDe(ligne, 'eau')), max: nombre(max), unite: UNITE_ABO.eau })}
                      </p>
                      <p class="enote">
                        {remplir(ta.recu_ligne, { n: nombre(recuPar(calcul, 'eau'), 1), unite: UNITE_ABO.eau })} ·
                        {remplir(ta.sur_abonnement, { n: nombre(capaciteAbo('eau')), unite: UNITE_ABO.eau })}
                      </p>
                      {#if ligne.abo_eau_fin > vue.maintenant}
                        <p class="enote wa">{remplir(ta.attente, { temps: dureeJeuReel(ligne.abo_eau_fin - vue.maintenant) })}</p>
                      {:else if !debut}
                        <!-- D932 (Preda : « 5 min pour tout le reste y compris activé/désactivé, avec une alerte pour prévenir ») -->
                        <p class="enote wa">{remplir(ta.prevenir, { temps: dureeJeuReel(jeu.catalogue!.centrale.delai_abonnement_s) })}</p>
                      {/if}
                      <div class="marche" role="group" aria-label={ta.eau}>
                        {#each [false, true] as coupe (coupe)}
                          {@const pris = ligne.abo_eau_coupe === coupe}
                          <button class:pris class:coupe aria-pressed={pris} disabled={jeu.occupe || debut || pris || ligne.abo_eau_fin > vue.maintenant} onclick={() => void agir({ type: 'couper_abonnement_eau', ligne: i, coupe })}>
                            {coupe ? t.entree.desactive : t.entree.active}
                          </button>
                        {/each}
                      </div>
                    {:else}
                      <label class="curseur">
                        <span class="enote">{remplir(ta.part, { unite: UNITE_ABO[id] })}</span>
                        <input
                          type="range"
                          min="0"
                          max={Math.max(max, valeur)}
                          step={PAS_ABO[id]}
                          value={valeur}
                          disabled={jeu.occupe || debut || !libre}
                          oninput={(ev) => (brouillon[cle] = Number(ev.currentTarget.value))}
                          onchange={(ev) => allouer(i, id, Number(ev.currentTarget.value))}
                        />
                        <span class="valeur"><b>{nombre(valeur)}</b> / {nombre(max)} {UNITE_ABO[id]}</span>
                      </label>
                      <p class="enote">
                        {remplir(ta.recu_ligne, { n: nombre(recuPar(calcul, id), 1), unite: UNITE_ABO[id] })} ·
                        {remplir(ta.sur_abonnement, { n: nombre(capaciteAbo(id)), unite: UNITE_ABO[id] })}
                      </p>
                    {/if}
                  </div>
                {/if}
                {#if piece === 'chaudiere' && !debut}
                  <!-- D943 (Preda, Q-K139 : « le module de ravitaillement est par ligne, on peut lui donner un seuil ou une
                       quantité définie ») : il remplit le stock de la Centrale depuis l'Entrepôt ; sa fiche s'ouvre dans le panneau. -->
                  {@const rav = ligne.ravitaillement ?? null}
                  <div class="encart ravitaillement" class:actif={rav !== null}>
                    <p class="et">
                      <span class="voyant" aria-hidden="true"></span>{tml.bouton_ravitaillement}
                      <button
                        class="en-regl"
                        aria-pressed={estSelection({ genre: 'module_ligne', batiment: 'centrale', ligne: i })}
                        onclick={() => basculer({ genre: 'module_ligne', batiment: 'centrale', ligne: i })}
                      >
                        {t.reglages_etage}
                      </button>
                    </p>
                    <p class="enote">
                      {rav
                        ? `${remplir(tml.seuil, { pct: nombre(rav.seuil_pct) })} · ${rav.quantite_kg != null ? `${nombre(rav.quantite_kg)} kg` : tml.plein}`
                        : tml.sans_module}
                    </p>
                  </div>
                {/if}
                {#if piece === 'pompe' && mode === 'pompe'}
                  <!-- D916 (Preda : « dans la ligne 1, dans la colonne où il y a l'abonnement eau, mets en dessous une
                       catégorie nappe phréatique avec un choix, par exemple nappe de surface 50 m³ ; plus tard, quand le joueur
                       aura fait la recherche, il pourra choisir nappe à 50 m, 500 m… ») : la nappe borne le débit des pompes. -->
                  <!-- D917 (Preda : « le choix de la nappe se fait depuis un bouton Réglages qui s'ouvre dans un panneau, avec un
                       délai avant de pouvoir en changer ») -->
                  {@const n = catalogue.centrale.nappe[ligne.nappe]}
                  <div class="encart nappe actif">
                    <p class="et">
                      <span class="voyant" aria-hidden="true"></span>{ta.nappe}
                      <button
                        class="en-regl"
                        aria-pressed={estSelection({ genre: 'nappe', ligne: i })}
                        disabled={debut}
                        onclick={() => basculer({ genre: 'nappe', ligne: i })}
                      >
                        {t.reglages_etage}
                      </button>
                    </p>
                    {#if n}
                      <p class="nappe-nom"><b>{nomsNappes[n.id] ?? n.id}</b> · {remplir(ta.jusqu_a, { n: nombre(n.debit_m3h) })}</p>
                    {/if}
                    <p class="enote">{remplir(ta.aspire_ligne, { n: nombre(calcul?.eau_pompes_m3h ?? 0, 1) })}</p>
                    {#if ligne.nappe_fin > vue.maintenant}
                      <p class="enote wa">{remplir(ta.attente_nappe, { temps: dureeJeuReel(ligne.nappe_fin - vue.maintenant) })}</p>
                    {/if}
                  </div>
                {/if}
              </div>
              {#if !seul}
              <div class="fleche" style:--col={2 * e + 2} aria-hidden="true">
                <!-- D884, D886 : ce qui passe d'un étage à l'autre (l'eau, la vapeur, puis le courant) ; les chiffres sont
                     sur les cartes. -->
                <svg width="72" height="12" viewBox="0 0 72 12" style:color={FLUX[piece]}>
                  <path d="M2 6h64" stroke="currentColor" stroke-opacity=".6" stroke-width="1.5" stroke-dasharray="4 4" />
                  <path d="M62 1l6 5-6 5" fill="none" stroke="currentColor" stroke-width="1.5" />
                </svg>
                <span class="quoi">{t.flux_noms[piece]}</span>
              </div>
              {/if}
            {/each}
            {#if !seul}
            <div class="etage-tete prod" style:--col={7} style:--etage="1 / -1">
              <p><span class="k">{t.production}</span></p>
              <span class="barre"><span style:width="100%"></span></span>
            </div>
            <div class="corps prod" style:--col={7} style:--etage="1 / -1">
              <div class="sortie">
                <p class="total">
                  <span class="net">{nombre((calcul?.mw ?? 0) - (calcul?.pompe_mw ?? 0), 1)}</span>
                  <span class="k">{t.mw_nets}</span>
                </p>
                <dl>
                  <dt>{t.brut}</dt>
                  <dd>{mw(calcul?.mw ?? 0)}</dd>
                  <dt>{ligne.pompes.filter((g) => g !== null).length > 1 ? t.pompes : nomObjet('pompe')}</dt>
                  <dd>{(calcul?.pompe_mw ?? 0) > 0 ? `− ${mw(calcul?.pompe_mw ?? 0)}` : mw(0)}</dd>
                </dl>
              </div>
            </div>
            {/if}
          </div>
          {#if mode === 'tout'}
          <footer class="pied">
            <p><Icone trace={INFO} taille={16} /> {t.ligne_aide}</p>
            <button
              class="btn sm ghost"
              aria-pressed={estSelection({ genre: 'combustibles', ligne: i })}
              disabled={debut}
              onclick={() => basculer({ genre: 'combustibles', ligne: i })}
            >
              {ligne.priorites === null ? t.reglages_suivis : t.reglages_ligne}
            </button>
          </footer>
          {/if}
        {/if}
      </article>
    {/each}
    </div>
    {/if}
    {#if vue.centrale.prochaine_ligne_niveau !== undefined}
      <p class="ligne-fermee">
        <Icone trace={SIGNES.cadenas} taille={16} />
        {remplir(t.prochaine_ligne, { n: centrale.lignes.length + 1, niveau: vue.centrale.prochaine_ligne_niveau })}
      </p>
    {/if}
  </div>
</section>


<style>
  .salle,
  .abonnement {
    container-type: inline-size;
  }
  /* V5 (15) : le fond sombre des autres bâtiments. D917 (Preda : « le fond de la salle des machines doit être sombre ») :
     presque opaque, la photo du bâtiment ne passe plus au travers. */
  .panel.salle,
  .panel.abonnement {
    background: rgba(3, 7, 15, 0.96);
    backdrop-filter: blur(12px);
  }
  small {
    font-size: 0.62em;
    color: #8fb0d3;
  }
  .k {
    font: 600 12px/1.2 var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  .ph > .btn {
    margin-left: auto;
  }
  .btn[aria-pressed='true'] {
    border-color: #43d1ff;
    color: #e8f3ff;
  }

  /* Chaque ligne est une carte, avec la couleur de la Centrale sur le côté (D572). */
  .ligne {
    display: flex;
    flex-direction: column;
    gap: 14px;
    padding: 12px 16px 14px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    border-left: 2px solid rgba(255, 181, 71, 0.75);
    background: rgba(255, 255, 255, 0.02);
  }
  .ligne.ok {
    border-left-color: #5fe0a0;
  }
  .ligne.ko {
    border-left-color: #ff5d6c;
  }
  .ligne + .ligne {
    margin-top: 10px;
  }
  /* Toute la largeur de l'en-tête rabat la ligne. */
  .rabat {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    letter-spacing: inherit;
    text-transform: inherit;
    cursor: pointer;
  }
  .rabat::after {
    content: '';
    position: absolute;
    inset: 0;
  }
  .lh2 {
    position: relative;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    column-gap: 12px;
    row-gap: 2px;
  }
  h4 {
    font-size: 15px;
    letter-spacing: 3px;
  }
  .puce {
    padding: 1px 7px;
    border: 1px solid currentColor;
    font: 700 11px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
  }
  .lsub {
    margin-left: auto;
    font-size: 13px;
    color: #8fb0d3;
  }
  .lsub .wa {
    color: #ffb547;
  }
  .mwl {
    font: 18px/1 var(--mono);
    color: #e8f3ff;
  }
  .verrou {
    display: flex;
    align-items: center;
    gap: 7px;
    font: 12px var(--mono);
    color: #ffcf7a;
  }

  /* Les étages. Étroit : l'un sous l'autre, l'eau qui descend ; large : côte à côte comme la
     maquette v4, les têtes sur une rangée, les pièces et les flux sur la suivante. */
  .etages {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    row-gap: 8px;
  }
  .etage-tete p {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 8px;
  }
  .barre {
    display: block;
    height: 3px;
    margin-top: 8px;
    background: rgba(120, 190, 255, 0.12);
  }
  .barre > span {
    display: block;
    height: 3px;
    background: rgba(143, 176, 211, 0.7);
  }
  .etage-tete.prod .k {
    color: #5fe0a0;
  }
  .etage-tete.prod .barre > span {
    background: rgba(95, 224, 160, 0.6);
  }
  .corps {
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-width: 0;
  }
  /* D883 (maquette de Preda) : la grande carte de l'étage, son « Réglages », et dessous les petites cases
     de ses emplacements. */
  .piece.frein {
    border-color: rgba(255, 181, 71, 0.7);
  }
  .regl {
    position: absolute;
    z-index: 1;
    top: 8px;
    right: 8px;
    background: rgba(2, 6, 14, 0.78);
    padding: 3px 8px;
    border: 1px solid rgba(120, 190, 255, 0.3);
    font: 600 10.5px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
    color: #c9dbef;
  }
  .ouvrir:hover:not(:disabled) .regl,
  .piece.choisie .regl {
    background: rgba(4, 10, 22, 0.92);
    border-color: #43d1ff;
    color: #43d1ff;
  }
  .cases {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(70px, 1fr));
    gap: 6px;
  }
  .case {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: flex-end;
    gap: 2px;
    aspect-ratio: 1;
    padding: 6px 4px;
    overflow: hidden;
    border: 1px solid rgba(120, 190, 255, 0.28);
    background: rgba(4, 10, 22, 0.9);
    color: #e8f3ff;
    text-align: center;
    cursor: pointer;
    transition:
      border-color 0.15s,
      box-shadow 0.15s;
  }
  .case img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    opacity: 0.45;
  }
  .case::after {
    content: '';
    position: absolute;
    inset: 0;
    background: linear-gradient(180deg, transparent 30%, rgba(4, 10, 22, 0.92));
  }
  .case > :not(img) {
    position: relative;
    z-index: 1;
  }
  .case.libre {
    cursor: default;
  }
  .case.libre,
  .case.ferme {
    justify-content: center;
    gap: 6px;
    border-style: dashed;
    background: rgba(4, 10, 22, 0.45);
    color: #9fb6d3;
  }
  .case.libre::after,
  .case.ferme::after {
    content: none;
  }
  .case.ferme {
    border-color: rgba(120, 190, 255, 0.14);
    color: #6f88a8;
    cursor: default;
  }
  .num {
    position: absolute !important;
    top: 4px;
    left: 6px;
    font: 600 10px var(--mono);
    color: #7d95b8;
  }
  .cl {
    font-size: 10.5px;
    line-height: 1.2;
  }
  .cg {
    font: 700 10px var(--titre);
    letter-spacing: 1px;
    text-transform: uppercase;
  }
  .cv {
    font: 14px/1 var(--mono);
    white-space: nowrap;
  }
  .quoi {
    color: inherit !important;
    font: 600 9.5px var(--titre);
    letter-spacing: 1.2px;
    text-transform: uppercase;
    color: #7d95b8;
  }
  .fleche {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 10px;
    padding: 2px 0 6px;
  }
  .fleche svg {
    transform: rotate(90deg);
    width: 36px;
  }

  /* La grande carte de l'étage (D883). */
  .piece {
    display: flex;
    flex-direction: column;
    padding: 0;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: rgba(4, 10, 22, 0.9);
    color: #e8f3ff;
    text-align: left;
    transition:
      border-color 0.15s,
      box-shadow 0.15s;
  }
  /* D906 : le haut de la carte (photo, chiffres) ouvre les réglages de l'étage ; ses cases sont dessous, dedans. */
  .ouvrir {
    display: flex;
    flex-direction: column;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .piece .cases {
    padding: 0 12px 12px;
  }
  .piece:has(.ouvrir:hover:not(:disabled)),
  .piece.choisie,
  .case:hover,
  .case.choisie {
    border-color: #43d1ff;
    box-shadow: 0 10px 28px rgba(67, 209, 255, 0.18);
  }
  .photo {
    position: relative;
    display: block;
    aspect-ratio: 2 / 1;
    overflow: hidden;
  }
  .photo img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .photo::after {
    content: '';
    position: absolute;
    inset: 0;
    background: linear-gradient(180deg, transparent 55%, rgba(4, 10, 22, 0.9));
  }
  .titre-etage {
    font: 600 12px var(--titre);
    letter-spacing: 1.8px;
    text-transform: uppercase;
    color: #c9dbef;
  }
  .donne {
    display: flex;
    align-items: baseline;
    flex-wrap: wrap;
    gap: 2px 6px;
    color: var(--flux);
  }
  .donne .gros {
    font: 26px/1 var(--mono);
  }
  .donne .unite {
    font-size: 12.5px;
    color: var(--flux);
    opacity: 0.85;
  }
  .donne.arret {
    color: #6f88a8;
  }
  .donne.arret .unite {
    color: #6f88a8;
  }
  .usage {
    display: block;
    height: 4px;
    margin-top: 2px;
    background: rgba(120, 190, 255, 0.12);
  }
  .usage > span {
    display: block;
    height: 100%;
    background: var(--flux);
    opacity: 0.75;
  }
  .usage.frein > span {
    background: #ffb547;
    opacity: 1;
  }
  .ouvrir.fixe {
    cursor: default;
  }
  .bilan-ch {
    display: flex;
    flex-direction: column;
    gap: 4px;
    margin-top: 4px;
    padding-top: 8px;
    border-top: 1px solid rgba(120, 190, 255, 0.12);
    font-size: 12px;
    color: #a9bfd8;
  }
  .bilan-ch .r {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 10px;
  }
  .bilan-ch .v {
    text-align: right;
  }
  .bilan-ch b {
    font: 400 12px var(--mono);
    color: #e8f3ff;
  }
  .bilan-ch .wa b {
    color: #ffb547;
  }
  .usage-txt {
    font-size: 11.5px;
    color: #8fa6c2;
  }
  .usage-txt.frein {
    color: #ffb547;
  }
  .recoit {
    display: flex;
    flex-direction: column;
    gap: 2px;
    margin-top: 4px;
    padding-top: 8px;
    border-top: 1px solid rgba(120, 190, 255, 0.12);
    font-size: 12px;
    line-height: 1.35;
    color: #a9bfd8;
  }
  .fl {
    font: 600 10px var(--titre);
    letter-spacing: 1.2px;
    text-transform: uppercase;
    color: #6f88a8;
  }
  .texte {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 10px 12px 12px;
    min-width: 0;
  }
  .ouvrir:disabled,
  .case:disabled {
    cursor: default;
    box-shadow: none;
  }

  /* D906 : la marche des pompes, dans leur carte. */
  .marche {
    display: flex;
    margin: 0 12px 12px;
    border: 1px solid rgba(120, 190, 255, 0.25);
  }
  .marche button {
    flex: 1;
    padding: 6px 10px;
    border: 0;
    background: rgba(4, 10, 22, 0.6);
    color: #c9dbef;
    font: 600 11px var(--titre);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    cursor: pointer;
  }
  .marche button + button {
    border-left: 1px solid rgba(120, 190, 255, 0.25);
  }
  .marche button.pris {
    color: #04101c;
    background: #5fe0a0;
    cursor: default;
  }
  .marche button.pris.coupe {
    background: #ffb547;
  }
  .marche button:disabled:not(.pris) {
    color: #5d7590;
    cursor: not-allowed;
  }

  /* D906 : l'encart de l'abonnement d'une colonne, et la ligne qui les résume. */
  .encart,
  .res {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 10px 12px;
    border: 1px solid rgba(120, 190, 255, 0.18);
    background: rgba(4, 10, 22, 0.75);
  }
  .encart.eau.actif,
  .res.eau.actif {
    border-color: rgba(79, 184, 255, 0.6);
  }
  .encart.gaz.actif,
  .res.gaz.actif {
    border-color: rgba(255, 181, 71, 0.6);
  }
  .res.elec.actif {
    border-color: rgba(255, 209, 102, 0.6);
  }
  .encart.ravitaillement.actif {
    border-color: rgba(63, 214, 198, 0.6);
  }
  .ravitaillement.actif .voyant {
    background: #3fd6c6;
    box-shadow: 0 0 6px #3fd6c6;
  }
  .encart.nappe {
    border-color: rgba(63, 214, 198, 0.6);
  }
  .nappe-nom {
    margin: 0;
    font-size: 12.5px;
    color: #a9bfd8;
  }
  .nappe-nom b {
    font-weight: 600;
    color: #e8f3ff;
  }
  .et .en-regl {
    margin-left: auto;
  }
  .enote.wa {
    color: #ffb547;
  }
  .encart .marche {
    margin: 2px 0 0;
  }
  .nappe.actif .voyant {
    background: #3fd6c6;
    box-shadow: 0 0 6px #3fd6c6;
  }
  .et,
  .res-nom {
    display: flex;
    align-items: center;
    gap: 7px;
    font: 600 11px var(--titre);
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: #c9dbef;
  }
  .voyant {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: #2a3a50;
  }
  .eau.actif .voyant {
    background: #4fb8ff;
    box-shadow: 0 0 6px #4fb8ff;
  }
  .gaz.actif .voyant {
    background: #ffb547;
    box-shadow: 0 0 6px #ffb547;
  }
  .elec.actif .voyant {
    background: #ffd166;
    box-shadow: 0 0 6px #ffd166;
  }
  .enote,
  .res-chiffres {
    font-size: 12px;
    line-height: 1.35;
    color: #a9bfd8;
  }
  .res-chiffres {
    display: flex;
    flex-wrap: wrap;
    gap: 2px 12px;
  }
  .res-chiffres b,
  .valeur b {
    font-family: var(--mono);
    font-weight: 400;
    color: #e8f3ff;
  }
  .curseur {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .curseur input {
    width: 100%;
    accent-color: #43d1ff;
  }
  .encart.gaz .curseur input {
    accent-color: #ffb547;
  }
  .valeur {
    font: 12px var(--mono);
    color: #8fb0d3;
  }
  .resume {
    margin-bottom: 12px;
  }
  /* D908 : sur une sous-page, la seule colonne de l'étage ; sur Machines, les trois abonnements côte à côte. */
  .resume.trois {
    grid-template-columns: repeat(3, minmax(0, 1fr));
    column-gap: 12px;
  }
  .resume.un {
    grid-template-columns: minmax(0, 1fr);
  }
  .abonnement .resume {
    margin-bottom: 0;
  }
  .resume.trois .res,
  .resume.un .res {
    grid-row: auto;
    grid-column: auto;
  }
  /* D910 : sur une sous-page d'étage, une ligne par rangée ; à gauche ce qui alimente l'étage (ce qui lui est
     envoyé, l'abonnement), à droite sa carte couchée : la photo et les chiffres, puis ses emplacements et sa marche. */
  .lignes.seul {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .etages.un {
    grid-template-columns: minmax(210px, 250px) minmax(0, 1fr);
    column-gap: 14px;
    row-gap: 10px;
    align-items: start;
  }
  .etages.un:not(:has(.entree, .encart)) {
    grid-template-columns: minmax(0, 1fr);
  }
  .etages.un .corps {
    display: contents;
  }
  .etages.un .piece {
    grid-column: -2;
    grid-row: 1 / span 2;
    display: grid;
    grid-template-columns: minmax(0, 1.25fr) minmax(0, 1fr);
    align-items: start;
  }
  .etages.un .encart {
    grid-column: 1;
  }
  .etages.un .ouvrir {
    grid-row: 1 / span 2;
    flex-direction: row;
    align-self: stretch;
    border-right: 1px solid rgba(120, 190, 255, 0.14);
  }
  .etages.un .photo {
    flex: none;
    width: 150px;
    aspect-ratio: auto;
    min-height: 140px;
  }
  .etages.un .photo::after {
    background: linear-gradient(90deg, transparent 55%, rgba(4, 10, 22, 0.9));
  }
  .etages.un .texte {
    flex: 1;
    justify-content: center;
  }
  .etages.un .piece .cases {
    grid-column: 2;
    padding: 12px 12px 10px;
  }
  .etages.un .piece .marche {
    grid-column: 2;
  }
  /* D909 : la colonne d'entrée à gauche de la carte de l'étage. */
  .entree {
    grid-row: 1;
    grid-column: 1;
    display: flex;
    flex-direction: column;
    gap: 10px;
    align-self: start;
  }
  .en-boite {
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding: 10px 12px;
    border: 1px solid rgba(120, 190, 255, 0.18);
    border-left: 3px solid var(--flux);
    background: rgba(4, 10, 22, 0.75);
  }
  .en-t {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    margin-bottom: 2px;
    font: 600 11px var(--titre);
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: #c9dbef;
  }
  .en-regl {
    padding: 3px 8px;
    border: 1px solid rgba(120, 190, 255, 0.35);
    background: rgba(2, 6, 14, 0.7);
    color: #c9dbef;
    font: 600 10.5px var(--titre);
    letter-spacing: 0.1em;
    text-transform: uppercase;
    cursor: pointer;
  }
  .en-regl:hover:not(:disabled),
  .en-regl[aria-pressed='true'] {
    border-color: #43d1ff;
    color: #43d1ff;
  }
  .en-boite .marche {
    margin: 6px 0 0;
  }
  .en-v {
    font-size: 12px;
    color: #a9bfd8;
  }
  .en-v b {
    font: 400 20px var(--mono);
    color: var(--flux);
  }
  .en-nom {
    font-size: 13px;
    color: #e8f3ff;
  }
  .entree small {
    font-size: 11.5px;
    color: #8fb0d3;
  }
  .entree small.wa {
    color: #ffb547;
  }

  /* D908 : le résumé des lignes (Machines). */
  .rl-liste {
    display: flex;
    flex-direction: column;
    gap: 10px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .rl {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 12px 14px;
    border: 1px solid rgba(120, 190, 255, 0.18);
    border-left: 3px solid #5d7590;
    background: rgba(4, 10, 22, 0.75);
  }
  .rl.ok {
    border-left-color: #5fe0a0;
  }
  .rl.moyen {
    border-left-color: #ffb547;
  }
  .rl.ko {
    border-left-color: #ff6b6b;
  }
  .rl-tete {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 12px;
  }
  .rl-nom {
    font: 700 15px var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
  }
  .rl-etages {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 18px minmax(0, 1fr) 18px minmax(0, 1fr) minmax(120px, 160px);
    align-items: stretch;
    gap: 8px;
  }
  .rl-fl {
    align-self: center;
    font: 700 20px var(--titre);
    text-align: center;
  }
  .rl-etage {
    display: flex;
    flex-direction: column;
    gap: 5px;
    padding: 8px 10px;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: rgba(2, 6, 14, 0.6);
    color: #e8f3ff;
    text-align: left;
    cursor: pointer;
  }
  .rl-etage:hover {
    border-color: rgba(67, 209, 255, 0.7);
  }
  .rl-etage.frein {
    border-color: rgba(255, 181, 71, 0.6);
  }
  .rl-v {
    font-size: 12px;
    color: #a9bfd8;
  }
  .rl-v b {
    font: 400 22px var(--mono);
    color: var(--flux);
  }
  .rl-net {
    display: flex;
    flex-direction: column;
    justify-content: center;
    align-items: flex-end;
  }
  .rl-net b {
    font: 400 26px var(--mono);
    color: #ffd166;
  }

  /* La production de la ligne, au bout. */
  .sortie {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 16px 16px 12px;
    border: 1px solid rgba(95, 224, 160, 0.35);
    background: linear-gradient(180deg, rgba(95, 224, 160, 0.1), rgba(4, 10, 22, 0.75) 70%);
  }
  .total {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .net {
    font: 44px/0.95 var(--mono);
    color: #f4fff9;
  }
  .sortie .k {
    color: #5fe0a0;
  }
  dl {
    display: grid;
    grid-template-columns: 1fr auto;
    margin-top: 10px;
    font-size: 13px;
    color: #c9dbef;
  }
  dt,
  dd {
    padding: 6px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.14);
  }
  dd {
    font-family: var(--mono);
    text-align: right;
  }
  .pied {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding-top: 12px;
    border-top: 1px solid rgba(120, 190, 255, 0.14);
  }
  .pied p {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 13px;
    color: #c9dbef;
  }
  .ligne-fermee {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 12px;
    border: 1px dashed rgba(120, 190, 255, 0.22);
    font-size: 12px;
    color: #93abcc;
  }

  /* Entre les deux : les trois étages côte à côte, sans les flux, et la production dessous. */
  @container (min-width: 520px) and (max-width: 859.98px) {
    .etages {
      grid-template-columns: repeat(3, minmax(0, 1fr));
      column-gap: 12px;
      row-gap: 10px;
    }
    .res {
      grid-row: 1;
      grid-column: var(--etage);
    }
    .etage-tete {
      grid-row: 1;
      grid-column: var(--etage);
      display: flex;
      flex-direction: column;
      justify-content: flex-end;
    }
    .corps {
      grid-row: 1 / 3;
      grid-column: var(--etage);
    }
    .fleche {
      display: none;
    }
    .etage-tete.prod {
      grid-row: 3;
      margin-top: 6px;
    }
    .corps.prod {
      grid-row: 4;
    }
    .sortie {
      display: grid;
      grid-template-columns: auto minmax(0, 1fr);
      align-items: center;
      column-gap: 28px;
    }
    .sortie dl {
      margin-top: 0;
    }
  }

  @container (min-width: 860px) {
    .etages {
      grid-template-columns:
        minmax(0, 1fr) 84px minmax(0, 1fr) 84px minmax(0, 1fr) 84px
        minmax(170px, 220px);
      row-gap: 14px;
    }
    /* Une tête qui passe sur deux lignes (« bride la ligne ») garde sa barre alignée sur les autres. */
    .etage-tete {
      grid-row: 1;
      grid-column: var(--col);
      display: flex;
      flex-direction: column;
      justify-content: flex-end;
    }
    .corps {
      grid-row: 1 / 3;
      grid-column: var(--col);
    }
    .corps.prod {
      grid-row: 2;
    }
    .res {
      grid-row: 1;
      grid-column: var(--col);
    }
    .fleche {
      grid-row: 1 / 3;
      grid-column: var(--col);
      flex-direction: column;
      align-self: start;
      gap: 6px;
      margin-top: 72px;
      padding: 0;
    }
    .fleche svg {
      transform: none;
      width: 72px;
    }
  }
  /* V5 (5) : écran bas, les cartes des machines s'élargissent (flèches plus courtes, têtes sur une ligne). */
  @media (max-height: 860px) {
    @container (min-width: 860px) {
      .etages {
        grid-template-columns:
          minmax(0, 1fr) 58px minmax(0, 1fr) 58px minmax(0, 1fr) 58px
          minmax(170px, 210px);
      }
      .fleche svg {
        width: 44px;
      }
      .debit {
        font-size: 11px;
      }
      .etage-tete p {
        white-space: nowrap;
      }
      .etage-tete .k {
        letter-spacing: 0.08em;
      }
    }
  }
  /* D1360 : en 1024 de large, « Chaudières » tient dans sa case. */
  @container (max-width: 599.98px) {
    .rl-etage {
      padding-left: 8px;
      padding-right: 8px;
    }
    .rl-etage .k {
      font-size: 11px;
      letter-spacing: 0.2px;
    }
  }
</style>
