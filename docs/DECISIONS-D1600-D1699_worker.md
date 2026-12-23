# Décisions D1600 à D1699 — le jeu du Worker (Code, depuis le 22/12/2026)

> Plage ouverte pour la conversation « gameplay Worker » (Preda, 22/12). Plan et critique : `PLAN-WORKER.md`.
> Demande de Preda (22/12) : « il faut regarder le jeu dans son ensemble, que tout soit possiblement créable, ce qui
> nécessite des recettes, des composants, un gameplay travaillé, de la logique ». Preda absent : tous les chiffres et les choix
> ci-dessous sont PROVISOIRES. Codé sur la branche locale `worker`, rien d'envoyé.

**D1600 · 22/12/2026 · Tout ce qui se possède peut se fabriquer.** Un Worker peut tout faire à partir de sa roche, de ce que ses flottes ramassent et de ses machines. Six tests gardent la règle à chaque modification des données : tout est fabricable ; aucune impasse, même sans rien acheter ; chaque matière sert ; travailler rapporte, sans argent gratuit ; chaque recette tient dans son atelier.
- **Restent hors fabrication, exprès** : ce qui est à l'État, les liquides, les denrées, les plans, les équipiers.

**D1601 · 22/12/2026 · Fonderie : la refonte, et des poids justes.** Les débris de la Façonneuse se comptent au poids (ils pesaient 1 kg par lingot perdu). La Fonderie refond la ferraille (40 kg → 1 lingot) et les débris (18 kg → 1 lingot). Une plaque pèse 32 kg, le poids des deux lingots qu'elle prend.
- **Anciennes sauvegardes** : les plaques en stock sont divisées par 8 (elles pesaient 4 kg), la matière reste la même.

**D1602 · 22/12/2026 · Assembleuse : des composants.** Cinq nouveaux : panneau composite (il emploie le calcaire et les déchets), plaque blindée, moteur électrique, capteur, calculateur. Avec le circuit, le faisceau et la fixation, ils entrent dans tout ce qui est complexe. Chaque recette a un rayon.

**D1603 · 22/12/2026 · Constructeur : le dernier étage.** Robots, androïdes, baies, Bâtiments-Véhicule, moteurs, tous les châssis, tourelles, bouclier, radar, kits de bâtiment, machines Gen. 2, moules, machines de la Cuisine. Chaque objet a sa durée et, pour les gros, le niveau qu'il demande. Le Chantier ne garde que ses recettes de dépannage.

**D1604 · 22/12/2026 · Les prix suivent la matière.** Ce qu'on fabrique vaut plus que ce qu'on y met, et moins que son prix en boutique. Sellr rachète ce qui sort des ateliers ; Agency, le Bazar et Defense Steel ne reprennent toujours rien (D1128, D1444).

**D1605 · 22/12/2026 · Fusionneur : cinq équipements au lieu de dix** pour une Gen. II.

**D1606 · 22/12/2026 · Kits de véhicule, jusqu'au niveau 30** (Preda : « avec le Fusionneur on va pouvoir avoir direct un kit soute level 30 par exemple »).
- **Neuf kits** : soute, cuve, navigation, générateur, moteur, propulseur, combat, structure, atelier. Le Constructeur les fait au niveau 1.
- **Le poser** met l'emplacement à son niveau, sans TX ni attente, véhicule à la base.
- **La fusion** : un kit de niveau n vaut n × (n + 1) ÷ 2 kits de niveau 1 (niveau 10 : 55 ; niveau 30 : 465). On choisit le niveau voulu, le Fusionneur prend les plus gros kits d'abord et rend la monnaie. Il brûle une Cellule d'énergie par tranche de 10 kits ajoutés. Il va jusqu'au niveau 10 + le sien.
- **Le niveau 30 pour tous** : les emplacements montaient au niveau 10 ; ils vont à 30. Au-delà de 10, le prix, l'attente et le gain de contenance montent plus doucement.

**D1607 · 22/12/2026 · Lancer en un geste, et une file.** Choisir, dire combien, lancer : l'atelier prend ses matières à l'Entrepôt et y rend celles de l'ancien plan. Trois commandes peuvent attendre (une de plus tous les 5 niveaux) et s'enchaînent en l'absence du colon. Le Bras chargeur, posé à l'Assembleuse ou au Constructeur, recharge et range tout seul.
- **Un seul écran** pour les deux : rayons, recherche, ce qui est prêt, et pour chaque matière manquante l'endroit d'où elle vient, à un clic.

