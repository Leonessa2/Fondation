//! Le panneau admin des serveurs d'essai (D830, Preda, 08/12 : « un panneau admin pour déclencher les events
//! et autres, afin qu'on puisse les tester à notre guise »). Réservé aux comptes qui règlent le temps (D556),
//! jamais en production : ailleurs, ces adresses répondent « introuvable ».
//!
//! Les événements du jeu sont tirés au sort d'après l'heure (D615) : le panneau dit quand vient le prochain de
//! chaque sorte et y fait sauter l'horloge de la base. Ce qui se passe sur toute la planète (sabotages, vers
//! surgis, projet de la Capitale, nouvelles de PNN) s'écrit directement en base.

use axum::extract::State;
use axum::Json;
use moteur::donnees::donnees_de;
use moteur::superviseurs::EtatSuperviseur;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::{
    changer_badges, enregistrer, lire_etat, maintenant_ms, temps_reglable, Horloge, ReponseBase,
};
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Ce que montre le panneau.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct PanneauAdmin {
    pub planete: String,
    /// L'heure du jeu de la base, et l'heure réelle (secondes).
    #[ts(type = "number")]
    pub maintenant: i64,
    #[ts(type = "number")]
    pub reel: i64,
    pub prochains: Vec<moteur::essai::Prochain>,
    /// Les structures d'État de la planète (D829) et leur état, par rang.
    pub structures: Vec<String>,
    pub etats: Vec<EtatSuperviseur>,
    /// Le projet de la Capitale contre les vers (D828) agit jusqu'à cette heure du jeu.
    #[ts(optional, type = "number")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub projet_vers: Option<i64>,
    /// D893 : les barrages de la planète (D1004 : 3) et ceux endommagés en ce moment.
    pub barrages: u8,
    pub ruptures: Vec<moteur::marees::Rupture>,
    /// D897 : les Couveuses des couvées de la planète (leur production), pour la page de la couvée.
    pub couveuses: Vec<crate::hordes::Couveuse>,
    /// D897 : les camps de marché noir installés ou à venir (30 jours), découverts ou non, pour leur page.
    pub camps: Vec<moteur::marche_noir::CampNoir>,
    /// D1346 : la prise en main de tous les comptes du serveur, étape par étape.
    pub tuto: Vec<EtapeTuto>,
    /// D1444 : les messages du tchat signalés par des joueurs, pas encore classés.
    pub signalements: Vec<crate::colons::Signalement>,
    /// D1740 : les colons du serveur et leurs badges, pour en donner.
    pub colons: Vec<crate::colons::ColonBadges>,
}

/// D1346 : une étape de la prise en main, mesurée sur tous les comptes du serveur.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct EtapeTuto {
    pub etape: i16,
    /// Les comptes qui l'ont atteinte.
    #[ts(type = "number")]
    pub comptes: i64,
    /// Dont ceux qui l'ont atteinte par « Passer la prise en main ».
    #[ts(type = "number")]
    pub sautes: i64,
    /// Les comptes dont c'est la dernière étape atteinte (ceux qui sont arrêtés là, ou y sont encore).
    #[ts(type = "number")]
    pub arretes: i64,
    /// Le temps réel médian depuis l'étape précédente du même compte, en secondes.
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mediane_s: Option<f64>,
}

/// D1346 : l'entonnoir de la prise en main (voir la table `etapes_tuto`).
async fn entonnoir(connexion: &mut sqlx::PgConnection) -> Resultat<Vec<EtapeTuto>> {
    let lignes: Vec<(i16, i64, i64, i64, Option<f64>)> = sqlx::query_as(
        "with t as ( \
             select etape, saute, \
                    extract(epoch from atteinte_le - lag(atteinte_le) \
                        over (partition by compte_id order by atteinte_le, etape))::float8 as duree, \
                    etape = max(etape) over (partition by compte_id) as derniere \
             from etapes_tuto) \
         select etape, count(*), count(*) filter (where saute), count(*) filter (where derniere), \
                percentile_cont(0.5) within group (order by duree) \
         from t group by etape order by etape",
    )
    .fetch_all(&mut *connexion)
    .await?;
    Ok(lignes
        .into_iter()
        .map(|(etape, comptes, sautes, arretes, mediane_s)| EtapeTuto {
            etape,
            comptes,
            sautes,
            arretes,
            mediane_s,
        })
        .collect())
}

