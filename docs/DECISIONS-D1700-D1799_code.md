# Décisions D1700 à D1799 — Code

> Plage ouverte le 22/12/2026, D1400–D1499 étant pleine (PROVISOIRE, à confirmer par Preda). Plage pleine le 27/12/2026 : la suite est en D2000–D2099.

## D1700 — Replay 3D : personne dans les murs, et une vraie rupture du bouclier (22/12/2026)

**Demande de Preda** : sur « Assaut général », « je vois des grouillants et des béhémoths qui traverse a moitier le mur de la colonnie quand ils attaquent » ; « la derniere scene du bouclier quand il ce brise pas bien faite, elle pourrai etre ameliorer ».

**Les murs.** Les attaquants s'arrêtaient sur un cercle, alors que les contreforts, les bastions et la porte dépassent ce cercle. Désormais :
- le pied de chaque ouvrage est lu sur son modèle, dans 256 directions ; attaque, bonds, chutes, recul et postes de la garnison s'y réfèrent ;
- chaque créature s'arrête à la longueur de son avant : ses lames touchent le mur, pas son corps ;
- le bouclier de la colonie passe de 10,4 à 10,7 et celui de la Métropole de 10,1 à 10,6 : les contreforts et la rampe n'en sortent plus.

Mesure (nouveau contrôle `outils/modeles3d/murs.mjs`, relevé toutes les demi-secondes, avant puis après) : Assaut général 10,4 % des relevés dans un mur (7,2 m au pire), puis 0 ; Résidences 11,3 % (8 m), puis 0 ; Métropole 3,4 %, puis 0. Au plus 1,3 % ailleurs, pour 80 cm : un véhicule de la garnison qui frôle un mur de l'Arsenal.

**La rupture.** Avant : des hexagones roses qui s'envolent comme du papier, en une seconde. Maintenant : la faille s'ouvre du côté des assaillants ; un front blanc court sur la coque rouge ; derrière lui, la coque devient du verre bleu et se fend en plaques inégales, qui basculent, s'usent par les bords, tombent de tout leur poids et se brisent au sol avec étincelles et poussière. Les émetteurs déchargent des arcs, une onde balaie le sol, les assaillants encaissent. La première seconde est ralentie, le plan dure quatre secondes. Vaut pour tout ouvrage à bouclier. Les fissures d'usure ne changent plus de place à chaque coup.

Coût : une image pendant la rupture demande autant de temps qu'avant (8 à 10 ms en 1920 × 1080, carte RTX 2080 Super). Vu en 1366 × 768, 1024 × 768, 390 × 844 et 844 × 390, et en qualités 0, 2 et 4. Jamais vu sur un petit PC ni sur un vrai téléphone.

**État** : envoyé sur le site de test le 22/12 avec l’accord de Preda (« Envoie sur le test »). Rien en production. Aspect à valider par Preda.

## D1701 — Replay 3D : l’eau du barrage et les vaisseaux lourds (23/12/2026)

**Demande de Preda** : « le barrage a quelques probleme d'animation d'eau a la fin et le vaisseau en l'air reagit bizzarement aussi ».

- **L’eau** : quand le barrage cède, un front de crue avance dans la vallée, et l’eau tombe des brèches en rideaux. Plus de nappe qui apparaît d’un coup. Les contreforts laissent la place aux déversoirs.
- **Le croiseur** : il a maintenant l’inertie de sa masse. Sur la scène du barrage, son roulis passe de 31° à 6° au plus, et sa vitesse de rotation de 173° à 10° par seconde. Vaut pour toutes les scènes (8° et 12° par seconde au plus ailleurs).

## D1702 — Replay 3D : la rupture du bouclier est une rupture d’énergie (23/12/2026)

**Demande de Preda** : « je n'aime toujorus pas trop la façon que casse le bouclier, ça fait pas trop bouclier d'energie futuriste ». La rupture en verre de D1700 est **refusée** et retirée : ni plaques, ni chute, ni éclats au sol.

Désormais : le bouclier en surcharge vacille ; un trou s’ouvre au point d’impact, bordé de plasma ; la membrane brûle et laisse voir sa trame d’hexagones lumineux ; un tiers des cellules se détache en contours de lumière, qui rapetissent et s’éteignent. Les émetteurs déchargent des arcs. Vaut pour tout ouvrage à bouclier. Le rouge du bouclier usé tire moins sur le rose.

## D1703 — Replay 3D : Marines en armure lourde, char refait, une couleur par armée (23/12/2026)

**Demande de Preda** : « essaye de faire des marines a la warharmmer ». Dessin original : aucun emblème, aucun nom ni aucune forme repris d’une marque ; l’insigne est la couronne de la Fondation.

- **Marines** : armure lourde, grandes épaulières bombées bordées de clair et rivetées, casque enfoncé dans le col, yeux lumineux, tabard, sac à deux cheminées, gros fusil à chargeur courbe. Gestes réglés sur la nouvelle carrure. Un peu plus grands à l’écran, pour rester lisibles de loin.
- **Char lourd** refait : deux longues chenilles sous jupe blindée, casemates latérales, tourelle massive, canon à rails et frein de bouche.
- **Rover et lourd** : plus de grande verrière civile ni de damier clair ; plaques à la couleur de l’armée, joncs clairs, insigne.
- **Une couleur par armée**, au sol comme en l’air : bleu nuit pour l’assaillant, rouge sombre pour le défenseur.
- **Murs** : un ouvrage n’est pas rond ; le nez, la croupe et les flancs de chaque corps sont regardés un par un. Le char qui frôlait l’Arsenal (reste de D1700) n’y touche plus. Le contrôle `murs.mjs` mesure désormais les véhicules à leur vraie taille (il prenait une taille toute faite).

**Mesures** (D1701 à D1703) : 15 scènes contrôlées, au plus 0,1 % des relevés contre un mur, pour 80 cm. Dans un combat inventé à trois groupes de béhémoths devant les Résidences, 2,7 % (1,1 m au pire), contre 2,2 % (0,8 m) avant. 50 combats au hasard, soit 1 960 vues : 3 plans vides, 1 sujet absent. Temps par image égal à la version en ligne à 0,6 ms près (8 à 11 ms en 1366 × 768, RTX 2080 Super). Vu en 1366 × 768, 1024 × 768, 390 × 844 et 844 × 390. Jamais vu sur un petit PC ni sur un vrai téléphone.

**État** : envoyé sur le site de test le 23/12 avec l’accord de Preda (« Envoie sur le test »), avec D1701 à D1709. Rien en production. Aspect à valider par Preda.

## D1704 — Replay 3D : des morts et des impacts qui ont du poids (23/12/2026)

**Demande de Preda** : « Oui, commence » (réponse à « Est-ce que je commence par les morts, les impacts et la matière des véhicules ? »).

- **Une panne trouvée** : les flammes qui durent (épaves, bâtiments touchés, torchère de la raffinerie et de la colonie) étaient calculées mais jamais visibles, à cause d’une erreur de calcul en place depuis le 21/12 (D1468). Elles brûlent maintenant, posées sur les vrais toits et sur la pointe des torchères.
- **Véhicules** : plusieurs morts. L’engin saute d’un coup ; ou bien il s’arrête, crache des flammes par ses trappes pendant une à deux secondes, puis ses munitions sautent et la tourelle part ; un rover peut se retourner. L’épave garde des restes de peinture, ses bords rougissent puis refroidissent, elle noircit peu à peu. Un engin très abîmé fume, puis brûle, avant de mourir.
- **Marines** : projetés dans le sens du coup, plus loin si c’est un Béhémoth. Étincelles et fumée, plus de flaque violette de créature sous eux. Un sac dorsal sur quatre environ explose à son tour.
- **Créatures** : une petite créature prise de plein fouet éclate en lambeaux. Le Béhémoth tombe l’avant d’abord, ses faux s’affaissent, un anneau de poussière part et le sol tremble.
- **Impacts** : un obus secoue la caisse du véhicule touché et en arrache des tôles ; la chair gicle ; la terre monte en gerbe. Les gros vaisseaux ne bougent pas sous les coups : ils gardent l’inertie de D1701.
- **Éclats** : tôles pliées et rougies qui retombent à plat, au lieu de losanges noirs. Étincelles plus fines de près. Les fumées collées à la caméra deviennent transparentes.
- **Caméra** : le plan « passage » (un avion file devant une caméra fixe) coupe dès que l’avion est sorti de l’image.

## D1705 — Replay 3D : la peinture de guerre des véhicules (23/12/2026)

Deux tons à bords francs dans la couleur de l’armée, numéro d’engin au pochoir (différent d’un véhicule à l’autre, il reste sur l’épave et sur la tourelle arrachée), boue qui monte du sol, éclaboussures, rayures, arêtes usées jusqu’au métal. Vaut pour le char, le rover et le lourd ; pas pour les vaisseaux.

**Mesures** (D1704 et D1705) : 15 scènes contrôlées, au plus 0,1 % des relevés contre un mur. 50 combats au hasard, soit 2 126 vues : 5 plans vides et 2 sujets absents, contre 5 et 6 avant sur les mêmes combats. Temps par image : + 0,5 à 0,7 ms environ (9 à 13 ms en 1366 × 768, RTX 2080 Super), même écart en qualité 3. Croiseur : 9° et 13° par seconde au plus. Décor gardé en mémoire : 3,95 % de pixels différents au pire (mêlée de la Capitale), contre 2,65 % avant, seulement à l’instant des éclairs. Vu en 1366 × 768, 1024 × 768, 390 × 844 et 844 × 390. Jamais vu sur un petit PC ni sur un vrai téléphone.

**État** : envoyé sur le site de test le 23/12 avec l’accord de Preda (« Envoie sur le test »), avec D1701 à D1709. Rien en production. Aspect à valider par Preda.

## D1706 — Replay 3D : la fleur de lys et le gothique français futuriste (23/12/2026)

> Le style gothique est abandonné (« le style ne me conviens pas », 23/12) et remplacé par D1708. La fleur de lys reste.

**Demande de Preda** : « met une fleurs de lys plutot qu'une courronne, c'est le symbole de preda, et essaye une esteticité gothique française mais toujours en restant dans le domaine scifi / futuriste. »

- **Emblème** : la fleur de lys remplace la couronne partout dans le replay (Marines, véhicules, vaisseaux, portes, pointes des flèches). Règle générale : tout insigne de la Fondation est une fleur de lys, jamais une couronne.
- **Style** : ogives, flèches, pinacles, arcs-boutants, roses et vitraux, toujours en métal et en lumière. Les vitraux sont de l’énergie : bleu froid, un ambre et un rubis de loin en loin ; ils s’éteignent quand l’ouvrage brûle. Toujours pas de pierre, de créneaux, d’escaliers ni d’or.
- **Marines** : heaume à croix de lumière, écu à fleur de lys sur l’épaulière gauche, sac dorsal en petite chapelle à trois pinacles. **Véhicules** : ogives sur les jupes, échappements en tuyaux d’orgue. **Croiseur** : arcs-boutants entre le pont et la crête, trois flèches inclinées.
- **Colonie** : portail à voussures sous une rose, entre deux flèches ; arcs-boutants autour du dôme ; combles aigus sur une partie des logements ; pylônes du bouclier en lanternes.
- **Métropole** : chaque tour finit en flèche ou en pinacles ; quatre portails ; trois flèches maîtresses étayées d’arcs-boutants.
- **Capitale** : une façade de cathédrale (deux tours, grande rose, trois portails), une nef à arcs-boutants et vitraux, et une fleur de lys géante au sommet du donjon, à la place des douze pointes de bronze. Le donjon est moins haut, pour tenir sous son bouclier.
- **Autres ouvrages**, par touches : Superviseur (arcs-boutants au pied, hautes baies ; le globe reste), bastion (lys aux portes et sur les pointes, toujours bas), Résidences (une flèche par pile), Arsenal, Usine, Mine, Raffinerie, barrage. Le camp du marché noir n’a pas l’emblème.
- Pièces communes dans `cinema-gothique.js`.

Ne concerne que le replay de combat : ni les scènes animées des bâtiments, ni les sprites de la carte.

## D1707 — Replay 3D : une ville en feu reste lisible (23/12/2026)

La suie noircissait un ouvrage presque d’un bloc et on ne voyait plus son architecture. Elle vient maintenant en plaques et en coulées ; le métal clair et l’emblème restent visibles jusqu’à l’effondrement.

**Mesures** (D1706 et D1707) : 15 scènes contrôlées, au plus 0,1 % des relevés contre un mur. 75 combats au hasard, soit 2 955 vues : 5 plans vides et 2 sujets absents. Temps par image à 0,5 ms près celui de D1705 (Capitale 13,6 contre 13,1 ms, Métropole 11,1 contre 11,0, colonie 9,5 contre 9,4 en 1366 × 768, RTX 2080 Super) ; qualité 3 : 8 à 11 ms. La Métropole demande 0,2 s de plus à préparer. Vu en 1366 × 768, 1024 × 768, 390 × 844 et 844 × 390. Jamais vu sur un petit PC ni sur un vrai téléphone.

**État** : envoyé sur le site de test le 23/12 avec l’accord de Preda (« Envoie sur le test »), avec D1701 à D1709. Rien en production. Aspect à valider par Preda.

## D1708 — Replay 3D : le style d'une base militaire, très proche de StarCraft (23/12/2026)

**Demande de Preda** : « non finalement laisse tomber, je prefere un style tres proche de celui de starcraft ». Remplace le gothique (D1706) et l'essai d'après la planche « Atlantis » de KitBash3D, abandonné avant d'être fini.

- **Règle** : la manière d'une base terrane, avec des modèles originaux. Aucun nom, emblème ni modèle de la marque n'est repris.
- **Vocabulaire commun** : plaques épaisses à pans coupés et boulons, métal usé, membrures sombres, bandes de danger jaune et noir, vérins, ventilateurs, échappements, grilles chaudes, lampes ambre et bleu froid, panneaux à la couleur du camp. L'emblème reste la fleur de lys, en or terni.
- **Colonie** : enceinte et portes blindées, pylônes trapus, dôme à arceaux épais, quartiers en modules industriels.
- **Marines** : casque rond à grande visière dorée, épaulières larges, tuyaux, vérins aux jambes. **Véhicules** : plaques, marques de danger, vitrages dorés. **Croiseur** refait : vaisseau de ligne massif, proue à deux branches.
- **Métropole** : rempart à contreforts, immeubles trapus pris dans des ceintures de blindage, trois tours maîtresses en blindage. **Capitale** : trois gradins blindés, grande halle d'État et ses trois tours, donjon à tête débordante portant quatre fleurs de lys.
- **Superviseur**, **barrage**, **fort**, **mine**, **raffinerie**, **usine**, **résidences**, **arsenal** et **train** : même vocabulaire, par touches. Le camp du marché noir reste sombre et sans emblème.
- Pièces communes dans `cinema-blindage.js` (`cinema-gothique.js` supprimé). La suie en plaques de D1707 est gardée.

**Mesures** : modèles contrôlés sans erreur ; 12 scènes, au plus 0,1 % des relevés contre un mur. 75 combats au hasard, 3 047 vues : 11 plans vides et 7 sujets absents, contre 13 et 4 avec l'ancienne version sur les mêmes combats. Décor gardé en mémoire : 2,89 % de pixels différents au pire. Temps par image (image figée, mêmes plans, RTX 2080 Super, 1366 × 768) : de − 1,0 à + 1,3 ms selon la scène par rapport à D1705. Vu en 1366 × 768, 1024 × 768, 390 × 844 et 844 × 390. Jamais vu sur un petit PC ni sur un vrai téléphone.

**Outil** : `cadence.mjs` montre maintenant les mêmes plans d'une version à l'autre et donne le temps d'une image figée ; les moyennes seules changeaient trop quand la machine est occupée.

**Défaut connu, déjà là avant** : quand deux croiseurs attaquent un train, un plan tournant montre parfois un cadre vide.

**État** : envoyé sur le site de test le 23/12 avec l’accord de Preda (« Envoie sur le test »), avec D1701 à D1709. Rien en production. Aspect à valider par Preda.

## D1709 — Replay 3D : coupole, bouclier du Superviseur, usine, emblèmes discrets, comparaison de la colonie (23/12/2026)

**Demandes de Preda** : « c'est pas digne d'un jeu triple A, la coupole es aussi a ameliorer. le bouclier du superviseur doit etre different, vue que le batiment es tres haut. l'usine fait tres clicher il faut du realisme et de la coherence » ; « les emblemes sont un peut trop mis en avant il faut que sa reste discret et elegant » ; « il faudra faire un comparatif entre la colonnie avant retouche et la nouvelle ».

- **Bouclier du Superviseur** : une ogive qui enveloppe toute la tour, en trois étages séparés par un cerceau de lumière. Impacts, usure, rupture, tirs et vols suivent cette forme. Les autres ouvrages gardent le dôme.
- **Emblèmes** : de petites pastilles d'acier (une par ouvrage, deux à la porte de la colonie), fleur de lys en bronze patiné, à peine en relief ; plus de grandes fleurs ni de panneaux bleus derrière elles.
- **Usine de munitions** refaite dans l'ordre de la fabrication : barres d'acier sous portique, forge et son filtre, passerelle, usinage et quais, mur pare-souffle, trois cellules de chargement isolées, deux magasins enterrés. Autour : cuves en rétention, transformateur, nappe de tuyaux, réserve d'incendie.
- **Coupole de la colonie** refaite : verre à facettes sur un réseau de barres, cinq grands arcs blindés jusqu'à une couronne de ventilation, volets d'acier, chemin de ronde. Dessous, un parc éclairé avec allées, étang et logements. Les carreaux se brisent un à un.
- **Colonie, tous bâtiments** : armure plus claire, plaques droites à joints fins, rythme régulier sur le mur, bien moins de bandes jaunes et noires et de néons. Capitale et Métropole : bandes de danger retirées, sauf à la porte de la Métropole.
- **Défaut corrigé** : le talus au pied des murs soulevait toute la cour ; le terrain bosselé perçait les dalles et enterrait les véhicules, dans toutes les infrastructures.
- **Matières ajoutées** : bardage, bitume, hangar ouvert avec profondeur, lampes à diodes.
- **Petites machines** : en qualité 3 et 4, le verre de la coupole est presque plein.

**Comparaison** : colonie d'avant le 23/12 (d42fb5f8) et nouvelle, mêmes angles, même lumière, sans bouclier. Avis donné à Preda : la nouvelle est meilleure aux distances du combat ; vue d'en haut, l'ancienne montre mieux son parc. Le choix revient à Preda.

**Mesures** : modèles contrôlés sans erreur. 10 scènes, au plus 0,1 % des relevés contre un mur. 75 combats au hasard, 3 047 vues : 13 plans vides et 6 sujets absents (D1708 : 11 et 7). Décor gardé en mémoire : 1,83 % de pixels différents au pire, sur 3 scènes. Temps par image, 1366 × 768, RTX 2080 Super : colonie 9,1 à 9,4 ms contre 9,0 à 9,2 ; usine 6,2 à 7,5 ms contre 5,8 à 7,5, sauf une mesure isolée à 13,1 ms, non reproduite. Vu en 1366 × 768, 1024 × 768, 390 × 844 et 844 × 390. Jamais vu sur un petit PC ni sur un vrai téléphone.

**Outil** : `photo.mjs` accepte `SITE=` (une autre version du jeu) et `NU=1` (sans bouclier).

**État** : envoyé sur le site de test le 23/12 avec l’accord de Preda (« Envoie sur le test »), avec D1701 à D1709. Rien en production. Aspect à valider par Preda.

## D1710 — Replay 3D : allègement, bouclier du Superviseur en contour, colonies selon la ligue (23/12/2026)

**Demande de Preda** : « il faudrai que tu optimsie le poids […] pouvoir optimiser les scenes les models 3d etc pour que le chargement puisse ce faire sur de petite config. pour le bouclier du superviseur ne fait pas un dome total, juste une protection pour son contour. les colonnie doivent avoir un style qui permet de savoir si c'est une base affilié au ne league ou non comme pour le model original qu'on avait travailler ».

### Poids et chargement
- **Modèles** : nouveau rangement (`outils/modeles3d/compact.mjs`, lu par `cinema-lecture.js`) : chaque modèle est en deux fichiers, la forme légère et ses gestes d'abord, la forme fine ensuite. Les fichiers `.bin` sont maintenant compressés à la construction (ils partaient bruts).
- **Images** (sol, feu, fumée) : une petite version d'abord, la grande après la première image ; les qualités 3 et 4 ne prennent que la petite. Feu et sol réencodés.
- **Bâtiments** : même dessin, calculé environ deux fois plus vite (pièces répétées gardées en mémoire). En qualité 3 et 4 : un cinquième à près de la moitié de triangles en moins selon la scène.
- **Programmes de la carte graphique** : découpés par famille de matières, seulement ceux de la scène, compilés ensemble ; version plus simple des ombres et des lumières en qualité 3 et 4.
- La scène démarre dès que la forme légère est là ; la forme fine arrive pendant l'ouverture.

