//! D1179 : les ordres de chaque camp d'une planète (`moteur::ordres`), posés par un stratège à côté du jeu avec la clé
//! des rapports (D1177). `POST /api/ordres/{planete}` les borne, les garde et dit ce qui a été corrigé ;
//! `GET /api/ordres/{planete}` les relit. Le serveur les lit au passage du front (`hordes::avancer`,
//! `front::synchroniser`) ; sans ordre en vigueur, les règles d'avant jouent.

use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::Json;
use moteur::donnees::donnees_de;
use moteur::ordres::{CampOrdres, OrdresEsprit, OrdresGouvernement};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::bases::maintenant_ms;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Un bulletin au plus par heure et par planète.
const BULLETIN_TOUTES_S: i64 = 3600;

/// Ce que le stratège envoie.
#[derive(Deserialize)]
pub struct DemandeOrdres {
    pub camp: CampOrdres,
    /// Les ordres du camp (`OrdresEsprit` ou `OrdresGouvernement`).
    pub ordres: serde_json::Value,
    /// Leur durée (secondes) ; par défaut un jour, au plus trois.
    pub duree_s: Option<i64>,
}

/// Ce que le serveur a gardé.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct OrdresPoses {
    pub camp: CampOrdres,
    /// Les ordres dans leurs bornes.
    #[ts(type = "unknown")]
    pub ordres: serde_json::Value,
    /// Ce qui a été corrigé pour les y ramener.
    pub corrections: Vec<String>,
    #[ts(type = "number")]
    pub expire_le: i64,
    /// Le bulletin a paru au Canal Radio.
    pub bulletin_publie: bool,
}

/// Les ordres en vigueur sur une planète.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct OrdresPlanete {
    pub planete: String,
    pub esprit: Option<OrdresEnVigueur<OrdresEsprit>>,
    pub gouvernement: Option<OrdresEnVigueur<OrdresGouvernement>>,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct OrdresEnVigueur<T: TS> {
    pub ordres: T,
    #[ts(type = "number")]
    pub donne_le: i64,
    #[ts(type = "number")]
    pub expire_le: i64,
}

fn nom(camp: CampOrdres) -> &'static str {
    match camp {
        CampOrdres::Esprit => "esprit",
        CampOrdres::Gouvernement => "gouvernement",
    }
}

/// Les ordres en vigueur d'un camp (`None` : aucun, ou expirés).
async fn en_vigueur<T: serde::de::DeserializeOwned>(
    c: &mut sqlx::PgConnection,
    planete: &str,
    camp: CampOrdres,
    instant: i64,
) -> Resultat<Option<(T, i64, i64)>> {
    let ligne: Option<(String, i64, i64)> = sqlx::query_as(
        "select ordres::text, donne_le, expire_le from ordres_camps \
         where planete = $1 and camp = $2 and expire_le > $3",
    )
    .bind(planete)
    .bind(nom(camp))
    .bind(instant)
    .fetch_optional(&mut *c)
    .await?;
    Ok(ligne.and_then(|(t, donne, expire)| {
        serde_json::from_str::<T>(&t)
            .ok()
            .map(|o| (o, donne, expire))
    }))
}

/// Les ordres de l'Esprit qui jouent maintenant (ceux d'avant sans ordre en vigueur).
pub(crate) async fn esprit(
    c: &mut sqlx::PgConnection,
    planete: &str,
    instant: i64,
) -> Resultat<OrdresEsprit> {
    Ok(en_vigueur(c, planete, CampOrdres::Esprit, instant)
        .await?
        .map(|(o, _, _)| o)
        .unwrap_or_default())
}

/// Les ordres du Gouvernement qui jouent maintenant.
pub(crate) async fn gouvernement(
    c: &mut sqlx::PgConnection,
    planete: &str,
    instant: i64,
) -> Resultat<OrdresGouvernement> {
    Ok(en_vigueur(c, planete, CampOrdres::Gouvernement, instant)
        .await?
        .map(|(o, _, _)| o)
        .unwrap_or_default())
}

