//! D953 (cadre D948) : les lignes des Superviseurs, vues du serveur. Le moteur fait la route, la place libre et le
//! péage (`moteur::lignes`) ; le serveur sait l'état des Superviseurs (les sabotages des autres planètes, D817) et
//! les trains en route sur la planète (les courses prises, leur route), et il garde l'abonnement payé au Trésor.

use std::time::Duration;

use axum::extract::State;
use axum::Json;
use moteur::actions::Refus;
use moteur::donnees::{donnees_de, Donnees};
use moteur::types::Ligue;
use serde::Serialize;
use ts_rs::TS;

use crate::bases::{enregistrer, ma_base, mouvement_tresor, regle, ReponseBase};
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Les lignes de chaque Superviseur d'une planète à un instant.
pub(crate) struct EtatLignes {
    /// Par rang : en état, ouvertes (selon les dégâts), et celles que les joueurs peuvent prendre.
    pub totales: Vec<u32>,
    pub ouvertes: Vec<u32>,
    pub places: Vec<u32>,
    pub pct: Vec<f64>,
    /// D954 : les lignes que prennent les trains de la Capitale.
    pub capitale: Vec<u32>,
}

impl EtatLignes {
    pub fn places(&self, rang: usize) -> u32 {
        self.places.get(rang).copied().unwrap_or(0)
    }
}

/// L'état des lignes de la planète à l'instant `t`.
pub(crate) async fn lire(
    c: &mut sqlx::PgConnection,
    d: &Donnees,
    planete: &str,
    t: i64,
) -> Resultat<EtatLignes> {
    let r = &d.ligues.lignes;
    let niveaux = crate::front::niveaux_chantiers(&mut *c, planete).await?;
    let etats = crate::superviseurs::etats(&mut *c, planete, t).await?;
    // D954, D1155 : les trains d'État en route prennent la réserve de la Capitale.
    let reseau = crate::trains_etat::lire(&mut *c, planete, t, false).await?;
    let capitale = moteur::lignes::trains_capitale(&reseau, t);
    let mut e = EtatLignes {
        totales: Vec::new(),
        ouvertes: Vec::new(),
        places: Vec::new(),
        pct: Vec::new(),
        capitale: Vec::new(),
    };
    for rang in 0..d.carte.superviseurs.len() {
        let pct = etats.get(rang).map_or(100.0, |s| s.pct);
        let totales = moteur::lignes::totales(r, moteur::lignes::niveau(d, &niveaux, rang));
        let ouvertes = moteur::lignes::ouvertes(r, totales, pct);
        let prises = capitale.get(&rang).copied().unwrap_or(0);
        let places = moteur::lignes::pour_joueurs(r, ouvertes, prises);
        e.capitale.push(prises.min(ouvertes));
        e.totales.push(totales);
        e.ouvertes.push(ouvertes);
        e.places.push(places);
        e.pct.push(pct);
    }
    Ok(e)
}

/// Les lignes que les trains en route occupent : (Superviseur, chargement, arrivée).
pub(crate) async fn occupees(
    c: &mut sqlx::PgConnection,
    planete: &str,
    t: i64,
) -> Resultat<Vec<(usize, i64, i64)>> {
    let lignes: Vec<(Vec<i32>, i64, i64)> = sqlx::query_as(
        "select route, charge_le, arrivee from courses \
         where planete = $1 and etat = 'prise' and pille_le is null and arrivee > $2 \
         and charge_le is not null",
    )
    .bind(planete)
    .bind(t)
    .fetch_all(&mut *c)
    .await?;
    // D1859 : et ceux qui sont en tournée.
    let tournees: Vec<(usize, i64, i64)> = crate::etats_lus::colonies(&mut *c, Some(planete))
        .await?
        .iter()
        .filter_map(|x| x.etat.tournee.as_ref())
        .flat_map(|x| x.occupations())
        .filter(|&(_, _, fin)| fin > t)
        .collect();
    Ok(lignes
        .into_iter()
        .flat_map(|(route, debut, fin)| {
            route
                .into_iter()
                .filter_map(move |k| usize::try_from(k).ok().map(|k| (k, debut, fin)))
        })
        .chain(tournees)
        .collect())
}

/// Une prise de course à la fois par planète : la dernière ligne libre ne va pas à deux trains.
pub(crate) async fn verrouiller(c: &mut sqlx::PgConnection, planete: &str) -> Resultat<()> {
    sqlx::query("select pg_advisory_xact_lock(hashtext('lignes:' || $1))")
        .bind(planete)
        .execute(&mut *c)
        .await?;
    Ok(())
}

/// Un Superviseur, vu par un colon : ses lignes.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct LigneVue {
    pub gare: String,
    pub totales: u32,
    pub ouvertes: u32,
    /// Prises en ce moment par des trains.
    pub prises: u32,
    /// D954 : dont celles des trains de la Capitale.
    pub capitale: u32,
    pub pct: f64,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct Lignes {
    pub superviseurs: Vec<LigneVue>,
    /// Mon abonnement court jusqu'à cet instant (0 : aucun).
    #[ts(type = "number")]
    pub abonnement: i64,
    #[ts(type = "number")]
    pub maintenant: i64,
}

