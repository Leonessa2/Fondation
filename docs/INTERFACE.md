# Charte d'interface

D'après les captures de `Inspiration/` (Nyne, SpaceOrigin, maquette « structure interface »).
On reprend l'**esprit** et l'ergonomie, pas les images ni les textes.

## Règles permanentes (à respecter sur tout nouvel écran)
- **Ce qui est posé se retire depuis le panneau d'interaction, jamais depuis sa place (D575)** : une case occupée (tourelle, module,
  robot, androïde, baie, pièce ou outil de la Centrale, vaisseau du hangar, équipe, contenu d'un équipement de véhicule) n'a aucun
  bouton d'action. Un clic la sélectionne et ouvre sa fiche dans le visiophone, qui porte « Retirer vers l'Entrepôt ». Les boutons qui
  restent dans un bâtiment sont ceux du bâtiment lui-même (Vider, Réparer, recette, réglages).
- **Un clic dans la colonne de gauche ouvre d'abord la vue Composant du sujet (D576)** : Base, flottes, Métropole (plus tard Capitale,
  BlackMarket). Espace et Planète se choisissent ensuite avec les boutons de vues.

## Ambiance
- Fond **bleu nuit profond**, panneaux **bleu roi** légèrement translucides sur une image de fond floutée
  (paysage, vaisseau).
- Barre du haut façon **console de vaisseau** : fines lignes techniques, emblème central.
- Texte blanc ; libellés en cyan ; valeurs positives en vert, alertes en orange/rouge.
- Police sans empattement condensée pour les titres, police **monospace** pour le Canal Radio
  (effet terminal radio).
- Boutons blancs à icône + libellé (« Info », « Détails », « Évolution », « Acheter »).

## Disposition PC (v2, validée par les retours du 28/11)
De gauche à droite :
1. **Canal Radio** (300 px, rétractable) : tchat planétaire des joueurs + notifications de la base + infos de la planète
   (IA « Angie », NNN, compagnies, personnages RP). Filtres Tous / Tchat / Base / Planète. **Zone « Parler > » en bas du panneau.**
2. **Possessions** : Résumé, Base, puis les flottes constituées ; emplacements verrouillés affichés (« Flotte 2 · Spatioport niv. 10 »).
3. **Vues** (3 boutons) : **Espace** (système, planètes, vaisseaux en hyperespace) · **Planète** (carte tactile) · **Composant**
   (menu des bâtiments de la base ou des modules de la flotte sélectionnée).
4. **Contenu**. Cliquer un bâtiment ou un module **déroule** : état actuel, ce que débloque le niveau suivant, composants
   nécessaires (possédés / requis) et bouton Améliorer.
- Barre du haut : logo, ressources (TX, minerai, Watt, CPU), Journal, Alertes, **avatar = menu du compte**. Pas d'équipage ni de coque.
- Coin bas-droite : **Discord** + **smartphone** (applis : Bloc-note, Messages, Journal, Calculatrice, Bourse, Tiki Bar).

## Disposition mobile
- Canal Radio en tiroir (avec la saisie), possessions en pastilles sous la barre du haut,
  barre du bas : Espace · Planète · Composant · Téléphone.

