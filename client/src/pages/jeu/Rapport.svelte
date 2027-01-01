<script lang="ts">
  import { monnaie } from '../../lib/monnaie.svelte';
  // Le rapport d'un combat (D608), au dessin de la maquette « Rapport de combat »
  // (maquettes/principale/project/Combat.dc.html) : le bandeau de l'issue, le replay du combat (la même scène
  // que « Revoir le combat », dans la page), le bilan par modèle et « Après le combat ».
  // Pas de butin ni de raid à plusieurs contre l'Essaim. Un raid entre planètes (D685) se lit du côté de
  // l'assaillant ou de la base raidée : état de la base, pillage, prime.
  import { jeu, nomObjet } from '../../lib/base.svelte';
  import { coordonnees } from '../../lib/carte';
  import tranchees from '../../images/tranchees_rapport.webp';
  import raidDehors from '../../images/raid_rapport.webp';
  import { adresseReplay, niveauCombat, ouvrirReplay, resteHorde } from '../../lib/combat.svelte';
  import { cheminBatiment, cheminFlotte } from '../../lib/ecrans';
  import { nomFlotte } from '../../lib/flottes';
  import { dureeJeuReel, nombre, poids, remplir } from '../../lib/format';
  import { IMAGES } from '../../lib/images';
  import { ui } from '../../lib/interface.svelte';
  import Lien from '../../lib/Lien.svelte';
  import { gains, lire, rapports, titre } from '../../lib/rapports.svelte';
  import { betes, bilan, campDuJoueur, cibleInterceptee, hordeGardee, issue, nomAdverse, nomTrain, pointsPerdus, prixReparation, raison } from '../../lib/rapport';
  import { auxCouleursDuJoueur } from '../../lib/replay-couleurs';
  import { nomCible, nomStructure, titreStructure } from '../../lib/villes';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import { photoObjet } from '../../lib/images';
  import Rapports from './Rapports.svelte';

  let { vue, instant }: { vue: VueBase; instant: number } = $props();

  const t = textes.jeu.rapport;
  const combat = $derived((vue.etat.combats ?? []).find((c) => c.instant === instant) ?? null);
  const n = $derived(combat?.salves.length ?? 0);
  const lignes = $derived(combat ? bilan(vue, combat) : []);
  const plusFort = $derived(Math.max(1, ...lignes.map((l) => l.degats)));
  const fin = $derived(combat ? issue(combat) : null);

  /** D1833 : la horde qui attaquait le bastion gardé. */
  const horde = $derived(combat ? hordeGardee(combat) : undefined);
  const pourquoi = $derived(combat ? raison(vue, combat) : null);
  // D1432 : le rapport s'ouvre toujours en haut, même venu du bas d'une autre page.
  let haut = $state<HTMLElement | null>(null);
  $effect(() => {
    void instant;
    haut?.scrollIntoView({ block: 'start' });
  });

  // D1448 : ouvert, il est lu.
  $effect(() => {
    if (combat && rapports.pret) lire(vue, [instant]);
  });
  const recu = $derived(combat ? gains(vue, combat) : []);

  /** Le replay du combat, dans la page (D608, demandé par Preda le 07/12). */
  const adresse = $derived(combat ? adresseReplay(vue, combat, true) : '');

  const date = new Intl.DateTimeFormat('fr-FR', { day: '2-digit', month: '2-digit', hour: '2-digit', minute: '2-digit' });
  const ligne = $derived.by(() => {
    if (!combat) return '';
    const quand = date.format(new Date(combat.instant * 1000));
    if (combat.structure) {
      const s = combat.structure;
      const planete = (textes.jeu.planetes as Record<string, string>)[s.planete] ?? s.planete;
      const valeurs = { date: quand, flotte: nomFlotte(vue, combat.flotte), cible: nomStructure(s.cible, s.planete), planete };
      return s.soutien ? remplir(t.structure.ligne_soutien, { ...valeurs, cible: nomCible(s.cible, s.planete), attaquant: horde ? t.structure.la_horde : s.soutien.attaquant }) : remplir(t.structure.ligne, valeurs);
    }
    if (combat.raid) {
      const planete = (textes.jeu.planetes as Record<string, string>)[combat.raid.planete] ?? combat.raid.planete;
      return remplir(t.ligne_raid, { date: quand, attaquant: combat.raid.attaquant, cible: combat.raid.cible, planete });
    }
    if (combat.interception) {
      const i = combat.interception;
      const nom = (id: string) => (textes.jeu.planetes as Record<string, string>)[id] ?? id;
      const valeurs = { date: quand, intercepteur: i.intercepteur, pillard: i.pillard, cible: cibleInterceptee(combat) };
      return remplir(i.charge ? t.ligne_interception_charge : t.ligne_interception, { ...valeurs, planete_pillard: nom(i.planete_pillard), planete: nom(i.planete) });
    }
    if (combat.train) {
      const i = combat.train;
      const nom = (id: string) => (textes.jeu.planetes as Record<string, string>)[id] ?? id;
      // Un pillage parti avant D1479 ne nomme pas le pilleur : c'est le joueur.
      const valeurs = { date: quand, pilleur: i.pilleur || jeu.nom, train: nomTrain(i.logistic) };
      return remplir(t.train.ligne, { ...valeurs, planete_pilleur: nom(i.planete_pilleur), planete: nom(i.planete) });
    }
    if (combat.defense) {
      const valeurs = { date: quand, base: jeu.nom, planete: (textes.jeu.planetes as Record<string, string>)[jeu.planete] ?? jeu.planete };
      // D1588 : le nid qu'il a réveillé avec la toxine.
      return combat.defense.toxine ? remplir(t.ligne_nid, valeurs) : remplir(t.ligne_vague, { ...valeurs, n: niveauCombat(combat) });
    }
    const lieu = combat.lieu ?? jeu.catalogue!.carte.ruches[combat.ruche];
    return remplir(combat.camp ? (combat.camp.fugitif ? t.repaire.ligne_fugitif : t.repaire.ligne) : combat.horde ? t.ligne_horde : t.ligne_ruche, { date: quand, flotte: nomFlotte(vue, combat.flotte), lieu: lieu ? coordonnees(lieu, 2) : '' });
  });
  const retour = $derived(
    combat?.interception && campDuJoueur(combat) === 'defenseur'
      ? cheminFlotte(combat.interception.flotte_pillard)
      : combat && campDuJoueur(combat) === 'defenseur' && !combat.structure && combat.train?.escorte?.base !== jeu.nom
        ? cheminBatiment(combat.train ? 'gare' : 'perimetre')
        : cheminFlotte(combat?.flotte ?? 0),
  );
  /** D1426 : la carte de la biomasse ramassée (aucune sans biomasse). */
  const biomasse = (kg = 0) => (kg >= 1 ? [{ titre: t.biomasse, texte: t.biomasse_d, valeur: `+${poids(kg)}`, ton: '#5fe0a0' }] : []);
  /** D1831 : un butin en toutes lettres, et son poids. */
  const butin = (lot: Partial<Record<string, number>> | undefined) => {
    const lignes = Object.entries(lot ?? {}).filter((l): l is [string, number] => (l[1] ?? 0) >= 0.5);
    return { kg: lignes.reduce((n, [, q]) => n + q, 0), contenu: lignes.map(([o, q]) => `${nomObjet(o)} ${poids(q)}`).join(', ') };
  };
  /** L'après-combat, comme les cartes de la maquette : un titre, une phrase, une valeur. */
  const apresCombat = $derived.by(() => {
    if (!combat) return [];
    const liste: { titre: string; texte: string; valeur: string; ton: string }[] = [];
    if (combat.structure) {
      // D1463 : l'attaque d'une structure : son état, puis les dégâts des véhicules.
      const s = combat.structure;
      const points = pointsPerdus(combat);
      const mine = butin(s.pille);
      return [
        {
          titre: t.structure.etat,
          texte: remplir(t.structure.etat_d, { cible: titreStructure(s.cible, s.planete) }),
          valeur: `${nombre(Math.min(100, s.etat_pct + s.degats_pct), 1)} % → ${nombre(s.etat_pct, 1)} %`,
          ton: s.soutien ? (s.degats_pct > 0 ? '#ffb547' : '#5fe0a0') : s.degats_pct > 0 ? '#5fe0a0' : '#ffb547',
        },
        ...(mine.kg > 0 ? [{ titre: t.butin_mine, texte: remplir(t.butin_mine_d, { contenu: mine.contenu }), valeur: `+${poids(mine.kg)}`, ton: '#5fe0a0' }] : []),
        // D1833 : les bêtes tombées, et celles que la flotte a abattues de plus.
        ...(horde
          ? [{
              titre: t.structure.betes,
              texte: horde.tombees >= 1 ? remplir(t.structure.betes_grace, { n: nombre(horde.tombees) }) : t.structure.betes_d,
              valeur: remplir(t.structure.betes_valeur, { n: nombre(betes(horde).venues - betes(horde).debout), total: nombre(betes(horde).venues) }),
              ton: '#5fe0a0',
            }]
          : []),
        // D1828 : ce que la flotte venue la soutenir a changé, et ce que sa ligue lui a payé.
        ...(s.soutien && s.soutien.epargnes >= 0.05
          ? [{ titre: t.structure.epargnes, texte: remplir(t.structure.epargnes_d, { cible: nomCible(s.cible, s.planete) }), valeur: remplir(t.structure.epargnes_valeur, { n: nombre(s.soutien.epargnes, 1) }), ton: '#5fe0a0' }]
          : []),
        ...(s.soutien && s.soutien.prime_tx > 0
          ? [{ titre: t.structure.prime, texte: horde ? t.structure.prime_horde : remplir(t.structure.prime_d, { points: nombre(s.soutien.otes), attaquant: s.soutien.attaquant }), valeur: `+${nombre(s.soutien.prime_tx)} ${monnaie.sigle}`, ton: '#5fe0a0' }]
          : []),
        points > 0.5
          ? {
              titre: t.reparations,
              texte: remplir(t.reparations_d, { points: nombre(points) }),
              valeur: `−${nombre(prixReparation(points))} ${monnaie.sigle}`,
              ton: '#ffb547',
            }
          : { titre: t.reparations, texte: t.aucun_degat, valeur: '', ton: '#5fe0a0' },
      ];
    }
    if (combat.raid) {
      const r = combat.raid;
      const assaillant = campDuJoueur(combat) === 'assaillant';
      const pille = Object.entries(r.pille).filter(([, kg]) => (kg ?? 0) > 1e-6);
      const total = pille.reduce((somme, [, kg]) => somme + (kg ?? 0), 0);
      const baisse = r.base_apres_pct < r.base_avant_pct - 1e-9;
      liste.push({
        titre: t.etat_base,
        texte: t.etat_base_d,
        valeur: `${nombre(r.base_avant_pct)} % → ${nombre(r.base_apres_pct)} %`,
        ton: baisse ? (assaillant ? '#5fe0a0' : '#ff7a7a') : '#5fe0a0',
      });
      liste.push(
        total > 0
          ? {
              titre: t.pillage,
              texte: pille.map(([o, kg]) => `${nomObjet(o)} ${poids(kg ?? 0)}`).join(', '),
              valeur: `${assaillant ? '+' : '−'}${poids(total)}`,
              ton: assaillant ? '#5fe0a0' : '#ff7a7a',
            }
          : { titre: t.pillage, texte: combat.flotte_detruite ? t.pillage_tombe : t.pillage_vide, valeur: '', ton: '#ffb547' },
      );
      // D1426 : les débris de la flotte de l'assaillant, pour la base.
      const debris = Object.entries(r.debris ?? {}).filter(([, kg]) => (kg ?? 0) >= 1);
      if (!assaillant && debris.length > 0) {
        const texte = `${t.debris_d} ${debris.map(([o, kg]) => `${nomObjet(o)} ${poids(kg ?? 0)}`).join(', ')}.`;
        liste.push({ titre: t.debris, texte, valeur: `+${poids(debris.reduce((n, [, kg]) => n + (kg ?? 0), 0))}`, ton: '#5fe0a0' });
      }
      // Les voisins en couverture qui ont défendu la base (D689).
      if (r.renforts.length > 0) {
        const noms = r.renforts.map((x) => x.base).join(', ');
        liste.push({ titre: t.renforts, texte: remplir(assaillant ? t.renforts_contre : t.renforts_d, { noms }), valeur: '', ton: assaillant ? '#ffb547' : '#5fe0a0' });
      }
      if (r.tombee) {
        const regles = jeu.catalogue!.flottes.combat.raid;
        liste.push({ titre: t.securisee, texte: remplir(t.securisee_d, { duree: dureeJeuReel(regles.securisee_s) }), valeur: '', ton: '#ffb547' });
      }
      if (assaillant && r.prime_tx > 0) {
        liste.push({ titre: t.prime_touchee, texte: remplir(t.prime_touchee_d, { cible: r.cible }), valeur: `+${nombre(r.prime_tx)} ${monnaie.sigle}`, ton: '#5fe0a0' });
      }
      if (!assaillant && (baisse || total > 0)) {
        liste.push({ titre: t.recherche, texte: remplir(t.recherche_d, { attaquant: r.attaquant }), valeur: '', ton: '#43d1ff' });
      }
      const points = pointsPerdus(combat);
      if (points > 0.5) {
        liste.push({
          titre: t.reparations,
          texte: remplir(t.reparations_d, { points: nombre(points) }),
          valeur: `−${nombre(prixReparation(points))} ${monnaie.sigle}`,
          ton: '#ffb547',
        });
      }
      if (assaillant && combat.flotte_detruite) liste.push({ titre: t.rapatriee, texte: t.rapatriee_d, valeur: '', ton: '#ff7a7a' });
      return liste;
    }
    if (combat.interception) {
      // L'interception (D688) : le pillard arrêté ou blessé, la prime, les réparations.
      const i = combat.interception;
      const intercepteur = campDuJoueur(combat) === 'assaillant';
      if (intercepteur) {
        liste.push(
          i.pillard_detruit
            ? { titre: t.pillard_arrete, texte: remplir(i.charge ? t.pillard_arrete_charge : t.pillard_arrete_d, { cible: cibleInterceptee(combat) }), valeur: '', ton: '#5fe0a0' }
            : { titre: t.pillard_passe, texte: remplir(i.charge ? t.pillard_passe_charge : t.pillard_passe_d, { cible: cibleInterceptee(combat) }), valeur: '', ton: '#ffb547' },
        );
        // D1173, D1831 : ce qu'il lui a repris.
        const repris = butin(i.repris);
        if (repris.kg > 0) liste.push({ titre: t.marchandise_reprise, texte: remplir(t.marchandise_reprise_d, { contenu: repris.contenu }), valeur: `+${poids(repris.kg)}`, ton: '#5fe0a0' });
        else if (i.charge && i.pillard_detruit && !combat.flotte_detruite) liste.push({ titre: t.marchandise_reprise, texte: t.soute_pleine, valeur: '', ton: '#ffb547' });
        if (i.prime_tx > 0) {
          const texte = remplir(t.prime_interception_d, { pillard: i.pillard });
          liste.push({ titre: t.prime_touchee, texte, valeur: `+${nombre(i.prime_tx)} ${monnaie.sigle}`, ton: '#5fe0a0' });
        }
        if ((i.prime_ligue_tx ?? 0) > 0)
          liste.push({ titre: t.prime_ligue, texte: remplir((i.soin_ligue_tx ?? 0) > 0 ? t.prime_ligue_soin : t.prime_ligue_d, { pillard: i.pillard, soin: nombre(i.soin_ligue_tx ?? 0) }), valeur: `+${nombre(i.prime_ligue_tx)} ${monnaie.sigle}`, ton: '#5fe0a0' });
      } else {
        liste.push(
          i.pillard_detruit
            ? i.charge
              ? { titre: t.butin_perdu, texte: t.butin_perdu_d, valeur: '', ton: '#ff7a7a' }
              : { titre: t.raid_manque, texte: remplir(t.raid_manque_d, { cible: cibleInterceptee(combat) }), valeur: '', ton: '#ff7a7a' }
            : i.charge
            ? { titre: t.butin_entame, texte: t.butin_entame_d, valeur: '', ton: '#ffb547' }
            : { titre: t.raid_poursuivi, texte: remplir(t.raid_poursuivi_d, { cible: cibleInterceptee(combat) }), valeur: '', ton: '#ffb547' },
        );
      }
      const points = pointsPerdus(combat);
      if (points > 0.5) {
        liste.push({
          titre: t.reparations,
          texte: remplir(t.reparations_d, { points: nombre(points) }),
          valeur: `−${nombre(prixReparation(points))} ${monnaie.sigle}`,
          ton: '#ffb547',
        });
      }
      if (intercepteur && combat.flotte_detruite) liste.push({ titre: t.rapatriee, texte: t.rapatriee_d, valeur: '', ton: '#ff7a7a' });
      return liste;
    }
    if (combat.train) {
      // D1479 : le train arrêté ou passé, le colis, les réparations du pilleur.
      const i = combat.train;
      const pilleur = campDuJoueur(combat) === 'assaillant';
      if (i.pille) {
        liste.push(
          pilleur
            ? { titre: t.train.pris_h, texte: t.train.pris_d, valeur: '', ton: '#5fe0a0' }
            : { titre: t.train.pille_h, texte: remplir(t.train.pille_d, { pilleur: i.pilleur }), valeur: '', ton: '#ff7a7a' },
        );
      } else {
        liste.push(
          combat.flotte_detruite
            ? { titre: t.train.tombe_k, texte: t.train.tombe_d, valeur: '', ton: pilleur ? '#ff7a7a' : '#5fe0a0' }
            : { titre: t.train.passe_k, texte: t.train.passe_d, valeur: '', ton: pilleur ? '#ffb547' : '#5fe0a0' },
        );
      }
      const points = pointsPerdus(combat);
      if (points > 0.5) {
        liste.push({
          titre: t.reparations,
          texte: remplir(t.reparations_d, { points: nombre(points) }),
          valeur: `−${nombre(prixReparation(points))} ${monnaie.sigle}`,
          ton: '#ffb547',
        });
      }
      if (pilleur && combat.flotte_detruite) liste.push({ titre: t.rapatriee, texte: t.rapatriee_d, valeur: '', ton: '#ff7a7a' });
      return liste;
    }
    if (combat.defense) {
      liste.push(
        combat.defense.degats_pct > 0.05
          ? { titre: t.base_touchee, texte: t.base_touchee_d, valeur: `+${nombre(combat.defense.degats_pct, 1)} %`, ton: '#ff7a7a' }
          : { titre: t.base_tenue, texte: t.base_tenue_d, valeur: '', ton: '#5fe0a0' },
      );
      liste.push(...biomasse(combat.defense.biomasse_kg));
      return liste;
    }
    const regles = jeu.catalogue!.flottes.combat;
    const camp = combat.camp;
    liste.push(
      camp
        ? camp.pris
          ? { titre: camp.fugitif ? t.repaire.fugitif_pris : t.repaire.pris, texte: '', valeur: '', ton: '#5fe0a0' }
          : { titre: camp.fugitif ? t.repaire.fugitif_file : t.repaire.tient, texte: '', valeur: '', ton: '#ffb547' }
        : combat.horde
        ? // D1420 : une horde en marche.
          combat.horde.aneantie
          ? { titre: t.horde_detruite, texte: t.horde_detruite_d, valeur: '', ton: '#5fe0a0' }
          : { titre: t.horde_debout, texte: remplir(t.horde_debout_d, { n: nombre(resteHorde(combat)) }), valeur: '', ton: '#ffb547' }
        : combat.ruche_detruite
        ? { titre: t.ruche_detruite, texte: remplir(t.ruche_detruite_d, { duree: dureeJeuReel(regles.repousse_s) }), valeur: '', ton: '#5fe0a0' }
        : { titre: t.ruche_debout, texte: t.ruche_debout_d, valeur: '', ton: '#ffb547' },
    );
    liste.push(...biomasse(combat.horde?.biomasse_kg));
    const points = pointsPerdus(combat);
    liste.push(
      points > 0.5
        ? {
            titre: t.reparations,
            texte: remplir(t.reparations_d, { points: nombre(points) }),
            valeur: `−${nombre(prixReparation(points))} ${monnaie.sigle}`,
            ton: '#ffb547',
          }
        : { titre: t.reparations, texte: t.aucun_degat, valeur: '', ton: '#5fe0a0' },
    );
    if (combat.flotte_detruite) liste.push({ titre: t.rapatriee, texte: t.rapatriee_d, valeur: '', ton: '#ff7a7a' });
    return liste;
  });
  // D810 : la tempête gênait les tirs des deux camps (BIBLE §11.2 : « on peut attendre qu'il passe »).
  const dangers: Record<string, { nom: string }> = textes.jeu.planete.dangers;
  const apres = $derived(
    combat?.meteo
      ? [
          {
            titre: dangers[combat.meteo.sorte]?.nom ?? combat.meteo.sorte,
            texte: remplir(t.meteo_d, { pct: nombre(combat.meteo.tirs_pct) }),
            valeur: `−${nombre(combat.meteo.tirs_pct)} %`,
            ton: '#8fb0d3',
          },
          ...apresCombat,
        ]
      : apresCombat,
  );