/// Une commande du panneau.
#[derive(Deserialize, TS)]
#[ts(export)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DemandeAdmin {
    /// Avancer l'horloge de la base jusqu'à cette heure du jeu (jamais en arrière, 31 jours au plus).
    Sauter {
        #[ts(type = "number")]
        jusqu_a: i64,
    },
    /// Ôter tant de points d'état à une structure d'État de ma planète (100 : hors service).
    Saboter { rang: usize, degats: f64 },
    /// Effacer tous les sabotages de ma planète.
    Reparer,
    /// Un ver des sables surgit tout près de ma base (alerte de présence, D828).
    Ver,
    /// Le projet contre les vers agit 6 h, ou s'arrête.
    ProjetVers { actif: bool },
    /// Une nouvelle de PNN sur ma planète : « raid » ou « sabotage ».
    Pnn { genre: String },
    /// Des TX et des objets dans l'Entrepôt.
    Donner {
        #[ts(type = "number")]
        tx: i64,
        #[ts(optional)]
        objet: Option<String>,
        quantite: f64,
    },
    /// D893 (D1000) : un barrage de ma planète (1 à 3) est endommagé jusqu'à la fin de la saison.
    RompreBarrage { barrage: u8 },
    /// D893 : tous les barrages de ma planète sont réparés.
    ReparerBarrages,
    /// D847 : un bastion de ma planète tombe (infecté) ; les structures qu'il garde sont menacées.
    TomberBastion { rang: usize },
    /// D847 : les structures menacées sont prises tout de suite, sans attendre le délai.
    HaterPrises,
    /// D847 : l'Essaim colonise toute ma planète : tous les bastions infectés, toutes les structures prises, partie
    /// perdue (et invasion des autres planètes).
    PerdrePlanete,
    /// D847 : ma planète redevient jouable (bastions neufs, structures rendues, invasions retirées).
    RendrePlanete,
    /// D924 : lever les délais de réglage de ma base (nappe, part d'eau, source des lignes, charge de la Centrale).
    LeverDelais,
    /// D1651 : le chantier de cet étage du sous-sol commence tout de suite, sans rien payer.
    LancerEtage { m: u32 },
    /// D1117 : ma base change de ligue tout de suite (aucune : elle n'en a plus).
    ChangerLigue {
        #[ts(optional)]
        ligue: Option<moteur::types::Ligue>,
    },
    /// D867 : la base de données à neuf : tout l'état du monde et toutes les bases ; avec `comptes`, les comptes
    /// aussi (il faut se réinscrire). Chaque base renaît à la connexion de son colon.
    RemettreAZero { comptes: bool },
    /// D1444 : un message signalé est lu : il quitte la liste.
    ClasserSignalement {
        #[ts(type = "number")]
        message: i64,
    },
    /// D1740 : donner un badge à un colon, par son pseudo. `niveau` : 1 bronze, 2 argent, 3 or, pour un badge à paliers.
    DonnerBadge {
        colon: String,
        badge: String,
        #[serde(default)]
        niveau: u8,
    },
    /// D1740 : reprendre un badge à un colon (un badge automatique revient si le colon le mérite encore).
    RetirerBadge { colon: String, badge: String },
}

/// La base du compte, si le panneau lui est ouvert.
async fn ma_base(
    etat: &Etat,
    connecte: &Connecte,
    connexion: &mut sqlx::PgConnection,
) -> Resultat<(Uuid, String, String, Horloge)> {
    if !temps_reglable(etat, connecte) {
        return Err(ErreurApi::Introuvable);
    }
    let ligne: Option<(Uuid, String, String, i64, i16, i64)> = sqlx::query_as(
        "select id, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
         from bases where compte_id = $1 for update",
    )
    .bind(connecte.compte_id)
    .fetch_optional(&mut *connexion)
    .await?;
    let (id, planete, texte, decalage_s, vitesse, vitesse_depuis) =
        ligne.ok_or(ErreurApi::Introuvable)?;
    Ok((
        id,
        planete,
        texte,
        Horloge {
            decalage_s,
            vitesse,
            vitesse_depuis,
        },
    ))
}

