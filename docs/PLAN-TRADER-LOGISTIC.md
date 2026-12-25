# Plan · Les ligues Trader et Logistic, et la note des cinq métiers

24/12/2026. Demande de Preda : « travailler sur l'élaboration du gameplay Trader et Logistique, puis que tu notes, afin qu'on ait pour Worker, Raider, Support, tous des gameplay plus ou moins acceptables ».

**Réponse de Preda à la première version (D1849)** : pas d'Iris pour l'instant ; le Trader se développe avec la Bourse, les actions des compagnies des Métropoles, des cours légèrement différents d'une planète à l'autre et des monnaies différentes.

**État** : le Trader est sur le site de test depuis le 24/12 (D1849 à D1854), puis anti-triche et petites compagnies (D1855, D1856). Le Logistic (section 4) a l’accord de Preda (25/12) : carnet de l’État, tournées et ligne régulière codés en local (D1859) ; restent les appels de convois en panne, le contrat d’entretien et l’escorte.

Tous les chiffres sont PROVISOIRES. Les gains sont donnés par jour.

## 1. En bref

- **Trader : le boursier.** Il achète une action là où elle est moins chère, la fait passer sur une autre planète ou attend, et la revend plus cher. Son talent : lire les écarts et les nouvelles avant les autres.
- **Logistic : le transporteur.** L'État et les colons lui confient des charges ; il compose son train et livre à l'heure. Son talent : remplir et ordonner ses wagons.
- La différence : le Trader risque **son argent**, le Logistic risque **ses délais**.
- Les attaques des Raiders et la défense des Supports font bouger les cours du Trader ; les trains du Logistic donnent des cibles au Raider et des escortes au Support.

## 2. Ce qu'on avait avant

| | Ce qui existait | Ce qui manquait |
|---|---|---|
| Trader | Bourse, change, prêts, station marchande, −15 % de port, un Cargo | Une Bourse au cours **calculable d'avance** (la formule est dans un dépôt public), sans plafond, et les mêmes variations partout |
| Logistic | train, colis, courses, lignes des Superviseurs, dépannage des flottes | **Aucun client quand personne n'est connecté** : toutes les courses viennent d'autres joueurs, et le train n'en porte qu'une à la fois |

**Le trou de l'Iris est bouché.** Un seul véhicule Logistique qui passait par l'Iris gagnait 13 000 à 16 500 TX de plus par aller-retour en vendant de l'exotique étranger, plus que n'importe quel métier. L'Iris est fermée (D1849) : la douane et la limite de 600 kg prévues dans la première version ne servent plus.

## 3. Le Trader (codé, D1850 à D1856)

### Son jeu principal : les écarts entre planètes
1. **Dix compagnies, trois planètes, trois monnaies.** Chaque compagnie des Métropoles a une action sur Teide, Aliare et Celean, au prix de la planète, dans sa monnaie. Les trois prix se suivent, à 3 ou 4 % près.
2. **Le tableau du Marché** montre les trois prix côte à côte : en bleu, moins cher que la moyenne ; en orange, plus cher.
3. **Acheter en bleu, puis deux choix** : attendre que le prix remonte sur place, ou **faire passer** les actions sur la planète où elles sont chères. Le passage prend la durée d'un saut (une à trois heures) et coûte 0,5 %. En route, le cours peut tourner.
4. **Les monnaies bougent aussi**, lentement : une bonne affaire en actions peut fondre au change.
5. **Les nouvelles** : environ cinq par jour et par planète. Un tiers de l'effet est immédiat, le reste vient en quelques heures : le premier qui les lit y gagne.
6. **Attaquer l'État compte** (D1854) : une mine, un barrage ou un Superviseur touché peut faire bouger une compagnie de cette planète, tirée au sort ; une fois sur trois au moins, rien ne bouge.
7. **Sept compagnies ont un caractère** (D1853), que les joueurs devinent peu à peu : Defense Steel baisse quand on l'achète, AstroCasse la suit avec retard, LePlein monte avant le week-end. Des rumeurs aident.
8. **Les petites compagnies** (D1856) : une par Métropole, sur sa seule planète. Elles ne reviennent pas à leur prix : on suit leur élan, et elles finissent rachetées avec une prime ou en faillite. C'est là qu'on peut vraiment perdre.

