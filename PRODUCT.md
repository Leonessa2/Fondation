# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users
Joueurs d'un jeu de gestion et de stratégie spatiale persistant, joué dans le navigateur, surtout sur ordinateur (PC d'abord,
téléphone ensuite). Le joueur incarne un colon d'une planète conquise au nom de l'Impératrice : il revient plusieurs fois par jour
vérifier sa base, régler ses bâtiments, vendre et acheter à la Métropole, préparer ses flottes. Sessions courtes et répétées.
Jonathan, auteur du jeu, valide chaque écran avant qu'il passe en production.

## Product Purpose
Fondation (nom de travail) : développer une base, exploiter les ressources, commercer, combattre, suivre une histoire en
chapitres. Toute la progression principale se fait en solo ; les autres joueurs aident ou gênent (commerce, ligues, raids).
Réussite d'un écran : le joueur comprend en un coup d'œil ce qui va et ce qui ne va pas, et sait quoi faire ensuite.

## Positioning
Dans la lignée d'OGame, SpaceOrigin et Nyne, mais avec une base qui « vit » (bâtiments réglables, Centrale, cargos qui
voyagent) et un univers impérial au ton bureaucratique et cynique, porté par une IA planétaire, la chaîne NNN et des publicités.

## Operating Context
- Navigateur sur ordinateur, résolution la plus répandue 1920 × 1080 (page d'environ 1920 × 960), vérifiée aussi en 1536 × 730
  (écran à 125 %) et 1280 × 800.
- Une prise en main guidée (visiophone, Premiers pas), puis le jeu libre.
- Vues : Espace, Planète, Lieu, Composant (pages bâtiment), Radio ; une Métropole par planète avec ses quartiers et ses enseignes.

## Capabilities and Constraints
- Règles et chiffres : `docs/BIBLE.md` ; décisions datées : index `docs/DECISIONS.md`, un fichier par plage
  (code : `DECISIONS-D500-D599_code.md`, `DECISIONS-D600-D699_code.md`, nouvelles dans `DECISIONS-D800-D899_code.md`) ;
  l'original est dans le dossier du projet, `code/docs` en est une copie.
- Textes du jeu : `client/src/textes/fr.json`. Le jeu **tutoie** le joueur.
- Les maquettes publiées font foi pour la disposition et l'apparence des écrans (maquette principale, puis maquettes v3, v4).
- Rien ne part en production sans l'accord de Jonathan.

## Brand Commitments
- Charte existante : fond bleu nuit, cyan pour l'action, orange pour l'alerte, rouge pour le danger, vert pour ce qui va bien ;
  titres en Rajdhani, texte en Exo 2, chiffres en police à chasse fixe.
- Ton : humour pince-sans-rire, bureaucratique, cynique ; l'Empire se glorifie sincèrement, l'ironie reste aux compagnies.
- Noms entre guillemets dans la bible : provisoires.

## Evidence on Hand
- Images provisoires libres de droits : `maquettes/images_provisoires/`, `client/src/images/`. Images définitives à produire
  (`docs/IMAGES-A-PRODUIRE.md`) : rien ne doit laisser croire qu'elles sont finales.
- Aucun chiffre de fréquentation, avis de joueur ou capture d'un autre jeu à reprendre.

## Product Principles
1. Un écran, un verdict : ce qui va, ce qui ne va pas, en une phrase.
2. Une seule action conseillée par écran, la seule zone cyan.
3. Le décor du lieu se voit ; l'interface se pose dessus sans l'enfermer.
4. On ne décide qu'à un seul endroit (le visiophone), avant / après visible avant de valider.
5. Les textes viennent du jeu, pas de la maquette.
