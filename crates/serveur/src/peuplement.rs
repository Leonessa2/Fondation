//! Le peuplement des planètes (D1141) : les colons de chaque planète, celles qui accueillent encore, et le système ouvert,
//! pour l'inscription et sa page.

use std::collections::BTreeMap;

use axum::extract::State;
use axum::Json;
use serde::Serialize;
use sqlx::{PgConnection, PgPool};
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::{enregistrer, lire_etat, maintenant_ms, Horloge};
use crate::erreurs::Resultat;
use crate::etat::Etat;
use crate::etats_lus::Colonie;

/// L'heure de cette colonie, à son horloge.
fn heure(c: &Colonie) -> i64 {
    Horloge {
        decalage_s: c.decalage_s,
        vitesse: c.vitesse,
        vitesse_depuis: c.vitesse_depuis,
    }
    .heure(maintenant_ms())
}

fn delaissee(c: &Colonie) -> bool {
    moteur::abandon::delaissee(c.etat.donnees(), &c.etat, heure(c))
}

/// Les colons installés sur chaque planète : une colonie délaissée ou retirée de la planète ne compte pas.
pub(crate) async fn colons(c: &mut PgConnection) -> Resultat<BTreeMap<String, u32>> {
    let mut n = BTreeMap::new();
    for colonie in crate::etats_lus::colonies(c, None).await? {
        if colonie.etat.detruite_le.is_none() && !delaissee(&colonie) {
            *n.entry(colonie.planete).or_insert(0) += 1;
        }
    }
    Ok(n)
}

/// Les planètes où un nouveau colon peut s'installer (D1141) ; vide : le serveur est complet.
pub async fn accueillantes(base: &PgPool) -> Resultat<Vec<String>> {
    ouvertes(&mut *base.acquire().await?).await
}

pub(crate) async fn ouvertes(c: &mut PgConnection) -> Resultat<Vec<String>> {
    let colons = occupation(c).await?;
    let r = &moteur::donnees::donnees().metropole.peuplement;
    Ok(r.accueillantes(|p| colons.get(p).copied().unwrap_or(0)))
}

/// Les colons de chaque planète ; D2050 : une planète perdue n'a plus de place pour personne.
async fn occupation(c: &mut PgConnection) -> Resultat<BTreeMap<String, u32>> {
    let mut n = colons(&mut *c).await?;
    let perdues: Vec<String> = sqlx::query_scalar("select planete from planetes_perdues")
        .fetch_all(&mut *c)
        .await?;
    n.extend(perdues.into_iter().map(|p| (p, u32::MAX)));
    Ok(n)
}

/// Les places où s'installer, de la première à la dernière à prendre, avec la colonie à écarter : les places libres (D292) ;
/// s'il n'y en a plus, celles des colonies délaissées, la plus ancienne d'abord.
pub(crate) async fn places(
    c: &mut PgConnection,
    planete: &str,
) -> Resultat<Vec<(u32, Option<Uuid>)>> {
    let colonies = crate::etats_lus::colonies(c, Some(planete)).await?;
    let mut libres: Vec<_> = moteur::donnees::donnees_de(planete)
        .carte
        .emplacements
        .iter()
        .filter(|e| !colonies.iter().any(|c| c.etat.emplacement == e.lieu))
        .collect();
    libres.sort_by_key(|e| e.ordre);
    if !libres.is_empty() {
        return Ok(libres.into_iter().map(|e| (e.lieu, None)).collect());
    }
    let mut laissees: Vec<&Colonie> = colonies
        .iter()
        .filter(|c| c.etat.emplacement > 0 && delaissee(c))
        .collect();
    laissees.sort_by_key(|c| c.etat.vu_le);
    Ok(laissees
        .into_iter()
        .map(|c| (c.etat.emplacement, Some(c.id)))
        .collect())
}

/// Une seule arrivée à la fois, jusqu'à la fin de la transaction : deux colons ne prennent pas la même place.
pub(crate) async fn verrouiller_places(c: &mut PgConnection) -> Resultat<()> {
    sqlx::query("select pg_advisory_xact_lock(hashtext('places'))")
        .execute(c)
        .await?;
    Ok(())
}

/// Prend une place de la planète (`voulue`, sinon la première) ; aucune : elle est pleine. La place reste gardée jusqu'à la
/// fin de la transaction.
pub(crate) async fn prendre_place(
    c: &mut PgConnection,
    planete: &str,
    voulue: Option<u32>,
) -> Resultat<Option<u32>> {
    verrouiller_places(&mut *c).await?;
    for (lieu, occupant) in places(&mut *c, planete).await? {
        if voulue.is_some_and(|v| v != lieu) {
            continue;
        }
        let libre = match occupant {
            Some(id) => ecarter(&mut *c, id).await?,
            None => true,
        };
        if libre {
            return Ok(Some(lieu));
        }
    }
    Ok(None)
}

/// La colonie délaissée cède sa place, si son colon n'est pas en train de revenir.
async fn ecarter(c: &mut PgConnection, id: Uuid) -> Resultat<bool> {
    // « skip locked » : une base occupée est celle d'un colon de retour ; l'attendre pourrait bloquer les deux.
    let ligne: Option<(String, i64, i16, i64)> = sqlx::query_as(
        "select etat::text, decalage_s, vitesse, vitesse_depuis from bases where id = $1 \
         for no key update skip locked",
    )
    .bind(id)
    .fetch_optional(&mut *c)
    .await?;
    let Some((texte, decalage_s, vitesse, vitesse_depuis)) = ligne else {
        return Ok(false);
    };
    let instant = Horloge {
        decalage_s,
        vitesse,
        vitesse_depuis,
    }
    .heure(maintenant_ms());
    let mut etat = lire_etat(&texte)?;
    if !moteur::abandon::delaissee(etat.donnees(), &etat, instant) {
        return Ok(false);
    }
    moteur::temps::avancer_avec(etat.donnees(), &mut etat, instant);
    moteur::abandon::ceder(&mut etat, instant);
    enregistrer(&mut *c, id, &etat).await?;
    Ok(true)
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
    let mut c = etat.base.acquire().await?;
    let colons = colons(&mut c).await?;
    let n = |p: &str| colons.get(p).copied().unwrap_or(0);
    let r = &moteur::donnees::donnees().metropole.peuplement;
    let occupation = occupation(&mut c).await?;
    let prises = |p: &str| occupation.get(p).copied().unwrap_or(0);
    let accueillantes = r.accueillantes(prises);
    let systeme = r.systeme_ouvert(prises);
    let mut planetes = Vec::new();
    for p in systeme.map_or(&[][..], |s| &r.systemes[s]) {
        let accueille = accueillantes.contains(p);
        // Une planète pas encore dans le jeu n'a pas de carte : rien à dire d'elle.
        let ouverte = moteur::donnees::PLANETES_OUVERTES.contains(&p.as_str());
        let arrivee = if accueille && ouverte {
            places(&mut c, p)
                .await?
                .first()
                .and_then(|(lieu, _)| arrivee(p, *lieu))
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
