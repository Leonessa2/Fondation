//! D1800 (Preda, 23/12) : les métiers des ligues, côté serveur : la route discrète d'un raid (D1803), la frappe du
//! Lance-missiles sur une colonie d'une autre planète (D1804), le pillage des mines (D1805).

use std::collections::{BTreeMap, HashMap};
use std::time::Duration;

use axum::extract::State;
use axum::Json;
use moteur::donnees::{donnees_de, Point};
use moteur::etat::EtatBase;
use moteur::frappes::{CibleFrappe, IssueFrappe};
use moteur::routes::{Regards, RouteRaid};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::{
    enregistrer, lire_etat, maintenant_ms, regle, temps_reglable, Horloge, ReponseBase,
};
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;
use crate::raids::LigneBase;

/// D1803 : les deux routes d'un raid, avant de partir.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct RoutesRaid {
    pub directe: RouteRaid,
    pub discrete: RouteRaid,
    /// Le temps de chacune, à l'allure de la flotte (secondes réelles).
    #[ts(type = "number")]
    pub directe_s: i64,
    #[ts(type = "number")]
    pub discrete_s: i64,
    /// D1837 : la route discrète par le couloir demandé ; aucune : pas demandée, ou bien trop longue.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub par: Option<RouteRaid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub par_s: Option<i64>,
}

/// D1837 : le couloir qu'un Raider a choisi pour cette flotte, partie de `depuis` : il faut un détecteur, et qu'il le voie.
fn couloir(
    d: &moteur::donnees::Donnees,
    base: &EtatBase,
    numero: usize,
    depuis: Point,
    par: Option<Point>,
) -> Resultat<Option<Point>> {
    let Some(p) = par else {
        return Ok(None);
    };
    if !p.iter().all(|x| x.is_finite()) {
        return Err(ErreurApi::Invalide("par"));
    }
    let appareil = base
        .flottes
        .get(numero)
        .and_then(|f| moteur::veille::detecteur(d, base, f))
        .ok_or_else(|| ErreurApi::Regle("detecteur_requis".into()))?;
    if moteur::trajets::distance(depuis, p) > appareil.portee_u {
        return Err(ErreurApi::Regle("couloir_hors_portee".into()));
    }
    Ok(Some(p))
}

/// Les routes de la flotte `numero`, en escale sur `planete`, vers ce point ; aucune si elle n'y est pas. D1837 : et celle qui
/// passe par `par`, si on le demande.
pub(crate) async fn routes(
    connexion: &mut sqlx::PgConnection,
    base: &EtatBase,
    numero: usize,
    planete: &str,
    (point, par): (Point, Option<Point>),
    instant: i64,
) -> Resultat<Option<RoutesRaid>> {
    let ici = donnees_de(planete);
    let d = base.donnees();
    let Some(flotte) = base.flottes.get(numero) else {
        return Ok(None);
    };
    let Some(depuis) = flotte
        .escale(instant)
        .and_then(|ville| ici.carte.villes.get(ville).copied())
    else {
        return Ok(None);
    };
    let par = couloir(d, base, numero, depuis, par)?;
    let etats = crate::superviseurs::etats(&mut *connexion, planete, instant).await?;
    let radar = crate::superviseurs::regles_radar(&mut *connexion, planete).await?;
    let vole = flotte.vole(d);
    let vitesse = moteur::metiers::vitesse_u_s(d, base, numero);
    // Le calcul de la route fouille toute la carte : hors du fil des autres demandes.
    let (directe, discrete, choisie) = tokio::task::spawn_blocking(move || {
        let regards = Regards {
            ici,
            radar: &radar,
            etats: &etats,
            vole,
            instant,
        };
        (
            regards.directe(depuis, point),
            regards.discrete(depuis, point),
            par.and_then(|p| regards.discrete_par(depuis, p, point)),
        )
    })
    .await
    .map_err(|_| ErreurApi::Invalide("route"))?;
    let duree = |r: &RouteRaid, part: f64| (r.longueur_u / (vitesse * part)).ceil() as i64;
    Ok(Some(RoutesRaid {
        directe_s: duree(&directe, 1.0),
        discrete_s: duree(&discrete, moteur::metiers::allure_discrete(d)),
        par_s: choisie
            .as_ref()
            .map(|r| duree(r, moteur::metiers::allure_discrete(d))),
        directe,
        discrete,
        par: choisie,
    }))
}

