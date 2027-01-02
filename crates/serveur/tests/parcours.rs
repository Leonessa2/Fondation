//! Tests du parcours d'un joueur, sur une vraie base PostgreSQL (une base neuve par test) :
//! inscription → mail → confirmation → connexion → déconnexion, mot de passe oublié, refus.
//!
//! Les mails ne partent pas : ils sont gardés en mémoire et relus par le test.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use serveur::config::Config;
use serveur::courrier::Courrier;
use serveur::etat::Etat;
use sqlx::PgPool;
use tower::ServiceExt;

struct Banc {
    app: Router,
    courrier: Arc<Courrier>,
}

fn banc_avec(base: PgPool, config: Config) -> Banc {
    let etat = Etat::new(base, config, Courrier::memoire());
    Banc {
        courrier: etat.courrier.clone(),
        app: serveur::application(etat),
    }
}

fn banc(base: PgPool) -> Banc {
    banc_avec(base, Config::pour_tests())
}

struct Reponse {
    statut: StatusCode,
    corps: Value,
    cookie: Option<String>,
}

impl Banc {
    async fn appel(
        &self,
        methode: Method,
        chemin: &str,
        corps: Option<Value>,
        cookie: Option<&str>,
    ) -> Reponse {
        let mut requete = Request::builder().method(methode).uri(chemin);
        if let Some(cookie) = cookie {
            requete = requete.header(header::COOKIE, cookie);
        }
        let requete = match corps {
            Some(valeur) => requete
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(valeur.to_string())),
            None => requete.body(Body::empty()),
        }
        .unwrap();
        // Comme en vrai, la requête a sa propre pile : sans cela, elle s'ajoute à celle de l'essai, qui déborde.
        let reponse = tokio::spawn(self.app.clone().oneshot(requete))
            .await
            .unwrap()
            .unwrap();
        let statut = reponse.status();
        // « fondation=abc; Path=/; … » → « fondation=abc »
        let cookie = reponse
            .headers()
            .get(header::SET_COOKIE)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.split(';').next())
            .map(str::to_string);
        let octets = reponse.into_body().collect().await.unwrap().to_bytes();
        let corps = serde_json::from_slice(&octets).unwrap_or(Value::Null);
        Reponse {
            statut,
            corps,
            cookie,
        }
    }

    async fn poster(&self, chemin: &str, corps: Value) -> Reponse {
        self.appel(Method::POST, chemin, Some(corps), None).await
    }

    /// Le jeton du lien contenu dans le dernier mail « envoyé ».
    fn jeton_du_dernier_mail(&self) -> String {
        let mails = self.courrier.mails_en_memoire();
        let mail = mails.last().expect("un mail aurait dû partir");
        let (_, fin) = mail
            .texte
            .split_once("jeton=")
            .expect("le mail contient un lien");
        fin.chars().take_while(|c| c.is_ascii_hexdigit()).collect()
    }

    fn nombre_de_mails(&self) -> usize {
        self.courrier.mails_en_memoire().len()
    }

    async fn inscrire(&self, email: &str, pseudo: &str, mdp: &str) -> Reponse {
        self.poster(
            "/api/inscription",
            json!({ "email": email, "pseudo": pseudo, "mot_de_passe": mdp, "planete": "teide" }),
        )
        .await
    }

    /// Inscrit et confirme un joueur ; renvoie son cookie de session.
    async fn joueur_confirme(&self, email: &str, pseudo: &str, mdp: &str) -> String {
        assert_eq!(
            self.inscrire(email, pseudo, mdp).await.statut,
            StatusCode::OK
        );
        let jeton = self.jeton_du_dernier_mail();
        let reponse = self
            .poster("/api/confirmation", json!({ "jeton": jeton }))
            .await;
        assert_eq!(reponse.statut, StatusCode::OK);
        reponse.cookie.expect("la confirmation connecte le joueur")
    }
}

const MDP: &str = "un-bon-mot-de-passe";

/// D978 : le Packageur posé au Chantier de toutes les bases, pour emballer des colis.
async fn donner_packageur(base: &PgPool) {
    sqlx::query(
        "update bases set etat = jsonb_set(etat, '{modules}', coalesce(etat->'modules', '{}'::jsonb) || '{\"chantier\": [\"packageur\"]}'::jsonb)",
    )
    .execute(base)
    .await
    .unwrap();
}

#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn parcours_complet(base: PgPool) {
    let banc = banc(base);

    // Personne n'est connecté.
    let moi = banc.appel(Method::GET, "/api/moi", None, None).await;
    assert_eq!(moi.statut, StatusCode::UNAUTHORIZED);

    // Inscription : un mail part, adressé à l'adresse en minuscules.
    let inscription = banc.inscrire("  Vasco@Exemple.FR ", "Vasco", MDP).await;
    assert_eq!(inscription.statut, StatusCode::OK);
    assert_eq!(banc.nombre_de_mails(), 1);
    assert_eq!(
        banc.courrier.mails_en_memoire()[0].destinataire,
        "vasco@exemple.fr"
    );

    // Tant que l'adresse n'est pas confirmée, la connexion est refusée.
    let trop_tot = banc
        .poster(
            "/api/connexion",
            json!({ "email": "vasco@exemple.fr", "mot_de_passe": MDP }),
        )
        .await;
    assert_eq!(trop_tot.statut, StatusCode::FORBIDDEN);
    assert_eq!(trop_tot.corps["erreur"], "email_non_confirme");

    // Confirmation par le lien du mail : le joueur est connecté.
    let jeton = banc.jeton_du_dernier_mail();
    let confirmation = banc
        .poster("/api/confirmation", json!({ "jeton": jeton }))
        .await;
    assert_eq!(confirmation.statut, StatusCode::OK);
    assert_eq!(confirmation.corps["pseudo"], "Vasco");
    let cookie = confirmation.cookie.expect("cookie de session");

    // Le lien ne sert qu'une fois.
    let rejoue = banc
        .poster("/api/confirmation", json!({ "jeton": jeton }))
        .await;
    assert_eq!(rejoue.statut, StatusCode::BAD_REQUEST);
    assert_eq!(rejoue.corps["erreur"], "lien_invalide");

    let moi = banc
        .appel(Method::GET, "/api/moi", None, Some(&cookie))
        .await;
    assert_eq!(moi.statut, StatusCode::OK);
    assert_eq!(moi.corps["email"], "vasco@exemple.fr");

    // Déconnexion : le cookie ne vaut plus rien.
    let sortie = banc
        .appel(Method::POST, "/api/deconnexion", None, Some(&cookie))
        .await;
    assert_eq!(sortie.statut, StatusCode::OK);
    let moi = banc
        .appel(Method::GET, "/api/moi", None, Some(&cookie))
        .await;
    assert_eq!(moi.statut, StatusCode::UNAUTHORIZED);

    // Reconnexion avec le mot de passe.
    let connexion = banc
        .poster(
            "/api/connexion",
            json!({ "email": "VASCO@exemple.fr", "mot_de_passe": MDP }),
        )
        .await;
    assert_eq!(connexion.statut, StatusCode::OK);
    let cookie = connexion.cookie.expect("cookie de session");
    let moi = banc
        .appel(Method::GET, "/api/moi", None, Some(&cookie))
        .await;
    assert_eq!(moi.corps["pseudo"], "Vasco");
}

#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn mauvais_identifiants(base: PgPool) {
    let banc = banc(base);
    banc.joueur_confirme("angie@exemple.fr", "Angie", MDP).await;

    let faux_mdp = banc
        .poster(
            "/api/connexion",
            json!({ "email": "angie@exemple.fr", "mot_de_passe": "pas-le-bon-mot" }),
        )
        .await;
    assert_eq!(faux_mdp.statut, StatusCode::UNAUTHORIZED);
    assert!(faux_mdp.cookie.is_none());

    // Même réponse pour une adresse inconnue : on ne révèle pas qui a un compte.
    let inconnu = banc
        .poster(
            "/api/connexion",
            json!({ "email": "personne@exemple.fr", "mot_de_passe": MDP }),
        )
        .await;
    assert_eq!(inconnu.statut, StatusCode::UNAUTHORIZED);
    assert_eq!(inconnu.corps, faux_mdp.corps);
}

#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn refus_a_l_inscription(base: PgPool) {
    let banc = banc(base);
    banc.joueur_confirme("varek@exemple.fr", "Varek", MDP).await;
    let mails_avant = banc.nombre_de_mails();

    for (email, pseudo, mdp, erreur) in [
        ("pas-un-email", "Malek", MDP, "email_invalide"),
        ("malek@exemple.fr", "M", MDP, "pseudo_invalide"),
        (
            "malek@exemple.fr",
            "Malek",
            "court",
            "mot_de_passe_trop_court",
        ),
    ] {
        let reponse = banc.inscrire(email, pseudo, mdp).await;
        assert_eq!(reponse.statut, StatusCode::BAD_REQUEST, "{erreur}");
        assert_eq!(reponse.corps["erreur"], erreur);
    }

    // Pseudo déjà pris (les majuscules ne comptent pas).
    let doublon = banc.inscrire("autre@exemple.fr", "VAREK", MDP).await;
    assert_eq!(doublon.statut, StatusCode::CONFLICT);
    assert_eq!(doublon.corps["erreur"], "pseudo_pris");
    assert_eq!(banc.nombre_de_mails(), mails_avant);

    // Adresse déjà inscrite : même réponse qu'une inscription normale, et un mail
    // « tu as déjà un compte » part vers son propriétaire.
    let deja = banc.inscrire("varek@exemple.fr", "Korvin", MDP).await;
    assert_eq!(deja.statut, StatusCode::OK);
    assert_eq!(banc.nombre_de_mails(), mails_avant + 1);
    let dernier = banc.courrier.mails_en_memoire().pop().unwrap();
    assert!(dernier.sujet.contains("déjà un compte"));
}

#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn mot_de_passe_oublie(base: PgPool) {
    let banc = banc(base);
    let ancien_cookie = banc
        .joueur_confirme("charly@exemple.fr", "Charly", MDP)
        .await;

    // Adresse inconnue : même réponse, aucun mail.
    let mails_avant = banc.nombre_de_mails();
    let inconnu = banc
        .poster(
            "/api/mot-de-passe/oubli",
            json!({ "email": "personne@exemple.fr" }),
        )
        .await;
    assert_eq!(inconnu.statut, StatusCode::OK);
    assert_eq!(banc.nombre_de_mails(), mails_avant);

    let demande = banc
        .poster(
            "/api/mot-de-passe/oubli",
            json!({ "email": "charly@exemple.fr" }),
        )
        .await;
    assert_eq!(demande.statut, StatusCode::OK);
    assert_eq!(banc.nombre_de_mails(), mails_avant + 1);
    let jeton = banc.jeton_du_dernier_mail();

    // Un lien de mot de passe ne peut pas servir de lien de confirmation.
    let detourne = banc
        .poster("/api/confirmation", json!({ "jeton": jeton }))
        .await;
    assert_eq!(detourne.statut, StatusCode::BAD_REQUEST);

    let nouveau = "un-nouveau-mot-de-passe";
    let change = banc
        .poster(
            "/api/mot-de-passe/nouveau",
            json!({ "jeton": jeton, "mot_de_passe": nouveau }),
        )
        .await;
    assert_eq!(change.statut, StatusCode::OK);

    // Le lien ne sert qu'une fois ; les anciennes sessions sont fermées.
    let rejoue = banc
        .poster(
            "/api/mot-de-passe/nouveau",
            json!({ "jeton": jeton, "mot_de_passe": "encore-un-autre-mot" }),
        )
        .await;
    assert_eq!(rejoue.statut, StatusCode::BAD_REQUEST);
    let moi = banc
        .appel(Method::GET, "/api/moi", None, Some(&ancien_cookie))
        .await;
    assert_eq!(moi.statut, StatusCode::UNAUTHORIZED);

    // L'ancien mot de passe ne marche plus, le nouveau oui.
    let ancien = banc
        .poster(
            "/api/connexion",
            json!({ "email": "charly@exemple.fr", "mot_de_passe": MDP }),
        )
        .await;
    assert_eq!(ancien.statut, StatusCode::UNAUTHORIZED);
    let bon = banc
        .poster(
            "/api/connexion",
            json!({ "email": "charly@exemple.fr", "mot_de_passe": nouveau }),
        )
        .await;
    assert_eq!(bon.statut, StatusCode::OK);
}

/// D1714 : `POST /api/compte/supprimer`.
async fn supprimer(banc: &Banc, cookie: &str, mdp: &str) -> Reponse {
    banc.appel(
        Method::POST,
        "/api/compte/supprimer",
        Some(json!({ "mot_de_passe": mdp })),
        Some(cookie),
    )
    .await
}

/// D1714 : le numéro d'un compte et celui de sa base.
async fn numeros(base: &PgPool, pseudo: &str) -> (uuid::Uuid, uuid::Uuid) {
    sqlx::query_as(
        "select c.id, b.id from comptes c join bases b on b.compte_id = c.id where c.pseudo = $1",
    )
    .bind(pseudo)
    .fetch_one(base)
    .await
    .unwrap()
}

/// D1714 : change l'état enregistré de la base d'un colon.
async fn regler_base(base: &PgPool, id: uuid::Uuid, f: impl FnOnce(&mut moteur::etat::EtatBase)) {
    let texte: String = sqlx::query_scalar("select etat::text from bases where id = $1")
        .bind(id)
        .fetch_one(base)
        .await
        .unwrap();
    let mut etat = serde_json::from_str::<moteur::etat::EtatBase>(&texte).unwrap();
    f(&mut etat);
    sqlx::query("update bases set etat = $2::jsonb where id = $1")
        .bind(id)
        .bind(serde_json::to_string(&etat).unwrap())
        .execute(base)
        .await
        .unwrap();
}

fn heure_reelle() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64
}

/// D1714 : le mot de passe est redemandé ; ensuite tout est effacé, les sessions fermées, et l'adresse et le nom
/// redeviennent libres.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn supprimer_son_compte(base: PgPool) {
    let banc = banc(base.clone());
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let varek = banc.joueur_confirme("varek@exemple.fr", "Varek", MDP).await;
    for cookie in [&helia, &varek] {
        let lue = banc
            .appel(Method::GET, "/api/base", None, Some(cookie))
            .await;
        assert_eq!(lue.statut, StatusCode::OK);
    }
    // Une deuxième session, sur un autre appareil.
    let ailleurs = banc
        .poster(
            "/api/connexion",
            json!({ "email": "helia@exemple.fr", "mot_de_passe": MDP }),
        )
        .await
        .cookie
        .unwrap();

    let personne = banc
        .poster("/api/compte/supprimer", json!({ "mot_de_passe": MDP }))
        .await;
    assert_eq!(personne.statut, StatusCode::UNAUTHORIZED);
    let refus = supprimer(&banc, &helia, "pas-le-bon-mot").await;
    assert_eq!(refus.statut, StatusCode::FORBIDDEN);
    assert_eq!(refus.corps["erreur"], "mot_de_passe_incorrect");
    let moi = banc
        .appel(Method::GET, "/api/moi", None, Some(&helia))
        .await;
    assert_eq!(moi.statut, StatusCode::OK, "rien n'a changé");

    let mails = banc.nombre_de_mails();
    let fait = supprimer(&banc, &helia, MDP).await;
    assert_eq!(fait.statut, StatusCode::OK, "{:?}", fait.corps);
    assert_eq!(fait.cookie.as_deref(), Some("fondation="));
    assert_eq!(banc.nombre_de_mails(), mails + 1);
    assert_eq!(
        banc.courrier.mails_en_memoire()[mails].destinataire,
        "helia@exemple.fr"
    );
    for cookie in [&helia, &ailleurs] {
        let moi = banc
            .appel(Method::GET, "/api/moi", None, Some(cookie))
            .await;
        assert_eq!(moi.statut, StatusCode::UNAUTHORIZED);
    }
    let (comptes, bases): (i64, i64) =
        sqlx::query_as("select (select count(*) from comptes), (select count(*) from bases)")
            .fetch_one(&base)
            .await
            .unwrap();
    assert_eq!((comptes, bases), (1, 1), "il ne reste que Varek");
    let lue = banc
        .appel(Method::GET, "/api/base", None, Some(&varek))
        .await;
    assert_eq!(lue.statut, StatusCode::OK, "{:?}", lue.corps);

    // La même adresse et le même nom servent à nouveau, pour une base neuve ; ce compte sans base s'efface aussi.
    let encore = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let fait = supprimer(&banc, &encore, MDP).await;
    assert_eq!(fait.statut, StatusCode::OK, "{:?}", fait.corps);
}

/// D1714 : cinq mots de passe faux, et il faut attendre.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn supprimer_son_compte_ne_se_devine_pas(base: PgPool) {
    let banc = banc(base);
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    for _ in 0..5 {
        let refus = supprimer(&banc, &helia, "pas-le-bon-mot").await;
        assert_eq!(refus.statut, StatusCode::FORBIDDEN);
    }
    let trop = supprimer(&banc, &helia, MDP).await;
    assert_eq!(trop.statut, StatusCode::TOO_MANY_REQUESTS);
}

/// D1714 : les prêts, le fret, les convois, les hordes et les registres des autres survivent au départ d'Helia.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_compte_supprime_ne_coute_rien_aux_autres(base: PgPool) {
    vider_les_tresors(&base).await;
    let mut config = Config::pour_tests();
    config.rapports_cle = Some("une-cle-de-rapports-assez-longue".into());
    let banc = banc_avec(base.clone(), config);
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let varek = banc.joueur_confirme("varek@exemple.fr", "Varek", MDP).await;
    for cookie in [&helia, &varek] {
        banc.appel(Method::GET, "/api/base", None, Some(cookie))
            .await;
    }
    let (compte_h, h) = numeros(&base, "Helia").await;
    let (_, v) = numeros(&base, "Varek").await;
    regler_base(&base, v, |e| {
        e.tutoriel = moteur::etat::TUTO_LIBRE;
        e.tx = 1_000;
        e.commandes.clear();
    })
    .await;
    let t = heure_reelle();
    let executer = |requete: &'static str| {
        let base = base.clone();
        async move {
            sqlx::query(requete)
                .bind(h)
                .bind(v)
                .bind(t)
                .execute(&base)
                .await
                .unwrap_or_else(|e| panic!("{requete} : {e}"));
        }
    };
    // Varek a prêté 1 000 TX à Helia, qui en a rendu 200 (pas encore touchés).
    executer(
        "insert into prets_traders (offre, preteur, emprunteur, montant_tx, taux_pct, jours, verse_tx) \
         select 1, $2, $1, 1000, 10, 7, 200 where $3 > 0",
    )
    .await;
    executer("insert into tresor (planete, tx) select 'teide', 5000 where $1 <> $2 and $3 > 0")
        .await;
    // Le fret : d'Helia à Varek, un envoi arrivé et un que personne n'a pris ; de Varek à Helia, un à la bourse.
    executer(
        "insert into fret_envois (planete, expediteur, destinataire, objet, quantite, poids_kg, prix_tx, cree_le, \
         limite, gare_depart, gare_arrivee, arrivee) values \
         ('teide', $1, $2, 'plaque', 10, 10, 50, $3 - 100, $3 - 50, 'superviseur:0', 'superviseur:0', $3 - 10), \
         ('teide', $1, $2, 'plaque', 20, 20, 50, $3, $3 + 7200, 'superviseur:0', 'superviseur:0', null), \
         ('teide', $2, $1, 'plaque', 30, 30, 70, $3, $3 + 7200, 'superviseur:0', 'superviseur:0', null)",
    )
    .await;
    // Une course de Varek pillée par Helia, dont Varek a rattrapé la flotte : les registres figés.
    executer(
        "with c as (insert into colis (planete, proprietaire, contenu, poids_kg, prix_tx, etat, lieu, cree_le, maj_le, \
           evenement, acteur, detail) \
           values ('teide', $2, '{\"plaque\": 1}', 1, 1, 'pille', 'route', $3, $3, 'pille', $1, \
             'colon Avant-poste de Helia') returning id), \
         k as (insert into courses (colis, planete, expediteur, urgence, prix_tx, gare_depart, gare_arrivee, retrait, \
           etat, depose_le, pille_par) \
           select id, 'teide', $2, 'normale', 1, 'superviseur:0', 'superviseur:0', 'moi', 'pillee', $3, $1 from c \
           returning id) \
         insert into pillages (course, attaquant, flotte, logistic, depart, rencontre, pille) \
         select id, $1, 0, $2, $3, $3, true from k",
    )
    .await;
    executer(
        "insert into pillages_interceptions (pillage, intercepteur, flotte, rencontre, pilleur_detruit) \
         select id, $1, 0, $3, false from pillages where $2 <> $1",
    )
    .await;
    // Un convoi d'Helia en route vers un bastion, un drapeau de Varek dans ses mains.
    sqlx::query(
        "insert into bastion_livraisons (planete, bastion, compte_id, instant, arrivee, munitions_kg, carburant_kg, \
         plaques, voie, prime_tx, civisme) values ('teide', 0, $1, $2, $2 + 7200, 100, 0, 0, 'moi', 0, 1)",
    )
    .bind(compte_h)
    .bind(t)
    .execute(&base)
    .await
    .unwrap();
    executer(
        "insert into drapeaux (semaine, colon, origine, detenteur, flotte) \
         select 1, $2, 'teide', $1, 0 where $3 > 0",
    )
    .await;
    // Une horde de trois unités marche vers sa base, depuis une couvée vivante.
    let stock_avant: Option<f64> = sqlx::query_scalar(
        "select (stock->>'unites')::float8 from couvees where planete = 'teide' and ruche = 0",
    )
    .fetch_optional(&base)
    .await
    .unwrap()
    .flatten();
    sqlx::query(
        "insert into hordes (planete, ruche, cible, aerienne, unites, chemin, depart, arrivee, appliquee) \
         values ('teide', 0, 'base:' || $1::text, false, '[[\"gru\", 3]]', '[]', $2 - 60, $2 + 7200, false)",
    )
    .bind(compte_h)
    .bind(t)
    .execute(&base)
    .await
    .unwrap();

    let fait = supprimer(&banc, &helia, MDP).await;
    assert_eq!(fait.statut, StatusCode::OK, "{:?}", fait.corps);

    // L'envoi arrivé l'attend toujours ; celui qu'il destinait à Helia lui revient ; l'autre a disparu.
    let fret = banc
        .appel(Method::GET, "/api/fret", None, Some(&varek))
        .await;
    let envois = fret.corps["envois"].as_array().unwrap();
    let mut vus: Vec<(f64, bool, bool, String)> = envois
        .iter()
        .map(|e| {
            (
                e["quantite"].as_f64().unwrap(),
                e["de_moi"].as_bool().unwrap(),
                e["pour_moi"].as_bool().unwrap(),
                e["expediteur"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    vus.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert_eq!(
        vus,
        [
            (10.0, false, true, String::new()),
            (30.0, true, true, "Avant-poste de Varek".to_string()),
        ]
    );

    // Il reprend son envoi : ses 30 plaques et son prix (70 TX), et les 200 TX qu'Helia avait remboursés. L'assurance du
    // reste attend sept jours, comme pour une colonie abandonnée.
    let prets = banc
        .appel(Method::GET, "/api/prets", None, Some(&varek))
        .await;
    assert_eq!(prets.corps["accordes"][0]["emprunteur"], "");
    let mien = envois
        .iter()
        .find(|e| e["de_moi"] == true)
        .and_then(|e| e["id"].as_str())
        .unwrap();
    let repris = banc
        .appel(
            Method::POST,
            "/api/fret/annuler",
            Some(json!({ "envoi": mien })),
            Some(&varek),
        )
        .await;
    assert_eq!(repris.statut, StatusCode::OK, "{:?}", repris.corps);
    assert_eq!(repris.corps["etat"]["tx"], 1_270);
    executer(
        "update prets_traders set parti_le = now() - interval '8 days' where $1 <> $2 and $3 > 0",
    )
    .await;
    executer(
        "insert into offres_pret (id, preteur, planete, montant_tx, taux_pct, jours) \
         select 9, $2, 'teide', 5, 5, 3 where $1 <> $2 and $3 > 0",
    )
    .await;
    let assure = banc
        .appel(
            Method::POST,
            "/api/prets/retirer",
            Some(json!({ "offre": 9 })),
            Some(&varek),
        )
        .await;
    assert_eq!(assure.statut, StatusCode::OK, "{:?}", assure.corps);
    assert_eq!(
        // L'offre retirée rend ses 5 TX et son assurance (1 TX).
        assure.corps["etat"]["tx"],
        2_076,
        "le reste du capital (800 TX), payé par le Trésor"
    );

    // Les registres gardent leurs lignes, sans Helia ; ils restent figés pour tout le reste.
    let restes: (i64, i64, i64, i64, i64) = sqlx::query_as(
        "select (select count(*) from pillages where attaquant is null and logistic is not null), \
         (select count(*) from pillages_interceptions where intercepteur is null), \
         (select count(*) from colis_historique where detail like '%Helia%' or acteur = $1), \
         (select count(*) from bastion_livraisons where compte_id is null), \
         (select count(*) from drapeaux where detenteur = colon and flotte is null)",
    )
    .bind(h)
    .fetch_one(&base)
    .await
    .unwrap();
    assert_eq!(restes, (1, 1, 0, 1, 1));
    for requete in [
        "update pillages set pille = false",
        "delete from pillages",
        "delete from colis_historique",
    ] {
        assert!(
            sqlx::query(requete).execute(&base).await.is_err(),
            "{requete}"
        );
    }

    // Le rapport du Gouvernement compte toujours son convoi.
    let requete = Request::builder()
        .uri("/api/rapports/teide?camp=gouvernement")
        .header("x-cle-rapports", "une-cle-de-rapports-assez-longue")
        .body(Body::empty())
        .unwrap();
    let rapport = banc.app.clone().oneshot(requete).await.unwrap();
    assert_eq!(rapport.status(), StatusCode::OK);

    // La horde est rentrée : ses trois unités sont dans le stock de sa couvée.
    let hordes: i64 =
        sqlx::query_scalar("select count(*) from hordes where cible like 'base:' || $1")
            .bind(compte_h.to_string())
            .fetch_one(&base)
            .await
            .unwrap();
    assert_eq!(hordes, 0);
    let retour: f64 = sqlx::query_scalar(
        "select coalesce(sum(quantite), 0)::float8 from etat_registre where cause = 'retour_horde'",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    assert_eq!(retour, if stock_avant.is_some() { 3.0 } else { 0.0 });
    // Plus aucune trace de son nom ni de son numéro dans ce que tout le monde partage.
    let traces: i64 = sqlx::query_scalar(
        "select (select count(*) from comptes where pseudo = 'Helia') \
         + (select count(*) from colis where acteur = $1 or detail like '%Helia%') \
         + (select count(*) from nouvelles where pillard like '%Helia%')",
    )
    .bind(h)
    .fetch_one(&base)
    .await
    .unwrap();
    assert_eq!(traces, 0);
}

/// D1714 : une flotte partie raider une colonie supprimée retrouve son escale ; une flotte qui poursuivait un pillard
/// parti pour de bon, ou qui couvrait sa base, est libre.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_compte_supprime_rend_les_flottes(base: PgPool) {
    use moteur::couvertures::Couverture;
    use moteur::etat::EtatBase;
    use moteur::flottes::{Flotte, Saut, Vaisseau};
    use moteur::interceptions::Poursuite;
    use moteur::raids::RaidEnRoute;

    let banc = banc(base.clone());
    let mut cookies = Vec::new();
    for (email, pseudo) in [
        ("tom@exemple.fr", "Tom"),
        ("ilsa@exemple.fr", "Ilsa"),
        ("varek@exemple.fr", "Varek"),
    ] {
        let cookie = banc.joueur_confirme(email, pseudo, MDP).await;
        banc.appel(Method::GET, "/api/base", None, Some(&cookie))
            .await;
        cookies.push(cookie);
    }
    let (_, tom) = numeros(&base, "Tom").await;
    let (_, ilsa) = numeros(&base, "Ilsa").await;
    let (_, varek) = numeros(&base, "Varek").await;
    let t = heure_reelle();
    let raider = |cible: uuid::Uuid, nom: &str| {
        let mut f = Flotte::vide([0.0, 0.0]);
        f.vaisseaux
            .push(Vaisseau::d_usine(moteur::donnees::donnees(), "buggy"));
        f.saut = Some(Saut {
            ville: "port_selene".into(),
            depart: 0,
            arrivee: 1,
            retour: false,
            alerte: false,
            risque_pct: 0.0,
            resolu: true,
            zone: None,
            raid: Some(RaidEnRoute {
                base: cible.to_string(),
                nom: nom.into(),
                point: [100.0, 100.0],
                depart: t - 60,
                arrivee: t + 7_200,
                demi_tour: None,
                charge: false,
                pille: Default::default(),
                detour: Vec::new(),
                eclaireur: false,
            }),
            pillage: None,
            iris: false,
        });
        f
    };
    let etat_de = |id: uuid::Uuid| {
        let base = base.clone();
        async move {
            let texte: String = sqlx::query_scalar("select etat::text from bases where id = $1")
                .bind(id)
                .fetch_one(&base)
                .await
                .unwrap();
            serde_json::from_str::<EtatBase>(&texte).unwrap()
        }
    };
    let partir = |attaquant: uuid::Uuid, cible: uuid::Uuid| {
        let base = base.clone();
        async move {
            sqlx::query_scalar::<_, i64>(
                "insert into raids (attaquant, flotte, cible, depart, arrivee) values ($1, 0, $2, $3, $4) returning id",
            )
            .bind(attaquant)
            .bind(cible)
            .bind(t - 60)
            .bind(t + 7_200)
            .fetch_one(&base)
            .await
            .unwrap()
        }
    };

    // Ilsa raide Tom ; Varek la poursuit, et couvre aussi Tom avec une autre flotte.
    regler_base(&base, ilsa, |e| {
        e.flottes = vec![raider(tom, "Avant-poste de Tom")];
    })
    .await;
    let raid = partir(ilsa, tom).await;
    regler_base(&base, varek, |e| {
        let chez_lui = e.position(moteur::donnees::donnees());
        let mut chasse = Flotte::vide(chez_lui);
        chasse
            .vaisseaux
            .push(Vaisseau::d_usine(moteur::donnees::donnees(), "buggy"));
        let mut garde = chasse.clone();
        chasse.poursuite = Some(Poursuite {
            raid,
            pillard: "Avant-poste d’Ilsa".into(),
            planete: "teide".into(),
            cible: "Avant-poste de Tom".into(),
            point: [50.0, 50.0],
            rencontre: t + 3_600,
        });
        garde.couverture = Some(Couverture {
            base: tom.to_string(),
            nom: "Avant-poste de Tom".into(),
            point: chez_lui,
            combattu: false,
            structure: false,
        });
        e.flottes = vec![chasse, garde];
    })
    .await;
    sqlx::query(
        "insert into interceptions (raid, intercepteur, flotte, rencontre) values ($1, $2, 0, $3)",
    )
    .bind(raid)
    .bind(varek)
    .bind(t + 3_600)
    .execute(&base)
    .await
    .unwrap();
    sqlx::query("insert into couvertures (couvreur, flotte, cible) values ($1, 1, $2)")
        .bind(varek)
        .bind(tom)
        .execute(&base)
        .await
        .unwrap();

    let fait = supprimer(&banc, &cookies[0], MDP).await;
    assert_eq!(fait.statut, StatusCode::OK, "{:?}", fait.corps);
    let e = etat_de(ilsa).await;
    assert_eq!(e.flottes[0].escale(t + 60), Some("port_selene"));
    let journal = serde_json::to_string(&e.journal).unwrap();
    assert!(journal.contains("raid_annule"), "{journal}");
    let e = etat_de(varek).await;
    assert!(e.flottes[0].poursuite.is_none());
    assert!(e.flottes[1].couverture.is_none());

    // Ilsa raide maintenant Varek, qui la poursuit ; c'est elle, la pillarde, qui s'en va.
    regler_base(&base, ilsa, |e| {
        e.flottes = vec![raider(varek, "Avant-poste de Varek")];
    })
    .await;
    let raid = partir(ilsa, varek).await;
    regler_base(&base, varek, |e| {
        e.flottes[0].poursuite = Some(Poursuite {
            raid,
            pillard: "Avant-poste d’Ilsa".into(),
            planete: "teide".into(),
            cible: "Avant-poste de Varek".into(),
            point: [50.0, 50.0],
            rencontre: t + 3_600,
        });
    })
    .await;
    sqlx::query(
        "insert into interceptions (raid, intercepteur, flotte, rencontre) values ($1, $2, 0, $3)",
    )
    .bind(raid)
    .bind(varek)
    .bind(t + 3_600)
    .execute(&base)
    .await
    .unwrap();
    let fait = supprimer(&banc, &cookies[1], MDP).await;
    assert_eq!(fait.statut, StatusCode::OK, "{:?}", fait.corps);
    let e = etat_de(varek).await;
    assert!(e.flottes[0].poursuite.is_none());
    let journal = serde_json::to_string(&e.journal).unwrap();
    assert!(journal.contains("pillard_echappe"), "{journal}");
    let (raids, interceptions): (i64, i64) =
        sqlx::query_as("select (select count(*) from raids), (select count(*) from interceptions)")
            .fetch_one(&base)
            .await
            .unwrap();
    assert_eq!((raids, interceptions), (0, 0));
}

#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn code_d_invitation(base: PgPool) {
    let mut config = Config::pour_tests();
    config.code_invitation = Some("HELIA-2026".into());
    let banc = banc_avec(base, config);

    let infos = banc.appel(Method::GET, "/api/infos", None, None).await;
    assert_eq!(infos.corps["invitation_requise"], true);

    let sans = banc.inscrire("graham@exemple.fr", "Graham", MDP).await;
    assert_eq!(sans.statut, StatusCode::FORBIDDEN);
    assert_eq!(sans.corps["erreur"], "code_invitation_incorrect");
    assert_eq!(banc.nombre_de_mails(), 0);

    let avec = banc
        .poster(
            "/api/inscription",
            json!({ "email": "graham@exemple.fr", "pseudo": "Graham", "mot_de_passe": MDP, "code_invitation": "HELIA-2026" }),
        )
        .await;
    assert_eq!(avec.statut, StatusCode::OK);
    assert_eq!(banc.nombre_de_mails(), 1);
}

#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn garde_fous(base: PgPool) {
    let banc = banc(base);

    // Santé et en-têtes de sécurité.
    let requete = Request::builder()
        .uri("/api/sante")
        .body(Body::empty())
        .unwrap();
    let reponse = banc.app.clone().oneshot(requete).await.unwrap();
    assert_eq!(reponse.status(), StatusCode::OK);
    let en_tetes = reponse.headers();
    assert_eq!(en_tetes["cache-control"], "no-store");
    assert_eq!(en_tetes["x-content-type-options"], "nosniff");
    assert_eq!(en_tetes["referrer-policy"], "no-referrer");
    assert!(en_tetes["content-security-policy"]
        .to_str()
        .unwrap()
        .contains("default-src 'self'"));

    // Adresse d'API inconnue : 404 en JSON (et non la page de l'interface).
    let inconnue = banc
        .appel(Method::GET, "/api/nexiste-pas", None, None)
        .await;
    assert_eq!(inconnue.statut, StatusCode::NOT_FOUND);
    assert_eq!(inconnue.corps["erreur"], "introuvable");

    // Une demande d'écriture venue d'un autre site est refusée.
    let requete = Request::builder()
        .method(Method::POST)
        .uri("/api/deconnexion")
        .header(header::ORIGIN, "https://site-pirate.exemple")
        .body(Body::empty())
        .unwrap();
    let reponse = banc.app.clone().oneshot(requete).await.unwrap();
    assert_eq!(reponse.status(), StatusCode::FORBIDDEN);

    // Trop d'essais de connexion sur le même compte : blocage temporaire.
    let mut dernier = StatusCode::OK;
    for _ in 0..9 {
        dernier = banc
            .poster(
                "/api/connexion",
                json!({ "email": "cible@exemple.fr", "mot_de_passe": "essai-numero-x" }),
            )
            .await
            .statut;
    }
    assert_eq!(dernier, StatusCode::TOO_MANY_REQUESTS);
}

#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn session_a_l_ouverture(base: PgPool) {
    let banc = banc(base);

    // Personne n'est connecté : pas d'erreur, « moi » est vide.
    let anonyme = banc.appel(Method::GET, "/api/session", None, None).await;
    assert_eq!(anonyme.statut, StatusCode::OK);
    assert!(anonyme.corps["moi"].is_null());
    assert_eq!(anonyme.corps["infos"]["environnement"], "local");
    assert_eq!(anonyme.corps["infos"]["invitation_requise"], false);

    let cookie = banc
        .joueur_confirme("korvin@exemple.fr", "Korvin", MDP)
        .await;
    let connecte = banc
        .appel(Method::GET, "/api/session", None, Some(&cookie))
        .await;
    assert_eq!(connecte.corps["moi"]["pseudo"], "Korvin");

    // Un cookie inventé ne connecte personne.
    let faux = format!("fondation={}", "0".repeat(64));
    let inconnu = banc
        .appel(Method::GET, "/api/session", None, Some(&faux))
        .await;
    assert_eq!(inconnu.statut, StatusCode::OK);
    assert!(inconnu.corps["moi"].is_null());
}

/// D556 : la vitesse du temps, pour les comptes d'essai seulement ; l'heure du jeu ne recule jamais.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn la_vitesse_du_temps(base: PgPool) {
    let mut config = Config::pour_tests();
    config.comptes_temps = vec!["helia@exemple.fr".into()];
    let banc = banc_avec(base.clone(), config);
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let varek = banc.joueur_confirme("varek@exemple.fr", "Varek", MDP).await;
    let lire = |cookie: String| {
        let banc = &banc;
        async move {
            banc.appel(Method::GET, "/api/base", None, Some(&cookie))
                .await
        }
    };
    let regler = |cookie: String, vitesse: u8| {
        let banc = &banc;
        async move {
            banc.appel(
                Method::POST,
                "/api/base/vitesse",
                Some(json!({ "vitesse": vitesse })),
                Some(&cookie),
            )
            .await
        }
    };

    let depart = lire(helia.clone()).await;
    assert_eq!(depart.corps["vitesse"], 1);
    assert_eq!(depart.corps["temps_reglable"], true);
    assert_eq!(lire(varek.clone()).await.corps["temps_reglable"], false);
    assert_eq!(
        regler(varek.clone(), 10).await.statut,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        regler(helia.clone(), 7).await.statut,
        StatusCode::BAD_REQUEST
    );

    let vite = regler(helia.clone(), 10).await;
    assert_eq!(vite.statut, StatusCode::OK);
    assert_eq!(vite.corps["vitesse"], 10);
    // Comme si la vitesse 10 durait depuis 100 s : l'heure du jeu a pris 900 s d'avance.
    sqlx::query("update bases set vitesse_depuis = vitesse_depuis - 100")
        .execute(&base)
        .await
        .unwrap();
    let avant = vite.corps["maintenant"].as_i64().unwrap();
    let apres = lire(helia.clone()).await.corps["maintenant"]
        .as_i64()
        .unwrap();
    assert!((900..1000).contains(&(apres - avant)), "{}", apres - avant);
    // Les actions se jouent à l'heure du jeu.
    let geste = banc
        .appel(
            Method::POST,
            "/api/base/action",
            Some(json!({ "type": "transferer_ia" })),
            Some(&helia),
        )
        .await;
    assert!(geste.corps["maintenant"].as_i64().unwrap() >= apres);
    // Retour à la vitesse 1 : l'avance reste.
    let normal = regler(helia.clone(), 1).await;
    assert_eq!(normal.corps["vitesse"], 1);
    assert!(normal.corps["maintenant"].as_i64().unwrap() >= apres);
    let relue = lire(helia.clone()).await.corps["maintenant"]
        .as_i64()
        .unwrap();
    assert!(relue - avant >= 900);
    // L'autre joueur garde l'heure réelle.
    let autre = lire(varek.clone()).await.corps["maintenant"]
        .as_i64()
        .unwrap();
    assert!((autre - avant).abs() < 60);

    // D830 : le panneau admin, pour les comptes d'essai seulement.
    let ferme = banc
        .appel(Method::GET, "/api/admin", None, Some(&varek))
        .await;
    assert_eq!(ferme.statut, StatusCode::NOT_FOUND);
    let panneau = banc
        .appel(Method::GET, "/api/admin", None, Some(&helia))
        .await;
    assert_eq!(panneau.statut, StatusCode::OK, "{:?}", panneau.corps);
    let prochains = panneau.corps["prochains"].as_array().unwrap();
    assert!(prochains.iter().any(|p| p["sorte"] == "saison"));
    let saison = prochains.iter().find(|p| p["sorte"] == "saison").unwrap()["debut"]
        .as_i64()
        .unwrap();
    let commande = |corps: serde_json::Value| {
        let banc = &banc;
        let helia = helia.clone();
        async move {
            banc.appel(Method::POST, "/api/admin", Some(corps), Some(&helia))
                .await
        }
    };
    // Sauter à la saison suivante : l'horloge de la base y est.
    let saute = commande(json!({ "type": "sauter", "jusqu_a": saison + 60 })).await;
    assert_eq!(saute.statut, StatusCode::OK, "{:?}", saute.corps);
    assert!(saute.corps["maintenant"].as_i64().unwrap() >= saison + 60);
    let arriere = commande(json!({ "type": "sauter", "jusqu_a": saison })).await;
    assert_eq!(arriere.statut, StatusCode::BAD_REQUEST);
    // La Capitale hors service, puis tout réparé.
    let n = panneau.corps["structures"].as_array().unwrap().len();
    let sabote = commande(json!({ "type": "saboter", "rang": n - 1, "degats": 100.0 })).await;
    assert_eq!(sabote.statut, StatusCode::OK, "{:?}", sabote.corps);
    let relu = banc
        .appel(Method::GET, "/api/admin", None, Some(&helia))
        .await;
    assert_eq!(relu.corps["etats"][n - 1]["pct"], 0.0);
    commande(json!({ "type": "reparer" })).await;
    let repare = banc
        .appel(Method::GET, "/api/admin", None, Some(&helia))
        .await;
    assert_eq!(repare.corps["etats"][n - 1]["pct"], 100.0);
    // Le projet contre les vers, un ver surgi, une nouvelle de PNN, des TX.
    commande(json!({ "type": "projet_vers", "actif": true })).await;
    let actif = banc
        .appel(Method::GET, "/api/admin", None, Some(&helia))
        .await;
    assert!(actif.corps["projet_vers"].as_i64().is_some());
    for corps in [
        json!({ "type": "ver" }),
        json!({ "type": "pnn", "genre": "raid" }),
    ] {
        let r = commande(corps).await;
        assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    }
    let avant_tx = lire(helia.clone()).await.corps["etat"]["tx"]
        .as_i64()
        .unwrap();
    let donne =
        commande(json!({ "type": "donner", "tx": 5000, "objet": "plaque", "quantite": 12.0 }))
            .await;
    assert_eq!(donne.corps["etat"]["tx"].as_i64().unwrap(), avant_tx + 5000);
    let mauvais =
        commande(json!({ "type": "donner", "tx": 0, "objet": "licorne", "quantite": 1.0 })).await;
    assert_eq!(mauvais.statut, StatusCode::BAD_REQUEST);
}

/// Jalon J2 : la base du joueur — créée à la première visite, modifiée seulement par des
/// actions que le moteur accepte, et propre à chaque joueur.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn la_base_du_joueur(base: PgPool) {
    let banc = banc(base);

    // Sans connexion : rien.
    let anonyme = banc.appel(Method::GET, "/api/base", None, None).await;
    assert_eq!(anonyme.statut, StatusCode::UNAUTHORIZED);

    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let lire = |cookie: String| {
        let banc = &banc;
        async move {
            banc.appel(Method::GET, "/api/base", None, Some(&cookie))
                .await
        }
    };
    let agir = |cookie: String, action: Value| {
        let banc = &banc;
        async move {
            banc.appel(
                Method::POST,
                "/api/base/action",
                Some(action),
                Some(&cookie),
            )
            .await
        }
    };

    // Première visite : l'arrivée scénarisée (D529), rien en poche, l'Hexatag en main.
    let premiere = lire(helia.clone()).await;
    assert_eq!(premiere.statut, StatusCode::OK);
    assert_eq!(premiere.corps["nom"], "Avant-poste de Helia");
    assert_eq!(premiere.corps["planete"], "teide");
    assert_eq!(premiere.corps["etat"]["tx"], 0);
    assert_eq!(premiere.corps["etat"]["tutoriel"], 0);
    assert_eq!(premiere.corps["etat"]["batiments"]["centrale"]["niveau"], 0);
    assert_eq!(premiere.corps["etat"]["entrepot"]["hexatag"], 1.0);
    assert_eq!(premiere.corps["etat"]["entrepot"]["minerai_brut"], 300.0);
    // D292 : le premier colon prend le premier emplacement du lancement (Varek, plus bas, le deuxième).
    let ordre = |n: u32| {
        moteur::donnees::donnees()
            .carte
            .emplacements
            .iter()
            .find(|e| e.ordre == n)
            .map(|e| e.lieu)
            .unwrap()
    };
    assert_eq!(premiere.corps["etat"]["emplacement"], ordre(1));

    // Une seconde lecture ne recrée ni ne réécrit rien.
    let seconde = lire(helia.clone()).await;
    assert_eq!(
        seconde.corps["etat"]["calcule_le"],
        premiere.corps["etat"]["calcule_le"]
    );

    // La prise en main, geste après geste, jusqu'à la vente à Sellr.
    let vendre_minerai = json!({ "type": "vendre", "objet": "minerai_brut", "compagnie": "cashcaillou", "quantite": 300 });
    let trop_tot = agir(helia.clone(), vendre_minerai.clone()).await;
    assert_eq!(trop_tot.statut, StatusCode::UNPROCESSABLE_ENTITY);
    let gestes = [
        (json!({ "type": "transferer_ia" }), 1),
        (json!({ "type": "visiter", "lieu": "centrale" }), 2),
        // D1360 : le courant relance toute la base d'un coup.
        (json!({ "type": "allumer_centrale" }), 6),
        (json!({ "type": "visiter", "lieu": "metropole" }), 7),
        (vendre_minerai, 8),
        (json!({ "type": "visiter", "lieu": "radio" }), 9),
    ];
    for (geste, etape) in gestes {
        let apres = agir(helia.clone(), geste).await;
        assert_eq!(apres.statut, StatusCode::OK);
        assert_eq!(apres.corps["etat"]["tutoriel"], etape);
    }
    // Le cargo de Sellr est en route : 150 TX annoncés, 22 rabotés, 25 de taxe, 20 de course ; rien n'est encore payé.
    let relue = lire(helia.clone()).await;
    assert_eq!(relue.corps["etat"]["tx"], 0);
    assert_eq!(relue.corps["etat"]["commandes"][0]["net_tx"], 83);
    assert!(relue.corps["etat"]["entrepot"]["minerai_brut"].is_null());

    // Un bâtiment pas encore reconnecté ne se retape pas.
    let fonderie = json!({ "type": "ameliorer", "batiment": "fonderie" });
    let refus = agir(helia.clone(), fonderie).await;
    assert_eq!(refus.statut, StatusCode::UNPROCESSABLE_ENTITY);

    // Le serveur refuse ce que les règles refusent, et ce qui n'est pas une action.
    let tricher = json!({ "type": "donner_des_tx", "tx": 999999 });
    assert!(agir(helia.clone(), tricher).await.statut.is_client_error());
    assert_eq!(lire(helia.clone()).await.corps["etat"]["tx"], 0);

    // Outil de développement (D528) : recommencer remet la base à l'arrivée.
    let neuf = banc
        .appel(Method::POST, "/api/base/recommencer", None, Some(&helia))
        .await;
    assert_eq!(neuf.statut, StatusCode::OK);
    assert_eq!(neuf.corps["etat"]["tutoriel"], 0);
    assert_eq!(neuf.corps["etat"]["entrepot"]["minerai_brut"], 300.0);
    // La base reste à sa place.
    assert_eq!(neuf.corps["etat"]["emplacement"], ordre(1));

    // Ou reprendre à la moitié de la prise en main (D541).
    let milieu = banc
        .appel(
            Method::POST,
            "/api/base/recommencer?mi_parcours=true",
            None,
            Some(&helia),
        )
        .await;
    assert_eq!(milieu.corps["etat"]["tutoriel"], 20);
    assert_eq!(milieu.corps["etat"]["tx"], 1);
    banc.appel(Method::POST, "/api/base/recommencer", None, Some(&helia))
        .await;

    // Passer la prise en main : l'IA s'installe d'office, tout est connecté, on peut vendre.
    let passe = agir(helia.clone(), json!({ "type": "passer_tutoriel" })).await;
    assert_eq!(passe.corps["etat"]["tutoriel"], 100);
    assert_eq!(passe.corps["etat"]["commandement"]["ia"], true);
    let vendre = json!({ "type": "vendre", "objet": "lingot_fer", "compagnie": "sellr", "quantite": 1000000 });
    let refus = agir(helia.clone(), vendre).await;
    assert_eq!(refus.statut, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(refus.corps["erreur"], "objet_absent");

    // Un autre joueur a sa propre base, intacte.
    let varek = banc.joueur_confirme("varek@exemple.fr", "Varek", MDP).await;
    let autre = lire(varek.clone()).await;
    assert_eq!(autre.corps["etat"]["tutoriel"], 0);
    assert_eq!(autre.corps["nom"], "Avant-poste de Varek");
    assert_eq!(autre.corps["etat"]["emplacement"], ordre(2));
    // Chacun voit l'autre sur la carte, à sa place (D583).
    let voisins = banc
        .appel(Method::GET, "/api/voisins", None, Some(&varek))
        .await;
    assert_eq!(voisins.statut, StatusCode::OK);
    assert_eq!(voisins.corps["voisins"][0]["nom"], "Avant-poste de Helia");
    assert_eq!(voisins.corps["voisins"].as_array().unwrap().len(), 1);

    // Classement : personne n'a encore rien investi, les deux joueurs y figurent.
    let classement = banc
        .appel(Method::GET, "/api/classement", None, Some(&varek))
        .await;
    assert_eq!(classement.statut, StatusCode::OK);
    let lignes = classement.corps["lignes"].as_array().unwrap();
    assert_eq!(lignes.len(), 2);
    assert_eq!(classement.corps["total"], 2);
    assert_eq!(classement.corps["matricule"], 2);
    assert!(classement.corps["arrivee"].as_i64().unwrap() > 0);
    let varek_ligne = lignes.iter().find(|l| l["pseudo"] == "Varek").unwrap();
    assert_eq!(varek_ligne["moi"], true);
    assert_eq!(varek_ligne["points"], 0);
}

/// D631 : un point d'intérêt repéré par un colon devient public au bout de 5 minutes ; un autre
/// colon le voit sur sa carte et le récupère avec sa flotte. Le premier arrivé l'emporte.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_point_d_interet_public_se_recupere(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_LIBRE};
    use moteur::flottes::{Flotte, Vaisseau};
    use moteur::interet::PointInteret;

    let banc = banc(base.clone());
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let varek = banc.joueur_confirme("varek@exemple.fr", "Varek", MDP).await;
    for cookie in [&helia, &varek] {
        let lue = banc
            .appel(Method::GET, "/api/base", None, Some(cookie))
            .await;
        assert_eq!(lue.statut, StatusCode::OK);
    }
    let d = moteur::donnees::donnees();
    let maintenant = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let lire = |nom: &'static str| {
        let base = base.clone();
        async move {
            let (id, texte): (uuid::Uuid, String) =
                sqlx::query_as("select id, etat::text from bases where nom = $1")
                    .bind(nom)
                    .fetch_one(&base)
                    .await
                    .unwrap();
            (id, serde_json::from_str::<EtatBase>(&texte).unwrap())
        }
    };
    let ecrire = |id: uuid::Uuid, etat: EtatBase| {
        let base = base.clone();
        async move {
            sqlx::query("update bases set etat = $2::jsonb where id = $1")
                .bind(id)
                .bind(serde_json::to_string(&etat).unwrap())
                .execute(&base)
                .await
                .unwrap();
        }
    };
    // Varek a repéré une épave il y a 10 minutes (publique), et une autre à l'instant (privée).
    let ici = [2000.0, 1500.0];
    let (id_varek, mut etat_varek) = lire("Avant-poste de Varek").await;
    etat_varek.tutoriel = TUTO_LIBRE;
    for (numero, repere) in [(1, maintenant - 600), (2, maintenant)] {
        etat_varek.points_interet.push(PointInteret {
            prive: false,
            quete: None,
            course: None,
            entame: None,
            numero,
            sorte: "epave".into(),
            point: ici,
            equipier: "charly".into(),
            expire: repere + d.flottes.interet.duree_s,
            repere,
            contenu: [("ferraille".to_string(), 90.0)].into(),
            tempete: None,
        });
    }
    // D1870 : un appel de détresse est à lui pendant 30 minutes, puis à tous ; le point d'une quête (D1871), jamais.
    for (numero, il_y_a, quete) in [
        (3, 600, None),
        (4, 2_400, None),
        (5, 2_400, Some("chasseur:pilotage".to_string())),
    ] {
        etat_varek.points_interet.push(PointInteret {
            prive: false,
            quete,
            course: None,
            entame: None,
            numero,
            sorte: "detresse".into(),
            point: ici,
            equipier: String::new(),
            expire: maintenant + 3_600,
            repere: maintenant - il_y_a,
            contenu: [("survivant".to_string(), 1.0)].into(),
            tempete: None,
        });
    }
    ecrire(id_varek, etat_varek).await;
    // Helia a un Buggy arrêté dessus.
    let (id_helia, mut etat_helia) = lire("Avant-poste de Helia").await;
    etat_helia.tutoriel = TUTO_LIBRE;
    let mut flotte = Flotte::vide(ici);
    // D1129 : à sec, une flotte ne part pas.
    flotte.soute.insert("carburant".into(), 200.0);
    flotte.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
    etat_helia.flottes = vec![flotte];
    ecrire(id_helia, etat_helia).await;

    // Helia ne voit que l'épave publique.
    let voisins = banc
        .appel(Method::GET, "/api/voisins", None, Some(&helia))
        .await;
    assert_eq!(voisins.statut, StatusCode::OK);
    let publics = voisins.corps["interets"].as_array().unwrap().clone();
    let numeros: Vec<_> = publics.iter().map(|p| &p["point"]["numero"]).collect();
    assert_eq!(numeros, [1, 4], "{publics:?}");
    assert_eq!(publics[0]["repere_par"], "Avant-poste de Varek");
    let demande =
        |numero: u32| json!({ "base": id_varek.to_string(), "numero": numero, "flotte": 0 });
    // La privée ne se prend pas.
    let privee = banc
        .appel(
            Method::POST,
            "/api/interet/recuperer",
            Some(demande(2)),
            Some(&helia),
        )
        .await;
    assert_eq!(privee.statut, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(privee.corps["erreur"], "interet_perdu");
    for numero in [3, 5] {
        let refus = banc
            .appel(
                Method::POST,
                "/api/interet/recuperer",
                Some(demande(numero)),
                Some(&helia),
            )
            .await;
        assert_eq!(refus.corps["erreur"], "interet_perdu", "{numero}");
    }
    let sauvetage = banc
        .appel(
            Method::POST,
            "/api/interet/recuperer",
            Some(demande(4)),
            Some(&helia),
        )
        .await;
    assert_eq!(
        sauvetage.corps["etat"]["flottes"][0]["soute"]["survivant"], 1.0,
        "{:?}",
        sauvetage.corps
    );
    // La publique, si : son contenu passe dans la soute de Helia, le point quitte la base de Varek.
    let prise = banc
        .appel(
            Method::POST,
            "/api/interet/recuperer",
            Some(demande(1)),
            Some(&helia),
        )
        .await;
    assert_eq!(prise.statut, StatusCode::OK, "{:?}", prise.corps);
    assert_eq!(
        prise.corps["etat"]["flottes"][0]["soute"]["ferraille"],
        90.0
    );
    let (_, apres) = lire("Avant-poste de Varek").await;
    assert!(apres.points_interet.iter().all(|p| p.numero != 1));
    // Une seconde fois : trop tard.
    let encore = banc
        .appel(
            Method::POST,
            "/api/interet/recuperer",
            Some(demande(1)),
            Some(&helia),
        )
        .await;
    assert_eq!(encore.corps["erreur"], "interet_perdu");

    // D1878 : un camp public qui tient contre Helia garde ses pertes chez Varek et n'y reste qu'une minute.
    let (_, mut etat_varek) = lire("Avant-poste de Varek").await;
    etat_varek.points_interet = vec![PointInteret {
        prive: false,
        quete: None,
        course: None,
        entame: None,
        numero: 8,
        sorte: "bandits".into(),
        point: ici,
        equipier: String::new(),
        expire: maintenant + 3_600,
        repere: maintenant - 2_400,
        contenu: [("ferraille".to_string(), 10.0)].into(),
        tempete: None,
    }];
    ecrire(id_varek, etat_varek).await;
    let (_, avant_camp) = lire("Avant-poste de Helia").await;
    let mut armee = avant_camp.clone();
    armee
        .batiments
        .get_mut(&moteur::types::IdBatiment::Commandement)
        .unwrap()
        .niveau = 25;
    armee.flottes[0].soute = [
        ("carburant".to_string(), 100.0),
        ("munitions_percante".to_string(), 40.0),
    ]
    .into();
    let v = &mut armee.flottes[0].vaisseaux[0];
    v.equipements.push("veh_combat".into());
    v.contenus.insert(
        "veh_combat".into(),
        [("tourelle_percante_1".to_string(), 1.0)].into(),
    );
    ecrire(id_helia, armee).await;
    let perdu = banc
        .appel(
            Method::POST,
            "/api/interet/recuperer",
            Some(demande(8)),
            Some(&helia),
        )
        .await;
    assert_eq!(perdu.statut, StatusCode::OK, "{:?}", perdu.corps);
    let (_, apres) = lire("Avant-poste de Varek").await;
    let camp = apres.points_interet.iter().find(|p| p.numero == 8).unwrap();
    assert!(camp.entame.is_some_and(|e| e > 0.0));
    assert!(
        (50..=120).contains(&(camp.expire - maintenant)),
        "{}",
        camp.expire - maintenant
    );
    ecrire(id_helia, avant_camp).await;

    // D1873 : un filon public se partage : ce que Helia va extraire quitte la base de Varek, le reste y demeure.
    let (_, mut etat_varek) = lire("Avant-poste de Varek").await;
    etat_varek.points_interet = vec![PointInteret {
        prive: false,
        quete: None,
        course: None,
        entame: None,
        numero: 6,
        sorte: "filon".into(),
        point: ici,
        equipier: String::new(),
        expire: maintenant + 3_600,
        repere: maintenant - 2_400,
        contenu: [("titane".to_string(), 800.0)].into(),
        tempete: None,
    }];
    ecrire(id_varek, etat_varek).await;
    let (_, mut etat_helia) = lire("Avant-poste de Helia").await;
    let v = &mut etat_helia.flottes[0].vaisseaux[0];
    v.equipements.push("veh_atelier".into());
    v.contenus.insert(
        "veh_atelier".into(),
        [(d.flottes.extraction.module.clone(), 1.0)].into(),
    );
    etat_helia.flottes[0].soute = [("carburant".to_string(), 100.0)].into();
    ecrire(id_helia, etat_helia).await;
    for refus in [None, Some("flotte_occupee")] {
        let essai = banc
            .appel(
                Method::POST,
                "/api/interet/recuperer",
                Some(demande(6)),
                Some(&helia),
            )
            .await;
        match refus {
            Some(code) => assert_eq!(essai.corps["erreur"], code),
            None => assert_eq!(essai.statut, StatusCode::OK, "{:?}", essai.corps),
        }
    }
    let (_, helia_apres) = lire("Avant-poste de Helia").await;
    let extrait = helia_apres.flottes[0].ouvrage.as_ref().unwrap().contenu["titane"];
    let (_, varek_apres) = lire("Avant-poste de Varek").await;
    let reste = varek_apres
        .points_interet
        .iter()
        .find(|p| p.numero == 6)
        .unwrap()
        .contenu["titane"];
    assert!(extrait > 100.0 && reste > 100.0, "{extrait} {reste}");
    assert_eq!(extrait + reste, 800.0);
}

/// D636 : le butin d'un événement public se ramasse une seule fois, par le premier colon arrivé.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn le_butin_d_un_evenement_public_va_au_premier(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_LIBRE};
    use moteur::flottes::{Flotte, Vaisseau};

    let banc = banc(base.clone());
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let varek = banc.joueur_confirme("varek@exemple.fr", "Varek", MDP).await;
    for cookie in [&helia, &varek] {
        let lue = banc
            .appel(Method::GET, "/api/base", None, Some(cookie))
            .await;
        assert_eq!(lue.statut, StatusCode::OK);
    }
    let d = moteur::donnees::donnees();
    let maintenant = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    // Une planète animée (D652) : trois événements à ramasser par période dans les jours qui viennent.
    let k = moteur::evenements::periode(d, maintenant);
    let activite: moteur::evenements::Activite = (k..k + 220).map(|p| (p, 3)).collect();
    for (&p, &n) in &activite {
        sqlx::query("insert into activite_evenements (planete, periode, nombre) values ('teide', $1, $2) on conflict (planete, periode) do update set nombre = excluded.nombre")
            .bind(p)
            .bind(n as i32)
            .execute(&base)
            .await
            .unwrap();
    }
    // Un crash en cours un peu plus tard : les deux bases sont avancées jusque-là (horloge d'essai).
    let (heure, butin) = (0..400)
        .map(|h| maintenant + h * 1800)
        .find_map(|t| {
            moteur::evenements::actifs(d, &activite, t)
                .into_iter()
                .find(|b| b.sorte == "crash" && b.fin > t + 600)
                .map(|b| (t, b))
        })
        .expect("un crash dans les jours qui viennent");
    for nom in ["Avant-poste de Helia", "Avant-poste de Varek"] {
        let (id, texte): (uuid::Uuid, String) =
            sqlx::query_as("select id, etat::text from bases where nom = $1")
                .bind(nom)
                .fetch_one(&base)
                .await
                .unwrap();
        let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
        etat.tutoriel = TUTO_LIBRE;
        etat.calcule_le = heure;
        let mut flotte = Flotte::vide(butin.point);
        // D1129 : à sec, une flotte ne part pas.
        flotte.soute.insert("carburant".into(), 200.0);
        flotte.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        etat.flottes = vec![flotte];
        sqlx::query("update bases set etat = $2::jsonb, decalage_s = $3 where id = $1")
            .bind(id)
            .bind(serde_json::to_string(&etat).unwrap())
            .bind(heure - maintenant)
            .execute(&base)
            .await
            .unwrap();
    }
    let demande = json!({ "id": butin.id, "flotte": 0 });
    let prise = banc
        .appel(
            Method::POST,
            "/api/butin/recuperer",
            Some(demande.clone()),
            Some(&helia),
        )
        .await;
    assert_eq!(prise.statut, StatusCode::OK, "{:?}", prise.corps);
    assert_eq!(
        prise.corps["etat"]["flottes"][0]["soute"]["ferraille"],
        butin.contenu["ferraille"]
    );
    // Varek voit qu'il est pris, et arrive trop tard.
    let voisins = banc
        .appel(Method::GET, "/api/voisins", None, Some(&varek))
        .await;
    assert_eq!(voisins.corps["butins_pris"], json!([butin.id]));
    let tard = banc
        .appel(
            Method::POST,
            "/api/butin/recuperer",
            Some(demande),
            Some(&varek),
        )
        .await;
    assert_eq!(tard.statut, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(tard.corps["erreur"], "interet_perdu");
}

/// D638 : le camp de marché noir. Deux colons arrêtés au camp le découvrent ; Helia le dénonce et
/// touche la prime, Varek ne peut plus le dénoncer ; quand la flotte de la Capitale arrive, Varek,
/// resté sur place, paie l'amende et ne peut plus y acheter.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn le_camp_de_marche_noir_se_denonce_une_fois(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_LIBRE};
    use moteur::flottes::{Flotte, Vaisseau};

    let banc = banc(base.clone());
    garnir_les_tresors(&base).await;
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let varek = banc.joueur_confirme("varek@exemple.fr", "Varek", MDP).await;
    for cookie in [&helia, &varek] {
        let lue = banc
            .appel(Method::GET, "/api/base", None, Some(cookie))
            .await;
        assert_eq!(lue.statut, StatusCode::OK);
    }
    let d = moteur::donnees::donnees();
    let r = &d.marche_noir.regles;
    let maintenant = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    // Un camp installé un peu plus tard, assez longtemps pour le raid.
    let (heure, camp) = (0..400)
        .map(|h| maintenant + h * 1800)
        .find_map(|t| {
            moteur::marche_noir::actifs(d, t)
                .into_iter()
                .find(|c| c.fin > t + 2 * r.raid_s)
                .map(|c| (t, c))
        })
        .expect("un camp dans les jours qui viennent");
    let mut ids = Vec::new();
    // D1129 : sa flotte rapatriée (prise au camp, sa soute perdue) est à sec : elle ne bouge plus que sur place.
    let mut chez = [0.0, 0.0];
    for nom in ["Avant-poste de Helia", "Avant-poste de Varek"] {
        let (id, texte): (uuid::Uuid, String) =
            sqlx::query_as("select id, etat::text from bases where nom = $1")
                .bind(nom)
                .fetch_one(&base)
                .await
                .unwrap();
        let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
        etat.tutoriel = TUTO_LIBRE;
        etat.calcule_le = heure;
        etat.tx = 5_000;
        chez = etat.position(d);
        let mut flotte = Flotte::vide(camp.point);
        // D1129 : à sec, une flotte ne part pas.
        flotte.soute.insert("carburant".into(), 200.0);
        flotte.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        etat.flottes = vec![flotte];
        moteur::marche_noir::reperer(d, &mut etat, heure, heure + 1);
        assert!(etat.camps_connus.contains(&camp.id));
        sqlx::query("update bases set etat = $2::jsonb, decalage_s = $3 where id = $1")
            .bind(id)
            .bind(serde_json::to_string(&etat).unwrap())
            .bind(heure + 1 - maintenant)
            .execute(&base)
            .await
            .unwrap();
        ids.push(id);
    }
    let denoncer = json!({ "type": "denoncer_camp", "camp": camp.id });
    let prime = banc
        .appel(
            Method::POST,
            "/api/base/action",
            Some(denoncer.clone()),
            Some(&helia),
        )
        .await;
    assert_eq!(prime.statut, StatusCode::OK, "{:?}", prime.corps);
    assert_eq!(prime.corps["etat"]["tx"], 5_000 + r.prime_tx);
    let tard = banc
        .appel(
            Method::POST,
            "/api/base/action",
            Some(denoncer),
            Some(&varek),
        )
        .await;
    assert_eq!(tard.statut, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(tard.corps["erreur"], "camp_denonce");
    let voisins = banc
        .appel(Method::GET, "/api/voisins", None, Some(&varek))
        .await;
    assert_eq!(voisins.corps["raids"][0]["camp"], json!(camp.id));
    // Les forces de l'ordre arrivent : Varek, encore au camp, paie l'amende et n'y achète plus.
    sqlx::query("update bases set decalage_s = decalage_s + $2 where id = $1")
        .bind(ids[1])
        .bind(r.raid_s + 60)
        .execute(&base)
        .await
        .unwrap();
    let acheter = json!({ "type": "acheter_camp", "flotte": 0, "camp": camp.id, "objet": "carburant", "quantite": 10.0 });
    let ferme = banc
        .appel(
            Method::POST,
            "/api/base/action",
            Some(acheter),
            Some(&varek),
        )
        .await;
    assert_eq!(ferme.corps["erreur"], "camp_denonce");
    let lue = banc
        .appel(
            Method::POST,
            "/api/base/action",
            Some(json!({ "type": "deplacer", "flotte": 0, "x": chez[0], "y": chez[1] })),
            Some(&varek),
        )
        .await;
    let tx = lue.corps["etat"]["tx"].as_i64().unwrap_or(-1);
    assert_eq!(tx, 5_000 - r.amende_tx, "{:?}", lue.corps);
}

/// D641 : l'équipe d'animation décerne un haut fait avec sa clé ; sans la clé, rien.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn l_equipe_d_animation_decerne_un_haut_fait(base: PgPool) {
    let sans = banc(base.clone());
    let refus = sans
        .appel(
            Method::POST,
            "/api/animation/haut-fait",
            Some(
                json!({ "cle": "x", "base": "Avant-poste de Helia", "haut_fait": "coup_de_coeur" }),
            ),
            None,
        )
        .await;
    assert_eq!(refus.statut, StatusCode::NOT_FOUND);

    let mut config = Config::pour_tests();
    config.animation_cle = Some("une-cle-d-essai-assez-longue".into());
    let banc = banc_avec(base.clone(), config);
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let lue = banc
        .appel(Method::GET, "/api/base", None, Some(&helia))
        .await;
    assert_eq!(lue.statut, StatusCode::OK);
    let demande = |cle: &str| json!({ "cle": cle, "base": "Avant-poste de Helia", "haut_fait": "coup_de_coeur" });
    let mauvaise = banc
        .appel(
            Method::POST,
            "/api/animation/haut-fait",
            Some(demande("mauvaise")),
            None,
        )
        .await;
    assert_eq!(mauvaise.statut, StatusCode::FORBIDDEN);
    let bonne = banc
        .appel(
            Method::POST,
            "/api/animation/haut-fait",
            Some(demande("une-cle-d-essai-assez-longue")),
            None,
        )
        .await;
    assert_eq!(bonne.statut, StatusCode::OK, "{:?}", bonne.corps);
    assert_eq!(bonne.corps["nouveau"], true);
    let apres = banc
        .appel(Method::GET, "/api/base", None, Some(&helia))
        .await;
    assert_eq!(apres.corps["etat"]["hauts_faits"][0]["id"], "coup_de_coeur");
}

/// D1740 : le panneau d'essai donne et reprend un badge ; un badge caché se tait dans le dossier public tant que le
/// lecteur ne l'a pas ; une action ordinaire note la visite et fait tomber les badges automatiques.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn les_badges_se_donnent_se_reprennent_et_tombent_tout_seuls(base: PgPool) {
    let mut config = Config::pour_tests();
    config.comptes_temps = vec!["preda@exemple.fr".into()];
    let banc = banc_avec(base.clone(), config);
    let preda = banc.joueur_confirme("preda@exemple.fr", "Preda", MDP).await;
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    for joueur in [&preda, &helia] {
        banc.appel(Method::GET, "/api/base", None, Some(joueur))
            .await;
    }
    let commande = |qui: &str, corps: Value| {
        let (banc, qui) = (&banc, qui.to_string());
        async move {
            banc.appel(Method::POST, "/api/admin", Some(corps), Some(&qui))
                .await
        }
    };
    let donner = |colon: &str, badge: &str, niveau: u8| json!({ "type": "donner_badge", "colon": colon, "badge": badge, "niveau": niveau });
    let reprendre = |colon: &str, badge: &str| json!({ "type": "retirer_badge", "colon": colon, "badge": badge });
    let badges = |pseudo: &'static str| {
        let (banc, preda) = (&banc, preda.clone());
        async move {
            let panneau = banc
                .appel(Method::GET, "/api/admin", None, Some(&preda))
                .await;
            let colons = panneau.corps["colons"].as_array().unwrap().clone();
            let colon = colons.iter().find(|c| c["pseudo"] == pseudo).unwrap();
            colon["badges"].as_array().unwrap().clone()
        }
    };

    // Un colon ordinaire n'a pas le panneau.
    let refus = commande(&helia, donner("Helia", "coup_de_coeur", 0)).await;
    assert_eq!(refus.statut, StatusCode::NOT_FOUND);
    assert!(badges("Helia").await.is_empty());

    // Un badge de l'équipe, puis un badge à métal, relevé puis jamais abaissé.
    let don = commande(&preda, donner("helia", "coup_de_coeur", 0)).await;
    assert_eq!(don.statut, StatusCode::OK, "{:?}", don.corps);
    for (niveau, statut) in [
        (1, StatusCode::OK),
        (3, StatusCode::OK),
        (2, StatusCode::BAD_REQUEST),
    ] {
        let don = commande(&preda, donner("Helia", "videur", niveau)).await;
        assert_eq!(don.statut, statut, "{niveau} {:?}", don.corps);
    }
    let siens = badges("Helia").await;
    assert_eq!(siens.len(), 2);
    assert_eq!(
        (&siens[1]["id"], &siens[1]["niveau"]),
        (&json!("videur"), &json!(3))
    );
    // Preda peut s'en donner un.
    let a_soi = commande(&preda, donner("Preda", "melon", 0)).await;
    assert_eq!(a_soi.corps["etat"]["hauts_faits"][0]["id"], "melon");
    // Inconnus.
    for corps in [
        donner("Personne", "melon", 0),
        donner("Helia", "inconnu", 0),
        reprendre("Helia", "melon"),
    ] {
        assert_eq!(
            commande(&preda, corps).await.statut,
            StatusCode::BAD_REQUEST
        );
    }

    // Un badge caché : « mystere » pour qui ne l'a pas, son nom pour qui l'a.
    let cache = "souriez";
    commande(&preda, donner("Helia", cache, 0)).await;
    let dossier = |qui: String| {
        let banc = &banc;
        async move {
            banc.appel(Method::GET, "/api/colons/Helia", None, Some(&qui))
                .await
                .corps
        }
    };
    let vu = dossier(preda.clone()).await;
    assert_eq!(vu["badges_total"], 3);
    assert_eq!(vu["badges"][0]["id"], "mystere", "le plus récent d'abord");
    assert_eq!(vu["badges"][1], json!({ "id": "videur", "niveau": 3 }));
    assert!(!vu.to_string().contains(cache), "{vu}");
    commande(&preda, donner("Preda", cache, 0)).await;
    assert_eq!(dossier(preda.clone()).await["badges"][0]["id"], cache);

    // Reprendre.
    let repris = commande(&preda, reprendre("Helia", "videur")).await;
    assert_eq!(repris.statut, StatusCode::OK, "{:?}", repris.corps);
    assert_eq!(badges("Helia").await.len(), 2);

    // Une action ordinaire : la visite est notée, le total de la base donne son badge.
    sqlx::query(
        "update bases set etat = jsonb_set(jsonb_set(etat, '{vu_le}', '1000'), '{trouvailles}', '25') \
         where compte_id = (select id from comptes where pseudo = 'Helia')",
    )
    .execute(&base)
    .await
    .unwrap();
    let geste = banc
        .appel(
            Method::POST,
            "/api/base/action",
            Some(json!({ "type": "transferer_ia" })),
            Some(&helia),
        )
        .await;
    assert_eq!(geste.statut, StatusCode::OK, "{:?}", geste.corps);
    let siens = badges("Helia").await;
    let tenu = |id: &str| siens.iter().any(|b| b["id"] == id);
    assert!(tenu("ca_peut_servir"), "{siens:?}");
    assert!(tenu("grand_air"), "{siens:?}");
    let vu_le: i64 = sqlx::query_scalar(
        "select (etat->>'vu_le')::bigint from bases where compte_id = (select id from comptes where pseudo = 'Helia')",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    assert!(vu_le > 1_000);

    // Un vote au Parlement : Isoloir. On ne vote que de J4 à J6 : les autres jours, c'est refusé.
    sqlx::query("update bases set etat = jsonb_set(etat, '{tutoriel}', '100')")
        .execute(&base)
        .await
        .unwrap();
    let vote = banc
        .appel(
            Method::POST,
            "/api/parlement/voter",
            Some(json!({ "loi": "taxe_exotique", "choix": 1 })),
            Some(&helia),
        )
        .await;
    let heure = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let ouvert = moteur::parlement::vote_ouvert(heure);
    if ouvert {
        assert_eq!(vote.statut, StatusCode::OK, "{:?}", vote.corps);
    } else {
        assert_eq!(vote.corps["erreur"], "vote_ferme");
    }
    let siens = badges("Helia").await;
    assert_eq!(
        siens.iter().any(|b| b["id"] == "isoloir"),
        ouvert,
        "{siens:?}"
    );
}

/// Le colon de cette réponse a-t-il ce badge ?
fn a_le_badge(corps: &Value, id: &str) -> bool {
    let tenus = corps["etat"]["hauts_faits"].as_array();
    tenus.is_some_and(|l| l.iter().any(|h| h["id"] == id))
}

/// D1749 : une phrase du Canal Radio vaut son badge, tout de suite et une seule fois.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn une_phrase_du_canal_radio_vaut_un_badge(base: PgPool) {
    let banc = banc(base.clone());
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    banc.appel(Method::GET, "/api/base", None, Some(&helia))
        .await;
    sqlx::query("update bases set etat = jsonb_set(etat, '{tutoriel}', '100')")
        .execute(&base)
        .await
        .unwrap();
    for (texte, badge) in [
        ("Bonjour", false),
        ("gloire a l'imperatrice", true),
        ("Gloire à l’Impératrice !", true),
    ] {
        sqlx::query("update tchat set envoye_le = envoye_le - interval '1 minute'")
            .execute(&base)
            .await
            .unwrap();
        let dit = banc
            .appel(
                Method::POST,
                "/api/tchat",
                Some(json!({ "texte": texte })),
                Some(&helia),
            )
            .await;
        assert_eq!(dit.statut, StatusCode::OK, "{:?}", dit.corps);
        let n: i64 = sqlx::query_scalar(
            "select count(*) from bases, jsonb_array_elements(etat->'hauts_faits') h where h->>'id' = 'gloire'",
        )
        .fetch_one(&base)
        .await
        .unwrap();
        assert_eq!(n, i64::from(badge), "{texte}");
    }
}

/// D1748 : les badges que seules les tables du serveur connaissent : le civisme, un colis oublié en gare, les courses livrées à
/// temps, la musique coupée et une annonce retirée du Comptoir.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn les_badges_que_seul_le_serveur_connait(base: PgPool) {
    let banc = banc(base.clone());
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let varek = banc.joueur_confirme("varek@exemple.fr", "Varek", MDP).await;
    for joueur in [&helia, &varek] {
        banc.appel(Method::GET, "/api/base", None, Some(joueur))
            .await;
    }
    sqlx::query(
        "update bases set etat = jsonb_set(jsonb_set(jsonb_set(etat, '{tutoriel}', '100'), '{commandes}', '[]'), \
         '{entrepot,robx_1}', '3')",
    )
    .execute(&base)
    .await
    .unwrap();
    let agir = |qui: &str| {
        let (banc, qui) = (&banc, qui.to_string());
        async move {
            let geste = json!({ "type": "choisir_metropole", "ville": "port_selene" });
            let fait = banc
                .appel(Method::POST, "/api/base/action", Some(geste), Some(&qui))
                .await;
            assert_eq!(fait.statut, StatusCode::OK, "{:?}", fait.corps);
            fait.corps
        }
    };
    let regler = |musique: f64| {
        let banc = &banc;
        let helia = helia.clone();
        async move {
            let reglages = json!({ "texte": 100, "conseils": true, "musique": musique, "effets": 0.5,
                "favoris": [], "tus": [], "rapports_lus": [] });
            let garde = banc
                .appel(Method::POST, "/api/reglages", Some(reglages), Some(&helia))
                .await;
            assert_eq!(garde.statut, StatusCode::OK, "{:?}", garde.corps);
        }
    };
    const TOUS: [&str; 5] = [
        "premiere_pierre",
        "oublie_en_gare",
        "pile_a_l_heure",
        "en_sourdine",
        "attachement",
    ];
    // Rien encore : la musique joue, quarante-neuf points de civisme, quatre courses à l'heure et une en retard.
    regler(0.1).await;
    sqlx::query(
        "insert into chantier_dons (planete, chantier, base_id, niveau, tx, quantite, points) \
         select 'teide', 'x', id, 1, 0, 0, 49 from bases where nom like '%Helia'",
    )
    .execute(&base)
    .await
    .unwrap();
    let livrer = |n: i32, limite: i64| {
        let base = base.clone();
        async move {
            sqlx::query(
                "with h as (select id from bases where nom like '%Helia'), v as (select id from bases where nom like '%Varek'), \
                 k as (insert into colis (planete, proprietaire, contenu, poids_kg, prix_tx, etat, lieu, cree_le, maj_le, evenement) \
                   select 'teide', v.id, '{}'::jsonb, 1, 1, 'en_gare', 'x', 0, 0, 'x' from v, generate_series(1, $1) returning id) \
                 insert into courses (colis, planete, expediteur, urgence, prix_tx, gare_depart, gare_arrivee, retrait, etat, \
                   depose_le, transporteur, charge_le, limite_livraison, arrivee) \
                 select k.id, 'teide', v.id, 'normale', 1, 'a', 'b', 'moi', 'arrivee', 0, h.id, 10, $2, 100 from k, h, v",
            )
            .bind(n)
            .bind(limite)
            .execute(&base)
            .await
            .unwrap();
        }
    };
    livrer(4, 100).await;
    livrer(1, 99).await;
    let avant = agir(&helia).await;
    for id in TOUS {
        assert!(!a_le_badge(&avant, id), "{id}");
    }
    // Le point, la course et le geste qui manquaient.
    regler(0.0).await;
    sqlx::query("update chantier_dons set points = 50")
        .execute(&base)
        .await
        .unwrap();
    livrer(1, 100).await;
    let apres = agir(&helia).await;
    for id in ["premiere_pierre", "pile_a_l_heure", "en_sourdine"] {
        assert!(
            a_le_badge(&apres, id),
            "{id} {:?}",
            apres["etat"]["hauts_faits"]
        );
    }
    // Un colis que Varek a laissé en gare part à la seconde main.
    assert!(!a_le_badge(&agir(&varek).await, "oublie_en_gare"));
    sqlx::query(
        "update courses set etat = 'seconde_main' where id = (select id from courses limit 1)",
    )
    .execute(&base)
    .await
    .unwrap();
    assert!(a_le_badge(&agir(&varek).await, "oublie_en_gare"));
    // Son annonce au Comptoir, retirée.
    let vente = banc
        .appel(
            Method::POST,
            "/api/comptoir/vendre",
            Some(json!({ "objet": "robx_1", "quantite": 1.0, "prix_tx": 500 })),
            Some(&varek),
        )
        .await;
    assert_eq!(vente.statut, StatusCode::OK, "{:?}", vente.corps);
    let annonce: uuid::Uuid = sqlx::query_scalar("select id from comptoir_annonces")
        .fetch_one(&base)
        .await
        .unwrap();
    let retiree = banc
        .appel(
            Method::POST,
            "/api/comptoir/retirer",
            Some(json!({ "annonce": annonce.to_string() })),
            Some(&varek),
        )
        .await;
    assert_eq!(retiree.statut, StatusCode::OK, "{:?}", retiree.corps);
    assert!(a_le_badge(&retiree.corps, "attachement"));
}

/// D642 : au Tiki Bar, Helia offre un chaton à Varek : elle paie, il le reçoit ; pas à soi-même.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_cadeau_du_tiki_bar_passe_d_une_base_a_l_autre(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_LIBRE};

    let banc = banc(base.clone());
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let varek = banc.joueur_confirme("varek@exemple.fr", "Varek", MDP).await;
    for cookie in [&helia, &varek] {
        let lue = banc
            .appel(Method::GET, "/api/base", None, Some(cookie))
            .await;
        assert_eq!(lue.statut, StatusCode::OK);
    }
    let (id, texte): (uuid::Uuid, String) =
        sqlx::query_as("select id, etat::text from bases where nom = 'Avant-poste de Helia'")
            .fetch_one(&base)
            .await
            .unwrap();
    let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
    etat.tutoriel = TUTO_LIBRE;
    etat.tx = 1_000;
    sqlx::query("update bases set etat = $2::jsonb where id = $1")
        .bind(id)
        .bind(serde_json::to_string(&etat).unwrap())
        .execute(&base)
        .await
        .unwrap();
    let prix = moteur::donnees::donnees()
        .tiki
        .cadeaux
        .iter()
        .find(|c| c.id == "chaton")
        .unwrap()
        .prix_tx;
    let offert = banc
        .appel(
            Method::POST,
            "/api/cadeau/offrir",
            Some(json!({ "base": "Avant-poste de Varek", "cadeau": "chaton" })),
            Some(&helia),
        )
        .await;
    assert_eq!(offert.statut, StatusCode::OK, "{:?}", offert.corps);
    assert_eq!(offert.corps["etat"]["tx"], 1_000 - prix);
    let recu = banc
        .appel(Method::GET, "/api/base", None, Some(&varek))
        .await;
    assert_eq!(recu.corps["etat"]["cadeaux"][0]["id"], "chaton");
    assert_eq!(
        recu.corps["etat"]["cadeaux"][0]["de"],
        "Avant-poste de Helia"
    );
    let soi = banc
        .appel(
            Method::POST,
            "/api/cadeau/offrir",
            Some(json!({ "base": "Avant-poste de Helia", "cadeau": "chaton" })),
            Some(&helia),
        )
        .await;
    assert_eq!(soi.statut, StatusCode::BAD_REQUEST);
}

/// D1747 : la flotte d'Helia laisse sa cargaison chez Varek. Elle attend au Quai sans compter dans l'Entrepôt ; Varek garde
/// la ferrite et refuse les scories, qui rentrent chez Helia. Un dépôt sans réponse, ou dont le colon supprime son compte,
/// rentre aussi.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_depot_chez_un_allie_attend_sa_reponse(base: PgPool) {
    use moteur::etat::TUTO_LIBRE;
    use moteur::flottes::{Flotte, Vaisseau};

    let banc = banc(base.clone());
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let varek = banc.joueur_confirme("varek@exemple.fr", "Varek", MDP).await;
    for cookie in [&helia, &varek] {
        let lue = banc
            .appel(Method::GET, "/api/base", None, Some(cookie))
            .await;
        assert_eq!(lue.statut, StatusCode::OK);
    }
    let (_, h) = numeros(&base, "Helia").await;
    let (_, v) = numeros(&base, "Varek").await;
    let d = moteur::donnees::donnees();
    let mut chez_varek = [0.0, 0.0];
    regler_base(&base, v, |e| chez_varek = e.position(d)).await;
    let deposer = |objets: Value| {
        banc.appel(
            Method::POST,
            "/api/depot/deposer",
            Some(json!({ "flotte": 0, "base": "Avant-poste de Varek", "objets": objets })),
            Some(&helia),
        )
    };
    regler_base(&base, h, |e| {
        e.tutoriel = TUTO_LIBRE;
        e.entrepot.remove("scories");
        let mut f = Flotte::vide(e.position(d));
        f.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        f.soute.insert("ferrite".into(), 90.0);
        f.soute.insert("scories".into(), 40.0);
        e.flottes = vec![f];
    })
    .await;

    // Varek n'a pas fini sa prise en main ; puis la flotte n'est pas chez lui.
    let refus = deposer(json!({ "ferrite": 10.0 })).await;
    assert_eq!(refus.corps["erreur"], "depot_ferme", "{:?}", refus.corps);
    regler_base(&base, v, |e| {
        e.tutoriel = TUTO_LIBRE;
        e.entrepot.remove("ferrite");
        e.entrepot.remove("scories");
    })
    .await;
    let refus = deposer(json!({ "ferrite": 10.0 })).await;
    assert_eq!(refus.corps["erreur"], "pas_sur_place", "{:?}", refus.corps);
    regler_base(&base, h, |e| e.flottes[0].position = chez_varek).await;

    let fait = deposer(json!({ "ferrite": 50.0, "scories": 30.0 })).await;
    assert_eq!(fait.statut, StatusCode::OK, "{:?}", fait.corps);
    assert_eq!(fait.corps["etat"]["flottes"][0]["soute"]["ferrite"], 40.0);

    let recu = banc
        .appel(Method::GET, "/api/base", None, Some(&varek))
        .await;
    let etat = &recu.corps["etat"];
    assert_eq!(etat["depots"][0]["de"], "Avant-poste de Helia");
    assert_eq!(etat["depots"][0]["objets"]["scories"], 30.0);
    assert!(
        etat["entrepot"].get("scories").is_none(),
        "rien à l'Entrepôt"
    );

    // Il garde la ferrite, refuse le reste.
    let garde = banc
        .appel(
            Method::POST,
            "/api/base/action",
            Some(json!({ "type": "garder_depot", "base": h.to_string(), "objet": "ferrite" })),
            Some(&varek),
        )
        .await;
    assert_eq!(garde.statut, StatusCode::OK, "{:?}", garde.corps);
    assert_eq!(garde.corps["etat"]["entrepot"]["ferrite"], 50.0);
    let refuser = || {
        banc.appel(
            Method::POST,
            "/api/depot/refuser",
            Some(json!({ "base": h.to_string() })),
            Some(&varek),
        )
    };
    let rendu = refuser().await;
    assert_eq!(rendu.statut, StatusCode::OK, "{:?}", rendu.corps);
    assert!(rendu.corps["etat"].get("depots").is_none());
    assert_eq!(refuser().await.corps["erreur"], "depot_absent");
    let chez_helia = || banc.appel(Method::GET, "/api/base", None, Some(&helia));
    let lue = chez_helia().await;
    assert_eq!(lue.corps["etat"]["entrepot"]["scories"], 30.0);

    // Sans réponse : le ménage le rend, une fois l'heure passée.
    let fait = deposer(json!({ "scories": 5.0 })).await;
    assert_eq!(fait.statut, StatusCode::OK, "{:?}", fait.corps);
    serveur::depots::menage(&base).await.unwrap();
    assert_eq!(
        chez_helia().await.corps["etat"]["entrepot"]["scories"],
        30.0
    );
    regler_base(&base, v, |e| e.depots[0].jusqua = 0).await;
    serveur::depots::menage(&base).await.unwrap();
    assert_eq!(
        chez_helia().await.corps["etat"]["entrepot"]["scories"],
        35.0
    );

    // Varek s'en va : ce qui attendait encore rentre aussi.
    let fait = deposer(json!({ "scories": 5.0 })).await;
    assert_eq!(fait.statut, StatusCode::OK, "{:?}", fait.corps);
    assert_eq!(supprimer(&banc, &varek, MDP).await.statut, StatusCode::OK);
    assert_eq!(
        chez_helia().await.corps["etat"]["entrepot"]["scories"],
        40.0
    );
}

/// D945 : Helia dépose 40 plaques pour Varek à la bourse de fret ; Toren (Logistic) met son train en service, prend
/// l'envoi et touche le prix ; arrivé en gare, Varek le fait chercher. Un envoi que personne ne prend dans le délai
/// est fini par les Superviseurs, et son prix va au Trésor public.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn la_bourse_de_fret_et_le_train_logistic(base: PgPool) {
    vider_les_tresors(&base).await;
    use moteur::etat::{EtatBase, TUTO_LIBRE};
    use moteur::types::Ligue;

    let banc = banc(base.clone());
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let varek = banc.joueur_confirme("varek@exemple.fr", "Varek", MDP).await;
    let toren = banc.joueur_confirme("toren@exemple.fr", "Toren", MDP).await;
    for cookie in [&helia, &varek, &toren] {
        let lue = banc
            .appel(Method::GET, "/api/base", None, Some(cookie))
            .await;
        assert_eq!(lue.statut, StatusCode::OK);
    }
    for (nom, logistic) in [
        ("Avant-poste de Helia", false),
        ("Avant-poste de Varek", false),
        ("Avant-poste de Toren", true),
    ] {
        let (id, texte): (uuid::Uuid, String) =
            sqlx::query_as("select id, etat::text from bases where nom = $1")
                .bind(nom)
                .fetch_one(&base)
                .await
                .unwrap();
        let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
        etat.tutoriel = TUTO_LIBRE;
        etat.tx = 1_000;
        etat.commandes.clear();
        etat.ajouter("plaque", 80.0);
        if logistic {
            etat.ligue = Some(Ligue::Logistic);
            // D1520 : le but « ligue » du carnet, déjà payé.
            etat.carnet.push("ligue".into());
            // D1403 : sa Gare, d'où il gère son train.
            if !etat.installes.contains(&moteur::types::IdBatiment::Gare) {
                etat.installes.push(moteur::types::IdBatiment::Gare);
            }
            etat.ajouter("locomotive", 1.0);
            etat.ajouter("wagon", 2.0);
            // D1152 : le train d'un Logistic brûle son carburant, pris à l'Entrepôt.
            etat.ajouter("carburant", 2_000.0);
            etat.ajouter("munitions_normale", 500.0);
        } else {
            etat.ajouter("munitions_normale", 300.0);
        }
        sqlx::query("update bases set etat = $2::jsonb where id = $1")
            .bind(id)
            .bind(serde_json::to_string(&etat).unwrap())
            .execute(&base)
            .await
            .unwrap();
    }
    let envoi = |prix: i64, cookie: String| {
        let banc = &banc;
        async move {
            banc.appel(
                Method::POST,
                "/api/fret/envoyer",
                Some(json!({ "objet": "plaque", "quantite": 40.0, "destinataire": "avant-poste de varek",
                    "prix_tx": prix, "delai_h": 2 })),
                Some(&cookie),
            )
            .await
        }
    };
    let pose = envoi(300, helia.clone()).await;
    assert_eq!(pose.statut, StatusCode::OK, "{:?}", pose.corps);
    assert_eq!(pose.corps["etat"]["tx"], 700);
    assert_eq!(pose.corps["etat"]["entrepot"]["plaque"], 40.0);
    // Le train n'est pas en service : Toren ne peut pas prendre l'envoi.
    let bourse = banc
        .appel(Method::GET, "/api/fret", None, Some(&toren))
        .await;
    assert_eq!(bourse.statut, StatusCode::OK, "{:?}", bourse.corps);
    let id = bourse.corps["envois"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(bourse.corps["envois"][0]["de_moi"], false);
    let sans_train = banc
        .appel(
            Method::POST,
            "/api/fret/prendre",
            Some(json!({ "envoi": id })),
            Some(&toren),
        )
        .await;
    assert_eq!(sans_train.statut, StatusCode::UNPROCESSABLE_ENTITY);
    let service = banc
        .appel(
            Method::POST,
            "/api/base/action",
            Some(json!({ "type": "mettre_train_en_service", "wagons": 2 })),
            Some(&toren),
        )
        .await;
    assert_eq!(service.statut, StatusCode::OK, "{:?}", service.corps);
    // Helia ne prend pas son propre envoi : elle n'est pas Logistic.
    let pas_logistic = banc
        .appel(
            Method::POST,
            "/api/fret/prendre",
            Some(json!({ "envoi": id })),
            Some(&helia),
        )
        .await;
    assert_eq!(pas_logistic.statut, StatusCode::UNPROCESSABLE_ENTITY);
    let pris = banc
        .appel(
            Method::POST,
            "/api/fret/prendre",
            Some(json!({ "envoi": id })),
            Some(&toren),
        )
        .await;
    assert_eq!(pris.statut, StatusCode::OK, "{:?}", pris.corps);
    assert_eq!(pris.corps["etat"]["tx"], 1_300);
    // Pris : Helia ne l'annule plus ; en route, Varek ne le retire pas encore.
    let trop_tard = banc
        .appel(
            Method::POST,
            "/api/fret/annuler",
            Some(json!({ "envoi": id })),
            Some(&helia),
        )
        .await;
    assert_eq!(trop_tard.statut, StatusCode::UNPROCESSABLE_ENTITY);
    // Les bases du banc sont au même endroit : on met l'arrivée loin.
    sqlx::query("update fret_envois set arrivee = 4000000000000")
        .execute(&base)
        .await
        .unwrap();
    let en_route = banc
        .appel(
            Method::POST,
            "/api/fret/retirer",
            Some(json!({ "envoi": id })),
            Some(&varek),
        )
        .await;
    assert_eq!(en_route.statut, StatusCode::UNPROCESSABLE_ENTITY);
    // Arrivé en gare.
    sqlx::query("update fret_envois set arrivee = 0")
        .execute(&base)
        .await
        .unwrap();
    let vu = banc
        .appel(Method::GET, "/api/fret", None, Some(&varek))
        .await;
    assert_eq!(vu.corps["envois"][0]["pour_moi"], true);
    assert_eq!(
        vu.corps["envois"][0]["transporteur"],
        "Avant-poste de Toren"
    );
    let retire = banc
        .appel(
            Method::POST,
            "/api/fret/retirer",
            Some(json!({ "envoi": id })),
            Some(&varek),
        )
        .await;
    assert_eq!(retire.statut, StatusCode::OK, "{:?}", retire.corps);
    let cargo = &retire.corps["etat"]["commandes"][0];
    assert_eq!(cargo["compagnie"], moteur::fret::COMPAGNIE);
    assert_eq!(cargo["quantite"], 40.0);
    let reste: i64 = sqlx::query_scalar("select count(*) from fret_envois")
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!(reste, 0);

    // Un envoi que personne ne prend : passé le délai, les Superviseurs le finissent.
    let oublie = envoi(250, helia.clone()).await;
    assert_eq!(oublie.statut, StatusCode::OK, "{:?}", oublie.corps);
    sqlx::query("update fret_envois set limite = 0")
        .execute(&base)
        .await
        .unwrap();
    let vu = banc
        .appel(Method::GET, "/api/fret", None, Some(&helia))
        .await;
    assert_eq!(vu.corps["envois"][0]["par_etat"], true);
    assert!(vu.corps["envois"][0]["arrivee"].as_i64().is_some());
    let tresor: i64 = sqlx::query_scalar("select tx from tresor where planete = 'teide'")
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!(tresor, 250);
    let inconnu = banc
        .appel(
            Method::POST,
            "/api/fret/envoyer",
            Some(
                json!({ "objet": "plaque", "quantite": 1.0, "destinataire": "Personne",
                "prix_tx": 0, "delai_h": 2 }),
            ),
            Some(&helia),
        )
        .await;
    assert_eq!(inconnu.statut, StatusCode::UNPROCESSABLE_ENTITY);

    // D946 : le train de Toren ravitaille un bastion ; la livraison est comptée (voie « train »), la prime payée.
    let avant: i64 = sqlx::query_scalar("select tx from tresor where planete = 'teide'")
        .fetch_one(&base)
        .await
        .unwrap();
    let train = banc
        .appel(
            Method::POST,
            "/api/base/action",
            Some(
                json!({ "type": "ravitailler_bastion_train", "bastion": 0, "munitions_kg": 200.0,
                "carburant_kg": 0.0, "plaques": 0.0 }),
            ),
            Some(&toren),
        )
        .await;
    assert_eq!(train.statut, StatusCode::OK, "{:?}", train.corps);
    assert_eq!(train.corps["etat"]["entrepot"]["munitions_normale"], 300.0);
    let voie: String = sqlx::query_scalar("select voie from bastion_livraisons")
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!(voie, "train");
    let (prime, _) = moteur::front::prime(moteur::donnees::donnees(), 200.0, 0.0, 0.0);
    let apres: i64 = sqlx::query_scalar("select tx from tresor where planete = 'teide'")
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!(apres, avant - prime.min(avant));

    // D950 (D947 revu) : le front ne passe plus par la bourse ; un bastion y est refusé.
    let front = banc
        .appel(
            Method::POST,
            "/api/fret/envoyer",
            Some(
                json!({ "objet": "munitions_normale", "quantite": 100.0, "destinataire": "", "bastion": 0,
                "prix_tx": 50, "delai_h": 2 }),
            ),
            Some(&helia),
        )
        .await;
    assert_eq!(front.statut, StatusCode::UNPROCESSABLE_ENTITY);
}

/// D645 : au Comptoir, Helia met 40 plaques en vente ; Varek les achète, Helia touche le prix moins la
/// taxe ; l'annonce disparaît ; on ne retire pas l'annonce d'un autre.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn le_comptoir_passe_un_objet_d_un_colon_a_l_autre(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_LIBRE};

    let banc = banc(base.clone());
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let varek = banc.joueur_confirme("varek@exemple.fr", "Varek", MDP).await;
    for cookie in [&helia, &varek] {
        let lue = banc
            .appel(Method::GET, "/api/base", None, Some(cookie))
            .await;
        assert_eq!(lue.statut, StatusCode::OK);
    }
    for (nom, tx) in [
        ("Avant-poste de Helia", 100),
        ("Avant-poste de Varek", 1_000),
    ] {
        let (id, texte): (uuid::Uuid, String) =
            sqlx::query_as("select id, etat::text from bases where nom = $1")
                .bind(nom)
                .fetch_one(&base)
                .await
                .unwrap();
        let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
        etat.tutoriel = TUTO_LIBRE;
        etat.tx = tx;
        etat.commandes.clear();
        etat.ajouter("plaque", 2.0);
        sqlx::query("update bases set etat = $2::jsonb where id = $1")
            .bind(id)
            .bind(serde_json::to_string(&etat).unwrap())
            .execute(&base)
            .await
            .unwrap();
    }
    let vendu = banc
        .appel(
            Method::POST,
            "/api/comptoir/vendre",
            Some(json!({ "objet": "plaque", "quantite": 2.0, "prix_tx": 200 })),
            Some(&helia),
        )
        .await;
    assert_eq!(vendu.statut, StatusCode::OK, "{:?}", vendu.corps);
    assert!(vendu.corps["etat"]["entrepot"]["plaque"].is_null());
    let liste = banc
        .appel(Method::GET, "/api/comptoir", None, Some(&varek))
        .await;
    let annonce = liste.corps["annonces"][0].clone();
    assert_eq!(annonce["vendeur"], "Avant-poste de Helia");
    assert_eq!(annonce["a_moi"], false);
    let id = annonce["id"].as_str().unwrap().to_string();
    let vole = banc
        .appel(
            Method::POST,
            "/api/comptoir/retirer",
            Some(json!({ "annonce": id })),
            Some(&varek),
        )
        .await;
    assert_eq!(vole.statut, StatusCode::UNPROCESSABLE_ENTITY);
    let achat = banc
        .appel(
            Method::POST,
            "/api/comptoir/acheter",
            Some(json!({ "annonce": id })),
            Some(&varek),
        )
        .await;
    assert_eq!(achat.statut, StatusCode::OK, "{:?}", achat.corps);
    // Le prix (200 TX) et la livraison depuis la Métropole favorite (D664).
    let d = moteur::donnees::donnees();
    let etat: moteur::etat::EtatBase = serde_json::from_value(achat.corps["etat"].clone()).unwrap();
    let livraison = moteur::comptoir::livraison(d, &etat);
    assert!(livraison > 0);
    assert_eq!(achat.corps["etat"]["tx"], 800 - livraison);
    let encore = banc
        .appel(
            Method::POST,
            "/api/comptoir/acheter",
            Some(json!({ "annonce": id })),
            Some(&varek),
        )
        .await;
    assert_eq!(encore.statut, StatusCode::UNPROCESSABLE_ENTITY);
    let vendeur = banc
        .appel(Method::GET, "/api/base", None, Some(&helia))
        .await;
    let taxe = moteur::donnees::donnees().metropole.regles.taxe_pct;
    assert_eq!(vendeur.corps["etat"]["tx"], 100 + 200 - 200 * taxe / 100);
}

/// D646, D2021 : Helia cède deux ROBX à la casse, payés tout de suite ; la casse ne revend rien.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn la_casse_reprend_et_ne_revend_rien(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_LIBRE};

    let banc = banc(base.clone());
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let lue = banc
        .appel(Method::GET, "/api/base", None, Some(&helia))
        .await;
    assert_eq!(lue.statut, StatusCode::OK);
    {
        let (id, texte): (uuid::Uuid, String) =
            sqlx::query_as("select id, etat::text from bases where nom = $1")
                .bind("Avant-poste de Helia")
                .fetch_one(&base)
                .await
                .unwrap();
        let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
        etat.tutoriel = TUTO_LIBRE;
        etat.tx = 10_000;
        etat.commandes.clear();
        etat.entrepot.insert("robx_1".into(), 2.0);
        sqlx::query("update bases set etat = $2::jsonb where id = $1")
            .bind(id)
            .bind(serde_json::to_string(&etat).unwrap())
            .execute(&base)
            .await
            .unwrap();
    }
    let cede = banc
        .appel(
            Method::POST,
            "/api/recyclage/ceder",
            Some(json!({ "objet": "robx_1", "quantite": 2.0 })),
            Some(&helia),
        )
        .await;
    assert_eq!(cede.statut, StatusCode::OK, "{:?}", cede.corps);
    assert!(cede.corps["etat"]["tx"].as_i64().unwrap() > 10_000);
    assert_eq!(cede.corps["etat"]["entrepot"].get("robx_1"), None);
    let achat = banc
        .appel(
            Method::POST,
            "/api/recyclage/acheter",
            Some(json!({ "objet": "robx_1", "quantite": 1.0 })),
            Some(&helia),
        )
        .await;
    assert_eq!(achat.statut, StatusCode::NOT_FOUND);
}

/// D649 : la page du Parlement montre les lois de la session, le quorum et le Trésor.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn le_parlement_montre_les_lois_de_la_session(base: PgPool) {
    vider_les_tresors(&base).await;
    let banc = banc(base.clone());
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let lue = banc
        .appel(Method::GET, "/api/base", None, Some(&helia))
        .await;
    assert_eq!(lue.statut, StatusCode::OK);
    let parlement = banc
        .appel(Method::GET, "/api/parlement", None, Some(&helia))
        .await;
    assert_eq!(parlement.statut, StatusCode::OK, "{:?}", parlement.corps);
    assert_eq!(parlement.corps["planete"], "teide");
    // Les trois lois de D649, la taxe des Superviseurs (D807), la prime Support (D804), le programme d'aide (D876) et les
    // quatre lois du front (D1161).
    assert_eq!(parlement.corps["lois"].as_array().unwrap().len(), 10);
    assert_eq!(parlement.corps["quorum"], 1);
    assert_eq!(parlement.corps["tresor_tx"], 0);
    // D824 : pas d'Ambassade ; le Trésor des 7 jours reste, et les routes de l'élection sont parties.
    assert!(parlement.corps.get("ambassade").is_none());
    assert_eq!(parlement.corps["tresor_jours"].as_array().unwrap().len(), 7);
    let sans_ambassade = banc
        .appel(
            Method::POST,
            "/api/parlement/aide",
            Some(json!({ "aide": "implantation", "active": true, "taux_pct": 10, "plafond_tx": 100 })),
            Some(&helia),
        )
        .await;
    assert!(
        sans_ambassade.statut.is_client_error(),
        "{:?}",
        sans_ambassade.corps
    );
    // D651 : les chantiers planétaires, au niveau 0, sans civisme.
    let chantiers = banc
        .appel(Method::GET, "/api/chantiers", None, Some(&helia))
        .await;
    assert_eq!(chantiers.statut, StatusCode::OK, "{:?}", chantiers.corps);
    assert_eq!(chantiers.corps["civisme"], 0);
    assert_eq!(chantiers.corps["rang"], 0);
    // D936 : le Radar, une carte par région ; D1138 : une région par Superviseur.
    let sups = moteur::donnees::donnees().carte.superviseurs.len();
    assert_eq!(chantiers.corps["chantiers"][0]["id"], "radar@sup0");
    assert_eq!(chantiers.corps["chantiers"][0]["region"], "sup0");
    assert_eq!(chantiers.corps["chantiers"][0]["niveau"], 0);
    // D828 : le projet qui repousse les vers, au repos ; D891 : puis les huit bâtiments d'État ;
    // D892 : les cinq usines de la Capitale, le Port des Métropoles, les Remparts.
    // D937 : les bâtiments des bastions et des Superviseurs, une carte par région ; D1138 : les Remparts une par ville
    // (4), le Port dans les trois Métropoles ; les usines une fois. D1159 : la Résidence de la Capitale. D1193 : le Dépôt
    // remplace le Globe ; l'Enceinte, la Caserne, le Dépôt et le Commandement des quatre villes.
    // D1401 : plus de Douane : huit chantiers par région.
    assert_eq!(
        chantiers.corps["chantiers"].as_array().unwrap().len(),
        sups * 8 + 1 + 6 + 3 + 4 + 4 * 4
    );
    assert_eq!(
        chantiers.corps["chantiers"][sups + 1]["id"],
        "bastion_depot@sup0"
    );
    assert_eq!(chantiers.corps["chantiers"][sups]["id"], "repousse_vers");
    assert_eq!(chantiers.corps["chantiers"][sups]["projet"], true);
    assert!(chantiers.corps["chantiers"][sups]
        .get("actif_reste_s")
        .is_none());
    let mauvais = banc
        .appel(
            Method::POST,
            "/api/parlement/voter",
            Some(json!({ "loi": "taxe_exotique", "choix": 99 })),
            Some(&helia),
        )
        .await;
    assert_eq!(mauvais.statut, StatusCode::BAD_REQUEST);
    // D698 : un vote de la session passée, promulgué en ouvrant les Décrets, entre au registre.
    let maintenant = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let passee = moteur::parlement::session(maintenant) - 1;
    sqlx::query(
        "insert into parlement_votes (planete, session, loi, base_id, choix)          select 'teide', $1, 'taxe_exotique', id, 2 from bases",
    )
    .bind(passee)
    .execute(&base)
    .await
    .unwrap();
    let decrets = banc
        .appel(Method::GET, "/api/decrets", None, Some(&helia))
        .await;
    assert_eq!(decrets.statut, StatusCode::OK, "{:?}", decrets.corps);
    assert_eq!(decrets.corps["plafond_pillage_pct"], 25.0);
    assert_eq!(decrets.corps["lois"][0]["en_vigueur"], 2);
    let registre = decrets.corps["registre"].as_array().unwrap();
    assert_eq!(registre.len(), 1);
    assert_eq!(registre[0]["issue"], "adoptee");
    assert_eq!(registre[0]["pour_pct"], 100);
    assert_eq!(registre[0]["en_vigueur"], true);
    // D801 : les classements de la Capitale ; ceux que le jeu ne compte pas encore restent vides.
    let colons = banc
        .appel(
            Method::GET,
            "/api/classements?sorte=colons&portee=teide",
            None,
            Some(&helia),
        )
        .await;
    assert_eq!(colons.statut, StatusCode::OK, "{:?}", colons.corps);
    assert_eq!(colons.corps["lignes"][0]["rang"], 1);
    assert_eq!(colons.corps["lignes"][0]["moi"], true);
    let workers = banc
        .appel(
            Method::GET,
            "/api/classements?sorte=workers&portee=systeme",
            None,
            Some(&helia),
        )
        .await;
    assert_eq!(workers.statut, StatusCode::OK, "{:?}", workers.corps);
    // D803 : sans photo d'il y a sept jours, pas d'évolution ; avec, les places gagnées ou perdues.
    assert!(colons.corps["lignes"][0].get("evolution").is_none());
    serveur::classements::photographier(&base).await.unwrap();
    serveur::classements::photographier(&base).await.unwrap();
    let photos: i64 = sqlx::query_scalar(
        "select count(*) from classements_jour where sorte = 'colons'          and jour = (now() at time zone 'utc')::date",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    let nb_bases: i64 = sqlx::query_scalar("select count(*) from bases")
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!(photos, nb_bases, "une seule photo par jour");
    // D1748 : première des colons de Teide, Helia n'est sur la photo qu'avec des points et la prise en main finie, et n'y gagne
    // qu'un badge.
    // D1749 : première, elle a aussi « La place est prise ».
    for (tutoriel, points, photos) in [("100", 0_i64, 0), ("1", 9, 0), ("100", 9, 1), ("100", 9, 1)]
    {
        sqlx::query(
            "update bases set etat = jsonb_set(etat, '{tutoriel}', $1::jsonb), points = $2",
        )
        .bind(tutoriel)
        .bind(points)
        .execute(&base)
        .await
        .unwrap();
        sqlx::query("delete from classements_jour")
            .execute(&base)
            .await
            .unwrap();
        serveur::classements::photographier(&base).await.unwrap();
        let tenus: i64 = sqlx::query_scalar(
            "select count(*) from bases, jsonb_array_elements(etat->'hauts_faits') h where h->>'id' in ('la_photo', 'trone')",
        )
        .fetch_one(&base)
        .await
        .unwrap();
        assert_eq!(tenus, 2 * photos, "tutoriel {tutoriel}, {points} points");
    }
    sqlx::query(
        "insert into classements_jour (jour, sorte, base_id, valeur)          select (now() at time zone 'utc')::date - 7, 'colons', id, 0 from bases",
    )
    .execute(&base)
    .await
    .unwrap();
    let colons = banc
        .appel(
            Method::GET,
            "/api/classements?sorte=colons&portee=teide",
            None,
            Some(&helia),
        )
        .await;
    assert_eq!(
        colons.corps["lignes"][0]["evolution"], 0,
        "{:?}",
        colons.corps
    );
    let mauvaise = banc
        .appel(
            Method::GET,
            "/api/classements?sorte=colons&portee=mars",
            None,
            Some(&helia),
        )
        .await;
    assert_eq!(mauvaise.statut, StatusCode::BAD_REQUEST);
    // D1529 : les records des épreuves de l’Ordre : rien avant d’en avoir réussi une.
    let records = || banc.appel(Method::GET, "/api/epreuves/records", None, Some(&helia));
    assert_eq!(records().await.corps, json!({}));
    sqlx::query("update bases set etat = etat || $1::jsonb")
        .bind(json!({ "epreuves": { "barre": { "montage": {}, "cycles": 40, "perte": 0.0, "cases": 12 } } }))
        .execute(&base)
        .await
        .unwrap();
    let records = records().await;
    assert_eq!(records.statut, StatusCode::OK, "{:?}", records.corps);
    assert_eq!(records.corps["barre"]["cycles"]["valeur"], 40.0);
    assert_eq!(records.corps["barre"]["cycles"]["moi"], true);
}

/// D684 : on choisit sa planète à l'inscription (Teide, Aliare ou Celean) ; sans choix, le serveur prend
/// celle qui a le moins de colons.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn on_s_installe_sur_aliare_ou_celean(base: PgPool) {
    let banc = banc(base);
    let lire = |cookie: String| {
        let banc = &banc;
        async move {
            banc.appel(Method::GET, "/api/base", None, Some(&cookie))
                .await
        }
    };
    // Une planète fermée est refusée.
    let refus = banc
        .poster(
            "/api/inscription",
            json!({ "email": "x@exemple.fr", "pseudo": "Xeno", "mot_de_passe": MDP, "planete": "thalys" }),
        )
        .await;
    assert_eq!(refus.statut, StatusCode::BAD_REQUEST);

    // Choisir Aliare : sa base, sa Métropole la plus éloignée pour commencer, son premier emplacement.
    let reponse = banc
        .poster(
            "/api/inscription",
            json!({ "email": "ilsa@exemple.fr", "pseudo": "Ilsa", "mot_de_passe": MDP, "planete": "aliare" }),
        )
        .await;
    assert_eq!(reponse.statut, StatusCode::OK);
    let jeton = banc.jeton_du_dernier_mail();
    let ilsa = banc
        .poster("/api/confirmation", json!({ "jeton": jeton }))
        .await
        .cookie
        .unwrap();
    let base_ilsa = lire(ilsa.clone()).await;
    assert_eq!(base_ilsa.corps["planete"], "aliare");
    assert_eq!(base_ilsa.corps["etat"]["planete"], "aliare");
    assert_eq!(base_ilsa.corps["etat"]["metropole"], "haute_rouille");
    let aliare = moteur::donnees::donnees_de("aliare");
    let premier = aliare
        .carte
        .emplacements
        .iter()
        .find(|e| e.ordre == 1)
        .unwrap();
    assert_eq!(base_ilsa.corps["etat"]["emplacement"], premier.lieu);

    // Sans choix : Teide et Aliare ont un colon, Celean aucun.
    let teide = banc.joueur_confirme("tom@exemple.fr", "Tom", MDP).await;
    assert_eq!(lire(teide).await.corps["planete"], "teide");
    let reponse = banc
        .poster(
            "/api/inscription",
            json!({ "email": "nora@exemple.fr", "pseudo": "Nora", "mot_de_passe": MDP }),
        )
        .await;
    assert_eq!(reponse.statut, StatusCode::OK);
    let jeton = banc.jeton_du_dernier_mail();
    let nora = banc
        .poster("/api/confirmation", json!({ "jeton": jeton }))
        .await
        .cookie
        .unwrap();
    assert_eq!(lire(nora).await.corps["planete"], "celean");
}

/// D685 : un colon d'Aliare raide un colon de Teide ; la prime mise sur sa tête revient en part à
/// celui de Teide qui lui rend la monnaie de sa pièce (D673).
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_raid_entre_planetes_pille_et_met_une_prime(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_FINI};
    use moteur::flottes::{Flotte, Saut, Vaisseau};
    use moteur::types::IdBatiment;

    let banc = banc(base.clone());
    garnir_les_tresors(&base).await;
    let tom = banc.joueur_confirme("tom@exemple.fr", "Tom", MDP).await;
    let reponse = banc
        .poster(
            "/api/inscription",
            json!({ "email": "ilsa@exemple.fr", "pseudo": "Ilsa", "mot_de_passe": MDP, "planete": "aliare" }),
        )
        .await;
    assert_eq!(reponse.statut, StatusCode::OK);
    let jeton = banc.jeton_du_dernier_mail();
    let ilsa = banc
        .poster("/api/confirmation", json!({ "jeton": jeton }))
        .await
        .cookie
        .unwrap();
    let lire = |cookie: String| {
        let banc = &banc;
        async move {
            banc.appel(Method::GET, "/api/base", None, Some(&cookie))
                .await
        }
    };
    lire(ilsa.clone()).await;
    lire(tom.clone()).await;

    // Une flotte de trois véhicules armés, en escale dans une Métropole de `planete`.
    let raiders = |ville: &str| {
        let d = moteur::donnees::donnees();
        let mut f = Flotte::vide([0.0, 0.0]);
        // D1129 : à sec, une flotte ne part pas.
        f.soute.insert("carburant".into(), 200.0);
        f.soute.insert("munitions_magique".into(), 100.0);
        for _ in 0..3 {
            let mut v = Vaisseau::d_usine(d, "buggy");
            v.equipements.push("veh_combat".into());
            v.contenus.insert(
                "veh_combat".into(),
                [("tourelle_magique_0".to_string(), 2.0)].into(),
            );
            f.vaisseaux.push(v);
        }
        f.saut = Some(Saut {
            ville: ville.into(),
            depart: 0,
            arrivee: 1,
            retour: false,
            alerte: false,
            risque_pct: 0.0,
            resolu: true,
            zone: None,
            raid: None,
            pillage: None,
            iris: false,
        });
        f
    };
    // Le grade Major (D687) : prise en main finie, deux machines au niveau 10 (≈ 1 760 points).
    fn major(e: &mut EtatBase) {
        e.tutoriel = TUTO_FINI;
        for id in [IdBatiment::Fusionneur, IdBatiment::Faconneuse] {
            e.batiments.get_mut(&id).unwrap().niveau = 10;
        }
    }
    let regler = |nom: &'static str, f: Box<dyn Fn(&mut EtatBase)>| {
        let base = base.clone();
        async move {
            let (id, texte): (uuid::Uuid, String) =
                sqlx::query_as("select id, etat::text from bases where nom = $1")
                    .bind(nom)
                    .fetch_one(&base)
                    .await
                    .unwrap();
            let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
            f(&mut etat);
            sqlx::query(
                "update bases set etat = $2::jsonb, cree_le = now() - interval '10 days' where id = $1",
            )
            .bind(id)
            .bind(serde_json::to_string(&etat).unwrap())
            .execute(&base)
            .await
            .unwrap();
        }
    };
    regler(
        "Avant-poste de Tom",
        Box::new(|e: &mut EtatBase| {
            major(e);
            e.degats_pct = 85.0;
            e.ajouter("ferrite", 2_000.0);
        }),
    )
    .await;
    let flotte = raiders("port_selene");
    regler(
        "Avant-poste d’Ilsa",
        Box::new(move |e: &mut EtatBase| {
            // D1869 : une Recrue raide aussi.
            e.tutoriel = TUTO_FINI;
            e.degats_pct = 85.0;
            e.ajouter("aliarium", 1_000.0);
            e.flottes = vec![flotte.clone()];
        }),
    )
    .await;

    // Ilsa ne raide pas une base de sa propre planète, ni une base inconnue.
    let inconnue = banc
        .appel(
            Method::POST,
            "/api/raid",
            Some(json!({ "flotte": 0, "base": "Avant-poste d’Ilsa" })),
            Some(&ilsa),
        )
        .await;
    assert_eq!(inconnue.statut, StatusCode::BAD_REQUEST);
    let colonies = banc
        .appel(Method::GET, "/api/colonies/teide", None, Some(&ilsa))
        .await;
    assert_eq!(colonies.corps["colonies"][0]["nom"], "Avant-poste de Tom");
    assert!(colonies.corps["colonies"][0].get("abri").is_none());
    let parti = banc
        .appel(
            Method::POST,
            "/api/raid",
            Some(json!({ "flotte": 0, "base": "Avant-poste de Tom" })),
            Some(&ilsa),
        )
        .await;
    assert_eq!(parti.statut, StatusCode::OK, "{:?}", parti.corps);
    assert_eq!(
        parti.corps["etat"]["flottes"][0]["saut"]["raid"]["nom"],
        "Avant-poste de Tom"
    );
    // En route, elle devient Major : elle aura son drapeau de la semaine (D699).
    regler("Avant-poste d’Ilsa", Box::new(major)).await;
    // D1748 : elle l'a déjà pillé deux fois, il y a longtemps.
    sqlx::query(
        "insert into raids (attaquant, flotte, cible, depart, arrivee, resolu, pille_kg) \
         select attaquant, 0, cible, n, n, true, 5 from raids, generate_series(1, 2) n",
    )
    .execute(&base)
    .await
    .unwrap();
    // D826 : plus d'alerte au départ du raid (D808, D809 retirées).
    let prevenu = lire(tom.clone()).await;
    assert!(!prevenu.corps["etat"]["journal"]
        .as_array()
        .unwrap()
        .iter()
        .any(|m| m["quoi"]["type"] == "alerte_superviseur"));
    // On avance l'arrivée : le raid se joue quand Tom ouvre le jeu.
    sqlx::query("update raids set arrivee = depart")
        .execute(&base)
        .await
        .unwrap();
    let apres = lire(tom.clone()).await;
    let combat = apres.corps["etat"]["combats"]
        .as_array()
        .unwrap()
        .iter()
        .rev()
        .find(|c| c.get("raid").is_some())
        .cloned()
        .expect("le raid est au rapport de Tom");
    assert_eq!(combat["raid"]["attaquant"], "Avant-poste d’Ilsa");
    assert!(combat["raid"]["base_apres_pct"].as_f64().unwrap() < 15.0);
    let ferrite = apres.corps["etat"]["entrepot"]["ferrite"]
        .as_f64()
        .unwrap_or(0.0);
    assert!(ferrite < 2_000.0, "Tom a été pillé : {ferrite}");
    assert!(ferrite >= 2_000.0 * 0.75 - 1e-6, "au plus 25 % : {ferrite}");
    // D826 : le raid a eu lieu : PNN l'annonce à toute la planète de Tom.
    let frequence = banc
        .appel(Method::GET, "/api/tchat", None, Some(&tom))
        .await;
    assert_eq!(frequence.statut, StatusCode::OK, "{:?}", frequence.corps);
    assert!(frequence.corps.get("alertes").is_none());
    let pnn = &frequence.corps["nouvelles"][0];
    assert_eq!(pnn["genre"], "raid");
    assert_eq!(pnn["pillard"], "Avant-poste d’Ilsa");
    assert_eq!(pnn["origine"], "aliare");
    assert_eq!(pnn["cible"], "Avant-poste de Tom");

    // Ilsa revient en escale, la soute pleine ; Tom voit sa tête mise à prix.
    // D1135 : chargée de son pillage, elle rentre d'abord à son escale, au pas de la charge (interceptable en route).
    let ilsa_apres = lire(ilsa.clone()).await;
    let f0 = &ilsa_apres.corps["etat"]["flottes"][0];
    assert_eq!(f0["saut"]["raid"]["charge"], true, "{f0:?}");
    // D1748 : La clé sous le pot, au troisième pillage ; Tom, pillé, ne l'a pas.
    assert!(a_le_badge(&ilsa_apres.corps, "cle_sous_le_pot"));
    assert!(!a_le_badge(&apres.corps, "cle_sous_le_pot"));
    sqlx::query("update raids set arrivee = depart where retour and not resolu")
        .execute(&base)
        .await
        .unwrap();
    let ilsa_apres = lire(ilsa.clone()).await;
    let f0 = &ilsa_apres.corps["etat"]["flottes"][0];
    assert!(f0["saut"].get("raid").is_none(), "{f0:?}");
    assert!(f0["soute"]["ferrite"].as_f64().unwrap() > 0.0);
    let pillards = banc
        .appel(Method::GET, "/api/pillards", None, Some(&tom))
        .await;
    assert_eq!(pillards.corps["pillards"][0]["nom"], "Avant-poste d’Ilsa");
    assert_eq!(pillards.corps["pillards"][0]["planete"], "aliare");
    assert!(pillards.corps["pillards"][0]["prime_tx"].as_f64().unwrap() > 0.0);
    // D1452 : Tom est tombé, sa base est sécurisée. Cet abri et la fenêtre du train passés, la carte dit à Ilsa qu'elle
    // doit attendre avant d'y revenir, et jusqu'à quand.
    for (pas, attendu) in [(0_i64, "securisee"), (-600, "recente"), (600, "securisee")] {
        sqlx::query(
            "update trains set debut = debut + $1, securisee_jusqu = securisee_jusqu + 100 * $1",
        )
        .bind(pas)
        .execute(&base)
        .await
        .unwrap();
        let colonies = banc
            .appel(Method::GET, "/api/colonies/teide", None, Some(&ilsa))
            .await;
        let tom_vu = &colonies.corps["colonies"][0];
        assert_eq!(tom_vu["abri"], attendu, "{tom_vu:?}");
        assert!(tom_vu["jusqu_a"].is_i64());
    }

    // D1430 : la base d'un colon absent depuis D1328 garde sa Tour de drones ; la page EDG s'ouvre quand même.
    sqlx::query(
        "update bases set etat = jsonb_set(jsonb_set(etat, '{version}', '18'), '{batiments,tour_drones}', etat->'batiments'->'quai') where nom like '%Ilsa'",
    )
    .execute(&base)
    .await
    .unwrap();
    // D699 : le raid a pris le drapeau de Tom ; il voyage dans la soute d'Ilsa jusqu'à sa base.
    let effort = banc
        .appel(Method::GET, "/api/effort", None, Some(&tom))
        .await;
    assert_eq!(effort.statut, StatusCode::OK, "{:?}", effort.corps);
    assert_eq!(effort.corps["a_le_grade"], true);
    assert_eq!(effort.corps["mon_drapeau"]["chez"], "Avant-poste d’Ilsa");
    assert_eq!(effort.corps["mon_drapeau"]["a_moi"], false);
    assert_eq!(effort.corps["mon_drapeau"]["flotte"], 0);
    assert_eq!(effort.corps["transit"][0]["colon"], "Avant-poste de Tom");
    assert_eq!(effort.corps["transit"][0]["porteur"], "Avant-poste d’Ilsa");
    let camps = effort.corps["camps"].as_array().unwrap();
    assert_eq!(camps[0]["planete"], "teide");
    assert_eq!(camps[0]["drapeaux"], 0);
    assert_eq!(camps[1]["planete"], "aliare");
    assert_eq!(camps[1]["drapeaux"], 1);
    let journal = ilsa_apres.corps["etat"]["journal"].as_array().unwrap();
    assert!(
        journal
            .iter()
            .any(|m| m["quoi"]["type"] == "drapeau_pris"
                && m["quoi"]["colon"] == "Avant-poste de Tom")
    );

    // Tom lui rend la monnaie de sa pièce : une part de la prime.
    regler(
        "Avant-poste d’Ilsa",
        Box::new(|e: &mut EtatBase| moteur::tiki::recevoir(e, "chaton", "Avant-poste de Tom", 1)),
    )
    .await;
    let flotte = raiders("cendrelune");
    regler(
        "Avant-poste de Tom",
        Box::new(move |e: &mut EtatBase| e.flottes = vec![flotte.clone()]),
    )
    .await;
    let colonies = banc
        .appel(Method::GET, "/api/colonies/aliare", None, Some(&tom))
        .await;
    assert!(colonies.corps["colonies"][0]["prime_tx"].as_f64().unwrap() > 0.0);
    let tx_avant = lire(tom.clone()).await.corps["etat"]["tx"]
        .as_i64()
        .unwrap();
    let parti = banc
        .appel(
            Method::POST,
            "/api/raid",
            Some(json!({ "flotte": 0, "base": "Avant-poste d’Ilsa" })),
            Some(&tom),
        )
        .await;
    assert_eq!(parti.statut, StatusCode::OK, "{:?}", parti.corps);
    sqlx::query("update raids set arrivee = depart")
        .execute(&base)
        .await
        .unwrap();
    let tom_apres = lire(tom.clone()).await;
    // D1749 : Tom répond dans la journée à celle qui l'a pillé, et à qui il avait offert un chaton.
    assert!(a_le_badge(&tom_apres.corps, "reponse_courte"));
    assert!(a_le_badge(&tom_apres.corps, "faux_ami"));
    assert!(!a_le_badge(&ilsa_apres.corps, "reponse_courte"));
    assert!(!a_le_badge(&ilsa_apres.corps, "faux_ami"));
    let tx_apres = tom_apres.corps["etat"]["tx"].as_i64().unwrap();
    assert!(
        tx_apres > tx_avant,
        "prime touchée : {tx_avant} → {tx_apres}"
    );
    let pillards = banc
        .appel(Method::GET, "/api/pillards", None, Some(&tom))
        .await;
    assert_eq!(pillards.corps["pillards"].as_array().unwrap().len(), 0);
}

/// D688 : un colon d'Aliare part raider Tom ; Tom le voit venir, lui coupe la route avec sa flotte
/// et touche la prime qui était sur sa tête. D751, D858 : Ilsa a déjà volé 3 fois sans être arrêtée, la
/// Prime Support est votée sur Teide : le Trésor paie 150 TX de plus à Tom.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_pillard_intercepte_en_route_rapporte_sa_prime(base: PgPool) {
    vider_les_tresors(&base).await;
    use moteur::etat::{EtatBase, TUTO_FINI};
    use moteur::flottes::{Flotte, Saut, Vaisseau};
    use moteur::types::IdBatiment;

    let banc = banc(base.clone());
    let tom = banc.joueur_confirme("tom@exemple.fr", "Tom", MDP).await;
    let reponse = banc
        .poster(
            "/api/inscription",
            json!({ "email": "ilsa@exemple.fr", "pseudo": "Ilsa", "mot_de_passe": MDP, "planete": "aliare" }),
        )
        .await;
    assert_eq!(reponse.statut, StatusCode::OK);
    let jeton = banc.jeton_du_dernier_mail();
    let ilsa = banc
        .poster("/api/confirmation", json!({ "jeton": jeton }))
        .await
        .cookie
        .unwrap();
    let lire = |cookie: String| {
        let banc = &banc;
        async move {
            banc.appel(Method::GET, "/api/base", None, Some(&cookie))
                .await
        }
    };
    lire(ilsa.clone()).await;
    lire(tom.clone()).await;

    /// Un Buggy complet, armé de `tourelles` tourelles.
    fn buggy(tourelles: f64) -> Vaisseau {
        let d = moteur::donnees::donnees();
        let mut v = Vaisseau::d_usine(d, "buggy");
        for (e, objet, n) in [
            ("veh_poste", "ia_bord", 1.0),
            ("veh_generateur", "cellule_energie", 3.0),
            ("veh_moteur", "moteur_m4", 1.0),
            ("veh_combat", "tourelle_magique_0", tourelles),
        ] {
            if !v.equipements.iter().any(|x| x == e) {
                v.equipements.push(e.into());
            }
            v.contenus.insert(e.into(), [(objet.to_string(), n)].into());
        }
        v
    }
    fn major(e: &mut EtatBase) {
        e.tutoriel = TUTO_FINI;
        for id in [IdBatiment::Fusionneur, IdBatiment::Faconneuse] {
            e.batiments.get_mut(&id).unwrap().niveau = 10;
        }
    }
    let regler = |nom: &'static str, f: Box<dyn Fn(&mut EtatBase)>| {
        let base = base.clone();
        async move {
            let (id, texte): (uuid::Uuid, String) =
                sqlx::query_as("select id, etat::text from bases where nom = $1")
                    .bind(nom)
                    .fetch_one(&base)
                    .await
                    .unwrap();
            let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
            f(&mut etat);
            sqlx::query("update bases set etat = $2::jsonb where id = $1")
                .bind(id)
                .bind(serde_json::to_string(&etat).unwrap())
                .execute(&base)
                .await
                .unwrap();
        }
    };
    // Tom : Major, une flotte de trois Buggy bien armés garée chez lui.
    regler(
        "Avant-poste de Tom",
        Box::new(|e: &mut EtatBase| {
            major(e);
            let chez_lui = e.position(moteur::donnees::donnees());
            let mut f = Flotte::vide(chez_lui);
            // D1129 : à sec, une flotte ne part pas.
            f.soute.insert("carburant".into(), 200.0);
            f.soute.insert("munitions_magique".into(), 100.0);
            for _ in 0..3 {
                f.vaisseaux.push(buggy(3.0));
            }
            e.flottes = vec![f];
        }),
    )
    .await;
    // Ilsa : Major, un Buggy peu armé en escale à Port-Sélène (Teide).
    regler(
        "Avant-poste d’Ilsa",
        Box::new(|e: &mut EtatBase| {
            major(e);
            let mut f = Flotte::vide([0.0, 0.0]);
            // D1129 : à sec, une flotte ne part pas.
            f.soute.insert("carburant".into(), 200.0);
            f.soute.insert("munitions_magique".into(), 100.0);
            f.vaisseaux.push(buggy(1.0));
            f.saut = Some(Saut {
                ville: "port_selene".into(),
                depart: 0,
                arrivee: 1,
                retour: false,
                alerte: false,
                risque_pct: 0.0,
                resolu: true,
                zone: None,
                raid: None,
                pillage: None,
                iris: false,
            });
            e.flottes = vec![f];
        }),
    )
    .await;
    // Ilsa a déjà pillé Teide trois fois : trois primes sont sur sa tête, elle est « en série ».
    for prime in [200.0_f64, 200.0, 100.0] {
        sqlx::query(
            "insert into primes (pillard, planete, prime_tx, pose) \
             select compte_id, 'teide', $2, extract(epoch from now())::bigint from bases where nom = $1",
        )
        .bind("Avant-poste d’Ilsa")
        .bind(prime)
        .execute(&base)
        .await
        .unwrap();
    }
    // La Prime Support est votée sur Teide (150 TX), et le Trésor a de quoi payer.
    sqlx::query(
        "insert into parlement_lois (planete, loi, choix, session) values ('teide', 'prime_support', 1, 0)",
    )
    .execute(&base)
    .await
    .unwrap();
    sqlx::query("insert into tresor (planete, tx) values ('teide', 1000)")
        .execute(&base)
        .await
        .unwrap();

    let parti = banc
        .appel(
            Method::POST,
            "/api/raid",
            Some(json!({ "flotte": 0, "base": "Avant-poste de Tom" })),
            Some(&ilsa),
        )
        .await;
    assert_eq!(parti.statut, StatusCode::OK, "{:?}", parti.corps);

    // Le sonar de Teide la repère (D826 : elle part de sa Métropole, dans le rayon d'un Superviseur),
    // sauf pendant un Blackout (D811, selon l'heure réelle) ; Ilsa, elle, ne voit pas ses propres
    // raids comme menace.
    let menaces = banc
        .appel(Method::GET, "/api/menaces", None, Some(&tom))
        .await;
    // La chance de repérage forcée des tests passe outre le Blackout (D1107) : la menace se voit toujours.
    let aveugles = false;
    let raid: i64 = sqlx::query_scalar("select id from raids order by id desc limit 1")
        .fetch_one(&base)
        .await
        .unwrap();
    if aveugles {
        assert_eq!(menaces.corps["menaces"].as_array().unwrap().len(), 0);
    } else {
        let m = &menaces.corps["menaces"][0];
        assert_eq!(m["pillard"], "Avant-poste d’Ilsa");
        assert_eq!(m["mienne"], true);
        assert!(m["prime_tx"].as_f64().unwrap() > 400.0);
        assert_eq!(m["id"].as_i64().unwrap(), raid);
    }
    let rien = banc
        .appel(Method::GET, "/api/menaces", None, Some(&ilsa))
        .await;
    assert_eq!(rien.corps["menaces"].as_array().unwrap().len(), 0);
    // Ilsa ne s'intercepte pas elle-même.
    let refus = banc
        .appel(
            Method::POST,
            "/api/intercepter",
            Some(json!({ "raid": raid, "flotte": 0 })),
            Some(&ilsa),
        )
        .await;
    assert_eq!(refus.statut, StatusCode::BAD_REQUEST);

    let tx_avant = lire(tom.clone()).await.corps["etat"]["tx"]
        .as_i64()
        .unwrap();
    let parti = banc
        .appel(
            Method::POST,
            "/api/intercepter",
            Some(json!({ "raid": raid, "flotte": 0 })),
            Some(&tom),
        )
        .await;
    assert_eq!(parti.statut, StatusCode::OK, "{:?}", parti.corps);
    let poursuite = &parti.corps["etat"]["flottes"][0]["poursuite"];
    assert_eq!(poursuite["pillard"], "Avant-poste d’Ilsa");
    let menaces = banc
        .appel(Method::GET, "/api/menaces", None, Some(&tom))
        .await;
    assert_eq!(menaces.corps["menaces"][0]["poursuivants"], json!([0]));

    // On avance la rencontre : elle se joue quand Tom ouvre le jeu, avant le raid.
    sqlx::query("update interceptions set rencontre = (select depart from raids where id = $1)")
        .bind(raid)
        .execute(&base)
        .await
        .unwrap();
    let apres = lire(tom.clone()).await;
    let combat = apres.corps["etat"]["combats"]
        .as_array()
        .unwrap()
        .iter()
        .rev()
        .find(|c| c.get("interception").is_some())
        .cloned()
        .expect("l'interception est au rapport de Tom");
    assert_eq!(combat["interception"]["pillard"], "Avant-poste d’Ilsa");
    assert_eq!(combat["interception"]["cible"], "Avant-poste de Tom");
    let prime = combat["interception"]["prime_tx"].as_i64().unwrap();
    assert!(prime > 400, "toute la prime : {prime}");
    let tx_apres = apres.corps["etat"]["tx"].as_i64().unwrap();
    assert!(
        tx_apres >= tx_avant + prime + 150,
        "{tx_avant} → {tx_apres}"
    );
    // D858 : la Prime Support, payée par le Trésor de Teide, au journal de Tom.
    let tresor: i64 = sqlx::query_scalar("select tx from tresor where planete = 'teide'")
        .fetch_one(&base)
        .await
        .unwrap();
    // D2034 : il paie aussi la prime de l'avis de recherche, à la prochaine action de Tom.
    assert_eq!(tresor, 850);
    assert!(apres.corps["etat"]["journal"]
        .as_array()
        .unwrap()
        .iter()
        .any(|m| m["quoi"]["type"] == "aide_publique" && m["quoi"]["tx"] == 150));
    assert!(apres.corps["etat"]["flottes"][0].get("poursuite").is_none());
    // L'avis est levé ; Ilsa a son rapport, sa flotte blessée.
    let pillards = banc
        .appel(Method::GET, "/api/pillards", None, Some(&tom))
        .await;
    assert_eq!(pillards.corps["pillards"].as_array().unwrap().len(), 0);
    let ilsa_apres = lire(ilsa.clone()).await;
    let f0 = &ilsa_apres.corps["etat"]["flottes"][0];
    assert!(f0["vaisseaux"][0]["degats_pct"].as_f64().unwrap() > 0.0);
    assert!(ilsa_apres.corps["etat"]["combats"]
        .as_array()
        .unwrap()
        .iter()
        .any(|c| c.get("interception").is_some()));

    // Le raid arrive ensuite (s'il reste quelque chose de la flotte) : il ne se joue qu'une fois.
    sqlx::query("update raids set arrivee = depart")
        .execute(&base)
        .await
        .unwrap();
    lire(tom.clone()).await;
    let restants: i64 = sqlx::query_scalar("select count(*) from raids where not resolu")
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!(restants, 0);
}

/// D689 : Tom envoie sa flotte couvrir Vera, sa voisine de Teide ; un colon d'Aliare raide Vera et
/// tombe sur la flotte de Tom, qui défend sa base.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn une_flotte_en_couverture_defend_la_voisine(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_FINI};
    use moteur::flottes::{Flotte, Saut, Vaisseau};
    use moteur::types::IdBatiment;

    let banc = banc(base.clone());
    let tom = banc.joueur_confirme("tom@exemple.fr", "Tom", MDP).await;
    let mut cookies = Vec::new();
    for (email, pseudo, planete) in [
        ("vera@exemple.fr", "Vera", "teide"),
        ("ilsa@exemple.fr", "Ilsa", "aliare"),
    ] {
        let reponse = banc
            .poster(
                "/api/inscription",
                json!({ "email": email, "pseudo": pseudo, "mot_de_passe": MDP, "planete": planete }),
            )
            .await;
        assert_eq!(reponse.statut, StatusCode::OK);
        let jeton = banc.jeton_du_dernier_mail();
        cookies.push(
            banc.poster("/api/confirmation", json!({ "jeton": jeton }))
                .await
                .cookie
                .unwrap(),
        );
    }
    let (vera, ilsa) = (cookies[0].clone(), cookies[1].clone());
    let lire = |cookie: String| {
        let banc = &banc;
        async move {
            banc.appel(Method::GET, "/api/base", None, Some(&cookie))
                .await
        }
    };
    for c in [&tom, &vera, &ilsa] {
        lire(c.clone()).await;
    }

    fn buggy(tourelles: f64) -> Vaisseau {
        let d = moteur::donnees::donnees();
        let mut v = Vaisseau::d_usine(d, "buggy");
        for (e, objet, n) in [
            ("veh_poste", "ia_bord", 1.0),
            ("veh_generateur", "cellule_energie", 3.0),
            ("veh_moteur", "moteur_m4", 1.0),
            ("veh_combat", "tourelle_magique_0", tourelles),
        ] {
            if !v.equipements.iter().any(|x| x == e) {
                v.equipements.push(e.into());
            }
            v.contenus.insert(e.into(), [(objet.to_string(), n)].into());
        }
        v
    }
    fn major(e: &mut EtatBase) {
        e.tutoriel = TUTO_FINI;
        for id in [IdBatiment::Fusionneur, IdBatiment::Faconneuse] {
            e.batiments.get_mut(&id).unwrap().niveau = 10;
        }
    }
    let regler = |nom: &'static str, f: Box<dyn Fn(&mut EtatBase)>| {
        let base = base.clone();
        async move {
            let (id, texte): (uuid::Uuid, String) =
                sqlx::query_as("select id, etat::text from bases where nom = $1")
                    .bind(nom)
                    .fetch_one(&base)
                    .await
                    .unwrap();
            let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
            f(&mut etat);
            sqlx::query("update bases set etat = $2::jsonb where id = $1")
                .bind(id)
                .bind(serde_json::to_string(&etat).unwrap())
                .execute(&base)
                .await
                .unwrap();
        }
    };
    regler(
        "Avant-poste de Tom",
        Box::new(|e: &mut EtatBase| {
            major(e);
            let chez_lui = e.position(moteur::donnees::donnees());
            let mut f = Flotte::vide(chez_lui);
            // D1129 : à sec, une flotte ne part pas.
            f.soute.insert("carburant".into(), 800.0);
            f.soute.insert("munitions_magique".into(), 100.0);
            for _ in 0..3 {
                f.vaisseaux.push(buggy(3.0));
            }
            e.flottes = vec![f];
        }),
    )
    .await;
    regler(
        "Avant-poste de Vera",
        Box::new(|e: &mut EtatBase| {
            major(e);
            e.flottes.clear();
        }),
    )
    .await;
    regler(
        "Avant-poste d’Ilsa",
        Box::new(|e: &mut EtatBase| {
            major(e);
            let mut f = Flotte::vide([0.0, 0.0]);
            // D1129 : à sec, une flotte ne part pas.
            f.soute.insert("carburant".into(), 200.0);
            f.soute.insert("munitions_magique".into(), 100.0);
            f.vaisseaux.push(buggy(1.0));
            f.saut = Some(Saut {
                ville: "port_selene".into(),
                depart: 0,
                arrivee: 1,
                retour: false,
                alerte: false,
                risque_pct: 0.0,
                resolu: true,
                zone: None,
                raid: None,
                pillage: None,
                iris: false,
            });
            e.flottes = vec![f];
        }),
    )
    .await;

    // On ne couvre ni sa propre base, ni une base d'une autre planète.
    for (cookie, cible) in [(&tom, "Avant-poste de Tom"), (&ilsa, "Avant-poste de Vera")] {
        let refus = banc
            .appel(
                Method::POST,
                "/api/couvrir",
                Some(json!({ "flotte": 0, "base": cible })),
                Some(cookie),
            )
            .await;
        assert_eq!(refus.statut, StatusCode::BAD_REQUEST, "{cible}");
    }
    let parti = banc
        .appel(
            Method::POST,
            "/api/couvrir",
            Some(json!({ "flotte": 0, "base": "Avant-poste de Vera" })),
            Some(&tom),
        )
        .await;
    assert_eq!(parti.statut, StatusCode::OK, "{:?}", parti.corps);
    let couverture = &parti.corps["etat"]["flottes"][0]["couverture"];
    assert_eq!(couverture["nom"], "Avant-poste de Vera");
    // On l'amène tout de suite chez Vera.
    regler(
        "Avant-poste de Tom",
        Box::new(|e: &mut EtatBase| {
            let f = &mut e.flottes[0];
            f.position = f.couverture.as_ref().unwrap().point;
            f.trajet = None;
        }),
    )
    .await;

    let raid = banc
        .appel(
            Method::POST,
            "/api/raid",
            Some(json!({ "flotte": 0, "base": "Avant-poste de Vera" })),
            Some(&ilsa),
        )
        .await;
    assert_eq!(raid.statut, StatusCode::OK, "{:?}", raid.corps);
    sqlx::query("update raids set arrivee = depart")
        .execute(&base)
        .await
        .unwrap();
    // Tom ouvre le jeu : il couvre Vera, le raid se joue.
    let apres = lire(tom.clone()).await;
    let journal = apres.corps["etat"]["journal"].as_array().unwrap();
    let defendu = journal
        .iter()
        .rev()
        .find(|m| m["quoi"]["type"] == "couverture_combat")
        .expect("Tom apprend que sa flotte a défendu Vera");
    assert_eq!(defendu["quoi"]["base"], "Avant-poste de Vera");
    assert_eq!(defendu["quoi"]["attaquant"], "Avant-poste d’Ilsa");
    let chez_vera = lire(vera.clone()).await;
    let combat = chez_vera.corps["etat"]["combats"]
        .as_array()
        .unwrap()
        .iter()
        .rev()
        .find(|c| c.get("raid").is_some())
        .cloned()
        .expect("le raid est au rapport de Vera");
    let renforts = combat["raid"]["renforts"].as_array().unwrap();
    assert_eq!(renforts.len(), 1);
    assert_eq!(renforts[0]["base"], "Avant-poste de Tom");
    assert_eq!(renforts[0]["vaisseaux"].as_array().unwrap().len(), 3);
    let restants: i64 = sqlx::query_scalar("select count(*) from raids where not resolu")
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!(restants, 0);
    // D1122 : Tom envoie sa flotte en soutien du premier bastion de Teide ; une structure inconnue est refusée.
    let refus = banc
        .appel(
            Method::POST,
            "/api/soutenir",
            Some(json!({ "flotte": 0, "structure": "bastion:999" })),
            Some(&tom),
        )
        .await;
    assert_eq!(refus.statut, StatusCode::BAD_REQUEST);
    let soutien = banc
        .appel(
            Method::POST,
            "/api/soutenir",
            Some(json!({ "flotte": 0, "structure": "bastion:0" })),
            Some(&tom),
        )
        .await;
    assert_eq!(soutien.statut, StatusCode::OK, "{:?}", soutien.corps);
    let couverture = &soutien.corps["etat"]["flottes"][0]["couverture"];
    assert_eq!(couverture["structure"], true);
    assert_eq!(couverture["base"], "bastion:0");
    let lignes: i64 =
        sqlx::query_scalar("select count(*) from soutiens where structure = 'bastion:0'")
            .fetch_one(&base)
            .await
            .unwrap();
    assert_eq!(lignes, 1);
}

/// D693 : Ilsa raide Tom, Tom lui coupe la route ; Ilsa fait demi-tour à temps et le sème.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn le_pillard_fait_demi_tour_et_seme_son_poursuivant(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_FINI};
    use moteur::flottes::{Flotte, Saut, Vaisseau};
    use moteur::types::IdBatiment;

    let banc = banc(base.clone());
    let tom = banc.joueur_confirme("tom@exemple.fr", "Tom", MDP).await;
    let reponse = banc
        .poster(
            "/api/inscription",
            json!({ "email": "ilsa@exemple.fr", "pseudo": "Ilsa", "mot_de_passe": MDP, "planete": "aliare" }),
        )
        .await;
    assert_eq!(reponse.statut, StatusCode::OK);
    let jeton = banc.jeton_du_dernier_mail();
    let ilsa = banc
        .poster("/api/confirmation", json!({ "jeton": jeton }))
        .await
        .cookie
        .unwrap();
    let lire = |cookie: String| {
        let banc = &banc;
        async move {
            banc.appel(Method::GET, "/api/base", None, Some(&cookie))
                .await
        }
    };
    lire(ilsa.clone()).await;
    lire(tom.clone()).await;

    fn buggy(tourelles: f64) -> Vaisseau {
        let d = moteur::donnees::donnees();
        let mut v = Vaisseau::d_usine(d, "buggy");
        for (e, objet, n) in [
            ("veh_poste", "ia_bord", 1.0),
            ("veh_generateur", "cellule_energie", 3.0),
            ("veh_moteur", "moteur_m4", 1.0),
            ("veh_combat", "tourelle_magique_0", tourelles),
        ] {
            if !v.equipements.iter().any(|x| x == e) {
                v.equipements.push(e.into());
            }
            v.contenus.insert(e.into(), [(objet.to_string(), n)].into());
        }
        v
    }
    fn major(e: &mut EtatBase) {
        e.tutoriel = TUTO_FINI;
        for id in [IdBatiment::Fusionneur, IdBatiment::Faconneuse] {
            e.batiments.get_mut(&id).unwrap().niveau = 10;
        }
    }
    let regler = |nom: &'static str, f: Box<dyn Fn(&mut EtatBase)>| {
        let base = base.clone();
        async move {
            let (id, texte): (uuid::Uuid, String) =
                sqlx::query_as("select id, etat::text from bases where nom = $1")
                    .bind(nom)
                    .fetch_one(&base)
                    .await
                    .unwrap();
            let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
            f(&mut etat);
            sqlx::query("update bases set etat = $2::jsonb where id = $1")
                .bind(id)
                .bind(serde_json::to_string(&etat).unwrap())
                .execute(&base)
                .await
                .unwrap();
        }
    };
    regler(
        "Avant-poste de Tom",
        Box::new(|e: &mut EtatBase| {
            major(e);
            let chez_lui = e.position(moteur::donnees::donnees());
            let mut f = Flotte::vide(chez_lui);
            // D1129 : à sec, une flotte ne part pas.
            f.soute.insert("carburant".into(), 200.0);
            f.soute.insert("munitions_magique".into(), 100.0);
            for _ in 0..3 {
                f.vaisseaux.push(buggy(3.0));
            }
            e.flottes = vec![f];
        }),
    )
    .await;
    regler(
        "Avant-poste d’Ilsa",
        Box::new(|e: &mut EtatBase| {
            major(e);
            let mut f = Flotte::vide([0.0, 0.0]);
            // D1129 : à sec, une flotte ne part pas.
            f.soute.insert("carburant".into(), 200.0);
            f.soute.insert("munitions_magique".into(), 100.0);
            let mut radar = buggy(1.0);
            radar.equipements.push(moteur::flottes::RADAR.into());
            radar.contenus.insert(
                moteur::flottes::RADAR.into(),
                [(moteur::flottes::OBJET_RADAR.to_string(), 1.0)].into(),
            );
            f.vaisseaux.push(radar);
            f.saut = Some(Saut {
                ville: "port_selene".into(),
                depart: 0,
                arrivee: 1,
                retour: false,
                alerte: false,
                risque_pct: 0.0,
                resolu: true,
                zone: None,
                raid: None,
                pillage: None,
                iris: false,
            });
            e.flottes = vec![f];
        }),
    )
    .await;

    let parti = banc
        .appel(
            Method::POST,
            "/api/raid",
            Some(json!({ "flotte": 0, "base": "Avant-poste de Tom" })),
            Some(&ilsa),
        )
        .await;
    assert_eq!(parti.statut, StatusCode::OK, "{:?}", parti.corps);
    let raid: i64 = sqlx::query_scalar("select id from raids")
        .fetch_one(&base)
        .await
        .unwrap();
    let chasse = banc
        .appel(
            Method::POST,
            "/api/intercepter",
            Some(json!({ "raid": raid, "flotte": 0 })),
            Some(&tom),
        )
        .await;
    assert_eq!(chasse.statut, StatusCode::OK, "{:?}", chasse.corps);
    assert!(chasse.corps["etat"]["flottes"][0]["poursuite"].is_object());
    // D692 : le radar de bord d'Ilsa la prévient.
    let prevenue = lire(ilsa.clone()).await;
    assert!(prevenue.corps["etat"]["journal"]
        .as_array()
        .unwrap()
        .iter()
        .any(|m| m["quoi"]["type"] == "poursuivie"));
    // Tom ne fait pas demi-tour : il n'a pas de raid.
    let refus = banc
        .appel(
            Method::POST,
            "/api/demi-tour",
            Some(json!({ "flotte": 0 })),
            Some(&tom),
        )
        .await;
    assert_eq!(refus.statut, StatusCode::UNPROCESSABLE_ENTITY);
    // Ilsa fait demi-tour tout de suite : elle est rentrée bien avant que Tom n'arrive au point de
    // rencontre, il est semé (D693).
    let rentre = banc
        .appel(
            Method::POST,
            "/api/demi-tour",
            Some(json!({ "flotte": 0 })),
            Some(&ilsa),
        )
        .await;
    assert_eq!(rentre.statut, StatusCode::OK, "{:?}", rentre.corps);
    // Partie à l'instant, elle est déjà rentrée (le retour prend le temps déjà roulé).
    assert!(rentre.corps["etat"]["journal"]
        .as_array()
        .unwrap()
        .iter()
        .any(|m| m["quoi"]["type"] == "demi_tour"));
    let ouvertes: i64 = sqlx::query_scalar("select count(*) from interceptions where not resolu")
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!(ouvertes, 0, "Tom est semé");
    let chez_tom = lire(tom.clone()).await;
    assert!(chez_tom.corps["etat"]["flottes"][0]
        .get("poursuite")
        .is_none());
    assert!(chez_tom.corps["etat"]["journal"]
        .as_array()
        .unwrap()
        .iter()
        .any(|m| m["quoi"]["type"] == "pillard_echappe"));
    // On ne l'intercepte plus : elle rentre.
    let trop_tard = banc
        .appel(
            Method::POST,
            "/api/intercepter",
            Some(json!({ "raid": raid, "flotte": 0 })),
            Some(&tom),
        )
        .await;
    assert_eq!(trop_tard.statut, StatusCode::UNPROCESSABLE_ENTITY);
    // De retour à son escale : pas de raid, pas de combat, plus de raid en cours.
    sqlx::query("update raids set arrivee = depart")
        .execute(&base)
        .await
        .unwrap();
    let apres = lire(ilsa.clone()).await;
    let f0 = &apres.corps["etat"]["flottes"][0];
    assert!(f0["saut"].get("raid").is_none(), "{f0:?}");
    assert!(apres.corps["etat"]["combats"]
        .as_array()
        .unwrap()
        .iter()
        .all(|c| c.get("raid").is_none()));
    let restants: i64 = sqlx::query_scalar("select count(*) from raids where not resolu")
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!(restants, 0);
}

/// D806 : le tchat de la planète ; un message nettoyé, une pause entre deux (pas de sourdine : tout passe par les votes).
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn les_reglages_suivent_le_compte(base: PgPool) {
    let banc = banc(base.clone());
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let vera = banc.joueur_confirme("vera@exemple.fr", "Vera", MDP).await;
    let lire = |cookie: String| {
        let banc = &banc;
        async move {
            banc.appel(Method::GET, "/api/reglages", None, Some(&cookie))
                .await
                .corps
        }
    };
    assert!(lire(helia.clone()).await.is_null());
    let mut voulu = json!({ "texte": 120, "conseils": false, "musique": 0.2, "effets": 0.8,
        "favoris": [{ "chemin": "/b/quai", "nom": "Quai" }], "tus": ["Vera"], "rapports_lus": [1797865575] });
    let garde = banc
        .appel(
            Method::POST,
            "/api/reglages",
            Some(voulu.clone()),
            Some(&helia),
        )
        .await;
    assert_eq!(garde.statut, StatusCode::OK, "{:?}", garde.corps);
    assert_eq!(lire(helia.clone()).await, voulu);
    assert!(lire(vera).await.is_null(), "chacun les siens");
    voulu["texte"] = json!(400);
    let refus = banc
        .appel(Method::POST, "/api/reglages", Some(voulu), Some(&helia))
        .await;
    assert_ne!(refus.statut, StatusCode::OK);
    let anonyme = banc.appel(Method::GET, "/api/reglages", None, None).await;
    assert_eq!(anonyme.statut, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn le_tchat_de_la_planete(base: PgPool) {
    let banc = banc(base.clone());
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let vera = banc.joueur_confirme("vera@exemple.fr", "Vera", MDP).await;
    for joueur in [&helia, &vera] {
        let lue = banc
            .appel(Method::GET, "/api/base", None, Some(joueur))
            .await;
        assert_eq!(lue.statut, StatusCode::OK);
    }
    // Pendant la prise en main, pas de tchat.
    let tot = banc
        .appel(Method::GET, "/api/tchat", None, Some(&helia))
        .await;
    assert_eq!(tot.statut, StatusCode::UNPROCESSABLE_ENTITY);
    sqlx::query(
        "update bases set planete = 'teide', etat = jsonb_set(jsonb_set(etat, '{tutoriel}', '100'), \
         '{planete}', '\"teide\"')",
    )
    .execute(&base)
    .await
    .unwrap();
    let dit = banc
        .appel(
            Method::POST,
            "/api/tchat",
            Some(json!({ "texte": "  salut\nVera " })),
            Some(&helia),
        )
        .await;
    assert_eq!(dit.statut, StatusCode::OK, "{:?}", dit.corps);
    assert_eq!(dit.corps["messages"][0]["texte"], "salut Vera");
    assert_eq!(dit.corps["messages"][0]["moi"], true);
    let vite = banc
        .appel(
            Method::POST,
            "/api/tchat",
            Some(json!({ "texte": "encore" })),
            Some(&helia),
        )
        .await;
    assert_eq!(vite.statut, StatusCode::UNPROCESSABLE_ENTITY);
    let vide = banc
        .appel(
            Method::POST,
            "/api/tchat",
            Some(json!({ "texte": "   " })),
            Some(&vera),
        )
        .await;
    assert_eq!(vide.statut, StatusCode::BAD_REQUEST);
    let lu = banc
        .appel(Method::GET, "/api/tchat", None, Some(&vera))
        .await;
    assert_eq!(lu.corps["messages"][0]["pseudo"], "Helia");
    assert_eq!(lu.corps["messages"][0]["moi"], false);
    assert!(lu.corps.get("moderateur").is_none());
    // D828 : les vers surgis près de la base arrivent avec le tchat (aucun ici).
    assert_eq!(lu.corps["vers"].as_array().map(Vec::len), Some(0));
    assert!(lu.corps.get("hors_service").is_none());
    // D817 : tous les Superviseurs de Teide sabotés à 0 % il y a une minute : la base de Vera, si l'un d'eux
    // la couvre, n'a plus ni tchat ni infos, et ne peut plus parler.
    let (id_vera, texte_vera): (uuid::Uuid, String) =
        sqlx::query_as("select b.id, b.etat::text from bases b join comptes c on c.id = b.compte_id where c.pseudo = 'Vera'")
            .fetch_one(&base)
            .await
            .unwrap();
    let teide = moteur::donnees::donnees_de("teide");
    let point_vera = serde_json::from_str::<moteur::etat::EtatBase>(&texte_vera)
        .unwrap()
        .position(teide);
    let couverte = !moteur::superviseurs::couvrent(
        teide,
        &moteur::donnees::donnees().flottes.combat.sabotage,
        point_vera,
    )
    .is_empty();
    for rang in 0..teide.carte.superviseurs.len() as i32 {
        sqlx::query(
            "insert into sabotages (attaquant, flotte, planete, superviseur, arrivee, arrivee_le,              degats, resolu) values ($1, 0, 'teide', $2, 0, now() - interval '1 minute', 100, true)",
        )
        .bind(id_vera)
        .bind(rang)
        .execute(&base)
        .await
        .unwrap();
    }
    let coupe = banc
        .appel(Method::GET, "/api/tchat", None, Some(&vera))
        .await;
    assert_eq!(
        coupe.corps.get("hors_service").is_some(),
        couverte,
        "{:?}",
        coupe.corps
    );
    if couverte {
        assert_eq!(coupe.corps["messages"].as_array().unwrap().len(), 0);
        let muet = banc
            .appel(
                Method::POST,
                "/api/tchat",
                Some(json!({ "texte": "allô ?" })),
                Some(&vera),
            )
            .await;
        assert_eq!(muet.statut, StatusCode::UNPROCESSABLE_ENTITY);
    }
    let etats = banc
        .appel(Method::GET, "/api/superviseurs/teide", None, Some(&vera))
        .await;
    assert_eq!(etats.statut, StatusCode::OK);
    assert_eq!(etats.corps["etats"][0]["pct"], 0.0);
    // D829 : la Capitale suit les Superviseurs et les Métropoles ; sabotée à 0 %, elle ferme ses chantiers.
    let structures = etats.corps["structures"].as_array().unwrap();
    assert_eq!(structures.last().unwrap(), "capitale");
    assert_eq!(structures[0], "superviseur:0");
    let capitale = structures.len() - 1;
    assert_eq!(etats.corps["etats"][capitale]["pct"], 100.0);
    sqlx::query(
        "insert into sabotages (attaquant, flotte, planete, superviseur, arrivee, arrivee_le, \
         degats, resolu) values ($1, 0, 'teide', $2, 0, now() - interval '1 minute', 100, true)",
    )
    .bind(id_vera)
    .bind(capitale as i32)
    .execute(&base)
    .await
    .unwrap();
    let ferme = banc
        .appel(
            Method::POST,
            "/api/base/action",
            Some(json!({ "type": "contribuer_chantier", "chantier": "radar", "tx": 100, "quantite": 0 })),
            Some(&vera),
        )
        .await;
    assert_eq!(
        ferme.corps["erreur"], "structure_hors_service",
        "{:?}",
        ferme.corps
    );
    sqlx::query("delete from sabotages")
        .execute(&base)
        .await
        .unwrap();
}

/// D289, D751 et D287 : la commande du jour et le stock d'exotique sont partagés par la planète. Le premier
/// colon qui livre la commande en entier la remporte, le second est refusé ; deux ventes d'aliarium à Port-Sélène font monter le même stock.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn commandes_et_stock_d_exotique_partages(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_LIBRE};

    let banc = banc(base.clone());
    let noms = ["Helia", "Varek", "Brann", "Toma"];
    let mut cookies = Vec::new();
    for nom in noms {
        let cookie = banc
            .joueur_confirme(&format!("{}@exemple.fr", nom.to_lowercase()), nom, MDP)
            .await;
        let lue = banc
            .appel(Method::GET, "/api/base", None, Some(&cookie))
            .await;
        assert_eq!(lue.statut, StatusCode::OK);
        cookies.push(cookie);
    }
    let d = moteur::donnees::donnees();
    let maintenant = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let liste = moteur::commandes_metropoles::de_la_planete_de(d, "port_selene", maintenant);
    let c = liste.first().cloned().expect("une commande aujourd'hui");
    for nom in noms {
        let (id, texte): (uuid::Uuid, String) =
            sqlx::query_as("select id, etat::text from bases where nom = $1")
                .bind(format!("Avant-poste de {nom}"))
                .fetch_one(&base)
                .await
                .unwrap();
        let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
        etat.tutoriel = TUTO_LIBRE;
        for k in &liste {
            etat.ajouter(&k.objet, k.quantite_kg);
        }
        etat.ajouter("aliarium", 40.0);
        sqlx::query("update bases set etat = $2::jsonb where id = $1")
            .bind(id)
            .bind(serde_json::to_string(&etat).unwrap())
            .execute(&base)
            .await
            .unwrap();
    }
    let livrer = json!({ "type": "livrer_commande_du_jour" });
    let premiere = banc
        .appel(
            Method::POST,
            "/api/base/action",
            Some(livrer.clone()),
            Some(&cookies[0]),
        )
        .await;
    assert_eq!(premiere.statut, StatusCode::OK, "{:?}", premiere.corps);
    let livre: f64 = sqlx::query_scalar("select livre_kg from commandes_metropoles where id = $1")
        .bind(&c.id)
        .fetch_one(&base)
        .await
        .unwrap();
    assert!((livre - c.quantite_kg).abs() < 1e-6, "{livre}");
    // D1156 : le minerai livré entre dans le stock de la Capitale, inscrit au registre.
    for k in &liste {
        let au_stock: f64 = sqlx::query_scalar(
            "select quantite from etat_stocks where planete = 'teide' and lieu = 'capitale' and objet = $1",
        )
        .bind(&k.objet)
        .fetch_one(&base)
        .await
        .unwrap();
        let poids = d.poids_kg(&k.objet);
        let attendu = if poids > 0.0 {
            k.quantite_kg / poids
        } else {
            k.quantite_kg
        };
        assert!(au_stock + 1e-6 >= attendu, "{} : {au_stock}", k.objet);
        let ligne: i64 = sqlx::query_scalar(
            "select count(*) from etat_registre where cause = 'commande_jour' and objet = $1 and vers = 'capitale'",
        )
        .bind(&k.objet)
        .fetch_one(&base)
        .await
        .unwrap();
        assert_eq!(ligne, 1);
    }
    // Remportée par Helia : Varek arrive trop tard.
    let fermee = banc
        .appel(
            Method::POST,
            "/api/base/action",
            Some(livrer),
            Some(&cookies[1]),
        )
        .await;
    assert_eq!(fermee.corps["erreur"], "commande_fermee");
    let lue = banc
        .appel(Method::GET, "/api/base", None, Some(&cookies[3]))
        .await;
    let vu = lue.corps["etat"]["commandes_livrees"][&c.id]
        .as_f64()
        .unwrap_or(0.0);
    assert!((vu - c.quantite_kg).abs() < 1e-6, "{vu}");

    // D287 : 40 kg d'aliarium vendus à Sellr, deux fois : le second est payé un peu moins.
    let vendre =
        json!({ "type": "vendre", "compagnie": "sellr", "objet": "aliarium", "quantite": 40.0 });
    let mut bruts = Vec::new();
    for cookie in &cookies[2..] {
        let vente = banc
            .appel(
                Method::POST,
                "/api/base/action",
                Some(vendre.clone()),
                Some(cookie),
            )
            .await;
        assert_eq!(vente.statut, StatusCode::OK, "{:?}", vente.corps);
        let cargo = vente.corps["etat"]["commandes"]
            .as_array()
            .unwrap()
            .last()
            .cloned()
            .unwrap();
        bruts.push(cargo["brut_tx"].as_i64().unwrap());
    }
    assert_eq!(bruts[0], 299);
    assert!(bruts[1] < bruts[0], "{bruts:?}");
    let stock: f64 = sqlx::query_scalar(
        "select kg from stocks_exotiques where ville = 'port_selene' and exotique = 'aliarium'",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    assert!((stock - 80.0).abs() < 0.1, "{stock}");
    let lue = banc
        .appel(Method::GET, "/api/base", None, Some(&cookies[0]))
        .await;
    assert!(
        lue.corps["etat"]["stocks_exotiques"]["port_selene/aliarium"]["kg"]
            .as_f64()
            .unwrap_or(0.0)
            > 79.0
    );
}

/// D844, D326 : un pillard que les Superviseurs n'ont pas repéré n'est pas sur le sonar, et ne s'intercepte pas.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_pillard_cache_ne_s_intercepte_pas(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_FINI};
    use moteur::flottes::{Flotte, Saut, Vaisseau};
    use moteur::types::IdBatiment;

    let mut config = Config::pour_tests();
    config.reperage_pct = Some(0.0);
    let banc = banc_avec(base.clone(), config);
    let tom = banc.joueur_confirme("tom@exemple.fr", "Tom", MDP).await;
    let reponse = banc
        .poster(
            "/api/inscription",
            json!({ "email": "ilsa@exemple.fr", "pseudo": "Ilsa", "mot_de_passe": MDP, "planete": "aliare" }),
        )
        .await;
    assert_eq!(reponse.statut, StatusCode::OK);
    let jeton = banc.jeton_du_dernier_mail();
    let ilsa = banc
        .poster("/api/confirmation", json!({ "jeton": jeton }))
        .await
        .cookie
        .unwrap();
    let lire = |cookie: String| {
        let banc = &banc;
        async move {
            banc.appel(Method::GET, "/api/base", None, Some(&cookie))
                .await
        }
    };
    lire(ilsa.clone()).await;
    lire(tom.clone()).await;

    fn buggy(tourelles: f64) -> Vaisseau {
        let d = moteur::donnees::donnees();
        let mut v = Vaisseau::d_usine(d, "buggy");
        for (e, objet, n) in [
            ("veh_poste", "ia_bord", 1.0),
            ("veh_generateur", "cellule_energie", 3.0),
            ("veh_moteur", "moteur_m4", 1.0),
            ("veh_combat", "tourelle_magique_0", tourelles),
        ] {
            if !v.equipements.iter().any(|x| x == e) {
                v.equipements.push(e.into());
            }
            v.contenus.insert(e.into(), [(objet.to_string(), n)].into());
        }
        v
    }
    fn major(e: &mut EtatBase) {
        e.tutoriel = TUTO_FINI;
        for id in [IdBatiment::Fusionneur, IdBatiment::Faconneuse] {
            e.batiments.get_mut(&id).unwrap().niveau = 10;
        }
    }
    let regler = |nom: &'static str, f: Box<dyn Fn(&mut EtatBase)>| {
        let base = base.clone();
        async move {
            let (id, texte): (uuid::Uuid, String) =
                sqlx::query_as("select id, etat::text from bases where nom = $1")
                    .bind(nom)
                    .fetch_one(&base)
                    .await
                    .unwrap();
            let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
            f(&mut etat);
            sqlx::query("update bases set etat = $2::jsonb where id = $1")
                .bind(id)
                .bind(serde_json::to_string(&etat).unwrap())
                .execute(&base)
                .await
                .unwrap();
        }
    };
    regler(
        "Avant-poste de Tom",
        Box::new(|e: &mut EtatBase| {
            major(e);
            let chez_lui = e.position(moteur::donnees::donnees());
            let mut f = Flotte::vide(chez_lui);
            // D1129 : à sec, une flotte ne part pas.
            f.soute.insert("carburant".into(), 200.0);
            f.soute.insert("munitions_magique".into(), 100.0);
            for _ in 0..3 {
                f.vaisseaux.push(buggy(3.0));
            }
            e.flottes = vec![f];
        }),
    )
    .await;
    regler(
        "Avant-poste d’Ilsa",
        Box::new(|e: &mut EtatBase| {
            major(e);
            let mut f = Flotte::vide([0.0, 0.0]);
            // D1129 : à sec, une flotte ne part pas.
            f.soute.insert("carburant".into(), 200.0);
            f.soute.insert("munitions_magique".into(), 100.0);
            let mut radar = buggy(1.0);
            radar.equipements.push(moteur::flottes::RADAR.into());
            radar.contenus.insert(
                moteur::flottes::RADAR.into(),
                [(moteur::flottes::OBJET_RADAR.to_string(), 1.0)].into(),
            );
            f.vaisseaux.push(radar);
            f.saut = Some(Saut {
                ville: "port_selene".into(),
                depart: 0,
                arrivee: 1,
                retour: false,
                alerte: false,
                risque_pct: 0.0,
                resolu: true,
                zone: None,
                raid: None,
                pillage: None,
                iris: false,
            });
            e.flottes = vec![f];
        }),
    )
    .await;

    let parti = banc
        .appel(
            Method::POST,
            "/api/raid",
            Some(json!({ "flotte": 0, "base": "Avant-poste de Tom" })),
            Some(&ilsa),
        )
        .await;
    assert_eq!(parti.statut, StatusCode::OK, "{:?}", parti.corps);
    let raid: i64 = sqlx::query_scalar("select id from raids")
        .fetch_one(&base)
        .await
        .unwrap();
    let chasse = banc
        .appel(
            Method::POST,
            "/api/intercepter",
            Some(json!({ "raid": raid, "flotte": 0 })),
            Some(&tom),
        )
        .await;
    assert_eq!(
        chasse.statut,
        StatusCode::UNPROCESSABLE_ENTITY,
        "{:?}",
        chasse.corps
    );
    assert_eq!(chasse.corps["erreur"], "pillard_cache");
    let menaces = banc
        .appel(Method::GET, "/api/menaces", None, Some(&tom))
        .await;
    assert_eq!(menaces.corps["menaces"].as_array().unwrap().len(), 0);
    // D1812, D1827 : vu par une de ses plateformes de surveillance seulement, il s'intercepte aussi.
    let radar = moteur::flottes::OBJET_RADAR;
    regler(
        "Avant-poste de Tom",
        Box::new(move |e: &mut EtatBase| {
            e.ligue = Some(moteur::types::Ligue::Support);
            e.plateformes = vec![moteur::metiers::Plateforme {
                point: moteur::donnees::donnees().carte.villes["port_selene"],
                radar: radar.into(),
                fin: i64::MAX,
                rayon_u: None,
            }];
        }),
    )
    .await;
    let menaces = banc
        .appel(Method::GET, "/api/menaces", None, Some(&tom))
        .await;
    assert_eq!(
        menaces.corps["menaces"][0]["vu_plateforme"], true,
        "{:?}",
        menaces.corps
    );
    let chasse = banc
        .appel(
            Method::POST,
            "/api/intercepter",
            Some(json!({ "raid": raid, "flotte": 0 })),
            Some(&tom),
        )
        .await;
    assert_eq!(chasse.statut, StatusCode::OK, "{:?}", chasse.corps);
    sqlx::query("delete from interceptions")
        .execute(&base)
        .await
        .unwrap();
    // D851 : une flotte de Tom arrêtée là d'où part le pillard le voit passer : il apparaît et s'intercepte. D992 : la
    // flotte qui voit (la seconde, à Port-Sélène) n'est pas celle qui intercepte (la première, restée à la base) : une
    // poursuite depuis Port-Sélène dépendait de la marée de l'heure (refus « trop tard » selon l'heure du test).
    regler(
        "Avant-poste de Tom",
        Box::new(|e: &mut EtatBase| {
            let d = moteur::donnees::donnees();
            e.plateformes.clear();
            e.ligue = None;
            e.flottes[0].poursuite = None;
            e.flottes[0].trajet = None;
            e.flottes[0].position = e.position(d);
            // D976 : du carburant, sans quoi elle roule à sec.
            e.flottes[0].soute.insert("carburant".into(), 200.0);
            let mut guetteur = Flotte::vide(d.carte.villes["port_selene"]);
            // D1129 : à sec, une flotte ne part pas.
            guetteur.soute.insert("carburant".into(), 200.0);
            guetteur.vaisseaux.push(buggy(0.0));
            e.flottes.push(guetteur);
        }),
    )
    .await;
    let menaces = banc
        .appel(Method::GET, "/api/menaces", None, Some(&tom))
        .await;
    let liste = menaces.corps["menaces"].as_array().unwrap();
    assert_eq!(liste.len(), 1, "{:?}", menaces.corps);
    assert_eq!(liste[0]["vu_par"], 1);
    let chasse = banc
        .appel(
            Method::POST,
            "/api/intercepter",
            Some(json!({ "raid": raid, "flotte": 0 })),
            Some(&tom),
        )
        .await;
    assert_eq!(chasse.statut, StatusCode::OK, "{:?}", chasse.corps);
}

/// D861, D862 : un colon ravitaille un bastion du front ; le Trésor lui paie la prime (la moitié de la valeur), son
/// civisme monte, le dépôt se remplit pour toute la planète et la page du front le montre parmi les colons. Un
/// Superviseur saboté coupe la chaîne de ravitaillement ; une attaque d'une autre planète entame le bastion.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_colon_ravitaille_un_bastion_du_front(base: PgPool) {
    vider_les_tresors(&base).await;
    use moteur::etat::{EtatBase, TUTO_FINI};
    use moteur::flottes::{Flotte, Vaisseau};

    let banc = banc(base.clone());
    let tom = banc.joueur_confirme("tom@exemple.fr", "Tom", MDP).await;
    let lu = banc.appel(Method::GET, "/api/base", None, Some(&tom)).await;
    assert_eq!(lu.statut, StatusCode::OK, "{:?}", lu.corps);
    let d = moteur::donnees::donnees();
    let r = &d.front;
    let rangee: (i64,) = sqlx::query_as("select count(*) from bastions where planete = 'teide'")
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!(rangee.0 as usize, d.carte.bastions.len());
    sqlx::query("insert into tresor (planete, tx) values ('teide', 1000)")
        .execute(&base)
        .await
        .unwrap();
    // Tom : une flotte arrêtée devant le premier bastion, 2 t de munitions en soute.
    let (id, texte): (uuid::Uuid, String) =
        sqlx::query_as("select id, etat::text from bases where nom = 'Avant-poste de Tom'")
            .fetch_one(&base)
            .await
            .unwrap();
    let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
    etat.tutoriel = TUTO_FINI;
    let mut f = Flotte::vide(d.carte.bastions[0].point);
    f.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
    f.soute.insert("munitions_normale".into(), 2000.0);
    etat.flottes.push(f);
    let n = etat.flottes.len() - 1;
    let tx_avant = etat.tx;
    sqlx::query("update bases set etat = $2::jsonb where id = $1")
        .bind(id)
        .bind(serde_json::to_string(&etat).unwrap())
        .execute(&base)
        .await
        .unwrap();

    let livrer = json!({ "type": "ravitailler_bastion", "flotte": n, "bastion": 0 });
    let reponse = banc
        .appel(Method::POST, "/api/base/action", Some(livrer), Some(&tom))
        .await;
    assert_eq!(reponse.statut, StatusCode::OK, "{:?}", reponse.corps);
    // Le dépôt part à 60 % : 1600 kg de place en munitions, soit 480 TX de prime (la moitié de 1600 × 0,6) et +10
    // de civisme.
    let place = r.munitions_kg * (1.0 - r.depart_pct / 100.0);
    let (prime, civisme) = moteur::front::prime(d, place, 0.0, 0.0);
    assert_eq!((prime, civisme), (480, 10));
    let tx = reponse.corps["etat"]["tx"].as_i64().unwrap();
    assert!(tx >= tx_avant + prime, "{tx} {tx_avant}");
    // D864 : le dépôt se vide un peu entre deux passages (les lots de la Capitale arrivent à l'heure).
    let reste = reponse.corps["etat"]["flottes"][n]["soute"]["munitions_normale"]
        .as_f64()
        .unwrap();
    assert!((reste - (2000.0 - place)).abs() < 1.0, "{reste}");
    let (munitions, tresor): (f64, i64) = sqlx::query_as(
        "select b.munitions_kg, t.tx from bastions b, tresor t \
         where b.planete = 'teide' and b.bastion = 0 and t.planete = 'teide'",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    assert!(munitions > r.munitions_kg - 5.0, "{munitions}");
    assert_eq!(tresor, 1000 - prime);
    assert!(
        reponse.corps["etat"]["bastions"]["0"]["munitions_kg"]
            .as_f64()
            .unwrap()
            > r.munitions_kg - 5.0
    );
    let points: i64 = sqlx::query_scalar(
        "select coalesce(sum(points), 0)::bigint from chantier_dons where chantier = 'front'",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    assert_eq!(points, civisme);
    let front = banc
        .appel(Method::GET, "/api/front", None, Some(&tom))
        .await;
    assert_eq!(front.statut, StatusCode::OK);
    assert_eq!(front.corps[0]["colons"][0]["pseudo"], "Tom");
    assert_eq!(front.corps[0]["colons"][0]["moi"], true);
    // Rejouer la même livraison : le dépôt est plein (ou presque : renforcé, il a tiré quelques kg depuis).
    let encore = json!({ "type": "ravitailler_bastion", "flotte": n, "bastion": 0 });
    let plein = banc
        .appel(Method::POST, "/api/base/action", Some(encore), Some(&tom))
        .await;
    if plein.statut == StatusCode::OK {
        let reste = plein.corps["etat"]["flottes"][n]["soute"]["munitions_normale"].as_f64();
        assert!(
            reste.unwrap_or(0.0) > 2000.0 - place - 50.0,
            "{:?}",
            plein.corps
        );
    } else {
        assert_eq!(plein.corps["erreur"], "depot_plein", "{:?}", plein.corps);
    }

    // D862 : le Superviseur du bastion tombe sous un sabotage : la chaîne est coupée.
    let sup = moteur::front::superviseur_de(d, d.carte.bastions[0].point).unwrap();
    sqlx::query(
        "insert into sabotages (attaquant, flotte, planete, superviseur, arrivee, arrivee_le, degats, resolu)          values ($1, 0, 'teide', $2, 0, now() - interval '1 second', 200, true)",
    )
    .bind(id)
    .bind(i32::try_from(sup).unwrap())
    .execute(&base)
    .await
    .unwrap();
    // Et une flotte d'une autre planète frappe le bastion : 30 points.
    sqlx::query(
        "insert into sabotages (attaquant, flotte, planete, superviseur, bastion, arrivee, arrivee_le, degats,          resolu) values ($1, 0, 'teide', -1, 0, 0, now() - interval '1 second', 30, true)",
    )
    .bind(id)
    .execute(&base)
    .await
    .unwrap();
    let lu = banc.appel(Method::GET, "/api/base", None, Some(&tom)).await;
    let b = &lu.corps["etat"]["bastions"]["0"];
    assert_eq!(b["coupe"], true, "{b:?}");
    assert!(b["etat_pct"].as_f64().unwrap() < 71.0, "{b:?}");
    let applique: bool = sqlx::query_scalar("select applique from sabotages where bastion = 0")
        .fetch_one(&base)
        .await
        .unwrap();
    assert!(applique);
}

/// D864 : au passage d'un colon, la Capitale partage la production de ses usines (les bastions en service d'abord)
/// et l'acheminement de la planète est gardé ; la page des usines le montre.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn la_capitale_partage_sa_production(base: PgPool) {
    let banc = banc(base.clone());
    let tom = banc.joueur_confirme("tom@exemple.fr", "Tom", MDP).await;
    let lu = banc.appel(Method::GET, "/api/base", None, Some(&tom)).await;
    assert_eq!(lu.statut, StatusCode::OK, "{:?}", lu.corps);
    let n: (i64,) = sqlx::query_as("select count(*) from etat_trains where planete = 'teide'")
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!(n.0, 1);
    let usines = banc
        .appel(Method::GET, "/api/capitale/usines", None, Some(&tom))
        .await;
    assert_eq!(usines.statut, StatusCode::OK, "{:?}", usines.corps);
    let d = moteur::donnees::donnees();
    assert_eq!(
        usines.corps["usines"].as_array().unwrap().len(),
        d.capitale.usines.len()
    );
    assert!(usines.corps["en_service"].as_u64().unwrap() > 0);
    assert_eq!(usines.corps["part_munitions"].as_f64(), Some(1.0));
    // D1156, D1157 : ses ateliers (dont sa Foreuse) sont réglés pour ses bastions, et elle a reçu sa dotation de départ.
    assert!(
        usines.corps["capitale"]["besoins"]["roche_kg_h"]
            .as_f64()
            .unwrap()
            > 0.0
    );
    assert_eq!(
        usines.corps["capitale"]["batiments"]
            .as_array()
            .unwrap()
            .len(),
        5
    );
    assert!(usines.corps["stock"]["munitions_normale"].as_f64().unwrap() > 0.0);
    assert_eq!(usines.corps["parts"]["electricite"].as_f64(), Some(1.0));
    // D1165 : la page Composants lit sa réserve visée et ses envois en route.
    assert!(
        usines.corps["reserves"]["munitions_normale"]
            .as_f64()
            .unwrap()
            > 0.0
    );
    assert!(usines.corps["en_route"].is_array());

    // D1164, D1165 : le registre de l'État n'est lisible que par la ligue Logistic (et le panneau d'essai).
    let refuse = banc
        .appel(Method::GET, "/api/capitale/registre", None, Some(&tom))
        .await;
    assert_eq!(refuse.statut, StatusCode::FORBIDDEN, "{:?}", refuse.corps);
    sqlx::query(
        "update bases b set etat = jsonb_set(b.etat, '{ligue}', '\"logistic\"') from comptes c \
         where c.id = b.compte_id and c.pseudo = 'Tom'",
    )
    .execute(&base)
    .await
    .unwrap();
    let registre = banc
        .appel(
            Method::GET,
            "/api/capitale/registre?heures=720&lieu=capitale",
            None,
            Some(&tom),
        )
        .await;
    assert_eq!(registre.statut, StatusCode::OK, "{:?}", registre.corps);
    assert_eq!(registre.corps["planete"], "teide");
    assert!(registre.corps["lignes"].is_array());

    // D1164, D1165 : sur sa planète, les trains d'État se voient (dans le champ de détection), avec ce qu'ils portent.
    let vus = banc
        .appel(Method::GET, "/api/trains/teide", None, Some(&tom))
        .await;
    assert_eq!(vus.statut, StatusCode::OK, "{:?}", vus.corps);
    for t in vus.corps["trains"].as_array().unwrap() {
        assert!(t["objets"].is_array(), "{t:?}");
    }
}

/// D847 : sur une planète perdue, toutes les routes de jeu qui écrivent sont refusées, pas seulement les actions
/// de la base ; la lecture reste permise (écran de fin), et la planète rendue, tout repart.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn une_planete_perdue_ne_joue_plus(base: PgPool) {
    let banc = banc(base.clone());
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let lue = banc
        .appel(Method::GET, "/api/base", None, Some(&helia))
        .await;
    assert_eq!(lue.statut, StatusCode::OK);
    sqlx::query(
        "update bases set planete = 'teide', etat = jsonb_set(jsonb_set(etat, '{tutoriel}', '100'), \
         '{planete}', '\"teide\"')",
    )
    .execute(&base)
    .await
    .unwrap();
    sqlx::query(
        "insert into planetes_perdues (planete, perdue_le, essaim) values ('teide', 0, 'teide')",
    )
    .execute(&base)
    .await
    .unwrap();
    for (chemin, corps) in [
        ("/api/tchat", json!({ "texte": "au secours" })),
        ("/api/base/recommencer", json!({})),
        ("/api/comptoir/retirer", json!({ "offre": 1 })),
        ("/api/base/action", json!({ "type": "allumer_centrale" })),
    ] {
        let refus = banc
            .appel(Method::POST, chemin, Some(corps), Some(&helia))
            .await;
        assert_eq!(refus.statut, StatusCode::UNPROCESSABLE_ENTITY, "{chemin}");
        assert_eq!(refus.corps["erreur"], "planete_perdue", "{chemin}");
    }
    let lue = banc
        .appel(Method::GET, "/api/base", None, Some(&helia))
        .await;
    assert_eq!(lue.statut, StatusCode::OK);
    assert!(
        lue.corps["etat"]["perdue"].is_object(),
        "{:?}",
        lue.corps["etat"]["perdue"]
    );
    sqlx::query("delete from planetes_perdues")
        .execute(&base)
        .await
        .unwrap();
    let dit = banc
        .appel(
            Method::POST,
            "/api/tchat",
            Some(json!({ "texte": "sauvés" })),
            Some(&helia),
        )
        .await;
    assert_eq!(dit.statut, StatusCode::OK, "{:?}", dit.corps);
}

/// D867 : le panneau d'essai remet la base de données à neuf, comptes gardés ou non ; refusé à qui n'y a pas droit.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn le_panneau_remet_tout_a_zero(base: PgPool) {
    let mut config = Config::pour_tests();
    config.comptes_temps = vec!["helia@exemple.fr".into()];
    let banc = banc_avec(base.clone(), config);
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let varek = banc.joueur_confirme("varek@exemple.fr", "Varek", MDP).await;
    for joueur in [&helia, &varek] {
        let lue = banc
            .appel(Method::GET, "/api/base", None, Some(joueur))
            .await;
        assert_eq!(lue.statut, StatusCode::OK);
    }
    let compter = |table: &'static str| {
        let base = base.clone();
        async move {
            sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(format!(
                "select count(*) from {table}"
            )))
            .fetch_one(&base)
            .await
            .unwrap()
        }
    };
    assert_eq!(compter("bases").await, 2);
    let interdit = banc
        .appel(
            Method::POST,
            "/api/admin",
            Some(json!({ "type": "remettre_a_zero", "comptes": true })),
            Some(&varek),
        )
        .await;
    assert_eq!(interdit.statut, StatusCode::NOT_FOUND);
    assert_eq!(compter("comptes").await, 2);

    // Le monde à neuf : les comptes restent ; la base d'Helia renaît aussitôt, au début du tutoriel.
    let neuf = banc
        .appel(
            Method::POST,
            "/api/admin",
            Some(json!({ "type": "remettre_a_zero", "comptes": false })),
            Some(&helia),
        )
        .await;
    assert_eq!(neuf.statut, StatusCode::OK, "{:?}", neuf.corps);
    assert_eq!(neuf.corps["etat"]["tutoriel"], 0);
    assert_eq!(compter("comptes").await, 2);
    assert_eq!(compter("bases").await, 1);

    // Tout effacer : plus de compte, plus de session.
    let tout = banc
        .appel(
            Method::POST,
            "/api/admin",
            Some(json!({ "type": "remettre_a_zero", "comptes": true })),
            Some(&helia),
        )
        .await;
    assert_eq!(tout.statut, StatusCode::UNAUTHORIZED);
    assert_eq!(compter("comptes").await, 0);
    assert_eq!(compter("bases").await, 0);
    let apres = banc
        .appel(Method::GET, "/api/base", None, Some(&varek))
        .await;
    assert_eq!(apres.statut, StatusCode::UNAUTHORIZED);
}

/// D1420 : la flotte d'un colon a combattu un essaimage en route : ses mortes le quittent pour toute la planète ; anéanti,
/// il disparaît de la carte et la couvée reste détruite, sans qu'un autre parte aussitôt.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_essaimage_se_combat_en_route(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_LIBRE};

    let banc = banc(base.clone());
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let lire = || async {
        let lu = banc
            .appel(Method::GET, "/api/base", None, Some(&helia))
            .await;
        assert_eq!(lu.statut, StatusCode::OK, "{:?}", lu.corps);
        lu.corps["etat"].clone()
    };
    lire().await;
    sqlx::query(
        "update couvees set stock = jsonb_build_object('unites', 1000, 'dotation', 1000, 'biomasse', 500, \
         'calcule_le', nee_le, 'reines', 1, 'reserve_reines', 6, 'reines_le', nee_le) where planete = 'teide'",
    )
    .execute(&base)
    .await
    .unwrap();
    sqlx::query("update couvees set detruite_le = 1000 where planete = 'teide' and ruche = 1")
        .execute(&base)
        .await
        .unwrap();
    lire().await;
    let horde = || async {
        sqlx::query_as::<_, (i64, String, bool, i64)>(
            "select id, unites::text, appliquee, depart from hordes where cible = 'essaimage:1' order by id desc limit 1",
        )
        .fetch_one(&base)
        .await
        .unwrap()
    };
    let (id, unites, appliquee, depart) = horde().await;
    assert!(!appliquee);
    let unites: Vec<(String, usize)> = serde_json::from_str(&unites).unwrap();
    let combattre = |restent: Vec<(String, usize)>| {
        let base = base.clone();
        async move {
            let texte: String = sqlx::query_scalar("select etat::text from bases")
                .fetch_one(&base)
                .await
                .unwrap();
            let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
            etat.tutoriel = TUTO_LIBRE;
            etat.rencontres.push(moteur::rencontres::Rencontre {
                horde: id,
                instant: depart,
                restent,
            });
            sqlx::query("update bases set etat = $1::jsonb")
                .bind(serde_json::to_string(&etat).unwrap())
                .execute(&base)
                .await
                .unwrap();
        }
    };
    // Une unité de la première sorte survit.
    combattre(vec![(unites[0].0.clone(), 1)]).await;
    let etat = lire().await;
    let vue = etat["hordes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|h| h["id"] == id)
        .unwrap()
        .clone();
    assert_eq!(vue["essaimage"], 1);
    assert_eq!(vue["unites"], json!([[unites[0].0, 1]]));
    assert!(etat.get("rencontres").is_none());
    // Puis plus aucune : il quitte la carte, le site reste détruit, rien d'autre ne part tout de suite.
    combattre(Vec::new()).await;
    let etat = lire().await;
    assert!(etat["hordes"]
        .as_array()
        .unwrap()
        .iter()
        .all(|h| h["id"] != id));
    let (dernier, _, appliquee, _) = horde().await;
    assert!(appliquee && dernier == id);
    let detruite: Option<i64> =
        sqlx::query_scalar("select detruite_le from couvees where planete = 'teide' and ruche = 1")
            .fetch_one(&base)
            .await
            .unwrap();
    assert!(detruite.is_some_and(|t| t >= depart));
}

/// D1422 : la semaine close de la guerre des drapeaux verse une somme au Trésor de chaque planète, une seule fois.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn la_guerre_des_drapeaux_paie_les_tresors(base: PgPool) {
    vider_les_tresors(&base).await;
    let banc = banc(base.clone());
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let lu = banc
        .appel(Method::GET, "/api/base", None, Some(&helia))
        .await;
    assert_eq!(lu.statut, StatusCode::OK, "{:?}", lu.corps);
    let maintenant = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    sqlx::query(
        "insert into drapeaux (semaine, colon, origine, detenteur) select $1, id, planete, id from bases",
    )
    .bind(moteur::effort::semaine(maintenant) - 1)
    .execute(&base)
    .await
    .unwrap();
    for _ in 0..2 {
        let r = banc
            .appel(Method::GET, "/api/effort", None, Some(&helia))
            .await;
        assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
        assert_eq!(r.corps["semaines"][0]["gain_tx"], 10_000);
    }
    let tresors: Vec<(String, i64)> =
        sqlx::query_as("select planete, tx from tresor order by planete")
            .fetch_all(&base)
            .await
            .unwrap();
    assert_eq!(
        tresors,
        [("aliare", 5_000), ("celean", 5_000), ("teide", 10_000)]
            .map(|(p, tx)| (p.to_string(), tx))
    );
}

/// Un Worker sorti de la prise en main, ses quatre ateliers posés.
async fn equiper_worker(base: &PgPool, id: uuid::Uuid) {
    use moteur::types::{IdBatiment, Ligue};
    regler_base(base, id, |e| {
        e.ligue = Some(Ligue::Worker);
        e.tutoriel = moteur::etat::TUTO_LIBRE;
        for b in [
            IdBatiment::Fonderie,
            IdBatiment::Faconneuse,
            IdBatiment::Assembleuse,
            IdBatiment::Constructeur,
        ] {
            if !e.installes.contains(&b) {
                e.installes.push(b);
            }
            e.batiments.get_mut(&b).unwrap().niveau = 8;
        }
    })
    .await;
}

/// D1914 : la première lecture du jour tire les commandes du jour d'un Worker et les garde, sans compter pour une action ;
/// les suivantes ne changent plus rien.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn les_commandes_du_jour_se_tirent_une_fois(base: PgPool) {
    let banc = banc(base.clone());
    let mira = banc.joueur_confirme("mira@exemple.fr", "Mira", MDP).await;
    let lire = || banc.appel(Method::GET, "/api/base", None, Some(&mira));
    assert_eq!(lire().await.statut, StatusCode::OK);
    let (_, id) = numeros(&base, "Mira").await;
    equiper_worker(&base, id).await;
    let garde = || {
        sqlx::query_as::<_, (String, Option<String>, String, String)>(
            "select xmin::text || ctid::text, etat->>'commandes_jour', etat->>'calcule_le', modifie_le::text \
             from bases where id = $1",
        )
        .bind(id)
        .fetch_one(&base)
    };
    let avant = garde().await.unwrap();
    assert_eq!(avant.1, None);
    let lu = lire().await;
    assert_eq!(lu.statut, StatusCode::OK, "{:?}", lu.corps);
    let liste = lu.corps["etat"]["commandes_jour"]["liste"].clone();
    assert!(!liste.as_array().unwrap().is_empty(), "{:?}", lu.corps);
    let apres = garde().await.unwrap();
    let ecrites: serde_json::Value = serde_json::from_str(&apres.1.clone().unwrap()).unwrap();
    assert_eq!(ecrites["liste"], liste);
    assert_eq!((&avant.2, &avant.3), (&apres.2, &apres.3), "pas une action");
    assert_eq!(lire().await.corps["etat"]["commandes_jour"]["liste"], liste);
    assert_eq!(garde().await.unwrap(), apres, "plus rien ne s'écrit");
}

/// D1914 : elle ne tient pas les couvées en attendant la base : une action en cours, qui prend la base puis les couvées, et
/// elle se bloqueraient l'une l'autre.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn la_premiere_lecture_du_jour_laisse_passer_une_action(base: PgPool) {
    let banc = banc(base.clone());
    let mira = banc.joueur_confirme("mira@exemple.fr", "Mira", MDP).await;
    let lire = || banc.appel(Method::GET, "/api/base", None, Some(&mira));
    assert_eq!(lire().await.statut, StatusCode::OK);
    let (_, id) = numeros(&base, "Mira").await;
    equiper_worker(&base, id).await;
    let mut action = base.begin().await.unwrap();
    sqlx::query("select 1 from bases where id = $1 for update")
        .bind(id)
        .execute(&mut *action)
        .await
        .unwrap();
    let agir = async {
        tokio::time::sleep(std::time::Duration::from_millis(1500)).await;
        let couvees = sqlx::query("select 1 from couvees where planete = 'teide' for update")
            .execute(&mut *action)
            .await?
            .rows_affected();
        action.commit().await?;
        Ok::<u64, sqlx::Error>(couvees)
    };
    let (lu, fait) = tokio::join!(lire(), agir);
    assert!(fait.expect("l'action n'est pas bloquée") > 0);
    assert_eq!(lu.statut, StatusCode::OK, "{:?}", lu.corps);
    let liste = lu.corps["etat"]["commandes_jour"]["liste"].as_array();
    assert!(liste.is_some_and(|l| !l.is_empty()), "{:?}", lu.corps);
}

/// D1549 : un colon gagne des étoiles à l'épreuve de sa ligue ; elles comptent pour sa planète, et la semaine close verse une
/// somme au Trésor de chacune, une seule fois, à part de celle des drapeaux (D1550).
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn les_etoiles_de_ligue_paient_les_tresors(base: PgPool) {
    vider_les_tresors(&base).await;
    let banc = banc(base.clone());
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let lu = banc
        .appel(Method::GET, "/api/base", None, Some(&helia))
        .await;
    assert_eq!(lu.statut, StatusCode::OK, "{:?}", lu.corps);
    let maintenant = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    // Sans ligue, l'épreuve se refuse ; avec elle, elle se présente.
    let action = json!({ "type": "presenter_epreuve_ligue", "reponse": { "genre": "convoi",
        "arrets": [1, 0, 2, 0, 3, 0, 4, 0, 5, 0, 6] } });
    let presenter = || {
        banc.appel(
            Method::POST,
            "/api/base/action",
            Some(action.clone()),
            Some(&helia),
        )
    };
    assert_ne!(presenter().await.statut, StatusCode::OK);
    sqlx::query("update bases set etat = etat || jsonb_build_object('ligue', 'logistic', 'tutoriel', $1::int)")
        .bind(i32::from(moteur::etat::TUTO_LIBRE))
        .execute(&base)
        .await
        .unwrap();
    let fait = presenter().await;
    assert_eq!(fait.statut, StatusCode::OK, "{:?}", fait.corps);
    let gagnees = fait.corps["etat"]["semaine_ligue"]["etoiles"].clone();
    let page = banc
        .appel(Method::GET, "/api/epreuves/ligue", None, Some(&helia))
        .await;
    assert_eq!(page.corps["camps"][0]["etoiles"], gagnees);
    // La semaine d'avant, avec deux étoiles.
    sqlx::query(
        "insert into etoiles_ligue (semaine, base, planete, ligue, etoiles) \
         select $1, id, planete, 'logistic', 2 from bases",
    )
    .bind(moteur::effort::semaine(maintenant) - 1)
    .execute(&base)
    .await
    .unwrap();
    for _ in 0..2 {
        let r = banc
            .appel(Method::GET, "/api/epreuves/ligue", None, Some(&helia))
            .await;
        assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
        assert_eq!(r.corps["semaines"][0]["gain_tx"], 5_000);
    }
    let tresors: Vec<(String, i64)> =
        sqlx::query_as("select planete, tx from tresor order by planete")
            .fetch_all(&base)
            .await
            .unwrap();
    assert_eq!(
        tresors,
        [("aliare", 2_500), ("celean", 2_500), ("teide", 5_000)].map(|(p, tx)| (p.to_string(), tx))
    );
}

/// D1322 (lot L3 de l'économie de l'Essaim) : le grand nid fait ses reines ; une couvée détruite est refondée par un
/// essaimage parti d'une couvée voisine (unités, biomasse, une reine) ; une planète perdue envoie ses couvées d'invasion,
/// prises sur ses stocks.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn l_essaim_vit_de_ses_stocks(base: PgPool) {
    use moteur::couvees::StockCouvee;

    let mut config = Config::pour_tests();
    config.comptes_temps = vec!["helia@exemple.fr".into()];
    let banc = banc_avec(base.clone(), config);
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let lu = banc
        .appel(Method::GET, "/api/base", None, Some(&helia))
        .await;
    assert_eq!(lu.statut, StatusCode::OK, "{:?}", lu.corps);
    let d = moteur::donnees::donnees();
    let stock = |ruche: i32| {
        let base = base.clone();
        async move {
            let texte: Option<String> = sqlx::query_scalar(
                "select stock::text from couvees where planete = 'teide' and ruche = $1",
            )
            .bind(ruche)
            .fetch_one(&base)
            .await
            .unwrap();
            texte.map(|s| serde_json::from_str::<StockCouvee>(&s).unwrap())
        }
    };
    // Des couvées riches, et un grand nid qui a trois reines prêtes.
    sqlx::query(
        "update couvees set stock = jsonb_build_object('unites', 1000, 'dotation', 1000, 'biomasse', 500, \
         'calcule_le', nee_le, 'reines', 1, 'reserve_reines', 3, 'reines_le', nee_le) where planete = 'teide'",
    )
    .execute(&base)
    .await
    .unwrap();
    let grand = (0..d.carte.ruches.len())
        .min_by(|&a, &b| {
            moteur::trajets::distance(d.carte.ruches[a], d.carte.nid)
                .total_cmp(&moteur::trajets::distance(d.carte.ruches[b], d.carte.nid))
        })
        .unwrap() as i32;
    // Une couvée de la carte détruite depuis plus que repousse_s : elle attend un essaimage.
    let site = if grand == 0 { 1 } else { 0 };
    let maintenant = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    sqlx::query("update couvees set detruite_le = $2 where planete = 'teide' and ruche = $1")
        .bind(site)
        .bind(maintenant - d.flottes.combat.repousse_s - 600)
        .execute(&base)
        .await
        .unwrap();
    let lu = banc
        .appel(Method::GET, "/api/base", None, Some(&helia))
        .await;
    assert_eq!(lu.statut, StatusCode::OK, "{:?}", lu.corps);
    // Elle ne repousse pas d'elle-même ; son stock est perdu ; un essaimage part vers elle.
    let (detruite, nee_le): (Option<i64>, i64) = sqlx::query_as(
        "select detruite_le, nee_le from couvees where planete = 'teide' and ruche = $1",
    )
    .bind(site)
    .fetch_one(&base)
    .await
    .unwrap();
    assert!(detruite.is_some());
    assert!(stock(site).await.is_none());
    assert_eq!(
        lu.corps["etat"]["couvees"][site.to_string()]["detruite"],
        true
    );
    let (par, unites): (i32, String) = sqlx::query_as(
        "select ruche, unites::text from hordes where planete = 'teide' and cible = $1",
    )
    .bind(format!("essaimage:{site}"))
    .fetch_one(&base)
    .await
    .unwrap();
    let portees: Vec<(String, usize)> = serde_json::from_str(&unites).unwrap();
    let portees = portees.iter().map(|(_, n)| n).sum::<usize>() as f64;
    assert!(portees > 0.0);
    let envoyeur = stock(par).await.unwrap();
    assert!(envoyeur.parties >= portees && envoyeur.trace_tient());
    // Le grand nid a donné une reine (et rempli les places vides de son Essaim).
    let nid = stock(grand).await.unwrap();
    assert!(nid.reserve_reines < 3.0, "{}", nid.reserve_reines);
    // L'essaimage arrive : la couvée est refondée, jeune, avec ce qu'il portait et sa reine.
    sqlx::query(
        "update hordes set arrivee = depart where planete = 'teide' and cible like 'essaimage:%'",
    )
    .execute(&base)
    .await
    .unwrap();
    let lu = banc
        .appel(Method::GET, "/api/base", None, Some(&helia))
        .await;
    assert_eq!(lu.statut, StatusCode::OK, "{:?}", lu.corps);
    let (detruite, nee_apres): (Option<i64>, i64) = sqlx::query_as(
        "select detruite_le, nee_le from couvees where planete = 'teide' and ruche = $1",
    )
    .bind(site)
    .fetch_one(&base)
    .await
    .unwrap();
    assert!(
        detruite.is_none() && nee_apres >= maintenant - 60 && nee_apres >= nee_le,
        "{detruite:?} {nee_apres} {nee_le} {maintenant}"
    );
    let refondee = stock(site).await.unwrap();
    assert_eq!(refondee.reines, Some(1));
    assert!(refondee.dotation >= portees - 1e-6 && refondee.trace_tient());

    // La planète perdue : ses couvées d'invasion débarquent ailleurs, prises sur ses stocks (unités et reines).
    let avant: f64 = sqlx::query_scalar(
        "select sum((stock->>'unites')::float8) from couvees where planete = 'teide' and stock is not null",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    let perdue = banc
        .appel(
            Method::POST,
            "/api/admin",
            Some(json!({ "type": "perdre_planete" })),
            Some(&helia),
        )
        .await;
    assert_eq!(perdue.statut, StatusCode::OK, "{:?}", perdue.corps);
    let envahisseurs: Vec<String> = sqlx::query_scalar(
        "select stock::text from couvees where planete <> 'teide' and essaim = 'teide'",
    )
    .fetch_all(&base)
    .await
    .unwrap();
    assert!(!envahisseurs.is_empty());
    let mut debarquees = 0.0;
    for s in &envahisseurs {
        let s: StockCouvee = serde_json::from_str(s).unwrap();
        assert_eq!(s.reines, Some(1));
        assert!(s.unites > 0.0);
        debarquees += s.unites;
    }
    let apres: f64 = sqlx::query_scalar(
        "select sum((stock->>'unites')::float8) from couvees where planete = 'teide' and stock is not null",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    // Entre les deux lectures, les bassins pondent (0,0025 unité par seconde) : sur une machine chargée, quelques secondes passent.
    assert!(
        (avant - apres - debarquees).abs() < 0.1,
        "{avant} {apres} {debarquees}"
    );
}

/// D1588 : la quête de la toxine. Une flotte porte la dose au nid et la verse : la horde de ce nid part vraiment vers la base,
/// prise à son stock ; le nid laisse son bastion tranquille pendant le répit (D1545) ; repoussée, l'étape est faite, une fois,
/// et rien n'est payé.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn la_toxine_reveille_un_nid(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_FINI};
    use moteur::flottes::{Flotte, Vaisseau};

    let banc = banc(base.clone());
    let d = moteur::donnees::donnees();
    let tom = banc.joueur_confirme("tom@exemple.fr", "Tom", MDP).await;
    let lu = banc.appel(Method::GET, "/api/base", None, Some(&tom)).await;
    assert_eq!(lu.statut, StatusCode::OK, "{:?}", lu.corps);
    // Pendant la prise en main, rien.
    let lire = || banc.appel(Method::GET, "/api/toxine", None, Some(&tom));
    let lu = lire().await;
    assert_eq!(lu.statut, StatusCode::OK, "{:?}", lu.corps);
    assert_eq!(lu.corps, json!({}));

    let maintenant: i64 = sqlx::query_scalar("select extract(epoch from now())::bigint")
        .fetch_one(&base)
        .await
        .unwrap();
    let (compte, texte): (uuid::Uuid, String) =
        sqlx::query_as("select compte_id, etat::text from bases where nom = 'Avant-poste de Tom'")
            .fetch_one(&base)
            .await
            .unwrap();
    let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
    etat.tutoriel = TUTO_FINI;
    etat.premiere_horde = true;
    etat.premiere_horde_le = Some(maintenant - 4 * 3600);
    let perimetre = moteur::types::IdBatiment::Perimetre;
    if !etat.installes.contains(&perimetre) {
        etat.installes.push(perimetre);
    }
    etat.tourelles = vec!["tourelle_magique_2".into(); 12];
    etat.entrepot
        .insert("perimetre:munitions_magique".into(), 5_000.0);
    // Un Buggy, arrêté devant un bastion.
    let mut f = Flotte::vide(d.carte.bastions[0].point);
    f.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
    etat.flottes = vec![f];
    // Sa première étape est faite : la dose suivante va à une couvée du front.
    etat.missions_faites.push("toxine_petite".into());
    let garder = |etat: &EtatBase| {
        sqlx::query("update bases set etat = $2::jsonb where compte_id = $1")
            .bind(compte)
            .bind(serde_json::to_string(etat).unwrap())
            .execute(&base)
    };
    garder(&etat).await.unwrap();
    // Toutes les Couveuses sont pleines, aucune horde en marche ; elles ne sortent pas d'elles-mêmes tout de suite.
    let remplir =
        "update couvees set stock = jsonb_build_object('unites', 1000000, 'dotation', 1000000, \
         'calcule_le', nee_le), sortie_le = $1 where planete = 'teide'";
    sqlx::query("delete from hordes")
        .execute(&base)
        .await
        .unwrap();
    sqlx::query(remplir)
        .bind(Some(maintenant + 86_400))
        .execute(&base)
        .await
        .unwrap();

    let lu = lire().await;
    assert_eq!(lu.statut, StatusCode::OK, "{:?}", lu.corps);
    assert_eq!(lu.corps.get("empeche"), None, "{:?}", lu.corps);
    let apercu = lu.corps["apercu"].clone();
    assert_eq!(apercu["mission"], json!("toxine_front"), "{:?}", lu.corps);
    let (bastion, ruche) = (apercu["bastion"][0].clone(), apercu["ruche"].clone());
    assert!(bastion.is_i64(), "{apercu:?}");
    assert!(apercu["delai_s"].as_i64() > Some(d.missions.toxine.reveil_s));
    // Lire ne fait partir personne.
    let en_marche = "select count(*) from hordes";
    let parties: i64 = sqlx::query_scalar(en_marche)
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!(parties, 0);

    // La mission marquée, le nid ne change plus. La flotte y est arrêtée, la dose à bord.
    let action =
        |a: serde_json::Value| banc.appel(Method::POST, "/api/base/action", Some(a), Some(&tom));
    let marquee = action(json!({ "type": "suivre_mission", "mission": "toxine_front" })).await;
    assert_eq!(marquee.statut, StatusCode::OK, "{:?}", marquee.corps);
    assert_eq!(marquee.corps["etat"]["toxine"]["nid"], ruche);
    let texte: String = sqlx::query_scalar("select etat::text from bases where compte_id = $1")
        .bind(compte)
        .fetch_one(&base)
        .await
        .unwrap();
    let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
    let mission = d.missions.missions.iter().find(|m| m.id == "toxine_front");
    // Les couvées de la planète ne sont que dans la réponse du serveur, pas dans la base enregistrée.
    let recue: EtatBase = serde_json::from_value(marquee.corps["etat"].clone()).unwrap();
    let mission = moteur::missions::situer(d, &recue, mission.unwrap(), maintenant);
    let nid = mission.unwrap().livraison;
    etat.flottes[0].mission = Some("toxine_front".into());
    etat.flottes[0].trajet = None;
    let chez_lui = etat.flottes[0].position;
    garder(&etat).await.unwrap();
    let livrer = json!({ "type": "livrer", "flotte": 0 });
    let refus = action(livrer.clone()).await;
    assert_eq!(
        refus.corps["erreur"],
        json!("pas_sur_place"),
        "{:?}",
        refus.corps
    );
    assert_ne!(chez_lui, nid);
    etat.flottes[0].position = nid;
    garder(&etat).await.unwrap();
    let fait = action(livrer.clone()).await;
    assert_eq!(fait.statut, StatusCode::OK, "{:?}", fait.corps);
    let vague = &fait.corps["etat"]["vague"];
    assert_eq!(vague["ruche"], ruche);
    assert_eq!(
        vague["toxine"],
        json!({ "mission": "toxine_front", "bastion": bastion })
    );
    assert_eq!(
        fait.corps["etat"]["flottes"][0].get("mission"),
        Some(&json!(null))
    );
    let (cible, dose, soulage, par): (String, String, Option<i32>, Option<uuid::Uuid>) =
        sqlx::query_as(
            "select cible, toxine, soulage, reveillee_par from hordes where ruche = $1 and toxine is not null",
        )
        .bind(ruche.as_i64().unwrap() as i32)
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!(cible, format!("base:{compte}"));
    assert_eq!(dose, "toxine_front");
    assert_eq!(soulage.map(i64::from), bastion.as_i64());
    assert_eq!(par, Some(compte));
    // Une seule à la fois.
    let lu = lire().await;
    assert_eq!(lu.corps["empeche"], json!("attaque"), "{:?}", lu.corps);

    // Le nid ne frappe pas son bastion pendant le répit ; il recommence après.
    let frappes = "select count(*) from hordes where ruche = $1 and cible like 'bastion:%'";
    let repit = (d.missions.toxine.repit_h * 3600.0) as i64;
    for (recule, attendu) in [(d.missions.toxine.reveil_s + 1, false), (repit + 60, true)] {
        sqlx::query("delete from hordes where toxine is null")
            .execute(&base)
            .await
            .unwrap();
        sqlx::query("update hordes set depart = depart - $1")
            .bind(recule)
            .execute(&base)
            .await
            .unwrap();
        sqlx::query(remplir)
            .bind(None::<i64>)
            .execute(&base)
            .await
            .unwrap();
        banc.appel(Method::GET, "/api/base", None, Some(&tom)).await;
        let n: i64 = sqlx::query_scalar(frappes)
            .bind(ruche.as_i64().unwrap() as i32)
            .fetch_one(&base)
            .await
            .unwrap();
        assert_eq!(n > 0, attendu, "{recule} s après le départ");
    }

    // Elle arrive (réduite à une unité : l'issue ne dépend pas de l'équilibrage) : le combat, puis l'étape faite, une fois.
    for ordre in [
        "update hordes set arrivee = $2, unites = '[[\"gru\", 1]]' where reveillee_par = $1",
        "update bases set etat = jsonb_set(jsonb_set(etat, '{vague,arrivee}', to_jsonb($2::bigint)), \
         '{vague,unites}', '[[\"gru\", 1]]') \
         || jsonb_build_object('calcule_le', $2::bigint - 60) where compte_id = $1",
    ] {
        sqlx::query(ordre)
            .bind(compte)
            .bind(maintenant - 1)
            .execute(&base)
            .await
            .unwrap();
    }
    for _ in 0..2 {
        // Une action avance la base jusqu'à maintenant : la vague s'y joue.
        let ordre = fait.corps["etat"]["centrale"]["priorites"].clone();
        let lu = action(json!({ "type": "ordre_combustibles", "ordre": ordre })).await;
        assert_eq!(lu.statut, StatusCode::OK, "{:?}", lu.corps);
        let etat = &lu.corps["etat"];
        let faites = etat["missions_faites"].as_array().unwrap().iter();
        assert_eq!(
            faites.filter(|m| **m == json!("toxine_front")).count(),
            1,
            "{:?}",
            etat["journal"]
        );
        let issues: Vec<_> = etat["journal"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|m| m["quoi"]["type"] == json!("nid_reveille"))
            .collect();
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0]["quoi"]["repoussee"], json!(true));
        assert_eq!(issues[0]["quoi"]["bastion"], bastion);
    }
    let lu = lire().await;
    assert_eq!(
        lu.corps["apercu"]["mission"],
        json!("toxine_mere"),
        "{:?}",
        lu.corps
    );
}

/// D896, D898, D900 : les couvées pleines lancent leurs hordes (vers un bastion en service ou une base), les hordes
/// arrivées sur un bastion sont comptées une fois avec leurs dégâts, et une horde vers la base devient sa vague.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn les_hordes_de_l_essaim(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_FINI};

    let banc = banc(base.clone());
    let tom = banc.joueur_confirme("tom@exemple.fr", "Tom", MDP).await;
    let lu = banc.appel(Method::GET, "/api/base", None, Some(&tom)).await;
    assert_eq!(lu.statut, StatusCode::OK, "{:?}", lu.corps);
    let d = moteur::donnees::donnees();
    let (compte, texte): (uuid::Uuid, String) =
        sqlx::query_as("select compte_id, etat::text from bases where nom = 'Avant-poste de Tom'")
            .fetch_one(&base)
            .await
            .unwrap();
    let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
    etat.tutoriel = TUTO_FINI;
    sqlx::query("update bases set etat = $2::jsonb where compte_id = $1")
        .bind(compte)
        .bind(serde_json::to_string(&etat).unwrap())
        .execute(&base)
        .await
        .unwrap();
    // Toutes les Couveuses sont pleines (D1320 : un stock qui suffit à toutes leurs hordes).
    let remplir =
        "update couvees set stock = jsonb_build_object('unites', 1000000, 'dotation', 1000000, \
         'calcule_le', nee_le), sortie_le = null where planete = 'teide'";
    let vers_la_base = "select count(*) from hordes where cible like 'base:%'";
    let premiere = "update bases set etat = etat || jsonb_build_object('premiere_horde', true, \
         'premiere_horde_le', $2::bigint) where compte_id = $1";
    let maintenant: i64 = sqlx::query_scalar("select extract(epoch from now())::bigint")
        .fetch_one(&base)
        .await
        .unwrap();
    // D938 : une horde sur vingt frappe un Superviseur à la place de la base, selon la seconde de son départ : l'Esprit
    // l'interdit ici (ordre E2), sinon cet essai échoue au hasard.
    sqlx::query(
        "insert into ordres_camps (planete, camp, ordres, donne_le, expire_le) \
         values ('teide', 'esprit', '{\"superviseurs\": 0}', $1, $1 + 86400)",
    )
    .bind(maintenant)
    .execute(&base)
    .await
    .unwrap();
    // D1368 : une horde vient d'arriver : aucune autre ne part tout de suite ; un jour après, il en vient toujours une.
    for (depuis_h, attendues) in [(0_i64, 0_i64), (24, 1)] {
        sqlx::query("delete from hordes")
            .execute(&base)
            .await
            .unwrap();
        sqlx::query(premiere)
            .bind(compte)
            .bind(maintenant - depuis_h * 3600)
            .execute(&base)
            .await
            .unwrap();
        sqlx::query(remplir).execute(&base).await.unwrap();
        // D1589 : quatre lectures arrivées ensemble (deux onglets, deux colons) ne lancent qu'une fois la même horde.
        let lire = || banc.appel(Method::GET, "/api/base", None, Some(&tom));
        tokio::join!(lire(), lire(), lire(), lire());
        let visees: i64 = sqlx::query_scalar(vers_la_base)
            .fetch_one(&base)
            .await
            .unwrap();
        assert_eq!(visees, attendues, "{depuis_h} h après la dernière");
    }
    sqlx::query("delete from hordes")
        .execute(&base)
        .await
        .unwrap();
    sqlx::query(remplir).execute(&base).await.unwrap();
    let lu = banc.appel(Method::GET, "/api/base", None, Some(&tom)).await;
    assert_eq!(lu.statut, StatusCode::OK, "{:?}", lu.corps);
    let hordes: Vec<(String, String, String, i64, i64)> = sqlx::query_as(
        "select cible, unites::text, chemin::text, depart, arrivee from hordes where planete = 'teide'",
    )
    .fetch_all(&base)
    .await
    .unwrap();
    assert!(!hordes.is_empty());
    assert!(
        hordes.iter().any(|h| h.0.starts_with("base:")),
        "sa base est visée : {:?}",
        hordes.iter().map(|h| &h.0).collect::<Vec<_>>()
    );
    for (cible, unites, chemin, depart, arrivee) in &hordes {
        assert!(arrivee > depart, "{cible}");
        assert!(
            unites.len() > 2 && chemin.len() > 2,
            "{cible} {unites} {chemin}"
        );
        if let Some(rang) = cible.strip_prefix("bastion:") {
            let rang: usize = rang.parse().unwrap();
            assert!(moteur::hordes::proche_du_nid(d, rang), "{rang}");
        } else if let Some(rang) = cible.strip_prefix("superviseur:") {
            // D938 : une horde qui viserait une base frappe parfois (tirage selon l'heure) un Superviseur.
            let rang: usize = rang.parse().unwrap();
            assert!(rang < d.carte.superviseurs.len(), "{cible}");
        } else {
            assert!(cible.starts_with("base:"), "{cible}");
        }
    }
    assert!(lu.corps["etat"]["hordes"]
        .as_array()
        .is_some_and(|h| !h.is_empty()));
    // D901 : les couvées sans rien à attaquer à leur portée dorment, Couveuse en pause ; elles ne lancent rien.
    let (dorment, lancent): (i64, i64) = sqlx::query_as(
        "select count(*) filter (where c.pause_le is not null), \
         count(*) filter (where c.pause_le is not null and exists \
           (select 1 from hordes h where h.planete = c.planete and h.ruche = c.ruche)) \
         from couvees c where c.planete = 'teide'",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    assert!(dorment > 0);
    assert_eq!(lancent, 0);

    // Les hordes arrivent sur les bastions : comptées une fois, avec leurs dégâts (D898).
    let vers_bastions = hordes
        .iter()
        .filter(|h| h.0.starts_with("bastion:"))
        .count();
    assert!(vers_bastions > 0);
    let derniere: i64 = sqlx::query_scalar("select max(id) from hordes")
        .fetch_one(&base)
        .await
        .unwrap();
    sqlx::query("update hordes set depart = depart - 100, arrivee = depart - 99 where cible like 'bastion:%'")
        .execute(&base)
        .await
        .unwrap();
    let lu = banc.appel(Method::GET, "/api/base", None, Some(&tom)).await;
    assert_eq!(lu.statut, StatusCode::OK, "{:?}", lu.corps);
    let (restent, comptees): (i64, i64) = sqlx::query_as(
        "select count(*) filter (where not appliquee), count(degats) from hordes \
         where planete = 'teide' and cible like 'bastion:%' and id <= $1",
    )
    .bind(derniere)
    .fetch_one(&base)
    .await
    .unwrap();
    assert_eq!((restent, comptees as usize), (0, vers_bastions));
    // D1320 (lot L1) : les hordes sont parties avec des unités du stock, et chaque combat est au registre : ce qui est
    // parti est mort ou rentre, rien n'apparaît ni ne disparaît.
    let (parties, mortes, rentrees): (f64, f64, f64) = sqlx::query_as(
        "select coalesce(sum(quantite) filter (where cause = 'depart_horde'), 0), \
         coalesce(sum(quantite) filter (where cause = 'mort_horde'), 0), \
         coalesce(sum(quantite) filter (where cause = 'retour_horde'), 0) \
         from etat_registre where planete = 'teide' and objet = 'unites_essaim'",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    assert!(
        parties > 0.0 && mortes + rentrees > 0.0,
        "{parties} {mortes} {rentrees}"
    );
    let stocks: Vec<String> = sqlx::query_scalar(
        "select stock::text from couvees where planete = 'teide' and stock is not null",
    )
    .fetch_all(&base)
    .await
    .unwrap();
    let stocks: Vec<moteur::couvees::StockCouvee> = stocks
        .iter()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    assert!(stocks.iter().all(|s| s.trace_tient()));
    assert!(stocks.iter().any(|s| s.parties > 0.0));
    assert!(stocks
        .iter()
        .any(|s| s.mortes > 0.0 || !s.retours.is_empty()));
    // D1321 (lot L2) : un colon frappe une couvée : sa garde tuée et ses tourelles tombées sortent de son stock.
    let (ruche, avant): (i32, String) = sqlx::query_as(
        "select ruche, stock::text from couvees where planete = 'teide' and stock is not null \
         and detruite_le is null order by ruche limit 1",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    let avant: moteur::couvees::StockCouvee = serde_json::from_str(&avant).unwrap();
    let texte: String = sqlx::query_scalar("select etat::text from bases where compte_id = $1")
        .bind(compte)
        .fetch_one(&base)
        .await
        .unwrap();
    let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
    etat.coups_couvees.push(moteur::combat::Coup {
        ruche: ruche as usize,
        instant: etat.calcule_le,
        degats: 0.0,
        detruite: false,
        garde_mortes: 3.0,
        tourelles_perdues: 1,
    });
    sqlx::query("update bases set etat = $2::jsonb where compte_id = $1")
        .bind(compte)
        .bind(serde_json::to_string(&etat).unwrap())
        .execute(&base)
        .await
        .unwrap();
    let lu = banc.appel(Method::GET, "/api/base", None, Some(&tom)).await;
    assert_eq!(lu.statut, StatusCode::OK, "{:?}", lu.corps);
    let apres: String = sqlx::query_scalar(
        "select stock::text from couvees where planete = 'teide' and ruche = $1",
    )
    .bind(ruche)
    .fetch_one(&base)
    .await
    .unwrap();
    let apres: moteur::couvees::StockCouvee = serde_json::from_str(&apres).unwrap();
    assert_eq!(apres.garde_mortes, avant.garde_mortes + 3.0);
    assert_eq!(apres.tourelles_perdues, avant.tourelles_perdues + 1);
    assert!(apres.trace_tient());
    // La base voit la garde et les tourelles de la couvée (celles de son stock).
    assert!(lu.corps["etat"]["couvees"][ruche.to_string()]["garde"].is_number());
    let front = banc
        .appel(Method::GET, "/api/front", None, Some(&tom))
        .await;
    assert_eq!(front.statut, StatusCode::OK, "{:?}", front.corps);
    let coups: usize = front
        .corps
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b["coups"].as_array().map_or(0, Vec::len))
        .sum();
    assert_eq!(coups, vers_bastions.min(10 * d.carte.bastions.len()));

    // D900 : un barrage cède pendant la marche d'une horde au sol : elle repart du point atteint.
    let maintenant = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let vers = d.carte.bastions[0].point;
    let (chemin, arrivee) =
        moteur::hordes::tracer(d, &[], d.carte.ruches[0], vers, false, maintenant - 600).unwrap();
    let id: i64 = sqlx::query_scalar(
        "insert into hordes (planete, ruche, cible, aerienne, unites, chemin, depart, arrivee, appliquee) \
         values ('teide', 0, 'bastion:0', false, '[[\"gru\", 3]]', $1::jsonb, $2, $3, false) returning id",
    )
    .bind(serde_json::to_string(&chemin).unwrap())
    .bind(maintenant - 600)
    .bind(arrivee)
    .fetch_one(&base)
    .await
    .unwrap();
    sqlx::query(
        "insert into barrages_rompus (planete, barrage, debut, fin) values ('teide', 1, $1, $2)",
    )
    .bind(maintenant - 10)
    .bind(maintenant + 86_400)
    .execute(&base)
    .await
    .unwrap();
    let lu = banc.appel(Method::GET, "/api/base", None, Some(&tom)).await;
    assert_eq!(lu.statut, StatusCode::OK, "{:?}", lu.corps);
    let trace: Option<i64> = sqlx::query_scalar("select trace_le from hordes where id = $1")
        .bind(id)
        .fetch_one(&base)
        .await
        .unwrap();
    assert!(trace.is_some_and(|t| t >= maintenant - 10), "{trace:?}");

    // D1554 : le bastion tombe pendant qu'elle marche sur lui : elle ne va plus vers une ruine. Un autre bastion l'attire,
    // ou elle rentre à sa couvée ; par les airs aussi.
    sqlx::query(
        "update bastions set tombe_le = $1, etat_pct = 0 where planete = 'teide' and bastion = 0",
    )
    .bind(maintenant - 5)
    .execute(&base)
    .await
    .unwrap();
    let air: i64 = sqlx::query_scalar(
        "insert into hordes (planete, ruche, cible, aerienne, unites, chemin, depart, arrivee, appliquee) \
         values ('teide', 0, 'bastion:0', true, '[[\"gru\", 3]]', $1::jsonb, $2, $3, false) returning id",
    )
    .bind(
        serde_json::to_string(&moteur::trajets::voler(d.carte.ruches[0], vers, &[])).unwrap(),
    )
    .bind(maintenant - 60)
    .bind(maintenant + 7_200)
    .fetch_one(&base)
    .await
    .unwrap();
    let lu = banc.appel(Method::GET, "/api/base", None, Some(&tom)).await;
    assert_eq!(lu.statut, StatusCode::OK, "{:?}", lu.corps);
    for h in [id, air] {
        let (cible, arrivee): (String, i64) =
            sqlx::query_as("select cible, arrivee from hordes where id = $1")
                .bind(h)
                .fetch_one(&base)
                .await
                .unwrap();
        assert_ne!(cible, "bastion:0");
        assert!(
            cible == "retour:0" || cible.starts_with("bastion:"),
            "{cible}"
        );
        assert!(arrivee > maintenant, "{arrivee}");
    }

    // Une horde vers la base de Tom devient sa vague, avec ses unités. Le barrage rompu plus haut est refermé : sinon
    // il retrace aussi cette horde (partie avant la rupture), et son arrivée dépend du chemin du jour (eau, saison).
    sqlx::query("delete from barrages_rompus where planete = 'teide'")
        .execute(&base)
        .await
        .unwrap();
    sqlx::query("delete from hordes where cible = $1")
        .bind(format!("base:{compte}"))
        .execute(&base)
        .await
        .unwrap();
    sqlx::query("update bases set etat = etat - 'vague' where compte_id = $1")
        .bind(compte)
        .execute(&base)
        .await
        .unwrap();
    sqlx::query(
        "insert into hordes (planete, ruche, cible, aerienne, unites, chemin, depart, arrivee) \
         values ('teide', 0, $1, false, '[[\"gru\", 3]]', '[[0, 0, 0], [10, 0, 10]]', $2, $3)",
    )
    .bind(format!("base:{compte}"))
    .bind(maintenant - 60)
    .bind(maintenant + 3600)
    .execute(&base)
    .await
    .unwrap();
    let lu = banc.appel(Method::GET, "/api/base", None, Some(&tom)).await;
    assert_eq!(lu.statut, StatusCode::OK, "{:?}", lu.corps);
    let vague = &lu.corps["etat"]["vague"];
    assert_eq!(vague["unites"], json!([["gru", 3]]), "{vague:?}");
    assert_eq!(vague["arrivee"].as_i64(), Some(maintenant + 3600));

    // D1523 : lire n'enregistre pas la base ; la vague est encore là à chaque lecture, et une action la garde.
    for _ in 0..2 {
        let lu = banc.appel(Method::GET, "/api/base", None, Some(&tom)).await;
        let vague = &lu.corps["etat"]["vague"];
        assert_eq!(vague["unites"], json!([["gru", 3]]), "{vague:?}");
    }
    let ordre = lu.corps["etat"]["centrale"]["priorites"].clone();
    let action = json!({ "type": "ordre_combustibles", "ordre": ordre });
    let fait = banc
        .appel(Method::POST, "/api/base/action", Some(action), Some(&tom))
        .await;
    assert_eq!(fait.statut, StatusCode::OK, "{:?}", fait.corps);
    let gardee: Option<i64> = sqlx::query_scalar(
        "select (etat->'vague'->>'arrivee')::bigint from bases where compte_id = $1",
    )
    .bind(compte)
    .fetch_one(&base)
    .await
    .unwrap();
    assert_eq!(gardee, Some(maintenant + 3600));
    // Jouée, elle ne revient pas : la base enregistrée a dépassé son heure.
    sqlx::query("update bases set etat = jsonb_set(etat - 'vague', '{calcule_le}', to_jsonb($2::bigint)) where compte_id = $1")
        .bind(compte)
        .bind(maintenant + 3601)
        .execute(&base)
        .await
        .unwrap();
    let lu = banc.appel(Method::GET, "/api/base", None, Some(&tom)).await;
    assert!(
        lu.corps["etat"]["vague"].is_null(),
        "{:?}",
        lu.corps["etat"]["vague"]
    );
}

/// D920, D936 : chaque Superviseur repère avec le Radar de sa région, monté par les projets de la Capitale (table des
/// chantiers, clé `radar@{région}`) ; les autres régions et les autres planètes gardent le leur.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn le_radar_vient_du_chantier_de_la_region(base: PgPool) {
    let mut connexion = base.acquire().await.unwrap();
    let r = serveur::superviseurs::regles();
    let depart = r.chance_reperage(r.niveau_radar(0));
    let avant = serveur::superviseurs::regles_radar(&mut connexion, "teide")
        .await
        .unwrap();
    assert_eq!(avant.chance_de(0), depart);
    let teide = moteur::donnees::donnees_de("teide");
    let region = moteur::regions::du_superviseur(teide, 0).unwrap();
    sqlx::query(
        "insert into chantiers (planete, id, niveau, tx, quantite) values ('teide', $1, 3, 0, 0)",
    )
    .bind(moteur::regions::cle("radar", &region))
    .execute(&base)
    .await
    .unwrap();
    let apres = serveur::superviseurs::regles_radar(&mut connexion, "teide")
        .await
        .unwrap();
    assert_eq!(apres.chance_de(0), r.chance_reperage(40));
    let autre = (0..teide.carte.superviseurs.len())
        .find(|&k| moteur::regions::du_superviseur(teide, k).as_deref() != Some(region.as_str()))
        .unwrap();
    assert_eq!(apres.chance_de(autre), depart);
    let aliare = serveur::superviseurs::regles_radar(&mut connexion, "aliare")
        .await
        .unwrap();
    assert_eq!(aliare.chance_de(0), depart);
}

/// D949 : Helia emballe munitions et plaques dans un paquet (tout ou rien, payé) ; Varek ne voit ni ne défait le
/// colis d'Helia ; Helia le défait et tout revient. L'historique est écrit par la base de données, et rien ne
/// s'efface ni ne se réécrit.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn les_colis_et_leur_historique(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_LIBRE};

    let banc = banc(base.clone());
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let varek = banc.joueur_confirme("varek@exemple.fr", "Varek", MDP).await;
    for cookie in [&helia, &varek] {
        let lue = banc
            .appel(Method::GET, "/api/base", None, Some(cookie))
            .await;
        assert_eq!(lue.statut, StatusCode::OK);
    }
    for nom in ["Avant-poste de Helia", "Avant-poste de Varek"] {
        let (id, texte): (uuid::Uuid, String) =
            sqlx::query_as("select id, etat::text from bases where nom = $1")
                .bind(nom)
                .fetch_one(&base)
                .await
                .unwrap();
        let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
        etat.tutoriel = TUTO_LIBRE;
        etat.tx = 1_000;
        etat.commandes.clear();
        etat.ajouter("munitions_normale", 300.0);
        etat.ajouter("plaque", 10.0);
        sqlx::query("update bases set etat = $2::jsonb where id = $1")
            .bind(id)
            .bind(serde_json::to_string(&etat).unwrap())
            .execute(&base)
            .await
            .unwrap();
    }
    let prix = moteur::donnees::donnees().ligues.colis.tailles[0].prix_tx;
    // Pas assez de plaques : rien n'est pris, rien n'est payé.
    donner_packageur(&base).await;
    let rate = banc
        .appel(
            Method::POST,
            "/api/colis/emballer",
            Some(json!({ "contenu": { "munitions_normale": 200.0, "plaque": 11.0 } })),
            Some(&helia),
        )
        .await;
    assert_eq!(rate.statut, StatusCode::UNPROCESSABLE_ENTITY);
    donner_packageur(&base).await;
    let fait = banc
        .appel(
            Method::POST,
            "/api/colis/emballer",
            Some(json!({ "contenu": { "munitions_normale": 200.0, "plaque": 4.0 } })),
            Some(&helia),
        )
        .await;
    assert_eq!(fait.statut, StatusCode::OK, "{:?}", fait.corps);
    assert_eq!(fait.corps["etat"]["entrepot"]["munitions_normale"], 100.0);
    assert_eq!(fait.corps["etat"]["entrepot"]["plaque"], 6.0);
    assert_eq!(fait.corps["etat"]["tx"], 1_000 - prix);
    assert!(a_le_badge(&fait.corps, "trop_de_ruban"), "D1748");
    let liste = banc
        .appel(Method::GET, "/api/colis", None, Some(&helia))
        .await;
    assert_eq!(liste.statut, StatusCode::OK, "{:?}", liste.corps);
    let colis = &liste.corps["colis"][0];
    assert_eq!(colis["etat"], "pret");
    assert_eq!(colis["contenu"]["munitions_normale"], 200.0);
    assert_eq!(colis["historique"][0]["evenement"], "emballe");
    assert_eq!(colis["historique"][0]["acteur"], "Avant-poste de Helia");
    let id = colis["id"].as_str().unwrap().to_string();
    // Varek ne le voit pas, et ne le défait pas.
    let chez_varek = banc
        .appel(Method::GET, "/api/colis", None, Some(&varek))
        .await;
    assert_eq!(chez_varek.corps["colis"].as_array().unwrap().len(), 0);
    let vol = banc
        .appel(
            Method::POST,
            "/api/colis/deballer",
            Some(json!({ "colis": id })),
            Some(&varek),
        )
        .await;
    assert_eq!(vol.statut, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(vol.corps["erreur"], "colis_absent", "{:?}", vol.corps);
    let defait = banc
        .appel(
            Method::POST,
            "/api/colis/deballer",
            Some(json!({ "colis": id })),
            Some(&helia),
        )
        .await;
    assert_eq!(defait.statut, StatusCode::OK, "{:?}", defait.corps);
    assert_eq!(defait.corps["etat"]["entrepot"]["munitions_normale"], 300.0);
    assert_eq!(defait.corps["etat"]["entrepot"]["plaque"], 10.0);
    // Une seconde fois : il n'y a plus rien à défaire.
    let encore = banc
        .appel(
            Method::POST,
            "/api/colis/deballer",
            Some(json!({ "colis": id })),
            Some(&helia),
        )
        .await;
    assert_eq!(encore.statut, StatusCode::UNPROCESSABLE_ENTITY);
    let etapes: Vec<(String, String)> =
        sqlx::query_as("select evenement, etat from colis_historique order by id")
            .fetch_all(&base)
            .await
            .unwrap();
    assert_eq!(
        etapes,
        vec![
            ("emballe".to_string(), "pret".to_string()),
            ("deballe".to_string(), "deballe".to_string())
        ]
    );
    // Rien ne s'efface, rien ne se réécrit.
    assert!(sqlx::query("delete from colis")
        .execute(&base)
        .await
        .is_err());
    assert!(sqlx::query("delete from colis_historique")
        .execute(&base)
        .await
        .is_err());
    assert!(sqlx::query("update colis_historique set detail = 'x'")
        .execute(&base)
        .await
        .is_err());
}

/// D950 : Helia porte un colis à la gare pour Varek ; Toren (Logistic) prend la course, la livre dans le délai et est
/// payé à sa prochaine action ; seul Varek le fait chercher. Une course confiée au service public et jamais retirée
/// part à la seconde main ; une course annulée rend le prix et le colis attend l'expéditeur à la gare de départ.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn les_courses_de_gare_en_gare(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_LIBRE};
    use moteur::types::Ligue;

    let banc = banc(base.clone());
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let varek = banc.joueur_confirme("varek@exemple.fr", "Varek", MDP).await;
    let toren = banc.joueur_confirme("toren@exemple.fr", "Toren", MDP).await;
    for cookie in [&helia, &varek, &toren] {
        let lue = banc
            .appel(Method::GET, "/api/base", None, Some(cookie))
            .await;
        assert_eq!(lue.statut, StatusCode::OK);
    }
    for (nom, logistic) in [
        ("Avant-poste de Helia", false),
        ("Avant-poste de Varek", false),
        ("Avant-poste de Toren", true),
    ] {
        let (id, texte): (uuid::Uuid, String) =
            sqlx::query_as("select id, etat::text from bases where nom = $1")
                .bind(nom)
                .fetch_one(&base)
                .await
                .unwrap();
        let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
        etat.tutoriel = TUTO_LIBRE;
        etat.tx = 1_000;
        etat.commandes.clear();
        etat.ajouter("munitions_normale", 300.0);
        etat.ajouter("plaque", 10.0);
        if logistic {
            etat.ligue = Some(Ligue::Logistic);
            // D1520 : le but « ligue » du carnet, déjà payé.
            etat.carnet.push("ligue".into());
            // D1403 : sa Gare, d'où il gère son train.
            if !etat.installes.contains(&moteur::types::IdBatiment::Gare) {
                etat.installes.push(moteur::types::IdBatiment::Gare);
            }
            etat.ajouter("locomotive", 1.0);
            etat.ajouter("wagon", 2.0);
            // D1152 : le train d'un Logistic brûle son carburant, pris à l'Entrepôt.
            etat.ajouter("carburant", 2_000.0);
        }
        sqlx::query("update bases set etat = $2::jsonb where id = $1")
            .bind(id)
            .bind(serde_json::to_string(&etat).unwrap())
            .execute(&base)
            .await
            .unwrap();
    }
    let vider_quais = || async {
        sqlx::query("update bases set etat = jsonb_set(etat, '{commandes}', '[]')")
            .execute(&base)
            .await
            .unwrap();
    };
    let d = moteur::donnees::donnees();
    let prix_colis = d.ligues.colis.tailles[0].prix_tx;
    let normale = d.ligues.courses.urgence("normale").unwrap().prix_tx;
    donner_packageur(&base).await;
    let emballer = |cookie: String, kg: f64| {
        let banc = &banc;
        async move {
            let r = banc
                .appel(
                    Method::POST,
                    "/api/colis/emballer",
                    Some(json!({ "contenu": { "munitions_normale": kg } })),
                    Some(&cookie),
                )
                .await;
            assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
            let liste = banc
                .appel(Method::GET, "/api/colis", None, Some(&cookie))
                .await;
            liste.corps["colis"]
                .as_array()
                .unwrap()
                .iter()
                .find(|c| c["etat"] == "pret")
                .unwrap()["id"]
                .as_str()
                .unwrap()
                .to_string()
        }
    };
    let courses = |cookie: String| {
        let banc = &banc;
        async move {
            let r = banc
                .appel(Method::GET, "/api/courses", None, Some(&cookie))
                .await;
            assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
            r.corps
        }
    };
    let service = banc
        .appel(
            Method::POST,
            "/api/base/action",
            Some(json!({ "type": "mettre_train_en_service", "wagons": 2 })),
            Some(&toren),
        )
        .await;
    assert_eq!(service.statut, StatusCode::OK, "{:?}", service.corps);

    // 1. Helia emballe 100 kg de munitions et les porte à la gare pour Varek, en course normale.
    let colis = emballer(helia.clone(), 100.0).await;
    let vue = courses(helia.clone()).await;
    let depart = vue["gare"].as_str().unwrap().to_string();
    let arrivee = vue["gares"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g.as_str().unwrap().to_string())
        .find(|g| *g != depart)
        .unwrap();
    flotte_a_la_base(&base, "Avant-poste de Helia").await;
    let meme_gare = banc
        .appel(
            Method::POST,
            "/api/courses/expedier",
            Some(
                json!({ "flotte": 1, "colis": colis, "urgence": "normale", "gare_arrivee": depart,
                "retrait": "colon", "retrait_colon": "Avant-poste de Varek" }),
            ),
            Some(&helia),
        )
        .await;
    assert_eq!(meme_gare.statut, StatusCode::UNPROCESSABLE_ENTITY);
    flotte_a_la_base(&base, "Avant-poste de Helia").await;
    let expedie = banc
        .appel(
            Method::POST,
            "/api/courses/expedier",
            Some(
                json!({ "flotte": 1, "colis": colis, "urgence": "normale", "gare_arrivee": arrivee,
                "retrait": "colon", "retrait_colon": "Avant-poste de Varek" }),
            ),
            Some(&helia),
        )
        .await;
    assert_eq!(expedie.statut, StatusCode::OK, "{:?}", expedie.corps);
    assert_eq!(expedie.corps["etat"]["tx"], 1_000 - prix_colis - normale);
    // Le cargo est arrivé à la gare : la course s'ouvre.
    sqlx::query("update courses set depose_le = extract(epoch from now())::bigint - 10")
        .execute(&base)
        .await
        .unwrap();
    let chez_toren = courses(toren.clone()).await;
    let course = chez_toren["courses"][0].clone();
    assert_eq!(course["etat"], "ouverte", "{course:?}");
    assert!(course.get("contenu").is_none());
    let id = course["id"].as_str().unwrap().to_string();
    // Varek n'a pas de train ; Helia change qui peut retirer, puis revient à Varek.
    let sans_train = banc
        .appel(
            Method::POST,
            "/api/courses/prendre",
            Some(json!({ "course": id })),
            Some(&varek),
        )
        .await;
    assert_eq!(sans_train.statut, StatusCode::UNPROCESSABLE_ENTITY);
    for retrait in [
        json!({ "course": id, "retrait": "planete" }),
        json!({ "course": id, "retrait": "colon", "retrait_colon": "Avant-poste de Varek" }),
    ] {
        let r = banc
            .appel(
                Method::POST,
                "/api/courses/retrait",
                Some(retrait),
                Some(&helia),
            )
            .await;
        assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    }
    // 2. Toren la prend ; Helia ne l'annule plus.
    let pris = banc
        .appel(
            Method::POST,
            "/api/courses/prendre",
            Some(json!({ "course": id })),
            Some(&toren),
        )
        .await;
    assert_eq!(pris.statut, StatusCode::OK, "{:?}", pris.corps);
    let tx_toren = pris.corps["etat"]["tx"].as_i64().unwrap();
    let deux_fois = banc
        .appel(
            Method::POST,
            "/api/courses/prendre",
            Some(json!({ "course": id })),
            Some(&toren),
        )
        .await;
    assert_eq!(deux_fois.corps["erreur"], "course_prise");
    let trop_tard = banc
        .appel(
            Method::POST,
            "/api/courses/annuler",
            Some(json!({ "course": id })),
            Some(&helia),
        )
        .await;
    assert_eq!(trop_tard.statut, StatusCode::UNPROCESSABLE_ENTITY);
    // 3. Le train arrive dans le délai : Varek voit le colis, Helia ne le retire pas, Varek le fait chercher.
    sqlx::query("update courses set arrivee = charge_le where etat = 'prise'")
        .execute(&base)
        .await
        .unwrap();
    let chez_varek = courses(varek.clone()).await;
    let pour_varek = chez_varek["courses"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == id.as_str())
        .unwrap()
        .clone();
    assert_eq!(
        (pour_varek["etat"].clone(), pour_varek["pour_moi"].clone()),
        (json!("arrivee"), json!(true))
    );
    let pas_helia = banc
        .appel(
            Method::POST,
            "/api/courses/retirer",
            Some(json!({ "course": id })),
            Some(&helia),
        )
        .await;
    assert_eq!(pas_helia.corps["erreur"], "retrait_interdit");
    let retire = banc
        .appel(
            Method::POST,
            "/api/courses/retirer",
            Some(json!({ "course": id })),
            Some(&varek),
        )
        .await;
    assert_eq!(retire.statut, StatusCode::OK, "{:?}", retire.corps);
    let cargo = retire.corps["etat"]["commandes"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()
        .clone();
    assert_eq!(
        (cargo["compagnie"].clone(), cargo["objet"].clone()),
        (json!("gare"), json!("munitions_normale"))
    );
    // Toren est payé à sa prochaine action (un colis emballé), une seule fois.
    donner_packageur(&base).await;
    let action = banc
        .appel(
            Method::POST,
            "/api/colis/emballer",
            Some(json!({ "contenu": { "plaque": 1.0 } })),
            Some(&toren),
        )
        .await;
    assert_eq!(action.statut, StatusCode::OK, "{:?}", action.corps);
    assert_eq!(action.corps["etat"]["tx"], tx_toren - prix_colis + normale);
    let etapes: Vec<String> = sqlx::query_scalar(
        "select evenement from colis_historique where colis = $1::uuid order by id",
    )
    .bind(&colis)
    .fetch_all(&base)
    .await
    .unwrap();
    assert_eq!(
        etapes,
        [
            "emballe",
            "porte_a_la_gare",
            "en_gare_depart",
            "retrait_change",
            "retrait_change",
            "pris_par_train",
            "livre_en_gare",
            "retire"
        ]
    );

    // 4. Confiée au service public, jamais retirée : la seconde main, le prix au Trésor.
    vider_quais().await;
    let tresor_avant: i64 =
        sqlx::query_scalar("select coalesce((select tx from tresor where planete = 'teide'), 0)")
            .fetch_one(&base)
            .await
            .unwrap();
    let oublie = emballer(helia.clone(), 50.0).await;
    flotte_a_la_base(&base, "Avant-poste de Helia").await;
    let public = banc
        .appel(
            Method::POST,
            "/api/courses/expedier",
            Some(
                json!({ "flotte": 1, "colis": oublie, "urgence": "non_urgente", "gare_arrivee": arrivee,
                "retrait": "moi", "service_public": true }),
            ),
            Some(&helia),
        )
        .await;
    assert_eq!(public.statut, StatusCode::OK, "{:?}", public.corps);
    sqlx::query("update courses set depose_le = extract(epoch from now())::bigint - 10 where etat = 'depot'")
        .execute(&base)
        .await
        .unwrap();
    courses(helia.clone()).await;
    sqlx::query("update courses set arrivee = 0 where etat = 'public'")
        .execute(&base)
        .await
        .unwrap();
    courses(helia.clone()).await;
    sqlx::query("update courses set limite_retrait = 0 where etat = 'arrivee'")
        .execute(&base)
        .await
        .unwrap();
    courses(helia.clone()).await;
    let (etat_colis, lieu): (String, String) =
        sqlx::query_as("select etat, lieu from colis where id = $1::uuid")
            .bind(&oublie)
            .fetch_one(&base)
            .await
            .unwrap();
    assert_eq!(
        (etat_colis.as_str(), lieu.as_str()),
        ("seconde_main", "metropole")
    );
    let tresor_apres: i64 = sqlx::query_scalar("select tx from tresor where planete = 'teide'")
        .fetch_one(&base)
        .await
        .unwrap();
    let non_urgente = d.ligues.courses.urgence("non_urgente").unwrap().prix_tx;
    assert_eq!(tresor_apres, tresor_avant + non_urgente);

    // 5. Annulée avant d'être prise : le prix revient, Helia fait chercher son colis à la gare de départ.
    vider_quais().await;
    let repris = emballer(helia.clone(), 20.0).await;
    flotte_a_la_base(&base, "Avant-poste de Helia").await;
    let reserve = banc
        .appel(
            Method::POST,
            "/api/courses/expedier",
            Some(
                json!({ "flotte": 1, "colis": repris, "urgence": "normale", "gare_arrivee": arrivee,
                "retrait": "planete", "reserve_a": "Avant-poste de Toren" }),
            ),
            Some(&helia),
        )
        .await;
    assert_eq!(reserve.statut, StatusCode::OK, "{:?}", reserve.corps);
    let tx_helia = reserve.corps["etat"]["tx"].as_i64().unwrap();
    sqlx::query("update courses set depose_le = extract(epoch from now())::bigint - 10 where etat = 'depot'")
        .execute(&base)
        .await
        .unwrap();
    let chez_varek = courses(varek.clone()).await;
    assert!(chez_varek["courses"]
        .as_array()
        .unwrap()
        .iter()
        .all(|c| c["etat"] != "ouverte"));
    let course: String = sqlx::query_scalar("select id::text from courses where colis = $1::uuid")
        .bind(&repris)
        .fetch_one(&base)
        .await
        .unwrap();
    let annule = banc
        .appel(
            Method::POST,
            "/api/courses/annuler",
            Some(json!({ "course": course })),
            Some(&helia),
        )
        .await;
    assert_eq!(annule.statut, StatusCode::OK, "{:?}", annule.corps);
    assert_eq!(annule.corps["etat"]["tx"], tx_helia + normale);
    vider_quais().await;
    let rendu = banc
        .appel(
            Method::POST,
            "/api/courses/retirer",
            Some(json!({ "course": course })),
            Some(&helia),
        )
        .await;
    assert_eq!(rendu.statut, StatusCode::OK, "{:?}", rendu.corps);
    // Une course ne s'efface pas.
    assert!(sqlx::query("delete from courses")
        .execute(&base)
        .await
        .is_err());
}

/// D952 : un colon d'une autre planète, en escale, pille le train d'une course : la course passe « pillée » à la
/// rencontre, l'expéditeur n'est pas remboursé, le Logistic n'est pas payé, le voleur a le contenu dans sa soute.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_train_pille_par_une_autre_planete(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_FINI, TUTO_LIBRE};
    use moteur::flottes::{Flotte, Saut, Vaisseau};
    use moteur::types::{IdBatiment, Ligue};

    let banc = banc(base.clone());
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let toren = banc.joueur_confirme("toren@exemple.fr", "Toren", MDP).await;
    let reponse = banc
        .poster(
            "/api/inscription",
            json!({ "email": "ilsa@exemple.fr", "pseudo": "Ilsa", "mot_de_passe": MDP, "planete": "aliare" }),
        )
        .await;
    assert_eq!(reponse.statut, StatusCode::OK);
    let jeton = banc.jeton_du_dernier_mail();
    let ilsa = banc
        .poster("/api/confirmation", json!({ "jeton": jeton }))
        .await
        .cookie
        .unwrap();
    for cookie in [&helia, &toren, &ilsa] {
        let lue = banc
            .appel(Method::GET, "/api/base", None, Some(cookie))
            .await;
        assert_eq!(lue.statut, StatusCode::OK);
    }
    let regler = |nom: &'static str, f: Box<dyn Fn(&mut EtatBase)>| {
        let base = base.clone();
        async move {
            let (id, texte): (uuid::Uuid, String) =
                sqlx::query_as("select id, etat::text from bases where nom = $1")
                    .bind(nom)
                    .fetch_one(&base)
                    .await
                    .unwrap();
            let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
            f(&mut etat);
            sqlx::query("update bases set etat = $2::jsonb where id = $1")
                .bind(id)
                .bind(serde_json::to_string(&etat).unwrap())
                .execute(&base)
                .await
                .unwrap();
        }
    };
    regler(
        "Avant-poste de Helia",
        Box::new(|e: &mut EtatBase| {
            e.tutoriel = TUTO_LIBRE;
            e.tx = 1_000;
            e.commandes.clear();
            e.ajouter("munitions_normale", 300.0);
        }),
    )
    .await;
    regler(
        "Avant-poste de Toren",
        Box::new(|e: &mut EtatBase| {
            e.tutoriel = TUTO_LIBRE;
            e.ligue = Some(Ligue::Logistic);
            // D1520 : le but « ligue » du carnet, déjà payé.
            e.carnet.push("ligue".into());
            // D1403 : sa Gare, d'où il gère son train.
            if !e.installes.contains(&moteur::types::IdBatiment::Gare) {
                e.installes.push(moteur::types::IdBatiment::Gare);
            }
            e.tx = 1_000;
            e.commandes.clear();
            e.ajouter("chassis_train", 1.0);
            e.ajouter("moteur_rail", 1.0);
            e.ajouter("wagon", 1.0);
            // D1152 : le train d'un Logistic brûle son carburant, pris à l'Entrepôt.
            e.ajouter("carburant", 2_000.0);
            e.ajouter("munitions_normale", 10.0);
        }),
    )
    .await;
    // Ilsa (Aliare), Major, a trois véhicules armés en escale à Port Sélène (Teide).
    regler(
        "Avant-poste d’Ilsa",
        Box::new(|e: &mut EtatBase| {
            let d = moteur::donnees::donnees();
            e.tutoriel = TUTO_FINI;
            for id in [IdBatiment::Fusionneur, IdBatiment::Faconneuse] {
                e.batiments.get_mut(&id).unwrap().niveau = 10;
            }
            let mut f = Flotte::vide([0.0, 0.0]);
            // D1129 : à sec, une flotte ne part pas.
            f.soute.insert("carburant".into(), 200.0);
            f.soute.insert("munitions_magique".into(), 100.0);
            for _ in 0..3 {
                let mut v = Vaisseau::d_usine(d, "buggy");
                v.equipements.push("veh_combat".into());
                v.contenus.insert(
                    "veh_combat".into(),
                    [("tourelle_magique_0".to_string(), 2.0)].into(),
                );
                f.vaisseaux.push(v);
            }
            f.saut = Some(Saut {
                ville: "port_selene".into(),
                depart: 0,
                arrivee: 1,
                retour: false,
                alerte: false,
                risque_pct: 0.0,
                resolu: true,
                zone: None,
                raid: None,
                pillage: None,
                iris: false,
            });
            e.flottes = vec![f];
        }),
    )
    .await;
    let service = banc
        .appel(
            Method::POST,
            "/api/base/action",
            Some(json!({ "type": "mettre_train_en_service", "wagons": 1 })),
            Some(&toren),
        )
        .await;
    assert_eq!(service.statut, StatusCode::OK, "{:?}", service.corps);

    // Helia expédie 100 kg de munitions ; Toren prend la course.
    donner_packageur(&base).await;
    let r = banc
        .appel(
            Method::POST,
            "/api/colis/emballer",
            Some(json!({ "contenu": { "munitions_normale": 100.0 } })),
            Some(&helia),
        )
        .await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    let liste = banc
        .appel(Method::GET, "/api/colis", None, Some(&helia))
        .await;
    let colis = liste.corps["colis"][0]["id"].as_str().unwrap().to_string();
    let vue = banc
        .appel(Method::GET, "/api/courses", None, Some(&helia))
        .await;
    let depart = vue.corps["gare"].as_str().unwrap().to_string();
    let arrivee = vue.corps["gares"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g.as_str().unwrap().to_string())
        .find(|g| *g != depart)
        .unwrap();
    flotte_a_la_base(&base, "Avant-poste de Helia").await;
    let expedie = banc
        .appel(
            Method::POST,
            "/api/courses/expedier",
            Some(json!({ "flotte": 1, "colis": colis, "urgence": "normale", "gare_arrivee": arrivee, "retrait": "moi" })),
            Some(&helia),
        )
        .await;
    assert_eq!(expedie.statut, StatusCode::OK, "{:?}", expedie.corps);
    let tx_helia = expedie.corps["etat"]["tx"].as_i64().unwrap();
    sqlx::query("update courses set depose_le = extract(epoch from now())::bigint - 10")
        .execute(&base)
        .await
        .unwrap();
    let ouvertes = banc
        .appel(Method::GET, "/api/courses", None, Some(&toren))
        .await;
    let id = ouvertes.corps["courses"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let prise = banc
        .appel(
            Method::POST,
            "/api/courses/prendre",
            Some(json!({ "course": id })),
            Some(&toren),
        )
        .await;
    assert_eq!(prise.statut, StatusCode::OK, "{:?}", prise.corps);
    // Le train part dans une journée, pour qu'Ilsa ait le temps de lui couper la route.
    sqlx::query(
        "update courses set charge_le = extract(epoch from now())::bigint + 86400, \
         arrivee = extract(epoch from now())::bigint + 90000, \
         limite_livraison = extract(epoch from now())::bigint + 90010",
    )
    .execute(&base)
    .await
    .unwrap();

    // Ilsa voit le train sur Teide, pas son contenu ; Helia ne voit pas les trains de sa planète.
    let vus = banc
        .appel(Method::GET, "/api/trains/teide", None, Some(&ilsa))
        .await;
    assert_eq!(vus.statut, StatusCode::OK);
    // Les trains de la Capitale partent à l'heure pile : un parcours lancé à ce moment-là les voit aussi.
    let des_colons = |v: &serde_json::Value| -> Vec<serde_json::Value> {
        v["trains"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|t| !t["course"].as_str().unwrap_or("").starts_with("capitale:"))
            .cloned()
            .collect()
    };
    let colons = des_colons(&vus.corps);
    assert_eq!(colons.len(), 1, "{:?}", vus.corps);
    assert_eq!(colons[0]["logistic"], "Avant-poste de Toren");
    assert!(colons[0].get("contenu").is_none());
    let chez_soi = banc
        .appel(Method::GET, "/api/trains/teide", None, Some(&helia))
        .await;
    assert!(des_colons(&chez_soi.corps).is_empty());

    // Le train sans tourelle tombe.
    let pille = banc
        .appel(
            Method::POST,
            "/api/piller-train",
            Some(json!({ "flotte": 0, "course": id })),
            Some(&ilsa),
        )
        .await;
    assert_eq!(pille.statut, StatusCode::OK, "{:?}", pille.corps);
    let en_route = &pille.corps["etat"]["flottes"][0]["saut"]["pillage"];
    assert_eq!(en_route["pille"], true, "{en_route:?}");
    assert_eq!(en_route["butin"]["munitions_normale"], 100.0);
    let encore = banc
        .appel(
            Method::POST,
            "/api/piller-train",
            Some(json!({ "flotte": 0, "course": id })),
            Some(&ilsa),
        )
        .await;
    assert_eq!(encore.statut, StatusCode::UNPROCESSABLE_ENTITY);
    let (gardes, pilles): (i64, i64) =
        sqlx::query_as("select count(*), count(*) filter (where pille) from pillages")
            .fetch_one(&base)
            .await
            .unwrap();
    assert_eq!((gardes, pilles), (1, 1));

    // L'heure de la rencontre passée : la course est pillée, le colis aussi ; personne n'est payé ni remboursé.
    sqlx::query("update courses set pille_le = extract(epoch from now())::bigint - 5")
        .execute(&base)
        .await
        .unwrap();
    let apres = banc
        .appel(Method::GET, "/api/courses", None, Some(&helia))
        .await;
    assert_eq!(
        apres.corps["courses"][0]["etat"], "pillee",
        "{:?}",
        apres.corps
    );
    let lu = banc
        .appel(Method::GET, "/api/base", None, Some(&helia))
        .await;
    assert_eq!(lu.corps["etat"]["tx"].as_i64().unwrap(), tx_helia);
    let historique: Vec<(String, String)> = sqlx::query_as(
        "select evenement, etat from colis_historique where colis = $1::uuid order by id",
    )
    .bind(&colis)
    .fetch_all(&base)
    .await
    .unwrap();
    assert_eq!(
        historique.last().unwrap(),
        &("pille".to_string(), "pille".to_string())
    );
    donner_packageur(&base).await;
    let action = banc
        .appel(
            Method::POST,
            "/api/colis/emballer",
            Some(json!({ "contenu": { "munitions_normale": 10.0 } })),
            Some(&toren),
        )
        .await;
    assert_eq!(action.statut, StatusCode::OK, "{:?}", action.corps);
    let tx_toren = action.corps["etat"]["tx"].as_i64().unwrap();
    // D953 : il a payé le péage en prenant la course, et rien ne lui est versé.
    let peage: i64 = sqlx::query_scalar("select peage_tx from courses")
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!(
        tx_toren,
        1_000 - moteur::donnees::donnees().ligues.colis.tailles[0].prix_tx - peage
    );
    let paye: bool = sqlx::query_scalar("select paye from courses")
        .fetch_one(&base)
        .await
        .unwrap();
    assert!(!paye);

    // La flotte d'Ilsa arrive à la rencontre : le butin passe dans sa soute.
    sqlx::query(
        "update bases set etat = jsonb_set(etat, '{flottes,0,saut,pillage,rencontre}', \
         to_jsonb(extract(epoch from now())::bigint - 1)) where nom = 'Avant-poste d’Ilsa'",
    )
    .execute(&base)
    .await
    .unwrap();
    let chez_ilsa = banc
        .appel(Method::GET, "/api/base", None, Some(&ilsa))
        .await;
    // Comme le client (le moteur WASM), on fait avancer l'état lu jusqu'à maintenant.
    let mut etat_ilsa: EtatBase = serde_json::from_value(chez_ilsa.corps["etat"].clone()).unwrap();
    let maintenant = chez_ilsa.corps["maintenant"].as_i64().unwrap();
    moteur::temps::avancer_avec(etat_ilsa.donnees(), &mut etat_ilsa, maintenant);
    let flotte = &etat_ilsa.flottes[0];
    assert_eq!(flotte.soute.get("munitions_normale"), Some(&100.0));
    assert!(flotte.saut.as_ref().unwrap().pillage.is_none());
    assert!(etat_ilsa.journal.iter().any(|m| matches!(
        &m.quoi,
        moteur::journal::Evenement::TrainPille { pille: true, .. }
    )));
    // D1479 : le combat est à ses rapports, comme à ceux du Logistic (à l'heure de la rencontre).
    let rapport = etat_ilsa.combats.last().unwrap().train.clone().unwrap();
    assert_eq!(rapport.pilleur, "Avant-poste d’Ilsa");
    assert_eq!(rapport.logistic, "Avant-poste de Toren");
    assert!(rapport.pille && rapport.motrice_detruite);
    let chez_toren = banc
        .appel(Method::GET, "/api/base", None, Some(&toren))
        .await;
    let mut etat_toren: EtatBase =
        serde_json::from_value(chez_toren.corps["etat"].clone()).unwrap();
    assert!(etat_toren.combats.is_empty());
    let attaque = etat_toren.train.as_ref().unwrap().attaques[0].instant;
    moteur::temps::avancer_avec(etat_toren.donnees(), &mut etat_toren, attaque);
    // Une vague a pu frapper sa base pendant cette journée : on cherche le combat du train.
    let recu: Vec<_> = etat_toren
        .combats
        .iter()
        .filter_map(|c| c.train.as_ref())
        .collect();
    assert_eq!(recu, [&rapport]);
    // On n'efface pas une attaque.
    assert!(sqlx::query("delete from pillages")
        .execute(&base)
        .await
        .is_err());
}

/// D1859 : le carnet de l'État d'un Logistic, sa tournée (péage payé, plaques prises à la Capitale), et une flotte d'une autre
/// planète qui pille son train : ce qui restait à bord n'est ni livré ni payé.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_logistic_part_en_tournee(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_FINI, TUTO_LIBRE};
    use moteur::flottes::{Flotte, Saut, Vaisseau};
    use moteur::tournees::{GesteTournee, MotifFret};
    use moteur::types::{IdBatiment, Ligue};

    let banc = banc(base.clone());
    let toren = banc.joueur_confirme("toren@exemple.fr", "Toren", MDP).await;
    let reponse = banc
        .poster(
            "/api/inscription",
            json!({ "email": "ilsa@exemple.fr", "pseudo": "Ilsa", "mot_de_passe": MDP, "planete": "aliare" }),
        )
        .await;
    assert_eq!(reponse.statut, StatusCode::OK);
    let jeton = banc.jeton_du_dernier_mail();
    let ilsa = banc
        .poster("/api/confirmation", json!({ "jeton": jeton }))
        .await
        .cookie
        .unwrap();
    for cookie in [&toren, &ilsa] {
        let lue = banc
            .appel(Method::GET, "/api/base", None, Some(cookie))
            .await;
        assert_eq!(lue.statut, StatusCode::OK);
    }
    let regler = |nom: &'static str, f: Box<dyn Fn(&mut EtatBase)>| {
        let base = base.clone();
        async move {
            let (id, texte): (uuid::Uuid, String) =
                sqlx::query_as("select id, etat::text from bases where nom = $1")
                    .bind(nom)
                    .fetch_one(&base)
                    .await
                    .unwrap();
            let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
            f(&mut etat);
            sqlx::query("update bases set etat = $2::jsonb where id = $1")
                .bind(id)
                .bind(serde_json::to_string(&etat).unwrap())
                .execute(&base)
                .await
                .unwrap();
            id
        }
    };
    // Sans ligue, son carnet reste vide.
    let vide = banc
        .appel(Method::POST, "/api/tournees/carnet", None, Some(&toren))
        .await;
    assert_eq!(vide.statut, StatusCode::OK, "{:?}", vide.corps);
    let nu: EtatBase = serde_json::from_value(vide.corps["etat"].clone()).unwrap();
    assert!(nu.carnet_fret.demandes.is_empty());
    let id_toren = regler(
        "Avant-poste de Toren",
        Box::new(|e: &mut EtatBase| {
            e.tutoriel = TUTO_LIBRE;
            e.ligue = Some(Ligue::Logistic);
            e.carnet.push("ligue".into());
            e.installes.push(IdBatiment::Gare);
            e.tx = 5_000;
            e.commandes.clear();
            e.ajouter("chassis_train", 1.0);
            e.ajouter("moteur_rail", 1.0);
            e.ajouter("wagon", 4.0);
            e.ajouter("carburant", 2_000.0);
        }),
    )
    .await;
    let service = banc
        .appel(
            Method::POST,
            "/api/base/action",
            Some(json!({ "type": "mettre_train_en_service", "wagons": 4 })),
            Some(&toren),
        )
        .await;
    assert_eq!(service.statut, StatusCode::OK, "{:?}", service.corps);

    // Deux Superviseurs manquent de plaques, la Capitale en a.
    sqlx::query("update etat_stocks set quantite = 0 where planete = 'teide' and lieu like 'gare:%' and objet = 'plaque'")
        .execute(&base)
        .await
        .unwrap();
    sqlx::query(
        "insert into etat_stocks (planete, lieu, objet, quantite) values ('teide', 'capitale', 'plaque', 50000) \
         on conflict (planete, lieu, objet) do update set quantite = excluded.quantite",
    )
    .execute(&base)
    .await
    .unwrap();
    let carnet = banc
        .appel(Method::POST, "/api/tournees/carnet", None, Some(&toren))
        .await;
    assert_eq!(carnet.statut, StatusCode::OK, "{:?}", carnet.corps);
    let etat: EtatBase = serde_json::from_value(carnet.corps["etat"].clone()).unwrap();
    let d = moteur::donnees::donnees();
    let demandes = &etat.carnet_fret.demandes;
    assert_eq!(demandes.len(), d.ligues.tournees.places(1));
    let plaques = demandes
        .iter()
        .find(|x| x.motif == MotifFret::Reserve || x.motif == MotifFret::Reparation)
        .expect("une demande de plaques")
        .clone();
    let autre = demandes
        .iter()
        .find(|x| x.id != plaques.id && x.wagons + plaques.wagons <= 4)
        .unwrap()
        .clone();
    // Relu, il ne change pas.
    let encore = banc
        .appel(Method::POST, "/api/tournees/carnet", None, Some(&toren))
        .await;
    let relu: EtatBase = serde_json::from_value(encore.corps["etat"].clone()).unwrap();
    assert_eq!(relu.carnet_fret.demandes, *demandes);

    let g = |demande: u32, livrer: bool| GesteTournee { demande, livrer };
    let partir = |gestes: Vec<GesteTournee>| {
        banc.appel(
            Method::POST,
            "/api/tournees/partir",
            Some(json!({ "gestes": gestes })),
            Some(&toren),
        )
    };
    let refuse = partir(vec![g(999, false), g(999, true)]).await;
    assert_eq!(refuse.statut, StatusCode::UNPROCESSABLE_ENTITY);
    let capitale = || async {
        sqlx::query_scalar::<_, f64>(
            "select quantite from etat_stocks where planete = 'teide' and lieu = 'capitale' and objet = 'plaque'",
        )
        .fetch_one(&base)
        .await
        .unwrap()
    };
    let gestes = vec![
        g(autre.id, false),
        g(plaques.id, false),
        g(plaques.id, true),
        g(autre.id, true),
    ];
    let prevu =
        moteur::tournees::essayer(&relu, &gestes, encore.corps["maintenant"].as_i64().unwrap())
            .plan
            .unwrap();
    let depart = partir(gestes.clone()).await;
    assert_eq!(depart.statut, StatusCode::OK, "{:?}", depart.corps);
    let parti: EtatBase = serde_json::from_value(depart.corps["etat"].clone()).unwrap();
    let tournee = parti.tournee.clone().unwrap();
    // L'écran et le serveur calculent la même tournée.
    assert_eq!(tournee.etapes, prevu.etapes);
    assert_eq!(parti.tx, relu.tx - prevu.peage_tx - prevu.carburant_tx);
    assert_eq!(parti.carnet_fret.demandes.len(), demandes.len() - 2);
    // Les plaques sont dans son train : au registre, et tenues par le réseau jusqu'à leur gare.
    let prises: f64 = sqlx::query_scalar(
        "select coalesce(sum(quantite), 0) from etat_registre where de = 'capitale' and vers = 'tournee:' || $1::text",
    )
    .bind(id_toren)
    .fetch_one(&base)
    .await
    .unwrap();
    let de_plaques: f64 = [&plaques, &autre]
        .iter()
        .filter(|x| x.objet == "plaque")
        .map(|x| x.quantite)
        .sum();
    assert_eq!(prises, de_plaques);
    assert!(capitale().await <= 50_000.0 - de_plaques + 1e-6);
    let tenues: String = sqlx::query_scalar(
        "select (etat -> 'fret')::text from etat_trains where planete = 'teide'",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    assert!(tenues.contains(&plaques.vers.replace("superviseur:", "gare:")));
    assert_eq!(
        partir(gestes).await.statut,
        StatusCode::UNPROCESSABLE_ENTITY
    );

    // Le train charge demain : Ilsa (Aliare), Major, en escale à Port Sélène, a le temps de lui couper la route.
    regler(
        "Avant-poste de Toren",
        Box::new(|e: &mut EtatBase| {
            let t = e.tournee.as_mut().unwrap();
            // Il est au premier arrêt où il est chargé, et repart dans une journée.
            let k = t.etapes.iter().position(|x| !x.wagons.is_empty()).unwrap();
            let ici = t.etapes[k].arrivee;
            t.depart -= ici + 1;
            t.etapes[k].depart += 86_400;
            for x in &mut t.etapes[k + 1..] {
                x.arrivee += 90_000;
                x.depart += 90_000;
            }
            for l in &mut t.livraisons {
                l.le += 90_000;
            }
            t.fin += 90_000;
        }),
    )
    .await;
    let mut tenues: serde_json::Value = serde_json::from_str(&tenues).unwrap();
    for f in tenues.as_array_mut().unwrap() {
        f["arrive_le"] = json!(f["arrive_le"].as_i64().unwrap() + 90_000);
    }
    sqlx::query(
        "update etat_trains set etat = jsonb_set(etat, '{fret}', $1::jsonb) where planete = 'teide'",
    )
    .bind(tenues.to_string())
    .execute(&base)
    .await
    .unwrap();
    regler(
        "Avant-poste d’Ilsa",
        Box::new(|e: &mut EtatBase| {
            let d = moteur::donnees::donnees();
            e.tutoriel = TUTO_FINI;
            for id in [IdBatiment::Fusionneur, IdBatiment::Faconneuse] {
                e.batiments.get_mut(&id).unwrap().niveau = 10;
            }
            let mut f = Flotte::vide([0.0, 0.0]);
            f.soute.insert("carburant".into(), 200.0);
            f.soute.insert("munitions_magique".into(), 100.0);
            for _ in 0..3 {
                let mut v = Vaisseau::d_usine(d, "buggy");
                v.equipements.push("veh_combat".into());
                v.contenus.insert(
                    "veh_combat".into(),
                    [("tourelle_magique_0".to_string(), 2.0)].into(),
                );
                f.vaisseaux.push(v);
            }
            f.saut = Some(Saut {
                ville: "port_selene".into(),
                depart: 0,
                arrivee: 1,
                retour: false,
                alerte: false,
                risque_pct: 0.0,
                resolu: true,
                zone: None,
                raid: None,
                pillage: None,
                iris: false,
            });
            e.flottes = vec![f];
        }),
    )
    .await;
    let course = format!("tournee:{id_toren}");
    let vus = banc
        .appel(Method::GET, "/api/trains/teide", None, Some(&ilsa))
        .await;
    let vu = vus.corps["trains"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["course"] == course)
        .unwrap_or_else(|| panic!("{:?}", vus.corps))
        .clone();
    assert_eq!(vu["logistic"], "Avant-poste de Toren");
    assert!(vu["poids_kg"].as_f64().unwrap() > 0.0);
    assert!(vu["objets"].as_array().unwrap().is_empty());
    // Toren voit toujours le sien.
    let siens = banc
        .appel(Method::GET, "/api/trains/teide", None, Some(&toren))
        .await;
    assert!(siens.corps["trains"]
        .as_array()
        .unwrap()
        .iter()
        .any(|t| t["course"] == course));
    let pille = banc
        .appel(
            Method::POST,
            "/api/piller-train",
            Some(json!({ "flotte": 0, "course": course })),
            Some(&ilsa),
        )
        .await;
    assert_eq!(pille.statut, StatusCode::OK, "{:?}", pille.corps);
    let en_route = &pille.corps["etat"]["flottes"][0]["saut"]["pillage"];
    assert_eq!(en_route["pille"], true, "{en_route:?}");
    let encore = banc
        .appel(
            Method::POST,
            "/api/piller-train",
            Some(json!({ "flotte": 0, "course": course })),
            Some(&ilsa),
        )
        .await;
    assert_eq!(encore.statut, StatusCode::UNPROCESSABLE_ENTITY);
    let pillages: i64 = sqlx::query_scalar("select count(*) from pillages where tournee and pille")
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!(pillages, 1);
    let tenues: String = sqlx::query_scalar(
        "select (etat -> 'fret')::text from etat_trains where planete = 'teide'",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    assert!(tenues.contains("pille_le"), "{tenues}");

    // La journée passée : rien n'est payé, le train est à sa dernière gare.
    let lu = banc
        .appel(Method::GET, "/api/base", None, Some(&toren))
        .await;
    let mut fin: EtatBase = serde_json::from_value(lu.corps["etat"].clone()).unwrap();
    let avant = fin.tx;
    moteur::tournees::avancer(&mut fin, i64::MAX);
    assert!(fin.tournee.is_none());
    assert_eq!(fin.tx, avant);
    assert!(fin.journal.iter().any(|m| matches!(
        &m.quoi,
        moteur::journal::Evenement::TourneeFinie {
            livrees: 0,
            perdues: 2,
            paie_tx: 0,
            ..
        }
    )));
}

/// D953 : les lignes des Superviseurs : le péage de chaque Superviseur traversé (au Trésor), la ligne coupée par un
/// Superviseur trop abîmé, l'abonnement qui supprime le péage.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn les_lignes_des_superviseurs(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_LIBRE};
    use moteur::types::Ligue;

    let banc = banc(base.clone());
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let toren = banc.joueur_confirme("toren@exemple.fr", "Toren", MDP).await;
    for cookie in [&helia, &toren] {
        let lue = banc
            .appel(Method::GET, "/api/base", None, Some(cookie))
            .await;
        assert_eq!(lue.statut, StatusCode::OK);
    }
    for (nom, logistic) in [
        ("Avant-poste de Helia", false),
        ("Avant-poste de Toren", true),
    ] {
        let (id, texte): (uuid::Uuid, String) =
            sqlx::query_as("select id, etat::text from bases where nom = $1")
                .bind(nom)
                .fetch_one(&base)
                .await
                .unwrap();
        let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
        etat.tutoriel = TUTO_LIBRE;
        etat.tx = 5_000;
        etat.commandes.clear();
        etat.ajouter("munitions_normale", 300.0);
        if logistic {
            etat.ligue = Some(Ligue::Logistic);
            // D1520 : le but « ligue » du carnet, déjà payé.
            etat.carnet.push("ligue".into());
            // D1403 : sa Gare, d'où il gère son train.
            if !etat.installes.contains(&moteur::types::IdBatiment::Gare) {
                etat.installes.push(moteur::types::IdBatiment::Gare);
            }
            etat.ajouter("chassis_train", 1.0);
            etat.ajouter("moteur_rail", 1.0);
            etat.ajouter("wagon", 1.0);
            // D1152 : le train d'un Logistic brûle son carburant, pris à l'Entrepôt.
            etat.ajouter("carburant", 2_000.0);
        }
        sqlx::query("update bases set etat = $2::jsonb where id = $1")
            .bind(id)
            .bind(serde_json::to_string(&etat).unwrap())
            .execute(&base)
            .await
            .unwrap();
    }
    let service = banc
        .appel(
            Method::POST,
            "/api/base/action",
            Some(json!({ "type": "mettre_train_en_service", "wagons": 1 })),
            Some(&toren),
        )
        .await;
    assert_eq!(service.statut, StatusCode::OK, "{:?}", service.corps);
    let rl = &moteur::donnees::donnees().ligues.lignes;
    let vider_quais = || async {
        sqlx::query("update bases set etat = jsonb_set(etat, '{commandes}', '[]')")
            .execute(&base)
            .await
            .unwrap();
    };
    // Helia expédie un colis vers la gare la plus loin de la sienne.
    donner_packageur(&base).await;
    let expedier = || {
        let banc = &banc;
        let helia = helia.clone();
        let base = base.clone();
        async move {
            let r = banc
                .appel(
                    Method::POST,
                    "/api/colis/emballer",
                    Some(json!({ "contenu": { "munitions_normale": 50.0 } })),
                    Some(&helia),
                )
                .await;
            assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
            let liste = banc
                .appel(Method::GET, "/api/colis", None, Some(&helia))
                .await;
            let colis = liste.corps["colis"]
                .as_array()
                .unwrap()
                .iter()
                .find(|c| c["etat"] == "pret")
                .unwrap()["id"]
                .as_str()
                .unwrap()
                .to_string();
            let vue = banc
                .appel(Method::GET, "/api/courses", None, Some(&helia))
                .await;
            let depart = vue.corps["gare"].as_str().unwrap().to_string();
            let d = moteur::donnees::donnees();
            let p = moteur::fret::point(d, &depart).unwrap();
            let arrivee = moteur::fret::gares(d)
                .into_iter()
                .filter(|(g, _)| g.starts_with("superviseur:"))
                .max_by(|a, b| {
                    moteur::trajets::distance(a.1, p).total_cmp(&moteur::trajets::distance(b.1, p))
                })
                .unwrap()
                .0;
            flotte_a_la_base(&base, "Avant-poste de Helia").await;
            let r = banc
                .appel(
                    Method::POST,
                    "/api/courses/expedier",
                    Some(json!({ "flotte": 1, "colis": colis, "urgence": "non_urgente", "gare_arrivee": arrivee, "retrait": "moi" })),
                    Some(&helia),
                )
                .await;
            assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
            depart
        }
    };
    let depart = expedier().await;
    sqlx::query("update courses set depose_le = extract(epoch from now())::bigint - 10")
        .execute(&base)
        .await
        .unwrap();
    let a_prendre = |cookie: String| {
        let banc = &banc;
        async move {
            let r = banc
                .appel(Method::GET, "/api/courses", None, Some(&cookie))
                .await;
            r.corps["courses"]
                .as_array()
                .unwrap()
                .iter()
                .find(|c| c["etat"] == "ouverte")
                .cloned()
                .unwrap()
        }
    };
    let ouverte = a_prendre(toren.clone()).await;
    let estime = ouverte["peage_estime"].as_i64().expect("un péage estimé");
    assert!(estime >= 2 * rl.peage_tx, "{ouverte:?}");
    let id = ouverte["id"].as_str().unwrap().to_string();

    // La gare de départ (un Superviseur) à 80 % de dégâts : plus de ligne, la course ne se prend pas.
    let rang = moteur::superviseurs::rang_vise(&depart).expect("une gare Superviseur");
    let toren_id: uuid::Uuid =
        sqlx::query_scalar("select id from bases where nom = 'Avant-poste de Toren'")
            .fetch_one(&base)
            .await
            .unwrap();
    sqlx::query(
        "insert into sabotages (attaquant, flotte, planete, superviseur, arrivee, arrivee_le, degats, resolu) \
         values ($1, 0, 'teide', $2, 0, now() - interval '1 minute', 80, true)",
    )
    .bind(toren_id)
    .bind(i32::try_from(rang).unwrap())
    .execute(&base)
    .await
    .unwrap();
    let coupee = a_prendre(toren.clone()).await;
    assert!(coupee["peage_estime"].is_null(), "{coupee:?}");
    let refus = banc
        .appel(
            Method::POST,
            "/api/courses/prendre",
            Some(json!({ "course": id })),
            Some(&toren),
        )
        .await;
    assert_eq!(refus.statut, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(refus.corps["erreur"], "ligne_coupee");
    let lignes = banc
        .appel(Method::GET, "/api/lignes", None, Some(&toren))
        .await;
    assert_eq!(lignes.corps["superviseurs"][rang]["ouvertes"], 0);
    assert!(
        lignes.corps["superviseurs"][rang]["totales"]
            .as_u64()
            .unwrap()
            >= u64::from(rl.lignes_base)
    );

    // D954, D1155 : un train d'État quittant ce Superviseur y prend une ligne de la réserve de la Capitale.
    let mut reseau = moteur::trains_etat::ReseauEtat::neuf(
        &moteur::donnees::donnees_de("teide").front.logistique,
        0,
    );
    reseau.prochain_envoi = i64::MAX / 4;
    reseau.trains[0].gare = moteur::registre::gare(rang);
    reseau.trains[0].trajet = Some(moteur::trains_etat::Trajet {
        etapes: vec![moteur::registre::gare(rang), "capitale".into()],
        heures: vec![0, i64::MAX / 2],
        charge_le: 0,
        passe: 0,
        vide: false,
        pille_le: None,
    });
    sqlx::query(
        "insert into etat_trains (planete, etat) values ('teide', $1::jsonb) \
         on conflict (planete) do update set etat = excluded.etat",
    )
    .bind(serde_json::to_string(&reseau).unwrap())
    .execute(&base)
    .await
    .unwrap();
    let avec_capitale = banc
        .appel(Method::GET, "/api/lignes", None, Some(&toren))
        .await;
    // Le Superviseur est encore à 80 % de dégâts : aucune ligne ouverte, donc rien à prendre.
    assert_eq!(avec_capitale.corps["superviseurs"][rang]["capitale"], 0);
    sqlx::query("update sabotages set degats = 0")
        .execute(&base)
        .await
        .unwrap();
    let avec_capitale = banc
        .appel(Method::GET, "/api/lignes", None, Some(&toren))
        .await;
    assert_eq!(avec_capitale.corps["superviseurs"][rang]["capitale"], 1);
    assert_eq!(avec_capitale.corps["superviseurs"][rang]["prises"], 1);
    sqlx::query("delete from etat_trains")
        .execute(&base)
        .await
        .unwrap();

    // Réparé : Toren prend la course et paie le péage, qui va au Trésor.
    sqlx::query("update sabotages set degats = 0")
        .execute(&base)
        .await
        .unwrap();
    let tresor_avant: i64 = sqlx::query_scalar(
        "select ((select coalesce(sum(tx), 0) from tresor where planete = 'teide') \
         + (select coalesce(sum(tx), 0) from chantiers where planete = 'teide' \
            and id like 'superviseur_gare@%'))::bigint",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    let prise = banc
        .appel(
            Method::POST,
            "/api/courses/prendre",
            Some(json!({ "course": id })),
            Some(&toren),
        )
        .await;
    assert_eq!(prise.statut, StatusCode::OK, "{:?}", prise.corps);
    assert_eq!(prise.corps["etat"]["tx"].as_i64().unwrap(), 5_000 - estime);
    let tresor_apres: i64 = sqlx::query_scalar(
        "select ((select coalesce(sum(tx), 0) from tresor where planete = 'teide') \
         + (select coalesce(sum(tx), 0) from chantiers where planete = 'teide' \
            and id like 'superviseur_gare@%'))::bigint",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    // D955 : le péage va aux chantiers de la Gare des régions traversées (le surplus au Trésor) : rien ne se perd.
    assert_eq!(tresor_apres - tresor_avant, estime);
    let gares: i64 = sqlx::query_scalar(
        "select coalesce(sum(tx), 0)::bigint from chantiers where planete = 'teide' and id like 'superviseur_gare@%'",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    assert!(gares > 0, "le péage nourrit les Gares");
    let (route, peage): (Vec<i32>, i64) =
        sqlx::query_as("select route, peage_tx from courses where id = $1::uuid")
            .bind(&id)
            .fetch_one(&base)
            .await
            .unwrap();
    assert_eq!(peage, estime);
    assert_eq!(route.len() as i64 * rl.peage_tx, estime);
    assert_eq!(route.first().copied(), i32::try_from(rang).ok());

    // Helia (pas Logistic) ne s'abonne pas ; Toren si : la course suivante est sans péage.
    let pas_logistic = banc
        .appel(Method::POST, "/api/lignes/abonner", None, Some(&helia))
        .await;
    assert_eq!(pas_logistic.statut, StatusCode::UNPROCESSABLE_ENTITY);
    // D1435 : l'abonnement s'ouvre au grade Major.
    let recrue = banc
        .appel(Method::POST, "/api/lignes/abonner", None, Some(&toren))
        .await;
    assert_eq!(recrue.statut, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(recrue.corps["erreur"], "grade_requis");
    sqlx::query(
        "update bases set etat = jsonb_set(jsonb_set(etat, '{batiments,fusionneur,niveau}', '10'), '{batiments,faconneuse,niveau}', '10') where nom = 'Avant-poste de Toren'",
    )
    .execute(&base)
    .await
    .unwrap();
    let abonne = banc
        .appel(Method::POST, "/api/lignes/abonner", None, Some(&toren))
        .await;
    assert_eq!(abonne.statut, StatusCode::OK, "{:?}", abonne.corps);
    let tx_abonne = abonne.corps["etat"]["tx"].as_i64().unwrap();
    assert_eq!(tx_abonne, 5_000 - estime - rl.abonnement_tx);
    assert!(abonne.corps["etat"]["abonnement_lignes"].as_i64().unwrap() > 0);
    vider_quais().await;
    expedier().await;
    sqlx::query("update courses set depose_le = extract(epoch from now())::bigint - 10 where etat = 'depot'")
        .execute(&base)
        .await
        .unwrap();
    let seconde = a_prendre(toren.clone()).await;
    assert_eq!(seconde["peage_estime"], 0, "{seconde:?}");
    let prise = banc
        .appel(
            Method::POST,
            "/api/courses/prendre",
            Some(json!({ "course": seconde["id"] })),
            Some(&toren),
        )
        .await;
    assert_eq!(prise.statut, StatusCode::OK, "{:?}", prise.corps);
    assert_eq!(prise.corps["etat"]["tx"].as_i64().unwrap(), tx_abonne);
}

#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn la_planete_du_train_intercepte_le_pilleur(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_FINI, TUTO_LIBRE};
    use moteur::flottes::{Flotte, Saut, Vaisseau};
    use moteur::types::{IdBatiment, Ligue};

    let banc = banc(base.clone());
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let toren = banc.joueur_confirme("toren@exemple.fr", "Toren", MDP).await;
    let reponse = banc
        .poster(
            "/api/inscription",
            json!({ "email": "ilsa@exemple.fr", "pseudo": "Ilsa", "mot_de_passe": MDP, "planete": "aliare" }),
        )
        .await;
    assert_eq!(reponse.statut, StatusCode::OK);
    let jeton = banc.jeton_du_dernier_mail();
    let ilsa = banc
        .poster("/api/confirmation", json!({ "jeton": jeton }))
        .await
        .cookie
        .unwrap();
    for cookie in [&helia, &toren, &ilsa] {
        let lue = banc
            .appel(Method::GET, "/api/base", None, Some(cookie))
            .await;
        assert_eq!(lue.statut, StatusCode::OK);
    }
    let regler = |nom: &'static str, f: Box<dyn Fn(&mut EtatBase)>| {
        let base = base.clone();
        async move {
            let (id, texte): (uuid::Uuid, String) =
                sqlx::query_as("select id, etat::text from bases where nom = $1")
                    .bind(nom)
                    .fetch_one(&base)
                    .await
                    .unwrap();
            let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
            f(&mut etat);
            sqlx::query("update bases set etat = $2::jsonb where id = $1")
                .bind(id)
                .bind(serde_json::to_string(&etat).unwrap())
                .execute(&base)
                .await
                .unwrap();
        }
    };
    regler(
        "Avant-poste de Helia",
        Box::new(|e: &mut EtatBase| {
            e.tutoriel = TUTO_LIBRE;
            e.tx = 1_000;
            e.commandes.clear();
            e.ajouter("munitions_normale", 300.0);
            // D957 : une flotte lourdement armée, à sa base, pour couper la route du pilleur.
            let d = moteur::donnees::donnees();
            let mut f = Flotte::vide(e.position(d));
            // D1129 : à sec, une flotte ne part pas.
            f.soute.insert("carburant".into(), 200.0);
            f.soute.insert("munitions_percante".into(), 500.0);
            for _ in 0..8 {
                let mut v = Vaisseau::d_usine(d, "buggy");
                v.equipements.push("veh_combat".into());
                v.contenus.insert(
                    "veh_combat".into(),
                    [("tourelle_percante_2".to_string(), 1.0)].into(),
                );
                // Trois cellules : de quoi alimenter aussi l'emplacement de combat.
                v.contenus.insert(
                    "veh_generateur".into(),
                    [("cellule_energie".to_string(), 3.0)].into(),
                );
                f.vaisseaux.push(v);
            }
            e.flottes = vec![f];
        }),
    )
    .await;
    regler(
        "Avant-poste de Toren",
        Box::new(|e: &mut EtatBase| {
            e.tutoriel = TUTO_LIBRE;
            e.ligue = Some(Ligue::Logistic);
            // D1520 : le but « ligue » du carnet, déjà payé.
            e.carnet.push("ligue".into());
            // D1403 : sa Gare, d'où il gère son train.
            if !e.installes.contains(&moteur::types::IdBatiment::Gare) {
                e.installes.push(moteur::types::IdBatiment::Gare);
            }
            e.tx = 1_000;
            e.commandes.clear();
            e.ajouter("chassis_train", 1.0);
            e.ajouter("moteur_rail", 1.0);
            e.ajouter("wagon", 1.0);
            // D1152 : le train d'un Logistic brûle son carburant, pris à l'Entrepôt.
            e.ajouter("carburant", 2_000.0);
            e.ajouter("munitions_normale", 10.0);
        }),
    )
    .await;
    // Ilsa (Aliare), Major, a trois véhicules armés en escale à Port Sélène (Teide).
    regler(
        "Avant-poste d’Ilsa",
        Box::new(|e: &mut EtatBase| {
            let d = moteur::donnees::donnees();
            e.tutoriel = TUTO_FINI;
            for id in [IdBatiment::Fusionneur, IdBatiment::Faconneuse] {
                e.batiments.get_mut(&id).unwrap().niveau = 10;
            }
            let mut f = Flotte::vide([0.0, 0.0]);
            // D1129 : à sec, une flotte ne part pas.
            f.soute.insert("carburant".into(), 200.0);
            f.soute.insert("munitions_magique".into(), 100.0);
            for _ in 0..3 {
                let mut v = Vaisseau::d_usine(d, "buggy");
                v.equipements.push("veh_combat".into());
                v.contenus.insert(
                    "veh_combat".into(),
                    [("tourelle_magique_0".to_string(), 2.0)].into(),
                );
                f.vaisseaux.push(v);
            }
            f.saut = Some(Saut {
                ville: "port_selene".into(),
                depart: 0,
                arrivee: 1,
                retour: false,
                alerte: false,
                risque_pct: 0.0,
                resolu: true,
                zone: None,
                raid: None,
                pillage: None,
                iris: false,
            });
            e.flottes = vec![f];
        }),
    )
    .await;
    let service = banc
        .appel(
            Method::POST,
            "/api/base/action",
            Some(json!({ "type": "mettre_train_en_service", "wagons": 1 })),
            Some(&toren),
        )
        .await;
    assert_eq!(service.statut, StatusCode::OK, "{:?}", service.corps);

    // Helia expédie 100 kg de munitions ; Toren prend la course.
    donner_packageur(&base).await;
    let r = banc
        .appel(
            Method::POST,
            "/api/colis/emballer",
            Some(json!({ "contenu": { "munitions_normale": 100.0 } })),
            Some(&helia),
        )
        .await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    let liste = banc
        .appel(Method::GET, "/api/colis", None, Some(&helia))
        .await;
    let colis = liste.corps["colis"][0]["id"].as_str().unwrap().to_string();
    let vue = banc
        .appel(Method::GET, "/api/courses", None, Some(&helia))
        .await;
    let depart = vue.corps["gare"].as_str().unwrap().to_string();
    let arrivee = vue.corps["gares"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g.as_str().unwrap().to_string())
        .find(|g| *g != depart)
        .unwrap();
    flotte_a_la_base(&base, "Avant-poste de Helia").await;
    let expedie = banc
        .appel(
            Method::POST,
            "/api/courses/expedier",
            Some(json!({ "flotte": 1, "colis": colis, "urgence": "normale", "gare_arrivee": arrivee, "retrait": "moi" })),
            Some(&helia),
        )
        .await;
    assert_eq!(expedie.statut, StatusCode::OK, "{:?}", expedie.corps);

    sqlx::query("update courses set depose_le = extract(epoch from now())::bigint - 10")
        .execute(&base)
        .await
        .unwrap();
    let ouvertes = banc
        .appel(Method::GET, "/api/courses", None, Some(&toren))
        .await;
    let id = ouvertes.corps["courses"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let prise = banc
        .appel(
            Method::POST,
            "/api/courses/prendre",
            Some(json!({ "course": id })),
            Some(&toren),
        )
        .await;
    assert_eq!(prise.statut, StatusCode::OK, "{:?}", prise.corps);
    // Le train part dans une journée, pour qu'Ilsa ait le temps de lui couper la route.
    sqlx::query(
        "update courses set charge_le = extract(epoch from now())::bigint + 86400, \
         arrivee = extract(epoch from now())::bigint + 90000, \
         limite_livraison = extract(epoch from now())::bigint + 90010",
    )
    .execute(&base)
    .await
    .unwrap();

    // Ilsa voit le train sur Teide, pas son contenu ; Helia ne voit pas les trains de sa planète.
    let vus = banc
        .appel(Method::GET, "/api/trains/teide", None, Some(&ilsa))
        .await;
    assert_eq!(vus.statut, StatusCode::OK);
    // Les trains de la Capitale partent à l'heure pile : un parcours lancé à ce moment-là les voit aussi.
    let des_colons = |v: &serde_json::Value| -> Vec<serde_json::Value> {
        v["trains"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|t| !t["course"].as_str().unwrap_or("").starts_with("capitale:"))
            .cloned()
            .collect()
    };
    let colons = des_colons(&vus.corps);
    assert_eq!(colons.len(), 1, "{:?}", vus.corps);
    assert_eq!(colons[0]["logistic"], "Avant-poste de Toren");
    assert!(colons[0].get("contenu").is_none());
    let chez_soi = banc
        .appel(Method::GET, "/api/trains/teide", None, Some(&helia))
        .await;
    assert!(des_colons(&chez_soi.corps).is_empty());

    // Le train sans tourelle tombe.
    let pille = banc
        .appel(
            Method::POST,
            "/api/piller-train",
            Some(json!({ "flotte": 0, "course": id })),
            Some(&ilsa),
        )
        .await;
    assert_eq!(pille.statut, StatusCode::OK, "{:?}", pille.corps);
    let en_route = &pille.corps["etat"]["flottes"][0]["saut"]["pillage"];
    assert_eq!(en_route["pille"], true, "{en_route:?}");
    assert_eq!(en_route["butin"]["munitions_normale"], 100.0);

    // D957 : Helia (Teide) voit le pilleur et lui coupe la route avant le train.
    let vus = banc
        .appel(Method::GET, "/api/pilleurs-trains", None, Some(&helia))
        .await;
    assert_eq!(vus.statut, StatusCode::OK, "{:?}", vus.corps);
    let liste = vus.corps["pilleurs"].as_array().unwrap();
    assert_eq!(liste.len(), 1, "{:?}", vus.corps);
    assert_eq!(liste[0]["pilleur"], "Avant-poste d’Ilsa");
    let pillage = liste[0]["pillage"].as_i64().unwrap();
    // Ilsa, d'une autre planète, ne voit pas les pilleurs de Teide.
    let chez_ilsa = banc
        .appel(Method::GET, "/api/pilleurs-trains", None, Some(&ilsa))
        .await;
    assert!(chez_ilsa.corps["pilleurs"].as_array().unwrap().is_empty());
    let coupe = banc
        .appel(
            Method::POST,
            "/api/intercepter-pilleur",
            Some(json!({ "flotte": 0, "pillage": pillage })),
            Some(&helia),
        )
        .await;
    assert_eq!(coupe.statut, StatusCode::OK, "{:?}", coupe.corps);
    let chasse = &coupe.corps["etat"]["flottes"][0]["chasse"];
    assert_eq!(chasse["pillage"], pillage, "{chasse:?}");
    assert_eq!(
        chasse["combat"]["interception"]["pillard_detruit"], true,
        "{chasse:?}"
    );
    // D1479 : le train de Toren n'est plus attaqué : il n'aura pas de rapport.
    let chez_toren = banc
        .appel(Method::GET, "/api/base", None, Some(&toren))
        .await;
    assert!(chez_toren.corps["etat"]["train"].is_object());
    assert!(chez_toren.corps["etat"]["train"].get("attaques").is_none());
    // Le pilleur tombé ne pille plus : la course redevient normale.
    let (pille_le, interceptions): (Option<i64>, i64) = sqlx::query_as(
        "select (select pille_le from courses), (select count(*) from pillages_interceptions)",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    assert_eq!((pille_le, interceptions), (None, 1));
    let encore = banc
        .appel(
            Method::POST,
            "/api/intercepter-pilleur",
            Some(json!({ "flotte": 0, "pillage": pillage })),
            Some(&helia),
        )
        .await;
    assert_eq!(encore.statut, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(banc
        .appel(Method::GET, "/api/pilleurs-trains", None, Some(&helia))
        .await
        .corps["pilleurs"]
        .as_array()
        .unwrap()
        .is_empty());
    // À l'heure de l'interception, la flotte d'Ilsa tombe, rapatriée, sans butin.
    let lu = banc
        .appel(Method::GET, "/api/base", None, Some(&ilsa))
        .await;
    let mut etat_ilsa: EtatBase = serde_json::from_value(lu.corps["etat"].clone()).unwrap();
    let quand = etat_ilsa.flottes[0]
        .saut
        .as_ref()
        .unwrap()
        .pillage
        .as_ref()
        .unwrap()
        .rencontre;
    moteur::temps::avancer_avec(etat_ilsa.donnees(), &mut etat_ilsa, quand);
    assert!(etat_ilsa.flottes[0].saut.is_none());
    assert!(!etat_ilsa.flottes[0].soute.contains_key("munitions_normale"));
    assert!(sqlx::query("delete from pillages_interceptions")
        .execute(&base)
        .await
        .is_err());
}

/// D958 : une flotte d'une autre planète pille un train de la Capitale (un lot de l'acheminement en route) : le lot est
/// marqué pillé à la rencontre, la planète du train voit le pilleur et peut l'intercepter.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_train_de_la_capitale_se_pille(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_FINI};
    use moteur::flottes::{Flotte, Saut, Vaisseau};
    use moteur::types::IdBatiment;

    let banc = banc(base.clone());
    let tom = banc.joueur_confirme("tom@exemple.fr", "Tom", MDP).await;
    let reponse = banc
        .poster(
            "/api/inscription",
            json!({ "email": "ilsa@exemple.fr", "pseudo": "Ilsa", "mot_de_passe": MDP, "planete": "aliare" }),
        )
        .await;
    assert_eq!(reponse.statut, StatusCode::OK);
    let jeton = banc.jeton_du_dernier_mail();
    let ilsa = banc
        .poster("/api/confirmation", json!({ "jeton": jeton }))
        .await
        .cookie
        .unwrap();
    for cookie in [&tom, &ilsa] {
        banc.appel(Method::GET, "/api/base", None, Some(cookie))
            .await;
    }
    // Ilsa (Aliare), Major, huit véhicules armés en escale à Port Sélène (Teide).
    let (id, texte): (uuid::Uuid, String) =
        sqlx::query_as("select id, etat::text from bases where nom = 'Avant-poste d’Ilsa'")
            .fetch_one(&base)
            .await
            .unwrap();
    let mut e = serde_json::from_str::<EtatBase>(&texte).unwrap();
    let d = moteur::donnees::donnees();
    e.tutoriel = TUTO_FINI;
    for b in [IdBatiment::Fusionneur, IdBatiment::Faconneuse] {
        e.batiments.get_mut(&b).unwrap().niveau = 10;
    }
    let mut f = Flotte::vide([0.0, 0.0]);
    // D1129 : à sec, une flotte ne part pas.
    f.soute.insert("carburant".into(), 200.0);
    f.soute.insert("munitions_percante".into(), 500.0);
    for _ in 0..8 {
        let mut v = Vaisseau::d_usine(d, "buggy");
        v.equipements.push("veh_combat".into());
        v.contenus.insert(
            "veh_combat".into(),
            [("tourelle_percante_2".to_string(), 1.0)].into(),
        );
        v.contenus.insert(
            "veh_generateur".into(),
            [("cellule_energie".to_string(), 3.0)].into(),
        );
        f.vaisseaux.push(v);
    }
    f.saut = Some(Saut {
        ville: "port_selene".into(),
        depart: 0,
        arrivee: 1,
        retour: false,
        alerte: false,
        risque_pct: 0.0,
        resolu: true,
        zone: None,
        raid: None,
        pillage: None,
        iris: false,
    });
    e.flottes = vec![f];
    sqlx::query("update bases set etat = $2::jsonb where id = $1")
        .bind(id)
        .bind(serde_json::to_string(&e).unwrap())
        .execute(&base)
        .await
        .unwrap();
    // D1155 : un train d'État quitte la Capitale pour la gare du Superviseur 0, une longue étape (allongée pour le
    // test), chargé d'un envoi pour un bastion.
    let maintenant = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let mut reseau = moteur::trains_etat::ReseauEtat::neuf(&d.front.logistique, maintenant);
    reseau.prochain_envoi = i64::MAX / 4;
    reseau.deposer(
        "train:1",
        "gare:0",
        Some(0),
        [
            ("munitions_normale".to_string(), 400.0),
            ("carburant".to_string(), 100.0),
        ]
        .into(),
        None,
        maintenant,
    );
    reseau.trains[0].trajet = Some(moteur::trains_etat::Trajet {
        etapes: vec!["capitale".into(), "gare:0".into()],
        heures: vec![maintenant - 10, maintenant + 4 * 3_600],
        charge_le: maintenant - 70,
        passe: 0,
        vide: false,
        pille_le: None,
    });
    let lot = reseau.trains[0].id;
    sqlx::query(
        "insert into etat_trains (planete, etat) values ('teide', $1::jsonb) \
         on conflict (planete) do update set etat = excluded.etat",
    )
    .bind(serde_json::to_string(&reseau).unwrap())
    .execute(&base)
    .await
    .unwrap();
    let vus = banc
        .appel(Method::GET, "/api/trains/teide", None, Some(&ilsa))
        .await;
    let train = vus.corps["trains"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["logistic"] == "Capitale")
        .cloned()
        .expect("le train de la Capitale");
    assert_eq!(train["course"], format!("capitale:{lot}"));
    assert_eq!(
        train["tourelles"].as_u64().unwrap() as usize,
        d.ligues.train.capitale_tourelles.len()
    );
    let pille = banc
        .appel(
            Method::POST,
            "/api/piller-train",
            Some(json!({ "flotte": 0, "course": train["course"] })),
            Some(&ilsa),
        )
        .await;
    assert_eq!(pille.statut, StatusCode::OK, "{:?}", pille.corps);
    let en_route = &pille.corps["etat"]["flottes"][0]["saut"]["pillage"];
    assert_eq!(en_route["pille"], true, "{en_route:?}");
    assert_eq!(en_route["butin"]["munitions_normale"], 400.0);
    let rencontre = en_route["rencontre"].as_i64().unwrap();
    let texte: String =
        sqlx::query_scalar("select etat::text from etat_trains where planete = 'teide'")
            .fetch_one(&base)
            .await
            .unwrap();
    let apres: moteur::trains_etat::ReseauEtat = serde_json::from_str(&texte).unwrap();
    assert_eq!(
        apres.trains[0].trajet.as_ref().unwrap().pille_le,
        Some(rencontre)
    );
    let (lots, planete): (i64, String) =
        sqlx::query_as("select count(lot), max(planete) from pillages")
            .fetch_one(&base)
            .await
            .unwrap();
    assert_eq!((lots, planete.as_str()), (1, "teide"));
    // Pillé, il ne se pille plus ; Tom (Teide) voit le pilleur.
    let encore = banc
        .appel(
            Method::POST,
            "/api/piller-train",
            Some(json!({ "flotte": 0, "course": train["course"] })),
            Some(&ilsa),
        )
        .await;
    assert_eq!(encore.statut, StatusCode::UNPROCESSABLE_ENTITY);
    let chez_tom = banc
        .appel(Method::GET, "/api/pilleurs-trains", None, Some(&tom))
        .await;
    let liste = chez_tom.corps["pilleurs"].as_array().unwrap();
    assert_eq!(liste.len(), 1, "{:?}", chez_tom.corps);
    assert_eq!(liste[0]["logistic"], "Capitale");
}

/// D959 : une flotte neuve (un Buggy) à la base de ce colon, à l'emplacement 1, pour porter un colis à la gare.
async fn flotte_a_la_base(base: &PgPool, nom: &str) {
    use moteur::etat::EtatBase;
    use moteur::flottes::{Flotte, Vaisseau};
    let (id, texte): (uuid::Uuid, String) =
        sqlx::query_as("select id, etat::text from bases where nom = $1")
            .bind(nom)
            .fetch_one(base)
            .await
            .unwrap();
    let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
    let d = moteur::donnees::donnees();
    let ici = etat.position(d);
    let mut f = Flotte::vide(ici);
    // D1129 : à sec, une flotte ne part pas.
    f.soute.insert("carburant".into(), 200.0);
    f.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
    while etat.flottes.len() < 2 {
        etat.flottes.push(Flotte::vide(ici));
    }
    etat.flottes[1] = f;
    sqlx::query("update bases set etat = $2::jsonb where id = $1")
        .bind(id)
        .bind(serde_json::to_string(&etat).unwrap())
        .execute(base)
        .await
        .unwrap();
}

/// D959 : une flotte porte le colis à la gare : la course s'ouvre à l'heure du dépôt ; perdue en route, la course est
/// perdue, le colis aussi, et son prix revient à l'expéditeur à sa prochaine action.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn une_flotte_porte_le_colis_a_la_gare(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_LIBRE};

    let banc = banc(base.clone());
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    banc.appel(Method::GET, "/api/base", None, Some(&helia))
        .await;
    let regler = |f: Box<dyn Fn(&mut EtatBase)>| {
        let base = base.clone();
        async move {
            let (id, texte): (uuid::Uuid, String) = sqlx::query_as(
                "select id, etat::text from bases where nom = 'Avant-poste de Helia'",
            )
            .fetch_one(&base)
            .await
            .unwrap();
            let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
            f(&mut etat);
            sqlx::query("update bases set etat = $2::jsonb where id = $1")
                .bind(id)
                .bind(serde_json::to_string(&etat).unwrap())
                .execute(&base)
                .await
                .unwrap();
        }
    };
    regler(Box::new(|e: &mut EtatBase| {
        e.tutoriel = TUTO_LIBRE;
        e.tx = 2_000;
        e.commandes.clear();
        e.ajouter("munitions_normale", 300.0);
    }))
    .await;
    let d = moteur::donnees::donnees();
    donner_packageur(&base).await;
    let envoyer = || {
        let banc = &banc;
        let helia = helia.clone();
        let base = base.clone();
        async move {
            let r = banc
                .appel(
                    Method::POST,
                    "/api/colis/emballer",
                    Some(json!({ "contenu": { "munitions_normale": 40.0 } })),
                    Some(&helia),
                )
                .await;
            assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
            let liste = banc
                .appel(Method::GET, "/api/colis", None, Some(&helia))
                .await;
            let colis = liste.corps["colis"]
                .as_array()
                .unwrap()
                .iter()
                .find(|c| c["etat"] == "pret")
                .unwrap()["id"]
                .as_str()
                .unwrap()
                .to_string();
            let vue = banc
                .appel(Method::GET, "/api/courses", None, Some(&helia))
                .await;
            let depart = vue.corps["gare"].as_str().unwrap().to_string();
            let arrivee = vue.corps["gares"]
                .as_array()
                .unwrap()
                .iter()
                .map(|g| g.as_str().unwrap().to_string())
                .find(|g| *g != depart)
                .unwrap();
            flotte_a_la_base(&base, "Avant-poste de Helia").await;
            let r = banc
                .appel(
                    Method::POST,
                    "/api/courses/expedier",
                    Some(json!({ "flotte": 1, "colis": colis, "urgence": "normale", "gare_arrivee": arrivee, "retrait": "moi" })),
                    Some(&helia),
                )
                .await;
            assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
            let a_bord = &r.corps["etat"]["flottes"][1]["colis"];
            assert_eq!(a_bord["colis"], colis.as_str(), "{a_bord:?}");
            assert!(r.corps["etat"]["flottes"][1]["trajet"].is_object());
            (colis, r.corps["etat"]["tx"].as_i64().unwrap())
        }
    };
    let maintenant = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    // 1. Déposé : la course s'ouvre à l'heure du dépôt.
    let (colis, _) = envoyer().await;
    let etat_course = |colis: String| {
        let base = base.clone();
        async move {
            sqlx::query_as::<_, (String, i64)>(
                "select etat, depose_le from courses where colis = $1::uuid",
            )
            .bind(colis)
            .fetch_one(&base)
            .await
            .unwrap()
        }
    };
    assert_eq!(etat_course(colis.clone()).await.0, "depot");
    banc.appel(Method::GET, "/api/courses", None, Some(&helia))
        .await;
    assert_eq!(
        etat_course(colis.clone()).await.0,
        "depot",
        "pas encore déposé"
    );
    let pose = colis.clone();
    regler(Box::new(move |e: &mut EtatBase| {
        e.flottes[1].colis = None;
        e.flottes[1].trajet = None;
        e.colis_deposes.push(moteur::fret::ColisDepose {
            colis: pose.clone(),
            instant: maintenant - 30,
            perdu: false,
            pille: false,
        });
    }))
    .await;
    banc.appel(Method::GET, "/api/courses", None, Some(&helia))
        .await;
    assert_eq!(
        etat_course(colis.clone()).await,
        ("ouverte".to_string(), maintenant - 30)
    );

    // 2. Perdu en route : la course aussi, et Helia retrouve son prix à sa prochaine action.
    let (perdu, tx) = envoyer().await;
    let perte = perdu.clone();
    regler(Box::new(move |e: &mut EtatBase| {
        e.flottes[1].colis = None;
        e.colis_deposes.push(moteur::fret::ColisDepose {
            colis: perte.clone(),
            instant: maintenant - 10,
            perdu: true,
            pille: false,
        });
    }))
    .await;
    banc.appel(Method::GET, "/api/courses", None, Some(&helia))
        .await;
    assert_eq!(etat_course(perdu.clone()).await.0, "perdue");
    let colis_etat: String = sqlx::query_scalar("select etat from colis where id = $1::uuid")
        .bind(&perdu)
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!(colis_etat, "perdu");
    donner_packageur(&base).await;
    let action = banc
        .appel(
            Method::POST,
            "/api/colis/emballer",
            Some(json!({ "contenu": { "munitions_normale": 10.0 } })),
            Some(&helia),
        )
        .await;
    assert_eq!(action.statut, StatusCode::OK, "{:?}", action.corps);
    let normale = d.ligues.courses.urgence("normale").unwrap().prix_tx;
    assert_eq!(
        action.corps["etat"]["tx"].as_i64().unwrap(),
        tx + normale - d.ligues.colis.tailles[0].prix_tx
    );
}

/// D960 : une flotte d'une autre planète pille le convoi d'un colon (la flotte qui porte son colis à la gare) : à l'heure
/// de la rencontre, le convoi tombe, le colis est pillé, et l'expéditeur n'est pas remboursé.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_convoi_de_colis_se_pille(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_FINI, TUTO_LIBRE};
    use moteur::flottes::{Flotte, Saut, Vaisseau};
    use moteur::types::IdBatiment;

    let banc = banc(base.clone());
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let reponse = banc
        .poster(
            "/api/inscription",
            json!({ "email": "ilsa@exemple.fr", "pseudo": "Ilsa", "mot_de_passe": MDP, "planete": "aliare" }),
        )
        .await;
    assert_eq!(reponse.statut, StatusCode::OK);
    let jeton = banc.jeton_du_dernier_mail();
    let ilsa = banc
        .poster("/api/confirmation", json!({ "jeton": jeton }))
        .await
        .cookie
        .unwrap();
    for cookie in [&helia, &ilsa] {
        banc.appel(Method::GET, "/api/base", None, Some(cookie))
            .await;
    }
    let d = moteur::donnees::donnees();
    let regler = |nom: &'static str, f: Box<dyn Fn(&mut EtatBase)>| {
        let base = base.clone();
        async move {
            let (id, texte): (uuid::Uuid, String) =
                sqlx::query_as("select id, etat::text from bases where nom = $1")
                    .bind(nom)
                    .fetch_one(&base)
                    .await
                    .unwrap();
            let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
            f(&mut etat);
            sqlx::query("update bases set etat = $2::jsonb where id = $1")
                .bind(id)
                .bind(serde_json::to_string(&etat).unwrap())
                .execute(&base)
                .await
                .unwrap();
        }
    };
    regler(
        "Avant-poste de Helia",
        Box::new(|e: &mut EtatBase| {
            e.tutoriel = TUTO_LIBRE;
            e.tx = 2_000;
            e.commandes.clear();
            e.ajouter("munitions_normale", 300.0);
        }),
    )
    .await;
    regler(
        "Avant-poste d’Ilsa",
        Box::new(|e: &mut EtatBase| {
            let d = moteur::donnees::donnees();
            e.tutoriel = TUTO_FINI;
            for b in [IdBatiment::Fusionneur, IdBatiment::Faconneuse] {
                e.batiments.get_mut(&b).unwrap().niveau = 10;
            }
            let mut f = Flotte::vide([0.0, 0.0]);
            // D1129 : à sec, une flotte ne part pas.
            f.soute.insert("carburant".into(), 200.0);
            f.soute.insert("munitions_percante".into(), 500.0);
            for _ in 0..8 {
                let mut v = Vaisseau::d_usine(d, "buggy");
                v.equipements.push("veh_combat".into());
                v.contenus.insert(
                    "veh_combat".into(),
                    [("tourelle_percante_2".to_string(), 1.0)].into(),
                );
                v.contenus.insert(
                    "veh_generateur".into(),
                    [("cellule_energie".to_string(), 3.0)].into(),
                );
                f.vaisseaux.push(v);
            }
            f.saut = Some(Saut {
                ville: "port_selene".into(),
                depart: 0,
                arrivee: 1,
                retour: false,
                alerte: false,
                risque_pct: 0.0,
                resolu: true,
                zone: None,
                raid: None,
                pillage: None,
                iris: false,
            });
            e.flottes = vec![f];
        }),
    )
    .await;
    // Helia emballe 40 kg de munitions et les fait porter par sa flotte.
    donner_packageur(&base).await;
    let r = banc
        .appel(
            Method::POST,
            "/api/colis/emballer",
            Some(json!({ "contenu": { "munitions_normale": 40.0 } })),
            Some(&helia),
        )
        .await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    let liste = banc
        .appel(Method::GET, "/api/colis", None, Some(&helia))
        .await;
    let colis = liste.corps["colis"][0]["id"].as_str().unwrap().to_string();
    let vue = banc
        .appel(Method::GET, "/api/courses", None, Some(&helia))
        .await;
    let depart = vue.corps["gare"].as_str().unwrap().to_string();
    let arrivee = vue.corps["gares"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g.as_str().unwrap().to_string())
        .find(|g| *g != depart)
        .unwrap();
    flotte_a_la_base(&base, "Avant-poste de Helia").await;
    let r = banc
        .appel(
            Method::POST,
            "/api/courses/expedier",
            Some(json!({ "flotte": 1, "colis": colis, "urgence": "normale", "gare_arrivee": arrivee, "retrait": "moi" })),
            Some(&helia),
        )
        .await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    let tx_helia = r.corps["etat"]["tx"].as_i64().unwrap();
    // Son convoi roule une journée, pour qu'Ilsa ait le temps de le rattraper.
    regler(
        "Avant-poste de Helia",
        Box::new(|e: &mut EtatBase| {
            if let Some(t) = e.flottes[1].trajet.as_mut() {
                t.arrivee = t.depart + 86_400;
            }
        }),
    )
    .await;
    let vus = banc
        .appel(Method::GET, "/api/trains/teide", None, Some(&ilsa))
        .await;
    let convoi = vus.corps["trains"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| {
            t["course"]
                .as_str()
                .is_some_and(|c| c.starts_with("convoi:"))
        })
        .cloned()
        .expect("le convoi d'Helia");
    assert_eq!(convoi["logistic"], "Avant-poste de Helia");
    let pille = banc
        .appel(
            Method::POST,
            "/api/piller-train",
            Some(json!({ "flotte": 0, "course": convoi["course"] })),
            Some(&ilsa),
        )
        .await;
    assert_eq!(pille.statut, StatusCode::OK, "{:?}", pille.corps);
    let en_route = &pille.corps["etat"]["flottes"][0]["saut"]["pillage"];
    assert_eq!(en_route["pille"], true, "{en_route:?}");
    assert_eq!(en_route["butin"]["munitions_normale"], 40.0);
    // Le convoi attend son combat ; il n'apparaît plus comme une proie.
    let (_, texte): (uuid::Uuid, String) =
        sqlx::query_as("select id, etat::text from bases where nom = 'Avant-poste de Helia'")
            .fetch_one(&base)
            .await
            .unwrap();
    let mut etat_helia: EtatBase = serde_json::from_str(&texte).unwrap();
    let combat = etat_helia.flottes[1]
        .colis
        .as_ref()
        .and_then(|c| c.attaque.clone())
        .expect("le combat attend le convoi");
    let encore = banc
        .appel(Method::GET, "/api/trains/teide", None, Some(&ilsa))
        .await;
    assert!(!encore.corps["trains"]
        .as_array()
        .unwrap()
        .iter()
        .any(|t| t["course"] == convoi["course"]));
    // À l'heure de la rencontre, le convoi tombe : le colis est pillé.
    moteur::temps::avancer_avec(etat_helia.donnees(), &mut etat_helia, combat.instant);
    assert!(etat_helia.flottes[1].colis.is_none());
    let depot = etat_helia.colis_deposes.last().unwrap();
    assert!(depot.perdu && depot.pille, "{depot:?}");
    sqlx::query("update bases set etat = $1::jsonb where nom = 'Avant-poste de Helia'")
        .bind(serde_json::to_string(&etat_helia).unwrap())
        .execute(&base)
        .await
        .unwrap();
    banc.appel(Method::GET, "/api/courses", None, Some(&helia))
        .await;
    let (etat_course, etat_colis): (String, String) = sqlx::query_as(
        "select k.etat, c.etat from courses k join colis c on c.id = k.colis where c.id = $1::uuid",
    )
    .bind(&colis)
    .fetch_one(&base)
    .await
    .unwrap();
    assert_eq!(
        (etat_course.as_str(), etat_colis.as_str()),
        ("pillee", "pille")
    );
    // Pas de remboursement à sa prochaine action.
    donner_packageur(&base).await;
    let action = banc
        .appel(
            Method::POST,
            "/api/colis/emballer",
            Some(json!({ "contenu": { "munitions_normale": 10.0 } })),
            Some(&helia),
        )
        .await;
    assert_eq!(action.statut, StatusCode::OK, "{:?}", action.corps);
    assert_eq!(
        action.corps["etat"]["tx"].as_i64().unwrap(),
        tx_helia - d.ligues.colis.tailles[0].prix_tx
    );
}

/// D967 : la fréquence de la ligue, commune à toutes les planètes ; ses messages ne passent pas sur celle de la planète.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn le_tchat_de_la_ligue(base: PgPool) {
    let banc = banc(base.clone());
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let vera = banc.joueur_confirme("vera@exemple.fr", "Vera", MDP).await;
    for joueur in [&helia, &vera] {
        let lue = banc
            .appel(Method::GET, "/api/base", None, Some(joueur))
            .await;
        assert_eq!(lue.statut, StatusCode::OK);
    }
    sqlx::query(
        "update bases set planete = 'teide', etat = jsonb_set(jsonb_set(etat, '{tutoriel}', '100'), \
         '{planete}', '\"teide\"')",
    )
    .execute(&base)
    .await
    .unwrap();
    let ligue = |pseudo: &str, ligue: &str| {
        sqlx::query(
            "update bases b set etat = jsonb_set(b.etat, '{ligue}', to_jsonb($2::text)) from comptes c \
             where c.id = b.compte_id and c.pseudo = $1",
        )
        .bind(pseudo.to_string())
        .bind(ligue.to_string())
        .execute(&base)
    };
    // Sans ligue, pas de fréquence de ligue.
    let sans = banc
        .appel(
            Method::POST,
            "/api/tchat",
            Some(json!({ "texte": "les Raiders ?", "ligue": true })),
            Some(&helia),
        )
        .await;
    assert_eq!(sans.statut, StatusCode::UNPROCESSABLE_ENTITY);
    ligue("Helia", "raider").await.unwrap();
    ligue("Vera", "trader").await.unwrap();
    let dit = banc
        .appel(
            Method::POST,
            "/api/tchat",
            Some(json!({ "texte": "raid ce soir", "ligue": true })),
            Some(&helia),
        )
        .await;
    assert_eq!(dit.statut, StatusCode::OK, "{:?}", dit.corps);
    assert_eq!(dit.corps["ligue"], "raider");
    assert_eq!(dit.corps["messages_ligue"][0]["texte"], "raid ce soir");
    assert_eq!(dit.corps["messages"].as_array().map(Vec::len), Some(0));
    // Une Trader ne l'entend pas ; une Raider, si.
    let lu = banc
        .appel(Method::GET, "/api/tchat", None, Some(&vera))
        .await;
    assert_eq!(lu.corps["messages_ligue"].as_array().map(Vec::len), Some(0));
    assert_eq!(lu.corps["messages"].as_array().map(Vec::len), Some(0));
    ligue("Vera", "raider").await.unwrap();
    let lu = banc
        .appel(Method::GET, "/api/tchat", None, Some(&vera))
        .await;
    assert_eq!(lu.corps["messages_ligue"][0]["pseudo"], "Helia");
}

/// D1850, D1851 : le marché ouvre et sonne ; Varek (Trader) achète, son ordre pèse sur le cours de tous, ses actions passent
/// sur Aliare, un ordre en attente s'exécute à la cloche sans lui ; Helia, sans Bourse, ne voit que les monnaies.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn la_bourse_sonne_et_passe_les_ordres(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_LIBRE};

    let banc = banc(base.clone());
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let varek = banc.joueur_confirme("varek@exemple.fr", "Varek", MDP).await;
    for cookie in [&helia, &varek] {
        let lue = banc
            .appel(Method::GET, "/api/base", None, Some(cookie))
            .await;
        // Pas encore de marché : tout est à sa référence.
        assert_eq!(lue.corps["etat"]["marche"]["le"], 0);
    }
    let texte: String = sqlx::query_scalar("select etat::text from bases where nom like '%Varek'")
        .fetch_one(&base)
        .await
        .unwrap();
    let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
    etat.tutoriel = TUTO_LIBRE;
    etat.tx = 100_000;
    etat.ligue = Some(moteur::types::Ligue::Trader);
    etat.installes.push(moteur::types::IdBatiment::Bourse);
    sqlx::query("update bases set etat = $1::jsonb where nom like '%Varek'")
        .bind(serde_json::to_string(&etat).unwrap())
        .execute(&base)
        .await
        .unwrap();
    // Un bastion de Teide vient de tomber (D1854 : la Bourse n'y réagit pas toujours, et jamais deux fois).
    for _ in 0..2 {
        sqlx::query("insert into nouvelles (planete, genre, pillard, origine) values ('teide', 'bastion_tombe', '', '')")
            .execute(&base)
            .await
            .unwrap();
    }
    serveur::marche::avancer(&base).await.unwrap();
    // Entre deux cloches, rien ne bouge.
    serveur::marche::avancer(&base).await.unwrap();
    let cotations: i64 = sqlx::query_scalar("select count(*) from cotations")
        .fetch_one(&base)
        .await
        .unwrap();
    // Il ouvre avec une semaine de cotations.
    assert_eq!(cotations, 672);
    let faits: i64 =
        sqlx::query_scalar("select count(*) from nouvelles_bourse where sujet = 'bastion'")
            .fetch_one(&base)
            .await
            .unwrap();
    assert!(faits <= 1, "{faits}");
    let entendu: bool = sqlx::query_scalar("select etat->'faits' ? 'teide:bastion' from marche")
        .fetch_one(&base)
        .await
        .unwrap();
    assert!(entendu);
    let lue = banc
        .appel(Method::GET, "/api/base", None, Some(&helia))
        .await;
    let cotes = lue.corps["etat"]["marche"]["cotes"].as_object().unwrap();
    assert_eq!(cotes.len(), 3, "{cotes:?}");

    let agir =
        |action: Value| banc.appel(Method::POST, "/api/base/action", Some(action), Some(&varek));
    let lue = banc
        .appel(Method::GET, "/api/base", None, Some(&varek))
        .await;
    let avant = lue.corps["etat"]["marche"]["cotes"]["teide:sellr"]
        .as_f64()
        .unwrap();
    let achat = agir(json!({ "type": "acheter_actions", "planete": "teide", "compagnie": "sellr", "nombre": 10 })).await;
    assert_eq!(achat.statut, StatusCode::OK, "{}", achat.corps);
    // Payé au cours du marché (les buts du carnet lui versent des TX dans la même action).
    let paye = achat.corps["etat"]["historique_bourse"][0]["montant_tx"]
        .as_f64()
        .unwrap();
    assert!((paye / (800.0 * avant) - 1.015).abs() < 0.01, "{paye}");
    assert_eq!(
        achat.corps["etat"]["portefeuille"]["teide:sellr"]["nombre"],
        10
    );
    // Le cours commun a monté un peu, pour tout le monde.
    let lue = banc
        .appel(Method::GET, "/api/base", None, Some(&varek))
        .await;
    let apres = lue.corps["etat"]["marche"]["cotes"]["teide:sellr"]
        .as_f64()
        .unwrap();
    assert!(
        apres > avant && apres < avant * 1.01,
        "{avant} puis {apres}"
    );

    let passage = agir(json!({ "type": "passer_actions", "planete": "teide", "vers": "aliare", "compagnie": "sellr", "nombre": 4 })).await;
    assert_eq!(passage.statut, StatusCode::OK, "{}", passage.corps);
    assert_eq!(passage.corps["etat"]["passages_bourse"][0]["nombre"], 4);
    // Un achat à un prix déjà atteint, un autre qui ne le sera pas.
    for limite in [1_000.0, 1.0] {
        let ordre = agir(json!({ "type": "poser_ordre", "achat": true, "planete": "teide", "compagnie": "total", "nombre": 2, "limite": limite })).await;
        assert_eq!(ordre.statut, StatusCode::OK, "{}", ordre.corps);
    }
    let trop = agir(json!({ "type": "poser_ordre", "achat": true, "planete": "teide", "compagnie": "total", "nombre": 2, "limite": 1.0 })).await;
    assert_eq!(trop.statut, StatusCode::UNPROCESSABLE_ENTITY);
    // Un quart d'heure passe.
    sqlx::query("update marche set cloche = cloche - 1, etat = jsonb_set(etat, '{cloche}', to_jsonb(cloche - 1))")
        .execute(&base)
        .await
        .unwrap();
    serveur::marche::avancer(&base).await.unwrap();
    // D1853 : le marché sait ce que les Traders tiennent (six Sellr à 80 TX, les quatre autres voyagent).
    let tenus: Value = sqlx::query_scalar("select etat->'tenus' from marche")
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!(tenus, json!({ "sellr": 480.0 }));
    let texte: String = sqlx::query_scalar("select etat::text from bases where nom like '%Varek'")
        .fetch_one(&base)
        .await
        .unwrap();
    let etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
    assert_eq!(etat.ordres_bourse.len(), 1);
    assert_eq!(etat.portefeuille["teide:total"].nombre, 2);

    // Les courbes : réservées à ceux qui ont une Bourse.
    let courbe = "/api/bourse/courbes?quoi=sellr&heures=24";
    let refus = banc.appel(Method::GET, courbe, None, Some(&helia)).await;
    assert_eq!(refus.statut, StatusCode::NOT_FOUND);
    for quoi in ["sellr", "indice", "monnaie"] {
        let courbe = format!("/api/bourse/courbes?quoi={quoi}&heures=24");
        let vue = banc.appel(Method::GET, &courbe, None, Some(&varek)).await;
        assert_eq!(vue.statut, StatusCode::OK, "{}", vue.corps);
        let points = vue.corps["planetes"]["celean"].as_array().unwrap();
        // Une journée de quarts d'heure.
        assert!(points.len() > 90, "{}", points.len());
    }
}

/// D985 : Varek (Trader, avec une Bourse) met une offre de prêt ; Helia la prend ; une vente de Helia au Comptoir en
/// rembourse une part, que Varek touche en rechargeant sa base, une seule fois.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_trader_prete_et_touche_les_remboursements(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_LIBRE};

    let banc = banc(base.clone());
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let varek = banc.joueur_confirme("varek@exemple.fr", "Varek", MDP).await;
    for cookie in [&helia, &varek] {
        let lue = banc
            .appel(Method::GET, "/api/base", None, Some(cookie))
            .await;
        assert_eq!(lue.statut, StatusCode::OK);
    }
    for (nom, tx, trader) in [
        ("Avant-poste de Helia", 100, false),
        ("Avant-poste de Varek", 10_000, true),
    ] {
        let (id, texte): (uuid::Uuid, String) =
            sqlx::query_as("select id, etat::text from bases where nom = $1")
                .bind(nom)
                .fetch_one(&base)
                .await
                .unwrap();
        let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
        etat.tutoriel = TUTO_LIBRE;
        etat.tx = tx;
        etat.commandes.clear();
        etat.ajouter("plaque", 40.0);
        if trader {
            etat.ligue = Some(moteur::types::Ligue::Trader);
            etat.installes.push(moteur::types::IdBatiment::Bourse);
        }
        sqlx::query("update bases set etat = $2::jsonb where id = $1")
            .bind(id)
            .bind(serde_json::to_string(&etat).unwrap())
            .execute(&base)
            .await
            .unwrap();
    }
    // Helia n'est pas Trader : pas d'offre.
    let refus = banc
        .appel(
            Method::POST,
            "/api/prets/offrir",
            Some(json!({ "montant_tx": 1000, "taux_pct": 10.0, "jours": 7 })),
            Some(&helia),
        )
        .await;
    assert_eq!(refus.statut, StatusCode::UNPROCESSABLE_ENTITY);
    let offre = banc
        .appel(
            Method::POST,
            "/api/prets/offrir",
            Some(json!({ "montant_tx": 1000, "taux_pct": 10.0, "jours": 7 })),
            Some(&varek),
        )
        .await;
    assert_eq!(offre.statut, StatusCode::OK, "{:?}", offre.corps);
    // D1447 : 1 000 TX et 2 % d'assurance.
    assert_eq!(offre.corps["etat"]["tx"], 8_980);
    let liste = banc
        .appel(Method::GET, "/api/prets", None, Some(&helia))
        .await;
    let id = liste.corps["offres"][0]["id"].as_i64().unwrap();
    assert_eq!(liste.corps["offres"][0]["mienne"], false);
    // Varek ne peut pas prendre sa propre offre.
    let soi = banc
        .appel(
            Method::POST,
            "/api/prets/emprunter",
            Some(json!({ "offre": id })),
            Some(&varek),
        )
        .await;
    assert_eq!(soi.statut, StatusCode::UNPROCESSABLE_ENTITY);
    let pris = banc
        .appel(
            Method::POST,
            "/api/prets/emprunter",
            Some(json!({ "offre": id })),
            Some(&helia),
        )
        .await;
    assert_eq!(pris.statut, StatusCode::OK, "{:?}", pris.corps);
    assert_eq!(pris.corps["etat"]["tx"], 1_100);
    assert_eq!(pris.corps["etat"]["prets"][0]["du_tx"], 1_100);
    // Helia vend ses plaques au Comptoir, Varek les achète : une part de la vente rembourse le prêt.
    let vendu = banc
        .appel(
            Method::POST,
            "/api/comptoir/vendre",
            Some(json!({ "objet": "plaque", "quantite": 4.0, "prix_tx": 400 })),
            Some(&helia),
        )
        .await;
    assert_eq!(vendu.statut, StatusCode::OK, "{:?}", vendu.corps);
    let annonce = banc
        .appel(Method::GET, "/api/comptoir", None, Some(&varek))
        .await
        .corps["annonces"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let achat = banc
        .appel(
            Method::POST,
            "/api/comptoir/acheter",
            Some(json!({ "annonce": annonce })),
            Some(&varek),
        )
        .await;
    assert_eq!(achat.statut, StatusCode::OK, "{:?}", achat.corps);
    let d = moteur::donnees::donnees();
    let net = 400 - 400 * d.metropole.regles.taxe_pct / 100;
    let part = (net as f64 * d.capitale.prets.part_ventes_pct / 100.0).floor() as i64;
    let lue = banc
        .appel(Method::GET, "/api/base", None, Some(&helia))
        .await;
    assert_eq!(lue.corps["etat"]["prets"][0]["du_tx"], 1_100 - part);
    // Comme les courses, le Trader touche ses remboursements à son prochain geste (une nouvelle offre), une seule fois.
    let avant = achat.corps["etat"]["tx"].as_i64().unwrap();
    let autre = banc
        .appel(
            Method::POST,
            "/api/prets/offrir",
            Some(json!({ "montant_tx": 500, "taux_pct": 5.0, "jours": 3 })),
            Some(&varek),
        )
        .await;
    assert_eq!(autre.statut, StatusCode::OK, "{:?}", autre.corps);
    assert_eq!(
        autre.corps["etat"]["tx"].as_i64().unwrap(),
        avant + part - 510
    );
    let mienne = banc
        .appel(Method::GET, "/api/prets", None, Some(&varek))
        .await
        .corps["offres"][0]["id"]
        .as_i64()
        .unwrap();
    let repris = banc
        .appel(
            Method::POST,
            "/api/prets/retirer",
            Some(json!({ "offre": mienne })),
            Some(&varek),
        )
        .await;
    assert_eq!(repris.statut, StatusCode::OK, "{:?}", repris.corps);
    assert_eq!(repris.corps["etat"]["tx"].as_i64().unwrap(), avant + part);
    let accordes = banc
        .appel(Method::GET, "/api/prets", None, Some(&varek))
        .await;
    assert_eq!(accordes.corps["accordes"][0]["verse_tx"], part);
    // D1447 : Helia ne joue plus : le Trésor rend à Varek le capital qui manque, une seule fois.
    let ancien = |jours: i64| {
        sqlx::query(
            "update bases set etat = jsonb_set(etat, '{vu_le}', to_jsonb(extract(epoch from now())::bigint - $1)) \
             where nom = 'Avant-poste de Helia'",
        )
        .bind(jours * 86_400)
        .execute(&base)
    };
    ancien(60).await.unwrap();
    sqlx::query("insert into tresor (planete, tx) select planete, 5000 from bases where nom = 'Avant-poste de Varek' \
                 on conflict (planete) do update set tx = 5000")
        .execute(&base)
        .await
        .unwrap();
    let geste = || async {
        let r = banc
            .appel(
                Method::POST,
                "/api/prets/offrir",
                Some(json!({ "montant_tx": 100, "taux_pct": 5.0, "jours": 3 })),
                Some(&varek),
            )
            .await;
        assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
        r.corps["etat"]["tx"].as_i64().unwrap()
    };
    let rendu = 1_000 - part;
    assert_eq!(geste().await, avant + part + rendu - 102);
    assert_eq!(geste().await, avant + part + rendu - 204);
    let accordes = banc
        .appel(Method::GET, "/api/prets", None, Some(&varek))
        .await;
    assert_eq!(accordes.corps["accordes"][0]["assure_tx"], rendu);
    let caisse = || async {
        sqlx::query_scalar::<_, i64>(
            "select t.tx from tresor t join bases b on b.planete = t.planete where b.nom = 'Avant-poste de Varek'",
        )
        .fetch_one(&base)
        .await
        .unwrap()
    };
    assert_eq!(caisse().await, 5_000 - rendu);
    // Revenue, Helia doit toujours : son remboursement va d'abord au Trésor, Varek ne touche rien de plus.
    ancien(0).await.unwrap();
    sqlx::query("update bases set etat = jsonb_set(etat, '{tx}', '5000') where nom = 'Avant-poste de Helia'")
        .execute(&base)
        .await
        .unwrap();
    let rembourse = banc
        .appel(
            Method::POST,
            "/api/base/action",
            Some(json!({ "type": "rembourser", "pret": 0, "tx": 300 })),
            Some(&helia),
        )
        .await;
    assert_eq!(rembourse.statut, StatusCode::OK, "{:?}", rembourse.corps);
    assert_eq!(caisse().await, 5_000 - rendu + 300);
    assert_eq!(geste().await, avant + part + rendu - 306);
}

/// D1868 : prendre un prêt pendant que son Trader joue ou retire une offre ne bloque plus personne (verrous croisés sur
/// la base du Trader et les bastions : la base de données en annulait un, « erreur interne »).
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn prendre_un_pret_pendant_que_le_trader_joue(base: PgPool) {
    let banc = banc(base.clone());
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let varek = banc.joueur_confirme("varek@exemple.fr", "Varek", MDP).await;
    for cookie in [&helia, &varek] {
        let lue = banc
            .appel(Method::GET, "/api/base", None, Some(cookie))
            .await;
        assert_eq!(lue.statut, StatusCode::OK);
    }
    sqlx::query(
        "update bases set planete = 'teide', etat = etat || jsonb_build_object('tutoriel', $1::int, 'tx', 50000)",
    )
    .bind(i32::from(moteur::etat::TUTO_LIBRE))
    .execute(&base)
    .await
    .unwrap();
    for _ in 0..8 {
        let offre: i64 = sqlx::query_scalar(
            "insert into offres_pret (preteur, planete, montant_tx, taux_pct, jours) \
             select id, planete, 100, 5, 3 from bases where nom = 'Avant-poste de Varek' returning id",
        )
        .fetch_one(&base)
        .await
        .unwrap();
        let prendre = banc.appel(
            Method::POST,
            "/api/prets/emprunter",
            Some(json!({ "offre": offre })),
            Some(&helia),
        );
        let retirer = || {
            banc.appel(
                Method::POST,
                "/api/prets/retirer",
                Some(json!({ "offre": 0 })),
                Some(&varek),
            )
        };
        let jouer = || {
            banc.appel(
                Method::POST,
                "/api/base/action",
                Some(json!({ "type": "rembourser", "pret": 0, "tx": 1 })),
                Some(&varek),
            )
        };
        let (pris, a, b, c, d) = tokio::join!(prendre, retirer(), jouer(), retirer(), jouer());
        assert_eq!(pris.statut, StatusCode::OK, "{:?}", pris.corps);
        for r in [a, b, c, d] {
            assert_eq!(r.statut, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.corps);
        }
    }
}

#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn predamillion_se_joue_se_tire_et_paie(base: PgPool) {
    // D1101 : un ticket se paie et compte dans la cagnotte ; le tirage d'une semaine passée se fait une fois, paie les
    // gagnants à leur prochain geste et fait annoncer PNN.
    let banc = banc(base.clone());
    let lia = banc.joueur_confirme("lia@exemple.fr", "Lia", MDP).await;
    let lue = banc.appel(Method::GET, "/api/base", None, Some(&lia)).await;
    assert_eq!(lue.statut, StatusCode::OK);
    sqlx::query(
        "update bases set planete = 'teide', etat = jsonb_set(jsonb_set(jsonb_set(etat, '{tutoriel}', '100'), \
         '{planete}', '\"teide\"'), '{tx}', '10000')",
    )
    .execute(&base)
    .await
    .unwrap();
    let r = &moteur::donnees::donnees().tiki.predamillion;
    let tx = |corps: &serde_json::Value| corps["etat"]["tx"].as_i64().unwrap();
    let avant = banc.appel(Method::GET, "/api/base", None, Some(&lia)).await;
    let ticket = |numeros: Vec<u8>| json!({ "numeros": numeros });
    let faux = banc
        .appel(
            Method::POST,
            "/api/loterie/ticket",
            Some(ticket(vec![1, 1, 2, 3])),
            Some(&lia),
        )
        .await;
    assert_eq!(faux.statut, StatusCode::UNPROCESSABLE_ENTITY);
    let joue = banc
        .appel(
            Method::POST,
            "/api/loterie/ticket",
            Some(ticket(vec![1, 2, 3, 4])),
            Some(&lia),
        )
        .await;
    assert_eq!(joue.statut, StatusCode::OK, "{:?}", joue.corps);
    assert_eq!(tx(&joue.corps), tx(&avant.corps) - r.prix_tx);
    assert!(a_le_badge(&joue.corps, "un_de_ces_jours"), "D1748");
    for _ in 1..r.tickets_semaine {
        let encore = banc
            .appel(
                Method::POST,
                "/api/loterie/ticket",
                Some(ticket(vec![6, 7, 8, 9])),
                Some(&lia),
            )
            .await;
        assert_eq!(encore.statut, StatusCode::OK);
    }
    let trop = banc
        .appel(
            Method::POST,
            "/api/loterie/ticket",
            Some(ticket(vec![6, 7, 8, 10])),
            Some(&lia),
        )
        .await;
    assert_eq!(trop.statut, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(trop.corps["erreur"], "tickets_epuises");
    let vue = banc
        .appel(Method::GET, "/api/loterie", None, Some(&lia))
        .await;
    assert_eq!(vue.corps["tickets_semaine"], r.tickets_semaine);
    assert_eq!(
        vue.corps["cagnotte_tx"].as_i64(),
        Some(moteur::loterie::part_cagnotte(r) * i64::from(r.tickets_semaine))
    );
    // Le tirage ne se devine pas : à la place de ces tickets, toutes les grilles possibles, la semaine passée. Une seule a
    // tous les bons numéros.
    let semaine = vue.corps["semaine"].as_i64().unwrap();
    sqlx::query("delete from loterie_tickets")
        .execute(&base)
        .await
        .unwrap();
    sqlx::query(
        "insert into loterie_tickets (planete, semaine, base_id, numeros) \
         select 'preda', $1, b.id, array[x, y, z, w]::smallint[] from bases b, generate_series(1, $2) x, \
         generate_series(x + 1, $2) y, generate_series(y + 1, $2) z, generate_series(z + 1, $2) w",
    )
    .bind(semaine - 1)
    .bind(i32::from(r.numeros_max))
    .execute(&base)
    .await
    .unwrap();
    let apres = banc
        .appel(Method::GET, "/api/loterie", None, Some(&lia))
        .await;
    let dernier = &apres.corps["dernier"];
    assert_eq!(dernier["semaine"].as_i64(), Some(semaine - 1));
    assert_eq!(dernier["premiers"][0], "Avant-poste de Lia");
    assert_eq!(dernier["gagnants"][0], 1);
    assert!(dernier["gain_par_rang"][0].as_i64().unwrap() > 0);
    let gain: i64 = (0..r.rangs_pct.len())
        .map(|k| {
            dernier["gagnants"][k].as_i64().unwrap() * dernier["gain_par_rang"][k].as_i64().unwrap()
        })
        .sum();
    // Tiré une seule fois.
    let encore = banc
        .appel(Method::GET, "/api/loterie", None, Some(&lia))
        .await;
    assert_eq!(encore.corps["dernier"], *dernier);
    // Payé au prochain geste (une écriture), avec le haut fait.
    let base_avant = banc.appel(Method::GET, "/api/base", None, Some(&lia)).await;
    let rejoue = banc
        .appel(
            Method::POST,
            "/api/loterie/ticket",
            Some(ticket(vec![1, 2, 3, 4])),
            Some(&lia),
        )
        .await;
    assert_eq!(rejoue.statut, StatusCode::OK, "{:?}", rejoue.corps);
    let base_apres = banc.appel(Method::GET, "/api/base", None, Some(&lia)).await;
    assert_eq!(
        tx(&base_apres.corps),
        tx(&base_avant.corps) - r.prix_tx + gain
    );
    assert!(base_apres.corps["etat"]["hauts_faits"]
        .as_array()
        .unwrap()
        .iter()
        .any(|h| h["id"] == r.haut_fait || *h == r.haut_fait.as_str()));
    let radio = banc
        .appel(Method::GET, "/api/tchat", None, Some(&lia))
        .await;
    assert!(radio.corps["nouvelles"]
        .as_array()
        .unwrap()
        .iter()
        .any(|n| n["genre"] == "predamillion"));
}

/// D1136 (Preda, Q-K188) : le premier colon de la planète qui met en service un type de véhicule gagne Prem's ; le
/// second, non.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn prems_au_premier_qui_met_un_vehicule_en_service(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_FINI};

    let banc = banc(base.clone());
    let tom = banc.joueur_confirme("tom@exemple.fr", "Tom", MDP).await;
    let lea = banc.joueur_confirme("lea@exemple.fr", "Lea", MDP).await;
    for cookie in [&tom, &lea] {
        let lu = banc
            .appel(Method::GET, "/api/base", None, Some(cookie))
            .await;
        assert_eq!(lu.statut, StatusCode::OK, "{:?}", lu.corps);
    }
    for nom in ["Avant-poste de Tom", "Avant-poste de Lea"] {
        let (id, texte): (uuid::Uuid, String) =
            sqlx::query_as("select id, etat::text from bases where nom = $1")
                .bind(nom)
                .fetch_one(&base)
                .await
                .unwrap();
        let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
        etat.tutoriel = TUTO_FINI;
        etat.hangar.clear();
        etat.flottes.clear();
        etat.ajouter("maraudeur", 1.0);
        sqlx::query("update bases set etat = $2::jsonb where id = $1")
            .bind(id)
            .bind(serde_json::to_string(&etat).unwrap())
            .execute(&base)
            .await
            .unwrap();
    }
    let activer = json!({ "type": "activer_vaisseau", "objet": "maraudeur" });
    let prems = |corps: &serde_json::Value| {
        corps["etat"]["hauts_faits"]
            .as_array()
            .is_some_and(|h| h.iter().any(|h| h["id"] == "prems"))
    };
    let premier = banc
        .appel(
            Method::POST,
            "/api/base/action",
            Some(activer.clone()),
            Some(&tom),
        )
        .await;
    assert_eq!(premier.statut, StatusCode::OK, "{:?}", premier.corps);
    assert!(
        prems(&premier.corps),
        "{:?}",
        premier.corps["etat"]["hauts_faits"]
    );
    let second = banc
        .appel(Method::POST, "/api/base/action", Some(activer), Some(&lea))
        .await;
    assert_eq!(second.statut, StatusCode::OK, "{:?}", second.corps);
    assert!(!prems(&second.corps));
}

/// Une colonie dont le colon a joué il y a tant de secondes.
fn colonie_vue_le(planete: &str, il_y_a_s: i64) -> String {
    let maintenant = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let mut e = moteur::etat::EtatBase::arrivee_sur(planete, maintenant - il_y_a_s);
    e.vu_le = maintenant - il_y_a_s;
    serde_json::to_string(&e).unwrap()
}

/// Des colonies à toutes les places de la planète sauf `libres`, vues il y a tant de secondes ; la dernière place d'abord.
async fn peupler(base: &PgPool, planete: &str, libres: usize, il_y_a_s: i64) {
    let mut places = moteur::donnees::donnees_de(planete)
        .carte
        .emplacements
        .clone();
    places.sort_by_key(|e| std::cmp::Reverse(e.ordre));
    places.truncate(places.len() - libres);
    let lieux: Vec<i32> = places.iter().map(|e| e.lieu as i32).collect();
    sqlx::query(
        "with p as (select row_number() over () n, lieu from unnest($2::int[]) lieu), \
         c as (insert into comptes (email, pseudo, mdp_hash) \
         select $1 || n || '@exemple.fr', $1 || n, 'x' from p returning id, pseudo) \
         insert into bases (compte_id, planete, nom, etat) \
         select c.id, $1, 'Base ' || c.pseudo, jsonb_set($3::jsonb, '{emplacement}', to_jsonb(p.lieu)) \
         from c join p on c.pseudo = $1 || p.n",
    )
    .bind(planete)
    .bind(lieux)
    .bind(colonie_vue_le(planete, il_y_a_s))
    .execute(base)
    .await
    .unwrap();
}

/// Des comptes confirmés, sans base, et leurs sessions.
async fn nouveaux(banc: &Banc, noms: &[&str]) -> Vec<String> {
    let mut sessions = Vec::new();
    for nom in noms {
        sessions.push(
            banc.joueur_confirme(&format!("{}@exemple.fr", nom.to_lowercase()), nom, MDP)
                .await,
        );
    }
    sessions
}

/// Des colons qui arrivent en même temps ont chacun leur place.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn deux_arrivees_ne_prennent_pas_la_meme_place(base: PgPool) {
    let banc = banc(base.clone());
    let noms = [
        "Anna", "Boris", "Chloe", "Dario", "Elena", "Felix", "Gaspard", "Hana",
    ];
    let sessions = nouveaux(&banc, &noms).await;
    let mut taches = Vec::new();
    for session in sessions {
        let app = banc.app.clone();
        taches.push(tokio::spawn(async move {
            let requete = Request::builder()
                .uri("/api/base")
                .header(header::COOKIE, session)
                .body(Body::empty())
                .unwrap();
            app.oneshot(requete).await.unwrap().status()
        }));
    }
    for t in taches {
        assert_eq!(t.await.unwrap(), StatusCode::OK);
    }
    let places: i64 = sqlx::query_scalar("select count(distinct etat->>'emplacement') from bases")
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!(places, noms.len() as i64);
}

/// Une colonie délaissée ne compte pas : plus de place libre, la plus ancienne cède la sienne, et son colon se réinstalle sans
/// rien perdre. Que des colons présents : la planète est pleine.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn une_colonie_delaissee_cede_sa_place_a_un_arrivant(base: PgPool) {
    let banc = banc(base.clone());
    let arrivants = nouveaux(&banc, &["Iris", "Jonas"]).await;
    peupler(&base, "teide", 0, 60).await;
    let age = moteur::donnees::donnees().metropole.peuplement.abandon_s;
    let d = moteur::donnees::donnees();
    let place = d.carte.emplacements[0].lieu;
    // Une seule ne joue plus.
    let mut partie: moteur::etat::EtatBase =
        serde_json::from_str(&colonie_vue_le("teide", age + 60)).unwrap();
    partie.emplacement = place;
    sqlx::query("update bases set etat = $1::jsonb where (etat->>'emplacement')::bigint = $2")
        .bind(serde_json::to_string(&partie).unwrap())
        .bind(i64::from(place))
        .execute(&base)
        .await
        .unwrap();
    let vu = banc.appel(Method::GET, "/api/peuplement", None, None).await;
    assert_eq!(vu.corps["planetes"][0]["accueille"], true, "{:?}", vu.corps);
    let iris = banc
        .appel(Method::GET, "/api/base", None, Some(&arrivants[0]))
        .await;
    assert_eq!(iris.statut, StatusCode::OK, "{:?}", iris.corps);
    assert_eq!(iris.corps["planete"], "teide");
    assert_eq!(iris.corps["etat"]["emplacement"], place);
    let cedees: i64 = sqlx::query_scalar(
        "select count(*) from bases where etat->>'place_cedee' = 'true' and etat->>'emplacement' = '0'",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    assert_eq!(cedees, 1);
    // Pleine de colons présents : Jonas, qui l'avait choisie, arrive sur une autre planète.
    let vu = banc.appel(Method::GET, "/api/peuplement", None, None).await;
    assert_eq!(
        vu.corps["planetes"][0]["accueille"], false,
        "{:?}",
        vu.corps
    );
    let jonas = banc
        .appel(Method::GET, "/api/base", None, Some(&arrivants[1]))
        .await;
    assert_eq!(jonas.statut, StatusCode::OK, "{:?}", jonas.corps);
    assert_ne!(jonas.corps["planete"], "teide");
}

/// Huit mots de passe faux ferment la porte à celui qui les tape, pas au vrai joueur.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn on_ne_bloque_pas_la_connexion_d_un_autre(base: PgPool) {
    let banc = banc(base.clone());
    banc.joueur_confirme("kim@exemple.fr", "Kim", MDP).await;
    let essayer = |ip: &'static str, mdp: &'static str| {
        let app = banc.app.clone();
        async move {
            let corps = json!({ "email": "kim@exemple.fr", "mot_de_passe": mdp });
            let requete = Request::builder()
                .method(Method::POST)
                .uri("/api/connexion")
                .header(header::CONTENT_TYPE, "application/json")
                .header("x-forwarded-for", ip)
                .body(Body::from(corps.to_string()))
                .unwrap();
            app.oneshot(requete).await.unwrap().status()
        }
    };
    for _ in 0..8 {
        assert_eq!(
            essayer("198.51.100.4", "faux-mot-de-passe").await,
            StatusCode::UNAUTHORIZED
        );
    }
    assert_eq!(
        essayer("198.51.100.4", MDP).await,
        StatusCode::TOO_MANY_REQUESTS
    );
    assert_eq!(
        essayer("1.2.3.4, 198.51.100.4", MDP).await,
        StatusCode::TOO_MANY_REQUESTS
    );
    assert_eq!(essayer("203.0.113.7", MDP).await, StatusCode::OK);
}

/// D1141 (Preda, Q-K128) : une planète pleine n'accueille plus ; les trois pleines, le système suivant n'étant pas
/// encore dans le jeu, l'inscription est fermée. La page d'inscription voit quelles planètes accueillent.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn une_planete_pleine_n_accueille_plus(base: PgPool) {
    let banc = banc(base.clone());
    let max = i64::from(moteur::donnees::donnees().metropole.peuplement.colons_max);
    let remplir = |planete: &'static str| {
        let base = base.clone();
        async move {
            sqlx::query(
                "with c as (insert into comptes (email, pseudo, mdp_hash) \
                 select $1 || g || '@exemple.fr', $1 || g, 'x' from generate_series(1, $2) g returning id, pseudo) \
                 insert into bases (compte_id, planete, nom, etat) select id, $1, 'Base ' || pseudo, $3::jsonb from c",
            )
            .bind(planete)
            .bind(max)
            .bind(colonie_vue_le(planete, 0))
            .execute(&base)
            .await
            .unwrap();
        }
    };
    let vu = banc.appel(Method::GET, "/api/peuplement", None, None).await;
    assert_eq!(vu.statut, StatusCode::OK, "{:?}", vu.corps);
    assert_eq!(vu.corps["systeme"], 0);
    assert_eq!(vu.corps["complet"], false);
    assert_eq!(vu.corps["planetes"].as_array().unwrap().len(), 3);

    remplir("aliare").await;
    let vu = banc.appel(Method::GET, "/api/peuplement", None, None).await;
    let aliare = vu.corps["planetes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["id"] == "aliare")
        .cloned()
        .unwrap();
    assert_eq!(aliare["accueille"], false);
    // D1478 : ce qui entoure la prochaine base, sur les planètes qui accueillent seulement.
    assert!(aliare["arrivee"].is_null());
    let teide = &vu.corps["planetes"][0];
    assert_eq!(teide["id"], "teide");
    assert!(teide["arrivee"]["ville_km"].as_u64().unwrap() > 0);
    assert!(teide["arrivee"]["superviseur_km"].as_u64().unwrap() > 0);
    assert_eq!(teide["arrivee"]["exotique"], "teidite");
    assert_eq!(aliare["colons"], max);
    let refus = banc
        .poster(
            "/api/inscription",
            json!({ "email": "ilsa@exemple.fr", "pseudo": "Ilsa", "mot_de_passe": MDP, "planete": "aliare" }),
        )
        .await;
    assert!(refus.statut.is_client_error(), "{:?}", refus.corps);
    assert!(
        format!("{:?}", refus.corps).contains("planete_pleine"),
        "{:?}",
        refus.corps
    );
    // Une autre planète accueille encore.
    let ok = banc
        .poster(
            "/api/inscription",
            json!({ "email": "tom@exemple.fr", "pseudo": "Tom", "mot_de_passe": MDP, "planete": "celean" }),
        )
        .await;
    assert_eq!(ok.statut, StatusCode::OK, "{:?}", ok.corps);

    // Les trois pleines : on bascule sur le système suivant, qui n'est pas encore dans le jeu.
    remplir("teide").await;
    remplir("celean").await;
    let vu = banc.appel(Method::GET, "/api/peuplement", None, None).await;
    assert_eq!(vu.corps["systeme"], 1);
    assert_eq!(vu.corps["complet"], true);
    let ferme = banc
        .poster(
            "/api/inscription",
            json!({ "email": "lea@exemple.fr", "pseudo": "Lea", "mot_de_passe": MDP }),
        )
        .await;
    assert!(
        format!("{:?}", ferme.corps).contains("serveur_complet"),
        "{:?}",
        ferme.corps
    );
}

/// D1154 : un colon achète de la roche brute à une mine d'État : ce qu'il paie va au Trésor de la planète, et le registre
/// de l'État inscrit la mine pleine au départ, puis l'achat ; au second achat, ce que les robots ont extrait entre-temps.
/// Le registre refait le stock de la mine.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn une_mine_d_etat_tient_son_registre_et_paie_le_tresor(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_LIBRE};
    use moteur::flottes::{Flotte, Vaisseau};

    let banc = banc(base.clone());
    let cookie = banc.joueur_confirme("mina@exemple.fr", "Mina", MDP).await;
    let lue = banc
        .appel(Method::GET, "/api/base", None, Some(&cookie))
        .await;
    assert_eq!(lue.statut, StatusCode::OK);
    let d = moteur::donnees::donnees();
    let mine = &d.capitale.mines[0];
    let article = &mine.article[0];
    let (id, texte): (uuid::Uuid, String) =
        sqlx::query_as("select id, etat::text from bases where nom = 'Avant-poste de Mina'")
            .fetch_one(&base)
            .await
            .unwrap();
    let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
    etat.tutoriel = TUTO_LIBRE;
    etat.tx = 10_000;
    let mut flotte = Flotte::vide(moteur::infrastructures::point_mine(d, mine).unwrap());
    flotte.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
    etat.flottes.push(flotte);
    let n = etat.flottes.len() - 1;
    sqlx::query("update bases set etat = $2::jsonb where id = $1")
        .bind(id)
        .bind(serde_json::to_string(&etat).unwrap())
        .execute(&base)
        .await
        .unwrap();
    let tresor = |base: PgPool| async move {
        sqlx::query_scalar::<_, i64>(
            "select coalesce((select tx from tresor where planete = 'teide'), 0)",
        )
        .fetch_one(&base)
        .await
        .unwrap()
    };
    let avant = tresor(base.clone()).await;
    let acheter = json!({ "type": "acheter_mine", "flotte": n, "mine": mine.id, "objet": article.objet, "quantite": 10 });
    let achat = banc
        .appel(
            Method::POST,
            "/api/base/action",
            Some(acheter.clone()),
            Some(&cookie),
        )
        .await;
    assert_eq!(achat.statut, StatusCode::OK, "{:?}", achat.corps);
    let prix = (10.0 * article.prix_tx - 1e-9).ceil() as i64;
    assert_eq!(tresor(base.clone()).await - avant, prix);
    let lignes: Vec<(String, f64, String, String)> = sqlx::query_as(
        "select cause, quantite, de, vers from etat_registre where planete = 'teide' \
         and (de like 'mine:%' or vers like 'mine:%') order by id",
    )
    .fetch_all(&base)
    .await
    .unwrap();
    let kg = 10.0 * d.objet(&article.objet).unwrap().poids_kg;
    let ici = format!("mine:{}", mine.id);
    assert_eq!(lignes.len(), 2, "{lignes:?}");
    assert_eq!(lignes[0].0, "dotation_initiale");
    assert_eq!(lignes[0].1, d.capitale.mine_stock.max_kg);
    assert_eq!(lignes[1].0, "achat_joueur");
    assert_eq!((lignes[1].1, &lignes[1].2), (kg, &ici));
    assert_eq!(lignes[1].3, format!("base:{id}"));
    // Une heure plus tard (on recule l'achat d'une heure), le second achat inscrit d'abord ce que les robots ont extrait.
    sqlx::query("update stocks_mines set le = le - 3600")
        .execute(&base)
        .await
        .unwrap();
    let encore = banc
        .appel(
            Method::POST,
            "/api/base/action",
            Some(acheter),
            Some(&cookie),
        )
        .await;
    assert_eq!(encore.statut, StatusCode::OK, "{:?}", encore.corps);
    let causes: Vec<(String, f64)> = sqlx::query_as(
        "select cause, quantite from etat_registre where planete = 'teide' \
         and (de like 'mine:%' or vers like 'mine:%') order by id",
    )
    .fetch_all(&base)
    .await
    .unwrap();
    assert_eq!(causes.len(), 4, "{causes:?}");
    assert_eq!(causes[2].0, "extraction");
    assert!((causes[2].1 - kg).abs() < 1e-6, "{causes:?}");
    // Le registre refait le stock de la mine : plein, moins deux achats, plus ce qui est revenu.
    let net: f64 = sqlx::query_scalar(
        "select sum(case when vers = $1 then quantite else 0 end) - sum(case when de = $1 then quantite else 0 end) \
         from etat_registre where planete = 'teide'",
    )
    .bind(&ici)
    .fetch_one(&base)
    .await
    .unwrap();
    let manque: f64 = sqlx::query_scalar("select kg from stocks_mines where planete = 'teide'")
        .fetch_one(&base)
        .await
        .unwrap();
    assert!(
        (net - (d.capitale.mine_stock.max_kg - manque)).abs() < 1e-6,
        "{net} {manque}"
    );
}

/// D1155 (lot T2) : les trains d'État portent les envois de la Capitale de gare en gare, et le registre suit chaque
/// mouvement : au passage d'un colon, le stock de chaque lieu de l'État (Capitale, gares, trains, mines) vaut ce que
/// ses lignes y laissent.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn les_trains_d_etat_tiennent_le_registre(base: PgPool) {
    let banc = banc(base.clone());
    let cookie = banc.joueur_confirme("rail@exemple.fr", "Rail", MDP).await;
    let lue = banc
        .appel(Method::GET, "/api/base", None, Some(&cookie))
        .await;
    assert_eq!(lue.statut, StatusCode::OK);
    let d = moteur::donnees::donnees();
    let maintenant = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    // Le réseau a été laissé il y a trois heures, la Capitale devait envoyer juste après.
    let mut reseau =
        moteur::trains_etat::ReseauEtat::neuf(&d.front.logistique, maintenant - 3 * 3_600);
    reseau.prochain_envoi = maintenant - 3 * 3_600 + 60;
    sqlx::query(
        "insert into etat_trains (planete, etat) values ('teide', $1::jsonb) \
         on conflict (planete) do update set etat = excluded.etat",
    )
    .bind(serde_json::to_string(&reseau).unwrap())
    .execute(&base)
    .await
    .unwrap();
    // Le registre et les stocks repartent de zéro avec le réseau.
    // D1320 : et les stocks des couvées (elles reçoivent leur dotation au prochain passage).
    for requete in [
        "delete from etat_registre",
        "delete from etat_stocks",
        "update couvees set stock = null",
    ] {
        sqlx::query(requete).execute(&base).await.unwrap();
    }
    let encore = banc
        .appel(Method::GET, "/api/base", None, Some(&cookie))
        .await;
    assert_eq!(encore.statut, StatusCode::OK);
    type Ligne = (String, f64, String, String, String, Option<String>);
    let lignes: Vec<Ligne> = sqlx::query_as(
        "select objet, quantite, de, vers, cause, reference from etat_registre \
         where planete = 'teide' order by id",
    )
    .fetch_all(&base)
    .await
    .unwrap();
    let causes: std::collections::BTreeSet<&str> = lignes.iter().map(|l| l.4.as_str()).collect();
    // D1156 : la Capitale envoie sur sa dotation de départ (ses ateliers attendent la roche de ses mines).
    for c in [
        "dotation_initiale",
        "chargement",
        "dechargement",
        "livraison_bastion",
    ] {
        assert!(causes.contains(c), "{c} : {causes:?}");
    }
    // D1158 : plus de plaques gratuites : ses trains lui portent plaques et carburant, ce qui manque à son dépôt.
    for objet in ["plaque", "carburant"] {
        assert!(
            lignes
                .iter()
                .any(|l| l.4 == "livraison_bastion" && l.0 == objet && l.3.starts_with("bastion:")),
            "{objet}"
        );
    }
    // D1159 : ses premiers habitants (sa Résidence), et des escouades pour sa réserve.
    for objet in ["habitant", "escouade"] {
        assert!(
            lignes
                .iter()
                .any(|l| l.4 == "dotation_initiale" && l.0 == objet && l.3 == "capitale"),
            "{objet}"
        );
    }
    // Sa dotation initiale (D1158) : chaque bastion créé l'a reçue, garnison comprise.
    let posees: Vec<Option<f64>> =
        sqlx::query_scalar("select tourelles from bastions where planete = 'teide'")
            .fetch_all(&base)
            .await
            .unwrap();
    assert!(!posees.is_empty() && posees.iter().all(|t| t.is_some_and(|n| n >= 12.0)));
    // Le contrôle : le registre refait ce que tient chaque lieu de l'État.
    let mouvements: Vec<moteur::registre::Mouvement> = lignes
        .iter()
        .map(|(objet, q, de, vers, cause, _)| {
            let cause = match cause.as_str() {
                "fabrication_sortie" => moteur::registre::Cause::Fabrication,
                "fabrication_entree" => moteur::registre::Cause::FabricationEntree,
                "dotation_initiale" => moteur::registre::Cause::DotationInitiale,
                "extraction" => moteur::registre::Cause::Extraction,
                "commande_jour" => moteur::registre::Cause::CommandeJour,
                "chargement" => moteur::registre::Cause::Chargement,
                "dechargement" => moteur::registre::Cause::Dechargement,
                "passage" => moteur::registre::Cause::Passage,
                "livraison_bastion" => moteur::registre::Cause::LivraisonBastion,
                "export" => moteur::registre::Cause::Export,
                // D1320 : les unités de l'Essaim, de couvée en horde.
                "ponte" => moteur::registre::Cause::Ponte,
                "depart_horde" => moteur::registre::Cause::DepartHorde,
                "retour_horde" => moteur::registre::Cause::RetourHorde,
                "mort_horde" => moteur::registre::Cause::MortHorde,
                // D1322 : reines, essaimages, garnisons, invasions.
                "ponte_reine" => moteur::registre::Cause::PonteReine,
                "envoi_reine" => moteur::registre::Cause::EnvoiReine,
                "essaimage" => moteur::registre::Cause::Essaimage,
                "garnison" => moteur::registre::Cause::Garnison,
                "invasion" => moteur::registre::Cause::Invasion,
                autre => panic!("cause inattendue : {autre}"),
            };
            moteur::registre::Mouvement::new(objet, *q, de.clone(), vers.clone(), cause)
        })
        .collect();
    let compte = moteur::registre::bilan(&mouvements);
    let texte: String =
        sqlx::query_scalar("select etat::text from etat_trains where planete = 'teide'")
            .fetch_one(&base)
            .await
            .unwrap();
    let mut apres: moteur::trains_etat::ReseauEtat = serde_json::from_str(&texte).unwrap();
    let stocks: Vec<(String, String, f64)> =
        sqlx::query_as("select lieu, objet, quantite from etat_stocks where planete = 'teide'")
            .fetch_all(&base)
            .await
            .unwrap();
    for (lieu, objet, q) in stocks {
        apres.stocks.entry(lieu).or_default().insert(objet, q);
    }
    let mut tenus = apres.stocks_tenus();
    // D1320 : le stock de chaque couvée (au registre, ses survivantes comptent dès le combat).
    let couvees: Vec<(i32, String)> = sqlx::query_as(
        "select ruche, stock::text from couvees where planete = 'teide' and stock is not null",
    )
    .fetch_all(&base)
    .await
    .unwrap();
    for (ruche, texte) in couvees {
        let s: moteur::couvees::StockCouvee = serde_json::from_str(&texte).unwrap();
        let q = s.unites + s.retours.iter().map(|r| r.1).sum::<f64>();
        // D1322 : et ses reines (celles qu'elle a, et la réserve du grand nid).
        let reines = s.reines.unwrap_or(0) as f64 + s.reserve_reines.floor();
        for (objet, q) in [
            (moteur::registre::UNITES_ESSAIM, q),
            (moteur::registre::REINES_ESSAIM, reines),
        ] {
            if q.abs() > 1e-9 {
                tenus.insert(
                    (moteur::registre::couvee(ruche as usize), objet.to_string()),
                    q,
                );
            }
        }
    }
    for (cle, c) in &compte {
        let q = tenus.get(cle).copied().unwrap_or(0.0);
        assert!((q - c).abs() < 1e-6, "{cle:?} : tenu {q}, registre {c}");
    }
    for (cle, q) in &tenus {
        let c = compte.get(cle).copied().unwrap_or(0.0);
        assert!((q - c).abs() < 1e-6, "{cle:?} : tenu {q}, registre {c}");
    }
    // Chaque envoi livré est passé par la gare de son bastion.
    let livre = lignes
        .iter()
        .find(|l| l.4 == "livraison_bastion")
        .expect("un envoi livré");
    assert!(
        livre.2.starts_with("gare:") || livre.2 == "capitale",
        "{livre:?}"
    );
    assert!(livre.3.starts_with("bastion:"), "{livre:?}");
}

/// D1157 : une mine de la carte attaquée tombe à 0 % ; sa fiche le dit, et la Foreuse de la Capitale perd 20 % de sa
/// productivité le temps qu'elle se répare.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn une_mine_tombee_ralentit_la_capitale(base: PgPool) {
    let banc = banc(base.clone());
    let cookie = banc.joueur_confirme("mine@exemple.fr", "Mineur", MDP).await;
    let lue = banc
        .appel(Method::GET, "/api/base", None, Some(&cookie))
        .await;
    assert_eq!(lue.statut, StatusCode::OK);
    let liste = banc
        .appel(
            Method::GET,
            "/api/infrastructures/teide",
            None,
            Some(&cookie),
        )
        .await;
    assert_eq!(liste.statut, StatusCode::OK, "{:?}", liste.corps);
    let fiches = liste.corps.as_array().unwrap();
    let intacte = |f: &&Value| f["etat_pct"].as_f64() == Some(100.0);
    // Toutes intactes, sauf celles qu'un danger de la planète vient de toucher (D1166) : l'essai vaut à toute heure.
    let maintenant = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let touchees: std::collections::BTreeSet<String> = moteur::infrastructures::coups_des_dangers(
        moteur::donnees::donnees_de("teide"),
        maintenant - 30 * 86_400,
        maintenant,
    )
    .into_iter()
    .map(|(id, _)| id)
    .collect();
    for f in fiches {
        assert!(
            f["etat_pct"].as_f64() == Some(100.0) || touchees.contains(f["id"].as_str().unwrap()),
            "{f:?}"
        );
    }
    for sorte in [
        "mine",
        "raffinerie",
        "usine_munitions",
        "habitation",
        "arsenal",
    ] {
        assert!(fiches.iter().any(|f| f["sorte"] == sorte), "{sorte}");
    }
    // D1834 : l'exotique à piller ne se trouve que dans les mines.
    for f in fiches {
        let kg = f["exotique_kg"].as_f64().unwrap();
        assert_eq!(kg > 0.0, f["sorte"] == "mine", "{f}");
    }
    let mut mines = fiches.iter().filter(|f| f["sorte"] == "mine");
    let mine = mines.find(intacte).unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    let id: uuid::Uuid = sqlx::query_scalar("select id from bases limit 1")
        .fetch_one(&base)
        .await
        .unwrap();
    sqlx::query(
        "insert into sabotages (attaquant, flotte, planete, superviseur, infrastructure, arrivee, arrivee_le, degats, resolu) \
         values ($1, 0, 'teide', -1, $2, 0, now() - interval '1 second', 100, true)",
    )
    .bind(id)
    .bind(&mine)
    .execute(&base)
    .await
    .unwrap();
    let liste = banc
        .appel(
            Method::GET,
            "/api/infrastructures/teide",
            None,
            Some(&cookie),
        )
        .await;
    let f = liste
        .corps
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["id"] == mine.as_str())
        .unwrap()
        .clone();
    assert!(f["etat_pct"].as_f64().unwrap() < 1.0, "{f:?}");
    assert!(
        (f["perte_pct"].as_f64().unwrap() - 20.0).abs() < 0.5,
        "{f:?}"
    );
    // Au passage suivant, la Foreuse de la Capitale perd ces 20 %, et ce que les dangers ôtent aux autres mines.
    let perte: f64 = liste
        .corps
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| {
            let servis = f["ateliers"].as_array().unwrap();
            servis.iter().any(|a| a == "foreuse")
        })
        .map(|f| f["perte_pct"].as_f64().unwrap())
        .sum();
    banc.appel(Method::GET, "/api/base", None, Some(&cookie))
        .await;
    let usines = banc
        .appel(Method::GET, "/api/capitale/usines", None, Some(&cookie))
        .await;
    let foreuse = usines.corps["capitale"]["batiments"]
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["id"] == "foreuse")
        .unwrap()
        .clone();
    assert!(
        (foreuse["productivite"].as_f64().unwrap() - (1.0 - perte / 100.0)).abs() < 0.01,
        "perte {perte}, {foreuse:?}"
    );
}

/// D1160 (lot T6), D1167 : un Superviseur se répare seul (100 % en 24 h) ; les robots de son Chantier posent en plus les
/// plaques de sa gare ; leurs soins sont gardés et le registre suit les plaques posées.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_superviseur_se_repare_seul_et_avec_ses_robots(base: PgPool) {
    let banc = banc(base.clone());
    let cookie = banc.joueur_confirme("gare@exemple.fr", "Gare", MDP).await;
    assert_eq!(
        banc.appel(Method::GET, "/api/base", None, Some(&cookie))
            .await
            .statut,
        StatusCode::OK
    );
    // Le premier passage a doté les gares.
    let dote: f64 = sqlx::query_scalar(
        "select quantite from etat_stocks where planete = 'teide' and lieu = 'gare:0' and objet = 'plaque'",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    assert!(dote > 0.0);
    let id: uuid::Uuid = sqlx::query_scalar("select id from bases limit 1")
        .fetch_one(&base)
        .await
        .unwrap();
    let recule = |secondes: i64| {
        let base = base.clone();
        async move {
            let maintenant = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs() as i64;
            sqlx::query(
                "update etat_trains set etat = jsonb_set(etat, '{soigne_le}', to_jsonb($1::bigint)) \
                 where planete = 'teide'",
            )
            .bind(maintenant - secondes)
            .execute(&base)
            .await
            .unwrap();
        }
    };
    // Abîmé de 30 points il y a trois heures, sa gare vide : il ne s'est réparé que seul.
    sqlx::query(
        "insert into sabotages (attaquant, flotte, planete, superviseur, arrivee, arrivee_le, degats, resolu) \
         values ($1, 0, 'teide', 0, 0, now() - interval '3 hours', 30, true)",
    )
    .bind(id)
    .execute(&base)
    .await
    .unwrap();
    sqlx::query("update etat_stocks set quantite = 0 where planete = 'teide' and lieu = 'gare:0' and objet = 'plaque'")
        .execute(&base)
        .await
        .unwrap();
    recule(3 * 3600).await;
    assert_eq!(
        banc.appel(Method::GET, "/api/base", None, Some(&cookie))
            .await
            .statut,
        StatusCode::OK
    );
    assert!(
        (banc
            .appel(Method::GET, "/api/superviseurs/teide", None, Some(&cookie))
            .await
            .corps["etats"][0]["pct"]
            .as_f64()
            .unwrap()
            - (70.0
                + 3.0
                    * moteur::donnees::donnees()
                        .flottes
                        .combat
                        .sabotage
                        .reparation_pct_h))
            .abs()
            < 0.1
    );
    // Avec des plaques à sa gare, ses robots les posent (au plus vite de leur travail).
    sqlx::query("update etat_stocks set quantite = 1000 where planete = 'teide' and lieu = 'gare:0' and objet = 'plaque'")
        .execute(&base)
        .await
        .unwrap();
    recule(3 * 3600).await;
    assert_eq!(
        banc.appel(Method::GET, "/api/base", None, Some(&cookie))
            .await
            .statut,
        StatusCode::OK
    );
    assert!(
        banc.appel(Method::GET, "/api/superviseurs/teide", None, Some(&cookie))
            .await
            .corps["etats"][0]["pct"]
            .as_f64()
            .unwrap()
            > 99.0
    );
    let soins: i64 =
        sqlx::query_scalar("select count(*) from soins_structures where structure = 0")
            .fetch_one(&base)
            .await
            .unwrap();
    assert!(soins > 0);
    let posees: f64 = sqlx::query_scalar(
        "select coalesce(sum(quantite), 0) from etat_registre where cause = 'reparation' and de = 'gare:0'",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    // Seul 4,17 points par heure, ses deux robots 8,33 : ils font les deux tiers des 30 points, à 2 plaques le point.
    assert!((posees - 40.0).abs() < 3.0, "{posees}");
}

/// D1169 : un Superviseur très abîmé reçoit une flotte de Réparateurs de la Capitale, avec des plaques et du carburant
/// en soute ; sa page de Chantier la montre, le registre l'inscrit.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn la_capitale_envoie_ses_reparateurs(base: PgPool) {
    let banc = banc(base.clone());
    let cookie = banc
        .joueur_confirme("repare@exemple.fr", "Repare", MDP)
        .await;
    let lue = banc
        .appel(Method::GET, "/api/base", None, Some(&cookie))
        .await;
    assert_eq!(lue.statut, StatusCode::OK);
    let id: uuid::Uuid = sqlx::query_scalar("select id from bases limit 1")
        .fetch_one(&base)
        .await
        .unwrap();
    sqlx::query(
        "insert into sabotages (attaquant, flotte, planete, superviseur, arrivee, arrivee_le, degats, resolu) \
         values ($1, 0, 'teide', 0, 0, now() - interval '1 minute', 60, true)",
    )
    .bind(id)
    .execute(&base)
    .await
    .unwrap();
    let r = &moteur::donnees::donnees()
        .capitale
        .ateliers_capitale
        .reparateurs;
    for (objet, q) in [
        (r.vaisseau.as_str(), 3.0),
        ("plaque", 100_000.0),
        ("carburant", 100_000.0),
    ] {
        sqlx::query(
            "insert into etat_stocks (planete, lieu, objet, quantite) values ('teide', 'capitale', $1, $2) \
             on conflict (planete, lieu, objet) do update set quantite = excluded.quantite",
        )
        .bind(objet)
        .bind(q)
        .execute(&base)
        .await
        .unwrap();
    }
    let lue = banc
        .appel(Method::GET, "/api/base", None, Some(&cookie))
        .await;
    assert_eq!(lue.statut, StatusCode::OK);
    let chantiers = banc
        .appel(
            Method::GET,
            "/api/chantiers-etat/teide",
            None,
            Some(&cookie),
        )
        .await
        .corps;
    let sup = chantiers
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == "superviseur:0")
        .unwrap()
        .clone();
    let flottes = sup["reparateurs"].as_array().unwrap();
    assert_eq!(flottes.len(), 1, "{sup}");
    assert_eq!(
        flottes[0]["vaisseaux"].as_u64(),
        Some(u64::from(r.par_flotte.min(3)))
    );
    assert!(flottes[0]["plaques"].as_f64().unwrap() > 1.0);
    let chargees: i64 = sqlx::query_scalar(
        "select count(*) from etat_registre where cause = 'chargement' and vers like 'flotte_etat:%'",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    assert!(chargees >= 3, "{chargees}");
    // Les bastions sont aussi dans la liste des Chantiers.
    assert!(chantiers
        .as_array()
        .unwrap()
        .iter()
        .any(|c| c["id"].as_str().is_some_and(|i| i.starts_with("bastion:"))));
}

/// D1170 : un colon met au Chantier d'un Superviseur abîmé sa flotte de Réparateurs, arrêtée sur place avec des plaques
/// et du carburant ; la flotte apparaît dans le Chantier, le registre l'inscrit ; rappelée, ce qui reste lui revient.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_colon_met_ses_reparateurs_au_chantier(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_LIBRE};
    use moteur::flottes::{Flotte, Vaisseau};
    let banc = banc(base.clone());
    let cookie = banc
        .joueur_confirme("chantier@exemple.fr", "Chantier", MDP)
        .await;
    let lue = banc
        .appel(Method::GET, "/api/base", None, Some(&cookie))
        .await;
    assert_eq!(lue.statut, StatusCode::OK);
    let d = moteur::donnees::donnees();
    let r = &d.capitale.ateliers_capitale.reparateurs;
    let (id, texte): (uuid::Uuid, String) =
        sqlx::query_as("select id, etat::text from bases limit 1")
            .fetch_one(&base)
            .await
            .unwrap();
    sqlx::query(
        "insert into sabotages (attaquant, flotte, planete, superviseur, arrivee, arrivee_le, degats, resolu) \
         values ($1, 0, 'teide', 0, 0, now() - interval '1 minute', 50, true)",
    )
    .bind(id)
    .execute(&base)
    .await
    .unwrap();
    let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
    etat.tutoriel = TUTO_LIBRE;
    let mut flotte =
        Flotte::vide(moteur::reparateurs_etat::point_cible(d, "superviseur:0").unwrap());
    flotte.vaisseaux.push(Vaisseau::d_usine(d, &r.vaisseau));
    flotte.vaisseaux.push(Vaisseau::d_usine(d, &r.vaisseau));
    flotte.soute.insert("plaque".into(), 20.0);
    flotte.soute.insert("carburant".into(), 400.0);
    etat.flottes.push(flotte);
    let n = etat.flottes.len() - 1;
    sqlx::query("update bases set etat = $2::jsonb where id = $1")
        .bind(id)
        .bind(serde_json::to_string(&etat).unwrap())
        .execute(&base)
        .await
        .unwrap();
    let geste = banc
        .appel(
            Method::POST,
            "/api/base/action",
            Some(json!({ "type": "reparer_structure", "flotte": n, "cible": "superviseur:0" })),
            Some(&cookie),
        )
        .await;
    assert_eq!(geste.statut, StatusCode::OK, "{}", geste.corps);
    assert_eq!(
        geste.corps["etat"]["flottes"][n]["chantier"],
        "superviseur:0"
    );
    let chantiers = banc
        .appel(
            Method::GET,
            "/api/chantiers-etat/teide",
            None,
            Some(&cookie),
        )
        .await
        .corps;
    let sup = chantiers
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == "superviseur:0")
        .unwrap()
        .clone();
    let colons: Vec<&serde_json::Value> = sup["reparateurs"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| f["colon"].is_object())
        .collect();
    assert_eq!(colons.len(), 1, "{sup}");
    assert_eq!(colons[0]["colon"]["nom"], "Avant-poste de Chantier");
    // Son compte ne se montre pas.
    assert_eq!(colons[0]["colon"]["compte"], "");
    let chargees: i64 = sqlx::query_scalar(
        "select count(*) from etat_registre where cause = 'chargement' and vers like 'flotte_colon:%'",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    assert_eq!(chargees, 2);
    // Rappelée : elle peut repartir, ses plaques lui reviennent.
    let rappel = banc
        .appel(
            Method::POST,
            "/api/base/action",
            Some(json!({ "type": "quitter_chantier", "flotte": n })),
            Some(&cookie),
        )
        .await;
    assert_eq!(rappel.statut, StatusCode::OK, "{}", rappel.corps);
    let f = &rappel.corps["etat"]["flottes"][n];
    assert!(f["chantier"].is_null());
    assert!(f["soute"]["plaque"].as_f64().unwrap() > 19.0, "{f}");
    let etat: String =
        sqlx::query_scalar("select etat::text from etat_trains where planete = 'teide'")
            .fetch_one(&base)
            .await
            .unwrap();
    assert!(!etat.contains("\"colon\""), "{etat}");
}

/// D1161 (lot T7) : un besoin du jour de la Capitale se livre comme une commande ; le colon touche la prime du Trésor
/// (débité) ; ce qu'il livre entre dans le stock de la Capitale, inscrit au registre ; il est ensuite remporté.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_besoin_de_la_capitale_se_livre(base: PgPool) {
    vider_les_tresors(&base).await;
    use moteur::etat::{EtatBase, TUTO_LIBRE};
    let banc = banc(base.clone());
    let cookie = banc
        .joueur_confirme("besoin@exemple.fr", "Besoin", MDP)
        .await;
    let lue = banc
        .appel(Method::GET, "/api/base", None, Some(&cookie))
        .await;
    assert_eq!(lue.statut, StatusCode::OK);
    let d = moteur::donnees::donnees();
    let maintenant = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let periode = moteur::commandes_metropoles::semaine(d, maintenant);
    let debut = moteur::commandes_metropoles::debut(d, periode);
    let besoin = moteur::decideur_etat::BesoinCapitale {
        id: format!("besoin-{periode}-teide-plaque"),
        objet: "plaque".into(),
        quantite: 40.0,
        prix_tx: 6.0,
        prime_tx: 2.5,
        debut,
        fin: debut + d.metropole.commandes.periode_s,
    };
    // Le décideur l'a publié (on le pose à sa place dans le réseau de l'État).
    sqlx::query(
        "update etat_trains set etat = jsonb_set(etat, '{besoins}', $1::jsonb) where planete = 'teide'",
    )
    .bind(serde_json::to_string(&vec![besoin.clone()]).unwrap())
    .execute(&base)
    .await
    .unwrap();
    sqlx::query("insert into tresor (planete, tx) values ('teide', 1000)")
        .execute(&base)
        .await
        .unwrap();
    let (id, texte): (uuid::Uuid, String) =
        sqlx::query_as("select id, etat::text from bases limit 1")
            .fetch_one(&base)
            .await
            .unwrap();
    let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
    etat.tutoriel = TUTO_LIBRE;
    etat.ajouter("plaque", 40.0);
    let tx = etat.tx;
    sqlx::query("update bases set etat = $2::jsonb where id = $1")
        .bind(id)
        .bind(serde_json::to_string(&etat).unwrap())
        .execute(&base)
        .await
        .unwrap();
    let vue = banc
        .appel(Method::GET, "/api/base", None, Some(&cookie))
        .await;
    assert_eq!(vue.corps["etat"]["besoins_capitale"][0]["objet"], "plaque");
    let avant: f64 = sqlx::query_scalar(
        "select coalesce((select quantite from etat_stocks where planete = 'teide' and lieu = 'capitale' \
         and objet = 'plaque'), 0)",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    let livrer = json!({ "type": "livrer_besoin", "objet": "plaque" });
    let r = banc
        .appel(
            Method::POST,
            "/api/base/action",
            Some(livrer.clone()),
            Some(&cookie),
        )
        .await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    // La prime (100 TX) tout de suite ; le Trésor en est débité.
    assert_eq!(r.corps["etat"]["tx"].as_i64().unwrap() - tx, 100);
    let tresor: i64 = sqlx::query_scalar("select tx from tresor where planete = 'teide'")
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!(tresor, 900);
    let apres: f64 = sqlx::query_scalar(
        "select quantite from etat_stocks where planete = 'teide' and lieu = 'capitale' and objet = 'plaque'",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    // La Capitale consomme ses plaques en continu entre les deux lectures : une fraction de plaque près.
    assert!((apres - avant - 40.0).abs() < 0.5, "{avant} → {apres}");
    let inscrit: f64 = sqlx::query_scalar(
        "select coalesce(sum(quantite), 0) from etat_registre where cause = 'commande_jour' and objet = 'plaque'",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    assert!((inscrit - 40.0).abs() < 1e-6);
    // Remporté : plus personne ne le livre.
    let encore = banc
        .appel(
            Method::POST,
            "/api/base/action",
            Some(livrer),
            Some(&cookie),
        )
        .await;
    assert_ne!(encore.statut, StatusCode::OK);
}

/// D1166 (D1164) : une infrastructure abîmée (ici par une horde de l'Essaim, gardée une fois pour toutes) ; un colon lui
/// donne des plaques de son Entrepôt : il ne pose que ce qui lui manque, c'est inscrit au registre de l'État.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_colon_repare_une_infrastructure(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_LIBRE};
    let banc = banc(base.clone());
    let cookie = banc.joueur_confirme("don@exemple.fr", "Don", MDP).await;
    let lue = banc
        .appel(Method::GET, "/api/base", None, Some(&cookie))
        .await;
    assert_eq!(lue.statut, StatusCode::OK);
    let d = moteur::donnees::donnees();
    let r = &d.capitale.ateliers_capitale.reparation;
    let infra = moteur::infrastructures::attaquables(d)
        .next()
        .unwrap()
        .id
        .clone();
    let maintenant = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    // Une horde arrivée sur elle : un vrai combat, noté une seule fois.
    sqlx::query(
        "insert into hordes (planete, ruche, cible, aerienne, unites, chemin, depart, arrivee) \
         values ('teide', 0, $1, false, '[[\"gru\", 600]]'::jsonb, '[]'::jsonb, $2, $3)",
    )
    .bind(moteur::infrastructures::cible(&infra))
    .bind(maintenant - 120)
    .bind(maintenant - 60)
    .execute(&base)
    .await
    .unwrap();
    let lire = || async {
        let fiches = banc
            .appel(
                Method::GET,
                "/api/infrastructures/teide",
                None,
                Some(&cookie),
            )
            .await;
        assert_eq!(fiches.statut, StatusCode::OK, "{:?}", fiches.corps);
        fiches
            .corps
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["id"] == infra.as_str())
            .unwrap()["etat_pct"]
            .as_f64()
            .unwrap()
    };
    let abimee = lire().await;
    assert!(abimee < 99.0, "{abimee}");
    assert!((lire().await - abimee).abs() < 0.1);
    let notees: i64 = sqlx::query_scalar(
        "select count(*) from coups_infrastructures where origine like 'horde:%'",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    assert_eq!(notees, 1);

    // Le colon donne plus qu'il ne faut : il ne pose que ce qui manque.
    let (id, texte): (uuid::Uuid, String) =
        sqlx::query_as("select id, etat::text from bases limit 1")
            .fetch_one(&base)
            .await
            .unwrap();
    let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
    etat.tutoriel = TUTO_LIBRE;
    etat.ajouter("plaque", 1_000.0 - etat.stock("plaque"));
    sqlx::query("update bases set etat = $2::jsonb where id = $1")
        .bind(id)
        .bind(serde_json::to_string(&etat).unwrap())
        .execute(&base)
        .await
        .unwrap();
    let don = json!({ "type": "donner_plaques_infra", "infra": infra, "plaques": 1000.0 });
    let fait = banc
        .appel(
            Method::POST,
            "/api/base/action",
            Some(don.clone()),
            Some(&cookie),
        )
        .await;
    assert_eq!(fait.statut, StatusCode::OK, "{:?}", fait.corps);
    let posees = 1_000.0
        - fait.corps["etat"]["entrepot"]["plaque"]
            .as_f64()
            .unwrap_or(0.0);
    assert!(
        (posees - (100.0 - abimee) * r.plaques_par_pct).abs() < 0.5,
        "{posees}"
    );
    assert!(lire().await > 99.9);
    // D1427 : ses plaques lui valent du civisme, comme au front.
    let civisme = banc
        .appel(Method::GET, "/api/chantiers", None, Some(&cookie))
        .await;
    assert_eq!(
        civisme.corps["civisme"].as_i64().unwrap(),
        (posees * 0.48).round() as i64
    );
    // Un projet de région financé passe par ses travaux ; son niveau compte à leur fin.
    let d = moteur::donnees::donnees();
    let mut riche = etat.clone();
    let cle = moteur::regions::cle("radar", &moteur::regions::regions(d)[0]);
    let besoin = d
        .chantiers
        .chantiers
        .iter()
        .find(|c| c.id == "radar")
        .unwrap()
        .niveaux[0]
        .clone();
    riche.tx = besoin.tx;
    riche.entrepot.insert("fil".into(), besoin.quantite);
    sqlx::query("update bases set etat = $2::jsonb where id = $1")
        .bind(id)
        .bind(serde_json::to_string(&riche).unwrap())
        .execute(&base)
        .await
        .unwrap();
    let projet = json!({ "type": "contribuer_chantier", "chantier": cle, "tx": besoin.tx, "quantite": besoin.quantite });
    let finance = banc
        .appel(
            Method::POST,
            "/api/base/action",
            Some(projet),
            Some(&cookie),
        )
        .await;
    assert_eq!(finance.statut, StatusCode::OK, "{:?}", finance.corps);
    for (niveau, en_travaux) in [(0, true), (1, false)] {
        let vus = banc
            .appel(Method::GET, "/api/chantiers", None, Some(&cookie))
            .await;
        let vu = vus.corps["chantiers"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == cle.as_str())
            .unwrap()
            .clone();
        assert_eq!(vu["niveau"], niveau, "{vu}");
        assert_eq!(vu["travaux_reste_s"].is_number(), en_travaux, "{vu}");
        sqlx::query("update chantiers set travaux_fin = 1 where id = $1")
            .bind(&cle)
            .execute(&base)
            .await
            .unwrap();
    }
    let inscrit: f64 = sqlx::query_scalar(
        "select coalesce(sum(quantite), 0) from etat_registre where cause = 'reparation' and de like 'colon:%'",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    assert!((inscrit - posees).abs() < 1e-6, "{inscrit}");
    // Réparée : un nouveau don est refusé.
    let encore = banc
        .appel(Method::POST, "/api/base/action", Some(don), Some(&cookie))
        .await;
    assert_ne!(encore.statut, StatusCode::OK);
}

/// D1177 : les rapports de chaque camp ne s'ouvrent qu'avec la clé des rapports ; le Gouvernement voit le chiffre de
/// ses bastions, l'Esprit seulement leur tranche ; aucun nom de joueur.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn les_rapports_des_camps_sont_reserves(base: PgPool) {
    let mut config = Config::pour_tests();
    config.rapports_cle = Some("une-cle-de-rapports-assez-longue".into());
    let banc = banc_avec(base.clone(), config);
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let lue = banc
        .appel(Method::GET, "/api/base", None, Some(&helia))
        .await;
    assert_eq!(lue.statut, StatusCode::OK);
    let lire = |chemin: &str, cle: Option<&str>| {
        let mut requete = Request::builder().method(Method::GET).uri(chemin);
        if let Some(cle) = cle {
            requete = requete.header("x-cle-rapports", cle);
        }
        let app = banc.app.clone();
        let requete = requete.body(Body::empty()).unwrap();
        async move {
            let reponse = app.oneshot(requete).await.unwrap();
            let statut = reponse.status();
            let octets = reponse.into_body().collect().await.unwrap().to_bytes();
            (statut, String::from_utf8_lossy(&octets).to_string())
        }
    };
    // Sans clé, ni avec une mauvaise, ni avec un simple compte de joueur : l'adresse n'existe pas.
    assert_eq!(
        lire("/api/rapports/teide", None).await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        lire("/api/rapports/teide", Some("mauvaise")).await.0,
        StatusCode::NOT_FOUND
    );
    let refus = banc
        .appel(Method::GET, "/api/rapports/teide", None, Some(&helia))
        .await;
    assert_eq!(refus.statut, StatusCode::NOT_FOUND);
    let cle = Some("une-cle-de-rapports-assez-longue");
    assert_eq!(
        lire("/api/rapports/inconnue", cle).await.0,
        StatusCode::NOT_FOUND
    );

    let (statut, gouv) = lire("/api/rapports/teide", cle).await;
    assert_eq!(statut, StatusCode::OK, "{gouv}");
    let gouv: Value = serde_json::from_str(&gouv).unwrap();
    assert_eq!(gouv["contexte"]["planete"], "teide");
    assert!(gouv["bastions"].as_array().is_some_and(|b| !b.is_empty()));
    assert!(gouv["bastions"][0]["etat_pct"].is_number());

    let (statut, esprit) = lire("/api/rapports/teide?camp=esprit", cle).await;
    assert_eq!(statut, StatusCode::OK, "{esprit}");
    let esprit: Value = serde_json::from_str(&esprit).unwrap();
    assert!(esprit["bastions"][0]["tranche"].is_string());
    assert!(esprit["bastions"][0].get("etat_pct").is_none());

    let (statut, texte) = lire("/api/rapports/teide?camp=esprit&format=texte", cle).await;
    assert_eq!(statut, StatusCode::OK);
    assert!(
        texte.starts_with("RAPPORT DE L'ESPRIT DE L'ESSAIM"),
        "{texte}"
    );
    let (_, texte) = lire("/api/rapports/teide?format=texte", cle).await;
    assert!(texte.starts_with("RAPPORT DU GOUVERNEMENT"), "{texte}");
    assert!(!texte.contains("Helia"));
    // D1184 : les lois du Parlement, que le Gouvernement applique.
    assert!(texte.contains("Lois du Parlement : "), "{texte}");
    assert_eq!(gouv["lois"]["budget_front_pct"], 50);

    // D1184 : la vue d'ensemble des planètes ouvertes, une ligne chacune, réservée comme les rapports.
    assert_eq!(lire("/api/rapports", None).await.0, StatusCode::NOT_FOUND);
    let (statut, ensemble) = lire("/api/rapports?format=texte", cle).await;
    assert_eq!(statut, StatusCode::OK, "{ensemble}");
    assert!(
        ensemble.starts_with("LES GOUVERNEMENTS : LES PLANÈTES"),
        "{ensemble}"
    );
    for p in moteur::donnees::PLANETES_OUVERTES {
        assert!(
            ensemble.contains(&format!("- {p} : bastions ")),
            "{ensemble}"
        );
    }
    let (_, lignes) = lire("/api/rapports?camp=esprit", cle).await;
    let lignes: Vec<String> = serde_json::from_str(&lignes).unwrap();
    assert_eq!(lignes.len(), moteur::donnees::PLANETES_OUVERTES.len());
    assert!(lignes[0].contains(" couvées (niveau "), "{lignes:?}");
    assert!(!lignes[0].contains("Trésor"));
}

/// D1179 : un stratège pose les ordres d'un camp avec la clé des rapports ; ils sont bornés, relus, et le bulletin du
/// Gouvernement paraît au Canal Radio, un par heure au plus.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn les_ordres_des_camps_sont_bornes_et_relus(base: PgPool) {
    let mut config = Config::pour_tests();
    config.rapports_cle = Some("une-cle-de-rapports-assez-longue".into());
    let banc = banc_avec(base.clone(), config);
    let cle = "une-cle-de-rapports-assez-longue";
    let envoyer = |methode: Method, chemin: &str, corps: Option<Value>, cle: Option<&str>| {
        let mut requete = Request::builder().method(methode).uri(chemin);
        if let Some(cle) = cle {
            requete = requete.header("x-cle-rapports", cle);
        }
        let requete = match corps {
            Some(v) => requete
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(v.to_string())),
            None => requete.body(Body::empty()),
        }
        .unwrap();
        let app = banc.app.clone();
        async move {
            let reponse = app.oneshot(requete).await.unwrap();
            let statut = reponse.status();
            let octets = reponse.into_body().collect().await.unwrap().to_bytes();
            (statut, String::from_utf8_lossy(&octets).to_string())
        }
    };
    let gouv = json!({
        "camp": "gouvernement",
        "ordres": { "priorites": [9999, 3, 3], "bulletin": "Tenez le nord : primes doublées sur Brisant.", "motif": "essai" }
    });
    // Sans clé : l'adresse n'existe pas.
    let (statut, _) = envoyer(Method::POST, "/api/ordres/teide", Some(gouv.clone()), None).await;
    assert_eq!(statut, StatusCode::NOT_FOUND);
    let (statut, corps) = envoyer(
        Method::POST,
        "/api/ordres/teide",
        Some(gouv.clone()),
        Some(cle),
    )
    .await;
    assert_eq!(statut, StatusCode::OK, "{corps}");
    let pose: Value = serde_json::from_str(&corps).unwrap();
    assert_eq!(pose["ordres"]["priorites"], json!([3]));
    assert_eq!(pose["corrections"].as_array().map(Vec::len), Some(2));
    assert_eq!(pose["bulletin_publie"], true);
    let bulletins: i64 = sqlx::query_scalar(
        "select count(*) from nouvelles where planete = 'teide' and genre = 'bulletin'",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    assert_eq!(bulletins, 1);
    // Un second bulletin dans l'heure ne paraît pas.
    let (_, corps) = envoyer(Method::POST, "/api/ordres/teide", Some(gouv), Some(cle)).await;
    let pose: Value = serde_json::from_str(&corps).unwrap();
    assert_eq!(pose["bulletin_publie"], false);

    let esprit = json!({ "camp": "esprit", "ordres": { "front_principal": 3, "superviseurs": 5.0, "aerien": 0.5 } });
    let (statut, corps) = envoyer(Method::POST, "/api/ordres/teide", Some(esprit), Some(cle)).await;
    assert_eq!(statut, StatusCode::OK, "{corps}");
    let pose: Value = serde_json::from_str(&corps).unwrap();
    assert_eq!(pose["ordres"]["superviseurs"], 2.0);
    let (statut, corps) = envoyer(Method::GET, "/api/ordres/teide", None, Some(cle)).await;
    assert_eq!(statut, StatusCode::OK);
    let lus: Value = serde_json::from_str(&corps).unwrap();
    assert_eq!(lus["esprit"]["ordres"]["front_principal"], 3);
    assert_eq!(lus["gouvernement"]["ordres"]["priorites"], json!([3]));
    let (_, texte) = envoyer(
        Method::GET,
        "/api/rapports/teide?camp=esprit&format=texte",
        None,
        Some(cle),
    )
    .await;
    assert!(
        texte.contains("Tes ordres en vigueur : front principal bastion 3"),
        "{texte}"
    );
}

/// D1180 (Q-K274) : une colonie dont le colon n'a rien fait depuis 7 jours est abandonnée : la carte la signale, un colon
/// de sa planète l'attaque avec une flotte armée arrêtée dessus ; à 0 %, elle est détruite et quitte la planète ; son
/// colon, de retour, la retrouve réinstallée sur un emplacement libre.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn une_colonie_abandonnee_s_attaque_et_se_reinstalle(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_LIBRE};
    use moteur::flottes::{Flotte, Vaisseau};

    let banc = banc(base.clone());
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let varek = banc.joueur_confirme("varek@exemple.fr", "Varek", MDP).await;
    for cookie in [&helia, &varek] {
        let lue = banc
            .appel(Method::GET, "/api/base", None, Some(cookie))
            .await;
        assert_eq!(lue.statut, StatusCode::OK);
    }
    // Les deux sur Teide.
    sqlx::query("update bases set planete = 'teide'")
        .execute(&base)
        .await
        .unwrap();
    let d = moteur::donnees::donnees_de("teide");
    let maintenant = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let lire = |nom: &'static str| {
        let base = base.clone();
        async move {
            let (id, texte): (uuid::Uuid, String) =
                sqlx::query_as("select id, etat::text from bases where nom = $1")
                    .bind(nom)
                    .fetch_one(&base)
                    .await
                    .unwrap();
            (id, serde_json::from_str::<EtatBase>(&texte).unwrap())
        }
    };
    let ecrire = |id: uuid::Uuid, etat: EtatBase| {
        let base = base.clone();
        async move {
            sqlx::query("update bases set etat = $2::jsonb where id = $1")
                .bind(id)
                .bind(serde_json::to_string(&etat).unwrap())
                .execute(&base)
                .await
                .unwrap();
        }
    };
    let (id_helia, mut etat_helia) = lire("Avant-poste de Helia").await;
    let (id_varek, mut etat_varek) = lire("Avant-poste de Varek").await;
    let e_helia = d.premier_emplacement_libre(&[]).unwrap();
    let e_varek = d.premier_emplacement_libre(&[e_helia]).unwrap();
    etat_helia.emplacement = e_helia;
    etat_varek.emplacement = e_varek;
    // Varek vient de jouer : pas abandonné.
    etat_varek.tutoriel = TUTO_LIBRE;
    etat_varek.vu_le = maintenant;
    etat_varek.degats_pct = 99.99;
    let ici = etat_varek.position(d);
    ecrire(id_varek, etat_varek.clone()).await;
    // Helia a une flotte armée arrêtée sur la colonie de Varek.
    etat_helia.tutoriel = TUTO_LIBRE;
    let mut flotte = Flotte::vide(ici);
    flotte.soute.insert("carburant".into(), 200.0);
    // D1792 : sans munitions, une tourelle n'attaque pas.
    flotte.soute.insert("munitions_magique".into(), 100.0);
    let mut buggy = Vaisseau::d_usine(d, "buggy");
    buggy.equipements.push("veh_combat".into());
    buggy.contenus.insert(
        "veh_combat".into(),
        [(moteur::armes::VIEUX_STOCK.to_string(), 2.0)].into(),
    );
    flotte.vaisseaux.push(buggy);
    etat_helia.flottes = vec![flotte];
    ecrire(id_helia, etat_helia).await;
    let attaque = json!({ "base": "Avant-poste de Varek", "flotte": 0 });
    let refus = banc
        .appel(
            Method::POST,
            "/api/abandonnee/attaquer",
            Some(attaque.clone()),
            Some(&helia),
        )
        .await;
    assert_eq!(refus.statut, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(refus.corps["erreur"], "pas_abandonnee");

    // Huit jours sans rien faire : abandonnée, et la carte de Helia le dit.
    etat_varek.vu_le = maintenant - 8 * 86_400;
    ecrire(id_varek, etat_varek).await;
    let voisins = banc
        .appel(Method::GET, "/api/voisins", None, Some(&helia))
        .await;
    assert_eq!(
        voisins.corps["voisins"][0]["abandonnee"], true,
        "{:?}",
        voisins.corps
    );
    let menee = banc
        .appel(
            Method::POST,
            "/api/abandonnee/attaquer",
            Some(attaque),
            Some(&helia),
        )
        .await;
    assert_eq!(menee.statut, StatusCode::OK, "{:?}", menee.corps);
    let (_, detruite) = lire("Avant-poste de Varek").await;
    assert!(detruite.detruite_le.is_some(), "elle tombe à 0 %");
    assert_eq!(detruite.emplacement, 0, "son emplacement est libéré");
    // Une colonie détruite n'est plus sur la carte.
    let voisins = banc
        .appel(Method::GET, "/api/voisins", None, Some(&helia))
        .await;
    assert_eq!(voisins.corps["voisins"].as_array().map(Vec::len), Some(0));

    // D1188 (Q-K280) : Helia a pillé en plus les débris de la colonie.
    let (_, pilleuse) = lire("Avant-poste de Helia").await;
    let soute = &pilleuse.flottes[0].soute;
    assert!(
        soute.get("debris_fer").copied().unwrap_or(0.0) > 0.0
            && soute.get("debris_cuivre").copied().unwrap_or(0.0) > 0.0,
        "{soute:?}"
    );

    // D1188 : Varek revient ; sa base détruite attend qu'il choisisse un emplacement, et ne fait rien d'ici là.
    let retour = banc
        .appel(Method::GET, "/api/base", None, Some(&varek))
        .await;
    assert_eq!(retour.statut, StatusCode::OK);
    assert!(retour.corps["etat"].get("detruite_le").is_some());
    let action = banc
        .appel(
            Method::POST,
            "/api/base/action",
            Some(json!({ "type": "transferer_ia" })),
            Some(&varek),
        )
        .await;
    assert_eq!(
        action.statut,
        StatusCode::UNPROCESSABLE_ENTITY,
        "{:?}",
        action.corps
    );
    let libres = banc
        .appel(
            Method::GET,
            "/api/abandonnee/emplacements",
            None,
            Some(&varek),
        )
        .await;
    assert_eq!(libres.statut, StatusCode::OK);
    let lieux: Vec<u64> = libres
        .corps
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["lieu"].as_u64().unwrap())
        .collect();
    assert!(!lieux.contains(&u64::from(e_helia)), "{lieux:?}");
    // Il choisit le dernier, pas le premier.
    let choisi = *lieux.last().unwrap();
    let pris = banc
        .appel(
            Method::POST,
            "/api/abandonnee/reinstaller",
            Some(json!({ "emplacement": e_helia })),
            Some(&varek),
        )
        .await;
    assert_eq!(pris.corps["erreur"], "emplacement_pris");
    let reinstallee = banc
        .appel(
            Method::POST,
            "/api/abandonnee/reinstaller",
            Some(json!({ "emplacement": choisi })),
            Some(&varek),
        )
        .await;
    assert_eq!(
        reinstallee.statut,
        StatusCode::OK,
        "{:?}",
        reinstallee.corps
    );
    assert!(reinstallee.corps["etat"].get("detruite_le").is_none());
    assert_eq!(reinstallee.corps["etat"]["degats_pct"], 0.0);
    assert_eq!(
        reinstallee.corps["etat"]["emplacement"].as_u64(),
        Some(choisi)
    );
}

/// D1181 (Q-K275) : l'infection d'un Superviseur infesté se réduit par morceaux, flotte après flotte ; désinfecté, le
/// Trésor paie sa prime, partagée selon l'infection que chaque colon a enlevée.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn la_prime_de_desinfection_se_partage(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_LIBRE};
    use moteur::flottes::{Flotte, Vaisseau};

    let banc = banc(base.clone());
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let varek = banc.joueur_confirme("varek@exemple.fr", "Varek", MDP).await;
    for cookie in [&helia, &varek] {
        let lue = banc
            .appel(Method::GET, "/api/base", None, Some(cookie))
            .await;
        assert_eq!(lue.statut, StatusCode::OK);
    }
    sqlx::query("update bases set planete = 'teide'")
        .execute(&base)
        .await
        .unwrap();
    sqlx::query("insert into tresor (planete, tx) values ('teide', 50000) on conflict (planete) do update set tx = 50000")
        .execute(&base)
        .await
        .unwrap();
    let d = moteur::donnees::donnees_de("teide");
    let lieu = d.carte.superviseurs[0];
    // Le Superviseur 0 tombé à 0 % : infesté.
    let (id_helia,): (uuid::Uuid,) =
        sqlx::query_as("select id from bases where nom = 'Avant-poste de Helia'")
            .fetch_one(&base)
            .await
            .unwrap();
    sqlx::query(
        "insert into sabotages (attaquant, flotte, planete, superviseur, arrivee, arrivee_le, degats, resolu) \
         values ($1, 0, 'teide', 0, 0, now() - interval '1 hour', 150, true)",
    )
    .bind(id_helia)
    .execute(&base)
    .await
    .unwrap();
    let armer = |n: usize, generation: u8| {
        let mut flotte = Flotte::vide(lieu);
        flotte.soute.insert("carburant".into(), 200.0);
        for _ in 0..n {
            let mut v = Vaisseau::d_usine(d, "buggy");
            v.contenus
                .get_mut("veh_poste")
                .unwrap()
                .insert("androide_1".into(), 1.0);
            v.contenus
                .get_mut("veh_generateur")
                .unwrap()
                .insert("cellule_energie".into(), 3.0);
            v.equipements.push("veh_combat".into());
            v.contenus.insert(
                "veh_combat".into(),
                [(moteur::armes::objet("percante", generation), 2.0)].into(),
            );
            flotte.vaisseaux.push(v);
        }
        // D1792 : de quoi tirer.
        flotte.soute.insert("munitions_percante".into(), 500.0);
        flotte
    };
    let poser = |nom: &'static str, flotte: Flotte| {
        let base = base.clone();
        async move {
            let texte: String = sqlx::query_scalar("select etat::text from bases where nom = $1")
                .bind(nom)
                .fetch_one(&base)
                .await
                .unwrap();
            let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
            etat.tutoriel = TUTO_LIBRE;
            etat.flottes = vec![flotte];
            sqlx::query("update bases set etat = $2::jsonb where nom = $1")
                .bind(nom)
                .bind(serde_json::to_string(&etat).unwrap())
                .execute(&base)
                .await
                .unwrap();
        }
    };
    let demande = json!({ "structure": "superviseur:0", "flotte": 0 });
    // Varek, avec un seul Buggy, entame l'infection.
    poser("Avant-poste de Varek", armer(1, 1)).await;
    let essai = banc
        .appel(
            Method::POST,
            "/api/desinfecter",
            Some(demande.clone()),
            Some(&varek),
        )
        .await;
    assert_eq!(essai.statut, StatusCode::OK, "{:?}", essai.corps);
    let reste: f64 = sqlx::query_scalar(
        "select reste_pct from infections_structures where planete = 'teide' and structure = 'superviseur:0'",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    assert!(reste < 100.0, "{reste}");
    // Helia insiste, flotte réparée à chaque fois, jusqu'à la désinfection.
    let mut fini = false;
    for _ in 0..15 {
        poser("Avant-poste de Helia", armer(6, 2)).await;
        let r = banc
            .appel(
                Method::POST,
                "/api/desinfecter",
                Some(demande.clone()),
                Some(&helia),
            )
            .await;
        if r.statut != StatusCode::OK {
            assert_eq!(r.corps["erreur"], "structure_saine", "{:?}", r.corps);
            fini = true;
            break;
        }
        let paye = r.corps["etat"]["journal"]
            .as_array()
            .unwrap()
            .iter()
            .any(|m| m["quoi"]["type"] == "prime_desinfection");
        if paye {
            fini = true;
            break;
        }
    }
    assert!(fini, "la structure finit désinfectée");
    // Deux parts réglées, la somme dans la prime ; celle de Varek l'attend.
    let parts: Vec<(String, f64, i64)> = sqlx::query_as(
        "select c.pseudo, p.part_pct, p.prime_tx from desinfection_parts p join comptes c on c.id = p.compte_id \
         where p.a_payer or p.prime_tx > 0 order by c.pseudo",
    )
    .fetch_all(&base)
    .await
    .unwrap();
    assert_eq!(parts.len(), 2, "{parts:?}");
    let prime = moteur::donnees::donnees()
        .capitale
        .desinfection
        .superviseur_tx;
    let total: i64 = parts.iter().map(|p| p.2).sum();
    assert!(total <= prime && total > prime - 3, "{parts:?}");
    assert!((parts.iter().map(|p| p.1).sum::<f64>() - 100.0).abs() < 1e-6);
    let tresor: i64 = sqlx::query_scalar("select tx from tresor where planete = 'teide'")
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!(tresor, 50_000 - total);
}

/// D1194 (Q-K293) : l'horloge des planètes fait avancer le front d'une planète habitée sans qu'aucun colon se connecte ;
/// la base du colon n'y change pas, et une planète vide reste intacte.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn l_horloge_fait_avancer_les_planetes_sans_colon(base: PgPool) {
    let banc = banc(base.clone());
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let lue = banc
        .appel(Method::GET, "/api/base", None, Some(&helia))
        .await;
    assert_eq!(lue.statut, StatusCode::OK);
    // Une heure sans personne : ses bastions et ses couvées en sont restés là.
    sqlx::query("update bastions set maj_le = maj_le - 3600 where planete = 'teide'")
        .execute(&base)
        .await
        .unwrap();
    let avant: String = sqlx::query_scalar("select b.etat::text from bases b join comptes c on c.id = b.compte_id where c.pseudo = 'Helia'")
        .fetch_one(&base)
        .await
        .unwrap();
    let faites = serveur::bases::avancer_planetes(&base).await.unwrap();
    assert_eq!(faites, vec!["teide"]);
    let maintenant = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let plus_ancien: i64 =
        sqlx::query_scalar("select min(maj_le) from bastions where planete = 'teide'")
            .fetch_one(&base)
            .await
            .unwrap();
    assert!(
        plus_ancien >= maintenant - 60,
        "{plus_ancien} / {maintenant}"
    );
    // D1320 : les couvées de la planète ont leur stock (leur dotation, puis ce qu'elles produisent).
    let sorties: i64 = sqlx::query_scalar(
        "select count(*) from couvees where planete = 'teide' and stock is not null",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    assert!(sorties > 0);
    let apres: String = sqlx::query_scalar("select b.etat::text from bases b join comptes c on c.id = b.compte_id where c.pseudo = 'Helia'")
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!(avant, apres);
    // Aliare n'a aucun colon : rien n'y naît.
    let ailleurs: i64 =
        sqlx::query_scalar("select count(*) from bastions where planete <> 'teide'")
            .fetch_one(&base)
            .await
            .unwrap();
    assert_eq!(ailleurs, 0);
}

/// D1302 : un compte admin retient une couvée et lui choisit une cible (la base la montre) ; une cible inconnue est
/// refusée, un autre colon ne le peut pas ; l'Esprit, par ses ordres (E4), la rend à l'automatique, et un geste sur une
/// couvée inconnue devient une correction.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_compte_admin_gere_une_couvee_et_l_esprit_aussi(base: PgPool) {
    let mut config = Config::pour_tests();
    config.comptes_admin = vec!["helia@exemple.fr".into()];
    config.rapports_cle = Some("une-cle-de-rapports-assez-longue".into());
    let banc = banc_avec(base.clone(), config);
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let varek = banc.joueur_confirme("varek@exemple.fr", "Varek", MDP).await;
    for cookie in [&helia, &varek] {
        let lue = banc
            .appel(Method::GET, "/api/base", None, Some(cookie))
            .await;
        assert_eq!(lue.statut, StatusCode::OK);
    }
    let ruche: i32 = sqlx::query_scalar(
        "select ruche from couvees where planete = 'teide' and detruite_le is null order by ruche limit 1",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    let chemin = format!("/api/etat/couvees/{ruche}");
    let interdit = banc
        .appel(
            Method::POST,
            &chemin,
            Some(json!({ "geste": "retenir" })),
            Some(&varek),
        )
        .await;
    assert_eq!(interdit.statut, StatusCode::NOT_FOUND);
    let retenue = banc
        .appel(
            Method::POST,
            &chemin,
            Some(json!({ "geste": "retenir" })),
            Some(&helia),
        )
        .await;
    assert_eq!(retenue.statut, StatusCode::OK, "{:?}", retenue.corps);
    assert_eq!(retenue.corps["retenue"], json!(true));
    assert_eq!(retenue.corps["gerant"], json!("Helia"));
    let mauvaise = banc
        .appel(
            Method::POST,
            &chemin,
            Some(json!({ "geste": "viser", "cible": "bastion:99999" })),
            Some(&helia),
        )
        .await;
    assert_eq!(mauvaise.statut, StatusCode::UNPROCESSABLE_ENTITY);
    let visee = banc
        .appel(
            Method::POST,
            &chemin,
            Some(json!({ "geste": "viser", "cible": "superviseur:0" })),
            Some(&helia),
        )
        .await;
    assert_eq!(visee.statut, StatusCode::OK, "{:?}", visee.corps);
    let lue = banc
        .appel(Method::GET, "/api/base", None, Some(&helia))
        .await;
    let gestion = &lue.corps["etat"]["couvees"][ruche.to_string()]["gestion"];
    assert_eq!(gestion["cible"], json!("superviseur:0"), "{gestion:?}");
    assert_eq!(gestion["retenue"], json!(true));

    // E4 : l'Esprit la rend à l'automatique ; la couvée 999999 n'existe pas.
    let esprit = json!({ "camp": "esprit", "ordres": { "couvees": [
        { "couvee": ruche, "geste": { "geste": "rendre_automatique" } },
        { "couvee": 999_999, "geste": { "geste": "retenir" } }
    ] } });
    let requete = Request::builder()
        .method(Method::POST)
        .uri("/api/ordres/teide")
        .header("x-cle-rapports", "une-cle-de-rapports-assez-longue")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(esprit.to_string()))
        .unwrap();
    let reponse = banc.app.clone().oneshot(requete).await.unwrap();
    assert_eq!(reponse.status(), StatusCode::OK);
    let octets = reponse.into_body().collect().await.unwrap().to_bytes();
    let pose: Value = serde_json::from_slice(&octets).unwrap();
    let corrections = pose["corrections"].to_string();
    assert!(corrections.contains("couvée 999999"), "{corrections}");
    let reste: String = sqlx::query_scalar(
        "select gestion::text from couvees where planete = 'teide' and ruche = $1",
    )
    .bind(ruche)
    .fetch_one(&base)
    .await
    .unwrap();
    assert_eq!(reste, "{}");
}

/// D1301 : un compte admin range au Dépôt un robot du Chantier d'un Superviseur, la page des Chantiers le montre, et
/// rendu à l'automatique, le robot revient au Chantier ; un autre colon ne le peut pas.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_compte_admin_gere_un_superviseur(base: PgPool) {
    let mut config = Config::pour_tests();
    config.comptes_admin = vec!["helia@exemple.fr".into()];
    let banc = banc_avec(base.clone(), config);
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let varek = banc.joueur_confirme("varek@exemple.fr", "Varek", MDP).await;
    for cookie in [&helia, &varek] {
        let lue = banc
            .appel(Method::GET, "/api/base", None, Some(cookie))
            .await;
        assert_eq!(lue.statut, StatusCode::OK);
    }
    let geste = |cookie: String, corps: Value| {
        let banc = &banc;
        async move {
            banc.appel(
                Method::POST,
                "/api/etat/structures/superviseur:0",
                Some(corps),
                Some(&cookie),
            )
            .await
        }
    };
    let interdit = geste(
        varek.clone(),
        json!({ "geste": "retirer_robots", "nombre": 1 }),
    )
    .await;
    assert_eq!(interdit.statut, StatusCode::NOT_FOUND);
    let chantiers = banc
        .appel(Method::GET, "/api/chantiers-etat/teide", None, Some(&helia))
        .await;
    let robots = |corps: &Value| {
        corps
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == json!("superviseur:0"))
            .cloned()
            .unwrap()
    };
    let avant = robots(&chantiers.corps)["robots"].as_u64().unwrap();
    let retire = geste(
        helia.clone(),
        json!({ "geste": "retirer_robots", "nombre": 1 }),
    )
    .await;
    assert_eq!(retire.statut, StatusCode::OK, "{:?}", retire.corps);
    assert_eq!(retire.corps["gestion"]["reserve_robots"], json!(1));
    assert_eq!(retire.corps["gestion"]["gerant"], json!("Helia"));
    assert_eq!(retire.corps["robots"].as_u64(), Some(avant - 1));
    let trop = geste(
        helia.clone(),
        json!({ "geste": "affecter_robots", "nombre": 5 }),
    )
    .await;
    assert_eq!(trop.statut, StatusCode::UNPROCESSABLE_ENTITY);
    let inconnue = banc
        .appel(
            Method::POST,
            "/api/etat/structures/superviseur:9999",
            Some(json!({ "geste": "prendre_en_charge" })),
            Some(&helia),
        )
        .await;
    assert_eq!(inconnue.statut, StatusCode::NOT_FOUND);
    // La page des Chantiers montre son Dépôt et son gérant.
    let lue = banc
        .appel(Method::GET, "/api/chantiers-etat/teide", None, Some(&varek))
        .await;
    let s = robots(&lue.corps);
    assert_eq!(s["robots"].as_u64(), Some(avant - 1));
    assert_eq!(s["gestion"]["reserve_robots"], json!(1));
    assert_eq!(s["gestion"]["gerant"], json!("Helia"));
    let rendu = geste(helia.clone(), json!({ "geste": "rendre_automatique" })).await;
    assert_eq!(rendu.statut, StatusCode::OK, "{:?}", rendu.corps);
    assert_eq!(rendu.corps["robots"].as_u64(), Some(avant));
    assert_eq!(rendu.corps["gestion"]["reserve_robots"], json!(0));
    // D1303 : la Capitale range des tourelles de son Enceinte ; un Superviseur n'a pas d'Enceinte à gérer.
    let ville = |corps: Value| {
        let banc = &banc;
        let helia = helia.clone();
        async move {
            banc.appel(
                Method::POST,
                "/api/etat/structures/capitale",
                Some(corps),
                Some(&helia),
            )
            .await
        }
    };
    let rangees = ville(json!({ "geste": "retirer_tourelles", "nombre": 2 })).await;
    assert_eq!(rangees.statut, StatusCode::OK, "{:?}", rangees.corps);
    assert_eq!(rangees.corps["gestion"]["reserve_tourelles"], json!(2));
    let escouades = ville(json!({ "geste": "retirer_escouades", "nombre": 1 })).await;
    assert_eq!(escouades.corps["gestion"]["reserve_escouades"], json!(1));
    let sans = geste(
        helia.clone(),
        json!({ "geste": "retirer_tourelles", "nombre": 1 }),
    )
    .await;
    assert_eq!(sans.statut, StatusCode::UNPROCESSABLE_ENTITY);
    // D1304, D1305 : une Métropole fait venir au Dépôt un objet du stock de la Capitale ; la page des Chantiers le montre en route.
    let lue = banc
        .appel(Method::GET, "/api/chantiers-etat/teide", None, Some(&helia))
        .await;
    let liste = lue.corps.as_array().unwrap().clone();
    let capitale = liste.iter().find(|c| c["id"] == json!("capitale")).unwrap();
    let (objet, _) = capitale["stock"]
        .as_object()
        .and_then(|s| s.iter().find(|(_, q)| q.as_f64().unwrap_or(0.0) >= 1.0))
        .expect("la Capitale a un stock");
    let objet = objet.clone();
    let metropole = liste
        .iter()
        .find(|c| {
            c["id"]
                .as_str()
                .is_some_and(|i| i.starts_with("metropole:"))
        })
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    let venu = banc
        .appel(
            Method::POST,
            &format!("/api/etat/structures/{metropole}"),
            Some(json!({ "geste": "transferer", "objet": objet, "quantite": 1.0, "vers_ville": true })),
            Some(&helia),
        )
        .await;
    assert_eq!(venu.statut, StatusCode::OK, "{:?}", venu.corps);
    let lue = banc
        .appel(Method::GET, "/api/chantiers-etat/teide", None, Some(&helia))
        .await;
    let m = lue
        .corps
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == json!(metropole))
        .cloned()
        .unwrap();
    // D1305 : rien n'arrive aussitôt : il est en route (train puis convoi), et la Métropole a une capacité.
    assert_eq!(m["en_route"][&objet], json!(1.0), "{m:?}");
    assert!(m["stock"].get(&objet).is_none(), "{m:?}");
    assert!(
        m["capacite_depot_kg"].as_f64().unwrap_or(0.0) > 0.0,
        "{m:?}"
    );
}

/// D1198 : un compte admin gère un bastion de sa planète (retirer des tourelles au Dépôt, les reposer, le rendre à
/// l'automatique) ; un autre colon ne le peut pas ; les bastions suivants gardent le Dépôt et le gérant.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_compte_admin_gere_un_bastion(base: PgPool) {
    let mut config = Config::pour_tests();
    config.comptes_admin = vec!["helia@exemple.fr".into()];
    let banc = banc_avec(base.clone(), config);
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let varek = banc.joueur_confirme("varek@exemple.fr", "Varek", MDP).await;
    for cookie in [&helia, &varek] {
        let lue = banc
            .appel(Method::GET, "/api/base", None, Some(cookie))
            .await;
        assert_eq!(lue.statut, StatusCode::OK);
    }
    let geste = |cookie: String, corps: Value| {
        let banc = &banc;
        async move {
            banc.appel(
                Method::POST,
                "/api/etat/bastions/0",
                Some(corps),
                Some(&cookie),
            )
            .await
        }
    };
    let interdit = geste(
        varek.clone(),
        json!({ "geste": "retirer_tourelles", "nombre": 2 }),
    )
    .await;
    assert_eq!(interdit.statut, StatusCode::NOT_FOUND);
    let avant: f64 = sqlx::query_scalar(
        "select tourelles from bastions where planete = 'teide' and bastion = 0",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    let retire = geste(
        helia.clone(),
        json!({ "geste": "retirer_tourelles", "nombre": 2 }),
    )
    .await;
    assert_eq!(retire.statut, StatusCode::OK, "{:?}", retire.corps);
    assert_eq!(retire.corps["gestion"]["reserve_tourelles"], json!(2.0));
    assert_eq!(retire.corps["gestion"]["gerant"], json!("Helia"));
    let trop = geste(
        helia.clone(),
        json!({ "geste": "poser_tourelles", "nombre": 5 }),
    )
    .await;
    assert_eq!(trop.statut, StatusCode::UNPROCESSABLE_ENTITY);
    // Le passage suivant du front garde le Dépôt (géré à la main).
    let lue = banc
        .appel(Method::GET, "/api/base", None, Some(&varek))
        .await;
    assert_eq!(lue.statut, StatusCode::OK);
    let (tourelles, gestion): (f64, String) = sqlx::query_as(
        "select tourelles, gestion::text from bastions where planete = 'teide' and bastion = 0",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    assert_eq!(tourelles, avant - 2.0);
    assert!(gestion.contains("Helia"), "{gestion}");
    // Rendu à l'automatique : les tourelles reviennent dans l'Enceinte.
    let rendu = geste(helia.clone(), json!({ "geste": "rendre_automatique" })).await;
    assert_eq!(rendu.statut, StatusCode::OK, "{:?}", rendu.corps);
    let tourelles: f64 = sqlx::query_scalar(
        "select tourelles from bastions where planete = 'teide' and bastion = 0",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    assert_eq!(tourelles, avant);
}

/// D1198 (G8) : les ordres du Gouvernement font les mêmes gestes qu'un compte admin sur les bastions, sous le nom
/// « gouvernement » ; un geste impossible devient une correction.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn le_gouvernement_gere_les_bastions_par_ses_ordres(base: PgPool) {
    let mut config = Config::pour_tests();
    config.rapports_cle = Some("une-cle-de-rapports-assez-longue".into());
    let banc = banc_avec(base.clone(), config);
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let lue = banc
        .appel(Method::GET, "/api/base", None, Some(&helia))
        .await;
    assert_eq!(lue.statut, StatusCode::OK);
    let avant: f64 = sqlx::query_scalar(
        "select tourelles from bastions where planete = 'teide' and bastion = 1",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    let ordre = json!({
        "camp": "gouvernement",
        "ordres": {
            "bastions": [
                { "bastion": 1, "geste": { "geste": "retirer_tourelles", "nombre": 3 } },
                { "bastion": 1, "geste": { "geste": "poser_tourelles", "nombre": 50 } }
            ],
            "motif": "essai"
        }
    });
    let requete = Request::builder()
        .method(Method::POST)
        .uri("/api/ordres/teide")
        .header("x-cle-rapports", "une-cle-de-rapports-assez-longue")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(ordre.to_string()))
        .unwrap();
    let reponse = banc.app.clone().oneshot(requete).await.unwrap();
    assert_eq!(reponse.status(), StatusCode::OK);
    let octets = reponse.into_body().collect().await.unwrap().to_bytes();
    let pose: Value = serde_json::from_slice(&octets).unwrap();
    assert_eq!(
        pose["corrections"].as_array().map(Vec::len),
        Some(1),
        "{pose}"
    );
    let (tourelles, gestion): (f64, String) = sqlx::query_as(
        "select tourelles, gestion::text from bastions where planete = 'teide' and bastion = 1",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    assert_eq!(tourelles, avant - 3.0);
    assert!(gestion.contains("gouvernement"), "{gestion}");
}

/// D1405 : un compte qui mène le Gouvernement de Teide (`COMPTES_GOUVERNEMENT`, valable en production) lit son rapport
/// et pose ses ordres depuis le jeu ; il ne voit ni le rapport de l'Esprit, ni ses ordres, ni une autre planète ; un
/// autre colon, rien.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_compte_mene_le_gouvernement_de_sa_planete(base: PgPool) {
    let mut config = Config::pour_tests();
    config.comptes_gouvernement = vec![("helia@exemple.fr".into(), Some("teide".into()))];
    let banc = banc_avec(base.clone(), config);
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let varek = banc.joueur_confirme("varek@exemple.fr", "Varek", MDP).await;
    let moi = banc
        .appel(Method::GET, "/api/moi", None, Some(&helia))
        .await;
    assert_eq!(moi.corps["gouvernement"], json!(["teide"]));
    let moi = banc
        .appel(Method::GET, "/api/moi", None, Some(&varek))
        .await;
    assert_eq!(moi.corps["gouvernement"], json!([]));
    let rapport = banc
        .appel(
            Method::GET,
            "/api/rapports/teide?camp=gouvernement",
            None,
            Some(&helia),
        )
        .await;
    assert_eq!(rapport.statut, StatusCode::OK, "{:?}", rapport.corps);
    assert!(
        rapport.corps["tresor_tx"].is_number(),
        "{:?}",
        rapport.corps
    );
    for (chemin, cookie) in [
        ("/api/rapports/teide?camp=esprit", &helia),
        ("/api/rapports/teide?camp=gouvernement", &varek),
    ] {
        let refuse = banc.appel(Method::GET, chemin, None, Some(cookie)).await;
        assert_eq!(refuse.statut, StatusCode::NOT_FOUND, "{chemin}");
    }
    let gouv = json!({
        "camp": "gouvernement",
        "ordres": { "priorites": [3], "motif": "tenir le nord" },
        "duree_s": 3600
    });
    let pose = banc
        .appel(
            Method::POST,
            "/api/ordres/teide",
            Some(gouv.clone()),
            Some(&helia),
        )
        .await;
    assert_eq!(pose.statut, StatusCode::OK, "{:?}", pose.corps);
    assert_eq!(pose.corps["ordres"]["priorites"], json!([3]));
    let refuse = banc
        .appel(Method::POST, "/api/ordres/teide", Some(gouv), Some(&varek))
        .await;
    assert_eq!(refuse.statut, StatusCode::NOT_FOUND);
    let esprit = json!({ "camp": "esprit", "ordres": { "front_principal": 3 } });
    let refuse = banc
        .appel(
            Method::POST,
            "/api/ordres/teide",
            Some(esprit),
            Some(&helia),
        )
        .await;
    assert_eq!(refuse.statut, StatusCode::NOT_FOUND);
    let lus = banc
        .appel(Method::GET, "/api/ordres/teide", None, Some(&helia))
        .await;
    assert_eq!(lus.statut, StatusCode::OK);
    assert_eq!(lus.corps["gouvernement"]["ordres"]["priorites"], json!([3]));
    assert!(lus.corps["esprit"].is_null());
    // D1406 : ses réglages, bornés ; le rapport donne la flotte des trains d'État et ce qui est tenu à la main.
    let regle = json!({
        "camp": "gouvernement",
        "ordres": { "priorites": [], "seuil_reparateurs_pct": 10.0, "reserve_capitale_h": 24.0 }
    });
    let pose = banc
        .appel(Method::POST, "/api/ordres/teide", Some(regle), Some(&helia))
        .await;
    assert_eq!(pose.statut, StatusCode::OK, "{:?}", pose.corps);
    assert_eq!(pose.corps["ordres"]["seuil_reparateurs_pct"], json!(50.0));
    assert_eq!(pose.corps["ordres"]["reserve_capitale_h"], json!(24.0));
    let rapport = banc
        .appel(
            Method::GET,
            "/api/rapports/teide?camp=gouvernement",
            None,
            Some(&helia),
        )
        .await;
    assert!(rapport.corps["flotte"].is_array() && rapport.corps["gerees"].is_array());
    assert_eq!(rapport.corps["ordres"]["reserve_capitale_h"], json!(24.0));
    // D1411 : le réglage arrive au plan de la Capitale, au passage suivant du front.
    let lue = banc
        .appel(Method::GET, "/api/base", None, Some(&helia))
        .await;
    assert_eq!(lue.statut, StatusCode::OK);
    let usines = banc
        .appel(Method::GET, "/api/capitale/usines", None, Some(&helia))
        .await;
    assert_eq!(usines.corps["capitale"]["reserve_h"], json!(24.0));
}

/// D1407 : un compte qui mène le Gouvernement de Teide (valable en production) fait les gestes d'un compte admin sur les
/// structures de sa planète ; un compte qui mène celui d'une autre planète, non ; les couvées restent aux comptes admin.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn le_gouvernement_gere_les_structures_de_sa_planete(base: PgPool) {
    let mut config = Config::pour_tests();
    config.comptes_gouvernement = vec![
        ("helia@exemple.fr".into(), Some("teide".into())),
        ("varek@exemple.fr".into(), Some("aliare".into())),
    ];
    let banc = banc_avec(base.clone(), config);
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let varek = banc.joueur_confirme("varek@exemple.fr", "Varek", MDP).await;
    for cookie in [&helia, &varek] {
        let lue = banc
            .appel(Method::GET, "/api/base", None, Some(cookie))
            .await;
        assert_eq!(lue.statut, StatusCode::OK);
    }
    let planete: String = sqlx::query_scalar(
        "select b.planete from bases b join comptes c on c.id = b.compte_id where c.pseudo = 'Varek'",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    assert_eq!(planete, "teide");
    let geste = json!({ "geste": "prendre_en_charge" });
    let pris = banc
        .appel(
            Method::POST,
            "/api/etat/structures/superviseur:0",
            Some(geste.clone()),
            Some(&helia),
        )
        .await;
    assert_eq!(pris.statut, StatusCode::OK, "{:?}", pris.corps);
    assert_eq!(pris.corps["gestion"]["gerant"], json!("Helia"));
    let refuse = banc
        .appel(
            Method::POST,
            "/api/etat/structures/superviseur:0",
            Some(geste),
            Some(&varek),
        )
        .await;
    assert_eq!(refuse.statut, StatusCode::NOT_FOUND);
    let ruche: i32 = sqlx::query_scalar(
        "select ruche from couvees where planete = 'teide' and detruite_le is null order by ruche limit 1",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    let couvee = banc
        .appel(
            Method::POST,
            &format!("/api/etat/couvees/{ruche}"),
            Some(json!({ "geste": "retenir" })),
            Some(&helia),
        )
        .await;
    assert_eq!(couvee.statut, StatusCode::NOT_FOUND);
}

/// D1412 : un compte dont la base est sur Teide et qui mène le Gouvernement de Teide et d'Aliare fait ses gestes sur la
/// planète qu'il vise ; pas sur Celean, qu'il ne mène pas ; le rapport d'Aliare dit qui la tient.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_compte_mene_plusieurs_planetes(base: PgPool) {
    let mut config = Config::pour_tests();
    config.comptes_gouvernement = vec![
        ("helia@exemple.fr".into(), Some("teide".into())),
        ("helia@exemple.fr".into(), Some("aliare".into())),
    ];
    let banc = banc_avec(base.clone(), config);
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let lue = banc
        .appel(Method::GET, "/api/base", None, Some(&helia))
        .await;
    assert_eq!(lue.statut, StatusCode::OK);
    let moi = banc
        .appel(Method::GET, "/api/moi", None, Some(&helia))
        .await;
    assert_eq!(moi.corps["gouvernement"], json!(["teide", "aliare"]));
    // Un bastion d'Aliare, où personne n'a encore de base.
    sqlx::query(
        "insert into bastions (planete, bastion, munitions_kg, carburant_kg, plaques, etat_pct, maj_le, tourelles) \
         values ('aliare', 0, 1000, 500, 50, 100, 0, 5)",
    )
    .execute(&base)
    .await
    .unwrap();
    let banc = &banc;
    let helia = &helia;
    let geste = |chemin: &'static str, corps: Value| async move {
        banc.appel(Method::POST, chemin, Some(corps), Some(helia))
            .await
    };
    let retire = geste(
        "/api/etat/bastions/0?planete=aliare",
        json!({ "geste": "retirer_tourelles", "nombre": 2 }),
    )
    .await;
    assert_eq!(retire.statut, StatusCode::OK, "{:?}", retire.corps);
    let pris = geste(
        "/api/etat/structures/capitale?planete=aliare",
        json!({ "geste": "prendre_en_charge" }),
    )
    .await;
    assert_eq!(pris.statut, StatusCode::OK, "{:?}", pris.corps);
    for chemin in [
        "/api/etat/structures/capitale?planete=celean",
        "/api/etat/structures/capitale?planete=ailleurs",
        "/api/etat/bastions/0?planete=celean",
    ] {
        let refuse = geste(chemin, json!({ "geste": "prendre_en_charge" })).await;
        assert_eq!(refuse.statut, StatusCode::NOT_FOUND, "{chemin}");
    }
    let rapport = |planete: &'static str| async move {
        banc.appel(
            Method::GET,
            &format!("/api/rapports/{planete}?camp=gouvernement"),
            None,
            Some(helia),
        )
        .await
        .corps
    };
    let aliare = rapport("aliare").await;
    let b = &aliare["bastions"][0];
    assert_eq!(b["tourelles"], json!(3.0));
    assert_eq!(b["gestion"]["reserve_tourelles"], json!(2.0));
    assert_eq!(b["gestion"]["gerant"], json!("Helia"));
    let tenus: Vec<&str> = aliare["gerees"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|g| g["id"].as_str())
        .collect();
    assert!(
        tenus.contains(&"bastion:0") && tenus.contains(&"capitale"),
        "{tenus:?}"
    );
    // Rien n'a bougé sur Teide.
    assert_eq!(rapport("teide").await["gerees"], json!([]));
}

/// D1444 : un colon ne lit d'un autre que son dossier public ; il signale un message qu'il a pu lire, une seule fois,
/// et le panneau d'essai le montre jusqu'à ce qu'il soit classé.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn dossier_public_et_signalement(base: PgPool) {
    let mut config = Config::pour_tests();
    config.comptes_moderation = vec!["preda@exemple.fr".into()];
    let banc = banc_avec(base.clone(), config);
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    let vera = banc.joueur_confirme("vera@exemple.fr", "Vera", MDP).await;
    let ailleurs = banc.joueur_confirme("loin@exemple.fr", "Loin", MDP).await;
    let preda = banc.joueur_confirme("preda@exemple.fr", "Preda", MDP).await;
    for joueur in [&helia, &vera, &ailleurs, &preda] {
        banc.appel(Method::GET, "/api/base", None, Some(joueur))
            .await;
    }
    sqlx::query("update bases set etat = jsonb_set(etat, '{tutoriel}', '100')")
        .execute(&base)
        .await
        .unwrap();
    sqlx::query(
        "update bases set planete = 'aliare', etat = jsonb_set(etat, '{planete}', '\"aliare\"') \
         where compte_id = (select id from comptes where pseudo = 'Loin')",
    )
    .execute(&base)
    .await
    .unwrap();

    let vu = banc
        .appel(Method::GET, "/api/colons/VERA", None, Some(&helia))
        .await;
    assert_eq!(vu.statut, StatusCode::OK, "{:?}", vu.corps);
    let mut champs: Vec<&str> = vu
        .corps
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    champs.sort_unstable();
    assert_eq!(
        champs,
        [
            "badges",
            "badges_total",
            "faits",
            "grade",
            "ligue",
            "pseudo"
        ]
    );
    assert_eq!(vu.corps["pseudo"], "Vera");
    let inconnu = banc
        .appel(Method::GET, "/api/colons/Personne", None, Some(&helia))
        .await;
    assert_eq!(inconnu.statut, StatusCode::NOT_FOUND);
    let anonyme = banc
        .appel(Method::GET, "/api/colons/Vera", None, None)
        .await;
    assert_eq!(anonyme.statut, StatusCode::UNAUTHORIZED);

    let dit = banc
        .appel(
            Method::POST,
            "/api/tchat",
            Some(json!({ "texte": "un message désagréable" })),
            Some(&vera),
        )
        .await;
    let id = dit.corps["messages"][0]["id"].as_i64().unwrap();
    let signaler = |cookie: String| {
        let banc = &banc;
        async move {
            banc.appel(
                Method::POST,
                "/api/signaler",
                Some(json!({ "message": id })),
                Some(&cookie),
            )
            .await
            .statut
        }
    };
    assert_eq!(signaler(helia.clone()).await, StatusCode::OK);
    assert_eq!(signaler(helia.clone()).await, StatusCode::OK);
    assert_eq!(signaler(vera.clone()).await, StatusCode::NOT_FOUND, "soi");
    assert_eq!(
        signaler(ailleurs).await,
        StatusCode::NOT_FOUND,
        "une autre planète"
    );

    let refus = banc
        .appel(Method::GET, "/api/admin", None, Some(&helia))
        .await;
    assert_eq!(refus.statut, StatusCode::NOT_FOUND);
    // Le tchat s'efface ; le signalement garde son texte.
    sqlx::query("delete from tchat")
        .execute(&base)
        .await
        .unwrap();
    // D2049 : la page de la modération, pour les seuls modérateurs.
    let refus = banc
        .appel(Method::GET, "/api/moderation", None, Some(&helia))
        .await;
    assert_eq!(refus.statut, StatusCode::NOT_FOUND);
    let panneau = banc
        .appel(Method::GET, "/api/moderation", None, Some(&preda))
        .await;
    let liste = panneau.corps["signalements"].as_array().unwrap().clone();
    assert_eq!(liste.len(), 1);
    assert_eq!(liste[0]["texte"], "un message désagréable");
    assert_eq!(liste[0]["vise"], "Vera");
    assert_eq!(liste[0]["auteurs"], json!(["Helia"]));
    let classe = banc
        .appel(
            Method::POST,
            "/api/moderation",
            Some(json!({ "type": "classer", "message": id })),
            Some(&preda),
        )
        .await;
    assert_eq!(classe.statut, StatusCode::OK, "{:?}", classe.corps);
    assert_eq!(classe.corps["signalements"], json!([]));
}

/// D1444 : les alertes d'un appareil : seulement vers un service de navigateur, une fois par événement, jamais pendant la
/// prise en main, et plus rien une fois déconnecté.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn alertes_sur_l_appareil(base: PgPool) {
    let etat = Etat::new(base.clone(), Config::pour_tests(), Courrier::memoire());
    let banc = Banc {
        courrier: etat.courrier.clone(),
        app: serveur::application(etat.clone()),
    };
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    banc.appel(Method::GET, "/api/base", None, Some(&helia))
        .await;
    let cle = |corps: Value| corps["cle"].as_str().unwrap().to_string();
    let une = banc
        .appel(Method::GET, "/api/alertes/cle", None, Some(&helia))
        .await;
    let deux = banc
        .appel(Method::GET, "/api/alertes/cle", None, Some(&helia))
        .await;
    assert_eq!(cle(une.corps), cle(deux.corps), "une seule clé");
    let regler = |adresse: &'static str, actif: bool| {
        let (banc, helia) = (&banc, helia.clone());
        async move {
            banc.appel(
                Method::POST,
                "/api/alertes",
                Some(json!({ "adresse": adresse, "actif": actif })),
                Some(&helia),
            )
            .await
            .statut
        }
    };
    assert_eq!(
        regler("https://exemple.fr/piege", true).await,
        StatusCode::BAD_REQUEST
    );
    const ADRESSE: &str = "https://fcm.googleapis.com/fcm/send/essai";
    assert_eq!(regler(ADRESSE, true).await, StatusCode::OK);

    // Aucun envoi réel : le client passe par un mandataire qui n'existe pas.
    let muet = reqwest::Client::builder()
        .proxy(reqwest::Proxy::all("http://127.0.0.1:9").unwrap())
        .build()
        .unwrap();
    let vague = |tutoriel: i32| {
        let base = base.clone();
        async move {
            sqlx::query(
                "update bases set etat = jsonb_set(jsonb_set(etat, '{tutoriel}', to_jsonb($1::int)), '{vague}', \
                 jsonb_build_object('ruche', 0, 'arrivee', extract(epoch from now())::bigint + 3600))",
            )
            .bind(tutoriel)
            .execute(&base)
            .await
            .unwrap();
        }
    };
    let lire = || async {
        banc.appel(Method::GET, "/api/alertes", None, Some(&helia))
            .await
            .corps
            .as_array()
            .unwrap()
            .clone()
    };
    vague(10).await;
    serveur::alertes::tournee(&etat, &muet).await.unwrap();
    assert!(lire().await.is_empty(), "pas pendant la prise en main");
    vague(100).await;
    serveur::alertes::tournee(&etat, &muet).await.unwrap();
    serveur::alertes::tournee(&etat, &muet).await.unwrap();
    let lues = lire().await;
    assert_eq!(lues.len(), 1, "{lues:?}");
    assert_eq!(lues[0]["titre"], "Attaque annoncée");

    // Déconnecté, l'appareil ne reçoit plus rien.
    let appareils = || async {
        sqlx::query_scalar::<_, i64>("select count(*) from alertes_appareils")
            .fetch_one(&base)
            .await
            .unwrap()
    };
    assert_eq!(appareils().await, 1);
    assert_eq!(regler(ADRESSE, false).await, StatusCode::OK);
    assert_eq!(appareils().await, 0);
    assert_eq!(regler(ADRESSE, true).await, StatusCode::OK);
    banc.appel(Method::POST, "/api/deconnexion", None, Some(&helia))
        .await;
    assert_eq!(appareils().await, 0);
}

/// D1459 : une adresse mal tapée à l'inscription se corrige avec le même pseudo et le même mot de passe ; l'ancien lien
/// ne vaut plus rien, et un autre mot de passe ne prend jamais le pseudo de quelqu'un.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn l_adresse_mal_tapee_se_corrige(base: PgPool) {
    let banc = banc(base);
    assert_eq!(
        banc.inscrire("noemie@exmple.fr", "Noemie", MDP)
            .await
            .statut,
        StatusCode::OK
    );
    let ancien = banc.jeton_du_dernier_mail();

    let voleur = banc
        .inscrire("autre@exemple.fr", "Noemie", "un-autre-mot-de-passe")
        .await;
    assert_eq!(voleur.corps["erreur"], "pseudo_pris");

    let corrige = banc.inscrire("noemie@exemple.fr", "Noemie", MDP).await;
    assert_eq!(corrige.statut, StatusCode::OK);
    assert_eq!(
        banc.courrier
            .mails_en_memoire()
            .last()
            .unwrap()
            .destinataire,
        "noemie@exemple.fr"
    );
    let nouveau = banc.jeton_du_dernier_mail();
    let perime = banc
        .poster("/api/confirmation", json!({ "jeton": ancien }))
        .await;
    assert_eq!(perime.corps["erreur"], "lien_invalide");
    let confirme = banc
        .poster("/api/confirmation", json!({ "jeton": nouveau }))
        .await;
    assert_eq!(confirme.statut, StatusCode::OK);
    assert_eq!(confirme.corps["pseudo"], "Noemie");

    // Une fois confirmé, le compte ne change plus d'adresse par ce chemin.
    let trop_tard = banc.inscrire("encore@exemple.fr", "Noemie", MDP).await;
    assert_eq!(trop_tard.corps["erreur"], "pseudo_pris");
}

/// Pose l'état d'une base, modifié sur place.
async fn modifier(base: &PgPool, nom: &str, change: impl FnOnce(&mut moteur::etat::EtatBase)) {
    let (id, texte): (uuid::Uuid, String) =
        sqlx::query_as("select id, etat::text from bases where nom = $1")
            .bind(nom)
            .fetch_one(base)
            .await
            .unwrap();
    let mut etat: moteur::etat::EtatBase = serde_json::from_str(&texte).unwrap();
    change(&mut etat);
    sqlx::query("update bases set etat = $2::jsonb where id = $1")
        .bind(id)
        .bind(serde_json::to_string(&etat).unwrap())
        .execute(base)
        .await
        .unwrap();
}

/// Une flotte d'un seul véhicule, arrêtée là, avec ça en soute.
fn flotte_a(
    point: moteur::donnees::Point,
    modele: &str,
    soute: &[(&str, f64)],
) -> moteur::flottes::Flotte {
    let mut f = moteur::flottes::Flotte::vide(point);
    f.vaisseaux.push(moteur::flottes::Vaisseau::d_usine(
        moteur::donnees::donnees(),
        modele,
    ));
    for (o, q) in soute {
        f.soute.insert((*o).into(), *q);
    }
    f
}

/// D1460 : une flotte arrêtée devant la Capitale puis devant un bastion leur laisse ses rations ; elles sont à la garnison
/// pour tous les colons, inscrites au registre de l'État, et le Trésor en paie la moitié.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_colon_nourrit_les_garnisons(base: PgPool) {
    vider_les_tresors(&base).await;
    let banc = banc(base.clone());
    let cookie = banc
        .joueur_confirme("vivres@exemple.fr", "Vivres", MDP)
        .await;
    let lire = || async {
        let r = banc
            .appel(Method::GET, "/api/base", None, Some(&cookie))
            .await;
        assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
        r.corps
    };
    lire().await;
    let d = moteur::donnees::donnees();
    // Un bastion en service (ceux de repli n'ont personne à nourrir).
    let rang = (0..d.carte.bastions.len())
        .find(|&k| moteur::front::en_service(d, &Default::default(), k))
        .unwrap();
    let bastion = d.carte.bastions[rang].point;
    let ce_bastion = format!("bastion:{rang}");
    sqlx::query("insert into tresor (planete, tx) values ('teide', 1000)")
        .execute(&base)
        .await
        .unwrap();
    modifier(&base, "Avant-poste de Vivres", |e| {
        e.tutoriel = moteur::etat::TUTO_LIBRE;
        e.flottes = vec![
            flotte_a(d.carte.capitale, "ravitailleur", &[("ration", 10.0)]),
            flotte_a(bastion, "ravitailleur", &[("ration", 6.0)]),
        ];
    })
    .await;
    let avant = lire().await;
    let tx = avant["etat"]["tx"].as_i64().unwrap();
    let mut gain = 0;
    let mut total = 0.0;
    for (flotte, structure, a_bord) in [(0, "capitale", 10.0), (1, ce_bastion.as_str(), 6.0)] {
        let la = |v: &Value| v["etat"]["vivres"][structure]["rations"].as_f64().unwrap();
        let deja = la(&avant);
        let r = banc
            .appel(
                Method::POST,
                "/api/base/action",
                Some(json!({ "type": "livrer_rations", "flotte": flotte, "structure": structure })),
                Some(&cookie),
            )
            .await;
        assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
        // La garnison ne prend que ce qui lui manque (la Capitale commence avec des rations).
        let journal = r.corps["etat"]["journal"].as_array().unwrap();
        // D1740 : l’annonce du badge Cantinier peut suivre.
        let n = journal
            .iter()
            .rev()
            .find_map(|m| m["quoi"]["rations"].as_f64())
            .unwrap();
        assert!(n >= 1.0 && n <= a_bord, "{n}");
        total += n;
        gain += (n * d.flottes.unites.repas.achat * d.front.vivres.prime_pct / 100.0) as i64;
        assert_eq!(r.corps["etat"]["tx"].as_i64().unwrap() - tx, gain);
        // Relue, la garnison les a (moins ce qu'elle a mangé depuis).
        let apres = la(&lire().await);
        assert!(
            (apres - deja - n).abs() < 0.1,
            "{structure} : {deja} → {apres}"
        );
    }
    let tresor: i64 = sqlx::query_scalar("select tx from tresor where planete = 'teide'")
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!(tresor, 1000 - gain);
    let inscrit: f64 = sqlx::query_scalar(
        "select coalesce(sum(quantite), 0)::float8 from etat_registre where objet = 'ration' \
         and cause = 'livraison_colon'",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    assert!((inscrit - total).abs() < 1e-6, "{inscrit}");
}

/// D1461 : la station marchande déployée d'un Trader se voit chez les autres colons ; l'un d'eux y achète avec sa flotte :
/// il paie, l'objet passe d'une soute à l'autre, le vendeur touche le prix moins la taxe. Un prix changé ne vend rien.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn une_station_marchande_vend_a_un_colon(base: PgPool) {
    let banc = banc(base.clone());
    let nadia = banc.joueur_confirme("nadia@exemple.fr", "Nadia", MDP).await;
    let boris = banc.joueur_confirme("boris@exemple.fr", "Boris", MDP).await;
    for cookie in [&nadia, &boris] {
        banc.appel(Method::GET, "/api/base", None, Some(cookie))
            .await;
    }
    let d = moteur::donnees::donnees();
    let lieu = d.carte.capitale;
    modifier(&base, "Avant-poste de Nadia", |e| {
        e.tutoriel = moteur::etat::TUTO_LIBRE;
        e.tx = 0;
        let mut f = flotte_a(lieu, "station_marchande", &[("plaque", 10.0)]);
        f.deployee = true;
        e.flottes = vec![f];
    })
    .await;
    modifier(&base, "Avant-poste de Boris", |e| {
        e.tutoriel = moteur::etat::TUTO_LIBRE;
        e.tx = 500;
        e.flottes = vec![flotte_a(lieu, "ravitailleur", &[])];
    })
    .await;
    let prix = banc
        .appel(
            Method::POST,
            "/api/base/action",
            Some(json!({ "type": "fixer_prix", "flotte": 0, "objet": "plaque", "prix": 60.0, "monnaie": "teide" })),
            Some(&nadia),
        )
        .await;
    assert_eq!(prix.statut, StatusCode::OK, "{:?}", prix.corps);
    let voisins = banc
        .appel(Method::GET, "/api/voisins", None, Some(&boris))
        .await;
    let station = &voisins.corps["stations"][0];
    assert_eq!(
        station["offres"][0]["quantite"], 10.0,
        "{:?}",
        voisins.corps
    );
    let demande = |prix: f64| {
        json!({ "base": station["base"], "flotte": 0, "objet": "plaque", "prix": prix, "monnaie": "teide",
                "quantite": 4.0, "avec": 0 })
    };
    let acheter = |corps: Value, cookie: String| {
        let banc = &banc;
        async move {
            banc.appel(
                Method::POST,
                "/api/station/acheter",
                Some(corps),
                Some(&cookie),
            )
            .await
        }
    };
    let perime = acheter(demande(5.0), boris.clone()).await;
    assert_eq!(perime.statut, StatusCode::UNPROCESSABLE_ENTITY);
    let a_soi = acheter(demande(60.0), nadia.clone()).await;
    assert_ne!(a_soi.statut, StatusCode::OK);
    let achat = acheter(demande(60.0), boris.clone()).await;
    assert_eq!(achat.statut, StatusCode::OK, "{:?}", achat.corps);
    assert_eq!(achat.corps["etat"]["tx"], 260);
    assert_eq!(achat.corps["etat"]["flottes"][0]["soute"]["plaque"], 4.0);
    let vendeur = banc
        .appel(Method::GET, "/api/base", None, Some(&nadia))
        .await;
    assert_eq!(
        vendeur.corps["etat"]["tx"],
        240 - 240 * d.metropole.regles.taxe_pct / 100
    );
    assert_eq!(vendeur.corps["etat"]["flottes"][0]["soute"]["plaque"], 6.0);
}

/// D1458 : un barrage attaqué sous la moitié cède : la crue est chez tous les colons ; les plaques d'un colon le remettent à
/// 100 %, et la crue s'arrête.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_barrage_cede_puis_se_repare(base: PgPool) {
    let banc = banc(base.clone());
    let cookie = banc.joueur_confirme("digue@exemple.fr", "Digue", MDP).await;
    let ruptures = || async {
        let r = banc
            .appel(Method::GET, "/api/base", None, Some(&cookie))
            .await;
        assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
        r.corps["etat"]["ruptures"].as_array().map_or(0, |l| {
            // Une crue finie reste dans la liste : les trajets d'avant s'en servent.
            let t = r.corps["maintenant"].as_i64().unwrap();
            l.iter().filter(|x| x["fin"].as_i64().unwrap() > t).count()
        })
    };
    let fiche = || async {
        let r = banc
            .appel(
                Method::GET,
                "/api/infrastructures/teide",
                None,
                Some(&cookie),
            )
            .await;
        let f = r.corps.as_array().unwrap().iter();
        f.clone().find(|f| f["id"] == "barrage_2").unwrap().clone()
    };
    assert_eq!(ruptures().await, 0);
    assert_eq!(fiche().await["etat_pct"], 100.0);
    let maintenant = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    sqlx::query(
        "insert into coups_infrastructures (planete, infrastructure, instant, degats_pct, origine) \
         values ('teide', 'barrage_2', $1, 70, 'essai')",
    )
    .bind(maintenant - 1)
    .execute(&base)
    .await
    .unwrap();
    let f = fiche().await;
    assert!(
        (f["etat_pct"].as_f64().unwrap() - 30.0).abs() < 1e-6,
        "{f:?}"
    );
    assert!(f["crue_fin"].as_i64().unwrap() > maintenant);
    assert_eq!(ruptures().await, 1);
    modifier(&base, "Avant-poste de Digue", |e| {
        e.tutoriel = moteur::etat::TUTO_LIBRE;
        e.entrepot.insert("plaque".into(), 2_000.0);
    })
    .await;
    let don = banc
        .appel(
            Method::POST,
            "/api/base/action",
            Some(
                json!({ "type": "donner_plaques_infra", "infra": "barrage_2", "plaques": 2000.0 }),
            ),
            Some(&cookie),
        )
        .await;
    assert_eq!(don.statut, StatusCode::OK, "{:?}", don.corps);
    tokio::time::sleep(std::time::Duration::from_millis(1100)).await;
    let f = fiche().await;
    assert_eq!(f["etat_pct"], 100.0);
    assert!(f["crue_fin"].is_null(), "{f:?}");
    assert_eq!(ruptures().await, 0);
}

/// Inscrit et confirme un colon de cette planète ; rend son cookie, sa base ouverte.
async fn colon_de(banc: &Banc, pseudo: &str, planete: &str) -> String {
    let email = format!("{}@exemple.fr", pseudo.to_lowercase());
    let r = banc
        .poster(
            "/api/inscription",
            json!({ "email": email, "pseudo": pseudo, "mot_de_passe": MDP, "planete": planete }),
        )
        .await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    let jeton = banc.jeton_du_dernier_mail();
    let cookie = banc
        .poster("/api/confirmation", json!({ "jeton": jeton }))
        .await
        .cookie
        .unwrap();
    let r = banc
        .appel(Method::GET, "/api/base", None, Some(&cookie))
        .await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    cookie
}

/// D1814 : la flotte abîmée d'un voisin appelle ; un Logistic arrêté à côté la répare et la ravitaille, et le voisin le paie,
/// au TX près. Les autres ligues ne voient pas l'appel et ne dépannent pas.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_logistic_depanne_la_flotte_d_un_voisin(base: PgPool) {
    use moteur::types::Ligue;
    let banc = banc(base.clone());
    let sam = colon_de(&banc, "Sam", "teide").await;
    let lou = colon_de(&banc, "Lou", "teide").await;
    let point = [2_000.0, 1_500.0];
    modifier(&base, "Avant-poste de Sam", |e| {
        e.tutoriel = moteur::etat::TUTO_FINI;
        e.tx = 5_000;
        let mut f = flotte_a(point, "buggy", &[]);
        f.vaisseaux[0].degats_pct = 60.0;
        e.flottes = vec![f];
    })
    .await;
    modifier(&base, "Avant-poste de Lou", |e| {
        e.tutoriel = moteur::etat::TUTO_FINI;
        e.tx = 1_000;
        e.ligue = Some(Ligue::Support);
        e.flottes = vec![flotte_a(
            point,
            "ravitailleur",
            &[("plaque", 5.0), ("carburant", 100.0)],
        )];
    })
    .await;
    let agir = |cookie: &str, chemin: &str, corps: Value| {
        let (cookie, chemin) = (cookie.to_string(), chemin.to_string());
        let banc = &banc;
        async move {
            banc.appel(Method::POST, &chemin, Some(corps), Some(&cookie))
                .await
        }
    };
    let appels = || async {
        banc.appel(Method::GET, "/api/depannages", None, Some(&lou))
            .await
            .corps["appels"]
            .as_array()
            .unwrap()
            .clone()
    };
    let r = agir(
        &sam,
        "/api/base/action",
        json!({ "type": "appeler_depannage", "flotte": 0, "oui": true }),
    )
    .await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    // Une autre ligue ne voit rien et ne dépanne pas.
    assert!(appels().await.is_empty());
    let demande = json!({ "flotte": 0, "base": "Avant-poste de Sam", "cible": 0 });
    let r = agir(&lou, "/api/depanner", demande.clone()).await;
    assert_eq!(r.corps["erreur"], "ligue_requise");
    modifier(&base, "Avant-poste de Lou", |e| {
        e.ligue = Some(Ligue::Logistic)
    })
    .await;
    let vus = appels().await;
    assert_eq!(vus.len(), 1, "{vus:?}");
    assert_eq!(vus[0]["base"], "Avant-poste de Sam");
    assert_eq!(vus[0]["besoins"]["points"], 60.0);

    let r = agir(&lou, "/api/depanner", demande.clone()).await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    let paye = r.corps["fait"]["tx"].as_i64().unwrap();
    assert!(paye > 0);
    let etat = |nom: &'static str| {
        let base = base.clone();
        async move {
            let texte: String = sqlx::query_scalar("select etat::text from bases where nom = $1")
                .bind(nom)
                .fetch_one(&base)
                .await
                .unwrap();
            serde_json::from_str::<moteur::etat::EtatBase>(&texte).unwrap()
        }
    };
    let (chez_sam, chez_lou) = (
        etat("Avant-poste de Sam").await,
        etat("Avant-poste de Lou").await,
    );
    assert_eq!(chez_sam.tx, 5_000 - paye);
    assert_eq!(chez_lou.tx, 1_000 + paye);
    assert_eq!(chez_sam.flottes[0].vaisseaux[0].degats_pct, 0.0);
    assert_eq!(chez_lou.flottes[0].soute.get("plaque"), Some(&3.0));
    // Il lui manque encore du carburant : elle appelle toujours, sans rien à réparer.
    let vus = appels().await;
    assert_eq!(vus.len(), 1, "{vus:?}");
    assert_eq!(vus[0]["besoins"]["points"], 0.0);
    modifier(&base, "Avant-poste de Lou", |e| {
        e.flottes[0].soute.insert("carburant".into(), 1_000.0);
    })
    .await;
    let r = agir(&lou, "/api/depanner", demande.clone()).await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    // Servie, elle n'appelle plus.
    assert!(!etat("Avant-poste de Sam").await.flottes[0].depannage);
    assert!(appels().await.is_empty());
    let r = agir(&lou, "/api/depanner", demande).await;
    assert_eq!(r.corps["erreur"], "depannage_fini");
}

/// Un colon Major (raids, salves).
fn major(e: &mut moteur::etat::EtatBase) {
    use moteur::types::IdBatiment;
    e.tutoriel = moteur::etat::TUTO_FINI;
    for id in [IdBatiment::Fusionneur, IdBatiment::Faconneuse] {
        e.batiments.get_mut(&id).unwrap().niveau = 10;
    }
}

/// Un Major avec un Lance-missiles chargé (dix Gen I) et une flotte armée en escale à Port-Séléné (Teide).
fn pret_a_frapper(e: &mut moteur::etat::EtatBase) {
    major(e);
    let assaut = &moteur::donnees::donnees().flottes.combat.missiles.assaut[0];
    let mut f = flotte_a(
        [0.0, 0.0],
        "buggy",
        &[("carburant", 200.0), ("munitions_normale", 100.0)],
    );
    let v = &mut f.vaisseaux[0];
    for (equipement, objet, n) in [
        ("veh_poste", "ia_bord", 1.0),
        ("veh_generateur", "cellule_energie", 3.0),
        ("veh_moteur", "moteur_m4", 1.0),
        ("veh_combat", "tourelle_normale_1", 1.0),
    ] {
        if !v.equipements.iter().any(|x| x == equipement) {
            v.equipements.push(equipement.into());
        }
        v.contenus
            .insert(equipement.into(), [(objet.to_string(), n)].into());
    }
    f.saut = Some(moteur::flottes::Saut {
        ville: "port_selene".into(),
        depart: 0,
        arrivee: 1,
        retour: false,
        alerte: false,
        risque_pct: 0.0,
        resolu: true,
        zone: None,
        raid: None,
        pillage: None,
        iris: false,
    });
    e.flottes = vec![f];
    // D1844 : une salve prend un emplacement de flotte.
    e.batiments
        .get_mut(&moteur::types::IdBatiment::Spatioport)
        .unwrap()
        .niveau = 60;
    e.installes.push(moteur::types::IdBatiment::LanceMissiles);
    e.entrepot.insert(format!("lance_missiles:{assaut}"), 10.0);
}

/// D1844 : les salves en vol arrivent maintenant, les courtes distances d'abord.
async fn les_salves_arrivent(base: &PgPool) {
    sqlx::query(
        "update tirs set entree = extract(epoch from now())::bigint - 5, \
         arrivee = extract(epoch from now())::bigint - (case when courte then 3 else 1 end) where not resolu",
    )
    .execute(base)
    .await
    .unwrap();
    serveur::tirs::avancer(base).await.unwrap();
}

/// Le dernier événement de ce type au journal d'une base.
async fn au_journal(base: &PgPool, nom: &str, genre: &str) -> Value {
    let etat: Value = sqlx::query_scalar("select etat from bases where nom = $1")
        .bind(nom)
        .fetch_one(base)
        .await
        .unwrap();
    let journal = etat["journal"].as_array().cloned().unwrap_or_default();
    let mut notes = journal.into_iter().filter(|e| e["quoi"]["type"] == genre);
    notes.next_back().expect(genre)["quoi"].clone()
}

/// D1820, D1821 : un colon arme un Superviseur de sa planète ; un Raider d'ailleurs tire dessus (le système riposte et se
/// vide), sur une mine (rien ne l'arrête), sur un bastion ; puis sa flotte attaque le Superviseur avec ses propres missiles.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn des_contre_mesures_gardent_une_structure_de_l_etat(base: PgPool) {
    use moteur::types::Ligue;
    let banc = banc(base.clone());
    let vera = colon_de(&banc, "Vera", "teide").await;
    let ilsa = colon_de(&banc, "Ilsa", "aliare").await;
    let d = moteur::donnees::donnees();
    let sup = "superviseur:0";
    let point = moteur::contremesures_etat::point(d, sup).unwrap();
    modifier(&base, "Avant-poste de Vera", |e| {
        major(e);
        e.flottes = vec![flotte_a(point, "buggy", &[("contremesure_2", 8.0)])];
    })
    .await;
    sqlx::query("insert into tresor (planete, tx) values ('teide', 5000) on conflict (planete) do update set tx = 5000")
        .execute(&base)
        .await
        .unwrap();
    let appel = |methode: Method, chemin: &str, corps: Option<Value>, qui: &str| {
        let (banc, chemin, qui) = (&banc, chemin.to_string(), qui.to_string());
        async move { banc.appel(methode, &chemin, corps, Some(&qui)).await }
    };
    let installer = json!({ "type": "installer_contremesures", "flotte": 0, "structure": sup });
    let r = appel(
        Method::POST,
        "/api/base/action",
        Some(installer.clone()),
        &vera,
    )
    .await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    // Six places : six posées, deux restent à bord, et le Trésor a payé les six.
    let relu = appel(Method::GET, "/api/base", None, &vera).await;
    let la = &relu.corps["etat"]["contremesures_etat"][sup];
    assert_eq!(la["charges"]["contremesure_2"], 6.0, "{la}");
    let soute = &relu.corps["etat"]["flottes"][0]["soute"];
    assert_eq!(soute["contremesure_2"], 2.0);
    let tresor: i64 = sqlx::query_scalar("select tx from tresor where planete = 'teide'")
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!(tresor, 5_000 - 6 * d.flottes.combat.missiles.prime_tx[1]);
    let r = appel(Method::POST, "/api/base/action", Some(installer), &vera).await;
    assert_eq!(r.corps["erreur"], "depot_plein", "{:?}", r.corps);

    modifier(&base, "Avant-poste d’Ilsa", |e| {
        pret_a_frapper(e);
        e.ligue = Some(Ligue::Raider);
    })
    .await;
    let mine = moteur::infrastructures::attaquables(d).next().unwrap();
    let mine = moteur::infrastructures::cible(&mine.id);
    let vues = appel(Method::GET, "/api/cibles/teide", None, &ilsa).await;
    assert_eq!(vues.corps[sup]["armee"], true, "{:?}", vues.corps);
    assert_eq!(vues.corps[&mine]["armee"], false);
    assert_eq!(vues.corps[&mine]["sorte"], "infrastructure");
    assert!(vues.corps["bastion:0"]["bastion"][0].is_string());

    let viser = |planete: &str, structure: &str| json!({ "cible": { "type": "structure", "planete": planete, "structure": structure } });
    let tirer = |structure: &str| {
        appel(
            Method::POST,
            "/api/tirer",
            Some(viser("teide", structure)),
            &ilsa,
        )
    };
    let recharger = || {
        modifier(&base, "Avant-poste d’Ilsa", |e| {
            let assaut = &moteur::donnees::donnees().flottes.combat.missiles.assaut[0];
            e.entrepot.insert(format!("lance_missiles:{assaut}"), 10.0);
        })
    };
    let r = tirer(sup).await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    // La salve est en vol, dans un emplacement de flotte : rien n'est encore touché.
    let vol = &r.corps["etat"]["flottes"][1]["tir"];
    assert_eq!(vol["cible"], sup, "{:?}", r.corps["etat"]["flottes"]);
    les_salves_arrivent(&base).await;
    let issue = au_journal(&base, "Avant-poste d’Ilsa", "structure_frappee").await["issue"].clone();
    let tires = issue["tires"].as_i64().unwrap();
    assert_eq!(issue["contremesures"], tires);
    let reste =
        "select coalesce(sum(nombre), 0) from contremesures_etat where structure = 'superviseur:0'";
    let n: f64 = sqlx::query_scalar(reste).fetch_one(&base).await.unwrap();
    assert_eq!(n, 6.0 - tires as f64);
    recharger().await;
    let r = tirer(&mine).await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    les_salves_arrivent(&base).await;
    let issue = au_journal(&base, "Avant-poste d’Ilsa", "structure_frappee").await["issue"].clone();
    assert_eq!(
        (&issue["contremesures"], &issue["interceptes"]),
        (&json!(0), &json!(0))
    );
    let ote = issue["structure_pct"].as_f64().unwrap();
    assert!((ote - 1.2 * tires as f64).abs() < 1e-6, "{ote}");
    // D1720 : le coup se voit aussitôt, même arrivé dans la seconde moitié de la seconde.
    sqlx::query(
        "update sabotages set arrivee_le = date_trunc('second', now()) + interval '900 ms' \
         where infrastructure is not null",
    )
    .execute(&base)
    .await
    .unwrap();
    let vues = appel(Method::GET, "/api/cibles/teide", None, &ilsa).await;
    assert!(vues.corps[&mine]["etat_pct"].as_f64().unwrap() < 99.0);
    recharger().await;
    let r = tirer("bastion:0").await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    les_salves_arrivent(&base).await;
    let issue = au_journal(&base, "Avant-poste d’Ilsa", "structure_frappee").await["issue"].clone();
    let laisse = issue["etat_pct"].as_f64().unwrap();
    // Le front de Teide compte le coup au passage suivant d'un de ses colons.
    appel(Method::GET, "/api/base", None, &vera).await;
    let vues = appel(Method::GET, "/api/cibles/teide", None, &ilsa).await;
    let bastion = vues.corps["bastion:0"]["etat_pct"].as_f64().unwrap();
    assert!(
        bastion < 100.0 && bastion >= laisse - 1e-6,
        "{bastion} {laisse}"
    );
    assert!(vues.corps[&mine]["etat_pct"].as_f64().unwrap() < 99.0);
    // PNN les annonce toutes les trois.
    let nouvelles: i64 = sqlx::query_scalar(
        "select count(*) from nouvelles where planete = 'teide' and genre = 'missiles'",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    assert_eq!(nouvelles, 3);
    // Ni chez soi, ni sur une structure qui n'existe pas.
    let chez_soi = Some(viser("aliare", "capitale"));
    let r = appel(Method::POST, "/api/tirer", chez_soi, &ilsa).await;
    assert!(r.statut.is_client_error());
    assert!(tirer("infra:rien").await.statut.is_client_error());

    // D1821 : la flotte attaque avec deux missiles à bord : ce qui reste au Superviseur part à leur rencontre.
    modifier(&base, "Avant-poste d’Ilsa", |e| {
        let m = &moteur::donnees::donnees().flottes.combat.missiles;
        let v = &mut e.flottes[0].vaisseaux[0];
        v.equipements.push(m.lanceur.clone());
        v.contenus
            .insert(m.lanceur.clone(), [(m.assaut[0].clone(), 2.0)].into());
    })
    .await;
    let attaque = json!({ "flotte": 0, "planete": "teide", "superviseur": 0 });
    let r = appel(Method::POST, "/api/saboter", Some(attaque), &ilsa).await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    // D1827 : elles partent à l'arrivée de la flotte, pas à son départ.
    let n: f64 = sqlx::query_scalar(reste).fetch_one(&base).await.unwrap();
    assert_eq!(n, 2.0);
    sqlx::query("update sabotages set arrivee_le = now() where not resolu")
        .execute(&base)
        .await
        .unwrap();
    let r = appel(Method::GET, "/api/base", None, &ilsa).await;
    let n: f64 = sqlx::query_scalar(reste).fetch_one(&base).await.unwrap();
    assert_eq!(n, 0.0);
    let combat = r.corps["etat"]["combats"]
        .as_array()
        .unwrap()
        .last()
        .unwrap();
    let contrees = combat["salves"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s.as_array().unwrap())
        .filter(|tir| tir["contremesure"].is_u64())
        .count();
    assert_eq!(contrees, 2, "{combat}");
}

/// D1837, D1840 : un Raider en escale voit, avec un détecteur de radar, ce que les Superviseurs voient autour de lui ; il trace sa
/// route, apprend ce qu'elle risque, et la suit, vers une colonie comme vers une structure de l'État. Sans détecteur : rien.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_raider_trace_sa_route(base: PgPool) {
    use moteur::types::Ligue;
    let banc = banc(base.clone());
    colon_de(&banc, "Vera", "teide").await;
    let ilsa = colon_de(&banc, "Ilsa", "aliare").await;
    modifier(&base, "Avant-poste de Vera", |e| {
        major(e);
        e.flottes.clear();
    })
    .await;
    modifier(&base, "Avant-poste d’Ilsa", |e| {
        pret_a_frapper(e);
        e.ligue = Some(Ligue::Raider);
    })
    .await;
    let appel = |methode: Method, chemin: &str, corps: Option<Value>| {
        let chemin = chemin.to_string();
        let (banc, ilsa) = (&banc, &ilsa);
        async move { banc.appel(methode, &chemin, corps, Some(ilsa)).await }
    };
    // Sans détecteur : rien à montrer.
    let r = appel(Method::GET, "/api/veille/teide", None).await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    assert_eq!(r.corps["sol"], json!([]));
    let flotte: Value =
        appel(Method::GET, "/api/base", None).await.corps["etat"]["flottes"][0].clone();
    let ville = flotte["saut"]["ville"].as_str().unwrap().to_string();
    let ici = moteur::donnees::donnees_de("teide");
    let depuis = ici.carte.villes[&ville];
    let par = moteur::trajets::ramener([depuis[0] + 260.0, depuis[1] + 180.0]);
    let vers_vera =
        |etapes: Value| json!({ "flotte": 0, "base": "Avant-poste de Vera", "etapes": etapes });
    let r = appel(Method::POST, "/api/raid/risque", Some(vers_vera(json!([])))).await;
    assert_eq!(r.corps["erreur"], "detecteur_requis");

    modifier(&base, "Avant-poste d’Ilsa", |e| {
        let v = &mut e.flottes[0].vaisseaux[0];
        v.equipements.push(moteur::flottes::RADAR.into());
        v.contenus.insert(
            moteur::flottes::RADAR.into(),
            [("detecteur_radar_1".to_string(), 1.0)].into(),
        );
    })
    .await;
    let r = appel(Method::GET, "/api/veille/teide", None).await;
    let portee = r.corps["detecteurs"][0]["portee_u"].as_f64().unwrap();
    for vue in ["sol", "air"] {
        let plages: Vec<u64> = r.corps[vue]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_u64().unwrap())
            .collect();
        assert_eq!(
            plages.iter().skip(1).step_by(2).sum::<u64>(),
            480 * 300,
            "{vue}"
        );
        let cases = |quoi: &dyn Fn(u64) -> bool| -> u64 {
            plages.chunks(2).filter(|p| quoi(p[0])).map(|p| p[1]).sum()
        };
        let montrees = cases(&|v| v != 255);
        let disque = std::f64::consts::PI * (portee / 10.0).powi(2);
        assert!(montrees as f64 > disque && (montrees as f64) < disque * 1.5);
        assert!(cases(&|v| v > 0 && v < 255) > 0, "{vue} : rien de vu");
        assert!(cases(&|v| v == 0) > 0, "{vue} : aucun couloir");
    }
    assert_eq!(r.corps["postes"], json!([]), "jamais les plateformes");
    // Chez soi, il ne sert à rien.
    let r = appel(Method::GET, "/api/veille/aliare", None).await;
    assert_eq!(r.corps["sol"], json!([]));

    // Une étape tout près : la même demande dit ce que risque la route, sur ce que le détecteur en connaît.
    let r = appel(
        Method::POST,
        "/api/raid/risque",
        Some(vers_vera(json!([par]))),
    )
    .await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    let pct = r.corps["chance_pct"].as_f64().unwrap();
    assert!((0.0..100.0).contains(&pct));
    let loin = moteur::trajets::ramener([depuis[0] + portee + 50.0, depuis[1]]);
    let r = appel(
        Method::POST,
        "/api/raid/risque",
        Some(vers_vera(json!([loin]))),
    )
    .await;
    assert_eq!(
        r.corps["entier"], false,
        "il ne sait rien au-delà de son champ"
    );
    let trop = vec![par; 9];
    let r = appel(
        Method::POST,
        "/api/raid/risque",
        Some(vers_vera(json!(trop))),
    )
    .await;
    assert!(r.statut.is_client_error());

    // Vers un Superviseur : la même route tracée, et le départ par ses étapes.
    let (rang, _) = ici
        .carte
        .superviseurs
        .iter()
        .enumerate()
        .max_by(|a, b| {
            let d = |p: &[f64; 2]| moteur::trajets::distance(depuis, *p);
            d(a.1).total_cmp(&d(b.1))
        })
        .unwrap();
    let cible = format!("superviseur:{rang}");
    let vers = json!({ "flotte": 0, "planete": "teide", "cible": cible, "etapes": [par] });
    let r = appel(Method::POST, "/api/raid/risque", Some(vers)).await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    let depart = json!({ "flotte": 0, "planete": "teide", "superviseur": rang, "cible": cible, "etapes": [par] });
    let r = appel(Method::POST, "/api/saboter", Some(depart)).await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    let raid = &r.corps["etat"]["flottes"][0]["saut"]["raid"];
    assert_eq!(raid["detour"], json!([par]), "{raid}");
    let duree = raid["arrivee"].as_i64().unwrap() - raid["depart"].as_i64().unwrap();
    let (arrivee, reste): (i64, i64) = sqlx::query_as(
        "select arrivee, extract(epoch from arrivee_le - now())::bigint from sabotages",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    assert_eq!(Some(arrivee), raid["arrivee"].as_i64());
    assert!((reste - duree).abs() <= 10, "{reste} contre {duree}");
}

/// D1838, D1839 : la colonie d'un Support qui a un bâtiment Radar voit toute sa planète : ce que voient les Superviseurs, et les
/// plateformes de tous les Supports. Les autres n'ont rien.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_support_veille_sur_toute_sa_planete(base: PgPool) {
    use moteur::types::{IdBatiment, Ligue};
    let banc = banc(base.clone());
    let vera = colon_de(&banc, "Vera", "teide").await;
    colon_de(&banc, "Tom", "teide").await;
    let lire = || async {
        banc.appel(Method::GET, "/api/veille/teide", None, Some(&vera))
            .await
            .corps
    };
    modifier(&base, "Avant-poste de Vera", |e| {
        major(e);
        e.ligue = Some(Ligue::Support);
    })
    .await;
    assert_eq!(lire().await["air"], json!([]), "sans bâtiment Radar");
    modifier(&base, "Avant-poste de Vera", |e| {
        e.installes.push(IdBatiment::Radar);
    })
    .await;
    modifier(&base, "Avant-poste de Tom", |e| {
        major(e);
        e.ligue = Some(Ligue::Support);
        let poste = |rayon_u, fin| moteur::metiers::Plateforme {
            point: [1_000.0, 1_200.0],
            radar: moteur::flottes::OBJET_RADAR.into(),
            fin,
            rayon_u,
        };
        e.plateformes = vec![
            poste(None, i64::MAX),
            poste(Some(280.0), i64::MAX),
            poste(None, 1),
        ];
    })
    .await;
    let r = lire().await;
    for vue in ["sol", "air"] {
        let hors = r[vue]
            .as_array()
            .unwrap()
            .iter()
            .step_by(2)
            .any(|v| v == 255);
        assert!(!hors && !r[vue].as_array().unwrap().is_empty(), "{vue}");
    }
    let postes = r["postes"].as_array().unwrap();
    let d = moteur::donnees::donnees();
    let rayons: Vec<f64> = postes
        .iter()
        .map(|p| p["rayon_u"].as_f64().unwrap())
        .collect();
    assert_eq!(
        rayons,
        [200.0 * d.metiers.support.radar.portee_x, 280.0],
        "la troisième est éteinte"
    );
    assert_eq!(postes[0]["base"], "Avant-poste de Tom");
    assert!(r["chances"]
        .as_array()
        .unwrap()
        .iter()
        .all(|c| c.as_f64() > Some(0.0)));
    modifier(&base, "Avant-poste de Vera", |e| {
        e.ligue = Some(Ligue::Logistic)
    })
    .await;
    assert_eq!(lire().await["air"], json!([]), "pas un Logistic");
}

/// D1804, D1840, D1844 : un Raider tire une salve sur le bouclier de la colonie visée, puis part par la route qu'il a tracée.
/// Un colon d'une autre ligue n'a ni la salve ni la route.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_raider_frappe_un_bouclier_puis_part(base: PgPool) {
    use moteur::types::Ligue;
    let banc = banc(base.clone());
    colon_de(&banc, "Vera", "teide").await;
    let ilsa = colon_de(&banc, "Ilsa", "aliare").await;
    modifier(&base, "Avant-poste de Vera", |e| {
        major(e);
        e.flottes.clear();
        e.dome = vec!["gen_bouclier_1".into()];
        e.bouclier = true;
        e.bouclier_pv = moteur::dome::pv_max(e.donnees(), e);
        // D1817 : deux contre-mesures dans le Périmètre.
        e.contremesures = [("contremesure_2".to_string(), 2.0)].into();
    })
    .await;
    modifier(&base, "Avant-poste d’Ilsa", pret_a_frapper).await;
    let agir = |chemin: &str, corps: Value| {
        let chemin = chemin.to_string();
        let (banc, ilsa) = (&banc, &ilsa);
        async move {
            banc.appel(Method::POST, &chemin, Some(corps), Some(ilsa))
                .await
        }
    };
    let etape = [1_200.0, 900.0];
    let raid = json!({ "flotte": 0, "base": "Avant-poste de Vera", "etapes": [etape] });
    let salve =
        json!({ "cible": { "type": "colonie", "base": "Avant-poste de Vera", "sur": "bouclier" } });
    for (chemin, corps) in [
        ("/api/raid/risque", &raid),
        ("/api/tirer", &salve),
        ("/api/raid", &raid),
    ] {
        let r = agir(chemin, corps.clone()).await;
        assert_eq!(r.corps["erreur"], "ligue_requise", "{chemin}");
    }
    modifier(&base, "Avant-poste d’Ilsa", |e| {
        e.ligue = Some(Ligue::Raider)
    })
    .await;

    // Sa flotte en escale voit la défense de la colonie.
    let r = banc
        .appel(Method::GET, "/api/colonies/teide", None, Some(&ilsa))
        .await;
    let vus = &r.corps["colonies"][0]["defense"]["bouclier"];
    let plein = vus[0].as_f64().unwrap();
    assert!(plein > 0.0, "{:?}", r.corps);
    assert_eq!(r.corps["colonies"][0]["defense"]["contremesures"], true);

    let r = agir("/api/tirer", salve.clone()).await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    les_salves_arrivent(&base).await;
    let issue = au_journal(&base, "Avant-poste d’Ilsa", "frappe_menee").await["issue"].clone();
    let ote = issue["bouclier_pv"].as_f64().unwrap();
    assert!(ote > 0.0 && ote <= plein, "{ote} sur {plein}");
    // D1817 : le système contre-mesure de Vera a tiré ses deux missiles ; elle l'apprend, et il est à sec.
    assert_eq!(issue["contremesures"], 2);
    let chez_elle: Value =
        sqlx::query_scalar("select etat from bases where nom = 'Avant-poste de Vera'")
            .fetch_one(&base)
            .await
            .unwrap();
    assert!(chez_elle.get("contremesures").is_none());
    let note = chez_elle["journal"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["quoi"]["type"] == "frappe_subie")
        .expect("la salve est au journal");
    assert_eq!(note["quoi"]["a_sec"], true);
    // D1816 : pas de Gen II dans le silo.
    let mut gen_2 = salve.clone();
    gen_2["generation"] = json!(2);
    let r = agir("/api/tirer", gen_2).await;
    assert!(r.statut.is_client_error());
    // Sur une couvée de sa planète : elle perd de la santé, pour tous les colons.
    modifier(&base, "Avant-poste d’Ilsa", |e| {
        let assaut = &moteur::donnees::donnees().flottes.combat.missiles.assaut[0];
        e.entrepot.insert(format!("lance_missiles:{assaut}"), 10.0);
    })
    .await;
    let r = agir(
        "/api/tirer",
        json!({ "cible": { "type": "couvee", "ruche": 0 } }),
    )
    .await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    les_salves_arrivent(&base).await;
    let pct = au_journal(&base, "Avant-poste d’Ilsa", "couvee_frappee").await["pct"]
        .as_f64()
        .unwrap();
    let sante: f64 =
        sqlx::query_scalar("select sante from couvees where planete = 'aliare' and ruche = 0")
            .fetch_one(&base)
            .await
            .unwrap();
    assert!(
        pct > 0.0 && (100.0 * (1.0 - sante) - pct).abs() < 1.0,
        "{pct} {sante}"
    );
    // D1844 : chaque salve prend un emplacement de flotte ; quand ils sont tous pris, plus aucune ne part.
    let mut derniere = String::new();
    for _ in 0..8 {
        modifier(&base, "Avant-poste d’Ilsa", |e| {
            let assaut = &moteur::donnees::donnees().flottes.combat.missiles.assaut[0];
            e.entrepot.insert(format!("lance_missiles:{assaut}"), 10.0);
        })
        .await;
        let r = agir("/api/tirer", salve.clone()).await;
        if r.statut != StatusCode::OK {
            derniere = r.corps["erreur"].as_str().unwrap_or_default().to_string();
            break;
        }
    }
    assert_eq!(derniere, "aucun_emplacement");

    let r = agir("/api/raid", raid).await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    assert_eq!(
        r.corps["etat"]["flottes"][0]["saut"]["raid"]["detour"],
        json!([etape])
    );
}

/// D1845 : le Support voit une salve en hyperespace, tire ses missiles courte distance dessus et en abat ; il frappe aussi une
/// flotte en route, et une horde. Ni l'une ni l'autre ne se commande plus une fois partie.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_support_tire_ses_courtes_distances(base: PgPool) {
    let banc = banc(base.clone());
    garnir_les_tresors(&base).await;
    let (vera, ilsa) = raider_et_support(&banc, &base, (4, 1)).await;
    let d = moteur::donnees::donnees();
    let charger = || {
        modifier(&base, "Avant-poste de Vera", |e| {
            let courte = &moteur::donnees::donnees().flottes.combat.missiles.courte[1];
            if !e.connecte(moteur::types::IdBatiment::LanceMissiles) {
                e.installes.push(moteur::types::IdBatiment::LanceMissiles);
            }
            e.entrepot.insert(format!("lance_missiles:{courte}"), 10.0);
        })
    };
    modifier(&base, "Avant-poste de Vera", |e| {
        e.batiments
            .get_mut(&moteur::types::IdBatiment::Spatioport)
            .unwrap()
            .niveau = 60;
    })
    .await;
    colon_de(&banc, "Tom", "teide").await;
    modifier(&base, "Avant-poste de Tom", |e| {
        major(e);
        e.dome = vec!["gen_bouclier_1".into()];
        e.bouclier = true;
        e.bouclier_pv = moteur::dome::pv_max(e.donnees(), e);
    })
    .await;
    charger().await;
    let appel = |methode: Method, chemin: &str, corps: Option<Value>, qui: &str| {
        let (banc, chemin, qui) = (&banc, chemin.to_string(), qui.to_string());
        async move { banc.appel(methode, &chemin, corps, Some(&qui)).await }
    };
    let tirer = |cible: Value, qui: &str| {
        appel(
            Method::POST,
            "/api/tirer",
            Some(json!({ "cible": cible })),
            qui,
        )
    };
    // Sur la colonie d'un autre : la prime se paie.
    let chez_tom = json!({ "type": "colonie", "base": "Avant-poste de Tom", "sur": "bouclier" });
    let r = tirer(chez_tom.clone(), &ilsa).await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    let id: i64 = sqlx::query_scalar("select id from tirs")
        .fetch_one(&base)
        .await
        .unwrap();
    // En hyperespace : tous les colons des deux planètes la voient, sans savoir ce qu'elle vise.
    let vues = appel(Method::GET, "/api/menaces", None, &vera).await;
    let m = vues.corps["missiles"][0].clone();
    assert_eq!(m["id"].as_i64(), Some(id), "{:?}", vues.corps);
    assert!(m["point"].is_null() && m["cible"].is_null(), "{m}");
    let nombre = m["nombre"].as_i64().unwrap();
    let siennes = appel(Method::GET, "/api/menaces", None, &ilsa).await;
    assert_eq!(siennes.corps["missiles"], json!([]));

    // Un Raider n'a pas de courte distance ; le Support n'a pas de longue.
    let sur_elle = json!({ "type": "missiles", "tir": id });
    assert!(tirer(sur_elle.clone(), &ilsa)
        .await
        .statut
        .is_client_error());
    let retour = json!({ "type": "colonie", "base": "Avant-poste d’Ilsa", "sur": "bouclier" });
    assert_eq!(tirer(retour, &vera).await.corps["erreur"], "ligue_requise");
    // Pour l'essai, elle passe au-dessus de la colonie de Vera.
    let ici: moteur::donnees::Point = {
        let e: Value =
            sqlx::query_scalar("select etat from bases where nom = 'Avant-poste de Vera'")
                .fetch_one(&base)
                .await
                .unwrap();
        let e: moteur::etat::EtatBase = serde_json::from_value(e).unwrap();
        e.position(d)
    };
    sqlx::query("update tirs set x = $1, y = $2, depuis_x = $1 + 600, depuis_y = $2")
        .bind(ici[0])
        .bind(ici[1])
        .execute(&base)
        .await
        .unwrap();
    let r = tirer(sur_elle, &vera).await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    let mien = &r.corps["etat"]["flottes"][1]["tir"];
    assert_eq!(mien["courte"], true, "{:?}", r.corps["etat"]["flottes"]);
    let arrivees: Vec<(bool, i64)> = sqlx::query_as("select courte, arrivee from tirs order by id")
        .fetch_all(&base)
        .await
        .unwrap();
    assert!(
        arrivees[1].0 && arrivees[1].1 < arrivees[0].1,
        "{arrivees:?}"
    );
    let avant = r.corps["etat"]["tx"].as_i64().unwrap();
    les_salves_arrivent(&base).await;
    let n = au_journal(&base, "Avant-poste de Vera", "tir_court").await;
    let abattus = n["touches"].as_f64().unwrap();
    assert_eq!(n["contre"], "missiles");
    assert!(abattus >= 1.0, "{n}");
    assert_eq!(n["reste"].as_f64().unwrap(), nombre as f64 - abattus);
    assert_eq!(
        n["tx"].as_i64().unwrap(),
        abattus as i64 * d.metiers.support.tir.prime_missile_tx[0]
    );
    let r = appel(Method::GET, "/api/base", None, &vera).await;
    assert!(r.corps["etat"]["tx"].as_i64().unwrap() >= avant + n["tx"].as_i64().unwrap());
    let vu = au_journal(&base, "Avant-poste d’Ilsa", "missiles_abattus").await;
    assert_eq!(vu["par"], "Avant-poste de Vera");
    if n["reste"] == 0.0 {
        au_journal(&base, "Avant-poste de Tom", "salve_arretee").await;
    } else {
        let menee = au_journal(&base, "Avant-poste d’Ilsa", "frappe_menee").await;
        assert_eq!(menee["issue"]["tires"], n["reste"].as_f64().unwrap() as i64);
    }

    // Une flotte en route vers un Superviseur.
    charger().await;
    // D2018 : ses munitions ne pèsent plus à son Stockage ; un chargement lui garde l'allure d'avant, qu'un missile rattrape.
    modifier(&base, "Avant-poste d’Ilsa", |e| {
        e.flottes[0].soute.insert("ferrite".into(), 1_200.0);
    })
    .await;
    let attaque = json!({ "flotte": 0, "planete": "teide", "superviseur": 0 });
    let r = appel(Method::POST, "/api/saboter", Some(attaque), &ilsa).await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    // Le Superviseur est à deux pas de la colonie de Vera.
    let vues = appel(Method::GET, "/api/menaces", None, &vera).await;
    let raid = vues.corps["menaces"][0]["id"].as_i64().unwrap();
    let vise: moteur::donnees::Point =
        serde_json::from_value(vues.corps["menaces"][0]["point"].clone()).unwrap();
    let r = tirer(json!({ "type": "flotte", "raid": raid }), &vera).await;
    if moteur::trajets::distance(ici, vise) > 900.0 {
        assert_eq!(r.corps["erreur"], "tir_hors_de_portee");
        sqlx::query(
            "insert into tirs (tireur, courte, planete, cible, nom, generation, nombre, depuis_x, depuis_y, x, y, \
             depart, entree, arrivee) select id, true, 'teide', 'raid:' || $1, 'x', 2, 4, 0, 0, 0, 0, 0, 0, 0 \
             from bases where nom = 'Avant-poste de Vera'",
        )
        .bind(raid.to_string())
        .execute(&base)
        .await
        .unwrap();
    } else {
        assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    }
    les_salves_arrivent(&base).await;
    let n = au_journal(&base, "Avant-poste de Vera", "tir_court").await;
    assert_eq!(n["contre"], "flotte");
    let points = n["touches"].as_f64().unwrap();
    assert!(points > 0.0 && n["tx"].as_i64().unwrap() > 0, "{n}");
    let vu = au_journal(&base, "Avant-poste d’Ilsa", "flotte_frappee").await;
    assert!((vu["points"].as_f64().unwrap() - points).abs() < 1e-6);
    let r = appel(Method::GET, "/api/base", None, &ilsa).await;
    let vehicules = r.corps["etat"]["flottes"][0]["vaisseaux"]
        .as_array()
        .unwrap();
    let perdus: f64 = vehicules
        .iter()
        .map(|v| v["degats_pct"].as_f64().unwrap())
        .sum();
    assert!(perdus >= points - 1.0, "{perdus} {points}");

    // Une horde en marche.
    charger().await;
    let maintenant = chrono_s();
    let chemin = [[ici[0], ici[1], 0.0], [ici[0] + 100.0, ici[1], 100.0]];
    let horde: i64 = sqlx::query_scalar(
        "insert into hordes (planete, ruche, cible, aerienne, unites, chemin, depart, arrivee, appliquee) \
         values ('teide', 0, 'bastion:0', false, '[[\"gru\", 30]]', $1::jsonb, $2, $3, false) returning id",
    )
    .bind(serde_json::to_string(&chemin).unwrap())
    .bind(maintenant - 60)
    .bind(maintenant + 3_600)
    .fetch_one(&base)
    .await
    .unwrap();
    let r = tirer(json!({ "type": "horde", "horde": horde }), &vera).await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    les_salves_arrivent(&base).await;
    let n = au_journal(&base, "Avant-poste de Vera", "tir_court").await;
    assert_eq!(n["contre"], "horde");
    let tuees = n["touches"].as_f64().unwrap();
    assert!((5.0..30.0).contains(&tuees), "{n}");
    let unites: Value = sqlx::query_scalar("select unites from hordes where id = $1")
        .bind(horde)
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!(unites[0][1].as_f64().unwrap(), 30.0 - tuees);
}

/// Une flotte de `n` Buggys complets, armés de `tourelles` tourelles chacun.
fn buggys(point: moteur::donnees::Point, n: usize, tourelles: f64) -> moteur::flottes::Flotte {
    let mut f = flotte_a(
        point,
        "buggy",
        &[("carburant", 400.0), ("munitions_normale", 600.0)],
    );
    let v = &mut f.vaisseaux[0];
    for (equipement, objet, n) in [
        ("veh_poste", "ia_bord", 1.0),
        ("veh_generateur", "cellule_energie", 3.0),
        ("veh_moteur", "moteur_m4", 1.0),
        ("veh_combat", "tourelle_normale_1", tourelles),
    ] {
        if !v.equipements.iter().any(|x| x == equipement) {
            v.equipements.push(equipement.into());
        }
        v.contenus
            .insert(equipement.into(), [(objet.to_string(), n)].into());
    }
    let modele = f.vaisseaux[0].clone();
    f.vaisseaux = vec![modele; n];
    f
}

/// D2034 : le Trésor encaisse ce que le colon a payé à l'État et lui paie ses primes, dans la limite de sa caisse ; lire la
/// base les montre sans rien débiter, et le total ne bouge jamais.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn le_tresor_encaisse_et_paie_les_primes(base: PgPool) {
    let banc = banc(base.clone());
    let vera = colon_de(&banc, "Vera", "teide").await;
    sqlx::query("insert into tresor (planete, tx) values ('teide', 100) on conflict (planete) do update set tx = 100")
        .execute(&base)
        .await
        .unwrap();
    modifier(&base, "Avant-poste de Vera", |e| {
        major(e);
        e.tx = 1_000;
        e.taxes_tresor = [("teide".to_string(), 150)].into();
        e.primes_dues = [("prime".to_string(), 300)].into();
    })
    .await;
    let caisse = || async {
        sqlx::query_scalar::<_, i64>("select tx from tresor where planete = 'teide'")
            .fetch_one(&base)
            .await
            .unwrap()
    };
    let lu = banc
        .appel(Method::GET, "/api/base", None, Some(&vera))
        .await;
    assert_eq!(lu.corps["etat"]["tx"], 1_100);
    assert_eq!(lu.corps["etat"]["primes_dues"]["prime"], 200);
    assert_eq!(caisse().await, 100, "lire ne débite rien");
    let ordre = lu.corps["etat"]["centrale"]["priorites"].clone();
    for (tx, dues, reste) in [
        (1_100, json!(200), 150),
        (1_250, json!(50), 0),
        (1_250, json!(50), 0),
    ] {
        let r = banc
            .appel(
                Method::POST,
                "/api/base/action",
                Some(json!({ "type": "ordre_combustibles", "ordre": ordre })),
                Some(&vera),
            )
            .await;
        assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
        assert_eq!(r.corps["etat"]["tx"], tx);
        assert_eq!(r.corps["etat"]["primes_dues"]["prime"], dues);
        assert_eq!(caisse().await, reste);
    }
}

/// Sans la dotation de départ.
async fn vider_les_tresors(base: &PgPool) {
    for requete in ["delete from tresor", "delete from tresor_mouvements"] {
        sqlx::query(requete).execute(base).await.unwrap();
    }
}

/// D2034 : de quoi payer les primes : le Trésor de chaque planète ouverte.
async fn garnir_les_tresors(base: &PgPool) {
    for planete in moteur::donnees::PLANETES_OUVERTES {
        sqlx::query("insert into tresor (planete, tx) values ($1, 100000) on conflict (planete) do update set tx = 100000")
            .bind(planete)
            .execute(base)
            .await
            .unwrap();
    }
}

/// Ilsa, d'Aliare, Major, avec une flotte en escale à Port-Séléné (Teide) ; Vera, de Teide, Support, une flotte chez elle.
async fn raider_et_support(
    banc: &Banc,
    base: &PgPool,
    (siens, les_notres): (usize, usize),
) -> (String, String) {
    use moteur::types::Ligue;
    let vera = colon_de(banc, "Vera", "teide").await;
    let ilsa = colon_de(banc, "Ilsa", "aliare").await;
    modifier(base, "Avant-poste de Vera", |e| {
        major(e);
        e.ligue = Some(Ligue::Support);
        // Déjà près du Superviseur que visent les attaques.
        let point = moteur::superviseurs::structures(e.donnees())[0].1;
        e.flottes = vec![buggys(point, les_notres, 3.0)];
    })
    .await;
    modifier(base, "Avant-poste d’Ilsa", |e| {
        pret_a_frapper(e);
        e.ligue = Some(Ligue::Raider);
        let saut = e.flottes[0].saut.clone();
        e.flottes = vec![buggys([0.0, 0.0], siens, 2.0)];
        e.flottes[0].saut = saut;
    })
    .await;
    (vera, ilsa)
}

/// D1827 : une attaque sur un Superviseur se voit en route et s'intercepte ; la flotte tombée en chemin ne l'abîme pas, PNN nomme
/// celui qui l'a arrêtée, et la ligue Support le paie.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn une_attaque_sur_l_etat_s_intercepte(base: PgPool) {
    let banc = banc(base.clone());
    garnir_les_tresors(&base).await;
    let (vera, ilsa) = raider_et_support(&banc, &base, (1, 6)).await;
    let appel = |methode: Method, chemin: &str, corps: Option<Value>, qui: &str| {
        let (banc, chemin, qui) = (&banc, chemin.to_string(), qui.to_string());
        async move { banc.appel(methode, &chemin, corps, Some(&qui)).await }
    };
    let attaque = json!({ "flotte": 0, "planete": "teide", "superviseur": 0 });
    let r = appel(Method::POST, "/api/saboter", Some(attaque.clone()), &ilsa).await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    // Rien n'est joué au départ, et PNN n'annonce rien.
    let (id, degats, resolu): (i64, f64, bool) =
        sqlx::query_as("select id, degats, resolu from sabotages")
            .fetch_one(&base)
            .await
            .unwrap();
    assert_eq!((degats, resolu), (0.0, false));
    let nouvelles = "select count(*) from nouvelles where genre in ('sabotage', 'defense')";
    let n: i64 = sqlx::query_scalar(nouvelles)
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!(n, 0);

    let vues = appel(Method::GET, "/api/menaces", None, &vera).await;
    let m = &vues.corps["menaces"][0];
    assert_eq!(m["id"].as_i64(), Some(-id), "{:?}", vues.corps);
    assert_eq!(m["structure"], "superviseur:0");
    assert_eq!(m["mienne"], false);
    let vues = appel(Method::GET, "/api/menaces", None, &ilsa).await;
    assert_eq!(vues.corps["menaces"], json!([]));

    let chasse = json!({ "raid": -id, "flotte": 0 });
    let r = appel(
        Method::POST,
        "/api/intercepter",
        Some(chasse.clone()),
        &ilsa,
    )
    .await;
    assert!(r.statut.is_client_error());
    let r = appel(Method::POST, "/api/intercepter", Some(chasse), &vera).await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    let poursuite = &r.corps["etat"]["flottes"][0]["poursuite"];
    assert_eq!(poursuite["cible"], "superviseur:0");
    let vues = appel(Method::GET, "/api/menaces", None, &vera).await;
    assert_eq!(vues.corps["menaces"][0]["poursuivants"], json!([0]));

    let avant = r.corps["etat"]["tx"].as_i64().unwrap();
    sqlx::query("update interceptions set rencontre = extract(epoch from now())::bigint - 1")
        .execute(&base)
        .await
        .unwrap();
    let r = appel(Method::GET, "/api/base", None, &vera).await;
    let combat = r.corps["etat"]["combats"]
        .as_array()
        .unwrap()
        .last()
        .unwrap();
    let issue = &combat["interception"];
    assert_eq!(issue["cible"], "superviseur:0");
    assert_eq!(issue["pillard_detruit"], true, "{issue}");
    let prime = issue["prime_ligue_tx"].as_i64().unwrap();
    assert!(prime > 0);
    assert!(r.corps["etat"]["tx"].as_i64().unwrap() >= avant + prime);

    let (degats, resolu): (f64, bool) = sqlx::query_as("select degats, resolu from sabotages")
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!((degats, resolu), (0.0, true));
    let (genre, qui, cible): (String, Option<String>, String) =
        sqlx::query_as("select genre, defenseur, cible from nouvelles order by id desc limit 1")
            .fetch_one(&base)
            .await
            .unwrap();
    assert_eq!(genre, "defense");
    assert_eq!(qui.as_deref(), Some("Avant-poste de Vera"));
    assert_eq!(cible, "superviseur:0");
    let r = appel(Method::GET, "/api/superviseurs/teide", None, &ilsa).await;
    assert_eq!(r.corps["etats"][0]["pct"], 100.0);
    // La flotte d'Ilsa est rapatriée.
    let r = appel(Method::GET, "/api/base", None, &ilsa).await;
    assert!(r.corps["etat"]["flottes"][0]["saut"].is_null());
}

/// D1714 : Ilsa part alors que Vera poursuit son attaque sur un Superviseur (D1827), que l'opération de la semaine et les
/// nouvelles la nomment, et qu'une salve de Vera vole vers sa base : la flotte et la salve de Vera sont rendues, son nom oublié.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_attaquant_de_l_etat_qui_part_rend_ses_poursuivants(base: PgPool) {
    let banc = banc(base.clone());
    let (vera, ilsa) = raider_et_support(&banc, &base, (1, 6)).await;
    let attaque = json!({ "flotte": 0, "planete": "teide", "superviseur": 0 });
    let r = banc
        .appel(Method::POST, "/api/saboter", Some(attaque), Some(&ilsa))
        .await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    let id: i64 = sqlx::query_scalar("select id from sabotages")
        .fetch_one(&base)
        .await
        .unwrap();
    let chasse = json!({ "raid": -id, "flotte": 0 });
    let r = banc
        .appel(Method::POST, "/api/intercepter", Some(chasse), Some(&vera))
        .await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    assert!(r.corps["etat"]["flottes"][0]["poursuite"].is_object());

    // Un coup d'Ilsa déjà porté, qui compte toujours après elle.
    for requete in [
        "insert into sabotages (attaquant, flotte, planete, superviseur, arrivee, arrivee_le, degats, resolu) \
         select id, 0, 'teide', 1, 1, now() - interval '1 hour', 12, true from bases where nom = 'Avant-poste d’Ilsa'",
        "insert into nouvelles (planete, genre, pillard, origine, paru_le, defenseur) \
         values ('aliare', 'defense', 'Avant-poste de Vera', 'teide', now(), 'Avant-poste d’Ilsa')",
        "insert into operations (semaine, planete, visee, cible, objectif) \
         values (1, 'teide', 'aliare', 'superviseur:0', 100)",
        "insert into gestes_operation (semaine, planete, base, camp, geste, valeur, points, contre) \
         select 1, 'teide', id, 'defense', 'ote', 10, 10, 'Avant-poste d’Ilsa' from bases where nom = 'Avant-poste de Vera'",
        "insert into tirs (tireur, courte, planete, cible, nom, sur, generation, nombre, depuis_x, depuis_y, x, y, depart, \
         entree, arrivee) select v.id, false, 'aliare', 'base:' || i.id, i.nom, 'bouclier', 1, 2, 0, 0, 10, 10, 1, 2, \
         extract(epoch from now())::bigint + 3600 from bases v, bases i \
         where v.nom = 'Avant-poste de Vera' and i.nom = 'Avant-poste d’Ilsa'",
    ] {
        sqlx::query(requete)
            .execute(&base)
            .await
            .unwrap_or_else(|e| panic!("{requete} : {e}"));
    }

    let fait = supprimer(&banc, &ilsa, MDP).await;
    assert_eq!(fait.statut, StatusCode::OK, "{:?}", fait.corps);
    let r = banc
        .appel(Method::GET, "/api/base", None, Some(&vera))
        .await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    assert!(r.corps["etat"]["flottes"][0]["poursuite"].is_null());
    au_journal(&base, "Avant-poste de Vera", "pillard_echappe").await;
    let restent: (i64, i64, f64) = sqlx::query_as(
        "select (select count(*) from interceptions), (select count(*) from sabotages where not resolu), \
         (select sum(degats) from sabotages where attaquant is null)",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    assert_eq!(restent, (0, 0, 12.0));
    let nomment: i64 = sqlx::query_scalar(
        "select (select count(*) from nouvelles where defenseur is not null) \
         + (select count(*) from gestes_operation where contre is not null)",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    assert_eq!(nomment, 0);
    // Les pages qui lisent ces registres répondent toujours.
    for page in ["/api/menaces", "/api/superviseurs/teide", "/api/operation"] {
        let r = banc.appel(Method::GET, page, None, Some(&vera)).await;
        assert_eq!(r.statut, StatusCode::OK, "{page} : {:?}", r.corps);
    }

    // La salve arrive là où il n'y a plus personne : elle se perd.
    les_salves_arrivent(&base).await;
    au_journal(&base, "Avant-poste de Vera", "tir_perdu").await;
    let en_vol: i64 = sqlx::query_scalar("select count(*) from tirs where not resolu")
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!(en_vol, 0);
}

/// D1827 : la flotte en route vers une structure peut faire demi-tour ; elle rentre à son escale sans l'avoir abîmée.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn une_attaque_sur_l_etat_fait_demi_tour(base: PgPool) {
    let banc = banc(base.clone());
    let (vera, ilsa) = raider_et_support(&banc, &base, (1, 1)).await;
    let attaque =
        json!({ "flotte": 0, "planete": "teide", "superviseur": 0, "cible": "bastion:0" });
    let r = banc
        .appel(Method::POST, "/api/saboter", Some(attaque), Some(&ilsa))
        .await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    let r = banc
        .appel(
            Method::POST,
            "/api/demi-tour",
            Some(json!({ "flotte": 0 })),
            Some(&ilsa),
        )
        .await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    sqlx::query("update sabotages set arrivee_le = now() - interval '1 second'")
        .execute(&base)
        .await
        .unwrap();
    let r = banc
        .appel(Method::GET, "/api/base", None, Some(&vera))
        .await;
    assert_eq!(r.statut, StatusCode::OK);
    let (degats, resolu): (f64, bool) = sqlx::query_as("select degats, resolu from sabotages")
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!((degats, resolu), (0.0, true));
    let r = banc
        .appel(Method::GET, "/api/base", None, Some(&ilsa))
        .await;
    let f = &r.corps["etat"]["flottes"][0];
    assert_eq!(f["saut"]["ville"], "port_selene");
    assert!(f["saut"]["raid"].is_null());
    assert_eq!(f["vaisseaux"][0]["degats_pct"].as_f64().unwrap_or(0.0), 0.0);
}

/// D1828 : une flotte du Support arrivée au Superviseur après le départ de l'attaque, mais avant elle, se bat avec lui : il
/// perd moins, elle garde ses dégâts, revoit le combat, et sa ligue la paie.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_renfort_arrive_a_temps_compte_et_se_paie(base: PgPool) {
    let banc = banc(base.clone());
    let (vera, ilsa) = raider_et_support(&banc, &base, (8, 3)).await;
    let attaquer = || async {
        let attaque = json!({ "flotte": 0, "planete": "teide", "superviseur": 0 });
        let r = banc
            .appel(Method::POST, "/api/saboter", Some(attaque), Some(&ilsa))
            .await;
        assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    };
    let arriver = || async {
        sqlx::query("update sabotages set arrivee_le = now() where not resolu")
            .execute(&base)
            .await
            .unwrap();
        // L'horloge du serveur la joue, sans personne en jeu.
        assert_eq!(serveur::attaques::avancer(&base).await.unwrap(), 1);
        assert_eq!(serveur::attaques::avancer(&base).await.unwrap(), 0);
        let d: f64 = sqlx::query_scalar("select degats from sabotages order by id desc limit 1")
            .fetch_one(&base)
            .await
            .unwrap();
        d
    };
    attaquer().await;
    let point = moteur::superviseurs::structures(moteur::donnees::donnees())[0].1;
    modifier(&base, "Avant-poste de Vera", |e| {
        e.flottes[0].position = point;
        e.flottes[0].couverture = Some(moteur::couvertures::Couverture {
            base: "superviseur:0".into(),
            nom: "Superviseur 1".into(),
            point,
            combattu: false,
            structure: true,
        });
    })
    .await;
    sqlx::query(
        "insert into soutiens (couvreur, flotte, planete, structure) \
         select id, 0, 'teide', 'superviseur:0' from bases where nom = 'Avant-poste de Vera'",
    )
    .execute(&base)
    .await
    .unwrap();
    let avec = arriver().await;
    let r = banc
        .appel(Method::GET, "/api/base", None, Some(&vera))
        .await;
    let etat = &r.corps["etat"];
    let combat = etat["combats"].as_array().unwrap().last().unwrap();
    let vu = &combat["structure"]["soutien"];
    assert_eq!(vu["attaquant"], "Avant-poste d’Ilsa", "{combat}");
    assert_eq!(vu["nombre"], 3);
    assert!(vu["epargnes"].as_f64().unwrap() > 0.0, "{vu}");
    assert!(vu["otes"].as_f64().unwrap() > 0.0, "{vu}");
    assert!(vu["prime_tx"].as_i64().unwrap() > 0, "{vu}");
    let journal = etat["journal"].as_array().unwrap();
    for genre in ["prime_defense", "couverture_combat"] {
        assert!(
            journal
                .iter()
                .any(|m| m["quoi"]["type"] == genre && m["quoi"]["base"] == "superviseur:0"),
            "{genre}"
        );
    }
    let blessee = etat["flottes"][0]["vaisseaux"]
        .as_array()
        .unwrap()
        .iter()
        .any(|v| v["degats_pct"].as_f64().unwrap_or(0.0) > 0.0);
    assert!(blessee);
    // Ilsa retrouve sa flotte à son escale, et son rapport.
    let r = banc
        .appel(Method::GET, "/api/base", None, Some(&ilsa))
        .await;
    assert!(r.corps["etat"]["flottes"][0]["saut"]["raid"].is_null());
    let sien = r.corps["etat"]["combats"]
        .as_array()
        .unwrap()
        .last()
        .unwrap();
    assert!(sien["structure"]["soutien"].is_null());
    assert!((sien["structure"]["degats_pct"].as_f64().unwrap() - avec).abs() < 1e-9);

    // Sans elle, le même Superviseur en perd plus.
    sqlx::query("delete from soutiens")
        .execute(&base)
        .await
        .unwrap();
    modifier(&base, "Avant-poste d’Ilsa", |e| {
        for v in &mut e.flottes[0].vaisseaux {
            v.degats_pct = 0.0;
        }
        e.flottes[0].soute.insert("munitions_normale".into(), 600.0);
    })
    .await;
    attaquer().await;
    let sans = arriver().await;
    assert!(avec < sans, "{avec} contre {sans}");
}

/// L'heure, en secondes.
fn chrono_s() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64
}

/// Ouvre les opérations de cette semaine, et les règle pour l'essai : Aliare vise le Superviseur 1 de Teide.
async fn operation_sur_teide(base: &PgPool, objectif: f64) {
    serveur::operations::horloge(base).await.unwrap();
    let n: i64 = sqlx::query_scalar("select count(*) from operations where reussie is null")
        .fetch_one(base)
        .await
        .unwrap();
    assert_eq!(n, 3);
    sqlx::query(
        "update operations set cible = 'superviseur:0', objectif = $1, \
         visee = case planete when 'aliare' then 'teide' when 'teide' then 'celean' else 'aliare' end",
    )
    .bind(objectif)
    .execute(base)
    .await
    .unwrap();
}

/// D1829 : l'opération de la semaine compte les dégâts du Raider, paie ses étoiles une seule fois, et l'objectif atteint donne la
/// somme au Trésor de sa planète, une fois ; chaque colon la lit de son côté.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn l_operation_de_la_semaine_se_gagne_ensemble(base: PgPool) {
    let banc = banc(base.clone());
    garnir_les_tresors(&base).await;
    let (vera, ilsa) = raider_et_support(&banc, &base, (8, 1)).await;
    let regles = &moteur::donnees::donnees().operation;
    operation_sur_teide(&base, 1_000.0).await;
    let page = |qui: &str| {
        let (banc, qui) = (&banc, qui.to_string());
        async move {
            let r = banc
                .appel(Method::GET, "/api/operation", None, Some(&qui))
                .await;
            assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
            r.corps
        }
    };
    let caisse = |planete: &'static str| {
        let base = base.clone();
        async move {
            let tx: Option<i64> = sqlx::query_scalar("select tx from tresor where planete = $1")
                .bind(planete)
                .fetch_optional(&base)
                .await
                .unwrap();
            tx.unwrap_or(0)
        }
    };
    let tx_de = |qui: &str| {
        let (banc, qui) = (&banc, qui.to_string());
        async move {
            let r = banc.appel(Method::GET, "/api/base", None, Some(&qui)).await;
            r.corps["etat"]["tx"].as_i64().unwrap()
        }
    };
    let vu = page(&ilsa).await;
    assert_eq!(vu["attaque"]["visee"], "teide");
    assert_eq!(vu["attaque"]["cible"], "superviseur:0");
    assert_eq!(vu["attaque"]["degats"], 0.0);
    assert_eq!(vu["attaque"]["en_route"], 0);
    assert_eq!(vu["defense"]["attaquante"], "celean");
    assert_eq!(page(&vera).await["defense"]["attaquante"], "aliare");

    let attaque = json!({ "flotte": 0, "planete": "teide", "superviseur": 0 });
    let r = banc
        .appel(Method::POST, "/api/saboter", Some(attaque), Some(&ilsa))
        .await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    // Sa planète compte sa flotte en route ; celle d'en face ne la voit pas ici.
    assert_eq!(page(&ilsa).await["attaque"]["en_route"], 1);
    assert_eq!(page(&vera).await["defense"]["en_route"], 0);
    // Elle a déjà presque sa première étoile : cette attaque la lui donne.
    let deja = regles.etoiles.paliers[0] - 1.0;
    sqlx::query(
        "insert into gestes_operation (semaine, planete, base, camp, geste, valeur, points, fait_le) \
         select o.semaine, o.planete, b.id, 'attaque', 'repare', 1, $1, now() - interval '1 hour' \
         from operations o, bases b \
         where o.planete = 'aliare' and b.nom = 'Avant-poste d’Ilsa'",
    )
    .bind(deja)
    .execute(&base)
    .await
    .unwrap();
    let avant = tx_de(&ilsa).await;
    sqlx::query("update sabotages set arrivee_le = now()")
        .execute(&base)
        .await
        .unwrap();
    assert_eq!(serveur::attaques::avancer(&base).await.unwrap(), 1);
    let vu = page(&ilsa).await;
    let degats = vu["attaque"]["degats"].as_f64().unwrap();
    assert!(degats > 0.0 && degats <= 100.0, "{degats}");
    let etat = vu["attaque"]["etat_pct"].as_f64().unwrap();
    assert!((100.0 - etat - degats).abs() < 1.0, "{etat} et {degats}");
    let points = vu["points"].as_f64().unwrap();
    assert!((points - deja - degats * regles.points.degat).abs() < 1e-6);
    let etoiles = vu["etoiles"].as_u64().unwrap() as usize;
    assert_eq!(etoiles, 1, "{points} points");
    assert_eq!(vu["attaque"]["attaquants"][0]["nom"], "Avant-poste d’Ilsa");
    assert_eq!(vu["attaque"]["attaquants"][0]["moi"], true);
    assert_eq!(vu["attaque"]["attaquants"][0]["ligue"], "raider");
    assert_eq!(vu["attaque"]["colons"], json!([1, 0]));
    assert_eq!(vu["attaque"]["gestes"][0]["geste"], "degat");
    let r = banc
        .appel(Method::GET, "/api/base", None, Some(&ilsa))
        .await;
    let paye: i64 = regles.etoiles.tx[..etoiles].iter().sum();
    let lignes: Vec<i64> = r.corps["etat"]["journal"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["quoi"]["type"] == "etoile_operation")
        .map(|m| m["quoi"]["tx"].as_i64().unwrap())
        .collect();
    assert_eq!(lignes, vec![paye]);
    assert!(r.corps["etat"]["tx"].as_i64().unwrap() >= avant + paye);

    // L'objectif n'est pas atteint : rien n'est dit. Baissé, il l'est : le Trésor d'Aliare reçoit la somme, une fois.
    serveur::operations::horloge(&base).await.unwrap();
    assert_eq!(page(&ilsa).await["attaque"]["reussie"], false);
    let depart = (caisse("aliare").await, caisse("teide").await);
    sqlx::query("update operations set objectif = $1 where planete = 'aliare'")
        .bind(degats - 0.5)
        .execute(&base)
        .await
        .unwrap();
    for _ in 0..3 {
        serveur::operations::horloge(&base).await.unwrap();
    }
    assert_eq!(page(&vera).await["defense"]["reussie"], true);
    assert_eq!(caisse("aliare").await, depart.0 + regles.tresor.tx);
    assert_eq!(caisse("teide").await, depart.1);
    let annonces: Vec<(String, String, String)> = sqlx::query_as(
        "select planete, origine, defenseur from nouvelles where genre = 'operation_reussie' order by planete",
    )
    .fetch_all(&base)
    .await
    .unwrap();
    let dit = |p: &str| (p.to_string(), "aliare".to_string(), "teide".to_string());
    assert_eq!(annonces, vec![dit("aliare"), dit("teide")]);
}

/// D1829 : intercepter celui qui file vers la cible compte pour la défense ; à la clôture, l'objectif manqué paie la planète qui
/// a tenu, et une semaine sans combat ne paie personne.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn l_operation_tenue_paie_la_defense(base: PgPool) {
    let banc = banc(base.clone());
    let (vera, ilsa) = raider_et_support(&banc, &base, (1, 6)).await;
    let regles = &moteur::donnees::donnees().operation;
    operation_sur_teide(&base, 1_000.0).await;
    let attaque = json!({ "flotte": 0, "planete": "teide", "superviseur": 0 });
    let r = banc
        .appel(Method::POST, "/api/saboter", Some(attaque), Some(&ilsa))
        .await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    let id: i64 = sqlx::query_scalar("select id from sabotages")
        .fetch_one(&base)
        .await
        .unwrap();
    let chasse = json!({ "raid": -id, "flotte": 0 });
    let r = banc
        .appel(Method::POST, "/api/intercepter", Some(chasse), Some(&vera))
        .await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    sqlx::query("update interceptions set rencontre = extract(epoch from now())::bigint - 1")
        .execute(&base)
        .await
        .unwrap();
    let r = banc
        .appel(Method::GET, "/api/base", None, Some(&vera))
        .await;
    assert_eq!(r.statut, StatusCode::OK);
    let vu = banc
        .appel(Method::GET, "/api/operation", None, Some(&vera))
        .await
        .corps;
    let otes = vu["defense"]["gestes"][0]["valeur"].as_f64();
    let otes = otes.unwrap_or_else(|| panic!("{vu}"));
    assert_eq!(vu["defense"]["gestes"][0]["geste"], "ote");
    assert_eq!(vu["defense"]["gestes"][0]["contre"], "Avant-poste d’Ilsa");
    assert_eq!(vu["defense"]["gestes"][0]["attaque"], false);
    assert_eq!(vu["defense"]["degats"], 0.0);
    assert_eq!(vu["defense"]["defenseurs"][0]["ligue"], "support");
    assert!((vu["points"].as_f64().unwrap() - otes * regles.points.ote).abs() < 1e-6);

    // La semaine passe : Teide a tenu, son Trésor est payé ; les deux autres opérations n'ont pas été jouées.
    sqlx::query("delete from tresor")
        .execute(&base)
        .await
        .unwrap();
    let plus_tard = chrono_s() + 7 * 86_400;
    for _ in 0..2 {
        serveur::operations::tenir(&base, plus_tard).await.unwrap();
    }
    let closes: Vec<(String, bool, i64)> = sqlx::query_as(
        "select planete, reussie, tx from operations where reussie is not null order by planete",
    )
    .fetch_all(&base)
    .await
    .unwrap();
    assert_eq!(
        closes,
        vec![
            ("aliare".to_string(), false, regles.tresor.tx),
            ("celean".to_string(), false, 0),
            ("teide".to_string(), false, 0),
        ]
    );
    let caisses: Vec<(String, i64)> = sqlx::query_as("select planete, tx from tresor where tx > 0")
        .fetch_all(&base)
        .await
        .unwrap();
    assert_eq!(caisses, vec![("teide".to_string(), regles.tresor.tx)]);
    let n: i64 =
        sqlx::query_scalar("select count(*) from nouvelles where genre = 'operation_tenue'")
            .fetch_one(&base)
            .await
            .unwrap();
    assert_eq!(n, 2);
    // Trois nouvelles opérations, et chacune vise une autre planète que la semaine d'avant.
    let n: i64 = sqlx::query_scalar("select count(*) from operations where reussie is null")
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!(n, 3);
}

/// D1829 : charger des contre-mesures dans la cible compte pour celui qui les porte ; ailleurs, non.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn des_contre_mesures_comptent_pour_l_operation(base: PgPool) {
    let banc = banc(base.clone());
    let vera = colon_de(&banc, "Vera", "teide").await;
    let d = moteur::donnees::donnees();
    operation_sur_teide(&base, 1_000.0).await;
    sqlx::query("insert into tresor (planete, tx) values ('teide', 50000) on conflict (planete) do update set tx = 50000")
        .execute(&base)
        .await
        .unwrap();
    for (sup, attendu) in [("superviseur:1", 0.0), ("superviseur:0", 4.0)] {
        let point = moteur::contremesures_etat::point(d, sup).unwrap();
        modifier(&base, "Avant-poste de Vera", |e| {
            major(e);
            e.flottes = vec![flotte_a(point, "buggy", &[("contremesure_1", 4.0)])];
        })
        .await;
        let installer = json!({ "type": "installer_contremesures", "flotte": 0, "structure": sup });
        let r = banc
            .appel(
                Method::POST,
                "/api/base/action",
                Some(installer),
                Some(&vera),
            )
            .await;
        assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
        let vu = banc
            .appel(Method::GET, "/api/operation", None, Some(&vera))
            .await
            .corps;
        assert_eq!(
            vu["points"].as_f64().unwrap(),
            attendu * d.operation.points.contremesure,
            "{sup}"
        );
    }
}

/// D1830 : l'éclaireur d'un Raider observe une colonie sans combattre : il note ses défenses et son stock, rentre, et le raid
/// peut suivre aussitôt.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_eclaireur_observe_une_colonie_sans_combattre(base: PgPool) {
    use moteur::types::Ligue;
    let banc = banc(base.clone());
    let vera = colon_de(&banc, "Vera", "teide").await;
    let ilsa = colon_de(&banc, "Ilsa", "aliare").await;
    modifier(&base, "Avant-poste de Vera", |e| {
        major(e);
        e.flottes.clear();
        e.entrepot.clear();
        e.ajouter("ferrite", 3_456.0);
    })
    .await;
    modifier(&base, "Avant-poste d’Ilsa", pret_a_frapper).await;
    let lire = |qui: &str| {
        let (banc, qui) = (&banc, qui.to_string());
        async move { banc.appel(Method::GET, "/api/base", None, Some(&qui)).await }
    };
    let partir = |eclaireur: bool| {
        let corps = json!({ "flotte": 0, "base": "Avant-poste de Vera", "eclaireur": eclaireur });
        let (banc, ilsa) = (&banc, &ilsa);
        async move {
            banc.appel(Method::POST, "/api/raid", Some(corps), Some(ilsa))
                .await
        }
    };
    let r = partir(true).await;
    assert_eq!(r.corps["erreur"], "ligue_requise");
    modifier(&base, "Avant-poste d’Ilsa", |e| {
        e.ligue = Some(Ligue::Raider)
    })
    .await;
    let r = partir(true).await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    // Celui qui le voit venir ne sait pas que ce n'est qu'un éclaireur.
    let vues = banc
        .appel(Method::GET, "/api/menaces", None, Some(&vera))
        .await;
    assert!(!vues.corps.to_string().contains("eclaireur"));

    let arriver = || {
        let base = base.clone();
        async move {
            sqlx::query("update raids set arrivee = depart where not resolu")
                .execute(&base)
                .await
                .unwrap();
        }
    };
    arriver().await;
    let r = lire(&ilsa).await;
    let vu = &r.corps["etat"]["reconnaissances"][0];
    assert_eq!(vu["nom"], "Avant-poste de Vera", "{:?}", r.corps["etat"]);
    // Le stock en ordre de grandeur, l'état exact.
    assert_eq!(vu["minerai_kg"], 3_000.0);
    let chez_elle = lire(&vera).await.corps;
    let degats = chez_elle["etat"]["degats_pct"].as_f64().unwrap();
    assert!((vu["etat_pct"].as_f64().unwrap() - (100.0 - degats)).abs() < 0.1);
    assert!(!r.corps["etat"]["flottes"][0]["saut"]["raid"]["demi_tour"].is_null());
    // Aucun combat, ni d'un côté ni de l'autre.
    for qui in [&ilsa, &vera] {
        let e = lire(qui).await.corps;
        assert_eq!(e["etat"]["combats"].as_array().map_or(0, Vec::len), 0);
    }
    arriver().await;
    let r = lire(&ilsa).await;
    assert!(r.corps["etat"]["flottes"][0]["saut"]["raid"].is_null());
    // L'éclaireur n'ouvre pas le délai entre deux raids.
    let r = partir(false).await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
}

/// D1831 : après avoir pillé une mine, le Raider rentre par la route, chargé : le Support le voit, le rattrape et lui reprend
/// l'exotique ; l'état de la mine ne change plus.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_pillard_de_mine_rentre_charge_et_se_rattrape(base: PgPool) {
    let banc = banc(base.clone());
    let (vera, ilsa) = raider_et_support(&banc, &base, (8, 6)).await;
    let d = moteur::donnees::donnees();
    let mine = moteur::infrastructures::attaquables(d)
        .find(|m| m.sorte() == "mine")
        .unwrap();
    let cible = moteur::infrastructures::cible(&mine.id);
    // Ce que la fiche de la mine annonce.
    let en_stock = || async {
        let r = banc
            .appel(Method::GET, "/api/infrastructures/teide", None, Some(&ilsa))
            .await;
        let fiches = r.corps.as_array().unwrap();
        let fiche = fiches.iter().find(|f| f["id"] == mine.id.as_str()).unwrap();
        fiche["exotique_kg"].as_f64().unwrap()
    };
    let pleine = en_stock().await;
    let attaque = json!({ "flotte": 0, "planete": "teide", "superviseur": 0, "cible": &cible });
    let r = banc
        .appel(Method::POST, "/api/saboter", Some(attaque), Some(&ilsa))
        .await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    let depuis = d.carte.villes["port_selene"];
    sqlx::query("update sabotages set arrivee_le = now()")
        .execute(&base)
        .await
        .unwrap();
    assert_eq!(serveur::attaques::avancer(&base).await.unwrap(), 1);
    let lignes = "select id, degats, resolu from sabotages order by id";
    let vues: Vec<(i64, f64, bool)> = sqlx::query_as(lignes).fetch_all(&base).await.unwrap();
    assert_eq!(vues.len(), 2, "{vues:?}");
    assert!(vues[0].2 && vues[0].1 > 0.0, "{vues:?}");
    assert_eq!((vues[1].1, vues[1].2), (0.0, false));
    let pct = || async {
        let r = banc
            .appel(Method::GET, "/api/cibles/teide", None, Some(&ilsa))
            .await;
        r.corps[&cible]["etat_pct"].as_f64().unwrap()
    };
    let laissee = pct().await;
    assert!(laissee < 100.0);

    let r = banc
        .appel(Method::GET, "/api/base", None, Some(&ilsa))
        .await;
    let f = &r.corps["etat"]["flottes"][0];
    let exotique = &d.ici().unwrap().exotique;
    let emporte = f["saut"]["raid"]["pille"][exotique].as_f64().unwrap();
    assert!(f["saut"]["raid"]["charge"] == true && emporte > 0.0, "{f}");
    assert_eq!(f["soute"][exotique].as_f64(), Some(emporte));
    let rapport = r.corps["etat"]["combats"].as_array().unwrap().last();
    assert_eq!(
        rapport.unwrap()["structure"]["pille"][exotique].as_f64(),
        Some(emporte)
    );
    // D1834 : la fiche de la mine annonçait ce stock, et il y manque ce qui vient d'être pris.
    let pris = pleine - en_stock().await;
    let kg = emporte * d.poids_kg(exotique);
    assert!((pris - kg).abs() < kg * 0.02 + 1.0, "{pris} contre {kg}");

    // Le Support l'attend sur sa route, vers la mi-chemin, là où la mer ne monte jamais (l'essai ne dépend pas de l'heure).
    let cartes = moteur::marees::Terrain::toutes(d.rang_planete());
    let route: moteur::raids::RaidEnRoute =
        serde_json::from_value(f["saut"]["raid"].clone()).unwrap();
    let chemin = route.chemin(depuis);
    let long = moteur::trajets::longueur(&chemin);
    let milieu = (0..80)
        .map(|k| 0.5 + f64::from((k + 1) / 2) * if k % 2 == 0 { 0.01 } else { -0.01 })
        .map(|x| moteur::trajets::point_a(&chemin, long * x))
        .find(|&p| cartes.iter().all(|&c| moteur::trajets::praticable(p, c)))
        .unwrap();
    modifier(&base, "Avant-poste de Vera", |e| {
        e.flottes = vec![buggys(milieu, 8, 3.0)];
    })
    .await;
    modifier(&base, "Avant-poste d’Ilsa", |e| {
        // Il lui reste deux véhicules mal en point.
        e.flottes[0].vaisseaux.truncate(2);
        for v in &mut e.flottes[0].vaisseaux {
            v.degats_pct = 95.0;
        }
    })
    .await;
    let modele_de = |r: &Reponse| {
        let v = &r.corps["etat"]["flottes"][0]["vaisseaux"][0]["modele"];
        v.as_str().unwrap().to_string()
    };
    let lue = |qui: String| {
        let banc = &banc;
        async move { banc.appel(Method::GET, "/api/base", None, Some(&qui)).await }
    };
    let a_vera = modele_de(&lue(vera.clone()).await);
    let a_ilsa = modele_de(&lue(ilsa.clone()).await);
    let vues = banc
        .appel(Method::GET, "/api/menaces", None, Some(&vera))
        .await;
    let m = &vues.corps["menaces"][0];
    assert_eq!(m["charge"], true, "{:?}", vues.corps);
    assert_eq!(m["structure"], cible.as_str());
    let chasse = json!({ "raid": m["id"], "flotte": 0 });
    let r = banc
        .appel(Method::POST, "/api/intercepter", Some(chasse), Some(&vera))
        .await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    sqlx::query("update interceptions set rencontre = extract(epoch from now())::bigint - 1")
        .execute(&base)
        .await
        .unwrap();
    assert_eq!(serveur::attaques::avancer(&base).await.unwrap(), 1);
    let r = banc
        .appel(Method::GET, "/api/base", None, Some(&vera))
        .await;
    let combat = r.corps["etat"]["combats"]
        .as_array()
        .unwrap()
        .last()
        .unwrap();
    // D1836 : le rapport connaît les véhicules des deux camps, pas seulement les siens.
    for u in combat["unites"].as_array().unwrap() {
        let attendu = if u["camp"] == "assaillant" {
            &a_vera
        } else {
            &a_ilsa
        };
        assert_eq!(u["modele"].as_str(), Some(attendu.as_str()), "{u}");
    }
    let issue = &combat["interception"];
    assert_eq!(issue["pillard_detruit"], true, "{issue}");
    let repris = r.corps["etat"]["flottes"][0]["soute"][exotique].as_f64();
    assert!(repris.is_some_and(|x| x > 0.0 && x <= emporte + 1e-6));
    assert_eq!(issue["charge"], true);
    assert_eq!(issue["repris"][exotique].as_f64(), repris);
    let genre: String = sqlx::query_scalar("select genre from nouvelles order by id desc limit 1")
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!(genre, "reprise");
    assert!(pct().await >= laissee);
    // Rapatriée, la flotte du Raider n'a plus rien.
    let r = banc
        .appel(Method::GET, "/api/base", None, Some(&ilsa))
        .await;
    let f = &r.corps["etat"]["flottes"][0];
    assert!(f["saut"].is_null() && f["soute"][exotique].is_null(), "{f}");
}

/// La flotte 1 de Vera est en soutien de cette structure de Teide, sur place.
async fn poster_vera(base: &PgPool, structure: &str) {
    let (nom, point) =
        moteur::couvertures::structure(moteur::donnees::donnees(), structure).unwrap();
    modifier(base, "Avant-poste de Vera", |e| {
        e.flottes[0].position = point;
        e.flottes[0].couverture = Some(moteur::couvertures::Couverture {
            base: structure.into(),
            nom,
            point,
            combattu: false,
            structure: true,
        });
    })
    .await;
    sqlx::query(
        "insert into soutiens (couvreur, flotte, planete, structure) \
         select id, 0, 'teide', $1 from bases where nom = 'Avant-poste de Vera'",
    )
    .bind(structure)
    .execute(base)
    .await
    .unwrap();
}

/// D1832 : une attaque partie avant D1827 s'est battue à son départ : sa flotte rentre, ses dégâts ne changent pas, personne n'est
/// payé ni blessé aujourd'hui pour elle, et PNN n'en reparle pas. Un numéro au hasard n'apprend rien sur ce qui roule.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn une_attaque_d_avant_ne_se_rejoue_pas(base: PgPool) {
    let banc = banc(base.clone());
    let (vera, ilsa) = raider_et_support(&banc, &base, (8, 3)).await;
    let attaque = json!({ "flotte": 0, "planete": "teide", "superviseur": 0 });
    let r = banc
        .appel(Method::POST, "/api/saboter", Some(attaque), Some(&ilsa))
        .await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    let chasse = json!({ "raid": -999, "flotte": 0 });
    let r = banc
        .appel(Method::POST, "/api/intercepter", Some(chasse), Some(&vera))
        .await;
    assert_eq!(r.corps["erreur"], "pillard_cache", "{:?}", r.corps);
    poster_vera(&base, "superviseur:0").await;
    sqlx::query(
        "update sabotages set ancienne = true, degats = 3.5, arrivee_le = now() - interval '2 days'",
    )
    .execute(&base)
    .await
    .unwrap();
    assert_eq!(serveur::attaques::avancer(&base).await.unwrap(), 1);
    assert_eq!(serveur::attaques::avancer(&base).await.unwrap(), 0);
    let (degats, resolu): (f64, bool) = sqlx::query_as("select degats, resolu from sabotages")
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!((degats, resolu), (3.5, true));
    let n: i64 = sqlx::query_scalar(
        "select (select count(*) from nouvelles where genre in ('sabotage', 'defense')) \
         + (select count(*) from gestes_operation)",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    assert_eq!(n, 0);
    let r = banc
        .appel(Method::GET, "/api/base", None, Some(&vera))
        .await;
    let etat = &r.corps["etat"];
    assert!(etat["combats"].as_array().is_none_or(Vec::is_empty));
    assert_eq!(etat["flottes"][0]["vaisseaux"][0]["degats_pct"], 0.0);
    let r = banc
        .appel(Method::GET, "/api/base", None, Some(&ilsa))
        .await;
    assert!(r.corps["etat"]["flottes"][0]["saut"]["raid"].is_null());
}

/// D1833 : une flotte du Support en soutien d'un bastion revoit son combat contre la horde, avec ce qu'elle a valu et sa paie ;
/// lire deux fois ne la paie pas deux fois.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_bastion_garde_se_revoit(base: PgPool) {
    let banc = banc(base.clone());
    let (vera, _) = raider_et_support(&banc, &base, (1, 6)).await;
    let lire = || async {
        let r = banc
            .appel(Method::GET, "/api/base", None, Some(&vera))
            .await;
        assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
        r.corps["etat"].clone()
    };
    lire().await;
    poster_vera(&base, "bastion:0").await;
    sqlx::query(
        "insert into hordes (planete, ruche, cible, aerienne, unites, chemin, depart, arrivee) \
         select 'teide', 0, 'bastion:0', false, '[[\"gru\", 90], [\"cra\", 20]]', '[[0, 0, 0], [10, 0, 10]]', \
         extract(epoch from now())::bigint - 3600, extract(epoch from now())::bigint - 5",
    )
    .execute(&base)
    .await
    .unwrap();
    let etat = lire().await;
    let combat = etat["combats"].as_array().unwrap().last().unwrap();
    let s = &combat["structure"];
    assert_eq!(s["cible"], "bastion:0", "{combat}");
    assert_eq!(s["planete"], "teide");
    let (vu, horde) = (&s["soutien"], &s["soutien"]["horde"]);
    assert_eq!(vu["nombre"], 6);
    assert_eq!(horde["genres"][0]["venues"], 90, "{horde}");
    assert_eq!(horde["genres"][1]["genre"], "cra");
    assert_eq!(horde["paquet"], 7);
    let tx = vu["prime_tx"].as_i64().unwrap();
    assert!(tx > 0, "{vu}");
    let prime = etat["journal"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["quoi"]["type"] == "prime_bastion")
        .unwrap();
    assert_eq!(prime["quoi"]["tx"].as_i64(), Some(tx));
    assert_eq!(prime["instant"], combat["instant"]);
    let encore = lire().await;
    assert_eq!(encore["tx"], etat["tx"]);
    let combien = |e: &Value| e["combats"].as_array().unwrap().len();
    assert_eq!((combien(&encore), combien(&etat)), (1, 1));
}

/// D1861, D1862 : sur une même planète, un client signe un contrat d'entretien et ses flottes rentrées sont remises en état ; un
/// Support escorte le train d'un Logistic, touche sa part et se bat avec lui ; intercepté, le pilleur ne prend rien.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_logistic_a_un_client_et_une_escorte(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_FINI, TUTO_LIBRE};
    use moteur::flottes::{Flotte, Saut, Vaisseau};
    use moteur::tournees::GesteTournee;
    use moteur::types::{IdBatiment, Ligue};

    let banc = banc(base.clone());
    let toren = banc.joueur_confirme("toren@exemple.fr", "Toren", MDP).await;
    let sana = banc.joueur_confirme("sana@exemple.fr", "Sana", MDP).await;
    let reponse = banc
        .poster(
            "/api/inscription",
            json!({ "email": "ilsa@exemple.fr", "pseudo": "Ilsa", "mot_de_passe": MDP, "planete": "aliare" }),
        )
        .await;
    assert_eq!(reponse.statut, StatusCode::OK);
    let jeton = banc.jeton_du_dernier_mail();
    let ilsa = banc
        .poster("/api/confirmation", json!({ "jeton": jeton }))
        .await
        .cookie
        .unwrap();
    for cookie in [&toren, &sana, &ilsa] {
        let lue = banc
            .appel(Method::GET, "/api/base", None, Some(cookie))
            .await;
        assert_eq!(lue.statut, StatusCode::OK);
    }
    let lire = |nom: &'static str| {
        let base = base.clone();
        async move {
            let texte: String = sqlx::query_scalar("select etat::text from bases where nom = $1")
                .bind(nom)
                .fetch_one(&base)
                .await
                .unwrap();
            serde_json::from_str::<EtatBase>(&texte).unwrap()
        }
    };
    let ecrire = |nom: &'static str, etat: EtatBase| {
        let base = base.clone();
        async move {
            sqlx::query("update bases set etat = $2::jsonb where nom = $1")
                .bind(nom)
                .bind(serde_json::to_string(&etat).unwrap())
                .execute(&base)
                .await
                .unwrap();
        }
    };
    let envoyer = |chemin: &'static str, corps: serde_json::Value, qui: &str| {
        let qui = qui.to_string();
        let banc = &banc;
        async move {
            banc.appel(Method::POST, chemin, Some(corps), Some(&qui))
                .await
        }
    };
    const TOREN: &str = "Avant-poste de Toren";
    const SANA: &str = "Avant-poste de Sana";
    const ILSA: &str = "Avant-poste d’Ilsa";
    let d = moteur::donnees::donnees();
    let arme = |n: usize, degats: f64| {
        let mut f = Flotte::vide([0.0, 0.0]);
        f.soute.insert("carburant".into(), 200.0);
        f.soute.insert("munitions_magique".into(), 300.0);
        for _ in 0..n {
            let mut v = Vaisseau::d_usine(d, "buggy");
            for (e, o, q) in [
                ("veh_poste", "ia_bord", 1.0),
                ("veh_generateur", "cellule_energie", 3.0),
                ("veh_moteur", "moteur_m4", 1.0),
                ("veh_combat", "tourelle_magique_0", 2.0),
            ] {
                if !v.equipements.iter().any(|x| x == e) {
                    v.equipements.push(e.into());
                }
                v.contenus.insert(e.into(), [(o.to_string(), q)].into());
            }
            v.degats_pct = degats;
            f.vaisseaux.push(v);
        }
        f
    };

    let mut e = lire(TOREN).await;
    e.tutoriel = TUTO_LIBRE;
    e.ligue = Some(Ligue::Logistic);
    e.carnet.push("ligue".into());
    e.installes.push(IdBatiment::Gare);
    e.tx = 5_000;
    e.commandes.clear();
    for (o, q) in [
        ("chassis_train", 1.0),
        ("moteur_rail", 1.0),
        ("wagon", 4.0),
        ("carburant", 4_000.0),
        ("plaque", 20.0),
    ] {
        e.ajouter(o, q);
    }
    ecrire(TOREN, e).await;
    let mut e = lire(SANA).await;
    e.tutoriel = TUTO_LIBRE;
    e.ligue = Some(Ligue::Support);
    e.carnet.push("ligue".into());
    e.tx = 10_000;
    e.commandes.clear();
    let mut f = arme(3, 30.0);
    f.position = e.position(d);
    e.flottes = vec![f];
    ecrire(SANA, e).await;

    // Le contrat : refusé tant que Toren n'ouvre pas, signé une seule fois.
    let contrat = json!({ "base": TOREN });
    let r = envoyer("/api/entretiens/signer", contrat.clone(), &sana).await;
    assert_eq!(r.corps["erreur"], "entretien_complet");
    assert_eq!(r.statut, StatusCode::UNPROCESSABLE_ENTITY);
    let ouvrir = json!({ "type": "ouvrir_entretien", "oui": true });
    let r = envoyer("/api/base/action", ouvrir, &toren).await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    let vus = banc
        .appel(Method::GET, "/api/entretiens", None, Some(&sana))
        .await;
    assert_eq!(vus.corps["offres"][0]["base"], TOREN, "{:?}", vus.corps);
    let r = envoyer("/api/entretiens/signer", contrat.clone(), &sana).await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    let r = envoyer("/api/entretiens/signer", contrat, &sana).await;
    assert_eq!(r.statut, StatusCode::UNPROCESSABLE_ENTITY);
    let siens = banc
        .appel(Method::GET, "/api/entretiens", None, Some(&toren))
        .await;
    // D2016 : à la base, ses véhicules se réparent aussi seuls, un peu, entre deux appels.
    let points = siens.corps["clients"][0]["attend"]["points"].as_f64();
    assert!(points.is_some_and(|p| p > 89.0 && p <= 90.0), "{points:?}");
    assert_eq!(serveur::entretiens::avancer(&base).await.unwrap(), 1);
    let (l, c) = (lire(TOREN).await, lire(SANA).await);
    assert!(c.flottes[0].vaisseaux.iter().all(|v| v.degats_pct == 0.0));
    assert_eq!(l.entrepot["plaque"], 17.0);
    assert!(l.tx > 5_000 && l.tx + c.tx == 15_000);
    assert_eq!(serveur::entretiens::avancer(&base).await.unwrap(), 0);

    // L'escorte.
    let service = json!({ "type": "mettre_train_en_service", "wagons": 4 });
    let r = envoyer("/api/base/action", service, &toren).await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    let offre = json!({ "type": "proposer_escorte", "flotte": 0, "part_pct": 20.0 });
    let r = envoyer("/api/base/action", offre, &sana).await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    let offres = banc
        .appel(Method::GET, "/api/escortes", None, Some(&toren))
        .await;
    assert_eq!(offres.corps[0]["vehicules"], 3, "{:?}", offres.corps);
    let carnet = envoyer("/api/tournees/carnet", json!({}), &toren).await;
    let etat: EtatBase = serde_json::from_value(carnet.corps["etat"].clone()).unwrap();
    let x = etat
        .carnet_fret
        .demandes
        .iter()
        .find(|x| x.wagons <= 4)
        .unwrap()
        .id;
    let gestes = [false, true].map(|livrer| GesteTournee { demande: x, livrer });
    let partir = |part: f64| json!({ "gestes": gestes, "escorte": { "base": SANA, "flotte": 0, "part_pct": part } });
    let r = envoyer("/api/tournees/partir", partir(10.0), &toren).await;
    assert_eq!(r.statut, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(lire(TOREN).await.tournee.is_none());
    let r = envoyer("/api/tournees/partir", partir(20.0), &toren).await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    let (l, s) = (lire(TOREN).await, lire(SANA).await);
    let paie = l.tournee.as_ref().unwrap().livraisons[0].paie_tx;
    let part = s.escortes[0].versements[0].1;
    assert!((part * 4 - paie).abs() <= 4 && s.flottes[0].en_escorte());

    // Le train attend une journée à sa gare ; Ilsa l'attaque avec une seule flotte faible : l'escorte le sauve.
    let mut l = l;
    let mut s = s;
    let t = l.tournee.as_mut().unwrap();
    let k = t.etapes.iter().position(|x| !x.wagons.is_empty()).unwrap();
    let recul = t.etapes[k].arrivee + 1;
    t.depart -= recul;
    t.etapes[k].depart += 86_400;
    for x in &mut t.etapes[k + 1..] {
        x.arrivee += 90_000;
        x.depart += 90_000;
    }
    t.livraisons[0].le += 90_000;
    t.fin += 90_000;
    let depart = t.depart;
    let m = &mut s.escortes[0];
    m.depart = depart;
    m.fin += 90_000;
    m.versements[0].0 += 90_000 - recul;
    let fin = m.fin;
    s.flottes[0].escorte.as_mut().unwrap().fin = Some(fin);
    s.flottes[0].trajet.as_mut().unwrap().arrivee += 90_000;
    ecrire(TOREN, l).await;
    ecrire(SANA, s).await;
    let mut e = lire(ILSA).await;
    e.tutoriel = TUTO_FINI;
    for id in [IdBatiment::Fusionneur, IdBatiment::Faconneuse] {
        e.batiments.get_mut(&id).unwrap().niveau = 10;
    }
    let mut f = arme(1, 0.0);
    f.saut = Some(Saut {
        ville: "port_selene".into(),
        depart: 0,
        arrivee: 1,
        retour: false,
        alerte: false,
        risque_pct: 0.0,
        resolu: true,
        zone: None,
        raid: None,
        pillage: None,
        iris: false,
    });
    e.flottes = vec![f];
    ecrire(ILSA, e).await;
    let id: uuid::Uuid = sqlx::query_scalar("select id from bases where nom = $1")
        .bind(TOREN)
        .fetch_one(&base)
        .await
        .unwrap();
    let course = format!("tournee:{id}");
    let vus = banc
        .appel(Method::GET, "/api/trains/teide", None, Some(&ilsa))
        .await;
    let vu = vus.corps["trains"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["course"] == course)
        .unwrap()
        .clone();
    assert_eq!(vu["escorte"], 3);
    let piller = json!({ "flotte": 0, "course": course });
    let r = envoyer("/api/piller-train", piller, &ilsa).await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    assert_eq!(
        r.corps["etat"]["flottes"][0]["saut"]["pillage"]["pille"],
        false
    );
    let (l, s) = (lire(TOREN).await, lire(SANA).await);
    let attendue = &s.escortes[0].attaques[0];
    let e = attendue.train.as_ref().unwrap().escorte.clone().unwrap();
    assert_eq!((e.base.as_str(), e.nombre), (SANA, 3));
    assert!(e.prime_tx > 0);
    assert_eq!(l.train.unwrap().attaques[0], *attendue);

    // Sana supprime son compte : son contrat part avec elle, le train de Toren roule toujours.
    assert_eq!(supprimer(&banc, &sana, MDP).await.statut, StatusCode::OK);
    let reste: i64 = sqlx::query_scalar("select count(*) from entretiens")
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!(reste, 0);
    let r = banc
        .appel(Method::GET, "/api/base", None, Some(&toren))
        .await;
    assert_eq!(r.statut, StatusCode::OK);
    assert!(r.corps["etat"]["tournee"].is_object());
}

/// D1865 : Sana confie des TX à Toren, Trader ; son placement suit la Bourse de Toren, et lui revient à la fin, à la
/// demande après trois jours, ou quand Toren supprime son compte.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_colon_place_chez_un_trader(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_LIBRE};
    use moteur::types::{IdBatiment, Ligue};

    let banc = banc(base.clone());
    let toren = banc.joueur_confirme("toren@exemple.fr", "Toren", MDP).await;
    let sana = banc.joueur_confirme("sana@exemple.fr", "Sana", MDP).await;
    for cookie in [&toren, &sana] {
        let lue = banc
            .appel(Method::GET, "/api/base", None, Some(cookie))
            .await;
        assert_eq!(lue.statut, StatusCode::OK);
    }
    const TOREN: &str = "Avant-poste de Toren";
    const SANA: &str = "Avant-poste de Sana";
    let lire = |nom: &'static str| {
        let base = base.clone();
        async move {
            let texte: String = sqlx::query_scalar("select etat::text from bases where nom = $1")
                .bind(nom)
                .fetch_one(&base)
                .await
                .unwrap();
            serde_json::from_str::<EtatBase>(&texte).unwrap()
        }
    };
    let ecrire = |nom: &'static str, etat: EtatBase| {
        let base = base.clone();
        async move {
            sqlx::query("update bases set etat = $2::jsonb where nom = $1")
                .bind(nom)
                .bind(serde_json::to_string(&etat).unwrap())
                .execute(&base)
                .await
                .unwrap();
        }
    };
    let jouer = |sql: &'static str| {
        let base = base.clone();
        async move { sqlx::query(sql).execute(&base).await.unwrap() }
    };
    let envoyer = |chemin: &'static str, corps: serde_json::Value, qui: &str| {
        let qui = qui.to_string();
        let banc = &banc;
        async move {
            banc.appel(Method::POST, chemin, Some(corps), Some(&qui))
                .await
        }
    };
    serveur::marche::avancer(&base).await.unwrap();
    let mut e = lire(TOREN).await;
    e.tutoriel = TUTO_LIBRE;
    e.ligue = Some(Ligue::Trader);
    e.carnet.push("ligue".into());
    e.installes.push(IdBatiment::Bourse);
    e.tx = 5_000;
    e.commandes.clear();
    ecrire(TOREN, e).await;
    let mut e = lire(SANA).await;
    e.tutoriel = TUTO_LIBRE;
    e.ligue = Some(Ligue::Raider);
    e.carnet.push("ligue".into());
    e.tx = 2_000;
    e.commandes.clear();
    ecrire(SANA, e).await;

    let placer = json!({ "base": TOREN, "montant_tx": 500 });
    let r = envoyer("/api/placements/placer", placer.clone(), &sana).await;
    assert_eq!(r.corps["erreur"], "placement_complet", "{:?}", r.corps);
    let ouvrir = json!({ "type": "ouvrir_placements", "oui": true });
    let r = envoyer("/api/base/action", ouvrir, &toren).await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    let trop = json!({ "base": TOREN, "montant_tx": 50_000 });
    let r = envoyer("/api/placements/placer", trop, &sana).await;
    assert_eq!(r.statut, StatusCode::UNPROCESSABLE_ENTITY);
    let r = envoyer("/api/placements/placer", placer.clone(), &sana).await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    assert_eq!(r.corps["etat"]["tx"], 1_500);
    let r = envoyer("/api/placements/placer", placer.clone(), &sana).await;
    assert_eq!(r.corps["erreur"], "placement_en_cours", "{:?}", r.corps);
    let r = envoyer("/api/placements/reprendre", json!({}), &sana).await;
    assert_eq!(r.corps["erreur"], "placement_trop_tot", "{:?}", r.corps);

    // La Bourse de Toren rapporte 1 000 TX : le placement suit, et rien ne finit avant l'heure.
    let mut e = lire(TOREN).await;
    e.flux_bourse += 1_000.0;
    ecrire(TOREN, e).await;
    let vu = banc
        .appel(Method::GET, "/api/placements", None, Some(&sana))
        .await;
    let vaut = vu.corps["mien"]["vaut_tx"].as_i64().unwrap();
    assert!(vaut > 500, "{:?}", vu.corps);
    let vu = banc
        .appel(Method::GET, "/api/placements", None, Some(&toren))
        .await;
    let part = vu.corps["clients"][0]["part_tx"].as_i64().unwrap();
    assert!(part > 0 && vu.corps["clients_max"] == 3, "{:?}", vu.corps);
    assert_eq!(serveur::placements::avancer(&base).await.unwrap(), 0);
    jouer("update placements set fin = now()").await;
    assert_eq!(serveur::placements::avancer(&base).await.unwrap(), 1);
    assert_eq!(serveur::placements::avancer(&base).await.unwrap(), 0);
    let (t, s) = (lire(TOREN).await, lire(SANA).await);
    assert_eq!((t.tx, s.tx), (5_000 + part, 1_500 + vaut));
    assert!(s.journal.iter().any(|m| matches!(
        &m.quoi,
        moteur::journal::Evenement::PlacementFini {
            montant_tx: 500,
            ..
        }
    )));

    // Repris à la main après trois jours ; puis Toren supprime son compte : la mise revient.
    let r = envoyer("/api/placements/placer", placer.clone(), &sana).await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    jouer("update placements set place_le = now() - interval '73 hours'").await;
    let r = envoyer("/api/placements/reprendre", json!({}), &sana).await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    assert_eq!(r.corps["etat"]["tx"], 1_500 + vaut);
    let r = envoyer("/api/placements/placer", placer, &sana).await;
    assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
    serveur::placements::relever(&base).await.unwrap();
    assert_eq!(supprimer(&banc, &toren, MDP).await.statut, StatusCode::OK);
    assert_eq!(serveur::placements::avancer(&base).await.unwrap(), 1);
    assert_eq!(lire(SANA).await.tx, 1_500 + vaut);
}

/// D1866 : un colis arrivé en gare se dit une fois au colon précis qui l'attend, sans que personne ouvre la page.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_colis_arrive_previent_son_destinataire(base: PgPool) {
    let banc = banc(base.clone());
    let toren = banc.joueur_confirme("toren@exemple.fr", "Toren", MDP).await;
    let sana = banc.joueur_confirme("sana@exemple.fr", "Sana", MDP).await;
    for cookie in [&toren, &sana] {
        banc.appel(Method::GET, "/api/base", None, Some(cookie))
            .await;
    }
    // Trois colis de Toren : un pour Sana, un pour lui, un pour toute la planète, portés par le service public.
    for retrait in ["colon", "moi", "planete"] {
        sqlx::query(
            "with b as (select id from bases where nom = 'Avant-poste de Toren'), \
             c as (insert into colis (proprietaire, planete, contenu, poids_kg, prix_tx, etat, lieu, evenement, acteur, cree_le, maj_le) \
             select id, 'teide', '{\"vis\": 1}', 1, 0, 'en_course', 'service_public', 'confie_service_public', null, 0, 0 from b returning id) \
             insert into courses (colis, planete, expediteur, urgence, prix_tx, gare_depart, gare_arrivee, retrait, retrait_colon, service_public, etat, depose_le, arrivee) \
             select c.id, 'teide', b.id, 'normale', 0, 'sup1', 'sup2', $1, \
             case when $1 = 'colon' then (select id from bases where nom = 'Avant-poste de Sana') end, \
             true, 'public', 0, extract(epoch from now())::bigint - 5 from b, c",
        )
        .bind(retrait)
        .execute(&base)
        .await
        .unwrap();
    }
    assert_eq!(serveur::courses::prevenir(&base).await.unwrap(), 2);
    assert_eq!(serveur::courses::prevenir(&base).await.unwrap(), 0);
    for (cookie, de) in [
        (&sana, json!("Avant-poste de Toren")),
        (&toren, json!(null)),
    ] {
        let lue = banc
            .appel(Method::GET, "/api/base", None, Some(cookie))
            .await;
        let avis: Vec<&serde_json::Value> = lue.corps["etat"]["journal"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|m| m["quoi"]["type"] == "colis_arrive")
            .collect();
        assert_eq!(avis.len(), 1, "{avis:?}");
        assert_eq!(avis[0]["quoi"]["gare"], "sup2");
        assert_eq!(avis[0]["quoi"]["de"], de);
    }
}

/// D2032 (Preda, 29/12) : un petit groupe de l'Essaim sort du stock d'une vraie couvée et y rentre ; un Superviseur qui le voit
/// lance une seule mission, même s'il sort du champ et y revient ; sa prime, mise de côté par le Trésor, lui revient si
/// personne ne la prend, et va sinon au colon qui anéantit le groupe.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn les_petits_groupes_de_l_essaim(base: PgPool) {
    use moteur::etat::{EtatBase, TUTO_LIBRE};
    let banc = banc(base.clone());
    let mira = banc.joueur_confirme("mira@exemple.fr", "Mira", MDP).await;
    let tour = || async { serveur::bases::avancer_planetes(&base).await.unwrap() };
    let lue = || async {
        let r = banc
            .appel(Method::GET, "/api/base", None, Some(&mira))
            .await;
        assert_eq!(r.statut, StatusCode::OK);
        r.corps["etat"].clone()
    };
    lue().await;
    let d = moteur::donnees::donnees();
    let r = moteur::maraudes::regles(d);
    // Aucune couvée n'a d'unités de reste : rien ne sort de nulle part.
    tour().await;
    sqlx::query(
        "update couvees set stock = jsonb_set(stock, '{unites}', '5') where stock is not null",
    )
    .execute(&base)
    .await
    .unwrap();
    sqlx::query("delete from hordes")
        .execute(&base)
        .await
        .unwrap();
    tour().await;
    let groupes = || async {
        sqlx::query_as::<_, (i64, i32, String, bool)>(
            "select id, ruche, unites::text, appliquee from hordes where cible like 'maraude:%' order by id",
        )
        .fetch_all(&base)
        .await
        .unwrap()
    };
    assert!(groupes().await.is_empty());
    // Avec des unités : un groupe, pris sur le stock de sa couvée, inscrit au registre ; pas deux de suite.
    sqlx::query(
        "update couvees set stock = jsonb_set(stock, '{unites}', '9.5') where stock is not null",
    )
    .execute(&base)
    .await
    .unwrap();
    sqlx::query(
        "update couvees set stock = jsonb_set(stock, '{unites}', '60') where stock is not null",
    )
    .execute(&base)
    .await
    .unwrap();
    sqlx::query("insert into tresor (planete, tx) values ('teide', 10000) on conflict (planete) do update set tx = 10000")
        .execute(&base)
        .await
        .unwrap();
    tour().await;
    tour().await;
    let g = groupes().await;
    assert_eq!(g.len(), 1, "{g:?}");
    let (id, ruche) = (g[0].0, g[0].1);
    let unites: Vec<(String, usize)> = serde_json::from_str(&g[0].2).unwrap();
    let n = moteur::hordes::total(&unites);
    assert!((r.unites[0]..=r.unites[1]).contains(&n), "{n}");
    let sorties: f64 =
        sqlx::query_scalar("select sum(quantite) from etat_registre where vers = $1 and de = $2")
            .bind(moteur::registre::horde(id))
            .bind(moteur::registre::couvee(ruche as usize))
            .fetch_one(&base)
            .await
            .unwrap();
    assert!((sorties - n as f64).abs() < 1e-9);

    // Un point que voit un Superviseur, hors de la forêt et du mauvais temps ; un autre que personne ne voit.
    let maintenant = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let radar = &d.flottes.combat.sabotage;
    let vu = |p: [f64; 2]| {
        let c = moteur::dangers::couverts(d, maintenant, maintenant + 60);
        moteur::superviseurs::detecte(d, radar, p, false, maintenant, &[], &c)
    };
    let points = || (0..4_800).map(|k| [f64::from(k % 80) * 60.0, f64::from(k / 80) * 50.0]);
    let dedans = points().find(|p| vu(*p)).unwrap();
    let ailleurs = points().filter(|p| vu(*p)).nth(500).unwrap();
    let dehors = points()
        .find(|p| moteur::superviseurs::couvrent(d, radar, *p).is_empty())
        .unwrap();
    let placer = |p: [f64; 2]| {
        let base = base.clone();
        async move {
            sqlx::query(
                "update hordes set chemin = $2::jsonb, depart = $3, arrivee = $4 where id = $1",
            )
            .bind(id)
            .bind(json!([[p[0], p[1], 0.0], [p[0] + 0.1, p[1], 0.1]]).to_string())
            .bind(maintenant - 100)
            .bind(maintenant + 40_000)
            .execute(&base)
            .await
            .unwrap();
        }
    };
    let tresor = || async {
        sqlx::query_scalar::<_, i64>("select tx from tresor where planete = 'teide'")
            .fetch_one(&base)
            .await
            .unwrap()
    };
    let missions = || async {
        sqlx::query_scalar::<_, i64>("select count(*) from exterminations")
            .fetch_one(&base)
            .await
            .unwrap()
    };
    sqlx::query("delete from exterminations")
        .execute(&base)
        .await
        .unwrap();
    placer(dehors).await;
    let avant = tresor().await;
    tour().await;
    assert_eq!(missions().await, 0);
    // Il entre, sort, revient chez un autre Superviseur : une seule mission.
    for p in [dedans, dehors, ailleurs, dedans] {
        placer(p).await;
        tour().await;
    }
    assert_eq!(missions().await, 1);
    let prime = r.prime_unite_tx * n as i64;
    assert_eq!(tresor().await, avant - prime);
    let montree = |etat: &Value| {
        etat["hordes"]
            .as_array()
            .and_then(|h| h.iter().find(|h| h["id"] == id).cloned())
            .unwrap()
    };
    let h = montree(&lue().await);
    assert_eq!(h["maraude"], true);
    assert_eq!(h["mission"]["prime_tx"], prime);

    // Personne ne la prend : elle disparaît, le Trésor retrouve sa prime, et elle ne revient pas.
    sqlx::query("update exterminations set expire_le = $1")
        .bind(maintenant - 1)
        .execute(&base)
        .await
        .unwrap();
    tour().await;
    tour().await;
    assert_eq!(missions().await, 1);
    assert_eq!(tresor().await, avant);
    assert!(montree(&lue().await)["mission"].is_null());

    // Une autre, prise cette fois.
    sqlx::query("delete from exterminations")
        .execute(&base)
        .await
        .unwrap();
    tour().await;
    assert_eq!(tresor().await, avant - prime);
    let sauver = |changer: Box<dyn Fn(&mut EtatBase) + Send>| {
        let base = base.clone();
        async move {
            let (qui, texte): (uuid::Uuid, String) =
                sqlx::query_as("select id, etat::text from bases limit 1")
                    .fetch_one(&base)
                    .await
                    .unwrap();
            let mut etat = serde_json::from_str::<EtatBase>(&texte).unwrap();
            changer(&mut etat);
            sqlx::query("update bases set etat = $2::jsonb where id = $1")
                .bind(qui)
                .bind(serde_json::to_string(&etat).unwrap())
                .execute(&base)
                .await
                .unwrap();
        }
    };
    let prendre = || {
        banc.appel(
            Method::POST,
            "/api/exterminations/prendre",
            Some(json!({ "horde": id })),
            Some(&mira),
        )
    };
    assert_ne!(prendre().await.statut, StatusCode::OK, "prise en main");
    sauver(Box::new(|e| e.tutoriel = TUTO_LIBRE)).await;
    let prise = prendre().await;
    assert_eq!(prise.statut, StatusCode::OK, "{:?}", prise.corps);
    assert_eq!(montree(&prise.corps["etat"])["mission"]["mienne"], true);
    assert_ne!(prendre().await.statut, StatusCode::OK, "une à la fois");
    // Prise, elle ne s'efface plus toute seule.
    sqlx::query("update exterminations set expire_le = $1")
        .bind(maintenant - 1)
        .execute(&base)
        .await
        .unwrap();
    tour().await;
    assert_eq!(montree(&lue().await)["mission"]["mienne"], true);
    // Sa flotte l'anéantit : la prime est versée une seule fois, ses unités sont mortes au registre.
    sauver(Box::new(move |e| {
        e.rencontres.push(moteur::rencontres::Rencontre {
            horde: id,
            instant: maintenant,
            restent: Vec::new(),
        });
    }))
    .await;
    let tx = lue().await["tx"].as_i64().unwrap();
    let agir = || async {
        let r = banc
            .appel(
                Method::POST,
                "/api/base/action",
                Some(json!({ "type": "armer_contremesures", "actif": false })),
                Some(&mira),
            )
            .await;
        assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
        r.corps["etat"]["tx"].as_i64().unwrap()
    };
    let gagne = agir().await - tx;
    assert!((prime - 2..=prime + 2).contains(&gagne), "{gagne}");
    assert!((agir().await - tx - gagne).abs() <= 2);
    tour().await;
    assert_eq!(tresor().await, avant - prime);
    let mortes: f64 = sqlx::query_scalar(
        "select coalesce(sum(quantite), 0) from etat_registre where de = $1 and vers = $2",
    )
    .bind(moteur::registre::horde(id))
    .bind(moteur::registre::MORTS_ESSAIM)
    .fetch_one(&base)
    .await
    .unwrap();
    assert!((mortes - n as f64).abs() < 1e-9);

    // Le suivant finit sa promenade : ses unités rentrent au stock.
    sqlx::query("update hordes set depart = depart - 100000, arrivee = arrivee - 200000 where cible like 'maraude:%'")
        .execute(&base)
        .await
        .unwrap();
    tour().await;
    let g = groupes().await;
    let suivant = g.last().unwrap();
    assert!(suivant.0 != id && !suivant.3, "{g:?}");
    sqlx::query("update hordes set depart = $2 - 5000, arrivee = $2 where id = $1")
        .bind(suivant.0)
        .bind(maintenant - 1)
        .execute(&base)
        .await
        .unwrap();
    tour().await;
    let rentrees: f64 = sqlx::query_scalar(
        "select coalesce(sum(quantite), 0) from etat_registre where de = $1 and vers = $2",
    )
    .bind(moteur::registre::horde(suivant.0))
    .bind(moteur::registre::couvee(suivant.1 as usize))
    .fetch_one(&base)
    .await
    .unwrap();
    let parties =
        moteur::hordes::total(&serde_json::from_str::<Vec<(String, usize)>>(&suivant.2).unwrap());
    assert!((rentrees - parties as f64).abs() < 1e-9);
}

/// D2049 : un modérateur retire un message, coupe la radio, suspend et renomme ; rien contre un autre modérateur.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn la_moderation(base: PgPool) {
    let mut config = Config::pour_tests();
    config.comptes_moderation = vec!["preda@exemple.fr".into(), "mia@exemple.fr".into()];
    let banc = banc_avec(base.clone(), config);
    let preda = banc.joueur_confirme("preda@exemple.fr", "Preda", MDP).await;
    banc.joueur_confirme("mia@exemple.fr", "Mia", MDP).await;
    let vera = banc.joueur_confirme("vera@exemple.fr", "Vera", MDP).await;
    for c in [&preda, &vera] {
        banc.appel(Method::GET, "/api/base", None, Some(c)).await;
    }
    let (_, id_vera) = numeros(&base, "Vera").await;
    let (_, id_preda) = numeros(&base, "Preda").await;
    for id in [id_vera, id_preda] {
        regler_base(&base, id, |e| e.tutoriel = moteur::etat::TUTO_LIBRE).await;
    }
    let agir = |geste: Value, cookie: &str| {
        let (banc, cookie) = (&banc, cookie.to_string());
        async move {
            banc.appel(Method::POST, "/api/moderation", Some(geste), Some(&cookie))
                .await
        }
    };
    let parler = || {
        banc.appel(
            Method::POST,
            "/api/tchat",
            Some(json!({ "texte": "bonjour" })),
            Some(&vera),
        )
    };
    let dit = parler().await;
    let message = dit.corps["messages"][0]["id"].as_i64().unwrap();
    banc.appel(
        Method::POST,
        "/api/signaler",
        Some(json!({ "message": message })),
        Some(&preda),
    )
    .await;
    let taire = json!({ "type": "taire", "pseudo": "vera", "jours": 3 });
    assert_eq!(
        agir(taire.clone(), &vera).await.statut,
        StatusCode::NOT_FOUND
    );
    let vu = agir(json!({ "type": "retirer", "message": message }), &preda).await;
    assert_eq!(vu.statut, StatusCode::OK, "{:?}", vu.corps);
    assert_eq!(vu.corps["signalements"], json!([]));
    let reste: i64 = sqlx::query_scalar("select count(*) from tchat")
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!(reste, 0);

    let vu = agir(taire, &preda).await;
    assert_eq!(vu.corps["sanctionnes"][0]["pseudo"], "Vera");
    assert_eq!(parler().await.corps["erreur"], "prive_de_parole");
    agir(
        json!({ "type": "taire", "pseudo": "Vera", "jours": 0 }),
        &preda,
    )
    .await;
    assert_eq!(parler().await.statut, StatusCode::OK);

    let vu = agir(
        json!({ "type": "renommer", "pseudo": "Vera", "nouveau": "Alma" }),
        &preda,
    )
    .await;
    assert_eq!(vu.statut, StatusCode::OK, "{:?}", vu.corps);
    let nom: String = sqlx::query_scalar("select nom from bases where id = $1")
        .bind(id_vera)
        .fetch_one(&base)
        .await
        .unwrap();
    assert_eq!(nom, "Avant-poste d’Alma");
    let pris = agir(
        json!({ "type": "renommer", "pseudo": "Alma", "nouveau": "Preda" }),
        &preda,
    )
    .await;
    assert_eq!(pris.statut, StatusCode::CONFLICT);

    // Suspendue : déconnectée partout, et la connexion refusée jusqu'à la levée.
    let suspendre =
        |pseudo: &str, jours: i32| json!({ "type": "suspendre", "pseudo": pseudo, "jours": jours });
    assert_eq!(
        agir(suspendre("Mia", 7), &preda).await.statut,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        agir(suspendre("Alma", 7), &preda).await.statut,
        StatusCode::OK
    );
    assert_eq!(parler().await.statut, StatusCode::UNAUTHORIZED);
    let connexion = || {
        banc.poster(
            "/api/connexion",
            json!({ "email": "vera@exemple.fr", "mot_de_passe": MDP }),
        )
    };
    let refus = connexion().await;
    assert_eq!(refus.corps["erreur"], "compte_suspendu");
    assert!(refus.cookie.is_none());
    let vu = agir(suspendre("Alma", 0), &preda).await;
    assert_eq!(vu.corps["sanctionnes"], json!([]));
    assert_eq!(vu.corps["gestes"].as_array().unwrap().len(), 6);
    assert_eq!(connexion().await.statut, StatusCode::OK);
}

/// D2051 : un message privé ne se lit que des deux côtés, et se signale comme un autre.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn un_message_prive(base: PgPool) {
    let banc = banc(base.clone());
    let mut cookies = Vec::new();
    for nom in ["Helia", "Vera", "Tom"] {
        let c = banc
            .joueur_confirme(&format!("{nom}@exemple.fr"), nom, MDP)
            .await;
        banc.appel(Method::GET, "/api/base", None, Some(&c)).await;
        let (_, id) = numeros(&base, nom).await;
        regler_base(&base, id, |e| e.tutoriel = moteur::etat::TUTO_LIBRE).await;
        cookies.push(c);
    }
    let dire = |a: &str| {
        banc.appel(
            Method::POST,
            "/api/tchat",
            Some(json!({ "texte": "tu viens ?", "a": a })),
            Some(&cookies[0]),
        )
    };
    assert_eq!(dire("Personne").await.corps["erreur"], "colon_inconnu");
    let dit = dire("vera").await;
    assert_eq!(dit.statut, StatusCode::OK, "{:?}", dit.corps);
    assert_eq!(dit.corps["messages"], json!([]));
    assert_eq!(dit.corps["messages_prives"][0]["pseudo"], "Vera");
    assert_eq!(dit.corps["messages_prives"][0]["moi"], true);
    let lire = |i: usize| banc.appel(Method::GET, "/api/tchat", None, Some(&cookies[i]));
    let recu = lire(1).await.corps;
    assert_eq!(recu["messages"], json!([]));
    assert_eq!(recu["messages_prives"][0]["pseudo"], "Helia");
    assert_eq!(recu["messages_prives"][0]["texte"], "tu viens ?");
    assert_eq!(lire(2).await.corps["messages_prives"], json!([]));
    let id = recu["messages_prives"][0]["id"].clone();
    for (i, attendu) in [(2, StatusCode::NOT_FOUND), (1, StatusCode::OK)] {
        let r = banc
            .appel(
                Method::POST,
                "/api/signaler",
                Some(json!({ "message": id })),
                Some(&cookies[i]),
            )
            .await;
        assert_eq!(r.statut, attendu, "{i}");
    }
}

/// D2050 : sur une planète perdue, la colonie part ailleurs avec ses biens, puis rejoue.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn quitter_une_planete_perdue(base: PgPool) {
    let mut config = Config::pour_tests();
    config.comptes_temps = vec!["helia@exemple.fr".into()];
    config.comptes_admin = vec!["helia@exemple.fr".into()];
    let banc = banc_avec(base.clone(), config);
    let helia = banc.joueur_confirme("helia@exemple.fr", "Helia", MDP).await;
    banc.appel(Method::GET, "/api/base", None, Some(&helia))
        .await;
    let (_, id) = numeros(&base, "Helia").await;
    regler_base(&base, id, |e| {
        e.tutoriel = moteur::etat::TUTO_LIBRE;
        e.premiere_horde = true;
        e.tx = 12_345;
        e.ajouter("plaque", 7.0);
    })
    .await;
    let partir = |planete: &str| {
        banc.appel(
            Method::POST,
            "/api/exode",
            Some(json!({ "planete": planete })),
            Some(&helia),
        )
    };
    assert_eq!(partir("aliare").await.corps["erreur"], "planete_debout");
    let perdue = banc
        .appel(
            Method::POST,
            "/api/admin",
            Some(json!({ "type": "perdre_planete" })),
            Some(&helia),
        )
        .await;
    assert_eq!(perdue.statut, StatusCode::OK, "{:?}", perdue.corps);
    let vu = banc.appel(Method::GET, "/api/peuplement", None, None).await;
    let teide = vu.corps["planetes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["id"] == "teide")
        .unwrap()
        .clone();
    assert_eq!(teide["accueille"], false);
    assert_eq!(partir("teide").await.corps["erreur"], "planete_pleine");

    let arrivee = partir("aliare").await;
    assert_eq!(arrivee.statut, StatusCode::OK, "{:?}", arrivee.corps);
    assert_eq!(arrivee.corps["planete"], "aliare");
    let etat = &arrivee.corps["etat"];
    assert_eq!(etat["planete"], "aliare");
    assert!(etat["perdue"].is_null());
    assert_eq!(etat["entrepot"]["plaque"], 7.0);
    let place: (String, i32) =
        sqlx::query_as("select planete, (etat->>'emplacement')::int from bases where id = $1")
            .bind(id)
            .fetch_one(&base)
            .await
            .unwrap();
    assert_eq!(place.0, "aliare");
    // La partie reprend : la base se relit, et un geste passe.
    let relue = banc
        .appel(Method::GET, "/api/base", None, Some(&helia))
        .await;
    assert_eq!(relue.statut, StatusCode::OK, "{:?}", relue.corps);
    assert!(relue.corps["etat"]["tx"].as_i64().unwrap() >= 12_345);
    let geste = banc
        .appel(
            Method::POST,
            "/api/tchat",
            Some(json!({ "texte": "me voilà" })),
            Some(&helia),
        )
        .await;
    assert_eq!(geste.statut, StatusCode::OK, "{:?}", geste.corps);
    assert_eq!(partir("celean").await.corps["erreur"], "planete_debout");
}

/// D2052 : en vacances, rien ne se commande avant le retour.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn les_vacances(base: PgPool) {
    let banc = banc(base.clone());
    let maintenant = heure_reelle();
    let tom = banc.joueur_confirme("tom@exemple.fr", "Tom", MDP).await;
    banc.appel(Method::GET, "/api/base", None, Some(&tom)).await;
    let (_, id) = numeros(&base, "Tom").await;
    regler_base(&base, id, |e| {
        e.tutoriel = moteur::etat::TUTO_LIBRE;
        e.vu_le = maintenant - 6 * 86_400;
        e.vacances = Some(moteur::vacances::Vacances {
            debut: e.vu_le,
            fin: maintenant + 5 * 86_400,
        });
    })
    .await;

    // Tom est en vacances : rien ne passe avant son retour.
    let geste =
        |action: Value| banc.appel(Method::POST, "/api/base/action", Some(action), Some(&tom));
    let refus = geste(json!({ "type": "vider_foreuse" })).await;
    assert_eq!(refus.corps["erreur"], "en_vacances", "{:?}", refus.corps);
    let refus = banc
        .appel(
            Method::POST,
            "/api/tchat",
            Some(json!({ "texte": "coucou" })),
            Some(&tom),
        )
        .await;
    assert_eq!(refus.corps["erreur"], "en_vacances", "{:?}", refus.corps);
    let retour = geste(json!({ "type": "rentrer_de_vacances" })).await;
    assert_eq!(retour.statut, StatusCode::OK, "{:?}", retour.corps);
    let encore = geste(json!({ "type": "partir_en_vacances", "jours": 5 })).await;
    assert_eq!(encore.corps["erreur"], "vacances_trop_tot");
}

/// D2053 : le classement de la saison ne compte que ce qui s'y est fait ; à la suivante, les premiers entrent au palmarès.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn une_saison_de_classement(base: PgPool) {
    let banc = banc(base.clone());
    let mut cookies = Vec::new();
    for (nom, points) in [("Helia", 900), ("Vera", 100)] {
        let c = banc
            .joueur_confirme(&format!("{nom}@exemple.fr"), nom, MDP)
            .await;
        banc.appel(Method::GET, "/api/base", None, Some(&c)).await;
        sqlx::query("update bases set points = $2 where id = $1")
            .bind(numeros(&base, nom).await.1)
            .bind(points as i64)
            .execute(&base)
            .await
            .unwrap();
        cookies.push(c);
    }
    serveur::classements::ouvrir_la_saison(&base).await.unwrap();
    let vera = numeros(&base, "Vera").await.1;
    sqlx::query("update bases set points = 150 where id = $1")
        .bind(vera)
        .execute(&base)
        .await
        .unwrap();
    let lire = |saison: bool| {
        let banc = &banc;
        let cookie = cookies[0].clone();
        async move {
            let r = banc
                .appel(
                    Method::GET,
                    &format!("/api/classements?sorte=colons&portee=systeme&saison={saison}"),
                    None,
                    Some(&cookie),
                )
                .await;
            assert_eq!(r.statut, StatusCode::OK, "{:?}", r.corps);
            r.corps
        }
    };
    let toujours = lire(false).await;
    assert_eq!(toujours["lignes"][0]["pseudo"], "Helia");
    let saison = lire(true).await;
    assert_eq!(saison["lignes"].as_array().unwrap().len(), 1);
    assert_eq!(saison["lignes"][0]["pseudo"], "Vera");
    assert_eq!(saison["lignes"][0]["valeur"], 50.0);
    let reste = saison["fin_saison"].as_i64().unwrap() - heure_reelle();
    assert!(reste > 0 && reste <= 28 * 86_400, "{reste}");
    assert_eq!(saison["palmares"], json!([]));

    // Quatre semaines plus tard.
    sqlx::query("update classements_saison set saison = saison - 1")
        .execute(&base)
        .await
        .unwrap();
    serveur::classements::ouvrir_la_saison(&base).await.unwrap();
    serveur::classements::ouvrir_la_saison(&base).await.unwrap();
    let suite = lire(true).await;
    assert_eq!(suite["palmares"], json!(["Vera"]));
    assert_eq!(suite["lignes"], json!([]));
}

/// D2044 : une colonie qui n'a attaqué personne est à l'abri ses trois premiers jours ; dès qu'elle attaque, plus rien ne la couvre.
/// D2045 : l'État vend une pièce Gen. 2 sans vendeur, deux fois son prix.
#[test]
fn les_reglages_du_lot_4_tiennent() {
    let d = moteur::donnees::donnees();
    let r = &d.flottes.combat.raid;
    assert_eq!((r.abri_debut_s, r.reussis_max), (3 * 86_400, 2));
    let mut etat = moteur::etat::EtatBase::neuve(0);
    etat.tutoriel = moteur::etat::TUTO_LIBRE;
    etat.premiere_horde = true;
    etat.premiere_horde_le = Some(1_000);
    let abri = |e: &moteur::etat::EtatBase, t: i64| moteur::raids::abri_des_debuts(d, e, t);
    assert_eq!(abri(&etat, 2_000), Some(1_000 + r.abri_debut_s));
    assert_eq!(abri(&etat, 1_000 + r.abri_debut_s), None);
    etat.a_attaque = true;
    assert_eq!(abri(&etat, 2_000), None);
    assert!(d.metropole.regles.secours_x > 1.0);
}

/// D2055 : deux comptes à la même adresse, un don entre eux, un gros don entre deux inconnus ; une paire innocentée se tait.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn les_comptes_lies_et_les_dons_se_voient(base: PgPool) {
    use serveur::surveillance::{menage, noter, Passage, DON_SUSPECT_TX};

    let mut config = Config::pour_tests();
    config.comptes_moderation = vec!["preda@exemple.fr".into()];
    let banc = banc_avec(base.clone(), config);
    let preda = banc.joueur_confirme("preda@exemple.fr", "Preda", MDP).await;
    let mut id = Vec::new();
    for (nom, ip, navigateur) in [
        ("Alma", "203.0.113.7", "Firefox"),
        ("Bram", "203.0.113.7", "Firefox"),
        ("Cleo", "198.51.100.4", "Chrome"),
        ("Dino", "198.51.100.9", "Chrome"),
    ] {
        let c = banc
            .joueur_confirme(&format!("{nom}@exemple.fr"), nom, MDP)
            .await;
        banc.appel(Method::GET, "/api/base", None, Some(&c)).await;
        id.push(numeros(&base, nom).await.1);
        let requete = Request::builder()
            .uri("/api/session")
            .header(header::COOKIE, &c)
            .header(header::USER_AGENT, navigateur)
            .header("x-forwarded-for", ip)
            .body(Body::empty())
            .unwrap();
        let vu = tokio::spawn(banc.app.clone().oneshot(requete));
        assert_eq!(vu.await.unwrap().unwrap().status(), StatusCode::OK);
    }
    let passer = |de: usize, vers: usize, canal: &'static str, valeur_tx: f64, contre_tx: f64| {
        let p = Passage {
            de: id[de],
            vers: id[vers],
            canal,
            objet: "ferrite",
            quantite: 10.0,
            valeur_tx,
            contre_tx,
        };
        let base = base.clone();
        async move {
            noter(&mut base.acquire().await.unwrap(), p).await.unwrap();
        }
    };
    let lire = || async {
        let vu = banc
            .appel(Method::GET, "/api/moderation", None, Some(&preda))
            .await;
        assert_eq!(vu.statut, StatusCode::OK, "{:?}", vu.corps);
        vu.corps["paires"].as_array().unwrap().clone()
    };
    // Liés par l'adresse et le navigateur, sans rien s'être donné ; les deux autres n'ont rien en commun.
    let vues = lire().await;
    assert_eq!(vues.len(), 1, "{vues:?}");
    assert!(vues[0]["adresse"] == true && vues[0]["appareil"] == true);

    // Un petit don entre inconnus ne se montre pas ; une vente au juste prix non plus, même grosse ; un gros don, si.
    passer(2, 3, "depot", 500.0, 0.0).await;
    passer(3, 2, "comptoir", 9e6, 9e6).await;
    assert_eq!(lire().await.len(), 1);
    passer(2, 3, "depot", DON_SUSPECT_TX, 0.0).await;
    // Un achat payé bien trop cher est un don de l'acheteur au vendeur.
    passer(1, 0, "comptoir", 100.0, 900.0).await;
    let vues = lire().await;
    assert_eq!(vues.len(), 2, "{vues:?}");
    assert_eq!(vues[0]["echanges"], 1, "les comptes liés d'abord");
    let (donne, recu) = (&vues[0]["donne_tx"], &vues[0]["recu_tx"]);
    let vers_bram = if vues[0]["a"] == "Alma" { donne } else { recu };
    assert_eq!(vers_bram, 800, "{:?}", vues[0]);

    // Un dépôt refusé rentre chez lui : ce n'était pas un don.
    passer(3, 2, "retour", DON_SUSPECT_TX, 0.0).await;
    assert_eq!(lire().await.len(), 1);

    let vu = banc
        .appel(
            Method::POST,
            "/api/moderation",
            Some(json!({ "type": "innocenter", "a": "bram", "b": "Alma" })),
            Some(&preda),
        )
        .await;
    assert_eq!(vu.corps["paires"], json!([]), "{:?}", vu.corps);

    // Trente jours plus tard, plus rien n'est gardé.
    sqlx::query("update traces_connexion set vue_le = vue_le - interval '31 days'")
        .execute(&base)
        .await
        .unwrap();
    sqlx::query("update echanges set fait_le = fait_le - interval '31 days'")
        .execute(&base)
        .await
        .unwrap();
    menage(&base).await.unwrap();
    let reste: i64 = sqlx::query_scalar(
        "select (select count(*) from traces_connexion) + (select count(*) from echanges)",
    )
    .fetch_one(&base)
    .await
    .unwrap();
    assert_eq!(reste, 0);
}

/// D2056 : jouer comme un joueur : sa partie seulement, ni son compte, ni ses messages, ni celle des autres ; tout est écrit.
#[sqlx::test(migrator = "serveur::MIGRATIONS")]
async fn jouer_comme_un_joueur_pour_le_debloquer(base: PgPool) {
    let mut config = Config::pour_tests();
    config.comptes_moderation = vec!["mia@exemple.fr".into()];
    config.comptes_depannage = vec!["preda@exemple.fr".into()];
    let banc = banc_avec(base.clone(), config);
    let preda = banc.joueur_confirme("preda@exemple.fr", "Preda", MDP).await;
    let mia = banc.joueur_confirme("mia@exemple.fr", "Mia", MDP).await;
    let vera = banc.joueur_confirme("vera@exemple.fr", "Vera", MDP).await;
    for (c, nom) in [(&preda, "Preda"), (&mia, "Mia"), (&vera, "Vera")] {
        banc.appel(Method::GET, "/api/base", None, Some(c)).await;
        let (_, id) = numeros(&base, nom).await;
        regler_base(&base, id, |e| e.tutoriel = moteur::etat::TUTO_LIBRE).await;
    }
    let dit = json!({ "texte": "entre nous", "a": "Vera" });
    banc.appel(Method::POST, "/api/tchat", Some(dit), Some(&mia))
        .await;
    let entrer = |pseudo: &str, cookie: &str| {
        let (banc, cookie, corps) = (&banc, cookie.to_string(), json!({ "pseudo": pseudo }));
        async move {
            let ou = "/api/depannage-compte";
            banc.appel(Method::POST, ou, Some(corps), Some(&cookie))
                .await
        }
    };
    // Un modérateur ne suffit pas, et on ne joue pas comme un modérateur.
    for (pseudo, cookie, statut) in [
        ("Vera", &mia, StatusCode::NOT_FOUND),
        ("Vera", &vera, StatusCode::NOT_FOUND),
        ("Mia", &preda, StatusCode::FORBIDDEN),
        ("Personne", &preda, StatusCode::BAD_REQUEST),
    ] {
        assert_eq!(entrer(pseudo, cookie).await.statut, statut, "{pseudo}");
    }
    let acces = entrer("vera", &preda).await;
    assert_eq!(acces.statut, StatusCode::OK, "{:?}", acces.corps);
    let acces = acces.cookie.unwrap();
    let deux = format!("{preda}; {acces}");

    let lire = |chemin: &'static str, cookie: String| {
        let banc = &banc;
        async move { banc.appel(Method::GET, chemin, None, Some(&cookie)).await }
    };
    let moi = lire("/api/session", deux.clone()).await.corps["moi"].clone();
    assert_eq!(moi["pseudo"], "Vera");
    assert_eq!(moi["depanne_par"], "Preda");
    assert_eq!(moi["email"], "", "son adresse ne se montre pas");
    assert_eq!(
        lire("/api/base", deux.clone()).await.corps["nom"],
        "Avant-poste de Vera"
    );
    let radio = lire("/api/tchat", deux.clone()).await;
    assert_eq!(radio.corps["messages_prives"], json!([]));
    let radio = lire("/api/tchat", vera.clone()).await;
    assert_eq!(radio.corps["messages_prives"][0]["texte"], "entre nous");

    // Son compte et les autres colons restent hors d'atteinte ; sa partie, non.
    for (chemin, corps) in [
        ("/api/tchat", json!({ "texte": "bonjour" })),
        ("/api/compte/supprimer", json!({ "mot_de_passe": MDP })),
        ("/api/reglages", json!({})),
        ("/api/comptoir/acheter", json!({})),
        ("/api/raid", json!({})),
        ("/api/moderation", json!({})),
        ("/api/depannage-compte", json!({ "pseudo": "Mia" })),
    ] {
        let refus = banc
            .appel(Method::POST, chemin, Some(corps), Some(&deux))
            .await;
        assert_eq!(refus.corps["erreur"], "depannage", "{chemin}");
    }
    let geste = json!({ "type": "visiter", "lieu": "planete" });
    let joue = banc
        .appel(Method::POST, "/api/base/action", Some(geste), Some(&deux))
        .await;
    assert_ne!(joue.corps["erreur"], "depannage", "{:?}", joue.corps);

    // L'accès seul, ou avec la session d'un autre, n'ouvre rien.
    assert_eq!(
        lire("/api/session", acces.clone()).await.corps["moi"],
        Value::Null
    );
    let vole = lire("/api/session", format!("{mia}; {acces}")).await;
    assert_eq!(vole.corps["moi"]["pseudo"], "Mia");

    let journal = lire("/api/moderation", mia.clone()).await;
    assert_eq!(journal.corps["gestes"][0]["geste"], "depanner");
    assert_eq!(journal.corps["gestes"][0]["par"], "Preda");
    assert_eq!(journal.corps["depanne"], false);

    let fini = banc
        .appel(
            Method::POST,
            "/api/depannage-compte/quitter",
            None,
            Some(&deux),
        )
        .await;
    assert_eq!(fini.statut, StatusCode::OK);
    assert_eq!(
        lire("/api/session", deux).await.corps["moi"]["pseudo"],
        "Preda"
    );
}
