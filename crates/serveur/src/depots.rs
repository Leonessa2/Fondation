//! D1747 : les dépôts d'une colonie à l'autre (`moteur::depots`). Une flotte laisse sa cargaison au Quai d'un autre colon de
//! sa planète ; lui la garde (une action de sa base) ou la refuse, et elle rentre alors chez le donneur. Les deux bases sont
//! verrouillées ensemble, dans l'ordre de leur identifiant, comme partout.

use std::collections::BTreeMap;
use std::time::Duration;

use axum::extract::State;
use axum::Json;
use moteur::etat::EtatBase;
use serde::Deserialize;
use sqlx::{PgConnection, PgPool};
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::{
    enregistrer, lire_etat, maintenant_ms, regle, temps_reglable, Horloge, ReponseBase,
};
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;
use crate::raids::LigneBase;

/// Ce qu'une flotte arrêtée chez un allié lui laisse.
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeDepot {
    pub flotte: usize,
    /// Du stockage de ce véhicule ; absent : de toute la flotte.
    #[serde(default)]
    #[ts(optional)]
    pub position: Option<usize>,
    /// Le nom de la base qui reçoit.
    pub base: String,
    /// Objet → quantité prise dans la soute.
    pub objets: BTreeMap<String, f64>,
}

/// Ce que le colon ne garde pas d'un dépôt.
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeRefusDepot {
    /// La base du donneur (`Depot::base`).
    pub base: String,
    /// Un seul objet ; absent : tout ce qui reste.
    #[serde(default)]
    #[ts(optional)]
    pub objet: Option<String>,
}

fn limiter(etat: &Etat, connecte: &Connecte) -> Resultat<()> {
    let cle = format!("depot:{}", connecte.compte_id);
    if etat.limites.autoriser(&cle, 40, Duration::from_secs(60)) {
        Ok(())
    } else {
        Err(ErreurApi::TropDeDemandes)
    }
}

/// Une base verrouillée, avancée jusqu'à son heure.
struct Tenue {
    id: Uuid,
    nom: String,
    planete: String,
    horloge: Horloge,
    instant: i64,
    etat: EtatBase,
}

fn tenir(l: &LigneBase) -> Resultat<Tenue> {
    let horloge = Horloge {
        decalage_s: l.5,
        vitesse: l.6,
        vitesse_depuis: l.7,
    };
    let instant = horloge.heure(maintenant_ms());
    let mut etat = lire_etat(&l.4)?;
    moteur::temps::avancer_avec(etat.donnees(), &mut etat, instant);
    Ok(Tenue {
        id: l.0,
        nom: l.2.clone(),
        planete: l.3.clone(),
        horloge,
        instant,
        etat,
    })
}

impl Tenue {
    fn reponse(self, etat: &Etat, connecte: &Connecte) -> Json<ReponseBase> {
        Json(ReponseBase {
            nom: self.nom,
            planete: self.planete,
            etat: self.etat,
            maintenant: self.instant,
            vitesse: self.horloge.vitesse(),
            temps_reglable: temps_reglable(etat, connecte),
        })
    }

    /// Ce que `par` n'a pas gardé rentre ici, et s'enregistre.
    async fn reprendre(
        &mut self,
        c: &mut PgConnection,
        par: &str,
        objets: &BTreeMap<String, f64>,
        refuse: bool,
    ) -> Resultat<()> {
        let d = self.etat.donnees();
        moteur::depots::revenir(d, &mut self.etat, par, objets, refuse, self.instant);
        enregistrer(c, self.id, &self.etat).await
    }
}

/// `POST /api/depot/deposer` — la flotte arrêtée chez un autre colon de sa planète lui laisse une part de sa soute.
pub async fn deposer(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeDepot>,
) -> Resultat<Json<ReponseBase>> {
    limiter(&etat, &connecte)?;
    // Un raid ou une interception déjà dus se jouent d'abord, avec la soute d'avant.
    crate::raids::resoudre(&etat, connecte.compte_id).await;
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
    let autre = lignes
        .iter()
        .find(|l| l.2 == demande.base && l.1 != connecte.compte_id && l.3 == moi.3)
        .ok_or(ErreurApi::Invalide("base"))?;
    let mut moi = tenir(moi)?;
    let mut autre = tenir(autre)?;
    let d = moi.etat.donnees();
    if !moteur::depots::ouverte(d, &autre.etat, autre.instant) {
        return Err(regle(moteur::actions::Refus::DepotFerme));
    }
    let lieu = autre.etat.position(d);
    moteur::depots::deposer(
        d,
        &mut moi.etat,
        demande.flotte,
        demande.position,
        lieu,
        &demande.objets,
    )
    .map_err(regle)?;
    moteur::depots::recevoir(
        d,
        &mut autre.etat,
        &moi.id.to_string(),
        &moi.nom,
        &demande.objets,
        autre.instant,
    );
    crate::surveillance::noter_objets(
        &mut transaction,
        d,
        (moi.id, autre.id),
        "depot",
        demande.objets.iter(),
    )
    .await?;
    enregistrer(&mut transaction, moi.id, &moi.etat).await?;
    enregistrer(&mut transaction, autre.id, &autre.etat).await?;
    transaction.commit().await?;
    Ok(moi.reponse(&etat, &connecte))
}