/// `GET /api/admin` — le panneau : les prochains événements, les structures d'État, le projet contre les vers.
pub async fn panneau(State(etat): State<Etat>, connecte: Connecte) -> Resultat<Json<PanneauAdmin>> {
    let mut transaction = etat.base.begin().await?;
    let (_, planete, texte, horloge) = ma_base(&etat, &connecte, &mut transaction).await?;
    let reel_ms = maintenant_ms();
    let maintenant = horloge.heure(reel_ms);
    let base = lire_etat(&texte)?;
    let ici = donnees_de(&planete);
    let projet_vers: Option<Option<i64>> =
        sqlx::query_scalar("select actif_jusqu_a from chantiers where planete = $1 and id = $2")
            .bind(&planete)
            .bind(moteur::chantiers::REPOUSSER_VERS)
            .fetch_optional(&mut *transaction)
            .await?;
    let panneau = PanneauAdmin {
        prochains: moteur::essai::prochains(ici, &base, maintenant),
        structures: moteur::superviseurs::structures(ici)
            .into_iter()
            .map(|(id, _)| id)
            .collect(),
        etats: crate::superviseurs::etats(&mut transaction, &planete, reel_ms.div_euclid(1000))
            .await?,
        projet_vers: projet_vers.flatten().filter(|&fin| fin > maintenant),
        barrages: moteur::trajets::barrages(ici.rang_planete()),
        ruptures: crate::superviseurs::ruptures(&mut transaction, &planete)
            .await?
            .into_iter()
            .filter(|r| r.debut <= maintenant && maintenant < r.fin)
            .collect(),
        couveuses: crate::hordes::couveuses(&mut transaction, &planete, &base.bastions, maintenant)
            .await?,
        camps: moteur::marche_noir::entre(ici, maintenant, maintenant + 30 * 86_400),
        tuto: entonnoir(&mut transaction).await?,
        signalements: crate::colons::ouverts(&mut transaction).await?,
        colons: crate::colons::avec_badges(&mut transaction).await?,
        planete,
        maintenant,
        reel: reel_ms.div_euclid(1000),
    };
    transaction.commit().await?;
    Ok(Json(panneau))
}

