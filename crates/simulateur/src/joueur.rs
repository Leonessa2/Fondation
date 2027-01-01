//! Un joueur automatique : à chaque connexion, il fait ce qu'un joueur sensé ferait, dans cet ordre.
//!
//! 1. Entretien : réparer les dégâts (Repair), purger un bâtiment corrompu, racheter des munitions.
//! 2. Exploration (si son profil le prévoit) : une sortie en Buggy avec Savanah, qui repère des points d'intérêt ;
//!    il va les récupérer (les épaves donnent des plaques, la seule source de plaques hors ligue Worker), puis rentre.
//! 3. Logistique : vider la Raffinerie et la Fonderie, les recharger, vendre le reste à Sellr en un lot, évacuer
//!    les déchets quand ils encombrent (ils servent de justificatif à l'inspection de la Capitale).
//! 4. Investissements, du plus rentable au moins rentable : robots miniers, androïdes (CPU), Fonderie (lingots),
//!    Centrale de génération I quand l'énergie manque, puis les améliorations utiles, puis les autres.
//!
//! Le joueur ne lit que ce que l'écran lui montrerait (l'état de sa base, les prix), et tout passe par
//! `actions::jouer` : il est refusé exactement comme un vrai joueur.

use std::collections::BTreeMap;

use moteur::actions::{peut_ameliorer, Action, Materiau, Refus};
use moteur::bilan::{self, Bilan};
use moteur::donnees::Donnees;
use moteur::etat::EtatBase;
use moteur::stockage;
use moteur::temps::avancer_avec;
use moteur::types::{IdBatiment, Mode, Piece};

use crate::mesure::Suivi;
use crate::profils::Profil;

/// Les TX gardés de côté pour les imprévus (Repair, munitions).
pub const RESERVE_TX: i64 = 150;
/// D1318 : l'arme du Buggy pour les camps de bandits (il porte les familles Perçante et Normale), et ses munitions.
const TOURELLE_BUGGY: &str = "tourelle_percante_1";
const MUNITIONS_BUGGY: &str = "munitions_percante";
const CANON: &str = "tourelle_normale_1";
const MUNITIONS_CANON: &str = "munitions_normale";
/// Pas de temps pendant une sortie en Buggy (le joueur regarde l'écran).
const PAS_S: i64 = 20;

pub struct Joueur {
    pub profil: Profil,
    graine: u64,
    /// Le joueur a vu « Quais occupés » à sa dernière connexion.
    quais_pleins: bool,
    /// Combien de points d'intérêt il a récupérés, et ce qu'ils lui ont rapporté.
    pub trouvailles: u32,
    pub butin: BTreeMap<String, f64>,
    /// Le jour où certaines choses sont arrivées pour la première fois.
    pub premieres: BTreeMap<&'static str, i64>,
    /// D1520 : quand chaque but du carnet a été atteint.
    pub buts: BTreeMap<String, i64>,
    vagues_perdues_vues: u32,
    journal_vu: i64,
    /// D1316 : les événements de la carte qu'il a ramassés (ou tentés), et combien de camps de bandits il a pris.
    pris: std::collections::BTreeSet<String>,
    pub evenements: u32,
    pub camps: u32,
    /// D1319 : les raids entre planètes (src/raids.rs) : menés, minerai pillé, flottes perdues ; subis, perdu, tombée.
    pub dernier_raid: i64,
    pub raids: u32,
    pub pille_kg: f64,
    pub flottes_perdues: u32,
    pub subis: u32,
    pub perdu_kg: f64,
    pub tombee: u32,
    /// `--soiree` : pendant que sa flotte roule, il s'occupe de sa base, toutes les tant de minutes.
    pub tour_min: Option<f64>,
    prochain_tour: i64,
}

/// Les niveaux du Commandement dont le simulateur dit le jour (D1550 : à quand les ligues ?).
const COMMANDEMENT: [(u32, &str); 5] = [
    (4, "commandement_4"),
    (6, "commandement_6"),
    (8, "commandement_8"),
    (10, "commandement_10"),
    (14, "commandement_14"),
];

impl Joueur {
    pub fn nouveau(profil: Profil, rang: u64) -> Joueur {
        Joueur {
            profil,
            // D1335 : SIM_GRAINE (un entier) change les heures de connexion, pour mesurer l'écart d'une partie à l'autre.
            graine: 0x9E37_79B9_7F4A_7C15
                ^ (rang + 1).wrapping_mul(0xBF58_476D_1CE4_E5B9)
                ^ std::env::var("SIM_GRAINE")
                    .ok()
                    .and_then(|g| g.parse::<u64>().ok())
                    .map_or(0, |g| g.wrapping_mul(0x94D0_49BB_1331_11EB)),
            quais_pleins: false,
            trouvailles: 0,
            butin: BTreeMap::new(),
            premieres: BTreeMap::new(),
            buts: BTreeMap::new(),
            vagues_perdues_vues: 0,
            journal_vu: i64::MIN,
            pris: std::collections::BTreeSet::new(),
            evenements: 0,
            camps: 0,
            dernier_raid: i64::MIN / 2,
            raids: 0,
            pille_kg: 0.0,
            flottes_perdues: 0,
            subis: 0,
            perdu_kg: 0.0,
            tombee: 0,
            tour_min: None,
            prochain_tour: i64::MIN,
        }
    }

