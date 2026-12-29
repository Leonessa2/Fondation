//! D2032 (Preda, 29/12) : les petits groupes de l'Essaim qui rôdent.
//! - « Les petits groupes de l'Essaim doivent être des units issus d'une couvée, elles ne doivent pas pop magiquement » :
//!   le serveur prend leurs unités au stock d'une vraie couvée (`serveur::hordes`), et les survivantes y rentrent.
//! - « Ils doivent se déplacer dans des zones loin des Superviseurs, colonies, infrastructures du gouvernement, Métropoles,
//!   Capitale » : une promenade en boucle depuis leur couvée, qui reste à `ecart_u` de tout ce qui est habité.
//! - « Ils rencontrent par hasard les joueurs en véhicule terrestre et cherchent à les attaquer ; ils peuvent se faire
//!   distancer ou éviter » : un groupe sent une flotte au sol à `flair_u` et court après elle pendant `poursuite_s` ; il la
//!   rattrape si elle passe assez près, trop lentement ou à l'arrêt.
//! - « Quand une flotte les détecte, une alerte est envoyée au joueur pour qu'il adapte son cap » : `reperees`, et
//!   `contourner`, qui refait la route vers le même but en passant au large.
//! - « Les Superviseurs peuvent les détecter et envoyer des missions d'extermination » : une seule mission par groupe, tenue
//!   par le serveur (`serveur::exterminations`), sa prime mise de côté par le Trésor.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::{Donnees, Point};
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::flottes::Flotte;
use crate::hordes::Horde;
use crate::trajets::{self, Chemin};

/// Les règles des groupes (bloc `[maraudes]` de `donnees/front.toml`). PROVISOIRE.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesMaraudes {
    /// Les groupes dehors en même temps sur une planète, au plus.
    pub max: usize,
    /// Le temps entre deux départs sur une planète (secondes réelles).
    #[ts(type = "number")]
    pub ecart_s: i64,
    /// Une couvée qui a envoyé un groupe se repose ce temps après son retour (secondes réelles).
    #[ts(type = "number")]
    pub repos_s: i64,
    /// Ses unités : au moins, au plus.
    pub unites: [usize; 2],
    /// Les unités prêtes qui restent à la couvée, au moins : en dessous, aucun groupe ne sort.
    pub garde_min: f64,
    /// Jusqu'où il s'éloigne de sa couvée.
    pub rayon_u: f64,
    /// Il reste à cette distance de tout ce qui est habité.
    pub ecart_u: f64,
    /// Il sent une flotte au sol à cette distance…
    pub flair_u: f64,
    /// … et court après elle à cette vitesse (unités par seconde réelle)…
    pub course_u_s: f64,
    /// … pendant ce temps, avant de renoncer.
    #[ts(type = "number")]
    pub poursuite_s: i64,
    /// Une flotte le repère au moins à cette distance ; l'alerte dit un contact à venir dans ce temps, pas plus loin.
    pub guet_u: f64,
    #[ts(type = "number")]
    pub alerte_s: i64,
    /// La mission d'un Superviseur : le temps pour la prendre (secondes réelles), et ce qu'elle paie par unité.
    #[ts(type = "number")]
    pub mission_s: i64,
    #[ts(type = "number")]
    pub prime_unite_tx: i64,
}

/// La mission d'extermination qu'un Superviseur a lancée contre un groupe.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MissionGroupe {
    /// Le Superviseur qui l'a vu (rang à partir de 0).
    pub superviseur: usize,
    #[ts(type = "number")]
    pub prime_tx: i64,
    /// Personne ne l'a prise à cette heure : elle disparaît.
    #[ts(type = "number")]
    pub expire_le: i64,
    /// Le colon qui l'a prise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub prise_par: Option<String>,
    /// Vrai : c'est le colon qui la voit.
    #[serde(default)]
    pub mienne: bool,
}

/// Un groupe qui court après une flotte : d'où, et depuis quand.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Traque {
    #[ts(type = "number")]
    pub horde: i64,
    pub flotte: usize,
    #[ts(type = "number")]
    pub depuis: i64,
    pub point: Point,
}

/// Ce qui arrive entre un groupe et une flotte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pas {
    /// Il la sent et se met à courir.
    Flaire,
    /// Il la rattrape.
    Attrape,
    /// Il renonce.
    Renonce,
}