## Direction artistique v3 (28/11) — « verre » sur image
- **Fond** : une grande image (paysage, station, ville) qui bouge très lentement, assombrie par un dégradé.
- **Panneaux en verre** : fond bleu nuit transparent (#040a16 à 70-80 %), flou d'arrière-plan, liseré bleu clair fin,
  coins en équerre lumineux sur les panneaux importants.
- **Barre noire en bas** (56 px) : « Parler » aligné sous le Canal Radio, fil NNN qui défile, météo/événement, Discord, smartphone.
- **Polices** : Rajdhani (titres, libellés en capitales espacées), Exo 2 (texte), Share Tech Mono (chiffres, radio).
- **Animations** : fond qui dérive, reflets qui balayent les jauges, voyants qui clignotent, radar qui tourne sur la carte,
  routes en pointillés qui avancent, planètes qui tournent, apparition douce des panneaux.

| Rôle | Couleur |
|---|---|
| Fond | #02060e |
| Verre | rgba(4,10,22,0.72–0.82) + flou 12–16 px |
| Liseré | rgba(120,190,255,0.16–0.25) |
| **Accent unique** (actif, boutons principaux, jauges) | #43d1ff (texte #03101c dessus) |
| Texte / secondaire / discret | #e8f3ff / #8fb0d3 / #5c7a9c |
| OK / Attention / Danger | #5fe0a0 / #ffb547 / #ff5f5f |
| Infos planète | #b998ff |

## Composants récurrents
| Composant | Description |
|---|---|
| **Carte image** | image en haut, nom en gras, sous-titre (compétence / spécialité), bouton Info |
| **Tuile d'item** | vignette + nom + quantité, fond coloré selon le type (voir codes couleur) |
| **Jauge** | barre bleue avec libellé intégré « 83 % Tâches » |
| **Tableau de caractéristiques** | lignes fines, libellé à gauche, valeur à droite, colonne « suivant » |
| **Bandeau violet** | modes spéciaux / échecs (reconfiguration, échec de combat) |
| **Ligne de journal** | n°, date/heure (couleur selon type), acteur, vignette, tuile, texte |

## Codes couleur
Items : Armes #9b3045 · Plans #93407a · Robots de minage #a3591f · Androïdes #3d6e3f · Bâtiments #2b58a5 · Composants #4f5866.
Ligues : Raider #e5484d · Trader #3d8bff · Worker #f0b429 · Support #3fbf6f.

## Écrans à produire (ordre)
1. Coque générale (barre du haut, Canal Radio, colonnes)
2. **Résumé** : identité, chapitre et progression, Métropole, Ligue, équipage, unités, médailles
3. **Station** : liste des bâtiments ; bandeau d'info (caractéristiques, équipage, travaux)
4. **Fiche véhicule** : en-tête stats + usage/état, puis modules
5. **Métropole / Capitale** : grande carte d'en-tête puis liste des compagnies. **Depuis D586 (maquette v4, jeu libre)** : la ville ne
   montre que ses trois quartiers en grandes cartes ; chaque quartier a sa page (fil des quartiers, vitrines illustrées des enseignes) ;
   le visiophone y liste « Tes paniers ». Pendant la prise en main, la rue d'avant reste.
6. **Unités** : liste avec niveau, zone, déplacement en cours (compte à rebours), état
7. **Comptoir** : mes TX, offres en cours, mettre en vente
8. **Rapport de combat**, **Historique**, **Plan de fabrication**, **Rétrograder un bâtiment**, **Offre d'échange**

## Retours du 28/11 (v3.1) — règles validées
- **Canal Radio** : descend jusqu'en bas de l'écran ; la saisie (sans libellé « Parler ») est attachée en bas du panneau
  et se replie avec lui. Fréquence affichée en tout petit (réglage rarement utilisé, menu déroulant).
  Messages sans avatar : **trait de couleur à gauche** + heure + source en couleur + mots-clés colorés (accepté, impossible…).
  Un **lecteur de musique** (playlist) se trouve au-dessus de la saisie.
- **Barre noire du bas** : commence à droite du Canal Radio (fil NNN, météo, Discord, smartphone).
- **Barre du haut** : plus de boutons Journal ni Alertes.
- **Possessions** : vignettes **carrées sans texte** (nom au survol).
- **Vues** : colonne **invisible**, **icônes seules**.
- **Badges** : ~~cartes noires~~ → retour (28/11 soir) aux **médaillons hexagonaux** de la v3 (préférés). Les cartes noires restent sur mobile.
- **Cases d'items** : fond **coloré selon le type** (Armes rouge, Plans violet-rose, Robots orange, Androïdes vert,
  Bâtiments bleu, Composants gris), image à gauche, nom, quantité en cyan.
- **Vue Planète** : légende repliée par défaut en un petit bouton discret.
  **Codée (D541)** pour Teide : zooms, coordonnées, filtres, légende, fiche d'un lieu. Bases des autres joueurs à leur emplacement : codé (D583). Restent : flottes des autres, saisons.
  **Lignes planétaires (D222, validé 04/12)** : tracé lissé en courbes, dessin « voie ferrée » (de loin un fil clair cerné d'ombre, de près ballast,
  traverses et deux rails) à **60 % d'opacité** ; **100 %** quand on survole la ligne ou qu'un envoi y circule ; ligne en projet en pointillé.
  **Un filtre « Lignes » de la Vue Planète les affiche ou les cache.** Modèle : maquettes/cartes_concepts/v3/lignes_teide_design_essai2.jpg (case 60 %) ;
  données : cartes-jeu/<planète>/lignes.json.

