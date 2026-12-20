# Étude : les économies de l'Essaim et de l'État terran, traçables de A à Z

17/12/2026. C'est une étude : rien n'est codé, aucune décision n'est prise. Elle suit [ETUDE-SDK-RUST-ESSAIM.md](ETUDE-SDK-RUST-ESSAIM.md).

## 0. La demande de Jonathan (17/12)

> « Il faudrait créer pour le zerg et le terran des infrastructures de production pour qu'il produise une ressource, qu'il l'utilise pour créer leurs unités, et qu'il gère ces unités pour qu'il y ait une traçabilité de A à Z sans possibilité de faire spawn illimité. […] La Capitale peut émettre des besoins qui seront remplis par les joueurs, mais peut-être pas. […] Il faut que le jeu puisse fonctionner automatiquement sans abonnement de Claude. […] Les votes au Parlement pourraient être l'expression des joueurs à Claude sur ce qu'ils pensent avoir besoin. »

## 1. Principes proposés

1. **Rien n'apparaît.** Toute unité, toute munition et toute plaque vient d'une infrastructure qui l'a produite. Elle sort d'un stock enregistré en base, et elle finit quelque part : consommée, tuée, perdue à la chute ou rendue au stock. Chaque mouvement est écrit dans un **registre**.
2. **Le jeu tourne sans Claude.** Chaque camp a un **décideur par règles**, qui est le fonctionnement normal. Claude n'est qu'une option : il prend les mêmes décisions, dans les mêmes bornes, et la même validation contrôle ses ordres. S'il n'y a plus de crédit, plus de clé, une panne ou un budget dépassé, les règles reprennent la main sans que les joueurs le voient.
3. **Le moteur reste pur.** Il calcule comment les stocks avancent (production, consommation, combat). Le serveur garde les stocks et le registre. Le simulateur rejoue tout sans réseau.
4. **Les joueurs restent le cœur du camp terran.** L'État produit, mais pas assez seul : ce qui lui manque, il le demande aux colons (les **besoins**, § 6).
5. **L'équilibrage actuel sert de point de départ.** Aujourd'hui, sans aide des colons, le premier bastion tombe vers le 14e jour (D1121, banc du déclin). La nouvelle économie doit d'abord reproduire ce rythme, mesuré par le simulateur, avant qu'on le règle autrement.

## 2. Ce que les audits ont trouvé (17/12)

Deux relectures complètes du code ont été faites. Les chiffres viennent des fichiers de données, et j'ai revérifié les constats les plus importants dans le code.

### 2.1 L'Essaim : aucun stock

La table `couvees` ne garde que la naissance, la position, la santé, la destruction et la minuterie de sortie. Rien d'autre n'est enregistré.

| Constat | Où |
|---|---|
| La biomasse, les larves, les reines et les unités par heure sont **recalculées à partir de l'âge** de la couvée. Rien n'est consommé : la « production » ne sert qu'à régler la minuterie de la prochaine sortie. | `moteur/couvees.rs:209-326`, `:453` |
| Le niveau de la couvée vient de son seul âge (D654) : elle grandit sans rien payer. | `moteur/couvees.rs:166-195` |
| La composition d'une horde sort d'une table de niveau, sans rien prélever. | `moteur/hordes.rs:213-253`, `combat.rs:1354` |
| Une horde contre un bastion est multipliée par **38**. Le commentaire du fichier dit encore « 7 fois » : il y a une incohérence à corriger. | `donnees/front.toml:197-199`, `moteur/hordes.rs:316` |
| Une horde contre une base est mise « à sa mesure » de la défense, jusqu'à **64 fois**. | `moteur/hordes.rs:353-395` |
| Les **pertes ne sont jamais décomptées**. Les survivants et les hordes qui rentrent ne reviennent à aucun stock, et la ligne de la horde est effacée après 2 jours. | `combat.rs:1525`, `serveur/hordes.rs:395-437`, `:578` |
| Les couvées de la carte naissent déjà âgées. Elles **repoussent à l'infini**, à pleine santé, 3 jours après leur destruction. | `serveur/bases.rs:317-372` |
| Les nids, l'invasion (3 couvées par planète) et la horde qui infecte un bastion ne coûtent rien. | `serveur/bases.rs:339`, `serveur/essaims.rs:252`, `moteur/front.rs:646` |
| Les tourelles vivantes et la garde de la couvée sont **dérivées du niveau**. Leurs pertes ne sont pas comptées. | `moteur/couvees.rs:385-449`, `combat.rs:711-800` |

