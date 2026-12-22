# Décisions D1400 à D1499 — Code

Ajouter les nouvelles décisions de cette plage À LA FIN de ce fichier. Plage prise par Code le 20/12/2026 à la demande de Preda (« prends un numéro différent, 1400 par exemple »), D1300–D1399 étant partagée avec d'autres sessions.

**D1400 · 20/12/2026 · Bâtiments-Capital : Réacteur Elec, Station des eaux, Usine à gaz** (Preda, 20/12 : « OK pour mettre comme Bâtiments-Capital : Station des eaux, Usine à gaz et Réacteur Elec »).
- La Centrale de la Capitale s'appelle le **Réacteur Elec** (composant, fiche des usines, chantier « Réacteur Elec de la Capitale ») ; l'identifiant `centrale` ne change pas.
- La **Station des eaux** et l'**Usine à gaz** deviennent des composants de la Capitale à part entière, à côté du Réacteur (même famille) : une ligne chacun dans Composants (capacité, demande des abonnés, part servie) et leur page (mêmes chiffres, lien vers les Usines). Le moteur les avait déjà (usines `eaux` et `usine_gaz`, D892) : rien n'y change.
- La page du Réacteur ne liste plus que les usines d'électricité.
- Images et icônes : celles de la Centrale, en attendant les leurs (PROVISOIRE).

**D1401 · 20/12/2026 · La Douane des Superviseurs est supprimée** (Preda, 20/12 : « tu peux supprimer Douane »).
- Le chantier `superviseur_douane` (D937) est retiré des données ; le Superviseur compte trois bâtiments (niveaux de sa fiche 30 à 300 au lieu de 40 à 400 : défense et PV inchangés aux deux bouts), du moteur (`batiments_etat`, `ReglesFront`) et de la page du Superviseur (module du Chantier, compteur des frais des dernières 24 h).
- Les frais d'acheminement des dépôts restent, au tarif de base (`acheminement_tx_par_t_ku`), le même à tous les Superviseurs. Les niveaux déjà payés de la Douane sont sans effet (lignes gardées en base, inoffensives).

**D1402 · 20/12/2026 · Arsenal et Résidence : des infrastructures d'État sur la carte** (Preda, 20/12 : « tu peux ajouter sur la carte comme infrastructure gouv : Arsenal et Résidence »).
- **Résidence** : les deux « habitations » de la carte (D1157) s'appellent désormais la Résidence de la Capitale et la Résidence de Port-Sélène ; même sorte (`habitation`), même effet (leur état règle les naissances de la Capitale). La Résidence n'est plus un composant de la Capitale : sa ligne et sa page sont retirées ; la population (habitants, naissances) reste dans le moteur et se voit à la Caserne.
- **Arsenal** : une infrastructure de plus, `arsenal_capitale` (sorte `arsenal`), posée en dernier (les autres infrastructures ne bougent pas) au Superviseur libre le plus près de la Capitale, loin des ruches ; fortifiée et attaquable comme elles ; ne vend rien ; à 0 % elle ôte 20 % à la Fonderie, la Façonneuse et l'Assembleuse de la Capitale (comme l'usine de munitions, cumulable). Le chantier `capitale_arsenal` (niveaux de production, D892) reste.
- PROVISOIRE (Q-K329) : place de l'Arsenal, sa part, son image (celle des munitions).
- Tests : `les_infrastructures_reglent_la_productivite` (Arsenal à 0 %), parcours (la sorte `arsenal` est dans la liste).

**D1403 · 20/12/2026 · La Gare de la colonie : le train du Logisticien et ses commandes** (Preda, 20/12 : « elle permet de gérer ses propres trains et les commandes en cours ou à prendre » ; réponse à Q-K327).
- Moteur : toutes les actions du train et de la bourse (mise en service, attelage, tourelles, munitions, prendre une course, livrer un bastion…) demandent la Gare installée : refus `GareRequise`. Le train en service continue de rouler sans elle.
- Client : le train et la bourse à prendre passent du Quai à la page de la Gare ; le Quai garde les envois de chacun (les siens, ceux à retirer).
- Reprise des sauvegardes (`VERSION_ETAT` 21) : un Logisticien sans Gare reçoit son kit dans l'Entrepôt, pour l'installer.
- Tests : `sans_gare_pas_de_train`, `le_logisticien_recoit_le_kit_de_la_gare` ; les parcours du train installent la Gare.

