//! Réglages du serveur, lus dans les variables d'environnement (posées dans Coolify).
//! Aucun secret n'est écrit dans le dépôt.

use std::env;
use std::net::SocketAddr;
use std::path::PathBuf;

/// Où tourne ce serveur.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Environnement {
    /// Sur le PC du développeur (essais).
    Local,
    /// Adresse de test en ligne.
    Test,
    /// Le vrai jeu.
    Prod,
}

impl Environnement {
    pub fn nom(self) -> &'static str {
        match self {
            Environnement::Local => "local",
            Environnement::Test => "test",
            Environnement::Prod => "prod",
        }
    }
}

/// Tous les réglages du serveur.
#[derive(Clone)]
pub struct Config {
    /// Adresse de la base PostgreSQL (`DATABASE_URL`).
    pub database_url: String,
    /// Adresse publique du site, sans barre finale (`PUBLIC_URL`), ex. `https://fondation.exemple.net`.
    pub url_publique: String,
    /// Adresse d'écoute dans le conteneur (`ADRESSE_ECOUTE`, par défaut `0.0.0.0:8080`).
    /// On n'utilise pas `PORT` : Coolify l'écrase au démarrage.
    pub adresse: SocketAddr,
    /// Dossier des fichiers de l'interface (`DOSSIER_CLIENT`).
    pub dossier_client: PathBuf,
    /// `ENVIRONNEMENT` : `local`, `test` ou `prod`.
    pub environnement: Environnement,
    /// Clé de l'API Brevo (`BREVO_API_KEY`). Absente : les mails sont écrits dans le journal (jamais en prod).
    pub brevo_cle: Option<String>,
    /// Adresse d'expédition des mails (`MAIL_EXPEDITEUR`), validée dans Brevo.
    pub mail_expediteur: String,
    /// Nom affiché de l'expéditeur (`MAIL_EXPEDITEUR_NOM`).
    pub mail_expediteur_nom: String,
    /// Code d'invitation demandé à l'inscription (`CODE_INVITATION`). Absent : inscription libre.
    pub code_invitation: Option<String>,
    /// Les comptes (adresses mail, séparées par des virgules) qui peuvent régler la vitesse du temps
    /// de leur base (`COMPTES_TEMPS`, D556). Ignorée en prod.
    pub comptes_temps: Vec<String>,
    /// Les comptes d'administration (`COMPTES_ADMIN`, adresses séparées par des virgules) : ceux de Preda. Eux seuls
    /// voient le camp de marché noir et les couvées dans la colonne. Ignorée en prod.
    pub comptes_admin: Vec<String>,
    /// D1405 : les comptes qui mènent le Gouvernement (`COMPTES_GOUVERNEMENT`, adresses séparées par des virgules ;
    /// `adresse:planete` pour une seule planète, sinon toutes). Valable aussi en production : ils lisent le rapport du
    /// Gouvernement et posent ses ordres depuis sa page. Hors production, les comptes d'administration en sont aussi.
    pub comptes_gouvernement: Vec<(String, Option<String>)>,
    /// D2049 : les comptes qui modèrent (`COMPTES_MODERATION`, adresses séparées par des virgules), aussi en production. Hors
    /// production, les comptes d'administration en sont.
    pub comptes_moderation: Vec<String>,
    /// D2056 : ceux qui peuvent jouer comme un joueur pour le débloquer (`COMPTES_DEPANNAGE`, aussi en production). Hors
    /// production, les comptes d'administration en sont.
    pub comptes_depannage: Vec<String>,
    /// La clé de l'équipe d'animation (`ANIMATION_CLE`, D641) : elle décerne des hauts faits.
    /// Absente : personne ne le peut.
    pub animation_cle: Option<String>,
    /// D1177 : la clé des rapports de chaque camp (`RAPPORTS_CLE`, 16 caractères au moins), pour un stratège qui tourne
    /// à côté du jeu (en-tête `x-cle-rapports`). Absente : seuls les comptes d'essai les lisent, hors production.
    pub rapports_cle: Option<String>,
    /// D1194 (Preda, 18/12, Q-K293 : « oui, code l'horloge ») : toutes les combien de secondes le serveur fait avancer
    /// chaque planète habitée (front, trains d'État, couvées, hordes), même sans colon connecté (`HORLOGE_PLANETES_S`,
    /// 600 par défaut, 0 l'arrête).
    pub horloge_planetes_s: u64,
    /// D844 : la chance (%) qu'un Superviseur repère un pillard qu'il a en vue, à la place de celle des données
    /// (`REPERAGE_PCT`, pour les essais : 100 = toujours repéré, 0 = jamais). Ignorée en prod.
    pub reperage_pct: Option<f64>,
    /// D741 : le Tiki Bar ouvert à toute heure (`TIKI_TOUJOURS_OUVERT=1`, pour les essais). Ignorée en prod.
    pub tiki_toujours_ouvert: bool,
    /// D1118 : le dossier des cartes rendues au K421 (`CARTES_DOSSIER`), une planète par sous-dossier. Absent : le
    /// client garde les images embarquées.
    pub cartes_dossier: Option<PathBuf>,
    /// D1118 : le sous-dossier des rendus dans chaque planète (`CARTES_SOUS_DOSSIER`, par défaut `k421`).
    pub cartes_sous_dossier: String,
    /// D1152 (Preda, 17/12 : les cartes sur Cloudflare R2, rangées `cartes/v1/<planète>/k421/…`) : l'adresse des
    /// cartes hébergées ailleurs, version comprise (`CARTES_ADRESSE`, par exemple `https://cartes.exemple.fr/cartes/v1`).
    /// Posée, le manifeste renvoie là-bas et le navigateur y prend les tuiles ; elle passe avant `CARTES_DOSSIER`.
    pub cartes_adresse: Option<String>,
}