**D1608 · 22/12/2026 · Ce que les flottes rapportent sert à la chaîne.** Épaves, conteneurs, trésors et camps donnent des composants, des machines de ligne, des moules, du charbon, et parfois un kit de véhicule de niveau 3 ou 8.

**D1609 · 22/12/2026 · L'alliage se façonne** (révise D353, « un métal par pièce »). La roche donne 70 % de minerai de la planète et 10 % de ferrite : tout ce qui est en plaques attendait le fer, et la Fonderie tournait à 12 %. Les pièces de structure (plaque, barre, poutre, disque, demi-disque, croisillon) se font maintenant en fer **ou** en lingot d'alliage, le métal du minerai de la planète. Vis, écrous et engrenages restent en fer.
- **Le choix** : ce minerai se vend plus cher que la ferrite. L'employer donne du volume, le vendre donne des TX.

**D1610 · 22/12/2026 · La Façonneuse a un carnet de plans.** Un montage réussi se sauvegarde une fois par pièce, puis se relance d'un clic, dans le métal voulu. Le casse-tête reste entier : il faut monter la pièce, avec ses machines, avant de pouvoir la commander. Une pièce sans plan montre les machines qui manquent et où les trouver.
- **Une ligne libre** peut fabriquer en même temps que la principale.

**D1611 · 22/12/2026 · Garder en stock.** Avec un Bras chargeur, un atelier peut tenir une réserve : « 60 vis », et il en refait quand elle descend à la moitié. Quatre consignes par atelier (une de plus tous les 2 niveaux). Elles passent après les commandes du colon.

**D1612 · 22/12/2026 · Le Bras chargeur se pose aussi à la Raffinerie, à la Fonderie et à la Façonneuse.** À la Raffinerie, il recharge la roche de l'Entrepôt et range les minerais.

**D1613 · 22/12/2026 · La commande en chaîne.** Pour un kit, il fallait passer commande dans quatre ateliers. La fiche d'un produit montre maintenant tout ce qui reste à préparer, atelier par atelier, et un seul bouton lance le tout.
- **Le compte** part de ce que la base a et de ce qui est déjà commandé : deux chaînes de suite ne font rien en double.
- **Ce que la base ne sait pas faire** (un minerai, un métal rare) est dit : les commandes partent et attendent.
- **Une pièce jamais montée** arrête la chaîne : elle est à monter d'abord.
- **La file** passe de 3 à 6 commandes, toujours une de plus tous les 5 niveaux. Deux commandes du même produit n'en font qu'une.
- **Sans Bras chargeur**, la chaîne avance quand le colon range les Sorties : le confort se paie, les deux voies existent.