    /// Un nombre au hasard dans [0, 1), toujours le même d'un essai à l'autre.
    fn hasard(&mut self) -> f64 {
        self.graine ^= self.graine << 13;
        self.graine ^= self.graine >> 7;
        self.graine ^= self.graine << 17;
        (self.graine >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Les heures de connexion entre `debut` (un lundi, 0 h UTC) et `fin`.
    pub fn connexions(&mut self, debut: i64, fin: i64) -> Vec<i64> {
        let jours = (fin - debut) / 86_400;
        let mut heures = Vec::new();
        for j in 0..jours {
            let week_end = j % 7 >= 5;
            let liste = if week_end && !self.profil.week_end.is_empty() {
                self.profil.week_end.clone()
            } else if j % i64::from(self.profil.tous_les.max(1)) == 0 {
                self.profil.heures.clone()
            } else {
                Vec::new()
            };
            for h in liste {
                let ecart = (self.hasard() * 2.0 - 1.0) * self.profil.ecart_min * 60.0;
                // Heure de Paris en hiver : UTC + 1.
                let t = debut + j * 86_400 + ((h - 1.0) * 3600.0 + ecart).round() as i64;
                if t > debut && t < fin {
                    heures.push(t);
                }
            }
        }
        heures.sort_unstable();
        heures.dedup();
        heures
    }

    /// D1520 : les buts du carnet atteints, au moment où ils le sont.
    fn noter_carnet(&mut self, etat: &EtatBase, t: i64) {
        for but in &etat.carnet {
            self.buts.entry(but.clone()).or_insert(t);
        }
    }

    pub(crate) fn noter_premiere(&mut self, quoi: &'static str, t: i64) {
        self.premieres.entry(quoi).or_insert(t);
    }

    /// Un tour de sa base pendant que la flotte est en route.
    fn tour_en_route(&mut self, j: &mut Tentatives, etat: &mut EtatBase, t: i64) {
        let Some(minutes) = self.tour_min.filter(|_| t >= self.prochain_tour) else {
            return;
        };
        self.prochain_tour = t + (minutes * 60.0) as i64;
        crate::vrai::relire(etat, t);
        entretenir(j, etat, t);
        if self.profil.defense {
            defendre(j, etat, t, false, dose_trop_forte(j.d, etat, t));
            module_de_tir(j, etat, t);
        }
        repondre_a_l_imprevu(j, etat, t);
        suivre_le_carnet(j, etat, t);
        logistique(j, etat, t, self.profil.confort);
        j.quais_pleins = false;
        crate::vrai::preparer_le_saut(self, j, etat, t);
        j.reserve = self.profil.reserve_tx;
        let profil = self.profil.clone();
        investir(j, etat, t, self.quais_pleins, &profil);
        self.quais_pleins = j.quais_pleins;
        self.noter_carnet(etat, t);
    }

    /// Attend que la flotte arrive, sans oublier la base.
    fn voyager(&mut self, j: &mut Tentatives, etat: &mut EtatBase, mut t: i64, limite: i64) -> i64 {
        while t < limite
            && etat.flottes[0]
                .trajet
                .as_ref()
                .is_some_and(|tr| tr.arrivee > t)
        {
            t += PAS_S;
            avancer_avec(j.d, etat, t);
            // D2032 : prévenu d'un groupe de l'Essaim sur sa route, il passe au large.
            let vus = moteur::maraudes::reperees(j.d, etat, t);
            if vus
                .iter()
                .any(|v| v.flotte == 0 && v.contact.is_some() && !v.traque)
            {
                j.essai(etat, &Action::Contourner { flotte: 0 }, t, false);
            }
            self.tour_en_route(j, etat, t);
        }
        t
    }

    /// Une connexion : rend l'heure à laquelle le joueur se déconnecte.
    pub fn jouer(
        &mut self,
        d: &Donnees,
        etat: &mut EtatBase,
        debut: i64,
        suivi: &mut Suivi,
    ) -> i64 {
        let mut t = debut;
        let premiere = suivi.connexions == 0;
        let vague_perdue = suivi.vagues_perdues > self.vagues_perdues_vues;
        self.vagues_perdues_vues = suivi.vagues_perdues;
        crate::vrai::relire(etat, t);
        let mut j = Tentatives {
            d,
            suivi,
            quais_pleins: false,
            trace: std::env::var("SIM_TRACE").is_ok_and(|n| n == self.profil.nom),
            reserve: self.profil.reserve_tx,
            malin: self.profil.malin,
            vente_min: self.profil.vente_min,
        };
        if j.trace {
            for m in etat.journal.iter().filter(|m| m.instant > self.journal_vu) {
                eprintln!(
                    "    journal {:.2} : {:?}",
                    (m.instant - crate::DEBUT) as f64 / 86_400.0,
                    m.quoi
                );
            }
        }
        self.journal_vu = etat
            .journal
            .iter()
            .map(|m| m.instant)
            .max()
            .unwrap_or(self.journal_vu);
        if premiere {
            installer(&mut j, etat, t);
        }
        crate::vrai::preparer_le_saut(self, &mut j, etat, t);
        j.reserve = self.profil.reserve_tx;
        entretenir(&mut j, etat, t);
        if self.profil.defense {
            defendre(&mut j, etat, t, vague_perdue, dose_trop_forte(d, etat, t));
            module_de_tir(&mut j, etat, t);
        }
        if self.profil.explore {
            t = self.aller_a_ses_points(&mut j, etat, t);
            t = self.explorer(&mut j, etat, t);
            // D1316 (Preda, 19/12 : le joueur trouve du loot, nettoie les camps de pillards) : les événements de la
            // carte.
            t = self.ramasser_evenements(&mut j, etat, t);
        }
        repondre_a_l_imprevu(&mut j, etat, t);
        // D1550 : la ligue, dès qu'elle s'ouvre.
        if etat.niveau(IdBatiment::Commandement) >= d.ligues.niveau_commandement {
            if let (None, Some(ligue)) = (etat.ligue, self.profil.ligue) {
                if j.essai(etat, &Action::RejoindreLigue { ligue }, t, false) {
                    self.noter_premiere("ligue", t);
                }
            }
        }
        for (n, nom) in COMMANDEMENT {
            if etat.niveau(IdBatiment::Commandement) >= n {
                self.noter_premiere(nom, t);
            }
        }
        if let Some(reussies) = passer_une_epreuve(&mut j, etat, t) {
            self.noter_premiere("epreuve", t);
            if reussies >= 12 {
                self.noter_premiere("epreuves_12", t);
            }
        }
        suivre_le_carnet(&mut j, etat, t);
        if self.profil.defense {
            t = self.porter_la_toxine(&mut j, etat, t);
        }
        // Un joueur qui explore a déjà sa flotte dehors (sauf si Savanah se repose : le malin fait une course).
        if !self.profil.explore || (self.profil.malin && t == debut) {
            faire_une_course(&mut j, etat, t);
        }
        logistique(&mut j, etat, t, self.profil.confort);
        let fonderie_avant = etat.installes.contains(&IdBatiment::Fonderie);
        // Le joueur attend ses cargos (une minute et demie pour la Métropole proche) : le paiement des ventes
        // tombe, le quai se libère, et il achète. Trois tours au plus.
        for _ in 0..3 {
            t = attendre_cargos(d, etat, t);
            j.quais_pleins = false;
            investir(&mut j, etat, t, self.quais_pleins, &self.profil);
            if !j.quais_pleins {
                break;
            }
        }
        // D1318 : le Poste de combat acheté arrive, il le monte tout de suite.
        if etat.commandes.iter().any(|c| {
            [
                "veh_combat",
                "cellule_energie",
                TOURELLE_BUGGY,
                MUNITIONS_BUGGY,
            ]
            .contains(&c.objet.as_str())
        }) {
            t = attendre_cargos(d, etat, t);
        }
        self.armer(&mut j, etat, t);
        if !fonderie_avant && etat.installes.contains(&IdBatiment::Fonderie) {
            self.noter_premiere("fonderie", t);
        }
        self.quais_pleins = j.quais_pleins;
        self.noter_carnet(etat, t);
        t
    }

    /// D1588 : la quête de la toxine. Il y va quand sa base a de bonnes chances : il charge la dose, la porte au nid, la verse et
    /// rentre, dans la même connexion.
    fn porter_la_toxine(&mut self, j: &mut Tentatives, etat: &mut EtatBase, debut: i64) -> i64 {
        let d = j.d;
        let Some(m) = moteur::toxine::du_moment(d, etat).cloned() else {
            return debut;
        };
        let (Some(dose), Some(f)) = (m.toxine.as_ref(), etat.flottes.first()) else {
            return debut;
        };
        let base = etat.position(d);
        let chez_lui = moteur::trajets::distance(f.position, base) <= d.flottes.regles.portee_u
            && f.trajet.as_ref().is_none_or(|tr| tr.arrivee <= debut);
        if !chez_lui
            || f.mission.is_some()
            || moteur::toxine::empeche(d, etat, dose, debut).is_some()
            || !crate::vrai::nid_pret(debut)
            || moteur::toxine::apercu(d, etat, debut, usize::MAX)
                .is_none_or(|a| a.chances.repoussee_pct < CHANCES_DOSE_PCT)
        {
            return debut;
        }
        decharger_si_a_la_base(j, etat, debut, base);
        let suivre = Action::SuivreMission {
            mission: m.id.clone(),
        };
        if etat.mission.as_deref() != Some(m.id.as_str()) && !j.essai(etat, &suivre, debut, true) {
            return debut;
        }
        let Some(m) = moteur::missions::trouver(d, etat, &m.id, debut) else {
            return debut;
        };
        let mut t = debut;
        for (lieu, geste) in [
            (m.retrait, Some(Action::Recuperer { flotte: 0 })),
            (m.livraison, Some(Action::Livrer { flotte: 0 })),
            (base, None),
        ] {
            let aller = Action::Deplacer {
                flotte: 0,
                x: lieu[0],
                y: lieu[1],
            };
            if !j.essai(etat, &aller, t, true) {
                return t;
            }
            t = self.voyager(j, etat, t, t + 7_200);
            if geste.is_some_and(|g| !j.essai(etat, &g, t, true)) {
                j.essai(
                    etat,
                    &Action::Deplacer {
                        flotte: 0,
                        x: base[0],
                        y: base[1],
                    },
                    t,
                    false,
                );
                return t;
            }
        }
        t
    }

    /// D1318 : à la base, il monte le Poste de combat sur son premier véhicule dès qu'il l'a (il arme la flotte) :
    /// laissé à l'Entrepôt, l'inspection de la Capitale le saisirait (article prohibé, D657).
    fn armer(&mut self, j: &mut Tentatives, etat: &mut EtatBase, t: i64) {
        let d = j.d;
        if etat.flottes.is_empty() {
            return;
        }
        let base = etat.position(d);
        if moteur::trajets::distance(etat.flottes[0].position, base) > d.flottes.regles.portee_u {
            return;
        }
        // Après un combat (un camp de bandits, D1186), il fait réparer le Buggy à la base (D604).
        if etat.flottes[0].vaisseaux.iter().any(|v| v.degats_pct > 0.0) {
            j.essai(etat, &Action::ReparerVehicules { flotte: 0 }, t, true);
        }
        // Le Poste de combat (2 MW) et une troisième Cellule d'énergie au Générateur, sans laquelle le Buggy (12 MW pour
        // 12,2 demandés) ne roulerait plus.
        // Puis une tourelle Perçante dans le Poste, et ses munitions en soute (10 kg par combat).
        // La Cellule d'abord : un Poste monté sans elle immobilisait le Buggy pour toute la partie.
        // D1871 : le canon de la carcasse d'abord.
        // Une fois monté, le reste attend à l'Entrepôt : les pièces que rend la quête sont pour le Chasseur, et la soute
        // sert au minerai.
        let monte = |etat: &EtatBase, noms: &[&str]| -> f64 {
            let v = &etat.flottes[0].vaisseaux[0];
            let poses = v.equipements.iter().filter(|e| noms.contains(&e.as_str()));
            let dedans = v.contenus.values().flatten();
            poses.count() as f64
                + dedans
                    .filter(|(o, _)| noms.contains(&o.as_str()))
                    .map(|(_, q)| q)
                    .sum::<f64>()
        };
        for objet in ["cellule_energie", "veh_combat", CANON, TOURELLE_BUGGY] {
            let deja = match objet {
                "cellule_energie" => monte(etat, &[objet]) >= 3.0,
                "veh_combat" => monte(etat, &[objet]) >= 1.0,
                _ => monte(etat, &[CANON, TOURELLE_BUGGY]) >= 1.0,
            };
            if !deja
                && etat.stock(objet) >= 1.0
                && j.essai(
                    etat,
                    &Action::ChargerSoute {
                        flotte: 0,
                        objet: objet.into(),
                        quantite: 1.0,
                        position: None,
                    },
                    t,
                    false,
                )
                && j.essai(
                    etat,
                    &Action::MonterEquipement {
                        flotte: 0,
                        position: 0,
                        objet: objet.into(),
                    },
                    t,
                    false,
                )
                && objet == "veh_combat"
            {
                self.noter_premiere("arme", t);
            }
        }
        self.monter_foreuse(j, etat, t);
        for objet in [MUNITIONS_BUGGY, MUNITIONS_CANON] {
            let munitions = etat.stock(objet).floor();
            if munitions >= 1.0 {
                j.essai(
                    etat,
                    &Action::ChargerSoute {
                        flotte: 0,
                        objet: objet.into(),
                        quantite: munitions,
                        position: None,
                    },
                    t,
                    false,
                );
            }
        }
    }

    /// D1873 : un filon l'attend : il commande l'Atelier et sa Foreuse de bord dès qu'il en a trois fois le prix, et les monte.
    fn monter_foreuse(&mut self, j: &mut Tentatives, etat: &mut EtatBase, t: i64) {
        let d = j.d;
        let module = &d.flottes.extraction.module;
        let monte = etat.flottes[0].vaisseaux.iter().any(|v| {
            v.contenus
                .values()
                .any(|c| c.get(module).is_some_and(|q| *q >= 1.0))
        });
        if monte || etat.tutoriel < moteur::etat::TUTO_LIBRE {
            return;
        }
        let atelier = etat.flottes[0].vaisseaux[0]
            .equipements
            .iter()
            .any(|e| e == "veh_atelier");
        let mut voulus = vec![module.as_str()];
        if !atelier {
            voulus.insert(0, "veh_atelier");
        }
        let prix = |o: &str| {
            let a = d.metropole.articles.iter().find(|a| a.objet == o);
            a.and_then(|a| a.achat).unwrap_or(f64::INFINITY)
        };
        let total: f64 = voulus.iter().map(|o| prix(o)).sum();
        let filon = etat.points_interet.iter().any(|p| p.sorte == "filon");
        for objet in voulus {
            if etat.stock(objet) < 1.0 {
                let en_route = etat
                    .commandes
                    .iter()
                    .any(|c| c.articles().iter().any(|(o, _)| *o == objet));
                if filon && !en_route && etat.tx as f64 > 3.0 * total {
                    let acheter = Action::Acheter {
                        objet: objet.into(),
                        quantite: 1.0,
                        ville: None,
                    };
                    j.essai(etat, &acheter, t, true);
                }
                return;
            }
            let charger = Action::ChargerSoute {
                flotte: 0,
                objet: objet.into(),
                quantite: 1.0,
                position: None,
            };
            let monter = Action::MonterEquipement {
                flotte: 0,
                position: 0,
                objet: objet.into(),
            };
            if !(j.essai(etat, &charger, t, true) && j.essai(etat, &monter, t, true)) {
                return;
            }
        }
    }

    /// D1870, D1871 : sa quête d'abord (la carcasse, les camps, la pièce à remonter), puis ses camps et ses sauvetages tant
    /// qu'ils ne sont qu'à lui ; les survivants vont à la ville la plus proche, et il rentre décharger après chacun.
    fn aller_a_ses_points(&mut self, j: &mut Tentatives, etat: &mut EtatBase, debut: i64) -> i64 {
        let d = j.d;
        let mut t = debut;
        let mut faits = std::collections::BTreeSet::new();
        for _ in 0..4 {
            let libre = etat.tutoriel >= moteur::etat::TUTO_LIBRE
                && etat.flottes.first().is_some_and(|f| {
                    f.saut.is_none() && f.trajet.as_ref().is_none_or(|tr| tr.arrivee <= t)
                });
            if !libre {
                break;
            }
            let base = etat.position(d);
            decharger_si_a_la_base(j, etat, t, base);
            self.remonter(j, etat, t);
            self.armer(j, etat, t);
            let f = &etat.flottes[0];
            let armee = !moteur::combat::combattants(d, f).is_empty()
                && f.vaisseaux.iter().all(|v| v.degats_pct < 30.0);
            // D1873, D1874 : un filon avec une Foreuse de bord, un convoi avec assez de carburant.
            let peut = |s: &moteur::evenements::SorteEvenement,
                        p: &moteur::interet::PointInteret| {
                // D1877 : une course, avec un Intercepteur.
                (p.course.is_none() || f.vaisseaux.iter().any(|v| v.modele == "buggy"))
                    && (s.minerais.is_empty() || moteur::ouvrages::debit_kg_s(d, f, s) > 0.0)
                    && (s.besoin.is_empty()
                        || p.contenu
                            .iter()
                            .all(|(o, q)| f.soute.get(o).is_some_and(|a| *a >= 1.3 * q)))
            };
            let Some(p) = etat
                .points_interet
                .iter()
                .filter(|p| p.expire > t + 900 && !faits.contains(&p.numero))
                .filter(|p| p.quete.is_some() || moteur::appels::sorte(d, p).is_some())
                .filter(|p| armee || !moteur::appels::sorte(d, p).is_some_and(|s| s.arme))
                .filter(|p| moteur::appels::sorte(d, p).is_none_or(|s| peut(s, p)))
                .min_by_key(|p| (p.quete.is_none(), p.expire))
                .cloned()
            else {
                break;
            };
            faits.insert(p.numero);
            let aller = |lieu: [f64; 2]| Action::Deplacer {
                flotte: 0,
                x: lieu[0],
                y: lieu[1],
            };
            if !j.essai(etat, &aller(p.point), t, true) {
                continue;
            }
            t = self.voyager(j, etat, t, t + 3600);
            let prendre = Action::RecupererInteret {
                flotte: 0,
                numero: p.numero,
            };
            let mut fait = j.essai(etat, &prendre, t, true);
            // D1878 : le camp a tenu, il reste une minute : on y retourne avec ce qui roule encore.
            let camp = |etat: &EtatBase| etat.points_interet.iter().any(|x| x.numero == p.numero);
            if fait && p.sorte == "bandits" && p.quete.is_none() && camp(etat) {
                crate::vrai::etape("camp_second", t);
                fait = j.essai(etat, &prendre, t, true);
                if fait && !camp(etat) {
                    crate::vrai::etape("camp_second_gagne", t);
                }
            }
            // D1877 : le médicament à bord, elle est déjà partie le livrer.
            if fait && p.course.is_some() {
                t = self.voyager(j, etat, t, t + 3600);
                avancer_avec(d, etat, t + 1);
                // Le journal fait foi : il dépense aussi en route, ses TX ne disent rien.
                let livre = etat.journal.iter().rev().find_map(|m| match m.quoi {
                    moteur::journal::Evenement::Course { livre, .. } => Some(livre),
                    _ => None,
                });
                let livre = livre == Some(true);
                crate::vrai::etape(
                    if livre {
                        "course_livree"
                    } else {
                        "course_perdue"
                    },
                    t,
                );
            }
            // Un filon : la flotte y travaille, puis rentre avec ce qu'elle porte.
            while etat.flottes[0].ouvrage.is_some() {
                t += PAS_S;
                avancer_avec(d, etat, t);
            }
            let pris = fait && !etat.points_interet.iter().any(|x| x.numero == p.numero);
            let ouvrage = ["filon", "asteroide", "convoi"]
                .into_iter()
                .find(|s| fait && *s == p.sorte);
            if let Some(sorte) = ouvrage {
                crate::vrai::etape(sorte, t);
                self.noter_premiere(sorte, t);
                if !pris {
                    faits.remove(&p.numero);
                }
            }
            if p.sorte == "bandits" {
                crate::vrai::etape(if pris { "camp_gagne" } else { "camp_perdu" }, t);
                if pris {
                    self.camps += 1;
                    self.noter_premiere("camp_bandits", t);
                }
            }
            if let (Some(q), true) = (&p.quete, pris) {
                crate::vrai::etape(&format!("quete:{q}"), t);
            }
            if pris && etat.flottes[0].soute.contains_key("survivant") {
                let ville = d.carte.villes.values().copied().min_by(|a, b| {
                    moteur::trajets::distance(*a, p.point)
                        .total_cmp(&moteur::trajets::distance(*b, p.point))
                });
                if ville.is_some_and(|v| j.essai(etat, &aller(v), t, true)) {
                    t = self.voyager(j, etat, t, t + 3600);
                    if j.essai(etat, &Action::DeposerSurvivants { flotte: 0 }, t, true) {
                        crate::vrai::etape("survivants_deposes", t);
                    }
                }
            }
            if j.essai(etat, &aller(base), t, true) {
                t = self.voyager(j, etat, t, t + 3600);
            }
        }
        let base = etat.position(d);
        decharger_si_a_la_base(j, etat, t, base);
        self.remonter(j, etat, t);
        t
    }

    /// La pièce de l'étape : il achète ce qui se vend et manque encore, puis il la remonte.
    fn remonter(&mut self, j: &mut Tentatives, etat: &mut EtatBase, t: i64) {
        if !etat.quete.as_ref().is_some_and(|q| q.pris) {
            return;
        }
        for (objet, q) in moteur::quetes::manque(j.d, etat) {
            let en_route = etat
                .commandes
                .iter()
                .any(|c| c.articles().iter().any(|(o, _)| *o == objet));
            if !en_route {
                let acheter = Action::Acheter {
                    objet,
                    quantite: q.ceil(),
                    ville: None,
                };
                j.essai(etat, &acheter, t, true);
            }
        }
        let etape = etat.quete.as_ref().map_or(0, |q| q.etape);
        if moteur::quetes::manque(j.d, etat).is_empty()
            && j.essai(etat, &Action::RemonterPiece, t, true)
        {
            crate::vrai::etape(&format!("piece:{etape}"), t);
        }
    }

    /// D1316 : les événements de la carte (D636, D652), comme le serveur les fait naître pour un colon seul : à chaque
    /// période où il joue, autant que `par_colon` pour un colon actif, d'abord dans le secteur de sa base (D1178). Il va
    /// ramasser ceux qui finissent assez tard, le plus proche d'abord ; les camps de bandits et les nids seulement avec
    /// une flotte armée (le combat du moteur, D1186) ; pas les appels de détresse (les survivants vont en Métropole).
    fn ramasser_evenements(&mut self, j: &mut Tentatives, etat: &mut EtatBase, debut: i64) -> i64 {
        use moteur::evenements as ev;
        let d = j.d;
        let mut t = debut;
        if etat.tutoriel < moteur::etat::TUTO_LIBRE || etat.flottes.is_empty() {
            return t;
        }
        let base = etat.position(d);
        self.armer(j, etat, t);
        let periode = ev::periode(d, t);
        // Sur le vrai serveur, les événements viennent de lui, partagés entre tous les colons.
        if !crate::vrai::actif() && !etat.activite.contains_key(&periode) {
            let en_cours = ev::actifs(d, &etat.activite, t)
                .iter()
                .filter(|b| {
                    b.id.ends_with("-0") && b.id.contains('.') && !self.pris.contains(&b.id)
                })
                .count();
            let n = ev::nombre(d, 1, en_cours);
            etat.activite
                .insert(periode, ev::valeur(n, &[ev::secteur(d, base)]));
            etat.activite.retain(|p, _| *p > periode - 12);
        }
        let mut sorti = false;
        for _ in 0..4 {
            self.pris.extend(crate::vrai::butins_pris(t));
            let f = &etat.flottes[0];
            if f.trajet.as_ref().is_some_and(|tr| tr.arrivee > t) || f.saut.is_some() {
                break;
            }
            let armee = !moteur::combat::combattants(d, f).is_empty();
            let ici = f.position;
            let arme = |sorte: &str| d.evenements.sortes.iter().any(|s| s.id == sorte && s.arme);
            let Some(butin) = ev::actifs(d, &etat.activite, t)
                .into_iter()
                .filter(|b| {
                    !self.pris.contains(&b.id)
                        && b.sorte != "detresse"
                        // D1876 : il n'a pas de Réparateur.
                        && !matches!(b.sorte.as_str(), "panne" | "avarie")
                        && b.fin > t + 1800
                        && (armee || !arme(&b.sorte))
                        && moteur::trajets::distance(base, b.point) <= 4_000.0
                })
                // D1318 : armé, il va d'abord aux camps (leur butin et le module de ravitaillement, D1311).
                .min_by(|a, b| {
                    (!arme(&a.sorte)).cmp(&!arme(&b.sorte)).then(
                        moteur::trajets::distance(ici, a.point)
                            .total_cmp(&moteur::trajets::distance(ici, b.point)),
                    )
                })
            else {
                break;
            };
            self.pris.insert(butin.id.clone());
            // D1875 : un fugitif s'attend à une halte.
            let aller = if butin.haltes.is_empty() {
                Action::Deplacer {
                    flotte: 0,
                    x: butin.point[0],
                    y: butin.point[1],
                }
            } else {
                Action::Intercepter {
                    flotte: 0,
                    butin: butin.id.clone(),
                }
            };
            if !j.essai(etat, &aller, t, false) {
                continue;
            }
            sorti = true;
            t = self.voyager(j, etat, t, t + 3600);
            if etat.flottes[0]
                .trajet
                .as_ref()
                .is_some_and(|tr| tr.arrivee > t)
            {
                break;
            }
            avancer_avec(d, etat, t);
            // Il arrive avant le fugitif : il l'attend.
            let ici = etat.flottes[0].position;
            if let Some(h) = butin
                .haltes
                .iter()
                .find(|h| h.a > t && moteur::trajets::distance(h.point, ici) < 1.0)
            {
                t = t.max(h.de + 1);
                avancer_avec(d, etat, t);
            }
            let Some(butin) = ev::actifs(d, &etat.activite, t)
                .into_iter()
                .find(|b| b.id == butin.id)
            else {
                continue;
            };
            // Comme le serveur : un refus ne change rien (ramasser remplit la soute avant de dire qu'elle déborde).
            let mut essai = etat.clone();
            let issue = if crate::vrai::actif() {
                crate::vrai::butin(&mut essai, &butin.id, t)
            } else {
                ev::ramasser(d, &mut essai, 0, &butin)
            };
            if issue.is_ok() {
                *etat = essai;
            }
            match issue {
                Ok(true) => {
                    self.evenements += 1;
                    self.noter_premiere("evenement", t);
                    if butin.sorte == "fugitif" {
                        self.noter_premiere("fugitif", t);
                        t = self.livrer_fugitif(j, etat, t);
                    }
                    if butin.sorte == "bandits" {
                        self.camps += 1;
                        self.noter_premiere("camp_bandits", t);
                    }
                }
                Ok(false) => break,
                Err(_) => {}
            }
        }
        // D1318 : une flotte arrêtée loin de la base (un retour trop long la veille) y rentre aussi.
        let f = &etat.flottes[0];
        let egaree = f.trajet.as_ref().is_none_or(|tr| tr.arrivee <= t)
            && f.saut.is_none()
            && moteur::trajets::distance(f.position, base) > d.flottes.regles.portee_u;
        if sorti || egaree {
            if j.essai(
                etat,
                &Action::Deplacer {
                    flotte: 0,
                    x: base[0],
                    y: base[1],
                },
                t,
                false,
            ) {
                t = self.voyager(j, etat, t, t + 3600);
            } else if egaree && j.essai(etat, &Action::Remorquer { flotte: 0 }, t, true) {
                // D1318 : prise par la marée (D695), il paie le remorquage plutôt que d'attendre la mer.
                t = self.voyager(j, etat, t, t + 3600);
            }
            let soute = etat.flottes[0].soute.clone();
            if decharger_si_a_la_base(j, etat, t, base) {
                for (objet, q) in soute {
                    *self.butin.entry(objet).or_insert(0.0) += q;
                }
            }
        }
        t
    }

    /// D1875 : le fugitif à bord, il le livre à la ville la plus proche.
    fn livrer_fugitif(&mut self, j: &mut Tentatives, etat: &mut EtatBase, debut: i64) -> i64 {
        let ici = etat.flottes[0].position;
        let loin = |p: &[f64; 2]| moteur::trajets::distance(*p, ici);
        let villes = j.d.carte.villes.values().copied();
        let Some([x, y]) = villes.min_by(|a, b| loin(a).total_cmp(&loin(b))) else {
            return debut;
        };
        if !j.essai(etat, &Action::Deplacer { flotte: 0, x, y }, debut, true) {
            return debut;
        }
        let t = self.voyager(j, etat, debut, debut + 3600);
        if j.essai(etat, &Action::LivrerFugitif { flotte: 0 }, t, true) {
            crate::vrai::etape("fugitif_livre", t);
        }
        t
    }

    /// D1826 : une sortie seule, sans le reste de la connexion (`simuler --trouvailles`) ; rend l'heure du retour.
    pub fn sortir(&mut self, d: &Donnees, etat: &mut EtatBase, t: i64) -> i64 {
        let mut suivi = Suivi::nouveau();
        let mut j = Tentatives {
            d,
            suivi: &mut suivi,
            quais_pleins: false,
            trace: std::env::var("SIM_TRACE").is_ok_and(|n| n == self.profil.nom),
            reserve: self.profil.reserve_tx,
            malin: self.profil.malin,
            vente_min: self.profil.vente_min,
        };
        self.explorer(&mut j, etat, t)
    }

    /// Une sortie en Buggy : Savanah au poste, cap au hasard, chaque point repéré est récupéré ; on rentre quand
    /// Savanah est fatiguée, la soute pleine ou le temps écoulé, et on décharge.
    fn explorer(&mut self, j: &mut Tentatives, etat: &mut EtatBase, debut: i64) -> i64 {
        let d = j.d;
        let mut t = debut;
        if etat.flottes.is_empty()
            || etat.flottes[0]
                .trajet
                .as_ref()
                .is_some_and(|tr| tr.arrivee > t)
        {
            return t;
        }
        let base = etat.position(d);
        decharger_si_a_la_base(j, etat, t, base);
        for equipier in ["charly", "graham"] {
            if moteur::equipage::flotte_de(etat, equipier).is_none() && etat.stock(equipier) >= 1.0
            {
                j.essai(
                    etat,
                    &Action::ChargerSoute {
                        flotte: 0,
                        objet: equipier.into(),
                        quantite: 1.0,
                        position: None,
                    },
                    t,
                    false,
                );
            }
            if etat.flottes[0]
                .soute
                .get(equipier)
                .is_some_and(|q| *q >= 0.5)
            {
                j.essai(
                    etat,
                    &Action::MonterEquipement {
                        flotte: 0,
                        position: 0,
                        objet: equipier.into(),
                    },
                    t,
                    false,
                );
            }
        }
        if moteur::equipage::flotte_de(etat, "charly").is_none() {
            return t;
        }
        let fatigue = d.flottes.interet.fatigue_pct;
        if moteur::equipage::forme_a(d, etat, "charly", t) < fatigue {
            return t;
        }
        let fin = t + (self.profil.exploration_min * 60.0) as i64;
        let mut recuperes = std::collections::BTreeSet::new();
        'sortie: while t < fin && moteur::equipage::forme_a(d, etat, "charly", t) >= fatigue {
            // D1152 : il répartit le chargement de sa flotte entre ses véhicules, pour qu'aucun ne la ralentisse.
            if etat.flottes.first().is_some_and(|f| !f.repartir) {
                j.essai(
                    etat,
                    &Action::RepartirChargement {
                        flotte: 0,
                        actif: true,
                    },
                    t,
                    false,
                );
            }
            // Un cap au hasard, à 2 000 à 4 000 unités de la base (10 à 20 minutes réelles de route).
            let mut parti = false;
            for _ in 0..12 {
                let angle = self.hasard() * std::f64::consts::TAU;
                let loin = 2_000.0 + self.hasard() * 2_000.0;
                let (x, y) = (base[0] + loin * angle.cos(), base[1] + loin * angle.sin());
                if j.essai(etat, &Action::Deplacer { flotte: 0, x, y }, t, false) {
                    parti = true;
                    break;
                }
            }
            if !parti {
                break;
            }
            while t < fin
                && etat.flottes[0]
                    .trajet
                    .as_ref()
                    .is_some_and(|tr| tr.arrivee > t)
            {
                t += PAS_S;
                avancer_avec(d, etat, t);
                self.tour_en_route(j, etat, t);
                let point = etat
                    .points_interet
                    .iter()
                    .find(|p| {
                        // D1826 : Sellr rachète les pompes depuis D1604 : les conteneurs se ramassent comme le reste.
                        // D1870 : les camps, les sauvetages et la quête ont leur propre sortie.
                        p.expire > t
                            && !recuperes.contains(&p.numero)
                            && p.quete.is_none()
                            && moteur::appels::sorte(d, p).is_none()
                    })
                    .map(|p| (p.numero, p.point));
                let Some((numero, ici)) = point else { continue };
                recuperes.insert(numero);
                if !j.essai(
                    etat,
                    &Action::Deplacer {
                        flotte: 0,
                        x: ici[0],
                        y: ici[1],
                    },
                    t,
                    false,
                ) {
                    continue;
                }
                t = self.voyager(j, etat, t, t + 1800);
                if j.essai(
                    etat,
                    &Action::RecupererInteret { flotte: 0, numero },
                    t,
                    false,
                ) {
                    self.trouvailles += 1;
                    self.noter_premiere("trouvaille", t);
                } else if etat.flottes[0].soute_kg(d) > 0.0 {
                    // La soute est pleine : on rentre.
                    break 'sortie;
                }
                break;
            }
        }
        // Retour et déchargement.
        if j.essai(
            etat,
            &Action::Deplacer {
                flotte: 0,
                x: base[0],
                y: base[1],
            },
            t,
            false,
        ) {
            t = self.voyager(j, etat, t, t + 3600);
        }
        let soute = etat.flottes[0].soute.clone();
        if decharger_si_a_la_base(j, etat, t, base) {
            for (objet, q) in soute {
                *self.butin.entry(objet).or_insert(0.0) += q;
            }
        }
        t
    }
}

/// Ce que le joueur tente : chaque refus est compté (pour le rapport), sauf ceux qui ne disent rien de
/// l'équilibrage (le joueur essaie, attend, réessaie).
pub(crate) struct Tentatives<'a> {
    pub(crate) d: &'a Donnees,
    suivi: &'a mut Suivi,
    quais_pleins: bool,
    /// SIM_TRACE=<nom du joueur> : chaque geste et sa réponse, sur la sortie d'erreur.
    trace: bool,
    /// Les TX qu'il garde de côté, et la valeur à partir de laquelle il fait partir un cargo de vente.
    pub(crate) reserve: i64,
    vente_min: f64,
    malin: bool,
}