### Les voies faciles
- **Les dividendes** : une action gardée rapporte chaque jour, sans rien faire. Environ un tiers du gain d'un Trader attentif.
- **Le S&NP** (D1856) : une seule action pour les dix grandes compagnies. Un clic, peu de surprises, un quart du gain d'un Trader attentif.
- **Les ordres en attente** : « acheter à 140 ou moins ». Le serveur s'en charge, même joueur absent.

### Ce qui l'empêche de gagner sans fin
- Un portefeuille plafonné, qui grandit avec le niveau de sa Bourse.
- Un gros ordre fait bouger le prix contre lui ; les achats des autres Traders comptent aussi, peu.
- Le hasard est tiré par le serveur : rien ne se devine.

## 4. Le Logistic

### Le convoi, son jeu principal
1. **Le carnet de l'État.** Huit à dix demandes l'attendent toujours, même s'il est seul sur sa planète : des plaques pour un Superviseur abîmé, des marchandises d'une Métropole pleine vers une Métropole vide, des pièces pour la Capitale. Elles partent des vrais besoins, et la livraison change vraiment les stocks et l'état des structures. Celles des colons s'y ajoutent, en tête de liste.
2. **Il compose son train** : plusieurs demandes à la fois, dans l'ordre qu'il choisit, à horaires serrés.
3. **L'ordre des wagons compte.** En gare, on décroche le wagon de queue en un instant ; en sortir un du milieu demande une manœuvre de deux minutes. C'est le casse-tête du métier.
4. **À l'heure : +25 %. En retard : moitié prix.** Le trajet moyen dure trois à quatre minutes, une tournée de cinq gares un quart d'heure.
5. **La route compte** : une ligne est coupée quand son Superviseur est trop abîmé, un détour coûte du temps et des péages. Livrer des plaques à ce Superviseur rouvre la ligne.

### La voie facile
**La ligne régulière** : il choisit une ligne, le train enchaîne seul trois demandes qui s'y trouvent. Les trois quarts du gain d'un convoi bien composé (mesuré, D1859).

### Ravitailler et réparer les flottes (demandé par Preda le 23/12)
- Le dépannage existe déjà ; il lui manque des appels. Les convois routiers des Métropoles tombent parfois en panne : un appel ou deux par jour, au même tarif que ceux des joueurs.
- **Le contrat d'entretien** : un Raider ou un Support le prend pour la semaine ; à chaque retour, le Logistic remet sa flotte en état au prix convenu.

Le ravitaillement des bastions reste comme il est : chacun livre soi-même (réponse de Preda du 21/12 sur le fret vers le front).

## 5. Ce que les cinq se font les uns aux autres

| | Donne | Reçoit |
|---|---|---|
| Worker | véhicules, wagons, carburant, missiles | des livraisons du Logistic, des prêts du Trader |
| Trader | des prêts, des placements (D1865), sa station marchande | des cours qui bougent avec les attaques, une part des gains de ses clients |
| Logistic | des livraisons, des réparations | une escorte, des clients |
| Support | une escorte | une part de la paie du convoi |
| Raider | la menace, donc la valeur des escortes, et des cours qui bougent | des trains à piller |

**L'escorte** est le lien qui manque le plus : un Support charge ses véhicules sur un wagon et se bat si le train est attaqué. Le Logistic lui cède 10 à 40 % de la paie, convenus d'avance. Le Support a ainsi du travail les jours sans attaque, et le Raider des cibles toute la journée. Les trains sont déjà pillables (D948).

## 6. Garde-fous

- Deux joueurs d'accord ne créent aucun TX : l'escorte et l'entretien ne font que passer de l'argent de l'un à l'autre, et deux Traders ne peuvent pas se vendre d'actions.
- Ce que paie l'État est borné par jour et par colon, la Bourse l'est par le plafond du portefeuille ; jouer six fois par jour ne rapporte presque rien de plus que trois.
- Gains pleins jusqu'au niveau 10, moitié moins vite ensuite. Aucun score à part, aucun avantage par planète.
- Écrans au strict minimum : la carte, la liste, les prix.

## 7. Les gains mesurés

Trader : vrai moteur du jeu (`simuler --trader`), huit parties de quarante jours, trois connexions par jour, frais et change payés. Logistic : modèle de calcul (`maquettes/calcul-trader-logistic/`), rien n'est codé.

