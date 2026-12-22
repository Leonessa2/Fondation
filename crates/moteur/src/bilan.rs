//! Le bilan d'une base à un instant donné : énergie, CPU / GPU, état, et tous les débits.
//!
//! Tout y est **constant tant que rien ne change** (un stock qui se vide, l'Entrepôt qui se
//! remplit, une action du joueur). C'est ce qui permet à [`crate::temps::avancer`] de sauter
//! d'un changement au suivant sans boucle à la seconde.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::{
    debit_au_niveau, Donnees, PartSortie, RecetteFaconneuse, RoleBatiment, SOUS_SOL,
};
use crate::energie::{self, CalculCentrale};
use crate::etat::{cle_commande, cle_dans, objet_dans, EtatBase, EtatRecette, EPSILON};
use crate::stockage;
use crate::types::IdBatiment;

/// Pourquoi une machine ne tourne pas à plein régime.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Frein {
    /// Aucune recette choisie.
    SansRecette,
    /// Aucun robot posé (Foreuse).
    SansRobot,
    /// Pas assez de GPU : des robots restent à l'arrêt.
    SansCpu,
    /// Une entrée manque dans l'Entrepôt.
    EntreeManquante,
    /// L'Entrepôt est plein : plus rien n'entre.
    EntrepotPlein,
    /// La Centrale ne fournit pas assez : la machine tourne au prorata.
    SansEnergie,
    /// L'état de la base est dégradé : le rendement baisse.
    EtatDegrade,
    /// Le nombre commandé est fabriqué : la machine attend une autre commande (D572).
    CommandeFinie,
    /// Rien de chargé dans le bâtiment (D572).
    RienACharger,
    /// Le stockage du bâtiment est plein : videz-le vers l'Entrepôt (D572).
    StockagePlein,
    /// Il manque le module qui ouvre cette fonction (D572).
    ModuleManquant,
    /// D988 : la source ne donne pas plus à sa profondeur ; une recherche permet de creuser.
    Plafond,
}

/// Ce que fait une machine de production.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Machine {
    /// Débit nominal à ce niveau, par heure (kg traités, ou assemblages pour la Façonneuse).
    pub capacite_h: f64,
    /// Débit réel en ce moment, par heure.
    pub debit_h: f64,
    pub frein: Option<Frein>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Bilan {
    // --- énergie ---
    /// Consommation de chaque bâtiment (avec ses robots, ses baies…), en MW.
    pub consommation_mw: BTreeMap<IdBatiment, f64>,
    pub demande_mw: f64,
    /// D1527 : la demande quand toutes les machines tournent (celle à prévoir avant de monter un niveau).
    #[serde(default)]
    pub demande_pleine_mw: f64,
    /// D1527 : les machines au ralenti, qui n'ont rien à faire : elles tirent moins de courant.
    #[serde(default)]
    pub au_ralenti: Vec<IdBatiment>,
    /// Part de la demande servie d'abord (Commandement, défense : D303).
    pub prioritaire_mw: f64,
    pub centrale: CalculCentrale,
    /// Charge appliquée à la Centrale (1.0 = 100 %).
    pub charge: f64,
    /// Ce que la Centrale donnerait au maximum sans surcadencer (ou à la charge actuelle si elle est plus haute).
    pub capacite_mw: f64,
    pub etat_centrale_pct: f64,
    pub surcharge_centrale_pct: f64,
    pub usure_pct_h: f64,
    pub stock_combustible_kg: f64,
    pub capacite_combustible_kg: f64,
    /// Heures de combustible restantes au rythme actuel (absent si rien ne brûle).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub autonomie_h: Option<f64>,
    /// Part d'énergie reçue par les bâtiments ordinaires (0 à 1).
    pub alimentation: f64,
    /// Part d'énergie reçue par le Commandement et la défense (0 à 1).
    pub alimentation_prioritaire: f64,

    // --- état de la base (D130) ---
    /// D1414 : les points d'état que perd chaque bâtiment poussé au-delà de ses capacités (stockage, courant de la
    /// Centrale, CPU du Commandement) ; absent s'il les respecte.
    #[serde(default)]
    #[ts(type = "Partial<Record<IdBatiment, number>>")]
    pub surcharges: BTreeMap<IdBatiment, f64>,
    pub etat_base_pct: f64,
    /// Rendement = état² (0 à 1) : multiplie la production.
    pub rendement: f64,

    // --- CPU / GPU ---
    pub cpu_utilise: u32,
    pub cpu_total: u32,
    pub robots_actifs: u32,

    // --- Entrepôt et production ---
    pub entrepot_kg: f64,
    pub entrepot_capacite_kg: f64,
    pub entrepot_surcharge_pct: f64,
    /// Vrai quand l'Entrepôt a plus de 30 % en trop : plus rien n'entre.
    pub entrepot_bloque: bool,
    /// L'électricité livrée par le réseau de la Capitale (D697), en MW : elle s'ajoute à la Centrale.
    #[serde(default)]
    pub reseau_mw: f64,
    /// Ce que la base tire de chaque réseau par heure (D860) : MWh d'électricité, m³ d'eau, kg de gaz.
    #[serde(default)]
    #[ts(type = "Record<string, number>")]
    pub reseau_conso: BTreeMap<String, f64>,
    /// Variation de l'Entrepôt en kg par heure.
    pub entrepot_kg_h: f64,
    /// Variation de chaque objet de l'Entrepôt, par heure (kg ou unités).
    pub debits: BTreeMap<String, f64>,
    pub machines: BTreeMap<IdBatiment, Machine>,
    /// D1433 : l'allure de la Cuisine (1 : ses fournées durent leur temps).
    #[serde(default)]
    pub regime_cuisine: f64,
    /// D1183 : les lignes de la Façonneuse qui tournent en même temps que la principale.
    #[serde(default)]
    pub lignes_paralleles: Vec<LigneParallele>,
    /// D1189 : le rayon (u) où le radar du Périmètre repère les pillards autour de la colonie (0 : aucun).
    #[serde(default)]
    pub radar_u: f64,
    /// D1300 : la portée de vue de la colonie (u) : celle du radar s'il porte plus loin, sinon sa vue ; et la chance
    /// (%) qu'elle voie un pillard qui y passe.
    #[serde(default)]
    pub vue_u: f64,
    #[serde(default)]
    pub vue_pct: f64,
}

/// D1183 : une ligne de la Façonneuse qui tourne en même temps que la principale : sa recette (`ligne:N`), son CPU et
/// ses MW (0 une fois sa commande faite), et ce qu'elle fait.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LigneParallele {
    pub recette: String,
    pub cpu: u32,
    pub mw: f64,
    pub machine: Machine,
}

/// CPU occupé par un bâtiment de ce niveau : 1 par tranche de 5 niveaux, aucun au niveau 0.
pub fn cpu_du_niveau(niveau: u32, tranche: u32) -> u32 {
    if niveau == 0 {
        0
    } else {
        (niveau - 1) / tranche + 1
    }
}

/// Consommation d'un bâtiment seul : c0 × (1 + 0,15 × (n−1)), ou le quart de c0 au niveau 0.
pub fn consommation_batiment_mw(d: &Donnees, id: IdBatiment, niveau: u32) -> f64 {
    let regles = &d.batiments.regles;
    let c0 = d.batiments.fiche(id).c0_mw;
    if niveau == 0 {
        c0 * regles.part_conso_niveau_0
    } else {
        c0 * (1.0 + regles.conso_par_niveau * (niveau as f64 - 1.0))
    }
}

/// CPU donné par l'Opérateur (l'IA du joueur), le personnel et les baies de calcul du Commandement.
pub fn cpu_total(d: &Donnees, etat: &EtatBase) -> u32 {
    let regles = &d.production.commandement;
    let ia = if etat.commandement.ia {
        regles.ia_cpu
    } else {
        0
    };
    let personnel: u32 = etat
        .commandement
        .personnel
        .iter()
        .map(|&g| regles.cpu(g))
        .sum();
    // D1475 : les baies de calcul aussi.
    let baies: u32 = etat
        .commandement
        .baies
        .iter()
        .map(|&g| regles.cpu_baie(g))
        .sum();
    ia + personnel + baies
}

/// CPU occupé par les bâtiments (tous sauf le Commandement) et, D943, par les modules de ligne.
pub fn cpu_utilise(d: &Donnees, etat: &EtatBase) -> u32 {
    let batiments: u32 = etat
        .batiments
        .iter()
        .filter(|(id, _)| **id != IdBatiment::Commandement)
        .map(|(_, b)| cpu_du_niveau(b.niveau, d.batiments.regles.cpu_tranche_niveaux))
        .sum();
    batiments + crate::modules_ligne::cpu(d, etat)
}