**D1404 · 20/12/2026 · Trois Résidences, et l'Arsenal vend des munitions** (Preda, 20/12, réponse à Q-K329 : « mets 3 Résidences, l'Arsenal doit vendre des munitions »).
- Une troisième Résidence, `habitations_faubourgs` (« Résidence des Faubourgs », nom PROVISOIRE) ; avec l'Arsenal, elle est marquée `en_dernier` (nouveau champ des fiches) : posée après toutes les autres infrastructures, au Superviseur libre le plus près de la Capitale et loin des ruches, pour que les infrastructures déjà sur la carte ne bougent pas.
- L'Arsenal vend des munitions aux flottes arrêtées devant, sur son propre stock, comme l'usine de munitions (1 TX le kg, 10 t, 400 kg/h). PROVISOIRE (Q-K330).
- Test `les_infrastructures_reglent_la_productivite` (trois Résidences, munitions de l'Arsenal) ; Wiki.

**D1405 · 20/12/2026 · Le rôle « Gouvernement » et sa page** (Preda, 20/12, après l'audit du Gouvernement, `AUDIT-GOUVERNEMENT.md` : « oui, commence » ; recommandations 2, 3 et 4).
- **Rôle** : la variable `COMPTES_GOUVERNEMENT` du serveur (adresses séparées par des virgules ; `adresse:planete` pour une seule planète, sinon toutes) désigne les comptes qui mènent le Gouvernement. **Valable aussi en production** (contrairement à `COMPTES_ADMIN`) ; hors production, les comptes d'administration en sont aussi. `/api/moi` donne `gouvernement` : la liste des planètes menées. À poser dans Coolify par Preda (rien n'y a été touché).
- **Accès** : ces comptes lisent le rapport du Gouvernement de leur planète (`GET /api/rapports/{planete}?camp=gouvernement`) et posent ou lisent ses ordres (`/api/ordres/{planete}`, camp `gouvernement`), avec les mêmes bornes que le SDK (`borner_gouvernement`). Jamais le rapport ni les ordres de l'Esprit, jamais une autre planète. La clé `RAPPORTS_CLE` garde tout son accès.
- **Page** `/gouvernement` (`Gouvernement.svelte`), avec une vignette dans la colonne de gauche pour ces comptes : les chiffres en tête (Trésor, bastions tenus, trains et envois, hordes et couvées vues, livré en 24 h), les alertes (bastions à sec sous 12 h, tombés, structures prises, hors service ou menacées), les ordres (jusqu'à 5 bastions servis d'abord, dans l'ordre ; bulletin ; motif ; durée de 6 h à 3 jours ; corrections du serveur affichées), le tableau des bastions (les plus pressés d'abord), les hordes vues et le bilan de 24 h, le stock de la Capitale, les lois du Parlement. Relue chaque minute.
- Pas encore fait (recommandations suivantes de l'audit) : installation automatique pendant une prise en charge, réglages de haut niveau (seuil des Réparateurs, réserve de la Capitale), toute la flotte des trains d'État, alerte d'abandon.
- Test `un_compte_mene_le_gouvernement_de_sa_planete` ; Wiki.

**D1406 · 20/12/2026 · Le Gouvernement règle, l'automatique installe** (Preda, 20/12 : « oui, continue » ; recommandations 1, 5, 6 et 7 de `AUDIT-GOUVERNEMENT.md`).
- **Installation automatique** (change D1198 et D1301) : ce que la Capitale envoie (tourelles, robots ouvriers, escouades) s'installe toujours, même quand un gérant tient le bastion ou la structure ; son Dépôt ne garde que ce qu'il y range lui-même par ses gestes (et la Capitale ne remplace pas ce qu'il a rangé). Les villes tenues à la main reçoivent aussi leurs nouvelles escouades. L'abandon à 48 h reste (il rend ce que garde le Dépôt).
- **Réglages de haut niveau** dans les ordres du Gouvernement : `seuil_reparateurs_pct` (sous ce seuil la Capitale envoie ses Réparateurs ; borné de 50 à 95 %, 80 % sans réglage) et `reserve_capitale_h` (la réserve que vise sa chaîne ; de 12 à 96 h, 48 h sans réglage). Le serveur les lit à chaque passage du front (`reparateurs_etat::composer_au_seuil`, `plan.reserve_h`). Sur la page, deux curseurs ; le SDK les a aussi.
- **Rapport du Gouvernement** : `flotte` (chaque train d'État : où il est, où il va, dans combien de temps, à vide ou chargé) et `gerees` (ce qui est tenu à la main, par qui, depuis combien d'heures sans geste, dans combien l'automatique reprend). La page montre la flotte et signale, dans « À décider », ce qui est tenu sans geste depuis 8 h (PROVISOIRE).
- Tests : `le_gouvernement_regle_le_seuil_des_reparateurs`, `les_ordres_du_gouvernement_sont_bornes`, gestion des bastions et des structures (l'arrivée s'installe), parcours `un_compte_mene_le_gouvernement_de_sa_planete` ; Wiki.

**D1407 · 20/12/2026 · Les gestes du Gouvernement, en production** (Preda, 20/12 : « fais le 1 » ; le dernier trou de l'audit).
- Les gestes des comptes admin sur les bastions (`POST /api/etat/bastions/{rang}`, D1198) et sur les structures à Chantier (`POST /api/etat/structures/{id}`, D1301 : robots, tourelles et escouades des villes, transferts vers une Métropole) s'ouvrent aussi aux comptes qui mènent le Gouvernement de la planète de leur base (`COMPTES_GOUVERNEMENT`, valable en production ; `gestion_etat::gouverne`). Les couvées (`/api/etat/couvees`, l'Esprit) restent aux comptes admin.
- Client : `gereEtat(planete)` (compte admin ou Gouvernement de la planète) ouvre les panneaux de gestion du Bastion, de `GestionChantier` et de `GererVille` ; les vignettes Superviseurs, Bastions et Infrastructures de la colonne aussi.
- Limite connue : les gestes visent la planète de la base du compte ; mener trois planètes à la main demande trois comptes (ses ordres, eux, visent chaque planète depuis sa page).
- Test `le_gouvernement_gere_les_structures_de_sa_planete` ; Wiki.
- **Contrôle après D1400 à D1407** (simulateur, moyennes sur les graines 1 à 5, comparées à D1335) : Acharné 83,4 → 87,6 ; Régulier 74,4 → 76,2 ; confort 68,6 → 71,0 ; soir 46,8 → 47,2 ; week-end 50,6 → 49,2 ; sans Buggy 66,0 → 66,4 ; Pillard 74,6 → 71,2. Rien qui sorte du bruit (±15 niveaux d'une graine à l'autre) ; aucun refus nouveau. Partie habituelle : Acharné 90, Régulier 79, confort 62, soir 50, week-end 50, Occasionnel 4, sans Buggy 66, Pillard 78.
- **Bâtiments-Véhicule (liste de Preda du 20/12)** relus : Navigation et Générateur indispensables (`requis`), Moteur ou Propulseur indispensable (`propulsion`, `Vaisseau::complet`), Stockage = la soute du châssis (toujours là), Poste de combat, Structure, Atelier et Cuve facultatifs : le jeu suit déjà la liste. Pas de véhicule zerg à châssis aujourd'hui : rien à y appliquer.

**D1408 · 20/12/2026 · Raffinerie : plus de « Attend sa matière première » sur une roche chargée** (retour du joueur Kewop, site de test, 20/12 : « y'a pas un souci avec le message en jaune ? Je comprends qu'il faut que je fournisse de la matière première, alors qu'en dessous, il fonctionne »).
- Depuis D1197, une roche brute se raffine à `part_roches` (0,5) du débit du minerai brut : une ligne chargée de roche tourne à 66 kg/h sur 132. Le frein comparait ce débit aux 132 kg/h et concluait « Attend sa matière première », avec le bandeau jaune de la page.
- Le frein compare maintenant le débit à ce que les lignes traiteraient avec toute leur matière (chaque roche à `part_roches`) ; il ne se montre plus que si la charge manque vraiment. L'affichage « 66 / 132 kg/h » ne change pas (132 = le débit sur du minerai brut).
- Test `une_roche_chargee_ne_freine_pas_la_raffinerie`.

**D1409 · 21/12/2026 · Page Gouvernement et composants de la Capitale, vus à l'écran** (Preda, 21/12 : « le serveur est libre »). Relus sur le serveur d'essai, en 1211 × 908 et 1366 × 768, avec un compte qui mène le Gouvernement de Teide sans être admin.
- **La page Composants de la Capitale ne défilait pas** sur PC : le bas des bâtiments et tout « Sa production » (Réacteur Elec, Station des eaux, Usine à gaz, ateliers) étaient hors d'atteinte. Sa zone `.defile` défile maintenant, comme celle de la colonie. Défaut antérieur à D1400.
- Le visiophone replié ne couvre plus le Chantier dans la barre des bâtiments, ni les chiffres de l'en-tête.
- Station des eaux et Usine à gaz : leur propre symbole (goutte, bonbonne) et leur photo, plus de phrase en double. Ateliers : « kg / h » au lieu de « kg / h / h ».
- Page Gouvernement : un texte quand le stock de la Capitale est vide, un autre quand aucun bastion en service ne peut être servi d'abord ; la vignette dit « Gouv. » (le mot entier était coupé).

**D1410 · 21/12/2026 · Des boutons lisibles, le soutien expliqué à la confirmation** (retour du joueur Kewop, puis Preda, 21/12 : « pas besoin du paragraphe sur la mise en support, celui-ci apparaîtra quand tu demanderas la confirmation » ; « vérifie que les boutons soient tous lisibles, pas besoin d'écrire autant d'informations dedans »).
- **Ordres d'une flotte** (`Ordres.svelte`, carte et page de la flotte) : le bouton ne dit plus que le geste et son prix (« Acheter 100 kg · 150 TX ») ; l'objet, le stock ou le lieu se lisent sur une ligne au-dessus (« Poireaux · 3 000 kg en stock »). Mines, fermes, marché noir, Iris, déchets, survivants, points repérés par un autre, colonies abandonnées.
- **Soutien** : la fiche ne montre plus le paragraphe ; « Soutenir avec … » l'ouvre avec « Confirmer le soutien » et « Annuler ».
- Dans les fiches de la carte, un bouton au texte trop long (nom de flotte) passe à la ligne au lieu d'être coupé. Au Périmètre, les chiffres du générateur de bouclier ne sortent plus de leur case.
- Contrôle automatique des boutons sur les fiches de la carte et une soixantaine de pages, en 1024, 1366 et 375 px de large.

**D1411 · 21/12/2026 · Les ordres du Gouvernement essayés de bout en bout** (Preda, 21/12 : « oui, commence »). Sur deux copies jetables du serveur d'essai, bastions relevés, avec et sans ordres.
- **La réserve réglée ne servait qu'aux besoins du jour** : le moteur refaisait le plan de la Capitale avec les 48 h des données. Elle passe maintenant par `Allure::reserve_h`, jusque dans la chaîne (défaut de D1406).
- Page : après « Poser les ordres », le formulaire repartait des ordres d'avant (un second envoi effaçait les réglages) ; il repart maintenant des ordres gardés. « En vigueur » dit aussi les réglages, plus seulement les priorités et le motif. « Bastions debout » compte tous ceux qui ne sont pas tombés, avec ceux en service au front ; les durées s'écrivent en heures. Un bastion prioritaire qui tombe ou passe au repos garde son bouton, pour pouvoir le retirer.
- Vérifié : le bastion prioritaire est servi le premier ; sous un seuil de 50 %, la Capitale n'envoie pas de Réparateurs à des bastions à 72 % (à 80 %, deux flottes partent).
- Tests : `la_reserve_du_gouvernement_regle_la_chaine`, parcours `un_compte_mene_le_gouvernement_de_sa_planete` (la réserve arrive au plan de la Capitale).

**D1412 · 21/12/2026 · Le Gouvernement de plusieurs planètes avec un seul compte** (Preda, 21/12 : « oui, continue »).
- La page Gouvernement s'ouvre à tout compte qui mène au moins une planète (vignette « Gouv. »), même si ce n'est pas celle de sa base. Avec plusieurs, il choisit la planète en haut de la page : rapport, ordres et gestes suivent.
- Bloc « Gérer à la main » : un bastion debout ou une structure à Chantier de la planète choisie, prendre en charge ou rendre à l'automatique, tourelles, robots, escouades, transferts vers une Métropole (`GererEtat.svelte`, qui reprend `GestionChantier` et `GererVille`). Les pages des bastions et des structures, elles, restent sur la planète de la base.
- Serveur : `POST /api/etat/bastions/{rang}` et `/api/etat/structures/{id}` prennent `?planete=` (sans : celle de la base) ; 404 si le compte ne la mène pas ; l'heure est celle de sa base sur sa planète, l'heure réelle ailleurs. Le rapport du Gouvernement donne pour chaque bastion `robots`, `escouades` et `gestion`. Remplace la limite notée en D1407.
- Texte corrigé : « ce qui arrive reste à l'Entrepôt » (contredit par D1406).
- Test `un_compte_mene_plusieurs_planetes` ; Wiki.

**D1414 · 21/12/2026 · L'état de la colonie suit vraiment celui de ses bâtiments** (Preda, 21/12 : « je tire 53 MW / 20 et j'ai mon état à 100 %, ce n'est pas possible » ; complète D130 et D305).
- **Cause** : seuls le combustible en trop de la Centrale et l'Entrepôt baissaient un état. Le courant tiré en trop et les stockages des autres bâtiments n'y entraient pas ; les bâtiments pas encore installés comptaient à 100 % dans la moyenne.
- **Chaque bâtiment** perd maintenant 10 % d'état par tranche de 10 % en trop (jusqu'à 0 %) : stockage qui déborde (tous les bâtiments), courant demandé au-delà du courant reçu, réseau de la Capitale compris (Centrale ; sans courant du tout : 0 %), CPU au-delà du total (Commandement). L'état revient dès que la surcharge cesse.
- **La colonie** : la moyenne de D130 (un bâtiment surchargé pèse 6 fois), sur les seuls bâtiments installés. Le rendement reste cet état au carré.
- La surcharge de courant ne baisse pas ce que la Centrale produit : sinon le manque se creuserait tout seul. Pendant la prise en main, ni le courant ni le CPU ne pèsent (D530).
- **Preda2** (52,5 MW pour 20) : Centrale à 0 %, colonie à 67 %, rendement 44 %.
- Interface : barre d'état dans l'en-tête de chaque bâtiment ; une phrase dit ce qui déborde ; le résumé de la base liste les bâtiments qui ne sont pas à 100 %. Wiki : « État des bâtiments et de la colonie ».
- Tests `tirer_trop_de_courant_abime_l_etat`, `un_stockage_qui_deborde_abime_son_batiment`, `les_batiments_absents_ne_comptent_pas_dans_l_etat`. Simulateur (90 jours) : niveaux de base finaux presque inchangés (Acharné 90, Régulier 79 → 84, Du soir 50 → 49, Pillard 78 → 72).

**D1415 · 21/12/2026 · Équilibrage : déclin des bastions, butin des camps, Poste de combat** (Preda, 21/12 : « tout ce qui touche à l’équilibrage ou des valeurs à donner te revient »).
- **Bastions** (Q-K313, Q-K322) : une couvée attirée par un bastion produit 32 fois plus vite (`production_bastion_x`, 7 avant). Banc du déclin, premier bastion : il tombe au jour 14,8 sans colon (59,5 avant), 15,5 avec un (tenait), 17,0 avec trois, 20,5 avec dix (tenait à 100 %). C'est D1121 : deux semaines sans aide, un joueur seul ne change rien, dix ont un petit effet. Les garnisons ne changent pas.
- **Camps de bandits** (Q-K310) : la flotte emporte ce qui tient, le reste est perdu (`ce_qui_tient` : les objets entiers d'abord, puis le vrac à proportion ; les liquides au Réservoir). Seule une soute déjà pleine est refusée avant le combat.
- **Poste de combat** (Q-K311) : il n'est plus interdit par le régime ni vendu au marché noir ; l'inspection ne le saisit plus, le Comptoir l'accepte.
- **Questions** : 70 closes (`QUESTIONS-reglees.md`), relevé complet refait (`QUESTIONS-EN-ATTENTE-code.md`). Réponses de Preda : Sonar « oui », munitions de l'Arsenal « ok », Labo « je sais pas encore », Marines : une architecture en bâtiments (proposée dans `PLAN-STRUCTURE-BATIMENTS.md` § 6).
- Texte faux corrigé sur la page Gouvernement : la Capitale sert d'abord les bastions les plus proches d'elle et des Métropoles (D1190), pas les plus entamés.
- Tests : `une_petite_flotte_emporte_ce_qui_tient`, banc du déclin. Wiki. Simulateur, moyennes sur cinq graines, avant → après : Acharné 72 → 75, Régulier 69 → 70, confort 71 → 70, soir 48 → 48, week-end 48 → 49, sans Buggy 67 → 65, Pillard 74 → 71 (dans le bruit).

**D1416 · 21/12/2026 · Lire l'état de la colonie, le Quai et la Raffinerie** (Preda, 21/12 : « État doit m'envoyer sur la page Avant-poste, il faut aussi une signalisation pour les dégâts » ; « la page Quai a un problème, on voit pas bien ces menus » ; « dans raffinage la fenêtre "Raffinage" ne sert pas à grand-chose et prend de la place » ; « il y a un problème de compréhension »).
- **Barre du haut** : « État » ouvre l'Avant-poste (avant : le Commandement). « Dégâts » se lit à côté, toujours, rouge dès qu'il y en a ; il ouvre aussi l'Avant-poste. Prise en main inchangée.
- **Avant-poste** : sous l'anneau, « Bâtiments » et « Dégâts reçus » d'abord, puis le détail. « À faire » signale les dégâts (vers le Chantier) ; l'alerte d'état bas mène au bâtiment le plus mal en point au lieu de toujours la Centrale.
- **Quai** : le menu « Flottes › Véhicules » était écrasé à 6 px par la classe commune `.fil` de `styles.css` (la barre fine) ; il a sa propre classe. À bord, le nom d'un objet n'est plus coupé.
- **Raffinerie** : à la place de la photo, « Il en sort » : chaque minerai, déchet et perte, sa part et ses kg/h. L'entrée liste ce que l'Entrepôt a à raffiner, avec « Charger » (tout ce qui tient). Le message dit « À l'arrêt : rien n'est chargé », sans renvoyer à la « barre rapide » ni au « fonctionnement ». Le résumé des lignes suit l'ordre de la file.
- Le charbon et le pétrole chargés apparaissent dans la file de la page (ils y manquaient).

**D1417 · 21/12/2026 · Les Marines en bâtiments : Sac et Sol ou Air** (Preda, 21/12 : « oui, code les Marines selon l'architecture » ; `PLAN-STRUCTURE-BATIMENTS.md` § 6).
- Un seul châssis, **Marine Preda** (`predaciens`), et cinq Bâtiments-Unités : Armement, Structure, **Sac** (`uni_sac`), **Sol ou Air** (`uni_deplacement`), Expérience. Chacun reçoit des items (catégorie **Item-Terran-Unit**), qui font les chiffres de l'unité.
- **Bottes** : Preda-Sol, à pied, 15 km/h. **Réacteur dorsal** : Preda-Air, en vol, 40 km/h. Sans l'un ni l'autre, l'unité ne part pas. Un seul des deux, un seul sac.
- **Sac à dos** Gen I : 200 kg, Gen II : 350 kg ; améliorer le Sac l'agrandit. L'unité n'a plus de soute à elle.
- Elle sort nue de chez Defense Steel (4 200 TX et dix recrues). Bottes 150 TX, réacteur 1 650 TX, sacs 150 et 400 TX : un Marine équipé coûte ce qu'il coûtait (4 500 au sol, 6 000 en vol).
- À la base, son équipement se prend à l'Entrepôt et y retourne, depuis sa page ; en route, il vient de son sac.
- État v22 : les Marines d'avant reçoivent sac et bottes (ou réacteur, pour l'ancien châssis `preda_air`, retiré) et gardent leurs chiffres. Les escouades de l'État sont équipées d'office.
- Tests : marche ou vole selon l'équipement, équipement à la base, bases d'avant. Q-K328 close.

**D1418 · 21/12/2026 · Les drones retirés pour l'instant** (Preda, 21/12, réponse à Q-K321 et Q-K324 : « supprime les drones pour l'instant et tour radar »).
- Plus de drones chez CoyoTech, ni d'espionnage (page, route `/api/espionnage`, rapports, module `coyotech`). CoyoTech garde l'Atelier de véhicule, le Sonar et le Radar.
- Les drones qu'une base possède sont remboursés 250 TX pièce, à chaque lecture (un cargo parti avant peut encore en livrer).
- La page de la Tour de drones, déjà hors de la colonie (D1328), quitte le client.
- Le Radar de la colonie reste en place : Preda l'a demandé le 20/12 (D1333, D1337) et « tour radar » ne dit pas lequel ; question posée (Q-K332).

**D1419 · 21/12/2026 · Plus d'abonnement pendant la prise en main** (Preda, 21/12, réponse à Q-K287 : « l'abonnement est à retirer, le joueur pourra le prendre plus tard hors tuto, afin de lui apprendre à bien faire marcher la Centrale »).
- L'IA ne passe plus par la Régie ; elle conseille de garder le prêt de départ (1 500 TX) pour les pompes, chaudières et turbines. L'onglet Réseaux et l'abonnement s'ouvrent une fois libre.
- Le nouveau colon garde donc l'aide aux nouveaux (électricité et eau offertes jusqu'au palier, D875). S'abonner en fait toujours sortir (D1191).
- Les abonnements déjà pris pendant une prise en main courent jusqu'à leur fin.

**D1420 · 21/12/2026 · Hordes : périmètre réduit, attaque au contact, route coupée** (Preda, 21/12, réponses à Q-K301 et Q-K316).
- **Périmètre** trois fois moins large : au moins 500 m de rayon (1,5 km avant).
- **Contact** : une horde terrestre qui passe à moins de 200 m d'une flotte au sol, arrêtée ou en route, l'attaque avec 60 % de chances, tirées une seule fois par horde et par flotte. À côté de son chemin, même dans son périmètre, jamais ; en vol, jamais ; ni à la base, ni tout près de la couvée ou de la cible (ces combats existent déjà).
- **Couper sa route** : depuis la fiche d'une horde sur la carte, une flotte armée part l'attendre sur son chemin ; combat certain, hordes aériennes et essaimages compris. PROVISOIRE : ouvert à toutes les hordes, pas seulement aux essaimages.
- Les unités tuées manquent à la horde pour toute la planète (registre de l'État). Anéantie, elle disparaît ; un essaimage anéanti perd sa reine, et son site attend de nouveau trois jours.
- Une horde partie et passée pendant l'absence du colon n'est pas rejouée : seules comptent celles que sa base connaissait.
- Moteur `rencontres.rs`, action `intercepter_horde`, journal, rapport et replay, Wiki. Tests : `la_horde_attaque_ce_qui_est_sur_son_chemin`, `on_coupe_la_route_d_une_horde`, `un_essaimage_se_combat_en_route`.

**D1422 · 21/12/2026 · Guerre des drapeaux : une somme pour chaque planète** (Preda, 21/12, réponse à Q-D749 et Q-K109 : « on va pour l'instant donner des sommes en TX aux trois, puis on améliorera ça plus tard »).
- À la clôture (lundi soir), l'Imperium verse au Trésor public de chaque planète 10 000, 6 000 et 4 000 TX, de la première à la dernière. PROVISOIRE : un projet de région coûte de 10 000 à 260 000 TX.
- À égalité, les planètes se partagent les sommes de leurs rangs. Sans un seul drapeau dans la semaine, rien n'est versé.
- Versé une seule fois par semaine et par planète (migration 0080, table `gains_drapeaux`), à la première visite après la clôture.
- La page EDG montre les trois sommes et ce que la planète a reçu la dernière fois. Les ordres de manœuvre et les allocations restent une idée pour plus tard.

**D1423 · 21/12/2026 · La nouvelle place se choisit sur la carte** (Preda, 21/12, réponse à Q-K285 : « sur la carte »).
- L'écran du colon dont la colonie a été détruite montre la carte de sa planète : un point vert par place libre, les trois Métropoles nommées. Un clic donne le numéro de la place, sa Métropole, la distance et les deux gisements, avec « S'installer ici ». La liste disparaît.
- Deux boutons agrandissent la carte (deux et trois fois et demie), pour les petits écrans.

**D1424 · 21/12/2026 · Chaque véhicule a son stockage** (Preda, 21/12, réponse à Q-K294 : « chaque véhicule a son stockage, quand les véhicules sont réunis en flotte il n'y a pas de stockage commun, les nouveaux items reçus sont donnés à un vaisseau, et le mode équilibrer répartit temporairement les items dans plusieurs »).
- Ce qu'une flotte reçoit va dans un seul véhicule, celui qui a le plus de place ; dans un autre seulement s'il n'y tient pas. Ce qui part est pris à celui qui en a le plus. Même règle pour les liquides et les Cuves.
- Au Quai, on charge et on décharge le stockage du véhicule choisi, à sa contenance. Sur la page d'un véhicule, un objet se passe à un autre véhicule de la flotte, à l'arrêt (action `passer_stock`).
- Un véhicule plein ralentit la flotte. « Équilibrer le chargement » partage le poids en route pour que le plus lent aille le plus vite possible, sans changer ce qui est à chacun ; il lève aussi le blocage d'un véhicule surchargé si les autres ont la place.
- Une unité tuée (Marine) perd ce qu'elle portait.
- PROVISOIRE (Q-K331) : munitions et carburant servent à toute la flotte, quel que soit le véhicule qui les porte.
- `Flotte.soute` reste la somme exacte des stockages (`portage.rs`) : les flottes d'avant se rangent seules, sans migration.

**D1425 · 21/12/2026 · « Équilibrer le chargement » enclenché de base, avec munitions et carburant** (Preda, 21/12, réponse à Q-K331 : « les munitions et carburant peuvent être stockés dans un véhicule et être répartis à toute la flotte comme pour les items quand le bouton est enclenché ; il est enclenché de base »).
- Enclenché : le poids se partage en route, et les munitions et le carburant d'un seul véhicule servent à toute la flotte.
- Coupé : chacun tire et roule avec les siens. La flotte s'arrête avec le premier à sec ; le carburant reçu remplit les Cuves à parts égales, dans la place de chacune.
- Les flottes déjà formées passent en mode enclenché (état version 23). `portage.rs` (`Reserve`, `carburant_a_bord`).
- Q-K332 close : le Radar reste (« la Tour radar propre à la logistique »).

**D1426 · 21/12/2026 · Ce que laissent les combats** (Preda, 21/12, réponse à Q-K314 : « une horde tuée laisse de la biomasse ; une flotte qui attaque notre colonie et qui subit des dégâts donne des débris métalliques à la base »).
- Biomasse : 0,5 à 15 kg par bête tuée selon sa classe, dans la soute de la flotte victorieuse (horde croisée ou interceptée) ou à l'Entrepôt (horde devant la base).
- Débris : 7 % de fer et 3 % de cuivre de la masse d'un véhicule pour 100 % d'état perdu, à l'Entrepôt de la base raidée. Une unité à pied n'en laisse pas.
- Ce qui ne tient pas dans la place libre est perdu. Rien pendant la prise en main. Journal, rapport de combat, Wiki. `restes.rs`.

**D1427 · 21/12/2026 · Travaux des projets de région, civisme des plaques** (valeurs décidées le 21/12, Q-K273, Q-K260, Q-K264).
- Un projet de région financé passe par 24 h réelles de travaux ; son niveau compte à leur fin, et on ne le finance plus d'ici là. Un péage qui tombe pendant les travaux va au Trésor. Les chantiers de toute la planète (repousser les vers) agissent tout de suite.
- Migration 0081 : colonne `travaux_fin` et vue `chantiers_a_jour`, que tout le serveur lit.
- Les plaques données à une infrastructure, ou posées par les Réparateurs d'un colon, valent 48 points de civisme les cent, comme au front ; pour les plaques posées, au retour de la flotte.

**D1429 · 21/12/2026 · Ergonomie : réponses de Preda à l'audit** (`AUDIT-ERGONOMIE.md`, partie 8 ; rien n'est codé).
- Q-ERG1 : le résumé « Pendant ton absence » se met en tête de l'avant-poste.
- Q-ERG2 : pas d'aide écrite pour le joueur, « il découvre seul » (le Wiki reste réservé, D1325).
- Q-ERG3 : sur un écran de moins de 1 600 px, le visiophone s'ouvre par-dessus l'écran, « pour éviter de déformer la page ».
- Q-ERG4 : les points à régler de la base s'affichent dans « À faire » seulement ; le visiophone garde les flottes et les attaques (précise D1152).
- Q-ERG5 (« à toi de voir si c'est mieux ») : oui, les onglets des bâtiments aussi au téléphone, à essayer d'abord sur la Centrale et l'Assembleuse.

**D1428 · 21/12/2026 · Les rations nourrissent les Marines** (Preda, 21/12, réponse à Q-CUI14 : « les rations doivent être le consommable des units, sans quoi leur barre d'état diminue et sont donc moins efficaces en combat »).
- Une escouade mange une ration toutes les 24 h réelles. Arrêtée à la base, elle la prend à l'Entrepôt ; ailleurs, dans sa flotte (dans son seul sac si « Équilibrer le chargement » est coupé). S'il n'y en a pas assez, elles se partagent, une à la fois.
- Sans ration : 2 points d'état de moins par heure, et ses tirs perdent autant en puissance. Nourrie de nouveau, elle regagne 4 points par heure de ce que la faim lui a pris.
- PROVISOIRE (Q-K333) : la faim ne tue pas, elle s'arrête à 25 % d'état ; une absence de quelques jours ne coûte pas ses Marines au joueur.
- PROVISOIRE : Defense Steel vend la ration 20 TX (5 kg), en attendant la Cuisine des Workers (maquette v5.4, pas validée).
- Rangée au Spatioport ou pendant la prise en main, une escouade ne mange pas. Les escouades de l'État ne mangent pas encore.
- `rations.rs`, champ `Vaisseau.repas`, journal `affamees`, conseil de l'Aide de camp, jauge « Rations » sur la page du Marine, Wiki.

**D1431 · 21/12/2026 · Les rations, carburant des unités** (Preda, 21/12 : « on va plutôt utiliser les rations comme carburant pour les units, ça sera plus facile à comprendre pour les joueurs » ; remplace les repas de D1428).
- En marche, une escouade consomme une ration tous les 50 km. Sans ration, elle avance quand même : à 50 % de sa vitesse, en perdant 1 point d'état par km ; à 25 % d'état, à 25 % de sa vitesse, sans plus rien perdre. Dans une flotte qui vole, elle ne marche pas. Les rations sont celles de la flotte (de son seul sac si « Équilibrer le chargement » est coupé). Un trajet a donc jusqu'à trois allures et plus : `Trajet.elans`, lu par le moteur et par la carte.
- Son allure dépend de ses rations, plus de ses dégâts. Ses tirs suivent son état (jamais sous 25 %). À 100 % de dégâts, elle meurt (D1115) : la marche ne tue pas.
- Arrêtée, ses dégâts baissent de 1 point par heure réelle ; de 6 avec des rations (une ration rend 20 points) ; de 12, sans ration, à la colonie, au Spatioport et près d'un Superviseur, d'une Métropole, de la Capitale, de l'Iris ou d'un bastion debout. En marche, elle ne guérit pas.
- « Les units doivent avoir le même fonctionnement, qu'elles soient gérées par l'État, etc. » : les escouades des villes et des bastions gardent leurs blessures d'un combat à l'autre (moyenne des survivantes, `gestion.blesses`), tirent selon leur état et guérissent de 12 points par heure. Elles se déplacent en train : elles ne consomment pas de ration.
- Chiffres provisoires, décidés par Claude (`[unites.repas]`). Q-K333 fermée.

**D1430 · 21/12/2026 · Trois pannes : EDG, ralenti d'une ruche, prise en main bloquée** (Preda, 21/12 : « Corrige les deux pannes » ; la troisième, trouvée en rejouant la prise en main). Codé.
- EDG : toute base lue par le serveur est mise à la version du jeu (`lire_etat`), et un bâtiment retiré ne compte plus aux points. Une ancienne Tour de drones n'arrête plus la page.
- Ralenti : il dessine les Aiguillons et les Sporuleurs. La démonstration ne se montre jamais dans le jeu ; un combat illisible le dit. ✕ et [Échap] ferment toujours.
- Prise en main : depuis D1424, charger les pièces dans le Fox ne faisait plus avancer l'étape 26. Tout nouveau joueur y restait. Corrigé ; une base déjà bloquée repart à sa prochaine lecture.

**D1432 · 21/12/2026 · L'audit d'ergonomie codé** (Preda, 21/12 : « si oui code toute la liste »). Détail et restes : `AUDIT-ERGONOMIE.md`, partie 9.
- Visiophone : replié, une bande au bord droit que la page ne touche plus (sauf sur les cartes : un onglet). Sous 1 600 px, il commence replié.
- Téléphone : la rangée des lieux sur toutes les pages, « Lieu » retiré de la barre du bas (Q-MOB2), Retour ferme d'abord le panneau ouvert, onglets des bâtiments (Q-ERG5), montages d'exemple de la Façonneuse (Q-MOB1), 12 px et 44 px au moins.
- « Pendant ton absence » en tête de l'avant-poste (Q-ERG1), « À faire » trié par urgence avec le geste sur place (Q-ERG4).
- PROVISOIRE, valeurs de Claude : l'avis d'attaque d'une ruche joue 40 combats à blanc avec les règles du moteur ; « Favorable » dès 70 % de victoires, « Perdu d'avance » sous 10 % avec au moins 50 % de défaites. Une flotte est « presque détruite » sous 10 % d'état (affichage seul).
- Le largage de la capsule et la réinstallation d'une colonie, sans retour possible, se confirment en un second clic.

**D1433 · 21/12/2026 · La Cuisine des rations dans le jeu** (Preda, 21/12 : « Oui, code-la », maquette v5.4 de l'atelier). Codé.
- **Bâtiment « Cuisine »**, 22ᵉ de la colonie : kit chez Agency pour les Workers (5 000 TX, 4 MW). Une ligne, puis une de plus tous les 10 niveaux ; toutes tournent ensemble, au régime du courant. Onglets : Fonctionnement, une page par ligne, Livre de recettes, Stockage, Niveau.
- **Plan de travail**, plein écran, fidèle à la maquette : garde-manger et machines, entrées, carnet, goûter, sauvegarder, produire par fournées. Les codes cachés des denrées restent au serveur : le navigateur ne reçoit que ce que le joueur a goûté.
- **Livre à versions** : chaque montage qui réussit est gardé avec ses étoiles (Productivité, Consommation) et se pose sur une ligne en un clic.
- **Six rations, qui sont des carburants de Marines** (D1431) : 200 à 300 km par ration, 260 à 390 avec de l'huile, contre 50 pour celle de Defense Steel. Une flotte mange d'abord les moins nourrissantes ; au repos, un plat rend de l'état en proportion de ses km.
- **Denrées** (Q-CUI17, 18) : celles de saison s'achètent par flotte aux fermes hydroponiques existantes, et périssent à l'Entrepôt (compost), pas en soute ; protéine, gel, eau et huile chez Agency. **Machines** à l'Enseigne ou au Constructeur ; le Couteau est fourni.
- Journal : rations prêtes, denrées périmées. Les rations ne se revendent pas : la Cuisine ne fait pas de TX. Le simulateur n'a donc pas de geste de plus (ses joueurs n'ont pas de Marines).
- PROVISOIRE, valeurs de Claude : prix, MW, temps, km, niveaux de découverte (0, 10, 15, 20), recettes du Constructeur, effets des machines de la maquette (Q-CUI1, 2, 15), fermes et saisons de chaque denrée.

**D1434 · 21/12/2026 · Le signal d'un nouveau message du tchat** (Preda, 21/12 : « une alerte sonore ou un petit point dans la favicon »). Codé.
- Un message d'un autre colon (planète ou ligue) met un point rouge sur l'icône de l'onglet et le nombre de messages devant son titre, compte au badge du Canal Radio, et joue le son « message », même onglet caché. Ouvrir le Canal Radio vaut lecture.
- Le jeu relit le tchat toutes les 45 s. Le volume du son est celui des effets.
- Réuni avec D1432 : une seule lecture du tchat, un seul compte par fréquence. Un colon que le joueur fait taire ne sonne pas et ne se signale pas.

**D1435 · 21/12/2026 · Retours de Preda : bar fermé, munitions du Périmètre, carburant livré, abonnements au grade, un cercle, plus d'huile.** Codé.
- **Enseigne fermée** (« je peux accéder au Tiki Bar alors qu'il est fermé ») : le menu rapide, l'annuaire et l'adresse n'y mènent plus ; l'adresse (et l'appli du smartphone) ouvre la Métropole avec « Tiki Bar est fermé. Ouvre dans … ». Un joueur dedans à l'heure de fermeture en sort. Même genre, corrigé : la sous-page Composants d'une Métropole s'ouvrait par son adresse pendant la prise en main. Vérifié sans défaut : Capitale, bâtiments absents, flottes, admin, Gouvernement, marché noir, couvées.
- **Munitions au Périmètre** (« le Périmètre devrait avoir un stockage pour ces tourelles ») : ses tourelles ne tirent que les munitions de son stockage ; celles de l'Entrepôt ne servent plus. Un bouton charge d'un coup ce que l'Entrepôt a pour les tourelles posées, la place partagée entre les familles ; la barre rapide aussi, à la quantité voulue. « À faire » prévient quand il en manque. Les bases existantes ont leurs munitions déplacées à la première lecture ; celles de la prise en main arrivent au Périmètre.
- **Livraisons** (« la livraison doit mettre le carburant dans le stockage de la colonie, c'est au joueur de ravitailler sa Centrale ») : remplace D553 et D1307. Tout combustible livré ou déchargé va à l'Entrepôt ou à la Cuve, le plein de LePlein compris ; LePlein compte la Centrale et la réserve avant de recommander. Le module de ravitaillement d'une ligne reste le moyen de l'automatiser. Prise en main inchangée.
- **Abonnements au grade Major** (« à un certain grade, pour ne pas perdre le joueur avec trop d'options au début ») : LePlein, contrat de transport, Régie des réseaux, lignes des Logisticiens. Cachés avant, refusés par le serveur. Les gardes d'Open Security restent ouverts : ils sont l'un des trois préparatifs de la première horde (D1366). Ce qui court se renouvelle. La Régie s'ouvre aussi dès que la Capitale annonce la fin de son aide, sinon le colon se retrouverait sans réseau. PROVISOIRE : Major, le seul grade qui existe (Q-K220).
- **Un seul cercle par flotte** sur la carte : sa zone radar ; celui du cartographe (D633) est retiré.
- **Huile retirée** de la Cuisine, avec les rations « supérieures ». L'huile en stock est remboursée (10 TX), les rations supérieures redeviennent des rations.
- **Relu à cette occasion** : une unité est aussi soignée près d'une infrastructure de la carte (oubli de D1431) ; le wiki technique n'est plus envoyé aux navigateurs des joueurs.

**D1436 · 21/12/2026 · Quatre restes de l'audit d'ergonomie** (Preda, 21/12 : « Code les quatre points »). Codé.
- **Faits d'armes** (N16) : le moteur compte les raids menés, les victoires, les interceptions et les vagues repoussées. Une base d'avant reprend ce que son journal raconte encore. La démonstration de la prise en main ne compte pas.
- **Livrer un bastion** (N17) : le carburant est au Réservoir, pas en soute ; l'écran montre les deux. La flotte livrait aussi le carburant de son retour et restait à sec au front : elle en garde 40 kg par véhicule. PROVISOIRE, valeur de Claude.
- **Réglages avec le compte** : taille du texte, conseils, volumes, favoris et colons tus. La qualité de la carte et le visiophone replié restent sur l'appareil.
- **Inscription** (N15) : si la place restante ne se lit pas, la page le dit et propose « Réessayer ».

**D1437 · 21/12/2026 · La suite des restes de l'audit d'ergonomie** (Preda, 21/12 : « poursuis en attendant, on enverra après »). Codé.
- **La prochaine vague** (Z17) : dès qu'elle est annoncée, le Périmètre dit la chance de la repousser et ce que la base perdrait, et propose Open Security si elle passe sous 70 %. Open Security dit ce que chaque contrat change à ces chances. Le moteur joue le combat 40 fois à blanc, avec ce qui défendra encore la base à l'arrivée : des chances, pas l'issue.
- **L'eau de la Régie** (A11) : la page des Réseaux dit combien d'eau prennent les chaudières, ce qui manque aux pompes et ce que l'abonnement en couvre.
- **Les Chantiers au téléphone** : une ligne par chantier, qu'un toucher déplie ; 4 écrans au lieu de 12. Les titres des familles, cachés par une erreur de mise en page, se voient de nouveau.
- **La Façonneuse sur petit écran** (B-FAC2) : la planche réduite agrandit ses textes ; sur un écran presque carré (1024 × 768), la fiche du produit devient un volet et le plateau prend sa place.

**D1438 · 21/12/2026 · Soute : ramasser en surcharge, jeter ce qu'on veut ; Capitale et Métropole en bas de la colonne.** Codé.
- **Ramasser plein** (« je dois pouvoir ramasser en soute même si je suis plein, cela passera mon stockage en surcharge et donc baissera mon état, et donc me fera déplacer moins vite ») : butins, points d'intérêt et caisses de mission se ramassent jusqu'à 100 % de plus que la soute (`surcharge_soute_pct`). La surcharge coûte 10 points d'état par tranche de 10 % en trop, comme un bâtiment, et autant de vitesse ; la flotte garde au moins 25 % de sa vitesse (`surcharge_plancher_pct`, PROVISOIRE).
- **Une seule règle** : au Quai aussi, une flotte surchargée va moins vite, elle n'est plus immobilisée (remplace D1197, Q-K296 et D1318).
- Le Réservoir ne déborde jamais : du liquide ramassé, ce qui ne tient pas est perdu ; il ne bloque plus le reste du butin.
- **Jeter** (« cliquer sur les items dans mon stockage pour décider de quoi jeter et en combien de quantité ») : un clic sur un objet de la soute, de la flotte ou d'un véhicule, ouvre sa fiche dans le visiophone, avec « Jeter » et la quantité. L'objet est perdu. Jamais les humains, les survivants ni l'équipage ; les déchets seulement loin de la base et des villes (D640). Action `JeterObjet`.
- **Page de la flotte** : « Ramasser en soute » et tous les gestes sur place sont dans la carte « À l'arrêt », au-dessus des équipements.
- **Colonne de gauche** : État, Métropole et Capitale reviennent en bas (défait ce point de D1432).
- Tests `pleine_elle_ramasse_puis_on_jette`, `une_flotte_surchargee_va_moins_vite` ; Wiki.

**D1439 · 21/12/2026 · Un Quai obligatoire dans les Bâtiments-Véhicule, Terran et Zerg** (Preda, 21/12 : « il faut un quai obligatoire pour le Bâtiments-Véhicule-Terran & Bâtiments-Véhicule-Zerg »). Codé.
- Le **Quai** (`veh_quai`) est un Bâtiment-Véhicule indispensable, comme la Navigation et le Générateur : le véhicule charge et décharge par lui ; sans lui, il ne part pas.
- Il n'a pas de stockage, ne prend ni MW ni CPU et ne s'améliore pas. AstroCasse le vend 200 TX (40 kg) ; la Navigation et le Générateur passent de 600 à 500 TX et de 120 à 100 kg : un véhicule complet garde son prix et son poids, et l'équilibre des classes ne bouge pas. PROVISOIRE (Q-K335).
- Un véhicule livré monté l'a déjà, la carcasse du Fox retrouvée pendant la prise en main aussi (aucun geste de plus). Acheté nu, il lui en faut un.
- Bases d'avant : chaque véhicule en reçoit un, monté ; ceux rangés à l'Entrepôt aussi, à côté d'eux (état version 25).
- **Zerg** : la règle est la même, mais le jeu n'a pas encore de véhicule zerg à châssis (D1407) ; elle s'appliquera quand il y en aura un.
- Image : celle du Quai de la colonie. Test `les_vehicules_d_avant_recoivent_leur_quai` ; Wiki.

**D1441 · 21/12/2026 · Ergonomie : les derniers points faisables sans choix de jeu** (Preda, 21/12 : « poursuit »). Codé.
- **Entrepôt au téléphone** : trois objets par rangée, les filtres sur une seule rangée qui glisse ; moins de 2 écrans au lieu de 2,7 pour 20 objets.
- **Chaudières au téléphone** : un combustible par ligne ; ceux qu'on n'a nulle part tiennent en une phrase. 2,8 écrans au lieu de 3,4.
- **Façonneuse** : les légendes dessinées dans les croquis grandissent aussi sur une planche réduite.
- **Envoyer ses Réparateurs** (O3) : dans « À décider » du Gouvernement et au Chantier d'une structure d'État abîmée, un bouton ouvre la carte sur ce lieu, avec sa flotte de Réparateurs déjà choisie. Absent si elle est en route, ou si l'Essaim tient la structure. Aucune règle ne change.

**D1440 · 21/12/2026 · Visiophone en colonne sur grand écran, « À l’arrêt » sous la fiche** (Preda, 21/12 : « le visiophone sur les grosse resolution peut prendre toute la colonne lateral », « la categorie "a l’arret..." devrai etre sous la fiche »). Codé.
- À partir de 1600 px de large, le visiophone ouvert occupe toute la colonne de droite (340 px, pleine hauteur) et la page se serre à côté ; fermé, il garde ses boutons. Pas sur les cartes, qui restent plein écran. Sous 1600 px, rien ne change.
- Page d’un véhicule : la carte « À l’arrêt · G54 / H26 » (destinations, ramassage en soute) passe sous la fiche, au-dessus d’« Équipements ».

**D1443 · 21/12/2026 · Les descriptions d’objets manquantes** (Preda, 21/12 : « il faudrai faire les description d’objet manquante »). Codé.
- Chaque objet du catalogue a sa description (249 textes), lue par la fiche de l’objet, celle d’un équipement de véhicule et le Wiki. Une génération sans texte propre prend celui de sa famille ; une coulée et un plan, le texte commun de leur sorte.

**D1442 · 21/12/2026 · Le Wiki technique restructuré** (Preda, 21/12 : « le structurer et voir si il contient bien toute les informations, enlever ce qui ne sert a rien il n’es pas a destination des joueurs »). Codé.
- 13 chapitres (Repères, Colonie, Production, Véhicules et flottes, Combat, Métropoles et commerce, Ligues et trains, Politique et justice, État terran et front, Essaim, Carte et dangers, Objets, Technique), un seul affiché à la fois ; sommaire à gauche, qui reste en vue ; un sujet = un article court, ses numéros de décision à côté du titre.
- La recherche lit tous les chapitres et ne garde que les articles et les lignes de tableau qui contiennent le texte.
- Retiré : modes d’emploi des écrans, histoire des règles, doublons. Corrigé : tableau des familles, Spatioport et Atelier, radars de région.
- Ajouté : ligues, compagnies, contrats d’Open Security, lois, chantiers, dangers, inspection et casier, camp de marché noir, équipiers, nappes, variables du serveur (jamais leurs valeurs), et toutes les valeurs du catalogue en arbre, avec la recherche.
**D1444 · 21/12/2026 · Sept points de l'audit d'ergonomie, et les favoris comme avant** (Preda, 21/12 : « Code les sept points » ; « le système de favoris dans le header je préférerais l'ancien »). Codé.
- **Favoris** : la barre d'adresse reprend la place des ressources quand on touche le globe, l'étoile est de nouveau dedans (défait ce point de D1432). Ils suivent toujours le compte (D1436).
- **Garnison d'un bastion tombé** (D4) : elle meurt avec lui, la page dit 0 escouade ; rebâti, il en attend de nouvelles de la Capitale. La règle existait à la reprise (D1159), elle vaut maintenant dès la chute.
- **Agency vend les pompes, chaudières et turbines Gen I** (Z19), aux mêmes prix ; leurs plans de Gen II suivent. Revient sur D1128 et D1145 pour ces trois objets seulement ; elle ne reprend toujours rien. Le Bazar garde les outils et les modules.
- **Dossier public d'un colon** : nom, grade, ligue, faits d'armes, rien d'autre ne sort du serveur. Depuis la radio (toucher un nom) et les Classements.
- **Signaler un message** (R5) : à la radio, deux touchers. Le serveur recopie lui-même le texte ; on ne signale que ce qu'on a pu lire. La liste est dans `/admin`, onglet Signalements ; « Classer » la vide, sans sanction. Gardé 90 jours.
- **Alertes jeu fermé** (Q-MOB3) : une attaque annoncée (horde, ou pillard repéré), une flotte arrivée ; coupées au départ, réglées appareil par appareil dans les Réglages, coupées à la déconnexion et pendant la prise en main. L'envoi passe par le service du navigateur (Google, Apple, Mozilla, Microsoft) et ne porte aucun texte : l'appareil demande ensuite au serveur quoi dire. Sur iPhone, le jeu doit être ajouté à l'écran d'accueil.
- **Bâtiments du camp de marché noir** (O17) : la ligne vide avait déjà disparu avec D1432 ; rien à faire de plus.
- **Images manquantes** (Z11) : 29 propositions libres dans `docs/IMAGES-PROPOSEES.md` ; rien de téléchargé, en attente de l'accord de Preda.
- **À savoir** : `/admin` n'existe pas en production ; avant l'ouverture, il faudra un accès de modération.
- Tests `dossier_public_et_signalement`, `alertes_sur_l_appareil`, `seulement_les_services_des_navigateurs`, `la_signature_se_verifie`, `un_panier_en_un_cargo` ; Wiki.

**D1445 · 21/12/2026 · Mise en scène du combat : décor jusqu'aux bords, base d'un seul bloc, bouclier devant** (Preda, 21/12 : « qu'on ne voie pas la fin du décor sur les côtés, que le décor prenne toute la place à gauche, droite et bas (pas le haut) » ; « la structure et les tourelles ne font qu'un et ne doivent pas être dissociées, seul le bouclier peut être dissocié de la base et est visé en premier »). Codé.
- **Décor** : plus de plateau ovale. Le terrain du combat se fond dans la vraie carte autour de lui (`outils/decors-larges.json`, refait par `node outils/decor-replay.mjs --larges`), jusqu'aux bords gauche, droit et bas ; au loin, le sol s'arrondit et fait l'horizon, le ciel reste en haut. Vaut pour tous les replays (ruche, horde, raid, interception).
- **Base** : une seule ligne « Base », une seule santé pour les tourelles, les murs et les bâtiments ; ils tombent ensemble. Le bilan du rapport n'a plus de ligne « Tourelles » à part.
- **Bouclier** : sa ligne et son dôme, seulement s'il était allumé et chargé. Les coups s'écrasent sur lui tant qu'il tient, puis il éclate et la base commence à perdre. C'est déjà le compte du moteur (D974) ; le compte rendu garde maintenant ses PV du début (`bouclier` dans `Defense` et `IssueRaid`). Un combat plus ancien ne le montre que s'il est tombé.
- **La règle du combat ne change pas** : dans le calcul, les tourelles ont encore leur propre santé, et une tourelle à 0 % se tait (Q-K336).
- Téléphone debout : la scène est un peu plus large, la base et l'assaillant y tiennent en entier.

**D1446 · 21/12/2026 · Radar des flottes plus large, une monnaie au nom propre par planète** (Preda, 21/12 : « le diamètre du radar n'est pas très grand » ; « tu ajoutes la première lettre de la planète et tu mets un x ensuite »). Codé.
- **Radar** : la détection de chaque véhicule est triplée (de 60 à 180 u, soit 6 à 18 km ; doublée avec un radar de bord). Les deux stations gardent 30 km.
- **Monnaies** : Tx (Teide), Ax (Aliare), Cx (Celean), Jx (Jadème), Vx (Veyra), Ox (Ossane), Mx (Méride), Nx (Naesepe) et Hx (Thalys, le T étant à Teide). Le Px reste la référence. Tous les écrans montrent la monnaie de la base du joueur ; les textes s'écrivent toujours avec « TX », remplacé à l'ouverture (`planete-textes.ts`). Répond à Q-K185.

**D1447 · 21/12/2026 · L’assurance des prêts de Traders** (Preda, 21/12 : « fais-le »). Codé.
- **Prime** : 2 % du prêt (`assurance_pct`, PROVISOIRE), payée par le Trader avec son offre, rendue s'il la retire, versée au Trésor quand le prêt est pris.
- **Emprunteur inactif** (colonie abandonnée, 7 jours, ou détruite pendant son absence) : le Trésor rend au Trader le capital qui manque, sans l'intérêt, dans la limite de sa caisse (le reste aux gestes suivants).
- **La dette reste** : ce que l'emprunteur rembourse à son retour va d'abord au Trésor. Sans cela, deux comptes pourraient fabriquer de l'argent.
- Un emprunteur dont le compte est supprimé n'est pas couvert : son prêt disparaît avec sa base. Corrigé au passage : un remboursement à la main n’arrivait au prêteur qu’au geste suivant de l’emprunteur. Test `un_trader_prete_et_touche_les_remboursements` ; migration 0084. Répond à Q-K183.

**D1448 · 21/12/2026 · Rapports de combat : nouveau ou lu, et ce qu’on a gagné** (Preda, 21/12). Codé.
- **Nouveau** : un rapport pas encore ouvert s'annonce dans le visiophone, sur toutes les pages, avec son issue et ses gains ; l'onglet replié en porte le compte. L'ouvrir le marque comme lu, sur tous les appareils du compte (réglages, D1436) ; « Tout marquer comme lu » aussi.
- **Tous les rapports gardés** (les cinq derniers) : dans l'historique, et au bas de chaque rapport.
- **Gains** en tête du rapport : biomasse, débris, pillage, minerai repris, prime ; en rouge, ce qu'un pillard a pris.

**D1449 · 21/12/2026 · Les spots de Savanah** (Preda, 21/12 : « voir s'il n'y a pas un bug avec Savanah »). Codé.
- **Cause** : elle ne tentait sa chance que tous les 30 km ; une sortie plus courte ne pouvait rien donner, et cinq trouvailles l'épuisaient.
- **Maintenant** : un essai tous les 10 km (35 % chacun), 10 points de fatigue par trouvaille, 12 spots gardés. Mesuré : 58 % des sorties de 20 km donnent un spot, 96 % de celles de 60 km. Test `une_sortie_courte_donne_souvent_un_spot`.
- Elle doit toujours être au poste de Navigation, compétence allumée.

**D1450 · 21/12/2026 · La Cuve indispensable, et décharger même en surcharge** (Preda, 21/12). Codé.
- **Cuve** : Bâtiment-Véhicule indispensable, comme le Quai. Montée d'usine, offerte aux véhicules existants (état version 26) ; sans elle, pas de départ. Le carburant est dedans et s'y brûle ; sa contenance suit le châssis et son niveau (celle qu'avait le réservoir de bord). Plus légère et moins chère (40 kg, 200 TX), puisqu'elle ne s'ajoute plus en option.
- **Décharger ne vide pas le carburant.**
- **Entrepôt plein** : une flotte décharge toujours ; il passe en surcharge, son état et celui de la colonie baissent. Les achats et les livraisons attendent encore de la place.
- Tests `on_decharge_meme_quand_l_entrepot_deborde`, `la_cuve_porte_le_carburant`, `les_vehicules_d_avant_recoivent_leur_cuve`.

**D1451 · 21/12/2026 · Images des objets qui n’en ont pas** (Preda, 21/12 : « trouve-en »). Codé.
- Débris, minerai chargé, roche brute et profonde, champignons, recrues, habitants et stations prennent une photo du même sujet déjà dans le jeu.
- 36 images libres proposées, téléchargées avec l'accord de Preda : 33 sont dans le jeu, sources et licences dans `docs/IMAGES.md`. Écartées après les avoir vues : locomotive (marque et drapeau), calcaire (papier écrit), sonar (il avait déjà une illustration).
- Armes, armures, expérience, blindages, plans, coulées, modules, Bourse et Labo reprennent une image du jeu. Un plan a l'image de ce qu'il apprend à fabriquer.
- Restent dessinés, exprès : les pièces et machines des lignes, et les machines de la Cuisine (leur nom sur la tuile les distingue mieux qu'une photo). Sans photo : calcaire, protéine de synthèse, gel nutritif.

**D1452 · 21/12/2026 · Cinq situations jouées jusqu'au bout** (Preda, 21/12 : un raid complet, l'interception d'un pillard, une escale, un vote ouvert, la livraison d'un besoin de la Capitale). Jouées sur le serveur d'essai, avec deux colons d'essai et l'horloge avancée, sur PC et en taille téléphone. Ce qui gênait est corrigé :
- **Panne : « Sauter vers {ville} » ne partait jamais** (« Une erreur est survenue »), depuis D1432 : la ville s'effaçait avant l'envoi. Personne ne pouvait sauter vers une autre planète par l'interface.
- **Pillard repéré** : l'Aide de camp prévient maintenant sur toutes les pages quand il vise la base ou repart avec le minerai, avec « Voir le pillard » ; il fallait avoir la carte Planète ouverte.
- **Fiche du pillard** : l'heure de la rencontre avant de cliquer, ou « ne peut plus le rattraper » à la place du bouton ; avant, elle donnait un temps de trajet puis refusait. La prime dit sa condition : la flotte doit rester debout (la règle ne change pas). Un pillard qui rentre chargé n'est plus « en route pour raider ».
- **Journal** : quand le pillard et l'intercepteur tombent tous les deux, il dit que le raid est évité.
- **Carte d'une autre planète** : les colonies à raider sont cerclées de rouge et nommées dans le bandeau ; la durée de la route est sur le bouton « Raider ». Une colonie raidée il y a peu dit quand on pourra y revenir (abri « recente » de `/api/colonies`), au lieu de refuser après le clic.
- **Page Flotte** : en saut, en escale ou en raid, la section « Saut » passe juste sous l'état, au lieu du bas de la page. Elle dit ce qu'a donné le dernier raid, ce que le Sellr prend et ce qu'il paie (les munitions restent à bord), et qu'une part rembourse le prêt. Au téléphone, ses boutons ne sortent plus du cadre. Plus de conseil « à sec » pendant un saut.
- **Besoins de la Capitale** : une prime nulle ne s'écrit plus ; la valeur totale se voit même s'il manque des objets ; un besoin plus lourd que l'Entrepôt le dit.
- **Parlement** : « Changer » amène la loi à l'écran.
- **Textes** : « de {nom} » s'élide partout devant une voyelle (« d'Aliare »).
- **Pas vu** : un vrai téléphone. Le repérage du pillard était forcé pour l'essai (`REPERAGE_PCT=100`).

**D1453 · 21/12/2026 · Replay de combat en volume** (Preda, 21/12 : « il faudrait que tu améliores la qualité graphique »). Codé.
- Sol, ciel et unités en 3D éclairée (WebGL2) : soleil rasant, ombres portées, matières, brume, fumée en volutes, étincelles, tirs lumineux (`outils/replay-rendu.js`, posé dans le replay par `outils/replay-combat.mjs`).
- Petites configurations : la finesse baisse d'elle-même si l'image traîne, puis le replay revient au dessin en points d'avant ; pareil sans carte graphique (`?points` le force). Mesuré : 9 à 10 ms par image en 2706 × 1372 sur une RTX 2080 Super, grosse bataille comprise. Pas mesuré sur un petit PC ni sur un vrai téléphone.

**D1454 · 21/12/2026 · La base et ses tourelles, une seule santé dans le calcul aussi** (Preda, 21/12 : « oui » à Q-K336). Codé.
- Chaque tourelle (posée ou louée) ajoute 8 à la santé de la colonie (`pv_tourelle` ; la colonie seule : 18 à 120) et tire tant que la base tient. On ne vise plus une tourelle à part. Vaut pour les hordes et les raids ; bastions, couvées et villes ne changent pas.
- Le bouclier est dans l'échange, devant la base : une base presque à terre ne tombe plus derrière un bouclier chargé.
- **Hordes** : la plus grande que la base tient se mesure à 2 points de dégâts (`degats_geres_pct`, 5 avant). Sans cela elles doublaient et ôtaient 5 % à chaque passage. Mesuré sur 20 hordes par cas : base défendue, 20 sur 20 repoussées, 0,4 à 1,5 % perdus par horde (0 à 1 % avant) ; force 4 à 7 pour une base développée (4 à 9 avant), 0,4 à 1,6 pour une base neuve (2 à 4 avant).
- **Première horde** : 6 unités de chaque sorte (8 et 2 avant). Sans préparatif elle passe 4 fois sur 5 ; une tourelle louée ou une patrouille la repousse 9 fois sur 10.
- **Raids** : 2 véhicules contre 2 tourelles, 53 % d'état perdu (57 avant) ; 3 contre 4, 66 % (80 avant) ; 5 contre 4, toujours 100 %.
- PROVISOIRE : ces chiffres.

**D1455 · 21/12/2026 · Des lots d'unités, et la base de la vue Surface dans le replay** (Preda, 21/12 : « il faut qu'une unité représente un lot d'unités […] (un Grouillant, tu le représentes avec 5 à 10 unités) », « que la base utilise le modèle qu'on a créé pour la vue Surface ainsi que son bouclier »). Codé.
- **Lots** : une unité du calcul est montrée par un groupe : Grouillant 8, garde 6, Cracheur 5, véhicule 3, Béhémoth 2. Le groupe perd ses membres un à un avec la santé de l'unité, et tire à plusieurs. Au-delà de 230 à l'écran, les groupes se resserrent. Le calcul ne change pas.
- **Base** : la colonie à dôme v17, rendue sous l'angle du replay (`node outils/colonie-replay.mjs` → `client/public/combat/colonie_*.webp`, 235 Ko en tout) ; neuve, attaquée puis détruite selon sa santé, son anneau à la couleur du camp.
- **Bouclier** : le v6, le même programme que là-bas, joué en direct : il vire du bleu au rose et se fissure avec l'usure, s'allume aux points d'impact, puis éclate.

**D1456 · 21/12/2026 · Une image et un rôle pour chaque objet** (Preda, 21/12 : « ajoute les images et descriptions manquantes »). Codé.
- 56 images libres de plus (Unsplash, `docs/IMAGES.md`) : pièces et machines des lignes, machines de la Cuisine, calcaire, protéine, gel nutritif, train, modules, blindages, ration, bottes. Aucun objet du jeu n'est plus sans image.
- Chaque objet dit à quoi il sert, sous sa phrase d'humour : sur sa fiche (Entrepôt, soute, véhicule, module) et dans le Wiki. `usageObjet` prend le texte de l'objet, sinon celui de sa famille (plans, armes, armures…), sinon celui de sa catégorie.
- « Sert à fabriquer : … » est lu dans les recettes (`sertAFabriquer`) : il reste juste quand elles changent.
- « S'utilise » nomme aussi la Façonneuse, l'Assembleuse et la Fonderie pour leurs machines et leurs moules, le Lance-missiles pour les missiles.

**D1457 · 21/12/2026 · Replay de combat refait : la vraie carte, des unités sculptées** (Preda, 21/12 : « ce n'est pas digne d'un jeu triple A », « remets-toi en question »). Codé. Remplace le rendu de D1453 ; les règles (D1454, D1455) ne bougent pas.
- **Autocritique** : le sol était une copie floue de la carte (un point tous les 500 m) couverte de bruit et de lignes d'hologramme, alors que les cartes K421 validées existaient ; les créatures étaient des boules et des tubes ; la caméra était fixe et le premier plan vide. Livré sans l'avoir assez regardé en taille réelle.
- **Sol** : la carte K421 du lieu, recalculée à 8 pixels par unité près du combat et 3 au loin, posée sur son vrai relief, avec son eau, ses forêts et son mucus (`node outils/decor3d-replay.mjs` ; cartes seulement lues). Quatre lieux, comme avant ; combats de Teide en été en (1785, 2534), d'Aliare en (898, 628), plus dégagés.
- **Unités** : Grouillant, Cracheur, Béhémoth, char, garde, aiguillon, sporuleur et ruche sculptés, animés et rendus d'avance (`node outils/unites-replay.mjs`).
- **Effets** : explosions, fumées et éclaboussures d'acide en volume (`node outils/effets-replay.mjs`) ; les tourelles tirent en rafale, la base touchée fume. Caméra qui bouge lentement. Lignes d'écran et cadre retirés.
- **Petites configurations** : la finesse baisse de 100 à 50 %, puis le sol se fige en image, puis le dessin en points d'avant (`?points`). Le réglage suit le temps réel, plus celui du combat : ×2 et ×4 ne dégradent plus l'image.
- **Mesuré** (PC de Preda, commandes de dessin 3D seules) : 6,7 ms par image en 2706 × 1551, 5,6 ms en 1944 × 1122, pointes de 11 à 38 ms. **Poids** : 4,4 à 5 Mo d'images par combat, plus 1,3 Mo de programme compressé.
- **Pas vu** : un petit PC, un vrai téléphone, la fluidité dans une fenêtre visible (essais dans un volet ralenti).

**D1459 · 21/12/2026 · La première heure sur téléphone : pannes et chemins** (Preda, 21/12 : « Code le premier lot », après l'audit de la première heure, partie 10 de `AUDIT-ERGONOMIE.md`). Codé.
- **Le joueur retrouve sa horde** (H1) : « À moi de jouer » et le bandeau « Attaque dans… » de la première horde ouvrent le Résumé de la base, où sont les trois préparatifs et le carnet. Les hordes suivantes mènent toujours au Périmètre. Au téléphone, l'onglet ouvert reste à l'écran.
- **L'énergie annoncée est juste** (H2) : la consommation au niveau suivant compte aussi les robots, tourelles et machines déjà en place.
- **« Tu gagnes »** (H3) : la page Niveau et la fiche du visiophone disent d'abord ce que le niveau apporte, puis le prochain niveau qui ouvre une place ou une ligne. Calculé par le moteur (`moteur/src/gains.rs`), avec les règles du jeu. Aucun chiffre d'équilibrage ne change.
- **Récupérer depuis la carte** (H4) : une flotte arrivée propose son geste (récupérer, livrer, décharger) dans sa barre, même si le joueur n'a pas vu l'arrivée.
- **Carnet** (H9) : « Y aller » d'un but de niveau ouvre l'onglet Niveau.
- **Corriger mon adresse** (H11) : après l'inscription, le formulaire revient rempli. Même pseudo et même mot de passe sur un compte jamais confirmé : il change d'adresse, et l'ancien lien ne vaut plus rien.
- **Replay** (H13) : « Ta base », « Ta flotte » ; plus de saison écrite, elle était celle du décor et non celle du jour.

**D1458 · 21/12/2026 · Les barrages sur la carte, et leur crue** (Preda, 21/12 : « il faut mettre les infrastructures Barrage sur la carte avec leurs conséquences quand ils sont abîmés »). Codé.
- **Sur la carte** : les 3 barrages de chacune des 12 planètes ont leur repère (rond à liseré bleu, rouge s'il est abîmé), leur fiche et leur ligne dans la liste des infrastructures (`donnees/barrages.toml`, points des Cartes, ramenés à la terre la plus proche).
- **Conséquence** : sous 50 % d'état, un barrage cède jusqu'à la fin de la saison ou jusqu'à sa réparation à 100 %. Sa crue se voit en bleu : clair, on passe lentement ; foncé, on ne passe plus. Les trajets la suivaient déjà (D893, D942).
- **L'attaquer** : un colon Major d'une autre planète, comme un sabotage, avec une **Charge de brèche** en soute (marché noir, interdite, 4 000 TX, 250 kg), perdue à l'attaque : 25 points de plus que les armes. Hordes et événements ne le touchent pas.
- **Le réparer** : seulement par les plaques des colons. La saison suivante, l'État l'a refait.
- PROVISOIRE : ces chiffres.

**D1460 · 21/12/2026 · Les rations des garnisons de l'État** (Preda, 16/12, Q-K196). Codé.
- Les escouades des bastions, des Métropoles et de la Capitale mangent 1 ration par jour ; une garnison en garde 10 jours. **Nourrie**, elle guérit de 12 points de plus par heure et tire 10 % plus fort. Sans rations, rien ne change pour elle : un colon absent n'est pas puni.
- Un plat de la Cuisine vaut autant de rations simples qu'il fait marcher plus loin.
- **Livrer** : une flotte arrêtée devant (« Livrer mes rations ») ; le Trésor paie la moitié du prix de la ration, dans la limite de sa caisse.
- **Commande publique** : la Capitale demande des rations parmi ses besoins du jour (quatre besoins au plus, au lieu de trois ; 40 rations par jour, 10 TX l'une) et partage ce qu'elle reçoit entre ses villes et les bastions en service, sauf ceux dont la chaîne est coupée. Tout est au registre de l'État.
- Les Superviseurs, mines et usines n'ont pas d'escouade : rien à nourrir. PROVISOIRE : ces chiffres.
- Corrigé au passage : dans un bastion en automatique, installer les réserves effaçait les blessures de ses escouades (D1431).

**D1461 · 21/12/2026 · La station marchande vend le stock du Trader** (Preda, 16/12, Q-K180). Codé.
- Sur la page de la flotte, « Étal de la station » : un prix par unité pour chaque objet de sa soute, dans la monnaie d'une planète ou en Px. Déployée, elle vend ; repliée, la vente s'arrête. Rien n'est réservé : elle vend ce qu'elle a.
- Les autres colons de la planète la voient sur la carte avec ses prix. Ils achètent avec une flotte arrêtée devant (directement en soute), ou par cargo (la course du Comptoir en plus).
- Le Trader touche le prix moins la taxe de l'Imperium. Ni humains ni contrebande, comme au Comptoir. Elle garde ses Quais en plus.

**D1462 · 21/12/2026 · Réservoir dans les équipements, carburant du trajet, carte sans flotte choisie** (Preda, 21/12). Codé.
- **Réservoir** : la jauge était un bloc à part au-dessus des équipements, reste d'avant la Cuve (D1450) ; elle faisait doublon. Sur la page d'un véhicule, le niveau et les km se lisent maintenant dans sa « Cuve (réservoir) », parmi ses équipements. Le résumé d'une flotte de plusieurs véhicules garde le total.
- **Carburant du trajet** : avec « Se déplacer » (sous la souris) et dans la fiche d'une destination : l'aller, le reste, assez ou non pour rentrer à la base, le plein le plus proche de l'arrivée (base, Métropole ou infrastructure qui vend du carburant) et ce qui manque. Dit aussi quand elle n'a pas de quoi partir.
- **Aucune flotte choisie** à l'ouverture de la carte. Un clic sur une flotte (en bas, ou sa flèche) la choisit ; un second clic ou [Échap] la relâche. Exceptions : la prise en main, et l'envoi demandé depuis la page d'une structure (D1441).

**D1463 · 21/12/2026 · Replay de combat en vraie 3D, et les structures attaquées** (Preda, 21/12 : « j'aimerais voir plusieurs mises en scène, avec une attaque contre une couvée, un bastion, une métropole, une capitale, des flottes contre des flottes », « tu vas devoir drastiquement t'améliorer »). Codé, PROVISOIRE : l'aspect du bastion, de la Métropole et de la Capitale attend la validation de Preda (seulement dans le replay, pas sur la carte).
- **Rendu** : la scène est calculée en direct par la carte graphique (sans bibliothèque) : ombres, matières, brume, lumière des explosions, flou de profondeur. Avant : des images d'unités rendues d'avance, posées sur le sol.
- **Mise en scène** : la caméra change de plan toutes les 2 à 3 s (arrivée, ras du sol, épaule, orbite, poursuite en vol…), suit la chute du bouclier et l'écroulement de la structure. Le joueur peut tourner la vue à la souris ; elle reprend seule 4 s après.
- **Sept scènes de démonstration**, sans partie en cours : `/combat/cinema.html#couvee` (`#bastion`, `#metropole`, `#capitale`, `#flottes`, `#blindes`, `#base`).
- **Véhicules** : selon le modèle engagé (Fox, Maraudeur et Cuirassé, chasseurs, canonnières, croiseurs volants, Marines) ; un blindé pour les autres et pour la flotte d'en face, dont le modèle n'est pas connu.
- **Attaque d'une structure** (Superviseur, fort, Métropole, Capitale, bastion, infrastructure) : le combat, calculé depuis D1110 mais jeté, est gardé avec les 5 derniers (`Combat.structure`) : il a son rapport et son replay, et le journal y mène. Aucune règle ne change (dégâts, Expérience, faits d'armes). Un Superviseur, un fort et une infrastructure prennent le dessin du bastion, faute du leur. Le défenseur en soutien n'a pas encore ce replay.
- **Petites configurations** : cinq niveaux de qualité, baissés seuls ; sans WebGL2 ou trop lent, l'ancien replay (`replay.html`, gardé) prend la suite.
- **Mesuré** (PC de Preda, navigateur sans fenêtre) : 60 images par seconde en qualité maximale, de 390 × 844 à 1920 × 1080. **Poids** : 16 Mo de fichiers en tout, dont 2,4 à 3,2 Mo de sol par lieu.
- **Pas vu** : un petit PC, un vrai téléphone, une attaque de structure jouée du début à la fin dans une partie.
- Outils : `outils/modeles3d/` (créatures et base depuis les sculptures validées ; sols depuis les cartes K421).

**D1464 · 21/12/2026 · Téléphone : de la place à l'écran, et des victoires qui se sentent** (Preda, 21/12 : « si tu as d'autres lots tu peux poursuivre » ; points H5 et H7 de l'audit de la première heure). Codé.
- **Barres du haut** (H5) : quand le joueur descend dans une page, la rangée des ressources et celle des lieux se rangent, et la page gagne 100 px (549 → 649 sur un écran de 812). Elles reviennent dès qu'il remonte, change de page, ou qu'un geste de la prise en main l'attend dans l'une d'elles. Sur les cartes, hors prise en main, les ressources laissent leur place au terrain.
- **Visiophone de la prise en main** (H5) : « Passer la prise en main » partage la rangée du bouton. Pendant la prise en main, au téléphone, la fiche d'un objet saute sa description : le bouton du geste tient à l'écran.
- **Chapitre fini** : trois lignes au téléphone, pour cacher moins de page.
- **Niveau gagné** (H7) : une carte montre le bâtiment qui s'éclaire, son nouveau niveau et ce qu'il apporte (« Places de robots 3 → 6 »). Elle s'efface seule et ne bloque aucun toucher. Elle remplace le message d'une ligne, sur PC aussi.
- **TX gagnés** (H7) : le compteur de l'en-tête monte et affiche la somme reçue, en vert, sur PC aussi.
- **Vibration courte** au téléphone pour un niveau ou des TX gagnés ; à couper dans les Réglages. Rien sur iPhone, qui ne le permet pas. Le joueur qui a demandé moins de mouvement n'a ni vibration ni animation.
- **Floresance** : le bouton « Après la prise en main » ne sort plus de sa carte.
- **Pas fait** : H6, le combat en portrait, reste avec le replay 3D (D1463). **Pas vu** : un vrai téléphone, donc la vibration n'a pas été sentie.

**D1465 · 21/12/2026 · Replay 3D : deuxième passe** (Preda, 21/12 : « il y a beaucoup d'amélioration et finition à apporter » ; bastion sur une crête, unités qui dansent, sorties des murs, vaisseaux peu futuristes, base sur pilotis, proportions, flottes contre la base). Codé, suite de D1463, toujours PROVISOIRE pour l'aspect des structures et des vaisseaux.
- **Au sol** : le bastion n'est plus sur un éperon ; la base est enfoncée jusqu'à la dalle, ses pieds ne se voient plus. Son dessin validé (v17) ne change pas.
- **Proportions** : la base et le bastion sont agrandis d'environ deux tiers, les troupes réduites devant une structure (70 % devant une base ou un bastion, 58 % devant une ville).
- **Marche** : le pas suit le chemin parcouru, aucun pied ne glisse ; une unité avance par bonds, puis tient sa place. Les unités ne tournent plus autour de leur but.
- **Garnison** : en ligne devant les murs dès le début ; personne n'entre dans une structure ni n'en sort. Les chasseurs contournent les tours.
- **Vaisseaux** : chasseur, canonnière et croiseur redessinés (coques lisses, anneaux de sustentation, croiseur à double étrave, sans mât ni tourelle).
- **Huitième scène** : `#raid`, une flotte (croiseurs, chasseurs, canonnières, blindés) contre une base sous bouclier. Les vrais raids prennent la même mise en scène.
- **Finition** : matières de la base lues pixel par pixel, sol moins jaune, éclats de tôle, lumières et explosions moins éblouissantes, murets autour du bastion.
- **Mesuré** (PC de Preda, navigateur sans fenêtre) : 60 images par seconde en qualité maximale, de 390 × 844 à 1920 × 1080. **Poids** : 19 Mo en tout ; la base passe à 4,1 Mo. **Pas vu** : un petit PC, un vrai téléphone.

**D1466 · 21/12/2026 · Replay 3D : s'adapter à tout combat, et des modèles resculptés** (Preda, 21/12 : « parfois il y aura un seul vaisseau, parfois plusieurs, parfois beaucoup de zergs, il faut que cela s'adapte », « améliorer drastiquement les bâtiments zerg, rendre le sol vivant, que les bâtiments fassent corps avec le sol »). Codé, PROVISOIRE pour l'aspect.
- **Toute composition** : les rangs, la distance entre les camps et le cadrage se calculent d'après les troupes présentes. Un duel se bat et se filme de près ; une marée se range en profondeur et se filme d'en haut et de face. Chaque genre d'unité a son gros plan, à tour de rôle dans les deux camps. Au-delà de 190 figurants par camp, une unité en montre moins.
- **Ailés** : les unités volantes de l'Essaim ont leur propre créature, en vol (avant : dessinées au sol). Deux essaims ennemis n'ont pas la même teinte.
- **Couvée, aiguillon, sporuleur** : nouvelles sculptures (gueule, arceaux de carapace, cheminées, terriers, œufs, défenses, racines qui suivent le relief). La chair respire ; détruite, la couvée s'affaisse.
- **Créatures et Marines** : Grouillant et Marine refaits, Cracheur et Béhémoth très détaillés ; blindé, Fox et lourd reçoivent rivets, câbles, caisses, bidons.
- **Matières** : huit matières fines (chair, chitine, mucus, terre, roche, métal, béton, gravier) calculées au chargement, aucun fichier en plus.
- **Sol** : relief et cailloux de près, herbe sous le vent, poussière qui passe ; chenilles, pas et sang restent imprimés. Nappe de l'Essaim qui pulse, avec tentacules et œufs.
- **Ancrage** : le bas de chaque bâtiment et de chaque unité prend la terre (ou le mucus) du lieu ; la terre remonte contre les murs, avec gravats et herbes.
- **Bouton « Au hasard »** sur la page de démonstration : un combat tiré au sort à chaque clic.
- **Vérifié** : 120 combats tirés au sort et joués en entier (`outils/modeles3d/combats.mjs`) : aucune erreur, personne dans les murs, aucun chevauchement relevé. 60 images par seconde en qualité maximale de 390 × 844 à 1920 × 1080 (PC de Preda, navigateur sans fenêtre). **Pas vu** : un petit PC, un vrai téléphone, un vrai combat joué dans une partie.
- **Reste faible** : boules de feu trop rondes, épaves noircies mais entières, fenêtres des villes en simple damier.

**D1467 · 21/12/2026 · Carburant dans la Cuve seulement, bouton Hyperespace, repère des cristaux** (Preda, 21/12). Codé.
- **Carburant** : il se lit dans la Cuve du véhicule et nulle part ailleurs ; il n'est plus listé dans le Stockage, ni dans la ligne « stockage » du résumé d'une flotte, qui donne la Cuve à part. Un clic sur lui dans la Cuve ouvre sa fiche ; de véhicule à véhicule, il passe de Cuve à Cuve. Le bloc « Cuve : … km » de la route était déjà retiré (D1462).
- **Hyperespace** (avant : « Saut ») : un bouton à côté de « Voir sur la carte », grisé tant que la flotte ne peut pas sauter ; touché, il dit pourquoi. Allumé, il ouvre ses destinations juste dessous. Le bloc du bas de page est retiré ; en vol, en escale et en raid, rien ne change (D1452).
- **Gisements et météorites sur la carte** : un signe dessiné (rond noir en pointillés orange de ce qui se ramasse, trois cristaux de la couleur de la roche) à la place de l'image.
- Sur grand écran, les colonnes des équipements s'alignent d'une ligne à l'autre.

**D1468 · 21/12/2026 · Replay 3D : mouvements, explosions, épaves, fenêtres** (Preda, 21/12 : « améliore les explosions, épaves et fenêtres, ainsi que les models, et surtout les mouvements »). Codé, PROVISOIRE pour l'aspect.
- **Créatures** : chacune a ses gestes (marche, coup, deux morts) ; le Grouillant galope et bondit sur sa proie, le Cracheur prend son élan pour cracher, le Béhémoth donne des cornes ou piétine, l'Ailé bat des ailes puis plane. L'effet part quand le coup porte.
- **Marines** : course, tir debout ou un genou à terre, recul de l'arme, sursaut sous le souffle, deux façons de tomber. Ils avancent par petits groupes.
- **Souffle** : une explosion fait tanguer les engins, chanceler les soldats, et projette ceux qu'elle tue. La santé perdue prend d'abord ceux qui viennent d'être touchés.
- **Engins** : suspension, recul du tir, court repli après un coup proche ; chenilles et galets tournent. **Vaisseaux** : la canonnière tourne autour de sa cible, le chasseur vire sur l'aile et fait des tonneaux.
- **Épaves** : tourelle et roues arrachées, tôles trouées et rougies, aile coupée, chasseur brisé au sol, croiseur rompu en deux en plein ciel.
- **Explosions** : six planches tirées d'une vraie simulation de feu et de fumée (`outils/modeles3d/feu.mjs`, environ 5 Mo).
- **Villes** : quatre sortes de façades, bureaux allumés par plateaux entiers, intérieurs en profondeur, stores.
- **Vérifié** : plus de 100 combats au sort sans erreur ni unité dans un mur ; 60 images par seconde de 390 × 844 à 1920 × 1080 et sur une très grande bataille (PC de Preda, navigateur sans fenêtre) ; vue de secours. **Pas vu** : un petit PC, un vrai téléphone, un combat joué dans une partie.
- **Reste faible** : mêlées très denses confuses, quelques gros plans sans sujet, visages et mains des Marines simples, structures qui s'effondrent encore d'un bloc.

**D1469 · 21/12/2026 · Replay 3D : autocritique et réalisation** (Preda, 21/12 : « autocritique-toi, est-ce digne d'un triple A, tires-en les recommandations nécessaires puis applique-les »). Codé, PROVISOIRE pour l'aspect. Verdict : pas encore un triple A.
- **Caméra** : avant chaque coupe, elle essaie les plans possibles et garde celui où il se passe le plus de choses. Elle quitte un plan qui se vide ou qu'une créature bouche, et reste hors des corps.
- **Rythme** : les salves où plus rien ne se passe ne sont plus filmées ; la fin montre les vainqueurs.
- **Image** : feu orangé (il était crème), fumées qui partent des épaves et suivent le vent, poussière plus légère, ocre moins envahissant et ombres plus froides.
- **Mouvement** : les chasseurs virent sans volte-face ; le Béhémoth ne traverse plus sa proie ; deux engins ne se superposent plus.
- **Vérifié** : une centaine de combats au sort sans erreur ni unité dans un mur ; environ 0,3 % de vues sans unité ; 60 images par seconde de 390 × 844 à 1920 × 1080 (PC de Preda, navigateur sans fenêtre) ; vue de secours. **Pas vu** : un petit PC, un vrai téléphone, un combat joué dans une partie.
- **Reste faible** : bâtiments qui tombent d'un bloc (le bastion perd sa tour, le reste noircit), Marines simples de près, sol qui ne se creuse pas en vrai relief, aucun choc réel entre les corps ; une très grosse colonne de blindés commence un peu hors du terrain.

**D1470 · 21/12/2026 · Replay 3D : lasers et bâtiments emblématiques** (Preda, 21/12 : « améliore surtout les bâtiments emblématiques comme la couvée », « ça manque de tir laser », « les flottes aériennes attendaient d'être au corps à corps »). Codé, PROVISOIRE pour l'aspect.
- **Lasers** : les tirs étaient calculés mais effacés avant d'être dessinés ; presque aucun ne s'était jamais vu. Corrigé, puis refaits : bleu pour l'assaillant, rouge pour le défenseur, salves, gros traits des chars et des tourelles, rayons continus des croiseurs.
- **Flottes** : elles ouvrent le feu dès l'approche, de plus loin ; un chasseur ne tire que devant lui et dégage avant le contact.
- **Couvée** resculptée : gueule en pétales à trois couronnes de crocs, gorge qui luit, écailles sur le dos, côtes plantées dans le sol, poches de ponte, dards.
- **Bastion, Métropole, Capitale** : équipements et aires d'envol ; rues éclairées, îlots bas, passerelles et portes ; quartiers sur les gradins.
- **Écroulement** : le bastion et la Capitale se rompent en huit blocs qui basculent et s'écrasent, le socle reste déchiqueté. La Métropole s'enfonce encore tour par tour.
- **Chocs** : le Béhémoth déporte les engins, et ceux qu'il achève se couchent.
- **Moteur** : plus de rayures sur les bâtiments ni de bandes sombres au sol.
- **Vérifié** : 60 combats au sort sans erreur ; 60 images par seconde de 390 × 844 à 1920 × 1080, sauf la plus grosse nuée, où une image sur vingt au moins prend deux fois plus de temps. **Pas vu** : un petit PC, un vrai téléphone, un combat joué dans une partie.

**D1475 · 21/12/2026 · Commandement, Entrée et Sortie, Spatioport, Périmètre** (Preda, 21/12, après essai). Codé ; les chiffres sont PROVISOIRES.
- **Commandement** : une place reçoit un opérateur ou une **baie de calcul**. La baie était invisible une fois posée et ne donnait que des GPU, retirés du jeu (D524) : elle donne maintenant du CPU (3 en Gen I, 6 en Gen II, 5 MW). Les places des deux sont réunies : 3 aux niveaux 0 à 2.
- **Entrée et Sortie** : Raffinerie, Façonneuse, Assembleuse, Constructeur, Chantier, Fusionneur et Recycleur ont deux stockages, chacun de la capacité du bâtiment. L'Entrée se ravitaille, la Sortie se vide ; Sortie pleine, la Raffinerie s'arrête. La Fonderie, elle, puise et range à l'Entrepôt (D1148) : rien à changer.
- **Ateliers à plans** (Chantier, Assembleuse, Constructeur) : ils ne se chargent que des matières du plan lancé. Le carburant n'entre au Chantier que pour un missile.
- **Excavation** : tous les ROBX posés tournent. Ce qui dépasse le CPU use la barre d'état du Commandement, donc ralentit toute la colonie, jusqu'à ce que le joueur règle le souci.
- **Spatioport** : il range des véhicules pour varier les flottes ; un véhicule en flotte n'y prend plus de place, et les flottes en ont au plus autant qu'il a de places. À quai, on range un véhicule ou on le remplace par un autre ; ce que la flotte ne peut plus porter va à l'Entrepôt.
- **Périmètre** : une sous-page **Rapports** avec toutes les attaques subies. « Voir la ruche sur la carte » et la publicité pour Open Security sont retirées.
- **Bouclier** : il se recharge aussi éteint, 3 fois plus vite qu'allumé.
- **Radar** : le Sonar, l'ancien radar et le radar de Périmètre sont un seul objet, le **Radar** (Gen I et II, chez Defense Steel), au Périmètre ou dans l'Atelier d'un véhicule. Ceux des joueurs deviennent des Radars Gen I. Prix et poids revus : 500 et 1 500 TX, 10 et 15 kg.
- **Mesuré** au simulateur (20 jours, huit profils) : la somme des niveaux de base est la même avant et après (325).

**D1476 · 21/12/2026 · Replay 3D : le Superviseur, le barrage, et les derniers écroulements** (Preda, 21/12 : « tu n'as pas fait les Superviseurs, et le barrage »). Codé. L'aspect des deux est PROVISOIRE, dans le replay seulement ; il attend la validation de Preda.
- **Superviseur** : haute tour claire fendue d'un trait d'énergie, globe de verre où la planète est projetée, deux lentilles d'où part le tunnel hologramme ; au pied, la Gare, le Dépôt et le Radar. Son globe riposte par un rayon (D822). Le tunnel vacille quand il est abîmé ; hors service, la tour se rompt et bascule.
- **Barrage** : mur de béton entre deux collines, avec sa retenue, trois déversoirs, un canal et une centrale. Sous 50 % d'état (D1458), un pan saute, la retenue passe et la crue gagne la plaine ; il n'est jamais rasé (D1000). Déjà rompu avant l'attaque, il est montré rompu.
- **Dans le jeu** : l'attaque d'un Superviseur ou d'un barrage montre maintenant son propre décor. Un fort, une mine, une raffinerie, une usine de munitions et des habitations montrent encore un bastion.
- **Écroulements** : les gratte-ciel de la Métropole basculent un par un et ses trois flèches se rompent ; la base du joueur se brise en huit blocs sur sa ruine.
- **Marines** : armure plus détaillée (plaques, visière, sac, fusil).
- **Vérifié** : 44 combats entiers sans erreur, dont 6 choisis sur ces deux structures ; 60 images par seconde sur le barrage (1920 × 1080 et 390 × 844), le Superviseur (1024 × 768) et la Métropole (1366 × 768). **Pas vu** : un petit PC, un vrai téléphone, une attaque lancée dans une partie.

**D1477 · 21/12/2026 · Replay 3D : la vraie crue du barrage, l'interception du train, unités contre unités** (Preda, 21/12 : « il n'y a pas d'inondation alors que la zone devrait être inondée », « il faut aussi interception sur le train et un combat units vs units »). Codé. L'aspect du train est PROVISOIRE, dans le replay seulement ; il attend la validation de Preda.
- **Crue** : le barrage donne sur une vallée. Quand il cède, une nappe d'eau en relief part de la brèche, suit le courant avec son écume et recouvre la plaine en une dizaine de secondes. Elle reste peu profonde (D1000) : les véhicules sont secoués puis ralentis, les incendies s'éteignent en vapeur, les épaves dépassent.
- **Interception du train** (D944–D952) : la motrice et ses wagons roulent sur le rail de lumière, tourelles sur le toit, escorte contre lui, pilleurs de chaque côté et dans le ciel ; un Superviseur au bout de la ligne. Les wagons sautent depuis la queue ; motrice tombée, le convoi s'arrête ; sinon il s'échappe.
- **Unités contre unités** : Marines, blindés, Rovers et lourds contre une horde, sans aucune structure.
- **« Au hasard »** tire aussi des trains.
- **Pas encore dans le jeu** : le moteur ne garde pas les combats de pillage de train (ils restent dans l'état du pillage, sans rapport ni replay). La scène du train ne se voit que dans la page d'essai.
- **Vérifié** : 23 combats entiers sans erreur, dont 9 choisis sur le train et le barrage ; 60 images par seconde sur le barrage et le train (1920 × 1080), le train (1024 × 768 et 390 × 844), unités contre unités (1366 × 768 et 390 × 844). **Pas vu** : un petit PC, un vrai téléphone.

**D1478 · 22/12/2026 · Première heure : des mots pour le doigt, des repères au choix de la planète** (Preda, 22/12 : « reprend » ; points H10, H12 en partie et H15 de l'audit, partie 10 de `AUDIT-ERGONOMIE.md`). Codé.
- **« Touche », plus « clique », sur tout écran tactile** : tous les textes du jeu, pas seulement ceux de l'Aide de camp. Les textes restent écrits pour la souris ; `client/src/lib/doigt.ts` les met au doigt une fois, au lancement. Rien à écrire en double, sauf un `tel` quand le chemin diffère.
- **« Touche Logistique, puis l'Entrepôt »** au téléphone, au lieu de « Ouvre l'Entrepôt » : c'est l'onglet Logistique qui clignote.
- **Points de progression** dans le bouton « Suite », à la place d'un chiffre sans explication. Tant qu'un choix n'est pas fait, ses réponses possibles comptent pour un seul message.
- **Choix de la planète** : la Métropole et le Superviseur les plus proches de l'emplacement que la base va recevoir, en km, donnés par `GET /api/peuplement`. Pas de planète « conseillée » : le choix reste au joueur, et le peuplement reste équilibré (D1141). Sur PC, la planète est un peu plus petite et plus haute, pour que le texte se lise.
- **Laissés comme avant, choix de Preda** : « Retaper » (D531) ; la durée en temps de jeu d'abord, le temps réel entre parenthèses (H14 demandait l'inverse de D832).
- **Vérifié** à 375 × 812, 1024 × 768 et 1366 × 768. **Pas vu** : un vrai téléphone.

**D1479 · 22/12/2026 · L'attaque d'un train donne un rapport de combat et son replay, des deux côtés** (suite de D1477, « Pas encore dans le jeu »). Codé.
- **Qui le reçoit, et quand** : le pilleur et le Logistic, à l'heure de la rencontre. Avant, rien ne s'affiche. Pour un train d'État, seul le pilleur a le sien. Un pilleur abattu avant la rencontre n'attaque plus le train : le Logistic n'a pas de rapport.
- **Ce qu'on y lit** : la motrice, les tourelles, les véhicules du pilleur, le butin, et l'issue (colis pillé, train passé, pilleur arrêté). Le replay est la scène du train.
- **Le combat compte comme les autres** pour le pilleur : Expérience des unités, pertes, faits d'armes.
- **Anciennes sauvegardes** : les nouveaux champs ont une valeur par défaut ; un pillage déjà parti avant la mise à jour donne aussi son rapport.
- **Pas fait** : l'attaque d'un convoi (une flotte qui porte un colis, D960) ne donne toujours pas de rapport au pilleur.
- **Vérifié** : 958 tests du moteur, 151 du serveur ; parcours complet : 76 sur 76. Deux pillages joués en partie d'essai, motrice tombée et pilleur arrêté, vus par le pilleur (1366 × 768) et par le Logistic (1024 × 768 ; page seule en 390 × 844). **Pas vu** : un train qui passe avec un pilleur encore debout, un vrai téléphone.

**D1480 · 22/12/2026 · Replay 3D : le train file dans les airs, sur la ligne des Superviseurs** (Preda, 22/12 : « le train doit utiliser les lignes que tire les superviseur a leur sommet, donc le trajet ce fait dans les air »). Codé. Remplace le rail au sol de D1477. Aspect PROVISOIRE, il attend la validation de Preda.
- **La ligne** : un trait de lumière droit, tendu de la tête d'un Superviseur à celle du suivant, avec les anneaux qui la parcourent. Les bornes au sol ont disparu.
- **Le combat** : les pilleurs au sol lèvent leurs canons, les tourelles tirent vers le bas, chasseurs et canonnières se battent à hauteur du train.
- **La chute** : un wagon touché à mort lâche la ligne, plonge en feu, s'écrase et glisse. La motrice tombe la dernière.
- **La caméra** a deux plans de plus (le long de la ligne, d'en bas) et garde le train dans l'image.
- **Vérifié** : la scène d'essai entière, le train sur deux lieux, les deux pillages réels, aucune erreur ; 14 ms par image en 1366 × 768, qualité haute, comme la scène du Superviseur. **Pas vu** : un petit PC, un vrai téléphone.

**D1481 · 22/12/2026 · Replay 3D : le train à vive allure, unités et bâtiments redessinés** (Preda, 22/12 : « le train doit filer a vive allure, et les design des batiments et units méritent d'etre améliorer »). Codé. Aspect PROVISOIRE, il attend la validation de Preda.
- **La course** : le train va à 14 unités par seconde (avant, 1,5 à 3). Tout le combat le suit : rovers, chasseurs et canonnières le poursuivent, les tirs partent avec eux, les épaves restent derrière. Le terrain se répète en miroir le long de la ligne.
- **Les véhicules, refaits** : le char lourd (quatre trains de chenilles, tourelle en coin), le Fox (habitacle à facettes), le Ravageur (carène en écailles, fente vitrée, lance-missiles) et la tourelle. Tous portent le même canon à deux rails de lumière.
- **Le train, refait** : une motrice en aiguille, des wagons à trois soutes blindées, des citernes à bague lumineuse.
- **Les appareils, complétés** : plans canards et missiles pour le chasseur, tourelle de menton et épaules blindées pour la canonnière. La Valkyrie garde sa forme.
- **Les bâtiments** : la Métropole est refaite (moins de tours, plus larges, quatre silhouettes, avenues lisibles, rempart incliné) ; le bastion gagne des plaques claires et une ceinture continue, le Superviseur un parapet. La Capitale et le barrage gardent leur forme : seules leurs surfaces changent.
- **Les matières** : le métal n'a plus l'aspect du crépi, il y a moins de coulures et moins de fenêtres semées au hasard.
- **Pas touché** : la colonie (validée), la Couvée, l'infanterie et les créatures.
- **Vérifié** : chaque modèle photographié seul ; les douze scènes et « Au hasard » jouées jusqu’à la fin, aucune erreur ; un vrai rapport de train rejoué dans le jeu (1024 × 768) ; 10 à 16 ms par image en 1024 × 768 sur le PC de travail ; svelte-check et construction du client propres.
- **À savoir** : le replay baisse sa qualité dès que l’écran passe sous 38 images par seconde. Un navigateur bridé à 30 (économie d’énergie, par exemple) finit donc en qualité basse, un peu pixelisé, même sur une bonne machine. Corrigé en D1482.
- **Pas vu** : un petit PC, un vrai téléphone.

**D1482 · 22/12/2026 · Replay 3D : un écran bridé garde la belle qualité** (Preda, 22/12 : « Corrige-la »). Codé.
- **Avant** : sous 38 images par seconde, le replay baissait sa qualité, même quand c'était le navigateur qui limitait l'affichage à 30.
- **Maintenant** : avant de baisser, le replay s'arrête huit images pour mesurer la cadence de l'écran seul. Si l'écran est la cause, la qualité reste. Si c'est le replay qui traîne, elle baisse comme avant, jusqu'au repli 2D.
- **Ce que ça coûte** : un arrêt de 0,15 s par baisse sur un écran à 60 ; deux arrêts de 0,3 s au début sur un écran bridé à 30. Une machine rapide n'a aucun arrêt.
- **Vérifié** : la vraie fonction, avec une horloge simulée, sur dix cas (écran à 60, 144, bridé à 30 ou à 10, machine rapide, moyenne, lente). **Pas vu** : à l'œil, sur un écran réellement bridé.

**D1483 · 22/12/2026 · Replay 3D : le mucus en relief** (Preda, 22/12 : « une qualité digne de StarCraft 2, et que l’Essaim soit très inspiré des Zerg, surtout au niveau du mucus et bâtiment. Réfléchis aux bâtiments, à leur cohérence et logique, à leur utilité et fonction »). Codé en local (branche `rendu-3d`). Aspect PROVISOIRE, il attend la validation de Preda, comme D1484 à D1488.
- Une vraie nappe épaisse, avec un bord qui déborde sur le sol, des veines, des cloques et des pousses. Le dessin reste celui de la colonie validée.

**D1484 · 22/12/2026 · Replay 3D : la Couvée et ses organes.** Codé.
- La Couvée est resculptée : carapaces en écailles, couronne de cornes, griffes plantées dans le mucus, gueule qui luit.
- Chaque organe montre sa fonction : le bassin de ponte, l’extracteur gonflé de biomasse verte, l’essaimoir ouvert vers le ciel.

**D1485 · 22/12/2026 · Replay 3D : les créatures.** Codé.
- Faux courbes, voiles tendues, plaques et épines ; les teintes sont celles de la Couvée.

**D1486 · 22/12/2026 · Replay 3D : un ouvrage par fonction.** Codé. Fin de l’emprunt du bastion par les infrastructures.
- **Fort** (affiché « Bastion ») : socle bas en étoile, casemates qui tirent vraiment. **Mine** : chevalement, trémies, convoyeur. **Raffinerie** : colonnes, sphères de gaz, torchère. **Usine de munitions** : halles, obus sur l’aire. **Résidences** : blocs empilés autour d’une serre. **Arsenal** : hangars, tour de contrôle, rampes de missiles.
- L’ancien modèle du bastion sert au **repaire** du marché noir.
- Tous tombent par grands blocs rigides, jamais en tôles étirées ; un socle large s’affaisse sans se dresser.

**D1487 · 22/12/2026 · Outils du replay : les navigateurs d’essai se ferment.** Codé.
- Les outils laissaient des Edge sans fenêtre ouverts (environ 600 processus). Tous passent maintenant par `navigateur.mjs`, qui ferme le sien.

**D1488 · 22/12/2026 · Replay 3D : le Marine en armure lourde.** Codé.
- Monté en pièces dures sur le même squelette : casque, épaulières, réacteur dorsal, fusil. Ses gestes ne changent pas.

**D1489 · 22/12/2026 · Replay 3D : caméra, image et mesures.** Codé.
- **Caméra** : elle change d’épaule quand un objet la gêne ; le sujet d’un plan rapproché ne sort plus du cadre. Premier plan barré : 13 % des images avant, 2 à 5 % après.
- **Image** : plus nette, ombres froides, moins de grain, plus de liseré coloré autour des objets flous. Les grosses fumées sont dessinées en demi-définition.
- **Page d’essai** : les 19 scènes tiennent sous un bouton « Scènes ».
- **Vérifié** : 60 combats au hasard dans la journée, les scènes principales photographiées, les cinq niveaux de qualité, 1366 × 768, 1024 × 768 et 390 × 844 ; svelte-check et construction propres.
- **Cadence** (RTX 2080 Super, 1920 × 1080, qualité haute) : 13 à 17 ms par image, mesurés avant les dernières retouches. Ensuite la carte graphique était partagée : à charge égale, même coût que la version d’avant.
- **Pas vu** : un petit PC, un vrai téléphone.

**D1490 · 22/12/2026 · Replay 3D : le repaire du marché noir est un vrai camp** (Preda, 22/12 : « poursuit les ameliorations »). Codé. Remplace, dans D1486, l’emprunt de l’ancien bastion, dont le modèle est retiré.
- Un cargo de contrebande posé, soute ouverte et éclairée, dans un croissant de rochers. Autour : voiles de camouflage, étals, enceinte et porte en conteneurs, mât brouilleur, aire pour le vaisseau du client.
- Pas d’esplanade bétonnée : le camp est temporaire et caché. Aspect PROVISOIRE.

**D1491 · 22/12/2026 · Replay 3D : le barrage a une vraie centrale.** Codé. Aspect PROVISOIRE.
- Quatre conduites forcées descendent du mur vers une salle des turbines voûtée, et l’eau ressort au pied. En face, le poste électrique et ses transformateurs. Une galerie de visite court à mi-hauteur.
- La partie du mur qui cède et les canons ne changent pas.

**D1492 · 22/12/2026 · Replay 3D : unités et lumière.** Codé.
- **Marine** (complète D1488) : épaulières, cuisses, mollets et bottes plus massifs, casque plus petit à visière nette.
- **Essaim** : les faux passent du brun à la racine à l’ivoire à la pointe, en corne lisse et vernie.
- **Véhicules** : calandre du Rover et feux arrière du Ravageur refaits ; ils se mêlaient à la tôle.
- **Lumière** : soir plus clair ; face au soleil, l’image s’assombrit au lieu de blanchir. Les tirs lasers restent visibles de loin et n’envahissent plus le cadre près de l’objectif. Anneaux du tunnel du train plus nets.

**D1493 · 22/12/2026 · Replay 3D : caméra et contrôles.** Codé.
- **Caméra** : elle compte les cadrages déjà montrés et en change ; l’ouvrage attaqué a deux cadres ; un plan large passe au-dessus des buttes.
- **Nouvel outil** `controle.mjs` : il cherche les points invalides dans les modèles dessinés par le code. Un seul point invalide fait disparaître tout le modèle sans message d’erreur.
- **Vérifié** : 48 combats au hasard sans erreur (12 sur la version finale), les 18 scènes photographiées, les cinq niveaux de qualité, 1366 × 768, 1024 × 768 et 390 × 844 ; svelte-check et construction propres.
- **Cadence** : mesurée en alternance avec la version de D1489, carte graphique occupée par d’autres programmes. Écart : 1 à 2 ms sur 40. Pas de mesure sur carte libre.
- **Pas vu** : un petit PC, un vrai téléphone.

**D1494 · 22/12/2026 · Replay 3D : la colonie attaquée est refaite** (Preda, 22/12 : « commence par la colonnie qui ce fait attaquer tres regulierement »). Codé, envoyé sur `main` (test) le 22/12 avec l’accord de Preda, avec D1495 à D1497. Aspect PROVISOIRE, à valider par Preda.
- Même plan que la colonie v17 : dôme au centre, base ronde, porte face à l’attaquant. Tout est remonté en pièces dures au chargement (`cinema-colonie.js`), et non plus tiré du dessin de la carte.
- **Chaque quartier a sa fonction** : caserne, centrale, fonderie, foreuse, spatioport, radar, serres, raffinerie, entrepôt, logements, tour de commandement ; parc et arbres sous le dôme. L’enceinte porte six pylônes de bouclier et huit bastions à tourelle.
- **Dégâts lisibles** : les vitres du dôme cassent à mesure que la base perd de la vie, et les lumières s’éteignent quartier par quartier en vacillant.
- Les fichiers de l’ancienne colonie sont retirés (5,9 Mo). La colonie v17 de la carte n’est pas touchée.

**D1495 · 22/12/2026 · Replay 3D : les plans larges mènent le film** (Preda, 22/12 : « si garder des plans large et eloignée peut donner l'illusion et renforcer la qualité on peut essayer de ne faire que ça, a toi de jugger »). Codé.
- Plus aucun plan au ras du sol. Trois plans larges nouveaux : travelling le long du champ de bataille, grue qui découvre le but, mêlée vue d’en haut.
- Mesuré sur les tirages : un tiers des plans environ suit une unité, de plus haut et de plus loin qu’avant ; les autres sont larges. Une coupe toutes les trois secondes environ.
- L’ouverture se place derrière les appareils volants au lieu de passer au milieu.

**D1496 · 22/12/2026 · Replay 3D : l’Essaim.** Codé. Aspect PROVISOIRE.
- **Cracheur** : la poche d’acide a une peau, des veines et un liquide éclairé de l’intérieur. **Ailé** : ses ailes sont de vraies membranes nervurées, que le soleil traverse. **Chair** : marbrée, moins rouge.
- **Colonie infestée** (D694, D1127) : quand l’Essaim fait tomber la base à 0 %, le mucus pousse par la porte et monte sur les ruines. Rien de tel si la base tient ou si l’attaquant est humain.

**D1497 · 22/12/2026 · Replay 3D : effondrements allégés, contrôles.** Codé.
- Un ouvrage qui s’effondre était redessiné neuf fois en entier ; chaque bloc ne dessine plus que ses morceaux. Vaut pour tous les ouvrages qui tombent en blocs.
- **Cadence** à vue fixe (RTX 2080 Super, 1920 × 1080, qualité 1) : colonie debout 19,4 ms contre 19,2 en ligne ; colonie qui tombe 32,2 ms contre 33,9 (42 avant la découpe). En combat complet, les mesures variaient trop (carte graphique partagée) pour conclure.
- **Vérifié** : 74 combats au hasard différents, dont 27 rejoués sur la version finale, sans erreur ni sujet perdu ; les 18 scènes photographiées ; 1366 × 768, 1024 × 768, 390 × 844 et 844 × 390 ; qualités 0, 1, 3 et 4 ; la scène « Essaim contre ta base » jouée dans le navigateur sans erreur.
- **Avant l’envoi**, sur une copie propre du commit : 1 191 tests, clippy, types et construction du client sans erreur. **Pas vu** : un petit PC, un vrai téléphone.

**D1498 · 22/12/2026 · Replay : plus de mélange entre l’ancienne et la nouvelle version après un envoi.** Codé, envoyé sur `main` (test) le 22/12 avec l’accord de Preda.
- **Constat** (site de test, 62222c5e) : un navigateur qui avait ouvert le replay plus tôt restait sur « Chargement du combat… ». Le serveur demande de revérifier les fichiers, mais Cloudflare les fait garder quatre heures (`max-age=14400`) : l’ancien code cherchait les fichiers retirés de l’ancienne colonie. Le problème disparaît seul au bout de quatre heures.
- **Correction** : à la construction, `client/outils/ranger-replay.mjs` range tous les fichiers du replay dans `/combat/<version>/`, un nom tiré de leur contenu. Les pages gardent leur adresse et ne sont jamais gardées en mémoire.
- **Vérifié en local** : le même navigateur passe de la version fea308c7 à la nouvelle sans rien vider ; changement de scène, combat au format du jeu, repli sur l’ancien replay ; svelte-check et construction propres.
- Même faiblesse, pas corrigée : les scripts de la Façonneuse (`/faconneuse/`).

**D1499 · 22/12/2026 · Replay 3D : la colonie à sa vraie taille, un nouveau bouclier, l'Essaim par les airs, des plans fixes** (Preda, 22/12 : « ton objectif c'est ameliorer les modeles 3D et scene. Il faut aussi faire des combat de zerg aerien contre la colonnie. pas besoin de laisser la camera libre, les combat peuvent etre sur plans fixe […] elles longe le bouclier plutot que l'attaquer. La colonnie devrai a etre une plus grosse echelle », puis « un plus jolie bouclier aussi »). Codé, envoyé sur `main` (test) le 22/12 avec l’accord de Preda. Aspect PROVISOIRE, à valider par Preda.
- **Échelle** : la colonie fait 300 m de large et les troupes y sont ramenées à 0,44 de leur taille. Portes, étages, garde-corps, lampes et véhicules garés suivent la même mesure.
- **Assaut du bouclier** : chaque assaillant va droit sur un point du bouclier et le frappe de face. Mesuré sur deux scènes : 218 unités relevées au contact, 184 de face, 6 qui longent encore.
- **Bouclier** : coque de cellules hexagonales, onde à chaque impact, reflets du ciel, couleur qui passe du bleu au lilas puis au rose avec l'usure, fissures, et rupture par morceaux depuis le point touché.
- **Essaim par les airs** : deux créatures nouvelles, le cracheur ailé (`cral`) et le béhémoth ailé (`beha`), avec leurs gestes. Dans le jeu, la gargouille et le cafard ailé prennent le premier dessin, l'outre le second ; la nuée garde l'ailé. Deux scènes nouvelles : « Assaut aérien » et « Assaut général ».
- **Plans fixes** : la caméra est posée à chaque plan. Le décor est peint une fois puis rafraîchi par sixièmes. Six cadrages nouveaux, dont l'assaut vu du rempart ; la caméra cherche un endroit dégagé pour ne jamais entrer dans un mur.
- **Coût** (RTX 2080 Super, 1920 × 1080, qualité 1, carte partagée avec d'autres programmes) : assaut général 13 à 17 ms contre 17,4 ; base 10,7 ms contre 16,6.
- **Vérifié** : décor gardé contre décor repeint sur les 21 scènes, sans erreur ; 34 combats au hasard : une image vide, deux instants où l'unité suivie sort du cadre ; quatre formats d'écran, qualités 0, 2 et 4 ; avant l’envoi, sur une copie propre du commit réuni avec `main` : 1 256 tests, clippy, types et construction du client sans erreur. **Pas vu** : un petit PC, un vrai téléphone.
- **Leçon** : ne pas recopier une carte d'ombre en tableau d'une image à l'autre (`blitFramebuffer` de profondeur) : la copie échoue sans erreur et peint des taches. Deux cartes lues séparément.

> Plage pleine : la suite des décisions de Code va dans **D1700–D1799** (PROVISOIRE, à confirmer par Preda).
