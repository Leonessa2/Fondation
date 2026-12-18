//! D1122 (Jonathan, 16/12, Q-K205 : « les joueurs peuvent mettre des flottes véhicule ou unité en support sur les
//! bastions ou autres bâtiments / colonies alliées pour les protéger ») : une flotte armée d'un colon part en soutien d'une
//! structure de sa planète (un bastion, un Superviseur, une Métropole, la Capitale) ; sur place, elle se bat avec elle
//! contre les hordes de l'Essaim et les attaques des autres planètes, et en garde les dégâts.

use std::collections::BTreeMap;
use std::time::Duration;

use axum::extract::State;
use axum::Json;
use moteur::etat::EtatBase;
use moteur::flottes::Flotte;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::{
    enregistrer, lire_etat, maintenant_ms, regle, temps_reglable, Horloge, ReponseBase,
};
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Envoyer une flotte armée en soutien d'une structure de sa planète (D1122).
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeSoutien {
    pub flotte: usize,
    /// La structure : `bastion:N`, `superviseur:N`, `metropole:ID` ou `capitale`.
    pub structure: String,
}

/// `POST /api/soutenir` — une flotte armée part en soutien d'une structure de la planète (D1122).
pub async fn soutenir(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeSoutien>,
) -> Resultat<Json<ReponseBase>> {
    let cle = format!("soutenir:{}", connecte.compte_id);
    if !etat.limites.autoriser(&cle, 30, Duration::from_secs(60)) {
        return Err(ErreurApi::TropDeDemandes);
    }
    let mut transaction = etat.base.begin().await?;
    let (id, nom, planete, texte, decalage_s, vitesse, vitesse_depuis): (
        Uuid,
        String,
        String,
        String,
        i64,
        i16,
        i64,
    ) = sqlx::query_as(
        "select id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
         from bases where compte_id = $1 for update",
    )
    .bind(connecte.compte_id)
    .fetch_optional(&mut *transaction)
    .await?
    .ok_or(ErreurApi::Introuvable)?;
    let horloge = Horloge {
        decalage_s,
        vitesse,
        vitesse_depuis,
    };
    let instant = horloge.heure(maintenant_ms());
    let mut base = lire_etat(&texte)?;
    moteur::temps::avancer_avec(base.donnees(), &mut base, instant);
    let ici = moteur::donnees::donnees_de(&planete);
    let (cible, point) = moteur::couvertures::structure(ici, &demande.structure)
        .ok_or(ErreurApi::Invalide("structure"))?;
    let couverture = moteur::couvertures::Couverture {
        base: demande.structure.clone(),
        nom: cible,
        point,
        combattu: false,
        structure: true,
    };
    let d = base.donnees();
    moteur::couvertures::partir(d, &mut base, demande.flotte, couverture, instant)
        .map_err(regle)?;
    sqlx::query(
        "insert into soutiens (couvreur, flotte, planete, structure) values ($1, $2, $3, $4) \
         on conflict (couvreur, flotte) do update set planete = excluded.planete, structure = excluded.structure",
    )
    .bind(id)
    .bind(i32::try_from(demande.flotte).unwrap_or(0))
    .bind(&planete)
    .bind(&demande.structure)
    .execute(&mut *transaction)
    .await?;
    enregistrer(&mut transaction, id, &base).await?;
    transaction.commit().await?;
    Ok(Json(ReponseBase {
        nom,
        planete,
        etat: base,
        maintenant: instant,
        vitesse: horloge.vitesse(),
        temps_reglable: temps_reglable(&etat, &connecte),
    }))
}