impl Tentatives<'_> {
    pub(crate) fn essai(
        &mut self,
        etat: &mut EtatBase,
        action: &Action,
        t: i64,
        compter: bool,
    ) -> bool {
        let resultat = crate::vrai::jouer(self.d, etat, action, t);
        if self.trace {
            let jour = (t - crate::DEBUT) as f64 / 86_400.0;
            eprintln!("j{jour:.4} {:>6} TX  {action:?} → {resultat:?}", etat.tx);
        }
        match resultat {
            Ok(()) => {
                self.suivi.geste(action, t);
                if crate::vrai::actif() {
                    return true;
                }
                // D1362 : le carnet de colonie, comme le serveur après chaque action.
                moteur::carnet::aider(self.d, etat, t);
                moteur::carnet::ouvrir_les_attaques(etat, t);
                moteur::toxine::lancer_seul(self.d, etat);
                moteur::carnet::premieres_trouvailles(self.d, etat, t);
                moteur::quetes::suivre(self.d, etat, t);
                true
            }
            Err(refus) => {
                if refus == Refus::QuaisOccupes {
                    self.quais_pleins = true;
                }
                if compter {
                    self.suivi.refus(nom_refus(&refus));
                }
                false
            }
        }
    }
}

fn nom_refus(r: &Refus) -> String {
    format!("{r:?}")
}

