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

**D1638 · 22/12/2026 · Excavation : une boucle exactement comme Dome Keeper (Preda), en maquette.** « les graphismes c'est pas digne d'un jeu triple A, et je voudrais un gameplay exactement comme Dome Keeper ». Remplace l'avis de D1635 (« pas de vagues d'ennemis à l'Excavation »). Dans l'Excavation, et seulement là, le joueur commande lui-même la défense : il creuse, remonte ses blocs au dôme, l'améliore et tire au laser sur les vagues de l'Essaim. Ailleurs, la règle « jamais de combat commandé » ne change pas.
- **La voie facile** ne perd rien : les ROBX creusent seuls, au même rendement.
- **Ce que rapporte une descente** : des filons que les ROBX exploitent ensuite. Mesuré par des joueurs automatiques sur 7 jours, une descente d'environ 4 minutes par jour : + 10 % (débutant) à + 17 % (habile).
- **Plafonds de −50 et −100 m, prix et durées de recherche** : inchangés.
- PROVISOIRE : tous les autres chiffres. Maquette jouable : `maquettes/atelier-idees/excavation/index.html`. Rien n'est codé dans le jeu.

**D1639 · 23/12/2026 · Excavation : plus de vagues, la vraie colonie en surface, une plateforme qui s'enfonce (Preda), en maquette.** « il faut pas qu'il y es de vague », « on doit voir le vraie model de colonnie qui doit etre gigantesque en surface », « inspire toi aussi de drill core ». Remplace les vagues, le dôme et le laser de D1638. La règle « jamais de combat commandé » vaut donc de nouveau partout.
- **Trois façons de jouer** : ne rien faire (les ROBX creusent seuls, au même rendement), marquer des cases que l'équipe de ROBX creuse, ou descendre soi-même.
- **La plateforme** (idée de Drill Core) : au fond du puits, elle recharge la batterie, reçoit les blocs, et s'enfonce de dix mètres contre du carbure. À −90 m elle bute sur la dalle : il faut la recherche −100 m.
- **En surface** : redescendre ou quitter, sans écran de bilan. La colonie est celle du replay de combat.
- **Mesuré** par des joueurs automatiques sur 7 jours : + 7 % (marques seules), + 17 % (débutant, 5 min par jour), + 19 % (habile, 10 min par jour).
- **Plafonds de −50 et −100 m, prix et durées de recherche** : inchangés.
- PROVISOIRE : tous les autres chiffres. Maquette jouable : `maquettes/atelier-idees/excavation/index.html`. Rien n'est codé dans le jeu.

**D1640 · 23/12/2026 · Excavation : un étage aux ROBX, un mécha dessous, la recherche à appliquer soi-même (Preda), en maquette.** « on va dédier un étage à la mise en scène des ROBX », « le joueur prend le contrôle à distance d'un mécha qui s'éveille sous la plateforme », « en descendant lui-même et réalisant les travaux il diminue drastiquement le coût d'application de la recherche au chantier ». Remplace la descente de D1639 (marques, batterie, plateforme qui s'enfonce). Restent : pas de vagues, la vraie colonie en surface, jamais de combat commandé.
- **L'étage des ROBX** est sûr et aménagé : ils minent la paroi du fond et chargent la plateforme. Rien ne s'y règle.
- **La recherche** : la payer au Labo ouvre le chantier du palier suivant. Une équipe de ROBX l'applique, prise à l'étage (production en moins) ou louée (TX). Le joueur peut faire les travaux lui-même : percer, décaisser les deux côtés, poser étais, sol et lumières. Loyer et durée baissent d'autant ; tout faire soi-même les ramène à zéro.
- **Validé par Preda le 23/12** (« Oui, comme ça ») : une équipe de ROBX peut finir un chantier seule, sans que le joueur descende. Descendre reste un choix, qui réduit le coût.
- **Le mécha** : une barre d'état, une barre de dégâts, une soute. À 0 % il est inutilisable le temps des réparations. Aucune amélioration en descente. Il se configure à la base comme un châssis de véhicule : quatre équipements obligatoires, des emplacements libres.
- **Dans la roche** : créatures de l'Essaim endormies dans leurs cavernes, blocs qui tombent, gaz qui s'estompe, lave qui durcit.
- **Mesuré** par un joueur automatique : −100 m ouvert en 9 minutes environ, −200 m en 15 à 18 minutes.
- **Plafonds, prix, durées et composants de recherche** : inchangés.
- PROVISOIRE : loyers (1 200 et 2 400 TX), châssis, équipements et tous les autres chiffres. Maquette jouable : `maquettes/atelier-idees/excavation/index.html`. Rien n'est codé dans le jeu.

