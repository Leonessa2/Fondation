//! Le rapport : les chiffres en JSON, et une page HTML autonome (courbes, tableaux, constats) qui les lit.

use moteur::donnees::Donnees;
use moteur::etat::EtatBase;
use moteur::types::IdBatiment;
use serde_json::{json, Value};

use crate::joueur::Joueur;
use crate::mesure::{Mesure, Suivi, CAPS_NIVEAU};

const GABARIT: &str = include_str!("rapport.html");

fn nom_batiment(id: IdBatiment) -> &'static str {
    match id {
        IdBatiment::Commandement => "Commandement",
        IdBatiment::Centrale => "Centrale",
        IdBatiment::TourDrones => "Tour de drones",
        IdBatiment::Entrepot => "Entrepôt",
        IdBatiment::Quai => "Quai",
        IdBatiment::Spatioport => "Spatioport",
        IdBatiment::Foreuse => "Foreuse",
        IdBatiment::Raffinerie => "Raffinerie",
        IdBatiment::Fonderie => "Fonderie",
        IdBatiment::Faconneuse => "Façonneuse",
        IdBatiment::Assembleuse => "Assembleuse",
        IdBatiment::Constructeur => "Constructeur",
        IdBatiment::Chantier => "Chantier",
        IdBatiment::Fusionneur => "Fusionneur",
        IdBatiment::AtelierVehicules => "Atelier",
        IdBatiment::Labo => "Labo",
        IdBatiment::Caserne => "Caserne",
        IdBatiment::Radar => "Radar",
        IdBatiment::Gare => "Gare",
        IdBatiment::LanceMissiles => "Lance-missiles",
        IdBatiment::Cuisine => "Cuisine",
        IdBatiment::Bourse => "Bourse",
        IdBatiment::Recycleur => "Recycleur",
        IdBatiment::Perimetre => "Périmètre",
    }
}

/// Le refus du moteur, dit simplement.
fn nom_refus(cle: &str) -> String {
    let texte = match cle {
        "TxInsuffisants" => "pas assez de TX",
        "CpuInsuffisant" => "pas assez de CPU",
        "CpuRobots" => "monter un bâtiment arrêterait un robot (CPU)",
        "EtatTropBas" => "base trop abîmée (état < 50 %)",
        "QuaisOccupes" => "quais occupés",
        "PlusDePlace" => "plus de place",
        "EntrepotPlein" => "Entrepôt plein",
        "MateriauxInsuffisants" => "matériaux manquants",
        "DemandeInvalide" => "demande refusée",
        "ObjetAbsent" => "objet absent",
        "RienAReparer" => "rien à réparer",
        "StockagePlein" => "stockage plein",
        autre => {
            if let Some(cause) = autre.strip_prefix("CpuRobots/") {
                return match cause.strip_prefix("Matériaux : ") {
                    Some(m) => format!(
                        "CPU plein, le Commandement manque de {}",
                        m.replace('_', " ")
                    ),
                    None => format!("CPU plein, Commandement : {}", nom_refus(cause)),
                };
            }
            if let Some(m) = autre.strip_prefix("Matériaux : ") {
                return format!("il manque : {}", m.replace('_', " "));
            }
            autre
        }
    };
    texte.into()
}

fn derniere(s: &Suivi) -> Option<&Mesure> {
    s.serie.last()
}

/// Le plus long palier sans amélioration (jours), et s'il dure encore à la fin.
fn palier(s: &Suivi) -> (f64, f64, bool) {
    let mut meilleur = (0.0, 0.0, false);
    let mut depuis = 0.0;
    let mut niveau = 0;
    for m in &s.serie {
        if m.niveau != niveau {
            niveau = m.niveau;
            depuis = m.jour;
        }
        let duree = m.jour - depuis;
        if duree > meilleur.0 {
            meilleur = (duree, depuis, false);
        }
    }
    if let Some(m) = s.serie.last() {
        meilleur.2 = (m.jour - depuis) >= meilleur.0 - 1e-9 && meilleur.0 > 0.0;
    }
    meilleur
}

