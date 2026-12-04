# L'histoire du début de partie (D543) — ABANDONNÉE

**Retirée du jeu le 04/12/2026 (D545) : ce n'est pas la direction de Jonathan. Ne pas s'en servir.**

Version du 04/12/2026, écrite à partir de l'ancien scénario de Jonathan (prison, IA voyou, titre de séjour, barman, buggy) et des règles
du jeu actuel. **Les noms et les chiffres de l'histoire sont provisoires.** Les répliques sont dans `client/src/textes/fr.json`.
⚠ Ce document dévoile la suite de l'histoire.

## En trois phrases
Tu sors de prison après six ans, avec quatre ans encore à faire. L'Empire te propose un marché : occuper une colonie abandonnée au lieu de
finir ta peine, parce qu'une colonie vide devient un nid de l'Essaim. La tienne est à 99 % de dégâts, et si elle n'est pas passée sous les
30 % à la prochaine ronde du commandant Varek, tu retournes en cellule.

## Les personnages
| Qui | Rôle |
|---|---|
| **Toi** | condamné pour un cargo de l'Imperium « égaré ». Ni genre ni passé imposés : le joueur reste libre. |
| **Rixe** | ton IA, aussi voyou que toi. Saisie avec ton Hexatag à ton arrestation, elle a passé six ans dans un casier à scellés. |
| **Commandant Varek** | sécurité de Teide. Il gère le programme **Seconde Chance** et attend ton premier faux pas. |
| **Le dernier occupant** | parti il y a neuf ans avec 400 kg de caisses. Jamais revenu. |

## Pourquoi le joueur fait ce qu'il fait
| Ce que le jeu apprend | Sa raison dans l'histoire |
|---|---|
| Transférer l'IA | la batterie de Rixe est à 4 % |
| Allumer la Centrale | pas de courant, pas de base ; le charbon a été rangé « comme si quelqu'un comptait revenir » |
| Entrepôt « non répertorié » | le dernier occupant a effacé l'inventaire avant de partir |
| Vendre loin, à CashCaillou | les données de Rixe ont six ans : c'est le seul contact qu'elle connaît, un ancien receleur |
| Canal Radio | condition de libération : toutes les communications sont notées |
| Payer Repair | passer de 99 % à moins de 30 % avant la ronde |
| Port-Sélène découverte plus tard | elle a été construite pendant la peine |
| Visa de 7 jours (D44) | accordé par Varek ; il repart de zéro à chaque connexion |
| Monter la charge, activer le Spatioport | un hangar y est verrouillé **de l'intérieur** |
| Mission « Caisses perdues » | 400 kg : le poids exact des caisses sorties de la base il y a neuf ans |
| Fin du chapitre | quelqu'un frappe à la porte du hangar, de l'intérieur |

## Le secret de la base (à ne pas dire tout de suite)
L'Essaim fait toujours un nid d'une base vide, sauf ici : **les caisses le font fuir**. Le dernier occupant les a cachées tout près, sans
pouvoir aller plus loin. Les livrer rapporte une prime et du charbon… et enlève à la base sa seule protection.

## Ce qui est codé depuis (D544)
Le hangar s'ouvre : ce qui frappait à la porte, c'est un **Buggy** dont le pilote automatique fonce dedans depuis neuf ans. Les caisses étaient
cachées sous une bâche. Le client est un **Fixer** sans visage, joint par radio. La horde garde ses distances tant que le joueur porte les
caisses, puis avance vers la base dès qu'elles sont livrées : c'est ce qui pousse à rallumer la défense.
Pas encore là : l'androïde du hangar, le barman, la plaque volée.

## La suite proposée (les points 1, 2 et 4 sont en partie codés)
1. **Le hangar s'ouvre.** Dedans, un Buggy et l'androïde du dernier occupant, enfermé depuis neuf ans. C'est le premier membre d'équipage.
   → apprend : équipage, flotte, premier trajet.
2. **Les caisses.** Le joueur les récupère et les livre au client, le **barman** du Tiki Bar à Port-Sélène. Il paie, offre un verre, et
   « arrange » la plaque du Buggy en cadeau. → apprend : soute, livraison, carburant.
3. **Le piège** (le retournement de l'ancien chapitre 2). La plaque est celle d'un véhicule recherché : le joueur apparaît à l'Avis de
   Recherche à la place du barman, qui a disparu. Varek appelle. → apprend : Superviseurs, Avis de Recherche.
4. **L'Essaim revient.** Les caisses ne sont plus là : première attaque contre la base. → apprend : Périmètre et défense.
5. **Le choix.** Retrouver les caisses pour l'Empire, ou pour ceux que le dernier occupant voulait rejoindre (Résistants ou
   Contrebandiers). → ouvre le chapitre 1.

## Ce qui est repris de l'ancien scénario
La sortie de prison, les affaires rendues, l'IA contente de te retrouver, le titre de séjour (devenu le visa), la cargaison louche, le
buggy et la trahison du barman. Abandonnés : le train, le mois de formation et le dortoir (la formation, c'est la base elle-même).
L'enregistrement à la Capitale (nom, nationalité) pourra revenir quand la Capitale servira.
