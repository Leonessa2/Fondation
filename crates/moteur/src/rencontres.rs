//! D1420 (Preda, 21/12) : une horde en marche et une flotte qui se croisent.
//! - « Si c'est une horde terrestre et que le joueur passe dans son périmètre avec un véhicule terrestre, il y a des
//!   chances pour que la horde l'attaque ; l'attaque n'a lieu que si la horde est sur le même emplacement que le
//!   véhicule ; s'il est dans son périmètre mais pas sur son trajet, il ne se fera pas attaquer » : la horde au sol qui
//!   passe à moins de `contact_u` d'une flotte au sol l'attaque avec `attaque_pct` % de chances, tirées une seule fois.
//! - Un colon peut aussi couper la route d'une horde (un essaimage, Q-K316, ou une autre) : sa flotte l'attend sur son
//!   chemin, et le combat est certain.
//!
//! Le moteur joue la rencontre à son heure, avec les hordes que le serveur a données à la base ; le serveur reprend
//! ensuite ce qui reste de la horde (`EtatBase::rencontres`) et le dit à toute la planète.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::combat::{self, Camp, Cible, Combat, Hasard, UniteCombat};
use crate::donnees::Donnees;
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::flottes::{Flotte, Trajet};
use crate::hordes::Horde;
use crate::maraudes::{self, Pas, Traque};
use crate::trajets;

/// Un combat contre une horde en marche : qui a commencé, et ce qu'il en reste.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IssueHorde {
    /// Vrai : la horde a attaqué la flotte sur son chemin ; faux : la flotte l'attendait.
    pub elle_attaque: bool,
    pub aneantie: bool,
    /// D1426 : la biomasse ramassée (kg).
    #[serde(default)]
    pub biomasse_kg: f64,
}

/// Ce que le serveur doit savoir d'une rencontre : la horde, l'heure, et ses unités encore debout.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Rencontre {
    #[ts(type = "number")]
    pub horde: i64,
    #[ts(type = "number")]
    pub instant: i64,
    pub restent: Vec<(String, usize)>,
}

/// Une horde et une flotte qui vont se croiser : l'heure, la flotte (son rang) et la horde (son rang dans la base).
/// D2032 : et ce qu'un groupe qui rôde y fait.
type Croisement = (i64, usize, usize, Pas);

/// Où est la flotte, et les heures où elle change de direction, entre `de` et `a`.
fn etapes_flotte(f: &Flotte, de: i64, a: i64) -> Vec<i64> {
    let Some(t) = &f.trajet else {
        return Vec::new();
    };
    t.points
        .iter()
        .map(|p| t.instant_a(p[2]).round() as i64)
        .chain(t.fin())
        .filter(|&x| x > de && x < a)
        .collect()
}

/// De même pour la horde : l'heure où elle passe à chaque coude de son chemin.
fn etapes_horde(h: &Horde, de: i64, a: i64) -> Vec<i64> {
    let total = trajets::longueur(&h.chemin).max(1e-9);
    let duree = (h.arrivee - h.depart) as f64;
    h.chemin
        .iter()
        .map(|p| h.depart + (duree * p[2] / total).round() as i64)
        .filter(|&x| x > de && x < a)
        .collect()
}

/// La première heure de (`de`, `a`] où la flotte et la horde sont à moins de `contact` l'une de l'autre : la plus proche de ce
/// passage, ou celle où elle entre dans ce rayon (`entree`). Entre deux
/// étapes, chacune va tout droit à vitesse constante : le point le plus proche se calcule.
pub(crate) fn contact(
    f: &Flotte,
    h: &Horde,
    (de, a): (i64, i64),
    contact: f64,
    entree: bool,
) -> Option<i64> {
    let mut heures = vec![de, a];
    heures.extend(etapes_flotte(f, de, a));
    heures.extend(etapes_horde(h, de, a));
    heures.sort_unstable();
    heures.dedup();
    let ecart = |t: i64| trajets::ecart(f.position_a(t), h.ou(t));
    if trajets::distance(f.position_a(de), h.ou(de)) <= contact {
        return Some(de);
    }
    heures.windows(2).find_map(|w| {
        let (p, q) = (ecart(w[0]), ecart(w[1]));
        // Le trajet relatif, de p à q ; un saut d'un bord à l'autre de la carte ne compte pas.
        let v = [q[0] - p[0], q[1] - p[1]];
        let long2 = v[0] * v[0] + v[1] * v[1];
        if long2 > 1e6 {
            return (q[0].hypot(q[1]) <= contact).then_some(w[1]);
        }
        let k = if long2 <= 1e-12 {
            0.0
        } else {
            (-(p[0] * v[0] + p[1] * v[1]) / long2).clamp(0.0, 1.0)
        };
        let proche = (p[0] + v[0] * k).hypot(p[1] + v[1] * k);
        if proche > contact {
            return None;
        }
        let duree = (w[1] - w[0]) as f64;
        if !entree || long2 <= 1e-12 {
            return Some(w[0] + (duree * k).round() as i64);
        }
        // Le point le plus proche de la droite, moins la demi-corde : là où elle entre dans le cercle.
        let sommet = -(p[0] * v[0] + p[1] * v[1]) / long2;
        let bas = (p[0] + v[0] * sommet).hypot(p[1] + v[1] * sommet);
        let corde = ((contact * contact - bas * bas).max(0.0) / long2).sqrt();
        Some(w[0] + (duree * (sommet - corde).clamp(0.0, 1.0)).ceil() as i64)
    })
}

