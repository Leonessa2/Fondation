//! D1545 : les missions de l'Appeau (Preda, 22/12 : « réveiller un nid pour subir sa vague afin de soulager un front / des
//! bastions »). `GET /api/appeau` : les bastions les plus abîmés de la planète, et le nid à réveiller pour chacun ;
//! `POST /api/appeau` : le colon réveille ce nid, dont une horde part vers sa base (table `hordes`, prise au vrai stock de la
//! couvée, D1320). Tant que dure le répit, `hordes::avancer` ne laisse plus ce nid frapper son bastion. Les règles et la
//! récompense sont dans `moteur::appeau`.

use std::time::Duration;

use axum::extract::State;
use axum::Json;
use moteur::appeau::{self, EmpecheAppeau, MissionAppeau};
use moteur::donnees::{donnees_de, Donnees, Point};
use moteur::etat::EtatBase;
use moteur::hordes as regles;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::{enregistrer, ma_base, ReponseBase};
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;
use crate::hordes::{partir, Depart, Vivante};

/// Les missions de l'Appeau proposées à un colon.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct MissionsAppeau {
    pub missions: Vec<MissionAppeau>,
    /// Pourquoi il ne peut pas en prendre une maintenant (rien : il peut).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub empeche: Option<EmpecheAppeau>,
    /// Quand l'Appeau se rallume, après une horde trop récente.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub libre_le: Option<i64>,
}

/// Réveiller le nid qui presse ce bastion.
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeAppeau {
    pub bastion: usize,
    pub ruche: usize,
}

/// Une mission prête à partir : ce que voit le colon, et ce qu'il faut pour lancer la horde.
struct Prete {
    mission: MissionAppeau,
    chemin: moteur::trajets::Chemin,
    nid: Vivante,
}

/// Les nids réveillés de la planète qui laissent encore leur bastion tranquille.
pub(crate) async fn en_repit(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    instant: i64,
) -> Resultat<Vec<i32>> {
    let d = donnees_de(planete);
    let lignes: Vec<(i32, i64)> = sqlx::query_as(
        "select ruche, depart from hordes where planete = $1 and appeau is not null",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    Ok(lignes
        .into_iter()
        .filter(|&(_, depart)| appeau::en_repit(d, depart, instant))
        .map(|(ruche, _)| ruche)
        .collect())
}

/// L'arrivée de la dernière horde sur cette base (ou de celle en marche) ; la première du jeu libre compte (D1368).
async fn derniere(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    compte_id: Uuid,
    base: &EtatBase,
) -> Resultat<Option<i64>> {
    let arrivee: Option<i64> =
        sqlx::query_scalar("select max(arrivee) from hordes where planete = $1 and cible = $2")
            .bind(planete)
            .bind(format!("base:{compte_id}"))
            .fetch_one(&mut *connexion)
            .await?;
    Ok(arrivee.max(base.premiere_horde_le))
}

/// La horde de ce nid contre cette base, son chemin et son arrivée ; rien s'il ne peut pas l'atteindre ou n'a pas assez
/// d'unités prêtes.
fn preparer(
    d: &Donnees,
    base: &EtatBase,
    ruptures: &[moteur::marees::Rupture],
    (nid, lieu): (&Vivante, Point),
    (bastion, etat_pct): (usize, f64),
    instant: i64,
) -> Option<Prete> {
    let ruche = usize::try_from(nid.ruche).ok()?;
    let niveau = regles::niveau(d, nid.nee_le, instant);
    let dispo = nid.stock.as_ref()?.unites.floor().max(0.0) as usize;
    let point = base.position(d);
    // Au sol si elle arrive à temps, sinon par les airs. À vol d'oiseau déjà trop loin : pas de chemin à chercher.
    let max_h = d.front.appeau.trajet_max_h;
    let h = &d.front.hordes;
    let oiseau = moteur::trajets::distance(lieu, point);
    let trace = |aerienne: bool| {
        let vitesse = if aerienne {
            h.vitesse_air_u_h
        } else {
            h.vitesse_sol_u_h
        };
        if oiseau > vitesse * max_h {
            return None;
        }
        regles::tracer(d, ruptures, lieu, point, aerienne, instant)
            .filter(|(_, arrivee)| (arrivee - instant) as f64 <= max_h * 3600.0)
    };
    let (sol, (chemin, arrivee)) = trace(false)
        .map(|c| (true, c))
        .or_else(|| trace(true).map(|c| (false, c)))?;
    let melange = regles::unites(d, niveau, !sol);
    if !sol && !regles::frappe_au_sol(d, &melange) {
        return None;
    }
    let unites = appeau::horde(d, base, ruche, &melange, instant, dispo);
    if unites.is_empty() || regles::total(&unites) > dispo {
        return None;
    }
    let chances = appeau::chances(d, base, ruche, &unites, arrivee);
    Some(Prete {
        mission: MissionAppeau {
            bastion,
            etat_pct,
            ruche,
            niveau,
            aerienne: !sol,
            unites,
            arrivee,
            chances,
            prime_tx: appeau::prime(d, base),
        },
        chemin,
        nid: nid.clone(),
    })
}

/// Les missions du moment : les bastions en service les plus abîmés d'abord, chacun avec le nid le plus proche de la base
/// parmi ceux qui le pressent.
async fn missions(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    base: &EtatBase,
    instant: i64,
) -> Resultat<Vec<Prete>> {
    let d = donnees_de(planete);
    let ruptures = crate::superviseurs::ruptures(&mut *connexion, planete).await?;
    let repit = en_repit(&mut *connexion, planete, instant).await?;
    let nids = crate::hordes::vivantes(&mut *connexion, planete).await?;
    let ici = base.position(d);
    // Chaque nid et le bastion qui l'attire.
    let mut presses: Vec<(usize, f64, &Vivante)> = nids
        .iter()
        .filter(|n| n.nee_le <= instant && !repit.contains(&n.ruche))
        .filter_map(|n| {
            let b = regles::bastion_attire(d, &base.bastions, n.point)?;
            Some((b, base.bastions.get(&b)?.etat_pct, n))
        })
        .collect();
    presses.sort_by(|a, b| {
        a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)).then(
            moteur::trajets::distance(a.2.point, ici)
                .total_cmp(&moteur::trajets::distance(b.2.point, ici)),
        )
    });
    let mut pretes: Vec<Prete> = Vec::new();
    for (bastion, etat_pct, nid) in presses {
        if pretes.len() >= d.front.appeau.propositions {
            break;
        }
        if pretes.iter().any(|p| p.mission.bastion == bastion) {
            continue;
        }
        pretes.extend(preparer(
            d,
            base,
            &ruptures,
            (nid, nid.point),
            (bastion, etat_pct),
            instant,
        ));
    }
    Ok(pretes)
}

