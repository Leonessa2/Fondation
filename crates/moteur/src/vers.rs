//! Les vers des sables (BIBLE §14, repris par Preda le 07/12, D820 : « le ver a pour fonction de poursuivre les
//! unités au sol et de les mettre à 0 % s'il les attrape ; il avance discrètement, on ne le repère qu'avec des
//! vibrations en vue K42 ; quand il sort, il a une grosse zone et se dirige vers les flottes terrestres ; c'est
//! inspiré de Dune »).
//!
//! Un ver naît comme un danger de la carte (la sorte « vers », D615), mais sous terre : il erre lentement autour
//! de sa place, sans zone ni effet. Une flotte au sol **qui roule** et passe à moins de `flair_u` le fait surgir :
//! il fonce sur elle, plus vite qu'elle, sur une distance limitée. S'il l'attrape, tous ses véhicules tombent à
//! 0 %, la soute est perdue et la flotte rentre à la base (comme une flotte à bout au combat, D40). Une flotte qui
//! s'arrête, ou qui le distance, le sème. Ce qui vole ne l'attire pas.
//!
//! Tout se calcule au départ de la flotte, comme les dangers traversés (D615) : les vers sont tirés au sort, on
//! sait où ils seront pendant tout le trajet.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::dangers::Danger;
use crate::donnees::{Donnees, Point};
use crate::flottes::{tirage, Trajet};
use crate::trajets;

/// Les vers des sables (D820). PROVISOIRE (Q-K95).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesVer {
    /// La sorte de danger qui fait naître les vers.
    pub sorte: String,
    /// Sous terre : il erre jusqu'à `errance_u` de sa place, un tour en `errance_s` secondes.
    pub errance_u: f64,
    #[ts(type = "number")]
    pub errance_s: i64,
    /// Il sent une flotte au sol qui roule à cette distance, et surgit.
    pub flair_u: f64,
    /// Surgi, il va `vitesse_x` fois plus vite que la flotte qu'il chasse, sur `chasse_u` au plus.
    pub vitesse_x: f64,
    pub chasse_u: f64,
    /// Il l'attrape à cette distance.
    pub prise_u: f64,
    /// La grande zone qu'il soulève quand il est sorti (le dessin).
    pub rayon_surgi_u: f64,
    /// Un ver qui surgit prévient les bases à moins de `alerte_u` (D828).
    pub alerte_u: f64,
    /// D1131 : la flotte chassée sent le sol vibrer tant de secondes avant qu'il surgisse.
    #[serde(default)]
    #[ts(type = "number")]
    pub teaser_s: i64,
}

/// D1131 : les vibrations à noter au Canal Radio entre `depuis` et `maintenant` : (instant, flotte) pour chaque ver qui
/// va surgir derrière une flotte du colon dans `teaser_s` secondes.
pub fn vibrations(
    d: &Donnees,
    etat: &crate::etat::EtatBase,
    depuis: i64,
    maintenant: i64,
) -> Vec<(i64, usize)> {
    let Some(r) = regles(d) else {
        return Vec::new();
    };
    let mut liste = Vec::new();
    for (n, f) in etat.flottes.iter().enumerate() {
        let Some(tr) = f.trajet.as_ref() else {
            continue;
        };
        for c in &tr.vers {
            let quand = (c.debut() as i64 - r.teaser_s).max(tr.depart + 1);
            if quand > depuis && quand <= maintenant {
                liste.push((quand, n));
            }
        }
    }
    liste
}

/// Un ver surgi qui chasse une flotte : où il va, de sa sortie jusqu'à la prise ou jusqu'à ce qu'il replonge.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ChasseVer {
    /// Le danger d'où il vient.
    pub ver: String,
    /// Ses positions : [x, y, instant (secondes)], de sa sortie à la fin de la chasse.
    pub chemin: Vec<[f64; 3]>,
    /// Il attrape la flotte à la fin de son chemin.
    pub prise: bool,
}

impl ChasseVer {
    pub fn debut(&self) -> f64 {
        self.chemin.first().map_or(0.0, |p| p[2])
    }

    pub fn fin(&self) -> f64 {
        self.chemin.last().map_or(0.0, |p| p[2])
    }

    /// Où est le ver à cet instant, s'il est sorti.
    pub fn position(&self, t: f64) -> Option<Point> {
        if t < self.debut() || t > self.fin() {
            return None;
        }
        let i = self.chemin.partition_point(|p| p[2] <= t).max(1);
        let (a, b) = (
            self.chemin[i - 1],
            self.chemin[i.min(self.chemin.len() - 1)],
        );
        let k = if b[2] > a[2] {
            (t - a[2]) / (b[2] - a[2])
        } else {
            0.0
        };
        Some([a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k])
    }
}