struct Robots {
    actifs: u32,
    /// kg/h de chaque robot au travail, dans l'ordre de pose (sa ligne : position / robots par ligne).
    par_robot: Vec<f64>,
    kg_h: f64,
    kg_h_poses: f64,
    mw: f64,
}

/// D1475 (Preda, 21/12 : « l'Excavation doit pouvoir utiliser tous les ROBX que je lui mets ») : ils tournent tous, un
/// CPU chacun ; ce qu'ils prennent en trop fait baisser l'état du Commandement, donc de la colonie.
fn robots(d: &Donnees, etat: &EtatBase) -> Robots {
    let mut r = Robots {
        actifs: 0,
        par_robot: Vec::new(),
        kg_h: 0.0,
        kg_h_poses: 0.0,
        mw: 0.0,
    };
    for &generation in &etat.foreuse.robots {
        let Some(fiche) = d.production.foreuse.robx(generation) else {
            continue;
        };
        r.kg_h_poses += fiche.kg_h;
        r.actifs += 1;
        r.kg_h += fiche.kg_h;
        r.par_robot.push(fiche.kg_h);
        r.mw += fiche.mw;
    }
    r
}

struct Flux {
    debits: BTreeMap<String, f64>,
    machines: BTreeMap<IdBatiment, Machine>,
    paralleles: Vec<LigneParallele>,
}

fn ajouter(debits: &mut BTreeMap<String, f64>, objet: &str, quantite: f64) {
    if quantite != 0.0 {
        *debits.entry(objet.to_string()).or_insert(0.0) += quantite;
    }
}

/// Ce qu'une machine peut prendre d'un objet : sans limite s'il y en a en stock, sinon au plus
/// ce qui arrive en ce moment (les machines en amont, moins ce que d'autres ont déjà pris).
fn disponible(etat: &EtatBase, debits: &BTreeMap<String, f64>, objet: &str) -> Option<f64> {
    if etat.stock(objet) > EPSILON {
        None
    } else {
        Some(debits.get(objet).copied().unwrap_or(0.0).max(0.0))
    }
}

fn limiter(capacite: f64, disponible: Option<f64>) -> f64 {
    match disponible {
        None => capacite,
        Some(max) => capacite.min(max),
    }
}

fn frein_machine(capacite: f64, nominal: f64, debit: f64, alimentation: f64) -> Option<Frein> {
    if debit < capacite - 1e-9 {
        Some(Frein::EntreeManquante)
    } else if alimentation < 1.0 - 1e-9 {
        Some(Frein::SansEnergie)
    } else if capacite < nominal - 1e-9 {
        Some(Frein::EtatDegrade)
    } else {
        None
    }
}