/// D1803, D1837 : les points de passage d'un départ en silence, par la route la plus discrète ou par le couloir choisi ; un métier
/// du Raider.
pub(crate) async fn en_silence(
    connexion: &mut sqlx::PgConnection,
    base: &EtatBase,
    numero: usize,
    planete: &str,
    (point, par): (Point, Option<Point>),
    instant: i64,
) -> Resultat<Vec<Point>> {
    if !moteur::metiers::est(base, moteur::types::Ligue::Raider) {
        return Err(ErreurApi::Regle("ligue_requise".into()));
    }
    let r = routes(connexion, base, numero, planete, (point, par), instant)
        .await?
        .ok_or_else(|| ErreurApi::Regle("pas_sur_place".into()))?;
    if par.is_none() {
        return Ok(r.discrete.detour);
    }
    r.par
        .map(|x| x.detour)
        .ok_or_else(|| ErreurApi::Regle("couloir_trop_long".into()))
}

/// D1803, D1837 : ce qu'une flotte en escale veut attaquer, et par où : une colonie (`base`), ou une structure de l'État
/// (`cible`, sur `planete`).
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeRoutes {
    pub flotte: usize,
    #[serde(default)]
    #[ts(optional)]
    pub base: Option<String>,
    #[serde(default)]
    #[ts(optional)]
    pub planete: Option<String>,
    #[serde(default)]
    #[ts(optional)]
    pub cible: Option<String>,
    /// Le couloir choisi sur la carte.
    #[serde(default)]
    #[ts(optional, type = "[number, number]")]
    pub par: Option<Point>,
}

/// `POST /api/raid/routes` — D1803 : la route directe et la route discrète d'un raid : leur durée, les Superviseurs qui la
/// voient, la chance d'être repéré.
pub async fn routes_raid(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeRoutes>,
) -> Resultat<Json<RoutesRaid>> {
    let cle = format!("routes:{}", connecte.compte_id);
    if !etat.limites.autoriser(&cle, 40, Duration::from_secs(60)) {
        return Err(ErreurApi::TropDeDemandes);
    }
    let mut connexion = etat.base.acquire().await?;
    let moi: (String, i64, i16, i64) = sqlx::query_as(
        "select etat::text, decalage_s, vitesse, vitesse_depuis from bases where compte_id = $1",
    )
    .bind(connecte.compte_id)
    .fetch_optional(&mut *connexion)
    .await?
    .ok_or(ErreurApi::Introuvable)?;
    let (planete, point) = if let Some(nom) = &demande.base {
        let cible: (String, String) =
            sqlx::query_as("select planete, etat::text from bases where nom = $1")
                .bind(nom)
                .fetch_optional(&mut *connexion)
                .await?
                .ok_or(ErreurApi::Invalide("base"))?;
        let point = lire_etat(&cible.1)?.position(donnees_de(&cible.0));
        (cible.0, point)
    } else {
        let planete = demande
            .planete
            .clone()
            .filter(|p| moteur::donnees::PLANETES_OUVERTES.contains(&p.as_str()))
            .ok_or(ErreurApi::Invalide("planete"))?;
        let point = demande
            .cible
            .as_deref()
            .and_then(|c| moteur::veille::point_structure(donnees_de(&planete), c))
            .ok_or(ErreurApi::Invalide("cible"))?;
        (planete, point)
    };
    let base = lire_etat(&moi.0)?;
    if !moteur::metiers::est(&base, moteur::types::Ligue::Raider) {
        return Err(ErreurApi::Regle("ligue_requise".into()));
    }
    let instant = Horloge {
        decalage_s: moi.1,
        vitesse: moi.2,
        vitesse_depuis: moi.3,
    }
    .heure(maintenant_ms());
    routes(
        &mut connexion,
        &base,
        demande.flotte,
        &planete,
        (point, demande.par),
        instant,
    )
    .await?
    .map(Json)
    .ok_or_else(|| ErreurApi::Regle("pas_sur_place".into()))
}

/// Les flottes d'autres colons qui couvrent cette base (D689), sur place à `instant` : leur base et leur numéro.
async fn en_renfort(
    connexion: &mut sqlx::PgConnection,
    cible: Uuid,
) -> Resultat<Vec<(Uuid, usize)>> {
    let lignes: Vec<(Uuid, i32)> = sqlx::query_as(
        "select couvreur, flotte from couvertures where cible = $1 order by couvreur, flotte",
    )
    .bind(cible)
    .fetch_all(&mut *connexion)
    .await?;
    Ok(lignes
        .into_iter()
        .filter_map(|(b, f)| Some((b, usize::try_from(f).ok()?)))
        .collect())
}

