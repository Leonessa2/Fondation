# PLAN — Le jeu du Worker, de la roche au kit (22/12/2026)

> Demande de Preda (22/12) : jouer la chaîne Excavation → Raffinerie → Fonderie → Façonneuse → Assembleuse → Constructeur →
> Fusionneur en vrai Worker, en faire une critique sévère, puis l'améliorer jusqu'au niveau « triple A » : tout peut se
> fabriquer, avec des recettes et des composants logiques, amusants et équilibrés.
> Travail fait seul, dans un dossier à part (`code-worker`, branche `worker`), rien d'envoyé. Décisions : plage D1600–D1699.

## 1. La critique (état du jeu au 22/12, matin)

### Bloquant : on ne peut pas jouer la chaîne

1. **Impasse dès la première ligne.** Avec ses machines de départ, le Worker ne monte qu'une des 22 lignes connues : la barre.
   Huit machines (tuyau, pont, mélangeur, tapis rapide, Aiguilleur, Tourneuse, Empileuse et Peintre Gen. 2) n'existent nulle
   part : ni recette, ni vente, ni butin. La Coupeuse et la Formeuse Gen. 2 ne se trouvent qu'au Commandement 30, 5 fois sur 100.
2. **Tout ce qui suit en dépend** : pas de câble sans tuyau, pas de circuit sans câble, et 21 recettes demandent un circuit.
3. **Des cercles sans entrée** : le moule carré demande un écrou, l'écrou demande le moule carré. Pareil pour l'étoile et le
   croisillon, le moulin et l'hélice.
4. **Presque rien ne se fabrique** : 96 objets que les enseignes vendent n'ont aucune recette (véhicules et leurs pièces,
   tourelles, robots, androïdes, baies, blindages, armes, kits de bâtiment, modules…).
5. **Le Constructeur, « dernier stade », ne fait que quatre moules. Le Fusionneur ne sait que passer 10 Gen I en 1 Gen II.**

### Grave : travailler fait perdre de l'argent

6. **Une plaque coûte 83 TX de métal et se revend 6 TX.** Le lingot est passé de 1 à 16 kg (D1148), la plaque de 2 à 32 kg
   (D1156), mais pas son prix ni les autres pièces : une barre de 4 cubes pèse 250 g, une vis 62 g.
7. **Les munitions** : 97 TX de métal pour 20 kg qui valent 12 TX.
8. **70 % de la roche ne sert à rien** : la teidite n'entre dans aucune recette. Le calcaire, la ferraille, les débris de fer et
   de cuivre, le titane non plus. Les fiches disent que les débris « se refondent » : c'est faux.
9. **Presque aucune pièce ne se revend** : une ligne qui tourne trop remplit l'Entrepôt pour rien.

### Pénible : l'écran ne guide pas

10. Pour chaque fabrication : choisir le plan, lancer, retourner chercher chaque matière dans l'Entrepôt, la charger, attendre,
    vider. Cinq bâtiments de suite, sans jamais voir ce qui manque ni d'où cela vient.
11. 36 recettes dans une petite liste sans rayon ni recherche, sans dire lesquelles sont faisables.
12. Les capacités s'affichent en « kg/h » alors qu'elles comptent des objets.
13. Rien ne dit au Worker par où commencer ni quelle machine viser ensuite.
14. Un cuirassé et un moule prennent le même temps.

## 2. Ce qu'on veut : une chaîne lisible, chaque étage a son rôle

| Étage | Bâtiment | Ce qu'il fait | Ce qui le nourrit |
|---|---|---|---|
| 1 | Excavation, Raffinerie | Roche → teidite, fer, cuivre, calcaire, déchets | La mine, les mines d'État, les flottes |
| 2 | Fonderie | Coulées de fer, de cuivre et de **teidite** ; **refond** la ferraille et les débris | La Raffinerie, les épaves |
| 3 | Façonneuse | 17 pièces, sur des lignes que le joueur monte | Les coulées |
| 4 | Assembleuse | Les **composants** (circuit, faisceau, moteur électrique, capteur, calculateur, blindage…), les munitions, les petits équipements | Les pièces, les épaves |
| 5 | Constructeur | Les objets complexes : robots, véhicules, tourelles, kits de bâtiment, **kits de véhicule** | Les composants, les métaux rares rapportés par les flottes |
| 6 | Fusionneur | Des kits identiques → **un kit de haut niveau, jusqu'au niveau 30** | Les kits du Constructeur |

Règles de l'économie, vérifiées par des tests :

- **Tout s'obtient** : chaque objet du jeu a au moins une source, chaque recette est atteignable depuis la première ligne.
- **Rien ne sert à rien** : chaque matière et chaque pièce entre dans une recette, ou se vend.
- **Travailler rapporte** : ce qu'on fabrique vaut toujours plus que ce qu'on y met.
- **Pas d'argent gratuit** : tout acheter pour fabriquer puis revendre à la Métropole fait perdre.
- **Fabriquer coûte moins qu'acheter** : le Worker vend moins cher que l'enseigne et gagne quand même.
- **Le poids se tient** : une pièce pèse ses cubes, un composant ne pèse pas plus que ce qu’on y met (sauf un châssis, qui porte son moteur).
- **Deux voies partout** (confort contre marge) : acheter cher, ou faire et chercher.

