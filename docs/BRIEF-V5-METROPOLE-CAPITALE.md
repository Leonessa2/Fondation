# Fiche pour le Code : maquette v5, Métropole et Capitale en 1366 × 768 (D738, revues D739 à D748)

**À VALIDER par Jonathan** : ne rien mettre en place avant son accord. La maquette fait foi : https://claude.ai/artifact/DCfPpvrQ7ZPSJJyCjGnMSa.
Chaque ligne du canevas montre AVANT (jeu en ligne), APRÈS (V5) et une note. Les pastilles magenta numérotées
correspondent aux numéros ci-dessous ; elles suivent celles des pages bâtiments (1 à 16, `BRIEF-V5-PAGES-BATIMENTS.md`), qui
valent aussi ici.

Les changements sont écrits sur le jeu **e6ecdbc** (image en ligne du 08/12) : `maquettes/audit-ui/v5-ville/sources/ville.css`
(styles, variables par enseigne) et `sources/ville.js` (contenu, logos, image de chaque enseigne). Le code local est plus récent :
**reprendre l'intention, pas les classes `svelte-xxxx`**.

## Identité des enseignes

Une table par enseigne, à mettre dans `lib/enseignes.ts` (à côté de `IMAGES_ENSEIGNES`) : couleurs, police, signe, nom du logo.
Les valeurs exactes sont dans `ville.css` (`[data-ens="…"]` : `--b-fond`, `--b-encre`, `--b-vif`, `--b-sur`, `--b-police`,
`--b-poids`, `--b-taille`, `--b-espace`, `--b-rayon`, `--b-casse`) et dans `ville.js` (`SIGNE` : un tracé SVG par enseigne ;
`MOT` : le texte du logo).

| Enseigne | Police (OFL) | Couleurs fond / vif | Forme |
|---|---|---|---|
| Sellr | Big Shoulders Display 900 | #ffc414 / #ffc414 | — |
| Repair | Saira Stencil One | #121110 / #ff7a2f | coupe en biais |
| Le Comptoir | Fraunces | #f2efe6 / #43d1ff | page de journal, italique |
| Coop Minière | Rubik Mono One | #0a0d07 / #c8ff00 | — |
| Agency | Syne 800 | #1d1b22 / #ff4f8b | arrondie 14 px, logo « agency. » |
| Latter Electronics | Space Grotesk | #d4ff2a / #d4ff2a | — |
| Centre de Recyclage | Bricolage Grotesque 800 | #13201a / #5fe08a | arrondie 10 px |
| CoyoTech | Special Elite | #170d2b / #a66bff | nom sur une barre |
| Open Security | Oxanium, capitales | #0a1a33 / #5fe6ff | — |
| Defense Steel | Black Ops One | #1c1d16 / #ff8a1f | coins coupés |
| AstroCasse | Bungee | #0e2a3d / #5fd8ff | — |
| LePlein | Anton | #e3221b / #ff5a52 | — |
| Preum's | Barlow Condensed 800 italique | #6a2cff / #b48cff | — |
| Tiki Bar | Pacifico | #2b0f1e / #ff7a59 | arrondie 18 px |
| Avis de Recherche | Rye | #e9e2d0 / #c4161c | affiche de papier à double filet |

Illustrations de fond (`h_<enseigne>`, Pixabay) : `maquettes/audit-ui/v5-ville/sources/images/`, sources dans `docs/IMAGES.md`.

Polices : Google Fonts, toutes sous licence SIL Open Font License. **Les héberger dans le jeu** (`client/public/polices/`), ne pas
appeler Google à l'exécution (CSP du jeu).

## Changements