fn ventes_par_jour(s: &Suivi, jours: usize) -> f64 {
    let n = s.serie.len();
    if n < 2 {
        return 0.0;
    }
    let de = n.saturating_sub(jours + 1);
    let (a, b) = (&s.serie[de], &s.serie[n - 1]);
    (b.ventes - a.ventes) / (b.jour - a.jour).max(1e-9)
}

pub fn donnees(
    d: &Donnees,
    joueurs: &[(&Joueur, &EtatBase, &Suivi)],
    jours: u32,
    planete: &str,
    regles: &[String],
) -> Value {
    let series: Vec<Value> = joueurs
        .iter()
        .map(|(j, _, s)| json!({ "nom": j.profil.nom, "type": j.profil.genre, "description": j.profil.description, "serie": s.serie }))
        .collect();

    let graphes = json!([
        { "titre": "Niveau de la base", "cle": "niveau", "aide": "Somme des niveaux des 14 bâtiments." },
        { "titre": "Niveau du bâtiment le plus haut", "cle": "niveau_max", "aide": "Au niveau 5, il faut des plaques ; au niveau 10, du fil." },
        { "titre": "TX en caisse", "cle": "tx" },
        { "titre": "Ventes cumulées (TX)", "cle": "ventes", "aide": "Brut, avant taxe et course." },
        { "titre": "Roches extraites par heure (kg)", "cle": "roches_h" },
        { "titre": "Minerai raffiné par heure (kg)", "cle": "raffinage_h" },
        { "titre": "Énergie demandée (MW)", "cle": "demande_mw", "aide": "La Centrale d'origine donne 39 MW." },
        { "titre": "État de la base (%)", "cle": "etat_pct", "max": 100 },
        { "titre": "Plaques en stock", "cle": "plaques" },
        { "titre": "Lingots de fer en stock", "cle": "lingots" },
        { "titre": "Remplissage de l'Entrepôt (%)", "cle": "entrepot_pct" },
        { "titre": "Points de classement", "cle": "points", "aide": "Major (raidable) à 1 500 points." }
    ]);

    let fin_lignes: Vec<Value> = joueurs
        .iter()
        .map(|(j, e, s)| {
            let m = derniere(s);
            json!([
                j.profil.nom,
                j.profil.genre,
                s.connexions,
                e.niveau_base(),
                m.map_or(0, |m| m.niveau_max),
                moteur::vue::points(e),
                e.tx,
                (ventes_par_jour(s, 7)).round(),
                m.map_or(0.0, |m| m.roches_h.round()),
                e.foreuse.robots.len(),
                j.trouvailles,
                j.evenements,
                j.camps,
                j.raids,
                j.pille_kg.round(),
                j.subis,
                j.perdu_kg.round(),
                j.butin.get("plaque").copied().unwrap_or(0.0).round(),
                m.map_or(0.0, |m| m.etat_pct.round()),
            ])
        })
        .collect();

    let mut caps: Vec<String> = CAPS_NIVEAU.iter().map(|c| format!("niveau {c}")).collect();
    caps.extend(
        [
            "un bâtiment niveau 2",
            "Fonderie",
            "un bâtiment niveau 5",
            "un bâtiment niveau 10",
            "Major",
        ]
        .map(String::from),
    );
    let jalons_lignes: Vec<Value> = joueurs
        .iter()
        .map(|(j, _, s)| {
            let mut l = vec![json!(j.profil.nom)];
            for c in &caps {
                l.push(
                    s.jalons
                        .get(c)
                        .map_or(json!("—"), |jour| json!(format!("j{:.1}", jour))),
                );
            }
            Value::Array(l)
        })
        .collect();
    let mut jalons_entetes = vec!["Joueur".to_string()];
    jalons_entetes.extend(caps.iter().map(|c| c.replace("niveau ", "niv. ")));

    let batiments: Vec<IdBatiment> = IdBatiment::TOUS.into_iter().collect();
    let mut bat_entetes = vec!["Joueur".to_string()];
    bat_entetes.extend(batiments.iter().map(|b| nom_batiment(*b).to_string()));
    let bat_lignes: Vec<Value> = joueurs
        .iter()
        .map(|(j, e, _)| {
            let mut l = vec![json!(j.profil.nom)];
            l.extend(batiments.iter().map(|b| {
                if e.connecte(*b) || e.niveau(*b) > 0 {
                    json!(e.niveau(*b))
                } else {
                    json!("—")
                }
            }));
            Value::Array(l)
        })
        .collect();

    // Ce qui bloque : la raison la plus fréquente qui empêche l'amélioration jugée la plus utile.
    let mut raisons: Vec<String> = Vec::new();
    for (_, _, s) in joueurs {
        for k in s.blocages.keys() {
            if !raisons.contains(k) {
                raisons.push(k.clone());
            }
        }
    }
    raisons.sort_by_key(|k| {
        std::cmp::Reverse(
            joueurs
                .iter()
                .map(|(_, _, s)| s.blocages.get(k).copied().unwrap_or(0))
                .sum::<u32>(),
        )
    });
    let mut refus_entetes = vec!["Joueur".to_string(), "Connexions".to_string()];
    // Les six freins les plus fréquents seulement : au-delà, le tableau ne se lit plus.
    raisons.truncate(6);
    refus_entetes.extend(raisons.iter().map(|r| nom_refus(r)));
    let refus_lignes: Vec<Value> = joueurs
        .iter()
        .map(|(j, _, s)| {
            let mut l = vec![json!(j.profil.nom), json!(s.connexions)];
            l.extend(raisons.iter().map(|r| {
                let n = s.blocages.get(r).copied().unwrap_or(0);
                json!(format!(
                    "{} %",
                    (100.0 * f64::from(n) / f64::from(s.connexions.max(1))).round()
                ))
            }));
            Value::Array(l)
        })
        .collect();

    let mut constats = constats(joueurs, &raisons);
    constats.extend(constats_regles(d));

    json!({
        "chapeau": format!(
            "{} joueurs automatiques, {} jours réels sur {} (≈ {} jours de jeu), avec les règles et les chiffres actuels du moteur. Chacun sort de la prise en main jouée en entier, puis se connecte à son rythme.",
            joueurs.len(), jours, planete_nom(planete), (f64::from(jours) * moteur::calendrier::JEU_PAR_REEL).round()
        ) + &if regles.is_empty() { String::new() } else { format!(" Chiffres changés pour cet essai : {}.", regles.join(" ; ")) },
        "pied": "Généré par crates/simulateur (cargo run --release -p simulateur). Les joueurs sont décrits dans crates/simulateur/profils.toml.",
        "jours": jours,
        "joueurs": series,
        "graphes": graphes,
        "constats": constats,
        "fin": {
            "entetes": ["Joueur", "Type", "Connexions", "Niveau base", "Bât. le plus haut", "Points", "TX", "Ventes / jour (7 derniers)", "Roches / h", "Robots", "Trouvailles", "Événements", "Camps de bandits", "Raids menés", "Pillé (kg)", "Raids subis", "Perdu (kg)", "Plaques trouvées", "État %"],
            "lignes": fin_lignes,
        },
        "jalons": { "entetes": jalons_entetes, "lignes": jalons_lignes },
        "batiments": { "entetes": bat_entetes, "lignes": bat_lignes },
        "refus": { "entetes": refus_entetes, "lignes": refus_lignes },
        "limites": [
            "Rien de ce que le serveur fait entre les joueurs : raids d'autres planètes (seulement contre les Major), commande du jour disputée, événements publics et leur butin, Comptoir, Parlement, chantiers de la planète, front de l'Essaim, sabotages.",
            "Les vagues de l'Essaim viennent de la ruche la plus proche, sans la santé partagée des ruches tenue par le serveur.",
            "Un type par façon de jouer (D1592) : les Normaux se comparent entre eux, les ligues entre elles. Le Worker n'est pas ici : il vit de ses ateliers, que ce joueur-ci ne sait pas faire tourner (simuler --worker).",
            "Une ligue dès qu'elle s'ouvre (D1550), mais pas ses bâtiments : pas de Façonneuse, de Fusionneur ni de Recycleur, pas de vaisseaux ; seul le Raider lance des raids.",
            "Le joueur automatique est sensé mais pas génial : il suit un ordre fixe (entretien, logistique, robots, androïdes, Fonderie, Centrale, améliorations utiles, puis les autres). Un vrai joueur fera mieux ou moins bien.",
            "Chaque sortie en Buggy dure au plus le temps prévu dans le profil ; le joueur reste connecté pendant la sortie.",
        ],
    })
}

