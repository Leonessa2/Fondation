# PLAN — L'Excavation et le mécha dans le jeu (23/12/2026, revu avec D1646 et D1647)

> Demande de Preda (23/12) : « Oui, prépare », après la maquette jouable (`maquettes/atelier-idees/excavation`, D1640 à D1644).
> Revu le même jour sur ses règles : contenu fixe par étage, reste donné à la fin, aucune triche (D1646).
> **État (D1651)** : étapes 1 à 4 codées dans `code-excavation` et envoyées sur le site de test à la demande de Preda (« met en ligne, pas de version privée »). Étape 6 codée (D1652), avec la fabrication par le Worker, et plus aucun modèle Synty. Reste l'étape 5.
> Écrit en lisant le jeu tel qu'il est sur le site de test (`main`, 88d11792), avant d'écrire le code.

## 1. Ce que le joueur aura

- **Un étage contient un nombre fixe de cubes**, le même pour tout le monde : de la roche brute, quelques minerais, quelques caisses.
- **Sans mécha** : il paie la recherche, lance le chantier, attend. À la fin, l'étage s'ouvre et **tout son contenu lui est donné**, comme
  s'il avait tout creusé.
- **Avec le mécha** : pendant le chantier, il descend et remonte une partie de ce contenu tout de suite. À la fin, il reçoit le reste.
- **Le total est le même dans les deux cas.** Le mécha donne de l'avance, jamais plus.
- **Creuser n'ouvre pas l'étage** : durée et prix du chantier ne bougent pas.

Changement par rapport au jeu actuel : aujourd'hui, un étage qui s'ouvre ne donne rien. Tout le monde y gagne donc le contenu de l'étage,
qu'il descende ou non.

## 2. Le contenu des étages

Repère : la roche d'un étage vaut environ douze heures de son plafond. Les deux premiers sont dans la maquette ; les autres sont à mesurer.

| Étage | Cubes | Roche par cube | Roche brute | Minerai | Vaut environ | Chantier (jeu) |
|---|---|---|---|---|---|---|
| −100 m | 860 | 6 kg | 4 788 kg | 1 076 kg | 3 750 TX | 24 h |
| −200 m | 1 840 | 6 kg | 10 296 kg | 2 112 kg | 8 400 TX | 48 h |
| −350 m | environ 2 900 | 6 kg | environ 17 t | à mesurer | | du jeu |
| −500 m | environ 2 900 | 8 kg | environ 24 t | à mesurer | | du jeu |
| −700 m | environ 3 900 | 8,5 kg | environ 33 t | à mesurer | | du jeu |
| −1000 m | environ 5 900 | 8 kg | environ 48 t | à mesurer | | du jeu |

Sous −200 m, la mine ne montre pas toute la hauteur : le monte-charge couvre le reste. Tout creuser à −1000 m prendra plusieurs
descentes, ce qui va avec un chantier de plusieurs jours.

## 3. Contre la triche

La mine se joue dans le navigateur : le serveur ne voit pas les gestes. Il tient donc les comptes lui-même.

- **C'est lui qui fabrique l'étage** et qui sait ce que contient chaque cube. Le navigateur envoie seulement des numéros de cubes.
- **Chaque cube n'est payé qu'une fois**, puis rayé. À la fin, seuls les cubes pas encore rayés sont donnés.
- **Tout l'envoi est refusé** s'il contient un cube déjà payé, un cube vide ou inventé, plus que la benne n'en porte, ou plus que la
  foreuse n'en creuse dans le temps passé.
- **Après la fin du chantier, plus rien n'est accepté.** La fin ne paie qu'une fois.

Ce qui reste possible : un programme qui creuse à la place du joueur. Il ne gagne pas un kilo de plus, seulement l'avance qu'un joueur
aurait eue en jouant.

Déjà écrit et essayé dans la maquette (`sources/registre.js`, `outils/triche.mjs`) : quatorze tentatives refusées, et le même total
au kilo près dans neuf façons de jouer, à −100 et −200 m.

## 4. Mes choix (provisoires, à moi de les mesurer)

- **Descendre demande un chantier lancé** : sinon on creuserait sans jamais payer l'équipe.
- **Arme de base : la foreuse**, à bout de bras. **La tourelle à munitions se débloque** : elle est dans la caisse de l'étage −100 m,
  trouvée par le mécha ou donnée à la fin du chantier. Donc jamais perdue pour qui ne descend pas.
- **Panne** : la roche à bord n'est pas comptée. Elle reste due, donc donnée à la fin.
- **Benne pleine** : la roche creusée en plus reste due elle aussi.
- **Un mécha offert** avec la première recherche de profondeur : châssis Polyvalent, équipement de départ. Les autres châssis ensuite.
- **Un seul chantier à la fois**, comme aujourd'hui. **Pas de mécha pendant la prise en main** : les recherches y sont fermées.
- **Galeries** : à la mine, comme dans la maquette. À la base, une galerie laissée ouverte devient un imprévu à la reconnexion (un par
  jour au plus, système déjà dans le jeu), donc jamais en l'absence du joueur.
- **Téléphone** : mêmes commandes au doigt que dans la maquette.

**Après le sixième étage** : Preda cherche une idée pour que le mécha serve encore. Rien n'est prévu ici, et rien ne la bloque.

## 5. Ce qui diffère encore entre la maquette et le jeu

ROBX, poids de la roche, équipes, étages qui travaillent ensemble et recherches jusqu'à −1000 m sont maintenant ceux du jeu. Restent :

