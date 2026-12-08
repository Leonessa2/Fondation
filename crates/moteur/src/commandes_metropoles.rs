//! Les commandes des Métropoles (D289, GISEMENTS §11). Chaque lundi, chaque Métropole publie 3 commandes
//! de minerais habituels (pas le charbon), valables 7 jours : au moins un minerai rare, jamais le même
//! minerai deux semaines de suite dans une Métropole, jamais le même dans deux Métropoles d'une planète
//! la même semaine. Quantité : ce que 4 bases ayant le gisement produisent en 3 jours avec une ligne de
//! 100 kg/h ; prix : 2 fois (volume) ou 3 fois (rare) le rachat de Sellr. N'importe qui livre, par cargo,
//! comme une vente à l'acheteur de la ville, jusqu'à ce que la quantité soit atteinte.
//!
//! Les commandes se calculent ici, toujours les mêmes pour une semaine : rien à enregistrer. Seul ce qui a
//! été livré est partagé : le serveur l'écrit dans l'état (`EtatBase::commandes_livrees`) et ajoute après
//! l'action ce qu'elle a livré (`EtatBase::livraisons`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::Donnees;
use crate::etat::EtatBase;
use crate::saisons::{PRINTEMPS_0, SEMAINE_S};

/// Les règles des commandes (`donnees/metropole.toml`, D289).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesCommandes {
    /// L'heure (UTC) de la publication, le lundi.
    #[ts(type = "number")]
    pub publication_h: i64,
    /// Commandes par Métropole et par semaine.
    pub par_metropole: usize,
    /// Les minerais de volume, puis les rares (au moins un rare par Métropole).
    pub volume: Vec<String>,
    pub rares: Vec<String>,
    /// La quantité : `bases` bases × `heures` h × une ligne de `ligne_kg_h` sur la roche la plus riche.
    pub bases: f64,
    pub heures: f64,
    pub ligne_kg_h: f64,
    /// Le prix : ce facteur × le rachat de Sellr.
    pub facteur_volume: f64,
    pub facteur_rare: f64,
    /// Le Canal Radio annonce une commande remplie à ce pourcentage.
    pub annonce_pct: f64,
}

/// Une commande d'une Métropole.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CommandeVille {
    /// `semaine-ville-rang`, le même pour tout le monde.
    pub id: String,
    pub ville: String,
    pub objet: String,
    pub rare: bool,
    pub quantite_kg: f64,
    /// Ce que la Métropole paie le kilo (TX, avant la taxe de la vente).
    pub prix_tx_kg: f64,
    #[ts(type = "number")]
    pub debut: i64,
    #[ts(type = "number")]
    pub fin: i64,
}

/// Ce qu'une action a livré : le serveur l'ajoute au total de la commande.
#[derive(Debug, Clone, PartialEq)]
pub struct Livraison {
    pub commande: String,
    pub kg: f64,
}

/// Le début de la semaine 0 : le lundi du premier printemps, à l'heure de publication.
fn origine(d: &Donnees) -> i64 {
    PRINTEMPS_0 + d.metropole.commandes.publication_h * 3600
}

/// La semaine des commandes à l'heure `t` (négative avant la première).
pub fn semaine(d: &Donnees, t: i64) -> i64 {
    (t - origine(d)).div_euclid(SEMAINE_S)
}

