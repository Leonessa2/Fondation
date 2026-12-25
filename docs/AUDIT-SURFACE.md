# Critique de la vue Surface (24/12/2026)

Demande de Preda : « concentre-toi sur la carte surface, fais un audit, note le décor, les symboles, l'ergonomie ; regarde si tu peux améliorer les
effets (tempête, incendie), optimiser les tuiles, animer l'eau et la forêt sans que ce soit coûteux pour le serveur ou le joueur ; plusieurs itérations,
critique sévère, élève la vue Surface au rang d'un jeu triple A ».

Méthode : captures à taille réelle (1366 × 768) sur la carte graphique du PC (RTX 2080 Super), copie de Teide peuplée de 62 colons, les 18 dangers posés
côte à côte, et mesure du coût (fil du jeu, images par seconde) carte immobile.

## Notes avant travaux
| Sujet | Note | Pourquoi |
|---|---|---|
| Décor à l'arrêt | 7,5 / 10 | Relief, falaises, neige et forêts réussis, nets de K à K42. Le mucus est une tache rose plate. |
| Décor vivant | 2 / 10 | Rien ne bouge : mer, rivières, forêts, lave et mucus sont une photo. Aucune ombre, aucune heure, aucun ciel. |
| Effets (dangers) | 4 / 10 | Des autocollants : petits, bords nets, sans ombre ni effet sur le sol. |
| Symboles | 6 / 10 | Famille cohérente et sobre. Mais en K les petits se perdent sur le relief et se valent tous. |
| Ergonomie, maniabilité | 5 / 10 | La carte s'arrête net au lâcher, le zoom avance par à-coups, rien au clavier. |
| Coût | 3 / 10 | Six dangers : 141 → 41 images par seconde, fil du jeu occupé à 74 %, sur un PC puissant. |

**Ensemble : 4,5 / 10.** Une belle carte imprimée, pas encore un monde.

## Les défauts, du plus grave au moins grave
1. **Le monde est mort.** L'eau, la forêt, la lave et le mucus sont figés dans les images.
2. **Les dangers écrasent la machine** : dessins SVG à filtres, recalculés par le processeur à chaque image.
3. **L'incendie ressemble à une explosion de bande dessinée**, posé même sur un lac : ni terre brûlée, ni front de flammes, ni fumée.
4. **La tempête et le brouillard sont du coton blanc** à bord net. Aucune ombre au sol, aucun éclair visible de loin.
5. **La pluie, le vent et la neige ne se voient pas** à la taille du jeu.
6. **La radiation est un jeton vert**, l'inondation une bulle bleue.
7. **Des flèches rouges en pointillé** sortent des tempêtes et annoncent un déplacement qui n'existe pas : un danger ne bouge pas.
8. **Aucune lumière** : ni heure, ni nuages, ni ombres qui passent. Les villes sont éteintes.
9. **La carte n'a pas d'inertie** : elle se fige au lâcher.
10. **La molette saute** de 16 % par cran, sans glissement.
11. **Rien au clavier** : ni flèches, ni zoom, ni retour à la base.
12. **La grille pèse trop en K**, plus forte que les côtes.
13. **Une tuile qui arrive claque** d'un coup sur la carte.
14. **La mémoire** : chaque tuile est gardée deux fois, dans la mémoire du navigateur et dans celle de la carte graphique.

## Notes après travaux (D1750 à D1753, en local le 24/12)
| Sujet | Avant | Après | Pourquoi, et ce qui manque encore |
|---|---|---|---|
| Décor à l'arrêt | 7,5 | 8 | Les images des cartes n'ont pas changé ; nuages et ombres leur donnent de la profondeur. De loin, le mucus reste une tache rose plate. |
| Décor vivant | 2 | 8 | Houle, écume, reflets, mucus qui respire ; sable mouvant, lave et boue ont chacun leur mouvement. Il manque l'heure qu'il est : ni jour, ni nuit. |
| Effets (dangers) | 4 | 8 | Les 19 effets sont refaits et posés sur le terrain : ils l'éclairent, le brûlent, lui font de l'ombre, s'arrêtent au rivage. L'inondation reste un peu grenue. |
| Symboles | 6 | 7 | Un halo les détache du relief et la grille s'efface en K. Mais en K les petits se valent encore tous. |
| Ergonomie, maniabilité | 5 | 8 | Zoom qui glisse, élan, clavier, double-clic. Pas essayée au doigt sur un vrai téléphone. |
| Coût | 3 | 9 | Six dangers : 41 → 144 images par seconde. Pas mesuré sur un petit PC sans carte graphique dédiée. |