**D1614 · 22/12/2026 · Une file ne se bloque plus.** Mesuré sur 20 jours simulés : une commande à court d'une matière arrêtait tout l'atelier derrière elle.
- **Elle laisse passer** la première commande qui peut avancer, et reprend sa place dès que ses matières arrivent. Ce qui était déjà fait d'une pièce est gardé.
- **Elle se recharge à l'Entrepôt** toute seule, avec ou sans Bras chargeur : une commande plus grosse que l'Entrée va au bout.
- **À la Façonneuse**, chaque ligne libre prend la commande suivante tant que le CPU suffit.
- **Le Bras chargeur** garde son utilité : il range les Sorties (sans lui, les pièces restent à la Façonneuse et l'Assembleuse attend) et tient les réserves.

**D1615 · 22/12/2026 · Fabriquer paie plus que vendre ses minerais.** Un produit se vendait entre 1,07 et 1,5 fois ses minerais : le Worker gagnait autant en vendant tout brut. C'est maintenant 1,4 à 2,1 fois, et le Constructeur paie mieux que l'Assembleuse.
- **Le lingot d'alliage** : 20 kg de minerai de la planète (32 kg avant). Il se vend 40 TX (52 avant).
- **Le panneau composite** : 10 kg de minerai de la planète, 4 kg de calcaire, 10 kg de déchets (16, 4 et 4 avant). Il emploie les déchets qui s'entassaient.
- **Mesure**, par jour, pour un Worker établi : tout vendre brut 3 700 TX ; fabriquer 5 900 TX avec trois passages par jour et des bras, 4 700 à 5 700 TX sans bras mais avec deux fois plus de gestes. Les deux voies existent.
- **Kit de soute niveau 30** : 14 jours en ne faisant que ça.

**D1616 · 22/12/2026 · Les commandes des compagnies aux Workers.** Rien ne disait quoi fabriquer : le joueur refaisait toujours les trois mêmes objets. Trois compagnies lui passent maintenant chacune une commande : une pièce pour demain, un objet de l'Assembleuse sous deux jours, un objet du Constructeur sous trois jours.
- **À sa portée** : elles ne demandent que ce que ses ateliers, ses machines et son carnet savent faire, et leur taille suit la roche que l'Excavation sort. Plus il monte de plans, plus elles sont variées.
- **Mieux payées que chez Sellr** : 50, 60 et 80 % de plus. La plus longue ajoute un lot : titane, lithium, cellules d'énergie, machines Gen. 2, kits de véhicule.
- **À l'écran** : une bande sur la Façonneuse, l'Assembleuse et le Constructeur. Un clic ouvre le produit avec le nombre qui manque, « Tout lancer » fait le reste, « Livrer » encaisse.
- **Sans regret** : une commande pas livrée disparaît à son terme, sans pénalité. Livrée, elle est remplacée le lendemain.
- **Clients** : Coop Minière, AstroCasse et Latter Electronics. Agency, le Bazar et Defense Steel ne reprennent toujours rien.
- **Mesure** : 32 à 34 commandes livrées en 20 jours, 2 à 11 % de TX en plus, et les lots.

**D1617 · 22/12/2026 · La vente laisse ce qui est attendu.** « Tout cocher » vendait aussi les pièces promises aux ateliers et aux compagnies. L'écran de vente montre maintenant « N réservés (commandes, stock gardé) » et ne coche que le reste. Les réserves d'un atelier à Bras chargeur (D1611) comptent : vendues, il les referait.
- **Le colon reste libre** : il peut cocher l'objet lui-même et vendre tout.

**D1618 · 22/12/2026 · Une pièce partie ailleurs se refait.** Livrer une compagnie pouvait prendre les pièces promises à un autre atelier : sa commande attendait alors pour toujours, sans que rien ne le dise. Mesuré : c'était le cas de 56 livraisons sur les essais de 20 jours.
- **Après une livraison**, ce qui manque est recommandé tout seul.
- **Dans les autres cas** (vente, chantier, commande arrêtée), l'atelier affiche « Il manque : 3 × Barre. Plus rien ne les prépare. » et un bouton **Les refaire**.
- **Mesure**, réglages finis : 68 à 83 commandes livrées en 42 jours avec trois passages par jour, 55 à 62 avec deux passages et sans bras.

**D1619 · 22/12/2026 · S'achète tout fait.** Un débutant sans plan de vis ne pouvait pas faire une machine Gen. 2, alors que le circuit qui contient ces vis se vend chez Latter Electronics. La chaîne le propose : un clic ouvre l'enseigne, la bonne quantité déjà au panier.

**D1620 · 22/12/2026 · À la Fonderie, chacun son tour** (complète D1614). Une commande à court de minerai repart en fin de file. Toutes les coulées prennent les mêmes minerais : une grosse commande en tête ne laissait jamais rien aux suivantes. Aux autres ateliers, elle garde sa place en tête, sinon les gros assemblages (wagon, chaudière) ne finissent pas (mesuré : 20 % de TX en moins).

**D1621 · 22/12/2026 · Le parcours d'un débutant, mesuré.** Le simulateur sait maintenant débuter : ateliers au niveau 1 ou 5, 1 500 TX, les machines de départ, aucun plan.
- **Onze pièces sur dix-sept la première semaine**, avec les machines de départ, le moule Disque et quelques achats ; toutes les pièces en 18 à 20 jours.
- **Gains** : 2 500 TX par jour la première semaine au niveau 1, 4 500 à 5 700 ensuite.
- **Limite** : la solution de chaque casse-tête lui est donnée ; un vrai joueur mettra plus longtemps.

**D1622 · 22/12/2026 · Un atelier à l'arrêt dit ce qu'il attend.** « Commande terminée » et « Machine à l'arrêt » s'affichaient alors que des commandes attendaient des vis. L'atelier écrit maintenant « Attend : Vis. », et l'en-tête « Ses commandes attendent des matières ».

**D1623 · 22/12/2026 · Les lignes disent vrai, et partent tout de suite.** Trouvé en jouant avec une Façonneuse de niveau 10 et une Raffinerie à cinq lignes.
- **Une ligne libre travaille dès l'ordre.** Elle attendait que quelque chose d'autre change à la base (une commande finie, un stock vide). Vaut pour toutes les files d'atelier.
- **La Façonneuse montre toutes ses lignes au travail**, chacune avec son avancement et son bouton Arrêter. Seule la première s'affichait ; la deuxième commande semblait perdue.
- **Raffinerie** : le résumé donnait à chaque ligne le débit de toute la machine (4 515 kg/h affichés pour 903 réels).
- **L'alerte « stockage plein » (D917)** ne regarde plus que ce qui bloque : la Sortie. Une Entrée pleine de lingots est une bonne nouvelle. Un Bras chargeur vide la Sortie lui-même : pas d'alerte non plus. PROVISOIRE.
- **« Plus rien ne les prépare » (D1618)** ne s'affiche plus quand une réserve va refaire ces pièces.

**D1624 · 22/12/2026 · Trois étages de plus sous l'Excavation** (prolonge D988 ; les étages de Preda, 50 m³/h à −50 m et 100 à −100 m, ne changent pas). Au-delà du niveau 5, chaque niveau ajoutait des robots qui n'avaient plus rien à creuser : mêmes gains aux niveaux 5, 10 et 20.
- **−200, −350 et −500 m** : 200, 350 et 500 m³/h de roche brute, la même règle que Preda (1 m³/h par mètre). Les plafonds s'ajoutent d'une ligne à l'autre.
- **Recherches** : 20 000, 60 000 et 150 000 TX, 6, 9 et 12 robots, 2, 3 et 4 jours, et des composants que les ateliers fabriquent (pompes, faisceaux, turbines, régulateurs, refroidisseurs). Ils se prennent au Labo, puis à l'Entrepôt. L'écran montre ce qui manque, avec un lien vers l'atelier ou l'enseigne.
- **Répartir les lignes** : un clic place chaque ligne là où il reste le plus à prendre.
- **« Gisements à −50 m »** ne se propose plus à une base sans gisement (D1107) : c'était 4 000 TX perdus.
- PROVISOIRE : tous les chiffres.

**D1625 · 22/12/2026 · Mettre de côté les matériaux d'une amélioration.** Les ateliers mangeaient les lingots et les plaques attendus par la prochaine amélioration. Un débutant avait 185 000 TX en poche et ne pouvait plus rien monter.
- **Un clic** sur la fiche du bâtiment : la base garde ces matériaux dès qu'ils arrivent, avant tout atelier, et lance ce qui manque. Le bouton du bâtiment dit « De côté : 2 sur 3 », le Canal Radio prévient quand tout est réuni. Renoncer rend tout.
- **Le Bras chargeur range plus tôt** : dès qu'une pièce de la Sortie est attendue ailleurs. Avant, une plaque finie restait bloquée derrière 300 barres.
- **Une chaîne trop lourde prévient** : « Ces pièces pèseront 62 t : il reste 9 t de place à l'Entrepôt. »
- **Un état qui baisse mène à sa vraie cause** : le Commandement si les processeurs manquent, l'Entrepôt s'il déborde, sinon le Chantier.

**D1626 · 22/12/2026 · Un niveau de Façonneuse se sent** (chiffre de D356, dont Preda a gardé le principe). Monter du niveau 10 au 11 donnait 0,6 % de vitesse, pour 1 777 TX et 32 heures d'attente. Chaque niveau rend maintenant ses lignes 5 % plus rapides. Les lignes d'État (Capitale, Métropoles) gardent l'ancienne règle. PROVISOIRE.

**Mesures après D1624 à D1626** (42 jours simulés, TX par jour) :

| Façon de jouer | Niveau 5 | Niveau 10 | Niveau 20 | Niveau 30 |
|---|---|---|---|---|
| Mineur, 3 passages | 5 400 | 9 600 | 26 800 | 51 300 |
| Vendeur, 3 passages, bras | 7 900 | 11 900 | 29 800 | 54 600 |
| Commandes, 3 passages, bras | 7 800 | 14 700 | 43 600 | 79 400 |
| *Commandes avant D1624* | *6 200* | *6 900* | *7 200* | *non mesuré* |

- **Un débutant** qui paie ses baies, ses chaudières et ses améliorations passe de 900 à 10 300 TX par jour en six semaines (Excavation du niveau 1 à 9). Son combustible n'est pas compté.
- **Le vrai frein ensuite, ce sont les processeurs** : une base au niveau 30 demande un Commandement vers le niveau 70, plein de baies Gen. 2.
- **Les joueurs ordinaires** ne bougent pas (5 graines de 60 jours, mêmes niveaux de base à 4 % près).

**D1627 · 22/12/2026 · Les grands moments du Worker.** Monter son premier Buggy ou réussir une grosse fusion ne faisait qu'une ligne de texte.

- **Première sortie** : la première fois que la base monte un des 94 objets du Constructeur, tout l'écran le montre. Les pièces qui le composent s'allument une à une, puis l'objet sort de l'ombre. Un clic, [Entrée] ou [Échap] referme à tout moment.
- **Fusion** : même chose la première fois qu'un kit atteint le niveau 10, 20 puis 30 (`palier_fete`, PROVISOIRE).
- **Après une absence**, un seul écran : le plus marquant, et le nom des autres. Il ne coupe ni un combat rejoué, ni une fenêtre ouverte, ni quelqu'un qui écrit, et attend la fin de la prise en main.
- **Collection** : la page du Constructeur compte « 1 / 94 » et coche ce qui a déjà été monté. Elle ne donne aucun bonus.
- Une base d'avant ce lot commence à 0 : le jeu ne sait pas ce qu'elle avait déjà monté.
- Images du jeu et CSS seulement, sans rien télécharger ; sans mouvement si le joueur l'a demandé.
- Rythme mesuré pour un joueur qui ne vise que la soute : niveau 10 entre le jour 2 et le jour 7, niveau 20 entre le jour 4 et le jour 14, niveau 30 entre le jour 7 et le jour 26.
- **Joueurs ordinaires** remesurés sur tout le travail du jour (D1600 à D1627, 3 parties de 30 jours) : niveau de base moyen + 2 %. Ceux qui passent rarement progressent à chaque partie (« Du soir » 46 → 54, « Occasionnel » 18 → 23) ; pour les autres, l'écart reste dans le hasard d'une partie à l'autre.
- Constat gardé : même chez le joueur qui gagne le plus, le Constructeur ne travaille que 10 à 14 % du temps. Son mini-jeu (Q-K339) doit lui donner une raison de tourner.

**D1628 · 22/12/2026 · Le plan de montage du Constructeur** (Preda choisit l'idée 1 ; répond à Q-K339 et Q-ING73). Le joueur donne chaque étape d'un objet à un bras et gagne du temps. Les 94 objets ont le leur, en 16 familles de 6 à 15 étapes.

- **Règles** : une étape attend celles dont elle dépend ; deux bras ne travaillent jamais au même endroit ; changer d'outil prend 35 % d'une étape moyenne ; une étape dure plus longtemps quand elle pose plus de composants.
- **Bras** : deux au départ, un troisième au niveau 10 du Constructeur.
- **Un plan se sauvegarde une fois** et sert à chaque exemplaire, même pour la commande en cours. Un objet jamais planifié ouvre le plan d'un objet de sa famille.
- **Sans jouer**, le montage d'usine reste possible, à la durée de la recette. Un plan n'est jamais plus lent que l'usine.
- **Trois étoiles** à 25, 70 et 97 % du temps que gagne le meilleur plan connu. La page du Constructeur compte les étoiles de la collection. Elles ne donnent aucun bonus.
- **L'écran** : étapes à gauche, hall en 3D au milieu, temps à droite, bras en bas. Cliquer place au plus tôt, glisser choisit la place, clic droit retire, [S] sauvegarde, [Espace] montre le montage, [Échap] ferme. Un plan complet et plus rapide se sauvegarde tout seul à la fermeture.
- **Petites machines** (D1220) : qualité haute, moyenne ou basse choisie seule, photo de l'objet sans 3D. Le hall pèse 33 Ko et ne se charge qu'à l'ouverture. Même moteur de rendu que la maquette, mesuré là à 3,6 ms par image (1366 × 768, Maraudeur et trois bras) ; rien ne se redessine à l'arrêt. À mesurer encore sur une vraie petite machine.
- **Durées du Constructeur allongées**, de deux à presque quatre fois (trois fois pour les kits de véhicule) : il ne travaillait que 10 à 14 % du temps, gagner du temps n'y servait à rien.
- PROVISOIRE : tous les chiffres.

Temps gagné sur l'usine par le meilleur plan connu : 21 à 39 % avec deux bras, 23 à 53 % avec trois. Placer au plus évident gagne 11 à 30 % avec deux bras.

Joueur « Commandes », 42 jours simulés, moyenne de 5 parties, avec puis sans plan :

| Niveau, passages par jour | TX par jour | Temps de travail du Constructeur |
|---|---|---|
| 5, trois et bras | 8 500 / 8 100 | 5 % / 6 % |
| 10, trois et bras | 14 000 / 13 400 | 6 % / 10 % |
| 20, trois et bras | 42 300 / 41 300 | 15 % / 23 % |
| 30, trois et bras | 83 600 / 81 300 | 23 % / 36 % |
| 20, deux | 24 800 / 25 500 | 10 % / 19 % |

- **Lecture** : le plan libère surtout le Constructeur. Le gain en TX (2 à 5 % avec trois passages) est plus petit que l'écart d'une partie à l'autre : qui ne joue pas au plan n'est pas puni.
- **Mineurs et vendeurs** : gains inchangés. **Joueurs ordinaires** (3 parties de 30 jours) : pas de recul par rapport à la mesure de D1627.
- Le simulateur sait maintenant rejouer d'autres parties de Worker : `SIM_GRAINE=2`, `SIM_SEUL=Commandes`, `SIM_SANS_PLAN=1`.

**D1629 · 22/12/2026 · La page de montage de la Façonneuse ne reste plus en arrière après un envoi.** Même piège que D1498 : Cloudflare fait garder les fichiers quatre heures aux navigateurs. Le nouveau jeu aurait ouvert l'ancienne page de montage, sans l'alliage ni le carnet de plans. À la construction, `client/outils/dater-faconneuse.mjs` ajoute l'empreinte de chaque fichier à son adresse.

**D1630 · 22/12/2026 · Les générations III à V** (Preda : « il y aura des Gen.3 à Gen.5 de processeurs […] tu peut les integrer ainsi que les pompes, chaudiere, turbine et robx »). Baies de calcul, ROBX, pompes, chaudières et turbines vont maintenant de la Gen I à la Gen V. Revient en partie sur D904 (« Gen. 2 partout »), pour ces cinq objets seulement.

| Génération | Baie de calcul | ROBX (minerai par heure) | Ligne de la Centrale | Constructeur |
|---|---|---|---|---|
| III | 9 processeurs | 65 kg | niveau 18 | niveau 10 |
| IV | 12 | 100 kg | niveau 28 | niveau 20 |
| V | 18 | 160 kg | niveau 38 | niveau 30 |

- **Les fabriquer** : au Constructeur (Worker), avec deux exemplaires de la génération d'avant, des composants et des minerais rares : titane, lithium et terres rares, puis uranium, or et platine, puis diamants.
- **Les minerais rares** : les flottes en ramènent des cristaux, des météorites, des trésors et des camps de bandits. Coop Minière en vend, cher : deux voies, comme partout. PROVISOIRE (Q-K340).
- **Un ROBX prend un seul processeur**, quelle que soit sa génération (la Gen II en prenait deux). Un meilleur robot soulage donc le Commandement.
- **Remplacer d'un geste** : poser une génération meilleure quand tout est plein prend la place de la plus ancienne, qui retourne à l'Entrepôt. Un robot loué reste où il est.
- **Au Fusionneur** : cinq Gen I font une Gen II, comme avant ; ensuite, trois suffisent pour monter d'une génération.
- **Rythme mesuré** (joueur automatique, trois passages par jour, toutes ses baies changées) : au niveau 20, Gen III au jour 9 ; au niveau 30, Gen III au jour 7, Gen IV au 17, Gen V au 40 ; au niveau 40, Gen V au jour 35 ; au niveau 50, au jour 22. Toute la base au niveau 50 demande plus de processeurs que la Gen II n'en donne, même au Commandement le plus haut : la Gen III y devient nécessaire.
- PROVISOIRE : tous les chiffres.

**D1631 · 22/12/2026 · Un bâtiment monte jusqu'au niveau 100** (Preda : « le niveau max d'un bat es 100 » ; 50 avant).

- **Prix** : + 18 % par niveau jusqu'au 30, comme avant, puis + 5 %. À + 18 % jusqu'au bout, le Commandement aurait coûté 5 milliards de TX au niveau 100 ; il en coûte 1,5 million.
- **Attente** : la règle de Preda (D854) continue, 3 h 09 de plus par niveau.
- **Deux étages de plus sous l'Excavation**, −700 et −1000 m, par recherche au Labo : 1 m³/h par mètre, comme les autres. Sans eux, l'Excavation ne gagnait plus rien après le niveau 58. Ils demandent des pompes et des turbines de Gen II, puis de Gen III.
- PROVISOIRE : prix et étages.

**D1632 · 22/12/2026 · Le programme des bras de l'Assembleuse** (Preda : « la Façonneuse et l'assembleuse on un gameplay original chacun non ? […] l'un travaille la forme, l'autre les assemble »). Le jeu des bras existait dans la maquette de l'atelier (D395, D396) ; il s'ouvre maintenant depuis la page de l'Assembleuse, avec [M].

