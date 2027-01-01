//! La vue d'une base : tout ce que l'écran affiche, calculé par le moteur.
//!
//! Le serveur envoie l'état ; l'interface appelle cette fonction (en WebAssembly) chaque seconde
//! avec l'heure courante. Les chiffres à l'écran sont donc ceux des vraies règles, sans requête
//! au serveur et sans rien réécrire côté JavaScript.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::{self, Cout, Refus};
use crate::bilan::{self, Bilan};
use crate::donnees::{donnees, Donnees};
use crate::etat::EtatBase;
use crate::stockage::{self, Stockage};
use crate::temps;
use crate::types::IdBatiment;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VueBatiment {
    pub id: IdBatiment,
    pub famille: String,
    pub niveau: u32,
    /// État = intégrité − malus de surcharge.
    pub etat_pct: f64,
    pub consommation_mw: f64,
    /// Consommation du bâtiment seul au niveau suivant (absent au niveau maximal).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub consommation_suivante_mw: Option<f64>,
    /// D1459 : ce que le niveau suivant apporte, puis le prochain niveau qui ouvre une place ou une ligne.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<crate::gains::Gain>>", optional)]
    pub gains: Vec<crate::gains::Gain>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub palier: Option<crate::gains::Palier>,
    pub cpu: u32,
    pub cpu_suivant: u32,
    /// Secondes de recharge restantes (0 = prêt).
    #[ts(type = "number")]
    pub recharge_restante_s: i64,
    /// Prix du niveau suivant (absent au niveau maximal).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub amelioration: Option<Cout>,
    /// Pourquoi l'amélioration est impossible maintenant (absent si elle est possible).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub refus: Option<Refus>,
    /// Faux tant que le bâtiment n'est pas reconnecté (prise en main, D524) : l'interface le cache.
    pub connecte: bool,
    /// Infesté par l'Essaim (D694, D1127) : il ne fonctionne plus jusqu'à sa désinfection par l'équipe de maintenance.
    pub corrompu: bool,
    /// Son stockage (D546) ; absent pour le Quai et le Spatioport.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub stockage: Option<Stockage>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VueCentrale {
    pub generation_max: u8,
    /// Niveau auquel la prochaine ligne se débloque (absent au maximum).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub prochaine_ligne_niveau: Option<u32>,
    /// Emplacements de chaque étage d'une ligne, au niveau actuel (D578).
    pub emplacements_etage: u32,
    /// Niveau auquel chaque étage gagne un emplacement (absent au maximum).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub prochain_emplacement_niveau: Option<u32>,
    /// Secondes avant de pouvoir régler à nouveau la puissance (0 = libre).
    #[ts(type = "number")]
    pub verrou_restant_s: i64,
    /// Prix de la réparation complète chez Linoi Repair (0 = rien à réparer).
    #[ts(type = "number")]
    pub reparation_tx: i64,
}

/// Nombre de places de chaque sorte, au niveau actuel des bâtiments.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Places {
    pub robots: u32,
    pub personnel: u32,
    pub vaisseaux: u32,
    pub flottes: u32,
    /// D1801 : les véhicules qu'il peut avoir en flotte (un Raider, un peu plus que les places).
    pub en_flotte: u32,
    pub tourelles: u32,
    /// D1548 : les lignes du Périmètre, leurs tourelles et leur module de tir.
    pub perimetre: Vec<crate::perimetre::LignePerimetre>,
    /// D855 : places de bâtiments ouvertes par le Commandement, et celles déjà prises.
    pub batiments: u32,
    pub batiments_pris: u32,
}

