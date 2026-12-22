//! `simuler --chaine` : le travail que demande chaque objet, étage par étage (D1600). Pour un kit, une machine ou une
//! tourelle, on remonte toute la chaîne d'un Worker : la roche à sortir, le minerai à fondre, les pièces à façonner, les
//! assemblages ; puis combien d'heures chaque bâtiment y passe à un niveau donné. L'étage le plus long est le goulot.

use std::collections::BTreeMap;

use moteur::donnees::Donnees;
use moteur::fabrication::{rachat, voies, Voie};
use moteur::faconneuse::{exemple, nb_lignes, tester, vitesse_niveau};
use moteur::types::IdBatiment;

/// Ce qu'un objet demande à chaque bâtiment, en heures au niveau 1, et ce qu'il faut acheter ou trouver.
#[derive(Default, Clone)]
struct Travail {
    heures: BTreeMap<IdBatiment, f64>,
    roche_kg: f64,
    ailleurs: BTreeMap<String, f64>,
}

struct Chaine<'a> {
    d: &'a Donnees,
    voies: BTreeMap<String, Vec<Voie>>,
    /// Les cases d'une ligne courante, tirées des montages d'exemple de la maquette.
    cases: BTreeMap<String, f64>,
}

impl Chaine<'_> {
    fn faire(&self, objet: &str, q: f64, t: &mut Travail, profondeur: u32) {
        let d = self.d;
        let p = &d.production;
        let liste = self.voies.get(objet).map(Vec::as_slice).unwrap_or(&[]);
        if liste.iter().any(|v| matches!(v, Voie::Excavation)) {
            t.roche_kg += q;
            return;
        }
        // La raffinerie rend plusieurs minerais à la fois : la roche se compte sur le minerai le plus demandé, plus bas.
        let choix = [
            IdBatiment::Raffinerie,
            IdBatiment::Fonderie,
            IdBatiment::Faconneuse,
            IdBatiment::Assembleuse,
            IdBatiment::Constructeur,
            IdBatiment::Chantier,
        ]
        .into_iter()
        .find_map(|b| {
            let mut faits = liste.iter().filter_map(|v| match v {
                Voie::Fabrique {
                    batiment,
                    recette,
                    entrees,
                    rendu,
                    ..
                } if *batiment == b => Some((b, recette, entrees, *rendu)),
                _ => None,
            });
            // D1609 : les pièces de structure en alliage (la dernière façon), le minerai le plus abondant.
            if b == IdBatiment::Faconneuse {
                faits.next_back()
            } else {
                faits.next()
            }
        });
        let Some((batiment, recette, entrees, rendu)) = choix.filter(|_| profondeur < 24) else {
            *t.ailleurs.entry(objet.to_string()).or_insert(0.0) += q;
            return;
        };
        let lots = q / rendu.max(1e-9);
        let h = match batiment {
            IdBatiment::Raffinerie => {
                *t.ailleurs.entry(format!("minerai:{objet}")).or_insert(0.0) += q;
                return;
            }
            IdBatiment::Fonderie => {
                lots * entrees.iter().map(|e| e.quantite).sum::<f64>() / p.fonderie.base_kg_h
            }
            IdBatiment::Faconneuse => {
                let base = d.faconneuse_lignes.piece(objet).map_or(10.0, |x| x.base_s);
                let cases = self.cases.get(objet).copied().unwrap_or(50.0);
                q * base * (1.0 + cases / 100.0) / 3600.0
            }
            _ => {
                let (par_h, r) = match batiment {
                    IdBatiment::Assembleuse => (
                        p.assembleuse.base_par_h,
                        p.assembleuse.recettes.iter().find(|r| &r.id == recette),
                    ),
                    IdBatiment::Constructeur => (
                        p.constructeur.base_par_h,
                        p.constructeur.recettes.iter().find(|r| &r.id == recette),
                    ),
                    _ => (
                        p.chantier.base_par_h,
                        p.chantier.recettes.iter().find(|r| &r.id == recette),
                    ),
                };
                lots * r.and_then(|r| r.duree).unwrap_or(1.0) / par_h
            }
        };
        *t.heures.entry(batiment).or_insert(0.0) += h;
        for e in entrees {
            self.faire(&e.objet, e.quantite * lots, t, profondeur + 1);
        }
    }
}

