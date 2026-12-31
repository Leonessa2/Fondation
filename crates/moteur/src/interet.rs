//! Les points d'intérêt (D611, D631) : épaves, conteneurs perdus, cristaux, repérés en route par la
//! cartographie de Savanah. N'importe quelle flotte arrêtée dessus peut les récupérer : leur contenu
//! va dans sa soute. Chaque trouvaille fatigue l'équipier ; son contenu suit le niveau de la base.
//! Seul celui qui l'a repéré le voit pendant 5 minutes, puis tous les colons de la planète ; il
//! disparaît une heure après avoir été repéré.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::{Donnees, Point};
use crate::etat::EtatBase;
use crate::flottes::{tirage, Trajet};
use crate::trajets;

/// PROVISOIRE (Q-K46) : tous les chiffres.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesInteret {
    /// Tous les `pas_u` de chemin cartographié, une chance sur `chance_pct` d'en repérer un.
    pub pas_u: f64,
    pub chance_pct: f64,
    /// Combien de temps il reste là, compté du moment où on le repère (D631).
    #[ts(type = "number")]
    pub duree_s: i64,
    /// Pendant ce temps, seul le colon qui l'a repéré le voit ; ensuite, tous ceux de la planète (D631).
    #[ts(type = "number")]
    pub prive_s: i64,
    /// Points de forme que l'équipier perd à chaque trouvaille (D631).
    pub fatigue_pct: f64,
    /// Le contenu grossit avec le niveau du Commandement : × (1 + par_niveau × niveau) (D631).
    pub par_niveau: f64,
    /// Tous les `generation_tous` niveaux du Commandement, les objets à génération montent d'un cran.
    pub generation_tous: u32,
    /// D1826 : une trouvaille ne donne jamais un équipement au-dessus de cette génération.
    pub generation_max: u32,
    /// D1826 : les équipements à génération grossissent moins vite que les matières : × (1 + ceci × niveau).
    pub equipement_par_niveau: f64,
    /// Au-delà, on n'en repère plus.
    pub max: usize,
}

/// Une sorte de point d'intérêt, et ce qu'on y récupère.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct SorteInteret {
    pub id: String,
    pub contenu: BTreeMap<String, f64>,
    /// Le trésor qu'une tempête déterre (D813) : jamais tiré au hasard en route.
    #[serde(default)]
    pub tempete: bool,
    /// Son poids au tirage, face aux autres sortes (le trésor n'en a pas).
    #[serde(default)]
    pub poids: f64,
    /// D1176 (Q-K226) : des objets rares (un moule de la Fonderie dans une épave), chacun avec sa chance en %.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[ts(as = "Option<BTreeMap<String, f64>>", optional)]
    pub rares: BTreeMap<String, f64>,
}

/// D1176 : les objets rares trouvés dans ce point (un de chaque au plus, chacun à sa chance), tirés de `graine`.
pub fn rares_trouves(sorte: &SorteInteret, graine: i64, cle: &str) -> BTreeMap<String, f64> {
    sorte
        .rares
        .iter()
        .filter(|(objet, chance)| tirage(graine, &format!("{cle}:rare:{objet}"), 0) < **chance)
        .map(|(objet, _)| (objet.clone(), 1.0))
        .collect()
}

/// Un point d'intérêt sur la carte.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PointInteret {
    pub numero: u32,
    pub sorte: String,
    pub point: Point,
    /// L'équipier qui l'a repéré.
    pub equipier: String,
    #[ts(type = "number")]
    pub expire: i64,
    /// L'heure où il a été repéré (D631) ; il devient public `prive_s` plus tard.
    #[serde(default)]
    #[ts(type = "number")]
    pub repere: i64,
    /// Ce qu'on y récupère, adapté au niveau de la base de celui qui l'a repéré (D631). Vide : le
    /// contenu de sa sorte (points repérés avant D631).
    #[serde(default)]
    pub contenu: BTreeMap<String, f64>,
    /// D1133 : le trésor de cette tempête (un seul par planète : le premier qui le ramasse l'emporte).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub tempete: Option<String>,
    /// D1364 : une des trois trouvailles des débuts : seul son colon la voit, jusqu'au bout.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub prive: bool,
    /// D1871 : le point d'une quête (« quête:étape »).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub quete: Option<String>,
    /// D1877 : ce qu'on y prend est attendu ailleurs, vite.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub course: Option<crate::ouvrages::Medicament>,
    /// D1878 : un camp attaqué une première fois : ce qu'il lui reste de force (0 à 1). Il s'en va aussitôt après.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub entame: Option<f64>,
}

/// D1133 (Preda, 16/12, Q-K88 : « un trésor de tempête par planète ») : oublie les trésors qu'un autre colon a déjà
/// ramassés (`tresors_pris`, tenu par le serveur).
pub fn oublier_tresors_pris(etat: &mut EtatBase) {
    let pris = etat.tresors_pris.clone();
    etat.points_interet
        .retain(|p| p.tempete.as_ref().is_none_or(|t| !pris.contains(t)));
}

