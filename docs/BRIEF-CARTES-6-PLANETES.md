# BRIEF — Cartes v3 des six autres planètes du secteur Hélia (demande de Jonathan du 03/12/2026, 13 h 22)

À lire après REPRISE.md, docs/ORGANISATION.md et **docs/REPRISE-CARTES-V3.md** (état de l'outil, remise en route du calcul, pièges).
Mode d'emploi de l'outil : maquettes/outils/carte/v3/LISEZMOI.md. Modèles à suivre : Aliare et Celean (D213 à D218).

## Les six planètes (D145 ; aucun biome ne doit reprendre ceux de Teide, Aliare ou Celean)
- Système **Orvande** (naine rouge) : **Veyra** (verrouillée face à son étoile : désert de sel d'un côté, nuit de glace de l'autre, vie sur la bande
  du crépuscule), **Jademe** (jungle et marais), **Ossane** (géante gazeuse violette à tempête rouge).
- Système **Kessir** (étoile double bleue) : **Méride** (brume de soufre, lacs d'acide), **Naesepe** (océan, archipels de corail, cyclones),
  **Thalys** (cristaux irisés).
Concepts déjà dessinés : maquettes/cartes_concepts/concept_jademe.webp (et concept_dasihaul.webp, planète en réserve, hors demande).

## Ce qu'il faut pour chaque planète (comme Aliare et Celean)
1. Une ligne dans planet.py : graine (choisie avec crible.py : 68 départs possibles par Métropole, Capitale à égale distance), titre, mots des
   quatre saisons (`SAISONS`), couleurs du repère des ruches (`ESSAIM`).
2. `PLANET=<nom> python3 world3.py`, `sh planete.sh`, `erode3.py hauteur erosion` (une demi-heure).
3. Un habillage dans render3.py (`SKINS`) et une palette de mucus (`MUCUS`) à la couleur de la planète (D161). **Mêmes règles partout** : mer
   profonde et marais infranchissables, haut-fond lent, banquise l'hiver, crues d'automne, sécheresse d'été ; seuls le décor et les mots changent.
   Ce qui ne se traverse pas doit se lire d'un coup d'œil, et de la même couleur partout sur la planète (leçon d'Aliare, D218).
4. Aperçus : `sh refaire.sh`, puis `build4.py pres carte planche vue` → planche, visionneuse, carte 4800, coin infesté, mucus, saisons de près,
   dans maquettes/cartes_concepts/v3/. Les montrer à Jonathan planète par planète. Tuiles et planches d'atelier : plus tard, après son go.
Compter 1 h 30 à 2 h par planète (calcul compris) : le travail tiendra sur plusieurs sessions. Ordre proposé : Jademe, Naesepe, Méride, Thalys,
Veyra, Ossane.

## Trois cas à trancher avant de dessiner (choix provisoire à noter dans QUESTIONS.md, puis avancer)
- **Ossane est une géante gazeuse** : pas de sol. Proposer à Jonathan une solution (par exemple : la carte est celle d'une grande lune d'Ossane,
  ou des « continents » flottants dans les nuages) ; c'est la seule question qui mérite de lui être posée d'emblée.
- **Naesepe est un monde d'archipels** : la règle « toutes les bases se rejoignent par le sol » doit tenir. Piste : des récifs de corail en
  hauts-fonds praticables relient les îles (le rapport terre / mer de world3.py reste le même, c'est le décor qui fait l'archipel).
- **Veyra a un côté brûlant et un côté gelé** : la carte fait le tour de la planète (elle se referme sur elle-même). Piste : un dégradé d'est en
  ouest (sel, crépuscule habitable, glace, crépuscule), purement visuel.

## Ne pas gêner l'autre conversation « Cartes » (tuiles et planches d'atelier d'Aliare et de Celean)
- Les deux conversations partagent maquettes/outils/carte/v3/. **Ajouter seulement** (nouvelles lignes dans planet.py, nouveaux habillages dans
  render3.py) ; ne rien changer au rendu de Teide, d'Aliare ni de Celean (contrôle Teide : `python3 cmp_teide.py` → écart 0).
- Avant d'écrire planet.py ou render3.py sur le PC : relire la version du PC (l'autre conversation a pu la modifier), y reporter ses ajouts,
  ranger l'ancienne dans `_corbeille`.
- **Décisions : plage D260 à D299** pour cette conversation (l'autre conversation Cartes continue à D219… D259 ; D300–D399 = Gameplay).
- Ne pas toucher au canevas de l'atelier ; rien n'est publié sans le go de Jonathan.
- Fin de session : tenir à jour docs/REPRISE-CARTES-6-PLANETES.md (à créer : où on en est, planète par planète), REPRISE.md (une ligne),
  FEUILLE-DE-ROUTE.md, DECISIONS.md.

## Ajout du 04/12/2026, 14 h 25 (conversation Cartes, D221) — à faire pour chaque planète finie
Le jeu (Claude Code, jalon J3) ne lit pas les planches d'atelier : il lit un **paquet de données** par planète dans `cartes-jeu/<planète>/`
(grilles de passage des 8 états en PNG, lieux, passages, règle de déplacement, trajets de référence). Quand une planète est validée par Jonathan,
lancer `PLANET=<planète> python3 export_jeu.py` (dans `maquettes/outils/carte/v3/`) et recopier `jeu_<planète>/` dans `cartes-jeu/<planète>/`.
Modèle et notice : `cartes-jeu/LISEZMOI.md` (Teide, Aliare, Celean déjà faites). Le script lit `<planète>3_net.npz` et `<planète>3_sites.json`.