/// Attend que les cargos en route arrivent (jusqu'à 15 minutes) : rend la nouvelle heure.
fn attendre_cargos(d: &Donnees, etat: &mut EtatBase, t: i64) -> i64 {
    let fin = etat
        .commandes
        .iter()
        .map(|c| c.arrivee)
        .filter(|a| *a <= t + 900)
        .max();
    match fin {
        Some(a) if a > t => {
            avancer_avec(d, etat, a + 1);
            a + 1
        }
        _ => t,
    }
}

fn decharger_si_a_la_base(j: &mut Tentatives, etat: &mut EtatBase, t: i64, base: [f64; 2]) -> bool {
    let f = &etat.flottes[0];
    let a_la_base = moteur::trajets::distance(f.position, base) <= j.d.flottes.regles.portee_u
        && f.trajet.as_ref().is_none_or(|tr| tr.arrivee <= t);
    // D976 : hors prise en main, les liquides restent au Réservoir.
    let libre = etat.tutoriel >= moteur::etat::TUTO_LIBRE;
    let a_decharger = f.soute.iter().any(|(objet, q)| {
        *q > 0.0
            && !["charly", "graham"].contains(&objet.as_str())
            && !(libre && j.d.liquide(objet))
    });
    let fait =
        a_la_base && a_decharger && j.essai(etat, &Action::Decharger { flotte: 0 }, t, false);
    if a_la_base && libre {
        faire_le_plein(j, etat, t);
    }
    fait
}

/// D976 : à la base, le joueur remplit le Réservoir de sa flotte à la Cuve ; s'il n'y a plus de carburant, il en
/// commande (livré à la prochaine connexion).
fn faire_le_plein(j: &mut Tentatives, etat: &mut EtatBase, t: i64) {
    let d = j.d;
    let f = &etat.flottes[0];
    // D2017 : le plein complet prend aussi les munitions des tourelles et les rations.
    let sec = f.reservoir_max_kg(d) - f.liquides_kg(d) >= 50.0;
    let armes = moteur::actions::plein_complet(d, etat, 0)
        .iter()
        .any(|(vehicule, _, _)| vehicule.is_some());
    if !sec && !armes {
        return;
    }
    if armes || etat.stock("carburant") >= 1.0 {
        j.essai(etat, &Action::RemplirReservoir { flotte: 0 }, t, false);
    } else if etat.flottes[0]
        .soute
        .get("carburant")
        .copied()
        .unwrap_or(0.0)
        < 300.0
        && !etat
            .commandes
            .iter()
            .any(|c| c.articles().iter().any(|(o, _)| *o == "carburant"))
    {
        j.essai(
            etat,
            &Action::Acheter {
                objet: "carburant".into(),
                // D1796 : un demi-kilo par km : de quoi remplir le réservoir.
                quantite: 700.0,
                ville: None,
            },
            t,
            false,
        );
    }
}

/// D1362 : le carnet de colonie. Il monte le Périmètre au niveau 2 (l'Excavation et les ventes viennent toutes seules).
fn suivre_le_carnet(j: &mut Tentatives, etat: &mut EtatBase, t: i64) {
    // D1366, D1588 : une horde arrive : le bouclier s'il reste du courant.
    if etat.vague.is_some() && !etat.bouclier {
        j.essai(etat, &Action::Bouclier { actif: true }, t, false);
    }
    // D2080 : ses lignes ouvrent le terrain où ses pièges se posent : la deuxième dès ses premières tuiles, la suivante quand
    // il a creusé plus loin qu'elles et que la caisse est à l'aise.
    let niveau = etat.niveau(IdBatiment::Perimetre);
    let terrain = etat.tranchees.pret();
    let trop_loin = (0..moteur::tranchees::terrain::NB)
        .filter(|&c| terrain.d[c].is_some_and(|q| q.m != 0))
        .filter(|&c| !moteur::perimetre::a_portee(j.d, etat, c))
        .count();
    let manque = niveau < 2
        || (niveau < 4 && trop_loin > 0)
        || (trop_loin >= 12 && etat.tx > j.reserve + 1_500);
    if manque && etat.tx > j.reserve {
        j.essai(
            etat,
            &Action::Ameliorer {
                batiment: IdBatiment::Perimetre,
            },
            t,
            false,
        );
    }
}

/// D1362 : les courses sans combat de Preum's, un geste par connexion : partir, charger et repartir, livrer et rentrer.
fn faire_une_course(j: &mut Tentatives, etat: &mut EtatBase, t: i64) {
    let d = j.d;
    let Some(f) = etat.flottes.first() else {
        return;
    };
    if f.trajet.as_ref().is_some_and(|tr| tr.arrivee > t) {
        return;
    }
    let aller = |p: [f64; 2]| Action::Deplacer {
        flotte: 0,
        x: p[0],
        y: p[1],
    };
    if let Some(m) = f
        .mission
        .as_ref()
        .and_then(|id| moteur::missions::trouver(d, etat, id, t))
    {
        if j.essai(etat, &Action::Livrer { flotte: 0 }, t, false) {
            j.essai(etat, &aller(etat.position(d)), t, false);
        } else {
            j.essai(etat, &aller(m.livraison), t, false);
        }
        return;
    }
    if let Some(m) = etat
        .mission
        .as_ref()
        .and_then(|id| moteur::missions::trouver(d, etat, id, t))
    {
        if j.essai(etat, &Action::Recuperer { flotte: 0 }, t, false) {
            j.essai(etat, &aller(m.livraison), t, false);
        } else {
            j.essai(etat, &aller(m.retrait), t, false);
        }
        return;
    }
    let base = etat.position(d);
    decharger_si_a_la_base(j, etat, t, base);
    // D1364 : les trouvailles des débuts : il en ramasse une par sortie, puis rentre.
    let ici = etat.flottes[0].position;
    let portee = d.flottes.regles.portee_u;
    if let Some(p) = etat
        .points_interet
        .iter()
        .find(|p| p.prive && p.quete.is_none())
        .cloned()
    {
        if moteur::trajets::distance(ici, p.point) <= portee {
            let prendre = Action::RecupererInteret {
                flotte: 0,
                numero: p.numero,
            };
            j.essai(etat, &prendre, t, false);
            j.essai(etat, &aller(base), t, false);
        } else {
            j.essai(etat, &aller(p.point), t, false);
        }
        return;
    }
    let suivante = moteur::missions::toutes(d, etat, t).into_iter().find(|m| {
        m.toxine.is_none()
            && m.niveau <= d.missions.niveau_jouable
            && !etat.missions_faites.contains(&m.id)
    });
    if let Some(m) = suivante {
        let suivre = Action::SuivreMission {
            mission: m.id.clone(),
        };
        if j.essai(etat, &suivre, t, false) {
            j.essai(etat, &aller(m.retrait), t, false);
        }
        return;
    }
    if j.malin && etat.installes.contains(&IdBatiment::Fonderie) {
        acheter_de_la_roche(j, etat, t);
    }
}

