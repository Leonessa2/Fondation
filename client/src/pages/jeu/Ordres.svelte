<script lang="ts">
  // Ce qu'une flotte arrêtée peut faire là où elle est : charger, livrer, décharger (D544), prospecter
  // un gisement (D555). Les mêmes boutons sur la carte et sur la page de la flotte.
  import { agir, jeu, nomObjet, publics, recupererButin, recupererPublic } from '../../lib/base.svelte';
  import { estA, nomFlotte } from '../../lib/flottes';
  import { remplir } from '../../lib/format';
  import { pret, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { Action } from '../../types/Action';
  import type { VueBase } from '../../types/VueBase';

  let { vue, numero }: { vue: VueBase; numero: number } = $props();

  const t = textes.jeu.flotte;
  const interets: Record<string, string> = textes.jeu.planete.interets;
  const butins: Record<string, string> = textes.jeu.planete.butins;
  const annonces: Record<string, { titre: string }> = textes.jeu.missions;
  const missions = jeu.catalogue!.missions.mission;
  const etape = $derived(vue.etat.tutoriel);

  /** `faire` : un ordre qui ne passe pas par une action de la base (un point d'un autre colon, D631). */
  type Ordre = { action?: Action; faire?: () => Promise<boolean>; libelle: string; succes?: string; etape: number };
  const ordres = $derived.by((): Ordre[] => {
    const flotte = vue.etat.flottes[numero];
    if (!flotte) return [];
    const liste: Ordre[] = [];
    const marquee = missions.find((m) => m.id === vue.etat.mission);
    const portee = missions.find((m) => m.id === flotte.mission);
    const caisses = (id: string) => id === jeu.catalogue!.missions.tutoriel;
    if (marquee && !portee && estA(flotte, marquee.retrait)) {
      liste.push({
        action: { type: 'recuperer', flotte: numero },
        libelle: caisses(marquee.id) ? t.recuperer : t.recuperer_autre,
        etape: TUTO.RECUPERER,
      });
    }
    if (portee && estA(flotte, portee.livraison)) {
      liste.push({
        action: { type: 'livrer', flotte: numero },
        libelle: caisses(portee.id) ? t.livrer : t.livrer_autre,
        succes: remplir(t.accomplie, { nom: annonces[portee.id].titre }),
        etape: TUTO.LIVRER,
      });
    }
    // Les survivants (D636) restent à bord à la base : on les dépose dans une Métropole.
    if (Object.keys(flotte.soute).some((o) => o !== 'survivant') && estA(flotte, vue.base)) {
      liste.push({
        action: { type: 'decharger', flotte: numero },
        libelle: t.decharger,
        succes: t.decharge,
        etape: TUTO.DECHARGER,
      });
    }
    const survivants = flotte.soute.survivant ?? 0;
    if (survivants > 0 && Object.values(jeu.catalogue!.carte.villes).some((lieu) => estA(flotte, lieu))) {
      const prime = survivants * jeu.catalogue!.evenements.regles.prime_survivant_tx;
      liste.push({
        action: { type: 'deposer_survivants', flotte: numero },
        libelle: remplir(t.deposer_survivants, { n: survivants, prime }),
        succes: remplir(t.survivants_deposes, { n: survivants, prime }),
        etape: TUTO.LIBRE,
      });
    }
    const gisement = jeu.catalogue!.carte.gisement.find((g) => estA(flotte, g.point));
    if (gisement && !vue.etat.foreuse.gisements.includes(gisement.roche)) {
      liste.push({
        action: { type: 'prospecter', flotte: numero },
        libelle: t.prospecter,
        succes: remplir(t.prospecte, { roche: nomObjet(gisement.roche).toLowerCase() }),
        etape: TUTO.LIBRE,
      });
    }
    // Un point d'intérêt repéré par la cartographie (D611) : n'importe quelle flotte le récupère.
    for (const p of vue.etat.points_interet.filter((p) => estA(flotte, p.point))) {
      const nom = interets[p.sorte] ?? p.sorte;
      liste.push({
        action: { type: 'recuperer_interet', flotte: numero, numero: p.numero },
        libelle: t.recuperer_interet,
        succes: remplir(t.recupere_interet, { nom }),
        etape: TUTO.LIBRE,
      });
    }
    // Le point d'un autre colon, devenu public (D631) : le premier arrivé le prend.
    for (const p of publics.liste.filter((p) => estA(flotte, p.point.point))) {
      const nom = interets[p.point.sorte] ?? p.point.sorte;
      liste.push({
        faire: () =>
          recupererPublic({ base: p.base, numero: p.point.numero, flotte: numero }, remplir(t.recupere_interet, { nom })),
        libelle: remplir(t.recuperer_public, { nom: p.repere_par }),
        etape: TUTO.LIBRE,
      });
    }
    // Le butin d'un événement public (D636) : le premier arrivé le prend.
    for (const b of (vue.butins ?? []).filter((b) => !publics.pris.includes(b.id) && estA(flotte, b.point))) {
      const nom = butins[b.sorte] ?? b.sorte;
      const prime = jeu.catalogue!.evenements.sorte.find((s) => s.id === b.sorte)?.prime_tx ?? 0;
      const nid = b.sorte === 'nid';
      liste.push({
        faire: () =>
          recupererButin({ id: b.id, flotte: numero }, nid ? remplir(t.nid_detruit, { prime }) : remplir(t.recupere_interet, { nom })),
        libelle: nid ? remplir(t.detruire_nid, { prime }) : t.ramasser_butin,
        etape: TUTO.LIBRE,
      });
    }
    // Les déchets se jettent dans la nature, loin de la base et des villes (D640).
    const dechets = jeu.catalogue!.capitale.inspection.dechets;
    const carte = jeu.catalogue!.carte;
    const enVille = Object.values(carte.villes).some((p) => p && estA(flotte, p)) || estA(flotte, carte.capitale);
    if (!enVille && !estA(flotte, vue.base) && dechets.some((o) => (flotte.soute[o] ?? 0) > 0)) {
      liste.push({ action: { type: 'jeter', flotte: numero }, libelle: t.jeter_dechets, succes: t.dechets_jetes, etape: TUTO.LIBRE });
    }
    // D827 : pendant une Tempête solaire, la Métropole donne de l'eau ; jetée sur un feu tout proche, elle l'éteint.
    const solaire = jeu.catalogue!.dangers.tempete_solaire;
    if (solaire) {
      const tempete = vue.etat.journal.some((m) => m.quoi.type === 'tempete_solaire' && m.quoi.fin > vue.maintenant);
      if (tempete && Object.values(carte.villes).some((p) => p && estA(flotte, p))) {
        liste.push({ action: { type: 'charger_eau', flotte: numero }, libelle: t.charger_eau, succes: t.eau_chargee, etape: TUTO.LIBRE });
      }
      if ((flotte.soute[solaire.eau.objet] ?? 0) >= solaire.eau.par_feu_kg && !flotte.trajet) {
        for (const g of (vue.dangers ?? []).filter((g) => g.sorte === solaire.feu && /^(solaire|brasier)-/.test(g.id))) {
          const rayon = jeu.catalogue!.dangers.sorte.find((x) => x.id === g.sorte)?.rayon_u ?? 0;
          if (Math.hypot(flotte.position[0] - g.point[0], flotte.position[1] - g.point[1]) > rayon + solaire.eau.portee_u) continue;
          liste.push({
            action: { type: 'eteindre', flotte: numero, feu: g.id },
            libelle: remplir(textes.jeu.planete.jeter_eau, { nom: nomFlotte(vue, numero) }),
            succes: textes.jeu.planete.feu_eteint,
            etape: TUTO.LIBRE,
          });
          break;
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
          libelle: remplir(t.acheter_camp, { nom, quantite: vrac ? `${quantite} kg` : `${quantite}`, prix: Math.ceil(quantite * a.prix_tx) }),
          succes: remplir(t.achete_camp, { nom }),
          etape: TUTO.LIBRE,
        });
      }
      // Effacer son casier (D656) : un service du camp, très cher.
      if (vue.etat.casier.length > 0) {
        const prix = jeu.catalogue!.marche_noir.regles.effacer_casier_tx;
        liste.push({
          action: { type: 'effacer_casier', flotte: numero, camp: c.id },
          libelle: remplir(t.effacer_casier, { prix }),
          succes: t.casier_efface,
          etape: TUTO.LIBRE,
        });
      }
    }
    // Dans une Métropole, le Centre de recyclage enlève les déchets de la soute, sans course (D664).
    const villeIci = Object.values(carte.villes).some((p) => p && estA(flotte, p));
    const kgDechets = dechets.reduce((s, o) => s + (flotte.soute[o] ?? 0), 0);
    if (villeIci && kgDechets > 0) {
      const prix = Math.ceil(kgDechets * jeu.catalogue!.recyclage.enlevement_kg_tx);
      liste.push({
        action: { type: 'enlever_dechets', flotte: numero },
        libelle: remplir(t.enlever_dechets, { kg: Math.round(kgDechets), prix }),
        succes: t.dechets_enleves,
        etape: TUTO.LIBRE,
      });
    }
    // Pendant la prise en main, un ordre n'est proposé qu'au moment où l'IA le demande.
    return etape >= TUTO.LIBRE ? liste : liste.filter((o) => o.etape === etape);
  });
</script>

{#each ordres as ordre (ordre.libelle)}
  <button
    class="btn plein bloc"
    class:clignote={ordre.etape === etape && pret()}
    disabled={jeu.occupe}
    onclick={() => void (ordre.faire ? ordre.faire() : ordre.action && agir(ordre.action, ordre.succes))}
  >
    {ordre.libelle}
  </button>
{/each}
