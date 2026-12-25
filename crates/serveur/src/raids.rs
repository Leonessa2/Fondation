//! Les raids entre colons de planètes différentes (BIBLE §11.2 ter, D35, D673, D685). Le moteur fait
//! le combat et ses effets ; le serveur tient ce qui lie plusieurs bases : les raids en route, les
//! « trains » (la fenêtre avant l'arrivée des forces de sécurité, le pillage plafonné pour tout le
//! raid), la sécurisation d'une base tombée, le délai par assaillant et les primes sur la tête des
//! pillards. Un raid se joue quand l'assaillant ou sa cible ouvre le jeu, à l'heure de son arrivée.

use std::collections::HashMap;
use std::time::Duration;

use axum::extract::{Path, State};
use axum::Json;
use moteur::donnees::donnees_de;
use moteur::etat::{EtatBase, TUTO_LIBRE};
use moteur::superviseurs::ReglesSuperviseurs;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::{
    enregistrer, lire_etat, maintenant_ms, regle, temps_reglable, Horloge, ReponseBase,
};
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Envoyer une flotte en escale raider une colonie de la planète (D685).
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeRaid {
    pub flotte: usize,
    /// Le nom de la base visée.
    pub base: String,
    /// D1840 : les points de passage de la route qu'il a tracée (les Raiders) ; aucun : tout droit.
    #[serde(default)]
    #[ts(optional, type = "Array<[number, number]>")]
    pub etapes: Vec<moteur::donnees::Point>,
    /// D1830 : seulement l'observer, puis rentrer (les Raiders).
    #[serde(default)]
    #[ts(optional, as = "Option<bool>")]
    pub eclaireur: bool,
}

/// Une colonie d'une autre planète, vue de sa surface (D685).
#[derive(Serialize, TS)]
#[ts(export)]
pub struct Colonie {
    pub nom: String,
    #[ts(type = "[number, number]")]
    pub point: [f64; 2],
    /// Pourquoi on ne peut pas la raider maintenant : « tutoriel » (elle s'installe), « protegee »
    /// (pas encore Major, D687), « securisee » (tombée à 0 %, D35), « recente » (ce joueur vient de la raider, D1452).
    /// Aucune : on peut.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub abri: Option<String>,
    /// Jusqu'à quand dure l'abri (heure du jeu, secondes).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub jusqu_a: Option<i64>,
    /// Ce que rapporterait de la raider : la part de la prime que la planète du joueur a mise sur la
    /// tête de ce colon (D673), en TX.
    pub prime_tx: f64,
    /// D1804 : ce que voit de sa défense une flotte à moi en escale sur sa planète ; aucune : je n'y ai personne.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub defense: Option<DefenseVue>,
}

/// D1804 : la défense d'une colonie, vue par une flotte en escale sur sa planète.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct DefenseVue {
    /// Le bouclier dôme allumé : ses PV, et ses PV pleins.
    pub bouclier: Option<(f64, f64)>,
    /// Les véhicules venus d'autres colons en renfort.
    pub renforts: usize,
    /// D1817 : son système contre-mesure est armé et chargé (sans dire combien il en tient).
    pub contremesures: bool,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct Colonies {
    pub colonies: Vec<Colonie>,
}

/// Un pillard d'une autre planète recherché par celle du joueur (D673).
#[derive(Serialize, TS)]
#[ts(export)]
pub struct Pillard {
    /// Le nom de sa base.
    pub nom: String,
    /// Sa planète.
    pub planete: String,
    /// La prime qui reste sur sa tête, en TX.
    pub prime_tx: f64,
    /// Son dernier raid chez nous, et la fin de l'avis.
    #[ts(type = "number")]
    pub pose: i64,
    #[ts(type = "number")]
    pub fin: i64,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct Pillards {
    pub pillards: Vec<Pillard>,
}

/// Les chiffres des raids (les mêmes sur toutes les planètes).
fn regles() -> &'static moteur::donnees::ReglesRaid {
    &moteur::donnees::donnees().flottes.combat.raid
}

/// Pourquoi une base est à l'abri des raids à cet instant, et jusqu'à quand (D685).
pub(crate) async fn abri(
    connexion: &mut sqlx::PgConnection,
    base: Uuid,
    etat: &EtatBase,
    instant: i64,
) -> Resultat<Option<(String, Option<i64>)>> {
    if etat.tutoriel < TUTO_LIBRE {
        return Ok(Some(("tutoriel".into(), None)));
    }
    // À l'abri jusqu'au grade Major (D687, Preda : « Major »).
    if moteur::vue::grade(etat) != moteur::vue::Grade::Major {
        return Ok(Some(("protegee".into(), None)));
    }
    let securisee: Option<i64> = sqlx::query_scalar(
        "select max(securisee_jusqu) from trains where cible = $1 and securisee_jusqu > $2",
    )
    .bind(base)
    .bind(instant)
    .fetch_one(&mut *connexion)
    .await?;
    Ok(securisee.map(|fin| ("securisee".to_string(), Some(fin))))
}

/// Jusqu'à quand cet assaillant doit attendre avant de raider de nouveau cette base (D35) ; aucune attente pendant la
/// fenêtre d'un train en cours. Le Raider repart plus vite (D690).
async fn delai_raid(
    connexion: &mut sqlx::PgConnection,
    attaquant: &EtatBase,
    moi: Uuid,
    cible: Uuid,
    instant: i64,
) -> Resultat<Option<i64>> {
    let r = regles();
    let dernier: Option<i64> = sqlx::query_scalar(
        "select max(arrivee) from raids where attaquant = $1 and cible = $2 and resolu and not retour",
    )
    .bind(moi)
    .bind(cible)
    .fetch_one(&mut *connexion)
    .await?;
    let Some(dernier) = dernier else {
        return Ok(None);
    };
    let train_ouvert: bool = sqlx::query_scalar(
        "select exists(select 1 from trains where cible = $1 and debut + $3 >= $2)",
    )
    .bind(cible)
    .bind(instant)
    .bind(r.fenetre_s)
    .fetch_one(&mut *connexion)
    .await?;
    let delai = r.delai_s as f64
        * (1.0
            - attaquant
                .fiche_ligue(attaquant.donnees())
                .map_or(0.0, |l| l.delai_raid_pct)
                / 100.0);
    let fin = dernier + delai.ceil() as i64;
    Ok((instant < fin && !train_ouvert).then_some(fin))
}

/// Ce que rapporte de raider ce colon : la part de la prime que la planète `planete` a mise sur sa
/// tête (D673).
async fn prime_sur(
    connexion: &mut sqlx::PgConnection,
    pillard: Uuid,
    planete: &str,
    instant: i64,
) -> Resultat<f64> {
    let r = regles();
    let primes: Vec<(f64, i64)> = sqlx::query_as(
        "select prime_tx, pose from primes where pillard = $1 and planete = $2 and not payee",
    )
    .bind(pillard)
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    let total: f64 = primes
        .iter()
        .map(|&(p, pose)| moteur::raids::prime_restante(r, p, pose, instant))
        .sum();
    Ok(total * r.prime_raid_pct / 100.0)
}

/// `GET /api/colonies/{planete}` — les colonies d'une autre planète, sur sa surface (D685).
pub async fn colonies(
    State(etat): State<Etat>,
    connecte: Connecte,
    Path(planete): Path<String>,
) -> Resultat<Json<Colonies>> {
    if !moteur::donnees::PLANETES_OUVERTES.contains(&planete.as_str()) {
        return Ok(Json(Colonies {
            colonies: Vec::new(),
        }));
    }
    let mut connexion = etat.base.acquire().await?;
    let (moi, ma_planete, mon_etat): (Uuid, String, String) =
        sqlx::query_as("select id, planete, etat::text from bases where compte_id = $1")
            .bind(connecte.compte_id)
            .fetch_optional(&mut *connexion)
            .await?
            .ok_or(ErreurApi::Introuvable)?;
    let mon_etat = lire_etat(&mon_etat)?;
    let lues = crate::etats_lus::colonies(&mut connexion, Some(&planete)).await?;
    let ici = donnees_de(&planete);
    let instant = maintenant_ms().div_euclid(1000);
    let yeux = moteur::frappes::observe(mon_etat.donnees(), &mon_etat, &planete, instant);
    let mut colonies = Vec::new();
    for c in lues {
        if c.compte_id == connecte.compte_id || c.etat.detruite_le.is_some() {
            continue;
        }
        let (id, compte, nom, base) = (c.id, c.compte_id, c.nom, &*c.etat);
        let mut abri = abri(&mut connexion, id, base, instant).await?;
        if abri.is_none() {
            abri = delai_raid(&mut connexion, &mon_etat, moi, id, instant)
                .await?
                .map(|fin| ("recente".to_string(), Some(fin)));
        }
        let prime_tx = prime_sur(&mut connexion, compte, &ma_planete, instant).await?;
        let defense = if yeux {
            Some(DefenseVue {
                bouclier: moteur::dome::au_combat(ici, base),
                renforts: crate::metiers::vehicules_en_renfort(&mut connexion, id, instant).await?,
                contremesures: moteur::contremesures::pret(base),
            })
        } else {
            None
        };
        colonies.push(Colonie {
            defense,
            nom,
            point: base.position(ici),
            jusqu_a: abri.as_ref().and_then(|a| a.1),
            abri: abri.map(|a| a.0),
            prime_tx,
        });
    }
    Ok(Json(Colonies { colonies }))
}

/// `GET /api/pillards` — les pillards d'autres planètes recherchés par celle du joueur (D673).
pub async fn pillards(State(etat): State<Etat>, connecte: Connecte) -> Resultat<Json<Pillards>> {
    let r = regles();
    type Ligne = (String, String, f64, i64);
    let lignes: Vec<Ligne> = sqlx::query_as(
        "select b.nom, b.planete, p.prime_tx, p.pose from primes p \
         join bases b on b.compte_id = p.pillard \
         where not p.payee \
           and p.planete = (select planete from bases where compte_id = $1) \
         order by p.pose desc",
    )
    .bind(connecte.compte_id)
    .fetch_all(&etat.base)
    .await?;
    let instant = maintenant_ms().div_euclid(1000);
    let mut pillards: Vec<Pillard> = Vec::new();
    for (nom, planete, prime_tx, pose) in lignes {
        let reste = moteur::raids::prime_restante(r, prime_tx, pose, instant);
        if reste <= 0.0 {
            continue;
        }
        match pillards.iter_mut().find(|p| p.nom == nom) {
            Some(p) => p.prime_tx += reste,
            None => pillards.push(Pillard {
                nom,
                planete,
                prime_tx: reste,
                pose,
                fin: pose + r.prime_duree_s,
            }),
        }
    }
    Ok(Json(Pillards { pillards }))
}

