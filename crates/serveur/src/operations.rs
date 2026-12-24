//! D1829 : l'opération de la semaine, commune aux ligues. Les règles sont dans le moteur (`moteur::operations`) ; le serveur
//! ouvre une opération par planète et par semaine, garde chaque geste qui compte, paie les étoiles au moment du geste, et dit
//! qui l'emporte : l'attaquante dès l'objectif atteint, la défenseuse à la clôture.

use axum::extract::State;
use axum::Json;
use moteur::donnees::{donnees_de, Point, PLANETES_OUVERTES};
use moteur::effort;
use moteur::etat::EtatBase;
use moteur::operations::{self, Geste};
use moteur::types::Ligue;
use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::maintenant_ms;
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Les colons montrés de chaque côté, les derniers gestes, et les semaines passées.
const COLONS: usize = 6;
const GESTES: i64 = 8;
const PASSEES: i64 = 6;

/// Une opération : la planète qui attaque, celle qu'elle vise, le Superviseur désigné, les points à ôter, et si l'objectif est
/// atteint (nul : pas encore dit).
#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct Operation {
    pub semaine: i64,
    pub planete: String,
    pub visee: String,
    pub cible: String,
    pub objectif: f64,
    pub reussie: Option<bool>,
    pub tx: i64,
}

/// La lecture des opérations, avec sa condition.
macro_rules! lire_operations {
    ($suite:literal) => {
        concat!(
            "select semaine, planete, visee, cible, objectif, reussie, tx from operations ",
            $suite
        )
    };
}

const DE_LA_SEMAINE: &str = lire_operations!("where semaine = $1 order by planete");

/// Les opérations de cette semaine, une par planète, ouvertes si elles ne l'étaient pas.
async fn de_la_semaine(c: &mut sqlx::PgConnection, instant: i64) -> Resultat<Vec<Operation>> {
    let semaine = effort::semaine(instant);
    let la: Vec<Operation> = sqlx::query_as(DE_LA_SEMAINE)
        .bind(semaine)
        .fetch_all(&mut *c)
        .await?;
    if la.len() >= PLANETES_OUVERTES.len() {
        return Ok(la);
    }
    for planete in PLANETES_OUVERTES {
        let Some(visee) = operations::visee(planete, semaine) else {
            continue;
        };
        let ici = donnees_de(visee);
        let etats = crate::superviseurs::etats(&mut *c, visee, instant).await?;
        let cible = operations::cible(ici, semaine, |cible| {
            moteur::superviseurs::rang_de(ici, cible)
                .and_then(|rang| etats.get(rang))
                .is_none_or(|e| e.pct > 0.0)
        });
        // Les colons en jeu dans les sept derniers jours, sortis de la prise en main.
        let actifs: i64 = sqlx::query_scalar(
            "select count(*) from bases where planete = $1 and modifie_le > now() - interval '7 days' \
             and coalesce((etat->>'tutoriel')::int, 0) >= $2",
        )
        .bind(planete)
        .bind(i32::from(moteur::etat::TUTO_LIBRE))
        .fetch_one(&mut *c)
        .await?;
        sqlx::query(
            "insert into operations (semaine, planete, visee, cible, objectif) values ($1, $2, $3, $4, $5) \
             on conflict do nothing",
        )
        .bind(semaine)
        .bind(planete)
        .bind(visee)
        .bind(&cible)
        .bind(operations::objectif(donnees_de(planete), usize::try_from(actifs).unwrap_or(0)))
        .execute(&mut *c)
        .await?;
    }
    Ok(sqlx::query_as(DE_LA_SEMAINE)
        .bind(semaine)
        .fetch_all(&mut *c)
        .await?)
}

/// L'opération qui vise cette structure de cette planète à cet instant, si c'en est la cible.
pub(crate) async fn visant(
    c: &mut sqlx::PgConnection,
    visee: &str,
    cible: &str,
    instant: i64,
) -> Resultat<Option<Operation>> {
    Ok(de_la_semaine(c, instant)
        .await?
        .into_iter()
        .find(|o| o.visee == visee && o.cible == cible))
}

/// L'opération de la semaine où ce colon s'est battu en dernier, et de quel côté : ses flottes sont engagées.
pub(crate) async fn engage(
    c: &mut sqlx::PgConnection,
    base: Uuid,
    instant: i64,
) -> Resultat<Option<Operation>> {
    let semaine = effort::semaine(instant);
    let planete: Option<String> = sqlx::query_scalar(
        "select planete from gestes_operation where base = $1 and semaine = $2 \
         and geste in ('degat', 'ote') order by fait_le desc, id desc limit 1",
    )
    .bind(base)
    .bind(semaine)
    .fetch_optional(&mut *c)
    .await?;
    let Some(planete) = planete else {
        return Ok(None);
    };
    Ok(de_la_semaine(c, instant)
        .await?
        .into_iter()
        .find(|o| o.planete == planete))
}