## Retours du 28/11 soir (v3.2 / v3.3)
- **En-tête du panneau radio** : le titre « Canal Radio » est remplacé par **la fréquence elle-même** (ex. « 44.7 FM · RIVERDALE »),
  avec une **petite flèche dessous** qui ouvre le menu de réglages (fréquences enregistrées, autre fréquence, interrupteurs :
  notifications de la base, sons d'alerte, lecture auto).
- **Musique** : à la place de l'ancienne ligne de fréquence, une **barre de musique discrète** sur une ligne
  (lecture/pause, titre qui défile, temps, suivant, bouton « choisir la musique » qui déroule la playlist + volume).
  Le gros lecteur au-dessus de la saisie est supprimé.
- **Barre du bas** : bouton **plein écran** à côté du smartphone. L'appli « Journal » du smartphone ouvre l'Historique.
- **Correctif** : dans les pages qui défilent, les blocs ne doivent pas se « tasser » (règle `main>*{flex-shrink:0}`) —
  c'était la cause de la case VASCO invisible sur le Résumé.
- **Nouveaux écrans** : Comptoir (acheter / vendre / mes annonces, total avec taxe 3 % et livraison Leviathan),
  Historique (journal par jour, filtres, lien vers le rapport), Rapport de combat (rejeu animé des rounds, bilan par modèle,
  butin, couverture Support, champ de débris), Fabrication (chaîne Fonderie → Raffinerie → Façonneuse → Assembleur,
  recettes et plans, ingrédients possédés / nécessaires, file de production).

## Retours du 28/11, 20 h (v3.4)
- **Canal Radio** : retour à la version v3.1 (titre « CANAL RADIO », fréquence en tout petit dessous). L'essai
  « fréquence en titre + barre de musique » est abandonné (rendu jugé mauvais).
- **Musique** : déplacée dans une **appli Radio du smartphone** (pochette, lecture, playlist, volume). Elle continue
  quand le téléphone est fermé ; un point bleu clignote sur le bouton du smartphone pendant la lecture.
- **Smartphone** : appli Bourse retirée ; ajout de **AG** (club de soutien + vote des consultations) et **Réglages**
  (musique, sons, notifications, fil NNN, animations, langue, plein écran).
- **Colonne des possessions** : tout en bas, une **photo Métropole** ; au survol ou au clic, elle déroule les
  **4 Métropoles** (Port-Sélène, Hautbourg, Val-Nadir sur Teide ; Cendrelune sur Aliare) avec le temps de trajet.
  En dessous, la **Capitale** (fiche au survol). Noms Hautbourg / Val-Nadir / Cendrelune : provisoires.

## Maquette v3.6 (29/11)
- **Capitale** (nouvelle page, liée depuis la colonne des possessions, la carte du Résumé et la vue Planète) : en-tête doré,
  onglets Parlement · Décrets · Chantiers · Effort de Guerre · Classements (détail : DECISIONS D23). Couleur d'accent de la
  Capitale : **or #f0b429** (le cyan reste l'accent du jeu).
- **Ligues** (nouvelle page, depuis Métropole › Chambre de Commerce) : 4 cartes de ligue, puis avantages, objets offerts,
  objets réservés, compagnie réservée, contrat de la semaine, bouton d'adhésion (D24).
- **Mobile** : l'onglet Téléphone ouvre le smartphone en plein écran (Bloc-note, Messages, Journal, Calculs, Radio, AG,
  Tiki Bar, Réglages) ; point bleu sur l'onglet quand la musique joue ; morceau en cours affiché sur l'accueil du téléphone.
  Dans les possessions : **MÉTRO ▾** (feuille du bas avec les 4 Métropoles) et **CAPITALE**. Nouvel écran Capitale mobile.