/// Les débits de la chaîne de production (D63 : tout passe par l'Entrepôt), pour une Foreuse
/// tournant à `part_foreuse` de son régime (moins de 1 quand l'Entrepôt est plein).
fn flux(
    d: &Donnees,
    etat: &EtatBase,
    robots: &Robots,
    alimentation: f64,
    rendement: f64,
    part_foreuse: f64,
) -> Flux {
    let p = &d.production;
    let facteur = alimentation * rendement;
    // Les machines de fabrication d'un Worker tournent plus vite (D584) : leur débit nominal monte.
    let atelier = 1.0 + etat.fiche_ligue(d).map_or(0.0, |l| l.debit_pct) / 100.0;
    // Une machine pas encore reconnectée (prise en main, D524) ne tourne pas.
    let branche = |id: IdBatiment| if etat.connecte(id) { 1.0 } else { 0.0 };
    let mut debits = BTreeMap::new();
    let mut machines = BTreeMap::new();

    // Excavation (D549) : chaque ligne puise dans sa source. Le sous-sol donne le
    // mélange des roches brutes (pendant la prise en main : le minerai brut), un gisement sa roche.
    // Une Foreuse corrompue par l'Essaim ne fore plus (D694).
    let corrompue = if etat.arrete(IdBatiment::Foreuse) {
        0.0
    } else {
        1.0
    };
    let libre = etat.tutoriel >= crate::etat::TUTO_LIBRE;
    // D887 : en jeu libre, ce que fore l'Excavation va dans son propre stockage, que le joueur vide vers
    // l'Entrepôt ; plein, elle s'arrête.
    let stockage_plein = libre && crate::stockage::place_kg(d, etat, IdBatiment::Foreuse) <= 1e-6;
    let ouverte = if stockage_plein { 0.0 } else { 1.0 };
    // La victoire à l'Effort de Guerre (D800) : la Foreuse extrait plus.
    let part =
        facteur * part_foreuse * corrompue * ouverte * crate::effort::facteur_extraction(d, etat);
    let par_ligne = p.foreuse.par_ligne(etat.niveau(IdBatiment::Foreuse)).max(1);
    let dans = |roche: &str| cle_dans(IdBatiment::Foreuse, roche);
    // D988, D993 : ce que les ROBX tirent de chaque source à la profondeur de leur ligne, puis le plafond de cette
    // profondeur, partagé par les lignes qui y creusent la même source (en jeu libre).
    let mut par_source: BTreeMap<(&str, u32), f64> = BTreeMap::new();
    for (position, kg_h) in robots.par_robot.iter().enumerate() {
        let ligne = position / par_ligne;
        let source = etat
            .foreuse
            .sources
            .get(ligne)
            .map_or(SOUS_SOL, String::as_str);
        let m = crate::recherches::m_ligne(d, etat, ligne);
        *par_source.entry((source, m)).or_insert(0.0) += kg_h * part;
    }
    let mut plafonne = false;
    let mut brut = 0.0;
    for ((source, m), tire) in par_source {
        let niveau = crate::recherches::niveaux(d, source)
            .iter()
            .find(|n| n.m == m);
        let plafond = match niveau {
            Some(n) if libre => Some(crate::recherches::plafond_kg_h(d, n) * part.min(1.0)),
            _ => None,
        };
        // À sa profondeur, le sous-sol ne donne que ses roches (la roche brute de la planète à −50 m) ; sans
        // profondeur décrite, le mélange de roches.toml.
        let profond = niveau
            .map(crate::recherches::melange_sous_sol)
            .unwrap_or_default();
        let melange: Vec<(&str, f64)> = if profond.is_empty() {
            d.roches.melange_sous_sol()
        } else {
            profond.iter().map(|(r, q)| (r.as_str(), *q)).collect()
        };
        let kg = match plafond {
            Some(p) if tire > p + 1e-9 => {
                plafonne = true;
                p
            }
            _ => tire,
        };
        brut += kg;
        if source != SOUS_SOL {
            ajouter(&mut debits, &dans(source), kg);
        } else if libre {
            for (roche, q) in &melange {
                ajouter(&mut debits, &dans(roche), kg * q);
            }
        } else {
            ajouter(&mut debits, &p.foreuse.objet, kg);
        }
    }
    let frein = if etat.foreuse.robots.is_empty() {
        Some(Frein::SansRobot)
    } else if stockage_plein {
        Some(Frein::StockagePlein)
    } else if part_foreuse < 1.0 - 1e-9 {
        Some(Frein::EntrepotPlein)
    } else if alimentation < 1.0 - 1e-9 {
        Some(Frein::SansEnergie)
    } else if rendement < 1.0 - 1e-9 {
        Some(Frein::EtatDegrade)
    } else if plafonne {
        Some(Frein::Plafond)
    } else {
        None
    };
    machines.insert(
        IdBatiment::Foreuse,
        Machine {
            capacite_h: robots.kg_h_poses,
            debit_h: brut,
            frein,
        },
    );

    // Raffinerie (D549, D572) : ses lignes traitent ce qu'on a chargé dans son stockage (minerai brut,
    // roches), sans menu : la ligne i prend la i-ième matière chargée. Il en sort des minerais et des
    // scories, rangés dans son stockage ; le reste se perd.
    let rb = IdBatiment::Raffinerie;
    let niveau = etat.niveau(rb);
    let nominal =
        debit_au_niveau(p.raffinerie.base_kg_h, p.raffinerie.par_niveau, niveau) * atelier;
    let capacite = nominal * facteur * branche(rb);
    let mut chargees: Vec<(String, &[PartSortie])> = Vec::new();
    if etat.stock(&p.raffinerie.charge) > EPSILON {
        chargees.push((p.raffinerie.charge.clone(), &p.raffinerie.sorties));
    }
    for cle in etat.entrepot.keys() {
        let Some(objet) = objet_dans(rb, cle) else {
            continue;
        };
        // Minerai brut, roches, et D1153 le charbon (→ carburant).
        if let Some(sorties) = p
            .raffinerie
            .traite(&d.roches, &etat.raffinerie.ordre, objet)
        {
            chargees.push((cle.clone(), sorties));
        }
    }
    // D1100 : dans l'ordre de la file du joueur (l'ancienne charge de minerai brut reste devant).
    let rang = |cle: &str| {
        objet_dans(rb, cle)
            .and_then(|o| etat.raffinerie.ordre.iter().position(|x| x == o))
            .unwrap_or(usize::MAX)
    };
    let devant = usize::from(etat.stock(&p.raffinerie.charge) > EPSILON);
    chargees[devant..].sort_by_key(|(cle, _)| rang(cle));
    let lignes = p.raffinerie.lignes(niveau);
    // D1475 : sa Sortie pleine, elle s'arrête jusqu'à ce qu'on la vide.
    let sortie_pleine = libre && crate::stockage::place_sortie_kg(d, etat, rb) <= 1e-6;
    let capacite = if sortie_pleine { 0.0 } else { capacite };
    let mut traite = 0.0;
    // D1408 : ce que les lignes traiteraient avec toute leur matière (une roche à `part_roches`), pour le frein.
    let mut attendu = 0.0;
    let mut attendu_nominal = 0.0;
    let actives = if chargees.is_empty() {
        0.0
    } else {
        lignes as f64
    };
    if !chargees.is_empty() {
        for i in 0..lignes {
            let (source, sorties) = &chargees[i % chargees.len()];
            // D1197 : une roche se traite plus lentement que le minerai brut.
            let roche = objet_dans(rb, source).is_some_and(|o| d.roches.roche(o).is_some());
            let part = if roche { p.raffinerie.part_roches } else { 1.0 };
            let entree = limiter(capacite * part, disponible(etat, &debits, source));
            attendu += capacite * part;
            attendu_nominal += nominal * part;
            ajouter(&mut debits, source, -entree);
            for sortie in *sorties {
                ajouter(
                    &mut debits,
                    &cle_dans(rb, &sortie.objet),
                    entree * sortie.part,
                );
            }
            traite += entree;
        }
    }
    machines.insert(
        rb,
        Machine {
            capacite_h: nominal * f64::max(actives, 1.0),
            debit_h: traite,
            frein: if chargees.is_empty() {
                Some(Frein::RienACharger)
            } else if sortie_pleine {
                Some(Frein::StockagePlein)
            } else {
                // D1408 (Kewop, 20/12) : une ligne de roche à mi-débit (D1197) n'« attend » pas sa matière première.
                frein_machine(attendu, attendu_nominal, traite, alimentation)
            },
        },
    );

    // Fonderie (D572) : le minerai chargé dans son stockage → lingots + un peu de déchets, rangés dans
    // son stockage, jusqu'au nombre commandé.
    let fb = IdBatiment::Fonderie;
    // D1153 : 1 + n/10 lignes de fonte, chacune au débit du niveau.
    let nominal = debit_au_niveau(p.fonderie.base_kg_h, p.fonderie.par_niveau, etat.niveau(fb))
        * atelier
        * p.fonderie.lignes(etat.niveau(fb)) as f64;
    let recette = etat
        .fonderie
        .recette
        .as_ref()
        .and_then(|id| p.fonderie.recettes.iter().find(|r| &r.id == id));
    let machine = match recette {
        None => Machine {
            capacite_h: nominal,
            debit_h: 0.0,
            frein: Some(Frein::SansRecette),
        },
        Some(recette) => {
            let capacite = nominal * facteur * branche(fb);
            // D1148 (maquette) : le minerai chargé dans la Fonderie d'abord (d'avant D1148), puis celui de l'Entrepôt ; les
            // coulées et les déchets vont à l'Entrepôt.
            let source = cle_dans(fb, &recette.entree);
            let charge = disponible(etat, &debits, &source);
            let au_depot = disponible(etat, &debits, &recette.entree);
            let dispo = match (charge, au_depot) {
                (Some(a), Some(b)) => Some(a + b),
                _ => None,
            };
            // D1601 : ce que prend une coulée dépend de la matière (minerai, ferraille, débris).
            let par_coulee = p.fonderie.kg(recette);
            let mut entree = limiter(capacite, dispo);
            let reste = reste_commande(etat, &debits, &cle_commande(fb), &etat.fonderie);
            if let Some(reste) = reste {
                entree = entree.min(reste * par_coulee);
            }
            let lingots = entree / par_coulee;
            let du_charge = match charge {
                None => entree,
                Some(c) => entree.min(c),
            };
            ajouter(&mut debits, &source, -du_charge);
            ajouter(&mut debits, &recette.entree, -(entree - du_charge));
            ajouter(&mut debits, &recette.sortie, lingots);
            ajouter(
                &mut debits,
                &p.fonderie.dechets,
                lingots * p.fonderie.dechets_kg(recette),
            );
            if reste.is_some() {
                ajouter(&mut debits, &cle_commande(fb), -lingots);
            }
            Machine {
                capacite_h: nominal,
                debit_h: entree,
                frein: if reste.is_some_and(|r| r <= EPSILON) {
                    Some(Frein::CommandeFinie)
                } else {
                    frein_machine(capacite, nominal, entree, alimentation)
                },
            }
        }
    };
    machines.insert(fb, machine);

    // Façonneuse (D572) : 2 à 4 objets chargés → un objet, jusqu'au nombre commandé. D1124 : avec une ligne sauvegardée,
    // une coulée (un lingot) → les pièces de la ligne et ses débris, au rythme de la ligne (D356).
    let ligne = etat
        .faconneuse
        .recette
        .as_deref()
        .and_then(|id| crate::faconneuse::ligne(etat, id));
    let nominal = match ligne {
        Some(l) => 3600.0 / crate::faconneuse::temps_coulee_s(d, etat, l),
        None => debit_au_niveau(
            p.faconneuse.base_par_h,
            p.faconneuse.par_niveau,
            etat.niveau(IdBatiment::Faconneuse),
        ),
    } * atelier;
    let de_ligne = etat
        .faconneuse
        .recette
        .as_deref()
        .and_then(|id| crate::faconneuse::recette(d, etat, id));
    let recette = de_ligne.as_ref().or_else(|| {
        etat.faconneuse
            .recette
            .as_ref()
            .and_then(|id| p.faconneuse.recettes.iter().find(|r| &r.id == id))
    });
    // D1185 : une ligne prend le CPU de ses machines ; s'il en manque, toutes les lignes ralentissent.
    let part = crate::faconneuse::part_cpu(d, etat);
    let part_principale = if ligne.is_some() { part } else { 1.0 };
    let capacite = nominal * part_principale * facteur * branche(IdBatiment::Faconneuse);
    let mut machine = assembler(
        etat,
        &mut debits,
        IdBatiment::Faconneuse,
        &etat.faconneuse,
        recette,
        (nominal, capacite, alimentation),
    );
    if part_principale < 1.0 - 1e-9 && machine.frein != Some(Frein::CommandeFinie) {
        machine.frein = Some(Frein::SansCpu);
    }
    machines.insert(IdBatiment::Faconneuse, machine);

    // D1183 : les lignes qui tournent en même temps, chacune à son rythme (D356), ralenties si le CPU manque.
    let actives: Vec<&str> = crate::faconneuse::paralleles(etat)
        .filter_map(|(m, _)| m.recette.as_deref())
        .collect();
    let mut paralleles = Vec::new();
    for m in &etat.faconneuse_paralleles {
        let Some(id) = m.recette.as_deref() else {
            continue;
        };
        let Some(l) = crate::faconneuse::ligne(etat, id) else {
            continue;
        };
        let nominal = 3600.0 / crate::faconneuse::temps_coulee_s(d, etat, l) * atelier;
        let recette = crate::faconneuse::recette(d, etat, id);
        let capacite = nominal * part * facteur * branche(IdBatiment::Faconneuse);
        let mut machine = assembler_cle(
            etat,
            &mut debits,
            IdBatiment::Faconneuse,
            m,
            recette.as_ref(),
            (nominal, capacite, alimentation),
            &crate::faconneuse::cle_commande_ligne(id),
        );
        if part < 1.0 - 1e-9 && machine.frein != Some(Frein::CommandeFinie) {
            machine.frein = Some(Frein::SansCpu);
        }
        let active = actives.contains(&id);
        paralleles.push(LigneParallele {
            recette: id.to_string(),
            cpu: if active {
                crate::faconneuse::cpu_ligne(&d.faconneuse_lignes, l)
            } else {
                0
            },
            mw: if active { l.mesures.mw } else { 0.0 },
            machine,
        });
    }

    // D1149 : l'Assembleuse, comme un atelier : ses recettes (maquette de l'atelier), jusqu'au nombre commandé.
    let ab = IdBatiment::Assembleuse;
    // D1157 : une ligne de plus tous les 10 niveaux, dès le début.
    let nominal = debit_au_niveau(
        p.assembleuse.base_par_h,
        p.assembleuse.par_niveau,
        etat.niveau(ab),
    ) * p.assembleuse.lignes(etat.niveau(ab)) as f64
        * atelier;
    let recette = etat
        .assembleuse
        .recette
        .as_ref()
        .and_then(|id| p.assembleuse.recettes.iter().find(|r| &r.id == id));
    let capacite = nominal * facteur * branche(ab);
    let machine = assembler(
        etat,
        &mut debits,
        ab,
        &etat.assembleuse,
        recette,
        (nominal, capacite, alimentation),
    );
    machines.insert(ab, machine);

    // D1176 : le Constructeur fait les moules de la Fonderie, comme un atelier, en attendant son mini-jeu.
    let kb = IdBatiment::Constructeur;
    if etat.installe(kb) {
        let nominal = debit_au_niveau(
            p.constructeur.base_par_h,
            p.constructeur.par_niveau,
            etat.niveau(kb),
        ) * atelier;
        let recette = etat
            .constructeur
            .recette
            .as_ref()
            .and_then(|id| p.constructeur.recettes.iter().find(|r| &r.id == id));
        // D1628 : le plan de montage de la base raccourcit la recette.
        let montee = recette
            .filter(|r| etat.plans_montage.contains_key(&r.id))
            .map(|r| RecetteFaconneuse {
                duree: Some(r.temps() * crate::montages::part(d, etat, &r.id)),
                ..r.clone()
            });
        let recette = montee.as_ref().or(recette);
        let capacite = nominal * facteur * branche(kb);
        let machine = assembler(
            etat,
            &mut debits,
            kb,
            &etat.constructeur,
            recette,
            (nominal, capacite, alimentation),
        );
        machines.insert(kb, machine);
    }

    // Chantier (D572) : avec la presse, il fabrique des pièces de la Centrale, comme la Façonneuse.
    let cb = IdBatiment::Chantier;
    let nominal = debit_au_niveau(
        p.chantier.base_par_h,
        p.chantier.par_niveau,
        etat.niveau(cb),
    ) * atelier
        // D986 : l'équipe d'Agency au Chantier.
        * crate::locations::facteur_chantier(d, etat, etat.calcule_le);
    let recette = etat
        .chantier
        .recette
        .as_ref()
        .and_then(|id| p.chantier.recettes.iter().find(|r| &r.id == id));
    let capacite = nominal * facteur * branche(cb);
    let machine = match recette {
        Some(r) if r.module.as_ref().is_some_and(|m| !etat.module_pose(cb, m)) => Machine {
            capacite_h: nominal,
            debit_h: 0.0,
            frein: Some(Frein::ModuleManquant),
        },
        _ => assembler(
            etat,
            &mut debits,
            cb,
            &etat.chantier,
            recette,
            (nominal, capacite, alimentation),
        ),
    };
    machines.insert(cb, machine);

    // Recycleur (D552, D572) : broie ce qu'on lui a chargé, puis, avec le bras chargeur et en
    // automatique, les scories de l'Entrepôt. Ce qu'il récupère sort dans son stockage ; le reste part
    // en poussière. Stockage plein : il ne se sert plus dans l'Entrepôt.
    let r = &p.recycleur;
    let yb = IdBatiment::Recycleur;
    let nominal = debit_au_niveau(r.base_kg_h, r.par_niveau, etat.niveau(yb));
    let capacite = nominal * facteur * branche(yb);
    let mut sources = vec![r.charge.clone()];
    sources.extend(r.broyables.iter().map(|o| cle_dans(yb, o)));
    let mut broye = 0.0;
    for source in &sources {
        if etat.stock(source) <= EPSILON {
            continue;
        }
        let prise = limiter(capacite - broye, disponible(etat, &debits, source));
        ajouter(&mut debits, source, -prise);
        broye += prise;
    }
    let bras = etat.module_pose(yb, &r.module_auto);
    let plein = stockage::place_sortie_kg(d, etat, yb) <= 1e-6;
    let prises = if etat.recycleur.auto && bras && !plein {
        limiter(capacite - broye, disponible(etat, &debits, &r.objet))
    } else {
        0.0
    };
    ajouter(&mut debits, &r.objet, -prises);
    broye += prises;
    for sortie in &r.sorties {
        ajouter(
            &mut debits,
            &cle_dans(yb, &sortie.objet),
            broye * sortie.part,
        );
    }
    let frein = if alimentation < 1.0 - 1e-9 {
        Some(Frein::SansEnergie)
    } else if etat.recycleur.auto && bras && plein {
        Some(Frein::StockagePlein)
    } else if broye <= EPSILON {
        Some(Frein::RienACharger)
    } else {
        None
    };
    machines.insert(
        yb,
        Machine {
            capacite_h: nominal,
            debit_h: broye,
            frein,
        },
    );

    debits.retain(|_, v| v.abs() > 1e-12);
    Flux {
        debits,
        machines,
        paralleles,
    }
}