/// Un ver sur la carte, pour le dessin : sous terre (des vibrations) ou sorti (une grande zone).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VerVu {
    pub id: String,
    pub point: Point,
    pub surgi: bool,
    /// D1173 (Preda, 17/12, Q-K213 : « les tremblements doivent se voir sur la carte ») : il va surgir derrière une
    /// flotte du colon dans moins de `teaser_s` secondes : le sol tremble autour d'elle, ici (à tous les zooms).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "[number, number]")]
    pub tremble: Option<Point>,
}

/// Les règles, si la planète a des vers.
fn regles(d: &Donnees) -> Option<&ReglesVer> {
    d.dangers.ver.as_ref()
}

/// Vrai si ce danger est un ver.
pub fn est_ver(d: &Donnees, g: &Danger) -> bool {
    regles(d).is_some_and(|r| r.sorte == g.sorte)
}

/// Où est un ver sous terre à l'instant `t` : il erre autour de sa place.
pub fn sous_terre(d: &Donnees, g: &Danger, t: i64) -> Point {
    let Some(r) = regles(d) else {
        return g.point;
    };
    let tour = std::f64::consts::TAU * (t - g.debut) as f64 / r.errance_s.max(1) as f64;
    let (p1, p2) = (
        tirage(g.debut, &g.id, 1) / 100.0 * std::f64::consts::TAU,
        tirage(g.debut, &g.id, 2) / 100.0 * std::f64::consts::TAU,
    );
    [
        g.point[0] + r.errance_u * (tour + p1).sin(),
        g.point[1] + r.errance_u * 0.7 * (tour * 1.3 + p2).sin(),
    ]
}

/// Les vers de la carte à l'instant `t` : sous terre, ou sortis pour chasser une des flottes du colon.
pub fn vus(d: &Donnees, etat: &crate::etat::EtatBase, t: i64) -> Vec<VerVu> {
    if etat.tutoriel < crate::etat::TUTO_LIBRE {
        return Vec::new();
    }
    let chasses: Vec<(&crate::flottes::Flotte, &ChasseVer)> = etat
        .flottes
        .iter()
        .filter_map(|f| f.trajet.as_ref().map(|tr| (f, tr)))
        .flat_map(|(f, tr)| tr.vers.iter().map(move |c| (f, c)))
        .collect();
    let teaser = regles(d).map_or(0, |r| r.teaser_s);
    crate::dangers::actifs(d, t)
        .into_iter()
        .filter(|g| est_ver(d, g))
        .map(|g| {
            let sorti = chasses
                .iter()
                .filter(|(_, c)| c.ver == g.id)
                .find_map(|(_, c)| c.position(t as f64));
            // D1173 : le sol tremble autour de la flotte qu'il va chasser, dans les secondes d'avant.
            let tremble = chasses
                .iter()
                .filter(|(_, c)| c.ver == g.id && sorti.is_none())
                .find(|(_, c)| {
                    let surgit = c.debut() as i64;
                    t >= surgit - teaser && t < surgit
                })
                .map(|(f, _)| f.position_a(t));
            VerVu {
                id: g.id.clone(),
                point: sorti.unwrap_or_else(|| sous_terre(d, &g, t)),
                surgi: sorti.is_some(),
                tremble,
            }
        })
        .collect()
}

