# Plan de code : l'économie de l'État terran, traçable de A à Z

17/12/2026. C'est un plan, rien n'est codé. Il fait suite à [ETUDE-ECONOMIES-CAMPS.md](ETUDE-ECONOMIES-CAMPS.md) et aux réponses de Jonathan du 17/12 :

- des infrastructures de la planète alimentent la Capitale ;
- la Capitale a des bâtiments de production ;
- les produits vont aux bastions **par trains, qui passent par les gares des Superviseurs** ;
- tout doit être traçable et équilibrable ;
- inspiration : StarCraft 2 ;
- on commence par les **Terrans** ;
- Q-ECO8 : l'État a des installations minières sur la carte qui ravitaillent la Capitale, et les joueurs peuvent y acheter de la roche brute ;
- Q-ECO10 : les soldats sont des châssis units formés à la Caserne, qui consomme une population produite lentement par la Résidence.

Chaque réglage marqué **[à confirmer]** est une proposition. La liste complète est au § 9. Un « oui » suffit.

> **Réponses de Jonathan (17/12, 2ᵉ tour)**
> - **Validés** : les mines d'État (§ 3.2), les trains d'État (§ 3.3), les bastions servis par train (§ 3.5), la Résidence et la Caserne (§ 3.6), le registre (§ 3.1).
> - **Refusé, les usines (§ 3.4)** : « la Capitale doit fonctionner avec les mêmes bâtiments qu'une colonie de joueur, la seule différence c'est qu'elle est de très haut niveau (genre level 500) ». Elle utilise **les recettes les plus optimisées**. Le § 3.4 est réécrit en conséquence (voir § 3.4 bis).
> - **La Caserne sera aussi ajoutée aux colonies des joueurs.**
> - **3ᵉ tour (17/12)** : le carburant se fait à la Raffinerie, mais pas avec la teidite → **le charbon** (D1153, Q-K242) ; la Façonneuse marche jusqu'au niveau 500 sans négatif (D1153) ; la Fonderie a une ligne tous les 10 niveaux, pour tout le monde (D1153) ; **une seule plaque** (son poids : Q-K244) ; « tu peux poursuivre sans t'arrêter ». Les trains d'État **ne brûlent pas** de carburant (Q-K236, D1152) : Q-TER7 est retirée.
> - **Avancement** : **T0 et T1 codés (D1154)** : registre (`etat_registre`), mines à robots d'État avec saturation, achats des colons versés au Trésor. **T2 codé (D1155)** : trains d'État (`moteur::trains_etat`, tables `etat_trains` et `etat_stocks`), route des courses avec attente de ligne, gares en entrepôts de transit, mines → Capitale (0 robot d'État tant que la Capitale ne consomme pas), registre gare par gare, pillage sur les trains. **T3 codé (D1156)** : plaque à 32 kg et quantités du front ÷ 16 (choix B) ; la Capitale fabrique munitions, carburant et plaques avec Raffinerie, Fonderie, Façonneuse et Assembleuse (`moteur::capitale_production`), réglées au plus juste par le décideur (≈ 151 t de roche/h pour Teide) ; ses envois sont pris sur son stock ; les mines d'État fournissent exactement la roche et le charbon ; commande du jour au stock ; fin des usines D864 de munitions et de carburant. Questions : Q-K246, Q-K247. **§ 3.4 ter codé (D1157)** : Foreuse de la Capitale à roche profonde (plus de trains de roche), infrastructures de la carte (mines, raffinerie pétrolière, usine de munitions, habitations) qui règlent sa productivité, fortifiées et attaquables, chacune avec son stock ; réserve 48 h et dotation, marge +10 %, départ sous le besoin et un niveau toutes les 6 h, bastions les plus abîmés servis d'abord ; Assembleuse à lignes dès le début ; vignette « Infra. » et fiches. Questions : Q-K248 à Q-K252. **T4 codé (D1158)** : plus de plaques gratuites ni de remplissage à 60 % (rebâti, il repart vide) ; à chaque lot, ce qui manque au dépôt (munitions, carburant, plaques, tourelles) ; dotation initiale unique au registre ; tourelles de garnison en stock, assemblées à la Capitale, perdues à la chute ; banc du déclin : premier bastion tombé au jour 13,1 sans colons. Questions : Q-K253, Q-K254. **T5 codé (D1159)** : Résidence (chantier `capitale_residence`, habitations de la carte), habitants au stock, Caserne qui forme les escouades (10 habitants, munitions, plaques), escouades livrées par train, plus de reformation gratuite, casernement des bastions. Question : Q-K255. **T6 codé (D1160)** : un Superviseur pose les plaques de sa gare pour se réparer (2 par point), sans plaques il ne se répare plus ; dotation des gares, plaques envoyées par les trains de la Capitale après les bastions ; soins gardés (`soins_structures`) et au registre. Question : Q-K256. **T7 codé (D1161)** : décideur par règles (`moteur::decideur_etat`, ordre des bastions, envois aux bastions et aux gares), quatre lois du front (`priorite_capitale`, `front_prioritaire`, `budget_front`, `effort_de_guerre`), besoins du jour de la Capitale livrés par les colons avec une prime du Trésor, banc de 90 jours sans colons. Question : Q-K257. **Banc d'abondance (D1162)** : avec ≈ 30 colons actifs, le front de Teide tient 90 jours ; avec 10, 3 bastions tiennent ; avec 3 ou moins, tout tombe vers le jour 30 (Q-K258). **D1163** : pour T8, la Capitale aura deux sous-pages, Services et Composants (ses bâtiments comme une colonie, Résidence et Caserne comprises) ; infrastructures réparties sur Teide loin des zergs. **D1164** : réponses à la maquette T8 (Composants sans Gare, en lecture seule ; infrastructure touchée = −20 % × dégâts, cumulés, causés aussi par les Essaims et les événements ; réparée par des plaques, avec l'aide des colons, et seule très lentement ; trains visibles dans le champ de détection ; registre pour la ligue Logistic et /admin). **T8 codé (D1165)** : la Capitale en deux onglets, Services et Composants (ses bâtiments comme une colonie, page de chacun, en lecture seule) ; registre de l'État dans /admin et l'Entrepôt (ligue Logistic) ; trains d'État vus dans le champ de détection ; infrastructures à tous les zooms, rouges si abîmées. **D1166** : les règles de D1164 (dégâts par les hordes et les événements, réparation seule très lente, par les plaques de la Capitale et par les dons des colons). Lot T8 terminé. **D1167** (demande du 17/12) : toute structure d'État revient seule à 100 % en 24 h, et son Chantier a des robots ouvriers qui posent ses plaques (Q-K261). **D1168** : le Constructeur de la Capitale fabrique ces robots, livrés aux bastions par leurs lots et installés directement ailleurs, au plus 6 par Chantier (Q-K262). **D1169** : la Capitale compose des flottes de Réparateurs (plaques et carburant en soute) vers ses structures sous 80 %, qui y travaillent comme des robots ouvriers puis rentrent (Q-K263). **D1170** : les colons mettent au Chantier leurs flottes de Réparateurs arrêtées sur place, avec les plaques et le carburant de leur soute (Q-K264).
> - **Q-K244 tranchée (17/12) : choix B** : plaque à 32 kg, quantités de plaques du front ÷ 16 (≈ 151 t de roche/h pour Teide). À coder au T3.
> - **Matière brute** : « fournis à l'État tout ce dont il a besoin en matière brute afin qu'il puisse transformer, produire et alimenter tous ses bastions actifs (pas de réserve) ». Les mines sont dimensionnées pour couvrir **exactement** les bastions actifs, sans surplus. Les bastions de repli et en réserve ne comptent pas.

## 1. Ce qu'on reprend de StarCraft 2 (les mécaniques, rien d'autre)

On ne reprend que des mécaniques de jeu, sous nos propres noms : ni nom, ni unité, ni image de StarCraft.

| Mécanique de StarCraft 2 | Chez nous |
|---|---|
| Des ouvriers récoltent des champs ; au-delà d'un certain nombre par champ, chaque ouvrier de plus rapporte moins (**saturation**) | Les **robots d'État** travaillent aux postes des mines d'État : 2 par poste, c'est l'optimum, et un 3ᵉ ne rapporte que la moitié |
| Deux ressources : une commune et une rare qu'il faut capter | La **roche brute** (les mines) et le **gaz** (l'usine à gaz, désormais stocké) |
| Le ravitaillement plafonne l'armée, et des bâtiments relèvent ce plafond | La **population** : la Résidence la loge et la fait croître lentement. La Caserne la **consomme** |
| Des bâtiments produisent avec une **file d'attente**, un coût et une durée | Chaque usine de la Capitale et la Caserne ont une **file de production** visible |
| Des extensions de bâtiment débloquent mieux ou plus vite | Les **niveaux de chantier** (déjà là) ; Gen. II plus tard |
| Couper les lignes de ravitaillement adverses | **Piller ou bloquer un train** et saboter une gare (D958, déjà là) |

## 2. La chaîne complète

```
 MINES D'ÉTAT (carte, près des Superviseurs 1, 4, 7)
   robots d'État → ROCHE BRUTE (stock de la mine) ──→ vente aux joueurs (TX → Trésor)
        │
        └─ train de minerai : gare de la mine → … gares des Superviseurs … → CAPITALE
                                                                              │
 COMMANDE DU JOUR (colons) ─────────────────────────────────────────────────→ │
                                                                              ▼
 CAPITALE : STOCK  ←→  USINES (files de production)
   Concasseur-Fonderie : roche brute → MÉTAL
   Usine à gaz         : → GAZ (stocké)
   Laminoir            : métal → PLAQUES
   Arsenal             : métal + gaz → MUNITIONS
   Raffinerie          : gaz → CARBURANT
   Atelier             : métal + plaques → TOURELLES
   Résidence           : → POPULATION (croissance lente, plafond)
   Caserne             : population + munitions + plaques → ESCOUADES (châssis units)
   Centrale, Eaux      : capacité (électricité, eau), sans stock
        │
        └─ trains d'État : Capitale → gares des Superviseurs → gare du bastion → BASTION
                                                   └→ STRUCTURES (plaques pour réparer)
```

**Chaque flèche est une ligne du registre.** Le registre dit d'où vient chaque plaque d'un bastion : de quel train, de quelle file du Laminoir, de quel métal et de quelle roche, extraite par quelle mine.

## 3. Les éléments, un par un

### 3.1 Le registre et les stocks (socle)

- **Table `etat_stocks`** `(planete, lieu, objet, quantite)`. Un lieu, c'est :
  - `capitale`, `mine:<id>`, `gare:<superviseur N>`, `bastion:<rang>`, `train:<id>` ;
  - ou une structure, pour ses plaques de réparation.
- **Table `etat_registre`** `(id, planete, instant, objet, quantite, de, vers, cause, reference)` : on y écrit seulement, on n'efface jamais. Valeurs de `cause` : `extraction`, `achat_joueur`, `livraison_colon`, `commande_jour`, `fabrication_entree`, `fabrication_sortie`, `chargement`, `dechargement`, `pillage`, `combat`, `reparation`, `chute`, `dotation_initiale`, `consommation_horaire`.
- **Module moteur `registre.rs`** : `Mouvement` et `bilan()`, en code pur.
- **Test de contrôle** : pour chaque objet, stock = entrées − sorties. Il passe dans `cargo test` et dans le simulateur. Un écart fait échouer le test.

### 3.2 Les mines d'État (sur la carte)

Elles existent déjà : `infrastructures.rs`, `capitale.toml [[mine]]`, table `stocks_mines`.

- **Postes et robots d'État.**
  - Chaque mine a des **postes** (8 au niveau 1 **[à confirmer]**). Le chantier `mine_<id>` est nouveau, sur le modèle des autres chantiers d'État.
  - Un robot d'État extrait 0,6 t/h de roche **[à confirmer, réglé au simulateur]**. Le 3ᵉ robot d'un poste ne rapporte que la moitié : c'est la saturation.
  - Les robots sont fabriqués à la Capitale : métal plus temps, dans la file de l'Atelier. On peut les perdre si l'Essaim prend la mine.
- **Le gisement est inépuisable**, comme ceux des colons (D277). Seul le débit est limité **[à confirmer]**.
- **Le stock de la mine est réel.** Il ne se recharge plus de lui-même à 400 kg/h : ce sont les robots qui le remplissent.
- **Les joueurs achètent dans ce même stock.** Une **réserve joueurs** (20 t) est toujours gardée pour eux, et l'État ne charge que le surplus **[à confirmer]**. Les TX de ces achats **vont au Trésor**, au lieu d'être détruits comme aujourd'hui (`infrastructures.rs:235`).
- **La mine a une gare** : elle sert depuis la gare de son Superviseur (1, 4 ou 7). Un train de minerai part quand il y a de quoi remplir ses wagons.
- **L'Essaim peut prendre la mine** comme une structure (D847) : l'extraction s'arrête et les robots sont perdus.

### 3.3 Les trains d'État

Aujourd'hui, un « lot » est un train virtuel : sans capacité, sans wagons, routé par une règle gloutonne. On en fait de vrais trains.

- **Une flotte par planète** : 6 trains au départ **[à confirmer]**. Chacun a une locomotive et 8 wagons de 20 t (les mêmes chiffres que le train des Logistic, `ligues.toml`).
  - Les trains sont fabriqués à la Capitale (recette du `chassis_train` : plaques et fil).
  - Un train pillé perd sa cargaison et rentre abîmé. On le répare avec des plaques.
- **La route est `lignes::route`** (Dijkstra sur les gares ouvertes, déjà utilisé par les courses). Elle remplace la règle gloutonne `logistique::suivant` : il ne reste plus qu'**un seul algorithme de route**.
- **Capacité de voie.** Un train d'État **attend** une ligne libre (`premier_depart`) et prend en priorité les 2 lignes réservées à la Capitale (D953). Aujourd'hui, il ne vérifie jamais.
- **Les gares des Superviseurs deviennent des entrepôts de transit.** Elles ont un stock, avec une capacité qui dépend de leur niveau (chantier `superviseur_gare`, déjà là). Le train y décharge ; la gare livre ensuite le bastion de sa région par convoi routier (`livraison_s`, portée 250 u, déjà là). Elle livre aussi les plaques de réparation de son Superviseur.
- **Le carburant.** Les trains d'État brûlent du carburant (0,5 kg/km, comme celui des Logistic, D1152), pris au stock de la Capitale : la logistique a un coût **[à confirmer]**.
- **Pillage et interception** : ce qui existe (D957, D958, D962) passe tel quel du lot au train.
- **Le tracé dessiné des voies** (`cartes-jeu/*/lignes.json`, D222) reste non chargé : on garde le vol d'oiseau ×1,2 **[à confirmer, on pourra le charger plus tard]**.

### 3.4 Les usines de la Capitale (recettes et files)

On remplace `FicheUsine` (un débit sans intrants) par des **recettes** avec entrées, sorties, durée, électricité et niveau de chantier.

| Usine | Entrées | Sortie | Nouveau ? |
|---|---|---|---|
| Concasseur-Fonderie | 2 t de roche brute | 1 t de métal + scories | **nouveau** (chantier `capitale_fonderie`) |
| Usine à gaz | électricité | gaz (désormais **stocké**) | existe |
| Laminoir | 5 kg de métal | 1 plaque | **nouveau** (chantier `capitale_laminoir`) |
| Arsenal | 0,8 kg de métal + 0,2 kg de gaz | 1 kg de munitions | existe, avec des entrées en plus |
| Raffinerie | 0,5 kg de gaz | 1 kg de carburant | existe |
| Atelier | métal + plaques | tourelle Gen I, robot d'État, réparation de train | **nouveau** (chantier `capitale_atelier`) |
| Centrale, Eaux | — | électricité, eau (capacité) | existe, **sans changement** |

- Ce sont des **recettes industrielles d'État**, à part de celles des colons (avec 4 % de ferrite, la chaîne des colons ne pourrait jamais suivre l'échelle de la guerre). Leurs chiffres sont **calés pour reproduire les flux d'aujourd'hui à pleine charge** : 16 bastions × 200 plaques/h, soit environ 16 t de métal/h pour les plaques, et 12 t/h de munitions. Cela demande environ **55 t de roche par heure** pour toute la planète, que les mines plus les commandes des colons doivent couvrir **[à confirmer, réglé au simulateur]**.
- **Les files de production** : chaque usine produit en continu tant qu'elle a ses entrées, selon les **cibles de stock** du décideur (§ 3.7). Les files sont affichées sur la page Usines (`Usines.svelte`, déjà là).
- **La commande du jour** : le minerai livré par les colons **entre dans le stock de la Capitale** (cause `commande_jour`). Le paiement reste celui d'aujourd'hui (Q-ECO13).
- **Les dons aux chantiers d'État** (plaques, munitions, fil) sont aujourd'hui consommés par le chantier. On ne change rien.

