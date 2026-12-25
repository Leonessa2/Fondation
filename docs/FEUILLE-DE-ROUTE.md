# Feuille de route

Chaque phase se termine par une version **testable**. On ne passe à la suivante que quand
la précédente tient debout. Les durées ne sont pas fixées : elles dépendent du rythme des sessions.

## Phase 0 — Cadrage
- [x] Lire les notes et les captures d'inspiration
- [x] Organisation, bible, décisions, questions, charte d'interface
- [ ] Réponses aux questions qui bloquent les phases 1-2 (nom provisoire, factions) — non bloquant

## Phase 1 — Maquette de l'interface (sans serveur)
Une maquette cliquable dans le navigateur, avec des données factices.
- [x] Coque de l'écran : barre du haut, Canal Radio rétractable, colonne de navigation, colonne d'unités (v1)
- [x] Page Résumé (v1)
- [x] Page Station / bâtiments + bandeau d'info d'un bâtiment (v1)
- [x] Fiche véhicule (modules) (v1)
- [x] Page Métropole (liste des compagnies) (v1)
- [x] Comptoir, Historique, Rapport de combat, Fabrication (v3.3)
- [x] Capitale (Parlement, décrets, chantiers, Effort de Guerre, classements) et Ligues (v3.6)
- [x] Vue Base isométrique (accueil, construction, état, replay de vague), Caserne, Quai, rapport de raid coordonné (v3.7–3.8)
- [x] Audit UX / UI / mobile / chargement / menus (v3.9, `docs/AUDIT-MAQUETTE.md`)
- [x] Barre d'ordres de flotte dans la vue Planète, PC et mobile (déplacer, attaquer / intercepter / bombarder / embuscade, immobiliser, rentrer, récupérer, saut) — v3.11, D51 à D56
- [x] Ordres « espionner » et « couvrir un allié », file d'ordres (v3.12, D59 à D61)
- [x] Vue Lieu : rendu graphique refait (décor dessiné + effets animés, v3.12, D62)
- [x] Fenêtres de réglage des bâtiments façon Satisfactory, vue Composant = tous les réglages (v3.13, D63 à D65)
- [x] Vue Planète allégée, visite d'une autre base, barre d'ordres par onglets (v3.13, D66, D67)
- [x] Liste « À faire » dans la vue Lieu (v3.13, D69) ; onglets de flottes sur mobile
- [x] Coque mobile commune et versions mobiles de Planète, Composant, Flottes, Métropole, Journal, Espace (v3.10)
- [x] Versions mobiles du Quai et de la Caserne (v3.14)
- [x] Messages du Canal Radio cliquables (v3.14, D70)
- [x] Versions mobiles de Comptoir, Ligues, rapport de combat complet (v3.15 ; Fabrication : périmée, D63)
- [x] Mobile : construction en deux temps « Construire ici » (D71, v3.15) — v3.15.1 vérifiée à l'écran le 30/11
- [x] Page Métropole réorganisée PC + bandeau mobile (D72, v3.16 publiée et vérifiée le 30/11)
- [x] Métropole vitrine + pages des compagnies, cours réservés Trader (D73, v3.17 publiée et vérifiée)
- [x] Vue Lieu épurée (D74) + vue Composant PC allégée (D75) — v3.18 publiée et vérifiée
- [x] v3.19 : Composant dépliable + détail d'objet, Capitale catalogue, Planète allégée, interface calme (D76-D79) — publiée et vérifiée le 30/11
- [x] Style allégé appliqué à toutes les pages (D80, v3.20 / 3.20.1, vérifié)
- [x] Planète : fiche ancrée, flottes en icônes, légende, centrage (D81) · Composant : bannières, emplacements, groupes (D82) — v3.21
- [x] Planète : choisir sa flotte puis agir sur la carte (D83, v3.22, vérifié)
- [x] Planète mobile : même logique (D90, v3.24)
- [x] Capitale mobile dans le même esprit (Composant mobile fait le 03/12, D140 ; Capitale mobile v3.59, D146)
- [x] Écran de bord (fil NNN + visiophone) sur mobile : Lieu, Planète, Espace, Composant (v3.60, D147)
- [x] Fenêtre de transmission et Résumé avec mission en cours (v3.10)
- [x] Dossier militaire (Résumé refait), dossier public d'un colon, badges en conteneur, barres de flotte Planète et Espace (v3.23, D84–D89)
- [x] Dossier militaire mobile (D91, v3.24)
- [x] Minimap commune + visiophone, suivi à droite, barre du bas supprimée, vue Espace embellie (D92 à D95, v3.25)
- [x] Espace corrigé + porte de saut, Composant en veille, suivi hors écran, compagnies en landing pages, BlackMarket (D96 à D100, v3.26)
- [x] Vue Galaxie au dézoom de la vue Espace, PC et mobile (D114, v3.34, publiée le 01/12)
- [x] Galaxie inégale, brouillard au-delà de la porte, terrains et trajets terrestres, symboles de la carte Planète (D115–D118, v3.35, publiée le 01/12)
- [x] Carte Planète en haute définition au zoom, image mobile 1920 × 1200 (D119, v3.36, publiée le 01/12)
- [x] Cartes de surface pré-calculées 3200 × 2000, relief éclairé (D120, v3.37, publiée le 01/12)
- [x] Cartes 4800 × 3000, ombres, forêts, Essaim, dunes, micro-relief au zoom (D121–D122, v3.38–3.39, publiées le 01/12)
- [x] Vers sur chaque planète, horde de Grouillants, flotte terrestre OU aérienne (D123–D126, v3.40, publiée le 01/12)
- [ ] Nouvelles cartes avec obstacles pour les véhicules terrestres + vers des sables (conversation « Cartes », docs/BRIEF-CARTES.md)
- [x] Cartes v3 : miasme invisible de l'atelier corrigé (D172, à publier après le go)
- [x] Cartes v3 : premier aperçu de Teide (carte ×3, 892 emplacements, Métropoles, Capitale, Superviseurs, ruches, 8 états — D173 à D180)
- [x] Cartes v3 : Teide au rendu de l'ancienne Teide, détail jusqu'à K4210, ponts anti-détour (D181 à D184)
- [x] Cartes v3 : correctif du miasme publié dans l'atelier (D185)
- [x] Cartes v3 : Métropoles disposition B, passages naturels sans ponts, tours, mucus, saisons marquées (D186 à D191)
- [x] Cartes v3 : mucus sur la base de l'ancien, saisons adoucies avec bouton (visionneuse), symboles, Métropoles en disposition C (D192 à D195)
- [x] Cartes v3 : passe « qualité » du rendu (vallons creusés, arbres un par un), bouton Marée (D196, D197)
- [x] Cartes v3 : placement — zones de départ retenues (D200) ; Superviseurs, coin infesté, mucus fondu, passe qualité n° 2 (D198 à D202)
- [x] Cartes v3 : passe qualité n° 3, mucus organique, 68 départs par Métropole (D203 à D205)
- [x] Cartes v3 : passe qualité n° 4 et veines du mucus, rendu de Teide figé (D206, D207)
- [x] Cartes v3 : tuiles de Teide et planche « Carte de Teide v3 » prêtes dans l'atelier (D209)
- [x] Cartes v3 : planche « Carte de Teide v3 » publiée dans l'atelier (D210) — à vérifier à l'écran par Preda
- [ ] Cartes v3 : passe qualité n° 5 (dunes, basalte) — essai montré, tuiles à recalculer et republier après le go (D211)
- [ ] Cartes v3 : Vue Planète PC et mobile sur Teide v3 (4 800 × 3 000 u)
- [~] Cartes v3 : Aliare et Celean (un biome très marqué chacune)
- [x] Cartes v3 : tuiles K42 avec marée — les trois planètes publiées le 04/12 (D220)
- [x] Cartes v3 : paquet de données pour le jeu (cartes-jeu/, Teide, Aliare, Celean) remis au Code pour J3 (D221)
- [x] Lignes planétaires (D222) : réseaux équilibrés sans croisement validés pour Teide, Aliare, Celean (cartes-jeu/<planète>/lignes.json, 04/12)
- [~] Lignes planétaires des six autres planètes : tracées le 04/12, à valider par Preda, puis à mettre dans cartes-jeu ; fiche Gameplay (coûts, taxes, part d'Alliance) à faire
- [x] Cartes v3 : outil commun à toutes les planètes, Teide figée telle que publiée (D212, D213)
- [x] Cartes v3, six autres planètes : couleurs comparées, un Essaim par race, une structure par planète (D260 à D271)
- [x] Cartes v3 : Jademe (planète verte, prairies et oasis) et Naesepe (soufre et acide), aperçus complets
- [x] Cartes v3 : Méride (magma), Thalys (cristaux), Veyra (sel / crépuscule / nuit), Ossane (lune grise), aperçus complets
- [x] Cartes v3 des six planètes : tuiles K42 (sans marée) et planches d'atelier publiées (D274)
- [x] Cartes v3 des six planètes : paquets cartes-jeu/ (D275 ; lignes en proposition)
- [ ] Cartes v3 des six planètes : tuiles K42 avec marée
- [x] 4e système Ysmar (D227) : Aurèle, Lazuria, Opaline — cartes validées, paquets cartes-jeu avec lignes, planches d'atelier publiées (06/12)
- [ ] Ysmar : tuiles K42 avec marée (si encore utiles)
- [x] Gisements des 9 planètes et minerai exotique : règles, équilibrage, commandes, taxe, 80 emplacements du lancement et ordre d'installation (D276 à D292, docs/GISEMENTS.md)
- [~] Gisements et exotique dans le jeu (Code, 08/12, D833 à D837) : faits : roches.toml (40 % d'exotique, argent), deux gisements par base, cours selon le stock, 3 zones d'atterrissage, commandes du lundi, taxe votée ; reste : alerte aux habitants et interception par les joueurs (Q-K98), livraison des commandes depuis une escale (Q-K99)
- [ ] Recettes Gen II à V selon les règles D285 (Gameplay puis Code)
- [~] Celean v3 : aperçu complet fait (D214, D217) ; tuiles K42 et planche d'atelier publiées et validées le 03/12 (D219)
- [~] Aliare v3 : nouvelle planète (graine 4112) et aperçu complet faits (D215, D216) ; tuiles K42 et planche d'atelier publiées et validées le 03/12 (D219)
- [x] En-tête façon navigateur, Favoris, notifications minimalistes, BlackMarket en annuaire (D101 à D105, v3.27–3.29)
- [x] Porte discrète, en-tête sur une ligne avec bascule, face-à-face des planètes sur 3 jours, com rapide de Charly, Favoris verrouillés (D106 à D113, v3.30–3.33)
- [x] Écran de bord unique (minimap = visiophone) avec glitchs et pubs des compagnies (D127, v3.41, publiée le 02/12)
- [x] Vue Composant en cartes visuelles (D128, v3.42, publiée le 02/12)
- [x] Vue Composant : emplacements, inventaire dans l'Entrepôt, déplacement d'objets, état de la base et réparation (D129–D130, v3.43, publiée le 02/12)
- [x] Vue Composant en lignes façon Flotte 1, Lance-missiles / Fusionneur / Recycleur (D131, v3.44, publiée le 02/12)
- [x] Vue Composant en tableau de bord après audit (D132, v3.45, publiée le 02/12)
- [x] Vue Composant adaptée aux résolutions moyennes (D133, v3.46, publiée le 02/12)
- [x] Vue Composant : palette réduite, tuiles par famille (D134, v3.47, publiée le 02/12)
- [x] Page Résumé de l’avant-poste, vue Composant allégée (D135, v3.48, publiée le 02/12)
- [ ] Lien vers le Résumé de l’avant-poste depuis la barre de navigation (NavRail) et la vue Lieu
- [x] Résumé intégré à la vue Composant, fiche objet dans l’écran de bord (D136, v3.49, publiée le 02/12)
- [x] Sans surcadence, inventaire grisé, « Mettre dans » (D137, v3.50, publiée le 02/12)
- [x] Familles Ligue Worker / Craft, Tour de drones, sans Caserne, case libre (D138, v3.51, publiée le 02/12)
- [x] Vue Lieu (IsoBase) : retirer Caserne et Tourelle, ajouter la Tour de drones (v3.57, D144, 03/12)
- [x] Vue Espace : secteur Hélia à 3 systèmes (Orvande, Kessir), 6 nouvelles planètes, portes de saut (v3.58, D145, 03/12)
- [x] Page de la Centrale dans la vue Composant, MW, Entrepôt au poids, améliorer + recharge, base neuve au niveau 0 (D140, v3.53 publiée le 03/12 à 10 h 49)
- [x] Améliorer / rétrograder dans l’écran de bord, réglages épurés, en-tête fixe des compagnies, écran brouillé + pubs en vue Composant (D139, v3.52, publiée le 02/12)
- [x] Pubs in-game : 14 spots animés (impériaux, compagnies, piratés), carré et 16:9, canevas à part (D406, 05/12)
- [x] Pubs v2 : images, personnages, culte impérial fanatique, 17 spots (D407, 05/12)
- [x] Pubs v3 : Empire glorifié, gothique français, Essaim, bulletins des saisons, 22 spots (D408, 05/12)
- [x] Pubs v4 : Empire en affiches de recrutement façon Helldivers (D409, 05/12)
- [x] 46 pubs avec rôles et messages cachés, docs/PUBS.md (D410, 05/12)
- [x] Pubs refaites en photo, ton adulte (D411, 05/12)
- [x] Pubs : autocritique appliquée + 15 nouveaux spots, 61 au total (D412, 05/12)
- [x] Pubs : spots ralentis à 15 s + radio, enseignes, visiophone, petites annonces (D413, 05/12)
- [x] Pubs : Impératrice jamais nommée, prière de 18 h, emblème refait, 28 nouveaux spots (D414–D417, 05/12)
- [x] Pubs : transitions variées entre les spots et dans chaque spot (D418, 05/12)
- [x] Pubs : audit des 89 spots, corrections (D419, 05/12)
- [x] Pubs : actualités des secteurs hors d'Hélia, carte des secteurs (D421, 05/12)
- [x] Pubs : affichage optimisé, même rendu (D422, 06/12)
- [x] Pubs : Atlas impérial des mondes, les 9 nouvelles surfaces (D423, 06/12)
- [x] Pubs : nouvelles pistes (faits divers, médailles, pub détournée, avant/après) et réclames rétro PrédaCola (D424, D425, 06/12)
- [x] Pubs : l’âge d’or, suite (9 réclames rétro, films de Défense civile, néons) (D426, 06/12)
- [x] Pubs : audit des 34 dernières pubs (D427, 07/12)
- [x] Pubs : La Gazette de la Lisière, pixel art (D428, 07/12)
- [x] Pubs : DA unifiée des dernières séries (D429, 07/12)
- [x] Pubs : réclames rétro et Gazette illustrées d’images (D430, 07/12)
- [x] Pubs : défauts du détecteur de design corrigés (D431, 07/12)
- [x] Pubs : remises au lore du jeu actuel (D432, 23/12)
- [x] Pubs : rendu amélioré, 13 itérations (D433, 23/12)
- [x] Pubs : vérification du lore finie, radio, visiophone et néons revus (D434, 23/12)
- [x] Pubs : dix nouvelles pubs, 161 au total (D435, 23/12)
- [x] Pubs : images du jeu et rendu refait, 16 itérations (D436, 23/12)
- [x] Pubs : audit pub par pub, 145 gardées, 16 écartées, mises en page, logos, images créées, séries (D437 à D441, 23/12)
- [x] Pubs : univers sans IA, vrais modèles 3D du jeu, 147 pubs (D442 à D448, 23/12)
- [x] Pubs : planche 2 « La saison des ligues », douze pubs grand format, 159 au total (D449 à D451, 23/12)
- [x] Pubs : page 2 du canevas, visionneuse et douze pubs de plus « Un mot suffit », 171 au total (D452, D453, 24/12)
- [ ] Pubs : bible visuelle + images phares, montage en plans, son (PUBS.md § 8)
- [ ] Pubs in-game dans la maquette principale (écran de bord) puis dans le code
- [x] Vue Composant mobile (MobileGestion) remise à jour : mêmes bâtiments, recharges, Centrale mobile (D140, v3.53 publiée le 03/12)
- [x] Minimap / visiophone / suivi sur mobile (écran de bord mobile sans minimap, v3.60, D147)
- [ ] Com rapide des équipiers sur mobile (avec la minimap mobile)
- [x] Vue Espace : astres refaits, soleils, brume et astéroïdes, triangle de 3 systèmes, 3 portes par système (v3.61 à v3.65, D148–D149, D400–D402)
- [x] Galaxie : centrée sur Hélia, factions de l'Empire, secteurs perdus, Essaim probable (v3.66 à v3.68, D403–D405)
- [x] Vue Composant : inventaire filtré, noms, deux étages ; bannières plus hautes (v3.66, D403)
- [ ] Inventaire filtré sur mobile (MobileGestion)
- [ ] BlackMarket sur mobile
- [ ] Prologue jouable en maquette (parcours complet d'un débutant)
- [~] Version mobile de ces écrans (accueil Lieu, Résumé, Capitale, Planète, Composant, Flottes, Métropole, Journal, Espace — v3.10)
- [x] Liste des images à produire (format, descriptions prêtes à coller) → `docs/IMAGES-A-PRODUIRE.md`
**Terminé quand** : tu valides le look sur PC et sur téléphone.

## Gameplay (conversation « Gameplay », depuis le 03/12/2026)
- [x] Cahier des charges des bâtiments → fiches chiffrées (BIBLE §5.4, §8.7) et décisions D300 à D314
- [x] Banc d'essai jouable de la Centrale (maquettes/banc-centrale/BancCentrale.html)
- [x] Banc publié sur le canevas « Bancs d'essai Gameplay » (03/12, go de Preda) — mobile à vérifier par Preda
- [x] Centrale v2 tranchée (lignes pompe → chaudière → turbine, niveau 0 offert, priorités, AUTO) — D316 à D320
- [x] Page « La Centrale en jeu » PC + mobile (maquettes/centrale-en-jeu/)
- [x] « La Centrale en jeu » publiée sur le canevas des bancs (03/12, 9 h 47, go de Preda) — à vérifier à l'écran par Preda
- [x] Centrale v2.1 : charbon au départ, outils (Régulateur = AUTO), réglage à valider + verrou 5 min — publiée le 03/12 à 10 h 15
- [ ] Bancs d'essai suivants : chaîne Foreuse → Raffinerie → Fonderie → Façonneuse ; Entrepôt au poids ; recharges d'amélioration
- [ ] Échelle des TX (revenus du minerai vs coûts) pour recaler prix et coûts d'amélioration
- [x] Reporter D308–D309 (Façonneuse unique, famille Industrie, bâtiment de ligue) dans la vue Composant — fait le 03/12 (D140, v3.53 publiée)

## Phase 2 — Socle technique
- [x] Choix technique confirmé : Rust + Svelte + PostgreSQL, construit sur GitHub Actions (D324, 03/12/2026) ; départ : docs/BRIEF-CODE.md
- [x] Plan technique vérifié avant de coder (D501, ajustements dans PLAN-RUST §13) — 03/12
- [x] Dépôt GitHub `Leonessa2/Fondation` (structure du PLAN-RUST §1, premier envoi le 03/12)
- [x] Dépôt et image : **publics**, choix de Preda le 03/12 (D515) — rien de sensible dans le dépôt, jamais
- [x] Serveur (Rust) + base PostgreSQL + interface (Svelte) qui se parlent — vérifié en local dans l'image Docker (03/12)
- [x] Moteur de règles partagé serveur / navigateur (WebAssembly) : chaîne prouvée de bout en bout (03/12)
- [~] Comptes joueurs : inscription, mail de confirmation, connexion, mot de passe oublié — codés et testés (31 tests) ; envoi réel des mails à vérifier en ligne
- [x] Tests et image Docker sur GitHub Actions (`ci.yml`) — construction verte le 03/12 (8 min 18 s), image `ghcr.io/leonessa2/fondation:test` publiée
- [~] Mise en ligne automatique (GitHub Actions → Coolify) sur un sous-domaine de test — demandée au projet « Serveur & domaines » (MESSAGE LaPoste du 03/12, 16 h 45)
- [ ] **J1 fini quand** : l'adresse de test affiche l'accueil et on peut s'inscrire, recevoir le mail, confirmer, se connecter, se déconnecter
- [~] J2 — la base (bâtiments au niv 0, Centrale, production, Entrepôt, Métropole) — **codée et jouée en local le 03/12** (D517 à D521) : 14 bâtiments, Centrale complète (lignes, outils, combustible, réglage, usure, réparation), Foreuse → Raffinerie → Fonderie → Façonneuse, Recycleur, Entrepôt au poids, Métropole (achats et ventes immédiats), classement, « Premiers pas », PC et téléphone. **Écrans refaits sur la maquette le 03/12 au soir (D522, D523)**, à voir par Preda. Reste : la voir en ligne (adresse de test) ; chiffres provisoires à régler par le Gameplay (Q-K7)
- [~] J2 bis — début de partie scénarisé — **04/12 : visiophone, fin du GPU (D527), puis prise en main refaite en 10 étapes — Hexatag, Centrale, Entrepôt, vente à Sellr par cargo (taxe, course, décompte), Canal Radio, Foreuse, robots d'entretien — codée et jouée en local (D529), puis deuxième version en 18 étapes avec Quais, pilote de Sellr, Repair, équipe de maintenance, retaper, charge et Spatioport (D530), puis troisième révision de mise en scène en 21 étapes — répliques qui suivent les gestes, apparitions au bon message, tout dans le visiophone, dégâts généraux de la base (D531), et finitions — textes pour téléphone, chiffres expliqués, deuxième vente accompagnée, confirmation pour passer (D532), puis quatrième série de retouches — cadres, glitch, fiche des robots dans le visiophone, stockage de la Foreuse à vider (D533)** ; reste : suite du scénario après l'étape 47 (déchets faits, D552) ; achats par cargo (D553) et vitesse du temps (D556) faits le 05/12 — (retour de Preda du 03/12, D524, docs/SCENARIO-DEBUT.md) : départ à 3 bâtiments, plus de GPU, minimap / visiophone avec l'IA, ventes livrées par cargo et Quais, Repair, « retaper » au lieu d'« améliorer », boutons des vues en haut
- [~] J3 — carte de Teide v3, Buggy, déplacements, Essaim — **en partie** : carte et missions (D541), flottes, Buggy, trajets et horde (D544 à D547), gisements à prospecter (D555, provisoire) ; reste : combats, marées, autres planètes
- [ ] J4 — ouverture aux amis (adresse définitive, sauvegardes, classement, page d'état)
- [ ] Sauvegarde automatique de la base
- [ ] Wiki admin généré automatiquement depuis les données du jeu
**Terminé quand** : tu crées un compte en ligne et tu vois ta base (vide).

## Phase 3 — Première boucle jouable (solo)
- [ ] Installation de la base sur la carte (règles d'implantation)
- [ ] Bâtiments de départ (livrés par Agency) : Commandement, Centrale, Entrepôt, Foreuse
- [ ] Amélioration immédiate + temps de recharge, rétrogradation (80 %) (D301)
- [ ] Robots miniers → minerai dans l'Entrepôt (même hors connexion)
- [ ] Vente à Sellr avec cargo et délai ; TX ; achats chez Coop Minière
- [x] Canal Radio : notifications et historique réels — journal du moteur, même hors connexion (D610) ; tchat planétaire, filtres et sourdine de l'Ambassade (D806) ; restent les autres fréquences
- [ ] Prologue (tutoriel) et Chapitre 1
**Terminé quand** : un joueur peut jouer une semaine seul et progresser.

## Phase 4 — Véhicules, équipage, carte
- [ ] Carte d'une planète (régions, Métropoles, Superviseurs, bords reliés, coordonnées progressives) — repères de la maquette v4 : formes, couleurs, taille selon le zoom, piles, ligue (D612) ; nouvelle horde (D613) ; Essaim par planète (D614), tailles de la maquette (D616) ; dangers animés avec effets provisoires (D615) ; véhicule pris par la marée et remorquage (D695) ; reste la balise de détresse et les hordes qui marchent
- [ ] Véhicules à modules, Spatioport et emplacements de flottes, porte-vaisseaux
- [ ] Déplacements en surface (vitesse du plus lent, arrêts, changement de cap)
- [~] Équipage : compétences, fatigue, repos ; cartographie et points d'intérêt — Graham (Navigation) et Charly (Cartographie des gisements) codés (D609) ; points d'intérêt repérés en route et récupérés en soute (D611) ; reste Okoro, Ilsa
- [ ] Fenêtre unique de cargaison
- [ ] Découpage éventuel en plusieurs projets Claude (voir ORGANISATION)

## Phase 5 — Industrie et commerce
- [ ] Fonderie, Raffinerie, Façonneuse, Assembleur, Atelier (plans), «Fusionneur»
- [ ] Comptoir, offres d'échange, boutiques Worker et Trader, livraisons par cargo
- [ ] Centre de recyclage (occasion)
- [ ] Ligues (adhésion, objets offerts / réservés)

## Phase 6 — Conflit
- [ ] Espionnage (drones, fréquences protégées)
- [ ] Combat par échanges simultanés + rapport détaillé ; état 0 % et rapatriement ; réparation — premier combat codé (D603, D604, D606, D607, D608) : une flotte terrestre armée contre une ruche de l'Essaim, envoyée depuis la carte, replay de la maquette, réparation à la base ; le rapport détaillé salve par salve ; les vagues de l'Essaim contre la base, défendue par les tourelles du Périmètre ; la horde qui atteint la base prend un bâtiment, qu'on reprend contre des TX (D694) ; reste les combats entre joueurs et aériens
  - Maquette des replays de combat prête et validée (05/12/2026) : maquettes/combat/combat_replay.html (6 écrans, décor du vrai lieu) — à utiliser ici
- [~] Défenses, missiles, couverture Support, météo — couverture d’un voisin codée (D689) : la flotte défend sa base pendant les raids ; prime Support (D804), la tempête qui gêne les tirs (D810) ; restent les missiles
- [ ] Protection débutant, grades, délais entre raids, raids coordonnés d’1 minute et sécurisation de la base (D35)
- [ ] Attaques au sol : Caserne, unités au sol, plan de base et replay (D31, D32)
- [~] Interception des flottes en vol, détection par radars et ligue Support, soute perdue à 0 % (D40) — pillards interceptés en route (D688), embuscade (D691), radar de bord qui prévient le pillard (D692), demi-tour du pillard (D693) ; reste la portée du radar, les livraisons
- [ ] Superviseurs, contrebande, Avis de Recherche — contrebande et Avis de Recherche codés (D601, D602) ; alerte du Superviseur à la colonie visée par un pillard et à toute la planète (D605, codée D808, D809)

## Phase 7 — Les trois planètes
- [ ] Orbites et sauts interplanétaires, carte 3D du système — premier saut codé (D598) : Aliare et Celean, durée selon les orbites, carburant ; vue Espace cinématique en 3D et vue Galaxie de la maquette v4 dans le jeu (D816) ; sabotage des Superviseurs d'une planète rivale, PNN (D817) ; reste les autres systèmes
- [ ] Minerai exotique, commerce entre planètes — vente de l'exotique en escale codée (D598) ; reste le stock partagé, la taxe du Parlement, l'interception
- [ ] Effort de Guerre hebdomadaire (drapeaux, Flag Points, bonus)
- [ ] Parlement, lois, trésor, ambassadeur, aides publiques

## Phase 8 — Monde vivant
- [~] Événements (tempêtes, biomasse, purificateurs, révolution, blackout…) — Blackout de la Capitale codé (D811) et Relais NNN blindé (D812) ; la tempête déterre des trésors (D813) ; les vers des sables qui chassent les flottes au sol, vus par leurs vibrations (D820, remplace D814 et D819) ; Tempête solaire, feux et pluie (D815)
- [ ] Bourse des compagnies et règles cachées
- [~] Personnages RP, publicités, voix planétaire (Angie), NNN — pubs en maquette : 337 pubs, univers sans IA, vrais modèles 3D, 190 en grand format avec leur visionneuse (D442 à D478, 25/12) ; 319 badges dessinés : 129 en ligne (88 automatiques, 41 de l'équipe d'animation ; D454, D456, D460, D1740), 145 programmés en local, envoi à demander (D475, D479, D1748), 45 de plus à valider par Preda (D480) ; reste l'écran de bord du jeu
- [~] Capitale et infrastructures planétaires — bâtiments de la Capitale en vue Composant, Régie des réseaux (électricité, eau, gaz) branchée à la Centrale (D697), Décrets et registre des lois (D698), Effort de Guerre première version (D699) et bonus de la gagnante (D800), Classements (D801, Workers et Supports comptés D802, colonne « 7 J » D803), prime Support votée au Parlement (D804), chemin des drapeaux en transit (D805), tchat planétaire (D806), taxe des Superviseurs (D807), Blackout (D811), Relais NNN blindé (D812)

## Phase 9 — Sortie
- [ ] Bêta fermée puis ouverte, équilibrage
- [ ] Paiements (club AG, abonnements) et mentions légales (CGU, RGPD)
- [ ] Application mobile (Android, iOS)
- [ ] Version bureau et page Steam
