//! La bourse de fret et le train de la ligue Logistic (D945).
//!
//! Un colon dépose un envoi pour un autre colon de la planète : la marchandise quitte son Entrepôt (déposée à la gare
//! la plus proche de sa base) et il paie d'avance le prix qu'il offre. Un Logistic dont le train est en service prend
//! l'envoi : il touche le prix, son train file d'une gare à l'autre. Personne ne l'a pris dans le délai : les
//! Superviseurs finissent la course, plus lentement, et le prix va au Trésor public. Arrivé, l'envoi attend à la gare
//! la plus proche de la base du destinataire, qui le fait chercher (un cargo, un Quai). Un Logistic envoie aussi ses
//! propres marchandises avec son train, sans prix.

use std::time::Duration;

use axum::extract::State;
use axum::Json;
use moteur::actions::Refus;
use moteur::donnees::Donnees;
use moteur::etat::EtatBase;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::{
    enregistrer, lire_etat, ma_base, maintenant_ms, mouvement_tresor, regle, Horloge, ReponseBase,
};
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Un envoi tel que le colon le voit.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct EnvoiFret {
    pub id: String,
    /// Vide si l’expéditeur a supprimé son compte (D1714).
    pub expediteur: String,
    /// Vide pour un envoi à un bastion.
    pub destinataire: String,
    /// D947 : le bastion qu'il ravitaille.
    #[ts(type = "number | null")]
    pub bastion: Option<usize>,
    pub objet: String,
    pub quantite: f64,
    pub poids_kg: f64,
    #[ts(type = "number")]
    pub prix_tx: i64,
    /// La fin du délai laissé à la bourse.
    #[ts(type = "number")]
    pub limite: i64,
    pub gare_depart: String,
    pub gare_arrivee: String,
    /// Le Logistic qui l'a pris (aucun : à la bourse, ou fini par les Superviseurs).
    pub transporteur: Option<String>,
    /// Son arrivée en gare (aucune : encore à la bourse).
    #[ts(type = "number | null")]
    pub arrivee: Option<i64>,
    /// Fini par les Superviseurs.
    pub par_etat: bool,
    pub de_moi: bool,
    pub pour_moi: bool,
    pub par_moi: bool,
}

