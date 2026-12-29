//! Les classements de la Capitale (D801, maquette « Capitale · Classements ») : sept classements, par
//! planète ou pour tout le système. Seulement ce que le jeu compte vraiment : les points des colons, les
//! raids réussis, le volume des ventes, les pièces fabriquées et les heures de couverture (comptés
//! depuis le 07/12/2026, D802), le civisme des chantiers planétaires et les Flag Points de l'Effort de
//! Guerre. Chaque jour, le serveur photographie les valeurs de chaque classement ; la colonne « 7 J »
//! compare le rang du moment à celui de la photo d'il y a sept jours (D803).

use std::collections::HashMap;

use axum::extract::{Query, State};
use axum::Json;
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};
use ts_rs::TS;
use uuid::Uuid;

use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Quel classement, et sur quelle portée : une planète, ou « systeme ».
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeClassements {
    pub sorte: String,
    pub portee: String,
    /// D2053 : seulement ce qui s'est fait depuis le début de la saison.
    #[serde(default)]
    #[ts(optional)]
    pub saison: Option<bool>,
}

/// D2053 : une saison dure quatre semaines, comptées avec celles de l'Effort de Guerre.
const SEMAINES_SAISON: i64 = 4;

/// La saison en cours, et l'heure réelle de sa fin.
fn saison() -> (i64, i64) {
    let semaine = crate::effort::semaine_reelle();
    let n = semaine.div_euclid(SEMAINES_SAISON);
    let maintenant = crate::bases::maintenant_ms().div_euclid(1000);
    let encore = (n + 1) * SEMAINES_SAISON - semaine - 1;
    (n, moteur::effort::cloture(maintenant) + encore * 7 * 86_400)
}

/// Une ligne d'un classement de la Capitale.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct LigneCapitale {
    pub rang: u32,
    pub pseudo: String,
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ligue: Option<String>,
    pub planete: String,
    pub valeur: f64,
    pub moi: bool,
    /// Les places gagnées (positif) ou perdues depuis la photo d'il y a sept jours (D803) ; absent si
    /// le colon n'y figurait pas.
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evolution: Option<i32>,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct ClassementsCapitale {
    pub sorte: String,
    pub portee: String,
    /// Les 50 premiers, et le joueur s'il est plus loin.
    pub lignes: Vec<LigneCapitale>,
    /// D2053 : la fin de la saison (heure réelle), et les trois premiers de la précédente, toutes planètes.
    #[ts(type = "number")]
    pub fin_saison: i64,
    pub palmares: Vec<String>,
}

/// Les classements et la ligue qu'ils retiennent (comme la maquette : Raiders, Traders, Workers,
/// Supports ne classent que les colons de leur ligue).
const SORTES: [(&str, Option<&str>); 9] = [
    ("colons", None),
    ("raiders", Some("raider")),
    ("traders", Some("trader")),
    ("workers", Some("worker")),
    ("supports", Some("support")),
    ("logistics", Some("logistic")),
    ("civisme", None),
    ("drapeaux", None),
    ("etoiles", None),
];

/// Une base pour les classements : id, compte, pseudo, planète, ligue, points, volume des ventes,
/// pièces fabriquées, heures de couverture.
type LigneBase = (
    Uuid,
    Uuid,
    String,
    String,
    Option<String>,
    i64,
    Option<f64>,
    Option<f64>,
    Option<f64>,
);

/// Une base et sa valeur dans un classement.
struct Classee {
    id: Uuid,
    compte_id: Uuid,
    pseudo: String,
    planete: String,
    ligue: Option<String>,
    valeur: f64,
}

