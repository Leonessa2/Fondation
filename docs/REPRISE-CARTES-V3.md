# REPRISE — Cartes v3 (à lire en ouvrant la nouvelle conversation « Cartes »)

_Écrit le 03/12/2026 à 13 h 30, à la demande de Jonathan (« on va faire ça dans une nouvelle converse, sauvegarde et prépare »)._
À lire après REPRISE.md et docs/ORGANISATION.md. Décisions : DECISIONS.md, D150 à D218 (cette conversation continue à D219, jusqu'à D259 ; la plage D300–D399
appartient à la conversation Gameplay). Mode d'emploi détaillé de l'outil : maquettes/outils/carte/v3/LISEZMOI.md.

## 0. Mise à jour du 03/12/2026, 16 h 30 (D219) — tout est prêt, il ne manque que le go de publication
- L'avis de Jonathan sur Aliare et Celean n'est pas arrivé (son message avait gardé le texte à remplir) : les aperçus D218 sont gardés tels quels.
- **Tuiles K42 faites** : Aliare et Celean, 4 saisons sans marée, 128 tuiles par planète. Sauvegarde : `maquettes/cartes_concepts/v3/tuiles/<planète>_k42_<saison>_0.zip`.
- **Planches faites** : `maquettes/outils/carte/v3/atelier/project/CarteAliareV3.dc.html` et `CarteCeleanV3.dc.html` (modèle commun
  `atelier/CartePlaneteV3.tpl.dc.html`, script `build6.py`, `PLANET=aliare python3 build6.py`). Vues dans le visionneur : s'affichent, aucune erreur.
- Le canevas a changé depuis le 02/12 : version en ligne lue le 03/12 = **1796289697-3e5c** (la relire juste avant de publier).
  Ajout des deux planches dans canvas.json : `atelier/canevas_ajout_aliare_celean.py <canvas lu> <canvas à envoyer>` (sous Teide, x = 6 080, y = 1 080 / 2 160).
- **Pour publier, après le go** : 1) si l'espace en ligne a été vidé, remettre l'outil (§3) et dézipper les tuiles dans `out5_<planète>/k42/<saison>_0/` ;
  2) créer les aperçus légers (`build6.py` les écrit dans `out5_<planète>/thumb/`) ; 3) envoyer au canevas, par planète, 8 aperçus légers + 8 images
  de base + 128 tuiles (upload_asset, 10 par appel) ; 4) écrire `atelier/assets_<planète>_v3.json` (même forme que celui de Teide : thumb, base,
  k42 rangée par rangée) ; 5) `PLANET=<planète> python3 build6.py` ; 6) publier les deux planches + canvas.json (mode patch, base_version) ;
  7) Jonathan vérifie à l'écran.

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
