<script lang="ts">
  // Le wiki technique (D549) : tout ce qui est dans le jeu, lu dans ses données (le catalogue du
  // moteur, les textes). Rien n'est recopié à la main : chaque version du jeu met la page à jour.
  // D840 : rangé comme Preda décrit le jeu (Bâtiments-Colonie, Bâtiments-Véhicule, composants et leurs objets) ;
  // ce que le jeu ne fait pas encore est dit « pas encore dans le jeu ».
  // Réservé à l'administration : hors production seulement, en attendant les rôles.
  // Chaque ligne porte son illustration quand le jeu en a une (les mêmes images que dans la base).
  import { jeu, nomObjet } from '../../lib/base.svelte';
  import { aide, voies } from '../../lib/carnet.svelte';
  import { session } from '../../lib/etat.svelte';
  import { duree, dureeJeuReel, nombre, pourcent, taux } from '../../lib/format';
  import { nomAtelier, nomSorteInfra } from '../../lib/infrastructures';
  import { BANNIERES, IMAGES, PHOTOS_ESSAIM, photoObjet } from '../../lib/images';
  import { fondDe } from '../../lib/images-carte';
  import { nomGenre } from '../../lib/combat.svelte';
  import { ouSUtilise } from '../../lib/usages';
  import { teinteCategorie } from '../../lib/couleurs-categories';
  import type { IdBatiment } from '../../types/IdBatiment';
  import textes from '../../textes/fr.json';
  /** D990 : le nom d'un haut fait. */
  const nomHautFait = (id: string) => (textes.jeu.dossier.hauts_faits as Record<string, { nom: string }>)[id]?.nom ?? id;
  import type { Roche } from '../../types/Roche';
  import imagePompe from '../../images/cen_pompe.webp';
  import sceneConstructeur from '../../images/scenes/scene-sc.webp';
  import imageGaz from '../../images/obj_gaz.jpg';
  import imageMunitions from '../../images/obj_munitions.jpg';

  const t = textes.jeu.wiki;
  const c = jeu.catalogue!;
  /** D854 : l'attente après l'amélioration vers le niveau n (secondes réelles), sans multiplicateur ni Chantier. */
  function attente(n: number): number {
    const r = c.batiments.regles;
    const table = r.recharges_s;
    return n <= table.length ? table[n - 1] : table[table.length - 1] + (n - table.length) * r.recharge_au_dela_s;
  }
  // D855 : préinstallé, ou kit de la Capitale (et sa ligue).
  function miseEnPlace(b: (typeof c.batiments.batiment)[number]): string {
    if (b.hors_places) return 'Hors places';
    if (!b.objet) return 'Préinstallé';
    const a = c.metropole.article.find((x) => x.objet === b.objet);
    return `Kit · ${nombre(a?.achat ?? 0)} TX${a?.ligue ? ` · ligue ${a.ligue}` : ''}`;
  }
  // D1112 : le modèle commun des structures (son tableau).
  const nomsStructures: Record<string, string> = {
    capitale: 'Capitale',
    metropole: 'Métropole',
    bastion: 'Bastion',
    couvee: 'Couvée',
    superviseur: 'Superviseur',
    colonie: 'Colonie',
    marche_noir: 'Camp du marché noir',
  };
  const sourcesTourelles: Record<string, string> = {
    colonie: 'celles de son Périmètre',
    bastion: 'sa garnison',
    couvee: 'sa Frontière (aiguillons, sporuleurs)',
  };
  /** La part des dégâts qu'arrêtent tant de points de défense (en %), comme pour un véhicule. */
  function arretStructure(points: number): number {
    const r = c.flottes.combat;
    const b = points * r.blindage_point_chassis;
    return Math.min(r.blindage_max, b / (b + r.blindage_moitie)) * 100;
  }
  const NIVEAUX = Array.from({ length: c.batiments.regles.niveau_max }, (_, i) => i + 1);
  const noms: Record<string, { nom: string; role?: string; ordre?: string }> = textes.jeu.batiments;
  const categories: Record<string, string> = textes.jeu.categories;
  const descriptionsObjets: Record<string, string> = textes.jeu.descriptions_objets;
  const compagnies: Record<string, { nom: string }> = textes.jeu.compagnies;
  const refus: Record<string, string> = textes.jeu.refus;
  const planetesNoms: Record<string, string> = textes.jeu.planetes;
  const classes: Record<string, string> = textes.jeu.classes_vaisseaux;
  const variantes: Record<string, { terre?: string; air?: string }> = textes.jeu.variantes_vaisseaux;
  /** Ce que chaque Bâtiment-Colonie accueille (Preda, 08/12). */
  const accueille: Record<string, string> = textes.jeu.wiki.accueille;
  const effets: Record<string, string> = { ...textes.jeu.outils, ...textes.jeu.wiki.effets_modules };
  // D841 : les armes et les armures.
  const armes = textes.jeu.armes;
  const attaques: Record<string, string> = armes.attaques;
  const armures: Record<string, string> = armes.armures;
  const contre: Record<string, string> = armes.contre;
  const familles: Record<string, string> = armes.familles;
  const tr = c.flottes.tourelles;
  const ATTAQUES = ['normale', 'percante', 'siege', 'magique', 'chaos', 'sorts', 'heros'] as const;
  const ARMURES = ['legere', 'moyenne', 'lourde', 'fortifiee', 'heros', 'sans_armure'] as const;
  const part = (a: (typeof ATTAQUES)[number], b: (typeof ARMURES)[number]) => c.flottes.combat.degats[a]?.[b] ?? 1;
  const estTourelle = (objet: string) => objet.startsWith('tourelle_');
  const classesEssaim: Record<string, string> = armes.classes_essaim;
  const portees: Record<string, string> = armes.portees;
  /** D842 : au corps à corps, seulement ce qui est à sa hauteur ; à distance, le sol et les airs. */
  const viseEssaim = (vole: boolean, portee: string) => (portee === 'distance' ? `${contre.sol}, ${contre.air}` : vole ? contre.air : contre.sol);
  /** Qui porte quelle armure, quelle attaque, et ce qu'il vise. */
  const unites = [
    ...c.flottes.vaisseau.map((v) => ({ nom: `Véhicule : ${nomObjet(v.id)}`, armure: v.armure, attaque: 'ses tourelles', vise: 'selon ses tourelles' })),
    { nom: 'La base, les tourelles du Périmètre', armure: c.flottes.combat.armure_batiments, attaque: 'ses tourelles', vise: 'selon ses tourelles' },
    {
      nom: 'Garde d’Open Security',
      armure: c.securite.garde.armure,
      attaque: attaques[c.securite.garde.attaque],
      vise: c.securite.garde.contre.map((x) => contre[x]).join(', '),
    },
  ];

  const permis = $derived(session.infos !== null && session.infos?.environnement !== 'prod');
  let filtre = $state('');
  const cherche = $derived(filtre.trim().toLowerCase());
  /** Une ligne de tableau reste visible si elle contient le texte cherché. */
  const garde = (...morceaux: (string | number | undefined)[]) =>
    cherche === '' || morceaux.join(' ').toLowerCase().includes(cherche);
  /** D970 : les objets, groupés par catégorie (l'ordre des catégories du jeu), filtrés par la recherche. */
  const objetsParCategorie = $derived.by(() => {
    const groupes = new Map<string, typeof c.objets.objet>();
    for (const cle of Object.keys(categories)) groupes.set(cle, []);
    for (const o of c.objets.objet.filter((o) => garde(o.id, nomObjet(o.id), categories[o.categorie] ?? o.categorie))) {
      if (!groupes.has(o.categorie)) groupes.set(o.categorie, []);
      groupes.get(o.categorie)!.push(o);
    }
    return [...groupes].filter(([, liste]) => liste.length > 0);
  });

  // --- Prix ---------------------------------------------------------------------------------------
  function vente(objet: string, compagnie = 'sellr'): number | undefined {
    return c.metropole.article.find((a) => a.objet === objet && a.compagnie === compagnie)?.vente;
  }
  const prixTexte = (objet: string) =>
    c.metropole.article
      .filter((a) => a.objet === objet)
      .map((a) => `${compagnies[a.compagnie]?.nom ?? a.compagnie} ${a.vente !== undefined ? `rachète ${nombre(a.vente, 2)}` : `vend ${nombre(a.achat ?? 0, 2)}`}`)
      .join(' · ');

  // --- Roches (D549) ------------------------------------------------------------------------------
  const valeur = (r: Roche) => r.sortie.reduce((s, p) => s + p.part * (vente(p.objet) ?? 0), 0);
  const simples = c.roches.roche.filter((r) => r.sorte === 'mono');
  const totalSousSol = c.roches.roche.reduce((s, r) => s + r.sous_sol, 0);
  function rapport(r: Roche): number | null {
    if (r.sorte === 'mono') return null;
    const minerais = r.sortie.map((p) => p.objet).filter((o) => o !== 'scories');
    const pairs = simples.filter((m) => m.sortie.some((p) => minerais.includes(p.objet)));
    if (pairs.length === 0) return null;
    return valeur(r) / (pairs.reduce((s, m) => s + valeur(m), 0) / pairs.length);
  }

  // --- Exotique (D287) et commandes (D289) -------------------------------------------------------------
  const ex = c.metropole.exotique;
  /** Le prix d'ailleurs pour un stock donné : a × k / (k + S), jamais sous le plancher. */
  const prixAilleurs = (stock: number) => Math.max(ex.plancher_tx, (ex.ailleurs_tx * ex.stock_moitie_kg) / (ex.stock_moitie_kg + stock));
  const cmd = c.metropole.commandes;
  const tiki = c.tiki;
  const cadeauxTiki: Record<string, { nom: string }> = textes.jeu.tiki_bar.cadeaux;
  const nomVille = (id: string) => textes.jeu.villes[id as keyof typeof textes.jeu.villes]?.nom ?? id;

  const SECTIONS = [
    ['schema', 'Un même schéma par race'],
    ['batiments', 'Bâtiments-Colonie'],
    ['vehicules', 'Châssis-Véhicule-Terran'],
    ['units-terran', 'Châssis-Units-Terran'],
    ['units-zerg', 'Châssis-Units-Zerg'],
    ['composants', 'Bâtiments-Véhicule'],
    ['armes', 'Armes et armures'],
    ['objets', 'Objets'],
    ['roches', 'Roches brutes'],
    ['centrale', 'Centrale'],
    ['mine', 'Excavation'],
    ['raffinerie', 'Raffinerie et transformation'],
    ['planetes', 'Planètes et exotiques'],
    ['carte-sol', 'Carte au sol (marées, barrages)'],
    ['commandes', 'Commande du jour'],
    ['ville', 'Métropole et Capitale (V5)'],
    ['distribution', 'Superviseurs et Bastions'],
    ['front', 'Front de l’Essaim'],
    ['hordes', 'Hordes de l’Essaim'],
    ['essaims', 'Essaims et colonisation'],
    ['missions', 'Missions'],
    ['refus', 'Codes de refus'],
  ] as const;
</script>