/// Les chasses des vers sur ce trajet d'une flotte au sol qui roule à `vitesse` (unités par seconde). La première
/// prise arrête la flotte là ; les chasses d'après n'ont pas lieu.
/// Les Superviseurs actionnés par le projet de la Capitale (D828) les gardent sous terre jusqu'à `repousse`.
pub fn chasser(d: &Donnees, trajet: &mut Trajet, vitesse: f64, repousse: Option<i64>) {
    let Some(r) = regles(d) else {
        return;
    };
    let Some(fin) = trajet.fin() else {
        return;
    };
    if vitesse <= 0.0 || fin <= trajet.depart {
        return;
    }
    let vers: Vec<Danger> = crate::dangers::entre(d, trajet.depart, fin)
        .into_iter()
        .filter(|g| g.sorte == r.sorte)
        .collect();
    if vers.is_empty() {
        return;
    }
    // Un pas de temps assez fin pour ne pas sauter par-dessus le flair ni la prise.
    let dt = (r.prise_u / (vitesse * (1.0 + r.vitesse_x))).clamp(0.5, 20.0);
    let ou = |t: f64| trajets::point_a(&trajet.points, trajet.parcouru(t));
    let mut chasses: Vec<ChasseVer> = Vec::new();
    for g in &vers {
        // Sous terre, il attend qu'une flotte passe à portée.
        let debut = trajet.depart.max(g.debut) as f64;
        let fin_ver = (fin.min(g.fin)) as f64;
        let mut t = debut;
        let mut sortie = None;
        while t <= fin_ver {
            let w = sous_terre(d, g, t.round() as i64);
            if trajets::distance(w, ou(t)) <= r.flair_u && !repousse_ici(d, repousse, w, t) {
                sortie = Some((t, w));
                break;
            }
            t += dt;
        }
        let Some((t0, mut w)) = sortie else {
            continue;
        };
        // Surgi : il fonce sur la flotte, jusqu'à la prendre, ou jusqu'à ce qu'elle s'arrête ou le distance.
        let mut chemin = vec![[w[0], w[1], t0]];
        let (mut fait, mut t, mut prise) = (0.0, t0, false);
        let pas = vitesse * r.vitesse_x * dt;
        while t < fin as f64 && fait < r.chasse_u {
            t = (t + dt).min(fin as f64);
            let cible = ou(t);
            let ecart = trajets::distance(w, cible);
            let avance = pas.min(ecart).min(r.chasse_u - fait);
            if ecart > 0.0 {
                w = [
                    w[0] + (cible[0] - w[0]) * avance / ecart,
                    w[1] + (cible[1] - w[1]) * avance / ecart,
                ];
            }
            fait += avance;
            chemin.push([w[0], w[1], t]);
            if trajets::distance(w, cible) <= r.prise_u {
                prise = true;
                break;
            }
        }
        chasses.push(ChasseVer {
            ver: g.id.clone(),
            chemin,
            prise,
        });
    }
    // La première prise arrête tout : la flotte reste là, les chasses qui commencent après n'ont pas lieu.
    let premiere = chasses
        .iter()
        .filter(|c| c.prise)
        .map(ChasseVer::fin)
        .min_by(f64::total_cmp);
    if let Some(t) = premiere {
        chasses.retain(|c| c.debut() <= t && (!c.prise || c.fin() <= t));
        for c in &mut chasses {
            if c.fin() > t {
                c.chemin.retain(|p| p[2] <= t);
            }
        }
        trajet.barrage = Some(trajet.parcouru(t));
        trajet.maree = None;
    }
    chasses.sort_by(|a, b| a.debut().total_cmp(&b.debut()));
    trajet.vers = chasses;
}

/// D828 : à l'instant `t`, les Superviseurs repoussent les vers jusqu'à `repousse` ; aucun ne surgit dans leur
/// rayon.
pub fn repousse_ici(d: &Donnees, repousse: Option<i64>, w: Point, t: f64) -> bool {
    repousse.is_some_and(|fin| t < fin as f64)
        && !crate::superviseurs::couvrent(d, &d.flottes.combat.sabotage, w).is_empty()
}

