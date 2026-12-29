//! Le camp de marché noir (D638, concept de Preda) : un camp temporaire s'installe quelque part
//! sur la carte, le même pour tous les colons de la planète. On ne le voit qu'en passant près de lui
//! avec une flotte ; on n'y commerce qu'avec une flotte arrêtée dessus. Il vend des équipements que
//! le régime interdit et fait de bonnes affaires. Le découvrir est une quête secondaire : on peut
//! garder le secret pour en profiter, ou le dénoncer à la Capitale contre une prime. La Capitale
//! envoie alors une flotte, visible de tous : qui est encore au camp à son arrivée paie l'amende.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::{Donnees, Point};
use crate::etat::EtatBase;
use crate::flottes::tirage;
use crate::marees::Terrain;
use crate::trajets;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FichierMarcheNoir {
    pub regles: ReglesMarcheNoir,
    #[serde(rename = "article")]
    pub articles: Vec<ArticleCamp>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesMarcheNoir {
    /// D918 : la chance qu'un camp s'installe pendant un temps de marée (il part au changement de marée).
    pub chance_pct: f64,
    /// On le découvre en passant à moins de cette distance (90 unités = 1 km).
    pub rayon_u: f64,
    /// Ce que la Capitale paie pour le dénoncer.
    #[ts(type = "number")]
    pub prime_tx: i64,
    /// Ce que paie une flotte encore au camp quand les forces de l'ordre arrivent.
    #[ts(type = "number")]
    pub amende_tx: i64,
    /// Le temps que met la flotte de la Capitale pour arriver au camp.
    #[ts(type = "number")]
    pub raid_s: i64,
    /// Jamais plus près d'une Métropole ou de la Capitale (D656).
    pub loin_villes_u: f64,
    /// Si possible pas plus près d'un Superviseur (D656).
    pub loin_superviseurs_u: f64,
    /// Ce que coûte l'effacement du casier (D656).
    #[ts(type = "number")]
    pub effacer_casier_tx: i64,
}

/// Ce que vend le camp, sans taxe : `prohibe` = interdit par le régime.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ArticleCamp {
    pub objet: String,
    pub prix_tx: f64,
    #[serde(default)]
    pub prohibe: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CampNoir {
    pub id: String,
    pub point: Point,
    #[ts(type = "number")]
    pub debut: i64,
    #[ts(type = "number")]
    pub fin: i64,
}

/// La flotte de la Capitale envoyée contre un camp dénoncé (le serveur sait qui l'a dénoncé et quand).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Raid {
    pub camp: String,
    pub point: Point,
    #[ts(type = "number")]
    pub depart: i64,
    #[ts(type = "number")]
    pub arrivee: i64,
}

