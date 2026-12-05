//! Le bilan d'une base à un instant donné : énergie, CPU / GPU, état, et tous les débits.
//!
//! Tout y est **constant tant que rien ne change** (un stock qui se vide, l'Entrepôt qui se
//! remplit, une action du joueur). C'est ce qui permet à [`crate::temps::avancer`] de sauter
//! d'un changement au suivant sans boucle à la seconde.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::{debit_au_niveau, donnees, Donnees, PartSortie, RoleBatiment, SOUS_SOL};
use crate::energie::{self, CalculCentrale};
use crate::etat::{EtatBase, EPSILON};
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
    /// Variation de l'Entrepôt en kg par heure.
    pub entrepot_kg_h: f64,
    /// Variation de chaque objet de l'Entrepôt, par heure (kg ou unités).
    pub debits: BTreeMap<String, f64>,
    pub machines: BTreeMap<IdBatiment, Machine>,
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

/// CPU donné par l'Opérateur (l'IA du joueur) et le personnel du Commandement.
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
    ia + personnel
}

/// CPU occupé par les bâtiments (tous sauf le Commandement).
pub fn cpu_utilise(d: &Donnees, etat: &EtatBase) -> u32 {
    etat.batiments
        .iter()
        .filter(|(id, _)| **id != IdBatiment::Commandement)
        .map(|(_, b)| cpu_du_niveau(b.niveau, d.batiments.regles.cpu_tranche_niveaux))
        .sum()
}

struct Robots {
    actifs: u32,
    /// kg/h de chaque robot au travail, dans l'ordre de pose (sa ligne : position / robots par ligne).
    par_robot: Vec<f64>,
    kg_h: f64,
    kg_h_poses: f64,
    mw: f64,
}

/// Les robots tournent dans l'ordre de pose tant qu'il reste du CPU : un robot au travail occupe
/// 1 CPU (D524 : il n'y a plus de GPU).
fn robots(d: &Donnees, etat: &EtatBase, cpu_libre: u32) -> Robots {
    let mut r = Robots {
        actifs: 0,
        par_robot: Vec::new(),
        kg_h: 0.0,
        kg_h_poses: 0.0,
        mw: 0.0,
    };
    let mut bloque = false;
    for &generation in &etat.foreuse.robots {
        let Some(fiche) = d.production.foreuse.robx(generation) else {
            continue;
        };
        r.kg_h_poses += fiche.kg_h;
        if !bloque && r.actifs < cpu_libre {
            r.actifs += 1;
            r.kg_h += fiche.kg_h;
            r.par_robot.push(fiche.kg_h);
            r.mw += fiche.mw;
        } else {
            bloque = true;
        }
    }
    r
}

struct Flux {
    debits: BTreeMap<String, f64>,
    machines: BTreeMap<IdBatiment, Machine>,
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
    // Une machine pas encore reconnectée (prise en main, D524) ne tourne pas.
    let branche = |id: IdBatiment| if etat.connecte(id) { 1.0 } else { 0.0 };
    let mut debits = BTreeMap::new();
    let mut machines = BTreeMap::new();

