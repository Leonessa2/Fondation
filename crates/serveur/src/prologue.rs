//! Le prologue (D1352, idée de Preda) : avant d'avoir une base, le colon sort du vaisseau prison, signe sa fiche de
//! sortie (nom, âge, biographie) puis choisit, depuis le vaisseau, la planète où sa capsule sera larguée. La base n'est
//! créée qu'ensuite, à la première lecture de `GET /api/base`, sur la planète choisie.

use axum::extract::State;
use axum::Json;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::comptes::{verifier_pseudo, Connecte, Fait, FAIT};
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Ce que le client doit savoir avant d'ouvrir le jeu.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct EtatPrologue {
    /// Vrai tant que le compte n'a ni base ni fiche signée : le client joue le prologue au lieu d'ouvrir la base.
    pub a_faire: bool,
    /// La planète choisie à l'inscription, s'il y en a une (proposée d'abord dans le vaisseau).
    #[ts(optional)]
    pub planete: Option<String>,
}

/// La fiche de sortie signée, et la planète choisie.
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct FicheSortie {
    /// Le nom écrit sur la fiche : il devient le pseudo du colon (mêmes règles qu'à l'inscription).
    pub nom: String,
    /// De 18 à 60 ans.
    pub age: u8,
    /// Facultative, 500 caractères au plus.
    #[ts(optional)]
    pub biographie: Option<String>,
    pub planete: String,
}

/// Longueur maximale de la biographie (en caractères).
pub const BIOGRAPHIE_MAX: usize = 500;

/// Contrôle la fiche hors base : âge, biographie (rognée, vide = absente).
pub fn verifier_fiche(age: u8, biographie: Option<&str>) -> Resultat<Option<String>> {
    if !(18..=60).contains(&age) {
        return Err(ErreurApi::Invalide("age_invalide"));
    }
    let bio = biographie.map(str::trim).filter(|b| !b.is_empty());
    if bio.is_some_and(|b| b.chars().count() > BIOGRAPHIE_MAX) {
        return Err(ErreurApi::Invalide("biographie_trop_longue"));
    }
    Ok(bio.map(str::to_string))
}

/// `GET /api/prologue` — le compte doit-il encore jouer le prologue ?
pub async fn lire(State(etat): State<Etat>, connecte: Connecte) -> Resultat<Json<EtatPrologue>> {
    let (a_faire, planete): (bool, Option<String>) = sqlx::query_as(
        "select c.prologue_le is null and not exists (select 1 from bases b where b.compte_id = c.id), c.planete \
         from comptes c where c.id = $1",
    )
    .bind(connecte.compte_id)
    .fetch_one(&etat.base)
    .await?;
    Ok(Json(EtatPrologue { a_faire, planete }))
}

/// `POST /api/prologue` — signe la fiche de sortie et choisit la planète. Refusé une fois la base créée.
pub async fn signer(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(fiche): Json<FicheSortie>,
) -> Resultat<Json<Fait>> {
    let nom = verifier_pseudo(&fiche.nom)?;
    let biographie = verifier_fiche(fiche.age, fiche.biographie.as_deref())?;
    if !moteur::donnees::PLANETES_OUVERTES.contains(&fiche.planete.as_str()) {
        return Err(ErreurApi::Invalide("planete"));
    }
    // D1141 : une planète pleine n'accueille plus.
    let accueillantes = crate::peuplement::accueillantes(&etat.base).await?;
    if !accueillantes.contains(&fiche.planete) {
        return Err(ErreurApi::Refuse("planete_pleine"));
    }
    let fait = sqlx::query(
        "update comptes set pseudo = $2, age = $3, biographie = $4, planete = $5, prologue_le = now() \
         where id = $1 and not exists (select 1 from bases b where b.compte_id = comptes.id)",
    )
    .bind(connecte.compte_id)
    .bind(&nom)
    .bind(i16::from(fiche.age))
    .bind(&biographie)
    .bind(&fiche.planete)
    .execute(&etat.base)
    .await;
    match fait {
        Ok(r) if r.rows_affected() == 0 => Err(ErreurApi::Refuse("prologue_deja_fait")),
        Ok(_) => Ok(Json(FAIT)),
        Err(sqlx::Error::Database(e)) if e.is_unique_violation() => {
            Err(ErreurApi::Conflit("pseudo_pris"))
        }
        Err(e) => Err(e.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn l_age_va_de_18_a_60_ans() {
        assert!(verifier_fiche(17, None).is_err());
        assert!(verifier_fiche(18, None).is_ok());
        assert!(verifier_fiche(60, None).is_ok());
        assert!(verifier_fiche(61, None).is_err());
    }

    #[test]
    fn la_biographie_est_facultative_et_bornee() {
        assert_eq!(verifier_fiche(30, Some("   ")).unwrap(), None);
        assert_eq!(
            verifier_fiche(30, Some(" Pilote. ")).unwrap().as_deref(),
            Some("Pilote.")
        );
        let longue = "é".repeat(BIOGRAPHIE_MAX + 1);
        assert!(verifier_fiche(30, Some(&longue)).is_err());
        assert!(verifier_fiche(30, Some(&"é".repeat(BIOGRAPHIE_MAX))).is_ok());
    }
}