Les expéditions ont leur place dans la chaîne : la ferraille des épaves devient du fer, les composants récupérés lancent les
premières machines Gen. 2, le titane, le lithium et l'uranium entrent dans les objets avancés.

## 3. Les lots

| Lot | Contenu | État |
|---|---|---|
| W1 | Une chaîne sans impasse, des poids et des prix justes, la refonte, la teidite | |
| W2 | Des composants et une recette pour tout ; niveaux et durées au Constructeur | |
| W3 | Kits de véhicule et Fusionneur jusqu'au niveau 30 | |
| W4 | Trouvailles des flottes utiles à la chaîne | |
| W5 | Écrans : rayons, recherche, « Charger et lancer », arbre d'une recette, étape suivante | |
| W6 | Un Worker joué par le simulateur, plusieurs façons de jouer, équilibrage | |
| W7 | Rejouer dans le vrai jeu, corriger, Wiki, décisions, tests complets | |

Les chiffres sont de Claude (mesurés), PROVISOIRES.

## Suivi du 22/12 (après-midi)

- Fait : commande en chaîne (D1613), files qui avancent (D1614), prix et recettes rééquilibrés (D1615), commandes des compagnies (D1616).
- Fait : la vente laisse ce qui est réservé (D1617), une pièce partie se refait (D1618), « s'achète tout fait » (D1619), la Fonderie sert chacun son tour (D1620), parcours d'un débutant mesuré (D1621), un atelier dit ce qu'il attend (D1622), les lignes disent vrai et partent tout de suite (D1623).
- Vérifié à l'écran : vente, Façonneuse, Assembleuse, Constructeur, Fusionneur, pose d'un kit sur un véhicule. Tailles : 1366 × 768 partout, 1024 × 768 pour l'Assembleuse, téléphone pour la vente et l'Assembleuse.
- Reste ouvert : Q-K337 (alliage façonnable), Q-K338 (commandes des compagnies), image du panneau composite, tous les missiles au Constructeur (Q-ING74).
- Fait (soir) : trois étages de plus sous l'Excavation (D1624), matériaux mis de côté et Bras plus attentif (D1625), vitesse de la Façonneuse par niveau (D1626). Mesuré avec des bases légales : le gain monte à chaque palier, du niveau 5 au niveau 30.
- Fait (soir) : grands moments et collection du Constructeur (D1627) ; maquette jouable de trois idées de mini-jeu pour le Constructeur (Q-K339).
- Preda a validé les trois étages sous l'Excavation (D1624) et choisi le plan de montage (Q-K339).
- Fait ensuite : le plan de montage dans le jeu, pour les 94 objets du Constructeur, avec le hall en 3D (D1628).

## Où en est le jeu du Worker (avis de Claude, 22/12, après D1629)

Avis donné en rejouant la chaîne à l'écran et avec le simulateur ; **aucun vrai joueur ne l'a encore essayé**.

**Solide** : tout se fabrique, chaque pièce sert, une grosse commande se lance d'un clic, rien ne se perd en route, chaque niveau rapporte jusqu'au 30.

**Encore loin d'un triple A**, par ordre d'importance :

1. **Trois bâtiments sur sept n'ont pas de vrai jeu** : Excavation, Raffinerie et Fonderie sont des listes et des files. L'Assembleuse a le sien depuis D1632 : le jeu des bras de la maquette, porté dans le jeu (Preda, 22/12 : « l'un travaille la forme, l'autre les assemble »). Ses étoiles donnent des objets en plus (D1634).
2. ~~Un casse-tête résolu ne revient plus.~~ Réglé pour trois ateliers : commandes spéciales, une nouvelle par atelier chaque semaine (D1636).
3. **L'usine ne montre pas le travail du joueur** : les scènes animées (Fonderie, Façonneuse, Assembleuse, Constructeur) sont belles, mais en bas de page ; hors Fonderie, elles tournent même à l'arrêt et ne montrent pas l'objet en cours. Rien à l'Excavation ni à la Raffinerie. Aucun son d'atelier.
4. **Les compagnies commencent à avoir un visage** : trois personnages passent les commandes spéciales (D1636), mais sans histoire ni suite.
5. ~~Après le niveau 30, les processeurs du Commandement freinent tout.~~ Réglé : processeurs de Gen III à V (D1630), bâtiments jusqu'au niveau 100 (D1631).

D1630 à D1634 envoyées sur le site de test le 22/12 au soir (670d4315). Avis de Claude après cet envoi : 7/10. Commandes spéciales faites ensuite (D1636). Suite : maquettes jouables de l'Excavation (à côté des ROBX) et de la Fonderie, deux voies partout (D1635).