| Sujet | Maquette | À faire dans le jeu |
|---|---|---|
| −350 à −1000 m | affichés, pas jouables | fabriquer et mesurer leurs mines |
| Équipements du mécha | achetés dans sa page | aucun bouton de boutique dans les pages (demande du 23/12) : vendus à la Métropole |
| Étage envahi | −12 % de travail par bête | un bâtiment ralentit par son état et ses dégâts, rien d'autre (Preda, 22/12) : une bête entrée abîme l'Excavation |
| Minerais | teidite, cuivre, fer, titane | teidite, cuprite, ferrite, titane |

## 6. Comment ça entre dans le jeu

**Règles (moteur Rust, `crates/moteur`)**
- `recherches.rs` : la fin d'une recherche de profondeur donne le reste de l'étage. Durée, prix et équipe : inchangés.
- Nouveau fichier `excavation.rs` (fabrication de l'étage, comptes par cube, mécha, galeries) et `donnees/excavation.toml` pour les chiffres.
- Les champs nouveaux ont une valeur par défaut : **les bases existantes s'ouvrent sans rien perdre**, `VERSION_ETAT` ne bouge pas.
- Les comptes d'un étage tiennent en moins de 1 Ko et s'effacent quand il est ouvert.
- **Étages déjà ouverts sur les bases existantes** : rien n'est donné après coup. À confirmer au moment de coder.
- **Place à l'Entrepôt** : le reste arrive d'un coup, jusqu'à 48 tonnes. À voir à l'étape 1 : ce qui ne rentre pas doit attendre, pas se perdre.
- `simulateur` : le joueur automatique apprend à descendre, dans le même lot (D921).

**Pages (`client`)** : l'Excavation garde ses onglets ; **Mécha** et **Défense** s'ajoutent. Le tableau des cubes et le bouton « Prendre
les commandes » vont là où la recherche s'affiche déjà. Vérification en 1366 × 768, 1024 × 768 et au téléphone.

**Vue 3D** : dans un cadre en plein écran, comme la Façonneuse et le replay de combat.
- La maquette tient en un seul fichier avec son code dedans : la sécurité du jeu l'interdit. Le code sera rangé en fichiers séparés
  dans `client/public/excavation/`, et ce dossier ajouté à ceux qui ont le droit au cadre (`securite.rs`).
- Environ 0,5 Mo de code et 1,7 Mo de modèles, chargés seulement quand un chantier est ouvert.
- La colonie est celle du replay, à la ligue du joueur (D1710), au lieu d'une copie.

## 7. Les modèles Synty (retirés, D1652)

**Plus rien ne vient de Synty** : le mécha, le sas et le matériel de l'étage sont à nous. Ce qui suit reste pour mémoire.

Lu le 23/12 sur [la licence](https://syntystore.com/pages/one-time-purchase-licence) et [les questions fréquentes](https://syntystore.com/community/faq) :
- **Permis** : utiliser les modèles dans un jeu, même payant, et les modifier pour lui.
- **Interdit** : donner les fichiers sources hors de l'équipe, ou les laisser à d'autres pour s'en resservir. Donc **jamais dans le dépôt
  du jeu, qui est public**.
- **Pas écrit** : le cas d'un jeu ouvert dans un navigateur, où le modèle est envoyé au joueur. **À demander à Synty avant la mise en
  production.** Le nombre de postes couverts dépend de l'achat (cinq pour un achat direct, un seul pour un lot Humble Bundle).

**Où les ranger** : sur le serveur de Preda, dans un sous-dossier du dossier des cartes, déjà branché au jeu. Rien à créer dans Coolify. Le
jeu les sert par une petite route `/modeles/`, dans le format allégé de la maquette, pas dans celui de Synty.
**Si le fichier manque** (autre machine, licence refusée) : la descente est fermée, avec une phrase ; le chantier donne tout l'étage (D1651).

## 8. Les étapes

Travail dans un dossier à part (`code-excavation`, branche `excavation`, partie du site de test). Chaque étape met le Wiki à jour et
passe tous les essais avant la suivante.

| Étape | Contenu | Fini quand |
|---|---|---|
| 1 | Mines de −350 à −1000 m, place à l'Entrepôt | contenu et temps de jeu mesurés à chaque étage |
| 2 | Règles, comptes par cube, joueur automatique | essais du moteur passés, mêmes tentatives de triche refusées par le serveur |
| 3 | Pages : tableau des cubes, onglet Mécha | vérifiées aux trois tailles d'écran |
| 4 | Vue 3D dans le jeu, route des modèles | un chantier −100 m joué du début à la fin dans une copie locale |
| 5 | Galeries, onglet Défense, dégâts de l'Excavation | mesuré : ne jamais descendre ne fait rien perdre |
| 6 | Châssis et équipements à la Métropole | prix mesurés au simulateur |
| 7 | Envoi sur le site de test | **accord de Preda**, pour les modèles sur son serveur et pour l'envoi |

La production vient après, avec un accord à part. La réponse de Synty n'est plus nécessaire (D1652).

## 9. Les risques

- **Petites machines** : la vue 3D n'a été mesurée que sur une grosse carte graphique. À mesurer à l'étape 4 ; la qualité baisse seule,
  et il n'y a pas de version sans carte graphique (D1648) : le chantier donne alors tout l'étage sans descente.
- **Personne n'a encore joué à ces règles** : les temps viennent d'un joueur automatique. L'avis de Preda peut changer l'étape 1.
- **Autres conversations** : `code-premium` et `code-3d` avancent sur les mêmes pages. Reprendre `main` au début de chaque étape.