/// Le cours du jour d'un objet dans une Métropole (D582) : un facteur sur le prix de base, et
/// celui d'il y a une heure pour la tendance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CoursObjet {
    pub ville: String,
    pub objet: String,
    pub facteur: f64,
    pub avant: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VueBase {
    #[ts(type = "number")]
    pub maintenant: i64,
    /// L'état avancé jusqu'à `maintenant`.
    pub etat: EtatBase,
    pub bilan: Bilan,
    pub batiments: Vec<VueBatiment>,
    pub centrale: VueCentrale,
    pub places: Places,
    /// Les cours qui bougent, ville par ville (vide pendant la prise en main : prix de base).
    pub cours: Vec<CoursObjet>,
    /// Le grade du colon (D687).
    pub grade: Grade,
    /// Les points de classement du colon (TX investis dans la base / 10) : le client les montre face au
    /// palier du programme d'aide aux nouveaux colons (D877).
    #[ts(type = "number")]
    pub points: i64,
    /// D1537 : l'imprévu qui attend la réponse du joueur.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub incident: Option<crate::incidents::IncidentOuvert>,
    /// D2032 : les groupes de l'Essaim que ses flottes repèrent.
    pub reperees: Vec<crate::maraudes::Reperee>,
    /// D2082 : les Robx du chantier de la défense (rien avant son ouverture).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub equipe_defense: Option<crate::tranchees::chantier::EquipeDefense>,
    /// D1651 : les cubes déjà remontés de l'étage en chantier, par matière.
    pub remonte: BTreeMap<String, u32>,
    /// Où est la base sur la carte (D292).
    pub base: crate::donnees::Point,
    /// Les dangers de la carte à cet instant (D615) ; aucun pendant la prise en main. Sans les vers (D820).
    pub dangers: Vec<crate::dangers::Danger>,
    /// Les vers des sables (D820) : sous terre (des vibrations, vues de près) ou sortis.
    pub vers: Vec<crate::vers::VerVu>,
    /// Les butins des événements publics (D636), même ceux déjà pris (le serveur dit lesquels).
    pub butins: Vec<crate::evenements::Butin>,
    /// Les camps de marché noir que ce colon connaît et qui sont encore là (D638).
    pub camps: Vec<crate::marche_noir::CampNoir>,
    /// La saison de la planète (D632), et l'instant où commence la suivante.
    pub saison: crate::saisons::Saison,
    /// La date du jeu (D831) : 7 jours réels = 90 jours de jeu.
    pub date: crate::calendrier::DateJeu,
    #[ts(type = "number")]
    pub fin_saison: i64,
    /// La mer est haute d'un côté (D299 : marée A ou B), et l'instant où elle change.
    pub maree: bool,
    #[ts(type = "number")]
    pub fin_maree: i64,
    /// Le temps de la marée (D299) : haute du côté A, équilibre, haute du côté B.
    pub temps_maree: crate::marees::Maree,
    /// Les barrages endommagés de la planète en ce moment (D1000), jusqu'à leur réparation.
    pub ruptures: Vec<crate::marees::Rupture>,
    /// Les flottes prises par la marée (D695) : leur numéro, et l'instant où la mer les libère.
    pub prises_maree: Vec<PriseMaree>,
    /// D2017 : ce que le plein complet mettrait dans chaque flotte (rien : pleine, ou pas à la base).
    pub pleins: Vec<BTreeMap<String, f64>>,
    /// D2038 : par flotte et par véhicule, les pièces de la colonie qui lui manquent pour partir et pour tirer (rien : aucune).
    pub utiles: Vec<Vec<Vec<String>>>,
    /// D2016 : ce qu'un véhicule regagne à la base, en points par heure.
    pub reparation_pct_h: f64,
    /// D1814 : les flottes arrêtées loin de la base à qui un Logistic servirait, et ce qu'il leur faut.
    pub depannages: Vec<crate::depannages::BesoinsFlotte>,
    /// D1860 : les convois de l'État en panne qu'un Logistic peut dépanner.
    pub convois: Vec<crate::pannes::ConvoiEnPanne>,
    /// Les réseaux de la Capitale (D697) : prix d'une semaine pour cette base, fin de l'abonnement.
    pub reseaux: Vec<VueReseau>,
    /// Un Blackout à la Capitale (D811) : sa fin. Radars aveugles ; les abonnés gardent leurs réseaux (Q-K86).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub blackout: Option<i64>,
    /// D983 : la Bourse (cours, indices, frais), si la base en a une.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub bourse: Option<crate::bourse::VueBourse>,
    /// D985 : les taux de Floresance cette semaine et son plafond.
    pub floresance: crate::prets::VueFloresance,
    /// D1364 : les missions de Preum's, leurs lieux choisis pour cette base, la plus proche d'abord.
    pub missions: Vec<crate::donnees::Mission>,
    /// D987 : les monnaies et le bureau de change.
    pub change: crate::change::VueChange,
    /// D989 : l'Iris et les mines industrielles de la planète.
    pub infrastructures: crate::infrastructures::VueInfrastructures,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VueReseau {
    pub id: String,
    /// Ce que coûte le bouton à cet instant : renouveler, ou créer et payer la première avance (D860).
    #[ts(type = "number")]
    pub prix_tx: i64,
    #[ts(type = "number")]
    pub creation_tx: i64,
    #[ts(type = "number")]
    pub renouvellement_tx: i64,
    /// L'avance d'une journée : le plus que la base peut consommer, taxe comprise.
    #[ts(type = "number")]
    pub avance_tx: i64,
    pub tx_unite: f64,
    /// Le plus que la base peut tirer en une heure (MWh, m³ ou kg).
    pub capacite_h: f64,
    /// La fin de l'abonnement, s'il court encore.
    #[ts(optional, type = "number")]
    pub fin: Option<i64>,
    /// Le compte du jour, s'il y en a un.
    #[ts(optional)]
    pub compte: Option<crate::reseaux::CompteReseau>,
    pub mw: f64,
    /// D905 : l'eau de l'abonnement (m³/h), à répartir entre les lignes.
    pub m3h: f64,
    /// D905 : le gaz de ville de l'abonnement (kg/h).
    pub kg_h: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PriseMaree {
    pub flotte: usize,
    #[ts(type = "number")]
    pub liberation: i64,
}

/// Points du classement : un point par tranche de 10 TX investis dans les niveaux des bâtiments
/// (comme les points d'OGame : ce qui a été construit, pas ce qui dort en stock).
pub fn points(etat: &EtatBase) -> i64 {
    let d = donnees();
    let mut tx = 0_i64;
    // D1430 : un bâtiment que le jeu n'a plus ne compte pas (base pas encore remise à jour).
    for (id, batiment) in &etat.batiments {
        if IdBatiment::RETIRES.contains(id) {
            continue;
        }
        let base_tx = d.batiments.fiche(*id).base_tx;
        for niveau in 1..=batiment.niveau {
            // D1313 : au prix plein, sans la remise des premiers niveaux.
            tx += crate::batiments::cout_plein(base_tx, niveau).unwrap_or(0) as i64;
        }
    }
    tx / 10
}

/// Le grade du colon (BIBLE §4.2). Les grades entre Recrue et Major, et Capitaine, restent à définir.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Grade {
    Recrue,
    /// Les abonnements et le drapeau (D687) ; plus rien pour les raids (D1869).
    Major,
}

/// Major une fois la prise en main finie et `points_major` points de classement atteints
/// (PROVISOIRE, Q-K71) ; Recrue avant. La prise en main compte comme finie dès l'étape « libre »,
/// la dernière du scénario, comme pour le tchat et le Parlement (D878, Q-K123).
pub fn grade(etat: &EtatBase) -> Grade {
    let seuil = etat.donnees().flottes.combat.raid.points_major;
    if etat.tutoriel >= crate::etat::TUTO_LIBRE && points(etat) >= seuil {
        Grade::Major
    } else {
        Grade::Recrue
    }
}

/// Construit la vue de la base à l'instant `maintenant` (l'état donné n'est pas modifié).
pub fn construire(etat: &EtatBase, maintenant: i64) -> VueBase {
    construire_avec(etat.donnees(), etat, maintenant)
}

pub fn construire_avec(d: &Donnees, etat: &EtatBase, maintenant: i64) -> VueBase {
    let mut etat = etat.clone();
    temps::avancer_avec(d, &mut etat, maintenant);
    // D2034 : une prime que le Trésor peut payer se voit tout de suite ; le serveur la verse à la prochaine action.
    etat.caisse.tresor_tx = etat.tresor_vu;
    crate::tresor::regler(&mut etat, maintenant);
    let bilan = bilan::calculer_avec(d, &etat);
    let regles = &d.batiments.regles;

    let batiments = d
        .batiments
        .batiments
        .iter()
        .map(|fiche| {
            let b = &etat.batiments[&fiche.id];
            let surcharge = bilan.surcharges.get(&fiche.id).copied().unwrap_or(0.0);
            let au_max = b.niveau >= regles.niveau_max;
            let (amelioration, refus) =
                match actions::peut_ameliorer_avec(d, &etat, fiche.id, maintenant, || {
                    bilan.etat_base_pct
                }) {
                    Ok(cout) => (Some(cout), None),
                    Err(refus) => (
                        actions::cout_amelioration(d, fiche.id, b.niveau + 1).filter(|_| !au_max),
                        Some(refus),
                    ),
                };
            let cpu = |niveau| {
                if fiche.id == IdBatiment::Commandement {
                    0
                } else {
                    bilan::cpu_du_niveau(niveau, regles.cpu_tranche_niveaux)
                }
            };
            VueBatiment {
                id: fiche.id,
                famille: fiche.famille.clone(),
                niveau: b.niveau,
                etat_pct: (b.integrite - surcharge).clamp(0.0, 100.0),
                consommation_mw: bilan.consommation_mw.get(&fiche.id).copied().unwrap_or(0.0),
                // D1459 : les robots, tourelles et machines en place continuent de consommer au niveau suivant.
                consommation_suivante_mw: (!au_max).then(|| {
                    let actuelle = bilan.consommation_mw.get(&fiche.id).copied().unwrap_or(0.0);
                    let seul = |n| bilan::consommation_batiment_mw(d, fiche.id, n);
                    let en_place = if etat.connecte(fiche.id) {
                        (actuelle - seul(b.niveau)).max(0.0)
                    } else {
                        0.0
                    };
                    seul(b.niveau + 1) + en_place
                }),
                gains: crate::gains::suivant(d, &etat, fiche.id),
                palier: crate::gains::palier(d, &etat, fiche.id),
                cpu: cpu(b.niveau),
                cpu_suivant: cpu((b.niveau + 1).min(regles.niveau_max)),
                recharge_restante_s: (b.fin_recharge - maintenant).max(0),
                amelioration,
                refus,
                connecte: etat.relie(fiche.id),
                corrompu: etat.corrompu(fiche.id),
                stockage: stockage::stockage(d, &etat, fiche.id),
            }
        })
        .collect();

    let niveau_centrale = etat.niveau(IdBatiment::Centrale);
    let prochaine = (niveau_centrale / d.centrale.lignes_tous_les + 1) * d.centrale.lignes_tous_les;
    let pas = d.centrale.etage_tous_les;
    let prochain_emplacement = (niveau_centrale / pas + 1) * pas;
    let manque = (100.0 - etat.integrite(IdBatiment::Centrale))
        .ceil()
        .max(0.0) as i64;
    let centrale = VueCentrale {
        generation_max: d.centrale.generation_max(niveau_centrale),
        prochaine_ligne_niveau: (prochaine <= regles.niveau_max).then_some(prochaine),
        emplacements_etage: d.centrale.emplacements_etage(niveau_centrale) as u32,
        prochain_emplacement_niveau: (prochain_emplacement <= regles.niveau_max)
            .then_some(prochain_emplacement),
        verrou_restant_s: (etat.centrale.fin_verrou - maintenant).max(0),
        reparation_tx: manque * d.centrale.reparation_tx_par_pct,
    };
    let commandement = etat.niveau(IdBatiment::Commandement);
    let (batiments_pris, places_batiments) = etat.places_batiments(d);
    let places = Places {
        batiments: places_batiments,
        batiments_pris,
        robots: d
            .production
            .foreuse
            .places_robots(etat.niveau(IdBatiment::Foreuse)) as u32,
        personnel: d.production.commandement.places(commandement) as u32,
        vaisseaux: d
            .production
            .spatioport
            .places(etat.niveau(IdBatiment::Spatioport)) as u32,
        en_flotte: crate::metiers::vehicules_max(
            d,
            &etat,
            d.production
                .spatioport
                .places(etat.niveau(IdBatiment::Spatioport)),
        ) as u32,
        // D951 : le train en service prend un emplacement.
        flottes: crate::fret::emplacements_flottes(d, &etat) as u32,
        tourelles: d
            .production
            .perimetre
            .places(etat.niveau(IdBatiment::Perimetre)) as u32,
        perimetre: crate::perimetre::lignes(d, &etat),
    };

    let cours = cours_du_jour(d, &etat, maintenant);
    let base = etat.position(d);
    let (dangers, butins) = if etat.tutoriel >= crate::etat::TUTO_LIBRE {
        (
            crate::dangers::actifs_sans(d, &etat.feux_eteints, maintenant)
                .into_iter()
                .filter(|g| !crate::vers::est_ver(d, g))
                .collect(),
            crate::evenements::actifs(d, &etat.activite, maintenant),
        )
    } else {
        (Vec::new(), Vec::new())
    };
    let vers = crate::vers::vus(d, &etat, maintenant);
    let camps = crate::marche_noir::connus(d, &etat, maintenant);
    let grade = grade(&etat);
    let points = points(&etat);
    let reseaux = d
        .capitale
        .reseaux
        .iter()
        .map(|r| VueReseau {
            id: r.id.clone(),
            prix_tx: crate::reseaux::prix(d, &etat, r, maintenant),
            creation_tx: crate::reseaux::creation_tx(d, &etat, r),
            renouvellement_tx: crate::reseaux::renouvellement_tx(d, &etat, r),
            avance_tx: crate::reseaux::avance_tx(d, &etat, r),
            tx_unite: r.tx_unite,
            capacite_h: crate::reseaux::capacite_h(d, &etat, r),
            compte: etat.reseaux.get(&r.id).cloned(),
            fin: etat
                .contrats
                .get(&crate::reseaux::cle(&r.id))
                .copied()
                .filter(|&fin| fin > maintenant),
            mw: r.mw,
            m3h: r.m3h,
            kg_h: r.kg_h,
        })
        .collect();
    let ruptures = etat
        .ruptures
        .iter()
        .filter(|r| r.debut <= maintenant && maintenant < r.fin)
        .cloned()
        .collect();
    let reparation_pct_h = temps::reparation_vehicules(d, &etat);
    let pleins = (0..etat.flottes.len())
        .map(|n| {
            let mut plein = BTreeMap::new();
            for (_, objet, q) in crate::actions::plein_complet(d, &etat, n) {
                *plein.entry(objet).or_insert(0.0) += q;
            }
            plein
        })
        .collect();
    let utiles = (etat.flottes.iter().enumerate())
        .map(|(n, f)| {
            (0..f.vaisseaux.len())
                .map(|p| crate::actions::pieces_utiles(d, &etat, n, p))
                .collect()
        })
        .collect();
    let prises_maree = etat
        .flottes
        .iter()
        .enumerate()
        .filter_map(|(flotte, f)| {
            f.prise_par_la_maree(d, etat.tutoriel, &etat.ruptures, maintenant)
                .map(|liberation| PriseMaree { flotte, liberation })
        })
        .collect();
    let depannages = crate::depannages::a_depanner(d, &etat);
    let convois = crate::pannes::actifs(d, &etat, maintenant);
    // D811 : un Blackout à la Capitale.
    let blackout = (etat.tutoriel >= crate::etat::TUTO_LIBRE)
        .then(|| crate::reseaux::blackout(d, maintenant).map(|(_, fin)| fin))
        .flatten();
    // D983 : la Bourse.
    let bourse = crate::bourse::vue(d, &etat, maintenant);
    let floresance = crate::prets::vue(d, &etat, maintenant);
    let missions = crate::missions::toutes(d, &etat, maintenant);
    let change = crate::change::vue(d, &etat);
    let infrastructures = crate::infrastructures::vue(d);
    let incident = crate::incidents::ouvert(d, &etat, maintenant);
    let reperees = crate::maraudes::reperees(d, &etat, maintenant);
    VueBase {
        maintenant,
        reperees,
        incident,
        remonte: crate::excavation::remonte(&etat),
        equipe_defense: etat
            .tranchees
            .ouvertes
            .then(|| crate::tranchees::chantier::equipe_defense(d, &etat.tranchees)),
        etat,
        bilan,
        batiments,
        centrale,
        places,
        cours,
        grade,
        points,
        base,
        dangers,
        vers,
        butins,
        camps,
        saison: crate::saisons::saison(maintenant),
        date: crate::calendrier::date(maintenant),
        fin_saison: crate::saisons::fin_saison(maintenant),
        maree: crate::marees::haute(maintenant),
        fin_maree: crate::marees::fin_maree(maintenant),
        temps_maree: crate::marees::maree(maintenant),
        ruptures,
        prises_maree,
        pleins,
        utiles,
        reparation_pct_h,
        depannages,
        convois,
        reseaux,
        blackout,
        bourse,
        floresance,
        missions,
        change,
        infrastructures,
    }
}

/// Les cours du jour de chaque Métropole pour les objets dont le prix bouge (D582).
fn cours_du_jour(d: &Donnees, etat: &EtatBase, maintenant: i64) -> Vec<CoursObjet> {
    if etat.tutoriel < crate::etat::TUTO_LIBRE {
        return Vec::new();
    }
    let mut objets: Vec<&str> = d
        .metropole
        .articles
        .iter()
        .map(|a| a.objet.as_str())
        .filter(|o| {
            d.objet(o)
                .is_some_and(|f| d.metropole.cours.categories.contains(&f.categorie))
        })
        .collect();
    objets.sort_unstable();
    objets.dedup();
    // Les Métropoles de Teide, et celles d'ailleurs où une flotte est en escale (D600).
    let mut villes: Vec<&str> = d.metropole.villes.iter().map(|v| v.id.as_str()).collect();
    for flotte in &etat.flottes {
        if let Some(ville) = flotte.escale(maintenant) {
            if !villes.contains(&ville) {
                villes.push(ville);
            }
        }
    }
    let mut cours = Vec::new();
    for ville in villes {
        for objet in &objets {
            cours.push(CoursObjet {
                ville: ville.to_string(),
                objet: (*objet).to_string(),
                facteur: d.cours(ville, objet, maintenant),
                avant: d.cours(ville, objet, maintenant - 3600),
            });
        }
    }
    cours
}

/// Un prix du jour dans une Métropole, de n'importe quelle planète (D585).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PrixMarche {
    pub objet: String,
    /// Ce que le joueur paie (par kg en vrac, sinon par unité). Aucun : ne s'achète pas ici.
    pub achat: Option<f64>,
    /// Ce que l'acheteur de la ville en donne. Aucun : ne se revend pas ici.
    pub rachat: Option<f64>,
}