/// Plus de course à faire : de la roche à la mine de l'État la plus proche, quand la Raffinerie a de la place.
fn acheter_de_la_roche(j: &mut Tentatives, etat: &mut EtatBase, t: i64) {
    let d = j.d;
    let ici = etat.flottes[0].position;
    let base = etat.position(d);
    let mine = d
        .capitale
        .mines
        .iter()
        .filter_map(|m| {
            let a = m.article.iter().find(|a| a.objet == "roche_brute")?;
            Some((
                m.id.clone(),
                a.prix_tx,
                moteur::infrastructures::point_mine(d, m)?,
            ))
        })
        .min_by(|a, b| {
            moteur::trajets::distance(base, a.2).total_cmp(&moteur::trajets::distance(base, b.2))
        });
    let Some((mine, prix, point)) = mine else {
        return;
    };
    let aller = |p: [f64; 2]| Action::Deplacer {
        flotte: 0,
        x: p[0],
        y: p[1],
    };
    let f = &etat.flottes[0];
    let place = (f.soute_max_kg(d) - f.soute_kg(d)).max(0.0);
    let budget = ((etat.tx - j.reserve).max(0) as f64 / 2.0 / prix).floor();
    if moteur::trajets::distance(ici, point) <= d.flottes.regles.portee_u {
        let mut kg = place.min(budget).floor();
        while kg >= 10.0 {
            let acheter = Action::AcheterMine {
                flotte: 0,
                mine: mine.clone(),
                objet: "roche_brute".into(),
                quantite: kg,
            };
            if j.essai(etat, &acheter, t, true) {
                break;
            }
            kg = (kg / 2.0).floor();
        }
        j.essai(etat, &aller(base), t, false);
    } else if place >= 50.0
        && budget >= 100.0
        && etat.stock("roche_brute") < 100.0
        && stockage::place_kg(d, etat, IdBatiment::Raffinerie) >= 100.0
    {
        j.essai(etat, &aller(point), t, false);
    }
}

/// La première connexion : Métropole la plus proche en favorite, Centrale à fond (la ligne d'origine ne brûle
/// rien d'utile), ses ROBX Gen I à la Foreuse (D1323 : plus de robot d'entretien).
fn installer(j: &mut Tentatives, etat: &mut EtatBase, t: i64) {
    let proche = j.d.ville_proche().id.clone();
    j.essai(etat, &Action::ChoisirMetropole { ville: proche }, t, false);
    j.essai(
        etat,
        &Action::ReglerPuissance {
            mode: Mode::Manuel,
            charge_pct: 100,
        },
        t,
        false,
    );
    while etat.stock("robx_1") >= 1.0
        && j.essai(etat, &Action::PoserRobot { generation: 1 }, t, false)
    {}
}

fn entretenir(j: &mut Tentatives, etat: &mut EtatBase, t: i64) {
    if etat.degats_pct > 0.0 {
        let points = etat.degats_pct.ceil() as u32;
        j.essai(etat, &Action::CommanderRepair { points }, t, true);
    }
    // D1127 : un bâtiment infesté ne se reprend plus contre des TX : l'équipe de maintenance remet la base en état, puis
    // le désinfecte.
    if etat.batiments.values().any(|b| b.corrompu)
        && !etat.commandement.maintenance.is_empty()
        && !etat.commandement.reparation
    {
        j.essai(etat, &Action::ReparerBase, t, false);
    }
    // Munitions : de quoi tenir 3 vagues (10 kg par tourelle et par combat).
    if !etat.tourelles.is_empty() {
        let besoin = 30.0 * etat.tourelles.len() as f64;
        let stock = etat.stock("munitions_magique") + etat.stock("perimetre:munitions_magique");
        if stock < besoin {
            let quantite = (besoin * 2.0 - stock).ceil();
            j.essai(
                etat,
                &Action::Acheter {
                    objet: "munitions_magique".into(),
                    quantite,
                    ville: None,
                },
                t,
                true,
            );
        }
        // D1435 : elles se chargent au Périmètre.
        if etat.stock("munitions_magique") >= 1.0 {
            j.essai(etat, &Action::ChargerMunitions, t, false);
        }
    }
}

fn est(d: &Donnees, objet: &str, categorie: &str) -> bool {
    d.objet(objet).is_some_and(|f| f.categorie == categorie)
}

fn logistique(j: &mut Tentatives, etat: &mut EtatBase, t: i64, confort: bool) {
    let d = j.d;
    // D887 : ce que fore l'Excavation reste dans son stockage ; le joueur le vide vers l'Entrepôt à chaque passage.
    j.essai(
        etat,
        &Action::Vider {
            batiment: IdBatiment::Foreuse,
            partie: None,
            objet: None,
        },
        t,
        false,
    );
    // Raffinerie : vider, puis recharger avec les roches (et le minerai brut).
    j.essai(
        etat,
        &Action::Vider {
            batiment: IdBatiment::Raffinerie,
            partie: None,
            objet: None,
        },
        t,
        false,
    );
    let roches: Vec<(String, f64)> = etat
        .entrepot
        .iter()
        .filter(|(o, q)| **q >= 1.0 && (o.as_str() == "minerai_brut" || est(d, o, "roche")))
        .map(|(o, q)| (o.clone(), q.floor()))
        .collect();
    for (objet, q) in roches {
        let place = stockage::place_kg(d, etat, IdBatiment::Raffinerie).floor();
        if place < 1.0 {
            break;
        }
        j.essai(
            etat,
            &Action::Charger {
                batiment: IdBatiment::Raffinerie,
                objet,
                quantite: q.min(place),
            },
            t,
            false,
        );
    }
    // Fonderie : lingots de fer avec la ferrite.
    let fonderie = etat.installes.contains(&IdBatiment::Fonderie);
    if fonderie {
        j.essai(
            etat,
            &Action::Vider {
                batiment: IdBatiment::Fonderie,
                partie: None,
                objet: None,
            },
            t,
            false,
        );
        if etat.fonderie.recette.is_none() {
            let recette = Action::ChoisirRecette {
                batiment: IdBatiment::Fonderie,
                recette: Some("lingot_fer".into()),
                quantite: None,
            };
            j.essai(etat, &recette, t, false);
        }
        // Le malin refond sa ferraille (40 kg par lingot), puis revient à la ferrite.
        if j.malin {
            let voulue = if etat.stock("ferraille") >= 40.0 {
                "refonte_ferraille"
            } else {
                "lingot_fer"
            };
            if etat.fonderie.recette.as_deref() != Some(voulue) {
                let recette = Action::ChoisirRecette {
                    batiment: IdBatiment::Fonderie,
                    recette: Some(voulue.into()),
                    quantite: None,
                };
                j.essai(etat, &recette, t, false);
            }
        }
        // D1148 : la Fonderie prend la ferrite à l'Entrepôt ; rien à charger.
    }
    // Vente : tout ce que les compagnies reprennent, sauf ce qui sert à la base.
    let b = bilan::calculer_avec(d, etat);
    let plein = b.entrepot_kg / b.entrepot_capacite_kg.max(1.0);
    let deborde = plein > 0.9;
    let malin = j.malin;
    let garder = |objet: &str| -> f64 {
        match objet {
            "plaque" | "fil" | "lingot_fer" => {
                let besoin = besoin_materiau(d, etat, objet);
                // D1148 : un lingot pèse 16 kg ; en garder 2 d'avance, comme 20 plaques.
                let avance = if objet == "lingot_fer" { 2.0 } else { 20.0 };
                if deborde {
                    besoin
                } else {
                    besoin * 2.0 + avance
                }
            }
            // La ferraille ne s'évacue pas (la casse n'enlève que les scories) : vendue tout de suite.
            "ferraille" if malin && !deborde => f64::INFINITY,
            "ferraille" => 0.0,
            "scories" | "charbon" | "carburant" | "lingot_cuivre" | "minerai_brut" => f64::INFINITY,
            "ferrite" if fonderie => f64::INFINITY,
            o if o.starts_with("munitions") => f64::INFINITY,
            // D1601 : les équipements se revendent aussi ; ce qui s'achète en boutique ne se revend pas (il vient de l'acheter).
            o if d
                .metropole
                .articles
                .iter()
                .any(|a| a.objet == o && a.achat.is_some()) =>
            {
                f64::INFINITY
            }
            o if est(d, o, "roche") && !deborde => f64::INFINITY,
            _ => 0.0,
        }
    };
    let articles: Vec<Materiau> = etat
        .entrepot
        .iter()
        .filter(|(o, _)| d.valeur(o).is_some())
        .map(|(o, q)| Materiau {
            objet: o.clone(),
            quantite: (q - garder(o)).floor(),
        })
        .filter(|a| a.quantite >= 1.0)
        .collect();
    let valeur: f64 = articles
        .iter()
        .map(|a| a.quantite * crate::worker::repris(d, &a.objet))
        .sum();
    if valeur >= j.vente_min {
        if confort
            && etat
                .contrats
                .get("sellr")
                .is_none_or(|fin| *fin < t + 86_400)
        {
            j.essai(
                etat,
                &Action::SouscrireContrat {
                    compagnie: "sellr".into(),
                },
                t,
                false,
            );
        }
        for (compagnie, articles) in crate::worker::par_compagnie(d, articles) {
            let lot = Action::VendreLot {
                compagnie,
                articles,
            };
            j.essai(etat, &lot, t, true);
        }
    }
    // Les déchets : gardés pour l'inspection, évacués quand ils prennent plus d'un quart de l'Entrepôt.
    let dechets = etat.stock("scories") + etat.stock("ferraille");
    if dechets > 0.25 * b.entrepot_capacite_kg {
        j.essai(etat, &Action::EnleverDechets { flotte: None }, t, true);
    }
}

