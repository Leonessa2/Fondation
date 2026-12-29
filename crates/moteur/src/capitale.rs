//! L'autorité de la Capitale (D640, D641, D657, D658, D672) : le casier des colons, les inspections de
//! leur base, la police de Teide, les déchets, et les hauts faits qu'elle — ou l'équipe d'animation —
//! décerne.
//!
//! - **Casier** : amendes, saisies et infractions y sont inscrites (D657). Le marché noir l'efface, très
//!   cher (D656).
//! - **Inspection de la base** (D657, D658) : de temps en temps, la Capitale fouille l'Entrepôt. Ce que le
//!   régime interdit (les articles « prohibés » du marché noir) est saisi, avec une amende. Puis le
//!   contrôleur compare les déchets que les ventes de minerai laissent supposer avec ceux qui sont encore
//!   là, ceux que le Centre de recyclage a enlevés (factures) et les reçus de déchets traités (achetés au
//!   marché noir, D670) : s'il en manque, amende.
//! - **Police de Teide** (D672) : une flotte repérée par les Superviseurs au retour d'une autre planète
//!   est parfois prise en chasse. Rentrée à la base avant d'être rattrapée, elle la sème ; sinon la
//!   contrebande est saisie, avec une amende.
//! - **Déchets** : une flotte arrêtée en pleine nature peut y vider ses déchets (scories, ferraille).
//! - **Hauts faits** : des badges, une fois chacun ; l'image de chacun viendra de Preda.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::Donnees;
use crate::etat::EtatBase;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FichierCapitale {
    /// D1139 : la réputation des colons.
    pub reputation: ReglesReputation,
    /// D1181 : la prime d'une désinfection.
    pub desinfection: ReglesDesinfection,
    pub inspection: ReglesInspection,
    pub police: ReglesPolice,
    #[serde(rename = "haut_fait")]
    pub hauts_faits: Vec<FicheHautFait>,
    /// D990 : les seuils des hauts faits automatiques.
    pub badges: ReglesBadges,
    /// Les réseaux de la Capitale (D697).
    #[serde(rename = "reseau", default)]
    pub reseaux: Vec<crate::reseaux::FicheReseau>,
    /// Les usines de la Capitale (D864).
    #[serde(rename = "usine", default)]
    pub usines: Vec<crate::logistique::FicheUsine>,
    /// D1331 : les Relais énergétiques des structures d'État.
    #[serde(default)]
    pub relais: crate::logistique::ReglesRelais,
    /// Les abonnements payés à la consommation (D860).
    pub regles_reseaux: crate::reseaux::ReglesReseaux,
    /// Les bonus de la planète qui gagne l'Effort de Guerre (D800).
    pub effort: crate::effort::ReglesEffort,
    /// Le Blackout (BIBLE §14, D811).
    pub blackout: crate::reseaux::ReglesBlackout,
    /// D985 : les prêts (Floresance, prêt de départ, offres des Traders).
    pub prets: crate::prets::ReglesPrets,
    /// D987 : le bureau de change.
    pub change: crate::change::ReglesChange,
    /// D989 : l'Iris et les mines industrielles.
    pub iris: crate::infrastructures::ReglesIris,
    #[serde(rename = "mine", default)]
    pub mines: Vec<crate::infrastructures::FicheMine>,
    /// D994 : le stock de chaque roche d'une mine, partagé par la planète.
    pub mine_stock: crate::infrastructures::ReglesStockMine,
    /// D1104 : le stock d'un produit d'une ferme hydroponique.
    pub ferme_stock: crate::infrastructures::ReglesStockMine,
    /// D1157 : les ateliers de la Capitale (sa Foreuse, sa réserve, son développement, les infrastructures qui les servent).
    pub ateliers_capitale: crate::capitale_production::ReglesAteliersCapitale,
}

/// D1181 (Preda, 18/12, Q-K275) : la prime du Trésor quand une structure d'État infestée est désinfectée, partagée
/// entre les colons selon la part d'infection que chacun a enlevée.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesDesinfection {
    #[ts(type = "number")]
    pub superviseur_tx: i64,
    #[ts(type = "number")]
    pub metropole_tx: i64,
    #[ts(type = "number")]
    pub capitale_tx: i64,
    /// Sous ce reste d'infection (points sur 100), les restes de la horde s'enfuient : la structure est désinfectée.
    pub reste_min_pct: f64,
}

impl ReglesDesinfection {
    /// La prime d'une structure (`superviseur:N`, `metropole:ID`, `capitale`).
    pub fn prime(&self, structure: &str) -> i64 {
        if structure.starts_with("superviseur:") {
            self.superviseur_tx
        } else if structure.starts_with("metropole:") {
            self.metropole_tx
        } else {
            self.capitale_tx
        }
    }
}

/// D1181 : les parts d'une prime `prime_tx` selon l'infection que chacun a enlevée (`parts` : qui, combien) ; les TX
/// arrondis vers le bas, sans jamais dépasser la prime.
pub fn partager<K: Clone>(prime_tx: i64, parts: &[(K, f64)]) -> Vec<(K, f64, i64)> {
    let total: f64 = parts.iter().map(|p| p.1.max(0.0)).sum();
    if total <= 1e-9 || prime_tx <= 0 {
        return parts.iter().map(|p| (p.0.clone(), 0.0, 0)).collect();
    }
    parts
        .iter()
        .map(|(k, v)| {
            let part = v.max(0.0) / total;
            (
                k.clone(),
                part * 100.0,
                (prime_tx as f64 * part).floor() as i64,
            )
        })
        .collect()
}

