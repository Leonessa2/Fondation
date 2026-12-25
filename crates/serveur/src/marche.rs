//! D1850 : le marché des actions et des monnaies, commun à tous les colons ([`moteur::cotations`]). La cloche sonne tous
//! les quarts d'heure, même si personne ne joue : le serveur tire les mouvements au hasard, annonce les nouvelles des
//! compagnies, garde les cotations pour les courbes, puis passe les ordres en attente dont le prix est atteint (D1851).
//!
//! Une base est toujours verrouillée avant le marché, jamais l'inverse.

use std::collections::BTreeMap;

use axum::extract::{Query, State};
use axum::Json;
use moteur::bourse::FONDS;
use moteur::cotations::{Marche, MarcheVu, NouvelleBourse, MONNAIE, RATTRAPAGE_MAX};
use moteur::donnees::{donnees, PLANETES_OUVERTES};
use moteur::etat::EtatBase;
use moteur::types::IdBatiment;
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::{ecrire_etat, lire_etat, maintenant_ms, Horloge};
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

const HEURE_S: i64 = 3600;
/// Les nouvelles montrées, et depuis quand (heures).
const NOUVELLES_MAX: i64 = 12;
const NOUVELLES_H: i64 = 48;
/// Un fait de la planète compte s'il a moins de tant d'heures : un raid s'annonce parfois après coup.
const FAIT_H: i64 = 2;
/// Les cotations gardées (jours) et les points d'une courbe, au plus.
const GARDE_J: i64 = 31;
const POINTS: i64 = 97;

fn illisible(erreur: impl std::fmt::Display) -> ErreurApi {
    tracing::error!("marché illisible : {erreur}");
    ErreurApi::Interne
}

fn lire_json<T: serde::de::DeserializeOwned>(texte: &str) -> Resultat<T> {
    serde_json::from_str(texte).map_err(illisible)
}

fn en_json<T: Serialize>(valeur: &T) -> Resultat<String> {
    serde_json::to_string(valeur).map_err(illisible)
}

/// Un tirage entre 0 et 1, que personne ne peut prévoir. Le générateur du système en panne, le cours ne bouge pas.
fn hasard() -> f64 {
    let mut octets = [0u8; 8];
    if let Err(erreur) = getrandom::fill(&mut octets) {
        tracing::error!("générateur aléatoire : {erreur}");
        return 0.5;
    }
    (u64::from_le_bytes(octets) >> 11) as f64 / (1u64 << 53) as f64
}

/// Ce que les bases voient du marché.
async fn montrer(c: &mut PgConnection, marche: &Marche) -> Resultat<()> {
    let d = donnees();
    let s = d.ligues.bourse.cloche_s;
    let hier: Option<String> = sqlx::query_scalar(
        "select cotes::text from cotations where cloche >= $1 order by cloche limit 1",
    )
    .bind(marche.cloche - 24 * HEURE_S / s)
    .fetch_optional(&mut *c)
    .await?;
    let hier: BTreeMap<String, f64> = match hier {
        Some(texte) => lire_json(&texte)?,
        None => marche.cotes(d),
    };
    let nouvelles: Vec<NouvelleBourse> =
        sqlx::query_as::<_, (i64, String, String, bool, bool, String)>(
            "select le, planete, compagnie, hausse, forte, sujet from nouvelles_bourse \
         where le > $1 order by le desc, id desc limit $2",
        )
        .bind(marche.cloche * s - NOUVELLES_H * HEURE_S)
        .bind(NOUVELLES_MAX)
        .fetch_all(&mut *c)
        .await?
        .into_iter()
        .map(
            |(le, planete, compagnie, hausse, forte, sujet)| NouvelleBourse {
                le,
                planete,
                compagnie,
                hausse,
                forte,
                sujet,
            },
        )
        .collect();
    sqlx::query(
        "insert into marche (cloche, etat, vu, monnaies) values ($1, $2::jsonb, $3::jsonb, $4::jsonb) \
         on conflict (seule) do update set cloche = excluded.cloche, etat = excluded.etat, vu = excluded.vu, \
         monnaies = excluded.monnaies",
    )
    .bind(marche.cloche)
    .bind(en_json(marche)?)
    .bind(en_json(&marche.vu(d, hier.clone(), nouvelles, true))?)
    .bind(en_json(&marche.vu(d, hier, Vec::new(), false))?)
    .execute(&mut *c)
    .await?;
    Ok(())
}

