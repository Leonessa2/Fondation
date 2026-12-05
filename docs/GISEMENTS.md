# Gisements et minerai exotique — ressources des planètes (05/12/2026)

Conversation « Cartes des six autres planètes ». Décisions **D276 à D288**. Version du 05/12, 10 h 29 (choix de Jonathan :
**même production sur toutes les planètes + un minerai exotique par planète**). Les spécialités par planète (D279) sont abandonnées.
**Carte interactive des 9 planètes : `maquettes/cartes_concepts/v3/gisements/carte_gisements.html`** (s'ouvre dans le navigateur, PC et téléphone). Planches : `maquettes/cartes_concepts/v3/gisements/gisements_<planète>.jpg` · tableau : `equilibrage_gisements.png` · données :
`cartes-jeu/<planète>/gisements.json`. Outils : `maquettes/outils/carte/v3/gisements/` (gisements.py, exotique.py, carte_gis.py, planche_eq.py).

## 1. Règles validées par Jonathan
- Chaque base reçoit **2 gisements : un de volume, un rare**, liés à l'emplacement (on ne choisit pas), **inépuisables**.
- **Toutes les planètes produisent les mêmes quantités** de chaque minerai.
- **Chaque planète a son minerai exotique**, produit en grande quantité, présent dans toutes ses roches, **fait pour être vendu**.
- **Tous les autres minerais sortent en petite quantité.**
- Le **cours de l'exotique dépend du volume** : bas chez soi, très intéressant sur une autre planète → on vient le **voler** (raids) ;
  celui qui va le vendre lui-même ailleurs a de grandes chances de se faire **intercepter et dépouiller** par les habitants.

## 2. Les minerais exotiques (D282)
| Planète | Minerai exotique |
|---|---|
| Teide | Téidite (déjà dans le jeu ; nom à garder ou « Teidium » : Q-EXO1) |
| Aliare | Aliarium |
| Celean | Céléanium |
| Jademe | Jadémium |
| Naesepe | Naesépium |
| Méride | Méridium |
| Thalys | Thalysium |
| Veyra | Veyrium |
| Ossane | Ossanium |
Ils ne servent pas aux recettes de fabrication pour l'instant (Q-EXO2) : ils se vendent.

**12 minerais habituels** (D286) : fer, cuivre, aluminium, charbon, titane, lithium, terres rares, uranium, **argent** (8 TX/kg chez Sellr),
or, platine, diamants. L'argent vient de la roche RM06 « argentifère » (argent + cuivre) et un peu du sous-sol.

## 3. Composition des roches (D282, à reporter dans `roches.toml`)
Sur une planète, **chaque roche** (sous-sol compris) donne en raffinant : **40 % du minerai exotique de la planète**, ses minerais
habituels à **¼ des parts de D276**, 5 % de pertes, le reste en scories. Les roches sont les mêmes sur toutes les planètes ; seul
l'exotique change de nom.

| Roche | Minerais habituels (part par kg de roche) | Scories |
|---|---|---|
| RB01 Hématite | fer 0,1625 | 0,3875 |
| RB02 Chalcopyrite | cuivre 0,1125 | 0,4375 |
| RB03 Charbon brut (sous-sol seulement) | charbon 0,20 | 0,35 |
| RB04 Uraninite | uranium 0,025 | 0,525 |
| RB05 Minerai aurifère | or 0,0075 | 0,5425 |
| RB06 Minerai platinifère | platine 0,00625 | 0,54375 |
| RB07 Bauxite | aluminium 0,125 | 0,425 |
| RB08 Ilménite | titane 0,0875 | 0,4625 |
| RB09 Spodumène | lithium 0,075 | 0,475 |
| RB10 Monazite | terres rares 0,05 | 0,50 |
| RB11 Kimberlite | diamants 0,00375 | 0,54625 |
| RM01 Sulfuré polymétallique | cuivre 0,0625 + or 0,0025 + platine 0,0015 | 0,4835 |
| RM02 Quartz ferrugineux aurifère | fer 0,0875 + or 0,005 | 0,4575 |
| RM03 Pegmatite complexe | lithium 0,0375 + aluminium 0,0625 | 0,45 |
| RM04 Titanifère ferrugineuse | titane 0,05 + fer 0,075 | 0,425 |
| RM05 Uranifère cuprifère | uranium 0,0125 + cuivre 0,0625 | 0,475 |
| RM06 Polymétallique argentifère | **argent 0,025** + cuivre 0,0625 | 0,4625 |
| RM07 Terres rares complexe | terres rares 0,0375 + aluminium 0,05 | 0,4625 |
| RM08 Carbonée minéralisée | charbon 0,125 + uranium 0,0125 | 0,4125 |
| RM09 Minerai diamantifère | diamants 0,0025 + fer 0,075 | 0,4725 |
| RM10 Sulfuré aurifère | or 0,0055 + cuivre 0,05 | 0,4945 |

- Plus de vitesse bonus en gisement (D276) : toutes les lignes extraient au même rythme ; l'exotique fait l'essentiel de la valeur.
- Le sous-sol garde ses parts de roches (hématite 20 % … kimberlite 1 %).
- La Raffinerie sort cette composition ; les tris « large / fin / sélectif » de D314 sont remplacés (Q-GIS6). Le tri sélectif peut
  rester comme outil : il double la part d'un minerai habituel choisi, au détriment des scories.

## 4. Répartition des gisements (D277, D279, D281)
- **Volume** (8 roches : hématite, chalcopyrite, bauxite, ilménite, spodumène, pegmatite, titanifère, carbonée RM08) : **régions
  géologiques** d'une douzaine de bases, deux régions voisines différentes, les 8 roches dans chaque territoire.
- **Rare** (12 roches : uraninite, aurifère, platinifère, monazite, kimberlite, RM01, RM02, RM05, RM06, RM07, RM09, RM10) : dispersés ;
  **aucun des 6 voisins les plus proches** n'a le même ; même répartition dans les 3 territoires.
- **Mêmes proportions sur toutes les planètes** (D281). Charbon brut jamais en gisement (RM08 à la place).
- Emplacements endormis : gisements inexploitables tant qu'ils dorment. Rien aux Superviseurs, Métropoles, Capitale.
- Le gisement sert à choisir **quel minerai habituel** on récupère (pour fabriquer) : les rares rendent la **coopération entre voisins**
  nécessaire pour les recettes avancées.

## 5. Cours de l'exotique (D283, recalé par D287)
- **Sur sa planète** : le Sellr de chaque Métropole l'achète **1,5 TX/kg** (cours plancher, marché saturé).
- **Sur une autre planète** : chaque Métropole a un **stock** S de chaque exotique étranger. Chaque vente l'augmente ; la Métropole en
  écoule **5 % par heure**. Cours = **7,5 × 10 t / (10 t + S)** TX/kg, jamais sous 1,5.
  Si n bases y vendent toute leur production en continu : 1 base → 6,0 TX/kg · 2 → 5,4 · 5 → 3,4 · 10 → 2,2 · 20 et plus → 1,5.
  Le cours remonte de lui-même quand on arrête d'y vendre (il revient à moitié chemin en ≈ 14 h).
  Un exotique se vend mieux là où personne ne l'apporte : il faut **répartir** (Métropoles, planètes, moments).
- Le cours est **affiché** (Bourse pour les Traders, D73 ; prix de rachat Sellr pour tous).
- Effort de Guerre (§13 de la Bible) : la planète gagnante obtient **+20 %** sur le cours de son exotique vendu ailleurs, pendant le bonus.
- Ordre de grandeur pour une base (3 lignes de mine de 100 kg/h) : **120 kg/h d'exotique** + environ 70 TX/h d'autres minerais.
  Tout vendu chez soi : **≈ 250 TX/h**. Exotique vendu ailleurs : **≈ 790 TX/h** si on est seul sur ce marché, **≈ 480 TX/h** à 5 vendeurs.

## 6. Voler et intercepter (D284)
- **Raid** : piller une base d'une autre planète rapporte son exotique (pillage de minerai, plafond 25 % du stock, Bible §11.2 ter).
  Le pillard le rapporte chez lui et le vend à sa Métropole, où c'est un minerai étranger : bon cours. Une base qui garde un gros stock
  d'exotique devient une cible.
- **Aller vendre soi-même sur une autre planète** :
  - à l'arrivée en orbite, **tous les habitants de la planète reçoivent une alerte** : « Cargaison d'aliarium en approche : 3,2 t, vers
    Port-Sélène », avec le point d'atterrissage et l'heure d'arrivée à la Métropole ;
  - chaque Métropole a **3 zones d'atterrissage pour les étrangers**, à **30 min de vol** au moins d'elle (D288) ; le vendeur choisit la sienne,
    qui n'est révélée qu'à son atterrissage : on ne peut pas tout garder en se postant à un seul endroit ;
  - les bots de la planète interceptent comme des joueurs (mêmes règles, D41) : le risque existe même là où il y a peu de joueurs réels ;
  - les radars des Superviseurs la suivent (contrebande, Bible §11.4 ; Avis de Recherche) ;
  - **qui la met à 0 % récupère sa soute** (dans la limite de la place dans la sienne ; le reste est perdu) et peut revendre l'exotique
    à sa propre Métropole, où il est étranger donc bien payé ;
  - parades : escorte (Support en couverture), vaisseau **Furtif** (pas d'alerte générale, seulement les radars), passer par un **Trader
    local** qui rachète (Bible §11.3), choisir une Métropole peu surveillée.
- **Le raider qui rentre chez lui** avec du butin n'est pas annoncé sur sa propre planète ; les alliés de la victime peuvent l'intercepter
  au départ (règles d'interception actuelles).

## 7. Contrôles (modèle : 3 lignes de mine de 100 kg/h par base)
- Chaque minerai habituel : **même production sur les 9 planètes à 3 % près**.
- Production d'une base (kg/h) : exotique 120 · fer 9,8 · cuivre 6,4 · aluminium 3,6 · charbon 2,9 · titane 1,9 · lithium 1,5 ·
  terres rares 1,0 · uranium 0,63 · argent 0,26 · or 0,23 · platine 0,08 · diamants 0,06.
- Autres minerais d'une base : 61 à 83 TX/h selon ses gisements ; l'exotique est identique pour tous → **revenu chez soi 240 à 265 TX/h**.

## 8. Recettes de fabrication (D280 revu, D285)
1. **Budget de minerais** des recettes (± 30 %), pour 1 000 kg de minerais habituels consommés (charbon à part, brûlé par la Centrale) :
   **fer 403 · cuivre 264 · aluminium 148 · titane 79 · lithium 61 · terres rares 42 · uranium 26 · argent 11 · or 9 · platine 3 · diamants 2,5**.
2. **Progression** : Gen I fer et cuivre (le sous-sol suffit) · Gen II + aluminium, titane · Gen III + lithium, terres rares, uranium ·
   Gen IV + or, platine · Gen V + diamants.
3. **Dès la Gen III, au moins 3 minerais dont 2 venant de gisements rares différents** : on ne peut pas tout faire avec ses deux
   gisements, il faut acheter aux voisins (coopération).
4. Les petites quantités sont voulues : les minerais rares s'utilisent au gramme près dans les objets de valeur. Un objet doit valoir
   plus que ses minerais au prix de Sellr, sinon personne ne fabrique.
5. Familles : structure (fer, titane, aluminium) · électricité et électronique (cuivre, argent, or, terres rares) · stockage d'énergie (lithium) ·
   réacteurs (uranium) · propulsion (titane, platine) · optique, lasers, forage (diamants, terres rares).

## 9. Autocritique (05/12/2026, 12 h 30)
Ce qui allait mal et a été corrigé :
1. **Cours mal calibré pour notre monde (corrigé, D287).** La version de 11 h 45 divisait le prix par 2 à 50 t vendues en 24 h : il fallait
   ≈ 17 bases sur le même marché. Avec 50 joueurs réels au plus (plus des bots) et 2 planètes au lancement, le marché n'aurait jamais
   baissé : tout le monde exporte à 7,5, vendre chez soi ne sert à rien, et « le cours dépend du volume » ne se sentirait pas. Désormais
   un stock qui s'écoule de 5 %/h et 10 t pour diviser le prix par 2 : dès 2 à 5 vendeurs, ça se sent.
2. **Interception trop facile à verrouiller (corrigé, D288).** Avec une seule zone d'atterrissage, quelques joueurs postés dessus
   bloquaient tout export : plus personne n'exporte, plus de jeu. 3 zones par Métropole, révélées à l'atterrissage ; les bots
   interceptent aussi, pour que le risque existe même sur une planète peu peuplée.
3. **RM06 « argentifère » sans argent (corrigé, D286)** : l'argent est le 12e minerai.

Ce qui reste fragile (à surveiller) :
4. **Les gisements pèsent peu tant que les recettes n'existent pas.** L'exotique fait ≈ 70 % du revenu ; un gisement ne change le revenu
   que de ±10 %. Tant que seuls le fer et le cuivre servent à fabriquer, avoir de la kimberlite ou de la bauxite ne change rien pour le
   joueur. → idée n° 1 ci-dessous, ou des recettes Gen II tôt dans la progression.
5. **Les scories.** Une roche donne ≈ 46 % de scories : ≈ 140 kg/h par base, soit un Entrepôt de niveau 1 (10 t) plein en 3 jours. À
   vérifier par le Code avec le Recycleur (D552) ; sinon baisser les scories au profit des pertes.
6. **Le charbon de la mine ne suffit jamais à la Centrale** (≈ 3 kg/h produits, 160 kg/h brûlés par une chaudière Gen I) : on l'achète à
   LePlein. Voulu : la mine ne remplace pas l'énergie.
7. **Collusion.** Un exportateur peut se faire « intercepter » par un ami de la planète d'arrivée, qui revend au bon cours. C'est un
   Trader local déguisé : acceptable, et l'exotique ainsi revendu compte quand même dans le stock du marché (le cours baisse pareil).
8. **Tout le monde a le même exotique sur une planète** : pas de commerce d'exotique entre voisins ; leur intérêt commun est d'exporter
   ensemble (escortes, convois), ce qui est plutôt bon pour la coopération.

## 10. Idées : choix de Jonathan (05/12, 10 h 52)
- **Commandes des Métropoles : OUI** (D289, §11).
- **Taxe sur l'exotique étranger : OUI** (D290, §12). Le « port franc » avec escorte payante n'est pas retenu.
- Filon riche : **NON**. Droit d'extraction (louer son gisement) : **NON**.

## 11. Commandes des Métropoles (D289)
- **Chaque lundi à 12 h**, chaque Métropole publie **3 commandes** de minerais habituels, valables **7 jours** (tâche automatique du
  serveur, aucune action manuelle).
- Choix des minerais : tirés parmi les 11 minerais habituels (pas le charbon) ; **au moins un minerai rare** (uranium, argent, or, platine,
  terres rares, diamants) chaque semaine ; jamais le même minerai deux semaines de suite dans la même Métropole ; les 3 Métropoles d'une
  planète ne demandent pas le même minerai la même semaine.
- **Quantité** = ce que 4 bases ayant le gisement de ce minerai produisent en 3 jours avec une ligne de mine de 100 kg/h
  (ex. titane, ilménite : 8,75 kg/h × 72 h × 4 ≈ **2,5 t** ; argent, RM06 : 2,5 kg/h × 72 × 4 ≈ **720 kg** ; diamants, kimberlite :
  0,375 kg/h × 72 × 4 ≈ **108 kg**). Arrondie proprement.
- **Prix** : **× 2** le prix de Sellr pour un minerai de volume, **× 3** pour un minerai rare.
- **Livraison** : comme une vente à Sellr (le cargo vient chercher, on est payé pour ce qui est emporté) ; chacun livre la quantité qu'il
  veut, n'importe quel joueur peut livrer (aussi un étranger) ; la commande se ferme quand la quantité est atteinte ou à la date limite.
  Une barre montre l'avancement (« 1,6 t / 2,5 t »).
- Où la voir : page de la Métropole, onglet Sellr « Commandes » ; annonce sur le Canal Radio à la publication et à 80 % de remplissage.
- But : les gisements rapportent tout de suite (avant les recettes) ; les voisins s'associent pour remplir une commande (celui qui a le
  gisement mine, l'autre transporte ou complète avec son sous-sol).
- Coût pour l'économie : une commande vaut de quelques milliers à ≈ 15 000 TX ; 9 commandes par planète et par semaine, à comparer à
  ≈ 42 000 TX gagnés par semaine par une seule base. Ça pimente sans déséquilibrer.

## 12. Taxe sur l'exotique étranger (D290)
- **Loi votée par le Parlement de la planète** (Bible §12.3) : taux de **0 à 30 %**, par paliers de 5 %, **0 % tant que rien n'est voté**.
- S'applique à **toute vente d'exotique étranger** dans les Métropoles de la planète : vendeurs venus d'ailleurs, **et aussi les pillards
  de la planète** qui revendent chez eux le butin de leurs raids.
- La taxe va au **Trésor public** de la planète (aides, chantiers de la Capitale).
- Le cours affiché est le prix **après taxe** ; la page Sellr indique le taux en vigueur.
- Jeu politique : une planète de pillards vote 0 % ; une planète qui veut se protéger des exportateurs étrangers (ou financer sa
  Capitale) monte la taxe. Les Traders le savent et choisissent où vendre.

## 13. Les 80 emplacements du lancement (D291)
Au lancement, chaque planète n'aura qu'environ 80 bases occupées (50 joueurs réels au plus, plus des bots). Ce sont les emplacements de
départ « les plus optimisés ». Ils sont choisis et équilibrés à part (`depart80.py`, contrôle `verif80.py`) :
- **27 / 27 / 26 par Métropole**, parmi les 68 de départ de chacune (D204) : profil de distances le plus au milieu des fourchettes D200,
  **à 250 u au moins de toute ruche**, et **même distance moyenne à sa Métropole dans les 3 territoires**.
- **Gisements rares** : dans chaque territoire, **les 12 roches rares, 2 ou 3 de chaque** ; et entre bases du lancement, aucun des 6 voisins
  occupés les plus proches n'a le même (1 ou 2 exceptions sur Teide et Ossane).
- **Gisements de volume** : dans chaque territoire, **les 8 roches**, en petites taches de 3–4 bases (mosaïque de départ) au lieu des
  grandes régions. → **Tous les minerais existent dans chaque territoire dès le premier jour** (avant, titane, lithium ou argent manquaient
  dans 9 territoires sur 27).
- Revenu : identique pour tous (même exotique, gisements à ±10 %).
- Marqués `"lancement": true` dans `cartes-jeu/<planète>/gisements.json` ; bouton « Les 80 emplacements du lancement » dans la carte interactive.

| Planète | Distance moyenne à sa Métropole (u), M1/M2/M3 | Voisin le plus proche (u, médiane) | Ruche la plus proche (u, minimum) | Voisins de lancement au même gisement rare |
|---|---|---|---|---|
| Teide | 681/677/703 | 86/72/70 | 250 | 2 |
| Aliare | 816/814/817 | 75/81/78 | 250 | 0 |
| Celean | 748/748/748 | 80/74/71 | 251 | 0 |
| Jademe | 771/739/771 | 73/76/72 | 250 | 0 |
| Naesepe | 778/710/769 | 71/77/73 | 251 | 0 |
| Meride | 702/665/664 | 76/84/80 | 250 | 0 |
| Thalys | 849/850/851 | 71/82/70 | 251 | 0 |
| Veyra | 828/829/829 | 71/68/76 | 250 | 0 |
| Ossane | 727/689/727 | 85/69/66 | 254 | 1 |

Avant correction : 2 à 14 exemplaires selon la roche rare, ruche à 197 u sur Naesepe, distance à la Métropole variant jusqu'à 30 % entre
territoires (Aliare 704 / 921 u), une dizaine de voisins au même gisement rare par planète.

## 14. Ordre d'installation des premiers colons (D292)
Question de Jonathan : placer les 27 premiers joueurs du même côté, ou les répartir sur les 80 emplacements ? **Du même côté.**
Comparaison sur les 9 planètes (moyenne) :

| | 27 joueurs dans un même territoire | 9 dans chacun des 3 territoires |
|---|---|---|
| Minerais présents entre joueurs | tous | il en manque parfois un |
| Roches rares différentes | 12 sur 12 | 11,2 |
| Joueur le plus proche | 77 u | 108 u |
| Trajet pour trouver un minerai qu'on n'a pas | 138 u | 394 u (× 2,9) |

Règle : les colons s'installent **dans l'ordre du champ `ordre`** (1 à 80) : territoire de la Métropole 1 d'abord (1–27), puis 2 (28–54),
puis 3 (55–80). Dans un territoire, on part du cœur du groupe ; chaque nouveau colon s'installe près des autres et reçoit, tant que possible,
une roche rare (puis de volume) que personne n'a encore : **dès 12 colons, les 12 roches rares sont présentes** (sur les 9 planètes), à 63
à 87 u les uns des autres. Les bots complètent les autres territoires pour que le monde soit vivant ; des amis qui arrivent ensemble
peuvent prendre des numéros voisins. Outil : `ordre80.py`. Carte interactive : la case « 80 emplacements du lancement » affiche les numéros.