/// Un geste de ce colon compte pour l'opération : il est gardé, et ses étoiles nouvelles sont payées. `contre` : l'adversaire, ou
/// le colon aidé.
pub(crate) async fn compter(
    c: &mut sqlx::PgConnection,
    o: &Operation,
    (id, planete, etat): (Uuid, &str, &mut EtatBase),
    (geste, valeur): (Geste, f64),
    contre: Option<&str>,
    instant: i64,
) -> Resultat<()> {
    let d = etat.donnees();
    let points = operations::points(d, geste, valeur);
    if points < 0.05 || effort::semaine(instant) != o.semaine {
        return Ok(());
    }
    let avant = points_de(c, id, o.semaine).await?;
    sqlx::query(
        "insert into gestes_operation (semaine, planete, base, camp, geste, valeur, points, contre, fait_le) \
         values ($1, $2, $3, $4, $5, $6, $7, $8, to_timestamp($9))",
    )
    .bind(o.semaine)
    .bind(&o.planete)
    .bind(id)
    .bind(if planete == o.planete { "attaque" } else { "defense" })
    .bind(geste.nom())
    .bind(valeur)
    .bind(points)
    .bind(contre)
    .bind(instant as f64)
    .execute(&mut *c)
    .await?;
    let quand = etat.calcule_le;
    operations::recompenser(d, etat, (avant, avant + points), quand);
    Ok(())
}

/// Les points d'opération d'un colon dans la semaine.
async fn points_de(c: &mut sqlx::PgConnection, base: Uuid, semaine: i64) -> Resultat<f64> {
    Ok(sqlx::query_scalar(
        "select coalesce(sum(points), 0) from gestes_operation where base = $1 and semaine = $2",
    )
    .bind(base)
    .bind(semaine)
    .fetch_one(&mut *c)
    .await?)
}

/// Les points d'état ôtés à la cible dans la semaine.
async fn degats(c: &mut sqlx::PgConnection, o: &Operation) -> Resultat<f64> {
    Ok(sqlx::query_scalar(
        "select coalesce(sum(valeur), 0) from gestes_operation \
         where semaine = $1 and planete = $2 and geste = 'degat'",
    )
    .bind(o.semaine)
    .bind(&o.planete)
    .fetch_one(&mut *c)
    .await?)
}

/// `tenir`, à l'heure du serveur.
pub async fn horloge(pool: &sqlx::PgPool) -> Resultat<()> {
    tenir(pool, maintenant_ms().div_euclid(1000)).await
}

/// Ouvre les opérations de la semaine, dit celles dont l'objectif est atteint, et clôt celles des semaines passées. Le serveur
/// l'appelle à intervalle régulier ; deux appels en même temps ne paient qu'une fois.
pub async fn tenir(pool: &sqlx::PgPool, instant: i64) -> Resultat<()> {
    let mut transaction = pool.begin().await?;
    de_la_semaine(&mut transaction, instant).await?;
    let semaine = effort::semaine(instant);
    let ouvertes: Vec<Operation> = sqlx::query_as(lire_operations!(
        "where reussie is null and semaine <= $1 order by semaine, planete for no key update skip locked"
    ))
    .bind(semaine)
    .fetch_all(&mut *transaction)
    .await?;
    for o in ouvertes {
        let ote = degats(&mut transaction, &o).await?;
        let reussie = ote >= o.objectif - 1e-9;
        if !reussie && o.semaine == semaine {
            continue;
        }
        let combattue: bool = sqlx::query_scalar(
            "select exists (select 1 from gestes_operation where semaine = $1 and planete = $2 and geste in ('degat', 'ote'))",
        )
        .bind(o.semaine)
        .bind(&o.planete)
        .fetch_one(&mut *transaction)
        .await?;
        // Personne n'a combattu : la semaine n'a pas été jouée, personne ne reçoit rien.
        let tx = if combattue {
            moteur::donnees::donnees().operation.tresor.tx
        } else {
            0
        };
        sqlx::query(
            "update operations set reussie = $3, tx = $4 where semaine = $1 and planete = $2",
        )
        .bind(o.semaine)
        .bind(&o.planete)
        .bind(reussie)
        .bind(tx)
        .execute(&mut *transaction)
        .await?;
        if tx == 0 {
            continue;
        }
        let gagnante = if reussie { &o.planete } else { &o.visee };
        crate::bases::mouvement_tresor(&mut transaction, gagnante, tx).await?;
        // PNN l'annonce sur les deux planètes ; `defenseur` : la planète qui se défendait.
        for planete in [&o.planete, &o.visee] {
            let nouvelle = crate::superviseurs::Nouvelle {
                planete,
                genre: if reussie {
                    "operation_reussie"
                } else {
                    "operation_tenue"
                },
                pillard: "",
                origine: &o.planete,
                superviseur: None,
                cible: Some(&o.cible),
                defenseur: Some(&o.visee),
                dans_s: 0.0,
            };
            crate::superviseurs::annoncer(&mut transaction, &nouvelle).await?;
        }
    }
    transaction.commit().await?;
    Ok(())
}

