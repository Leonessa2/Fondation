//! Ce qu'on relève sur chaque base : une mesure par jour (à minuit UTC), les refus, ce qui bloque, les jalons.

use std::collections::BTreeMap;

use moteur::bilan;
use moteur::donnees::Donnees;
use moteur::etat::EtatBase;
use moteur::types::IdBatiment;
use serde::Serialize;

/// Une mesure.
#[derive(Debug, Clone, Serialize)]
pub struct Mesure {
    pub jour: f64,
    pub tx: i64,
    /// Somme des niveaux des bâtiments (le « niveau de la base », D750).
    pub niveau: u32,
    pub points: i64,
    /// TX encaissés par les ventes depuis l'arrivée (brut, avant taxe).
    pub ventes: f64,
    /// Roches extraites par heure, et minerai raffiné par heure.
    pub roches_h: f64,
    pub raffinage_h: f64,
    pub etat_pct: f64,
    pub degats_pct: f64,
    /// Énergie demandée et produite (MW).
    pub demande_mw: f64,
    pub production_mw: f64,
    pub entrepot_pct: f64,
    pub cpu_utilise: f64,
    pub cpu_total: f64,
    pub robots: usize,
    pub lingots: f64,
    pub plaques: f64,
    /// Le niveau le plus haut d'un bâtiment.
    pub niveau_max: u32,
}

pub struct Suivi {
    pub connexions: u32,
    pub serie: Vec<Mesure>,
    pub refus: BTreeMap<String, u32>,
    /// À chaque connexion, la première raison qui empêche l'amélioration la plus utile.
    pub blocages: BTreeMap<String, u32>,
    /// Le jour (décimal) où la base a franchi un cap pour la première fois.
    pub jalons: BTreeMap<String, f64>,
    /// Les vagues de l'Essaim subies, et combien ont été perdues (un bâtiment corrompu, des dégâts).
    pub vagues: u32,
    pub vagues_perdues: u32,
    /// D929 : les connexions où l'Excavation était déjà pleine (arrêtée) à l'arrivée du joueur (D887, Q-K145).
    pub excavation_pleine: u32,
    /// D930 : les connexions où une ligne de la Centrale était à court de combustible à l'arrivée (Q-K139).
    pub centrale_a_sec: u32,
    derniere_vague: i64,
    /// Les gestes réussis, par nom, et l'heure de chaque décision (un geste qui n'est pas de l'entretien courant).
    pub gestes: BTreeMap<String, u32>,
    pub decisions: Vec<i64>,
}

/// Le nom d'un geste, comme dans `Action`.
pub fn nom_geste(action: &moteur::actions::Action) -> String {
    let texte = format!("{action:?}");
    let fin = texte
        .find(|c: char| !c.is_alphanumeric())
        .unwrap_or(texte.len());
    texte[..fin].to_string()
}

/// L'entretien courant : il ne compte pas comme une décision.
const ROUTINE: [&str; 8] = [
    "Vider",
    "Charger",
    "ChargerMunitions",
    "VendreLot",
    "ReglerPuissance",
    "AjouterCombustible",
    "RepartirChargement",
    "Decharger",
];

/// Les caps du niveau de la base relevés dans les jalons.
pub const CAPS_NIVEAU: [u32; 7] = [10, 20, 30, 50, 75, 100, 150];

impl Suivi {
    pub fn nouveau() -> Suivi {
        Suivi {
            connexions: 0,
            serie: Vec::new(),
            refus: BTreeMap::new(),
            blocages: BTreeMap::new(),
            jalons: BTreeMap::new(),
            vagues: 0,
            vagues_perdues: 0,
            excavation_pleine: 0,
            centrale_a_sec: 0,
            derniere_vague: i64::MIN,
            gestes: BTreeMap::new(),
            decisions: Vec::new(),
        }
    }

    pub fn geste(&mut self, action: &moteur::actions::Action, t: i64) {
        let nom = nom_geste(action);
        if !ROUTINE.contains(&nom.as_str()) {
            self.decisions.push(t);
        }
        *self.gestes.entry(nom).or_insert(0) += 1;
    }

    pub fn refus(&mut self, cle: String) {
        *self.refus.entry(cle).or_insert(0) += 1;
    }

    pub fn blocage(&mut self, cle: String) {
        *self.blocages.entry(cle).or_insert(0) += 1;
    }

    fn jalon(&mut self, cle: String, jour: f64) {
        self.jalons.entry(cle).or_insert(jour);
    }

    /// Relève l'état de la base. `connexion` : mesure prise en fin de connexion (elle ne compte que pour
    /// les jalons) ; sinon, la mesure quotidienne.
    pub fn mesurer(&mut self, d: &Donnees, etat: &EtatBase, t: i64, debut: i64, connexion: bool) {
        let jour = (t - debut) as f64 / 86_400.0;
        for message in &etat.journal {
            if message.instant > self.derniere_vague {
                if let moteur::journal::Evenement::Vague { repoussee, .. } = &message.quoi {
                    self.vagues += 1;
                    if !repoussee {
                        self.vagues_perdues += 1;
                    }
                    self.derniere_vague = message.instant;
                }
            }
        }
        let niveau = etat.niveau_base();
        for cap in CAPS_NIVEAU {
            if niveau >= cap {
                self.jalon(format!("niveau {cap}"), jour);
            }
        }
        let niveau_max = etat.batiments.values().map(|b| b.niveau).max().unwrap_or(0);
        for cap in [2, 5, 10] {
            if niveau_max >= cap {
                self.jalon(format!("un bâtiment niveau {cap}"), jour);
            }
        }
        if moteur::vue::grade(etat) == moteur::vue::Grade::Major {
            self.jalon("Major".into(), jour);
        }
        if etat.installes.contains(&IdBatiment::Fonderie) {
            self.jalon("Fonderie".into(), jour);
        }
        if connexion {
            self.connexions += 1;
            return;
        }
        let b = bilan::calculer_avec(d, etat);
        let debit = |id: IdBatiment| b.machines.get(&id).map_or(0.0, |m| m.debit_h);
        self.serie.push(Mesure {
            jour,
            tx: etat.tx,
            niveau,
            points: moteur::vue::points(etat),
            ventes: etat.ventes_tx,
            roches_h: debit(IdBatiment::Foreuse),
            raffinage_h: debit(IdBatiment::Raffinerie),
            etat_pct: b.etat_base_pct,
            degats_pct: etat.degats_pct,
            demande_mw: b.demande_mw,
            production_mw: b.centrale.net_mw,
            entrepot_pct: 100.0 * b.entrepot_kg / b.entrepot_capacite_kg.max(1.0),
            cpu_utilise: b.cpu_utilise as f64,
            cpu_total: b.cpu_total as f64,
            robots: etat.foreuse.robots.len(),
            lingots: etat.stock("lingot_fer"),
            plaques: etat.stock("plaque"),
            niveau_max,
        });
    }
}
