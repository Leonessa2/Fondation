//! D1865 : l'argent confié à un Trader, côté serveur : qui en prend, qui a placé chez qui, et la fin de chaque placement. Les
//! règles et les comptes sont dans `moteur::placements`.

use std::time::Duration;

use axum::extract::State;
use axum::Json;
use moteur::etat::{EtatBase, TUTO_LIBRE};
use moteur::placements::{comptes, confier, montant_max, places, point, rendement, Point};
use moteur::types::Ligue;
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::{enregistrer, lire_etat, ma_base, maintenant_ms, regle, Horloge, ReponseBase};
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;
use crate::raids::LigneBase;

/// Le placement de ce colon.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct MonPlacement {
    pub trader: String,
    #[ts(type = "number")]
    pub montant_tx: i64,
    /// Ce qui lui reviendrait maintenant, la part du Trader déjà retirée.
    #[ts(type = "number")]
    pub vaut_tx: i64,
    /// Heures réelles, en secondes : quand il peut le reprendre, quand il revient tout seul.
    #[ts(type = "number")]
    pub reprise: i64,
    #[ts(type = "number")]
    pub fin: i64,
}

/// Un Trader qui prend l'argent des colons.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct OffrePlacement {
    pub base: String,
    pub places: usize,
    #[ts(type = "number")]
    pub max_tx: i64,
    /// Ce qu'un placement aurait fait depuis une semaine (ou depuis qu'il en prend), en % ; absent le premier jour.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub semaine_pct: Option<f64>,
}

/// Un colon qui a placé chez ce Trader.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct ClientPlacement {
    pub base: String,
    #[ts(type = "number")]
    pub montant_tx: i64,
    /// Ce que le Trader toucherait maintenant.
    #[ts(type = "number")]
    pub part_tx: i64,
    #[ts(type = "number")]
    pub fin: i64,
}

/// `GET /api/placements`.
#[derive(Default, Serialize, TS)]
#[ts(export)]
pub struct ReponsePlacements {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub mien: Option<MonPlacement>,
    pub offres: Vec<OffrePlacement>,
    /// Pour un Trader : ses clients, et combien il peut en avoir.
    pub clients: Vec<ClientPlacement>,
    pub clients_max: usize,
}

/// Placer chez le Trader de cette base.
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandePlacement {
    pub base: String,
    #[ts(type = "number")]
    pub montant_tx: i64,
}

/// Le Trader, son nom, le montant, son point de départ, l'heure du placement et celle de sa fin.
type Ligne = (Option<Uuid>, String, i64, f64, f64, i64, i64);

fn limiter(etat: &Etat, connecte: &Connecte) -> Resultat<()> {
    let cle = format!("placements:{}", connecte.compte_id);
    if etat.limites.autoriser(&cle, 60, Duration::from_secs(60)) {
        Ok(())
    } else {
        Err(ErreurApi::TropDeDemandes)
    }
}

/// Une base à cette heure ; le marché avec, s'il s'agit d'un Trader (une copie, tant qu'on ne l'enregistre pas).
async fn ouvrir(c: &mut PgConnection, id: Uuid) -> Resultat<Option<(LigneBase, EtatBase, i64)>> {
    let ligne: Option<LigneBase> = sqlx::query_as(
        "select id, compte_id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
         from bases where id = $1",
    )
    .bind(id)
    .fetch_optional(&mut *c)
    .await?;
    let Some(ligne) = ligne else {
        return Ok(None);
    };
    let instant = Horloge {
        decalage_s: ligne.5,
        vitesse: ligne.6,
        vitesse_depuis: ligne.7,
    }
    .heure(maintenant_ms());
    let mut etat = lire_etat(&ligne.4)?;
    moteur::temps::avancer_avec(etat.donnees(), &mut etat, instant);
    if etat.ligue == Some(Ligue::Trader) {
        crate::marche::lire_tout(c, &mut etat).await?;
    }
    Ok(Some((ligne, etat, instant)))
}

fn ou_en_est(trader: &(LigneBase, EtatBase, i64)) -> Option<Point> {
    point(trader.1.donnees(), &trader.1, trader.2)
}