</script>

{#if !combat}
  <section class="pnl vide"><p>{t.introuvable}</p></section>
{:else}
  <div class="rapport" class:etroit={ui.etroit} bind:this={haut}>
    <section class="pnl tete {fin?.ton}">
      <div class="titres">
        <Lien vers={retour} classe="retour">{t.retour}</Lien>
        <h1>
          {titre(combat)}
        </h1>
        <span class="ligne">{ligne}</span>
        {#if pourquoi}<span class="pourquoi">{pourquoi}</span>{/if}
      </div>
      <span class="issue">{fin?.texte}</span>
    </section>

    <!-- D1448 : ce que le combat a rapporté (ou coûté), avant tout le reste. -->
    <section class="pnl gains">
      <h2 class="ttl">{t.gains}</h2>
      {#if recu.length === 0}
        <p>{t.gains_vide}</p>
      {:else}
        <ul>
          {#each recu as g (g.nom + g.valeur)}
            <li class:perte={g.perte}>
              {#if g.objet && photoObjet(g.objet)}<img src={photoObjet(g.objet)} alt="" width="48" height="48" />{/if}
              <span><b class="mono">{g.valeur}</b><span>{g.nom}</span></span>
            </li>
          {/each}
        </ul>
      {/if}
    </section>

    {#if n > 0 && !combat.tranchees}<h2 class="ttl">{remplir(n > 1 ? t.detail_n : t.detail_1, { n })}</h2>{/if}
    {#if n === 0}
      <!-- Un combat sans un seul tir (hordes d'avant D1545) : il n'y a rien à rejouer. -->
    {:else if ui.etroit || combat.tranchees}
      <!-- D2061 : la bataille des tranchées se revoit en plein écran, avec les aménagements du moment. -->
      <!-- D1432 : au téléphone, le ralenti ne tient pas dans la page : une image, et le ralenti en plein écran. -->
      <section class="pnl scene fixe">
        <img src={combat.tranchees ? (combat.tranchees.horde?.raid ? raidDehors : tranchees) : IMAGES.fond} alt="" />
        <button class="btn plein" onclick={() => ouvrirReplay(vue, combat)}>{t.plein_ecran}</button>
      </section>
    {:else}
      <section class="pnl scene">
        {#key combat.instant}<iframe src={adresse} title={t.titre} onload={(e) => auxCouleursDuJoueur(e.currentTarget as HTMLIFrameElement, campDuJoueur(combat) === 'defenseur')}></iframe>{/key}
      </section>
    {/if}

    {#if n > 0 && horde && horde.paquet > 1}<p class="echelle">{remplir(t.structure.echelle, { n: horde.paquet })}</p>{/if}

    <div class="bas">
      <section class="pnl bilan">
        <h2 class="ttl">{t.bilan}</h2>
        <div class="lbl rangee entete">
          <span>{t.modele}</span>{#if !ui.etroit}<span>{t.camp}</span>{/if}<span>{t.engages}</span><span>{ui.etroit ? t.perdus : t.neutralises}</span>{#if !ui.etroit}<span>{t.restants}</span><span>{combat.tranchees ? '' : t.infliges}</span>{/if}
        </div>
        {#each lignes as l (l.modele.cle)}
          <div class="rangee" class:joueur={l.modele.joueur} class:allie={!l.modele.joueur && l.modele.camp === campDuJoueur(combat)}>
            <b>{l.modele.nom}</b>
            {#if !ui.etroit}<span class="camp">{l.modele.renfort ?? (l.modele.joueur ? t.camp_vous : combat.structure?.soutien && l.modele.camp === 'defenseur' ? t.camp_allie : combat.raid || combat.interception || combat.structure || combat.train || combat.camp ? nomAdverse(combat) : t.camp_essaim)}</span>{/if}
            <span class="mono">{l.engages}</span>
            <span class="mono" class:perte={l.neutralises > 0}>{l.neutralises || '—'}</span>
            {#if !ui.etroit}
            <span class="mono">{l.restants}</span>
            <span class="degats" class:vide={!!combat.tranchees}>
              <span class="jauge"><span style:width="{(l.degats / plusFort) * 100}%"></span></span>
              <span class="mono">{nombre(l.degats)}</span>
            </span>
            {/if}
          </div>
        {/each}
      </section>

      <section class="pnl apres">
        <h2 class="ttl">{t.apres}</h2>
        {#each apres as a (a.titre)}
          <div class="carte" style:border-left-color={a.ton}>
            <span class="mots"><b style:color={a.ton}>{a.titre}</b><span>{a.texte}</span></span>
            {#if a.valeur}<span class="mono valeur" style:color={a.ton}>{a.valeur}</span>{/if}
          </div>
        {/each}
        {#if !ui.etroit && n > 0 && !combat.tranchees}<button class="btn plein" onclick={() => ouvrirReplay(vue, combat)}>{t.plein_ecran}</button>{/if}
      </section>
    </div>
    <Rapports {vue} tous ouvert={instant} />
  </div>
{/if}

<style>
  .rapport {
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding: 22px 24px 28px;
  }
  .pnl {
    background: rgba(4, 10, 22, 0.78);
    border: 1px solid rgba(120, 190, 255, 0.2);
  }
  .vide {
    margin: 24px;
    padding: 20px;
    color: #c9dbef;
  }
  .ttl {
    margin: 0;
    font: 700 13px var(--titre);
    letter-spacing: 3px;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  .lbl {
    font: 600 10px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  .mono {
    font-family: var(--mono);
  }

  /* Le bandeau : l'issue à droite, verte, rouge ou orange. */
  .tete {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 22px;
    padding: 16px 20px;
    --ton: #5fe0a0;
    border-color: color-mix(in srgb, var(--ton) 35%, transparent);
  }
  .tete.defaite {
    --ton: #ff7a7a;
  }
  .tete.repli {
    --ton: #ffb547;
  }
  .titres {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .titres :global(.retour) {
    font: 700 12px var(--titre);
    letter-spacing: 4px;
    text-transform: uppercase;
    color: #43d1ff;
    text-decoration: none;
  }
  .titres :global(.retour:hover) {
    color: #fff;
  }
  h1 {
    margin: 0;
    font: 700 34px var(--titre);
    letter-spacing: 5px;
    line-height: 1;
    text-transform: uppercase;
    color: #e8f3ff;
  }
  .ligne {
    font-size: 13px;
    color: #c9dbef;
  }
  .pourquoi {
    font-size: 14px;
    color: var(--ton);
  }
  .issue {
    margin-left: auto;
    padding: 8px 18px;
    border: 1px solid var(--ton);
    background: color-mix(in srgb, var(--ton) 8%, transparent);
    color: var(--ton);
    font: 700 22px var(--titre);
    letter-spacing: 6px;
    text-transform: uppercase;
  }

  .gains {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px 24px;
    padding: 12px 16px;
  }
  .gains p {
    margin: 0;
    color: #c9dbef;
  }
  .gains ul {
    display: flex;
    flex-wrap: wrap;
    gap: 10px 22px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .gains li {
    display: flex;
    align-items: center;
    gap: 10px;
    color: #5fe0a0;
  }
  .gains li.perte {
    color: #ff7a7a;
  }
  .gains li > span:last-child {
    display: flex;
    flex-direction: column;
  }
  .gains b {
    font-size: 19px;
  }
  .gains li span span {
    font-size: 13px;
    color: #c9dbef;
  }

  /* Le replay du combat, à la largeur du rapport. */
  .scene {
    aspect-ratio: 16 / 9;
    max-height: 72vh;
    overflow: hidden;
  }
  .scene iframe {
    display: block;
    width: 100%;
    height: 100%;
    border: 0;
  }

  .echelle {
    margin: -6px 0 0;
    font-size: 13px;
    color: #c9dbef;
  }

  /* Le bas : le bilan par modèle à gauche, l'après-combat à droite. */
  /* L'un sous l'autre quand la page est étroite (Canal Radio ouvert en 1024 × 768). */
  .bas {
    display: flex;
    flex-wrap: wrap;
    gap: 16px;
    align-items: start;
  }
  .bilan {
    flex: 1.4 1 430px;
    min-width: 0;
  }
  .apres {
    flex: 1 1 290px;
    min-width: 0;
  }
  .bilan .ttl {
    padding: 12px 14px;
  }
  .rangee {
    --c: #ff9a3d;
    display: grid;
    grid-template-columns: 1.6fr 90px 0.7fr 0.7fr 0.7fr 1fr;
    gap: 10px;
    align-items: center;
    padding: 7px 14px;
    border-bottom: 1px solid rgba(120, 190, 255, 0.06);
    color: #e8f3ff;
  }
  /* Les tourelles et les Marines que la flotte défend : son camp, pas l’adversaire. */
  .rangee.allie {
    --c: #a9c4e6;
  }
  .rangee.joueur {
    --c: #43d1ff;
  }
  .rangee.entete {
    padding: 8px 14px;
    border-top: 1px solid rgba(120, 190, 255, 0.12);
    border-bottom: 1px solid rgba(120, 190, 255, 0.12);
  }
  .rangee b {
    font: 700 14px var(--titre);
    letter-spacing: 1px;
  }
  .camp {
    font: 700 11px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
    color: var(--c);
  }
  .perte {
    color: #ff7a7a;
  }
  .degats.vide {
    visibility: hidden;
  }
  .degats {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .jauge {
    flex: 1;
    height: 5px;
    background: rgba(255, 255, 255, 0.08);
  }
  .jauge span {
    display: block;
    height: 100%;
    background: var(--c);
  }
  .degats .mono {
    width: 52px;
    font-size: 12px;
    text-align: right;
  }
  .apres {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px;
  }
  .carte {
    display: flex;
    align-items: flex-start;
    gap: 10px;
    padding: 8px 10px;
    background: rgba(2, 6, 14, 0.5);
    border-left: 3px solid;
  }
  .mots {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .mots b {
    font: 700 13px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
  }
  .mots span {
    font-size: 12px;
    line-height: 1.45;
    color: #c9dbef;
  }
  .valeur {
    font-size: 13px;
    white-space: nowrap;
  }
  .scene.fixe {
    position: relative;
    display: grid;
    place-items: center;
  }
  .scene.fixe img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    opacity: 0.7;
  }
  .scene.fixe .btn {
    position: relative;
    min-height: 44px;
  }
  .etroit.rapport {
    padding: 14px 10px 20px;
  }
  .etroit .tete {
    padding: 14px;
    gap: 14px;
  }
  .etroit .issue {
    margin-left: 0;
  }
  .etroit .rangee {
    grid-template-columns: minmax(0, 1fr) 70px 70px;
  }
  .etroit .lbl {
    font-size: 12px;
    letter-spacing: 1px;
  }
  .etroit .rangee b {
    color: var(--c);
  }
  .etroit .rangee b {
    overflow-wrap: anywhere;
  }
  .etroit .titres :global(.retour) {
    display: inline-flex;
    align-items: center;
    min-height: 44px;
    letter-spacing: 2px;
  }
  @media (max-width: 900px) {
    .bilan,
    .apres {
      flex-basis: 100%;
    }
    h1 {
      font-size: 24px;
    }
  }
</style>