/// D1139 (Preda, Q-K71) : ce que rapportent les tâches en réputation, et ce que coûte chaque inscription au casier.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesReputation {
    #[ts(type = "number")]
    pub survivant: i64,
    #[ts(type = "number")]
    pub feu: i64,
    #[ts(type = "number")]
    pub desinfection: i64,
    #[ts(type = "number")]
    pub interception: i64,
    /// D1174 : par tonne livrée à un bastion.
    #[serde(default)]
    #[ts(type = "number")]
    pub ravitaillement_par_t: i64,
    /// D1174 : par combat d'une flotte en soutien d'un bastion attaqué.
    #[serde(default)]
    #[ts(type = "number")]
    pub soutien: i64,
    /// La perte par motif d'inscription au casier.
    #[ts(type = "Record<string, number>")]
    pub pertes: std::collections::BTreeMap<String, i64>,
    #[ts(type = "number")]
    pub perte_autre: i64,
    #[ts(type = "number")]
    pub plancher: i64,
}

/// D1139 : la réputation du colon change de `delta` points (`motif` : la tâche, ou le motif du casier) ; le journal le dit.
pub fn reputation(etat: &mut EtatBase, motif: &str, delta: i64, instant: i64) {
    if delta == 0 {
        return;
    }
    let plancher = etat.donnees().capitale.reputation.plancher;
    let avant = etat.reputation;
    etat.reputation = (etat.reputation + delta).max(plancher);
    let change = etat.reputation - avant;
    if change != 0 {
        let note = crate::journal::Evenement::Reputation {
            motif: motif.to_string(),
            points: change,
        };
        crate::journal::noter(etat, instant, note);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesInspection {
    /// Une inspection de la base possible par période, avec ces chances.
    #[ts(type = "number")]
    pub periode_s: i64,
    pub chance_pct: f64,
    /// L'amende quand on trouve quelque chose d'interdit.
    #[ts(type = "number")]
    pub amende_tx: i64,
    /// Ce qu'on peut jeter dans la nature : les déchets.
    pub dechets: Vec<String>,
    /// Les déchets que laisse supposer 1 kg vendu : de roche brute, de minerai raffiné (D658).
    pub taux_roche: f64,
    pub taux_raffine: f64,
    /// L'écart toléré avant l'amende, en % des déchets attendus.
    pub tolerance_pct: f64,
    /// L'amende par kg de déchets manquant, et au moins.
    pub amende_kg_tx: f64,
    #[ts(type = "number")]
    pub amende_dechets_min_tx: i64,
}

/// La police de Teide (D672).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesPolice {
    /// Les chances qu'elle prenne en chasse une flotte repérée par les Superviseurs.
    pub chance_pct: f64,
    /// Elle part de la Capitale ce temps avant que la flotte se pose à sa base.
    #[ts(type = "number")]
    pub preavis_s: i64,
    /// Sa vitesse (unités de carte par seconde ; 90 unités = 1 km).
    pub vitesse_u_s: f64,
    #[ts(type = "number")]
    pub amende_tx: i64,
}

/// Une ligne du casier (D657) : quand, pourquoi (« camp », « police », « contrebande », « dechets »),
/// et l'amende.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Infraction {
    #[ts(type = "number")]
    pub instant: i64,
    pub motif: String,
    #[ts(type = "number")]
    pub amende_tx: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheHautFait {
    pub id: String,
    /// Décerné seulement par l'équipe d'animation.
    #[serde(default)]
    pub equipe: bool,
    /// D990 : décerné par le jeu, selon les seuils de `[badges]`.
    #[serde(default)]
    pub auto: bool,
    /// D990 : qui ne se décerne plus ; ceux qui l'ont le gardent (et gagnent Vintage).
    #[serde(default)]
    pub retire: bool,
    /// D1740 : caché ; tant qu'on ne l'a pas, on n'en voit que l'indice.
    #[serde(default)]
    pub cache: bool,
    /// D1740 : ce qu'il compte dans la base (`badges.rs`), et ses seuils : un seul, ou bronze, argent et or.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub mesure: Option<crate::badges::MesureBadge>,
    #[serde(default)]
    pub seuils: Vec<f64>,
}

impl FicheHautFait {
    /// Le plus haut métal : 3 (or) pour un badge à paliers, 0 pour un autre.
    pub fn niveau_max(&self) -> u8 {
        if self.seuils.len() > 1 {
            self.seuils.len() as u8
        } else {
            0
        }
    }
}

/// D990 (Preda, N10) : les seuils des hauts faits automatiques. PROVISOIRE (Q-K188).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesBadges {
    /// Blabla : les messages envoyés sur le Canal Radio.
    pub blabla_messages: u32,
    /// Anniversaire : l'âge du compte, en jours réels.
    pub anniversaire_j: u32,
    /// Nocturne : une action entre ces heures réelles (heure du Tiki Bar, `decalage_h`).
    pub nocturne_de_h: i64,
    pub nocturne_a_h: i64,
    /// Général : les hauts faits et les cadeaux reçus.
    pub general: usize,
    /// D994 : Galérien, une flotte arrêtée par la marée (coincée au bord de l'eau) depuis au moins ce temps.
    #[ts(type = "number")]
    pub galerien_s: i64,
    /// D1740 : 1 337, la roche brute de l'Entrepôt au kilo près.
    pub roche_1337_kg: f64,
    /// D1740 : Grand air, le temps réel sans jouer.
    #[ts(type = "number")]
    pub grand_air_s: i64,
    /// D1748 : Encore cinq minutes, une action entre ces heures réelles.
    pub cinq_minutes_de_h: i64,
    pub cinq_minutes_a_h: i64,
    /// D1748 : Cent jours, l'âge du compte en jours réels.
    pub cent_jours_j: u32,
}

