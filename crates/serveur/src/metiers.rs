//! D1800 (Preda, 23/12) : les métiers des ligues, côté serveur : le risque de la route tracée (D1840), les flottes en
//! renfort et le pillage des mines (D1805).

use std::collections::BTreeMap;
use std::time::Duration;

use axum::extract::State;
use axum::Json;
use moteur::donnees::{donnees_de, Point};
use moteur::etat::EtatBase;
use moteur::routes::Regards;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::{lire_etat, maintenant_ms, Horloge};
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// D1840 : ce que risque la route qu'un Raider a tracée, là où son détecteur porte.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct RisqueRoute {
    /// La chance d'être repéré par un Superviseur (%), sur le bout de route que le détecteur connaît.
    pub chance_pct: f64,
    /// Vrai s'il connaît toute la route.
    pub entier: bool,
}

/// D1840 : les points de passage d'un départ : le métier du Raider, huit au plus, sur la carte.
pub(crate) fn etapes(base: &EtatBase, etapes: &[Point]) -> Resultat<Vec<Point>> {
    if etapes.is_empty() {
        return Ok(Vec::new());
    }
    if !moteur::metiers::est(base, moteur::types::Ligue::Raider) {
        return Err(ErreurApi::Regle("ligue_requise".into()));
    }
    let max = base.donnees().metiers.raider.route.etapes_max;
    if etapes.len() > max || !etapes.iter().flatten().all(|x| x.is_finite()) {
        return Err(ErreurApi::Invalide("etapes"));
    }
    Ok(etapes
        .iter()
        .map(|&p| moteur::trajets::ramener(p))
        .collect())
}

/// D1803, D1840 : ce qu'une flotte en escale veut attaquer, et par où : une colonie (`base`), ou une structure de l'État
/// (`cible`, sur `planete`).
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeRisque {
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
    #[serde(default)]
    #[ts(type = "Array<[number, number]>")]
    pub etapes: Vec<Point>,
}

/// `POST /api/raid/risque` — D1840 : la chance d'être repéré par la route qu'on vient de tracer ; il faut un module détecteur.
pub async fn risque_route(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeRisque>,
) -> Resultat<Json<RisqueRoute>> {
    let cle = format!("routes:{}", connecte.compte_id);
    if !etat.limites.autoriser(&cle, 90, Duration::from_secs(60)) {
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
    let etapes = etapes(&base, &demande.etapes)?;
    let instant = Horloge {
        decalage_s: moi.1,
        vitesse: moi.2,
        vitesse_depuis: moi.3,
    }
    .heure(maintenant_ms());
    let ici = donnees_de(&planete);
    let d = base.donnees();
    let flotte = base
        .flottes
        .get(demande.flotte)
        .ok_or(ErreurApi::Invalide("flotte"))?;
    let portee_u = moteur::veille::detecteur(d, &base, flotte)
        .ok_or_else(|| ErreurApi::Regle("detecteur_requis".into()))?
        .portee_u;
    let depuis = flotte
        .escale(instant)
        .and_then(|ville| ici.carte.villes.get(ville).copied())
        .ok_or_else(|| ErreurApi::Regle("pas_sur_place".into()))?;
    let vole = flotte.vole(d);
    let etats = crate::superviseurs::etats(&mut connexion, &planete, instant).await?;
    let radar = crate::superviseurs::regles_radar(&mut connexion, &planete).await?;
    let risque =
        Regards::nouveau(ici, &radar, &etats, vole, instant).risque(depuis, &etapes, point, &|p| {
            moteur::trajets::distance(depuis, p) <= portee_u
        });
    Ok(Json(RisqueRoute {
        chance_pct: risque.chance_pct,
        entier: risque.entier,
    }))
}

/// Les flottes d'autres colons qui couvrent cette base (D689), sur place à `instant` : leur base et leur numéro.
pub(crate) async fn en_renfort(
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