<section class="wiki">
  <header class="entete">
    <p class="lab">{t.admin}</p>
    <h2>{t.titre}</h2>
    <p class="note">{t.sous_titre}</p>
  </header>

  {#if !permis}
    <p class="note">{t.admin}</p>
  {:else}
    <div class="outils">
      <nav aria-label={t.sommaire}>
        {#each SECTIONS as [id, titre] (id)}<a href="#wiki-{id}">{titre}</a>{/each}
      </nav>
      <input type="search" placeholder={t.chercher} aria-label={t.chercher} bind:value={filtre} />
    </div>

    {#snippet vignette(src: string | undefined)}
      <td class="vig">{#if src}<img {src} alt="" loading="lazy" />{/if}</td>
    {/snippet}

    <h3 id="wiki-schema">Un même schéma par race (D903)</h3>
    <p class="note">
      Il y a huit familles de bâtiments : <b>Bâtiments-Colonie</b> (la base d’un colon), <b>Bâtiments-Véhicule</b> (ce qui compose un véhicule
      posé sur son châssis : Navigation, Quai, Générateur, Propulseur…), <b>Bâtiments-Bastion</b>, <b>Bâtiments-Superviseur</b>,
      <b>Bâtiments-Métropole</b>, <b>Bâtiments-Capitale</b>, <b>Bâtiments-Couvée</b> et <b>Bâtiments-Marché noir</b>. Tous les bâtiments
      d’une même race suivent <b>le même schéma</b> : seul le nom change d’une famille à l’autre. L’Entrepôt d’une colonie, l’Entrepôt d’un
      bastion, la Soute d’un véhicule, la Réserve d’une Métropole et le Stockage de la Capitale sont le même bâtiment ; une tourelle va
      aussi bien dans le Périmètre d’une colonie, le Périmètre d’un bastion ou le Poste de combat d’un véhicule.
    </p>
    <p class="note">
      Les <b>objets</b> s’utilisent dans le bâtiment qui les accepte : sauf rare exception, un androïde ne s’active que dans un poste de
      commande (le Commandement d’une colonie ou d’un bastion, la Navigation d’un véhicule). Les <b>modules</b> sont des objets qui ajoutent
      une fonction à un bâtiment. Les autres races (l’Essaim, plus tard d’autres) peuvent fonctionner autrement : la couvée a son propre
      schéma (dernière colonne).
    </p>
    <p class="note">
      D973 (Preda, 14/12) : les châssis des colons s’appellent <b>Châssis-Véhicule-Terran</b> (ex-Châssis-Véhicule). D991 : ceux de
      l’Essaim, le <b>Châssis-Véhicule-Essaim</b>, sont ses unités (tableau « L’Essaim » plus bas) : une classe, sol ou air, une portée,
      une attaque et une armure, comme les châssis des colons ; son Superviseur est le <b>Ver de l’Essaim</b>. L’Essaim sera jouable par des humains,
      pour la guilde de l’animation (événements, rééquilibrage) : prévu, pas encore codé (D994).
    </p>
    <table>
      <thead>
        <tr><th>Rôle</th><th>Colonie</th><th>Véhicule</th><th>Bastion</th><th>Superviseur</th><th>Métropole</th><th>Capitale</th><th>Couvée (Essaim)</th></tr>
      </thead>
      <tbody>
        <tr><td>Commandement (CPU, opérateurs, androïdes)</td><td>Commandement</td><td>Navigation</td><td>Commandement</td><td>—</td><td>Commandement</td><td>Commandement</td><td>—</td></tr>
        <tr><td>Énergie</td><td>Centrale</td><td>Générateur</td><td>Générateur</td><td>—</td><td>—</td><td>Centrale (usine)</td><td>Extracteur (biomasse)</td></tr>
        <tr><td>Stockage</td><td>Entrepôt</td><td>Stockage</td><td>Entrepôt</td><td>Entrepôt (lots)</td><td>Entrepôt</td><td>Entrepôt</td><td>—</td></tr>
        <tr><td>Défense (tourelles)</td><td>Périmètre</td><td>Poste de combat</td><td>Périmètre</td><td>Périmètre (Radar)</td><td>Périmètre</td><td>Périmètre</td><td>Frontière (Aiguillons, Sporuleurs)</td></tr>
        <tr><td>Extraction (robots)</td><td>Excavation</td><td>—</td><td>—</td><td>—</td><td>—</td><td>—</td><td>Couveuse (reines)</td></tr>
        <tr><td>Fabrication</td><td>Raffinerie, Fonderie, Façonneuse, Fusionneur</td><td>—</td><td>—</td><td>—</td><td>—</td><td>Usines</td><td>Bassin génétique</td></tr>
        <tr><td>Véhicules, départ</td><td>Spatioport</td><td>Moteur ou Propulseur</td><td>—</td><td>Gare de transit (trains)</td><td>Quai des cargos</td><td>—</td><td>Essaimoir (hordes)</td></tr>
        <tr><td>Personnel</td><td>—</td><td>—</td><td>Caserne</td><td>—</td><td>Caserne</td><td>Caserne</td><td>—</td></tr>
        <tr><td>Détection</td><td>—</td><td>Radar</td><td>—</td><td>Périmètre (Radar)</td><td>Périmètre</td><td>Périmètre</td><td>—</td></tr>
        <tr><td>Réparation</td><td>—</td><td>—</td><td>Générateur</td><td>Chantier</td><td>Chantier</td><td>Chantier</td><td>—</td></tr>
        <tr><td>Commerce, chargement</td><td>Quai</td><td>Quai</td><td>—</td><td>—</td><td>Quai des cargos</td><td>Chambre de Commerce</td><td>—</td></tr>
      </tbody>
    </table>
    <p class="note">
      « — » : la famille n’a pas encore ce bâtiment dans le jeu. Les Bâtiments-Marché noir viendront avec le camp. Aujourd’hui, les
      Chantier ne font que réparer (pas encore de tourelles), et la Réserve et le Stockage n’existent pas encore.
    </p>
    <p class="note">
      <b>Génération II au plus</b> (D904) : pendant le développement, tout ce qui a des générations s’arrête à la Gen II (équipements de
      la Centrale, robots ROBX, baies, androïdes, tourelles, reines de couvée). Les Gen III à V d’avant sont devenues des Gen II, dans les
      bases, au Comptoir et au Centre de recyclage ; le Fusionneur ne fait plus que des Gen II (dix Gen I donnent une Gen II, D911). <b>Plus de pièces de Centrale d’origine</b> (D911) : la ligne de départ est Gen I, les pièces d’origine des bases existantes sont devenues des Gen I.
    </p>
    <p class="note">
      <b>Plans de Gen II</b> (D943) : chaque équipement qui a une Gen I et une Gen II a son plan, vendu en Métropole aux seuls Workers
      par la compagnie de sa Gen I ({c.production.assembleuse.plans.prix_pct} % du prix de la Gen I). Un plan est un consommable : à
      l’Assembleuse (ligue Worker, D1149), un plan, {c.production.assembleuse.plans.gen1} Gen I du même équipement,
      {c.production.assembleuse.plans.plaques} plaques et {c.production.assembleuse.plans.faisceaux} faisceau électrique donnent <b>une</b> Gen II.
      Le Fusionneur reste une autre voie (dix Gen I).
    </p>
    <p class="note">
      <b>Modules de ligne</b> (D943) : fabriqués par les Workers à la Façonneuse et revendus au Comptoir. Chacun occupe
      {c.production.modules_ligne.cpu} CPU. Le <b>module de vidage</b> se pose dans une ligne de l’Excavation : dès que son stockage
      atteint {c.production.modules_ligne.vidage_pct} %, il le vide dans l’Entrepôt (autant que l’Entrepôt en tient). Le
      <b>module de ravitaillement</b> se pose dans une ligne de la Centrale (encart « Ravitaillement » de l’étage des chaudières) :
      quand le combustible de la ligne (le premier de son ordre que l’Entrepôt a) passe sous son seuil (en % de la capacité de la
      Centrale, {c.production.modules_ligne.seuil_pct} % au départ), il remplit le stock de la Centrale depuis l’Entrepôt, jusqu’à
      pleine capacité ou d’une quantité fixe. Un module se pose, se règle et se range depuis sa fiche dans le visiophone. D1311 : on
      ne l’a pas au départ ; le module de ravitaillement se trouve dans les camps de bandits ou s’achète au marché noir. Le stock
      de la Centrale tient {nombre(c.centrale.stock_kg_par_niveau)} kg par niveau (une journée d’une ligne Gen. I à pleine charge).
    </p>
    <p class="note">
      <b>Caserne, Radar, Gare, Lance-missiles</b> (D1333, liste de Preda du 20/12) : quatre bâtiments de colonie en kit,
      vendus à la Métropole. La Caserne pour toutes les colonies : elle forme {nombre(c.batiments.regles.caserne_recrues_h * 24, 1)} recrues par jour (+ {nombre(c.batiments.regles.caserne_recrues_par_niveau * 100)} % par niveau), en garde {nombre(c.batiments.regles.caserne_recrues_max)} (+ {nombre(c.batiments.regles.caserne_recrues_max_par_niveau)} par niveau), et un Marine en prend {nombre(c.batiments.regles.caserne_recrues_par_unite)} (D1338), le Radar et la Gare
      aux seuls Logisticiens (la Gare : leur train et leurs commandes de fret, en cours ou à prendre, se gèrent depuis elle et seulement elle, D1403 ; le Quai garde les envois de chacun), le Lance-missiles aux seuls Raiders. Le Radar élargit le rayon de vue de la base (D1337). Le Lance-missiles (D1339) se charge de missiles d’assaut et de contre-mesures : il frappe une couvée à moins de {nombre(c.batiments.regles.lance_missiles_portee_u * c.flottes.regles.km_par_u)} km (+ {nombre(c.batiments.regles.lance_missiles_portee_par_niveau_u * c.flottes.regles.km_par_u)} km par niveau), sans pouvoir la raser seul ; contre une horde qui attaque la colonie, ses missiles partent d’eux-mêmes au début du combat.
    </p>
    <p class="note">
      <b>Bourse</b> (D983, ligue Trader) : un bâtiment en kit, vendu chez Agency aux seuls Traders. Chaque compagnie des
      Métropoles ({c.ligues.bourse.compagnie.length} cotées) a une action sur chaque planète. Son cours bouge chaque jour d’au plus
      {nombre(c.ligues.bourse.volatilite_pct)} % autour de sa tendance, et revient peu à peu vers son prix de référence ; d’heure en heure, il frémit d’au plus
      {nombre(c.ligues.bourse.horaire_pct, 1)} % (D996). L’<b>indice</b> d’une planète (le « S&amp;NP ») est la moyenne de ses actions, en base 1 000.
      Un achat se paie au cours plus les frais ({nombre(c.ligues.bourse.frais_pct)} %, moins
      {nombre(c.ligues.bourse.frais_par_niveau, 2)} par niveau de la Bourse, jamais sous {nombre(c.ligues.bourse.frais_min_pct, 1)} %) ;
      une vente rapporte le cours moins les frais. La page de la Bourse a six onglets (D996) : <b>Marché</b> (les indices, la
      courbe de l’indice, les compagnies), <b>Compagnie</b> (sa courbe sur 24 h, 7 ou 30 jours, ce qu’on en a, l’ordre),
      <b>Portefeuille</b> (toutes ses actions, payé, valeur, gain), <b>Historique</b> (les {c.ligues.bourse.historique_max} derniers
      gestes : ordres, offres de prêt, remboursements reçus, changes à la Bourse), <b>Prêts</b> et <b>Change</b>.
    </p>
    <p class="note">
      <b>Monnaies</b> (D987) : chaque planète a ses <b>TX</b> ; ceux de sa planète sont les TX du colon. Un TX vaut
      chaque jour un peu plus ou un peu moins d’un <b>Px</b>, la monnaie fixe de référence (au plus
      {nombre(c.capitale.change.volatilite_pct)} % d’écart en un jour, ramené peu à peu vers 1 Px). Le <b>Bureau de change</b> de la
      Capitale change les TX d’une planète contre ceux d’une autre ou contre des Px, avec {nombre(c.capitale.change.frais_pct)} % de
      frais ; un Trader change à {nombre(c.capitale.change.frais_bourse_pct)} % dans sa Bourse. Les actions d’une autre planète se
      paient dans sa monnaie.
    </p>
    <p class="note">
      <b>Locations</b> (D986) : sur {c.metropole.locations.durees_j.join(', ')} jours. <b>Sellr</b> loue des ROBX
      ({c.metropole.locations.robot.map((x) => `Gen ${x.generation} : ${nombre(x.prix_jour_tx)} TX par jour`).join(', ')}), posés tout de suite sur la
      Foreuse s’il y a de la place ; ils ne se retirent pas et la quittent à la fin, au milieu de leur travail.
      <b>Open Security</b> loue des tourelles armées ({c.metropole.locations.tourelles_max} au plus, {nombre(c.metropole.locations.tourelle[0]?.prix_jour_tx ?? 0)} TX
      par jour) qui défendent la base avec les siennes, contre l’Essaim comme contre un raid, sans prendre de place au
      Périmètre. <b>Agency</b> loue une équipe d’ouvriers à la mission : sur un bâtiment qui attend après une
      amélioration, elle retire {nombre(c.metropole.locations.equipe_pct)} % de l’attente ({nombre(c.metropole.locations.equipe_tx)} TX plus
      {nombre(c.metropole.locations.equipe_par_niveau_tx)} par niveau) ; au Chantier, il fabrique
      {nombre(c.metropole.locations.equipe_chantier_pct)} % plus vite pendant {nombre(c.metropole.locations.equipe_chantier_h)} h. Le Centre de
      recyclage rachète l’occasion au quart de son prix neuf ({c.recyclage.rachat_pct} %).
    </p>
    <p class="note">
      <b>Prêts</b> (D985) : <b>Floresance</b>, à la Capitale, prête à tous les colons, un prêt à la fois, jusqu’à
      {nombre(c.capitale.prets.plafond_base_tx)} TX plus {nombre(c.capitale.prets.plafond_par_niveau_tx)} par niveau de la base ; D1191 : elle
      propose {c.capitale.prets.propositions_pct.map((p) => `${nombre(p)} %`).join(', ')} de ce plafond (selon la taille de la colonie), <b>sans échéance</b>, au
      taux du jour ({nombre(c.capitale.prets.taux_pct, 1)} % de référence, qui s’en écarte chaque jour d’au plus {nombre(c.capitale.prets.variation_pct)} %) ;
      aucun autre prêt pendant la prise en main. Pendant la prise en main, l’IA fait prendre le <b>crédit de développement</b> (D1362)
      ({nombre(c.capitale.prets.depart_tx)} TX à {nombre(c.capitale.prets.depart_taux_pct)} %, sans échéance, une seule
      fois ; il ne compte pas dans « un prêt à la fois ») : de quoi enchaîner les premières améliorations, une Fonderie, un second véhicule (D1419 : les abonnements de la Régie se prennent plus tard, une fois libre). {nombre(c.capitale.prets.part_ventes_pct)} % de chaque vente encaissée rembourse ({nombre(c.capitale.prets.depart_part_pct)} % pour le crédit de développement), le plus ancien prêt d’abord ; passé
      l’échéance d’un prêt de Trader, le reste dû prend {nombre(c.capitale.prets.penalite_pct)} % et toute vente y passe ; on peut aussi rembourser à la
      main. Un <b>Trader</b> qui a une Bourse prête aussi ses TX ({c.capitale.prets.trader_offres_max} offres au plus, jusqu’à
      {nombre(c.capitale.prets.trader_montant_max_tx)} TX, de {nombre(c.capitale.prets.trader_taux_min_pct)} à
      {nombre(c.capitale.prets.trader_taux_max_pct)} %, {c.capitale.prets.trader_jours_max} jours au plus) : ses offres paraissent chez
      Floresance, le montant quitte sa base dès l’offre, et les remboursements lui sont versés au fil des ventes de
      l’emprunteur.
    </p>
    <p class="note">
      <b>Stations des ligues</b> (D981) : la <b>station radar</b> (Support) et la <b>station marchande</b> (Trader) s’achètent chez
      AstroCasse, aux seuls membres de la ligue. Une station prend une flotte à elle seule, avance très lentement
      ({nombre(c.flottes.vaisseau.find((v) => v.id === 'station_radar')?.vitesse_air_kmh ?? 0)} km/h) et ne saute jamais vers une
      autre planète. Elle ne sert que <b>déployée</b> (bouton de la page de la flotte) et se <b>replie</b> pour bouger. Déployée, la
      station radar voit loin ({nombre((c.flottes.vaisseau.find((v) => v.id === 'station_radar')?.detection_u ?? 0) / 10)} km) et
      répare les flottes du colon arrêtées à moins de {nombre(c.flottes.station.arrimage_u / 10, 1)} km (arrimées) :
      {nombre(c.flottes.station.reparation_pct_h)} points de dégâts par heure ; elle porte des tourelles. La station marchande déployée
      compte {c.flottes.station.quais_marchande} Quais de plus : ses cargos vont et viennent avec ceux de la base.
    </p>
    <p class="note">
      <b>Ligue Logistic</b> (D944) : la cinquième ligue. « Trader finance, Worker crée, Logistique amène, Support protège, Raider
      attaque. » Les Superviseurs sont des gares ; le Logistic y fait rouler un train (une locomotive et des wagons, fabriqués par
      les Workers au Chantier) plus vite que tout véhicule. Seuls ses membres voient le lien « Superviseurs » de la barre (l’état de
      chaque Superviseur et de sa gare).
    </p>
    <p class="note">
      <b>Bourse de fret et train</b> (D945, au Quai) : un colon dépose un envoi pour un autre colon de la planète. La marchandise
      quitte son Entrepôt pour sa gare (le Superviseur le plus proche de sa base), et il paie d’avance le prix qu’il offre. Un
      Logistic met en service une locomotive et 1 à {c.ligues.train.wagons_max} wagons ({nombre(c.ligues.train.wagon_kg)} kg chacun),
      prend l’envoi et touche le prix ; son train file de gare en gare à {c.ligues.train.vitesse_kmh} km/h, plus vite que tout
      véhicule, ses courses à la suite. Personne ne l’a pris dans le délai ({c.ligues.train.delais_h.join(', ')} h) : les
      Superviseurs finissent la course, {c.ligues.train.relais_facteur} fois plus lentement, et le prix va au Trésor public.
      Jamais jusqu’à la base : arrivé, l’envoi attend à la gare du destinataire, qui le fait chercher (un cargo, un Quai). Un
      Logistic envoie aussi ses propres marchandises avec son train, sans prix.
    </p>
    <p class="note">
      <b>Le train est un vaisseau</b> (D951) : il est fait d’un châssis train (au Chantier, avec son plan : le cadeau
      d’adhésion Logistic) et d’un moteur rail (fabriqué par les Workers), plus ses wagons ; une ancienne locomotive vaut
      encore les deux. En service, il prend le dernier emplacement de flotte du Spatioport. Il file à
      {c.ligues.train.vitesse_kmh} km/h à vide et perd jusqu’à {c.ligues.train.charge_pct} % de sa vitesse plein ; ses
      tourelles (jusqu’à {c.ligues.train.tourelles_max}, montées en gare) comptent dans la charge.
    </p>
    <p class="note">
      <b>Le pillage des trains</b> (D952) : un colon Major d’une autre planète voit, depuis sa carte, les trains chargés
      d’une course (leur ligne, leur poids, leurs tourelles, jamais leur contenu). Une flotte armée en escale part leur
      couper la route : elle doit atteindre un point de la ligne avant le train, qui est rapide. Les tourelles du train
      tirent avec les munitions à bord (jusqu’à {nombre(c.ligues.train.munitions_max_kg)} kg, réglées en gare) et gardent la
      motrice. Si elle tombe, la course est pillée à l’heure de la rencontre : l’expéditeur perd son colis sans
      remboursement, le Logistic n’est pas payé, et la flotte emporte ce qui tient dans sa soute. La planète du train
      (D957, D961 : au sonar des Superviseurs, ou si une de ses flottes les a vus) voit les pilleurs en route sur sa carte : une flotte armée peut leur couper la route avant le train ; un
      pilleur tombé ne pille pas, et le colis continue.
    </p>
    <p class="note">
      <b>Le modèle commun des structures</b> (D1112) : une colonie, une couvée, un bastion, un Superviseur, une Métropole, la
      Capitale et un camp du marché noir se battent comme un véhicule. Chacune est <b>Fortifiée</b>, a des
      <b>points de défense</b> (chacun vaut {nombre(c.flottes.combat.blindage_point_chassis)} de blindage, comme ceux d'un
      châssis), une <b>santé</b> (en véhicules de référence de {nombre(c.flottes.combat.pv_reference)} PV) et des
      <b>tourelles</b>, qui font sa puissance. Ses points et sa santé montent avec son <b>niveau</b> : la somme des niveaux
      de ses bâtiments (la colonie : ceux du colon ; la couvée : ses cinq bâtiments, qui grandissent à tour de rôle, D1152, et montent jusqu’au niveau {c.flottes.combat.niveau_batiment_max} comme ceux des Terrans, D1193 ; sa force au combat s’arrête au niveau 25 pour l’instant ; un bastion, un
      Superviseur avec son Radar, une Métropole et la Capitale : leurs bâtiments d'État dans leur région ou leur ville, au combat
      comme sur leur page, D1151). Toutes, terranes ou zergs, ont le même modèle : le type de défense Fortifiée, des points de
      défense et des PV, ceux de la structure entière (pas de chaque bâtiment, D1152). Sa fiche ne garde que l’essentiel : une
      attaque, ou « Mixte » s’il y en a plusieurs (le détail au survol). La hiérarchie : Capitale &gt;
      Métropole &gt; bastion = couvée &gt; Superviseur &gt; colonie &gt; marché noir. D1125 : pas de plafond par attaque, chacune perd ce que le combat lui ôte, mais
      leur santé est telle qu'une flotte forte (8 Cuirassés) n'ôte qu'environ 10 % d'un Superviseur, 5 % d'une Métropole,
      3 % de la Capitale : il faut l'attaque commune de plusieurs colons. La couvée garde ses blessures d'un colon à l'autre ;
      ses hordes restées chez elle la défendent avec ses tourelles. Le nid d'un bastion infecté reste à la portée d'une flotte
      assez forte. Chaque fiche montre ce résumé : niveau, puissance, blindage, défense, attaque, PV, état.
    </p>
    <table>
      <thead><tr><th>Structure</th><th>Niveaux</th><th>Points de défense</th><th>Blindage</th><th>Santé (véh. de réf.)</th><th>Tourelles</th></tr></thead>
      <tbody>
        {#each c.flottes.combat.structures as s (s.id)}
          <tr>
            <td>{nomsStructures[s.id] ?? s.id}</td>
            <td>{s.niveaux[0]} → {s.niveaux[1]}</td>
            <td>{nombre(s.defense[0])} → {nombre(s.defense[1])}</td>
            <td>{pourcent(arretStructure(s.defense[0]))} → {pourcent(arretStructure(s.defense[1]))}</td>
            <td>{nombre(s.pv[0])} → {nombre(s.pv[1])}</td>
            <td>{s.tourelles.length > 0 ? s.tourelles.map(nomObjet).join(', ') : (sourcesTourelles[s.id] ?? '—')}</td>
          </tr>
        {/each}
      </tbody>
    </table>
    <p class="note">
      <b>Les lignes des Superviseurs</b> (D953) : un Superviseur a {c.ligues.lignes.lignes_base} lignes, plus
      {c.ligues.lignes.lignes_par_niveau} par niveau de la Gare de sa région ; c’est le nombre de trains qu’il fait passer à
      la fois, dont {c.ligues.lignes.lignes_capitale} réservées aux trains de la Capitale (libres tant qu’elle n’en a pas
      besoin). Ses dégâts les ferment : à {c.ligues.lignes.coupure_degats_pct} % de dégâts, plus aucune ; entre les deux,
      en proportion. Les autres planètes sabotent ainsi la logistique ; un Superviseur ne se détruit pas, il se répare.
      <b>Attaquer une infrastructure</b> (D1110 : un Superviseur, un fort, une Métropole, la Capitale, un bastion) est un vrai
      combat : la structure se bat avec le <b>modèle commun des structures</b> (D1112, plus bas) : Fortifiée, ses points de
      défense et sa santé à son niveau, ses tourelles qui la défendent et tombent d'abord ; les véhicules encaissent leurs
      tirs. Une attaque lui ôte ce que le combat lui prend (D1125,
      sans plafond) ; elle se répare seule de {nombre(c.flottes.combat.sabotage.reparation_pct_h, 2)} points par heure (100 % en 24 h, D1167),
      plus vite avec ses bâtiments d'État, et bien plus vite avec les robots de son <b>Chantier</b>, qui posent ses plaques
      (un Superviseur, celles de sa gare, D1160 : {nombre(c.flottes.combat.sabotage.plaques_par_pct, 1)} plaques par point). Sa gare part avec de quoi reprendre {nombre(c.flottes.combat.sabotage.plaques_reserve_pct)} points ; la Capitale lui en
      envoie par ses trains (au plus {nombre(c.flottes.combat.sabotage.plaques_par_lot)} par lot), après les bastions. Les Métropoles et la
      Capitale se réparent encore d'elles-mêmes. <b>Infestée</b> (D1127) : tombée à 0 %, elle est prise par une
      horde de l'Essaim en soutien sur elle et ne se répare plus ; une flotte armée de sa planète, envoyée en soutien, la
      <b>désinfecte</b> sur place en détruisant cette horde et son cœur (un vrai combat, comme au bastion infecté) ; elle
      se répare ensuite. D1181 : l'infection se réduit par morceaux, flotte après flotte (chacune se bat contre ce qu'il en reste ;
      sous {nombre(c.capitale.desinfection.reste_min_pct)} points, les restes s'enfuient). Désinfectée, le Trésor paie une prime
      ({nombre(c.capitale.desinfection.superviseur_tx)} TX pour un Superviseur, {nombre(c.capitale.desinfection.metropole_tx)} pour une
      Métropole, {nombre(c.capitale.desinfection.capitale_tx)} pour la Capitale, dans la limite de sa caisse), partagée selon la part
      d'infection que chaque colon a enlevée. Le Siège y fait le plus de dégâts (×1,5 contre le Fortifié), le Bombardier
      surtout pour son prix. Un
      train va de gare en gare par les Superviseurs ouverts (tronçons de {nombre(c.ligues.lignes.portee_u / 10)} km au plus) ;
      si un Superviseur de sa route est plein, il attend en gare une ligne libre ; sans route, la course ne se prend pas.
      Le Logistic paie {c.ligues.lignes.peage_tx} TX de péage par Superviseur traversé, versés au chantier de la Gare de sa
      région (D955 : les péages font monter ses lignes ; le surplus va au Trésor), moitié moins pour ses
      propres colis, rien s’il est abonné ({nombre(c.ligues.lignes.abonnement_tx)} TX, {c.ligues.lignes.abonnement_jours} jours).
      Le service public ne paie pas.
    </p>
    <p class="note">
      <b>Les trains de la Capitale</b> (D954, D1155) : ce sont les trains d’État. Chacun prend une ligne à chaque Superviseur de sa
      route, de son chargement à son arrivée ; il attend qu’elles soient libres, et les deux de la réserve de la Capitale lui
      reviennent d’abord : ces lignes-là manquent alors aux joueurs. Ils ne paient pas de péage et ne brûlent pas de carburant. Un Superviseur sans ligne ouverte (75 % de
      dégâts ou plus) bloque aussi ses trains : saboter les Superviseurs coupe le ravitaillement des bastions. Depuis D958,
      les autres planètes les voient et les pillent comme ceux des Logistic (deux tourelles par train) ; pillé, le train perd toute
      sa cargaison (inscrite au registre) et finit son trajet à vide. D961 : chaque tronçon dure le temps d’un train entre les deux gares.
    </p>
    <p class="note">
      <b>Le train ravitaille le front</b> (D946) : depuis le Quai, un Logistic charge munitions, carburant et plaques de son
      Entrepôt ; le train file à la gare du Superviseur le plus proche du bastion, qui le livre. Seul ce qui tient dans le dépôt
      part. Il touche la <b>prime entière</b> et le civisme, comme s’il l’avait portée lui-même, sans acheminement à payer.
    </p>
    <p class="note">
      <b>Les courses</b> (D950, D959 ; D1196 : plus montrées au Quai) : au Quai, une de tes flottes porte un colis prêt à la gare la plus proche (en
      route, elle ne va nulle part ailleurs ; tombée, le colis est perdu et le prix rendu ; D960 : les autres planètes la
      voient et peuvent la piller, flotte contre flotte, et le colis pillé n’est pas remboursé) ; tu paies d’avance
      selon l’urgence (prioritaire : 2 h pour qu’un Logistic la prenne, 1 h pour la livrer ; normale : 9 h et 3 h ; non
      urgente : 24 h et 3 h). Tu choisis la gare d’arrivée, qui peut retirer (toi, un colon, toute la planète, une ligue :
      modifiable jusqu’au bout) et à qui la confier (tout Logistic, un Logistic précis, ou le service public). Personne ne
      la prend à temps : le service public la porte, plus lentement, et le prix va au Trésor. Le Logistic qui la livre
      dans le délai est payé à sa prochaine action. Arrivé, le colis attend 24 h en gare ; jamais retiré, il part à la
      seconde main, sans remboursement. Une course prise ne s’annule plus. Le front ne passe pas par la bourse.
    </p>
    <p class="note">
      <b>Les colis</b> (D949 ; D1196 : plus montrés au Quai) : au Quai, on achète un paquet et on y met ce qu’on veut de l’Entrepôt (tout ou rien), avec un
      <b>Packageur</b> posé au Chantier (D978 ; un module vendu par le Bazar) ; le paquet est le plus petit des trois qui contient tout (D1132 : {c.ligues.colis.taille.map((p) => `${p.id} ${nombre(p.poids_max_kg / 1000)} t, ${p.objets_max} objets, ${nombre(p.prix_tx)} TX`).join(' ; ')}) ;
      il pèse la somme de son contenu, que seul son propriétaire connaît. Tant qu’il est à la base, on peut le défaire :
      tout revient, le paquet est perdu. Chaque colis garde un historique complet ; les trains de la refonte (D948) ne
      porteront que des colis.
    </p>

    <h3 id="wiki-batiments">Bâtiments-Colonie</h3>
    <p class="note">
      La base d’un colon. Chaque bâtiment accueille une sorte d’objets (colonne « Accueille »). Coût d’amélioration : base_tx × croissance
      par niveau. Après chaque amélioration, le bâtiment attend avant la suivante (D854) : 1 min 30 au niveau 1, 13 min 36 au 2,
      1 h 30 au 4, 3 h au 5, 5 h 48 au 6, 10 h 59 au 7, 15 h 42 au 10, 1 j 10 h 39 au 11, puis 3 h 09 de plus par niveau (4 j 1 h 39 au 31), × la colonne
      « Recharge » du bâtiment. Le <b>Chantier</b> accélère toutes les améliorations : attente ÷ (1 + niveau ×
      {nombre(c.batiments.regles.chantier_vitesse_par_niveau, 2)}) (niveau 10 : 10 % plus vite). L’<b>Atelier</b> (D979, en kit) fait de même pour les
      améliorations des équipements des véhicules : recharge ÷ (1 + niveau × {nombre(c.batiments.regles.atelier_vitesse_par_niveau, 2)}) ; le Chantier ne s’en occupe plus. CPU : 1 par tranche de {c.batiments.regles.cpu_tranche_niveaux} niveaux. Le CPU vient du Commandement : son
      module <b>Aide de camp</b> (l’assistante du joueur, {c.production.commandement.ia_cpu} CPU, sans prendre de place, D875, D876) et ses opérateurs
      (humains, androïdes). Le Commandement n’a pas de stockage : il a un emplacement pour ses modules et un pour ses opérateurs (D881). Rétrograder rend
      {pourcent(c.batiments.regles.part_retrogradation * 100)}. Les autres familles suivent le même schéma (voir plus haut).
    </p>
    <p class="note">
      <b>Attente après chaque amélioration</b> (D854, temps réel) : le niveau est gagné tout de suite, puis le bâtiment attend avant de
      pouvoir monter encore. Durées pour un bâtiment de recharge 1, sans Chantier ; avec un Chantier niveau 10, ÷ 1,1.
    </p>
    <div class="attentes">
      {#each NIVEAUX as n (n)}
        <span><b>{n}</b> {duree(attente(n))}</span>
      {/each}
    </div>
    <p class="note">
      <b>Tes choix pendant la prise en main</b> (D1365) : l’IA, CashCaillou et le Fixer te laissent décider : une avance ou des
      plaques, l’allée de l’Entrepôt à fouiller, le bâtiment à remettre à neuf, la charge de la Centrale, la prime du Fixer, et
      comment passer la horde. Aucune réponse n’est un piège : elles valent à peu près autant, mais servent une autre façon de
      jouer. L’IA s’en souvient.
    </p>
    {#if jeu.vue}
      <p class="note">
        <b>Carnet de colonie</b> (D1361, D1362) : après la prise en main, trois voies au choix. Chaque but atteint vaut une aide au
        développement de la Capitale, versée une seule fois.
        {#each voies(jeu.vue) as v (v.id)}
          <b>{textes.jeu.carnet.voies[v.id]}</b> : {v.buts.map((b) => `${b.nom.replace(/\.$/, '')} (${aide(b)})`).join(' ; ')}.{' '}
        {/each}
        Trois trouvailles t’attendent autour de ta base, que toi seul vois pendant trois jours (D1364) ; les courses de Preum’s
        partent de la Métropole et des Superviseurs les plus proches de chez toi. Une première horde attaque une demi-heure après la prise en main (D1366) : les trois tourelles de départ ne suffisent pas. Une tourelle louée ou une patrouille d’Open Security la repousse, le bouclier du Dôme amortit les coups, et la Capitale paie {nombre(jeu.catalogue!.carnet.premiere_horde.prime_tx)} TX par préparatif prêt. Si elle passe, la base prend quelques dégâts, rien d’irréparable.
      </p>
    {/if}
    <p class="note">
      <b>Premiers niveaux</b> (D1313) : à la sortie de la prise en main, on monte vite : le niveau 1 d’un bâtiment coûte
      {nombre((c.batiments.regles.remise_premiers_niveaux?.[0] ?? 1) * 100)} % de son prix, le niveau 2
      {nombre((c.batiments.regles.remise_premiers_niveaux?.[1] ?? 1) * 100)} %, et ils ne demandent que des TX.
      <b>Matériaux des niveaux</b> (D1143) : {c.batiments.materiau.map((m) => `${nomObjet(m.objet).toLowerCase()} dès le niveau ${m.depuis_niveau}`).join(', ')}. Les lingots
      viennent de la Fonderie ; les plaques et le fil, des épaves, des trésors des tempêtes, des Workers (Façonneuse, Comptoir)
      ou d’AstroCasse, qui vend sa récupération cher :
      {c.metropole.article.filter((a) => a.compagnie === 'astrocasse' && (a.objet === 'plaque' || a.objet === 'fil')).map((a) => `${nomObjet(a.objet).toLowerCase()} ${nombre(a.achat ?? 0)} TX`).join(', ')}.
    </p>
    <p class="note">
      <b>Places de bâtiments</b> (D855) : {c.batiments.regles.places_base} places au départ, une de plus tous les
      {c.batiments.regles.places_niveaux} niveaux du Commandement. Les bâtiments <b>préinstallés</b> y comptent et ne se désinstallent pas.
      D1197 : un élément de bâtiment à installer (kit, module du Chantier, baie, machine de ligne) <b>ne pèse rien</b>. La Fonderie, le Recycleur et la Bourse s’achètent <b>en kit</b> chez Agency, à la Métropole (D984 : l’Office des bâtiments de la Capitale n’existe plus) ; la Façonneuse, l’Assembleuse, le Constructeur et le Fusionneur sont des
      bâtiments de ligue (kit réservé aux Workers, provisoire). <b>Changer de ligue</b> (D1146) : après un avertissement à accepter, les
      bâtiments de l’ancienne ligue sont désactivés et disparaissent de la colonie ; tout ce qu’ils contiennent va à l’Entrepôt et leurs
      commandes s’arrêtent. Ils gardent leur niveau, rendent leur place et reviennent si le colon retourne dans leur ligue. Le kit arrive par cargo à l’Entrepôt ; un clic dessus l’installe s’il reste une
      place. Un bâtiment en kit se désinstalle au niveau 0, vide : son kit revient à l’Entrepôt. Les drones et leur tour sont retirés pour l’instant (D1418).
    </p>
    <p class="note">
      <b>Voix de l’Ordre</b> (D873, D881) : l’<b>Ordre des Bénédictrices</b>, les prêtresses des machines, appelle chaque machine par son
      « vrai nom » en -trice (la Centrale est la Génératrice, l’Excavation l’Excavatrice…). Ses répliques ne s’affichent plus sous les
      bâtiments. Pur décor, sans effet sur les règles ; les Bénédictrices parlent dans le journal quand une flotte tombe à 0 % ou qu’un
      bâtiment est pris par l’Essaim. Charte : docs/LANGUE-PREDACIENNE.md.
    </p>
    <table>
      <thead><tr><th></th><th>Bâtiment</th><th>Accueille</th><th>Rôle</th><th>MW (niv 0)</th><th>TX de base</th><th>Recharge</th><th>Stockage</th><th>Mise en place</th></tr></thead>
      <tbody>
        {#each c.batiments.batiment.filter((b) => garde(b.id, noms[b.id]?.nom, accueille[b.id])) as b (b.id)}
          <tr>
            {@render vignette(BANNIERES[b.id as IdBatiment])}
            <td>{noms[b.id]?.nom ?? b.id}<br /><span class="id">{b.id}</span></td><td>{accueille[b.id] ?? '—'}</td>
            <td>{noms[b.id]?.role ?? b.role}{#if noms[b.id]?.ordre}<br /><span class="ordre">« {noms[b.id].ordre} »</span>{/if}</td><td>{nombre(b.c0_mw, 1)}</td><td>{nombre(b.base_tx)}</td>
            <td>{nombre(b.recharge, 1)}</td><td>{b.stockage_kg > 0 ? `${nombre(b.stockage_kg)} kg` : '—'}</td><td>{miseEnPlace(b)}</td>
          </tr>
        {/each}
      </tbody>
    </table>
    <p class="note">
      <b>Modules</b> : des objets qui ajoutent une fonction à un bâtiment (économiseur, refroidisseur, régulateur…), dans toutes les familles. Dans le jeu
      aujourd’hui : les outils de la Centrale et les modules de bâtiment ci-dessous ; sur les véhicules, la <b>Cuve</b> (voir Composants de
      véhicule) ; <i>pas encore</i> les autres modules de véhicule.
    </p>
    <table>
      <thead><tr><th></th><th>Module</th><th>Sorte</th><th>Effet</th></tr></thead>
      <tbody>
        {#each c.objets.objet.filter((o) => (o.categorie === 'outil' || o.categorie === 'module') && garde(o.id, nomObjet(o.id))) as o (o.id)}
          <tr>{@render vignette(photoObjet(o.id))}<td>{nomObjet(o.id)}</td><td>{categories[o.categorie] ?? o.categorie}</td><td class="petit">{effets[o.id] ?? '—'}</td></tr>
        {/each}
      </tbody>
    </table>

    <h3 id="wiki-etat">État des bâtiments et de la colonie (D130, D305, D1414)</h3>
    <p class="note">
      Chaque bâtiment a sa <b>barre d’état</b>. Poussé au-delà de ses capacités, il perd {nombre(c.batiments.regles.surcharge_malus_pct)} %
      d’état par tranche de {pourcent(c.batiments.regles.surcharge_tranche * 100)} en trop : un <b>stockage</b> qui déborde (tous les bâtiments), une
      <b>Centrale</b> à qui la colonie demande plus de courant qu’elle n’en reçoit (le réseau de la Capitale compte), un <b>Commandement</b> qui n’a pas
      assez de CPU. L’état revient dès que la surcharge cesse. L’<b>état de la colonie</b> est la moyenne de ses bâtiments installés :
      Commandement × {nombre(c.batiments.regles.poids_commandement)}, défense × {nombre(c.batiments.regles.poids_defense)}, un bâtiment surchargé ×
      {nombre(c.batiments.regles.poids_surcharge)}, les autres × 1 ; les dégâts de la colonie s’en retirent. Le <b>rendement</b> vaut cet état au carré :
      à 80 %, les machines ne font plus que 64 % de leur travail. Sous {nombre(c.batiments.regles.etat_min_ameliorations_pct)} %, plus d’amélioration.
      Pendant la prise en main, ni le courant ni le CPU ne pèsent. En haut de l’écran (D1416), l’<b>État</b> ouvre l’Avant-poste et les
      <b>Dégâts</b> reçus se lisent à côté : à 0 %, un état bas vient des bâtiments.
    </p>
    <h3 id="wiki-vehicules">Châssis-Véhicule-Terran</h3>
    <p class="note">
      Un véhicule est un <b>châssis</b> d’un type défini (Maraudeur, Chasseur…), chacun avec ses caractéristiques (les Stockeurs ont une
      grosse soute, les Intercepteurs sont rapides…). Ce sont les <b>Bâtiments-Véhicule</b> qu’on y installe qui décident s’il est <b>terrestre</b>
      (un Moteur) ou <b>aérien</b> (un Propulseur) (D840). Exemple : une structure Cargo (Stockeur) avec un Moteur est un <b>Camion</b>, avec
      un Propulseur un <b>X38</b>. La vitesse est celle du type, sur terre ou dans les airs : aucun composant ne la donne. Une flotte roule ou
      vole, jamais les deux, sauf des terrestres embarqués dans des aériens qui ont la place.
    </p>
    <table>
      <thead><tr><th></th><th>Type</th><th>Classe</th><th>Terrestre</th><th>Aérien</th><th>Vitesse sol / air</th><th>Soute</th><th>Code</th><th>Attaque</th><th>Points att. / déf.</th><th>Blindage</th><th>Armure</th><th>Détection</th><th>Embarque</th><th>PV</th><th>Cadence</th><th>Tourelles</th><th>Plaques</th></tr></thead>
      <tbody>
        {#each c.flottes.vaisseau.filter((v) => !v.unite && garde(v.id, nomObjet(v.id), classes[v.id])) as v (v.id)}
          <tr>
            {@render vignette(photoObjet(v.id))}
            <td>{nomObjet(v.id)}<br /><span class="id">{v.id}</span></td><td class="petit">{classes[v.id] ?? '—'}</td>
            <td>{variantes[v.id]?.terre ?? `${nomObjet(v.id)} terrestre`}</td><td>{variantes[v.id]?.air ?? `${nomObjet(v.id)} aérien`}</td>
            <td>{nombre(v.vitesse_terre_kmh)} / {nombre(v.vitesse_air_kmh)} km/h</td><td>{nombre(v.soute_kg)} kg</td><td>{v.code}</td><td>{attaques[v.attaque]}</td><td>{nombre(v.attaque_points)} / {nombre(v.defense_points)}</td>
            <td>{nombre(v.blindage)}</td>
            <td>{armures[v.armure]}</td><td>{nombre(v.detection_u * c.flottes.regles.km_par_u, 1)} km</td><td>{v.transporte || '—'}</td>
            <td>{nombre(v.pv)}</td><td>× {nombre(v.cadence, 2)}</td>
            <td class="petit">{v.tourelles.map((f) => armes.familles[f as keyof typeof armes.familles] ?? f).join(', ') || 'toutes'}</td>
            <td class="petit">{v.protections.map((a) => armures[a]).join(', ') || 'aucune'}</td>
          </tr>
        {/each}
      </tbody>
    </table>
    <p class="note">
      <b>Carburant, Réservoir et Cuve</b> (D976) : une flotte consomme du carburant pour rouler,
      {nombre(c.flottes.vitesse.carburant[0]?.kg_km ?? 0, 3)} kg par km et par véhicule qui roule ou vole (D1151 : seuls les véhicules ; une
      escouade de Prédaciens marche, et le saut ne compte que ceux qui volent) ; il se brûle au départ. Tous les véhicules terrans en
      brûlent (D1152) : le saut vers une autre planète {nombre(c.flottes.saut.carburant_kg_h)} kg par heure et par véhicule qui vole, vol
      d’approche compris ; le train d’un Logistic {nombre(c.ligues.train.carburant_kg_km, 2)} kg par km de ligne, pris à son réservoir ({nombre(c.ligues.train.reservoir_kg)} kg, D1172) : il fait le plein à chaque Métropole où il s’arrête (départ, arrivée ou gare où il attend), au prix de la Métropole ; sans assez à bord pour un tronçon, il ne part pas.
      Les convois de la Capitale, des Superviseurs et des Métropoles n’en brûlent pas
      (ce qui n'est pas parcouru revient à l'arrêt). <b>À sec</b> (D1129), elle ne bouge plus : sans assez de carburant pour tout le trajet, elle ne
      part pas ; elle agit encore là où elle est. On lui fait le plein (la Cuve de la base, ou en Métropole directement dans son
      Réservoir), ou on la fait remorquer jusqu'à la base ({nombre(c.flottes.regles.remorquage_tx)} TX) : la page de la flotte n’a pas de bouton
      pour cela (D1152) ; à sec ou enlisée, c’est l’Aide de camp qui le propose dans le visiophone. Remorquée à sec, son
      colon gagne le haut fait Galérien. Rien ne se brûle pendant la prise en main. Les liquides (eau, carburant) d'une flotte sont dans
      son <b>Réservoir</b>, pas dans la soute : chaque châssis a un réservoir de bord (500 kg ; {nombre(c.flottes.vaisseau.find((v) => v.id === 'chasseur')?.reservoir_kg ?? 0)} kg pour les vaisseaux de combat, de quoi faire l'aller-retour du plus long saut avec un tiers de marge, D1171 ; le Ravitailleur 4 000 kg), et
      la Cuve (AstroCasse ; D1340 : elle est aussi le Réservoir, sur tous les véhicules) en ajoute {nombre(c.flottes.equipement.find((e) => e.id === 'veh_cuve')?.reservoir_kg ?? 0)}.
      Décharger toute la flotte à la base laisse le Réservoir à bord. D1196, D1197 : au <b>Quai</b>, un dossier par flotte ; on y entre, on choisit le véhicule, puis son stockage s’ouvre en deux onglets dissociés, à la base comme à bord : l’<b>Entrepôt</b> (les objets physiques) et la <b>Cuve</b> (les liquides). On coche ce qu’on charge, et chaque ligne à bord se décharge à la quantité voulue : l’eau et le carburant passent de la Cuve de la base à celle du véhicule, et retour (le carburant déchargé va à la Cuve, pas à la Centrale). D1307 : le carburant <b>acheté</b> (à l’Enseigne de LePlein, au Comptoir, d’occasion, par colis ou retiré en gare) arrive aussi à la Cuve, et la place de la Cuve est vérifiée à la commande ; depuis D1435, le plein automatique de LePlein aussi : la Centrale, c’est toi qui la ravitailles ; le module de ravitaillement d’une ligne ne prend que les combustibles solides de l’Entrepôt (le carburant reste à la Cuve pour les véhicules). On peut <b>surcharger</b> la soute, jusqu’à {nombre(c.flottes.regles.surcharge_soute_pct ?? 0)} % de plus ; pleine, une flotte <b>ramasse</b> quand même, en surcharge (D1438). Comme un bâtiment, elle perd alors {nombre(c.batiments.regles.surcharge_malus_pct)} % d’état par tranche de {pourcent(c.batiments.regles.surcharge_tranche * 100)} en trop, et autant de vitesse (elle en garde au moins {nombre(c.flottes.vitesse.surcharge_plancher_pct)} %). Le Réservoir, lui, ne déborde jamais : le liquide en trop est perdu. Un clic sur un objet de la soute ouvre sa fiche : on en <b>jette</b> la quantité voulue, il est perdu ; les déchets, seulement loin de la base et des villes. La page de l’Entrepôt a les mêmes deux onglets. On <b>renomme</b> un véhicule depuis sa page (24 caractères au plus).
      À l'Entrepôt, les liquides vont dans la <b>Cuve</b> : {nombre(c.production.entrepot.cuve_kg)} kg au niveau 1, puis la même
      croissance que l'Entrepôt ; {c.production.entrepot.cuve_lignes} ligne (un liquide par ligne), une de plus tous les
      {c.production.entrepot.cuve_palier} niveaux, jusqu'à {c.production.entrepot.cuve_lignes_max}. Le dépôt des bastions garde
      déjà son carburant à part.
    </p>
    <p class="note">
      Les treize classes (D975, nomenclature de Preda) : Intercepteur (IN, le Fox, ex-Buggy), Chasseur (CH), Maraudeur (MA),
      Bombardier (BO), Destroyer (DE), Cuirassé (CU), Furtif (FU), Éclaireur (EC), Porte-vaisseaux (PV), Stockeur (ST ; l'aérien
      s'appelle Cargo), Ravitailleur (RV), Logistique (LO), Réparateur (RE). Chaque véhicule a un nom terrestre et un nom aérien, et un
      code : classe, environnement (T terrestre, A aérien ; plus tard M maritime, S souterrain), génération (10 pour la Gen I, 20 pour la
      Gen II) : <b>IN-T10</b> est un Fox de première génération. Le Fox de la prise en main reste terrestre (un Moteur). À la sortie de la prise en main, l’IA lui refait le plein : son Réservoir est plein (D1195).
      Points d'attaque et de défense par défaut (D1108 : réglés au banc à partir du tableau de Preda) : l'arme de bord du châssis, de son type d'attaque, tire avec un
      Poste de combat monté ({nombre(c.flottes.combat.puissance_point_chassis)} de puissance par point ; elle vise le sol et les airs, sauf
      le Siège) ; chaque point de défense ajoute {nombre(c.flottes.combat.blindage_point_chassis)} au blindage (les six classes de combat n'ont pas
      d'autre blindage de châssis : leur défense, ce sont leurs points). Les classes de soutien n'ont pas de points d'attaque : le
      Chasseur prend l'ascendant sur elles.
      <i>Pas encore dans le jeu</i> : le rôle du Réparateur (réparer) et de l'Éclaireur (au-delà de sa grande détection), les
      environnements maritime et souterrain.
    </p>
    <p class="note">
      <b>Le châssis décide</b> (D973) : les familles de tourelles qu’il porte, les plaques de blindage qu’il accepte dans sa
      <b>Structure</b> (un Bâtiment-Véhicule vendu par AstroCasse), ses PV et sa cadence. La plaque la plus lourde posée donne
      au véhicule son armure, et toutes ajoutent leurs points au blindage. Les PV comptent au combat par rapport à
      {nombre(c.flottes.combat.pv_reference)} : 200 PV, c’est deux fois moins de dégâts reçus ; la cadence multiplie la
      puissance des tourelles. Plaques (Defense Steel) :
      {c.flottes.plaque.map((p) => `${armures[p.armure]} ${nombre(p.points)} points, ${nombre(p.poids_kg)} kg, ${nombre(p.achat)} TX`).join(' · ')}.
      Chaque classe a ses PV et sa cadence (le Fox 100 PV, cadence 1,2 ; le Cuirassé 400 PV, cadence 0,8).
    </p>
    <p class=note>
      <b>Équilibrage des classes</b> (D1108, Preda : « équilibrer entre véhicules de même type, air contre air ou sol contre sol ») :
      un banc du moteur fait combattre chaque classe contre chacune, à budget égal (châssis, Poste de combat et propulsion au prix
      d’AstroCasse, prix inchangés), sur plusieurs budgets, une fois tous au sol et une fois tous en l’air, et mesure aussi les dégâts
      faits à un bâtiment pour 10 000 TX. Seuls les types et les points ont été réglés. L’arme de bord tire un coup par tranche de
      {nombre(c.flottes.combat.points_par_tir)} points d’attaque : un gros châssis répartit ses tirs. Un test vérifie que chaque classe de
      combat gagne de 35 à 65 % de ses combats, avec une proie et un prédateur. Le <b>cycle</b> : l’Intercepteur (perçante, légère) bat le
      Chasseur ; le Chasseur (normale, légère) bat le Maraudeur et le Bombardier ; le Maraudeur (magique, moyenne) bat le Destroyer et le
      Cuirassé ; le Destroyer (perçante, lourde) bat l’Intercepteur et le Chasseur ; le Cuirassé (siège, lourde) bat l’Intercepteur, le
      Chasseur et le Destroyer ; le Bombardier (siège, moyenne) est l’anti-infrastructure (D1111 : cadence 1,2, 110 PV, sans point de défense ; pour son prix, il fait plus
      que le Cuirassé contre le Fortifié). Le Siège <b>ne tire pas en l’air</b> : en l’air,
      le Bombardier et le Cuirassé ont besoin d’une escorte. Le Furtif, l’Éclaireur et le Porte-vaisseaux ne sont pas faits pour combattre.
    </p>
    <p class="note">
      <b>Furtif</b> (D284, D1174) : une flotte toute en Furtif n’est pas invisible aux Superviseurs, mais ils la repèrent avec {nombre(c.flottes.saut.furtif_reperage_pct)} %
      de leur chance normale, à l’approche d’un saut comme au retour avec de l’exotique d’ailleurs. Repérée, elle donne l’alerte comme une autre.
    </p>

    <h3 id="wiki-units-terran">Châssis-Units-Terran</h3>
    <p class="note">
      <b>Marines</b> (D1417, Preda 21/12 ; D1114) : l’infanterie terrane, de classe <b>marine</b>, est un <b>Châssis-Unit</b>, pas un véhicule : une
      <b>escouade de dix Prédaciens</b> (Attaque Normale, armure Moyenne), que Defense Steel recrute à la Métropole avec dix recrues de la Caserne.
      Elle sort nue : ses Bâtiments-Unités (Armement, Structure, Sac, Sol ou Air, Expérience ; voir plus bas) reçoivent des items, et ce sont eux qui
      font ses chiffres. Avec des <b>bottes</b>, c’est un <b>Preda-Sol</b>, au sol ; avec un <b>réacteur dorsal</b>, un <b>Preda-Air</b>, en l’air ; sans l’un ni
      l’autre, elle ne part pas. Elle porte elle-même son équipement ({nombre(c.flottes.vaisseau.find((v) => v.unite)?.porte_kg ?? 0)} kg). On compose une flotte avec
      elles, seules ou avec des véhicules terrestres. Les bastions en alignent aussi : les Prédaciens de leur Caserne.
    </p>
    <p class="note">
      <b>Rations</b> (D1431) : le carburant des escouades. Une ration ({nombre(c.flottes.unites.repas.achat)} TX chez Defense Steel) fait marcher une escouade {nombre(c.flottes.unites.repas.km)} km à pleine vitesse ; elle la
      prend dans sa flotte (dans son seul sac si « Équilibrer le chargement » est coupé). Sans ration, elle avance quand même : à {nombre(c.flottes.unites.repas.allure_sans_pct)} % de sa vitesse, en perdant
      {nombre(c.flottes.unites.repas.perte_pct_km, 1)} point d’état par km, puis, à {nombre(c.flottes.unites.repas.etat_min_pct)} % d’état, à {nombre(c.flottes.unites.repas.allure_epuise_pct)} % de sa vitesse. Dans une flotte qui vole, elle ne marche pas.
    </p>
    <p class="note">
      <b>État et guérison</b> (D1431) : les tirs d’une escouade suivent son état ; à 100 % de dégâts, elle meurt. Arrêtée, elle guérit seule de {nombre(c.flottes.unites.repas.repos_pct_h, 1)} point par heure réelle, ou de {nombre(c.flottes.unites.repas.ration_pct_h, 1)} avec des
      rations (une ration rend {nombre(c.flottes.unites.repas.ration_pct)} points). À la colonie, au Spatioport et près d’un Superviseur, d’une Métropole, de la Capitale, de l’Iris, d’une infrastructure de la carte (D1435) ou d’un bastion debout, elle est soignée :
      {nombre(c.flottes.unites.repas.soin_pct_h, 1)} points par heure, sans ration. Les escouades de l’État (Casernes des villes et des bastions) gardent aussi leurs blessures d’un combat à l’autre et guérissent au même rythme.
    </p>
    <p class="note">
      <b>Mort</b> (D1115) : une unité dont l’état tombe à 0 % <b>meurt</b>. Elle quitte sa flotte avec son équipement, et le journal le dit ; une
      flotte qui n’a plus rien redevient un emplacement vide. Un véhicule, lui, est rapatrié à 0 % et se répare. Les escouades de la Caserne
      d’un bastion meurent aussi : elles manquent aux combats suivants, jusqu’à ce que la Caserne de la Capitale lui en renvoie (D1159).
    </p>
    <table>
      <thead><tr><th></th><th>Type</th><th>Classe</th><th>Vitesse</th><th>Porte</th><th>Sac à dos</th><th>Code</th><th>Attaque</th><th>Points att. / déf.</th><th>Armure</th><th>Détection</th><th>PV</th><th>Cadence</th><th>Armes</th><th>Armures</th></tr></thead>
      <tbody>
        {#each c.flottes.vaisseau.filter((v) => v.unite && garde(v.id, nomObjet(v.id), classes[v.id])) as v (v.id)}
          <tr>
            {@render vignette(photoObjet(v.id))}
            <td>{nomObjet(v.id)}<br /><span class="id">{v.id}</span></td><td class="petit">{classes[v.id] ?? '—'}</td>
            <td>selon Sol ou Air</td><td>{nombre(v.porte_kg)} kg</td><td>selon son sac</td><td>{v.code}</td>
            <td>{attaques[v.attaque]}</td><td>{nombre(v.attaque_points)} / {nombre(v.defense_points)}</td><td>{armures[v.armure]}</td>
            <td>{nombre(v.detection_u * c.flottes.regles.km_par_u, 1)} km</td><td>{nombre(v.pv)}</td><td>× {nombre(v.cadence, 2)}</td>
            <td class="petit">{v.tourelles.map((f) => armes.familles[f as keyof typeof armes.familles] ?? f).join(', ') || 'toutes'}</td>
            <td class="petit">{v.protections.map((a) => armures[a]).join(', ') || 'aucune'}</td>
          </tr>
        {/each}
      </tbody>
    </table>

    <p class="note">
      <b>Bâtiments-Unités</b> (D1116) : une unité est formée avec les siens, sans MW ni CPU, et on ne les démonte pas. Pas de Poste
      (navigation), de Générateur, de Moteur ni de Propulseur, de radar ni de cuve. À la base, ses items se
      prennent à l’Entrepôt et y retournent, depuis sa page ; en route, ils viennent de son sac. Une unité formée ne se range pas en pièces à l’Entrepôt.
    </p>
    <table>
      <thead><tr><th>Bâtiment-Unité</th><th>Rôle</th><th>Place</th><th>Accepte</th></tr></thead>
      <tbody>
        {#each c.flottes.equipement.filter((e) => e.unite) as e (e.id)}
          <tr>
            <td>{nomObjet(e.id)}<br /><span class="id">{e.id}</span></td>
            <td class="petit">{e.id === 'uni_armement' ? 'ses armes, une par type d’attaque ; avec lui, l’attaque de son châssis' : e.id === 'uni_structure' ? 'ses équipements : son armure d’infanterie' : e.id === 'uni_sac' ? 'un seul sac à dos : ce qu’elle porte ; l’améliorer l’agrandit' : e.id === 'uni_deplacement' ? 'des bottes (elle marche) ou un réacteur dorsal (elle vole)' : 'son Expérience : « Recrue » à sa formation'}</td>
            <td>{nombre(e.stockage_kg)} kg</td><td class="petit">{e.accepte.map(nomObjet).join(', ')}</td>
          </tr>
        {/each}
      </tbody>
    </table>
    <p class="note">
      <b>Armes d’infanterie</b> : une par type d’attaque ({c.flottes.unites.familles.map((f) => armes.familles[f as keyof typeof armes.familles] ?? f).join(', ')}),
      mêmes cibles et mêmes munitions que la tourelle du même type ; puissance {c.flottes.unites.puissance.map((p) => nombre(p)).join(' / ')} (Gen I / Gen II),
      {nombre(c.flottes.unites.munitions_kg)} kg de munitions par combat ; Defense Steel vend la Gen I ({nombre(c.flottes.unites.achat[0] ?? 0)} TX).
      <b>Armures d’infanterie</b> : {c.flottes.plaque.filter((p) => p.id.startsWith('armure_inf_')).map((p) => `${armures[p.armure]} ${nombre(p.points)} points (${nombre(p.achat)} TX)`).join(', ')}.
      <b>Sacs à dos</b> : {c.flottes.unites.sac.map((s) => `${nomObjet(s.id)} ${nombre(s.soute_kg)} kg (${nombre(s.achat)} TX)`).join(', ')}.
      <b>Sol ou Air</b> : {c.flottes.unites.deplacement.map((p) => `${nomObjet(p.id)} ${nombre(p.vitesse_kmh)} km/h (${nombre(p.achat)} TX)`).join(', ')}.
      <b>Expérience</b> : elle monte avec les combats survécus et multiplie les dégâts et la défense de l’unité :
      {c.flottes.unites.experience.map((e) => `${nomObjet(e.id).replace('Expérience : ', '')} × ${nombre(e.multiplicateur, 2)} (dès ${e.combats} combat${e.combats > 1 ? 's' : ''})`).join(', ')}.
    </p>

    <h3 id="wiki-units-zerg">Châssis-Units-Zerg</h3>
    <p class="note">
      <b>L’Essaim</b> (D842) : cinq classes, chacune une unité au sol et une qui vole. Au <b>corps à corps</b>, une unité ne frappe que
      ce qui est à sa hauteur ; à <b>distance</b>, le sol et les airs. Le <b>Kamikaze</b> explose en touchant sa cible. Une couvée
      grandit : chacun de ses bâtiments prend un niveau tous les {dureeJeuReel(c.flottes.combat.palier_s)}, à tour de rôle (D1152) ; sa horde
      suit le niveau de son Essaimoir : les unités arrivent à partir du niveau indiqué.
    </p>
    <p class="note">
      Une unité de l’Essaim meurt quand son état tombe à 0 %, comme une unité terrane (D1115). Les hordes viennent des couvées (voir
      « Hordes de l’Essaim ») ; contre un bastion, une couvée jette {nombre(c.front.hordes.echelle_bastion, 1)} fois les unités de son Essaimoir.
    </p>
    <table>
      <thead><tr><th></th><th>Classe</th><th>Unité</th><th>Sol / air</th><th>Portée</th><th>Armure</th><th>Attaque</th><th>Vise</th><th>Puissance</th><th>Blindage</th><th>Nombre</th></tr></thead>
      <tbody>
        {#each c.flottes.combat.essaim.filter((g) => garde(g.genre, nomGenre(g.genre, 1), classesEssaim[g.classe])) as g (g.genre)}
          <tr>
            {@render vignette(PHOTOS_ESSAIM[g.genre])}
            <td>{classesEssaim[g.classe] ?? g.classe}</td><td>{nomGenre(g.genre, 1)}<br /><span class="id">{g.genre}</span></td>
            <td>{g.vole ? 'air' : 'sol'}</td><td>{portees[g.portee]}</td><td>{armures[g.armure]}</td>
            <td>{g.puissance > 0 ? attaques[g.attaque] : '—'}</td><td>{g.puissance > 0 ? viseEssaim(g.vole, g.portee) : '—'}</td>
            <td>{g.puissance > 0 ? nombre(g.puissance, 3) : '—'}</td><td>{pourcent(g.blindage * 100)}</td>
            <td class="petit">{g.nombre} dès le niveau {g.des_niveau}{g.par_niveau ? `, +${g.par_niveau} par niveau` : ''}</td>
          </tr>
        {/each}
      </tbody>
    </table>

    <h3 id="wiki-composants">Bâtiments-Véhicule</h3>
    <p class="note">
      Ce qui compose un véhicule, posé sur son châssis, terran ou zerg : Navigation, Quai, Générateur, Propulseur… Chacun, sauf le Quai, accueille un objet qui le fait marcher
      (un androïde, par exemple, ne s’active que dans la Navigation). <b>Communs</b> : Navigation (un objet CPU : IA de bord, Graham, Savanah,
      Androïde Gen I…), <b>Quai</b> (D1439 : indispensable, le véhicule charge et décharge par lui ; ni stockage, ni MW, ni CPU, et il ne s’améliore pas ; les véhicules d’avant en ont reçu un), Générateur (un objet MW : Cellule d’énergie), Poste de combat (une tourelle), Radar (un Radar). <b>Aérien</b> :
      Propulseur (Moteur A8). <b>Terrestre</b> : Moteur (Moteur M4). Un véhicule a un seul Moteur ou Propulseur. Le châssis porte son
      propre poids : le Moteur ou le Propulseur soulève le reste (Bâtiments-Véhicule, leur contenu, la soute). Amélioration d’un Bâtiment-Véhicule
      ou de la soute : {nombre(c.flottes.regles.amelioration_tx)} TX × {nombre(c.flottes.regles.croissance_cout, 2)}^(niveau − 1), stockage ×
      {nombre(c.flottes.regles.croissance_stockage, 2)} par niveau, niveau {c.flottes.regles.niveau_max} au plus. Après chaque amélioration, l’emplacement
      se recharge avant la suivante (D969, comme les bâtiments de la colonie) : {nombre(c.flottes.regles.amelioration_recharge_s)} s ×
      {nombre(c.flottes.regles.croissance_recharge, 2)}^(niveau atteint − 2), divisé par la vitesse du Chantier, prise en main comprise (D971) ; le véhicule roule et agit pendant la recharge.
      Dans la vue d’un véhicule, un clic sur une pièce de la soute ouvre le panneau « Installer » (un Bâtiment-Véhicule) ou « Activer »
      (ce qui se range dans l’un d’eux, comme le Moteur M4) ; le bouton « Équipement » d’un Bâtiment-Véhicule ouvre le panneau qui
      l’améliore ou le démonte. La fiche du véhicule dit son attaque (selon ce qu’il porte), son armure (celle de son type) et le passif
      des équipiers allumés à bord. Les véhicules d’une même flotte arrêtée s’échangent ce que portent leurs stockages (D968).
    </p>
    <table>
      <thead><tr><th></th><th>Bâtiment-Véhicule</th><th>Groupe</th><th>Indispensable</th><th>Prend</th><th>Stockage</th><th>Accueille</th></tr></thead>
      <tbody>
        {#each c.flottes.equipement.filter((e) => !e.unite && garde(e.id, nomObjet(e.id))) as e (e.id)}
          <tr>
            {@render vignette(photoObjet(e.id))}
            <td>{nomObjet(e.id)}<br /><span class="id">{e.id}</span></td>
            <td>{e.propulsion === 'air' ? 'Aérien' : e.propulsion === 'terre' ? 'Terrestre' : 'Commun'}</td>
            <td>{e.requis ? 'oui' : e.propulsion ? 'oui (Moteur ou Propulseur)' : 'non'}</td>
            <td>{[e.cpu ? `${e.cpu} CPU` : '', e.mw ? `${nombre(e.mw, 1)} MW` : ''].filter(Boolean).join(' · ') || '—'}</td>
            <td>{nombre(e.stockage_kg)} kg</td>
            <td class="petit">{e.accepte.some(estTourelle) ? 'toutes les tourelles (voir Armes et armures)' : e.accepte.map(nomObjet).join(', ') || '—'}</td>
          </tr>
        {/each}
      </tbody>
    </table>
    <p class="note">Les tourelles du Poste de combat sont décrites plus bas, dans « Armes et armures ».</p>
    <p class="note">
      <b>Bouclier dôme</b> (D627, D974) : la ligne 2 du Périmètre. Ses {c.production.perimetre.dome_places} places (une de plus tous les {c.production.perimetre.dome_places_tous_les} niveaux du Périmètre, D1120) reçoivent des
      <b>générateurs de bouclier</b> (Defense Steel) ; chacun donne des PV au bouclier, une recharge par heure et une consommation :
      {c.production.perimetre.generateur.map((g) => `${nomObjet(g.id)} ${nombre(g.pv)} PV, +${nombre(g.recharge_pv_h, 1)} PV/h, ${nombre(g.mw)} MW, ${nombre(g.achat)} TX`).join(' · ')}.
      Allumé, le bouclier prend les dégâts d’une vague ou d’un raid avant la base (1 PV = 1 point de dégâts), tant qu’il a des PV,
      et se recharge. La base arrive avec un générateur Gen I dans le Dôme.
    </p>
    <p class="note">
      <b>Radar du Périmètre</b> (D1189) : la ligne 3 du Périmètre, une seule place. Un radar (Defense Steel) y repère les pillards
      en route autour de la colonie, même hors de portée des Superviseurs : ils s’affichent sur la carte et peuvent être interceptés,
      comme ceux qu’une flotte voit passer (D851). Il consomme tant que le Périmètre est relié :
      {c.production.perimetre.radar.map((r) => `${nomObjet(r.id)} ${nombre(r.rayon_u / 10)} km, ${nombre(r.mw)} MW, ${nombre(r.achat)} TX`).join(' · ')}.
      Les radars des Superviseurs, eux, montent par le projet que la Capitale propose aux colons de financer (chantier « Radars
      des Superviseurs », D936).
    </p>
    {#if c.dangers.tempete_solaire}
      {@const eau = c.dangers.tempete_solaire.eau}
      <p class="note">
        <b>La Cuve</b> (D332 à D334) : un module qui ne se pose que sur un Stockeur, un Ravitailleur ou un Logistique (AstroCasse). Tant qu’un
        feu brûle sur la planète, une Métropole la remplit d’eau gratuitement ({nombre(c.flottes.equipement.find((e) => e.id === eau.cuve)?.stockage_kg ?? 0)} L).
        Une cuve pleine = <b>un largage</b> : en vol, au-dessus du feu ; au sol, arrosé depuis son bord. Il éteint les flammes sur
        {nombre(eau.rayon_u * c.flottes.regles.km_par_u)} km autour du feu visé, pour toute la planète, et la forêt mouillée ne reprend pas feu
        pendant {nombre(eau.mouillee_s / 3600)} h. Le reste du feu brûle et avance : un brasier demande plusieurs largages, ou plusieurs flottes
        à cuve ; c’est son dernier feu, celui qui touche le Superviseur, qu’il faut éteindre pour le sauver. Plusieurs véhicules à cuve dans
        une flotte font plusieurs largages, puis retournent remplir leurs cuves.
      </p>
    {/if}
    <table>
      <thead><tr><th></th><th>Objet qu’on y range</th><th>Donne CPU</th><th>Donne MW</th><th>Porte</th><th>Puissance</th></tr></thead>
      <tbody>
        {#each c.flottes.apport.filter((a) => !estTourelle(a.objet)) as a (a.objet)}
          <tr>{@render vignette(photoObjet(a.objet))}<td>{nomObjet(a.objet)}</td><td>{a.cpu || '—'}</td><td>{a.mw ? nombre(a.mw, 1) : '—'}</td><td>{a.portance_kg ? `${nombre(a.portance_kg)} kg` : '—'}</td><td>{a.puissance || '—'}</td></tr>
        {/each}
      </tbody>
    </table>

    <h3 id="wiki-armes">Armes et armures</h3>
    <p class="note">
      Le système de Warcraft 3 The Frozen Throne, tel quel (D841). Chaque arme a un <b>type d’attaque</b>, chaque unité un <b>type
      d’armure</b> : le tableau dit quelle part des dégâts passe. Ensuite le blindage (les points d’armure) arrête b / (b +
      {nombre(c.flottes.combat.blindage_moitie)}) des dégâts, au plus {pourcent(c.flottes.combat.blindage_max * 100)} : la formule de la page,
      0,06 × a / (1 + 0,06 × a), avec 1 point d’armure = 6 de blindage. Une arme d’unité vise <b>le sol</b> ou <b>les airs</b> selon sa classe ;
      les tourelles visent les deux (D1326). Une unité choisit d’autant plus une cible que son attaque y fait mal.
    </p>
    <p class="note">
      <b>Missiles</b> (D982, ligue Raider ; D1327 : plus de Lance-missiles sur les véhicules, ils attendent le Lance-missile de la colonie Raider) : le Lance-missiles contenait
      des <b>missiles d’assaut</b> et des <b>contre-mesures</b> (Gen I et II), fabriqués au Chantier par les Workers. Au début d’un
      combat, chaque missile d’assaut part sur l’ennemi debout le plus solide ({c.flottes.combat.missiles.puissance.map((p) => nombre(p)).join(' / ')}
      points de dégâts selon la génération, attaque {attaques[c.flottes.combat.missiles.attaque]}) ; il ne rate pas. Une contre-mesure du camp visé
      part à sa rencontre et l’arrête {nombre(c.flottes.combat.missiles.interception_pct)} fois sur 100 à génération égale,
      {nombre(c.flottes.combat.missiles.ecart_pct)} de plus (ou de moins) par génération d’écart. Missiles tirés et contre-mesures parties
      sont perdus.
    </p>
    <table>
      <thead><tr><th>Attaque \ armure</th>{#each ARMURES as b (b)}<th>{armures[b]}</th>{/each}</tr></thead>
      <tbody>
        {#each ATTAQUES as a (a)}
          <tr>
            <td>{attaques[a]}</td>
            {#each ARMURES as b (b)}<td class:ok={part(a, b) > 1} class:wa={part(a, b) < 1}>{pourcent(part(a, b) * 100)}</td>{/each}
          </tr>
        {/each}
      </tbody>
    </table>
    <p class="note">
      <b>Tourelles</b> : une seule catégorie, contre le sol et l’air (D1326, Preda : « pas besoin de faire de distinction »), et six familles, une par type d’attaque (D972) : T-Normal, T-Perçante, T-Siège, T-Magique (ex-UV), T-Chaos, T-Héros, chacune avec ses munitions (M-Normal…). Chaque famille
      existe en Gen I et Gen II (D904), vendue par Defense Steel ; la <b>T-Magique Gen 0</b> est celle trouvée à l’arrivée (D1197 : plus d’appellation « vieux stock »). Elles se montent
      dans le Poste de combat d’un véhicule (plusieurs familles à la fois) ou se posent au Périmètre. Puissance et prix par génération :
      les mêmes pour toutes les familles. Au Périmètre, un tir tue déjà une unité de l’Essaim : la génération compte par la cadence (D941),
      {tr.tirs.map((n) => n).join(' · ')} tirs par salve de la Gen 0 à la Gen II.
    </p>
    <table>
      <thead><tr><th></th><th>Famille</th><th>Attaque</th><th>Vise</th><th>Puissance (Gen 0 à II)</th><th>Prix (Gen I et II)</th></tr></thead>
      <tbody>
        {#each tr.famille.filter((f) => garde(f.id, familles[f.id], attaques[f.attaque])) as f (f.id)}
          <tr>
            {@render vignette(photoObjet(`tourelle_${f.id}`))}
            <td>{familles[f.id] ?? f.id}<br /><span class="id">tourelle_{f.id}_…</span></td><td>{attaques[f.attaque]}</td>
            <td>{armes.contre_tous}</td>
            <td>{tr.puissance.map((p, g) => (g === 0 && !f.vieux_stock ? '—' : nombre(p))).join(' / ')}</td>
            <td class="petit">{tr.achat.map((p) => nombre(p)).join(' / ')} TX (rachat {pourcent(tr.rachat_pct)})</td>
          </tr>
        {/each}
      </tbody>
    </table>
    <p class="note">
      <b>Ver de l’Essaim</b> (D991, D994) : dès le niveau {c.front.hordes.ver_niveau}, une couvée peut faire sortir ses hordes au sol par un ver,
      sur un point de base (un emplacement, libre ou pris) à moins de {nombre(c.front.hordes.ver_rayon_u / 10)} km d’elle, le plus
      proche de sa cible et jamais à moins de {nombre(c.front.hordes.ver_ecart_u / 10)} km de celle-ci : la horde arrive bien plus
      vite. Sur la carte, un cercle rouge à dents marque l’endroit. Les hordes volantes partent toujours de la couvée. Un cas rare :
      {c.front.hordes.ver_auto ? 'la couvée s’en sert d’elle-même' : 'aucune couvée ne s’en sert d’elle-même ; seule l’équipe d’animation le décide'}.
    </p>
    <table>
      <thead><tr><th>Unité</th><th>Armure</th><th>Attaque</th><th>Vise</th></tr></thead>
      <tbody>
        {#each unites.filter((u) => garde(u.nom, armures[u.armure])) as u (u.nom)}
          <tr><td>{u.nom}</td><td>{armures[u.armure]}</td><td>{u.attaque}</td><td>{u.vise}</td></tr>
        {/each}
      </tbody>
    </table>
    <p class="note">
      <i>Pas encore dans le jeu</i> : les unités Héros, l’attaque Sorts (D972 : les tourelles T-Chaos et T-Héros existent), l’armure « sans armure » des drones et de
      l’équipage à pied, les dessins des nouvelles unités de l’Essaim dans le replay (les photos ci-dessus sont des insectes, provisoires), les Superviseurs, forts, Métropoles et Capitale au combat (fortifiés, comme la base et les ruches).
    </p>

    <h3 id="wiki-objets">Objets ({c.objets.objet.length})</h3>
    <!-- D970 (Preda, 14/12 : « dans le wiki ranger les objets par catégorie ») : un groupe par catégorie, et où chaque
         objet s'utilise (lu dans les données). -->
    <table>
      <thead><tr><th></th><th>Id</th><th>Nom</th><th>Compte</th><th>Poids</th><th>Prix</th><th>S’utilise</th></tr></thead>
      {#each objetsParCategorie as [categorie, liste] (categorie)}
        <tbody>
          <tr class="groupe"><th colspan="7"><span class="pastille" style:background={teinteCategorie(categorie)}></span>{categories[categorie] ?? categorie} ({liste.length})</th></tr>
          {#each liste as o (o.id)}
            <tr>
              {@render vignette(photoObjet(o.id))}
              <td class="id">{o.id}</td><td>{nomObjet(o.id)}{#if descriptionsObjets[o.id]}<br /><span class="petit humour">{descriptionsObjets[o.id]}</span>{/if}</td>
              <td>{o.vrac ? 'kg' : 'unités'}</td><td>{nombre(o.poids_kg, 1)} kg</td><td class="petit">{prixTexte(o.id) || '—'}</td>
              <td class="petit">{ouSUtilise(c, o.id).join(' · ') || '—'}</td>
            </tr>
          {/each}
        </tbody>
      {/each}
    </table>

    <h3 id="wiki-roches">Roches brutes ({c.roches.roche.length})</h3>
    <p class="note">
      D988 : en jeu libre, le sous-sol à −50 m ne donne que la <b>roche brute</b> de la planète ; à −100 m (après la recherche),
      {Object.entries(c.production.foreuse.profondeur.sous_sol.at(-1)?.roches ?? {}).map(([r, q]) => `${nomObjet(r)} ${pourcent(q * 100)}`).join(', ')}.
      <b>D1107</b> (Preda, 15/12) : la roche brute est désormais la <b>seule roche</b> ; les 21 autres (hématite, chalcopyrite…) sont retirées
      et reviendront une à une, avec la nouvelle carte des gisements des bases. Celles qu’une base avait sont devenues de la roche brute, au
      même poids. En attendant, les bases n’ont plus de gisement, les mines industrielles vendent de la roche brute et les commandes de la
      Capitale ne demandent que l’exotique, le fer, le cuivre et le calcaire. Valeur = ce que rapporte 1 kg raffiné, au prix de Sellr.
    </p>
    <table>
      <thead><tr><th></th><th>Code</th><th>Roche</th><th>Part du sous-sol</th><th>Sorties</th><th>Pertes</th><th>Valeur raffinée</th><th>Rachat brut</th><th>Équilibre</th></tr></thead>
      <tbody>
        {#each c.roches.roche.filter((r) => garde(r.code, r.id, nomObjet(r.id), ...r.sortie.map((p) => nomObjet(p.objet)))) as r (r.id)}
          {@const ratio = rapport(r)}
          {@const pertes = 1 - r.sortie.reduce((s, p) => s + p.part, 0)}
          <tr>
            {@render vignette(photoObjet(r.id))}
            <td class="id">{r.code}</td><td>{nomObjet(r.id)}</td>
            <td>{pourcent((r.sous_sol / totalSousSol) * 100)}</td>
            <td class="petit">{r.sortie.map((p) => `${nomObjet(p.objet)} ${pourcent(p.part * 100)}`).join(' · ')}</td>
            <td>{pourcent(pertes * 100)}</td>
            <td>{nombre(valeur(r), 2)} TX/kg</td>
            <td>{vente(r.id) !== undefined ? `${nombre(vente(r.id) ?? 0, 2)} TX/kg` : '—'}</td>
            <td class:wa={ratio !== null && (ratio < 0.8 || ratio > 1.15)}>{ratio === null ? 'simple' : `× ${nombre(ratio, 2)}`}</td>
          </tr>
        {/each}
      </tbody>
    </table>

    <h3 id="wiki-centrale">Centrale (D578, D884, D905, D906, D907, D908, D909, D910, D911, D912, D913, D914, D915, D916, D917)</h3>
    <p class="note">
      Sous-pages (D908) : <b>Machines</b> résume les lignes (ce que donne chaque étage, sa charge, les MW nets ; un clic sur un étage
      ouvre sa sous-page) ; <b>Pompes</b>, <b>Chaudières</b> et <b>Turbines</b> montrent toutes les lignes, une par rangée, avec la seule colonne de
      l’étage (à gauche ce qui l’alimente, à droite sa carte, D910), ses emplacements, sa marche et son abonnement ; Chaudières a aussi le <b>stockage de combustible</b> (D914) : une case par combustible (ce qu’elle contient, ce que les lignes en brûlent et combien de temps elle tient, ce qui attend à l’Entrepôt) ; toutes les lignes y brûlent, il ne se remplit jamais tout seul : on le ravitaille à la main, depuis l’inventaire (un clic sur un combustible, D916) ; l’ordre général des combustibles se règle depuis les Réglages généraux de Machines ; sur Chaudières et Turbines, chaque ligne a à gauche une boîte par envoyeur (D909, D912) : « Envoyé par les pompes » (l’eau, des pompes et de l’abonnement) et « Combustible » (lequel, combien, d’où ; son bouton <b>Réglages</b> ouvre l’ordre de priorité de la ligne ; ses boutons <b>Activé</b> / <b>Désactivé</b> coupent le combustible, D914), ou « Envoyé par les chaudières » (la vapeur, la part de chaque turbine, ce qu’elles prennent et ce qui est perdu) ;
      <b>Puissance</b> ; <b>Niveau</b>. Chaque sous-page a la ligne <b>Modules</b> (les outils de la Centrale). Sur Machines, les trois
      abonnements (eau, gaz, électricité) ont leur fenêtre <b>Abonnement</b>, au-dessus de la salle des machines (D915, D916). Sur Pompes,
      chaque ligne choisit sa <b>nappe phréatique</b>, sous l’abonnement eau (D916) : c’est là que ses pompes aspirent, et elles n’en
      tirent pas plus que son débit : {(c.centrale.nappe ?? []).map((n) => `${({ surface: 'nappe de surface', a_50m: 'nappe à 50 m', a_500m: 'nappe à 500 m' } as Record<string, string>)[n.id] ?? n.id} ${nombre(n.debit_m3h)} m³/h${n.recherche ? ' (après la recherche)' : ''}`).join(', ')}.
      La nappe se choisit par le bouton <b>Réglages</b> de sa case, dans le panneau : on voit l’eau des pompes et les MW nets de la ligne avant
      et après, puis on confirme ; ensuite, plus de changement pendant {dureeJeuReel(c.centrale.delai_nappe_s)} (D917, D932). L’abonnement eau de
      chaque ligne a ses boutons <b>Activé</b> / <b>Désactivé</b> (désactivé, sa part reste réservée mais la ligne n’en reçoit rien) et un
      bouton <b>Réglages</b> : un curseur qui simule l’eau reçue et les MW nets, puis « Confirmer ». Chaque changement (part, Activé ou
      Désactivé) est immédiat, puis l’abonnement eau de la ligne ne se change plus pendant {dureeJeuReel(c.centrale.delai_abonnement_s)} ;
      un avertissement le rappelle avant de confirmer (D917, D932). La carte des chaudières n’ouvre plus de panneau : elle donne l’eau prise sur ce
      que ses chaudières peuvent prendre, le combustible brûlé et ce qui reste au stockage, la vapeur produite sur la vapeur maximale, et
      son <b>efficacité</b> (D917). Les <b>Réglages généraux</b>
      ne sont que sur Machines (D913). <b>Poser une pièce</b> (D913) : un emplacement libre ne s’ouvre pas ; l’inventaire de chaque sous-page
      ne propose que ce qui s’y pose (les pompes sur Pompes, les chaudières et les combustibles sur Chaudières, les turbines sur Turbines,
      les outils et modules sur Machines et les étages) ; un clic sur la pièce ouvre sa fiche, qui l’active dans une ligne. Une pièce posée
      ne propose que « Retirer vers l’Entrepôt », et la fiche se ferme une fois la pièce retirée. Le panneau de la base ne renvoie jamais vers la
      Métropole (D914) : ni « En acheter chez… », ni « Vendre à… », ni « Aller à la Métropole ».
      <b>Partout</b> (D1151) : aucun emplacement libre ne se clique (robots, personnel, baies, Spatioport, outils de la Centrale) ;
      on agit toujours par un bouton ou un objet, qui ouvre le visiophone avec ce qu’on peut faire. Une flotte se forme par la fiche
      du véhicule (au Spatioport ou sur la page d’une flotte) : « Former la flotte » ou « Ajouter à la flotte ». Une flotte d’un seul véhicule ouvre
      directement sa page (D1421) ; à plusieurs, une barre en haut mène à chacun. Le visiophone vient
      toujours par-dessus la page (D1152) : l’ouvrir ou le replier ne déplace rien, même en 1024 × 768.
      <b>Conseils de l’Aide de camp</b> (D1152) : une flotte à sec ou enlisée, un bâtiment en peine : l’Aide de camp le dit dans le
      visiophone, avec les solutions en boutons (remorquer, voir la flotte, aller au bâtiment) ; le visiophone se rouvre pour un nouveau
      problème de flotte. Le joueur les coupe dans le menu de son compte (« Conseils de l’Aide de camp »). Chaque conseil a aussi un bouton <b>OK, compris</b> (D1171) : il se tait tant que sa situation dure, et revient si elle se reproduit.
      <b>Composition d’une flotte</b> (D1152) : un tableau par modèle (l’image une fois), avec l’état, la vitesse, la puissance et le poids de
      chaque véhicule ; le plus lent est marqué. <b>Chaque véhicule a son stockage</b> (D1424) : ce que la flotte reçoit va dans un seul véhicule, celui qui a le plus de place, et dans un autre seulement s’il n’y tient pas ; à l’arrêt, un objet se passe d’un véhicule à l’autre. Un véhicule plein ralentit la flotte. <b>« Équilibrer le chargement »</b> (D1425), enclenché de base, partage le poids en route sans changer ce qui est à chacun, et met en commun munitions et carburant : ceux que porte un seul véhicule servent à toute la flotte. Coupé, chacun tire et roule avec les siens : la flotte s’arrête avec le premier à sec, et le carburant reçu remplit chaque Cuve à parts égales. Une unité tuée perd ce qu’elle portait. En mode équilibré,
      la flotte roule à la vitesse du plus lent. Surchargée, elle va moins vite encore, répartie ou non (D1438).
      Chaque ligne enchaîne trois étages (D905) : les <b>pompes</b> donnent l’eau (m³/h) ; les <b>chaudières</b> en chauffent au plus
      leur capacité (le surplus d’eau ne leur sert à rien), en brûlant du combustible pour chaque m³, et en font de la vapeur
      ({c.centrale.generation.map((g) => nombre(g.vapeur_par_m3, 1)).join(' / ')} t par m³) ; les <b>turbines</b> se partagent la vapeur
      <b>à parts égales</b>, chacune en prend au plus sa capacité (le reste est perdu) et en fait des MW. Exemple de Preda : une pompe
      donne 10 m³, la chaudière en fait 22 t de vapeur, la turbine en prend 20 ; deux turbines en recevraient 11 chacune. Une ligne
      d’une seule génération :
      {c.centrale.generation
        .flatMap((g, n) => (n === 0 ? [] : [g]))
        .map((g, n) => `${'Gen ' + ['I', 'II'][n]} ${nombre(g.pompe_m3h)} m³ → ${nombre(g.chaudiere_m3h * g.vapeur_par_m3, 1)} t → ${nombre(Math.min(g.turbine_th, g.chaudiere_m3h * g.vapeur_par_m3) * g.mw_par_th, 1)} MW`)
        .join(', ')}.
      <b>Abonnements</b> (Régie des réseaux, D906) : en haut de la salle des machines, une ligne les résume colonne par colonne (l’eau
      sous les pompes, le gaz sous les chaudières, l’électricité sous les turbines) : ce qu’on reçoit, ce qui est réservé aux lignes, ce
      qu’on consomme. Dans chaque ligne, un <b>encart</b> sous la carte des pompes règle la part de l’abonnement à l’<b>eau</b> réservée à
      la ligne (au plus ce que les autres lignes laissent ; elle complète l’eau de ses pompes), un autre sous les chaudières celle du
      <b>gaz</b> (brûlé avant le combustible chargé, sans chauffer plus d’eau) ; l’<b>électricité</b> ajoute ses MW à ceux des lignes.
      Les encarts n’apparaissent qu’avec un abonnement en cours (D907). Les pièces posées sont dans la carte de leur étage ; celle des
      pompes a leur marche (en marche ou arrêtées : la ligne ne prend alors que l’eau de l’abonnement), celle des chaudières leur
      combustible (ouvert ou <b>coupé</b> : elles ne brûlent plus le combustible chargé, seulement la part de gaz de l’abonnement ; la
      ligne tourne au rythme de ce gaz, et s’arrête sans part). Dans la salle des machines, chaque étage est une grande carte : ce qu’il
      <b>reçoit</b>, ce qu’il <b>donne</b>, et son bouton <b>Réglages</b> ; dessous, ses emplacements. Les flèches portent l’eau, la
      vapeur puis les MW. Une pièce se pose depuis sa fiche dans l’inventaire, en choisissant la ligne qui a une place libre ; un clic sur une pièce posée ne propose que de la retirer vers l’Entrepôt (D910) ; le trait de la ligne est vert si elle tourne au mieux, rouge si elle ne tourne pas (D885). Générations
      autorisées selon le niveau de la Centrale :
      {c.centrale.generation.flatMap((g, n) => (n === 0 ? [] : [`Gen ${['I', 'II'][n - 1]} niveau ${g.niveau_requis}`])).join(', ')}.
    </p>

    <h3 id="wiki-mine">Excavation</h3>
    <img class="banniere" src={BANNIERES.foreuse} alt="" loading="lazy" />
    <p class="note">
      Lignes : 1 au niveau 0 et 1, puis {c.production.foreuse.cases_base} + niveau / {c.production.foreuse.cases_tous_les}.
      {c.production.foreuse.robots_par_case} robots par ligne ({c.production.foreuse.places_niveau_0} au niveau 0). Chaque ligne puise dans le
      sous-sol (tout le monde l’a) ou dans un des deux gisements de la base, ceux de son emplacement : un de volume, un rare
      (D279, une roche chacun, inépuisables ; ceux des voisins restent secrets ; aucun pour l’instant, D1107). La quantité ne dépend que des robots de la ligne.
      Chaque roche donne 40 % de minerai exotique (D282), la roche brute du sous-sol 70 % (D988). <b>Profondeur</b> (D988, D993) :
      chaque ligne choisit dans ses Réglages sa source, puis sa profondeur parmi celles ouvertes (un seul délai de
      {dureeJeuReel(c.production.foreuse.delai_source_s)} pour les deux). Chaque profondeur a un plafond, partagé par les lignes qui y creusent la même source (un ROBX Gen I tire 10 m³/h, soit
      {nombre(c.production.foreuse.profondeur.kg_par_m3, 1)} kg par m³) : sous-sol {c.production.foreuse.profondeur.sous_sol.map((n) => `à −${n.m} m ${nombre(n.plafond_m3h)} m³/h`).join(', ')} (sa roche brute à −50 m, d’autres roches plus bas) ;
      chaque gisement {c.production.foreuse.profondeur.gisement.map((n) => `${n.m === 0 ? 'en surface' : `à −${n.m} m`} ${nombre(n.plafond_m3h)} m³/h`).join(', ')}. Une <b>recherche</b>
      (choisie au <b>Labo</b>, qu’il faut monter au niveau 1, D1332 ; ses composants s’y réunissent ; aussi depuis l’encadré de l’Excavation ou de la Centrale : {c.production.recherche.map((r) => `${nombre(r.prix_tx)} TX et ${r.robots} robots`).join(', ')}, une à la fois)
      se réalise au <b>Chantier</b> (D994) : il y faut des robots ouvriers, ceux de l’inventaire (rendus à la fin) ou loués à Agency
      ({nombre(c.metropole.locations.ouvrier_recherche_tx)} TX le robot) ; elle dure moins quand le Chantier monte de niveau. Elle
      ouvre une profondeur de plus aux Réglages des lignes, et les nappes profondes des pompes. Pendant la prise en main, pas de plafond, et le sous-sol donne du
      {nomObjet(c.production.foreuse.objet).toLowerCase()}. Un robot au travail occupe 1 CPU et ne compte pas dans le stockage.
    </p>
    <p class="note">
      Ce qu’excave une ligne se règle avec son bouton <b>Réglages</b>, dans le visiophone : le sous-sol ou les gisements de
      l’emplacement de la base (D887). Le changement se valide, puis la ligne attend {dureeJeuReel(c.production.foreuse.delai_source_s)}
      avant de pouvoir en changer encore (D838) ; un compte à rebours l’affiche sous le bouton.
    </p>
    <p class="note">
      Tout ce que fore l’Excavation va dans <b>son stockage</b> ({nombre(c.batiments.batiment.find((b) => b.id === 'foreuse')?.stockage_kg ?? 0)} kg au
      niveau 0) : plein, elle s’arrête. Le joueur le vide régulièrement vers l’Entrepôt (« Vider vers l’Entrepôt »), D887.
    </p>
    <p class="note">
      <b>Onglets</b> (D917) : comme la Centrale, l’Excavation, la Raffinerie et le Chantier ont un onglet <b>Fonctionnement</b> qui résume
      leurs lignes (ce que chacune traite, son débit, son état ; un clic ouvre sa sous-page) et montre le niveau du stockage avec « Vider vers
      l’Entrepôt », puis un onglet par ligne (<b>Ligne 1</b>, <b>Ligne 2</b>…), marqué d’un point orange quand sa ligne est à l’arrêt (D923). Quand le stockage d’un bâtiment atteint
      {nombre(90)} % de sa capacité, le Canal Radio l’annonce une fois (de nouveau après être redescendu sous 85 %) ; pas pour la Centrale.
    </p>
    <table>
      <thead><tr><th></th><th>Robot</th><th>kg/h</th><th>MW</th></tr></thead>
      <tbody>
        {#each c.production.foreuse.robx as r, i (i)}
          <tr>{@render vignette(photoObjet(`robx_${i + 1}`))}<td>{nomObjet(`robx_${i + 1}`)}</td><td>{nombre(r.kg_h)}</td><td>{nombre(r.mw, 1)}</td></tr>
        {/each}
      </tbody>
    </table>

    <h3 id="wiki-raffinerie">Raffinerie et transformation</h3>
    <img class="banniere" src={BANNIERES.raffinerie} alt="" loading="lazy" />
    <p class="note">
      Raffinerie : {nombre(c.production.raffinerie.base_kg_h)} kg/h par ligne au niveau 1, +{pourcent(c.production.raffinerie.par_niveau * 100)} par niveau ;
      une ligne de plus tous les {c.production.raffinerie.lignes_tous_les} niveaux. Chaque ligne traite une roche brute chargée ou
      le minerai brut chargé (D1197 : une roche se traite à {pourcent(c.production.raffinerie.part_roches * 100)} du débit, bien plus lentement ; {c.production.raffinerie.sortie.map((p) => `${nomObjet(p.objet)} ${pourcent(p.part * 100)}`).join(', ')}).
      D1153 : elle traite aussi {(c.production.raffinerie.matiere ?? []).map((m) => `le ${nomObjet(m.entree).toLowerCase()} (${m.sortie.map((p) => `${nomObjet(p.objet)} ${pourcent(p.part * 100)}`).join(', ')})`).join(' ; ')} : c’est ainsi qu’on fabrique le carburant.
      D889 : l’inventaire de la Raffinerie propose toutes les roches brutes de l’Entrepôt ; un clic sur l’une ouvre sa fiche, qui la
      charge dans le stockage de la Raffinerie. Les minerais qui en sortent restent dans ce stockage : on les vide vers l’Entrepôt.
      D1100 : les roches chargées forment une file, visible dans l’Entrée et réordonnable. D1105 : le bouton <b>Tout le minerai</b>
      de la barre d’inventaire charge d’un coup toutes les roches de l’Entrepôt, tant que le stockage a de la place.
    </p>
    <p class="note">
      <b>Fonderie</b> (D1148, maquette de l’atelier) : elle fond {nombre(c.production.fonderie.base_kg_h)} kg de minerai par heure
      (+{nombre(c.production.fonderie.par_niveau * 100)} % par niveau) sur chacune de ses lignes (D1153 : une de plus tous les {c.production.fonderie.lignes_tous_les} niveaux), pris directement à l’Entrepôt ; ses coulées et ses déchets miniers y vont.
      Une coulée (un lingot) fait {c.faconneuse_lignes.cubes_coulee} cubes, soit {c.faconneuse_lignes.cubes_coulee} kg de métal : elle prend
      {nombre(c.production.fonderie.minerai_par_lingot)} kg de minerai et laisse {nombre(c.production.fonderie.dechets_par_lingot, 1)} kg de déchets.
      Recettes : {c.production.fonderie.recette.filter((r) => !r.moule).map((r) => `${nomObjet(r.entree)} → ${nomObjet(r.sortie)}`).join(' · ')}.
      Sa page a un <b>poste de coulée</b> par ligne de la Façonneuse (un seul sans Façonneuse) : on y choisit le métal et le <b>moule</b>
      (le lingot, ou {c.faconneuse_lignes.moule.filter((m) => m.id !== 'lingot').map((m) => m.nom.toLowerCase()).join(', ')} si le colon a le moule),
      puis le nombre de coulées. Une ligne de la Façonneuse prend les coulées du moule de sa dernière sauvegarde ; changer le moule du poste
      demande de reconfigurer la ligne. L’onglet <b>Moules</b> dit, pour chacun, s’il est à toi, les pièces qu’il sert sans perte et d’où il vient (D1176 : Constructeur, épaves, marché noir, Bazar).
    </p>
    <img class="banniere" src={BANNIERES.faconneuse} alt="" loading="lazy" />
    <p class="note">
      <b>Lignes de la Façonneuse</b> (D1124) : le colon monte lui-même chaque ligne, une à la construction puis une de plus tous
      les 10 niveaux (11 au plus). <b>Configurer la ligne</b> ouvre le montage : des machines posées sur un plateau, où passent
      des coulées de {c.faconneuse_lignes.cubes_coulee} cubes venues de la Fonderie (un lingot = une coulée).
      {c.faconneuse_lignes.machine.length} machines en familles à réglages : {[...new Set(c.faconneuse_lignes.machine.map((m) => m.famille))].join(', ')}.
      Le test passe {c.faconneuse_lignes.coulees_test} coulées ; <b>Sauvegarder</b> ne s'allume que si seule la pièce voulue
      arrive à la sortie et que rien ne reste bloqué, et le serveur rejoue le test. Ensuite, <b>Produire</b> : chaque lingot donne
      les pièces de la ligne, et ses cubes perdus deviennent des débris de métal (1 kg par lingot perdu). Le temps d'une pièce :
      sa base × (1 + cases / 100) × (1 − (niveau − 1) / 200) jusqu’au niveau 50, puis le gain continue en ralentissant (× √(50 / niveau), D1153) ; la ligne tire les MW de ses machines. Une machine posée sur une
      ligne ne sert pas aux autres. Pièces : {c.faconneuse_lignes.piece.map((p) => `${p.nom.toLowerCase()} (${p.base_s} s)`).join(', ')}.
      Le débutant a {Object.entries(c.faconneuse_lignes.stock.debutant ?? {}).map(([k, n]) => `${n} ${nomObjet('machine_' + k).toLowerCase()}`).join(', ')}
      et le moule lingot ; les autres machines et moules se rangent à l'Entrepôt (provisoire : panneau d'essai).
      <b>Plusieurs lignes en même temps</b> (D1183) : si une ligne tourne déjà, <b>Produire en même temps</b> lance la suivante
      avec sa propre commande. Chaque ligne qui produit, la première comprise, coûte selon sa configuration et pendant toute
      la fabrication (D1185) : les MW de ses machines et 1 CPU par machine qui travaille (les tapis, ponts, tuyaux et la
      Poubelle ne comptent pas) ; sa durée suit ses coulées et la quantité demandée. Les lignes prennent leur CPU avant les
      robots de l'Excavation ; s'il en manque, la colonie passe dans le rouge : elles ralentissent, et les robots s'arrêtent.
    </p>
    <p class="note">
      La Façonneuse ne chauffe pas (D1126 : seule la Centrale chauffera, quand la température existera).
    </p>
    <p class="note">
      <b>Assembleuse</b> (D1149) : le troisième maillon de la chaîne. En kit chez Agency (ligue Worker),
      {nombre(c.batiments.batiment.find((b) => b.id === 'assembleuse')?.c0_mw ?? 0)} MW. Elle assemble les pièces de la Façonneuse en
      composants ; en attendant le mini-jeu des bras, elle travaille comme un atelier (on charge, on choisit le plan et le nombre),
      {nombre(c.production.assembleuse.base_par_h)} assemblages par heure (+{nombre(c.production.assembleuse.par_niveau * 100)} % par niveau)
      sur chacune de ses lignes : une de plus tous les {c.production.assembleuse.lignes_tous_les} niveaux, dès le début (D1157).
      Recettes (provisoires, maquette de l’atelier) : {c.production.assembleuse.recette
        .filter((r) => !r.id.startsWith('plan_'))
        .map((r) => `${r.entrees.map((e) => `${nombre(e.quantite)} ${nomObjet(e.objet)}`).join(' + ')} → ${nombre(r.quantite)} ${nomObjet(r.sortie)}`)
        .join(' · ')}.
    </p>
    <img class="banniere" src={sceneConstructeur} alt="" loading="lazy" />
    <p class="note">
      <b>Constructeur</b> (D1142, D1220) : le dernier maillon de la chaîne Fonderie › Façonneuse › Assembleuse › Constructeur. Il
      construit les objets les plus complexes (tourelles de combat, missiles, châssis, dont celui du train), avec de nombreuses pièces
      électroniques. En kit chez Agency (ligue Worker), {nombre(c.batiments.batiment.find((b) => b.id === 'constructeur')?.c0_mw ?? 0)} MW.
      Son mini-jeu et ses lignes ne sont pas encore définis. En attendant, il fait les <b>moules de la Fonderie</b> comme un atelier
      (D1176 : chargé, moule choisi, nombre voulu ; {nombre(c.production.constructeur.base_par_h)} par heure au niveau 0), pour un Worker seulement (D1187). Les moules se trouvent aussi parfois dans
      les épaves (carré, étoile, moulin) et les camps de bandits (les quatre), le camp de marché noir revend l’étoile et le moulin, et le Bazar vend le disque. Son onglet Fonctionnement
      montre comment il fonctionne, comme ceux de la Fonderie et de la Façonneuse : une scène animée en 3D, qui choisit sa qualité
      selon l’ordinateur (bouton en haut à droite pour la forcer) et montre une image fixe sur les petites configurations.
    </p>
    <p class="note">
      <b>Table des butins</b> (D1187) : chaque butin (points de Savanah, épaves, conteneurs, cristaux, trésors, cargos écrasés,
      convois, camps de bandits, météorites) donne en plus, parfois, ce qui sert au palier du colon (niveau du Commandement) :
      {['0 à 9', '10 à 29', '30 et plus'].map((p, i) => `${p} : ${[...new Set(c.butins.ligne.filter((l) => (i === 0 ? l.niveau_min <= 9 : i === 1 ? l.niveau_min <= 29 && l.niveau_max >= 10 : l.niveau_max >= 30) && !l.objet.startsWith('moule_')).map((l) => nomObjet(l.objet).toLowerCase()))].join(', ')}`).join(' ; ')}.
      Rien qui saute une étape : ce qu’on trouve sert à son palier.
    </p>
    <p class="note">
      <b>Épaves des événements</b> (D977) : le butin, le même pour tous sur la carte, se ramasse à la mesure du colon, comme les
      trouvailles de l'équipage : plus de quantité et des générations plus hautes avec le niveau du Commandement.
    </p>

    <h3 id="wiki-cuisine">Cuisine des rations (D1433)</h3>
    <p class="note">
      <b>À quoi elle sert</b> : en kit chez Agency (ligue Worker, {nombre(c.metropole.article.find((a) => a.objet === 'kit_cuisine')?.achat ?? 0)} TX), {nombre(c.batiments.batiment.find((b) => b.id === 'cuisine')?.c0_mw ?? 0)} MW. Elle fait
      des rations bien plus nourrissantes que celles de Defense Steel. Une ligne à la construction, une de plus tous les {nombre(c.cuisine.regles.lignes_niveaux)} niveaux ({nombre(c.cuisine.regles.lignes_max)} au plus) ;
      toutes tournent en même temps, à la vitesse du courant reçu.
    </p>
    <p class="note">
      <b>Le jeu</b> : chaque denrée a des signes cachés (saveurs et nutriments) et chaque famille de machines les change à sa façon. On pose des denrées et des machines sur le plan de travail,
      on <b>goûte</b> (un échantillon de chaque denrée), et le résultat de chaque combinaison s’écrit au carnet. Un plat qui a exactement les signes de la ration, avec ses denrées, est la
      recette : elle entre au livre, se sauvegarde sur une ligne et produit par fournées. Les codes sont les mêmes pour tous ; seul le serveur les connaît.
    </p>
    <p class="note">
      <b>Rations par fournée</b> : la recette précise en donne {nombre(c.cuisine.regles.rations_precise)} ; chaque perte en trop en retire une (une au moins), chaque perte entière en moins, avec des machines
      Gen. II, en ajoute une ({nombre(c.cuisine.regles.rations_max)} au plus). Diluer prend {nombre(c.cuisine.regles.eau_l)} L d’eau par passage. Le plan prend
      {nombre(c.cuisine.regles.machines_base)} machines et {nombre(c.cuisine.regles.entrees_base)} entrées, puis une machine de plus tous les {nombre(c.cuisine.regles.machines_niveaux)} niveaux et une entrée de plus tous les {nombre(c.cuisine.regles.entrees_niveaux)}.
      <b>Étoiles</b> : Productivité (rations par fournée) et Consommation (énergie par ration, comparée à la recette précise).
    </p>
    <table>
      <thead><tr><th></th><th>Ration</th><th>Une fournée</th><th>Niveau</th><th>Escouade à pleine vitesse</th></tr></thead>
      <tbody>
        {#each c.cuisine.ration as r (r.id)}
          <tr>{@render vignette(photoObjet(r.id))}<td>{nomObjet(r.id)}</td><td>{Object.entries(r.fournee).map(([o, q]) => `${nombre(q ?? 0)} kg ${nomObjet(o).toLowerCase()}`).join(', ')}</td><td>{nombre(r.niveau)}</td><td>{nombre(r.km)} km</td></tr>
        {/each}
      </tbody>
    </table>
    <table>
      <thead><tr><th></th><th>Machine</th><th>Verbe</th><th>Gen.</th><th>Pertes</th><th>Temps</th><th>MW</th><th>Prix chez Agency</th></tr></thead>
      <tbody>
        {#each c.cuisine.machine as m (m.id)}
          <tr>{@render vignette(photoObjet(m.id))}<td>{nomObjet(m.id)}</td><td>{textes.jeu.cuisine.verbes[m.famille]}</td><td>{'I'.repeat(m.gen)}</td><td>{nombre(m.pertes, 1)}</td><td>{nombre(m.temps_s)} s</td><td>{nombre(m.mw, 1)}</td><td>{m.achat === undefined ? 'fournie' : `${nombre(m.achat)} TX`}</td></tr>
        {/each}
      </tbody>
    </table>
    <p class="note">
      <b>Denrées et fraîcheur</b> : les denrées de saison s’achètent avec une flotte aux fermes hydroponiques de la carte ; celles de synthèse et l’eau, chez Agency. À l’Entrepôt,
      elles périssent (temps de jeu) :
      {c.cuisine.denree.filter((d) => d.frais_j !== undefined).map((d) => `${nomObjet(d.objet).toLowerCase()} ${nombre(d.frais_j ?? 0)} j`).join(', ')} ; les plus vieilles servent d’abord, et ce qui périt devient du compost. Dans la soute d’une
      flotte, elles restent fraîches. Une flotte mange d’abord les rations les moins nourrissantes. Les rations ne se revendent pas ; Sellr reprend denrées, compost et épluchures pour presque rien.
    </p>
    <h3 id="wiki-planetes">Planètes, Métropoles et minerais exotiques</h3>
    <img class="banniere" src={IMAGES.metropole} alt="" loading="lazy" />
    <p class="note">
      {c.metropole.planete.length} planètes, chacune avec 3 Métropoles (noms différents) et 1 Capitale. Chaque planète a son minerai exotique
      (40 % de chaque roche, D282) : il se vend aux Métropoles de sa planète, {nombre(ex.chez_soi_tx, 2)} TX/kg ; on peut aussi vendre aux
      Métropoles de sa planète l’exotique des autres. Le prix de l’exotique venu d’ailleurs a un cours qui suit le stock S de la Métropole :
      {nombre(ex.ailleurs_tx, 2)} × {nombre(ex.stock_moitie_kg / 1000)} t / ({nombre(ex.stock_moitie_kg / 1000)} t + S), jamais sous
      {nombre(ex.plancher_tx, 2)} TX/kg ; chaque Métropole en écoule {pourcent(ex.ecoulement_pct_h)} par heure (D287). Le stock est commun à tous
      les colons. Un vendeur venu d’une autre planète se pose à un point tiré au hasard sur la planète, puis vole jusqu’à la
      Métropole (D852).
    </p>
    <p class="note">
      <b>Détection des étrangers</b> (D326, D844, D851, D852) : les Superviseurs voient à {nombre(c.flottes.combat.sabotage.rayon_u / 10)} km, mais
      seulement en ligne de vue depuis leur antenne : les montagnes cachent ce qui est derrière elles (sur 15 km au plus) ; une flotte
      aérienne vole à 3 000 m, plus haut au-dessus des sommets, et se cache moins qu’une flotte au sol. Une flotte d’une autre planète
      qu’un Superviseur en service a en vue a une chance d’être repérée, tirée une fois par Superviseur et par passage, selon le
      <b>Travaux</b> (D1427) : un projet de région financé demande {nombre(c.chantiers.travaux_s / 3600)} h réelles de travaux avant de prendre effet ; on finance le suivant après.
      <b>Radar</b> du Superviseur (D936) : la planète est divisée en <b>régions</b>, une par Superviseur (D1138) ; une base ou un bastion est de la région du
      Superviseur le plus proche. Le Radar de tous les Superviseurs d’une région part du niveau
      {c.flottes.combat.sabotage.radar_depart} ({pourcent(c.flottes.combat.sabotage.reperage_pct)}) ; chaque projet « Radars des Superviseurs » financé
      à la Capitale pour cette région le monte de {c.flottes.combat.sabotage.radar_par_projet} niveaux, jusqu’au niveau
      {c.flottes.combat.sabotage.radar_max} ({pourcent(c.flottes.combat.sabotage.reperage_max_pct)} : il reste toujours une chance d’échapper). Le
      Radar de la région de la base donne aussi la détection de l’exotique au retour des flottes (D601). Repérée, elle est signalée : le sonar la montre et on peut l’intercepter ; un pillard caché ne s’intercepte
      pas. Après un saut, la flotte se pose à un point tiré au hasard sur la planète (D852) : posée, personne ne la voit ; elle n’est
      repérable qu’en volant jusqu’à la Métropole. <b>Chaque vaisseau</b> voit aussi autour de lui (D851) : de 1,5 à 3,5 km selon le type, deux fois plus avec un Sonar dans l’Atelier du véhicule (D1329, à la place de l’ancien radar de bord) ; un pillard qui passe dans ce rayon (arrêt, route, ou trajets qui se croisent, même s’il
      va plus vite) est vu, reste suivi, et s’intercepte. Aucune alerte n’est
      donnée aux habitants ; la prime sur la tête d’un pillard vient d’un délit (raid, sabotage, D673). Une flotte <b>au sol</b> dans la forêt
      dense de la saison est cachée aux radars des Superviseurs (D1010, D893). <i>Pas encore dans le jeu</i> : la flotte radar de la ligue
      Support, les tempêtes, nuages et feux (D328, D329).
    </p>
    <table>
      <thead><tr><th></th><th>Planète</th><th>Exotique</th><th>Métropoles</th></tr></thead>
      <tbody>
        {#each c.metropole.planete.filter((p) => garde(p.id, p.exotique, nomObjet(p.exotique))) as p (p.id)}
          <tr>{@render vignette(photoObjet(p.exotique))}<td>{p.id}</td><td>{nomObjet(p.exotique)}</td><td class="petit">{p.villes.map(nomVille).join(', ')}</td></tr>
        {/each}
      </tbody>
    </table>
    <table>
      <thead><tr><th>Stock de la Métropole</th>{#each [0, 5000, 10000, 20000, 40000] as s (s)}<th>{nombre(s / 1000)} t</th>{/each}</tr></thead>
      <tbody>
        <tr><td>Prix de l’exotique d’ailleurs</td>{#each [0, 5000, 10000, 20000, 40000] as s (s)}<td>{nombre(prixAilleurs(s), 2)} TX/kg</td>{/each}</tr>
      </tbody>
    </table>
    <table>
      <thead><tr><th>Métropole de Teide</th><th>Acheteur du minerai</th><th>Délai de livraison</th><th>Course</th></tr></thead>
      <tbody>
        {#each c.metropole.ville as v (v.id)}
          <tr><td>{nomVille(v.id)}</td><td>{compagnies[v.acheteur]?.nom ?? v.acheteur}</td><td>{Math.round(v.delai_s / 60)} min</td><td>{v.course_tx} TX</td></tr>
        {/each}
      </tbody>
    </table>

    <p class="note">
      <b>Systèmes</b> (D1141) : une planète accueille au plus {nombre(c.metropole.peuplement.colons_max)} colons. Les planètes vont par systèmes de
      trois ({c.metropole.peuplement.systemes.map((s) => s.map((p) => (textes.jeu.planetes as Record<string, string>)[p] ?? p).join(', ')).join(' ; ')}) ; un nouveau colon s’installe
      dans le système ouvert, sur la planète de son choix si elle n’est pas pleine, sinon sur la moins peuplée. Quand les trois
      planètes d’un système sont pleines, on bascule sur le suivant.
    </p>
    <p class="note">
      <b>Colonies abandonnées</b> (D1180) : une colonie n’est sur la planète qu’une fois la prise en main finie. Son colon n’a rien fait
      depuis {nombre(c.metropole.peuplement.abandon_s / 86400)} jours : elle est <b>abandonnée</b>. Elle ne se répare plus seule et son
      équipe de maintenance s’arrête ; la carte la signale. Un colon de la planète peut l’attaquer avec une flotte armée arrêtée dessus
      (le combat d’un raid, sans forces de sécurité) et piller son minerai ; à 0 %, elle est <b>détruite</b> : pillée, retirée de la
      planète, son emplacement libéré. Celui qui la détruit pille en plus ses <b>débris</b> (D1188 :
      {Object.entries(c.metropole.peuplement.debris_par_niveau).map(([o, kg]) => `${nombre(kg)} kg de ${nomObjet(o).toLowerCase()}`).join(' et ')} par niveau de
      la base, dans la place qui reste en soute). Quand son colon revient, il <b>choisit</b> l’emplacement libre où la réinstaller, sur la carte de la planète (D1188, D1423) ;
      elle y repart réparée, avec tout ce qu’elle avait, sauf ce qui a été pillé. D’ici là, elle ne fait rien.
    </p>

    <h3 id="wiki-carte-sol">Carte au sol : saisons, marées, barrages, forêt dense (D299, D893)</h3>
    <img class="banniere" src={fondDe('teide', 'ete', true)} alt="" loading="lazy" />
    <p class="note">
      <b>Coordonnées</b> (D1137, grille de la maquette v4) : la carte est quadrillée en cases K de 30 km, une lettre de colonne
      (A à P) et une lettre de ligne (A à J) : « K / C ». Les noms s’écrivent dans deux règles sombres, les colonnes en haut et les lignes à
      droite, au milieu de leur case (D1199, D1300, comme la maquette Planète). De près, chaque case K se divise en 10 × 10 cases de 3 km
      (« G6 »), et les règles en donnent les dixièmes. Les coordonnées sous le curseur (en haut à gauche) se précisent avec le zoom : K / C, K4 / C2, K42 / C22. Les noms des infrastructures de l’État (mines, usines…) ne s’écrivent qu’en K42 (D1191).
    </p>
    <p class="note">
      <b>Ta base et tes flottes sur la carte</b> (D1199, maquette Planète) : ta base est un rond cyan à étoile, avec un signal qui
      s’élargit autour, et sa portée de vue tracée en cercle, balayée par le radar (un tour en 10 s). Sans radar, la colonie voit à
      {nombre(c.production.perimetre.vue_u / 10)} km, et un pillard qui passe dans ce cercle a {nombre(c.production.perimetre.vue_chance_pct)} % de chance d’être vu (D1300, tiré une
      fois par pillard) ; un radar du Périmètre qui marche (D1189) porte plus loin et voit tout ce qui y passe. Chaque flotte est une flèche tournée vers où elle va (rouge à l’attaque d’une ruche, verte quand elle rentre, cyan sinon),
      avec à côté « F1 · » et le temps qui lui reste, ou « immobile ». Le cercle autour est sa zone radar : là où elle voit passer
      une flotte ennemie (le rayon de son meilleur véhicule, doublé par un Sonar, D851, D1329).
    </p>
    <p class="note">
      <b>Météo au combat</b> (D810, D1140) : un combat qui se joue dans un danger du ciel perd de la précision, pour les deux camps :
      {c.dangers.sorte.filter((g) => g.tirs_pct > 0).map((g) => `${((textes.jeu.planete.dangers as Record<string, { nom: string }>)[g.id]?.nom ?? g.id)} −${nombre(g.tirs_pct)} %`).join(', ')}. Dans plusieurs à la fois, celui qui
      gêne le plus compte. On peut attendre qu’il passe.
    </p>
    {#if c.dangers.ver}
      <p class="note">
        <b>Vers des sables</b> (D820, D1131, D1173) : sous terre, un ver ne se voit que de tout près (le sol vibre, en K42). Quand il va
        surgir derrière une de tes flottes au sol, le Canal Radio le dit {nombre(c.dangers.ver.teaser_s)} s avant, et le sol tremble autour
        d’elle sur la carte, à tous les zooms : c’est le moment de filer.
      </p>
    {/if}
    <p class="note">
      Chaque planète a <b>12 cartes de passage</b> (cartes officielles D1013) : 4 saisons, une par semaine (D632), et 3 temps de marée.
      La marée tourne sur <b>24 h, en miroir</b> : 9 h de marée haute du <b>côté A</b> de la planète (l’autre côté est bas), 3 h de
      <b>mi-marée</b>, 9 h de marée haute du <b>côté B</b>, puis 3 h de mi-marée. Un changement de saison tombe toujours avec le début
      d’une marée A (le lundi à 0 h). Les cases sont libres, lentes (×2,5 : montagne, neige, haut-fond, glace, sous-bois) ou
      infranchissables (mer profonde, haute montagne, marais, fourré du printemps) ; les flottes qui volent ignorent la carte.
    </p>
    <p class="note">
      <b>Trajets recalculés</b> : à chaque changement de marée, de saison ou de barrage, un trajet au sol en route repart, depuis le point
      atteint, sur le meilleur chemin de la nouvelle carte. S’il n’y en a plus, la flotte s’arrête au bord de l’eau, ou reste prise dans
      l’eau jusqu’au changement de marée qui libère sa case (D695 ; le remorquage la ramène à la base). Les hordes de l’Essaim n’attendent pas
      la marée : c’est elle qui leur ouvre ou leur ferme des chemins (voir « Hordes de l’Essaim », D894, D896). Pendant la prise en main, la mer reste à mi-marée.
      Un barrage qui cède <b>pendant</b> un trajet déjà lancé (D942) le fait repartir lui aussi, depuis le point atteint quand il a cédé, vers
      le même but et avec la même mission (attaque, ravitaillement de bastion, poursuite, couverture) ; sans chemin, la route est coupée
      comme par la marée. Avant, seuls les trajets lancés ensuite le contournaient.
    </p>
    <p class="note">
      <b>Barrages</b> : 3 par planète (D1004). Un barrage endommagé (D1000) le reste jusqu’à la fin de la saison : son canal et ses cours
      d’eau montent (eau basse, franchissable mais lente) et les rivières qu’ils rejoignent débordent jusqu’à la mer (fermées au printemps,
      en été et en automne, lentes en hiver quand la glace tient). Les trajets au sol roulent alors sur la carte de rupture du barrage, au
      temps de marée du moment. <i>Pas encore dans le jeu</i> : l’attaque d’un barrage par les colons d’une autre planète, avec l’objet
      spécial du marché noir (D1000).
    </p>
    <p class="note">
      <b>Forêt dense</b> : une par saison, à des endroits différents d’une saison à l’autre (D1002, D1003). Une flotte au sol qui y passe
      est cachée aux radars des Superviseurs (pas une flotte qui vole) et va <b>0,8 fois</b> moins vite (D1010, provisoire) : les trajets
      au sol en tiennent compte.
    </p>
    <p class="note">
      <b>Camp de marché noir</b> (D638, D918, D933) : un camp s’installe seulement à la marée d’équilibre, deux fois par cycle
      ({nombre(c.marche_noir.regles.chance_pct)} % de chance), à un endroit différent de la carte, sur une terre où l’on va depuis les
      Métropoles pendant cette marée, loin des villes ; il part quand la marée remonte. On le découvre en passant à moins de {nombre(c.marche_noir.regles.rayon_u / 10, 1)} km avec une
      flotte, et l’on n’y commerce qu’avec une flotte arrêtée dessus.
    </p>
    <p class="note">
      <b>Spots d’activité</b> (D636, D652, D1178) : chaque heure, la planète reçoit des événements à ramasser, {nombre(c.evenements.regles.par_colon)}
      par colon actif dans l’heure (au plus {nombre(c.evenements.regles.max_par_periode)}). Ils tombent <b>d’abord là où des colons jouent</b>
      (la carte est coupée en {c.evenements.regles.secteurs[0] * c.evenements.regles.secteurs[1]} secteurs) : être actif sur la carte rapporte.
      Sortes : {c.evenements.sorte.filter((s) => !s.planetaire).map((s) => `${(textes.jeu.planete.butins as Record<string, string>)[s.id] ?? s.id}${s.arme ? ' (flotte armée)' : ''}`).join(', ')}.
      Une fois par jour, un événement de toute la planète : {c.evenements.sorte.filter((s) => s.planetaire).map((s) => (textes.jeu.planete.butins as Record<string, string>)[s.id] ?? s.id).join(', ').toLowerCase()}.
      Le premier qui arrête une flotte dessus l’emporte. Les survivants d’un appel de détresse se déposent dans une Métropole ou à la
      Capitale ({nombre(c.evenements.regles.prime_survivant_tx)} TX chacun) ; un camp de bandits ou un nid ne se nettoie qu’avec une flotte armée. Un camp de bandits se prend par un <b>vrai combat</b> (D1186) : ses pillards sont du niveau 1 + Commandement / {c.evenements.regles.bandits_niveaux} du colon qui attaque, à la mesure de ce que sa colonie peut remporter ; perdu, la flotte garde ses dégâts et le camp reste là. D1318, D1415 : la flotte emporte <b>ce qui tient</b> dans sa soute, surcharge comprise (D1438), et son Réservoir (les objets entiers d’abord, puis le vrac), le reste est perdu ; une soute déjà pleine n’attaque pas.
    </p>

    <h3 id="wiki-commandes">Commande du jour (Capitale)</h3>
    <p class="note">
      Chaque jour à {cmd.publication_h} h (UTC), la <b>Capitale</b> de chaque planète publie chez Preum’s une <b>commande de
      {cmd.par_capitale} minerais</b>, valable {Math.round(cmd.periode_s / 3600)} h (D750, jour réel, PROVISOIRE Q-D750) : au moins un minerai
      rare, les autres de volume, jamais deux jours de suite le même. Quantité de chacun : {cmd.bases} bases × {cmd.heures} h × une ligne de
      {nombre(cmd.ligne_kg_h)} kg/h sur la roche la plus riche. Prix : {nombre(cmd.facteur_volume, 1)} × le rachat de Sellr (volume),
      {nombre(cmd.facteur_rare, 1)} × (rare). La commande se livre <b>en entier</b>, tous ses minerais dans un seul cargo jusqu’à la Capitale
      (la taxe de la vente s’applique) : le <b>premier colon</b> qui la livre la remporte, elle est ensuite fermée jusqu’à la suivante (D751).
      Le Canal Radio annonce la publication, puis la commande remportée.
    </p>
    <table>
      <thead><tr><th></th><th>Volume</th></tr></thead>
      <tbody>
        {#each cmd.volume as o (o)}<tr>{@render vignette(photoObjet(o))}<td>{nomObjet(o)}</td></tr>{/each}
      </tbody>
    </table>
    <table>
      <thead><tr><th></th><th>Rares</th></tr></thead>
      <tbody>
        {#each cmd.rares as o (o)}<tr>{@render vignette(photoObjet(o))}<td>{nomObjet(o)}</td></tr>{/each}
      </tbody>
    </table>

    <h3 id="wiki-ville">Métropole et Capitale (maquette V5, D738 à D751)</h3>
    <p class="note">
      <b>Barre du haut</b> : ce que le joueur possède. « Entrepôt » = tout ce que contient l’Entrepôt, en kg (lien vers l’Entrepôt ; « Minerai » avant D934) ; la date
      s’écrit « Automne, J32 · 08:04 ». Le <b>smartphone</b> remplace les Extensions : Playlist, Journal (le Canal radio), Tiki Bar ; Bloc-note,
      Messages, Calculs et AG sont « à venir ». Ses <b>Réglages</b> (texte, sons, conseils), les favoris et les colons tus suivent le compte sur tous les appareils. Les <b>alertes jeu fermé</b> (D1444) se demandent appareil par appareil, coupées au départ : une attaque annoncée, une flotte arrivée, rien d’autre ; sur iPhone, il faut d’abord ajouter le jeu à l’écran d’accueil. À la radio, toucher un nom permet de citer, de lire son <b>dossier public</b> (nom, grade, ligue, faits d’armes ; aussi depuis les Classements), de le faire taire ou de <b>signaler</b> son message (il arrive dans le panneau d’essai). <b>Métropole</b> : les enseignes en cartes par quartier (pendant la prise en main,
      seules celles où l’IA envoie le joueur sont montrées, D1191 ; de même pour les institutions de la Capitale). Sous le nom
      de la ville, le bouton <b>« En faire ta favorite »</b> choisit la Métropole qui s’ouvre d’un clic sur MÉTRO (D1191 ; plus de
      liste au survol) ; les autres Métropoles connues sont listées dessous. Puis le visiophone et les paniers
      par enseigne (taxe de l’Imperium : 20 % sur les ventes, 10 % sur le combustible ; ce que le joueur paie est arrondi au TX inférieur). La
      zone industrielle ne vend que la <b>Gen I</b> (robots, pompes, chaudières, turbines, tourelles) : la suite est fabriquée par la ligue
      Worker (D741). Le <b>Centre de Recyclage</b> n’enlève que les déchets ({c.recyclage.enleve.map((o) => nomObjet(o)).join(', ')}, {nombre(c.recyclage.enlevement_kg_tx, 1)} TX le kg) ;
      la ferraille se vend chez Sellr, et le contrôleur de la Capitale la compte toujours comme déchet gardé à la base (D750, D858).
      À l’inspection de la base, le contrôleur suppose {nombre(c.capitale.inspection.taux_roche, 1)} kg de déchets par kg de roche brute
      vendue et {nombre(c.capitale.inspection.taux_raffine, 2)} kg par kg de minerai raffiné ; il en tolère {nombre(c.capitale.inspection.tolerance_pct)} %
      de moins (D658, D934).
      <b>Agency</b> ne reprend rien, mais elle vend les bâtiments en kit et, depuis D1444, les pompes, chaudières et turbines Gen I, et loue ses ouvriers ; les outils et les modules sont au <b>Bazar</b> (D1176 : un outil de développement, qui met en vente des objets en attendant leurs compagnies et disparaîtra de la version finale), et l’occasion se cède au Centre de Recyclage. <b>Repair</b> facture {nombre(c.metropole.repair.tx_par_point, 2)} TX
      le point, arrondi au TX inférieur (le tutoriel laisse donc 1 TX après la réparation). Plus la base est grosse (la
      somme des niveaux de ses bâtiments), plus le point coûte et plus les travaux durent : au-delà du niveau
      {c.metropole.repair.niveaux_offerts}, +{nombre(c.metropole.repair.hausse_pct_par_niveau)} % par niveau sur le prix et sur la
      durée ({nombre(c.metropole.repair.s_par_point)} s par point pour une petite base, après le trajet de l’équipe).
      Sans personne, une fois la prise en main finie, la base se répare <b>toute seule</b> :
      {nombre(c.production.commandement.reparation_seule_pct_h)} points de dégâts par heure, soit une base à 100 % réparée en
      {nombre(100 / c.production.commandement.reparation_seule_pct_h, 1)} h. Chaque robot de l’équipe de maintenance (au Chantier) en répare
      {nombre(c.production.commandement.maintenance_pct_h)} de plus par heure, et Repair répare tout d’un coup. <b>Désinfecter</b> (D1127) : une vague qui fait tomber la base à 0 % infeste un de ses bâtiments (jamais le
      Commandement, la Centrale ni l’Entrepôt) ; la colonie, elle, ne passe jamais à l’Essaim. Le bâtiment infesté ne
      fonctionne plus ; il ne se reprend pas contre des TX : l’équipe de maintenance remet d’abord la base en état, puis le
      désinfecte, lentement : {nombre(c.production.commandement.purge_pct_h)} points par heure et par robot (D879, D880).
    </p>
    <p class="note">
      <b>Prime Support</b> (loi du Parlement, D751, D858) : le Trésor de la planète paie le montant voté (0 ou 150 TX, PROVISOIRE) au colon
      qui intercepte un pillard <b>en série</b> : 3 vols ou plus sans être arrêté, c’est-à-dire 3 primes en attente sur sa tête. Caisse trop
      courte : elle paie ce qu’elle a. L’ancienne prime à l’heure de couverture (D804) n’existe plus.
    </p>
    <p class="note">
      <b>Tiki Bar</b> : ouvert de {tiki.regles.ouvre_h} h à {tiki.regles.ferme_h} h du matin, heure de Paris (été comme hiver, D1128)
      ; hors de ces heures, offrir est refusé. Les cadeaux sont des badges décoratifs payés en TX (D751), un même cadeau à
      la même personne au plus une fois toutes les {Math.round(tiki.regles.delai_s / 3600)} h.
    </p>
    <table>
      <thead><tr><th>Cadeau du Tiki Bar</th><th>Prix</th></tr></thead>
      <tbody>
        {#each tiki.cadeau as k (k.id)}<tr><td>{cadeauxTiki[k.id]?.nom ?? k.id}</td><td>{nombre(k.prix_tx)} TX</td></tr>{/each}
      </tbody>
    </table>
    <p class="note">
      <b>PredaMillion</b> (D1101, D1102), la loterie commune à toutes les planètes, au Tiki Bar : un ticket de {tiki.predamillion.choix} numéros de 1 à
      {tiki.predamillion.numeros_max} coûte {nombre(tiki.predamillion.prix_tx)} TX, {tiki.predamillion.tickets_semaine} tickets par semaine
      au plus. {nombre(tiki.predamillion.cagnotte_pct)} % du prix vont à une cagnotte unique pour tout Preda, le reste au Trésor public de la planète du joueur. Tirage chaque lundi
      à 20 h (heure réelle), annoncé par PNN sur toutes les planètes. Les rangs ({tiki.predamillion.choix}, puis un bon numéro de
      moins à chaque rang) se partagent {tiki.predamillion.rangs_pct.map((p) => nombre(p) + ' %').join(', ')} de la cagnotte, à parts
      égales entre leurs gagnants ; la part d’un rang sans gagnant est reportée à la semaine suivante. Un ticket gagne au plus
      {nombre(tiki.predamillion.gain_max_tx)} TX (D1120) : la cagnotte n’est jamais gagnée, le reste est reporté. Le rang 1 vaut aussi le haut fait
      Légende. Les gains arrivent au prochain geste du gagnant. PROVISOIRE (Q-K193) : tous les chiffres.
    </p>
    <p class="note">
      <b>Rang</b> (D750) : le niveau du joueur est son rang, gagné en accomplissant les chapitres du jeu ; la Chambre de Commerce affiche
      « Rang 25 requis ». « Recrue », « Major », « capitaine » sont des rangs (D751). <i>Pas encore dans le jeu</i> : le rang lui-même ; l’accès à
      la Chambre suit toujours le niveau du Commandement. En attendant, le grade <b>Major</b> (raider et être raidé) s’obtient
      dès la fin de la prise en main, avec {nombre(c.flottes.combat.raid.points_major)} points de classement (D687, D878). <b>Capitale</b> (D984) : ses institutions en quatre menus. <i>Services</i> : Chambre de Commerce (les ligues),
      Floresance (les prêts), Régie des réseaux, Chantiers planétaires. <i>Service consultatif</i> : Preum’s (les missions et la
      commande du jour), Classements, Avis de recherche (les primes sur les pillards), EDG (les compétitions de la semaine, dont la
      guerre des drapeaux : à la clôture, le Trésor public de chaque planète reçoit {c.capitale.effort.gains_tx.map((x) => nombre(x)).join(', ')} TX de la
      première à la dernière, D1422). <i>Politique</i> : Parlement, Décrets et registre. <i>Bâtiments</i> : ses usines. Les kits des
      bâtiments sont chez Agency, à la Métropole.
    </p>
    <p class="note">
      <b>Raids et « train »</b> (D35, D673, D980) : une flotte armée d’un colon Major, en escale sur une autre planète, raide une
      colonie. La <b>minute du train</b> ({nombre(c.flottes.combat.raid.fenetre_s)} s) démarre au <b>premier passage</b> : d’autres
      colons (ou les mêmes, si leur flotte n’est pas à 0 %) enchaînent ; chaque passage trouve les tourelles et les gardes à l’état de la
      base, donc affaiblis par les précédents. Sous {nombre(c.flottes.combat.raid.seuil_pillage_pct)} % on pille le minerai (plus la base
      est bas et plus la flotte est en forme, plus on emporte), au plus {nombre(c.flottes.combat.raid.plafond_pillage_pct)} % du stock
      pour tout le train. Base à 0 % à la fin de la minute : les <b>forces de sécurité</b> de la planète la tiennent
      {nombre(c.flottes.combat.raid.securisee_s / 3600)} h et mettent à 0 % toute flotte qui arrive.
      <b>Débris</b> (D1426) : les véhicules de l’assaillant laissent à la base attaquée des débris de fer et de cuivre, {pourcent(100 * Object.values(c.flottes.combat.raid.debris_par_kg).reduce((n: number, q) => n + (q ?? 0), 0))} de leur masse pour 100 % d’état perdu, dans la place libre de l’Entrepôt.
      <b>Retour chargé</b> (D1135) : le pillard qui a pillé rentre à son escale, ralenti par le minerai volé ; en route, on peut
      encore lui couper la route ou l’attendre en embuscade. Mis à 0 %, il perd tout ; D1173 : le minerai volé qu’il portait va à
      l’intercepteur, dans la place libre de sa soute (le reste est perdu). Arrivé à l’escale, il peut sauter chez lui.
    </p>

    <h3 id="wiki-reseaux">Réseaux de la Capitale (D697, D860)</h3>
    <p class="note">
      La Régie des réseaux branche la Centrale à l’électricité ({nombre(c.capitale.reseau.find((r) => r.id === 'electricite')?.mw ?? 0)} MW au
      plus), à l’eau ({nombre(c.capitale.reseau.find((r) => r.id === 'eau')?.m3h ?? 0)} m³/h, partagés entre les lignes qui l’utilisent, D905) et au gaz de ville ({nombre(c.capitale.reseau.find((r) => r.id === 'gaz')?.kg_h ?? 0)} kg/h). Dans la
      salle des machines, la grande carte de chaque étage (bouton <b>Réglages</b>, ses emplacements en petites cases dessous) choisit, ligne par ligne, la source des <b>pompes</b> (la part de l’abonnement à l’eau réservée à la ligne, qui complète l’eau des pompes, D906) et des
      <b>chaudières</b> (la part du gaz de l’abonnement, brûlée avant le combustible chargé). Sans le
      réseau, la ligne revient d’elle-même au forage et au combustible chargé (D881, D882). Tarifs : {c.capitale.reseau.map((r) => `${taux(r.tx_unite)} TX le ${({ electricite: 'MWh', eau: 'm³', gaz: 'kg' } as Record<string, string>)[r.id] ?? r.id}`).join(', ')},
      plus {nombre(c.capitale.regles_reseaux.taxe_pct)} % de taxe. On paie la <b>création</b> ({nombre(c.capitale.regles_reseaux.creation_jours, 1)} jour
      de consommation maximale), le <b>renouvellement</b> chaque semaine ({nombre(c.capitale.regles_reseaux.renouvellement_pct)} % de la création)
      et la <b>consommation</b> chaque jour : on avance le plus que la base peut tirer en une journée, et le lendemain le trop-perçu est
      déduit de la nouvelle avance. Sans de quoi payer l’avance, le réseau est coupé ; à la fin de l’abonnement, le trop-perçu est rendu.
      <b>Grade</b> (D1435) : les abonnements (Régie, LePlein, contrat de transport, lignes) ne se montrent et ne se prennent qu’au grade Major
      ({nombre(c.flottes.combat.raid.points_major)} points) ; la Régie, aussi dès que la Capitale annonce la fin de son aide. Ce qui court se renouvelle toujours. <b>LePlein</b> surveille la réserve
      (la Centrale et l’Entrepôt) et livre, comme tout achat, à l’Entrepôt ou à la Cuve : la Centrale se ravitaille par le joueur ou par le module de ravitaillement d’une ligne.
      Produire soi-même revient bien moins cher, mais il faut régler et ravitailler la Centrale. Quand la Capitale ne produit pas assez pour
      tout le monde, elle <b>déleste</b> : chaque abonné ne reçoit plus qu’une part de son réseau (et ne paie que ce qu’il consomme). Un <b>Blackout</b> (D811) fait tomber ses réseaux quelques heures (les abonnés restent servis) ; la météo l’annonce au Canal Radio la veille (D1130).
      <b>Programme d’aide aux nouveaux colons</b> (D875, D876) : dès la prise en main, la Centrale se branche sur l’électricité et l’eau de
      la Capitale, sans abonnement ni facture, jusqu’au palier de points voté au Parlement à chaque saison (500, 1 000, 1 500 = Major ou
      3 000 points ; 1 500 tant que rien n’est voté). Le colon qui l’atteint est prévenu par le Canal radio ; {nombre(c.capitale.regles_reseaux.preavis_aide_s / 3600)} h plus tard, il
      paie sa consommation ou se débrouille seul, pour toujours. <b>S’abonner</b> à la Régie fait aussi quitter le programme, tout de
      suite et pour toujours (D1191). La prise en main ne fait plus prendre d’abonnement (D1419) : on apprend d’abord à faire tourner sa
      Centrale. La page Centrale montre où il en est (ses points face au palier,
      puis le temps qui reste pendant le préavis) et d’où vient le courant : ce que la Centrale produit, ce que la Capitale offre (D877).
    </p>

    <h3 id="wiki-reputation">Réputation (D1139)</h3>
    <p class="note">
      Chaque colon a des points de <b>réputation</b>, affichés dans son Dossier. Les tâches en rapportent : +{nombre(c.capitale.reputation.survivant)} par
      survivant ramené, +{nombre(c.capitale.reputation.feu)} par feu éteint, +{nombre(c.capitale.reputation.desinfection)} par structure désinfectée,
      +{nombre(c.capitale.reputation.interception)} par pillard arrêté, +{nombre(c.capitale.reputation.ravitaillement_par_t)} par tonne livrée à un bastion
      et +{nombre(c.capitale.reputation.soutien)} par combat d’une flotte en soutien d’un bastion attaqué (D1174). Chaque inscription au casier en coûte : camp de marché noir
      −{nombre(c.capitale.reputation.pertes.camp ?? 0)}, contrebande −{nombre(c.capitale.reputation.pertes.contrebande ?? 0)}, déchets non justifiés
      −{nombre(c.capitale.reputation.pertes.dechets ?? 0)}, police −{nombre(c.capitale.reputation.pertes.police ?? 0)}. Elle ne descend pas sous
      {nombre(c.capitale.reputation.plancher)}. Effacer son casier ne la rend pas.
    </p>

    <h3 id="wiki-hauts-faits">Hauts faits (badges, D641, D990)</h3>
    <p class="note">
      Un haut fait s’obtient une fois ; le Canal Radio l’annonce et le dossier les montre. <b>Automatiques</b> :
      {c.capitale.haut_fait.filter((h) => h.auto).map((h) => nomHautFait(h.id)).join(', ')} (Blabla à
      {nombre(c.capitale.badges.blabla_messages)} messages sur le Canal Radio, Anniversaire à {nombre(c.capitale.badges.anniversaire_j)} jours,
      Nocturne pour une action entre {c.capitale.badges.nocturne_de_h} h et {c.capitale.badges.nocturne_a_h} h, Général à
      {nombre(c.capitale.badges.general)} hauts faits et cadeaux reçus, Galérien pour une flotte coincée par la marée depuis
      {duree(c.capitale.badges.galerien_s)} (D994) ou à sec (D1129), Prem’s au premier colon de la planète qui met en service un type de véhicule (D1136), Vintage pour un haut fait qui ne se décerne plus). Les
      autres viennent du jeu ({c.capitale.haut_fait.filter((h) => !h.auto && !h.equipe).map((h) => nomHautFait(h.id)).join(', ')})
      ou de l’<b>équipe d’animation</b> ({c.capitale.haut_fait.filter((h) => h.equipe).length} hauts faits : {c.capitale.haut_fait.filter((h) => h.equipe).map((h) => nomHautFait(h.id)).join(', ')}).
      Au Tiki Bar, on offre {c.tiki.cadeau.map((x) => (textes.jeu.tiki_bar.cadeaux as Record<string, { nom: string }>)[x.id]?.nom ?? x.id).join(', ')}.
      Leurs images viendront de Preda.
    </p>

    <h3 id="wiki-iris">L’Iris, les mines industrielles et les fermes hydroponiques (D989, D1104)</h3>
    <p class="note">
      L’<b>Iris</b>, porte de la Capitale (pictogramme doré à lames, visible seulement de tout près, en K42) : une flotte faite
      <b>seulement de véhicules Logistique</b>, arrêtée devant, passe vers une Métropole d’une autre planète en {duree(c.capitale.iris.duree_s)}, sans voler ni carburant,
      pour {nombre(c.capitale.iris.peage_tx)} TX. Passage officiel : pas d’alerte, pas d’interception. Le Logistique ne saute pas dans
      l’hyperespace : c’est sa seule route vers les autres planètes. Retour par l’Iris depuis l’escale, péage payé dans
      la monnaie de cette planète (bureau de change).
    </p>
    <p class="note">
      Les <b>mines industrielles</b>, près de Superviseurs (un octogone noir à bloc de minerai blanc, plus petit qu’un Superviseur, visible en K42) : une flotte à
      quai sur la mine y achète leurs roches brutes, 100 kg à la fois, plus cher que leur rachat chez Sellr. Chaque roche a un stock de
      {nombre(c.capitale.mine_stock.max_kg)} kg partagé par tous les colons de la planète, qui revient de {nombre(c.capitale.mine_stock.refait_kg_h)} kg par heure (D994) :
      {c.capitale.mine.filter((m) => !m.ferme && !m.sorte).map((m) => m.article.map((a) => `${nomObjet(a.objet)} ${nombre(a.prix_tx, 1)} TX/kg`).join(', ')).join(' ; ')}.
      {#if c.capitale.mine_stock.robots}
        D1154 : ce sont les <b>robots d’État</b> de la mine qui l’extraient ({c.capitale.mine_stock.robots.robots} par mine aujourd’hui,
        {nombre(c.capitale.mine_stock.robots.robot_kg_h)} kg/h chacun). Comme des ouvriers sur un champ de minerai, ils saturent leurs postes
        ({c.capitale.mine_stock.robots.postes} par mine) : jusqu’à {c.capitale.mine_stock.robots.optimal_par_poste} robots par poste, chacun
        extrait tout son débit ; le suivant n’en extrait que {pourcent(c.capitale.mine_stock.robots.rendement_surplus * 100)}, puis plus rien
        au-delà de {c.capitale.mine_stock.robots.max_par_poste}. Ce que paient les colons va au <b>Trésor</b> de la planète, et chaque
        mouvement (extraction, achat) est inscrit au registre de l’État.
        D1157 : les mines ne livrent plus la Capitale (plus de trains de roche) ; ce qu’elles extraient ne sert qu’à la vente.
      {/if}
    </p>
    <p class="note">
      Les <b>fermes hydroponiques</b> (D1104), elles aussi près de Superviseurs (un hexagone noir à liseré vert et une pousse, visible en K42) :
      chacune vend un <b>fruit ou un légume de saison</b>, 100 kg à la fois, à une flotte à quai ; chaque saison (chaque lundi) apporte de
      nouveaux produits, et hors saison la ferme ne le vend pas. Stock de {nombre(c.capitale.ferme_stock.max_kg)} kg par produit, partagé par la planète,
      qui revient de {nombre(c.capitale.ferme_stock.refait_kg_h)} kg par heure. Sellr les rachète à la Métropole.
    </p>
    <table>
      <thead><tr><th>Ferme</th>{#each ['printemps', 'ete', 'automne', 'hiver'] as s (s)}<th>{(textes.jeu.planete.saisons as Record<string, string>)[s]}</th>{/each}</tr></thead>
      <tbody>
        {#each c.capitale.mine.filter((m) => m.ferme) as m (m.id)}
          <tr>
            <td>{(textes.jeu.planete.mines as Record<string, string>)[m.id] ?? m.id}</td>
            {#each ['printemps', 'ete', 'automne', 'hiver'] as s (s)}
              {@const a = m.article.find((x) => x.saison === s)}
              <td>{a ? `${nomObjet(a.objet)} · ${nombre(a.prix_tx, 1)} TX/kg` : '—'}</td>
            {/each}
          </tr>
        {/each}
      </tbody>
    </table>

    <h3 id="wiki-usines">Usines de la Capitale (D864)</h3>
    <div class="usines">
      {#each [{ src: BANNIERES.centrale, nom: 'Réacteur Elec' }, { src: imagePompe, nom: 'Station des eaux' }, { src: imageGaz, nom: 'Usine à gaz' }, { src: BANNIERES.raffinerie, nom: 'Raffinerie' }, { src: BANNIERES.fonderie, nom: 'Fonderie' }, { src: BANNIERES.faconneuse, nom: 'Façonneuse' }, { src: imageMunitions, nom: 'Assembleuse' }] as u (u.nom)}
        <figure><img src={u.src} alt="" loading="lazy" /><figcaption>{u.nom}</figcaption></figure>
      {/each}
    </div>
    <p class="note">
      Trois usines de la Capitale produisent pour la Régie : {c.capitale.usine.map((u) => `${u.id === 'centrale' ? 'le Réacteur Elec' : u.id === 'eaux' ? 'la Station des eaux' : 'l’Usine à gaz'} (${nombre(u.quantite_h)} ${({ electricite: 'MW', eau: 'm³ / h' } as Record<string, string>)[u.produit] ?? 'kg / h'})`).join(', ')}.
      Leur production suit l’état de la Capitale (les sabotages la réduisent). Elle sert <b>d’abord les bastions en service</b> : ses ateliers
      prennent leur électricité avant tout le monde ; <b>ensuite les abonnés</b> de la Régie. Ce qui manque se partage : c’est le délestage.
    </p>
    <p class="note">
      <b>Ses ateliers</b> (D1156, D1157) : la Capitale fabrique les munitions, le carburant et les plaques du front avec <b>les mêmes bâtiments
      qu’une colonie</b>, toutes les recherches faites (jusqu’au niveau 500) et avec les meilleures recettes. Sa <b>Foreuse</b> descend à
      plusieurs kilomètres et tire la <b>roche profonde</b> ({nombre(c.capitale.ateliers_capitale.foreuse_base_kg_h)} kg/h la ligne au niveau 1,
      +{nombre(c.capitale.ateliers_capitale.foreuse_par_niveau * 100)} % par niveau, une ligne de plus tous les
      {c.capitale.ateliers_capitale.foreuse_lignes_tous_les} niveaux) : {(c.roches.roche.find((r) => r.id === c.capitale.ateliers_capitale.roche)?.sortie ?? []).map((x) => `${pourcent(x.part * 100)} de ${nomObjet(x.objet)}`).join(', ')}.
      La <b>Raffinerie</b> en garde la ferrite, le pétrole et le charbon (le reste est vendu) et change pétrole et charbon en carburant ;
      la <b>Fonderie</b> en fait des lingots ; la <b>Façonneuse</b> des plaques (2 lingots la plaque, qui pèse donc
      {nombre(c.objets.objet.find((o) => o.id === 'plaque')?.poids_kg ?? 0)} kg) et des vis (16 au lingot) ; l’<b>Assembleuse</b> des
      munitions (1 plaque et 2 vis pour 20 kg). Ses chantiers <i>Arsenal</i> (Fonderie, Façonneuse, Assembleuse) et <i>Raffinerie</i>
      les font aller plus vite. La commande du jour livrée par les colons entre dans son stock.
    </p>
    <p class="note">
      <b>Ses choix</b> (D1157) : elle ne peut pas tout couvrir dès le départ. Chaque atelier part entre
      {nombre(c.capitale.ateliers_capitale.depart_min_pct)} et {nombre(c.capitale.ateliers_capitale.depart_max_pct)} % du besoin de ses
      bastions (tiré au sort par planète : l’une a une très bonne chaîne de munitions et peine sur les plaques, l’autre l’inverse), puis elle
      prend <b>un niveau toutes les {duree(c.capitale.ateliers_capitale.developpement_s)}</b> dans l’atelier le plus en retard, jusqu’à
      {nombre(c.capitale.ateliers_capitale.objectif_pct)} % du besoin. Elle vise <b>{nombre(c.capitale.ateliers_capitale.reserve_h)} heures de
      réserve</b> de chaque flux (sa dotation de départ). Tant qu’il lui en reste au moins {nombre(c.capitale.ateliers_capitale.reserve_min_h)} h,
      chaque envoi porte <b>{nombre(c.capitale.ateliers_capitale.marge_pct)} % de marge</b> ; quand elle manque, elle sert d’abord les
      <b>bastions les plus proches de la Capitale et des Métropoles</b> (D1190 : ils sont la fin du jeu), en entier, et les autres
      attendent ; le secteur voté par le Parlement passe devant, puis les bastions que le Gouvernement désigne. La page « Usines » de la Capitale montre chaque atelier (niveau,
      lignes, débit, besoin, niveau qu’il faudrait, productivité, courant), le prochain niveau et son stock.
    </p>
    <p class="note">
      <b>Les infrastructures</b> (D1157) : sur la carte, des mines, une raffinerie pétrolière, une usine de munitions, trois <b>Résidences</b> et l’<b>Arsenal</b>, qui vend des munitions (D1402, D1404)
      ne livrent pas la Capitale : leur <b>état</b> règle la productivité de ses ateliers. Chacune ôte
      {c.capitale.ateliers_capitale.infrastructure.map((r) => `${nomSorteInfra(r.sorte).toLowerCase()} : ${nombre(r.part_pct)} % ${r.ateliers.length ? `à ${r.ateliers.map(nomAtelier).join(', ')}` : 'à la population (à venir)'}`).join(' ; ')} (pour une infrastructure tombée),
      en proportion de ses dégâts (deux du même genre se cumulent). Toutes sont <b>fortifiées</b> (niveau {nombre(40)}, même système que les
      Superviseurs) : une flotte ennemie peut les attaquer pour déstabiliser la planète. Chacune vend ce qu’elle produit sur <b>son propre
      stock</b>, à part de celui de la Capitale. La colonne de gauche a une vignette « Infra. » : leur liste, puis la fiche de chacune.
    </p>
    <p class="note">
      <b>Dégâts et réparation</b> (D1164, D1166) : une infrastructure est abîmée par les flottes d’autres planètes, par les <b>hordes de
      l’Essaim</b> (une horde qui viserait une base frappe parfois, à la place, le Superviseur ou l’infrastructure le plus proche) et par les
      <b>événements de la planète</b> qui la couvrent ({c.capitale.ateliers_capitale.reparation.evenements.map((e) => (textes.jeu.planete.dangers as Record<string, { nom: string }>)[e]?.nom ?? e).join(', ').toLowerCase()}) :
      {nombre(c.capitale.ateliers_capitale.reparation.evenement_pct_h)} % par heure. Elle se répare comme toute structure d'État
      (<b>Chantier</b>, plus bas), avec les plaques de la Capitale ({nombre(c.capitale.ateliers_capitale.reparation.plaques_par_pct)} par point),
      qui garde {nombre(c.capitale.ateliers_capitale.reparation.garde_pct)} % de sa réserve visée pour le front ;
      un colon peut en donner de son Entrepôt depuis la fiche de l’infrastructure (posées tout de suite, autant qu’il en manque, inscrites au registre de l’État).
    </p>
    <p class="note">
      <b>Le Chantier des structures d'État</b> (D1167) : un bastion, un Superviseur, une Métropole, la Capitale et chaque infrastructure ont un
      Chantier. <b>Seule</b>, sans robot ni plaque, une structure revient à 100 % en {nombre(c.front.chantier.seule_h)} heures (le Relais énergétique d'un bastion ou le Chantier d'une ville l'accélèrent). Les <b>robots ouvriers</b> de son Chantier y ajoutent chacun {nombre(c.front.chantier.robot_pct_h, 2)} points
      par heure, en posant ses plaques : son dépôt pour un bastion, sa gare pour un Superviseur, le stock de la Capitale pour les autres.
      Chacune part avec {c.front.chantier.robots_depart} robots ; le <b>Constructeur</b> de la Capitale (D1168) en fabrique
      {nombre(c.capitale.ateliers_capitale.constructeur.robots_h, 2)} par heure au plus ({nombre(c.capitale.ateliers_capitale.constructeur.robot_plaques)} plaques et
      {nombre(c.capitale.ateliers_capitale.constructeur.robot_vis)} vis chacun) tant que sa réserve n'en a pas {nombre(c.capitale.ateliers_capitale.constructeur.reserve)}, et l'État
      les donne jusqu'à {c.capitale.ateliers_capitale.constructeur.robots_max} par Chantier, les moins pourvus d'abord : par les lots des bastions
      ({nombre(c.capitale.ateliers_capitale.constructeur.robots_par_lot)} au plus par lot), directement aux autres (inscrit au registre de l'État).
      Il fabrique aussi des <b>Réparateurs</b> (D1169) : quand une structure passe sous {nombre(c.capitale.ateliers_capitale.reparateurs.seuil_pct)} %,
      la Capitale lui envoie une flotte (au plus {c.capitale.ateliers_capitale.reparateurs.par_flotte} Réparateurs) avec des plaques en soute et le carburant
      du trajet et du travail ; sur place, chaque Réparateur travaille comme {c.capitale.ateliers_capitale.reparateurs.robots_par_vaisseau} robot ouvrier,
      pose les plaques de sa soute et brûle {nombre(c.capitale.ateliers_capitale.reparateurs.carburant_kg_h)} kg de carburant par heure. Elle repart quand
      la structure est réparée ou quand sa soute est vide, et rentre à la Capitale avec ce qui lui reste.
      <b>Civisme</b> (D1427) : les plaques qu’un colon donne ou fait poser lui valent {nombre(c.front.civisme_par_100_plaques)} points les cent, comme au front.
      <b>Un colon peut aider</b> (D1170) : il arrête sur la structure une flotte avec des Réparateurs, des plaques et du carburant
      en soute, et la met au Chantier depuis la page de la structure (« Mettre au Chantier »). Ses Réparateurs y travaillent comme
      ceux de l'État : ses plaques se posent, son carburant brûle ; elle garde {nombre(c.capitale.ateliers_capitale.reparateurs.marge_retour)} fois
      le carburant de la ligne droite jusqu'à sa base pour rentrer. Elle ne bouge plus jusqu'à la fin du travail (structure réparée,
      soute vide, plus de carburant) ou jusqu'à ce qu'il la rappelle ; ce qui reste dans sa soute lui revient alors.
      Chaque page de structure montre son Chantier : ses robots, ses vitesses, ses plaques et le temps qu'il lui faut pour revenir à 100 %.
    </p>
    <p class="note">
      <b>Acheminement</b> (D1155, D1158) : toutes les {duree(c.front.logistique.lot_toutes_s)}, la Capitale prépare un lot pour chaque bastion en service
      (munitions, carburant, plaques et tourelles, ce qui lui manque).
      Ses <b>trains d’État</b> le portent : {c.front.logistique.trains.nombre} trains par planète, chacun avec une locomotive et
      {c.ligues.train.wagons_max} wagons de {nombre(c.ligues.train.wagon_kg)} kg. Un train libre vient au quai où un lot attend, charge en
      {duree(c.front.logistique.trains.chargement_s)} tout ce qui va à la même gare (tant que ses wagons le tiennent), puis roule de gare en gare
      par la <b>route des courses</b> (le plus court chemin de tronçons d’au plus {nombre(c.ligues.lignes.portee_u)} u, par les Superviseurs
      ouverts). Il décharge à la <b>gare du bastion</b> : celle du Superviseur le plus proche. Les gares sont des <b>entrepôts de transit</b> :
      chacune tient au plus {c.front.logistique.capacite_lots} lots (à quai ou en route vers elle, selon le niveau de sa Gare) et livre le bastion de
      sa région par convoi, un lot à la fois ({duree(c.front.logistique.livraison_s)} au moins). <b>En panne</b>, une gare garde ses lots, le temps des
      réparations : le bastion qui les attend est coupé. Les dépôts des colons à une gare attendent un train de la même façon.
      Chaque chargement, passage en gare, déchargement, livraison et pillage est inscrit au <b>registre de l’État</b>.
    </p>
    <p class="note">
      <b>Ses composants</b> (D1163, D1164, D1165) : la page de la Capitale a deux onglets. <b>Services</b> rassemble ses institutions ;
      <b>Composants</b> montre ses bâtiments comme ceux d’une colonie : Centrale, Entrepôt, Foreuse, Raffinerie, Fonderie, Façonneuse,
      Assembleuse, Résidence, Caserne et Périmètre (sans Gare : ses trains partent d’elle-même). Son résumé donne son état, son courant,
      sa réserve, sa productivité et ce qui lui manque ; chaque bâtiment a sa page. Tu regardes seulement : l’État décide, tu agis par les
      lois du Parlement et en livrant ses besoins du jour. Le <b>registre de l’État</b> se lit dans l’onglet Registre de son Entrepôt,
      par la ligue <b>Logistic</b> seulement.
    </p>
    <p class="note">
      <b>Trains d’État sur la carte</b> (D1164, D1165) : sur ta planète, tu vois les trains d’État qui passent dans le champ de détection
      de ta base ({nombre(c.front.logistique.trains.detection_base_u)} u autour d’elle, × {nombre(1 + c.batiments.regles.radar_vue_base, 2)} avec un Radar installé, + {nombre(c.batiments.regles.radar_vue_par_niveau, 2)} par niveau, D1337) ou de tes véhicules, avec ce qu’ils portent.
      D1311 : tout ce qui roule ou vole sur ta planète se voit de même dans ce champ : les convois
      routiers des Métropoles, les Réparateurs de l’État, les trains, convois, flottes et cargos des autres colons. Les infrastructures se voient à tous les zooms ; une infrastructure abîmée a son liseré rouge.
    </p>

    <h3 id="wiki-distribution">Superviseurs et Bastions (D888)</h3>
    <img class="banniere" src={IMAGES.supRelais} alt="" loading="lazy" />
    <p class="note">
      Après la prise en main, deux vignettes du rail, au-dessus de la Métropole et de la Capitale, ouvrent les pages de
      distribution : <b>Superviseurs</b> ({c.carte.superviseurs.length} sur cette planète) et <b>Bastions</b> ({c.carte.bastion.length}).
      En tête, les 4 plus proches de la base, avec leur distance en km (1 u = 100 m, D831) ; puis tous, du plus proche au
      plus loin, avec des filtres (en service, endommagés, hors service ; actifs, réserve, grand nid, tombés).
    </p>
    <p class="note" id="wiki-batiments-etat">
      <b>Bâtiments d’État</b> (D891) : les Superviseurs et les bastions sont faits de bâtiments, comme une base. Chacun a un
      <b>niveau</b>, celui de sa <b>région</b> (D1138 : une région par Superviseur ; un bastion est de la région du Superviseur le plus proche ; le Port
      et les Chantier se montent ville par ville). Il part du niveau {c.flottes.combat.sabotage.radar_depart} et
      gagne {c.flottes.combat.sabotage.radar_par_projet} niveaux à chaque <b>projet</b> de la Capitale (Chantiers) dans cette
      région, que les colons financent ensemble, jusqu’au niveau {c.flottes.combat.sabotage.radar_max} : un projet améliore le
      même bâtiment de tous les bastions ou de tous les Superviseurs de la région. Le niveau donne la place (ce qu’on peut y
      charger), les effectifs et le pouvoir du bâtiment. Bastion :
      <b>Entrepôt</b> (capacité en carburant et plaques), <b>Périmètre</b> (stockage des munitions, {c.front.garnison.emplacements_par_niveau}
      emplacements de tourelles de plus par projet), <b>Relais énergétique</b> (remise en état du bastion ; D1331 : il reçoit son courant de la Capitale, qui sert les Relais de ses Métropoles, bastions, Superviseurs et infrastructures avant ses abonnés ; sous-alimenté, il répare moins vite), <b>Commandement</b>
      (opérateurs ; le renfort des colons suit leur nombre), <b>Caserne</b> (Prédaciens ; ils retiennent la pression de la couvée). <b>Gestion</b> (D1198) : un bastion est en <b>automatique</b> tant que personne ne s’en charge (ce que la Capitale envoie, tourelles, robots ouvriers, escouades, s’installe à l’arrivée). Un compte admin (ou le Gouvernement, par ses ordres) peut le <b>prendre en charge</b> comme un joueur : ce qui arrive s’installe quand même (D1406), et il range à l’Entrepôt, réinstalle ou retire lui-même les tourelles (Périmètre), les robots ouvriers (Chantier) et les escouades (Caserne). Sans geste pendant {nombre(c.front.gestion_abandon_h)} h, le bastion repasse en automatique et ce que garde son Entrepôt s’installe.
      D1301 : de même pour le Chantier des Superviseurs, des Métropoles, de la Capitale et des infrastructures : pris en charge, les
      robots ouvriers que la Capitale envoie restent à leur Entrepôt, et le gérant les installe au Chantier ou les y range ; sans geste
      pendant {nombre(c.front.gestion_abandon_h)} h, l’automatique installe l’Entrepôt.
      D1303 : une Métropole et la Capitale ont aussi leur <b>Périmètre</b> (les tourelles de leur fiche de combat) et leur <b>Caserne</b>
      ({nombre(c.front.escouades_villes.metropole ?? 0)} escouades de Prédaciens par Métropole, {nombre(c.front.escouades_villes.capitale ?? 0)} à la Capitale) ;
      leur gérant en range à l’Entrepôt ou les réinstalle, et une flotte qui sabote la ville ne trouve que ce qui est en place.
      D1304, D1305 : les escouades (d’une ville comme d’un bastion) meurent au combat, face aux hordes comme aux flottes ; une morte
      est morte : la Caserne de la Capitale en forme de nouvelles (D1306 : aussi pour remplacer les mortes des villes), qu’on envoie là où on veut (sans gérant, l’automatique remplace
      les mortes). L’Entrepôt d’une Métropole a un stock d’objets et une <b>Cuve</b> pour les liquides, chacun avec sa capacité
      ({nombre(c.front.depot_ville_kg)} et {nombre(c.front.cuve_ville_kg)} kg, plus avec le niveau de son Entrepôt) ; son gérant y fait venir un objet
      du stock de la Capitale, ou l’y renvoie. Rien n’arrive aussitôt : un train jusqu’à la gare la plus proche, puis un convoi
      routier (et l’inverse au retour).
      Superviseur (D1193) : <b>Gare de transit</b> (ses lignes : autant de trains qui roulent en même temps vers les autres
      Superviseurs), <b>Entrepôt</b> (les lots en attente d’être livrés qu’il peut garder, et ses réserves), <b>Périmètre</b> (ses
      tourelles et son radar, qui repère l’exotique d’ailleurs, D601), son <b>Chantier</b> et ses deux modules (plus de Douane, D1401 : les frais d’acheminement des dépôts
      sont au tarif de base partout) : l’<b>Émetteur</b> (le projet contre les vers, D828) et
      <b>{(textes.jeu.planetes as Record<string, string>)[c.planete] ?? c.planete} Network News</b> (D1175, sans niveau : le relais du Canal Radio et du tchat des bases
      à moins de {nombre(c.flottes.combat.sabotage.rayon_u)} u, coupé quand la tour est hors service, D817). Un clic
      sur un Superviseur ouvre sa page : ses bâtiments, les marchandises en transit chez lui, les taxes prélevées sur 24 h.
      La Capitale, chaque Métropole et chaque infrastructure ont la même <b>infrastructure</b> (D1193) : un <b>Chantier</b> (les
      réparations ; le Chantier d’une ville), un <b>Périmètre</b> (tourelles, bouclier, radar, munitions), une <b>Caserne</b> (les
      unités), un <b>Entrepôt</b> (objets et liquides) et un <b>Commandement</b> (des androïdes, pour le CPU). Ceux de la Capitale et des
      Métropoles se montent ville par ville par les chantiers de la Capitale (10 à 100) ; ceux d’une infrastructure ont un niveau fixe
      pour l’instant. Leur sous-page <b>Composants</b> les montre en lignes, comme les bâtiments d’un Superviseur (la Métropole : onglet
      à côté de ses enseignes) ; le Quai des cargos s’y ajoute pour une Métropole, les ateliers pour la Capitale.
      Capitale (D892) : chaque <b>usine</b> (le Réacteur Elec, la Station des eaux et l’Usine à gaz, ses <b>Bâtiments-Capital</b> depuis D1400, chacun avec sa page parmi ses composants ; l’Arsenal, la Raffinerie) a son niveau, le même
      pour toute la planète (un projet par niveau), qui augmente sa production (moins de délestage, plus de lots pour les
      bastions) ; ses <b>Chantier</b>, comme ceux des Métropoles, accélèrent la réparation après un sabotage (ville par ville).
      Métropoles : le <b>Quai des cargos</b> (un par Métropole) baisse les frais de port des cargos (ventes, achats,
      livraisons), en plus de ta ligue ; c’est celui de la Métropole la plus proche de ta base qui compte. <b>Essaim</b> : une couvée a ses Bâtiments-Couvée (Extracteur, Couveuse, Bassin
      génétique, Essaimoir, Frontière, D903) ; le niveau de la couvée est la somme des leurs (D1151) ; eux grandissent tout seuls, chacun à son
      tour (D1152), un niveau tous les {nombre(c.flottes.combat.palier_s / 86400)} jours chacun, sans projet de personne. Un clic sur une couvée (carte, page d’un bastion)
      ouvre sa page. Chiffres provisoires.
      <b>Gestion</b> (D1302) : une couvée est en automatique tant que personne ne s’en charge (l’Essaim choisit ses cibles et lance
      ses hordes dès qu’elles sont prêtes). Un compte admin (ou l’Esprit de l’Essaim, par ses ordres) peut la prendre en charge :
      retenir ses hordes (la horde prête attend), leur choisir une cible (un bastion, un Superviseur, une base) et une voie (au sol
      ou par les airs, si elle a les unités pour). Sans geste pendant {nombre(c.front.gestion_abandon_h)} h, elle repasse en automatique.
    </p>
    <p class="note">
      Un Superviseur montre son état (relu au serveur chaque minute), son infestation ou sa prise par l’Essaim, si la base est dans
      son rayon, et les bastions de sa région (ceux dont il est le plus proche). Un Bastion montre son rôle, son statut, son
      ravitaillement et son état ; un clic ouvre sa page.
    </p>

    <h3 id="wiki-front">Front de l’Essaim (D848, D861, D862)</h3>
    <p class="note">
      <b>Bastions</b> : {c.carte.bastion.length} sur cette planète, posés par l’outil de cartes devant les couvées
      ({c.carte.bastion.filter((b) => b.genre === 'actif').length} tiennent une couvée, {c.carte.bastion.filter((b) => b.genre === 'nid').length}
      font face au grand nid, {c.carte.bastion.filter((b) => b.genre === 'repli').length} de repli). Le serveur tient leur état pour tous les
      colons. <b>Entrepôt</b> : {nombre(c.front.carburant_kg)} kg de carburant, {nombre(c.front.plaques)} plaques ; les
      {nombre(c.front.munitions_kg)} kg de munitions sont dans le stockage de le <b>Périmètre</b> (D890). Sa page montre ses composants :
      l’Entrepôt, le Commandement (des opérateurs), le Relais énergétique, le Périmètre (comme le Périmètre d’une base : des emplacements de
      tourelles, {c.front.garnison.emplacements} au niveau 0, et les munitions) et la Caserne (des Prédaciens en armure de combat,
      une escouade de dix au combat par dizaine). Chacun a un niveau, comme les bâtiments du joueur (voir « Bâtiments d’État »). Un bastion
      brûle {nombre(c.front.carburant_kg_h)} kg / h de carburant ; ses <b>munitions</b> partent à chaque combat (D1114 : chaque tourelle qui tire en
      prend {nombre(c.front.munitions_tourelle_kg)} kg ; sans assez, une partie seulement tire). La <b>Capitale</b> lui envoie son carburant et
      les munitions qui manquent après un combat ({nombre(c.front.munitions_kg_h)} kg / h au plus) en lots, de Superviseur en Superviseur (voir
      « Usines de la Capitale »), tant que la <b>chaîne de ravitaillement</b> tient (la Capitale, le Superviseur le plus proche du bastion, et aucun
      lot coincé à un Superviseur en panne).
    </p>
    <p class="note">
      <b>Équilibre</b> (D938, D1113 : « les combats doivent se faire avec des flottes ») : un bastion ne perd rien à l'heure ;
      ce sont les <b>hordes</b> des couvées qui l'abîment, par de vrais combats. Une couvée attirée par un bastion pond ses
      hordes {nombre(c.front.hordes.cadence_bastion)} fois plus vite et y jette ses masses ({nombre(c.front.hordes.echelle_bastion, 1)} fois les unités
      de son Essaimoir, qu’elle produit {nombre(c.front.couvee.production_bastion_x, 1)} fois plus vite et prend sur son stock, D1320) ; chaque horde se bat contre le bastion (le modèle commun des structures, à son niveau), les tourelles de sa
      garnison qui ont leurs munitions et les <b>escouades de Prédaciens</b> de sa Caserne ({nombre(c.front.escouades)} sans Caserne connue,
      une par dizaine de ses Prédaciens, qui s'aguerrissent au fil des combats survécus), sans plafond : un vrai combat. À sec, sa garnison
      ne tire plus. <b>Le front décline lentement</b> (D1121, D1167) : il se répare seul de {nombre(c.front.tenue_pct_h, 2)} % / h (100 % en
      24 h sans attaque, plus vite avec son Générateur), et les robots de son <b>Chantier</b> y ajoutent leur travail tant qu'il a des plaques,
      {nombre(c.front.plaques_par_pct)} par point d'état (moins avec le Commandement) ; la Capitale lui en envoie par ses trains au plus {nombre(c.front.plaques_capitale_h, 1)} par heure. Sans aide, le premier bastion tombe
      vers le 14e jour, quand sa couvée a atteint son plus haut niveau ; chaque plaque livrée par les colons compte, mais il faut une dizaine de
      joueurs pour retarder sa chute de quelques jours. Ses escouades mortes ne reviennent que par les trains de la Capitale (D1159).
      Il n'use plus les couvées : seules les flottes des colons les abattent.
      <b>Soutien</b> (D1122) : une flotte armée d'un colon part en soutien d'un bastion, d'un Superviseur, d'une Métropole ou de la
      Capitale de sa planète (bouton « Soutenir » de sa fiche sur la carte) ; sur place, elle se bat avec la structure contre les hordes et
      les attaques des autres planètes (on l'abat avant la structure), et ses véhicules en gardent les dégâts. Un autre ordre y met fin.
      Sous {nombre(c.front.chute_pct)} % d’état, il s’apprête à tomber : les <b>replis</b> qui le couvrent entrent en service. Sur la carte, au zoom K42, un <b>anneau</b> en pointillés entoure chaque couvée tenue, de la couleur de l’état de son bastion.
    </p>
    <p class="note">
      <b>Chute</b> : un sabotage des Superviseurs par les colons d’une autre planète coupe la chaîne (le bastion puise alors tout dans son dépôt,
      qui se vide en quelques heures) ; ils peuvent aussi attaquer le bastion lui-même (un vrai combat, D1110 et D1112 : contre le bastion à son niveau et
      sa garnison). À 0 %, il n’est pas retiré de la carte : il est <b>infecté</b>. Une flotte armée le <b>nettoie</b> en gagnant un vrai combat
      contre l'infection (la horde qui l'a pris, restée en <b>garnison</b> (D1322), et son nid naissant ; s'il est tombé autrement, une horde
      de la couvée qu'il tenait ; ses véhicules gardent les dégâts, gagné ou
      perdu ; +{nombre(c.front.nettoyage_civisme)} de civisme) ; ensuite {nombre(c.front.reconstruction_plaques)} plaques le rebâtissent, et il repart à {nombre(c.front.etat_releve_pct)} % dès
      que la chaîne est remise, <b>vide</b> (D1158) : dépôt, munitions, tourelles et escouades (D1444 : sa garnison meurt avec lui), c'est aux trains de la Capitale de le remplir.
    </p>
    <p class="note">
      <b>Population et Caserne</b> (D1159, lot T5) : la <b>Résidence</b> de la Capitale loge
      {nombre(c.capitale.ateliers_capitale.population.habitants_base)} habitants (plus {nombre(c.capitale.ateliers_capitale.population.habitants_par_niveau)}
      par projet de son chantier) et en fait naître {nombre(c.capitale.ateliers_capitale.population.naissances_h)} par heure (plus
      {nombre(c.capitale.ateliers_capitale.population.naissances_par_niveau, 1)} par projet), moins quand ses <b>Résidences</b> de la carte sont abîmées (D1402 : la Résidence n’est plus un bâtiment de la Capitale).
      Elle part avec {nombre(c.capitale.ateliers_capitale.population.habitants_depart)} habitants. Sa <b>Caserne</b> forme une escouade de dix Prédaciens avec
      {nombre(c.capitale.ateliers_capitale.population.escouade_habitants)} habitants, {nombre(c.capitale.ateliers_capitale.population.escouade_munitions_kg)} kg de munitions et
      {nombre(c.capitale.ateliers_capitale.population.escouade_plaques, 2)} plaque, en {duree(c.capitale.ateliers_capitale.population.escouade_s)} sur chacune de ses
      {c.capitale.ateliers_capitale.population.caserne_lignes} lignes. Ses trains portent les escouades aux bastions (au plus
      {nombre(c.capitale.ateliers_capitale.population.escouades_par_lot)} par lot) ; la Caserne d’un bastion est son <b>casernement</b> : combien il
      en loge. Plus de reformation gratuite : une escouade morte est perdue, avec ses habitants, et <b>une Capitale sans population ne forme
      plus personne</b>.
    </p>
    <p class="note">
      <b>Le décideur de l'État et les lois du front</b> (D1161, lot T7) : sans Claude, l'État décide par règles à chaque passage. Ses
      trains servent d'abord le bastion le plus entamé, ou ceux du secteur que le Parlement a voté (<b>front prioritaire</b> : nord, est,
      sud, ouest vus de la Capitale). Quand elle manque, la Capitale sert d'abord l'atelier voté (<b>priorité de la Capitale</b> :
      munitions ; carburant, sa Raffinerie traite le pétrole et le charbon avant la roche ; plaques, elle garde celles de ses envois ;
      réparations, en plus ses trains servent les gares des Superviseurs avant les bastions ; Caserne, ses escouades avant ses
      munitions). En <b>mobilisation</b> (effort de guerre), ses ateliers prennent leur électricité avant les abonnés ; en temps
      normal, les abonnés d'abord. Chaque jour, elle publie ses <b>besoins</b> à la page des commandes : au plus
      {c.capitale.ateliers_capitale.besoins.nombre} produits de son stock sous {nombre(c.capitale.ateliers_capitale.besoins.seuil_pct)} % de
      leur réserve, les plus bas d'abord ({nombre(c.capitale.ateliers_capitale.besoins.part_pct)} % du manque). Chacun se livre en entier,
      payé comme une vente, plus une prime du Trésor : la part de sa caisse votée au <b>budget du front</b> (au plus le prix). Le
      premier colon qui le livre le remporte.
    </p>
    <p class="note">
      <b>Rien de gratuit</b> (D1158, lot T4) : au départ du serveur, chaque bastion reçoit une seule fois sa <b>dotation initiale</b>
      ({nombre(c.front.depart_pct)} % de son dépôt, et toute sa garnison), inscrite au registre de l'État. Ensuite tout vient du stock de la
      Capitale par ses trains : à chaque lot, ce qui manque à son dépôt (moins ce qui est déjà en route), au plus
      {nombre(c.front.munitions_kg_h)} kg de munitions, {nombre(c.front.carburant_kg_h)} kg de carburant et {nombre(c.front.plaques_capitale_h, 1)}
      plaques par heure, avec la marge de la Capitale quand sa réserve le permet. Il brûle tout son carburant dans son dépôt.
      Les <b>tourelles de sa garnison</b> sont un stock : l'Assembleuse de la Capitale les assemble
      ({nombre(c.capitale.ateliers_capitale.tourelle_plaques)} plaques et {nombre(c.capitale.ateliers_capitale.tourelle_vis)} vis chacune, avant ses munitions),
      ses trains en portent au plus {nombre(c.front.tourelles_par_lot)} par lot ; seules les tourelles posées tirent, et il les perd quand il tombe.
    </p>
    <p class="note">
      <b>Missions de la Capitale</b> : elle demande de ravitailler les bastions en service sous {nombre(c.front.mission_pct)} %. La prime du
      Trésor vaut {nombre(c.front.prime_valeur_pct)} % de la valeur des ressources livrées (prix de la Métropole), dans la limite de sa caisse ;
      +{nombre(c.front.civisme_par_t)} de civisme par tonne, +{nombre(c.front.civisme_par_100_plaques)} par 100 plaques. <b>Livrer</b> (depuis la vue Planète ou les missions de la Capitale ; plus depuis la page du bastion, D889) : le carburant voyage au Réservoir, et la flotte en garde {nombre(c.front.reserve_retour_kg)} kg par véhicule pour rentrer. Deux voies :
      soi-même jusqu’au bastion (la marge, le risque), ou au Superviseur le plus proche (le confort : un coût d’acheminement de
      {nombre(c.front.acheminement_tx_par_t_ku)} TX par tonne et par 1000 u de route ; le lot va de Superviseur en Superviseur comme ceux de la
      Capitale ; D1134, D1173 : la Capitale subventionne la course, le colon n’a rien à payer : elle en paie {nombre(c.front.subvention_pct)} %
      au Trésor, après la prime, dans la limite de sa caisse). <i>Pas encore dans le jeu</i> : le mucus qui avance et recule, les offensives, les commandes et
      réserves d’Alliance, le budget de la Capitale.
    </p>

    <h3 id="wiki-hordes">Hordes de l’Essaim (D896)</h3>
    <p class="note">
      <b>Le monde vit sans toi</b> (D1194) : toutes les 10 minutes, chaque planète habitée avance, même si aucun colon n’est connecté :
      ses bastions consomment, les trains de la Capitale partent et arrivent, ses ateliers produisent, les couvées pondent et les hordes
      marchent. Rien n’y est pris ni donné à ta base : tu retrouves seulement le front tel qu’il a vécu.
    </p>
    <p class="note">
      <b>Les deux camps ont un chef</b> (D1177, D1179) : chaque planète a un Esprit de l’Essaim et un Gouvernement. Chacun reçoit son
      rapport (l’Esprit ne voit des colons que des tranches et des comptes par région, jamais un nom) et peut donner des ordres bornés,
      pour un jour : l’Esprit désigne un <b>front principal</b> (les couvées attirées par ce bastion pondent encore
      {nombre(c.front.hordes.cadence_front)} fois plus vite), vise plus ou moins les Superviseurs et envoie plus ou moins de hordes par les
      airs (de ×0 à ×2) ; le Gouvernement choisit les bastions que la Capitale sert d’abord (après le secteur voté par le Parlement : les
      colons gardent le dernier mot) et publie des <b>bulletins</b> au Canal Radio (un par heure au plus). Sans ordre, les règles jouent.
      Ni l’un ni l’autre ne touche aux combats, à la taille des hordes, ni à l’argent des colons.
    </p>
    <p class="note">
      <b>Mener le Gouvernement</b> (D1405) : un compte peut mener le Gouvernement d’une planète (variable <code>COMPTES_GOUVERNEMENT</code> du
      serveur, valable en production ; hors production, les comptes d’administration aussi). Une vignette « Gouvernement » s’ajoute alors
      dans sa colonne : la page montre tout le rapport (les alertes d’abord : bastions à sec sous 12 h, tombés, structures prises ou
      menacées ; le Trésor, les trains, les hordes vues, le bilan de 24 h, le stock de la Capitale, les lois) et pose les ordres : jusqu’à
      5 bastions servis d’abord, un bulletin, de 6 h à 3 jours, avec les mêmes bornes que les ordres de Claude. Il ne voit ni le rapport
      ni les ordres de l’Esprit. D1406 : il règle aussi le <b>seuil</b> sous lequel la Capitale envoie ses Réparateurs (de 50 à 95 %, 80 % sans
      réglage) et la <b>réserve</b> que vise sa chaîne (de 12 à 96 h, 48 h sans réglage) ; la page montre toute la flotte des trains d’État et
      signale une structure tenue à la main sans geste depuis 8 h. Ce que la Capitale envoie à une structure tenue à la main s’installe
      désormais quand même : son Dépôt ne garde que ce que le gérant y range. D1407 : il fait aussi, sur la planète de sa base, les gestes
      d’un compte admin sur les bastions et les structures (Périmètre, Chantier, Caserne, transferts vers une Métropole), et voit leurs
      vignettes dans sa colonne ; les couvées restent aux comptes admin. D1412 : qui mène plusieurs planètes en choisit une en haut de
      la page, et y fait aussi ses gestes (« Gérer à la main »), même sans y avoir de base.
    </p>
    <p class="note">
      <b>Numéros</b> (D934) : les couvées de la carte gardent leur numéro ; celles nées d’un nid ou d’une invasion prennent les numéros
      suivants, dans l’ordre de leur naissance (« Couvée 12 »).
      <b>Production</b> (D902, D903) : une couvée a ses Bâtiments-Couvée, comme une base. Pas de Cœur : chaque bâtiment a sa barre de
      fonctionnement et sa barre de dégâts, et la couvée a les siennes (leur moyenne). Ses dégâts se répartissent sur ses bâtiments, la
      Frontière, devant, en prenant deux fois plus ; un bâtiment abîmé fonctionne d’autant moins. Son <b>Extracteur</b> produit la biomasse
      ({nombre(c.front.couvee.biomasse_base_h, 1)} par heure au niveau 1, {nombre(c.front.couvee.biomasse_par_niveau_h, 1)} de plus à chaque niveau).
      Sa <b>Couveuse</b> (comme l’Excavation) a des
      reines à la place des robots : {c.front.couvee.reines_base} place au niveau 1, {c.front.couvee.reines_par_niveau} de plus à chaque niveau.
      Chaque reine est de l’Essaim de sa couvée (reine de Teide, d’Aliare…) et pond ses larves ; elle prend une génération tous les
      {dureeJeuReel(c.front.couvee.generation_s)} et pond plus à chaque génération ({c.front.couvee.larves_h.map((x) => nombre(x, 2)).join(' · ')} larves par heure ;
      génération II au plus pendant le développement). Son <b>Bassin génétique</b> consomme une larve et
      {nombre(c.front.couvee.biomasse_par_unite)} de biomasse par unité, au plus {nombre(c.front.couvee.bassin_base_h, 1)} unité par heure au niveau 1
      ({nombre(c.front.couvee.bassin_par_niveau_h, 1)} de plus à chaque niveau) : il va au rythme du plus lent des trois.
      Son <b>Essaimoir</b> (comme le Spatioport) dit combien de hordes elle a en marche en même temps ({c.front.couvee.hordes_base}, une de plus tous les
      {c.front.couvee.hordes_tous_les} niveaux) et combien d’unités dans chacune ({c.front.couvee.unites_base} au niveau 1, {c.front.couvee.unites_par_niveau} de plus à
      chaque niveau) : une horde part quand le Bassin génétique l’a faite. Sa <b>Frontière</b> (comme le Périmètre) la défend contre les flottes :
      ses Aiguillons visent ce qui roule, ses Sporuleurs ce qui vole (un de chaque de plus à chaque niveau), ceux encore debout selon ses dégâts,
      avec ses gardes. D1109 : ce sont des tourelles du <b>système terran</b>, Fortifiées : chacune a une famille (son type d'attaque :
      {c.front.couvee.tourelles.familles.join(', ')} ; le Siège ne vise pas l'air) et une génération (II dès le niveau
      {c.front.couvee.tourelles.generation_ii_niveau} ; puissance {c.front.couvee.tourelles.puissance.map((p) => nombre(p)).join(' puis ')}).
      Chaque couvée a son mélange de familles, visible sur sa page (survol de la Frontière) : à repérer avant d'attaquer.
      Prête, la horde part vers sa cible, et toute la planète la voit marcher sur la carte (couche Essaim), avec son chemin restant :
      la tête de bête dans son disque à pointes (D720), la pointe vers où elle marche, son nom et son nombre d’unités dessous. Le
      cercle rouge autour est la zone qu’elle couvre (D1300) : la place au sol de ses unités, selon leur classe
      ({Object.entries(c.front.hordes.emprise_u2).map(([k, v]) => `${k} ${nombre(v ?? 0)} u²`).join(', ')}), au moins {nombre(c.front.hordes.rayon_min_u / 10)} km de rayon ;
      plus pâle pour une horde aérienne. <b>La croiser</b> (D1420) : une horde terrestre qui passe sur une flotte au sol
      (à moins de {nombre(c.front.hordes.contact_u * 100)} m), arrêtée ou en route, l’attaque avec {nombre(c.front.hordes.attaque_pct)} % de chances, une seule fois. À côté
      de son chemin, même dans le cercle rouge, elle ne fait rien ; en vol non plus. Un vrai combat, avec son replay ; ses unités
      mortes manquent à sa cible. <b>Biomasse</b> (D1426) : chaque bête tuée en laisse de {nombre(c.front.hordes.biomasse_kg.kamikaze ?? 0, 1)} à {nombre(c.front.hordes.biomasse_kg.ruche ?? 0)} kg selon sa classe, dans la place libre de la flotte victorieuse, ou de l’Entrepôt quand la horde attaque la base.
      <b>Lui couper la route</b> : depuis sa fiche sur la carte, une flotte armée part l’attendre sur son
      chemin et la combat à coup sûr, horde aérienne comprise. Un <b>essaimage</b> anéanti ne refonde pas sa couvée, et aucun autre ne part avant {dureeJeuReel(c.flottes.combat.repousse_s)}.
      Une horde sur {nombre(100 / c.front.hordes.part_aerienne_pct)} environ est <b>aérienne</b> (seulement les unités volantes de la couvée,
      tout droit, {nombre(c.front.hordes.vitesse_air_u_h / 10)} km/h réels) ; les autres sont <b>terrestres</b> (les unités au sol,
      {nombre(c.front.hordes.vitesse_sol_u_h / 10)} km/h réels sur le coût des cases) et suivent les chemins de la saison, de la marée et des
      barrages, recalculés à chaque changement en route. Sans chemin au sol vers sa cible, seules les unités volantes de
      sa horde partent (D940) ; ses unités au sol restent dans son stock jusqu’à ce qu’un chemin existe (D1320). Une horde au sol qu’un barrage rompu coupe de sa cible <b>change de cible</b> : la plus proche qu’elle
      peut atteindre d’où elle est (un autre bastion en service si elle allait sur un bastion, sinon une autre base à sa portée, à sa
      mesure) ; s’il n’y en a aucune, elle passe quand même par son ancien chemin.
      Une couvée n’est <b>active</b> que si elle a de quoi attaquer : un bastion en service qui l’attire, ou une base à sa portée
      ({nombre(c.front.hordes.portee_u / 10)} km). Sinon elle est <b>inactive</b> : elle se développe très lentement, sa Couveuse pond à
      {pourcent(c.front.couvee.rythme_inactive * 100)} de son rythme (D939), pour avoir une horde prête si une de ses sœurs tombe ; elle reprend son
      plein rythme dès qu’un colon s’installe près d’elle ou qu’un bastion entre en service (D901).
    </p>
    <p class="note">
      <b>Le stock d’une couvée</b> (D1320) : rien n’apparaît de nulle part. Sa Couveuse pond les larves, son Extracteur tire la biomasse,
      son Bassin génétique en fait des unités ({nombre(c.front.couvee.biomasse_par_unite)} de biomasse et une larve chacune) qui
      attendent dans son stock (au plus {nombre(c.front.couvee.stock_max_x)} hordes de son Essaimoir). Une horde ne part qu’avec des
      unités prises sur ce stock ; celles qui meurent au combat sont perdues, celles qui restent debout rentrent à la couvée (le temps
      du chemin du retour) et repartiront avec la horde suivante. Tuer les unités d’une horde, c’est donc vider la couvée : une couvée
      qui perd ses hordes met longtemps à en refaire une. Une couvée détruite ne reprend pas ses survivantes. La page d’une couvée
      (panneau d’essai) montre son stock, ses larves, sa biomasse et ses pertes.
      <b>Tout se paie en biomasse</b> (D1321) : d’abord grandir ({pourcent(c.front.couvee.croissance_part * 100)} de ce que tire son
      Extracteur ; ce qu’elle ne peut pas payer, elle ne le grandit pas : une couvée endormie grandit environ deux fois moins vite, une
      couvée blessée moins encore), puis se soigner ({nombre(c.front.couvee.soin_pct_h, 1)} point de santé par heure au plus,
      {nombre(c.front.couvee.biomasse_par_pct, 1)} de biomasse chacun), puis refaire les tourelles de sa Frontière
      ({nombre(c.front.couvee.biomasse_par_tourelle)} de biomasse chacune), enfin ses unités. Sa <b>garde</b> est prise sur ses unités
      prêtes : ce que ta flotte tue chez elle est perdu pour elle, comme ses tourelles abattues. Rasée, elle perd tout son stock.
    </p>
    <p class="note">
      <b>Reines et essaimages</b> (D1322) : une couvée ne pond qu’avec ses reines, une par place de sa Couveuse. Seul le
      <b>grand nid</b> (la couvée de l’Essaim la plus proche du centre du nid) en fait : {nombre(c.front.couvee.reines_jour, 1)} par
      jour, {nombre(c.front.couvee.reserve_reines)} prêtes au plus, qu’il donne aux couvées de son Essaim (les plus proches d’abord).
      Sans grand nid, plus de nouvelles reines : l’Essaim s’éteint lentement. Une couvée détruite <b>ne repousse plus d’elle-même</b> :
      au plus tôt {nombre(c.flottes.combat.repousse_s / 86400)} jours après, la couvée de son Essaim la plus proche qui en a les moyens
      (au moins {nombre(c.front.couvee.essaimage_seuil_hordes + c.front.couvee.essaimage_hordes)} hordes de son Essaimoir en stock) y
      envoie un <b>essaimage</b> : une horde de {nombre(c.front.couvee.essaimage_hordes)} horde(s) d’unités, {nombre(c.front.couvee.essaimage_biomasse)}
      de biomasse et une reine du grand nid, que tu vois marcher sur la carte. Détruire la couvée qui l’envoie avant qu’il arrive
      l’arrête. Les nids des événements éclosent de la même façon : sans couvée pour les payer, ils n’éclosent pas.
    </p>
    <p class="note">
      <b>Cibles</b> : seuls les bastions à moins de {nombre(c.front.hordes.rayon_nid_u / 10)} km du grand nid sont <b>actifs</b> ; les autres
      attendent en réserve. Un bastion actif en service <b>attire</b> les attaques des couvées à moins de
      {nombre(c.front.hordes.rayon_attraction_u / 10)} km : leurs hordes marchent sur lui et lui ôtent jusqu’à
      {nombre(c.front.hordes.degats_bastion_pct)} points d’état (pour une horde de la force d’une vague du plus haut niveau ; la moitié s’il
      tient, le quart avec le renfort des colons). Attirée par un bastion, une couvée pond ses hordes
      {nombre(c.front.hordes.cadence_bastion)} fois plus vite (D938). La page du bastion montre les hordes qui marchent sur lui et les coups reçus (D898). Une couvée <b>isolée</b> attaque la base d’un colon à moins de
      {nombre(c.front.hordes.portee_u / 10)} km (une à la fois, pas pendant la prise en main) ; une base dans le rayon d’un bastion actif est
      protégée. Contre une base, la horde est <b>à sa mesure</b> : le combat est rejoué contre la base telle qu’elle
      est (tourelles, gardes, bouclier), et la horde fait {pourcent(c.front.hordes.ratio_defense * 100)} de la plus grande que sa défense tient (qui ne
      lui ôte pas plus de {nombre(c.front.hordes.degats_geres_pct)} points de dégâts ; au moins {nombre(c.front.hordes.force_min, 1)} de
      puissance). Elle devient la vague de la base : le Périmètre dit la chance de la repousser, et Open Security ce qu’un contrat y change (D1437) ; détruire sa
      couvée avant l’arrivée l’arrête. <b>Priorités</b> (D938) : les bastions d’abord, puis les bases des colons, et très rarement les
      Superviseurs : une horde sur {nombre(100 / c.front.hordes.superviseur_pct)} environ qui viserait une base frappe plutôt le Superviseur le plus
      proche à portée de sa couvée ; elle lui ôte jusqu’à {nombre(c.front.hordes.degats_superviseur_pct)} points d’état (horde du plus haut
      niveau), qu’il répare ensuite comme après un sabotage.
    </p>

    <h3 id="wiki-essaims">Essaims et colonisation (D847)</h3>
    <table>
      <thead><tr><th></th><th>Essaim</th><th>Planète d’origine</th></tr></thead>
      <tbody>
        {#each c.front.essaims.liste as e (e.id)}
          <tr><td class="vig"><span class="pastille" style:background={e.couleur}></span></td><td>{e.nom}</td><td>{planetesNoms[e.planete] ?? e.planete}</td></tr>
        {/each}
      </tbody>
    </table>
    <p class="note">
      <b>Prise des structures</b> : l’Essaim ne détruit pas les Superviseurs, les Métropoles ni la Capitale, il les <b>prend</b>. Chacune est
      gardée par le bastion le plus proche ; quand ce bastion est infecté, elle est <b>menacée</b>, et au bout de {duree(c.front.essaims.prise_s)}
      elle est prise : hors service (plus de tchat ni d’infos dans sa région, plus de relais pour les lots, plus de chantiers pour la Capitale). Une
      structure prise menace à son tour celles à moins de {nombre(c.front.essaims.contagion_u)} u, de proche en proche. Dès que le bastion qui la
      garde est nettoyé, la contagion qui en partait s’éteint et ses structures sont <b>reprises</b>. Sur la carte, un anneau pointillé aux
      couleurs de l’Essaim les entoure ; PNN annonce chaque prise et chaque reprise.
    </p>
    <p class="note">
      <b>Colonisation totale, la seule mauvaise fin</b> : tous les bastions infectés et toutes les structures prises, la planète est
      <b>perdue</b>. Ses colons ne peuvent plus jouer : la partie est perdue pour eux, les purificateurs de l’Impératrice viennent la détruire.
      Son Essaim débarque alors sur chacune des autres planètes ({c.front.essaims.invasion_couvees} couvées, à
      {nombre(c.front.essaims.invasion_ecart_u)} u d’une couvée locale) : elles sont prises sur ses stocks (D1322 :
      {pourcent(c.front.essaims.invasion_part * 100)} de ses unités, partagées entre elles, et une reine chacune) ; sans reine, pas d’invasion.
    </p>
    <p class="note">
      <b>Plusieurs Essaims sur une planète</b> : deux couvées d’Essaims différents à moins de {nombre(c.front.essaims.rivalite_u)} u se combattent ;
      chacune ôte {nombre(c.front.essaims.rivalite_h * 100, 1)} % de santé par heure à l’autre. Une couvée venue d’ailleurs porte les couleurs de
      son Essaim. <i>Chiffres provisoires</i> (Q-K117).
    </p>

    <h3 id="wiki-munitions">Munitions des tourelles (D862)</h3>
    <p class="note">
      Toutes les tourelles tirent des munitions de leur famille : {c.flottes.tourelles.famille.map((f) => nomObjet(`munitions_${f.id}`)).join(', ')}.
      Une tourelle en prend {nombre(c.flottes.tourelles.munitions_kg)} kg par combat, dans le stockage du <b>Périmètre</b> (D1435 : celles de l’Entrepôt ne servent pas ; un bouton du Périmètre y charge
      tout ce que l’Entrepôt en a) ou dans la soute de sa flotte (véhicule) ; sans, elle ne tire pas. Les <b>Workers</b> les fabriquent à la Façonneuse (recettes réservées à leur ligue) ; Defense Steel en
      vend aussi à la Métropole, plus cher ({nombre(c.flottes.tourelles.munitions_achat, 1)} TX / kg). Les tourelles Gen 0 trouvées à l’arrivée ont encore
      {nombre(c.depart.arrivee.munitions_magique_kg)} kg de M-Magique. Les munitions des bastions (« Munitions ») se fabriquent aussi chez les Workers.
    </p>

    <h3 id="wiki-tchat">Signal du tchat (D1434)</h3>
    <p class="note">
      Un nouveau message du tchat (planète ou ligue) met un point rouge sur l’icône de l’onglet du navigateur, leur nombre devant son titre, et joue le son « message » au volume des
      effets, même si le jeu est dans un onglet caché. Ouvrir le Canal Radio vaut lecture. Le jeu relit le tchat toutes les 45 s (10 s canal ouvert).
    </p>
    <h3 id="wiki-missions">Missions ({c.missions.mission.length})</h3>
    <table>
      <thead><tr><th>Id</th><th>Niveau</th><th>Prime</th><th>Charge</th><th>Charbon</th></tr></thead>
      <tbody>
        {#each c.missions.mission.filter((m) => garde(m.id)) as m (m.id)}
          <tr><td class="id">{m.id}</td><td>{m.niveau}</td><td>{nombre(m.prime_tx)} TX</td><td>{nombre(m.poids_kg)} kg</td><td>{nombre(m.charbon_kg)} kg</td></tr>
        {/each}
      </tbody>
    </table>

    <h3 id="wiki-refus">Codes de refus</h3>
    <table>
      <thead><tr><th>Code</th><th>Message au joueur</th></tr></thead>
      <tbody>
        {#each Object.entries(refus).filter(([k, v]) => garde(k, v)) as [code, message] (code)}
          <tr><td class="id">{code}</td><td>{message}</td></tr>
        {/each}
      </tbody>
    </table>
  {/if}
</section>

<style>
  .wiki {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 18px 20px 40px;
    background: rgba(4, 10, 22, 0.86);
    border: 1px solid rgba(120, 190, 255, 0.16);
    color: #c9dbef;
  }
  h2 {
    font-size: 28px;
    letter-spacing: 4px;
  }
  h3 {
    margin-top: 14px;
    padding-top: 10px;
    border-top: 1px solid rgba(120, 190, 255, 0.16);
    font: 700 14px var(--titre);
    letter-spacing: 3px;
    color: #9fdcff;
    text-transform: uppercase;
    scroll-margin-top: 12px;
  }
  .lab {
    font: 700 10px var(--titre);
    letter-spacing: 2px;
    color: #ffb547;
    text-transform: uppercase;
  }
  .outils {
    position: sticky;
    top: 0;
    z-index: 1;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 14px;
    padding: 8px 0;
    background: rgba(4, 10, 22, 0.96);
  }
  nav {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 12px;
    font-size: 12px;
  }
  nav a {
    color: #7fe8ff;
  }
  input {
    min-height: 32px;
    min-width: 220px;
    padding: 0 10px;
    border: 1px solid rgba(120, 190, 255, 0.3);
    background: #07111f;
    color: #e8f3ff;
  }
  table {
    display: block;
    max-width: 100%;
    overflow-x: auto;
    border-collapse: collapse;
    font-size: 12px;
  }
  th,
  td {
    padding: 5px 10px 5px 0;
    border-bottom: 1px solid rgba(120, 190, 255, 0.08);
    text-align: left;
    vertical-align: top;
  }
  th {
    font: 700 10px var(--titre);
    letter-spacing: 1.5px;
    color: #6f88ad;
    text-transform: uppercase;
    white-space: nowrap;
  }
  td {
    color: #e8f3ff;
  }
  .ordre {
    font-style: italic;
    color: #e6cf94;
  }
  .id {
    font-family: var(--mono);
    color: #9fdcff;
    white-space: nowrap;
  }
  .petit {
    font-size: 11px;
    color: #c9dbef;
  }
  .wa {
    color: #ffb547;
  }
  .vig {
    width: 44px;
    padding-right: 8px;
  }
  /* D847 : la couleur d'un Essaim, celle de ses couvées sur la carte. */
  .pastille {
    display: block;
    width: 22px;
    height: 22px;
    margin: auto;
    border-radius: 50%;
    border: 2px solid rgba(10, 4, 12, 0.9);
    box-shadow: 0 0 0 1px rgba(255, 255, 255, 0.25);
  }
  .vig img {
    display: block;
    width: 40px;
    height: 40px;
    object-fit: cover;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: #07111f;
  }
  .banniere {
    width: 100%;
    max-width: 720px;
    height: 140px;
    object-fit: cover;
    border: 1px solid rgba(120, 190, 255, 0.16);
  }
  .attentes {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(110px, 1fr));
    gap: 4px 10px;
    margin: 6px 0 12px;
    font-size: 12px;
    color: #c8d6e8;
  }
  .attentes b {
    display: inline-block;
    min-width: 22px;
    color: #6fd3ff;
  }
  /* D864 : les cinq usines de la Capitale, en vignettes. */
  .usines {
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    gap: 10px;
    margin: 6px 0 10px;
  }
  .usines figure {
    margin: 0;
  }
  .usines img {
    width: 100%;
    height: 90px;
    object-fit: cover;
    filter: saturate(0.75) brightness(0.85);
  }
  .usines figcaption {
    font-size: 12px;
    color: #b4cde6;
  }
  tr.groupe th {
    padding-top: 14px;
    color: #9fdcff;
    font: 700 11px var(--titre);
    letter-spacing: 1.5px;
    text-align: left;
    text-transform: uppercase;
  }
  .humour {
    font-style: italic;
    color: #b9c9dc;
  }
  .pastille {
    display: inline-block;
    width: 8px;
    height: 8px;
    margin-right: 6px;
    border-radius: 50%;
  }
</style>