/// `POST /api/raid` — une flotte en escale part raider une colonie de la planète (D685) : les deux
/// bases sont verrouillées dans l'ordre de leur identifiant.
pub async fn raider(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeRaid>,
) -> Resultat<Json<ReponseBase>> {
    let cle = format!("raid:{}", connecte.compte_id);
    if !etat.limites.autoriser(&cle, 30, Duration::from_secs(60)) {
        return Err(ErreurApi::TropDeDemandes);
    }
    resoudre(&etat, connecte.compte_id).await;
    let mut transaction = etat.base.begin().await?;
    type Ligne = (Uuid, Uuid, String, String, String, i64, i16, i64);
    let lignes: Vec<Ligne> = sqlx::query_as(
        "select id, compte_id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
         from bases where compte_id = $1 or nom = $2 order by id for update",
    )
    .bind(connecte.compte_id)
    .bind(&demande.base)
    .fetch_all(&mut *transaction)
    .await?;
    let moi = lignes
        .iter()
        .find(|l| l.1 == connecte.compte_id)
        .ok_or(ErreurApi::Introuvable)?;
    let cible = lignes
        .iter()
        .find(|l| l.2 == demande.base && l.1 != connecte.compte_id && l.3 != moi.3)
        .ok_or(ErreurApi::Invalide("base"))?;
    let horloge = Horloge {
        decalage_s: moi.5,
        vitesse: moi.6,
        vitesse_depuis: moi.7,
    };
    let instant = horloge.heure(maintenant_ms());
    let mut base = lire_etat(&moi.4)?;
    moteur::temps::avancer_avec(base.donnees(), &mut base, instant);
    // Il faut être Major pour raider (BIBLE §4.2, D687).
    if moteur::vue::grade(&base) != moteur::vue::Grade::Major {
        return Err(ErreurApi::Regle("raid_grade".into()));
    }
    let base_cible = lire_etat(&cible.4)?;
    if let Some((raison, _)) = abri(&mut transaction, cible.0, &base_cible, instant).await? {
        return Err(ErreurApi::Regle(format!("raid_{raison}")));
    }
    // D1830 : l'éclaireur est le métier du Raider.
    if demande.eclaireur && !moteur::metiers::est(&base, moteur::types::Ligue::Raider) {
        return Err(ErreurApi::Regle("ligue_requise".into()));
    }
    // Le délai par assaillant (D35), sauf pendant la fenêtre d'un train en cours ; un éclaireur ne raide pas.
    if !demande.eclaireur
        && delai_raid(&mut transaction, &base, moi.0, cible.0, instant)
            .await?
            .is_some()
    {
        return Err(ErreurApi::Regle("raid_trop_tot".into()));
    }
    let ici = donnees_de(&cible.3);
    let point = base_cible.position(ici);
    let d = base.donnees();
    let etapes = crate::metiers::etapes(&base, &demande.etapes)?;
    let arrivee = moteur::raids::partir_par(
        d,
        ici,
        &mut base,
        demande.flotte,
        (&cible.0.to_string(), &cible.2),
        point,
        (etapes, demande.eclaireur),
        instant,
    )
    .map_err(regle)?;
    let id: i64 = sqlx::query_scalar(
        "insert into raids (attaquant, flotte, cible, depart, arrivee, retour) values ($1, $2, $3, $4, $5, $6) \
         returning id",
    )
    .bind(moi.0)
    .bind(i32::try_from(demande.flotte).unwrap_or(0))
    .bind(cible.0)
    .bind(instant)
    .bind(arrivee)
    // D1830 : comme un retour, un éclaireur ne compte pas dans le délai entre deux raids.
    .bind(demande.eclaireur)
    .fetch_one(&mut *transaction)
    .await?;
    // Les flottes en embuscade sur la planète visée guettent sa route (D691).
    if let Some((raid, ville, _)) =
        raid_en_route(&base, demande.flotte, &cible.0.to_string(), Some(instant))
    {
        // D826 : plus d'alerte au départ (D808, D809 retirées) : PNN annonce le raid une fois qu'il a eu
        // lieu, et le sonar des Superviseurs ne montre le pillard que dans leur rayon.
        let proie = Proie {
            raid: id,
            pillard: &moi.2,
            planete: &moi.3,
            cible: &cible.2,
            depuis: ici.carte.villes.get(&ville).copied().unwrap_or(raid.point),
            route: &raid,
        };
        guetter(&mut transaction, &cible.3, moi.0, &proie, instant).await?;
    }
    enregistrer(&mut transaction, moi.0, &base).await?;
    transaction.commit().await?;
    // Une embuscade tendue : le radar du pillard le prévient peut-être (D692).
    alerte_radar(&etat, id).await;
    let base = relire(&etat, moi.0).await.unwrap_or(base);
    Ok(Json(ReponseBase {
        nom: moi.2.clone(),
        planete: moi.3.clone(),
        etat: base,
        maintenant: instant,
        vitesse: horloge.vitesse(),
        temps_reglable: temps_reglable(&etat, &connecte),
    }))
}

/// Les flottes en embuscade sur la planète `ici` guettent la route d'une proie qui part (D691).
pub(crate) async fn guetter(
    connexion: &mut sqlx::PgConnection,
    ici: &str,
    pillard: Uuid,
    proie: &Proie<'_>,
    instant: i64,
) -> Resultat<()> {
    let guetteurs: Vec<(Uuid, i32, String)> = sqlx::query_as(
        "select e.base, e.flotte, b.etat::text from embuscades e join bases b on b.id = e.base \
         where b.planete = $1 and b.id <> $2 order by b.id, e.flotte for update of b",
    )
    .bind(ici)
    .bind(pillard)
    .fetch_all(&mut *connexion)
    .await?;
    let mut lus: HashMap<Uuid, EtatBase> = HashMap::new();
    for (guetteur, fl, texte) in guetteurs {
        let etat_g = match lus.entry(guetteur) {
            std::collections::hash_map::Entry::Occupied(o) => o.into_mut(),
            std::collections::hash_map::Entry::Vacant(v) => {
                let mut lu = lire_etat(&texte)?;
                moteur::temps::avancer_avec(donnees_de(ici), &mut lu, instant);
                v.insert(lu)
            }
        };
        tendre(&mut *connexion, guetteur, etat_g, fl, proie, instant).await?;
    }
    for (guetteur, etat_g) in &lus {
        enregistrer(&mut *connexion, *guetteur, etat_g).await?;
    }
    Ok(())
}

/// Faire demi-tour sur la route d'un raid (D693).
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeDemiTour {
    pub flotte: usize,
}

/// `POST /api/demi-tour` — le pillard fait demi-tour (D693, D43) : sa flotte rentre à son escale au
/// même pas. Les poursuivants qui n'arrivent au point de rencontre qu'après son retour sont semés ;
/// les autres le rattrapent quand même.
pub async fn demi_tour(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeDemiTour>,
) -> Resultat<Json<ReponseBase>> {
    let cle = format!("demi_tour:{}", connecte.compte_id);
    if !etat.limites.autoriser(&cle, 30, Duration::from_secs(60)) {
        return Err(ErreurApi::TropDeDemandes);
    }
    resoudre(&etat, connecte.compte_id).await;
    let mut transaction = etat.base.begin().await?;
    let flotte = i32::try_from(demande.flotte).map_err(|_| ErreurApi::Invalide("flotte"))?;
    // Le raid d'abord, puis la base, comme pour intercepter.
    let id: Option<i64> = sqlx::query_scalar(
        "select r.id from raids r join bases b on b.id = r.attaquant \
         where b.compte_id = $1 and r.flotte = $2 and not r.resolu for update of r",
    )
    .bind(connecte.compte_id)
    .bind(flotte)
    .fetch_optional(&mut *transaction)
    .await?;
    // D1827 : ou d'une attaque sur une structure de l'État.
    let attaque = match id {
        Some(_) => None,
        None => crate::attaques::en_route_de(&mut transaction, connecte.compte_id, flotte).await?,
    };
    let id = id
        .or(attaque.map(|a| -a))
        .ok_or_else(|| ErreurApi::Regle("demi_tour_impossible".into()))?;
    let moi: LigneBase = sqlx::query_as(
        "select id, compte_id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
         from bases where compte_id = $1 for update",
    )
    .bind(connecte.compte_id)
    .fetch_optional(&mut *transaction)
    .await?
    .ok_or(ErreurApi::Introuvable)?;
    let horloge = Horloge {
        decalage_s: moi.5,
        vitesse: moi.6,
        vitesse_depuis: moi.7,
    };
    let instant = horloge.heure(maintenant_ms());
    let mut base = lire_etat(&moi.4)?;
    moteur::temps::avancer_avec(base.donnees(), &mut base, instant);
    let retour = moteur::raids::demi_tour(&mut base, demande.flotte, instant)
        .map_err(|_| ErreurApi::Regle("demi_tour_impossible".into()))?;
    if attaque.is_some() {
        crate::attaques::revenir(&mut transaction, -id, retour, instant).await?;
    } else {
        sqlx::query("update raids set arrivee = $2 where id = $1")
            .bind(id)
            .bind(retour)
            .execute(&mut *transaction)
            .await?;
    }
    enregistrer(&mut transaction, moi.0, &base).await?;
    transaction.commit().await?;
    // Les poursuivants semés l'apprennent tout de suite.
    alerte_radar(&etat, id).await;
    let base = relire(&etat, moi.0).await.unwrap_or(base);
    Ok(Json(ReponseBase {
        nom: moi.2.clone(),
        planete: moi.3.clone(),
        etat: base,
        maintenant: instant,
        vitesse: horloge.vitesse(),
        temps_reglable: temps_reglable(&etat, &connecte),
    }))
}

/// Joue tout de suite ce qui est dû sur le raid `id`, dont l'alerte du radar de bord du pillard
/// (D43, D692), sans faire échouer la demande qui vient d'être enregistrée.
async fn alerte_radar(etat: &Etat, id: i64) {
    let joue = if id < 0 {
        crate::attaques::resoudre_une(&etat.base, -id).await
    } else {
        resoudre_un(etat, id).await
    };
    if let Err(erreur) = joue {
        tracing::error!("raid {id} : alerte non donnée : {erreur}");
    }
}