async fn nombre_de_clients(c: &mut PgConnection, trader: Uuid) -> Resultat<usize> {
    let n: i64 = sqlx::query_scalar("select count(*) from placements where trader = $1")
        .bind(trader)
        .fetch_one(c)
        .await?;
    Ok(usize::try_from(n).unwrap_or(0))
}

/// `GET /api/placements` — son placement, les Traders de sa planète qui en prennent, et ses clients s'il en est un.
pub async fn lire(
    State(etat): State<Etat>,
    connecte: Connecte,
) -> Resultat<Json<ReponsePlacements>> {
    let mut c = etat.base.acquire().await?;
    let mut reponse = ReponsePlacements::default();
    let Some(moi) = crate::etats_lus::du_joueur(&mut c, connecte.compte_id).await? else {
        return Ok(Json(reponse));
    };
    let d = moi.etat.donnees();
    if moi.etat.ligue == Some(Ligue::Trader) {
        let Some(trader) = ouvrir(&mut c, moi.id).await? else {
            return Ok(Json(reponse));
        };
        reponse.clients_max = places(d, &trader.1);
        let ici = ou_en_est(&trader);
        let lignes: Vec<(String, i64, f64, f64, i64)> = sqlx::query_as(
            "select b.nom, p.montant_tx, p.resultat, p.plafond, extract(epoch from p.fin)::bigint \
             from placements p join bases b on b.id = p.client where p.trader = $1 order by p.fin",
        )
        .bind(moi.id)
        .fetch_all(&mut *c)
        .await?;
        for (base, montant_tx, resultat, plafond, fin) in lignes {
            let depart = Point { resultat, plafond };
            reponse.clients.push(ClientPlacement {
                base,
                montant_tx,
                part_tx: comptes(d, montant_tx, depart, ici).part_tx,
                fin,
            });
        }
    }
    let mien: Option<Ligne> = sqlx::query_as(
        "select trader, trader_nom, montant_tx, resultat, plafond, \
         extract(epoch from place_le)::bigint, extract(epoch from fin)::bigint \
         from placements where client = $1",
    )
    .bind(moi.id)
    .fetch_optional(&mut *c)
    .await?;
    if let Some((id, nom, montant_tx, resultat, plafond, place_le, fin)) = mien {
        let trader = match id {
            Some(id) => ouvrir(&mut c, id).await?,
            None => None,
        };
        let depart = Point { resultat, plafond };
        let k = comptes(d, montant_tx, depart, trader.as_ref().and_then(ou_en_est));
        reponse.mien = Some(MonPlacement {
            trader: nom,
            montant_tx,
            vaut_tx: k.rendu_tx,
            reprise: place_le + d.metiers.trader.placements.avant_reprise_h * 3600,
            fin,
        });
    } else if moi.etat.tutoriel >= TUTO_LIBRE && moi.etat.ligue != Some(Ligue::Trader) {
        let colonies = crate::etats_lus::colonies(&mut c, Some(&moi.planete)).await?;
        for t in colonies
            .iter()
            .filter(|t| t.id != moi.id && t.etat.placements_ouverts)
        {
            let libres = places(t.etat.donnees(), &t.etat)
                .saturating_sub(nombre_de_clients(&mut c, t.id).await?);
            if libres == 0 {
                continue;
            }
            let semaine_pct = semaine(&mut c, t.id).await?;
            reponse.offres.push(OffrePlacement {
                base: t.nom.clone(),
                places: libres,
                max_tx: montant_max(t.etat.donnees(), &t.etat),
                semaine_pct,
            });
        }
    }
    Ok(Json(reponse))
}

/// Ce qu'un placement chez ce Trader aurait fait depuis son plus ancien relevé, en %.
async fn semaine(c: &mut PgConnection, trader: Uuid) -> Resultat<Option<f64>> {
    let depart: Option<(f64, f64)> = sqlx::query_as(
        "select resultat, plafond from placements_releves where trader = $1 and jour < current_date \
         order by jour limit 1",
    )
    .bind(trader)
    .fetch_optional(&mut *c)
    .await?;
    let Some((resultat, plafond)) = depart else {
        return Ok(None);
    };
    let Some(t) = ouvrir(c, trader).await? else {
        return Ok(None);
    };
    let r = ou_en_est(&t).map(|p| rendement(t.1.donnees(), Point { resultat, plafond }, p));
    Ok(r.map(|r| (r * 1000.0).round() / 10.0))
}

