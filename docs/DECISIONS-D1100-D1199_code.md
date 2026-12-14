# Décisions D1100 à D1199 — Code

Ajouter les nouvelles décisions de cette plage À LA FIN de ce fichier.

**D1100 · 14/12/2026 · La file de la Raffinerie : toutes les roches chargées, et leur ordre** (Jonathan, 14/12 : « quand je charge plusieurs roches dans la Raffinerie je ne vois pas où elles atterrissent, l'entrée ne m'en montre qu'une alors que la liste devrait apparaître. Je devrais pouvoir changer l'ordre aussi » ; plage D1100–D1199 donnée à Code le même jour) :
- **File** : les matières chargées passaient dans les lignes par ordre alphabétique (la ligne i prend la i-ième). Elles suivent maintenant une file (`EtatRaffinerie.ordre`) : chaque chargement d'une matière qui n'y était plus prend la fin ; celles chargées avant ce changement passent après, par ordre alphabétique. L'ancienne charge de minerai brut (prise en main) reste devant.
- **Réordonner** : action `OrdonnerRaffinerie { objet, rang }` ; refus « objet absent » pour une matière qui n'est pas chargée.
- **Écran** : la colonne Entrée montre toute la file : chaque matière, sa quantité, la ligne qui la traite (en vert) ou « En attente · nᵉ », et deux flèches (passer avant, passer après). Sur la sous-page d'une ligne, la matière de cette ligne est encadrée.
- Le simulateur charge une matière à la fois : rien à lui apprendre. Test `la_raffinerie_suit_sa_file`.
