//! Le front de l'Essaim côté serveur (D848, D861, D862). Le serveur tient l'état des bastions de chaque planète
//! (table `bastions`), comme celui des couvées (D682) : à chaque passage d'un colon, il compte ses livraisons (prime
//! du Trésor, civisme), regarde la chaîne de ravitaillement (la Capitale et le Superviseur de chaque bastion en
//! service ?) et la force des couvées qui les pressent, avance tous les bastions jusqu'à l'heure, y verse ce qui est
//! arrivé, leur porte les attaques des autres planètes et use les couvées que tiennent les bastions renforcés. La base
//! reçoit ensuite l'état de chaque bastion.

use std::collections::BTreeMap;

use axum::extract::State;
use axum::Json;
use moteur::donnees::donnees_de;
use moteur::etat::EtatBase;
use moteur::front::{self, EtatBastion, LivraisonBastion, Voie};
use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::{maintenant_ms, mouvement_tresor};
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

fn voie_texte(v: Voie) -> &'static str {
    match v {
        Voie::Moi => "moi",
        Voie::Superviseur => "superviseur",
    }
}

fn voie_de(texte: &str) -> Voie {
    if texte == "superviseur" {
        Voie::Superviseur
    } else {
        Voie::Moi
    }
}

type LigneBastion = (i32, f64, f64, f64, f64, i64, Option<i64>, Option<i64>);

/// Les livraisons de la base (D861) : comptées une fois, avec leur prime (dans la limite du Trésor) et leur civisme.
async fn compter_livraisons(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    compte_id: Uuid,
    base: &mut EtatBase,
) -> Resultat<()> {
    let livraisons = std::mem::take(&mut base.livraisons_bastions);
    if livraisons.is_empty() {
        return Ok(());
    }
    let base_id: Option<Uuid> = sqlx::query_scalar("select id from bases where compte_id = $1")
        .bind(compte_id)
        .fetch_optional(&mut *connexion)
        .await?;
    for l in livraisons {
        let nouvelle = sqlx::query(
            "insert into bastion_livraisons (planete, bastion, compte_id, instant, arrivee, munitions_kg, \
             carburant_kg, plaques, voie, prime_tx, civisme, acheminement_tx, nettoyage) \
             values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13) on conflict do nothing",
        )
        .bind(planete)
        .bind(i32::try_from(l.bastion).unwrap_or(i32::MAX))
        .bind(compte_id)
        .bind(l.instant)
        .bind(l.arrivee)
        .bind(l.munitions_kg)
        .bind(l.carburant_kg)
        .bind(l.plaques)
        .bind(voie_texte(l.voie))
        .bind(l.prime_tx)
        .bind(l.civisme)
        .bind(l.acheminement_tx)
        .bind(l.nettoyage)
        .execute(&mut *connexion)
        .await?;
        if nouvelle.rows_affected() == 0 {
            continue;
        }
        // La prime, payée par le Trésor de la planète, dans la limite de sa caisse.
        let caisse: i64 =
            sqlx::query_scalar("select coalesce((select tx from tresor where planete = $1), 0)")
                .bind(planete)
                .fetch_one(&mut *connexion)
                .await?;
        let verse = l.prime_tx.min(caisse.max(0));
        if verse > 0 {
            base.tx += verse;
            mouvement_tresor(&mut *connexion, planete, -verse).await?;
        }
        // Le civisme compte avec celui des chantiers (D651) : classement et rang.
        if let (Some(base_id), true) = (base_id, l.civisme > 0) {
            sqlx::query(
                "insert into chantier_dons (planete, chantier, base_id, niveau, tx, quantite, points) \
                 values ($1, 'front', $2, 0, 0, $3, $4)",
            )
            .bind(planete)
            .bind(base_id)
            .bind(l.munitions_kg + l.carburant_kg + l.plaques)
            .bind(l.civisme)
            .execute(&mut *connexion)
            .await?;
        }
        let note = moteur::journal::Evenement::PrimeFront {
            bastion: l.bastion,
            tx: verse,
            civisme: l.civisme,
        };
        moteur::journal::noter(base, l.instant, note);
    }
    Ok(())
}

