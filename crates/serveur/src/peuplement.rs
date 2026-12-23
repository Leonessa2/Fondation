//! Le peuplement des planètes (D1141) : les colons de chaque planète, celles qui accueillent encore, et le système ouvert,
//! pour l'inscription et sa page.

use std::collections::BTreeMap;

use axum::extract::State;
use axum::Json;
use serde::Serialize;
use sqlx::PgPool;
use ts_rs::TS;

use crate::erreurs::Resultat;
use crate::etat::Etat;

/// Les colons installés sur chaque planète (une base par colon).
pub async fn colons(base: &PgPool) -> Resultat<BTreeMap<String, u32>> {
    let lignes: Vec<(String, i64)> =
        sqlx::query_as("select planete, count(*) from bases group by planete")
            .fetch_all(base)
            .await?;
    Ok(lignes
        .into_iter()
        .map(|(p, n)| (p, u32::try_from(n).unwrap_or(u32::MAX)))
        .collect())
}

/// Les planètes où un nouveau colon peut s'installer (D1141) ; vide : le serveur est complet.
pub async fn accueillantes(base: &PgPool) -> Resultat<Vec<String>> {
    let colons = colons(base).await?;
    let r = &moteur::donnees::donnees().metropole.peuplement;
    Ok(r.accueillantes(|p| colons.get(p).copied().unwrap_or(0)))
}

/// Une planète du système ouvert, pour la page d'inscription.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct PlanetePeuplee {
    pub id: String,
    pub colons: u32,
    /// Vrai si un nouveau colon peut s'y installer.
    pub accueille: bool,
    /// Où la prochaine base s'installerait (D1478) ; aucun si la planète est pleine.
    pub arrivee: Option<Entourage>,
}

/// D1478 : ce qui entoure la prochaine base d'une planète, pour choisir en connaissance de cause.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct Entourage {
    /// La Métropole la plus proche.
    pub ville: String,
    pub ville_km: u32,
    /// Le Superviseur le plus proche.
    pub superviseur_km: u32,
    /// Le minerai propre à la planète (D1578) : ce que ses colons vendent aux autres.
    pub exotique: String,
}

fn arrivee(planete: &str, lieu: u32) -> Option<Entourage> {
    let d = moteur::donnees::donnees_de(planete);
    let ici = d.emplacement(lieu).map_or(d.carte.base, |e| e.point);
    let km =
        |p: moteur::donnees::Point| moteur::trajets::distance(ici, p) * d.flottes.regles.km_par_u;
    let (ville, ville_km) = d
        .carte
        .villes
        .iter()
        .map(|(id, p)| (id, km(*p)))
        .min_by(|a, b| a.1.total_cmp(&b.1))?;
    let superviseur_km = d
        .carte
        .superviseurs
        .iter()
        .map(|p| km(*p))
        .min_by(f64::total_cmp)?;
    // Une planète fait 480 km : l'arrondi tient dans un u32.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let entier = |x: f64| x.round() as u32;
    Some(Entourage {
        ville: ville.clone(),
        ville_km: entier(ville_km),
        superviseur_km: entier(superviseur_km),
        exotique: d
            .metropole
            .planetes
            .iter()
            .find(|p| p.id == planete)?
            .exotique
            .clone(),
    })
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct Peuplement {
    /// Le rang du système ouvert (0 : le premier) ; aucun si tous sont pleins.
    pub systeme: Option<u32>,
    pub colons_max: u32,
    /// Les planètes du système ouvert.
    pub planetes: Vec<PlanetePeuplee>,
    /// Vrai si plus aucune planète n'accueille : le système suivant n'est pas encore dans le jeu.
    pub complet: bool,
}

/// `GET /api/peuplement` — les planètes du système ouvert et celles qui accueillent encore (public).
pub async fn peuplement(State(etat): State<Etat>) -> Resultat<Json<Peuplement>> {
    let colons = colons(&etat.base).await?;
    let n = |p: &str| colons.get(p).copied().unwrap_or(0);
    let r = &moteur::donnees::donnees().metropole.peuplement;
    let accueillantes = r.accueillantes(n);
    let systeme = r.systeme_ouvert(n);
    let mut planetes = Vec::new();
    for p in systeme.map_or(&[][..], |s| &r.systemes[s]) {
        let accueille = accueillantes.contains(p);
        // Une planète pas encore dans le jeu n'a pas de carte : rien à dire d'elle.
        let ouverte = moteur::donnees::PLANETES_OUVERTES.contains(&p.as_str());
        let arrivee = if accueille && ouverte {
            arrivee(p, crate::bases::emplacement_libre(&etat, p).await?)
        } else {
            None
        };
        planetes.push(PlanetePeuplee {
            id: p.clone(),
            colons: n(p),
            accueille,
            arrivee,
        });
    }
    Ok(Json(Peuplement {
        systeme: systeme.and_then(|s| u32::try_from(s).ok()),
        colons_max: r.colons_max,
        planetes,
        complet: accueillantes.is_empty(),
    }))
}