**D1641 · 23/12/2026 · Excavation : dans l'interface du jeu, sans temps mort, avec lumière, remorque, galeries, défense et tir (Preda), en maquette.** « il faut que l'excavation s'intègre à l'interface du jeu comme l'assembleuse », « on est dans un univers futuristique, il ne faut pas de temps mort pour les robx », « jouer sur l'éclairage […] pour qu'il ne voit pas les blocs au-delà de son cercle de lumière », « il faut remonter le minerai », « des entrées de galerie qui font sortir parfois des monstres qui s'en prennent à l'entrée de l'étage des robx, si ils rentrent ils infligent un malus de travail », « il faut un système de défense sur l'étage des robx », « pouvoir tirer si on dispose de munitions avec le mécha ». Complète D1640.
- **Interface** : la page du bâtiment, avec ses onglets et son visiophone. Deux onglets nouveaux, Mécha et Défense. Piloter ouvre le plein écran, comme la planche de l'Assembleuse.
- **ROBX** : découpe au plasma, convoyeur, bennes qui se relaient. Un ROBX ne s'arrête jamais (100 % du temps au travail, mesuré).
- **Lumière** : hors du cercle de phares, tout est noir. Le module Navigation agrandit le cercle ; une lumière posée reste allumée.
- **Minerai** : il tombe au sol, le mécha le remorque jusqu'à la plateforme, il va à l'Entrepôt.
- **Galeries** : percer certaines cavernes ouvre une galerie de l'Essaim. Des créatures en sortent parfois et montent vers le sas de l'étage. Toujours pas de vagues. Un sceau ferme la galerie pour de bon. Une équipe de ROBX seule n'en ouvre jamais.
- **Défense de l'étage** : tourelles du sas (munitions), sas blindé, drones de garde. Une créature entrée retire 12 % du travail des ROBX, 60 % au plus, jusqu'à ce qu'elle soit chassée.
- **Tir** : à la main, à la souris ou au bouton, avec les munitions de l'Entrepôt. Remplace « le mécha tire seul » de D1640, dans la mine seulement : les combats de la base restent des replays.
- **Mesuré** par un joueur automatique : −100 m en 9 minutes environ, −200 m en 18 à 19 minutes ; une galerie laissée ouverte coûte 2 à 8 % du travail des ROBX à −200 m avec une défense de niveau 1 (1 à 3 heures de présence par jour), presque rien avec une défense de niveau 4.
- **Validé par Preda le 23/12** (« Non, seulement présent ») : une galerie laissée ouverte n'attaque que quand le joueur est présent, jamais en son absence. Une créature déjà entrée à son départ reste jusqu'à ce que les drones la chassent (choix provisoire).
- PROVISOIRE : tous ces chiffres. Plafonds, prix et durées de recherche inchangés. Rien n'est codé dans le jeu.

**D1642 · 23/12/2026 · Excavation : reprise de l'image de la maquette** (à la demande de Preda, « poursuit l'amélioration graphique »)
- **Étage des ROBX** : lampes en faisceaux, mur du fond dans l'ombre, sol en métal qui reflète les lumières, aucun pilier devant un ROBX. Sur téléphone, la vue passe d'une aile à l'autre.
- **Mine** : roche, veines et cassures refaites, lampe du mécha plus forte, lave en une seule coulée, fumée et gaz arrêtés au bord de la lumière.
- **Vue d'ensemble et Chantier** : coupe géologique (couches, plis, failles, fondations de la colonie), plan des travaux dessiné dessus. Les bâtiments tranchés montrent leurs étages éclairés.
- **Règles du jeu** : aucune ne change.
- PROVISOIRE : tout l'aspect, à valider par Preda. Rien n'est codé dans le jeu.

**D1643 · 23/12/2026 · Excavation : pages sans image animée, caisse centrale, sas, bêtes du sous-sol, image refaite (Preda), en maquette.** « pas besoin d'animation ou visuel en direct dans le chantier ni dans l'excavation, je ne veux voir l'animation que quand je rentre prendre le contrôle du robot », « je préfère que le monte-charge est une grosse caisse centrale et monte à la colonie, une autre prend sa place quelques secondes après », « ce ne sont pas des portes mais un sas qui protège l'entrée », « ce ne sont pas des zergs qui attaquent dans le sous-sol », « il faut faire une autocritique et améliorer ça ».
- **Pages Excavation et Chantier** : chiffres et boutons, aucune image animée. Remplace la vue en direct et la vue d'ensemble de D1641 et D1642. La 3D n'existe qu'aux commandes du mécha, en plein écran.
- **Monte-charge** : une seule grosse caisse au centre de l'étage. Pleine, elle monte à la colonie ; la suivante est en place 5 secondes après. Les ROBX ne s'arrêtent pas (0 % du temps, mesuré). Remplace les bennes de D1641.
- **Sas** : l'étage est fermé par un sas verrouillé, qui ne s'ouvre que pour laisser passer le mécha.
- **Bêtes du sous-sol** : plus rien de l'Essaim sous terre. Trois espèces, noms PROVISOIRES : Fouisseur, Soufflard, Broyeur. Mêmes nombres et mêmes forces qu'avant. Remplace « créatures de l'Essaim » (D1640) et « galerie de l'Essaim » (D1641).
- **Image** : roches en photos libres (Poly Haven, CC0, accord de Preda pour la maquette seulement), mécha, caisse et sas tirés des modèles Synty de Preda, colonie actuelle du replay.
- **Règles et équilibre** : inchangés, remesurés (−100 m en 9 minutes environ, −200 m en 17 à 18 minutes).
- PROVISOIRE : tout l'aspect et les noms des bêtes, à valider par Preda. Rien n'est codé dans le jeu.

**D1644 · 23/12/2026 · Excavation : style Synty et grand mécha (Preda), en maquette.** « tu peux mettre en ligne mais il va falloir améliorer, je veux qu'on se dirige vers un style plus proche de celui de Synty, le mécha devrait être beaucoup plus gros qu'un ROBX ».
- **Tailles** : mécha 6 m, ROBX 2 m (ils se valaient presque). Galeries, caméra et créatures réglées en conséquence. L'étage a deux niveaux, le sol et une passerelle ; les ROBX du haut y montent par un petit élévateur.
- **Style** : facettes et couleurs unies partout, sans photo ni grain (roche, minerais, lave, bêtes, colonie, coupe du terrain). Matériel de l'étage tiré des modèles Synty de Preda. Remplace les roches en photos de D1643.
- **En ligne** : page privée claude.ai, visible de Preda seulement. Rien sur le site de test.
- **Règles et équilibre** : inchangés, remesurés (−100 m en 8 minutes environ, −200 m en 14 à 15 minutes, joueur automatique).
- **À trancher avant le jeu** : le dépôt du jeu est public, les modèles Synty ne doivent pas y entrer. Piste : les servir depuis le volume du VPS, comme les cartes.
- PROVISOIRE : tout l'aspect, à valider par Preda. Rien n'est codé dans le jeu.

