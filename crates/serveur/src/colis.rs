//! Les colis (D949, cadre D948) : un colon achète un paquet et y met ce qu'il veut de son Entrepôt. Seul son
//! propriétaire connaît le contenu. Un colis n'est jamais effacé ; chacun de ses changements passe par
//! [`transition`], qui ne déplace le colis que depuis l'état attendu, et la base de données inscrit elle-même
//! chaque changement dans son historique (migration 0044).

use std::collections::BTreeMap;
use std::time::Duration;

use axum::extract::State;
use axum::Json;
use moteur::actions::Refus;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::{enregistrer, ma_base, regle, ReponseBase};
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Les états d'un colis qui comptent dans la limite par colon (pas encore arrivés au bout).
pub(crate) const EN_COURS: [&str; 4] = ["pret", "vers_gare", "en_course", "en_gare"];

/// Une étape de l'historique d'un colis.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct EtapeColis {
    #[ts(type = "number")]
    pub instant: i64,
    pub evenement: String,
    pub etat: String,
    pub lieu: String,
    /// La base qui a agi (son nom), s'il y en a une.
    pub acteur: Option<String>,
    pub detail: String,
}

/// Un colis de son propriétaire, avec son contenu et son historique.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct Colis {
    pub id: String,
    pub contenu: BTreeMap<String, f64>,
    pub poids_kg: f64,
    #[ts(type = "number")]
    pub prix_tx: i64,
    pub etat: String,
    pub lieu: String,
    #[ts(type = "number")]
    pub cree_le: i64,
    #[ts(type = "number")]
    pub maj_le: i64,
    pub historique: Vec<EtapeColis>,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct MesColis {
    pub colis: Vec<Colis>,
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeEmballer {
    /// Objet → quantité prise à l'Entrepôt.
    pub contenu: BTreeMap<String, f64>,
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeColis {
    pub colis: String,
}

fn limite_colis(etat: &Etat, connecte: &Connecte) -> Resultat<()> {
    let cle = format!("colis:{}", connecte.compte_id);
    if etat.limites.autoriser(&cle, 30, Duration::from_secs(60)) {
        Ok(())
    } else {
        Err(ErreurApi::TropDeDemandes)
    }
}

fn identifiant(texte: &str) -> Resultat<Uuid> {
    Uuid::parse_str(texte).map_err(|_| ErreurApi::Invalide("colis"))
}

/// Un changement de colis.
pub(crate) struct Transition<'a> {
    pub colis: Uuid,
    /// Les états d'où il peut partir ; s'il n'y est plus, rien ne change et le refus tombe.
    pub depuis: &'a [&'a str],
    pub vers: &'a str,
    pub lieu: &'a str,
    pub evenement: &'a str,
    pub acteur: Option<Uuid>,
    pub instant: i64,
    pub detail: &'a str,
}

/// Le seul chemin pour faire changer un colis d'état : une seule ligne, depuis un état attendu, sinon `refus`.
/// L'historique est écrit par la base de données dans la même transaction.
pub(crate) async fn transition(
    connexion: &mut sqlx::PgConnection,
    t: &Transition<'_>,
    refus: Refus,
) -> Resultat<()> {
    let depuis: Vec<String> = t.depuis.iter().map(|s| (*s).to_string()).collect();
    let fait = sqlx::query(
        "update colis set etat = $3, lieu = $4, evenement = $5, acteur = $6, maj_le = $7, detail = $8 \
         where id = $1 and etat = any($2)",
    )
    .bind(t.colis)
    .bind(&depuis)
    .bind(t.vers)
    .bind(t.lieu)
    .bind(t.evenement)
    .bind(t.acteur)
    .bind(t.instant)
    .bind(t.detail)
    .execute(&mut *connexion)
    .await?;
    if fait.rows_affected() == 1 {
        Ok(())
    } else {
        Err(regle(refus))
    }
}