/// Les camps qui existent à un moment entre `de` et `a` (inclus), du plus ancien au plus récent.
pub fn entre(d: &Donnees, de: i64, a: i64) -> Vec<CampNoir> {
    let r = &d.marche_noir.regles;
    if a < de {
        return Vec::new();
    }
    let Some(&ville) = d.carte.villes.values().next() else {
        return Vec::new();
    };
    let (largeur, hauteur) = trajets::taille();
    let mut liste = Vec::new();
    // D918 : un camp par temps de marée, installé au début de ce temps et parti au changement suivant ;
    // D933 : seulement les temps d'équilibre.
    for periode in crate::marees::numero(de)..=crate::marees::numero(a) {
        // Les tirages ne reprennent pas ceux des anciens camps (une période de 12 h, D638).
        let graine = 1_000_000_000 + periode;
        let tire = |n: usize| tirage(graine, "marche_noir", n) / 100.0;
        if tire(0) * 100.0 >= r.chance_pct {
            continue;
        }
        let (debut, fin) = crate::marees::bornes(periode);
        let maree = crate::marees::maree(debut);
        // D933 (Preda : « seulement à marée équilibrée ») : pas de camp pendant les marées hautes.
        if maree != crate::marees::Maree::Mi {
            continue;
        }
        // Sur une terre où l'on va depuis les Métropoles, pendant sa marée et sur ses deux saisons.
        let saisons = [
            crate::saisons::saison(debut),
            crate::saisons::saison(fin - 1),
        ];
        let terre = |p: Point| {
            saisons.iter().all(|&saison| {
                trajets::relies(
                    ville,
                    p,
                    Terrain {
                        planete: d.rang_planete(),
                        saison,
                        maree,
                        barrages: 0,
                    },
                )
            })
        };
        // Jamais près d'une ville ; loin des Superviseurs si l'on peut (D656).
        let loin = |p: Point, lieux: &[Point], ecart: f64| {
            lieux.iter().all(|&l| trajets::distance(p, l) >= ecart)
        };
        let villes: Vec<Point> = d
            .carte
            .villes
            .values()
            .copied()
            .chain([d.carte.capitale])
            .collect();
        let candidats: Vec<Point> = (0..48)
            .map(|e| [tire(2 + 2 * e) * largeur, tire(3 + 2 * e) * hauteur])
            .filter(|&p| loin(p, &villes, r.loin_villes_u))
            .collect();
        let cache = |p: &Point| loin(*p, &d.carte.superviseurs, r.loin_superviseurs_u);
        let Some(point) = candidats
            .iter()
            .copied()
            .find(|p| cache(p) && terre(*p))
            .or_else(|| candidats.iter().copied().find(|&p| terre(p)))
        else {
            continue;
        };
        liste.push(CampNoir {
            id: format!("camp-m{periode}"),
            point,
            debut,
            fin,
        });
    }
    liste
}

/// Les camps installés à l'instant `t`.
pub fn actifs(d: &Donnees, t: i64) -> Vec<CampNoir> {
    entre(d, t, t)
}

/// Un camp encore là à l'instant `t`.
pub fn camp(d: &Donnees, id: &str, t: i64) -> Option<CampNoir> {
    actifs(d, t).into_iter().find(|c| c.id == id)
}

/// Les camps que ce colon connaît et qui sont encore là.
pub fn connus(d: &Donnees, etat: &EtatBase, t: i64) -> Vec<CampNoir> {
    actifs(d, t)
        .into_iter()
        .filter(|c| etat.camps_connus.contains(&c.id))
        .collect()
}

/// Les flottes passées près d'un camp depuis le dernier calcul le découvrent (D638) : le Canal Radio
/// le note. Une flotte arrêtée tout près d'un camp qui s'installe le découvre aussi.
pub fn reperer(d: &Donnees, etat: &mut EtatBase, depuis: i64, maintenant: i64) {
    let rayon = d.marche_noir.regles.rayon_u;
    for c in entre(d, depuis, maintenant) {
        if etat.camps_connus.contains(&c.id) {
            continue;
        }
        let mut vu: Option<(i64, usize)> = None;
        for (rang, f) in etat.flottes.iter().enumerate() {
            if f.vaisseaux.is_empty() || f.saut.is_some() {
                continue;
            }
            let quand = match &f.trajet {
                Some(t) => {
                    // Le long du chemin parcouru, tant que le camp était là.
                    let longueur = trajets::longueur(&t.points);
                    let fait = t.parcouru(maintenant as f64).min(longueur);
                    let pas = (fait / 20.0).ceil().max(1.0) as u32;
                    (0..=pas).find_map(|i| {
                        let le_long = fait * f64::from(i) / f64::from(pas);
                        let instant = t.instant_a(le_long).ceil() as i64;
                        let dedans = instant >= c.debut && instant < c.fin && instant >= depuis;
                        (dedans
                            && trajets::distance(trajets::point_a(&t.points, le_long), c.point)
                                <= rayon)
                            .then_some(instant)
                    })
                }
                None => (trajets::distance(f.position, c.point) <= rayon)
                    .then_some(c.debut.max(depuis).min(c.fin - 1)),
            };
            if let Some(q) = quand.filter(|&q| q <= maintenant) {
                if vu.is_none_or(|(avant, _)| q < avant) {
                    vu = Some((q, rang));
                }
            }
        }
        if let Some((instant, flotte)) = vu {
            etat.camps_connus.push(c.id.clone());
            let note = crate::journal::Evenement::CampDecouvert {
                flotte,
                point: c.point,
            };
            crate::journal::noter(etat, instant, note);
            crate::capitale::accorder(d, etat, "fouineur", instant);
        }
    }
    // On n'en garde que les derniers.
    let trop = etat.camps_connus.len().saturating_sub(20);
    etat.camps_connus.drain(..trop);
}

