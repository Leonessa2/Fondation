# Décisions D1800 à D1899 — Branche « raider-support »

Ajouter les nouvelles décisions de cette plage À LA FIN de ce fichier. Plage prise par Code le 23/12/2026 pour les ligues Raider, Support et Logistic. Le plan : `PLAN-RAIDER-SUPPORT.md`. Branche `raider-support` (dossier `code-raider`) ; D1800 à D1821 envoyées sur le site de test le 23/12 avec le replay 3D (D1720), rien en production. Règles chiffrées : `donnees/metiers.toml`, toutes PROVISOIRES (Q-K350).

**D1800 · 23/12/2026 · Les rôles des ligues** (Preda, 23/12 : « le raider es un attaquant, le support es sont contraire un defenseur […] le logistic va transporter, ravitailler, réparer les flottes »).
- Le premier plan (Raider contre l'Essaim, Support mécanicien du front) est abandonné.
- Raider : piller la planète voisine, vivre du minerai exotique. Support : intercepter, protéger les colonies et les bastions de sa planète, vivre de la marchandise reprise et des primes. Logistic : transporter, ravitailler, réparer.

**D1801 · 23/12/2026 · Raider : des flottes un peu plus grosses.** 25 % de véhicules de plus que les places du Spatioport, arrondi au-dessus (2 → 3, 4 → 5, 12 → 15).

**D1802 · 23/12/2026 · Raider : l'exotique d'abord.** En raid, il charge l'exotique de la planète avant les autres minerais. Sa vente existait déjà : cours élevé loin de l'origine, qui baisse à mesure qu'on vend.

**D1803 · 23/12/2026 · Raider : la route discrète.**
- Avant de partir, l'écran compare deux routes, avec la durée et la chance d'être repéré de chacune : tout droit, ou la route discrète.
- La route discrète contourne les Superviseurs quand un détour aide (au plus 2,5 fois la ligne droite) et la flotte y roule en silence : chaque Superviseur ne garde que la moitié de sa chance de la repérer, et elle avance à 75 % de son allure. Mesuré : le détour seul ne ramenait le risque que de 48 à 39 %, trop peu pour un choix.
- Les plateformes du Support (D1812) ne sont jamais annoncées au Raider.

**D1804 · 23/12/2026 · Raider : la salve du Lance-missiles sur une colonie.**
- Une flotte à lui, en escale sur la planète, désigne la colonie. La salve part sur le bouclier ou sur les flottes en renfort. 4 missiles, un de plus tous les 10 niveaux, une heure de recharge ; les contre-mesures de la colonie en arrêtent.
- La fiche d'une colonie ennemie montre son bouclier et ses renforts au Raider.

**D1805 · 23/12/2026 · Raider : piller une mine ennemie.** 60 kg d'exotique par point d'état ôté, dans la limite de la soute et du stock de la mine, qui perd la roche. Banc `banc_pillage_d_une_mine`.

**D1810 · 23/12/2026 · Support : la prime de défense** (Preda : « il a des prime de sa league pour chaque % qu'il es arriver a enlever a la flotte assailant »).
- 2,5 TX par point d'état ôté aux véhicules du pillard d'une autre colonie, en interception ou en renfort. Rien pour sa propre base.
- Toujours moins que la réparation du pillard (3 TX le point) : deux joueurs d'accord y perdent. Essai `la_prime_reste_sous_la_reparation`.

**D1811 · 23/12/2026 · Support : la marchandise reprise.** Un pillard chargé qui s'échappe laisse la même part de son butin que l'état perdu. Le Support l'emporte.

**D1812 · 23/12/2026 · Support : les plateformes de surveillance.** Une flotte arrêtée laisse un Radar de sa soute. Il voit les pillards dans son rayon pour toute la planète. Trois à la fois, sept jours, puis le Radar est perdu ; jamais à moins d'un demi-rayon d'une autre. Aucun objet nouveau.

**D1813 · 23/12/2026 · Support : l'appel de la Capitale.**
- Quand une horde marche sur un bastion, l'Aide de camp du Support montre le plus abîmé.
- La Capitale paie ses réparations, 150 TX par point d'état épargné au bastion et 12 TX par bête de plus abattue. Le combat est rejoué sans lui pour savoir ce qu'il a changé.
- Mesuré (banc `soutien_d_un_bastion`, 380 bêtes) : de deux à huit véhicules y tombent presque toujours. Sans les réparations payées, le Support y perdait à chaque fois.

**D1814 · 23/12/2026 · Logistic : le dépannage.**
- Une flotte arrêtée loin de sa base, abîmée ou presque vide, appelle un Logistic en un clic ; le prix au plus est affiché avant. Il la voit sur la carte, la rejoint, et la répare et la ravitaille avec ce qu'il a en soute.
- 30 points par plaque. La flotte paie 5 TX le point (3 à la base), 0,6 TX le kg de carburant, 1,5 TX le kg de munitions. Les TX passent d'un joueur à l'autre : rien n'est créé.
- Une plaque vendue rapporte plus que la prime du Support pour les points qu'elle rend : Support et Logistic d'accord ne fabriquent pas de TX. Essai `un_depannage_ne_cree_pas_de_tx`.

**D1815 · 23/12/2026 · Les cadeaux d'adhésion suivent les rôles.** Support : un Chasseur, l'atelier du radar de bord, deux Radars. Logistic : le plan du train et le Ravitailleur, qui était au Support. Rien n'est repris à ceux qui sont déjà servis.

**D1816 · 23/12/2026 · Raider : des missiles Gen I et Gen II** (Preda, 23/12 : « les raider auront des missiles de differente generation (on va ce contenté de gen.1 et gen.2 pour l'instant) pas besoin de leur faire un look different pour le replay »).
- Le Lance-missiles se charge depuis sa page, l'inventaire ou la fiche du missile. Une salve part tout entière dans la génération choisie (sans choix : la plus haute chargée).
- Puissance 60 (Gen I) et 100 (Gen II) : 12 et 20 PV de bouclier par missile. Même apparence au replay. PROVISOIRE.

**D1817 · 23/12/2026 · Le système contre-mesure du Périmètre** (Preda : « on va ajouté un systeme contre mesur dans les perimetre qui sera semblable au bouclier […] qui doit etre ravitailler avec des missile contre mesur pour fonctionner. ils ce declencheront quand des missiles de raider attaqueront »).
- Une catégorie du Périmètre sans ligne, présentée comme le bouclier : armer ou désarmer, courant, magasin, ravitailler. 6 places, une de plus tous les 5 niveaux, 3 MW une fois armé et chargé.
- Il part seul : une contre-mesure par missile qui arrive, la plus haute génération d'abord. À génération égale, 60 % d'arrêts ; 85 % pour une Gen II contre un missile Gen I, 35 % pour une Gen I contre un missile Gen II.
- Le Raider voit d'avance s'il est armé, pas ce qu'il contient. Le journal du défenseur prévient quand il est à sec. PROVISOIRE.

**D1818 · 23/12/2026 · Plus de contre-mesures au Lance-missiles** (Preda : « les missile contre mesur vont disparaitre du lance missile »). Celles qui y étaient passent au magasin du Périmètre, le surplus à l'Entrepôt : rien n'est perdu. Les véhicules équipés gardent les leurs, pour les combats entre flottes.

**D1819 · 23/12/2026 · Le système répond aussi aux missiles d'une flotte.** Une flotte qui raide avec des missiles à bord déclenche le système de la colonie, comme une salve ; ce qu'il tire quitte son magasin. Avant, il ne servait que contre les salves tirées de loin. Le replay les montre (`Tir.contremesure` = l'unité « bat » de la colonie).

**D1820 · 23/12/2026 · Des contre-mesures sur les structures de l'État** (Preda, 23/12 : « donner la possibiltié d'installer des contre mesure aux bastions, aux Superviseurs, à la Métropole, à la Capitale et barrages, et laisser les mines, raffineries, usines, résidences sans protection »).
- Une flotte arrêtée devant la structure y pose ses contre-mesures, tout ce qui tient, la plus haute génération d'abord. Le Trésor de la planète paie 100 TX par Gen I et 200 TX par Gen II, dans la limite de sa caisse. Elles sont à l'État : personne ne les reprend.
- Places : Superviseur 6, barrage 8, bastion 10, Métropole 12, Capitale 18. Mines, raffineries, usines, habitations : aucune. PROVISOIRE.
- Gardées par le serveur pour toute la planète (table `contremesures_etat`, migration 0090), chaque dépôt inscrit au registre de l'État. Une structure tombée, infestée ou prise ne tire pas.

**D1821 · 23/12/2026 · Raider : des cibles faciles et des cibles difficiles** (Preda : « Les Raiders auraient ainsi des cibles faciles et des cibles difficiles »).
- La salve du Lance-missiles (D1804, même recharge d'une heure) peut viser une structure de l'État d'une planète où une flotte du Raider est en escale. Avant, elle ne visait que les couvées et les colonies.
- Points d'état ôtés par missile, Gen I et Gen II : mine, raffinerie, usine, habitations 1,2 et 2 ; Superviseur 0,9 et 1,5 ; barrage et bastion 0,6 et 1 ; Métropole 0,5 et 0,8 ; Capitale 0,4 et 0,6. PROVISOIRE.
- Les missiles n'achèvent rien : ils s'arrêtent à 25 % d'état, et à 50 % pour un barrage, qui ne cède donc jamais aux missiles seuls (D1000 : il faut une flotte et une charge de brèche).
- Repères : 8 Cuirassés ôtent 11 points à une mine, une salve de 5 missiles Gen II en ôte 10. Un Superviseur reprend 4 points par heure : armé, il tient tête à un Raider seul ; sans rien, il s'use.
- Les bastions de la planète visitée sont maintenant sur la carte, avec leur attaque par une flotte, que le serveur acceptait déjà (D862).
- Une flotte qui attaque une structure avec des missiles à bord déclenche aussi son système ; la réserve du départ est gardée avec l'attaque, pour que le retour rejoue le même combat.
- PNN annonce chaque salve à la planète visée. Les Raiders voient l'état de la cible et si elle est armée, pas combien elle en a.

**D1822 · 23/12/2026 · Raider : une petite flotte gagne sa vie sur les mines** (Preda, 23/12 : « Oui, règle les gains »).
- Avant : 60 kg d'exotique par point d'état ôté à une mine. Trois Chasseurs y perdaient 633 TX par jour, quatre Bombardiers en gagnaient 1 283.
- Maintenant : 230 kg × points ^ 0,6. Le premier point donne 230 kg, 5 points 604, 10 points 916, 30 points 1 770.
- Les points se comptent **sur toute la journée du joueur** (heure de Paris), pas attaque par attaque. Sinon, couper sa flotte en morceaux rapportait presque le double, pour bien plus de clics. En une flotte ou en cinq, le gain est le même (essai `les_petites_flottes_gagnent_le_plus`).
- Une très grosse flotte gagne un peu moins qu'avant : quinze Cuirassés, 14 650 TX par jour au lieu de 19 800. Un Chasseur ou un Bombardier seul y perd toujours.

**D1823 · 23/12/2026 · Support : garder un bastion paie enfin.**
- Avant : 12 TX par bête de plus abattue. Garder un bastion ne payait même pas les munitions : trois Bombardiers y perdaient 59 TX par jour, trois Cuirassés en gagnaient 105.
- Maintenant : 900 TX × racine carrée des bêtes de sa journée : 900 TX pour une bête, 2 850 pour 10, 6 360 pour 50. Les points d'état épargnés au bastion restent à 150 TX, les réparations restent payées.
- À plusieurs Supports, chacun a ses premières bêtes : s'entraider rapporte. Deux flottes du même joueur comptent comme une seule (essai `la_journee_du_support_se_compte_en_tout`).

**D1824 · 23/12/2026 · Support : la ligue paie aussi les réparations d'une interception ou d'un renfort.**
- Au prix de la base, à la même condition que la prime : le pillard en voulait à la colonie d'un autre. Le journal et le rapport disent combien. Avant, trois Chasseurs touchaient 984 TX et en payaient 701 de réparations.
- La prime reste sous le prix de la réparation du pillard : deux joueurs d'accord y perdent toujours.
- Une fuite bouchée : une unité à pied blessée guérit seule et ne coûte rien. Elle ne compte plus, ni dans la prime ni dans les réparations, sauf si elle meurt.

**D1825 · 23/12/2026 · Le simulateur connaît les deux métiers** (règle D921).
- `simuler --metiers` : la journée d'un Raider et d'un Support, par niveau de Spatioport et par véhicule, avec les combats et les règles du jeu. Une seconde de calcul. Hypothèses : trois connexions par jour, donc trois attaques de mine ; 1,35 horde par jour sur un bastion.
- Dans la simulation normale, le Raider et le Support achètent des véhicules avec ce que leur base leur laisse, puis les font travailler. Le Raider simulé renonce au raid où il perdrait toute sa flotte.
- **Une erreur corrigée** : la veille, le métier du Support et du Raider avait été comparé à 8 500 TX par jour pour un Worker de niveau 10. C'était presque tout son minerai, que chaque ligue extrait aussi. Son métier seul (atelier et commandes) vaut 2 650 à 4 000 TX par jour à ce niveau : c'est la cible retenue.

| TX par jour, réparations, munitions et carburant payés | Raider, mines : avant | maintenant | Support, bastion : avant | maintenant | Une interception |
|---|---|---|---|---|---|
| Niveau 5, Chasseurs (3 · 2) | −633 | 720 | −75 | 920 | 697 |
| Niveau 5, Bombardiers | 402 | 2 281 | −42 | 1 617 | 393 |
| Niveau 10, Chasseurs (4 · 3) | −377 | 1 260 | −114 | 1 049 | 990 |
| Niveau 10, Bombardiers | 1 283 | 3 340 | −59 | 2 057 | 605 |
| Niveau 10, Cuirassés | 6 458 | 7 810 | 105 | 3 770 | 885 |
| Niveau 30, Bombardiers (7 · 5) | 3 672 | 5 410 | −108 | 2 697 | 944 |
| Niveau 30, Cuirassés | 10 680 | 10 343 | 193 | 4 848 | 1 465 |
| Niveau 100, Cuirassés (15 · 12) | 19 793 | 14 652 | 1 192 | 9 563 | 3 663 |

Entre parenthèses, les véhicules qu'on peut avoir : Raider · Support. Une interception demande un pillard : elle s'ajoute, elle n'est pas dans la journée.

**D1826 · 23/12/2026 · Explorer ne rend plus millionnaire** (Preda : « Vérifier les pompes Gen II trouvées en explorant »).
- **Le constat était pire que prévu.** Un conteneur trouvé par Savanah donnait des pompes dont le nombre et la génération montaient avec le Commandement (D631). Le retour des Gen III à V avec leur prix de rachat (D1630, 22/12) l'a fait s'emballer : au niveau 20, 11 pompes Gen V, soit 149 000 TX le conteneur, contre 1 800 TX pour une épave.
- **Une erreur de la veille corrigée** : Sellr rachète aussi les pompes Gen I (228 TX, D1604). Le joueur simulé, lui, laissait les conteneurs dès qu'il avait une pompe : les simulations d'avant cachaient donc le problème. Il les ramasse maintenant.
- **Maintenant** : une pompe Gen I jusqu'au niveau 9, Gen II à partir du niveau 10 (la Centrale s'en sert au niveau 8), jamais au-dessus : les Gen III à V se fabriquent chez les Workers. Leur nombre monte plus lentement : 1 jusqu'au niveau 16, 2 au niveau 20, 4 au niveau 50, 7 au niveau 100. Les matières (ferraille, plaques, teidite, carburant) ne changent pas.
- Essai `un_conteneur_vaut_une_epave` : à tous les niveaux, un conteneur reste proche d'une épave, et rien ne dépasse la Gen II.
- Mesure : `simuler --trouvailles` (quelques secondes), avec le vrai moteur.
- Parties simulées de dix jours, trois tirages, TX en caisse à la fin, avant puis maintenant : acharné 184 000 à 224 000, puis 1 000 à 14 800 ; régulier, Trader et Logistic 58 000 à 75 000, puis 9 700 à 17 300 ; Support 18 000 à 64 000, puis 12 300 à 15 600 ; Raider 18 000 à 37 000, puis 3 100 à 7 200. Le niveau de base à la fin reste à peu près le même (quatre niveaux d'écart au plus, dans les deux sens) : ce surplus de TX ne servait pas à construire plus vite.
- Les pompes Gen III à V déjà trouvées restent aux joueurs. PROVISOIRE : les chiffres.

| Commandement | Un conteneur : avant | maintenant | Une épave | Dix jours de sorties, TX par jour : avant | maintenant |
|---|---|---|---|---|---|
| 0 | 278 | 278 | 273 | 6 308 | 6 308 |
| 5 | 2 540 | 278 | 546 | 17 843 | 7 300 |
| 10 | 12 921 | 971 | 1 164 | 47 468 | 11 614 |
| 20 | 149 147 | 1 757 | 1 766 | 289 322 | 13 237 |
| 30 | 217 103 | 1 963 | 3 086 | 353 712 | 15 829 |
| 50 | 352 603 | 3 623 | 4 361 | 394 515 | 17 079 |

Les sorties : trois de trente minutes par jour, en Buggy avec une soute de niveau 30, tout ramassé et tout revendu. Avec la soute d'usine, 4 200 à 6 700 TX par jour à tous les niveaux ; avant, jusqu'à 24 400.

**D1827 · 24/12/2026 · Une attaque sur l'État se voit venir et s'arrête en route** (Preda, 23/12 : le Support « va chercher à intercepter » ; 24/12 : « améliore pour que ce soit digne d'un triple A »).
- Avant, un sabotage se jouait à l'instant du départ : personne ne pouvait le voir ni l'arrêter. Le Support n'avait donc rien à faire contre l'attaque la plus courante du Raider.
- **Maintenant** : la flotte roule jusqu'à la structure (Superviseur, mine, barrage, Métropole, Capitale, bastion) et le combat se joue à l'arrivée. Repérée comme un raid, elle s'affiche sur la carte avec son heure d'arrivée. Un colon peut l'intercepter ou envoyer une flotte défendre la structure ; l'attaquant peut faire demi-tour.
- Tombée en route, la flotte n'abîme rien. PNN ne parle qu'après le combat, et nomme celui qui l'a arrêtée.
- Sur la carte, la fiche du pillard met côte à côte, pour chaque flotte, « Intercepter » avec l'heure de la rencontre et « Défendre ».
- **Un défaut du jeu en ligne corrigé** : un Raider vu seulement par une plateforme de surveillance s'affichait, mais ne s'interceptait pas.
- **Une fuite corrigée** : le compte des sabotages de la journée incluait des attaques encore en route.
- Essais `une_attaque_sur_l_etat_s_intercepte`, `une_attaque_sur_l_etat_fait_demi_tour`. Migration 0091.

**D1828 · 24/12/2026 · Un renfort arrivé à temps se bat, compte et se paie.**
- Une flotte envoyée défendre une structure se bat à ses côtés si elle arrive avant l'attaque. La ligue Support la paie comme une interception : sa prime par point d'état ôté, et ses réparations.
- Le défenseur a son propre rapport et son replay, avec ce que la structure aurait perdu sans lui (le serveur rejoue le combat sans sa flotte).
- Essai en vrai : quatre véhicules contre le Superviseur 1, défendu par deux Chasseurs et un Cuirassé. Le Superviseur a perdu 0,1 point au lieu de 1,7 ; prime de 1 682 TX, dont 900 de réparations.
- Essai `un_renfort_arrive_a_temps_compte_et_se_paie`.

**D1829 · 24/12/2026 · L'opération de la semaine** (Q-K351 ; PROVISOIRE, à valider par Preda).
- Le rendez-vous commun des Raider, Support et Logistic, premier onglet de l'EDG. Chaque planète ouverte attaque un Superviseur désigné chez une voisine et défend le sien contre l'autre ; adversaire et cible changent chaque semaine.
- **Objectif** : 8 points d'état à ôter par colon actif de la planète qui attaque, entre 40 et 600, fixé à l'ouverture. Atteint : l'opération est gagnée tout de suite. Sinon, la défense l'emporte à la clôture.
- **Points** : 10 par point ôté à la cible, 15 par véhicule attaquant mis de 100 à 0 %, 15 par véhicule réparé de 0 à 100 % par un Logistic, 5 par contre-mesure chargée. Trois étoiles à 50, 200 et 500 points, payées 400, 800 et 1 600 TX, une fois par semaine.
- **Trésor public** : 4 000 TX pour la planète qui l'emporte, rien si personne n'a combattu. Aucun autre avantage par planète.
- Une première version payait dix fois plus la défense que l'attaque. Mesuré avec `simuler --metiers` puis réglé : au niveau 10, une attaque vaut 25 à 56 points et une défense 58 ; au niveau 30, 46 à 98 contre 97.
- Les sommes sont fixes, les mêmes au niveau 10 et au niveau 100 : elles ne creusent pas l'écart.
- Écrans : la page avec la vraie carte des deux cibles, un bandeau sur la base des trois ligues, un repère animé sur la carte, PNN à la fin. Un Support voit d'abord ce qu'il défend.
- Essais `l_operation_de_la_semaine_se_gagne_ensemble`, `l_operation_tenue_paie_la_defense`, `des_contre_mesures_comptent_pour_l_operation`. Migration 0092. Chiffres dans `donnees/operation.toml`.

**D1830 · 24/12/2026 · L'éclaireur du Raider** (PROVISOIRE, à valider par Preda).
- Avant, un Raider attaquait à l'aveugle : il ne voyait que le bouclier et les renforts. Il peut maintenant envoyer une flotte armée, en escale, observer une colonie par la route discrète.
- Elle ne tire pas. Elle note l'état, le bouclier, les tourelles par type, les gardes, les véhicules, et le stock en ordre de grandeur (un seul chiffre : 3 456 kg se lit « environ 3 t »), puis rentre à l'escale. Ce qu'elle a vu reste 24 h sur la fiche de la colonie.
- **Le doute est voulu** : en route, rien ne distingue un éclaireur d'un raid, ni sur la carte ni dans l'alerte du Support. Intercepté, il n'a rien vu. La colonie n'apprend sa visite que si elle l'a repérée.
- Observer ne compte pas dans le délai entre deux raids.
- Essais `l_eclaireur_note_et_rentre`, `un_eclaireur_observe_une_colonie_sans_combattre`. Aucune migration.

**D1831 · 24/12/2026 · Une mine pillée se paie au retour** (PROVISOIRE, à valider par Preda).
- Avant, le Raider qui pillait une mine de l'État était rendu à son escale aussitôt : personne ne pouvait lui reprendre l'exotique. Après un raid sur une colonie, lui, rentrait déjà par la route.
- **Maintenant** les deux se ressemblent : la flotte rentre par la même route, chargée, à l'allure de sa charge. Tant qu'elle n'est pas à son escale, un colon peut lui couper la route. Un Support reprend alors l'exotique, en plus de sa prime.
- Le rapport du Raider dit ce qu'il emporte, celui du Support ce qu'il a repris. PNN, l'Historique et le Canal Radio distinguent un pillard arrêté avant son attaque d'un pillard rattrapé au retour (avant, ils disaient toujours « il rentre sans raider »).
- Essai en vrai : quatre véhicules pillent 241 kg à la mine ferrifère d'Aliare. Deux Chasseurs les blessent, puis deux Chasseurs et un Cuirassé les arrêtent : 241 kg repris et 500 TX de prime, dont 375 de réparations.
- **Gains du Raider réglés** : une attaque roule environ 20 minutes à l'aller et 25 au retour. À trois connexions par jour, il en lance deux fois moins qu'avant (le joueur simulé l'a appris), et gagnait 25 à 30 % de moins. Le premier point ôté à une mine rapporte maintenant 330 kg au lieu de 230, et les suivants baissent un peu plus vite. Par jour, réparations payées : 3 714 TX au niveau 10 avec quatre Bombardiers (3 340 avant), 5 414 au niveau 30 avec sept (5 410 avant), 12 526 au niveau 100 avec quinze Cuirassés (14 652 avant). Les petites flottes y gagnent, l'écart se resserre.
- Carte : la fiche ne passe plus sous les boutons du bord gauche ; « Soutenir avec… » et « Couvrir avec… » donnent la durée du trajet ; le second choix de flotte dit qu'il ne fait que la déplacer.
- Essai `un_pillard_de_mine_rentre_charge_et_se_rattrape`. Aucune migration.

**D1832 · 24/12/2026 · Une seconde lecture du code des attaques, et ce qu'elle a corrigé.**
- Relu par un agent indépendant, chaque point vérifié dans le code. Rien ne se jouait deux fois ni jamais.
- **Prime de renfort** : la ligue Support payait aussi les blessures d'unités à pied, qui guérissent seules. Deux joueurs d'accord pouvaient créer des TX. Elle ne paie plus que ce que l'attaquant devra réparer, sur une structure comme chez un voisin. **Ce défaut est en ligne** depuis D1824, pour les colonies.
- **Attaques parties avant D1827** : elles gardent le combat de leur départ. Sans cela, la mise en ligne aurait rejoué toutes celles des joueurs absents, contre les défenseurs du jour, et PNN les aurait annoncées une seconde fois. Migration `0093`.
- Une flotte envoyée soutenir une autre structure au moment d'une attaque ne perd plus son inscription. Une attaque déjà arrivée se joue avant tout nouvel ordre de soutien.
- Une attaque dont l'attaquant repart sans rien à réparer ne donne plus de réputation aux défenseurs.
- Deviner des numéros d'attaque n'apprend plus qu'une attaque discrète roule.
- L'opération de la semaine suit l'heure du serveur, même pour un compte d'essai à l'horloge réglée. Les verrous de la base de données se prennent toujours dans le même ordre.
- Essais `une_attaque_d_avant_ne_se_rejoue_pas`, `une_unite_blessee_ne_se_paie_pas`.

**D1833 · 24/12/2026 · Garder un bastion se revoit.**
- Le Support vit surtout de la garde des bastions, et n'en voyait qu'une ligne au Canal Radio. Toute flotte en soutien d'un bastion attaqué par une horde a maintenant son rapport et son replay en 3D : l'Essaim contre le bastion, ses véhicules, les bêtes abattues, l'état épargné, sa paie.
- Une horde compte 380 à 950 bêtes : le combat les garde par paquets d'un même genre (18 environ). À l'image, une bête en représente plusieurs, et la page le dit ; le bilan donne les vrais nombres. Un rapport pèse environ 25 Ko, quelle que soit la horde.
- La ligne de la prime, au Canal Radio, ouvre le rapport.
- **Défaut trouvé par cet essai, en ligne depuis D1813** : quand le Support ouvrait le jeu avant l'horloge des planètes (toutes les dix minutes), le combat se jouait pendant sa lecture, qui n'enregistre rien. Sa prime, sa réputation et ses dégâts s'affichaient, puis disparaissaient. La planète avance maintenant d'abord, et sa base est enregistrée.
- **Vu au passage** : un bastion porte son nom partout où sa planète est connue (« le Bastion Ferro », plus « le bastion n° 2 du front »). Dans le bilan d'un combat, le camp qu'on défend n'a plus la couleur de l'adversaire. Sur la carte, ce que paie la ligue Support et ce que rapporte une mine au Raider tiennent en lignes chiffrées, au lieu d'un paragraphe. Une flotte qui ne peut pas partir dit si c'est le carburant ou le chemin qui manque.
- Essais `des_flottes_en_soutien_defendent_le_bastion`, `un_bastion_garde_se_revoit`. Aucune migration.

**D1834 · 24/12/2026 · La liste des cibles du Raider** (PROVISOIRE, à valider par Preda).
- Avant, le Raider cherchait ses cibles une à une sur la carte de l'autre planète ; le bandeau en nommait trois, au hasard.
- **Maintenant** la carte ouvre d'elle-même la liste des cibles quand une de ses flottes y attend un ordre : la cible de l'opération de la semaine en tête, puis les colonies, les mines qui tiennent de l'exotique, et les huit structures de l'État les plus proches. Chaque ligne donne le temps de route, ce qu'on en sait (vue par un éclaireur, bouclier, renforts, état, contre-mesures) et ce qu'elle rapporte. Un clic ouvre sa fiche, avec ses ordres. Au téléphone, la liste s'ouvre par le bouton « Cibles », pour ne pas couvrir la carte.
- Elle ne dit rien de plus que les fiches : une colonie jamais observée le reste.
- L'Aide de camp prévient un Raider dont une flotte armée attend dans une Métropole ennemie, comme il prévient déjà le Support d'un pillard.
- **Défaut trouvé au passage, en ligne depuis D1822** : la fiche promettait de l'exotique devant une raffinerie, une usine ou des habitations, qui n'en ont pas. Elle n'en parle plus que devant une mine, avec son stock réel.
- Aucune règle changée, aucune migration.

**D1835 · 24/12/2026 · Les noms des flottes se lisent partout** (PROVISOIRE, à valider par Preda).
- Sur la carte, plusieurs flottes au même endroit (deux Supports au même bastion, un convoi avec son escorte) écrivaient leurs noms l'un sur l'autre : ils se rangent l'un sous l'autre.
- Dans la colonne de gauche, le nom d'une flotte mêlée (« 2 Bombardiers + 2 Chasseurs ») débordait de sa vignette et se coupait : la vignette dit « Flotte 2 », le nom complet reste à la souris. Un nom court (« 8 Fox ») ne change pas.
- Affichage seulement.

**D1836 · 24/12/2026 · Le film montre les vrais véhicules des deux camps.**
- Dans un rapport, les véhicules de l'adversaire s'appelaient « Véhicules de X » et le film leur donnait un modèle au hasard. Un combat garde maintenant le modèle de chaque véhicule : le film et le bilan montrent les bons. Les anciens combats restent lisibles comme avant.
- La carte de fin d'un film d'interception disait « il rentre sans attaquer » même quand on arrêtait un pillard qui rentrait déjà chargé. Elle dit maintenant ce qu'on lui a repris, ou qu'il rentre avec son butin.
- Essai `un_pillard_de_mine_rentre_charge_et_se_rattrape` étendu. Aucune migration.

**D1837 · 24/12/2026 · Le détecteur de radar du Raider** (demande de Preda : « voir dans le champ de vision le périmètre des Superviseurs et les couloirs où ils ont plus de chance de naviguer sans être détectés »).
- Un objet nouveau, réservé aux Raiders, dans l'Atelier d'un véhicule, à la place d'un Radar. Gen I : 70 km autour de la flotte, 900 TX. Gen II : 140 km, 2 800 TX. Un Worker sait fabriquer la Gen I ; cinq se fusionnent en une Gen II.
- Sur la carte de la planète ennemie, autour de la flotte, il montre ce que les Superviseurs voient vraiment, relief et forêts compris : en rouge, de plus en plus fort avec la chance d'être repéré ; en vert, les couloirs où personne ne voit. Une flotte qui vole a sa propre carte : elle se cache moins bien.
- Il **ne dit rien des plateformes du Support** (D1812) : elles restent sa surprise. PROVISOIRE, question Q-K356.
- **Mesuré** (banc `la_portee_des_radars_du_support`, trois planètes, douze raids bien tracés chacune) : à 70 km, il montre 47 à 63 % de la route vers la cible ; à 140 km, 75 à 83 %.
- Essais `un_detecteur_est_au_raider`, `la_grille_suit_les_superviseurs`.

**D1838 · 24/12/2026 · La veille de la planète, dans le bâtiment Radar du Support** (demande de Preda : « un outil similaire, mais dans leur bâtiment Support à leur colonie, pour voir l'ensemble de la carte »).
- Le bâtiment Radar, jusqu'ici réservé au Logistic, s'ouvre aussi au Support. Le Logistic garde le sien tel quel.
- Sa page montre toute la planète : ce que les Superviseurs surveillent, au sol ou en vol, les angles morts hachurés, les plateformes des Supports, les pillards repérés, et la part de la planète surveillée. Un clic ouvre la vraie carte à cet endroit, avec la même couche (filtre « Veille radar »).

**D1839 · 24/12/2026 · Des radars plus puissants pour le Support** (demande de Preda : « un périmètre de détection plus large »).
- Tous ses radars portent 1,5 fois plus loin que ceux des autres ligues : Périmètre, Atelier d'un véhicule, station déployée, plateformes. Chaque niveau de son bâtiment Radar ajoute 1 % de la portée de base, jusqu'à 2 fois au niveau 50. Une plateforme garde la portée du jour où elle est posée.
- **Mesuré** (même banc) : la part des raids bien tracés que voient trois plateformes posées au hasard. Presque tous se rattrapent ensuite. Bien placées, trois plateformes Gen II à 1,5 fois voient presque toutes les routes habituelles : le Raider a donc intérêt à changer de route.

| Radar des plateformes | Comme avant | × 1,5 | × 2 |
|---|---|---|---|
| Gen I | 24 à 29 % | 30 à 32 % | 35 à 38 % |
| Gen II | 35 à 38 % | 45 à 49 % | 52 à 63 % |

- Portées et prix PROVISOIRES (Q-K355), dans `donnees/metiers.toml`.

**D1840 · 24/12/2026 · Le Raider trace sa route à la main** (Preda : « pas d'automatisme », « qu'il ajuste lui-même sa navigation »).
- La route discrète calculée par le jeu (D1803) **disparaît**, avec son allure réduite. Sur la fiche d'une cible, « Tracer la route » ouvre la carte : un clic pose une étape (huit au plus), on la glisse, un clic dessus la retire. Le bandeau donne la durée ; avec un détecteur, il donne aussi le risque d'être repéré. Sans détecteur, le Raider navigue à l'aveugle.
- La même route sert contre une colonie, contre une structure de l'État et pour l'éclaireur. Un demi-tour et le retour reprennent le même chemin.
- Essais `un_detour_risque_moins`, `le_risque_annonce_est_le_vrai`, `la_flotte_suit_ses_etapes`.

**D1841 · 24/12/2026 · Le temps qu'il fait couvre une flotte** (Preda : « le brouillard et autres événements peuvent offrir de la couverture », « la détection n'est pas pareille pour une unité volante et une unité terrestre »).
- Au sol : le brouillard, les fumées et la neige cachent des Superviseurs. En vol : l'aurore. La tempête et le nuage magnétique cachent les deux. Les forêts et le relief cachaient déjà ce qui roule.
- La couverture se voit au détecteur comme le reste, et bouge avec le temps : le Raider choisit aussi son moment. Portées PROVISOIRES (Q-K357), dans `donnees/dangers.toml`.
- Essai `le_temps_qu_il_fait_cache_les_flottes`.

**D1842 · 24/12/2026 · Un Superviseur repère mieux ce qui reste longtemps sous ses yeux.**
- Avant, sa chance était entière dès la première seconde : contourner à moitié ne servait à rien. Elle monte maintenant avec le chemin fait sous ses yeux, entière au bout de 30 km. Raser un bord, sortir vite d'une vallée ou passer sous un brouillard paie donc.
- **Mesuré** (banc `ce_que_vaut_un_bon_trace`, trois planètes) : le risque d'être repéré par un Superviseur, tout droit ou par une route bien tracée. Au sol, la route bien tracée est 1,3 fois plus longue ; en vol, 1,15 fois.

| | Avant, tout droit | Avant, bien tracé | Maintenant, tout droit | Maintenant, bien tracé |
|---|---|---|---|---|
| Au sol | 37 % | 31 % | 22 % | 11 % |
| En vol | 43 % | 41 % | 32 % | 26 % |

- PROVISOIRE (Q-K357), `pleine_vue_u` dans `donnees/flottes.toml`.

**D1843 · 24/12/2026 · Les Superviseurs des planètes voisines étaient mal placés.** Défaut **en ligne** : la carte d'une planète visitée montrait d'anciennes places, et un sabotage partait vers un autre Superviseur que celui cliqué. Ils sont à leur vraie place, et un contrôle refuse une carte qui ne correspond plus.

**D1844 · 24/12/2026 · Les missiles longue distance du Raider** (Preda : « une flotte ne peut pas envoyer de missiles ; les missiles Raider doivent être envoyés depuis le bâtiment lance-missiles »).
- Une salve part de la base, prend **un emplacement de flotte** jusqu'à son arrivée, et ne se commande plus. Elle traverse l'hyperespace (le tiers du temps d'une flotte : 10 minutes à 1 heure), où les deux planètes concernées la voient dans la vue Espace, puis survole la planète visée pendant cinq minutes, où la carte la montre à qui l'a au radar.
- Cibles : une colonie d'une autre planète (son bouclier, ou une flotte en renfort), une structure de l'État d'une autre planète, une couvée de sa planète. Plus besoin d'une flotte sur place pour désigner la cible. Il n'y a plus de recharge : l'emplacement pris est la seule limite.
- La cible se juge à l'arrivée : contre-mesures et plancher (D1820) sont ceux du moment. Une colonie visée est prévenue dès que la salve est en vue.
- Essais `une_salve_prend_un_emplacement_de_flotte`, `chaque_ligue_a_sa_portee`, `le_vol_d_une_salve`. Migration `0094`.

**D1845 · 24/12/2026 · Les missiles courte distance du Support** (Preda : « seulement sur la planète où est basée la colonie », « plus rapides », « pour intercepter des missiles ennemis, ou des flottes ennemies, ou zerg qui arrivent »).
- Le Lance-missiles s'ouvre au Support, avec ses propres missiles, Gen I et Gen II. Même règle d'emplacement, deux fois plus rapides. Portée : 90 km autour de la colonie, 3 km de plus par niveau.
- Sa page liste ce qui passe à portée, avec l'heure de la rencontre. Contre une salve, un missile en abat un autre selon sa génération ; contre une flotte, il abîme les véhicules (35 % de sa puissance) ; contre une horde, il tue des bêtes (souffle de 2).
- Sa ligue paie 300 TX par missile Gen I abattu, 500 par Gen II : toujours moins que ce que valent les missiles des deux côtés, pour que deux joueurs d'accord n'y gagnent rien.
- Essais `une_courte_distance_va_a_la_rencontre`, `ce_que_fait_une_courte_distance`, `chaque_ligue_charge_ses_missiles`. Chiffres PROVISOIRES (Q-K358).

**D1846 · 24/12/2026 · Les textes de tout le jeu ramenés à l'indispensable** (Preda : « il faut laisser découvrir les mécanismes aux joueurs et ne parler que du strict minimum »).
- Plus de 900 textes raccourcis ou retirés, une cinquantaine d'écrans allégés. **Restent dits** : ce que fait un bouton quand son nom ne suffit pas, les coûts, les refus et leur raison, ce qui ne se rattrape pas. Le détail des règles est dans le Wiki, pour l'équipe.
- Les répliques de la prise en main gardent leurs consignes ; aucun bouton qu'elles citent n'a disparu.
- **Une couvée frappée par des missiles** perd maintenant des points fixes, comme une structure de l'État : 0,4 point par missile Gen I, 0,7 par Gen II, jamais sous 25 % (il faut alors des troupes). Avant, un missile n'ôtait presque rien. Essai `des_missiles_frappent_une_couvee`. PROVISOIRE (Q-K358).
- « Voir » centre la carte sur ce qui bouge (pillard, horde, salve). Une horde encore debout après un tir reste dans la liste. Pendant le tracé d'une route, la liste des cibles se replie.
- **Règle pour la suite** : tout nouvel écran suit ce minimum. Pas de phrase qui répète un titre, un chiffre ou un bouton.

**D1847 · 24/12/2026 · Une flotte en renfort est hors du bouclier** (Preda : « une flotte placer en support sur une colonie, quel soit terrestre ou aerienne, par un autre joueur peut etre pris pour cible par les missiles, celle ci n'es pas dans le bouclier mais a l'exterieur »).
- La règle de D1728 (garnison au sol à l'abri tant que le bouclier tient) ne vaut que pour les unités **de la colonie**. Les flottes d'autres joueurs en couverture sont dehors, au sol comme en l'air.
- **Missiles longue distance** : ils touchent les renforts, bouclier levé ou non. Une première version locale faisait l'inverse ; elle est annulée, jamais envoyée.
- **Raids** : les tirs et les missiles de la flotte qui attaque peuvent viser les renforts, même quand la garnison est à l'abri.
- **Replay** : le jeu marque ces véhicules `dehors: true` dans les données. Le film les range devant le bouclier depuis D1731 (conversation du replay 3D).
- Essai `les_renforts_sont_hors_du_bouclier`. Aucun chiffre changé, aucune migration.

**D1848 · 24/12/2026 · Trader et Logistic : le plan, PROPOSÉ, attend l'accord de Preda** (Preda : « travailler sur l'élaboration du gameplay Trader et Logistique, puis que tu notes »). Le plan : `PLAN-TRADER-LOGISTIC.md`. Rien n'est codé.
- **Constats mesurés.** Aucun des 90 objets qui s'achètent et se revendent en Métropole ne laisse de bénéfice d'une ville à l'autre. Un seul Logistique par l'Iris gagne 13 000 à 16 500 TX de plus par aller-retour en vendant de l'exotique étranger : sans risque, ouvert à toutes les ligues. Un Logistic seul sur sa planète n'a aucune course.
- **Trader** : marché de gros à prix vivants, tournée composée avant le départ, contrats de Leviathan Logistics, Cargo affecté, bon de commande aux Workers.
- **Logistic** : carnet de demandes de l'État, train à plusieurs charges, ordre des wagons, ligne régulière, contrat d'entretien.
- **Entre ligues** : l'escorte du Support, payée par une part de la course ; les Cargos de tournée deviennent pillables.
- **Exotique** : 600 kg par jour et par colon au cours plein, le reste au plancher ; douane de 50 % à l'Iris (25 % pour un Trader).
- **Notes de Claude, sur 10** : Worker 8, Raider 7, Support 6, Trader 3, Logistic 4 ; visées après le plan : 8, 8, 7,5, 7,5, 7,5.
- Remplace, une fois accordé, « une course à la fois » (D950).

**D1849 · 24/12/2026 · Réponse de Preda au plan D1848 : pas d'Iris pour l'instant, et le Trader vit de la Bourse** (Preda : « l'iris je suis pas sur de l'implanter il faudrai faire sans pour l'instant. et le coté trader j'aimerai le develloper avec la bourse / actions des entreprise de la metropole et des cours qui fluctue legerement d'une planete a l'autre, ainsi que des monnaie differente »).
- **L'Iris est fermée**, pas effacée : `[iris] ouverte = false` dans `donnees/capitale.toml`. Elle n'est plus sur la carte ni dans les ordres. Une flotte déjà partie par l'Iris peut encore rentrer. Un véhicule Logistique ne quitte donc plus sa planète.
- Le trou de l'exotique mesuré dans D1848 (13 000 à 16 500 TX par aller-retour) est bouché du même coup : la douane de 50 % et la règle des 600 kg ne servent plus et sont **retirées du plan**.
- Le badge « Suivant ! » (passer par l'Iris) ne peut plus se gagner tant qu'elle est fermée. La pub « SUIVANT » de `PUBS.md` en parle : à ne pas produire pour l'instant.
- La tournée de marchandises du Trader (marché de gros, contrats, Cargo affecté) est **abandonnée** : son métier est la Bourse (D1850 à D1852).

**D1850 · 24/12/2026 · La Bourse des trois planètes.** Sur le site de test depuis le 24/12. Remplace les cours calculés d'avance (D996).
- **Un marché commun à tous**, tenu par le serveur : une cloche tous les quarts d'heure, des mouvements tirés au hasard. Avant, la formule était publique et l'avenir se calculait.
- **Chaque compagnie est cotée sur Teide, Aliare et Celean, dans la monnaie de la planète.** Une valeur commune, et un écart propre à chaque planète, qui perd sa moitié en 16 h. Écart affiché avec la moyenne des trois : 3,5 % en moyenne, sous 7,5 % neuf fois sur dix (mesuré sur une semaine du vrai marché). C'est cet écart que le Trader joue : le Marché montre les trois prix côte à côte, en bleu moins cher que la moyenne, en orange plus cher.
- **Faire passer des actions** sur une autre planète : la durée d'un saut à cet instant (1 h 40 à 2 h 30 aujourd'hui) et 0,5 % de leur valeur.
- **Les monnaies bougent aussi** (environ 1,5 %, moitié en cinq jours). Depuis la fiche d'une action, un bouton change juste ce qui manque.
- **Des nouvelles** : environ quatre par jour et par planète, qui montent ou baissent une action de 4 à 7 %, un tiers tout de suite et le reste en quelques heures : le premier qui lit y gagne.
- **Dividendes**, la voie facile : une action gardée 24 h verse chaque jour une part de son prix, plus pour les compagnies calmes.
- **Deux freins** : un portefeuille plafonné selon le niveau (1 500 + 3 800 par niveau, moitié moins après le niveau 10), et un gros ordre qui déplace le cours de son auteur, le couper n'y change rien. Les achats des autres Traders comptent aussi, peu (D1122, demandé le 16/12).
- Frais : 0,7 %, moins 0,02 par niveau, jamais sous 0,3 %.
- À la mise en route, les actions déjà possédées par des testeurs prennent le cours du nouveau marché. Il ouvre avec une semaine de cotations, pour que les courbes ne soient pas vides.
- Migration `0096` (`marche`, `cotations`, `nouvelles_bourse`). Tous les chiffres PROVISOIRES (Q-K182), mesurés avec `simuler --trader`.

**D1851 · 24/12/2026 · Les ordres en attente.** « Acheter 10 à 140 ou moins », « vendre 10 à 160 ou plus » : le serveur passe l'ordre quand le prix est atteint, même joueur absent. Deux, plus un tous les trois niveaux (la règle de la Bible, jamais codée). Ainsi on peut jouer la Bourse sans rester devant.

**D1852 · 24/12/2026 · Ce que font les colons touche les compagnies.** Sur la planète où cela arrive : mine de l'État sabotée, la Coop Minière baisse ; raffinerie, LePlein baisse ; usine de munitions, Defense Steel baisse ; ferme, Sellr baisse ; État attaqué ou bastion tombé, Defense Steel monte ; attaque repoussée, Agency monte ; colonie pillée, OreBay monte. Un seul effet par compagnie et par planète toutes les 12 h. Le Raider et le Support font donc bouger les cours du Trader. **Remplacé par D1854** : les effets fixes étaient trop prévisibles.

**D1853 · 24/12/2026 · Des compagnies à caractère.** Preda : s'inspirer, si possible, des sept règles d'entreprises d'un autre jeu. Sur le site de test depuis le 24/12. Trois séances par jour (0 h, 8 h, 16 h UTC) ; à chacune, trois fois sur quatre, sept compagnies sur dix suivent leur règle sur toutes les planètes, d'environ 3 %, 6 % au plus en tout (un tiers de plus pour les compagnies les plus vives).

| Compagnie | Règle | Dans l'autre jeu |
|---|---|---|
| Defense Steel | baisse quand les Traders en achètent, monte quand ils en vendent | Defense Steel |
| AstroCasse | refait ce que Defense Steel a fait à la séance d'avant | Airtight |
| Latter Electronics | monte si les Traders y ont mis ni trop, ni trop peu, baisse sinon | Latter Electronics |
| CoyoTech | monte si les Traders y ont mis plus que dans Latter, baisse sinon | CoyoTech |
| CashCaillou | monte quand des colons ont attaqué, baisse quand tout est calme | Security (il n'y a pas de pouvoir « Secret » chez nous) |
| Sellr | monte quand la plupart des actions viennent de monter, baisse quand elles viennent de baisser | Seasonal |
| LePlein | la même courbe chaque semaine, au plus haut le vendredi à 17 h UTC, quoi que fassent les joueurs | Alt Ent |

- Agency, la Coop Minière et OreBay n'ont pas de règle : seuls les nouvelles et les attaques les touchent.
- En parts de l'argent placé, pas en nombre d'actions : une règle « par action » se tromperait avec trois Traders comme avec trois cents.
- **Les joueurs ne voient pas les règles.** De temps en temps, une **rumeur** paraît parmi les nouvelles (« On dit que Sellr suit la foule. »). Tout est dans le Wiki de l'équipe.
- Mesuré : une règle se vérifie de 57 à 73 fois sur 100 selon la compagnie ; un joueur qui les connaît toutes gagne de 0 à 10 % de plus qu'un bon Trader qui les ignore. Chiffres PROVISOIRES.

**D1854 · 24/12/2026 · Attaquer l'État touche des compagnies, sans certitude.** Preda : une conséquence sur certaines entreprises, « sans que ce soit trop prédictible et trop impactant ». Sur le site de test depuis le 24/12. Chaque attaque annoncée par PNN tire au sort **une compagnie au plus**, parmi deux à quatre possibles, et rien ne bouge dans 30 à 50 % des cas. Effet de 1,5 à 4,5 % (plus ou moins selon la compagnie), sur cette planète seulement, un tiers tout de suite et le reste en quelques heures. Par planète, le même genre d'attaque ne compte qu'une fois toutes les 12 h, et une compagnie n'est touchée qu'une fois par jour : même sous des attaques sans fin, l'écart reste borné.
- Une mine touchée : la Coop Minière baisse (35 %), CashCaillou monte (15 %), AstroCasse baisse (10 %), OreBay monte (10 %), ou rien (30 %). De même pour la raffinerie, l'usine de munitions, l'Arsenal, les Résidences, les barrages, les Superviseurs, un bastion tombé, une attaque repoussée, une colonie pillée.
- L'effet sur la production de la Capitale ne change pas.
- Un Raider complice d'un Trader ne peut rien garantir : au mieux 35 % de chances pour la compagnie visée, et on ne parie pas à la baisse.

**D1855 · 24/12/2026 · Chercher à braquer la Bourse.** Preda : « cherche à braquer le système ». Deux failles trouvées et fermées.
- **Quitter la ligue gardait les dividendes** (environ 1 340 TX par jour au niveau 10, sans rien faire) : une Bourse endormie ou coupée ne verse plus rien ; ses actions l'attendent.
- **Deux complices** dont les Bourses n'ont pas le même niveau se renvoyaient un cours et gagnaient jusqu'à 3 171 Px par tour, sans attendre. Le poids de chaque ordre s'ajoute maintenant au cours au lieu de le multiplier : ils perdent dans tous les cas essayés, petites compagnies comprises.
- Ce qui ne marche pas : un robot connecté toutes les quinze minutes et qui lit tout le marché (15 % de plus qu'un bon joueur) ; provoquer soi-même les règles des compagnies ; attaquer l'État avec un complice ; jouer sur le change ; pousser une petite compagnie jusqu'au rachat (le poids des ordres ne compte pas pour le seuil).
- Outil : `simuler --tricheurs`, à relancer après tout changement de la Bourse.

**D1856 · 24/12/2026 · Les petites compagnies des Métropoles, et le S&NP qui s'achète.** Preda : les compagnies changent d'une Métropole et d'une planète à l'autre, et « il faudrait aussi un genre de S&P 500 ». Raison de fond : toutes les grandes actions finissent par revenir à leur prix, donc la patience gagnait toujours et on ne pouvait pas vraiment perdre.
- **Une petite compagnie par Métropole** (neuf), cotée sur sa seule planète, 40 l'action à l'ouverture. Elle suit un élan de quelques jours et ne revient pas à son prix. À −40 % elle fait **faillite** (on récupère 35 % du dernier cours), à +60 % elle est **rachetée** avec 10 % de prime ; une autre ouvre dans la ville. Elle vit une vingtaine de jours. Mentions « fragile » et « convoitée ». Pas de dividende, pas de passage vers une autre planète. Une attaque près de sa Métropole la fait souvent baisser.
- **Le S&NP** : une action, une part égale des dix grandes ; dividende de 1,8 % par jour. La voie la plus simple.
- **Dividendes des grandes baissés d'un tiers** (1,6 à 2,4 %) : garder sans jouer rapportait presque autant que jouer aux hauts niveaux.
- PROVISOIRE (Q-K362) : les chiffres et les noms des vingt-sept petites compagnies.

**D1857 · 24/12/2026 · NNN annonce les faillites et les rachats.** Quand une petite compagnie finit, tous les colons de sa planète le lisent dans le Canal Radio, pas seulement les Traders. Moins d'une annonce par jour et par planète. Premier pas pour que les autres ligues sentent la Bourse.

**D1858 · 24/12/2026 · L'ordre de protection.** Une vente en attente posée au moins 1 % sous le cours part toute seule quand le cours tombe à ce prix, même en l'absence du colon : de quoi tenir une petite compagnie la nuit sans risquer la faillite. Aucun bouton en plus : « Vendre » devient « Vendre si ça tombe ».

**D1859 · 25/12/2026 · Le Logistic : le carnet de l'État et les tournées du train.** Preda, 25/12 : « Envoie puis Logistic » (réponse à Q-K361).
- **Le carnet** : à la Gare, huit demandes de l'État au plus (une de plus tous les dix niveaux), qui se remplissent au fil du jour, même s'il est seul sur sa planète. Une part vient de vrais besoins : plaques d'un Superviseur abîmé ou à court, matière qui manque à la Capitale, exotique d'une Métropole pleine vers une vide. La livraison change vraiment ces stocks, et des plaques à un Superviseur coupé rouvrent sa ligne. Au plus trois besoins de la même marchandise, pour que le carnet reste varié ; le reste est du commerce entre Métropoles.
- **La tournée** : plusieurs demandes dans un seul train, dans l'ordre qu'il choisit. Le wagon de queue se décroche tout de suite, un autre demande deux minutes de manœuvre par wagon à écarter. À l'heure : +25 % ; en retard : moitié prix.
- **La voie facile** : la ligne régulière, trois demandes l'une après l'autre, environ les trois quarts du gain d'un bon joueur.
- **Jamais bloqué** : sans carburant, le train finit son tronçon deux fois plus lentement (les premiers essais le laissaient en panne loin d'une Métropole).
- **Pillage** : en route et chargé, il est vu des autres planètes et se pille, comme une course. Le pilleur emporte au plus 80 % de la valeur de la paie perdue. Sans cette borne, un complice prenait quarante plaques (3 660 TX) quand le Logistic ne perdait que 200 TX.
- **Mesures** (`simuler --logistic`, trois connexions par jour), gain d'un bon joueur en TX par jour aux niveaux 1, 5, 10, 20, 30, 50 : 1 481, 2 363, 3 332, 3 819, 4 152, 4 892, soit comme le Trader.
- **Pas encore** : les appels des convois routiers en panne, le contrat d'entretien, l'escorte du Support, et les colis des colons, qui n'ont plus d'écran pour expédier depuis D1196.
- Migration 0097. PROVISOIRE (Q-K363) : tous les chiffres.

**D1860 · 25/12/2026 · Les convois de l'État en panne.** Preda, 25/12 : « envoie et poursuit le développement ».
- Une à deux fois par jour, un convoi des Métropoles tombe en panne sur sa route ; seul le Logistic du coin reçoit l'appel, qui dure quatorze heures. Une de ses flottes y porte les plaques et le carburant ; l'État paie au tarif du dépannage (D1814).
- Le convoi ne repart qu'entier : rien ne se fait à moitié. Ce qu'il lui faut grandit avec le niveau de la Gare.
- Mesuré, matériel acheté au marché : 1,5 convoi par jour, à 40 km en moyenne ; 167, 541, 770 et 1 143 TX de gain par jour aux niveaux 1, 10, 30 et 100.

**D1861 · 25/12/2026 · Le contrat d'entretien des flottes.**
- Un colon de n'importe quelle ligue signe pour sept jours avec un Logistic de sa planète. À chaque retour, ses flottes sont réparées et ravitaillées depuis l'Entrepôt du Logistic, au tarif du dépannage : 5 TX le point, contre 3 à la base. C'est le prix du confort.
- Une remise en état par sortie. Sans stock, la flotte garde son tour et le Logistic voit ce qu'elle attend.
- Deux clients, et un de plus tous les dix niveaux de Gare. Un seul contrat par client, sans renouvellement automatique ; le client peut le rompre.
- Rien n'est créé : le client paie, le Logistic fournit. Migration 0098. Un compte supprimé emporte ses contrats (D1714).

**D1862 · 25/12/2026 · Un Support escorte le train d'un Logistic.**
- Le Support offre une flotte armée, à sa base, contre 10, 20, 30 ou 40 % de la paie. Le Logistic la choisit en partant. Elle voyage avec le train, sans ordre possible, rentre seule et s'offre de nouveau au même prix.
- La part est prise sur la paie de chaque livraison : l'État n'ajoute rien. Attaqué, le train se bat avec son escorte. Le Support garde ses dégâts ; sa ligue lui verse la prime d'une interception.
- Train pillé : plus rien pour personne après. Escorte détruite mais train passé : la part est due. Le pilleur voit le nombre de véhicules avant d'attaquer.
- Mesuré, 300 combats par cas, train sans tourelle : un pilleur seul réussit toujours sans escorte, 8 fois sur 100 contre un véhicule, jamais contre deux. Cinq pilleurs passent encore 92 fois sur 100 contre trois véhicules, 28 fois contre cinq.
- PROVISOIRE (Q-K364) : tous les chiffres de D1860 à D1862.

**D1863 · 25/12/2026 · Replay 3D : le bleu est au joueur, même quand il se défend.** Preda, 25/12 : « Couleurs d'abord ».
- La D1512 ne valait que pour les jauges : la 3D peignait toujours l'attaquant en bleu et le défenseur en rouge. Véhicules, soldats, missiles, débris et tirs suivent maintenant la même règle.
- Face à l'Essaim, tous les humains sont en bleu. Les bâtiments gardent la couleur de leur ligue ou de l'État.

**D1864 · 25/12/2026 · Les colis des colons retrouvent un écran.** Preda, 25/12 : « envoie puis enchaine ».
- Depuis D1196, plus aucun écran ne permettait d'emballer, d'expédier ni de prendre une course : le Logistic n'avait aucun client joueur. Les règles (D949, D950, D959) n'ont pas changé.
- L'expéditeur et le destinataire : sous-page **Colis** du Chantier, là où se pose le Packageur (D978). Toujours rien au Quai.
- Le Logistic : les courses à prendre et ses livraisons, à sa Gare, onglet Fret, sous le carnet de l'État ; le bloc ne se montre que s'il y en a.
- PROVISOIRE (Q-K365) : l'endroit. Pas encore : prévenir le destinataire quand un colis l'attend en gare.

**D1865 · 26/12/2026 · L'argent des colons chez un Trader.** Preda, 25/12 : « fait 1 & 3 » (3 : donner au Trader une place auprès des autres).
- Chez Floresance, un colon d'une autre ligue confie de 100 à 2 000 TX (selon le niveau de la Bourse) à un Trader de sa planète, pour 7 jours, repris au plus tôt après 72 h. Un seul placement à la fois. Le Trader l'accepte ou non, onglet Clients de sa Bourse : 3 clients, un de plus tous les 10 niveaux.
- L'argent n'entre jamais dans la caisse du Trader. Il suit la moitié de ce que sa Bourse gagne ou perd (actions, dividendes, frais ; ni prêts ni change), rapporté au portefeuille que son niveau permet ; gain de 25 % au plus. Le Trader garde 30 % du gain, rien sur une perte. S'il quitte le jeu ou sa ligue, la mise revient.
- Mesuré (`simuler --placements`), par semaine au plus haut montant : chez un Trader habile, +114 TX au niveau 1, +327 au niveau 10, +260 au niveau 30 ; chez un Trader qui joue au hasard, −21, −107 et −108 (jusqu'à −706). Le Trader y gagne 21, 80 et 95 TX par jour. Avant ce réglage (tout le résultat, sans plafond), le colon gagnait 30 à 150 % par semaine sans rien faire.
- Triche : le poids de ses propres ordres est retiré du compte ; deux Traders complices perdent à tous les niveaux.
- PROVISOIRE (Q-K367) : les chiffres.

**D1866 · 26/12/2026 · Un colis arrivé prévient son destinataire.** Preda, 25/12 : « fait 1 & 3 » (1).
- Une ligne au journal, une alerte sur l'appareil s'il les a acceptées, un point orange sur l'onglet Colis du Chantier. Les liens ouvrent directement cet onglet (`/b/chantier?onglet=colis`, valable pour tout bâtiment).
- Une seule fois par colis, à la personne nommée ; jamais à toute une planète ni à une ligue.

**D1868 · 26/12/2026 · Prendre un prêt pendant que son Trader joue ne bloque plus.** Preda, 26/12 : « corrige le prêt et envoie ».
- Trouvé en faisant jouer des clics simultanés au vrai serveur : l'un attendait la base du Trader, l'autre les bastions de la planète. La base de données en annulait un après une à trois secondes (« erreur interne »). Aucun TX perdu.
- La base d'un joueur se réserve maintenant sans empêcher qu'on la cite (`for no key update`), pour ses actions et pour tout ce qui passe par `ma_base`. Essai : `prendre_un_pret_pendant_que_le_trader_joue`.

**D1869 · 26/12/2026 · Plus de grade Major pour piller.** Preda, 26/12 : « tu peux retirer l'obligation du grade Major ».
- Raids, pillage, attaque des ouvrages et missiles s'ouvrent dès la fin de la prise en main. En face, seule la prise en main met une colonie à l'abri (et les huit heures qui suivent une base tombée).
- Le grade reste pour les abonnements, le drapeau et l'auréole.
- Trouvé par la soirée simulée de 40 joueurs : 11 raids refusés sur 11, le grade étant hors de portée en quatre heures.

**D1870 · 26/12/2026 · Camps de bandits et sauvetages : au colon d'abord, à tous ensuite.** Preda, 26/12 : « les spots de la cartographe, les sauvetages et les camps, privés pour une durée puis publics si pas réalisés ».
- Un camp ou un appel de détresse naît pour un colon, près de sa base : un toutes les 45 minutes, deux au plus en même temps. Il est seul à le voir 30 minutes, puis tout le monde, jusqu'à 1 h 30 après son apparition. Les trouvailles de Savanah gardent leurs 5 minutes.
- Un camp qui gagne le combat reste en place. Les nids et les autres événements de la planète restent publics d'emblée.
- PROVISOIRE (Q-K371) : les durées, le rythme, les distances.

**D1871 · 26/12/2026 · Les quêtes, et la première : le Chasseur.** Preda, 26/12 : « la même chose mais dédiée aux quêtes, qui ne tombe pas dans le domaine public » et « un châssis de Chasseur qu'il va retaper, il trouve les pièces dans les camps ».
- Les lieux d'une quête ne sont qu'à son colon, sans limite de temps. Les étapes sont dans `donnees/quetes.toml` ; une quête de plus s'y écrit sans toucher au code.
- Le Chasseur, après deux trouvailles : une carcasse à remorquer (son canon, une Cellule d'énergie et des munitions arment le Buggy), puis quatre camps, un par partie manquante. Un camp donne les composants rares, jamais la pièce. Il manque toujours des plaques : les épaves et les autres butins en donnent, un Worker les façonne. (Avec une part seulement des composants, la moitié des joueurs simulés restaient bloqués après le premier camp : aucun ne se vend.) Le carnet compte et remonte la pièce. Dernière étape : sauter vers une autre planète.
- Mesuré, 400 combats par cas, Buggy et canon de la carcasse : camps de niveau 1 et 2 gagnés 100 fois sur 100 avec les munitions fournies, 87 et 70 fois sans.
- PROVISOIRE (Q-K370) : les étapes et les quantités.

**D1872 · 26/12/2026 · Le butin sert à celui qui le ramasse.** Preda, 26/12 : « une table de loot toujours adaptée au joueur (…) prendre en compte aussi sa ligue ».
- Trois tris : le niveau du Commandement, la ligue (des lignes à elle), et ce que l'Entrepôt a déjà.
- En plus, 45 % des butins donnent une part de ce qui manque à la pièce de la quête ou, sans pièce à remonter, aux prochains niveaux des bâtiments.
- Après deux camps sans rien d'utile, le suivant donne forcément (Preda : « oui »).
- La table entière est au wiki, chapitre Technique.
- PROVISOIRE (Q-K372) : les chances et les quantités.

**D1873 · 26/12/2026 · L'Extracteur, les filons et les astéroïdes.** Preda, 26/12 : « un Châssis-Véhicule-Terran : Extracteur, optimisé pour extraire des filons terrestres, et pour sa version aérienne des astéroïdes », « qu'il ne vole pas la vedette au cargo, ravitailleur ni au réparateur », « une petite veine, le joueur doit pouvoir la sécher en deux passages ».
- L'Extracteur (EX ; Foreur au sol, Prospecteur en vol) : 2 000 kg de soute, 4 kg par seconde, aucune arme de bord. Un véhicule de combat porte 800 kg au plus ; le Stockeur en porte 5 000 et garde le transport.
- La Foreuse de bord se pose dans l'Atelier d'un autre véhicule, à la place d'un Radar : 1 kg par seconde, au sol seulement.
- Un filon : 800 kg de titane, puis lithium, terres rares, argent, uranium selon le niveau du Commandement. Un Fox le vide en deux passages, un Extracteur en un. Privé 30 minutes, puis chacun se sert dans ce qui reste.
- Un astéroïde : 3 500 kg, en deux passages d'un Extracteur volant. Il ne vient que pour un colon qui en a un.
- Extraire occupe la flotte sur place. Arrêtée avant la fin, elle garde sa part ; le reste retourne au filon du colon.
- PROVISOIRE (Q-K373) : les chiffres, et les noms Foreur et Prospecteur. L'image de l'Extracteur est celle du Logistique, en attendant la sienne.

**D1874 · 26/12/2026 · Le convoi en panne sèche.** Preda, 26/12 : « on va demander du carburant (…) pas d'option de pillage, c'est une mission ravitaillement au final ».
- 60 kg pris dans la Cuve de la flotte, qui garde de quoi rentrer. L'État paie 250 TX, et le convoi laisse parfois ce qui sert au colon (D1872).
- Un colon qui a un Ravitailleur est appelé par de gros convois : 1 200 kg contre 1 250 TX.
- PROVISOIRE (Q-K374) : les chiffres.

**D1875 · 26/12/2026 · Le fugitif.** Preda, 26/12 : « un concept public pas privé, qu'il roule à bord d'un véhicule endommagé et lent (…) le faire tomber à 0 % (…) le charger en soute et l'amener à la Métropole ou Capitale ».
- Il va de halte en halte : cinq haltes de 12 minutes. « Intercepter » envoie la flotte à la première halte qu'elle atteint à temps. Perdu, le combat laisse le fugitif filer.
- À bord, il ne se décharge pas à la base. Livré : 700 TX.
- PROVISOIRE (Q-K374) : les chiffres.

**D1876 · 26/12/2026 · Les réparations publiques.** Preda, 26/12 : « réparer un véhicule ou une infrastructure gouv avec un vaisseau réparateur ».
- Un véhicule de l'État en panne : 4 plaques, 10 minutes, 1 000 TX. Une infrastructure endommagée : 8 plaques, 20 minutes, 1 900 TX. À deux Réparateurs, deux fois plus vite.
- Deux sortes publiques de plus : 0,8 événement par colon actif et par heure, 8 au plus (avant 0,5 et 6). Appels privés : un toutes les 30 minutes, trois au plus (avant 45 et deux).
- PROVISOIRE (Q-K374) : les chiffres.
- Refusés par Preda le même jour : le transport civil, le nid à observer, l'épave géante, la balise de l'Essaim, la cache de contrebandier.

**D1877 · 26/12/2026 · Le coursier.** Preda, 26/12 : « Coursier (Intercepteur) : amener un médicament à la Métropole ou autre infrastructure gouv, sinon la personne décède ».
- Privé 30 minutes, puis public. Un médicament à prendre et à livrer dans une Métropole, chez un Superviseur ou à la Capitale, à 50 à 150 km.
- Un clic : la flotte le prend, part et livre toute seule. Il faut un Intercepteur ; une flotte trop lente est refusée avant de partir.
- Le temps donné : celui d'un Fox en bon état par la route, et un quart de plus. À l'heure, 500 TX. Trop tard, le blessé meurt et rien n'est payé.
- PROVISOIRE (Q-K376) : les chiffres.

**D1878 · 26/12/2026 · Un camp qui tient laisse une minute.** Preda, 26/12 : « laisser au joueur un second passage (il s'en va au bout de 1 minute) (…) relancer une attaque avec une deuxième flotte qui serait sur les lieux ».
- Le camp garde ses pertes du premier combat. Battu une seconde fois, le colon ne le retrouve plus : il s'en va aussitôt.
- Même règle pour un camp devenu public : n'importe qui peut finir le travail pendant cette minute.
- Le camp d'une quête attend toujours (D1871).

**D1879 · 26/12/2026 · Les flottes à la colonie sont rentrées.** Preda, 26/12 : « elles ne peuvent donc pas être prises pour cible par un joueur d'une autre planète ». Remplace D1728 pour la garnison.
- Dans un raid, elles tirent toujours pour défendre la colonie, mais rien ne les touche : ni au sol ni en vol, bouclier levé ou tombé.
- Les flottes d'autres joueurs en couverture restent exposées (D1847). Les hordes de l'Essaim ne changent pas.

**D1880 · 26/12/2026 · La grande vis de forage.** Preda, 26/12 : « l'Excavation dispose d'une grande vis de forage qui exploite et crée en permanence de la roche brute (…) signifier son existence dans la sous-page Fonctionnement, au-dessus de ligne 1 ».
- Jusqu'ici, rien ne sortait sans ROBX. Elle donne maintenant 24 kg/h de roche brute au niveau 1, un cinquième d'un ROBX Gen I, et monte avec le niveau du bâtiment.
- Elle s'ajoute à ce que tirent les ROBX, hors plafond de profondeur. Stockage plein, elle s'arrête. Rien pendant la prise en main.
- PROVISOIRE (Q-K375) : son débit.