**D1645 · 23/12/2026 · Excavation : plan d'entrée dans le jeu (Preda : « Oui, prépare »).** Écrit dans `PLAN-EXCAVATION.md`, sans code ni envoi.
- **Voie facile inchangée** : le mécha raccourcit seulement la recherche en cours ; lancement « sans équipe » en plus.
- **Écarts relevés entre la maquette et le jeu** : ROBX (D1557, D1586), 4 kg par m³, équipe prise à l'Entrepôt (D994), −700 et −1000 m (D1631), étage envahi à remplacer par les dégâts du bâtiment.
- **Modèles Synty** : jamais dans le dépôt public ; servis depuis le dossier des cartes du serveur ; question à poser à Synty avant la production.
- **Question à Preda** : à quoi sert le mécha une fois les six étages ouverts (filons proposés).
- PROVISOIRE : tous les choix du plan, partie 4.

**D1646 · 23/12/2026 · Excavation : contenu fixe par étage, reste donné à la fin, aucune triche (Preda), en maquette.** « je ne veux pas que tout faire permette d'ouvrir l'étage tout de suite », « les cases qui restaient à excaver lui sont données en ressource lors de l'accomplissement du chantier, comme s'il avait tout creusé avec le mécha », « il faut qu'aucune triche soit possible », « le mécha doit de base se défendre avec la foreuse, la tourelle à munitions doit être un équipement supplémentaire déblocable ».
- **Un étage = un nombre fixe de cubes** : 880 à −100 m, 1 860 à −200 m, le même pour tous. La plupart sont de la roche brute, les autres du minerai, plus quelques caisses.
- **Le mécha donne de l'avance, jamais plus** : ce qu'il remonte arrive tout de suite, le reste à la fin du chantier. Le total est le même avec ou sans lui.
- **Creuser n'ouvre pas l'étage** : durée et loyer fixes. Remplace « il diminue drastiquement le coût » et l'ouverture immédiate (D1640).
- **Aucune triche** : chaque cube est payé une fois puis rayé ; une remontée impossible est refusée en bloc. Quatorze tentatives refusées, neuf façons de jouer, même total au kilo près.
- **Arme** : foreuse au départ ; tourelle à munitions dans la caisse de −100 m, trouvée ou donnée à la fin.
- **Refusés** : le lancement « sans équipe » et les filons (D1645). Preda cherche l'idée pour après le sixième étage.
- **Chiffres du jeu repris** : un ROBX par ligne, 4 kg par m³, étages ouverts qui travaillent ensemble, équipe prise à l'Entrepôt ou louée, recherches jusqu'à −1000 m.
- **Mesuré** (joueur automatique) : tout creuser prend 21 minutes à −100 m et 52 à −200 m ; le minerai seul, 5 et 14 minutes.
- PROVISOIRE : nombre de cubes, poids de la roche, place de la tourelle. À confirmer par Preda : creuser ne raccourcit pas du tout le chantier. Rien n'est codé dans le jeu.

**D1647 · 23/12/2026 · Excavation : benne de mine, tourelles fixées, maquette allégée, sons refaits (Preda), en maquette.** « les effets sonores sont nuls », « que ce soit très fluide et léger pour les petites configs », « le but n'est pas qu'il enchaîne les étages tout de suite, ça doit être fait [avec] parcimonie sur plusieurs jours quand on arrive à débloquer la recherche et à la réaliser au chantier », « je trouve le conteneur inadapté. la roche est bien. les tourelles sont mal placées, on dirait qu'elles sont dans le vide », « le réalisme est important », « pas besoin d'afficher les étages injouables ».
- **Rythme confirmé** : un étage s'ouvre par la recherche, puis par un chantier de durée fixe (24 h, 48 h). Creuser ne l'avance pas. Répond à la question laissée ouverte en D1646.
- **Benne** : le conteneur devient une benne de mine ouverte, en acier, avec cadre et câbles ; une pleine monte, une vide descend.
- **Rien ne flotte** : col d'acier de trois cases sous le sas, qui porte les tourelles ; ROBX du puits pendus à un filin ; blocs de minerai pris dans la paroi ; bague d'acier au bout du puits. La roche garde son aspect.
- **Contenu fixe revu** (le col remplace 18 cubes) : 860 cubes à −100 m (4 788 kg de roche), 1 840 à −200 m (10 296 kg). Même minerai. Remplace 880 et 1 860 (D1646). Essais contre la triche refaits : tous refusés.
- **Étages non jouables retirés** des pages de la maquette. Le plan garde les six paliers du jeu.
- **Légèreté** : première ouverture de la 3D sur un processeur ralenti quatre fois, de 18,7 s à environ 4 s ; une image, de 43–99 ms à 10–25 ms ; mémoire des images, de 235 à 98 Mo en haute, 37 Mo en basse. La finesse baisse d'abord, la qualité ensuite.
- **Sons** : 31 sons calculés en arrière-plan, avec écho, distance et variantes ; quatre sons du jeu repris (D1365). Jamais écoutés. Sept fichiers CC0 repérés, à accorder avant téléchargement (liste dans le LISEZMOI de la maquette).
- PROVISOIRE : nombre de cubes, choix des sons. Pas essayé sur une vraie petite machine ni un vrai téléphone. Rien n'est codé dans le jeu.

**D1648 · 23/12/2026 · Excavation : pas de version sans carte graphique (Preda), en maquette.** « pas de version sans carte graphique ». Vaut pour l'Excavation ; exception au repli demandé par D1220. **Remplacée par D2087 (01/01/2027) : une 2D existe, au choix.**
- La vue simplifiée est retirée. Sans carte graphique, « Prendre les commandes » est grisé ; le chantier se fait avec l'équipe et donne tout l'étage : rien n'est perdu.
- Si la carte lâche en pleine descente, le jeu attend, l'image se refait une fois en qualité basse, au même endroit.
- **Sons** : « les sons de la maquette sont pas fous ». Les sons calculés ne conviennent pas ; de vrais enregistrements libres restent à accorder avant téléchargement.

