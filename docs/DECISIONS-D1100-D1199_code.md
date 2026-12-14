# Décisions D1100 à D1199 — Code

Ajouter les nouvelles décisions de cette plage À LA FIN de ce fichier.

**D1100 · 14/12/2026 · La file de la Raffinerie : toutes les roches chargées, et leur ordre** (Jonathan, 14/12 : « quand je charge plusieurs roches dans la Raffinerie je ne vois pas où elles atterrissent, l'entrée ne m'en montre qu'une alors que la liste devrait apparaître. Je devrais pouvoir changer l'ordre aussi » ; plage D1100–D1199 donnée à Code le même jour) :
- **File** : les matières chargées passaient dans les lignes par ordre alphabétique (la ligne i prend la i-ième). Elles suivent maintenant une file (`EtatRaffinerie.ordre`) : chaque chargement d'une matière qui n'y était plus prend la fin ; celles chargées avant ce changement passent après, par ordre alphabétique. L'ancienne charge de minerai brut (prise en main) reste devant.
- **Réordonner** : action `OrdonnerRaffinerie { objet, rang }` ; refus « objet absent » pour une matière qui n'est pas chargée.
- **Écran** : la colonne Entrée montre toute la file : chaque matière, sa quantité, la ligne qui la traite (en vert) ou « En attente · nᵉ », et deux flèches (passer avant, passer après). Sur la sous-page d'une ligne, la matière de cette ligne est encadrée.
- Le simulateur charge une matière à la fois : rien à lui apprendre. Test `la_raffinerie_suit_sa_file`.

**D1101 · 14/12/2026 · TeideMillion, la loterie de la planète au Tiki Bar** (Jonathan, 14/12 : TeideMillion « avec des rangs », pas de casino ; puis « Je valide » les règles proposées) :
- **Ticket** : 5 numéros de 1 à 25 (cochés ou au hasard), 50 TX, 5 tickets par semaine au plus, au Tiki Bar pendant ses heures d'ouverture (D741), après la prise en main. 90 % du prix vont à la cagnotte, 10 % au Trésor public de la planète.
- **Tirage** : chaque lundi à 20 h, heure réelle (la même semaine pour tous les colons, quelle que soit l'horloge de leur base). Tirage déterministe (planète, semaine), fait une seule fois par le serveur (verrou par planète) la première fois qu'un colon regarde la loterie ou y joue après l'heure ; PNN l'annonce dans les infos de la planète (numéros, cagnotte, gagnant du gros lot).
- **Rangs** : 5, 4, 3 et 2 bons numéros se partagent 60, 20, 12 et 8 % de la cagnotte, à parts égales entre les gagnants du rang (arrondi au TX inférieur) ; la part d'un rang sans gagnant et le reste de l'arrondi sont reportés au tirage suivant. Le rang 1 vaut aussi le haut fait Légende.
- **Gains** : versés au prochain geste du gagnant (comme les remboursements des prêts, D985), avec une ligne au Canal Radio.
- **Écran** : le Tiki Bar a deux onglets, Cadeaux et TeideMillion (grille de 25 numéros, Au hasard, mes tickets de la semaine, les rangs, le dernier tirage avec ses gagnants, mes derniers tickets avec leurs gains).
- Code : `moteur::loterie`, `tiki_bar.toml [teidemillion]`, `serveur::loterie` (`GET /api/loterie`, `POST /api/loterie/ticket`), migration 0056. Tests du moteur et de parcours `teidemillion_se_joue_se_tire_et_paie`.
- Le simulateur ne joue pas à TeideMillion : il ne passe pas par le serveur, et la loterie ne change pas l'équilibre (90 % rendus aux joueurs). Chiffres PROVISOIRES (Q-K193).

**D1102 · 14/12/2026 · PredaMillion, commun à toutes les planètes, et l'accueil du Tiki Bar** (Jonathan, 14/12 : « plutôt que TeideMillion faire le PredaMillion, commun à toutes les planètes. Nous serons dans les 80 par planète selon moi. La page Tiki Bar doit avoir une page résumé vers tous ces services ») :
- **PredaMillion** remplace TeideMillion (D1101) : une seule cagnotte et un seul tirage pour tout Preda, les mêmes règles (5 numéros sur 25, 50 TX, 5 tickets par semaine, rangs 60 / 20 / 12 / 8 %, lundi 20 h). Les 10 % qui ne vont pas à la cagnotte vont au Trésor public de la planète du joueur. PNN annonce le tirage sur toutes les planètes. Les tickets et tirages sont rangés sous le nom « preda » (mêmes tables que D1101, pas de nouvelle migration).
- **Tiki Bar** : trois onglets, Accueil, Cadeaux, PredaMillion. L'accueil résume chaque service sur une carte cliquable : les cadeaux (combien, de quel prix à quel prix, les colons de la planète, les cadeaux reçus) et PredaMillion (cagnotte, prochain tirage, mes tickets de la semaine, derniers numéros tirés).
- Le simulateur ne joue toujours pas à la loterie (elle passe par le serveur). Test de parcours `predamillion_se_joue_se_tire_et_paie`.
