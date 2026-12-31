# Questions de la conversation Code

Ajouter les nouvelles questions de Code À LA FIN de ce fichier. Seules les questions qui attendent une réponse de Preda restent ici ; une fois réglées, elles partent dans `QUESTIONS-reglees.md` (règle 8 de `ORGANISATION.md`).

**Q-K217 · 16/12/2026 · Les premières de Prem's (D1136)** — Provisoire : Prem's au premier colon de la planète qui met en service un type de véhicule (les châssis s'achètent encore ; ce sera au Constructeur quand on les fabriquera). Quelles autres premières faut-il compter ? Idées : premier raid réussi, premier à finir la prise en main, premier Major, premier niveau 10 d'un bâtiment, premier ver tué, premier trésor de tempête.

**Q-K220 · 16/12/2026 · Les grades et les chapitres (D1139)** — Tu as dit que les grades se gagnent avec les chapitres de l'histoire, mais seuls le Prologue (la prise en main) et le grade Major existent ; l'ancienne histoire (HISTOIRE.md) est abandonnée. Peux-tu me donner la liste des grades (entre Recrue, Major et Capitaine) et, pour chacun, le chapitre qui le donne ? Et les chapitres : leurs noms et ce qu'il faut créer, posséder ou accomplir pour passer au suivant (BIBLE §4.1) ? En attendant, Major reste « prise en main finie + 1 500 points ».

**Q-K265 · 18/12/2026 · D'autres conseils de l'Aide de camp (D1171, Q-K237)** — Voici les idées que je propose. Lesquelles veux-tu ?
- une flotte interceptée ou attaquée : la voir, la ramener ;
- un bastion de sa région qui passe sous 30 % ou qui tombe : le ravitailler, le réparer avec ses Réparateurs ;
- une structure d'État abîmée près de la base : y mettre ses Réparateurs ;
- une couvée qui grossit près de la base ;
- un besoin du jour de la Capitale que la base peut livrer ;
- une commande de Métropole presque remplie ;
- une location de ROBX qui finit ;
- une flotte au Chantier dont la soute est vide.

Le choix « OK, compris » est gardé par le navigateur : doit-il suivre le compte ?

**Q-K272 · 18/12/2026 · Ce que donne la réputation (Q-K219, à préparer)** — Tu as dit « des bonus ou des fonctions, comme le crédit ». Je propose des paliers :
- **100** : −5 % aux enseignes de la Métropole ;
- **250** : les missions spéciales de la Capitale (mieux payées) ;
- **500** : deux fois moins de contrôles de l'inspecteur des déchets ;
- **1 000** : un badge et une place au classement de la planète ;
- **sous −100** : deux fois plus de contrôles, et la Chambre de Commerce prend 5 % de plus.

Lesquels garder ou changer ?

**Q-K326 · 20/12 · Le Labo (D1332).** 4 MW, préinstallé, hors des 12 places, niveau 1 exigé pour choisir une recherche. Quels composants chaque recherche demande-t-elle ? D'autres recherches que les profondeurs ? Le profil « sans Buggy » : surtout du bruit du simulateur, voir D1335 (moyenne 70 → 66 sur cinq graines).

**Réponse de Preda (21/12)** : « labo je sais pas encore ». En attendant, aucune recherche ne demande de composant. Les 4 MW et le niveau 1 sont gardés.


**Q-K333 · 21/12 · La faim des Marines (D1428).** Sans ration, l'état d'une escouade baisse et ses tirs avec. Peut-elle mourir de faim ? PROVISOIRE : non, elle s'arrête à 25 % d'état. Les escouades de l'État (Casernes, bastions) doivent-elles manger aussi, avec des rations que les joueurs livreraient ? PROVISOIRE : pas encore. **Répondu le 21/12 (D1431)** : la marche s'arrête à 25 % d'état, une unité meurt à 100 % de dégâts ; même fonctionnement pour celles de l'État.

**Q-K335 · 21/12 · Le Quai des véhicules (D1439).** Indispensable, il ne fait rien d'autre pour l'instant. Doit-il avoir un effet (par exemple : son niveau règle ce qu'un véhicule charge d'un coup) ? PROVISOIRE : aucun ; 200 TX, 40 kg.

**Q-K336 · 21/12 · La base et ses tourelles dans le calcul du combat (D1445).** Le replay les montre comme un seul bloc, mais le moteur leur donne encore des santés séparées : la horde abat d'abord les tourelles, qui se taisent une à une. Faut-il une seule santé dans le calcul aussi ? Proposition : oui, chaque tourelle ajoute sa solidité à la base et tire tant que la base tient, avec un rééquilibrage des hordes et des raids. **Réponse de Preda (21/12) : oui → D1454.**

**Q-K337 · 22/12 · L'alliage se façonne (D1609).** Une règle de Preda disait « un métal par pièce » (D353). La roche donne 70 % de minerai de la planète et 10 % de ferrite : tout attendait le fer. PROVISOIRE : plaque, barre, poutre, disque, demi-disque et croisillon se font en fer **ou** en lingot d'alliage, le métal de la planète. Garder ? Proposition : oui.

**Q-K338 · 22/12 · Les commandes des compagnies aux Workers (D1616).** Rien ne disait quoi fabriquer. PROVISOIRE : trois commandes à la fois (un, deux et trois jours), payées 50 à 80 % de plus que Sellr, par Coop Minière, AstroCasse et Latter Electronics ; pas livrée, une commande disparaît sans pénalité. Garder ces trois clients, et cette absence de pénalité ? Proposition : oui.

**Q-K339 · RÉPONDU le 22/12 : le plan de montage (idée 1), codé en D1628.** *Question d'origine : le mini-jeu du Constructeur (Q-ING73).* C'est le seul atelier sans jeu à lui. Maquette jouable de trois idées : `maquettes/atelier-idees/constructeur` (page privée « Constructeur — trois idées de jeu »). **1. Plan de montage** : on donne chaque étape à un bras, dans le bon ordre, et on voit la machine se construire ; on gagne du temps (Buggy : 2 h à l'usine, 1 h 26 au mieux). **2. Implantation** : on range les organes dans le véhicule ; on gagne un meilleur objet, mais les objets ne se valent plus, donc combats, prix et Entrepôt à revoir. **3. Câblage** : on relie des bornes sans croiser ; on gagne des matières, mais le tableau ne se rejoue pas. Laquelle ? Proposition : la première. Rien n'est codé dans le jeu avant la réponse.

**Q-K340 · 22/12 · Qui vend les minerais rares (D1630).** Les processeurs, robots et machines de Gen III à V en demandent : titane, lithium, terres rares, uranium, or, platine et diamants. Les flottes en ramènent. PROVISOIRE : Coop Minière en vend aussi, cher, pour qui n'a pas de flotte. Garder ? Proposition : oui (deux voies partout).

**Q-K342 · 23/12 · Les fenêtres de saut court (D1563).** Provisoire : une fenêtre de 3 à 4 h par jour vers chaque planète, un saut de 30 minutes environ au plus près, 2 à 3 h au plus loin. Est-ce le bon rythme pour le pillage, ou faut-il des fenêtres plus courtes ou plus nombreuses ?

**Q-K343 · RÉPONDU le 23/12 : « il ne faut pas payer le joueur ». Une quête à la place : la toxine portée au nid (D1588).** *Question d'origine : Les préparatifs de la première horde rapportent chacun 250 TX et coûtent moins : on les prend toujours tous, ce n'est pas un choix. Proposition : n'en laisser choisir que deux sur trois, avec la même prime.*

**Q-K344 · RÉPONDU le 23/12 : « ok ». La saison et le jour seulement (D1584).** *Question d'origine : Elle court treize fois plus vite que les « min » et les « /h » du jeu (7 jours réels = 90 jours de jeu, D831) : deux joueurs neufs y ont vu une erreur. Proposition : n'écrire que la saison et le jour (« Printemps, J89 »). Rien n'est changé en attendant.*

**Q-K345 · RÉPONDU le 23/12 : « ok ». L'épreuve de ligue garde la Façonneuse (D1585).** *Question d'origine : L'épreuve de ligue (à l'EDG, D1550) et la commande spéciale (page de la Façonneuse, D1636) posent toutes deux un casse-tête à la Façonneuse chaque semaine : la première donne des étoiles à la planète, la seconde des TX. Garder les deux, ou un seul ? Proposition : l'épreuve de ligue garde la Façonneuse ; les commandes spéciales restent à l'Assembleuse et au Constructeur.*

**Q-K346 · RÉPONDU le 23/12 : « non ». Aucun avantage de jeu par planète ; ne pas le reproposer.** *Question d'origine : Le choix est définitif, mais Teide, Aliare et Celean ne diffèrent que par leur carte et leur minerai exotique. Leur donner à chacune un petit avantage de jeu, écrit au largage ? Proposition : oui, un seul par planète, léger, trouvé avec Preda.*

**Q-K347 · RÉPONDU le 23/12 : « Enceinte ouverte ».** Le bouclier du Superviseur. *Question d'origine : deux essais montrés à Preda (D1710) : (1) une paroi collée à la silhouette, socle et tour ; (2) une enceinte autour du socle, ouverte en haut, la tour dépasse. Proposition : l'essai 2, déjà en place (la tour reste visible, l'essai 1 garde une allure de cloche).*

**Q-K348 · 23/12 · Ce que rapporte une étape de la toxine (D1588).** Rien n'est payé : chaque étape ne donne que de la réputation (15, 30, 60) et la suite de la quête. Suffit-il de la réputation, ou la couvée mère doit-elle laisser un trophée (un objet, un titre, une médaille), jamais des TX ? Proposition : un seul trophée, à la couvée mère. Rien n'est ajouté en attendant.

**Q-K350 · 23/12 · Les chiffres des métiers (D1801 à D1821).** Tous dans `donnees/metiers.toml`, et pour les missiles et les contre-mesures dans `production.toml` et `flottes.toml`. Ils reviennent à Claude, mesurés au banc `banc_raider` ; à revoir quand de vrais joueurs auront joué ces ligues.

**Q-K351 · 23/12 · Une opération commune et des quêtes de ligue.** Le premier plan proposait une opération de la semaine jouée ensemble par le Raider, le Support et le Logistic, et des quêtes propres à chaque ligue. La réponse de Preda du 23/12 n'en parle pas. Proposition : attendre que les trois métiers aient été joués, puis en reparler. **24/12 : l'opération est codée en local (D1829), choix PROVISOIRE fait pendant la nuit en autonomie ; Preda peut la garder, la changer ou la retirer.** Les quêtes propres à chaque ligue ne sont pas codées.

**Q-K352 · 23/12 · Un Raider qui perd son raid doit-il pouvoir se replier ?** Aujourd'hui, un raid perdu se bat jusqu'au dernier véhicule et la soute est perdue. Sans salve de missiles avant, seuls des Cuirassés gagnent contre une colonie défendue : sept Bombardiers ne rapportent rien, même au niveau 5. Proposition : un repli automatique quand la flotte est à moitié détruite, la même règle pour tous : elle rentre avec un peu de butin, selon les dégâts faits. Rien à choisir ni à commander, avant ou pendant (refusé le 22/12) : le combat reste un replay. Rien n'est codé.

**Q-K353 · 24/12 · L'opération de la semaine vise-t-elle autre chose que des Superviseurs ?** (D1829) Aujourd'hui, seulement eux : chaque planète en a assez, et aucun colon n'est privé de sa Métropole. Proposition : garder les Superviseurs, et ajouter mines et barrages quand il y aura plus de joueurs.

**Q-K354 · 24/12 · Le doute sur l'éclaireur.** (D1830) En route, un éclaireur ressemble à un raid : le Support qui l'arrête touche sa prime, et celui qui se déplace pour rien perd son carburant. Proposition : garder ce doute, c'est lui qui donne un choix aux deux camps.

**Q-K355 · 24/12 · Les portées des radars.** (D1837, D1839) Détecteur du Raider : 70 km pour 900 TX, 140 km pour 2 800 TX. Radars du Support : 1,5 fois plus loin, jusqu'à 2 fois avec son bâtiment Radar. Ces chiffres reviennent à Claude, mesurés ; à revoir quand de vrais joueurs s'en seront servis.

**Q-K356 · 24/12 · Le détecteur du Raider doit-il aussi sentir les plateformes du Support ?** (D1837) Aujourd'hui non : le Raider voit les Superviseurs, jamais les plateformes. Proposition : garder la surprise, c'est l'arme du Support.

**Q-K357 · 24/12 · Le couvert du temps et la chance d'un Superviseur.** (D1841, D1842) Largeur des brouillards, tempêtes et aurores qui cachent ; chance entière au bout de 30 km sous les yeux d'un Superviseur. Chiffres de Claude, mesurés ; à revoir après des parties réelles.

**Q-K358 · 24/12 · Les chiffres des missiles.** (D1844 à D1846) Durée du vol, portée et vitesse des courtes distances, prime par missile abattu, dégâts sur une flotte, une horde et une couvée. Chiffres de Claude ; à revoir après des parties réelles.

**Q-K360 · 23/12 · Les prix du mécha (D1652).** Prix, recettes et niveaux requis des quinze pièces, dans `metropole.toml` et `production.toml`. Ils reviennent à Claude, mesurés au simulateur ; à revoir quand de vrais joueurs auront équipé leur mécha.

**Q-K361 · 24/12 · Le métier du Trader et celui du Logistic.** (D1848, `PLAN-TRADER-LOGISTIC.md`) Le Trader vit de tournées entre Métropoles dont les prix bougent ; le Logistic compose un train de plusieurs charges pour l'État et les colons ; le Support peut les escorter contre une part de la paie. Est-ce bien ces deux métiers que tu veux ? Proposition : oui, codés en quatre lots, en commençant par le trou de l'exotique et le Logistic. **Réponse de Preda (24/12, D1849)** : pas d'Iris pour l'instant ; le Trader se développe avec la Bourse, les actions des compagnies des Métropoles, des cours légèrement différents d'une planète à l'autre et des monnaies différentes. Rien dit sur le Logistic : la proposition tient (carnet de l'État, train à plusieurs charges). **Réponse de Preda (25/12)** : « Envoie puis Logistic » ; codé en D1859.

**Q-K362 · 24/12 · Les petites compagnies (D1856).** Les vingt-sept noms (`fr.json`, `bourse.locales`) sont de Claude : Preda peut en changer. Les chiffres reviennent à Claude (`ligues.toml`, `[bourse.locales]`), à revoir quand de vrais joueurs auront joué.

**Q-K363 · 25/12 · Les chiffres des tournées (D1859).** Paie, délais, nombre de demandes par jour, minutes de manœuvre : décidés par Claude et mesurés (`ligues.toml`, `[tournees]`), à revoir quand de vrais joueurs auront joué.

**Q-K364 · 25/12 · Les chiffres des pannes, de l'entretien et de l'escorte (D1860 à D1862).** Fréquence et besoins des convois, durée et nombre des contrats, parts de l'escorte : décidés par Claude et mesurés ; à revoir après les premiers essais de vrais joueurs.

**Q-K366 · 25/12 · Qui rachète ce que Sellr ne prend plus (D1770).** Lingots, pièces, machines et équipements vont à AstroCasse ; les denrées et le compost ne se revendent plus. PROVISOIRE : garder. D1785 (26/12) : Sellr reprend aussi les coulées de la Fonderie.

**Q-K367 · 26/12 · Les chiffres de l'argent confié à un Trader (D1865).** Durée, montants, moitié suivie, plafond de 25 %, part de 30 % : décidés par Claude et mesurés ; à revoir après les premiers essais de vrais joueurs.

**Q-K368 · 26/12 · Les réponses des imprévus ne disent plus ce qu'elles rapportent (D1781).** Le prix reste écrit, le reste se découvre, comme dans Until Dawn. PROVISOIRE : garder.

**Q-K369 · 26/12 · Les entreprises des bâtiments que Preda a laissés vides (D1788).** PROVISOIRE : CoyoTech à la Centrale, AstroCasse au Spatioport. Quai, Fonderie, Chantier et Labo n'en ont pas : les moules (Fonderie), la presse et le Packageur (Chantier) attendent au Bazar ; rien ne se vend pour le Quai ni le Labo. Quelles entreprises, et quels noms ? **Répondu le 26/12/2026 (D1789).**

**Q-K377 · 27/12 · Les noms des entreprises (D1798).** PROVISOIRE : Kasstou (la casse), Kaross (véhicules, ex-AstroCasse), Uziné (Façonneuse), Vissay (Assembleuse), Kimonte (Constructeur), Fuzyon (Fusionneur), Débarq (Quai). Preda peut en changer.

**Q-K378 · 27/12 · Une escouade aussi a besoin d'une arme et de munitions (D1792).** Preda n'a parlé que des véhicules. PROVISOIRE : même règle pour les Marines.

**Q-K379 · 28/12 · La prise en main raccourcie (D2005).** PROVISOIRE : Sellr n'y apparaît plus et le Canal Radio n'est plus présenté ; le joueur les découvre en jeu libre. Preda juge en jouant s'il manque quelque chose.

**Q-K380 · 28/12 · L'enjeu du prologue.** Le joueur sort d'un vaisseau prison sans savoir pourquoi on le libère ni ce qu'il y gagne. L'ancienne histoire (D543) est abandonnée : à Preda de donner la raison, en une phrase, sur la fiche de sortie. **Répondue le 28/12 : fin de peine (D2009).**

**Q-K381 · 29/12 · De petits groupes de l’Essaim qui surprennent.** Demande d’un joueur, relayée par Preda : dès le grade Major. Rien n’est codé. Proposé : une flotte en route près d’une couvée peut croiser 3 à 8 bestioles, une fois par jour au plus, jamais à la colonie ; combat vu en replay, dégâts légers, un peu de biomasse. **Répondue le 29/12 : D2032.**

**Q-K382 · 29/12 · Les réglages des petits groupes de l’Essaim (D2032).** PROVISOIRE : 8 groupes par planète, 3 à 8 bêtes, 40 TX par bête, 2 h pour prendre la mission. Reste à Preda : les réserver aux joueurs à partir d’un grade, ou non (aujourd’hui : tous, dès la fin de la prise en main).

**Q-K383 · 29/12 · Ce qui sort encore de nulle part (D2033).** Trois choses : 1. les entreprises des Métropoles vendent sans stock ; 2. les primes des Métropoles ne sortent d’aucune caisse ; 3. les épaves, convois et camps sont créés avec leur contenu. **Le point 2 est réglé le 29/12 (D2034).** Restent aussi, vus ce jour-là : ce que gagne le Trésor d’une planète à l’opération de la semaine et à la guerre des drapeaux, et le prêt de départ de Floresance. Proposé pour la suite : les convois et les camps remplis par de vraies pertes (trains, flottes, hordes) ; puis un vrai stock pour les entreprises, le plus gros chantier car il touche tous les prix.

**Q-K384 · 29/12 · Les choix des lots 2 à 5 de l'audit (D2037 à D2053).** PROVISOIRE, tout est codé ainsi : 1. abri de 72 h, perdu dès qu'on attaque ; 2. pause de 24 h après deux raids réussis contre la même colonie ; 3. la Gen II vendue par l'État au double de sa valeur quand aucun Worker n'en propose ; 4. planète perdue : la colonie part avec tous ses biens ; 5. vacances de 3 à 14 jours, une fois par mois, l'Essaim attaquant toujours ; 6. inviter un ami ne rapporte rien ; 7. une saison ne donne qu'une place au palmarès : un badge demanderait une image. Preda peut changer chacun.

**Q-K385 · 29/12 · Outils d'équipe (D2055, D2056).** PROVISOIRE : 1. le joueur n'est pas prévenu quand l'équipe ouvre sa partie ; 2. avant l'ouverture au public, une page « vie privée » devra dire que l'adresse de connexion est gardée 30 jours, brouillée, contre les comptes multiples.

**Q-K386 · 31/12 · Les chiffres des retours du 31/12 (D2070 à D2078).** PROVISOIRE : 1. deux heures réelles pour déposer des survivants, sans punition ; 2. un véhicule léger dans un camp sur trois, un blindé dans un sur cinq ; 3. butins de 10 à 15 kg ; 4. le filon (800 kg) et l'astéroïde (3 500 kg) gardent leurs grosses quantités : confirmé par Preda le 31/12 (« filon et astéroïde ne changent pas »).
