//! D1714 : un joueur supprime son compte. C'est immédiat et définitif : le compte, sa base et tout ce qui le nomme
//! s'effacent, en une seule transaction.
//!
//! Les autres joueurs n'y perdent rien : leurs flottes parties vers sa base sont rendues, leurs colis reviennent, ses
//! emprunts restent couverts par l'assurance (D1447). Les clés étrangères font le reste (`0095_suppression_compte`).

use std::collections::HashMap;

use axum::extract::State;
use axum::http::header::SET_COOKIE;
use axum::response::{IntoResponse, Response};
use axum::Json;
use moteur::actions::Refus;
use moteur::etat::EtatBase;
use serde::Deserialize;
use sqlx::{PgConnection, PgPool};
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::{enregistrer, lire_etat, maintenant_ms, Horloge};
use crate::comptes::{
    cookie_session, envoyer, limiter, verifier_empreinte, Connecte, FAIT, MDP_MAX, MINUTE,
};
use crate::courrier::mail_compte_supprime;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Combien de fois recommencer quand un autre joueur agit sur la base au même instant.
const ESSAIS: u32 = 3;

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeSuppression {
    /// Le mot de passe du compte, redemandé : une session laissée ouverte ne suffit pas.
    pub mot_de_passe: String,
}

/// `POST /api/compte/supprimer` : efface le compte et ferme la session.
pub async fn supprimer(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeSuppression>,
) -> Resultat<Response> {
    let cle = format!("suppression:{}", connecte.compte_id);
    limiter(&etat, cle, 5, 10 * MINUTE)?;
    let refus = ErreurApi::Refuse("mot_de_passe_incorrect");
    if demande.mot_de_passe.len() > MDP_MAX {
        return Err(refus);
    }
    let empreinte: String = sqlx::query_scalar("select mdp_hash from comptes where id = $1")
        .bind(connecte.compte_id)
        .fetch_one(&etat.base)
        .await?;
    if !verifier_empreinte(&etat, demande.mot_de_passe, empreinte).await? {
        return Err(refus);
    }
    // Les combats dont l'heure est venue se jouent d'abord : chacun garde ce qu'il a gagné.
    crate::raids::resoudre(&etat, connecte.compte_id).await;
    let mut essai = 1;
    while !effacer(&etat.base, connecte.compte_id).await? {
        if essai == ESSAIS {
            return Err(ErreurApi::Indisponible("suppression_a_refaire"));
        }
        essai += 1;
    }
    tracing::info!("un compte supprimé par son joueur");
    // Le compte n'existe plus : un mail qui ne part pas ne change rien.
    let mail = mail_compte_supprime(&connecte.email, &connecte.pseudo);
    let _ = envoyer(&etat, mail).await;
    Ok(([(SET_COOKIE, cookie_session(&etat, "", 0))], Json(FAIT)).into_response())
}

/// Efface le compte. `false` : un autre joueur a agi sur la base entre-temps, rien n'est fait, il faut recommencer.
async fn effacer(base: &PgPool, compte_id: Uuid) -> Resultat<bool> {
    let mut transaction = base.begin().await?;
    let fait = match tout_effacer(&mut transaction, compte_id).await {
        Ok(fait) => fait,
        // Deux transactions qui s'attendent l'une l'autre : PostgreSQL en arrête une.
        Err(Echec::Sql(sqlx::Error::Database(e))) if e.code().as_deref() == Some("40P01") => false,
        Err(Echec::Sql(e)) => return Err(e.into()),
        Err(Echec::Api(e)) => return Err(e),
    };
    if fait {
        transaction.commit().await?;
    }
    Ok(fait)
}

pub(crate) enum Echec {
    Sql(sqlx::Error),
    Api(ErreurApi),
}

impl From<sqlx::Error> for Echec {
    fn from(e: sqlx::Error) -> Self {
        Echec::Sql(e)
    }
}