/// `GET /api/appeau` : ce que la Capitale propose à ce colon. Rien ne change : la base est lue telle qu'elle est.
pub async fn lire(State(etat): State<Etat>, connecte: Connecte) -> Resultat<Json<MissionsAppeau>> {
    let cle = format!("appeau:{}", connecte.compte_id);
    if !etat.limites.autoriser(&cle, 60, Duration::from_secs(60)) {
        return Err(ErreurApi::TropDeDemandes);
    }
    let mut transaction = etat.base.begin().await?;
    let ma = ma_base(&mut transaction, connecte.compte_id).await?;
    let d = donnees_de(&ma.planete);
    let derniere = derniere(&mut transaction, &ma.planete, connecte.compte_id, &ma.etat).await?;
    let empeche = appeau::empeche(d, &ma.etat, derniere, ma.instant);
    let missions = if empeche == Some(EmpecheAppeau::PasEncore) {
        Vec::new()
    } else {
        missions(&mut transaction, &ma.planete, &ma.etat, ma.instant).await?
    };
    // Lire ne fait rien avancer : le passage du monde fait par `ma_base` est abandonné.
    transaction.rollback().await?;
    Ok(Json(MissionsAppeau {
        missions: missions.into_iter().map(|p| p.mission).collect(),
        empeche,
        libre_le: derniere
            .filter(|_| empeche == Some(EmpecheAppeau::Repos))
            .map(|t| appeau::libre_le(d, t)),
    }))
}

/// `POST /api/appeau` : le colon réveille ce nid. Sa horde part tout de suite et devient la vague de la base.
pub async fn reveiller(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeAppeau>,
) -> Resultat<Json<ReponseBase>> {
    let cle = format!("reveiller:{}", connecte.compte_id);
    if !etat.limites.autoriser(&cle, 20, Duration::from_secs(60)) {
        return Err(ErreurApi::TropDeDemandes);
    }
    let mut transaction = etat.base.begin().await?;
    let mut ma = ma_base(&mut transaction, connecte.compte_id).await?;
    let d = donnees_de(&ma.planete);
    let derniere = derniere(&mut transaction, &ma.planete, connecte.compte_id, &ma.etat).await?;
    if appeau::empeche(d, &ma.etat, derniere, ma.instant).is_some() {
        return Err(ErreurApi::Invalide("appeau"));
    }
    let choisie = missions(&mut transaction, &ma.planete, &ma.etat, ma.instant)
        .await?
        .into_iter()
        .find(|p| p.mission.bastion == demande.bastion && p.mission.ruche == demande.ruche)
        .ok_or(ErreurApi::Invalide("nid"))?;
    let Prete {
        mission,
        chemin,
        nid,
    } = choisie;
    let mut stock = nid.stock.ok_or(ErreurApi::Invalide("nid"))?;
    let cible = format!("base:{}", connecte.compte_id);
    let horde = Depart {
        ruche: nid.ruche,
        cible: &cible,
        aerienne: mission.aerienne,
        unites: &mission.unites,
        chemin: &chemin,
        arrivee: mission.arrivee,
    };
    let id = partir(&mut transaction, &ma.planete, horde, &mut stock, ma.instant).await?;
    sqlx::query("update hordes set appeau = $2, appeau_par = $3, remise = true where id = $1")
        .bind(id)
        .bind(i32::try_from(mission.bastion).unwrap_or(i32::MAX))
        .bind(connecte.compte_id)
        .execute(&mut *transaction)
        .await?;
    ma.etat.vague = Some(moteur::combat::Vague {
        ruche: mission.ruche,
        arrivee: mission.arrivee,
        unites: mission.unites,
        aerienne: mission.aerienne,
        tutoriel: false,
        premiere: false,
        appeau: Some(mission.bastion),
    });
    enregistrer(&mut transaction, ma.id, &ma.etat).await?;
    transaction.commit().await?;
    Ok(ma.reponse(&etat, &connecte))
}
