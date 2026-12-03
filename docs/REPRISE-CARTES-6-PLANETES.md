# REPRISE — Cartes v3 des six autres planètes (conversation « Cartes des six autres planètes »)

_Mis à jour le 03/12/2026 vers 17 h._ À lire après REPRISE.md, docs/ORGANISATION.md, docs/REPRISE-CARTES-V3.md (remise en route de l'outil).
Décisions : D260 à D269 (plage D260–D299). Rien n'est publié.

## Ce que Jonathan a demandé (03/12, 15 h 24 à 15 h 50)
- Voir les couleurs avant d'avancer ; **une carte à la fois** ; **chaque planète bien distincte** (couleurs ET structure du relief) ;
  **chaque Essaim est une race différente** avec sa couleur (D268, D269).
- Planche de comparaison validée : maquettes/cartes_concepts/v3/biomes_comparaison_v2.jpg.

## Planète par planète
| Planète | Biome | Essaim | Structure (planet.py `relief`) | Graine | État |
|---|---|---|---|---|---|
| Jademe | jungle claire et marais | jade | grand continent, mers intérieures, humide | 5103 | **aperçus faits** (cartes_concepts/v3/jademe_v3_*) ; avis de Jonathan attendu |
| Naesepe | soufre et acide | vert-jaune | plateau criblé de petits lacs, sec | 5201 (5205 donnait 57 départs par Métropole au lieu de 68 : écartée) | chaîne en cours |
| Méride | magma, mers de lave | rouge sang | failles nord-sud, chaînes fortes, très sec | 5302 (à recribler avec la nouvelle structure) | à faire |
| Thalys | cristaux irisés, mers d'encre | lilas | hauts plateaux, peu de mers | 5403 (à recribler) | à faire |
| Veyra | sel / crépuscule / nuit (dégradé est-ouest) | cuivre | bandes de mer est-ouest | 5503 (à recribler) | à faire |
| Ossane | lune grise, mers noires | noir | terre dominante, mers rondes | 5605 (à recribler) | à faire |
Anciens aperçus de Jademe (avant D268/D269) : cartes_concepts/v3/_corbeille/jademe_v1.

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
