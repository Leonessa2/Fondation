//! Le chercheur de failles de `simuler --soiree` : sur une copie de la base d'un joueur, il essaie au hasard TOUS les gestes du
//! jeu, à temps arrêté, avec des valeurs normales et des valeurs absurdes. La liste des gestes est lue dans le code du moteur :
//! un geste ajouté au jeu est essayé sans rien changer ici.
//!
//! Il relève : un geste qui crée de la valeur (TX, objets, véhicules, bâtiments, comptés au prix des boutiques), une quantité
//! négative ou impossible, un plantage, et les gestes acceptés qu'aucun joueur simulé ne fait.
//!
//! Un signalement n'est pas une preuve : un cadeau de mission ou une réponse à un imprévu crée de la valeur exprès.

use std::collections::{BTreeMap, BTreeSet};
use std::panic::{catch_unwind, AssertUnwindSafe};

use moteur::actions::{cout_amelioration, jouer_avec, Action};
use moteur::donnees::Donnees;
use moteur::etat::EtatBase;
use moteur::types::IdBatiment;
use serde_json::{json, Map, Value};

const SOURCE: &str = include_str!("../../moteur/src/actions.rs");

pub struct Geste {
    pub nom: String,
    champs: Vec<(String, String)>,
}

fn serpent(nom: &str) -> String {
    let mut s = String::new();
    for (i, c) in nom.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            s.push('_');
        }
        s.extend(c.to_lowercase());
    }
    s
}

/// Les gestes du jeu, lus dans `pub enum Action`.
pub fn gestes() -> Vec<Geste> {
    let debut = SOURCE.find("pub enum Action {").expect("enum Action");
    let mut liste: Vec<Geste> = Vec::new();
    for ligne in SOURCE[debut..].lines().skip(1) {
        if ligne.starts_with('}') {
            break;
        }
        let nu = ligne.trim();
        if nu.starts_with("//") || nu.starts_with('#') {
            continue;
        }
        let retrait = ligne.len() - ligne.trim_start().len();
        if retrait == 4 && nu.starts_with(|c: char| c.is_ascii_uppercase()) {
            let nom: String = nu.chars().take_while(|c| c.is_alphanumeric()).collect();
            liste.push(Geste {
                nom,
                champs: Vec::new(),
            });
        } else if retrait == 8 {
            if let (Some((champ, genre)), Some(g)) = (nu.split_once(": "), liste.last_mut()) {
                g.champs
                    .push((champ.into(), genre.trim_end_matches(',').into()));
            }
        }
    }
    liste
}

/// Ce dont le chercheur se sert pour remplir les champs.
pub struct Mots {
    ids: Vec<String>,
    achats: Vec<String>,
    compagnies: Vec<String>,
    villes: Vec<String>,
    recherches: Vec<String>,
    missions: Vec<String>,
    prix: BTreeMap<String, f64>,
}

impl Mots {
    pub fn lire(d: &Donnees) -> Mots {
        // Tous les identifiants des fichiers de données (recettes, incidents, chantiers…).
        let mut ids = BTreeSet::new();
        let dossier = concat!(env!("CARGO_MANIFEST_DIR"), "/../../donnees");
        for f in std::fs::read_dir(dossier).into_iter().flatten().flatten() {
            if f.path().extension().is_some_and(|e| e == "toml") {
                for l in std::fs::read_to_string(f.path())
                    .unwrap_or_default()
                    .lines()
                {
                    if let Some(v) = l.strip_prefix("id = \"") {
                        ids.insert(v.split('"').next().unwrap_or("").to_string());
                    }
                }
            }
        }
        let mut prix: BTreeMap<String, f64> = BTreeMap::new();
        for a in &d.metropole.articles {
            let p = a.achat.unwrap_or(0.0).max(a.vente.unwrap_or(0.0));
            let e = prix.entry(a.objet.clone()).or_insert(0.0);
            *e = e.max(p);
        }
        for id in &ids {
            if d.objet(id).is_some() {
                prix.entry(id.clone()).or_insert(0.0);
            }
        }
        let compagnies: BTreeSet<String> = d
            .metropole
            .articles
            .iter()
            .map(|a| a.compagnie.clone())
            .collect();
        Mots {
            achats: d
                .metropole
                .articles
                .iter()
                .filter(|a| a.achat.is_some() && a.ligue.is_none())
                .map(|a| a.objet.clone())
                .collect(),
            compagnies: compagnies.into_iter().collect(),
            villes: vec![d.ville_proche().id.clone()],
            recherches: d
                .production
                .recherche
                .iter()
                .map(|r| r.id.clone())
                .collect(),
            missions: d.missions.missions.iter().map(|m| m.id.clone()).collect(),
            ids: ids.into_iter().collect(),
            prix,
        }
    }
}

