//! D2032 (Preda, 29/12) : « les Superviseurs peuvent les détecter et envoyer des missions d'extermination ; ces missions ont
//! du délai et sont supprimées si personne ne les prend ; un groupe peut rentrer dans le champ de détection d'un ou plusieurs
//! Superviseurs puis en ressortir, il ne faut pas que ça spamme les missions ». Une ligne par groupe dans `exterminations`,
//! jamais deux ; la prime est mise de côté par le Trésor de la planète dès l'annonce. Les groupes : `moteur::maraudes`.

use std::collections::HashMap;
use std::time::Duration;

use axum::extract::State;
use axum::Json;
use moteur::donnees::donnees_de;
use moteur::etat::{EtatBase, TUTO_LIBRE};
use moteur::maraudes::{self, MissionGroupe};
use serde::Deserialize;
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::{caisse_planete, enregistrer, ma_base, mouvement_tresor, ReponseBase};
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Les missions finies rendent leur prime au Trésor : personne ne les a prises à temps, ou le groupe est rentré chez lui.
async fn solder(connexion: &mut sqlx::PgConnection, planete: &str, instant: i64) -> Resultat<()> {
    let rendues: Vec<i64> = sqlx::query_scalar(
        "update exterminations e set issue = case when h.appliquee then 'perdue' else 'expiree' end \
         from hordes h where h.id = e.horde and e.planete = $1 and e.issue is null \
         and (h.appliquee or (e.prise_par is null and e.expire_le <= $2)) returning e.prime_tx",
    )
    .bind(planete)
    .bind(instant)
    .fetch_all(&mut *connexion)
    .await?;
    let total: i64 = rendues.iter().sum();
    if total > 0 {
        mouvement_tresor(connexion, planete, total).await?;
    }
    Ok(())
}

/// À chaque tour de l'horloge des planètes : les missions finies sont soldées, et un groupe qu'un Superviseur voit pour la
/// première fois reçoit la sienne, si le Trésor peut la payer.
pub(crate) async fn avancer(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    instant: i64,
) -> Resultat<()> {
    solder(&mut *connexion, planete, instant).await?;
    let d = donnees_de(planete);
    let r = maraudes::regles(d);
    let sans: Vec<(i64, String, i64, i64, String)> = sqlx::query_as(
        "select h.id, h.chemin::text, h.depart, h.arrivee, h.unites::text from hordes h \
         left join exterminations e on e.horde = h.id \
         where h.planete = $1 and h.cible like 'maraude:%' and not h.appliquee and h.depart <= $2 \
         and h.arrivee > $2 + $3 and e.horde is null order by h.id",
    )
    .bind(planete)
    .bind(instant)
    // Le temps de la prendre et d'y aller : un groupe presque rentré n'en vaut plus la peine.
    .bind(r.mission_s)
    .fetch_all(&mut *connexion)
    .await?;
    if sans.is_empty() || moteur::reseaux::blackout(d, instant).is_some() {
        return Ok(());
    }
    let etats = crate::superviseurs::etats(&mut *connexion, planete, instant).await?;
    let radar = &d.flottes.combat.sabotage;
    let mut caisse = caisse_planete(&mut *connexion, planete, true)
        .await?
        .tresor_tx;
    for (id, chemin, depart, arrivee, unites) in sans {
        let chemin: moteur::trajets::Chemin = serde_json::from_str(&chemin).unwrap_or_default();
        let ici = moteur::hordes::point_atteint(&chemin, (depart, arrivee), instant);
        let couverts = moteur::dangers::couverts(d, instant, instant);
        if moteur::superviseurs::cachee(d, ici, false, instant, &couverts) {
            continue;
        }
        let vu_par = moteur::superviseurs::couvrent(d, radar, ici)
            .into_iter()
            .find(|&rang| {
                !etats.get(rang).is_some_and(|e| e.hors_service())
                    && moteur::superviseurs::voit(d, rang, ici, false)
            });
        let Some(superviseur) = vu_par else { continue };
        let n = moteur::hordes::total(&crate::hordes::lire_unites(&unites));
        let prime = r.prime_unite_tx * i64::try_from(n).unwrap_or(0);
        if prime <= 0 || prime > caisse {
            continue;
        }
        sqlx::query(
            "insert into exterminations (horde, planete, superviseur, prime_tx, expire_le) \
             values ($1, $2, $3, $4, $5) on conflict do nothing",
        )
        .bind(id)
        .bind(planete)
        .bind(i32::try_from(superviseur).unwrap_or(0))
        .bind(prime)
        .bind(instant + r.mission_s)
        .execute(&mut *connexion)
        .await?;
        mouvement_tresor(&mut *connexion, planete, -prime).await?;
        caisse -= prime;
    }
    Ok(())
}