fn poids_par_heure(d: &Donnees, debits: &BTreeMap<String, f64>) -> f64 {
    debits
        .iter()
        .map(|(objet, debit)| debit * d.poids_kg(objet))
        .sum()
}

/// Le bilan de la base dans son état actuel.
pub fn calculer(etat: &EtatBase) -> Bilan {
    calculer_avec(etat.donnees(), etat)
}

/// D1527 : les machines qui n'ont rien à faire (stockage plein, rien à traiter, aucun robot, commande finie), en jeu libre.
/// Cela ne dépend que des stocks et des réglages, jamais du courant reçu : le calcul ne tourne pas en rond.
fn machines_au_ralenti(d: &Donnees, etat: &EtatBase, robots: &Robots) -> Vec<IdBatiment> {
    if etat.tutoriel < crate::etat::TUTO_LIBRE {
        return Vec::new();
    }
    flux(d, etat, robots, 1.0, 1.0, 1.0)
        .machines
        .into_iter()
        // Au niveau 0, un bâtiment tire déjà le minimum ; une ligne lancée à la Façonneuse compte ses propres machines.
        .filter(|(id, m)| {
            m.debit_h <= EPSILON
                && etat.niveau(*id) > 0
                && !(*id == IdBatiment::Faconneuse && crate::faconneuse::mw(etat) > 0.0)
        })
        .map(|(id, _)| id)
        .collect()
}

