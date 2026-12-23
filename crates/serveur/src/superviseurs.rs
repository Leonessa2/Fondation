//! L'état des Superviseurs (BIBLE §12.2, D817) : l'infrastructure de la carte que l'autre planète peut
//! attaquer. Une flotte armée en escale dans une Métropole d'une autre planète part saboter un de ses
//! Superviseurs ; PNN (Preda Network News) l'annonce à toute la planète à l'heure de l'attaque. Tombé à 0 %,
//! le Superviseur coupe les colons de son rayon des infos de la planète et du tchat (Canal Radio). Le moteur
//! calcule l'état à partir des coups ; le serveur les garde.

use std::time::Duration;

use axum::extract::{Path, State};
use axum::Json;
use moteur::donnees::donnees_de;
use moteur::etat::EtatBase;
use moteur::superviseurs::{Coup, EtatSuperviseur, ReglesSuperviseurs};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::{
    enregistrer, lire_etat, maintenant_ms, regle, temps_reglable, Horloge, ReponseBase,
};
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Les chiffres des Superviseurs (les mêmes sur toutes les planètes).
pub fn regles() -> &'static ReglesSuperviseurs {
    &moteur::donnees::donnees().flottes.combat.sabotage
}

/// D936 : les règles des Superviseurs de la planète, chacun avec le Radar de sa région (projets de la Capitale).
pub async fn regles_radar(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
) -> Resultat<ReglesSuperviseurs> {
    let niveaux = crate::front::niveaux_chantiers(connexion, planete).await?;
    Ok(regles().par_region(donnees_de(planete), &niveaux))
}

/// Les Superviseurs d'une planète : leur état, par rang.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct Superviseurs {
    /// Par rang : les Superviseurs, puis les Métropoles et la Capitale (D829).
    pub etats: Vec<EtatSuperviseur>,
    /// Les structures d'État, par rang : `superviseur:N`, `metropole:ID`, `capitale` (D829).
    pub structures: Vec<String>,
    /// Leur rayon, en unités de carte.
    pub rayon_u: f64,
    /// D847 : celles que l'Essaim de la planète a prises (hors service tant qu'il les tient).
    pub prises: Vec<String>,
    /// D891 : par Superviseur, les frais d'acheminement prélevés sur les dépôts des colons ces dernières 24 h (sa Douane).
    #[ts(type = "Array<number>")]
    pub taxes_24h: Vec<i64>,
    /// D1160 : par Superviseur, les plaques de sa gare pour se réparer.
    pub plaques_gares: Vec<f64>,
}

/// Envoyer une flotte en escale saboter un Superviseur de cette planète (D817).
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeSabotage {
    pub flotte: usize,
    pub planete: String,
    pub superviseur: usize,
    /// D829 : une Métropole (`metropole:ID`) ou la Capitale (`capitale`) plutôt que le Superviseur ; D862 : un
    /// bastion (`bastion:N`, à partir de 0).
    #[serde(default)]
    #[ts(optional)]
    pub cible: Option<String>,
}

/// L'heure réelle, en secondes.
fn maintenant_s() -> i64 {
    maintenant_ms().div_euclid(1000)
}

