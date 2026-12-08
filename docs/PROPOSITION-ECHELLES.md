# Proposition : des échelles réalistes en mètres, kilomètres et heures de jeu (08/12/2026, Q-K97)

Demande de Jonathan (08/12) : « que veut dire 900 u ? Il faut qu'on parle en mètres et km, pareil pour la vitesse, des
échelles réalistes. Chaque semaine on change de saison, donc 7 jours réels = 90 jours de jeu. Rends tout cohérent et fais
une proposition. »

**Validée par Jonathan le 08/12 (« oui ») et codée : D831.** Marées : voie A. Restent à trancher : « sur place », portée de l’eau, police (§3).

## 1. Ce qu'est un « u » aujourd'hui

« u » = **unité de carte**, la mesure interne du moteur. Aujourd'hui **90 u = 1 km** (`km_par_u` dans `flottes.toml`) et le
temps du jeu **est** le temps réel. D'où des chiffres qui ne tiennent pas debout :

| Aujourd'hui | Valeur |
|---|---|
| Largeur d'une planète (carte 4 800 u) | **53 km** : une planète plus petite qu'une ville |
| Rayon d'un Superviseur (600 u) | 6,7 km |
| Alerte des vers (900 u) | 10 km |
| Buggy (F1) | 131 km/h **en temps réel**, sur une planète de 53 km |
| Une saison | 7 jours réels = 7 jours de jeu |

## 2. La proposition : deux règles

**Règle du temps** : **7 jours réels = 90 jours de jeu**, soit une saison. Le temps du jeu va donc **12,86 fois** plus vite que
le temps réel :

| Temps réel | Temps de jeu |
|---|---|
| 1 min | 12 min 51 s |
| 4 min 40 s | 1 h |
| **1 h 52 min** | **1 jour** |
| 1 jour | 12 jours 21 h |
| **7 jours** | **90 jours = une saison** |
| 4 semaines | 1 an de 360 jours (4 saisons) |

**Règle de la distance** : **1 u = 100 m** (10 u = 1 km).

Avec ces deux règles, **aucune durée réelle ne change** : une flotte met autant de minutes réelles qu'aujourd'hui pour aller
d'un point à un autre. Seuls les chiffres affichés changent, et ils deviennent réalistes :

| Ce qu'on voit | Aujourd'hui | Proposé |
|---|---|---|
| Planète (carte actuelle 4 800 × 3 000 u) | 53 × 33 km | **480 × 300 km** |
| Planète carrée prévue (4 000 × 4 000 u, décidé le 07/12) | 44 × 44 km | **400 × 400 km** |
| Buggy (F1) sur terrain normal | 131 km/h | **92 km/h** (en heures de jeu) |
| Buggy en montagne (2,5 fois moins) | 52 km/h | **37 km/h** |
| Police de la Capitale (1,5 u/s) | 60 km/h | **42 km/h** → à monter à ~90 km/h ? |
| Métropole voisine, 2 min réelles de route | ≈ 4 km | **≈ 39 km, 26 min de jeu** |

Règle de conversion pour les vitesses : nouvelle vitesse affichée = ancienne × 0,70. Pour les distances : ancienne × 9.

## 3. Tous les rayons et distances, convertis

| Donnée | u | Aujourd'hui | Proposé | Commentaire |
|---|---|---|---|---|
| « Sur place » (flotte arrivée) | 12 | 130 m | **1,2 km** | à ramener à 3 u (300 m) ? |
| Rayon d'un Superviseur (couverture, sonar) | 600 | 6,7 km | **60 km** | une tour par grande région : cohérent |
| Vers : alerte aux bases (D828) | 900 | 10 km | **90 km** | les vibrations portent loin dans le sable |
| Vers : flair (il sent une flotte) | 300 | 3,3 km | **30 km** | grand, mais ce sont des vers de Dune |
| Vers : longueur de la chasse | 700 | 7,8 km | **70 km** | |
| Vers : prise | 20 | 220 m | **2 km** | |
| Vers : zone soulevée quand il sort | 90 | 1 km | **9 km** | |
| Brasier : départ du Superviseur | 320 | 3,6 km | **32 km** | |
| Brasier : un pas | 60 | 670 m | **6 km** | |
| Eau : portée depuis le bord du feu | 60 | 670 m | **6 km** | à ramener à 5 u (500 m) ? |
| Dangers de la carte (tempête, brouillard…) | 25 à 57 | 280 à 630 m | **2,5 à 5,7 km** | une tempête de 5 km : réaliste |
| Rayon d'une horde de l'Essaim (contournement) | 45 | 500 m | **4,5 km** | |