/// `POST /api/depot/refuser` — ce que le colon ne garde pas rentre à l'Entrepôt du donneur. Si son compte n'existe plus,
/// c'est perdu.
pub async fn refuser(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeRefusDepot>,
) -> Resultat<Json<ReponseBase>> {
    limiter(&etat, &connecte)?;
    let donneur = Uuid::parse_str(&demande.base).map_err(|_| ErreurApi::Invalide("base"))?;
    let mut transaction = etat.base.begin().await?;
    let lignes: Vec<LigneBase> = sqlx::query_as(
        "select id, compte_id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
         from bases where compte_id = $1 or id = $2 order by id for update",
    )
    .bind(connecte.compte_id)
    .bind(donneur)
    .fetch_all(&mut *transaction)
    .await?;
    let moi = lignes
        .iter()
        .find(|l| l.1 == connecte.compte_id)
        .ok_or(ErreurApi::Introuvable)?;
    let mut moi = tenir(moi)?;
    let repart = moteur::depots::refuser(&mut moi.etat, &demande.base, demande.objet.as_deref())
        .map_err(regle)?;
    if let Some(l) = lignes
        .iter()
        .find(|l| l.0 == donneur && l.1 != connecte.compte_id)
    {
        let mut lui = tenir(l)?;
        lui.reprendre(&mut transaction, &moi.nom, &repart, true)
            .await?;
        rendu(&mut transaction, moi.id, donneur, &moi.etat, &repart).await?;
    }
    enregistrer(&mut transaction, moi.id, &moi.etat).await?;
    transaction.commit().await?;
    Ok(moi.reponse(&etat, &connecte))
}

/// D2055 : ce qui rentre chez le donneur n'est plus un don : l'échange inverse le compense.
async fn rendu(
    c: &mut PgConnection,
    de: Uuid,
    vers: Uuid,
    etat: &EtatBase,
    objets: &BTreeMap<String, f64>,
) -> Resultat<()> {
    let d = etat.donnees();
    crate::surveillance::noter_objets(c, d, (de, vers), "retour", objets.iter()).await
}

/// Chaque heure : les dépôts restés sans réponse trop longtemps rentrent chez leur donneur.
pub async fn menage(base: &PgPool) -> Resultat<()> {
    let ids: Vec<Uuid> =
        sqlx::query_scalar("select id from bases where etat->'depots' is not null")
            .fetch_all(base)
            .await?;
    for id in ids {
        let mut transaction = base.begin().await?;
        rendre(&mut transaction, id, false).await?;
        transaction.commit().await?;
    }
    Ok(())
}

/// Rend à leurs donneurs les dépôts échus du Quai de `id` ; `tous` : ceux qui attendent encore aussi (son compte s'en va).
pub(crate) async fn rendre(c: &mut PgConnection, id: Uuid, tous: bool) -> Resultat<()> {
    let texte: Option<String> = sqlx::query_scalar("select etat::text from bases where id = $1")
        .bind(id)
        .fetch_optional(&mut *c)
        .await?;
    let Some(texte) = texte else {
        return Ok(());
    };
    let mut ids: Vec<Uuid> = lire_etat(&texte)?
        .depots
        .iter()
        .filter_map(|p| Uuid::parse_str(&p.base).ok())
        .collect();
    if ids.is_empty() {
        return Ok(());
    }
    ids.push(id);
    let lignes: Vec<LigneBase> = sqlx::query_as(
        "select id, compte_id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
         from bases where id = any($1) order by id for update",
    )
    .bind(&ids)
    .fetch_all(&mut *c)
    .await?;
    let Some(l) = lignes.iter().find(|l| l.0 == id) else {
        return Ok(());
    };
    let mut ici = tenir(l)?;
    let limite = if tous { i64::MAX } else { ici.instant };
    // Un donneur arrivé entre la lecture et le verrou attendra le passage suivant.
    let connus = |p: &moteur::depots::Depot| ids.iter().any(|i| i.to_string() == p.base);
    let (finis, trop_neufs): (Vec<_>, Vec<_>) = moteur::depots::echus(&mut ici.etat, limite)
        .into_iter()
        .partition(connus);
    ici.etat.depots.extend(trop_neufs);
    if finis.is_empty() {
        return Ok(());
    }
    for p in &finis {
        if let Some(l) = lignes
            .iter()
            .find(|l| l.0 != id && l.0.to_string() == p.base)
        {
            tenir(l)?
                .reprendre(&mut *c, &ici.nom, &p.objets, false)
                .await?;
            rendu(&mut *c, id, l.0, &ici.etat, &p.objets).await?;
        }
    }
    enregistrer(&mut *c, id, &ici.etat).await
}