/// L'état enregistré d'une base, relu après coup.
pub(crate) async fn relire(etat: &Etat, base: Uuid) -> Option<EtatBase> {
    let texte: String = sqlx::query_scalar("select etat::text from bases where id = $1")
        .bind(base)
        .fetch_one(&etat.base)
        .await
        .ok()?;
    lire_etat(&texte).ok()
}

/// Envoyer une flotte armée couvrir la base d'un autre colon de sa planète (D689).
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeCouverture {
    pub flotte: usize,
    /// Le nom de la base à couvrir.
    pub base: String,
}

/// `POST /api/couvrir` — une flotte armée part couvrir la base d'un autre colon de la planète
/// (D689, BIBLE §11.3) : arrivée, elle la défend contre les raids.
pub async fn couvrir(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeCouverture>,
) -> Resultat<Json<ReponseBase>> {
    let cle = format!("couvrir:{}", connecte.compte_id);
    if !etat.limites.autoriser(&cle, 30, Duration::from_secs(60)) {
        return Err(ErreurApi::TropDeDemandes);
    }
    resoudre(&etat, connecte.compte_id).await;
    let mut transaction = etat.base.begin().await?;
    let lignes: Vec<LigneBase> = sqlx::query_as(
        "select id, compte_id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
         from bases where compte_id = $1 or nom = $2 order by id for update",
    )
    .bind(connecte.compte_id)
    .bind(&demande.base)
    .fetch_all(&mut *transaction)
    .await?;
    let moi = lignes
        .iter()
        .find(|l| l.1 == connecte.compte_id)
        .ok_or(ErreurApi::Introuvable)?;
    // Seulement chez un autre colon de sa planète.
    let cible = lignes
        .iter()
        .find(|l| l.2 == demande.base && l.1 != connecte.compte_id && l.3 == moi.3)
        .ok_or(ErreurApi::Invalide("base"))?;
    let horloge = Horloge {
        decalage_s: moi.5,
        vitesse: moi.6,
        vitesse_depuis: moi.7,
    };
    let instant = horloge.heure(maintenant_ms());
    let mut base = lire_etat(&moi.4)?;
    moteur::temps::avancer_avec(base.donnees(), &mut base, instant);
    let base_cible = lire_etat(&cible.4)?;
    let d = base.donnees();
    let couverture = moteur::couvertures::Couverture {
        base: cible.0.to_string(),
        nom: cible.2.clone(),
        point: base_cible.position(d),
        combattu: false,
        structure: false,
    };
    moteur::couvertures::partir(d, &mut base, demande.flotte, couverture, instant)
        .map_err(regle)?;
    let flotte = i32::try_from(demande.flotte).unwrap_or(0);
    sqlx::query(
        "insert into couvertures (couvreur, flotte, cible) values ($1, $2, $3) \
         on conflict (couvreur, flotte) do update set cible = excluded.cible",
    )
    .bind(moi.0)
    .bind(flotte)
    .bind(cible.0)
    .execute(&mut *transaction)
    .await?;
    enregistrer(&mut transaction, moi.0, &base).await?;
    transaction.commit().await?;
    Ok(Json(ReponseBase {
        nom: moi.2.clone(),
        planete: moi.3.clone(),
        etat: base,
        maintenant: instant,
        vitesse: horloge.vitesse(),
        temps_reglable: temps_reglable(&etat, &connecte),
    }))
}

/// Joue les raids arrivés où ce colon est l'assaillant ou la cible, et les interceptions dues où il
/// est l'un des trois (D688). Une panne ne bloque pas le jeu :
/// elle est notée, le raid attendra la visite suivante.
pub(crate) async fn resoudre(etat: &Etat, compte_id: Uuid) {
    // D1844 : les salves arrivées d'abord : elles entament ce qui se bat ensuite.
    if let Err(erreur) = crate::tirs::avancer(&etat.base).await {
        tracing::error!("salves en attente illisibles : {erreur}");
    }
    // D1827 : les attaques arrivées sur les structures de l'État (D817), et leurs interceptions.
    if let Err(erreur) = crate::attaques::avancer(&etat.base).await {
        tracing::error!("attaques en attente illisibles : {erreur}");
    }
    let dus: Result<Vec<i64>, sqlx::Error> = sqlx::query_scalar(
        "select r.id from raids r \
         join bases a on a.id = r.attaquant join bases c on c.id = r.cible \
         where not r.resolu and (a.compte_id = $1 or c.compte_id = $1 or exists ( \
           select 1 from interceptions i join bases b on b.id = i.intercepteur \
           where i.raid = r.id and not i.resolu and b.compte_id = $1) or exists ( \
           select 1 from couvertures k join bases b on b.id = k.couvreur \
           where k.cible = r.cible and b.compte_id = $1)) \
         order by r.arrivee",
    )
    .bind(compte_id)
    .fetch_all(&etat.base)
    .await;
    let dus = match dus {
        Ok(dus) => dus,
        Err(erreur) => {
            tracing::error!("raids en attente illisibles : {erreur}");
            return;
        }
    };
    for id in dus {
        if let Err(erreur) = resoudre_un(etat, id).await {
            tracing::error!("raid {id} non joué : {erreur}");
        }
    }
}

/// Le raid est joué (ou n'aura pas lieu).
async fn fini(connexion: &mut sqlx::PgConnection, id: i64) -> Resultat<()> {
    sqlx::query("update raids set resolu = true where id = $1")
        .bind(id)
        .execute(connexion)
        .await?;
    Ok(())
}

/// Une base lue pour un raid : id, compte, nom, planète, état, horloge.
pub(crate) type LigneBase = (Uuid, Uuid, String, String, String, i64, i16, i64);

/// Enregistre les bases changées par les interceptions (sauf celles que le raid enregistre).
pub(crate) async fn sauver(
    connexion: &mut sqlx::PgConnection,
    etats: &HashMap<Uuid, EtatBase>,
    changees: &[Uuid],
) -> Resultat<()> {
    for id in changees {
        if let Some(base) = etats.get(id) {
            enregistrer(&mut *connexion, *id, base).await?;
        }
    }
    Ok(())
}

/// L'interception est jouée (ou n'aura pas lieu).
pub(crate) async fn interception_finie(
    connexion: &mut sqlx::PgConnection,
    id: i64,
) -> Resultat<()> {
    sqlx::query("update interceptions set resolu = true where id = $1")
        .bind(id)
        .execute(connexion)
        .await?;
    Ok(())
}

/// Ce que vise le pillard qu'on intercepte : la base d'un colon (D688), ou une structure de l'État (D1827).
pub(crate) struct But<'a> {
    /// L'identifiant de la cible sur sa route, et l'heure de son départ (aucune : une flotte n'y va qu'une fois à la fois).
    pub id: String,
    pub depart: Option<i64>,
    /// Le nom de la base, ou l'identifiant de la structure.
    pub nom: &'a str,
    /// La base visée, à prévenir.
    pub base: Option<Uuid>,
}

/// Joue une interception (D688) à l'heure de la rencontre : la flotte de l'intercepteur `i` contre
/// la flotte `n` du pillard `a`, en route vers `but`.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn jouer_interception(
    connexion: &mut sqlx::PgConnection,
    interception: i64,
    raid: i64,
    (a, i): (&LigneBase, &LigneBase),
    but: &But<'_>,
    etats: &mut HashMap<Uuid, EtatBase>,
    n: usize,
    fl: usize,
    rencontre: i64,
) -> Resultat<()> {
    let r = regles();
    for id in [a.0, i.0] {
        if let Some(base) = etats.get_mut(&id) {
            if base.calcule_le < rencontre {
                moteur::temps::avancer_avec(base.donnees(), base, rencontre);
            }
        }
    }
    let ici = donnees_de(&i.3);
    let pillard = etats
        .get(&a.0)
        .and_then(|e| e.flottes.get(n))
        .filter(|f| {
            f.saut
                .as_ref()
                .and_then(|s| s.raid.as_ref())
                .is_some_and(|x| x.base == but.id && but.depart.is_none_or(|t| t == x.depart))
        })
        .cloned();
    let chasseur = etats
        .get(&i.0)
        .and_then(|e| e.flottes.get(fl))
        .filter(|f| {
            moteur::interceptions::au_rendez_vous(ici, f, raid)
                && !moteur::combat::combattants(ici, f).is_empty()
        })
        .cloned();
    let (Some(pillard), Some(chasseur)) = (pillard, chasseur) else {
        // Le pillard n'est plus en route, ou la flotte n'est pas au rendez-vous : pas de combat.
        if let Some(f) = etats.get_mut(&i.0).and_then(|e| e.flottes.get_mut(fl)) {
            if f.poursuite.as_ref().is_some_and(|p| p.raid == raid) {
                f.poursuite = None;
            }
        }
        return interception_finie(connexion, interception).await;
    };
    let charge = pillard
        .saut
        .as_ref()
        .and_then(|s| s.raid.as_ref())
        .is_some_and(|x| x.charge);
    let mut combat = moteur::interceptions::jouer(ici, &chasseur, fl, &pillard, n, rencontre);
    // D1810, D1811 : la prime de sa ligue et la marchandise reprise, pour un Support.
    if let Some(base) = etats.get(&i.0) {
        moteur::metiers::servir(ici, base, &pillard, but.base != Some(i.0), &mut combat);
    }
    let touche = moteur::interceptions::touche(&combat);
    let flotte_detruite = combat.flotte_detruite;
    // D751 : un pillard « en série » (3 vols ou plus sans être arrêté, autant de primes en attente).
    let mut en_serie = false;
    if let Some(issue) = combat.interception.as_mut() {
        issue.intercepteur.clone_from(&i.2);
        issue.pillard.clone_from(&a.2);
        issue.planete_pillard.clone_from(&a.3);
        issue.cible = but.nom.to_string();
        // La prime sur la tête du pillard (D673) : l'intercepter la rapporte toute ; l'avis est levé.
        if touche && !flotte_detruite {
            let primes: Vec<(i64, f64, i64)> = sqlx::query_as(
                "select id, prime_tx, pose from primes \
                 where pillard = $1 and planete = $2 and not payee for update",
            )
            .bind(a.1)
            .bind(&i.3)
            .fetch_all(&mut *connexion)
            .await?;
            let total: f64 = primes
                .iter()
                .map(|&(_, p, pose)| moteur::raids::prime_restante(r, p, pose, rencontre))
                .sum::<f64>()
                * r.prime_interception_pct
                / 100.0;
            en_serie = primes.len() >= moteur::tresor::PRIME_SUPPORT_SERIE;
            if total >= 1.0 {
                issue.prime_tx = total.round() as i64;
                let ids: Vec<i64> = primes.iter().map(|p| p.0).collect();
                sqlx::query("update primes set payee = true where id = any($1)")
                    .bind(&ids)
                    .execute(&mut *connexion)
                    .await?;
            }
        }
    }
    if let Some(base) = etats.get_mut(&i.0) {
        moteur::interceptions::mener(ici, base, fl, &combat);
        // D1829 : le pillard visait la cible de l'opération de la semaine.
        if but.base.is_none() {
            // L'opération suit l'heure du serveur, et non celle, réglable, d'un compte d'essai.
            let instant = maintenant_ms().div_euclid(1000);
            let operation = crate::operations::visant(connexion, &i.3, but.nom, instant).await?;
            if let Some(o) = operation.filter(|o| o.planete == a.3) {
                let otes =
                    moteur::metiers::points_otes(&combat, moteur::combat::Camp::Defenseur, None).0;
                let geste = (moteur::operations::Geste::Ote, otes);
                crate::operations::compter(
                    connexion,
                    &o,
                    (i.0, &i.3, base),
                    geste,
                    Some(&a.2),
                    instant,
                )
                .await?;
            }
        }
    }
    // D751, D858 : la prime Support, payée par le Trésor de la planète de l'intercepteur.
    if en_serie {
        let montant = crate::bases::lois_en_vigueur(connexion)
            .await?
            .get(&i.3)
            .map_or(0, |l| l.prime_support_tx);
        if let (true, Some(base)) = (montant > 0, etats.get_mut(&i.0)) {
            base.caisse = crate::bases::caisse_planete(connexion, &i.3, true).await?;
            moteur::tresor::payer_prime_support(base, montant, rencontre);
            let verse = std::mem::take(&mut base.caisse).verse_tx;
            if verse > 0 {
                crate::bases::mouvement_tresor(connexion, &i.3, -verse).await?;
            }
        }
    }
    if let Some(base) = etats.get_mut(&a.0) {
        let d = base.donnees();
        moteur::interceptions::subir(d, base, &combat);
    }
    // Le pillard à 0 % perd les drapeaux qu'il ramenait (D699) : ils rentrent chez leurs colons.
    if combat
        .interception
        .as_ref()
        .is_some_and(|i| i.pillard_detruit)
    {
        crate::effort::rendre(connexion, a.0, n).await?;
        // D1827 : PNN nomme celui qui l'a arrêté.
        let nouvelle = crate::superviseurs::Nouvelle {
            planete: &i.3,
            // D1831 : il repartait déjà, chargé de ce qu'il avait pris.
            genre: if charge { "reprise" } else { "defense" },
            pillard: &a.2,
            origine: &a.3,
            superviseur: None,
            cible: Some(but.nom),
            defenseur: Some(&i.2),
            dans_s: (rencontre - maintenant_ms().div_euclid(1000)).clamp(-82_800, 0) as f64,
        };
        crate::superviseurs::annoncer(connexion, &nouvelle).await?;
    }
    if let Some(visee) = but.base.filter(|b| *b != i.0) {
        if let Some(base) = etats.get_mut(&visee) {
            moteur::interceptions::prevenir(base, &combat);
        }
    }
    interception_finie(connexion, interception).await
}