/// Les missions en cours de la planète, par groupe, telles que ce colon les voit.
pub(crate) async fn missions(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    compte_id: Uuid,
    instant: i64,
) -> Resultat<HashMap<i64, MissionGroupe>> {
    type Ligne = (i64, i32, i64, i64, Option<String>, Option<Uuid>);
    let lignes: Vec<Ligne> = sqlx::query_as(
        "select e.horde, e.superviseur, e.prime_tx, e.expire_le, b.nom, b.compte_id \
         from exterminations e left join bases b on b.id = e.prise_par \
         where e.planete = $1 and e.issue is null and (e.prise_par is not null or e.expire_le > $2)",
    )
    .bind(planete)
    .bind(instant)
    .fetch_all(&mut *connexion)
    .await?;
    Ok(lignes
        .into_iter()
        .map(
            |(horde, superviseur, prime_tx, expire_le, prise_par, qui)| {
                let mission = MissionGroupe {
                    superviseur: usize::try_from(superviseur).unwrap_or(0),
                    prime_tx,
                    expire_le,
                    prise_par,
                    mienne: qui == Some(compte_id),
                };
                (horde, mission)
            },
        )
        .collect())
}

/// Le groupe est anéanti par ce colon (`qui` : son compte, ou sa base) : la prime est à lui s'il avait pris la mission ; sinon elle retourne au Trésor.
pub(crate) async fn aneanti(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    horde: i64,
    qui: Uuid,
) -> Resultat<()> {
    sqlx::query(
        "update exterminations e set issue = 'faite', a_payer = true from bases b \
         where b.id = e.prise_par and $2 in (b.id, b.compte_id) and e.horde = $1 and e.issue is null",
    )
    .bind(horde)
    .bind(qui)
    .execute(&mut *connexion)
    .await?;
    solder(connexion, planete, i64::MIN).await
}

/// Les primes gagnées, versées dans une base qui va être enregistrée.
pub(crate) async fn payer(
    connexion: &mut sqlx::PgConnection,
    compte_id: Uuid,
    base: &mut EtatBase,
    instant: i64,
) -> Resultat<()> {
    let dues: Vec<i64> = sqlx::query_scalar(
        "update exterminations e set a_payer = false from bases b \
         where b.id = e.prise_par and b.compte_id = $1 and e.a_payer returning e.prime_tx",
    )
    .bind(compte_id)
    .fetch_all(&mut *connexion)
    .await?;
    for tx in dues {
        base.tx += tx;
        moteur::transactions::relever(base, instant, "prime", None);
        moteur::journal::noter(
            base,
            instant,
            moteur::journal::Evenement::AidePublique {
                aide: "extermination".into(),
                tx,
            },
        );
    }
    Ok(())
}

#[derive(Debug, Deserialize, TS)]
#[ts(export)]
pub struct DemandeExtermination {
    #[ts(type = "number")]
    pub horde: i64,
}

/// `POST /api/exterminations/prendre` — la mission d'un Superviseur, une à la fois.
pub async fn prendre(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeExtermination>,
) -> Resultat<Json<ReponseBase>> {
    let cle = format!("extermination:{}", connecte.compte_id);
    if !etat.limites.autoriser(&cle, 30, Duration::from_secs(60)) {
        return Err(ErreurApi::TropDeDemandes);
    }
    let mut transaction = etat.base.begin().await?;
    let mut moi = ma_base(&mut transaction, connecte.compte_id).await?;
    if moi.etat.tutoriel < TUTO_LIBRE {
        return Err(ErreurApi::Invalide("horde"));
    }
    let deja: bool = sqlx::query_scalar(
        "select exists(select 1 from exterminations where prise_par = $1 and issue is null)",
    )
    .bind(moi.id)
    .fetch_one(&mut *transaction)
    .await?;
    if deja {
        return Err(ErreurApi::Regle("extermination_en_cours".into()));
    }
    let prise = sqlx::query(
        "update exterminations set prise_par = $1 where horde = $2 and planete = $3 and issue is null \
         and prise_par is null and expire_le > $4",
    )
    .bind(moi.id)
    .bind(demande.horde)
    .bind(&moi.planete)
    .bind(moi.instant)
    .execute(&mut *transaction)
    .await?;
    if prise.rows_affected() == 0 {
        return Err(ErreurApi::Regle("extermination_prise".into()));
    }
    for h in moi.etat.hordes.iter_mut().filter(|h| h.id == demande.horde) {
        if let Some(m) = h.mission.as_mut() {
            (m.prise_par, m.mienne) = (Some(moi.nom.clone()), true);
        }
    }
    enregistrer(&mut transaction, moi.id, &moi.etat).await?;
    transaction.commit().await?;
    Ok(moi.reponse(&etat, &connecte))
}