**Téléchargement** (Mo reçus par scène, avant → qualité 0 → qualité 4) :

| Scène | Avant | Qualité 0 (avant la 1re image) | Qualité 4 |
|---|---|---|---|
| Couvée | 17,4 | 7,4 (4,5) | 2,6 |
| Assaut général | 12,6 | 6,4 (3,2) | 2,2 |
| Colonie (base) | 10,6 | 5,6 (2,4) | 1,9 |
| Logements | 10,6 | 5,6 (2,4) | 1,9 |
| Unités | 10,4 | 5,1 (2,4) | 1,8 |
| Métropole | 10,0 | 4,9 (2,3) | 1,8 |
| Assaut aérien | 9,3 | 4,7 (2,1) | 1,7 |
| Mine, Capitale, barrage, raid, blindés | 8,0 à 8,1 | 4,7 (1,5) | 1,5 |
| Raffinerie, arsenal | 7,5 | 4,1 (1,4) | 1,4 |
| Bastion, fort, usine, Superviseur, flottes, train | 7,3 | 3,9 (1,3) | 1,3 |
| **Moyenne des 20 scènes** | **9,0** | **4,7** | **1,6** |

**Première image, petit PC simulé, qualité 4** (première visite, rien en mémoire, avant puis après mesurés à la suite) : raid 31,9 → 12,0 s ; colonie 35,0 → 11,6 s ; Superviseur 18,8 → 14,8 s ; Capitale 50,3 → 12,2 s ; Couvée 40,0 → 15,0 s. La machine était très occupée par d'autres programmes : retenir le rapport (environ trois fois moins, un peu plus d'un quart pour le Superviseur), pas les secondes. Plus tôt dans la journée, machine calme, raid : 19,7 → 8,2 s (qualité 3).

**Triangles, qualité 4, 1re image** : raid 4,0 → 2,5 millions ; Capitale 4,7 → 2,6 ; colonie 2,8 → 2,2. **Temps d'une image** (raid, qualité 4, versions alternées) : 17,1 contre 16,7 ms, puis 7,0 contre 6,9 ms : pareil, le gain est au chargement.

- **À l'œil** : mêmes plans, même hasard, avant et après : pas de différence visible en qualité 0 ; en qualité 4, même rendu qu'avant.
- **Pas gagné** : la mémoire vidéo de la qualité 0 (450 à 490 Mo) ne change pas ; en qualité 4, elle passe de 240–274 Mo à 100–123 Mo.
- **Jamais essayé** sur un vrai petit PC ni sur un vrai téléphone : le petit PC est simulé (processeur quatre fois plus lent, 10 Mb/s), avec la carte graphique du PC d'essai.

### Bouclier du Superviseur
- Deux essais, montrés à Preda : (1) une paroi collée à la silhouette ; (2) une **enceinte autour du socle, ouverte en haut**, la tour dépasse. **Preda a choisi l'essai 2 le 23/12 (« Enceinte ouverte », Q-K347)** ; l'essai 1 est retiré du code.
- Le haut de l'enceinte s'éteint cellule par cellule. Impacts, usure (bleu, lilas, rouge), rupture, tirs et vols suivent cette forme. Les autres ouvrages gardent leur dôme.

### Colonies selon la ligue
- Comme le modèle d'origine : un seul bâtiment, la lumière porte la couleur (sphères et bandes des pylônes, toits des hangars, filet sur le mur, quelques plaques). Blanc : sans ligue ; Raider rouge ; Trader bleu ; Worker jaune ; Support vert ; **Logistic violet** (absent du modèle d'origine, couleur du jeu).
- **Base d'un autre joueur** : on ne connaît pas sa ligue (D700), ses lampes sont éteintes. S'il est de ta ligue, elles portent ta couleur.
- Branché sur le vrai jeu : `ligue` dans les données du replay (`combat.svelte.ts`). Table `LIGUES` dans `cinema-bataille.js`. Essai : `#essai=A.gru.12-s.colonie-e.raider`.

**Contrôles** : 27 modèles valides ; 13 scènes, au plus 0,1 % des relevés contre un mur ; 26 combats au hasard, 1 088 vues : 3 plans vides, 2 sujets absents ; décor gardé en mémoire : 2,95 % de pixels différents au pire sur 10 scènes en qualité 0 (usine), 1,65 % sur 4 scènes en qualité 4 ; vérification du client sans erreur et construction réussie dans une copie à part. Vu en 1366 × 768, 1024 × 768, 390 × 844 et 844 × 390.

**Outils** : `poids.mjs` (octets, temps, mémoire, triangles par scène ; `LENT=1` simule un petit PC), `compact.mjs`, `programmes.mjs` ; `photo.mjs` accepte `GRAINE=1` (même hasard d'une version à l'autre). Après une nouvelle sculpture, `modeles3d.mjs` écrit directement le nouveau rangement.

**Ancien replay** (repli sans 3D : `replay.html`, `replay.js` et ses images, 11,6 Mo sur le serveur) : gardé. Il n'est téléchargé que par les appareils sans 3D.

**État** : envoyé sur le site de test le 23/12 avec l'accord de Preda (« Envoie sur le test », pour D1710 seulement). Rien en production. Aspect à valider par Preda, et chargement à essayer sur un vrai petit PC et un vrai téléphone.

## D1711 — Replay 3D : la terre garde la bataille (23/12/2026)

**Demande de Preda** : « Sol de la bataille », en réponse à la suite proposée (cratères, traces, débris et reliefs autour des combats, sans réalourdir le replay).

### Ce qui change à l'écran
- **De vrais cratères** : chaque impact creuse le sol, avec son bourrelet, sa terre retournée en gerbes, sa suie dans le creux, son ombre et quelques braises brèves. Ils restent jusqu'à la fin du combat. Avant, seules les 24 dernières brûlures se voyaient, à plat.
- **Tout suit le relief** : engins, créatures, épaves et débris. Un engin enjambe un petit trou et ne pique pas du nez dans un grand (pente adoucie au-delà d'environ 22°). Plusieurs impacts au même endroit élargissent le trou sans jamais le percer.
- **Ce qui reste au sol** : pierres sorties de terre et débris (220 au plus, 90 en qualités 3 et 4 ; le plus ancien cède sa place). L'herbe brûle au bord des trous et disparaît dedans.
- **Un lieu déjà vécu** : vieux cratères comblés, ornières vers la porte ou à travers le champ, dalles de roche affleurantes, rochers cassés en blocs, cailloux par traînées au lieu d'un semis régulier.
- Corrigé au passage : des taches à bord droit dans le motif du sol (défaut antérieur) et l'anneau de choc à facettes dures.
- **Exceptions voulues** : pas de trou sous une structure, sur le mucus, dans l'eau ni sous la voie du train.

### Comment
- `cinema-terrain.js` (nouveau) : une seule image (1344 × 840, 768 × 480 en qualités 3 et 4) où chaque impact est ajouté une fois ; le sol la lit en un point. Le même profil existe en calcul (`Crateres.h`) : **les deux doivent rester identiques**.
- Les pierres des cratères ont leur propre tirage au sort : le sol ne change pas le déroulement tiré au sort du combat.

### Ce que cela coûte (mêmes vues, avant puis après)
- **Carte graphique** : 4,3 puis 4,4 ms sur la colonie, 9,2 puis 9,4 ms sur les chars. **Calcul** : 2,6 puis 3,3 ms sur la colonie, 7,1 ms des deux côtés sur les chars.
- **Téléchargement inchangé** : 4,7 Mo en qualité 0, 1,5 Mo en qualité 4 (raid). **Mémoire vidéo** : environ 3 Mo de plus en qualité 4.
- **Première image du petit PC simulé** (raid, qualité 4) : 7,9 puis 7,8 s, mesurées l'une après l'autre.

**Contrôles** : 13 combats au hasard, 549 vues : 3 plans vides, autant qu'avant sur les mêmes combats ; 15 scènes, au plus 0,2 % des relevés contre un mur (3 sur 1 219, un char de l'arsenal, 0,8 m ; 0 avant) ; décor gardé en mémoire : 1,77 % de pixels différents au pire ; 27 modèles valides ; vérification du client sans erreur et construction réussie dans une copie à part. Vu en 1366 × 768, 1024 × 768, 390 × 844 et 844 × 390, dans les qualités 0 à 4 et sur les quatre lieux.

**Reste** : un sol très battu devant une colonie garde de larges taches sombres ; en qualité 4, les reliefs se lisent moins (repris dans D1712).

**État** : envoyé sur le site de test le 23/12 avec D1712. Rien en production. Aspect à valider par Preda.

## D1712 — Replay 3D : retouches du sol de la bataille (23/12/2026)

**Demande de Preda** : « À retoucher d'abord », avant tout envoi de D1711, sans préciser quoi. Claude a repris les trois défauts signalés en livrant D1711, puis deux autres vus en contrôlant.

### Ce qui change à l'écran
- **Taches sombres autour des colonies** : le noir ne reste qu'au fond des trous ; autour, la terre est brunie et garde son grain. Les brûlures sont un peu moins larges, leurs bords plus naturels.
- **Creux en qualité basse (3 et 4)** : ombre du fond, pente et bord clair renforcés, dans ces deux qualités seulement.
- **Char contre un mur à l'arsenal** : c'était l'arrière du char qui recule. La place derrière et devant compte maintenant ; 0 relevé sur 1 219 (3 avant).
- **Grand carré sombre au milieu du champ** : défaut ancien du motif du sol, nul au point zéro.
- **Petit rectangle sous les débris retombés** : ils laissaient une marque de chenille ; c'est maintenant une empreinte ronde à bord fondu.

### Ce que cela coûte
Rien de mesurable : ancien et nouveau programme du sol peints tour à tour dans la même page, 12 vues, sol repeint à chaque image. Colonie en qualité 0 : 7,0 à 9,2 ms contre 7,3 à 9,3 avant. Chars en qualité 4 : 7,3 à 8,0 ms contre 7,2 à 8,0.

**Contrôles** : 13 combats au hasard, 549 vues, 3 plans vides (inchangé) ; au plus 0,1 % des relevés contre un mur ; décor gardé en mémoire : 1,81 % de pixels différents au pire ; 30 programmes sur 30 ; construction réussie dans une copie à part. Vu en 1366 × 768, 1024 × 768, 390 × 844 et 844 × 390, dans les qualités 0 à 4.

**Reste** : en qualité 4, l'image garde de gros carrés sur les engins (non choisi par Preda pour l'instant). À la métropole, 3 relevés sur 2 441 montrent un grouillant contre un mur.

**État** : envoyé sur le site de test le 23/12 avec D1711 et l'accord de Preda (« Envoie sur le test », pour ces deux décisions seulement). Rien en production. Aspect à valider par Preda.

## D1713 — Replay 3D : la mise en scène (23/12/2026)

