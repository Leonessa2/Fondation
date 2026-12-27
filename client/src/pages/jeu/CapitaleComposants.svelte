<script lang="ts">
  // La sous-page Composants de la Capitale (D1163, maquette T8 validée, D1164, D1165) : ses bâtiments présentés comme
  // ceux d'une colonie. Le décor, la barre des bâtiments par famille, puis son résumé (état, chiffres clés, ce qui lui
  // manque, combat) ou la page d'un bâtiment (bannière, rôle, deux chiffres, onglets, état en une ligne). Le joueur
  // regarde seulement (D1164) : l'État décide, le joueur agit par les lois et les besoins du jour.
  import { voitEtat } from '../../lib/acces';
  import { api } from '../../lib/api';
  import { agir, fiche as ficheObjet, jeu, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { couleurEtat } from '../../lib/batiments';
  import { niveauEtat, niveauMaxEtat, niveauStructure, PREFIXE_USINE, REMPART, reparationVilles, tourellesStructure } from '../../lib/batimentsEtat';
  import { lignesInfrastructure } from '../../lib/infraEtat';
  import LignesBatiments, { type LigneBatiment } from './LignesBatiments.svelte';
  import { COMPOSANTS, composant as fiche, familles, rangStock } from '../../lib/composantsCapitale';
  import { CHEMIN_CAPITALE, cheminComposantCapitale, cheminInfrastructure } from '../../lib/ecrans';
  import { duree, nombre, poids, remplir } from '../../lib/format';
  import { bastions } from '../../lib/front';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { IMAGES } from '../../lib/images';
  import Lien from '../../lib/Lien.svelte';
  import { CAPITALE } from '../../lib/regions';
  import { enStock } from '../../lib/vivres';
  import textes from '../../textes/fr.json';
  import type { FicheInfrastructure } from '../../types/FicheInfrastructure';
  import type { Production } from '../../types/Production';
  import type { VueBase } from '../../types/VueBase';
  import type { ChantierEtat } from '../../types/ChantierEtat';
  import type { GestionStructure } from '../../types/GestionStructure';
  import { texteChantier, textesFlottes } from '../../lib/chantierEtat';
  import GererVille from './GererVille.svelte';
  import GestionChantier from './GestionChantier.svelte';
  import ReparerAvecFlotte from './ReparerAvecFlotte.svelte';
  import { nomStructure } from '../../lib/villes';
  import RegistreEtat from './RegistreEtat.svelte';
  import ResumeStructure from './ResumeStructure.svelte';

  let { vue, id }: { vue: VueBase; id: string | null } = $props();

  const t = textes.jeu.composants_capitale;
  const tu = textes.jeu.usines;
  const noms: Record<string, string> = t.noms;
  const roles: Record<string, string> = t.roles;
  const ateliers: Record<string, { nom: string; texte: string }> = tu.ateliers;
  const unites: Record<string, string> = tu.unites_chaine;
  const nomsInfra: Record<string, string> = textes.jeu.planete.mines;
  const planetes: Record<string, string> = textes.jeu.planetes;

  // D1767 (Preda, 25/12) : sa production, ses stocks et leurs pages : la ligue Logistic, et qui la gère ; les autres colons
  // voient son état, son résumé de combat et ses bâtiments.
  const vu = $derived(voitEtat(vue));
  const ouvert = $derived(vu ? fiche(id) : null);
  const groupes = familles();
  const image = $derived(ouvert?.image ?? IMAGES.capitale);

  // Ce que le serveur dit de la Capitale (le dernier partage de sa production) et de ses infrastructures.
  let p = $state<Production | null>(null);
  let erreur = $state(false);
  let infras = $state<FicheInfrastructure[]>([]);
  $effect(() => {
    void vue.maintenant;
    api
      .usines()
      .then((r) => {
        p = r;
        erreur = false;
      })
      .catch(() => (erreur = true));
  });
  $effect(() => {
    const ici = jeu.planete;
    api
      .infrastructures(ici)
      .then((r) => (infras = r))
      .catch(() => (infras = []));
  });

  const pct = (x: number) => Math.round(x * 100);
  const regles = $derived(jeu.catalogue?.capitale.ateliers_capitale.population);
  const niveauCapitale = $derived(niveauStructure('capitale', CAPITALE));

  // Le stock contre sa réserve visée, objet par objet.
  type LigneStock = { objet: string; stock: number; vise: number; route: number; part: number };
  const enRoute = (prod: Production, objet: string) => prod.en_route.reduce((s, e) => s + (e.contenu[objet] ?? 0), 0);
  const lignesStock = $derived.by((): LigneStock[] => {
    if (!p) return [];
    const prod = p;
    const objets = new Set([...Object.keys(prod.stock), ...Object.keys(prod.reserves)]);
    return [...objets]
      .map((objet) => {
        const stock = prod.stock[objet] ?? 0;
        const vise = prod.reserves[objet] ?? 0;
        return { objet, stock, vise, route: enRoute(prod, objet), part: vise > 0 ? Math.min(1, stock / vise) : 1 };
      })
      .filter((l) => l.stock > 1e-6 || l.vise > 1e-6)
      .sort((a, b) => rangStock(a.objet) - rangStock(b.objet));
  });
  const visees = $derived(lignesStock.filter((l) => l.vise > 1e-6));
  const reserve = $derived(visees.length ? visees.reduce((s, l) => s + l.part, 0) / visees.length : 1);
  const plusBas = $derived(visees.length ? visees.reduce((a, b) => (b.part < a.part ? b : a)) : null);
  const centrale = $derived(p?.usines.find((u) => u.id === 'centrale') ?? null);
  // D1400 : la Station des eaux et l'Usine à gaz, Bâtiments-Capital à part entière.
  const usine = (id: string) => p?.usines.find((u) => u.id === id) ?? null;
  const servis = (id: string) => {
    const u = usine(id);
    return u && p ? (p.parts[u.produit] ?? 1) : 1;
  };
  const courant = $derived(p && centrale && p.capitale.mw > 0 ? Math.min(1, centrale.capacite_h / p.capitale.mw) : 1);
  const productivite = $derived(p && p.capitale.batiments.length ? Math.min(...p.capitale.batiments.map((b) => b.productivite)) : 1);
  const abimees = $derived(infras.filter((f) => f.perte_pct > 0.05));
  const nomInfra = (f: FicheInfrastructure) => nomsInfra[f.id] ?? f.id;
  const nomsAteliers = (ids: string[]) => ids.map((a) => ateliers[a]?.nom ?? a).join(', ');

  const abonnements = $derived(vue.reseaux.filter((r) => r.fin != null));
  const servi = $derived(Math.min(1, ...abonnements.map((r) => vue.etat.parts_reseaux?.[r.id] ?? 1)));

  // « Ce qui lui manque » : ses besoins du jour, ses infrastructures abîmées, sa réserve la plus basse.
  type Manque = { texte: string; bouton: string; vers: string; grave: boolean };
  const manques = $derived.by((): Manque[] => {
    const liste: Manque[] = [];
    for (const b of vue.etat.besoins_capitale ?? []) {
      liste.push({ texte: remplir(t.manque_besoin, { objet: nomObjet(b.objet), q: quantiteCourte(b.objet, b.quantite) }), bouton: t.bouton_besoins, vers: '/capitale/commandes', grave: false });
    }
    // Les abonnements du colon à la Régie ne sont plus servis en entier.
    if (abonnements.length > 0 && servi < 0.999) liste.push({ texte: remplir(tu.pour_toi_deleste, { pct: pct(servi) }), bouton: t.bouton_regie, vers: '/capitale/reseaux', grave: true });
    if (!vu) return liste;
    for (const f of abimees) {
      liste.push({
        texte: remplir(t.manque_infra, { nom: nomInfra(f), etat: nombre(f.etat_pct), ateliers: nomsAteliers(f.ateliers), perte: nombre(f.perte_pct) }),
        bouton: t.bouton_fiche,
        vers: cheminInfrastructure(f.id),
        grave: f.etat_pct < 1,
      });
    }
    if (plusBas && plusBas.part < 0.25 && !(vue.etat.besoins_capitale ?? []).some((b) => b.objet === plusBas.objet)) {
      liste.push({ texte: remplir(t.manque_reserve, { objet: nomObjet(plusBas.objet), pct: pct(plusBas.part) }), bouton: t.bouton_entrepot, vers: cheminComposantCapitale('entrepot'), grave: true });
    }
    return liste;
  });

  const PERIMETRE = 2 * Math.PI * 50;
  const etatCapitale = $derived(p?.etat_pct ?? 100);

  // La page d'un bâtiment : ses onglets.
  let onglet = $state('fonctionnement');
  let registrePossible = $state(true);
  $effect(() => {
    void id;
    onglet = id === 'entrepot' ? 'stock' : 'fonctionnement';
  });
  const onglets = $derived(
    id === 'entrepot'
      ? [
          { id: 'stock', nom: t.onglet_stock },
          { id: 'besoins', nom: t.onglet_besoins },
          ...(registrePossible ? [{ id: 'registre', nom: t.onglet_registre }] : []),
        ]
      : [{ id: 'fonctionnement', nom: t.onglet_fonctionnement }],
  );
  // La ligue Logistic (et le panneau d'essai) lisent le registre ; les autres colons n'ont pas l'onglet.
  $effect(() => {
    if (id !== 'entrepot') return;
    api
      .registreEtat({ heures: 1 })
      .then(() => (registrePossible = true))
      .catch(() => (registrePossible = false));
  });

  // D1167 : les Chantiers de l'État (le sien, et ceux de toutes ses structures).
  let chantiers = $state<ChantierEtat[]>([]);
  $effect(() => {
    void vue.maintenant;
    api
      .chantiersEtat(jeu.planete)
      .then((r) => (chantiers = r))
      .catch(() => (chantiers = []));
  });
  // D1432 (A19) : les structures abîmées d'abord, les autres repliées.
  const abimes = $derived(chantiers.filter((c) => c.etat_pct < 99.5).sort((a, b) => a.etat_pct - b.etat_pct));
  const intacts = $derived(chantiers.filter((c) => c.etat_pct >= 99.5));
  let intactsVus = $state(false);
  // D1432 (A18) : un besoin du jour se livre d'ici, comme au bureau des commandes.
  const tco = textes.jeu.capitale.commande;
  const besoinsJour = $derived((vue.etat.besoins_capitale ?? []).filter((b) => b.debut <= vue.maintenant && vue.maintenant < b.fin));
  const rrep = jeu.catalogue!.capitale.ateliers_capitale.reparateurs;
  const rc = jeu.catalogue!.capitale.ateliers_capitale.constructeur;
  const sonChantier = $derived(chantiers.find((c) => c.id === 'capitale') ?? null);
  // D1303 : après un geste, la gestion rendue (les Chantiers relus ensuite à l'heure suivante).
  const rendu = (r: { gestion: GestionStructure; robots: number }) => {
    chantiers = chantiers.map((c) => (c.id === 'capitale' ? { ...c, gestion: r.gestion, robots: r.robots } : c));
  };
  const nomChantier = (id: string) => (id.startsWith('infra:') ? (nomsInfra[id.slice(6)] ?? id) : nomStructure(id));

  const atelier = $derived(p && ouvert?.atelier ? (p.capitale.batiments.find((b) => b.id === ouvert.id) ?? null) : null);

  // D1193 (Preda, 18/12 : « les composants de la Capitale doivent être présentés comme ceux des Superviseurs ») : son
  // infrastructure (Chantier, Enceinte, Caserne, Dépôt, Commandement), puis sa production, en lignes ; chacun ouvre sa page.
  const tb = textes.jeu.batiments_etat;
  const imageDe = (id: string) => COMPOSANTS.find((c) => c.id === id)?.image;
  const niveauUsine = (id: string) => {
    const max = niveauMaxEtat(`${PREFIXE_USINE}${id}`);
    return max > 0 ? remplir(tb.niv, { n: niveauEtat(`${PREFIXE_USINE}${id}`), max }) : undefined;
  };
  const lignesInfra = $derived.by((): LigneBatiment[] =>
    lignesInfrastructure(CAPITALE, {
      chantier: sonChantier,
      etatPct: etatCapitale,
      maintenant: vue.maintenant,
      tourelles: Math.max(0, tourellesStructure('capitale').length - (sonChantier?.gestion.reserve_tourelles ?? 0)),
      vers: !vu ? {} : {
        chantier: cheminComposantCapitale('chantier'),
        enceinte: cheminComposantCapitale('perimetre'),
        caserne: cheminComposantCapitale('caserne'),
        depot: cheminComposantCapitale('entrepot'),
      },
      etats: p && vu
        ? {
            caserne: remplir(t.etat_caserne, { n: nombre(p.stock.escouade ?? 0) }),
            depot: remplir(t.etat_depot, { pct: pct(reserve), n: nombre(p.en_route.length) }),
          }
        : {},
    }),
  );
  const lignesProduction = $derived.by((): LigneBatiment[] => {
    if (!p || !vu) return [];
    const prod = p;
    const liste: LigneBatiment[] = [
      {
        id: 'centrale',
        image: imageDe('centrale'),
        nom: noms.centrale,
        niveau: niveauUsine('centrale'),
        role: roles.centrale ?? '',
        etat: courant < 0.999 ? remplir(tu.delestage, { pct: pct(courant) }) : tu.servis,
        pouvoir: remplir(t.pouvoir_centrale, { mw: nombre(prod.capitale.mw), cap: nombre(centrale?.capacite_h ?? 0) }),
        ok: courant >= 0.999,
        vers: cheminComposantCapitale('centrale'),
        jauge: { lib: t.mesures.centrale, val: `${pct(courant)} %`, pct: courant * 100, couleur: couleurEtat(courant * 100) },
      },
    ];
    for (const id of ['eaux', 'usine_gaz']) {
      const u = usine(id);
      if (!u) continue;
      const s = servis(id);
      const unite = (tu.unites as Record<string, string>)[u.produit] ?? '';
      liste.push({
        id,
        image: imageDe(id),
        nom: noms[id] ?? id,
        niveau: niveauUsine(id),
        role: roles[id] ?? '',
        etat: s < 0.999 ? remplir(tu.delestage, { pct: pct(s) }) : tu.servis,
        pouvoir: remplir(t.pouvoir_reseau, { cap: nombre(u.capacite_h), d: nombre(u.demande_h), u: unite }),
        ok: s >= 0.999,
        vers: cheminComposantCapitale(id),
        jauge: { lib: t.mesures.servis, val: `${pct(s)} %`, pct: s * 100, couleur: couleurEtat(s * 100) },
      });
    }
    for (const b of prod.capitale.batiments) {
      const couvre = b.besoin_h > 0 ? b.capacite_h / b.besoin_h : 1;
      const ton = b.productivite < 0.999 ? 'rouge' : couvre < 0.999 ? 'orange' : 'vert';
      liste.push({
        id: b.id,
        image: imageDe(b.id),
        nom: ateliers[b.id]?.nom ?? noms[b.id] ?? b.id,
        niveau: remplir(tb.niv, { n: b.niveau, max: b.niveau }).split(' / ')[0],
        role: ateliers[b.id]?.texte ?? '',
        etat: ton === 'rouge' ? remplir(t.gene, { pct: pct(b.productivite) }) : ton === 'orange' ? remplir(t.juste, { pct: pct(couvre) }) : t.ok,
        pouvoir: remplir(t.pouvoir_atelier, { q: nombre(b.capacite_h), unite: unites[b.unite] ?? '', mw: nombre(b.mw) }),
        ok: ton === 'vert',
        vers: cheminComposantCapitale(b.id),
        jauge: { lib: t.mesures.productivite, val: `${pct(b.productivite)} %`, pct: b.productivite * 100, couleur: couleurEtat(b.productivite * 100) },
      });
    }
    return liste;
  });
  const infrasAtelier = $derived(ouvert ? infras.filter((f) => f.ateliers.includes(ouvert.id)) : []);
  const nomBastion = (i: number | null | undefined) => (i === null || i === undefined ? '' : (bastions()[i]?.nom ?? `${i + 1}`));
  function lieuEnvoi(lieu: string): string {
    if (lieu.startsWith('gare:')) return remplir(t.lieu_gare, { n: Number(lieu.slice(5)) + 1 });
    if (lieu.startsWith('train:')) return remplir(t.lieu_train, { n: Number(lieu.slice(6)) + 1 });
    return t.lieu_capitale;
  }
  const versEnvoi = (e: { bastion: number | null; vers: string }) =>
    e.bastion !== null ? remplir(t.vers_bastion, { bastion: remplir(textes.jeu.front.titre, { nom: nomBastion(e.bastion) }) }) : e.vers.startsWith('gare:') ? remplir(t.vers_gare, { n: Number(e.vers.slice(5)) + 1 }) : '';
  const escouadesEnRoute = $derived(p ? p.en_route.filter((e) => (e.contenu.escouade ?? 0) > 0) : []);

  // L'état en une ligne et les deux chiffres en haut à droite, selon le bâtiment.
  type Chiffre = { lib: string; val: string; unite?: string; pied?: string };
  const tete = $derived.by((): { sous: string; chiffres: Chiffre[]; ton: 'vert' | 'orange' | 'rouge'; etat: string } => {
    const vide = { sous: '', chiffres: [], ton: 'vert' as const, etat: '' };
    if (!p || !ouvert) return vide;
    const pop = p.capitale.population;
    if (atelier) {
      const unite = unites[atelier.unite] ?? '';
      const couvre = atelier.besoin_h > 0 ? atelier.capacite_h / atelier.besoin_h : 1;
      const ton = atelier.productivite < 0.999 ? 'rouge' : couvre < 0.999 ? 'orange' : 'vert';
      return {
        sous: remplir(t.sous_atelier, { n: atelier.niveau, l: atelier.lignes }),
        chiffres: [
          { lib: t.peut, val: nombre(atelier.capacite_h), unite, pied: remplir(textes.jeu.composants_capitale.faut + ' {q}', { q: nombre(atelier.besoin_h) }) },
          { lib: t.courant, val: nombre(atelier.mw), unite: 'MW', pied: `${t.allure} ${pct(atelier.allure)} %` },
        ],
        ton,
        etat: ton === 'rouge' ? remplir(t.gene, { pct: pct(atelier.productivite) }) : ton === 'orange' ? remplir(t.juste, { pct: pct(couvre) }) : t.ok,
      };
    }
    if (ouvert.id === 'entrepot') {
      return {
        sous: remplir(tu.reserve_val, { h: nombre(p.capitale.reserve_h) }),
        chiffres: [
          { lib: t.mesures.reserve, val: `${pct(reserve)}`, unite: '%' },
          { lib: t.cles.envois, val: nombre(p.en_route.length) },
        ],
        ton: plusBas && plusBas.part < 0.25 ? 'rouge' : reserve < 0.6 ? 'orange' : 'vert',
        etat: plusBas && plusBas.part < 0.6 ? remplir(t.stock_etat_bas, { pct: pct(reserve), objet: nomObjet(plusBas.objet) }) : remplir(t.stock_etat_ok, { pct: pct(reserve) }),
      };
    }
    if (ouvert.id === 'centrale') {
      return {
        sous: '',
        chiffres: [
          { lib: t.centrale_ateliers, val: nombre(p.capitale.mw), unite: 'MW' },
          { lib: tu.capacite, val: nombre(centrale?.capacite_h ?? 0), unite: 'MW' },
        ],
        ton: courant < 0.999 ? 'orange' : 'vert',
        etat: courant < 0.999 ? remplir(tu.delestage, { pct: pct(courant) }) : tu.servis,
      };
    }
    if (ouvert.id === 'eaux' || ouvert.id === 'usine_gaz') {
      const u = usine(ouvert.id);
      const s = servis(ouvert.id);
      const unite = u ? ((tu.unites as Record<string, string>)[u.produit] ?? '') : '';
      return {
        sous: '',
        chiffres: [
          { lib: tu.capacite, val: nombre(u?.capacite_h ?? 0), unite },
          { lib: t.demande, val: nombre(u?.demande_h ?? 0), unite },
        ],
        ton: s < 0.999 ? 'orange' : 'vert',
        etat: s < 0.999 ? remplir(tu.delestage, { pct: pct(s) }) : tu.servis,
      };
    }
    if (ouvert.id === 'caserne') {
      const h = regles?.escouade_habitants ?? 10;
      const manque = (p.stock.habitant ?? 0) < h;
      return {
        sous: remplir(t.caserne_faut_val, { b: nombre(pop.escouades_h, 2) }),
        chiffres: [
          { lib: t.caserne_forme, val: nombre(pop.caserne_h, 2), unite: '/ h' },
          { lib: t.cles.escouades, val: nombre(p.stock.escouade ?? 0) },
        ],
        ton: manque ? 'orange' : 'vert',
        etat: manque ? remplir(t.caserne_manque, { n: nombre(p.stock.habitant ?? 0), h }) : t.caserne_ok,
      };
    }
    if (ouvert.id === 'chantier') {
      const c = sonChantier;
      return {
        sous: c ? remplir(textes.jeu.chantier_etat.robots, { n: c.robots }) : '',
        chiffres: c ? [{ lib: t.etat, val: nombre(c.etat_pct), unite: '%' }] : [],
        ton: c && c.etat_pct < 99.5 ? 'orange' : 'vert',
        etat: c ? texteChantier(c, c.etat_pct, vue.maintenant) : '',
      };
    }
    return {
      sous: remplir(t.perimetre_remparts_val, { n: niveauEtat(REMPART), max: niveauMaxEtat(REMPART), v: nombre(reparationVilles(), 1) }),
      chiffres: [{ lib: t.etat, val: nombre(etatCapitale), unite: '%' }],
      ton: etatCapitale < 99.5 ? 'orange' : 'vert',
      etat: '',
    };
  });
  const role = $derived(
    !ouvert
      ? ''
      : ouvert.atelier
        ? (ateliers[ouvert.id]?.texte ?? '')
        : ouvert.id === 'caserne' && regles
          ? remplir(roles.caserne, { h: nombre(regles.escouade_habitants), m: quantiteCourte('munitions_normale', regles.escouade_munitions_kg), p: nombre(regles.escouade_plaques, 2) })
          : (roles[ouvert.id] ?? ''),
  );
</script>

<section class="detail aeree">
  <img class="decor" src={image} alt="" />
  <div class="voile"></div>
  <div class="defile">
    <div class="place-visio" aria-hidden="true"></div>
    <!-- D1193 : la barre des bâtiments sur leurs pages ; le résumé les montre en lignes, comme un Superviseur. -->
    {#if ouvert !== null}<div class="barre-cadre">
      <nav class="barre-noms" aria-label={t.batiments}>
        {#each groupes as groupe, g (g)}
          <div class="fam-noms" role="group" aria-label={t.familles[g]} title={t.familles[g]} style:--n={groupe.length}>
            {#each groupe as c (c.id)}
              <Lien vers={cheminComposantCapitale(c.id)} classe={`nom${c.id === id ? ' ici' : ''}`}>
                <span class="symbole" title={noms[c.id]}><Icone trace={c.icone.trace} couleur={c.icone.couleur} taille={16} /></span>
                <span class="nom-texte" title={noms[c.id]}>{noms[c.id]}</span>
              </Lien>
            {/each}
          </div>
        {/each}
      </nav>
    </div>{/if}

    <div class="contenu">
      {#if ouvert === null}
        <header class="tete-base">
          <p class="sur">{remplir(t.sur, { planete: planetes[jeu.planete] ?? jeu.planete })}</p>
          <h2>{t.titre}</h2>
          <p class="etat-base">{remplir(t.sous, { n: niveauCapitale, b: lignesInfra.length + (vu ? lignesProduction.length || COMPOSANTS.length - 4 : 0) })}</p>
        </header>
        <nav class="onglets-page" aria-label={t.onglets_aide}>
          <Lien vers={CHEMIN_CAPITALE} classe="onglet">{t.onglets.services}</Lien>
          <span class="onglet choisi" aria-current="page">{t.onglets.composants}</span>
        </nav>
        {#if erreur}
          <p class="note">{t.erreur}</p>
        {:else if p === null}
          <p class="note" role="status">{t.charge}</p>
        {:else}
          {@const prod = p}
          <div class="resume">
            {#if vu}<div class="rangee">
              <div class="etat cadre">
                <div class="anneau">
                  <svg viewBox="0 0 120 120" width="120" height="120" aria-hidden="true">
                    <circle cx="60" cy="60" r="50" fill="none" stroke="rgba(120,190,255,.12)" stroke-width="9" />
                    <circle cx="60" cy="60" r="50" fill="none" stroke={couleurEtat(etatCapitale)} stroke-width="9" stroke-dasharray="{(Math.min(100, etatCapitale) / 100) * PERIMETRE} {PERIMETRE}" transform="rotate(-90 60 60)" />
                  </svg>
                  <p><span class="pct">{nombre(etatCapitale)}<small>%</small></span><span class="lab">{t.etat}</span></p>
                </div>
                <div class="mesures">
                  {#each [{ nom: t.mesures.centrale, v: courant * 100 }, { nom: t.mesures.reserve, v: reserve * 100 }, { nom: t.mesures.productivite, v: productivite * 100 }] as m (m.nom)}
                    <p class="mesure">
                      <span class="lab">{m.nom}</span>
                      <span class="fil"><span style:width="{Math.min(100, m.v)}%" style:background={couleurEtat(m.v)}></span></span>
                      <span class="mono">{nombre(m.v)} %</span>
                    </p>
                  {/each}
                </div>
              </div>
              <ul class="cles cadre">
                <li><span class="lab">{t.cles.energie}</span><span class="valeur">{nombre(prod.capitale.mw)} / {nombre(centrale?.capacite_h ?? 0)}<small> MW</small></span></li>
                <li><span class="lab">{t.cles.habitants}</span><span class="valeur">{nombre(prod.stock.habitant ?? 0)} / {nombre(prod.capitale.population.habitants_max)}</span></li>
                <li><span class="lab">{t.cles.escouades}</span><span class="valeur">{nombre(prod.stock.escouade ?? 0)}</span></li>
                <li><span class="lab">{t.cles.envois}</span><span class="valeur">{nombre(prod.en_route.length)}</span></li>
                <!-- Ce que montrait la page Usines : les bastions servis, le courant des Relais, les abonnés de la Régie. -->
                <li><span class="lab">{tu.bastions}</span><span class="valeur">{prod.en_service}<small> {remplir(tu.bastions_val, { m: pct(prod.part_munitions), c: pct(prod.part_carburant) })}</small></span></li>
                <li><span class="lab">{tu.relais}</span><span class="valeur">{pct(prod.part_relais)}<small> %</small></span></li>
                <li><span class="lab">{tu.abonnes}</span><span class="valeur">{nombre(prod.abonnes)}</span></li>
              </ul>
            </div>{/if}
            <div class="rangee">
              <section class="cadre">
                <h3 class="lab">{t.manque}</h3>
                <ul class="taches">
                  {#each manques as m (m.texte)}
                    <li class:grave={m.grave}><span>{m.texte}</span><Lien vers={m.vers} classe="btn sm">{m.bouton}</Lien></li>
                  {:else}
                    <li class="calme"><span>{t.rien}</span></li>
                  {/each}
                </ul>
                <p class="discret">{t.lecture}</p>
              </section>
              <section class="cadre">
                <h3 class="lab">{t.combat}</h3>
                <ResumeStructure sorte="capitale" niveau={niveauCapitale} cible="capitale" />
              </section>
            </div>
          </div>
          <div class="lignes-bat">
            <LignesBatiments titre={tb.titre} lignes={lignesInfra} voir={tb.voir}>
              {#snippet apres(lid)}
                {#if lid === 'chantier'}<ReparerAvecFlotte {vue} cible="capitale" point={jeu.catalogue!.carte.capitale as [number, number]} abimee={etatCapitale < 99.95} /><GestionChantier {vue} id="capitale" chantier={sonChantier} onrendu={rendu} />{/if}
                {#if lid === 'enceinte' || lid === 'caserne' || lid === 'depot'}<GererVille id="capitale" chantier={sonChantier} partie={lid} onrendu={rendu} />{/if}
              {/snippet}
            </LignesBatiments>
            {#if vu}<LignesBatiments titre={t.production} lignes={lignesProduction} voir={tb.voir} />{/if}
          </div>
        {/if}
      {:else}
        <div class="batiment">
          <header class="tete">
            <div class="haut">
              <div class="identite">
                <Lien vers={cheminComposantCapitale(null)} classe="retour">
                  <Icone trace={SIGNES.gauche} taille={13} />
                  {t.retour}
                  <span style:color={couleurEtat(etatCapitale)}>{remplir(t.retour_etat, { n: nombre(etatCapitale) })}</span>
                </Lien>
                <div class="titre">
                  <Icone trace={ouvert.icone.trace} couleur={ouvert.icone.couleur} taille={34} />
                  <h2>{noms[ouvert.id]}</h2>
                </div>
                {#if role}<p class="role">{role}</p>{/if}
                {#if tete.sous}<p class="sous">{tete.sous}</p>{/if}
              </div>
              {#if tete.chiffres.length}
                <div class="chiffres">
                  {#each tete.chiffres as c (c.lib)}
                    <div class="chiffre">
                      <span class="lib">{c.lib}</span>
                      <span class="val">{c.val}{#if c.unite}<small>&nbsp;{c.unite}</small>{/if}</span>
                      {#if c.pied}<span class="pied">{c.pied}</span>{/if}
                    </div>
                  {/each}
                </div>
              {/if}
            </div>
            <div class="onglets-page sous" role="tablist">
              {#each onglets as o (o.id)}
                <button role="tab" aria-selected={onglet === o.id} class:choisi={onglet === o.id} onclick={() => (onglet = o.id)}>{o.nom}</button>
              {/each}
            </div>
          </header>

          <section class="partie">
            {#if erreur}
              <p class="note">{t.erreur}</p>
            {:else if p === null}
              <p class="note" role="status">{t.charge}</p>
            {:else}
              {@const prod = p}
              {#if tete.etat && onglet !== 'registre'}
                <div class="etat-ligne {tete.ton}" role="status"><span class="pt"></span><b>{tete.etat}</b></div>
              {/if}

              {#if atelier}
                <div class="grille">
                  <section class="cadre">
                    <h3 class="lab">{t.onglet_fonctionnement}</h3>
                    <dl class="liste">
                      <div><dt>{t.niveau}</dt><dd>{atelier.niveau}{#if atelier.niveau_voulu > atelier.niveau} · {remplir(t.niveau_voulu, { n: atelier.niveau_voulu })}{/if}</dd></div>
                      <div><dt>{t.lignes}</dt><dd>{atelier.lignes}</dd></div>
                      <div><dt>{t.peut}</dt><dd>{nombre(atelier.capacite_h)} {unites[atelier.unite] ?? ''}</dd></div>
                      <div><dt>{t.faut}</dt><dd>{nombre(atelier.besoin_h)} {unites[atelier.unite] ?? ''}</dd></div>
                      <div><dt>{t.allure}</dt><dd>{pct(atelier.allure)} %</dd></div>
                      <div><dt>{t.productivite}</dt><dd>{pct(atelier.productivite)} %</dd></div>
                      {#if atelier.id === 'foreuse'}<div><dt>{tu.chaine_brut}</dt><dd>{remplir(tu.chaine_brut_val, { r: poids(prod.capitale.besoins.roche_kg_h), p: poids(prod.capitale.besoins.petrole_kg_h), c: poids(prod.capitale.besoins.charbon_kg_h) })}</dd></div>{/if}
                      {#if atelier.id === 'faconneuse'}<div><dt></dt><dd>{remplir(t.faconneuse_lignes, { p: nombre(prod.capitale.lignes_plaques, 1), v: nombre(prod.capitale.lignes_vis, 1) })}</dd></div>{/if}
                    </dl>
                    {#if prod.capitale.prochain === atelier.id}
                      <p class="discret">{remplir(tu.prochain_val, { atelier: noms[atelier.id], temps: duree(Math.max(0, prod.capitale.prochain_le - vue.maintenant)) })}</p>
                    {/if}
                  </section>
                  <section class="cadre">
                    <h3 class="lab">{t.servie_par}</h3>
                    {#if infrasAtelier.length === 0}
                      <p class="discret">{t.aucune_infra}</p>
                    {:else}
                      <ul class="rangs">
                        {#each infrasAtelier as f (f.id)}
                          <li class:rouge={f.perte_pct > 0.05}>
                            <span>{f.perte_pct > 0.05 ? remplir(t.servie_val, { nom: nomInfra(f), etat: nombre(f.etat_pct), perte: nombre(f.perte_pct) }) : remplir(t.servie_intacte, { nom: nomInfra(f) })}</span>
                            <Lien vers={cheminInfrastructure(f.id)} classe="btn sm">{t.bouton_fiche}</Lien>
                          </li>
                        {/each}
                      </ul>
                    {/if}
                  </section>
                </div>
              {:else if ouvert.id === 'entrepot' && onglet === 'stock'}
                <section class="cadre">
                  {#if lignesStock.length === 0}
                    <p class="discret">{t.stock_vide}</p>
                  {:else}
                    <div class="stock" role="table">
                      <div class="srang tete-t" role="row">
                        <span role="columnheader">{t.stock_cols.produit}</span>
                        <span role="columnheader">{t.stock_cols.stock}</span>
                        <span role="columnheader">{remplir(t.stock_cols.vise, { h: nombre(prod.capitale.reserve_h) })}</span>
                        <span role="columnheader">{t.stock_cols.reserve}</span>
                        <span role="columnheader">{t.stock_cols.route}</span>
                      </div>
                      {#each lignesStock as l (l.objet)}
                        {@const ton = l.vise <= 0 ? '#8fb0d3' : l.part < 0.25 ? '#ff5f5f' : l.part < 0.6 ? '#ffb547' : '#43d1ff'}
                        <div class="srang" role="row">
                          <span role="cell">{nomObjet(l.objet)}</span>
                          <b class="mono" role="cell">{quantiteCourte(l.objet, l.stock)}</b>
                          <span class="mono discret" role="cell">{l.vise > 0 ? quantiteCourte(l.objet, l.vise) : '—'}</span>
                          <span class="jauge" role="cell">
                            {#if l.vise > 0}
                              <span class="fil"><span style:width="{l.part * 100}%" style:background={ton}></span></span>
                              <span class="mono" style:color={ton}>{pct(l.part)} %</span>
                            {/if}
                          </span>
                          <span class="mono discret" role="cell">{l.route > 0 ? quantiteCourte(l.objet, l.route) : '—'}</span>
                        </div>
                      {/each}
                    </div>
                  {/if}
                </section>
              {:else if ouvert.id === 'entrepot' && onglet === 'besoins'}
                <section class="cadre">
                  {#if besoinsJour.length === 0}
                    <p class="discret">{t.besoins_vide}</p>
                  {:else}
                    <ul class="rangs">
                      {#each besoinsJour as b (b.id)}
                        {@const manque = b.quantite - enStock(vue.etat.entrepot, b.objet)}
                        <li class="besoin"><span>{nomObjet(b.objet)}</span><span class="mono">{remplir(t.besoin_ligne, { q: quantiteCourte(b.objet, b.quantite), prix: nombre(b.prix_tx), prime: nombre(b.prime_tx) })}</span>
                          {#if (vue.etat.commandes_livrees?.[b.id] ?? 0) > 1e-6}
                            <b class="fait">{tco.besoin_remporte}</b>
                          {:else if manque > 1e-6}
                            <span class="manque">{remplir(tco.manque_q, { q: quantiteCourte(b.objet, ficheObjet(b.objet)?.vrac ? manque : Math.ceil(manque)) })}</span>
                          {:else}
                            <button class="btn sm" disabled={jeu.occupe} onclick={() => void agir({ type: 'livrer_besoin', objet: b.objet }, tco.besoin_livre)}>
                              {remplir(tco.besoin_livrer, { tx: nombre(Math.floor(b.quantite * (b.prix_tx + b.prime_tx) + 1e-9)) })}
                            </button>
                          {/if}
                        </li>
                      {/each}
                    </ul>
                  {/if}
                  {#if besoinsJour.length > 0}<p class="discret">{t.besoins_aide} <Lien vers="/capitale/commandes">{textes.jeu.capitale.preums.commande}</Lien></p>{/if}
                </section>
              {:else if ouvert.id === 'entrepot' && onglet === 'registre'}
                <section class="cadre"><RegistreEtat planete={jeu.planete} lieu="capitale" /></section>
              {:else if ouvert.id === 'centrale'}
                <section class="cadre">
                  <h3 class="lab">{t.centrale_titre}</h3>
                  <ul class="rangs">
                    {#each prod.usines.filter((u) => u.produit === 'electricite') as u (u.id)}
                      <li><span>{(tu.fiches as Record<string, { nom: string }>)[u.id]?.nom ?? u.id}</span><span class="mono">{tu.capacite} {nombre(u.capacite_h)} {(tu.unites as Record<string, string>)[u.produit] ?? ''}</span></li>
                    {/each}
                  </ul>
                </section>
              {:else if (ouvert.id === 'eaux' || ouvert.id === 'usine_gaz') && usine(ouvert.id)}
                {@const u = usine(ouvert.id)!}
                {@const unite = (tu.unites as Record<string, string>)[u.produit] ?? ''}
                <section class="cadre">
                  <dl class="liste">
                    <div><dt>{tu.capacite}</dt><dd>{nombre(u.capacite_h)} {unite}</dd></div>
                    <div><dt>{t.demande}</dt><dd>{nombre(u.demande_h)} {unite}</dd></div>
                    <div><dt>{t.mesures.servis}</dt><dd>{pct(servis(ouvert.id))} %</dd></div>
                  </dl>
                </section>
              {:else if ouvert.id === 'caserne'}
                <div class="grille">
                  <section class="cadre">
                    <h3 class="lab">{t.caserne_prend}</h3>
                    <ul class="rangs">
                      {#each ['habitant', 'munitions_normale', 'plaque', 'escouade'] as o (o)}
                        {@const v = prod.reserves[o] ?? 0}
                        <li><span>{nomObjet(o)}</span><span class="mono">{quantiteCourte(o, prod.stock[o] ?? 0)}{#if v > 0} / {quantiteCourte(o, v)}{/if}</span></li>
                      {/each}
                      <!-- D1159, D1402 : ses habitants naissent dans les Résidences de la carte. -->
                      <li><span>{tu.residence}</span><span class="mono">{remplir(tu.residence_val, { n: nombre(prod.capitale.population.residence), max: nombre(prod.capitale.population.habitants_max) })}</span></li>
                      <li><span>{tu.naissances}</span><span class="mono">{remplir(tu.naissances_val, { q: nombre(prod.capitale.population.naissances_h, 1), p: nombre(prod.capitale.population.productivite * 100) })}</span></li>
                    </ul>
                  </section>
                  <section class="cadre">
                    <h3 class="lab">{t.caserne_envois}</h3>
                    {#if escouadesEnRoute.length === 0}
                      <p class="discret">{t.caserne_aucun_envoi}</p>
                    {:else}
                      <ul class="rangs">
                        {#each escouadesEnRoute as e, i (i)}
                          <li><span>{versEnvoi(e)}</span><span class="mono">{remplir(t.envoi_val, { q: nombre(e.contenu.escouade ?? 0), lieu: lieuEnvoi(e.lieu) })}</span></li>
                        {/each}
                      </ul>
                    {/if}
                  </section>
                </div>
              {:else if ouvert.id === 'chantier'}
                <section class="cadre">
                  <h3 class="lab">{t.chantiers_titre}</h3>
                  {#snippet structures(liste: ChantierEtat[])}
                    <ul class="rangs">
                      {#each liste as c (c.id)}
                        <li class:rouge={c.etat_pct < 99.5}><span>{nomChantier(c.id)}</span><span class="mono">{remplir(t.chantier_ligne, { robots: c.robots, etat: nombre(c.etat_pct) })}</span></li>
                      {/each}
                    </ul>
                  {/snippet}
                  {#if abimes.length > 0}{@render structures(abimes)}{:else if chantiers.length > 0}<p class="discret">{t.aucun_abime}</p>{/if}
                  {#if intacts.length > 0}
                    <button class="plier" aria-expanded={intactsVus} onclick={() => (intactsVus = !intactsVus)}>
                      {remplir(t.intactes, { n: intacts.length })}
                      <Icone trace={intactsVus ? SIGNES.haut : SIGNES.bas} taille={14} />
                    </button>
                    {#if intactsVus}{@render structures(intacts)}{/if}
                  {/if}
                  <!-- D1170 : les Réparateurs du colon, au Chantier de la Capitale. -->
                  <ReparerAvecFlotte {vue} cible="capitale" point={jeu.catalogue!.carte.capitale as [number, number]} abimee={(sonChantier?.etat_pct ?? 100) < 99.95} />
                </section>
                <!-- D1168 : ce que son Constructeur fait pour les Chantiers de l'État. -->
                <section class="cadre">
                  <h3 class="lab">{tu.constructeur}</h3>
                  <ul class="rangs">
                    <li><span>{nomObjet('robot_ouvrier')}</span><span class="mono">{remplir(tu.constructeur_val, { q: nombre(rc.robots_h, 2), p: nombre(rc.robot_plaques), v: nombre(rc.robot_vis), r: nombre(rc.reserve) })}</span></li>
                    <li><span>{nomObjet('reparateur')}</span><span class="mono">{remplir(tu.constructeur_val, { q: nombre(rrep.vaisseaux_h, 2), p: nombre(rrep.vaisseau_plaques), v: nombre(rrep.vaisseau_vis), r: nombre(rrep.reserve) })}</span></li>
                  </ul>
                </section>
                <!-- D1169 : ses flottes de Réparateurs en mission. -->
                <section class="cadre">
                  <h3 class="lab">{textes.jeu.chantier_etat.flottes_titre}</h3>
                  {#if chantiers.every((c) => c.reparateurs.length === 0)}
                    <p class="discret">{textes.jeu.chantier_etat.flottes_vide}</p>
                  {:else}
                    <ul class="rangs">
                      {#each chantiers.filter((c) => c.reparateurs.length > 0) as c (c.id)}
                        {#each textesFlottes(c, vue.maintenant) as ligne, i (i)}
                          <li><span>{nomChantier(c.id)}</span><span class="mono">{ligne}</span></li>
                        {/each}
                      {/each}
                    </ul>
                  {/if}
                  <p class="discret">{remplir(textes.jeu.chantier_etat.flottes_aide, { seuil: nombre(rrep.seuil_pct), n: rrep.par_flotte, r: rrep.robots_par_vaisseau, c: nombre(rrep.carburant_kg_h) })}</p>
                </section>
              {:else if ouvert.id === 'perimetre'}
                <section class="cadre">
                  <h3 class="lab">{t.perimetre_titre}</h3>
                  <ResumeStructure sorte="capitale" niveau={niveauCapitale} cible="capitale" />
                  <p class="discret">{remplir(t.perimetre_remparts_val, { n: niveauEtat(REMPART), max: niveauMaxEtat(REMPART), v: nombre(reparationVilles(), 1) })} · <Lien vers="/capitale/chantiers">{t.chantiers_lien}</Lien></p>
                </section>
              {/if}
              {#if onglet !== 'registre'}<p class="discret lecture">{t.lecture}</p>{/if}
            {/if}
          </section>
        </div>
      {/if}
    </div>
  </div>
</section>

<style>
  /* Le décor et la barre : ceux de la colonie (Composant.svelte). */
  .detail {
    position: relative;
    isolation: isolate;
    min-height: 100%;
    display: flex;
    flex-direction: column;
  }
  .decor,
  .voile {
    position: absolute;
    inset: 0;
    z-index: -1;
    width: 100%;
    height: 100%;
    pointer-events: none;
  }
  .decor {
    object-fit: cover;
    object-position: center top;
    opacity: 0.32;
    filter: saturate(0.7);
  }
  .voile {
    background: linear-gradient(180deg, rgba(2, 6, 14, 0.5), rgba(2, 6, 14, 0.92) 380px);
  }
  .defile {
    flex: 1;
    display: flex;
    flex-direction: column;
  }
  /* D1409 : sur PC, main ne défile pas (la barre des bâtiments reste en haut) : c'est cette zone, comme la colonie.
     Et le visiophone replié ne couvre ni la fin de la barre ni les chiffres de l'en-tête. */
  :global(main.rue) > .detail {
    flex: 1;
    min-height: 0;
  }
  :global(main.rue) > .detail .defile {
    min-height: 0;
    overflow-x: hidden;
    overflow-y: auto;
    overscroll-behavior: contain;
  }
  :global(main.rue) > .detail .defile > * {
    flex-shrink: 0;
  }
  :global(main.rue) > .detail .barre-noms,
  :global(main.rue) > .detail .haut {
    padding-right: var(--place-visio, 0px);
  }
  .place-visio {
    display: none;
    float: right;
    width: calc(var(--place-visio, 286px) - 8px);
    height: calc(var(--haut-visio, 0px) - 22px);
  }
  :global(.corps:has(> .droite.dessus)) .place-visio {
    display: block;
  }
  .barre-cadre {
    position: sticky;
    top: 0;
    z-index: 5;
    background: rgba(2, 6, 14, 0.85);
  }
  .barre-noms {
    display: flex;
    flex-wrap: nowrap;
    align-items: flex-start;
    padding: 8px 6px 6px 64px;
    border-bottom: 1px solid rgba(120, 190, 255, 0.12);
  }
  .fam-noms {
    flex: var(--n) 1 0;
    min-width: 0;
    max-width: calc(var(--n) * 116px + 12px);
    display: flex;
    gap: 2px;
    padding: 0 clamp(3px, 0.3vw, 6px);
  }
  .fam-noms + .fam-noms {
    border-left: 1px solid rgba(120, 190, 255, 0.16);
  }
  .fam-noms :global(.nom) {
    flex: 1 1 0;
    min-width: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    padding: 0 clamp(1px, 0.2vw, 4px) 3px;
    border-bottom: 2px solid transparent;
    color: #9fc0e3;
    text-decoration: none;
  }
  .fam-noms :global(.nom:hover),
  .fam-noms :global(.nom:focus-visible) {
    color: #f4f8ff;
  }
  .fam-noms :global(.nom.ici) {
    color: #fff;
    border-bottom-color: #e8f3ff;
  }
  .symbole {
    display: grid;
    place-items: center;
    height: 22px;
  }
  .nom-texte {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font: 600 11px/1.2 var(--corps);
    letter-spacing: 0.02em;
  }
  .contenu {
    padding: 22px 22px 28px 64px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  /* Le résumé : celui de la colonie (Resume.svelte). */
  .tete-base .sur {
    margin: 0;
    font: 600 11px var(--corps);
    letter-spacing: 3px;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  .tete-base h2 {
    margin: 4px 0 2px;
    font: 700 26px/1.1 var(--titre);
    letter-spacing: 3px;
    text-transform: uppercase;
    color: #fff;
  }
  .etat-base {
    margin: 0;
    font-size: 13px;
    color: #8fb0d3;
  }
  .onglets-page.sous {
    margin-top: 14px;
  }
  .resume {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .rangee,
  .grille {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(280px, 1fr));
    gap: 14px;
    align-items: stretch;
  }
  .cadre {
    padding: 14px 16px;
    background: rgba(4, 10, 22, 0.55);
    border: 1px solid rgba(120, 190, 255, 0.14);
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .etat {
    flex-direction: row;
    align-items: center;
    flex-wrap: wrap;
    gap: 16px 28px;
  }
  .anneau {
    position: relative;
    width: 120px;
    height: 120px;
    flex: none;
  }
  .anneau p {
    position: absolute;
    inset: 0;
    margin: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 2px;
  }
  .pct {
    font: 30px/1 var(--mono);
    color: #e8f3ff;
  }
  .pct small {
    font-size: 14px;
    color: #8fb0d3;
  }
  .lab {
    margin: 0;
    font: 700 11px/1.2 var(--corps);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: #a9bcd3;
  }
  .mesures {
    flex: 1 1 200px;
    display: flex;
    flex-direction: column;
    gap: 9px;
    max-width: 560px;
  }
  .mesure {
    margin: 0;
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .mesure .lab {
    width: 96px;
    flex: none;
  }
  .fil {
    flex: 1;
    display: block;
    height: 7px;
    background: rgba(120, 190, 255, 0.12);
  }
  .fil span {
    display: block;
    height: 100%;
  }
  .mono {
    font-family: var(--mono);
  }
  .mesure .mono {
    width: 48px;
    font-size: 13px;
    color: #e8f3ff;
    text-align: right;
  }
  .cles {
    margin: 0;
    list-style: none;
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    align-content: start;
    gap: 16px 12px;
  }
  .cles li {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .valeur {
    font: 20px/1.2 var(--mono);
    color: #e8f3ff;
    overflow-wrap: anywhere;
  }
  .valeur small {
    margin-left: 5px;
    font-size: 12px;
    color: #8fb0d3;
  }
  .taches,
  .rangs {
    margin: 0;
    padding: 0;
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .taches li {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 44px;
    padding: 7px 10px 7px 12px;
    background: rgba(0, 0, 0, 0.25);
    border-left: 2px solid #ffb547;
    font-size: 13px;
    color: #e8f3ff;
  }
  .taches li span,
  .rangs li span:first-child {
    flex: 1;
    min-width: 0;
  }
  .taches li.grave {
    border-left-color: #ff6b6b;
  }
  .taches li.calme {
    border-left-color: #5fe0a0;
    color: #c9dbef;
  }
  .rangs li {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 6px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.08);
    font-size: 14px;
    color: #e8f3ff;
  }
  .rangs li.rouge {
    color: #ffb0b0;
  }
  .discret {
    margin: 0;
    font-size: 13px;
    color: #8fb0d3;
  }
  .note {
    margin: 0;
    font-size: 14px;
    color: #8fb0d3;
  }

  /* La page d'un bâtiment : l'en-tête des pages de la colonie (Batiment.svelte). */
  .batiment {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .tete .haut {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    flex-wrap: wrap;
    gap: 16px;
  }
  .identite {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
    max-width: 760px;
  }
  .identite :global(.retour) {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font: 700 11px var(--corps);
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: #a9bcd3;
    text-decoration: none;
  }
  .titre {
    display: flex;
    align-items: center;
    gap: 14px;
  }
  .titre h2 {
    margin: 0;
    font: 700 48px/1 var(--titre);
    letter-spacing: 3px;
    text-transform: uppercase;
    color: #fff;
  }
  .role {
    margin: 0;
    font-size: 17px;
    color: #e8f3ff;
  }
  .sous {
    margin: 0;
    font-size: 14px;
    color: #c9dbef;
  }
  .chiffres {
    display: flex;
    padding: 12px 18px;
    background: rgba(4, 10, 22, 0.72);
    border: 1px solid rgba(120, 190, 255, 0.2);
  }
  .chiffre {
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding: 0 18px;
  }
  .chiffre + .chiffre {
    border-left: 1px solid rgba(120, 190, 255, 0.16);
  }
  .chiffre .lib {
    font: 700 11px var(--corps);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: #a9bcd3;
  }
  .chiffre .val {
    font: 28px/1.1 var(--mono);
    color: #fff;
  }
  .chiffre .val small {
    font-size: 13px;
    color: #8fb0d3;
  }
  .chiffre .pied {
    font-size: 13px;
    color: #c9dbef;
  }
  .partie {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .etat-ligne {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 12px 16px;
    border: 1px solid rgba(95, 224, 160, 0.35);
    background: rgba(95, 224, 160, 0.08);
    color: #5fe0a0;
    font-size: 15px;
  }
  .etat-ligne.orange {
    border-color: rgba(255, 181, 71, 0.4);
    background: rgba(255, 181, 71, 0.08);
    color: #ffd08a;
  }
  .etat-ligne.rouge {
    border-color: rgba(255, 95, 95, 0.45);
    background: rgba(255, 95, 95, 0.08);
    color: #ffb0b0;
  }
  .etat-ligne .pt {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: currentColor;
    flex: none;
  }
  .liste {
    margin: 0;
    display: flex;
    flex-direction: column;
  }
  .liste div {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    padding: 6px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.08);
    font-size: 14px;
  }
  .liste dt {
    color: #c9dbef;
  }
  .liste dd {
    margin: 0;
    font-family: var(--mono);
    color: #e8f3ff;
    text-align: right;
  }
  .stock {
    display: flex;
    flex-direction: column;
    overflow-x: auto;
  }
  .srang {
    display: grid;
    grid-template-columns: minmax(150px, 1.2fr) 110px 110px minmax(160px, 2fr) 110px;
    gap: 12px;
    align-items: center;
    padding: 6px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.08);
    font-size: 14px;
    color: #e8f3ff;
  }
  .srang.tete-t {
    border-top: none;
    font: 700 11px var(--corps);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: #a9bcd3;
  }
  .srang b {
    font-weight: 400;
  }
  .jauge {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .jauge .mono {
    width: 40px;
    font-size: 12px;
  }
  .lecture {
    margin-top: 2px;
  }
  .rangs li.besoin {
    flex-wrap: wrap;
  }
  .manque {
    color: #ffb27a;
    font-size: 13px;
  }
  .fait {
    color: #7be08a;
    font-weight: 400;
  }
  .plier {
    display: inline-flex;
    align-self: flex-start;
    align-items: center;
    gap: 10px;
    padding: 9px 14px;
    background: none;
    border: 1px solid rgba(120, 190, 255, 0.3);
    color: #c9dbef;
    font: 600 13px/1.2 var(--corps);
    cursor: pointer;
  }
  .plier:hover {
    border-color: #43d1ff;
  }
  .lignes-bat {
    display: flex;
    flex-direction: column;
    gap: 18px;
    margin-top: 18px;
  }
  @media (max-width: 900px) {
    /* D1432 (M12, M14) : des noms lisibles dans une barre qui défile, et des marges égales. */
    .place-visio {
      display: none;
    }
    .contenu {
      padding: 14px 12px 24px;
    }
    .barre-noms {
      padding: 6px;
      overflow-x: auto;
      scrollbar-width: none;
    }
    .fam-noms {
      flex: none;
      max-width: none;
    }
    .fam-noms :global(.nom) {
      flex: none;
      min-width: 64px;
      min-height: 44px;
      padding: 0 6px 3px;
    }
    .nom-texte,
    .lab,
    .chiffre .lib {
      font-size: 12px;
    }
    .identite :global(.retour) {
      min-height: 44px;
    }
    .titre h2 {
      font-size: 32px;
    }
    .chiffres {
      width: 100%;
      padding: 10px 0;
      box-sizing: border-box;
    }
    .chiffre {
      flex: 1;
      padding: 0 12px;
    }
    .contenu :global(.btn.sm),
    .tete-base .sur {
      font-size: 12px;
    }
    .plier {
      min-height: 44px;
      align-self: stretch;
      justify-content: space-between;
    }
    .rangee,
    .grille {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