/// Acheter au camp (D638) : la flotte doit y être arrêtée ; pas de taxe.
pub fn acheter(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: usize,
    camp: &str,
    objet: &str,
    quantite: f64,
    maintenant: i64,
) -> Result<(), Refus> {
    let c = self::camp(d, camp, maintenant).ok_or(Refus::InteretPerdu)?;
    if !etat.camps_connus.iter().any(|id| id == camp) {
        return Err(Refus::InteretPerdu);
    }
    let article = d
        .marche_noir
        .articles
        .iter()
        .find(|a| a.objet == objet)
        .ok_or(Refus::PasEnVente)?;
    let fiche = d.objet(objet).ok_or(Refus::PasEnVente)?;
    if !(quantite.is_finite() && quantite > 0.0 && quantite <= 1e9)
        || (!fiche.vrac && quantite.fract() != 0.0)
    {
        return Err(Refus::QuantiteInvalide);
    }
    let cout = (quantite * article.prix_tx).ceil() as i64;
    if etat.tx < cout {
        return Err(Refus::TxInsuffisants);
    }
    let choisie = crate::actions::flotte_sur_place(d, etat, flotte, c.point)?;
    let poids = quantite * fiche.poids_kg;
    if !choisie.a_la_place(d, objet, poids) {
        return Err(if fiche.liquide {
            Refus::ReservoirPlein
        } else {
            Refus::SoutePleine
        });
    }
    *choisie.soute.entry(objet.to_string()).or_insert(0.0) += quantite;
    etat.tx -= cout;
    crate::capitale::accorder(d, etat, "flibustier", maintenant);
    Ok(())
}

/// Dénoncer un camp à la Capitale (D638) : la prime tombe tout de suite. Le serveur refuse si un
/// autre colon l'a déjà dénoncé, et envoie la flotte de la Capitale.
pub fn denoncer(
    d: &Donnees,
    etat: &mut EtatBase,
    camp: &str,
    maintenant: i64,
) -> Result<(), Refus> {
    self::camp(d, camp, maintenant).ok_or(Refus::InteretPerdu)?;
    if !etat.camps_connus.iter().any(|id| id == camp) {
        return Err(Refus::InteretPerdu);
    }
    if etat.camps_denonces.iter().any(|id| id == camp) {
        return Err(Refus::CampDenonce);
    }
    let prime_tx = d.marche_noir.regles.prime_tx;
    etat.camps_denonces.push(camp.to_string());
    let trop = etat.camps_denonces.len().saturating_sub(20);
    etat.camps_denonces.drain(..trop);
    crate::tresor::devoir(etat, "prime_point", prime_tx);
    let note = crate::journal::Evenement::CampDenonce { prime_tx };
    crate::journal::noter(etat, maintenant, note);
    crate::capitale::accorder(d, etat, "balance", maintenant);
    Ok(())
}