/// Une interception en attente : son numéro, la base et la flotte qui la mènent, l'heure de la rencontre, et si le radar de
/// bord du pillard l'a signalée.
pub(crate) type Pendante = (i64, Uuid, i32, i64, bool);

/// Le pillard a fait demi-tour (D693, D43) : il sème les poursuivants qui n'arrivent au point de rencontre qu'après son
/// retour. `proie` : la clé de sa route (négative : une attaque sur l'État) et le nom de sa base.
pub(crate) async fn semer(
    connexion: &mut sqlx::PgConnection,
    pendantes: &[Pendante],
    (cle, pillard): (i64, &str),
    (arrivee, maintenant): (i64, i64),
    etats: &mut HashMap<Uuid, EtatBase>,
    changees: &mut Vec<Uuid>,
) -> Resultat<()> {
    for &(interception, intercepteur, fl, rencontre, _) in pendantes {
        if rencontre <= arrivee {
            continue;
        }
        let fl = usize::try_from(fl).unwrap_or(usize::MAX);
        if let Some(base) = etats.get_mut(&intercepteur) {
            let suivie = base
                .flottes
                .get(fl)
                .and_then(|f| f.poursuite.as_ref())
                .is_some_and(|p| p.raid == cle);
            if suivie {
                let instant = base.calcule_le.max(arrivee.min(maintenant));
                moteur::interceptions::semee(base, fl, pillard, instant);
                if !changees.contains(&intercepteur) {
                    changees.push(intercepteur);
                }
            }
        }
        interception_finie(&mut *connexion, interception).await?;
    }
    Ok(())
}

/// Le radar de bord du pillard le prévient des poursuites à venir (D43, D692), une fois chacune.
pub(crate) async fn signaler(
    connexion: &mut sqlx::PgConnection,
    pendantes: &[Pendante],
    lignes: &[LigneBase],
    (cle, attaquant, n): (i64, Uuid, usize),
    maintenant: i64,
    etats: &mut HashMap<Uuid, EtatBase>,
    changees: &mut Vec<Uuid>,
) -> Resultat<()> {
    for &(interception, intercepteur, fl, rencontre, signale) in pendantes {
        if signale || rencontre <= maintenant {
            continue;
        }
        let fl = usize::try_from(fl).unwrap_or(usize::MAX);
        let embuscade = etats
            .get(&intercepteur)
            .and_then(|e| e.flottes.get(fl))
            .and_then(|f| f.poursuite.as_ref())
            .is_some_and(|p| p.raid == cle && p.embuscade);
        let nom = lignes
            .iter()
            .find(|l| l.0 == intercepteur)
            .map(|l| l.2.clone())
            .unwrap_or_default();
        let alerte = etats.get_mut(&attaquant).is_some_and(|base| {
            moteur::interceptions::alerter(base, n, &nom, (rencontre, embuscade), maintenant)
        });
        if alerte && !changees.contains(&attaquant) {
            changees.push(attaquant);
        }
        sqlx::query("update interceptions set signale = true where id = $1")
            .bind(interception)
            .execute(&mut *connexion)
            .await?;
    }
    Ok(())
}

/// La proie est arrivée : les poursuites qui n'ont pas eu lieu à temps s'arrêtent là où en sont leurs flottes.
pub(crate) fn lacher(
    pendantes: &[Pendante],
    cle: i64,
    etats: &mut HashMap<Uuid, EtatBase>,
    changees: &mut Vec<Uuid>,
) {
    for &(_, intercepteur, fl, _, _) in pendantes {
        let fl = usize::try_from(fl).unwrap_or(usize::MAX);
        if let Some(f) = etats
            .get_mut(&intercepteur)
            .and_then(|e| e.flottes.get_mut(fl))
            .filter(|f| f.poursuite.as_ref().is_some_and(|p| p.raid == cle))
        {
            f.poursuite = None;
            if !changees.contains(&intercepteur) {
                changees.push(intercepteur);
            }
        }
    }
}

