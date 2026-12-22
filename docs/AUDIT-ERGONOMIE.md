# Audit ergonomie et confort de jeu : général, puis vue par vue (21/12/2026)

Demande de Preda, 21/12 : « te contenter de travailler sur le plan d'abord », un audit général, puis un par vue ou page du jeu,
« le chat, le header, le panneau latéral, les menus de configuration ». Ce document est le plan ; **il est codé depuis (D1430, D1432), sauf les restes de la partie 9**. Il complète `AUDIT-MOBILE.md` (constats **M1 à M25**, rappelés ici par leur numéro).

**Méthode** : le jeu d'essai local, sur une copie jetable de la base (effacée depuis). Colonie avancée EssaiVue, à laquelle ont été
ajoutés les bâtiments qui lui manquaient. PC en 1366 × 768 et 1024 × 768, téléphone en 375 × 812.
**Second passage, 21/12** (Preda : « es-tu certain d'avoir fait l'audit sur l'ensemble du jeu ? ») : non, le premier avait sauté des pages.
Vus depuis, avec les droits d'administration : flotte à la base, attaque d'une ruche, saut, escale, raid, rapport de combat ; les
15 enseignes et leurs services ; chaque service de la Capitale ; Superviseurs, bastions, couvées, camp de marché noir, Gouvernement,
panneau d'essai. Les constats ajoutés sont surtout en 1.3, 4.3, 4.4, 5.2, 5.3 et dans la partie 6.
**Toujours pas vu** : un raid mené jusqu'au bout et l'interception d'un pillard (aucune colonie à attaquer sur la copie), la
réinstallation d'une colonie détruite, le prologue et la prise en main (déjà dans `AUDIT-PRISE-EN-MAIN.md`), un vrai téléphone.

**Lecture des tableaux** : **P1** bloque ou trompe le joueur · **P2** le ralentit chaque jour · **P3** finition.
« PC », « Tél. » ou « Tous » dit où le problème se voit.

---

# Partie 1. Audit général

## 1.1 Verdict

Le jeu explique bien ses règles et chaque page a une vraie identité. Ce qui fatigue, c'est **tout ce qui entoure la page** : le
visiophone la recouvre, les alertes se répètent à trois endroits, la pastille de la radio annonce des messages qu'on ne trouve pas,
et les mêmes gestes ne se font pas de la même façon d'une page à l'autre. Sur téléphone, s'ajoutent les blocages de l'audit mobile.

## 1.2 Les dix problèmes qui reviennent partout

| N° | Priorité | Constat | Principe proposé |
|---|---|---|---|
| **G1** | P1 · PC | **Le visiophone recouvre la page**, et replié, son onglet cache encore du texte. Preda (D1429) : il s'ouvre **par-dessus**, pour ne pas déformer la page | Il reste par-dessus. Replié, il ne cache plus rien et ne se rouvre pas seul (V1, V2) |
| **G2** | P1 · Tous | **La même alerte à trois endroits.** Les cinq points de « À faire » sont répétés mot pour mot dans les conseils, puis par des points de couleur dans la barre des bâtiments | Un problème, une seule liste. Le visiophone garde ce que la page ne dit pas (flottes, attaque) |
| **G3** | P1 · Tous | **Les compteurs trompent.** La pastille de la radio compte les livraisons et même les actions du joueur, que la radio n'affiche plus ; un message de tchat, lui, ne la fait pas monter | Une pastille ne compte que ce qu'on trouve en l'ouvrant |
| **G4** | P1 · Tous | **La base ne se relit pas seule** (M5) | La relire au retour sur le jeu |
| **G5** | P1 · Tél. | **On se perd** : retour à la base, pages ouvertes au milieu, bouton Retour (M4, M6, M7) | Trois règles : la base à un toucher, une page s'ouvre en haut, Retour ferme d'abord ce qui est ouvert |
| **G6** | P2 · Tous | **L'attente et la panne se ressemblent.** L'échec s'écrit en une ligne discrète, sans bouton « Réessayer ». Une action lancée pendant qu'une autre est en cours est ignorée sans un mot | Un même encart d'erreur avec « Réessayer » ; le bouton touché montre qu'il travaille |
| **G7** | P2 · Tous | **Des pages vides sans explication** : onglet « Fonctionnement » vide pour la Caserne, le Radar et la Gare ; un bâtiment absent ouvre le résumé sans dire pourquoi | Toute page vide dit pourquoi, et ce qui l'ouvre |
| **G8** | P2 · Tous | **Des icônes sans nom** : barre des bâtiments (22 au plus), barre des enseignes, vues. Le nom ne vient qu'au survol, donc jamais sur téléphone | Le nom sous l'icône, ou au moins celui de la page ouverte et du problème |
| **G9** | P2 · Tous | **Trop de gestes pour ce qu'on fait tous les jours** : pas d'action groupée, pas de « refaire comme hier », le retour demande de faire le tour des bâtiments | Voir 1.4 |
| **G10** | P3 · Tous | **Des noms de code à l'écran** : « missile_assaut », « contremesure », « gen_bouclier », « radar_perimetre » (Fusionneur), « residence » (Infrastructures), « NNN NNN : », « Couvée n° 440320 », « (provisoire : comme un atelier, en attendant les bras) » | Une relecture des textes, page par page |

## 1.3 Deux pannes trouvées en route (corrigées le 21/12, D1430)

### Panne 1 : EDG

**La page EDG de la Capitale ne répond pas** : « L'Effort de Guerre ne répond pas. Réessaie dans un instant. » Le serveur s'arrête
sur une erreur à chaque demande (`/api/effort`, `donnees.rs:200`). Cause vérifiée sur la copie : des colonies créées avant D1418
gardent encore la Tour de drones ou l'Atelier des véhicules, qui n'ont plus de fiche. Ces deux bâtiments retirés des colonies de la
copie, la page a répondu aussitôt. **Une seule ancienne colonie suffit à couper la page pour toute la planète** ; le site de test
peut donc être touché (non vérifié). À faire : nettoyer les anciennes colonies au passage de version, et ne plus s'arrêter sur un
bâtiment inconnu.

### Panne 2 : le combat contre une ruche montre une fausse bataille, sans sortie

Après « Attaquer la ruche », le jeu affiche une **bataille de démonstration** (« Vasco contre Leonessa », avec le menu « Sol contre
sol, Air contre air… ») à la place du combat du joueur. Il n'y a **ni ✕ ni [Échap]** : on ne peut que recharger la page. Le rapport
détaillé montre la même fausse scène, au-dessus du vrai bilan.
Cause vérifiée : le ralenti (`public/combat/replay.js`) refuse tout combat où figure une unité qu'il ne connaît pas, et il ne connaît
ni les **Aiguillons** ni les **Sporuleurs**, les défenses des couvées. Il retombe alors sur sa démonstration. À faire : lui apprendre ces
deux unités, ne plus jamais montrer la démonstration dans le jeu, et garder ✕ et [Échap] dans tous les cas.

## 1.4 Le confort de tous les jours : ce que fait un joueur qui revient

| Moment | Aujourd'hui | Proposé |
|---|---|---|
| Il ouvre le jeu | La page de la base, sans ce qui s'est passé en son absence ; l'historique est dans le Dossier | **« Pendant ton absence »** : attaques, livraisons, stockages pleins, flottes rentrées, une ligne chacun, un lien ; en tête de l'avant-poste (D1429) |
| Il remet la base en marche | Un bâtiment après l'autre | Les solutions de « À faire » agissent sur place quand c'est possible (charger la Centrale, tout ranger) |
| Il vend | Il coche chaque objet à chaque fois | « La même vente que la dernière fois » |
| Il rachète du combustible, des munitions | Il refait son panier | « Le même panier » par enseigne |
| Il change de bâtiment | Barre d'icônes, ou les touches `[` et `]`, écrites nulle part | Raccourcis affichés entre crochets (D390) et une page qui les liste |
| Il cherche une règle | Rien : le Wiki est réservé à Preda (D1325) | **Rien : il découvre seul** (D1429). En échange, chaque refus dit sa raison (G7) |
| Il change d'appareil | Favoris, volume, conseils, carnet replié restent sur l'ancien | Réglages gardés avec le compte |

---

# Partie 2. Le cadre du jeu

## 2.1 En-tête

**À garder** : cinq chiffres toujours visibles, chacun mène à sa page sur PC (D1416) ; le rouge quand ça manque.

| N° | Pr. | Où | Constat | Proposition |
|---|---|---|---|---|
| E1 | P2 | Tél. | Chiffres intouchables, sans explication (M18) | Même lien que sur PC |
| E2 | P2 | Tous | Énergie : demandé / produit ici, l'inverse au Résumé (M19) | Un seul ordre partout : celui de l'en-tête (D1357) |
| E3 | P2 | Tous | « État » et « Dégâts » côte à côte : 68 % et 0 %, sans qu'on voie la différence (expliquée seulement au survol, sur PC) | L'explication au toucher aussi ; Dégâts seulement s'il y en a |
| E4 | P2 | Tous | Aucune trace de l'attaque annoncée une fois l'avis de 6 s parti, sauf dans « À faire » | Un compte à rebours dans l'en-tête tant que la vague est en route |
| E5 | P3 | Tél. | Le nom de la colonie est coupé et répète ce que le joueur sait | Garder le titre pour le lieu : « Base », « Centrale » |
| E6 | P3 | PC | Le globe échange les chiffres contre une barre d'adresse : on perd ses ressources de vue | Barre d'adresse sous l'en-tête, ou dans les Favoris |

## 2.2 Menu du compte, Favoris, Réglages

| N° | Pr. | Où | Constat | Proposition |
|---|---|---|---|---|
| C1 | P1 | Tél. | Bouton de 24 px, posé sur l'avatar qui mène ailleurs (M10) | Toucher l'avatar ouvre le menu ; « Mon dossier » en est la première ligne |
| C2 | P2 | Tous | Un seul réglage (les conseils). Le volume est dans le smartphone, absent du téléphone (D1354) : **le joueur mobile n'a aucun réglage du son** | Une page Réglages : musique, effets, qualité de la carte, conseils, taille des textes, notifications |
| C3 | P2 | Tous | « Quitter » déconnecte au premier toucher | Demander confirmation |
| C4 | P3 | PC | Favoris vides : l'aide parle d'une étoile dans une barre d'adresse cachée | L'étoile dans le titre de chaque page |
| C5 | P3 | Test | « Recommencer à zéro » juste sous « Mon dossier » (serveurs d'essai) | Le descendre sous « Quitter » |

## 2.3 Canal Radio (le chat)

**À garder** : trois fréquences claires, coordonnées touchables, envoi rapide sans perdre le clavier.

| N° | Pr. | Où | Constat | Proposition |
|---|---|---|---|---|
| R1 | P1 | Tous | Pastille « 9+ », puis « Personne n'a encore parlé » : elle compte des événements rangés dans l'Historique (G3) | Pastille par onglet ; les événements de la base comptent à part, vers l'Historique |
| R2 | P1 | Tous | Un nouveau message de tchat ne se voit que radio ouverte | Compter tchat et ligue, même radio fermée |
| R3 | P2 | Tous | S'ouvre toujours sur « Planète », même si la nouvelle est ailleurs | Ouvrir sur l'onglet qui a du nouveau, sinon le dernier utilisé |
| R4 | P2 | Tous | Le plus récent en haut, le champ de saisie en bas : on écrit loin de ce qu'on lit | Le plus récent en bas, comme toutes les messageries |
| R5 | P2 | Tous | Un nom de joueur n'ouvre rien : ni dossier, ni réponse, ni moyen de le faire taire ou de le signaler | Toucher un nom : dossier, le citer, le faire taire, signaler |
| R6 | P2 | Tous | Infos : la même annonce de marée de six lignes revient à chaque marée et noie le reste | Une ligne pour ce qui se répète, le détail au toucher ; filtre « près de ma base » |
| R7 | P3 | PC | Ouverte, elle pousse la page (G1) ; en 1024 px, page et visiophone se chevauchent | Sous 1 280 px, radio et visiophone s'excluent |
| R8 | P3 | Tél. | Champ à 14 px (l'iPhone zoome), bouton de 36 px, aucun séparateur de jour | 16 px, 44 px, une ligne par jour |
| R9 | P3 | Tous | « NNN NNN : », lien « Carte » en plus des coordonnées déjà touchables | Une fois la source, un seul lien |

## 2.4 Colonne de gauche (possessions et vues) et barre du bas

| N° | Pr. | Où | Constat | Proposition |
|---|---|---|---|---|
| L1 | P1 | Tél. | La rangée des lieux n'existe que sur la base (M4) et ses noms sont coupés (M12) | La même rangée partout, nom sous l'image |
| L2 | P2 | PC | Les vues sont quatre ronds sans nom ; la 3ᵉ, « Lieu », est fermée depuis le début (M20) | Un nom sous chaque rond ; « Lieu » caché tant qu'elle est fermée (Q-MOB2) |
| L3 | P2 | PC | Sur Infrastructures, « Infra. » et « Métro » sont allumés ensemble : la page n'est pas une possession, l'ancienne reste active | Une seule case allumée |
| L4 | P2 | Tous | Rien ne dit l'état d'une possession : la flotte à sec ressemble à une flotte prête | Un point de couleur sur la vignette, comme pour les bâtiments |
| L5 | P3 | PC | Un grand vide sépare la flotte des lieux de l'État | Rapprocher, ou nommer les deux groupes |

## 2.5 Visiophone, conseils et avis

**À garder** : une décision se prend toujours au même endroit, avec l'avant et l'après.

| N° | Pr. | Où | Constat | Proposition |
|---|---|---|---|---|
| V1 | P1 | PC | Un nouveau conseil sur une flotte le rouvre après qu'on l'a replié | Il s'ouvre par-dessus la page (D1429), mais replié = replié : une pastille « 1 conseil » sur l'onglet |
| V2 | P1 | PC | **Replié, son onglet cache encore** : « Ton solde 60 212 » coupé dans toute la Capitale, bouton « 7 jours » de Sellr recouvert | L'onglet dans la marge de la page, jamais dessus |
| V3 | P1 | Tél. | Conseils absents (M8), formulaire du Comptoir absent (M1) | Tout ce que montre le visiophone du PC doit exister sur téléphone : une liste à tenir à chaque lot |
| V4 | P2 | Tous | Les conseils recopient « À faire » (G2) | Sur la page de la base, ne garder que flottes et attaques |
| V5 | P2 | Tous | L'objet « en main » suit d'une page à l'autre : au téléphone il cache les deux tiers de chaque page suivante (M7) | Une ligne fine « En main : ROBX Gen I », qu'on déplie ou qu'on repose |
| V6 | P2 | Tous | Les avis recouvrent (M9), durent tous 6 s, qu'il s'agisse d'une attaque ou d'une réussite | Réussite 3 s ; danger jusqu'au toucher ; jamais sur un bouton |
| V7 | P3 | PC | « Remorquer · 300 TX » part au premier clic alors que c'est payant | Montrer le solde après, dans le bouton |

## 2.6 Smartphone (PC)

| N° | Pr. | Constat | Proposition |
|---|---|---|---|
| S1 | P2 | Cinq applications sur huit sont fermées : Bloc-note, Messages, Calculs, AG, Réglages | N'afficher que celles qui s'ouvrent, ou en ouvrir deux d'abord : Réglages (C2) et Bloc-note |
| S2 | P3 | Il recouvre le visiophone et ses conseils | Il s'ouvre à la place du visiophone |

---

# Partie 3. La base

## 3.1 Avant-poste (page d'accueil du jeu)

**À garder** : le compte des points à regarder, « À faire » avec son bouton, le carnet et ses « Y aller ».

| N° | Pr. | Où | Constat | Proposition |
|---|---|---|---|---|
| B1 | P2 | PC | Visiophone ouvert, il cache la 2ᵉ colonne (énergie, CPU, entrepôt, combat) | Rien de vital seulement à droite : ces chiffres sont déjà dans l'en-tête |
| B2 | P2 | Tous | « La Centrale n'a plus de combustible » et « Énergie insuffisante » : deux lignes, une seule cause | Une ligne par cause ; les conséquences en dessous |
| B3 | P2 | Tous | L'attaque imminente est en dernier, après l'Entrepôt | Trier par urgence, l'attaque en tête |
| B4 | P2 | Tél. | « À faire » vient après le carnet, l'état et quatre chiffres : il faut défiler | « À faire » d'abord, le reste ensuite |
| B5 | P2 | Tous | « État 68 % » en grand, puis « Bâtiments 68 % » : le même chiffre deux fois | Le grand chiffre, puis seulement ce qui le fait baisser |
| B6 | P3 | Tous | « Au combat » prend un quart de la page en temps de paix | Replié, ouvert quand une vague est en route |

## 3.2 Barre des bâtiments et présentation commune

**À garder** : titre, phrase, état et verdict toujours à la même place ; onglets par étape ; inventaire utile en bas.

| N° | Pr. | Où | Constat | Proposition |
|---|---|---|---|---|
| P1a | P1 | PC | Colonie complète : 22 icônes sans nom, les dernières sous le visiophone | Noms au-dessus de 1 600 px ; sinon groupées par famille, comme au téléphone |
| P1b | P1 | Tél. | Pas d'onglets : tout le bâtiment à la suite. **Assembleuse 25 écrans**, Centrale 7, Fonderie 7 (M15) | Les onglets du PC dans l'accordéon |
| P1c | P2 | Tous | Le verdict se répète : bandeau orange, statut sous le titre, point sur l'onglet, puis étiquette de la ligne | Le bandeau dit la cause et porte le bouton qui la règle |
| P1d | P2 | PC | L'inventaire du bas occupe une bande pour dire « Rien dans l'Entrepôt ne sert dans ce bâtiment » | Le cacher quand il est vide |
| P1e | P2 | Tous | « Voir tout le stockage › », « Ouvrir › » : du texte seul pour les gestes les plus fréquents | De vrais boutons, « Vider vers l'Entrepôt » sur la carte du stockage |
| P1f | P3 | Tous | La grande scène animée passe avant les commandes (Fonderie, Façonneuse, Assembleuse, Constructeur) | Moins haute, ou après les lignes |

## 3.3 Bâtiment par bâtiment

| N° | Pr. | Bâtiment | Constat | Proposition |
|---|---|---|---|---|
| B-COM | P2 | Commandement | « Place libre » ne dit pas comment trouver un opérateur | Un lien vers l'enseigne qui recrute |
| B-CEN1 | P1 | Centrale | À l'arrêt, l'alerte demande de « monter la charge ou ajouter une ligne », alors qu'il manque du combustible | Le conseil suit la vraie cause, avec « Charger » |
| B-CEN2 | P2 | Centrale | Trois boutons « Réglages » voisins (nappe, pompes, abonnement) | « Régler la nappe », « Régler les pompes »… |
| B-CEN3 | P2 | Centrale | Changer d'onglet laisse au visiophone les réglages de l'étage précédent (Pompes affichées sur l'onglet Niveau) | L'onglet referme le réglage qui n'est plus le sien |
| B-CEN4 | P3 | Centrale (Tél.) | Repères de la jauge superposés (« 68 » sur « 74 MW ») | Un seul repère écrit |
| B-ENT1 | P2 | Entrepôt | La surcharge est dite trois fois à la suite, sans bouton | Une fois, avec « Vendre » et « Ranger » |
| B-ENT2 | P2 | Entrepôt | Ni recherche, ni tri par poids ; 13 filtres sur deux rangées | Tri « le plus lourd d'abord », une recherche, moins de filtres |
| B-ENT3 | P2 | Entrepôt | Un objet à la fois | Sélection de plusieurs objets : vendre, charger, mettre au rebut |
| B-QUA | P2 | Quai | « Aucun véhicule posé à la base » en grand, alors qu'une flotte existe ailleurs | Dire où elle est, avec « Voir » |
| B-SPA | P3 | Spatioport | « Actif / désactivé » n'est expliqué que par une note en bas | Le dire dans la case vide |
| B-EXC1 | P1 | Excavation (Tél.) | « Profondeur et recherches » coupé (M14) | Empiler |
| B-EXC2 | P2 | Excavation | Réglages : « En cours » écrit par-dessus « Sous-sol de Teide » | L'étiquette sous le nom |
| B-EXC3 | P2 | Excavation | « Voir tout » pour 0 kg, et une ligne arrêtée sans la cause sur sa carte | « À l'arrêt : CPU » sur la ligne |
| B-RAF | P2 | Raffinerie | À vide, « rien n'est chargé » : le bouton est dans un autre onglet et dans la barre du bas | « Charger tout le minerai » dans le bandeau |
| B-FON | P2 | Fonderie | « Moule lingot · fer, pour la ligne 1 de la Façonneuse » : on ne sait pas quoi faire | Dire la prochaine action |
| B-FAC1 | P1 | Façonneuse (Tél.) | Commandes hors de l'écran, configuration illisible (M2, M3) | Voir Q-MOB1 |
| B-FAC2 | P2 | Façonneuse, configuration (PC) | À 1366 px, la planche de 1920 px est réduite à moins de 60 % : textes d'environ 8 px. Le visiophone dépasse derrière | Ouvrir en plein écran, sans radio ni visiophone |
| B-ASS | P2 | Assembleuse | Toutes les recettes à la suite (77 boutons), et la scène montre la coulée de la Fonderie | Une liste à gauche, une recette à la fois ; sa propre scène |
| B-CON | P3 | Constructeur | « À définir : le mini-jeu, ses lignes et ses réglages ne sont pas encore définis » montré au joueur | Dire seulement ce qu'il fait aujourd'hui |
| B-CHA | P3 | Chantier | « Aucune recette choisie », comme sur un atelier, puis « Équipe de maintenance » tout en bas | L'équipe et les travaux d'abord |
| B-LAB | P2 | Labo | Quatre recherches en texte, la condition en petit à droite, sous le visiophone | Une carte par recherche : effet, coût, ce qui manque |
| B-FUS | P2 | Fusionneur | Quatre noms de code (G10), 20 plans mêlés | Noms du jeu ; d'abord les plans pour lesquels le joueur a des pièces |
| B-REC | P3 | Recycleur | « Donne-lui des déchets (barre rapide) » : phrase au lieu d'un bouton | « Charger 222 kg » |
| B-BOU | P3 | Bourse | Six onglets sous les onglets du bâtiment ; le graphique remplit l'écran avant les actions | Actions du joueur d'abord |
| B-PER | P2 | Périmètre | Pas de munitions ni de temps avant la vague en haut de page ; bouton du bouclier de 22 px | En tête : prochaine vague, « prêt » ou « pas prêt » et pourquoi |
| B-CAS | P2 | Caserne, Radar, Gare | Onglet « Fonctionnement » vide (G7) | Ce que fait le bâtiment, et la ligue qu'il demande |
| B-MIS | P3 | Lance-missiles | « Couvée n° 440320 » : une liste de numéros | Distance, direction, « Voir sur la carte » |

## 3.4 Menus de configuration (réglages de ligne, d'étage, de puissance)

| N° | Pr. | Constat | Proposition |
|---|---|---|---|
| K1 | P2 | Deux manières de valider : certains réglages partent au toucher (marche / arrêt), d'autres se confirment (nappe, eau) | Une règle visible : ce qui verrouille ou coûte se confirme, le reste est immédiat |
| K2 | P2 | « Chaque réglage verrouille la commande pendant 5 min », en petit, sous le curseur | Le dire dans le bouton de validation, puis afficher le temps restant |
| K3 | P2 | Curseurs seuls (charge, seuil, part d'eau) : difficile d'être précis au doigt | Boutons − et + autour du chiffre |
| K4 | P3 | Le tableau « avant / après » existe pour la charge de la Centrale, pas pour le marche / arrêt | Le même tableau, court, partout où un réglage change la production |
| K5 | P3 | Chaque ligne se règle seule | « Appliquer à toutes les lignes » |

---

# Partie 4. Cartes, espace et flottes

## 4.1 Planète

**À garder** : la meilleure vue du jeu ; formes par catégorie, fiche courte, raison du refus écrite.

| N° | Pr. | Où | Constat | Proposition |
|---|---|---|---|---|
| T1 | P1 | Tél. | Boutons de 30 px collés, barre coupée (M10, M11) | Garder K, K4, K42, recentrer, filtres, à 44 px |
| T2 | P2 | Tous | « F1 » sur la carte, « 8 Fox » dans la colonne et en bas | Un seul nom |
| T3 | P2 | Tous | « Se déplacer » donne une zone sombre, mais ni temps ni carburant avant d'avoir choisi | Au survol ou au toucher : durée et carburant sur le trajet |
| T4 | P2 | Tous | Le seul ordre proposé sur un point vide est « Embuscade », suivi d'un refus (flotte à sec) : le bouton reste vif | Bouton éteint, la raison à côté, « Remorquer » proposé |
| T5 | P2 | Tous | « Se déplacer » reste offert à une flotte sans carburant | Même règle |
| T6 | P2 | Tél. | Filtres et fiche ouverts ensemble : il ne reste qu'une bande de carte | L'un ferme l'autre |
| T7 | P2 | Tous | Pas de recherche : aller à des coordonnées ou à un nom demande de glisser | Toucher les coordonnées ouvre « Aller à… » |
| T8 | P3 | Tél. | La consigne « Clique sur la carte… » sur sept lignes étroites (M22) | Une ligne au-dessus de la barre |
| T9 | P3 | Tél. | À K4, les repères d'infrastructures se ressemblent ; leur nom ne vient qu'au survol, donc jamais au doigt | Nom écrit pour ceux proches de la base |

## 4.2 Espace et Galaxie

| N° | Pr. | Où | Constat | Proposition |
|---|---|---|---|---|
| X1 | P1 | Tous | **À l'ouverture, aucune planète n'a de nom** ; on ne sait pas laquelle est la sienne. Les noms ne viennent qu'après un toucher | Noms visibles d'emblée, « ma planète » marquée |
| X2 | P2 | Tél. | Vue centrée sur le soleil, planètes minuscules et difficiles à toucher | Ouvrir centré sur sa planète, zone de toucher large |
| X3 | P2 | Tous | La fiche dit « Face à Aliare mer. 12 h », sans dire à quoi cela sert | « Saut plus court dans 52 h » |
| X4 | P3 | Tél. | Galaxie : le titre du secteur sort de l'écran, rien n'indique quoi toucher | Recadrer sur la largeur |

## 4.3 Flotte et véhicule

**À garder** : état et vitesse de chaque véhicule sur une ligne ; le réservoir à sec est expliqué.

| N° | Pr. | Où | Constat | Proposition |
|---|---|---|---|---|
| F1 | P1 | Tous | La page dit que la flotte est à sec et comment faire, sans bouton (la solution est au visiophone, donc absente du téléphone) | Le conseil et son bouton visibles sur téléphone (V3) ; D1152 garde les pages sans dépannage |
| F2 | P2 | Tous | Huit Fox, quatre à 1 % d'état : aucune phrase ne dit que la flotte est en danger | Un verdict en tête : « 4 véhicules presque détruits » |
| F3 | P2 | Tous | Rien ne dit d'où vient la vitesse : la flotte va à celle du plus lent, ici un véhicule abîmé | « Freinée par Fox 2 (1 %) », avec « Réparer » |
| F4 | P2 | Tél. | Lignes de véhicules de 19 px de haut pour les toucher | Toute la ligne, 44 px |
| F5 | P2 | Tous | À la base, « Réparer les véhicules · 1 787 TX » existe, mais tout en bas, sous « Combat ». « À sec » est dit en haut, sans « Faire le plein » alors que la base a 2 t de carburant | En tête : « Réparer » et « Faire le plein », le prix dans le bouton |
| F6 | P3 | Tous | Page d'un véhicule : cases de stockage serrées, noms au survol seulement | Nom sous l'objet choisi |
| F7 | P2 | PC | Page d'un véhicule : cinq boutons identiques « Équipement », et sept boutons « Passer à Fox 2 »… « à Fox 8 » | « Régler le moteur »… ; une seule liste « Passer à… » |
| F8 | P2 | Tous | « Renvoyer au hangar » part au premier clic | Demander confirmation |
| F9 | P3 | Tous | « 2 Chasseur », « 8 véhicule(s) » ; un véhicule « Chasseur » s'appelle ensuite « Faucon 1 » | Accorder ; écrire « Faucon 1 (Chasseur) » |
| F10 | P3 | Tél. | Trois rangées d'onglets avant la première information, dont « Base » et les autres flottes | Une rangée pour les flottes, une qui défile pour les véhicules |

## 4.4 Attaquer, sauter, raider, relire un combat

| N° | Pr. | Où | Constat | Proposition |
|---|---|---|---|---|
| W1 | P1 | Tous | **Attaquer une ruche : un clic, sans estimation ni confirmation.** À l'essai, 8 Fox tous détruits, munitions et carburant perdus. La page disait « 8 véhicules armés prêts à combattre » | Avant le bouton : ta puissance contre la sienne, « Perdu d'avance / Serré / Favorable », ce qu'on risque ; puis confirmer |
| W2 | P1 | Tous | **La liste des ennemis oublie les pires** : ni Aiguillons ni Sporuleurs, qui ont fait les trois quarts des dégâts dans le rapport | Les compter dans la fiche d'attaque |
| W3 | P1 | Tous | Le ralenti montre une autre bataille, sans sortie (panne 2) | 1.3 |
| W4 | P2 | Tous | **Sauter part au premier clic** sur le nom d'une ville : la flotte est absente des heures et brûle son carburant | Choisir la ville, voir durée, carburant et risque, puis « Sauter » |
| W5 | P2 | Tous | Le rapport ne dit pas pourquoi on a perdu | Une phrase : « Leurs défenses ont fait 76 % des dégâts » |
| W6 | P2 | PC | Le rapport s'ouvre au milieu, sur les boutons du ralenti (M6 vaut donc aussi sur PC) | Toujours en haut |
| W7 | P2 | Tél. | Ralenti illisible dans le rapport : tout est superposé dans 65 px de large par camp ; le tableau déborde de 99 px | Une image et « Voir en plein écran » ; tableau : engagés, perdus |
| W8 | P2 | Tous | Escale : six boutons de même poids mêlent achats, raid et retour | Trois groupes : ravitailler, raider, rentrer |
| W9 | P2 | Tous | « Raider une colonie » ouvre une carte sans aucune colonie, et sans le dire | « Aucune colonie à raider ici » avant de quitter la page, ou la liste des cibles |

---

# Partie 5. Métropole et Capitale

## 5.1 Page de la Métropole

| N° | Pr. | Où | Constat | Proposition |
|---|---|---|---|---|
| Y1 | P2 | Tél. | Les enseignes commencent après un écran entier de chiffres (niveau, puissance, défense, PV) (M16) | Enseignes d'abord ; chiffres dans « Composants » |
| Y2 | P2 | Tous | On cherche une enseigne par son nom : rien ne dit qui vend une pompe ou des munitions | Une recherche « Où trouver… » dans la rue |
| Y3 | P3 | Tous | « Tes paniers : 0 », sans lien | Afficher seulement s'il y en a, et y mener |

## 5.2 Enseignes et panier

**À garder** : panier par enseigne, quantité sur la carte, total et solde avant de commander.

| N° | Pr. | Où | Constat | Proposition |
|---|---|---|---|---|
| Z1 | P1 | Tél. | Comptoir : vente impossible (M1) | — |
| Z2 | P2 | Tous | La barre des enseignes : 13 icônes sans nom | Le nom de l'enseigne ouverte, et les autres au toucher |
| Z3 | P2 | Tél. | Titre du panier coupé (« Ton pa… chez AstroC… »), panier sur près de 40 % de l'écran dès le premier article | Une ligne « 1 article · 15 TX », qu'on déplie |
| Z4 | P2 | Tél. | Sellr : « Tu en as » et « Valeur » sortent de l'écran, cases de 16 px | Deux lignes par objet, toute la ligne se coche |
| Z5 | P2 | Tous | Sellr : la liste n'a que des cases à cocher ; quantités et total sont ailleurs, au visiophone | Quantité dans la ligne cochée, total collé en bas de la liste |
| Z6 | P2 | Tous | Defense Steel et Astrocasse : jusqu'à 12 écrans, sans filtre ni « ce que je peux payer » | Filtres par famille, « utile à ma colonie » |
| Z7 | P2 | Tous | La location de robots passe avant la vente chez Sellr, bouton éteint sans raison (0 place) | Après la vente ; dire « Plus de place à l'Excavation » |
| Z9 | P2 | Tous | Agency annonce « Places de bâtiments 20 / 12 » (colonie gonflée pour l'essai) ; au téléphone, le compte s'écrit sur trois lignes | Une ligne, et ce qui débloque la place suivante |
| Z10 | P2 | Tous | Agency : les bâtiments installés et ceux d'une autre ligue sont mêlés à ceux qu'on peut acheter | D'abord ceux qu'on peut acheter |
| Z11 | P2 | Tous | Images absentes (cadres vides) : Assembleuse, Constructeur, Caserne, Moule disque, Atelier et une dizaine de véhicules d'Astrocasse | Une image pour chacun (`IMAGES-A-PRODUIRE.md`) |
| Z12 | P2 | Tous | Defense Steel : sept munitions avec la même photo ; rien ne dit laquelle va dans ses tourelles | « Pour tes 2 T-Magique » sur la bonne |
| Z13 | P2 | Tous | Titres techniques dans les rayons : « Item-Terran-Excavation », « Item-Terran-Commandement · baies » | « Se pose dans l'Excavation » |
| Z14 | P2 | PC | Repair : « Ta base n'a plus de dégâts », et rien pour la flotte abîmée, qu'on viendrait pourtant y chercher | « Tes véhicules se réparent à la base, sur la page de la flotte », avec le lien |
| Z15 | P2 | Tous | LePlein : l'abonnement « ne se résilie pas » et part au premier clic ; le combustible proposé n'est pas forcément celui de la Centrale | Choisir d'office le combustible brûlé ; confirmer |
| Z16 | P3 | Tous | Centre de Recyclage : l'onglet Catalogue à 0 vient en premier ; tout céder demande un clic par objet | Onglet caché à 0 ; choisir plusieurs objets |
| Z17 | P3 | Tous | Open Security : tourelles louées et gardes se ressemblent, sans dire ce que ça vaut contre la prochaine vague | « Avec l'Escouade : défense 14 → … » |
| Z18 | P3 | Tél. | Open Security : durée et bouton « Louer » coupés au bord | Empiler |
| Z19 | P3 | Tous | Bazar : « Provisoire · outil de développement » affiché au joueur ; c'est le seul à vendre pompes, chaudières et turbines | Leur donner leur vraie enseigne |
| Z20 | P3 | Tous | Coop Minière, Latter, Coyotech : deux ou trois articles sur une page entière. Tiki Bar fermé : cinq fois « Ouvre dans 9 h 47 » | Dire ce qui viendra ; un seul message de fermeture |

## 5.3 Capitale

**À garder** : les services écrits en toutes lettres dans leur barre.

| N° | Pr. | Page | Constat | Proposition |
|---|---|---|---|---|
| A1 | P1 | EDG | Ne répond pas (1.3) | Corriger d'abord |
| A2 | P1 | Toutes (PC) | Le solde est coupé par l'onglet du visiophone (V2) | — |
| A3 | P2 | Toutes (Tél.) | « Ton solde » répète l'en-tête et prend la moitié du titre ; « Classements » est coupé | Le retirer sur téléphone |
| A4 | P2 | Toutes (Tél.) | Barre de 12 services : la page ouverte est hors de l'écran | Elle vient au milieu à l'ouverture |
| A5 | P2 | Accueil | Services et lecture seule au même niveau | « À faire ici » : vote ouvert, commande du jour, prêt à rembourser |
| A6 | P2 | Floresance | Texte collé au bord, hors de l'alignement de la page ; tableau des prêts coupé au téléphone | Mêmes marges que les autres services |
| A7 | P2 | Preum's | Quatre missions sur six sont « Bientôt » avec un bouton actif | Les disponibles d'abord, les autres repliées |
| A8 | P2 | Parlement | 9 écrans au téléphone, chaque taux est une ligne entière | Un curseur par taux ; « déjà voté » en tête |
| A9 | P2 | Chantiers | « Indique un montant » pour chaque chantier ; pas de don rapide | « Donner 100 · 1 000 · le maximum » |
| A10 | P2 | Classements (Tél.) | Les points sont hors de l'écran, à faire glisser | Rang, nom, points ; le reste au toucher |
| A11 | P3 | Régie | Deux explications longues autour des trois abonnements | L'effet sur sa Centrale d'abord : « couvre 20 de tes 68 MW » |
| A12 | P3 | Avis de recherche, Décrets, Usines | Pages de lecture sans prochaine action, presque vides ou très longues | Une ligne « ce que ça change pour toi » |
| A13 | P3 | Composants | 8 écrans au téléphone, « Ouvrir → » de 13 px | Cartes touchables en entier |
| A14 | P2 | Chambre de Commerce | Trois avantages Worker sur quatre sont « à venir » : la ligue paraît vide. Les conditions du changement (une fois par 7 jours, objets gardés mais inutilisables) sont en petit, en bas | Avantages actifs d'abord ; les conditions près du bouton |
| A15 | P2 | Change | L'explication sort de l'écran à droite ; cours en vert et rouge écrits sur la photo | L'envoyer à la ligne ; fond plein sous le tableau |
| A16 | P2 | Preum's, commande du jour | « Il te manque les 3 minerais » ne dit ni combien ni où les trouver | « Il te manque 19,1 t de Téidite », avec le lien |
| A17 | P2 | Parlement | Pendant le débat, chaque loi répète « Le vote ouvre dans 2 j 14 h, au J4 » et « quorum non atteint » | Une fois en haut ; possibilité de préparer son vote |
| A18 | P3 | Composants, Entrepôt | Deux lignes à 0, sans moyen de livrer depuis la page alors qu'elle dit d'aider | Un bouton « Livrer » s'il est possible, sinon ne pas le dire |
| A19 | P3 | Composants, Chantier | Les 23 Superviseurs puis les bastions à la suite, presque tous à 100 % | Seulement ce qui est abîmé, le reste replié |

---

# Partie 6. Dossier, structures de l'État, accueil

| N° | Pr. | Page | Constat | Proposition |
|---|---|---|---|---|
| D1 | P2 | Historique | Loin de la base (avatar, Dossier, Historique) alors que c'est là que se lit tout ce qui est arrivé | Un accès depuis l'avant-poste (« Pendant ton absence ») |
| D2 | P2 | Historique | « La Capitale publie la commande du jour » revient chaque jour ; deux filtres seulement | Commande du jour hors du journal ; filtres Combat, Livraisons, Flottes |
| D3 | P3 | Dossier | Le classement existe aussi à la Capitale | Son rang ici, la liste là-bas |
| D4 | P2 | Bastion | « État 0 % », « État du bastion 0 % », « Dégâts 100 % » : trois fois la même chose ; tombé, il affiche encore « 10 / 10 escouades » | Une jauge ; la garnison d'un bastion tombé à revoir côté règles |
| D5 | P2 | Bastions, Superviseurs | Même photo pour tous, 10 à 12 écrans au téléphone | Une liste compacte ; les cartes pour les quatre plus proches |
| D6 | P2 | Infrastructures | « Sert : residence » (G10) ; une fiche déborde de 146 px au téléphone | Corriger le nom, empiler |
| D7 | P2 | Gouvernement | Voir 6.2 | — |
| D8 | P2 | Superviseur | Titres et liens de 15 à 18 px (M10) | Carte entière touchable |
| D9 | P2 | Accueil, session expirée | « Secteur inconnu » au lieu de la connexion (M21) | Se connecter, puis revenir à la page demandée |
| D10 | P3 | Tiki Bar | « Ouvre dans 10 h », mais les services s'affichent comme ouverts | Dire ce qui reste possible en attendant |

## 6.2 Pages de l'État et de l'Essaim (droits d'administration ou de Gouvernement)

Elles servent à Preda et au futur joueur élu. On y vient pour **décider vite** : elles montrent tout, mais pas par quoi commencer.

| N° | Pr. | Page | Constat | Proposition |
|---|---|---|---|---|
| O1 | P1 | Toutes (Tél.) | **Gouvernement, marché noir, couvées, Superviseurs, bastions et infrastructures n'ont aucun lien au téléphone** : ils ne sont que dans la colonne du PC | Une entrée « État » dans la rangée des lieux |
| O2 | P2 | Colonne (PC) | Onze vignettes avec deux flottes : à 768 px de haut, il ne reste presque plus de place | Regrouper les pages de l'État sous une seule vignette |
| O3 | P2 | Gouvernement | « À décider » : 21 lignes ou plus, noms bleus mêlés à des noms blancs non cliquables, sans geste | Les trois plus urgents avec leur bouton (« Envoyer des Réparateurs », « Servir d'abord ») |
| O4 | P2 | Gouvernement | Les ordres, la gestion à la main et le tableau sont l'un sous l'autre ; « Les plus pressés d'abord » commence par douze bastions tombés, à 0 partout | Ceux qu'on peut encore sauver d'abord, les tombés repliés |
| O5 | P2 | Gouvernement | « Gérer à la main » : une liste déroulante de tous les lieux ; « Trains d'État · 6 » sans trajet ni chargement | « Gérer » sur chaque ligne ; d'où, vers où, quoi |
| O6 | P2 | Gouvernement (Tél.) | Tableau qui déborde de 210 px, « 52 101 » hors de sa case, 53 boutons sur 54 sous 36 px | Une carte par bastion, cases à deux par ligne |
| O7 | P2 | Superviseur | « → Entrepôt », « Installer depuis l'Entrepôt », « Prendre en charge » : on ne sait ni quoi, ni pour quel effet ; le deuxième est éteint sans raison | « Renvoyer 1 robot à l'Entrepôt » ; dire pourquoi c'est éteint |
| O8 | P2 | Superviseur, bastion, Métropole, infrastructure | Le même pavé sur les Réparateurs et les pourcentages par heure, partout, même intact | Seulement si le lieu est abîmé, en une ligne : « 100 % dans 9 h 57 » |
| O9 | P2 | Bastion | « En réserve » sur la page, « Actif » sur la carte de la liste, « 0 en service » en tête : trois états pour le même lieu | Un seul mot, partout |
| O10 | P2 | Bastion | Le ravitaillement (57 %), le plus important, est une ligne au milieu de douze | En jauge, en tête, avec « à sec dans… » |
| O11 | P2 | Couvée | La Couveuse montre ses 100 places, dont 94 vides : près de deux écrans de cases | Les places occupées, puis « 94 à venir » |
| O12 | P2 | Couvée | « Production » : huit phrases de chiffres ; la menace (« arrive sur ta base dans 3 j 6 h ») est la dernière | La horde en marche en premier, le reste en petit tableau |
| O13 | P2 | Couvée | « Retenir ses hordes » et « Prendre en charge » sont loin de la horde qu'ils concernent | À côté d'elle |
| O14 | P2 | Liste des couvées | 52 cartes, même photo ; 19 écrans au téléphone. « Née d'un nid » prend la place du niveau | Liste compacte triée par danger : horde en marche, distance, niveau |
| O15 | P2 | Superviseurs (liste) | Aucun ne dit lesquels sont hors service sans filtrer | Les 9 hors service en tête |
| O16 | P3 | Marché noir | Des mois de camps à venir sous un titre « 30 jours », toutes les lignes « Pas découvert » ; déborde de 264 px au téléphone | Le camp actuel, les trois suivants, « Voir sur la carte » |
| O17 | P3 | Marché noir | « Liste à donner par Preda » | Question déjà ouverte : à remplir ou à cacher |
| O18 | P2 | Panneau d'essai | 12 écrans (22 au téléphone) : le registre et la mesure du tuto passent avant les boutons, qui sont la raison de venir | Des onglets : Événements, Structures, Donner, Mesures |
| O19 | P2 | Panneau d'essai | 27 fois « −12 % » et « Hors service » à la suite | Une liste pour choisir le lieu, un seul jeu de boutons |
| O20 | P3 | Panneau d'essai | Registre en noms de code (« unites_essaim », « ponte:867881 »), beaucoup de lignes à 0 | Noms du jeu, lignes à 0 cachées |

---

# Partie 7. Le plan, par lots

Chaque lot se livre et se valide seul. L'ordre suit le nombre de joueurs gênés, puis la facilité.

| Lot | But | Contenu | Se vérifie ainsi |
|---|---|---|---|
| **0. Pannes** | EDG et le ralenti des combats marchent | 1.3, W3 | EDG s'ouvre avec d'anciennes colonies ; un combat contre une ruche se voit et se ferme |
| **1. Tout est jouable** | Aucune fonction interdite au téléphone, aucun geste coûteux par erreur | M1, M2, M3 (bouton Fermer), M14, V3, C2, O1, W1, W2, W4 | Une liste des actions du PC, refaite une par une au téléphone |
| **2. On ne se perd plus** | Navigation et état fiables | G4, G5, L1, L3, V5, D9 | De n'importe quelle page, la base à un toucher ; Retour ferme les panneaux |
| **3. Un visiophone discret** | Par-dessus la page, mais seulement quand on l'ouvre | G1, V1, V2, V6, R7 | Replié, aucun texte caché en 1024, 1366 et 1920 px |
| **4. Une alerte, une fois** | Compteurs et alertes justes | G2, G3, R1 à R4, B2, B3, B5, V4, E4 | La pastille est égale à ce qu'on trouve en l'ouvrant |
| **5. Au doigt** | Tailles et lisibilité | M10 à M13, M23, T1, C1, F4, Z4, D8 | Aucun bouton utile sous 44 px, aucun texte sous 12 px |
| **6. Moins de gestes** | Confort de tous les jours | 1.4, P1e, B-RAF, B-ENT2, B-ENT3, F5, W8, Z5, Z15, K1 à K5 | Tour complet de la base : gestes comptés avant et après |
| **7. Pages longues** | Trouver vite | P1a, P1b, Y1, Y2, Z6, Z10, B-ASS, D5, A8, A19, O2 à O5, O11, O14, O18 | Pas plus de 4 écrans par onglet au téléphone |
| **8. Finitions** | Textes, pages vides, images | G6 à G8, G10, X1 à X4, le reste | Relecture de chaque page par Preda |

Le lot 7 et le résumé « Pendant ton absence » (lot 6) changent la disposition : **une maquette à valider avant de coder** (la maquette fait
foi). Les autres suivent les
écrans existants.

# Partie 8. Questions pour Preda

Réponses de Preda, 21/12 (D1429) :

| N° | Réponse |
|---|---|
| Q-ERG1 | « Pendant ton absence » : **en tête de l'avant-poste** |
| Q-ERG2 | Pas d'aide écrite : **le joueur découvre seul** |
| Q-ERG3 | Sous 1 600 px, le visiophone s'ouvre **par-dessus l'écran**, pour ne pas déformer la page |
| Q-ERG5 | Laissé à Claude : **oui, les onglets des bâtiments aussi au téléphone**. La longue page va jusqu'à 25 écrans (Assembleuse) ; les onglets sont déjà connus du PC et rien ne disparaît. À essayer d'abord sur la Centrale et l'Assembleuse |
| Q-ERG4 | Les points à régler de la base : **dans « À faire »** seulement ; le visiophone garde les flottes et les attaques |

S'y ajoutent Q-MOB1 à Q-MOB3 (`AUDIT-MOBILE.md` § 8).

# Partie 9. Ce qui est fait, et ce qui reste (21/12, D1432)

Sur `main` depuis le 21/12/2026.

## 9.1 Les pages jamais vues, auditées depuis

| N° | Priorité | Page | Constat | Correction |
|---|---|---|---|---|
| N1 | P1 | Réinstallation | « S'installer ici », irréversible, partait d'un seul clic | Faite : deux temps |
| N2 | P1 | Réinstallation (Tél.) | Points de 24 px qui se chevauchent | Faite : la place la plus proche du doigt |
| N3 | P1 | Prologue | « Larguer la capsule » fixe la planète pour toujours, sans le dire | Faite : confirmation |
| N4 | P2 | Prologue | Impossible de corriger sa fiche devant les planètes | Faite : « Ma fiche [Échap] » |
| N5 | P2 | Prologue | Peuplement illisible : échec muet | Faite : « Réessayer » |
| N6 | P2 | Prologue, arrivée (Tél.) | Boutons « Passer » de 30 px, textes de 10 et 11 px | Faite |
| N7 | P2 | Confirmation du compte | Une coupure affichait « Lien invalide » | Faite : l'erreur exacte |
| N8, N9 | P2 | Mot de passe | Lien périmé sans sortie ; mail ni renvoyé ni corrigé | Faite |
| N10, N11 | P2 | Démarrage | Serveur injoignable montré comme une déconnexion ; écran vide si le jeu ne se télécharge pas | Faite : « Réessayer » |
| N12 | P3 | Connexion | S'ouvrait encore alors qu'on est connecté | Faite |
| N13, N14 | P2, P3 | Comptes (Tél.), fin de chapitre | Petits liens et petits textes ; pas d'[Échap] | Faite |
| N15 | P3 | Inscription | Peuplement illisible : échec muet | Faite (D1436) |
| N16 | P2 | Dossier | « Faits d'armes » écrits à 0 dans le code | Faite (D1436) |
| N17 | P3 | Livrer un bastion | « 0 kg en soute » mais 868 kg à livrer | Faite (D1436) : au Réservoir ; la flotte garde son retour |
| N18 | P1 | Prise en main | Bloquée à l'étape 26 depuis D1424 | Faite (D1430) |

## 9.2 Ce qui reste

- **Pas fait** : les images manquantes (Z11) : 29 propositions dans `IMAGES-PROPOSEES.md`, à valider par Preda.
- **Fait depuis (D1444)** : garnison d'un bastion tombé (D4), enseigne des pompes, chaudières et turbines (Z19), dossier public d'un colon, signalement (R5), alertes jeu fermé (Q-MOB3), camp de marché noir (O17). La barre d'adresse et l'étoile des favoris (E6, C4) sont revenues comme avant, à la demande de Preda.
- **Fait depuis (D1437)** : Façonneuse à 1366 et 1024 px (B-FAC2) ; Chantiers, 4 écrans au téléphone ; force de la prochaine vague (Z17) ; besoin d'eau des abonnements (A11).
- **Fait depuis (D1441)** : Entrepôt et Chaudières sous 3 écrans au téléphone ; légendes des croquis de la Façonneuse ; « Envoyer mes Réparateurs » (O3).
- **Fait depuis (D1452)** : les cinq situations jamais jouées, et ce qu'elles ont montré (le bouton « Sauter » ne marchait pas).
- **M25** : déjà réglé avant cet audit, une seule image de marée se charge.

## 9.3 Vérifié, et pas vérifié

- **Mesuré** : débordements sur 71 pages en 1366 × 768 et 1024 × 768 ; au téléphone, débordements, textes et boutons sur l'ensemble des pages. Prise en main jouée du début à la fin, sur PC puis au téléphone à partir de l'étape 34.
- **Vu depuis (D1452)** : un raid mené au bout, l'interception d'un pillard, une escale, un vote jusqu'à la promulgation, la livraison d'un besoin.
- **Pas vu** : un vrai téléphone.

# Partie 10. La première heure sur téléphone, jouée par un compte neuf (21/12)

Version `2208265`, écran simulé de 375 × 812, compte neuf sur Teide : de l'accueil jusqu'à la première horde repoussée.
**Limites** : gestes faits par un robot, donc aucune mesure du plaisir ni du temps humain ; pas un vrai téléphone ; sons non écoutés ; horloge avancée de 25 min pour attendre la horde.

**Chiffres de la prise en main** : 112 messages, environ 2 700 mots (24 par message), 132 touches dont 41 « Suite » ou « Compris », 34 changements de page. Soit environ 13 minutes de lecture à 200 mots par minute.

## 10.1 À garder

- La base noir et blanc qui se rallume, et la nuée qui passe quand on coupe le courant : les deux meilleurs moments.
- Les choix (avance ou plaques, large ou frôler la horde), avec leur conséquence écrite.
- La carte « La horde arrive » : trois préparatifs, trois boutons, une prime.
- Le carnet : trois voies, un but, une prime.

## 10.2 À corriger, du plus grave au plus léger

| N° | Priorité | Constat | Correction proposée |
|---|---|---|---|
| H1 | P1 | « À moi de jouer » laisse le joueur sur la Raffinerie. La carte de la horde et le carnet sont dans l'onglet Résumé, sorti de l'écran à gauche. Le bandeau « Attaque dans… » mène au Périmètre, pas aux trois préparatifs | Le bouton et le bandeau ouvrent le Résumé, sur la carte de la horde ; l'onglet actif reste visible |
| H2 | P1 | Page Niveau, chiffre faux : passer l'Excavation du niveau 1 au 2 annonce « 15 → 6,9 MW ». Le chiffre du jour compte les robots, le suivant les oublie. Après l'achat : 16 MW | `consommation_suivante_mw` (`vue.rs`) compte aussi les robots en place |
| H3 | P1 | La page Niveau n'annonce que ce que le niveau coûte (énergie, CPU), jamais ce qu'il apporte. La capacité reste à 75 kg/h après l'achat : le joueur croit avoir payé pour rien | Une ligne « Tu gagnes » en tête (places de robots, plafond, stockage) |
| H4 | P2 | Si le Fox arrive pendant qu’on est ailleurs (la fiche du lieu ne se rouvre seule que si on regarde l’arrivée), la barre de la carte n'offre que « Se déplacer » et « Rentrer ». « Récupérer en soute » est dans la fiche du lieu, ou plus bas dans la page du Fox | Le bouton « Récupérer » en premier dans la barre, à l'arrivée |
| H5 | P1 | Barres du haut et du bas : 261 px sur 812, 32 % de l'écran. Avec le visiophone, la page tombe sous la moitié et son contenu est coupé | Pendant la prise en main, cacher les barres inutiles à l'étape ; visiophone réduit à une ligne après lecture |
| H6 | P2 | Combat en portrait : le relief occupe un tiers de la hauteur, les unités font quelques pixels, le bas est vide | Caméra plus proche en portrait, qui suit l'action ; scène sur toute la hauteur |
| H7 | P2 | Victoires plates : première vente « À vendre 0 », niveau gagné en une ligne discrète | Compteur de TX qui monte, bâtiment qui s'illumine, vibration courte |
| H8 | P2 | 2 700 mots avant d'être libre | Un tiers de moins : une idée par message, le reste au moment utile |
| H9 | P2 | « Y aller » d'un but « Monte l'Excavation » ouvre Fonctionnement ; l'onglet Niveau est coupé au bord | Ouvrir l'onglet Niveau |
| H10 | P2 | Le choix de la planète est définitif, sans conseil pour un débutant | Une ligne « conseillée pour débuter », et ce qui distingue chaque planète |
| H11 | P2 | Adresse mal tapée à l'inscription : on peut renvoyer le mail, pas corriger l'adresse | « Corriger mon adresse » |
| H12 | P3 | Mots : « clique » sur un écran tactile (46 textes), « Ouvre l'Entrepôt » quand l'onglet Logistique clignote, « Retaper » pour améliorer un bâtiment neuf, « Dégâts » qui devient « État » | Un mot par chose ; « touche » |
| H13 | P3 | Le combat dit « été » quand l'en-tête dit « printemps », et « Votre base » alors que le jeu tutoie | Saison du moment ; « Ta base » |
| H14 | P3 | Deux durées côte à côte : « 1 min (6 s réelles) » | La durée réelle en grand, celle du jeu en second |
| H15 | P3 | « Suite 4 » : le chiffre n'est pas expliqué | Des points de progression |
| H16 | P3 | Prologue : images floues en portrait ; rampe de lancement terrestre avec voitures et camions | Images cadrées pour le portrait, sans objets d'aujourd'hui |

**Déjà traité par D1369, pas encore en ligne** : le crédit de 10 000 TX qui arrive juste avant une mission payée 60, et le texte du Parlement à la Centrale.

**Fait (D1459)** : H1, H2, H3, H4, H9, H11, H13.

**Fait (D1464)** : H5, H7. H6 reste avec le replay de combat 3D (D1463).

**Fait (D1478)** : H10 (distances de la base sur chaque planète, sans conseil), H15, H12 pour « clique » et le chemin de l’Entrepôt. « Retaper » et H14 restent comme Preda les a voulus (D531, D832). Restent H6, H8 et H16.

## 10.3 Ordre proposé

1. **H1 à H4, H9, H11, H13** : pannes et chemins, sans nouveau dessin.
2. **H5, H6, H7** : la place à l'écran et les sensations. C'est ce qui sépare le plus le jeu d'un triple A sur téléphone.
3. **H8, H12, H14 à H16, H10** : textes et images, avec la session de la prise en main.