pub fn calculer_avec(d: &Donnees, etat: &EtatBase) -> Bilan {
    let regles = &d.batiments.regles;

    // --- CPU, GPU, robots ---
    let cpu_total = cpu_total(d, etat);
    let cpu_batiments = cpu_utilise(d, etat);
    // D1183, D1185 : les lignes de la Façonneuse (la principale comprise) prennent leur CPU avant les robots de l'Excavation.
    let cpu_lignes = crate::faconneuse::cpu_lignes(d, etat);
    let robots = robots(d, etat);
    let cpu_utilise = cpu_batiments + cpu_lignes + robots.actifs;

    // --- demande d'énergie ---
    let au_ralenti = machines_au_ralenti(d, etat, &robots);
    let mut consommation_mw = BTreeMap::new();
    let mut demande_mw = 0.0;
    let mut demande_pleine_mw = 0.0;
    let mut prioritaire_mw = 0.0;
    for fiche in &d.batiments.batiments {
        // Un bâtiment pas encore connecté (prise en main, D524) ne consomme rien.
        if !etat.connecte(fiche.id) {
            consommation_mw.insert(fiche.id, 0.0);
            continue;
        }
        let mut mw = consommation_batiment_mw(d, fiche.id, etat.niveau(fiche.id));
        match fiche.id {
            IdBatiment::Foreuse => mw += robots.mw,
            IdBatiment::Perimetre => {
                mw += etat
                    .tourelles
                    .iter()
                    .filter_map(|id| crate::armes::lire(&d.flottes.tourelles, id))
                    .filter_map(|t| {
                        d.production
                            .perimetre
                            .tourelle_mw
                            .get(t.generation as usize)
                    })
                    .sum::<f64>();
                // D974 : la consommation de ses générateurs, allumé. D1189 : et celle de son radar.
                mw += crate::dome::mw(d, etat);
                mw += crate::dome::radar(d, etat).map_or(0.0, |r| r.mw);
            }
            IdBatiment::Commandement => {
                mw += etat.commandement.baies.len() as f64 * d.production.commandement.baie_mw
            }
            // D1124 : les machines de la ligne qui produit.
            IdBatiment::Faconneuse => mw += crate::faconneuse::mw(etat),
            // D1433 : les machines des lignes qui cuisinent.
            IdBatiment::Cuisine => mw += crate::cuisine::mw(etat),
            _ => {}
        }
        demande_pleine_mw += mw;
        if au_ralenti.contains(&fiche.id) {
            mw *= regles.part_conso_ralenti;
        }
        demande_mw += mw;
        if fiche.role != RoleBatiment::Autre {
            prioritaire_mw += mw;
        }
        consommation_mw.insert(fiche.id, mw);
    }

    // --- états ---
    let niveau_centrale = etat.niveau(IdBatiment::Centrale);
    let stock_combustible_kg = etat.centrale.stock_total_kg();
    let capacite_combustible_kg = d.centrale.capacite_stock_kg(niveau_centrale);
    let surcharge_centrale_pct = energie::surcharge_pct(
        stock_combustible_kg,
        capacite_combustible_kg,
        regles.surcharge_tranche,
        regles.surcharge_malus_pct,
    );
    // L'état qui règle ce que la Centrale produit : sans le malus du courant tiré en trop (D1414), qui sinon baisserait
    // sa production, donc creuserait encore le manque.
    let prise_en_main = etat.tutoriel < crate::etat::TUTO_LIBRE;
    let etat_production_pct = if prise_en_main {
        100.0
    } else {
        (etat.integrite(IdBatiment::Centrale) - surcharge_centrale_pct).max(0.0)
    };

    let entrepot_kg = etat.poids_entrepot_kg(d);
    let entrepot_capacite_kg = d
        .production
        .entrepot
        .capacite_kg(etat.niveau(IdBatiment::Entrepot));
    let entrepot_surcharge_pct = energie::surcharge_pct(
        entrepot_kg,
        entrepot_capacite_kg,
        regles.surcharge_tranche,
        regles.surcharge_malus_pct,
    );

    // --- Centrale ---
    // Au début de la prise en main, la Centrale est à l'arrêt : c'est le joueur qui la rallume (D529).
    // Les réseaux de la Capitale (D697) : le courant livré soulage la Centrale, l'eau et le gaz la nourrissent.
    let reseaux = crate::reseaux::branches(d, etat, etat.calcule_le);
    let reseau_mw = reseaux.mw;
    let charge = if etat.centrale_eteinte() {
        0.0
    } else {
        energie::charge_appliquee_avec(
            &d.centrale,
            &etat.centrale,
            etat_production_pct,
            (demande_mw - reseau_mw).max(0.0),
            &reseaux,
        )
    };
    let centrale = energie::calculer_avec(
        &d.centrale,
        &etat.centrale,
        etat_production_pct,
        charge,
        &reseaux,
    );
    let capacite_mw = energie::calculer_avec(
        &d.centrale,
        &etat.centrale,
        etat_production_pct,
        charge.max(1.0),
        &reseaux,
    )
    .net_mw
    .max(0.0)
        + reseau_mw;
    let usure_pct_h = energie::usure_pct_h(&d.centrale, &etat.centrale, &centrale);
    let autonomie_h = energie::autonomie_h(
        &d.centrale,
        &etat.centrale,
        etat_production_pct,
        charge,
        &reseaux,
        &centrale,
    );

    // --- état de la base (D130, D1414) ---
    // Chaque bâtiment poussé au-delà de ses capacités perd surcharge_malus_pct points par tranche en trop.
    let malus = |tire: f64, capacite: f64| {
        energie::surcharge_pct(
            tire,
            capacite,
            regles.surcharge_tranche,
            regles.surcharge_malus_pct,
        )
    };
    let mut surcharges = BTreeMap::new();
    for fiche in d.batiments.batiments.iter().filter(|f| etat.relie(f.id)) {
        let stock = match fiche.id {
            IdBatiment::Centrale => surcharge_centrale_pct,
            IdBatiment::Entrepot => entrepot_surcharge_pct,
            id => {
                crate::stockage::stockage(d, etat, id).map_or(0.0, |s| malus(s.remplissage(), 1.0))
            }
        };
        // Pendant la prise en main, la base en ruine manque de tout : ni courant ni CPU ne pèsent (D530).
        let regime = match fiche.id {
            _ if prise_en_main => 0.0,
            // La colonie tire plus de courant qu'elle n'en reçoit ; sans courant du tout, tout est en trop.
            IdBatiment::Centrale => {
                let recu = centrale.net_mw.max(0.0) + reseau_mw;
                if recu > 0.0 {
                    malus(demande_mw, recu)
                } else if demande_mw > 0.0 {
                    100.0
                } else {
                    0.0
                }
            }
            // Les bâtiments, les lignes et (D1475) les robots prennent plus de CPU que le Commandement n'en a.
            IdBatiment::Commandement => malus(f64::from(cpu_utilise), f64::from(cpu_total)),
            _ => 0.0,
        };
        let surcharge = (stock + regime).min(100.0);
        if surcharge > 0.0 {
            surcharges.insert(fiche.id, surcharge);
        }
    }
    let etat_batiment = |id: IdBatiment| {
        (etat.integrite(id) - surcharges.get(&id).copied().unwrap_or(0.0)).clamp(0.0, 100.0)
    };
    let etat_centrale_pct = if prise_en_main {
        100.0
    } else {
        etat_batiment(IdBatiment::Centrale)
    };
    // Moyenne pondérée des bâtiments de la colonie (Commandement ×3, défense ×2, surchargé ×6) ; D1414 : ceux qui ne
    // sont pas encore installés n'y comptent pas.
    let (mut somme, mut poids_total) = (0.0, 0.0);
    for fiche in d.batiments.batiments.iter().filter(|f| etat.relie(f.id)) {
        let poids = if surcharges.contains_key(&fiche.id) {
            regles.poids_surcharge
        } else {
            match fiche.role {
                RoleBatiment::Commandement => regles.poids_commandement,
                RoleBatiment::Defense => regles.poids_defense,
                RoleBatiment::Autre => 1.0,
            }
        };
        somme += etat_batiment(fiche.id) * poids;
        poids_total += poids;
    }
    let etat_base_pct = if poids_total > 0.0 {
        somme / poids_total
    } else {
        100.0
    };
    // Les dégâts généraux de la base pèsent sur son état, quel que soit celui des bâtiments (D531).
    let etat_base_pct = etat_base_pct * (1.0 - etat.degats_pct.clamp(0.0, 100.0) / 100.0);
    // Pendant la prise en main, la base en ruine tourne quand même au ralenti : la pénalité de
    // l'état ne s'applique qu'une fois le premier chapitre fini (D530, PROVISOIRE).
    let rendement = if prise_en_main {
        1.0
    } else {
        (etat_base_pct / 100.0) * (etat_base_pct / 100.0)
    };

    // --- délestage (D303) : Commandement et défense d'abord, le reste au prorata ---
    let net = centrale.net_mw.max(0.0) + reseau_mw;
    let (alimentation, alimentation_prioritaire) = if net >= demande_mw - 1e-9 {
        (1.0, 1.0)
    } else {
        let prioritaire = if prioritaire_mw > 0.0 {
            (net / prioritaire_mw).min(1.0)
        } else {
            1.0
        };
        let autres = demande_mw - prioritaire_mw;
        let reste = (net - prioritaire_mw).max(0.0);
        let ordinaire = if autres > 0.0 {
            (reste / autres).min(1.0)
        } else {
            1.0
        };
        (ordinaire, prioritaire)
    };

    // --- production ---
    let limite_kg = entrepot_capacite_kg * (1.0 + regles.surcharge_blocage);
    let entrepot_bloque = entrepot_kg >= limite_kg - 1e-6;
    let mut resultat = flux(d, etat, &robots, alimentation, rendement, 1.0);
    if entrepot_bloque && poids_par_heure(d, &resultat.debits) > 0.0 {
        // L'Entrepôt refuse les dépôts : la Foreuse ne sort que ce que la chaîne fait disparaître.
        let (mut bas, mut haut) = (0.0_f64, 1.0_f64);
        for _ in 0..40 {
            let milieu = (bas + haut) / 2.0;
            let essai = flux(d, etat, &robots, alimentation, rendement, milieu);
            if poids_par_heure(d, &essai.debits) > 0.0 {
                haut = milieu;
            } else {
                bas = milieu;
            }
        }
        resultat = flux(d, etat, &robots, alimentation, rendement, bas);
    }
    let entrepot_kg_h = poids_par_heure(d, &resultat.debits);
    // D1433 : la Cuisine, à l'allure des ateliers (le courant, l'état, l'avantage des Workers).
    let atelier = 1.0 + etat.fiche_ligue(d).map_or(0.0, |l| l.debit_pct) / 100.0;
    let regime_cuisine = alimentation * rendement * atelier;
    let nominal = crate::cuisine::rations_h(etat) * atelier;
    if nominal > 0.0 {
        let debit = nominal * alimentation * rendement;
        let machine = Machine {
            capacite_h: nominal,
            debit_h: debit,
            frein: frein_machine(debit, nominal, debit, alimentation),
        };
        resultat.machines.insert(IdBatiment::Cuisine, machine);
    }
    // D860 : la consommation des réseaux, payée à l'usage.
    let reseau_conso: BTreeMap<String, f64> = [
        ("electricite", reseau_mw.min(demande_mw).max(0.0)),
        ("eau", centrale.eau_reseau_m3h),
        ("gaz", centrale.gaz_reseau_kg_h),
    ]
    .into_iter()
    // Le cadeau de la Capitale (D875) ne se compte pas.
    .filter(|&(id, q)| q > 1e-12 && !crate::reseaux::offert(d, etat, id, etat.calcule_le))
    .map(|(id, q)| (id.to_string(), q))
    .collect();

    Bilan {
        consommation_mw,
        demande_mw,
        demande_pleine_mw,
        au_ralenti,
        prioritaire_mw,
        centrale,
        charge,
        capacite_mw,
        etat_centrale_pct,
        surcharge_centrale_pct,
        usure_pct_h,
        stock_combustible_kg,
        capacite_combustible_kg,
        autonomie_h,
        alimentation,
        alimentation_prioritaire,
        surcharges,
        etat_base_pct,
        rendement,
        cpu_utilise,
        cpu_total,
        robots_actifs: robots.actifs,
        entrepot_kg,
        entrepot_capacite_kg,
        entrepot_surcharge_pct,
        entrepot_bloque,
        reseau_mw,
        reseau_conso,
        entrepot_kg_h,
        debits: resultat.debits,
        machines: resultat.machines,
        regime_cuisine,
        lignes_paralleles: resultat.paralleles,
        radar_u: crate::dome::rayon_radar(d, etat),
        vue_u: crate::dome::vue(d, etat).0,
        vue_pct: crate::dome::vue(d, etat).1,
    }
}