/// `GET /api/ordres/{planete}` — les ordres en vigueur des deux camps.
pub async fn lire(
    State(etat): State<Etat>,
    en_tetes: HeaderMap,
    Path(planete): Path<String>,
) -> Resultat<Json<OrdresPlanete>> {
    // D1405 : un compte qui mène le Gouvernement lit ses ordres, pas ceux de l'Esprit.
    let tout = crate::rapports::autorise(&etat, &en_tetes).await.is_ok();
    if !tout {
        crate::rapports::autorise_gouvernement(&etat, &en_tetes, &planete).await?;
    }
    if !moteur::donnees::PLANETES_OUVERTES.contains(&planete.as_str()) {
        return Err(ErreurApi::Introuvable);
    }
    let mut c = etat.base.acquire().await?;
    let instant = maintenant_ms().div_euclid(1000);
    let vigueur = |(ordres, donne_le, expire_le)| OrdresEnVigueur {
        ordres,
        donne_le,
        expire_le,
    };
    Ok(Json(OrdresPlanete {
        esprit: if tout {
            en_vigueur(&mut c, &planete, CampOrdres::Esprit, instant)
                .await?
                .map(vigueur)
        } else {
            None
        },
        gouvernement: en_vigueur(&mut c, &planete, CampOrdres::Gouvernement, instant)
            .await?
            .map(|(ordres, donne_le, expire_le)| OrdresEnVigueur {
                ordres,
                donne_le,
                expire_le,
            }),
        planete,
    }))
}