struct De(u64);

impl De {
    fn n(&mut self, max: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 11) % max.max(1) as u64) as usize
    }
    fn un<T: Clone>(&mut self, l: &[T]) -> Option<T> {
        (!l.is_empty()).then(|| l[self.n(l.len())].clone())
    }
}

fn valeur_de(champ: &str, genre: &str, m: &Mots, etat: &EtatBase, de: &mut De) -> Option<Value> {
    if let Some(g) = genre
        .strip_prefix("Option<")
        .and_then(|g| g.strip_suffix('>'))
    {
        if de.n(2) == 0 {
            return Some(Value::Null);
        }
        return valeur_de(champ, g, m, etat, de);
    }
    let en_stock: Vec<String> = etat
        .entrepot
        .keys()
        .chain(etat.flottes.iter().flat_map(|f| f.soute.keys()))
        .cloned()
        .collect();
    Some(match genre {
        "bool" => json!(de.n(2) == 0),
        "IdBatiment" => serde_json::to_value(de.un(&IdBatiment::TOUS)?).ok()?,
        "usize" | "u8" => json!(de.un(&[0, 0, 0, 0, 1, 1, 2, 3, 200])?),
        "u32" => json!(de.un(&[0u32, 1, 1, 1, 2, 3, 10, 100, u32::MAX])?),
        "i64" => json!(de.un(&[-1_000i64, 0, 1, 10, 100, 1_000, 1_000_000_000_000])?),
        "f64" if champ == "x" || champ == "y" => json!(de.n(4_000) as f64),
        "f64" => json!(de.un(&[-5.0, 0.0, 0.4, 1.0, 1.0, 2.0, 10.0, 100.0, 1e4, 1e15])?),
        "Mode" => json!(de.un(&["manuel", "auto"])?),
        "Piece" => json!(de.un(&["pompe", "chaudiere", "turbine"])?),
        "Combustible" => json!(de.un(&["biomasse", "charbon", "gaz", "carburant", "nucleaire"])?),
        "Outil" => json!(de.un(&["regulateur", "economiseur", "refroidisseur"])?),
        "TacheChantier" => json!(de.un(&["maintenance", "fabrication"])?),
        "stockage::Partie" => json!(de.un(&["entree", "sortie"])?),
        "crate::front::Voie" => json!(de.un(&["moi", "superviseur", "train"])?),
        "Vec<Combustible>" => json!(["gaz", "charbon"]),
        "Vec<Materiau>" => {
            let objet = de.un(&en_stock)?;
            let q = valeur_de("quantite", "f64", m, etat, de)?;
            json!([{ "objet": objet, "quantite": q }, { "objet": objet, "quantite": q }])
        }
        "String" => json!(match champ {
            "ville" => de.un(&m.villes)?,
            "compagnie" => de.un(&m.compagnies)?,
            "recherche" => de.un(&m.recherches)?,
            "mission" => de.un(&m.missions)?,
            "planete" | "vers" if de.n(2) == 0 => de.un(&["teide", "aliare", "celean"])?.into(),
            "reseau" => de.un(&["eau", "gaz"])?.into(),
            "de" | "vers" | "monnaie" => de.un(&["tx", "teide", "aliare", "celean"])?.into(),
            "objet" | "equipement" | "kit" | "combustible" => match de.n(10) {
                0..=6 => de.un(&en_stock)?,
                7 | 8 => de.un(&m.achats)?,
                _ => de.un(&m.ids)?,
            },
            _ => de.un(&m.ids)?,
        }),
        // Les montages dessinés à la main (lignes, cuisine, prototypes) : pas essayés.
        _ => return None,
    })
}

fn action(g: &Geste, m: &Mots, etat: &EtatBase, de: &mut De) -> Option<Action> {
    let mut o = Map::new();
    o.insert("type".into(), json!(serpent(&g.nom)));
    for (champ, genre) in &g.champs {
        o.insert(champ.clone(), valeur_de(champ, genre, m, etat, de)?);
    }
    serde_json::from_value(Value::Object(o)).ok()
}

/// Les parties de la base où il y a des biens.
const BIENS: [&str; 23] = [
    "preparations",
    "entrepot",
    "hangar",
    "flottes",
    "centrale",
    "raffinerie",
    "recycleur",
    "fonderie",
    "faconneuse",
    "faconneuse_paralleles",
    "chantier",
    "assembleuse",
    "constructeur",
    "cuisine",
    "modules",
    "tourelles",
    "modules_tir",
    "dome",
    "radar_perimetre",
    "contremesures",
    "excavation",
    "foreuse",
    "batiments",
];

