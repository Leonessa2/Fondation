<script lang="ts">
  // La page d'un bâtiment sur PC, en jeu libre, comme la maquette v4 (D577) : la bannière du bâtiment
  // fondue derrière le titre, son rôle en une phrase, ses deux chiffres en haut à droite, les onglets
  // dessous ; puis l'état en une ligne, et le contenu de l'onglet. Plus d'onglet Aperçu (D568) : la
  // page s'ouvre sur l'onglet de travail, et l'action conseillée tient dans un bandeau, sur tous les onglets.
  // Pendant la prise en main (`debut`, D869) : même en-tête, mais ni chiffres ni onglets ; le bouton de remise
  // en route (Allumer, Activer…) se place sous le nom, et le contenu est celui que l'IA a déjà rallumé.
  // D1432 (Q-ERG5) : `compact`, dans l'accordéon du téléphone : les mêmes onglets et le même bandeau, sans la bannière
  // ni le titre (l'accordéon les donne déjà).
  import { api } from '../../lib/api';
  import { jeu } from '../../lib/base.svelte';
  import { chiffresTete } from '../../lib/chiffres';
  import { couleurEtat, nomFamille, type Portrait, ARRET, TEINTES, texteFrein, A_LIGNES, nombreLignes } from '../../lib/batiments';
  import { rangeesLignes } from '../../lib/lignes';
  import { CHEMIN_RESUME, cheminBatiment } from '../../lib/ecrans';
  import { aller } from '../../lib/etat.svelte';

  import { duree, mw, nombre, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { BATIMENTS, SIGNES } from '../../lib/icones';
  import { BANNIERES } from '../../lib/images';
  import { selectionner, type Selection, ui } from '../../lib/interface.svelte';
  import Lien from '../../lib/Lien.svelte';
  import { ouverts } from '../../lib/onglets.svelte';
  import { ouvrirDefense } from '../../lib/combat.svelte';
  import { cadre, principale } from '../../lib/principal.svelte';
  import { quaisDe } from '../../lib/quais';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import { aUneFile } from '../../lib/ateliers';
  import { coulee, SCENES } from '../../lib/scenes/choix';
  import { batimentVise, pret, statutDebut, TUTO } from '../../lib/visio.svelte';
  import { causeCentrale, type Remede, remedes, texteSurcharge, vider } from '../../lib/remedes';
  import ActionDebut from './ActionDebut.svelte';
  import Centrale from './Centrale.svelte';
  import Debut from './Debut.svelte';
  import EntrerSousSol from './EntrerSousSol.svelte';
  import EtatBatiment from './EtatBatiment.svelte';
  import Inventaire from './Inventaire.svelte';
  import NiveauBatiment from './NiveauBatiment.svelte';
  import PageBatiment from './PageBatiment.svelte';
  import SceneBanniere from './SceneBanniere.svelte';
  import Travaux from './Travaux.svelte';

  let {
    vue,
    portrait,
    debut = false,
    compact = false,
  }: { vue: VueBase; portrait: Portrait; debut?: boolean; compact?: boolean } = $props();

  const t = textes.jeu.page_batiment;
  const v = t.verdicts;
  const statuts = textes.jeu.reglage.statuts as Record<string, string>;

  const id = $derived(portrait.id);
  const etape = $derived(vue.etat.tutoriel);
  // Prise en main : l'état que l'IA donne au bâtiment (éteint, en marche…), à la place de son état chiffré.
  const eteint = $derived(debut ? statutDebut(etape, id) : null);
  // Le seul « Retaper » de la prise en main : celui du bâtiment choisi par le joueur (TUTO.RETAPER, D1365).
  const retaperDebut = $derived(debut && etape === TUTO.RETAPER && id === batimentVise(etape));
  // D1191 (Preda, 18/12 : « il manque les sous-pages à la Centrale lors du tuto ») : dès que l'IA fait découvrir la
  // Salle des machines, la Centrale a ses sous-pages du jeu libre (Machines, Pompes, Chaudières, Turbines, Puissance).
  const sousPages = $derived(!debut || (id === 'centrale' && etape >= TUTO.REGLER_CHARGE));
  const machine = $derived(vue.bilan.machines[id]);
  const stockage = $derived(vue.batiments.find((b) => b.id === id)?.stockage ?? null);
  const frein = $derived(machine?.frein && machine.frein !== 'sans_recette' ? machine.frein : null);
  // V5 (16) : un frein « discret » n'est pas un problème (pas de robot, pas de recette, commande terminée).
  const discret = $derived(frein === 'sans_robot' || frein === 'commande_finie');
  /** D1535, D1558 : une équipe qui répare la base (toute seule, en jeu libre) : le Chantier n'est pas « à l'arrêt ». */
  const repare = $derived(
    id === 'chantier' && (vue.etat.commandement.reparation || vue.etat.tutoriel >= TUTO.LIBRE) && vue.etat.commandement.maintenance.length > 0 && vue.etat.degats_pct > 0,
  );
  /** Le bâtiment travaille : sa bannière est chaude. Ceux qui ne produisent rien le sont toujours. */
  const enMarche = $derived(
    eteint
      ? eteint.ok
      : id === 'centrale'
        ? vue.bilan.centrale.brut_mw > 0
        : !machine || machine.debit_h > 1e-9 || (id === 'faconneuse' && vue.bilan.lignes_paralleles.some((p) => p.machine.debit_h > 1e-9)) || (id === 'chantier' && repare),
  );
  const sante = $derived(
    portrait.statut === 'danger' ? TEINTES.danger.point : portrait.statut === 'attention' ? TEINTES.attention.point : enMarche ? '#5fe0a0' : ARRET,
  );
  const statut = $derived(
    repare ? t.repare : machine && machine.debit_h <= 0 && portrait.statut === 'ok' ? t.arret : statuts[portrait.statut],
  );
  const fiche = $derived(portrait.fiche);
  // `ordre` : la réplique de l'Ordre des Bénédictrices, qui appelle chaque machine par son vrai nom (D873,
  // docs/LANGUE-PREDACIENNE.md §2).
  const roles: Record<string, { role?: string; ordre?: string }> = textes.jeu.batiments;
  const chiffres = $derived(chiffresTete(vue, jeu.catalogue!, portrait));

  // --- La Centrale : ce que la base consomme sur ce qu'elle produit -----------------------------
  const net = $derived(vue.bilan.centrale.net_mw + vue.bilan.reseau_mw);
  const demande = $derived(vue.bilan.demande_mw);
  const marge = $derived(net - demande);
  const centrale = $derived(vue.etat.centrale);
  const placesLibres = $derived(centrale.outils.filter((x) => x === null).length);
  /** D1623 : ce qui peut bloquer, la Sortie s'il en a une ; une Entrée pleine a de quoi travailler. */
  const pctStock = $derived.by(() => {
    const x = stockage?.entree && stockage.sortie ? stockage.sortie : stockage;
    return x && x.capacite_kg > 0 ? (x.poids_kg / x.capacite_kg) * 100 : 0;
  });

  // D997 (Preda : « enlève les "Prochaine action conseillée", ça déconcentre ») : seule reste l'alerte d'un bâtiment
  // infesté par l'Essaim (D694, D1127), que l'équipe de maintenance du Chantier désinfecte.
  const infeste = $derived(!!fiche.corrompu);

  // --- Les onglets : le nom seul (D566) ; point cyan = action conseillée, orange = problème ----
  type Onglet = { id: string; nom: string; probleme?: boolean };
  // D1866 : un colis attend ce colon en gare.
  let colisAttend = $state(false);
  $effect(() => {
    if (id !== 'chantier') return;
    void vue.etat.journal.length;
    api.courses().then(
      (r) => (colisAttend = r.courses.some((c) => c.pour_moi && (c.etat === 'annulee' || (c.etat === 'arrivee' && (c.retrait === 'moi' || c.retrait === 'colon'))))),
      () => {},
    );
  });
  const onglets = $derived.by((): Onglet[] => {
    const o = t.onglets;
    const liste: Onglet[] = [];
    if (id === 'centrale') {
      liste.push(
        // D908 : Machines (le résumé des lignes), puis une sous-page par étage ; le combustible va dans
        // Chaudières, les outils deviennent la ligne Modules de chaque sous-page.
        { id: 'machines', nom: o.machines },
        { id: 'pompe', nom: o.pompes },
        {
          id: 'chaudiere',
          nom: o.chaudieres,
          probleme: vue.bilan.autonomie_h !== undefined && vue.bilan.autonomie_h < 1,
        },
        { id: 'turbine', nom: o.turbines },
        {
          id: 'puissance',
          nom: o.puissance,
          probleme: marge < 0,
        },
      );
    } else if (id === 'entrepot') {
      liste.push({ id: 'contenu', nom: o.contenu, probleme: portrait.statut !== 'ok' });
    } else {
      const train = id === 'gare' && !debut && vue.etat.ligue === 'logistic';
      // D1859 : la Gare s'ouvre sur les tournées dès que le train est en service.
      const tournees = train && vue.etat.train !== undefined && vue.etat.train !== null;
      if (tournees) liste.push({ id: 'fret', nom: o.fret });
      liste.push({ id: 'fonction', nom: train ? o.train : o.fonction, probleme: frein !== null && !discret });
      // La Gare du Logisticien (D1403) : son train, le ravitaillement des bastions, la bourse de fret.
      if (train) {
        if (vue.etat.train) liste.push({ id: 'ravitailler', nom: o.ravitailler });
        if (!tournees) liste.push({ id: 'fret', nom: o.fret });
      }
      // D917 (Preda : « l'Excavation et les autres bâtiments s'organisent comme la Centrale : une sous-page
      // Fonctionnement qui résume tout, et des sous-pages pour leurs lignes »).
      // D1148 : la Fonderie de la maquette : un onglet par poste de coulée, puis les moules ; son minerai et ses coulées
      // sont à l'Entrepôt (Stockage seulement s'il reste quelque chose de chargé d'avant).
      if (id === 'fonderie') {
        liste.push({ id: 'moules', nom: o.moules });
        if (stockage && stockage.poids_kg > 0) liste.push({ id: 'stockage', nom: o.stockage, probleme: pctStock >= 90 });
        liste.push({ id: 'niveau', nom: o.niveau });
        return liste;
      }
      if (A_LIGNES.includes(id)) {
        const etats = rangeesLignes(jeu.catalogue!, vue, id);
        for (let i = 0; i < nombreLignes(jeu.catalogue!, vue, id); i++)
          liste.push({ id: `ligne_${i}`, nom: remplir(o.ligne, { n: i + 1 }), probleme: etats[i]?.ton === 'orange' });
      }
      // D2030 : les quais, comme les lignes des autres bâtiments.
      if (id === 'quai' && !debut) quaisDe(vue).forEach((q, i) => liste.push({ id: `ligne_${i}`, nom: remplir(textes.jeu.quais.quai, { n: q.n }) }));
      // D2083 : celui du Périmètre est sur sa page, avec les tourelles qu'il sert.
      if (stockage && (id !== 'perimetre' || debut)) liste.push({ id: 'stockage', nom: o.stockage, probleme: pctStock >= 90 });
      // D1651 : le sous-sol de la colonie, étage par étage, et le mécha.
      if (id === 'foreuse' && !debut) liste.push({ id: 'etages', nom: o.etages, probleme: Object.values(vue.etat.excavation?.attente ?? {}).some((q) => (q ?? 0) >= 0.5) });
      if (id === 'perimetre' && !debut) liste.push({ id: 'rapports', nom: o.rapports });
      // D1864 : le Packageur se pose au Chantier ; ses colis aussi.
      if (id === 'chantier' && !debut) liste.push({ id: 'colis', nom: o.colis, probleme: colisAttend });
      // D1433 : la Cuisine a son livre de recettes ; ses denrées et ses rations sont à l'Entrepôt.
      if (id === 'cuisine') liste.push({ id: 'livre', nom: textes.jeu.cuisine.livre }, { id: 'denrees', nom: o.stockage });
    }
    // Pendant la prise en main, pas de travaux : pas de sous-page Niveau.
    if (!debut) liste.push({ id: 'niveau', nom: o.niveau });
    return liste;
  });

  const onglet = $derived(onglets.some((o) => o.id === ouverts[id]) ? ouverts[id] : onglets[0].id);
  function ouvrir(o: string) {
    if (!debut && o !== onglet && ui.selection && !gardee(ui.selection, o)) selectionner(null);
    ouverts[id] = o;
  }
  /** B-CEN3 : un réglage ouvert dans le visiophone se referme avec l'onglet qui l'a ouvert. */
  function gardee(s: Selection, o: string): boolean {
    switch (s.genre) {
      case 'puissance':
        return o === 'machines' || o === 'puissance';
      case 'etage':
      case 'piece':
        return o === s.piece;
      case 'nappe':
      case 'abo_eau':
        return o === 'pompe';
      case 'combustible':
        return o === 'chaudiere';
      case 'combustibles':
        return o === 'chaudiere' || (s.ligne === null && o === 'machines');
      case 'module_ligne':
        return s.batiment === 'centrale' ? o === 'chaudiere' : o === `ligne_${s.ligne}`;
      case 'source':
        return o === `ligne_${s.ligne}`;
      case 'travaux':
        return o === 'niveau';
      default:
        return true;
    }
  }
  // D913 : l'inventaire ne propose que ce qui va dans l'onglet ouvert.
  $effect(() => {
    ui.onglet = onglet;
    return () => {
      ui.onglet = null;
    };
  });

  // --- Le verdict en une phrase de chaque onglet (règle v3) ------------------------------------
  const verdict = $derived.by((): { titre: string; texte: string } => {
    // B-CHA, D1558 : au Chantier, sans fabrication, on dit l'équipe de maintenance et les dégâts de la colonie.
    if (id === 'chantier' && onglet === 'fonction' && (frein === null || discret)) {
      const n = vue.etat.commandement.maintenance.length;
      const degats = vue.etat.degats_pct;
      return {
        titre: n === 0 ? v.chantier_sans_equipe : remplir(n === 1 ? v.chantier_equipe_un : v.chantier_equipe, { n }),
        texte: degats >= 1 ? remplir(v.chantier_degats, { pct: nombre(degats) }) : '',
      };
    }
    switch (onglet) {
      case 'machines': {
        const n = centrale.lignes.length;
        return {
          titre: remplir(n === 1 ? v.machines_une : v.machines, { n, mw: mw(net) }),
          texte: v.machines_texte,
        };
      }
      case 'combustible':
        return vue.bilan.autonomie_h === undefined
          ? { titre: v.combustible_aucun, texte: '' }
          : {
              titre: remplir(v.combustible, { duree: duree(vue.bilan.autonomie_h * 3600) }),
              texte: '',
            };
      case 'puissance':
        return {
          titre:
            centrale.mode === 'auto' ? v.puissance_auto : remplir(v.puissance, { n: centrale.charge_pct }),
          texte: marge < 0 ? remplir(debut ? v.puissance_manque : t.remedes.centrale_manque, { mw: debut ? mw(-marge) : nombre(-marge, 1) }) : remplir(v.puissance_marge, { mw: mw(marge) }),
        };
      case 'outils':
        return {
          titre:
            placesLibres === 0
              ? v.outils_plein
              : remplir(placesLibres === 1 ? v.outils_un : v.outils, { n: placesLibres }),
          texte: '',
        };
      case 'niveau':
        return {
          titre: remplir(v.niveau, { n: portrait.niveau }),
          texte: fiche.amelioration ? remplir(v.niveau_suivant, { n: fiche.niveau + 1 }) : v.niveau_max,
        };
      case 'fonction':
        return { titre: frein !== null ? texteFrein(vue, jeu.catalogue!, id, frein) : portrait.texte, texte: '' };
      case 'stockage':
        return {
          titre: remplir(stockage?.entree && stockage.sortie ? v.stockage_sortie : v.stockage, { n: nombre(pctStock) }),
          texte: pctStock >= 90 ? v.stockage_plein : '',
        };
      case 'contenu':
        return { titre: portrait.texte, texte: portrait.statut === 'ok' ? portrait.pied : '' };
      default:
        // D1416 : le titre dit déjà ce qui bloque ; « ouvre son fonctionnement » n'aidait pas.
        return { titre: portrait.texte, texte: '' };
    }
  });

  // La couleur de la ligne d'état (v4) : vert en service, orange à surveiller, rouge en danger, gris sinon.
  const ton = $derived.by((): 'vert' | 'orange' | 'rouge' | 'neutre' => {
    switch (onglet) {
      case 'niveau':
      case 'outils':
      case 'etages':
        return 'neutre';
      case 'stockage':
        return pctStock >= 90 ? 'orange' : 'neutre';
      case 'combustible':
        return vue.bilan.autonomie_h === undefined ? 'neutre' : vue.bilan.autonomie_h < 1 ? 'orange' : 'vert';
      case 'puissance':
        return marge < 0 ? 'rouge' : marge < net * 0.1 ? 'orange' : 'vert';
      default:
        if (portrait.statut === 'danger') return 'rouge';
        if (portrait.statut === 'attention' || (frein !== null && !discret)) return 'orange';
        return machine && machine.debit_h <= 0 ? 'neutre' : 'vert';
    }
  });

  // D1432 (P1c) : l'orange et le rouge disent leur cause et portent le bouton qui la règle, une seule fois dans la page.
  const surcharge = $derived(texteSurcharge(vue, portrait));
  const cause = $derived(id === 'centrale' && !debut && onglet !== 'niveau' ? causeCentrale(vue, ouvrir, surcharge) : null);
  const boutons = $derived.by((): Remede[] => {
    if (debut || infeste || onglet === 'niveau' || onglet === 'etages') return [];
    if (id === 'centrale') return cause?.boutons ?? [];
    if (id === 'entrepot') {
      if (portrait.statut === 'ok') return [];
      return [{ bouton: t.remedes.charger_flotte, agir: () => aller(cheminBatiment('quai')) }];
    }
    if (onglet === 'stockage') return pctStock >= 90 ? [vider(id)] : [];
    return frein !== null && !discret ? remedes(vue, jeu.catalogue!, id, frein) : [];
  });
  /** Ce que dit le bandeau : la vraie cause à la Centrale (B-CEN1), sinon le verdict de l'onglet. */
  const bandeau = $derived.by((): { titre: string; texte: string; ton: string } => {
    if (cause) return { titre: cause.titre, texte: cause.texte, ton: cause.grave ? 'rouge' : 'orange' };
    // B-ENT1 : la surcharge une seule fois, avec ce qu'elle coûte.
    if (onglet !== 'niveau' && surcharge) return { titre: verdict.titre, texte: surcharge, ton };
    return { ...verdict, ton };
  });
  const intact = $derived(portrait.etat >= 99.5);

  // Les onglets restent en haut quand la page défile, sous la barre des bâtiments ; ils portent alors le bouton du moment :
  // ce qui règle le souci, sinon l'action de la page (« Fabriquer »…). Pas au téléphone, où l'accordéon défile autrement.
  let repere = $state<HTMLElement | null>(null);
  /** Le mécha à l'Excavation, la défense au Périmètre : un accès au bout des onglets. */
  const acces = $derived(!debut && etape >= TUTO.LIBRE && ((id === 'foreuse' && onglet !== 'etages') || id === 'perimetre'));
  const suivant = $derived<Remede | null>(cadre.colle ? (boutons[0] ?? principale.action) : cadre.cachee ? principale.action : null);
  $effect(() => {
    const page = repere?.closest('.defile');
    if (!repere || !page || compact) return;
    const vu = new IntersectionObserver(([e]) => (cadre.colle = !e.isIntersecting && e.boundingClientRect.top < (e.rootBounds?.top ?? 0)), {
      root: page,
      rootMargin: `-${cadre.haut}px 0px 0px 0px`,
    });
    vu.observe(repere);
    return () => {
      vu.disconnect();
      cadre.colle = false;
    };
  });

  let rangee = $state<HTMLElement | null>(null);
  /** D1543 : des onglets restent à droite, hors de l'écran : le bord s'estompe pour le dire. */
  let ongletsRestent = $state(false);
  function bordOnglets(): void {
    ongletsRestent = !!rangee && rangee.scrollWidth - rangee.scrollLeft - rangee.clientWidth > 6;
  }
  // Au téléphone, la rangée d'onglets défile : l'onglet ouvert reste en vue.
  $effect(() => {
    void onglet;
    const choisi = rangee?.querySelector<HTMLElement>('.choisi');
    if (!rangee) return;
    if (compact && choisi) {
      const r = rangee.getBoundingClientRect();
      const c = choisi.getBoundingClientRect();
      rangee.scrollBy({ left: c.left + c.width / 2 - (r.left + r.width / 2) });
    }
    bordOnglets();
  });
</script>

<div class="batiment" class:compact>
  {#if BANNIERES[id] && !compact}
    <!-- Un atelier montre sa scène, les autres leur photo ; froide à l'arrêt, chaude quand il produit. -->
    <div class="banniere" class:froide={!enMarche} aria-hidden="true">
      {#if SCENES[id]}{#key id}<SceneBanniere cle={SCENES[id]} marche={enMarche} moule={coulee(vue).moule} metal={coulee(vue).metal} />{/key}{:else}<img src={BANNIERES[id]} alt="" />{/if}
    </div>
  {/if}
  {#if !compact}
  <header class="entete">
    <div class="haut">
    <div class="identite">
      {#if !debut}
        <Lien vers={CHEMIN_RESUME} classe="retour">
          <Icone trace={SIGNES.gauche} taille={13} />
          {jeu.nom}
          <span style:color={couleurEtat(vue.bilan.etat_base_pct)}>
            {remplir(t.retour, { n: nombre(vue.bilan.etat_base_pct) })}
          </span>
        </Lien>
      {/if}
      <div class="titre">
        <Icone trace={BATIMENTS[id].trace} couleur={BATIMENTS[id].couleur} taille={34} />
        <h2>{portrait.nom}</h2>
      </div>
      {#if roles[id]?.role}<p class="role">{roles[id].role}</p>{/if}
      <!-- D881 : la citation de l'Ordre des Bénédictrices (D873) n'est plus affichée sous le rôle (Preda, 10/12) ;
           les textes restent dans fr.json (batiments.*.ordre). -->
      <p class="sous">
        {remplir(t.sous_titre, { n: portrait.niveau, famille: nomFamille(portrait.famille) })}
        {#if eteint}
          <span class="sante" style:color={eteint.ok ? '#5fe0a0' : TEINTES.attention.texte}>
            <span class="point" style:background={eteint.ok ? '#5fe0a0' : TEINTES.attention.point}></span>{eteint.texte}
          </span>
        {:else}
          <span class="sante"><span class="point" style:background={sante}></span>{debut || intact ? statut : remplir(t.etat_court, { statut, n: nombre(portrait.etat) })}</span>
          {#if !debut && !intact}
            <!-- D1414 : la barre d'état du bâtiment. -->
            <span class="barre-etat" aria-hidden="true"><span style:width="{Math.min(100, portrait.etat)}%" style:background={couleurEtat(portrait.etat)}></span></span>
          {/if}
        {/if}
      </p>
      {#if debut}
        <!-- Le bouton de remise en route, toujours sous le nom (il clignote quand l'IA le désigne). -->
        <div class="action-debut">
          {#if retaperDebut}
            <Travaux fiche={portrait.fiche} vise={pret() && batimentVise(etape) === id} />
          {:else}
            <ActionDebut {vue} batiment={id} />
          {/if}
        </div>
      {/if}
    </div>
    {#if !debut && chiffres.length > 0}
      <div class="chiffres">
        {#each chiffres as c (c.libelle)}
          <div class="chiffre">
            <span class="lib">{c.libelle}</span>
            <span class="val {c.ton ?? ''}">{c.valeur}{#if c.unite}<small>&nbsp;{c.unite}</small>{/if}</span>
            {#if c.sous}<span class="pied {c.ton ?? ''}">{c.sous}</span>{/if}
          </div>
        {/each}
      </div>
    {/if}
    </div>
  </header>
  {/if}
  {#if sousPages}
    <div class="repere" bind:this={repere}></div>
    <div class="barre-onglets" class:colle={cadre.colle && !compact} style:top="{cadre.haut}px">
    <div class="onglets" class:reste={ongletsRestent} bind:this={rangee} onscroll={bordOnglets} role="tablist" aria-label={t.onglets_aide}>
      {#each onglets as o (o.id)}
        <button role="tab" aria-selected={onglet === o.id} class:choisi={onglet === o.id} onclick={() => ouvrir(o.id)}>
          {o.nom}
          <!-- P1c : l'onglet ouvert montre déjà son problème dans le bandeau. -->
          {#if o.probleme && onglet !== o.id}
            <span class="point orange" title={t.point_probleme} aria-label={t.point_probleme}></span>
          {/if}
        </button>
      {/each}
    </div>
    <!-- D2061 (Preda, 31/12 : « c’est des accès importants ») : le mécha et la défense de la colonie, toujours sous la main. -->
    {#if acces}
      <span class="acces">
        {#if id === 'foreuse'}<EntrerSousSol {vue} classe="btn sm" bref />{:else}<button class="btn sm" onclick={ouvrirDefense}>{t.defendre}</button>{/if}
      </span>
    {/if}
    {#if !compact && suivant}
      <button class="btn sm suivant" disabled={jeu.occupe} onclick={suivant.agir}>{suivant.bouton}</button>
    {/if}
    </div>
  {/if}

  {#if !sousPages}
    <section class="partie"><Debut {vue} batiment={id} /></section>
  {:else}
  {#if infeste}
    <!-- D997 : seulement l'alerte d'un bâtiment pris par l'Essaim (le reprendre). -->
    <div class="conseil alerte">
      <div class="mots">
        <span class="sur">{t.alerte_titre}</span>
        <span class="titre">{t.conseils.corrompu_titre}</span>
        <span class="texte">{t.conseils.corrompu_texte}</span>
      </div>
      <button class="cta" onclick={() => aller(cheminBatiment('chantier'))}>{t.conseils.corrompu_bouton}</button>
    </div>
  {/if}
  <!-- Les avertissements de l'état (frein, état de la base trop bas), sans les jauges. -->
  {#if onglet !== 'niveau' || id !== 'centrale'}<div class="avertis"><EtatBatiment {vue} {portrait} avertissements bandeau={!debut && onglet !== 'niveau'} /></div>{/if}

    <section class="partie">
      <!-- L'état en une ligne (v4) ; la Salle des machines dit déjà tout de ses lignes. -->
      <!-- D916, D917 (Preda : « pas besoin de renseigner combien consomme un bâtiment dans sa page ») : pas de ligne
           « Niveau 0 · consomme … MW » ; seulement s'il y a un souci. -->
      <!-- D1607 : un atelier dit déjà sa commande dans sa bande ; le bandeau n'y reste que pour un souci. -->
      {#if !infeste && onglet !== 'etages' && !(onglet === 'niveau' && !debut && fiche.amelioration) && !(aUneFile(id) && onglet !== 'niveau' && (bandeau.ton === 'neutre' || bandeau.ton === 'vert')) && !(id === 'centrale' && !cause && ['machines', 'pompe', 'chaudiere', 'turbine'].includes(onglet)) && !(portrait.banal && ton === 'vert' && verdict.titre === portrait.texte)}
        <div class="etat-ligne {bandeau.ton}" role="status">
          <span class="pt"></span>
          <b>{bandeau.titre}</b>
          {#if bandeau.texte}<span class="effet">{bandeau.texte}</span>{/if}
          {#if boutons.length > 0}
            <span class="remedes">
              {#each boutons as b, k (b.bouton)}
                <button class="btn sm" class:ghost={k > 0} disabled={jeu.occupe} onclick={b.agir}>{b.bouton}</button>
              {/each}
            </span>
          {/if}
        </div>
      {/if}
      {#if onglet === 'niveau'}
        <NiveauBatiment {vue} {portrait} />
      {:else if id === 'centrale'}
        <Centrale {vue} {onglet} {ouvrir} {compact} />
      {:else}
        <PageBatiment {vue} {portrait} {onglet} {ouvrir} toutes={debut} {compact} />
      {/if}
      <!-- Au téléphone, l'inventaire utile suit la page de l'onglet (sur PC, il est en bas de l'écran). -->
      {#if compact && id !== 'entrepot' && onglet !== 'niveau'}<Inventaire {vue} batiment={id} />{/if}
    </section>
  {/if}
</div>

<style>
  /* Blocs simples (D565) : à côté du visiophone, chaque bloc se rétrécit ; plus bas, il prend toute la largeur. */
  .batiment > :global(* + *) {
    margin-top: 16px;
  }

  /* --- La bannière du bâtiment, fondue derrière le titre (v4) ------------------------------ */
  .batiment {
    position: relative;
    isolation: isolate;
  }
  .banniere {
    position: absolute;
    z-index: -1;
    top: -40px;
    left: -32px;
    right: -24px; /* jusqu'au bord de la page (marge droite du contenu), pas au-delà : pas de défilement de côté */
    height: 420px;
    overflow: hidden;
    pointer-events: none;
    -webkit-mask-image: linear-gradient(180deg, transparent 0, #000 12%, #000 52%, transparent 100%);
    mask-image: linear-gradient(180deg, transparent 0, #000 12%, #000 52%, transparent 100%);
  }
  .banniere img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: center 40%;
    filter: saturate(0.95) brightness(0.9);
    transition: filter 0.9s ease-out;
  }
  .banniere :global(.scene) {
    transition: filter 0.9s ease-out;
  }
  .froide > img,
  .froide :global(.scene) {
    filter: saturate(0.3) brightness(0.55) contrast(1.05);
  }
  .banniere::after {
    content: '';
    position: absolute;
    inset: 0;
    background: linear-gradient(90deg, rgba(2, 6, 14, 0.94) 0%, rgba(2, 6, 14, 0.62) 32%, rgba(2, 6, 14, 0.18) 62%, rgba(2, 6, 14, 0.5) 100%);
  }

  /* --- En-tête : nom, rôle et état à gauche, chiffres à droite, onglets dessous (v4) -------- */
  .entete {
    display: flex;
    flex-direction: column;
    gap: 20px;
    padding-top: 14px;
  }
  .haut {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 16px 32px;
  }
  .identite {
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-width: 0;
    line-height: 1.1;
  }
  .identite :global(.retour) {
    display: flex;
    align-items: center;
    gap: 4px;
    height: 22px;
    margin-bottom: 2px;
    font: 700 12px var(--titre);
    letter-spacing: 0.14em;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  .identite :global(.retour span) {
    font: 500 12px var(--corps);
    letter-spacing: 0;
    text-transform: none;
  }
  .identite :global(.retour:hover) {
    color: #e8f3ff;
  }
  h2 {
    font: 700 48px/1 var(--titre);
    letter-spacing: 0.08em;
    color: #e8f3ff;
    text-transform: uppercase;
    text-shadow: 0 2px 18px rgba(2, 6, 14, 0.8);
  }
  .titre {
    display: flex;
    align-items: center;
    gap: 14px;
  }
  .role {
    max-width: 820px;
    font-size: 17px;
    line-height: 1.4;
    color: #dbe8f6;
    text-shadow: 0 1px 10px rgba(2, 6, 14, 0.9);
  }
  .sous {
    font-size: 14px;
    color: #c9dbef;
  }
  /* Prise en main : le bouton de remise en route, sous le nom. */
  .action-debut {
    margin-top: 8px;
  }
  .action-debut:empty {
    display: none;
  }
  .action-debut :global(.btn) {
    min-width: 186px;
    min-height: 44px;
  }
  /* D877 : sous le nom, « Retaper » a la taille des autres boutons de remise en route, pas toute la largeur. */
  .action-debut :global(.travaux) {
    display: inline-flex;
    margin-left: 0;
  }
  /* Les deux chiffres du bâtiment, sur un fond sombre. */
  .chiffres {
    display: flex;
    gap: 24px;
    padding: 12px 22px 12px 0;
    background: rgba(2, 6, 14, 0.72);
    border: 1px solid rgba(120, 190, 255, 0.16);
    backdrop-filter: blur(10px);
  }
  .chiffre {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding-left: 24px;
    border-left: 1px solid rgba(120, 190, 255, 0.2);
  }
  .chiffre:first-child {
    border-left: 0;
  }
  .lib {
    font: 600 12px/1.2 var(--titre);
    letter-spacing: 0.12em;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  .val {
    font: 30px/1 var(--mono);
    color: #e8f3ff;
    white-space: nowrap;
  }
  .val small {
    font-size: 14px;
    color: #8fb0d3;
  }
  .chiffre .pied {
    font-size: 13px;
    color: #c9dbef;
  }
  .vert {
    color: #5fe0a0;
  }
  .val.orange,
  .pied.orange {
    color: #ffb547;
  }
  .val.rouge,
  .pied.rouge {
    color: #ff6b6b;
  }
  .val.vert {
    color: #e8f3ff;
  }
  /* Les onglets, sous l'en-tête, sur toute la largeur ; ils restent en haut quand la page défile. */
  .batiment > .repere {
    height: 0;
    margin-top: 20px;
  }
  .batiment > .barre-onglets {
    position: sticky;
    z-index: 5;
    display: flex;
    align-items: center;
    margin-top: 0;
    border-bottom: 1px solid rgba(120, 190, 255, 0.2);
    background: rgba(2, 6, 14, 0.66);
  }
  .colle::before {
    content: '';
    position: absolute;
    z-index: -1;
    inset: 0 -24px 0 -64px; /* d'un bord à l'autre de la page */
    background: rgba(2, 6, 14, 0.97);
    border-bottom: 1px solid rgba(120, 190, 255, 0.2);
  }
  .acces {
    flex: none;
    margin-left: 12px;
  }
  .acces :global(.btn) {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.16);
    color: #e8f3ff;
    white-space: nowrap;
  }
  .suivant {
    flex: none;
    max-width: 46%;
    margin: 0 0 0 12px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .onglets {
    display: flex;
    flex: 1 1 0;
    min-width: 0;
    gap: 4px;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .onglets.reste {
    mask-image: linear-gradient(90deg, #000 calc(100% - 44px), transparent);
  }
  .onglets button {
    flex: none;
    height: 46px;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 18px;
    margin-bottom: -1px;
    border: 0;
    border-bottom: 2px solid transparent;
    background: none;
    color: #8fb0d3;
    font: 500 16px var(--corps);
    white-space: nowrap;
    cursor: pointer;
  }
  .onglets button:hover {
    color: #e8f3ff;
  }
  .onglets button.choisi {
    color: #e8f3ff;
    font-weight: 600;
    border-bottom-color: #e8f3ff;
  }
  .point {
    flex: none;
    display: inline-block;
    width: 7px;
    height: 7px;
    border-radius: 50%;
  }
  .point.cyan {
    background: #43d1ff;
  }
  .point.orange {
    background: #ffb547;
  }

  /* --- L'état en une ligne, en tête de chaque onglet (v4) ----------------------------------- */
  .etat-ligne {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 12px;
    min-height: 46px;
    padding: 8px 18px;
    background: rgba(4, 10, 22, 0.7);
    border: 1px solid rgba(120, 190, 255, 0.22);
    backdrop-filter: blur(10px);
    font-size: 15px;
    color: #c9dbef;
  }
  .etat-ligne .pt {
    flex: none;
    width: 9px;
    height: 9px;
    border-radius: 50%;
    background: #c9dbef;
  }
  .etat-ligne b {
    font: 600 15px var(--corps);
    color: #e8f3ff;
  }
  .remedes {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-left: auto;
  }
  .etat-ligne.vert {
    background: rgba(95, 224, 160, 0.06);
    border-color: rgba(95, 224, 160, 0.3);
  }
  .etat-ligne.vert .pt {
    background: #5fe0a0;
  }
  .etat-ligne.vert b {
    color: #5fe0a0;
  }
  .etat-ligne.orange {
    background: rgba(255, 181, 71, 0.08);
    border-color: rgba(255, 181, 71, 0.45);
  }
  .etat-ligne.orange .pt {
    background: #ffb547;
  }
  .etat-ligne.orange b {
    color: #ffb547;
  }
  .etat-ligne.rouge {
    background: rgba(255, 107, 107, 0.08);
    border-color: rgba(255, 107, 107, 0.5);
  }
  .etat-ligne.rouge .pt {
    background: #ff6b6b;
  }
  .etat-ligne.rouge b {
    color: #ff6b6b;
  }

  /* --- L'état, sous le nom ----------------------------------------------------------------- */
  .barre-etat {
    display: inline-block;
    width: 110px;
    height: 5px;
    margin-left: 8px;
    vertical-align: middle;
    background: rgba(255, 107, 107, 0.28);
  }
  .barre-etat > span {
    display: block;
    height: 100%;
  }
  .sante {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    margin-left: 10px;
    color: #c9dbef;
  }

  /* --- D997 : l'alerte d'un bâtiment pris par l'Essaim (l'ancien bandeau de conseil de D568, en rouge) ---- */
  .conseil {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px 20px;
    max-width: 1100px;
    padding: 12px 16px;
    background: linear-gradient(90deg, rgba(255, 107, 107, 0.12), rgba(4, 10, 22, 0.85));
    border: 1px solid #ff6b6b;
  }
  .mots {
    flex: 1 1 320px;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .conseil .sur {
    font: 600 12px var(--titre);
    letter-spacing: 0.12em;
    color: #ff8a8a;
    text-transform: uppercase;
  }
  .conseil .titre {
    font: 600 18px/1.25 var(--corps);
    letter-spacing: 0;
    text-transform: none;
    color: #e8f3ff;
  }
  .conseil .texte {
    font-size: 14px;
    line-height: 1.45;
    color: #c9dbef;
  }
  .cta {
    flex: none;
    height: 44px;
    padding: 0 22px;
    border: 0;
    background: #43d1ff;
    color: #03101c;
    font: 700 15px var(--titre);
    letter-spacing: 0.14em;
    text-transform: uppercase;
    cursor: pointer;
  }
  .cta:hover {
    filter: brightness(1.1);
  }
  .avertis:empty {
    display: none;
  }

  /* --- Les autres onglets -------------------------------------------------------------------- */
  .partie {
    container-type: inline-size;
  }
  .partie > :global(* + *) {
    margin-top: 16px;
  }

  /* Au téléphone (D1432) : des onglets au doigt, le bouton du bandeau sur sa ligne, aucun texte sous 12 px. */
  .compact {
    --texte-min: 12px;
    /* La rangée d'onglets défile ; elle n'élargit pas l'accordéon. */
    contain: inline-size;
  }
  .compact > .repere {
    margin-top: 0;
  }
  .compact > .barre-onglets {
    position: static;
    flex-wrap: wrap;
  }
  .compact .acces {
    order: -1;
    width: 100%;
    margin: 0 0 6px;
  }
  .compact .acces :global(.btn) {
    width: 100%;
    min-height: 44px;
  }
  .compact .onglets {
    flex-basis: 100%;
  }
  .compact .remedes {
    width: 100%;
    margin-left: 0;
  }
  .compact .remedes :global(.btn) {
    flex: 1 1 auto;
    height: auto;
    min-height: 44px;
    padding: 8px 12px;
    white-space: normal;
  }
  .compact .etat-ligne b {
    flex: 1 1 75%;
  }
  .compact .etat-ligne {
    padding: 10px 12px;
  }

  @media (max-width: 1180px) {
    .onglets button {
      padding: 0 9px;
      font-size: 14px;
      gap: 6px;
    }
  }
  .compact .onglets button {
    height: 44px;
    padding: 0 14px;
    font-size: 15px;
  }
</style>
