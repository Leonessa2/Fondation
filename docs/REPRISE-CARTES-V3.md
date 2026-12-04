# REPRISE — Cartes v3 (à lire en ouvrant la nouvelle conversation « Cartes »)

_Écrit le 03/12/2026 à 13 h 30, à la demande de Jonathan (« on va faire ça dans une nouvelle converse, sauvegarde et prépare »)._
À lire après REPRISE.md et docs/ORGANISATION.md. Décisions : DECISIONS.md, D150 à D218 (cette conversation continue à D219, jusqu'à D259 ; la plage D300–D399
appartient à la conversation Gameplay). Mode d'emploi détaillé de l'outil : maquettes/outils/carte/v3/LISEZMOI.md.

## 0000. Mise à jour du 04/12/2026, 14 h 25 (D221) — paquet « carte » pour le jeu
- Décision avec Jonathan : **plus de Vue Planète en maquette** sur les cartes v3 (Claude Code fera la vraie au jalon J3). À la place : `cartes-jeu/`
  (un dossier par planète : carte.json, grilles PNG des 8 états, rattachement.png, lieux.json, passages.json, essais.json) + `cartes-jeu/LISEZMOI.md`.
  Outil : `maquettes/outils/carte/v3/export_jeu.py` (`PLANET=… python3 export_jeu.py` → `jeu_<planète>/`). Mot pour le Code dans LaPoste (14 h 25).
- La conversation « six autres planètes » doit produire le même paquet pour ses planètes (même script).
- Reste ouvert pour les Cartes : dangers sur la grande carte, vitesse réelle des véhicules (Gameplay), Q-C10, Q-C13, Q-C16, D216.

## 000. Mise à jour du 04/12/2026, 6 h 31 (D220) — tuiles K42 avec marée PUBLIÉES
- Les trois planches (Teide, Aliare, Celean) ont maintenant le zoom K42 net **aussi avec la marée** : 384 tuiles envoyées (128 par planète),
  adresses vérifiées une à une par empreinte (`atelier/ids_maree_k42.txt`), ajoutées dans `k42` de `atelier/assets_<planète>_v3.json`.
  Version du canevas : **1796362265-6d80** (publiée sur 1796318699-1158, publiée entre-temps par une autre conversation ; les trois planches en ligne
  étaient identiques aux nôtres). Seule la liste des images a changé dans les planches ; anciennes versions : `maquettes/atelier/project/_corbeille/avant_maree_k42_0412`.
- Tuiles sur le PC : `cartes_concepts/v3/tuiles/<planète>_k42_<saison>_1.zip` (Teide : `k42_<saison>_1.zip`).
- **À vérifier à l'écran par Jonathan** : marée activée, zoom jusqu'à K42, sur les trois planètes (PC et mobile).
- Prochaines étapes (pas commencées) : Vue Planète PC / mobile sur les cartes v3 ; dangers sur la grande carte ; règle sol-air D150 ; Q-C10, Q-C13, Q-C16, D216.

## 00. Mise à jour du 03/12/2026, 21 h — tuiles K42 AVEC marée (en cours, rien de publié)
- Jonathan a validé Aliare et Celean à 17 h 05 puis demandé les tuiles K42 avec marée (états `<saison>_1`), pour les trois planètes.
- **Aliare et Celean : faites** (128 tuiles chacune), sauvegardées sur le PC : `cartes_concepts/v3/tuiles/<planète>_k42_<saison>_1.zip`.
- **Teide : finie le 04/12 à 5 h 55** (`tuiles/k42_<saison>_1.zip`, même nommage que ses tuiles sans marée ; les zip partiels sont dans `tuiles/_corbeille`).
  Ancienne note : interrompue à 106 tuiles sur 128 le 03/12 (Jonathan a dû éteindre). À reprendre : remettre l'outil (§3), puis
  `python3 tiles5.py 0,1 ete_1 printemps_1 automne_1 hiver_1` et en même temps `… 2,3 …` (environ 1 h 30 si tout est à refaire ; tiles5.py reprend
  là où il s'est arrêté si les tuiles sont encore dans l'espace en ligne).
  Les tuiles de Teide déjà faites sont aussi sur le PC : `tuiles/teide_k42_maree_partiel_a.zip` (été, printemps) et `_b.zip` (automne, hiver) ;
  les dézipper dans `out5/k42/` de l'espace en ligne avant de relancer tiles5.py, qui ne fera que les manquantes.
- Ensuite, **après le go de Jonathan** : envoyer les 384 tuiles (128 × 3) au canevas, ajouter les états `<saison>_1` dans `k42` de
  `atelier/assets_<planète>_v3.json` (Teide : `assets_teide_v3.json`, puis `build5.py` ; Aliare / Celean : `build6.py`), republier les trois planches
  (mode patch, relire la version du canevas avant : 1796312707-ee79 au 03/12 16 h 45). Méthode d'association adresse ↔ tuile par empreinte : voir
  `atelier/ids_aliare_celean.txt` (identifiant + 8 premiers caractères du sha256).

