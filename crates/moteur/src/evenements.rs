//! Les événements publics de la planète (D636) : un cargo qui s'écrase, un convoi que l'Essaim a
//! attaqué, une pluie de météorites. Comme les dangers (D615), ils naissent tout seuls, période par
//! période, les mêmes pour tous les colons d'une planète ; le Canal Radio les annonce avec leurs
//! coordonnées. Leur butin se ramasse : le premier colon qui arrête une flotte dessus l'emporte (le
//! serveur retient ce qui est pris). Une pluie de météorites éparpille son butin, du minerai raffiné,
//! sur une grande zone.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::{Donnees, Point};
use crate::flottes::tirage;
use crate::marees::Terrain;
use crate::trajets;

/// `donnees/evenements.toml`.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FichierEvenements {
    pub regles: ReglesEvenements,
    #[serde(rename = "sorte")]
    pub sortes: Vec<SorteEvenement>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesEvenements {
    /// Chaque sorte a sa chance une fois par période (secondes).
    #[ts(type = "number")]
    pub periode_s: i64,
    /// Ce que la Métropole paie par survivant ramené d'un appel de détresse.
    #[ts(type = "number")]
    pub prime_survivant_tx: i64,
}

/// Une sorte d'événement et son butin.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct SorteEvenement {
    pub id: String,
    pub chance_pct: f64,
    /// Combien de temps le butin reste là.
    #[ts(type = "number")]
    pub duree_s: i64,
    /// En combien de morceaux le butin est éparpillé, et sur quel rayon autour du point d'impact.
    #[serde(default = "un")]
    pub morceaux: u32,
    #[serde(default)]
    pub rayon_u: f64,
    /// Le butin de chaque morceau.
    #[serde(default)]
    pub contenu: BTreeMap<String, f64>,
    /// Ou bien : un seul de ces objets par morceau, tiré au sort, en `quantite` kg.
    #[serde(default)]
    pub au_choix: Vec<String>,
    #[serde(default)]
    pub quantite: f64,
    /// Il faut une flotte armée (un nid de l'Essaim).
    #[serde(default)]
    pub arme: bool,
    /// Ce que la Métropole paie à qui s'en charge.
    #[serde(default)]
    #[ts(type = "number")]
    pub prime_tx: i64,
    /// Un nid qui éclot (D639) : les bases à moins de `eclosion_rayon_u` voient la vague de
    /// l'Essaim arriver `eclosion_delai_s` après l'éclosion, au plus tard.
    #[serde(default)]
    pub eclosion_rayon_u: f64,
    #[serde(default)]
    #[ts(type = "number")]
    pub eclosion_delai_s: i64,
}

fn un() -> u32 {
    1
}

/// Un morceau de butin sur la carte.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Butin {
    /// « crash-6123-0 » : la sorte, la période, le morceau.
    pub id: String,
    pub sorte: String,
    pub point: Point,
    /// Le point d'impact (le centre de la zone pour une pluie de météorites).
    pub centre: Point,
    #[ts(type = "number")]
    pub debut: i64,
    #[ts(type = "number")]
    pub fin: i64,
    pub contenu: BTreeMap<String, f64>,
}

/// Les butins présents à l'instant `t` (tous, même ceux déjà pris : le serveur le sait).
pub fn actifs(d: &Donnees, t: i64) -> Vec<Butin> {
    entre(d, t, t)
}