/// Les valeurs d'un classement pour toutes les bases (sans filtre de portée ni de ligue).
async fn valeurs(connexion: &mut PgConnection, sorte: &str) -> Result<Vec<Classee>, sqlx::Error> {
    let bases: Vec<LigneBase> = sqlx::query_as(
        "select b.id, b.compte_id, c.pseudo, b.planete, b.etat->>'ligue', b.points, \
           (b.etat->>'ventes_tx')::float8, (b.etat->>'pieces_fabriquees')::float8, \
           (b.etat->>'couverture_h')::float8 \
         from bases b join comptes c on c.id = b.compte_id",
    )
    .fetch_all(&mut *connexion)
    .await?;
    let requete = match sorte {
        "raiders" => Some(
            "select attaquant, count(*) from raids where resolu and (pille_kg > 0 or tombee) \
             group by attaquant",
        ),
        // D2041 : les courses de la bourse de fret menées à bon port.
        "logistics" => Some(
            "select transporteur, count(*) from courses where transporteur is not null and paye \
             group by transporteur",
        ),
        "civisme" => {
            Some("select base_id, sum(points)::bigint from chantier_dons group by base_id")
        }
        "drapeaux" => Some(
            "select detenteur, count(*) from drapeaux \
             where semaine < $1 and flotte is null and colon <> detenteur group by detenteur",
        ),
        // D1549 : les étoiles gagnées aux épreuves de ligue, toutes semaines confondues.
        "etoiles" => Some(
            "select base, sum(etoiles)::bigint from etoiles_ligue where etoiles > 0 group by base",
        ),
        _ => None,
    };
    let par_base: HashMap<Uuid, f64> = match requete {
        Some(sql) => {
            let mut q = sqlx::query_as::<_, (Uuid, i64)>(sql);
            if sorte == "drapeaux" {
                q = q.bind(crate::effort::semaine_reelle());
            }
            q.fetch_all(&mut *connexion)
                .await?
                .into_iter()
                .map(|(id, n)| (id, n as f64))
                .collect()
        }
        None => HashMap::new(),
    };
    Ok(bases
        .into_iter()
        .map(
            |(id, compte_id, pseudo, planete, ligue, points, ventes, pieces, couverture)| {
                let valeur = match sorte {
                    "colons" => points as f64,
                    "traders" => ventes.unwrap_or(0.0),
                    "workers" => pieces.unwrap_or(0.0),
                    "supports" => couverture.unwrap_or(0.0),
                    _ => par_base.get(&id).copied().unwrap_or(0.0),
                };
                Classee {
                    id,
                    compte_id,
                    pseudo,
                    planete,
                    ligue,
                    valeur,
                }
            },
        )
        .collect())
}

/// Les rangs d'une liste (valeur, pseudo) : la plus haute valeur d'abord, à égalité le même rang ;
/// l'ordre d'affichage départage par pseudo. Rend les indices dans l'ordre d'affichage et leurs rangs.
fn rangs(entrees: &[(f64, &str)]) -> Vec<(usize, u32)> {
    let mut ordre: Vec<usize> = (0..entrees.len()).collect();
    ordre.sort_by(|&a, &b| {
        entrees[b]
            .0
            .total_cmp(&entrees[a].0)
            .then_with(|| entrees[a].1.cmp(entrees[b].1))
    });
    let mut precedent: Option<(f64, u32)> = None;
    ordre
        .into_iter()
        .enumerate()
        .map(|(i, n)| {
            let v = entrees[n].0;
            let rang = match precedent {
                Some((p, r)) if (p - v).abs() < 1e-9 => r,
                _ => i as u32 + 1,
            };
            precedent = Some((v, rang));
            (n, rang)
        })
        .collect()
}

/// `GET /api/classements?sorte=…&portee=…` — un classement de la Capitale (D801).
pub async fn classements(
    State(etat): State<Etat>,
    connecte: Connecte,
    Query(demande): Query<DemandeClassements>,
) -> Resultat<Json<ClassementsCapitale>> {
    let Some(&(sorte, ligue)) = SORTES.iter().find(|s| s.0 == demande.sorte) else {
        return Err(ErreurApi::Invalide("sorte"));
    };
    let portee = demande.portee.as_str();
    if portee != "systeme" && !moteur::donnees::PLANETES_OUVERTES.contains(&portee) {
        return Err(ErreurApi::Invalide("portee"));
    }
    let mut connexion = etat.base.acquire().await?;
    let (saison, fin_saison) = saison();
    let de_saison = demande.saison == Some(true);
    let palmares: Vec<String> = sqlx::query_scalar(
        "select c.pseudo from palmares p join bases b on b.id = p.base_id join comptes c on c.id = b.compte_id \
         where p.saison = $1 and p.sorte = $2 order by p.rang, c.pseudo limit 3",
    )
    .bind(saison - 1)
    .bind(sorte)
    .fetch_all(&mut *connexion)
    .await?;
    let mut toutes = valeurs(&mut connexion, sorte).await?;
    if de_saison {
        depuis_le_depart(&mut connexion, sorte, saison, &mut toutes).await?;
        toutes.retain(|c| c.valeur > 0.0);
    }
    let classees: Vec<Classee> = toutes
        .into_iter()
        .filter(|c| portee == "systeme" || c.planete == portee)
        .filter(|c| ligue.is_none() || c.ligue.as_deref() == ligue)
        .collect();
    // La photo d'il y a sept jours (D803) : le rang qu'avaient ces mêmes colons, sur la même portée.
    let photo: HashMap<Uuid, f64> = sqlx::query_as::<_, (Uuid, f64)>(
        "select base_id, valeur from classements_jour where sorte = $1 and jour = (now() at time zone 'utc')::date - 7"
    )
    .bind(sorte)
    .fetch_all(&mut *connexion)
    .await?
    .into_iter()
    .collect();
    let anciens: Vec<(usize, f64)> = classees
        .iter()
        .enumerate()
        .filter_map(|(i, c)| photo.get(&c.id).map(|&v| (i, v)))
        .collect();
    let entrees: Vec<(f64, &str)> = anciens
        .iter()
        .map(|&(i, v)| (v, classees[i].pseudo.as_str()))
        .collect();
    let ancien_rang: HashMap<usize, u32> = rangs(&entrees)
        .into_iter()
        .map(|(n, r)| (anciens[n].0, r))
        .collect();

    let entrees: Vec<(f64, &str)> = classees
        .iter()
        .map(|c| (c.valeur, c.pseudo.as_str()))
        .collect();
    let lignes: Vec<LigneCapitale> = rangs(&entrees)
        .into_iter()
        .map(|(n, rang)| {
            let c = &classees[n];
            LigneCapitale {
                rang,
                pseudo: c.pseudo.clone(),
                ligue: c.ligue.clone(),
                planete: c.planete.clone(),
                valeur: c.valeur,
                moi: c.compte_id == connecte.compte_id,
                evolution: ancien_rang
                    .get(&n)
                    .filter(|_| !de_saison)
                    .map(|&a| a as i32 - rang as i32),
            }
        })
        .filter(|l| l.rang <= 50 || l.moi)
        .collect();
    Ok(Json(ClassementsCapitale {
        sorte: sorte.to_string(),
        portee: portee.to_string(),
        lignes,
        fin_saison,
        palmares,
    }))
}