### 3.4 bis La Capitale avec les bâtiments d'une colonie (remplace le § 3.4, 17/12)

La Capitale a **les mêmes bâtiments qu'une colonie** : Raffinerie, Fonderie, Façonneuse, Assembleuse, Centrale, plus la Résidence et la Caserne. Ils sont de très haut niveau et utilisent **les recettes les plus efficaces du jeu**. Les « usines » D864 (`capitale.toml [[usine]]`, `logistique::repartir`) disparaissent. Les mines d'État (§ 3.2) remplacent l'Excavation.

Les chiffres ci-dessous sont calculés sur les vraies formules du jeu, par le script `capitale_teide.mjs` (scratchpad du 17/12).

**Les besoins réels (Teide).**

- Seuls les bastions **en service** comptent (« pas de réserve ») : c'est-à-dire actifs ou nids, à 1 300 u au plus du grand nid. **Teide en a 7**, et non 19 comme le dit le commentaire de `capitale.toml:329`, qui est à corriger.
- Pour les autres planètes : Aliare 9, Aurele 11, Celean 6, Jademe 8, Lazuria 7, Meride 8, Naesepe 8, Opaline 10, Ossane 11, Thalys 8, Veyra 7.
- Pour 7 bastions : **2 800 kg/h de munitions** (un plafond : on n'envoie que ce qui a été tiré), **1 400 kg/h de carburant** et **1 400 plaques/h**.

**La meilleure chaîne d'une colonie.**

```
roche brute ─ Raffinerie ─→ 10 % ferrite (+ 70 % teidite, 10 % cuprite, 5 % calcaire, 5 % scories)
ferrite ─ Fonderie ─→ lingot de fer (32 kg de ferrite → 16 kg)
lingots ─ Façonneuse ─→ plaques (plaques_presse : 2 lingots par plaque) et vis (vis_g2 : 16 par lingot)
1 plaque + 2 vis ─ Assembleuse ─→ 20 kg de munitions
```

Le Worker n'a pas besoin de « +10 % » ici : l'État prend les recettes les plus efficaces, sans bonus de ligue.

**Les trois trous trouvés par le calcul.**

1. **Le poids des plaques est incohérent.** Depuis D1148, un lingot pèse 16 kg, et une plaque est faite de 2 lingots, donc 32 kg de fer. Pourtant `objets.toml` lui donne 2 kg, et les quantités du front ont été réglées pour des plaques légères (1 500 plaques par point d'état, 20 000 par dépôt).
   - Avec le D1148 tel quel, 1 400 plaques/h demandent **environ 990 t de roche par heure** pour Teide.
   - Il faut choisir (Q-TER16) :
     - **A.** On garde les quantités du front. Il faut alors environ 990 t/h de roche, une Raffinerie de niveau 402, etc.
     - **B.** On **divise par 16 les quantités de plaques du front** (réparation, dépôt, reconstruction), pour qu'elles parlent de vraies plaques de 32 kg. Il faut alors environ **62 t/h de roche**, et une plaque livrée par un colon pèse enfin autant qu'une plaque de la Capitale. **C'est ma proposition**, avec le poids de la plaque corrigé à 32 kg dans `objets.toml`.
2. **Aucun bâtiment de colonie ne fait de carburant** : on ne peut que l'acheter (Total) ou le brûler. Proposition (Q-TER17) : une sortie « carburant » à la **Raffinerie**, avec **2 kg de teidite pour 1 kg de carburant**. La teidite est en surplus : 70 % de la roche. Les colons y gagnent aussi une façon d'en produire.
3. **Les formules ne tiennent pas au-delà du niveau 50** (`batiments.toml niveau_max = 50`) :
   - la Façonneuse devient négative au-delà du niveau 201, avec son facteur (1 − (n−1)/200) ;
   - la Fonderie n'a qu'une ligne et croît lentement : il lui faudrait le niveau 8 253 ;
   - la Façonneuse ne fait tourner qu'une ligne à la fois.
   - Proposition (Q-TER18) : un **niveau maximum propre à la Capitale** (500), et des formules **prolongées au-delà du niveau 50 seulement**, ce qui ne change rien pour les colons :
     - la Fonderie a des lignes (1 + n/3), comme la Raffinerie ;
     - le facteur de la Façonneuse ne descend pas sous 0,25 ;
     - au-delà du niveau 50, toutes les lignes de la Façonneuse tournent en même temps.

**Les niveaux de la Capitale de Teide (avec la proposition B ; à recalculer avec le script une fois les choix faits).**

Calcul fait à la main sur les formules du jeu. Avec B, les besoins de Teide sont :

- 87,5 plaques/h pour les bastions ;
- 140 plaques et 280 vis/h pour les munitions ;
- en tout, environ 472 lingots/h, soit 15,1 t de ferrite/h, soit **≈ 151 t de roche/h**.

| Bâtiment | Rôle | Niveau | Débit à ce niveau | MW (c0 × (1 + 0,15 (n−1))) |
|---|---|---|---|---|
| Mines d'État | roche brute | — | ≈ 151 t/h pour la planète, sur les 3 mines | — |
| Raffinerie | roche → ferrite, teidite… ; teidite → carburant | **155** | 52 lignes × 2 922 kg/h ≈ 152 t/h | ≈ 241 |
| Fonderie (à lignes) | ferrite → lingots | **58** | 20 lignes × 784 kg/h ≈ 15,7 t de ferrite/h | ≈ 134 |
| Façonneuse (lignes en même temps) | plaques et vis | **≈ 10** | une ligne de plaques ≈ 305/h, une ligne de vis ≈ 790/h | ≈ 28 + machines |
| Assembleuse | munitions | **61** (c'est le goulot) | 140 assemblages/h = 2,8 t de munitions/h | ≈ 120 |
| Centrale | électricité | selon sa formule | ≈ 530 MW à fournir | — |

L'**Assembleuse** fixe la limite : il faut lui donner le niveau 61, ou lui permettre plusieurs lignes au-delà du niveau 50, comme les autres bâtiments.

- Ce n'est pas « 500 partout » : **chaque bâtiment a le niveau qu'il faut** pour couvrir exactement les bastions en service. Le niveau monte quand des bastions entrent en service (un repli qui s'allume), et c'est le décideur de l'État qui le règle.
- Si l'on préfère A, les niveaux se rapprochent de 400 à 500.

**L'Atelier proposé au § 3.4 n'existe plus.** Les tourelles, les robots d'État et les trains se feront avec les recettes qui existent déjà pour les colonies (Assembleuse ; presse du Chantier pour le `chassis_train`). Il reste à vérifier au T3 qu'une recette existe pour chacun ; s'il en manque une, elle sera ajoutée pour tout le monde.

**Les entrées de la Centrale de la Capitale.** Elle brûle du gaz ou du nucléaire. Les mines d'État fournissent la roche, mais pas le combustible. Proposition (Q-TER19) : le combustible de la Centrale de la Capitale reste **une capacité sans stock**, comme l'électricité dans Q-ECO9. On ne remonte pas plus haut.

### 3.4 ter Changement d'idée : la Capitale extrait elle-même, les infrastructures de la carte règlent sa productivité (Jonathan, 17/12, après T3)

Ce bloc **remplace** la partie « mines d'État → trains de roche → Capitale » des § 3.2, 3.3 et 3.4 bis.

**Ce qu'a dit Jonathan (17/12).**

- « Il faut que la Capitale ait toujours dans ses stocks un ou deux jours de réserve (minerai, plaques, munitions, etc.). Les planètes ennemies peuvent cibler ces approvisionnements pour déstabiliser la planète. »
- « Les envois aux bastions doivent toujours avoir une petite marge quand c'est possible. »
- « Le niveau de départ ne doit pas permettre à la Capitale d'alimenter tous les bastions actifs, du moins pas dans tout ce qui est nécessaire : elle peut avoir une très bonne chaîne de production de munitions mais être à la ramasse sur les units. Il faut qu'elle fasse des choix de répartition, ou focalise tout sur un axe le temps de se développer. »
- « La commande du jour livrée par un colon entre dans le stock de la Capitale : oui. »
- « La carte va posséder des infrastructures qui ne livreront pas la Capitale, mais qui agiront sur son état de productivité. La Capitale extrait du sol ses ressources, comme la colonie. Les mines, visibles et attaquables sur la carte, lui feront perdre sa productivité (mine A tombée à 0 % : la Capitale a −20 % sur sa production de roche brute le temps que la mine A se fasse réparer). Même principe pour son raffinage (des raffineries pétrolières sur la carte) ; pour son spawn d'humains, des habitations ; pour couper ses lignes de ravitaillement, on s'en prendra aux Superviseurs. Garde et développe les usines de munitions, de carburant, etc. Le joueur peut venir y acheter indépendamment du stock de la Capitale : ces entreprises ont leur propre stock. »
- « Un bouton dans la colonne (comme Métropole, Bastions…) pour accéder à la fiche de chaque bâtiment d'infrastructure ; ils ont tous une armure, sont fortifiés, etc. Même système que les Superviseurs. »
- « La Capitale a toutes les recherches débloquées : sa Foreuse descend à plusieurs km sous la surface et extrait des roches en très grosse quantité, qui contiennent du charbon, du pétrole, etc., qu'elle raffine pour ses besoins. »
- « L'Assembleuse gagne une ligne tous les 10 niveaux dès le début. » (pour tout le monde)
- Q-K247 (prix de la plaque) : « il faudra équilibrer ».

**Ce que j'en fais (choix provisoires, Q-K248 à Q-K252).**

1. **La Foreuse de la Capitale** tire une **roche profonde** (plusieurs km) : ferrite, charbon, pétrole, teidite, cuprite, scories. Son débit suit son niveau, comme la Raffinerie (lignes 1 + n/3). Les trains de roche des mines vers la Capitale (T2) disparaissent.
2. **Les infrastructures de la carte** (même fiche que les mines, une sorte de plus) : **mines** (Foreuse), **raffineries pétrolières** (Raffinerie), **usines de munitions** (Fonderie, Façonneuse, Assembleuse), **habitations** (la population, au lot T5). Chacune a un état, comme un Superviseur : une flotte d'une autre planète l'attaque, elle se répare. Chacune ôte **20 % × ce qui lui manque d'état** à la productivité des ateliers qu'elle sert (mine à 0 % : −20 % sur la Foreuse). Chacune a **son propre stock**, où les colons achètent (roche, carburant, munitions), à part de celui de la Capitale.
3. **Réserve** : la Capitale vise **48 h** de chaque flux de sa chaîne (roche, lingots, plaques, vis, munitions, carburant) ; elle en reçoit autant au départ (dotation unique).
4. **Marge** : chaque envoi porte **+10 %** de ce qu'il faut au bastion, tant que la Capitale garde au moins 24 h de réserve.
5. **Développement et choix** : au départ, chaque atelier de la Capitale n'est qu'à une part de ce qu'il faudrait (entre 50 et 90 %, différente pour chaque atelier et chaque planète). Toutes les 6 h réelles, elle gagne un niveau, qu'elle met dans l'atelier le plus en retard (elle se focalise sur son goulot). Quand elle manque, elle sert d'abord à plein les bastions les plus abîmés (elle focalise), au lieu de donner à tous la même part.
6. **Les fiches** : une vignette « Infra. » dans la colonne, une page qui les liste (comme Superviseurs et Bastions) et une fiche par infrastructure (état, armure, ce qu'elle sert, son stock).

**Codé : D1157 (17/12).**

### 3.5 Les bastions alimentés par le train

- **Les +200 plaques/h disparaissent** (`front.rs:355-358`). Les plaques arrivent par train.
- **Le remplissage gratuit à 60 % disparaît** (`EtatBastion::neuf`, et la reconstruction `front.rs:332-342`). Un bastion neuf ou rebâti est rempli **par des trains**, pris sur le stock de la Capitale.
- **Dotation initiale** : une seule fois au lancement d'une planète (et une fois par migration pour les planètes déjà ouvertes), inscrite au registre. Elle vaut ce que les bastions en service ont aujourd'hui, plus 3 jours de production dans le stock de la Capitale **[à confirmer]**.
- **Le carburant n'est plus envoyé sans limite** (`serveur/front.rs:478`) : on n'envoie que ce qui manque.
- **Les tourelles de garnison deviennent un stock** : elles sont fabriquées par l'Atelier, livrées par train, détruites quand le bastion tombe, et réparées avec des plaques. La liste fixe de `front.toml [garnison]` devient la **cible** du bastion, plus un don gratuit.

### 3.6 Résidence, population et Caserne (les châssis units)

- **La Résidence** est un nouveau bâtiment de la Capitale (chantier `capitale_residence`).
  - Elle **loge** jusqu'à P habitants : 300, plus 100 par niveau **[à confirmer]**.
  - Elle en **fait naître** lentement : +2 par heure réelle, plus 0,5 par niveau **[à confirmer]**, jusqu'au plafond.
  - Table `etat_population (planete, habitants, maj_le)`.
- **La Caserne** est déplacée à la Capitale. Elle a une file de formation :
  - **une escouade de Prédaciens** (le châssis unit actuel, `flottes.toml:776`) coûte **10 habitants**, 300 kg de munitions et 20 plaques, et se forme en **2 h réelles** **[à confirmer]** ;
  - les escouades formées partent **par train** vers les bastions. Le compteur `escouades_perdues`, reformé gratuitement à 6 par jour, est remplacé par un **nombre réel d'escouades présentes** ;
  - une escouade morte est perdue, avec ses 10 habitants.
- **Le chantier `bastion_caserne`** (par région) devient le **casernement** du bastion : il fixe combien d'escouades il peut loger. L'effet (`batiments_etat.rs:103-110`) change de sens **[à confirmer]**.
- **Plus tard, pas dans ce plan** : les rations (la cuisine n'existe qu'en maquette, D1119), et des Prédaciens de Defense Steel qui puiseraient eux aussi dans la population de la planète.

### 3.7 Le décideur de l'État (par règles, sans Claude)

- **Cibles de stock** à la Capitale et dans chaque bastion. Elles sont fixées dans `donnees/etat.toml`, que les lois peuvent modifier.
- **À chaque passage** :
  1. les usines produisent ce qui est le plus loin de sa cible ;
  2. les trains servent d'abord le bastion **le plus entamé**, puis les gares qui manquent de plaques ;
  3. la Caserne forme tant que la population et les stocks le permettent ;
  4. les robots manquants des mines sont refaits.
- **Les besoins de la Capitale** : chaque jour, au plus 3 produits du stock les plus en dessous de leur cible, publiés pour les colons avec une prime du Trésor (Q-ECO14). La commande du jour devient l'un de ces besoins.
- **Les lois du Parlement** (Q-ECO15) : `priorite_capitale`, `front_prioritaire`, `budget_front`, `effort_de_guerre`. Elles modifient les cibles et les priorités.
- **Claude** (plus tard, lot 10 de l'étude) ne fait que choisir à la place de ces règles, dans les mêmes bornes.

### 3.8 Le temps qui passe (rattrapage)

Les stocks avancent **par pas**, comme la logistique aujourd'hui (pas de 60 s, rattrapage plafonné à 7 jours). À chaque pas : extraction, trains, usines, puis consommation des bastions. Le moteur fait tout le calcul. Le serveur charge l'état, appelle `avancer` et écrit les stocks et le registre dans une seule transaction.

## 4. Fichiers et tables

| Élément | Moteur (nouveau ou modifié) | Serveur | Données | Migration |
|---|---|---|---|---|
| Registre et stocks | `registre.rs` (nouveau) | `etat_economie.rs` (nouveau) | — | `etat_stocks`, `etat_registre` |
| Mines | `infrastructures.rs` (robots, postes, saturation) | `infrastructures` (achats → Trésor) | `capitale.toml [[mine]]` + `etat.toml` | `stocks_mines` absorbée par `etat_stocks` |
| Trains | `trains_etat.rs` (nouveau ; reprend `logistique.rs`), `lignes.rs` (route et attente) | `front.rs`, `lignes.rs` | `etat.toml [trains]` | `etat_trains` (jsonb par planète, comme `logistique`) |
| Bâtiments de la Capitale | `capitale_production.rs` (nouveau) : fait tourner pour la Capitale les calculs de `bilan.rs` (Raffinerie, Fonderie, Façonneuse, Assembleuse, Centrale) au niveau de l'État ; `repartir` retiré | `front.rs` | `batiments.toml` (formules au-delà du niveau 50), `roches.toml` ou `production.toml` (carburant), `objets.toml` (plaque 32 kg), `front.toml` (quantités ÷ 16) | `etat_batiments` (niveaux de la Capitale) |
| Bastions | `front.rs` (fin des +200/h et du 60 %, tourelles en stock) | `front.rs` | `front.toml` | colonnes `escouades`, `tourelles` |
| Population et Caserne | `population.rs` (nouveau), `batiments_etat.rs` | `etat_economie.rs` | `etat.toml [residence] [caserne]` | `etat_population`, `etat_files` |
| Décideur | `decideur_etat.rs` (nouveau) | appel à chaque passage | `etat.toml [cibles]` | — |
| Lois et besoins | `parlement.rs`, `commandes_metropoles.rs` | `parlement`, `bases` | `parlement.toml` | `etat_besoins` |
| Interface | `vue.rs` | `GET /api/etat` (stocks, files, trains, registre filtré) | — | — |
| Client | — | — | `Capitale.svelte`, `Usines.svelte` (stocks et files), carte (trains et mines), page Résidence/Caserne, Wiki, /admin (registre) | — |

## 5. Les lots de code, dans l'ordre

Chaque lot se termine avec : tests verts, simulateur lancé, Wiki à jour, une décision D11xx écrite, puis un envoi sur `main` (adresse d'essai).

| Lot | Contenu | C'est fini quand |
|---|---|---|
| **T0** | Registre et stocks, test de contrôle. On **recopie** seulement les flux actuels dans le registre, sans rien changer au jeu | Le test de contrôle passe, et le registre montre les +200/h et le 60 % comme « dotation » (pour voir les gratuités) |
| **T1** | Mines : postes, robots d'État, saturation, stock réel, réserve joueurs, TX au Trésor | Une mine se vide si on achète trop ; ses robots la remplissent ; le Trésor reçoit les TX |
| **T2** | Trains d'État : flotte, wagons, `lignes::route`, attente de ligne, gares avec stock, carburant ; mines → Capitale | Un train de roche part d'une mine et arrive à la Capitale, et le registre le suit gare par gare. Le pillage marche encore |
| **T3** | La Capitale avec les bâtiments d'une colonie (§ 3.4 bis) : Raffinerie, Fonderie, Façonneuse, Assembleuse, Centrale, avec les recettes les plus efficaces ; formules prolongées au-delà du niveau 50 ; carburant de la Raffinerie ; poids de la plaque et quantités du front (Q-TER16) ; commande du jour → stock ; fin des usines D864 | La Capitale fabrique plaques, munitions et carburant à partir de roche ; sans roche, elle ne fabrique plus rien |
| **T4** | Bastions servis par trains : fin des +200/h, du 60 % et du carburant sans limite ; dotation initiale ; tourelles en stock | Au simulateur, le premier bastion tombe **vers le 14ᵉ jour** sans les colons, comme aujourd'hui (banc du déclin, D1121) |
| **T5** | Résidence, population, Caserne à la Capitale, escouades par train, casernement des bastions | Plus aucune escouade gratuite ; une Capitale sans population ne forme plus personne |
| **T6** | Réparation des structures avec les plaques de leur gare | Un Superviseur sans plaques ne se répare plus |
| **T7** | Décideur par règles, besoins de la Capitale, lois du Parlement | Sans Claude, la planète vit seule 90 jours au simulateur (D1143) |
| **T8** | Interface : stocks, files, trains sur la carte, page Résidence et Caserne, registre dans /admin | Les maquettes sont validées par Jonathan avant ce lot (règle « la maquette fait foi ») |

- **T0 et T1** peuvent se faire en parallèle de la maquette du T8.
- **T2 à T5** se suivent, parce qu'ils touchent les mêmes fichiers (`front.rs`, `logistique.rs`).
- **Chaque lot garde le jeu jouable.** Jusqu'au T4, les anciennes gratuités restent en place pendant que les nouvelles chaînes montent.

## 6. Équilibrage

- Tous les nouveaux chiffres vont dans `donnees/etat.toml`, marqués PROVISOIRE (Q-TER…).
- **Deux bancs** :
  - le **banc du déclin** : sans colons, le premier bastion tombe vers le 14ᵉ jour ;
  - un **banc d'abondance** : avec des colons actifs qui livrent et remplissent les besoins, le front tient.
- Le registre permet de **lire** l'équilibre : ce qui a été produit, perdu au pillage, perdu au combat, et livré par les colons.

## 7. Ce qui ne change pas

Ces éléments restent tels quels :

- les combats ;
- les hordes de l'Essaim (son économie est l'étape suivante) ;
- les bases des colons et leurs chaînes de production ;
- les boutiques de PNJ (Q-ECO12) ;
- le paiement de la commande du jour (Q-ECO13) ;
- l'électricité et l'eau (Q-ECO9).

## 8. Risques

- **Les performances du rattrapage** : 7 jours × pas de 60 s × 3 mines + 6 trains + 7 usines. Il faut mesurer au T2. Si c'est trop lent, on passe à des pas plus longs quand il ne se passe rien, comme le `pas_s` de la logistique.
- **Les planètes déjà ouvertes (adresse d'essai)** : la migration du T4 donne la dotation initiale une fois. Sur l'adresse d'essai, on peut aussi repartir de zéro.
- **Le front qui s'effondre** si un réglage est faux. Les bancs du simulateur bloquent l'envoi tant que le banc du déclin n'est pas tenu.

## 9. À confirmer par Jonathan

Toutes les questions viennent avec une proposition. Les chiffres sont provisoires et seront réglés au simulateur.

| N° | Proposition |
|---|---|
| Q-TER1 | **Robots d'État et saturation** : 8 postes par mine au niveau 1 ; 2 robots par poste, c'est l'optimum ; le 3ᵉ rapporte la moitié ; 0,6 t/h par robot |
| Q-TER2 | **Gisements des mines inépuisables**, seul le débit est limité (comme les gisements des colons, D277) |
| Q-TER3 | **Les joueurs achètent dans le stock de la mine**, avec une réserve de 20 t toujours gardée pour eux ; leurs TX vont au Trésor |
| Q-TER4 | **6 trains d'État par planète**, de 8 wagons de 20 t, fabriqués et réparés à la Capitale |
| Q-TER5 | **Une seule route pour tous les trains** (Dijkstra des courses), avec attente d'une ligne libre ; on garde le vol d'oiseau ×1,2 au lieu du tracé dessiné |
| Q-TER6 | **Les gares des Superviseurs sont des entrepôts de transit** (capacité selon le niveau de la Gare), qui livrent le bastion et le Superviseur de leur région |
| Q-TER7 | **Les trains d'État brûlent du carburant** (0,5 kg/km), pris sur le stock de la Capitale |
| Q-TER8 | **Recettes industrielles d'État à part** de celles des colons, calées sur les flux d'aujourd'hui (≈ 55 t de roche par heure pour la planète) |
| Q-TER9 | **Trois nouveaux bâtiments de la Capitale** : Concasseur-Fonderie, Laminoir, Atelier (noms provisoires), plus la Résidence |
| Q-TER10 | **Dotation initiale unique** : le remplissage actuel des bastions en service, plus 3 jours de production dans le stock de la Capitale |
| Q-TER11 | **Résidence** : 300 habitants, plus 100 par niveau ; +2 naissances/h, plus 0,5 par niveau |
| Q-TER12 | **Une escouade de Prédaciens = 10 habitants + 300 kg de munitions + 20 plaques, en 2 h réelles**, formée à la Caserne de la Capitale et livrée par train |
| Q-TER13 | **`bastion_caserne` devient le casernement** du bastion (combien d'escouades il loge) |
| Q-TER14 | **Plus tard** : les rations pour la Caserne et la Résidence, et les Prédaciens de Defense Steel pris eux aussi sur la population |
| Q-TER15 | **L'ordre des lots T0 à T8** du § 5, en commençant par T0 + T1 |

**Après le 2ᵉ tour (17/12)** : Q-TER1 à 7, 10 et 12 sont validées avec les blocs du § 3 qui les portent. Q-TER8 (recettes d'État à part) et Q-TER9 (nouvelles usines) sont **refusées** : voir le § 3.4 bis. Restent ouvertes :

| N° | Proposition |
|---|---|
| Q-TER16 | **Plaques : choix B**. La plaque pèse 32 kg (2 lingots de 16 kg, comme le veut D1148) ; les quantités de plaques du front sont divisées par 16 (réparation 1 500 → ≈ 94 par point, dépôt 20 000 → 1 250, reconstruction 400 → 25) ; la Capitale de Teide demande alors ≈ 151 t de roche/h |
| Q-TER17 | **Carburant** : une sortie de la Raffinerie, 2 kg de teidite pour 1 kg de carburant, utilisable par tous (colons et Capitale) |
| Q-TER18 | **Niveau max de la Capitale : 500**. Au-delà du niveau 50 seulement : Fonderie et Assembleuse à lignes, Façonneuse avec toutes ses lignes en même temps et un facteur de temps qui ne descend pas sous 0,25. Rien ne change pour les colons |
| Q-TER19 | **Combustible de la Centrale de la Capitale** : une capacité sans stock (pas de mine de gaz ni d'uranium) |
| Q-TER20 | **Le niveau de chaque bâtiment de la Capitale est réglé par le décideur**, juste ce qu'il faut pour les bastions en service. Il monte quand un repli s'allume |
| Q-TER21 | **La Caserne des colonies** forme les mêmes escouades que celle de la Capitale. Les colons ont donc aussi une **Résidence** (même bâtiment, même population lente), car tout le monde a les mêmes bâtiments. Elle s'ajoute comme l'Assembleuse l'a été (D1149) : environ 25 fichiers. C'est un lot à part, **T5 bis**, après le T5 |