### 2.2 L'État terran : l'aval est traçable, l'amont part de rien

La partie aval est **déjà propre** :

- les lots Capitale → Métropole → Superviseurs → bastion : ils voyagent, peuvent être bloqués ou pillés, et sont persistés ;
- le dépôt de chaque bastion, avec les munitions consommées au combat, le carburant consommé à l'heure et les plaques posées en réparation ;
- les livraisons des colons, qui sont retirées de leur soute ;
- le Trésor, qui ne crée pas d'argent : il paie dans la limite de sa caisse et tient un journal.

La partie amont, elle, part de rien :

| Constat | Où |
|---|---|
| Les 5 usines de la Capitale (centrale, eaux, gaz, Arsenal, Raffinerie) n'ont **aucune matière première**. La capacité qu'elles n'envoient pas est perdue. Elles n'ont aucun stock. | `donnees/capitale.toml [[usine]]`, `moteur/logistique.rs:109-224` |
| Chaque bastion reçoit **+200 plaques/h**, sans usine ni lot. | `donnees/front.toml:23`, `moteur/front.rs:355` |
| Un bastion neuf, ou rebâti, est **rempli à 60 %** sans rien payer : 400 plaques livrées en rapportent 12 000. C'est le plus gros « spawn » du jeu. | `moteur/front.rs:189-203`, `:332-343` |
| La Caserne reforme **6 escouades par jour sans rien payer**, alors que les colons, eux, achètent leurs Prédaciens. | `donnees/front.toml:53`, `moteur/front.rs:350` |
| Les tourelles de garnison sont une liste fixe : jamais fabriquées, jamais détruites. | `donnees/front.toml:94-104` |
| Les Superviseurs, les Métropoles et la Capitale se réparent de **13,33 %/h** sans rien payer. | `moteur/superviseurs.rs:253` |
| **Le minerai de la commande du jour disparaît** : aucune usine ne s'en sert. Il est payé en TX créés. | `moteur/actions.rs:4137-4238` |
| Les boutiques de PNJ (munitions, carburant, plaques) ont un stock illimité. | `donnees/metropole.toml` |
| Aucune loi du Parlement ne touche à l'économie de l'État. | `donnees/parlement.toml` |

## 3. Le registre commun

C'est une seule table, `registre_camps`, sur le modèle de `tresor_mouvements` qui existe déjà :

```
planete | camp (essaim:<id> / etat) | ressource | quantite (+/-) | lieu (couvée, bastion, Capitale, lot…) | cause | instant
```

Le champ `cause` prend une de ces valeurs : `production`, `fabrication`, `envoi`, `reception`, `combat_perte`, `retour`, `chute`, `livraison_colon`, `dotation_initiale`, `essaimage`, `reparation`…

**Contrôle** : un test vérifie à chaque passage que, pour chaque ressource, stock actuel = dotation initiale + produit − consommé − perdu. Si l'égalité ne tient pas, le test échoue : un « spawn » oublié se voit tout de suite.

Le panneau /admin affiche le registre d'une couvée ou d'un bastion. On y lit d'où vient chaque unité.

## 4. L'économie de l'Essaim (proposition)

### 4.1 La chaîne

```
sol / mucus ─(Extracteur)→ BIOMASSE ─┐
grand nid ─(reines)→ Couveuse → LARVES ─┴→ Bassin génétique → UNITÉS PRÊTES (par type)
                                                     │
            ┌────────────────────────────────────────┼─────────────────────┐
            ▼                                        ▼                     ▼
     garde de la couvée                   hordes (Essaimoir)      Frontière (tourelles vivantes)
            │                                        │
            └──── pertes au combat ←─────────────────┴──→ survivants rentrent au stock
```

### 4.2 Les règles proposées

- **Stocks par couvée** (nouvelles colonnes de `couvees`, ou une table `couvee_stocks`) : biomasse, larves, unités prêtes par type, et niveaux des 5 bâtiments.
- **La croissance se paie.** Un bâtiment monte de niveau en dépensant de la biomasse, et non plus avec l'âge. Une couvée affamée ne grandit plus.
- **Une horde puise dans le stock.** Sa taille ne peut pas dépasser les unités prêtes.
  - Le ×38 disparaît, remplacé par une **production plus forte**, réglée pour retrouver le rythme du banc du déclin.
  - La « mesure » d'une base devient un **plafond** : la horde ne prend que ce qu'il faut, le reste attend au stock.