/// Un groupe repéré par une flotte.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Reperee {
    pub flotte: usize,
    #[ts(type = "number")]
    pub horde: i64,
    pub unites: usize,
    /// Il court après elle.
    pub traque: bool,
    /// L'heure où il la rattrape si rien ne change ; rien : elle passe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub contact: Option<i64>,
}

pub fn regles(d: &Donnees) -> &ReglesMaraudes {
    &d.front.maraudes
}

/// Tout ce qui est habité sur la planète : l'État, et les `colonies` des colons.
pub fn habites(d: &Donnees, colonies: impl IntoIterator<Item = Point>) -> Vec<Point> {
    let mut points: Vec<Point> = d.carte.superviseurs.clone();
    points.extend(d.carte.villes.values());
    points.push(d.carte.capitale);
    points.extend(d.carte.bastions.iter().map(|b| b.point));
    points.extend(
        d.capitale
            .mines
            .iter()
            .filter_map(|m| crate::infrastructures::point_mine(d, m)),
    );
    points.extend(colonies);
    points
}

/// La promenade d'un groupe parti de `maison` à `instant` : une ou deux haltes tirées au hasard, puis le retour. Rien si sa
/// couvée est trop près d'un lieu habité, ou si aucune terre déserte n'est à sa portée.
pub fn promenade(
    d: &Donnees,
    ruptures: &[crate::marees::Rupture],
    maison: Point,
    habites: &[Point],
    instant: i64,
    graine: usize,
) -> Option<(Chemin, i64)> {
    let r = regles(d);
    let desert = |p: Point| {
        habites
            .iter()
            .all(|&h| trajets::distance(h, p) >= r.ecart_u)
    };
    if !desert(maison) {
        return None;
    }
    let terrain = d.terrain_rompu(instant, ruptures);
    let obstacles: Vec<(Point, f64)> = habites.iter().map(|&h| (h, r.ecart_u)).collect();
    let tire =
        |k: usize, quoi: &str| crate::flottes::tirage(instant, quoi, graine * 64 + k) / 100.0;
    let haltes = (0..32usize).filter_map(|k| {
        let angle = tire(k, "maraude_cap") * std::f64::consts::TAU;
        let loin = r.rayon_u * (0.4 + 0.6 * tire(k, "maraude_loin"));
        let p = trajets::ramener([
            maison[0] + loin * angle.cos(),
            maison[1] + loin * angle.sin(),
        ]);
        (trajets::praticable(p, terrain) && desert(p) && trajets::atteignable(maison, p, terrain))
            .then_some(p)
    });
    // D'une halte à l'autre, sans jamais s'approcher d'un lieu habité ; ce qui ne se rejoint pas est laissé.
    let mut chemin: Chemin = Vec::new();
    let mut arrivee = instant;
    let mut ici = maison;
    let ajouter = |chemin: &mut Chemin, suite: Chemin| {
        *chemin = if chemin.is_empty() {
            suite
        } else {
            crate::flottes::raccorder(chemin, trajets::longueur(chemin), suite)
        };
    };
    let mut faites = 0;
    for halte in haltes.take(6) {
        let Some((suite, fin)) =
            crate::hordes::tracer_autour(d, ruptures, ici, halte, &obstacles, arrivee)
        else {
            continue;
        };
        ajouter(&mut chemin, suite);
        (ici, arrivee) = (halte, fin);
        faites += 1;
        if faites == 2 {
            break;
        }
    }
    if faites == 0 {
        return None;
    }
    let (retour, fin) =
        crate::hordes::tracer_autour(d, ruptures, ici, maison, &obstacles, arrivee)?;
    ajouter(&mut chemin, retour);
    Some((chemin, fin))
}

/// Le nombre d'unités d'un groupe qui part à `instant` de la couvée `ruche` : tiré au hasard ; 0 si son stock ne suffit pas.
pub fn nombre(d: &Donnees, stock: f64, ruche: usize, instant: i64) -> usize {
    let r = regles(d);
    let [peu, beaucoup] = r.unites;
    let part = crate::flottes::tirage(instant, "maraude_nombre", ruche) / 100.0;
    let voulu = peu + ((beaucoup.saturating_sub(peu) + 1) as f64 * part) as usize;
    let libre = (stock - r.garde_min).floor().max(0.0) as usize;
    let n = voulu.min(beaucoup).min(libre);
    if n < peu {
        0
    } else {
        n
    }
}