| N° | Ce qui change | Où, dans `code/client/src` |
|---|---|---|
| 21 | **Page d’enseigne refaite comme une page bâtiment (D739)**. Décor : l’illustration `h_<enseigne>` couvre toute la largeur derrière l’en-tête (430 px de haut, fondu vers le bas, voile sombre à gauche), comme le fond des bâtiments. L’enseigne est une **plaque** à ses couleurs (signe 52 px + nom dans sa police, coin coupé ; Agency, Tiki Bar, Recyclage arrondis ; Defense Steel coin bas ; Avis double filet). Slogan dessous. À droite, encadré **Ton solde / Ton panier ici** (montant + nombre d’articles, ou « vide ») de la même forme que l’encadré Capacité / Énergie des bâtiments, coins de la couleur de la marque ; Sellr : « À vendre · N objets dans ton Entrepôt ». Le solde quitte la barre du haut. Bandeau défilant : ligne fine sombre, trait de la marque à gauche. **Catalogue pleine largeur** : grille `repeat(auto-fill, minmax(196px, 1fr))` (4 colonnes en 1366), cartes verticales (image 112 px en haut, nom, effet, « Tu en as », prix dans la police de la marque, bouton), coin haut droit coupé, trait de 42 px de la couleur de la marque ; chaque titre de rayon porte son nombre d’articles et un filet. Les blocs propres (`section.avis`, `ul.catalogue.abonnement`, vente de Sellr, drones de CoyoTech) prennent le panneau sombre `rgba(4,10,22,0.82)` + flou. Pas de ligne d’infos sous le slogan. | `pages/jeu/Vitrine.svelte`, `lib/enseignes.ts` (couleurs, polices, `HERO`) |
| 22 | Article déjà au panier : **« − 1 + »** sur la carte, avec « Dans ton panier » au-dessus. « − » à 1 retire l'article. | `Vitrine.svelte` (bouton `.dans`), store des paniers |
| 23 | Visiophone, panier : en-tête compact aux couleurs de l'enseigne (signe 26 px, « Ton panier chez X », « N articles ») au lieu de l'affiche de 120 px. Écrire « d'Agency » (élision) partout où le nom suit « de ». | `pages/jeu/Visio.svelte` (`.ecran .enseigne`, `.qui`) |
| 24 | Sous le total : ligne « Ton solde · N TX ». Solde insuffisant : le bouton devient « Il te manque N TX », orange, désactivé ; le paragraphe `.manque` disparaît. | `Visio.svelte` (`dl.compte`, `button.btn.plein`) |
| 25 | Métropole, « Tes paniers en cours » : bouton **« Commander · N TX »** sur chaque ligne (même action que le bouton du visiophone ; « Il te manque N TX » désactivé si besoin). Le sigle devient le signe de l'enseigne. Phrase d'aide : « Chaque panier part en un cargo, depuis son enseigne, et prend un Quai libre. » | `pages/jeu/Metropole.svelte` |
| 26 | **Retirer les mentions passe-partout (D739)** : sur les cartes de quartier de la Métropole, les pastilles « Ton acheteur : Sellr », « Livré par cargo en 1 min 30 », « 5 missions affichées » (garder « N paniers en cours ») ; le chiffre « Livraison » en tête de la Métropole ; « Ici · Livré par cargo en 1 min 30 » en tête des quartiers ; au visiophone, « Un cargo pour tout le panier · arrive en 1 min 30 » et « Chaque panier part en un cargo… ». **Pas de puces d’enseignes sous les quartiers** (refusées par Jonathan). | `Metropole.svelte`, `Quartiers.svelte`, `Visio.svelte` |
| 27 | Cartes d’enseigne : logo de l’enseigne à ses couleurs ; **image de la carte = l’illustration de la page d’enseigne** (`h_<enseigne>`, D739 ; le Tiki Bar, qui n’avait pas d’image, en reçoit une). L’étiquette « Ton acheteur » sur la carte de Sellr est retirée. Ces cartes vont sur la Métropole (32). | `lib/enseignes.ts` (`IMAGES_ENSEIGNES`) |
| 32 | **Métropole sans écran de quartier (D740)** : les 15 enseignes sur la page de la Métropole, sous le titre de leur quartier (carré de la couleur du quartier, nom 18 px Rajdhani, « N enseignes », phrase du quartier), grille de 4 colonnes, écart 14 px. Carte : illustration 128 px, pied 52 px avec trait 2 px de la couleur de la marque en haut, signe 28 px, nom **dans la police du jeu** (Rajdhani 700, 17 px, sur 2 lignes si besoin ; D741 : la police de la marque est réservée à sa page), flèche ; coins 8 px. Grille `repeat(auto-fill, minmax(196px, 1fr))`. Badge sur l’image : « Panier · N articles » (bleu). La page défile. Les pages de quartier disparaissent ; leurs adresses mènent à la Métropole. La phrase « Ventes et achats voyagent par cargo… » du bas est retirée (26). | `pages/jeu/Metropole.svelte`, `Quartiers.svelte` (à retirer), routes |
| 33 | **Barre des enseignes (D740)** en haut de chaque page d’enseigne, sur le modèle de la barre des bâtiments (46 px, fond sombre flouté) : « ‹ Port-Sélène » puis les signes groupés par quartier, un filet entre deux quartiers. Enseigne ouverte : signe plein à ses couleurs, soulignée 2 px de sa couleur, **sans son nom** (D741). Point bleu = panier en cours. Enseigne fermée : grisée. Le lien « ‹ Port-Sélène · Quartier » disparaît. | `pages/jeu/Vitrine.svelte` (`header.bandeau`), `lib/enseignes.ts` |
| 34 | **Tiki Bar à heure fixe (D740 à D742)** : ouvert de **20 h à 2 h du matin, heure réelle** (Q-K110). Carte grisée, badge orange « Fermé · Ouvre à 20 h » avec horloge, cadenas à la place de la flèche ; sur sa page, la 2e case de l’encadré devient « Ouvre à 20 h · ouvert de 20 h à 2 h » et les boutons « Offrir » sont désactivés (« Ouvre à 20 h »). Règle à vérifier aussi côté serveur. | `Metropole.svelte`, `Vitrine.svelte`, `TikiBar.svelte`, serveur (`tiki_bar.toml`) |
| 35 | **Gen I seulement (D741, règle de Jonathan)** : les Métropoles ne vendent que la Gen I ; les Gen II et suivantes sont fabriquées par les Workers. Retirer des catalogues les articles Gen II et plus (Agency, Coop Minière, Defense Steel…), retirer les rayons vides. En tête du catalogue, une ligne : « **Gen I seulement.** Les Gen II et suivantes ne se vendent pas en Métropole : ce sont les Workers qui les fabriquent. » | données des catalogues (serveur), `Vitrine.svelte` |
| 36 | **Onglets Catalogue / Services (D741)**, comme les onglets des bâtiments, sur les enseignes qui ont les deux : Sellr (« Rachat » / contrat de transport SE-PRO), LePlein (abonnement plein automatique), CoyoTech (lancer un drone), Centre de Recyclage (enlèvement des déchets). Le nombre de services à côté de l’onglet. Open Security et Repair gardent une seule page. | `Vitrine.svelte` |
| 37 | **Sellr en fenêtres (D741)** : en haut, « Dans ton Entrepôt » (le tableau actuel du stock, lots à cocher ; un cargo de Sellr vient chercher, le visiophone fait le compte) et, à côté, **une fenêtre par flotte arrêtée à Port-Sélène** (« Buggy · à quai à Port-Sélène », sa soute, taxe, « Tu recevras », bouton « Vendre la soute · N TX » ; c’est le bloc de D630). Dessous, **tout le catalogue de Sellr ouvert** (`ul.offres`, 39 offres, grille `minmax(230px, 1fr)`), ce que le joueur a en stock en jaune avec un point. | `Vitrine.svelte` (cas Sellr) |
| 38 | **Toute la largeur (D741)** : sur la Métropole et les pages d’enseigne, le visiophone est posé sur la page (`.droite.dessus`) avec une réservation `float: right` de sa hauteur, comme `.place-visio` des pages bâtiments ; à la Capitale et dans les institutions aussi (D743 : la réservation s’arrête au bas du visiophone, sinon elle rétrécit le premier bloc placé juste dessous). Les blocs qui commencent sous le visiophone prennent toute la largeur (les grilles `auto-fill` passent de 4 à 5 colonnes). | `Jeu.svelte` (`class:dessus` : ajouter `lieu.compagnie`), `Vitrine.svelte`, `Metropole.svelte` |
| 28 | **Capitale en cartes (D742)**, comme les enseignes de la Métropole : 4 par ligne (`repeat(4, minmax(0, 1fr))`, écart 14 px), les 8 dans l’écran. Carte : illustration 96 px (annuler le `min-height: 150px` et le `margin-top: -56px` du pied), pied avec trait bleu 2 px en haut `rgba(67,209,255,.55)`, nom Rajdhani 700 17 px `#eef3fb` (D743), flèche 18 px, description 13 px sur 2 lignes au plus (sans le filet du bas) ; coins 8 px. Visiophone posé sur la page, toute la largeur (38). | `pages/jeu/Capitale.svelte` (`.cartes`) |
| 29 | **Barre des institutions (D742)** en haut de chaque institution, sur le modèle de la barre des bâtiments et des enseignes (46 px, fond sombre flouté) : « ‹ Capitale », puis les 8 institutions en **noms courts** (Chambre de Commerce, Commandes, Parlement, Décrets, Chantiers, Réseaux, Effort de guerre, Classements ; nom entier en `title`), police 12 px, l’ouverte en blanc soulignée de bleu `#43d1ff` (D743, comme la barre des bâtiments). Elle remplace les onglets sous la bannière et le lien retour de l’en-tête. Visiophone posé sur la page, toute la largeur. | `pages/jeu/BatimentCapitale.svelte` (`nav.barre`, `.identite a.retour`), `Jeu.svelte` |
| 30 | Capitale et institutions **dans l’écriture du jeu (D743)** : titres comme les bâtiments (plus de Cinzel doré), noms des cartes en blanc `#eef3fb`, trait bleu `rgba(67,209,255,.55)` au-dessus du nom ; surtitre « Commerce / Gouvernement » retiré. | `Capitale.svelte`, `BatimentCapitale.svelte` (`.identite .famille`) |
| 39 | **Barre du haut (D743)**, partout : sous « Fondation », seulement la date et l’heure (`{horloge}`, plus `{planete} ·`) ; l’icône « Extensions » (D105) devient le **smartphone** (`aria-label` « Smartphone »). Il ouvre le smartphone (40). | `pages/jeu/BarreHaut.svelte` (`.marque .heure`, `button.icone-ext`), `textes/fr.json` |
| 40 | **Smartphone ouvert (D744)** : clic sur l’icône → le téléphone (300 × 600 px, cadre 7 px, coins 36 px) s’ouvre sous l’icône, par-dessus la page ; second clic ou touche Échap pour fermer. Accueil : heure, lecteur du morceau en cours, grille 3 colonnes des applis (Bloc-note, Messages, Journal → Historique, Calculs, Radio, AG, Tiki Bar, Réglages). Appli Radio : pochette, titre, progression, précédent / lecture / suivant, volume, liste des morceaux. La musique continue téléphone fermé, point bleu sur l’icône. Modèle : `maquettes/principale/project/BarreBas.dc.html` (v3.6). | `BarreHaut.svelte` (nouveau composant `Smartphone.svelte`), `textes/fr.json` |
| — | **Chambre de Commerce à la Capitale seulement (D743)** : la vitrine `/metropole/port_selene/chambre` disparaît, l’adresse mène à `/capitale/chambre`. | routes, `Vitrine.svelte` |
| 31 | Sellr : le bandeau défilant affiche les cours du jour de son tableau (« Hématite 0,295 TX/kg +0,2 % · … »). | `Vitrine.svelte` (cas Sellr) |
| 41 | **Sortie vers Sellr (D746)** : sous « Il te manque N TX » (visiophone, liste des paniers de la Métropole), un lien « Vendre ton Entrepôt chez Sellr › » avec « N objets · ≈ X TX après taxe et course ». | `Visiophone.svelte`, `Metropole.svelte` |
| 42 | **Après « Commander » (D746)** : la ligne du panier devient « Commande envoyée · N TX payés / Le cargo arrive à ta base dans {durée} » ; solde du haut débité tout de suite ; carte de l’enseigne « En route · {durée} » ; manques des autres paniers recalculés. | `Metropole.svelte`, paniers |
| 43 | **LePlein, abonnement (D746)** : le combustible se choisit au-dessus du bouton, sans valeur par défaut (« Choisis un combustible ») ; bouton désactivé « Choisis le combustible » tant qu’il manque. | `Vitrine.svelte` (cas LePlein) |
| 44 | **Encadré d’enseigne sans panier (D746)** : 2e case = Dégâts % (Repair), Gardes en poste (Open Security), Tes missions n / total (Preum’s), Primes ouvertes (Avis), À faire enlever N kg (Recyclage), Tes drones (CoyoTech). Visiophone : liste des paniers au lieu du plan de la base. | `Vitrine.svelte`, `Visiophone.svelte` |
| 45 | **Repair (D746)** : curseur « Points à réparer » (max = dégâts), ligne « N points × 1,12 TX = X TX », bouton « Réparer · X TX ». Q-D746-2. | `Vitrine.svelte` (cas Repair) |
| 46 | **Parlement (D746)** : avant le J4, cadenas et « 0 voix » sur chaque choix (plus de double pourcentage) ; « 0 voix · quorum non atteint » ; « Le vote ouvre dans {compte à rebours}, au J4. » | `Parlement.svelte` |
| 47 | **Rayons fusionnés (D746)** : quand toutes les sections ont 1 ou 2 articles, une seule grille, le rayon en étiquette sur l’image ; titre « Catalogue N ». | `Vitrine.svelte` |
| 48 | **Comptoir (D746)** : l’annonce se prépare dans le visiophone (« Ton annonce » : quantité, prix, prix de rachat Sellr, net après taxe de 20 %, « Mettre en vente · N TX »). | `Vitrine.svelte` (cas Comptoir), `Visiophone.svelte` |
| 49 | **Règle : comptes à rebours (D746)** : toute échéance en heure réelle s’écrit « dans … » (≥ 24 h : « 1 j 4 h » ; « 3 jours » au lieu de « 3 j 0 h »). Tiki Bar « Fermé · ouvre dans 52 min », boutons « Ouvre dans … » ; Capitale : chiffres « Vote au Parlement · dans … », « Commandes de la semaine · encore … » ; Effort « clôture dans … ». | textes, `Capitale.svelte`, `Vitrine.svelte` |
| 50 | **Règle : textes (D746)** : tutoiement (le « vous » reste aux slogans) ; « points de drapeau », « revente N TX », « à venir », « institution » ; plus de codes internes (LP-ABO, RE-001…) ni de notes de travail ; « Gen&nbsp;I » insécable. Classements : portées en contrôle segmenté sur fond sombre. | textes du client, `Classements.svelte` |
| 51 | **Règle : boutons (D746)** : « verbe · montant », en capitales (letter-spacing .06em) ; paiement immédiat > solde → « Il te manque N TX », orange, désactivé. | boutons du client |
| — | **Aussi (D746)** : bandeau défilant seulement chez Sellr (arrêté si `prefers-reduced-motion`) ; « Gen I seulement » une fois, à côté de « Zone industrielle » ; Recyclage ouvert sur Services ; Sellr : flotte à quai en bandeau, catalogue en 3 groupes (Minerais, Métaux et matériaux, Pièces), « TX/kg » ou « TX/pièce » à 3 décimales ; smartphone : appli « Playlist » (ex-Radio), tuiles à coin coupé, « Ranger le smartphone », icône 32 px ; Capitale : descriptions courtes, surtitre #8fb0d3 ; images sci-fi `s_*` (docs/IMAGES.md, D746) ; Avis : slogan « Contrebandiers et pillards : leur tête a un prix. » | divers |
| — | **2e revue (D747)** : **règle** un chiffre = une source (cours de Sellr et valeur de l’Entrepôt repris partout : soute à quai, Comptoir, sortie Sellr ; visiophone de Sellr = valeurs du tableau ; 3 décimales) ; un seul bouton désactivé (pointillé gris, raison dedans ; manque de TX orange hachuré) ; sortie Sellr qui dit si elle suffit, aussi sous Open Security et la Régie ; prix des contrats d’Open Security écrits ; après « Commander » la ligne n’est plus que son état ; visiophone des pages sans panier avec prix, chevron, total et « Commander depuis Port-Sélène » ; Tiki : « Offrir » désactivé, cadenas dans la barre ; Recyclage sur panneau ; titres des institutions alignés ; textes (« Le vote ouvre dans », « À la clôture (dans …) », « pour les membres »). Questions Q-D747-1 à 14. | divers |
| — | **3e revue (D748)** : enseignes sans panier avec le même visiophone ; bouton désactivé commun aussi sans attribut (classe), raison écrite (« Ouvre dans 52 min », « Indique un montant ») ; manque recalculé après « Commander » ; institutions : marge de titre des enseignes, solde à droite, plus d’or ; Capitale en blanc ; Comptoir net à net ; soute avec kilos ; milliers en espace insécable ; vignettes d’objets au même traitement ; captures : paniers vidés avant chaque planche. Questions toutes dans la note « Questions pour Jonathan » (Q-D748-1 à 9). | divers |