impl PointInteret {
    /// Vrai si tous les colons de la planète le voient (D631).
    pub fn public(&self, d: &Donnees, maintenant: i64) -> bool {
        !self.prive
            && self.quete.is_none()
            // D1873 : un filon que son colon finit d'extraire n'a plus rien pour les autres.
            && (self.contenu.is_empty() || self.contenu.values().any(|q| *q >= 1.0))
            && self.repere + self.prive_s(d) <= maintenant
            && maintenant < self.expire
    }

    /// Combien de temps il n'est qu'à son colon : une trouvaille de Savanah, un camp ou un sauvetage (D1870).
    pub fn prive_s(&self, d: &Donnees) -> i64 {
        crate::appels::sorte(d, self).map_or(d.flottes.interet.prive_s, |s| s.prive_s)
    }

    /// Ce qu'on y récupère.
    pub fn contenu(&self, d: &Donnees) -> BTreeMap<String, f64> {
        if !self.contenu.is_empty() {
            return self.contenu.clone();
        }
        d.flottes
            .sortes_interet
            .iter()
            .find(|s| s.id == self.sorte)
            .map(|s| s.contenu.clone())
            .unwrap_or_default()
    }
}

/// Le contenu d'une sorte de point d'intérêt pour une base dont le Commandement est à ce niveau
/// (D631) : plus de quantité, et des objets de génération plus haute. D1826 : pas au-delà de `generation_max`, et leur
/// nombre monte à son propre rythme. PROVISOIRE (Q-K46).
pub fn contenu_adapte(d: &Donnees, sorte: &SorteInteret, niveau: u32) -> BTreeMap<String, f64> {
    let r = &d.flottes.interet;
    let saut = niveau.checked_div(r.generation_tous).unwrap_or(0);
    sorte
        .contenu
        .iter()
        .map(|(objet, quantite)| {
            let (objet, par_niveau) = match crate::actions::generation_de(objet) {
                Some((racine, g)) => {
                    let g = u32::from(g);
                    let mut vise = (g + saut).min(r.generation_max.max(g));
                    while vise > g && d.objet(&format!("{racine}_{vise}")).is_none() {
                        vise -= 1;
                    }
                    (format!("{racine}_{vise}"), r.equipement_par_niveau)
                }
                None => (objet.clone(), r.par_niveau),
            };
            let brut = quantite * (1.0 + par_niveau * f64::from(niveau));
            let vrac = d.objet(&objet).is_none_or(|f| f.vrac);
            let q = if vrac {
                (brut * 10.0).round() / 10.0
            } else {
                brut.floor().max(1.0)
            };
            (objet, q)
        })
        .collect()
}

/// Vrai si `p` est à plus de `marge` unités de tout le chemin.
fn loin_du_chemin(chemin: &trajets::Chemin, p: crate::donnees::Point, marge: f64) -> bool {
    let longueur = trajets::longueur(chemin);
    let pas = (longueur / 4.0).ceil().max(1.0) as u32;
    (0..=pas).all(|i| {
        let le_long = longueur * f64::from(i) / f64::from(pas);
        trajets::distance(trajets::point_a(chemin, le_long), p) > marge
    })
}

/// Ce que l'équipier peut trouver le long du chemin : un point de contrôle (D611), ou le trésor d'une
/// zone balayée par une tempête (D813).
enum Occasion {
    Controle(usize),
    Tresor(crate::dangers::Danger),
}

/// Le pas, en unités de chemin, auquel on regarde si l'équipier passe à portée d'une zone balayée.
const PAS_TRESOR_U: f64 = 15.0;

/// Les zones balayées par une tempête (D813) que l'équipier frôle entre `avant` et `apres` : la première
/// position du chemin (sur une grille fixe, pour qu'un trajet réglé en morceaux donne la même chose) d'où la
/// zone est dans son rayon de détection, à un moment où elle laisse voir son trésor.
fn tresors_en_route(d: &Donnees, trajet: &Trajet, avant: f64, apres: f64) -> Vec<(f64, Occasion)> {
    if !d.flottes.sortes_interet.iter().any(|s| s.tempete) {
        return Vec::new();
    }
    let de = trajet.instant_a(avant).floor() as i64;
    let a = trajet.instant_a(apres).ceil() as i64;
    let rayon = d.flottes.equipage.rayon_cartographie_u;
    let premier = (avant / PAS_TRESOR_U).floor() as usize + 1;
    let dernier = (apres / PAS_TRESOR_U).floor() as usize;
    crate::dangers::deblayes(d, de, a)
        .into_iter()
        .filter_map(|g| {
            let s = d.dangers.sorte(&g.sorte)?;
            (premier..=dernier)
                .find_map(|j| {
                    let le_long = j as f64 * PAS_TRESOR_U;
                    let ici = trajets::point_a(&trajet.points, le_long);
                    if trajets::distance(ici, g.point) > s.rayon_u + rayon {
                        return None;
                    }
                    let quand = trajet.instant_a(le_long).ceil() as i64;
                    (g.fin <= quand && quand < g.fin + s.deterre_s).then_some(le_long)
                })
                .map(|le_long| (le_long, Occasion::Tresor(g)))
        })
        .collect()
}