/// `POST /api/admin` — une commande du panneau ; rend la base.
pub async fn commander(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeAdmin>,
) -> Resultat<Json<ReponseBase>> {
    let mut transaction = etat.base.begin().await?;
    let (id, planete, texte, horloge) = ma_base(&etat, &connecte, &mut transaction).await?;
    let reel_ms = maintenant_ms();
    let reel = reel_ms.div_euclid(1000);
    let maintenant = horloge.heure(reel_ms);
    let ici = donnees_de(&planete);
    match demande {
        DemandeAdmin::Sauter { jusqu_a } => {
            if jusqu_a <= maintenant || jusqu_a > maintenant + 31 * 86_400 {
                return Err(ErreurApi::Invalide("jusqu_a"));
            }
            sqlx::query("update bases set decalage_s = $2, vitesse_depuis = $3 where id = $1")
                .bind(id)
                .bind(jusqu_a - reel)
                .bind(reel)
                .execute(&mut *transaction)
                .await?;
        }
        DemandeAdmin::Saboter { rang, degats } => {
            if rang >= moteur::superviseurs::structures(ici).len()
                || !(degats > 0.0 && degats <= 100.0)
            {
                return Err(ErreurApi::Invalide("rang"));
            }
            sqlx::query(
                "insert into sabotages (attaquant, flotte, planete, superviseur, arrivee, arrivee_le, \
                 degats, resolu) values ($1, 0, $2, $3, $4, now() - interval '1 second', $5, true)",
            )
            .bind(id)
            .bind(&planete)
            .bind(i32::try_from(rang).unwrap_or(0))
            .bind(maintenant)
            .bind(degats)
            .execute(&mut *transaction)
            .await?;
        }
        DemandeAdmin::Reparer => {
            sqlx::query("delete from sabotages where planete = $1")
                .bind(&planete)
                .execute(&mut *transaction)
                .await?;
            // D1160 : leurs soins avec.
            sqlx::query("delete from soins_structures where planete = $1")
                .bind(&planete)
                .execute(&mut *transaction)
                .await?;
        }
        DemandeAdmin::Ver => {
            let p = lire_etat(&texte)?.position(ici);
            let ecart = ici.dangers.ver.as_ref().map_or(300.0, |r| r.flair_u);
            sqlx::query(
                "insert into vers_surgis (planete, ver, base_id, x, y, surgit_le) \
                 values ($1, 'essai-admin', $2, $3, $4, now())",
            )
            .bind(&planete)
            .bind(id)
            .bind(p[0] + ecart)
            .bind(p[1])
            .execute(&mut *transaction)
            .await?;
        }
        DemandeAdmin::ProjetVers { actif } => {
            let duree = moteur::donnees::donnees()
                .chantiers
                .chantiers
                .iter()
                .find(|c| c.id == moteur::chantiers::REPOUSSER_VERS)
                .and_then(|c| c.projet_s)
                .unwrap_or(21_600);
            let fin = actif.then_some(maintenant + duree);
            sqlx::query(
                "insert into chantiers (planete, id, niveau, tx, quantite, actif_jusqu_a) \
                 values ($1, $2, 0, 0, 0, $3) \
                 on conflict (planete, id) do update set actif_jusqu_a = excluded.actif_jusqu_a",
            )
            .bind(&planete)
            .bind(moteur::chantiers::REPOUSSER_VERS)
            .bind(fin)
            .execute(&mut *transaction)
            .await?;
        }
        DemandeAdmin::Pnn { genre } => {
            let sabotage = genre == "sabotage";
            if !sabotage && genre != "raid" {
                return Err(ErreurApi::Invalide("genre"));
            }
            let origine = moteur::donnees::PLANETES_OUVERTES
                .iter()
                .find(|p| **p != planete)
                .copied()
                .unwrap_or("teide");
            crate::superviseurs::annoncer(
                &mut transaction,
                &crate::superviseurs::Nouvelle {
                    planete: &planete,
                    genre: if sabotage { "sabotage" } else { "raid" },
                    pillard: "Pillard d'essai",
                    origine,
                    superviseur: sabotage.then_some(0),
                    cible: (!sabotage).then_some(connecte.pseudo.as_str()),
                    defenseur: None,
                    dans_s: 0.0,
                },
            )
            .await?;
        }
        DemandeAdmin::Donner {
            tx,
            objet,
            quantite,
        } => {
            let mut base = lire_etat(&texte)?;
            if !(0..=100_000_000).contains(&tx) {
                return Err(ErreurApi::Invalide("tx"));
            }
            base.tx += tx;
            let quand = base.calcule_le;
            moteur::transactions::relever(&mut base, quand, "don_equipe", None);
            if let Some(objet) = objet.filter(|o| !o.is_empty()) {
                if ici.objet(&objet).is_none()
                    || !quantite.is_finite()
                    || !(0.0..=1_000_000.0).contains(&quantite)
                {
                    return Err(ErreurApi::Invalide("objet"));
                }
                base.ajouter(&objet, quantite);
            }
            enregistrer(&mut transaction, id, &base).await?;
        }
        DemandeAdmin::RompreBarrage { barrage } => {
            if barrage == 0 || barrage > moteur::trajets::barrages(ici.rang_planete()) {
                return Err(ErreurApi::Invalide("barrage"));
            }
            sqlx::query(
                "insert into barrages_rompus (planete, barrage, debut, fin) values ($1, $2, $3, $4) \
                 on conflict do nothing",
            )
            .bind(&planete)
            .bind(i16::from(barrage))
            .bind(maintenant)
            .bind(moteur::saisons::fin_saison(maintenant))
            .execute(&mut *transaction)
            .await?;
        }
        DemandeAdmin::ReparerBarrages => {
            sqlx::query("delete from barrages_rompus where planete = $1")
                .bind(&planete)
                .execute(&mut *transaction)
                .await?;
        }
        DemandeAdmin::TomberBastion { rang } => {
            if rang >= ici.carte.bastions.len() {
                return Err(ErreurApi::Invalide("rang"));
            }
            tomber_bastions(&mut transaction, &planete, Some(rang), maintenant).await?;
        }
        DemandeAdmin::HaterPrises => {
            sqlx::query(
                "update structures_essaim set menacee_depuis = menacee_depuis - $2                  where planete = $1 and prise_le is null and menacee_depuis is not null",
            )
            .bind(&planete)
            .bind(ici.front.essaims.prise_s)
            .execute(&mut *transaction)
            .await?;
        }
        DemandeAdmin::PerdrePlanete => {
            tomber_bastions(&mut transaction, &planete, None, maintenant).await?;
            for (structure, _) in moteur::superviseurs::structures(ici) {
                sqlx::query(
                    "insert into structures_essaim (planete, structure, menacee_depuis, prise_le) \n                     values ($1, $2, $3, $3) on conflict (planete, structure) \n                     do update set menacee_depuis = excluded.menacee_depuis, prise_le = excluded.prise_le",
                )
                .bind(&planete)
                .bind(structure)
                .bind(maintenant)
                .execute(&mut *transaction)
                .await?;
            }
            crate::essaims::perdre(&mut transaction, &planete, maintenant).await?;
        }
        DemandeAdmin::RendrePlanete => {
            crate::essaims::rendre(&mut transaction, &planete).await?;
        }
        DemandeAdmin::LeverDelais => {
            let mut base = lire_etat(&texte)?;
            moteur::essai::lever_delais(&mut base);
            enregistrer(&mut transaction, id, &base).await?;
        }
        DemandeAdmin::LancerEtage { m } => {
            let mut base = lire_etat(&texte)?;
            moteur::excavation::essayer(ici, &mut base, m, maintenant);
            enregistrer(&mut transaction, id, &base).await?;
        }
        DemandeAdmin::ChangerLigue { ligue } => {
            let mut base = lire_etat(&texte)?;
            moteur::essai::changer_ligue(ici, &mut base, ligue, maintenant);
            enregistrer(&mut transaction, id, &base).await?;
        }
        DemandeAdmin::ClasserSignalement { message } => {
            crate::colons::classer(&mut transaction, message).await?;
        }
        DemandeAdmin::DonnerBadge {
            colon,
            badge,
            niveau,
        } => {
            let destinataire = base_de(&mut transaction, &colon).await?;
            let donne = changer_badges(&mut transaction, destinataire, |base, instant| {
                moteur::capitale::accorder_niveau(ici, base, &badge, niveau, instant)
            })
            .await?;
            if !donne {
                return Err(ErreurApi::Invalide("badge"));
            }
            tracing::info!("panneau d'essai : badge {badge} donné à {colon}");
        }
        DemandeAdmin::RetirerBadge { colon, badge } => {
            let destinataire = base_de(&mut transaction, &colon).await?;
            let repris = changer_badges(&mut transaction, destinataire, |base, _| {
                moteur::capitale::retirer(base, &badge)
            })
            .await?;
            if !repris {
                return Err(ErreurApi::Invalide("badge"));
            }
            tracing::info!("panneau d'essai : badge {badge} repris à {colon}");
        }
        DemandeAdmin::RemettreAZero { comptes } => {
            let n = crate::remise::remettre(&mut transaction, comptes).await?;
            transaction.commit().await?;
            tracing::warn!(
                "panneau d'essai : base de données remise à zéro ({n} tables, comptes : {comptes})"
            );
            if comptes {
                return Err(ErreurApi::NonConnecte("non_connecte"));
            }
            return crate::bases::lire(State(etat), connecte).await;
        }
    }
    transaction.commit().await?;
    crate::bases::lire(
        State(etat),
        Connecte {
            compte_id: connecte.compte_id,
            pseudo: connecte.pseudo,
            email: connecte.email,
        },
    )
    .await
}