/// Joue les interceptions dues d'un raid (D688), puis le raid s'il est arrivé (à l'heure de
/// l'assaillant).
async fn resoudre_un(etat: &Etat, id: i64) -> Resultat<()> {
    let r = regles();
    let mut transaction = etat.base.begin().await?;
    let raid: Option<(Uuid, i32, Uuid, i64, i64, bool)> = sqlx::query_as(
        "select attaquant, flotte, cible, depart, arrivee, resolu from raids where id = $1 for update",
    )
    .bind(id)
    .fetch_optional(&mut *transaction)
    .await?;
    let Some((attaquant, flotte, cible, depart, arrivee, false)) = raid else {
        return Ok(());
    };
    let pendantes: Vec<Pendante> = sqlx::query_as(
        "select id, intercepteur, flotte, rencontre, signale from interceptions \
         where raid = $1 and not resolu order by rencontre, id for update",
    )
    .bind(id)
    .fetch_all(&mut *transaction)
    .await?;
    let couvreurs: Vec<(Uuid, i32)> = sqlx::query_as(
        "select couvreur, flotte from couvertures where cible = $1 order by couvreur, flotte",
    )
    .bind(cible)
    .fetch_all(&mut *transaction)
    .await?;
    let mut ids = vec![attaquant, cible];
    ids.extend(pendantes.iter().map(|p| p.1));
    ids.extend(couvreurs.iter().map(|k| k.0));
    ids.sort_unstable();
    ids.dedup();
    let lignes: Vec<LigneBase> = sqlx::query_as(
        "select id, compte_id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
         from bases where id = any($1) order by id for update",
    )
    .bind(&ids)
    .fetch_all(&mut *transaction)
    .await?;
    let (Some(a), Some(c)) = (
        lignes.iter().find(|l| l.0 == attaquant),
        lignes.iter().find(|l| l.0 == cible),
    ) else {
        return Ok(());
    };
    let horloge = Horloge {
        decalage_s: a.5,
        vitesse: a.6,
        vitesse_depuis: a.7,
    };
    let maintenant = horloge.heure(maintenant_ms());
    let n = usize::try_from(flotte).unwrap_or(usize::MAX);
    let mut etats: HashMap<Uuid, EtatBase> = HashMap::new();
    for l in &lignes {
        etats.insert(l.0, lire_etat(&l.4)?);
    }
    let mut changees: Vec<Uuid> = Vec::new();
    // Le pillard a fait demi-tour (D693, D43) : il sème les poursuivants qui n'arrivent au point de
    // rencontre qu'après son retour à l'escale (`arrivee` est alors l'heure de ce retour).
    semer(
        &mut transaction,
        &pendantes,
        (id, &a.2),
        (arrivee, maintenant),
        &mut etats,
        &mut changees,
    )
    .await?;
    let but = But {
        id: cible.to_string(),
        depart: Some(depart),
        nom: &c.2,
        base: Some(cible),
    };
    // Les interceptions dont l'heure est venue, dans l'ordre des rencontres (D688).
    for &(interception, intercepteur, fl, rencontre, _) in &pendantes {
        if rencontre > maintenant.min(arrivee) {
            break;
        }
        let Some(i) = lignes.iter().find(|l| l.0 == intercepteur) else {
            continue;
        };
        let fl = usize::try_from(fl).unwrap_or(usize::MAX);
        jouer_interception(
            &mut transaction,
            interception,
            id,
            (a, i),
            &but,
            &mut etats,
            n,
            fl,
            rencontre,
        )
        .await?;
        for b in [intercepteur, attaquant, cible] {
            if !changees.contains(&b) {
                changees.push(b);
            }
        }
    }
    if maintenant < arrivee {
        signaler(
            &mut transaction,
            &pendantes,
            &lignes,
            (id, attaquant, n),
            maintenant,
            &mut etats,
            &mut changees,
        )
        .await?;
        sauver(&mut transaction, &etats, &changees).await?;
        transaction.commit().await?;
        return Ok(());
    }
    // Le raid arrive (ou n'a plus lieu) : les poursuites qui n'ont pas eu lieu à temps s'arrêtent là
    // où en sont leurs flottes.
    lacher(&pendantes, id, &mut etats, &mut changees);
    sqlx::query("update interceptions set resolu = true where raid = $1")
        .bind(id)
        .execute(&mut *transaction)
        .await?;
    let (Some(mut base_a), Some(mut base_c)) = (etats.remove(&attaquant), etats.remove(&cible))
    else {
        return Ok(());
    };
    changees.retain(|b| *b != attaquant && *b != cible);
    if base_a.calcule_le < arrivee {
        moteur::temps::avancer_avec(base_a.donnees(), &mut base_a, arrivee);
    }
    if base_c.calcule_le < arrivee {
        moteur::temps::avancer_avec(base_c.donnees(), &mut base_c, arrivee);
    }
    // La flotte n'est plus en route vers cette base (rentrée, tombée, interceptée) : le raid n'a
    // pas lieu.
    let en_route = base_a
        .flottes
        .get(n)
        .and_then(|f| f.saut.as_ref())
        .and_then(|s| s.raid.as_ref())
        .is_some_and(|raid| raid.base == cible.to_string() && raid.depart == depart);
    // Après un demi-tour (D693), la flotte est de retour à son escale : pas de raid.
    let rentree = en_route
        && base_a
            .flottes
            .get(n)
            .and_then(|f| f.saut.as_ref())
            .and_then(|s| s.raid.as_ref())
            .is_some_and(|raid| raid.demi_tour.is_some());
    if rentree {
        moteur::raids::rentrer(&mut base_a, n);
    }
    if !en_route || rentree {
        enregistrer(&mut transaction, a.0, &base_a).await?;
        enregistrer(&mut transaction, c.0, &base_c).await?;
        sauver(&mut transaction, &etats, &changees).await?;
        fini(&mut transaction, id).await?;
        transaction.commit().await?;
        return Ok(());
    }
    // D1830 : un éclaireur ne se bat pas : son maître garde ce qu'il a vu, et il rentre par le même chemin.
    let eclaireur = base_a
        .flottes
        .get(n)
        .and_then(|f| f.saut.as_ref())
        .and_then(|s| Some((s.ville.clone(), s.raid.clone()?)))
        .filter(|(_, raid)| raid.eclaireur);
    if let Some((ville, raid)) = eclaireur {
        let renforts =
            crate::metiers::vehicules_en_renfort(&mut transaction, cible, arrivee).await?;
        let ici = donnees_de(&c.3);
        // La colonie ne le sait que si elle l'a vu venir.
        let depuis = ici.carte.villes.get(&ville).copied().unwrap_or(raid.point);
        if moteur::raids::vu_par_ma_colonie(ici, &base_c, depuis, &raid, arrivee) {
            let observee = moteur::journal::Evenement::Observee { par: a.2.clone() };
            moteur::journal::noter(&mut base_c, arrivee, observee);
        }
        let vu = moteur::reconnaissances::observer(ici, &base_c, &c.2, renforts, arrivee);
        let d = base_a.donnees();
        let retour = moteur::reconnaissances::arriver(d, &mut base_a, n, vu, arrivee);
        sqlx::query("update raids set arrivee = $2, resolu = $3 where id = $1")
            .bind(id)
            .bind(retour.unwrap_or(arrivee))
            .bind(retour.is_none())
            .execute(&mut *transaction)
            .await?;
        enregistrer(&mut transaction, a.0, &base_a).await?;
        enregistrer(&mut transaction, c.0, &base_c).await?;
        sauver(&mut transaction, &etats, &changees).await?;
        transaction.commit().await?;
        return Ok(());
    }
    let train: Option<(i64, f64, f64, Option<i64>)> = sqlx::query_as(
        "select debut, plafond_kg, pille_kg, securisee_jusqu from trains \
         where cible = $1 and debut <= $2 order by debut desc limit 1 for update",
    )
    .bind(cible)
    .bind(arrivee)
    .fetch_optional(&mut *transaction)
    .await?;
    if train.is_some_and(|t| t.3.is_some_and(|fin| fin > arrivee)) {
        // Les forces de sécurité ont sécurisé la base : D980, elles mettent la flotte à 0 % ; elle rentre.
        moteur::raids::repousser(&mut base_a, n, arrivee);
        enregistrer(&mut transaction, a.0, &base_a).await?;
        enregistrer(&mut transaction, c.0, &base_c).await?;
        sauver(&mut transaction, &etats, &changees).await?;
        fini(&mut transaction, id).await?;
        transaction.commit().await?;
        return Ok(());
    }
    let ici = donnees_de(&c.3);
    let (debut, plafond, deja) = match train {
        Some((debut, plafond, deja, _)) if arrivee <= debut + r.fenetre_s => (debut, plafond, deja),
        _ => {
            // Un nouveau train : le pillage de tout le raid est plafonné (D35).
            let plafond =
                moteur::raids::minerai_stocke_kg(ici, &base_c) * r.plafond_pillage_pct / 100.0;
            sqlx::query(
                "insert into trains (cible, debut, plafond_kg) values ($1, $2, $3) \
                 on conflict (cible, debut) do nothing",
            )
            .bind(cible)
            .bind(arrivee)
            .bind(plafond)
            .execute(&mut *transaction)
            .await?;
            (arrivee, plafond, 0.0)
        }
    };
    // Les flottes en couverture chez la cible la défendent (D689) ; les lignes de celles qui sont
    // parties ailleurs s'effacent.
    let mut postes: Vec<(Uuid, usize, String)> = Vec::new();
    let mut renforts: Vec<(String, usize, moteur::flottes::Flotte)> = Vec::new();
    for &(couvreur, fl) in &couvreurs {
        let fl_n = usize::try_from(fl).unwrap_or(usize::MAX);
        let nom = lignes.iter().find(|l| l.0 == couvreur).map(|l| l.2.clone());
        let Some((base, nom)) = etats.get_mut(&couvreur).zip(nom) else {
            continue;
        };
        if base.calcule_le < arrivee {
            moteur::temps::avancer_avec(base.donnees(), base, arrivee);
        }
        let flotte = base.flottes.get(fl_n);
        let la = cible.to_string();
        if !flotte.is_some_and(|f| f.couverture.as_ref().is_some_and(|k| k.base == la)) {
            sqlx::query("delete from couvertures where couvreur = $1 and flotte = $2")
                .bind(couvreur)
                .bind(fl)
                .execute(&mut *transaction)
                .await?;
            continue;
        }
        if let Some(f) = flotte.filter(|f| moteur::couvertures::en_poste(ici, f, &la)) {
            renforts.push((nom.clone(), fl_n, f.clone()));
            postes.push((couvreur, fl_n, nom));
        }
    }
    let avec: Vec<(String, usize, &moteur::flottes::Flotte)> = renforts
        .iter()
        .map(|(nom, f, flotte)| (nom.clone(), *f, flotte))
        .collect();
    let mut combat = moteur::raids::jouer_avec(
        ici,
        &base_a.flottes[n],
        n,
        &base_c,
        plafond - deja,
        arrivee,
        &avec,
        base_a
            .fiche_ligue(base_a.donnees())
            .map_or(0.0, |l| l.butin_pct),
        // D1802 : un Raider charge l'exotique d'abord.
        ici.metiers.raider.exotique_d_abord
            && moteur::metiers::est(&base_a, moteur::types::Ligue::Raider),
    );
    let Some(issue) = combat.raid.as_mut() else {
        return Ok(());
    };
    issue.attaquant.clone_from(&a.2);
    issue.cible.clone_from(&c.2);
    let kg = moteur::raids::kg_pille(ici, &issue.pille);
    let touche = issue.base_apres_pct < issue.base_avant_pct - 1e-9 || kg > 0.0;
    // La monnaie de sa pièce (D673) : la cible était un pillard recherché par la planète de
    // l'assaillant ; une part de la prime lui revient, et l'avis est levé.
    if touche && !combat.flotte_detruite {
        let primes: Vec<(i64, f64, i64)> = sqlx::query_as(
            "select id, prime_tx, pose from primes \
             where pillard = $1 and planete = $2 and not payee for update",
        )
        .bind(c.1)
        .bind(&a.3)
        .fetch_all(&mut *transaction)
        .await?;
        let total: f64 = primes
            .iter()
            .map(|&(_, p, pose)| moteur::raids::prime_restante(r, p, pose, arrivee))
            .sum::<f64>()
            * r.prime_raid_pct
            / 100.0;
        if total >= 1.0 {
            issue.prime_tx = total.round() as i64;
            let ids: Vec<i64> = primes.iter().map(|p| p.0).collect();
            sqlx::query("update primes set payee = true where id = any($1)")
                .bind(&ids)
                .execute(&mut *transaction)
                .await?;
        }
    }
    let tombee = issue.tombee;
    moteur::raids::subir(ici, &mut base_c, &combat);
    // D1135 : chargé de son pillage, le pillard rentre à son escale ; ce retour est un raid de plus, interceptable.
    let escale = base_a
        .flottes
        .get(n)
        .and_then(|f| f.saut.as_ref())
        .and_then(|s| ici.carte.villes.get(&s.ville).copied());
    // D1832 : ce qu'il devra réparer, avant que sa flotte ne garde les dégâts.
    let part = base_a.flottes.get(n).map_or(0.0, |f| {
        moteur::metiers::part_a_reparer(base_a.donnees(), f, &combat)
    });
    moteur::raids::mener(base_a.donnees(), &mut base_a, n, &combat, escale);
    let retour = base_a
        .flottes
        .get(n)
        .and_then(|f| f.saut.as_ref())
        .and_then(|s| s.raid.as_ref())
        .filter(|r| r.charge)
        .map(|r| (r.depart, r.fin()));
    if let Some((depart_retour, fin_retour)) = retour {
        sqlx::query(
            "insert into raids (attaquant, flotte, cible, depart, arrivee, retour) values ($1, $2, $3, $4, $5, true)",
        )
        .bind(attaquant)
        .bind(flotte)
        .bind(cible)
        .bind(depart_retour)
        .bind(fin_retour)
        .execute(&mut *transaction)
        .await?;
    }
    // L'Effort de Guerre (D699) : un raid réussi prend un drapeau ; une flotte à 0 % perd les siens.
    if combat.flotte_detruite {
        crate::effort::rendre(&mut transaction, a.0, n).await?;
    } else if touche {
        crate::effort::prendre(
            &mut transaction,
            (a.0, &a.2, &a.3, &mut base_a),
            (c.0, &c.2, &c.3, &mut base_c),
            n,
            arrivee,
        )
        .await?;
    }
    if let Some(issue) = &combat.raid {
        for (couvreur, fl, nom) in &postes {
            let rang = issue
                .renforts
                .iter()
                .position(|r| &r.base == nom && r.flotte == *fl);
            if let (Some(rang), Some(base)) = (rang, etats.get_mut(couvreur)) {
                moteur::couvertures::defendre(ici, base, *fl, &combat, rang, part);
                if !changees.contains(couvreur) {
                    changees.push(*couvreur);
                }
            }
        }
    }
    sqlx::query(
        "update trains set pille_kg = pille_kg + $3, \
         securisee_jusqu = case when $4 then $2 + $5 else securisee_jusqu end \
         where cible = $1 and debut = $2",
    )
    .bind(cible)
    .bind(debut)
    .bind(kg)
    .bind(tombee)
    .bind(r.fenetre_s + r.securisee_s)
    .execute(&mut *transaction)
    .await?;
    if touche {
        // Une prime sur la tête du pillard, chez la planète qu'il a raidée (D673).
        sqlx::query(
            "insert into primes (pillard, planete, prime_tx, pose) values ($1, $2, $3, $4)",
        )
        .bind(a.1)
        .bind(&c.3)
        .bind(moteur::raids::prime(r, kg))
        .bind(arrivee)
        .execute(&mut *transaction)
        .await?;
    }
    // D826 : PNN annonce le raid à toute la planète visée, une fois qu'il a eu lieu (à l'heure de
    // l'arrivée, même s'il est joué plus tard).
    let depuis_arrivee_s =
        (maintenant - arrivee).max(0) as f64 / f64::from(horloge.vitesse().max(1));
    crate::superviseurs::annoncer(
        &mut transaction,
        &crate::superviseurs::Nouvelle {
            planete: &c.3,
            genre: "raid",
            pillard: &a.2,
            origine: &a.3,
            superviseur: None,
            cible: Some(&c.2),
            defenseur: None,
            dans_s: -depuis_arrivee_s,
        },
    )
    .await?;
    sqlx::query("update raids set resolu = true, pille_kg = $2, tombee = $3 where id = $1")
        .bind(id)
        .bind(kg)
        .bind(tombee)
        .execute(&mut *transaction)
        .await?;
    // D1748 : La clé sous le pot, trois pillages de la même colonie (celui-ci compris).
    if kg > 0.0 && !base_a.hauts_faits.iter().any(|h| h.id == "cle_sous_le_pot") {
        let pillages: i64 = sqlx::query_scalar(
            "select count(*) from raids where attaquant = $1 and cible = $2 and resolu and pille_kg > 0",
        )
        .bind(attaquant)
        .bind(cible)
        .fetch_one(&mut *transaction)
        .await?;
        if pillages >= 3 {
            moteur::capitale::accorder(base_a.donnees(), &mut base_a, "cle_sous_le_pot", arrivee);
        }
    }
    // D1749 : Le faux ami, un cadeau offert puis un raid ; Réponse courte, il l'a raidé il y a moins d'un jour.
    if base_c.cadeaux.iter().any(|x| x.de == a.2) {
        moteur::capitale::accorder(base_a.donnees(), &mut base_a, "faux_ami", arrivee);
    }
    if !base_a.hauts_faits.iter().any(|h| h.id == "reponse_courte") {
        let raide: bool = sqlx::query_scalar(
            "select exists(select 1 from raids where attaquant = $2 and cible = $1 and resolu and not retour \
             and (pille_kg > 0 or tombee) and arrivee between $3 - 86400 and $3)",
        )
        .bind(attaquant)
        .bind(cible)
        .bind(arrivee)
        .fetch_one(&mut *transaction)
        .await?;
        if raide {
            moteur::capitale::accorder(base_a.donnees(), &mut base_a, "reponse_courte", arrivee);
        }
    }
    enregistrer(&mut transaction, a.0, &base_a).await?;
    enregistrer(&mut transaction, c.0, &base_c).await?;
    sauver(&mut transaction, &etats, &changees).await?;
    transaction.commit().await?;
    Ok(())
}

