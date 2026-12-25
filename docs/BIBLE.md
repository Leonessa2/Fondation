# BIBLE — Fondation (game design)

> Référence du jeu. Construite à partir de `Inspiration/presentation.txt`, `Inspiration/Explication détailler.txt`
> et des captures. Les valeurs chiffrées sont des **premières propositions** à équilibrer en jeu.
> Statut des sections : ✅ défini · 🟡 à préciser · ⬜ à inventer.
> Les noms entre «guillemets» sont **provisoires** (souvent issus d'autres jeux, à remplacer avant la sortie).

---

## 1. Pitch ✅
Un jeu de gestion et de stratégie spatiale persistant, jouable par navigateur, dans la lignée d'OGame
et surtout de **SpaceOrigin** (interface et gameplay) et de **Nyne**.
Le joueur incarne un colon d'une planète conquise au nom de l'Impératrice. Il développe sa base,
exploite les ressources, construit et équipe ses véhicules, recrute un équipage, commerce,
combat — et suit une histoire découpée en chapitres.

**Promesse centrale** : toute la progression principale se fait **en solo** ;
les autres joueurs peuvent t'aider (commerce, couverture, ligues) ou t'embêter (raids, espionnage, vols).

---

## 2. Univers et ton ✅
- Les planètes ont été colonisées il y a quelques dizaines d'années **à la gloire de l'Impératrice**
  (ambiance impériale à la Warhammer).
- Chaque planète est détenue par un **consortium rival** : les planètes se font la guerre.
- Une **biomasse hostile**, **l'Essaim**, envahit les planètes.
- Une race ancienne, **les Purificateurs**, veut éradiquer l'Essaim : pas ouvertement ennemie,
  mais ses frappes peuvent te détruire si tu laisses faire.
- Les joueurs incarnent les humains (équivalent des Terrans).
- **Place dans la galaxie** (D114) : chaque système solaire est un secteur de la carte galactique. Hélia n'est pas au centre :
  le système est au **carrefour** des territoires de l'Essaim, des Purificateurs et de l'Empire. D'où l'implantation :
  pour l'Impératrice, une frontière à tenir ; pour les consortiums, un carrefour à exploiter. La périphérie de la galaxie
  est inconnue (brume) ; l'Empire connaît bien mieux son côté que ceux de l'Essaim et des Purificateurs (D115). Vue décorative, elle n'évolue pas.
- **Factions humaines** (D404) : l'Empire est très majoritairement **prédacien** (Impératrice Preda) ; minorités : **Synthétiques** (consciences humaines
  dans des corps de synthèse), **Augmentés** (humains à prothèses), **Résistants** (contre Preda), **Contrebandiers** (pirates). Résistants et
  Contrebandiers tiennent chacun un secteur perdu entre l'Essaim et les humains ; les **Omniaques** (purs robots) un secteur perdu, CALOS-92,
  entre l'Empire et les Purificateurs (D405).

**Narration**
- **Les intelligences artificielles sont interdites dans l'Empire** (D442, Preda). L'interdit s'appelle l'**Édit du Silence** : « Une machine obéit.
  Elle ne répond pas. » (D443, provisoire, Q-PUB15). Les robots, androïdes et tourelles sont mécaniques, sans pensée ; les Synthétiques sont
  des esprits nés humains, tolérés ; les **Omniaques** sont les seules machines qui pensent, et la raison de l'Édit.
- Chaque planète a sa **voix planétaire** (ex. « Angie » sur Teide, « Astra ») qui porte toutes les annonces, toujours en RP, toujours à la gloire
  de l'Impératrice. Ce n'est pas une machine : c'est l'Intendance de la planète, des standardistes qui se relaient avec la même voix (D443).
