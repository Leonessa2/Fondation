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