/// Combien de véhicules d'autres colons sont en renfort dans cette base.
pub(crate) async fn vehicules_en_renfort(
    connexion: &mut sqlx::PgConnection,
    cible: Uuid,
    instant: i64,
) -> Resultat<usize> {
    let mut total = 0;
    for (couvreur, fl) in en_renfort(&mut *connexion, cible).await? {
        let texte: Option<String> =
            sqlx::query_scalar("select etat::text from bases where id = $1")
                .bind(couvreur)
                .fetch_optional(&mut *connexion)
                .await?;
        let Some(mut base) = texte.and_then(|t| lire_etat(&t).ok()) else {
            continue;
        };
        if base.calcule_le < instant {
            moteur::temps::avancer_avec(base.donnees(), &mut base, instant);
        }
        total += base
            .flottes
            .get(fl)
            .filter(|f| moteur::couvertures::en_poste(base.donnees(), f, &cible.to_string()))
            .map_or(0, |f| f.vaisseaux.len());
    }
    Ok(total)
}

/// Une salve du Lance-missiles sur une colonie d'une autre planète (D1804).
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeFrappe {
    /// Le nom de la base visée.
    pub base: String,
    pub sur: CibleFrappe,
    /// D1816 : la génération des missiles ; aucune : la plus haute chargée.
    #[serde(default)]
    #[ts(optional)]
    pub generation: Option<u8>,
}

/// La base du Raider après sa salve, et ce qu'elle a fait.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct ReponseFrappe {
    pub base: ReponseBase,
    pub issue: IssueFrappe,
}