/// Les butins présents à un moment entre `de` et `a` (inclus).
pub fn entre(d: &Donnees, de: i64, a: i64) -> Vec<Butin> {
    let r = &d.evenements.regles;
    if r.periode_s <= 0 {
        return Vec::new();
    }
    let plus_long = d
        .evenements
        .sortes
        .iter()
        .map(|s| s.duree_s)
        .max()
        .unwrap_or(0);
    let k = a.div_euclid(r.periode_s);
    let premiere = de.div_euclid(r.periode_s) - plus_long.div_euclid(r.periode_s) - 1;
    let (largeur, hauteur) = trajets::taille();
    let Some(&ville) = d.carte.villes.values().next() else {
        return Vec::new();
    };
    let mut liste = Vec::new();
    for periode in premiere..=k {
        for (rang, sorte) in d.evenements.sortes.iter().enumerate() {
            let tire = |n: usize| tirage(periode, "evenement", rang * 256 + n) / 100.0;
            if tire(0) * 100.0 >= sorte.chance_pct {
                continue;
            }
            let debut = periode * r.periode_s + (tire(1) * r.periode_s as f64) as i64;
            let fin = debut + sorte.duree_s;
            if a < debut || de >= fin {
                continue;
            }
            // Là où un véhicule au sol peut aller depuis les Métropoles, à marée basse comme à marée
            // haute (D634) : pas sur une île.
            // Le butin peut durer jusqu'à la saison suivante : les deux saisons comptent.
            let saisons = [
                crate::saisons::saison(debut),
                crate::saisons::saison(fin - 1),
            ];
            let terre = |p: Point| {
                saisons.iter().all(|&saison| {
                    [false, true]
                        .iter()
                        .all(|&maree| trajets::relies(ville, p, Terrain { saison, maree }))
                })
            };
            let Some(centre) = (0..8)
                .map(|e| [tire(2 + 2 * e) * largeur, tire(3 + 2 * e) * hauteur])
                .find(|&p| terre(p))
            else {
                continue;
            };
            for morceau in 0..sorte.morceaux {
                let m = 20 + morceau as usize * 12;
                let point = if sorte.morceaux <= 1 {
                    Some(centre)
                } else {
                    (0..4)
                        .map(|e| {
                            let loin = sorte.rayon_u * tire(m + 2 * e).sqrt();
                            let angle = tire(m + 2 * e + 1) * std::f64::consts::TAU;
                            trajets::ramener([
                                centre[0] + loin * angle.cos(),
                                centre[1] + loin * angle.sin(),
                            ])
                        })
                        .find(|&p| terre(p))
                };
                let Some(point) = point else {
                    continue;
                };
                let contenu = if sorte.au_choix.is_empty() {
                    sorte.contenu.clone()
                } else {
                    let i = (tire(m + 9) * sorte.au_choix.len() as f64) as usize;
                    let objet = &sorte.au_choix[i.min(sorte.au_choix.len() - 1)];
                    BTreeMap::from([(objet.clone(), sorte.quantite)])
                };
                liste.push(Butin {
                    id: format!("{}-{periode}-{morceau}", sorte.id),
                    sorte: sorte.id.clone(),
                    point,
                    centre,
                    debut,
                    fin,
                    contenu,
                });
            }
        }
    }
    liste
}

/// Ramasser un butin avec une flotte arrêtée dessus (D636) : son contenu va en soute, et sa prime
/// s'il en a une. Un nid de l'Essaim ne se détruit qu'avec une flotte armée.
pub fn ramasser(
    d: &Donnees,
    etat: &mut crate::etat::EtatBase,
    flotte: usize,
    butin: &Butin,
) -> Result<(), crate::actions::Refus> {
    let sorte = d.evenements.sortes.iter().find(|s| s.id == butin.sorte);
    let armee = etat
        .flottes
        .get(flotte)
        .is_some_and(|f| !crate::combat::combattants(d, f).is_empty());
    if sorte.is_some_and(|s| s.arme) && !armee {
        return Err(crate::actions::Refus::SansArme);
    }
    crate::actions::recuperer_dans(d, etat, flotte, &comme_point(butin))?;
    etat.tx += sorte.map_or(0, |s| s.prime_tx);
    let id = if butin.sorte == "nid" {
        "exterminateur"
    } else {
        "ferrailleur"
    };
    crate::capitale::accorder(d, etat, id, etat.calcule_le);
    Ok(())
}

/// Les nids éclos entre `de` (exclu) et `a` (inclus) : ceux que personne n'a détruits à temps
/// (le serveur le sait), D639.
pub fn eclos(d: &Donnees, de: i64, a: i64) -> Vec<Butin> {
    entre(d, de, a)
        .into_iter()
        .filter(|b| b.sorte == "nid" && b.fin > de && b.fin <= a)
        .collect()
}

/// Un nid a éclos sans être détruit (D639) : le Canal Radio l'annonce ; si la base est assez près, la
/// nuée rejoint la ruche la plus proche et la vague de l'Essaim arrive plus tôt. Une seule fois par
/// nid. Rend vrai si l'état a changé.
pub fn eclore(d: &Donnees, etat: &mut crate::etat::EtatBase, nid: &Butin) -> bool {
    if etat.nids_eclos.contains(&nid.id) || etat.tutoriel < crate::etat::TUTO_LIBRE {
        return false;
    }
    let Some(sorte) = d.evenements.sortes.iter().find(|s| s.id == nid.sorte) else {
        return false;
    };
    etat.nids_eclos.push(nid.id.clone());
    let trop = etat.nids_eclos.len().saturating_sub(20);
    etat.nids_eclos.drain(..trop);
    let menace = trajets::distance(etat.position(d), nid.point) <= sorte.eclosion_rayon_u;
    if menace {
        let arrivee = crate::combat::apres_maree(nid.fin + sorte.eclosion_delai_s);
        match etat.vague.as_mut() {
            Some(v) => v.arrivee = v.arrivee.min(arrivee),
            None => {
                if let Some(ruche) = crate::combat::ruche_proche(d, etat, nid.fin) {
                    etat.vague = Some(crate::combat::Vague { ruche, arrivee });
                }
            }
        }
    }
    let note = crate::journal::Evenement::Eclosion {
        point: nid.point,
        menace,
    };
    crate::journal::noter(etat, nid.fin, note);
    true
}