## Questions ouvertes (notes jaunes)

- Comptoir (D742) : quand aucune annonce n’est publiée, ne pas afficher le titre « Annonces de la planète » ni « Aucune annonce pour l’instant ». (`Vitrine.svelte`, cas Comptoir)
- Defense Steel : son métier et son bandeau disent « de la Gen I à la Gen V » ; à réécrire avec la règle Gen I (D741).

- Questions Q-D746-1 à 4 (docs/QUESTIONS.md) : cadeaux du Tiki Bar, point de réparation, « ni humains » du Comptoir, nom de « AG ».
- Smartphone : les morceaux de la Playlist ne sont pas encore créés (D745) ; titres et pochettes provisoires.
- **À corriger (D745, montré dans la maquette en D746)** : à la Capitale, la vignette « Base » du rail reste allumée en même temps que « Capitale » ; seule « Capitale » doit l’être.
- Paniers : dans le jeu en ligne, les paniers (localStorage `fondation.paniers.<compte>`) ne réapparaissaient pas après un
  rechargement pendant les captures. À vérifier.

Vérification conseillée après mise en place : 1366 × 768 et 1920 × 1080, les 27 pages de la maquette (dont « Commande envoyée ») (Métropole et Sellr en page entière) ; comparer à
`maquettes/audit-ui/v5-ville/captures/apres/`.