/// La Capitale mobilise ses flottes contre un camp dénoncé (D656) : le Canal Radio de chaque colon
/// de la planète le dit à demi-mot, une fois par raid. Rend vrai si l'état a changé.
pub fn mobiliser(etat: &mut EtatBase, raid: &Raid) -> bool {
    if etat.camps_mobilises.contains(&raid.camp) {
        return false;
    }
    etat.camps_mobilises.push(raid.camp.clone());
    let trop = etat.camps_mobilises.len().saturating_sub(20);
    etat.camps_mobilises.drain(..trop);
    crate::journal::noter(etat, raid.depart, crate::journal::Evenement::Mobilisation);
    true
}

/// Les forces de l'ordre arrivent au camp (D638, D656) : elles attaquent toutes les flottes encore
/// là, qui tombent à 0 % et perdent leur cargaison (sauf ce qui ne se perd jamais), et chacune paie
/// l'amende (une fois par camp). Rend vrai si l'état a changé.
pub fn subir(d: &Donnees, etat: &mut EtatBase, raid: &Raid) -> bool {
    if etat.camps_amendes.contains(&raid.camp) {
        return false;
    }
    let portee = d.flottes.regles.portee_u;
    let base = etat.position(d);
    let mut prises = 0_i64;
    for f in &mut etat.flottes {
        let la = !f.vaisseaux.is_empty()
            && f.saut.is_none()
            && trajets::distance(f.position_a(raid.arrivee), raid.point) <= portee;
        if la {
            f.tomber(d, base);
            prises += 1;
        }
    }
    etat.camps_amendes.push(raid.camp.clone());
    let trop = etat.camps_amendes.len().saturating_sub(20);
    etat.camps_amendes.drain(..trop);
    if prises > 0 {
        let amende_tx = (d.marche_noir.regles.amende_tx * prises).min(etat.tx.max(0));
        etat.tx -= amende_tx;
        crate::transactions::relever(etat, raid.arrivee, "amende", None);
        crate::tresor::percevoir(etat, amende_tx);
        let note = crate::journal::Evenement::Amende {
            amende_tx,
            flottes: prises as u32,
        };
        crate::journal::noter(etat, raid.arrivee, note);
        crate::capitale::inscrire(etat, "camp", amende_tx, raid.arrivee);
        crate::capitale::accorder(d, etat, "main_dans_le_sac", raid.arrivee);
    }
    true
}