/// Les améliorations que le joueur juge utiles maintenant, de la plus urgente à la moins urgente.
fn utiles(
    d: &Donnees,
    etat: &EtatBase,
    b: &Bilan,
    quais_pleins: bool,
    reserve: i64,
) -> Vec<IdBatiment> {
    let mut v = Vec::new();
    let debit = |id: IdBatiment| {
        b.machines
            .get(&id)
            .map(|m| (m.debit_h, m.capacite_h))
            .unwrap_or((0.0, 0.0))
    };
    let (roches_h, _) = debit(IdBatiment::Foreuse);
    let (_, raffinage_h) = debit(IdBatiment::Raffinerie);
    let robots = etat.foreuse.robots.len();
    let places = d
        .production
        .foreuse
        .places_robots(etat.niveau(IdBatiment::Foreuse));
    if b.demande_mw > b.capacite_mw * 0.95 {
        v.push(IdBatiment::Centrale);
    }
    if roches_h > raffinage_h * 0.8 {
        v.push(IdBatiment::Raffinerie);
    }
    if robots >= places {
        v.push(IdBatiment::Foreuse);
    }
    if b.entrepot_kg > 0.6 * b.entrepot_capacite_kg {
        v.push(IdBatiment::Entrepot);
    }
    if quais_pleins {
        v.push(IdBatiment::Quai);
    }
    let personnel = d
        .production
        .commandement
        .places(etat.niveau(IdBatiment::Commandement))
        .saturating_sub(etat.commandement.baies.len());
    if etat.commandement.personnel.len() >= personnel || {
        let (prises, total) = etat.places_batiments(d);
        prises >= total
    } {
        v.push(IdBatiment::Commandement);
    }
    if etat.installes.contains(&IdBatiment::Fonderie) {
        v.push(IdBatiment::Fonderie);
    }
    // D1332 : une recherche se choisit au Labo (niveau 1) : il le monte quand l'Excavation bute sur son plafond.
    let plafond = b
        .machines
        .get(&IdBatiment::Foreuse)
        .is_some_and(|m| m.frein == Some(bilan::Frein::Plafond));
    // Seulement quand la recherche la moins chère est payable : avant, les TX vont aux robots.
    let payable = d
        .production
        .recherche
        .iter()
        .filter(|r| !etat.recherches.contains(&r.id))
        .map(|r| r.prix_tx)
        .min()
        .is_some_and(|prix| etat.tx >= prix + reserve);
    if plafond && payable && etat.niveau(IdBatiment::Labo) == 0 {
        v.insert(0, IdBatiment::Labo);
    }
    v.push(IdBatiment::Chantier);
    v
}

