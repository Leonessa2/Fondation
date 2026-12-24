//! D1820 (Preda, 23/12) : les missiles contre-mesure des structures de l'État (`moteur::contremesures_etat`). Leurs magasins
//! sont à la planète : le serveur les garde, y porte ce que les colons posent, et en retire ce qui part.
//! D1821 : la salve du Lance-missiles d'un Raider sur une structure de l'État d'une autre planète.

use std::collections::BTreeMap;
use std::time::Duration;

use axum::extract::{Path, State};
use axum::Json;
use moteur::contremesures_etat::{self as regles, DonContremesures, MagasinEtat};
use moteur::donnees::donnees_de;
use moteur::superviseurs::CibleInfra;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::{
    enregistrer, lire_etat, maintenant_ms, regle, temps_reglable, Horloge, ReponseBase,
};
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;
use crate::metiers::ReponseFrappe;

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

/// Une salve du Lance-missiles sur une structure de l'État d'une autre planète.
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeFrappeStructure {
    pub planete: String,
    /// `bastion:3`, `superviseur:1`, `metropole:x`, `capitale`, `infra:x`.
    pub structure: String,
    /// La génération des missiles ; aucune : la plus haute chargée.
    #[serde(default)]
    #[ts(optional)]
    pub generation: Option<u8>,
}

/// `POST /api/frapper-structure` — D1821 : le Raider tire une salve sur une structure de l'État ennemi ; une flotte à lui, en
/// escale là-bas, la lui désigne. PNN l'annonce à la planète, comme un sabotage.
pub async fn frapper(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeFrappeStructure>,
) -> Resultat<Json<ReponseFrappe>> {
    let cle = format!("frapper:{}", connecte.compte_id);
    if !etat.limites.autoriser(&cle, 20, Duration::from_secs(60)) {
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
    // Comme pour raider (D687) et saboter (D817) : il faut être Major.
    if moteur::vue::grade(&base) != moteur::vue::Grade::Major {
        return Err(ErreurApi::Regle("raid_grade".into()));
    }
    let ici = donnees_de(&demande.planete);
    let vise = &demande.structure;
    let fiche = regles::fiche(ici, vise).ok_or(ErreurApi::Invalide("structure"))?;
    verrouiller(&mut transaction, &demande.planete).await?;
    let etat_pct = etats(&mut transaction, &demande.planete)
        .await?
        .get(vise)
        .copied()
        .unwrap_or(100.0);
    let mut magasin = charges(&mut transaction, &demande.planete)
        .await?
        .remove(vise)
        .unwrap_or_default();
    let d = base.donnees();
    let issue = moteur::frappes::tirer_structure(
        d,
        ici,
        &mut base,
        fiche,
        &mut magasin,
        etat_pct,
        demande.generation,
        instant,
    )
    .map_err(regle)?;
    if issue.contremesures > 0 {
        ecrire(&mut transaction, &demande.planete, vise, &magasin).await?;
    }
    let rang = moteur::superviseurs::rang_de(ici, vise);
    // Un coup déjà porté : aucune flotte à faire rentrer (`resolu`) ; un bastion l'encaisse au prochain passage du front.
    sqlx::query(
        "insert into sabotages (attaquant, flotte, planete, superviseur, bastion, infrastructure, arrivee, arrivee_le, \
         degats, resolu) values ($1, 0, $2, $3, $4, $5, $6, now(), $7, true)",
    )
    .bind(id)
    .bind(&demande.planete)
    .bind(rang.and_then(|r| i32::try_from(r).ok()).unwrap_or(-1))
    .bind(moteur::front::bastion_de(vise).and_then(|k| i32::try_from(k).ok()))
    .bind(moteur::infrastructures::de_cible(vise))
    .bind(instant)
    .bind(issue.structure_pct)
    .execute(&mut *transaction)
    .await?;
    let superviseur = rang.filter(|_| vise.starts_with("superviseur:"));
    crate::superviseurs::annoncer(
        &mut transaction,
        &crate::superviseurs::Nouvelle {
            planete: &demande.planete,
            genre: "missiles",
            pillard: &nom,
            origine: &planete,
            superviseur,
            cible: Some(vise),
            defenseur: None,
            dans_s: 0.0,
        },
    )
    .await?;
    let note = moteur::journal::Evenement::StructureFrappee {
        planete: demande.planete.clone(),
        structure: vise.clone(),
        issue: issue.clone(),
    };
    moteur::journal::noter(&mut base, instant, note);
    enregistrer(&mut transaction, id, &base).await?;
    transaction.commit().await?;
    Ok(Json(ReponseFrappe {
        base: ReponseBase {
            nom,
            planete,
            etat: base,
            maintenant: instant,
            vitesse: horloge.vitesse(),
            temps_reglable: temps_reglable(&etat, &connecte),
        },
        issue,
    }))
}