/// Un colon et ce qu'il a fait pour l'opération, de son côté.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct ColonOperation {
    pub nom: String,
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ligue: Option<Ligue>,
    pub points: f64,
    pub moi: bool,
}

/// Un des derniers gestes de l'opération.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct GesteOperation {
    /// Son auteur (absent : un compte supprimé).
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nom: Option<String>,
    pub attaque: bool,
    pub geste: Geste,
    pub valeur: f64,
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contre: Option<String>,
    #[ts(type = "number")]
    pub instant: i64,
}

/// Une opération de la semaine, comme la voit un colon d'une des deux planètes.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct VueOperation {
    pub attaquante: String,
    pub visee: String,
    /// Le Superviseur désigné, sa place sur la carte de sa planète, et son état (%).
    pub cible: String,
    #[ts(type = "[number, number]")]
    pub point: Point,
    pub etat_pct: f64,
    /// Les points d'état à lui ôter dans la semaine, et ceux qu'il a déjà perdus.
    pub objectif: f64,
    pub degats: f64,
    pub reussie: bool,
    /// Les flottes de la planète du colon en route vers elle (celles d'en face ne se voient que sur sa carte).
    pub en_route: usize,
    pub attaquants: Vec<ColonOperation>,
    pub defenseurs: Vec<ColonOperation>,
    /// Tous ceux qui s'y sont battus, des deux côtés.
    pub colons: [usize; 2],
    pub gestes: Vec<GesteOperation>,
}

/// Une opération close, ou déjà gagnée.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct OperationPassee {
    #[ts(type = "number")]
    pub semaine: i64,
    pub attaquante: String,
    pub visee: String,
    pub cible: String,
    pub reussie: bool,
    pub objectif: f64,
    pub degats: f64,
    #[ts(type = "number")]
    pub tx: i64,
}

/// La page de l'opération de la semaine : celle que mène la planète du colon, et celle qu'elle subit.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct PageOperation {
    pub planete: String,
    #[ts(type = "number")]
    pub semaine: i64,
    #[ts(type = "number")]
    pub cloture: i64,
    #[ts(type = "number")]
    pub maintenant: i64,
    pub attaque: VueOperation,
    pub defense: VueOperation,
    /// Les points et les étoiles du colon cette semaine.
    pub points: f64,
    pub etoiles: usize,
    /// Les semaines closes, la plus récente d'abord.
    pub passees: Vec<OperationPassee>,
}

