<script lang="ts">
  // Ce qu'une flotte arrêtée peut faire là où elle est : charger, livrer, décharger (D544), prospecter
  // un gisement (D555). Les mêmes boutons sur la carte et sur la page de la flotte.
  import { voitEtat } from '../../lib/acces';
  import { arrivees, chargerEtLivrer } from '../../lib/arrivees';
  import { agir, attaquerAbandonnee, fiche, jeu, lireColonies, nomObjet, objetCompte, publics, recupererButin, recupererPoint, recupererPublic } from '../../lib/base.svelte';
  import { extrait, nomDuPoint, primeConvoi, primeDuPoint } from '../../lib/points';
  import { cargaison, colonieIci, deposer, passager, poidsDe } from '../../lib/depots';
  import { direBesoins, prixAu } from '../../lib/depannages.svelte';
  import { aPorteeDuFeu, cuves, estA, nomFlotte, vole } from '../../lib/flottes';
  import { nombre, poids, remplir } from '../../lib/format';
  import { nomStructure, nomVille } from '../../lib/villes';
  import { avisToxine, doseAuNid } from '../../lib/toxine.svelte';
  import { lieuGarnison, rationsDe } from '../../lib/vivres';
  import { pret, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { Action } from '../../types/Action';
  import type { PointInteret } from '../../types/PointInteret';
  import type { VueBase } from '../../types/VueBase';

  // D1459 : `barre`, dans la barre de la flotte sur la carte : seulement ce qu'on ramasse ou qu'on livre ici, en petits boutons.
  let { vue, numero, barre = false }: { vue: VueBase; numero: number; barre?: boolean } = $props();

  const t = textes.jeu.flotte;
  const td = textes.jeu.depannage;
  const butins: Record<string, string> = textes.jeu.planete.butins;
  const to = textes.jeu.ouvrage;
  const annonces: Record<string, { titre: string }> = textes.jeu.missions;
  const missions = $derived(vue.missions);
  const etape = $derived(vue.etat.tutoriel);

  /** D1410 : le bouton dit le geste et son prix ; `note`, au-dessus, dit de quoi il s’agit (objet, stock, lieu).
   *  `faire` : un ordre qui ne passe pas par une action de la base (un point d'un autre colon, D631). */
  type Ordre = { action?: Action; faire?: () => Promise<boolean>; libelle: string; note?: string; succes?: string; etape: number; court?: boolean; second?: boolean; /** D1747 : ce qui serait perdu : le geste demande alors une confirmation. */ perte?: string };
  /** L'ordre dont on attend la confirmation (son libellé). */
  let aConfirmer = $state<string | null>(null);
  // D1747 : arrêtée loin de la base, elle est peut-être chez un autre colon : la carte, elle, les connaît déjà.
  const loin = $derived.by(() => {
    const f = vue.etat.flottes[numero];
    return !!f && etape >= TUTO.LIBRE && !f.trajet && !f.saut && !estA(f, vue.base);
  });
  $effect(() => {
    if (loin) void lireColonies();
  });
  /** D1588 : la dose à bord, au nid : ce qui en sortira se lit au-dessus du bouton. */
  const auNid = $derived(doseAuNid(vue, vue.etat.flottes[numero]));
  const ordres = $derived.by((): Ordre[] => {
    const flotte = vue.etat.flottes[numero];
    if (!flotte) return [];
    const liste: Ordre[] = [];
    // D1873, D1876 : au travail sur place : elle ne fait rien d'autre avant la fin.
    if (flotte.ouvrage)
      return [{ action: { type: 'arreter_ouvrage', flotte: numero }, libelle: to.arreter, etape: TUTO.LIBRE, court: true }];
    const marquee = missions.find((m) => m.id === vue.etat.mission);
    const portee = missions.find((m) => m.id === flotte.mission);
    const caisses = (id: string) => id === jeu.catalogue!.missions.tutoriel;
    // D1572 : le geste et sa suite en un clic (« Récupérer et rentrer », « Livrer et rentrer »), comme sur la base ; prendre
    // ou livrer sans repartir reste possible, dessous.
    const suite = arrivees(vue).find((a) => a.numero === numero);
    const enchaine = suite && ([textes.jeu.arrivees.recuperer, textes.jeu.arrivees.attaquer, textes.jeu.arrivees.livrer, textes.jeu.toxine.verser_rentrer] as string[]).includes(suite.libelle);
    if (suite && enchaine) liste.push({ faire: suite.faire, libelle: suite.libelle, note: auNid ? avisToxine() : undefined, etape: TUTO.LIBRE, court: true });
    // D1812, D1814 : le geste d'un métier : poser une plateforme de surveillance, dépanner une flotte voisine.
    if (suite && (suite.libelle === textes.jeu.arrivees.poser_plateforme || suite.libelle === td.depanner))
      liste.push({ faire: suite.faire, libelle: suite.libelle, note: suite.texte, etape: TUTO.LIBRE, court: true });
    // D1814 : abîmée ou vide loin de la base, elle appelle un Logistic ; le prix est connu avant.
    const besoin = vue.depannages.find((b) => b.flotte === numero);
    if (flotte.depannage) {
      liste.push({
        action: { type: 'appeler_depannage', flotte: numero, oui: false },
        libelle: td.retirer,
        note: td.appelle,
        succes: td.retire,
        etape: TUTO.LIBRE,
        court: true,
        second: true,
      });
    } else if (besoin) {
      liste.push({
        action: { type: 'appeler_depannage', flotte: numero, oui: true },
        libelle: td.appeler,
        note: remplir(td.appeler_note, { quoi: direBesoins(besoin.besoins), tx: prixAu(besoin.besoins) }),
        succes: td.appelee,
        etape: TUTO.LIBRE,
        court: true,
        second: true,
      });
    }
    if (marquee && !portee && estA(flotte, marquee.retrait)) {
      liste.push({
        // D1535 : hors de la prise en main, elle part livrer aussitôt : après « Charger », plus rien ne se passait.
        ...(etape >= TUTO.LIBRE ? { faire: () => chargerEtLivrer(vue, numero, marquee.livraison) } : { action: { type: 'recuperer' as const, flotte: numero } }),
        libelle: marquee.toxine ? textes.jeu.toxine.charger_partir : etape >= TUTO.LIBRE ? textes.jeu.arrivees.charger : caisses(marquee.id) ? t.recuperer : t.recuperer_autre,
        etape: TUTO.RECUPERER,
        court: true,
      });
    }
    if (portee && estA(flotte, portee.livraison)) {
      liste.push({
        action: { type: 'livrer', flotte: numero },
        libelle: portee.toxine ? textes.jeu.toxine.verser_ici : caisses(portee.id) ? t.livrer : t.livrer_autre,
        succes: portee.toxine ? textes.jeu.toxine.versee : remplir(t.accomplie, { nom: annonces[portee.id].titre }),
        etape: TUTO.LIVRER,
        court: true,
        second: enchaine,
      });
    }
    // Les survivants (D636) restent à bord à la base : on les dépose dans une Métropole.
    // D1450 : le carburant reste dans la Cuve ; une fois la prise en main finie, on ne décharge que le reste.
    const aDecharger = (o: string) => !passager(o) && (vue.etat.tutoriel < TUTO.LIBRE || !fiche(o)?.liquide);
    if (Object.keys(flotte.soute).some(aDecharger) && estA(flotte, vue.base)) {
      liste.push({
        action: { type: 'decharger', flotte: numero },
        libelle: t.decharger,
        succes: t.decharge,
        etape: TUTO.DECHARGER,
        court: true,
      });
    }
    const survivants = flotte.soute.survivant ?? 0;
    // D1178 : la Capitale les reçoit aussi ; D1778 : et les Résidences.
    const accueils = [
      ...Object.values(jeu.catalogue!.carte.villes),
      jeu.catalogue!.carte.capitale,
      ...(vue.infrastructures?.mines ?? []).filter((m) => m.sorte === 'habitation').map((m) => m.point),
    ];
    if (survivants > 0 && accueils.some((lieu) => estA(flotte, lieu))) {
      const prime = survivants * jeu.catalogue!.evenements.regles.prime_survivant_tx;
      liste.push({
        action: { type: 'deposer_survivants', flotte: numero },
        libelle: remplir(t.deposer_survivants, { prime }),
        note: remplir(t.deposer_survivants_note, { n: survivants }),
        succes: remplir(t.survivants_deposes, { n: survivants, prime }),
        etape: TUTO.LIBRE,
      });
    }
    // D1875 : un fugitif à bord : la Métropole ou la Capitale paie sa prime.
    const fugitifs = flotte.soute.fugitif ?? 0;
    if (fugitifs > 0 && [...Object.values(jeu.catalogue!.carte.villes), jeu.catalogue!.carte.capitale].some((lieu) => estA(flotte, lieu))) {
      const prime = nombre(fugitifs * jeu.catalogue!.evenements.regles.prime_fugitif_tx);
      liste.push({ action: { type: 'livrer_fugitif', flotte: numero }, libelle: remplir(to.livrer, { prime }), succes: remplir(to.radio_livre, { prime }), etape: TUTO.LIBRE });
    }
    /** D1873, D1874 : ce qu'on fait d'un point : l'extraire, le ravitailler, ou en prendre le contenu. */
    const geste = (p: PointInteret, sinon: string) =>
      extrait(jeu.catalogue!, p.sorte) ? to.extraire : p.sorte === 'convoi' ? remplir(to.ravitailler, { prime: nombre(primeConvoi(jeu.catalogue!, p)) }) : p.course ? remplir(to.partir_course, { prime: nombre(primeDuPoint(jeu.catalogue!, p)) }) : p.sorte === 'bandits' ? t.attaquer_camp : sinon;
    // Un point d'intérêt repéré par la cartographie (D611) : n'importe quelle flotte le récupère.
    for (const p of vue.etat.points_interet.filter((p) => estA(flotte, p.point))) {
      liste.push({
        faire: () => recupererPoint(numero, p.numero, p.sorte === 'convoi' ? undefined : nomDuPoint(p)),
        libelle: geste(p, t.recuperer_interet),
        etape: TUTO.LIBRE,
        court: true,
        second: enchaine,
      });
    }
    // Le point d'un autre colon, devenu public (D631) : le premier arrivé le prend.
    for (const p of publics.liste.filter((p) => estA(flotte, p.point.point))) {
      const nom = nomDuPoint(p.point);
      liste.push({
        faire: () =>
          recupererPublic({ base: p.base, numero: p.point.numero, flotte: numero }, remplir(t.recupere_interet, { nom })),
        libelle: geste(p.point, t.recuperer_public),
        note: remplir(t.recuperer_public_note, { nom: p.repere_par }),
        etape: TUTO.LIBRE,
        court: true,
      });
    }
    // D1747 : chez un autre colon : lui laisser la cargaison ; il l'accepte ou la refuse à son Quai.
    const colonie = colonieIci(flotte);
    const don = colonie ? cargaison(flotte) : {};
    if (colonie && Object.keys(don).length > 0) {
      liste.push({
        faire: () => deposer(numero, null, colonie, don),
        libelle: remplir(textes.jeu.depots.deposer_tout, { kg: poids(poidsDe(don)), nom: colonie.nom }),
        note: Object.entries(don).map(([o, q]) => objetCompte(o, q)).join(', '),
        etape: TUTO.LIBRE,
        court: true,
      });
    }
    // D1180 : une colonie abandonnée de la planète, sous la flotte : l'attaquer (il faut des armes).
    for (const v of publics.abandonnees.filter((v) => estA(flotte, v.point))) {
      liste.push({
        faire: () => attaquerAbandonnee({ base: v.nom, flotte: numero }, remplir(t.abandonnee_attaquee, { nom: v.nom })),
        libelle: t.attaquer_abandonnee,
        note: remplir(t.attaquer_abandonnee_note, { nom: v.nom }),
        etape: TUTO.LIBRE,
      });
    }
    // Le butin d'un événement public (D636) : le premier arrivé le prend.
    for (const b of (vue.butins ?? []).filter((b) => !publics.pris.includes(b.id) && estA(flotte, b.point))) {
      const nom = butins[b.sorte] ?? b.sorte;
      const prime = jeu.catalogue!.evenements.sorte.find((s) => s.id === b.sorte)?.prime_tx ?? 0;
      const nid = b.sorte === 'nid';
      const repare = b.sorte === 'panne' || b.sorte === 'avarie';
      const fuite = b.sorte === 'fugitif';
      liste.push({
        faire: () =>
          recupererButin({ id: b.id, flotte: numero }, nid ? remplir(t.nid_detruit, { prime }) : repare ? to.lance : fuite ? to.radio_fugitif : remplir(t.recupere_interet, { nom })),
        libelle: nid ? remplir(t.detruire_nid, { prime }) : repare ? remplir(to.reparer, { prime: nombre(prime) }) : fuite ? to.arreter_fugitif : b.sorte === 'bandits' ? t.attaquer_camp : t.ramasser_butin,
        etape: TUTO.LIBRE,
        court: true,
      });
    }
    // D1460 : ses rations, à la garnison de l'État devant laquelle elle est arrêtée.
    const rations = rationsDe(flotte.soute);
    if (rations >= 1) {
      for (const [structure, v] of Object.entries(vue.etat.vivres ?? {})) {
        const lieu = v && lieuGarnison(structure);
        if (!v || !lieu || !estA(flotte, lieu) || v.max - v.rations < 1) continue;
        liste.push({
          action: { type: 'livrer_rations', flotte: numero, structure },
          libelle: remplir(textes.jeu.vivres.livrer, { nom: nomStructure(structure, jeu.planete) }),
          note: remplir(voitEtat(vue) ? textes.jeu.vivres.livrer_note : textes.jeu.vivres.livrer_a_bord, { n: nombre(v.rations), max: nombre(v.max), bord: nombre(rations) }),
          succes: textes.jeu.vivres.livrees,
          court: true,
          etape: TUTO.LIBRE,
        });
      }
    }
    // D1820 : ses missiles contre-mesure, à la structure de l'État devant laquelle elle est arrêtée.
    const contre = jeu.catalogue!.flottes.combat.missiles;
    const portees = contre.contremesures.reduce((s, o) => s + Math.floor(flotte.soute[o] ?? 0), 0);
    if (portees >= 1) {
      for (const [structure, m] of Object.entries(vue.etat.contremesures_etat ?? {})) {
        if (!m || !estA(flotte, m.point) || (vue.etat.structures_prises ?? []).includes(structure)) continue;
        const la = contre.contremesures.reduce((s, o) => s + Math.floor(m.charges[o] ?? 0), 0);
        if (la >= m.places) continue;
        liste.push({
          action: { type: 'installer_contremesures', flotte: numero, structure },
          libelle: remplir(textes.jeu.contremesures_etat.installer, { nom: nomStructure(structure, jeu.planete) }),
          note: remplir(voitEtat(vue) ? textes.jeu.contremesures_etat.installer_note : textes.jeu.contremesures_etat.installer_a_bord, { n: la, max: m.places, bord: portees, prix: nombre(contre.prime_tx[0]), prix2: nombre(contre.prime_tx[1]) }),
          succes: textes.jeu.contremesures_etat.posees,
          court: true,
          etape: TUTO.LIBRE,
        });
      }
    }
    // Les déchets se jettent dans la nature, loin de la base et des villes (D640).
    const dechets = jeu.catalogue!.recyclage.enleve; // D750 : pas la ferraille
    const carte = jeu.catalogue!.carte;
    const enVille = Object.values(carte.villes).some((p) => p && estA(flotte, p)) || estA(flotte, carte.capitale);
    if (!enVille && !estA(flotte, vue.base) && dechets.some((o) => (flotte.soute[o] ?? 0) > 0)) {
      const quoi = dechets.filter((o) => (flotte.soute[o] ?? 0) > 0).map((o) => objetCompte(o, flotte.soute[o] ?? 0)).join(', ');
      liste.push({ action: { type: 'jeter', flotte: numero }, libelle: t.jeter_dechets, succes: t.dechets_jetes, etape: TUTO.LIBRE, second: true, perte: remplir(textes.jeu.vehicule.jeter_sur, { quoi }) });
    }
    // D827, D332 : dès qu'un feu brûle, la Métropole remplit les cuves ; une cuve pleine éteint un feu tout proche.
    const solaire = jeu.catalogue!.dangers.tempete_solaire;
    if (solaire) {
      const feux = (vue.dangers ?? []).filter((g) => g.sorte === solaire.feu);
      const c = cuves(flotte);
      if (feux.length > 0 && c.cuves > c.pleines && Object.values(carte.villes).some((p) => p && estA(flotte, p))) {
        liste.push({ action: { type: 'charger_eau', flotte: numero }, libelle: t.charger_eau, succes: t.eau_chargee, etape: TUTO.LIBRE });
      }
      if (c.pleines > 0) {
        for (const g of feux) {
          const rayon = jeu.catalogue!.dangers.sorte.find((x) => x.id === g.sorte)?.rayon_u ?? 0;
          if (!aPorteeDuFeu(flotte, g.point, rayon)) continue;
          liste.push({
            action: { type: 'eteindre', flotte: numero, feu: g.id },
            libelle: remplir(vole(flotte) ? textes.jeu.planete.larguer_eau : textes.jeu.planete.jeter_eau, { nom: nomFlotte(vue, numero) }),
            succes: textes.jeu.planete.feu_eteint,
            etape: TUTO.LIBRE,
          });
          break;
        }
      }
    }
    // D994 : le stock d'une roche d'une mine, partagé par la planète (comme `moteur::infrastructures::disponible`).
    const stockMine = (mine: string, objet: string) => {
      // D1104 : une ferme hydroponique a son propre stock.
      const ferme = vue.infrastructures?.mines.some((x) => x.id === mine && x.ferme);
      const r = ferme ? jeu.catalogue!.capitale.ferme_stock : jeu.catalogue!.capitale.mine_stock;
      const m = vue.etat.manques_mines?.[`${mine}/${objet}`];
      const manque = m ? Math.max(0, m.kg - (r.refait_kg_h * Math.max(0, vue.maintenant - m.le)) / 3600) : 0;
      return Math.max(0, r.max_kg - manque);
    };
    // D989 : devant une mine industrielle, ses roches au kg (100 kg à la fois) ; devant l'Iris, les Métropoles des autres planètes.
    const infra = vue.infrastructures;
    for (const m of (infra?.mines ?? []).filter((m) => estA(flotte, m.point))) {
      // D1104 : une ferme ne vend que le produit de la saison.
      for (const a of m.article.filter((a) => !a.saison || a.saison === vue.saison)) {
        const nom = nomObjet(a.objet);
        liste.push({
          action: { type: 'acheter_mine', flotte: numero, mine: m.id, objet: a.objet, quantite: 100 },
          libelle: remplir(t.acheter_mine, { prix: nombre(Math.ceil(100 * a.prix_tx - 1e-9)) }),
          note: remplir(t.acheter_mine_note, { nom, stock: nombre(Math.floor(stockMine(m.id, a.objet))) }),
          succes: remplir(m.ferme ? t.achete_ferme : t.achete_mine, { nom }),
          etape: TUTO.LIBRE,
        });
      }
    }
    // D993 : l'Iris ne laisse passer que les flottes faites de véhicules Logistique.
    const logistique =
      flotte.vaisseaux.length > 0 && flotte.vaisseaux.every((v) => jeu.catalogue!.capitale.iris.vehicules.includes(v.modele));
    if (infra?.iris && logistique && estA(flotte, infra.iris)) {
      const peage = jeu.catalogue!.capitale.iris.peage_tx;
      const ailleurs = vue.change.monnaies.filter((p) => p !== 'px' && p !== vue.etat.planete);
      for (const p of jeu.catalogue!.metropole.planete.filter((p) => ailleurs.includes(p.id))) {
        for (const ville of p.villes) {
          liste.push({
            action: { type: 'franchir_iris', flotte: numero, ville },
            libelle: remplir(t.franchir_iris, { tx: nombre(peage) }),
            note: remplir(t.franchir_iris_note, { ville: nomVille(ville) }),
            succes: remplir(t.iris_franchi, { ville: nomVille(ville) }),
            etape: TUTO.LIBRE,
          });
        }
      }
    }
    // Le camp de marché noir (D638) : on n'y achète qu'arrêté dessus, sans taxe ; un lot à la fois.
    for (const c of (vue.camps ?? []).filter((c) => estA(flotte, c.point) && !publics.raids.some((r) => r.camp === c.id && r.arrivee <= vue.maintenant))) {
      for (const a of jeu.catalogue!.marche_noir.article) {
        const vrac = jeu.catalogue!.objets.objet.find((o) => o.id === a.objet)?.vrac ?? false;
        const quantite = vrac ? 100 : 1;
        const nom = nomObjet(a.objet);
        liste.push({
          action: { type: 'acheter_camp', flotte: numero, camp: c.id, objet: a.objet, quantite },
          libelle: remplir(t.acheter_camp, { quantite: vrac ? `${quantite} kg` : `${quantite}`, prix: nombre(Math.ceil(quantite * a.prix_tx)) }),
          note: nom,
          succes: remplir(t.achete_camp, { nom }),
          etape: TUTO.LIBRE,
        });
      }
      // Effacer son casier (D656) : un service du camp, très cher.
      if (vue.etat.casier.length > 0) {
        const prix = jeu.catalogue!.marche_noir.regles.effacer_casier_tx;
        liste.push({
          action: { type: 'effacer_casier', flotte: numero, camp: c.id },
          libelle: remplir(t.effacer_casier, { prix: nombre(prix) }),
          succes: t.casier_efface,
          etape: TUTO.LIBRE,
        });
      }
    }
    // Dans une Métropole, le Centre de recyclage enlève les déchets de la soute, sans course (D664).
    const villeIci = Object.values(carte.villes).some((p) => p && estA(flotte, p));
    const kgDechets = dechets.reduce((s, o) => s + (flotte.soute[o] ?? 0), 0);
    if (villeIci && kgDechets > 0) {
      const prix = Math.floor(kgDechets * jeu.catalogue!.recyclage.enlevement_kg_tx + 1e-9);
      liste.push({
        action: { type: 'enlever_dechets', flotte: numero },
        libelle: remplir(t.enlever_dechets, { prix: nombre(prix) }),
        note: remplir(t.enlever_dechets_note, { kg: nombre(Math.round(kgDechets)) }),
        succes: t.dechets_enleves,
        etape: TUTO.LIBRE,
      });
    }
    // Pendant la prise en main, un ordre n'est proposé qu'au moment où l'IA le demande.
    return etape >= TUTO.LIBRE ? liste : liste.filter((o) => o.etape === etape);
  });
  const donner = (ordre: Ordre) => void (ordre.faire ? ordre.faire() : ordre.action && agir(ordre.action, ordre.succes));
</script>

{#if barre}
  {#each ordres.filter((o) => o.court && !o.second) as ordre, i (`${i}:${ordre.libelle}`)}
    <button
      class="btn sm plein"
      disabled={jeu.occupe}
      title={ordre.note}
      onclick={() => donner(ordre)}
    >
      {ordre.libelle}
    </button>
  {/each}
{:else}
{#each ordres as ordre, i (`${i}:${ordre.note ?? ''}:${ordre.libelle}`)}
  <div class="geste">
    {#if ordre.note}<span class="note">{ordre.note}</span>{/if}
    {#if ordre.perte && aConfirmer === ordre.libelle}
      <span class="perte" role="alert">{ordre.perte}</span>
      <div class="choix">
        <button
          class="btn warn"
          disabled={jeu.occupe}
          onclick={() => {
            aConfirmer = null;
            donner(ordre);
          }}>{textes.jeu.vehicule.jeter_oui}</button
        >
        <button class="btn ghost" onclick={() => (aConfirmer = null)}>{textes.jeu.vehicule.jeter_non}</button>
      </div>
    {:else}
      <button
        class="btn bloc"
        class:plein={!ordre.second}
        class:ghost={ordre.second}
        class:clignote={ordre.etape === etape && pret()}
        disabled={jeu.occupe}
        onclick={() => (ordre.perte ? (aConfirmer = ordre.libelle) : donner(ordre))}
      >
        {ordre.libelle}
      </button>
    {/if}
  </div>
{/each}
{/if}

<style>
  .geste {
    display: grid;
    gap: 4px;
  }
  .geste + :global(.geste) {
    margin-top: 4px;
  }
  .note {
    color: #c9dbef;
    font-size: 13px;
    line-height: 1.35;
  }
  .perte {
    color: #ff9d8a;
    font-size: 13px;
    line-height: 1.35;
  }
  .choix {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 6px;
  }
  /* D1410 : un texte plus long que le bouton passe à la ligne, il ne sort jamais du cadre. */
  .geste .btn.bloc {
    height: auto;
    min-height: 34px;
    padding: 7px 10px;
    line-height: 1.3;
    text-align: center;
    white-space: normal;
  }
  @media (max-width: 900px) {
    .geste .btn.bloc,
    .choix .btn {
      min-height: 44px;
    }
  }
</style>
