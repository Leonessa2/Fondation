<script lang="ts">
  // La page d'un bastion du front de l'Essaim (D861, D862) : la même présentation que la vue Composant d'un véhicule
  // (Preda, 09/12) : les jetons de retour, la fiche (photo, identité, dépôt et état en jauges), puis ses composants
  // en lignes comme des équipements (le Stockage avec ses cases) ; dessous l'effet sur le front, les colons qui l'ont
  // ravitaillé et les lots en route (D864) ; en bas, Nettoyer s'il est infecté (D889 : plus de Livrer ici).
  // Les commandes ouvertes, les réserves d'Alliance, les tourelles et le front sur 3 jours viendront ensuite.
  import { onMount } from 'svelte';
  import { api } from '../../lib/api';
  import { gererBastion, heure, jeu, nomObjet, resumeStructure } from '../../lib/base.svelte';
  import ResumeCombat from './ResumeCombat.svelte';
  import { coordonnees } from '../../lib/carte';
  import { niveauCouvee, repousse, santeRuche } from '../../lib/combat.svelte';
  import { cheminBastion, cheminCouvee, cheminVue } from '../../lib/ecrans';
  import { aller } from '../../lib/etat.svelte';
  import { duree, nombre, poids, remplir } from '../../lib/format';
  import {
    aSecDans,
    bastions,
    bilanH,
    COULEURS_FRONT,
    enService,
    etatBastion,
    fourniH,
    infecte,
    nomBastion,
    puiseH,
    routeLot,
    ravitaillement,
    regles,
    statutBastion,
    superviseurProche,
    robotsBastion,
  } from '../../lib/front';
  import { texteChantier } from '../../lib/chantierEtat';
  import ReparerAvecFlotte from './ReparerAvecFlotte.svelte';
  import type { FlotteReparatrice } from '../../types/FlotteReparatrice';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { BANNIERES, IMAGES, photoObjet } from '../../lib/images';
  import { generationTourelle } from '../../lib/tourelles';
  import { CASERNE, COMMANDEMENT, DEPOT, effetEtat, emplacements as emplacementsEnceinte, ENCEINTE, GENERATEUR, niveauEtat, niveauMaxEtat, niveauStructure, PREDACIENS_PAR_ESCOUADE, regionBastion } from '../../lib/batimentsEtat';
  import { magasinEtat } from '../../lib/missiles';
  import { nomRegion } from '../../lib/regions';
  import { ui } from '../../lib/interface.svelte';
  import Lien from '../../lib/Lien.svelte';
  import { etatEscouades } from '../../lib/flottes';
  import textes from '../../textes/fr.json';
  import type { FrontBastion } from '../../types/FrontBastion';
  import type { GesteBastion } from '../../types/GesteBastion';
  import type { VueBase } from '../../types/VueBase';
  import { nomStructure } from '../../lib/villes';
  import imageBastion from '../../images/front_bastion.jpg';
  import NettoyerBastion from './NettoyerBastion.svelte';
  import GestesEntrepot from './GestesEntrepot.svelte';
  import ZoneStockage from './ZoneStockage.svelte';
  import { numeroCouvee } from '../../lib/couvees';

  let { vue, numero, admin = false }: { vue: VueBase; numero: number; admin?: boolean } = $props();
  const contre = $derived(magasinEtat(vue, `bastion:${numero}`));

  const t = textes.jeu.front;
  const tv = textes.jeu.vehicule;
  // D891 : les règles de la planète, les bâtiments des bastions au niveau des chantiers de la Capitale ; D937 : ceux
  // de sa région.
  const r = $derived(regles(numero));
  const region = $derived(regionBastion(numero));
  const fiche = $derived(bastions()[numero] ?? null);
  const nom = $derived(nomBastion(numero));
  // D1169 : les flottes de Réparateurs de l'État envoyées sur lui.
  let reparateurs = $state<FlotteReparatrice[]>([]);
  $effect(() => {
    const cible = `bastion:${numero}`;
    void vue.maintenant;
    api
      .chantiersEtat(jeu.planete)
      .then((liste) => (reparateurs = liste.find((c) => c.id === cible)?.reparateurs ?? []))
      .catch(() => (reparateurs = []));
  });
  // L'heure, pour que les stocks baissent à l'écran entre deux réponses du serveur.
  let instant = $state(Math.floor(heure()));
  onMount(() => {
    const minuteur = setInterval(() => (instant = Math.floor(heure())), 5000);
    return () => clearInterval(minuteur);
  });
  const b = $derived(etatBastion(vue, numero, instant));
  // D1198 (Preda, 18/12) : un compte admin gère le bastion comme un joueur qui en aurait la charge ; personne ne
  // s'en charge : l'automatique (ce qui arrive s'installe).
  const tg = textes.jeu.gestion_etat;
  const gestion = $derived(b.gestion ?? {});
  /** D1431 : l'état de ses escouades, blessées aux combats. */
  const etatTroupes = $derived(etatEscouades(gestion.blesses, instant));
  const gere = $derived(gestion.gerant != null && gestion.gere_le != null && vue.maintenant - gestion.gere_le < r.gestion_abandon_h * 3600);
  function geste(g: GesteBastion, message: string) {
    void gererBastion(numero, g, message);
  }
  const statut = $derived(statutBastion(vue, numero, b));
  const couleur = $derived(COULEURS_FRONT[statut]);
  const ravit = $derived(ravitaillement(b, numero));
  const sec = $derived(aSecDans(b, numero));
  const service = $derived(enService(vue, numero));
  const sup = $derived(fiche ? superviseurProche(fiche.point as [number, number]) : null);
  // D864, D1155 : la route des trains d'État de la Capitale, sans panne : « la Capitale, le Superviseur 2, le Superviseur 4… ».
  const chaine = $derived(fiche ? routeLot('capitale', fiche.point as [number, number]).map((id) => nomStructure(id, jeu.planete)).join(', ') : '');
  const puise = $derived(puiseH(b, numero));
  const fourni = $derived(fourniH(b, numero));
  const bilan = $derived(bilanH(b, numero));
  const sale = $derived(infecte(b));
  const signe = (n: number) => `${n >= 0 ? '+' : '−'}${nombre(Math.abs(n), 1)}`;
  const maxP = $derived(b.tombe_le != null ? r.reconstruction_plaques : r.plaques);

  // D898 : les hordes de l'Essaim qui marchent sur lui (de la base, pour la carte) et les coups reçus (du front).
  const approche = $derived((vue.etat.hordes ?? []).filter((h) => h.bastion === numero && h.arrivee > instant).sort((a, b) => a.arrivee - b.arrivee));
  const nUnites = (u: Array<[string, number]>) => u.reduce((s, [, n]) => s + n, 0);

  let front = $state<FrontBastion | null>(null);
  async function charger() {
    try {
      front = (await api.front())[numero] ?? null;
    } catch {
      front = null;
    }
  }
  $effect(() => {
    void numero;
    void vue.etat.livraisons_bastions?.length;
    charger();
  });

  let nettoyer = $state(false);
  /** D890 : ce que contient le Dépôt (carburant, plaques) ; les munitions sont dans le stockage de l'Enceinte,
   *  comme au Périmètre d'une base. */
  const plaqueKg = jeu.catalogue!.objets.objet.find((o) => o.id === 'plaque')?.poids_kg ?? 1;
  const contenuDepot = $derived(
    (
      [
        ['carburant', b.carburant_kg],
        ['plaque', b.plaques],
      ] as [string, number][]
    ).filter(([, q]) => q > 1e-6),
  );
  const chargeDepot = $derived(b.carburant_kg + b.plaques * plaqueKg);
  const capaciteDepot = $derived(r.carburant_kg + maxP * plaqueKg);
  const contenuMunitions = $derived((b.munitions_kg > 1e-6 ? [['munitions', b.munitions_kg]] : []) as [string, number][]);
  /** D890 : la garnison : les tourelles de l'Enceinte (front.toml). D891 : les emplacements, les opérateurs et les
   *  Prédaciens suivent le niveau de leur bâtiment (chantier de la Capitale). */
  const garnison = jeu.catalogue!.front.garnison;
  const ROMAINS = ['', 'I', 'II', 'III', 'IV', 'V'];
  const nEmplacements = $derived(emplacementsEnceinte(region));
  // D1158 : seules les tourelles posées (livrées par les trains de la Capitale) occupent leur emplacement.
  const nPosees = $derived(Math.floor((b.tourelles ?? nEmplacements) + 1e-6));
  const emplacements = $derived(Array.from({ length: nEmplacements }, (_, i) => (i < nPosees ? (garnison.tourelles[i] ?? null) : null)));
  const posees = $derived(emplacements.filter((x) => x !== null).length);
  const garnisonPosee = $derived(emplacements.filter((x): x is string => x !== null));
  const operateurs = $derived(effetEtat(COMMANDEMENT, region) ?? 0);
  const predaciens = $derived(effetEtat(CASERNE, region) ?? 0);
  /** Le niveau d'un bâtiment du bastion et ce qu'il lui donne (D891). */
  function pouvoir(id: string): string {
    const v = effetEtat(id, region) ?? 0;
    const tp = t.pouvoirs;
    if (id === DEPOT) return remplir(tp.depot, { pct: nombre(v) });
    if (id === ENCEINTE) return remplir(tp.enceinte, { pct: nombre(v), n: nEmplacements });
    if (id === GENERATEUR) return remplir(tp.generateur, { v: nombre(r.tenue_pct_h, 1) });
    if (id === COMMANDEMENT) return remplir(tp.commandement, { v: nombre(r.plaques_par_pct) });
    if (id === CASERNE) return remplir(tp.caserne, { n: nombre(r.escouades) });
    return '';
  }
  type Apport = { texte: string; ok?: boolean };
  /** Les composants du bastion (D862), comme les équipements d'un véhicule : ce qu'ils font, ce qu'ils prennent,
   *  leur état, qui suit le dépôt, la chaîne et les murs. */
  const composants = $derived.by((): { id: string; chantier: string; image: string | undefined; nom: string; role: string; jauge: string; pct: number; etat: string; ok: boolean; apports: Apport[] }[] => {
    const tc = t.comp;
    const tombe = b.tombe_le != null;
    const lots: Apport = b.coupe ? { texte: t.liaison_coupee, ok: false } : { texte: remplir(t.recoit, { m: poids(fourni[0]), c: poids(fourni[1]) }), ok: true };
    return [
      { id: 'depot', chantier: DEPOT, image: IMAGES.soute, nom: tc.depot.nom, role: tc.depot.role, jauge: t.ravitaillement_lib, pct: ravit, etat: tombe ? t.detruit : remplir(t.ravitaille_pct, { pct: Math.round(ravit) }), ok: !tombe && ravit >= r.seuil_pct, apports: tombe ? [] : [lots, { texte: remplir(t.conso_plaques, { q: nombre(r.plaques_capitale_h, 1), p: nombre(r.plaques_par_pct, 2) }) }] },
      { id: 'commandement', chantier: COMMANDEMENT, image: BANNIERES.commandement, nom: tc.commandement.nom, role: remplir(tc.commandement.role, { n: (sup?.numero ?? 0) + 1 }), jauge: t.liaison_lib, pct: tombe || b.coupe ? 0 : 100, etat: tombe ? t.detruit : b.coupe ? t.liaison_coupee : t.liaison, ok: !tombe && !b.coupe, apports: tombe ? [] : [{ texte: remplir(t.par_route, { route: chaine }), ok: !b.coupe }] },
      { id: 'generateur', chantier: GENERATEUR, image: BANNIERES.centrale, nom: tc.generateur.nom, role: tc.generateur.role, jauge: t.carburant, pct: tombe ? 0 : (b.carburant_kg / r.carburant_kg) * 100, etat: tombe ? t.detruit : b.carburant_kg > 1e-6 ? t.en_marche : t.a_l_arret, ok: !tombe && b.carburant_kg > 1e-6, apports: tombe ? [] : [{ texte: remplir(t.brule, { q: poids(puise[1]) }) }] },
      { id: 'enceinte', chantier: ENCEINTE, image: BANNIERES.perimetre, nom: tc.enceinte.nom, role: remplir(tc.enceinte.role, { n: posees, total: nEmplacements }), jauge: t.munitions, pct: tombe ? 0 : (b.munitions_kg / r.munitions_kg) * 100, etat: tombe ? t.detruit : b.munitions_kg > 1e-6 ? t.a_feu : t.sans_munitions, ok: !tombe && b.munitions_kg > 1e-6, apports: tombe ? [] : [{ texte: remplir(t.tire, { q: poids(r.munitions_tourelle_kg), n: posees }) }] },
      // D1167 : son Chantier, ses robots ouvriers qui posent les plaques de son dépôt.
      { id: 'chantier', chantier: '', image: BANNIERES.chantier, nom: textes.jeu.chantier_etat.nom, role: textes.jeu.chantier_etat.role, jauge: '', pct: 0, etat: tombe ? t.detruit : remplir(textes.jeu.chantier_etat.robots, { n: robotsBastion(b) }), ok: !tombe && robotsBastion(b) > 0 && b.plaques > 1e-6, apports: tombe ? [] : texteChantier({ robots: robotsBastion(b), plaques: b.plaques, plaques_par_pct: r.plaques_par_pct, seule_pct_h: r.tenue_pct_h, robot_pct_h: r.chantier.robot_pct_h, reparateurs }, b.etat_pct, vue.maintenant).split(' · ').map((texte) => ({ texte })) },
      { id: 'caserne', chantier: CASERNE, image: IMAGES.predaciens, nom: tc.caserne.nom, role: tc.caserne.role, jauge: '', pct: 0, etat: tombe ? t.detruit : remplir(t.predaciens_n, { n: nombre(predaciens) }), ok: !tombe, apports: [] },
    ];
  });
  const couleurStock = (part: number) => (part < r.seuil_pct / 100 ? '#ff6b78' : part < 0.5 ? '#ffb547' : '#5fe0a0');
  const role = $derived(fiche?.genre === 'nid' ? t.role_nid : fiche?.genre === 'repli' ? t.role_repli : t.role_actif);
  function voirCarte() {
    ui.lieuCarte = `bastion${numero}`;
    aller(cheminVue('planete', { genre: 'base' }));
  }