/// Ce que le serveur sait du colon et que la base ignore (D990).
#[derive(Debug, Clone, Copy, Default)]
pub struct Compteurs {
    /// Les messages envoyés sur le Canal Radio depuis toujours.
    pub messages: u32,
    /// L'âge du compte, en jours réels.
    pub anciennete_j: u32,
    /// L'instant réel (secondes depuis 1970, UTC) de l'action en cours.
    pub reel: i64,
    /// D1740 : les secondes réelles depuis sa dernière action.
    pub absence_s: i64,
    /// D1748 : il a mis la musique du jeu à zéro, dans les réglages de son compte.
    pub sans_musique: bool,
}

/// D990 : décerne les hauts faits automatiques que le colon vient de mériter. Rend ceux qui sont nouveaux.
pub fn hauts_faits_auto(
    d: &Donnees,
    etat: &mut EtatBase,
    compteurs: Compteurs,
    instant: i64,
) -> Vec<String> {
    let r = &d.capitale.badges;
    let heure = crate::heure::heure_paris(compteurs.reel);
    let retires = |etat: &EtatBase| {
        etat.hauts_faits.iter().any(|h| {
            d.capitale
                .hauts_faits
                .iter()
                .any(|f| f.id == h.id && f.retire)
        })
    };
    let mut nouveaux = Vec::new();
    let mut donner = |etat: &mut EtatBase, id: &str, merite: bool| {
        if merite && accorder(d, etat, id, instant) {
            nouveaux.push(id.to_string());
        }
    };
    donner(etat, "blabla", compteurs.messages >= r.blabla_messages);
    donner(
        etat,
        "anniversaire",
        compteurs.anciennete_j >= r.anniversaire_j,
    );
    let nocturne = compteurs.reel > 0 && (r.nocturne_de_h..r.nocturne_a_h).contains(&heure);
    donner(etat, "nocturne", nocturne);
    let vintage = retires(etat);
    donner(etat, "vintage", vintage);
    // Les bases d'avant D990 n'ont pas le total : la liste des cadeaux, au moins.
    let cadeaux = (etat.cadeaux_total as usize).max(etat.cadeaux.len());
    let galerien = etat.flottes.iter().any(|f| {
        f.trajet
            .as_ref()
            .and_then(|t| t.maree)
            .is_some_and(|m| instant - m >= r.galerien_s)
    });
    donner(etat, "galerien", galerien);
    // D1740 : les badges cachés de la date (à Paris), de l'absence et des 1 337 kg.
    let date = (compteurs.reel > 0).then(|| crate::heure::mois_et_jour(compteurs.reel));
    let treve = matches!(date, Some((12, 24 | 25)));
    donner(etat, "pas_de_treve", treve);
    donner(etat, "bonne_annee", date == Some((1, 1)));
    donner(etat, "grand_air", compteurs.absence_s >= r.grand_air_s);
    let roche_kg = etat.stock("roche_brute") * d.poids_kg("roche_brute");
    donner(
        etat,
        "nombre_1337",
        (roche_kg - r.roche_1337_kg).abs() < 0.5,
    );
    // D1748 : la nuit, les jours du calendrier (à Paris), le premier message et le portefeuille vide.
    let nuit = r.cinq_minutes_de_h..r.cinq_minutes_a_h;
    donner(
        etat,
        "cinq_minutes",
        compteurs.reel > 0 && nuit.contains(&heure),
    );
    let jour_semaine = crate::heure::jour_semaine(compteurs.reel);
    let vendredi_13 = matches!(date, Some((_, 13))) && jour_semaine == 5;
    donner(etat, "vendredi_13", vendredi_13);
    for (id, fete) in [
        ("diner_pour_un", (2, 14)),
        ("ca_n_existe_pas", (2, 29)),
        ("la_tarte", (3, 14)),
        ("poisson_d_avril", (4, 1)),
        ("jour_ferie", (5, 1)),
        ("des_bonbons", (10, 31)),
    ] {
        donner(etat, id, date == Some(fete));
    }
    donner(etat, "allo", compteurs.messages > 0);
    // Une colonie commence sans rien : seulement après une première vente.
    // D2006 : et pas pendant la prise en main, où Repair prend tout ce qu'on a.
    let ruine = etat.tutoriel >= crate::etat::TUTO_LIBRE && etat.tx == 0 && etat.ventes_tx > 0.0;
    donner(etat, "la_mite", ruine);
    // D1748 : les heures que ces badges portent dans leur texte, à la minute près.
    let minute = (compteurs.reel > 0).then(|| crate::heure::minute_paris(compteurs.reel));
    let entre = |de: i64, a: i64| minute.is_some_and(|m| (de..a).contains(&m));
    donner(
        etat,
        "lundi_matin",
        jour_semaine == 1 && entre(9 * 60, 10 * 60),
    );
    donner(etat, "des_miettes", entre(12 * 60 + 30, 13 * 60 + 30));
    donner(etat, "vingt_deux", entre(22 * 60 + 22, 22 * 60 + 23));
    // D1749 : l'heure de la prière (D415), et un Major au casier vierge.
    donner(etat, "dix_huit_heures", entre(18 * 60, 18 * 60 + 1));
    let vierge = etat.casier.is_empty() && !etat.hauts_faits.iter().any(|h| h.id == "aureole");
    let aureole = vierge && crate::vue::grade(etat) == crate::vue::Grade::Major;
    donner(etat, "aureole", aureole);
    donner(etat, "cent_jours", compteurs.anciennete_j >= r.cent_jours_j);
    donner(etat, "en_sourdine", compteurs.sans_musique);
    // D1748 : Introuvable et Sous le canapé, les nombres de leur texte.
    let ferraille_kg = etat.stock("ferraille") * d.poids_kg("ferraille");
    donner(etat, "introuvable", (ferraille_kg - 404.0).abs() < 0.5);
    donner(etat, "sous_le_canape", etat.tx == 999_999);
    // Ceux qui se lisent sur un total de la base ; Général après eux, il les compte.
    nouveaux.extend(crate::badges::a_l_etat(d, etat, instant));
    if etat.hauts_faits.len() + cadeaux >= r.general && accorder(d, etat, "general", instant) {
        nouveaux.push("general".to_string());
    }
    nouveaux
}