/// Un pillard en route vers une base de la planète du joueur (D688), repéré par les radars.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct Menace {
    /// Le raid (pour l'intercepter) ; négatif, une attaque sur une structure de l'État (D1827).
    #[ts(type = "number")]
    pub id: i64,
    /// La base du pillard et sa planète.
    pub pillard: String,
    pub planete: String,
    /// La base visée ; vrai si c'est celle du joueur.
    pub cible: String,
    pub mienne: bool,
    /// D1827 : c'est une structure de l'État qu'il vise : son identifiant (`bastion:3`, `superviseur:1`, `infra:<id>`…).
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub structure: Option<String>,
    /// D'où il part (sa Métropole d'escale) et où il va.
    #[ts(type = "[number, number]")]
    pub depuis: [f64; 2],
    #[ts(type = "[number, number]")]
    pub point: [f64; 2],
    /// D1803 : les points de sa route, s'il ne vient pas tout droit.
    #[ts(type = "Array<[number, number]>")]
    pub detour: Vec<[f64; 2]>,
    #[ts(type = "number")]
    pub depart: i64,
    #[ts(type = "number")]
    pub arrivee: i64,
    /// L'instant où il a fait demi-tour (D693) : il rentre à son escale, au même pas.
    #[ts(optional, type = "number")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub demi_tour: Option<i64>,
    /// D1135 : il rentre chargé de son raid : on peut encore l'intercepter.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<bool>", optional)]
    pub charge: bool,
    /// Le nombre de véhicules du pillard.
    pub vehicules: usize,
    /// La prime qui reste sur sa tête chez nous (D673), en TX : l'intercepter la rapporte toute.
    pub prime_tx: f64,
    /// Les flottes du joueur parties lui couper la route.
    pub poursuivants: Vec<usize>,
    /// D851 : la flotte du joueur qui l'a vu passer dans son rayon de détection.
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vu_par: Option<usize>,
    /// D1189 : le radar du Périmètre de ma colonie l'a repéré.
    pub vu_radar: bool,
    /// D1812 : une plateforme de surveillance d'un Support de la planète l'a vu passer.
    pub vu_plateforme: bool,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct Menaces {
    pub menaces: Vec<Menace>,
    /// D1844 : les salves de missiles en vol que ce colon voit.
    pub missiles: Vec<crate::tirs::MissilesVus>,
}

/// Un pillard à intercepter : sa flotte, sa base, l'identifiant de sa cible sur sa route, le nom de cette cible, la planète,
/// l'heure de son départ (un raid) et celle de son arrivée.
pub(crate) type AIntercepter = (i32, Uuid, String, String, String, Option<i64>, i64);

/// Le pillard `raid`, encore en route, verrouillé ; une clé négative, une attaque sur une structure de l'État (D1827).
pub(crate) async fn proie(
    connexion: &mut sqlx::PgConnection,
    raid: i64,
) -> Resultat<Option<AIntercepter>> {
    if raid < 0 {
        return crate::attaques::a_intercepter(connexion, -raid).await;
    }
    Ok(sqlx::query_as(
        "select r.flotte, r.attaquant, r.cible::text, c.nom, c.planete, r.depart, r.arrivee \
         from raids r join bases c on c.id = r.cible where r.id = $1 and not r.resolu for update of r",
    )
    .bind(raid)
    .fetch_optional(connexion)
    .await?)
}

/// Envoyer une flotte couper la route d'un pillard (D688).
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeInterception {
    #[ts(type = "number")]
    pub raid: i64,
    pub flotte: usize,
}

/// Le raid en route de la flotte `n` du pillard, et sa Métropole d'escale.
pub(crate) fn raid_en_route(
    pillard: &EtatBase,
    n: usize,
    cible: &str,
    depart: Option<i64>,
) -> Option<(moteur::raids::RaidEnRoute, String, usize)> {
    let flotte = pillard.flottes.get(n)?;
    let saut = flotte.saut.as_ref()?;
    let raid = saut
        .raid
        .as_ref()
        .filter(|r| r.base == cible && depart.is_none_or(|t| t == r.depart))?;
    Some((raid.clone(), saut.ville.clone(), flotte.vaisseaux.len()))
}

/// D826, D326, D844 : le pillard est-il sur le sonar de la planète `d` à cet instant ? Il faut qu'un
/// Superviseur l'ait repéré (une chance, tirée une fois par Superviseur qui l'a eu en vue sur sa route, D844) et
/// qu'un Superviseur en service l'ait en vue maintenant (dans son rayon, sans montagne entre eux) ; jamais
/// pendant un Blackout (D811). `graine` : l'identifiant du raid, pour que les tirages ne changent pas ;
/// `forcee` : la chance de repérage d'essai (`REPERAGE_PCT`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn sur_le_sonar(
    forcee: Option<f64>,
    radar: &ReglesSuperviseurs,
    d: &moteur::donnees::Donnees,
    depuis: moteur::donnees::Point,
    raid: &moteur::raids::RaidEnRoute,
    vole: bool,
    graine: i64,
    instant: i64,
    etats: &[moteur::superviseurs::EtatSuperviseur],
) -> bool {
    // Une chance de repérage forcée (essais, tests) passe outre le Blackout : sans ça, un test échoue pendant les 4 h d'un
    // Blackout tiré au hasard (12 % des jours).
    if forcee.is_none() && moteur::reseaux::blackout(d, instant).is_some() {
        return false;
    }
    // D936 : chaque Superviseur repère avec le Radar de sa région, sauf chance forcée (essais).
    let mut r = radar.clone();
    if let Some(pct) = forcee {
        r.reperage_pct = pct;
        r.reperage_par_rang.clear();
        r.pleine_vue_u = 0.0;
    }
    // D1841 : le temps qu'il fait la cache peut-être.
    let couverts = if forcee.is_none() {
        moteur::dangers::couverts(d, raid.depart, instant)
    } else {
        Vec::new()
    };
    let r = &r;
    let ou = raid.position(depuis, instant);
    if !moteur::superviseurs::detecte(d, r, ou, vole, instant, etats, &couverts) {
        return false;
    }
    let longueur = moteur::trajets::longueur(&raid.chemin(depuis)).max(10.0);
    let pas_s = ((raid.arrivee - raid.depart) as f64 * 10.0 / longueur).ceil() as i64;
    let fin = instant.min(raid.fin());
    let ou = |t: i64| raid.position(depuis, t);
    moteur::superviseurs::reperage(
        d,
        r,
        raid.depart,
        fin,
        pas_s,
        vole,
        graine,
        etats,
        &couverts,
        ou,
    )
    .is_some()
}