/// `POST /api/ordres/{planete}` — pose les ordres d'un camp, bornés.
pub async fn poser(
    State(etat): State<Etat>,
    en_tetes: HeaderMap,
    Path(planete): Path<String>,
    Json(demande): Json<DemandeOrdres>,
) -> Resultat<Json<OrdresPoses>> {
    // D1405 : les ordres du Gouvernement, aussi par un compte qui le mène ; ceux de l'Esprit, par la clé seulement.
    match demande.camp {
        CampOrdres::Esprit => crate::rapports::autorise(&etat, &en_tetes).await?,
        CampOrdres::Gouvernement => {
            crate::rapports::autorise_gouvernement(&etat, &en_tetes, &planete).await?
        }
    }
    if !etat
        .limites
        .autoriser("ordres", 60, std::time::Duration::from_secs(60))
    {
        return Err(ErreurApi::TropDeDemandes);
    }
    if !moteur::donnees::PLANETES_OUVERTES.contains(&planete.as_str()) {
        return Err(ErreurApi::Introuvable);
    }
    let d = donnees_de(&planete);
    let instant = maintenant_ms().div_euclid(1000);
    let expire_le = instant + moteur::ordres::duree(demande.duree_s);
    let mut transaction = etat.base.begin().await?;
    let mut bulletin_publie = false;
    let (ordres, mut corrections) = match demande.camp {
        CampOrdres::Esprit => {
            let o: OrdresEsprit = serde_json::from_value(demande.ordres)
                .map_err(|_| ErreurApi::Invalide("ordres"))?;
            let (o, mut c) = moteur::ordres::borner_esprit(d, &o);
            // E4 (D1302) : ses gestes sur les couvées.
            for g in &o.couvees {
                let ruche = i32::try_from(g.couvee).unwrap_or(i32::MAX);
                if let Err(e) = crate::gestion_etat::appliquer_geste_couvee(
                    &mut transaction,
                    &planete,
                    ruche,
                    &g.geste,
                    "esprit",
                    instant,
                )
                .await
                {
                    c.push(format!(
                        "couvees : geste refusé sur la couvée {} ({e})",
                        g.couvee
                    ));
                }
            }
            (serde_json::to_value(o).unwrap_or_default(), c)
        }
        CampOrdres::Gouvernement => {
            let o: OrdresGouvernement = serde_json::from_value(demande.ordres)
                .map_err(|_| ErreurApi::Invalide("ordres"))?;
            let (mut o, mut c) = moteur::ordres::borner_gouvernement(d, &o);
            if let Some(texte) = o.bulletin.clone() {
                // G7 : un bulletin par heure au plus, au Canal Radio de la planète (comme une nouvelle de PNN).
                let recent: bool = sqlx::query_scalar(
                    "select exists(select 1 from nouvelles where planete = $1 and genre = 'bulletin' \
                     and paru_le > now() - make_interval(secs => $2))",
                )
                .bind(&planete)
                .bind(BULLETIN_TOUTES_S as f64)
                .fetch_one(&mut *transaction)
                .await?;
                match crate::tchat::nettoyer(&texte) {
                    Some(propre) if !recent => {
                        sqlx::query(
                            "insert into nouvelles (planete, genre, pillard, origine, cible, paru_le) \
                             values ($1, 'bulletin', '', $1, $2, now())",
                        )
                        .bind(&planete)
                        .bind(&propre)
                        .execute(&mut *transaction)
                        .await?;
                        bulletin_publie = true;
                    }
                    Some(_) => {
                        c.push("bulletin : un par heure au plus, pas publié".into());
                        o.bulletin = None;
                    }
                    None => {
                        c.push(
                            "bulletin : vide ou trop long pour le Canal Radio, pas publié".into(),
                        );
                        o.bulletin = None;
                    }
                }
            }
            // G8 (D1198) : ses gestes sur les bastions, comme ceux d'un compte admin, une fois.
            for g in &o.bastions {
                if let Err(e) = crate::gestion_etat::appliquer_geste(
                    &mut transaction,
                    &planete,
                    g.bastion,
                    &g.geste,
                    "gouvernement",
                    instant,
                )
                .await
                {
                    c.push(format!(
                        "bastions : geste refusé sur le bastion {} ({e})",
                        g.bastion
                    ));
                }
            }
            // G9 (D1301) : ses gestes sur les structures à Chantier.
            for g in &o.structures {
                if let Err(e) = crate::gestion_etat::appliquer_geste_structure(
                    &mut transaction,
                    &planete,
                    &g.structure,
                    &g.geste,
                    "gouvernement",
                    instant,
                )
                .await
                {
                    c.push(format!(
                        "structures : geste refusé sur {} ({e})",
                        g.structure
                    ));
                }
            }
            (serde_json::to_value(o).unwrap_or_default(), c)
        }
    };
    corrections.dedup();
    let texte = ordres.to_string();
    sqlx::query(
        "insert into ordres_camps (planete, camp, ordres, donne_le, expire_le) values ($1, $2, $3::jsonb, $4, $5) \
         on conflict (planete, camp) do update set ordres = excluded.ordres, donne_le = excluded.donne_le, \
         expire_le = excluded.expire_le",
    )
    .bind(&planete)
    .bind(nom(demande.camp))
    .bind(&texte)
    .bind(instant)
    .bind(expire_le)
    .execute(&mut *transaction)
    .await?;
    sqlx::query(
        "insert into ordres_camps_historique (planete, camp, ordres, corrections, donne_le, expire_le) \
         values ($1, $2, $3::jsonb, $4::jsonb, $5, $6)",
    )
    .bind(&planete)
    .bind(nom(demande.camp))
    .bind(&texte)
    .bind(serde_json::to_string(&corrections).unwrap_or_default())
    .bind(instant)
    .bind(expire_le)
    .execute(&mut *transaction)
    .await?;
    sqlx::query("delete from ordres_camps_historique where donne_le < $1")
        .bind(instant - 30 * 86_400)
        .execute(&mut *transaction)
        .await?;
    transaction.commit().await?;
    Ok(Json(OrdresPoses {
        camp: demande.camp,
        ordres,
        corrections,
        expire_le,
        bulletin_publie,
    }))
}
