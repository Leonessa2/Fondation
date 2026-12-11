# Décisions D1000 à D1099 — Cartes (suite de D150–D299, depuis le 08/12/2026)

Format inchangé : numéro · date · décision · pourquoi. On ajoute à la fin. Avant d'écrire, relire le plus grand numéro :
`grep -oE "D10[0-9][0-9]" docs/DECISIONS-D1000-D1099_cartes.md | sort | tail -1`.

**D1000 · 08/12/2026 · Barrages : endommagés en partie, jamais rasés** (Jonathan, 08/12 ; précise D299) :
- Un barrage n'est **jamais détruit entièrement**, seulement en partie ; **la saison suivante il est comme neuf**.
- Seuls des **joueurs d'une autre planète** peuvent l'attaquer ; il est **bien défendu** et il faut un **objet spécial du marché noir** (D638).
- Pendant le mois où il est endommagé, le canal et ses cours d'eau montent : **eau basse, franchissable mais lente**. Le lac de retenue reste en place.
- La carte prévoit le barrage, sa chute, le canal et les cours d'eau ; l'eau du jeu (calque d'eau de la carte) affiche la crue.

**D1001 · 08/12/2026 · Les angles morts du radar se compensent par les vers de sol** (Jonathan, 08/12 : « on équilibrera avec des vers de sol » ; s'appuie sur D820) :
- Là où le relief ou la forêt cachent les flottes au sol (angle mort des Superviseurs), l'équilibre ne se fait pas seulement par la carte : **les vers de sol (D820) chassent les flottes au sol** et rendent ces passages risqués.
- La carte garde ses cibles (angle mort 22–28 %, pire Superviseur ≤ 65 %) ; les Superviseurs trop aveugles à cause des montagnes sont corrigés sur la carte (déplacés sur un emplacement de base voisin, proposition à valider).
- Où et combien de vers : à régler au moment du code, d'après les angles morts mesurés par `controle.mjs`.

**D1002 · 09/12/2026 · Raids au sol plus longs admis, une forêt dense par saison** (Jonathan, 09/12 : « oui, les deux ») :
- Cible de durée d'un raid au sol : **1,9 fois le vol** au plus (au lieu de 1,6). Les fleuves fermés hors hiver et les marées qui coupent les grands axes (D297, D298) allongent les trajets au sol, c'est voulu.
- **Quatre forêts denses, une par saison** (au lieu d'une d'été pour printemps + été et d'une d'hiver pour automne + hiver, D295, D296). Chacune est réglée sur les 3 temps de marée de sa saison et posée loin de celles des saisons voisines : les cachettes changent à chaque saison. La forêt reste un calque à part, sans effet sur l'eau ni sur le passage.
- L'écart de visibilité entre marée haute et équilibre, dans une même saison, est accepté : c'est le jeu des marées.

**D1003 · 09/12/2026 · Les cachettes changent à chaque saison ; l'hiver se compense par des brouillards** (Jonathan, 09/12 : « Brouillards » ; précise D1002) :
- Les 4 forêts denses restent à des endroits différents : chacune s'écarte de celles des saisons voisines. Aucun bois ne reste d'une saison à l'autre.
- Conséquence acceptée : l'hiver est plus exposé sur Celean, Naesepe, Veyra, Ossane et Opaline (raids au sol vus 0,73 à 0,87 fois l'air, au lieu de 0,6 à 0,7).
- Compensation : des **événements de brouillard** cachent les flottes au sol comme une forêt dense, mais moins souvent. C'est le brouillard de guerre de la carte Planète (D596 : grande brume grise qui cache tout ce qu'elle couvre), dont l'effet était à décider (Q-K40).
- À régler au moment du code : fréquence, durée, taille et zones (plus fréquents en hiver sur ces planètes ?).