/// D2053 : ce que chaque base a fait depuis le début de la saison. Une base sans point de départ vient d'arriver : tout compte.
async fn depuis_le_depart(
    c: &mut PgConnection,
    sorte: &str,
    saison: i64,
    classees: &mut [Classee],
) -> Result<(), sqlx::Error> {
    let departs: HashMap<Uuid, f64> = sqlx::query_as::<_, (Uuid, f64)>(
        "select base_id, depart from classements_saison where saison = $1 and sorte = $2",
    )
    .bind(saison)
    .bind(sorte)
    .fetch_all(&mut *c)
    .await?
    .into_iter()
    .collect();
    for x in classees {
        x.valeur = (x.valeur - departs.get(&x.id).copied().unwrap_or(0.0)).max(0.0);
    }
    Ok(())
}

/// D2053 : à l'ouverture d'une saison, les trois premiers de la précédente entrent au palmarès, et chacun repart de zéro.
/// Appelée chaque heure ; ne fait rien le reste du temps.
pub async fn ouvrir_la_saison(base: &PgPool) -> Resultat<()> {
    let (saison, _) = saison();
    let mut t = base.begin().await?;
    for (sorte, ligue) in SORTES {
        let deja: bool = sqlx::query_scalar(
            "select exists(select 1 from classements_saison where saison = $1 and sorte = $2)",
        )
        .bind(saison)
        .bind(sorte)
        .fetch_one(&mut *t)
        .await?;
        if deja {
            continue;
        }
        let mut v = valeurs(&mut t, sorte).await?;
        let ids: Vec<Uuid> = v.iter().map(|c| c.id).collect();
        let departs: Vec<f64> = v.iter().map(|c| c.valeur).collect();
        sqlx::query(
            "insert into classements_saison (saison, sorte, base_id, depart) \
             select $1, $2, id, depart from unnest($3::uuid[], $4::float8[]) as t(id, depart) \
             on conflict do nothing",
        )
        .bind(saison)
        .bind(sorte)
        .bind(&ids)
        .bind(&departs)
        .execute(&mut *t)
        .await?;
        // La toute première saison n'en suit aucune.
        let suivie: bool = sqlx::query_scalar(
            "select exists(select 1 from classements_saison where saison = $1 and sorte = $2)",
        )
        .bind(saison - 1)
        .bind(sorte)
        .fetch_one(&mut *t)
        .await?;
        if !suivie {
            continue;
        }
        depuis_le_depart(&mut t, sorte, saison - 1, &mut v).await?;
        v.retain(|c| c.valeur > 0.0 && (ligue.is_none() || c.ligue.as_deref() == ligue));
        let entrees: Vec<(f64, &str)> = v.iter().map(|c| (c.valeur, c.pseudo.as_str())).collect();
        for (n, rang) in rangs(&entrees).into_iter().filter(|(_, r)| *r <= 3) {
            sqlx::query(
                "insert into palmares (saison, sorte, rang, base_id, valeur) values ($1, $2, $3, $4, $5) \
                 on conflict do nothing",
            )
            .bind(saison - 1)
            .bind(sorte)
            .bind(rang as i32)
            .bind(v[n].id)
            .bind(v[n].valeur)
            .execute(&mut *t)
            .await?;
        }
    }
    sqlx::query("delete from classements_saison where saison < $1")
        .bind(saison)
        .execute(&mut *t)
        .await?;
    t.commit().await?;
    Ok(())
}