- **Les pertes se comptent.** Le combat renvoie les morts par type. Les survivants rentrent au stock de leur couvée. Si leur couvée est détruite, ils rejoignent la plus proche du même Essaim, ou meurent s'il n'y en a aucune.
- **La garde et les tourelles vivantes** sont des unités du stock, fabriquées avec de la biomasse et perdues au combat.
- **La santé** remonte en consommant de la biomasse, au lieu de sauter d'un coup à 1.
- **Le grand nid produit les reines** (D847 : « le grand nid peut être complètement éradiqué »). Une couvée ne pond qu'avec ses reines. **Sans grand nid, il n'y a plus de nouvelles reines** : l'Essaim s'éteint lentement, couvée après couvée. C'est ce qui rend la guerre gagnable.
- **Essaimage au lieu de repousse.** Une couvée détruite ne repousse plus d'elle-même. Une couvée voisine (ou le grand nid) peut en refonder une sur l'emplacement, en dépensant de la biomasse, une reine et des unités. C'est visible sur la carte, et les colons peuvent l'empêcher. Les nids des événements deviennent ces essaimages.
- **Invasion transportée.** Quand une planète est perdue, les couvées d'invasion sont **prises sur le stock** de l'Essaim vainqueur (reines et unités), au lieu d'apparaître. Leur taille dépend de ce qui reste de cet Essaim.
- **Infection d'un bastion.** La horde qui prend un bastion y reste en garnison. C'est elle que les colons doivent nettoyer, et non une horde inventée pour l'occasion.

### 4.3 Le décideur par règles de l'Essaim (sans Claude)

C'est le comportement actuel, réécrit sur les stocks : il attaque le bastion qui l'attire, sinon les colons à sa portée, et très rarement les Superviseurs (D938). Il y ajoute seulement trois choix nouveaux, faits par règles :

- **quoi produire** : un mélange fixe par Essaim, la « recette » de sa fiche ;
- **quand essaimer** : dès que le stock dépasse un seuil ;
- **combien garder en défense** : une part fixe.

## 5. L'économie de l'État terran (proposition)

### 5.1 La chaîne

```
gisements de l'État ─┐
commande du jour (colons) ─┴→ STOCK DE LA CAPITALE (minerais, métal)
                                   │
         centrale/eaux/gaz (capacité, sans stock : on garde)    Fonderie d'État → MÉTAL
                                   │                                  │
                 Arsenal → MUNITIONS   Raffinerie → CARBURANT   Laminoir → PLAQUES   Atelier → TOURELLES
                                   │
                         lots par la chaîne (existe déjà)
                                   ▼
             dépôts des bastions / réparation des structures / Caserne (escouades)
```

### 5.2 Les règles proposées

- **Stock de la Capitale** (une table) : minerais, métal, munitions, carburant, plaques, tourelles.
- **Les usines consomment.** L'Arsenal fabrique les munitions à partir de métal et d'électricité, la Raffinerie le carburant à partir de gaz. Un **Laminoir** (nouveau bâtiment de la Capitale) fabrique les plaques à partir de métal.
  - L'électricité, l'eau et le gaz restent une **capacité** sans stock, comme aujourd'hui (centrale et usines de la planète). Je propose de ne pas pousser la traçabilité jusque-là (Q-ECO9).
- **D'où vient le métal ?**
  - en partie des **gisements de l'État** (une production propre, limitée par ses installations) ;
  - surtout de la **commande du jour** : le minerai livré par les colons entre enfin dans le stock de la Capitale, au lieu de disparaître.
- **Les +200 plaques/h et le remplissage à 60 % disparaissent.** Les plaques partent du Laminoir par lots. Un bastion neuf ou rebâti est rempli **par des lots**, pris sur le stock de la Capitale. Au lancement d'une planète, une **dotation initiale** est inscrite une fois au registre.
- **Les escouades se recrutent.** La Caserne forme une escouade en dépensant des rations (la cuisine des rations n'existe qu'en maquette, pas dans le code : lot à venir, D1119), des armes (munitions) et du temps. Une escouade morte n'est plus remplacée gratuitement.
- **Les tourelles de garnison sont fabriquées** par un Atelier, livrées par lots, détruites quand le bastion tombe, et réparables avec des plaques.
- **Les structures (Superviseurs, Métropoles, Capitale) se réparent avec des plaques**, prises dans le stock le plus proche de la chaîne. Une structure qui n'a plus de plaques ne se répare plus.
- **Les boutiques de PNJ** (munitions, carburant, plaques) : leur stock pourrait venir de celui de la Capitale. Je propose de les laisser comme elles sont pour l'instant (Q-ECO12).