/// Les `n` bêtes d'un groupe, prises dans le mélange au sol de sa couvée, sans ses gros tanks : à la proportionnelle, le reste aux plus nombreuses.
pub fn composition(d: &Donnees, niveau: usize, n: usize) -> Vec<(String, usize)> {
    let mut melange = crate::hordes::unites(d, niveau, false);
    let gros = |genre: &str| {
        let fiche = d.flottes.combat.essaim.iter().find(|e| e.genre == genre);
        fiche.is_some_and(|e| e.classe == crate::armes::ClasseEssaim::Tank)
    };
    melange.retain(|m| !gros(&m.0));
    let total = crate::hordes::total(&melange);
    if total <= n {
        return melange;
    }
    melange.sort_by_key(|m| std::cmp::Reverse(m.1));
    let mut reste = n;
    let mut groupe: Vec<(String, usize)> = melange
        .into_iter()
        .map(|(genre, q)| {
            let part = (q * n / total).min(reste);
            reste -= part;
            (genre, part)
        })
        .collect();
    let genres = groupe.len().max(1);
    for k in 0..reste {
        groupe[k % genres].1 += 1;
    }
    groupe.retain(|g| g.1 > 0);
    groupe
}

/// Une flotte qu'un groupe peut sentir : au sol, loin de sa base.
fn a_portee(d: &Donnees, f: &Flotte, base: Point) -> bool {
    !f.vaisseaux.is_empty() && f.saut.is_none() && !f.est_a(d, base) && !f.survole(d)
}

/// La première heure de [`de`, `a`] où un groupe parti de `t.point` à `t.depuis` peut avoir rejoint la flotte.
fn rattrape(d: &Donnees, f: &Flotte, t: &Traque, de: i64, a: i64) -> Option<i64> {
    let r = regles(d);
    let contact = crate::hordes::regles(d).contact_u;
    let fin = a.min(t.depuis + r.poursuite_s);
    (de.max(t.depuis)..=fin).find(|&x| {
        trajets::distance(t.point, f.position_a(x))
            <= contact + r.course_u_s * (x - t.depuis) as f64
    })
}

/// Le prochain pas entre ce groupe et cette flotte, de `de` à `a`.
pub(crate) fn prochain_pas(
    d: &Donnees,
    etat: &EtatBase,
    (n, f): (usize, &Flotte),
    h: &Horde,
    (de, a): (i64, i64),
) -> Option<(i64, Pas)> {
    let r = regles(d);
    let traque = etat
        .traques
        .iter()
        .find(|t| t.horde == h.id && t.flotte == n);
    let Some(t) = traque else {
        return crate::rencontres::contact(f, h, (de, a), r.flair_u, true)
            .map(|x| (x, Pas::Flaire));
    };
    if let Some(x) = rattrape(d, f, t, de, a) {
        return Some((x, Pas::Attrape));
    }
    let fin = t.depuis + r.poursuite_s;
    (fin <= a).then_some((fin.max(de), Pas::Renonce))
}

/// Vrai si cette flotte, dehors, a ce groupe dans son champ de vue.
fn voit(d: &Donnees, etat: &EtatBase, f: &Flotte, h: &Horde, instant: i64) -> bool {
    let vue = crate::veille::detection_u(d, etat, f).max(regles(d).guet_u);
    f.saut.is_none() && trajets::distance(h.ou(instant), f.position_a(instant)) <= vue
}

/// Les groupes que ses flottes repèrent à `instant`, les plus pressants d'abord.
pub fn reperees(d: &Donnees, etat: &EtatBase, instant: i64) -> Vec<Reperee> {
    if etat.tutoriel < TUTO_LIBRE {
        return Vec::new();
    }
    let r = regles(d);
    let base = etat.position(d);
    let mut liste = Vec::new();
    for h in etat
        .hordes
        .iter()
        .filter(|h| h.maraude && h.depart <= instant && instant < h.arrivee)
    {
        if crate::hordes::total(&h.unites) == 0 {
            continue;
        }
        for (n, f) in etat.flottes.iter().enumerate() {
            // Partie le chasser, ou déjà croisé : plus rien à lui apprendre.
            if !a_portee(d, f, base)
                || f.horde == Some(h.id)
                || etat.hordes_croisees.contains(&(h.id, n))
            {
                continue;
            }
            if !voit(d, etat, f, h, instant) {
                continue;
            }
            let traque = etat
                .traques
                .iter()
                .find(|t| t.horde == h.id && t.flotte == n)
                .cloned();
            let contact = match &traque {
                Some(t) => rattrape(d, f, t, instant, i64::MAX),
                None => crate::rencontres::contact(f, h, (instant, h.arrivee), r.flair_u, true)
                    .and_then(|x| {
                        let t = Traque {
                            horde: h.id,
                            flotte: n,
                            depuis: x,
                            point: h.ou(x),
                        };
                        rattrape(d, f, &t, x, i64::MAX)
                    }),
            }
            .filter(|x| x - instant <= r.alerte_s);
            // Arrêtée, elle n'est prévenue que d'un groupe qui vient sur elle.
            if contact.is_none() && f.trajet.is_none() {
                continue;
            }
            liste.push(Reperee {
                flotte: n,
                horde: h.id,
                unites: crate::hordes::total(&h.unites),
                traque: traque.is_some(),
                contact,
            });
        }
    }
    liste.sort_by_key(|x| (x.contact.unwrap_or(i64::MAX), x.flotte, x.horde));
    liste
}