/// La bourse de fret de la planète, vue par un colon.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct Fret {
    #[ts(type = "number")]
    pub maintenant: i64,
    /// La gare la plus proche de sa base.
    pub gare: Option<String>,
    /// Les envois encore à la bourse, ceux qu'il a envoyés, ceux pour lui, ceux que son train porte.
    pub envois: Vec<EnvoiFret>,
    /// Les colons de la planète, pour choisir un destinataire.
    pub colons: Vec<String>,
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeEnvoi {
    pub objet: String,
    pub quantite: f64,
    pub destinataire: String,
    #[ts(type = "number")]
    pub prix_tx: i64,
    /// Le délai laissé à la bourse, en heures réelles (un de ceux des règles).
    pub delai_h: u32,
    /// Un Logistic l'envoie lui-même, avec son train, sans prix.
    #[serde(default)]
    pub moi_meme: bool,
    /// D947 : pour un bastion (son rang) au lieu d'un colon.
    #[serde(default)]
    #[ts(optional)]
    pub bastion: Option<usize>,
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeFret {
    pub envoi: String,
}

fn limite_fret(etat: &Etat, connecte: &Connecte) -> Resultat<()> {
    let cle = format!("fret:{}", connecte.compte_id);
    if etat.limites.autoriser(&cle, 30, Duration::from_secs(60)) {
        Ok(())
    } else {
        Err(ErreurApi::TropDeDemandes)
    }
}

fn identifiant(texte: &str) -> Resultat<Uuid> {
    Uuid::parse_str(texte).map_err(|_| ErreurApi::Invalide("envoi"))
}

/// Les envois que personne n'a pris dans le délai : les Superviseurs les finissent, le prix va au Trésor public.
async fn echoir(
    connexion: &mut sqlx::PgConnection,
    d: &Donnees,
    planete: &str,
    instant: i64,
) -> Resultat<()> {
    type Echu = (
        Uuid,
        String,
        String,
        i64,
        i64,
        Option<i32>,
        String,
        f64,
        i64,
        Uuid,
    );
    let echus: Vec<Echu> = sqlx::query_as(
        "select f.id, f.gare_depart, f.gare_arrivee, f.limite, f.prix_tx, f.bastion, f.objet, f.quantite, \
         f.cree_le, b.compte_id from fret_envois f join bases b on b.id = f.expediteur \
         where f.planete = $1 and f.arrivee is null and f.limite <= $2 for update of f",
    )
    .bind(planete)
    .bind(instant)
    .fetch_all(&mut *connexion)
    .await?;
    let mut tresor = 0;
    for (id, de, vers, limite, prix_tx, bastion, objet, quantite, cree_le, compte) in echus {
        let arrivee = limite + moteur::fret::duree_relais_s(d, &de, &vers);
        sqlx::query("update fret_envois set arrivee = $2, par_etat = true where id = $1")
            .bind(id)
            .bind(arrivee)
            .execute(&mut *connexion)
            .await?;
        tresor += prix_tx;
        // D947 : pour un bastion, les Superviseurs le livrent ; la prime est à l'expéditeur.
        if let Some(b) = bastion.and_then(|b| usize::try_from(b).ok()) {
            let l = moteur::fret::livraison_envoi(
                d,
                b,
                &objet,
                quantite,
                cree_le,
                arrivee,
                moteur::front::Voie::Superviseur,
            );
            crate::front::inscrire_livraison(&mut *connexion, planete, compte, &l).await?;
        }
    }
    // D947 : un envoi livré à un bastion n'a plus rien à attendre.
    sqlx::query(
        "delete from fret_envois where planete = $1 and bastion is not null and arrivee <= $2",
    )
    .bind(planete)
    .bind(instant)
    .execute(&mut *connexion)
    .await?;
    if tresor > 0 {
        mouvement_tresor(connexion, planete, tresor).await?;
    }
    Ok(())
}

/// `GET /api/fret` — la bourse de fret de la planète (D945).
pub async fn fret(State(etat): State<Etat>, connecte: Connecte) -> Resultat<Json<Fret>> {
    let mut transaction = etat.base.begin().await?;
    let moi: Option<(Uuid, String, String, i64, i16, i64)> = sqlx::query_as(
        "select id, planete, etat::text, decalage_s, vitesse, vitesse_depuis from bases where compte_id = $1",
    )
    .bind(connecte.compte_id)
    .fetch_optional(&mut *transaction)
    .await?;
    let (id, planete, texte, decalage_s, vitesse, vitesse_depuis) =
        moi.ok_or(ErreurApi::Introuvable)?;
    let instant = Horloge {
        decalage_s,
        vitesse,
        vitesse_depuis,
    }
    .heure(maintenant_ms());
    let d = moteur::donnees::donnees_de(&planete);
    echoir(&mut transaction, d, &planete, instant).await?;
    type Ligne = (
        Uuid,
        Option<String>,
        Option<String>,
        String,
        f64,
        f64,
        i64,
        i64,
        // Les deux gares, séparées par une espace (sqlx lit 16 colonnes au plus).
        String,
        Option<String>,
        Option<i64>,
        bool,
        Option<Uuid>,
        Option<Uuid>,
        Option<Uuid>,
        Option<i32>,
    );
    let lignes: Vec<Ligne> = sqlx::query_as(
        "select f.id, e.nom, r.nom, f.objet, f.quantite, f.poids_kg, f.prix_tx, f.limite, \
         f.gare_depart || ' ' || f.gare_arrivee, t.nom, f.arrivee, f.par_etat, f.expediteur, f.destinataire, f.transporteur, f.bastion \
         from fret_envois f left join bases e on e.id = f.expediteur left join bases r on r.id = f.destinataire \
         left join bases t on t.id = f.transporteur \
         where f.planete = $1 and (f.arrivee is null or f.expediteur = $2 or f.destinataire = $2 \
         or (f.transporteur = $2 and f.arrivee > $3)) \
         order by f.limite limit 300",
    )
    .bind(&planete)
    .bind(id)
    .bind(instant)
    .fetch_all(&mut *transaction)
    .await?;
    let colons: Vec<String> = sqlx::query_scalar(
        "select nom from bases where planete = $1 and id <> $2 order by lower(nom) limit 500",
    )
    .bind(&planete)
    .bind(id)
    .fetch_all(&mut *transaction)
    .await?;
    transaction.commit().await?;
    let base = lire_etat(&texte)?;
    let envois = lignes
        .into_iter()
        .map(|l| {
            let (depart, arrivee_gare) = match l.8.split_once(' ') {
                Some((x, y)) => (x.to_string(), y.to_string()),
                None => (String::new(), String::new()),
            };
            (l, depart, arrivee_gare)
        })
        .map(|(l, gare_depart, gare_arrivee)| EnvoiFret {
            id: l.0.to_string(),
            expediteur: l.1.unwrap_or_default(),
            destinataire: l.2.unwrap_or_default(),
            bastion: l.15.and_then(|b| usize::try_from(b).ok()),
            objet: l.3,
            quantite: l.4,
            poids_kg: l.5,
            prix_tx: l.6,
            limite: l.7,
            gare_depart,
            gare_arrivee,
            transporteur: l.9,
            arrivee: l.10,
            par_etat: l.11,
            de_moi: l.12 == Some(id),
            pour_moi: l.13 == Some(id),
            par_moi: l.14 == Some(id),
        })
        .collect();
    Ok(Json(Fret {
        maintenant: instant,
        gare: moteur::fret::gare_proche(d, base.position(d)),
        envois,
        colons,
    }))
}

fn gare_de(d: &Donnees, base: &EtatBase) -> Resultat<String> {
    moteur::fret::gare_proche(d, base.position(d)).ok_or(ErreurApi::Invalide("gare"))
}

/// `POST /api/fret/envoyer` — déposer un envoi à la bourse, ou l'envoyer soi-même avec son train (D945).
pub async fn envoyer(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeEnvoi>,
) -> Resultat<Json<ReponseBase>> {
    limite_fret(&etat, &connecte)?;
    let mut transaction = etat.base.begin().await?;
    let mut moi = ma_base(&mut transaction, connecte.compte_id).await?;
    let d = moteur::donnees::donnees_de(&moi.planete);
    let r = &d.ligues.train;
    if !r.delais_h.contains(&demande.delai_h) {
        return Err(regle(Refus::DemandeInvalide));
    }
    let deja: i64 = sqlx::query_scalar("select count(*) from fret_envois where expediteur = $1")
        .bind(moi.id)
        .fetch_one(&mut *transaction)
        .await?;
    if deja >= r.envois_max as i64 {
        return Err(regle(Refus::TropDAnnonces));
    }
    // D950 : Preda revoit D947 (« ce n'est pas le rôle des Traders, de la bourse ») : le front ne passe plus par
    // la bourse. Seul le Logistic ravitaille encore un bastion avec son propre train (D946).
    if demande.bastion.is_some() && !demande.moi_meme {
        return Err(regle(Refus::DemandeInvalide));
    }
    let gare_depart = gare_de(d, &moi.etat)?;
    let (destinataire, gare_arrivee) = match demande.bastion {
        // D947 : pour un bastion, sa gare est celle du Superviseur le plus proche.
        Some(b) => {
            moteur::fret::pour_bastion(
                d,
                &moi.etat,
                b,
                &demande.objet,
                demande.quantite,
                moi.instant,
            )
            .map_err(regle)?;
            let gare = moteur::fret::gare_bastion(d, b).ok_or(ErreurApi::Invalide("bastion"))?;
            (None, gare)
        }
        None => {
            let cible: Option<(Uuid, String)> = sqlx::query_as(
                "select id, etat::text from bases where planete = $1 and lower(nom) = lower($2) and id <> $3",
            )
            .bind(&moi.planete)
            .bind(demande.destinataire.trim())
            .bind(moi.id)
            .fetch_optional(&mut *transaction)
            .await?;
            let (id, texte) = cible.ok_or_else(|| regle(Refus::DestinataireInconnu))?;
            (Some(id), gare_de(d, &lire_etat(&texte)?)?)
        }
    };
    // D947 : un Logistic qui ravitaille lui-même un bastion avec son train (D946), sans passer par la bourse.
    if let (true, Some(b)) = (demande.moi_meme, demande.bastion) {
        let de = |o: &str| {
            if demande.objet == o {
                demande.quantite
            } else {
                0.0
            }
        };
        moteur::fret::livrer_bastion(
            d,
            &mut moi.etat,
            b,
            de("munitions_normale"),
            de("carburant"),
            de("plaque"),
            moi.instant,
        )
        .map_err(regle)?;
        enregistrer(&mut transaction, moi.id, &moi.etat).await?;
        transaction.commit().await?;
        return Ok(moi.reponse(&etat, &connecte));
    }
    let prix_tx = if demande.moi_meme { 0 } else { demande.prix_tx };
    moteur::fret::envoyer(d, &mut moi.etat, &demande.objet, demande.quantite, prix_tx)
        .map_err(regle)?;
    let (transporteur, arrivee) = if demande.moi_meme {
        let arrivee = moteur::fret::prendre_envoi(
            d,
            &mut moi.etat,
            &gare_depart,
            &gare_arrivee,
            &demande.objet,
            demande.quantite,
            moi.instant,
        )
        .map_err(regle)?;
        (Some(moi.id), Some(arrivee))
    } else {
        (None, None)
    };
    // Le délai est en heures réelles ; l'heure du jeu de la base compte en secondes.
    let limite = moi.instant + i64::from(demande.delai_h) * 3600;
    sqlx::query(
        "insert into fret_envois (planete, expediteur, destinataire, objet, quantite, poids_kg, prix_tx, \
         cree_le, limite, gare_depart, gare_arrivee, transporteur, arrivee, bastion) \
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)",
    )
    .bind(&moi.planete)
    .bind(moi.id)
    .bind(destinataire)
    .bind(&demande.objet)
    .bind(demande.quantite)
    .bind(moteur::fret::poids_kg(d, &demande.objet, demande.quantite))
    .bind(prix_tx)
    .bind(moi.instant)
    .bind(limite)
    .bind(&gare_depart)
    .bind(&gare_arrivee)
    .bind(transporteur)
    .bind(arrivee)
    .bind(demande.bastion.and_then(|b| i32::try_from(b).ok()))
    .execute(&mut *transaction)
    .await?;
    if let Some(vers) = destinataire {
        let don = std::collections::BTreeMap::from([(demande.objet.clone(), demande.quantite)]);
        crate::surveillance::noter_objets(&mut transaction, d, (moi.id, vers), "fret", don.iter())
            .await?;
    }
    enregistrer(&mut transaction, moi.id, &moi.etat).await?;
    transaction.commit().await?;
    Ok(moi.reponse(&etat, &connecte))
}

/// `POST /api/fret/annuler` — reprendre un envoi encore à la bourse : marchandise et prix reviennent (D945).
pub async fn annuler(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeFret>,
) -> Resultat<Json<ReponseBase>> {
    limite_fret(&etat, &connecte)?;
    let envoi = identifiant(&demande.envoi)?;
    let mut transaction = etat.base.begin().await?;
    let mut moi = ma_base(&mut transaction, connecte.compte_id).await?;
    let d = moteur::donnees::donnees_de(&moi.planete);
    echoir(&mut transaction, d, &moi.planete, moi.instant).await?;
    let repris: Option<(String, f64, i64)> = sqlx::query_as(
        "delete from fret_envois where id = $1 and expediteur = $2 and arrivee is null \
         returning objet, quantite, prix_tx",
    )
    .bind(envoi)
    .bind(moi.id)
    .fetch_optional(&mut *transaction)
    .await?;
    let (objet, quantite, prix_tx) = repris.ok_or_else(|| regle(Refus::EnvoiParti))?;
    moteur::fret::annuler(&mut moi.etat, &objet, quantite, prix_tx);
    enregistrer(&mut transaction, moi.id, &moi.etat).await?;
    transaction.commit().await?;
    Ok(moi.reponse(&etat, &connecte))
}

/// `POST /api/fret/prendre` — un Logistic prend un envoi de la bourse avec son train et touche le prix (D945).
pub async fn prendre(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeFret>,
) -> Resultat<Json<ReponseBase>> {
    limite_fret(&etat, &connecte)?;
    let envoi = identifiant(&demande.envoi)?;
    let mut transaction = etat.base.begin().await?;
    let mut moi = ma_base(&mut transaction, connecte.compte_id).await?;
    let d = moteur::donnees::donnees_de(&moi.planete);
    echoir(&mut transaction, d, &moi.planete, moi.instant).await?;
    type Ouvert = (
        String,
        f64,
        i64,
        String,
        String,
        Option<i32>,
        i64,
        Uuid,
        Uuid,
    );
    let ouvert: Option<Ouvert> = sqlx::query_as(
        "select f.objet, f.quantite, f.prix_tx, f.gare_depart, f.gare_arrivee, f.bastion, f.cree_le, b.compte_id, b.id \
         from fret_envois f join bases b on b.id = f.expediteur \
         where f.id = $1 and f.planete = $2 and f.arrivee is null for update of f",
    )
    .bind(envoi)
    .bind(&moi.planete)
    .fetch_optional(&mut *transaction)
    .await?;
    let (objet, quantite, prix_tx, de, vers, bastion, cree_le, compte, expediteur) =
        ouvert.ok_or_else(|| regle(Refus::EnvoiParti))?;
    let arrivee =
        moteur::fret::prendre_envoi(d, &mut moi.etat, &de, &vers, &objet, quantite, moi.instant)
            .map_err(regle)?;
    moteur::fret::payer(&mut moi.etat, prix_tx);
    // D2055 : un port payé plus cher que ce qu'il porte n'en est plus un.
    let porte = moteur::comptoir::valeur(d, &objet) * quantite;
    crate::surveillance::noter(
        &mut transaction,
        crate::surveillance::Passage {
            de: expediteur,
            vers: moi.id,
            canal: "port",
            objet: &objet,
            quantite,
            valeur_tx: prix_tx as f64,
            contre_tx: porte.min(prix_tx as f64),
        },
    )
    .await?;
    // D947 : pour un bastion, la livraison est inscrite ; la prime est à l'expéditeur.
    if let Some(b) = bastion.and_then(|b| usize::try_from(b).ok()) {
        let l = moteur::fret::livraison_envoi(
            d,
            b,
            &objet,
            quantite,
            cree_le,
            arrivee,
            moteur::front::Voie::Train,
        );
        crate::front::inscrire_livraison(&mut transaction, &moi.planete, compte, &l).await?;
    }
    sqlx::query("update fret_envois set transporteur = $2, arrivee = $3 where id = $1")
        .bind(envoi)
        .bind(moi.id)
        .bind(arrivee)
        .execute(&mut *transaction)
        .await?;
    enregistrer(&mut transaction, moi.id, &moi.etat).await?;
    transaction.commit().await?;
    Ok(moi.reponse(&etat, &connecte))
}

/// `POST /api/fret/retirer` — faire chercher un envoi arrivé à sa gare : un cargo le ramène à l'Entrepôt (D945).
pub async fn retirer(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeFret>,
) -> Resultat<Json<ReponseBase>> {
    limite_fret(&etat, &connecte)?;
    let envoi = identifiant(&demande.envoi)?;
    let mut transaction = etat.base.begin().await?;
    let mut moi = ma_base(&mut transaction, connecte.compte_id).await?;
    let d = moteur::donnees::donnees_de(&moi.planete);
    echoir(&mut transaction, d, &moi.planete, moi.instant).await?;
    let arrive: Option<(String, f64, String, Option<i64>)> = sqlx::query_as(
        "select objet, quantite, gare_arrivee, arrivee from fret_envois \
         where id = $1 and destinataire = $2 for update",
    )
    .bind(envoi)
    .bind(moi.id)
    .fetch_optional(&mut *transaction)
    .await?;
    let (objet, quantite, gare, arrivee) = arrive.ok_or_else(|| regle(Refus::EnvoiParti))?;
    if arrivee.is_none_or(|a| a > moi.instant) {
        return Err(regle(Refus::EnvoiEnRoute));
    }
    moteur::fret::retirer(d, &mut moi.etat, &gare, &objet, quantite, moi.instant).map_err(regle)?;
    sqlx::query("delete from fret_envois where id = $1")
        .bind(envoi)
        .execute(&mut *transaction)
        .await?;
    enregistrer(&mut transaction, moi.id, &moi.etat).await?;
    transaction.commit().await?;
    Ok(moi.reponse(&etat, &connecte))
}