### 5.3 Le décideur par règles de l'État (sans Claude)

- **Production** : il fabrique ce dont le stock est le plus loin de sa cible (cibles fixes par planète).
- **Ravitaillement** : la priorité actuelle (bastions en service, puis abonnés), le bastion le plus entamé d'abord.
- **Besoins** : il publie ce qui manque (§ 6).
- **Parlement** : il applique les lois en vigueur (§ 7).

## 6. Les besoins de la Capitale

- **Chaque jour, la Capitale calcule ce qui lui manque** : cible − stock − ce qui arrive. Ce calcul ne demande aucun Claude.
- **Elle publie au plus 3 besoins**, en reprenant la forme de la commande du jour, qui en devient un cas particulier. Par exemple : « 40 t de fer », « 5 000 plaques », « des rations pour la Caserne ».
- **Les colons les remplissent, ou pas**, contre une prime payée par le Trésor, dans la limite de sa caisse (même règle que la prime du front).
- **S'ils ne les remplissent pas**, la Capitale produit moins, et le front décline plus vite : « peut-être pas » a donc un vrai effet sur la partie.
- **Avec Claude**, le Gouvernement choisit et rédige les besoins dans les mêmes bornes. **Sans Claude**, les règles le font.

## 7. Le Parlement, voix des joueurs

On ajoute des lois **à choix fixes** : pas de texte libre, donc pas de prompt injection possible et rien à modérer.

| Loi proposée | Options | Effet |
|---|---|---|
| `priorite_capitale` | munitions / carburant / plaques / réparations / Caserne | l'usine servie en premier |
| `front_prioritaire` | un secteur de la planète (nord, est…) ou « le plus menacé » | le bastion ravitaillé en premier |
| `budget_front` | 25 / 50 / 75 % de la caisse | la part du Trésor réservée aux primes du front et des besoins |
| `effort_de_guerre` | normal / mobilisation | en mobilisation, la Capitale coupe d'abord les abonnés pour servir le front (D864) |

- **Sans Claude** : la loi votée s'applique telle quelle, comme aujourd'hui.
- **Avec Claude** : le Gouvernement **lit les résultats des votes** (et les intentions de vote en cours de semaine) comme la parole des colons. Il doit les respecter, mais il peut en régler les détails. Les votes deviennent ainsi « l'expression des joueurs à Claude ».

## 8. Le jeu sans Claude

- Un **décideur** par camp et par planète, avec deux versions qui rendent le même type d'ordres :
  - **par règles** : toujours là, déterministe, celui que joue le simulateur ;
  - **Claude** : seulement si une clé existe, si l'interrupteur /admin est sur « Claude », et si le **plafond de dépense** du mois n'est pas atteint.
- **Tout échec ramène aux règles**, pour ce tour seulement, et le panneau /admin le note : erreur, délai dépassé, refus, réponse invalide, ou plafond atteint.
- **Rien ne dépend de Claude pour avancer.** Les stocks, la production, les combats et les besoins tournent tout seuls. Claude ne fait que choisir mieux.

## 9. Ce qui manque : les lots de travail

| Lot | Contenu | Dépend de |
|---|---|---|
| L0 | Registre et test de contrôle ; correction de l'incohérence ×38 / « 7 fois » | — |
| L1 | Essaim : stocks par couvée, hordes prises sur le stock, pertes comptées, retour des survivants — **codé (D1320, 20/12)** : ×38 payé par une production ×7, banc du déclin refait | L0 |
| L2 | Essaim : croissance payée, garde et tourelles prises sur le stock, santé payée — **codé (D1321, 20/12)** | L1 |
| L3 | Essaim : reines du grand nid, essaimage au lieu de repousse, invasion transportée, garnison des bastions infectés — **codé (D1322, 20/12)** | L2 |
| L4 | État : stock de la Capitale, usines qui consomment, Laminoir, commande du jour qui remplit le stock | L0 |
| L5 | État : bastions remplis par lots, dotation initiale, Caserne qui recrute, tourelles fabriquées, réparations payées | L4 |
| L6 | Besoins de la Capitale (et commande du jour fondue dedans) | L4 |
| L7 | Lois du Parlement (§ 7) | L4 |
| L8 | Décideurs par règles des deux camps (sur les nouvelles économies) | L3, L5 |
| L9 | Simulateur et banc du déclin rééquilibrés ; le Wiki mis à jour | L8 |
| L10 | Décideur Claude (optionnel), plafond de dépense, panneau /admin | L8 |

