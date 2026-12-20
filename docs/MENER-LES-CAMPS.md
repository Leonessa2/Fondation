# Mener les camps : le mode d'emploi (D1177, D1179, D1184)

Ce document sert à qui mène les deux camps d'une planète une fois le jeu lancé. C'est Claude, côté serveur seulement (voir `ETUDE-SDK-RUST-ESSAIM.md`) :

- l'**Esprit de l'Essaim** zerg ;
- le **Gouvernement** terran.

Les camps ne se parlent pas : on lit le rapport de l'un, on décide pour lui, puis on passe à l'autre. Chacun ne voit que ce que le jeu lui montre.

## 1. La routine

1. Prendre la clé : la variable d'environnement `RAPPORTS_CLE`, jamais écrite dans un fichier du dépôt. En production, elle est dans Coolify.
   - Site de test (`https://fondation-test.digitalcollectible.net`) : la clé est dans Coolify (application `fondation-test`, posée le 18/12 avec l'accord de Preda) ; sa copie est hors du dépôt, dans `%USERPROFILE%\.fondation\rapports_cle_test.txt`. En PowerShell : `$env:RAPPORTS_CLE = Get-Content "$env:USERPROFILE\.fondation\rapports_cle_test.txt"`, puis `node outils/rapports.mjs https://fondation-test.digitalcollectible.net`.
   - Production : pas encore d'application dans Coolify ; il faudra une autre clé.
2. **Lire la vue d'ensemble** (une ligne par planète ouverte, pour chaque camp) :
   - `GET /api/rapports?camp=gouvernement&format=texte`
   - `GET /api/rapports?camp=esprit&format=texte`
   - ou tout d'un coup : `node outils/rapports.mjs [adresse]`, qui écrit chaque rapport dans `target/rapports/<date>/`, avec `resume.txt` en tête.
3. **Lire le rapport détaillé** des planètes qui bougent :
   - `GET /api/rapports/{planete}?camp=…&format=texte` ;
   - les bastions, les structures, la Capitale, l'Essaim vu, les colons par zone, le bilan des 24 h, les ordres et les lois en vigueur.
4. **Décider, puis poser les ordres** : `node outils/ordres.mjs <planete> <camp> '<json>' [duree_s]`.
   - Le serveur borne les ordres et dit ce qu'il a corrigé.
   - Toujours écrire un **motif** : il est gardé et relu, jamais montré aux colons.
5. Relire le rapport à la séance suivante : le bilan des 24 h montre l'effet des ordres.

## 2. Les leviers et leurs bornes

Un ordre dure 1 jour sans durée donnée, 3 jours au plus. Sans ordre, les règles du moteur jouent seules. Depuis D1194, le serveur fait avancer chaque planète habitée toutes les 10 minutes : les ordres jouent même quand aucun colon n'est connecté.

### Esprit de l'Essaim (`OrdresEsprit`)

| Levier | Effet | Bornes |
|---|---|---|
| `front_principal` | le bastion à presser : les couvées qu'il attire pondent plus vite (`cadence_front` de `front.toml`, ×1,5) | un rang de bastion en service et debout, sinon ignoré |
| `superviseurs` | facteur sur la chance qu'une horde vise un Superviseur plutôt qu'une base | ×0 à ×2 |
| `aerien` | facteur sur la part des hordes qui partent par les airs (couvées volantes seulement) | ×0 à ×2 |
| `couvees` | E4 (D1302) : des gestes sur les couvées, les mêmes qu'un compte admin : `{ "couvee": 3, "geste": { "geste": "viser", "cible": "bastion:2" } }`. Gestes : `retenir` / `relacher` (la horde prête attend ou part), `viser` (`cible` : `bastion:<rang>`, `superviseur:<rang>`, `infra:<id>`, `base:<nom de la base>`), `viser_auto`, `voie` (`aerienne` : `true`, `false`, absent = automatique), `prendre_en_charge`, `rendre_automatique`. Faits une fois, quand l'ordre est posé ; la couvée est alors gérée par « esprit » jusqu'à 48 h sans geste. Une base introuvable ou en prise en main : l'automatique choisit. Une couvée inconnue, détruite, ou une cible inconnue devient une correction. | 20 gestes par ordre |

### Gouvernement terran (`OrdresGouvernement`)

| Levier | Effet | Bornes |
|---|---|---|
| `priorites` | les bastions que la Capitale sert d'abord quand elle manque, **après** le secteur voté par le Parlement | 5 rangs au plus |
| `bulletin` | un message au Canal Radio de la planète (source « Gouvernement ») | 400 caractères, un par heure au plus |
| `seuil_reparateurs_pct` | D1406 : sous ce seuil (%), la Capitale envoie ses Réparateurs à une structure (absent : 80 %) | de 50 à 95 |
| `reserve_capitale_h` | D1406 : la réserve que vise la chaîne de la Capitale, en heures de flux (absent : 48 h) | de 12 à 96 |
| `bastions` | G8 (D1198) : des gestes sur les bastions, les mêmes qu'un compte admin : `{ "bastion": 1, "geste": { "geste": "retirer_tourelles", "nombre": 2 } }`. Gestes : `poser_tourelles` / `retirer_tourelles` (Dépôt ↔ Enceinte), `affecter_robots` / `retirer_robots` (Dépôt ↔ Chantier), `affecter_escouades` / `retirer_escouades` (Dépôt ↔ Caserne), `prendre_en_charge`, `rendre_automatique`. Faits une fois, quand l'ordre est posé ; le bastion est alors géré par « gouvernement » (D1406 : ce qui arrive s'installe quand même ; le Dépôt garde ce qu'on y range) jusqu'à 48 h sans geste, puis repasse en automatique. Un geste impossible devient une correction. | 20 gestes par ordre |
| `structures` | G9 (D1301) : des gestes sur les structures à Chantier (Superviseurs, Métropoles, Capitale, infrastructures), les mêmes qu'un compte admin : `{ "structure": "superviseur:2", "geste": { "geste": "retirer_robots", "nombre": 1 } }`. Structures : `superviseur:<rang>`, `metropole:<ville>`, `capitale`, `infra:<id>`. Gestes : `affecter_robots` / `retirer_robots` (Dépôt ↔ Chantier), et pour une Métropole ou la Capitale (D1303) `poser_tourelles` / `retirer_tourelles` (Dépôt ↔ Enceinte), `affecter_escouades` / `retirer_escouades` (Dépôt ↔ Caserne), et pour une Métropole (D1304, D1305) `transferer` (`{ "geste": "transferer", "objet": "plaque", "quantite": 10, "vers_ville": true }` : du stock de la Capitale à son Dépôt ou sa Cuve, par train jusqu'à la gare la plus proche puis convoi routier, dans la place de son Dépôt et de sa Cuve ; `false` : le chemin inverse ; l'objet `escouade` remplace ses escouades mortes) ; `prendre_en_charge`, `rendre_automatique`. Faits une fois, quand l'ordre est posé ; géré par « gouvernement » (D1406 : les robots envoyés s'installent quand même) jusqu'à 48 h sans geste. Une structure inconnue ou un geste impossible devient une correction. | 20 gestes par ordre |

**Les lois du Parlement** sont votées par les colons. Le rapport du Gouvernement les donne sur la ligne « Lois du Parlement » :

- l'atelier que la Capitale sert d'abord ;
- le front prioritaire ;
- la part du Trésor en primes ;
- la mobilisation ;
- les taxes, les Traders.

Le Gouvernement les applique et ne les change jamais : **les colons gardent le dernier mot**.

## 3. Les règles de conduite

- **La seule mauvaise fin est la colonisation totale d'une planète** (D847). L'Esprit presse, il n'écrase pas. Une planète où tout tombe n'est plus un jeu.
- **L'Esprit vise les forts, il épargne les débutants.** Les zones aux niveaux moyens bas et aux colons récents ne sont pas une cible prioritaire. Les colons actifs et équipés sont le vrai front, et l'activité les y amène déjà (D1178).
- **Un seul front principal à la fois.** Le changer chaque jour donne une pression illisible. Le garder deux ou trois jours, puis passer à un autre bastion.
- **Le Gouvernement sert d'abord ce qui va tomber à sec.** Il met en `priorites` les bastions « à sec sous 12 h » de la vue d'ensemble. Ensuite, ceux que les hordes en route visent.
- **Un bulletin dit un fait et un appel**, sans chiffres inventés :
  - par exemple « Le bastion de … manque de munitions : la Capitale paie une prime aux livraisons. » ;
  - la langue suit la charte prédacienne (« Gloire à l'Impératrice », Preda) ;
  - aucun nom d'interface n'est renommé.
- **Rien d'hors des bornes, rien d'hors du jeu.** Ni triche, ni information d'un camp donnée à l'autre, ni message à un colon en particulier.
- **Noter ce qui surprend** : un déséquilibre, une règle qui joue mal. Ce n'est pas aux ordres de corriger les règles. On le dit à Preda dans une question `Q-K` du Code.

## 4. Lire une planète en une minute

- **Ligne du Gouvernement** :
  - « bastions x en service, y tombés, z à sec sous 12 h » : z > 0, c'est l'urgence du jour ;
  - « structures p prises, m menacées » : une structure prise attend une désinfection, que les colons paient en primes (D1181) ;
  - « Trésor » : sous les primes du jour, les livraisons ne seront plus payées ;
  - « 24 h : hordes, victorieuses, kg livrés au front » : la tendance.
- **Ligne de l'Esprit** :
  - « couvées (niveau au plus) » : sa force ;
  - « bastions tombés, au bord » : ses gains ;
  - « couvées détruites » : ses pertes.
  - Une planète où l'Esprit perd plus de couvées qu'il n'en garde demande de la patience, pas une ruée.
  - Depuis D1320–D1322, chaque couvée du rapport a une ligne « stock » : unités prêtes sur la taille de sa prochaine horde, larves, biomasse, pertes, reines (et, pour le grand nid, ses reines prêtes). Une couvée qui perd ses hordes se vide : la relancer coûte du temps ; le grand nid est le seul à faire des reines, le perdre éteint l'Essaim.