- **NNN** (chaîne d'info) diffuse les annonces planétaires.
- Des personnages RP parlent sur les fréquences (ex. un commandant de la sécurité qui n'attend qu'un faux
  pas de ta part pour te « corriger »).
- Des **publicités** pour les compagnies fictives passent sur les fréquences.

**Ton des descriptions** : humour pince-sans-rire, bureaucratique et cynique.
> « N'hésitez pas à nous solliciter en nous disant ce dont vous avez besoin et nous vous expliquerons comment vous en passer. »

---

## 3. Le monde

### 3.1 Système solaire ✅
- **1 système solaire** au lancement.
- **2 planètes au lancement** (**Teide et Aliare** ; Celean ensuite), biomes différents, purement visuels.
- En réserve pour plus tard : Celean, Dasihaul.
- **Secteur Hélia = 3 systèmes** (D145, D400), planètes rangées de la plus chaude à la plus froide : Hélia (Aliare, Teide, Celean), Orvande (naine rouge :
  Veyra sel/crépuscule, Jademe jungle, Ossane géante gazeuse), Kessir (géante bleue : Méride soufre et acide, Naesepe océan, Thalys cristaux). Portes de saut inactives pour l'instant.
- **Quatrième système, Ysmar** (D227, naine blanche) : **Aurèle** (basalte noir et forêts d'or), **Lazuria** (forêts bleu cobalt, mers d'ambre), **Opaline** (pastels menthe, rose et lilas, lagons d'opale).
- **1 seul monde**, **50 joueurs réels maximum**, complété par des **bots** qui jouent comme des colons (voir §18).
- Toutes les planètes produisent les mêmes minerais en mêmes quantités, plus un **minerai exotique** propre (Téidite, Aliarium,
  Céléanium, Jadémium, Naesépium, Méridium, Thalysium, Veyrium, Ossanium) : 40 % de chaque roche, fait pour être vendu, bien plus cher
  sur une autre planète (D281 à D284, docs/GISEMENTS.md).
- Les planètes **orbitent** : la distance entre deux planètes varie dans le temps, donc la durée d'un
  voyage interplanétaire dépend du moment du départ.

### 3.2 Carte d'une planète ✅
- **Terrains** (D117) : terre, hauts-fonds (praticables) et mer profonde (infranchissable au sol) ; sur Aliare, sable ferme et mers de sable mouvant.
  Les bases ne se posent que sur la terre ; les véhicules terrestres suivent la terre et les hauts-fonds, les appareils aériens vont tout droit.
- Divisée en **régions**, chacune avec un bâtiment **Superviseur**.
- **3 Métropoles** à égale distance les unes des autres.
- Une **Capitale** par planète (bâtiment spécial).
- Interdit : s'installer à côté d'un Superviseur, d'une Métropole, ou collé à une base existante.
- **Pas de bord** : la carte se referme sur elle-même (gauche ↔ droite, haut ↔ bas).
- **Échelles (D831)** : 1 unité de carte = **100 m** (carte de 4 800 u = 480 km ; 4 000 × 4 000 u = 400 × 400 km). Le temps du jeu va **90/7 fois** plus vite que le temps réel : **7 jours réels = 90 jours de jeu = une saison**, un jour de jeu = 1 h 52 réelles, une année = 4 semaines réelles. Vitesses en km/h de jeu (Buggy 92 km/h) ; distances en m et km, jamais en « u » ; horloge du jeu en date de jeu (« Printemps, jour 34 · 14:20 »). Les marées gardent leur rythme réel (cycle de 12 h 25 réelles, soit 6 jours et demi de jeu : la lune est lente).
- **Baptême** (D223) : le premier joueur qui cartographie un repère sans nom (lac, col, sommet, ruine) le baptise ; le nom s'affiche pour tous.
- **Mucus vivant** (D225) : le mucus de l'Essaim avance quand ses ruches ne sont pas combattues et recule quand on les détruit (§14 bis).
- **Coordonnées progressives** : un même repère se précise avec le zoom
  `K / C` → `K4 / C2` → `K42 / C22` → `K421 / C222`.

### 3.3 Déplacements ✅
- **En surface** : déplacement libre, arrêts libres, changement de destination en route.
  Durée = distance ÷ vitesse de la flotte. Vitesse de la flotte = vitesse de son **vaisseau le plus lent**.
- **Entre planètes** : un **saut** (jump) avec temps de vol fonction de la position orbitale.
  La progression se suit sur une **carte 3D** du système.
- **Ordres** (D51 à D53) : Déplacer, Attaquer (raid, bombardement, interception selon la cible), Immobiliser,
  Rentrer à la base, Récupérer en soute (arrêté sur une ressource), Hyperespace. Cible = clic, coordonnées tapées ou repère.
- **Saut** (D55, provisoire) : moteur de saut requis, état ≥ 50 %, carburant selon la durée, hors combat ; 2 min de charge sur place ;
  pendant le saut la flotte n'est plus sur aucune carte de surface, seulement dans la vue Espace.
- **Échelle** (D56, provisoire) : carte de 320 × 200 km.
- **Marées** (D633, D695) : la mer monte et descend ; un véhicule qui roule, arrêté sur un gué quand la mer le recouvre, est
  **pris** jusqu'à la marée suivante, ou **remorqué** à la base contre des TX (chiffres 🟡 Q-K76). Ce qui vole n'est jamais pris.

---

## 4. Progression

### 4.1 Chapitres ✅ (contenu ⬜)
- **Progression libre** : on construit et on avance dans l'histoire quand on veut ; l'histoire débloque les **technologies** (nouveaux magasins, plans, permis de construire) (D47).
- Le jeu est découpé en **chapitres** = l'histoire du jeu.
- Passer au chapitre suivant demande d'avoir **créé, possédé ou accompli** certaines choses (objectifs).
- Chaque étape peut déclencher une **cinématique** ou une **fenêtre de communication** qui raconte la suite.
- Rester longtemps dans un chapitre est normal.
- **Durée d'un serveur** : une trame narrative du système solaire entier conclut le serveur au bout de **3 à 6 mois**, puis remise à zéro (D45).
- Le **dernier chapitre** = « fin actuelle du jeu », en attente de nouveau contenu. Objectif : l'atteindre en **~1 mois** de jeu régulier ; ensuite le joueur a toutes les cartes en main (plus de nouveaux bâtiments ni unités) et continue à optimiser, commercer, combattre.
- Un **Prologue** jouable sert de tutoriel.
- Toutes les **communications entrantes scénarisées** (tutoriel, Prologue, événements, chapitres) arrivent par le **visiophone de la minimap** (D93) : appel, décrocher, visage ou reportage, texte, bouton d'action.
- La page Résumé affiche la progression dans le chapitre en cours (ex. « Chapitre Ligue — 21 % »).

### 4.2 Niveau et grades 🟡
- Le joueur a un **niveau** (gagné par l'expérience).
- Grades : **Recrue** → … → **Major** (peut attaquer une colonie d'une autre planète)
  → **Capitaine** (entre dans la course aux drapeaux). Grades intermédiaires à définir.
- **Protection débutant** : à l'abri des raids pendant l'installation.
  Preda (D686, D687) : protégé **jusqu'au grade Major** ; les grades viennent avec le développement de la colonie et l'histoire.
  Provisoire : Major = prise en main finie + 1 500 points de classement (comment on gagne les grades : Q-K71).

### 4.3 Badges ✅
- Récompenses purement symboliques (hauts faits), visibles sur le profil et la page Résumé.
- Attribuables par le développeur (ex. badge « Pitre » pour quelqu'un de très drôle sur Discord,
  avec une description humoristique).
- ✅ **Validé (D460)** : 60 badges automatiques (D454) (17 déjà dans le jeu, 43 proposés), donnés par le serveur sur ce qu'il compte déjà ; neuf en trois paliers,
  dix cachés avec un indice. Liste : `maquettes/badges/badges.json`.
- ✅ **Validé (D460)** : 28 automatiques de plus (D456) (cinq en trois paliers, six cachés), donnés eux aussi sur ce que le serveur compte déjà.
- **Images des 41 badges de l'équipe d'animation (D456)** : forme de bulle ; or, un compliment ; argent, un clin d'œil ; bronze, une taquinerie.

---

## 5. La base (Avant-poste)

### 5.1 Bâtiments ✅ (chiffres 🟡 : §5.4)
| Bâtiment | Rôle | Item / ressource lié |
|---|---|---|
| Poste de Commandement (serveur) | cœur de la base, limite le reste | CPU |
| Centrale / Générateur | énergie | Watt |
| Entrepôt / Soute | stockage des ressources | — |
| Périmètre / Poste de Combat | défense | lasers (Defense Steel) |
| Atelier | crée des **plans** (matrices) | plans |
| Exploitation / Foreuse | extrait le **minerai brut** du gisement | robots ROBX / WOBX |
| Raffinerie | trie le minerai brut en **deux minerais + des déchets** | — |
| Fonderie | fond un minerai en **lingots** | — |
| Façonneuse (absorbe l'Assembleur, D308) | combine **2 à 4 objets** : lingots → pièces mécaniques → pièces complexes | outils |
| Spatioport | accueille les véhicules (atterrissage), fixe le nombre d'emplacements de flottes | — |
| Quai | charge / décharge entre Entrepôt-Hangar et la soute d'un vaisseau ou d'une flotte (répartition auto ou au détail) ; niveau = débit et nombre de postes (D28) | — |
| Lance-missiles (ligue Raider, D309) | missiles vers flottes, colonies, Capitales, orbite, bases de l'Essaim | missiles |
| Bourse (ligue Trader, D309) | ordres de bourse, cours des compagnies | — |
| Radar (ligue Support, D309) | stations radar déployées sur la carte | stations |
| Usine (ligue Worker, nom provisoire, D309) | seconde chaîne d'assemblage réservée aux Workers | outils |
| Broyeur / Recycleur | recycle | — |
| «Fusionneur» (2ᵉ « Assembleur » des notes) | fusionne des composants identiques pour obtenir des unités/pilotes de haut niveau sans les monter un à un | — |
| ~~Centre d'espionnage / d'exploration~~ → **Tour de drones** (D138) | drones : réparation de la structure, exploration, protection de fréquence, récupération d'historique | drones, Boîte à outils |

Familles dans la vue Composant (D138) : Essentiel (Commandement, Centrale, Tour de drones) · Logistique (Entrepôt, Quai) · Production (Foreuse, Raffinerie) · Ligue Worker (Fonderie, Façonneuse, Assembleur) · Craft (Atelier, Fusionneur, Recycleur) · Flottes (Spatioport) · Défense (Périmètre, Lance-missiles). La Caserne est retirée (Q-SOL).
**Depuis D308–D309 (03/12)** : Essentiel (Commandement, Centrale, Tour de drones) · Logistique (Entrepôt, Quai) · Production (Foreuse, Raffinerie) · **Industrie** (Fonderie, Façonneuse — pour tous) · Craft (Atelier, Fusionneur, Recycleur) · Flottes (Spatioport) · Défense (Périmètre) · **Ligue** (un seul : Bourse, Radar, Lance-missiles ou Usine selon la ligue du joueur).

### 5.3 Fenêtre de réglage ✅ (D64)
Clic sur un bâtiment (vue Lieu) ou vue Composant : recette, entrées / sorties **par heure** (D300), énergie, amélioration, état.
La cadence est retirée (D137, D138), **sauf la charge et le surcadençage de la Centrale** (D304, §8.7). Les recettes avancées sont débloquées par les chapitres.

### 5.2 Fonctionnement d'un bâtiment ✅
- Un bâtiment a un **niveau**, un **équipage** (capacité, membres affectés, bonus de tâches),
  des **emplacements d'items** et une **utilisation** (ex. 2/4).
- **Évolution** : demande des TX et des items (ex. « Hyperbloc ×4 ») ; elle est **immédiate** puis lance un **temps de recharge** (D301, §5.4.1).
- **Rétrogradation** : immédiate aussi, rend **80 %** du coût du dernier niveau (D301).
- Le **bandeau d'info** d'un bâtiment montre : caractéristiques (niveau actuel / suivant), équipage, travaux.


### 5.4 Fiches chiffrées des bâtiments 🟡 (v1 du 03/12/2026, D300 à D314 — premières valeurs, à équilibrer au banc d'essai puis en jeu)

#### 5.4.1 Règles communes (D301 à D305)
| Règle | Valeur |
|---|---|
| Niveaux | **0 à 100** (D1631, Preda, 22/12 ; 50 avant). Niveau 0 = bâtiment offert, déjà posé à l'arrivée, qui consomme le quart de son c0 (D317). |
| Amélioration | **immédiate** : on profite du niveau tout de suite. Elle coûte des TX et des matériaux, puis lance un **temps de recharge** sur ce bâtiment seulement. |
| Temps de recharge après l'up vers le niveau n | **R(n) = 1 min × 1,16^(n−1)** × multiplicateur du bâtiment. Repères (×1) : niv 5 → 2 min · 10 → 4 min · 15 → 8 min · 20 → 17 min · 25 → 35 min · 30 → 1 h 15 · 35 → 2 h 35 · 40 → 5 h 25 · 45 → 11 h 25 · 50 → 24 h. Monter un bâtiment de 1 à 50 ≈ 7 jours de recharges cumulées. |
| Coût de l'up vers n | **TX = B × 1,18^(n−1)** jusqu'au niveau 30, puis **+ 5 % par niveau** (D1631 ; B propre au bâtiment ; ×4 au niv 10, ×23 au niv 20, ×120 au niv 30, ×320 au niv 50, ×3 700 au niv 100) + matériaux par palier : niv 1–9 lingots et plaques · 10–19 pièces mécaniques · 20–29 pièces complexes · 30–39 Hyperblocs · 40–50 Hyperblocs + objet rare (événements). |
| Rétrogradation | immédiate aussi ; rend **80 %** du coût du dernier niveau ; lance une recharge de moitié. |
| Énergie | chaque bâtiment consomme **c0 × (1 + 0,15 × (n−1)) MW** (c0 par bâtiment, ci-dessous) + ce que consomment ses objets posés (robots, baies, tourelles…). Unité affichée : **MW** (l'en-tête garde l'icône « Watt »). |
| CPU | chaque bâtiment (sauf le Commandement) occupe **1 CPU par tranche de 5 niveaux** (niv 1–5 : 1 · 6–10 : 2 · … · 46–50 : 10). Pas assez de CPU libre → pas d'amélioration. |
| Déficit d'énergie (délestage, D303) | si la Centrale fournit moins que la demande : le **Commandement** et la **défense** (Périmètre, Lance-missiles, Radar) sont servis d'abord, tous les autres tournent **au prorata** (80 % de l'énergie → 80 % de production). Alerte dans « À faire ». |
| Stockage et surcharge (D305) | les stocks se comptent **au poids** (kg / t). Au-delà de la capacité d'un bâtiment : **−10 % d'état par tranche de 10 % en trop** (malus qui disparaît quand on revient sous la capacité ; remplace la « case en trop » de D130) ; à plus de 30 % en trop, le bâtiment refuse les dépôts. |
| État et usure | l'état d'un bâtiment = **intégrité** (usure durable, ne remonte qu'à la réparation) − malus de surcharge. Seule la Centrale s'use en marche normale (surcadençage, D304). Les règles d'état de la base de D130 (moyenne pondérée × structure, rendement = état²) restent. |

#### 5.4.2 Tableau d'ensemble
| Bâtiment | Famille | c0 (MW) | B (TX) | Recharge | Emplacements (au niveau n) | Stockage |
|---|---|---|---|---|---|---|
| Commandement | Essentiel | 10 | 400 | ×1,5 | personnel : 2 + ⌊n/3⌋ · baies de calcul : 1 + ⌊n/10⌋ | — |
| Centrale | Essentiel | 0 (+ pompes) | 300 | ×1 | lignes : 1 + ⌊n/5⌋, chacune en 3 étages pompes → chaudières → turbines, 1 + ⌊n/3⌋ pièces par étage (D316, D578) · outils : 1 + ⌊n/10⌋ (D322) | combustible : 1 t × n (1 t au niv 0) |
| Tour de drones | Essentiel | 6 | 250 | ×1 | drones : 1 + ⌊n/4⌋ · outils : 1 + ⌊n/15⌋ | — |
| Entrepôt | Logistique | 4 | 150 | ×0,8 | — (c'est l'inventaire) | 10 t × 1,12^(n−1) |
| Quai | Logistique | 6 | 250 | ×1 | robots : 1 + ⌊n/5⌋ | tampon 2 t × n |
| Spatioport | Flottes | 12 | 500 | ×1,5 | modules : 1 + ⌊n/10⌋ | hangar : 2 + ⌊n/10⌋ vaisseaux (D536) |
| Foreuse | Production | 6 | 200 | ×1 | cases de robots : 1 + ⌊n/3⌋ (6 ROBX par case) | — (dépose à l'Entrepôt) |
| Raffinerie | Production | 10 | 250 | ×1 | outils de tri : ⌊n/10⌋ (1er au niv 10) | 500 kg × n |
| Fonderie | Industrie | 14 | 300 | ×1 | outils : ⌊n/10⌋ | 400 kg × n |
| Façonneuse | Industrie | 12 | 350 | ×1 | outils : ⌊n/10⌋ (1 place tous les 10 niveaux) | 300 kg × n |
| Atelier | Craft | 6 | 300 | ×1 | plans : 1 + ⌊n/10⌋ · équipement : aux niv 10, 25 et 40 | 50 kg + 25 kg × n (petit) |
| Fusionneur | Craft | 10 | 400 | ×1,2 | — | 200 kg × n |
| Recycleur | Craft | 8 | 200 | ×0,8 | outils : ⌊n/10⌋ | 500 kg × n |
| Périmètre | Défense | 8 | 350 | ×1,2 | tourelles : 3 + ⌊n/4⌋ · dôme : 1 place dès le niv 15 | — |
| Bourse | Ligue Trader | 4 | 500 | ×1,2 | — | — |
| Radar | Ligue Support | 6 | 500 | ×1,2 | stations : 1 + ⌊n/5⌋ | — |
| Lance-missiles | Ligue Raider | 8 | 500 | ×1,2 | silos : 1 + ⌊n/5⌋ | missiles : 2 par silo |
| Usine (nom provisoire) | Ligue Worker | 12 | 500 | ×1,2 | outils : 1 + ⌊n/10⌋ | 300 kg × n |

Un joueur n'a **que le bâtiment de sa ligue** (D309) ; s'il change de ligue, l'ancien bâtiment s'éteint (niveau gardé, réactivé s'il revient).

#### 5.4.3 Fiches
**Commandement** — cœur de la base. Son **Opérateur** est l'Aide de camp du joueur (l'empreinte humaine de son Hexatag, pas une IA : D443) : elle gère **9 CPU** à elle seule (D539). Ses emplacements **personnel** reçoivent humains et androïdes, qui donnent le **CPU** :
humain 3 CPU (+ ses compétences), androïde Gen I 2 · II 4 · III 6 · IV 9 · V 12 CPU. Ses **baies de calcul** (D307) donnent le **GPU**
des robots : baie Gen I 4 · II 8 · III 12 · IV 16 · V 24 GPU, chacune consomme 5 MW. Exemple : niv 9 → 5 places de personnel, 1 baie.

**Centrale** — voir §8.7 (chaîne pompes → chaudières → turbines, charge 0–100 %, surcadençage jusqu'à 150 %, combustibles, état).
Exemple démo (niv 6) : 2 chaudières, 2 turbines, 4 pompes, 6 t de combustible.

**Tour de drones** — fabrique et loge les drones ; son niveau fixe leur **nombre** (1 + ⌊n/4⌋) et leur **autonomie** (30 min + 6 min × n).
Drone de **réparation** : +1 %/h de structure (ou d'intégrité d'un bâtiment choisi) pendant son autonomie, puis recharge 1 h ; Boîte à outils
posée : +1 %/h permanent (remplace « +1 %/h par niveau » de D130, D313). Drone d'**exploration** : révèle un rayon de 5 km + 0,5 km × n.
Drone d'**espionnage** : protège la fréquence (un espion doit avoir une détection supérieure au niveau de la Tour) ; plus tard, espionne.
Chaque drone en vol consomme 1 MW. _(Détail des missions à travailler.)_

**Entrepôt** — l'inventaire de la base, compté **au poids** (D306) : 10 t au niv 1, 20 t au niv 7, 28 t au niv 10, 86 t au niv 20,
270 t au niv 30, 2 580 t au niv 50 (chaque up ≈ +12 %, beaucoup de place d'un coup). Les machines y puisent et y déposent (D63).
Surcharge : règle commune (5.4.1) ; à plus de 30 % en trop, les dépôts sont bloqués (la Foreuse s'arrête).

**Quai** (D310) — **niveau d'un vaisseau = somme des niveaux de ses composants** ; le Quai reçoit un vaisseau si **niveau du vaisseau ≤ 10 × niveau
du Quai** (vaisseau niv 60 → Quai niv 6). Un vaisseau trop haut peut toujours **larguer** sa cargaison (déchargement seul, 50 % plus lent), mais
rien ne passe de la base au vaisseau. Débit de chargement : 1 t/min + 0,1 t/min par niveau, +0,5 t/min par robot. Les robots **réparent** les
vaisseaux à quai : 2 %/h chacun.

**Spatioport** (D311) — **flottes : 2 + ⌊n/10⌋** (2 au départ, 3 au niv 10, 4 au 20… 7 au 50). Produit les vaisseaux (file : 1 + ⌊n/15⌋
chantiers en même temps) et les **stocke** au hangar (2 + ⌊n/10⌋ vaisseaux **actifs**, D536). Une flotte ne se forme qu'avec des vaisseaux actifs ; rangé à
l'Entrepôt, un vaisseau est désactivé (D537).

**Foreuse** — reçoit des **ROBX** (6 par case ; **3 places seulement au niveau 0**, D538). ROBX Gen I : 25 kg/h de minerai brut, 1 GPU, 3 MW · Gen II : 40 kg/h, 2 GPU, 4 MW · Gen III :
65 kg/h, 3 GPU, 5 MW · Gen IV : 100 kg/h, 5 GPU, 7 MW · Gen V : 160 kg/h, 8 GPU, 9 MW. Pas assez de GPU → les derniers robots posés restent à
l'arrêt. Exemple démo : niv 5 → 2 cases, 12 ROBX Gen I = 300 kg/h, 12 GPU.

**Raffinerie** — traite **150 kg/h × (1 + 0,12 × (n−1))** de roche brute et sort sa composition (exotique, minerais habituels, scories, pertes : D282). Ancienne règle (D314, remplacée) :
Tri **large** (de base) : 45 % commun A, 25 % commun B, 30 % déchets. Tri **fin** (outil) : 40 % A, 25 % B, 10 % minerai propre, 25 % déchets.
Tri **sélectif** (outil avancé) : on choisit un minerai cible, sa part ×1,5, déchets 20 %.

**Gisements** (D276 à D285, détail docs/GISEMENTS.md) — chaque emplacement de base a **2 gisements**, liés à l'emplacement et inépuisables :
un **de volume** (métal de base, par régions géologiques) et un **rare** (dispersé : aucun des 6 voisins les plus proches n'a le même).
Une ligne du Centre d'exploitation minière puise dans le sous-sol ou dans un de ses gisements. Chaque roche donne **40 % de minerai
exotique** de la planète et ses minerais habituels en petite quantité. Mêmes quantités sur toutes les planètes.

**Fonderie** — fond **100 kg/h × (1 + 0,12 × (n−1))** de minerai : 2 kg de minerai → 1 kg de lingot + 0,1 kg de déchets. Recettes : 1 au niv 1,
+1 aux niv 10, 20, 30 (alliages) ; une recette active à la fois par outil posé + 1.

**Façonneuse** (absorbe l'Assembleur, D308) — combine **2 à 4 objets** en un (pièces mécaniques puis pièces complexes). Cadence :
**20 assemblages/h × (1 + 0,1 × (n−1))** ; recettes à 3 entrées dès le niv 10, à 4 entrées dès le niv 20 ; une place d'outil tous les 10 niveaux.

**Atelier** — fabrique les **plans** (blueprints). Vitesse de craft **+4 % par niveau** ; plans accessibles : Gen I dès le niv 1, Gen II au 10, III au 20,
IV au 30, V au 40 ; petit stockage (50 kg + 25 kg/niv) ; une place d'équipement aux niv 10, 25 et 40.

**Fusionneur** (D312) — crée d'un coup un équipement de vaisseau de haut niveau : **niveau k = 2^k − 1 objets identiques**
(niv 2 = 3, niv 3 = 7, niv 4 = 15, niv 5 = 31 ; avec 30 postes de commandement on obtient un niv 4 et il en reste 15).
Niveau maximal produit : 2 + ⌊n/10⌋. Durée : 10 min par objet consommé ÷ (1 + 0,1 × n). Déchets : 10 % du poids consommé.

**Recycleur** — débris de vaisseaux (tombés quand on fait perdre du % à un attaquant) → **60 %** de leur poids en ferraille et lingots ;
broyage de l'Essaim → **biomasse** (combustible) ; suppression d'objets ; évacuation de minerai et de déchets. Débit : 0,5 t/h × (1 + 0,2 × (n−1)).

**Périmètre** — places de **tourelles** (terrestres ou aériennes, 3 MW chacune) : 3 + ⌊n/4⌋ (4 au niv 4, 15 au niv 50).
**Dôme** (dès le niv 15) : activable 30 min max, recharge 6 h, consomme **150 MW + 5 MW × n** pendant qu'il est levé (souvent plus que toute
la base : il faut une Centrale poussée, voire surcadencée).

**Bourse** (Trader, D1850) — ordres en attente : 2 + ⌊n/3⌋ ; portefeuille 1 500 + 3 800 × n TX (moitié moins après le niveau 10) ; frais 0,7 % − 0,02 par niveau, 0,3 % au moins.

**Radar** (Support) — déploie des **stations radar** (1 + ⌊n/5⌋) sur la carte ; rayon 20 km + 2 km × n ; chaque station consomme 5 MW,
peut être **prise pour cible** et ne marche plus à 0 % d'état (à réparer par drone ou sur place).

**Lance-missiles** (Raider) — silos 1 + ⌊n/5⌋, 2 missiles par silo ; portée 40 km + 4 km × n ; cibles : flottes, colonies, Capitales ennemies,
vaisseaux en orbite, bases de l'Essaim. Recharge d'un silo : 2 h − 2 min × n.

**Usine** (Worker, nom provisoire, D309) — seconde chaîne d'assemblage réservée aux Workers : recettes de haut niveau, cadence 30 assemblages/h
× (1 + 0,1 × (n−1)), et lots en vente dans la Boutique Worker : 3 + ⌊n/3⌋.

---

## 6. Unités, véhicules et flottes

### 6.1 Véhicules = assemblage de modules ✅
Un véhicule (ex. Buggy) est composé de modules, chacun avec niveau, jauges et emplacements d'items :
- **Poste de navigation** (équipage : humains, androïdes) — jauges Équipage / Tâches
- **Générateur / Centrale** — Cellules / Énergie
- **Propulsion / Turbine** — Propulseurs / Masse
- **Soute / Entrepôt** — Stock
- **Poste de combat** (et avancé) — Armes / Puissance
- **Atelier** — Outils / Travaux
- **Quai mobile** — Accostage

Fiche véhicule : niveau, **Puissance**, **Blindage**, **Vitesse**, type, région, spécialité (ex. Vitesse +10 %),
**Usage** (énergie, tâches, stock) et **État** (capacité, dégâts, % global).

### 6.2 Types de vaisseaux ✅ (stats ⬜)
Maraudeur · Chasseur · Intercepteur (ex. Buggy) · Bombardier · Porte-vaisseaux · Furtif ·
Stockeur (ex. Cargo) · Ravitailleur · Logistique. Chaque classe a ses caractéristiques propres.

### 6.3 Flottes ✅
- Le nombre d'**emplacements de flottes** dépend du niveau du Spatioport : **2 au départ**, puis **+1 tous les 10 niveaux**.
- Les **porte-vaisseaux** ouvrent des places pour embarquer d'autres appareils selon leur taille
  (ex. un grand porte-vaisseaux accueille deux moyens, qui embarquent de petites unités).
  Les appareils embarqués voyagent en soute et **ne ralentissent pas** la flotte.
- **Flotte terrestre ou aérienne, jamais les deux** (D123) : des véhicules terrestres ne suivent une flotte aérienne qu'embarqués dans
  la soute d'un vaisseau de transport ; ils ne combattent pas en vol et redeviennent une flotte terrestre une fois débarqués sur la terre ferme.
- La fiche d'une flotte réunit trajet, composition, capacités, chargement.
- Au retour : décharger/charger, repartir, ou atterrir pour tout rendre à la colonie.
  Changer la composition = récupérer les appareils puis recomposer.
- **Une fenêtre unique de cargaison** : ressources (Entrepôt) et objets (Hangar), stock / quantité
  transférée / place disponible. Échanges possibles avec la colonie ou entre deux flottes du même
  joueur immobiles au même endroit.

### 6.4 Jamais détruites ✅
- Une flotte de joueur **ne peut pas être détruite** : elle tombe au pire à **0 % d'état**.
- À 0 %, elle est inutilisable ; le joueur la fait rapatrier (retour automatique, avec le temps de trajet).
- Une flotte à 0 % immobile peut être **réparée sur place** par une flotte équipée de vaisseaux dédiés.
- Un missile SAM fait tomber un appareil à **0 %** avant le premier échange (pas de destruction pour l'instant).

---

## 7. Équipage ✅ (chiffres ⬜)
- **Obtenu par l'histoire** (chapitres, événements scénarisés : camp de pilleurs, Tiki Bar…), pas acheté. Plus tard : **androïdes formés** par le joueur pour optimiser ses flottes (D39).
- **Humains** et certains **androïdes** placés au poste de navigation ajoutent des **compétences passives**
  au véhicule.
- Compétences humaines : **Navigation**, **Cartographie**, **Piraterie**.
- Utiliser une compétence **fatigue** : performance réduite, et à 0 % la compétence n'est plus disponible
  jusqu'au repos.
- Membres « en vacances » = désactivés (la page Résumé l'indique avec humour).
- Exemples :
  - Cartographie : Charly pilote le Buggy sur un long trajet et **détecte des points d'intérêt**
    qu'un autre équipage, même sans compétence, pourra récupérer.
  - Navigation : avec Graham aux commandes, un Buggy passe de 131 à 145 km/h.
- Dans la barre d'ordres, chaque compétence est un **interrupteur** avec sa jauge de fatigue ; repos à la base (D54).

---

## 8. Économie

### 8.1 Monnaie ✅
- **Monnaie unique : le TX**, la même pour tout le monde et toutes les planètes
  (pas de devises par planète, contrairement à Nyne).

### 8.2 Boucle de base ✅
1. Les robots miniers (**ROBX**) extraient le minerai → il s'accumule dans l'**Entrepôt**,
   même hors connexion, tant qu'il reste de la place.
2. Vente à **Sellr** : un cargo vient chercher la marchandise ; on n'est payé **que pour ce qui est
   réellement emporté** (en cas de vol entre-temps, tant pis).
   Plusieurs objets vendus ensemble forment **un lot** : un seul cargo, une seule course (D571).
3. Les TX servent à acheter, construire, améliorer. À la Métropole, chaque enseigne a **son panier** : un panier commandé
   part en un seul cargo (D574). Un panier ne réserve ni TX ni stock, se commande seul (un Quai libre) et reste
   d’une session à l’autre (D579).

### 8.3 Industrie (Workers surtout) ✅
Chaîne inspirée de Satisfactory (corrigée le 28/11 par Preda) :
**Exploitation** (minerai brut) → **Raffinerie** (2 minerais + déchets) → **Fonderie** (lingots)
→ **Façonneuse** (pièces mécaniques, puis pièces complexes : elle absorbe l'Assembleur, D308). Débits **par heure** (D300), chiffres en §5.4.
**Pas de tapis (D63)** : chaque machine puise ses entrées dans l'**Entrepôt** et y dépose sa production. Chacune a une **recette**
choisie par le joueur, un débit **par minute** et une **cadence** réglable (modules de cadence, D64) ; si une entrée manque, la machine
ralentit puis s'arrête (goulot d'étranglement) → on produit plus en amont ou on ajoute une machine.
Exemple provisoire (noms à valider) : Minerai brut 60 → Ferrite 30 + Cuprite 20 + Scories 10 ;
Ferrite → Lingot de fer ; Cuprite → Lingot de cuivre ; Lingot de fer → Plaque, Tige ; Tige → Vis ; Lingot de cuivre → Fil ;
Plaque + Vis → Plaque renforcée ; Tige + Vis → Rotor ; Plaque + Fil → Circuit ; Rotor + Plaque renforcée → Mécanisme.
Les Scories (déchets) s'entassent ; piste : le Broyeur / Recycleur les valorise.
L'**Atelier** produit les **plans** (matrices) :
un plan indique type, niveau, outils requis, produit fabriqué et ingrédients nécessaires
(ex. Plan WOBX-3 = ROBX-3 + Mécanisme + Automate).

### 8.4 Commerce entre joueurs ✅
- **Comptoir** : achat / vente à **prix fixe** entre joueurs (annonces, 1 TX minimum ;
  l'article quitte la soute dès la mise en vente).
- **Offres d'échange** : « je demande X, je donne Y » (l'article doit être dans l'un de mes stocks).
- **Boutique Worker** : le Worker met en vente des lots (stock en vente distinct du stock disponible).
- **Boutique Trader** : le Trader achète chez les Workers ou les compagnies, revend dans sa boutique ;
  un **cargo affecté** livre automatiquement, client par client, en plusieurs rotations si besoin.
  Panier = marchandises + frais de port (selon valeur et distance) + taxes + total, avec délai estimé.
  Première expédition sous 24 h sinon commande expirée et remboursée ; livraison interrompue =
  partie non reçue remboursée.
- **Centre de recyclage** (occasion) : rachète vieux vaisseaux et robots usés, paiement immédiat,
  collecte gratuite ; le stock d'occasion dépend de ce que les joueurs ont vendu.

### 8.5 Livraisons et délais ✅
Toute commande ou vente impliquant la Métropole a un **délai de transport** simulé
(chargement, trajet, déchargement), visible dans le suivi et sur la carte. Il dépend de la Métropole choisie (D539).

### 8.6 Sécurité des échanges ✅ (règle technique)
Chaque achat est **tout ou rien** : débit, crédit, stock et livraison sont validés ensemble.
Deux joueurs qui achètent la dernière unité au même instant : un seul l'obtient.


### 8.7 Énergie : la Centrale 🟡 (v2 du 03/12/2026 : D304, D316 à D320 — à régler au banc d'essai)
La Centrale n'est pas un simple niveau : le joueur y **pose et règle des équipements**. Ancienne version (v1, pompes en vrac) :
docs/_corbeille/avant_centrale_v2_0312/BIBLE.md.

**Les lignes (D316, D578).** La Centrale a **1 + ⌊n/5⌋ lignes** (1 au niv 0 à 4, 2 au niv 5… 11 au niv 50). Une ligne = **3 étages** :
**pompes → chaudières → turbines**. Un étage peut recevoir plusieurs pièces (1 + ⌊n/3⌋ emplacements par étage, PROVISOIRE) ; il additionne
leurs débits. Chaque équipement a une génération. La ligne produit au rythme de son **étage le plus faible** ; les turbines se partagent la vapeur.

| Génération | Pompe (eau) | Conso pompe | Chaudière (vapeur) | Turbine (vapeur max) | MW par t/h | Ligne pleine | Centrale requise |
|---|---|---|---|---|---|---|---|
| d'origine (0) | 20 m³/h | 1 MW | 20 t/h, combustible ÷ 10, **tourne aussi sans** (D535) | 20 t/h | 2,0 | 40 MW | niv 0 |
| Gen I | 40 m³/h | 2 MW | 40 t/h | 40 t/h | 2,0 | 80 MW | niv 1 |
| Gen II | 64 m³/h | 3 MW | 64 t/h | 64 t/h | 2,2 | 141 MW | niv 8 |
| Gen III | 100 m³/h | 4 MW | 100 t/h | 100 t/h | 2,4 | 240 MW | niv 18 |
| Gen IV | 160 m³/h | 6 MW | 160 t/h | 160 t/h | 2,6 | 416 MW | niv 28 |
| Gen V | 256 m³/h | 8 MW | 256 t/h | 256 t/h | 2,8 | 717 MW | niv 38 |

- **Niveau 0 (D317)** : la base arrive avec tous ses bâtiments communs au niveau 0 (28 MW de consommation en tout) et une Centrale niv 0
  dont la ligne d'origine donne 40 MW même sans combustible (39 MW nets) ; elle en brûle un peu quand il y en a (D535). La base tourne
  tout de suite ; le combustible devient indispensable avec la Gen I.
- **Eau** : 1 m³ → 1 t de vapeur ; pas de stockage, la pompe puise dans la nappe. Nappe (provisoire) : Teide 100 %, Celean 85 %, Aliare 70 %.
- **Vapeur d'une ligne** = la plus petite de : charge × chaudières · eau pompée · turbines (chaque étage additionne ses pièces, D578).
  Chaque chaudière brûle le premier combustible de l'ordre qu'elle accepte ; sans lui, une chaudière Gen I ou plus s'arrête seule,
  celle d'origine tourne toujours (D587). Les turbines se partagent la vapeur selon leur capacité, chacune à son rendement ; chaque
  pompe consomme ses MW au prorata de l'eau.
- **Combustible par heure** d'une chaudière = sa capacité × combustible par tonne × charge effective^1,3 (formule de Preda) : le combustible
  par MW vaut charge^0,3 (−10 % à 70 %, −14 % à 60 %).
- **Lignes (D537, D578)** : performance = capacité de l'étage le plus faible ÷ celle du plus fort ; délai d'installation de 60 s (PROVISOIRE)
  entre deux changements sur une même ligne ; ordre des combustibles par ligne, ou réglages généraux.
- **Puissance (D323, remplace D319)** : **MANUEL** de base (100 % au départ), curseur 0–150 %. Tout nouveau réglage s'applique avec
  **VALIDER**, puis il est **verrouillé 5 min**. **AUTO** (charge qui suit la consommation, ≤ 100 %, sans verrou) demande l'outil
  **Régulateur automatique**. Au-delà de 100 % : **surcadençage**, l'intégrité baisse de 10 × (charge effective − 1)^1,5 %/h (110 % → 0,3 %/h ·
  125 % → 1,25 %/h · 150 % → 3,5 %/h) ; refusé sous 50 % d'état.
- **Outils (D322)** : 1 + ⌊n/10⌋ emplacements. Régulateur automatique (AUTO), Économiseur (−10 % de combustible), Refroidisseur (usure ÷ 2).
  Un seul de chaque compte ; fabriqués à l'Atelier.
- **Stock de combustible (D318, D321)** : capacité **1 t × niveau** (1 t au niv 0), plusieurs combustibles à la fois ; **plein de charbon au départ**. **Priorités** : chaque
  chaudière brûle le premier combustible de la liste qu'elle accepte et qui est en stock, puis passe au suivant. Surcharge : règle commune
  (−10 % d'état par tranche de 10 % en trop ; plus de dépôt au-delà de 30 %).
- **État** : les MW sont multipliés par l'état de la Centrale. Réparation : drones, Boîte à outils, Linoi Repair.
- **MW nets** = MW des turbines − consommation des pompes ; comparés à la consommation de la base ; déficit → délestage (D303).

| Combustible | Par tonne de vapeur | D'où il vient | Prix Métropole (provisoire) | Particularité |
|---|---|---|---|---|
| Biomasse | 10 kg | broyage de l'Essaim au Recycleur | — (gratuite) | lourde : remplit vite le stock |
| Charbon | 4 kg | extraction (Foreuse + outil) ou Métropole | 0,1 TX/kg | le combustible de base |
| Gaz | 3 kg | extraction (Foreuse + outil) | — | pas en vente |
| Carburant | 2,5 kg | Métropole (pétrole raffiné) | 0,3 TX/kg | léger mais cher |
| Nucléaire | 0,002 kg (une barre de 5 kg ≈ 2 500 t de vapeur) | missions, événements | — | chaudière Gen IV ou V seulement |

**Présentation en jeu (D320)** : page de la Centrale dans la vue Composant — en-tête (niveau, état, MW, AMÉLIORER), bandeau Énergie de la base,
Salle des machines (une rangée par ligne + outils ; depuis D587, chaque ligne comme la maquette v4 : trois étages côte à côte, l'eau,
la vapeur et l'électricité entre eux, la production au bout), Combustible (cases), Puissance (état). Les **réglages généraux** de la Salle des machines ouvrent la puissance dans le visiophone, ceux du Combustible l'ordre de priorité (D538) ; un clic sur un emplacement ouvre
l'écran de bord (équipement posé, remplacer, retirer). Planche « La Centrale en jeu » du canevas des bancs d'essai.

Exemple (Centrale niv 6, 2 lignes) : ligne 1 = pompe Gen II, chaudière Gen II, turbine Gen II → 64 t/h, 141 MW ; ligne 2 = pompe Gen I,
chaudière Gen II, turbine Gen I → la pompe et la turbine freinent (40 t/h), 80 MW. Total ≈ 216 MW nets à pleine charge, ≈ 395 kg de charbon
par heure. La base démo Riverdale consomme ≈ 231 MW (bâtiments 173 + 12 ROBX 36 + 4 tourelles 12 + 2 baies 10) : léger déficit, la base tourne
à ≈ 93 % tant qu'on n'améliore pas la ligne 2.

---

## 9. Métropole et compagnies

### 9.1 Rôle ✅
La Métropole est une **vitrine** (catalogue d'enseignes par quartiers) ; chaque compagnie a **sa page** avec ses services (D73). C'est un **catalogue de compagnies** qui rendent accessibles les **unités de tier 1** de tous
les types. Toutes les compagnies existent sur chaque planète (sous des noms différents), mais
**chaque Métropole n'a pas tout le catalogue**. Certaines compagnies sont **réservées à une ligue**.

### 9.2 Liste ✅
| Compagnie | Service |
|---|---|
| NNN | News |
| Avis de Recherche | liste les vaisseaux de la planète qui rapportent une cargaison étrangère, s'ils ont été détectés par un Superviseur |
| Linoi Repair | réparation de colonie |
| Ligue (Chambre de Commerce) | adhésion Raider / Trader / Worker / Support |
| LePlein (ex-Total, D548) | vente de carburant + abonnement (plein automatique) |
| Preum's (Port-Sélène et Hautbourg) | annonces de missions de tout niveau, au premier qui les accomplit (D541, nom PROVISOIRE) |
| Coop Minière | robots miniers (ROBX) |
| Sellr (Port-Sélène, la Métropole la plus proche) | rachat du minerai, des lingots et des pièces des joueurs · 0,50 TX/kg de minerai brut · trajet 1 min 30 (D539, PROVISOIRE) |
| OreBay (Hautbourg) | rachat du minerai · 0,52 TX/kg · trajet 5 min (D539, PROVISOIRE) |
| CashCaillou (Val-Nadir, la Métropole la plus éloignée) | rachat du minerai · 0,55 TX/kg · trajet 8 min (D539, PROVISOIRE) |
| Agency | livre les premiers bâtiments du joueur |
| Comptoir | équipements à prix fixe entre joueurs |
| Centre de recyclage | rachat d'occasion |
| Tiki Bar | divertissement, cadeaux à un autre joueur (badge rose « fleurs », chaton, alcool, poupée maudite) |
| Defense Steel | lasers pour le Périmètre |
| Latter Electronics | pièces électroniques de craft |
| Open Security | contrats de défense temporaire |
| CoyoTech | drones d'exploration et d'espionnage |
| ~~Airtight Construction~~ | **mise de côté** (on ne paie pas pour construire) |
| AG | pas une compagnie : accès au club de soutien (Patreon) avec droit de vote sur les futures fonctionnalités — « Ne vous inquiétez pas, l'argent ne sera pour aucune association. » |

**Commandes des Métropoles (D289)** — chaque lundi, chaque Métropole publie 3 commandes de minerais habituels (dont un rare), valables
7 jours, payées × 2 (volume) ou × 3 (rare) le prix de Sellr, remplies à plusieurs par tous les joueurs. Détail : docs/GISEMENTS.md §11.

### 9.3 Bourse des compagnies 🟡
**Codé (D1850 à D1856, 24/12)** : dix compagnies cotées sur les trois planètes, chacune dans sa monnaie ; écarts de 3 à 4 % entre planètes, nouvelles, dividendes, ordres en attente ; les sabotages et les raids touchent les compagnies. Une petite compagnie par Métropole, qui finit rachetée ou en faillite, et le S&NP (part égale des dix grandes) qui s'achète. Idées d'avant, non codées :

Les compagnies sont **cotées**. Le cours n'est **visible que par la ligue Trader** (D73). Le cours varie légèrement selon l'utilisation de leurs services et selon
des **règles cachées** (codées le 24/12 : D1853 pour sept compagnies, D1854 pour les attaques contre l'État), à l'origine par exemple :
- Open Security +x % si son volume d'achat d'actions dépasse celui de Latter Electronics, sinon −x %.
- Airtight Construction +x % si le cours d'Agency monte, sinon −x %.
- +x % / −x % selon que le total d'actions détenues par les Traders dépasse un seuil.
Valeurs de x et seuils à définir ; limites de variation quotidienne à prévoir.

---

## 10. Ligues ✅ (avantages ⬜)
| Ligue | Couleur | Esprit | Offert à l'adhésion (exemples) |
|---|---|---|---|
| Raider | Rouge | « le mec sympa mais un peu bourrin » : attaque | un pilote + un chasseur, poste de combat avancé |
| Trader | Bleu | le businessman : achète, transporte, revend | un cargo / trailer |
| Worker | Jaune | l'industriel : fabrique et vend | à définir |
| Support | Vert | « chef d'orchestre » : radar, couverture, réparation, ravitaillement | un pilote + un vaisseau, radar |
| Logistic | Violet (D948) | « Logistique amène » : relie les ligues, ravitaille (D944) | à définir ; locomotive et wagons fabriqués par les Workers |

Chaque ligue a des objets **offerts** et des objets **utilisables uniquement par elle**. « Trader finance, Worker crée, Logistique amène, Support protège, Raider attaque » (Preda, 11/12). **Logistic (D944, D945)** : seule à voir la page des Superviseurs ; son **train** file de gare en gare (les Superviseurs) plus vite que tout véhicule et porte les envois de la **bourse de fret** (au Quai) ; un envoi que personne ne prend dans le délai est fini par les Superviseurs ; jamais jusqu'à la base : le destinataire le fait chercher à sa gare.

---

## 11. Conflit

### 11.1 Espionnage ✅
- Drones (CoyoTech) pour estimer les défenses avant d'attaquer.
- Le **Canal Radio** de chaque joueur est protégé par le niveau et les objets du Centre d'espionnage ;
  à terme, il sera possible de **récupérer l'historique** d'un autre joueur.

### 11.2 Combat ✅ (formules 🟡)
- **Échanges simultanés**, tour après tour, jusqu'à neutralisation complète d'un camp.
- Comptent : armement, blindage, résistance, caractéristiques des appareils.
- Avantages : **Intercepteur > Chasseur > Bombardier > Défense sol-air**, et la défense sol-air est
  efficace contre Chasseurs et Intercepteurs.
- Un appareil neutralisé cesse de tirer mais reste dans la composition (à réparer).
- Défense d'une colonie = batteries sol-air + flotte de couverture + couverture Support.
- **Météo** : un orage réduit l'efficacité des tirs (on peut attendre qu'il passe).
- Rapport détaillé : évolution, dégâts infligés/reçus par modèle, résultat
  (exemple de lecture : Puissance, Salves ×0,5, Infligé, Blindage, Dégâts, Reste, % conservé).
- Butin limité par la place en soute et par l'état de la flotte. Délai avant le raid suivant (voir aussi §11.2 ter).
- Une puissance supérieure ne garantit pas la victoire : la composition compte.

### 11.2 bis Attaques au sol ✅ (unités 🟡)
- Le **plan de la base** (grille carrée, murs, tours, pièges) compte **uniquement contre les attaques au sol** : unités au sol, véhicules
  terrestres et vagues de l'Essaim. Les **flottes aériennes** l'ignorent et se battent par échanges simultanés (§11.2).
- Unités au sol = **nouvelle catégorie** (fantassins, blindés, drones terrestres), produites par la **Caserne** (nom provisoire).
- L'attaquant **pose ses unités** au bord de la base ; elles avancent seules. Le serveur calcule le combat ; le défenseur voit le **replay**.
- **Bâtiments corrompus (D694)** : une vague de l'Essaim qui atteint la base prend un bâtiment ; il tombe à 0 %, ne fonctionne
  plus, et se reprend depuis sa page contre des TX, ou sans frais mais lentement par l'équipe de maintenance (D696 ; chiffres
  🟡 Q-K75). Jamais détruit.
- Un bâtiment touché passe **hors service** puis se répare : jamais détruit. Les unités au sol mises hors de combat reviennent **blessées**
  et se soignent à l'infirmerie de la Caserne (D37).

### 11.2 ter Raids coordonnés (« trains ») et sécurisation ✅ (chiffres 🟡)
- La base a un **état en %** = état des bâtiments (moyenne pondérée, D36) × **structure** (dégâts subis) ; le **rendement**
  (production, défenses, chantiers) = état² ; sous 50 % : chantiers bloqués (D130). Surcadence et surcharge usent un bâtiment
  (surcadence en pause, D137 ; Entrepôt : −10 % par case en trop, compte ×6, dépôts bloqués). Réparation : Tour de drones ou Linoi Repair (Métropole).
- Les bâtiments ont des **emplacements d'objets** (androïdes, modules, outils, robots, plans, drones, tourelles du Périmètre, armes) ; l'inventaire est dans l'Entrepôt (D129).
- La première salve d'une attaque déclenche l'envoi des **forces de sécurité** de la planète (annonce RP) : arrivée en **1 minute**.
- Pendant cette minute, d'autres colons enchaînent leurs salves ; chacun subit la riposte d'une base déjà affaiblie ;
  on peut repasser tant que sa flotte n'est pas à 0 %.
- Pillage de **minerai brut ou raffiné** (jamais de TX) selon l'état de la flotte qui pille et sa soute, plafonné pour tout le raid
  (25 % du minerai stocké par la base).
- **Pillage gradué** (D686) : la base doit finir à 25 % d'état ou moins (75 % de dégâts). À ce seuil, le pillard remplit 5 à 10 %
  de ce qu'il peut porter ; base à 0 %, 80 à 100 %. Entre les deux, en ligne droite, avec un tirage dans la fourchette.
- Base tombée à **0 %** à l'arrivée des forces → **sécurisée**, plus attaquable par les joueurs pendant ~8 h. Sinon, simple délai par assaillant.
- Un seul rapport de combat pour tout le raid, salve par salve (D35) ; il s'ouvre sur le replay, joué sur le décor de la planète (D686).
- Dans le jeu (D685, chiffres provisoires Q-K71) : une flotte armée en escale sur une autre planète raide une colonie de
  cette planète depuis sa vue Surface ; chaque raid qui touche pose une prime sur la tête du pillard (D673).

### 11.2 quater Interception ✅ (D40, D43)
- Les déplacements de flotte émettent sur les fréquences : radars de la planète et ligue Support peuvent les repérer.
- Intercepter = attaquer une flotte **en vol** pour baisser son état avant qu'elle n'arrive (raid, livraison, drapeau volé…).
- Un vaisseau mis à 0 % par une interception **perd le contenu de sa soute**, puis est rapatrié comme d'habitude.
- Alerte et visibilité de l'intercepteur seulement avec un composant de détection à bord ou si un Superviseur de sa planète le repère.
- Impossible d'échapper à un poursuivant plus rapide, sauf en rentrant à sa base avant le point d'interception.
- Ordre « Attaquer » sur la route d'une flotte = interception, refusée si on n'arrive pas avant elle ; sur un point vide : rien (embuscade retirée, D1772).
- Pour s'organiser, les joueurs partagent une fréquence (pas de canal de groupe séparé) ; n'importe qui peut l'écouter s'il la trouve,
  le Centre d'espionnage brouille la sienne (D42).
- **Sonar et PNN (D826)** : pas d'alerte donnée à l'avance. Le **sonar** des Superviseurs ne montre une flotte ennemie sur la
  carte que tant qu'elle est **dans le rayon d'un Superviseur en service** (pas à 0 %, pas pendant un Blackout) ; une flotte que
  l'on poursuit déjà reste suivie. **PNN** (Preda Network News) annonce le raid à toute la planète **une fois qu'il a eu lieu**.
- **Dans le jeu (D688, première version)** : les pillards en route vers une colonie sont sur la carte de la planète, pour tous ses
  colons, dans le rayon du sonar (D826) ; « Intercepter avec F… » envoie une flotte armée au premier point de sa route qu'elle atteint avant lui ; la rencontre
  est un combat au sol ; qui touche le pillard touche toute la prime sur sa tête. **Embuscade (D691), retirée le 25/12 (D1772)** : « Embuscade avec F… »
  sur un point libre ; la flotte engage le premier pillard dont la route passe à portée. **Radar de bord (D692)** : un équipement
  de véhicule (CoyoTech, cadeau Support) ; le pillard qui le porte est prévenu au Canal Radio de chaque poursuite (qui, et quand).
  **Demi-tour (D693)** : le pillard peut rentrer à son escale ; il sème les poursuivants qui arrivent au point de rencontre
  après son retour, les autres le rattrapent. Pas encore : portée du radar, interception des livraisons et des drapeaux.

### 11.3 Support ✅
- Peut laisser une flotte **en couverture** chez un autre colon de sa planète.
- Peut la réparer sur place entre deux assauts, envoyer une relève, ravitailler en orbite,
  et racheter du minerai exotique sur une autre planète.
- La planète peut le **payer** pour le temps de couverture et lui verser une **prime** s'il combat
  (si la caisse commune le permet).
- **Dans le jeu (D689, première version)** : « Couvrir avec F… » sur la fiche de la base d'un voisin ; en poste, la flotte
  défend sa base pendant les raids (rapport des deux côtés, Canal Radio). Pas encore : prime Support (loi du Parlement),
  réparation sur place, relève, ravitaillement.

### 11.4 Contrebande ✅
Rapporter une cargaison d'une autre planète peut être **détecté par les Superviseurs** et figurer à
l'**Avis de Recherche**. La Capitale peut améliorer les radars pour augmenter la détection.
**Minerai exotique (D284)** : venir vendre son exotique sur une autre planète déclenche une **alerte pour tous ses habitants** ; l'étranger
se pose sur l'une des 3 zones des étrangers, à 30 min de vol au moins de la Métropole (D288), et qui le met à 0 % récupère sa soute. Les raids, eux, pillent l'exotique pour le
revendre chez soi, où il est bien payé (cours selon le stock de la Métropole, D287).

---

## 12. Politique planétaire

### 12.1 Capitale 🟡
La Capitale de Teide s'appelle **Fort-Couronne** (D874).
Bâtiment spécial permettant d'entreprendre des **infrastructures pour la planète** et d'augmenter la
capacité de ses services (ex. radars). Composition et fonctions à inventer.
Premiers chantiers retenus : **lignes planétaires** (§12.2 bis, D222) et **équipements des Superviseurs** (D224), d'abord le **radar**
(voit les flottes et les ruches de la région), puis relais, défense, entrepôt de gare… (liste et chiffres : Q-CAR2).
**Dans le jeu (D651)** : onglet **Chantiers planétaires**, financés ensemble par les colons (TX et pièces), civisme et rang ; premier chantier les
**radars des Superviseurs** (détection des cargaisons étrangères de 40 % à 70 % en 5 niveaux, Q-K63). Pas encore : lignes, autres équipements.
**Bâtiments en vue Composant (D697)** : chaque service ouvert (Chambre de Commerce, Parlement, Chantiers planétaires, Régie des réseaux) a
la page d'un bâtiment de la base, avec une barre pour passer de l'un à l'autre. **Régie des réseaux (D697)** : abonnements à la semaine à
l'électricité (MW livrés à la base), à l'eau (m³/h à l'étage des pompes) et au gaz de ville (les chaudières brûlent sans stock) ; la Centrale
montre le réseau branché. Confort payé chaque semaine contre production à soi, moins chère (chiffres : Q-K77).
**Décrets et registre (D698)** : décrets permanents de l'Impératrice (plafond de pillage, abri jusqu'au grade Major), lois du Parlement en
vigueur, et registre de toutes les lois mises aux voix (En vigueur, Remplacée, Maintenue, Égalité, Sans quorum). Décrets d'Angie : Q-K78.
**Classements (D801)** : sept classements (Colons, Raiders, Traders, Workers, Supports, Civisme, Drapeaux), par planète ou pour le système ;
Workers = pièces et équipements fabriqués, Supports = heures de couverture chez un voisin (D802), comptés depuis le 07/12/2026 ; la colonne « 7 J » donne les places gagnées ou perdues en sept jours (D803).

### 12.2 Superviseurs ✅
**De grandes tours** surmontées d'un **globe** (Preda, 07/12, D822) : il tire des **rayons** pour se défendre, ou projette un **tunnel
hologramme** qui fait transiter les ressources d'une Métropole ou de la Capitale vers les bases, le front ou les joueurs : c'est le
« train » des lignes planétaires (§12.2 bis, D824). Le dessin de la tour et du fort est en création par Preda (pas encore validé).
Comme les **forts**, les **Métropoles** et la **Capitale**, ce sont des **structures d'État** très solides : on n'en vient à bout qu'en
enchaînant **plusieurs flottes de joueurs bien développées** ; on les met hors service, on les **sabote** en les attaquant (D817, D822). **Dans le jeu (D829)** : Superviseurs, Métropoles et Capitale se sabotent (les forts ne sont pas encore sur la carte) ; à 0 %, une Métropole ne rachète plus en escale ni ne donne d'eau, la Capitale ferme ses chantiers.
Collectent automatiquement une petite part des **taxes** sur les transactions. Appartiennent au
gouvernement de la planète ; ne peuvent être contrôlés/conquis que par une **Alliance** ou un **Gouvernement**.
**Carte politique** (D226) : chaque région prend la couleur de l'Alliance qui contrôle son Superviseur ; filtre « Influence » dans la Vue Planète.

### 12.2 bis Lignes planétaires (train / ravitaillement) 🟡 — idée de Preda du 04/12/2026 (D222)
Un **chantier planétaire** de la Capitale (D23) : bâtir des **lignes de ravitaillement** (train) qui relient une **Métropole** aux
**Superviseurs**, puis les Superviseurs entre eux. Un joueur dépose sa marchandise à un Superviseur relié : elle est **convoyée jusqu'à la
Métropole** contre une **taxe**, au lieu d'y aller lui-même avec ses véhicules.
Règles voulues par Preda :
- La **première ligne part toujours d'une Métropole** vers un Superviseur.
- Une ligne qui relie un Superviseur (à une Métropole ou à un autre Superviseur) doit toujours aller **au plus proche possible** : pas de
  longue ligne qui saute des Superviseurs.
- La **Capitale peut être reliée** au réseau.
- Les lignes sont **indestructibles** (ni l'Essaim, ni une autre planète ne peut les couper).
- Un Superviseur peut passer **sous le contrôle d'une Alliance** (§12.2) : elle touche **une partie des taxes** de ce qui y transite.
- Un Superviseur peut être **endommagé** (état jusqu'à 0 %) : les envois qui passent par lui **ralentissent**, jusqu'à devenir moins
  rentables que le transport par ses propres véhicules.
- Le réseau est **d'un seul tenant** (on peut vendre au Sellr de n'importe quelle Métropole), **sans branche morte**, et **aucune ligne dans le mucus**.
- **Deux lignes ne se croisent jamais** (ni chevauchement, ni passage sur un lieu sans arrêt ; seule une fourche au départ d'un même lieu est permise).
- Mêmes limites sur toutes les planètes (Q-LIG12) : ligne ≤ 2 000 u, trajet Métropole–Métropole ≤ 1,20 × la route, détour d'un Superviseur ≤ 1,6 ×.
- Le **train** va **2 fois plus vite** qu'un véhicule terrestre de base. Ce « train » est un **tunnel hologramme** projeté par les
  globes des Superviseurs (D824).
Détail (chiffres, ordre de construction, ce qui abîme un Superviseur, réparation) : choix provisoires Q-LIG1 à Q-LIG12.

### 12.3 Parlement ✅
- Les citoyens proposent et votent des **lois** aux effets réels sur l'économie. Premiers sujets :
  les Traders étrangers peuvent-ils acheter auprès des compagnies de la planète ? Taxe sur ces achats, et combien ?
- **Taxe sur l'exotique étranger (D290)** : 0 à 30 %, votée ; sur toute vente d'exotique étranger dans les Métropoles de la planète,
  pillards de la planète compris ; recette au Trésor public (docs/GISEMENTS.md §12).
- Pistes : primes Raider et Support.
- Calendrier : une session de lois par cycle ; période de propositions et débat,
  puis quelques jours de vote ; vote modifiable jusqu'à la clôture ; **quorum** sinon règle actuelle conservée.
- **Pas d'Ambassade pour l'instant** (D824, retirée du jeu par D825) : **toute la politique passe par les votes** du Parlement.
  Plus d'élection d'un binôme ambassadeur + suppléant, plus d'aides publiques réglées par eux (implantation, transport),
  plus de sourdine du tchat ; les bannissements restent à l'admin.
- **Trésor public** alimenté par les taxes réellement encaissées ; il paie ce que les lois votées lui confient (prime Support) ;
  caisse vide = prime perdue ;
  budget (recettes, versements, historique des taux) **public**.
- Plus tard : diplomatie interplanétaire (assistance militaire, cessez-le-feu, déclaration de guerre).
- **Dans le jeu** : session hebdomadaire et cinq lois votées (D649, D804, D807, Q-K61) ; historique du Trésor sur 7 jours.
  L'Ambassade et ses aides (D650) sont retirées (D825). Pas encore : propositions libres, prime Raider. **Prime Support** votée (D804) : 40 TX par heure de couverture chez un colon de la planète,
  doublée après un combat, payée par le Trésor à la prochaine action.

---

## 13. Effort de Guerre (interplanétaire) ✅
Course aux **drapeaux** hebdomadaire entre les planètes du système.
- Ouverture le **mardi** : chaque Capitaine reçoit **un drapeau** (le sien).
- Un raid réussi contre une colonie du système permet de lui prendre un drapeau de sa planète
  (ou de reprendre le sien). Maximum **3 drapeaux** détenus, un par planète d'origine.
- Le drapeau volé voyage **dans la soute** jusqu'à la base du voleur ; une flotte alliée de la victime
  qui l'intercepte et la met à 0 % le récupère.
- Bonus Raider : prime si un allié prend un drapeau sur la même cible peu après ; part du butin s'il est resté.
- Clôture le **lundi** : les planètes avec le plus de drapeaux gagnent → bonus d'extraction et meilleur prix
  du minerai exotique pendant quelques jours ; **Flag Points** pour les drapeaux gardés jusqu'au bout
  (s'ils venaient d'autres colonies).
- **Dans le jeu (D699)** : page Effort de Guerre à la Capitale ; drapeau aux colons Major, pris par un raid réussi, compté une fois
  rentré à la base, rendu si la flotte qui le porte tombe à 0 % ; gagnante et Flag Points à la clôture ; bonus de la gagnante
  jusqu'au jeudi soir : extraction +10 %, exotique racheté +8 %, annoncés par un décret d'Angie (D800). Pas encore : interception
  au retour, prime Raider (Q-K79).

---

## 14. Événements 🟡
| Événement | Effet |
|---|---|
| Tempête solaire | des feux partout ; des **brasiers** naissent près des Superviseurs, avancent vers eux et les abîment ; les joueurs chargent **gratuitement** de l'eau dans leur soute aux Métropoles et vont la jeter sur les feux pour les éteindre (D827) ; fin sur une pluie |
| Tempête de sable localisée | déblaye la terre et révèle des trésors à cartographier et récupérer |
| Pluie acide | endommage les vaisseaux qui traversent la zone |
| Révolution | la population proteste contre l'Impératrice et bloque l'accès aux Métropoles |
| Blackout | les structures énergétiques de la Capitale sont touchées : info et radars indisponibles |
| Vouivre (ex-« Ver de Nydus », D874) | des vers géants libèrent des hordes de biomasse vers les infrastructures et les bases |
| Gargouille (ex-Mortier Mucus, retiré du jeu en D814 ; nom D874) | un ver crache du mucus sur le dôme des bases : fonctionnement réduit |
| Infestation | les infrastructures envahies se retournent contre la planète |
| Flotte des Purificateurs | veut purifier la planète depuis l'orbite : il faut détruire ses vaisseaux à temps |
| Spots « Urbex » (vu dans l'historique de Nyne) | lieux à découvrir/récupérer, rendus publics après un temps |
| Vers (D124, chaque planète a les siens ; vers des sables inspirés de Dune, D820) | ils avancent sous le sable, repérés seulement par leurs **vibrations** de tout près (K42) ; ils surgissent sous une **flotte terrestre** qui roule, la poursuivent dans une grande zone et la mettent à **0 %** s'ils l'attrapent ; les aériennes ne craignent rien. Un ver qui surgit, pour la flotte de n'importe quel colon, prévient les bases proches (vibrations au Canal Radio, D828) ; le projet de la Capitale « Superviseurs contre les vers » les garde sous terre dans le rayon des Superviseurs un temps, à chaque financement (D828) |
| Hordes de Grouillants (D125) | meutes sauvages de l'Essaim qui se déplacent : zone infranchissable au sol, à contourner |

---

## 15. Interface (résumé — détail dans INTERFACE.md) ✅
- **Canal Radio** (panneau gauche rétractable sur PC) = **tchat planétaire** des joueurs + **notifications** de la base + **infos de la planète** (voix planétaire, compagnies, NNN), avec la zone de saisie dans le panneau ; fréquences préenregistrées (sa Base ex.
  « Riverdale FM 44.7 », la Capitale) ou saisie libre ; filtres ; toutes les notifications et
  l'historique des actions importantes.
- **Colonne des possessions** : Résumé, la Base, puis les flottes constituées (emplacements selon le Spatioport).
- **3 vues** : **Espace** (système solaire, planètes, vaisseaux en hyperespace) · **Planète** (carte tactile : sa base, Superviseurs, Métropoles, Capitale, autres joueurs) · **Composant** (menu des bâtiments de la base ou des modules du vaisseau sélectionné).
- Cliquer un bâtiment déroule ses infos actuelles, ce que débloque le niveau suivant et le bouton d'amélioration avec les composants nécessaires.
- Coin bas-droite : Discord et un **smartphone** qui s'ouvre sur des applis (bloc-note…). Avatar en haut à droite = menu du compte.
- **Résumé** : ancienneté (jours), niveau, ID, ligue, progression du chapitre, badges, Métropole,
  équipage et compétences, unités, médailles.

**Codes couleur des items** : Rouge = Armes · Rose = Plans · Orange = Robots de minage ·
Vert = Androïdes · Bleu = Bâtiments · Gris = Composants.

---

## 16. Plateformes et modèle économique 🟡
- Navigateur PC et mobile d'abord ; puis **application smartphone** et **version bureau Steam**
  (le même jeu emballé).
- Revenus : club de soutien AG (Patreon). Tout ce qui s'achète en jeu se paie en **TX** ; pas de « payer pour construire ».

### 14 bis. Mucus vivant 🟡 (D225, démo : maquettes/cartes_concepts/v3/mucus_vivant_demo.html)
- Chaque **ruche** a une **force**. Non combattue, elle grandit chaque jour : sa nappe de mucus s'étend et rejoint les voisines.
- Le mucus ne pousse ni sur la mer profonde ni sur les sommets.
- Les joueurs **attaquent** une ruche pour lui retirer de la force ; à zéro elle meurt, son mucus **recule**, elle repousse plus tard, faible.
- Sous le mucus : **pas de nouvelle base**, le **Superviseur s'abîme**, le **train ralentit** sur le tronçon (D222).
- Quand le mucus recule, les **emplacements endormis se réveillent** (nouvelles places pour des bases).
- Chiffres (croissance, force maximale, dégâts, délai de repousse) : provisoires, Q-CAR3.

---

## 17. À inventer (liste de travail) ⬜
- Contenu des chapitres et du Prologue.
- Composition et fonctions de la Capitale.
- Grades intermédiaires, courbe d'expérience.
- Statistiques des véhicules, modules, armes ; coûts et durées des bâtiments : **v1 faite** (§5.4, §8.7), à équilibrer.
- Arbres de fabrication complets (plans, ingrédients).
- Avantages détaillés des ligues ; compagnies réservées à chacune.
- Règles cachées de la bourse (valeurs).
- Noms définitifs : jeu, factions ennemies, compagnies par planète, voix de chaque planète.

---

## 17 bis. Visa et inactifs ✅ (D44)
- **Visa de 7 jours** renouvelé à chaque connexion. Expiré : base à **0 %**, plus de réparation automatique, plus de sécurisation.
- Beaucoup d'inactifs → **événement planétaire** : bombardement de leurs bases pour récupérer matériaux à recycler et objets.
- Les bots deviennent inactifs à leur tour et sont remplacés par de nouveaux : cycle permanent.
- **Base abandonnée → nid de l'Essaim** (D163) : visa écoulé, base à 0 % non réparée → attribuée à l'Essaim ; le **miasme** s'étend autour (D164) et les attaques
  de l'Essaim sur les bases voisines augmentent. Détruire le nid fait reculer le miasme. Les **ruches** d'origine ne tombent qu'en fin de scénario (D165).

## 18. Bots 🟡
Pour un monde vivant avec 50 joueurs réels maximum, des **bots** jouent comme des colons : ils s'installent, minent,
vendent, achètent aux boutiques, attaquent parfois, se défendent, et écrivent quelques messages sur le Canal Radio.
Ils suivent les mêmes règles que les joueurs (aucune triche côté serveur) et sont **indiscernables** des joueurs (D41). Leur nombre s'ajuste au nombre de joueurs réels.