**D1004 · 09/12/2026 · Trois barrages par planète, dont les cours d'eau rejoignent rivières et fleuves** (Jonathan, 09/12 : « il faut 3 barrages par planète » ; « des ramifications multiples, pas collées les unes aux autres, qui s'étendent sur une grande partie de la carte ; quand le barrage casse, ça influe sur les fleuves et rivières connectés et détourne ou ralentit des pans entiers de la carte » ; modèle : le barrage 3 de Teide ; précise D299 et D1000) :
- **Trois barrages par planète.** Sur Teide, le 3e est posé vers la Métropole 2.
- Le barrage est sur le bord du lac d'où le canal part dans les terres. Sur Jademe, Lazuria, Opaline et Teide, le barrage 2 est passé sur le bord opposé du lac.
- **Les cours d'eau du barrage partent dans des directions différentes et restent écartés les uns des autres.** Ils s'étendent sur des dizaines de km, et chacun rejoint, autant que possible, une rivière ou un fleuve. Ils évitent les villes, les lieux et la haute montagne, et ne font pas le tour de leur lac.
- **Barrage endommagé (D1000)** : pendant un mois, le canal et les cours d'eau montent en eau basse, lente. En plus, **les rivières et fleuves rejoints débordent jusqu'à la mer**, avec quelques passages lents gardés :
  - au printemps, en été et en automne, ces rivières et fleuves sont fermés ;
  - en hiver, la glace tient et ils restent lents ;
  - leurs rives sont lentes.
- Aucun lieu n'est jamais coupé par une crue.
- **Les couvées de l'Essaim** (ruches et ruches endormies) sont toujours sur la terre reliée à la Capitale, dans les 12 états et pendant les crues. Celles qui étaient dans l'eau, sur un îlot ou dans un lac de retenue ont été poussées sur la terre ferme la plus proche, à 13 km au plus.