/// Le front de la planète au passage d'un colon (D861) : ses livraisons, l'avancée des bastions jusqu'à `instant`,
/// l'usure des couvées tenues, puis l'état des bastions dans sa base.
pub(crate) async fn synchroniser(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    compte_id: Uuid,
    base: &mut EtatBase,
    instant: i64,
) -> Resultat<()> {
    let d = donnees_de(planete);
    let r = &d.front;
    if d.carte.bastions.is_empty() {
        base.bastions.clear();
        base.livraisons_bastions.clear();
        return Ok(());
    }
    // Les bastions encore inconnus du serveur naissent maintenant, à moitié pleins (depart_pct).
    let connus: i64 = sqlx::query_scalar("select count(*) from bastions where planete = $1")
        .bind(planete)
        .fetch_one(&mut *connexion)
        .await?;
    let manquants = if usize::try_from(connus).unwrap_or(0) < d.carte.bastions.len() {
        0..d.carte.bastions.len()
    } else {
        0..0
    };
    for rang in manquants {
        let b = EtatBastion::neuf(r, instant);
        sqlx::query(
            "insert into bastions (planete, bastion, munitions_kg, carburant_kg, plaques, etat_pct, maj_le) \
             values ($1, $2, $3, $4, $5, $6, $7) on conflict do nothing",
        )
        .bind(planete)
        .bind(i32::try_from(rang).unwrap_or(i32::MAX))
        .bind(b.munitions_kg)
        .bind(b.carburant_kg)
        .bind(b.plaques)
        .bind(b.etat_pct)
        .bind(b.maj_le)
        .execute(&mut *connexion)
        .await?;
    }
    compter_livraisons(&mut *connexion, planete, compte_id, base).await?;

    let lignes: Vec<LigneBastion> = sqlx::query_as(
        "select bastion, munitions_kg, carburant_kg, plaques, etat_pct, maj_le, tombe_le, nettoye_le from bastions \
         where planete = $1 order by bastion for update",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    let mut bastions: BTreeMap<usize, EtatBastion> = BTreeMap::new();
    let (coupes, pressions) = chaine_et_pression(&mut *connexion, planete, instant).await?;
    for (rang, munitions_kg, carburant_kg, plaques, etat_pct, maj_le, tombe_le, nettoye_le) in
        lignes
    {
        if let Ok(rang) = usize::try_from(rang) {
            bastions.insert(
                rang,
                EtatBastion {
                    munitions_kg,
                    carburant_kg,
                    plaques,
                    etat_pct,
                    maj_le,
                    tombe_le,
                    nettoye_le,
                    coupe: coupes.get(rang).copied().unwrap_or(false),
                    pression: pressions.get(rang).copied().unwrap_or(1.0),
                },
            );
        }
    }
    let avant: BTreeMap<usize, bool> = bastions
        .iter()
        .map(|(&k, b)| (k, b.tombe_le.is_some()))
        .collect();

    // Les livraisons arrivées, dans l'ordre : chaque bastion avance jusqu'à l'arrivée, puis les reçoit.
    type LigneLivraison = (i64, i32, i64, f64, f64, f64, String, bool);
    let arrivees: Vec<LigneLivraison> = sqlx::query_as(
        "select id, bastion, arrivee, munitions_kg, carburant_kg, plaques, voie, nettoyage from bastion_livraisons \
         where planete = $1 and not appliquee and arrivee <= $2 order by arrivee, id",
    )
    .bind(planete)
    .bind(instant)
    .fetch_all(&mut *connexion)
    .await?;
    let mut usure: BTreeMap<usize, f64> = BTreeMap::new();
    let mut avancer = |bastions: &mut BTreeMap<usize, EtatBastion>, rang: usize, jusqua: i64| {
        let service = front::en_service(d, bastions, rang);
        let (Some(fiche), Some(b)) = (d.carte.bastions.get(rang), bastions.get_mut(&rang)) else {
            return;
        };
        let u = front::avancer(r, fiche, b, jusqua, service);
        if u > 0.0 {
            for &ruche in &fiche.ruches {
                *usure.entry(ruche).or_default() += u;
            }
        }
    };
    for (id, rang, arrivee, munitions_kg, carburant_kg, plaques, voie, nettoyage) in arrivees {
        let Ok(rang) = usize::try_from(rang) else {
            continue;
        };
        avancer(&mut bastions, rang, arrivee);
        if let Some(b) = bastions.get_mut(&rang) {
            let l = LivraisonBastion {
                bastion: rang,
                instant: arrivee,
                arrivee,
                munitions_kg,
                carburant_kg,
                plaques,
                voie: voie_de(&voie),
                prime_tx: 0,
                civisme: 0,
                acheminement_tx: 0,
                nettoyage,
            };
            front::recevoir(r, b, &l);
        }
        sqlx::query("update bastion_livraisons set appliquee = true where id = $1")
            .bind(id)
            .execute(&mut *connexion)
            .await?;
    }
    // D862 : les attaques des flottes d'autres planètes arrivées sur les bastions.
    type LigneAttaque = (i64, i32, i64, f64);
    let attaques: Vec<LigneAttaque> = sqlx::query_as(
        "select id, bastion, arrivee, degats from sabotages where planete = $1 and bastion is not null \
         and not applique and arrivee_le <= now() order by arrivee_le, id for update",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    for (id, rang, arrivee, degats) in attaques {
        if let Ok(rang) = usize::try_from(rang) {
            avancer(&mut bastions, rang, arrivee.min(instant));
            if let Some(b) = bastions.get_mut(&rang) {
                front::subir(b, degats, arrivee.min(instant).max(b.maj_le));
            }
        }
        sqlx::query("update sabotages set applique = true where id = $1")
            .bind(id)
            .execute(&mut *connexion)
            .await?;
    }
    let rangs: Vec<usize> = bastions.keys().copied().collect();
    for rang in rangs {
        avancer(&mut bastions, rang, instant);
    }

    for (&rang, b) in &bastions {
        sqlx::query(
            "update bastions set munitions_kg = $3, carburant_kg = $4, plaques = $5, etat_pct = $6, maj_le = $7, \
             tombe_le = $8, nettoye_le = $9 where planete = $1 and bastion = $2",
        )
        .bind(planete)
        .bind(i32::try_from(rang).unwrap_or(i32::MAX))
        .bind(b.munitions_kg)
        .bind(b.carburant_kg)
        .bind(b.plaques)
        .bind(b.etat_pct)
        .bind(b.maj_le)
        .bind(b.tombe_le)
        .bind(b.nettoye_le)
        .execute(&mut *connexion)
        .await?;
        // Un bastion qui vient de tomber : le Canal Radio de la planète l'annonce (PNN).
        if b.tombe_le.is_some() && avant.get(&rang) == Some(&false) {
            let nom = d.carte.bastions.get(rang).map_or("", |f| f.nom.as_str());
            sqlx::query(
                "insert into nouvelles (planete, genre, pillard, origine, cible) values ($1, 'bastion_tombe', '', '', $2)",
            )
            .bind(planete)
            .bind(nom)
            .execute(&mut *connexion)
            .await?;
        }
    }

    // L'usure des couvées tenues par des bastions ravitaillés ; à 0, la couvée meurt (elle repoussera, D654).
    let repousse = d.flottes.combat.repousse_s;
    for (ruche, u) in usure {
        let ruche = i32::try_from(ruche).unwrap_or(i32::MAX);
        sqlx::query(
            "update couvees set sante = greatest(sante - $3, 0) where planete = $1 and ruche = $2 and detruite_le is null",
        )
        .bind(planete)
        .bind(ruche)
        .bind(u)
        .execute(&mut *connexion)
        .await?;
        sqlx::query(
            "update couvees set detruite_le = $3, nee_le = $3 + $4, sante = 1 \
             where planete = $1 and ruche = $2 and detruite_le is null and sante <= 0",
        )
        .bind(planete)
        .bind(ruche)
        .bind(instant)
        .bind(repousse)
        .execute(&mut *connexion)
        .await?;
    }
    base.bastions = bastions;
    Ok(())
}

/// D862 : pour chaque bastion, la chaîne de ravitaillement est-elle coupée (la Capitale, ou le Superviseur le plus
/// proche, hors service) ? Et la force de la couvée qui le presse (la santé moyenne des couvées que tient un actif,
/// 0 pour une couvée détruite qui n'a pas repoussé ; 1 pour un repli ou un bastion du grand nid).
async fn chaine_et_pression(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    instant: i64,
) -> Resultat<(Vec<bool>, Vec<f64>)> {
    let d = donnees_de(planete);
    let etats =
        crate::superviseurs::etats(&mut *connexion, planete, maintenant_ms().div_euclid(1000))
            .await?;
    let capitale = etats.last().is_some_and(|e| e.hors_service());
    let couvees: Vec<(i32, f64, i64, Option<i64>)> =
        sqlx::query_as("select ruche, sante, nee_le, detruite_le from couvees where planete = $1")
            .bind(planete)
            .fetch_all(&mut *connexion)
            .await?;
    let force = |ruche: usize| {
        couvees
            .iter()
            .find(|c| usize::try_from(c.0).ok() == Some(ruche))
            .map_or(1.0, |&(_, sante, nee_le, _)| {
                if nee_le > instant {
                    0.0
                } else {
                    sante.clamp(0.0, 1.0)
                }
            })
    };
    let mut coupes = Vec::new();
    let mut pressions = Vec::new();
    for fiche in &d.carte.bastions {
        let sup = front::superviseur_de(d, fiche.point)
            .and_then(|rang| etats.get(rang))
            .is_some_and(|e| e.hors_service());
        coupes.push(capitale || sup);
        let pression = if fiche.genre == front::GenreBastion::Actif && !fiche.ruches.is_empty() {
            fiche.ruches.iter().map(|&r| force(r)).sum::<f64>() / fiche.ruches.len() as f64
        } else {
            1.0
        };
        pressions.push(pression);
    }
    Ok((coupes, pressions))
}

/// Un colon qui a ravitaillé un bastion ces dernières 24 h.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct ColonFront {
    pub pseudo: String,
    pub moi: bool,
    /// Ce qu'il a livré : munitions et carburant en kg, plus les plaques.
    pub kg: f64,
    #[ts(type = "number")]
    pub civisme: i64,
}

/// Une livraison en route vers un bastion, dans un convoi de l'Intendance.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct ConvoiFront {
    pub pseudo: String,
    pub moi: bool,
    pub kg: f64,
    #[ts(type = "number")]
    pub arrivee: i64,
}