fn planete_nom(id: &str) -> String {
    let mut c = id.chars();
    c.next().map_or_else(String::new, |p| {
        p.to_uppercase().collect::<String>() + c.as_str()
    })
}

/// Ce que les chiffres des données disent d'eux-mêmes, sans simulation.
fn constats_regles(d: &Donnees) -> Vec<String> {
    let mut v = Vec::new();
    // Les scories que laisse 1 kg de minerai raffiné vendu, en moyenne sur le mélange du sous-sol, face à ce
    // qu'attend le contrôleur (D658).
    let (mut scories, mut vendu) = (0.0, 0.0);
    for r in &d.roches.roches {
        for s in &r.sorties {
            if s.objet == "scories" {
                scories += r.sous_sol * s.part;
            } else {
                vendu += r.sous_sol * s.part;
            }
        }
    }
    let i = &d.capitale.inspection;
    if vendu > 0.0 {
        let laisse = scories / vendu;
        let seuil = i.taux_raffine * (1.0 - i.tolerance_pct / 100.0);
        v.push(format!(
            "<strong>Inspection</strong> : la Raffinerie laisse en moyenne {laisse:.2} kg de scories par kg de minerai raffiné vendu ; le contrôleur en attend {:.2} (tolérance {:.0} %). {}",
            i.taux_raffine,
            i.tolerance_pct,
            if laisse < seuil {
                "Un joueur honnête qui vend tout ce qu'il raffine est donc à l'amende."
            } else {
                "Un joueur honnête qui garde ses scories passe."
            }
        ));
    }
    // Les matériaux des niveaux, et d'où ils viennent pour un joueur sans ligue.
    for m in &d.batiments.materiaux {
        let source = match m.objet.as_str() {
            "lingot_fer" => "la Fonderie (kit à acheter, 4000 TX)",
            "plaque" => {
                "AstroCasse (15 TX, D1143), les épaves trouvées en Buggy (et la Façonneuse, réservée à la ligue Worker)"
            }
            "fil" => {
                "AstroCasse (25 TX, D1143), les trésors des tempêtes (et la Façonneuse, réservée à la ligue Worker)"
            }
            _ => continue,
        };
        v.push(format!(
            "<strong>{}</strong> dès le niveau {} ; source : {source}.",
            m.objet.replace('_', " "),
            m.depuis_niveau
        ));
    }
    v
}

