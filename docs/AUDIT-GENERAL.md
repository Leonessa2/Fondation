# Audit général du jeu (29/12/2026)

Fait par Claude avec sept sous-agents : gameplay, multijoueur, serveur, prise en main sur PC, téléphone, interface, fluidité et accessibilité. Version auditée : `cecaa390` (avec D2034 et D2035, pas encore en ligne). Copie locale, comptes d'essai ; **rien n'a été changé dans le jeu**. Captures : `captures-audit-2026-12-29/`.

**[C]** = contrôlé une seconde fois, dans le code ou à l'écran. **[A]** = constat d'un agent, non recontrôlé.

## Verdict

Le jeu est beau, solide, et les vingt premières minutes sont bonnes. Trois choses le tirent vers le bas : **le joueur est lâché juste après la prise en main**, **il y a peu à faire avec les autres**, et **quelques trous de règles sont à fermer avant d'ouvrir au public**.

| Sujet | Note sur 10 | En un mot |
|---|---|---|
| Fluidité, chargement, accessibilité | 8 | Très soigné ; se fige en silence dans de rares pannes |
| Téléphone | 7,5 | Tout se joue ; la plupart des 25 points de l'ancien audit sont réglés |
| Prise en main sur PC | 6,5 | 17 minutes agréables, puis un trou |
| Interface PC | 6,5 | Dit ce qui va mal, pas comment le réparer |
| Gameplay et économie | 6 | Bon rythme ; ligues déséquilibrées, défense qui ne se sent pas |
| Serveur | 6 | Pas de création d'argent trouvée ; places et contrôles d'achat à corriger |
| Multijoueur et envie de revenir | 5,5 | Ni amis, ni modération, ni fin de partie |

> **Les cinq lots sont faits en local le 29/12** (D2036 à D2054), envoyés sur le site de test le même jour. Le tableau ci-dessous décrit le jeu d'avant.

## 1. À corriger avant d'ouvrir au public

| N° | Problème | Preuve | Correction | Effort |
|---|---|---|---|---|
| **1** | **La loterie se devine.** Les numéros dépendent seulement de la semaine ; un agent les a calculés d'avance et le tirage lui a donné raison. [C dans le code] | `moteur/src/loterie.rs:86` | Tirage au hasard, fait par le serveur à l'heure dite | petit |
| **2** | **150 colons admis par planète, 80 places sur la carte.** Au-delà, les colonies s'empilent au même point. Les colonies abandonnées comptent aussi : le serveur finira « complet ». [C] | `metropole.toml:126`, `bases.rs:609`, `peuplement.rs:18` | 80 colons au plus, colonies abandonnées non comptées, arrivée refusée sans place libre | petit |
| **3** | **Le panier contourne la Caserne et les ligues.** L'achat simple contrôle la ligue et les recrues, le panier non ; or les boutiques passent par le panier. [C] | `moteur/src/actions.rs:3126` | Les mêmes contrôles partout | petit |
| **4** | **Un second compte peut enrichir le premier.** Le Comptoir accepte de 1 à 1 milliard de TX pour n'importe quel objet. [C pour le prix, triche non essayée] | `moteur/src/comptoir.rs:54` | Prix entre 0,2 et 5 fois la valeur | petit |
| **5** | **Personne ne peut modérer en production.** La page admin y est fermée [C] ; ni silence, ni bannissement, ni changement de pseudo trouvés [A]. | `config.rs:203` | Un accès de modération séparé des outils d'essai | moyen |
| **6** | **Une planète perdue est une impasse.** L'écran n'offre que « Quitter », et l'inscription y accepte encore des nouveaux. La chute est voulue (D847), pas l'impasse. [C dans le code] | `Jeu.svelte:529`, `comptes.rs:404` | Se réinstaller sur une planète debout ; inscription fermée sur la perdue | moyen |
| **7** | **On peut bloquer la connexion d'un autre** en tapant huit faux mots de passe : 15 minutes de refus. [A] | `securite.rs:131` | Compter par adresse et par visiteur | petit |

## 2. Ce qui fait partir un nouveau joueur

La prise en main dure 17 minutes, environ 60 clics (55 touchers au téléphone), sans blocage. C'est **après** que ça casse, entre la 30e et la 40e minute.