- **Le jeu** : sur un plateau de 12 × 8 cases, le joueur pose bras, rails, tapis et outils, puis donne à chaque bras un ordre par pas. La pièce de base passe d'outil en outil ; les autres s'y soudent ou s'y vissent.
- **72 produits** ont le leur, tirés de leur recette. Le composite, fait d'une seule matière, ne se programme pas.
- **Bras** : deux au départ, un de plus aux niveaux 10, 20, 30 et 40 de l'Assembleuse.
- **Ce qu'on gagne** : du temps, jusqu'à quatre fois moins que l'usine. Trois étoiles, à 70, 45 et 30 % du temps d'usine. Sans jouer, rien ne change : c'est le montage d'usine, à un bras.
- **Deux voies** : un montage à deux bras tout prêt se pose d'un clic et va environ deux fois plus vite ; faire mieux demande de le monter soi-même.
- **Ajout à la maquette** : un bras peut commencer un à quatre tours après les autres. Sans cela, deux bras qui se passent une pièce gâchaient toujours le premier objet.
- **Fermer sans perdre** : un programme complet et plus rapide que celui en place se sauvegarde tout seul à la fermeture ; un programme inachevé reste en brouillon dans le navigateur.
- **Au téléphone** : on regarde la ligne tourner et on choisit entre l'usine, les deux bras et son programme fait sur PC. Programmer reste sur PC.
- **Le serveur rejoue** le programme avant de l'accepter : six objets conformes d'affilée. `outils/essai-programmes.mjs` vérifie que la page et le serveur comptent pareil.
- PROVISOIRE : tous les chiffres.