/// `GET /api/lignes` — les lignes des Superviseurs de ma planète, et mon abonnement.
pub async fn lignes(State(etat): State<Etat>, connecte: Connecte) -> Resultat<Json<Lignes>> {
    let mut connexion = etat.base.acquire().await?;
    let (_, planete, instant, base) =
        crate::courses::ma_lecture(&mut connexion, connecte.compte_id).await?;
    let d = donnees_de(&planete);
    let e = lire(&mut connexion, d, &planete, instant).await?;
    let prises = occupees(&mut connexion, &planete, instant).await?;
    let superviseurs = (0..d.carte.superviseurs.len())
        .map(|k| LigneVue {
            gare: moteur::superviseurs::cible(k),
            totales: e.totales[k],
            ouvertes: e.ouvertes[k],
            prises: prises
                .iter()
                .filter(|&&(s, debut, fin)| s == k && debut <= instant && instant < fin)
                .count() as u32
                + e.capitale[k],
            capitale: e.capitale[k],
            pct: e.pct[k],
        })
        .collect();
    Ok(Json(Lignes {
        superviseurs,
        abonnement: base.abonnement_lignes,
        maintenant: instant,
    }))
}

/// `POST /api/lignes/abonner` — un Logistic s'abonne aux lignes (plus de péage), payé au Trésor de la planète ; un
/// abonnement en cours est prolongé.
pub async fn abonner(State(etat): State<Etat>, connecte: Connecte) -> Resultat<Json<ReponseBase>> {
    let cle = format!("lignes:{}", connecte.compte_id);
    if !etat.limites.autoriser(&cle, 10, Duration::from_secs(60)) {
        return Err(ErreurApi::TropDeDemandes);
    }
    let mut transaction = etat.base.begin().await?;
    let mut moi = ma_base(&mut transaction, connecte.compte_id).await?;
    let r = &donnees_de(&moi.planete).ligues.lignes;
    if moi.etat.ligue != Some(Ligue::Logistic) {
        return Err(regle(Refus::LigueRequise));
    }
    moteur::actions::abonnement_permis(&moi.etat, moi.etat.abonnement_lignes > moi.instant)
        .map_err(regle)?;
    if moi.etat.tx < r.abonnement_tx {
        return Err(regle(Refus::TxInsuffisants));
    }
    moi.etat.tx -= r.abonnement_tx;
    moteur::transactions::relever(&mut moi.etat, moi.instant, "abonnement_lignes", None);
    moi.etat.abonnement_lignes = moi.etat.abonnement_lignes.max(moi.instant)
        + (r.abonnement_jours * 86_400.0).round() as i64;
    mouvement_tresor(&mut transaction, &moi.planete, r.abonnement_tx).await?;
    enregistrer(&mut transaction, moi.id, &moi.etat).await?;
    transaction.commit().await?;
    Ok(moi.reponse(&etat, &connecte))
}

/// D955 (Preda, 14/12 : le péage va « à la région ») : le péage d'une course va, Superviseur par Superviseur, au
/// chantier de la Gare de sa région (D937) : les péages font monter ses lignes. Chaque part entre comme TX dans ce qu'il
/// manque au chantier pour son prochain niveau ; il passe le niveau si ses plaques sont déjà réunies. Ce qui dépasse
/// (chantier au maximum, ou TX déjà réunis) va au Trésor de la planète.
pub(crate) async fn verser_peage(
    c: &mut sqlx::PgConnection,
    d: &Donnees,
    planete: &str,
    route: &[usize],
    peage: i64,
) -> Resultat<()> {
    if peage <= 0 || route.is_empty() {
        return Ok(());
    }
    let fiche = d
        .chantiers
        .chantiers
        .iter()
        .find(|f| f.id == moteur::batiments_etat::GARE);
    let n = route.len() as i64;
    let mut au_tresor = 0;
    for (i, &k) in route.iter().enumerate() {
        // Le reste de la division va à la première part.
        let part = peage / n + if i == 0 { peage % n } else { 0 };
        let (Some(fiche), Some(region)) = (fiche, moteur::regions::du_superviseur(d, k)) else {
            au_tresor += part;
            continue;
        };
        let cle = moteur::regions::cle(&fiche.id, &region);
        sqlx::query("select 1 from chantiers where planete = $1 and id = $2 for update")
            .bind(planete)
            .bind(&cle)
            .execute(&mut *c)
            .await?;
        let ligne: Option<(i32, i64, f64, Option<i64>)> = sqlx::query_as(
            "select niveau, tx, quantite, travaux_fin from chantiers_a_jour where planete = $1 and id = $2",
        )
        .bind(planete)
        .bind(&cle)
        .fetch_optional(&mut *c)
        .await?;
        let (niveau, tx, quantite, travaux) = ligne.unwrap_or((0, 0, 0.0, None));
        // D1427 : en travaux, elle n'a pas besoin d'argent.
        let Some(besoin) = fiche
            .besoin(u32::try_from(niveau).unwrap_or(0))
            .filter(|_| travaux.is_none())
        else {
            au_tresor += part;
            continue;
        };
        let donne = part.min((besoin.tx - tx).max(0));
        au_tresor += part - donne;
        if donne <= 0 {
            continue;
        }
        let (tx, quantite, travaux) =
            if tx + donne >= besoin.tx && quantite >= besoin.quantite - 1e-9 {
                let reel = crate::bases::maintenant_ms().div_euclid(1000);
                (0, 0.0, Some(reel + d.chantiers.travaux_s))
            } else {
                (tx + donne, quantite, None)
            };
        sqlx::query(
            "insert into chantiers (planete, id, niveau, tx, quantite, travaux_fin) values ($1, $2, $3, $4, $5, $6) \
             on conflict (planete, id) do update set niveau = excluded.niveau, tx = excluded.tx, \
             quantite = excluded.quantite, travaux_fin = excluded.travaux_fin",
        )
        .bind(planete)
        .bind(&cle)
        .bind(niveau)
        .bind(tx)
        .bind(quantite)
        .bind(travaux)
        .execute(&mut *c)
        .await?;
    }
    if au_tresor > 0 {
        crate::bases::mouvement_tresor(&mut *c, planete, au_tresor).await?;
    }
    Ok(())
}