| N° | Problème | Preuve | Correction | Effort |
|---|---|---|---|---|
| **8** | **Les primes annoncées n'arrivent pas (D2034).** « Aide de la Capitale : 500 Tx », mais le solde ne bouge pas : le Trésor est à 0. 1 996 TX dus, 0 versé. Le banc n'avait presque pas de colons, mais un serveur qui ouvre sera dans ce cas. [C] **À régler avant d'envoyer D2034.** | `prime-annoncee.jpg` | Écrire « à venir » tant que ce n'est pas versé ; Trésor doté au départ | petit |
| **9** | **Armer le Fox se devine**, une douzaine de clics, alors que la quête envoie droit sur un camp de bandits. [A] | `donnees/quetes.toml:23` | Un geste « Armer le Fox » quand canon et poste sont là | moyen |
| **10** | **Un camp se prend sans combat visible.** Le bouton dit « Récupérer et rentrer » ; ni risque, ni replay, ni rapport. Le badge gagné parle d'un « nid de l'Essaim ». [C] | `camp-sans-combat.jpg`, `badge-nid-pour-un-camp.jpg` | Bouton « Attaquer », rapport avec replay à regarder ou non, badge juste | moyen |
| **11** | **La fin de la quête du Chasseur n'a pas de bouton** : « Monte le Chasseur, puis saute ». C'est la plus belle récompense du début. [C] | `chasseur-sans-bouton.jpg` | « Y aller » vers le Chasseur, ses pièces déjà cochées | moyen |
| **12** | **Sur la carte, la fiche d'un lieu n'a pas de départ** tant qu'aucune flotte n'est choisie. Les trois agents qui ont joué s'y sont heurtés. [C] | `Planete.svelte:523` | Un bouton « Envoyer : FOX » dans la fiche, sans rien choisir d'office : D1767 reste respectée | petit |
| **13** | **Le CPU bloque vers 30 minutes, sans dire comment en avoir.** La page Commandement parle d'un inventaire absent. [C] | `cpu-sans-remede.jpg` | « Il manque 34 CPU : baie de calcul ou androïde », sans lien vers une boutique | petit |
| **14** | **La consigne de maintenance se trompe.** Elle fait cliquer le robot, mais le bouton n'existe qu'au Chantier. L'onglet Chantier est encadré, ce qui limite le mal. [C] | `fr.json:4379` | « Ouvre le Chantier » d'abord | petit |

## 3. Gameplay

| N° | Problème | Correction proposée | Effort |
|---|---|---|---|
| **15** | **Le Worker gagne 2 à 13 fois plus que les autres ligues** au niveau 20 : 17 500 TX par jour en plus, contre 1 300 à 7 700. Bancs séparés, donc ordre de grandeur. [A] | Commandes ramenées vers +8 000 TX, à mesurer | moyen |
| **16** | **Une connexion par jour : l'Excavation est pleine 53 à 58 fois sur 60.** [A] | Stockage de 800 à 1 600 kg ; mesuré : niveau de base 95 à 128 → 140 à 152 au jour 60 | petit |
| **17** | **Les tourelles ne se sentent pas contre les hordes du jour**, qui se calent sur la défense. Avec un bouclier, 0 tourelle : 0,33 % de dégâts par horde ; 6 tourelles : 1,55 %. L'adaptation est voulue (D1368), pas cet effet inverse. [C] | Caler la horde pour moitié sur le niveau de la base | moyen |
| **18** | **Les buts s'épuisent en 9 à 12 jours**, avec une seule quête, et rien au bout de deux ou trois mois. [A] | Une quête de métier par ligue, puis des saisons de classement | gros |
| **19** | **Un débutant n'a plus d'abri dès la fin de la prise en main** ; le même Raider peut revenir toutes les 1 h 36. [A] | Abri de 72 h, perdu si l'on attaque ; pause après deux raids réussis du même joueur | petit |
| **20** | **Sans Worker sur la planète, l'équipement s'arrête en Gen I.** [A] | L'État vend la Gen II au double de sa valeur, tant que le Comptoir n'en a pas | petit |

## 4. Multijoueur

| N° | Problème | Correction proposée | Effort |
|---|---|---|---|
| **21** | **Deux amis n'ont presque rien à faire ensemble** : ni invitation, ni liste d'amis, ni message privé. [A] | Lien d'invitation qui installe sur la même planète, puis message privé | moyen |
| **22** | **Sept jours d'absence, et la colonie peut être rasée sans un mot.** L'abandon est voulu (D1180), pas le silence. [A] | Un mail au cinquième jour, un mode vacances de 14 jours au plus | moyen |
| **23** | **La page des ligues décrit un ancien jeu** : « compagnies réservées » ouvertes à tous [C], avantages « à venir » déjà en place [A]. On s'y engage pour 7 jours. Le Logistic n'a pas de classement [A]. (`ligue-compagnie-reservee.jpg`) | N'y laisser que le vrai | petit |

## 5. Interface PC et téléphone