- **Rapport de combat / Historique** : « neutralisé » et « réparations » à la place de « perdu » et « détruit » (D25).

## Retours du 29/11 (v3.7)
- **Canal Radio** : **replié par défaut** (bande étroite à gauche, on l'ouvre d'un clic) ; trait de couleur derrière chaque message
  **plus fin (2 px au lieu de 4)**, sur PC et sur mobile.
- **Vue Espace** : sélectionner une autre planète → bouton **Vue surface** → carte de surface de cette planète (Aliare : désert orange,
  bandeau « planète rivale »). Dans la vue Planète, un petit lien permet aussi de passer d'une planète à l'autre.
  Les Métropoles y portent leur nom ; leur fiche montre le **cours du jour** (téidite, exotique de la planète, charbon, carburant)
  comparé à la Métropole favorite, écart vert quand il joue pour le joueur. Même tableau sur les Métropoles de Teide (D585).
- **Quai** : nouvelle fenêtre (Base › Quai) : postes de chargement, sens Charger / Décharger, vaisseau ou flotte à quai,
  répartition automatique ou au détail, quantités par objet (−, +, MAX, préréglages), jauges de place avant / après, durée, lancement.
- **4e vue immersive** (Base, Métropole, Capitale, Superviseur sur une grille, tower defense) : en discussion (Q14), rien n'est développé.

## Maquette v3.8 (29/11) — décisions D30 à D37 appliquées
- **4e vue « Base »** dans la colonne des vues (entre Planète et Composant) : brique **IsoBase**, commune au PC et au mobile.
  Grille carrée vue en biais, plateau sur fond volcanique (parallaxe légère), enceinte avec porte, rivière de lave, nids de l'Essaim.
  Glisser = se déplacer, molette = zoom, clic sur un bâtiment = petite fiche (état, cadence, « Ouvrir la fenêtre » vers sa vue Composant, Réparer).
  Barre d'outils : **Construire** (palette, fantôme vert/rouge sur la grille), **État** (pourcentage de chaque bâtiment),
  **Revoir la vague** (replay d'une vague de l'Essaim : tourelles qui tirent, dégâts si ça passe), **Recentrer**.
  En haut : état de la base (moyenne pondérée), défenses, prochaine vague. Bâtiments = images provisoires.
- **Accueil** : le logo de la barre du haut mène à la vue Base ; sur mobile, l'écran d'accueil est la vue Base (Résumé dans les possessions),
  barre du bas à 6 onglets : Radio · Espace · Planète · Base · Composant · Téléphone.
- **Caserne** (nouvelle fenêtre) : places, unités à former (Fantassin, Grenadier, Blindé, Drone sapeur, Médic verrouillé), file de formation,
  infirmerie, bouton « Choisir une cible ».
- **Rapport de combat** : nouveau bloc **Raid coordonné** (frise d'1 minute, 5 salves, riposte qui baisse avec l'état de la base,
  pillage de minerai, base sécurisée 8 h), puis le détail de sa propre salve.