fn au_niveau(d: &Donnees, b: IdBatiment, niveau: u32) -> f64 {
    let p = &d.production;
    let n = f64::from(niveau.saturating_sub(1));
    match b {
        IdBatiment::Fonderie => {
            (1.0 + p.fonderie.par_niveau * n) * p.fonderie.lignes(niveau) as f64
        }
        IdBatiment::Faconneuse => nb_lignes(niveau) as f64 * vitesse_niveau(d, niveau),
        IdBatiment::Assembleuse => 1.0 + p.assembleuse.par_niveau * n,
        IdBatiment::Constructeur => 1.0 + p.constructeur.par_niveau * n,
        IdBatiment::Chantier => 1.0 + p.chantier.par_niveau * n,
        _ => 1.0,
    }
}

pub fn tableau(d: &Donnees, niveaux: &[u32]) {
    let mut cases: BTreeMap<String, f64> = BTreeMap::new();
    for e in d.faconneuse_lignes.piece.iter().flat_map(|p| &p.chemin) {
        let Some(m) = exemple(&e.exemple) else {
            continue;
        };
        if let Some(x) = tester(&d.faconneuse_lignes, &m) {
            let c = cases.entry(m.piece.clone()).or_insert(f64::from(x.cases));
            *c = c.min(f64::from(x.cases));
        }
    }
    let c = Chaine {
        d,
        voies: voies(d),
        cases,
    };
    // La part de chaque minerai dans la roche brute.
    let part = |minerai: &str| {
        d.roches
            .roches
            .iter()
            .filter(|r| r.sous_sol > 0.0)
            .flat_map(|r| &r.sorties)
            .filter(|s| s.objet == minerai)
            .map(|s| s.part)
            .sum::<f64>()
    };
    let p = &d.production;
    let mut objets: Vec<(&str, String)> = Vec::new();
    for (nom, liste) in [
        ("Assembleuse", &p.assembleuse.recettes),
        ("Constructeur", &p.constructeur.recettes),
        ("Chantier", &p.chantier.recettes),
    ] {
        objets.extend(liste.iter().map(|r| (nom, r.sortie.clone())));
    }
    println!(
        "{:<13} {:<26} {:>8} {:>8} {:<34} rachat",
        "atelier", "objet", "roche", "limite", "heures (Fond/Façon/Ass/Const/Chant)"
    );
    for (atelier, objet) in objets {
        let mut t = Travail::default();
        c.faire(&objet, 1.0, &mut t, 0);
        // La roche qu'il faut pour le minerai le plus demandé.
        let (mut roche, mut limite) = (t.roche_kg, String::new());
        for (o, q) in &t.ailleurs {
            if let Some(m) = o.strip_prefix("minerai:") {
                let r = q / part(m).max(1e-9);
                if r > roche {
                    roche = r;
                    limite = m.to_string();
                }
            }
        }
        let achats: Vec<String> = t
            .ailleurs
            .iter()
            .filter(|(o, _)| !o.starts_with("minerai:"))
            .map(|(o, q)| format!("{q:.0} {o}"))
            .collect();
        print!("{atelier:<13} {objet:<26} {roche:>8.0} {limite:>8}");
        for n in niveaux {
            print!(" | n{n}");
            for b in [
                IdBatiment::Fonderie,
                IdBatiment::Faconneuse,
                IdBatiment::Assembleuse,
                IdBatiment::Constructeur,
                IdBatiment::Chantier,
            ] {
                let h = t.heures.get(&b).copied().unwrap_or(0.0) / au_niveau(d, b, *n);
                print!(" {h:>5.2}");
            }
        }
        // Ce que rapporteraient les mêmes minerais, vendus tels quels ; et ce que fabriquer multiplie.
        let brut: f64 = t
            .ailleurs
            .iter()
            .filter_map(|(o, q)| Some(q * rachat(d, o.strip_prefix("minerai:")?)))
            .sum();
        let prix = rachat(d, &objet);
        println!(
            " | {prix:>6.0} TX | minerais {brut:>6.0} TX | × {:.2} | {}",
            prix / brut.max(1e-9),
            achats.join(", ")
        );
    }
}
