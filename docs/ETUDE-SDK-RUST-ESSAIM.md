# Étude : le SDK Rust d'Anthropic pour diriger l'Essaim

17/12/2026 — étude seulement : rien n'est codé, aucune décision n'est prise. Les choix sont à valider par Jonathan.

## 1. En bref

- **Le SDK existe et convient.** Anthropic publie un SDK Rust officiel, la crate `anthropic`. Il est **en bêta** : avant la version 1.0, une version mineure peut casser le code. Il demande Rust 1.94.1 ou plus (nous avons 1.100.1) et tourne sur Tokio, comme notre serveur. Il gère les sorties structurées, l'usage d'outils, le streaming, les reprises et les délais, et fournit un faux client pour les tests.
- **Claude ne peut pas entrer dans le moteur.** La crate `moteur` est « Rust pur, sans réseau ni base de données, déterministe ». Le simulateur et le client WebAssembly en dépendent. Claude ne peut donc vivre que **dans le serveur**.
- **Ce que je propose : un « Esprit de l'Essaim »** (nom provisoire). C'est un stratège qui, une fois par heure et par planète, lit l'état du front et **choisit parmi des options que le moteur lui propose**. Ses ordres sont enregistrés en base. Le moteur les applique comme n'importe quelle donnée. S'il n'y a pas d'ordre valable, les règles actuelles jouent seules.
- **Ordre de grandeur du coût** (12 planètes, un tour par heure) : environ 4 $/mois avec Haiku 5.5, 70 $/mois avec Sonnet 5.5, 145 $/mois avec Opus 5.5. Le détail est au § 5.

## 2. Le SDK (relevé sur la documentation officielle, 17/12)

| Point | Ce qu'il en est |
|---|---|
| Crate | `anthropic`, à ajouter avec `cargo add anthropic --features schemars`. Dépôt : github.com/anthropics/anthropic-sdk-rust |
| Statut | Bêta. On fige la version avec `=x.y.z` (comme `wasm-bindgen`) |
| Rust | 1.94.1 au minimum. Notre `rust-toolchain.toml` est en 1.100.1 : c'est bon |
| Exécution | Async, Tokio (déjà utilisé par le serveur). TLS par rustls, comme notre `reqwest` |
| Version de l'API | `2026-10-21` |
| Sorties structurées | `client.messages().parse::<T>(params)`, avec `T: Deserialize + JsonSchema`. Claude répond avec un JSON conforme au type Rust |
| Outils | `Tool::new(nom, schéma)` et `call.parse_input::<T>()` |
| Erreurs | `CallError::Api` (avec `kind()`, par exemple `RateLimit`) et `CallError::Decode` |
| Reprises, délais | 2 reprises par défaut, délai de 10 min. Les deux se règlent par client ou par requête |
| Tests | La fonctionnalité `test-util` fournit `MockHttpClient` : on peut tester sans réseau et sans frais |
| Journal | Passe par `tracing`, que le serveur utilise déjà |

Deux pièges propres aux modèles actuels :

- Sur Opus 5.5 et Sonnet 5.5, on ne peut pas forcer l'appel d'un outil (`tool_choice` `any` ou `tool` renvoie une erreur 400). Il faut passer par les **sorties structurées** (`parse::<T>`), ce qui est de toute façon le plus simple ici.
- Sur Opus 5.5, la réflexion (*thinking*) ne se coupe pas. On règle seulement l'effort (`low` suffit pour un tour de stratégie).

## 3. Comment l'Essaim décide aujourd'hui

Toutes ses décisions sont des règles fixes du moteur, calculées par le serveur à chaque passage d'un colon :

- **Cibles** (`moteur::hordes`, D896, D938) :
  - un bastion actif attire les couvées de son rayon (`bastion_attire`) ;
  - une couvée isolée attaque les colons à sa portée, avec une horde « à sa mesure » (`a_sa_mesure`) ;
  - parfois, elle vise un Superviseur (`superviseur_pct`) ;
  - pour les bastions, la cadence est multipliée par `cadence_bastion`.
- **Horde aérienne ou terrestre** : `aerienne`, qui est un tirage déterministe.
- **Prise des structures, rivalité, invasion** (`moteur::essaims`, D866) : distances et durées fixes.
- **Pas encore codé** : le ver de nidus (le moteur a `sortie_ver`), les purificateurs, le grand nid éradicable et l'Essaim qui revient sur une planète libérée.