**D1649 · 23/12/2026 · Excavation : de vrais sons, en maquette.** « Oui, télécharge » : accord de Preda pour sept fichiers libres (CC0, 38 Mo, OpenGameArt), licences relues sur chaque page avant de prendre.
- Les sons calculés sont retirés. La foreuse est une vraie perceuse, la roche de vraies pierres qui cassent, les bêtes de vraies voix, ralenties. Pas du mécha ajoutés, un par pied posé.
- Bouton par son dans les notes de la maquette, pour que Preda juge chacun. Trois sons de page restent ceux du jeu (D1365).
- La page passe de 3 472 à 4 201 Ko. Dans le jeu, les sons seraient des fichiers à part, chargés à la descente.
- PROVISOIRE : choix faits à l'image du son et aux mesures, jamais écoutés. Crédit à prévoir pour bart (« workshop »). Rien n'est codé dans le jeu.

**D1650 · 23/12/2026 · Excavation : la foreuse à refaire, en maquette.** Preda : « le bruit de la foreuse n'est pas top ». Aucune remarque sur les autres sons.
- Le sifflement de perceuse est presque retiré. Le son a deux parts : un moteur qui s'élance et retombe, et la mèche qui casse la roche ; sur une roche trop dure, le moteur s'emballe et la mèche mord à peine.
- Trois caractères au choix de Preda, dans les notes de la maquette : lourde, percussion, broyeuse. Lourde par défaut.
- PROVISOIRE : le choix de Preda ; les deux autres seront retirées.

**D1651 · 23/12/2026 · L'Excavation dans le vrai jeu : étages, mécha, descente (Preda).** « met en ligne, pas de version privée ». Codé dans `code-excavation`, branche `excavation`.
- **Règles** (`crates/moteur/src/excavation.rs`, `donnees/excavation.toml`) : chaque recherche de profondeur du sous-sol est un chantier sur un étage au contenu fixe. À la fin, tout ce que le mécha n'a pas remonté est donné, caisses comprises. Prix et durée des recherches inchangés.
- **Contre la triche** : le serveur tient la mine (`donnees/mines.json`, huit mines par étage), paie un cube une seule fois, refuse plus que la benne et plus vite que la foreuse. Mêmes totaux avec ou sans descente.
- **Pages** : onglet Étages de l'Excavation (contenu, chantier, mécha), sans image animée ni bouton de boutique. La descente s'ouvre en plein écran, dans un cadre du jeu (`client/public/excavation`).
- **Entrepôt** : les minerais entrent d'abord ; la roche brute s'arrête à 80 % de l'Entrepôt, pour ne pas bloquer la base. Le reste attend au pied du monte-charge, rien ne se perd.
- **Mécha** : offert avec le premier chantier qui se creuse. Équipements par les caisses, niveaux en TX. Panne : réparé seul en cinq heures au plus.
- **Créature entrée par le sas** : 1 % de dégâts à la colonie, seulement pendant une descente.
- **Modèles Synty** : servis par `/modeles/` aux colons connectés, rangés sur le serveur à côté des cartes, jamais dans le dépôt.
- **Descente** à −100 et −200 m. De −350 à −1000 m, le chantier donne son contenu sans descente.
- **Bases existantes** : rien n'est donné pour les étages déjà ouverts ; un chantier déjà lancé reçoit son étage.
- **Pas encore** : châssis et équipements à la Métropole, galeries et défense vues de la base, descentes sous −200 m, colonie à la ligue du joueur.
- **Mesuré** (simulateur, 90 jours, une partie par cas, huit types de joueurs ; avant → étages sans descente → avec le mécha), niveau de base au jour 89 : acharné 191 → 191 → 195 ; régulier 187 → 187 → 187 ; du soir 162 → 163 → 163 ; occasionnel 68 → 68 → 68 ; Trader 182 → 182 → 182 ; Logistic 184 → 184 → 184 ; Support 180 → 183 → 183 ; Raider 177 → 177 → 182. Mesuré avant la règle des 80 % de l'Entrepôt.
- PROVISOIRE : contenu de −350 à −1000 m, foreuse « lourde » en attendant le choix de Preda (D1650).