async fn noter(c: &mut PgConnection, n: &NouvelleBourse) -> Resultat<()> {
    sqlx::query(
        "insert into nouvelles_bourse (le, planete, compagnie, hausse, forte, sujet) values ($1, $2, $3, $4, $5, $6)",
    )
    .bind(n.le)
    .bind(&n.planete)
    .bind(&n.compagnie)
    .bind(n.hausse)
    .bind(n.forte)
    .bind(&n.sujet)
    .execute(&mut *c)
    .await?;
    Ok(())
}

/// D1857 : PNN annonce à toute la planète la fin d'une petite compagnie, rachetée ou en faillite.
async fn fin_annoncee(c: &mut PgConnection, n: &NouvelleBourse, maintenant: i64) -> Resultat<()> {
    if !matches!(n.sujet.as_str(), "rachat" | "faillite") {
        return Ok(());
    }
    let nouvelle = crate::superviseurs::Nouvelle {
        planete: &n.planete,
        genre: &n.sujet,
        pillard: "",
        origine: &n.planete,
        superviseur: None,
        cible: Some(&n.compagnie),
        defenseur: None,
        dans_s: (n.le - maintenant).min(0) as f64,
    };
    crate::superviseurs::annoncer(c, &nouvelle).await
}

/// D1852, D1854 : ce que les colons viennent de faire (sabotages, missiles, raids, bastions tombés, que PNN annonce) touche
/// parfois une compagnie.
async fn faits(c: &mut PgConnection, marche: &mut Marche, maintenant: i64) -> Resultat<()> {
    let recents: Vec<(String, String, Option<String>)> = sqlx::query_as(
        "select planete, genre, cible from nouvelles \
         where paru_le <= now() and paru_le > now() - make_interval(hours => $1) order by paru_le",
    )
    .bind(FAIT_H as i32)
    .fetch_all(&mut *c)
    .await?;
    for (planete, genre, cible) in recents {
        let fait = (planete.as_str(), genre.as_str(), cible.as_deref());
        if let Some(n) = marche.reagir(donnees(), fait, maintenant, &mut hasard) {
            noter(c, &n).await?;
        }
        // D1856 : une attaque près d'une Métropole touche aussi la petite compagnie de la ville.
        if let Some(n) = marche.toucher_ville(donnees(), fait, maintenant, &mut hasard) {
            noter(c, &n).await?;
        }
    }
    Ok(())
}

/// D1853 : ce que tous les Traders tiennent de chaque compagnie, au prix de référence.
async fn tenus(c: &mut PgConnection) -> Resultat<BTreeMap<String, f64>> {
    let nombres: Vec<(String, f64)> = sqlx::query_as(
        "select split_part(k, ':', 2), sum((v->>'nombre')::float8) \
         from bases, jsonb_each(etat->'portefeuille') as p(k, v) where etat->>'ligue' = 'trader' group by 1",
    )
    .fetch_all(&mut *c)
    .await?;
    let compagnies = &donnees().ligues.bourse.compagnies;
    Ok(nombres
        .into_iter()
        .filter_map(|(id, n)| {
            let prix = compagnies.iter().find(|c| c.id == id)?.prix;
            Some((id, n * prix))
        })
        .collect())
}

/// Sonne les cloches en retard ; rend vrai s'il y en avait. Deux serveurs en même temps n'en sonnent qu'une.
async fn sonner(base: &PgPool, maintenant: i64) -> Resultat<bool> {
    let d = donnees();
    let cloche = maintenant.div_euclid(d.ligues.bourse.cloche_s);
    let derniere: Option<i64> = sqlx::query_scalar("select cloche from marche")
        .fetch_optional(base)
        .await?;
    if derniere.is_some_and(|c| c >= cloche) {
        return Ok(false);
    }
    let mut transaction = base.begin().await?;
    // Le verrou de la cloche : la ligne n'existe pas encore au tout premier passage.
    sqlx::query("select pg_advisory_xact_lock(1850)")
        .execute(&mut *transaction)
        .await?;
    let etat: Option<String> = sqlx::query_scalar("select etat::text from marche for update")
        .fetch_optional(&mut *transaction)
        .await?;
    let mut marche: Marche = match etat {
        Some(texte) => lire_json(&texte)?,
        // Le marché ouvre avec une semaine de cotations : ses courbes ne commencent pas vides.
        None => Marche::ouvrir(d, cloche - RATTRAPAGE_MAX, &mut hasard),
    };
    marche.traders = sqlx::query_scalar::<_, i64>(
        "select count(*) from bases where etat->>'ligue' = 'trader' and etat->'installes' ? 'bourse' \
         and modifie_le > now() - interval '3 days'",
    )
    .fetch_one(&mut *transaction)
    .await? as u32;
    marche.tenus = tenus(&mut transaction).await?;
    let retard = marche.retard(cloche);
    for _ in 0..retard {
        for n in marche.sonner(d, &mut hasard) {
            noter(&mut transaction, &n).await?;
            fin_annoncee(&mut transaction, &n, maintenant).await?;
        }
        sqlx::query(
            "insert into cotations (cloche, cotes) values ($1, $2::jsonb) on conflict do nothing",
        )
        .bind(marche.cloche)
        .bind(en_json(&marche.cotes(d))?)
        .execute(&mut *transaction)
        .await?;
    }
    if retard > 0 {
        faits(&mut transaction, &mut marche, maintenant).await?;
        let par_jour = 24 * HEURE_S / d.ligues.bourse.cloche_s;
        sqlx::query("delete from cotations where cloche < $1")
            .bind(cloche - GARDE_J * par_jour)
            .execute(&mut *transaction)
            .await?;
        sqlx::query("delete from nouvelles_bourse where le < $1")
            .bind(maintenant - 7 * 24 * HEURE_S)
            .execute(&mut *transaction)
            .await?;
        montrer(&mut transaction, &marche).await?;
    }
    transaction.commit().await?;
    Ok(retard > 0)
}