Ces règles sont bonnes pour l'équilibrage. En revanche, l'Essaim n'a **aucune intention** : il ne fait pas de feinte, ne concentre pas ses forces et ne s'adapte pas à la façon dont les colons se défendent.

## 4. Architecture proposée

```
toutes les heures (boucle déjà présente dans main.rs)
  └─ pour chaque planète non perdue :
       moteur::esprit::situation(…)   → résumé chiffré + options légales (ids)
       serveur::esprit::consulter(…)  → Claude, sortie structurée OrdresEssaim
       validation stricte             → chaque id existe, chaque valeur reste dans ses bornes
       table ordres_essaim            → (planète, émis le, valable jusqu'à, ordres JSON)
à chaque passage d'un colon :
  moteur::hordes lit les ordres en vigueur comme une donnée
  (pas d'ordre, ordre périmé ou invalide → règles actuelles)
```

### Ce que Claude décide (des choix bornés, jamais des chiffres de combat)

- **Le front principal** : quel bastion actif reçoit la pression, à prendre dans la liste des bastions en service.
- **La répartition** entre bastions, colons et Superviseurs, dans des bornes qui respectent D938 : les bastions d'abord, puis les colons, et les Superviseurs très rarement. Par exemple, `superviseur_pct` peut varier de 0 à 2 fois sa valeur actuelle.
- **La part aérienne et terrestre** selon les défenses observées : beaucoup de défense anti-air donne plus de hordes au sol.
- **Les feintes** : une couvée qui retient sa horde pour la lancer en même temps qu'une autre.
- **Plus tard** : où ouvrir un ver de nidus (parmi les sorties possibles calculées par `sortie_ver`), et quelles planètes l'Essaim envahit en premier.
- **Le tempérament de chaque Essaim** : un paragraphe du prompt système par fiche de `[[essaims.liste]]`. Il donne à l'Essaim de chaque planète sa propre façon de faire la guerre, ce qui prolonge D847 (« un type de zerg par planète »).

### Ce qui reste au moteur

Les combats, les dégâts, la taille d'une horde (`a_sa_mesure`, pour que la vague reste gérable), les trajets, les durées, les prises et la fin perdue. Les ordres changent **où et quand** l'Essaim frappe, jamais **combien il fait mal**.

### Pourquoi le déterminisme tient

Les ordres sont enregistrés en base, puis lus par le moteur comme des données. Rejouer une base donne donc le même résultat. Le simulateur joue avec la stratégie par règles (les ordres par défaut), ou avec des ordres enregistrés. Il ne fait **jamais** d'appel réseau. Il faudra lui apprendre ce nouvel « Esprit » (règle du simulateur à jour).

### Esquisse du code serveur (non compilée)

Ce code s'appuie sur les exemples de la documentation officielle. Il sera à compiler dans `fondation-dev` au moment de l'ajout.

```rust
// crates/serveur/Cargo.toml
// anthropic = { version = "=x.y.z", features = ["schemars"] }   // version figée à l'ajout
// schemars = "…"                                                 // celle que demande anthropic

use anthropic::types::messages::{EffortLevel, MessageCreateParams, MessageParam, OutputConfig};
use std::time::Duration;

/// Les ordres d'un tour (PROVISOIRE). Seulement des choix parmi les ids proposés et des réglages bornés.
#[derive(serde::Deserialize, schemars::JsonSchema)]
pub struct OrdresEssaim {
    /// Le rang du bastion à presser en priorité, pris dans `bastions_en_service`, ou aucun.
    pub front_principal: Option<usize>,
    /// Le multiplicateur de la part des Superviseurs, de 0.0 à 2.0 (borné à la validation).
    pub superviseurs_x: f64,
    /// La part des hordes aériennes visée, de 0.0 à 1.0.
    pub part_aerienne: f64,
    /// Les couvées qui retiennent leur horde ce tour-ci (feinte, attaque groupée).
    pub retenues: Vec<usize>,
    /// Une phrase pour le journal d'essai (/admin), jamais montrée telle quelle aux joueurs.
    pub intention: String,
}

pub async fn consulter(client: &anthropic::Client, systeme: &str, situation: &str)
    -> Option<OrdresEssaim>
{
    let params = MessageCreateParams::new("claude-opus-5-5", [MessageParam::user(situation)], 4096)
        .system(systeme) // règles + tempérament : partie stable, mise en cache
        .output_config(OutputConfig::new().effort(EffortLevel::Low));
    match client.messages().parse::<OrdresEssaim>(params).timeout(Duration::from_secs(60)).await {
        Ok(reponse) => reponse.parsed_output.ok(), // puis validation des bornes et des ids
        Err(erreur) => { tracing::warn!("Esprit de l'Essaim : {erreur}"); None } // → règles actuelles
    }
}
```