/// La flotte a été attrapée par un ver à la fin de son trajet.
pub fn attrapee(trajet: &Trajet) -> bool {
    trajet.vers.iter().any(|c| c.prise)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    /// Un trajet tout droit de `a` à `b`, à 10 unités par seconde.
    fn tout_droit(a: Point, b: Point, depart: i64) -> Trajet {
        let l = trajets::distance(a, b);
        Trajet {
            points: vec![[a[0], a[1], 0.0], [b[0], b[1], l]],
            depart,
            arrivee: depart + (l / 10.0).ceil() as i64,
            barrage: None,
            attaque: None,
            front: None,
            vers: Vec::new(),
            equipe: Vec::new(),
            elan: None,
            elans: Vec::new(),
            marche_u: 0.0,
            dangers: Vec::new(),
            carburant: None,
            maree: None,
        }
    }

    /// Un ver de la carte, et un instant où il est sous terre.
    fn un_ver() -> (Danger, i64) {
        let d = donnees();
        (0..2000)
            .flat_map(|k| {
                crate::dangers::actifs(d, k * 21_600)
                    .into_iter()
                    .map(move |g| (g, k * 21_600))
            })
            .find(|(g, t)| {
                let (l, h) = trajets::taille();
                let centre = g.point[0] > l * 0.3
                    && g.point[0] < l * 0.7
                    && g.point[1] > h * 0.3
                    && g.point[1] < h * 0.7;
                est_ver(d, g) && centre && g.fin - t > 3600
            })
            .expect("un ver")
    }

    /// D820 : droit sur le ver, la flotte est prise et s'arrête là ; loin de lui, rien.
    #[test]
    fn le_ver_attrape_ce_qui_roule_vers_lui() {
        let d = donnees();
        let r = d.dangers.ver.as_ref().unwrap();
        let (g, t) = un_ver();
        let w = sous_terre(d, &g, t);
        let mut droit = tout_droit(
            [w[0] - 3.0 * r.flair_u, w[1]],
            [w[0] + 3.0 * r.flair_u, w[1]],
            t,
        );
        chasser(d, &mut droit, 10.0, None);
        assert_eq!(droit.vers.len(), 1, "{:?}", droit.vers);
        assert!(attrapee(&droit));
        let fin = droit.fin().expect("arrêtée par le ver");
        assert!(fin < droit.arrivee);
        assert!((droit.vers[0].fin() - fin as f64).abs() <= 1.0);
        // Le ver est sorti : on le voit là où il chasse.
        assert!(droit.vers[0]
            .position(droit.vers[0].debut() + 1.0)
            .is_some());
        // Loin de lui, il ne sort pas.
        let loin = 3.0 * r.flair_u + 2.0 * r.errance_u;
        let mut ailleurs = tout_droit([w[0] - loin, w[1] + loin], [w[0] + loin, w[1] + loin], t);
        chasser(d, &mut ailleurs, 10.0, None);
        assert!(ailleurs.vers.iter().all(|c| c.ver != g.id));
        // D1131 : le sol vibre sous la flotte teaser_s secondes avant qu'il surgisse, une fois.
        let mut etat = crate::etat::EtatBase::neuve(t);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        let mut f =
            crate::flottes::Flotte::vide(droit.points[0].map(|_| 0.0)[..2].try_into().unwrap());
        f.trajet = Some(droit.clone());
        etat.flottes = vec![f];
        let surgit = droit.vers[0].debut() as i64;
        let v = vibrations(d, &etat, t, surgit);
        assert_eq!(v, vec![((surgit - r.teaser_s).max(t + 1), 0)]);
        assert!(vibrations(d, &etat, surgit, surgit + 600).is_empty());
        // D1173 (Q-K213) : pendant ces secondes, le sol tremble sur la carte autour de la flotte ; plus avant, rien.
        let quand = (surgit - r.teaser_s / 2).max(t + 1);
        let vu = vus(d, &etat, quand);
        let ce_ver = vu.iter().find(|v| v.id == droit.vers[0].ver).unwrap();
        assert_eq!(ce_ver.tremble, Some(etat.flottes[0].position_a(quand)));
        if surgit - r.teaser_s - 10 > t {
            let avant = vus(d, &etat, surgit - r.teaser_s - 10);
            assert!(avant.iter().all(|v| v.tremble.is_none()));
        }
    }

    /// D820 : une flotte qui file à l'opposé, au bord de son flair, le distance : il replonge.
    #[test]
    fn on_seme_le_ver_en_s_eloignant() {
        let d = donnees();
        let r = d.dangers.ver.as_ref().unwrap();
        let (g, t) = un_ver();
        let w = sous_terre(d, &g, t);
        let bord = r.flair_u * 0.95;
        let mut fuite = tout_droit(
            [w[0] + bord, w[1]],
            [w[0] + bord + 3.0 * r.chasse_u, w[1]],
            t,
        );
        chasser(d, &mut fuite, 10.0, None);
        let c = fuite.vers.iter().find(|c| c.ver == g.id).expect("il sort");
        assert!(!c.prise);
        // (Un autre ver, plus loin sur la route, peut l'attraper : seul celui-ci compte ici.)
        if fuite.vers.iter().all(|c| !c.prise) {
            assert_eq!(fuite.fin(), Some(fuite.arrivee));
        }
    }

    /// D828 : pendant le projet de la Capitale, rien ne surgit dans le rayon d'un Superviseur ; après, si.
    #[test]
    fn les_superviseurs_repoussent_les_vers() {
        let d = donnees();
        let s = d.carte.superviseurs[0];
        assert!(repousse_ici(d, Some(100), s, 50.0));
        assert!(!repousse_ici(d, Some(100), s, 150.0));
        assert!(!repousse_ici(d, None, s, 50.0));
        let (l, h) = trajets::taille();
        let loin = (0..400)
            .map(|k| [l * f64::from(k % 20) / 20.0, h * f64::from(k / 20) / 20.0])
            .find(|p| crate::superviseurs::couvrent(d, &d.flottes.combat.sabotage, *p).is_empty());
        if let Some(p) = loin {
            assert!(!repousse_ici(d, Some(100), p, 50.0));
        }
    }
}