/// Les points de contrôle franchis entre `avant` et `apres` unités de chemin (flotte `flotte`) : à chacun, un tirage
/// (toujours le même pour un même trajet) décide si l'équipier repère quelque chose ; et les trésors des zones
/// qu'une tempête a balayées, à portée de son chemin (D813). Chaque trouvaille lui coûte de la forme (D631) :
/// il s'arrête quand il n'a plus de quoi en payer une (D1564). Rend le nombre de trouvailles.
#[allow(clippy::too_many_arguments)]
pub fn reperer(
    d: &Donnees,
    etat: &mut EtatBase,
    trajet: &Trajet,
    (avant, apres): (f64, f64),
    flotte: usize,
    equipier: &str,
    forme: f64,
    t: i64,
) -> u32 {
    let r = &d.flottes.interet;
    let mut trouvailles = 0;
    if d.flottes.sortes_interet.is_empty() || r.pas_u <= 0.0 {
        return trouvailles;
    }
    let niveau = etat.niveau(crate::types::IdBatiment::Commandement);
    let premier = (avant / r.pas_u).floor() as usize + 1;
    let dernier = (apres / r.pas_u).floor() as usize;
    let mut occasions: Vec<(f64, Occasion)> = (premier..=dernier)
        .map(|k| (k as f64 * r.pas_u, Occasion::Controle(k)))
        .collect();
    occasions.extend(tresors_en_route(d, trajet, avant, apres));
    occasions.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (le_long, occasion) in occasions {
        if etat.points_interet.len() >= r.max
            || crate::equipage::epuise(
                d,
                crate::equipage::Competence::Cartographie,
                forme - r.fatigue_pct * f64::from(trouvailles),
            )
        {
            return trouvailles;
        }
        let k = match occasion {
            Occasion::Controle(k) => k,
            Occasion::Tresor(g) => {
                if deterrer(d, etat, &g, (le_long, trajet), flotte, equipier, niveau, t) {
                    trouvailles += 1;
                }
                continue;
            }
        };
        let graine = format!("{equipier}:interet");
        if tirage(trajet.depart, &graine, 3 * k) >= r.chance_pct {
            continue;
        }
        let le_long = k as f64 * r.pas_u;
        let repere = (trajet.instant_a(le_long).ceil() as i64).min(t);
        // D633 : autour d'elle, dans son rayon de détection (de 40 à 100 % du rayon), jamais sur
        // elle ni sur le reste de son chemin (un drone file tout droit, D637) ; sur l'eau ou la
        // roche, on essaie six directions, sinon rien n'est trouvé.
        let ici = trajets::point_a(&trajet.points, le_long);
        let rayon = d.flottes.equipage.rayon_cartographie_u;
        let loin = rayon * (0.4 + tirage(trajet.depart, &graine, 3 * k + 2) / 166.0);
        let angle = tirage(trajet.depart, &graine, 3 * k + 1) / 100.0 * std::f64::consts::TAU;
        let terrain = d.terrain(repere);
        let Some(point) = (0..6)
            .map(|i| {
                let a = angle + f64::from(i) * std::f64::consts::TAU / 6.0;
                trajets::ramener([ici[0] + loin * a.cos(), ici[1] + loin * a.sin()])
            })
            .find(|p| {
                trajets::praticable(*p, terrain)
                    && loin_du_chemin(&trajet.points, *p, d.flottes.regles.portee_u + 2.0)
            })
        else {
            continue;
        };
        // D2029 : très rarement, un filon à nu.
        if let Some(filon) =
            d.evenements.sortes.iter().find(|s| {
                tirage(trajet.depart, &format!("{equipier}:{}", s.id), k) < s.trouvaille_pct
            })
        {
            let contenu = crate::ouvrages::contenu(d, etat, filon);
            etat.points_interet_vus += 1;
            trouvailles += 1;
            etat.points_interet.push(PointInteret {
                numero: etat.points_interet_vus,
                sorte: filon.id.clone(),
                point,
                equipier: equipier.to_string(),
                expire: repere + filon.duree_s,
                repere,
                contenu,
                tempete: None,
                prive: false,
                quete: None,
                course: None,
                entame: None,
            });
            let note = crate::journal::Evenement::PointInteret {
                sorte: filon.id.clone(),
                equipier: equipier.to_string(),
                flotte,
                point,
            };
            crate::journal::noter(etat, t, note);
            continue;
        }
        // Le trésor d'une tempête ne se tire pas au hasard (D813).
        let sortes: Vec<&SorteInteret> = d
            .flottes
            .sortes_interet
            .iter()
            .filter(|s| !s.tempete && s.poids > 0.0)
            .collect();
        let mut reste = tirage(trajet.depart, &format!("{equipier}:sorte"), k) / 100.0
            * sortes.iter().map(|s| s.poids).sum::<f64>();
        let Some(choisie) = sortes
            .iter()
            .find(|s| {
                reste -= s.poids;
                reste < 0.0
            })
            .or(sortes.last())
            .copied()
        else {
            continue;
        };
        let sorte = choisie.id.clone();
        let mut contenu = contenu_adapte(d, choisie, niveau);
        contenu.extend(rares_trouves(
            choisie,
            trajet.depart,
            &format!("{equipier}:{k}"),
        ));
        // D1187 : la table des butins ajoute ce qui sert au palier du colon.
        crate::butins::ajouter(
            &mut contenu,
            crate::butins::tirer(d, etat, &sorte, trajet.depart, &format!("{equipier}:{k}")),
        );
        etat.points_interet_vus += 1;
        trouvailles += 1;
        etat.points_interet.push(PointInteret {
            numero: etat.points_interet_vus,
            sorte: sorte.clone(),
            point,
            equipier: equipier.to_string(),
            expire: repere + r.duree_s,
            repere,
            contenu,
            tempete: None,
            prive: false,
            quete: None,
            course: None,
            entame: None,
        });
        let note = crate::journal::Evenement::PointInteret {
            sorte,
            equipier: equipier.to_string(),
            flotte,
            point,
        };
        crate::journal::noter(etat, t, note);
    }
    trouvailles
}

