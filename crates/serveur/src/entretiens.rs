//! D1861 : le contrat d'entretien, côté serveur : qui prend des clients, qui a signé avec qui, et l'entretien lui-même, fait
//! chaque minute pour les flottes rentrées. Les règles sont dans `moteur::entretiens`.

use std::time::Duration;

use axum::extract::State;
use axum::Json;
use moteur::depannages::BesoinsDepannage;
use moteur::entretiens::{attend, clients_max, entretenir, signer as signer_etat};
use moteur::etat::{EtatBase, TUTO_LIBRE};
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::{enregistrer, lire_etat, ma_base, maintenant_ms, Horloge, ReponseBase};
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;
use crate::etats_lus::Colonie;
use crate::raids::LigneBase;

/// Un contrat vu par l'un des deux : l'autre, et sa fin (heure réelle, secondes).
#[derive(Serialize, TS)]
#[ts(export)]
pub struct ContratEntretien {
    pub base: String,
    #[ts(type = "number")]
    pub jusqu_a: i64,
    /// Chez le Logistic : ce que les flottes rentrées de ce client attendent encore.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub attend: Option<BesoinsDepannage>,
}

/// Un Logistic qui a encore de la place pour un client.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct OffreEntretien {
    pub base: String,
    pub places: usize,
}

/// `GET /api/entretiens`.
#[derive(Default, Serialize, TS)]
#[ts(export)]
pub struct ReponseEntretiens {
    /// Le contrat de ce colon, avec le Logistic qui entretient ses flottes.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub contrat: Option<ContratEntretien>,
    /// Sans contrat : les Logistic de sa planète qui prennent des clients.
    pub offres: Vec<OffreEntretien>,
    /// Pour un Logistic : ses clients, et combien il peut en avoir.
    pub clients: Vec<ContratEntretien>,
    pub clients_max: usize,
}

/// Signer avec le Logistic de cette base.
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeEntretien {
    pub base: String,
}

fn limiter(etat: &Etat, connecte: &Connecte) -> Resultat<()> {
    let cle = format!("entretiens:{}", connecte.compte_id);
    if etat.limites.autoriser(&cle, 60, Duration::from_secs(60)) {
        Ok(())
    } else {
        Err(ErreurApi::TropDeDemandes)
    }
}

/// L'état de cette colonie à cette heure (une copie : rien n'est gardé).
fn a_l_heure(c: &Colonie) -> (EtatBase, i64) {
    let instant = Horloge {
        decalage_s: c.decalage_s,
        vitesse: c.vitesse,
        vitesse_depuis: c.vitesse_depuis,
    }
    .heure(maintenant_ms());
    let mut etat = EtatBase::clone(&c.etat);
    moteur::temps::avancer_avec(etat.donnees(), &mut etat, instant);
    (etat, instant)
}

async fn nombre_de_clients(c: &mut PgConnection, logistic: Uuid) -> Resultat<usize> {
    let n: i64 = sqlx::query_scalar(
        "select count(*) from entretiens where logistic = $1 and jusqu_a > now()",
    )
    .bind(logistic)
    .fetch_one(c)
    .await?;
    Ok(usize::try_from(n).unwrap_or(0))
}

/// `GET /api/entretiens` — le contrat de ce colon, les Logistic qui prennent des clients, et ses clients s'il en est un.
pub async fn lire(
    State(etat): State<Etat>,
    connecte: Connecte,
) -> Resultat<Json<ReponseEntretiens>> {
    let mut c = etat.base.acquire().await?;
    let mut reponse = ReponseEntretiens::default();
    let Some(moi) = crate::etats_lus::du_joueur(&mut c, connecte.compte_id).await? else {
        return Ok(Json(reponse));
    };
    let contrat: Option<(String, i64)> = sqlx::query_as(
        "select b.nom, extract(epoch from e.jusqu_a)::bigint from entretiens e \
         join bases b on b.id = e.logistic where e.client = $1 and e.jusqu_a > now()",
    )
    .bind(moi.id)
    .fetch_optional(&mut *c)
    .await?;
    reponse.contrat = contrat.map(|(base, jusqu_a)| ContratEntretien {
        base,
        jusqu_a,
        attend: None,
    });
    if moi.etat.ligue == Some(moteur::types::Ligue::Logistic) {
        reponse.clients_max = clients_max(moi.etat.donnees(), &moi.etat);
        let clients: Vec<(Uuid, i64)> = sqlx::query_as(
            "select client, extract(epoch from jusqu_a)::bigint from entretiens \
             where logistic = $1 and jusqu_a > now() order by signe_le",
        )
        .bind(moi.id)
        .fetch_all(&mut *c)
        .await?;
        for (id, jusqu_a) in clients {
            let client = crate::etats_lus::de_la_base(&mut c, id).await?;
            let (a_jour, _) = a_l_heure(&client);
            reponse.clients.push(ContratEntretien {
                base: client.nom,
                jusqu_a,
                attend: attend(a_jour.donnees(), &a_jour),
            });
        }
    } else if reponse.contrat.is_none() && moi.etat.tutoriel >= TUTO_LIBRE {
        let colonies = crate::etats_lus::colonies(&mut c, Some(&moi.planete)).await?;
        for l in colonies
            .iter()
            .filter(|l| l.id != moi.id && l.etat.entretien_ouvert)
        {
            let max = clients_max(l.etat.donnees(), &l.etat);
            let places = max.saturating_sub(nombre_de_clients(&mut c, l.id).await?);
            if places > 0 {
                reponse.offres.push(OffreEntretien {
                    base: l.nom.clone(),
                    places,
                });
            }
        }
    }
    Ok(Json(reponse))
}

