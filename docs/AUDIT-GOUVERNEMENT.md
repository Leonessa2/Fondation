# Audit : un joueur humain peut-il mener le Gouvernement ?

20/12/2026, demande de Preda : « peux-tu faire un audit du fonctionnement du gouv pour voir si un joueur humain peut tout manager ? ». Lecture du code (moteur, serveur, client, données) ; rien n'a été modifié.

## Réponse courte

**Non, pas aujourd'hui, mais il en est près.** Le Gouvernement tourne presque entièrement seul : un décideur par règles côté serveur, toutes les 10 minutes (`config.rs`, `main.rs`), plus les lois du Parlement. Il reste trois freins :

1. **Aucun humain ne peut agir en production.** Les gestes à la main sur les structures demandent un compte admin, et `COMPTES_ADMIN` / `COMPTES_TEMPS` sont vides en prod (`serveur/src/config.rs`, « en prod, personne n'y a droit »).
2. **Les deux leviers propres au Gouvernement n'ont pas d'écran** : les priorités de ravitaillement et le bulletin du Canal Radio. Ils passent seulement par `POST /api/ordres/{planete}` avec la clé `RAPPORTS_CLE` (le SDK de Claude, D1179). `client/src/lib/api.ts` n'appelle ni `/rapports` ni `/ordres`.
3. **Pas de vue d'ensemble.** Le rapport du Gouvernement (D1177 : Trésor, stock de la Capitale, trains, envois, hordes vues, bilan des 24 h, bastions à sec sous 12 h, lois) n'existe qu'en JSON pour le SDK. Le client le montre par morceaux, fiche par fiche.

Taille à mener, par planète : 33 bastions, 23 Superviseurs, 3 Métropoles, la Capitale et une douzaine d'infrastructures. Trois planètes sont ouvertes.

## Les décisions de l'État

| Décision | Qui la prend aujourd'hui | Fréquence | Écran pour un humain |
|---|---|---|---|
| Ordre de service des bastions (le plus entamé d'abord) | Automatique (`decideur_etat::ordre_bastions`) | 10 min | Aucun |
| Bastions servis en premier | Claude par le SDK (`ordres::avec_priorites`) | 1 par jour, au plus 3 jours | **Aucun** |
| Secteur prioritaire, atelier servi d'abord, mobilisation de l'électricité, taxes, budget du front | Parlement (lois de la semaine) | Chaque semaine | `Parlement.svelte`, comme électeur |
| Quantités envoyées aux bastions, plaques aux gares | Automatique (`EnvoisBastions`, `PlaquesGares`) | 10 min | Aucun levier |
| Niveaux des ateliers de la Capitale | Automatique (`capitale_production::developper`) | ~6 h | `Usines.svelte`, lecture seule |
| Électricité et délestage des réseaux, Relais | Automatique (`logistique::repartir`, `mw_relais`) selon la loi | 10 min | Lecture seule |
| Besoins du jour et primes, commandes du lundi | Automatique, plafonné par le budget voté | 1 par jour | Lecture seule |
| Envoi des Réparateurs (structure sous 80 %) | Automatique (`reparateurs_etat::composer`) | 10 min | Aucun levier, même pour Claude |
| Réparations, robots des Chantiers, escouades des villes | Automatique (`trains_etat`) | 10 min | `GererVille.svelte`, admin seulement |
| Tourelles, robots, escouades d'un bastion ou d'une structure | Automatique, ou admin, ou ordre de Claude | À chaque arrivée | `Bastion.svelte`, `GestionChantier.svelte` (admin) |
| Bulletin au Canal Radio | Claude seulement | 1 par heure au plus | **Aucun** |
| Trains d'État (6, routes au plus court) | Automatique | — | Seulement ceux en vue de sa base |
| Prix des réseaux, des mines, primes | Fixés dans les données | — | Personne ne décide |

## La charge

- **En automatique, presque rien à décider** : les priorités, une fois par jour et par planète, et un bulletin de temps en temps.
- **En « pris en charge », c'est intenable.** Tant qu'un gérant tient une structure, ce qui arrive reste au Dépôt, et chaque livraison de tourelles, de robots ou d'escouades est à installer à la main (`MENER-LES-CAMPS.md` § 2). Sur 33 bastions et 23 Superviseurs, avec des trains toutes les 10 minutes, personne ne suit.
- **S'il ne fait rien :**
  - à 8 h, les ordres tiennent, mais une structure prise en charge reste dégarnie ;
  - à 24 h, les ordres expirent et les règles reprennent ;
  - à 48 h (`gestion_abandon_h`), l'automatique reprend la structure et installe ce qui attendait.

  Le jeu ne casse pas, mais il peut y avoir jusqu'à 48 h de défense dégarnie.

## Les trous

1. Aucun geste humain possible en production.
2. Priorités et bulletin : SDK seulement.
3. Pas de page de rapport : ni liste des bastions à sec, ni tableau des 33 bastions.
4. Les trains d'État sont invisibles au-delà de la vue de sa base.
5. Aucun levier, même pour Claude, sur les Réparateurs, le développement de la Capitale et les quantités envoyées.
6. Les gestes admin ne visent que la planète de la base de l'admin : 3 planètes, 3 comptes.
7. Pas de rôle « Gouvernement » : l'accès est un simple drapeau admin.

## Recommandations, par priorité

1. **Garder l'automatique par défaut.** Changer la prise en charge : installer automatiquement, l'humain ne fixant qu'une réserve ou un plafond, au lieu de « tout reste au Dépôt ».
2. **Une page « Gouvernement » par planète**, qui reprend le rapport D1177 à l'écran :
   - en tête, les bastions à sec sous 12 h, les structures prises ou menacées, le Trésor ;
   - le stock de la Capitale, les trains et les envois en route ;
   - les hordes vues, le bilan des 24 h, les lois en vigueur.
3. **Les ordres sur cette page** : les priorités (5 bastions au plus), le bulletin et la durée, avec les mêmes bornes que le SDK (`ordres::borner_gouvernement`).
4. **Un vrai rôle « Gouvernement »**, accessible en production, distinct de l'admin d'essai, lié à une planète.
5. **Des réglages de haut niveau plutôt que du micro-management** :
   - le seuil d'envoi des Réparateurs (80 % aujourd'hui) ;
   - la réserve visée par la Capitale ;
   - l'atelier à développer d'abord, dans le cadre de la loi ;
   - une réserve de tourelles par secteur.
6. **Toute la flotte des trains d'État visible** pour le Gouvernement.
7. **Une alerte d'abandon** : une structure prise en charge et sans geste depuis 8 h le signale, ou repasse plus tôt en automatique.

Non mesuré : la cadence réelle des arrivées de trains et le nombre de décisions par jour. Les chiffres ci-dessus sont estimés d'après l'horloge de 10 minutes et le nombre de structures.
