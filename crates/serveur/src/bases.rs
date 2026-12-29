//! La base du joueur : lecture, actions, classement.
//!
//! Le serveur est l'arbitre. Chaque action est une transaction : on verrouille la base du joueur,
//! le moteur la fait avancer jusqu'à « maintenant » et applique l'action, on enregistre.
//! Une lecture ne réécrit rien : la production se calcule à la demande (PLAN-RUST §0.4).
//!
//! Chaque base a son horloge (D556) : l'heure réelle, sauf sur un serveur d'essai où un compte
//! autorisé a accéléré le temps de sa base.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::extract::{Query, State};
use axum::Json;
use moteur::actions::{self, Action};
use moteur::badges::MesureBadge;
use moteur::etat::EtatBase;
use serde::{Deserialize, Serialize};
use sqlx::Connection as _;
use ts_rs::TS;
use uuid::Uuid;

use crate::comptes::Connecte;
use crate::config::Environnement;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Ce que le serveur renvoie après une lecture ou une action sur la base.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct ReponseBase {
    pub nom: String,
    pub planete: String,
    /// L'état enregistré ; l'interface le fait avancer elle-même avec le moteur (WebAssembly).
    pub etat: EtatBase,
    /// L'heure du jeu pour cette base (secondes), pour que l'interface cale son horloge dessus.
    #[ts(type = "number")]
    pub maintenant: i64,
    /// La vitesse du temps de cette base (D556) : 1 en temps normal.
    pub vitesse: u8,
    /// Vrai si le joueur peut la régler (serveur d'essai, compte autorisé).
    pub temps_reglable: bool,
}

/// Ce que demande le réglage de la vitesse du temps (D556).
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeVitesse {
    pub vitesse: u8,
}

/// Les vitesses possibles du temps (D556).
pub const VITESSES: [u8; 3] = [1, 5, 10];

/// L'horloge d'une base (D556), telle qu'elle est enregistrée.
#[derive(Clone, Copy)]
pub(crate) struct Horloge {
    pub(crate) decalage_s: i64,
    pub(crate) vitesse: i16,
    pub(crate) vitesse_depuis: i64,
}

impl Horloge {
    /// L'heure du jeu (secondes) quand l'heure réelle vaut `reel_ms` (millisecondes) : compter en
    /// millisecondes évite qu'un arrondi d'une seconde devienne dix secondes de jeu à la vitesse 10.
    pub(crate) fn heure(self, reel_ms: i64) -> i64 {
        let ecoule_ms = (reel_ms - self.vitesse_depuis * 1000).max(0);
        let avance_ms = self.decalage_s * 1000 + (i64::from(self.vitesse) - 1) * ecoule_ms;
        (reel_ms + avance_ms).div_euclid(1000)
    }

    pub(crate) fn vitesse(self) -> u8 {
        u8::try_from(self.vitesse).unwrap_or(1)
    }
}