**D1633 · 22/12/2026 · Une commande en chaîne entre entière dans la file.** Une baie de Gen III demande plus de pièces différentes que la file de la Façonneuse n'a de places au niveau 10 : « Tout lancer » était refusé, sans issue simple. Une place libre suffit maintenant pour toute la chaîne ; une file pleine la refuse toujours.

- **Plus de manques fantômes** : pendant qu'un objet se fabriquait, le compte arrondissait au lot entier et annonçait des pièces manquantes qui étaient déjà dans la machine. « Compléter » en refaisait alors des dizaines pour rien. Seuls comptent maintenant les lots dont les matières ne sont pas encore chargées.
- **Une coulée entamée sert jusqu'au bout** : deux lignes de la Façonneuse qui se partageaient la dernière coulée en réclamaient ensuite une entière chacune, et la chaîne s'arrêtait pour une demi-pièce. La fin d'une commande se contente maintenant du reste.

**D1634 · 22/12/2026 · Les étoiles d'un programme donnent des objets en plus** : 4, 8 ou 12 % à une, deux ou trois étoiles, avec les mêmes pièces. Mesuré : l'Assembleuse ne travaille que 12 à 20 % du temps, et un programme qui la rendait seulement plus rapide ne rapportait rien. Ce qui manque à une base, c'est la matière. La planche montre ce gain et le nombre de pas de l'étoile suivante. Avec le seul montage à deux bras tout prêt, la base gagne environ 4 % au niveau 10 et 1 à 2 % ensuite (vendeur automatique, 14 jours) ; monter soi-même un programme à trois étoiles rapporte davantage, et n'a pas été simulé. PROVISOIRE : les chiffres.