/// Le serveur l'appelle toutes les quelques secondes : il ne se passe rien entre deux cloches.
pub async fn avancer(base: &PgPool) -> Resultat<()> {
    if sonner(base, maintenant_ms().div_euclid(1000)).await? {
        passer_les_ordres(base).await?;
        crate::placements::relever(base).await?;
    }
    Ok(())
}

/// D1851 : les ordres en attente de tous les colons, un colon à la fois.
async fn passer_les_ordres(base: &PgPool) -> Resultat<()> {
    let ids: Vec<Uuid> =
        sqlx::query_scalar("select id from bases where etat->'ordres_bourse' is not null")
            .fetch_all(base)
            .await?;
    for id in ids {
        if let Err(erreur) = ordres_de(base, id).await {
            tracing::error!("ordres de Bourse de la base {id} : {erreur:?}");
        }
    }
    Ok(())
}

async fn ordres_de(base: &PgPool, id: Uuid) -> Resultat<()> {
    let mut transaction = base.begin().await?;
    let ligne: Option<(String, i64, i16, i64)> = sqlx::query_as(
        "select etat::text, decalage_s, vitesse, vitesse_depuis from bases where id = $1 for update",
    )
    .bind(id)
    .fetch_optional(&mut *transaction)
    .await?;
    let Some((texte, decalage_s, vitesse, vitesse_depuis)) = ligne else {
        return Ok(());
    };
    let horloge = Horloge {
        decalage_s,
        vitesse,
        vitesse_depuis,
    };
    let mut etat = lire_etat(&texte)?;
    if etat.perdue.is_some() {
        return Ok(());
    }
    let instant = horloge.heure(maintenant_ms());
    moteur::temps::avancer_avec(etat.donnees(), &mut etat, instant);
    lire(&mut transaction, &mut etat, true).await?;
    if moteur::bourse::passer_ordres(etat.donnees(), &mut etat, instant) == 0 {
        return Ok(());
    }
    peser(&mut transaction, &mut etat).await?;
    sqlx::query("update bases set etat = $2::jsonb where id = $1")
        .bind(id)
        .bind(ecrire_etat(&etat)?)
        .execute(&mut *transaction)
        .await?;
    transaction.commit().await?;
    Ok(())
}

/// Écrit dans la base ce qu'elle voit du marché ; `ordre` : elle va en passer un, le cours ne bouge plus d'ici là.
pub(crate) async fn lire(c: &mut PgConnection, etat: &mut EtatBase, ordre: bool) -> Resultat<()> {
    let requete = match (etat.installe(IdBatiment::Bourse), ordre) {
        (true, true) => "select vu::text from marche for update",
        (true, false) => "select vu::text from marche",
        (false, _) => "select monnaies::text from marche",
    };
    let vu: Option<String> = sqlx::query_scalar(requete).fetch_optional(&mut *c).await?;
    etat.marche = match vu {
        Some(texte) => lire_json(&texte)?,
        None => MarcheVu::default(),
    };
    // D1856 : une petite compagnie finie depuis sa dernière visite paie ses actions.
    let instant = etat.calcule_le;
    moteur::bourse::solder(etat.donnees(), etat, instant);
    Ok(())
}

