# Décisions D1500 à D1599 — Branche « premium »

Ajouter les nouvelles décisions de cette plage À LA FIN de ce fichier. Plage prise par Code le 22/12/2026, pour le travail demandé par Preda : « j'aimerai que tu joue les 2 premiere heure de mon jeu, que tu face une critique séverre […] que tu cherche des solutions pour ameliorer, puis que tu les appliques ». La critique : `AUDIT-DEUX-HEURES.md`. Tout est sur la branche locale `premium` (dossier `code-premium`), **rien n'est envoyé sans l'accord de Preda**. Choix faits en autonomie : tous PROVISOIRES jusqu'à sa validation.

**D1500 · 22/12/2026 · Le plan de défense** (défauts 1, 2, 3 de la critique).
- Une horde contre la base se combat en trois temps (Approche, Choc, Corps à corps). À chacun, un ordre à toutes les tourelles, donné d'avance : Feu à volonté, Tir de barrage, Tir concentré, Surcharge, Rempart. Un ordre ne sert qu'une fois, sauf Feu à volonté.
- L'Essaim fait sa manœuvre à chaque temps : Meute, Ruée, Carapace, Dispersion, selon ce qui compose la horde. Trois ordres en annulent chacun une. Un Radar les montre toutes d'avance ; sans lui, seulement la première.
- Le plan gardé sert contre toutes les hordes, même en l'absence du joueur ; on peut en donner un autre pour la horde annoncée.
- **La première horde devient un vrai danger** : sans préparatif ni ordre, elle passe. Un seul préparatif la repousse environ une fois sur deux ; de bons ordres font le reste.
- Données : `donnees/plan_defense.toml`. Tests : `bien_commander_repousse_la_premiere_horde`, `la_premiere_horde_depend_des_preparatifs` (assoupli), `banc_du_plan_de_defense`. Wiki, simulateur.