/// Un haut fait obtenu, et quand.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HautFait {
    pub id: String,
    #[ts(type = "number")]
    pub instant: i64,
    /// D1740 : le métal d'un badge à paliers (1 bronze, 2 argent, 3 or) ; 0 : un badge sans palier.
    #[serde(default)]
    pub niveau: u8,
}

/// Décerne un haut fait (une seule fois) ; le Canal Radio le note. Rend vrai s'il est nouveau.
pub fn accorder(d: &Donnees, etat: &mut EtatBase, id: &str, instant: i64) -> bool {
    accorder_niveau(d, etat, id, 1, instant)
}

/// D1740 : décerne un haut fait à ce métal. Un badge à paliers déjà obtenu change de métal, vers le haut seulement ; les
/// autres n'ont pas de métal. Rend vrai s'il y a du nouveau.
pub fn accorder_niveau(
    d: &Donnees,
    etat: &mut EtatBase,
    id: &str,
    niveau: u8,
    instant: i64,
) -> bool {
    // D990 : un haut fait retiré ne se décerne plus.
    let fiche = d.capitale.hauts_faits.iter().find(|h| h.id == id);
    let Some(fiche) = fiche.filter(|h| !h.retire) else {
        return false;
    };
    let niveau = niveau.max(1).min(fiche.niveau_max());
    match etat.hauts_faits.iter().position(|h| h.id == id) {
        Some(rang) if etat.hauts_faits[rang].niveau >= niveau => return false,
        // Il revient en tête des plus récents.
        Some(rang) => {
            etat.hauts_faits.remove(rang);
        }
        None => {}
    }
    etat.hauts_faits.push(HautFait {
        id: id.to_string(),
        instant,
        niveau,
    });
    let note = crate::journal::Evenement::HautFait {
        id: id.to_string(),
        niveau,
    };
    crate::journal::noter(etat, instant, note);
    true
}

/// D1740 : l'équipe reprend un haut fait donné par erreur. Rend faux si le colon ne l'avait pas.
pub fn retirer(etat: &mut EtatBase, id: &str) -> bool {
    let avant = etat.hauts_faits.len();
    etat.hauts_faits.retain(|h| h.id != id);
    etat.hauts_faits.len() < avant
}

/// Inscrit une infraction au casier (les 50 dernières sont gardées).
pub fn inscrire(etat: &mut EtatBase, motif: &str, amende_tx: i64, instant: i64) {
    etat.casier.push(Infraction {
        instant,
        motif: motif.to_string(),
        amende_tx,
    });
    let trop = etat.casier.len().saturating_sub(50);
    etat.casier.drain(..trop);
    // D1139 : se faire prendre coûte de la réputation.
    let r = &etat.donnees().capitale.reputation;
    let perte = r.pertes.get(motif).copied().unwrap_or(r.perte_autre);
    reputation(etat, motif, -perte, instant);
}

/// Les déchets que laisse supposer une vente de minerai à un acheteur de Teide (D658), en kg.
pub fn dechets_attendus(d: &Donnees, objet: &str, quantite: f64) -> f64 {
    let r = &d.capitale.inspection;
    let Some(fiche) = d.objet(objet) else {
        return 0.0;
    };
    if r.dechets.iter().any(|x| x == objet) {
        return 0.0;
    }
    let kg = if fiche.vrac {
        quantite
    } else {
        quantite * fiche.poids_kg
    };
    match fiche.categorie.as_str() {
        "roche" => kg * r.taux_roche,
        "ressource" => kg * r.taux_raffine,
        _ => 0.0,
    }
}