/// Le trésor qu'une tempête a déterré (D813), au cœur de la zone qu'elle a balayée : une fois par tempête.
#[allow(clippy::too_many_arguments)]
fn deterrer(
    d: &Donnees,
    etat: &mut EtatBase,
    g: &crate::dangers::Danger,
    (le_long, trajet): (f64, &Trajet),
    flotte: usize,
    equipier: &str,
    niveau: u32,
    t: i64,
) -> bool {
    let Some(sorte) = d.flottes.sortes_interet.iter().find(|s| s.tempete) else {
        return false;
    };
    if etat.tresors_vus.contains(&g.id) || etat.tresors_pris.contains(&g.id) {
        return false;
    }
    let repere = (trajet.instant_a(le_long).ceil() as i64).min(t);
    if !trajets::praticable(g.point, d.terrain(repere)) {
        return false;
    }
    etat.tresors_vus.push(g.id.clone());
    if etat.tresors_vus.len() > 20 {
        etat.tresors_vus.remove(0);
    }
    etat.points_interet_vus += 1;
    etat.points_interet.push(PointInteret {
        numero: etat.points_interet_vus,
        sorte: sorte.id.clone(),
        point: g.point,
        equipier: equipier.to_string(),
        expire: repere + d.flottes.interet.duree_s,
        repere,
        contenu: contenu_adapte(d, sorte, niveau),
        tempete: Some(g.id.clone()),
        prive: false,
        quete: None,
        course: None,
        entame: None,
    });
    let note = crate::journal::Evenement::PointInteret {
        sorte: sorte.id.clone(),
        equipier: equipier.to_string(),
        flotte,
        point: g.point,
    };
    crate::journal::noter(etat, t, note);
    true
}

