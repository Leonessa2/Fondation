//! D1198 (Preda, 18/12 : « en tant que compte admin je dois pouvoir gérer les items dans les Superviseurs, bastions,
//! Métropoles, Capitale, couvées, infrastructures… comme si un joueur était en charge de ces bâtiments, avec un
//! fonctionnement automatique si personne ne s'en charge ; et l'Esprit terran et zerg se serviront de ce système ») :
//! les gestes d'un compte admin sur les structures d'État : les bastions (D1198), puis les structures à Chantier
//! (Superviseurs, Métropoles, Capitale, infrastructures, D1301), les couvées de l'Essaim (D1302).

use axum::extract::{Path, Query, State};
use axum::Json;
use moteur::donnees::donnees_de;
use moteur::front::{EtatBastion, GesteBastion, GestionBastion};
use moteur::gestion_structures::{GesteCouvee, GesteStructure, GestionCouvee, GestionStructure};

use crate::bases::{maintenant_ms, Horloge};
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Vrai si ce compte gère les structures d'État (`COMPTES_ADMIN`).
pub(crate) fn gestionnaire(etat: &Etat, connecte: &Connecte) -> bool {
    etat.config
        .comptes_admin
        .contains(&connecte.email.to_lowercase())
}

/// D1407 : vrai si ce compte gère les bastions et les structures de cette planète : un compte admin, ou un compte qui
/// en mène le Gouvernement (`COMPTES_GOUVERNEMENT`, valable en production). Les couvées restent aux comptes admin.
pub(crate) fn gouverne(etat: &Etat, connecte: &Connecte, planete: &str) -> bool {
    gestionnaire(etat, connecte)
        || etat
            .config
            .planetes_gouvernees(&connecte.email)
            .iter()
            .any(|p| p == planete)
}

/// D1412 : la planète d'un geste (`?planete=aliare`) ; absente, celle de la base du compte.
#[derive(serde::Deserialize)]
pub struct PlaneteVisee {
    planete: Option<String>,
}

/// D1407, D1412 : la planète que vise un geste sur un bastion ou une structure, le pseudo de qui le fait et l'heure : celle
/// de sa base sur sa planète, l'heure réelle ailleurs (comme les ordres). 404 si le compte n'en mène pas le Gouvernement.
async fn planete_visee(
    etat: &Etat,
    connecte: &Connecte,
    connexion: &mut sqlx::PgConnection,
    voulue: Option<String>,
) -> Resultat<(String, String, i64)> {
    type Ligne = (
        String,
        Option<String>,
        Option<i64>,
        Option<i16>,
        Option<i64>,
    );
    let (pseudo, sienne, decalage_s, vitesse, vitesse_depuis): Ligne = sqlx::query_as(
        "select c.pseudo, b.planete, b.decalage_s, b.vitesse, b.vitesse_depuis from comptes c \
         left join bases b on b.compte_id = c.id where c.id = $1",
    )
    .bind(connecte.compte_id)
    .fetch_optional(&mut *connexion)
    .await?
    .ok_or(ErreurApi::Introuvable)?;
    let planete = voulue
        .or_else(|| sienne.clone())
        .ok_or(ErreurApi::Introuvable)?;
    if !moteur::donnees::PLANETES_OUVERTES.contains(&planete.as_str())
        || !gouverne(etat, connecte, &planete)
    {
        return Err(ErreurApi::Introuvable);
    }
    let instant = match (decalage_s, vitesse, vitesse_depuis) {
        (Some(decalage_s), Some(vitesse), Some(vitesse_depuis))
            if sienne.as_ref() == Some(&planete) =>
        {
            Horloge {
                decalage_s,
                vitesse,
                vitesse_depuis,
            }
            .heure(maintenant_ms())
        }
        _ => maintenant_ms().div_euclid(1000),
    };
    Ok((planete, pseudo, instant))
}