**D1005 · 09/12/2026 · Les barrages sont placés là où ils comptent pour les joueurs, et bien écartés** (Jonathan, 09/12 : « le barrage 1 et 3 d'Opaline sont un peu proches, tu aurais pu mieux les placer » ; « placer et vérifier les emplacements les plus optimisés pour les joueurs » ; précise D1004) :
- Chaque site possible reçoit une **note joueurs** : les bases dans le pays que ses cours d'eau vont parcourir (80 km autour), plus les rivières et fleuves de ce pays (à moitié), moins les bases que son lac noie.
- On garde le **meilleur trio** dont les barrages sont à **170 km au moins** les uns des autres (la planète boucle). On ne descend à 150 km que si le trio à 170 km perd beaucoup de note (plus de 0,4) ; jamais plus bas, sinon les barrages se retrouvent trop proches.
- Refaites ainsi : Aliare, Naesepe, Méride, Lazuria, Thalys, Opaline, Ossane, Aurèle. Gardées : Teide (validée, son barrage 3 sert de modèle), Celean, Jademe et Veyra, dont les sites sont déjà ceux de la règle.
- Les planches donnent pour chaque planète les bases à 80 km de chaque barrage et l'écart entre barrages, pour vérifier.

**D1006 · 09/12/2026 · Le nid principal le plus loin possible des villes ; une seule liste de critères** (Jonathan, 09/12 : « déplacer la Métropole 2 de Teide car elle est trop proche de la couvée principale » ; « le nid principal doit être éloigné le plus possible des Métropoles / Capitale » ; « prends l'ensemble des critères » ; Veyra : « oui, 77 km » ; précise D179) :
- On ne déplace pas les villes : déplacer une Métropole casse la place de la Capitale et le profil des départs (essai du 09/12, abandonné). C'est le **nid principal** (coin infesté) qui se pose **le plus loin possible de la Capitale et des Métropoles**, là où il y a assez d'emplacements pour lui (centre réel du nid à 130 km au moins des villes, le plus loin possible ; première couvée à **80 km au moins** d'une Métropole, distances comptées par les bords de la carte).
- **Veyra** : peu de terre loin des villes ; nid plus petit et première couvée à **77 km** d'une ville (exception validée).
- Le nid se pose avant les départs (ordre des étapes de `maquettes/outils/carte/d327/METHODE.md`) ; l'ancien nid redevient des emplacements de base ; les départs perdus sont remplacés (68 par Métropole) ; aucun Superviseur dans le nid.
- Toutes les règles des cartes sont réunies dans `d327/CRITERES.md` ; une retouche n'est gardée que si la vérification complète (`verif_criteres.sh`, contrôle, vérification inverse) reste bonne.

**D1007 · 10/12/2026 · Tolérances du contrôle relief-radar-forêt** (Jonathan, 10/12 : « l'angle mort radar […] plusieurs planètes sont à 29 ou 30 % ? c'est bon on peut tolérer » ; « les raids on peut tolérer jusqu'à 1,95 » ; précise le brief relief-forêt §2 et §5) :
- **Angle mort radar** : cible 22–28 %, toléré jusqu'à **30 %**.
- **Durée des raids** (rapport au trajet direct) : cible 1,9 au plus, tolérée jusqu'à **1,95**.
- Le contrôle (`maquettes/atelier-idees/relief-radar/outils/controle.mjs`) compte ces valeurs comme tenues.

**D1008 · 10/12/2026 · Emplacements que rien ne relie : tranchés au cas par cas** (Jonathan, 10/12 : « au cas par cas », « j'ai besoin de voir les cartes en entier », puis « ok pour tes recommandations pour tous » ; précise D298 et le critère B4) :
- Après les passages ouverts par les marées (cols et gués courts) et le petit décalage des bases, 69 emplacements restaient sans deux chemins à marée moyenne ou sans 2 voisins par la route (page `maquettes/outils/carte/d327/cartes-12/cas_b4/index.html`).
- **Gardés tels quels (61)** : les Superviseurs (ils portent des lignes), les départs (équilibre des départs), les bases coupées dans une seule saison (la marée en a le droit, D298). Liste : `d327/cartes-12/b4_acceptes.json` ; la vérification les compte comme acceptés.
- **Retirées (3)** : bases à moins de 20 km d'une ville, au bord du rayon déjà vidé (Teide 628, Ossane 605, Aurèle 175).
- **Déplacées plus loin (5)** : bases coupées dans 2 ou 3 saisons (Veyra 511, 584, 737 ; Ossane 786 ; Lazuria 136).

**D1009 · 10/12/2026 · Barrages de Teide à 149 km ; angle mort trop bas corrigé par la forêt** (Jonathan, 10/12 : « oui, vas-y » sur les recommandations ; précise D1005 et D1007) :
- **Teide** : écart de 149 km entre deux barrages accepté (150 visés, D1005) : la sortie d'un barrage a glissé quand les marées ont été refaites (lacs identiques).
- **Angle mort sous 22 %** (Celean, Méride, Thalys, Ossane, Aurèle) : la cible n'est pas baissée ; un peu plus de forêt dense dans les saisons trop vues (sol vu moins souvent que l'air, toujours dans 0,6–0,7).

**D1010 · 10/12/2026 · Réponses aux questions ouvertes des cartes** (Jonathan, 10/12 : « 1/ oui ralentir un peu. 2/ je valide 3/ ok 4/ je valide 5/ ok 6/ oui » ; tranche Q-D327-1, 2, 3, 5 et les choix provisoires de `d327/METHODE.md` §5) :
- **Forêt dense** (Q-D327-1) : en plus de cacher, elle **ralentit un peu** les troupes au sol. Valeur provisoire : vitesse × 0,8 dans la forêt dense de la saison (à régler au jeu) ; le contrôle des raids devra en tenir compte.
- **Mesure des raids** (Q-D327-5) : les raids dont le trajet au sol dure plus de 3 fois le vol sont écartés de la mesure (bases face à face de part et d'autre d'un bras de mer).
- **Emplacements retirés** (Q-D327-2) : ils restent dans `lieux.json` avec `"type": "retire"` (numéros des lignes et gisements gardés).
- **Lignes de Veyra** (Q-D327-3) : réseau refait localement validé (33 lignes, détour 1,30 au plus).
- **Choix de la méthode** validés : nid à 130 km au moins des villes (le plus loin possible) ; Superviseurs à 12 km au moins de toute ruche, 20 km des ruches d'un nid déplacé ; ruches ordinaires à 60 km de la Capitale (au lieu des 76 km de D179).
- **Angle mort** : toléré jusqu'à **21 %** en bas (été de Thalys et d'Ossane, où le « sol vu / air » est déjà à 0,60) ; plage tenue 21–30 %.

**D1011 · 10/12/2026 · Bastions en première ligne, Superviseurs derrière** (Jonathan, 10/12, sur les cartes de placements `planches/<planète>_3_placements.png` : « les superviseurs sont en première ligne et les bastions sont derrière, or ça devrait être le contraire ») :
- **Règle** : face à l'Essaim (nid principal, couvées), le **bastion actif est devant**, le Superviseur derrière. Un Superviseur trop exposé est retiré ou remplacé par un bastion actif.
- **Retouches demandées** :
  - Aliare (2e retour) : S21 retiré ; S19 échangé avec le bastion actif voisin ; bastion actif à côté de S10.
  - Aurèle : S3, S5, S15 retirés ; bastion actif entre S14 et S15.
  - Celean : S21 retiré ; bastions actifs entre S21 et S7, et entre S6 et S14.
  - Jademe : S11, S22 retirés ; S10 déplacé à mi-chemin de S4.
  - Lazuria : S19 retiré.
  - Méride : S15, S22 retirés ; S20 et S21 remplacés par des bastions actifs, les bastions actifs juste derrière passent en repli ; S18 et S19, trop près du nid principal, protégés par un bastion actif posé entre les deux (Jonathan : « ou alors mettre un fort actif entre les deux »).
  - Naesepe : S21, S24, S25 (en bas à droite) retirés ; S11 rapproché du bastion actif voisin.
  - Opaline : S16 retiré ; S7 et S23 remplacés par des bastions actifs.
  - Ossane : S12 et S26 remplacés par des bastions actifs ; S25 échangé avec le bastion actif au-dessus.
  - Teide : S23 retiré ; S21 échangé avec le bastion de repli au-dessus ; en bas à droite, un bastion actif remplacé par un Superviseur ; bastion actif à côté de S24.
  - Thalys : S13 échangé avec le bastion actif juste en dessous ; bastion actif à S22.
  - Veyra : S19 retiré ; S1 et S18 échangés avec leur bastion actif ; bastions actifs à S8 et S20.
- **2e retour** (10/12, sur les nouvelles cartes) : Teide S24 échangé avec le bastion posé à côté ; Méride bastion actif devant S17 (vers le nid) ; Jademe un bastion à côté de S5 ; Naesepe S22 remonté de 10 km ; Thalys S23 retiré ; Ossane S29 retiré, bastion actif devant S15 vers le nid ; Lazuria bastion actif près de S1 vers le nid ; Opaline bastion trop près de S26.
- **Règle ajoutée** : un bastion se pose à **5 km au moins** de tout Superviseur (des bastions étaient cachés sous le carré d'un Superviseur sur 10 planètes, dont Jademe S5 et Opaline S26).
- **Choix provisoires** (à confirmer sur les nouvelles cartes) :
  - Un Superviseur retiré reste dans `lieux.json` en `"type": "retire"` (D1010) ; les lignes qui n'atteignent plus une ville sont rebranchées au plus proche.
  - Un bastion « à côté de » un Superviseur est posé à environ 12 km de lui, du côté de la ruche la plus proche.
  - Les bastions ajoutés à la main sont gardés à chaque nouveau calcul (`bastions_manuels.json` de chaque planète).

**D1012 · 10/12/2026 · Tolérances après le retrait des Superviseurs** (Jonathan, 10/12 : « tout tolérer ») : avec moins de Superviseurs (D1011), le réseau radar voit un peu moins. Angle mort toléré jusqu'à **32 %** (au lieu de 30 %, D1007 ; mesuré au plus 31,4 % en hiver sur Jademe) ; terres cachées aux aériens tolérées de **2,5 à 8 %** (au lieu de 3–7 % ; 7,7 % sur Jademe, 7,9 % sur Naesepe, 2,8 % sur Ossane après le 2e retour). Aucune forêt retouchée pour ça.

**D1013 · 10/12/2026 · Les 12 planètes dans les cartes officielles** (Jonathan, 10/12 : « oui, copie ») : `cartes-jeu/<planète>/` remplacé par le paquet à 12 états (`d327/export_jeu12.mjs`) ; l'ancien paquet à 8 états est dans `cartes-jeu/_corbeille/avant_D1013/`. En attendant que le serveur lise les 12 états (D299), les grilles de l'ancien format restent : `<saison>_0` = marée mi, `<saison>_1` = marée A. `rattachement.png` et `essais.json` recalculés ; `passages.json` retiré. Détail : `cartes-jeu/LISEZMOI.md`. Reste à faire côté Code : lire les 12 états, les ruptures de barrage, les forêts denses et les bastions ; côté Cartes : gisements d'Aurèle, Lazuria, Opaline et des bases récentes, rendu final (D297).

**D1014 · 10/12/2026 · Gisements refaits sur les 12 planètes** (Jonathan, 10/12 : « oui, tout refaire ») : mêmes règles qu'avant (D276–D283, `docs/GISEMENTS.md` ; outils de `v3/gisements/` adaptés dans `d327/gisements/`). Avant, les délais par la route vers les Métropoles sont refaits sur les cartes d'aujourd'hui (`d327/delais12.mjs` : moyenne des 4 saisons à marée mi ; « metropole » = la plus proche ; les 204 départs ne bougent pas). Résultat : chaque base et chaque emplacement endormi a ses 2 gisements, aucun en trop ; 80 emplacements de lancement par planète (27/27/26), les 12 roches rares et les 8 de volume dans chaque territoire, à 25 km au moins des ruches ; production par planète à ±11 % de la moyenne (gisements seuls). Les anciens gisements : `cartes-jeu/_corbeille/avant_D1013/`, `d327/_corbeille/gisements_avant_D1014/`.

**D1015 · 11/12/2026 · Rendu final des cartes : Teide d'abord** (proposition de Claude, en attente de l'avis de Jonathan ; suite de D297) : nouvel outil `maquettes/outils/carte/d327/rendu/` (`LISEZMOI.md`). Le rendu reprend le style des cartes v3 (copie `rendu12.py` du rendu du moteur, la v3 et le moteur ne changent pas) et y met ce que les cartes finies contiennent : la marée des 12 états (estran de chaque saison ; l'hiver, pas de banquise du côté où la marée monte, comme les grilles), les lacs et les 3 lacs de retenue à niveau fixe (fond des retenues creusé), les rivières, fleuves, canaux et cours d'eau des barrages tracés depuis `marees.json` (été : rivières à sec, fleuves et canaux en eau ; automne : crue ; hiver : glace), les forêts denses de la saison. Les rivières des vallons de la v3 ne sont plus dessinées. **Choix provisoires** : pas de mucus dans ces images (calque à part, le jeu le mélange selon le stade de chaque couvée) ; la lave de Teide (fissures, petits cônes) est gardée, c'est le décor des cartes v3 ; pas d'image pour les ruptures de barrage (les grilles suffisent pour l'instant). Planches : `d327/planches/teide_rendu_1_fonds.jpg`, `teide_rendu_2_k42.jpg`. Les 11 autres planètes et les 12 états complets (fond + 32 tuiles K42) seulement après l'accord.

**D1016 · 11/12/2026 · Rendu final de Teide, version 2 : retour de Jonathan** (suite de D1015, toujours en attente de son accord). Jonathan : « je ne veux pas de lave ni de barrage (je rajouterai par-dessus après) » ; les cours d'eau « très mal faits, on dirait un vieux tracé sur Paint, et ils ne se connectent pas à un point d'eau ». Ce qui change dans `d327/rendu/` : **plus de lave ni de cônes volcaniques** sur Teide ; **plus rien des barrages** (ni lac de retenue, ni canal, ni cours d'eau de barrage : il les ajoutera lui-même) ; **les rivières et fleuves deviennent de la vraie eau** : chacune a son propre niveau, qui baisse de la source à la mer, dans un lit creusé dans le relief (berges en pente, fond plus profond au milieu), rendue avec l'eau des lacs (claire au bord, plus sombre au milieu, glace l'hiver) et non plus peinte par-dessus. **Chaque cours d'eau est relié** : il part d'une petite mare de source ou d'un lac, et finit dans la mer (son lit continue en chenal à travers l'estran jusqu'à l'eau profonde, la marée y entre), dans un lac (au niveau du lac) ou dans une autre rivière (au même niveau). L'été, les rivières gardent un filet d'eau au fond du lit (les grilles les laissent libres) ; l'automne, la crue monte sur les berges. Aussi : les cuvettes de l'intérieur sous le niveau des plus hautes eaux, sans lien avec la mer, ne sont plus dessinées comme des plages (prairie basse, eau douce quand elles sont noyées) ; les creux du terrain collés au lit sont remblayés en berge. Le passage (grilles des 12 états) ne change pas. Planches refaites : `d327/planches/teide_rendu_1_fonds.jpg`, `teide_rendu_2_k42.jpg`.

**D1017 · 11/12/2026 · Rendu final de Teide, version 3 : cartes sans eau** (suite de D1016, toujours en attente de l'accord de Jonathan). Jonathan : « je ne veux simplement pas que tu représentes la retenue du barrage, mais tu peux laisser les lacs, les canaux, les petits cours d'eau » ; « pour l'eau on a dit qu'on ferait comme pour le mucus un calque […] tu dois me présenter les cartes sans eau ou à des niveaux vraiment très bas qui ne varieront jamais ». Ce qui change dans `d327/rendu/` : **le canal et les cours d'eau des barrages reviennent** (lits tracés et creusés comme les rivières) ; seule la **retenue** n'est pas dessinée ; la lave reste retirée. **Les images sont rendues sans eau** (`rendu12.py`, `SANS_EAU`, par défaut ; `EAU=1` rend l'ancienne version mouillée) : à chaque endroit, le niveau est celui des plus basses eaux de l'année (le minimum des 4 saisons et des marées), le même en toute saison ; tout ce que la mer peut couvrir un jour est dessiné en sable et vase ; lits des rivières, du canal et fonds des lacs à sec ; l'hiver, givre et neige sur les terres mais pas de glace. **L'eau devient un calque du jeu**, comme le mucus, posé par-dessus à la hauteur voulue. Conséquence : **un fond par saison au lieu de 12 états** (4 fonds + 4 × 32 tuiles K42 par planète). **Lits retravaillés au K42** : largeur qui varie le long du cours, chenal humide qui serpente d'une rive à l'autre, bancs de sable et de graviers à l'intérieur des boucles, herbe sur les vieux bancs, berges plus douces ; les lits ne descendent jamais sous les plus basses eaux (sinon ils passaient en mer). Raccord de la mer d'un bord à l'autre de la carte corrigé (une ligne droite apparaissait à la jointure). **Essai au zoom K421** (4 px par unité ; Jonathan a écrit « K423 », compris comme K421, le zoom le plus proche de `ARCHI-MOTEUR-CARTES.md` §9) : même rendu, calculé plus fin ; 4 fois plus de calcul et de place que le K42 ; le relief source reste au pas de 2 unités. Planches : `d327/planches/teide_rendu_1_fonds.jpg`, `teide_rendu_2_k42.jpg`, `teide_rendu_3_k421.jpg`. Images v2 : `d327/_corbeille/rendu_essai2/` et `rendu_essai3/`.
