# Cartes sur Cloudflare R2 (D1152)

Le 17/12, Preda a choisi Cloudflare R2 pour les tuiles des cartes. Les dossiers sont versionnés.
Le code est prêt. **Rien n'est créé ni envoyé tant que Preda n'a pas donné son accord** (seau, sous-domaine, envoi des 5,5 Go).

## Rangement dans le seau

```
cartes/v1/manifeste.json
cartes/v1/<planète>/k421/sol|foret|mucus/<saison>/<r>_<c>.webp      (8 × 16)
cartes/v1/<planète>/k421/eau/<saison>_<A|mi|B>/<r>_<c>.webp
cartes/v1/<planète>/k421/k42/<calque>/<état>/<r>_<c>.webp           (4 × 8)
cartes/v1/<planète>/k421/fond/<calque>/<planète>_<état>.webp
```

- La source est `maquettes/outils/carte/d327/rendu/sorties/<planète>/k421/`. Ce dossier est **en lecture seule**.
- On envoie seulement les `.webp` et les `.vide`.
- On n'envoie pas `k421_ancien`, `k421_avant16`, ni les `*.txt`, `*.log`, `FINI` et `FINI16`.
- Une nouvelle reprise des cartes va dans `cartes/v2/…`. On change ensuite `CARTES_ADRESSE` : les anciennes tuiles restent en cache sans gêner.

## Le manifeste

Le client a besoin de la liste des tuiles présentes. On la génère depuis le dossier des rendus :

```
fondation manifeste-cartes <dossier des sorties> k421 > manifeste.json
```

C'est le binaire du serveur, lancé dans le conteneur de développement. On pose ce fichier en `cartes/v1/manifeste.json`.

Seules les planètes dont le rendu est fini y figurent : celles qui ont un fichier `FINI`.

## Réglages côté Cloudflare (à faire par Preda)

- **Sous-domaine** relié au seau, par exemple `cartes.<domaine>`, plutôt que l'adresse `r2.dev`, qui est limitée.
- **Cache** : `Cache-Control: public, max-age=31536000, immutable` sur toutes les tuiles. Elles ne changent jamais dans une même version.
- **Manifeste** : un cache court, par exemple `max-age=300`.
- **CORS** :
  - `GET` et `HEAD` permis depuis l'adresse du jeu (prod et test) ;
  - en-tête `Content-Type` exposé.

  Le client charge les tuiles avec `crossOrigin="anonymous"` et lit le manifeste par `fetch`.

## Côté serveur du jeu

- Variable `CARTES_ADRESSE=https://cartes.<domaine>/cartes/v1`, sans « / » final. Seul le https est accepté (ou http sur localhost).
- Effets de cette variable :
  - `/cartes/manifeste.json` renvoie (307) vers `<adresse>/manifeste.json`. Le navigateur suit le renvoi et prend ensuite les tuiles à côté du manifeste, dans `<adresse>/<planète>/k421/…`.
  - La politique de sécurité (CSP) autorise l'origine de cette adresse pour les images et les requêtes.
  - Elle passe avant `CARTES_DOSSIER`, qui reste le moyen de servir les cartes en local sur le PC.
- Sans la variable, rien ne change : le serveur sert le dossier local s'il en a un, sinon le jeu garde les images embarquées.
- D1567 : ces images embarquées sont des aperçus tirés des mêmes cartes. Quand une carte change, les refaire avec `outils/apercus-cartes.mjs`.