/// La limite que pose la commande d'une machine : l'infini tant qu'il reste à fabriquer, 0 une fois
/// le nombre atteint ; aucune : elle tourne sans fin (D572).
fn reste_commande(
    etat: &EtatBase,
    debits: &BTreeMap<String, f64>,
    cle: &str,
    machine: &EtatRecette,
) -> Option<f64> {
    machine.quantite?;
    // Tant qu'il en reste, la machine tourne à plein régime : le temps s'arrête au moment où le
    // compteur tombe à zéro (un stock qui se vide), et elle s'arrête alors.
    Some(disponible(etat, debits, cle).unwrap_or(f64::INFINITY))
}

/// Une machine qui assemble des objets chargés dans son stockage selon une recette, jusqu'au nombre
/// commandé (Façonneuse, Chantier : D572). `regime` : (nominal, capacité, alimentation).
fn assembler(
    etat: &EtatBase,
    debits: &mut BTreeMap<String, f64>,
    batiment: IdBatiment,
    machine: &EtatRecette,
    recette: Option<&RecetteFaconneuse>,
    regime: (f64, f64, f64),
) -> Machine {
    assembler_cle(
        etat,
        debits,
        batiment,
        machine,
        recette,
        regime,
        &cle_commande(batiment),
    )
}

/// `assembler`, avec le compteur de la commande à `cle` (D1183 : une ligne en parallèle a le sien).
fn assembler_cle(
    etat: &EtatBase,
    debits: &mut BTreeMap<String, f64>,
    batiment: IdBatiment,
    machine: &EtatRecette,
    recette: Option<&RecetteFaconneuse>,
    regime: (f64, f64, f64),
    commande: &str,
) -> Machine {
    let (nominal, capacite, alimentation) = regime;
    let Some(recette) = recette else {
        return Machine {
            capacite_h: nominal,
            debit_h: 0.0,
            frein: Some(Frein::SansRecette),
        };
    };
    // D1603 : un objet complexe prend le temps de plusieurs assemblages.
    let (nominal, capacite) = (nominal / recette.temps(), capacite / recette.temps());
    let mut assemblages = capacite;
    for ingredient in &recette.entrees {
        if let Some(max) = disponible(etat, debits, &cle_dans(batiment, &ingredient.objet)) {
            assemblages = assemblages.min(max / ingredient.quantite);
        }
    }
    let reste = reste_commande(etat, debits, commande, machine);
    if let Some(reste) = reste {
        assemblages = assemblages.min(reste / (recette.quantite));
    }
    for ingredient in &recette.entrees {
        ajouter(
            debits,
            &cle_dans(batiment, &ingredient.objet),
            -assemblages * ingredient.quantite,
        );
    }
    ajouter(
        debits,
        &cle_dans(batiment, &recette.sortie),
        assemblages * recette.quantite,
    );
    // D1124 : les débris d'une ligne, la matière entrée qui n'est pas dans les pièces.
    for dechet in &recette.dechets {
        ajouter(
            debits,
            &cle_dans(batiment, &dechet.objet),
            assemblages * dechet.quantite,
        );
    }
    if reste.is_some() {
        ajouter(debits, commande, -assemblages * recette.quantite);
    }
    Machine {
        capacite_h: nominal,
        debit_h: assemblages,
        frein: if reste.is_some_and(|r| r <= EPSILON) {
            Some(Frein::CommandeFinie)
        } else {
            frein_machine(capacite, nominal, assemblages, alimentation)
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    /// D317 : base neuve = 28 MW de bâtiments (D979 : + 1,5 MW pour l'Atelier ; D983 : + 1 MW pour la Bourse ; D1142 : + 3 MW pour le Constructeur ; D1149 : + 3 MW pour l'Assembleuse) ; avec le matériel offert, 47,5 MW.
    #[test]
    fn la_base_neuve_est_tout_juste_alimentee() {
        let d = donnees();
        let etat = EtatBase::neuve(0);
        let batiments: f64 = IdBatiment::TOUS
            .into_iter()
            .map(|id| consommation_batiment_mw(d, id, 0))
            .sum();
        // D1328 : sans la Tour de drones ni l'Atelier (1,5 MW chacun) ; D1332 : + 1 MW pour le Labo ; D1333 : + 2,5 MW pour la Caserne, le Radar, la Gare et le Lance-missiles.
        // D1433 : + 1 MW pour la Cuisine à l’arrêt.
        assert!((batiments - 38.0).abs() < 1e-9, "{batiments}");
        let bilan = calculer(&etat);
        assert!(
            (bilan.demande_mw - 49.0).abs() < 1e-9,
            "{}",
            bilan.demande_mw
        );
        // D911 : la ligne Gen I à pleine charge : 80 MW, moins 2 MW pour la pompe.
        assert!((bilan.centrale.net_mw - 78.0).abs() < 1e-9);
        assert_eq!(bilan.alimentation, 1.0);
        assert_eq!(bilan.etat_base_pct, 100.0);
        // D1475 : deux humains (3 CPU chacun) et une baie de calcul Gen I (3).
        assert_eq!(bilan.cpu_total, 9);
        // Deux ROBX au travail : 2 CPU (il n'y a plus de GPU, D524).
        assert_eq!(bilan.cpu_utilise, 2);
    }

    /// D1527 : sans rien à traiter, la Raffinerie passe au ralenti ; la demande baisse d'autant, pas la demande pleine.
    #[test]
    fn une_machine_sans_travail_passe_au_ralenti() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        etat.batiments
            .get_mut(&IdBatiment::Raffinerie)
            .unwrap()
            .niveau = 3;
        etat.entrepot
            .retain(|cle, _| objet_dans(IdBatiment::Raffinerie, cle).is_none());
        let plein = consommation_batiment_mw(d, IdBatiment::Raffinerie, 3);
        let vide = calculer(&etat);
        assert!(vide.au_ralenti.contains(&IdBatiment::Raffinerie));
        let part = d.batiments.regles.part_conso_ralenti;
        let tire = vide.consommation_mw[&IdBatiment::Raffinerie];
        assert!((tire - plein * part).abs() < 1e-9, "{tire}");
        assert!(vide.demande_pleine_mw - vide.demande_mw >= plein * (1.0 - part) - 1e-9);

        // Chargée, elle repart à plein.
        etat.entrepot
            .insert(cle_dans(IdBatiment::Raffinerie, "roche_brute"), 500.0);
        let chargee = calculer(&etat);
        assert!(!chargee.au_ralenti.contains(&IdBatiment::Raffinerie));
        assert!((chargee.consommation_mw[&IdBatiment::Raffinerie] - plein).abs() < 1e-9);
        assert!((chargee.demande_pleine_mw - vide.demande_pleine_mw).abs() < 1e-9);

        // Pendant la prise en main, rien ne change.
        etat.tutoriel = 0;
        assert!(calculer(&etat).au_ralenti.is_empty());
    }

    /// D1527 : Excavation pleine, le Régulateur baisse la charge et la Centrale brûle moins ; à la main, elle brûle autant.
    #[test]
    fn le_regulateur_suit_les_machines_au_ralenti() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        etat.centrale.outils[0] = Some(crate::types::Outil::Regulateur);
        let brule = |etat: &EtatBase| calculer(etat).centrale.combustible_kg_h;
        for (mode, baisse) in [
            (crate::types::Mode::Auto, true),
            (crate::types::Mode::Manuel, false),
        ] {
            let mut etat = etat.clone();
            etat.batiments.get_mut(&IdBatiment::Foreuse).unwrap().niveau = 3;
            etat.centrale.mode = mode;
            let avant = brule(&etat);
            let place = crate::stockage::place_kg(d, &etat, IdBatiment::Foreuse);
            etat.entrepot
                .insert(cle_dans(IdBatiment::Foreuse, "roche_brute"), place);
            assert!(calculer(&etat).au_ralenti.contains(&IdBatiment::Foreuse));
            let apres = brule(&etat);
            assert_eq!(apres < avant - 1e-6, baisse, "{avant} → {apres}");
        }
    }

    /// BIBLE §8.7 : la base démo Riverdale consomme ≈ 231 MW.
    #[test]
    fn consommation_de_riverdale() {
        let d = donnees();
        let niveaux = [
            (IdBatiment::Commandement, 9),
            (IdBatiment::Centrale, 6),
            (IdBatiment::Entrepot, 7),
            (IdBatiment::Quai, 5),
            (IdBatiment::Spatioport, 8),
            (IdBatiment::Foreuse, 5),
            (IdBatiment::Raffinerie, 4),
            (IdBatiment::Fonderie, 4),
            (IdBatiment::Faconneuse, 3),
            (IdBatiment::Chantier, 3),
            (IdBatiment::Fusionneur, 1),
            (IdBatiment::Recycleur, 2),
            (IdBatiment::Perimetre, 6),
        ];
        let batiments: f64 = niveaux
            .into_iter()
            .map(|(id, n)| consommation_batiment_mw(d, id, n))
            .sum();
        // D1328 : sans la Tour de drones (niveau 4).
        assert!((batiments - 164.8).abs() < 1.0, "{batiments}");
    }

    #[test]
    fn cpu_par_tranche_de_cinq_niveaux() {
        assert_eq!(cpu_du_niveau(0, 5), 0);
        assert_eq!(cpu_du_niveau(1, 5), 1);
        assert_eq!(cpu_du_niveau(5, 5), 1);
        assert_eq!(cpu_du_niveau(6, 5), 2);
        assert_eq!(cpu_du_niveau(50, 5), 10);
    }

    fn d_roches() -> Vec<crate::donnees::Roche> {
        donnees().roches.roches.clone()
    }

    #[test]
    fn la_chaine_de_production_tourne() {
        let mut etat = EtatBase::neuve(0);
        etat.fonderie.recette = Some("lingot_fer".into());
        // Rien n'est raffiné tant que le joueur n'a pas chargé la Raffinerie (D545).
        let bilan = calculer(&etat);
        assert_eq!(bilan.machines[&IdBatiment::Raffinerie].debit_h, 0.0);
        etat.ajouter("minerai_charge", 500.0);
        let bilan = calculer(&etat);
        // 2 ROBX Gen I : 50 kg/h de roches brutes mêlées du sous-sol (D549), pour l'Entrepôt. La
        // Raffinerie traite 132 kg/h de sa charge ; ce qui en sort reste dans son stockage (D572).
        assert!((bilan.machines[&IdBatiment::Foreuse].debit_h - 50.0).abs() < 1e-9);
        assert!((bilan.machines[&IdBatiment::Raffinerie].debit_h - 132.0).abs() < 1e-9);
        assert!(!bilan.debits.contains_key("minerai_brut"));
        // D887 : les roches vont dans le stockage de l'Excavation.
        let roches: f64 = d_roches()
            .iter()
            .map(|r| {
                bilan
                    .debits
                    .get(&cle_dans(IdBatiment::Foreuse, &r.id))
                    .copied()
                    .unwrap_or(0.0)
            })
            .sum();
        assert!((roches - 50.0).abs() < 1e-9, "{roches}");
        let raffine = |objet: &str| cle_dans(IdBatiment::Raffinerie, objet);
        assert!(!bilan.debits.contains_key("ferrite"));
        assert!((bilan.debits[&raffine("teidite")] - 52.8).abs() < 1e-9);
        assert!((bilan.debits[&raffine("ferrite")] - 5.28).abs() < 1e-9);
        assert!((bilan.debits[&raffine("cuprite")] - 132.0 * 0.022).abs() < 1e-9);
        assert!((bilan.debits[&raffine("scories")] - 132.0 * 0.448).abs() < 1e-9);
        // La Fonderie n'a rien de chargé : elle attend (D572).
        assert!(!bilan.debits.contains_key("lingot_fer"));
        assert_eq!(
            bilan.machines[&IdBatiment::Fonderie].frein,
            Some(Frein::EntreeManquante)
        );
        assert_eq!(
            bilan.machines[&IdBatiment::Faconneuse].frein,
            Some(Frein::SansRecette)
        );
    }

    /// D1408 : une roche se raffine à `part_roches` du débit (D1197) : la ligne n'attend pas sa matière première.
    #[test]
    fn une_roche_chargee_ne_freine_pas_la_raffinerie() {
        let mut etat = EtatBase::neuve(0);
        etat.ajouter(&cle_dans(IdBatiment::Raffinerie, "roche_brute"), 500.0);
        let m = &calculer(&etat).machines[&IdBatiment::Raffinerie];
        assert!(m.debit_h > 0.0);
        assert!(m.debit_h < m.capacite_h);
        assert_ne!(m.frein, Some(Frein::EntreeManquante));
    }

    /// D1153 : la Raffinerie liquéfie le charbon (2 kg → 1 kg de carburant) ; la Fonderie a une ligne de plus tous les
    /// 10 niveaux.
    #[test]
    fn la_raffinerie_fait_du_carburant_et_la_fonderie_a_des_lignes() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.ajouter(&cle_dans(IdBatiment::Raffinerie, "charbon"), 500.0);
        // Pas chargé par le joueur (celui que laisse le minerai brut) : il reste tel quel.
        assert_eq!(
            calculer(&etat).machines[&IdBatiment::Raffinerie].debit_h,
            0.0
        );
        etat.raffinerie.ordre.push("charbon".into());
        let bilan = calculer(&etat);
        let traite = bilan.machines[&IdBatiment::Raffinerie].debit_h;
        assert!((traite - 132.0).abs() < 1e-9, "{traite}");
        let carburant = bilan.debits[&cle_dans(IdBatiment::Raffinerie, "carburant")];
        assert!((carburant - traite * 0.5).abs() < 1e-9, "{carburant}");
        assert!(crate::actions::accepte(
            d,
            IdBatiment::Raffinerie,
            "charbon"
        ));
        assert!(!crate::actions::accepte(
            d,
            IdBatiment::Raffinerie,
            "carburant"
        ));
        let f = &d.production.fonderie;
        assert_eq!(
            [0, 9, 10, 25, 50, 500].map(|n| f.lignes(n)),
            [1, 1, 2, 3, 6, 51]
        );
    }

    /// D303 : en déficit, Commandement et défense d'abord, le reste au prorata.
    #[test]
    fn delestage_au_prorata() {
        let mut etat = EtatBase::neuve(0);
        // D911 : la ligne Gen I à mi-charge donne 43 MW nets.
        etat.centrale.charge_pct = 50;
        // 4 ROBX de plus : 12 MW de trop (et assez de GPU avec une seconde baie… qui consomme aussi).
        etat.commandement.baies.push(1);
        etat.foreuse.robots.extend([1, 1, 1, 1]);
        // D988 : le sous-sol à −100 m, pour que son plafond ne borne pas les 6 ROBX mesurés ici.
        etat.recherches.insert("sous_sol_100m".into());
        // D993 : chaque ligne creuse à −100 m.
        etat.foreuse.profondeurs = vec![100; 8];
        let bilan = calculer(&etat);
        assert!(
            (bilan.demande_mw - 66.0).abs() < 1e-9,
            "{}",
            bilan.demande_mw
        );
        // Prioritaires : Commandement 2,5 + 2 baies 10 + Périmètre 2 = 14,5 MW.
        assert!((bilan.prioritaire_mw - 14.5).abs() < 1e-9);
        assert_eq!(bilan.alimentation_prioritaire, 1.0);
        let attendu = (bilan.centrale.net_mw - 14.5) / (66.0 - 14.5);
        assert!((bilan.alimentation - attendu).abs() < 1e-9);
        // D1414 : la surcharge de la Centrale baisse aussi l'état de la colonie, donc le rendement.
        assert!(bilan.rendement < 1.0);
        let debit = 150.0 * attendu * bilan.rendement;
        assert!((bilan.machines[&IdBatiment::Foreuse].debit_h - debit).abs() < 1e-9);
    }

    /// D1414 (Preda, 21/12) : tirer 53 MW pour 20 ne laisse pas la colonie à 100 %. La Centrale tombe à 0 %, elle pèse
    /// 6 fois, et ce qu'elle produit n'en souffre pas ; le courant revenu, l'état revient aussi.
    #[test]
    fn tirer_trop_de_courant_abime_l_etat() {
        let mut etat = EtatBase::neuve(0);
        etat.centrale.charge_pct = 100;
        let sobre = calculer(&etat);
        assert!(sobre.surcharges.is_empty(), "{:?}", sobre.surcharges);
        assert_eq!(sobre.etat_base_pct, 100.0);

        // Un peu trop : une tranche de 10 %, donc 10 points.
        etat.foreuse.robots = vec![1; 2];
        let recu = sobre.centrale.net_mw;
        while calculer(&etat).demande_mw <= recu {
            etat.commandement.baies.push(1);
        }
        let peu = calculer(&etat);
        assert_eq!(peu.surcharges[&IdBatiment::Centrale], 10.0);
        assert_eq!(peu.etat_centrale_pct, 90.0);
        assert!(peu.etat_base_pct < 100.0);

        // Beaucoup trop : la Centrale est à 0 %, la colonie avec elle, mais le courant fourni reste le même.
        etat.commandement.baies.extend([1; 20]);
        let trop = calculer(&etat);
        assert_eq!(trop.etat_centrale_pct, 0.0);
        assert!(trop.etat_base_pct < peu.etat_base_pct);
        assert_eq!(trop.centrale.net_mw, peu.centrale.net_mw);

        // Pendant la prise en main, le courant ne pèse pas encore.
        etat.tutoriel = crate::etat::TUTO_LIBRE - 1;
        assert!(calculer(&etat).surcharges.is_empty());
    }

    /// D1414 : le stockage de n'importe quel bâtiment compte, pas seulement celui de l'Entrepôt.
    #[test]
    fn un_stockage_qui_deborde_abime_son_batiment() {
        let mut etat = EtatBase::neuve(0);
        let capacite = crate::stockage::capacite_kg(donnees(), &etat, IdBatiment::Foreuse);
        etat.foreuse.stock = capacite;
        assert!(calculer(&etat).surcharges.is_empty());
        etat.foreuse.stock = capacite * 1.15;
        let bilan = calculer(&etat);
        assert_eq!(bilan.surcharges[&IdBatiment::Foreuse], 20.0);
        assert!(bilan.etat_base_pct < 100.0);
        let vue = crate::vue::construire(&etat, 0);
        let foreuse = vue.batiments.iter().find(|b| b.id == IdBatiment::Foreuse);
        assert_eq!(foreuse.map(|b| b.etat_pct), Some(80.0));
    }

    /// D1414 : un bâtiment pas encore installé ne tire pas l'état de la colonie vers 100 %.
    #[test]
    fn les_batiments_absents_ne_comptent_pas_dans_l_etat() {
        let mut etat = EtatBase::neuve(0);
        let capacite = donnees().production.entrepot.capacite_kg(0);
        etat.entrepot.clear();
        etat.ajouter("cuprite", capacite * 1.25);
        let tous = calculer(&etat).etat_base_pct;
        etat.installes.clear();
        assert!(calculer(&etat).etat_base_pct < tous);
    }

    /// D529 : à l'arrivée, la Centrale est à l'arrêt et rien ne tourne ; une fois rallumée, la ligne
    /// d'origine repart, sans que les machines non reconnectées raffinent le minerai.
    #[test]
    fn a_l_arrivee_rien_ne_tourne() {
        let mut etat = EtatBase::arrivee(0);
        let bilan = calculer(&etat);
        assert_eq!(bilan.centrale.net_mw, 0.0);
        assert!(bilan.debits.is_empty());
        etat.tutoriel = crate::etat::TUTO_OUVRIR_ENTREPOT;
        let bilan = calculer(&etat);
        assert!(bilan.centrale.net_mw > 0.0);
        assert!(!bilan.debits.contains_key("minerai_brut"));
    }

    #[test]
    fn sans_cpu_les_robots_tournent_et_la_colonie_souffre() {
        let mut etat = EtatBase::neuve(0);
        let cpu = cpu_total(donnees(), &etat) as usize;
        // Assez de courant pour n'y voir que le CPU.
        etat.commandement.baies.clear();
        let cpu = cpu - 3;
        etat.foreuse.robots = vec![1; cpu];
        let juste = calculer(&etat);
        assert!(!juste.surcharges.contains_key(&IdBatiment::Commandement));
        etat.foreuse.robots = vec![1; cpu + 3];
        let trop = calculer(&etat);
        assert_eq!(trop.robots_actifs as usize, cpu + 3);
        assert_eq!(trop.cpu_utilise as usize, cpu + 3);
        assert!(trop.surcharges[&IdBatiment::Commandement] > 0.0);
        assert!(trop.rendement < juste.rendement);
        assert_eq!(
            trop.machines[&IdBatiment::Foreuse].frein,
            Some(Frein::EtatDegrade)
        );
    }

    /// D305 : Entrepôt à plus de 30 % en trop → la Foreuse s'arrête ; D130 : il pèse 6 fois dans l'état.
    #[test]
    fn entrepot_plein() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        let capacite = d.production.entrepot.capacite_kg(0);
        etat.entrepot.clear();
        etat.ajouter("cuprite", capacite * 1.31);
        let bilan = calculer(&etat);
        assert!(bilan.entrepot_bloque);
        assert_eq!(bilan.entrepot_surcharge_pct, 40.0);
        // D887 : l'Excavation range dans son propre stockage ; l'Entrepôt plein ne l'arrête plus.
        assert_eq!(
            bilan.machines[&IdBatiment::Foreuse].frein,
            Some(Frein::EtatDegrade)
        );
        assert!(bilan.entrepot_kg_h <= 1e-9);
        // (3 + 2 + 15) × 100 + 6 × 60 = 2360 sur 26 (D979 : l'Atelier ; D983 : la Bourse ; D1142 : le Constructeur ; D1149 :
        // l'Assembleuse).
        assert!(
            // D1328 : sans la Tour de drones ni l'Atelier ; D1332, D1333 : avec le Labo et les quatre nouveaux.
            // D1433 : et la Cuisine.
            (bilan.etat_base_pct - 2760.0 / 30.0).abs() < 1e-9,
            "{}",
            bilan.etat_base_pct
        );
        // Le rendement suit le carré de l'état de la base.
        assert!((bilan.rendement - (bilan.etat_base_pct / 100.0).powi(2)).abs() < 1e-9);
        assert!(bilan.rendement < 0.85);
    }
}