fn investir(j: &mut Tentatives, etat: &mut EtatBase, t: i64, quais_pleins: bool, profil: &Profil) {
    let Profil {
        confort,
        explore,
        priorite,
        neglige,
        ligue,
        ..
    } = profil;
    let (confort, explore, vise_ligue) = (*confort, *explore, ligue.is_some());
    let d = j.d;
    // Ce qui est arrivé depuis la dernière fois : robots, androïdes, kit, pièces de Centrale.
    while etat.stock("androide_1") >= 1.0
        && j.essai(etat, &Action::PoserAndroide { generation: 1 }, t, true)
    {}
    if etat.stock("kit_fonderie") >= 1.0 {
        j.essai(
            etat,
            &Action::InstallerBatiment {
                objet: "kit_fonderie".into(),
            },
            t,
            true,
        );
    }
    for rang in 0..etat.centrale.lignes.len() {
        for (piece, objet) in PIECES {
            let ligne = &etat.centrale.lignes[rang];
            if etat.stock(objet) >= 1.0
                && a_changer(ligne, piece)
                && ligne.fin_installation <= t
                && etat.niveau(IdBatiment::Centrale) >= 1
            {
                j.essai(
                    etat,
                    &Action::PoserEquipement {
                        ligne: rang,
                        piece,
                        place: 0,
                        generation: 1,
                    },
                    t,
                    true,
                );
            }
        }
    }
    let places = d
        .production
        .foreuse
        .places_robots(etat.niveau(IdBatiment::Foreuse));
    // D1475 : tous les robots posés tournent ; au-delà du CPU, ils usent le Commandement. On en retire, on n'en ajoute pas. Jamais
    // le dernier (D1592) : sans lui la base n'avait plus un kilo de minerai, et ne montait plus un seul bâtiment.
    let cpu_libre = |etat: &EtatBase| {
        let b = bilan::calculer_avec(d, etat);
        i64::from(b.cpu_total) - i64::from(b.cpu_utilise)
    };
    while cpu_libre(etat) < 0 && etat.foreuse.robots.len() > 1 {
        let position = etat.foreuse.robots.len() - 1;
        if !j.essai(etat, &Action::RetirerRobot { position }, t, true) {
            break;
        }
    }
    // SIM_SANS_CHANTIER=1 : ne creuse ni ne piège, pour comparer.
    if std::env::var_os("SIM_SANS_CHANTIER").is_none() {
        crate::tranchees::amenager(j, etat, t);
    }
    while etat.stock("robx_1") >= 1.0 {
        if etat.foreuse.robots.len() >= places || cpu_libre(etat) < 1 {
            // Plus de place : D1323, le ROBX acheté va à l'équipe de maintenance (la ligne 1 du Chantier, D1558) si elle
            // n'en a pas : elle répare seule.
            if !etat.commandement.maintenance.is_empty()
                || !j.essai(
                    etat,
                    &Action::AffecterMaintenance {
                        generation: Some(1),
                    },
                    t,
                    false,
                )
            {
                break;
            }
            continue;
        }
        if !j.essai(etat, &Action::PoserRobot { generation: 1 }, t, true) {
            break;
        }
    }
    // D988 : l'Excavation bute sur le plafond de sa profondeur : on creuse (le sous-sol, puis les gisements).
    let plafond = bilan::calculer_avec(d, etat)
        .machines
        .get(&IdBatiment::Foreuse)
        .is_some_and(|m| m.frein == Some(bilan::Frein::Plafond));
    if plafond && etat.recherche.is_none() {
        // D1624 : le sous-sol, étage par étage ; les gisements n'existent plus (D1107), leur recherche ne sert à rien.
        for id in [
            "sous_sol_100m",
            "sous_sol_200m",
            "sous_sol_350m",
            "sous_sol_500m",
            "sous_sol_700m",
            "sous_sol_1000m",
        ] {
            let Some(f) = d.production.recherche.iter().find(|r| r.id == id) else {
                continue;
            };
            if etat.recherches.contains(id) {
                continue;
            }
            if !moteur::recherches::faite(etat, f.avant.as_deref()) {
                break;
            }
            let en_route = |objet: &str| -> f64 {
                let achats = etat.commandes.iter().filter(|c| c.achat);
                achats
                    .flat_map(|c| c.articles())
                    .filter(|(o, _)| *o == objet)
                    .map(|(_, q)| q)
                    .sum()
            };
            let mut composants = 0.0;
            let mut attend = false;
            let mut manque: Vec<(String, f64)> = Vec::new();
            for m in &f.materiaux {
                let q = (m.quantite - etat.stock(&m.objet)).ceil();
                if q <= 0.0 {
                    continue;
                }
                attend = true;
                let q = q - en_route(&m.objet);
                let mut articles = d.metropole.articles.iter().filter(|a| a.objet == m.objet);
                if let (true, Some(p)) = (q > 0.0, articles.find_map(|a| a.achat)) {
                    composants += q * p;
                    manque.push((m.objet.clone(), q));
                }
            }
            if (etat.tx as f64) < f.prix_tx as f64 + composants * 1.2 + j.reserve as f64 {
                break;
            }
            // Livrés par un cargo : la recherche part à un passage suivant.
            for (objet, quantite) in manque {
                let achat = Action::Acheter {
                    objet,
                    quantite,
                    ville: None,
                };
                j.essai(etat, &achat, t, true);
            }
            if attend {
                break;
            }
            // D994 : au Chantier, avec ses robots, sinon il achète ceux qui manquent (D2022).
            let siens = Action::Rechercher {
                recherche: id.into(),
                acheter: false,
            };
            let loues = Action::Rechercher {
                recherche: id.into(),
                acheter: true,
            };
            if j.essai(etat, &siens, t, true) || j.essai(etat, &loues, t, true) {
                break;
            }
        }
    }
    // D1651 : pendant le chantier d'un étage, il descend avec son mécha.
    crate::excavation::equiper(d, etat, |etat, action| j.essai(etat, &action, t, true));
    crate::excavation::descendre(d, etat, |etat, action| j.essai(etat, &action, t, false));
    // D993, D1624 : les lignes se répartissent entre les profondeurs ouvertes (le plafond est partagé par profondeur).
    if plafond && !moteur::recherches::repartition(d, etat, t).is_empty() {
        j.essai(etat, &Action::RepartirProfondeurs, t, true);
    }
    // Charbon pour la Centrale de génération I.
    let b = bilan::calculer_avec(d, etat);
    let chaudiere_qui_brule = etat
        .centrale
        .lignes
        .iter()
        .any(|l| l.chaudieres.iter().any(|c| c.is_some_and(|g| g >= 1)));
    if chaudiere_qui_brule {
        let charge = f64::from(etat.centrale.charge_pct.max(1)) / 100.0;
        let a_fond = b.centrale.net_mw / charge;
        regulateur(j, etat, t);
        if a_fond > 1.0 && etat.centrale.mode == Mode::Manuel {
            let vise = ((110.0 * b.demande_mw / a_fond).ceil() as u32).clamp(20, 100);
            if vise.abs_diff(etat.centrale.charge_pct) >= 5 {
                j.essai(
                    etat,
                    &Action::ReglerPuissance {
                        mode: Mode::Manuel,
                        charge_pct: vise,
                    },
                    t,
                    false,
                );
            }
        }
        // D1435 : le combustible livré est à l'Entrepôt ; le joueur en charge sa Centrale.
        if etat.stock("charbon") >= 1.0 {
            let charger = Action::AjouterCombustible {
                combustible: moteur::types::Combustible::Charbon,
                kg: etat.stock("charbon"),
            };
            j.essai(etat, &charger, t, false);
        }
        let b = bilan::calculer_avec(d, etat);
        // D1435 : LePlein s'ouvre au grade Major ; avant, il achète comme les autres.
        if confort
            && moteur::actions::abonnement_permis(etat, etat.contrat_actif("total", t)).is_ok()
        {
            if etat
                .contrats
                .get("total")
                .is_none_or(|fin| *fin < t + 86_400)
            {
                j.essai(
                    etat,
                    &Action::SouscrireContrat {
                        compagnie: "total".into(),
                    },
                    t,
                    true,
                );
            }
            if etat.plein.is_none() {
                j.essai(
                    etat,
                    &Action::PleinAutomatique {
                        combustible: Some("charbon".into()),
                    },
                    t,
                    true,
                );
            }
        } else {
            // Trois jours de consommation à pleine charge, sans dépasser la capacité ; moitié moins si c'est refusé.
            // Une ligne de génération I brûle 160 kg/h à pleine charge (40 t/h de vapeur × 4 kg) : on compte sur ce
            // chiffre, et pas sur ce qui brûle (rien, quand la Centrale est à sec).
            let lignes = etat
                .centrale
                .lignes
                .iter()
                .filter(|l| l.chaudieres.iter().any(|c| c.is_some_and(|g| g >= 1)))
                .count();
            let par_jour = 24.0 * 160.0 * lignes as f64;
            let vise = (3.0 * par_jour).min(b.capacite_combustible_kg);
            if b.stock_combustible_kg < vise * 0.5 {
                let mut kg = (vise - b.stock_combustible_kg).floor();
                while kg >= 100.0
                    && !j.essai(
                        etat,
                        &Action::Acheter {
                            objet: "charbon".into(),
                            quantite: kg,
                            ville: None,
                        },
                        t,
                        true,
                    )
                {
                    kg = (kg / 2.0).floor();
                }
            }
        }
    }

    // Achats, du plus rentable au moins rentable. Chacun attend la livraison (prochaine connexion).
    let b = bilan::calculer_avec(d, etat);
    let cpu_libre = b.cpu_total.saturating_sub(b.cpu_utilise);
    let marge_mw = b.capacite_mw - b.demande_mw;
    let en_route = |etat: &EtatBase, objet: &str| etat.commandes.iter().any(|c| c.objet == objet);
    let robots_gen1 = etat.foreuse.robots.iter().filter(|g| **g >= 1).count();
    // 1. Un robot minier (D1557 : un par ligne, 120 kg/h, 12 MW) : tant qu'il y a une place (ou une équipe de
    //    maintenance vide, D1323), du CPU et de l'énergie.
    if (robots_gen1 < places || etat.commandement.maintenance.is_empty())
        && cpu_libre >= 1
        && marge_mw >= d.production.foreuse.robx[0].mw
        && !en_route(etat, "robx_1")
        && etat.tx >= 400 + j.reserve
    {
        j.essai(
            etat,
            &Action::Acheter {
                objet: "robx_1".into(),
                quantite: 1.0,
                ville: None,
            },
            t,
            true,
        );
    }
    // 2. Un androïde (500 TX, 2 CPU) quand des robots attendent du CPU ; D1143 : ou dès que le CPU est plein (monter un
    //    bâtiment d'une tranche de niveaux en demande : sans lui, le joueur restait bloqué des semaines).
    let personnel = d
        .production
        .commandement
        .places(etat.niveau(IdBatiment::Commandement))
        .saturating_sub(etat.commandement.baies.len());
    let robots_sans_cpu = b.cpu_utilise > b.cpu_total;
    if (robots_sans_cpu || cpu_libre < 1)
        && etat.commandement.personnel.len() < personnel
        && !en_route(etat, "androide_1")
        && etat.tx >= 500 + j.reserve
    {
        j.essai(
            etat,
            &Action::Acheter {
                objet: "androide_1".into(),
                quantite: 1.0,
                ville: None,
            },
            t,
            true,
        );
    }
    // 3. La Centrale de génération I quand l'énergie manque et que la Centrale est au niveau 1.
    // La première ligne qui n'est pas encore toute en génération I (une nouvelle ligne s'ouvre tous les 5 niveaux).
    let pieces_a_acheter: Vec<&str> = etat
        .centrale
        .lignes
        .iter()
        .map(|l| {
            PIECES
                .into_iter()
                .filter(|(p, _)| a_changer(l, *p))
                .map(|(_, o)| o)
                .collect::<Vec<_>>()
        })
        .find(|v| !v.is_empty())
        .unwrap_or_default();
    if b.demande_mw > b.capacite_mw * 0.95 && etat.niveau(IdBatiment::Centrale) >= 1 {
        for objet in pieces_a_acheter {
            if etat.stock(objet) < 1.0 && !en_route(etat, objet) && etat.tx >= 400 + j.reserve {
                j.essai(
                    etat,
                    &Action::Acheter {
                        objet: objet.into(),
                        quantite: 1.0,
                        ville: None,
                    },
                    t,
                    true,
                );
            }
        }
    }

    // La Fonderie (4000 TX) dès qu'une amélioration utile attend des lingots : le joueur met de côté pour elle.
    let fonderie = etat.installes.contains(&IdBatiment::Fonderie)
        || etat.stock("kit_fonderie") >= 1.0
        || en_route(etat, "kit_fonderie");
    let epargne = !fonderie
        && utiles(d, etat, &b, quais_pleins, j.reserve)
            .iter()
            .any(|id| {
                moteur::actions::cout_amelioration(d, *id, etat.niveau(*id) + 1)
                    .is_some_and(|c| c.materiaux.iter().any(|m| m.objet == "lingot_fer"))
            });
    // D1318 (Preda, 19/12 : « arme-le ») : un Poste de combat pour le Buggy (AstroCasse, 800 TX) et une Cellule d'énergie (150 TX) pour le faire marcher, pour prendre les camps
    // de bandits ; quand il ne met pas de côté pour la Fonderie et qu'il lui reste de quoi améliorer.
    let poste = etat.flottes.first().is_some_and(|f| {
        f.vaisseaux
            .iter()
            .any(|v| v.equipements.iter().any(|e| e == "veh_combat"))
    }) || etat.stock("veh_combat") >= 1.0
        || en_route(etat, "veh_combat");
    // Puis une tourelle Perçante (Defense Steel, 800 TX) pour le Poste, et de quoi tirer quatre combats.
    let monte = etat
        .flottes
        .first()
        .and_then(|f| f.vaisseaux.first())
        .is_some_and(|v| {
            v.contenus
                .get("veh_combat")
                .is_some_and(|c| c.keys().any(|o| o.starts_with("tourelle_")))
        });
    if poste
        && !monte
        && !epargne
        && etat.stock(TOURELLE_BUGGY) < 1.0
        && !en_route(etat, TOURELLE_BUGGY)
        && etat.tx >= 800 + 1000 + j.reserve
    {
        j.essai(
            etat,
            &Action::Acheter {
                objet: TOURELLE_BUGGY.into(),
                quantite: 1.0,
                ville: None,
            },
            t,
            true,
        );
    }
    let en_soute = etat
        .flottes
        .first()
        .and_then(|f| f.soute.get(MUNITIONS_BUGGY).copied())
        .unwrap_or(0.0);
    if monte
        && en_soute + etat.stock(MUNITIONS_BUGGY) < 20.0
        && !en_route(etat, MUNITIONS_BUGGY)
        && etat.tx >= 60 + j.reserve
    {
        j.essai(
            etat,
            &Action::Acheter {
                objet: MUNITIONS_BUGGY.into(),
                quantite: 40.0,
                ville: None,
            },
            t,
            true,
        );
    }
    // Sans exploration, il ne va pas aux camps : pas de Poste à payer.
    if explore
        && !poste
        && !epargne
        && !etat.flottes.is_empty()
        && etat.tx >= 950 + 1000 + j.reserve
    {
        // La Cellule d'abord ; sans quai libre pour elle, le Poste attend aussi.
        for objet in ["cellule_energie", "veh_combat"] {
            if etat.stock(objet) >= 1.0 || en_route(etat, objet) {
                continue;
            }
            let achat = Action::Acheter {
                objet: objet.into(),
                quantite: 1.0,
                ville: None,
            };
            if !j.essai(etat, &achat, t, true) {
                break;
            }
        }
    }
    if epargne && etat.tx >= 4000 + j.reserve {
        j.essai(
            etat,
            &Action::Acheter {
                objet: "kit_fonderie".into(),
                quantite: 1.0,
                ville: None,
            },
            t,
            true,
        );
    }

    // Le Recycleur (but du carnet) : après la Fonderie, avec les TX qui dorment ; il traite les scories.
    if j.malin && etat.installes.contains(&IdBatiment::Fonderie) {
        if etat.stock("kit_recycleur") >= 1.0 {
            let poser = Action::InstallerBatiment {
                objet: "kit_recycleur".into(),
            };
            j.essai(etat, &poser, t, true);
        } else if !etat.installes.contains(&IdBatiment::Recycleur)
            && !en_route(etat, "kit_recycleur")
            && etat.tx >= 3000 + j.reserve
        {
            let achat = Action::Acheter {
                objet: "kit_recycleur".into(),
                quantite: 1.0,
                ville: None,
            };
            j.essai(etat, &achat, t, true);
        }
        let scories = etat.stock("scories");
        if etat.installes.contains(&IdBatiment::Recycleur) && scories >= 1.0 {
            j.essai(etat, &Action::ChargerRecycleur { kg: scories }, t, false);
            let vider = Action::Vider {
                batiment: IdBatiment::Recycleur,
                partie: Some(stockage::Partie::Sortie),
                objet: None,
            };
            j.essai(etat, &vider, t, false);
        }
    }

    // D1143 : les plaques et le fil chez AstroCasse quand les améliorations des deux prochains niveaux en attendent, avec
    // au plus la moitié des TX au-dessus de la réserve (le reste paie les améliorations).
    for objet in ["plaque", "fil"] {
        let manque = (besoin_materiau(d, etat, objet) - etat.stock(objet)).ceil();
        let Some(prix) = d.article_achat(objet).and_then(|a| a.achat) else {
            continue;
        };
        let budget = (etat.tx - j.reserve).max(0) as f64 / 2.0;
        let q = manque.min((budget / prix).floor());
        if q >= 1.0 && !en_route(etat, objet) {
            j.essai(
                etat,
                &Action::Acheter {
                    objet: objet.into(),
                    quantite: q,
                    ville: None,
                },
                t,
                true,
            );
        }
    }

    // 4. Les améliorations : les utiles d'abord (dans l'ordre du profil s'il en donne un), puis les autres quand
    //    les TX débordent. Le premier refus de la plus urgente est noté : c'est ce qui bloque le joueur.
    let mut note = false;
    for _ in 0..40 {
        let b = bilan::calculer_avec(d, etat);
        let mut liste = utiles(d, etat, &b, quais_pleins, j.reserve);
        // D1592 : il se concentre sur ses bâtiments ; ce qu'il néglige ne suit que de loin, quand la base en a besoin.
        let dans = |l: &[String], id: IdBatiment| {
            l.iter().any(|p| p.eq_ignore_ascii_case(&format!("{id:?}")))
        };
        if !priorite.is_empty() {
            let siens: Vec<IdBatiment> = IdBatiment::TOUS
                .into_iter()
                .filter(|id| dans(priorite, *id) && etat.connecte(*id))
                .collect();
            let moyenne =
                siens.iter().map(|id| etat.niveau(*id)).sum::<u32>() / (siens.len() as u32).max(1);
            liste.retain(|id| !dans(neglige, *id) || etat.niveau(*id) < moyenne / 2);
            for id in siens {
                if !liste.contains(&id) {
                    liste.push(id);
                }
            }
            liste.sort_by_key(|id| etat.niveau(*id));
        }
        // D1552 : la Chambre de Commerce demande un niveau du Commandement : le joueur qui veut sa ligue le monte d'abord.
        if vise_ligue
            && etat.ligue.is_none()
            && etat.niveau(IdBatiment::Commandement) < d.ligues.niveau_commandement
        {
            liste.retain(|id| *id != IdBatiment::Commandement);
            liste.insert(0, IdBatiment::Commandement);
        }
        let autres: Vec<IdBatiment> = IdBatiment::TOUS
            .into_iter()
            // D1332 : le Labo ne sert qu'au niveau 1 ; ses niveaux suivants ne rapportent rien.
            .filter(|id| {
                !liste.contains(id)
                    && !dans(neglige, *id)
                    && *id != IdBatiment::TourDrones
                    && *id != IdBatiment::Labo
                    && etat.connecte(*id)
            })
            .collect();
        let mut fait = false;
        // D1313 : les autres bâtiments seulement avec une marge d'énergie (10 %) : leurs premiers niveaux coûtent peu, le
        // joueur ne monte pas ce qu'il ne peut pas alimenter.
        let marge = b.demande_mw <= b.capacite_mw * 0.9;
        let autres = if epargne || !marge {
            Vec::new()
        } else {
            autres
        };
        // Énergie très en dessous de la demande, et la Centrale peut monter (ni plaque ni fil ne manque) : on
        // n'améliore qu'elle.
        let centrale_libre = moteur::actions::cout_amelioration(
            d,
            IdBatiment::Centrale,
            etat.niveau(IdBatiment::Centrale) + 1,
        )
        .is_some_and(|c| {
            c.materiaux
                .iter()
                .all(|m| m.objet == "lingot_fer" || etat.stock(&m.objet) >= m.quantite)
        });
        let manque_energie = b.demande_mw > b.capacite_mw * 1.1 && centrale_libre;
        // D1143 : et le Commandement, qui donne le CPU que la Centrale demande à chaque tranche de niveaux (sinon le
        // joueur restait bloqué : la Centrale attendait du CPU, le Commandement n'était jamais monté).
        let liste: Vec<IdBatiment> = if manque_energie {
            let mut l: Vec<IdBatiment> = liste
                .into_iter()
                .filter(|id| *id == IdBatiment::Centrale)
                .collect();
            l.push(IdBatiment::Commandement);
            l
        } else {
            liste
        };
        let autres = if manque_energie { Vec::new() } else { autres };
        for (rang, id) in liste.iter().chain(autres.iter()).enumerate() {
            let utile = rang < liste.len();
            // Chaque tranche de 5 niveaux d'un bâtiment prend 1 CPU de plus : pris aux robots de la Foreuse s'il
            // n'en reste pas. Le joueur ne monte pas un bâtiment qui arrêterait un robot (sauf le Commandement,
            // qui donne du CPU).
            let tranche = d.batiments.regles.cpu_tranche_niveaux;
            let n = etat.niveau(*id);
            let prend_cpu = *id != IdBatiment::Commandement
                && bilan::cpu_du_niveau(n + 1, tranche) > bilan::cpu_du_niveau(n, tranche)
                && bilan::cpu_utilise(d, etat) + 1 + etat.foreuse.robots.len() as u32 > b.cpu_total;
            if prend_cpu {
                if utile && !note {
                    note = true;
                    // Le vrai frein est ce qui empêche le Commandement (le CPU) de monter.
                    let cle = match peut_ameliorer(d, etat, IdBatiment::Commandement, t) {
                        Err(Refus::MateriauxInsuffisants) => {
                            format!("CpuRobots/{}", manque(d, etat, IdBatiment::Commandement))
                        }
                        Err(r @ (Refus::TxInsuffisants | Refus::EtatTropBas)) => {
                            format!("CpuRobots/{}", nom_refus(&r))
                        }
                        _ => "CpuRobots".into(),
                    };
                    j.suivi.blocage(cle);
                }
                continue;
            }
            match peut_ameliorer(d, etat, *id, t) {
                Ok(cout) => {
                    let reserve = if utile {
                        j.reserve
                    } else {
                        j.reserve + 3 * cout.tx
                    };
                    if etat.tx - cout.tx >= reserve
                        && j.essai(etat, &Action::Ameliorer { batiment: *id }, t, true)
                    {
                        fait = true;
                        break;
                    }
                    if utile && !note {
                        note = true;
                        j.suivi.blocage("TxInsuffisants".into());
                    }
                }
                Err(Refus::RechargeEnCours) | Err(Refus::NiveauMax) => {}
                Err(refus) => {
                    if utile && !note {
                        note = true;
                        let cle = if refus == Refus::MateriauxInsuffisants {
                            manque(d, etat, *id)
                        } else {
                            nom_refus(&refus)
                        };
                        // Faute de lingots, la Fonderie (4000 TX) : on l'achète dès qu'on peut.
                        if cle == "Matériaux : lingot_fer"
                            && !etat.installes.contains(&IdBatiment::Fonderie)
                            && etat.stock("kit_fonderie") < 1.0
                            && !en_route(etat, "kit_fonderie")
                            && etat.tx >= 4000 + j.reserve
                        {
                            j.essai(
                                etat,
                                &Action::Acheter {
                                    objet: "kit_fonderie".into(),
                                    quantite: 1.0,
                                    ville: None,
                                },
                                t,
                                true,
                            );
                        }
                        if refus == Refus::CpuInsuffisant
                            && etat.commandement.personnel.len()
                                < d.production
                                    .commandement
                                    .places(etat.niveau(IdBatiment::Commandement))
                                    .saturating_sub(etat.commandement.baies.len())
                            && !en_route(etat, "androide_1")
                            && etat.tx >= 500 + j.reserve
                        {
                            j.essai(
                                etat,
                                &Action::Acheter {
                                    objet: "androide_1".into(),
                                    quantite: 1.0,
                                    ville: None,
                                },
                                t,
                                true,
                            );
                        }
                        j.suivi.blocage(cle);
                    }
                }
            }
        }
        if !fait {
            break;
        }
    }
}