| Niveau | Trader attentif | Dividendes seuls | S&NP seul | Trader au hasard | Logistic, bien composé | Logistic, au hasard |
|---|---|---|---|---|---|---|
| 1 | 1 319 | 135 | 100 | −70 | 1 313 | 1 036 |
| 5 | 2 308 | 513 | 383 | −513 | 2 241 | 1 405 |
| **10** | **2 885** | **963** | **731** | **−1 063** | **3 547** | **1 973** |
| 20 | 3 609 | 1 402 | 1 078 | −1 584 | 4 290 | 1 800 |
| 30 | 4 017 | 1 828 | 1 420 | −2 114 | 5 114 | 2 362 |
| 50 | 4 687 | 2 656 | 2 097 | −3 106 | — | — |

- Mesuré après D1856. Les petites compagnies, bien suivies, ajoutent 300 par jour au niveau 10 ; prises au hasard, elles en font perdre 190, et jusqu'à 860 dans la pire partie.
- Une seule connexion par jour, niveau 10 : 1 721 (Trader), 2 017 (Logistic).
- Au niveau 10, avec 3, 8 ou 20 Traders sur le marché : 2 268, 2 246 et 2 193 chacun. L'arrivée d'autres Traders ne ruine personne.
- Connaître toutes les règles cachées des compagnies rapporte de 0 à 8 % de plus.
- Acheter et vendre sans regarder **fait perdre** : ce sont les frais et les gros ordres.
- **Triche** (D1855) : un robot connecté toutes les quinze minutes gagne 15 % de plus qu'un bon joueur ; deux complices perdent toujours.
- Une partie complète de trente jours, mesurée avant D1856 : argent, actions et flotte de combat comptés, Trader de 95 000 à 132 000 TX selon la chance du marché, Support 98 000, Raider 71 000, Logistic 70 000 (il ne sait pas encore se servir de son train), sans ligue 64 000. À refaire avec les nouveaux chiffres.

Repères : Worker 2 650 à 4 000, Raider 3 714, Support 2 057 à 3 770.

## 8. Les notes

Sur 10. Ma note mesure l'intérêt du métier à jouer : y a-t-il de vrais choix, de quoi faire chaque jour, des gains corrects, un lien avec les autres ? **Aucun de ces métiers n'a encore été joué par de vrais joueurs pendant plusieurs semaines** : ce sont des avis, pas des mesures.

| Métier | Avant | Après | Pourquoi |
|---|---|---|---|
| **Worker** | **8** | 8 | Le plus complet : ateliers, commandes, casse-têtes, Excavation à jouer. |
| **Raider** | **7** | 7,5 | Route tracée à la main, éclaireur, missiles, vraie prise de risque. Mais une tournée est longue, et il attend une bonne cible. Les trains du Logistic lui en donneraient. |
| **Support** | **6** | **7**, escorte codée | Bon en défense, mais il dépend des attaques des autres : un jour calme, il s'ennuie. |
| **Trader** | **3** | **7,5**, codé | De vrais choix chaque jour (où acheter, faire passer ou attendre, quelle nouvelle suivre), une voie calme, une voie active et, depuis D1856, un vrai risque. Depuis D1865, les autres lui confient leur argent. Ce qui le retient à 7,5 : tout se passe dans des tableaux, rien sur la carte. |
| **Logistic** | **4** | **7,5**, codé | Une bonne base technique (train, lignes, dépannage), mais rien à faire seul et aucun choix en route. |

Le but, « tous acceptables », est atteint quand aucun n'est sous 7.

## 9. Les lots

1. **Fait, sur le site de test** : l'Iris fermée, la Bourse des trois planètes, les ordres en attente, les effets des attaques sur les cours, les caractères des compagnies, les petites compagnies et le S&NP.
2. **Fait, sur le site de test** (D1859) : carnet de l'État, train à plusieurs charges, ordre des wagons, ligne régulière.
3. **Fait, envoyé le 25/12** (D1860 à D1862) : appels des convois en panne, contrat d'entretien, escorte du Support.
4. **Fait, sur le site de test** (D1864) : les colons expédient à nouveau leurs colis, et le Logistic les prend à sa Gare.
5. **Fait, envoyé le 26/12** (D1865, D1866) : l'argent des colons chez un Trader, l'avis d'arrivée des colis.

À chaque lot : essais, simulateur, Wiki, écrans vérifiés en 1366 × 768, 1024 × 768 et téléphone.

Écarté : la tournée de marchandises du Trader (marché de gros, contrats de Leviathan, Cargo affecté, bon de commande), remplacée par la Bourse.