/// D1740 : la base d'un colon, par son pseudo.
async fn base_de(connexion: &mut sqlx::PgConnection, colon: &str) -> Resultat<Uuid> {
    sqlx::query_scalar(
        "select b.id from bases b join comptes c on c.id = b.compte_id where lower(c.pseudo) = lower($1)",
    )
    .bind(colon)
    .fetch_optional(&mut *connexion)
    .await?
    .ok_or(ErreurApi::Invalide("colon"))
}

/// D847 : un bastion (ou tous) tombe, infecté, son dépôt perdu. Les bastions inconnus du serveur naissent au passage
/// suivant : on ne touche qu'à ceux qu'il tient déjà.
async fn tomber_bastions(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    rang: Option<usize>,
    instant: i64,
) -> Resultat<()> {
    sqlx::query(
        "update bastions set etat_pct = 0, munitions_kg = 0, carburant_kg = 0, plaques = 0, tourelles = 0, tombe_le = $3,          nettoye_le = null, maj_le = greatest(maj_le, $3) where planete = $1 and ($2::integer is null or bastion = $2)",
    )
    .bind(planete)
    .bind(rang.and_then(|r| i32::try_from(r).ok()))
    .bind(instant)
    .execute(&mut *connexion)
    .await?;
    Ok(())
}