/// Les prix du jour d'une Métropole (D585) : les minerais exotiques des neuf planètes (D283, au cours
/// du stock de la Métropole, D287 : `stocks` tels que le serveur les donne), puis les combustibles et matières
/// premières, au cours du jour de la ville (D582). Les enseignes sont les mêmes partout ; le
/// minerai se revend à l'acheteur de la ville sur Teide, au Sellr ailleurs. Vide pour une ville
/// inconnue.
pub fn marche(
    d: &Donnees,
    ville: &str,
    maintenant: i64,
    stocks: &crate::exotique::Stocks,
) -> Vec<PrixMarche> {
    let Some(planete) = d.planete_de_ville(ville) else {
        return Vec::new();
    };
    let acheteur = d.ville(ville).map_or("sellr", |v| v.acheteur.as_str());
    let cours = |objet: &str| d.cours(ville, objet, maintenant);
    let mut prix: Vec<PrixMarche> = Vec::new();
    for p in &d.metropole.planetes {
        // Sur Teide, la téidite suit les vraies ventes : l'acheteur de la ville, au cours du jour
        // (seul Sellr en prend). Ailleurs, la règle de l'exotique (D283) : seul le stock compte.
        let rachat = if p.id == planete.id && d.ville(ville).is_some() {
            d.rachat(&p.exotique, acheteur)
                .map(|r| r * cours(&p.exotique))
        } else {
            let s = crate::exotique::stock(d, stocks, ville, &p.exotique, maintenant);
            d.rachat_exotique(ville, &p.exotique, s)
        };
        prix.push(PrixMarche {
            objet: p.exotique.clone(),
            achat: None,
            rachat,
        });
    }
    let exotique = |objet: &str| d.metropole.planetes.iter().any(|p| p.exotique == objet);
    let mut objets: Vec<&str> = d
        .metropole
        .articles
        .iter()
        .map(|a| a.objet.as_str())
        .filter(|o| !exotique(o))
        .filter(|o| {
            d.objet(o)
                .is_some_and(|f| d.metropole.cours.categories.contains(&f.categorie))
        })
        .collect();
    objets.sort_unstable();
    objets.dedup();
    for objet in objets {
        let achat = d
            .metropole
            .articles
            .iter()
            .filter(|a| a.objet == objet)
            .filter_map(|a| a.achat)
            .reduce(f64::min)
            .map(|a| a * cours(objet));
        let rachat = d.rachat(objet, acheteur).map(|r| r * cours(objet));
        prix.push(PrixMarche {
            objet: objet.to_string(),
            achat,
            rachat,
        });
    }
    prix
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_metropoles_des_autres_planetes() {
        let d = donnees();
        // Neuf planètes, trois Métropoles chacune, toutes différentes ; Teide garde les siennes.
        assert_eq!(d.metropole.planetes.len(), 9);
        let mut toutes: Vec<&str> = Vec::new();
        for p in &d.metropole.planetes {
            assert_eq!(p.villes.len(), 3, "{}", p.id);
            toutes.extend(p.villes.iter().map(String::as_str));
        }
        let nombre = toutes.len();
        toutes.sort_unstable();
        toutes.dedup();
        assert_eq!(toutes.len(), nombre, "deux Métropoles du même nom");
        let teide: Vec<&str> = d.metropole.villes.iter().map(|v| v.id.as_str()).collect();
        assert_eq!(d.metropole.planetes[0].id, "teide");
        assert_eq!(d.metropole.planetes[0].villes, teide);

        // L'exotique : bas chez soi, 7,5 TX/kg ailleurs, divisé par deux à 10 t de stock (D287).
        assert_eq!(d.rachat_exotique("cendrelune", "aliarium", 0.0), Some(1.5));
        assert_eq!(d.rachat_exotique("cendrelune", "teidite", 0.0), Some(7.5));
        assert_eq!(d.rachat_exotique("port_selene", "aliarium", 0.0), Some(7.5));
        assert_eq!(
            d.rachat_exotique("port_selene", "aliarium", 10_000.0),
            Some(3.75)
        );
        assert_eq!(d.rachat_exotique("port_selene", "aliarium", 1e9), Some(1.5));
        // La téidite garde le prix de Sellr chez elle (mise au point, Q-K30).
        assert_eq!(
            d.rachat_exotique("port_selene", "teidite", 0.0),
            d.rachat("teidite", "sellr")
        );
        assert_eq!(d.rachat_exotique("cendrelune", "fer", 0.0), None);
        assert_eq!(d.rachat_exotique("nulle_part", "teidite", 0.0), None);

        // La fiche d'une Métropole d'Aliare : sa téidite rachetée cher, son charbon au cours du jour.
        let t = 1_000_000;
        let ici = marche(d, "cendrelune", t, &Default::default());
        let ligne = |objet: &str| ici.iter().find(|p| p.objet == objet).cloned();
        assert_eq!(ligne("teidite").and_then(|p| p.rachat), Some(7.5));
        assert_eq!(ligne("aliarium").and_then(|p| p.rachat), Some(1.5));
        // D287 : 10 t de téidite déjà en stock à Cendrelune, le cours est divisé par deux.
        let mut stocks = crate::exotique::Stocks::new();
        let plein = crate::exotique::StockExotique {
            kg: 10_000.0,
            le: t,
        };
        stocks.insert(crate::exotique::cle("cendrelune", "teidite"), plein);
        let apres = marche(d, "cendrelune", t, &stocks);
        let teidite = apres.iter().find(|p| p.objet == "teidite");
        assert_eq!(teidite.and_then(|p| p.rachat), Some(3.75));
        let charbon = ligne("charbon")
            .and_then(|p| p.achat)
            .expect("le charbon s'achète partout");
        let base = d
            .metropole
            .articles
            .iter()
            .filter(|a| a.objet == "charbon")
            .filter_map(|a| a.achat)
            .reduce(f64::min)
            .unwrap();
        assert!((charbon - base * d.cours("cendrelune", "charbon", t)).abs() < 1e-9);
        // Deux Métropoles n'ont pas le même cours (D582) : de quoi faire quelques %.
        assert_ne!(
            d.cours("cendrelune", "charbon", t),
            d.cours("port_selene", "charbon", t)
        );
        assert!(marche(d, "nulle_part", t, &Default::default()).is_empty());
        // Sur Teide, la fiche suit les vraies ventes : seul Sellr (Port-Sélène) prend la téidite.
        let teidite = |ville: &str| {
            marche(d, ville, t, &Default::default())
                .into_iter()
                .find(|p| p.objet == "teidite")
                .and_then(|p| p.rachat)
        };
        let sellr = d.rachat("teidite", "sellr").unwrap();
        assert_eq!(
            teidite("port_selene"),
            Some(sellr * d.cours("port_selene", "teidite", t))
        );
        assert_eq!(teidite("hautbourg"), None);
    }

    /// D687 : Major une fois la prise en main finie et assez construit ; Recrue avant.
    #[test]
    fn le_grade_major_demande_l_histoire_et_la_base() {
        let mut etat = EtatBase::neuve(0);
        assert_eq!(grade(&etat), Grade::Recrue);
        for b in etat.batiments.values_mut() {
            b.niveau = 3;
        }
        assert!(points(&etat) >= donnees().flottes.combat.raid.points_major);
        etat.tutoriel = crate::etat::TUTO_LIBRE - 1;
        assert_eq!(grade(&etat), Grade::Recrue, "prise en main pas finie");
        // D878 : la fin du scénario suffit, sans passer par « Passer ».
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        assert_eq!(grade(&etat), Grade::Major);
        etat.tutoriel = crate::etat::TUTO_FINI;
        assert_eq!(grade(&etat), Grade::Major);
        for b in etat.batiments.values_mut() {
            b.niveau = 2;
        }
        assert_eq!(grade(&etat), Grade::Recrue, "pas assez construit");
    }

    #[test]
    fn vue_d_une_base_neuve() {
        let etat = EtatBase::neuve(0);
        let vue = construire(&etat, 3600);
        assert_eq!(vue.maintenant, 3600);
        assert_eq!(vue.etat.calcule_le, 3600);
        // L'état d'origine n'a pas bougé.
        assert_eq!(etat.calcule_le, 0);
        assert_eq!(vue.batiments.len(), 22);
        let centrale = vue
            .batiments
            .iter()
            .find(|b| b.id == IdBatiment::Centrale)
            .unwrap();
        assert_eq!(centrale.refus, None);
        assert_eq!(centrale.amelioration.as_ref().unwrap().tx, 60);
        assert_eq!(centrale.amelioration.as_ref().unwrap().recharge_s, 90);
        assert_eq!(vue.centrale.generation_max, 1);
        assert_eq!(vue.centrale.prochaine_ligne_niveau, Some(5));
        assert_eq!(vue.centrale.emplacements_etage, 1);
        assert_eq!(vue.centrale.prochain_emplacement_niveau, Some(3));
        assert_eq!(vue.places.robots, 1);
        // D1475 : opérateurs et baies de calcul ensemble.
        assert_eq!(vue.places.personnel, 3);
        assert_eq!(vue.places.vaisseaux, 2);
        assert_eq!(points(&etat), 0);
        // La vue voyage en JSON vers l'interface.
        let texte = serde_json::to_string(&vue).unwrap();
        assert!(texte.contains("\"commandement\""));
    }
}