    // Centre d'exploitation minière (D549) : chaque ligne puise dans sa source. Le sous-sol donne le
    // mélange des roches brutes (pendant la prise en main : le minerai brut), un gisement sa roche.
    let part = facteur * part_foreuse;
    let brut = robots.kg_h * part;
    let par_ligne = p.foreuse.par_ligne(etat.niveau(IdBatiment::Foreuse)).max(1);
    let melange = d.roches.melange_sous_sol();
    let libre = etat.tutoriel >= crate::etat::TUTO_LIBRE;
    for (position, kg_h) in robots.par_robot.iter().enumerate() {
        let kg = kg_h * part;
        let source = etat
            .foreuse
            .sources
            .get(position / par_ligne)
            .map_or(SOUS_SOL, String::as_str);
        if source != SOUS_SOL {
            ajouter(&mut debits, source, kg);
        } else if libre {
            for (roche, q) in &melange {
                ajouter(&mut debits, roche, kg * q);
            }
        } else {
            ajouter(&mut debits, &p.foreuse.objet, kg);
        }
    }
    let frein = if etat.foreuse.robots.is_empty() {
        Some(Frein::SansRobot)
    } else if part_foreuse < 1.0 - 1e-9 {
        Some(Frein::EntrepotPlein)
    } else if (robots.actifs as usize) < etat.foreuse.robots.len() {
        Some(Frein::SansCpu)
    } else if alimentation < 1.0 - 1e-9 {
        Some(Frein::SansEnergie)
    } else if rendement < 1.0 - 1e-9 {
        Some(Frein::EtatDegrade)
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

    // Raffinerie (D549) : chaque ligne traite le minerai brut chargé (D545) ou une roche de
    // l'Entrepôt → minerais raffinés + scories ; le reste se perd.
    let niveau = etat.niveau(IdBatiment::Raffinerie);
    let nominal = debit_au_niveau(p.raffinerie.base_kg_h, p.raffinerie.par_niveau, niveau);
    let capacite = nominal * facteur * branche(IdBatiment::Raffinerie);
    let mut traite = 0.0;
    let mut actives = 0.0;
    for i in 0..p.raffinerie.lignes(niveau) {
        let Some(objet) = etat.raffinerie.entree(i, &p.raffinerie.entree) else {
            continue;
        };
        let (source, sorties): (&str, &[PartSortie]) = if objet == p.raffinerie.entree {
            (&p.raffinerie.charge, &p.raffinerie.sorties)
        } else if let Some(roche) = d.roches.roche(objet) {
            (objet, &roche.sorties)
        } else {
            continue;
        };
        actives += 1.0;
        let entree = limiter(capacite, disponible(etat, &debits, source));
        ajouter(&mut debits, source, -entree);
        for sortie in sorties {
            ajouter(&mut debits, &sortie.objet, entree * sortie.part);
        }
        traite += entree;
    }
    machines.insert(
        IdBatiment::Raffinerie,
        Machine {
            capacite_h: nominal * f64::max(actives, 1.0),
            debit_h: traite,
            frein: if actives == 0.0 {
                Some(Frein::SansRecette)
            } else {
                frein_machine(capacite * actives, nominal * actives, traite, alimentation)
            },
        },
    );

    // Fonderie : un minerai → lingots + un peu de déchets.
    let nominal = debit_au_niveau(
        p.fonderie.base_kg_h,
        p.fonderie.par_niveau,
        etat.niveau(IdBatiment::Fonderie),
    );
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
            let capacite = nominal * facteur * branche(IdBatiment::Fonderie);
            let entree = limiter(capacite, disponible(etat, &debits, &recette.entree));
            let lingots = entree / p.fonderie.minerai_par_lingot;
            ajouter(&mut debits, &recette.entree, -entree);
            ajouter(&mut debits, &recette.sortie, lingots);
            ajouter(
                &mut debits,
                &p.fonderie.dechets,
                lingots * p.fonderie.dechets_par_lingot,
            );
            Machine {
                capacite_h: nominal,
                debit_h: entree,
                frein: frein_machine(capacite, nominal, entree, alimentation),
            }
        }
    };
    machines.insert(IdBatiment::Fonderie, machine);

    // Façonneuse : 2 à 4 objets → un objet.
    let nominal = debit_au_niveau(
        p.faconneuse.base_par_h,
        p.faconneuse.par_niveau,
        etat.niveau(IdBatiment::Faconneuse),
    );
    let recette = etat
        .faconneuse
        .recette
        .as_ref()
        .and_then(|id| p.faconneuse.recettes.iter().find(|r| &r.id == id));
    let machine = match recette {
        None => Machine {
            capacite_h: nominal,
            debit_h: 0.0,
            frein: Some(Frein::SansRecette),
        },
        Some(recette) => {
            let capacite = nominal * facteur * branche(IdBatiment::Faconneuse);
            let mut assemblages = capacite;
            for ingredient in &recette.entrees {
                if let Some(max) = disponible(etat, &debits, &ingredient.objet) {
                    assemblages = assemblages.min(max / ingredient.quantite);
                }
            }
            for ingredient in &recette.entrees {
                ajouter(
                    &mut debits,
                    &ingredient.objet,
                    -assemblages * ingredient.quantite,
                );
            }
            ajouter(&mut debits, &recette.sortie, assemblages * recette.quantite);
            Machine {
                capacite_h: nominal,
                debit_h: assemblages,
                frein: frein_machine(capacite, nominal, assemblages, alimentation),
            }
        }
    };
    machines.insert(IdBatiment::Faconneuse, machine);

    // Recycleur (D552) : broie d'abord les scories qu'on lui a données, puis, en automatique, celles
    // de l'Entrepôt. Il en récupère un peu de minerai ; le reste part en poussière.
    let r = &p.recycleur;
    let nominal = debit_au_niveau(
        r.base_kg_h,
        r.par_niveau,
        etat.niveau(IdBatiment::Recycleur),
    );
    let capacite = nominal * facteur * branche(IdBatiment::Recycleur);
    let donnees_au_recycleur = limiter(capacite, disponible(etat, &debits, &r.charge));
    ajouter(&mut debits, &r.charge, -donnees_au_recycleur);
    let prises = if etat.recycleur.auto {
        limiter(
            capacite - donnees_au_recycleur,
            disponible(etat, &debits, &r.objet),
        )
    } else {
        0.0
    };
    ajouter(&mut debits, &r.objet, -prises);
    let broye = donnees_au_recycleur + prises;
    for sortie in &r.sorties {
        ajouter(&mut debits, &sortie.objet, broye * sortie.part);
    }
    let frein = if alimentation < 1.0 - 1e-9 {
        Some(Frein::SansEnergie)
    } else {
        None
    };
    machines.insert(
        IdBatiment::Recycleur,
        Machine {
            capacite_h: nominal,
            debit_h: broye,
            frein,
        },
    );

    debits.retain(|_, v| v.abs() > 1e-12);
    Flux { debits, machines }
}