/// `POST /api/desinfecter` — D1127 : une flotte armée arrêtée à une structure d'État infestée de sa planète (un
/// Superviseur, une Métropole, la Capitale) se bat contre la horde de l'Essaim en soutien sur elle ; gagné, la structure
/// est désinfectée et se répare. `structure` : `superviseur:N`, `metropole:ID` ou `capitale`.
pub async fn desinfecter(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeSoutien>,
) -> Resultat<Json<ReponseBase>> {
    let cle = format!("desinfecter:{}", connecte.compte_id);
    if !etat.limites.autoriser(&cle, 20, Duration::from_secs(60)) {
        return Err(ErreurApi::TropDeDemandes);
    }
    let mut transaction = etat.base.begin().await?;
    let (id, nom, planete, texte, decalage_s, vitesse, vitesse_depuis): (
        Uuid,
        String,
        String,
        String,
        i64,
        i16,
        i64,
    ) = sqlx::query_as(
        "select id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
         from bases where compte_id = $1 for update",
    )
    .bind(connecte.compte_id)
    .fetch_optional(&mut *transaction)
    .await?
    .ok_or(ErreurApi::Introuvable)?;
    let horloge = Horloge {
        decalage_s,
        vitesse,
        vitesse_depuis,
    };
    let instant = horloge.heure(maintenant_ms());
    let mut base = lire_etat(&texte)?;
    moteur::temps::avancer_avec(base.donnees(), &mut base, instant);
    let ici = moteur::donnees::donnees_de(&planete);
    let rang = moteur::superviseurs::rang_de(ici, &demande.structure)
        .ok_or(ErreurApi::Invalide("structure"))?;
    // Verrouille la planète le temps de lire l'état et de noter la désinfection (deux flottes à la fois : une seule
    // compte).
    sqlx::query("select pg_advisory_xact_lock(hashtext('desinfecter:' || $1))")
        .bind(&planete)
        .execute(&mut *transaction)
        .await?;
    let etats =
        crate::superviseurs::etats(&mut transaction, &planete, maintenant_ms().div_euclid(1000))
            .await?;
    if !etats.get(rang).is_some_and(|e| e.infeste) {
        return Err(ErreurApi::Regle("structure_saine".into()));
    }
    let d = base.donnees();
    let gagne = moteur::superviseurs::desinfecter(
        d,
        &mut base,
        demande.flotte,
        &demande.structure,
        instant,
    )
    .map_err(regle)?;
    if gagne {
        sqlx::query(
            "insert into sabotages (attaquant, flotte, planete, superviseur, arrivee, arrivee_le, degats, resolu) \
             values ($1, $2, $3, $4, $5, now(), $6, true)",
        )
        .bind(id)
        .bind(i32::try_from(demande.flotte).unwrap_or(0))
        .bind(&planete)
        .bind(i32::try_from(rang).unwrap_or(0))
        .bind(instant)
        .bind(moteur::superviseurs::DESINFECTION)
        .execute(&mut *transaction)
        .await?;
    }
    enregistrer(&mut transaction, id, &base).await?;
    transaction.commit().await?;
    Ok(Json(ReponseBase {
        nom,
        planete,
        etat: base,
        maintenant: instant,
        vitesse: horloge.vitesse(),
        temps_reglable: temps_reglable(&etat, &connecte),
    }))
}

/// Une flotte en soutien sur place, au moment d'un combat : sa base (`None` : celle du colon qui joue ; l'identifiant
/// en texte, pour la ligne d'une attaque), son numéro, et une copie d'elle pour le combat.
#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Poste {
    pub base: Option<String>,
    pub flotte: usize,
    pub copie: Flotte,
}

/// Les bases des autres colons dont une flotte s'est battue en soutien, verrouillées, à enregistrer à la fin.
pub(crate) type Autres = BTreeMap<Uuid, EtatBase>;