/// D1152 : une adresse de cartes acceptable : en https (ou http sur la machine), sans « / » final, sans guillemet ni
/// espace (elle entre dans la politique de sécurité).
fn adresse_cartes(brute: String) -> Option<String> {
    let adresse = brute.trim_end_matches('/').to_string();
    let schema = adresse.starts_with("https://") || adresse.starts_with("http://localhost");
    let propre = adresse
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || "-._~:/".contains(c));
    (schema && propre).then_some(adresse)
}

/// D1152 : l'origine (schéma, hôte, port) d'une adresse de cartes, pour la politique de sécurité.
pub fn origine(adresse: &str) -> &str {
    let debut = adresse.find("://").map_or(0, |i| i + 3);
    adresse[debut..]
        .find('/')
        .map_or(adresse, |i| &adresse[..debut + i])
}

/// Version du programme, gravée à la construction de l'image (`FONDATION_VERSION`).
pub const VERSION: &str = match option_env!("FONDATION_VERSION") {
    Some(v) => v,
    None => "dev",
};

fn variable(nom: &str) -> Option<String> {
    env::var(nom)
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

/// D1405 : `a@b.fr, c@d.fr:teide` → [(a@b.fr, toutes), (c@d.fr, teide)].
pub(crate) fn lire_comptes_gouvernement(liste: &str) -> Vec<(String, Option<String>)> {
    liste
        .split(',')
        .filter_map(|entree| {
            let (adresse, planete) = match entree.trim().split_once(':') {
                Some((a, p)) => (a, Some(p.trim().to_lowercase()).filter(|p| !p.is_empty())),
                None => (entree, None),
            };
            let adresse = adresse.trim().to_lowercase();
            (!adresse.is_empty()).then_some((adresse, planete))
        })
        .collect()
}

/// Des adresses séparées par des virgules, en minuscules.
fn adresses(liste: &str) -> Vec<String> {
    liste
        .split(',')
        .map(|adresse| adresse.trim().to_lowercase())
        .filter(|adresse| !adresse.is_empty())
        .collect()
}

impl Config {
    /// D2049 : ce compte peut-il modérer ?
    pub fn modere(&self, email: &str) -> bool {
        let email = email.to_lowercase();
        self.comptes_moderation.contains(&email) || self.comptes_admin.contains(&email)
    }

    /// D2056 : ce compte peut-il jouer comme un autre ?
    pub fn depanne(&self, email: &str) -> bool {
        let email = email.to_lowercase();
        self.comptes_depannage.contains(&email) || self.comptes_admin.contains(&email)
    }

    /// D1405 : les planètes dont ce compte mène le Gouvernement (les comptes d'administration : toutes).
    pub fn planetes_gouvernees(&self, email: &str) -> Vec<String> {
        let email = email.to_lowercase();
        let toutes = || {
            moteur::donnees::PLANETES_OUVERTES
                .iter()
                .map(|p| p.to_string())
                .collect()
        };
        if self.comptes_admin.contains(&email) {
            return toutes();
        }
        let mut planetes: Vec<String> = Vec::new();
        for (adresse, planete) in &self.comptes_gouvernement {
            if *adresse != email {
                continue;
            }
            match planete {
                None => return toutes(),
                Some(p)
                    if moteur::donnees::PLANETES_OUVERTES.contains(&p.as_str())
                        && !planetes.contains(p) =>
                {
                    planetes.push(p.clone())
                }
                Some(_) => {}
            }
        }
        planetes
    }

    /// Lit les réglages ; renvoie un message clair si l'un d'eux manque ou est faux.
    pub fn depuis_env() -> Result<Config, String> {
        let database_url =
            variable("DATABASE_URL").ok_or("la variable DATABASE_URL est absente")?;
        let url_publique = variable("PUBLIC_URL")
            .ok_or("la variable PUBLIC_URL est absente")?
            .trim_end_matches('/')
            .to_string();
        if !(url_publique.starts_with("https://") || url_publique.starts_with("http://")) {
            return Err("PUBLIC_URL doit commencer par https:// (ou http:// en local)".into());
        }
        let environnement = match variable("ENVIRONNEMENT").as_deref() {
            None | Some("local") => Environnement::Local,
            Some("test") => Environnement::Test,
            Some("prod") => Environnement::Prod,
            Some(autre) => {
                return Err(format!(
                    "ENVIRONNEMENT vaut « {autre} » : attendu local, test ou prod"
                ))
            }
        };
        let adresse: SocketAddr = variable("ADRESSE_ECOUTE")
            .unwrap_or_else(|| "0.0.0.0:8080".into())
            .parse()
            .map_err(|_| "ADRESSE_ECOUTE est invalide (exemple : 0.0.0.0:8080)")?;
        let dossier_client =
            PathBuf::from(variable("DOSSIER_CLIENT").unwrap_or_else(|| "client/dist".into()));
        let brevo_cle = variable("BREVO_API_KEY");
        if environnement == Environnement::Prod {
            if brevo_cle.is_none() {
                return Err("en prod, BREVO_API_KEY est obligatoire".into());
            }
            if !url_publique.starts_with("https://") {
                return Err("en prod, PUBLIC_URL doit être en https://".into());
            }
        }
        // D556 : la vitesse du temps est un outil d'essai ; en prod, personne n'y a droit.
        let comptes_temps = match variable("COMPTES_TEMPS") {
            Some(liste) if environnement != Environnement::Prod => adresses(&liste),
            _ => Vec::new(),
        };
        let comptes_admin = match variable("COMPTES_ADMIN") {
            Some(liste) if environnement != Environnement::Prod => adresses(&liste),
            _ => Vec::new(),
        };
        let comptes_moderation = adresses(&variable("COMPTES_MODERATION").unwrap_or_default());
        let comptes_depannage = adresses(&variable("COMPTES_DEPANNAGE").unwrap_or_default());
        let comptes_gouvernement = variable("COMPTES_GOUVERNEMENT")
            .map(|liste| lire_comptes_gouvernement(&liste))
            .unwrap_or_default();
        let mail_expediteur = variable("MAIL_EXPEDITEUR");
        if brevo_cle.is_some() && mail_expediteur.is_none() {
            return Err("MAIL_EXPEDITEUR est obligatoire quand BREVO_API_KEY est posée".into());
        }
        Ok(Config {
            database_url,
            url_publique,
            adresse,
            dossier_client,
            environnement,
            brevo_cle,
            mail_expediteur: mail_expediteur.unwrap_or_else(|| "fondation@localhost".into()),
            mail_expediteur_nom: variable("MAIL_EXPEDITEUR_NOM")
                .unwrap_or_else(|| "Fondation".into()),
            code_invitation: variable("CODE_INVITATION"),
            comptes_temps,
            comptes_admin,
            comptes_gouvernement,
            comptes_moderation,
            comptes_depannage,
            animation_cle: variable("ANIMATION_CLE").filter(|cle| cle.len() >= 16),
            rapports_cle: variable("RAPPORTS_CLE").filter(|cle| cle.len() >= 16),
            horloge_planetes_s: variable("HORLOGE_PLANETES_S")
                .and_then(|v| v.parse().ok())
                .unwrap_or(600),
            reperage_pct: variable("REPERAGE_PCT")
                .filter(|_| environnement != Environnement::Prod)
                .and_then(|v| v.parse().ok()),
            tiki_toujours_ouvert: environnement != Environnement::Prod
                && variable("TIKI_TOUJOURS_OUVERT").is_some_and(|v| v == "1"),
            cartes_dossier: variable("CARTES_DOSSIER").map(PathBuf::from),
            cartes_sous_dossier: variable("CARTES_SOUS_DOSSIER").unwrap_or_else(|| "k421".into()),
            cartes_adresse: variable("CARTES_ADRESSE").and_then(adresse_cartes),
        })
    }

    /// Le site est-il servi en https ? (cookies « Secure », en-tête HSTS)
    pub fn securise(&self) -> bool {
        self.url_publique.starts_with("https://")
    }

    /// Réglages pour les tests automatiques.
    pub fn pour_tests() -> Config {
        Config {
            database_url: String::new(),
            url_publique: "http://localhost:8080".into(),
            adresse: "127.0.0.1:0".parse().expect("adresse valide"),
            dossier_client: PathBuf::from("client/dist"),
            environnement: Environnement::Local,
            brevo_cle: None,
            mail_expediteur: "fondation@localhost".into(),
            mail_expediteur_nom: "Fondation".into(),
            code_invitation: None,
            comptes_temps: Vec::new(),
            comptes_admin: Vec::new(),
            comptes_gouvernement: Vec::new(),
            comptes_moderation: Vec::new(),
            comptes_depannage: Vec::new(),
            animation_cle: None,
            rapports_cle: None,
            // Les parcours font avancer les planètes eux-mêmes (`bases::avancer_planetes`).
            horloge_planetes_s: 0,
            // Les parcours suivent un pillard du début à la fin : il est toujours repéré.
            reperage_pct: Some(100.0),
            // Les parcours ne dépendent pas de l'heure du jour.
            tiki_toujours_ouvert: true,
            cartes_dossier: None,
            cartes_sous_dossier: "k421".into(),
            cartes_adresse: None,
        }
    }
}

#[cfg(test)]
mod tests_cartes {
    use super::*;

    #[test]
    fn l_adresse_des_cartes() {
        assert_eq!(
            adresse_cartes("https://cartes.exemple.fr/cartes/v1/".into()).as_deref(),
            Some("https://cartes.exemple.fr/cartes/v1")
        );
        assert_eq!(adresse_cartes("http://exemple.fr/cartes".into()), None);
        assert_eq!(adresse_cartes("https://x.fr/a b".into()), None);
        assert_eq!(adresse_cartes("https://x.fr/'self'".into()), None);
        assert_eq!(
            origine("https://cartes.exemple.fr/cartes/v1"),
            "https://cartes.exemple.fr"
        );
        assert_eq!(origine("http://localhost:9000"), "http://localhost:9000");
    }
}
