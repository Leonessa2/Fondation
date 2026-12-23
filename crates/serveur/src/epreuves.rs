//! D1529 : les records des épreuves de montage de l'Ordre (D1525), tous colons et toutes planètes confondus. Un colon ne voit
//! que ceux des épreuves qu'il a réussies. Rien n'est payé : c'est le nom du colon au registre qui compte.

use std::collections::BTreeMap;

use axum::extract::State;
use axum::Json;
use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

use crate::comptes::Connecte;
use crate::erreurs::Resultat;
use crate::etat::Etat;

/// Les noms montrés quand plusieurs colons se partagent un record.
const NOMS: usize = 2;

/// La meilleure valeur d'une médaille, et qui la tient.
#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct RecordEpreuve {
    pub valeur: f64,
    /// Deux noms au plus, par ordre alphabétique, sans celui du joueur.
    pub colons: Vec<String>,
    /// Ceux qui le tiennent aussi, en plus de ces noms.
    pub autres: u32,
    /// Le joueur le tient.
    pub moi: bool,
}

/// Les records d'une épreuve : rapide, sans perte, compacte.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct RecordsEpreuve {
    /// Les colons qui l'ont réussie.
    pub reussites: u32,
    pub cycles: RecordEpreuve,
    pub perte: RecordEpreuve,
    pub cases: RecordEpreuve,
}

/// Ce qu'un colon a fait de mieux à une épreuve : son compte, son pseudo, l'épreuve, puis cycles, perte et cases.
type Ligne = (Uuid, String, String, f64, f64, f64);

/// Le record d'une valeur parmi des colons classés par pseudo (la plus basse gagne).
fn record(lignes: &[&Ligne], moi: Uuid, valeur: fn(&Ligne) -> f64) -> RecordEpreuve {
    let mieux = lignes
        .iter()
        .map(|l| valeur(l))
        .fold(f64::INFINITY, f64::min);
    let tenants: Vec<&&Ligne> = lignes
        .iter()
        .filter(|l| valeur(l) <= mieux + 1e-9)
        .collect();
    let des_autres: Vec<String> = tenants
        .iter()
        .filter(|l| l.0 != moi)
        .map(|l| l.1.clone())
        .collect();
    RecordEpreuve {
        valeur: mieux,
        autres: des_autres.len().saturating_sub(NOMS) as u32,
        moi: des_autres.len() < tenants.len(),
        colons: des_autres.into_iter().take(NOMS).collect(),
    }
}

/// Les records de chaque épreuve que ce colon a réussie.
fn records(lignes: &[Ligne], moi: Uuid) -> BTreeMap<String, RecordsEpreuve> {
    let mut par_epreuve: BTreeMap<&str, Vec<&Ligne>> = BTreeMap::new();
    for l in lignes {
        par_epreuve.entry(&l.2).or_default().push(l);
    }
    par_epreuve
        .into_iter()
        .filter(|(_, l)| l.iter().any(|x| x.0 == moi))
        .map(|(piece, mut l)| {
            l.sort_by_key(|x| x.1.to_lowercase());
            let r = RecordsEpreuve {
                reussites: l.len() as u32,
                cycles: record(&l, moi, |x| x.3),
                perte: record(&l, moi, |x| x.4),
                cases: record(&l, moi, |x| x.5),
            };
            (piece.to_string(), r)
        })
        .collect()
}

/// `GET /api/epreuves/records` : par épreuve réussie, ses records (D1529).
pub async fn lire(
    State(etat): State<Etat>,
    connecte: Connecte,
) -> Resultat<Json<BTreeMap<String, RecordsEpreuve>>> {
    let lignes: Vec<Ligne> = sqlx::query_as(
        "select b.compte_id, c.pseudo, e.key, (e.value->>'cycles')::float8, \
           (e.value->>'perte')::float8, (e.value->>'cases')::float8 \
         from bases b join comptes c on c.id = b.compte_id \
         cross join lateral jsonb_each(coalesce(b.etat->'epreuves', '{}'::jsonb)) e",
    )
    .fetch_all(&etat.base)
    .await?;
    Ok(Json(records(&lignes, connecte.compte_id)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Le record est à la plus basse valeur ; à égalité, il se partage, et le joueur sait qu'il en est.
    #[test]
    fn les_records_se_partagent() {
        let ids: Vec<Uuid> = (0..4).map(Uuid::from_u128).collect();
        let l = |i: usize, nom: &str, piece: &str, cycles: f64, perte: f64, cases: f64| -> Ligne {
            (ids[i], nom.into(), piece.into(), cycles, perte, cases)
        };
        let lignes = [
            l(0, "Moi", "barre", 40.0, 0.0, 12.0),
            l(1, "Zed", "barre", 36.0, 0.0, 14.0),
            l(2, "alba", "barre", 50.0, 0.0, 12.0),
            l(3, "Bert", "barre", 60.0, 0.0, 20.0),
            l(1, "Zed", "vis", 90.0, 0.1, 13.0),
        ];
        let r = records(&lignes, ids[0]);
        // Une épreuve qu'il n'a pas réussie reste cachée.
        assert_eq!(r.keys().collect::<Vec<_>>(), ["barre"]);
        let b = &r["barre"];
        assert_eq!(b.reussites, 4);
        let attendu = |valeur, colons: &[&str], autres, moi| RecordEpreuve {
            valeur,
            colons: colons.iter().map(|x| x.to_string()).collect(),
            autres,
            moi,
        };
        assert_eq!(b.cycles, attendu(36.0, &["Zed"], 0, false));
        assert_eq!(b.perte, attendu(0.0, &["alba", "Bert"], 1, true));
        assert_eq!(b.cases, attendu(12.0, &["alba"], 0, true));
    }
}