**Demande de Preda** : « fait d'abord la mise en scene puis on fera l'image nette ». L'idée proposée : mieux raconter l'attaque (l'arrivée, le moment où le bouclier cède, une vraie image de fin) et corriger les rares plans presque vides.

### Ce qui change à l'écran
- **L'arrivée** : le film s'ouvre sur les assaillants, de face, qui marchent vers la caméra ; puis leur but par-dessus leur épaule. Dans un duel, les deux camps se répondent, l'un puis l'autre. Avant, les trois premiers plans montraient presque la même vue lointaine.
- **Le bouclier cède** : le combat est déjà calculé, le film sait donc quand cela arrive. Il montre l'assaut juste avant, coupe à l'instant de la rupture sur un cadre fait pour elle, du côté de ceux qui frappent, puis la ruée.
- **La chute** : un plan de l'assaut juste avant, puis l'ouvrage qui s'effondre.
- **La fin** : les vainqueurs devant la ruine ; si l'ouvrage a tenu, il est debout derrière ce qui reste de l'assaut ; dans un duel, le camp qui l'emporte ; pour un train abattu, son épave. Avant, le même cadre lointain restait immobile.
- **Entre les deux** : un nouveau cadre dans le dos de ceux qui frappent ; moins de vues entières de l'ouvrage à la suite ; plus de rafales de coupes d'une seconde (jusqu'à neuf de suite pendant un raid) ; un plan caché par la fumée, par une butte ou par l'eau n'est plus choisi.
- **Le résultat** s'affiche 3 secondes après le début de la dernière image. « Passer » y mène plus vite, sans ralenti.

La caméra reste posée, jamais au ras du sol. Pendant l'arrivée, l'assaut avant la rupture et la dernière image, l'image avance de 4 à 6 % : c'est l'image déjà peinte qui est agrandie, rien n'est redessiné. Rien de tel dans les qualités 3 et 4.

### Comment c'est fait
- `montage()` (`cinema.js`) pose d'abord les instants qui comptent (fin, chute ou brèche, rupture, arrivée), puis `grille()` remplit les vides. `realise()` choisit le meilleur cadre dans la liste de chaque instant.
- Cadres ajoutés : `face`, `assaut`, `rupture`, `conquete`, `depouille`, `epave`. `fumees()` mesure la part de l'image cachée par la fumée.
- La silhouette des toits d'une colonie se calcule au chargement : l'arrêt le plus long à une coupe passe de 257 à 90 ms (PC de travail, trois scènes, deux mesures).
- Nouvel outil : `outils/modeles3d/film.mjs`, une image par plan, dans l'ordre du film.

**Contrôles** : 18 scènes vues plan par plan ; 13 combats au hasard, 549 vues : 0 plan vide (3 avant) ; 13 autres combats, 529 vues : 1 ; décor gardé en mémoire : 2,7 % de pixels différents au pire (la lueur de la Couvée, qui bat) ; au plus 0,1 % des relevés contre un mur (métropole, inchangé) ; 30 programmes sur 30. Vu en format large, 4:3, téléphone debout et couché.

**Reste** : dans un combat où il ne reste presque personne, un plan peut encore finir vide (1 sur 529).

**État** : enregistré en local. Pas envoyé : tout nouvel envoi sur le site de test demande l'accord de Preda. Aspect à valider par Preda.

## D1714 — Supprimer son compte depuis les Réglages (23/12/2026)

**Demande de Preda** : « oui fait le », à la proposition de coder la suppression de compte dans les Réglages, sans rien mettre en ligne. Les boutiques d'Apple et de Google l'exigent ; elle sert aussi pour le RGPD.

### Ce que voit le joueur
- **Où** : en bas des Réglages, au téléphone comme sur PC. Pendant la prise en main, où les Réglages sont cachés : dans le menu du compte.
- **Comment** : « Supprimer mon compte », puis son mot de passe et « Supprimer pour toujours ».
- **Effet** : immédiat, sans délai pour revenir en arrière. Un mail le confirme. L'adresse et le pseudo redeviennent libres.

### Ce qui s'efface
Le compte, ses sessions sur tous les appareils, sa base, ses messages du tchat, ses votes, ses dons, ses places dans les classements. Son nom quitte aussi les nouvelles, les opérations de la semaine et l'historique des colis. Sur l'appareil : le bloc-note et les réglages gardés par le jeu.

### Ce qui reste, pour ne léser personne (choix de Claude)
- **Flottes** : celle qui le raidait est de retour à son escale ; celle qui le couvrait, ou poursuivait un pillard dans l'un de ses raids ou l'une de ses attaques contre l'État, est libre. Ses attaques en route contre l'État s'annulent ; une salve tirée sur sa base se perd et rend son emplacement. Les combats dont l'heure est venue se jouent d'abord.
- **Fret** : un envoi qui lui était adressé revient à son expéditeur ; un envoi à lui déjà pris arrive quand même.
- **Prêts** : le prêteur garde ce qui était remboursé ; l'assurance (D1447) couvre le reste au bout de 7 jours, comme pour une colonie abandonnée. Tout de suite, deux comptes complices videraient le Trésor.
- **Planète** : ses convois arrivent aux bastions, les coups déjà portés aux Superviseurs comptent toujours, les hordes en marche vers lui rentrent à leur couvée, les drapeaux qu'il avait pris rentrent chez leurs colons.
- **Journaux des autres colons** : ils gardent son nom dans leurs 50 derniers messages, qui s'effacent d'eux-mêmes.

### Comment c'est fait
- `suppression.rs`, `POST /api/compte/supprimer` : tout dans une seule transaction, 5 essais de mot de passe par 10 minutes ; à refaire (3 fois au plus) si un raid part au même instant.
- Migration **0095** (0089 à l'origine) : les registres figés (colis, pillages, interceptions) refusaient toute modification, donc aussi d'oublier un joueur : la base aurait refusé de supprimer quiconque avait pillé un train. Ils l'acceptent maintenant pendant une suppression, et seulement là.
- Toute nouvelle table liée à un joueur doit dire ce qu'elle devient à son départ, et toute nouvelle flotte engagée chez un autre doit lui être rendue (`suppression.rs`).

**Reste** : pendant le prologue (avant que la base existe), aucun écran ne le propose encore ; le serveur, lui, l'accepte.

Pour une sortie en boutique, il faudra aussi une page de confidentialité : le jeu n'en a pas.

### Corrigé au passage
- PC : le menu du compte dépassait déjà le bas de l'écran, Réglages ouverts ; il défile. Les Réglages du Smartphone défilent aussi.
- Rapport du Gouvernement : il compte toujours les livraisons d'un joueur parti.

**Contrôles** : 82 tests de parcours du serveur (dont quatre nouveaux), 162 tests internes du serveur, contrôle du client. Vu à l'écran en 1366 × 768, 1024 × 768 et téléphone, dans le Smartphone et pendant la prise en main ; un compte d'essai supprimé pour de vrai sur une copie locale. Le mail a été vu dans le journal, pas dans une boîte aux lettres.

**Réunie avec la version actuelle le 24/12** : elle tient compte des attaques interceptables (D1827), des opérations de la semaine (D1829) et des missiles en vol (D1844), arrivés depuis. Un essai de plus : un joueur part pendant que son attaque est poursuivie et qu'une salve vole vers lui. Contrôles refaits : 100 parcours, 182 essais du serveur, 1 245 du moteur, vue à l'écran aux trois tailles, un compte d'essai supprimé pour de vrai en local.

**État** : envoyée sur `main` (site de test) le 24/12 avec l’accord de Preda (« Envoie sur le test », pour cet envoi seulement), branche `finitions` (dossier `code-badges`). L'ancienne branche `suppression-compte` (dossier `code-compte`) ne sert plus.


## D1715 — Replay 3D : une image nette en qualité basse (23/12/2026)

**Demande de Preda** : « fait d'abord la mise en scene puis on fera l'image nette ». Dans les deux qualités les plus basses (petits PC, téléphones), les chars et les unités avaient des contours en gros carrés et des éclats blancs qui grésillaient.

### Ce qui change à l'écran
- **Contours lisses** sur les engins, les créatures, les bâtiments, les herbes et l'horizon.
- **Plus d'éclats blancs** : un reflet très brillant ne déborde plus sur ses voisins.
- **Couleurs et volumes proches de la haute qualité** : les creux d'ombre, absents jusque-là en qualité basse, sont de retour.
- **Les hautes qualités ne changent pas** : 0 pixel différent sur l'image comparée.

### Comment c'est fait (qualités 3 et 4 seulement)
- La lumière est rangée serrée pendant le lissage des bords (`serre`, `ouvre`), à deux points par pixel.
- Un court passage (`lisse`) efface les marches que la poussière et les ombres remettent ensuite.
- L'image est agrandie par une courbe, et non plus en droite ligne (`grand`).
- En échange : ni frange de couleur sur les bords de l'image, ni lecture de la profondeur à la fin, des rayons de soleil en huit pas au lieu de vingt-deux, des halos en quatre étages au lieu de six.

### Ce que cela coûte
Ancien et nouveau moteur côte à côte, même vue, temps de la seule carte graphique, en 1366 × 768 : 0,1 à 0,2 ms de plus par image, soit 3 à 9 %. En très grande image, l'écart disparaît. Téléchargement et chargement inchangés.

**Contrôles** : 30 programmes sur 30 ; décor gardé en mémoire : 4,3 % de pixels différents au pire en qualité 4 (la lueur de la Couvée, qui bat) ; blindés, déferlante, métropole, usine, barrage et Couvée vus en qualité 4.

**Reste** : les très petits détails (numéro sur le flanc d'un char) restent illisibles en qualité basse, l'image étant peinte à la moitié de sa taille. À essayer sur un vrai petit PC et un vrai téléphone.

**État** : enregistré en local. Pas envoyé : tout nouvel envoi sur le site de test demande l'accord de Preda. Aspect à valider par Preda.

## D1716 — Replay 3D : les missiles des Raiders et leurs contre-mesures (23/12/2026)

**Demande de Preda** : « il faudra aussi prendre en compte les missiles d'attaque des raider, et les missile contre mesur (destiner a arreter les missiles) que peuvent lancer les raider avec le batiment lancemissile de leur colonnie », puis « parfois il peut y avoir qu'une vague de missile contre la colonnie, parfois les contre mesur peuvent louper l'interception d'un missile ».

**Règles du jeu** : inchangées (D982, D1339). Le replay montre ce que le moteur a déjà décidé, missile par missile : arrêté par une contre-mesure, passé malgré elle, ou passé sans que rien ne s'y oppose.

**Ce qu'on voit** :
- Un acte des missiles avant l'assaut, puisque le jeu les fait partir tous ensemble avant le premier échange de tirs. Les troupes tiennent leurs postes en attendant.
- Quatre plans fixes : ceux qui tirent, la colonie qui riposte, la rencontre en plein ciel, puis les impacts. Un plan sans objet est sauté.
- Interception réussie : le missile explose en l'air, ses morceaux retombent en fumant. Interception ratée : la contre-mesure le frôle et se détruit plus loin, il continue et frappe.
- Impact sur le bouclier (qui peut céder), sur un toit, ou sur l'unité visée.
- Les véhicules qui tirent portent une rampe ; les appareils ont leurs missiles sous la voilure.
- **Le Lance-missiles de la colonie** : deux rampes à trois missiles, un coffre de neuf contre-mesures, un radar de tir et un magasin blindé, dans la cour, du côté de l'assaillant. Il prend la place de l'entrepôt, qui passe à celle de la fonderie. On le voit sur ta colonie si tu l'as construit ; sur celle d'un autre, seulement s'il a tiré.
- **Vague de missiles seule** : film à part d'une dizaine de secondes. Les missiles nous dépassent en plein ciel et plongent vers la colonie ; puis la riposte, la rencontre et les impacts. Le bilan compte les missiles tirés, arrêtés et passés.
- Deux scènes d'essai : « Missiles et contre-mesures » et « Vague de missiles ». « Au hasard » tire aussi des missiles, environ une fois sur trois.

**Choix de Claude** : 24 missiles à l'écran au plus (14 en qualité basse) ; au-delà, chacun en vaut plusieurs. Les rampes ne montrent que les missiles qui vont partir.

**À savoir** : dans les règles actuelles, le Lance-missiles de la colonie ne se charge que contre une horde (`combat.rs`), pas pendant le raid d'un autre joueur (`raids.rs`). Une horde ne tirant pas de missiles, les contre-mesures de la colonie ne servent donc jamais en combat ; seules celles des véhicules servent. La vague seule n'existe pas encore dans cette version : c'est la frappe de la branche Raider (D1804). Le replay est prêt pour les deux cas.

**Contrôles** : combats sans missile identiques au point près ; 39 combats joués en entier sans erreur, dont 13 de missiles écrits exprès ; personne dans les murs ; décor gardé en mémoire : 1,6 % de pixels différents au pire ; un plan de missiles ne coûte pas plus qu'un autre (qualité basse, 1366 × 768) ; vu en 1366 × 768, 1024 × 768 et téléphone 390 × 844 ; « Passer » marche ; données au format du jeu essayées pour un raid et pour une vague ; svelte-check sans erreur, construction du client passée.

**Reste** : essai sur un vrai petit PC et un vrai téléphone.

**État** : enregistré en local. Pas envoyé : tout nouvel envoi sur le site de test demande l'accord de Preda. Aspect à valider par Preda.

## D1717 — Replay 3D : les contre-mesures partent du Périmètre (23/12/2026)

**Demande de Preda** : « les raider auront des missiles de differente generation (on va ce contenté de gen.1 et gen.2 pour l'instant) pas besoin de leur faire un look different pour le replay. et les missile contre mesur vont disparaitre du lance missile. on va ajouté un systeme contre mesur dans les perimetre qui sera semblable au bouclier (en terme de presentation dans l'interface), et qui doit etre ravitailler avec des missile contre mesur pour fonctionner. ils ce declencheront quand des missiles de raider attaqueront. »

**Partage** : les règles et l'écran du Périmètre se codent dans une autre conversation (D1816 à D1818, `code-raider`). Ici, seulement ce que montre le replay.

**Ce qui change dans le replay** (remplace, dans D1716, le coffre de contre-mesures du Lance-missiles) :
- **Lance-missiles de la colonie** : trois rampes de trois missiles d'assaut, le radar de tir et le magasin blindé. Plus de coffre de contre-mesures.
- **Batteries de contre-mesures** : six, sur le chemin de ronde, entre les pylônes du bouclier et les tourelles. Au repos, elles sont couchées vers l'extérieur ; à l'alerte, elles se redressent et se tournent vers les missiles, puis tirent. Les deux qui encadrent la porte tirent d'abord ; une batterie vide passe la main à la suivante.
- Elles existent sur toute colonie équipée, quelle que soit sa ligue, avec ou sans Lance-missiles.
- Le plan de la riposte est filmé depuis le mur, au niveau de la batterie qui tire.
- **Générations** : même missile à l'écran pour les Gen I et II, comme demandé.
- « Au hasard » ne donne plus de contre-mesures qu'aux colonies.

**Pour brancher les règles** : `contremesures: true` dans les données du replay montre les batteries même si rien n'est tiré (l'équivalent de `contremesures::pret`). Sans ce champ, elles se montrent dès qu'une contre-mesure part de la base (`contremesure` d'un tir = l'unité `bat`). Un combat d'avant, où un véhicule lançait encore sa contre-mesure, se rejoue toujours.

**Contrôles** : combat sans missile identique octet pour octet ; 19 combats joués en entier, dont 7 de missiles écrits exprès, sans erreur (2 vues vides et 3 plans sans leur sujet, défauts déjà connus) ; personne dans les murs ; décor gardé en mémoire : 0,91 % de pixels différents au pire ; coût des batteries de l'ordre d'une milliseconde par image au plus, à la même caméra ; vu en 1366 × 768, 1024 × 768 et téléphone 390 × 844 ; svelte-check sans erreur.

**Véhicules** (réponse de Preda, 23/12 : « oui les vehicules raiders n'auront plus de contre mesures ») : plus aucune contre-mesure sur les véhicules. C'était déjà le cas en jeu : ils n'ont plus de Lance-missiles du tout depuis D1327 (20/12) ; seul le code restait. L'« À savoir » de D1716 (« seules celles des véhicules servent ») était donc faux.

**Qui tire des missiles aujourd'hui** (lu dans `code-raider`) : le Lance-missiles d'une colonie, contre une horde qui l'attaque, contre une couvée, ou contre la colonie d'un autre (D1804). Les véhicules n'en tirent pas : dans le replay, l'assaut dont les véhicules tirent des missiles (scène « Missiles et contre-mesures ») ne vient d'aucune règle actuelle.

**Bâtiments de l'État** (question de Preda, 23/12) : aucune contre-mesure dans les règles, et aucun missile ne peut les viser. Le replay sait les faire riposter, mais depuis leur toit, sans batterie visible. **Tranché le 23/12 : voir D1718.**

**Reste** : brancher `contremesures` quand les règles seront réunies ; essai sur un vrai petit PC et un vrai téléphone.

**État** : enregistré en local. Pas envoyé : tout nouvel envoi sur le site de test demande l'accord de Preda. Aspect à valider par Preda.

## D1718 — Replay 3D : contre-mesures sur les ouvrages de l'État, tir selon le type d'attaque (23/12/2026)

**Demandes de Preda** (23/12) :
1. « "en donner aux bastions, aux Superviseurs, à la Métropole et à la Capitale, et laisser les mines, raffineries, usines, résidences et barrages sans protection. Les Raiders auraient ainsi des cibles faciles et des cibles difficiles." ok »
2. Puis : « le barrage pourra aussi avoir des contre mesur » (corrige la première pour le barrage).
3. « pas besoin de design different pour des gen differente (meme modele de tourelle pour toute gens, seul type d'attaque qui varie) »

Remplace, dans D1717, le paragraphe « Bâtiments de l'État » (« À trancher par Preda »).

**Qui a des contre-mesures**

| Ouvrage | Batteries | Où |
|---|---|---|
| Colonie (D1717) | 6 | sur le mur du Périmètre |
| Bastion | 3 | sur les courtines, à la place de trois petites tourelles |
| Superviseur | 6 | derrière le parapet, entre les tourelles |
| Métropole | 6 | sur les contreforts du rempart |
| Capitale | 6 | au pied du deuxième gradin, de part et d'autre de la voie d'honneur |
| Barrage | 2 | aux deux bouts de la crête, loin du pan qui saute |

Mines, raffineries, usines, résidences : aucune, tout passe. L'Arsenal et le Repaire du marché noir n'ont pas été cités : aucune non plus (PROVISOIRE).

**Dans le replay**
- Même batterie que celle de la colonie, à l'échelle de chaque ouvrage ; un socle la porte là où le sol n'est pas plat (Métropole, Capitale). Même déroulé : elle se redresse à l'alerte, se tourne vers les missiles, tire, et une batterie vide passe la main.
- Une salve seule, sans assaut, marche aussi contre ces ouvrages. Nouvelle scène d'essai : « Salve sur un bastion ».
- Sans contre-mesures, l'ouvrage garde toutes ses tourelles et son combat ne change pas.

**Tourelles : un seul modèle, un tir par type d'attaque**
- Le modèle était déjà le même pour toutes les générations ; il le reste, comme pour les missiles et les batteries. Ce qui manquait : toutes tiraient le même obus.
- Normale : rafale de mitrailleuse ; Perçante : laser rouge, fin et bref ; Siège : l'obus d'avant ; Magique (UV) : rayon violet, plus long ; Chaos : trois bolides de feu ; Héros : un seul gros trait doré.
- Une tourelle dont le type est connu ne tire plus à travers sa colonie : une autre, qui voit la cible, tire à sa place.

**Pour brancher les règles** (autre conversation) :
- `contremesures: true` vaut maintenant aussi avec `structure` = `fort`, `superviseur`, `metropole`, `capitale` ou `barrage`.
- Chaque tourelle (`{ camp: 'D', type: 'tour' }`) accepte `attaque` : `normale`, `percante`, `siege`, `magique`, `chaos`, `heros`. Sans lui, l'obus. **Le rapport de combat ne garde aujourd'hui que le nombre de tourelles** (`defense.tourelles`, `raid.tourelles`), pas leurs types : tant que les règles ne les donnent pas, le jeu montre l'obus pour toutes.
- Manquent aussi : qu'une salve puisse viser un ouvrage de l'État (`CibleFrappe` ne connaît que les colonies), et une réserve de contre-mesures pour ces ouvrages, que quelqu'un doit remplir.

**Contrôles** : « Essaim contre ta base » et « Bastion », sans contre-mesures ni type, identiques à avant octet pour octet ; 15 combats joués en entier sans erreur (dont 9 écrits exprès ; 2 vues vides et 3 plans sans leur sujet, défauts déjà connus) ; personne dans les murs (salve sur un bastion, assauts d'un Superviseur et d'une Métropole) ; décor gardé en mémoire : 0,27 % de pixels différents au pire ; pas de ralentissement mesuré sur la Capitale ; vu en 1366 × 768, 1024 × 768 (dont qualité basse) et 390 × 844, par les données telles que le jeu les envoie.

**Reste** : les règles ci-dessus ; essai sur un vrai petit PC et un vrai téléphone ; construction complète du client à refaire avant un envoi.

**État** : enregistré en local. Pas envoyé : tout nouvel envoi sur le site de test demande l'accord de Preda. Aspect à valider par Preda.

## D1719 — Replay 3D : bouclier en énergie, un effet par type d'attaque, tirs arrêtés par les murs, bastion redessiné (23/12/2026)

**Demandes de Preda (23/12)**
1. « il y a des laser qui traverse des murs c'est pas realiste. il y a du feu sur une tour qui rend mal. il faut different effet pour chaque type d'attaque les deux tour cote a cote sur le barrage je trouve pas sa super. j'aime pas trop le bouclier hexagonal, je preferai qui soit energetique, qu'on resente bien chaque impacte quand c'est des gros tirs qui font bcp de degat, et au contraire qu'il vassile plus legerement quand c'est des petite frappe. le bouclier doit etre trés soigner. »
2. « les tourelle du bastion sont vraiment trop disproportionner, il faudra retravailler son esteticité »

**Bouclier**
- Plus aucun hexagone (ni plaque de verre, refusée avant) : une membrane d'énergie parcourue de filaments, bleue, puis violette, puis rouge à mesure qu'elle s'use.
- Il répond à la force du tir. Petite frappe : une étincelle, à peine un frisson. Gros tir : éclat, arcs jusqu'aux émetteurs, onde qui traverse tout le bouclier et le déforme.
- La rupture le déchire en lambeaux d'énergie. Le Superviseur garde son enceinte ouverte en haut.

**Tirs et murs**
- Chaque ouvrage a une carte exacte de ses murs et de ses toits (`cinema-murs.js`), calculée au chargement. Un rayon s'arrête au premier mur, au sol ou au bouclier, et l'impact se voit là.
- Une tourelle dont la vue est bouchée passe la main à une autre, ou vise un autre ennemi qu'elle voit ; sinon elle ne tire pas.
- Mesuré sur les vrais triangles des modèles (nouvel outil `outils/modeles3d/tirs.mjs`) : 64 tirs sur 1 806 à travers un mur avant, 0 après.

**Un effet par type d'attaque** (départ, trajet, impact ; complète D1718)

| Type | À l'image |
|---|---|
| Normale | rafale de traçantes courtes, ricochets |
| Perçante | laser fin et bref, à la couleur du camp, métal fondu à l'impact |
| Siège | obus en cloche, traînée de fumée, explosion |
| Magique (UV) | rayons violets enroulés, cible irradiée |
| Chaos | trois boules de feu qui zigzaguent, flammes collées à la cible |
| Héros | lumière qui se rassemble, trait d'or, onde |

- Les véhicules aussi : `unitesReplay` (`client/src/lib/combat.svelte.ts`) donne maintenant le type d'attaque du châssis quand son modèle est connu. Pour les autres et pour les tourelles, le rapport ne le dit pas encore (voir D1718).

**Ouvrages**
- Bastion redessiné : étoile à cinq saillants bas, parapets, tours sur les courtines, deux portes, cour avec blindés et fret, donjon à passerelle vitrée. Il porte la même tourelle que les autres ouvrages, à une taille crédible ; les quatre énormes canons rouges sont retirés.
- Barrage : une tourelle sur chaque tour d'ancrage, une au milieu de la crête. Quand un combat compte plus de tourelles que de places, elles partagent un emplacement au lieu de se serrer, sur tous les ouvrages.
- Feu sur une tour : la torchère brûle d'une petite flamme de brûleur, sans fumée noire ; les incendies prennent sur de vrais toits plats, loin des tours, des mâts et des canons.
- Tourelles et contre-mesures portent les couleurs de leur ouvrage.

**Contrôles** : 0 tir à travers un mur sur 2 088 à la dernière passe (colonie, Métropole, Capitale, barrage, mine, raffinerie, résidences et Superviseur vus lors des passes précédentes, 0 aussi) ; aucune unité dans un mur sur les ouvrages ; combats tirés au sort et écrits exprès sans erreur (quelques plans vides ou sans leur sujet, déjà présents avant là où la comparaison a été faite) ; tous les modèles se construisent ; types du client sans erreur ; décor gardé en mémoire : 1,24 % de pixels différents au pire, lueur d'une explosion au sol. Vu en 1366 × 768 (données telles que le jeu les envoie), 1024 × 768 et 390 × 844, et en qualité la plus basse. Vitesse : calcul d'une image 3,6 ms contre 3,9 avant (médiane, bastion) ; au total, pas d'écart net, la machine étant occupée par ailleurs.

**Reste** : essai sur un vrai petit PC et un vrai téléphone ; construction complète du client à refaire avant un envoi.

**État** : enregistré en local. Pas envoyé : tout nouvel envoi sur le site de test demande l'accord de Preda. Aspect du bastion et du bouclier validé par Preda le 23/12 (« Ça me va ») ; le reste (six attaques, barrage, incendies) montré en images le même jour, sans remarque.

## D1720 — Replay 3D réuni avec les Raiders : les salves se rejouent, les tourelles tirent selon leur type (23/12/2026)

**Demande de Preda (23/12)** : « peut on grouper l'envoie avc la converse raider », puis « Réunis et envoie » (accord pour cet envoi sur le site de test : D1713, D1715 à D1720 et D1800 à D1821 ; rien en production).

**Une salve tirée de loin a son replay** (D1804, D1821)
- Elle se montre dès qu'elle est tirée, comme un combat qui vient d'avoir lieu (D606), et se revoit depuis l'Historique et la fiche de la cible. La cible la revoit aussi, depuis son Historique : sa base et ses renforts.
- C'est le film « une vague de missiles seule » (D1716) : colonie, avec son bouclier ou ses véhicules en renfort (six au plus à l'image), ou structure de l'État.
- Le serveur ne garde pas un combat, seulement des comptes. Le nombre de missiles arrêtés, passés malgré une contre-mesure ou venus sans en croiser est donc le vrai ; leur ordre est réparti.
- `IssueFrappe` garde en plus la planète, le bouclier avant la salve et le nombre de véhicules en renfort. Une salve plus ancienne n'a pas de bouton. Pas de « Rapport détaillé » à la fin de ce film : une salve n'en a pas.
- Fichiers : `client/src/lib/salves.ts` (phrase et données), `Historique`, `RaiderColonie`, `RaiderStructure`.

**Les tourelles de la base tirent selon leur type d'attaque** (D1718, D1719)
- `Defense` et `IssueRaid` gardent `attaques` : le type de chaque tourelle qui tire. À court de munitions, elle se tait à l'image aussi. Un combat d'avant garde l'obus pour toutes.
- Restent sans type : les véhicules d'en face, dont le modèle n'est pas connu, et les tourelles des structures de l'État.

**Contre-mesures** : la colonie et les structures les montrent dès que l'une d'elles part, par une salve ou une flotte qui porte des missiles (D1819, D1820).

**Un coup se voit dans la seconde** : le serveur arrondissait l'heure d'arrivée au plus proche ; un missile arrivé dans la seconde moitié d'une seconde ne changeait l'état de la structure qu'à la seconde suivante, donc pas dans la fiche relue juste après le tir. Il garde maintenant la seconde entamée (`infrastructures::coups`, `crues`, `superviseurs::coups`, `resoudre_dus`). Trouvé par l'essai de bout en bout du D1821, qui échouait une fois sur cinq.

## D1721 · 23/12/2026 · Replay 3D : un cratère n'apparaît plus coupé en deux

**D1721 · 23/12/2026** (vu en montrant les scènes d'attaque à Preda) En plan fixe (D1499), le décor est repeint par sixièmes d'image ; un cratère tout neuf apparaissait donc tranche par tranche, avec une coupure nette au sol pendant quelques images. Les six tranches se peignent maintenant dans un second décor, montré une fois complet ; cratères et traces n'y entrent qu'à la première tranche. Le calcul par image ne change pas ; il faut un décor de plus en mémoire vidéo (environ 12 Mo en 1366 × 768). Un cratère se voit au plus douze images après l'explosion, sous la boule de feu.

## D1722 · 23/12/2026 · Replay 3D : les tourelles des ouvrages tirent toutes, et souvent

**Demande de Preda (23/12)** : « la residence a quelques problemes, ces tourelles ne tirent pas souvent, meme probleme avec le superviseur j'ai l impression ».

**Causes** : les tourelles se partageaient les coups du rapport dans leur ordre de construction, donc toujours les mêmes tiraient ; plusieurs, posées bas derrière un mur, ne voyaient personne ; et chacune attendait autant qu'il y en ait trois ou douze.

- **Des affûts plus hauts** : mine, raffinerie, usine, résidences et arsenal portent leurs tourelles sur de vraies tours d'affût (pièce `affut`, `cinema-pieces.js`), qui voient par-dessus le mur. Même modèle de tourelle partout.
- **Chacune son secteur** : une tourelle guette les ennemis qu'elle voit vraiment et tourne vers eux avant de tirer (`guette`, `gardes`, `cinema-bataille.js`).
- **Une cadence par type d'attaque** (`CADENCE`), un peu plus vive quand l'ouvrage a peu de tourelles.
- **Résultat** (`outils/modeles3d/tourelles.mjs`, nouveau) : résidences 5,7 tirs par tourelle et par 10 s (avant 2,1), Superviseur 4,8 (avant 2,4). Une tourelle des résidences, tournée vers l'arrière, tire encore peu.
- Rien ne change au combat : le rapport du serveur décide toujours des coups qui comptent. Tirs contrôlés sur huit ouvrages : 3 sur environ 6 600 traversent encore un mur (deux obus de Ravageur au bastion, une rafale de Faucon au fort).

## D1723 · 23/12/2026 · Replay 3D : Marines, véhicules et vaisseaux redessinés de plus près

**Demande de Preda (23/12)** : « les marines peuent etre largement ameliorer », « peut tu augmenter encore la qualiter des units et vehicules ? »

- **Marines** (`cinema-marine.js`, refait) : armure en plaques courbes superposées sur une ossature sombre (cuissardes, grèves, genouillères, cuirasse, épaulières en lames avec leur rotule, bloc d'énergie), casque à visière dorée panoramique, fusil détaillé. Mêmes gestes, même taille.
- **Véhicules** (`cinema-vehicules.js`) : tôles de blindage posées sur chaque face avec leurs joints, pneus galbés à crampons, garde-boue courbes, phares à lentille.
- **Vaisseaux** : tôles et joints fins sur la Valkyrie, carénages à arêtes et pales sur le Frelon, entrées d'air, caissons d'aile et canon sur le Faucon.
- **Matières** (`cinema-programmes.js`) : ombre cuite dans les creux, arêtes usées, crasse dans les joints, boue en bas, vernis sur la peinture ; lampes en diodes.
- **Petits appareils** : version légère à part. Le Marine y passe de 14 200 à 10 700 triangles, plus léger qu'avant ; de loin, 4 100 à 4 500 partout.
- **Coût** : de près, sur un bon PC, Marine 27 000 triangles (avant 14 200), Char 23 700 (19 700), Fox 26 400 (17 000), Ravageur 36 400 (26 600). Aucun fichier de plus à télécharger : ces modèles sont fabriqués par le code.
- **Aspect validé par Preda le 23/12** (« j'ai vue tes rendue et c'est super »). Reste à faire : essai sur un vrai petit PC et un vrai téléphone.

## D1724 — Replay 3D : bâtiments et unités au niveau d'un grand jeu (24/12/2026)

**Demande de Preda** : « reprend et fonctionne en totalk autonomie je repars me couché. aléliore units et batimentspr que ce soit digne d'un triple A ».

- **La lumière autour des ouvrages** (`cinema-champ.js`, nouveau) : au chargement, on calcule ce que chaque point voit du ciel et ce que les lampes voisines lui envoient. Cours, dessous et ruelles s'assombrissent ; lampes, fours et fenêtres éclairent les murs et le sol autour d'eux. S'éteint avec l'ouvrage.
- **Les tôles** (`cinema-programmes.js`) : joints fins au bord biseauté, sous-plaques, trappes boulonnées, ouïes, rivets, numéros au pochoir, usure seulement aux arêtes, coulures. Tôles plus grandes et joints discrets sur la Métropole et la Capitale, qui lisaient « briques ».
- **Les lampes** : tubes derrière un verre dépoli, au lieu d'une grille de points. **Les cours** : vraies dalles, taches d'huile, traces de pneus.
- **Résidences** refaites : loggias creuses, bandeaux de fenêtres, oriels, climatiseurs, terrasses plantées là où il manque un module, rez-de-chaussée allumé.
- **Mine** : tas de déblais en vrai tout-venant. **Superviseur** : baies vitrées encadrées (l'ancienne traversait la coque). **Barrage** : eau en filets fins.
- **Unités** : armure des Marines à deux tons avec joints gravés et crasse aux jambes ; tôles, trappes et rivets sur les vaisseaux ; camp rouge plus sombre.
- **Non touchés** : la forme du bastion et celle du bouclier, validées le 23/12.
- **Contrôles** : 1 tir sur 6 973 traverse un mur, au bastion `fort`, comme avant (huit ouvrages) ; aucun modèle invalide. À 1920 × 1080, de 0,2 à 0,7 ms de plus par image ; en qualité basse, 8,5 ms contre 7,7 (Résidences). Sur petit PC simulé, les Résidences, scène la plus alourdie, démarrent en 6,7 s contre 5,8 ; 2 Mo de mémoire vidéo en plus.
- **Reste à faire** : aspect à valider par Preda ; essai sur un vrai petit PC et un vrai téléphone. Envoyé sur `main` (site de test) le 24/12 avec D1722 et D1723, accord de Preda (« Envoie sur le test », valable pour cet envoi seulement), version d5a6a182.

## D1725 — Replay 3D : seconde passe sur les unités, les bâtiments et les explosions (24/12/2026)

**Demande de Preda** : « tu a surment une martge de progression poursuit l'amelioration des units et batiments ensuite ».

- **Véhicules et vaisseaux** : tôles soudées aux bords abattus, trappes, ouïes, boulons fins, usure et rouille ; chenilles à deux patins avec leur terre, dont le relief ne s'appliquait pas ; lumière des lampes et ombre des creux sur l'engin lui-même ; lumière renvoyée par le sable sous les ventres et sur les Marines à contre-jour.
- **Réacteurs** : cœur blanc, disques de choc et gaine pour les vaisseaux, souffle en cône pour les nacelles, au lieu d'un trait lumineux.
- **Explosions** : éclairs et lumière deux fois moins forts et venus d'au-dessus, pour voir le blindé touché ; les boules de feu trop rondes deviennent des flammes déchirées.
- **Arsenal** : blindés garés redessinés, pont roulant à deux poutres avec chariot et cabine, un blindé en montage dessous. **Mine** : vraie rampe de projecteurs. **Superviseur et colonie** : parabole creuse, nervures et trépied (une seule pièce commune). **Capitale** : le pignon arrière de la nef n'est plus une paroi nue.
- **Partout** : lampes au cœur plus clair, intérieur visible derrière les cabines vitrées, bleu et rouge du camp plus proches d'une peinture.
- **Tirs** : un obus en cloche compte maintenant les parapets trop minces pour la carte des hauteurs.
- **Non touchés** : la forme du bastion et celle du bouclier.
- **Contrôles** : 1 tir sur 8 636 traverse un mur (Arsenal, une balle de fusil), 0 au bastion ; aucun modèle invalide. À 1920 × 1080, l'Arsenal coûte environ 1 ms de plus par image, le duel de blindés autant qu'avant ; sur petit PC simulé, même poids pour l'Arsenal et 0,2 Mo de mémoire vidéo en plus.
- **Reste à faire** : aspect à valider par Preda ; essai sur un vrai petit PC et un vrai téléphone.
- **Envoyé sur le site de test** le 24/12 (5b51a1c3, « Envoie sur le test », valable pour cet envoi seulement ; `/api/sante` lu : 5b51a1c, 05:25 UTC).

## D1726 — Replay 3D : l'Essaim resculpté (24/12)

Demande de Preda : « tu te focalisera sur l'amelioration des units zerg ensuite ».

- **Six créatures refaites** (Grouillant, Cracheur, Béhémoth, Ailé, Cracheur ailé, Béhémoth ailé) : vraies plaques de carapace, brunes et laquées, avec une épaisseur et une lèvre d'os ; chair violette en faisceaux de muscles ; tête blindée, dents, défenses et yeux orangés ; genoux à éperon, griffes au sol ; poche verte du Cracheur bien visible.
- **Aiguillon et Sporuleur** : écailles en pointe tournées vers le bas et boucliers de carapace dans l'axe des griffes. **Couvée et mucus** : forme non touchée ; la Couvée profite seulement du nouvel éclairage.
- **Gestes** : la gueule s'ouvre en courant, en frappant et en crachant ; les faux s'arment. Un Grouillant mort ne s'aplatit plus comme une crêpe ; les yeux s'éteignent avec la bête. Le pas du Béhémoth correspond à sa vitesse.
- **Lumière** : le sol éclaire le dessous des bêtes, les volants à contre-jour ne sont plus noirs.
- **Défaut corrigé pour tous les modèles** : sur une arête très fine, une couleur sortait de ses bornes et faisait une tache vive.
- **Outils** : `outils/modeles3d/betes.mjs` (nouveau) remplace `unites.mjs` (retiré) ; les détails suivent leur membre sans os à eux (Grouillant : 53 os au lieu de 143, Béhémoth : 74 au lieu de 194).
- **Contrôles** : aucun tir à travers un mur ou un bouclier sur 1 760 (base, déferlante, aérien) ; aucun modèle invalide ; même poids à charger ou un peu moins ; temps par image égal dans la Couvée (19,4 ms contre 19,6 à 1920 × 1080), pas plus lent dans la mêlée (mesures très variables, machine occupée).
- **Reste à faire** : aspect validé par Preda le 24/12 (« tout est bon », D1737) ; essai sur un vrai petit PC et un vrai téléphone.
- **Envoyé sur le site de test** le 24/12 (« Envoie sur le test », valable pour cet envoi seulement) : aa448ff8, en ligne dans 5215bc4 (`/api/sante` lu, 20 fichiers du replay identiques, scène « Unités contre unités » jouée en ligne). Première construction en échec : l'essai `une_mine_tombee_ralentit_la_capitale` dépendait de l'heure ; corrigé par la conversation de l'Excavation dans son envoi.

## D1727 — Replay 3D : les Marines d'un combat sans véhicule (24/12)

- **Défaut** : depuis D1725, en ligne, les Marines sont invisibles (ombres et tirs seulement) quand aucun véhicule n'est dans le combat, et la pastille « Infanterie » du tableau est vide quand l'Infanterie est la première unité.
- **Cause** : deux images en volume (ciel et lueurs autour des engins) n'étaient branchées que par les véhicules ; laissées à la place du bruit, la carte graphique refusait le dessin (erreur 1282).
- **Correction** : `cinema-moteur.js`, `releve` : chaque image reçoit sa place dès que le programme est prêt.
- **Contrôles** : 10 combats d'unités isolées et les 23 scènes, 0 erreur de la carte graphique ; le même contrôle voit bien le défaut dans la version d'avant.
- **Envoyé sur le site de test** le 24/12 avec D1727 à D1729 (6e578b32, « Envoie sur le test », valable pour cet envoi seulement ; `/api/sante` lu : 6e578b3, 08:17 UTC ; 26 fichiers du replay identiques, raid joué en ligne).

## D1728 — Règle : la garnison au sol à l'abri du bouclier (24/12)

Demande de Preda : « il y a un problème de logique […] lors d'une confrontation contre une colonie. Si la colonie possède des unités terrestres et véhicules terrestres, elles doivent être derrière le bouclier. Elles ne prennent pas de dégâts tant que le bouclier est actif. Ça doit sûrement changer l'équilibrage mais c'est plus logique. »

- **Règle** (raids et hordes) : tant que le bouclier du Dôme tient, les défenseurs au sol (Infanterie, véhicules terrestres) tirent sans être touchés, ni par les tirs, ni par les missiles d'assaut. Ce qui vole reste exposé. L'abri se juge au début de chaque salve : bouclier tombé, tout le monde peut être touché dès la suivante. Sans bouclier, rien ne change.
- **Code** : `combat.rs` (`Abri`, `echanger_abrites` ; `echanger` garde sa signature), `missiles.rs` (`salve` prend l'abri), `raids.rs`. Essais : `le_bouclier_abrite_les_defenseurs_au_sol`, et `banc_du_siege` (ignoré, il mesure).
- **Équilibrage mesuré** (Aliare, colonie niveau 3) : la garnison finissait à 92–100 % de dégâts malgré le bouclier, elle n'en prend plus ; le bouclier s'use davantage par raid (13 → 21 PV par exemple). Pour vaincre **en un seul raid** une colonie avec garnison et bouclier de 60 PV, il faut 15 à 35 % de force en plus (4 véhicules et 4 tourelles : 25 → 33 buggys, 4 → 5 cuirassés ; 8 véhicules, 6 tourelles et 120 PV : 43 → 56 buggys, 6 → 10 cuirassés ; cas extrême, 2 véhicules sans tourelle : 3 → 12 buggys). **Deux ou trois raids de suite** percent toujours : le premier vide le bouclier (60 → 0 à 8 PV). Les missiles du Raider aussi (12 PV en Gen I, 20 en Gen II : 3 à 5 missiles pour 60 PV). Sans garnison et contre les hordes : inchangé. **Aucun chiffre n'est donc modifié.**
- **Replay** : la garnison se poste en arc entre le mur et le bouclier, jamais dans un mur ; là où l'espace manque pour un engin, le bouclier s'écarte (10 % au plus, même forme). L'assaillant frappe le bouclier ; les vaisseaux des deux camps restent hors du dôme ; personne ne tombe derrière un bouclier qui tient, même dans un combat enregistré avant cette règle. Nouveau plan de caméra `abri` : la garnison ouvre le feu derrière la membrane. Boucliers de sept scènes de démonstration relevés pour garder leur histoire.
- **Contrôles** : tests du dépôt, clippy et mise en forme ; sur les scènes à bouclier, personne hors de l'abri, dans un mur ou touché avant la chute ; aucun tir de la garnison à travers un contrefort.
- **À faire par la conversation Raider** : dans `frappes.rs`, un missile lancé sur les renforts au sol devrait frapper le bouclier tant qu'il tient.
- **Envoyé sur le site de test** le 24/12 avec D1727 à D1729 (6e578b32, « Envoie sur le test », valable pour cet envoi seulement ; `/api/sante` lu : 6e578b3, 08:17 UTC ; 26 fichiers du replay identiques, raid joué en ligne).

## D1729 — Replay 3D : bouclier plus grand, garnison devant la porte (24/12)

Demande de Preda, image à l'appui : « le bouclier devrait être un peu plus grand pour absorber la rampe d'accès de la colonie » ; « les unités ne doivent pas être placées tout autour de la colonie mais plutôt devant, à protéger l'accès à la porte » ; « quand il y a beaucoup d'unités, le bouclier et les murs les compressent et les étouffent, il faudrait un juste compromis et une bonne répartition ».

- **Bouclier de la colonie** : rayon 10,7 → 12,4 ; la rampe est dedans. Même forme. Métropole et Capitale : 11,7 quand elles ont une garnison ; Superviseur : 7,0, toujours une enceinte ouverte.
- **Garnison** : en rangs espacés face à la porte (toutes les entrées font face à l'assaut), un groupe juste devant la rampe, qui reste libre ; engins et escouades mêlés, le nez vers l'ennemi. `cinema-bataille.js` : `campe`, `range`, `abrite`.
- **Quand elle est nombreuse**, dans cet ordre : le bouclier s'agrandit (1,3 au plus), la ligne s'étend (jusqu'à 60° de part et d'autre), les rangs se serrent un peu ; en dernier, on montre moins d'exemplaires. Une garnison de 34 unités (plus de cent figurines) tient sur deux ou trois rangs sans se toucher.
- **Terrain** aplani jusqu'au bouclier. Les volants des deux camps, Ailés compris, ne passent plus du tout sous le dôme.
- **Contrôles** : sur les scènes à bouclier et quatre garnisons d'essai, personne hors du bouclier, dans un mur ou touché avant la chute ; sur huit scènes et près de 9 000 tirs, aucun à travers le bouclier et deux à travers un mur, à l'instant où la tour du Superviseur s'écroule ; aucune erreur d'affichage sur les 23 scènes.
- **Envoyé sur le site de test** le 24/12 avec D1727 à D1729 (6e578b32, « Envoie sur le test », valable pour cet envoi seulement ; `/api/sante` lu : 6e578b3, 08:17 UTC ; 26 fichiers du replay identiques, raid joué en ligne).

## D1730 — Replay 3D : les unités réagissent dès le début (24/12)

Preda, après l'envoi de D1729 : « la taille c'est bon mais les unités et véhicules réagissent un peu mal au début ».

- **Ce qui n'allait pas** (mesuré) : une troupe au sol visait une cible et tirait sur une autre. Des coups partaient à 60°, 131° et même 171° du canon ; dans le raid, 25 tirs de véhicules sur 47 partaient à plus de 20° de l'axe. Les tourelles suivaient les chasseurs jusque derrière la colonie (4 tours complets en 14 s, plus de 3 s le dos à l'ennemi) ; des Marines pivotaient de près de 700° ; et la garnison restait figée jusqu'à l'ouverture du feu.
- **Un regard à soi** : chaque troupe au sol qui tire garde une cible 2,6 à 5 s, devant elle ; la garnison à l'abri ne regarde jamais par-dessus sa colonie. Personne en vue : elle surveille le dehors. `regard`, `choix`, `secteur`.
- **Le canon d'abord, le tir ensuite** : les tirs du moteur sont connus d'avance, chacun reçoit son tireur et sa cible 2,2 s plus tôt ; le coup ne part que canon posé. `prevoit`, `pointe`. Un assaillant garde son secteur du mur.
- **La sortie** : à l'alerte, la garnison monte à son poste depuis le pied du mur, premier rang d'abord, escouades au pas de course, et s'installe quand le feu s'ouvre. `sortent`.
- **Bug trouvé** : depuis D1719, une seconde fonction `degage` effaçait celle de D1703 qui écarte les coins d'un engin des murs. Renommée `decolle`, elle sert de nouveau.
- **Mesures après** : aucun tir de véhicule à plus de 20° de l'axe dans le raid, l'Essaim, les blindés et le Superviseur ; tourelles des assaillants à 35° en moyenne ; sur dix scènes et plus de 10 600 tirs, un seul à travers un mur (une rafale de chasseur au fort) et aucun à travers le bouclier ; personne hors du bouclier ni dans un mur ; aucune erreur d'affichage sur les 23 scènes ; le calcul du combat ne coûte pas plus qu'avant (raid 1,47 ms par image contre 1,67, unités contre unités 1,57 contre 1,50).
- Envoyé sur `main` (site de test) le 24/12 avec l’accord de Preda (b6de34e7), en ligne à 09:23 UTC.

## D1731 — Replay 3D : les renforts d'un autre joueur sont hors du bouclier (24/12)

Preda, à la conversation Raider : « une flotte placée en support sur une colonie, qu'elle soit terrestre ou aérienne, par un autre joueur, peut être prise pour cible par les missiles ; celle-ci n'est pas dans le bouclier mais à l'extérieur ».

- **La règle dans le film** : l'abri de D1728 ne vaut que pour la garnison de la colonie. Les unités marquées `dehors` par le jeu (D1847, branche Raider) se rangent en arc devant le bouclier, de part et d'autre de la porte ; elles prennent les missiles et les tirs, et ne tirent jamais par-dessus la colonie.
- **Le bouclier garde sa taille** : seule la garnison le fait s'agrandir, pas les renforts. L'assaillant s'arrête un peu plus loin pour leur laisser la place.
- **Piège** : `lireCombat` (`cinema.js`) ne garde des données du jeu que les champs connus. Il jetait `dehors` : la scène d'essai était juste, le vrai jeu non. Tout nouveau champ d'unité doit y être ajouté.
- **Pour essayer** : scène `renforts`, et la lettre `E` dans un combat décrit (`A.char.6-D.inf.2-E.char.3-s.colonie-b.900`).
- **Mesures** : sept combats, dont une salve et un raid au format du jeu : aucun renfort sous le bouclier, aucune garnison dehors ; sur 5 388 tirs, aucun à travers un mur ni à travers le bouclier ; aucune erreur d'affichage sur les 24 scènes.
- Envoyé sur `main` (site de test) le 24/12 avec l’accord de Preda (83770bbc puis bdc7685e, par la conversation Raider), en ligne à 10:36 UTC. La première construction avait échoué sur un essai qui dépendait du temps (bouclier posé à un milliard de PV), corrigé dans bdc7685e.

## D1732 — Replay 3D : le sol de la bataille vu de près (24/12)

Premier des quatre chantiers « amener le décor et la mise en scène au niveau des modèles ».

- **Ce qui n'allait pas** : textures étirées sur les pentes, rebords de falaise lisses et réguliers (scène `unites`), grandes plaines vides devant la colonie (scène `raid`).
- **Le relief** : refait pour les quatre lieux par `outils/modeles3d/relief.mjs`, toujours à partir de la version d'origine (28044cef). Éboulis au pied des parois, rebords cassés, pas de marche sous les troupes. Fichiers plus légers qu'avant.
- **Les parois** : la roche et le gravier sont projetés selon la pente, plus d'étirement ; les cases raides sont redécoupées. La roche est en éclats francs, la terre en mottes. `SOL_F`, `cinema-matieres.js`, `falaises`.
- **La plaine habitée** : une chaussée usée mène à la porte, un chemin part vers une aire de stockage (conteneurs, citernes, palettes), des bornes lumineuses bordent la route, des buissons et des blocs meublent les côtés. Rien de gros sur le passage des troupes. Un char couche une borne, une explosion aussi. `cinema-abords.js`. Pas de route au train, au barrage ni à la Couvée.
- **Les étangs** : les troupes y pataugent, les coups y lèvent des embruns et plus de poussière, rien n'y creuse de cratère. `gue`, `embruns`.
- **À bout portant** : un rayon pouvait repartir vers l'arrière quand une bête passait sous le canon. Le coup reste dans l'axe. `aBout`.
- **Pièges** : tout ajout visuel tire son hasard à part, jamais dans celui de la bataille. Les tirs du `train` se mesurent en avançant image par image : après un saut dans le temps, leurs positions sont fausses.
- **Mesures** : pentes fortes sous les troupes d'`unites`, 5 relevés sur 4 222 au lieu de 208 ; aucune erreur d'affichage sur les 23 scènes ; aucun tir à travers le bouclier et trois à travers un mur sur près de 14 000 (fort 1, mine 2), les mêmes qu'avant ; tirs de véhicules à plus de 20° de l'axe : un seul relevé à la Couvée (21°), aucun ailleurs ; personne dans un mur (raid, fort, mine, Superviseur) ; même vitesse et même poids à recevoir qu'avant (`raid` 4,7 Mo, 11,7 ms par image contre 11,6) ; vu en 1366 × 768, 1024 × 768 et au format téléphone.
- Envoyé sur `main` (site de test) le 24/12 avec l'accord de Preda (« Oui, envoie », pour cet envoi seulement ; 6b7a6120), en ligne à 11:11 UTC. Aspect validé par Preda le 24/12 (« Oui, ça va »).

## D1733 — Replay 3D : on voit ceux qui se battent (24/12)

Deuxième des quatre chantiers : la lisibilité au milieu du combat.

- **Ce qui n'allait pas** (mesuré, une image toutes les demi-secondes) : la fumée et la poussière cachaient la moitié des troupes ; à la Capitale, 27 images sur 45 ne montraient aucune unité assez grande pour être suivie.
- **La fumée s'écarte** : une fumée ou une poussière qui passe devant une troupe vivante s'efface, elle seule, puis revient. Devant l'ouvrage, à moitié seulement, pour garder l'incendie. `ecarte` (`cinema-effets.js`), `montres` (`cinema.js`).
- **Des plans à l'échelle** : devant une structure, les troupes sont plus petites ; `crete`, `maree`, `epaule` et `profil` s'approchent d'autant.
- **Le réalisateur** se détourne d'un plan où personne n'est assez grand. La vue du sommet ne sert plus à l'assaut d'une colonie quand il y a des troupes au sol.
- **Les éclairs** tout près de l'objectif n'aveuglent plus.
- **Mesures** : part cachée des troupes, avant puis après : raid 35 % puis 15 %, Capitale 49 puis 19, Métropole 51 puis 24, mine 57 puis 25, fort 64 puis 23, blindés 61 puis 25. Troupes plus grandes à l'image de 11 à 35 %. Aucune erreur d'affichage sur les 23 scènes ; tirs inchangés (un seul à travers un mur, au fort, déjà connu) ; même poids. Vitesse : `unites` 11,9 ms par image contre 11,7, Métropole 10,1 contre 9,3, fort 13,2 contre 12,5 (les plans sont plus proches).
- Envoyé sur `main` (site de test) le 24/12 avec l'accord de Preda (« Oui, envoie », pour cet envoi seulement ; 6b7a6120), en ligne à 11:11 UTC. Aspect validé par Preda le 24/12 (« Oui, ça va »).

## D1734 — Replay 3D : les Marines se battent comme des soldats (24/12)

Troisième des quatre chantiers : l'infanterie. La forme du Marine (validée) ne change pas ; seuls ses gestes et sa conduite changent.

- **Ses tenues** : l'arme basse tant qu'il n'y a rien à viser, puis debout, un genou à terre ou à plat ventre ; ramassé sur lui-même quand un obus tombe à côté ; il recharge de temps en temps. Dans une garnison, le premier rang est à genoux, le second tire par-dessus.
- **À couvert** : il cherche un abri près de son poste : un bloc, un cratère, une épave. Derrière un bloc bas il tire par-dessus, derrière un haut il tire du coin. Quelques blocs bas sont posés devant chaque escouade qui n'est pas en garnison, jamais sur la route ni devant un engin.
- **Il avance ou il tire** : entre deux places il court, plié en avant ; un tir qui doit partir pendant la marche part l'arme à l'épaule, et non plus à la hanche. À pied, on contourne les blocs.
- **Six façons de tomber** au lieu de deux : plaqué sur le dos, en avant, sur le flanc, à genoux d'abord, soulevé par un souffle ; celui qui était couché s'affaisse sur son arme. La chute part de la tenue où il était.
- **Les tirs** partent de la bouche du fusil dans chaque tenue. Un char qui tire de près reste dans l'axe de son canon, même en cloche. Au train, un Rover dont la cible vient d'être détruite ne tire plus de travers (défaut d'avant ce chantier).
- **Où** : gestes dans `outils/modeles3d/gestes.mjs` (`node outils/modeles3d/modeles3d.mjs inf` les cuit dans `m3/inf.bin`, 312 images en tout) ; conduite dans `cinema-bataille.js` (`tenue`, `abri`, `passe`, `tombeInf`) ; blocs dans `cinema-abords.js`. Rien ne puise dans le hasard de la bataille.
- **Mesures** : 23 scènes sans erreur d'affichage ; aucun relevé de Marine dans un bloc ou dans un mur ; aucun tir à travers le bouclier, trois à travers un mur au fort (un avion, déjà connus) ; aucun tir au sol à plus de 20 degrés du canon en lecture normale ; vitesse identique (`unites` 14,0 ms contre 14,5, `raid` 16,5 contre 16,8 ce jour-là) ; 36 Ko de plus à recevoir.
- **Réunie avec D1731** et `main` (b6de34e7) dans `rendu-3d` (47941944). Des Marines en renfort restent hors du bouclier et s'y mettent à couvert ; la garnison reste à l'abri. Contrôles refaits : 24 scènes sans erreur d'affichage ; sur 7 385 tirs, aucun à travers le bouclier, quatre à travers un mur (trois d'un chasseur au fort contre un avant, un rayon de croiseur au Superviseur, qui n'arrive pas à chaque lecture) ; vitesse inchangée.
- Envoyé sur `main` (site de test) le 24/12 avec l'accord de Preda (« Oui, envoie », pour cet envoi seulement ; 6b7a6120), en ligne à 11:11 UTC. Aspect validé par Preda le 24/12 (« Oui, ça va »).

## D1735 — Replay 3D : les sons par type d'arme, liste proposée (24/12)

Quatrième des quatre chantiers. Réponse de Preda le 24/12 : « Pas maintenant ». Rien n'est téléchargé ni codé ; la liste reste prête, ne pas la reproposer sans qu'on en reparle.

- **Aujourd'hui** : un seul bruit de tir et un seul d'explosion pour tout le combat (`tir.wav`, `explosion.wav`, D1365).
- **Règle suivie** : de vrais enregistrements de préférence, jamais de son fabriqué par calcul. Écartés pour cette raison, ou faute de savoir comment ils sont faits : « Rocket launch » et « Laser Beam » (fabriqués), « Missile sound », « Electricity Game Sound Pack », « 60 CC0 Sci-Fi SFX », « Chunky Explosion », « Cannon fire ».
- **Licences** relues le 24/12 sur chaque page : CC0 pour OpenGameArt. Pour la NASA, usage libre, sans laisser croire qu'elle soutient le jeu.

| Dans le combat | Fichier proposé | Taille |
|---|---|---|
| Fusil des Marines, mitrailleuses, chasseurs (balles) | [The Free Firearm Sound Library](https://opengameart.org/content/the-free-firearm-sound-library) : vraies armes à feu enregistrées | 194 Mo |
| Canons des chars et des tourelles (siège), obus dorés (héros) | la même, coups les plus graves, ralentis ; [25 CC0 bang / firework](https://opengameart.org/content/25-cc0-bang-firework-sfx) : vraies détonations | 1,4 Mo |
| Explosions, feu (chaos) | 25 CC0 bang / firework | déjà compté |
| Rayons (perçant, magique), bouclier touché | [Electricity Sound Effects](https://opengameart.org/content/electricity-sound-effects-0) : vrais arcs d'un petit générateur Tesla, deux fichiers | 0,05 Mo |
| Missiles au départ et en vol | [NASA, Historical Sounds](https://www.nasa.gov/historical-sounds/) : décollage de la navette STS-131, son naturel | 0,3 Mo |
| Murs et bâtiments qui s'écroulent | [75 CC0 breaking / falling / hit](https://opengameart.org/content/75-cc0-breaking-falling-hit-sfx) (déjà accepté pour l'Excavation, D1649) | 1,6 Mo |
| Véhicules touchés, épaves | [100 CC0 metal and wood](https://opengameart.org/content/100-cc0-metal-and-wood-sfx) (déjà accepté pour l'Excavation) | 2 Mo |
| Essaim : cris, griffes, acide | [80 CC0 creature SFX](https://opengameart.org/content/80-cc0-creature-sfx) (déjà accepté pour l'Excavation) et [sa suite](https://opengameart.org/content/80-cc0-creture-sfx-2) | 1,9 + 1,9 Mo |

- **Neuf fichiers, environ 203 Mo** à télécharger une fois sur l'ordinateur de travail. Le jeu ne recevra que de courts extraits.
- **Après l'accord** : le replay enverra le nom de l'arme au lieu de « tir », avec un volume selon la distance et un nombre de sons limité à la fois ; plusieurs versions à cliquer pour que Preda choisisse à l'oreille, car Claude ne peut pas écouter.
- **Pas trouvé** : un vrai canon de char enregistré et libre. À chercher encore si les coups de feu ralentis ne conviennent pas.

## D1736 — Replay 3D : plus aucun tir à travers un mur (24/12)

Demande de Preda (« Oui, corrige ») : quelques tirs traversaient encore un mur au fort et au Superviseur.

- **Au fort** : une rafale de chasseur raclait les marches du toit à quelques centimètres près ; la carte des murs dont se sert le jeu arrondit juste en dessous. Un tir de l'assaillant qui vise l'ouvrage s'arrête maintenant à la première marche qu'il touche (`vise` dans `obstacle`, `cinema-murs.js`).
- **Au Superviseur** : un rayon parti au tout début de l'écroulement passait à travers la tour, que le jeu croyait déjà disparue. Les murs comptent encore une demi-seconde (`arret`, `cinema-bataille.js`).
- **Ce qui ne change pas** : la façon de viser et de tirer sur des troupes.
- **Mesures** : 14 scènes avec un ouvrage, plus de 12 800 tirs, aucun à travers un mur ni à travers le bouclier (quatre sur 7 385 avant) ; 24 scènes sans erreur d'affichage ; aucun tir au sol hors de l'axe du canon à la Couvée et au train en lecture normale ; vitesse identique au fort (15,7 à 16,1 ms, contre 15,6 à 16,1).
- Envoyé sur `main` (site de test) le 24/12 avec l'accord de Preda (« Oui, envoie », pour cet envoi seulement ; d77bed5a), en ligne à 11:53 UTC.

## D1737 — Replay 3D : ce que Preda valide, et la suite (24/12)

Réponse de Preda, le 24/12 : « tout es bon pour l'essaim, grand batiments et renfort, y a que le mucus qu'on pourrai peut etre encore ameliorer. le bouclier sa a un petit coté sympas on peut laisser. plans trop vide ok », puis « Il faudra aussi ajouté le Marché Noir ».

- **Validés** : l'Essaim (D1726), les grands bâtiments (Métropole, Capitale, Superviseur, barrage) et les renforts devant le bouclier (D1731). Ne plus les refaire sans demande.
- **Bouclier frappé de près** : l'image blanchit près d'une seconde à la Capitale. Preda aime l'effet : on le garde.
- **À faire, dans une nouvelle conversation** : le mucus du replay, les plans où l'on voit surtout du sol nu (mine, usine, barrage), et le Marché Noir. Sa scène existe depuis D1490 sous le nom « Repaire » (`cinema.html#bastion`), mais elle est restée en dessous des autres ouvrages.
- **Mucus** : cela ne concerne que celui du replay. Celui de la carte (colonie v17) reste la référence.

## D1740 — Les 129 badges dans le jeu, et le panneau d'essai pour en donner (24/12)

Demande de Preda, le 24/12 : « Je veut que tu intègre au jeu les badges qui ont etait créer dans la converse cowork, et que tu me donne la possibilité d'en attribuer dans le panneau admin. » Suite de son accord D460. Branche `badges`, dossier `code-badges`.

- **Le catalogue** (`donnees/capitale.toml`, textes dans `fr.json`, images dans `client/src/images/badges/`) : 129 badges, dont 71 nouveaux ; 88 automatiques, 41 de l'équipe d'animation ; 14 à paliers (bronze, argent, or), 16 cachés. Les images de `maquettes/badges/images/` sont réduites à 320 px (3 Mo en tout), originaux intacts.
- **Comment ils tombent** (`crates/moteur/src/badges.rs`) : au moment où le journal note l'événement ; sur un total que la base tient déjà (mesure et seuils dans les données) ; ou là où le serveur seul le sait (vote au Parlement, trésor d'une tempête). Les colons déjà en jeu reçoivent à leur prochaine action ceux que leurs totaux méritent. Aucune migration.
- **Paliers** : un seul badge, qui change de métal et ne redescend jamais ; il compte une fois pour Général (Q-BAD2).
- **Mon dossier** : deux onglets, Obtenus et À découvrir (D85, D91). Un badge caché n'y montre que son indice ; ceux de l'équipe n'apparaissent qu'une fois reçus.
- **Dossier d'un autre colon** : ses six derniers badges (Q-D1) et leur nombre ; un badge caché qu'on n'a pas soi-même reste un point d'interrogation (Q-BAD3).
- **Panneau d'essai (/admin), onglet Badges** : on choisit un colon, puis un badge ; Donner (avec le métal s'il a des paliers) ou Retirer. Il suit l'accès du panneau (`COMPTES_TEMPS`) : il n'existe pas en production, où l'équipe garde la route à clé (D641). Un badge automatique retiré revient si le colon le mérite encore.
- **Défaut corrigé** : une action ordinaire ne notait pas la visite du colon (`vu_le`) et ne regardait pas les badges ; seuls certains comptoirs le faisaient. Un joueur actif pouvait donc passer pour absent dans la règle des colonies abandonnées (D1180).
- **Légende** était marquée « équipe » alors que la loterie la décerne : elle passe chez les badges du jeu.
- **PROVISOIRE** : tous les seuils (Q-BAD1, Q-BAD6), à régler en jouant.
- Envoyé sur `main` (site de test) le 24/12 avec l'accord de Preda (« Envoie sur le test », pour cet envoi seulement ; f83e292d, construction 326), en ligne à 13:53 UTC.

## D1738 — Replay 3D : le Marché noir refait, au niveau des grands ouvrages (24/12)

**Demande de Preda** : « Il faudra aussi ajouté le Marché Noir. » La scène existait depuis D1490 sous le nom « Repaire », en dessous des autres ouvrages. Elle s'appelle maintenant « Marché noir » dans la liste ; son adresse ne change pas (`cinema.html#bastion`).

- **Le camp** : un cargo blindé posé au pied d’une falaise, soute ouverte, prêt à repartir ; un seul grand filet de camouflage accroché à la roche et tendu par-dessus, une allée d'échoppes sous toiles rapiécées, un second rang contre le rempart. Autour : conteneurs dépareillés, brouilleur, guet, navette de contrebande, groupe électrogène.
- **Ce qui le distingue de l'État** : ni emblème, ni fleur de lys, ni esplanade bétonnée. Il est sombre, de récupération, monté pour quelques jours : le camp temporaire et caché voulu par Preda.
- **La falaise** : taillée en vrais blocs (cassures, bancs, éboulis au pied). Elle reste debout quand le camp tombe : seul le camp s'effondre.
- **Les fumées**, dans toutes les scènes : le bord est déchiré et chaque bouffée a sa propre forme. L'ovale parfait que l'on voyait vers 20 s a disparu.
- **Mesures** : 24 scènes sans erreur d'affichage ; sur cette scène, 773 tirs, aucun à travers un mur ni à travers le bouclier ; personne dans les murs ; les six tourelles tirent. Même poids à recevoir (1,4 Mo), 1,6 Mo de mémoire vidéo en plus. Une image : 16,9 ms contre 14,6 en qualité haute, 10,7 contre 11,6 en qualité basse.
- **Regardé** en 1366 × 768, 1024 × 768, sur un écran de téléphone simulé et en qualité basse. Pas d'essai sur un vrai téléphone.
- **Fichiers** : `cinema-marche.js` (le camp) et `cinema-roche.js` (la falaise, réutilisable).
- **État** : envoyée sur `main` (site de test) le 24/12 avec l'accord de Preda (« Envoie sur le test », pour cet envoi seulement ; b0d8c8e5) ; **validée par Preda** le 24/12 (D1742).

## D1739 — Replay 3D : fini les plans trop vides, la caméra cherche son cadre (24/12)

**Accord de Preda** : « plans trop vide ok ». À la mine, à l'usine et au barrage, la caméra montrait surtout du sol nu, les engins sur un bord.

- **Une règle générale, pas des réglages scène par scène** : à chaque coupe, la caméra essaie des cadres voisins (tourner la tête, baisser l'œil, serrer) et garde l'image la mieux remplie. Elle découpe l'image en quarante cases : une troupe, une épave ou un pan de l'ouvrage remplit la sienne, un sol nu tout près de l'œil ne compte pas, et un grand vide d'un seul tenant coûte cher (`cadre` et `rempli`, `cinema.js`).
- **Le choix des plans en tient compte** : entre deux plans possibles, le mieux rempli l'emporte.
- **Rien n'a été ajouté dans le décor** pour combler les vides.
- **Aussi corrigé** : à l'ouverture, la Métropole, la Capitale et la Couvée se voient presque entières (leur sommet était coupé). Quand la flotte vole pour l'essentiel (raffinerie), l'arrivée montre les vaisseaux.
- **Ce qui ne change pas** : la caméra reste fixe pendant un plan, et la bataille elle-même est la même.
- **Mesures** : 24 scènes sans erreur d'affichage ; 14 scènes avec un ouvrage, aucun tir à travers un mur ni le bouclier ; décor gardé en mémoire : 1,47 % de pixels différents au pire. Une image, en qualité haute : 16 à 20 ms à la mine contre 12 à 14 (elle montre maintenant les engins au premier plan), 15 ms à la mêlée d'unités contre 15 à 20. Mesuré sur un PC occupé par ailleurs. La recherche du cadre prend 15 à 35 ms, une seule fois par coupe.
- **Regardé** : 18 scènes plan par plan, puis en 1366 × 768, 1024 × 768, sur un écran de téléphone simulé et en qualité basse.
- **État** : envoyée sur `main` (site de test) le 24/12 avec l'accord de Preda (« Envoie sur le test », pour cet envoi seulement ; b0d8c8e5) ; **validée par Preda** le 24/12 (D1742).

## D1741 — Replay 3D : le mucus de l'Essaim refait, plus vivant (24/12)

**Demande de Preda** : « y a que le mucus qu'on pourrai peut etre encore ameliorer ». Cela ne concerne que le mucus du replay (`cinema.html#couvee` et `#deferlante`) ; celui de la carte (colonie v17) n'a pas été touché. La forme de la Couvée et celle des créatures n'ont pas changé.

- **Les racines** : elles se divisent, plongent sous la peau, ressortent et s'amincissent, de toutes les épaisseurs. Les grosses sont faites de brins tordus. Avant, elles étaient lisses et toutes pareilles.
- **La peau** : presque noire au creux, sang sombre sur les brins, lisse par endroits et fripée ailleurs. Un pouls lumineux part du cœur et suit les racines.
- **Le bord** : ici une lèvre qui surplombe la terre, là une pellicule trouée qui laisse voir le sol. Il n'est plus rose uni.
- **À contre-jour** : plus de mouchetis ni de grandes taches blanches.
- **Ce qui pousse** : cinq espèces au lieu d'une (crosses, bouches, épines, voiles, cloques), en plus des œufs. Elles vivent en colonies d'une seule espèce, avec de la peau nue entre elles. Les grandes pousses restent basses devant la Couvée, pour ne pas cacher la bataille.
- **La colonie infestée** : le mucus perce à plusieurs endroits, s'écoule par la porte, et des filets grimpent sur les murs avant la peau. Le métal reste visible par plaques.
- **Mesures** : 24 scènes sans erreur d'affichage ; 14 scènes avec un ouvrage, 11 782 tirs, aucun à travers un mur ni le bouclier. Une image de la Couvée : 12,5 ms contre 14,4 en qualité haute, 8,4 contre 9,5 en qualité basse (même vitesse, aux écarts de mesure près). Même poids à recevoir (7,4 Mo), 1,6 Mo de mémoire vidéo en plus. La Couvée se prépare en 0,44 s contre 0,31.
- **Regardé** en 1366 × 768, 1024 × 768, sur un écran de téléphone simulé et en qualité basse. Pas d'essai sur un vrai téléphone.
- **Fichiers** : `cinema-mucus.js` (le relief), `cinema-programmes.js` (la peau), `cinema-nature.js` (les pousses), `cinema.js` (leur placement).
- **État** : envoyée sur `main` (site de test) le 24/12 avec l'accord de Preda (« Envoie sur le test », pour cet envoi seulement ; b0d8c8e5) ; **validée par Preda** le 24/12 (D1742).

## D1742 — Replay 3D : Marché noir, plans et mucus validés par Preda (24/12)

Réponse de Preda, le 24/12, sur ces trois chantiers : « mon avis es que c'est tres bien je valide ».

- **Validés** : le Marché noir (D1738), les plans mieux remplis (D1739) et le mucus du replay (D1741). Ne plus les refaire sans demande.
- **Pas d'essai sur un vrai téléphone** : Preda n'en a pas. La vue téléphone n'est contrôlée que sur PC, à la taille d'un téléphone.
- **Reste possible, non demandé** : la mine est un peu plus lente depuis D1739 (16 à 20 ms par image contre 12 à 14, en qualité haute).

## D1743 — Finitions : plus d'IA dans les textes, NNN partout, images trop proches d'autres univers (24/12/2026)

Suite d'une proposition de Claude, acceptée par Preda (« ok tu peut tout faire, gére toi »).

- **Aucune IA dans l'Empire** (D442, D443) : « IA de bord » s'appelle « Pilote automatique » ; l'Hexatag est une empreinte humaine, sa catégorie « Aide de camp ». Seuls les textes changent, pas les noms dans les données ni le code. Les plaisanteries sur les androïdes restent.
- **NNN** remplace PNN dans tous les textes du jeu et du wiki (Q-PUB16).
- **Portraits de l'Essaim** : sept rendus des modèles 3D du replay remplacent des photos d'insectes (Grouillant, Cracheur, Béhémoth, leurs formes ailées, la Ruche). Cafard, Vermine et Chancre gardent leur photo : pas encore de modèle 3D.
- **Prédaciens** : la Caserne d'un bastion et le châssis « Escouade » montrent les Marines du replay, au lieu d'armures trop proches de Warhammer.
- **Charge de brèche** : le texte anglais de l'image devient « Ce côté vers eux ».
- **État** : envoyée sur `main` (site de test) le 24/12 avec l’accord de Preda (« Envoie sur le test », pour cet envoi seulement).

## D1744 — Replay 3D allégé : même image, moins de travail pour l'ordinateur du joueur (24/12)

Demande de Preda, le 24/12 : « tu peut travailler sur l'allégement des scene, ou leur optimisation, enfin tout ce qui peut nous permettre de demander moins de ressource au server et joueur ». Le serveur et le temps de chargement sont traités à part (branche `vitesse`, D1900 et suite) ; ici, seulement le replay 3D, dont tout le calcul se fait chez le joueur.

- **Modèles vus de loin** : chaque gros modèle reçoit au chargement deux versions plus légères (`cinema-allege.js`). Elles ne servent que si une case tient dans un pixel : l'œil n'y perd rien. Les ombres en profitent le plus (deux fois moins de triangles).
- **Faces cachées** : le dos des pièces fermées n'est plus dessiné. Filets, toiles et feuillages gardent leurs deux côtés.
- **Une étape de moins sous Windows** : `WEBGL_provoking_vertex`, 7 à 12 % de gagnés à lui seul.
- **Calcul par image** : décor gardé d'une image à l'autre, tri des effets plus court, textures posées une seule fois, envois à la taille exacte.
- **Cadence** : sur un écran rapide (plus de 108 images par seconde environ), le replay s'affiche une image sur deux ou trois, jamais moins de 60 par seconde (72 sur un écran à 144). En pause, plus rien ne se calcule. Le résultat lu, 30 par seconde.
- **Mesuré** (RTX 2080 Super, 1366 × 768, ancienne et nouvelle version tour à tour dans la même page) : en qualité haute, carte graphique 15 à 20 % de moins (chars contre chars 8,6 → 6,9 ms ; mine 6,7 → 5,6 ms), processeur environ 30 % de moins ; en qualité basse, processeur environ 25 à 35 % de moins, carte graphique de 0 à 11 % de moins. La cadence limitée divise encore le tout par deux sur un écran à 144.
- **Ne change pas** : le poids téléchargé et la mémoire vidéo (485 Mo en haute, 115 Mo en basse).
- **Contrôles** : 24 scènes comparées image par image, au plus 0,25 % de points nettement différents en 1366 × 768 (0,46 % à la taille d'un téléphone) et aucune erreur ; aucun tir à travers un mur ou un bouclier sur 11 327 ; 1024 × 768 et taille d'un téléphone vues sur PC. Pas d'essai sur un petit ordinateur réel.
- **Essayé et laissé** : dessiner du plus près au plus loin (gain non prouvé) ; alléger la dernière passe (0,3 à 0,6 ms, ne vaut pas le risque de changer l'image).
- **Outils** : `outils/modeles3d/profil.mjs` (ce que coûte chaque passe), `outils/modeles3d/dos.mjs` (aucune pièce ne disparaît avec les faces cachées).
- **État** : envoyée sur `main` (site de test) le 24/12 avec l'accord de Preda (« Envoie sur le test », pour cet envoi seulement ; c64131c1), réunie avec `vitesse` (D1900 à D1910) et `finitions` (D1743, D1714) ; à valider par Preda.

## D1746 — Tourelles et munitions d'un véhicule : le jeu dit pourquoi, et où (24/12/2026)

Retour d'un joueur sur téléphone, transmis par Preda : il n'arrive pas à équiper une tourelle sur le Poste de combat, et demande comment équiper les munitions de ses tourelles. Refait à l'identique sur un écran de téléphone simulé.

- **La panne** : depuis D1326 (plus de « sol » ni d'« air » dans le nom des tourelles), l'écran ne savait plus lire quelle tourelle un châssis accepte. Il proposait « Activer : ranger dans Poste de combat » pour une T-Magique sur un Fox (qui ne prend que T-Perçante et T-Normal), et le serveur refusait. Or les tourelles données à l'arrivée sont des T-Magique. La règle du moteur n'a pas changé.
- **Le refus est écrit** : la fiche d'une pièce de la soute qui ne se monte pas dit pourquoi (châssis et tourelles acceptées, équipement qui manque, plus de place avec les kg, déjà monté). Avant, elle ne proposait que « Jeter ».
- **Poste de combat** : vide, il dit les tourelles acceptées ; armé, les munitions à bord et ce qu'il en faut par combat (orange s'il en manque), avec un bouton qui charge de quoi tirer cinq combats depuis l'Entrepôt, à la base. De même pour l'Armement d'un Marine. Une flotte équilibrée met ses munitions en commun (D1425) : le compte est alors celui de la flotte.
- **Fiche d'une munition ou d'une tourelle** : elle dit où elle s'utilise (avant : « Nulle part pour l'instant : il se vend »), met les munitions au Périmètre, et mène au Quai pour les charger dans un véhicule. La catégorie « Munitions du front » s'appelle « Munitions ».
- **Quai sur téléphone** : ce qui arrive coché amène « Charger à bord » à l'écran.
- **Énergie** : un Fox avec Poste de combat demande 12,2 MW pour 12 ; sa page dit maintenant qu'il lui manque une Cellule d'énergie (ou qu'il est trop lourd). Avant, seule la jauge le montrait.
- **Regardé** en 1366 × 768, 1024 × 768 et sur un écran de téléphone simulé. Pas d'essai sur un vrai téléphone. Aucun changement du moteur ni des chiffres.
- **Fichiers** : `flottes.ts` (`chassisPorte`, `refusMontage`, `munitionsABord`), `usages.ts`, `Fiche.svelte`, `Flotte.svelte`, `Chargement.svelte`.
- **État** : branche `tourelles`, dossier `code-tourelles`, envoyée sur le site de test le 24/12 dans l'envoi groupé f263f9b5.

## D1747 — Jeter se confirme, et une flotte peut déposer chez un allié (24/12/2026)

**Demande de Preda** : « jeter doit demander une confirmation en précisant bien que cela est perdu » ; « on peut déposer des ressources sur une colonie alliée mais le joueur doit les accepter, elles seront en attente de validation dans le quai, et ne prendront pas de quotas de son entrepôt. Le joueur peut choisir ce qu'il accepte de garder ou non (dans le cas où il recevrait des déchets par exemple) ».

- **Jeter** : la fiche d'un objet de la soute et l'ordre « Jeter les déchets dans la nature » affichent « Perdu pour toujours : … » avec la quantité, puis « Oui, jeter » ou « Garder ». Rien ne part au premier clic.
- **Déposer** : une flotte arrêtée sur la colonie d'un autre colon y laisse sa cargaison d'un coup (les munitions, rations, plaques et le carburant restent à bord : ils se donnent depuis leur fiche), ou un objet choisi dans son stockage.
- **Au Quai du colon** : le panneau « Dépôts reçus », par donneur. Garder ou refuser, objet par objet ou d'un coup. En attente, rien ne compte dans l'Entrepôt. Le dépôt est signalé dans « À faire » ; dépôts reçus, refusés ou rentrés s'écrivent dans l'Historique du dossier.
- **Garder** : l'Entrepôt prend toujours, en surcharge s'il le faut (D1450) ; un liquide s'arrête à la Cuve pleine, le reste attend.
- **Refuser** : tout rentre à l'Entrepôt du donneur. Un dépôt ne fait donc pas disparaître des déchets et ne sert pas d'entrepôt gratuit.

**Choix de Code** (le premier est confirmé, les autres restent à confirmer par Preda) :
- « allié » = tout autre colon de la même planète, pas seulement la même ligue (comme la couverture, D689) : **confirmé par Preda le 24/12** (« Même planète ») ;
- sans réponse, le dépôt rentre chez le donneur au bout de 7 jours (`depot_attente_s`, `flottes.toml`) ;
- un seul dépôt en attente par donneur : un nouvel envoi s'y ajoute et repousse l'échéance ;
- l'équipage, le personnel et les survivants ne se donnent pas ; une colonie abandonnée ou encore en prise en main ne reçoit rien ;
- compte supprimé : ce qu'il n'avait pas encore gardé rentre chez les donneurs ; ce qui devait rentrer chez un compte supprimé est perdu.

- **Technique** : `moteur/src/depots.rs`, `serveur/src/depots.rs` (`/api/depot/deposer`, `/api/depot/refuser`, ménage horaire), `EtatBase.depots` (absent s'il est vide) : aucune migration. Écrans : `lib/depots.ts`, `Depots.svelte`, `Fiche.svelte`, `Ordres.svelte`. Wiki : « Dépôt chez un allié ».
- **Vérifié** : moteur 1 253 essais, serveur 286 (dont le parcours `un_depot_chez_un_allie_attend_sa_reponse`), clippy et mise en forme, contrôle des écrans après réunion avec `main` (f263f9b5). Joué à deux colonies : jeter, déposer, garder, refuser, retour chez le donneur ; vu sur téléphone simulé et en 1366 × 768, le Quai aussi en 1024 × 768. Copie propre du commit exact construite avant l'envoi. Pas fait : vrai téléphone, attente réelle des 7 jours (jouée en essai seulement).
- **État** : envoyée sur le site de test le 24/12 (c0da8212), avec l'accord de Preda ; repartir de `main`. Aspect et autres choix ci-dessus à confirmer par Preda.

**D1750 · 24/12/2026 · Vue Surface vivante (branche `surface`, dossier `code-surface`)** — demande de Preda : critique sévère, effets, eau et forêt animées sans coût, « au rang d'un jeu triple A ». Critique et mesures : `AUDIT-SURFACE.md`.
- **Le décor bouge** : houle, écume sur les côtes, reflets, rafales dans les arbres, mucus qui respire, nuages et leurs ombres. Le sable d'Aliare, la lave de Méride et la boue de Lazuria coulent. La glace ne bouge pas.
- **Les 19 effets de danger sont refaits** sur la carte graphique, posés sur le terrain (ombre, lueur, sol brûlé). Un feu, sa fumée et ses étincelles s'arrêtent au rivage. Les pictogrammes n'ont pas changé.
- **Comment** : `TerrainGL` pose les tuiles dans une image cachée, refaite seulement quand la carte bouge ; `lib/surface` anime le tout en une passe. L'eau, la forêt et le mucus sont reconnus dans les images déjà chargées (`matiere.worker.ts`, hors du fil du jeu) : rien de plus pour le serveur.
- **Garde-fous** : qualités Haute, Moyenne et Basse (le décor s'anime à environ 60, 30 et 20 images par seconde), allègement automatique si la carte graphique peine, 20 images par seconde après 90 s sans geste, image fixe si le système demande moins de mouvement, repli 2D avec les anciens dessins.

**D1751 · 24/12/2026 · Vue Surface : tuiles allégées** — une tuile n'est plus gardée deux fois : l'image du navigateur est rendue dès l'envoi à la carte graphique (−718 Mo sur le même parcours). Les tuiles du centre passent d'abord, et chacune arrive en fondu. Les effets se préparent un par un, sans bloquer le jeu.

**D1752 · 24/12/2026 · Vue Surface : maniabilité et symboles** — le zoom glisse et garde l'endroit sous le curseur, la carte lancée continue sur son élan, le double-clic approche. Clavier : flèches ou ZQSD, [+], [−], [Origine] pour la base. La molette marche aussi au-dessus d'un repère. Un halo détache les repères du relief ; la grille s'efface en K. PROVISOIRE : vitesses et force de l'élan.

**D1753 · 24/12/2026 · Vue Surface : zones aux contours lissés, double-clic sûr** — la zone grisée de « Se déplacer » (D966) et la crue des barrages (D1458) n'ont plus de marches d'escalier ; leur frontière bouge d'une demi-case au plus, et les règles ne changent pas. En « Se déplacer », un double-clic garde la destination choisie au lieu de la perdre et de zoomer.
- **Vérifié (D1750 à D1753)** : neuf planètes visitables, printemps ; carte des matières aussi en hiver ; 1024 × 768, 1366 × 768, 1920 × 1080 et téléphone simulé ; trois qualités, repli 2D, mouvement réduit ; tracé d'un déplacement ; découverte de la carte pendant la prise en main (glissé, K4, K42) ; copie propre du commit construite et servie par le vrai serveur, sans erreur ni refus de sécurité. Pas fait : vrai téléphone, petit PC, jour et nuit.
- **État** : voir la fin de D1759.

**D1754 · 24/12/2026 · Vue Surface : la marée change en douceur** — l'image de l'eau se fondait en 2,5 s, mais l'écume et les reflets sautaient d'un coup : l'eau se calme, la carte des matières change, l'eau repart (1,8 s). La démonstration de marée de la prise en main anime aussi l'eau de la marée montrée.
- **Marées contrôlées** : 12 planètes, 12 états chacune ; l'animation suit l'eau de la marée en cours.
- **État** : voir la fin de D1759.

**D1755 · 24/12/2026 · Vue Surface : pas de nuit ordinaire, une éclipse qui annonce le saut court** — Preda : « la nuit garde la pour les jours ou la planete es aligner avec une autre, sa cachera l'astre et sa sera un signal de jump hyperespace court ». Remplace l'essai du jour et de la nuit.
- L'ombre suit la fenêtre de saut court de D1563 : elle entre à l'ouverture en une dizaine de minutes, couvre la planète pendant tout l'alignement, ressort à la fermeture (accord de Preda le 24/12 : « elle doit duréer le temps de l'alignement »). Contrôlé : 8 000 instants comparés dans le jeu, aucun désaccord avec la durée des sauts.
- La barre de la carte l'écrit (« Éclipse · saut court vers Aliare 1 h 12 ») ; un clic mène à la vue Espace. Pas d'éclipse pendant la prise en main, ni sur les planètes sans orbite de saut.
- Fréquence : sur Teide, deux par jour environ, de 3 à 4 h (28 % du temps) ; Aliare 45 %, Celean 40 %. Rien que du dessin. Le repli 2D garde seulement le texte.
- **État** : acceptée par Preda le 24/12 ; envoi, voir la fin de D1759.

**D1756 · 24/12/2026 · PROPOSITION, à valider par Preda : marais visibles, seconde version** — les marais (code 8 des grilles, D166) bloquent les flottes au sol, mais les images des cartes ne les montrent pas. Première version refusée (« le marais roseaux je trouve sa degeulasse »). Nouvelle version : chenaux qui serpentent, touffes en relief, sable mouillé, aux couleurs de chaque planète ; sable mouvant sur Aliare.
- **Reste à faire si c'est oui** : donner leur emplacement à la carte. Le moteur ne retient que « bloqué », sans distinguer un marais d'une montagne ; l'essai lit les grilles d'origine. Un petit fichier par planète suffit.

**D1757 · 24/12/2026 · Réglage « Animations de la carte », et une carte moins gourmande** — Preda : « toute ces animations doivent ralentir enormement le joueur non ? il faudra disposer d'un reglage pour pouvoir les desactiver ».
- Une case dans les réglages du joueur (smartphone sur PC, menu du compte au téléphone), propre à l'appareil. Coupée : une image fixe, plus aucun calcul d'animation à l'arrêt ; l'éclipse avance d'une image par minute.
- 30 images animées par seconde au lieu de 60 quand la carte est arrêtée ; en mouvement, rien ne change. La carte ralentit aussi d'elle-même si le processeur ne suit pas (avant : la carte graphique seulement).
- **Mesures** (1920 × 1080). Processeur ralenti 6 fois : 69 → 35 % d'un cœur avec animations, 14 % sans. Carte graphique (RTX 2080 Super) : 0,15 ms par image, 0,18 avec les marais, 0,21 avec l'éclipse en plus. Sans carte graphique : la page reste fluide, la carte descend d'elle-même à 18 images par seconde. Pas essayé sur un vrai petit PC ni un vrai téléphone.

**D1758 · 24/12/2026 · Vue Surface : l'eau bouge, la forêt non** — Preda : « ok pour l'animation de l'eau, mais pas la foret. ok pour l'eclipse, elle doit duréer le temps de l'alignement avec l'autre planete ».
- Plus aucun mouvement dans la végétation : arbres, herbe, touffes des marais. Contrôlé : aucun écart entre des images espacées sur la forêt. Le calque de la forêt n'est plus lu pour l'animation.
- Les effets (dangers) attendent encore l'avis de Preda : dix-neuf films numérotés dans `maquettes/surface-effets`.

**D1759 · 24/12/2026 · PROPOSITION, à valider par Preda : les dix-neuf effets de la carte refaits** — Preda : « Les dix faibles / Je refais les six ratés et les quatre trop discrets », puis « améliore tout les effets », « une qualité digne d'un jeu triple A, vérifie sur plusieurs endroits différents aussi ».
- Refaits ou repris : les dix-neuf. Fumées, nuages et poussières ont un volume éclairé du nord-ouest, une ombre au sol, et partent avec le vent ; la boue, la roche et la poussière prennent la couleur du pays.
- **En mer aussi** : nappe en feu, sillage des vers, vagues du séisme, boue de la crue, nappe toxique. Un éboulement recouvert par la marée laisse dépasser ses gros blocs.
- **Contrôlé** : dix-neuf effets sur mer, désert, forêt et montagne de Teide ; les dix-neuf aussi sur Aliare ou Celean ; douze ensemble de jour et pendant l'éclipse ; trois qualités, animations coupées (image fixe), 1024 × 768, 1366 × 768 et téléphone simulé.
- **Coût** (RTX 2080 Super, 1920 × 1080, zoom proche) : 0,01 à 0,11 ms par image et par effet, l'éboulement étant le plus cher. Préparation d'un effet à sa première apparition : 0,1 à 1 s, sans bloquer la carte. Pas essayé sur un vrai petit PC ni un vrai téléphone.
- **Films avant et après** : `maquettes/surface-effets/index.html`.
- **Six effets repris le 25/12 sur les retours de Preda** (« inondation etait mieux avant », « fumée de polution pas besoin de feu », « la radiation on dirai un lac acide », « le seisme es vraiment pas beau », « l'eboulement peut encore progresser », « l'impact pas besoin de faire la meteorite ») :
  - **Séisme** : les gouffres creusés sont refusés aussi (Preda, 25/12 : « le seisme c'est toujours autant degeulasse »). Autre idée : plus aucune fissure ni trou, trois longues ondes partent de l'épicentre et soulèvent le terrain lui-même, éclairé comme un relief ; un voile de poussière de la couleur du pays (blanc sur la neige) les suit. En mer, la même houle, qui déferle par places.
  - **Radiation** refaite : plus de bassin, une terre morte et vitrifiée, des débris qui luisent ; un lac pris dans la zone est à sec.
  - **Éboulement** en relief : niche profonde, coulée de terre et de roche, troncs arrachés dans les régions boisées.
  - **Impact** : le cratère seul, plus de météorite. **Fumées** : plus aucun feu, puis un grand nuage (D1766). **Inondation** : celle du 24 au soir.
  - Lisibles dès le zoom K4 (`loin()` et `uFinesse` grossissent les grandes formes). Vus sur Teide, Aliare et Celean, trois qualités, 1024 × 768 et 390 × 844, animations coupées. Coût : 0,01 à 0,13 ms par image et par effet (le nuage à part, D1766) ; préparation 0,1 à 1,1 s. Films : `maquettes/surface-effets/six/index.html`, et `deux/index.html` pour le séisme et le nuage. Aspect à valider par Preda.
- **Retour de Preda, 25/12 au matin** : « oui c'est bon je valide le seisme et le nuage de pollution (bien que j'aurai aimé qu'il laisse a quelques endroit un peut de transparence pour juste discerner le relief. maintenant focalise toi sur deux autres », puis « tu poursuivra l'amelioration des autre effet apres, en t'autocritiquant afin d'atteindre une qualité de jeu triple A ». **Onze effets refaits le 25/12, aspect à valider** :
  - **Vers** : un seul grand ver annelé jaillit gueule ouverte, passe en arche, replonge et laisse un sillon. **Ver qui surgit** : un corps dressé hors d'un trou, qui se balance. **Éboulement** : un versant effondré, parois en gradins, coulée, blocs entiers.
  - **Tempête, nuage magnétique, pluie, neige** : une même matière de cumulus (`AMAS`), éclairée du nord-ouest, que la foudre allume du dedans. **Neige** : congères en relief et flocons étirés par le vent. **Vent fort** : tourbillons, front de poussière prise au pays (embruns en mer, poudre sur la neige), filets d'air.
  - **Explosion** : la fumée en cinq volutes ; **brouillard** : un banc de brume rond ; **radiation** : l'épave d'un réacteur crevé au fond de son cratère, la terre morte autour, sa vapeur sous le vent. Inondation, séisme, cyclone, aurore, incendie, coulée et impact : inchangés.
  - Coût ajouté par effet, en 1920 × 1080 sur RTX 2080 Super : 0,01 à 0,19 ms par image. Vus en forêt, désert, mer, banquise et neige, en trois qualités, pendant l'éclipse, en 1024 × 768 et 390 × 844. Films : `maquettes/surface-effets/neuf`. **Pas encore envoyés sur le test.**
- **Retours de Preda du 25/12 au soir** : acceptés, brouillard, radiation, neige (« sa peut aller »). Règle : rien de ce qui tombe d'un nuage (pluie, foudre) ne se dessine devant lui. Repris, aspect à valider, pas envoyés : tempête, pluie, nuage magnétique, vent fort, explosion, éboulement, vers, ver qui surgit, nuage de pollution.
- **Suite des retours de Preda du 25/12 au soir** : « l'explosion c'est nul on va la retirer » : la zone de danger « Explosion » n'existe plus (données, événements de la Capitale, dessins, textes). Le tirage des dangers change donc à la mise en ligne : ceux en cours sur les cartes seront remplacés. Restent dix-huit effets dessinés. Neige et brouillard acquis. Ver qui surgit, éboulement, nuage de pollution, tempête, pluie, nuage magnétique, vent fort et radiation repris, aspect à valider. Coût au zoom 8 (RTX 2080 Super, 1920 × 1080, carte seule 0,095 ms) : 0,15 à 0,40 ms par image, 0,69 pour le nuage de pollution. Essais du moteur : 1 324 réussis.
- **Ver qui surgit et radiation refaits, 25/12 au soir** : ver en volume 3D calculé sur la carte graphique, cycle de 15 s ; radiation sans cercle ni fumée. Coût au zoom 8 : +0,11 ms pour le ver, +0,06 ms pour la radiation. Envoyés sur le site de test le 25/12 (`2f117977`), avec l'accord de Preda. Aspect validé par Preda le 25/12 au soir ; le halo rouge des hordes est gardé tel quel.
- **État (D1750 à D1759, et D1766)** : envoi sur le site de test accordé par Preda le 25/12 (« quand tu a terminer il faudra verifier et envoyer le cas echeant », pour cet envoi seulement), réunie avec `main` `7862cecf`, panneau d'essai retiré. Les marais (D1756) ne sont pas affichés : avis de Preda et emplacement réel attendus ; au printemps, leurs mares ont des bords anguleux.

**D1760 · 24/12/2026 · Pages PC : les défauts de l'audit et l'action remontée (branche `pages-pc`, dossier `code-pages`)** — Preda : « Étapes 1 et 2 ». Audit : `AUDIT-COLONIE-METROPOLE-CAPITALE.md`.
- **Neuf défauts corrigés** : « Commander » lisible dans toutes les boutiques, boutons du Lance-missiles, noms techniques, doublons du stockage de la Fonderie, places libres restantes (D1551), « Prêt » du Périmètre, couleurs de Sellr (hausse verte, baisse rouge), « 1er », état de la Façonneuse. Le dixième (Le Bazar « Provisoire ») était une erreur de l'audit : seuls les administrateurs voient cette mention.
- **L'action** : les onglets restent en haut quand la page défile. « Fabriquer » s'affiche dans leur barre tant que son bouton est hors de l'écran, donc dès l'ouverture (343 px au lieu de 1 130 à l'Assembleuse, en 1366 × 768).
- Les demandes (commande spéciale, commandes des compagnies) sont repliées sur une ligne. À la Capitale, la barre des services reste en haut. À la Métropole, les boutiques passent avant les chiffres de la ville.

**D1761 · 24/12/2026 · Chantiers planétaires, Gare, Composants de la Capitale, Refonte et catalogues refaits** — Preda : « tu pourra enchainer sur 3 4 et 5 ».
- **Chantiers planétaires** : une liste par lieu et un seul panneau de don, au lieu d'un formulaire par chantier (6 634 → 2 102 px, 278 → 59 boutons).
- **Gare** : trois onglets (Train, Ravitailler, Fret) et le convoi en images.
- **Usines de la Capitale** : page supprimée, tout est dans l'onglet Composants ; `/capitale/usines` y mène.
- **Fonderie** : la Refonte est une carte par métal. **Catalogues** : les petites familles se rangent côte à côte (Defense Steel 4 247 → 3 549 px).

**D1762 · 24/12/2026 · Un seul style d'onglets, un seul fond de photo** — même dessin d'onglets sur toutes les pages (`.onglets-page`). 26 photos d'objets à fond clair ont le fond bleu nuit des autres (mêmes noms, mêmes tailles ; liste dans `IMAGES.md`). Reste : une photo propre à chaque arme, munition et armure, au choix de Preda dans `IMAGES-ARMES-A-CHOISIR.md` (rien n'est téléchargé).

**D1763 · 24/12/2026 · La page montre l'état du bâtiment** — bannière froide à l'arrêt, chaude en production. À 100 % d'état, le mot suffit : ni chiffre ni barre.
- **Fonderie, Façonneuse, Assembleuse, Constructeur** : leur scène 3D passe du bas de la page à la bannière (PC seulement ; elle reste en bas au téléphone). Preda : « il faut pas optimiser le chargement ? ». Donc : image fixe d'abord ; rendu 3D chargé après la page, seulement si l'atelier produit ; 24 images par seconde ; qualité Haute si une image tient en 10 ms, sinon Moyenne, légèrement adoucie.
- **Jamais de 3D** (image fixe) : animations réduites, économie de données, moins de 4 cœurs ou de 4 Go, ou image qui coûte plus de 10 ms à la carte graphique.
- **En pause** hors de l'écran, onglet caché, et après 90 s sans geste. PROVISOIRE : 10 ms, 90 s, 24 images.
- **Mesuré** (RTX 2080 Super, 1366 × 768, avant et après en alternance) : poids de la page inchangé (Fonderie 3 332 → 3 334 Ko, Constructeur 3 624 → 3 558 Ko) ; processeur inchangé ; carte graphique environ 10 → 20 % et 7 W de plus pendant l'animation ; en pause, plus aucun dessin.

**D1764 · 24/12/2026 · Refaire** — chaque atelier garde ses trois dernières fabrications et les relance d'un clic, avec ce que la base a en stock ; la commande va dans la file si l'atelier travaille. Liste gardée sur l'appareil, pas sur le serveur : elle ne suit pas le joueur du PC au téléphone.
- **Technique** : écrans seulement, ni moteur ni serveur ni migration. Nouveaux fichiers : `lib/principal.svelte.ts`, `lib/refaire.svelte.ts`, `lib/scenes/choix.ts`, `SceneBanniere.svelte`, `Convoi.svelte`, `Demandes.svelte` ; `Usines.svelte` supprimé. À réunir avec soin : `code-vitesse` (D1915) modifie `SceneFonctionnement.svelte`.
- **Vérifié (D1760 à D1764)** : contrôle des écrans sans erreur ni avertissement ; pages touchées vues en 1024 × 768, 1366 × 768, 1920 × 1080 et téléphone simulé, prise en main comprise (étape 21) ; endormissement et réveil de la scène mesurés. Les quatre scènes vues en production, « Refaire » relancé d'un vrai clic. Pas fait : vrai téléphone, petit PC.
- **État** : envoi sur le site de test accordé par Preda le 24/12 (« tu peut envoyer », pour cet envoi seulement), avec D1765 et les textes des ruches (D1322) ; réunie avec le Trader (`3255ed7c`), copie propre construite et pages revues. Aspect à valider.

**D1765 · 24/12/2026 · Une photo propre à chaque arme** — accord de Preda pour les images libres. Dix-neuf photos nouvelles chez Defense Steel (six munitions, trois plaques, deux armures, quatre armes, sac à dos, réacteur dorsal, T-Chaos et T-Héros). La Plaque légère et l'Armure légère gardent leur photo : elles sont désormais seules à la porter, et les propositions étaient moins bonnes.
- **Poids** : 0,3 Mo en tout, chargées seulement quand l'objet s'affiche. Sources et licences dans `IMAGES.md`. PROVISOIRE : choix des images, à juger par Preda.

**D1766 · 25/12/2026 · VALIDÉE par Preda le 25/12 · Le nuage de pollution cache les flottes aux Superviseurs, en vol comme au sol ; des trouées ajoutées le 25/12 laissent deviner le relief, dessin seulement (branche `surface-nuit`)** — Preda : « la fumée de pollution doit etre un nuage assez consequent pour pouvoir l'emprunter avec une flotte afin d'etre pas vue par les superviseur, il doit surtotu apparaitre non loin des structure gouvernemental ».
- **Avant** : la fumée cachait déjà ce qui roule sur 120 unités (D1841), mais n'était dessinée que sur 34 : le joueur ne pouvait pas le savoir.
- **Règle** : le nuage fait 170 unités de rayon (34 km de large) et cache sur cette même taille : ce qu'on voit est ce qui cache. Choix de Claude, à confirmer : il cache aussi ce qui vole, comme la tempête. Le malus de 15 % de précision ne change pas ; il touche seulement plus de combats, le nuage étant plus grand.
- **Où** : 85 fois sur 100 (`pres_etat_pct`), il naît contre un Superviseur, une Métropole ou la Capitale, à 1 à 1,5 rayon, sans les recouvrir. Son tirage est à part : les autres dangers gardent leur place et leur heure. Mesuré : un nuage présent environ 28 % du temps sur chaque planète.
- **Carte** : les structures de l'État et les missions restent visibles sous un nuage ; les autres repères y sont masqués, comme avant. Sans carte graphique, une image du même nuage, à la même taille.
- **Coût** (RTX 2080 Super, 1920 × 1080) : 0,15 ms par image vu de loin, 0,62 ms quand il remplit l'écran : l'effet le plus cher de la carte, la qualité automatique compense sur un petit PC. Le séisme coûte 0,01 à 0,04 ms.
- **Vérifié** : essai `la_fumee_nait_pres_de_l_etat_et_cache_les_flottes` sur les trois planètes, tous les essais du moteur et du serveur, trois qualités, éclipse, sans carte graphique. PROVISOIRE : taille, chance et durée (Q-K357).

**D1748 · 25/12/2026 · Badges : 145 de plus dans le jeu, 274 en tout** — Preda : « tu peut integrer les nouveau badges », puis « il y en a eu d autre entre temps que tu peut integrer aussi ». Les 80 de D475 (lots 4 à 7) et les 65 de D479 (lots 8 et 9). Le lot 10 (D480) suit dans D1749.
- **Tous automatiques.** Le jeu en compte 274 : 233 qui tombent seuls, 41 de l'équipe d'animation ; 19 à paliers, 35 cachés. Textes, conditions, indices et seuils : ceux du catalogue, vérifiés un par un.
- **Quatre façons de tomber** : un événement du journal ; un total que la base tient déjà ; un **geste du colon**, une fois accepté par le jeu ; une table du serveur (raids, courses, colis, dons, Comptoir, loterie, réglages, classements, âge du compte). Aucun compteur nouveau, aucune migration.
- **La prise en main n'en donne pas**, sauf « Mode d'emploi », qui récompense justement de la passer.
- **Choix PROVISOIRES du Code** : « La photo » suit la photo quotidienne des classements, aux dix premiers de chaque planète, jamais avec zéro point ; « Pile à l'heure » ne compte pas une course pillée ; « La clé sous le pot » demande trois raids où quelque chose a été pris ; « Je le savais » : une vente au moins une fois et demie le prix d'achat ; dates et heures de Paris.
- **À savoir** : un badge gagné s'écrit au Canal Radio juste après l'événement qui l'a donné ; le dernier message n'est donc plus toujours l'événement lui-même.
- **Vérifié** : tous les essais après réunion avec D1859 (moteur 1 320, serveur 293), dont un par famille de badges, juste sous et juste au seuil, et la prise en main jouée de bout en bout sur les trois planètes sans aucun badge. Écrans vus en 1366 × 768, 1024 × 768 et au téléphone : Dossier (obtenus et à découvrir), dossier d'un autre colon, panneau d'essai, wiki ; 274 images affichées, aucun texte coupé.
- **État** : branche `badges-2`, dossier `code-badges`, réunie avec D1859, envoyée sur le site de test avec D1749. Seuils provisoires : Q-BAD9 à Q-BAD16.

**D1749 · 25/12/2026 · Badges : « Foi, cartes et dynamite », 45 de plus, 319 en tout** — Preda : « Ajoute aussi les 45 » ; « je programme d'abord "Foi, cartes et dynamite", puis j'envoie le tout sur le test ». Accord sur D480 et pour cet envoi sur le site de test (D1748 et D1749), pas pour la production.
- **Le compte** : 319 badges, 267 automatiques, 52 de l'équipe d'animation (11 de plus, pour le jeu de rôle), 20 à paliers, 35 cachés.
- **Un nouvel endroit où les badges tombent** : la fin d'un combat (`badges::au_combat`, appelée une fois par combat gardé). La base retient l'instant de sa dernière défaite, pour « Tête baissée » ; aucune migration.
- **Choix PROVISOIRES du Code** : « Vous avez du feu ? » demande la tempête, le brouillard ou la neige, pas la pluie ni le vent ; « Et alors ? » et « Vue dégagée » ne comptent ni la ruche, ni les tourelles, ni la colonie comme des combattants ; « Réponse courte » demande que le premier raid ait pris quelque chose ou fait tomber la colonie ; « Le faux ami » regarde les 50 derniers cadeaux du destinataire ; « La place est prise » suit la photo quotidienne des classements, jamais avec zéro point.
- **Vérifié** : tous les essais (moteur 1 324, serveur 294), dont chaque badge de combat juste au seuil et juste en dessous, une phrase du Canal Radio envoyée au vrai serveur, un raid rendu dans la journée ; les 319 fiches comparées au catalogue, sans écart ; écrans en 1366 × 768, 1024 × 768 et au téléphone.
- **Essai fragile, sans rapport** : `une_flotte_en_couverture_defend_la_voisine` échoue environ une fois sur dix près d’une marée (la mer coupe la route du bastion).
- **État** : en ligne sur le site de test le 25/12 (`6b4d73e`). Seuils provisoires : Q-BAD17.

**D1767 · 25/12/2026 · Carte Surface libre, et affaires de l'État réservées** — Preda : « ça ne doit pas automatiquement me sélectionner la flotte, je dois pouvoir naviguer librement » ; « si ma flotte ne peut pas se déplacer ça ne sert à rien de me proposer de soutenir » ; « c'est une info exclusive au joueur logistique et au compte admin ».
- **Carte** : un clic sur un lieu ne choisit plus de flotte (l'ouverture d'office de D1572 est retirée, sauf pendant la prise en main). Soutenir, Livrer et Nettoyer ne sont proposés qu'à la flotte choisie, si elle est sur place ou peut y aller, et à celles déjà engagées.
- **Qui voit quoi** (`client/src/lib/acces.ts`) : état, ravitaillement, rations, contre-mesures et page des bastions, production des structures de l'État : ligue Logistic et comptes d'administration. Cours du jour sur la carte : ligue Trader et administration. Trajet et cible d'une horde : le colon visé et la ligue Support. Un bastion infesté reste visible de tous.
- **Aussi** : plus de « Contenu estimé » sur une épave ; la serre ne dit que ce qu'elle vend cette saison ; la bande des lettres continue au-dessus des boutons de vue.
- **Choix PROVISOIRES du Code** : les prix de Sellr et les besoins du jour de la Capitale restent visibles de tous, il les faut pour vendre et livrer ; l'interface cache, le serveur envoie encore les données.

**D1768 · 25/12/2026 · Relevé des TX, et retouches d'écrans** — demandes de Preda du 25/12.
- **TX** (en haut) ouvre `/dossier/transactions` : les 60 derniers mouvements, avec motif et solde. Le moteur les note par l'écart du solde (`crates/moteur/src/transactions.rs`), sans migration ; le relevé commence à la première visite. **Dégâts** ouvre le Chantier. Pendant la prise en main, rien ne change.
- **Labo** : une profondeur ne se montre qu'une fois la précédente faite. **Périmètre** : les munitions dans Fonctionnement. **Téléphone** : plus de Tiki Bar.
- **Canal Radio** : dix derniers messages par fréquence, les autres disparaissent au bout de 24 h (à l'affichage).
- **Véhicule** : Navigation, Générateur, Stockage, Cuve, Atelier, Poste de combat, Moteur, Quai toujours en bas ; un équipement manquant tient sa place.
- **Badges** : en tête du Dossier, sans « À découvrir ».

**D1769 · 25/12/2026 · Vue Espace : ma planète tout de suite** — Preda : « ma planète met du temps à s'afficher ».
- L'arrivée de 5,6 s ne se joue plus qu'une fois par appareil (avant : une fois par visite) ; ensuite la vue s'ouvre posée sur la planète. Ses programmes graphiques et son image passent avant ceux des autres. L'aspect ne change pas ; même retouche dans `maquettes/audit-ui/v4/sources/espace_moteur.js`.
- **Mesuré** sur ce PC, navigateur neuf : la planète prête à environ 1,6 s, contre 2,1 à 2,5 s suivies de l'arrivée ; à la réouverture, 0,05 s contre 0,12 s.
- **Vérifié** (D1767 à D1769) : essais du moteur et du serveur, écrans en 1366 × 768, 1024 × 768 et au téléphone, quatre ligues, huit étapes de la prise en main. Horde d'essai : un Worker ne voit ni son trajet ni sa cible, un Support voit les deux. Réunie avec D1860 à D1863 : dépannages, entretien et escorte entrent aussi au relevé des TX.
- **État** : envoyée sur `main` le 25/12 (`97fdbbda`), avec l'écran des colis (D1864), accord de Preda (« regarde si tu peux grouper et envoie »).

**D1770 · 25/12/2026 · Sellr n'achète que du minerai** — Preda : « on ne devrait pouvoir y vendre que du minerai ; actuellement je peux vendre des plaques et des pompes ».
- Sellr ne reprend que le minerai et la roche. Lingots, pièces, ferraille, machines, kits et équipements se revendent à **AstroCasse**, au même prix qu'avant (liste « Rachat » sous son catalogue). Agency, le Bazar et Defense Steel ne reprennent toujours rien (D1128, D1444).
- **Choix PROVISOIRES du Code** : AstroCasse ; les denrées, le compost et les épluchures ne se revendent plus à personne (Q-K366).

**D1771 · 25/12/2026 · Les compagnies ouvrent sur leur catalogue** — Preda : « afficher en premier leur catalogue et pas leur service ». LePlein et le Centre de Recyclage compris ; chez Open Security et Agency, les locations passent après le catalogue.

**D1772 · 25/12/2026 · Plus d'embuscade** — Preda : « je ne veux pas de fonctionnalité embuscade ». D691 est retirée partout (ordre, serveur, textes ; migration **0099**). Couper la route d'un pillard ou d'une horde reste. Le badge « derrière le buisson » s'obtient en interceptant.

**D1773 · 25/12/2026 · Hordes terrestres hors radar cachées** — Preda : « je ne dois pas voir les hordes terrestres si elles ne sont pas dans le radar de mes flottes ou colonie ».
- Carte et choix de cible d'un missile : une horde au sol ne se voit que dans le rayon de la colonie, d'une flotte ou d'une plateforme de surveillance du joueur. Une horde aérienne se voit toujours.
- **PROVISOIRE** : l'approche d'une horde sur la page d'un bastion (ligue Logistic) et les alertes ne changent pas ; l'interface cache, le serveur envoie encore les données.

**D1774 · 25/12/2026 · Éclipse : la carte s'ouvre de nuit** — Preda : « il faudrait qu'elle me mette direct nuit ». Plus de fondu, et le terrain simple du début porte aussi l'ombre.

**D1775 · 25/12/2026 · Le stockage s'améliore, le Quai donne la vitesse** — Preda : « il faut pouvoir améliorer son stockage dans les véhicules ; le quai des véhicules détermine à quelle vitesse on charge / décharge ». Répond à Q-K335.
- Bouton « Améliorer le stockage » toujours montré (à la base, flotte arrêtée). Le Quai s'améliore aussi.
- Un Quai de niveau 1 passe **25 kg par seconde** (28 au niveau 2) ; les Quais d'une flotte s'ajoutent. La cargaison est à bord tout de suite, mais la flotte reste « Au Quai » : un départ attend la fin, un raid est refusé. Rien ne change pendant la prise en main. Vitesse PROVISOIRE.

**D1776 · 25/12/2026 · Barre de stockage** — Preda : « une barre qui montre à combien de % je suis ou que je dépasse ». Sur la page de la flotte : le pourcentage, et la part en trop en rouge au-delà du repère des 100 %.

**D1777 · 25/12/2026 · Ramasser ce qui tient** — Preda : « ça me marque plus de place en soute alors que j'ai 410 / 500 kg ».
- **Cause** : le butin grandit avec le niveau du colon ; dès qu'il dépassait la limite de surcharge à lui seul, tout était refusé, appels de détresse comme épaves. La flotte prend maintenant ce qui tient, surcharge comprise, sans jamais dépasser ce qu'elle soulève.
- **Mesuré** (simulateur, 45 jours) : trouvailles de 816 à 1 182 pour le joueur le plus assidu ; niveau de base 151 contre 154, mais caisse de 520 000 à 870 000 TX. Pour un joueur régulier, ventes par jour de 21 500 à 23 900 TX. Côté Worker, chiffres identiques.

**D1778 · 25/12/2026 · Survivants aux Résidences** — Preda : « ramenés à la Capitale, à la Métropole ou dans les Résidences ». Les Résidences les accueillent, même prime.

**D1779 · 25/12/2026 · Écran de récompense d'un badge** — Preda : « un écran de récompense qui apparaît et qui met en valeur le badge que j'ai obtenu ». Le badge en grand, son nom, son texte ; plusieurs se suivent ([Entrée], [Échap] ferme tout). Il attend la fin d'un combat rejoué ou d'une fenêtre ouverte. Un appareil neuf ne rejoue pas les badges déjà obtenus.

- **Vérifié** (D1770 à D1779) : essais du moteur et du serveur, simulateur, écrans en 1366 × 768, 1024 × 768 et au téléphone, ouverture de la carte filmée pendant une vraie éclipse.
- **État** : envoyées sur `main` le 25/12 (`d5fe9cca`), accord de Preda (« Envoie sur le test ») ; site de test contrôlé.

**D1780 · 26/12/2026 · Marais : un simple décor** — Preda : « garder les marais », vert trop vif à corriger, vrais emplacements ; puis « simple décor », sans toucher aux déplacements.
- **Où** : quatre marais fixes par planète, sur des rives que la marée recouvre, loin des bases et des autres lieux (`client/src/lib/marais.ts`). À découvert l'été, souvent noyés l'automne, absents l'hiver. Les cases « marais » des grilles ne servent pas : elles changent de place à chaque saison et à chaque marée.
- **Sans effet** : le moteur ne les connaît pas, les flottes passent dessus. Pas de marais sans carte graphique (repli 2D).
- **Aspect** : herbe terne par plaques, bords rongés, clairières ; couleurs propres à chaque planète, Aurele, Lazuria et Opaline comprises (pas encore vues en jeu : planètes non ouvertes).
- **Vérifié** : 1366 × 768, 1024 × 768, téléphone, animations coupées, carte graphique perdue puis rendue ; environ 0,15 ms de plus par image sur ce PC.
- **État** : sur le site de test le 26/12 (`2eaa0184`).

**D1781 · 26/12/2026 · Les imprévus sont des histoires.** Preda : « il ne me convienne pas », « certains de ces choix puisse avoir des conséquences plus tard (inspire-toi de Until Dawn / Life is Strange) ». Remplace le contenu de D1537 ; le rythme de D1546 (un par jour, au retour) ne change pas.
- Treize histoires, 51 scènes. Une réponse peut appeler une autre scène un à quatre jours plus tard, laisser une marque, ajouter une phrase à une autre histoire ou y ouvrir une réponse de plus (bord doré).
- Quand toutes les histoires sont finies : **la Longue Nuit**. Ceux que le joueur a aidés viennent, ceux qu'il a trahis se vengent ; « Tenir le mur » dépend des amis moins les ennemis (paliers à 3 et 6). Le lendemain, **l'aube** dit ce que chacun est devenu, puis tout recommence, avec une impression de déjà-vu.
- Seul le prix est écrit sur la réponse ; gains, risques et chances se découvrent (avant : tout était affiché). Une réponse au moins ne coûte rien. Pas de punition hors de l'état et des dégâts.
- Les réponses qui donnent un badge (D1748) sont gardées. Règles : `donnees/incidents.toml` ; chiffres PROVISOIRES.

**D1782 · 26/12/2026 · Une scène illustrée par imprévu.** Preda : « une petite illustration de la scène comme les pubs ». Les images des pubs (`maquettes/pubs/images_creees`), une par scène et une autre pour certaines issues ; l'avant-plan découpé s'approche plus vite que le décor, avec braises, neige ou poussière. Rien ne bouge hors de l'écran ni pour qui a demandé moins d'animations. Copies en 1280 × 720 dans `client/src/images/imprevus` (6,3 Mo, chargées scène par scène).

**D1783 · 26/12/2026 · « Mes choix »**, sous-page du Dossier : chaque histoire scène par scène, ce qui reste à venir en noir, et le nombre d'issues déjà vues.

Mesuré au simulateur (Teide, 60 jours, huit profils, avec et sans imprévus) : niveau de base égal à un près (Raider +4), étapes de progression proches. Vérifié en 1366 × 768, 1024 × 768 et au téléphone.

**D1784 · 26/12/2026 · Imprévus : papillon, univers, images des issues.** Preda : « met un papillon comme symbole pour "On s'en souviendra." », « que tout colle à l'univers du jeu, et bien illustré ».
- **Papillon** : dessin maison (`Papillon.svelte`), il bat des ailes puis se pose ; immobile pour qui a demandé moins d'animations.
- **Univers** (LANGUE-PREDACIENNE, D442, D443) : les ROBX ne parlent plus, ils font des choses que personne n'a ordonnées, et l'Édit du Silence les menace ; CALOS-92 parle froid et numéroté ; un Synthétique a des souvenirs humains et la politesse d'Éternité ; Sœur Maëva vouvoie et dit « Génératrice » ; ce sont les Marines qui baptisent, se chauffent et ont faim.
- **Images** : 73 issues sur 194 ont leur propre image (18 avant), les autres gardent celle de la scène.
- **Maquette pour valider** : `maquettes/atelier-idees/imprevus` (http://localhost:5204), faite depuis les vrais fichiers du jeu. Toutes les issues sont atteignables (2 284 parties jouées au hasard, 24 à 35 jours par partie sur un essai de 60).
- Personnages nouveaux, à valider par Preda : Josse, Odile, Biscotte, Palissade, le matricule Dix-sept.

**D1786 · 26/12/2026 · Imprévus : rappel du contexte, histoires et gains crédibles.** Preda : « vu que les histoires s'étalent sur plusieurs jours réels, il faut rappeler le contexte », « il y a quand même des choses surréalistes, pas crédibles ni logiques, surtout sur les récompenses. Comment une personne peut rapporter 420 kg de minerai ? ». Corrige D1784.
- **Pas plus long qu'un tweet** (Preda, le même jour : « il y a beaucoup trop de texte, ça doit être pas plus long qu'un tweet, les gens ne liront pas ») : rappel, scène et réponses tiennent ensemble en 280 signes (228 au plus) ; un résultat, en 90. Un essai du moteur refuse plus long.
- **Le rappel** : une phrase en tête de chaque suite, avec le jour (« Il y a 3 jours ») et l'image du choix dont elle vient (`rappels` dans fr.json). Un premier essai rappelait toutes les étapes : trop long, retiré.
- **La Longue Nuit** n'affiche que des noms, en rouge ceux qui manquent ou trahissent ; l'aube, quatre phrases au plus.
- **Règles d'écriture** : rien de surnaturel ; un gain dit qui paie et pourquoi ; à pied, on ne rapporte que ce qui se porte ; une réparation dit qui l'a faite, un dégât dit d'où il vient ; jamais de chiffre en kg ou en TX dans une phrase (ils montent avec le niveau).
- **Quantités aux vrais prix du jeu** : une plaque pèse 32 kg et vaut 90 TX. Avant, 25 plaques s'achetaient 200 TX et une pelle coûtait 4 plaques. Chiffres PROVISOIRES.
- **Réécrits** : les 51 scènes, avec la même trame (mêmes histoires, mêmes personnages, mêmes images). Exemples : le fichier « daté de demain » devient une ombre sur une photo aérienne, la Centrale ne parle plus (un vieil enregistreur), la plaque chaude est radioactive.
- Nouvelle marque `frere_sauve` ; `palissade_reste` retirée.

**D1785 · 26/12/2026 · Sellr reprend aussi les coulées de la Fonderie** — Preda : « Sellr doit pouvoir accepter la vente des produits issus de la Fonderie ». Précise D1770.
- Sellr rachète les lingots de fer (41,6 TX), de cuivre (64 TX) et d'alliage (40 TX), sur toutes les planètes. Les prix ne changent pas ; AstroCasse les reprend toujours, au même prix.
- Les coulées de forme (disque, carré, étoile, moulin) ne se vendaient nulle part : elles se vendent maintenant aux deux, au prix et au cours de leur lingot.
- Pièces de la Façonneuse, machines, équipements et ferraille restent chez AstroCasse.
- **OreBay et CashCaillou** aussi (Preda, 26/12 : « orebay et cashcaillou aussi »), un peu plus cher que Sellr : fer 43 et 42 TX, cuivre 65 et 68, alliage 41 (prix PROVISOIRES).
- **Vérifié** : essais du moteur, du serveur et du simulateur ; vraie vente d'un lot de lingots et de coulées (683 TX bruts, 527 nets), une plaque refusée ; 1366 × 768, 1024 × 768 et téléphone.
- **État** : sur le site de test le 26/12 (`fde9e23e`, `/api/sante` lu).

**D1788 · 26/12/2026 · Chaque entreprise de la Métropole suit un bâtiment de la colonie** — Preda : « chaque entreprise sera en lien avec un bâtiment de la colonie, elle partagera la même couleur et un symbole proche, et vendra ce qu'a besoin le bâtiment » ; « périmètre c'est rouge, donc j'ai besoin de l'entreprise qui est couleur rouge ». Revient sur D1444 (pompes chez Agency).
- **Fixé par Preda** : Commandement = Latter Electronics ; Entrepôt = LePlein ; Excavation = Coop Minière ; Raffinerie = Sellr ; Périmètre = Defense Steel ; Recycleur = Centre de Recyclage ; Caserne = Open Security. Hors catégorie : Repair, Comptoir, Agency, Bazar, Tiki Bar.
- **Choisi par Claude, PROVISOIRE (Q-K369)** : Centrale = CoyoTech ; Spatioport = AstroCasse ; OreBay et CashCaillou = Raffinerie, comme Sellr.
- **Couleur** : lue dans `BATIMENTS` (`lib/icones.ts`), jamais recopiée. Les hors catégorie et les quartiers n'ont plus de couleur. **Symbole** : celui du bâtiment avec un détail propre à l'entreprise. Le nom du bâtiment est écrit sous celui de l'entreprise.
- **Rayons déplacés, aux mêmes prix** : pompes, chaudières, turbines (Agency) et les trois outils de la Centrale (Bazar) vers CoyoTech ; Marines, armes, sacs, bottes, réacteurs, rations (Defense Steel) vers Open Security ; blindages (Defense Steel) et atelier de véhicule (CoyoTech) vers AstroCasse ; kits du Radar et du Lance-missiles vers Agency, qui a tous les kits ; bras chargeur (Bazar) vers le Centre de Recyclage ; machines et moules des lignes (Coop Minière) vers le Bazar.
- **Sans entreprise** : Quai, Fonderie, Chantier, Labo.
- **Vérifié** : essais du moteur, du serveur et du simulateur ; achat de pompe refusé chez Agency et accepté chez CoyoTech ; 1366 × 768, 1024 × 768 et téléphone.
- **État** : sur le site de test le 27/12 (`5cdd3e92`, `/api/sante` lu), accord de Preda pour cet envoi.

**D1789 · 26/12/2026 · WattElse, Moolé et Bricolr** — noms choisis par Preda parmi des propositions de Claude ; complète D1788 et répond à Q-K369.
- **Centrale = WattElse** : c'est CoyoTech renommée. L'identifiant `coyotech` reste (parties, Bourse).
- **Fonderie = Moolé** : moules, et les machines des lignes. **Chantier = Bricolr** : presse, Packageur, plaque et fil (AstroCasse ne fait plus que les reprendre). Mêmes prix.
- **Bazar** : plus rien à vendre, il disparaît de la Métropole.
- **AstroCasse = Spatioport** : gardée. **En réserve, sans boutique** : Débarq (Quai), Kobaye (Labo), jusqu'à ce qu'ils aient de vrais objets.
- **Nom à surveiller** : une société belge de conseil en énergie s'appelle « Watt Else » (wattelse.be). À revoir avant la sortie publique.
- **État** : sur le site de test le 27/12 (`5cdd3e92`, `/api/sante` lu), accord de Preda pour cet envoi.

**D1790 · 27/12/2026 · La Métropole suit la colonie** — Preda accepte les cinq propositions de Claude (« 1/ ok 2/ ok 3/ ok 4/ ok 5/ ok fait tout et envoie ») et ajoute : « met tout en tête dans une catégorie séparée LePlein, Sellr, Repair et Comptoir qui sont les entreprises que le joueur utilisera très souvent ». Complète D1788 et D1789, respecte D1560 (aucun bouton de la base vers une boutique).
- **Tous les jours** : LePlein, l'acheteur de minerai de la ville (Sellr, OreBay ou CashCaillou), Repair, Comptoir, en tête et toujours allumés.
- **La Métropole s'allume avec la colonie** : une entreprise est en gris tant que son bâtiment n'est pas là. Elle reste ouverte.
- **Marque du bâtiment** : un objet qui s'achète porte partout le symbole de son bâtiment, à sa couleur (Entrepôt, ateliers, « Il manque », paniers). Un kit porte celui du bâtiment qu'il pose.
- **Point lumineux**, dans la Métropole seulement : l'entreprise vend ce qui manque en ce moment (combustible, étage vide d'une ligne, CPU, robot, munitions, pièces d'une commande, denrées, équipement d'un véhicule). Rien si l'objet est à l'Entrepôt ou en route. L'article passe devant dans la vitrine.
- **Agency ne vend plus que des kits** (et loue ses ouvriers). **Cuisine = Popotte** : protéine, gel nutritif, machines. L'eau passe chez LePlein, sans taxe ni livraison, jamais dans le plein automatique. Mêmes prix.
- **Couleurs** : Excavation jaune de chantier (`#ffe14a`), trop proche de la Fonderie avant ; Recycleur vert franc (`#7ccf3a`) ; Cuisine bleue (`#6f8cff`), grise avant. PROVISOIRE.
- **Corrigé au passage** : un article réservé à une autre ligue ne se met plus au panier, « Réservé à la ligue Worker » est écrit à la place.
- **Vérifié** : essais du moteur, du serveur et du simulateur ; 1366 × 768, 1024 × 768 et téléphone.
- **État** : sur le site de test le 27/12 (`26e32e34`, `/api/sante` lu), accord de Preda pour cet envoi. « Popotte » : plusieurs vraies marques alimentaires « Popote » existent, à revoir avant la sortie publique, comme WattElse.

**D1791 · 27/12/2026 · Le Bazar garde ce qui n'a pas d'entreprise** — Preda : « tout ce que tu n'as pas pu classer, mets-le dans Bazar, que je voie si je dois créer une autre entreprise ». Revient en partie sur D1789.
- **Au Bazar, mêmes prix** : les machines des lignes et la matrice de formeuse (Moolé avant), avec le rachat des Gen. 2 ; plaque et fil (Bricolr avant) ; circuit et faisceau (Latter Electronics avant).
- **Restent** : Moolé, les moules ; Bricolr, la presse et le Packageur ; Latter Electronics, les baies et les androïdes.
- Le Bazar revient dans le Quartier marchand. Ses objets n'ont pas de marque de bâtiment.
- **Vérifié** : essais du moteur, du serveur et du simulateur ; un tapis refusé chez Moolé, accepté au Bazar ; 1366 × 768, 1024 × 768 et téléphone.
- **État** : sur le site de test le 27/12 (`36df11d9`, `/api/sante` lu), accord de Preda pour cet envoi. Pas de nouvelle entreprise pour l'instant.

**D1792 · 27/12/2026 · Pas de victoire sans tourelle ni munitions** — Preda : « je suis arrivé à gagner des camps de pillards avec mon véhicule qui n'a pas de tourelle ».
- Un combat de la carte (camp, nid, pillard, horde) demande de pouvoir tirer : un véhicule avec une tourelle et ses munitions, une escouade avec une arme et les siennes. Sinon le jeu refuse et dit ce qui manque. Les munitions tirées sont brûlées.

**D1793 · 27/12/2026 · Une défense tenue le dit** — Preda : « une attaque de l'Essaim que j'ai remportée facilement, et ça m'a marqué "L'Essaim passe" ». Le titre suit le résultat du combat.

**D1794 · 27/12/2026 · Le radar est un multiplicateur** — Preda : « les radars ne doivent pas avoir de portée définie ». Un radar multiplie la vue de ce qui le porte (colonie, véhicule, escouade, plateforme, bâtiment) ; plus aucune portée fixe.

**D1795 · 27/12/2026 · Chacun sur son terrain** — Preda : la coulée de lave « seulement depuis une montagne » ; les hordes aériennes « il n'y a que les montagnes qui les empêchent d'aller en ligne droite ».
- Coulée de lave et éboulement naissent contre une montagne, l'incendie dans une forêt, l'inondation sur une rive. Sans ce terrain, le danger n'a pas lieu. La coulée est aussi trois fois plus rare, l'éboulement un peu plus rare.
- Une horde aérienne vole en ligne droite, au-dessus de l'eau et des forêts ; elle contourne les montagnes.

**D1796 · 27/12/2026 · Rouler consomme** — Preda : « je ne consomme que 1 kg ». Un véhicule brûle maintenant 0,5 kg par km. Un bastion ravitaillé garde de quoi faire rentrer le véhicule.

**D1797 · 27/12/2026 · Courses médicales** — Preda : « très rares, et on doit pouvoir livrer à la Métropole, à la Capitale et aux Résidences ». Environ une tous les quatre jours par colon (six par jour avant). Livrées à une Métropole, à la Capitale ou à une Résidence ; plus aux Superviseurs.

**D1798 · 27/12/2026 · Une entreprise par bâtiment, une seule casse** — Preda : « aucune entreprise ne doit racheter, à part une société de casse dédiée qui reprend à 1/4 du prix » ; « créer les entreprises pour chaque bâtiment ». Remplace D1791 et une partie de D1770.
- **Kasstou** (l'ancien Centre de Recyclage) est la casse : elle reprend tout au quart du prix neuf, sauf les gens et les vivres, enlève les déchets et revend l'occasion. Elle est dans « Tous les jours », avec LePlein et Sellr.
- **Sellr, OreBay et CashCaillou** gardent l'achat du minerai et des coulées de la Fonderie. Personne d'autre ne rachète.
- **Kaross** (l'ancien AstroCasse) ne vend que des véhicules et ce qui se pose dessus. L'équipement des Marines est chez Open Security.
- **Le Bazar ferme.** Ses objets vont à Uziné (Façonneuse), Vissay (Assembleuse), Kimonte (Constructeur), Fuzyon (Fusionneur) et Débarq (Quai). Mêmes prix.
- Labo, Radar, Gare, Lance-missiles et Bourse n'ont pas d'entreprise : rien ne s'y achète. Les sept noms sont PROVISOIRES (Q-K377).
- **Commandes du jour** : elles ne demandent que ce qui a une vraie valeur d'atelier, jamais un objet que seule la casse estime (il aurait été payé au quart). Mesuré sur 14 jours, un Worker qui suit ses commandes garde son revenu d'avant : 7 438 TX par jour contre 7 350 au niveau 5, 16 432 contre 11 489 au niveau 10, 40 409 contre 40 588 au niveau 20, 61 036 contre 67 573 au niveau 30. Fabriquer pour la casse ne rapporte plus : le minerai chez Sellr paie mieux. Le joueur automatique suit ces règles.

**D1799 · 27/12/2026 · Plus de munitions sans type** — Preda : « Munitions seul ne doit pas exister, elles sont toujours d'un type précis ». Les bastions, les trains et la Capitale emploient des M-Normal. Les stocks déjà en jeu sont convertis (migration **0101**).