/// Vrai si la flotte attend cette horde (elle est partie lui couper la route).
fn attendue(f: &Flotte, h: &Horde) -> bool {
    f.horde == Some(h.id)
}

/// La prochaine rencontre jusqu'à `maintenant`, s'il y en a une.
pub fn prochaine(d: &Donnees, etat: &EtatBase, maintenant: i64) -> Option<Croisement> {
    if etat.tutoriel < TUTO_LIBRE || etat.hordes.is_empty() || maintenant <= etat.calcule_le {
        return None;
    }
    let r = crate::hordes::regles(d);
    let portee = d.flottes.regles.portee_u;
    let base = etat.position(d);
    let mut premiere: Option<Croisement> = None;
    for (n, f) in etat.flottes.iter().enumerate() {
        // À la base, elle se bat avec elle ; en saut ou dans les soutes d'un autre lieu, elle n'est pas sur la carte.
        if f.vaisseaux.is_empty() || f.saut.is_some() || f.est_a(d, base) {
            continue;
        }
        let en_vol = f.survole(d);
        for (k, h) in etat.hordes.iter().enumerate() {
            let voulue = attendue(f, h);
            if !voulue
                && (h.aerienne
                    || en_vol
                    // D2032 : un groupe qui rôde, lui, cherche toujours à attaquer.
                    || (!h.maraude
                        && crate::flottes::tirage(h.depart ^ h.id, "rencontre", n) >= r.attaque_pct))
                || etat.hordes_croisees.contains(&(h.id, n))
                || crate::hordes::total(&h.unites) == 0
                || (voulue && combat::combattants(d, f).is_empty())
            {
                continue;
            }
            let de = etat.calcule_le.max(h.depart);
            let a = maintenant
                .min(h.arrivee)
                .min(premiere.map_or(i64::MAX, |p| p.0));
            if a <= de {
                continue;
            }
            if h.maraude && !voulue {
                if let Some((t, pas)) = maraudes::prochain_pas(d, etat, (n, f), h, (de, a)) {
                    if premiere.is_none_or(|p| t < p.0) {
                        premiere = Some((t, n, k, pas));
                    }
                }
                continue;
            }
            // Elle sort de sa couvée et frappe sa cible : ces combats-là se jouent ailleurs.
            let (Some(debut), Some(fin)) = (h.chemin.first(), h.chemin.last()) else {
                continue;
            };
            let rayon = if voulue { portee } else { r.contact_u };
            let Some(t) = contact(f, h, (de, a), rayon, false) else {
                continue;
            };
            let ici = h.ou(t);
            if !voulue
                && [debut, fin]
                    .iter()
                    .any(|p| trajets::distance(ici, [p[0], p[1]]) <= portee)
            {
                continue;
            }
            if premiere.is_none_or(|p| t < p.0) {
                premiere = Some((t, n, k, Pas::Attrape));
            }
        }
    }
    premiere
}

