# Brief — retouche des cartes : montagnes et forêt d'équilibrage (relief et radar)

> Pour la conversation « Audit graphique et UX | Moteur de cartes ». Écrit le 08/12/2026 par l'atelier d'idées.
> Décisions : D325, D326, **D327** (`DECISIONS-D300-D399_gameplay.md`). Questions : Q-RAD1 à Q-RAD10 (`QUESTIONS.md`).
> Banc d'essai (Teide) : https://claude.ai/artifact/3vRr7ebVuaw795YsmDHMYx — sources et outils de mesure : `maquettes/atelier-idees/relief-radar/`.

## 1. La règle à servir (validée, pas encore codée)
- Les **montagnes** (relief ≥ 1 300 m) coupent les ondes des Superviseurs (antenne 80 m, rayon 60 km) ; une montagne cache **15 km**
  derrière elle, pas plus. Plaines et collines ne cachent rien.
- Au sol : **bloqué au-dessus de 2 300 m** (1 800 m l'hiver) ; entre 1 300 et 2 300 m, lent (×2,5) et un tiers des cases infranchissable.
- Les aériens volent à 3 000 m : seules les montagnes plus hautes les cachent. **Ils vont 1,5 fois plus vite** que les terrestres (D327).
- **Nouvelle forêt dense** (D327) : une flotte au sol dessous est **camouflée** (ni Superviseurs ni flottes radar ne la voient).
  Elle ne camoufle pas les aériens. C'est elle qui sert à équilibrer sol et air.
- Critère d'équilibre : sur un même raid entre deux bases, la flotte au sol et la flotte aérienne passent **le même temps à vue** des
  Superviseurs (le sol fait des détours et roule moins vite ; il se rattrape en se cachant).

## 2. Recette commune (part des terres émergées)
| Altitude | Part visée | Effet |
|---|---|---|
| 1 300 – 2 300 m | **13 %** (12,5 à 14) | lent au sol, cache le sol |
| 2 300 – 3 000 m | **4 %** (3,5 à 4,5) | bloque le sol, cache le sol |
| au-dessus de 3 000 m | **3,2 %** (2,5 à 3,8), dont ~0,7 % au-dessus de 4 000 m | bloque le sol, cache aussi les aériens |
| Forêt dense d'équilibrage | **≈ 5 % des terres praticables** (hors montagne), selon la planète : tableau ci-dessous | camoufle le sol |

Onze planètes ont déjà ces montagnes (le générateur v3 les règle par quantiles) : **seule Opaline est à corriger**.

## 3. Par planète (mesures du 08/12 sur les cartes v3, été)
Colonnes : Superviseurs ; montagnes par tranche (% des terres) ; forêt très dense actuelle (densité ≥ 0,8, % des terres) ; angle mort
du réseau au sol, relief seul ; pire Superviseur au sol, relief seul / avec la forêt actuelle ; part cachée aux aériens ; durée d'un raid
au sol / aérien (même vitesse de base) ; temps à vue sol / air sans forêt ; **forêt dense nécessaire** (% des terres praticables) pour
atteindre 0,67 (= 1 / 1,5).

| Planète | Sup. | 1 300–2 300 | 2 300–3 000 | > 3 000 | Forêt ≥ 0,8 actuelle | Angle mort sol | Pire Sup. relief | Pire Sup. + forêt | Caché air | Durée sol/air | Vu sol/air | **Forêt à viser** |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Teide | 23 | 13,1 | 4,1 | 3,3 | 6,9 | 19 % | 56 (S12) | 58 (S12) | 4,4 % | 1,52 | 0,71 | **3 %** |
| Aliare | 24 | 13,5 | 4,2 | 2,8 | 7,7 | 19 % | 60 (S16) | 67 (S14) | 5,3 % | 1,34 | 0,79 | **8 %** |
| Celean | 21 | 13,5 | 4,1 | 3,1 | 9,8 | 20 % | **67 (S12)** | 71 (S12) | 5,5 % | 1,55 | 0,75 | **3 %** |
| Jademe | 21 | 13,9 | 4,1 | 2,7 | 10,5 | 22 % | 57 (S16) | 69 (S16) | 6,9 % | 1,56 | 0,73 | **5 %** |
| Naesepe | 27 | 12,9 | 4,1 | 3,8 | 3,9 | 19 % | 61 (S16) | 61 (S16) | 5,7 % | 1,58 | **0,97** | **17 %** |
| Méride | 26 | 12,8 | 4,1 | 3,1 | 2,3 | 19 % | 65 (S16) | 65 (S16) | 4,9 % | 1,38 | 0,82 | **5 %** |
| Thalys | 26 | 13,1 | 3,7 | 3,2 | 5,4 | 17 % | 58 (S16) | 63 (S16) | 3,4 % | 1,50 | 0,73 | **4 %** |
| Veyra | 20 | 12,9 | 4,1 | 3,8 | 5,8 | 20 % | 56 (S12) | 57 (S12) | 6,7 % | 1,35 | **0,92** | **20 %** → **5 %** avec 3 Superviseurs déplacés |
| Ossane | 28 | 13,7 | 4,6 | 3,0 | 5,7 | 17 % | **69 (S27)** | 74 (S27) | 3,8 % | 1,34 | 0,72 | **3 %** |
| Aurèle | 24 | 12,9 | 3,4 | 3,0 | 9,9 | 19 % | 61 (S14) | 65 (S3) | 4,0 % | 1,47 | 0,70 | **3 %** |
| Lazuria | 19 | 14,2 | 3,7 | 2,4 | 11,0 | 24 % | **69 (S19)** | 73 (S19) | 5,8 % | 1,47 | 0,69 | **1 %** |
| Opaline | 25 | **11,9** | **5,6** | **4,5** | 13,2 | 21 % | 49 (S4) | 65 (S20) | 7,2 % | **1,99** | **1,62** | **37 %** → d'abord les montagnes |

### Ce qu'il faut retoucher
- **Opaline** : trop de hautes montagnes (5,6 % à 2 300–3 000 m, 4,5 % au-dessus de 3 000 m) et pas assez de moyennes (11,9 %) → les raids
  au sol durent 2 fois plus que les aériens. Ramener à la recette du §2 (abaisser une partie des sommets vers 1 300–2 300 m), puis remesurer :
  la forêt à viser devrait retomber vers 5 %.
- **Veyra : déplacer 3 Superviseurs** sur des emplacements de base (ni départ, à 45 km au moins des autres Superviseurs ; la portée du
  réseau reste à 99,2 % des terres). Contrôlé sur 120 autres raids : la forêt nécessaire passe de 14 % à **5 %** ; angle mort du réseau 27 %,
  pire Superviseur 56 % (S12, inchangé). Numéros S = ordre dans `cartes-jeu/veyra/lieux.json` ; coordonnées en u.

  | Superviseur | Aujourd'hui | Vers l'emplacement de base | Distance | Angle mort après |
  |---|---|---|---|---|
  | S18 (id 766) | 1786 ; 2823 | **n° 659** : 1805 ; 2578 (Métropole 3) | 25 km | 53 % |
  | S10 (id 285) | 3275 ; 1555 | **n° 809** : 3155 ; 1916 (Métropole 1) | 38 km | 28 % |
  | S9 (id 279) | 927 ; 2454 | **n° 466** : 1105 ; 2644 (Métropole 2) | 26 km | 45 % |

  Les trois emplacements pris sortent de la liste des bases (758 → 755).
- **Naesepe : aucun déplacement n'aide.** Essayé jusqu'à 3 Superviseurs déplacés à 40 km puis à 90 km : le gain ne tient pas sur les raids
  de contrôle (forêt nécessaire 17 % → 16 %). Son réseau est le plus serré (27 Superviseurs, 46 km entre voisins au plus près) : aucun ne
  pèse seul. Donc : **forêt dense à 17 %** des terres praticables, ou davantage de vallées et de montagnes près des routes entre bases
  lors de la retouche (à remesurer).
- **Celean S12, Ossane S27, Lazuria S19** : aveugles à 67–69 % par le seul relief (au pied d'un massif). Les écarter du pied du massif
  ou abaisser la crête voisine ; cible : pas de Superviseur au-dessus de 65 %.
- **Forêt actuelle trop étendue pour le camouflage** sur Lazuria (11 %, il en faut 1 %), Opaline, Jademe, Aurèle, Celean : la forêt du décor
  peut rester, mais seule la **nouvelle forêt dense** camoufle, à la part du tableau.
- Les autres (Teide, Aliare, Jademe, Méride, Thalys, Aurèle) : montagnes bonnes, seulement poser la forêt dense.

### Deux forêts : été et hiver (D328, choix provisoire)
Chacune camoufle **à sa saison** et elles sont posées à des endroits différents (les routes discrètes changent de place avec la saison).
L'hiver bloque le sol dès 1 800 m : il faut plus de forêt d'hiver pour garder l'équilibre (mesuré avec la grille d'hiver, mêmes raids).

| Planète | Forêt d'été (printemps → automne) | Forêt d'hiver |
|---|---|---|
| Teide | 3 % | 12 % |
| Aliare | 8 % | 14 % |
| Celean | 3 % | 11 % |
| Jademe | 5 % | 14 % |
| Naesepe | 17 % | 23 % |
| Méride | 5 % | 8 % |
| Thalys | 4 % | 10 % |
| Veyra | 20 % (≈ 5 % avec les 3 Superviseurs déplacés) | 28 % (à remesurer après déplacement) |
| Ossane | 3 % | 11 % |
| Aurèle | 3 % | 15 % |
| Lazuria | 1 % | 12 % |
| Opaline | après correction des montagnes | après correction des montagnes |

Mucus : les Superviseurs ne couvrent pas les zones de mucus (D328) ; ces zones ne comptent pas dans l'équilibre.

## 4. Où poser la forêt dense (pistes, à vérifier par la mesure)
- En plaine et en vallée basse (< 1 300 m), **dans la portée des Superviseurs**, là où le relief ne cache pas déjà : c'est là qu'elle compte.
- En **couloirs** qui relient des zones d'angle mort entre bases, plutôt qu'en taches isolées ; les chiffres du tableau ont été mesurés avec
  la forêt du générateur posée « au hasard » : une forêt placée ainsi en demandera **moins**.
- Pas collée aux Superviseurs (sinon ils deviennent aveugles près d'eux) ni sur les emplacements de base.
- Les forêts suivent les saisons (Q-RAD8, à trancher par Jonathan : camoufle-t-elle en hiver ?).

## 5. Cibles à vérifier après retouche (au sol sauf mention)
| Mesure | Cible |
|---|---|
| Temps à vue sol / air sur les raids (même vitesse de base) | **0,6 à 0,7** (0,67 = aériens 1,5 fois plus rapides) |
| Durée d'un raid sol / air | ≤ 1,6 |
| Angle mort du réseau | 22 à 28 % |
| Pire Superviseur | ≤ 65 % |
| Part cachée aux aériens | 3 à 7 % |

## 6. Outils de mesure (Node, dans `maquettes/atelier-idees/relief-radar/outils/`)
- `radar.js` (le calcul : ondes, ombre de 15 km, forêt, routes), `planete.mjs` (angles morts, pires Superviseurs, passages),
  `equilibre.mjs` (sol contre air sur 60 raids, selon la part de forêt), `tranches.mjs` (montagnes par altitude), `tableau.mjs`, `deplacer.mjs` (quels Superviseurs déplacer, sur quel emplacement de base).
- Entrées actuelles : relief `<planète>3_E.npy` et `<planète>3_shift.json` (état de calcul v3, `maquettes/outils/carte/v3/etat_calcul`),
  `cartes-jeu/<planète>/grille_ete_0.png` et `lieux.json`. Pour les cartes retouchées : fournir le relief (mètres ou E) en 1200 × 750
  et le masque de la nouvelle forêt dense ; je peux adapter les outils.