fn poids_par_heure(d: &Donnees, debits: &BTreeMap<String, f64>) -> f64 {
    debits
        .iter()
        .map(|(objet, debit)| debit * d.poids_kg(objet))
        .sum()
}

/// Le bilan de la base dans son état actuel.
pub fn calculer(etat: &EtatBase) -> Bilan {
    calculer_avec(donnees(), etat)
}

pub fn calculer_avec(d: &Donnees, etat: &EtatBase) -> Bilan {
    let regles = &d.batiments.regles;

    // --- CPU, GPU, robots ---
    let cpu_total = cpu_total(d, etat);
    let cpu_batiments = cpu_utilise(d, etat);
    let robots = robots(d, etat, cpu_total.saturating_sub(cpu_batiments));
    let cpu_utilise = cpu_batiments + robots.actifs;

    // --- demande d'énergie ---
    let mut consommation_mw = BTreeMap::new();
    let mut demande_mw = 0.0;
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
                    .filter_map(|&g| d.production.perimetre.tourelle_mw.get(g as usize))
                    .sum::<f64>()
            }
            IdBatiment::Commandement => {
                mw += etat.commandement.baies.len() as f64 * d.production.commandement.baie_mw
            }
            _ => {}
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
    let etat_centrale_pct =
        (etat.integrite(IdBatiment::Centrale) - surcharge_centrale_pct).max(0.0);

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

    // État de la base : moyenne pondérée (Commandement ×3, défense ×2, surcharge ×6), structure 100 %.
    let (mut somme, mut poids_total) = (0.0, 0.0);
    for fiche in &d.batiments.batiments {
        let surcharge = match fiche.id {
            IdBatiment::Centrale => surcharge_centrale_pct,
            IdBatiment::Entrepot => entrepot_surcharge_pct,
            _ => 0.0,
        };
        let etat_batiment = (etat.integrite(fiche.id) - surcharge).clamp(0.0, 100.0);
        let poids = if surcharge > 0.0 {
            regles.poids_surcharge
        } else {
            match fiche.role {
                RoleBatiment::Commandement => regles.poids_commandement,
                RoleBatiment::Defense => regles.poids_defense,
                RoleBatiment::Autre => 1.0,
            }
        };
        somme += etat_batiment * poids;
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
    let prise_en_main = etat.tutoriel < crate::etat::TUTO_LIBRE;
    let rendement = if prise_en_main {
        1.0
    } else {
        (etat_base_pct / 100.0) * (etat_base_pct / 100.0)
    };
    let etat_centrale_pct = if prise_en_main {
        100.0
    } else {
        etat_centrale_pct
    };

    // --- Centrale ---
    // Au début de la prise en main, la Centrale est à l'arrêt : c'est le joueur qui la rallume (D529).
    let charge = if etat.centrale_eteinte() {
        0.0
    } else {
        energie::charge_appliquee(&d.centrale, &etat.centrale, etat_centrale_pct, demande_mw)
    };
    let centrale = energie::calculer(&d.centrale, &etat.centrale, etat_centrale_pct, charge);
    let capacite_mw = energie::calculer(
        &d.centrale,
        &etat.centrale,
        etat_centrale_pct,
        charge.max(1.0),
    )
    .net_mw
    .max(0.0);
    let usure_pct_h = energie::usure_pct_h(&d.centrale, &etat.centrale, &centrale);
    let autonomie_h = if centrale.combustible_kg_h > 0.0 {
        Some(stock_combustible_kg / centrale.combustible_kg_h)
    } else {
        None
    };

    // --- délestage (D303) : Commandement et défense d'abord, le reste au prorata ---
    let net = centrale.net_mw.max(0.0);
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

    Bilan {
        consommation_mw,
        demande_mw,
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
        etat_base_pct,
        rendement,
        cpu_utilise,
        cpu_total,
        robots_actifs: robots.actifs,
        entrepot_kg,
        entrepot_capacite_kg,
        entrepot_surcharge_pct,
        entrepot_bloque,
        entrepot_kg_h,
        debits: resultat.debits,
        machines: resultat.machines,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D317 : base neuve = 28 MW de bâtiments ; avec le matériel offert, 39 MW pour 39 MW nets.
    #[test]
    fn la_base_neuve_est_tout_juste_alimentee() {
        let d = donnees();
        let etat = EtatBase::neuve(0);
        let batiments: f64 = IdBatiment::TOUS
            .into_iter()
            .map(|id| consommation_batiment_mw(d, id, 0))
            .sum();
        assert!((batiments - 28.0).abs() < 1e-9);
        let bilan = calculer(&etat);
        assert!((bilan.demande_mw - 39.0).abs() < 1e-9);
        assert!((bilan.centrale.net_mw - 39.0).abs() < 1e-9);
        assert_eq!(bilan.alimentation, 1.0);
        assert_eq!(bilan.etat_base_pct, 100.0);
        assert_eq!(bilan.cpu_total, 6);
        // Deux ROBX au travail : 2 CPU (il n'y a plus de GPU, D524).
        assert_eq!(bilan.cpu_utilise, 2);
    }

    /// BIBLE §8.7 : la base démo Riverdale consomme ≈ 231 MW.
    #[test]
    fn consommation_de_riverdale() {
        let d = donnees();
        let niveaux = [
            (IdBatiment::Commandement, 9),
            (IdBatiment::Centrale, 6),
            (IdBatiment::TourDrones, 4),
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
        assert!((batiments - 173.0).abs() < 1.0, "{batiments}");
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
        // Raffinerie traite 132 kg/h de sa charge, aussitôt fondus au fil de l'eau.
        assert!((bilan.machines[&IdBatiment::Foreuse].debit_h - 50.0).abs() < 1e-9);
        assert!((bilan.machines[&IdBatiment::Raffinerie].debit_h - 132.0).abs() < 1e-9);
        assert!(!bilan.debits.contains_key("minerai_brut"));
        let roches: f64 = d_roches()
            .iter()
            .map(|r| bilan.debits.get(&r.id).copied().unwrap_or(0.0))
            .sum();
        assert!((roches - 50.0).abs() < 1e-9, "{roches}");
        assert!(!bilan.debits.contains_key("ferrite"));
        assert!((bilan.debits["cuprite"] - 33.0).abs() < 1e-9);
        assert!((bilan.debits["lingot_fer"] - 26.4).abs() < 1e-9);
        // Les déchets sont évacués par le Recycleur au fur et à mesure.
        assert!(!bilan.debits.contains_key("scories"));
        assert_eq!(
            bilan.machines[&IdBatiment::Faconneuse].frein,
            Some(Frein::SansRecette)
        );
    }

    /// D303 : en déficit, Commandement et défense d'abord, le reste au prorata.
    #[test]
    fn delestage_au_prorata() {
        let mut etat = EtatBase::neuve(0);
        // 4 ROBX de plus : 12 MW de trop (et assez de GPU avec une seconde baie… qui consomme aussi).
        etat.commandement.baies.push(1);
        etat.foreuse.robots.extend([1, 1, 1, 1]);
        let bilan = calculer(&etat);
        assert!(
            (bilan.demande_mw - 56.0).abs() < 1e-9,
            "{}",
            bilan.demande_mw
        );
        // Prioritaires : Commandement 2,5 + 2 baies 10 + Périmètre 2 = 14,5 MW.
        assert!((bilan.prioritaire_mw - 14.5).abs() < 1e-9);
        assert_eq!(bilan.alimentation_prioritaire, 1.0);
        let attendu = (39.0 - 14.5) / (56.0 - 14.5);
        assert!((bilan.alimentation - attendu).abs() < 1e-9);
        assert!((bilan.machines[&IdBatiment::Foreuse].debit_h - 150.0 * attendu).abs() < 1e-9);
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
    fn sans_cpu_les_derniers_robots_s_arretent() {
        let mut etat = EtatBase::neuve(0);
        etat.foreuse.robots = vec![1; 8];
        let bilan = calculer(&etat);
        assert_eq!(bilan.robots_actifs, 6);
        assert_eq!(
            bilan.machines[&IdBatiment::Foreuse].frein,
            Some(Frein::SansCpu)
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
        assert_eq!(
            bilan.machines[&IdBatiment::Foreuse].frein,
            Some(Frein::EntrepotPlein)
        );
        assert!(bilan.entrepot_kg_h <= 1e-9);
        // (3 + 2 + 11) × 100 + 6 × 60 = 1960 sur 22.
        assert!((bilan.etat_base_pct - 1960.0 / 22.0).abs() < 1e-9);
        assert!(bilan.rendement < 0.8);
    }
}