/// Un nombre au hasard, toujours le même pour la même graine (splitmix64).
fn hasard(graine: u64) -> u64 {
    let mut x = graine.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

fn graine(planete: &str, semaine: i64, essai: u64) -> u64 {
    let mut x = (semaine as u64).wrapping_mul(0x0100_0000_01b3) ^ (essai << 40);
    for octet in planete.bytes() {
        x = hasard(x ^ u64::from(octet));
    }
    x
}

/// Mélange `liste` avec la graine (Fisher-Yates).
fn melanger(liste: &mut [String], mut x: u64) {
    for i in (1..liste.len()).rev() {
        x = hasard(x);
        let j = (x % (i as u64 + 1)) as usize;
        liste.swap(i, j);
    }
}

/// Les minerais de chaque Métropole d'une planète pour une semaine, sachant ceux de la semaine d'avant.
fn choisir(d: &Donnees, planete: &str, semaine: i64, avant: &[Vec<String>]) -> Vec<Vec<String>> {
    let r = &d.metropole.commandes;
    let n = r.par_metropole;
    let villes = avant.len();
    for essai in 0..200u64 {
        let mut x = graine(planete, semaine, essai);
        let mut pris: Vec<String> = Vec::new();
        let mut choix = Vec::new();
        for precedents in avant {
            let libre = |m: &String, pris: &[String]| {
                !pris.contains(m) && (essai >= 150 || !precedents.contains(m))
            };
            let mut rares: Vec<String> = r
                .rares
                .iter()
                .filter(|m| libre(m, &pris))
                .cloned()
                .collect();
            x = hasard(x);
            melanger(&mut rares, x);
            let Some(rare) = rares.first().cloned() else {
                break;
            };
            pris.push(rare.clone());
            let mut autres: Vec<String> = r
                .volume
                .iter()
                .chain(&r.rares)
                .filter(|m| libre(m, &pris))
                .cloned()
                .collect();
            x = hasard(x);
            melanger(&mut autres, x);
            if autres.len() + 1 < n {
                break;
            }
            let mut ici = vec![rare];
            ici.extend(autres.into_iter().take(n - 1));
            pris.extend(ici[1..].iter().cloned());
            choix.push(ici);
        }
        if choix.len() == villes {
            return choix;
        }
    }
    vec![Vec::new(); villes]
}

/// La quantité d'une commande : arrondie à deux chiffres (2 500 kg, 720 kg, 110 kg).
fn quantite(d: &Donnees, objet: &str) -> f64 {
    let r = &d.metropole.commandes;
    let part = d
        .roches
        .roches
        .iter()
        .flat_map(|roche| &roche.sorties)
        .filter(|s| s.objet == objet)
        .map(|s| s.part)
        .fold(0.0, f64::max);
    let brut = r.bases * r.heures * r.ligne_kg_h * part;
    if brut <= 0.0 {
        return 0.0;
    }
    let pas = 10f64.powf(brut.log10().floor() - 1.0);
    (brut / pas).round() * pas
}

/// Les commandes d'une planète pour la semaine `semaine` (aucune avant la première), Métropole par
/// Métropole. On repart de la semaine 0 pour respecter « jamais deux semaines de suite ».
pub fn de_la_semaine(d: &Donnees, planete: &str, semaine: i64) -> Vec<CommandeVille> {
    let Some(p) = d.metropole.planetes.iter().find(|p| p.id == planete) else {
        return Vec::new();
    };
    if semaine < 0 {
        return Vec::new();
    }
    let r = &d.metropole.commandes;
    let mut avant = vec![Vec::new(); p.villes.len()];
    for s in 0..=semaine {
        avant = choisir(d, planete, s, &avant);
    }
    let debut = origine(d) + semaine * SEMAINE_S;
    let mut commandes = Vec::new();
    for (ville, minerais) in p.villes.iter().zip(&avant) {
        for (rang, objet) in minerais.iter().enumerate() {
            let rare = r.rares.contains(objet);
            let facteur = if rare {
                r.facteur_rare
            } else {
                r.facteur_volume
            };
            let sellr = d.rachat(objet, "sellr").unwrap_or(0.0);
            commandes.push(CommandeVille {
                id: format!("{semaine}-{ville}-{rang}"),
                ville: ville.clone(),
                objet: objet.clone(),
                rare,
                quantite_kg: quantite(d, objet),
                prix_tx_kg: (sellr * facteur * 100.0).round() / 100.0,
                debut,
                fin: debut + SEMAINE_S,
            });
        }
    }
    commandes
}

/// Les commandes en cours d'une Métropole à l'heure `t`.
pub fn de_la_ville(d: &Donnees, ville: &str, t: i64) -> Vec<CommandeVille> {
    let Some(planete) = d.planete_de_ville(ville) else {
        return Vec::new();
    };
    de_la_semaine(d, &planete.id, semaine(d, t))
        .into_iter()
        .filter(|c| c.ville == ville)
        .collect()
}

/// Ce qui a déjà été livré à une commande, d'après ce que le serveur a écrit.
pub fn livre(livrees: &BTreeMap<String, f64>, commande: &str) -> f64 {
    livrees.get(commande).copied().unwrap_or(0.0)
}

/// Les annonces du Canal Radio (D289) : la publication du lundi, et chaque commande de la planète de la
/// base remplie à 80 % (une fois).
pub fn annoncer(d: &Donnees, etat: &mut EtatBase, depuis: i64, maintenant: i64) {
    let s = semaine(d, maintenant);
    if s >= 0 && semaine(d, depuis) < s {
        let debut = origine(d) + s * SEMAINE_S;
        crate::journal::noter(
            etat,
            debut,
            crate::journal::Evenement::CommandesPubliees { semaine: s },
        );
    }
    let Some(planete) = d.planete_de_ville(&etat.metropole).map(|p| p.id.clone()) else {
        return;
    };
    let seuil = d.metropole.commandes.annonce_pct / 100.0;
    let commandes = de_la_semaine(d, &planete, s);
    etat.commandes_annoncees
        .retain(|id| commandes.iter().any(|c| &c.id == id));
    for c in commandes {
        let fait = livre(&etat.commandes_livrees, &c.id);
        if c.quantite_kg > 0.0
            && fait >= c.quantite_kg * seuil
            && !etat.commandes_annoncees.contains(&c.id)
        {
            etat.commandes_annoncees.push(c.id.clone());
            crate::journal::noter(
                etat,
                maintenant,
                crate::journal::Evenement::CommandeRemplie {
                    ville: c.ville,
                    objet: c.objet,
                    pct: (fait / c.quantite_kg * 100.0).min(100.0),
                },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    /// D289 : 3 commandes par Métropole, au moins un rare, pas deux fois le même minerai sur la planète
    /// la même semaine, ni deux semaines de suite dans une Métropole ; jamais le charbon.
    #[test]
    fn les_commandes_respectent_leurs_regles() {
        let d = donnees();
        let r = &d.metropole.commandes;
        assert!(!r.volume.contains(&"charbon".to_string()));
        assert_eq!(r.volume.len() + r.rares.len(), 11);
        for planete in ["teide", "aliare", "celean"] {
            let mut avant: Vec<CommandeVille> = Vec::new();
            for s in 0..40 {
                let semaine = de_la_semaine(d, planete, s);
                assert_eq!(semaine.len(), 9, "{planete} semaine {s}");
                let mut minerais: Vec<&str> = semaine.iter().map(|c| c.objet.as_str()).collect();
                minerais.sort_unstable();
                minerais.dedup();
                assert_eq!(minerais.len(), 9, "{planete} semaine {s}");
                for ville in semaine.iter().map(|c| &c.ville) {
                    let ici: Vec<_> = semaine.iter().filter(|c| &c.ville == ville).collect();
                    assert_eq!(ici.len(), 3);
                    assert!(ici.iter().any(|c| c.rare));
                    for c in &ici {
                        assert!(
                            !avant
                                .iter()
                                .any(|a| &a.ville == ville && a.objet == c.objet),
                            "{planete} semaine {s} : {} deux fois de suite à {ville}",
                            c.objet
                        );
                        assert!(c.quantite_kg > 0.0 && c.prix_tx_kg > 0.0, "{}", c.objet);
                    }
                }
                avant = semaine;
            }
        }
    }

    /// Les quantités et les prix de GISEMENTS §11 : arrondis à deux chiffres, × 2 ou × 3 Sellr.
    #[test]
    fn quantites_et_prix() {
        let d = donnees();
        assert_eq!(quantite(d, "argent"), 720.0);
        assert!(quantite(d, "charbon") > 0.0);
        for objet in ["titane", "diamants", "ferrite"] {
            let q = quantite(d, objet);
            let chiffres = q / 10f64.powf(q.log10().floor() - 1.0);
            assert!((chiffres - chiffres.round()).abs() < 1e-9, "{objet} {q}");
        }
        let liste = de_la_semaine(d, "teide", 3);
        for c in &liste {
            let sellr = d.rachat(&c.objet, "sellr").unwrap();
            let facteur = if c.rare { 3.0 } else { 2.0 };
            assert!(
                (c.prix_tx_kg - sellr * facteur).abs() < 0.006,
                "{}",
                c.objet
            );
            assert_eq!(c.fin - c.debut, SEMAINE_S);
        }
        assert!(de_la_semaine(d, "teide", -1).is_empty());
        // Publiées le lundi à l'heure dite, et valables jusqu'au lundi suivant.
        let debut = liste[0].debut;
        assert_eq!(semaine(d, debut), 3);
        assert_eq!(semaine(d, debut - 1), 2);
        assert_eq!(de_la_ville(d, "port_selene", debut).len(), 3);
    }
}