## 0. Mise à jour du 03/12/2026, 16 h 45 (D219) — Aliare et Celean publiées
- **Publié** (go de Jonathan, 16 h 35) dans l'atelier : planches « Carte d'Aliare v3 » et « Carte de Celean v3 », sous Teide (x = 6 080 ; y = 1 080 et 2 160).
  Version du canevas : **1796312707-ee79**. 288 images envoyées ; adresses dans `maquettes/outils/carte/v3/atelier/assets_<planète>_v3.json`
  (vérifiées une à une par leur empreinte). Copie locale : `maquettes/atelier/project/` (ancien canvas.json dans `_corbeille/avant_aliare_celean_v3_0312`).
- **17 h 05 : Jonathan valide Aliare et Celean (« c'est parfait »)** : les trois planètes v3 sont figées.
- Tuiles K42 sauvegardées : `maquettes/cartes_concepts/v3/tuiles/<planète>_k42_<saison>_0.zip`. Modèle commun des planches : `atelier/CartePlaneteV3.tpl.dc.html`
  + `build6.py` (`PLANET=aliare python3 build6.py`). Pour republier une planche après retouche : build6.py puis publier le seul fichier `project/Carte<Planète>V3.dc.html`.
- Prochaines étapes (pas commencées) : tuiles K42 avec marée ; Vue Planète PC / mobile sur les cartes v3 ; dangers sur la grande carte ; règle sol-air D150 ;
  Q-C10, Q-C13, Q-C16, détour ×3,4 d'Aliare (D216).

## 1. Où on en est
- **Teide v3** : publiée dans l'atelier (planche « Carte de Teide v3 », D210) et **figée** (D212). Jonathan n'a pas encore dit s'il l'a contrôlée
  à l'écran (PC, mobile, pincement), ni le correctif du miasme (D185).
- **Aliare v3** (graine 4112, désert ferreux, mers de sable mouvant mauves) et **Celean v3** (graine 7319, monde de glace) : planètes faites,
  aperçus complets dans `maquettes/cartes_concepts/v3/` (`<planète>_v3_planche.jpg`, `_saisons.html`, carte 4800, coin infesté, mucus K421 /
  K4210, saisons de près ; pour Aliare aussi `aliare_v3_marais_de_sable.jpg`). 204 départs par planète (68 par Métropole).
- Retouches du 03/12 à 12 h 17 faites (D218) : repères des ruches à la couleur de l'Essaim (or sur Aliare, bleu sur Celean), mucus d'Aliare sable
  pâle, marais de sable refaits. **Jonathan n'a pas encore donné son avis sur ces retouches** : le lui demander en premier, corriger si besoin
  (une demi-heure de calcul pour refaire les aperçus d'une planète).
- Rien d'Aliare ni de Celean n'est publié.

## 2. Ce qu'il reste à faire (dans l'ordre)
1. Avis de Jonathan sur Aliare et Celean (voir ci-dessus).
2. **Tuiles K42** d'Aliare et de Celean : 4 saisons sans marée, 32 tuiles par saison, environ 1 h de calcul par planète sur les deux cœurs.
3. **Une planche d'atelier par planète**, sur le modèle de « Carte de Teide v3 » ; essai dans le visualiseur.
4. **Go de Jonathan, puis publication** (144 images par planète à envoyer au canevas) ; c'est lui qui contrôle à l'écran après.
Jonathan a dit de faire les points 2 à 4 dans la nouvelle conversation : le calcul et la préparation sont donc accordés ; **la publication,
elle, attend son go explicite** (règle du projet).
Plus tard, pas commencé : tuiles K42 avec marée ; Vue Planète PC / mobile sur les cartes v3 (4 800 × 3 000 u, gros chantier) ; dangers sur la
grande carte ; règle sol-air D150 ; questions ouvertes Q-C10, Q-C13, Q-C16 (teinte mauve des mers d'Aliare), détour ×3,4 d'Aliare (D216).

## 3. Remettre l'atelier de calcul en route (espace en ligne de Claude ; rien ne se calcule sur le PC)
1. Créer un dossier de travail en ligne (par exemple /home/claude/v3) et y amener depuis `maquettes/outils/carte/v3/` : tous les `.py`, `.sh`,
   `visionneuse.tpl.html`, le dossier `atelier/`, et `etat_calcul/` (6 morceaux de 20 Mo + md5_etat.txt). Outil : device_stage_files (50 fichiers
   au plus par appel), puis copier dans le dossier de travail.
2. `cat etat_teide.tar.xz.part* | tar -xJf -` (idem aliare, celean) : relief (E, A), clairières, vallons (vis.npz), grilles (net.npz),
   emplacements, décalage, passages, Métropoles. C'est l'état exact qui a servi aux aperçus : **ne pas relancer planete.sh** (sauf nouvelle graine).
3. `pip install numba --break-system-packages` (numpy, scipy, opencv, Pillow sont déjà là). 2 cœurs, 8 Go : une vue complète = 2 Go, K4210 et
   le coin infesté doivent tourner seuls (rendus_un.sh s'en occupe avec un verrou).
4. Contrôle : `python3 cmp_teide.py` doit afficher « écart max 0 » partout (Teide identique au rendu publié, render3_publie.py).
5. Un calcul lancé en arrière-plan est arrêté quand la réponse se termine : lancer avec nohup et **attendre dans le même tour** (boucles
   `sleep` de 10 min au plus par appel).

## 4. Tuiles K42
- `PLANET=aliare python3 tiles5.py 0,1 ete_0 printemps_0 automne_0 hiver_0` et, en même temps, `… tiles5.py 2,3 …` (deux processus, rangées
  différentes ; reprend où il s'était arrêté). Sortie : `out5_aliare/k42/<saison>_0/<rangée>_<colonne>.webp` (1 200 × 1 500 px, 8 × 4 par saison).
- Images de base (zooms K et K4) : déjà faites, sur le PC dans `maquettes/cartes_concepts/v3/tuiles/<planète>_v3_<saison>_<maree|sans_maree>.webp`
  (les copier dans `out_<planète>/tuiles/` de l'espace en ligne ; build5.py y prend aussi les aperçus légers 320 × 200).
- Sauvegarder les tuiles sur le PC en zip par saison, comme pour Teide (`tuiles/k42_<saison>_0.zip`).

## 5. Planches d'atelier
- Modèle : `atelier/CarteTeideV3.tpl.dc.html` + `build5.py`, **encore écrits pour Teide** : à généraliser (titre « TEIDE · CARTE VERSION 3 » et
  `<title>`, mots des saisons → `PL.SAISONS`, couleurs du repère des ruches lignes 100 et 138 → `PL.ESSAIM`, nom du fichier de sortie
  `Carte<Planète>V3.dc.html`, fichier des adresses `atelier/assets_<planète>_v3.json`). Ne pas modifier la planche de Teide publiée.
- Canevas « Fondation — Atelier Vue Planète » : https://claude.ai/artifact/9WTvV1yBPJkXZjSCKeQRRT (identifiant
  44e6451b-e333-4fcc-a826-d4c9aa7db852). Version en ligne le 02/12 à 18 h 57 : 1796234241-86b0 — **la relire avec get_artifact avant tout**,
  une autre conversation a pu publier depuis. Copie locale : `maquettes/atelier/project/` (y ranger l'ancien canvas.json dans `_corbeille`).
- Règles du canevas : n'écrire que sous `project/` ; aucune image incluse dans le html (tout passe par upload_asset, 10 fichiers par appel,
  adresses `/_blob/<id>`) ; pas d'écoute globale du clavier ; relire `project/canvas.json` juste avant l'envoi ; une seule publication à la fois,
  avec base_version. La planche de Teide est en x = 6080, y = 0, 1 440 × 1 000 : poser Aliare et Celean à côté (par exemple y = 1 080 et 2 160).
- Par planète : 8 aperçus légers + 8 images de base + 128 tuiles K42 = 144 images. `atelier/ids.json` et `manifest.json` montrent la forme
  utilisée pour Teide.
- Essai avant le go : compétence artifact-emulator (les images du canevas n'y sont pas visibles, seulement les boutons, le zoom, le glisser).

## 5 bis. Une autre conversation travaille sur le même outil
Jonathan ouvre aussi une conversation « Cartes des six autres planètes » (docs/BRIEF-CARTES-6-PLANETES.md). Elle ajoute des planètes dans planet.py
et render3.py : avant d'écrire ces deux fichiers sur le PC, relire la version du PC et y reporter ses propres changements. Décisions de cette
conversation-ci : D219 à D259 (l'autre : D260 à D299).

## 6. Rappels
- Rien n'est publié sans le go de Jonathan ; après publication, c'est lui qui vérifie à l'écran.
- Ne jamais supprimer sur le PC : `_corbeille`. Aucun jeton dans un fichier ou le chat.
- Réponses à Jonathan : en français, courtes, sans jargon ; « 👉 À FAIRE PAR TOI » quand il doit agir.
- Fin de session : REPRISE.md, FEUILLE-DE-ROUTE.md, DECISIONS.md (D219 et suivantes), ce fichier.