/// Les kg de déchets que couvre un reçu du marché noir (« recu_dechets_500 » : 500 kg), D670.
pub fn recu_kg(objet: &str) -> Option<f64> {
    objet.strip_prefix("recu_dechets_")?.parse().ok()
}

/// Les articles que le régime interdit (D638).
fn interdits(d: &Donnees) -> Vec<String> {
    d.marche_noir
        .articles
        .iter()
        .filter(|a| a.prohibe)
        .map(|a| a.objet.clone())
        .collect()
}

/// Les déchets encore à la base, en kg (l'Entrepôt et les stocks des bâtiments).
fn dechets_a_la_base(d: &Donnees, etat: &EtatBase) -> f64 {
    let r = &d.capitale.inspection;
    etat.entrepot
        .iter()
        .filter(|(cle, _)| {
            let nom = cle.rsplit(':').next().unwrap_or(cle);
            r.dechets.iter().any(|x| x == nom)
        })
        .map(|(_, q)| q)
        .sum()
}

/// Les inspections de la base entre `depuis` (exclu) et `maintenant` (D657) : une chance par période,
/// le même tirage à chaque calcul.
pub fn controler(d: &Donnees, etat: &mut EtatBase, depuis: i64, maintenant: i64) {
    let r = &d.capitale.inspection;
    if r.periode_s <= 0 || etat.tutoriel < crate::etat::TUTO_LIBRE || maintenant <= depuis {
        return;
    }
    let p = etat.position(d);
    let graine = (p[0] as usize).wrapping_mul(31) ^ (p[1] as usize);
    for k in (depuis.div_euclid(r.periode_s) + 1)..=maintenant.div_euclid(r.periode_s) {
        if crate::flottes::tirage(k, "inspection_base", graine) < r.chance_pct {
            inspecter_base(d, etat, k * r.periode_s);
        }
    }
}

/// La Capitale fouille la base (D657, D658, D670) : la contrebande de l'Entrepôt est saisie, puis le
/// contrôleur fait le compte des déchets.
pub fn inspecter_base(d: &Donnees, etat: &mut EtatBase, instant: i64) {
    let r = &d.capitale.inspection;
    let mut saisi = BTreeMap::new();
    for o in interdits(d) {
        let q = etat.stock(&o);
        if q > 0.0 {
            etat.ajouter(&o, -q);
            saisi.insert(o, q);
        }
    }
    // Les reçus de déchets traités sont déposés : ils comptent comme des factures.
    let recus: Vec<(String, f64)> = etat
        .entrepot
        .iter()
        .filter_map(|(o, &q)| recu_kg(o).map(|kg| (o.clone(), q * kg)))
        .collect();
    let recus_kg: f64 = recus.iter().map(|(_, kg)| kg).sum();
    for (o, _) in &recus {
        etat.entrepot.remove(o);
    }
    let en_stock = dechets_a_la_base(d, etat);
    let attendus = etat.dechets_attendus_kg;
    let justifies = en_stock + etat.dechets_factures_kg + recus_kg;
    let manque = (attendus - justifies).max(0.0);
    let manque_kg = if manque > 1.0 && manque > attendus * r.tolerance_pct / 100.0 {
        manque
    } else {
        0.0
    };
    // Ce qui reste à la base devra encore être justifié la prochaine fois.
    etat.dechets_attendus_kg = en_stock;
    etat.dechets_factures_kg = 0.0;
    let mut amende_tx = 0;
    if !saisi.is_empty() {
        let a = r.amende_tx.min(etat.tx.max(0));
        etat.tx -= a;
        amende_tx += a;
        inscrire(etat, "contrebande", a, instant);
        accorder(d, etat, "contrebandier", instant);
    }
    if manque_kg > 0.0 {
        let voulu = ((manque_kg * r.amende_kg_tx).ceil() as i64).max(r.amende_dechets_min_tx);
        let a = voulu.min(etat.tx.max(0));
        etat.tx -= a;
        amende_tx += a;
        inscrire(etat, "dechets", a, instant);
    }
    crate::transactions::relever(etat, instant, "amende", None);
    crate::tresor::percevoir(etat, amende_tx);
    let note = crate::journal::Evenement::InspectionBase {
        saisi,
        manque_kg: manque_kg.round(),
        amende_tx,
    };
    crate::journal::noter(etat, instant, note);
}