/// D1865 : toutes les cotations, même si la Bourse est rangée : pour connaître le résultat d'un Trader.
pub(crate) async fn lire_tout(c: &mut PgConnection, etat: &mut EtatBase) -> Resultat<()> {
    let vu: Option<String> = sqlx::query_scalar("select vu::text from marche")
        .fetch_optional(&mut *c)
        .await?;
    if let Some(texte) = vu {
        etat.marche = lire_json(&texte)?;
        let instant = etat.calcule_le;
        moteur::bourse::solder(etat.donnees(), etat, instant);
    }
    Ok(())
}

/// Les ordres que la base vient de passer pèsent sur le cours de tous.
pub(crate) async fn peser(c: &mut PgConnection, etat: &mut EtatBase) -> Resultat<()> {
    let ordres = std::mem::take(&mut etat.mouvements_bourse);
    if ordres.is_empty() {
        return Ok(());
    }
    let texte: Option<String> = sqlx::query_scalar("select etat::text from marche for update")
        .fetch_optional(&mut *c)
        .await?;
    let Some(texte) = texte else {
        return Ok(());
    };
    let mut marche: Marche = lire_json(&texte)?;
    for (cle, poids) in ordres {
        if let Some((planete, compagnie)) = cle.split_once(':') {
            marche.peser(planete, compagnie, poids);
        }
    }
    montrer(c, &marche).await
}

#[derive(Deserialize)]
pub struct DemandeCourbe {
    /// Une compagnie, « indice » ou « monnaie ».
    quoi: String,
    heures: i64,
}

/// Une courbe par planète : [heure, valeur rapportée à la référence].
#[derive(Serialize, TS)]
#[ts(export)]
pub struct CourbesBourse {
    #[ts(type = "Record<string, [number, number][]>")]
    pub planetes: BTreeMap<String, Vec<(i64, f64)>>,
}

/// `GET /api/bourse/courbes?quoi=sellr&heures=24` : la même action sur chaque planète.
pub async fn courbes(
    State(etat): State<Etat>,
    connecte: Connecte,
    Query(demande): Query<DemandeCourbe>,
) -> Resultat<Json<CourbesBourse>> {
    let r = &donnees().ligues.bourse;
    let quoi = if demande.quoi == FONDS {
        "indice"
    } else {
        demande.quoi.as_str()
    };
    let petite = |q: &str| {
        let ville = moteur::locales::ville(q);
        ville.is_some_and(|v| moteur::locales::villes(donnees()).any(|(_, x)| x == v))
    };
    let connue = |q: &str| {
        q == "indice" || q == MONNAIE || petite(q) || r.compagnies.iter().any(|c| c.id == q)
    };
    let a_une_bourse: bool = sqlx::query_scalar(
        "select exists (select 1 from bases where compte_id = $1 and etat->'installes' ? 'bourse')",
    )
    .bind(connecte.compte_id)
    .fetch_one(&etat.base)
    .await?;
    if !a_une_bourse || !connue(quoi) {
        return Err(ErreurApi::Introuvable);
    }
    let fin = maintenant_ms().div_euclid(1000 * r.cloche_s);
    let cloches = demande.heures.clamp(1, GARDE_J * 24) * HEURE_S / r.cloche_s;
    let pas = (cloches / (POINTS - 1)).max(1);
    let lignes: Vec<(i64, String)> = sqlx::query_as(
        "select cloche, cotes::text from cotations \
         where cloche >= $1 - $2 and ($1 - cloche) % $3 = 0 order by cloche",
    )
    .bind(fin)
    .bind(cloches)
    .bind(pas)
    .fetch_all(&etat.base)
    .await?;
    let mut planetes: BTreeMap<String, Vec<(i64, f64)>> = BTreeMap::new();
    for (cloche, texte) in lignes {
        let cotes: BTreeMap<String, f64> = lire_json(&texte)?;
        for p in PLANETES_OUVERTES {
            let lue = |quoi: &str| cotes.get(&moteur::cotations::cle(p, quoi)).copied();
            let valeur = if quoi == "indice" {
                let toutes: Vec<f64> = r.compagnies.iter().filter_map(|c| lue(&c.id)).collect();
                toutes.iter().sum::<f64>() / toutes.len().max(1) as f64
            } else {
                // D1856 : une petite compagnie n'a de cours que chez elle, depuis qu'elle existe.
                match lue(quoi) {
                    Some(x) => x,
                    None if petite(quoi) => continue,
                    None => 1.0,
                }
            };
            let points = planetes.entry(p.to_string()).or_default();
            points.push((cloche * r.cloche_s, valeur));
        }
    }
    Ok(Json(CourbesBourse { planetes }))
}