fn compter(v: &Value, m: &Mots, total: &mut f64) {
    let prix = |o: &str| m.prix.get(o).copied().unwrap_or(0.0);
    match v {
        Value::Object(o) => {
            for (k, x) in o {
                match x {
                    // La soute d'une flotte est déjà la somme de celles de ses véhicules.
                    _ if k == "vaisseaux" => {
                        for v in x.as_array().into_iter().flatten() {
                            let mut v = v.clone();
                            if let Some(v) = v.as_object_mut() {
                                v.remove("soute");
                            }
                            compter(&v, m, total);
                        }
                    }
                    // Le carburant d'un trajet, rendu si l'on s'arrête : {objet, kg}.
                    _ if k == "trajet" => {
                        let c = &x["carburant"];
                        let objet = c["objet"].as_str().unwrap_or("");
                        *total += prix(objet) * c["kg"].as_f64().unwrap_or(0.0);
                    }
                    _ if matches!(
                        k.as_str(),
                        "recette"
                            | "plan"
                            | "consignes"
                            | "suite"
                            | "nom"
                            | "niveaux"
                            | "recharges"
                    ) => {}
                    // « perimetre:munitions_magique » : le même objet, rangé ailleurs.
                    Value::Number(n)
                        if k.rsplit(':').next().is_some_and(|o| m.prix.contains_key(o)) =>
                    {
                        *total +=
                            prix(k.rsplit(':').next().unwrap_or(k)) * n.as_f64().unwrap_or(0.0)
                    }
                    _ => compter(x, m, total),
                }
            }
        }
        Value::Array(l) => l.iter().for_each(|x| compter(x, m, total)),
        Value::String(s) => *total += prix(s),
        _ => {}
    }
}

/// Ce que vaut la base, au prix fort des boutiques.
pub fn fortune(d: &Donnees, etat: &EtatBase, m: &Mots) -> f64 {
    let v = serde_json::to_value(etat).expect("état");
    let mut total = etat.tx as f64;
    for cle in BIENS {
        if let Some(x) = v.get(cle) {
            compter(x, m, &mut total);
        }
    }
    let gen = |prefixe: &str, g: u8| {
        let id = format!("{prefixe}_{g}");
        m.prix.get(&id).copied().unwrap_or(0.0)
    };
    total += etat
        .foreuse
        .robots
        .iter()
        .map(|g| gen("robx", *g))
        .sum::<f64>();
    let c = &etat.commandement;
    total += c.maintenance.iter().map(|g| gen("robx", *g)).sum::<f64>();
    total += c.personnel.iter().map(|g| gen("androide", *g)).sum::<f64>();
    total += c.baies.iter().map(|g| gen("baie_calcul", *g)).sum::<f64>();
    for l in &etat.centrale.lignes {
        for (nom, places) in [
            ("pompe", &l.pompes),
            ("chaudiere", &l.chaudieres),
            ("turbine", &l.turbines),
        ] {
            total += places.iter().flatten().map(|g| gen(nom, *g)).sum::<f64>();
        }
    }
    for c in &etat.commandes {
        if c.achat {
            total += m.prix.get(&c.objet).copied().unwrap_or(0.0) * c.quantite;
            for l in &c.lignes {
                total += m.prix.get(&l.objet).copied().unwrap_or(0.0) * l.quantite;
            }
        } else {
            total += c.net_tx as f64;
        }
    }
    // Ce qu'il doit encore, et ce qui n'est que loué, n'est pas à lui.
    for p in &etat.prets {
        total -= p.du_tx as f64;
    }
    for id in &etat.installes {
        let nom = serde_json::to_value(id).ok();
        let nom = nom.as_ref().and_then(|v| v.as_str()).unwrap_or("");
        total += m.prix.get(&format!("kit_{nom}")).copied().unwrap_or(0.0);
    }
    for (id, b) in &etat.batiments {
        for n in 1..=b.niveau {
            if let Some(c) = cout_amelioration(d, *id, n) {
                total += c.tx as f64;
                for x in &c.materiaux {
                    total += m.prix.get(&x.objet).copied().unwrap_or(0.0) * x.quantite;
                }
            }
        }
    }
    total
}

/// Une quantité négative ou impossible dans la base.
fn impossible(etat: &EtatBase) -> Option<String> {
    if etat.tx < 0 {
        return Some(format!("tx = {}", etat.tx));
    }
    let soutes = etat.flottes.iter().flat_map(|f| f.soute.iter());
    etat.entrepot
        .iter()
        .chain(soutes)
        .find(|(_, q)| !q.is_finite() || **q < -1e-6)
        .map(|(o, q)| format!("{o} = {q}"))
}