impl From<ErreurApi> for Echec {
    fn from(e: ErreurApi) -> Self {
        Echec::Api(e)
    }
}

async fn tout_effacer(c: &mut PgConnection, compte_id: Uuid) -> Result<bool, Echec> {
    let moi: Option<(Uuid, String)> =
        sqlx::query_as("select id, nom from bases where compte_id = $1")
            .bind(compte_id)
            .fetch_optional(&mut *c)
            .await?;
    if let Some((id, nom)) = moi {
        let Some(instant) = rendre_les_flottes(&mut *c, id).await? else {
            return Ok(false);
        };
        rendre_les_hordes(&mut *c, compte_id, instant).await?;
        // D1747 : ce que des alliés lui avaient déposé, et qui attendait encore, rentre chez eux.
        crate::depots::rendre(&mut *c, id, true).await?;
        rendre_les_biens(&mut *c, id, instant).await?;
        oublier(&mut *c, id, &nom).await?;
    }
    // Ce qui garde le numéro du compte sans clé étrangère.
    for requete in [
        "delete from couvee_coups where compte_id = $1",
        "delete from desinfection_parts where compte_id = $1",
        "update hordes set reveillee_par = null where reveillee_par = $1",
        "delete from comptes where id = $1",
    ] {
        sqlx::query(requete)
            .bind(compte_id)
            .execute(&mut *c)
            .await?;
    }
    Ok(true)
}