fn constats(joueurs: &[(&Joueur, &EtatBase, &Suivi)], raisons: &[String]) -> Vec<String> {
    let mut v = Vec::new();
    let par_niveau: Vec<(&str, u32)> = joueurs
        .iter()
        .map(|(j, e, _)| (j.profil.nom.as_str(), e.niveau_base()))
        .collect();
    if let (Some(haut), Some(bas)) = (
        par_niveau.iter().max_by_key(|p| p.1),
        par_niveau.iter().min_by_key(|p| p.1),
    ) {
        v.push(format!(
            "<strong>Écart entre joueurs</strong> : {} finit au niveau de base {}, {} au niveau {} (× {:.1}).",
            haut.0, haut.1, bas.0, bas.1, f64::from(haut.1) / f64::from(bas.1.max(1))
        ));
    }
    for (j, _, s) in joueurs {
        let (duree, depuis, encore) = palier(s);
        if encore && duree >= 7.0 {
            v.push(format!(
                "<strong>{}</strong> ne monte plus aucun bâtiment depuis le jour {:.0} ({:.0} jours de palier à la fin).",
                j.profil.nom, depuis, duree
            ));
        }
    }
    // D929 (Q-K145) : l'Excavation pleine à l'arrivée du joueur, qui perd tout ce qu'elle aurait foré depuis.
    for (j, _, s) in joueurs {
        if s.connexions > 0 && s.excavation_pleine * 4 >= s.connexions {
            v.push(format!(
                "<strong>{}</strong> trouve l'Excavation déjà pleine (arrêtée) à {:.0} % de ses connexions ({} sur {}).",
                j.profil.nom,
                f64::from(s.excavation_pleine) * 100.0 / f64::from(s.connexions),
                s.excavation_pleine,
                s.connexions
            ));
        }
    }
    // D930 (Q-K139) : la Centrale à court de combustible à l'arrivée du joueur.
    for (j, _, s) in joueurs {
        if s.connexions > 0 && s.centrale_a_sec * 10 >= s.connexions {
            v.push(format!(
                "<strong>{}</strong> trouve une ligne de la Centrale à court de combustible à {:.0} % de ses connexions ({} sur {}).",
                j.profil.nom,
                f64::from(s.centrale_a_sec) * 100.0 / f64::from(s.connexions),
                s.centrale_a_sec,
                s.connexions
            ));
        }
    }
    let (vagues, perdues): (u32, u32) = joueurs
        .iter()
        .map(|(_, _, s)| (s.vagues, s.vagues_perdues))
        .fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
    if vagues > 0 {
        v.push(format!(
            "<strong>Vagues de l'Essaim</strong> : {perdues} perdues sur {vagues} ({:.0} %), avec les tourelles du départ et une tourelle neuve achetée après chaque défaite.",
            100.0 * f64::from(perdues) / f64::from(vagues)
        ));
    }
    let riches: Vec<String> = joueurs
        .iter()
        .filter(|(_, e, _)| e.tx >= 20_000)
        .map(|(j, e, _)| format!("{} ({} TX)", j.profil.nom, e.tx))
        .collect();
    if !riches.is_empty() {
        v.push(format!("<strong>TX sans emploi</strong> : {} finissent avec des TX qu'ils ne peuvent plus dépenser en améliorations.", riches.join(", ")));
    }
    if let Some(r) = raisons.first() {
        let total: u32 = joueurs
            .iter()
            .map(|(_, _, s)| s.blocages.get(r).copied().unwrap_or(0))
            .sum();
        let connexions: u32 = joueurs.iter().map(|(_, _, s)| s.connexions).sum();
        v.push(format!(
            "<strong>Premier frein</strong> : « {} », à {:.0} % des connexions (tous joueurs).",
            nom_refus(r),
            100.0 * f64::from(total) / f64::from(connexions.max(1))
        ));
    }
    for (j, _, s) in joueurs {
        if let Some(jour) = s.jalons.get("un bâtiment niveau 5") {
            v.push(format!("<strong>{}</strong> passe le cap des plaques (un bâtiment au niveau 5) au jour {:.1}.", j.profil.nom, jour));
        }
    }
    let sans = joueurs
        .iter()
        .filter(|(_, _, s)| !s.jalons.contains_key("un bâtiment niveau 5"))
        .count();
    if sans > 0 {
        v.push(format!(
            "{sans} joueur(s) sur {} n'ont jamais un bâtiment au niveau 5 (il faut des plaques).",
            joueurs.len()
        ));
    }
    v
}

pub fn html(donnees: &Value) -> String {
    let json = serde_json::to_string(donnees)
        .expect("json")
        .replace("</", "<\\/");
    GABARIT.replace("/*DONNEES*/null", &json)
}