</script>

{#snippet jauge(libelle: string, valeur: string, pct: number, couleur = '#43d1ff')}
  <div class="jauge">
    <p><span>{libelle}</span><b>{valeur}</b></p>
    <span class="fil"><span style:width="{Math.min(100, Math.max(0, pct))}%" style:background={couleur}></span></span>
  </div>
{/snippet}

{#if fiche === null}
  <p class="introuvable">{remplir(t.titre, { nom: `${numero + 1}` })}</p>
{:else}
  <!-- La vue Composant d'un bastion (D862), comme celle d'un véhicule (Flotte.svelte) : les jetons de retour, la
       fiche (photo, identité, mesures), puis ses composants en lignes, comme des équipements. -->
  <div class="page-bastion" class:etroit={ui.etroit}>
    <nav class="retour">
      <button class="jeton" onclick={voirCarte}><Icone trace={SIGNES.gauche} taille={14} />{t.retour}</button>
      <span class="jeton mono">{remplir(t.bastion_n, { n: numero + 1 })}</span>
      <span class="jeton mono" style:color={couleur}>
        <!-- D1432 (audit, O9) : le même mot que dans la liste des bastions. -->
        {t.statuts[statut]}
      </span>
    </nav>

    <section class="hero">
      <div class="photo" class:carcasse={b.tombe_le != null}>
        <img src={imageBastion} alt="" />
        {#if b.tombe_le != null}<span class="etiquette" class:violet={sale}>{t.statuts[statut]}</span>{/if}
      </div>
      <div class="identite">
        <h1>{remplir(t.titre, { nom })}</h1>
        {#if b.tombe_le == null}
          <!-- D1432 (audit, O10) : son ravitaillement d'abord, en jauge. En réserve, il ne puise rien : pas d'heure. -->
          <div class="ravit">
            {@render jauge(
              t.ravitaillement_lib,
              !service
                ? remplir(t.ravit_pct, { pct: Math.round(ravit) })
                : sec !== null
                  ? remplir(t.ravit_sec, { pct: Math.round(ravit), temps: duree(sec) })
                  : remplir(t.ravit_a_sec, { pct: Math.round(ravit) }),
              ravit,
              couleur,
            )}
          </div>
        {/if}
        <p class="texte">{role}</p>
        <dl>
          <div><dt>{t.role}</dt><dd>{t.genres[fiche.genre]}</dd></div>
          {#if b.tombe_le == null && service && b.etat_pct < 99.95}
            <div><dt>{t.bilan}</dt><dd class:vert={bilan > 0} class:orange={bilan <= 0}>{signe(bilan)} % / h</dd></div>
          {/if}
          <!-- D1114 : les escouades de Prédaciens de sa Caserne se battent avec lui contre les hordes. D1444 : tombé, sa
               garnison est morte avec lui : 0, et la Capitale en renvoie une fois le bastion rebâti. -->
          <div><dt>{t.escouades}</dt><dd>{#if b.tombe_le != null}{remplir(t.escouades_tombe, { total: nombre(r.escouades) })}{:else}{remplir(t.escouades_val, { n: nombre(Math.max(0, r.escouades - Math.ceil(b.escouades_perdues ?? 0))), total: nombre(r.escouades), p: nombre(r.escouades * PREDACIENS_PAR_ESCOUADE) })}{#if etatTroupes < 99.5}{remplir(t.escouades_etat, { n: nombre(etatTroupes) })}{/if}{/if}</dd></div>
          {#if fiche.genre === 'repli'}
            <div>
              <dt>{t.couvre}</dt>
              <dd>{#each fiche.couvre as n, i (n)}{i > 0 ? ' · ' : ''}<Lien vers={cheminBastion(n - 1)}>{nomBastion(n - 1)}</Lien>{/each}</dd>
            </div>
          {/if}
          <div><dt>{tv.position}</dt><dd>{coordonnees(fiche.point as [number, number], 1)}</dd></div>
        </dl>
        <!-- D1112 : son résumé de combat, comme un véhicule : son niveau (ses bâtiments dans sa région), sa garnison. -->
        <ResumeCombat
          resume={resumeStructure('bastion', niveauStructure('bastion', region), garnisonPosee, b.tombe_le == null ? b.etat_pct : 0)}
        />
      </div>
      <div class="mesures">
        <div>
          <h3>{t.depot}</h3>
          {@render jauge(t.munitions, `${poids(b.munitions_kg)} / ${poids(r.munitions_kg)}`, (b.munitions_kg / r.munitions_kg) * 100, couleurStock(b.munitions_kg / r.munitions_kg))}
          {@render jauge(t.carburant, `${poids(b.carburant_kg)} / ${poids(r.carburant_kg)}`, (b.carburant_kg / r.carburant_kg) * 100, couleurStock(b.carburant_kg / r.carburant_kg))}
          {@render jauge(t.plaques, `${nombre(b.plaques)} / ${nombre(maxP)}`, (b.plaques / maxP) * 100, couleurStock(b.plaques / maxP))}
        </div>
        <div>
          <!-- D1432 (audit, D4) : une seule jauge d'état, plus « Dégâts » qui disait la même chose à l'envers. -->
          {@render jauge(t.etat_bastion, `${Math.round(b.etat_pct)} %`, b.etat_pct, b.etat_pct < r.chute_pct ? '#ff6b78' : b.etat_pct < 100 ? '#ffb547' : '#5fe0a0')}
        </div>
      </div>
    </section>

    <!-- Les composants : un bastion en est fait comme un véhicule de ses équipements (D862). -->
    <section class="equipements">
      <!-- D937 : ses bâtiments ont le niveau de sa région. -->
      <h3>{t.composants} · {nomRegion(region)}</h3>
      <!-- D1198 : qui le gère ; un compte admin le prend en charge ou le rend à l'automatique. -->
      <div class="gestion" class:geree={gere}>
        <span>
          <b>{gere ? remplir(tg.gere_par, { nom: gestion.gerant ?? '' }) : tg.automatique}</b>
          <small>{gere ? tg.gere_texte : tg.automatique_texte}</small>
          {#if admin && !gere && b.tombe_le == null}<small>{tg.prendre_effet}</small>{/if}
        </span>
        {#if admin && b.tombe_le == null}
          {#if gere}
            <button class="btn sm ghost" disabled={jeu.occupe} onclick={() => geste({ geste: 'rendre_automatique' }, tg.rendu)}>{tg.rendre}</button>
          {:else}
            <button class="btn sm" disabled={jeu.occupe} onclick={() => geste({ geste: 'prendre_en_charge' }, tg.pris)}>{tg.prendre}</button>
          {/if}
        {/if}
      </div>
      {#each composants as c (c.id)}
        <article class:absent={!c.ok}>
          <span class="vue"><img src={c.image} alt="" /></span>
          <div class="nom">
            <b>{c.nom} {#if c.chantier}<span class="niv">{remplir(t.niv, { n: niveauEtat(c.chantier, region) })} / {niveauMaxEtat(c.chantier)}</span>{/if}</b><span>{c.etat}</span>
          </div>
          <div class="apports">
            <span>{c.role}</span>
            {#if c.chantier && b.tombe_le == null}<span class="pouvoir">{pouvoir(c.chantier)}</span>{/if}
            {#each c.apports as a (a.texte)}<span class:ok={a.ok === true} class:wa={a.ok === false}>{a.texte}</span>{/each}
            {#if c.id === 'chantier' && b.tombe_le == null}<ReparerAvecFlotte {vue} cible={`bastion:${numero}`} point={fiche?.point ?? null} abimee={b.etat_pct < 99.95} />{/if}
            {#if admin && b.tombe_le == null && (c.id === 'enceinte' || c.id === 'chantier' || c.id === 'caserne')}
              {@const g = c.id === 'enceinte' ? (['poser_tourelles', 'retirer_tourelles'] as const) : c.id === 'chantier' ? (['affecter_robots', 'retirer_robots'] as const) : (['affecter_escouades', 'retirer_escouades'] as const)}
              {@const auDepot = c.id === 'enceinte' ? (gestion.reserve_tourelles ?? 0) : c.id === 'chantier' ? (gestion.reserve_robots ?? 0) : (gestion.reserve_escouades ?? 0)}
              {@const enPlace = c.id === 'enceinte' ? posees : c.id === 'chantier' ? robotsBastion(b) : b.tombe_le != null ? 0 : Math.max(0, r.escouades - (b.escouades_perdues ?? 0))}
              <GestesEntrepot
                sorte={c.id === 'enceinte' ? 'tourelles' : c.id === 'chantier' ? 'robots' : 'escouades'}
                {enPlace}
                {auDepot}
                onrenvoyer={() => geste({ geste: g[1], nombre: 1 }, tg.au_depot)}
                oninstaller={() => geste({ geste: g[0], nombre: 1 }, tg.installe)}
              />
            {/if}
          </div>
          <div class="stock">
            {#if c.id === 'depot'}
              <ZoneStockage contenu={contenuDepot} charge={chargeDepot} capacite={capaciteDepot} aide={`${t.carburant}, ${t.plaques}`} />
              <!-- D1198 : ce que garde son Dépôt sans l'avoir installé. -->
              {#if (gestion.reserve_tourelles ?? 0) + (gestion.reserve_robots ?? 0) + (gestion.reserve_escouades ?? 0) > 0}
                <p class="reserve">
                  {tg.reserve}
                  {#if (gestion.reserve_tourelles ?? 0) > 0}<span>{remplir(tg.r_tourelles, { n: nombre(gestion.reserve_tourelles ?? 0) })}</span>{/if}
                  {#if (gestion.reserve_robots ?? 0) > 0}<span>{remplir(tg.r_robots, { n: nombre(gestion.reserve_robots ?? 0) })}</span>{/if}
                  {#if (gestion.reserve_escouades ?? 0) > 0}<span>{remplir(tg.r_escouades, { n: nombre(gestion.reserve_escouades ?? 0) })}</span>{/if}
                </p>
              {/if}
            {:else if c.id === 'enceinte'}
              <!-- D890 : comme le Périmètre d'une base : les emplacements de tourelles, puis le stockage des munitions. -->
              <div class="cases" class:tombe={b.tombe_le != null}>
                {#each emplacements as tourelle, k (k)}
                  {#if tourelle}
                    <span class="case" title={nomObjet(tourelle)}>
                      <img src={photoObjet(tourelle)} alt="" />
                      <small>{ROMAINS[generationTourelle(tourelle)] ?? ''}</small>
                    </span>
                  {:else}
                    <span class="case libre" title={t.emplacement_libre}></span>
                  {/if}
                {/each}
              </div>
              <ZoneStockage contenu={contenuMunitions} charge={b.munitions_kg} capacite={r.munitions_kg} aide={t.munitions} />
              {#if contre && b.tombe_le == null}
                <!-- D1820 : son système contre-mesure, contre les missiles des Raiders. -->
                {@render jauge(textes.jeu.contremesures_etat.titre, remplir(textes.jeu.contremesures_etat.valeur, contre), (100 * contre.n) / Math.max(1, contre.max), contre.n > 0 ? '#5fe0a0' : '#ff6b78')}
              {/if}
            {:else if b.tombe_le != null && (c.id === 'commandement' || c.id === 'caserne')}
              <!-- D1432 (audit, D4) : tombé, il n'a plus ni opérateurs ni garnison à montrer. -->
            {:else if c.id === 'commandement' || c.id === 'caserne'}
              {@const n = c.id === 'commandement' ? operateurs : predaciens}
              <div class="troupe">
                <span class="case grande"><img src={c.id === 'commandement' ? IMAGES.operateurs : IMAGES.predaciens} alt="" /></span>
                <span><b>×{nombre(n)}</b> {c.id === 'commandement' ? t.operateurs : t.predaciens}</span>
              </div>
              {#if c.id === 'caserne' && vue.etat.vivres?.[`bastion:${numero}`]}
                <!-- D1460 : ses rations : nourrie, la garnison guérit plus vite et tire plus fort. -->
                {@const v = vue.etat.vivres[`bastion:${numero}`]!}
                {@render jauge(textes.jeu.vivres.titre, remplir(textes.jeu.vivres.valeur, { n: nombre(v.rations), max: nombre(v.max) }), (100 * v.rations) / Math.max(1, v.max), v.rations > 0 ? '#5fe0a0' : '#ff6b78')}
              {/if}
              {#if c.id === 'commandement'}{@render jauge(c.jauge, `${Math.round(c.pct)} %`, c.pct, c.ok ? '#5fe0a0' : '#ff6b78')}{/if}
            {:else if c.jauge}
              {@render jauge(c.jauge, `${Math.round(c.pct)} %`, c.pct, c.ok ? '#5fe0a0' : '#ff6b78')}
            {/if}
          </div>
        </article>
      {/each}
      <p class="note">{t.ameliorer} <Lien vers="/capitale/chantiers">{t.ameliorer_lien}</Lien></p>
      {#if b.coupe}
        <p class="note rouge">{remplir(t.chaine_coupee, { n: (sup?.numero ?? 0) + 1 })}</p>
      {:else}
        <p class="note">{remplir(t.chaine_ok, { route: chaine })}</p>
      {/if}
      {#if sale}
        <p class="note violet">{t.infecte_texte}</p>
      {:else if b.tombe_le != null}
        <p class="note rouge">{remplir(t.ruine, { plaques: nombre(b.plaques), total: nombre(r.reconstruction_plaques), pct: r.etat_releve_pct })}</p>
      {/if}
    </section>

    <div class="bas">
      <section class="carte">
        <h3>{t.effet}</h3>
        {#if fiche.genre === 'nid'}
          <p class="note">{t.nid_texte}</p>
        {:else}
          {#each fiche.ruches as ruche (ruche)}
            {@const morte = repousse(vue, ruche) !== null}
            {@const force = Math.round(santeRuche(ruche, vue) * 100)}
            <Lien vers={cheminCouvee(ruche)} classe="lien-couvee">{remplir(textes.jeu.couvee.titre, { n: numeroCouvee(ruche, vue) })} ›</Lien>
            {@render jauge(remplir(t.couvee, { n: niveauCouvee(ruche, vue) }), morte ? t.couvee_morte : remplir(t.force, { n: force }), morte ? 0 : force, '#ec5bbd')}
          {/each}
        {/if}
        <dl>
          <div><dt>{t.renfort}</dt><dd class="vert">{t.renfort_val}</dd></div>
          <div><dt>{remplir(t.sous_seuil, { pct: r.seuil_pct })}</dt><dd class="orange">{t.sous_seuil_val}</dd></div>
          <div><dt>{t.sec}</dt><dd class="rouge">{t.sec_val}</dd></div>
          <div><dt>{remplir(t.chute, { pct: r.chute_pct })}</dt><dd class="orange">{t.chute_val}</dd></div>
          <div><dt>{t.zero}</dt><dd class="rouge">{t.zero_val}</dd></div>
        </dl>
      </section>
      <section class="carte">
        <h3>{t.colons}</h3>
        {#if !front || front.colons.length === 0}
          <p class="note">{t.colons_vide}</p>
        {:else}
          <ol>
            {#each front.colons as c, i (c.pseudo)}
              <li class:moi={c.moi}>
                <span class="m note">{i + 1}</span>
                <span>{c.moi ? remplir(t.toi, { pseudo: c.pseudo }) : c.pseudo}</span>
                <span class="m">{poids(c.kg)}</span>
                <span class="m vert">+{nombre(c.civisme)}</span>
              </li>
            {/each}
          </ol>
        {/if}
      </section>
      <!-- D898 : les hordes de l'Essaim attirées par lui (D896). -->
      <section class="carte">
        <h3>{t.hordes}</h3>
        <p class="note">{service ? remplir(t.hordes_attire, { km: nombre(r.hordes.rayon_attraction_u / 10) }) : t.hordes_reserve}</p>
        {#each approche as h (h.id)}
          <p class="lot rouge">
            {remplir(t.horde_approche, {
              voie: h.aerienne ? t.voie_air : t.voie_sol,
              n: nUnites(h.unites),
              couvee: numeroCouvee(h.ruche, vue),
              temps: duree(Math.max(0, h.arrivee - instant)),
            })}
            <Lien vers={cheminCouvee(h.ruche)}>{t.voir_couvee}</Lien>
          </p>
        {/each}
        {#each front?.coups ?? [] as c, i (i)}
          <p class="lot">
            {remplir(c.degats === undefined ? t.horde_arretee : t.horde_coup, {
              voie: c.aerienne ? t.voie_air : t.voie_sol,
              n: c.unites,
              temps: duree(Math.max(0, instant - c.arrivee)),
              pct: nombre(c.degats ?? 0, 1),
            })}
          </p>
        {/each}
        {#if approche.length === 0 && (front?.coups.length ?? 0) === 0}
          <p class="note">{t.hordes_vide}</p>
        {/if}
      </section>
      <section class="carte">
        <h3>{t.convois}</h3>
        {#if !front || front.convois.length + front.lots.length === 0}
          <p class="note">{t.convois_vide}</p>
        {:else}
          {#each front.convois as c (`${c.pseudo}-${c.arrivee}`)}
            <p class="lot" class:moi={c.moi}>{remplir(t.convoi, { pseudo: c.moi ? remplir(t.toi, { pseudo: c.pseudo }) : c.pseudo, poids: poids(c.kg), temps: duree(Math.max(0, c.arrivee - instant)) })}</p>
          {/each}
          <!-- D864, D1155 : les envois de la Capitale et des colons, dans les trains d'État de gare en gare ; coincés en rouge. -->
          {#each front.lots as l, i (i)}
            {@const qui = l.pseudo ? (l.moi ? remplir(t.toi, { pseudo: l.pseudo }) : l.pseudo) : t.lot_capitale}
            <p class="lot" class:moi={l.moi} class:rouge={l.coince}>{remplir(l.coince ? t.lot_coince : l.train != null ? t.lot_train : t.lot, { qui, poids: poids(l.kg), noeud: nomStructure(l.noeud), n: l.train ?? 0, temps: duree(Math.max(0, l.arrivee - instant)) })}</p>
          {/each}
        {/if}
      </section>
    </div>

    <!-- D889 : plus de « Livrer » ni de « Déposer au Superviseur » ici (la livraison part de la vue Planète et des
         missions de la Capitale) ; seul le nettoyage d'un bastion infecté reste. -->
    {#if sale}
      <section class="carte actions">
        <button class="btn" onclick={() => (nettoyer = true)}><Icone trace={SIGNES.droite} taille={16} />{t.nettoyer}</button>
      </section>
    {/if}
  </div>
  {#if nettoyer}<NettoyerBastion {vue} {numero} fermer={() => (nettoyer = false)} />{/if}
{/if}

<style>
  .page-bastion {
    container-type: inline-size;
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 22px 18px 28px;
  }
  .page-bastion.etroit {
    padding: 8px 10px 16px;
    gap: 10px;
  }
  .introuvable {
    padding: 24px 18px;
  }
  .carte,
  .hero {
    background: rgba(4, 10, 22, 0.78);
    border: 1px solid rgba(120, 190, 255, 0.14);
  }
  .carte {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 12px 14px;
  }
  h1 {
    margin: 0;
    font-size: clamp(22px, 3vw, 30px);
    line-height: 1.1;
    letter-spacing: 4px;
  }
  h3 {
    margin: 0;
    font: 700 12px var(--titre);
    letter-spacing: 3px;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  .m {
    font-family: var(--mono, 'Share Tech Mono', monospace);
    font-variant-numeric: tabular-nums;
  }

  /* --- Les jetons de retour (comme la vue d'un véhicule) --- */
  .retour {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .retour .jeton {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-height: 34px;
    padding: 0 12px;
    border: 1px solid rgba(120, 190, 255, 0.25);
    background: rgba(4, 10, 22, 0.8);
    color: #e8f3ff;
    font: 700 13px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
  }
  .retour button.jeton {
    cursor: pointer;
  }
  .etroit .retour button.jeton,
  .etroit dd :global(a),
  .etroit .carte :global(.lien-couvee) {
    min-height: 44px;
  }
  .etroit dd :global(a),
  .etroit .carte :global(.lien-couvee) {
    display: inline-flex;
    align-items: center;
  }
  .etroit .niv,
  .etroit .case small {
    font-size: 12px;
  }
  .retour .mono {
    font: 12px var(--mono);
    letter-spacing: 0;
    text-transform: none;
    color: #9db6d8;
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
    .bas {
      grid-template-columns: minmax(0, 1fr) !important;
    }
  }
  @container (max-width: 480px) {
    .hero {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  .photo {
    position: relative;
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
  .etiquette.violet {
    background: #c06bff;
    color: #160322;
  }
  .identite,
  .mesures {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 14px;
    min-width: 0;
  }
  .texte {
    margin: 0;
    font-size: 13px;
    line-height: 1.45;
    color: #b4cde6;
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
  .mesures > div {
    display: flex;
    flex-direction: column;
    gap: 7px;
  }
  .ravit :global(.jauge p) {
    font-size: 14px;
  }
  .ravit :global(.fil) {
    height: 9px;
  }
  .jauge p {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    margin: 0;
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

  /* --- Les composants, comme les équipements d'un véhicule --- */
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
    width: var(--item);
    height: var(--item);
    overflow: hidden;
    background: #02060e;
  }
  .vue img {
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
  .etroit .apports {
    padding-left: 10px;
  }
  .stock {
    flex: 1 1 220px;
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 6px 0;
  }
  .cases {
    display: grid;
    grid-template-columns: repeat(auto-fill, 40px);
    gap: 5px;
  }
  .case {
    position: relative;
    display: block;
    width: 40px;
    height: 40px;
    overflow: hidden;
    border: 1px solid rgba(120, 190, 255, 0.25);
    background: #02060e;
  }
  .case img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .case small {
    position: absolute;
    right: 1px;
    bottom: 0;
    padding: 0 2px;
    background: rgba(2, 6, 14, 0.85);
    font: 700 9px var(--mono);
    color: #e8f3ff;
  }
  .case.libre {
    border-style: dashed;
    background: transparent;
  }
  .case.grande {
    width: 56px;
    height: 56px;
  }
  .troupe {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 13px;
    color: #c9dbef;
  }
  .troupe b {
    font: 700 20px var(--mono);
    color: #e8f3ff;
  }
  .tombe img {
    filter: grayscale(1) brightness(0.5);
  }
  .niv {
    margin-left: 6px;
    padding: 1px 5px;
    border: 1px solid rgba(67, 209, 255, 0.45);
    font: 600 10px var(--mono);
    letter-spacing: 0.06em;
    color: #7fe8ff;
    vertical-align: middle;
  }
  .pouvoir {
    color: #7fe8ff;
  }
  .ok {
    color: #5fe0a0;
  }
  .wa {
    color: #ffb547;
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
  .note {
    margin: 0;
    font-size: 12px;
    color: #8fb0d3;
  }

  /* --- Le front, les colons, les lots --- */
  .bas {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 12px;
    align-items: start;
  }
  ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: grid;
    grid-template-columns: 24px 1fr auto auto;
    gap: 10px;
    align-items: center;
    padding: 6px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.1);
    font-size: 14px;
  }
  .lot {
    margin: 0;
    padding: 6px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.1);
    font-size: 13px;
    color: #c9dbef;
  }
  .moi {
    color: #43d1ff;
  }
  .violet {
    color: #c06bff;
  }
  .vert {
    color: #5fe0a0 !important;
  }
  .orange {
    color: #ffb547 !important;
  }
  .rouge {
    color: #ff6b78 !important;
  }
  .actions {
    flex-direction: row;
    flex-wrap: wrap;
    align-items: center;
  }
  .btn {
    height: 44px;
    display: inline-flex;
    align-items: center;
    gap: 8px;
    padding: 0 20px;
    background: #43d1ff;
    color: #03101c;
    border: 0;
    font: 700 14px var(--titre);
    letter-spacing: 0.14em;
    text-transform: uppercase;
    cursor: pointer;
  }
  /* D1198 : la gestion du bastion. */
  .gestion {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    margin-bottom: 10px;
    padding: 10px 12px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(4, 10, 22, 0.6);
  }
  .gestion.geree {
    border-color: #ffb347;
  }
  .gestion span {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .gestion b {
    font: 700 13px var(--titre);
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: #e8f3ff;
  }
  .gestion small {
    font-size: 12px;
    color: #8fb0d3;
  }
  .reserve {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 10px;
    margin-top: 6px;
    font-size: 12px;
    color: #ffb347;
  }
  @media (max-width: 900px) {
    .note :global(a) {
      display: inline-flex;
      align-items: center;
      min-height: 44px;
    }
  }
</style>