/// Joue la rencontre à son heure : le combat, les dégâts de la flotte, ce qui reste de la horde.
pub fn jouer(d: &Donnees, etat: &mut EtatBase, (instant, n, k, pas): Croisement) {
    let base = etat.position(d);
    let h = etat.hordes[k].clone();
    etat.traques.retain(|t| {
        etat.hordes.iter().any(|h| h.id == t.horde) && (t.horde, t.flotte) != (h.id, n)
    });
    if pas == Pas::Flaire {
        // D2032 : il l'a sentie et court après elle.
        etat.traques.push(Traque {
            horde: h.id,
            flotte: n,
            depuis: instant,
            point: h.ou(instant),
        });
        return;
    }
    etat.hordes_croisees
        .retain(|(id, _)| etat.hordes.iter().any(|h| h.id == *id));
    etat.hordes_croisees.push((h.id, n));
    if pas == Pas::Renonce {
        return;
    }
    let flotte = &mut etat.flottes[n];
    let elle_attaque = !attendue(flotte, &h);
    // Un groupe qui a couru jusqu'à elle la frappe là où elle est.
    let lieu = if h.maraude {
        flotte.position_a(instant)
    } else {
        h.ou(instant)
    };
    let mut combat = combattre(d, flotte, n, &h, instant);
    combat.lieu = Some(lieu);
    let fin = combat.sante.last().cloned().unwrap_or_default();
    let mut restent: Vec<(String, usize)> = h.unites.iter().map(|(g, _)| (g.clone(), 0)).collect();
    for (u, &s) in combat.unites.iter().zip(&fin) {
        if u.camp == Camp::Defenseur && s > 1e-9 {
            if let Some(r) = restent.iter_mut().find(|(g, _)| *g == u.genre) {
                r.1 += 1;
            }
        }
    }
    restent.retain(|(_, q)| *q > 0);
    let reste = crate::hordes::total(&restent);
    let tuees = crate::hordes::total(&h.unites) - reste;
    combat.horde = Some(IssueHorde {
        elle_attaque,
        aneantie: reste == 0,
        biomasse_kg: 0.0,
    });
    combat::consommer(d, flotte, &combat, Camp::Assaillant);
    for (u, s) in combat.unites.iter().zip(&fin) {
        if let Some(v) = u.vaisseau.and_then(|i| flotte.vaisseaux.get_mut(i)) {
            v.degats_pct = ((1.0 - s) * 100.0).clamp(0.0, 100.0);
        }
    }
    flotte.horde = None;
    let mut biomasse_kg = 0.0;
    if combat.flotte_detruite {
        flotte.tomber(d, base);
    } else {
        // D1426 : la biomasse des unités tuées, dans la place libre de ses stockages.
        let tombee = crate::restes::biomasse_kg(d, &combat, Camp::Defenseur);
        biomasse_kg = crate::restes::en_soute(d, flotte, tombee);
        // D2032 (Preda, 29/12 : « si le joueur est attaqué, sa flotte ne reprend pas la suite de la course ») : elle reste là.
        if elle_attaque && !flotte.en_escorte() {
            flotte.arreter(instant);
        }
    }
    if let Some(issue) = combat.horde.as_mut() {
        issue.biomasse_kg = biomasse_kg;
    }
    if h.vers_moi {
        // La horde qui venait sur la base arrive diminuée, ou n'arrive plus.
        if let Some(v) = etat
            .vague
            .as_mut()
            .filter(|v| v.ruche == h.ruche && v.arrivee == h.arrivee)
        {
            v.unites = restent.clone();
        }
        if reste == 0 {
            etat.vague = None;
        }
    }
    if reste == 0 {
        etat.hordes.remove(k);
    } else {
        etat.hordes[k].unites = restent.clone();
    }
    etat.rencontres.push(Rencontre {
        horde: h.id,
        instant,
        restent,
    });
    crate::journal::noter(
        etat,
        instant,
        crate::journal::Evenement::RencontreHorde {
            flotte: n,
            elle_attaque,
            tuees,
            reste,
            flotte_detruite: combat.flotte_detruite,
            biomasse_kg,
            maraude: h.maraude,
        },
    );
    combat::garder(d, etat, combat, Camp::Assaillant);
}