Les lots L1 à L3 (Essaim) et L4 à L7 (État) touchent des fichiers différents : ils peuvent avancer en parallèle.

## 10. Questions pour Jonathan

Pour chaque question, je donne **ma proposition**. Il suffit de répondre « oui » ou de corriger.

**Essaim**

- **Q-ECO1.** D'où vient la biomasse ?
  - Proposition : l'Extracteur la tire du sol à un débit fixe par niveau. **Plus le mucus couvre de terrain, plus il en tire**, ce qui donne une raison de nettoyer le mucus.
- **Q-ECO2.** Le grand nid seul produit les reines. Sans grand nid, l'Essaim s'éteint lentement : est-ce bien la façon de « gagner la guerre » ?
  - Proposition : oui.
- **Q-ECO3.** Une couvée détruite ne repousse plus d'elle-même ; elle est refondée par essaimage, que l'on voit venir. Est-ce que les nids des événements deviennent ces essaimages ?
  - Proposition : oui.
- **Q-ECO4.** On supprime le ×38 contre les bastions et on monte la production pour garder le rythme du banc du déclin ?
  - Proposition : oui, réglé au simulateur.
- **Q-ECO5.** Les unités mortes laissent-elles de la biomasse sur place, que les colons peuvent ramasser (comme le butin du nid) ?
  - Proposition : oui, un peu.
- **Q-ECO6.** Un Essaim peut-il prendre la biomasse d'un Essaim rival qu'il a vaincu ?
  - Proposition : non, pour rester simple.

**État terran**

- **Q-ECO7.** Le remplissage gratuit à 60 % disparaît et une dotation initiale est donnée une seule fois au lancement de la planète ?
  - Proposition : oui.
- **Q-ECO8.** L'État a-t-il ses propres gisements, ou dépend-il entièrement des colons pour le minerai ?
  - Proposition : de **petits** gisements d'État, juste assez pour un déclin lent sans les colons. Avec les colons, il tient.
- **Q-ECO9.** On garde l'électricité, l'eau et le gaz comme une capacité sans stock, sans remonter à leur combustible ?
  - Proposition : oui.
- **Q-ECO10.** La Caserne recrute avec des rations et des munitions. D'où viennent les soldats ?
  - Proposition : une population de Prédaciens de la planète, qui se renouvelle lentement : une limite naturelle.
- **Q-ECO11.** Faut-il un nouveau bâtiment de la Capitale (le Laminoir) pour les plaques, ou l'Arsenal les fait-il ?
  - Proposition : le Laminoir, sur le modèle des autres usines (chantier, page). Le nom est provisoire.
- **Q-ECO12.** Les boutiques de PNJ (munitions, carburant, plaques) restent-elles illimitées ?
  - Proposition : oui pour l'instant. On en reparle après L5.
- **Q-ECO13.** La commande du jour est payée en TX créés. Faut-il que ce soit le Trésor qui paie ?
  - Proposition : **non**. Ce serait un grand changement de l'économie des colons. On garde le paiement actuel, et seul le minerai entre maintenant dans le stock de la Capitale.

**Besoins et Parlement**

- **Q-ECO14.** Au plus 3 besoins par jour, payés par le Trésor dans la limite de sa caisse ?
  - Proposition : oui.
- **Q-ECO15.** Les 4 lois du § 7 te conviennent-elles ? Faut-il en retirer ou en ajouter ?
- **Q-ECO16.** Faut-il que les colons puissent écrire des propositions libres au Parlement ?
  - Proposition : **non**, seulement des choix fixes. Un texte libre envoyé à Claude permettrait aux joueurs de lui glisser des consignes (prompt injection).

**Claude**

- **Q-ECO17.** Quel plafond de dépense par mois avant de repasser automatiquement aux règles ?
  - Proposition : à fixer quand tu auras choisi le modèle. 20 $ pour commencer, sur l'adresse d'essai.
- **Q-ECO18.** Les joueurs savent-ils si c'est Claude ou les règles qui décident ?
  - Proposition : non, c'est invisible. Seul /admin l'affiche.

**Ordre de travail**

- **Q-ECO19.** On commence par L0 + L1 (registre et stocks de l'Essaim), qui corrigent le plus gros des « spawns » ?
  - Proposition : oui. Puis L4 + L5 côté État.
