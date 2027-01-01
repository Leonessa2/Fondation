# Défense de la colonie (proposition du 29/12/2026, refaite deux fois, approfondie puis agrandie le 30/12, à valider par Preda)

Maquette jouable : `maquettes/atelier-idees/defense-colonie/` (http://localhost:5206). **Dans le jeu : la vraie défense de la colonie (D2061, 31/12)** ; la maquette reste la source de l'écran.

Le 30/12, Preda a d'abord demandé quelque chose de très proche de Tower Dominion, avec les munitions et sans « lave » au sol. Puis, le même jour : des **tuiles hexagonales** pour être attaqué par tous les axes, des tuiles qui **creusent** au lieu de surélever, et des **pièges** à la Orcs Must Die. Puis encore, le même jour : pouvoir aller **bien plus loin**, « par exemple 50 tuiles dans une direction », avec une colonie et des troupes rétrécies au maximum, et **tourner à 360°** pour poser les pièges sur les parois. Enfin, le soir : des pièces de **deux cases au plus**, un vrai **labyrinthe** où les tranchées se rejoignent, un **anneau** de route autour de la colonie, en terre pleine, des volants libres des couloirs, plus de pièges, et plus jamais « pique sur pique ». Ce plan décrit cette dernière version.

## L'idée
On ne dessine pas la route : **on creuse avec les tuiles qu'on a en main**, puis on piège ce qu'on a creusé. Une tranchée longue et tordue laisse plus de temps pour tirer, et plus de fond et de parois pour les pièges.

## Les règles
1. **Le terrain** est un grand pays de plusieurs milliers de tuiles hexagonales, la colonie au centre, toute petite, **six portes et six axes**, des rochers où l'on ne creuse pas. On peut pousser une tranchée à plus de 50 tuiles dans chaque direction.
2. **La main** : 3 cartes. Chacune donne un **lot** (« ×6 » : six fois la même pièce). Il y a toujours une pièce droite dans la main. Relancer la main : 200 TX. Ce tirage au hasard est gardé (décision de Preda, 30/12). **Poser une pièce, c'est seulement la prévoir** : elle reste tracée au sol, en jaune, jusqu'à ce que des Robx la creusent (voir « Le chantier »). Un clic la retire.
   **On tire une tranchée** : la pièce se répète vers le curseur ou le doigt, la vue suit. 60 tuiles prévues au plus à la fois.
3. **Le labyrinthe.** Une pièce fait une ou deux cases. Elle part d'un bout, ou contre le flanc d'une tranchée : elle le perce et les deux se rejoignent. Au moins trois arrivées restent ouvertes : jamais on ne bloque l'ennemi (vérifié sur 22 000 poses et 7 100 barricades au hasard).
   **Quand plusieurs passages se valent, l'Essaim se partage** : la moitié par le plus court, le reste par un ou deux autres. Les véhicules prennent le plus court.
   **Le terre-plein** : la colonie et son anneau de route, large d'un hexagone, sont en terre pleine, au niveau du sol : ni creusés, ni surélevés (précisé par Preda le 30/12 au soir). Six rampes descendent de l'anneau dans les tranchées ; elles ne se percent pas et ne portent pas de piège. Seules les six tranchées de départ y débouchent : le premier hexagone autour ne se creuse pas (demande de Preda, le 30/12 au soir). La porte de la colonie, elle, n'a pas de rampe. Le renfort y roule et y tient son côté.
   **Les volants ne suivent aucun couloir** : ils arrivent dispersés, par-dessus tout.
4. **Une pièce posée reste** d'une attaque à l'autre. [Ctrl Z] l'annule tant que l'attaque n'a pas eu lieu.
5. **L'ennemi arrive au bout des tranchées** : en prolonger une, c'est choisir d'où il vient. **Une longue course fatigue l'Essaim** : au-delà de 10 tuiles il ralentit et frappe moins fort, jusqu'à −35 % de vitesse et −50 % de coups à 50 tuiles. Les véhicules, eux, ne se fatiguent pas.
6. **Tout est creusé.** Les tourelles du dehors tirent depuis le bord, dans la tranchée (+15 % de portée), ou depuis un poste de tir, une fosse à l'écart du passage (+30 %).
7. **Les tourelles du Périmètre** (familles, Gen 0 à 2, lignes de trois avec leur module) vont **dehors et dans la base**, 9 au plus.

## Le chantier, jour après jour
Demande de Preda du 30/12 : des tuiles très longues à obtenir, creusées par des Robx, une base qui s'améliore chaque jour.
- La colonie a 12 Robx. **Un Robx au chantier creuse une demi-tuile par jour, et jusqu'à quatre travaillent sur la même tuile** (Preda, 31/12) : deux Robx la finissent en un jour, quatre en font deux. Un clic sur la pelle au-dessus de la tuile ajoute un Robx. On les voit ouvrir la tranchée d'un bout à l'autre et jeter la terre sur un tas. Les autres restent à l'Excavation et rapportent 20 kg de fer par jour chacun. Creuser ou fabriquer : c'est le choix de chaque jour.
- **Un piège posé n’est pas prêt tout de suite** (Preda, 31/12) : deux Robx de l’Excavation sortent par la porte et le montent, un jour en Gen I et II, deux jours en Gen III. Pendant une amélioration, l’ancien sert encore. Les Robx sans travail restent dans la colonie.
- **Chaque piège se fabrique au Constructeur**, par un Worker : du fer (20 à 130 kg), des heures (2 à 13) et des composants du jeu. 24 heures d'atelier par jour, six pièges en attente au plus. Les prix sont dans `js/chantier.js`. La maquette ne compte que le fer ; les composants sont seulement nommés.
- 2 à 4 jours séparent deux attaques. [Entrée] passe au jour suivant ; [F] ouvre l'atelier.
- Avec 4 Robx, environ 58 tuiles en 26 jours. Une ligne droite de 50 tuiles prend donc près de quatre semaines, ou neuf jours avec les 12 Robx.

## Les pièges
24 avant la première attaque, 12 avant chacune des suivantes. Une tuile droite ou en virage en porte jusqu'à **quatre** : un au fond, un sur **chaque paroi** et un **portique** au-dessus (pas dans une épingle). Un carrefour n'en porte qu'un, au fond. On tourne la vue (clic droit et glisser, deux doigts, ou les boutons) et le piège va sur la paroi que l'on voit ; en glissant, on en pose toute une rangée. La clôture tient aux deux parois à la fois.

**Démonter, monter de génération (Preda, 31/12).** Une place prise refuse tout autre piège : il faut d'abord démonter celui qui s'y trouve (clic, puis la clé ; il revient en réserve). Seul le même piège d'une génération supérieure le remplace d'un coup ; l'ancien revient en réserve. Trois générations, sauf la Barricade : coups ×1, ×1,5, ×2,2, piège plus vite prêt, effets plus longs. Une plaque lumineuse porte un chevron bleu (Gen II) ou deux dorés (Gen III). On les trouve sur les épaves, en boutique, ou le Constructeur monte un piège de la réserve pour 1,5 puis 2,5 fois son fer. Mesuré le 31/12 (`outils/campagne.mjs`, quatre parties de huit attaques chacune) : 28 attaques tenues sur 32 sans Constructeur, 26 sur 32 avec.

**La vue** tourne autour de la colonie quand elle est au centre, sinon autour de ce que l'on regarde.

**Un seul piège par place** : on ne pose pas des pics sur des pics. (Avant, cela renforçait le piège : supprimé, ce n'était pas compréhensible.)

| Piège | Où | Effet | Ce qui le gêne |
|---|---|---|---|
| Goudron | fond | Englue ; le feu y brûle deux fois plus fort | La tempête de sable le couvre |
| Gel | fond | Fige sur place ; un ennemi gelé casse mieux | Ne tue pas |
| Acide | fond | Ronge les carapaces : tout le reste frappe plus fort | Lent |
| Catapulte | fond | Renvoie trois tuiles en arrière | Un blindé ne bouge pas |
| Mâchoires | fond | Attrapent un blindé et le tiennent | Un seul à la fois |
| Baril | fond | Explose | Une fois par attaque |
| Leurre | fond | L'ennemi s'arrête pour le frapper | Finit par casser |
| Barricade | fond | Ferme un passage, s'il en reste un autre | |
| Pics | fond | Sortent du sol | Un blindé les casse |
| Fosse à feu | fond | S'allume au passage | La pluie l'éteint |
| Bélier | paroi | Renvoie en arrière, sur les autres pièges | Le séisme le coince |
| Broyeur | paroi | Hache ce qui rase la paroi | Un blindé le casse, le séisme le coince |
| Clôture | paroi | Foudroie et ralentit, plus forte sous la pluie | Le séisme la coince |
| Dards | paroi | Tirent tout le long d'une tranchée droite | Inutiles dans un virage |
| Phéromones | paroi | Les insectes se battent entre eux | Rien sur les véhicules |
| Pilon | portique | Tombe d'en haut et écrase, blindés compris | Lent |
| Fléau | portique | Balance sans arrêt et repousse | |
| Laser | portique | Brûle deux ennemis à la fois | |

**Inspirés de la série Orcs Must Die, pas tous repris.** Écartés : mur du vide (surnaturel), pièces d'or (argent par magie), puits de soin et de mana (il n'y a pas de héros), gardiens (c'est le rôle des tourelles et des flottes), éboulis (demande une montagne), et les doublons (vapeur, soufre, sol brûlant). La liste vient des guides des jeux, elle n'est pas garantie complète.

- **L'enchaînement** : chaque piège différent qui touche le même ennemi en moins de 6 secondes ajoute 35 % de dégâts. C'est l'ordre des pièges qui compte, pas leur nombre.
- Un piège cassé est réparé après l'attaque. Rien ne touche les ailés ni les avions : il faut des tourelles et la flotte.

## Les munitions
Reprises du jeu : chaque famille a les siennes, 10 kg par tourelle, prises au stockage du Périmètre (D862, D1435).
- Une tourelle part avec un chargeur de 10 kg. À court, elle baisse le canon.
- **Dans la colonie, ou à côté d'une soute, elle se recharge.** Ailleurs, elle n'a qu'un seul chargeur : dehors on tire de plus loin, mais moins longtemps. C'est le choix principal.
- Entre deux attaques, l'Assembleuse livre chaque jour 20 kg de **la famille choisie**. L'État vend 30 kg pour 45 TX (1,5 TX le kg, comme dans le jeu), une fois par attaque. La réserve tient 150 kg par famille (valeur provisoire).
- L'exercice ne consomme rien. La vraie attaque, si.

## Les véhicules
Ils suivent la tranchée en colonne, gardent leurs distances, freinent avant un virage et contournent une épave. Mesuré sur 6 terrains : l'écart entre le cap et le déplacement reste sous 1° en moyenne, 13° au pire, et aucun ne se touche. **Dans un virage, ils passent un par un** ; ils ne roulent à deux de front que tout droit.

## Les postes et les bunkers (demande de Preda du 31/12)
- Un sous-menu par genre (à pied, véhicules, aériennes) : on choisit un engin précis, plusieurs ou tous, puis son poste.
- **Trois postes** : sur une voie, sur tout l'anneau, ou sous le bouclier. Dehors, la troupe tire dès le début et peut tomber. Sous le bouclier, elle n'est attaquée qu'une fois le bouclier tombé.
- **Le bunker** : 90 kg de fer, trois Robx, au-delà de l'anneau. Il porte deux escouades. Amélioré deux fois, il protège mieux ses hommes des tirs et des volants, puis s'enterre et n'est plus pris pour cible. Posés sur son rebord, ses hommes tirent plus fort : ×1,3, puis ×1,6 et ×1,9. Mesuré face à des ennemis qui tirent (`outils/bunkers.mjs`, 30 combats) : deux escouades donnent 1,4 fois plus de coups qu'à l'anneau, puis 2 et 2,5 fois ; le bunker finit à 64 %, 78 % et 100 %. En campagne il fait jeu égal avec les pièges qu'il coûte (6, 6, 7, 8 sur 8 avec ; 8, 6, 8, 7 sans). L'Essaim lui crache dessus en passant, sans s'arrêter. Il s'use de 3 % par jour et se répare. **Au-dessus de chaque bunker, trois silhouettes** (ouvert, couvert, enterré) : un clic sur la suivante, et trois Robx viennent poser le toit, puis jeter la terre dessus ; prêt le lendemain. La clé répare, la barre dit l'état.
- **Des spécialités** par engin : Gatling en roulant, flaque toxique, mode siège. **Le Réparateur** remet en état les véhicules et bunkers proches ; **l'Éclaireur** désigne l'ennemi, vu de loin même la nuit ou dans le brouillard, et les coups portent 8 % plus fort. Les chiffres sont dans `js/troupes.js`.
- **L'ouverture d'une attaque** montre une horde déjà en marche quand la caméra arrive : rien n'apparaît à l'image.
- **Le poste compte**, mesuré sur 24 attaques aux mêmes défenses tirées au sort (`outils/postes.mjs`) : troupes sur la bonne voie, 63 % de tenues et 1,7 engin perdu ; sur l'anneau, 54 % et 1,3 ; sous le bouclier, 38 % et aucune perte ; sur la voie opposée, 4 %.
- **Difficulté relevée le 31/12.** Tuiles et pièges posés au hasard gagnaient 8 attaques sur 8 : la stratégie ne servait à rien. L'Essaim encaisse maintenant de ×1 à ×2,6 d'attaque en attaque, la première ne change pas. Mesuré avec 4 Robx (`outils/campagne.mjs`) : ne rien faire 3 sur 8 (1 essai) ; au hasard 5, 4 ; bien joué, postes des troupes compris, 8, 6, 7 (Chasseur renforcé, raid aérien relevé). Juste avant ces deux retouches : au hasard 5, 5, 4, 4 ; sans piège 5 (1 essai) ; bien joué 8, 7, 8, 6, 6. La jauge reste juste : 47 % annoncés, 51 % tenues sur 51 groupes, puis 48 % et 49 %. Les mesures d'avant, plus bas, datent de l'ancienne dureté.
- **Pièges mesurés le 31/12** (`outils/pieges.mjs`, 8 terrains, 200 kg de fer de chaque). Le Leurre clouait une colonne de chars jusqu'à la fin du temps : un canon le balaie maintenant en quelques obus, il retarde d'environ 30 s. Laser, Fléau et Gel ne valaient pas leur prix : renforcés (Laser contre les chars : +42 points abattus au lieu de +14 ; Fléau contre les Béhémoths : +22 au lieu de +12 ; Gel contre les chars : +8 au lieu de +3). Sur six graines, poser au hasard tient 5,3 attaques sur 8 (4,8 avant) ; bien jouer, 7,2.
- **L'Essaim encaissait mieux** d'attaque en attaque (de ×1 à ×1,8). Mesuré ensuite, un essai par ligne : 7, 8, 8 et 8 sur 8 avec 4 Robx (joueur automatique, qui essaie beaucoup), 5 sur 8 sans piège. Le tableau plus bas date d'avant.

## Savoir d'où ils viennent
Plus aucune couleur au sol. Une étiquette au bout de chaque axe : la flèche, qui arrive, une jauge, et la chance en % quand on n'est pas sûr. **La jauge joue vraiment l'attaque** avec la défense en place, au lieu de l'estimer. Elle bouge au survol d'une pièce, d'un piège ou d'une tourelle, avant de poser. Survoler l'étiquette montre la route en pointillé.

## Pour casser une défense trop bien rodée (gardé du 29/12)
1. **L'ennemi a vu ta défense** à la vraie attaque et vise le côté faible la fois d'après. Ce que tu changes ensuite le surprend : il choisit d'après la défense d'avant. À un carrefour, l'Essaim évite aussi la branche où il a perdu beaucoup des siens.
2. **L'Essaim s'endurcit** : ce qui l'a le plus tué (un piège ou une famille de tourelles) lui fait 45 % de dégâts en moins la fois d'après. L'annonce le dit, le piège ou la famille porte un petit bouclier. Il faut varier. Les raids d'une autre planète n'en tiennent pas compte.
3. **Plusieurs côtés à la fois**, et des galeries creusées sous la route, qui ressortent plus près.
4. **Les flottes** : au sol sous le bouclier, en vol contre les avions, et le renfort d'un Support posté dehors, qui peut tomber.
5. **Les raids** : Buggys, Destroyers et Cuirassés par la route ; Chasseurs et Bombardiers par les airs.
6. **Le final** : un Béhémoth ailé vient avec la huitième attaque. Aucun piège ne le touche.

| Temps | Ce qu'il change |
|---|---|
| Brouillard | Radar aveugle, tourelles à courte vue |
| Pluie | Fosses à feu éteintes, clôtures plus fortes, tout avance moins vite |
| Tempête de sable | Tirs moins bons et à courte vue, avions cloués au sol, goudron couvert |
| Éclipse | Un raid d'une autre planète ; on ne tire loin que sur ce qui est éclairé |
| Séisme | Les tourelles du dehors et les pièges de paroi se bloquent quelques secondes |

## La boucle
Creuser, piéger, monter ses tourelles, choisir ses munitions, s'exercer autant qu'on veut. La vraie attaque est calculée par le serveur, puis revue en 3D. Aucun ordre pendant le combat. Le bilan dit qui a abattu quoi, où ils sont tombés, les munitions tirées et les tourelles à court. Une attaque est tenue si elle fait moins de 2,5 % de dégâts, la moitié du maximum. Sur le terrain, chaque arrivée dit combien sont tombés et ce qu'elle a coûté à la base. Après la huitième, un écran résume toute la suite. Recommencer donne d'autres pièces et d'autres arrivées.

## Ce que le banc a mesuré
Huit attaques à la suite, munitions comprises (`outils/campagne.mjs`) :

| Défense | Attaques tenues |
|---|---|
| 4 Robx au chantier (4 essais) | 6 à 8 sur 8, base à 88–100 % |
| 2 Robx (1 essai) | 7 sur 8, base à 97 % |
| 8 Robx (1 essai) | 7 sur 8, base à 93 % |
| 12 Robx, donc très peu de pièges (1 essai) | 6 sur 8, base à 90 % |
| 4 Robx, aucun piège (1 essai) | 4 sur 8, base à 78 % |
| Ne rien faire (1 essai, avant les derniers réglages de prix) | 0 sur 8 |

Mesuré le 30/12 au soir avec le chantier et la fabrication. Tranchées courtes : 7 sur 8 (1 essai, avant les derniers réglages) : creuser très loin aide peu à gagner, c'est à surveiller.

Les pièges restent décisifs : sans eux, on perd deux à quatre attaques de plus. Les dégâts à la base montent moins vite qu'avant : on perd plus souvent un peu, moins souvent tout d'un coup.

Mesuré le 31/12, avec le délai de montage et un Essaim qui encaisse 20 % de moins : 52 attaques tenues sur 64 en jouant bien (8 parties), 21 sur 32 en posant au hasard (4 parties).

- La défense « choisie » est tenue par un joueur automatique qui essaie beaucoup de possibilités : un humain fera sans doute moins bien. L'équilibre reste à sentir en jouant.
- Peu d'essais par ligne : c'est un ordre de grandeur.
- Image, sur le PC de Preda, pendant la huitième attaque : 60 images par seconde à toutes les qualités (l'essai ne peut pas dépasser 60). En qualité haute, 1366 × 768 : 7 ms par image en préparation, 8,5 ms toute la carte à l'écran, 12,7 ms en combat avec 306 créatures. La qualité baisse seule si le PC ne suit pas.
- Les pièges ont été comparés un par un sur la même tranchée. Baissés : dards, laser, fléau, acide ; mâchoires renforcées. Gel, goudron, leurre et barricade ne tuent pas : ils retiennent l'ennemi sur les autres. Le laser reste le plus fort contre les blindés. L'ouverture prend environ 9 secondes.
- À fer égal (180 kg, avec 4 pics), la clôture dominait tout : elle passe de 90 à 130 kg. Pilon moins cher (80 à 60 kg), gel renforcé (2,8 s, +60 % de dégâts reçus). Le gel reste faible seul.
- Véhicules : un seul chevauchement sur les six terrains du banc, 0,8 seconde (`outils/conduite.mjs`, 31/12).
- La jauge : quand elle annonce plus de 80 %, l'attaque seule sur son axe est toujours tenue ; sous 20 %, une fois sur quatre (78 essais).
- Pas mesuré sur un petit PC ni sur un vrai téléphone.

## Sans carte graphique
**Depuis D2088 (01/01/2027), plus de photo : la 2D est dessinée comme l'Assembleuse** (`js/planche.js`, `js/plat.js`). Avant : le même jeu, les mêmes règles, sur le même terrain photographié d'aplomb par le moteur 3D (`outils/cuit-plan.mjs`, 1,2 Mo, chargés seulement dans ce cas). La maquette y passe seule quand la 3D manque ou ne suit pas. Pour l'essayer : `?plat` dans l'adresse.

## Les sons
Des enregistrements libres déjà dans le jeu : rien de téléchargé, rien de fabriqué. Chaque bruit vient de l'endroit où il naît. [M] coupe le son.

## Sa place dans le jeu
- **Worker** : tourelles et munitions. **Logistic** : ravitaille le Périmètre et les dépôts. **Support** : poste sa flotte dehors. **Raider** : reconnaît le terrain avant d'attaquer.
- **Raffinerie** : carburant des fosses. **Centrale** : énergie des clôtures.
- **Rien par magie** : les Robx creusent, le fer vient de l'Excavation, les pièges du Constructeur (Q-TD36, Q-TD63).
- Les règles en place ne bougent pas : une seule jauge de dégâts, 5 % au plus par horde, garnison à l'abri tant que le bouclier tient (D1731).

## Pour l'entrer dans le jeu
**Lot 1, le 31/12 (D2057)** : un terrain d'exercice ouvert depuis le Périmètre. Rien n'y est compté pour la colonie. `outils/vers-le-jeu.mjs <dossier du code>` porte la maquette dans `client/public/combat/defense/` : ne pas y modifier les fichiers à la main.
**Lot 2, à faire après l'avis de Preda** : les vraies hordes suivent ces règles. Cela change l'équilibre de tout le jeu : voir `PLAN-VRAIES-HORDES.md`.
**Lot 1 bis, le 31/12 (D2059), dans le terrain d'exercice** : la Longue qui joint deux tranchées ; les Robx visibles sur chaque tuile qu'ils creusent (`js/robots.js`) ; la nuit qui passe entre deux jours ; épave, boutique et Constructeur réservé au Worker (`js/trouve.js`) ; images et nombres à la place des textes, une main qui montre le geste suivant ; le vrai Robx du jeu, à plusieurs sur une tuile ; pièges à démonter ou à monter de génération ; amélioration des bunkers depuis le terrain.

1. Porter `js/terrain.js` et `js/sim.js` en Rust (même résultat pour la même graine), dans le calcul des hordes (D607) et des raids.
2. Enregistrer par colonie : les tuiles creusées seulement (la carte est trop grande pour tout garder), la main et ses lots, les pièges, la place de chaque tourelle, le côté de chaque flotte, ce que l'ennemi a vu.
3. La page Périmètre prend l'écran de la maquette ; le replay 3D montre le terrain posé (`outils/adapte-moteur.mjs`).
4. Sans carte graphique : reprendre `js/plat.js` et ses photos, à refaire pour chaque planète.
5. Refaire l'équilibre avec les vraies valeurs (`flottes.toml`).

## Questions
Q-TD30 à Q-TD72 dans `docs/QUESTIONS.md`.