/// Le front d'un bastion pour sa page (D861).
#[derive(Serialize, TS)]
#[ts(export)]
pub struct FrontBastion {
    pub bastion: usize,
    pub colons: Vec<ColonFront>,
    pub convois: Vec<ConvoiFront>,
}

/// `GET /api/front` — pour chaque bastion de la planète du colon : qui l'a ravitaillé ces dernières 24 h, et les
/// convois de l'Intendance en route (D861). L'état des bastions est dans la base.
pub async fn front_planete(
    State(etat): State<Etat>,
    connecte: Connecte,
) -> Resultat<Json<Vec<FrontBastion>>> {
    let mut connexion = etat.base.acquire().await?;
    let planete: String = sqlx::query_scalar("select planete from bases where compte_id = $1")
        .bind(connecte.compte_id)
        .fetch_optional(&mut *connexion)
        .await?
        .ok_or(ErreurApi::Introuvable)?;
    let d = donnees_de(&planete);
    let mut parts: Vec<FrontBastion> = (0..d.carte.bastions.len())
        .map(|bastion| FrontBastion {
            bastion,
            colons: Vec::new(),
            convois: Vec::new(),
        })
        .collect();
    type Colon = (i32, String, bool, f64, i64);
    let colons: Vec<Colon> = sqlx::query_as(
        "select l.bastion, c.pseudo, l.compte_id = $2, sum(l.munitions_kg + l.carburant_kg + l.plaques), \
         sum(l.civisme)::bigint from bastion_livraisons l join comptes c on c.id = l.compte_id \
         where l.planete = $1 and l.cree_le > now() - interval '24 hours' \
         group by l.bastion, c.pseudo, l.compte_id order by 4 desc",
    )
    .bind(&planete)
    .bind(connecte.compte_id)
    .fetch_all(&mut *connexion)
    .await?;
    for (bastion, pseudo, moi, kg, civisme) in colons {
        if let Some(p) = usize::try_from(bastion).ok().and_then(|b| parts.get_mut(b)) {
            p.colons.push(ColonFront {
                pseudo,
                moi,
                kg,
                civisme,
            });
        }
    }
    let instant = maintenant_ms().div_euclid(1000);
    type Convoi = (i32, String, bool, f64, i64);
    let convois: Vec<Convoi> = sqlx::query_as(
        "select l.bastion, c.pseudo, l.compte_id = $2, l.munitions_kg + l.carburant_kg + l.plaques, l.arrivee \
         from bastion_livraisons l join comptes c on c.id = l.compte_id \
         where l.planete = $1 and not l.appliquee and l.arrivee > $3 order by l.arrivee",
    )
    .bind(&planete)
    .bind(connecte.compte_id)
    .bind(instant)
    .fetch_all(&mut *connexion)
    .await?;
    for (bastion, pseudo, moi, kg, arrivee) in convois {
        if let Some(p) = usize::try_from(bastion).ok().and_then(|b| parts.get_mut(b)) {
            p.convois.push(ConvoiFront {
                pseudo,
                moi,
                kg,
                arrivee,
            });
        }
    }
    Ok(Json(parts))
}