/// Les flottes en soutien de `structure` sur place à `instant`. `moi` : la base du colon qui joue (déjà en main) ;
/// les autres sont prises (verrouillées ; une base déjà prise par un autre passage est laissée : sa flotte ne se bat
/// pas cette fois) et avancées jusqu'au combat. Les lignes des flottes parties ailleurs s'effacent.
pub(crate) async fn rassembler(
    connexion: &mut sqlx::PgConnection,
    (planete, structure): (&str, &str),
    (compte_id, moi): (Uuid, &EtatBase),
    autres: &mut Autres,
    instant: i64,
) -> Resultat<Vec<Poste>> {
    let lignes: Vec<(Uuid, Uuid, i32)> = sqlx::query_as(
        "select s.couvreur, b.compte_id, s.flotte from soutiens s join bases b on b.id = s.couvreur \
         where s.planete = $1 and s.structure = $2 order by s.couvreur, s.flotte",
    )
    .bind(planete)
    .bind(structure)
    .fetch_all(&mut *connexion)
    .await?;
    let mut postes = Vec::new();
    for (couvreur, compte, fl) in lignes {
        let numero = usize::try_from(fl).unwrap_or(usize::MAX);
        let base = if compte == compte_id {
            Some(moi)
        } else {
            prendre(&mut *connexion, autres, couvreur, instant).await?;
            autres.get(&couvreur)
        };
        let Some(base) = base else { continue };
        let Some(flotte) = base.flottes.get(numero) else {
            continue;
        };
        let la = flotte
            .couverture
            .as_ref()
            .is_some_and(|c| c.structure && c.base == structure);
        if !la {
            sqlx::query("delete from soutiens where couvreur = $1 and flotte = $2")
                .bind(couvreur)
                .bind(fl)
                .execute(&mut *connexion)
                .await?;
            continue;
        }
        if moteur::couvertures::en_soutien(base.donnees(), flotte, structure) {
            postes.push(Poste {
                base: (compte != compte_id).then(|| couvreur.to_string()),
                flotte: numero,
                copie: flotte.clone(),
            });
        }
    }
    Ok(postes)
}

/// Prend la base `id` d'un autre colon (verrouillée ; laissée si un autre passage la tient déjà), avancée jusqu'à
/// `instant`, dans `autres`.
pub(crate) async fn prendre(
    connexion: &mut sqlx::PgConnection,
    autres: &mut Autres,
    id: Uuid,
    instant: i64,
) -> Resultat<()> {
    if let std::collections::btree_map::Entry::Vacant(place) = autres.entry(id) {
        let texte: Option<String> =
            sqlx::query_scalar("select etat::text from bases where id = $1 for update skip locked")
                .bind(id)
                .fetch_optional(&mut *connexion)
                .await?;
        if let Some(mut b) = texte.and_then(|t| lire_etat(&t).ok()) {
            if b.calcule_le < instant {
                moteur::temps::avancer_avec(b.donnees(), &mut b, instant);
            }
            place.insert(b);
        }
    }
    Ok(())
}

/// Les flottes en soutien gardent les dégâts du combat (`blessures` : par flotte, dans l'ordre de `postes`).
pub(crate) fn blesser(
    moi: &mut EtatBase,
    autres: &mut Autres,
    postes: &[Poste],
    blessures: &[Vec<(usize, f64)>],
    quoi: (&str, &str, bool),
    instant: i64,
) {
    for (p, santes) in postes.iter().zip(blessures) {
        let base = match p.base.as_deref().map(Uuid::parse_str) {
            None => Some(&mut *moi),
            Some(Ok(id)) => autres.get_mut(&id),
            Some(Err(_)) => None,
        };
        if let Some(base) = base {
            let d = base.donnees();
            moteur::couvertures::blesser(d, base, p.flotte, santes, quoi, instant);
        }
    }
}

/// D1174 (Jonathan, 17/12, Q-K209 : « de la réputation … pour une flotte en soutien d'un bastion actif ») : chaque flotte
/// qui s'est battue en soutien d'un bastion rapporte de la réputation à son colon.
pub(crate) fn recompenser(moi: &mut EtatBase, autres: &mut Autres, postes: &[Poste], instant: i64) {
    for p in postes {
        let base = match p.base.as_deref().map(Uuid::parse_str) {
            None => Some(&mut *moi),
            Some(Ok(id)) => autres.get_mut(&id),
            Some(Err(_)) => None,
        };
        if let Some(base) = base {
            let gain = base.donnees().capitale.reputation.soutien;
            moteur::capitale::reputation(base, "soutien", gain, instant);
        }
    }
}

/// Enregistre les bases des autres colons qui se sont battus.
pub(crate) async fn enregistrer_autres(
    connexion: &mut sqlx::PgConnection,
    autres: &Autres,
) -> Resultat<()> {
    for (id, base) in autres {
        enregistrer(&mut *connexion, *id, base).await?;
    }
    Ok(())
}