/// Effacer son casier (D656) : un service du marché noir, très cher, pour une flotte arrêtée au camp.
pub fn effacer_casier(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: usize,
    camp: &str,
    maintenant: i64,
) -> Result<i64, Refus> {
    let c = self::camp(d, camp, maintenant).ok_or(Refus::InteretPerdu)?;
    if !etat.camps_connus.iter().any(|id| id == camp) {
        return Err(Refus::InteretPerdu);
    }
    if etat.casier.is_empty() {
        return Err(Refus::CasierVierge);
    }
    let prix = d.marche_noir.regles.effacer_casier_tx;
    if etat.tx < prix {
        return Err(Refus::TxInsuffisants);
    }
    crate::actions::flotte_sur_place(d, etat, flotte, c.point)?;
    etat.tx -= prix;
    etat.casier.clear();
    let note = crate::journal::Evenement::CasierEfface { tx: prix };
    crate::journal::noter(etat, maintenant, note);
    Ok(prix)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{jouer, Action};
    use crate::donnees::donnees;

    /// Une base sortie de la prise en main, et un camp installé.
    fn avec_un_camp() -> (EtatBase, CampNoir) {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        let mut flotte = crate::flottes::Flotte::vide(etat.position(d));
        // D1129 : à sec, une flotte ne part pas.
        flotte.soute.insert("carburant".into(), 200.0);
        flotte
            .vaisseaux
            .push(crate::flottes::Vaisseau::d_usine(d, "buggy"));
        etat.flottes.push(flotte);
        etat.tx = 10_000;
        let camp = (0..2000)
            .find_map(|k| actifs(d, 1_800_000_000 + k * 3600).into_iter().next())
            .expect("un camp finit par s'installer");
        (etat, camp)
    }

    #[test]
    fn le_camp_est_le_meme_pour_tous_et_temporaire() {
        let d = donnees();
        let (_, c) = avec_un_camp();
        assert_eq!(actifs(d, c.debut), actifs(d, c.debut));
        // D918 : il reste le temps de sa marée.
        assert_eq!(crate::marees::debut_maree(c.debut), c.debut);
        assert_eq!(crate::marees::fin_maree(c.debut), c.fin);
        assert!(actifs(d, c.fin).iter().all(|a| a.id != c.id));
        assert!(actifs(d, c.debut - 1).iter().all(|a| a.id != c.id));
    }

    #[test]
    fn on_le_decouvre_en_passant_pres_puis_on_y_commerce() {
        let d = donnees();
        let (mut etat, c) = avec_un_camp();
        etat.calcule_le = c.debut;
        // Une flotte loin du camp ne voit rien.
        etat.flottes[0].position = [c.point[0] + 2000.0, c.point[1]];
        reperer(d, &mut etat, c.debut, c.debut + 10);
        assert!(etat.camps_connus.is_empty());
        let achat =
            |etat: &mut EtatBase| acheter(d, etat, 0, &c.id, "carburant", 10.0, c.debut + 20);
        assert_eq!(achat(&mut etat), Err(Refus::InteretPerdu));
        // Arrêtée dessus, elle le découvre et y achète, sans taxe.
        etat.flottes[0].position = c.point;
        reperer(d, &mut etat, c.debut, c.debut + 10);
        assert_eq!(etat.camps_connus, vec![c.id.clone()]);
        let avant = etat.tx;
        achat(&mut etat).unwrap();
        let prix = d
            .marche_noir
            .articles
            .iter()
            .find(|a| a.objet == "carburant")
            .unwrap()
            .prix_tx;
        assert_eq!(avant - etat.tx, (10.0 * prix).ceil() as i64);
        assert_eq!(etat.flottes[0].soute.get("carburant"), Some(&210.0));
        // Ailleurs, plus d'achat possible.
        etat.flottes[0].position = [c.point[0] + 2000.0, c.point[1]];
        assert_eq!(achat(&mut etat), Err(Refus::PasSurPlace));
    }

    #[test]
    fn une_flotte_en_route_le_decouvre_au_passage() {
        let d = donnees();
        let (mut etat, c) = avec_un_camp();
        let t0 = c.debut + 60;
        etat.calcule_le = t0;
        // D966 : le Buggy roule (il ne vole plus) : un passage tout en terre, qui frôle le camp.
        let terrain = etat.terrain(d, t0);
        let en_terre = |a: [f64; 2], b: [f64; 2]| {
            (0..=100).all(|k| {
                let t = f64::from(k) / 100.0;
                crate::trajets::praticable(
                    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t],
                    terrain,
                )
            })
        };
        let (depart, but) = [400.0, 300.0, 200.0, 120.0, 80.0, 50.0]
            .iter()
            .flat_map(|&k| {
                [
                    (-30.0, false),
                    (0.0, false),
                    (30.0, false),
                    (-30.0, true),
                    (0.0, true),
                    (30.0, true),
                ]
                .map(|(e, vertical)| {
                    if vertical {
                        (
                            [c.point[0] + e, c.point[1] - k],
                            [c.point[0] + e, c.point[1] + k],
                        )
                    } else {
                        (
                            [c.point[0] - k, c.point[1] + e],
                            [c.point[0] + k, c.point[1] + e],
                        )
                    }
                })
            })
            .find(|&(a, b)| en_terre(a, b))
            .expect("un passage en terre près du camp");
        etat.flottes[0].position = depart;
        let action = Action::Deplacer {
            flotte: 0,
            x: but[0],
            y: but[1],
        };
        jouer(&mut etat, &action, t0).unwrap();
        let arrivee = etat.flottes[0].trajet.as_ref().unwrap().arrivee;
        crate::temps::avancer_avec(d, &mut etat, arrivee.min(c.fin - 1));
        assert!(etat.camps_connus.contains(&c.id));
        assert!(etat
            .journal
            .iter()
            .any(|m| matches!(m.quoi, crate::journal::Evenement::CampDecouvert { .. })));
    }

    #[test]
    fn le_camp_est_loin_des_villes_et_la_mobilisation_dite_une_fois() {
        let d = donnees();
        let r = &d.marche_noir.regles;
        let camps = entre(
            d,
            1_800_000_000,
            1_800_000_000 + 50 * crate::marees::CYCLE_S,
        );
        assert!(camps.len() > 50);
        // D918 : un camp par temps d'équilibre (D933), chacun ailleurs que le précédent.
        assert!(camps.len() >= 95, "{}", camps.len());
        assert!(camps
            .iter()
            .all(|c| crate::marees::maree(c.debut) == crate::marees::Maree::Mi));
        assert!(camps.windows(2).all(|p| p[0].point != p[1].point));
        let villes: Vec<Point> = d
            .carte
            .villes
            .values()
            .copied()
            .chain([d.carte.capitale])
            .collect();
        for c in &camps {
            assert!(villes
                .iter()
                .all(|&v| trajets::distance(c.point, v) >= r.loin_villes_u));
        }
        let caches = camps
            .iter()
            .filter(|c| {
                d.carte
                    .superviseurs
                    .iter()
                    .all(|&s| trajets::distance(c.point, s) >= r.loin_superviseurs_u)
            })
            .count();
        assert!(
            caches * 10 >= camps.len() * 9,
            "{caches} sur {}",
            camps.len()
        );
        let (mut etat, c) = avec_un_camp();
        let raid = Raid {
            camp: c.id.clone(),
            point: c.point,
            depart: c.debut + 5,
            arrivee: c.debut + 5 + r.raid_s,
        };
        assert!(mobiliser(&mut etat, &raid));
        assert!(!mobiliser(&mut etat, &raid));
        let fois = etat
            .journal
            .iter()
            .filter(|m| m.quoi == crate::journal::Evenement::Mobilisation)
            .count();
        assert_eq!(fois, 1);
    }

    #[test]
    fn denoncer_paie_une_fois_et_l_amende_tombe_sur_qui_reste() {
        let d = donnees();
        let (mut etat, c) = avec_un_camp();
        etat.flottes[0].position = c.point;
        reperer(d, &mut etat, c.debut, c.debut + 10);
        let avant = etat.tx;
        denoncer(d, &mut etat, &c.id, c.debut + 20).unwrap();
        crate::tresor::tout_regler(&mut etat);
        assert_eq!(etat.tx - avant, d.marche_noir.regles.prime_tx);
        assert_eq!(
            denoncer(d, &mut etat, &c.id, c.debut + 30),
            Err(Refus::CampDenonce)
        );
        let raid = Raid {
            camp: c.id.clone(),
            point: c.point,
            depart: c.debut + 20,
            arrivee: c.debut + 20 + d.marche_noir.regles.raid_s,
        };
        let avant = etat.tx;
        etat.flottes[0].soute.insert("aliarium".into(), 50.0);
        etat.flottes[0].soute.insert("humain".into(), 1.0);
        assert!(subir(d, &mut etat, &raid));
        assert_eq!(avant - etat.tx, d.marche_noir.regles.amende_tx);
        // La flotte est tombée à 0 % et rentrée à la base ; elle garde l'humain, pas l'aliarium (D656).
        let f = &etat.flottes[0];
        assert!(f.vaisseaux.iter().all(|v| v.degats_pct == 100.0));
        assert_eq!(f.position, etat.position(d));
        assert_eq!(f.soute.get("humain"), Some(&1.0));
        assert!(!f.soute.contains_key("aliarium"));
        // Une seule fois.
        assert!(!subir(d, &mut etat, &raid));
        assert_eq!(avant - etat.tx, d.marche_noir.regles.amende_tx);
    }
}
