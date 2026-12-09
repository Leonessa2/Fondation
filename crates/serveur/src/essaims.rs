//! Les Essaims côté serveur (D847). À chaque passage d'un colon, après les bastions : la menace et la prise des
//! structures d'État (table `structures_essaim`), la rivalité des couvées d'Essaims différents, et la seule mauvaise
//! fin : tous les bastions infectés et toutes les structures prises, la planète est perdue (table `planetes_perdues`)
//! et son Essaim débarque sur les autres planètes. Le calcul est dans `moteur::essaims`.

use std::collections::{BTreeMap, BTreeSet};

use moteur::donnees::{donnees_de, PLANETES_OUVERTES};
use moteur::essaims::{self, CouveeEssaim, PlanetePerdue, SuiviStructure};
use moteur::front::EtatBastion;

use crate::erreurs::Resultat;

/// Le suivi des structures d'État d'une planète.
pub async fn suivis(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
) -> Resultat<BTreeMap<String, SuiviStructure>> {
    let lignes: Vec<(String, Option<i64>, Option<i64>)> = sqlx::query_as(
        "select structure, menacee_depuis, prise_le from structures_essaim where planete = $1",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    Ok(lignes
        .into_iter()
        .map(|(id, menacee_depuis, prise_le)| {
            (
                id,
                SuiviStructure {
                    menacee_depuis,
                    prise_le,
                },
            )
        })
        .collect())
}

/// Les structures d'État de la planète que l'Essaim a prises.
pub async fn prises(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
) -> Resultat<BTreeSet<String>> {
    Ok(sqlx::query_scalar(
        "select structure from structures_essaim where planete = $1 and prise_le is not null",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?
    .into_iter()
    .collect())
}

/// La planète est-elle perdue ?
pub async fn perdue(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
) -> Resultat<Option<PlanetePerdue>> {
    let ligne: Option<(i64, String)> =
        sqlx::query_as("select perdue_le, essaim from planetes_perdues where planete = $1")
            .bind(planete)
            .fetch_optional(&mut *connexion)
            .await?;
    Ok(ligne.map(|(perdue_le, essaim)| PlanetePerdue {
        planete: planete.to_string(),
        perdue_le,
        essaim,
    }))
}

async fn annoncer(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    genre: &str,
    origine: &str,
    cible: &str,
) -> Resultat<()> {
    sqlx::query("insert into nouvelles (planete, genre, pillard, origine, cible) values ($1, $2, '', $3, $4)")
        .bind(planete)
        .bind(genre)
        .bind(origine)
        .bind(cible)
        .execute(&mut *connexion)
        .await?;
    Ok(())
}

/// Avance les Essaims de la planète jusqu'à `instant`, une fois ses bastions avancés.
pub async fn avancer(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    bastions: &BTreeMap<usize, EtatBastion>,
    instant: i64,
) -> Resultat<()> {
    let d = donnees_de(planete);
    if perdue(&mut *connexion, planete).await?.is_some() {
        return Ok(());
    }
    // La prise des structures d'État.
    // Un passage à la fois par planète (dans une transaction ; sans, le verrou tombe aussitôt).
    sqlx::query("select pg_advisory_xact_lock(hashtext('essaims:' || $1))")
        .bind(planete)
        .execute(&mut *connexion)
        .await?;
    let mut suivi = suivis(&mut *connexion, planete).await?;
    let avant = suivi.clone();
    let (prises, reprises) = essaims::avancer_prises(d, bastions, &mut suivi, instant);
    let ids: BTreeSet<&String> = avant.keys().chain(suivi.keys()).collect();
    for id in ids {
        // Seules les structures dont le suivi a changé sont réécrites (le plus souvent : aucune).
        if avant.get(id) == suivi.get(id) {
            continue;
        }
        match suivi.get(id) {
            Some(s) => {
                sqlx::query(
                    "insert into structures_essaim (planete, structure, menacee_depuis, prise_le) \
                     values ($1, $2, $3, $4) on conflict (planete, structure) \
                     do update set menacee_depuis = excluded.menacee_depuis, prise_le = excluded.prise_le",
                )
                .bind(planete)
                .bind(id)
                .bind(s.menacee_depuis)
                .bind(s.prise_le)
                .execute(&mut *connexion)
                .await?;
            }
            None => {
                sqlx::query("delete from structures_essaim where planete = $1 and structure = $2")
                    .bind(planete)
                    .bind(id)
                    .execute(&mut *connexion)
                    .await?;
            }
        }
    }
    let natif = essaims::natif(d, planete).map_or(planete, |e| e.id.as_str());
    for id in &prises {
        annoncer(&mut *connexion, planete, "structure_prise", natif, id).await?;
    }
    for id in &reprises {
        annoncer(&mut *connexion, planete, "structure_reprise", natif, id).await?;
    }

    rivaliser(&mut *connexion, planete, instant).await?;

    if essaims::colonisee(d, bastions, &suivi) {
        perdre(&mut *connexion, planete, instant).await?;
    }
    Ok(())
}

/// Les couvées d'Essaims différents assez proches s'usent l'une l'autre depuis le dernier passage.
async fn rivaliser(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    instant: i64,
) -> Resultat<()> {
    let d = donnees_de(planete);
    let maj: Option<i64> =
        sqlx::query_scalar("select maj_le from essaims_planete where planete = $1 for update")
            .bind(planete)
            .fetch_optional(&mut *connexion)
            .await?;
    sqlx::query(
        "insert into essaims_planete (planete, maj_le) values ($1, $2) \
         on conflict (planete) do update set maj_le = greatest(essaims_planete.maj_le, excluded.maj_le)",
    )
    .bind(planete)
    .bind(instant)
    .execute(&mut *connexion)
    .await?;
    // Pas plus de 7 jours d'un coup ; rien au premier passage.
    let duree = maj.map_or(0, |m| (instant - m).clamp(0, 7 * 86_400));
    if duree == 0 {
        return Ok(());
    }
    let natif = essaims::natif(d, planete).map_or(planete.to_string(), |e| e.id.clone());
    type Ligne = (i32, Option<f64>, Option<f64>, Option<String>);
    let lignes: Vec<Ligne> = sqlx::query_as(
        "select ruche, x, y, essaim from couvees where planete = $1 and detruite_le is null",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    let couvees: Vec<CouveeEssaim> = lignes
        .into_iter()
        .filter_map(|(ruche, x, y, essaim)| {
            let ruche = usize::try_from(ruche).ok()?;
            let point = x
                .zip(y)
                .map(|(x, y)| [x, y])
                .or_else(|| d.carte.ruches.get(ruche).copied())?;
            Some(CouveeEssaim {
                ruche,
                point,
                essaim: essaim.unwrap_or_else(|| natif.clone()),
            })
        })
        .collect();
    let repousse = d.flottes.combat.repousse_s;
    for (ruche, u) in essaims::rivalite(d, &couvees, duree) {
        let ruche = i32::try_from(ruche).unwrap_or(i32::MAX);
        sqlx::query(
            "update couvees set sante = greatest(sante - $3, 0) where planete = $1 and ruche = $2 and detruite_le is null",
        )
        .bind(planete)
        .bind(ruche)
        .bind(u)
        .execute(&mut *connexion)
        .await?;
        sqlx::query(
            "update couvees set detruite_le = $3, nee_le = $3 + $4, sante = 1 \
             where planete = $1 and ruche = $2 and detruite_le is null and sante <= 0",
        )
        .bind(planete)
        .bind(ruche)
        .bind(instant)
        .bind(repousse)
        .execute(&mut *connexion)
        .await?;
    }
    Ok(())
}

/// La planète est perdue : plus personne n'y joue ; son Essaim débarque sur chacune des autres planètes encore debout.
pub async fn perdre(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    instant: i64,
) -> Resultat<()> {
    let d = donnees_de(planete);
    let essaim = essaims::natif(d, planete).map_or(planete.to_string(), |e| e.id.clone());
    let nouvelle = sqlx::query(
        "insert into planetes_perdues (planete, perdue_le, essaim) values ($1, $2, $3) on conflict do nothing",
    )
    .bind(planete)
    .bind(instant)
    .bind(&essaim)
    .execute(&mut *connexion)
    .await?;
    if nouvelle.rows_affected() == 0 {
        return Ok(());
    }
    let rang_essaim = d
        .front
        .essaims
        .liste
        .iter()
        .position(|e| e.id == essaim)
        .unwrap_or(0);
    for autre in PLANETES_OUVERTES {
        annoncer(&mut *connexion, autre, "planete_perdue", &essaim, planete).await?;
        if autre == planete || perdue(&mut *connexion, autre).await?.is_some() {
            continue;
        }
        let cible = donnees_de(autre);
        for (k, point) in essaims::invasion(cible, &cible.front.essaims)
            .into_iter()
            .enumerate()
        {
            let ruche = essaims::rang_invasion(cible, rang_essaim, k);
            sqlx::query(
                "insert into couvees (planete, ruche, nee_le, sante, x, y, essaim) \
                 values ($1, $2, $3, 1, $4, $5, $6) on conflict do nothing",
            )
            .bind(autre)
            .bind(i32::try_from(ruche).unwrap_or(i32::MAX))
            .bind(instant)
            .bind(point[0])
            .bind(point[1])
            .bind(&essaim)
            .execute(&mut *connexion)
            .await?;
        }
        annoncer(&mut *connexion, autre, "invasion", &essaim, planete).await?;
    }
    Ok(())
}

/// Panneau d'essai (D830) : la planète redevient jouable. Ses bastions repartent neufs, ses structures sont rendues,
/// et les couvées que son Essaim avait posées ailleurs disparaissent.
pub async fn rendre(connexion: &mut sqlx::PgConnection, planete: &str) -> Resultat<()> {
    let d = donnees_de(planete);
    let essaim = essaims::natif(d, planete).map_or(planete.to_string(), |e| e.id.clone());
    for requete in [
        "delete from planetes_perdues where planete = $1",
        "delete from structures_essaim where planete = $1",
        "delete from bastions where planete = $1",
        "delete from logistique where planete = $1",
    ] {
        sqlx::query(requete)
            .bind(planete)
            .execute(&mut *connexion)
            .await?;
    }
    sqlx::query("delete from couvees where essaim = $1")
        .bind(&essaim)
        .execute(&mut *connexion)
        .await?;
    Ok(())
}

/// D847 : les colons d'une planète perdue ne jouent plus. Posé sur les routes de jeu qui écrivent (toutes sauf
/// `/base/action`, qui enregistre d'abord le passage puis refuse elle-même, les comptes et le panneau d'essai) :
/// la demande d'un colon de cette planète est refusée avec `planete_perdue`. Sans session, la route répond comme
/// d'habitude (401).
pub async fn refuser_si_perdue(
    axum::extract::State(etat): axum::extract::State<crate::etat::Etat>,
    requete: axum::extract::Request,
    suite: axum::middleware::Next,
) -> axum::response::Response {
    use axum::response::IntoResponse;
    if matches!(
        *requete.method(),
        axum::http::Method::GET | axum::http::Method::HEAD | axum::http::Method::OPTIONS
    ) {
        return suite.run(requete).await;
    }
    let connecte = match crate::comptes::chercher_connecte(&etat, requete.headers()).await {
        Ok(connecte) => connecte,
        Err(erreur) => return erreur.into_response(),
    };
    if let Some(connecte) = connecte {
        let perdue: Result<Option<i32>, sqlx::Error> = sqlx::query_scalar(
            "select 1 from bases b join planetes_perdues p on p.planete = b.planete where b.compte_id = $1 limit 1",
        )
        .bind(connecte.compte_id)
        .fetch_optional(&etat.base)
        .await;
        match perdue {
            Ok(Some(_)) => {
                return crate::erreurs::ErreurApi::Regle(
                    moteur::actions::Refus::PlanetePerdue.code(),
                )
                .into_response()
            }
            Ok(None) => {}
            Err(erreur) => return crate::erreurs::ErreurApi::from(erreur).into_response(),
        }
    }
    suite.run(requete).await
}