**D1652 · 23/12/2026 · Notre propre mécha ; ses châssis et équipements s'achètent et se fabriquent (Preda).** « peut-tu faire un mécha très semblable à celui de Synty afin qu'on se passe de ces modèles ? » ; « ok pour 1 mais il faudra aussi pouvoir les craft par le worker ». Codé dans `code-excavation`.
- **Mécha** (`client/public/excavation/blindes.js`) : même style à facettes, même taille et même présence, mais une silhouette à nous, pas un décalque. Quatre châssis, quatre couleurs. Le sas et le matériel de l'étage sont redessinés aussi (`materiel.js`).
- **Taille** : environ 5,7 m avec sa tête, la plus grande qui passe dans une galerie de 6 m ; un ROBX en fait 2. Dans la cale, il attend genoux pliés, tenu aux épaules par deux bras ancrés dans la paroi ; ils ne le lâchent qu'au départ.
- **Plus aucun modèle Synty** dans le jeu : la route `/modeles/`, l'outil de conversion et les fichiers du serveur disparaissent. La production ne dépend plus de la réponse de Synty.
- **Objets** : chaque châssis et chaque équipement est un objet de l'Entrepôt (`mecha_…`, famille « mécha »), vendu par la Coop Minière et repris par elle. Livré par cargo, comme le reste ; aucun bouton de boutique dans l'Excavation.
- **Worker** : quinze recettes au Constructeur (rayon Mécha). Les châssis ont leur propre plan de montage en treize étapes ; on voit le vrai mécha s'assembler, sur un bâti. La version supérieure d'un équipement demande la version de base.
- **Montage sur le mécha** : depuis la fiche de l'objet ou l'onglet Étages. Un châssis prend la place de l'ancien, qui retourne à l'Entrepôt ; ce que le nouveau ne porte pas passe en réserve, avec son niveau.
- **Images** : seize photos prises dans la descente, avec nos modèles.
- **Meilleur plan de montage** : la recherche essaie aussi d'échanger deux étapes ; avant, environ un plan sur six avait mieux que « le meilleur ». Les étoiles sont plus justes.
- PROVISOIRE (Q-K360) : prix, recettes et niveaux requis.
- **Mesuré** (simulateur, 90 jours, une seule partie par cas ; mécha de départ → mécha équipé), niveau de base au jour 89 : acharné 195 → 191 ; régulier 187 → 187 ; du soir 163 → 158 ; occasionnel 68 → 68 ; Trader 182 → 183 ; Logistic 186 → 186 ; Support 180 → 181 ; Raider 182 → 183. TX en caisse le même jour : régulier 531 000 → 521 000 ; Trader 448 000 → 401 000. Équiper le mécha coûte donc un peu de marge et n'avance pas la base : c'est du confort (moins d'allers-retours, meilleure défense). Le joueur du soir, qui a peu de TX, le sent le plus.
- **Worker** (tableau des marges du simulateur) : aucune pièce du mécha parmi les principales productions des Workers simulés ; elles ne prennent donc la place de rien.

**D1653 · 24/12/2026 · La descente « digne d'un triple A » (Preda).** « reprends et fonctionne en totale autonomie […] améliore pour que ce soit digne d'un triple A ». Codé dans `code-excavation`, image seulement : aucune règle, aucun chiffre du jeu ne change. L'aspect de la roche, validé par Preda, n'est pas touché.
- **Projecteur du mécha** : un vrai faisceau, avec sa propre ombre portée. Il se pose sur la paroi, éclaire ce qu'on regarde, et laisse le reste dans le noir.
- **Cale** : au réveil, deux projecteurs fixés sous le sas s'allument l'un après l'autre sur le mécha, un chaud et un froid.
- **Lave** : croûte de basalte et fissures qui respirent, air qui tremble au-dessus ; la roche en découpe le bord, jamais le carré de la case.
- **Bouches de galerie** : un vrai tunnel bordé de roche brisée, au lieu d'un disque noir.
- **Mécha** : flammes de tuyère, poussière sous les pas, jambes qui encaissent à l'atterrissage, étincelles et secousse quand la foreuse mord une bête ; la bête touchée s'éclaire.
- **Panne** : le phare hoquette et meurt, le feu de détresse rouge bat, des courts-circuits éclairent la roche, le mécha s'affaisse. Avant, l'écran devenait noir.
- **Blocs des ROBX** : pris dans un front de roche brisée. De près, ils avaient l'air en l'air devant la paroi.
- **Dans le noir** : bêtes et minerais gardent un volume sombre au lieu d'une tache noire.
- **Dalles et étais prévus** : des hologrammes transparents, plus des tôles noires.
- **Caméra** : plus près, elle regarde un peu devant le mécha, s'approche quand il fore, recule quand il va vite. Le réglage « moins d'animations » du système coupe le léger flottement.
- **Coupe sous la colonie** : elle s'assombrit et se refroidit avec la profondeur, avec des couches.
- **Lisibilité** : les coins s'assombrissent doucement sous les chiffres, sans cadre.
- **Mesuré** (banc, 1366 × 768, un seul PC partagé, quatre passes avant et quatre après, dont deux avant les dernières retouches ; millisecondes par image, bruit d'environ 0,5) : qualité haute, cale 4,9 → 5,8, étage 5,3 → 5,5, forage 4,0 → 4,1, combat 3,5 → 3,6 ; moyenne, cale 3,1 → 3,6, forage 3,1 → 3,5 ; basse, cale 2,6 → 2,7, forage 2,7 → 2,4 (dans le bruit). Aucun modèle ni aucune image en plus à télécharger. Le projecteur n'a pas d'ombre portée en qualité basse.
- **Vérifié dans le vrai jeu** en 1366 × 768, 1024 × 768 et 390 × 844, sans erreur.

**D1654 · 24/12/2026 · La descente : le poids, les coups, la matière (Preda).** « fonctionne en total autonomie ensuite, améliore pour que ce soit digne d'un triple A ». Codé dans `code-excavation`. L'aspect de la roche n'est pas touché, aucun prix ni aucun temps ne change.
- **Mécha** : il pèse. Le bassin tourne avant le torse, la tête part la première, la foulée s'allonge avec la vitesse sans que le pied glisse, il plie à l'atterrissage et recule sous un coup. Il s'arc-boute quand il mord une bête. Une ombre de contact sous chaque pied et sous chaque bête.
- **Contact avec les bêtes (petite règle)** : avant, le mécha passait à travers. Les petites reculent et le ralentissent, le Broyeur l'arrête. Pousser vers une bête la mord même quand elle attend ou frappe ; avant, seulement quand elle marchait. Force de la foreuse inchangée.
- **Bêtes** : mordues, elles se cabrent et tremblent, et seule la partie mordue chauffe. Tuées, les petites sont projetées et se retournent ; le Broyeur se cabre, s'écroule et bascule sur le flanc, avec un court ralenti.
- **Bêtes dans la lave** : elles y mouraient déjà, sans que rien ne se voie. Elles prennent feu, noircissent, fument, puis le corps s'y enfonce.
- **Roche qui cède** : gros éclats, nuage qui déborde vers le mécha, étincelles, petite secousse de la caméra dans le sens du coup. Les gravats roulent sous les pas. Le plafond s'effrite au-dessus de la foreuse. Les tuyères soufflent la poussière du sol, puis le sol est propre.
- **Sons** (seulement les enregistrements déjà dans le jeu) : pas plus lourds à la course, atterrissage, mine qui vit au loin, bête endormie entendue du côté où elle est, écho selon la taille de la salle, oreilles qui bourdonnent après un gros coup. Au sol, on n'entend plus les tuyères.
- **Jauge d'état** : ce qu'un coup vient d'ôter reste blanc une demi-seconde, puis s'efface.
- **Étage** : les feux tournants sont posés au bout des tapis ; les halos orange et le rond bleu sous le plateau ont disparu.
- **Moins d'animations** : ce réglage du système coupe le recul de la caméra et le ralenti.
- **Mesuré** (banc, 1366 × 768, PC partagé, meilleure de cinq passes avant et après, millisecondes par image) : haute, étage 6,4 → 6,0, cale 6,4 → 6,1, forage 5,3 → 4,9, combat 5,5 → 4,5 ; moyenne, forage 4,1 → 4,0, combat 3,9 → 3,9 ; basse, étage 3,1 → 3,9, cale 3,3 → 3,9, forage 3,0 → 3,1, combat 2,9 → 3,1. Écarts dans le bruit : pas de surcoût net. Rien de plus à télécharger.
- **Équilibrage** (joueur automatique, étage de −100 m, trois mines) : 21,3 → 21,0 minutes de forage, 16,3 → 15,7 coups reçus, aucune panne dans les deux cas.
- **Vérifié dans le vrai jeu** en 1366 × 768, 1024 × 768 et 390 × 844 : descente, forage, retour par [Échap], sans erreur.

## D1655 (24/12/2026) : la cale refaite, l'entrée en scène, les minerais et les créatures

Demande de Preda : « tu peut drastiquement ameliorer la qualité graphique et la mise en scene / decor de la ou le mecha debute […] avec une vraie mise en scene cinematique rapide, quitte a repensé son entrer en scene. et on peut surment ameliorer les graphisme du minerai et des créatures ». La roche ne change pas (« la roche es bien »).

- **La cale** (`cale.js`) : une vraie chambre blindée au lieu d'un trou noir. Murs, plafond, quatre membrures dont les rampes s'allument l'une après l'autre, consoles, réserve de piles, cuve de fluide. Le mécha se tient sur un chariot, sur rails, tenu aux épaules par deux pinces. Un bras lui met sa pile, une perche fait son plein.
- **Le sas** : deux mâchoires épaisses, verrouillées par un pêne d'acier que mènent deux engrenages. Le pêne se retire, les mâchoires reculent puis glissent dans leurs poches. Un portique porte la fleur de lys, et ses rampes disent l'état : ambre, puis vert.
- **L'entrée en scène** : la plongée depuis la colonie dure 3,8 s (5,4 avant), puis trois plans courts en 3,8 s. Un : au ras du mécha, dans le noir, la pile entre et les phares s'allument. Deux : la cale s'éclaire, le chariot avance. Trois : de face, le sas s'ouvre, les pinces lâchent, le mécha tombe et freine aux tuyères. Un clic passe tout, à n'importe quel moment.
- **Les minerais** : chacun est tenu dans la paroi par une couronne de roche brisée. Teidite : gerbe de cristaux, avec leurs plans de clivage vus au travers. Cuprite : nodules verts à bandes, piqués de cuivre natif. Ferrite : cubes de métal en gradins. Titane : rose de lames irisées. Une facette brille de temps en temps. Les morceaux détachés ont leur propre forme, sans roche, dans le jeu comme dans les bennes.
- **Les créatures**, redessinées pièce par pièce en écailles épaisses aux bords usés. Le Fouisseur : chasseur pâle des cavernes, carène dorsale, mandibules qui claquent, quatre griffes par patte. Le Soufflard : ver couleur de soufre brûlé, dont le bec s'ouvre en quatre pétales sur une gorge en feu avant de souffler. Le Broyeur : dalles de pierre, tête cornue aux yeux d'ambre, deux masses à pointes. Ni leurs points de vie, ni leurs coups, ni leur vitesse ne changent.
- **Allégé** : huit anciens modèles inutilisés retirés. Les bêtes ont moins de triangles qu'avant. 12 Ko de plus à télécharger.
- **Mesuré** : dans le vrai jeu en 1366 × 768, toute l'entrée à 16,7 ms par image (60 par seconde), 95 % des images sous 21 ms. Sur le banc, haute 7,6 à 11,6 ms par image selon la scène (5,3 à 7,8 avant), basse 4,1 à 7,1 (5,0 à 8,5 avant) : écarts en partie dus au PC partagé.
- **Vérifié dans le vrai jeu** en 1366 × 768, 1024 × 768 et 390 × 844 : entrée, forage, retour par [Échap], sans erreur. Règles et équilibrage inchangés.

## D1656 (24/12/2026) : l'entrée remise en scène, image par image

Demande de Preda : « poursuit encore l'amelioration de mise en scene ce n'es pas encore digne d'un triple A, fait une auto critique avant puis applique les recommandation et fait les points a ameliroer ».

**Autocritique de l'entrée de D1655**, revue sur vingt-quatre images, et ce qui a été fait :

1. *La plongée part arrêtée, puis reste une seconde figée devant la benne, puis fond au noir.* Un seul mouvement de 3,4 s, de la colonie à la cale éteinte, sans arrêt ni coupure.
2. *Une lumière plate, bleu-gris, partout pareille.* Peu de sources, chacune a son rôle : contre-jour froid, veilleuse orange, puis les rampes. De vrais rayons traversent l'air et les mâchoires du sas les coupent.
3. *Le mécha ne joue pas.* Il dort, buste affaissé ; l'arc de la pile le réveille, la tête se relève, les yeux puis les phares s'allument ; il lance sa foreuse ; il regarde le vide avant de tomber.
4. *Le deuxième plan ne raconte rien.* Deux plans courts à la place : au ras du casque, puis la foreuse au premier plan qui prend ses tours pendant que la cale s'allume.
5. *Le sas s'ouvre à plat, sans poids.* On le voit du fond de la mine, au-dessus de nous : engrenages, gravats, lumière qui tombe.
6. *La chute : une attente, pas d'arrivée, pas de choc.* Il tombe jusqu'au sol devant l'œil : poussière, étincelles, secousse, un court ralenti. Les ROBX sursautent, celui du milieu s'écarte avant. Sur un puits déjà creusé trop profond, ses tuyères le retiennent.
7. *L'image : contours en pointillé, bras flou et brûlé devant, éclat des phares de travers.* Flou de mise au point refait, traînée des phares à plat, flou de vitesse léger, ce que l'œil suit reste net.
8. *Le retour coupe dès qu'il touche la cale.* Un plan de 2 s : le sas se referme sous lui, les pinces le reprennent, le chariot recule, la perche se rebranche, tout s'éteint.

- **Rythme** : 3,4 s de plongée et 4,1 s de réveil, soit 7,5 s (7,6 avant). Un clic, [Entrée] ou, au retour, [Échap] passe la scène. Deux bandes noires encadrent les plans et s'ouvrent quand le joueur prend les commandes ; aucune sur téléphone.
- **Sons** : accordés aux gestes, uniquement avec les enregistrements déjà choisis.
- **Où** : l'œil a son fichier, `client/public/excavation/camera.js` ; les plans, la lumière de scène et les horaires sont dans `cale.js` et `regles.js` (`MECHA.actes`, `MECHA.ranges`). Les rayons sont calculés en demi-taille, dans la même passe que les ombres de contact.
- **Mesuré** : dans le vrai jeu en 1366 × 768, 16,7 ms par image (60 par seconde), 95 % sous 18,3 ms. Sur le banc : haute 4,8 à 10,2 ms, moyenne 5 à 9,7, basse 3,9 à 7,4. La qualité basse garde les plans, sans les rayons calculés.
- **Vérifié dans le vrai jeu** en 1366 × 768 (entrée), 1024 × 768 et 390 × 844 (entrée, forage, retour, page rendue), sans erreur. Règles, équilibrage et aspect de la roche inchangés.

## D1657 (24/12/2026) : l'entrée filmée pour de vrai, de la colonie au frein

Demande de Preda : « montre moi l'animation du debut, puis autocritique toi (peut etre dans une nouvelle converse ?) et applique et ameliore les rendue visuelle. »

**Méthode** : l'entrée de D1656 a été filmée en entier, puis critiquée image par image par un regard neuf (une relecture à part, sans rien savoir des intentions). Douze défauts relevés, regroupés ici ; ce qui a été fait :

1. *La colonie de la plongée se déchire, plate et floue.* On survole maintenant le vrai modèle complet. Il est photographié d'avance sous six angles avec sa profondeur, et le jeu redresse ces photos en relief pendant le vol : l'image d'un grand décor, pour le prix de deux photos.
2. *Le puits est vide et trop long.* L'œil passe la margelle puis tombe à l'intérieur, au milieu des anneaux et des câbles, vers la benne éclairée. 0,9 s.
3. *Le mécha tient en l'air par magie avant de tomber.* Les deux mâchoires d'épaule le portent : l'une cède, il s'affaisse, l'autre lâche, il tombe.
4. *On ne lit pas l'ouverture du sas.* L'œil est juste sous le joint, face vers le haut : un trait noir, une fente de lumière, la silhouette, puis les semelles qui foncent sur nous.
5. *Ni chute ni arrivée.* Il plonge et ses tuyères l'arrêtent face à l'œil, le souffle chasse la poussière, la caméra encaisse. Si le sol est tout proche, il s'y pose, genoux pliés.
6. *Un brouillard brûlé.* Les rayons sont divisés par trois ; une lumière chaude de face garde le rouge du blindage.
7. *La révélation tombe à plat.* Plan plus proche et plus rapide, mur du fond assombri, contre-jour franc.
8. *La lampe s'allume trop tard.* C'est son dernier geste, à 6,85 s ; la vue et la lumière sont stables quand on prend les commandes.
9. *Traits d'éclat des phares trop longs, allumés ensemble.* Raccourcis, l'un après l'autre.

- **Un vieux défaut corrigé** : la brume se calculait mal quand l'œil est dans la cale ou regarde vers le haut, d'où un pointillé et un voile de trop, au retour aussi.
- **Durée** : toujours 7,5 s, passée d'un clic à tout moment ; la plongée ne se joue qu'une fois par visite, et jamais avec les animations réduites.
- **Sons** : trois gestes nouveaux (mâchoire qui cède, frein, lampe), uniquement avec les enregistrements déjà choisis.
- **Où** : `client/public/excavation/envol.js` (le relief), `envol-vues.js` et `images/envol-*` (faits par outil, 555 Ko en tout), les plans dans `cale.js`, le frein dans `mine.js`.
- **Mesuré** sur le banc en 1366 × 768 : le survol coûte 2 à 4 ms par image (6 à 13 avant) ; les autres plans 8 à 13 ms en haute, 7 à 12 en moyenne, 5 à 9 en basse, à peu près comme avant. Dans le vrai jeu : 16,7 ms par image (60 par seconde), 95 % sous 17,3 ms.
- **Vérifié dans le vrai jeu** en 1366 × 768, 1024 × 768 et 390 × 844, sans erreur ; scène passée d'un clic à onze moments, retour compris. Règles, équilibrage et aspect de la roche inchangés.

## D1658 (24/12/2026) : l'entrée en un seul plan, sans coupe

Demande de Preda : « fait une auto critique de ton animation puis ameliroe la car elle a des souci et elle n'es pas encore digne d'un jeu triple A »

**Autocritique de D1657** : montée comme une bande-annonce (cinq coupes, on fonce, on s'arrête, on repart) ; un vol qui finit contre un mur, un puits qu'on ne comprend pas ; une révélation grise ; 0,8 s où rien ne se passe ; un mécha raide comme une figurine ; une image noire et illisible sous le sas ; une chute sans poids, avec de la poussière blanche venue de nulle part ; un zoom brusque quand on rend la main.

**Ce qui a changé** :

1. *Un seul plan, 6,8 s au lieu de 7,5.* L'œil passe l'enceinte, plonge dans le puits, longe la benne, croise un ROBX au travail, entre dans la cale, s'approche du casque, recule devant le mécha, descend sous le sas, le regarde tomber et devient la vue du jeu. Aucune coupe, aucun arrêt.
2. *Le puits se lit de loin.* Le chevalet enjambe un vrai puits ouvert, à margelle rayée ; le chemin de ronde a ses plaques. Neuf photos en relief au lieu de six.
3. *Le mécha a un poids.* Le chariot le soulève puis l'emporte : il pend aux deux pinces, ses jambes ballent. Une pince cède, il s'affaisse, l'autre lâche. Il tombe à la vitesse de la pesanteur, plie les genoux, et ses tuyères l'arrêtent.
4. *La lumière monte sans marche.* Chaque source passe le relais à la suivante ; un liseré détache la foreuse et le casque dès l'arrivée dans la cale.
5. *Étincelles et vapeur.* Étincelles fines, orange, qui retombent ; la vapeur du sas reste derrière lui ; la poussière de l'atterrissage est sombre, à la couleur de la roche.
6. *On rend la main sans rupture.* Il s'arrête 2 m plus bas : sa tête se détache sur la roche, plus sur le bord du sas. La vue du jeu s'élargit pendant la première seconde.

**Deux relectures à part**, sans rien savoir des intentions : huit défauts relevés dans la première version de ce plan, puis quatre encore ; tous repris. La dernière version n'a pas été relue par un regard neuf.

- **Défauts corrigés en passant** : au téléphone, une grande facette orange barrait le puits ; les flammes des tuyères ne s'affichaient plus pendant le jeu depuis D1657 ; le trait rouge des tourelles finissait dans le vide, il s'arrête maintenant sur la roche.
- **Durée** : 6,8 s, passée d'un clic à tout moment ; le survol ne se joue qu'une fois par visite, et jamais avec les animations réduites.
- **Où** : le chemin de l'œil, la lumière et les horaires dans `cale.js` (`VOL`, `chemin`, `eclairage`, `ACTES`) ; la chute dans `mine.js` (`exo.jet` : la poussée des tuyères) ; le jeu du mécha dans `acteurs.js` ; le relief dans `envol.js`, `envol-vues.js` et `images/envol-v0` à `v8` (826 Ko en tout).
- **Mesuré** sur le banc en 1366 × 768, par image : survol 2 à 4 ms dans les trois qualités, les autres moments 5 à 10 ms en haute, 4 à 10 en moyenne, 3 à 9 en basse (selon la charge de la machine, partagée). Dans le vrai jeu : 16,7 ms par image (60 par seconde), 95 % sous 19,8 ms sur les trois écrans.
- **Vérifié dans le vrai jeu** en 1366 × 768, 1024 × 768 et 390 × 844, sans erreur ; scène passée d'un clic à onze moments ; sol tout proche ; retour compris. Règles, équilibrage et aspect de la roche inchangés.
- **Envoi** : D1657 et D1658 envoyées sur `main` (site de test) le 24/12 (2f0082c3) avec l’accord de Preda (« Oui, envoie », valable pour cet envoi seulement). Contrôlé en ligne : l'entrée se joue et rend la main, sans erreur.

## D1659 (24/12/2026) : les créatures et la mine refaites

Demande de Preda : « je prefere que tu travaille a l'amelioration graphique des créature et de la mine en elle meme ». Aspect seulement : tailles, dégâts, comportements et étages inchangés, et la roche garde son style (« la roche es bien »).

**Les créatures**, sculptées à neuf (23 pièces, aucune du modèle précédent) :

1. *Fouisseur.* Corps brun-rouge à carapace, pattes articulées, grandes mains fouisseuses à griffes sombres, antennes. Il se fend quand il frappe ; en l'air, ses pattes pendent.
2. *Soufflard.* Une vraie gueule qui s'ouvre, une gorge qui gonfle et s'allume avant le souffle, une crête, des écailles en rangs. Mort, il s'enroule et sa gorge se vide.
3. *Broyeur.* Une bête à échine de pierre et à cristaux, poings de roche, cornes, pieds griffus ; ses veines ocre s'allument quand il charge. Mort, il s'écroule à plat ventre, un bras rejeté.

Toutes gardent leurs couleurs dans le faisceau du mécha, au lieu de blanchir.

**La mine autour de la roche** :

1. *Les cavernes habitées* ont des stalactites, de l'eau qui goutte, des champignons qui éclairent, des éboulis et des squelettes couchés au pied du mur.
2. *Les galeries* sont de vrais boyaux de roche qui s'enfoncent, avec une lueur de braise au fond, au lieu d'un trou bordé de cailloux posés.
3. *Les minerais* sont sertis dans un creux de la paroi, de tailles inégales, et se touchent quand ils se suivent.
4. *La lave* coule en nappe arrondie ; quand elle tombe, c'est un filet qui ondule, s'amincit, éclabousse la nappe et s'éteint, jamais un bloc ni une galette suspendue.
5. *Le faisceau* s'efface au contact de ce qu'il touche, l'onde de choc est plus fine.

Tout le décor est taillé dans la même masse que la roche : si on creuse son support, il part avec lui. Rien ne flotte.

- **Une relecture à part**, sans rien savoir des intentions : quatorze défauts relevés, tous les défauts justifiés repris. Gardés exprès : la pose du mécha en vol, la longueur du trait des tourelles, le bombé de la lave (il suit le calcul du liquide), les facettes roses (elles guident le joueur).
- **Défaut corrigé en passant** : en 1024 × 768, la flèche « cale » passait sur les jauges.
- **Où** : `betes.js` (pièces et couleurs), `sculpture.js` (outils), `decor.js` (décor et boyaux), `faune.js` (mouvements), `peau.js` ; lave et faisceau dans `programmes.js` et `rendu3d.js` ; creux et tunnels dans `taille.js` et `paroi.js`.
- **Mesuré** sur le banc en 1366 × 768, par image, avant puis après : haute 3,4 à 4,6 ms puis 3,0 à 3,7 ; moyenne 2,6 à 3,1 puis 2,6 à 3,1 ; basse 2,0 à 2,5 puis 2,1 à 2,5. Creuser une case coûte environ 1 ms de plus en moyenne et basse, rien en haute.
- **Vérifié dans le vrai jeu**, une rencontre jouée en 1366 × 768, 1024 × 768 et 390 × 844 : 16,7 ms par image (60 par seconde), 95 % sous 19 ms, sans erreur.
- **Envoi** : codée dans la branche `excavation`, pas envoyée ; site de test et production : accord à part.