/// Applique un geste à un bastion de la planète, sous le nom `gerant`, et l'enregistre. Rend son nouvel état (les
/// champs de sa garnison et de son Dépôt ; le reste tel qu'enregistré).
pub(crate) async fn appliquer_geste(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    rang: usize,
    geste: &GesteBastion,
    gerant: &str,
    instant: i64,
) -> Resultat<EtatBastion> {
    let d = donnees_de(planete);
    if rang >= d.carte.bastions.len() {
        return Err(ErreurApi::Introuvable);
    }
    let niveaux = crate::front::niveaux_chantiers(&mut *connexion, planete).await?;
    let regles = moteur::batiments_etat::regles_front(d, &niveaux);
    let r = regles.bastion(rang);
    type Ligne = (
        f64,
        f64,
        f64,
        f64,
        i64,
        Option<i64>,
        Option<i64>,
        f64,
        f64,
        Option<f64>,
        Option<i32>,
        String,
    );
    let ligne: Option<Ligne> = sqlx::query_as(
        "select munitions_kg, carburant_kg, plaques, etat_pct, maj_le, tombe_le, nettoye_le, escouades_perdues, \
         combats_escouades, tourelles, robots, gestion::text from bastions where planete = $1 and bastion = $2 \
         for update",
    )
    .bind(planete)
    .bind(i32::try_from(rang).unwrap_or(i32::MAX))
    .fetch_optional(&mut *connexion)
    .await?;
    let Some((
        munitions_kg,
        carburant_kg,
        plaques,
        etat_pct,
        maj_le,
        tombe_le,
        nettoye_le,
        escouades_perdues,
        combats_escouades,
        tourelles,
        robots,
        gestion,
    )) = ligne
    else {
        return Err(ErreurApi::Introuvable);
    };
    let mut b = EtatBastion::neuf(r, maj_le);
    b.munitions_kg = munitions_kg;
    b.carburant_kg = carburant_kg;
    b.plaques = plaques;
    b.etat_pct = etat_pct;
    b.tombe_le = tombe_le;
    b.nettoye_le = nettoye_le;
    b.escouades_perdues = escouades_perdues;
    b.combats_escouades = combats_escouades;
    b.tourelles = tourelles.unwrap_or(if tombe_le.is_some() {
        0.0
    } else {
        f64::from(r.garnison.emplacements)
    });
    b.robots = robots.and_then(|n| u32::try_from(n).ok());
    b.gestion = serde_json::from_str::<GestionBastion>(&gestion).unwrap_or_default();
    let robots_max = d.capitale.ateliers_capitale.constructeur.robots_max;
    b.gerer(r, geste, gerant, robots_max, instant)
        .map_err(|refus| ErreurApi::Regle(refus.code()))?;
    sqlx::query(
        "update bastions set escouades_perdues = $3, combats_escouades = $4, tourelles = $5, robots = $6, \
         gestion = $7::jsonb where planete = $1 and bastion = $2",
    )
    .bind(planete)
    .bind(i32::try_from(rang).unwrap_or(i32::MAX))
    .bind(b.escouades_perdues)
    .bind(b.combats_escouades)
    .bind(b.tourelles)
    .bind(b.robots.and_then(|n| i32::try_from(n).ok()))
    .bind(serde_json::to_string(&b.gestion).map_err(|_| ErreurApi::Interne)?)
    .execute(&mut *connexion)
    .await?;
    Ok(b)
}

/// `POST /api/etat/bastions/{rang}` — un geste de gestion sur un bastion (D1198), sur la planète visée (D1412).
pub async fn gerer_bastion(
    State(etat): State<Etat>,
    connecte: Connecte,
    Path(rang): Path<usize>,
    Query(visee): Query<PlaneteVisee>,
    Json(geste): Json<GesteBastion>,
) -> Resultat<Json<EtatBastion>> {
    let mut transaction = etat.base.begin().await?;
    let (planete, pseudo, instant) =
        planete_visee(&etat, &connecte, &mut transaction, visee.planete).await?;
    let b = appliquer_geste(&mut transaction, &planete, rang, &geste, &pseudo, instant).await?;
    transaction.commit().await?;
    Ok(Json(b))
}

/// D1301 : applique un geste à une structure à Chantier de la planète (`superviseur:2`, `metropole:x`, `capitale`,
/// `infra:<id>`), sous le nom `gerant`, et l'enregistre dans le réseau de l'État. Rend sa gestion et ses robots au
/// Chantier.
pub(crate) async fn appliquer_geste_structure(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    id: &str,
    geste: &GesteStructure,
    gerant: &str,
    instant: i64,
) -> Resultat<(GestionStructure, u32)> {
    let d = donnees_de(planete);
    if !moteur::gestion_structures::structures(d)
        .iter()
        .any(|s| s == id)
    {
        return Err(ErreurApi::Introuvable);
    }
    let mut res = crate::trains_etat::lire(&mut *connexion, planete, instant, true).await?;
    // D1305 : la place du Dépôt et de la Cuve d'une Métropole suit le niveau de son Dépôt d'État.
    let niveaux = crate::front::niveaux_chantiers(&mut *connexion, planete).await?;
    res.gerer(d, &niveaux, id, geste, gerant, instant)
        .map_err(|refus| ErreurApi::Regle(refus.code()))?;
    crate::trains_etat::ecrire(&mut *connexion, planete, &res).await?;
    Ok((res.gestion(id), res.robots_de(d, id)))
}