/// Ce qu'une flotte au sol contourne quand elle choisit sa route : les groupes que ses flottes voient, au large (`part` de la
/// distance où ils la rattraperaient). Jamais plus large que ce qui les sépare déjà de son départ ou de son but.
pub(crate) fn obstacles(
    d: &Donnees,
    etat: &EtatBase,
    (depuis, but): (Point, Point),
    instant: i64,
    part: f64,
) -> Vec<(Point, f64)> {
    let r = regles(d);
    let large = (r.flair_u + r.course_u_s * r.poursuite_s as f64) * part;
    etat.hordes
        .iter()
        .filter(|h| h.maraude && h.depart <= instant && instant < h.arrivee)
        .filter(|h| etat.flottes.iter().any(|f| voit(d, etat, f, h, instant)))
        .map(|h| h.ou(instant))
        .map(|p| {
            let libre = trajets::distance(p, depuis).min(trajets::distance(p, but));
            (p, large.min(libre * 0.9))
        })
        .collect()
}

/// Les parts du grand détour essayées l'une après l'autre : la route la plus large que le terrain permet.
pub(crate) const DETOURS: [f64; 3] = [1.0, 0.7, 0.45];

/// `Action::Contourner` : la flotte en route refait son chemin vers le même but, au large des groupes repérés. Refusé si aucune
/// route ne les évite : elle garde la sienne, au colon de changer de cap.
pub fn contourner(
    d: &Donnees,
    etat: &mut EtatBase,
    numero: usize,
    maintenant: i64,
) -> Result<(), Refus> {
    let f = etat
        .flottes
        .get(numero)
        .filter(|f| f.saut.is_none() && !f.survole(d) && !f.en_escorte())
        .ok_or(Refus::DemandeInvalide)?;
    let t = f.trajet.as_ref().ok_or(Refus::DemandeInvalide)?;
    let but = t
        .points
        .last()
        .map(|p| [p[0], p[1]])
        .ok_or(Refus::DemandeInvalide)?;
    let mut essai = etat.clone();
    crate::flottes::refaire(d, &mut essai, numero, but, maintenant)
        .ok_or(Refus::LieuInaccessible)?;
    if reperees(d, &essai, maintenant)
        .iter()
        .any(|v| v.flotte == numero && v.contact.is_some())
    {
        return Err(Refus::AucunDetour);
    }
    *etat = essai;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;
    use crate::flottes::Vaisseau;

    const T: i64 = 1_000;

    /// Un groupe qui marche doucement de [1000, 1000] à [1100, 1000], et une flotte d'un Buggy en `la`.
    fn banc(la: Point) -> EtatBase {
        let d = donnees();
        let mut etat = EtatBase::neuve(T);
        etat.tutoriel = TUTO_LIBRE;
        let mut f = Flotte::vide(la);
        f.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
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
            unites: vec![(genre, 4)],
            bastion: None,
            superviseur: None,
            infra: None,
            essaimage: None,
            base: None,
            vers_moi: false,
            maraude: true,
            mission: None,
            retour: false,
            depart: T - 10_000,
            arrivee: T + 10_000,
            chemin: vec![[1000.0, 1000.0, 0.0], [1100.0, 1000.0, 100.0]],
        }];
        etat
    }

    /// La flotte traverse à cette vitesse (u/s), tout droit vers le nord, à `cote` du groupe.
    fn traverse(etat: &mut EtatBase, cote: f64, vitesse: f64) {
        let (de, long) = ([1050.0 + cote, 1300.0], 600.0);
        etat.flottes[0].position = de;
        etat.flottes[0].trajet = serde_json::from_value(serde_json::json!({
            "points": [[de[0], de[1], 0.0], [de[0], de[1] - long, long]],
            "depart": T,
            "arrivee": T + (long / vitesse) as i64,
        }))
        .ok();
        assert!(etat.flottes[0].trajet.is_some());
    }

    /// À l'arrêt, un groupe qui la sent la rattrape toujours ; en route, elle le distance si elle passe assez loin ou assez
    /// vite. Attaquée, elle ne reprend pas sa course.
    #[test]
    fn un_groupe_court_apres_une_flotte() {
        let d = donnees();
        let mut arretee = banc([1050.0, 1000.0 + regles(d).flair_u - 1.0]);
        crate::temps::avancer_avec(d, &mut arretee, T + 600);
        assert_eq!(arretee.combats.len(), 1);
        assert!(arretee.traques.is_empty());

        let joue = |cote: f64, vitesse: f64| {
            let mut etat = banc([0.0, 0.0]);
            traverse(&mut etat, cote, vitesse);
            // En une fois ou en plusieurs : la même histoire.
            let mut deux = etat.clone();
            crate::temps::avancer_avec(d, &mut etat, T + 1_200);
            for t in (T + 7..=T + 1_200).step_by(11).chain([T + 1_200]) {
                crate::temps::avancer_avec(d, &mut deux, t);
            }
            assert_eq!(etat.rencontres, deux.rencontres);
            etat
        };
        // Tout droit dessus : attaquée, et arrêtée là (ou détruite).
        let prise = joue(0.0, 3.3);
        assert_eq!(prise.combats.len(), 1);
        assert!(prise.flottes[0].trajet.is_none());
        assert!(prise.flottes[0].position[1] > 800.0);
        // Au large : rien. Un peu à côté : la rapide passe, la lente non.
        assert!(joue(regles(d).flair_u + 5.0, 1.0).combats.is_empty());
        assert!(joue(34.0, 3.3).combats.is_empty());
        assert_eq!(joue(34.0, 1.2).combats.len(), 1);
    }

    /// L'alerte vient avant le contact, avec l'heure ; la route refaite passe au large.
    #[test]
    fn la_flotte_est_prevenue() {
        let d = donnees();
        let mut etat = banc([0.0, 0.0]);
        traverse(&mut etat, 0.0, 2.0);
        // À 250 u du groupe : repéré, le contact est encore loin.
        let t = T + 30;
        let vues = reperees(d, &etat, t);
        assert_eq!(vues.len(), 1);
        let dans = vues[0].contact.unwrap() - t;
        assert!((60..=130).contains(&dans), "{dans}");
        assert!(!vues[0].traque);
        let ici = etat.flottes[0].position_a(t);
        assert_eq!(obstacles(d, &etat, (ici, [0.0, 0.0]), t, 1.0).len(), 1);
        // Trop loin : rien.
        assert!(reperees(d, &etat, T).is_empty());
        // Le contact annoncé est le vrai.
        let mut suite = etat.clone();
        crate::temps::avancer_avec(d, &mut suite, T + 1_200);
        assert_eq!(suite.rencontres[0].instant, vues[0].contact.unwrap());
    }

    /// Une promenade part de la couvée, y revient, et reste loin de tout ce qui est habité ; un stock trop petit ne donne rien.
    #[test]
    fn une_promenade_loin_de_tout() {
        for planete in crate::donnees::PLANETES_OUVERTES {
            let d = crate::donnees::donnees_de(planete);
            let r = regles(d);
            let lieux = habites(d, []);
            let mut faites = 0;
            for (k, &maison) in d.carte.ruches.iter().enumerate().step_by(4) {
                let Some((chemin, arrivee)) = promenade(d, &[], maison, &lieux, 1_800_000_000, k)
                else {
                    continue;
                };
                faites += 1;
                let long = trajets::longueur(&chemin);
                assert!(arrivee > 1_800_000_000 && long > 0.0);
                for i in 0..=200 {
                    let p = trajets::point_a(&chemin, long * f64::from(i) / 200.0);
                    let pres = lieux
                        .iter()
                        .map(|&l| trajets::distance(l, p))
                        .fold(f64::INFINITY, f64::min);
                    assert!(pres >= r.ecart_u - 15.0, "{planete} {k} : {pres}");
                }
                let bout = trajets::point_a(&chemin, long);
                assert!(trajets::distance(bout, maison) < 40.0, "{planete} {k}");
            }
            println!("{planete} : {faites} couvées sur {}", d.carte.ruches.len());
            assert!(faites >= 3, "{planete} : {faites}");
        }
        let d = donnees();
        let r = regles(d);
        assert_eq!(nombre(d, r.garde_min, 0, 5), 0);
        for k in 0..50 {
            let n = nombre(d, 500.0, k, 5);
            assert!((r.unites[0]..=r.unites[1]).contains(&n));
            let groupe = composition(d, 1 + k % 5, n);
            assert_eq!(crate::hordes::total(&groupe), n, "{groupe:?}");
        }
    }

    /// Banc (`cargo test --release -p moteur --lib -- --ignored --nocapture banc_des_rencontres`) : `max` groupes dehors, des
    /// Buggys sur de vraies routes de 500 à 1 500 u ; combien en voient un, combien sont attaqués, sans rien faire puis en
    /// contournant à la première alerte.
    #[test]
    #[ignore = "banc de mesure"]
    fn banc_des_rencontres() {
        for planete in crate::donnees::PLANETES_OUVERTES {
            let d = crate::donnees::donnees_de(planete);
            let r = regles(d);
            let lieux = habites(d, []);
            let genre = banc([0.0, 0.0]).hordes[0].unites[0].0.clone();
            let mut hordes = Vec::new();
            for (k, &maison) in d.carte.ruches.iter().enumerate() {
                let depart = 1_000_000 - 600 * k as i64;
                if let Some((chemin, arrivee)) = promenade(d, &[], maison, &lieux, depart, k) {
                    let mut h = banc([0.0, 0.0]).hordes.remove(0);
                    h.id = k as i64 + 1;
                    h.unites = vec![(genre.clone(), 5)];
                    (h.chemin, h.depart, h.arrivee) = (chemin, depart, arrivee);
                    hordes.push(h);
                }
                if hordes.len() == r.max {
                    break;
                }
            }
            let dure = hordes.iter().map(|h| h.arrivee - h.depart).sum::<i64>() as f64
                / hordes.len().max(1) as f64;
            let (mut faits, mut long, mut vus, mut pris, mut pris_au_large) = (0, 0.0, 0, 0, 0);
            for g in 0..400usize {
                let tire = |quoi: &str| crate::flottes::tirage(g as i64, quoi, g) / 100.0;
                let de = d.carte.superviseurs[g % d.carte.superviseurs.len()];
                let angle = tire("cap") * std::f64::consts::TAU;
                let loin = 400.0 + 800.0 * tire("loin");
                let but =
                    trajets::ramener([de[0] + loin * angle.cos(), de[1] + loin * angle.sin()]);
                let mut etat = banc(de);
                etat.calcule_le = 1_000_000;
                etat.hordes = Vec::new();
                etat.flottes[0].soute.insert("carburant".into(), 1000.0);
                let aller = crate::actions::Action::Deplacer {
                    flotte: 0,
                    x: but[0],
                    y: but[1],
                };
                if crate::actions::jouer_avec(d, &mut etat, &aller, 1_000_000).is_err() {
                    continue;
                }
                let Some(t) = etat.flottes[0].trajet.clone() else {
                    continue;
                };
                faits += 1;
                long += t.points.last().map_or(0.0, |p| p[2]);
                etat.hordes = hordes.clone();
                let jouer = |mut etat: EtatBase, evite: bool| {
                    let mut vu = false;
                    let mut x = 1_000_000;
                    while x < t.arrivee + 60 && etat.combats.is_empty() {
                        x += 10;
                        crate::temps::avancer_avec(d, &mut etat, x);
                        if reperees(d, &etat, x)
                            .iter()
                            .any(|v| v.contact.is_some() && !v.traque)
                        {
                            if evite && !vu {
                                let _ = contourner(d, &mut etat, 0, x);
                            }
                            vu = true;
                        }
                    }
                    (vu, !etat.rencontres.is_empty())
                };
                let (vu, attaque) = jouer(etat.clone(), false);
                vus += usize::from(vu);
                pris += usize::from(attaque);
                if vu {
                    pris_au_large += usize::from(jouer(etat, true).1);
                }
            }
            println!(
                "{planete} : {} groupes, dehors {:.1} h ; {faits} trajets de {:.0} u : {vus} alertes, {pris} attaqués, {pris_au_large} après avoir contourné",
                hordes.len(), dure / 3600.0, long / f64::from(faits.max(1))
            );
        }
    }
}