#[derive(Default)]
pub struct Releve {
    pub essais: u64,
    pub acceptes: BTreeMap<String, u64>,
    pub tentes: BTreeSet<String>,
    /// Par geste : combien de fois, le plus gros gain, et ce geste-là (avec celui d'avant).
    pub gains: BTreeMap<String, (u64, f64, String)>,
    pub impossibles: BTreeMap<String, (u64, String)>,
    pub plantages: BTreeMap<String, (u64, String)>,
}

impl Releve {
    pub fn joindre(&mut self, autre: Releve) {
        self.essais += autre.essais;
        for (k, n) in autre.acceptes {
            *self.acceptes.entry(k).or_default() += n;
        }
        self.tentes.extend(autre.tentes);
        for (k, (n, g, x)) in autre.gains {
            let e = self.gains.entry(k).or_insert((0, 0.0, String::new()));
            e.0 += n;
            if g > e.1 {
                (e.1, e.2) = (g, x);
            }
        }
        for (ici, la) in [
            (&mut self.impossibles, autre.impossibles),
            (&mut self.plantages, autre.plantages),
        ] {
            for (k, (n, x)) in la {
                ici.entry(k).or_insert((0, x)).0 += n;
            }
        }
    }
}

/// `suites` suites de gestes au hasard, à partir de cette base, à l'heure `t` arrêtée.
pub fn chercher(
    d: &Donnees,
    depart: &EtatBase,
    t: i64,
    m: &Mots,
    gestes: &[Geste],
    (suites, graine): (u32, u64),
) -> Releve {
    let mut r = Releve::default();
    let mut de = De(graine | 1);
    for _ in 0..suites {
        let mut etat = depart.clone();
        let mut avant = fortune(d, &etat, m);
        let mut histoire: Vec<String> = Vec::new();
        for _ in 0..60 {
            let g = &gestes[de.n(gestes.len())];
            // Cette soirée se joue sans ligue ; un lot n'est qu'une suite de gestes.
            if matches!(
                g.nom.as_str(),
                "RejoindreLigue" | "Lot" | "LouerRobots" | "LouerTourelles"
            ) {
                continue;
            }
            let Some(a) = action(g, m, &etat, &mut de) else {
                continue;
            };
            r.essais += 1;
            r.tentes.insert(g.nom.clone());
            let mut suite = etat.clone();
            let rendu = catch_unwind(AssertUnwindSafe(|| jouer_avec(d, &mut suite, &a, t)));
            let texte = format!("{a:?}");
            match rendu {
                Err(_) => {
                    r.plantages.entry(g.nom.clone()).or_insert((0, texte)).0 += 1;
                    continue;
                }
                Ok(Err(_)) => continue,
                Ok(Ok(())) => {}
            }
            *r.acceptes.entry(g.nom.clone()).or_default() += 1;
            histoire.push(texte);
            let fin = histoire[histoire.len().saturating_sub(3)..].join("  puis  ");
            if let Some(quoi) = impossible(&suite) {
                let texte = format!("{quoi} après {fin}");
                r.impossibles.entry(g.nom.clone()).or_insert((0, texte)).0 += 1;
                break;
            }
            let apres = fortune(d, &suite, m);
            if apres > avant + 2.0 {
                let e = r
                    .gains
                    .entry(g.nom.clone())
                    .or_insert((0, 0.0, String::new()));
                e.0 += 1;
                if apres - avant > e.1 {
                    let json = |e: &EtatBase| serde_json::to_value(e).expect("état");
                    let mut liste = Vec::new();
                    differences(&json(&etat), &json(&suite), "", &mut liste);
                    let detail = format!("{fin}\n      {}", liste.join("\n      "));
                    (e.1, e.2) = (apres - avant, detail);
                }
            }
            avant = apres;
            etat = suite;
        }
    }
    r
}

/// Ce qui change d'une base à l'autre, chemin par chemin (sans le journal), pour vérifier un signalement.
fn differences(avant: &Value, apres: &Value, chemin: &str, liste: &mut Vec<String>) {
    if avant == apres || liste.len() >= 12 {
        return;
    }
    match (avant, apres) {
        (Value::Object(a), Value::Object(b)) => {
            let cles: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
            for k in cles {
                if !matches!(k.as_str(), "journal" | "transactions") {
                    let vide = Value::Null;
                    differences(
                        a.get(k).unwrap_or(&vide),
                        b.get(k).unwrap_or(&vide),
                        &format!("{chemin}/{k}"),
                        liste,
                    );
                }
            }
        }
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() => {
            for (i, (x, y)) in a.iter().zip(b).enumerate() {
                differences(x, y, &format!("{chemin}/{i}"), liste);
            }
        }
        _ => {
            let court = |v: &Value| v.to_string().chars().take(160).collect::<String>();
            liste.push(format!("{chemin} : {} → {}", court(avant), court(apres)));
        }
    }
}