/// `POST /api/placements/placer` — confie des TX à ce Trader pour une semaine. Rend la base du colon.
pub async fn placer(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandePlacement>,
) -> Resultat<Json<ReponseBase>> {
    limiter(&etat, &connecte)?;
    let mut transaction = etat.base.begin().await?;
    // Les deux bases, toujours dans le même ordre ; les places du Trader ne bougent plus.
    let ids: Vec<(Uuid,)> = sqlx::query_as(
        "select id from bases where compte_id = $1 or nom = $2 order by id for update",
    )
    .bind(connecte.compte_id)
    .bind(&demande.base)
    .fetch_all(&mut *transaction)
    .await?;
    let mut moi = ma_base(&mut transaction, connecte.compte_id).await?;
    let autre = ids
        .iter()
        .map(|x| x.0)
        .find(|id| *id != moi.id)
        .ok_or(ErreurApi::Invalide("base"))?;
    let (ligne, trader, instant) = ouvrir(&mut transaction, autre)
        .await?
        .ok_or(ErreurApi::Introuvable)?;
    if ligne.3 != moi.planete {
        return Err(ErreurApi::Invalide("base"));
    }
    let d = trader.donnees();
    if !trader.placements_ouverts
        || nombre_de_clients(&mut transaction, autre).await? >= places(d, &trader)
    {
        return Err(ErreurApi::Regle("placement_complet".into()));
    }
    let depart = confier(d, &trader, &mut moi.etat, demande.montant_tx, instant).map_err(regle)?;
    let fait = sqlx::query(
        "insert into placements (client, trader, trader_nom, montant_tx, resultat, plafond, fin) \
         values ($1, $2, $3, $4, $5, $6, now() + make_interval(days => $7)) on conflict do nothing",
    )
    .bind(moi.id)
    .bind(autre)
    .bind(&ligne.2)
    .bind(demande.montant_tx)
    .bind(depart.resultat)
    .bind(depart.plafond)
    .bind(i32::try_from(d.metiers.trader.placements.jours).unwrap_or(7))
    .execute(&mut *transaction)
    .await?;
    if fait.rows_affected() == 0 {
        return Err(ErreurApi::Regle("placement_en_cours".into()));
    }
    enregistrer(&mut transaction, moi.id, &moi.etat).await?;
    transaction.commit().await?;
    Ok(moi.reponse(&etat, &connecte))
}

/// Verrouille le colon et son Trader, dans l'ordre. `false` : le placement n'est plus là.
async fn verrouiller(c: &mut PgConnection, client: Uuid) -> Resultat<bool> {
    let ids: Vec<(Uuid,)> = sqlx::query_as(
        "select id from bases where id = $1 or id = (select trader from placements where client = $1) \
         order by id for update",
    )
    .bind(client)
    .fetch_all(&mut *c)
    .await?;
    let la: Option<(Option<Uuid>,)> =
        sqlx::query_as("select trader from placements where client = $1 for update")
            .bind(client)
            .fetch_optional(&mut *c)
            .await?;
    Ok(la.is_some_and(|(t,)| t.is_none_or(|t| ids.iter().any(|x| x.0 == t))))
}

/// Finit le placement de ce colon (les deux bases sont verrouillées) : lui reçoit son argent, le Trader sa part.
async fn clore(
    c: &mut PgConnection,
    client: Uuid,
    etat: &mut EtatBase,
    instant: i64,
) -> Resultat<()> {
    let (trader, nom, montant_tx, resultat, plafond): (Option<Uuid>, String, i64, f64, f64) =
        sqlx::query_as(
            "delete from placements where client = $1 \
             returning trader, trader_nom, montant_tx, resultat, plafond",
        )
        .bind(client)
        .fetch_one(&mut *c)
        .await?;
    let mut trader = match trader {
        Some(id) => ouvrir(&mut *c, id).await?,
        None => None,
    };
    let d = etat.donnees();
    let depart = Point { resultat, plafond };
    let k = comptes(d, montant_tx, depart, trader.as_ref().and_then(ou_en_est));
    moteur::placements::rendre(etat, &nom, montant_tx, k, instant);
    if let Some((ligne, t, heure)) = trader.as_mut().filter(|_| k.part_tx > 0) {
        moteur::placements::toucher(t.donnees(), t, k, *heure);
        enregistrer(&mut *c, ligne.0, t).await?;
    }
    Ok(())
}

