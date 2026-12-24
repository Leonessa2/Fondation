//! D1820 (Preda, 23/12) : les missiles contre-mesure des structures de l'État (`moteur::contremesures_etat`). Leurs magasins
//! sont à la planète : le serveur les garde, y porte ce que les colons posent, et en retire ce qui part.
//! D1821 : la salve du Lance-missiles d'un Raider qui arrive sur une structure de l'État d'une autre planète.

use std::collections::BTreeMap;

use axum::extract::{Path, State};
use axum::Json;
use moteur::contremesures_etat::{self as regles, DonContremesures, MagasinEtat};
use moteur::donnees::donnees_de;
use moteur::frappes::IssueFrappe;
use moteur::superviseurs::CibleInfra;
use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::maintenant_ms;
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Les missiles contre-mesure d'une structure, par objet.
type Charges = BTreeMap<String, f64>;

/// Ceux de toutes les structures de la planète.
async fn charges(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
) -> Resultat<BTreeMap<String, Charges>> {
    let lignes: Vec<(String, String, f64)> = sqlx::query_as(
        "select structure, objet, nombre from contremesures_etat where planete = $1 and nombre >= 1",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    let mut toutes: BTreeMap<String, Charges> = BTreeMap::new();
    for (structure, objet, nombre) in lignes {
        toutes.entry(structure).or_default().insert(objet, nombre);
    }
    Ok(toutes)
}

/// Une salve, une attaque ou une livraison à la fois sur la planète : le magasin lu est celui qu'on écrit.
async fn verrouiller(connexion: &mut sqlx::PgConnection, planete: &str) -> Resultat<()> {
    sqlx::query("select pg_advisory_xact_lock(hashtext('contremesures:' || $1))")
        .bind(planete)
        .execute(&mut *connexion)
        .await?;
    Ok(())
}

async fn ecrire(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    structure: &str,
    charges: &Charges,
) -> Resultat<()> {
    sqlx::query("delete from contremesures_etat where planete = $1 and structure = $2")
        .bind(planete)
        .bind(structure)
        .execute(&mut *connexion)
        .await?;
    for (objet, nombre) in charges {
        sqlx::query(
            "insert into contremesures_etat (planete, structure, objet, nombre) values ($1, $2, $3, $4)",
        )
        .bind(planete)
        .bind(structure)
        .bind(objet)
        .bind(nombre)
        .execute(&mut *connexion)
        .await?;
    }
    Ok(())
}

/// Les magasins de la planète, vus de ses colons ; un bastion tombé n'en a plus.
pub(crate) async fn magasins(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
) -> Resultat<BTreeMap<String, MagasinEtat>> {
    let mut vus = regles::magasins(donnees_de(planete));
    for (structure, la) in charges(&mut *connexion, planete).await? {
        if let Some(m) = vus.get_mut(&structure) {
            m.charges = la;
        }
    }
    let tombes: Vec<i32> = sqlx::query_scalar(
        "select bastion from bastions where planete = $1 and tombe_le is not null",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    for k in tombes {
        vus.remove(&moteur::front::cible(
            usize::try_from(k).unwrap_or(usize::MAX),
        ));
    }
    Ok(vus)
}

/// Les mêmes pour en poser : verrouillés, et sans les structures tombées ou infestées.
pub(crate) async fn a_garnir(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
) -> Resultat<BTreeMap<String, MagasinEtat>> {
    verrouiller(&mut *connexion, planete).await?;
    let etats = etats(&mut *connexion, planete).await?;
    let mut vus = magasins(&mut *connexion, planete).await?;
    vus.retain(|id, _| etats.get(id).is_some_and(|pct| *pct > 0.0));
    Ok(vus)
}

/// Porte à une structure ce qu'un colon vient d'y poser, et l'inscrit au registre de l'État.
pub(crate) async fn poser(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    base_id: Uuid,
    don: &DonContremesures,
    instant: i64,
) -> Resultat<()> {
    sqlx::query(
        "insert into contremesures_etat (planete, structure, objet, nombre) values ($1, $2, $3, $4) \
         on conflict (planete, structure, objet) do update set nombre = contremesures_etat.nombre + excluded.nombre",
    )
    .bind(planete)
    .bind(&don.structure)
    .bind(&don.objet)
    .bind(don.nombre)
    .execute(&mut *connexion)
    .await?;
    let ligne = moteur::trains_etat::Inscription {
        instant,
        mouvement: moteur::registre::Mouvement::new(
            &don.objet,
            don.nombre,
            moteur::registre::colon(&base_id.to_string()),
            format!("contremesures:{}", don.structure),
            moteur::registre::Cause::LivraisonColon,
        ),
    };
    crate::trains_etat::inscrire(&mut *connexion, planete, &[ligne]).await
}

/// L'état (en %) de toutes les cibles des missiles sur la planète ; 0 : tombée, infestée ou prise par l'Essaim.
async fn etats(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
) -> Resultat<BTreeMap<String, f64>> {
    let ici = donnees_de(planete);
    let t = maintenant_ms().div_euclid(1000);
    let grandes = crate::superviseurs::etats(&mut *connexion, planete, t).await?;
    let mut tous: BTreeMap<String, f64> = moteur::superviseurs::structures(ici)
        .into_iter()
        .zip(grandes)
        .map(|((id, _), e)| (id, if e.hors_service() { 0.0 } else { e.pct }))
        .collect();
    for (id, pct) in crate::infrastructures::etats(&mut *connexion, planete, t).await? {
        tous.insert(moteur::infrastructures::cible(&id), pct);
    }
    // Un bastion que le serveur ne connaît pas encore est neuf ; les coups déjà portés et pas encore comptés le sont ici.
    for k in 0..ici.carte.bastions.len() {
        tous.insert(moteur::front::cible(k), 100.0);
    }
    let bastions: Vec<(i32, f64, bool)> = sqlx::query_as(
        "select b.bastion, b.etat_pct - coalesce((select sum(s.degats) from sabotages s where s.planete = b.planete \
         and s.bastion = b.bastion and s.resolu and not s.applique and s.arrivee_le <= now()), 0), b.tombe_le is not null \
         from bastions b where b.planete = $1",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    for (k, pct, tombe) in bastions {
        let cible = moteur::front::cible(usize::try_from(k).unwrap_or(usize::MAX));
        tous.insert(cible, if tombe { 0.0 } else { pct.max(0.0) });
    }
    tous.retain(|id, _| regles::sorte(ici, id).is_some());
    Ok(tous)
}

/// L'état (en %) d'une de ces cibles, coups déjà portés compris.
pub(crate) async fn etat_de(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    structure: &str,
) -> Resultat<f64> {
    let tous = etats(connexion, planete).await?;
    Ok(tous.get(structure).copied().unwrap_or(100.0))
}

/// D1821 : la flotte attaque la structure : la réserve du système contre-mesure à cet instant, à donner au combat.
pub(crate) async fn armer(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    structure: &str,
    cible: &mut CibleInfra,
) -> Resultat<()> {
    verrouiller(&mut *connexion, planete).await?;
    let m = &donnees_de(planete).flottes.combat.missiles;
    cible.contremesures = charges(&mut *connexion, planete)
        .await?
        .get(structure)
        .map(|c| moteur::contremesures::generations(m, c))
        .unwrap_or_default();
    Ok(())
}

/// Ce que la structure tire contre les missiles de la flotte quitte son magasin.
pub(crate) async fn engager(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    structure: &str,
    (base, flotte): (&moteur::etat::EtatBase, usize),
    cible: &CibleInfra,
    arrivee: i64,
) -> Resultat<()> {
    let n = regles::a_tirer(base.donnees(), base, flotte, cible, arrivee);
    if n == 0 {
        return Ok(());
    }
    let m = &donnees_de(planete).flottes.combat.missiles;
    let mut reste = charges(&mut *connexion, planete)
        .await?
        .remove(structure)
        .unwrap_or_default();
    for _ in 0..n {
        moteur::contremesures::sortir(m, &mut reste);
    }
    ecrire(&mut *connexion, planete, structure, &reste).await
}

/// La réserve gardée dans la ligne d'une attaque partie avant D1827.
pub(crate) fn relire(texte: Option<&str>) -> Vec<u8> {
    texte
        .and_then(|t| serde_json::from_str(t).ok())
        .unwrap_or_default()
}

/// Une structure de l'État vue d'un Raider.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct CibleVue {
    /// `bastion`, `superviseur`, `metropole`, `capitale`, `barrage`, `infrastructure`.
    pub sorte: String,
    /// Le nom d'un bastion, et où il est (la carte d'une autre planète ne le connaît pas).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub bastion: Option<(String, moteur::donnees::Point)>,
    pub etat_pct: f64,
    /// Son système contre-mesure a de quoi tirer.
    pub armee: bool,
}

/// `GET /api/cibles/{planete}` — D1821 : les structures de l'État d'une planète qu'un missile peut viser : leur état, et si
/// leur système contre-mesure est chargé (pas combien : il faut tirer pour le savoir).
pub async fn cibles(
    State(etat): State<Etat>,
    _connecte: Connecte,
    Path(planete): Path<String>,
) -> Resultat<Json<BTreeMap<String, CibleVue>>> {
    if !moteur::donnees::PLANETES_OUVERTES.contains(&planete.as_str()) {
        return Err(ErreurApi::Invalide("planete"));
    }
    let mut connexion = etat.base.acquire().await?;
    let charges = charges(&mut connexion, &planete).await?;
    let etats = etats(&mut connexion, &planete).await?;
    let ici = donnees_de(&planete);
    let vue = |(id, etat_pct): (String, f64)| {
        let vue = CibleVue {
            sorte: regles::sorte(ici, &id).unwrap_or_default().to_string(),
            bastion: moteur::front::bastion_de(&id)
                .and_then(|_| moteur::couvertures::structure(ici, &id)),
            etat_pct,
            armee: etat_pct > 0.0 && charges.contains_key(&id),
        };
        (id, vue)
    };
    Ok(Json(etats.into_iter().map(vue).collect()))
}

/// D1821, D1844 : une salve arrive sur cette structure : ses contre-mesures partent, le reste la touche. Rien si elle est déjà
/// à son plancher.
pub(crate) async fn encaisser(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    structure: &str,
    fiche: &regles::CibleMissile,
    salve: (u8, usize),
    instant: i64,
) -> Resultat<Option<IssueFrappe>> {
    verrouiller(&mut *connexion, planete).await?;
    let etat_pct = etat_de(&mut *connexion, planete, structure).await?;
    if etat_pct <= fiche.plancher_pct {
        return Ok(None);
    }
    let mut magasin = charges(&mut *connexion, planete)
        .await?
        .remove(structure)
        .unwrap_or_default();
    let ici = donnees_de(planete);
    let issue = moteur::frappes::sur_structure(ici, fiche, &mut magasin, etat_pct, salve, instant);
    if issue.contremesures > 0 {
        ecrire(&mut *connexion, planete, structure, &magasin).await?;
    }
    Ok(Some(issue))
}