## 4. Les durées : temps réel ou temps de jeu ?

Aujourd'hui toutes les durées des données sont en **secondes réelles**. Proposé : on les **garde** en secondes réelles dans les
données (rien ne change dans l'équilibre), et l'écran les montre **en temps de jeu**, avec le temps réel quand le joueur attend :

| Événement | Durée réelle (inchangée) | Affiché en temps de jeu |
|---|---|---|
| Tempête solaire | 6 h | **3 jours 5 h** |
| Blackout | 4 h | **2 jours 3 h** |
| Danger de la carte (tempête de sable…) | 2 à 6 h | **1 à 3 jours** |
| Panne d'un Superviseur à 0 % | 6 h | **3 jours 5 h** |
| Projet contre les vers (D828) | 6 h | **3 jours 5 h** |
| Trajet du Buggy jusqu'à la Métropole voisine | 2 min | **26 min** (« 26 min · 2 min réelles ») |

**Marées, à trancher** : le cycle actuel (12 h 25 réelles) ferait **6 jours et demi** de jeu. Deux voies :
- **A (recommandée)** : garder le rythme actuel et le dire dans le monde : Teide a une lune lente, ses grandes marées durent
  plusieurs jours. Aucun équilibrage à refaire.
- **B** : un cycle terrestre de 12 h 25 **de jeu**, soit 58 min réelles (haute mer 29 min). Plus vrai, mais les gués s'ouvrent et
  se ferment toutes les demi-heures : tout l'équilibre des marées (D634, D695) est à revoir.

## 5. Ce que l'écran montrerait

- **Horloge** en haut : la date du jeu, « Aliare · Printemps, jour 34 · 14 h 20 », au lieu de l'heure réelle. Une journée de jeu
  passe en 1 h 52 réelles : le jour et la nuit de la vue Surface pourraient la suivre (à décider).
- **Distances** : en mètres sous 1 km (« à 800 m »), en km au-dessus (« à 39 km »), jamais en « u ».
- **Vitesses** : en km/h de jeu.
- **Durées** : en temps de jeu ; pour une attente (cargo, trajet, réparation), le temps réel à côté : « 26 min · 2 min réelles ».
- **Saisons** : déjà une par semaine réelle (D632), le lundi à 0 h : cela colle avec 90 jours de jeu.

## 6. Ce qu'il faudrait changer dans le code (après validation)

1. `flottes.toml` : `km_par_u = 0.1` ; vitesses des véhicules en km/h **de jeu** (Buggy 92 km/h), avec le facteur de temps
   12,857 dans le calcul de la vitesse (les durées réelles ne bougent pas).
2. Un module `calendrier` dans le moteur : date du jeu (saison, jour, heure) à partir de l'heure réelle, et la conversion des
   durées ; l'interface l'utilise partout où elle affiche une heure ou une durée.
3. Remplacer tous les « u » restants des textes par m / km (la plupart des textes passent déjà par `km_par_u`).
4. Les quelques chiffres signalés « à ramener » plus haut, si Jonathan le veut.
5. Bible §11 (cartes et flottes) et §14 (dangers) : les chiffres en km et en jours de jeu.

**À valider par Jonathan** : 1 u = 100 m ; l'horloge en date de jeu ; les durées affichées en temps de jeu avec le temps réel en
plus pour les attentes ; les marées (A ou B) ; les chiffres « à ramener ».