/// `POST /api/frapper` — D1804 : le Raider tire une salve sur le bouclier d'une colonie d'une autre planète, ou sur les
/// flottes qui la renforcent ; une flotte à lui, en escale là-bas, la lui désigne.
pub async fn frapper(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeFrappe>,
) -> Resultat<Json<ReponseFrappe>> {
    let cle = format!("frapper:{}", connecte.compte_id);
    if !etat.limites.autoriser(&cle, 20, Duration::from_secs(60)) {
        return Err(ErreurApi::TropDeDemandes);
    }
    crate::raids::resoudre(&etat, connecte.compte_id).await;
    let mut transaction = etat.base.begin().await?;
    let vise: Uuid = sqlx::query_scalar("select id from bases where nom = $1")
        .bind(&demande.base)
        .fetch_optional(&mut *transaction)
        .await?
        .ok_or(ErreurApi::Invalide("base"))?;
    let couvreurs = en_renfort(&mut transaction, vise).await?;
    let mut ids: Vec<Uuid> = couvreurs.iter().map(|c| c.0).collect();
    ids.push(vise);
    let lignes: Vec<LigneBase> = sqlx::query_as(
        "select id, compte_id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
         from bases where compte_id = $1 or id = any($2) order by id for update",
    )
    .bind(connecte.compte_id)
    .bind(&ids)
    .fetch_all(&mut *transaction)
    .await?;
    let moi = lignes
        .iter()
        .find(|l| l.1 == connecte.compte_id)
        .ok_or(ErreurApi::Introuvable)?;
    let cible = lignes
        .iter()
        .find(|l| l.0 == vise && l.3 != moi.3)
        .ok_or(ErreurApi::Invalide("base"))?;
    let horloge = Horloge {
        decalage_s: moi.5,
        vitesse: moi.6,
        vitesse_depuis: moi.7,
    };
    let instant = horloge.heure(maintenant_ms());
    let mut etats: HashMap<Uuid, EtatBase> = HashMap::new();
    for l in &lignes {
        let mut e = lire_etat(&l.4)?;
        if e.calcule_le < instant {
            moteur::temps::avancer_avec(e.donnees(), &mut e, instant);
        }
        etats.insert(l.0, e);
    }
    let (Some(mut base), Some(mut visee)) = (etats.remove(&moi.0), etats.remove(&cible.0)) else {
        return Err(ErreurApi::Introuvable);
    };
    // Comme pour raider (D687) : Major, et la même protection pour la colonie visée.
    if moteur::vue::grade(&base) != moteur::vue::Grade::Major {
        return Err(ErreurApi::Regle("raid_grade".into()));
    }
    if let Some((raison, _)) =
        crate::raids::abri(&mut transaction, cible.0, &visee, instant).await?
    {
        return Err(ErreurApi::Regle(format!("raid_{raison}")));
    }
    let ici = donnees_de(&cible.3);
    let la = cible.0.to_string();
    // Les flottes en renfort encore sur place, sorties de leur base le temps de la salve.
    let mut postes: Vec<(Uuid, usize, moteur::flottes::Flotte)> = Vec::new();
    for &(couvreur, fl) in &couvreurs {
        if let Some(f) = etats
            .get(&couvreur)
            .and_then(|e| e.flottes.get(fl))
            .filter(|f| moteur::couvertures::en_poste(ici, f, &la))
        {
            postes.push((couvreur, fl, f.clone()));
        }
    }
    let issue = {
        let mut renforts: Vec<&mut moteur::flottes::Flotte> =
            postes.iter_mut().map(|p| &mut p.2).collect();
        let d = base.donnees();
        moteur::frappes::tirer(
            d,
            ici,
            &mut base,
            &mut visee,
            &mut renforts,
            demande.sur,
            demande.generation,
            instant,
        )
        .map_err(regle)?
    };
    use moteur::journal::{noter, Evenement};
    // Son magasin de contre-mesures après la salve : lui seul le sait, pas les flottes qui le couvrent.
    let reste = moteur::contremesures::charges(&visee);
    let subie = |renfort: bool| Evenement::FrappeSubie {
        attaquant: moi.2.clone(),
        base: cible.2.clone(),
        sur: demande.sur,
        issue: issue.clone(),
        renfort,
        a_sec: !renfort && issue.contremesures > 0 && reste == 0,
    };
    let mut prevenus: Vec<Uuid> = Vec::new();
    for (couvreur, fl, flotte) in postes {
        let Some(e) = etats.get_mut(&couvreur) else {
            continue;
        };
        e.flottes[fl] = flotte;
        if !prevenus.contains(&couvreur) {
            noter(e, instant, subie(true));
            prevenus.push(couvreur);
        }
    }
    noter(&mut visee, instant, subie(false));
    noter(
        &mut base,
        instant,
        Evenement::FrappeMenee {
            base: cible.2.clone(),
            sur: demande.sur,
            issue: issue.clone(),
        },
    );
    for id in &prevenus {
        enregistrer(&mut transaction, *id, &etats[id]).await?;
    }
    enregistrer(&mut transaction, cible.0, &visee).await?;
    enregistrer(&mut transaction, moi.0, &base).await?;
    transaction.commit().await?;
    Ok(Json(ReponseFrappe {
        base: ReponseBase {
            nom: moi.2.clone(),
            planete: moi.3.clone(),
            etat: base,
            maintenant: instant,
            vitesse: horloge.vitesse(),
            temps_reglable: temps_reglable(&etat, &connecte),
        },
        issue,
    }))
}