/// `GET /api/menaces` — les pillards en route vers une base de la planète du joueur (D688).
pub async fn menaces(State(etat): State<Etat>, connecte: Connecte) -> Resultat<Json<Menaces>> {
    Ok(Json(Menaces {
        menaces: menaces_de(&etat, connecte.compte_id).await?,
        missiles: crate::tirs::vus(&etat, connecte.compte_id).await?,
    }))
}

/// Un pillard en route : un raid, ou une attaque sur une structure de l'État (D1827 : `id` négatif, `structure` sa cible).
#[derive(sqlx::FromRow)]
pub(crate) struct LigneProie {
    pub id: i64,
    /// Sa base, sa planète, son état et la flotte qu'il mène.
    pub nom: String,
    pub planete: String,
    pub etat: String,
    pub flotte: i32,
    pub compte_id: Uuid,
    /// L'identifiant de sa cible sur sa route, son nom, et si c'est ma base.
    pub cible: String,
    #[sqlx(rename = "nom_cible")]
    pub nom_cible: String,
    pub mienne: bool,
    /// La planète où il est, l'heure de son départ (un raid), et celle de son arrivée.
    pub ici: String,
    pub depart: Option<i64>,
    pub structure: Option<String>,
    pub arrivee: i64,
}

/// Les pillards en route que ce compte voit (D1444 : aussi pour ses alertes).
pub(crate) async fn menaces_de(etat: &Etat, compte_id: Uuid) -> Resultat<Vec<Menace>> {
    let r = regles();
    let instant = maintenant_ms().div_euclid(1000);
    let lignes: Vec<LigneProie> = sqlx::query_as(
        "select r.id, a.nom, a.planete, a.etat::text, r.flotte, r.cible::text, c.nom as nom_cible, c.compte_id = $1 as mienne, \
         a.compte_id, c.planete as ici, r.depart, null::text as structure, r.arrivee \
         from raids r join bases a on a.id = r.attaquant join bases c on c.id = r.cible \
         where not r.resolu and r.arrivee > $2 \
           and c.planete = (select planete from bases where compte_id = $1) \
         order by r.arrivee",
    )
    .bind(compte_id)
    .bind(instant)
    .fetch_all(&etat.base)
    .await?;
    let mut connexion = etat.base.acquire().await?;
    // D1827 : et les attaques en route vers une structure de l'État de ma planète.
    let ma_colonie = crate::etats_lus::du_joueur(&mut connexion, compte_id).await?;
    let ma_planete = ma_colonie.as_ref().map(|c| c.planete.as_str());
    let mut lignes = lignes;
    if let Some(p) = ma_planete {
        lignes.extend(crate::attaques::en_route(&mut connexion, p).await?);
        lignes.sort_by_key(|l| l.arrivee);
    }
    // D851 : mes flottes voient aussi les pillards qui passent près d'elles.
    let moi = ma_colonie.as_ref().map(|c| &c.etat);
    let mut menaces = Vec::new();
    // D826 : le sonar des Superviseurs, lu une fois pour la planète du joueur.
    let mut sonar: Option<Vec<moteur::superviseurs::EtatSuperviseur>> = None;
    let mut radar: Option<ReglesSuperviseurs> = None;
    let mut plateformes: Option<Vec<moteur::metiers::Plateforme>> = None;
    for LigneProie {
        id,
        nom: pillard,
        planete,
        etat: texte,
        flotte,
        cible,
        nom_cible,
        mienne,
        compte_id: compte,
        ici,
        depart,
        structure,
        ..
    } in lignes
    {
        let Ok(base) = lire_etat(&texte) else {
            continue;
        };
        let n = usize::try_from(flotte).unwrap_or(usize::MAX);
        let Some((raid, ville, vehicules)) = raid_en_route(&base, n, &cible, depart) else {
            continue;
        };
        let d = donnees_de(&ici);
        let depuis = d.carte.villes.get(&ville).copied().unwrap_or(raid.point);
        let primes: Vec<(f64, i64)> = sqlx::query_as(
            "select prime_tx, pose from primes where pillard = $1 and planete = $2 and not payee",
        )
        .bind(compte)
        .bind(&ici)
        .fetch_all(&mut *connexion)
        .await?;
        let prime_tx = primes
            .iter()
            .map(|&(p, pose)| moteur::raids::prime_restante(r, p, pose, instant))
            .sum::<f64>()
            * r.prime_interception_pct
            / 100.0;
        let poursuivants: Vec<i32> = sqlx::query_scalar(
            "select i.flotte from interceptions i join bases b on b.id = i.intercepteur \
             where coalesce(i.raid, -i.sabotage) = $1 and not i.resolu and b.compte_id = $2 order by i.flotte",
        )
        .bind(id)
        .bind(compte_id)
        .fetch_all(&mut *connexion)
        .await?;
        // D826, D326, D844 : le sonar ne montre le pillard que repéré, et en vue d'un Superviseur en service ;
        // pendant un Blackout (D811), les radars sont aveugles. D851 : une de mes flottes qui l'a eu dans son rayon
        // de détection le voit aussi. Celui que mes flottes poursuivent déjà reste suivi.
        let vu_par = moi
            .as_ref()
            .and_then(|m| moteur::raids::vu_par_mes_flottes(d, m, depuis, &raid, instant));
        // D1189 : ou le radar du Périmètre de ma colonie.
        let vu_radar = moi
            .as_ref()
            .is_some_and(|m| moteur::raids::vu_par_ma_colonie(d, m, depuis, &raid, instant));
        // D1812 : ou une plateforme de surveillance d'un Support de la planète, pour tous ses colons.
        if plateformes.is_none() {
            plateformes = Some(crate::metiers::plateformes(&mut connexion, &ici).await?);
        }
        let vu_plateforme = moteur::raids::vu_par_plateforme(
            d,
            plateformes.as_deref().unwrap_or_default(),
            depuis,
            &raid,
            instant,
        );
        if poursuivants.is_empty() && vu_par.is_none() && !vu_radar && !vu_plateforme {
            if sonar.is_none() {
                sonar = Some(crate::superviseurs::etats(&mut connexion, &ici, instant).await?);
                radar = Some(crate::superviseurs::regles_radar(&mut connexion, &ici).await?);
            }
            let etats = sonar.as_deref().unwrap_or_default();
            let vole = base.flottes.get(n).is_some_and(|f| f.vole(d));
            if !sur_le_sonar(
                etat.config.reperage_pct,
                radar.as_ref().unwrap_or(crate::superviseurs::regles()),
                d,
                depuis,
                &raid,
                vole,
                id,
                instant,
                etats,
            ) {
                continue;
            }
        }
        menaces.push(Menace {
            id,
            pillard,
            planete,
            cible: nom_cible,
            mienne,
            structure,
            depuis,
            point: raid.point,
            detour: raid.detour.clone(),
            depart: raid.depart,
            arrivee: raid.arrivee,
            demi_tour: raid.demi_tour,
            charge: raid.charge,
            vehicules,
            prime_tx,
            poursuivants: poursuivants
                .into_iter()
                .filter_map(|f| usize::try_from(f).ok())
                .collect(),
            vu_par,
            vu_radar,
            vu_plateforme,
        });
    }
    Ok(menaces)
}

/// Un raid en route, vu d'une embuscade (D691).
pub(crate) struct Proie<'a> {
    /// Le raid ; négatif, une attaque sur une structure de l'État (D1827).
    pub raid: i64,
    pub pillard: &'a str,
    pub planete: &'a str,
    pub cible: &'a str,
    pub depuis: moteur::donnees::Point,
    pub route: &'a moteur::raids::RaidEnRoute,
}

/// La flotte `fl` de la base `guetteur` est-elle en embuscade sur la route de ce raid ? Si oui, elle
/// l'attend au point de l'embuscade : une interception (D688) à l'heure où il passe. Une ligne dont la
/// flotte n'est plus en embuscade s'efface. Rend vrai si l'embuscade est tendue.
async fn tendre(
    connexion: &mut sqlx::PgConnection,
    guetteur: Uuid,
    etat_g: &mut EtatBase,
    fl: i32,
    proie: &Proie<'_>,
    instant: i64,
) -> Resultat<bool> {
    let n = usize::try_from(fl).unwrap_or(usize::MAX);
    let Some(flotte) = etat_g.flottes.get(n) else {
        return Ok(false);
    };
    if flotte.embuscade.is_none() {
        sqlx::query("delete from embuscades where base = $1 and flotte = $2")
            .bind(guetteur)
            .bind(fl)
            .execute(&mut *connexion)
            .await?;
        return Ok(false);
    }
    let d = etat_g.donnees();
    if moteur::combat::combattants(d, flotte).is_empty() {
        return Ok(false);
    }
    let Some((point, rencontre)) =
        moteur::interceptions::guet(d, flotte, proie.depuis, proie.route, instant)
    else {
        return Ok(false);
    };
    etat_g.flottes[n].poursuite = Some(moteur::interceptions::Poursuite {
        raid: proie.raid,
        pillard: proie.pillard.to_string(),
        planete: proie.planete.to_string(),
        cible: proie.cible.to_string(),
        point,
        rencontre,
        embuscade: true,
    });
    sqlx::query("update interceptions set resolu = true where intercepteur = $1 and flotte = $2 and not resolu")
        .bind(guetteur)
        .bind(fl)
        .execute(&mut *connexion)
        .await?;
    inscrire_interception(connexion, proie.raid, (guetteur, fl), rencontre).await?;
    Ok(true)
}