/// La police de Teide et une flotte repérée par les Superviseurs qui se pose à sa base à `arrivee`
/// (D672) : parfois elle la prend en chasse, depuis la Capitale. Rattrapée avant de se poser : la
/// contrebande est saisie, avec une amende.
pub fn poursuivre(d: &Donnees, etat: &mut EtatBase, rang: usize, arrivee: i64) {
    let r = &d.capitale.police;
    if rang >= etat.flottes.len() || crate::flottes::tirage(arrivee, "police", rang) >= r.chance_pct
    {
        return;
    }
    let depart = arrivee - r.preavis_s;
    let loin = crate::trajets::distance(d.carte.capitale, etat.position(d));
    let rattrape = depart + (loin / r.vitesse_u_s.max(0.01)).ceil() as i64;
    let semee = rattrape > arrivee;
    let note = crate::journal::Evenement::PoliceEnChasse { flotte: rang };
    crate::journal::noter(etat, depart, note);
    let mut saisi = BTreeMap::new();
    let mut amende_tx = 0;
    if !semee {
        let f = &mut etat.flottes[rang];
        for o in interdits(d) {
            if let Some(q) = f.soute.remove(&o) {
                saisi.insert(o, q);
            }
        }
        amende_tx = r.amende_tx.min(etat.tx.max(0));
        etat.tx -= amende_tx;
        crate::transactions::relever(etat, rattrape, "amende", None);
        crate::tresor::percevoir(etat, amende_tx);
        inscrire(etat, "police", amende_tx, rattrape);
    }
    let note = crate::journal::Evenement::Poursuite {
        flotte: rang,
        semee,
        saisi,
        amende_tx,
    };
    crate::journal::noter(etat, rattrape.min(arrivee), note);
}

/// Faire enlever ses déchets par le Centre de recyclage (D664) : ceux de l'Entrepôt (un camion à
/// payer, la course de la Métropole), ou ceux d'une flotte arrêtée dans une Métropole de Teide (sans
/// course). Le prix au kg est payé ; la facture compte pour le contrôleur.
pub fn enlever(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: Option<usize>,
    maintenant: i64,
) -> Result<i64, Refus> {
    if etat.tutoriel < crate::etat::TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    let (kg, course) = match flotte {
        Some(n) => {
            let f = etat.flottes.get(n).ok_or(Refus::EmplacementVide)?;
            if f.trajet.is_some() || !d.carte.villes.values().any(|l| f.est_a(d, *l)) {
                return Err(Refus::PasSurPlace);
            }
            let kg: f64 = d
                .recyclage
                .enleve
                .iter()
                .filter_map(|o| f.soute.get(o))
                .sum();
            (kg, 0)
        }
        None => {
            let kg: f64 = d.recyclage.enleve.iter().map(|o| etat.stock(o)).sum();
            let ville = d.ville(&etat.metropole).unwrap_or_else(|| d.ville_proche());
            (kg, crate::actions::frais_port(d, etat, ville.course_tx))
        }
    };
    if kg <= 0.0 {
        return Err(Refus::RienAEnlever);
    }
    // D750 : ce que le joueur paie est arrondi au TX inférieur.
    let cout = (kg * d.recyclage.enlevement_kg_tx + 1e-9).floor() as i64 + course;
    if etat.tx < cout {
        return Err(Refus::TxInsuffisants);
    }
    match flotte {
        Some(n) => {
            for o in &d.recyclage.enleve {
                etat.flottes[n].soute.remove(o);
            }
        }
        None => {
            for o in d.recyclage.enleve.clone() {
                let q = etat.stock(&o);
                etat.ajouter(&o, -q);
            }
        }
    }
    etat.tx -= cout;
    crate::tresor::percevoir(etat, cout);
    etat.dechets_factures_kg += kg;
    let note = crate::journal::Evenement::DechetsEnleves { kg, tx: cout };
    crate::journal::noter(etat, maintenant, note);
    Ok(cout)
}

/// Vrai si la flotte est arrêtée dans une Métropole de la planète ou à la Capitale.
fn en_ville(d: &Donnees, f: &crate::flottes::Flotte) -> bool {
    d.carte.villes.values().any(|l| f.est_a(d, *l)) || f.est_a(d, d.carte.capitale)
}

/// Vrai si la flotte est arrêtée loin de la base et des villes.
pub fn dans_la_nature(d: &Donnees, etat: &EtatBase, flotte: usize) -> bool {
    let base = etat.position(d);
    etat.flottes
        .get(flotte)
        .is_some_and(|f| !en_ville(d, f) && !f.est_a(d, base))
}