/// `POST /api/placements/reprendre` — le colon reprend son argent avant la fin. Rend sa base.
pub async fn reprendre(
    State(etat): State<Etat>,
    connecte: Connecte,
) -> Resultat<Json<ReponseBase>> {
    limiter(&etat, &connecte)?;
    let mut transaction = etat.base.begin().await?;
    let id: Uuid = sqlx::query_scalar("select id from bases where compte_id = $1")
        .bind(connecte.compte_id)
        .fetch_optional(&mut *transaction)
        .await?
        .ok_or(ErreurApi::Introuvable)?;
    if !verrouiller(&mut transaction, id).await? {
        return Err(ErreurApi::Introuvable);
    }
    let mut moi = ma_base(&mut transaction, connecte.compte_id).await?;
    let attente = moi.etat.donnees().metiers.trader.placements.avant_reprise_h;
    let mur: bool = sqlx::query_scalar(
        "select trader is null or place_le <= now() - make_interval(hours => $2) \
         from placements where client = $1",
    )
    .bind(id)
    .bind(i32::try_from(attente).unwrap_or(72))
    .fetch_one(&mut *transaction)
    .await?;
    if !mur {
        return Err(ErreurApi::Regle("placement_trop_tot".into()));
    }
    let instant = moi.instant;
    clore(&mut transaction, id, &mut moi.etat, instant).await?;
    enregistrer(&mut transaction, id, &moi.etat).await?;
    transaction.commit().await?;
    Ok(moi.reponse(&etat, &connecte))
}

/// Chaque minute : les placements à leur fin (ou dont le Trader est parti) reviennent aux colons. Rend combien.
pub async fn avancer(base: &PgPool) -> Resultat<usize> {
    let finis: Vec<Uuid> =
        sqlx::query_scalar("select client from placements where fin <= now() or trader is null")
            .fetch_all(base)
            .await?;
    let mut faits = 0;
    for client in finis {
        match un_placement(base, client).await {
            Ok(true) => faits += 1,
            Ok(false) => {}
            Err(erreur) => tracing::error!("placement de {client} : {erreur:?}"),
        }
    }
    Ok(faits)
}

async fn un_placement(base: &PgPool, client: Uuid) -> Resultat<bool> {
    let mut transaction = base.begin().await?;
    if !verrouiller(&mut transaction, client).await? {
        return Ok(false);
    }
    let Some((_, mut etat, instant)) = ouvrir(&mut transaction, client).await? else {
        return Ok(false);
    };
    clore(&mut transaction, client, &mut etat, instant).await?;
    enregistrer(&mut transaction, client, &etat).await?;
    transaction.commit().await?;
    Ok(true)
}

/// À chaque cloche : le point du jour de chaque Trader qui prend l'argent des colons.
pub async fn relever(base: &PgPool) -> Resultat<()> {
    sqlx::query("delete from placements_releves where jour < current_date - 7")
        .execute(base)
        .await?;
    let traders: Vec<Uuid> = sqlx::query_scalar(
        "select id from bases b where etat->'placements_ouverts' is not null and not exists \
         (select 1 from placements_releves r where r.trader = b.id and r.jour = current_date)",
    )
    .fetch_all(base)
    .await?;
    for id in traders {
        let mut c = base.acquire().await?;
        let Some(p) = ouvrir(&mut c, id).await?.as_ref().and_then(ou_en_est) else {
            continue;
        };
        sqlx::query(
            "insert into placements_releves (trader, resultat, plafond) values ($1, $2, $3) \
             on conflict do nothing",
        )
        .bind(id)
        .bind(p.resultat)
        .bind(p.plafond)
        .execute(&mut *c)
        .await?;
    }
    Ok(())
}