/// Une interception de plus, contre un raid ou (clé négative, D1827) une attaque sur une structure de l'État.
async fn inscrire_interception(
    connexion: &mut sqlx::PgConnection,
    cle: i64,
    (intercepteur, flotte): (Uuid, i32),
    rencontre: i64,
) -> Resultat<()> {
    sqlx::query(
        "insert into interceptions (raid, sabotage, intercepteur, flotte, rencontre) values ($1, $2, $3, $4, $5)",
    )
    .bind((cle >= 0).then_some(cle))
    .bind((cle < 0).then_some(-cle))
    .bind(intercepteur)
    .bind(flotte)
    .bind(rencontre)
    .execute(connexion)
    .await?;
    Ok(())
}

/// Envoyer une flotte armée en embuscade sur un point de sa planète (D691).
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeEmbuscade {
    pub flotte: usize,
    pub x: f64,
    pub y: f64,
}

/// `POST /api/embusquer` — une flotte armée part attendre en posture d'attaque (D691, D52) : elle
/// engagera le premier pillard dont la route passe à portée, raids déjà partis compris.
pub async fn embusquer(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeEmbuscade>,
) -> Resultat<Json<ReponseBase>> {
    let cle = format!("embusquer:{}", connecte.compte_id);
    if !etat.limites.autoriser(&cle, 30, Duration::from_secs(60)) {
        return Err(ErreurApi::TropDeDemandes);
    }
    resoudre(&etat, connecte.compte_id).await;
    let mut transaction = etat.base.begin().await?;
    let moi: LigneBase = sqlx::query_as(
        "select id, compte_id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
         from bases where compte_id = $1 for update",
    )
    .bind(connecte.compte_id)
    .fetch_optional(&mut *transaction)
    .await?
    .ok_or(ErreurApi::Introuvable)?;
    let horloge = Horloge {
        decalage_s: moi.5,
        vitesse: moi.6,
        vitesse_depuis: moi.7,
    };
    let instant = horloge.heure(maintenant_ms());
    let mut base = lire_etat(&moi.4)?;
    moteur::temps::avancer_avec(base.donnees(), &mut base, instant);
    let d = base.donnees();
    moteur::interceptions::embusquer(
        d,
        &mut base,
        demande.flotte,
        [demande.x, demande.y],
        instant,
    )
    .map_err(regle)?;
    let fl = i32::try_from(demande.flotte).unwrap_or(0);
    sqlx::query("insert into embuscades (base, flotte) values ($1, $2) on conflict do nothing")
        .bind(moi.0)
        .bind(fl)
        .execute(&mut *transaction)
        .await?;
    // Un pillard déjà en route vers la planète passe peut-être par là.
    let mut raids: Vec<LigneProie> = sqlx::query_as(
        "select r.id, a.nom, a.planete, a.etat::text, r.flotte, r.cible::text, c.nom as nom_cible, false as mienne, \
         a.compte_id, c.planete as ici, r.depart, null::text as structure, r.arrivee \
         from raids r join bases a on a.id = r.attaquant join bases c on c.id = r.cible \
         where not r.resolu and r.arrivee > $2 and c.planete = $1 and a.id <> $3 order by r.arrivee",
    )
    .bind(&moi.3)
    .bind(instant)
    .bind(moi.0)
    .fetch_all(&mut *transaction)
    .await?;
    raids.extend(crate::attaques::en_route(&mut transaction, &moi.3).await?);
    raids.sort_by_key(|l| l.arrivee);
    let mut guette = None;
    for LigneProie {
        id,
        nom: pillard,
        planete,
        etat: texte,
        flotte,
        cible,
        nom_cible,
        depart,
        ..
    } in raids
    {
        let Ok(base_p) = lire_etat(&texte) else {
            continue;
        };
        let n = usize::try_from(flotte).unwrap_or(usize::MAX);
        let Some((raid, ville, _)) = raid_en_route(&base_p, n, &cible, depart) else {
            continue;
        };
        let depuis = base
            .donnees()
            .carte
            .villes
            .get(&ville)
            .copied()
            .unwrap_or(raid.point);
        let proie = Proie {
            raid: id,
            pillard: &pillard,
            planete: &planete,
            cible: &nom_cible,
            depuis,
            route: &raid,
        };
        if tendre(&mut transaction, moi.0, &mut base, fl, &proie, instant).await? {
            guette = Some(id);
            break;
        }
    }
    enregistrer(&mut transaction, moi.0, &base).await?;
    transaction.commit().await?;
    if let Some(id) = guette {
        alerte_radar(&etat, id).await;
    }
    Ok(Json(ReponseBase {
        nom: moi.2.clone(),
        planete: moi.3.clone(),
        etat: base,
        maintenant: instant,
        vitesse: horloge.vitesse(),
        temps_reglable: temps_reglable(&etat, &connecte),
    }))
}

/// `POST /api/intercepter` — une flotte armée part couper la route d'un pillard (D688) : elle va
/// au premier point de sa route qu'elle atteint avant lui.
pub async fn intercepter(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeInterception>,
) -> Resultat<Json<ReponseBase>> {
    let cle = format!("intercepter:{}", connecte.compte_id);
    if !etat.limites.autoriser(&cle, 30, Duration::from_secs(60)) {
        return Err(ErreurApi::TropDeDemandes);
    }
    resoudre(&etat, connecte.compte_id).await;
    let mut transaction = etat.base.begin().await?;
    let trop_tard = || ErreurApi::Regle("interception_trop_tard".into());
    let proie = proie(&mut transaction, demande.raid).await?;
    // D1832 : une attaque qui n'existe pas et une attaque que personne n'a repérée donnent la même réponse : essayer des
    // numéros n'apprend rien.
    let cache = || ErreurApi::Regle("pillard_cache".into());
    let Some(proie) = proie else {
        let finie: bool = sqlx::query_scalar(
            "select exists (select 1 from raids where id = $1 and resolu) \
             or exists (select 1 from sabotages where id = -$1 and resolu)",
        )
        .bind(demande.raid)
        .fetch_one(&mut *transaction)
        .await?;
        return Err(if finie { trop_tard() } else { cache() });
    };
    let (flotte_pillard, attaquant, cible, nom_cible, ici, depart, arrivee): AIntercepter = proie;
    let moi: LigneBase = sqlx::query_as(
        "select id, compte_id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
         from bases where compte_id = $1 for update",
    )
    .bind(connecte.compte_id)
    .fetch_optional(&mut *transaction)
    .await?
    .ok_or(ErreurApi::Introuvable)?;
    let pillard: (String, String, String) =
        sqlx::query_as("select nom, planete, etat::text from bases where id = $1")
            .bind(attaquant)
            .fetch_one(&mut *transaction)
            .await?;
    // Seuls les colons de la planète raidée interceptent le pillard.
    if moi.0 == attaquant {
        return Err(ErreurApi::Invalide("raid"));
    }
    if ici != moi.3 {
        return Err(cache());
    }
    let horloge = Horloge {
        decalage_s: moi.5,
        vitesse: moi.6,
        vitesse_depuis: moi.7,
    };
    let instant = horloge.heure(maintenant_ms());
    if instant >= arrivee {
        return Err(trop_tard());
    }
    let mut base = lire_etat(&moi.4)?;
    moteur::temps::avancer_avec(base.donnees(), &mut base, instant);
    let base_pillard = lire_etat(&pillard.2)?;
    let n = usize::try_from(flotte_pillard).unwrap_or(usize::MAX);
    let (raid, ville, _) = raid_en_route(&base_pillard, n, &cible, depart).ok_or_else(trop_tard)?;
    let d = base.donnees();
    let depuis = d.carte.villes.get(&ville).copied().unwrap_or(raid.point);
    // D326 : un pillard caché (pas repéré, ou derrière le relief) ne peut pas être intercepté ; celui qu'une de
    // mes flottes poursuit déjà reste suivi.
    let deja: bool = sqlx::query_scalar(
        "select exists (select 1 from interceptions where coalesce(raid, -sabotage) = $1 and intercepteur = $2 \
         and not resolu)",
    )
    .bind(demande.raid)
    .bind(moi.0)
    .fetch_one(&mut *transaction)
    .await?;
    if !deja {
        let etats = crate::superviseurs::etats(&mut transaction, &moi.3, instant).await?;
        let vole = base_pillard.flottes.get(n).is_some_and(|f| f.vole(d));
        let forcee = etat.config.reperage_pct;
        let radar = crate::superviseurs::regles_radar(&mut transaction, &moi.3).await?;
        // D851 : vu par une de mes flottes, il s'intercepte aussi ; D1827 : ou par une plateforme de surveillance (D1812),
        // que la carte montrait déjà.
        let plateformes = crate::metiers::plateformes(&mut transaction, &moi.3).await?;
        let vu = moteur::raids::vu_par_mes_flottes(d, &base, depuis, &raid, instant).is_some()
            || moteur::raids::vu_par_ma_colonie(d, &base, depuis, &raid, instant)
            || moteur::raids::vu_par_plateforme(d, &plateformes, depuis, &raid, instant);
        if !vu
            && !sur_le_sonar(
                forcee,
                &radar,
                d,
                depuis,
                &raid,
                vole,
                demande.raid,
                instant,
                &etats,
            )
        {
            return Err(cache());
        }
    }
    let (trajet, point, rencontre) =
        moteur::interceptions::rencontre(d, &base, demande.flotte, depuis, &raid, instant)
            .map_err(regle)?
            .ok_or_else(trop_tard)?;
    let poursuite = moteur::interceptions::Poursuite {
        raid: demande.raid,
        pillard: pillard.0.clone(),
        planete: pillard.1.clone(),
        cible: nom_cible,
        point,
        rencontre,
        embuscade: false,
    };
    moteur::interceptions::partir(&mut base, demande.flotte, trajet, poursuite, instant);
    // Cette flotte abandonne la poursuite qu'elle menait peut-être déjà.
    let flotte = i32::try_from(demande.flotte).unwrap_or(0);
    sqlx::query(
        "update interceptions set resolu = true where intercepteur = $1 and flotte = $2 and not resolu",
    )
    .bind(moi.0)
    .bind(flotte)
    .execute(&mut *transaction)
    .await?;
    inscrire_interception(&mut transaction, demande.raid, (moi.0, flotte), rencontre).await?;
    enregistrer(&mut transaction, moi.0, &base).await?;
    transaction.commit().await?;
    alerte_radar(&etat, demande.raid).await;
    Ok(Json(ReponseBase {
        nom: moi.2.clone(),
        planete: moi.3.clone(),
        etat: base,
        maintenant: instant,
        vitesse: horloge.vitesse(),
        temps_reglable: temps_reglable(&etat, &connecte),
    }))
}