**D1635 · 22/12/2026 · Deux voies par bâtiment, et des ateliers pour la ligue Worker (Preda).** Fonderie, Façonneuse, Assembleuse, Constructeur et Fusionneur sont pour ceux qui aiment ce jeu-là : la ligue Worker. L'Excavation et la Raffinerie servent à toutes les ligues : elles restent légères, un Raider ne veut pas y passer du temps. Partout, **une voie facile tourne seule**, et **une option permet de s'y mettre** pour gratter de meilleures performances et des récompenses.
- **Excavation** (idée de Preda, à maquetter) : à la façon de Dome Keeper, on descend forer à côté des ROBX ; sinon les ROBX font le travail seuls. On aménage le sous-sol, et les étages plus profonds donnent envie de lancer la recherche.
- **Fonderie** (idée de Preda, à maquetter) : on brûle ferraille et minerais et on leur donne une forme (lingot, disque…) pour la Façonneuse ; on peut intervenir : calibrer et trier les morceaux de roche, à la façon de Hydroneer.
- **Commandes spéciales des compagnies** : d'accord, réservées à la ligue Worker.
- Avis de Claude, à confirmer par Preda : trier et calibrer à la Raffinerie, fondre et couler à la Fonderie ; pas de vagues d'ennemis à l'Excavation (pas de combat en direct), le danger vient du sol ; un filon ouvert sert plusieurs jours aux ROBX.