/// Le butin, vu comme un point d'intérêt : on le récupère de la même façon (D611).
pub fn comme_point(b: &Butin) -> crate::interet::PointInteret {
    crate::interet::PointInteret {
        numero: 0,
        sorte: b.sorte.clone(),
        point: b.point,
        equipier: String::new(),
        expire: b.fin,
        repere: b.debut,
        contenu: b.contenu.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    #[test]
    fn les_evenements_sont_les_memes_pour_tous_et_passent() {
        let d = donnees();
        let t = 1_800_000_000;
        assert_eq!(actifs(d, t), actifs(d, t));
        let mut sortes = std::collections::BTreeSet::new();
        for h in 0..(24 * 7) {
            for b in actifs(d, t + h * 3600) {
                assert!(b.debut <= t + h * 3600 && t + h * 3600 < b.fin);
                // Toujours atteignable par la terre depuis la base de départ.
                let terrain = Terrain::a(t + h * 3600);
                assert!(
                    trajets::chercher(d.carte.base, b.point, &[], 0.0, terrain).is_some(),
                    "{}",
                    b.id
                );
                assert!(!b.contenu.is_empty());
                sortes.insert(b.sorte);
            }
        }
        // Sur une semaine, chaque sorte est venue au moins une fois.
        assert_eq!(sortes.len(), d.evenements.sortes.len(), "{sortes:?}");
    }

    /// Un nid de l'Essaim ne se détruit qu'avec une flotte armée ; la prime est payée.
    #[test]
    fn le_nid_demande_une_flotte_armee() {
        use crate::flottes::{Flotte, Vaisseau};
        let d = donnees();
        let nid = (0..(24 * 30))
            .flat_map(|h| actifs(d, 1_800_000_000 + h * 3600))
            .find(|b| b.sorte == "nid")
            .expect("un nid dans le mois");
        let mut etat = crate::etat::EtatBase::neuve(0);
        let mut flotte = Flotte::vide(nid.point);
        flotte.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        etat.flottes = vec![flotte];
        assert_eq!(
            ramasser(d, &mut etat, 0, &nid),
            Err(crate::actions::Refus::SansArme)
        );
        let v = &mut etat.flottes[0].vaisseaux[0];
        v.equipements.push("veh_combat".into());
        v.contenus.insert(
            "veh_combat".into(),
            [("tourelle_0".to_string(), 2.0)].into(),
        );
        let avant = etat.tx;
        ramasser(d, &mut etat, 0, &nid).unwrap();
        assert_eq!(etat.tx - avant, 200);
        assert_eq!(etat.flottes[0].soute["biomasse"], 60.0);
    }

    /// Une pluie de météorites éparpille plusieurs morceaux de minerai raffiné autour de son centre.
    #[test]
    fn un_nid_qui_eclot_avance_la_vague_des_bases_proches() {
        let d = donnees();
        let nid = (0..2000)
            .find_map(|h| {
                actifs(d, 1_800_000_000 + h * 3600)
                    .into_iter()
                    .find(|b| b.sorte == "nid")
            })
            .expect("un nid finit par venir");
        assert!(eclos(d, nid.fin - 1, nid.fin)
            .iter()
            .any(|b| b.id == nid.id));
        assert!(eclos(d, nid.fin, nid.fin + 10)
            .iter()
            .all(|b| b.id != nid.id));
        let mut etat = crate::etat::EtatBase::neuve(nid.debut);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        let sorte = d.evenements.sortes.iter().find(|s| s.id == "nid").unwrap();
        // Loin : seulement l'annonce.
        etat.vague = None;
        let proche = trajets::distance(etat.position(d), nid.point) <= sorte.eclosion_rayon_u;
        assert!(eclore(d, &mut etat, &nid));
        assert!(!eclore(d, &mut etat, &nid));
        assert_eq!(etat.vague.is_some(), proche);
        if let Some(v) = &etat.vague {
            assert!(v.arrivee <= crate::combat::apres_maree(nid.fin + sorte.eclosion_delai_s));
        }
        assert!(etat
            .journal
            .iter()
            .any(|m| matches!(m.quoi, crate::journal::Evenement::Eclosion { .. })));
    }

    #[test]
    fn la_pluie_de_meteorites_s_eparpille() {
        let d = donnees();
        let pluie = (0..(24 * 30))
            .flat_map(|h| actifs(d, 1_800_000_000 + h * 3600))
            .filter(|b| b.sorte == "meteorites")
            .collect::<Vec<_>>();
        assert!(!pluie.is_empty());
        let sorte = d
            .evenements
            .sortes
            .iter()
            .find(|s| s.id == "meteorites")
            .unwrap();
        for b in &pluie {
            assert!(trajets::distance(b.point, b.centre) <= sorte.rayon_u + 1.0);
            let (objet, _) = b.contenu.iter().next().unwrap();
            assert!(sorte.au_choix.contains(objet));
        }
        let ids: std::collections::BTreeSet<_> = pluie.iter().map(|b| b.id.clone()).collect();
        assert!(ids.len() > 3);
    }
}