async fn vue(
    c: &mut sqlx::PgConnection,
    o: &Operation,
    (moi, planete): (Uuid, &str),
    instant: i64,
) -> Resultat<VueOperation> {
    let ici = donnees_de(&o.visee);
    let rang = moteur::superviseurs::rang_de(ici, &o.cible).unwrap_or(0);
    let lignes: Vec<(Uuid, String, Option<String>, String, f64)> = sqlx::query_as(
        "select b.id, b.nom, b.etat->>'ligue', g.camp, sum(g.points) from gestes_operation g \
         join bases b on b.id = g.base where g.semaine = $1 and g.planete = $2 \
         group by b.id, b.nom, b.etat->>'ligue', g.camp order by sum(g.points) desc, b.nom",
    )
    .bind(o.semaine)
    .bind(&o.planete)
    .fetch_all(&mut *c)
    .await?;
    let cote = |camp: &str| -> Vec<&(Uuid, String, Option<String>, String, f64)> {
        lignes.iter().filter(|l| l.3 == camp).collect()
    };
    let montrer = |l: Vec<&(Uuid, String, Option<String>, String, f64)>| -> Vec<ColonOperation> {
        l.iter()
            .enumerate()
            .filter(|(i, x)| *i < COLONS || x.0 == moi)
            .map(|(_, x)| ColonOperation {
                nom: x.1.clone(),
                ligue: x.2.as_ref().and_then(|l| {
                    serde_json::from_value(serde_json::Value::String(l.clone())).ok()
                }),
                points: x.4,
                moi: x.0 == moi,
            })
            .collect()
    };
    let (attaque, defense) = (cote("attaque"), cote("defense"));
    let colons = [attaque.len(), defense.len()];
    type Fait = (Option<String>, String, String, f64, Option<String>, i64);
    let gestes: Vec<Fait> = sqlx::query_as(
        "select b.nom, g.camp, g.geste, g.valeur, g.contre, extract(epoch from g.fait_le)::bigint \
         from gestes_operation g left join bases b on b.id = g.base \
         where g.semaine = $1 and g.planete = $2 order by g.fait_le desc, g.id desc limit $3",
    )
    .bind(o.semaine)
    .bind(&o.planete)
    .bind(GESTES)
    .fetch_all(&mut *c)
    .await?;
    let en_route: i64 = if planete == o.planete {
        sqlx::query_scalar(
            "select count(*) from sabotages s join bases b on b.id = s.attaquant \
             where not s.resolu and s.planete = $1 and s.superviseur = $2 and s.bastion is null \
             and s.infrastructure is null and b.planete = $3",
        )
        .bind(&o.visee)
        .bind(i32::try_from(rang).unwrap_or(0))
        .bind(&o.planete)
        .fetch_one(&mut *c)
        .await?
    } else {
        0
    };
    Ok(VueOperation {
        attaquante: o.planete.clone(),
        visee: o.visee.clone(),
        cible: o.cible.clone(),
        point: moteur::superviseurs::structures(ici)
            .get(rang)
            .map_or(ici.carte.capitale, |s| s.1),
        etat_pct: crate::superviseurs::etats(&mut *c, &o.visee, instant)
            .await?
            .get(rang)
            .map_or(100.0, |e| e.pct),
        objectif: o.objectif,
        degats: degats(&mut *c, o).await?,
        reussie: o.reussie == Some(true),
        en_route: usize::try_from(en_route).unwrap_or(0),
        attaquants: montrer(attaque),
        defenseurs: montrer(defense),
        colons,
        gestes: gestes
            .into_iter()
            .filter_map(|(nom, camp, geste, valeur, contre, instant)| {
                Some(GesteOperation {
                    nom,
                    attaque: camp == "attaque",
                    geste: Geste::de(&geste)?,
                    valeur,
                    contre,
                    instant,
                })
            })
            .collect(),
    })
}

/// `GET /api/operation` — l'opération de la semaine (D1829).
pub async fn lire(State(etat): State<Etat>, connecte: Connecte) -> Resultat<Json<PageOperation>> {
    let maintenant = maintenant_ms().div_euclid(1000);
    let mut transaction = etat.base.begin().await?;
    let moi: Option<(Uuid, String)> =
        sqlx::query_as("select id, planete from bases where compte_id = $1")
            .bind(connecte.compte_id)
            .fetch_optional(&mut *transaction)
            .await?;
    let (id, planete) = moi.ok_or(ErreurApi::Introuvable)?;
    let semaine = effort::semaine(maintenant);
    let les_trois = de_la_semaine(&mut transaction, maintenant).await?;
    let par = |f: &dyn Fn(&&Operation) -> bool| les_trois.iter().find(f).cloned();
    let attaque = par(&|o| o.planete == planete).ok_or(ErreurApi::Introuvable)?;
    let defense = par(&|o| o.visee == planete).ok_or(ErreurApi::Introuvable)?;
    let passees: Vec<Operation> = sqlx::query_as(lire_operations!(
        "where semaine < $1 and reussie is not null and tx > 0 and (planete = $2 or visee = $2) \
         order by semaine desc, planete limit $3"
    ))
    .bind(semaine)
    .bind(&planete)
    .bind(PASSEES)
    .fetch_all(&mut *transaction)
    .await?;
    let mut anciennes = Vec::new();
    for o in passees {
        anciennes.push(OperationPassee {
            degats: degats(&mut transaction, &o).await?,
            semaine: o.semaine,
            attaquante: o.planete,
            visee: o.visee,
            cible: o.cible,
            reussie: o.reussie == Some(true),
            objectif: o.objectif,
            tx: o.tx,
        });
    }
    let points = points_de(&mut transaction, id, semaine).await?;
    let page = PageOperation {
        semaine,
        cloture: effort::cloture(maintenant),
        maintenant,
        attaque: vue(&mut transaction, &attaque, (id, &planete), maintenant).await?,
        defense: vue(&mut transaction, &defense, (id, &planete), maintenant).await?,
        points,
        etoiles: operations::etoiles(donnees_de(&planete), points),
        passees: anciennes,
        planete,
    };
    transaction.commit().await?;
    Ok(Json(page))
}