/// Les coups reçus par les Superviseurs d'une planète, par rang (les 90 derniers jours : il se répare bien avant ;
/// D1127, une structure infestée laissée 90 jours sans désinfection est oubliée par l'Essaim, PROVISOIRE Q-K212).
pub(crate) async fn coups(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
) -> Resultat<Vec<Vec<Coup>>> {
    let n = moteur::superviseurs::structures(donnees_de(planete)).len();
    let lignes: Vec<(i32, i64, f64)> = sqlx::query_as(
        "select superviseur, floor(extract(epoch from arrivee_le))::bigint, degats from sabotages \
         where planete = $1 and superviseur >= 0 and arrivee_le > now() - interval '90 days'",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    let mut par_rang = vec![Vec::new(); n];
    // D827 : les brasiers des Tempêtes solaires des 7 derniers jours qui ont atteint un Superviseur.
    let ici = donnees_de(planete);
    let eteints = feux_eteints(connexion, planete).await?;
    let t = maintenant_s();
    for (rang, coup) in moteur::dangers::coups_des_brasiers(ici, &eteints, t - 7 * 86_400, t) {
        if let Some(liste) = par_rang.get_mut(rang) {
            liste.push(coup);
        }
    }
    for (rang, instant, degats_pct) in lignes {
        if let Some(liste) = usize::try_from(rang).ok().and_then(|r| par_rang.get_mut(r)) {
            liste.push(Coup {
                instant,
                degats_pct,
            });
        }
    }
    // D938 : les hordes de l'Essaim arrivées sur un Superviseur (très rarement) l'abîment comme une attaque ; D1113 : un
    // vrai combat contre lui, à son niveau et avec ses tourelles.
    // D1160 : leurs soins, avec les plaques de leur gare.
    let soins: Vec<(i32, i64, f64)> = sqlx::query_as(
        "select structure, instant, pct from soins_structures where planete = $1 and instant > $2",
    )
    .bind(planete)
    .bind(t - 90 * 86_400)
    .fetch_all(&mut *connexion)
    .await?;
    for (rang, instant, pct) in soins {
        if let Some(liste) = usize::try_from(rang).ok().and_then(|r| par_rang.get_mut(r)) {
            liste.push(Coup::soin(instant, pct));
        }
    }
    let niveaux = crate::front::niveaux_chantiers(&mut *connexion, planete).await?;
    let hordes: Vec<(String, i64, String)> = sqlx::query_as(
        "select cible, arrivee, unites::text from hordes where planete = $1 \
         and cible like 'superviseur:%' and arrivee <= $2",
    )
    .bind(planete)
    .bind(t)
    .fetch_all(&mut *connexion)
    .await?;
    for (cible, instant, unites) in hordes {
        let unites: Vec<(String, usize)> = serde_json::from_str(&unites).unwrap_or_default();
        let rang = cible
            .strip_prefix("superviseur:")
            .and_then(|n| n.parse::<usize>().ok());
        let cible = rang.and_then(|r| moteur::superviseurs::cible_infra(ici, &niveaux, r));
        if let (Some(liste), Some(cible)) = (rang.and_then(|r| par_rang.get_mut(r)), cible) {
            liste.push(Coup {
                instant,
                degats_pct: moteur::hordes::degats_superviseur(ici, &unites, &cible, instant),
            });
        }
    }
    Ok(par_rang)
}

/// Les feux de la Tempête solaire éteints sur cette planète ces 7 derniers jours (D827).
pub async fn feux_eteints(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
) -> Resultat<moteur::dangers::Eteints> {
    let lignes: Vec<(String, i64)> = sqlx::query_as(
        "select foyer, eteint_le from feux_eteints          where planete = $1 and cree_le > now() - interval '7 days'",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    Ok(lignes.into_iter().collect())
}

/// Garde les feux que la base a éteints pendant l'action (D827) : le premier qui l'éteint compte.
pub async fn garder_feux_eteints(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    base_id: Uuid,
    eteints: &moteur::dangers::Eteints,
) -> Resultat<()> {
    for (foyer, le) in eteints {
        sqlx::query(
            "insert into feux_eteints (planete, foyer, eteint_le, base_id) \
             values ($1, $2, $3, $4) on conflict do nothing",
        )
        .bind(planete)
        .bind(foyer)
        .bind(le)
        .bind(base_id)
        .execute(&mut *connexion)
        .await?;
    }
    Ok(())
}

/// L'état des Superviseurs d'une planète à l'instant `t` (secondes, temps réel).
pub async fn etats(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    t: i64,
) -> Resultat<Vec<EtatSuperviseur>> {
    // D891, D892 : un Superviseur répare au niveau de son Globe, une Métropole ou la Capitale de ses Remparts.
    let niveaux = crate::front::niveaux_chantiers(&mut *connexion, planete).await?;

    // D847 : une structure prise par l'Essaim est hors service tant qu'elle n'est pas reprise.
    let prises = crate::essaims::prises(&mut *connexion, planete).await?;
    let liste = moteur::superviseurs::structures(donnees_de(planete));
    Ok(coups(&mut *connexion, planete)
        .await?
        .iter()
        .zip(liste)
        .enumerate()
        .map(|(rang, (c, (id, _)))| {
            let r = &moteur::batiments_etat::regles_structure(donnees_de(planete), &niveaux, rang);
            if prises.contains(&id) {
                EtatSuperviseur {
                    pct: 0.0,
                    infeste: false,
                }
            } else {
                moteur::superviseurs::etat(r, c, t)
            }
        })
        .collect())
}

/// Les Métropoles et la Capitale de la planète hors service à l'instant (D829), pour le moteur.
pub async fn structures_hs(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
) -> Resultat<std::collections::BTreeSet<String>> {
    let liste = moteur::superviseurs::structures(donnees_de(planete));
    let n = donnees_de(planete).carte.superviseurs.len();
    Ok(etats(connexion, planete, maintenant_s())
        .await?
        .iter()
        .zip(liste)
        .skip(n)
        .filter(|(e, _)| e.hors_service())
        .map(|(_, (id, _))| id)
        .collect())
}

/// D893 (D1000) : les barrages endommagés de la planète, réparés ou non (ceux du dernier mois), pour le moteur.
pub async fn ruptures(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
) -> Resultat<Vec<moteur::marees::Rupture>> {
    let lignes: Vec<(i16, i64, i64)> = sqlx::query_as(
        "select barrage, debut, fin from barrages_rompus where planete = $1 and fin > $2 order by debut",
    )
    .bind(planete)
    .bind(maintenant_s() - 31 * 86_400)
    .fetch_all(&mut *connexion)
    .await?;
    // D1458 : ceux que les attaques ont fait céder, en plus de ceux du panneau d'essai.
    let crues = crate::infrastructures::crues(&mut *connexion, planete, maintenant_s()).await?;
    Ok(lignes
        .into_iter()
        .map(|(barrage, debut, fin)| moteur::marees::Rupture {
            barrage: u8::try_from(barrage).unwrap_or(0),
            debut,
            fin,
        })
        .chain(crues)
        .collect())
}

/// Le Superviseur hors service qui coupe cette base des infos et du tchat de sa planète, et s'il est infesté (D1127).
pub async fn coupure(
    connexion: &mut sqlx::PgConnection,
    base_id: Uuid,
) -> Resultat<Option<(usize, bool)>> {
    let (planete, texte): (String, String) =
        sqlx::query_as("select planete, etat::text from bases where id = $1")
            .bind(base_id)
            .fetch_one(&mut *connexion)
            .await?;
    let ici = donnees_de(&planete);
    let point = lire_etat(&texte)?.position(ici);
    let etats = etats(connexion, &planete, maintenant_s()).await?;
    Ok(moteur::superviseurs::coupe(ici, regles(), point, &etats)
        .map(|rang| (rang, etats[rang].infeste)))
}

/// `GET /api/superviseurs/{planete}` — l'état des Superviseurs d'une planète (la sienne ou une autre).
pub async fn superviseurs(
    State(etat): State<Etat>,
    _connecte: Connecte,
    Path(planete): Path<String>,
) -> Resultat<Json<Superviseurs>> {
    if !moteur::donnees::PLANETES_OUVERTES.contains(&planete.as_str()) {
        return Err(ErreurApi::Invalide("planete"));
    }
    let mut connexion = etat.base.acquire().await?;
    Ok(Json(Superviseurs {
        etats: etats(&mut connexion, &planete, maintenant_s()).await?,
        structures: moteur::superviseurs::structures(donnees_de(&planete))
            .into_iter()
            .map(|(id, _)| id)
            .collect(),
        rayon_u: regles().rayon_u,
        prises: crate::essaims::prises(&mut connexion, &planete)
            .await?
            .into_iter()
            .collect(),
        taxes_24h: taxes_24h(&mut connexion, &planete).await?,
        plaques_gares: {
            let d = donnees_de(&planete);
            let lignes: Vec<(String, f64)> = sqlx::query_as(
                "select lieu, quantite from etat_stocks where planete = $1 and objet = 'plaque' and lieu like 'gare:%'",
            )
            .bind(&planete)
            .fetch_all(&mut *connexion)
            .await?;
            (0..d.carte.superviseurs.len())
                .map(|k| {
                    let gare = moteur::registre::gare(k);
                    lignes
                        .iter()
                        .find(|(l, _)| *l == gare)
                        .map_or(0.0, |(_, q)| q.max(0.0))
                })
                .collect()
        },
    }))
}

/// D891 : les frais d'acheminement prélevés par chaque Superviseur ces dernières 24 h (dépôts des colons).
async fn taxes_24h(connexion: &mut sqlx::PgConnection, planete: &str) -> Resultat<Vec<i64>> {
    let mut taxes = vec![0; donnees_de(planete).carte.superviseurs.len()];
    let lignes: Vec<(i32, i64)> = sqlx::query_as(
        "select superviseur, sum(acheminement_tx)::bigint from bastion_livraisons \
         where planete = $1 and superviseur is not null and cree_le > now() - interval '24 hours' group by superviseur",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    for (rang, tx) in lignes {
        if let Some(t) = usize::try_from(rang).ok().and_then(|r| taxes.get_mut(r)) {
            *t = tx;
        }
    }
    Ok(taxes)
}

/// `POST /api/saboter` — une flotte armée en escale part saboter un Superviseur de cette planète (D817).
/// PNN l'annoncera à toute la planète à l'heure de l'attaque.
pub async fn saboter(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeSabotage>,
) -> Resultat<Json<ReponseBase>> {
    let cle = format!("raid:{}", connecte.compte_id);
    if !etat.limites.autoriser(&cle, 30, Duration::from_secs(60)) {
        return Err(ErreurApi::TropDeDemandes);
    }
    if !moteur::donnees::PLANETES_OUVERTES.contains(&demande.planete.as_str()) {
        return Err(ErreurApi::Invalide("planete"));
    }
    crate::raids::resoudre(&etat, connecte.compte_id).await;
    let mut transaction = etat.base.begin().await?;
    type Ligne = (Uuid, String, String, String, i64, i16, i64);
    let (id, nom, planete, texte, decalage_s, vitesse, vitesse_depuis): Ligne = sqlx::query_as(
        "select id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
         from bases where compte_id = $1 for update",
    )
    .bind(connecte.compte_id)
    .fetch_optional(&mut *transaction)
    .await?
    .ok_or(ErreurApi::Introuvable)?;
    if planete == demande.planete {
        return Err(ErreurApi::Invalide("planete"));
    }
    let horloge = Horloge {
        decalage_s,
        vitesse,
        vitesse_depuis,
    };
    let instant = horloge.heure(maintenant_ms());
    let mut base = lire_etat(&texte)?;
    moteur::temps::avancer_avec(base.donnees(), &mut base, instant);
    // Comme pour raider (D687) : il faut être Major.
    if moteur::vue::grade(&base) != moteur::vue::Grade::Major {
        return Err(ErreurApi::Regle("raid_grade".into()));
    }
    let ici = donnees_de(&demande.planete);
    let d = base.donnees();
    // D862 : un bastion du front, attaqué comme un Superviseur ; la ligne porte le bastion (superviseur = -1).
    // D1112 : la cible à son niveau (les chantiers de la planète).
    let niveaux = crate::front::niveaux_chantiers(&mut transaction, &demande.planete).await?;
    if let Some(bastion) = demande.cible.as_deref().and_then(moteur::front::bastion_de) {
        let mut cible = moteur::front::cible_infra(ici, &niveaux, bastion)
            .ok_or(ErreurApi::Invalide("cible"))?;
        crate::front::garder_tourelles_posees(
            &mut transaction,
            &demande.planete,
            bastion,
            &mut cible,
        )
        .await?;
        // D1122 : les flottes en soutien sur place se battront à l'arrivée.
        let postes = postes_au_depart(
            &mut transaction,
            (&demande.planete, &moteur::front::cible(bastion)),
            (connecte.compte_id, &base),
            instant,
        )
        .await?;
        cible.soutiens = postes.iter().map(|p| p.copie.clone()).collect();
        // D1821 : son système contre-mesure, contre les missiles de la flotte.
        let ici_id = moteur::front::cible(bastion);
        crate::contremesures::armer(&mut transaction, &demande.planete, &ici_id, &mut cible)
            .await?;
        let (arrivee, degats) =
            moteur::front::attaquer(d, ici, &mut base, demande.flotte, &cible, instant)
                .map_err(regle)?;
        let contremesures = crate::contremesures::engager(
            &mut transaction,
            &demande.planete,
            &ici_id,
            (&base, demande.flotte),
            &cible,
            arrivee,
        )
        .await?;
        let dans_s = (arrivee - instant).max(0) as f64;
        sqlx::query(
            "insert into sabotages (attaquant, flotte, planete, superviseur, bastion, arrivee, arrivee_le, degats, soutiens, \
             contremesures) values ($1, $2, $3, -1, $4, $5, now() + make_interval(secs => $6), $7, $8::jsonb, $9::jsonb)",
        )
        .bind(id)
        .bind(i32::try_from(demande.flotte).unwrap_or(0))
        .bind(&demande.planete)
        .bind(i32::try_from(bastion).unwrap_or(i32::MAX))
        .bind(arrivee)
        .bind(dans_s)
        .bind(degats)
        .bind(texte_postes(&postes))
        .bind(contremesures)
        .execute(&mut *transaction)
        .await?;
        let cible = ici_id;
        annoncer(
            &mut transaction,
            &Nouvelle {
                planete: &demande.planete,
                genre: "sabotage",
                pillard: &nom,
                origine: &planete,
                superviseur: None,
                cible: Some(&cible),
                dans_s,
            },
        )
        .await?;
        enregistrer(&mut transaction, id, &base).await?;
        transaction.commit().await?;
        return Ok(Json(ReponseBase {
            nom,
            planete,
            etat: base,
            maintenant: instant,
            vitesse: horloge.vitesse(),
            temps_reglable: temps_reglable(&etat, &connecte),
        }));
    }
    // D1157 : une infrastructure de la carte (`infra:<id>`), attaquée comme un Superviseur ; la ligne la porte.
    if let Some(infra) = demande
        .cible
        .as_deref()
        .and_then(moteur::infrastructures::de_cible)
    {
        let mut cible =
            moteur::infrastructures::cible_infra(ici, infra).ok_or(ErreurApi::Invalide("cible"))?;
        let id_cible = moteur::infrastructures::cible(infra);
        // D1821 : un barrage peut avoir un système contre-mesure, contre les missiles de la flotte.
        crate::contremesures::armer(&mut transaction, &demande.planete, &id_cible, &mut cible)
            .await?;
        let (arrivee, degats) = if moteur::barrages::numero(ici, infra).is_some() {
            // D1458 : un barrage, avec une charge de brèche.
            moteur::barrages::attaquer(d, ici, &mut base, demande.flotte, infra, &cible, instant)
        } else {
            let point = moteur::infrastructures::attaquables(ici)
                .find(|m| m.id == infra)
                .and_then(|m| moteur::infrastructures::point_mine(ici, m))
                .ok_or(ErreurApi::Invalide("cible"))?;
            moteur::infrastructures::attaquer(
                d,
                ici,
                &mut base,
                demande.flotte,
                (&id_cible, point),
                &cible,
                instant,
            )
        }
        .map_err(regle)?;
        let contremesures = crate::contremesures::engager(
            &mut transaction,
            &demande.planete,
            &id_cible,
            (&base, demande.flotte),
            &cible,
            arrivee,
        )
        .await?;
        let dans_s = (arrivee - instant).max(0) as f64;
        sqlx::query(
            "insert into sabotages (attaquant, flotte, planete, superviseur, infrastructure, arrivee, arrivee_le, degats, \
             contremesures) values ($1, $2, $3, -1, $4, $5, now() + make_interval(secs => $6), $7, $8::jsonb)",
        )
        .bind(id)
        .bind(i32::try_from(demande.flotte).unwrap_or(0))
        .bind(&demande.planete)
        .bind(infra)
        .bind(arrivee)
        .bind(dans_s)
        .bind(degats)
        .bind(contremesures)
        .execute(&mut *transaction)
        .await?;
        annoncer(
            &mut transaction,
            &Nouvelle {
                planete: &demande.planete,
                genre: "sabotage",
                pillard: &nom,
                origine: &planete,
                superviseur: None,
                cible: Some(&id_cible),
                dans_s,
            },
        )
        .await?;
        enregistrer(&mut transaction, id, &base).await?;
        transaction.commit().await?;
        return Ok(Json(ReponseBase {
            nom,
            planete,
            etat: base,
            maintenant: instant,
            vitesse: horloge.vitesse(),
            temps_reglable: temps_reglable(&etat, &connecte),
        }));
    }
    // D829 : une Métropole ou la Capitale, à son rang parmi les structures d'État.
    let rang = match &demande.cible {
        Some(id) if !id.starts_with("superviseur:") => {
            moteur::superviseurs::rang_de(ici, id).ok_or(ErreurApi::Invalide("cible"))?
        }
        _ => demande.superviseur,
    };
    let structure = moteur::superviseurs::structures(ici)
        .into_iter()
        .nth(rang)
        .map(|(id, _)| id)
        .ok_or(ErreurApi::Invalide("cible"))?;
    let autre = (!structure.starts_with("superviseur:")).then_some(structure.as_str());
    let mut cible = moteur::superviseurs::cible_infra(ici, &niveaux, rang)
        .ok_or(ErreurApi::Invalide("cible"))?;
    // D1303 : une ville n'a que les tourelles et les escouades que son gérant a laissées en place.
    crate::trains_etat::lire(&mut transaction, &demande.planete, instant, false)
        .await?
        .equiper(ici, &structure, &mut cible);
    let postes = postes_au_depart(
        &mut transaction,
        (&demande.planete, &structure),
        (connecte.compte_id, &base),
        instant,
    )
    .await?;
    cible.soutiens = postes.iter().map(|p| p.copie.clone()).collect();
    // D1821 : son système contre-mesure, contre les missiles de la flotte.
    crate::contremesures::armer(&mut transaction, &demande.planete, &structure, &mut cible).await?;
    let (arrivee, degats) =
        moteur::superviseurs::partir(d, ici, &mut base, demande.flotte, &cible, instant)
            .map_err(regle)?;
    let contremesures = crate::contremesures::engager(
        &mut transaction,
        &demande.planete,
        &structure,
        (&base, demande.flotte),
        &cible,
        arrivee,
    )
    .await?;
    let dans_s = (arrivee - instant).max(0) as f64;
    sqlx::query(
        "insert into sabotages (attaquant, flotte, planete, superviseur, arrivee, arrivee_le, degats, soutiens, \
         contremesures) values ($1, $2, $3, $4, $5, now() + make_interval(secs => $6), $7, $8::jsonb, $9::jsonb)",
    )
    .bind(id)
    .bind(i32::try_from(demande.flotte).unwrap_or(0))
    .bind(&demande.planete)
    .bind(i32::try_from(rang).unwrap_or(0))
    .bind(arrivee)
    .bind(dans_s)
    .bind(degats)
    .bind(texte_postes(&postes))
    .bind(contremesures)
    .execute(&mut *transaction)
    .await?;
    annoncer(
        &mut transaction,
        &Nouvelle {
            planete: &demande.planete,
            genre: "sabotage",
            pillard: &nom,
            origine: &planete,
            superviseur: Some(rang),
            cible: autre,
            dans_s,
        },
    )
    .await?;
    enregistrer(&mut transaction, id, &base).await?;
    transaction.commit().await?;
    Ok(Json(ReponseBase {
        nom,
        planete,
        etat: base,
        maintenant: instant,
        vitesse: horloge.vitesse(),
        temps_reglable: temps_reglable(&etat, &connecte),
    }))
}

/// Une nouvelle de PNN pour une planète (D817).
pub struct Nouvelle<'a> {
    pub planete: &'a str,
    /// « sabotage » ou « raid ».
    pub genre: &'a str,
    pub pillard: &'a str,
    /// La planète du pillard.
    pub origine: &'a str,
    pub superviseur: Option<usize>,
    pub cible: Option<&'a str>,
    /// Elle paraît dans tant de secondes (l'heure de l'attaque) ; négatif : elle a paru il y a tant de
    /// secondes (un raid joué après son arrivée, D826).
    pub dans_s: f64,
}

/// PNN annonce une attaque à toute la planète, à son heure.
pub async fn annoncer(connexion: &mut sqlx::PgConnection, n: &Nouvelle<'_>) -> Resultat<()> {
    sqlx::query(
        "insert into nouvelles (planete, genre, pillard, origine, superviseur, cible, paru_le) \
         values ($1, $2, $3, $4, $5, $6, now() + make_interval(secs => $7))",
    )
    .bind(n.planete)
    .bind(n.genre)
    .bind(n.pillard)
    .bind(n.origine)
    .bind(n.superviseur.and_then(|s| i32::try_from(s).ok()))
    .bind(n.cible)
    .bind(n.dans_s)
    .execute(&mut *connexion)
    .await?;
    Ok(())
}

/// Les sabotages arrivés de ce colon : sa flotte rentre à son escale, et son journal dit dans quel état
/// elle a laissé le Superviseur. Une panne ne bloque pas le jeu : elle est notée.
pub(crate) async fn resoudre(etat: &Etat, compte_id: Uuid) {
    if let Err(erreur) = resoudre_dus(etat, compte_id).await {
        tracing::error!("sabotages non réglés : {erreur}");
    }
}

async fn resoudre_dus(etat: &Etat, compte_id: Uuid) -> Resultat<()> {
    let mut transaction = etat.base.begin().await?;
    type Du = (
        i64,
        Uuid,
        i32,
        String,
        i32,
        i64,
        i64,
        Option<i32>,
        Option<String>,
        Option<String>,
        Option<String>,
    );
    let dus: Vec<Du> = sqlx::query_as(
        "select s.id, s.attaquant, s.flotte, s.planete, s.superviseur, s.arrivee, \
                floor(extract(epoch from s.arrivee_le))::bigint, s.bastion, s.soutiens::text, s.infrastructure, \
                s.contremesures::text \
         from sabotages s join bases b on b.id = s.attaquant \
         where b.compte_id = $1 and not s.resolu and s.arrivee_le <= now() \
         order by s.arrivee_le for update of s",
    )
    .bind(compte_id)
    .fetch_all(&mut *transaction)
    .await?;
    let Some(base_id) = dus.first().map(|d| d.1) else {
        return Ok(());
    };
    let (texte, assaillant): (String, String) =
        sqlx::query_as("select etat::text, nom from bases where id = $1 for update")
            .bind(base_id)
            .fetch_one(&mut *transaction)
            .await?;
    let mut base = lire_etat(&texte)?;
    let mut autres = crate::soutiens::Autres::new();
    for (id, _, flotte, planete, rang, arrivee, arrivee_le, bastion, soutiens, infra, contre) in dus
    {
        let numero = usize::try_from(flotte).unwrap_or(0);
        // D1821 : les contre-mesures que la structure tenait au départ de l'attaque.
        let contre = crate::contremesures::relire(contre.as_deref());
        // D1157 : une attaque sur une infrastructure de la carte ; la flotte rentre, son journal dit l'état laissé.
        if let Some(infra) = infra {
            let cible = moteur::infrastructures::cible(&infra);
            let vise = base
                .flottes
                .get(numero)
                .and_then(|f| f.saut.as_ref())
                .and_then(|s| s.raid.as_ref())
                .map(|r| r.base.clone());
            if vise.as_deref() == Some(cible.as_str()) {
                let pct = crate::infrastructures::etats(&mut transaction, &planete, arrivee_le)
                    .await?
                    .get(&infra)
                    .copied()
                    .unwrap_or(100.0);
                let mut combat = moteur::infrastructures::cible_infra(donnees_de(&planete), &infra);
                if let Some(c) = combat.as_mut() {
                    c.contremesures = contre;
                }
                let d = base.donnees();
                moteur::superviseurs::rentrer(
                    d,
                    &mut base,
                    numero,
                    (0, Some(cible)),
                    pct,
                    combat.as_ref(),
                    arrivee,
                );
                // D1805 : un Raider repart avec l'exotique de la mine.
                crate::metiers::piller_mine(
                    &mut transaction,
                    (base_id, &mut base, numero),
                    (&planete, &infra),
                    pct,
                    (arrivee, arrivee_le),
                )
                .await?;
            }
            sqlx::query("update sabotages set resolu = true where id = $1")
                .bind(id)
                .execute(&mut *transaction)
                .await?;
            continue;
        }
        // D1122 : les flottes en soutien sur place au départ de l'attaque.
        let postes: Vec<crate::soutiens::Poste> = soutiens
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        let copies: Vec<moteur::flottes::Flotte> = postes.iter().map(|p| p.copie.clone()).collect();
        // D862 : une attaque sur un bastion ; le serveur du front la lui porte, la flotte rentre.
        if let Some(bastion) = bastion.and_then(|b| usize::try_from(b).ok()) {
            let cible = moteur::front::cible(bastion);
            let vise = base
                .flottes
                .get(numero)
                .and_then(|f| f.saut.as_ref())
                .and_then(|s| s.raid.as_ref())
                .map(|r| r.base.clone());
            if vise.as_deref() == Some(cible.as_str()) {
                let pct: f64 = sqlx::query_scalar(
                    "select coalesce((select etat_pct from bastions where planete = $1 and bastion = $2), 100)",
                )
                .bind(&planete)
                .bind(i32::try_from(bastion).unwrap_or(i32::MAX))
                .fetch_one(&mut *transaction)
                .await?;
                // D1110 : le combat du départ se rejoue, les véhicules en gardent les dégâts.
                let niveaux = crate::front::niveaux_chantiers(&mut transaction, &planete).await?;
                let mut combat =
                    moteur::front::cible_infra(donnees_de(&planete), &niveaux, bastion);
                if let Some(c) = combat.as_mut() {
                    c.soutiens.clone_from(&copies);
                    c.contremesures = contre;
                    crate::front::garder_tourelles_posees(&mut transaction, &planete, bastion, c)
                        .await?;
                }
                let d = base.donnees();
                let (blessures, mortes) = moteur::superviseurs::rentrer_avec_pertes(
                    d,
                    &mut base,
                    numero,
                    (0, Some(cible.clone())),
                    pct,
                    combat.as_ref(),
                    arrivee,
                );
                // D1305 : ses escouades mortes au combat manquent à sa Caserne.
                crate::front::perdre_escouades_bastion(&mut transaction, &planete, bastion, mortes)
                    .await?;
                let nom = moteur::couvertures::structure(donnees_de(&planete), &cible)
                    .map_or(cible.clone(), |(n, _)| n);
                blesser_au_retour(
                    &mut transaction,
                    (&cible, &nom, &assaillant),
                    &postes,
                    &blessures,
                    &mut autres,
                    arrivee,
                )
                .await?;
            }
            sqlx::query("update sabotages set resolu = true where id = $1")
                .bind(id)
                .execute(&mut *transaction)
                .await?;
            continue;
        }
        let rang = usize::try_from(rang).unwrap_or(0);
        let pct = etats(&mut transaction, &planete, arrivee_le)
            .await?
            .get(rang)
            .map_or(100.0, |e| e.pct);
        // La flotte est-elle toujours sur ce sabotage ?
        let structure = moteur::superviseurs::structures(donnees_de(&planete))
            .into_iter()
            .nth(rang)
            .map(|(id, _)| id);
        let vise = base
            .flottes
            .get(numero)
            .and_then(|f| f.saut.as_ref())
            .and_then(|s| s.raid.as_ref())
            .map(|r| r.base.clone());
        if let Some(id) = structure.filter(|id| vise.as_ref() == Some(id)) {
            let niveaux = crate::front::niveaux_chantiers(&mut transaction, &planete).await?;
            let mut combat =
                moteur::superviseurs::cible_infra(donnees_de(&planete), &niveaux, rang);
            if let Some(c) = combat.as_mut() {
                c.soutiens.clone_from(&copies);
                c.contremesures = contre;
                // D1303 : ce que son gérant a laissé en place.
                crate::trains_etat::lire(&mut transaction, &planete, arrivee_le, false)
                    .await?
                    .equiper(donnees_de(&planete), &id, c);
            }
            let cle = id.clone();
            let autre = (!id.starts_with("superviseur:")).then_some(id);
            let d = base.donnees();
            let (blessures, mortes) = moteur::superviseurs::rentrer_avec_pertes(
                d,
                &mut base,
                numero,
                (rang, autre),
                pct,
                combat.as_ref(),
                arrivee,
            );
            // D1304 : les escouades d'une ville mortes au combat manquent à sa Caserne.
            if combat.is_some() && moteur::gestion_structures::est_ville(&cle) {
                let mut res =
                    crate::trains_etat::lire(&mut transaction, &planete, arrivee_le, true).await?;
                res.perdre_escouades(&cle, mortes);
                crate::trains_etat::ecrire(&mut transaction, &planete, &res).await?;
            }
            let nom = moteur::couvertures::structure(donnees_de(&planete), &cle)
                .map_or(cle.clone(), |(n, _)| n);
            blesser_au_retour(
                &mut transaction,
                (&cle, &nom, &assaillant),
                &postes,
                &blessures,
                &mut autres,
                arrivee,
            )
            .await?;
        }
        sqlx::query("update sabotages set resolu = true where id = $1")
            .bind(id)
            .execute(&mut *transaction)
            .await?;
    }
    enregistrer(&mut transaction, base_id, &base).await?;
    crate::soutiens::enregistrer_autres(&mut transaction, &autres).await?;
    transaction.commit().await?;
    Ok(())
}

/// D1122 : les flottes en soutien de `structure` sur place au départ d'une attaque (une copie de chacune).
async fn postes_au_depart(
    connexion: &mut sqlx::PgConnection,
    (planete, structure): (&str, &str),
    (compte_id, moi): (Uuid, &EtatBase),
    instant: i64,
) -> Resultat<Vec<crate::soutiens::Poste>> {
    let mut vues = crate::soutiens::Autres::new();
    crate::soutiens::rassembler(
        connexion,
        (planete, structure),
        (compte_id, moi),
        &mut vues,
        instant,
    )
    .await
}

/// Les flottes en soutien, pour la ligne de l'attaque.
fn texte_postes(postes: &[crate::soutiens::Poste]) -> Option<String> {
    (!postes.is_empty()).then(|| serde_json::to_string(postes).unwrap_or_default())
}

/// D1122 : à l'arrivée de l'attaque, les flottes en soutien qui y sont encore gardent les dégâts du combat.
async fn blesser_au_retour(
    connexion: &mut sqlx::PgConnection,
    (structure, nom, attaquant): (&str, &str, &str),
    postes: &[crate::soutiens::Poste],
    blessures: &[Vec<(usize, f64)>],
    autres: &mut crate::soutiens::Autres,
    arrivee: i64,
) -> Resultat<()> {
    for (p, santes) in postes.iter().zip(blessures) {
        let Some(id) = p.base.as_deref().and_then(|t| Uuid::parse_str(t).ok()) else {
            continue;
        };
        crate::soutiens::prendre(&mut *connexion, autres, id, arrivee).await?;
        let Some(b) = autres.get_mut(&id) else {
            continue;
        };
        let d = b.donnees();
        let la = b
            .flottes
            .get(p.flotte)
            .is_some_and(|f| moteur::couvertures::en_soutien(d, f, structure));
        if la {
            moteur::couvertures::blesser(d, b, p.flotte, santes, (nom, attaquant, false), arrivee);
        }
    }
    Ok(())
}