/// D1812 : les plateformes de surveillance des Supports de cette planète.
pub(crate) async fn plateformes(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
) -> Resultat<Vec<moteur::metiers::Plateforme>> {
    let lignes: Vec<String> = sqlx::query_scalar(
        "select (etat->'plateformes')::text from bases \
         where planete = $1 and etat ? 'plateformes' and etat->>'ligue' = 'support'",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    Ok(lignes
        .iter()
        .filter_map(|t| serde_json::from_str::<Vec<moteur::metiers::Plateforme>>(t).ok())
        .flatten()
        .collect())
}

/// D1813 : la Capitale paie les flottes du Support qui se sont battues avec le bastion `nom`. `issue` : les points qu'il a perdus et
/// les bêtes encore debout ; le même combat est rejoué sans elles (`bastion` : avant le combat) pour savoir ce qu'elles valaient.
/// Rend, dans l'ordre de `postes`, les points épargnés, les bêtes de plus tombées et les TX (rien pour une autre ligue).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn payer_soutiens(
    d: &moteur::donnees::Donnees,
    r: &moteur::front::ReglesFront,
    moi: &mut EtatBase,
    autres: &mut crate::soutiens::Autres,
    postes: &[crate::soutiens::Poste],
    (bastion, unites, cible): (
        &moteur::front::EtatBastion,
        &[(String, usize)],
        &moteur::superviseurs::CibleInfra,
    ),
    (issue, blessures): ((f64, usize), &[Vec<(usize, f64)>]),
    (nom, instant): (&str, i64),
) -> Vec<(f64, f64, i64)> {
    let mut valu = vec![(0.0, 0.0, 0); postes.len()];
    let support =
        |moi: &EtatBase, autres: &crate::soutiens::Autres, p: &crate::soutiens::Poste| match p
            .base
            .as_deref()
            .map(Uuid::parse_str)
        {
            None => moteur::metiers::est(moi, moteur::types::Ligue::Support),
            Some(Ok(id)) => autres
                .get(&id)
                .is_some_and(|b| moteur::metiers::est(b, moteur::types::Ligue::Support)),
            Some(Err(_)) => false,
        };
    let siens: Vec<bool> = postes.iter().map(|p| support(moi, autres, p)).collect();
    let vehicules: usize = postes
        .iter()
        .zip(&siens)
        .filter(|(_, s)| **s)
        .map(|(p, _)| p.copie.vaisseaux.len())
        .sum();
    if vehicules == 0 {
        return valu;
    }
    let mut sans = cible.clone();
    sans.soutiens = postes
        .iter()
        .zip(&siens)
        .filter(|(_, s)| !**s)
        .map(|(p, _)| p.copie.clone())
        .collect();
    let (degats, _, debout) =
        moteur::hordes::combat_bastion(d, r, &mut bastion.clone(), unites, &sans, instant);
    let (points, betes) = moteur::metiers::apport_soutien(issue, (degats, debout));
    // Les points d'état que chacune y a perdus : la Capitale paie leurs réparations.
    let perdus = |rang: usize, p: &crate::soutiens::Poste| -> f64 {
        blessures.get(rang).map_or(0.0, |santes| {
            moteur::metiers::points_a_reparer(d, &p.copie, santes.iter().copied())
        })
    };
    for (rang, (p, _)) in postes
        .iter()
        .zip(&siens)
        .enumerate()
        .filter(|(_, (_, s))| **s)
    {
        let part = p.copie.vaisseaux.len() as f64 / vehicules as f64;
        let apport = (points * part, betes * part);
        let base = match p.base.as_deref().map(Uuid::parse_str) {
            None => Some(&mut *moi),
            Some(Ok(id)) => autres.get_mut(&id),
            Some(Err(_)) => None,
        };
        if let Some(base) = base {
            let tx =
                moteur::metiers::payer_soutien(d, base, nom, (apport, perdus(rang, p)), instant);
            valu[rang] = (apport.0, apport.1, tx);
        }
    }
    valu
}

/// D1805 : après l'attaque d'une mine de l'État ennemi (laissée à `pct` %), le Raider emporte de son exotique ; la mine
/// perd la roche qui le contenait. Rend ce qu'il emporte.
pub(crate) async fn piller_mine(
    connexion: &mut sqlx::PgConnection,
    (base_id, base, numero): (Uuid, &mut EtatBase, usize),
    (planete, infra): (&str, &str),
    pct: f64,
    (instant, arrivee_le): (i64, i64),
) -> Resultat<BTreeMap<String, f64>> {
    let ici = donnees_de(planete);
    let Some(roche) = ici
        .capitale
        .mines
        .iter()
        .find(|m| m.id == infra && m.sorte() == "mine")
        .and_then(|m| m.article.first())
        .map(|a| a.objet.clone())
    else {
        return Ok(BTreeMap::new());
    };
    let part = moteur::metiers::part_exotique(ici, &roche);
    if part <= 0.0 {
        return Ok(BTreeMap::new());
    }
    let avant = crate::infrastructures::etats(&mut *connexion, planete, arrivee_le - 1)
        .await?
        .get(infra)
        .copied()
        .unwrap_or(100.0);
    let manques = crate::bases::manques_mines(&mut *connexion, planete).await?;
    let stock = moteur::infrastructures::disponible(ici, &manques, infra, &roche, arrivee_le);
    let d = base.donnees();
    let Some((objet, kg)) = moteur::metiers::piller_mine(
        d,
        ici,
        base,
        numero,
        infra,
        avant - pct,
        stock * part,
        instant,
    ) else {
        return Ok(BTreeMap::new());
    };
    let perdu = moteur::infrastructures::AchatMine {
        cle: moteur::infrastructures::cle(infra, &roche),
        kg: kg / part,
        tx: 0,
    };
    crate::bases::ajouter_achats_mines(
        &mut *connexion,
        ici,
        planete,
        &[perdu],
        base_id,
        arrivee_le,
    )
    .await?;
    let emporte = kg / d.poids_kg(&objet).max(1e-9);
    Ok([(objet, emporte)].into())
}