**D1501 · 22/12/2026 · Jamais de combat en direct** (Preda, 22/12 : « on ne vie jamais le combat en temps réel, on ne vois que des replay donc le joueur ne peut pas choisir d'action »).
- Un combat commandé en direct avait été codé le matin ; il est retiré (gardé sur la branche locale `essai-combat-direct`).
- Le replay d'une défense a son tableau de bord : les trois temps, l'ordre et la manœuvre de chacun, ce que l'ordre a changé, puis un bilan.

**D1502 · 22/12/2026 · L'Appeau** (défauts 2 et 4 : une deuxième heure creuse).
- Une balise du Périmètre : le joueur appelle une horde quand il veut, palier après palier, sans fin. Chaque palier est le même pour tous. Trois étoiles par palier selon les coups reçus ; chacune ne se paie qu'une fois (pas de rente). Les dégâts et les munitions sont vrais.
- Mesuré par `banc_de_l_appeau` : 3 tourelles Gen 0 calent aux paliers 4 à 6, 6 tourelles au palier 11, une grosse base entre 16 et 21 ; bien commander divise les coups reçus par 1,5 environ.
- Simulateur (30 jours, avec puis sans l'Appeau) : niveaux de base presque égaux (Acharné 51 contre 48, Régulier 50 contre 49, Régulier confort 81 contre 73, Du soir 48 contre 47) ; 5 à 10 paliers réussis en un mois. `SIM_SANS_APPEAU=1` refait la comparaison.

**D1503 · 22/12/2026 · La base vivante** (défaut 5).
- Sur PC, l'accueil de la base s'ouvre sur la colonie en 3D (la scène des replays, D1463) : ses tourelles, son bouclier, son état, l'heure du jour. Image fixe au téléphone, en mouvement réduit, sans 3D ou si l'appareil est trop lent (D1220). Un réglage la coupe.
- Mesuré sur RTX 2080 SUPER, 1228 × 465 : 5,8 ms par image au plus beau, 2,4 ms au plus léger.

**D1505 · 22/12/2026 · Le téléphone montre où toucher** (défaut 14) : l'onglet qui clignote vient de lui-même à l'écran.

**D1506 · 22/12/2026 · Retaper en un clic** (défaut 8) : en tête de l'onglet Niveau, le prix, la durée, ce qui manque et le bouton, sans défiler ni confirmer dans le visiophone.

**D1507 · 22/12/2026 · Carte : moins d'allers-retours** (défaut 9) : la flèche d'une flotte se clique ; la fiche prend la hauteur de son contenu, « Envoyer » reste visible ; sans flotte choisie, la fiche propose laquelle envoyer. La carte s'ouvre toujours sans flotte choisie (D1462).

**D1508 · 22/12/2026 · Téléphone couché** (défaut 16) : les barres passent sur les côtés ; la page gagne 190 px de haut sur 390.

**D1509 · 22/12/2026 · Une victoire se voit au retour** (défaut 7) : le dernier combat pas encore vu s'affiche sur l'accueil (issue, gains, « Voir le combat », « Rapport »). Un replay ouvert marque son rapport comme lu.

**D1510 · 22/12/2026 · La première horde ne s'annonce qu'une fois** sur l'accueil (défaut 10).

**D1511 · 22/12/2026 · La page d'accueil du site montre le jeu** (défaut 19) : sur PC, quatre batailles en 3D l'une après l'autre derrière le titre (Essaim contre une base, une couvée, deux flottes, un raid) ; une image du jeu au téléphone, en économie de données ou sans 3D. Le bastion, la Métropole et la Capitale n'y sont pas, leur dessin attend Preda.

**D1512 · 22/12/2026 · Dans un replay, le bleu c'est toi** (défauts 12 et 13) : même quand le joueur se défend ; « état restant » remplace « conservé ». Fait depuis le jeu, sans toucher aux fichiers de `public/combat`.

**D1513 · 22/12/2026 · Petits défauts** (11, 15, 17, 18) : « 1 point » au singulier dans tous les textes ; au téléphone, sur la carte, le bandeau de chapitre se pose en bas ; la fiche de sortie du prologue arrive droite ; sa première image montre un vaisseau dans l'espace, en attendant les vidéos de Preda ; plus de texte sous 12 px dans le prologue.

**D1514 · 22/12/2026 · Quai : rien à choisir, rien à cliquer.** Une seule flotte à quai, un seul véhicule : son stockage s'ouvre tout de suite (« ← Flottes » y ramène). Pas pendant la prise en main. Et « 1 véhicule(s) » s'accorde partout (« 1 véhicule », « 3 escouades mortes »).

**D1515 · 22/12/2026 · Le rapport de combat montre le plan** : pour chaque temps, la manœuvre, l'ordre donné et ce qu'il a annulé ; le replay intégré prend les couleurs du joueur ; une horde de l'Appeau est nommée par son palier, pas par une ruche.

**D1516 · 22/12/2026 · Le plan d'assaut** (critique : « rien à décider » au combat ; D1500 n'aidait que la défense).
- Une flotte qui attaque une couvée donne d'avance les mêmes ordres, aux mêmes temps, contre les mêmes manœuvres que la base. Une règle apprise une fois sert partout. Le combat se voit en replay, avec le même tableau de bord et le même bilan (D1501).
- **Le premier assaut éclaire les suivants** : les manœuvres d'une couvée ne changent pas tant qu'elle ne grandit pas ; celles qu'un assaut a atteintes sont connues au suivant. Un Sonar à bord les montre toutes d'avance.
- Le prix des ordres : la Surcharge use chaque véhicule de 3 points (jamais jusqu'à 0 %), le Barrage brûle 50 % de munitions en plus.
- Mesuré par `banc_du_plan_d_assaut` : pour 3 à 8 véhicules, sans ordre l'assaut ôte 15 à 33 % de moins qu'avant à la couvée ; avec les bons, 1,6 à 1,9 fois plus. Avec deux véhicules, la flotte est perdue 43 fois sur 100 avant ce plan, 70 sans ordre, 34 en annulant ce qu'on voit, 21 au mieux.
- L'avis « Serré » avec « 0 % de chances » devient « Assaut d'usure : elle ne tombera pas cette fois », et la fiche dit combien de points la couvée perdrait.
- Pas encore : raids entre colons, trains, structures, hordes en marche. Le joueur automatique du simulateur n'attaque pas de couvée : rien à lui apprendre.

**D1517 · 22/12/2026 · Une couvée se touche dès qu'on la voit** : son repère ne se dessine qu'en K42 (D569, D702), mais toucher son mucus ouvre maintenant sa fiche à tous les zooms. Fiche plus large, « Attaquer » toujours visible en bas.

**D1518 · 22/12/2026 · Prise en main rejouée au téléphone, debout et couché** (deux comptes neufs, Célean et Aliare, jusqu'au jeu libre).
- Couché, la fiche d'un lieu de la carte s'ouvrait au-dessus de la barre des flottes, sur 50 à 130 px : son bouton pouvait passer sous l'en-tête pendant que l'IA parlait. Elle se tient maintenant à droite, sur toute la hauteur ; la barre des flottes et le trajet proposé restent visibles à gauche.
- Couché, le bandeau « Chapitre terminé » se posait sur le bouton à toucher : il tient dans l'en-tête.
- Aucune touche de clavier (« [Échap] ») ne s'affiche sur un écran tactile.
- Typographie : l'espace devant « : ; ! ? » », après « « » et devant une unité (« 60 TX ») devient insécable à la construction (`vite.config.ts`). `fr.json` s'écrit toujours au naturel. 1 372 endroits corrigés d'un coup.
- La case de l'Hexatag n'est plus coupée en bas.

**D1519 · 22/12/2026 · « Passer » et « Continuer » du replay répondent aussi pendant la prise en main.** Défaut né avec le nouveau tableau de bord du replay (D1501) : pendant que l'IA parle, le jeu grise tous les boutons ; ceux du replay étaient grisés aussi, et on n'en sortait que par la croix. Vérifié par un parcours complet sur PC, compte neuf, uniquement avec de vrais clics.

**D1520 · 22/12/2026 · Le carnet va plus loin : 20 buts au lieu de 12.** Tout se finissait dans les premiers jours et rien n'annonçait ni l'Appeau ni les ligues.
- Produire : 10 pièces au Chantier (1 500 TX), Commandement niveau 10 (2 500 TX), rejoindre une ligue (5 000 TX). Explorer : 25 trouvailles (1 500 TX et 300 kg de carburant), 7 missions de Preum's (2 000 TX), 4 véhicules (3 000 TX). Défendre : une étoile à l'Appeau, juste après la première vague (800 TX et 200 kg de munitions), puis 15 étoiles (3 000 TX).
- Un cinquième rang, « Citadelle », à 16 buts.
- « Y aller » ouvre l'Appeau lui-même. Pour la ligue, il ouvre le niveau du Commandement tant que la Chambre refuserait (niveau 25, D614).
- Appeau au téléphone : trois paliers en vue au lieu de cinq, les étoiles se touchaient et les cases faisaient 38 px.
- Mesuré au simulateur sur 120 jours, huit profils : la première étoile vient entre le premier et le quatrième jour, le Commandement 10 entre le 6e et le 41e jour (un profil sur huit ne l'atteint pas), 15 étoiles chez deux profils sur huit. Le joueur automatique n'achète pas de Recycleur, ne fabrique pas de pièces, n'attaque pas de couvée et ne rejoint pas de ligue : ces buts-là ne sont pas mesurés. PROVISOIRE : les cibles et les aides.
- Le simulateur écrit maintenant le jour où chaque but est atteint.
- Une base déjà avancée reçoit d'un coup, à sa prochaine action, les aides des nouveaux buts qu'elle a déjà atteints (au plus 19 300 TX si elle les a tous), comme lors de la première version du carnet (D1362).

**D1521 · 22/12/2026 · Une flotte arrivée le dit, et son geste se fait en un clic** (trouvé en rejouant la deuxième heure).
- Le Fox était posé sur une épave et l'accueil disait « Rien à signaler » ; sur la carte, la fiche demandait encore « Quelle flotte ? ». Maintenant, « À faire » montre la flotte arrêtée sur une trouvaille, sur le lieu d'une mission, ou à la base la soute chargée.
- Un seul bouton fait le geste et la suite : « Récupérer et rentrer », « Charger et partir livrer », « Livrer et rentrer », « Décharger à la base ». Le même bouton est dans la fiche du lieu, au-dessus du choix de la flotte. Pour faire les gestes un par un, la barre de la flotte n'a pas changé, et la carte s'ouvre toujours sans flotte choisie (D1462).
- « Soute chargée » ne compte que ressources, roches et pièces : munitions, rations, carburant et plaques de réparation restent à bord exprès.
- Rien ne change dans les règles : ce sont les actions d'avant, enchaînées. Pas pendant la prise en main.
- Visiophone replié : la barre des bâtiments, de la Métropole et de la Capitale va jusqu'au bord (une bande claire restait à droite).
- L'en-tête n'affiche plus « Dégâts 0 % ». Le bilan du replay écrit la monnaie de la planète. La location de Sellr est alignée avec le rachat. Les textes de Sellr disent « Excavation », le nom du bâtiment, au lieu de « Foreuse ».

**D1522 · 22/12/2026 · La roche va de l'Excavation à la Raffinerie en un clic** (jouer : cinq clics et trois pages avant).
- « Charger » vide l'Excavation et remplit la Raffinerie d'un même geste : depuis « À faire », la page de la Raffinerie ou celle de l'Excavation. Pendant la prise en main, les deux gestes restent séparés : on les apprend l'un après l'autre.
- Une Raffinerie à l'arrêt avec au moins une heure de travail en attente apparaît dans « À faire ». En dessous, rien : ce serait du bruit.
- Le transport n'est pas automatique : c'est le rôle des modules, et il doit garder son intérêt.

**D1523 · 22/12/2026 · Une attaque annoncée pouvait disparaître.** Défaut ancien, aussi dans la version de `main` du 22/12.
- Quand une horde en marche visait une base, la première lecture de la page l'annonçait et la notait « remise », mais lire une page n'enregistre pas la base. À la lecture suivante, l'attaque n'existait plus et n'arrivait jamais. Il fallait une action du joueur entre les deux pour qu'elle reste.
- Maintenant, la horde est redonnée tant que la base enregistrée n'a pas dépassé l'heure d'arrivée. Une seule requête change (`hordes.rs`), pas de migration. Elle répare aussi les hordes déjà en route.
- Essai ajouté : il échoue sans la correction. Vérifié en jeu : attaque annoncée, page fermée trois heures, attaque arrivée, combat dans « Pendant ton absence ».
- Conséquence : les joueurs verront plus d'attaques qu'avant, puisque certaines se perdaient. C'est le rythme voulu par les règles.

**D1524 · 22/12/2026 · La Centrale prévient avant la nuit, et LePlein se fait en quatre clics.**
- L'alerte d'autonomie arrivait 2 h avant la panne ; un joueur qui part dormir avec 13 h de charbon retrouvait sa base à 65 % et ses machines à 21 %. En jeu libre, elle arrive à moins de 12 h. PROVISOIRE : le seuil.
- Si l'Entrepôt n'a pas de quoi remplir, le bouton d'« À faire » ouvre LePlein ; les pages de bâtiment n'ont toujours aucun lien vers la Métropole (D914). Le bouton rapide ne propose jamais de brûler le carburant des véhicules.
- Chez LePlein, « Le plein · 4,0 t » met au panier ce que la Centrale peut prendre, sans dépasser la place de l'Entrepôt ni la bourse. Avant, le panier avançait de 100 en 100 : 40 clics.
- Dans toutes les enseignes, la quantité au panier se tape au clavier, et l'encadré « Ton panier ici » a un bouton « Commander » qui ouvre le visiophone sur le panier quand il est replié.
- Une vague déjà annoncée ne se réannonce plus à chaque rechargement de la page : le bandeau rouge la dit, le Canal Radio la garde. En 1024 × 768, ce bandeau tient sur deux lignes.

**D1525 · 22/12/2026 · Épreuves de l'Ordre : le mini-jeu de la Façonneuse ouvert à tous** (critique : l'originalité du jeu ne se voit pas au début ; la Façonneuse demande la ligue Worker, donc le Commandement 25).
- À la Capitale, dès le jeu libre : 12 pièces à sortir, une par une, avec des machines prêtées par l'Ordre des Bénédictrices, sur un petit plateau. **Rien n'est produit** : fabriquer reste réservé à la ligue Worker (D614 ne change pas).
- Trois médailles par épreuve : rapide, sans perte, compacte. Elles s'affichent en direct pendant le montage et se gagnent en plusieurs fois. Le serveur rejoue le test (12 coulées) : on ne peut pas tricher. Les tests prouvent que les 36 médailles se gagnent avec les machines prêtées.
- Trois épreuves ouvertes à la fois. Sœur-Ouvrière Maëva donne un indice par pièce, jamais la solution : les exemples et les chemins de la Façonneuse y sont cachés.
- Sur ordinateur, l'éditeur de la Façonneuse, plateau agrandi. **Au doigt, un plateau vu de dessus** : on trace les tapis en glissant, debout ou couché. La Façonneuse elle-même n'a toujours pas d'éditeur au téléphone ; celui-ci pourrait y servir.
- Un montage commencé est gardé dans le navigateur.
- Primes : 100 à 400 TX par épreuve, 40 par médaille, payées une fois ; 4 315 TX en tout. Deux buts de plus au carnet, 22 en tout : une épreuve (300 TX), huit épreuves (1 000 TX).
- Mesuré au simulateur, huit profils, quatre tirages au sort, avec et sans épreuves : niveau de base moyen + 8 % à 14 jours, + 7 % à 30 jours. C'est un maximum : le joueur automatique connaît les réponses et prend 33 médailles tout de suite. Les profils peu présents y gagnent le plus (Week-end : + 8 niveaux à 30 jours). Une partie varie beaucoup d'un tirage à l'autre (jusqu'à 30 niveaux). PROVISOIRE : tous les chiffres.
- Constat à part, à l'origine de D1527 : sur un des quatre tirages, sans épreuves, le profil « Week-end » reste entre 0 et 220 TX et gagne quatre niveaux entre le 9e et le 30e jour.
- Dans l'éditeur, pour la Façonneuse aussi : l'infobulle ne recouvre plus la fiche ouverte d'une machine ; « 8 sur 16 perdus » devient « 8 perdus » (les textes se chevauchaient).
- Capitale : une institution seule sur sa rangée garde un bandeau bas (son image l'étirait).

**D1526 · 22/12/2026 · Photo de la Façonneuse retouchée.** La machine photographiée portait trois svastikas peintes à la main (sans doute un porte-bonheur hindou, mais un joueur d'ici y verra autre chose), bien visibles sur la page de la Façonneuse. Elles sont effacées ; le reste de la photo ne change pas. La photo d'origine est aussi sur `main` : le commit `e96bc91f` se reprend seul. Les autres photos du jeu ont été regardées en vignettes : rien d'autre vu.

**D1527 · 22/12/2026 · Une machine qui n'a rien à faire passe au ralenti** (en cherchant pourquoi un joueur du week-end n'avançait plus : près de la moitié de ses ventes partait en charbon, brûlé aussi quand ses machines étaient à l'arrêt).
- En jeu libre, une machine dont le débit est nul (stockage plein, rien à traiter, aucun robot, commande finie) ne tire plus que 25 % de son courant, robots compris (`part_conso_ralenti`). Elle repart à plein dès qu'elle a du travail. Le CPU ne change pas ; pendant la prise en main, rien ne change ; un bâtiment au niveau 0 tirait déjà ce minimum.
- **À la main, la Centrale brûle autant** : elle suit sa charge. Avec le **Régulateur** (1 500 TX au Bazar, déjà dans le jeu), le mode AUTO suit la demande avec 10 % de réserve et en profite. Sur une base d'essai : 32 h de charbon à la main, 5 jours en AUTO. Le Régulateur devient un vrai choix pour qui s'absente.
- Écrans : « au ralenti » à côté de l'énergie d'un bâtiment et dans « Qui consomme ? », avec la demande quand tout tourne. Avant de monter un niveau ou d'allumer le bouclier, le jeu compte toutes les machines en marche ; en AUTO, il compte ce que la Centrale peut donner, pas ce qu'elle donne (il annonçait un manque à tort).
- Corrigé au passage : la carte de la Centrale oubliait le courant de l'abonnement (« 40 / 65 » contre « 40 / 85 » en haut de l'écran) ; au téléphone, les trois étages d'une ligne se chevauchaient dans la salle des machines.
- **Mesuré**, huit profils, quatre tirages, 30 jours. La règle seule : + 3 % de niveau moyen (Du soir : + 6 niveaux, à chaque tirage ; les autres profils bougent dans le bruit). Le Régulateur seul : + 11 %.
- Simulateur : il achète le Régulateur dès qu'il a deux fois son prix. Un défaut de jugement est corrigé : à la main, il réglait la Centrale à 110 % de la demande, puis refusait de monter ses bâtiments faute de marge. Ce défaut lui coûtait 7 % : **les anciennes mesures sont un peu trop basses**.
- Reste, pour plus tard : l'économie a deux issues. Un « Régulier » finit vers 60 ou vers 92 au jour 30, rarement entre les deux. Dans la partie basse, le charbon prend 67 % des dépenses, contre 46 % dans l'autre. Le prix du charbon (0,1 TX le kg, BIBLE §8.7) n'est pas touché : le rythme dépasse déjà celui de D1143.

**D1528 · 22/12/2026 · Ordres de raid : ordre contre ordre entre colons** (Preda, 22/12 : « on ne vit jamais le combat en temps réel, on ne voit que des replays » : tout se décide donc avant).
- L'assaillant donne trois ordres à sa flotte, un par temps, dans la fiche de la colonie ; il peut les changer jusqu'à l'arrivée depuis la page de la flotte. La base suit son plan de défense permanent (Périmètre), et tout ce qui la défend avec elle.
- **Un ordre annule celui d'en face, en rond** : Tir de barrage annule Tir concentré, qui annule Rempart, qui annule Surcharge, qui annule Tir de barrage. Un ordre annulé vaut « Feu à volonté » à 75 %, et coûte quand même.
- **Les ordres d'en face sont cachés.** Après un raid, le rapport montre ceux des deux colons, et la fiche de la colonie rappelle les siens au raid suivant : elle a pu en changer. C'est là que se joue la partie.
- Coûts : ceux de l'assaut (D1516) pour la flotte, ceux de la défense (D1500) pour la base. L'usure des ordres ne fait jamais tomber une base.
- Un raid est court (4 à 9 salves) : son premier temps dure 1 salve, le deuxième 2, le reste est le Corps à corps.
- **Pas d'ordres dans une interception** (flotte contre flotte) : mesuré, elle tient en une ou deux salves ; seul le premier ordre aurait compté.
- Le raid se voit en replay des deux côtés (mené, subi), avec les ordres et le bilan. « Raid subi · … » nomme l'assaillant dans la liste des rapports.
- Mesuré au banc (raid de 14 Buggys armés contre une base au niveau 5, ce que garde la flotte moins ce que garde la base, en points) : − 50 sans ordre des deux côtés ; − 10 avec le meilleur plan contre une base sans plan ; − 73 avec le pire. Avec 9 Buggys : − 79, − 63, − 88. Chaque plan a un plan qui le bat. PROVISOIRE : tous les chiffres.
- **Une base sans plan de défense tient moins bien qu'avant face à une flotte qui donne des ordres.**
- Simulateur : chaque raid tire ses ordres au hasard des deux côtés. Rien ne bouge sur 60 jours : son pillard n'envoie qu'un Buggy, détruit à chaque fois (constat de D1319, Q-K312 toujours ouverte : il faut une quinzaine de véhicules pour piller).
- Corrigé au passage : « Rapport détaillé », dans le bilan du replay, n'ouvrait pas le rapport ; au téléphone couché, les boutons de ce bilan sortaient de l'écran ; en 1024 × 768, le bandeau « Visite » écrasait son texte.

**D1529 · 22/12/2026 · Les records des épreuves de l'Ordre** : par épreuve réussie, la meilleure valeur de chaque mesure (cycles, perte, cases) parmi tous les colons des trois planètes, et qui la tient. Un tableau sous les épreuves, « Record » sous chaque médaille, « Nouveau record du système » quand on bat quelqu'un. On ne voit que les records des épreuves qu'on a réussies : le record ne donne pas la réponse. Rien n'est payé.

## Ce qu'un regard neuf a trouvé (D1530 à D1541)

Un deuxième Claude, sans rien savoir du jeu ni de ce qui avait été fait, a rejoué deux heures et noté 25 défauts (`AUDIT-DEUX-HEURES.md`). Chacun a été vérifié avant d'être corrigé.

**D1530 · Finir la prise en main ouvre tout.** Ancien défaut, **aussi sur `main`** : la finir vraiment laissait sept enseignes de la Métropole, le Labo et la surcadence fermés pour toujours. Seuls ceux qui cliquaient sur « Passer » les avaient.

**D1531 · Passer la prise en main vaut la finir.** Ancien défaut, **aussi sur `main`** : « Passer » donnait une base abîmée, sans argent, le Fox en pièces. Elle donne maintenant la même base que celle qu'on obtient en la jouant.

**D1532 · Le menu du compte s'ouvre à la Métropole.** Ancien défaut, **aussi sur `main`** : il se refermait aussitôt, à la Métropole et dans les enseignes.

**D1533 · Prévenir avant d'améliorer** : le bouton « Améliorer » dit ce que le niveau suivant va dépasser (CPU, courant). Avant, on l'apprenait après avoir payé.

**D1534 · L'Appeau dès l'accueil** : une carte dit le palier, les étoiles et la prime. Au Périmètre, les chances et le bouton passent avant la liste de la horde.

**D1535 · Petits gestes** : une place libre du Périmètre se touche pour y poser ce qui va là ; les messages sont opaques et ne couvrent plus le titre ; un but atteint par un combat attend la fin du replay ; « Charger » peut partir livrer dans la foulée ; des textes se contredisaient (Avant-poste ou base, vendre ou garder).

**D1536 · La brèche** (« les vagues n'ont aucun poids : gagner ou perdre ne change rien »).
- L'Essaim va au bruit : une horde vise la machine de production qui tire le plus de courant à son arrivée. Jamais le Commandement, la Centrale, l'Entrepôt, le Quai ni la défense. La page du Périmètre nomme sa cible et le risque.
- Si ses coups dépassent 1,5 point (bouclier déduit), elle y ouvre une brèche : la machine s'arrête une heure environ. **Rien n'est détruit** (D694) et les attaques restent gérables (D1368). La colonie répare seule ; chaque robot de l'équipe de maintenance répare aussi vite qu'elle, et commence par là.
- Une machine gourmande de peu de valeur peut servir d'appât. Une horde de l'Appeau n'ouvre pas de brèche.
- Mesuré au banc, contre des hordes à la mesure de la base : sans ordre, 45 à 87 % ouvrent une brèche ; avec le meilleur plan de défense, 0 à 20 %. Trois tourelles de départ contre les premières hordes : aucune.

**D1537 · Les imprévus** (« à mon retour, rien ne m'attend »).
- Douze petites affaires à deux ou trois réponses : un cargo en panne, des œufs sous l'Excavation, une sœur de l'Ordre à la porte, un inspecteur qui compte lentement… Le prix, le gain et les chances sont écrits sur chaque bouton ; une réponse au moins ne coûte rien.
- Au plus un toutes les 8 heures réelles, jamais empilés : absent trois jours, on en trouve un. Il attend sans date limite. Aucun pendant la prise en main ni avant la première horde. Un imprévu ne revient pas avant six autres.
- Les montants montent de 1 % par niveau de bâtiment. Le serveur tire le résultat.
- Données : `donnees/incidents.toml` ; textes : `fr.json` (jeu.incidents). En ajouter un, c'est écrire ces deux endroits.

**D1538 · Le bilan de l'absence** : « Pendant ton absence » commence par ce que la base a gagné et dépensé sans le joueur (TX, matières, pièces). Compté sur l'appareil où il joue.

**D1539 · « Stockage plein » ne se répète plus.** Ancien défaut, **aussi sur `main`** : tant que le joueur ne faisait rien, ce message revenait chaque seconde et le compteur de messages non lus montait tout seul. L'alerte porte maintenant l'heure où le stockage est arrivé à 90 %.

**D1540 · L'accueil ne reste plus noir.** Après un replay, la carte graphique peut perdre la 3D de l'accueil : le fond restait noir. L'image du décor revient tout de suite, et la 3D se rouvre toute seule une fois.

**D1541 · Mots justes** : la consigne des épreuves dit que l'entrée et la sortie se déplacent ; un contrat de gardes qui ne change rien aux chances le dit (« 100 %, sans changement ») au lieu de « 100 → 100 % ».

PROVISOIRE : tous les chiffres de D1536 et D1537.

**D1542 · 22/12/2026 · Au téléphone, l'attaque tient dans la première rangée**, entre le titre et l'avatar (« Attaque 2:44:38 »). Avant, elle ajoutait une barre entière et poussait la page. Le toucher mène au même endroit.

**Mesuré au simulateur** (14 jours, huit profils, avec et sans imprévus) : les imprévus rapportent 1 000 à 3 000 TX en deux semaines aux profils présents ; le niveau des bases ne bouge pas au-delà du hasard, et aucun profil ne se bloque avec la brèche.

**D1543 · 22/12/2026 · Le second regard neuf : ce que l'écran disait de faux.**
- **Épreuves, à la souris** : à 1366 × 768, le plateau passait par-dessus la barre d'outils et prenait ses clics (Retirer, Vider, Annuler…). La barre est devant.
- **Autonomie de la Centrale** : tout le stock était divisé par le débit du seul combustible qui brûlait ; ajouter de la biomasse la faisait baisser. Chaque combustible compte maintenant à son débit, l'un après l'autre.
- **Combustible acheté** : il décharge à l'Entrepôt (D1435, inchangé). La commande le dit, et « À faire » annonce le cargo en route et ce qu'il restera à faire.
- **Panne** : un imprévu qui arrête une machine ne s'appelle plus « Brèche ouverte par la horde ». Même arrêt, même réparation.
- **Réparer** : le bouton mène à la machine ; si une équipe attend, il l'envoie. Sans équipe, l'écran dit que la colonie répare seule (il parlait d'une équipe qui n'existait pas).
- **Munitions** : sans munitions, le panneau de la première horde le dit d'abord et propose de charger. L'Appeau montre ce qu'un appel tire et prévient s'il n'en reste pas assez pour l'attaque annoncée.
- **Bouclier** : le conseil « plus tôt allumé, plus chargé » était faux : éteint, il se charge plus vite (D1475). La ligne montre sa charge.
- **Gisements** : la prise en main ne promet plus deux gisements : les bases n'en ont plus depuis D1107.
- **Cartes « But atteint » et fin de chapitre** : à droite, comme voulu par D1369 ; une vieille règle les ramenait au milieu, sur ce qu'il fallait toucher.
- **Au retour** : un stockage annoncé « à 90 % » est dit plein s'il l'est, ou n'est plus cité s'il a été vidé. Quand le courant manque de moitié ou que l'Entrepôt bloque, « À faire » passe en premier.
- **Stockage** : ce que le joueur vient lui-même de remplir ne lui est plus signalé.
- **Prime de la première horde** : écrite sur la carte de fin et dans le rapport. **Tourelles en location** : comptées à part au Périmètre. **Fiche d'un véhicule** : « Tourelles acceptées ».
- **Carnet** : « Repousse une vraie vague » ne se paie plus après une horde de l'Appeau (elle a son propre but).
- **Véhicule abîmé d'un quart ou plus, rentré à la base** : signalé dans « À faire », avec le lien vers sa flotte.
- **Labo** : sans Labo ni Chantier, les deux verrous sont dits ensemble, et « monte-le au niveau 1 » remplace « construis-le ».
- **Téléphone** : dans l'Appeau, les chances et le bouton d'appel restent en bas de l'écran pendant qu'on choisit ses ordres ; le bord des onglets s'estompe quand il en reste à droite.
- **Front** : la prise en main dit « les bastions », comme la carte (elle disait « les forts »).
- **Prologue** : le bouton qui le passe dit sur quelle planète la base se pose (le clic unique de Preda reste).

**D1544 · 22/12/2026 · Hordes plus sérieuses, Appeau moins généreux.** PROVISOIRE.
- Une horde est taillée à 0,9 de ce que la défense repousse (0,8 avant), et à 0,9 de cette taille juste après la première (0,75 avant), avec la même montée sur deux semaines. Elle est toujours repoussée (D1368 : « toujours gérable ») ; sans ordres, elle laisse une brèche.
- Appeau : 60 TX par étoile + 15 par palier (100 + 25 avant). Neuf paliers donnaient 5 400 TX en quelques minutes, contre environ 375 TX pour dix heures de mine.
- Le crédit de départ de la Banque (10 000 TX) est un choix de Preda : inchangé.

---

**Premiers avis de Preda (22/12/2026 au soir).** Gardés (« ok ») : le carnet, la page d'accueil du site en 3D, la photo de la Façonneuse, le retour en jeu, le bleu des replays, le téléphone, « Passer » la prise en main. « Il faudrai que je test » : les clics en moins. Sans réponse : la carte (D1507). Le reste est repris ci-dessous, D1545 à D1549 ; ces cinq décisions remplacent celles qu'elles citent.

**D1545 · 22/12/2026 · Plus d'ordres avant un combat, plus de brèche ; l'Appeau devient une mission de la Capitale.** Remplace D1500, D1502, D1515, D1516, D1528, D1534, D1536 et la partie Appeau de D1544.
- Preda sur le plan de défense : « suis pas tres fans du concept, surtout qu'on peut ce faire attaquer a tout moment par un joueur d'une autre planete ». **Retirés** : ordres de tir, plan d'assaut, ordres de raid.
- Preda sur la brèche : « non le ralentissement de la base doit etre pat sa barre d'etat ou de degat ». **Retirée** : aucune horde n'arrête plus une machine ; ses coups baissent l'état de la base. Hordes : taille d'avant D1544.
- Preda sur l'Appeau : « on peut essayer de garder l'appeau maintenant qu'il es develloper pour des missions de la capital, qui consisterai a reveiller un nid pour subir sa vague afin (RP PARLANT) de soulager un front / des bastions ».
- **Soulager le front** (Capitale, Preum's) : jusqu'à trois bastions sous pression sont proposés. La carte dit la horde, son arrivée, les chances de la repousser et la prime. Accepter réveille le nid : sa horde vient à la base, et le nid laisse son bastion tranquille 8 h. Prime entière et 15 de réputation si elle est repoussée, la moitié si elle passe.
- Il faut 3 tourelles avec des munitions, 3 h de repos, et aucune attaque en route. La mission compte comme l'attaque du jour : jamais deux.
- Données : `[appeau]` de `donnees/front.toml`. Migration `0085`. Banc : `banc_de_l_appeau`.

**D1546 · 22/12/2026 · Un imprévu par jour, au retour.** Preda : « les imprévus peuvent peut etre, etre une bonne idée mais une fois par jour, lors de la reconnexion ». Un seul par jour réel (heure de Paris), à la première reconnexion ; jamais empilés. Remplace « toutes les 8 heures » de D1537.

**D1547 · 22/12/2026 · Deux retraits.** Preda a répondu « non » : les machines au ralenti (D1527) et la base en 3D à l'accueil (D1503, D1540), avec leurs réglages et leurs textes. Une machine sans travail consomme comme avant ; l'accueil retrouve son image.

**D1548 · 22/12/2026 · Périmètre : des lignes pour les tourelles, un module par ligne.**
- Preda : « dans perimetre, ligne 1, 2, 3 etc... sont dédier au tourelle. le bouclier a sa propre categorie mais ne prend pas de ligne tout comme le radar ». Les tourelles se rangent par lignes ; Bouclier et Radar ont chacun leur catégorie et leurs places, sans prendre de ligne ni de place de tourelle.
- Preda : « Plan de défense, pourra peut etre, etre utile. on debloquera une de ces fonctions via un module qu'on mettra sur une lignes ». Quatre **modules de tir**, un par ligne, choisis une fois et valables à chaque combat : barrage (2 coups à 52 %, moitié de munitions en plus), tir concentré (même cible jusqu'à ce qu'elle tombe, 15 % plus fort), surcharge (30 % plus fort, use un peu la base), rempart (30 % de dégâts en moins, tir à 95 %).
- Chez Defense Steel (1 800 à 2 400 TX) ou fabriqués par un Worker (D1600). Les tourelles louées ne sont dans aucune ligne.
- Mesuré (`banc_des_modules_de_tir`) : contre des hordes moyennes, 98 à 100 % repoussées avec ou sans module, mais 2,2 à 2,7 points de dégâts au lieu de 3,1 ; contre des hordes fortes, 17 à 100 % repoussées au lieu de 0 à 66 %.
- Un module occupe **1 CPU** (`module_cpu`) : voir la mesure à la fin de D1549.

**D1549 · 22/12/2026 · Les épreuves de ligue.** D’abord à la place de la guerre des drapeaux (D1422, D1525) ; **corrigé par D1550** : en plus d’elle.
- Preda : « on pourrai imaginer a la place de la guerre des drapeaux, une epreuve de league, chaque league aurai ces epreuvres, celle que ta créer "epreuves de l'ordre" serai pour les workers ».
- Page EDG de la Capitale. Chaque semaine, du mardi au lundi, une épreuve par ligue, la même pour tous ses colons sur toutes les planètes. **Raider** : une flotte prêtée contre une horde, vue en replay. **Trader** : une tournée de marchés. **Worker** : une pièce à monter. **Support** : couvrir les postes du front. **Logistic** : un convoi à livrer.
- Trois objectifs, une étoile chacun, calculés par le jeu à partir de la meilleure réponse trouvée : toujours atteignables. Le serveur rejoue chaque réponse. 150 TX par étoile, une fois.
- Les étoiles des 3 meilleurs de chaque ligue font le total de la planète ; à la clôture, une somme au Trésor public (5 000, 3 000 et 2 000 TX depuis D1550).
- Tout colon peut essayer les cinq. Seul un colon de la ligue présente sa réponse, donc à partir du niveau du Commandement qui ouvre les ligues (4 depuis D1552). Les 12 montages de l'Ordre et leurs records restent, pour les Workers.
- Données : `donnees/epreuves_ligue.toml`. Migration `0086`. Banc : `banc_des_epreuves_de_ligue`.

**Trouvé en vérifiant D1545 à D1549 (22/12/2026).**
- **Horde qui passe sans combattre** (ancien défaut, aussi sur le site de test) : une petite horde aérienne n'avait parfois que des nuées, qui ne frappent que dans les airs (D842). Aucun tir, une victoire pour rien, et un replay qui dit « Ce combat ne peut pas être rejoué ». Une horde garde maintenant toujours de quoi frapper le sol ; un ancien combat sans tir ne propose plus de replay. Essai : `une_petite_horde_aerienne_frappe_quand_meme`.
- **Module de tir : 1 CPU au lieu de 2.** Simulateur, 14 jours, trois graines, huit profils : à 2 CPU, 6 % de niveaux en moins que sans module ; à 1 CPU, 2 %. Le simulateur ne mesure que ce coût : ses vagues arrivent avant l'achat du module. Le gain en défense vient du banc (D1548).
- Le simulateur ne sait pas réveiller un nid (il n'a pas de serveur).

**D1550 · 22/12/2026 · Les épreuves de ligue en plus de la guerre des drapeaux.** Corrige D1549.
- Preda : « l'epreuve de ligue ne doit pas remplacer la guerre des drapeaux, elle doit etre en plus et toute les ligue en meme temps une fois par semaine ».
- La guerre des drapeaux est revenue telle qu'avant : drapeaux pris en raid, transit, saison gagnée, 10 000, 6 000 et 4 000 TX au Trésor public.
- Les cinq épreuves de ligue sont ouvertes en même temps, une fois par semaine, sur la même semaine que les drapeaux (du mardi au lundi). Elles versent leur propre somme au Trésor public : 5 000, 3 000 et 2 000 TX (la moitié, choix provisoire).
- L'EDG, à la Capitale, a deux onglets : « Épreuves de ligue » et « Guerre des drapeaux ». Les Classements ont les deux : Drapeaux et Étoiles.
- Route `GET /api/epreuves/ligue` pour les étoiles, `GET /api/effort` pour les drapeaux. Migration `0087` (`gains_epreuves`).
- Les drapeaux de la semaine en cours : « pas grave il n'y a pas de réel joueur juste des alpha testeur amis ». Ils ne sont finalement pas perdus.

**D1551 · 22/12/2026 · Périmètre sans places libres, module à part, dégâts dans la barre du haut.** Corrige D1535 et D1548.
- Preda : « pas besoin de montré les place libre ». Le Périmètre, le bouclier et le radar ne montrent plus que ce qui est posé ; le compte de la ligne (2 / 3) dit la place qui reste. Tout se pose depuis l'inventaire (D1151) ; quand plusieurs lignes ont de la place, la fiche demande laquelle.
- Preda : « les modules doivent etre présenter dans les lignes mais de façon un peut séparer des items pour pas qu'on les melange ». Une ligne par rangée : ses tourelles, un trait, puis « Module de tir » et le module.
- Preda : « il manque dans le header la signalisation de la barre de degat ». Les dégâts sont toujours dans la barre du haut, même à 0 %, avec leur barre rouge ; l'état a la sienne. Change D1432 et D1521, qui cachaient les dégâts à 0 %.

**D1552 · 22/12/2026 · Les ligues s'ouvrent au Commandement niveau 4.** Remplace le niveau 25 de D614.
- Preda : « donne l'acces au league assez tot ».
- Mesuré au simulateur (14 jours, 3 tirages, joueurs qui visent leur ligue) : le deuxième jour pour qui vient trois fois par jour, le quatrième ou cinquième pour qui vient une fois par jour, vers le sixième pour qui joue surtout le week-end, du dixième au treizième pour l'occasionnel. Au niveau 5, le joueur d'une visite par jour attendrait le huitième.
- La Chambre de Commerce dit le niveau demandé et mène au Commandement. Dans le carnet, le but de la ligue vient avant la suite et donne 1 500 TX ; les 5 000 TX passent au Commandement 10.

**D1553 · 23/12/2026 · Réunion avec le site de test : le jeu du Worker (D1630 à D1637) et le replay 3D (D1700).** Envoyée sur le site de test le 23/12 avec D1500 à D1552 (Preda : « Envoie-la »).
- Gardé des deux côtés, sans rien retirer : l'atelier de montage sert à la ligne du joueur, à l'épreuve de ligue, à la commande spéciale et au programme des bras.
- Pour un Worker, deux casse-têtes par semaine sur la Façonneuse : l'épreuve de ligue (EDG, étoiles pour la planète) et la commande spéciale (page du bâtiment, TX d'une compagnie). Les pièces et les contraintes diffèrent. À regarder par Preda : garder les deux, ou n'en garder qu'un.
- Les armoires de modules de ligne prennent aussi les moteurs électriques au plan de montage du Constructeur.

**D1554 à D1563 · 23/12/2026 · Les quinze points de Preda, après l'essai du site de test.** Codés dans la branche `premium`, pas envoyés.

**D1554 · Une horde n'attaque jamais un bastion qui n'existe plus.**
- Preda : « il y a deux hordes sur la version en ligne qui pars attaquer un bastion qui n'existe pas ».
- Cause trouvée dans le code : une horde gardait son cap quand son bastion tombait ou quittait le service pendant qu'elle était en route. Elle se tourne maintenant vers un autre bastion ou rentre au nid. Les deux hordes du site de test n'ont pas pu être regardées : à revoir en ligne après l'envoi.

**D1555 · Des noms en moins.**
- Preda : « pas besoin de mettre sous les bouton le nom espace planete composant » : les trois boutons de vue n'ont plus que leur symbole sur ordinateur (le nom reste au survol). Au téléphone, la barre du bas garde ses noms (choix provisoire).
- Preda : « pas besoin d'afficher dans la vue espace les noms des planete en avance » : les noms arrivent avec la scène, une seule fois.

**D1556 · Les symboles de l'État en noir et blanc, le barrage en hexagone.**
- Preda : « le barrage doit avoir une forme hexagonal. les infrastructure d'etat doivent avoir leur symbole en noir et blanc ».
- Fond noir, liseré et dessin blancs pour l'Iris, les mines, fermes, raffineries, usines, habitations, barrages, Superviseurs, bastions, Capitale et Métropoles. Chaque sorte d'infrastructure a son dessin. Le liseré ne prend une couleur que si la structure va mal ; un bastion en réserve est gris.

**D1557 · Excavation : une place de ROBX par tranche de 10 niveaux.** Avant : 1 + n/3 lignes de 6 ROBX.
- Preda : « excavation devrai donner 1 place de robx par tranche de 10 niveau, et au niveau 1 ne donner qu'une place ». Niveaux 1 à 9 : une place ; 10 à 19 : deux ; et ainsi de suite.
- Un ROBX fait donc le travail d'une ancienne ligne (Gen I : 120 kg/h et 12 MW, au lieu de 25 et 3) et chaque niveau le pousse de 4 %. Chiffres provisoires, revus pour que la progression reste la même : simulateur, 14 jours, huit profils, niveaux de base égaux ou un peu plus hauts qu'avant.
- Preda : « dans excavation pas de bouton charger dans la raffinerie » : retiré. « Profondeur et recherches » est passé dans l'onglet Niveau.

**D1558 · Chantier : la ligne 1 a une tâche.**
- Preda : « la ligne 1 doit pouvoir etre attribuer a une tache, de base a la maintenance et pouvoir mettre des robx pour réparer ».
- Tâche Maintenance au départ : ses ROBX réparent la base. Tâche Fabrication : la ligne fabrique comme les autres. Pareil pendant la prise en main.

**D1559 · Une jauge en % sur chaque stockage.**
- Preda : « il me faudrai une jauge dans Stockage Entrée et sortie pour représenté a combien de % mon stockage es plein. pareil pour les autre stockage ».
- Un seul composant (`circuit/JaugeStockage.svelte`) pour l'Entrée et la Sortie de la Raffinerie, l'Excavation, l'Entrepôt, le Quai, le Chantier et les autres bâtiments. 100 % ne s'affiche que quand c'est vraiment plein.

**D1560 · Ni place libre au Commandement, ni bouton vers les boutiques.** Suite de D1551.
- Preda : « pas besoin de signifier "Place libre" dans le commandement, le joueur le vois » et « je ne veut pas de bouton qui incite a aller aux boutique de la metropole ou capital "Recruter chez Latter Electronics" ».
- Retirés de toute la base, pas seulement du Commandement. Gardés : les liens à l'intérieur des villes, « Vendre la sélection » à l'Entrepôt, les buts du carnet.

**D1561 · Quai et en-tête.**
- Preda : « À la base je veut voir Entrepôt et en dessous Cuve » : dans le panneau « À la base » du Quai, l'Entrepôt puis la Cuve.
- Preda : « il faut que ce soit marquer TX dans le header quand je suis un joueur de teide, mais AX quand je suis un joueur de aliare » : l'étiquette suit la planète de la base (TX, AX, CX sur Celean).

**D1562 · Une bannière par projet de recherche.**
- Preda : « les recherche doivent etre plus jolie et comporter une petite baniere pour chaque projet de recherche ».
- Neuf cartes avec leur image (toutes déjà dans le jeu, rien de téléchargé), la profondeur en grand, une teinte par profondeur, l'état (faite, en cours avec sa barre, verrouillée).

**D1563 · De vraies orbites, et des fenêtres de saut court.** Remplace la durée des sauts d'avant (vers Aliare, au plus court une fois par semaine ; vers Celean, une fois tous les dix jours).
- Preda : « il faut que le deplacement des planetes soit logique es coordonnée, afin d'offrir une ou deux fois par jours des opportunité de saut hyperespace court vers une autre planete pour favoriser le pillage ».
- Chaque planète a une orbite dans `donnees/flottes.toml`. La durée d'un saut est la distance entre les deux planètes à l'instant du départ ; la vue Espace dessine ces mêmes positions.
- Teide croise Aliare toutes les 22 h et Celean toutes les 26 h : une fenêtre par jour vers chacune, de 3 à 4 h, qui glisse d'un jour à l'autre. Aliare et Celean se croisent toutes les 12 h environ.
- Depuis Teide, le saut dure environ 30 minutes au plus près, 2 à 3 h au plus loin.
- Dans la vue Espace, un arc vert dit la durée du saut et le temps qui reste ; la fiche de la planète, l'écran du saut et la page de la flotte disent quand la prochaine fenêtre s'ouvre. Essai : `les_planetes_se_croisent_une_ou_deux_fois_par_jour`. Chiffres provisoires : Q-K342.

**Trouvé en vérifiant D1554 à D1563.**
- Prise en main sur Celean : la légende de la carte restait ouverte et couvrait la Métropole à cliquer, le joueur restait bloqué à l'étape 31. Elle se referme maintenant toute seule. Prise en main rejouée en entier avec deux comptes neufs, sur ordinateur et au téléphone.
- Pas touché : Celean est écrite « NON COLONISÉE » dans la vue Espace alors que des colons peuvent s'y installer. À décider par Preda.

**D1564 · 23/12/2026 · Savanah épuisée ne trouve plus rien.** Retour d'un joueur : « Savannah (même épuisé) continue à pouvoir trouver des conteneurs un peu partout sur la map ».
- Cause : à 0 %, quelques secondes à la base lui rendaient un dixième de point, et ce dixième suffisait pour une trouvaille de plus à chaque sortie. Mesuré : 32 trouvailles en 60 sorties, après une minute de repos.
- Maintenant il lui faut de quoi payer la trouvaille (10 points, soit 24 minutes à la base). En dessous, sa fiche dit « Épuisé : repos à la base ». Essai : `savanah_epuisee_ne_trouve_plus_rien`.
- Autre source de confusion : les trouvailles des autres colons, visibles par tous après 5 minutes, étaient signées « Savanah · nom de la base ». Elles ne portent plus que le nom du colon.

**D1565 · 23/12/2026 · Au téléphone, envoyer une flotte ne change plus le zoom.** Retour du même joueur : « sur mobile aussi possible de désactiver le dézoom de la map quand tu veux envoyer quelqu'un ( ça commence à être soulant ) ».
- La carte reculait pour montrer la flotte et sa destination ensemble. Elle garde maintenant le zoom du joueur et glisse juste ce qu'il faut pour sortir la destination de dessous la fiche ; si on la voit déjà, elle ne bouge pas. L'ordinateur n'a jamais reculé.

**D1566 · 23/12/2026 · Vue Espace : rien que la scène, les sauts courts sur demande.**
- Preda : « enleve aussi le "NON COLONISÉE" sur Celean et colonisée sur aliara. et le saut court doit etre une option visible que quand j'en ai besoin, sinon sa gache la beauté de la scene ».
- Les planètes habitées ne portent plus que leur nom ; « MA PLANÈTE » reste sur celle du joueur. La fiche de Celean ne la dit plus verrouillée : ses Métropoles et sa température.
- L'arc vert, son étiquette et les lignes « Saut court vers … » des fiches ne paraissent plus d'office. Un bouton « Sauts courts », à droite des onglets des systèmes, ouvre la liste (durée du saut, temps qui reste, prochaine fenêtre) et trace l'arc. Il se referme à chaque visite. Au téléphone, le bouton n'a que son symbole.
- L'écran du saut et la page de la flotte gardent leurs indications : c'est là qu'on en a besoin.

**D1567 · 23/12/2026 · L'ancienne carte de Teide ne s'affiche plus avant la nouvelle.**
- Preda : « je vois une ancienne version de la carte de teide (qui contient de la lave) sur la version local puis ce charge instantanément apres la nouvelle ».
- Cause : le site embarquait encore les images des anciennes cartes (v3), montrées le temps que les cartes en calques arrivent. Le défaut touchait toutes les planètes, en ligne aussi, ainsi que l'écran d'arrivée d'un colon et le choix d'un site.
- 48 aperçus (12 planètes, 4 saisons, 1 600 × 1 000) tirés des cartes actuelles les remplacent : `client/src/images/carte/apercu`, fabriqués par `outils/apercus-cartes.mjs`, à relancer quand une carte change.
- Les anciennes images (207 Mo : `client/src/images/carte/*.webp` et `k42/`) ne servent plus et ne partent plus dans le site. Elles sont encore dans le dépôt : à supprimer si Preda est d'accord.

**D1568 · 23/12/2026 · Un symbole de couleur pour chaque institution de la Capitale.**
- Preda : « travaille le menue rapide de la capital, les nom meritrai un symbole de couleur a coté pour bien differencier (comme la metropole) ».
- Douze symboles, douze couleurs, dans le menu rapide et sur les cartes de la page Capitale ; le trait de l'institution ouverte prend sa couleur. Le menu est rangé par familles (Services, Service consultatif, Politique, Bâtiments), séparées d'un trait comme à la Métropole. « Chambre de Commerce » y devient « Chambre » pour que tout tienne sur une ligne en 1366.

## Deuxième critique du 23/12/2026 (D1569 à D1582)

Preda a demandé une nouvelle phase de critique et d'amélioration, en autonomie. La critique notée est dans `AUDIT-DEUXIEME-PHASE.md`. Chiffres et mots choisis par Claude ; quatre choix de jeu attendent Preda (Q-K343 à Q-K346).

**D1569 · 23/12/2026 · Une alerte seulement quand la base est vraiment ralentie.**
- La base écrivait « Ralentie par son état » dès 99 % d'état. L'alerte ne paraît plus qu'en dessous de 90 % du débit normal. Le ralentissement lui-même n'a pas changé (`RALENTIE_SOUS`, `crates/moteur/src/bilan.rs`).

**D1570 · 23/12/2026 · Les missions du front ont un vrai risque.** Précise D1545.
- Avant : 100 % de chances affichées, 250 TX, toutes les trois heures. La réduction des hordes accordée aux nouveaux joueurs (D1368) s'appliquait aussi à une horde que le joueur appelle lui-même, et l'ancienne règle (90 % de ce que la défense tient) laissait trop de marge.
- Maintenant : la horde réveillée est la plus grande que la base, telle qu'elle est à cet instant, repousse encore 75 fois sur 100 (`chances_visees_pct`, `donnees/front.toml`), sans cette réduction. Les gros monstres entrent d'un bloc : la horde se complète avec les plus faibles du nid, une par une, jusqu'à ce risque.
- Mesuré, de 3 à 16 tourelles : 73 à 99 % de chances selon la base et le nid ; environ 1 point de dégâts quand la horde passe. Les chances restent écrites avant d'accepter, la prime ne change pas.
- Ce n'est pas l'Appeau à paliers refusé par Preda : toujours une horde, un nid, un bastion.

**D1571 · 23/12/2026 · Trois écrans de la prise en main et du chargement.**
- L'Excavation montrait « 0 kg / 200 kg, vide » jusqu'à la fin de la prise en main, alors que son minerai partait déjà à l'Entrepôt. Le stockage ne se montre que pendant les gestes qui s'en servent, puis une ligne dit où part le minerai.
- Le Périmètre s'écrasait dans une colonne de 50 pixels : ses lignes prennent toute la largeur.
- « Ouverture de la base… » et « Base injoignable » sont au centre de l'écran sur tous les appareils (coin haut gauche, avant, téléphone couché).

**D1572 · 23/12/2026 · La carte en moins de clics.** Prolonge D568 et D1462 : la carte s'ouvre toujours sans flotte choisie.
- Une seule flotte : ouvrir un lieu la prend d'office ; il reste un clic, « Envoyer ».
- Plusieurs flottes : la fiche du lieu les propose toutes, avec le temps de trajet de chacune, ou « Pas de route ».
- Une flotte arrivée propose son geste en bas de la carte, en un clic. « Récupérer et rentrer » et « Livrer et rentrer » passent devant les ordres simples.
- Un lieu inaccessible par la terre n'affiche plus de bilan de carburant.
- En jeu libre, la phrase « Aucune flotte choisie… » disparaît du bas de la carte : elle cachait des lieux.
- Une fiche écrit « Lingot de fer ×3, Pompe Gen I » au lieu de « Lingot de fer 3, Pompe Gen I 1 ».

**D1573 · 23/12/2026 · La carte ne s'ouvre plus sur une grille noire.** L'aperçu de la planète (D1567) se charge en silence une seconde et demie après l'ouverture de la base, sauf si l'appareil demande d'économiser ses données.

**D1574 · 23/12/2026 · Spatioport : plus d'emplacement libre dessiné.** Application de D1551, oubliée là : le compte du titre suffit.

**D1575 · 23/12/2026 · La marée se dit par son côté.** « Marée côté A / B » devient « Marée haute au nord-ouest ».
- Mesuré sur les grilles de cinq planètes : le côté noyé tourne avec la saison, le même partout (l'été de Celean tire un peu plus vers l'ouest). Première marée : ouest au printemps, nord-ouest en été, est en automne, nord-est en hiver ; la deuxième est à l'opposé.

**D1576 · 23/12/2026 · La commande du jour n'est « à faire » que si elle est à portée.** Taillée pour douze bases, elle s'affichait aussi pour une base qui aurait mis des jours à la réunir. Elle ne paraît dans « À faire ici » que si ce qui manque sort de l'Excavation en un jour. Elle reste ouverte à tous sur sa page.

**D1577 · 23/12/2026 · Prise en main : la fiche de l'objet se ferme avec le geste fait.** Restée ouverte, elle poussait la consigne suivante hors de l'écran.

**D1578 · 23/12/2026 · Le choix de la planète dit son minerai exotique**, à côté des distances de D1478. Le fond (chaque planète a-t-elle un vrai avantage ?) est Q-K346.

**D1579 · 23/12/2026 · Infrastructures : le même en-tête que les Superviseurs et les Bastions.**

**D1580 · 23/12/2026 · Téléphone : « Chapitre terminé » se pose sur le nom de la base**, en haut, au lieu de cacher le titre de la page et ses boutons.

**D1581 · 23/12/2026 · Textes clairs et ombrés sur les photos** (Spatioport, têtes de panneaux).

**D1582 · 23/12/2026 · Un seul mot par chose, et une histoire qui se tient.**
- « Horde » partout (plus de « vague »), « bastion » partout (plus de « fort » pour ceux du Front).
- Port-Sélène est annoncée au largage : l'Aide de camp dit maintenant qu'elle n'a pas encore ouvert ses portes, puis qu'elle les ouvre. Avant, elle affirmait ne connaître que Val-Nadir.
- La première mission n'est plus « à deux pas » (elle est à 90 km) : elle promet surtout 500 kg de charbon, et une prime maigre.

**Rejoué après les changements** : deux comptes neufs, prise en main entière, ordinateur et téléphone, sans blocage ni erreur. Ce rejeu a attrapé un défaut de D1577 (la fiche se refermait toutes les secondes) et un sens de marée à l'envers dans D1575, corrigés avant l'enregistrement.

## Les réponses de Preda à la deuxième critique (23/12)

Preda : « 2/ ok, 3/ ok, 4/ non. Tu as mon autorisation pour en télécharger d'autres. Corrige le problème "L'aide prend un tiers de l'écran au téléphone". "Un niveau de bâtiment n'apporte qu'environ 4 %" : je veux une progression lente mais pas non plus escargot. Tu peux envoyer. » (le premier choix, Q-K343, reste sans réponse : rien n'est changé.)

**D1583 · 23/12/2026 · Téléphone : l'aide de la prise en main tient en peu de place.**
- Le texte prend toute la largeur ; le portrait devient une pastille sur la ligne du nom, avec « Passer la prise en main ». Environ 100 pixels de haut sur 844, contre 150 à 190 avant.
- Elle se replie en une ligne (la seule consigne à faire) : par son bouton, dès qu'on fait défiler la page, et quand une fiche s'ouvre. Un toucher la rouvre.
- Deux réponses au choix se mettent côte à côte. Téléphone couché : une seule rangée.

**D1584 · 23/12/2026 · L'en-tête dit la saison et le jour, plus l'heure** (Q-K344, « ok »). Elle courait treize fois plus vite que les durées écrites partout. Le smartphone montre l'heure du joueur, la vraie.

**D1585 · 23/12/2026 · La Façonneuse n'a plus de commande spéciale** (Q-K345, « ok ») : elle garde l'épreuve de ligue. Les commandes spéciales vont à l'Assembleuse et au Constructeur. Une commande déjà ouverte à la Façonneuse finit sa semaine. Ses huit fiches restent en réserve (`speciales.toml`, `ateliers`).

**D1586 · 23/12/2026 · Les niveaux de l'Excavation se sentent.** La mesure a montré pire que 4 % : du niveau 2 au niveau 10, un niveau n'apportait **rien**. Deux causes, corrigées :
- Le sous-sol à −50 m plafonnait à 125 kg/h, et un robot du niveau 1 en creuse déjà 120. Le plafond passe à 200 kg/h (`kg_par_m3` 2,5 → 4 ; les 50 m³/h de Preda ne changent pas). Il se remplit au niveau 10, quand vient la deuxième ligne et que −100 m prend le relais.
- « Répartir les lignes » comptait le débit de base des robots, sans leur niveau : plusieurs lignes se gênaient à la même profondeur, et des étages ouverts ne servaient à rien. Un essai le vérifie du niveau 1 au niveau 21.
- Chaque niveau de l'Excavation donne maintenant +8 % (4 avant), chaque niveau de la Façonneuse aussi (5 avant). Les autres bâtiments donnaient déjà 10 à 20 % : inchangés.
- Somme des niveaux de la base au bout de 28 jours, joueurs simulés, avant → après : acharné 128 → 136 ; régulier 118 → 127 ; régulier qui paie son confort 115 → 126 ; pillard 116 → 129 ; du soir 68 → 75 ; du week-end 70 → 86 ; régulier sans Buggy 65 → 89 ; occasionnel (dix visites) 37 → 37. Au bout de 90 jours : acharné 205 → 208 ; régulier 179 → 200 ; pillard 175 → 200 ; du soir 132 → 145 ; du week-end 140 → 152 ; régulier sans Buggy 110 → 157 ; occasionnel 55 → 52. Le rythme reste lent, ceux qui traînaient avancent. Les coûts, les attentes et les places de robots ne changent pas. PROVISOIRE.
- Ligue Worker, mesurée après la correction (TX par jour, avant → après) : mineur, trois passages, niveau 5 : 3 885 → 4 482 ; niveau 10 : 8 094 → 9 128 ; niveau 20 : 11 725 → 25 444 ; niveau 30 : 19 848 → 49 915. Commandes avec bras, niveau 20 : 19 411 → 43 834 ; niveau 30 : 34 328 → 82 794. Débutant suivi 90 jours : Excavation au niveau 20 à 22, contre 16 à 19. Les niveaux restent lents (matériaux et attentes), mais **un Worker gagne plus du double à partir du niveau 20** : l'ancien chiffre venait surtout des lignes entassées à la même profondeur. À rééquilibrer si les testeurs le confirment.

**D1587 · 23/12/2026 · Chaque infrastructure a sa photo** : trois résidences, trois mines, trois barrages, la raffinerie, l'usine de munitions et l'Arsenal. Onze photos libres (Unsplash), sources dans `IMAGES.md`.

**Q-K346 est close : « non ».** Aucun avantage de jeu par planète.

## La toxine, les types de joueurs et les gains (23/12, D1588 à D1592)

Preda : « Il ne faut pas payer le joueur : il doit se débrouiller avec ce qu'il a, sinon il ne fait pas la mission. Il doit être l'instigateur du déclenchement de la quête, et pas juste cliquer pour faire venir la horde à lui : il doit par exemple charger une toxine et la porter jusqu'à un nid de la couvée pour déclencher l'attaque de la couvée sur sa base. La première quête, ce sera sur une petite couvée, ensuite une plus grosse, et après la couvée mère, par exemple. Il faut voir ça comme une quête secondaire à réaliser. » (Q-K343 est close.)

**D1588 · 23/12/2026 · La quête de la toxine.** Remplace les préparatifs payés de la première horde et les missions du front que l'on acceptait d'un clic (D1545, D1570).
- Le joueur choisit la dose dans la page de Preum's, charge les bidons avec sa flotte, les porte au nid et les verse. Le nid s'agite dix minutes, puis sa horde marche sur sa base. Rien ne part d'un clic : sans le trajet, il ne se passe rien.
- Trois étapes, dans l'ordre : **la petite couvée** (60 kg de toxine, chargés à la Métropole voisine), **le nid du front** (600 kg, chargés chez un Superviseur ; il presse le bastion le plus abîmé, et le laisse tranquille huit heures), **la couvée mère** (une tonne, chargée à la Capitale).
- **Rien n'est payé**, ni avant, ni pendant, ni après. Une étape réussie donne de la réputation (15, 30, 60), une ligne au carnet et la suite de la quête.
- Une horde qui passe ne ferme rien : la dose se recharge, on revient mieux défendu.
- La quête finie, le laboratoire prépare encore une dose toutes les douze heures : le nid du front, à la mesure de la base (75 chances sur 100, D1570). Le front y gagne huit heures de calme sur un bastion.
- Avant de verser, le jeu écrit ce qui sortira du nid, dans combien de temps, et les chances de la base. Le combat reste un replay.
- Moteur `toxine.rs`, serveur `GET /api/toxine`, migration `0088`, écran `Toxine.svelte`, données dans `missions.toml`. PROVISOIRE pour tous les chiffres.

**D1589 · 23/12/2026 · Une horde réveillée court, et sa force est fixe.**
- Elle va trois fois plus vite qu'une autre et arrive en trois heures au plus : le joueur choisit l'heure de l'attaque, il est là pour la voir.
- Les trois étapes ont la même force pour tout le monde (1, 4,5 et 14). C'est la base qui doit grandir, pas la horde qui s'adapte. Mesuré avec les joueurs simulés, une partie chacun, au jour du combat gagné : la petite couvée le premier jour pour tous ; le nid du front vers le jour 3 pour qui joue plusieurs fois par jour, le jour 10 pour le joueur du soir, le jour 37 pour l'occasionnel ; la couvée mère entre le jour 13 et le jour 16, le jour 33 pour le joueur du soir, pas encore au jour 40 pour l'occasionnel.
- Trouvé en jouant la quête : **la même attaque pouvait partir deux ou trois fois**, à la même seconde, quand plusieurs demandes arrivaient ensemble au serveur (deux onglets, deux joueurs). Chaque planète avance maintenant pour une seule demande à la fois. Et l'écran des rapports ne se bloque plus quand deux combats tombent à la même seconde.

**D1590 · 23/12/2026 · Les gains montent, sans s'envoler.** Preda : « Je veux que le gain progresse, mais pas de façon trop exponentielle non plus : il faut juste que le joueur ait la sensation de progresser, sans que de trop gros écarts se fassent. » Corrige la fin de D1586.
- Jusqu'au niveau 10, un niveau rapporte tout ce qu'il promet ; au-delà, la moitié (`[niveaux]`, `donnees/production.toml`). Vaut pour l'Excavation, la Raffinerie, la Fonderie, la Façonneuse, l'Assembleuse et le Constructeur. Les ateliers de la Capitale ne changent pas.
- Ligue Worker, TX par jour (avant D1586 → après D1586 → maintenant) : mineur, trois passages, niveau 10 : 8 512, inchangé ; niveau 20 : 11 725 → 24 030 → 21 573 ; niveau 30 : 19 848 → 47 011 → 35 608. Au niveau 50 : 104 881 → 70 672. Commandes avec bras, niveau 30 : 63 159 → 53 644 ; niveau 50 : 158 636 → 96 706.
- Joueurs simulés, TX par jour au bout de 90 jours : régulier 39 400 → 30 700 ; acharné 37 700 → 30 500 ; du soir et occasionnel, inchangés. La somme des niveaux ne bouge pas : c'est l'argent dormant qui baisse.

**D1592 · 23/12/2026 · Le simulateur joue un type de joueur à la fois.** Preda : « Lors de tes tests, il faut bien différencier le joueur normal du joueur de la ligue Worker, ce n'est pas le même développement. Les joueurs ne vont pas augmenter tous leurs bâtiments, ils vont se focaliser ; il y a des bâtiments qui ne sont pas prioritaires. Un joueur Raider ne va pas développer sa base comme un joueur Worker. »
- Huit joueurs dans `crates/simulateur/profils.toml` : quatre Normaux sans ligue (acharné, régulier, du soir, occasionnel), un Trader, un Logistic, un Support, un Raider. Chacun a ses bâtiments prioritaires et ceux qu'il laisse. Le Worker a son propre banc (`simuler --worker`), car il vit de ses ateliers.
- Les résultats se lisent par type, jamais en moyenne. Le Normal se compare au Normal.
- Le joueur simulé fait la quête de la toxine, attend d'avoir de bonnes chances et se prépare pour la dose suivante (une tourelle neuve, un niveau de Périmètre).
- Corrigé au passage : il pouvait retirer son dernier robot quand le CPU manquait, et sa base n'avait plus de minerai. Il le garde toujours.

(D1591 : numéro libre.)
