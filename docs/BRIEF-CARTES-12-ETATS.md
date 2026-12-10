# Brief pour la conversation Code — brancher les cartes à 12 états (10/12/2026)

Écrit par la conversation « Cartes » après D1013 et D1014. **Proposition de travail**, à faire dans le code du jeu ; rien n'est encore codé.

## Ce qui a changé dans `cartes-jeu/`
Lire d'abord `cartes-jeu/LISEZMOI.md` (en tête : le nouveau paquet). En bref, pour chacune des 12 planètes :
- **12 états** (D299) : `grille_<saison>_<A|mi|B>.png` (marée haute d'un côté, équilibre, haute de l'autre côté). Cycle validé : 24 h en miroir, 3 h de montée, 9 h fixes.
- **Compatibilité** : `grille_<saison>_0.png` (= mi) et `grille_<saison>_1.png` (= A) sont toujours là ; le jeu actuel continue de marcher tel quel.
- **Barrages** (D299, D1005) : `rupture<n>_<état>.png` = la grille quand le barrage n est détruit (255 = case inchangée, sinon le nouveau code).
- **Forêt dense** de chaque saison : `foret_dense_<saison>.png` ; cache aux radars au sol et ralentit les troupes au sol (vitesse × 0,8 provisoire, D1010).
- **Bastions** : `bastions.json` (actif devant, Superviseur derrière, D1011) ; à relire avec `outils/bastions.mjs` (D861).
- **Lieux** : nouveaux Superviseurs (retirés, déplacés, D1011) ; type `retire` (emplacement retiré, numéro gardé, D1010) ; délais par la route refaits (D1014).
- **Gisements** refaits sur les 12 planètes, 80 emplacements de lancement et leur ordre (D1014).
- Aurèle, Lazuria et Opaline ont maintenant un paquet complet.

## Travail proposé
1. **Reconvertir les données** du jeu depuis `cartes-jeu/` (`outils/carte-planete.mjs`, `outils/emplacements.mjs`, `outils/grille-carte.mjs`, `outils/bastions.mjs`) pour les 12 planètes ; ignorer les lieux `retire`.
2. **Marée en 3 temps** : le serveur passe de 2 à 3 états par saison (A → mi → B → mi …, D299) ; trajets recalculés à chaque changement.
3. **Barrage détruit** : appliquer la grille de rupture de l'état courant.
4. **Forêt dense** : cache au sol et vitesse × 0,8 dans la forêt de la saison.
5. Tests : `cartes-jeu/<planète>/essais.json` (100 trajets de référence, recalculés sur les grilles de compatibilité).

Rien en production sans l'accord de Jonathan.