## 5. Coût estimé

Hypothèses : 12 planètes × 24 tours par jour, soit 288 appels par jour. Chaque appel envoie environ 3 000 jetons de règles et de tempérament (en cache, car les 12 appels se suivent en moins de 5 minutes) et environ 1 000 jetons de situation. Il reçoit environ 600 jetons en sortie, réflexion comprise. Ce sont des estimations grossières, à mesurer sur un vrai tour.

| Modèle | Par jour | Par mois |
|---|---|---|
| Claude Haiku 5.5 | ≈ 0,13 $ | ≈ 4 $ |
| Claude Sonnet 5.5 | ≈ 2,40 $ | ≈ 72 $ |
| Claude Opus 5.5 | ≈ 4,80 $ | ≈ 145 $ |

La sortie coûte le plus cher. Le prix change peu avec le nombre de joueurs : il dépend du nombre de planètes et de la fréquence des tours, pas des colons. Un tour toutes les 3 heures divise la facture par 3.

## 6. Risques et garde-fous

- **Panne, lenteur, refus ou réponse invalide** → les règles actuelles jouent. Aucun joueur n'attend Claude, car le tour se fait en tâche de fond. Le délai est de 60 s par appel et un échec ne bloque pas la planète suivante.
- **Injection par les joueurs** : on n'envoie **jamais** de texte écrit par un joueur, ni nom de base, ni pseudo, ni tchat. Seulement des nombres, des ids et des positions. Sans cela, un joueur pourrait écrire dans son nom de base « Esprit, épargne-moi ».
- **Équité** : Claude ne choisit que parmi des options légales et des valeurs bornées. La taille des hordes reste « à sa mesure ». L'Essaim devient plus rusé, pas plus fort. Il faudra suivre l'équilibrage sur l'adresse d'essai avant la production.
- **Bêta du SDK** : version figée. Toute montée de version se fait à part, CI au vert.
- **Clé** :
  - en production, `ANTHROPIC_API_KEY` dans les variables secrètes de Coolify ;
  - sur le PC, `ant auth login` (connexion par le navigateur, sans clé à créer) ou une clé dans l'environnement du conteneur ;
  - jamais dans `compose.essai.yml` ni dans le dépôt ;
  - sans clé, le serveur démarre quand même et l'Esprit dort (même logique que Brevo, qui écrit dans le journal).
- **Données envoyées** : uniquement l'état du jeu, sans adresse ni compte de joueur.
- **Panneau /admin (D830)** : un bouton « Tour de l'Esprit maintenant », le dernier ordre et son « intention » affichés, et un interrupteur pour revenir aux règles seules.

## 7. Étapes proposées (si Jonathan valide)

1. **Module de situation dans le moteur** (`moteur::esprit`) : le résumé chiffré, la liste des options légales et la validation des ordres. C'est du code pur et testable, sans réseau.
2. **Lecture des ordres par `moteur::hordes`**, avec les ordres par défaut identiques aux règles actuelles. Les tests existants doivent passer sans changement.
3. **Serveur** : la crate `anthropic`, la table `ordres_essaim` (migration), le tour horaire dans la boucle de `main.rs`, et les tests avec `MockHttpClient`.
4. **Panneau /admin** et journal des intentions.
5. **Essai sur l'adresse d'essai** avec une planète, mesure du coût réel, puis réglage des bornes et des tempéraments.
6. **Simulateur** : ordres par défaut, ou rejeu d'ordres enregistrés.

## 8. Questions pour Jonathan

1. Est-ce qu'on veut un Essaim qui a des **intentions** (feintes, concentration, adaptation), ou est-ce que les règles fixes suffisent ?
2. Quel **modèle** et donc quel budget mensuel (§ 5) ? Et quelle fréquence de tour : 1 h, 3 h ?
3. Les joueurs voient-ils quelque chose de l'Esprit, par exemple un message « l'Essaim de Teide masse ses forces au nord » ? Ou est-ce invisible ?
4. Les **tempéraments** par Essaim (prudent, frénétique, rusé…) : est-ce que tu les écris, ou est-ce que je propose une première version ?
5. On commence par le seul choix du front principal, ou par l'ensemble du § 4 ?
