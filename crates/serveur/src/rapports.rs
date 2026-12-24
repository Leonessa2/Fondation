//! D1177 : les rapports de chaque camp d'une planète (`moteur::rapports`), remplis d'après la base de données.
//! `GET /api/rapports/{planete}?camp=esprit|gouvernement&format=texte|json`. L'adresse est réservée : la clé
//! `RAPPORTS_CLE` du serveur dans l'en-tête `x-cle-rapports` (pour un stratège qui tourne à côté du jeu), ou, hors
//! production, un compte d'essai (`COMPTES_TEMPS`). Sans clé ni compte d'essai, elle n'existe pas. Rien n'y est écrit :
//! c'est une photographie de ce que la base sait, sans nom ni texte de joueur.

use std::collections::{BTreeMap, BTreeSet};

use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap};
use axum::response::{IntoResponse, Response};
use axum::Json;
use moteur::donnees::{donnees_de, Point};
use moteur::front::{EtatBastion, GenreBastion};
use moteur::rapports::{
    pour_esprit, tranche, vue_par_superviseurs, BastionEsprit, BastionGouvernement, Bilan24h,
    Contexte, CouveeVue, HordeVue, RapportEsprit, RapportGouvernement, StructureVue, ZoneColons,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::bases::{lire_etat, maintenant_ms, temps_reglable};
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Une journée, en secondes.
const JOUR_S: i64 = 86_400;

#[derive(Deserialize)]
pub struct Demande {
    /// `esprit` ou `gouvernement` (par défaut).
    pub camp: Option<String>,
    /// `texte` : le rapport rédigé ; sinon du JSON.
    pub format: Option<String>,
}

/// L'accès : la clé des rapports, ou un compte d'essai hors production.
pub(crate) async fn autorise(etat: &Etat, en_tetes: &HeaderMap) -> Resultat<()> {
    if let Some(cle) = etat.config.rapports_cle.as_deref() {
        let donnee = en_tetes
            .get("x-cle-rapports")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        // Comparaison sans court-circuit : le temps de réponse ne dit rien de la clé.
        let egale = cle.len() == donnee.len()
            && cle
                .bytes()
                .zip(donnee.bytes())
                .fold(0u8, |acc, (a, b)| acc | (a ^ b))
                == 0;
        if egale {
            return Ok(());
        }
    }
    match crate::comptes::chercher_connecte(etat, en_tetes).await? {
        Some(c) if temps_reglable(etat, &c) => Ok(()),
        _ => Err(ErreurApi::Introuvable),
    }
}

/// D1405 : l'accès au camp du Gouvernement d'une planète : celui des rapports, ou un compte qui mène ce Gouvernement
/// (`COMPTES_GOUVERNEMENT`, valable en production). Jamais le camp de l'Esprit.
pub(crate) async fn autorise_gouvernement(
    etat: &Etat,
    en_tetes: &HeaderMap,
    planete: &str,
) -> Resultat<()> {
    if autorise(etat, en_tetes).await.is_ok() {
        return Ok(());
    }
    match crate::comptes::chercher_connecte(etat, en_tetes).await? {
        Some(c)
            if etat
                .config
                .planetes_gouvernees(&c.email)
                .iter()
                .any(|p| p == planete) =>
        {
            Ok(())
        }
        _ => Err(ErreurApi::Introuvable),
    }
}

/// `GET /api/rapports/{planete}` — le rapport d'un camp.
pub async fn rapport(
    State(etat): State<Etat>,
    en_tetes: HeaderMap,
    Path(planete): Path<String>,
    Query(demande): Query<Demande>,
) -> Resultat<Response> {
    // D1405 : le rapport du Gouvernement s'ouvre aussi aux comptes qui le mènent ; celui de l'Esprit, non.
    if demande.camp.as_deref() == Some("esprit") {
        autorise(&etat, &en_tetes).await?;
    } else {
        autorise_gouvernement(&etat, &en_tetes, &planete).await?;
    }
    if !etat
        .limites
        .autoriser("rapports", 120, std::time::Duration::from_secs(60))
    {
        return Err(ErreurApi::TropDeDemandes);
    }
    if !moteur::donnees::PLANETES_OUVERTES.contains(&planete.as_str()) {
        return Err(ErreurApi::Introuvable);
    }
    let mut connexion = etat.base.acquire().await?;
    let instant = maintenant_ms().div_euclid(1000);
    let faits = Faits::lire(&mut connexion, &planete, instant).await?;
    let texte = demande.format.as_deref() == Some("texte");
    Ok(match demande.camp.as_deref() {
        Some("esprit") => {
            let r = faits.esprit();
            if texte {
                texte_brut(moteur::rapports::texte_esprit(&r))
            } else {
                Json(r).into_response()
            }
        }
        _ => {
            let r = faits.gouvernement();
            if texte {
                texte_brut(moteur::rapports::texte_gouvernement(&r))
            } else {
                Json(r).into_response()
            }
        }
    })
}

/// `GET /api/rapports` — D1184 : la vue d'ensemble des planètes ouvertes, une ligne chacune, vue par un camp
/// (`camp=esprit|gouvernement`) ; `format=texte` ou JSON (les lignes).
pub async fn ensemble(
    State(etat): State<Etat>,
    en_tetes: HeaderMap,
    Query(demande): Query<Demande>,
) -> Resultat<Response> {
    autorise(&etat, &en_tetes).await?;
    if !etat
        .limites
        .autoriser("rapports", 120, std::time::Duration::from_secs(60))
    {
        return Err(ErreurApi::TropDeDemandes);
    }
    let mut connexion = etat.base.acquire().await?;
    let instant = maintenant_ms().div_euclid(1000);
    let esprit = demande.camp.as_deref() == Some("esprit");
    let mut lignes = Vec::new();
    for planete in moteur::donnees::PLANETES_OUVERTES {
        let faits = Faits::lire(&mut connexion, planete, instant).await?;
        lignes.push(if esprit {
            moteur::rapports::resume_esprit(&faits.esprit())
        } else {
            moteur::rapports::resume_gouvernement(&faits.gouvernement())
        });
    }
    Ok(if demande.format.as_deref() == Some("texte") {
        let titre = if esprit {
            "L'ESPRIT DE L'ESSAIM : LES PLANÈTES"
        } else {
            "LES GOUVERNEMENTS : LES PLANÈTES"
        };
        texte_brut(format!("{titre}\n- {}\n", lignes.join("\n- ")))
    } else {
        Json(lignes).into_response()
    })
}

fn texte_brut(t: String) -> Response {
    ([(header::CONTENT_TYPE, "text/plain; charset=utf-8")], t).into_response()
}

/// Ce que la base sait d'une planète, lu une fois pour les deux rapports.
struct Faits {
    contexte: Contexte,
    bastions: Vec<BastionGouvernement>,
    structures: Vec<StructureVue>,
    /// Les Superviseurs (point, en service).
    superviseurs: Vec<(Point, bool)>,
    couvees: Vec<CouveeVue>,
    hordes: Vec<HordeVue>,
    tresor_tx: i64,
    capitale: BTreeMap<String, f64>,
    trains: u32,
    envois_en_route: u32,
    zones: Vec<ZoneColons>,
    bilan: Bilan24h,
    ordres_esprit: Option<moteur::ordres::OrdresEsprit>,
    ordres_gouvernement: Option<moteur::ordres::OrdresGouvernement>,
    lois: moteur::parlement::Lois,
    flotte: Vec<moteur::rapports::TrainEtatVu>,
    gerees: Vec<moteur::rapports::GestionVue>,
}

fn nom_serde<T: serde::Serialize>(v: &T) -> String {
    serde_json::to_value(v)
        .ok()
        .and_then(|x| x.as_str().map(str::to_string))
        .unwrap_or_default()
}

impl Faits {
    async fn lire(c: &mut sqlx::PgConnection, planete: &str, instant: i64) -> Resultat<Faits> {
        let d = donnees_de(planete);
        let contexte = Contexte {
            planete: planete.to_string(),
            instant,
            saison: nom_serde(&moteur::saisons::saison(instant)),
            maree: nom_serde(&moteur::marees::maree(instant)),
        };

        // Les livraisons des colons au front sur 24 h : par bastion, et qui a livré.
        type Livraison = (i32, Option<Uuid>, f64);
        let livraisons: Vec<Livraison> = sqlx::query_as(
            "select bastion, compte_id, munitions_kg + carburant_kg + plaques from bastion_livraisons \
             where planete = $1 and cree_le > now() - interval '24 hours'",
        )
        .bind(planete)
        .fetch_all(&mut *c)
        .await?;

        // Les bastions, tels que la base les a écrits au dernier passage d'un colon.
        let niveaux = crate::front::niveaux_chantiers(&mut *c, planete).await?;
        let regles = moteur::batiments_etat::regles_front(d, &niveaux);
        type LigneBastion = (
            i32,
            f64,
            f64,
            f64,
            f64,
            i64,
            Option<i64>,
            Option<i64>,
            Option<f64>,
            String,
            Option<i32>,
            f64,
        );
        let lignes: Vec<LigneBastion> = sqlx::query_as(
            "select bastion, munitions_kg, carburant_kg, plaques, etat_pct, maj_le, tombe_le, nettoye_le, tourelles, \
             gestion::text, robots, escouades_perdues from bastions where planete = $1 order by bastion",
        )
        .bind(planete)
        .fetch_all(&mut *c)
        .await?;
        let mut etats: BTreeMap<usize, EtatBastion> = BTreeMap::new();
        // D1406 : qui tient quoi à la main, et depuis quand il n'a rien fait.
        let abandon_h = d.front.gestion_abandon_h;
        let mut gerees: Vec<moteur::rapports::GestionVue> = Vec::new();
        let mut tenue = |id: String, gerant: &Option<String>, gere_le: Option<i64>| {
            if let (Some(g), Some(t)) = (gerant, gere_le) {
                let sans = (instant - t).max(0) as f64 / 3600.0;
                if sans < abandon_h {
                    gerees.push(moteur::rapports::GestionVue {
                        id,
                        gerant: g.clone(),
                        sans_geste_h: sans,
                        reprise_h: abandon_h - sans,
                    });
                }
            }
        };
        for (rang, m, carb, p, pct, maj, tombe, nettoye, tourelles, gestion, robots, perdues) in
            lignes
        {
            let Ok(rang) = usize::try_from(rang) else {
                continue;
            };
            let gestion: moteur::front::GestionBastion =
                serde_json::from_str(&gestion).unwrap_or_default();
            tenue(format!("bastion:{rang}"), &gestion.gerant, gestion.gere_le);
            let mut b = EtatBastion::neuf(regles.bastion(rang), maj);
            b.munitions_kg = m;
            b.carburant_kg = carb;
            b.plaques = p;
            b.etat_pct = pct;
            b.tombe_le = tombe;
            b.nettoye_le = nettoye;
            b.tourelles = tourelles.unwrap_or(b.tourelles);
            b.robots = robots.and_then(|n| u32::try_from(n).ok());
            b.escouades_perdues = perdues;
            b.gestion = gestion;
            etats.insert(rang, b);
        }
        let bastions = d
            .carte
            .bastions
            .iter()
            .enumerate()
            .filter_map(|(rang, fiche)| {
                let b = etats.get(&rang)?;
                let a_moi: Vec<&Livraison> = livraisons
                    .iter()
                    .filter(|l| usize::try_from(l.0).ok() == Some(rang))
                    .collect();
                Some(BastionGouvernement {
                    rang,
                    nom: fiche.nom.clone(),
                    genre: match fiche.genre {
                        GenreBastion::Actif => "actif",
                        GenreBastion::Nid => "nid",
                        GenreBastion::Repli => "repli",
                    }
                    .to_string(),
                    en_service: moteur::front::en_service(d, &etats, rang),
                    etat_pct: b.etat_pct,
                    tombe: b.tombe_le.is_some(),
                    infecte: b.infecte(),
                    munitions_kg: b.munitions_kg,
                    carburant_kg: b.carburant_kg,
                    plaques: b.plaques,
                    tourelles: b.tourelles,
                    robots: b.robots(regles.bastion(rang)),
                    escouades: b.escouades_presentes(regles.bastion(rang)),
                    gestion: b.gestion.clone(),
                    a_sec_h: moteur::front::a_sec_dans_s(&regles, b)
                        .filter(|_| moteur::front::en_service(d, &etats, rang))
                        .map(|s| s as f64 / 3600.0),
                    livre_24h_kg: a_moi.iter().map(|l| l.2).sum::<f64>().max(0.0),
                    livreurs_24h: a_moi.iter().map(|l| l.1).collect::<BTreeSet<_>>().len() as u32,
                })
            })
            .collect();

        // Les structures d'État.
        let etats_structures = crate::superviseurs::etats(&mut *c, planete, instant).await?;
        let prises = crate::essaims::prises(&mut *c, planete).await?;
        let menacees: BTreeSet<String> = sqlx::query_scalar(
            "select structure from structures_essaim where planete = $1 and menacee_depuis is not null \
             and prise_le is null",
        )
        .bind(planete)
        .fetch_all(&mut *c)
        .await?
        .into_iter()
        .collect();
        type Sabotage = (Option<i32>, Option<i32>, Option<String>);
        let sabotages: Vec<Sabotage> = sqlx::query_as(
            "select superviseur, bastion, infrastructure from sabotages \
             where planete = $1 and resolu and degats > 0 and arrivee_le > now() - interval '24 hours'",
        )
        .bind(planete)
        .fetch_all(&mut *c)
        .await?;
        let liste = moteur::superviseurs::structures(d);
        let structures: Vec<StructureVue> = liste
            .iter()
            .zip(etats_structures.iter())
            .enumerate()
            .map(|(rang, ((id, _), e))| {
                let prise = prises.contains(id);
                StructureVue {
                    id: id.clone(),
                    etat_pct: e.pct,
                    tranche: tranche(e.pct, prise || e.hors_service()),
                    hors_service: e.hors_service(),
                    prise,
                    menacee: menacees.contains(id),
                    sabotages_24h: sabotages
                        .iter()
                        .filter(|s| {
                            s.1.is_none()
                                && s.2.is_none()
                                && s.0.and_then(|n| usize::try_from(n).ok()) == Some(rang)
                        })
                        .count() as u32,
                }
            })
            .collect();
        let superviseurs: Vec<(Point, bool)> = d
            .carte
            .superviseurs
            .iter()
            .enumerate()
            .map(|(rang, &p)| {
                let en_service = etats_structures
                    .get(rang)
                    .is_some_and(|e| !e.hors_service())
                    && !prises.contains(&moteur::superviseurs::cible(rang));
                (p, en_service)
            })
            .collect();

        // L'Essaim : ses couvées et ses hordes en marche.
        let couveuses = crate::hordes::couveuses(&mut *c, planete, &etats, instant).await?;
        type Lieu = (i32, String, Option<f64>, Option<f64>, f64, String);
        let lieux: Vec<Lieu> = sqlx::query_as(
            "select ruche, coalesce(essaim, ''), x, y, sante, gestion::text from couvees where planete = $1",
        )
        .bind(planete)
        .fetch_all(&mut *c)
        .await?;
        // D1322 : le grand nid, la couvée de l'Essaim de la planète la plus proche du centre du nid.
        let grand_nid = couveuses
            .iter()
            .filter(|cv| !cv.detruite)
            .filter_map(|cv| {
                let lieu = lieux
                    .iter()
                    .find(|l| usize::try_from(l.0).ok() == Some(cv.ruche))?;
                let point = lieu
                    .2
                    .zip(lieu.3)
                    .map(|(x, y)| [x, y])
                    .or_else(|| d.carte.ruches.get(cv.ruche).copied())?;
                lieu.1
                    .is_empty()
                    .then(|| (cv.ruche, moteur::trajets::distance(point, d.carte.nid)))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(r, _)| r);
        let couvees: Vec<CouveeVue> = couveuses
            .iter()
            .filter(|cv| !cv.detruite)
            .map(|cv| {
                let lieu = lieux
                    .iter()
                    .find(|l| usize::try_from(l.0).ok() == Some(cv.ruche));
                let point = lieu
                    .and_then(|l| l.2.zip(l.3).map(|(x, y)| [x, y]))
                    .or_else(|| d.carte.ruches.get(cv.ruche).copied())
                    .unwrap_or(d.carte.capitale);
                CouveeVue {
                    ruche: cv.ruche,
                    essaim: lieu.map(|l| l.1.clone()).unwrap_or_default(),
                    niveau: cv.niveau,
                    sante_pct: lieu.map_or(100.0, |l| l.4 * 100.0).clamp(0.0, 100.0),
                    point,
                    region: moteur::regions::de_point(d, point),
                    en_pause: cv.pause.is_some(),
                    prochaine_horde_h: match (cv.pause, cv.depuis) {
                        (None, Some(depuis)) => {
                            Some(((depuis + cv.plein_s - instant).max(0)) as f64 / 3600.0)
                        }
                        _ => None,
                    },
                    unites_pretes: cv.stock.as_ref().map_or(0.0, |s| s.unites.floor()),
                    taille_horde: cv.taille,
                    biomasse: cv.stock.as_ref().map_or(0.0, |s| s.biomasse.floor()),
                    larves: cv.stock.as_ref().map_or(0.0, |s| s.larves.floor()),
                    reines: cv.stock.as_ref().map_or(0, |s| {
                        s.reines
                            .unwrap_or_else(|| moteur::couvees::places_reines(d, cv.niveau))
                    }),
                    grand_nid: grand_nid == Some(cv.ruche),
                    reines_pretes: cv
                        .stock
                        .as_ref()
                        .map_or(0, |s| s.reserve_reines.floor().max(0.0) as usize),
                    // D1321 : sa garde tuée chez elle compte aussi.
                    pertes: cv
                        .stock
                        .as_ref()
                        .map_or(0.0, |s| (s.mortes + s.garde_mortes).floor()),
                    // D1302 : gérée, qui et ses choix.
                    gestion: lieu
                        .and_then(|l| {
                            serde_json::from_str::<moteur::gestion_structures::GestionCouvee>(&l.5)
                                .ok()
                        })
                        .filter(|g| g.manuel(d, instant))
                        .map(|g| g.resume()),
                }
            })
            .collect();
        let hordes: Vec<HordeVue> = couveuses
            .iter()
            .flat_map(|cv| {
                cv.hordes.iter().map(move |h| HordeVue {
                    ruche: cv.ruche,
                    cible: match (h.bastion, h.superviseur) {
                        (Some(b), _) => format!("bastion:{b}"),
                        (None, Some(s)) => moteur::superviseurs::cible(s),
                        // Jamais le nom d'une base de joueur.
                        _ => "colonie".to_string(),
                    },
                    unites: h.unites.iter().map(|(_, n)| n).sum(),
                    aerienne: h.aerienne,
                    arrivee_min: ((h.arrivee - instant).max(0)) as f64 / 60.0,
                })
            })
            .collect();

        // L'État : Trésor, Capitale, trains.
        let tresor_tx: i64 = sqlx::query_scalar("select tx from tresor where planete = $1")
            .bind(planete)
            .fetch_optional(&mut *c)
            .await?
            .unwrap_or(0);
        let capitale: BTreeMap<String, f64> = sqlx::query_as::<_, (String, f64)>(
            "select objet, quantite from etat_stocks where planete = $1 and lieu = $2 and quantite > 0.5",
        )
        .bind(planete)
        .bind(moteur::registre::CAPITALE)
        .fetch_all(&mut *c)
        .await?
        .into_iter()
        .collect();
        let reseau = crate::trains_etat::lire(&mut *c, planete, instant, false).await?;
        let trains = reseau.trains.len() as u32;
        for (id, g) in &reseau.gestions {
            tenue(id.clone(), &g.gerant, g.gere_le);
        }
        // D1406 : toute la flotte des trains d'État.
        let flotte = reseau
            .trains
            .iter()
            .map(|t| {
                let roule = t.trajet.as_ref().filter(|tr| tr.fin() > instant);
                // D1432 : tout ce que portent ses envois, additionné par objet.
                let a_bord = moteur::registre::train(t.id);
                let mut contenu: BTreeMap<String, f64> = BTreeMap::new();
                for (objet, q) in reseau
                    .envois
                    .iter()
                    .filter(|e| e.lieu == a_bord)
                    .flat_map(|e| &e.contenu)
                {
                    *contenu.entry(objet.clone()).or_default() += q;
                }
                moteur::rapports::TrainEtatVu {
                    id: t.id,
                    lieu: t.gare.clone(),
                    vers: roule.and_then(|tr| tr.etapes.last().cloned()),
                    arrivee_min: roule.map(|tr| (tr.fin() - instant) as f64 / 60.0),
                    vide: roule.is_some_and(|tr| tr.vide),
                    contenu,
                }
            })
            .collect();
        let envois_en_route = reseau
            .envois
            .iter()
            .filter(|e| e.bastion.is_some() && e.livre_le.is_none())
            .count() as u32;

        // Les colons, en agrégé par zone.
        type LigneBase = (Uuid, String, bool);
        let bases: Vec<LigneBase> = sqlx::query_as(
            "select compte_id, etat::text, modifie_le > now() - interval '24 hours' from bases where planete = $1",
        )
        .bind(planete)
        .fetch_all(&mut *c)
        .await?;
        let livreurs: BTreeSet<Uuid> = livraisons.iter().filter_map(|l| l.1).collect();
        let mut zones: BTreeMap<String, (ZoneColons, f64)> = moteur::regions::regions(d)
            .into_iter()
            .map(|region| {
                (
                    region.clone(),
                    (
                        ZoneColons {
                            region,
                            bases: 0,
                            actives_24h: 0,
                            niveau_moyen: 0.0,
                            tourelles: 0,
                            livreurs_24h: 0,
                        },
                        0.0,
                    ),
                )
            })
            .collect();
        for (compte, texte, active) in &bases {
            let Ok(base) = lire_etat(texte) else { continue };
            // D1180 : une colonie détruite n'est plus sur la planète.
            if base.detruite_le.is_some() {
                continue;
            }
            if base.tutoriel < moteur::etat::TUTO_LIBRE {
                // Pas encore sur la planète (Q-K274 : il faut avoir fini la prise en main).
                continue;
            }
            let region = moteur::regions::de_point(d, base.position(d));
            let Some((z, somme)) = zones.get_mut(&region) else {
                continue;
            };
            z.bases += 1;
            z.actives_24h += u32::from(*active);
            z.livreurs_24h += u32::from(livreurs.contains(compte));
            // Le niveau de la base (D750) : la somme des niveaux de ses bâtiments.
            *somme += f64::from(base.niveau_base());
            for t in &base.tourelles {
                if moteur::armes::lire(&d.flottes.tourelles, t).is_some() {
                    z.tourelles += 1;
                }
            }
        }
        let zones: Vec<ZoneColons> = zones
            .into_values()
            .map(|(mut z, somme)| {
                if z.bases > 0 {
                    z.niveau_moyen = somme / f64::from(z.bases);
                }
                z
            })
            .collect();

        // Le bilan des dernières 24 h.
        let depuis = instant - JOUR_S;
        let (arrivees, victorieuses): (i64, i64) = sqlx::query_as(
            "select count(*), count(*) filter (where degats > 0) from hordes \
             where planete = $1 and appliquee and arrivee > $2 and arrivee <= $3",
        )
        .bind(planete)
        .bind(depuis)
        .bind(instant)
        .fetch_one(&mut *c)
        .await?;
        let couvees_detruites: i64 = sqlx::query_scalar(
            "select count(*) from couvees where planete = $1 and detruite_le > $2 and detruite_le <= $3",
        )
        .bind(planete)
        .bind(depuis)
        .bind(instant)
        .fetch_one(&mut *c)
        .await?;
        let bastions_tombes: i64 = sqlx::query_scalar(
            "select count(*) from bastions where planete = $1 and tombe_le > $2 and tombe_le <= $3",
        )
        .bind(planete)
        .bind(depuis)
        .bind(instant)
        .fetch_one(&mut *c)
        .await?;
        let bilan = Bilan24h {
            hordes_arrivees: u32::try_from(arrivees).unwrap_or(0),
            hordes_victorieuses: u32::try_from(victorieuses).unwrap_or(0),
            couvees_detruites: u32::try_from(couvees_detruites).unwrap_or(0),
            bastions_tombes: u32::try_from(bastions_tombes).unwrap_or(0),
            sabotages: sabotages.len() as u32,
            livre_front_kg: livraisons.iter().map(|l| l.2).sum::<f64>().max(0.0),
        };

        // D1179 : les ordres en vigueur de chaque camp.
        let ordres: Vec<(String, String)> = sqlx::query_as(
            "select camp, ordres::text from ordres_camps where planete = $1 and expire_le > $2",
        )
        .bind(planete)
        .bind(instant)
        .fetch_all(&mut *c)
        .await?;
        let lire = |camp: &str| ordres.iter().find(|o| o.0 == camp).map(|o| o.1.clone());
        let ordres_esprit = lire("esprit").and_then(|t| serde_json::from_str(&t).ok());
        let ordres_gouvernement = lire("gouvernement").and_then(|t| serde_json::from_str(&t).ok());

        // D1184 : les lois votées par le Parlement de la planète.
        let lois = crate::bases::lois_en_vigueur(&mut *c)
            .await?
            .remove(planete)
            .unwrap_or_default();

        Ok(Faits {
            lois,
            ordres_esprit,
            ordres_gouvernement,
            contexte,
            bastions,
            structures,
            superviseurs,
            couvees,
            hordes,
            tresor_tx,
            capitale,
            trains,
            flotte,
            gerees,
            envois_en_route,
            zones,
            bilan,
        })
    }

    /// L'Esprit sait tout de ses couvées ; des Terrans, des tranches.
    fn esprit(&self) -> RapportEsprit {
        RapportEsprit {
            contexte: self.contexte.clone(),
            couvees: self.couvees.clone(),
            hordes: self.hordes.clone(),
            bastions: self
                .bastions
                .iter()
                .map(|b| BastionEsprit {
                    rang: b.rang,
                    nom: b.nom.clone(),
                    en_service: b.en_service,
                    tranche: tranche(b.etat_pct, b.tombe),
                    infecte: b.infecte,
                })
                .collect(),
            structures: self.structures.iter().map(pour_esprit).collect(),
            zones: self.zones.clone(),
            bilan: Bilan24h {
                // Les livraisons des colons ne se voient pas du côté de l'Essaim.
                livre_front_kg: 0.0,
                ..self.bilan.clone()
            },
            ordres: self.ordres_esprit.clone(),
        }
    }

    /// Le Gouvernement sait tout de l'État ; de l'Essaim, ce que voient ses Superviseurs en service.
    fn gouvernement(&self) -> RapportGouvernement {
        let rayon = crate::superviseurs::regles().rayon_u;
        let vues: Vec<CouveeVue> = self
            .couvees
            .iter()
            .filter(|c| vue_par_superviseurs(&self.superviseurs, rayon, c.point))
            .cloned()
            .collect();
        let ruches: BTreeSet<usize> = vues.iter().map(|c| c.ruche).collect();
        RapportGouvernement {
            contexte: self.contexte.clone(),
            bastions: self.bastions.clone(),
            structures: self.structures.clone(),
            tresor_tx: self.tresor_tx,
            capitale: self.capitale.clone(),
            trains: self.trains,
            envois_en_route: self.envois_en_route,
            // Une horde se voit si sa couvée est en vue, ou si elle vise une structure ou un bastion (qui la voit venir).
            hordes_vues: self
                .hordes
                .iter()
                .filter(|h| ruches.contains(&h.ruche) || h.cible != "colonie")
                .cloned()
                .collect(),
            couvees_vues: vues,
            zones: self.zones.clone(),
            bilan: self.bilan.clone(),
            ordres: self.ordres_gouvernement.clone(),
            lois: self.lois,
            flotte: self.flotte.clone(),
            gerees: self.gerees.clone(),
        }
    }
}