const PIECES: [(Piece, &str); 3] = [
    (Piece::Pompe, "pompe_1"),
    (Piece::Chaudiere, "chaudiere_1"),
    (Piece::Turbine, "turbine_1"),
];

/// D1527 : le Régulateur (1 500 TX, au Bazar) fait suivre la demande à la Centrale : le joueur l'achète dès qu'il en a deux
/// fois le prix, le pose et passe en automatique. SIM_SANS_REGULATEUR : le même joueur sans lui, pour comparer.
fn regulateur(j: &mut Tentatives, etat: &mut EtatBase, t: i64) {
    use moteur::types::Outil;
    if std::env::var_os("SIM_SANS_REGULATEUR").is_some() || etat.centrale.mode == Mode::Auto {
        return;
    }
    if !etat.centrale.a_outil(Outil::Regulateur) {
        let Some(emplacement) = etat.centrale.outils.iter().position(Option::is_none) else {
            return;
        };
        if etat.stock("regulateur") < 1.0 {
            let en_route = etat.commandes.iter().any(|c| c.objet == "regulateur");
            if !en_route && etat.tx >= 3000 + j.reserve {
                let acheter = Action::Acheter {
                    objet: "regulateur".into(),
                    quantite: 1.0,
                    ville: None,
                };
                j.essai(etat, &acheter, t, true);
            }
            return;
        }
        let poser = Action::PoserOutil {
            emplacement,
            outil: Outil::Regulateur,
        };
        if !j.essai(etat, &poser, t, false) {
            return;
        }
    }
    let auto = Action::ReglerPuissance {
        mode: Mode::Auto,
        charge_pct: 100,
    };
    j.essai(etat, &auto, t, false);
}

/// Vrai si la première case de cet étage de la ligne est vide ou d'origine.
fn a_changer(ligne: &moteur::etat::Ligne, piece: Piece) -> bool {
    let place = match piece {
        Piece::Pompe => &ligne.pompes,
        Piece::Chaudiere => &ligne.chaudieres,
        Piece::Turbine => &ligne.turbines,
    };
    place.first().is_none_or(|g| g.is_none_or(|g| g == 0))
}

/// Ce qu'il faut d'un matériau pour les deux prochains niveaux de chaque bâtiment de la base.
fn besoin_materiau(d: &Donnees, etat: &EtatBase, objet: &str) -> f64 {
    IdBatiment::TOUS
        .into_iter()
        .filter(|id| etat.connecte(*id))
        .flat_map(|id| {
            (1..=2)
                .filter_map(move |k| moteur::actions::cout_amelioration(d, id, etat.niveau(id) + k))
        })
        .flat_map(|c| c.materiaux)
        .filter(|m| m.objet == objet)
        .map(|m| m.quantite)
        .sum()
}

/// D1548 : quand la caisse le permet, un module de tir « concentré » dans la première ligne qui a des tourelles et pas de module.
/// SIM_SANS_MODULE_TIR : le même joueur sans lui, pour comparer.
fn module_de_tir(j: &mut Tentatives, etat: &mut EtatBase, t: i64) {
    const MODULE: &str = "module_concentre";
    if std::env::var_os("SIM_SANS_MODULE_TIR").is_some() {
        return;
    }
    let lignes = moteur::perimetre::lignes(j.d, etat);
    let Some(ligne) = lignes
        .iter()
        .position(|l| l.module.is_none() && l.tourelles.len() >= 2)
    else {
        return;
    };
    if etat.stock(MODULE) >= 1.0 {
        let poser = Action::PoserModuleTir {
            ligne,
            objet: MODULE.into(),
        };
        j.essai(etat, &poser, t, false);
    } else if etat.tx >= 1800 + 2 * j.reserve && !etat.commandes.iter().any(|c| c.objet == MODULE) {
        let acheter = Action::Acheter {
            objet: MODULE.into(),
            quantite: 1.0,
            ville: None,
        };
        j.essai(etat, &acheter, t, false);
    }
}

/// D1588 : il porte la dose quand sa base a au moins ces chances.
const CHANCES_DOSE_PCT: f64 = 60.0;

/// D1588 : la prochaine étape de la quête est trop forte pour sa base : il se prépare.
fn dose_trop_forte(d: &Donnees, etat: &EtatBase, t: i64) -> bool {
    moteur::toxine::du_moment(d, etat).is_some_and(|m| m.toxine.as_ref().is_some_and(|x| !x.repete))
        && moteur::toxine::apercu(d, etat, t, usize::MAX)
            .is_some_and(|a| a.chances.repoussee_pct < CHANCES_DOSE_PCT)
}

/// Après une vague perdue, ou pour l'étape suivante de la quête (D1588), une tourelle de génération I (800 TX) à la place d'une
/// vieille tourelle.
fn defendre(j: &mut Tentatives, etat: &mut EtatBase, t: i64, vague_perdue: bool, se_prepare: bool) {
    let d = j.d;
    const NEUVE: &str = "tourelle_magique_1";
    // D2081 : neuve à l'Entrepôt ou démontée au Périmètre ; D2082 : il attend qu'une vieille soit démontée avant la suivante.
    let en_route = etat.tranchees.tours.iter().any(|q| q.ote);
    if !en_route && moteur::perimetre::stock(etat, NEUVE) >= 1.0 {
        let places = d
            .production
            .perimetre
            .places(etat.niveau(IdBatiment::Perimetre));
        if etat.tourelles.len() >= places {
            if let Some(position) = etat.tourelles.iter().position(|o| o.ends_with("_0")) {
                j.essai(etat, &Action::RetirerTourelle { position }, t, false);
            }
        }
        j.essai(
            etat,
            &Action::PoserTourelle {
                objet: NEUVE.into(),
                ligne: None,
            },
            t,
            true,
        );
    }
    let vieilles = etat.tourelles.iter().filter(|o| o.ends_with("_0")).count();
    let places = d
        .production
        .perimetre
        .places(etat.niveau(IdBatiment::Perimetre));
    // D1588 : toutes ses places tiennent déjà une tourelle neuve : il lui en faut d'autres, donc un Périmètre plus haut.
    if se_prepare && vieilles == 0 && etat.tourelles.len() >= places {
        let batiment = IdBatiment::Perimetre;
        j.essai(etat, &Action::Ameliorer { batiment }, t, false);
    }
    let commandee = etat.commandes.iter().any(|c| c.objet == NEUVE);
    if (vague_perdue || se_prepare)
        && (vieilles > 0 || etat.tourelles.len() < places)
        && !commandee
        && etat.tx >= 800 + j.reserve
    {
        j.essai(
            etat,
            &Action::Acheter {
                objet: NEUVE.into(),
                quantite: 1.0,
                ville: None,
            },
            t,
            true,
        );
    }
}

/// D1537 : l'imprévu de la colonie : les réponses à tour de rôle, la première qu'il peut payer.
fn repondre_a_l_imprevu(j: &mut Tentatives, etat: &mut EtatBase, t: i64) {
    // SIM_SANS_IMPREVUS : le même joueur sans les imprévus, pour comparer.
    if std::env::var_os("SIM_SANS_IMPREVUS").is_some() {
        return;
    }
    let Some(i) = moteur::incidents::ouvert(j.d, etat, t) else {
        return;
    };
    let n = i.option.len();
    for k in 0..n {
        let o = &i.option[(etat.incidents.n as usize + k) % n];
        let action = Action::RepondreIncident {
            incident: i.id.clone(),
            option: o.id.clone(),
        };
        if j.essai(etat, &action, t, true) {
            return;
        }
    }
}

/// D1525, D1549 : pour un Worker, une épreuve de montage par connexion, avec le montage de référence le plus simple. Rend le nombre d'épreuves
/// réussies.
fn passer_une_epreuve(j: &mut Tentatives, etat: &mut EtatBase, t: i64) -> Option<usize> {
    // SIM_SANS_EPREUVES : le même joueur sans les épreuves, pour comparer.
    if etat.ligue != Some(moteur::types::Ligue::Worker)
        || std::env::var_os("SIM_SANS_EPREUVES").is_some()
    {
        return None;
    }
    let (piece, ids) = moteur::epreuves::REFERENCES
        .iter()
        .find(|(piece, _)| !etat.epreuves.contains_key(*piece))?;
    if !moteur::epreuves::ouverte(j.d, etat, piece) {
        return None;
    }
    let fiche = j.d.epreuves.fiche(piece)?;
    let montage = moteur::epreuves::caler(fiche, &moteur::faconneuse::exemple(ids[0])?);
    let presenter = Action::PresenterEpreuve {
        piece: (*piece).into(),
        montage,
    };
    j.essai(etat, &presenter, t, true)
        .then_some(etat.epreuves.len())
}

/// Le premier matériau qui manque pour améliorer ce bâtiment.
fn manque(d: &Donnees, etat: &EtatBase, id: IdBatiment) -> String {
    let cout = moteur::actions::cout_amelioration(d, id, etat.niveau(id) + 1);
    cout.and_then(|c| {
        c.materiaux
            .into_iter()
            .find(|m| etat.stock(&m.objet) + 1e-9 < m.quantite)
    })
    .map_or("MateriauxInsuffisants".into(), |m| {
        format!("Matériaux : {}", m.objet)
    })
}