/// Les points d'intérêt dont le temps est passé disparaissent.
pub fn expirer(etat: &mut EtatBase, maintenant: i64) {
    etat.points_interet.retain(|p| p.expire > maintenant);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{jouer, Action, Refus};
    use crate::donnees::donnees;
    use crate::equipage::Equipier;
    use crate::etat::TUTO_LIBRE;
    use crate::flottes::{Flotte, Vaisseau};

    const T0: i64 = 1_000_000;

    fn avec_charly() -> EtatBase {
        avec_charly_a(T0)
    }

    fn avec_charly_a(t0: i64) -> EtatBase {
        let d = donnees();
        let mut etat = EtatBase::neuve(t0);
        etat.tutoriel = TUTO_LIBRE;
        let mut flotte = Flotte::vide(etat.position(d));
        // D1129 : à sec, une flotte ne part pas.
        flotte.soute.insert("carburant".into(), 200.0);
        let mut v = Vaisseau::d_usine(d, "buggy");
        v.contenus
            .get_mut("veh_poste")
            .unwrap()
            .insert("charly".into(), 1.0);
        flotte.vaisseaux.push(v);
        etat.flottes.push(flotte);
        etat.equipage.insert(
            "charly".into(),
            Equipier {
                forme: 100.0,
                le: t0,
                actif: true,
            },
        );
        etat
    }

    /// Un long trajet : assez de points de contrôle pour en repérer.
    fn long_trajet(etat: &mut EtatBase) -> i64 {
        let d = donnees();
        let base = etat.position(d);
        let loin = d
            .carte
            .emplacements
            .iter()
            .filter(|e| e.metropole == 1)
            .map(|e| e.point)
            .max_by(|a, b| trajets::distance(base, *a).total_cmp(&trajets::distance(base, *b)))
            .unwrap();
        let action = Action::Deplacer {
            flotte: 0,
            x: loin[0],
            y: loin[1],
        };
        jouer(etat, &action, T0).unwrap();
        etat.flottes[0].trajet.as_ref().unwrap().arrivee
    }

    #[test]
    fn charly_repere_des_points_d_interet_toujours_les_memes() {
        let d = donnees();
        let mut une_fois = avec_charly();
        let arrivee = long_trajet(&mut une_fois);
        let chemin = une_fois.flottes[0].trajet.as_ref().unwrap().points.clone();
        crate::temps::avancer_avec(d, &mut une_fois, arrivee + 1);
        assert!(une_fois.points_interet_vus > 0);
        // D633 : autour d'elle, dans son rayon de détection, jamais sur son chemin.
        let rayon = d.flottes.equipage.rayon_cartographie_u;
        // (Le trésor d'une tempête, lui, est au cœur de la zone balayée : D813.)
        for p in une_fois
            .points_interet
            .iter()
            .filter(|p| p.sorte != "tresor")
        {
            let pres = (0..=400)
                .map(|i| {
                    let le_long = trajets::longueur(&chemin) * f64::from(i) / 400.0;
                    trajets::distance(trajets::point_a(&chemin, le_long), p.point)
                })
                .fold(f64::INFINITY, f64::min);
            assert!(
                pres > d.flottes.regles.portee_u && pres <= rayon + 1.0,
                "{pres}"
            );
        }
        assert!(une_fois.points_interet.len() <= d.flottes.interet.max);
        // Réglé en plusieurs fois, le même trajet donne les mêmes points.
        let mut par_morceaux = avec_charly();
        long_trajet(&mut par_morceaux);
        for t in (T0..arrivee).step_by(97) {
            crate::temps::avancer_avec(d, &mut par_morceaux, t);
        }
        crate::temps::avancer_avec(d, &mut par_morceaux, arrivee + 1);
        assert_eq!(une_fois.points_interet, par_morceaux.points_interet);
        let notes = une_fois
            .journal
            .iter()
            .filter(|m| matches!(m.quoi, crate::journal::Evenement::PointInteret { .. }))
            .count();
        assert_eq!(notes, une_fois.points_interet_vus as usize);
        // Chaque trouvaille fatigue Savanah (D631) : 100 points de forme, fatigue_pct par trouvaille.
        assert!(une_fois.points_interet_vus <= 10);
        let forme = crate::equipage::forme_a(d, &une_fois, "charly", arrivee + 1);
        let attendue =
            100.0 - d.flottes.interet.fatigue_pct * f64::from(une_fois.points_interet_vus);
        assert!(
            (forme - attendue.max(0.0)).abs() < 1e-6,
            "{forme} {attendue}"
        );
        // Ils disparaissent une heure après avoir été repérés.
        crate::temps::avancer_avec(d, &mut une_fois, arrivee + d.flottes.interet.duree_s + 1);
        // D1870 : ne restent que les camps et les sauvetages.
        assert!(une_fois
            .points_interet
            .iter()
            .all(|p| crate::appels::sorte(d, p).is_some()));
    }

    /// D2029 (Preda, 29/12 : « les filons à nu doivent être détectés par la cartographe et être extrêmement rares ») : aucun ne
    /// naît tout seul, et c'est environ une trouvaille sur cent.
    #[test]
    fn un_filon_se_trouve_et_reste_tres_rare() {
        let d = donnees();
        let filon = d
            .evenements
            .sortes
            .iter()
            .find(|s| s.id == "filon")
            .unwrap();
        let mut seul = avec_charly();
        for h in 0..24 * 40 {
            let t = T0 + h * 3600;
            expirer(&mut seul, t + 3600);
            crate::appels::naitre(d, &mut seul, t, t + 3600);
            assert!(seul.points_interet.iter().all(|p| p.sorte != "filon"));
        }
        assert!(seul.appels_vus > 100);
        let base = seul.position(d);
        let sorties = |d: &Donnees, n: i64| -> (u32, Vec<PointInteret>) {
            let (mut vus, mut filons) = (0, Vec::new());
            for i in 0..n {
                let depart = T0 + i * 5_003;
                let angle = i as f64 * 0.7;
                let mut etat = avec_charly_a(depart);
                let action = Action::Deplacer {
                    flotte: 0,
                    x: base[0] + 600.0 * angle.cos(),
                    y: base[1] + 600.0 * angle.sin(),
                };
                if crate::actions::jouer_avec(d, &mut etat, &action, depart).is_err() {
                    continue;
                }
                let arrivee = etat.flottes[0].trajet.as_ref().unwrap().arrivee;
                crate::temps::avancer_avec(d, &mut etat, arrivee + 1);
                vus += etat.points_interet_vus;
                filons.extend(
                    etat.points_interet
                        .into_iter()
                        .filter(|p| p.sorte == "filon"),
                );
            }
            (vus, filons)
        };
        let (vus, filons) = sorties(d, 1_500);
        println!("{} filon(s) sur {vus} trouvailles", filons.len());
        assert!(vus > 1_000 && !filons.is_empty() && filons.len() as f64 <= f64::from(vus) * 0.02);
        // Trouvé, c'est un vrai filon : son minerai, son temps, à lui d'abord.
        let mut toujours = d.clone();
        for s in toujours.evenements.sortes.iter_mut() {
            if s.id == "filon" {
                s.trouvaille_pct = 100.0;
            }
        }
        let (vus, filons) = sorties(&toujours, 10);
        assert_eq!(vus as usize, filons.len());
        for p in &filons {
            assert_eq!(p.expire - p.repere, filon.duree_s);
            assert!((p.contenu.values().sum::<f64>() - filon.quantite).abs() < 1.0);
            assert!(!p.equipier.is_empty() && !p.public(d, p.repere + filon.prive_s - 1));
        }
    }

    /// D1449 : une sortie de 20 km donne souvent quelque chose (avant : jamais sous 30 km), une de 60 km presque toujours.
    #[test]
    fn une_sortie_courte_donne_souvent_un_spot() {
        let d = donnees();
        let base = avec_charly().position(d);
        let sorties = |loin: f64| -> (u32, u32, u32) {
            let (mut jouees, mut avec, mut spots) = (0, 0, 0);
            for i in 0..90_i64 {
                let depart = T0 + i * 5_003;
                let angle = i as f64 * 0.7;
                let mut etat = avec_charly_a(depart);
                let action = Action::Deplacer {
                    flotte: 0,
                    x: base[0] + loin * angle.cos(),
                    y: base[1] + loin * angle.sin(),
                };
                if jouer(&mut etat, &action, depart).is_err() {
                    continue;
                }
                let arrivee = etat.flottes[0].trajet.as_ref().unwrap().arrivee;
                crate::temps::avancer_avec(d, &mut etat, arrivee + 1);
                jouees += 1;
                spots += etat.points_interet_vus;
                avec += u32::from(etat.points_interet_vus > 0);
            }
            (jouees, avec, spots)
        };
        let (courtes, avec, spots) = sorties(200.0);
        println!("20 km : {avec} sorties sur {courtes} avec un spot, {spots} spots");
        assert!(courtes >= 20 && avec * 100 >= courtes * 40);
        let (longues, avec, spots) = sorties(600.0);
        println!("60 km : {avec} sorties sur {longues} avec un spot, {spots} spots");
        assert!(longues >= 20 && avec * 100 >= longues * 75);
    }

    /// D1564 (un joueur, 23/12 : « Savanah, même épuisée, continue à trouver des conteneurs un peu partout ») : quelques
    /// secondes à la base lui rendaient un dixième de point, assez pour une trouvaille de plus à chaque sortie. Il lui faut
    /// maintenant de quoi payer la trouvaille.
    #[test]
    fn savanah_epuisee_ne_trouve_plus_rien() {
        let d = donnees();
        let base = avec_charly().position(d);
        let trouvees = |forme: f64, repos_s: i64| -> u32 {
            let (mut parties, mut spots) = (0, 0);
            for i in 0..60_i64 {
                let depart = T0 + i * 5_003;
                let angle = i as f64 * 0.7;
                let mut etat = avec_charly_a(depart - repos_s);
                etat.equipage.get_mut("charly").unwrap().forme = forme;
                let action = Action::Deplacer {
                    flotte: 0,
                    x: base[0] + 600.0 * angle.cos(),
                    y: base[1] + 600.0 * angle.sin(),
                };
                if jouer(&mut etat, &action, depart).is_err() {
                    continue;
                }
                let arrivee = etat.flottes[0].trajet.as_ref().unwrap().arrivee;
                crate::temps::avancer_avec(d, &mut etat, arrivee + 1);
                parties += 1;
                spots += etat.points_interet_vus;
                assert!(crate::equipage::forme_a(d, &etat, "charly", arrivee + 1) >= 0.0);
            }
            assert!(parties >= 20, "{parties}");
            spots
        };
        // Épuisée, puis une minute à la base ; et juste au-dessous du prix d'une trouvaille.
        assert_eq!(trouvees(0.0, 0), 0);
        assert_eq!(trouvees(0.0, 60), 0);
        assert_eq!(trouvees(d.flottes.interet.fatigue_pct - 0.5, 0), 0);
        // De quoi en payer une : une par sortie au plus.
        let une = trouvees(d.flottes.interet.fatigue_pct, 0);
        assert!(une > 0 && une <= 60, "{une}");
    }

    /// D813 : après une tempête, Savanah qui passe à portée de la zone balayée y repère un trésor, une fois.
    #[test]
    fn la_tempete_deterre_un_tresor() {
        let d = donnees();
        let base = avec_charly().position(d);
        let s = d.dangers.sorte("tempete").unwrap();
        // Une tempête passée pas trop loin de la base, sur un endroit praticable.
        let g = (0..2000)
            .map(|i| T0 + i * 21_600)
            .flat_map(|t| crate::dangers::deblayes(d, t, t))
            .find(|g| {
                g.sorte == "tempete"
                    && trajets::distance(base, g.point) < 900.0
                    && trajets::distance(base, g.point) > 200.0
                    && trajets::praticable(g.point, d.terrain(g.fin))
            })
            .expect("une tempête près de la base");
        let depart = g.fin + 60;
        let mut etat = avec_charly_a(depart);
        let action = Action::Deplacer {
            flotte: 0,
            x: g.point[0],
            y: g.point[1],
        };
        jouer(&mut etat, &action, depart).unwrap();
        let arrivee = etat.flottes[0].trajet.as_ref().unwrap().arrivee;
        assert!(arrivee < g.fin + s.deterre_s, "trajet trop long");
        crate::temps::avancer_avec(d, &mut etat, arrivee + 1);
        let tresors: Vec<_> = etat
            .points_interet
            .iter()
            .filter(|p| p.sorte == "tresor")
            .collect();
        assert_eq!(tresors.len(), 1, "{:?}", etat.points_interet);
        assert_eq!(tresors[0].point, g.point);
        assert!(tresors[0].contenu.contains_key("teidite"));
        assert_eq!(etat.tresors_vus, vec![g.id.clone()]);
        assert_eq!(tresors[0].tempete.as_ref(), Some(&g.id));
        // D1133 : un autre colon l'a déjà ramassé : il disparaît, et ne se ramasse plus.
        let mut pris = etat.clone();
        pris.tresors_pris.push(g.id.clone());
        let numero = tresors[0].numero;
        assert_eq!(
            jouer(
                &mut pris.clone(),
                &Action::RecupererInteret { flotte: 0, numero },
                arrivee + 1
            ),
            Err(crate::actions::Refus::InteretPerdu)
        );
        oublier_tresors_pris(&mut pris);
        assert!(pris.points_interet.iter().all(|p| p.sorte != "tresor"));
        // Le même trésor ne se repère qu'une fois.
        let retour = Action::Deplacer {
            flotte: 0,
            x: base[0],
            y: base[1],
        };
        jouer(&mut etat, &retour, arrivee + 1).unwrap();
        let fin = etat.flottes[0].trajet.as_ref().unwrap().arrivee;
        crate::temps::avancer_avec(d, &mut etat, fin + 1);
        assert_eq!(
            etat.points_interet
                .iter()
                .filter(|p| p.sorte == "tresor")
                .count(),
            1
        );
        // Sans tempête passée, pas de trésor tiré au hasard en route.
        assert!(
            d.flottes
                .sortes_interet
                .iter()
                .filter(|s| s.tempete)
                .count()
                == 1
        );
    }

    /// D1176 (Q-K226) : une épave cache parfois un moule de la Fonderie, à la chance des données.
    #[test]
    fn une_epave_cache_parfois_un_moule() {
        let d = donnees();
        let epave = d
            .flottes
            .sortes_interet
            .iter()
            .find(|s| s.id == "epave")
            .unwrap();
        let chance = epave.rares["moule_carre"];
        assert!(chance > 0.0 && chance < 50.0);
        let n = 4000;
        let trouves = (0..n)
            .filter(|&g| rares_trouves(epave, g * 7919, "Savanah:3").contains_key("moule_carre"))
            .count();
        let part = trouves as f64 * 100.0 / n as f64;
        assert!(
            (part - chance).abs() < 2.0,
            "{part} % au lieu de {chance} %"
        );
        // Le même point donne toujours la même chose.
        assert_eq!(rares_trouves(epave, 42, "x"), rares_trouves(epave, 42, "x"));
    }

    #[test]
    fn le_contenu_suit_le_niveau_de_la_base() {
        let d = donnees();
        let conteneur = d
            .flottes
            .sortes_interet
            .iter()
            .find(|s| s.id == "conteneur")
            .unwrap();
        assert_eq!(contenu_adapte(d, conteneur, 0), conteneur.contenu);
        let plus = contenu_adapte(d, conteneur, 10);
        // D2078 : des miettes, qui grossissent à peine : 0,4 de plus au niveau 10.
        assert_eq!(plus.get("carburant"), Some(&11.2));
        let pompe = SorteInteret {
            contenu: BTreeMap::from([("pompe_1".to_string(), 1.0)]),
            ..conteneur.clone()
        };
        assert_eq!(contenu_adapte(d, &pompe, 10).get("pompe_2"), Some(&1.0));
    }

    /// D2078 (Preda, 31/12 : « 90 ferrailles c'est trop, on devrait être autour de 10 ou 15 ») : une épave, une carcasse de
    /// cargo ou un camp, aux niveaux d'un colon qui joue.
    #[test]
    fn la_ferraille_se_gagne_par_petites_quantites() {
        let d = donnees();
        let evenement = |id: &str| {
            let s = d.evenements.sortes.iter().find(|s| s.id == id).unwrap();
            SorteInteret {
                id: id.into(),
                contenu: s.contenu.clone(),
                tempete: false,
                poids: 0.0,
                rares: BTreeMap::new(),
            }
        };
        let epave = d.flottes.sortes_interet.iter().find(|s| s.id == "epave");
        let sources = [
            epave.unwrap().clone(),
            evenement("bandits"),
            evenement("attaque"),
        ];
        for s in &sources {
            for niveau in 0..=6 {
                let kg = contenu_adapte(d, s, niveau)["ferraille"];
                assert!((10.0..=15.0).contains(&kg), "{} {niveau} : {kg}", s.id);
            }
            assert!(contenu_adapte(d, s, 30)["ferraille"] < 30.0);
        }
    }

    /// D1826 : un conteneur ne vaut jamais beaucoup plus qu'une épave du même niveau, et ne donne rien au-dessus de la Gen II.
    #[test]
    fn un_conteneur_vaut_une_epave() {
        let d = donnees();
        let valeur = |id: &str, niveau: u32| -> f64 {
            let sorte = d.flottes.sortes_interet.iter().find(|s| s.id == id);
            contenu_adapte(d, sorte.unwrap(), niveau)
                .iter()
                .map(|(objet, q)| {
                    if let Some((_, g)) = crate::actions::generation_de(objet) {
                        assert!(g <= 2, "{objet} au niveau {niveau}");
                    }
                    q * d.valeur(objet).unwrap_or(0.0)
                })
                .sum()
        };
        for niveau in [0, 5, 10, 20, 30, 50, 100] {
            let (conteneur, epave) = (valeur("conteneur", niveau), valeur("epave", niveau));
            assert!(
                conteneur < 2.5 * epave,
                "niveau {niveau} : {conteneur} TX contre {epave} TX"
            );
        }
    }

    #[test]
    fn un_point_devient_public_au_bout_de_cinq_minutes() {
        let d = donnees();
        let p = PointInteret {
            numero: 1,
            sorte: "epave".into(),
            point: [0.0, 0.0],
            equipier: "charly".into(),
            expire: T0 + d.flottes.interet.duree_s,
            repere: T0,
            contenu: BTreeMap::new(),
            tempete: None,
            prive: false,
            quete: None,
            course: None,
            entame: None,
        };
        assert!(!p.public(d, T0 + d.flottes.interet.prive_s - 1));
        assert!(p.public(d, T0 + d.flottes.interet.prive_s));
        assert!(!p.public(d, T0 + d.flottes.interet.duree_s));
    }

    #[test]
    fn sans_cartographie_rien_n_est_repere() {
        let d = donnees();
        let mut etat = avec_charly();
        etat.equipage.get_mut("charly").unwrap().actif = false;
        let arrivee = long_trajet(&mut etat);
        crate::temps::avancer_avec(d, &mut etat, arrivee + 1);
        // Les camps, les filons et les convois viennent sans elle (D1870).
        assert!(etat.points_interet.iter().all(|p| p.equipier.is_empty()));
        assert_eq!(etat.points_interet_vus, 0);
    }

    #[test]
    fn une_flotte_sur_place_recupere_le_contenu() {
        let d = donnees();
        let mut etat = avec_charly();
        let base = etat.position(d);
        let point = [base[0] + 200.0, base[1]];
        etat.points_interet.push(PointInteret {
            numero: 1,
            sorte: "epave".into(),
            point,
            equipier: "charly".into(),
            expire: T0 + 1000,
            repere: T0,
            contenu: BTreeMap::new(),
            tempete: None,
            prive: false,
            quete: None,
            course: None,
            entame: None,
        });
        let recuperer = Action::RecupererInteret {
            flotte: 0,
            numero: 1,
        };
        assert_eq!(jouer(&mut etat, &recuperer, T0), Err(Refus::PasSurPlace));
        etat.flottes[0].position = point;
        jouer(&mut etat, &recuperer, T0).unwrap();
        assert!(etat.points_interet.is_empty());
        let sorte = d.flottes.sortes_interet.iter().find(|s| s.id == "epave");
        for (objet, quantite) in &sorte.unwrap().contenu {
            assert_eq!(etat.flottes[0].soute.get(objet), Some(quantite));
        }
        assert_eq!(
            jouer(&mut etat, &recuperer, T0),
            Err(Refus::DemandeInvalide)
        );
    }
}