**D1636 · 22/12/2026 · Les commandes spéciales des compagnies** (Preda : « ok mais dédier a la league worker »). Un atelier dont tous les montages sont sauvegardés n'a plus rien à résoudre ; chaque semaine, une compagnie apporte un nouveau casse-tête.

- **Qui et quand** : ligue Worker seulement. Une commande par atelier installé (Façonneuse, Assembleuse, Constructeur), renouvelée tous les 7 jours, la même pour tous les Workers de la planète. 22 commandes tournent (8, 8 et 6).
- **Trois personnages** : Magda Ferrol, magasin de la Coop Minière ; Basile Krantz, patron de casse chez AstroCasse ; Iris Vandal, innovation chez Latter Electronics.
- **Les contraintes** : machine en panne, métal imposé, aucune perte ou perte limitée, un seul bras, bras prêtés, ou une cuve posée au milieu du plateau de l'Assembleuse. On cherche ensuite le moins de cases, le moins de pas ou le montage le plus rapide.
- **Un prototype, pas une livraison** : la compagnie prête le matériel. Rien n'est pris au joueur, son montage sauvegardé ne bouge pas, son travail en cours reste en brouillon.
- **Paie** : une, deux ou trois étoiles, chacune payée une seule fois : 3, 5 et 8 TX par kilo de roche que l'Excavation sort en une heure. On peut faire mieux jusqu'au terme. Pas rendue, la commande disparaît sans pénalité.
- **La voie facile** ne perd rien : ses trois commandes du jour (D1616) continuent. Les spéciales sont le supplément de ceux qui aiment chercher.
- **Il faut chercher** : un montage du carnet donne deux étoiles au plus à la Façonneuse, le montage tout prêt est refusé à l'Assembleuse, et cliquer les étapes dans l'ordre donne une étoile au Constructeur. Des essais le vérifient, et prouvent que chaque commande a ses trois étoiles.
- **Mesuré** (joueur automatique, 28 jours, trois étoiles partout : c'est le plafond) : + 28 % sur les ventes au niveau 5, + 30 % au 10, + 15 % au 20, + 12 % du 30 au 80.
- **Au téléphone** : le Constructeur se joue ; Façonneuse et Assembleuse se montent sur ordinateur.
- PROVISOIRE : tous les chiffres et les noms des personnages.

**D1637 · 22/12/2026 · Le « meilleur montage connu » du Constructeur était parfois faux.** Les étoiles se comptent par rapport à lui. Pour une tourelle à deux bras, le jeu croyait 78 % du temps d'usine alors que 73 % se fait : les trois étoiles tombaient trop facilement. La recherche part maintenant de deux fois plus de plans, dont la moitié tirés au hasard ; un essai vérifie que 3 000 plans au hasard ne la battent sur aucune famille d'objets. Un plan déjà sauvegardé garde son temps ; il peut perdre une étoile. Le hall en 3D reçoit un quatrième poste (second pont roulant), et la photo de l'objet prend sa place si la 3D s'arrête.
