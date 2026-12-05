# REPRISE — Cartes v3 des six autres planètes (conversation « Cartes des six autres planètes »)

_Mis à jour le 04/12/2026 à 7 h 40 : les six planètes ont leurs aperçus complets._ À lire après REPRISE.md, docs/ORGANISATION.md, docs/REPRISE-CARTES-V3.md (remise en route de l'outil).
Décisions : D260 à D269 (plage D260–D299). Rien n'est publié.

## Ce que Jonathan a demandé (03/12, 15 h 24 à 15 h 50)
- Voir les couleurs avant d'avancer ; **une carte à la fois** ; **chaque planète bien distincte** (couleurs ET structure du relief) ;
  **chaque Essaim est une race différente** avec sa couleur (D268, D269).
- Planche de comparaison validée : maquettes/cartes_concepts/v3/biomes_comparaison_v2.jpg.

## Planète par planète
| Planète | Biome | Essaim | Structure (planet.py `relief`) | Graine | État |
|---|---|---|---|---|---|
| Jademe | **planète verte : prairies et oasis** (D271) | brun chocolat | grand continent, mers intérieures, humide | 5103 | **aperçus faits** (cartes_concepts/v3/jademe_v3_*) |
| Naesepe | soufre et acide | vert-jaune | plateau criblé de petits lacs, sec | 5202 (5205 et 5201 donnaient 57 et 65 départs par Métropole) | **aperçus faits** (naesepe_v3_*) |
| Méride | magma, mers de lave | rouge sang | failles nord-sud, chaînes fortes, très sec | 5305 (201 départs : 67 par Métropole) | **aperçus faits** (meride_v3_*) |
| Thalys | cristaux irisés, mers d'encre | lilas | hauts plateaux, peu de mers | 5401 (détour max ×3,4) | **planche publiée** |
| Veyra | sel / crépuscule / nuit (dégradé est-ouest) | cuivre | bandes de mer est-ouest | 5505 | **planche publiée** |
| Ossane | lune grise, mers noires | noir | terre dominante, mers rondes | 5601 (détour max ×3,9 : à surveiller) | **planche publiée** |
Anciens aperçus de Jademe : cartes_concepts/v3/_corbeille/jademe_v1 (jungle sombre) et jademe_v2_jungle_claire. Essais de décor : jademe_prairie_essai2.jpg (retenu), _corbeille/jademe_fleurs_essai.jpg.

## Marche à suivre pour une planète (espace en ligne de Claude)
1. `PLANET=<p> sh crible_p.sh g1 g2 …` → choisir la graine (note haute, départs ≥ 100, détours faibles, écart Capitale petit) ; l'écrire dans planet.py.
2. `PLANET=<p> sh chaine.sh` (world3, planete.sh, erode3 ; ~35 min). Vérifier dans `<p>3_sites.json` : `depart_par_metropole` = [68, 68, 68].
3. `PLANET=<p> sh refaire.sh` (rendus, ~35 min) ; **ne rien lancer d'autre pendant le K4210 (5,6 Go de mémoire)** : si une liste
   s'arrête sans « FIN », relancer à la main ses rendus manquants (`sh rendus_un.sh k421 +coin`, `+k4210`).
4. `PLANET=<p> python3 build4.py pres carte planche vue` → out_<p>/ ; copier sur le PC dans cartes_concepts/v3/ (+ tuiles/).
5. Planche de comparaison des biomes sur un même relief : `python3 biomes.py sortie.jpg planete[:variante]=Titre …` (dossier essai/ avec
   l'état de Teide sous tous les noms). Variantes d'essai : `VARIANTE=…` (clé `<planète>_<variante>` dans SKINS/MUCUS).

## Pour la conversation Interface
Fiches de Méride (magma) et de Naesepe (soufre et acide) à corriger dans la vue Espace (D269).

## Reprendre (prochaine session)
1. Remettre l'outil en ligne (docs/REPRISE-CARTES-V3.md §3), puis l'état des six planètes : dans maquettes/outils/carte/v3/etat_calcul/,
   `cat etat_<planète>.tar.xz.part* | tar -xJf -` (empreintes : md5_etat_6.txt). **Ne pas relancer chaine.sh** : relief, emplacements et vallons
   sont déjà calculés (graines dans planet.py).
2. Thalys : `PLANET=thalys sh refaire.sh` (refait tout, ~35 min) puis `python3 build4.py pres carte planche vue`, copie sur le PC, montrer à Jonathan.
3. Veyra, puis Ossane : pareil, une planète à la fois, montrer chaque planche avant de passer à la suivante.
4. Piège : une des deux listes de refaire.sh s'arrête parfois sans message (mémoire) → relancer ses rendus manquants à la main.

## Le 04/12/2026 (7 h 40)
Thalys, Veyra et Ossane rendues à partir de l'état sauvegardé (sans recalcul du relief). Les six planètes sont en aperçu complet dans
maquettes/cartes_concepts/v3/ (`<planète>_v3_planche.jpg` d'abord, `_saisons.html`, carte 4800, coin infesté, mucus K421 / K4210, saisons de près,
images de base dans tuiles/). **Prochaine étape** : avis de Jonathan planète par planète ; ensuite, après son go, tuiles K42 et planches d'atelier
(comme Aliare et Celean, voir REPRISE-CARTES-V3.md §4–5). Méride 201 départs : validé (D273). Ossane ×3,9 : seulement autour d'une ruche au printemps, rien à corriger (D273).

## Le 04/12/2026 (après-midi) — planches d'atelier (D274)
Publiées dans l'atelier (https://claude.ai/artifact/9WTvV1yBPJkXZjSCKeQRRT), sous Celean : Jademe (8 h 45), Naesepe (12 h 07), Méride (13 h 17),
Thalys (14 h 36), Veyra (15 h 46), Ossane (16 h 55) : **les six sont en ligne**. Copies : maquettes/atelier/project/Carte<Planète>V3.dc.html ; tuiles K42 sur le PC :
cartes_concepts/v3/tuiles/<planète>_k42_<saison>_0.zip ; adresses : outils/carte/v3/atelier/assets_<planète>_v3.json et ids_<planète>.txt.
**Marche à suivre pour une planète** (espace en ligne) : `PLANET=<p> python3 tiles5.py 0,1 …` et `… 2,3 …` (ou `sh tuiles6.sh _0`), puis
`sh prep_up.sh <p>` (regroupe et prépare l'envoi), upload_asset par 10, noter « adresse empreinte » dans atelier/up_<p>.txt, `python3 assets6.py <p>
atelier/up_<p>.txt`, `PLANET=<p> python3 build7.py`, `python3 canevas6.py <canvas.json en ligne> <sortie> <p>`, publish_files (mode patch,
la planche + canvas.json), puis `python3 pc_atelier.py <p>` pour la copie sur le PC.
**À vérifier à l'écran par Jonathan** : les six planches (saisons, marée, départs, zoom K42), PC et mobile.
**Fait le 05/12 (D275)** : paquets cartes-jeu/ des six planètes (export_jeu.py puis ajout_lignes.py). **Reste** : validation des lignes par Jonathan ; tuiles K42 avec marée (×6, ~1 h 30 chacune, utiles seulement si l'atelier les montre encore).

## Le 04/12/2026 (16 h 55) — lignes planétaires (D222), par la conversation Cartes v3
Les lignes des six planètes sont tracées (maquettes/cartes_concepts/v3/lignes_<planète>_sanscroisement.jpg et .json ; outil
outils/carte/v3/lignes_sanscroisement.py ; pour Naesepe : `CULS=28`). Quand une planète a son paquet cartes-jeu (export_jeu.py), y copier
le .json en lignes.json et ajouter la section « lignes » de carte.json (modèle : cartes-jeu/teide/carte.json). Si les Superviseurs ou les
ruches d'une planète bougent, relancer l'outil : `PLANET=<p> python3 lignes_sanscroisement.py`.

## Le 05/12/2026 — paquets cartes-jeu, gisements, minerai exotique (D275 à D291)
- Paquets `cartes-jeu/` des six planètes faits (D275).
- Gisements et minerai exotique : règles et équilibrage dans **docs/GISEMENTS.md** (référence), décisions D276 à D291.
  Mêmes quantités sur toutes les planètes ; un minerai exotique par planète (40 % de chaque roche) ; 2 gisements par base (volume + rare) ;
  12 minerais habituels (argent) ; cours de l'exotique selon le stock de chaque Métropole ; raids, alerte et interception ; commandes des
  Métropoles ; taxe sur l'exotique étranger ; 80 emplacements du lancement équilibrés par planète.
- Carte interactive : `maquettes/cartes_concepts/v3/gisements/carte_gisements.html` ; outils : `maquettes/outils/carte/v3/gisements/`
  (gisements.py → gisements_<p>.json, depart80.py, verif80.py, exotique.py, carte_gis.py, planche_eq.py ; modèle de la carte :
  carte_gisements_modele.html, données à recoller avec les lieux et les fonds).
- Mots au Code dans LaPoste (05/12 : 11 h 45, 12 h 30, 13 h, 13 h 30). **Prochaine étape : go de Jonathan au Code.**
- Plus tard, si utile : tuiles K42 avec marée des six planètes ; vue souterraine (essai d'Ossane, maquettes/cartes_concepts/v3/sous_sol/).