/// Rend aux autres joueurs leurs flottes occupées par cette base : celles qui la raident, celles qui poursuivent l'un des
/// raids où elle est ou l'une de ses attaques sur l'État (D1827), celles qui la couvrent. Rend son heure du jeu ; aucune :
/// un raid ou une attaque vient de partir, à recommencer.
pub(crate) async fn rendre_les_flottes(
    c: &mut PgConnection,
    id: Uuid,
) -> Result<Option<i64>, Echec> {
    // Les raids d'abord, puis les bases dans l'ordre, comme partout (`raids::resoudre_un`).
    let raids: Vec<(i64, Uuid, i32)> = sqlx::query_as(
        "select id, attaquant, flotte from raids where (attaquant = $1 or cible = $1) and not resolu \
         order by id for update",
    )
    .bind(id)
    .fetch_all(&mut *c)
    .await?;
    let attaques: Vec<i64> = sqlx::query_scalar(
        "select id from sabotages where attaquant = $1 and not resolu order by id for update",
    )
    .bind(id)
    .fetch_all(&mut *c)
    .await?;
    // La clé d'une proie : le raid, ou l'attaque en négatif, comme dans `raids::proie`.
    let proies: Vec<i64> = raids
        .iter()
        .map(|r| r.0)
        .chain(attaques.iter().map(|a| -a))
        .collect();
    let poursuites: Vec<(i64, Uuid, i32, String)> = sqlx::query_as(
        "select coalesce(i.raid, -i.sabotage), i.intercepteur, i.flotte, a.nom from interceptions i \
         left join raids r on r.id = i.raid left join sabotages s on s.id = i.sabotage \
         join bases a on a.id = coalesce(r.attaquant, s.attaquant) \
         where coalesce(i.raid, -i.sabotage) = any($1) and not i.resolu order by i.id for update of i",
    )
    .bind(&proies)
    .fetch_all(&mut *c)
    .await?;
    let couvreurs: Vec<(Uuid, i32)> =
        sqlx::query_as("select couvreur, flotte from couvertures where cible = $1")
            .bind(id)
            .fetch_all(&mut *c)
            .await?;
    let mut ids = vec![id];
    ids.extend(raids.iter().map(|r| r.1));
    ids.extend(poursuites.iter().map(|p| p.1));
    ids.extend(couvreurs.iter().map(|k| k.0));
    let lignes: Vec<(Uuid, String, i64, i16, i64)> = sqlx::query_as(
        "select id, etat::text, decalage_s, vitesse, vitesse_depuis from bases where id = any($1) \
         order by id for update",
    )
    .bind(&ids)
    .fetch_all(&mut *c)
    .await?;
    // La base est verrouillée : plus rien ne part d'elle, ni vers elle. Ce qui est parti juste avant se voit ici.
    let encore: i64 = sqlx::query_scalar(
        "select (select count(*) from raids where (attaquant = $1 or cible = $1) and not resolu) \
         + (select count(*) from sabotages where attaquant = $1 and not resolu)",
    )
    .bind(id)
    .fetch_one(&mut *c)
    .await?;
    if usize::try_from(encore).ok() != Some(proies.len()) {
        return Ok(None);
    }
    let mut instant = 0;
    let mut autres: HashMap<Uuid, (EtatBase, i64)> = HashMap::new();
    for (autre, texte, decalage_s, vitesse, vitesse_depuis) in lignes {
        let heure = Horloge {
            decalage_s,
            vitesse,
            vitesse_depuis,
        }
        .heure(maintenant_ms());
        if autre == id {
            instant = heure;
            continue;
        }
        let mut etat = lire_etat(&texte)?;
        moteur::temps::avancer_avec(etat.donnees(), &mut etat, heure);
        autres.insert(autre, (etat, heure));
    }
    let numero = |n: i32| usize::try_from(n).unwrap_or(usize::MAX);
    let ici = id.to_string();
    for (_, attaquant, flotte) in &raids {
        let Some((etat, heure)) = autres.get_mut(attaquant) else {
            continue;
        };
        let n = numero(*flotte);
        let vers_ici = etat
            .flottes
            .get(n)
            .and_then(|f| f.saut.as_ref())
            .and_then(|s| s.raid.as_ref())
            .filter(|r| r.base == ici)
            .map(|r| r.demi_tour.is_some());
        match vers_ici {
            // Elle rentrait déjà.
            Some(true) => moteur::raids::rentrer(etat, n),
            Some(false) => moteur::raids::annuler(etat, n, *heure),
            None => {}
        }
    }
    for (proie, intercepteur, flotte, pillard) in &poursuites {
        let Some((etat, heure)) = autres.get_mut(intercepteur) else {
            continue;
        };
        let n = numero(*flotte);
        let suit = etat
            .flottes
            .get(n)
            .and_then(|f| f.poursuite.as_ref())
            .is_some_and(|p| p.raid == *proie);
        if suit {
            moteur::interceptions::semee(etat, n, pillard, *heure);
        }
    }
    for (couvreur, flotte) in &couvreurs {
        let garde = autres
            .get_mut(couvreur)
            .and_then(|(etat, _)| etat.flottes.get_mut(numero(*flotte)))
            .filter(|f| f.couverture.as_ref().is_some_and(|k| k.base == ici));
        if let Some(f) = garde {
            f.couverture = None;
        }
    }
    for (autre, (etat, _)) in &autres {
        enregistrer(&mut *c, *autre, etat).await?;
    }
    Ok(Some(instant))
}

/// Les hordes en marche vers cette base rentrent à leur couvée : l'Essaim ne perd pas ses unités.
pub(crate) async fn rendre_les_hordes(
    c: &mut PgConnection,
    compte_id: Uuid,
    instant: i64,
) -> Result<(), Echec> {
    let hordes: Vec<(i64, String, i32, String, i64, i64)> = sqlx::query_as(
        "delete from hordes where cible = $1 returning id, planete, ruche, unites::text, depart, arrivee",
    )
    .bind(format!("base:{compte_id}"))
    .fetch_all(&mut *c)
    .await?;
    for (id, planete, ruche, unites, depart, arrivee) in hordes {
        if arrivee <= instant {
            continue;
        }
        let n = moteur::hordes::total(&crate::hordes::lire_unites(&unites)) as f64;
        let retour = instant + (instant - depart).max(0);
        crate::hordes::rendre(&mut *c, &planete, ruche, id, (n, n), retour, instant).await?;
    }
    Ok(())
}