/// `GET /api/colis` — ses colis : ceux en cours, puis les derniers finis, avec leur historique.
pub async fn mes_colis(State(etat): State<Etat>, connecte: Connecte) -> Resultat<Json<MesColis>> {
    let mut connexion = etat.base.begin().await?;
    // D950 : ses courses avancent d'abord, pour que l'état et l'historique soient ceux d'aujourd'hui.
    let (moi, planete, instant, _) =
        crate::courses::ma_lecture(&mut connexion, connecte.compte_id).await?;
    crate::courses::avancer(
        &mut connexion,
        moteur::donnees::donnees_de(&planete),
        &planete,
        instant,
    )
    .await?;
    type Ligne = (Uuid, String, f64, i64, String, String, i64, i64);
    let lignes: Vec<Ligne> = sqlx::query_as(
        "select id, contenu::text, poids_kg, prix_tx, etat, lieu, cree_le, maj_le from colis \
         where proprietaire = $1 order by (etat = any($2)) desc, maj_le desc limit 60",
    )
    .bind(moi)
    .bind(
        EN_COURS
            .iter()
            .map(|s| (*s).to_string())
            .collect::<Vec<_>>(),
    )
    .fetch_all(&mut *connexion)
    .await?;
    let ids: Vec<Uuid> = lignes.iter().map(|l| l.0).collect();
    type Etape = (Uuid, i64, String, String, String, Option<String>, String);
    let etapes: Vec<Etape> = sqlx::query_as(
        "select h.colis, h.instant, h.evenement, h.etat, h.lieu, b.nom, h.detail from colis_historique h \
         left join bases b on b.id = h.acteur where h.colis = any($1) order by h.id",
    )
    .bind(&ids)
    .fetch_all(&mut *connexion)
    .await?;
    let mut historiques: BTreeMap<Uuid, Vec<EtapeColis>> = BTreeMap::new();
    for (colis, instant, evenement, etat, lieu, acteur, detail) in etapes {
        historiques.entry(colis).or_default().push(EtapeColis {
            instant,
            evenement,
            etat,
            lieu,
            acteur,
            detail,
        });
    }
    let mut colis = Vec::with_capacity(lignes.len());
    for (id, contenu, poids_kg, prix_tx, etat, lieu, cree_le, maj_le) in lignes {
        colis.push(Colis {
            id: id.to_string(),
            contenu: serde_json::from_str(&contenu).map_err(|_| ErreurApi::Invalide("colis"))?,
            poids_kg,
            prix_tx,
            etat,
            lieu,
            cree_le,
            maj_le,
            historique: historiques.remove(&id).unwrap_or_default(),
        });
    }
    connexion.commit().await?;
    Ok(Json(MesColis { colis }))
}

/// `POST /api/colis/emballer` — acheter un paquet et y mettre ce qu'on prend à l'Entrepôt.
pub async fn emballer(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeEmballer>,
) -> Resultat<Json<ReponseBase>> {
    limite_colis(&etat, &connecte)?;
    let mut transaction = etat.base.begin().await?;
    let mut moi = ma_base(&mut transaction, connecte.compte_id).await?;
    let d = moteur::donnees::donnees_de(&moi.planete);
    let en_cours: i64 =
        sqlx::query_scalar("select count(*) from colis where proprietaire = $1 and etat = any($2)")
            .bind(moi.id)
            .bind(
                EN_COURS
                    .iter()
                    .map(|s| (*s).to_string())
                    .collect::<Vec<_>>(),
            )
            .fetch_one(&mut *transaction)
            .await?;
    if en_cours >= i64::from(d.ligues.colis.par_colon_max) {
        return Err(regle(Refus::TropDeColis));
    }
    let (poids, prix) =
        moteur::fret::emballer(d, &mut moi.etat, &demande.contenu).map_err(regle)?;
    let contenu =
        serde_json::to_string(&demande.contenu).map_err(|_| ErreurApi::Invalide("colis"))?;
    sqlx::query(
        "insert into colis (planete, proprietaire, contenu, poids_kg, prix_tx, etat, lieu, cree_le, maj_le, \
         evenement, acteur) values ($1, $2, $3::jsonb, $4, $5, 'pret', 'base', $6, $6, 'emballe', $2)",
    )
    .bind(&moi.planete)
    .bind(moi.id)
    .bind(contenu)
    .bind(poids)
    .bind(prix)
    .bind(moi.instant)
    .execute(&mut *transaction)
    .await?;
    // D1748.
    moi.badge("trop_de_ruban");
    enregistrer(&mut transaction, moi.id, &moi.etat).await?;
    transaction.commit().await?;
    Ok(moi.reponse(&etat, &connecte))
}

/// `POST /api/colis/deballer` — défaire un colis encore à sa base : tout revient à l'Entrepôt.
pub async fn deballer(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeColis>,
) -> Resultat<Json<ReponseBase>> {
    limite_colis(&etat, &connecte)?;
    let colis = identifiant(&demande.colis)?;
    let mut transaction = etat.base.begin().await?;
    let mut moi = ma_base(&mut transaction, connecte.compte_id).await?;
    let d = moteur::donnees::donnees_de(&moi.planete);
    let contenu: Option<String> = sqlx::query_scalar(
        "select contenu::text from colis where id = $1 and proprietaire = $2 and etat = 'pret' \
         and lieu = 'base' for update",
    )
    .bind(colis)
    .bind(moi.id)
    .fetch_optional(&mut *transaction)
    .await?;
    let contenu: BTreeMap<String, f64> =
        serde_json::from_str(&contenu.ok_or_else(|| regle(Refus::ColisAbsent))?)
            .map_err(|_| ErreurApi::Invalide("colis"))?;
    moteur::fret::deballer(d, &mut moi.etat, &contenu).map_err(regle)?;
    let t = Transition {
        colis,
        depuis: &["pret"],
        vers: "deballe",
        lieu: "base",
        evenement: "deballe",
        acteur: Some(moi.id),
        instant: moi.instant,
        detail: "",
    };
    transition(&mut transaction, &t, Refus::ColisAbsent).await?;
    enregistrer(&mut transaction, moi.id, &moi.etat).await?;
    transaction.commit().await?;
    Ok(moi.reponse(&etat, &connecte))
}