/// Vrai si ce joueur peut régler la vitesse du temps de sa base : jamais en prod (D556).
pub(crate) fn temps_reglable(etat: &Etat, connecte: &Connecte) -> bool {
    etat.config.environnement != Environnement::Prod
        && etat
            .config
            .comptes_temps
            .contains(&connecte.email.to_lowercase())
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct LigneClassement {
    pub rang: u32,
    pub pseudo: String,
    #[ts(type = "number")]
    pub points: i64,
    pub moi: bool,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct Classement {
    /// Les 50 premiers, et le joueur.
    pub lignes: Vec<LigneClassement>,
    /// Nombre de colons classés.
    pub total: u32,
    /// Matricule du joueur : son numéro d'arrivée (D540).
    pub matricule: u32,
    /// Instant de son arrivée (secondes).
    #[ts(type = "number")]
    pub arrivee: i64,
}

/// Une base voisine sur la carte de la planète (D583) : son nom et sa place.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct Voisin {
    pub nom: String,
    pub point: [f64; 2],
    /// Vrai si elle est de la ligue du joueur ; on ne sait rien de la ligue des autres (D700).
    pub allie: bool,
    /// D1180 : abandonnée (son colon n'a rien fait depuis 7 jours) : une flotte armée arrêtée dessus peut l'attaquer.
    pub abandonnee: bool,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct Voisins {
    pub voisins: Vec<Voisin>,
    /// Les points d'intérêt des autres colons de la planète, devenus publics (D631).
    pub interets: Vec<InteretPublic>,
    /// Les butins des événements publics déjà ramassés sur la planète (D636).
    pub butins_pris: Vec<String>,
    /// Les flottes de la Capitale envoyées contre des camps de marché noir dénoncés (D638).
    pub raids: Vec<moteur::marche_noir::Raid>,
    /// D1461 : les stations marchandes déployées des autres colons.
    pub stations: Vec<StationVoisine>,
}

/// D1461 : la station marchande déployée d'un autre colon, et ce qu'elle vend.
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct StationVoisine {
    /// La base de son Trader, et le rang de la flotte.
    pub base: String,
    pub flotte: usize,
    pub nom: String,
    pub point: moteur::donnees::Point,
    pub offres: Vec<moteur::stations::OffreStation>,
}

/// Les flottes de la Capitale envoyées contre les camps dénoncés de cette planète (D638), depuis un jour.
async fn raids<'e, E: sqlx::PgExecutor<'e>>(
    executeur: E,
    planete: &str,
) -> Resultat<Vec<moteur::marche_noir::Raid>> {
    let lignes: Vec<(String, i64)> = sqlx::query_as(
        "select id, depart from camps_denonces where planete = $1 and cree_le > now() - interval '1 day'",
    )
    .bind(planete)
    .fetch_all(executeur)
    .await?;
    let d = moteur::donnees::donnees_de(planete);
    let r = &d.marche_noir.regles;
    Ok(lignes
        .into_iter()
        .filter_map(|(id, depart)| {
            let camp = moteur::marche_noir::entre(d, depart, depart)
                .into_iter()
                .find(|c| c.id == id)?;
            Some(moteur::marche_noir::Raid {
                camp: id,
                point: camp.point,
                depart,
                arrivee: depart + r.raid_s,
            })
        })
        .collect())
}

/// Les événements à ramasser des périodes récentes de la planète (D652). Le nombre de la période en
/// cours est fixé à la première lecture : selon les colons actifs dans la dernière heure, moins les
/// événements qui attendent encore d'être ramassés.
async fn activite(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    instant: i64,
) -> Resultat<moteur::evenements::Activite> {
    let d = moteur::donnees::donnees_de(planete);
    let periode = moteur::evenements::periode(d, instant);
    let mut lignes = sqlx::query_as::<_, (i64, i32)>(
        "select periode, nombre from activite_evenements where planete = $1 and periode > $2",
    )
    .bind(planete)
    .bind(periode - 12)
    .fetch_all(&mut *connexion)
    .await?;
    if !lignes.iter().any(|(p, _)| *p == periode) {
        let avant: moteur::evenements::Activite = lignes
            .iter()
            .map(|&(p, n)| (p, u32::try_from(n).unwrap_or(0)))
            .collect();
        let pris: Vec<String> = sqlx::query_scalar(
            "select id from butins_pris where planete = $1 and pris_le > now() - interval '1 day'",
        )
        .bind(planete)
        .fetch_all(&mut *connexion)
        .await?;
        let en_cours = moteur::evenements::actifs(d, &avant, instant)
            .into_iter()
            .filter(|b| b.id.ends_with("-0") && b.id.contains('.') && !pris.contains(&b.id))
            .count();
        // D1178 : les colons actifs dans la dernière heure, et les secteurs de la carte où ils sont : les événements de
        // la période y tombent d'abord.
        let actifs: Vec<String> = sqlx::query_scalar(
            "select etat::text from bases where planete = $1 and modifie_le > now() - interval '1 hour'",
        )
        .bind(planete)
        .fetch_all(&mut *connexion)
        .await?;
        let colons = actifs.len();
        let secteurs: std::collections::BTreeSet<u32> = actifs
            .iter()
            .filter_map(|texte| lire_etat(texte).ok())
            .filter(|b| b.tutoriel >= moteur::etat::TUTO_LIBRE)
            .map(|b| moteur::evenements::secteur(d, b.position(d)))
            .collect();
        let nombre = moteur::evenements::valeur(
            moteur::evenements::nombre(d, u32::try_from(colons).unwrap_or(0), en_cours),
            &secteurs.into_iter().collect::<Vec<_>>(),
        );
        sqlx::query(
            "insert into activite_evenements (planete, periode, nombre) values ($1, $2, $3)              on conflict do nothing",
        )
        .bind(planete)
        .bind(periode)
        .bind(i32::try_from(nombre).unwrap_or(0))
        .execute(&mut *connexion)
        .await?;
        lignes = sqlx::query_as::<_, (i64, i32)>(
            "select periode, nombre from activite_evenements where planete = $1 and periode > $2",
        )
        .bind(planete)
        .bind(periode - 12)
        .fetch_all(&mut *connexion)
        .await?;
    }
    Ok(lignes
        .into_iter()
        .map(|(p, n)| (p, u32::try_from(n).unwrap_or(0)))
        .collect())
}

/// Vrai si l'action dénonce un camp, seule ou dans un lot.
fn denonce(action: &Action) -> Option<&str> {
    match action {
        Action::DenoncerCamp { camp } => Some(camp),
        Action::Lot { actions } => actions.iter().find_map(denonce),
        _ => None,
    }
}

/// Un point d'intérêt repéré par un autre colon, que tout le monde voit maintenant (D631).
#[derive(Serialize, TS)]
#[ts(export)]
pub struct InteretPublic {
    /// La base qui l'a repéré : on la donne pour le récupérer.
    pub base: String,
    /// Le nom de cette base.
    pub repere_par: String,
    pub point: moteur::interet::PointInteret,
}

/// Ce que demande la récupération d'un point d'intérêt d'un autre colon (D631).
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeInteret {
    pub base: String,
    pub numero: u32,
    pub flotte: u32,
}

/// Ramasser un butin d'un événement public (D636).
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeButin {
    pub id: String,
    pub flotte: u32,
}

fn maintenant() -> i64 {
    maintenant_ms().div_euclid(1000)
}

pub(crate) fn maintenant_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// Lit une base, mise à la version du jeu (D1430) : celle d'un colon absent depuis longtemps garde sinon ce que le jeu
/// n'a plus, et arrêtait la page EDG de toute la planète.
pub(crate) fn lire_etat(texte: &str) -> Resultat<EtatBase> {
    let mut etat: EtatBase = serde_json::from_str(texte).map_err(|erreur| {
        tracing::error!("état de base illisible : {erreur}");
        ErreurApi::Interne
    })?;
    etat.mettre_a_jour();
    Ok(etat)
}

pub(crate) fn ecrire_etat(etat: &EtatBase) -> Resultat<String> {
    serde_json::to_string(etat).map_err(|erreur| {
        tracing::error!("état de base non enregistrable : {erreur}");
        ErreurApi::Interne
    })
}

/// Le nom de la base : « Avant-poste de Varek », mais « Avant-poste d’Essai » devant une voyelle.
pub(crate) fn nom_de_base(pseudo: &str) -> String {
    let voyelle = pseudo
        .chars()
        .next()
        .is_some_and(|c| "AEIOUYÀÂÄÉÈÊËÎÏÔÖÙÛÜaeiouyàâäéèêëîïôöùûü".contains(c));
    if voyelle {
        format!("Avant-poste d’{pseudo}")
    } else {
        format!("Avant-poste de {pseudo}")
    }
}

/// Les coups que cette base a portés aux couvées, appliqués à l'état commun de chacune, une seule fois.
pub(crate) async fn porter_coups(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    compte_id: Uuid,
    base: &mut EtatBase,
) -> Resultat<()> {
    let r = &moteur::donnees::donnees_de(planete).flottes.combat;
    for coup in std::mem::take(&mut base.coups_couvees) {
        let ruche = i32::try_from(coup.ruche).unwrap_or(i32::MAX);
        let nouveau = sqlx::query(
            "insert into couvee_coups (planete, compte_id, ruche, instant) values ($1, $2, $3, $4)              on conflict do nothing",
        )
        .bind(planete)
        .bind(compte_id)
        .bind(ruche)
        .bind(coup.instant)
        .execute(&mut *connexion)
        .await?;
        if nouveau.rows_affected() == 0 {
            continue;
        }
        // D1321 (lot L2) : sa garde tuée et ses tourelles tombées sortent de son stock ; rasée, elle perd tout son stock.
        crate::hordes::pertes_couvee(
            &mut *connexion,
            planete,
            ruche,
            (coup.garde_mortes, coup.tourelles_perdues, coup.detruite),
            coup.instant,
        )
        .await?;
        if coup.detruite {
            sqlx::query(
                "update couvees set detruite_le = $3, nee_le = $3 + $4, sante = 1                  where planete = $1 and ruche = $2 and detruite_le is null",
            )
            .bind(planete)
            .bind(ruche)
            .bind(coup.instant)
            .bind(r.repousse_s)
            .execute(&mut *connexion)
            .await?;
        } else {
            // Un coup porté sur une couvée déjà entamée ailleurs : elle reste debout, à peine.
            sqlx::query(
                "update couvees set sante = greatest(sante - $3, 0.01)                  where planete = $1 and ruche = $2 and detruite_le is null",
            )
            .bind(planete)
            .bind(ruche)
            .bind(coup.degats)
            .execute(&mut *connexion)
            .await?;
        }
    }
    Ok(())
}

/// Le premier emplacement libre de la planète (D292), dans l'ordre d'arrivée. Quand les 80 du lancement
/// sont pris : l'emplacement d'essai commun (0), en attendant d'ouvrir d'autres places (PROVISOIRE, D583).
/// Les couvées partagées de la planète (D682). Les coups que la base a portés sont comptés une fois
/// (une ligne par coup dans `couvee_coups`) ; puis la base reçoit l'état commun de chaque couvée : sa
/// naissance, sa santé, et si un autre colon l'a rasée.
async fn couvees(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    compte_id: Uuid,
    base: &mut EtatBase,
    instant: i64,
) -> Resultat<()> {
    // D861 : le front d'abord, ses bastions ravitaillés usent les couvées qu'ils tiennent.
    crate::front::synchroniser(&mut *connexion, planete, compte_id, base, instant).await?;
    let d = moteur::donnees::donnees_de(planete);
    let r = &d.flottes.combat;
    let n = r.niveaux.max(1);
    let depuis = if base.couvees_depuis > 0 {
        base.couvees_depuis
    } else {
        instant
    };
    // Les couvées encore inconnues du serveur naissent comme la base les voyait jusque-là.
    let (mut ruches, mut nees, mut detruites) = (Vec::new(), Vec::new(), Vec::new());
    for ruche in 0..d.carte.ruches.len() {
        let (nee_le, detruite_le) = match base.ruches_detruites.get(&ruche) {
            Some(&t) if instant < t + r.repousse_s => (t + r.repousse_s, Some(t)),
            _ => (depuis - (ruche % n) as i64 * r.palier_s, None),
        };
        ruches.push(i32::try_from(ruche).unwrap_or(i32::MAX));
        nees.push(nee_le);
        detruites.push(detruite_le);
    }
    sqlx::query(
        "insert into couvees (planete, ruche, nee_le, sante, detruite_le) \
         select $1, ruche, nee_le, 1, detruite_le from unnest($2::int[], $3::bigint[], $4::bigint[]) \
         as t(ruche, nee_le, detruite_le) \
         where not exists (select 1 from couvees c where c.planete = $1 and c.ruche = t.ruche) on conflict do nothing",
    )
    .bind(planete)
    .bind(&ruches)
    .bind(&nees)
    .bind(&detruites)
    .execute(&mut *connexion)
    .await?;
    // Les nids éclos sans être détruits (D639) deviennent des couvées, là où ils étaient (D683).
    let detruits: Vec<String> = sqlx::query_scalar(
        "select id from butins_pris where planete = $1 and pris_le > now() - interval '2 days'",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    for nid in moteur::evenements::eclos(d, instant - 86_400, instant) {
        if detruits.contains(&nid.id) {
            continue;
        }
        let ruche = moteur::combat::ruche_du_nid(d, &nid.id);
        let rang = i32::try_from(ruche).unwrap_or(i32::MAX);
        let connue: Option<i32> =
            sqlx::query_scalar("select ruche from couvees where planete = $1 and ruche = $2")
                .bind(planete)
                .bind(rang)
                .fetch_optional(&mut *connexion)
                .await?;
        if connue.is_some() {
            continue;
        }
        // D1322 (lot L3, Q-ECO3) : le nid est un essaimage : la couvée de l'Essaim la plus proche le paie (unités,
        // biomasse, une reine du grand nid) ; sans elle, il n'éclôt pas.
        let Some(stock) = crate::hordes::payer_essaimage(
            &mut *connexion,
            planete,
            (nid.point, None, ruche),
            nid.fin,
        )
        .await?
        else {
            continue;
        };
        sqlx::query(
            "insert into couvees (planete, ruche, nee_le, sante, x, y, stock) \
             values ($1, $2, $3, 1, $4, $5, $6::jsonb) on conflict do nothing",
        )
        .bind(planete)
        .bind(rang)
        .bind(nid.fin)
        .bind(nid.point[0])
        .bind(nid.point[1])
        .bind(serde_json::to_string(&stock).unwrap_or_default())
        .execute(&mut *connexion)
        .await?;
    }
    // Rasées, les couvées des nids ne repoussent pas.
    sqlx::query(
        "delete from couvees where planete = $1 and x is not null          and detruite_le is not null and detruite_le + $2 <= $3",
    )
    .bind(planete)
    .bind(r.repousse_s)
    .bind(instant)
    .execute(&mut *connexion)
    .await?;
    // D1322 (lot L3) : une couvée de la carte détruite ne repousse plus d'elle-même : un essaimage la refonde
    // (`hordes::essaimer`).
    porter_coups(&mut *connexion, planete, compte_id, base).await?;
    sqlx::query("delete from couvee_coups where cree_le < now() - interval '7 days'")
        .execute(&mut *connexion)
        .await?;
    type Ligne = (
        i32,
        i64,
        f64,
        Option<i64>,
        Option<f64>,
        Option<f64>,
        Option<String>,
        String,
        Option<String>,
    );
    let lignes: Vec<Ligne> = sqlx::query_as(
        "select ruche, nee_le, sante, detruite_le, x, y, essaim, gestion::text, stock::text from couvees \
         where planete = $1",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    base.couvees.clear();
    for (ruche, nee_le, sante, detruite_le, x, y, essaim, gestion, stock) in lignes {
        // D1321 : sa garde et ses tourelles sont celles de son stock.
        let stock: Option<moteur::couvees::StockCouvee> =
            stock.and_then(|s| serde_json::from_str(&s).ok());
        let Ok(ruche) = usize::try_from(ruche) else {
            continue;
        };
        base.couvees.insert(
            ruche,
            moteur::combat::Couvee {
                nee_le,
                sante,
                point: x.zip(y).map(|(x, y)| [x, y]),
                essaim,
                // D1302 : qui la gère (rien : l'automatique).
                gestion: serde_json::from_str::<moteur::gestion_structures::GestionCouvee>(
                    &gestion,
                )
                .ok()
                .filter(|g| !g.vide()),
                garde: stock.as_ref().map(|s| s.unites),
                tourelles: stock.as_ref().and_then(|s| s.tourelles),
                // D1322 : détruite, elle attend un essaimage.
                detruite: detruite_le.is_some(),
            },
        );
        if let Some(t) = detruite_le {
            let avant = base
                .ruches_detruites
                .get(&ruche)
                .copied()
                .unwrap_or(i64::MIN);
            if t > avant {
                base.ruches_detruites.insert(ruche, t);
            }
        } else if base
            .ruches_detruites
            .get(&ruche)
            .is_some_and(|&t| nee_le >= t)
        {
            // D1322 : refondée par un essaimage depuis sa destruction.
            base.ruches_detruites.remove(&ruche);
        }
    }
    // D847 : les structures d'État prises par l'Essaim, et la planète perdue.
    base.structures_prises = crate::essaims::prises(&mut *connexion, planete).await?;
    // D2045 : ce que l'État ne vend pas tant qu'un colon en propose au Comptoir.
    let secours: Vec<&str> = moteur::donnees::donnees_de(planete)
        .metropole
        .articles
        .iter()
        .filter(|a| a.secours)
        .map(|a| a.objet.as_str())
        .collect();
    base.au_comptoir = sqlx::query_scalar(
        "select distinct objet from comptoir_annonces where planete = $1 and objet = any($2)",
    )
    .bind(planete)
    .bind(&secours)
    .fetch_all(&mut *connexion)
    .await?
    .into_iter()
    .collect();
    base.perdue = crate::essaims::perdue(&mut *connexion, planete).await?;
    // D896 : les hordes de l'Essaim, lancées, données à la base qu'elles visent, montrées sur la carte.
    crate::hordes::avancer(&mut *connexion, planete, compte_id, base, instant).await?;
    Ok(())
}

/// D1194 (Preda, 18/12, Q-K293 : « oui, code l'horloge ») : fait avancer chaque planète ouverte où vit au moins un
/// colon, comme si un colon s'y connectait : son front et ses bastions, les trains et les ateliers de la Capitale, ses
/// structures, ses couvées et ses hordes. Une base « fantôme » (aucun compte, jetée ensuite) porte le passage : aucun
/// colon n'y gagne ni n'y perd rien, et les ordres du Gouvernement et de l'Esprit jouent même quand personne ne joue.
/// Renvoie les planètes avancées.
pub async fn avancer_planetes(pool: &sqlx::PgPool) -> Resultat<Vec<&'static str>> {
    let mut faites = Vec::new();
    for planete in moteur::donnees::PLANETES_OUVERTES.iter().copied() {
        let mut connexion = pool.acquire().await?;
        let colonies = crate::etats_lus::colonies(&mut connexion, Some(planete)).await?;
        drop(connexion);
        if colonies.iter().all(|c| c.etat.detruite_le.is_some()) {
            continue;
        }
        avancer_planete(pool, planete).await?;
        faites.push(planete);
    }
    Ok(faites)
}

async fn avancer_planete(pool: &sqlx::PgPool, planete: &str) -> Resultat<()> {
    let instant = maintenant_ms().div_euclid(1000);
    let mut tx = pool.begin().await?;
    let mut fantome = EtatBase::neuve_avec(moteur::donnees::donnees_de(planete), instant);
    couvees(&mut tx, planete, Uuid::nil(), &mut fantome, instant).await?;
    tx.commit().await?;
    Ok(())
}

/// D1833 : une horde est arrivée au bastion que garde une flotte de ce colon. Lire n'enregistre pas sa base (D1523) : jouée
/// pendant la lecture, sa garde se perdait (ses dégâts, sa réputation, sa prime). La planète avance donc d'abord, et sa base
/// est enregistrée comme celle de n'importe quel autre défenseur.
async fn jouer_ma_garde(pool: &sqlx::PgPool, compte_id: Uuid) -> Resultat<()> {
    let planete: Option<String> = sqlx::query_scalar(
        "select s.planete from soutiens s join bases b on b.id = s.couvreur \
         join hordes h on h.planete = s.planete and h.cible = s.structure \
         where b.compte_id = $1 and not h.appliquee and h.arrivee <= extract(epoch from now())::bigint limit 1",
    )
    .bind(compte_id)
    .fetch_optional(pool)
    .await?;
    match planete {
        Some(planete) => avancer_planete(pool, &planete).await,
        None => Ok(()),
    }
}

/// Les planètes où peut s'installer ce nouveau colon, de la préférée à la dernière (D684, D1141) : celle qu'il a choisie,
/// puis les moins peuplées. Jamais une planète pleine.
async fn planetes_d_arrivee(
    connexion: &mut sqlx::PgConnection,
    compte_id: Uuid,
) -> Resultat<Vec<String>> {
    let choisie: Option<String> = sqlx::query_scalar("select planete from comptes where id = $1")
        .bind(compte_id)
        .fetch_optional(&mut *connexion)
        .await?
        .flatten();
    let colons = crate::peuplement::colons(&mut *connexion).await?;
    let n = |p: &str| colons.get(p).copied().unwrap_or(0);
    let mut planetes = crate::peuplement::ouvertes(&mut *connexion).await?;
    planetes.sort_by_key(|p| (choisie.as_deref() != Some(p), n(p)));
    Ok(planetes)
}

/// Crée la base du joueur s'il n'en a pas encore (D317 : tout au niveau 0, prêt à tourner), à sa place (D292), jamais celle
/// d'un autre : les arrivées passent une par une.
async fn creer_si_absente(etat: &Etat, connecte: &Connecte, instant: i64) -> Resultat<()> {
    let mut transaction = etat.base.begin().await?;
    crate::peuplement::verrouiller_places(&mut transaction).await?;
    let deja: bool = sqlx::query_scalar("select exists (select 1 from bases where compte_id = $1)")
        .bind(connecte.compte_id)
        .fetch_one(&mut *transaction)
        .await?;
    if deja {
        return Ok(());
    }
    let mut trouvee = None;
    for planete in planetes_d_arrivee(&mut transaction, connecte.compte_id).await? {
        let place = crate::peuplement::prendre_place(&mut transaction, &planete, None).await?;
        if let Some(lieu) = place {
            trouvee = Some((planete, lieu));
            break;
        }
    }
    let (planete, lieu) = trouvee.ok_or(ErreurApi::Refuse("serveur_complet"))?;
    let mut neuve = EtatBase::arrivee_sur(&planete, instant);
    neuve.emplacement = lieu;
    sqlx::query(
        "insert into bases (compte_id, nom, planete, etat, points) \
         values ($1, $2, $3, $4::jsonb, $5) on conflict (compte_id) do nothing",
    )
    .bind(connecte.compte_id)
    .bind(nom_de_base(&connecte.pseudo))
    .bind(&planete)
    .bind(ecrire_etat(&neuve)?)
    .bind(moteur::vue::points(&neuve))
    .execute(&mut *transaction)
    .await?;
    // D1346 : l'arrivée compte comme l'étape 0 de la prise en main (sans effet si elle est déjà notée).
    noter_etape_tuto(&mut *transaction, connecte.compte_id, neuve.tutoriel, false).await?;
    transaction.commit().await?;
    Ok(())
}

/// D1346 : note l'heure réelle à laquelle le compte atteint cette étape de la prise en main (la première fois).
pub(crate) async fn noter_etape_tuto<'e, E: sqlx::PgExecutor<'e>>(
    executeur: E,
    compte_id: Uuid,
    etape: u8,
    saute: bool,
) -> Resultat<()> {
    sqlx::query(
        "insert into etapes_tuto (compte_id, etape, saute) values ($1, $2, $3) on conflict do nothing",
    )
    .bind(compte_id)
    .bind(i16::from(etape))
    .bind(saute)
    .execute(executeur)
    .await?;
    Ok(())
}

/// `GET /api/base` — la base du joueur connecté (créée à la première visite).
pub async fn lire(State(etat): State<Etat>, connecte: Connecte) -> Resultat<Json<ReponseBase>> {
    // Les raids arrivés, contre ce colon ou de sa part (D685).
    crate::raids::resoudre(&etat, connecte.compte_id).await;
    jouer_ma_garde(&etat.base, connecte.compte_id).await?;
    let reel_ms = maintenant_ms();
    let requete = "select nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
                   from bases where compte_id = $1";
    let mut ligne: Option<(String, String, String, i64, i16, i64)> = sqlx::query_as(requete)
        .bind(connecte.compte_id)
        .fetch_optional(&etat.base)
        .await?;
    if ligne.is_none() {
        creer_si_absente(&etat, &connecte, reel_ms.div_euclid(1000)).await?;
        ligne = sqlx::query_as(requete)
            .bind(connecte.compte_id)
            .fetch_optional(&etat.base)
            .await?;
    }
    let (nom, planete, texte, decalage_s, vitesse, vitesse_depuis) =
        ligne.ok_or(ErreurApi::Interne)?;
    let horloge = Horloge {
        decalage_s,
        vitesse,
        vitesse_depuis,
    };
    let maintenant = horloge.heure(reel_ms);
    let mut base = lire_etat(&texte)?;
    // Les événements à ramasser de la planète (D652), pour que l'interface les montre.
    let mut connexion = etat.base.acquire().await?;
    base.activite = activite(&mut connexion, &planete, maintenant).await?;
    // D287 : le stock d'exotique des Métropoles, pour leurs cours.
    base.stocks_exotiques = stocks_exotiques(&mut connexion).await?;
    // D1850 : les cours et les monnaies.
    crate::marche::lire(&mut connexion, &mut base, false).await?;
    // D994 : le stock des mines de la planète.
    base.manques_mines = manques_mines(&mut connexion, &planete).await?;
    // D289 : ce qui a été livré aux commandes des Métropoles.
    base.commandes_livrees = commandes_livrees(&mut connexion).await?;
    // D1161 : les besoins du jour de la Capitale.
    base.besoins_capitale = crate::trains_etat::besoins(&mut connexion, &planete).await?;
    // D1460 : les rations des garnisons.
    base.vivres =
        crate::front::vivres(&mut connexion, &planete, maintenant_ms().div_euclid(1000)).await?;
    // D1820 : les contre-mesures des structures de l'État.
    base.contremesures_etat = crate::contremesures::magasins(&mut connexion, &planete).await?;
    // D893 : les barrages endommagés de la planète, pour tracer les trajets comme le serveur.
    let anciennes = std::mem::take(&mut base.ruptures);
    base.ruptures = crate::superviseurs::ruptures(&mut connexion, &planete).await?;
    // D942 : les trajets refaits comme le fera la prochaine action (même calcul, depuis le même état).
    if base.ruptures != anciennes {
        let d = moteur::donnees::donnees_de(&planete);
        moteur::flottes::barrages_en_route(d, &mut base, &anciennes);
    }
    // D1589 : dans une transaction, comme une action : les couvées verrouillées le restent jusqu'au bout. Sans elle, trois
    // lectures arrivées ensemble faisaient partir trois fois la même horde.
    let mut transaction = connexion.begin().await?;
    couvees(
        &mut transaction,
        &planete,
        connecte.compte_id,
        &mut base,
        maintenant,
    )
    .await?;
    transaction.commit().await?;
    // D1914 : le jour a changé depuis la dernière action : ses commandes se tirent ici, une fois. Une action arrivée
    // entre-temps a déjà gardé les siennes. Hors de la transaction : une action verrouille la base, puis les couvées ; tenir
    // les couvées en attendant la base les bloquerait l'une l'autre.
    if let Some(c) = moteur::commandes_jour::du_jour(base.donnees(), &base, maintenant) {
        sqlx::query(
            "update bases set etat = jsonb_set(etat, '{commandes_jour}', $2::jsonb) \
             where compte_id = $1 and etat #>> '{commandes_jour,jour}' is distinct from $3",
        )
        .bind(connecte.compte_id)
        .bind(serde_json::to_string(&c).map_err(|_| ErreurApi::Interne)?)
        .bind(c.jour.to_string())
        .execute(&mut *connexion)
        .await?;
        base.commandes_jour = c;
    }
    // D2034 : lire n'enregistre rien : ses primes se montrent payées, la prochaine action les verse pour de bon.
    payer_primes(&mut connexion, &planete, &mut base, maintenant).await?;
    Ok(Json(ReponseBase {
        nom,
        planete,
        etat: base,
        maintenant,
        vitesse: horloge.vitesse(),
        temps_reglable: temps_reglable(&etat, &connecte),
    }))
}

/// `POST /api/base/action` — une action du joueur sur sa base.
pub async fn agir(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(action): Json<Action>,
) -> Resultat<Json<ReponseBase>> {
    // Garde-fou : un joueur (ou un script) ne peut pas marteler le serveur.
    let cle = format!("action:{}", connecte.compte_id);
    if !etat.limites.autoriser(&cle, 240, Duration::from_secs(60)) {
        return Err(ErreurApi::TropDeDemandes);
    }
    crate::raids::resoudre(&etat, connecte.compte_id).await;
    let mut transaction = etat.base.begin().await?;
    // D1868 : « no key », comme dans `ma_base`.
    let ligne: Option<(Uuid, String, String, String, i64, i16, i64)> = sqlx::query_as(
        "select id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
         from bases where compte_id = $1 for no key update",
    )
    .bind(connecte.compte_id)
    .fetch_optional(&mut *transaction)
    .await?;
    let (id, nom, planete, texte, decalage_s, vitesse, vitesse_depuis) =
        ligne.ok_or(ErreurApi::Introuvable)?;
    let horloge = Horloge {
        decalage_s,
        vitesse,
        vitesse_depuis,
    };
    let instant = horloge.heure(maintenant_ms());
    let mut base = lire_etat(&texte)?;
    base.activite = activite(&mut transaction, &planete, instant).await?;
    couvees(
        &mut transaction,
        &planete,
        connecte.compte_id,
        &mut base,
        instant,
    )
    .await?;
    // D847 : la planète est perdue, ses colons ne jouent plus. Ce qu'a calculé le passage reste enregistré.
    if base.perdue.is_some() {
        transaction.commit().await?;
        return Err(ErreurApi::Regle(actions::Refus::PlanetePerdue.code()));
    }
    // D947 : les primes du front dues pour ses envois de la bourse de fret, enregistrées avec la base.
    crate::front::payer_dues(&mut transaction, &planete, connecte.compte_id, &mut base).await?;
    // D950 : le prix des courses livrées par son train.
    crate::courses::payer(&mut transaction, id, &mut base, instant).await?;

    // Les forces de l'ordre arrivées à un camp dénoncé (D638) : l'amende, pour qui y est resté ;
    // le camp est fermé, et on ne dénonce pas deux fois.
    let d = moteur::donnees::donnees_de(&planete);
    let arrives = raids(&mut *transaction, &planete).await?;
    for raid in arrives.iter().filter(|r| r.depart <= instant) {
        // La mobilisation, dite à demi-mot à tous les colons de la planète (D656).
        moteur::marche_noir::mobiliser(&mut base, raid);
        if raid.arrivee <= instant {
            moteur::marche_noir::subir(d, &mut base, raid);
        }
    }
    // Les nids éclos sans être détruits (D639), depuis un jour.
    let detruits: Vec<String> = sqlx::query_scalar(
        "select id from butins_pris where planete = $1 and pris_le > now() - interval '2 days'",
    )
    .bind(&planete)
    .fetch_all(&mut *transaction)
    .await?;
    for nid in moteur::evenements::eclos(d, instant - 86_400, instant) {
        if !detruits.contains(&nid.id) {
            moteur::evenements::eclore(d, &mut base, &nid);
        }
    }
    let ferme =
        |camp: &str, avant: i64| arrives.iter().any(|r| r.camp == camp && r.arrivee <= avant);
    let refuse = match &action {
        Action::AcheterCamp { camp, .. } => ferme(camp, instant),
        _ => denonce(&action).is_some_and(|camp| ferme(camp, i64::MAX)),
    };
    if refuse {
        return Err(ErreurApi::Regle(actions::Refus::CampDenonce.code()));
    }

    // D649 : les lois en vigueur sur chaque planète, avant l'action ; les taxes votées, au Trésor après.
    promulguer(&mut transaction, &planete).await?;
    base.lois = lois_en_vigueur(&mut transaction).await?;
    // D1422, D1550 : la semaine close des drapeaux et celle des épreuves de ligue, versées aux Trésors.
    crate::effort::verser_gains(&mut transaction).await?;
    crate::etoiles::verser_gains(&mut transaction).await?;
    // D800 : la victoire de la planète à l'Effort de Guerre, et ses bonus.
    crate::effort::ecrire_victoire(&mut transaction, &planete, &mut base).await?;
    // D651 : l'avancement des chantiers de la planète, verrouillé si le joueur y contribue.
    let don = matches!(action, Action::ContribuerChantier { .. });
    base.chantiers = avancement_chantiers(&mut transaction, &planete, don).await?;
    base.feux_eteints = crate::superviseurs::feux_eteints(&mut transaction, &planete).await?;
    // D1133 : les trésors de tempête déjà ramassés sur la planète.
    base.tresors_pris = tresors_pris(&mut transaction, &planete).await?;
    moteur::interet::oublier_tresors_pris(&mut base);
    let tresor = match &action {
        Action::RecupererInteret { numero, .. } => base
            .points_interet
            .iter()
            .find(|p| p.numero == *numero)
            .and_then(|p| p.tempete.clone()),
        _ => None,
    };
    // D829 : les Métropoles et la Capitale sabotées à 0 %.
    base.structures_hs = crate::superviseurs::structures_hs(&mut transaction, &planete).await?;
    // D893 : les barrages endommagés de la planète (D1000) : les trajets au sol roulent sur leur grille de rupture.
    let anciennes = std::mem::take(&mut base.ruptures);
    base.ruptures = crate::superviseurs::ruptures(&mut transaction, &planete).await?;
    // D942 : un barrage qui a cédé (ou été réparé) depuis fait repartir les flottes au sol déjà en route.
    if base.ruptures != anciennes {
        moteur::flottes::barrages_en_route(d, &mut base, &anciennes);
    }
    // D287 : le stock d'exotique des Métropoles ; ce que l'action y vend s'y ajoute après.
    base.stocks_exotiques = stocks_exotiques(&mut transaction).await?;
    // D1850 : les cours et les monnaies.
    let ordre = matches!(
        action,
        Action::AcheterActions { .. } | Action::VendreActions { .. }
    );
    crate::marche::lire(&mut transaction, &mut base, ordre).await?;
    base.manques_mines = manques_mines(&mut transaction, &planete).await?;
    // D289 : ce qui a été livré aux commandes ; ce que l'action livre s'y ajoute après.
    base.commandes_livrees = commandes_livrees(&mut transaction).await?;
    // D1161 : les besoins du jour de la Capitale ; celui qu'on livre touche la prime du Trésor, dans la limite de sa caisse.
    base.besoins_capitale = crate::trains_etat::besoins(&mut transaction, &planete).await?;
    // D1460 : les rations des garnisons.
    base.vivres = crate::front::vivres(&mut transaction, &planete, instant).await?;
    // D1820 : les contre-mesures des structures de l'État.
    base.contremesures_etat = if matches!(action, Action::InstallerContremesures { .. }) {
        crate::contremesures::a_garnir(&mut transaction, &planete).await?
    } else {
        crate::contremesures::magasins(&mut transaction, &planete).await?
    };
    // D2034 : les primes gagnées pendant son absence, pour qu'il puisse les dépenser tout de suite.
    moteur::temps::avancer_avec(base.donnees(), &mut base, instant);
    payer_primes(&mut transaction, &planete, &mut base, instant).await?;
    if matches!(
        action,
        Action::LivrerBesoin { .. }
            | Action::LivrerRations { .. }
            | Action::InstallerContremesures { .. }
    ) {
        base.caisse = caisse_planete(&mut transaction, &planete, true).await?;
    }
    // D1166 : l'état des infrastructures de la planète, pour un don de plaques.
    let reel = maintenant_ms().div_euclid(1000);
    if matches!(action, Action::DonnerPlaquesInfra { .. }) {
        base.infras_pct = crate::infrastructures::etats(&mut transaction, &planete, reel).await?;
    }
    // D1170 : l'état des structures d'État, pour mettre une flotte au Chantier.
    if matches!(action, Action::ReparerStructure { .. }) {
        base.chantiers_pct =
            crate::chantiers_etat::etats(&mut transaction, &planete, instant).await?;
    }
    let etape_avant = base.tutoriel;
    actions::jouer(&mut base, &action, instant).map_err(|refus| ErreurApi::Regle(refus.code()))?;
    // D1362 : les buts du carnet atteints, par cette action ou pendant son absence : la Capitale verse son aide.
    moteur::carnet::aider(base.donnees(), &mut base, instant);
    moteur::carnet::ouvrir_les_attaques(&mut base, instant);
    moteur::carnet::premieres_trouvailles(base.donnees(), &mut base, instant);
    // D1871 : les quêtes commencent et avancent après une action.
    moteur::quetes::suivre(base.donnees(), &mut base, instant);
    // D1180, D1740 : sa dernière action est notée, et les badges automatiques tombent.
    visite(
        &mut transaction,
        id,
        &mut base,
        instant,
        i64::from(horloge.vitesse()),
    )
    .await?;
    base.chantiers_pct.clear();
    // D1346 : la mesure de la prise en main (l'heure réelle de chaque étape atteinte).
    if base.tutoriel != etape_avant {
        let saute = matches!(action, Action::PasserTutoriel);
        noter_etape_tuto(&mut *transaction, connecte.compte_id, base.tutoriel, saute).await?;
    }
    // D1170 : ses flottes mises au Chantier ou rappelées.
    crate::chantiers_etat::engager(
        &mut transaction,
        &planete,
        (connecte.compte_id, id, &nom),
        &mut base,
        instant,
    )
    .await?;
    // D1166 : ses dons de plaques, posés tout de suite et inscrits au registre de l'État.
    for don in std::mem::take(&mut base.dons_infra) {
        let soin = moteur::superviseurs::Coup::soin(reel, don.pct);
        crate::infrastructures::noter_soin(
            &mut transaction,
            &planete,
            &don.infra,
            soin,
            "don",
            Some(id),
        )
        .await?;
        let ligne = moteur::trains_etat::Inscription {
            instant: reel,
            mouvement: moteur::registre::Mouvement::new(
                moteur::infrastructures::PLAQUE,
                don.plaques,
                moteur::registre::colon(&id.to_string()),
                format!("reparation:{}", moteur::infrastructures::cible(&don.infra)),
                moteur::registre::Cause::Reparation,
            ),
        };
        crate::trains_etat::inscrire(&mut transaction, &planete, &[ligne]).await?;
    }
    // D1460 : ses rations, portées tout de suite aux garnisons.
    for don in std::mem::take(&mut base.dons_rations) {
        crate::front::nourrir(&mut transaction, &planete, id, &don, instant).await?;
    }
    // D1820 : ses contre-mesures, posées tout de suite sur les structures de l'État.
    for don in std::mem::take(&mut base.dons_contremesures) {
        crate::contremesures::poser(&mut transaction, &planete, id, &don, instant).await?;
        // D1829 : la cible que défend la planète dans l'opération de la semaine.
        let reel = maintenant_ms().div_euclid(1000);
        let operation =
            crate::operations::visant(&mut transaction, &planete, &don.structure, reel).await?;
        if let Some(o) = operation {
            let geste = (moteur::operations::Geste::Contremesure, don.nombre);
            crate::operations::compter(
                &mut transaction,
                &o,
                (id, &planete, &mut base),
                geste,
                None,
                reel,
            )
            .await?;
        }
    }
    // D1136 : la première fois sur la planète, Prem's.
    for quoi in std::mem::take(&mut base.premieres) {
        let premiere = sqlx::query(
            "insert into premieres (planete, quoi, base_id) values ($1, $2, $3) on conflict do nothing",
        )
        .bind(&planete)
        .bind(&quoi)
        .bind(id)
        .execute(&mut *transaction)
        .await?;
        if premiere.rows_affected() > 0 {
            moteur::capitale::accorder(d, &mut base, "prems", instant);
        }
    }
    if let Some(tempete) = tresor {
        prendre_tresor(&mut transaction, &planete, &tempete, id).await?;
        moteur::capitale::accorder(d, &mut base, "apres_la_tempete", instant);
    }
    // D1850 : son ordre pèse sur le cours de tous.
    crate::marche::peser(&mut transaction, &mut base).await?;
    let ventes = std::mem::take(&mut base.ventes_exotiques);
    ajouter_ventes_exotiques(&mut transaction, d, &ventes, instant).await?;
    let achats = std::mem::take(&mut base.achats_mines);
    ajouter_achats_mines(&mut transaction, d, &planete, &achats, id, instant).await?;
    let livraisons = std::mem::take(&mut base.livraisons);
    ajouter_livraisons(
        &mut transaction,
        d,
        &livraisons,
        &base.besoins_capitale,
        instant,
    )
    .await?;
    // D1156 : le minerai de la commande du jour entre dans le stock de la Capitale ; D1161 : et ses besoins livrés.
    for l in &livraisons {
        crate::trains_etat::commande_du_jour(
            &mut transaction,
            d,
            &planete,
            id,
            l,
            &base.besoins_capitale,
            instant,
        )
        .await?;
    }
    // D827 : un feu éteint l'est pour toute la planète.
    if matches!(action, Action::Eteindre { .. }) {
        crate::superviseurs::garder_feux_eteints(
            &mut transaction,
            &planete,
            id,
            &base.feux_eteints,
        )
        .await?;
    }
    // D828 : les vers qui surgiront pour les flottes de la base préviennent les bases proches.
    crate::vers::garder_surgis(
        &mut transaction,
        &planete,
        id,
        &base,
        instant,
        horloge.vitesse(),
    )
    .await?;
    // D699 : les flottes rentrées déposent leurs drapeaux, celles tombées les perdent.
    crate::effort::deposer(&mut transaction, id, &mut base, instant).await?;
    // D1549 : ses étoiles de la semaine à l'épreuve de sa ligue.
    crate::etoiles::relever(&mut transaction, id, &planete, &base, instant).await?;
    // D1588 : la toxine versée dans un nid : sa horde part.
    crate::toxine::lancer(
        &mut transaction,
        &planete,
        connecte.compte_id,
        &mut base,
        instant,
    )
    .await?;
    couvees(
        &mut transaction,
        &planete,
        connecte.compte_id,
        &mut base,
        instant,
    )
    .await?;
    // D2032 : la prime d'un groupe de l'Essaim exterminé.
    crate::exterminations::payer(&mut transaction, connecte.compte_id, &mut base, instant).await?;
    // D1427 : le civisme des plaques données ou posées sur les structures d'État.
    for (plaques, points) in std::mem::take(&mut base.plaques_civisme) {
        sqlx::query(
            "insert into chantier_dons (planete, chantier, base_id, niveau, tx, quantite, points) \
             values ($1, 'plaques', $2, 0, 0, $3, $4)",
        )
        .bind(&planete)
        .bind(id)
        .bind(plaques)
        .bind(points)
        .execute(&mut *transaction)
        .await?;
    }
    for don in std::mem::take(&mut base.dons_chantiers) {
        let a = base
            .chantiers
            .get(&don.chantier)
            .copied()
            .unwrap_or_default();
        sqlx::query(
            "insert into chantiers (planete, id, niveau, tx, quantite, actif_jusqu_a, travaux_fin) \
             values ($1, $2, $3, $4, $5, $6, $7) \
             on conflict (planete, id) do update set niveau = excluded.niveau, tx = excluded.tx, \
             quantite = excluded.quantite, actif_jusqu_a = excluded.actif_jusqu_a, \
             travaux_fin = excluded.travaux_fin",
        )
        .bind(&planete)
        .bind(&don.chantier)
        .bind(i32::try_from(a.niveau).unwrap_or(i32::MAX))
        .bind(a.tx)
        .bind(a.quantite)
        .bind(a.actif_jusqu_a)
        // D1427 : en secondes réelles, même pour un compte d'essai accéléré.
        .bind(a.travaux_fin.map(|_| reel + d.chantiers.travaux_s))
        .execute(&mut *transaction)
        .await?;
        sqlx::query(
            "insert into chantier_dons (planete, chantier, base_id, niveau, tx, quantite, points) \
             values ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(&planete)
        .bind(&don.chantier)
        .bind(id)
        .bind(i32::try_from(don.niveau).unwrap_or(i32::MAX))
        .bind(don.tx)
        .bind(don.quantite)
        .bind(don.points)
        .execute(&mut *transaction)
        .await?;
    }
    base.primes_versees += std::mem::take(&mut base.caisse).verse_tx;
    payer_primes(&mut transaction, &planete, &mut base, instant).await?;
    solder_tresor(&mut transaction, &planete, &mut base).await?;

    if let Some(camp) = denonce(&action) {
        let ajoute = sqlx::query(
            "insert into camps_denonces (planete, id, base_id, depart) values ($1, $2, $3, $4)              on conflict do nothing",
        )
        .bind(&planete)
        .bind(camp)
        .bind(id)
        .bind(instant)
        .execute(&mut *transaction)
        .await?;
        if ajoute.rows_affected() == 0 {
            return Err(ErreurApi::Regle(actions::Refus::CampDenonce.code()));
        }
        sqlx::query("delete from camps_denonces where cree_le < now() - interval '2 days'")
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

/// D'où recommencer : de l'arrivée, ou de la moitié de la prise en main.
#[derive(Deserialize)]
pub struct Depuis {
    #[serde(default)]
    mi_parcours: bool,
}

/// `POST /api/base/recommencer` — remet la base du joueur à l'arrivée (D528). Outil de
/// développement : il n'existe pas en production, où l'adresse répond « introuvable ».
/// Avec `?mi_parcours=true`, la base reprend à la moitié de la prise en main (D541).
pub async fn recommencer(
    State(etat): State<Etat>,
    connecte: Connecte,
    Query(depuis): Query<Depuis>,
) -> Resultat<Json<ReponseBase>> {
    if etat.config.environnement == Environnement::Prod {
        return Err(ErreurApi::Introuvable);
    }
    creer_si_absente(&etat, &connecte, maintenant()).await?;
    // La base repart à l'heure de son horloge, qui garde sa vitesse (D556).
    let (decalage_s, vitesse, vitesse_depuis, emplacement, planete, depots): (
        i64,
        i16,
        i64,
        i64,
        String,
        String,
    ) = sqlx::query_as(
        "select decalage_s, vitesse, vitesse_depuis, coalesce((etat->>'emplacement')::bigint, 0), planete, \
         coalesce(etat->'depots', '[]')::text from bases where compte_id = $1",
    )
    .bind(connecte.compte_id)
    .fetch_one(&etat.base)
    .await?;
    let horloge = Horloge {
        decalage_s,
        vitesse,
        vitesse_depuis,
    };
    let instant = horloge.heure(maintenant_ms());
    let mut neuve = if depuis.mi_parcours {
        actions::mi_parcours(&planete, instant).map_err(|refus| ErreurApi::Regle(refus.code()))?
    } else {
        EtatBase::arrivee_sur(&planete, instant)
    };
    // D1747 : les dépôts des alliés attendent toujours : ils ne sont pas à elle.
    neuve.depots = serde_json::from_str(&depots).unwrap_or_default();
    // La base reste à sa place ; une base de l'emplacement d'essai commun en reçoit une (D292).
    let mut transaction = etat.base.begin().await?;
    neuve.emplacement = match u32::try_from(emplacement) {
        Ok(lieu) if lieu > 0 => lieu,
        _ => crate::peuplement::prendre_place(&mut transaction, &planete, None)
            .await?
            .ok_or(ErreurApi::Refuse("planete_pleine"))?,
    };
    let ligne: Option<(String, String)> = sqlx::query_as(
        "update bases set etat = $2::jsonb, points = $3, modifie_le = now() \n         where compte_id = $1 returning nom, planete",
    )
    .bind(connecte.compte_id)
    .bind(ecrire_etat(&neuve)?)
    .bind(moteur::vue::points(&neuve))
    .fetch_optional(&mut *transaction)
    .await?;
    transaction.commit().await?;
    let (nom, planete) = ligne.ok_or(ErreurApi::Introuvable)?;
    // Ses annonces du Comptoir partent avec l'ancienne base (D645).
    sqlx::query(
        "delete from comptoir_annonces where base_id = (select id from bases where compte_id = $1)",
    )
    .bind(connecte.compte_id)
    .execute(&etat.base)
    .await?;
    // D1346 : sa mesure de la prise en main repart avec la nouvelle base.
    sqlx::query("delete from etapes_tuto where compte_id = $1")
        .bind(connecte.compte_id)
        .execute(&etat.base)
        .await?;
    noter_etape_tuto(&etat.base, connecte.compte_id, neuve.tutoriel, false).await?;
    Ok(Json(ReponseBase {
        nom,
        planete,
        etat: neuve,
        maintenant: instant,
        vitesse: horloge.vitesse(),
        temps_reglable: temps_reglable(&etat, &connecte),
    }))
}

/// `POST /api/base/vitesse` — accélère (ou ralentit) le temps de la base du joueur (D556). Outil
/// d'essai : en production, et pour un compte absent de `COMPTES_TEMPS`, l'adresse répond
/// « introuvable ». L'heure du jeu continue d'où elle en est : elle ne recule jamais.
pub async fn vitesse(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeVitesse>,
) -> Resultat<Json<ReponseBase>> {
    if !temps_reglable(&etat, &connecte) {
        return Err(ErreurApi::Introuvable);
    }
    if !VITESSES.contains(&demande.vitesse) {
        return Err(ErreurApi::Invalide("vitesse"));
    }
    let reel_ms = maintenant_ms();
    let mut transaction = etat.base.begin().await?;
    let ligne: Option<(Uuid, String, String, String, i64, i16, i64)> = sqlx::query_as(
        "select id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
         from bases where compte_id = $1 for update",
    )
    .bind(connecte.compte_id)
    .fetch_optional(&mut *transaction)
    .await?;
    let (id, nom, planete, texte, decalage_s, vitesse, vitesse_depuis) =
        ligne.ok_or(ErreurApi::Introuvable)?;
    let avant = Horloge {
        decalage_s,
        vitesse,
        vitesse_depuis,
    };
    let instant = avant.heure(reel_ms);
    let reel = reel_ms.div_euclid(1000);
    sqlx::query(
        "update bases set decalage_s = $2, vitesse = $3, vitesse_depuis = $4 where id = $1",
    )
    .bind(id)
    .bind(instant - reel)
    .bind(i16::from(demande.vitesse))
    .bind(reel)
    .execute(&mut *transaction)
    .await?;
    transaction.commit().await?;
    Ok(Json(ReponseBase {
        nom,
        planete,
        etat: lire_etat(&texte)?,
        maintenant: instant,
        vitesse: demande.vitesse,
        temps_reglable: true,
    }))
}

/// `GET /api/classement` — les 50 premières bases, et le rang du joueur connecté.
pub async fn classement(
    State(etat): State<Etat>,
    connecte: Connecte,
) -> Resultat<Json<Classement>> {
    let lignes: Vec<(i64, Uuid, String, i64)> = sqlx::query_as(
        "select rang, compte_id, pseudo, points from ( \
           select rank() over (order by b.points desc) as rang, b.compte_id, c.pseudo, b.points, b.cree_le \
           from bases b join comptes c on c.id = b.compte_id \
         ) t where rang <= 50 or compte_id = $1 order by rang, cree_le",
    )
    .bind(connecte.compte_id)
    .fetch_all(&etat.base)
    .await?;
    let (total, matricule, arrivee): (i64, i64, i64) = sqlx::query_as(
        "select count(*), count(*) filter (where b.cree_le <= moi.cree_le), \
           coalesce(extract(epoch from min(moi.cree_le))::bigint, $2) \
         from bases b left join bases moi on moi.compte_id = $1",
    )
    .bind(connecte.compte_id)
    .bind(maintenant())
    .fetch_one(&etat.base)
    .await?;
    Ok(Json(Classement {
        total: total as u32,
        matricule: matricule as u32,
        arrivee,
        lignes: lignes
            .into_iter()
            .map(|(rang, compte_id, pseudo, points)| LigneClassement {
                rang: rang as u32,
                pseudo,
                points,
                moi: compte_id == connecte.compte_id,
            })
            .collect(),
    }))
}

/// `GET /api/voisins` — les autres bases de la planète du joueur, à leur emplacement (D583). Celles
/// de l'ancien point commun ne sont pas montrées : elles seraient toutes l'une sur l'autre.
pub async fn voisins(State(etat): State<Etat>, connecte: Connecte) -> Resultat<Json<Voisins>> {
    let mut connexion = etat.base.acquire().await?;
    let planete: Option<String> =
        sqlx::query_scalar("select planete from bases where compte_id = $1")
            .bind(connecte.compte_id)
            .fetch_optional(&mut *connexion)
            .await?;
    let colonies =
        crate::etats_lus::colonies(&mut connexion, Some(planete.as_deref().unwrap_or("teide")))
            .await?;
    drop(connexion);
    let ma_ligue = colonies
        .iter()
        .find(|c| c.compte_id == connecte.compte_id)
        .and_then(|c| c.etat.ligue);
    // Les emplacements de la planète du joueur (D684).
    let d = moteur::donnees::donnees_de(planete.as_deref().unwrap_or("teide"));
    let reel = maintenant_ms();
    let mut voisins = Vec::new();
    let mut interets = Vec::new();
    let mut stations = Vec::new();
    for c in colonies {
        if c.compte_id == connecte.compte_id {
            continue;
        }
        let (id, nom, lue) = (c.id, c.nom, c.etat);
        let heure = Horloge {
            decalage_s: c.decalage_s,
            vitesse: c.vitesse,
            vitesse_depuis: c.vitesse_depuis,
        }
        .heure(reel);
        // Les points devenus publics (D631) : la base est avancée jusqu'à son heure, sans rien
        // enregistrer, seulement si elle a un point ou un équipier qui cartographie en route.
        for (flotte, f) in lue.flottes.iter().enumerate() {
            let offres = moteur::stations::offres(d, f);
            if !offres.is_empty() {
                stations.push(StationVoisine {
                    base: id.to_string(),
                    flotte,
                    nom: nom.clone(),
                    point: f.position,
                    offres,
                });
            }
        }
        if cartographie_en_cours(&lue) {
            let mut base = EtatBase::clone(&lue);
            moteur::temps::avancer_avec(base.donnees(), &mut base, heure);
            for p in base
                .points_interet
                .into_iter()
                .filter(|p| p.public(d, heure))
            {
                interets.push(InteretPublic {
                    base: id.to_string(),
                    repere_par: nom.clone(),
                    point: p,
                });
            }
        }
        if let Some(e) = d.emplacement(lue.emplacement) {
            voisins.push(Voisin {
                nom,
                point: e.point,
                allie: lue.ligue.is_some() && lue.ligue == ma_ligue,
                abandonnee: moteur::abandon::abandonnee(d, &lue, heure),
            });
        }
    }
    let butins_pris: Vec<String> = sqlx::query_scalar(
        "select id from butins_pris          where planete = coalesce((select planete from bases where compte_id = $1), 'teide')            and pris_le > now() - interval '1 day'",
    )
    .bind(connecte.compte_id)
    .fetch_all(&etat.base)
    .await?;
    let raids = raids(&etat.base, planete.as_deref().unwrap_or("teide")).await?;
    Ok(Json(Voisins {
        voisins,
        interets,
        butins_pris,
        raids,
        stations,
    }))
}

/// Un cadeau du Tiki Bar pour un autre colon de la planète (D642).
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeCadeau {
    /// Le nom de la base du destinataire.
    pub base: String,
    pub cadeau: String,
}

/// `POST /api/cadeau/offrir` — offrir un cadeau du Tiki Bar à un autre colon (D642) : les deux bases
/// sont verrouillées ensemble, dans l'ordre de leur identifiant.
pub async fn offrir_cadeau(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeCadeau>,
) -> Resultat<Json<ReponseBase>> {
    let cle = format!("cadeau:{}", connecte.compte_id);
    if !etat.limites.autoriser(&cle, 20, Duration::from_secs(60)) {
        return Err(ErreurApi::TropDeDemandes);
    }
    let mut transaction = etat.base.begin().await?;
    type Ligne = (Uuid, Uuid, String, String, String, i64, i16, i64);
    let lignes: Vec<Ligne> = sqlx::query_as(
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
    let d = moteur::donnees::donnees_de(&moi.3);
    let reel = maintenant_ms();
    let horloge = |l: &Ligne| Horloge {
        decalage_s: l.5,
        vitesse: l.6,
        vitesse_depuis: l.7,
    };
    let (instant, instant_autre) = (horloge(moi).heure(reel), horloge(autre).heure(reel));
    let mut base = lire_etat(&moi.4)?;
    let mut base_autre = lire_etat(&autre.4)?;
    // Purement symbolique : pas deux fois le même cadeau de la même personne trop vite (D660).
    if moteur::tiki::trop_tot(d, &base_autre, &demande.cadeau, &moi.2, instant_autre) {
        return Err(ErreurApi::Regle(
            moteur::actions::Refus::CadeauTropTot.code(),
        ));
    }
    // D741 : le Tiki Bar ouvre de 20 h à 2 h, heure réelle.
    if !etat.config.tiki_toujours_ouvert && !moteur::tiki::ouvert(d, reel / 1000) {
        return Err(ErreurApi::Regle(moteur::actions::Refus::TikiFerme.code()));
    }
    moteur::temps::avancer_avec(base.donnees(), &mut base, instant);
    moteur::tiki::offrir(d, &mut base, &demande.cadeau, &autre.2, instant)
        .map_err(|refus| ErreurApi::Regle(refus.code()))?;
    moteur::temps::avancer_avec(base_autre.donnees(), &mut base_autre, instant_autre);
    moteur::tiki::recevoir(&mut base_autre, &demande.cadeau, &moi.2, instant_autre);
    for (id, b) in [(moi.0, &base), (autre.0, &base_autre)] {
        sqlx::query(
            "update bases set etat = $2::jsonb, points = $3, modifie_le = now() where id = $1",
        )
        .bind(id)
        .bind(ecrire_etat(b)?)
        .bind(moteur::vue::points(b))
        .execute(&mut *transaction)
        .await?;
    }
    transaction.commit().await?;
    Ok(Json(ReponseBase {
        nom: moi.2.clone(),
        planete: moi.3.clone(),
        etat: base,
        maintenant: instant,
        vitesse: horloge(moi).vitesse(),
        temps_reglable: temps_reglable(&etat, &connecte),
    }))
}

/// Ce que l'équipe d'animation envoie pour décerner un haut fait (D641).
#[derive(Deserialize)]
pub struct Decernement {
    /// La clé `ANIMATION_CLE` du serveur.
    pub cle: String,
    /// Le nom de la base du colon.
    pub base: String,
    pub haut_fait: String,
}

/// `POST /api/animation/haut-fait` — l'équipe d'animation décerne un haut fait à un colon (D641).
/// Sans clé configurée sur le serveur, l'adresse n'existe pas.
pub async fn decerner(
    State(etat): State<Etat>,
    Json(demande): Json<Decernement>,
) -> Resultat<Json<serde_json::Value>> {
    let Some(cle) = etat.config.animation_cle.as_deref() else {
        return Err(ErreurApi::Introuvable);
    };
    if !etat
        .limites
        .autoriser("animation", 30, Duration::from_secs(60))
    {
        return Err(ErreurApi::TropDeDemandes);
    }
    // Comparaison sans court-circuit : le temps de réponse ne dit rien de la clé.
    let egale = cle.len() == demande.cle.len()
        && cle
            .bytes()
            .zip(demande.cle.bytes())
            .fold(0u8, |acc, (a, b)| acc | (a ^ b))
            == 0;
    if !egale {
        return Err(ErreurApi::Refuse("cle_animation"));
    }
    let d = moteur::donnees::donnees();
    let mut transaction = etat.base.begin().await?;
    let id: Option<Uuid> = sqlx::query_scalar("select id from bases where nom = $1")
        .bind(&demande.base)
        .fetch_optional(&mut *transaction)
        .await?;
    let id = id.ok_or(ErreurApi::Introuvable)?;
    let nouveau = changer_badges(&mut transaction, id, |base, instant| {
        moteur::capitale::accorder(d, base, &demande.haut_fait, instant)
    })
    .await?;
    transaction.commit().await?;
    Ok(Json(serde_json::json!({ "nouveau": nouveau })))
}

/// D1740 : change les badges d'une base, avancée jusqu'à son heure ; `geste` rend vrai si elle est à enregistrer.
pub(crate) async fn changer_badges(
    connexion: &mut sqlx::PgConnection,
    id: Uuid,
    geste: impl FnOnce(&mut EtatBase, i64) -> bool,
) -> Resultat<bool> {
    let (texte, decalage_s, vitesse, vitesse_depuis): (String, i64, i16, i64) = sqlx::query_as(
        "select etat::text, decalage_s, vitesse, vitesse_depuis from bases where id = $1 for update",
    )
    .bind(id)
    .fetch_optional(&mut *connexion)
    .await?
    .ok_or(ErreurApi::Introuvable)?;
    let instant = Horloge {
        decalage_s,
        vitesse,
        vitesse_depuis,
    }
    .heure(maintenant_ms());
    let mut base = lire_etat(&texte)?;
    moteur::temps::avancer_avec(base.donnees(), &mut base, instant);
    let change = geste(&mut base, instant);
    if change {
        sqlx::query("update bases set etat = $2::jsonb, modifie_le = now() where id = $1")
            .bind(id)
            .bind(ecrire_etat(&base)?)
            .execute(&mut *connexion)
            .await?;
    }
    Ok(change)
}

/// `POST /api/butin/recuperer` — ramasser avec sa flotte le butin d'un événement public (D636) : le
/// premier arrivé l'emporte (une ligne dans `butins_pris`, dans la même transaction que la base).
pub async fn recuperer_butin(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeButin>,
) -> Resultat<Json<ReponseBase>> {
    let cle = format!("action:{}", connecte.compte_id);
    if !etat.limites.autoriser(&cle, 240, Duration::from_secs(60)) {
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
        "select id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis          from bases where compte_id = $1 for update",
    )
    .bind(connecte.compte_id)
    .fetch_optional(&mut *transaction)
    .await?
    .ok_or(ErreurApi::Introuvable)?;
    let d = moteur::donnees::donnees_de(&planete);
    let horloge = Horloge {
        decalage_s,
        vitesse,
        vitesse_depuis,
    };
    let instant = horloge.heure(maintenant_ms());
    let perdu = || ErreurApi::Regle(actions::Refus::InteretPerdu.code());
    let mut base = lire_etat(&texte)?;
    base.activite = activite(&mut transaction, &planete, instant).await?;
    couvees(
        &mut transaction,
        &planete,
        connecte.compte_id,
        &mut base,
        instant,
    )
    .await?;
    let butin = moteur::evenements::actifs(d, &base.activite, instant)
        .into_iter()
        .find(|b| b.id == demande.id)
        .ok_or_else(perdu)?;
    moteur::temps::avancer_avec(base.donnees(), &mut base, instant);
    if base.tutoriel < moteur::etat::TUTO_LIBRE {
        return Err(ErreurApi::Regle(actions::Refus::DemandeInvalide.code()));
    }
    let flotte = usize::try_from(demande.flotte).map_err(|_| ErreurApi::Invalide("flotte"))?;
    let pris = moteur::evenements::ramasser(d, &mut base, flotte, &butin)
        .map_err(|refus| ErreurApi::Regle(refus.code()))?;
    // D1186 : la flotte a perdu contre les bandits : elle garde ses dégâts, le camp reste à prendre.
    if !pris {
        enregistrer(&mut transaction, id, &base).await?;
        transaction.commit().await?;
        return Ok(Json(ReponseBase {
            nom,
            planete,
            etat: base,
            maintenant: instant,
            vitesse: horloge.vitesse(),
            temps_reglable: temps_reglable(&etat, &connecte),
        }));
    }
    let pris = sqlx::query(
        "insert into butins_pris (planete, id, base_id) values ($1, $2, $3)          on conflict do nothing",
    )
    .bind(&planete)
    .bind(&butin.id)
    .bind(id)
    .execute(&mut *transaction)
    .await?;
    if pris.rows_affected() == 0 {
        return Err(perdu());
    }
    sqlx::query("delete from butins_pris where pris_le < now() - interval '2 days'")
        .execute(&mut *transaction)
        .await?;
    sqlx::query("update bases set etat = $2::jsonb, points = $3, modifie_le = now() where id = $1")
        .bind(id)
        .bind(ecrire_etat(&base)?)
        .bind(moteur::vue::points(&base))
        .execute(&mut *transaction)
        .await?;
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

/// Vrai si une base a des points d'intérêt, ou un équipier qui cartographie en route (D631).
fn cartographie_en_cours(base: &EtatBase) -> bool {
    base.points_interet
        .iter()
        .any(|p| !p.prive && p.quete.is_none())
        || base.flottes.iter().any(|f| {
            f.trajet.as_ref().is_some_and(|t| {
                t.equipe
                    .iter()
                    .any(|e| e.competence == moteur::equipage::Competence::Cartographie)
            })
        })
}

/// D1133 : les tempêtes dont le trésor a déjà été ramassé sur la planète (ces deux derniers jours).
async fn tresors_pris(connexion: &mut sqlx::PgConnection, planete: &str) -> Resultat<Vec<String>> {
    let ids: Vec<String> = sqlx::query_scalar(
        "select id from butins_pris where planete = $1 and id like 'tresor:%' \
         and pris_le > now() - interval '2 days'",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    Ok(ids
        .into_iter()
        .filter_map(|id| id.strip_prefix("tresor:").map(str::to_string))
        .collect())
}

/// D1133 : note le trésor de cette tempête comme ramassé ; déjà pris par un autre colon, refusé.
async fn prendre_tresor(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    tempete: &str,
    base_id: Uuid,
) -> Resultat<()> {
    let pris = sqlx::query(
        "insert into butins_pris (planete, id, base_id) values ($1, $2, $3) on conflict do nothing",
    )
    .bind(planete)
    .bind(format!("tresor:{tempete}"))
    .bind(base_id)
    .execute(&mut *connexion)
    .await?;
    if pris.rows_affected() == 0 {
        return Err(ErreurApi::Regle(actions::Refus::InteretPerdu.code()));
    }
    Ok(())
}

/// `POST /api/interet/recuperer` — récupérer avec sa flotte un point d'intérêt qu'un autre colon a
/// repéré et qui est devenu public (D631). Le premier arrivé le prend : les deux bases sont
/// verrouillées ensemble, dans l'ordre de leur identifiant.
pub async fn recuperer_interet(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeInteret>,
) -> Resultat<Json<ReponseBase>> {
    let cle = format!("action:{}", connecte.compte_id);
    if !etat.limites.autoriser(&cle, 240, Duration::from_secs(60)) {
        return Err(ErreurApi::TropDeDemandes);
    }
    let autre = Uuid::parse_str(&demande.base).map_err(|_| ErreurApi::Invalide("base"))?;
    let mut transaction = etat.base.begin().await?;
    type Ligne = (Uuid, Uuid, String, String, String, i64, i16, i64);
    let lignes: Vec<Ligne> = sqlx::query_as(
        "select id, compte_id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
         from bases where compte_id = $1 or id = $2 order by id for update",
    )
    .bind(connecte.compte_id)
    .bind(autre)
    .fetch_all(&mut *transaction)
    .await?;
    let moi = lignes
        .iter()
        .find(|l| l.1 == connecte.compte_id)
        .ok_or(ErreurApi::Introuvable)?;
    let proprio = lignes
        .iter()
        .find(|l| l.0 == autre && l.1 != connecte.compte_id && l.3 == moi.3)
        .ok_or(ErreurApi::Regle(actions::Refus::InteretPerdu.code()))?;
    let d = moteur::donnees::donnees_de(&moi.3);
    let reel = maintenant_ms();
    let horloge = |l: &Ligne| Horloge {
        decalage_s: l.5,
        vitesse: l.6,
        vitesse_depuis: l.7,
    };
    let (instant, instant_proprio) = (horloge(moi).heure(reel), horloge(proprio).heure(reel));
    let mut base_proprio = lire_etat(&proprio.4)?;
    moteur::temps::avancer_avec(base_proprio.donnees(), &mut base_proprio, instant_proprio);
    let rang = base_proprio
        .points_interet
        .iter()
        .position(|p| p.numero == demande.numero && p.public(d, instant_proprio))
        .ok_or(ErreurApi::Regle(actions::Refus::InteretPerdu.code()))?;
    let mut point = base_proprio.points_interet[rang].clone();
    let mut base = lire_etat(&moi.4)?;
    moteur::temps::avancer_avec(base.donnees(), &mut base, instant);
    if base.tutoriel < moteur::etat::TUTO_LIBRE {
        return Err(ErreurApi::Regle(actions::Refus::DemandeInvalide.code()));
    }
    let flotte = usize::try_from(demande.flotte).map_err(|_| ErreurApi::Invalide("flotte"))?;
    // D1870 : un camp perdu reste à prendre.
    let expire = point.expire;
    let pris = moteur::appels::recuperer(d, &mut base, flotte, &mut point)
        .map_err(|refus| ErreurApi::Regle(refus.code()))?;
    // D1878 : l'heure où le camp s'en va, à l'horloge de son colon.
    if point.expire != expire {
        point.expire += instant_proprio - instant;
    }
    if pris {
        base_proprio.points_interet.remove(rang);
    } else {
        // D1873 : un filon garde ce qui n'en est pas sorti.
        base_proprio.points_interet[rang] = point.clone();
    }
    // D1133 : le trésor d'une tempête, un seul par planète.
    if let Some(tempete) = &point.tempete {
        prendre_tresor(&mut transaction, &moi.3, tempete, moi.0).await?;
        moteur::capitale::accorder(d, &mut base, "apres_la_tempete", instant);
    }
    for (id, b) in [(moi.0, &base), (proprio.0, &base_proprio)] {
        sqlx::query(
            "update bases set etat = $2::jsonb, points = $3, modifie_le = now() where id = $1",
        )
        .bind(id)
        .bind(ecrire_etat(b)?)
        .bind(moteur::vue::points(b))
        .execute(&mut *transaction)
        .await?;
    }
    transaction.commit().await?;
    Ok(Json(ReponseBase {
        nom: moi.2.clone(),
        planete: moi.3.clone(),
        etat: base,
        maintenant: instant,
        vitesse: horloge(moi).vitesse(),
        temps_reglable: temps_reglable(&etat, &connecte),
    }))
}

#[cfg(test)]
mod tests {
    use super::nom_de_base;

    #[test]
    fn le_nom_de_la_base_s_elide_devant_une_voyelle() {
        assert_eq!(nom_de_base("Varek"), "Avant-poste de Varek");
        assert_eq!(nom_de_base("Helia"), "Avant-poste de Helia");
        assert_eq!(nom_de_base("Essai"), "Avant-poste d’Essai");
        assert_eq!(nom_de_base("élodie"), "Avant-poste d’élodie");
    }
}

/// Une annonce du Comptoir (D645).
#[derive(Serialize, TS)]
#[ts(export)]
pub struct AnnonceComptoir {
    pub id: String,
    pub vendeur: String,
    pub objet: String,
    pub quantite: f64,
    #[ts(type = "number")]
    pub prix_tx: i64,
    /// Vrai pour les annonces du joueur : il peut les retirer, pas les acheter.
    pub a_moi: bool,
}

/// Les annonces du Comptoir de la planète du joueur, les plus récentes d'abord.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct Comptoir {
    pub annonces: Vec<AnnonceComptoir>,
}

/// Mettre en vente au Comptoir (D645).
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeAnnonce {
    pub objet: String,
    pub quantite: f64,
    #[ts(type = "number")]
    pub prix_tx: i64,
}

/// Acheter ou retirer une annonce du Comptoir (D645).
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeComptoir {
    pub annonce: String,
}

/// La base du joueur, verrouillée et avancée jusqu'à son heure.
pub(crate) struct MaBase {
    pub(crate) id: Uuid,
    pub(crate) nom: String,
    pub(crate) planete: String,
    pub(crate) horloge: Horloge,
    pub(crate) instant: i64,
    pub(crate) etat: EtatBase,
}

impl MaBase {
    /// D1748 : donne un badge que la route seule sait mérité.
    pub(crate) fn badge(&mut self, id: &str) {
        let d = self.etat.donnees();
        moteur::capitale::accorder(d, &mut self.etat, id, self.instant);
    }

    pub(crate) fn reponse(self, etat: &Etat, connecte: &Connecte) -> Json<ReponseBase> {
        Json(ReponseBase {
            nom: self.nom,
            planete: self.planete,
            etat: self.etat,
            maintenant: self.instant,
            vitesse: self.horloge.vitesse(),
            temps_reglable: temps_reglable(etat, connecte),
        })
    }
}

pub(crate) async fn ma_base(
    connexion: &mut sqlx::PgConnection,
    compte_id: Uuid,
) -> Resultat<MaBase> {
    // D1868 : « no key » : un prêt ou un envoi qui cite cette base s’inscrit sans attendre qu’elle ait fini, sinon deux joueurs
    // s’attendent l’un l’autre.
    let ligne: Option<(Uuid, String, String, String, i64, i16, i64)> = sqlx::query_as(
        "select id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
         from bases where compte_id = $1 for no key update",
    )
    .bind(compte_id)
    .fetch_optional(&mut *connexion)
    .await?;
    let (id, nom, planete, texte, decalage_s, vitesse, vitesse_depuis) =
        ligne.ok_or(ErreurApi::Introuvable)?;
    let horloge = Horloge {
        decalage_s,
        vitesse,
        vitesse_depuis,
    };
    let instant = horloge.heure(maintenant_ms());
    let mut etat = lire_etat(&texte)?;
    etat.activite = activite(&mut *connexion, &planete, instant).await?;
    // D827 : les feux de la Tempête solaire déjà éteints sur la planète.
    etat.feux_eteints = crate::superviseurs::feux_eteints(&mut *connexion, &planete).await?;
    etat.stocks_exotiques = stocks_exotiques(&mut *connexion).await?;
    crate::marche::lire(&mut *connexion, &mut etat, false).await?;
    etat.manques_mines = manques_mines(&mut *connexion, &planete).await?;
    etat.commandes_livrees = commandes_livrees(&mut *connexion).await?;
    couvees(&mut *connexion, &planete, compte_id, &mut etat, instant).await?;
    crate::front::payer_dues(&mut *connexion, &planete, compte_id, &mut etat).await?;
    // D1181 : ses parts de primes de désinfection.
    crate::soutiens::payer_desinfections(&mut *connexion, compte_id, &mut etat, instant).await?;
    // D2032 : et celles des exterminations.
    crate::exterminations::payer(&mut *connexion, compte_id, &mut etat, instant).await?;
    crate::courses::payer(&mut *connexion, id, &mut etat, instant).await?;
    // D985 : ce que les emprunteurs de ce Trader lui ont remboursé.
    crate::prets::payer(&mut *connexion, id, &mut etat, instant).await?;
    // D1101 : ce que ses tickets de PredaMillion ont gagné.
    crate::loterie::payer(&mut *connexion, id, &mut etat, instant).await?;
    moteur::temps::avancer_avec(etat.donnees(), &mut etat, instant);
    // D2034 : les primes que l'État lui doit.
    payer_primes(&mut *connexion, &planete, &mut etat, instant).await?;
    visite(
        &mut *connexion,
        id,
        &mut etat,
        instant,
        i64::from(horloge.vitesse()),
    )
    .await?;
    Ok(MaBase {
        id,
        nom,
        planete,
        horloge,
        instant,
        etat,
    })
}

/// Le colon agit. D1180 : sa dernière action est notée (au bout de 7 jours sans rien faire, elle est abandonnée). D1188 :
/// détruite pendant son absence, elle attend que le colon choisisse où la réinstaller (`POST /api/abandonnee/reinstaller`).
/// D990, D1740 : les badges automatiques tombent, à chaque écriture.
async fn visite(
    connexion: &mut sqlx::PgConnection,
    id: Uuid,
    etat: &mut EtatBase,
    instant: i64,
    vitesse: i64,
) -> Resultat<()> {
    // D1748 : le civisme et les colis oubliés en gare, comptés seulement tant qu'un badge les attend.
    let d = etat.donnees();
    let attend = |mesure| moteur::badges::attendu(d, etat, mesure);
    type Ligne = (i32, f64, i64, i64, bool);
    let (messages, anciennete_j, civisme, oublies, sans_musique): Ligne = sqlx::query_as(
        "select b.messages_tchat, extract(epoch from now() - c.cree_le)::float8 / 86400, \
         case when $2 then (select coalesce(sum(points), 0)::bigint from chantier_dons \
             where planete = b.planete and base_id = b.id) else 0::bigint end, \
         case when $3 then (select count(*) from courses \
             where expediteur = b.id and etat = 'seconde_main') else 0::bigint end, \
         coalesce(c.reglages->'musique' = '0'::jsonb, false) \
         from bases b join comptes c on c.id = b.compte_id where b.id = $1",
    )
    .bind(id)
    .bind(attend(MesureBadge::Civisme))
    .bind(attend(MesureBadge::SecondeMain))
    .fetch_one(&mut *connexion)
    .await?;
    // Les dons de cette action ne sont pas encore inscrits.
    let dons = etat.dons_chantiers.iter().map(|don| don.points);
    let civisme =
        civisme + dons.sum::<i64>() + etat.plaques_civisme.iter().map(|p| p.1).sum::<i64>();
    for (mesure, total) in [
        (MesureBadge::Civisme, civisme),
        (MesureBadge::SecondeMain, oublies),
    ] {
        moteur::badges::au_total(d, etat, mesure, total as f64, instant);
    }
    // L'absence, avant que `vu_le` soit remis à jour ; en temps réel si l'horloge d'essai va plus vite.
    let absence_s = match etat.vu_le {
        0 => 0,
        vu => (instant - vu) / vitesse.max(1),
    };
    etat.vu_le = instant;
    let compteurs = moteur::capitale::Compteurs {
        messages: u32::try_from(messages).unwrap_or(0),
        anciennete_j: anciennete_j.max(0.0) as u32,
        reel: maintenant_ms().div_euclid(1000),
        absence_s,
        sans_musique,
    };
    moteur::capitale::hauts_faits_auto(etat.donnees(), etat, compteurs, instant);
    Ok(())
}

/// Une entrée ou une sortie du Trésor public d'une planète (D649, D650).
pub(crate) async fn mouvement_tresor(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    tx: i64,
) -> Resultat<()> {
    sqlx::query(
        "insert into tresor (planete, tx) values ($1, $2) \
         on conflict (planete) do update set tx = tresor.tx + excluded.tx",
    )
    .bind(planete)
    .bind(tx)
    .execute(&mut *connexion)
    .await?;
    sqlx::query("insert into tresor_mouvements (planete, tx) values ($1, $2)")
        .bind(planete)
        .bind(tx)
        .execute(&mut *connexion)
        .await?;
    Ok(())
}

/// Le stock d'exotique étranger de chaque Métropole (D287), tel qu'enregistré : le moteur l'écoule
/// lui-même jusqu'à l'heure qu'il faut.
pub(crate) async fn stocks_exotiques(
    connexion: &mut sqlx::PgConnection,
) -> Resultat<moteur::exotique::Stocks> {
    let lignes: Vec<(String, String, f64, i64)> =
        sqlx::query_as("select ville, exotique, kg, le from stocks_exotiques")
            .fetch_all(&mut *connexion)
            .await?;
    Ok(lignes
        .into_iter()
        .map(|(ville, exotique, kg, le)| {
            let cle = moteur::exotique::cle(&ville, &exotique);
            (cle, moteur::exotique::StockExotique { kg, le })
        })
        .collect())
}

/// Ajoute au stock des Métropoles l'exotique qu'une action leur a vendu (D287), après l'avoir écoulé
/// jusqu'à l'heure du jeu `instant` : en une requête, pour que deux ventes en même temps s'additionnent. D1859 : en moins, ce
/// qu'un train emporte.
pub(crate) async fn ajouter_ventes_exotiques(
    connexion: &mut sqlx::PgConnection,
    d: &moteur::donnees::Donnees,
    ventes: &[moteur::exotique::VenteExotique],
    instant: i64,
) -> Resultat<()> {
    let garde = (1.0 - d.metropole.exotique.ecoulement_pct_h / 100.0).max(0.0);
    for v in ventes {
        sqlx::query(
            "insert into stocks_exotiques (ville, exotique, kg, le) values ($1, $2, greatest($3::float8, 0), $4) \
             on conflict (ville, exotique) do update set \
             kg = greatest(stocks_exotiques.kg * power($5::float8, (greatest(excluded.le - stocks_exotiques.le, 0) / 3600.0)::float8) \
             + $3::float8, 0), le = greatest(stocks_exotiques.le, excluded.le)",
        )
        .bind(&v.ville)
        .bind(&v.exotique)
        .bind(v.kg)
        .bind(instant)
        .bind(garde)
        .execute(&mut *connexion)
        .await?;
    }
    Ok(())
}

/// D994 : ce que la planète a acheté aux mines industrielles (le moteur compte ce qui est revenu depuis).
pub(crate) async fn manques_mines(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
) -> Resultat<moteur::infrastructures::ManquesMines> {
    let lignes: Vec<(String, f64, i64)> =
        sqlx::query_as("select cle, kg, le from stocks_mines where planete = $1")
            .bind(planete)
            .fetch_all(&mut *connexion)
            .await?;
    Ok(lignes
        .into_iter()
        .map(|(cle, kg, le)| (cle, moteur::infrastructures::ManqueMine { kg, le }))
        .collect())
}

/// Ajoute au manque des mines ce qu'une action y a acheté, après y avoir remis ce qui est revenu jusqu'à `instant` :
/// en une requête, pour que deux achats en même temps s'additionnent. D1154 : la ligne de la mine est verrouillée le
/// temps d'inscrire au registre ce que ses robots ont extrait depuis le dernier achat, puis l'achat ; ce que le colon a
/// payé va au Trésor de la planète.
pub(crate) async fn ajouter_achats_mines(
    connexion: &mut sqlx::PgConnection,
    d: &moteur::donnees::Donnees,
    planete: &str,
    achats: &[moteur::infrastructures::AchatMine],
    base_id: Uuid,
    instant: i64,
) -> Resultat<()> {
    for a in achats {
        let regles = moteur::infrastructures::regles_stock_cle(d, &a.cle);
        let avant: Option<(f64, i64)> = sqlx::query_as(
            "select kg, le from stocks_mines where planete = $1 and cle = $2 for update",
        )
        .bind(planete)
        .bind(&a.cle)
        .fetch_optional(&mut *connexion)
        .await?;
        let (mine, objet) = a.cle.split_once('/').unwrap_or((&a.cle, ""));
        let (premier, manque, le) = match avant {
            None => (Some(regles.max_kg), 0.0, instant),
            Some((kg, le)) => (None, kg, le),
        };
        let lignes = moteur::registre::achat_mine(
            mine,
            objet,
            premier,
            manque,
            regles.refait_kg_h,
            instant - le,
            a.kg,
            &base_id.to_string(),
        );
        inscrire_registre(&mut *connexion, planete, instant, &lignes).await?;
        if a.tx > 0 {
            mouvement_tresor(&mut *connexion, planete, a.tx).await?;
        }
        sqlx::query(
            "insert into stocks_mines (planete, cle, kg, le) values ($1, $2, $3, $4) \
             on conflict (planete, cle) do update set \
             kg = greatest(stocks_mines.kg - $5::float8 * (greatest(excluded.le - stocks_mines.le, 0) / 3600.0)::float8, 0) \
             + excluded.kg, le = greatest(stocks_mines.le, excluded.le)",
        )
        .bind(planete)
        .bind(&a.cle)
        .bind(a.kg)
        .bind(instant)
        .bind(regles.refait_kg_h)
        .execute(&mut *connexion)
        .await?;
    }
    Ok(())
}

/// D1154 : inscrit des mouvements au registre de l'État de la planète (on n'y efface jamais rien).
pub(crate) async fn inscrire_registre(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    instant: i64,
    lignes: &[moteur::registre::Mouvement],
) -> Resultat<()> {
    if lignes.is_empty() {
        return Ok(());
    }
    sqlx::query(
        "insert into etat_registre (planete, instant, objet, quantite, de, vers, cause, reference) \
         select $1, $2, t.* from unnest($3::text[], $4::float8[], $5::text[], $6::text[], $7::text[], $8::text[]) t",
    )
    .bind(planete)
    .bind(instant)
    .bind(lignes.iter().map(|m| m.objet.as_str()).collect::<Vec<_>>())
    .bind(lignes.iter().map(|m| m.quantite).collect::<Vec<_>>())
    .bind(lignes.iter().map(|m| m.de.as_str()).collect::<Vec<_>>())
    .bind(lignes.iter().map(|m| m.vers.as_str()).collect::<Vec<_>>())
    .bind(lignes.iter().map(|m| m.cause.texte()).collect::<Vec<_>>())
    .bind(lignes.iter().map(|m| m.reference.as_deref()).collect::<Vec<_>>())
    .execute(&mut *connexion)
    .await?;
    Ok(())
}

/// Ce qui a été livré aux commandes des Métropoles (D289), ces deux dernières semaines.
pub(crate) async fn commandes_livrees(
    connexion: &mut sqlx::PgConnection,
) -> Resultat<std::collections::BTreeMap<String, f64>> {
    let lignes: Vec<(String, f64)> = sqlx::query_as(
        "select id, livre_kg from commandes_metropoles where cree_le > now() - interval '15 days'",
    )
    .fetch_all(&mut *connexion)
    .await?;
    Ok(lignes.into_iter().collect())
}

/// Ajoute ce que l'action a livré aux commandes (D289). Une livraison qui dépasserait la quantité (un autre
/// colon a rempli la commande entre-temps) est refusée : rien n'est enregistré.
pub(crate) async fn ajouter_livraisons(
    connexion: &mut sqlx::PgConnection,
    d: &moteur::donnees::Donnees,
    livraisons: &[moteur::commandes_metropoles::Livraison],
    besoins: &[moteur::decideur_etat::BesoinCapitale],
    instant: i64,
) -> Resultat<()> {
    for l in livraisons {
        let semaine = moteur::commandes_metropoles::semaine(d, instant);
        // D1161 : un besoin de la Capitale se compte comme une commande (le premier qui le livre le remporte).
        let quantite = d
            .metropole
            .planetes
            .iter()
            .flat_map(|p| moteur::commandes_metropoles::de_la_semaine(d, &p.id, semaine))
            .find(|c| c.id == l.commande)
            .map(|c| c.quantite_kg)
            .or_else(|| {
                besoins
                    .iter()
                    .find(|b| b.id == l.commande)
                    .map(|b| b.quantite)
            })
            .ok_or(ErreurApi::Regle(actions::Refus::CommandeFermee.code()))?;
        sqlx::query(
            "insert into commandes_metropoles (id, quantite_kg) values ($1, $2) on conflict (id) do nothing",
        )
        .bind(&l.commande)
        .bind(quantite)
        .execute(&mut *connexion)
        .await?;
        let fait = sqlx::query(
            "update commandes_metropoles set livre_kg = livre_kg + $2              where id = $1 and livre_kg + $2 <= quantite_kg + 0.001",
        )
        .bind(&l.commande)
        .bind(l.kg)
        .execute(&mut *connexion)
        .await?;
        if fait.rows_affected() == 0 {
            return Err(ErreurApi::Regle(actions::Refus::CommandeFermee.code()));
        }
    }
    Ok(())
}

pub(crate) async fn enregistrer(
    connexion: &mut sqlx::PgConnection,
    id: Uuid,
    base: &EtatBase,
) -> Resultat<()> {
    sqlx::query("update bases set etat = $2::jsonb, points = $3, modifie_le = now() where id = $1")
        .bind(id)
        .bind(ecrire_etat(base)?)
        .bind(moteur::vue::points(base))
        .execute(&mut *connexion)
        .await?;
    // D985 : ce que la base a remboursé à ses Traders.
    crate::prets::noter_versements(connexion, id, base).await?;
    Ok(())
}

fn limite_comptoir(etat: &Etat, connecte: &Connecte) -> Resultat<()> {
    let cle = format!("comptoir:{}", connecte.compte_id);
    if etat.limites.autoriser(&cle, 30, Duration::from_secs(60)) {
        Ok(())
    } else {
        Err(ErreurApi::TropDeDemandes)
    }
}

pub(crate) fn regle(refus: actions::Refus) -> ErreurApi {
    ErreurApi::Regle(refus.code())
}

/// `GET /api/comptoir` — les annonces du Comptoir de la planète (D645).
pub async fn comptoir(State(etat): State<Etat>, connecte: Connecte) -> Resultat<Json<Comptoir>> {
    type Ligne = (Uuid, String, String, f64, i64, bool);
    let lignes: Vec<Ligne> = sqlx::query_as(
        "select a.id, b.nom, a.objet, a.quantite, a.prix_tx, b.compte_id = $1 \
         from comptoir_annonces a join bases b on b.id = a.base_id \
         where a.planete = coalesce((select planete from bases where compte_id = $1), 'teide') \
         order by a.cree_le desc limit 200",
    )
    .bind(connecte.compte_id)
    .fetch_all(&etat.base)
    .await?;
    let annonces = lignes
        .into_iter()
        .map(
            |(id, vendeur, objet, quantite, prix_tx, a_moi)| AnnonceComptoir {
                id: id.to_string(),
                vendeur,
                objet,
                quantite,
                prix_tx,
                a_moi,
            },
        )
        .collect();
    Ok(Json(Comptoir { annonces }))
}

/// `POST /api/comptoir/vendre` — mettre en vente : l'objet quitte l'Entrepôt (D645).
pub async fn vendre_comptoir(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeAnnonce>,
) -> Resultat<Json<ReponseBase>> {
    limite_comptoir(&etat, &connecte)?;
    let mut transaction = etat.base.begin().await?;
    let mut moi = ma_base(&mut transaction, connecte.compte_id).await?;
    let deja: i64 = sqlx::query_scalar("select count(*) from comptoir_annonces where base_id = $1")
        .bind(moi.id)
        .fetch_one(&mut *transaction)
        .await?;
    if deja >= moteur::comptoir::ANNONCES_MAX as i64 {
        return Err(regle(actions::Refus::TropDAnnonces));
    }
    let d = moi.etat.donnees();
    moteur::comptoir::mettre_en_vente(
        d,
        &mut moi.etat,
        &demande.objet,
        demande.quantite,
        demande.prix_tx,
    )
    .map_err(regle)?;
    sqlx::query(
        "insert into comptoir_annonces (planete, base_id, objet, quantite, prix_tx) \
         values ($1, $2, $3, $4, $5)",
    )
    .bind(&moi.planete)
    .bind(moi.id)
    .bind(&demande.objet)
    .bind(demande.quantite)
    .bind(demande.prix_tx)
    .execute(&mut *transaction)
    .await?;
    enregistrer(&mut transaction, moi.id, &moi.etat).await?;
    transaction.commit().await?;
    Ok(moi.reponse(&etat, &connecte))
}

/// `POST /api/comptoir/retirer` — retirer son annonce : l'objet revient à l'Entrepôt (D645).
pub async fn retirer_comptoir(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeComptoir>,
) -> Resultat<Json<ReponseBase>> {
    limite_comptoir(&etat, &connecte)?;
    let annonce = Uuid::parse_str(&demande.annonce).map_err(|_| ErreurApi::Invalide("annonce"))?;
    let mut transaction = etat.base.begin().await?;
    let mut moi = ma_base(&mut transaction, connecte.compte_id).await?;
    let retiree: Option<(String, f64)> = sqlx::query_as(
        "delete from comptoir_annonces where id = $1 and base_id = $2 returning objet, quantite",
    )
    .bind(annonce)
    .bind(moi.id)
    .fetch_optional(&mut *transaction)
    .await?;
    let (objet, quantite) = retiree.ok_or_else(|| regle(actions::Refus::AnnoncePartie))?;
    moteur::comptoir::reprendre(&mut moi.etat, &objet, quantite);
    moi.badge("attachement");
    enregistrer(&mut transaction, moi.id, &moi.etat).await?;
    transaction.commit().await?;
    Ok(moi.reponse(&etat, &connecte))
}

/// D1461 : un achat à la station marchande d'un autre colon.
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeStation {
    /// La base de son Trader, et le rang de sa flotte.
    pub base: String,
    pub flotte: usize,
    /// Ce que le colon a vu : si le prix ou la monnaie a changé, rien n'est vendu.
    pub objet: String,
    pub prix: f64,
    pub monnaie: String,
    pub quantite: f64,
    /// Ma flotte arrêtée devant ; aucune : par cargo.
    #[serde(default)]
    #[ts(optional)]
    pub avec: Option<usize>,
}

/// `POST /api/station/acheter` — acheter à une station marchande (D1461) : les deux bases sont verrouillées dans l'ordre
/// de leur identifiant.
pub async fn acheter_station(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeStation>,
) -> Resultat<Json<ReponseBase>> {
    limite_comptoir(&etat, &connecte)?;
    let vendeur_id = Uuid::parse_str(&demande.base).map_err(|_| ErreurApi::Invalide("base"))?;
    let mut transaction = etat.base.begin().await?;
    type Ligne = (Uuid, Uuid, String, String, String, i64, i16, i64);
    let lignes: Vec<Ligne> = sqlx::query_as(
        "select id, compte_id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
         from bases where compte_id = $1 or id = $2 order by id for update",
    )
    .bind(connecte.compte_id)
    .bind(vendeur_id)
    .fetch_all(&mut *transaction)
    .await?;
    let moi = lignes
        .iter()
        .find(|l| l.1 == connecte.compte_id)
        .ok_or(ErreurApi::Introuvable)?;
    let vendeur = lignes
        .iter()
        .find(|l| l.0 == vendeur_id && l.1 != connecte.compte_id && l.3 == moi.3)
        .ok_or(ErreurApi::Invalide("base"))?;
    let d = moteur::donnees::donnees_de(&moi.3);
    let reel = maintenant_ms();
    let horloge = |l: &Ligne| Horloge {
        decalage_s: l.5,
        vitesse: l.6,
        vitesse_depuis: l.7,
    };
    let (instant, instant_vendeur) = (horloge(moi).heure(reel), horloge(vendeur).heure(reel));
    let mut base_vendeur = lire_etat(&vendeur.4)?;
    moteur::temps::avancer_avec(base_vendeur.donnees(), &mut base_vendeur, instant_vendeur);
    let partie = || regle(actions::Refus::AnnoncePartie);
    let station = base_vendeur
        .flottes
        .get(demande.flotte)
        .ok_or_else(partie)?;
    let lieu = station.position;
    let offre = moteur::stations::offres(d, station)
        .into_iter()
        .find(|o| {
            o.objet == demande.objet
                && o.monnaie == demande.monnaie
                && (o.prix - demande.prix).abs() < 1e-6
        })
        .ok_or_else(partie)?;
    let mut base = lire_etat(&moi.4)?;
    moteur::temps::avancer_avec(base.donnees(), &mut base, instant);
    moteur::stations::acheter(
        d,
        &mut base,
        lieu,
        &offre,
        demande.quantite,
        demande.avec,
        instant,
    )
    .map_err(regle)?;
    moteur::stations::encaisser(
        d,
        &mut base_vendeur,
        demande.flotte,
        &offre,
        demande.quantite,
        &moi.2,
        instant_vendeur,
    );
    // D2055 : le prix en TX de sa planète.
    let prix = offre.prix * demande.quantite * moteur::change::taux(&base, &offre.monnaie)
        / moteur::change::taux(&base, &base.planete);
    crate::surveillance::noter(
        &mut transaction,
        crate::surveillance::Passage {
            de: vendeur.0,
            vers: moi.0,
            canal: "station",
            objet: &demande.objet,
            quantite: demande.quantite,
            valeur_tx: moteur::comptoir::prix_juste(d, &demande.objet, demande.quantite, prix),
            contre_tx: prix,
        },
    )
    .await?;
    enregistrer(&mut transaction, moi.0, &base).await?;
    enregistrer(&mut transaction, vendeur.0, &base_vendeur).await?;
    transaction.commit().await?;
    Ok(Json(ReponseBase {
        nom: moi.2.clone(),
        planete: moi.3.clone(),
        etat: base,
        maintenant: instant,
        vitesse: horloge(moi).vitesse(),
        temps_reglable: temps_reglable(&etat, &connecte),
    }))
}

/// `POST /api/comptoir/acheter` — acheter une annonce (D645) : les deux bases sont verrouillées
/// dans l'ordre de leur identifiant ; l'annonce est supprimée, le premier qui achète l'emporte.
pub async fn acheter_comptoir(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeComptoir>,
) -> Resultat<Json<ReponseBase>> {
    limite_comptoir(&etat, &connecte)?;
    let annonce = Uuid::parse_str(&demande.annonce).map_err(|_| ErreurApi::Invalide("annonce"))?;
    let mut transaction = etat.base.begin().await?;
    let vendeur_id: Option<Uuid> =
        sqlx::query_scalar("select base_id from comptoir_annonces where id = $1")
            .bind(annonce)
            .fetch_optional(&mut *transaction)
            .await?;
    let vendeur_id = vendeur_id.ok_or_else(|| regle(actions::Refus::AnnoncePartie))?;
    type Ligne = (Uuid, Uuid, String, String, String, i64, i16, i64);
    let lignes: Vec<Ligne> = sqlx::query_as(
        "select id, compte_id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
         from bases where compte_id = $1 or id = $2 order by id for update",
    )
    .bind(connecte.compte_id)
    .bind(vendeur_id)
    .fetch_all(&mut *transaction)
    .await?;
    let moi = lignes
        .iter()
        .find(|l| l.1 == connecte.compte_id)
        .ok_or(ErreurApi::Introuvable)?;
    let vendeur = lignes
        .iter()
        .find(|l| l.0 == vendeur_id && l.1 != connecte.compte_id && l.3 == moi.3)
        .ok_or(ErreurApi::Invalide("annonce"))?;
    let prise: Option<(String, f64, i64)> = sqlx::query_as(
        "delete from comptoir_annonces where id = $1 returning objet, quantite, prix_tx",
    )
    .bind(annonce)
    .fetch_optional(&mut *transaction)
    .await?;
    let (objet, quantite, prix_tx) = prise.ok_or_else(|| regle(actions::Refus::AnnoncePartie))?;
    let d = moteur::donnees::donnees_de(&moi.3);
    let reel = maintenant_ms();
    let horloge = |l: &Ligne| Horloge {
        decalage_s: l.5,
        vitesse: l.6,
        vitesse_depuis: l.7,
    };
    let (instant, instant_vendeur) = (horloge(moi).heure(reel), horloge(vendeur).heure(reel));
    let mut base = lire_etat(&moi.4)?;
    moteur::temps::avancer_avec(base.donnees(), &mut base, instant);
    moteur::comptoir::acheter(d, &mut base, &objet, quantite, prix_tx, instant).map_err(regle)?;
    let mut base_vendeur = lire_etat(&vendeur.4)?;
    moteur::temps::avancer_avec(base_vendeur.donnees(), &mut base_vendeur, instant_vendeur);
    // D807 : la taxe des Superviseurs en vigueur, versée au Trésor public dès la vente.
    promulguer(&mut transaction, &moi.3).await?;
    base_vendeur.lois = lois_en_vigueur(&mut transaction).await?;
    moteur::comptoir::encaisser(
        d,
        &mut base_vendeur,
        &objet,
        quantite,
        prix_tx,
        &moi.2,
        instant_vendeur,
    );
    for (planete_tresor, tx) in std::mem::take(&mut base_vendeur.taxes_tresor) {
        mouvement_tresor(&mut transaction, &planete_tresor, tx).await?;
    }
    crate::surveillance::noter(
        &mut transaction,
        crate::surveillance::Passage {
            de: vendeur.0,
            vers: moi.0,
            canal: "comptoir",
            objet: &objet,
            quantite,
            valeur_tx: moteur::comptoir::prix_juste(d, &objet, quantite, prix_tx as f64),
            contre_tx: prix_tx as f64,
        },
    )
    .await?;
    enregistrer(&mut transaction, moi.0, &base).await?;
    enregistrer(&mut transaction, vendeur.0, &base_vendeur).await?;
    transaction.commit().await?;
    Ok(Json(ReponseBase {
        nom: moi.2.clone(),
        planete: moi.3.clone(),
        etat: base,
        maintenant: instant,
        vitesse: horloge(moi).vitesse(),
        temps_reglable: temps_reglable(&etat, &connecte),
    }))
}

/// Céder à la casse (D646).
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeRecyclage {
    pub objet: String,
    pub quantite: f64,
}

/// `POST /api/recyclage/ceder` — céder à la casse : payé tout de suite (D646) ; D2021 : elle ne revend rien.
pub async fn ceder_recyclage(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeRecyclage>,
) -> Resultat<Json<ReponseBase>> {
    limite_comptoir(&etat, &connecte)?;
    let mut transaction = etat.base.begin().await?;
    let mut moi = ma_base(&mut transaction, connecte.compte_id).await?;
    let d = moi.etat.donnees();
    moteur::recyclage::ceder(d, &mut moi.etat, &demande.objet, demande.quantite).map_err(regle)?;
    enregistrer(&mut transaction, moi.id, &moi.etat).await?;
    transaction.commit().await?;
    Ok(moi.reponse(&etat, &connecte))
}

/// Les colons actifs d'une planète : ceux qui ont joué dans les 7 derniers jours (D649).
async fn actifs(connexion: &mut sqlx::PgConnection, planete: &str) -> Resultat<u32> {
    let n: i64 = sqlx::query_scalar(
        "select count(*) from bases where planete = $1 and modifie_le > now() - interval '7 days'",
    )
    .bind(planete)
    .fetch_one(&mut *connexion)
    .await?;
    Ok(u32::try_from(n).unwrap_or(u32::MAX))
}

/// Promulgue les sessions closes et pas encore promulguées de cette planète (D649) : pour chaque loi,
/// l'option adoptée (quorum, sinon la règle reste) devient celle en vigueur.
async fn promulguer(connexion: &mut sqlx::PgConnection, planete: &str) -> Resultat<()> {
    let d = moteur::donnees::donnees_de(planete);
    let heure = maintenant();
    let courante = moteur::parlement::session(heure);
    let close = if heure >= moteur::parlement::cloture(heure) {
        courante
    } else {
        courante - 1
    };
    let sessions: Vec<i64> = sqlx::query_scalar(
        "select distinct v.session from parlement_votes v \
         where v.planete = $1 and v.session <= $2 \
           and not exists (select 1 from parlement_sessions s \
                           where s.planete = v.planete and s.session = v.session) \
         order by v.session",
    )
    .bind(planete)
    .bind(close)
    .fetch_all(&mut *connexion)
    .await?;
    for session in sessions {
        let n = actifs(connexion, planete).await?;
        let inseree = sqlx::query(
            "insert into parlement_sessions (planete, session, actifs) values ($1, $2, $3) \
             on conflict do nothing",
        )
        .bind(planete)
        .bind(session)
        .bind(i32::try_from(n).unwrap_or(i32::MAX))
        .execute(&mut *connexion)
        .await?;
        if inseree.rows_affected() == 0 {
            continue;
        }
        for loi in &d.parlement.lois {
            let comptes: Vec<(i32, i64)> = sqlx::query_as(
                "select choix, count(*) from parlement_votes \
                 where planete = $1 and session = $2 and loi = $3 group by choix",
            )
            .bind(planete)
            .bind(session)
            .bind(&loi.id)
            .fetch_all(&mut *connexion)
            .await?;
            let mut voix = vec![0u32; loi.options.len()];
            for (choix, n) in comptes {
                if let Some(v) = usize::try_from(choix).ok().and_then(|c| voix.get_mut(c)) {
                    *v = u32::try_from(n).unwrap_or(u32::MAX);
                }
            }
            let actuel: Option<i32> = sqlx::query_scalar(
                "select choix from parlement_lois where planete = $1 and loi = $2",
            )
            .bind(planete)
            .bind(&loi.id)
            .fetch_optional(&mut *connexion)
            .await?;
            let en_vigueur = actuel
                .and_then(|c| usize::try_from(c).ok())
                .unwrap_or(loi.defaut);
            let adoptee = moteur::parlement::adoptee(d, &voix, en_vigueur, n);
            if adoptee != en_vigueur {
                sqlx::query(
                    "insert into parlement_lois (planete, loi, choix, session) values ($1, $2, $3, $4) \
                     on conflict (planete, loi) do update set choix = excluded.choix, session = excluded.session",
                )
                .bind(planete)
                .bind(&loi.id)
                .bind(adoptee as i32)
                .bind(session)
                .execute(&mut *connexion)
                .await?;
            }
        }
    }
    Ok(())
}

/// Les options en vigueur, par planète et par loi.
async fn choix_en_vigueur(
    connexion: &mut sqlx::PgConnection,
) -> Resultat<std::collections::BTreeMap<String, std::collections::BTreeMap<String, usize>>> {
    let lignes: Vec<(String, String, i32)> =
        sqlx::query_as("select planete, loi, choix from parlement_lois")
            .fetch_all(&mut *connexion)
            .await?;
    let mut choix: std::collections::BTreeMap<String, std::collections::BTreeMap<String, usize>> =
        Default::default();
    for (planete, loi, c) in lignes {
        if let Ok(c) = usize::try_from(c) {
            choix.entry(planete).or_default().insert(loi, c);
        }
    }
    Ok(choix)
}

/// Les lois en vigueur sur chaque planète (D649), pour le moteur.
pub(crate) async fn lois_en_vigueur(
    connexion: &mut sqlx::PgConnection,
) -> Resultat<std::collections::BTreeMap<String, moteur::parlement::Lois>> {
    let d = moteur::donnees::donnees();
    Ok(choix_en_vigueur(connexion)
        .await?
        .into_iter()
        .map(|(planete, choix)| (planete, moteur::parlement::lois(d, &choix)))
        .collect())
}

/// Une loi de la session, pour la page du Parlement (D649).
#[derive(Serialize, TS)]
#[ts(export)]
pub struct LoiSession {
    pub id: String,
    pub options: Vec<u32>,
    /// Le rang de l'option en vigueur.
    pub en_vigueur: usize,
    /// Les voix de chaque option, dans l'ordre.
    pub voix: Vec<u32>,
    /// Le vote du joueur, s'il a voté.
    #[ts(optional)]
    pub mon_vote: Option<usize>,
}

/// La session du Parlement de la planète du joueur (D649).
#[derive(Serialize, TS)]
#[ts(export)]
pub struct Parlement {
    pub planete: String,
    #[ts(type = "number")]
    pub session: i64,
    /// Le jour de la session, de 0 (J1) à 6 (J7).
    pub jour: u32,
    pub vote_ouvert: bool,
    /// La clôture du vote (secondes, temps réel).
    #[ts(type = "number")]
    pub cloture: i64,
    /// La fin de la session (secondes, temps réel).
    #[ts(type = "number")]
    pub fin: i64,
    #[ts(type = "number")]
    pub maintenant: i64,
    pub actifs: u32,
    pub quorum: u32,
    pub lois: Vec<LoiSession>,
    #[ts(type = "number")]
    pub tresor_tx: i64,
    /// Le Trésor des 7 derniers jours, du plus ancien au plus récent : [recettes, versements].
    #[ts(type = "Array<[number, number]>")]
    pub tresor_jours: Vec<[i64; 2]>,
}

/// Un vote au Parlement (D649).
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeVote {
    pub loi: String,
    pub choix: usize,
}

/// `GET /api/parlement` — la session de la planète du joueur : lois, voix, quorum, Trésor (D649).
pub async fn parlement(State(etat): State<Etat>, connecte: Connecte) -> Resultat<Json<Parlement>> {
    let d = moteur::donnees::donnees();
    let mut transaction = etat.base.begin().await?;
    let moi: Option<(Uuid, String)> =
        sqlx::query_as("select id, planete from bases where compte_id = $1")
            .bind(connecte.compte_id)
            .fetch_optional(&mut *transaction)
            .await?;
    let (base_id, planete) = moi.ok_or(ErreurApi::Introuvable)?;
    promulguer(&mut transaction, &planete).await?;
    let heure = maintenant();
    let tresor_jours = tresor_jours(&mut transaction, &planete).await?;
    let session = moteur::parlement::session(heure);
    let choix = choix_en_vigueur(&mut transaction)
        .await?
        .remove(&planete)
        .unwrap_or_default();
    let mut lois = Vec::new();
    for loi in &d.parlement.lois {
        let comptes: Vec<(i32, i64)> = sqlx::query_as(
            "select choix, count(*) from parlement_votes \
             where planete = $1 and session = $2 and loi = $3 group by choix",
        )
        .bind(&planete)
        .bind(session)
        .bind(&loi.id)
        .fetch_all(&mut *transaction)
        .await?;
        let mut voix = vec![0u32; loi.options.len()];
        for (c, n) in comptes {
            if let Some(v) = usize::try_from(c).ok().and_then(|c| voix.get_mut(c)) {
                *v = u32::try_from(n).unwrap_or(u32::MAX);
            }
        }
        let mon_vote: Option<i32> = sqlx::query_scalar(
            "select choix from parlement_votes \
             where planete = $1 and session = $2 and loi = $3 and base_id = $4",
        )
        .bind(&planete)
        .bind(session)
        .bind(&loi.id)
        .bind(base_id)
        .fetch_optional(&mut *transaction)
        .await?;
        lois.push(LoiSession {
            id: loi.id.clone(),
            options: loi.options.clone(),
            en_vigueur: choix.get(&loi.id).copied().unwrap_or(loi.defaut),
            voix,
            mon_vote: mon_vote.and_then(|c| usize::try_from(c).ok()),
        });
    }
    let n = actifs(&mut transaction, &planete).await?;
    let tresor_tx: Option<i64> = sqlx::query_scalar("select tx from tresor where planete = $1")
        .bind(&planete)
        .fetch_optional(&mut *transaction)
        .await?;
    transaction.commit().await?;
    Ok(Json(Parlement {
        planete,
        session,
        jour: moteur::parlement::jour(heure),
        vote_ouvert: moteur::parlement::vote_ouvert(heure),
        cloture: moteur::parlement::cloture(heure),
        fin: moteur::parlement::debut_session(heure) + moteur::saisons::SEMAINE_S,
        maintenant: heure,
        actifs: n,
        quorum: moteur::parlement::quorum(d, n),
        lois,
        tresor_tx: tresor_tx.unwrap_or(0),
        tresor_jours,
    }))
}

/// Une loi en vigueur sur la planète, pour la page des Décrets (D698).
#[derive(Serialize, TS)]
#[ts(export)]
pub struct LoiEnVigueur {
    pub id: String,
    pub options: Vec<u32>,
    pub en_vigueur: usize,
}

/// Les Décrets et le registre des lois de la planète du joueur (D698, maquette « Capitale · Décrets et
/// registre ») : les règles de l'Impératrice (chiffres des données), les lois en vigueur, et le registre
/// refait à partir des sessions closes.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct Decrets {
    pub planete: String,
    pub plafond_pillage_pct: f64,
    pub lois: Vec<LoiEnVigueur>,
    pub registre: Vec<moteur::parlement::EntreeRegistre>,
    /// La victoire de la planète à l'Effort de Guerre (D800) : un décret d'Angie tant que ses bonus durent.
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub victoire: Option<moteur::effort::Victoire>,
}

/// `GET /api/decrets` — les Décrets et le registre des lois (D698).
pub async fn decrets(State(etat): State<Etat>, connecte: Connecte) -> Resultat<Json<Decrets>> {
    let d = moteur::donnees::donnees();
    let mut transaction = etat.base.begin().await?;
    let planete: Option<String> =
        sqlx::query_scalar("select planete from bases where compte_id = $1")
            .bind(connecte.compte_id)
            .fetch_optional(&mut *transaction)
            .await?;
    let planete = planete.ok_or(ErreurApi::Introuvable)?;
    promulguer(&mut transaction, &planete).await?;
    let closes: Vec<(i64, i32)> = sqlx::query_as(
        "select session, actifs from parlement_sessions where planete = $1 order by session",
    )
    .bind(&planete)
    .fetch_all(&mut *transaction)
    .await?;
    let mut sessions = Vec::new();
    for (session, actifs) in closes {
        let comptes: Vec<(String, i32, i64)> = sqlx::query_as(
            "select loi, choix, count(*) from parlement_votes              where planete = $1 and session = $2 group by loi, choix",
        )
        .bind(&planete)
        .bind(session)
        .fetch_all(&mut *transaction)
        .await?;
        let mut s = moteur::parlement::SessionClose {
            session,
            actifs: u32::try_from(actifs).unwrap_or(0),
            ..Default::default()
        };
        for (loi, choix, n) in comptes {
            let Some(fiche) = d.parlement.lois.iter().find(|l| l.id == loi) else {
                continue;
            };
            let voix = s
                .voix
                .entry(loi)
                .or_insert_with(|| vec![0; fiche.options.len()]);
            if let Some(v) = usize::try_from(choix).ok().and_then(|c| voix.get_mut(c)) {
                *v = u32::try_from(n).unwrap_or(u32::MAX);
            }
        }
        sessions.push(s);
    }
    let choix = choix_en_vigueur(&mut transaction)
        .await?
        .remove(&planete)
        .unwrap_or_default();
    let victoire = crate::effort::victoire(&mut transaction, &planete).await?;
    transaction.commit().await?;
    let lois = d
        .parlement
        .lois
        .iter()
        .map(|l| LoiEnVigueur {
            id: l.id.clone(),
            options: l.options.clone(),
            en_vigueur: choix.get(&l.id).copied().unwrap_or(l.defaut),
        })
        .collect();
    Ok(Json(Decrets {
        planete,
        plafond_pillage_pct: d.flottes.combat.raid.plafond_pillage_pct,
        lois,
        registre: moteur::parlement::registre(d, &sessions),
        victoire,
    }))
}

/// `POST /api/parlement/voter` — voter (ou changer son vote) pendant les jours de vote (D649).
pub async fn voter(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeVote>,
) -> Resultat<Json<Parlement>> {
    limite_comptoir(&etat, &connecte)?;
    let d = moteur::donnees::donnees();
    let loi = d
        .parlement
        .lois
        .iter()
        .find(|l| l.id == demande.loi)
        .ok_or(ErreurApi::Invalide("loi"))?;
    if demande.choix >= loi.options.len() {
        return Err(ErreurApi::Invalide("choix"));
    }
    let heure = maintenant();
    if !moteur::parlement::vote_ouvert(heure) {
        return Err(ErreurApi::Regle("vote_ferme".into()));
    }
    let moi: Option<(Uuid, String, String)> =
        sqlx::query_as("select id, planete, etat::text from bases where compte_id = $1")
            .bind(connecte.compte_id)
            .fetch_optional(&etat.base)
            .await?;
    let (base_id, planete, texte) = moi.ok_or(ErreurApi::Introuvable)?;
    if lire_etat(&texte)?.tutoriel < moteur::etat::TUTO_LIBRE {
        return Err(ErreurApi::Regle("demande_invalide".into()));
    }
    let mut transaction = etat.base.begin().await?;
    sqlx::query(
        "insert into parlement_votes (planete, session, loi, base_id, choix) values ($1, $2, $3, $4, $5) \
         on conflict (planete, session, loi, base_id) do update set choix = excluded.choix, modifie_le = now()",
    )
    .bind(&planete)
    .bind(moteur::parlement::session(heure))
    .bind(&loi.id)
    .bind(base_id)
    .bind(demande.choix as i32)
    .execute(&mut *transaction)
    .await?;
    // D1740 : Isoloir.
    changer_badges(&mut transaction, base_id, |base, instant| {
        moteur::capitale::accorder(base.donnees(), base, "isoloir", instant)
    })
    .await?;
    transaction.commit().await?;
    parlement(State(etat), connecte).await
}

/// Ce que le Trésor de la planète peut payer pendant l'action (D649, D804). Si une prime Support
/// attend, le Trésor est verrouillé jusqu'à la fin de l'action : deux colons ne dépensent pas la
/// même caisse.
pub(crate) async fn caisse_planete(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    prime: bool,
) -> Resultat<moteur::tresor::Caisse> {
    let mut caisse = moteur::tresor::Caisse::default();
    if prime {
        let tresor: Option<i64> =
            sqlx::query_scalar("select tx from tresor where planete = $1 for update")
                .bind(planete)
                .fetch_optional(&mut *connexion)
                .await?;
        caisse.tresor_tx = tresor.unwrap_or(0).max(0);
    }
    Ok(caisse)
}

/// D2034 : le Trésor paie à ce colon les primes qu'il lui doit, dans la limite de sa caisse. Il n'est pas verrouillé ici : ce
/// qui est versé attend dans la base, et sort de la caisse avec `solder_tresor`, en fin d'action. Verrouillé avant les
/// couvées ou la base d'un voisin, il bloquerait deux colons l'un l'autre.
async fn payer_primes(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    base: &mut EtatBase,
    instant: i64,
) -> Resultat<()> {
    let reste = tresor_de(&mut *connexion, planete).await? - base.primes_versees;
    let caisse = moteur::tresor::Caisse {
        tresor_tx: reste,
        verse_tx: 0,
    };
    let avant = std::mem::replace(&mut base.caisse, caisse);
    let verse = moteur::tresor::regler(base, instant);
    base.caisse = avant;
    base.primes_versees += verse;
    base.tresor_vu = (reste - verse).max(0);
    Ok(())
}

/// D2034 : le Trésor encaisse ce que cette base a payé à l'État et sort les primes qu'elle a touchées. En dernier, juste
/// avant d'enregistrer la base ; les planètes toujours dans le même ordre.
async fn solder_tresor(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    base: &mut EtatBase,
) -> Resultat<()> {
    let sorties = std::mem::take(&mut base.primes_versees);
    let mut recettes = std::mem::take(&mut base.taxes_tresor);
    if sorties > 0 {
        recettes.entry(planete.to_string()).or_insert(0);
    }
    for (p, tx) in recettes {
        if tx != 0 {
            mouvement_tresor(&mut *connexion, &p, tx).await?;
        }
        if p == planete && sorties > 0 {
            mouvement_tresor(&mut *connexion, &p, -sorties).await?;
        }
    }
    Ok(())
}

async fn tresor_de(connexion: &mut sqlx::PgConnection, planete: &str) -> Resultat<i64> {
    let tx: Option<i64> = sqlx::query_scalar("select tx from tresor where planete = $1")
        .bind(planete)
        .fetch_optional(&mut *connexion)
        .await?;
    Ok(tx.unwrap_or(0).max(0))
}

/// Le Trésor des 7 derniers jours de la planète, du plus ancien au plus récent : [recettes,
/// versements] (D649).
async fn tresor_jours(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
) -> Resultat<Vec<[i64; 2]>> {
    let jours: Vec<(i32, i64, i64)> = sqlx::query_as(
        "select floor(extract(epoch from now() - le) / 86400)::int as j,                 coalesce(sum(greatest(tx, 0)), 0)::bigint, coalesce(sum(greatest(-tx, 0)), 0)::bigint          from tresor_mouvements where planete = $1 and le > now() - interval '7 days' group by j",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    let mut tresor_jours = vec![[0i64; 2]; 7];
    for (j, recettes, versements) in jours {
        if let Some(case) = usize::try_from(6 - j)
            .ok()
            .and_then(|i| tresor_jours.get_mut(i))
        {
            *case = [recettes, versements];
        }
    }
    Ok(tresor_jours)
}

/// Le citoyen qui parle ou vote : sa base, sa planète, le tutoriel fini (D649, D806).
pub(crate) async fn citoyen(etat: &Etat, connecte: &Connecte) -> Resultat<(Uuid, String)> {
    let mut connexion = etat.base.acquire().await?;
    let moi = crate::etats_lus::du_joueur(&mut connexion, connecte.compte_id)
        .await?
        .ok_or(ErreurApi::Introuvable)?;
    if moi.etat.tutoriel < moteur::etat::TUTO_LIBRE {
        return Err(ErreurApi::Regle("demande_invalide".into()));
    }
    Ok((moi.id, moi.planete))
}

/// Une ligne de `chantiers_a_jour` : identifiant, niveau, TX, pièces, fin du projet actif, fin des travaux.
type LigneChantier = (String, i32, i64, f64, Option<i64>, Option<i64>);

/// L'avancement des chantiers planétaires d'une planète (D651), verrouillé pour un don.
pub(crate) async fn avancement_chantiers(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    verrou: bool,
) -> Resultat<std::collections::BTreeMap<String, moteur::chantiers::Avancement>> {
    if verrou {
        sqlx::query("select 1 from chantiers where planete = $1 for update")
            .bind(planete)
            .execute(&mut *connexion)
            .await?;
    }
    // D1427 : la vue compte les travaux finis.
    let lignes: Vec<LigneChantier> = sqlx::query_as(
        "select id, niveau, tx, quantite, actif_jusqu_a, travaux_fin from chantiers_a_jour where planete = $1",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    Ok(lignes
        .into_iter()
        .map(|(id, niveau, tx, quantite, actif_jusqu_a, travaux_fin)| {
            let niveau = u32::try_from(niveau).unwrap_or(0);
            (
                id,
                moteur::chantiers::Avancement {
                    niveau,
                    tx,
                    quantite,
                    actif_jusqu_a,
                    travaux_fin,
                },
            )
        })
        .collect())
}

/// Un chantier planétaire, pour la page des Chantiers (D651).
#[derive(Serialize, TS)]
#[ts(export)]
pub struct ChantierVue {
    pub id: String,
    pub objet: String,
    pub niveau: u32,
    pub niveau_max: u32,
    /// Ce qui est réuni pour le niveau suivant, et ce qu'il faut (rien au niveau maximal).
    #[ts(type = "number")]
    pub tx: i64,
    pub quantite: f64,
    #[ts(type = "number")]
    pub besoin_tx: i64,
    pub besoin_quantite: f64,
    pub effet: f64,
    pub effet_suivant: f64,
    /// Les colons qui ont donné pour le niveau en cours.
    pub contributeurs: u32,
    /// Un projet (D828) : il revient à chaque financement, et agit encore tant de secondes réelles.
    pub projet: bool,
    #[ts(optional, type = "number")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actif_reste_s: Option<i64>,
    /// D1427 : un projet de région financé : ses travaux durent encore tant de secondes réelles.
    #[ts(optional, type = "number")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub travaux_reste_s: Option<i64>,
    /// D936 : un chantier par région : la région (`capitale` ou l'identifiant de sa Métropole) ; `id` est alors
    /// `{chantier}@{région}`.
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
}

/// Les chantiers planétaires de la planète du joueur et son civisme (D651).
#[derive(Serialize, TS)]
#[ts(export)]
pub struct Chantiers {
    #[ts(type = "number")]
    pub civisme: i64,
    /// Le rang du joueur sur sa planète au civisme (0 : pas encore classé).
    pub rang: u32,
    pub chantiers: Vec<ChantierVue>,
}

/// `GET /api/chantiers` — les chantiers de la planète, leur avancement, le civisme du joueur (D651).
pub async fn chantiers(State(etat): State<Etat>, connecte: Connecte) -> Resultat<Json<Chantiers>> {
    let d = moteur::donnees::donnees();
    let mut connexion = etat.base.acquire().await?;
    let moi: Option<(Uuid, String, i64, i16, i64)> = sqlx::query_as(
        "select id, planete, decalage_s, vitesse, vitesse_depuis from bases where compte_id = $1",
    )
    .bind(connecte.compte_id)
    .fetch_optional(&mut *connexion)
    .await?;
    let (base_id, planete, decalage_s, vitesse, vitesse_depuis) =
        moi.ok_or(ErreurApi::Introuvable)?;
    let horloge = Horloge {
        decalage_s,
        vitesse,
        vitesse_depuis,
    };
    let instant = horloge.heure(maintenant_ms());
    let avancement = avancement_chantiers(&mut connexion, &planete, false).await?;
    let civisme: i64 = sqlx::query_scalar(
        "select coalesce(sum(points), 0)::bigint from chantier_dons where planete = $1 and base_id = $2",
    )
    .bind(&planete)
    .bind(base_id)
    .fetch_one(&mut *connexion)
    .await?;
    let devant: i64 = sqlx::query_scalar(
        "select count(*) from (select base_id from chantier_dons where planete = $1 \
         group by base_id having sum(points) > $2) d",
    )
    .bind(&planete)
    .bind(civisme)
    .fetch_one(&mut *connexion)
    .await?;
    let mut vues = Vec::new();
    // D936 : un chantier par région se montre une fois par région de la planète.
    let ici = moteur::donnees::donnees_de(&planete);
    let cartes = d.chantiers.chantiers.iter().flat_map(|fiche| {
        let liste: Vec<(String, Option<String>)> = if fiche.par_region {
            fiche
                .regions(ici)
                .into_iter()
                .map(|r| (moteur::regions::cle(&fiche.id, &r), Some(r)))
                .collect()
        } else {
            vec![(fiche.id.clone(), None)]
        };
        liste
            .into_iter()
            .map(move |(cle, region)| (fiche, cle, region))
    });
    // D1138 : une région par Superviseur, soit plus de 200 cartes : les contributeurs en une seule requête.
    let comptes: Vec<(String, i32, i64)> = sqlx::query_as(
        "select chantier, niveau, count(distinct base_id) from chantier_dons where planete = $1 \
         group by chantier, niveau",
    )
    .bind(&planete)
    .fetch_all(&mut *connexion)
    .await?;
    let comptes: std::collections::HashMap<(String, i32), i64> =
        comptes.into_iter().map(|(c, n, k)| ((c, n), k)).collect();
    for (fiche, cle, region) in cartes {
        let a = avancement.get(&cle).copied().unwrap_or_default();
        let besoin = fiche.besoin(a.niveau);
        let contributeurs = comptes
            .get(&(cle.clone(), i32::try_from(a.niveau).unwrap_or(i32::MAX)))
            .copied()
            .unwrap_or(0);
        let niveau_max = u32::try_from(fiche.niveaux.len()).unwrap_or(u32::MAX);
        vues.push(ChantierVue {
            id: cle,
            region,
            objet: fiche.objet.clone(),
            niveau: a.niveau,
            niveau_max,
            tx: a.tx,
            quantite: a.quantite,
            besoin_tx: besoin.map_or(0, |b| b.tx),
            besoin_quantite: besoin.map_or(0.0, |b| b.quantite),
            effet: fiche.effet(a.niveau),
            effet_suivant: fiche.effet((a.niveau + 1).min(niveau_max)),
            contributeurs: u32::try_from(contributeurs).unwrap_or(u32::MAX),
            projet: fiche.projet_s.is_some(),
            travaux_reste_s: a
                .travaux_fin
                .map(|fin| (fin - maintenant_ms().div_euclid(1000)).max(1)),
            actif_reste_s: a
                .actif_jusqu_a
                .filter(|&fin| fin > instant)
                .map(|fin| (fin - instant) / i64::from(horloge.vitesse().max(1))),
        });
    }
    Ok(Json(Chantiers {
        civisme,
        rang: if civisme > 0 {
            u32::try_from(devant + 1).unwrap_or(u32::MAX)
        } else {
            0
        },
        chantiers: vues,
    }))
}