/// Le combat en rase campagne : la flotte (l'assaillant) contre les unités de la horde.
fn combattre(d: &Donnees, flotte: &Flotte, numero: usize, h: &Horde, instant: i64) -> Combat {
    let mut unites = Vec::new();
    let mut profils = Vec::new();
    let mut sante = Vec::new();
    let mut soute = flotte.reserve();
    // Désarmés, ses véhicules subissent sans tirer.
    for (i, v) in flotte
        .vaisseaux
        .iter()
        .enumerate()
        .filter(|(_, v)| v.degats_pct < 100.0)
    {
        unites.push(UniteCombat {
            camp: Camp::Assaillant,
            genre: "tank".into(),
            vaisseau: Some(i),
            modele: Some(v.modele.clone()),
        });
        profils.push(soute.profil(d, v));
        sante.push(1.0 - v.degats_pct.clamp(0.0, 100.0) / 100.0);
    }
    for (genre, nombre) in &h.unites {
        for _ in 0..*nombre {
            unites.push(UniteCombat {
                camp: Camp::Defenseur,
                genre: genre.clone(),
                vaisseau: None,
                modele: None,
            });
            profils.push(combat::profil_essaim(d, genre));
            sante.push(1.0);
        }
    }
    let regle = Cible {
        genre: "",
        gardes: &[],
        gardes_max: 0,
    };
    let meteo = crate::dangers::meteo(d, h.ou(instant), instant);
    let (sante, salves) = combat::echanger(
        d,
        &unites,
        &profils,
        sante,
        &regle,
        Hasard::nouveau(instant, h.ruche, numero),
        meteo.as_ref(),
    );
    let fin = sante.last().cloned().unwrap_or_default();
    Combat {
        structure: None,
        instant,
        ruche: h.ruche,
        niveau: 0,
        flotte: numero,
        flotte_detruite: !combat::debout(&unites, &fin, Camp::Assaillant),
        unites,
        sante,
        salves,
        ruche_detruite: false,
        lieu: None,
        defense: None,
        raid: None,
        interception: None,
        train: None,
        camp: None,
        horde: None,
        meteo,
        modeles: Vec::new(),
        tranchees: None,
    }
}

/// Les points du chemin de la horde où l'on cherche à l'attendre.
const ESSAIS: i64 = 16;

/// Où et quand la flotte `numero` peut couper la route de cette horde : le premier point de son chemin qu'elle atteint
/// avant elle. Aucun si elle arrive trop tard partout.
pub fn rendez_vous(
    d: &Donnees,
    etat: &EtatBase,
    numero: usize,
    horde: i64,
    maintenant: i64,
) -> Result<Option<(Trajet, i64)>, Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    let h = etat
        .hordes
        .iter()
        .find(|h| h.id == horde && h.arrivee > maintenant)
        .ok_or(Refus::DemandeInvalide)?;
    let flotte = etat
        .flottes
        .get(numero)
        .filter(|f| !f.vaisseaux.is_empty())
        .ok_or(Refus::EmplacementVide)?;
    if flotte.saut.is_some() {
        return Err(Refus::PasSurPlace);
    }
    combat::prete_a_tirer(d, flotte)?;
    flotte.depart_possible(d)?;
    let debut = maintenant.max(h.depart);
    // D2032 : au plus court d'abord, droit sur elle, là où elle sera quand la flotte arrive.
    let mut quand = debut + 30;
    for _ in 0..6 {
        if quand >= h.arrivee {
            break;
        }
        let Some(t) = crate::flottes::preparer(d, etat, numero, h.ou(quand), maintenant)
            .filter(|t| t.maree.is_none())
        else {
            break;
        };
        if t.arrivee <= quand {
            return Ok(Some((t, quand)));
        }
        quand = t.arrivee + 10;
    }
    for k in 1..ESSAIS {
        let quand = debut + (h.arrivee - debut) * k / ESSAIS;
        let point = h.ou(quand);
        let trajet = crate::flottes::preparer(d, etat, numero, point, maintenant)
            .filter(|t| t.maree.is_none() && t.arrivee <= quand);
        if let Some(t) = trajet {
            return Ok(Some((t, quand)));
        }
    }
    Ok(None)
}