/// Le fret, les courses, les prêts, les drapeaux : ce que d'autres joueurs lui ont confié leur revient.
async fn rendre_les_biens(c: &mut PgConnection, id: Uuid, instant: i64) -> Result<(), Echec> {
    for requete in [
        // Ses envois que personne n'a pris disparaissent ; ceux qu'on lui adressait reviennent à qui les a envoyés.
        "delete from fret_envois where expediteur = $1 and arrivee is null",
        "update fret_envois set destinataire = expediteur where destinataire = $1 and expediteur is not null",
        // L'assurance du prêteur compte à partir d'ici (`prets::assurer`).
        "update prets_traders set parti_le = now() where emprunteur = $1",
        // Les drapeaux qu'il avait pris rentrent chez leurs colons (D699).
        "update drapeaux set detenteur = colon, flotte = null, pris_le = null where detenteur = $1",
        // Ses flottes encore en route vers une structure de l'État ne frapperont pas.
        "delete from sabotages where attaquant = $1 and not resolu",
    ] {
        sqlx::query(requete).bind(id).execute(&mut *c).await?;
    }
    perdre_les_colis_portes(c, id, instant).await
}

pub(crate) async fn perdre_les_colis_portes(
    c: &mut PgConnection,
    id: Uuid,
    instant: i64,
) -> Result<(), Echec> {
    // Les colis que ses flottes portaient à la gare (D959) sont perdus avec elles.
    let portes: Vec<Uuid> = sqlx::query_scalar(
        "update courses k set etat = 'perdue', paye = true from colis c \
         where c.id = k.colis and c.etat = 'vers_gare' and k.expediteur = $1 and k.etat = 'depot' \
         and k.flotte is not null and k.depose_le >= $2 returning k.colis",
    )
    .bind(id)
    .bind(crate::courses::PAS_ENCORE)
    .fetch_all(&mut *c)
    .await?;
    for colis in portes {
        let t = crate::colis::Transition {
            colis,
            depuis: &["vers_gare"],
            vers: "perdu",
            lieu: "route",
            evenement: "perdu_en_route",
            acteur: None,
            instant,
            detail: "",
        };
        crate::colis::transition(&mut *c, &t, Refus::ColisAbsent).await?;
    }
    Ok(())
}

/// Son nom et son numéro quittent les registres que tout le monde lit. Les journaux des autres joueurs gardent leurs
/// derniers messages : ils s'effacent d'eux-mêmes (50 au plus).
async fn oublier(c: &mut PgConnection, id: Uuid, nom: &str) -> Result<(), Echec> {
    // Jusqu'à la fin de cette transaction, les registres figés se laissent corriger (migration 0095).
    sqlx::query("select set_config('fondation.suppression_compte', 'oui', true)")
        .execute(&mut *c)
        .await?;
    for requete in [
        "update colis set acteur = nullif(acteur, $1), \
         detail = case when detail = $2 then 'colon' else detail end where acteur = $1 or detail = $2",
        "update colis_historique set acteur = nullif(acteur, $1), \
         detail = case when detail = $2 then 'colon' else detail end where acteur = $1 or detail = $2",
    ] {
        sqlx::query(requete)
            .bind(id)
            .bind(format!("colon {nom}"))
            .execute(&mut *c)
            .await?;
    }
    for requete in [
        "delete from nouvelles where pillard = $1",
        "update nouvelles set defenseur = null where defenseur = $1",
        // D1829 : l'opération de la semaine garde le geste, sans le nom de l'adversaire ou du colon aidé.
        "update gestes_operation set contre = null where contre = $1",
    ] {
        sqlx::query(requete).bind(nom).execute(&mut *c).await?;
    }
    Ok(())
}