## Maquette v3.9 (29/11) — audit
- Vue Planète : raid entrant interceptable (route rouge, point d'interception), Opération Ferraille (bases abandonnées à bombarder).
- Barre du haut : **VISA 7 J**. Canal Radio replié : point rouge quand une alerte attend.
- 4e vue renommée **Lieu** (D46) ; possession Base → vue Lieu ; badge de ligue du Résumé → page Ligues.
- Contrastes relevés (#6f88ad minimum pour les textes discrets) ; boutons mobiles à 44 px.
- Audit complet et propositions : `docs/AUDIT-MAQUETTE.md`.

## Maquette v3.10 (29/11)
- **Fenêtre de transmission** en haut à droite (D48) : Lieu (Angie, mission), Planète (reportage NNN sur l'Essaim ; Aliare : Cmdt Varek),
  Espace (Cmdt Varek), Composant (tutoriel d'Angie), Résumé (décret de l'Impératrice) ; version compacte sur mobile.
- **Résumé** (D49) : bloc « L'histoire » (chapitres et ce qu'ils débloquent), mission en cours avec étapes et récompense,
  Effort de Guerre, demandes de l'Empire.
- **Mobile** (D50) : coque commune ; nouvelles pages Planète (Teide + Aliare, interception, Opération Ferraille), Composant (bâtiments
  avec filtres et état), Flottes, Métropole, Journal (raid en cartes), Espace. Accueil : vue Lieu ; Résumé avec la mission et l'histoire.
- Vue Lieu : correction de l'affichage dans la page PC (la vue n'apparaissait pas), raid de la vue Planète déplacé pour rester visible.
- v3.10.2 (vérifiée à l'écran) : pages mobiles sans barres de défilement, repères de la carte mobile cliquables avec leur nom,
  barre d'outils de la vue Lieu sur une seule ligne en mobile, base centrée sur PC.

## Maquette v3.11 (29/11) — ordres de flotte
- **Vue Planète PC** : barre « Ordres de flotte » en bas au centre (entre la légende et la carte globale). Ligne 1 : flotte choisie
  (image, type, état, vitesse, soute) + « + Flotte 2 » + état en cours. Ligne 2 : cible (coordonnées tapées, « → repère sélectionné »,
  ou clic sur la carte ; la cible s'affiche en réticule blanc). Ligne 3 : 6 ordres (grisés quand impossibles, avec la raison au survol).
  Ligne 4 : équipage (interrupteurs + fatigue). Messages d'ordre en bas. Bouton ▾ pour replier.
- **Attaquer** ouvre toujours un résumé à confirmer (rouge) ; interception impossible = bouton orange désactivé avec l'explication.
- **Hyperespace** : panneau violet au-dessus de la barre (planète, curseur d'heure de départ + courbe de durée sur 48 h, 4 chiffres,
  conditions ✓/✗, bouton Lancer / Programmer). Après le saut : la flotte disparaît de la carte, la barre affiche « en hyperespace »
  et un bouton **Vue Espace**. Sur Aliare : la Mule n'est plus montrée en surface, seulement son **point de sortie de saut**.
- Les boutons du panneau de droite pilotent la barre : Envoyer la Flotte 1 (épave, trouvailles), Intercepter (raid), Bombarder, Viser.
- **Mobile** : bouton « Flotte 1 · ORDRES ▴ » au centre en bas de la carte → feuille d'ordres (cible avec « ⌖ Viser » puis toucher la carte,
  ordres en grille 3 × 2, équipage, saut). Boutons ≥ 44 px.
- Vue Espace : « Choisir une flotte » mène à la vue Planète.
- PC : **clic droit = y aller**, touches D / A / R / I, Échap (D57). Panneau de saut sur 2 colonnes pour tenir au-dessus de la barre.
- Règle technique de maquette : pas d'animation d'entrée sur un bloc d'une page qui se met à jour en continu (elle redémarre sans fin).


## Maquette v3.12 (29/11)
- **Vue Lieu** : île volcanique dessinée (falaises, lave, plaques, routes, pont, rochers, cristaux, nids) + effets animés (D62).
- **Barre d'ordres** : 7 ordres (+ Couvrir), bouton « ⛓ Enchaîner » et ligne « File d'ordres » (pastilles numérotées, Vider) ;
  bouton Espionner et Couvrir dans la fiche d'un colon ; le résumé d'attaque montre la défense espionnée.
- Possessions : Flotte 2 = Mule (image, point animé, lien vers l'Espace) ; plus de case « Flotte 2 libre ».

## Maquette v3.13 (29/11 soir)
- **Vue Lieu** : clic sur un bâtiment → fenêtre de réglage (560 px à droite sur PC, plein écran sous l'en-tête sur mobile), ✕ ou Échap ou
  clic dans le vide pour fermer. Bâtiment en veille : grisé avec l'étiquette VEILLE.
- **Vue Composant** = tous les réglages (PC : liste par famille + fenêtre ; mobile : liste dépliable).
- **Vue Planète** : panneau seulement au clic (✕), carte globale repliable (bouton « CARTE ▴ »), « Vue Lieu » sur les bases,
  barre d'ordres refaite (onglets de flottes, cible compacte, ordres en icônes, équipage dans un menu).
- **Visite** d'une autre base : bandeau rouge « BASE DE … · lecture seule », bouton ‹ CARTE.
- Barre du haut sans visa ; visa dans le Résumé. Bouton Métropole : clic direct, liste au survol. Transmissions retirées.

## Maquette v3.15 (29/11 soir, publiée à 21 h 37 ; v3.15.1 : case touchée juste quand le canevas est zoomé)
- Mobile Comptoir : onglets Acheter / Vendre / Mes annonces ; annonces en 2 colonnes, filtres par type ; achat et mise en vente dans un
  panneau qui monte du bas (quantité, MAX, taxe 3 %, livraison, total, solde après achat ; jauge du prix de vente).
- Mobile Ligues : ma ligue, 4 ligues en 2×2, avantages, objets offerts (défilement horizontal), réservés, contrat de la semaine,
  bouton d'adhésion fixe en bas.
- Mobile Rapport de combat : bandeau Victoire et 3 chiffres clés ; onglets REVOIR (replay de votre salve, lecture / pause / round par round),
  LES 5 SALVES (frise d'une minute + cartes), BILAN · BUTIN (par modèle, butin, réparations, débris ; Envoyer une Mule, Partager sur la radio).
- Mobile Lieu : construction en deux temps avec « CONSTRUIRE ICI » (D71).
- Liens mobiles : Métropole → Comptoir / Ligues mobiles ; Journal, radio et barre d'ordres → rapport de combat mobile.
- Ligues : « membre depuis 5 jours » (au lieu de 12) pour rester cohérent avec le changement possible tous les 7 jours.

## Maquette v3.14 (29/11 soir)
- Canal Radio : messages d'action cliquables (D70), libellé d'action à droite.
- Mobile : pages Quai (sens, cible, répartition, quantités au pouce, barre d'action fixe en bas) et Caserne (places, file, unités en cartes,
  infirmerie). Depuis le téléphone, les liens des fenêtres de réglage mènent aux pages mobiles.

## Maquette v3.16 (30/11)
- Métropole PC réorganisée (D72) : en-tête compact, annuaire en cartes opaques avec conseils, colonne Vos affaires / Bourse / Ailleurs sur Teide.
- Métropole mobile : bandeau « Vos affaires ici » (livraisons Sellr et Comptoir) dans l'en-tête, 12 compagnies.
- v3.17 (30/11) : Métropole = vitrine par quartiers (D73), clic → page de la compagnie (brique Compagnie, PC et mobile) ;
  cours visibles seulement en vue Trader ; « Vos affaires ici » et « Pas ici » retirés (PC et mobile).
- v3.18 (30/11) : vue Lieu sans État ni À faire (D74) ; vue Composant PC allégée (D75) : chaîne de production, groupes, pastilles, tiroir de réglage.
- v3.19 (30/11) : Composant en liste dépliable + détail d'objet (D76) ; Capitale en catalogue (D77) ; Planète allégée, carte et messages
  en haut à droite, filtres repliables (D78) ; interface calme sur toutes les pages (D79). Mobile : Composant et Capitale encore à aligner.
- v3.20 (30/11) : style allégé appliqué à toutes les pages PC et mobile (D80) ; Espace avec barre fine, sans panneau de saut.

## Maquette v3.23 (30/11) — dossier militaire et barres de flotte (D84 à D89)
- **Dossier militaire** (Main.dc.html) : fiche d'identité, Parcours, Faits d'armes, Badges (conteneur défilant, onglets), Capacités ;
  pour soi : Ordres en cours, Affectations. Accès : **avatar en haut à droite → Mon dossier** ; page d'arrivée.
- **Codé (D540)** : identité, Parcours, Faits d'armes, Badges (vide) et **Classement des colons** ; la Capitale est retirée du jeu pour l'instant.
- **Dossier d'un colon** (DossierColon.dc.html) : même page en version publique, ouverte par le bouton DOSSIER de la fiche d'une base sur la carte.
- **Colonne des unités** : Base, Flotte 1, Flotte 2 (le Résumé n'y est plus).
- **Planète** : barre du bas = flottes présentes sur la planète, icône + « NOM [touche] », rien d'autre.
- **Espace** : fiche planète compacte, trafic replié, barre de toutes les flottes avec petite fiche au-dessus.
