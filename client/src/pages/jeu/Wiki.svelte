<script lang="ts">
  // Le wiki technique (D549) : tout ce qui est dans le jeu, lu dans ses données (le catalogue du
  // moteur, les textes). Rien n'est recopié à la main : chaque version du jeu met la page à jour.
  // D840 : rangé comme Jonathan décrit le jeu (Bâtiments-Colonie, Bâtiments-Véhicule, composants et leurs objets) ;
  // ce que le jeu ne fait pas encore est dit « pas encore dans le jeu ».
  // Réservé à l'administration : hors production seulement, en attendant les rôles.
  // Chaque ligne porte son illustration quand le jeu en a une (les mêmes images que dans la base).
  import { jeu, nomObjet } from '../../lib/base.svelte';
  import { session } from '../../lib/etat.svelte';
  import { dureeJeuReel, nombre, pourcent } from '../../lib/format';
  import { BANNIERES, IMAGES, photoObjet } from '../../lib/images';
  import type { IdBatiment } from '../../types/IdBatiment';
  import textes from '../../textes/fr.json';
  import type { Roche } from '../../types/Roche';

  const t = textes.jeu.wiki;
  const c = jeu.catalogue!;
  const noms: Record<string, { nom: string; role?: string }> = textes.jeu.batiments;
  const categories: Record<string, string> = textes.jeu.categories;
  const compagnies: Record<string, { nom: string }> = textes.jeu.compagnies;
  const refus: Record<string, string> = textes.jeu.refus;
  const classes: Record<string, string> = textes.jeu.classes_vaisseaux;
  const variantes: Record<string, { terre?: string; air?: string }> = textes.jeu.variantes_vaisseaux;
  /** Ce que chaque Bâtiment-Colonie accueille (Jonathan, 08/12). */
  const accueille: Record<string, string> = textes.jeu.wiki.accueille;
  const effets: Record<string, string> = { ...textes.jeu.outils, ...textes.jeu.wiki.effets_modules };

  const permis = $derived(session.infos !== null && session.infos?.environnement !== 'prod');
  let filtre = $state('');
  const cherche = $derived(filtre.trim().toLowerCase());
  /** Une ligne de tableau reste visible si elle contient le texte cherché. */
  const garde = (...morceaux: (string | number | undefined)[]) =>
    cherche === '' || morceaux.join(' ').toLowerCase().includes(cherche);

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
  const valeurSousSol = c.roches.roche.reduce((s, r) => s + (r.sous_sol / totalSousSol) * valeur(r), 0);

  // --- Exotique (D287) et commandes (D289) -------------------------------------------------------------
  const ex = c.metropole.exotique;
  /** Le prix d'ailleurs pour un stock donné : a × k / (k + S), jamais sous le plancher. */
  const prixAilleurs = (stock: number) => Math.max(ex.plancher_tx, (ex.ailleurs_tx * ex.stock_moitie_kg) / (ex.stock_moitie_kg + stock));
  const cmd = c.metropole.commandes;
  const nomVille = (id: string) => textes.jeu.villes[id as keyof typeof textes.jeu.villes]?.nom ?? id;

  const SECTIONS = [
    ['batiments', 'Bâtiments-Colonie'],
    ['vehicules', 'Bâtiments-Véhicule'],
    ['composants', 'Composants de véhicule'],
    ['objets', 'Objets'],
    ['roches', 'Roches brutes'],
    ['mine', 'Centre d’exploitation minière'],
    ['raffinerie', 'Raffinerie et transformation'],
    ['planetes', 'Planètes et exotiques'],
    ['commandes', 'Commandes du lundi'],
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

    <h3 id="wiki-batiments">Bâtiments-Colonie</h3>
    <p class="note">
      La base d’un colon. Chaque bâtiment accueille une sorte d’objets (colonne « Accueille »). Coût d’amélioration : base_tx × croissance
      par niveau ; recharge en minutes × niveau. CPU : 1 par tranche de {c.batiments.regles.cpu_tranche_niveaux} niveaux. Rétrograder rend
      {pourcent(c.batiments.regles.part_retrogradation * 100)}. Les autres familles de bâtiments (Capitale, Métropole, Superviseur, Forts, Ligue)
      seront décrites plus tard.
    </p>
    <table>
      <thead><tr><th></th><th>Bâtiment</th><th>Accueille</th><th>Rôle</th><th>MW (niv 0)</th><th>TX de base</th><th>Recharge</th><th>Stockage</th></tr></thead>
      <tbody>
        {#each c.batiments.batiment.filter((b) => garde(b.id, noms[b.id]?.nom, accueille[b.id])) as b (b.id)}
          <tr>
            {@render vignette(BANNIERES[b.id as IdBatiment])}
            <td>{noms[b.id]?.nom ?? b.id}<br /><span class="id">{b.id}</span></td><td>{accueille[b.id] ?? '—'}</td>
            <td>{noms[b.id]?.role ?? b.role}</td><td>{nombre(b.c0_mw, 1)}</td><td>{nombre(b.base_tx)}</td>
            <td>{nombre(b.recharge, 1)}</td><td>{b.stockage_kg > 0 ? `${nombre(b.stockage_kg)} kg` : '—'}</td>
          </tr>
        {/each}
      </tbody>
    </table>
    <p class="note">
      <b>Modules</b> : économiseur, refroidisseur, régulateur… s’ajoutent à certains Bâtiments-Colonie et Bâtiments-Véhicule. Dans le jeu
      aujourd’hui : les outils de la Centrale et les modules de bâtiment ci-dessous ; <i>pas encore sur les véhicules</i>.
    </p>
    <table>
      <thead><tr><th></th><th>Module</th><th>Sorte</th><th>Effet</th></tr></thead>
      <tbody>
        {#each c.objets.objet.filter((o) => (o.categorie === 'outil' || o.categorie === 'module') && garde(o.id, nomObjet(o.id))) as o (o.id)}
          <tr>{@render vignette(photoObjet(o.id))}<td>{nomObjet(o.id)}</td><td>{categories[o.categorie] ?? o.categorie}</td><td class="petit">{effets[o.id] ?? '—'}</td></tr>
        {/each}
      </tbody>
    </table>

    <h3 id="wiki-vehicules">Bâtiments-Véhicule</h3>
    <p class="note">
      Un véhicule est une <b>structure</b> d’un type défini (Maraudeur, Chasseur…), chacun avec ses caractéristiques (les Stockeurs ont une
      grosse soute, les Intercepteurs sont rapides…). Ce sont les <b>composants</b> qu’on y installe qui décident s’il est <b>terrestre</b>
      (un Moteur) ou <b>aérien</b> (un Propulseur) (D840). Exemple : une structure Cargo (Stockeur) avec un Moteur est un <b>Camion</b>, avec
      un Propulseur un <b>X38</b>. La vitesse est celle du type, sur terre ou dans les airs : aucun composant ne la donne. Une flotte roule ou
      vole, jamais les deux, sauf des terrestres embarqués dans des aériens qui ont la place.
    </p>
    <table>
      <thead><tr><th></th><th>Type</th><th>Classe</th><th>Terrestre</th><th>Aérien</th><th>Vitesse sol / air</th><th>Soute</th><th>Blindage</th><th>Embarque</th></tr></thead>
      <tbody>
        {#each c.flottes.vaisseau.filter((v) => garde(v.id, nomObjet(v.id), classes[v.id])) as v (v.id)}
          <tr>
            {@render vignette(photoObjet(v.id))}
            <td>{nomObjet(v.id)}<br /><span class="id">{v.id}</span></td><td class="petit">{classes[v.id] ?? '—'}</td>
            <td>{variantes[v.id]?.terre ?? `${nomObjet(v.id)} terrestre`}</td><td>{variantes[v.id]?.air ?? `${nomObjet(v.id)} aérien`}</td>
            <td>{nombre(v.vitesse_terre_kmh)} / {nombre(v.vitesse_air_kmh)} km/h</td><td>{nombre(v.soute_kg)} kg</td><td>{nombre(v.blindage)}</td>
            <td>{v.transporte || '—'}</td>
          </tr>
        {/each}
      </tbody>
    </table>
    <p class="note">
      Les neuf types : Maraudeur, Chasseur, Intercepteur (le Buggy), Bombardier, Porte-vaisseaux, Furtif, Stockeur (le Cargo), Ravitailleur,
      Logistique. Le Buggy de la prise en main reste terrestre (un Moteur). <i>Pas encore dans le jeu</i> : un Intercepteur à acheter à part
      du Buggy, et les noms des versions terrestres et aériennes autres que Camion et X38.
    </p>

    <h3 id="wiki-composants">Composants de véhicule</h3>
    <p class="note">
      Chaque composant accueille un objet qui le fait marcher. <b>Communs</b> : Navigation (un objet CPU : IA de bord, Graham, Charly,
      Androïde Gen I…), Générateur (un objet MW : Cellule d’énergie), Poste de combat (une tourelle), Radar (un Radar). <b>Aérien</b> :
      Propulseur (Moteur A8). <b>Terrestre</b> : Moteur (Moteur M4). Un véhicule a un seul Moteur ou Propulseur. Amélioration d’un composant
      ou de la soute : {nombre(c.flottes.regles.amelioration_tx)} TX × {nombre(c.flottes.regles.croissance_cout, 2)}^(niveau − 1), stockage ×
      {nombre(c.flottes.regles.croissance_stockage, 2)} par niveau, niveau {c.flottes.regles.niveau_max} au plus.
    </p>
    <table>
      <thead><tr><th></th><th>Composant</th><th>Groupe</th><th>Indispensable</th><th>Prend</th><th>Stockage</th><th>Accueille</th></tr></thead>
      <tbody>
        {#each c.flottes.equipement.filter((e) => garde(e.id, nomObjet(e.id))) as e (e.id)}
          <tr>
            {@render vignette(photoObjet(e.id))}
            <td>{nomObjet(e.id)}<br /><span class="id">{e.id}</span></td>
            <td>{e.propulsion === 'air' ? 'Aérien' : e.propulsion === 'terre' ? 'Terrestre' : 'Commun'}</td>
            <td>{e.requis ? 'oui' : e.propulsion ? 'oui (Moteur ou Propulseur)' : 'non'}</td>
            <td>{[e.cpu ? `${e.cpu} CPU` : '', e.mw ? `${nombre(e.mw, 1)} MW` : ''].filter(Boolean).join(' · ') || '—'}</td>
            <td>{nombre(e.stockage_kg)} kg</td><td class="petit">{e.accepte.map(nomObjet).join(', ') || '—'}</td>
          </tr>
        {/each}
      </tbody>
    </table>
    <p class="note">
      Tourelles : il en existe à <b>UV fort</b> (contre le Zerg), <b>aériennes</b> et <b>terrestres</b>. <i>Pas encore dans le jeu</i> : le
      Poste de combat ne prend qu’une seule sorte de tourelle.
    </p>
    <table>
      <thead><tr><th></th><th>Objet qu’on y range</th><th>Donne CPU</th><th>Donne MW</th><th>Porte</th><th>Puissance</th></tr></thead>
      <tbody>
        {#each c.flottes.apport as a (a.objet)}
          <tr>{@render vignette(photoObjet(a.objet))}<td>{nomObjet(a.objet)}</td><td>{a.cpu || '—'}</td><td>{a.mw ? nombre(a.mw, 1) : '—'}</td><td>{a.portance_kg ? `${nombre(a.portance_kg)} kg` : '—'}</td><td>{a.puissance || '—'}</td></tr>
        {/each}
      </tbody>
    </table>

    <h3 id="wiki-objets">Objets ({c.objets.objet.length})</h3>
    <table>
      <thead><tr><th></th><th>Id</th><th>Nom</th><th>Catégorie</th><th>Compte</th><th>Poids</th><th>Prix</th></tr></thead>
      <tbody>
        {#each c.objets.objet.filter((o) => garde(o.id, nomObjet(o.id), o.categorie)) as o (o.id)}
          <tr>
            {@render vignette(photoObjet(o.id))}
            <td class="id">{o.id}</td><td>{nomObjet(o.id)}</td><td>{categories[o.categorie] ?? o.categorie}</td>
            <td>{o.vrac ? 'kg' : 'unités'}</td><td>{nombre(o.poids_kg, 1)} kg</td><td class="petit">{prixTexte(o.id) || '—'}</td>
          </tr>
        {/each}
      </tbody>
    </table>

    <h3 id="wiki-roches">Roches brutes ({c.roches.roche.length})</h3>
    <p class="note">
      Le sous-sol donne un mélange au hasard (en moyenne, selon les parts ci-dessous) : {nombre(valeurSousSol, 2)} TX/kg une
      fois raffiné. Valeur = ce que rapporte 1 kg raffiné, au prix de Sellr. Équilibre : une roche mixte doit valoir entre
      0,8 et 1,15 fois la moyenne des roches simples de ses minerais (vérifié par un test du moteur).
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

    <h3 id="wiki-mine">Centre d’exploitation minière</h3>
    <img class="banniere" src={BANNIERES.foreuse} alt="" loading="lazy" />
    <p class="note">
      Lignes : 1 au niveau 0 et 1, puis {c.production.foreuse.cases_base} + niveau / {c.production.foreuse.cases_tous_les}.
      {c.production.foreuse.robots_par_case} robots par ligne ({c.production.foreuse.places_niveau_0} au niveau 0). Chaque ligne puise dans le
      sous-sol (tout le monde l’a) ou dans un des deux gisements de la base, ceux de son emplacement : un de volume, un rare
      (D279, une roche chacun, inépuisables ; ceux des voisins restent secrets). La quantité ne dépend que des robots de la ligne.
      Chaque roche donne 40 % de minerai exotique (D282). Pendant la prise en main, le sous-sol donne du
      {nomObjet(c.production.foreuse.objet).toLowerCase()}. Un robot au travail occupe 1 CPU et ne compte pas dans le stockage.
    </p>
    <p class="note">
      Changer l’entrée d’une ligne se valide, puis la ligne attend {dureeJeuReel(c.production.foreuse.delai_source_s)} avant de
      pouvoir en changer encore (D838) ; un compte à rebours l’affiche sous ses boutons.
    </p>
    <table>
      <thead><tr><th></th><th>Robot</th><th>kg/h</th><th>MW</th></tr></thead>
      <tbody>
        <tr>{@render vignette(photoObjet('robx_0'))}<td>{nomObjet('robx_0')}</td><td>{nombre(c.production.foreuse.entretien.kg_h)}</td><td>{nombre(c.production.foreuse.entretien.mw, 1)}</td></tr>
        {#each c.production.foreuse.robx as r, i (i)}
          <tr>{@render vignette(photoObjet(`robx_${i + 1}`))}<td>{nomObjet(`robx_${i + 1}`)}</td><td>{nombre(r.kg_h)}</td><td>{nombre(r.mw, 1)}</td></tr>
        {/each}
      </tbody>
    </table>

    <h3 id="wiki-raffinerie">Raffinerie et transformation</h3>
    <img class="banniere" src={BANNIERES.raffinerie} alt="" loading="lazy" />
    <p class="note">
      Raffinerie : {nombre(c.production.raffinerie.base_kg_h)} kg/h par ligne au niveau 1, +{pourcent(c.production.raffinerie.par_niveau * 100)} par niveau ;
      une ligne de plus tous les {c.production.raffinerie.lignes_tous_les} niveaux. Chaque ligne traite une roche brute de l’Entrepôt ou
      le minerai brut chargé ({c.production.raffinerie.sortie.map((p) => `${nomObjet(p.objet)} ${pourcent(p.part * 100)}`).join(', ')}).
    </p>
    <p class="note">
      Fonderie : {nombre(c.production.fonderie.base_kg_h)} kg/h, {nombre(c.production.fonderie.minerai_par_lingot, 1)} kg de minerai par lingot.
      Recettes : {c.production.fonderie.recette.map((r) => `${nomObjet(r.entree)} → ${nomObjet(r.sortie)}`).join(' · ')}.
    </p>
    <p class="note">
      Façonneuse : {c.production.faconneuse.recette
        .map((r) => `${r.entrees.map((e) => `${nombre(e.quantite)} ${nomObjet(e.objet)}`).join(' + ')} → ${nombre(r.quantite)} ${nomObjet(r.sortie)}`)
        .join(' · ')}.
    </p>

    <h3 id="wiki-planetes">Planètes, Métropoles et minerais exotiques</h3>
    <img class="banniere" src={IMAGES.metropole} alt="" loading="lazy" />
    <p class="note">
      {c.metropole.planete.length} planètes, chacune avec 3 Métropoles (noms différents) et 1 Capitale. Chaque planète a son minerai exotique
      (40 % de chaque roche, D282) : il se vend aux Métropoles de sa planète, {nombre(ex.chez_soi_tx, 2)} TX/kg ; on peut aussi vendre aux
      Métropoles de sa planète l’exotique des autres. Le prix de l’exotique venu d’ailleurs a un cours qui suit le stock S de la Métropole :
      {nombre(ex.ailleurs_tx, 2)} × {nombre(ex.stock_moitie_kg / 1000)} t / ({nombre(ex.stock_moitie_kg / 1000)} t + S), jamais sous
      {nombre(ex.plancher_tx, 2)} TX/kg ; chaque Métropole en écoule {pourcent(ex.ecoulement_pct_h)} par heure (D287). Le stock est commun à tous
      les colons. Un vendeur venu d’une autre planète se pose dans une des 3 zones des étrangers, à {nombre(c.flottes.saut.zone_distance_u / 10)} km
      de la Métropole (D288).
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

    <h3 id="wiki-commandes">Commandes du lundi (Capitale)</h3>
    <p class="note">
      Chaque lundi à {cmd.publication_h} h (UTC), la <b>Capitale</b> de chaque planète publie {cmd.par_capitale} commandes pour la semaine, au
      Bureau des commandes (D289, D839) : au moins un minerai rare, les autres de volume, jamais deux semaines de suite le même. Quantité :
      {cmd.bases} bases × {cmd.heures} h × une ligne de {nombre(cmd.ligne_kg_h)} kg/h sur la roche la plus riche. Prix : {nombre(cmd.facteur_volume, 1)} ×
      le rachat de Sellr (volume), {nombre(cmd.facteur_rare, 1)} × (rare). Tout colon de la planète livre par cargo jusqu’à la Capitale, jusqu’à ce
      que la quantité soit atteinte : la barre est commune. Le Canal Radio annonce la publication, puis chaque commande remplie à {pourcent(cmd.annonce_pct)}.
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
</style>