| N° | Problème | Correction proposée | Effort |
|---|---|---|---|
| **24** | **« État 52 %, Dégâts 0 % »** : l'État baisse aussi par manque de courant et de CPU [C], mais le Chantier répond qu'il n'y a rien à réparer [A]. | Nommer la vraie cause dans l'alerte | petit |
| **25** | **En 1024, les derniers onglets de la Capitale sortent de l'écran** (Composants jusqu'à 1324 px pour 1024). [C] (`capitale-1024.jpg`) | Resserrer la barre | petit |
| **26** | **Les points de couleur se contredisent** : vert « À l'arrêt », rouge « État 100 % ». [A] | Vert tourne, gris arrêté, rouge bloqué | moyen |
| **27** | **Téléphone : un avis surgit sous le doigt et emmène sur la carte** [A] ; il couvre aussi le panier [C]. (`tel-avis-sur-panier.jpg`) | Seul « CARTE › » emmène ; avis posé plus haut | petit |
| **28** | **Téléphone : dans les ateliers, choisir un produit ne montre rien**, la suite est plus bas que l'écran. [A] (`tel-constructeur.jpg`) | Ouvrir le produit dans la fiche du bas | moyen |
| **29** | **Téléphone : Retour quitte la page** au lieu de fermer la fiche d'un lieu, le menu du compte ou le mécha. [C dans le code] | Les ajouter à la règle qui marche déjà pour la radio | petit |

## 6. Technique

| N° | Problème | Correction proposée | Effort |
|---|---|---|---|
| **30** | **Connexion qui se fige : tous les boutons restent gris**, sans message, jusqu'au rechargement. [C dans le code] | Abandon après 15 s, puis relecture de la base | petit |
| **31** | **Après une mise en ligne, un onglet resté ouvert peut se figer sans rien dire.** [C dans le code] | Comparer les versions, recharger au même endroit | petit |
| **32** | **Réponse perdue : le jeu dit « échec » alors que l'action est faite** ; un second clic peut la refaire. [A] | Relire la base avant de rendre la main | petit |
| **33** | **La vue Espace travaille sans arrêt**, même immobile : un portable risque de chauffer. [A] | 30 images par seconde au repos, sommeil après 90 s, sans toucher à l'aspect | petit |
| **34** | **Serveur plein : c'est lent, sans erreur.** Voir les mesures ci-dessous. [C] | Calculer les attaques du jour dans l'horloge des planètes, pas à chaque geste | moyen |
| **35** | **Un lien partagé n'a pas d'image.** [C] | Une image et un titre de partage | petit |

**Charge du serveur**, remesurée au calme sur ce PC. L'agent avait trouvé 8 à 13 s à 60 joueurs, avec 450 colonies et pendant que les autres agents travaillaient ; au calme, c'est nettement mieux.

| Situation | Une action, médiane | 95 % sous | Erreurs |
|---|---|---|---|
| 60 joueurs, 60 colonies | 0,05 s | 0,06 s | 0 |
| 200 joueurs, 210 colonies | 0,18 s | 1,1 s | 0 |
| 60 joueurs, serveur plein (450 colonies) | 1,7 s | 4,3 s | 0 |

## 7. À garder absolument

Le réveil et le retour de la couleur ; la carte ; la première horde et son replay ; le carnet et la quête du Chasseur ; « À faire » en tête de la base ; les gestes enchaînés (« Charger et partir livrer ») ; le ton de l'Aide de camp ; le chargement très rapide ; trois visites par jour suffisent (niveau 222 au jour 60, contre 233 avec neuf).

## 8. Ordre proposé

1. **Lot 1, trous de règles** : 1, 2, 3, 4, 7, et 8 avant tout envoi de D2034.
2. **Lot 2, la 30e minute** : 9 à 14. C'est ce qui devrait retenir le plus de joueurs.
3. **Lot 3, pannes muettes, écrans et téléphone** : 23 à 33, 35.
4. **Lot 4, équilibre** : 15, 16, 17, 19, 20, mesurés au simulateur ; 34 avant de remplir le serveur.
5. **Lot 5, vivre ensemble** : 5 et 6 avant l'ouverture au public, puis 21, 22, 18.

## 9. Pas vérifié

Un vrai téléphone et Safari ; de vrais joueurs ; plus de 2 h 40 de jeu d'affilée à l'écran ; Cuisine, Caserne, Gare, Bourse, Fusionneur et Recycleur au téléphone ; les raids entre joueurs à l'écran ; la triche du point 4 et le doublon du point 32, déduits mais pas exécutés. Les gains des ligues viennent de joueurs simulés.

La sauvegarde quotidienne de la base de test marche (six sur six réussies depuis le 24/12) : `FEUILLE-DE-ROUTE.md` la note encore « à faire ».