/// `POST /api/entretiens/signer` — un contrat d'une semaine avec ce Logistic. Rend la base du client.
pub async fn signer(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeEntretien>,
) -> Resultat<Json<ReponseBase>> {
    limiter(&etat, &connecte)?;
    let mut transaction = etat.base.begin().await?;
    // Les deux bases, toujours dans le même ordre ; les places du Logistic ne bougent plus.
    let ids: Vec<(Uuid,)> = sqlx::query_as(
        "select id from bases where compte_id = $1 or nom = $2 order by id for update",
    )
    .bind(connecte.compte_id)
    .bind(&demande.base)
    .fetch_all(&mut *transaction)
    .await?;
    let mut moi = ma_base(&mut transaction, connecte.compte_id).await?;
    let autre = ids
        .iter()
        .map(|x| x.0)
        .find(|id| *id != moi.id)
        .ok_or(ErreurApi::Invalide("base"))?;
    let logistic = crate::etats_lus::de_la_base(&mut transaction, autre).await?;
    if moi.etat.tutoriel < TUTO_LIBRE || logistic.planete != moi.planete {
        return Err(ErreurApi::Invalide("base"));
    }
    let max = clients_max(logistic.etat.donnees(), &logistic.etat);
    if !logistic.etat.entretien_ouvert || nombre_de_clients(&mut transaction, autre).await? >= max {
        return Err(ErreurApi::Regle("entretien_complet".into()));
    }
    let jours = moi.etat.donnees().metiers.logistic.entretien.jours;
    let fait = sqlx::query(
        "insert into entretiens (client, logistic, jusqu_a) values ($1, $2, now() + make_interval(days => $3)) \
         on conflict (client) do update set logistic = excluded.logistic, signe_le = now(), jusqu_a = excluded.jusqu_a \
         where entretiens.jusqu_a <= now()",
    )
    .bind(moi.id)
    .bind(autre)
    .bind(i32::try_from(jours).unwrap_or(7))
    .execute(&mut *transaction)
    .await?;
    if fait.rows_affected() == 0 {
        return Err(ErreurApi::Regle("entretien_signe".into()));
    }
    signer_etat(&mut moi.etat);
    enregistrer(&mut transaction, moi.id, &moi.etat).await?;
    transaction.commit().await?;
    Ok(moi.reponse(&etat, &connecte))
}

/// `POST /api/entretiens/rompre` — le client met fin à son contrat.
pub async fn rompre(
    State(etat): State<Etat>,
    connecte: Connecte,
) -> Resultat<Json<ReponseEntretiens>> {
    limiter(&etat, &connecte)?;
    sqlx::query(
        "delete from entretiens where client in (select id from bases where compte_id = $1)",
    )
    .bind(connecte.compte_id)
    .execute(&etat.base)
    .await?;
    lire(State(etat), connecte).await
}

/// Chaque minute : les contrats finis s'en vont, et les flottes rentrées sont remises en état. Rend le nombre d'entretiens faits.
pub async fn avancer(base: &PgPool) -> Resultat<usize> {
    sqlx::query("delete from entretiens where jusqu_a <= now()")
        .execute(base)
        .await?;
    let contrats: Vec<(Uuid, Uuid)> =
        sqlx::query_as("select client, logistic from entretiens order by signe_le")
            .fetch_all(base)
            .await?;
    let mut faits = 0;
    for (client, logistic) in contrats {
        match un_contrat(base, client, logistic).await {
            Ok(true) => faits += 1,
            Ok(false) => {}
            Err(erreur) => tracing::error!("entretien de {client} : {erreur:?}"),
        }
    }
    Ok(faits)
}

async fn un_contrat(base: &PgPool, client: Uuid, logistic: Uuid) -> Resultat<bool> {
    // D'abord sur des copies : le plus souvent il n'y a rien à faire, et personne n'est verrouillé.
    {
        let mut c = base.acquire().await?;
        let (mut l, instant) = a_l_heure(&crate::etats_lus::de_la_base(&mut c, logistic).await?);
        let (mut x, _) = a_l_heure(&crate::etats_lus::de_la_base(&mut c, client).await?);
        if !entretenir(x.donnees(), (&mut l, ""), (&mut x, ""), instant) {
            return Ok(false);
        }
    }
    let mut transaction = base.begin().await?;
    let lignes: Vec<LigneBase> = sqlx::query_as(
        "select id, compte_id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
         from bases where id = $1 or id = $2 order by id for update",
    )
    .bind(client)
    .bind(logistic)
    .fetch_all(&mut *transaction)
    .await?;
    let trouver = |id: Uuid| {
        lignes
            .iter()
            .find(|l| l.0 == id)
            .ok_or(ErreurApi::Introuvable)
    };
    let (ligne_x, ligne_l) = (trouver(client)?, trouver(logistic)?);
    let ouvrir = |l: &LigneBase| -> Resultat<(EtatBase, i64)> {
        let instant = Horloge {
            decalage_s: l.5,
            vitesse: l.6,
            vitesse_depuis: l.7,
        }
        .heure(maintenant_ms());
        let mut etat = lire_etat(&l.4)?;
        moteur::temps::avancer_avec(etat.donnees(), &mut etat, instant);
        Ok((etat, instant))
    };
    let (mut x, _) = ouvrir(ligne_x)?;
    let (mut l, instant) = ouvrir(ligne_l)?;
    if !entretenir(
        x.donnees(),
        (&mut l, &ligne_l.2),
        (&mut x, &ligne_x.2),
        instant,
    ) {
        return Ok(false);
    }
    enregistrer(&mut transaction, client, &x).await?;
    enregistrer(&mut transaction, logistic, &l).await?;
    transaction.commit().await?;
    Ok(true)
}
