# Plan · Les ligues Raider, Support et Logistic

23/12/2026. **Rôles donnés par Preda le 23/12 ; la première proposition (Raider contre l'Essaim, Support mécanicien du front) est abandonnée.** Branche locale `raider-support` (dossier `code-raider`). Rien en ligne.

## 1. Les rôles, selon Preda

**Raider : l'attaquant, l'offensif du groupe.**
- Un peu plus de véhicules dans ses flottes.
- Il pille surtout les colonies de la planète voisine.
- Il attaque des couvées ou des joueurs pour ralentir leur développement, et les infrastructures de la planète ennemie.
- Son bâtiment, le Lance-missiles, affaiblit le bouclier des colonies ou les flottes en support.
- Il cherche à s'infiltrer sans être repéré par les Superviseurs.
- Il fait son beurre en vendant du minerai exotique.

**Support : le défenseur.**
- Il défend les colonies de sa planète, intercepte et affaiblit les Raiders en route vers elles.
- Il place pour un temps ses flottes en renfort sur une colonie ou un bastion.
- Il surveille avec des plateformes les zones que les Superviseurs ne voient pas.
- Il fait son beurre en récupérant la marchandise volée des Raiders qu'il intercepte.
- Sa ligue lui paie une prime pour chaque % enlevé à la flotte qui attaque une colonie qu'il défend.
- La Capitale fait appel à lui pour aider un bastion.

**Logistic : il transporte, ravitaille et répare les flottes.**

## 2. Ce qui existait déjà, et ce qui manque

| | Déjà dans le jeu | À construire |
|---|---|---|
| Raider | raids sur les colonies, attaque des Superviseurs, mines et villes, Lance-missiles contre les couvées, chance d'être repéré par chaque Superviseur | flottes plus grosses, exotique d'abord, butin des mines, missiles sur les boucliers et les renforts, route discrète |
| Support | couvrir une colonie, renforcer un bastion, intercepter, tendre une embuscade, reprendre le minerai volé | prime au % enlevé, plateformes de surveillance, appels de la Capitale |
| Logistic | train, colis, courses, ravitaillement des bastions | réparer et ravitailler les flottes des autres joueurs |

## 3. Comment les trois se répondent

- Le Raider choisit une route qui évite les Superviseurs ; le Support pose ses plateformes sur ces passages, et le Raider ne sait pas où elles sont.
- Le Raider use le bouclier au missile ; le Support en renfort encaisse et touche sa prime. Un Périmètre armé de contre-mesures en arrête une bonne part (D1817).
- Les structures de l'État ennemi sont des cibles faciles (mines, raffineries, usines, habitations) ou difficiles (bastions, Superviseurs, Métropoles, Capitale, barrages, quand les colons de la planète les ont armés) ; les Workers fabriquent les missiles des deux camps (D1820, D1821).
- Le Raider rentre chargé, donc plus lent ; le Support l'attend au retour et reprend le minerai.
- Le Logistic remet les deux en état ; le Worker leur vend véhicules, munitions et missiles.

## 4. Les gains

- Le minerai exotique étranger se vend jusqu'à cinq fois son prix d'origine, et son cours baisse à mesure qu'on en vend : le frein aux gros gains existe déjà.
- Visée : à niveau et temps de jeu égaux, autant que le Worker, à 15 % près.

## 5. Les bâtiments

| Ligue | Elle monte | Elle délaisse |
|---|---|---|
| Raider | Spatioport, Lance-missiles, Caserne, Périmètre | Fonderie, Façonneuse, Assembleuse, Constructeur, Fusionneur |
| Support | Spatioport, Périmètre, Caserne | les mêmes |
| Logistic | Quai, Entrepôt, Gare, Radar | les mêmes |

## 6. Les lots

1. Raider. 2. Support. 3. Logistic. 4. Missiles Gen I et II, contre-mesures du Périmètre (D1816 à D1819). 5. Contre-mesures et salves sur les structures de l'État (D1820, D1821). À chaque lot : essais, images aux trois tailles, Wiki.

Laissé de côté tant que Preda n'en a pas parlé : l'opération de la semaine commune, les quêtes propres à chaque ligue.

## Annexe · Les mesures

Banc : `crates/moteur/tests/banc_raider.rs`, à lancer avec `cargo test -p moteur --test banc_raider -- --ignored --nocapture`. Prix des flottes armées en Gen I.

| Contre une jeune ruche (niveau 5) | Santé ôtée | Réparations |
|---|---|---|
| 1 Bombardier (7 200 TX) | 6 % | 132 TX |
| 2 Bombardiers | 12 % | 68 TX |
| 4 Bombardiers | 25 % | 77 TX |
| 8 Bombardiers | 51 % | non relevé |

Une ruche du niveau 5 avec toute sa garde demande 24 Bombardiers pour tomber ; à partir du niveau 15, 24 véhicules n'y suffisent plus.

| Contre une horde en route | Résultat |
|---|---|
| 10 bêtes (niveau 5) | 1 Bombardier la détruit, 167 TX de réparations |
| 15 bêtes (niveau 10) | 2 Bombardiers, 253 TX |
| 25 bêtes (niveau 20) | 4 Bombardiers, 216 TX |
| 380 à 950 bêtes (vers un bastion) | 8 Cuirassés y restent, à chaque essai |

Les grandes hordes ne sont donc pas des proies pour un joueur seul : c'est le bastion, aidé par les Supports, qui les reçoit. Une telle horde lui ôte 5 à 15 % d'état par coup.

Simulation, 30 jours, trois connexions par jour, TX en caisse : Worker 285 864 · Support 138 257 · Trader 15 799 · Raider 9 336. Le Raider simulé attaquait chaque jour avec un seul Buggy et perdait à chaque fois : son chiffre dit surtout que le raid ne nourrit pas.

Pas essayé en vrai : la flotte envoyée en soutien d'un bastion, la réparation d'une structure, un raid contre un autre joueur (mesuré au banc seulement).

## Les gains réglés (D1822 à D1825, 23/12)

Le tableau « avant, maintenant » est dans la décision D1825. En bref, au niveau 10, par jour, réparations, munitions et carburant payés :

| | Avant | Maintenant |
|---|---|---|
| Raider, 4 Bombardiers sur les mines | 1 283 TX | 3 340 TX |
| Support, 3 Bombardiers à un bastion | −59 TX | 2 057 TX |
| Support, 3 Cuirassés à un bastion | 105 TX | 3 770 TX |
| Une interception, 3 Chasseurs contre 4 Bombardiers | 283 TX | 990 TX |

Repère : le métier seul d'un Worker de ce niveau (atelier et commandes, sans son minerai) vaut 2 650 à 4 000 TX par jour.

Banc : `simuler --metiers` (`crates/simulateur/src/metiers.rs`), une seconde ; `--regle metiers.raider.mine.kg=230` essaie un autre chiffre sans rien recompiler.

Simulation entière, dix jours, trois tirages : le métier rapporte 4 600 à 9 200 TX au Support et 0 à 19 800 TX au Raider, qui n'a pas toujours eu de quoi acheter son deuxième véhicule.

Les pompes trouvées en explorant, vues en passant, sont réglées : décision D1826.

## La nuit du 24/12 : le face-à-face (D1827 à D1847, envoyé sur le site de test le 24/12)

Demande de Preda : « fonctionne en totale autonomie, améliore pour que ce soit digne d'un triple A ». Choix provisoires, à valider par Preda.

| | Avant | Maintenant |
|---|---|---|
| Attaquer un Superviseur, une mine, un bastion | joué au départ, personne ne le voit | la flotte roule, se voit, s'intercepte, peut faire demi-tour (D1827) |
| Défendre une structure | la flotte déjà sur place, sans paie | un renfort arrivé à temps compte, et la ligue le paie (D1828) |
| Rendez-vous commun aux ligues | aucun | l'opération de la semaine, à l'EDG (D1829) |
| Raider devant une colonie | à l'aveugle | un éclaireur peut l'observer d'abord (D1830) |
| Piller une mine | l'exotique était à l'abri aussitôt | la flotte rentre chargée par la route, un Support peut le reprendre (D1831) |
| Raider sur une planète ennemie | trois colonies citées au hasard | la liste de ses cibles, avec le temps de route et le gain (D1834) |
| Garder un bastion contre l'Essaim | une ligne au Canal Radio, parfois perdue | rapport et replay en 3D, prime toujours enregistrée (D1833) |
| Éviter les Superviseurs | une route « discrète » calculée par le jeu | le Raider trace sa route, un détecteur lui montre les couloirs, le temps le couvre (D1837, D1840 à D1842) |
| Voir venir un Raider | les mêmes radars pour tous | le Support voit toute sa planète et porte plus loin (D1838, D1839) |
| Missiles du Raider | désignés par une flotte sur place, frappe immédiate | tirés de la base, en vol dans l'hyperespace puis sur la planète, un emplacement de flotte par salve (D1844) |
| Missiles du Support | aucun | courte distance, contre une salve, un pillard ou une horde qui arrive (D1845) |
| Textes du jeu | des explications partout | l'indispensable (D1846) |

Les gains du Raider ont été mesurés de nouveau, puis réglés : chiffres dans D1831. Banc : `simuler --metiers`.

Pas fait, attend Preda : le repli d'un Raider battu (Q-K352), ses choix sur l'opération (Q-K353), sur l'éclaireur (Q-K354) et sur ce que sent le détecteur (Q-K356). Idée gardée pour plus tard : un contrat de protection entre joueurs.