/// Ce que rend un geste sur une structure à Chantier : sa gestion et ses robots au Chantier.
#[derive(Debug, serde::Serialize)]
pub struct GestionRendue {
    pub gestion: GestionStructure,
    pub robots: u32,
}

/// `POST /api/etat/structures/{id}` — un geste de gestion sur une structure à Chantier (D1301), sur la
/// planète visée (D1412).
pub async fn gerer_structure(
    State(etat): State<Etat>,
    connecte: Connecte,
    Path(id): Path<String>,
    Query(visee): Query<PlaneteVisee>,
    Json(geste): Json<GesteStructure>,
) -> Resultat<Json<GestionRendue>> {
    let mut transaction = etat.base.begin().await?;
    let (planete, pseudo, instant) =
        planete_visee(&etat, &connecte, &mut transaction, visee.planete).await?;
    let (gestion, robots) =
        appliquer_geste_structure(&mut transaction, &planete, &id, &geste, &pseudo, instant)
            .await?;
    transaction.commit().await?;
    Ok(Json(GestionRendue { gestion, robots }))
}

/// D1302 : un geste sur la couvée `ruche` d'une planète, par `gerant` (un compte admin, ou « esprit » pour ses ordres).
/// Une couvée inconnue ou détruite : 404.
pub(crate) async fn appliquer_geste_couvee(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    ruche: i32,
    geste: &GesteCouvee,
    gerant: &str,
    instant: i64,
) -> Resultat<GestionCouvee> {
    let d = donnees_de(planete);
    let texte: Option<String> = sqlx::query_scalar(
        "select gestion::text from couvees where planete = $1 and ruche = $2 and detruite_le is null for update",
    )
    .bind(planete)
    .bind(ruche)
    .fetch_optional(&mut *connexion)
    .await?;
    let texte = texte.ok_or(ErreurApi::Introuvable)?;
    let mut gestion: GestionCouvee = serde_json::from_str(&texte).unwrap_or_default();
    gestion
        .gerer(d, geste, gerant, instant)
        .map_err(|refus| ErreurApi::Regle(refus.code()))?;
    sqlx::query("update couvees set gestion = $3::jsonb where planete = $1 and ruche = $2")
        .bind(planete)
        .bind(ruche)
        .bind(serde_json::to_string(&gestion).unwrap_or_else(|_| "{}".into()))
        .execute(&mut *connexion)
        .await?;
    Ok(gestion)
}

/// `POST /api/etat/couvees/{ruche}` — un geste d'un compte admin sur une couvée de sa planète (D1302).
pub async fn gerer_couvee(
    State(etat): State<Etat>,
    connecte: Connecte,
    Path(ruche): Path<i32>,
    Json(geste): Json<GesteCouvee>,
) -> Resultat<Json<GestionCouvee>> {
    if !gestionnaire(&etat, &connecte) {
        return Err(ErreurApi::Introuvable);
    }
    let mut transaction = etat.base.begin().await?;
    type Ligne = (String, String, i64, i16, i64);
    let (planete, pseudo, decalage_s, vitesse, vitesse_depuis): Ligne = sqlx::query_as(
        "select b.planete, c.pseudo, b.decalage_s, b.vitesse, b.vitesse_depuis from bases b \
         join comptes c on c.id = b.compte_id where b.compte_id = $1",
    )
    .bind(connecte.compte_id)
    .fetch_optional(&mut *transaction)
    .await?
    .ok_or(ErreurApi::Introuvable)?;
    let instant = Horloge {
        decalage_s,
        vitesse,
        vitesse_depuis,
    }
    .heure(maintenant_ms());
    let gestion =
        appliquer_geste_couvee(&mut transaction, &planete, ruche, &geste, &pseudo, instant).await?;
    transaction.commit().await?;
    Ok(Json(gestion))
}