/// Jeter les déchets de la soute dans la nature (D640) : seulement loin de la base et des villes.
pub fn jeter(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: usize,
    maintenant: i64,
) -> Result<(), Refus> {
    let base = etat.position(d);
    let f = etat.flottes.get(flotte).ok_or(Refus::EmplacementVide)?;
    if f.vaisseaux.is_empty() || f.trajet.is_some() || f.saut.is_some() {
        return Err(Refus::FlotteEnRoute);
    }
    if en_ville(d, f) || f.est_a(d, base) {
        return Err(Refus::DemandeInvalide);
    }
    let f = &mut etat.flottes[flotte];
    let jetes: f64 = d
        .capitale
        .inspection
        .dechets
        .iter()
        .filter_map(|o| f.soute.remove(o))
        .sum();
    if jetes <= 0.0 {
        return Err(Refus::EmplacementVide);
    }
    accorder(d, etat, "pollueur", maintenant);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;
    use crate::flottes::{Flotte, Vaisseau};

    /// D1181 : la prime d'une désinfection se partage selon l'infection enlevée, sans dépasser la prime.
    #[test]
    fn la_prime_de_desinfection_se_partage() {
        let d = donnees();
        let r = &d.capitale.desinfection;
        assert_eq!(r.prime("superviseur:3"), r.superviseur_tx);
        assert_eq!(r.prime("metropole:port_selene"), r.metropole_tx);
        assert_eq!(r.prime("capitale"), r.capitale_tx);
        let parts = partager(1000, &[("a", 60.0), ("b", 30.0), ("c", 10.0)]);
        assert_eq!(
            parts.iter().map(|p| p.2).collect::<Vec<_>>(),
            vec![600, 300, 100]
        );
        let parts = partager(1000, &[("a", 1.0), ("b", 1.0), ("c", 1.0)]);
        assert!(parts.iter().map(|p| p.2).sum::<i64>() <= 1000);
        assert!(partager(1000, &[("a", 0.0)]).iter().all(|p| p.2 == 0));
    }

    /// D1181 : une flotte trop faible entame l'infection d'une structure ; la suivante repart de ce qui reste.
    #[test]
    fn l_infection_se_reduit_par_morceaux() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        let lieu = crate::superviseurs::structures(d)
            .into_iter()
            .find(|(id, _)| id == crate::superviseurs::CAPITALE)
            .unwrap()
            .1;
        let mut flotte = Flotte::vide(lieu);
        let mut v = Vaisseau::d_usine(d, "buggy");
        v.equipements.push("veh_combat".into());
        v.contenus.insert(
            "veh_combat".into(),
            [(crate::armes::VIEUX_STOCK.to_string(), 2.0)].into(),
        );
        flotte.vaisseaux.push(v);
        crate::combat::armer_essai(d, &mut flotte);
        etat.flottes.push(flotte);
        let (enleve, gagne) = crate::superviseurs::desinfecter(
            d,
            &mut etat,
            0,
            crate::superviseurs::CAPITALE,
            1_000,
            100.0,
        )
        .unwrap();
        assert!(!gagne, "un seul Buggy ne vient pas à bout de la horde");
        assert!(enleve > 0.0 && enleve < 100.0, "{enleve}");
        // Une infection presque enlevée se termine plus facilement.
        let mut frais = etat.clone();
        for v in &mut frais.flottes[0].vaisseaux {
            v.degats_pct = 0.0;
        }
        let (fin, _) = crate::superviseurs::desinfecter(
            d,
            &mut frais,
            0,
            crate::superviseurs::CAPITALE,
            2_000,
            1.0,
        )
        .unwrap();
        assert!(fin <= 1.0 + 1e-9, "{fin}");
    }

    /// D1139 : une tâche rapporte de la réputation, chaque prise au casier en coûte selon son motif, jusqu'au plancher.
    #[test]
    fn la_reputation_monte_par_les_taches_et_baisse_au_casier() {
        let d = donnees();
        let r = &d.capitale.reputation;
        let mut etat = EtatBase::neuve(0);
        assert_eq!(etat.reputation, 0);
        reputation(&mut etat, "feu", r.feu, 10);
        assert_eq!(etat.reputation, r.feu);
        inscrire(&mut etat, "camp", 100, 20);
        assert_eq!(etat.reputation, r.feu - r.pertes["camp"]);
        inscrire(&mut etat, "autre_chose", 0, 30);
        assert_eq!(etat.reputation, r.feu - r.pertes["camp"] - r.perte_autre);
        assert!(etat.journal.iter().any(|m| matches!(&m.quoi, crate::journal::Evenement::Reputation { motif, .. } if motif == "camp")));
        for k in 0..100 {
            inscrire(&mut etat, "police", 0, 40 + k);
        }
        assert_eq!(etat.reputation, r.plancher);
    }

    /// D990 : les hauts faits automatiques, chacun à son seuil, une fois.
    #[test]
    fn les_hauts_faits_automatiques_tombent_a_leur_seuil() {
        let d = donnees();
        let r = &d.capitale.badges;
        let mut etat = EtatBase::neuve(0);
        // 12 h réelles à Paris (11 h UTC) : pas Nocturne.
        let midi = 1_797_206_400 + 11 * 3600;
        let mut c = Compteurs {
            messages: r.blabla_messages - 1,
            anciennete_j: r.anniversaire_j - 1,
            reel: midi,
            absence_s: 0,
            sans_musique: false,
        };
        // À un jour de l'anniversaire, les cent jours sont passés depuis longtemps.
        assert_eq!(
            hauts_faits_auto(d, &mut etat, c, 10),
            vec!["allo", "cent_jours"]
        );
        c.messages += 1;
        c.anciennete_j += 1;
        // 6 h à Paris (5 h UTC) : Nocturne.
        c.reel = 1_797_206_400 + 5 * 3600;
        let nouveaux = hauts_faits_auto(d, &mut etat, c, 20);
        assert_eq!(nouveaux, vec!["blabla", "anniversaire", "nocturne"]);
        assert!(hauts_faits_auto(d, &mut etat, c, 30).is_empty());
        // Général : hauts faits et cadeaux reçus ensemble.
        for i in 0..r.general {
            crate::tiki::recevoir(&mut etat, "fleurs", &format!("c{i}"), 40);
        }
        // D1748 : autant de cadeaux, c'est aussi L'étagère.
        assert_eq!(
            hauts_faits_auto(d, &mut etat, c, 50),
            vec!["etagere", "general"]
        );
        // D994 : Galérien, une flotte coincée par la marée depuis assez longtemps.
        let mut f = crate::flottes::Flotte::vide([0.0, 0.0]);
        f.trajet = Some(crate::flottes::Trajet {
            points: vec![],
            depart: 0,
            arrivee: 100,
            barrage: None,
            attaque: None,
            front: None,
            vers: vec![],
            equipe: vec![],
            elan: None,
            elans: Vec::new(),
            marche_u: 0.0,
            dangers: vec![],
            carburant: None,
            maree: Some(60),
        });
        etat.flottes.push(f);
        assert!(hauts_faits_auto(d, &mut etat, c, 60 + r.galerien_s - 1).is_empty());
        assert_eq!(
            hauts_faits_auto(d, &mut etat, c, 60 + r.galerien_s),
            vec!["galerien"]
        );
        // L'équipe d'animation décerne les autres ; un haut fait automatique reste au jeu.
        assert!(d
            .capitale
            .hauts_faits
            .iter()
            .filter(|h| h.auto)
            .all(|h| !h.equipe));
    }

    fn flotte_a(etat: &mut EtatBase, point: crate::donnees::Point) {
        let d = donnees();
        let mut f = Flotte::vide(point);
        f.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        etat.flottes = vec![f];
    }

    #[test]
    fn l_inspection_de_la_base_saisit_et_compte_les_dechets() {
        let d = donnees();
        let r = &d.capitale.inspection;
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        etat.tx = 10_000;
        etat.ajouter("aliarium", 20.0);
        etat.ajouter("scories", 100.0);
        // Des ventes qui laissent supposer 400 kg de déchets ; 100 en stock, 200 enlevés, 100 en reçu.
        etat.dechets_attendus_kg = 400.0;
        etat.dechets_factures_kg = 200.0;
        etat.ajouter("recu_dechets_100", 1.0);
        inspecter_base(d, &mut etat, 50);
        assert_eq!(etat.stock("aliarium"), 0.0);
        assert_eq!(etat.stock("recu_dechets_100"), 0.0);
        assert_eq!(etat.tx, 10_000 - r.amende_tx);
        assert_eq!(etat.casier.len(), 1);
        assert_eq!(etat.casier[0].motif, "contrebande");
        // Les 100 kg encore là devront être justifiés la prochaine fois.
        assert_eq!(etat.dechets_attendus_kg, 100.0);
        // Il en manque : amende et casier.
        etat.dechets_attendus_kg += 500.0;
        etat.ajouter("scories", -100.0);
        let avant = etat.tx;
        inspecter_base(d, &mut etat, 60);
        let voulu = ((600.0 * r.amende_kg_tx).ceil() as i64).max(r.amende_dechets_min_tx);
        assert_eq!(avant - etat.tx, voulu);
        assert_eq!(etat.casier.last().unwrap().motif, "dechets");
        // La vente de minerai fait attendre des déchets.
        assert!(dechets_attendus(d, "ferrite", 100.0) > 0.0);
        assert_eq!(dechets_attendus(d, "scories", 100.0), 0.0);
        assert_eq!(recu_kg("recu_dechets_500"), Some(500.0));
    }

    #[test]
    fn la_police_rattrape_ou_se_fait_semer() {
        let d = donnees();
        let p = &d.capitale.police;
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        etat.tx = 5_000;
        let base = etat.position(d);
        flotte_a(&mut etat, base);
        etat.flottes[0].soute.insert("aliarium".into(), 30.0);
        let arrivee = (0..100_000)
            .find(|&t| crate::flottes::tirage(t, "police", 0) < p.chance_pct)
            .unwrap();
        poursuivre(d, &mut etat, 0, arrivee);
        let loin = crate::trajets::distance(d.carte.capitale, base);
        let semee = (loin / p.vitesse_u_s).ceil() > p.preavis_s as f64;
        assert_eq!(etat.flottes[0].soute.contains_key("aliarium"), semee);
        assert_eq!(etat.casier.is_empty(), semee);
        assert!(etat
            .journal
            .iter()
            .any(|m| matches!(m.quoi, crate::journal::Evenement::Poursuite { .. })));
    }

    #[test]
    fn le_recyclage_enleve_les_dechets_contre_une_facture() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        etat.tx = 1_000;
        assert_eq!(enlever(d, &mut etat, None, 10), Err(Refus::RienAEnlever));
        etat.ajouter("scories", 200.0);
        enlever(d, &mut etat, None, 10).unwrap();
        assert_eq!(etat.stock("scories"), 0.0);
        assert_eq!(etat.dechets_factures_kg, 200.0);
        assert!(etat.tx < 1_000);
    }

    #[test]
    fn jeter_ses_dechets_dans_la_nature_vaut_un_haut_fait() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        let base = etat.position(d);
        flotte_a(&mut etat, base);
        etat.flottes[0].soute.insert("scories".into(), 50.0);
        // Pas à la base.
        assert_eq!(jeter(d, &mut etat, 0, 10), Err(Refus::DemandeInvalide));
        etat.flottes[0].position = [base[0] + 2000.0, base[1] + 500.0];
        jeter(d, &mut etat, 0, 10).unwrap();
        assert!(etat.flottes[0].soute.is_empty());
        assert_eq!(etat.hauts_faits.len(), 1);
        // Une seule fois.
        etat.flottes[0].soute.insert("ferraille".into(), 5.0);
        jeter(d, &mut etat, 0, 20).unwrap();
        assert_eq!(etat.hauts_faits.len(), 1);
    }
}