**Ensemble : 4,5 → 8 / 10.**

### Mesures (RTX 2080 Super, 1920 × 1080, version réunie avec `main`)
- Six dangers à l'écran : le jeu tient les 144 images par seconde de l'écran à tous les zooms (médiane 7,0 ms, 95 % sous 7,3 ms), contre 41 avant ; le décor, lui, s'anime à environ 60.
- Carte graphique : 0,14 à 0,24 ms par image, dangers compris.
- Gestes : molette, glissé, élan, clavier et voyage ont une médiane de 7 ms (95 % sous 11,3 ms). L'endroit sous le curseur ne bouge pas pendant le zoom.
- Mémoire du processus graphique, même parcours : 2 728 → 2 010 Mo.
- Serveur : aucun code, aucun calcul et aucun fichier de plus. Les cartes d’eau et de mucus sont tirées des images déjà téléchargées.
- Animations réduites (réglage du système) : image fixe, vérifié (écart nul en 1,5 s, contre 2,03 en temps normal).

### Reste ouvert
Points 6 (inondation), 8 (jour, nuit, villes éclairées) et, en partie, 4 des symboles en K. À essayer : vrai téléphone, petit PC.

### Les dix-neuf effets, seconde passe (D1759, 24/12 au soir)
Note donnée par Claude, à taille réelle au zoom K42 ; l'avis de Preda manque.
- **Au niveau attendu** : tempête, cyclone, aurore, incendie, explosion, coulée, brouillard, neige, pluie, nuage magnétique, ver sorti.
- **Repris le 25/12 sur les retours de Preda** : séisme refait deux fois (des ondes de sol, plus aucun trou), radiation refaite, éboulement en relief, impact sans météorite, fumées devenues un grand nuage qui cache les flottes (D1766), inondation revenue à celle du 24. Aspect à valider.
- **Troisième passe, 25/12** : séisme et nuage validés par Preda. Refaits ensuite, note de Claude avant puis après : ver qui surgit 4 → 8,5 ; vers 4 → 8,5 ; vent fort 4 → 8 ; éboulement 5 → 8 ; nuage magnétique 5 → 8,5 ; tempête 5,5 → 8,5 ; neige 5,5 → 8 ; pluie 6 → 8 ; explosion 6,5 → 8 ; brouillard 6,5 → 7,5 ; radiation 6,5 → 8. Aspect à valider.
- **Avis de Preda, 25/12 au soir** : brouillard « c'est bien », radiation « le champs c'est bien », neige « sa peut aller » ; les autres à reprendre. Repris le soir même, aspect à valider : la pluie et la foudre passent sous les nuages (tempête, pluie, nuage magnétique) ; éboulement à l'échelle d'un pan de montagne, avec une vague de poussière ; ver qui surgit redessiné ; vers corrigés (gueule, bord, queue, tranchée) ; explosion en une grande déflagration ; vent fort en longues traînées ; nuage de pollution plus gris, éclairé d'un côté.
- **Second avis de Preda, 25/12 au soir** : neige et brouillard acquis ; **explosion retirée du jeu** ; les autres repris, aspect à valider : ver qui surgit à la peau terreuse, moins « toon » ; éboulement avec une fumée calme au pied des décombres, sans vague ; nuage de pollution plus uni ; tempête et pluie avec une ombre à la forme des nuages, plus de pluie au nord de la tempête ; nuage magnétique en orage gris à peine violacé ; vent fort plus visible ; radiation sans pointe.
- **Troisième avis de Preda, 25/12 au soir** : éboulement, nuage de pollution, tempête, pluie, nuage magnétique et vent fort « a l'air bien ». Radiation : « retire le cercle et la fumée ». Ver qui surgit : refusé. Autocritique : un tuyau peint à plat, vu de côté sur une carte vue de dessus. Refait en vrai volume 3D : il sort du sable, passe en arc avec son ombre et replonge, museau à trois mâchoires. Radiation sans puits, sans cratère rond et sans vapeur : terre morte aux bords fondus, éclats qui luisent. Aspect à valider.