/// La flotte part couper la route de la horde (elle l'attend au point trouvé).
pub fn intercepter(
    d: &Donnees,
    etat: &mut EtatBase,
    numero: usize,
    horde: i64,
    maintenant: i64,
) -> Result<(), Refus> {
    let (trajet, _) =
        rendez_vous(d, etat, numero, horde, maintenant)?.ok_or(Refus::LieuInaccessible)?;
    let flotte = &mut etat.flottes[numero];
    flotte.partir(trajet, maintenant);
    flotte.horde = Some(horde);
    etat.hordes_croisees.retain(|c| *c != (horde, numero));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::{donnees, Point};
    use crate::flottes::Vaisseau;

    /// Une base libre, une flotte de `n` Marines arrêtée à `la`, une horde au sol qui va tout droit de `de` à `vers`.
    fn banc(n: usize, la: Point, unites: usize) -> EtatBase {
        let d = donnees();
        let mut etat = EtatBase::neuve(1_000);
        etat.tutoriel = TUTO_LIBRE;
        let mut f = Flotte::vide(la);
        for _ in 0..n {
            f.vaisseaux
                .push(Vaisseau::d_usine(d, crate::flottes::ESCOUADE));
        }
        crate::combat::armer_essai(d, &mut f);
        etat.flottes = vec![f];
        let genre = d
            .flottes
            .combat
            .essaim
            .iter()
            .find(|g| !g.vole && g.genre != "ruche")
            .unwrap()
            .genre
            .clone();
        etat.hordes = vec![Horde {
            id: 7,
            ruche: 0,
            aerienne: false,
            unites: vec![(genre, unites)],
            bastion: Some(0),
            superviseur: None,
            infra: None,
            essaimage: None,
            maraude: false,
            mission: None,
            base: None,
            vers_moi: false,
            retour: false,
            depart: 1_000,
            arrivee: 11_000,
            chemin: vec![[1000.0, 1000.0, 0.0], [1100.0, 1000.0, 100.0]],
        }];
        etat
    }

    /// Une horde qui passe attaque la flotte arrêtée sur son chemin ; à côté, même dans son périmètre, jamais ; par les
    /// airs, jamais ; une seule fois ; et le tirage peut l'épargner.
    #[test]
    fn la_horde_attaque_ce_qui_est_sur_son_chemin() {
        let mut d = donnees().clone();
        d.front.hordes.attaque_pct = 100.0;
        let d = &d;
        let sur = banc(1, [1050.0, 1000.5], 6);
        let (t, n, k, _) = prochaine(d, &sur, 12_000).unwrap();
        assert_eq!((n, k), (0, 0));
        assert!((5_990..=6_010).contains(&t), "{t}");
        let a_cote = banc(1, [1050.0, 1000.0 + d.front.hordes.contact_u + 0.5], 6);
        assert!(
            crate::hordes::rayon_u(d, &a_cote.hordes[0].unites) > d.front.hordes.contact_u + 0.5
        );
        assert_eq!(prochaine(d, &a_cote, 12_000), None);
        let mut air = sur.clone();
        air.hordes[0].aerienne = true;
        assert_eq!(prochaine(d, &air, 12_000), None);
        let mut epargne = d.clone();
        epargne.front.hordes.attaque_pct = 0.0;
        assert_eq!(prochaine(&epargne, &sur, 12_000), None);
        let mut apres = sur.clone();
        crate::temps::avancer_avec(d, &mut apres, 12_000);
        assert_eq!(apres.rencontres.len(), 1);
        assert_eq!(apres.combats.len(), 1);
        assert!(apres.combats[0].horde.as_ref().unwrap().elle_attaque);
        assert!(apres.flottes[0]
            .vaisseaux
            .first()
            .is_none_or(|v| v.degats_pct > 0.0));
        // Le même temps, passé en deux fois, donne la même rencontre.
        let mut deux = sur.clone();
        crate::temps::avancer_avec(d, &mut deux, 6_000);
        crate::temps::avancer_avec(d, &mut deux, 12_000);
        assert_eq!(deux.rencontres, apres.rencontres);
    }

    /// Une flotte forte part couper la route d'une petite horde : combat certain, horde anéantie, elle ne marche plus.
    #[test]
    fn on_coupe_la_route_d_une_horde() {
        let mut d = donnees().clone();
        d.front.hordes.attaque_pct = 0.0;
        let d = &d;
        let mut etat = banc(12, [1060.0, 1000.0], 2);
        intercepter(d, &mut etat, 0, 7, 1_000).unwrap();
        assert_eq!(etat.flottes[0].horde, Some(7));
        crate::temps::avancer_avec(d, &mut etat, 11_500);
        let issue = etat.combats[0].horde.clone().unwrap();
        assert_eq!((issue.elle_attaque, issue.aneantie), (false, true));
        assert!(issue.biomasse_kg >= 1.0);
        assert!(etat.hordes.is_empty());
        assert_eq!(etat.rencontres[0].restent, []);
        assert_eq!(etat.flottes[0].horde, None);
        // Trop tard, ou une horde inconnue : refusé.
        assert_eq!(
            intercepter(d, &mut etat, 0, 7, 11_500),
            Err(Refus::DemandeInvalide)
        );
    }
}