/// La photo du jour des classements (D803) : les valeurs de chaque base, une fois par jour et par
/// classement ; les photos de plus de huit jours partent. Appelée par la boucle horaire du serveur.
/// D1748 : les dix premiers de chaque planète y gagnent le badge « La photo » ; D1749 : le premier, « La place est prise ».
pub async fn photographier(base: &PgPool) -> Resultat<()> {
    let mut connexion = base.acquire().await?;
    let mut sur_la_photo: Vec<(Uuid, u32)> = Vec::new();
    for (sorte, ligue) in SORTES {
        let deja: bool = sqlx::query_scalar(
            "select exists(select 1 from classements_jour where sorte = $1 and jour = (now() at time zone 'utc')::date)"
        )
        .bind(sorte)
        .fetch_one(&mut *connexion)
        .await?;
        if deja {
            continue;
        }
        let v = valeurs(&mut connexion, sorte).await?;
        sur_la_photo.extend(dix_premiers(&v, ligue));
        let ids: Vec<Uuid> = v.iter().map(|c| c.id).collect();
        let valeurs: Vec<f64> = v.iter().map(|c| c.valeur).collect();
        sqlx::query(
            "insert into classements_jour (jour, sorte, base_id, valeur) \
             select (now() at time zone 'utc')::date, $1, id, valeur from unnest($2::uuid[], $3::float8[]) as t(id, valeur) \
             on conflict do nothing"
        )
        .bind(sorte)
        .bind(&ids)
        .bind(&valeurs)
        .execute(&mut *connexion)
        .await?;
    }
    sqlx::query("delete from classements_jour where jour < (now() at time zone 'utc')::date - 8")
        .execute(&mut *connexion)
        .await?;
    drop(connexion);
    for (badge, dernier) in [("la_photo", 10), ("trone", 1)] {
        let places = sur_la_photo.iter().filter(|(_, rang)| *rang <= dernier);
        let ids: Vec<Uuid> = places.map(|(id, _)| *id).collect();
        donner_a_tous(base, &ids, badge).await?;
    }
    Ok(())
}

/// D1748 : les bases aux dix premiers rangs du classement de leur planète, et leur rang, tel que la page l'affiche. Sans rien à compter, on
/// n'est premier de rien.
fn dix_premiers(classees: &[Classee], ligue: Option<&str>) -> Vec<(Uuid, u32)> {
    let classe = |c: &&Classee| c.valeur > 0.0 && (ligue.is_none() || c.ligue.as_deref() == ligue);
    let mut ids = Vec::new();
    for planete in moteur::donnees::PLANETES_OUVERTES {
        let la: Vec<&Classee> = classees
            .iter()
            .filter(|c| c.planete == planete)
            .filter(classe)
            .collect();
        let entrees: Vec<(f64, &str)> = la.iter().map(|c| (c.valeur, c.pseudo.as_str())).collect();
        let premiers = rangs(&entrees).into_iter().filter(|(_, rang)| *rang <= 10);
        ids.extend(premiers.map(|(n, rang)| (la[n].id, rang)));
    }
    ids
}

/// D1748 : donne ce badge à ceux qui ne l'ont pas, la prise en main finie ; une base à la fois.
async fn donner_a_tous(base: &PgPool, ids: &[Uuid], badge: &str) -> Resultat<()> {
    let sans: Vec<Uuid> = sqlx::query_scalar(
        "select id from bases where id = any($1) and (etat->>'tutoriel')::int >= $2 \
         and not coalesce(etat->'hauts_faits' @> jsonb_build_array(jsonb_build_object('id', $3::text)), false)",
    )
    .bind(ids)
    .bind(i32::from(moteur::etat::TUTO_LIBRE))
    .bind(badge)
    .fetch_all(base)
    .await?;
    for id in sans {
        let mut transaction = base.begin().await?;
        crate::bases::changer_badges(&mut transaction, id, |etat, instant| {
            moteur::capitale::accorder(etat.donnees(), etat, badge, instant)
        })
        .await?;
        transaction.commit().await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_egalite_le_meme_rang() {
        let r = rangs(&[(5.0, "Bruno"), (9.0, "Alma"), (5.0, "Ada"), (1.0, "Zoé")]);
        assert_eq!(r, vec![(1, 1), (2, 2), (0, 2), (3, 4)]);
        assert!(rangs(&[]).is_empty());
    }
}
