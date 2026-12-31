//! D1870 (Preda, 26/12 : « les spots de la cartographe, les sauvetages et les camps, privés pour une durée puis publics si pas
//! réalisés ») : les camps de bandits et les appels de détresse naissent pour un colon, autour de sa base, un par période.
//! Lui seul les voit pendant `prive_s` ; ensuite, comme les trouvailles de Savanah (D631), tous ceux de sa planète.
//! Les règles sont dans `donnees/evenements.toml` (`[appels]`, et `prive_s` de chaque sorte).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::{Donnees, Point};
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::evenements::{Butin, SorteEvenement};
use crate::flottes::tirage;
use crate::interet::PointInteret;
use crate::trajets;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesAppels {
    /// Un camp ou un appel de détresse par période (secondes), pour chaque colon.
    #[ts(type = "number")]
    pub periode_s: i64,
    /// Pas de nouveau tant que le colon en a autant sur la carte.
    pub max: usize,
    /// À quelle distance de sa base, en unités : au plus près, au plus loin.
    pub loin_u: [f64; 2],
    /// D1878 : un camp qui a tenu s'en va au bout de ce temps : de quoi l'attaquer une seconde fois.
    #[ts(type = "number")]
    pub repasse_s: i64,
}

/// Leurs numéros ne croisent pas ceux des trouvailles de Savanah, que des badges comptent.
const PREMIER_NUMERO: u32 = 1_000_000;

/// Le numéro du prochain camp, appel ou point de quête de cette base.
pub(crate) fn numero(etat: &mut EtatBase) -> u32 {
    etat.appels_vus += 1;
    PREMIER_NUMERO + etat.appels_vus
}

/// La sorte d'événement de ce point, si c'en est un (un camp, un sauvetage).
pub fn sorte<'a>(d: &'a Donnees, point: &PointInteret) -> Option<&'a SorteEvenement> {
    d.evenements.sortes.iter().find(|s| s.id == point.sorte)
}

/// Un endroit à cette distance de la base, qu'une flotte au sol atteint à toutes les marées entre `de` et `a` ; seize
/// directions à partir de `tour`, puis plus près.
pub(crate) fn place(
    d: &Donnees,
    etat: &EtatBase,
    loin: f64,
    tour: f64,
    (de, a): (i64, i64),
) -> Option<Point> {
    let base = etat.position(d);
    [1.0, 0.75, 0.5].iter().find_map(|k| {
        (0..16).find_map(|j| {
            let angle = (tour + f64::from(j) / 16.0) * std::f64::consts::TAU;
            let p = trajets::ramener([
                base[0] + k * loin * angle.cos(),
                base[1] + k * loin * angle.sin(),
            ]);
            let libre = etat
                .points_interet
                .iter()
                .all(|x| trajets::distance(x.point, p) > 40.0);
            (libre
                && trajets::distance(base, p) > 0.4 * loin
                && crate::evenements::toujours_relies(d.rang_planete(), base, p, de, a))
            .then_some(p)
        })
    })
}

/// Fait naître les camps et les appels de ce colon entre `depuis` (exclu) et `maintenant`. Après une absence, seuls ceux qui
/// durent encore. Le tirage est le même pour un même colon et une même période.
pub fn naitre(d: &Donnees, etat: &mut EtatBase, depuis: i64, maintenant: i64) {
    let r = &d.evenements.appels;
    let sortes: Vec<&SorteEvenement> = d
        .evenements
        .sortes
        .iter()
        .filter(|s| s.prive_s > 0 && s.poids > 0.0)
        .collect();
    let (Some(plus_long), true) = (
        sortes.iter().map(|s| s.duree_s).max(),
        etat.tutoriel >= TUTO_LIBRE && r.periode_s > 0 && maintenant > depuis,
    ) else {
        return;
    };
    let cle = format!("appel:{}:{}", etat.planete, etat.emplacement);
    let premiere = depuis.max(maintenant - plus_long).div_euclid(r.periode_s);
    for periode in premiere..=maintenant.div_euclid(r.periode_s) {
        let tire = |n: usize| tirage(periode, &cle, n) / 100.0;
        let debut = periode * r.periode_s + (tire(0) * r.periode_s as f64) as i64;
        if debut <= depuis || debut > maintenant {
            continue;
        }
        let sortes: Vec<&SorteEvenement> = sortes
            .iter()
            .copied()
            .filter(|s| crate::ouvrages::pour_lui(d, etat, s))
            .collect();
        let Some(&premiere) = sortes.first() else {
            continue;
        };
        let mut reste = tire(1) * sortes.iter().map(|s| s.poids).sum::<f64>();
        let sorte = sortes
            .iter()
            .find(|s| {
                reste -= s.poids;
                reste < 0.0
            })
            .copied()
            .unwrap_or(premiere);
        let fin = debut + sorte.duree_s;
        let siens = etat
            .points_interet
            .iter()
            .filter(|p| p.quete.is_none() && p.expire > debut)
            .filter(|p| self::sorte(d, p).is_some_and(|s| s.poids > 0.0))
            .count();
        if fin <= maintenant || siens >= r.max {
            continue;
        }
        let loin = r.loin_u[0] + tire(2) * (r.loin_u[1] - r.loin_u[0]);
        let Some(point) = place(d, etat, loin, tire(3), (debut, fin)) else {
            continue;
        };
        let course = if sorte.course_marge > 0.0 {
            let c = crate::ouvrages::course(d, etat, sorte, point, (debut, fin), tire(4));
            if c.is_none() {
                continue;
            }
            c
        } else {
            None
        };
        let contenu = crate::ouvrages::contenu(d, etat, sorte);
        let numero = numero(etat);
        etat.points_interet.push(PointInteret {
            numero,
            sorte: sorte.id.clone(),
            point,
            equipier: String::new(),
            expire: fin,
            repere: debut,
            contenu,
            tempete: None,
            prive: false,
            quete: None,
            course,
            entame: None,
        });
        let note = crate::journal::Evenement::Annonce {
            sorte: sorte.id.clone(),
            point,
        };
        crate::journal::noter(etat, debut, note);
    }
}

/// Récupère un point avec une flotte arrêtée dessus : le sien, ou celui d'un autre colon devenu public. Un camp se prend au
/// combat : faux si la flotte a perdu, et le point reste. D1873 : faux aussi tant qu'un filon n'est pas à sec.
pub fn recuperer(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: usize,
    point: &mut PointInteret,
) -> Result<bool, Refus> {
    let Some(sorte) = sorte(d, point) else {
        crate::actions::recuperer_dans(d, etat, flotte, point)?;
        return Ok(true);
    };
    if !sorte.minerais.is_empty() {
        return crate::ouvrages::extraire(d, etat, flotte, point, sorte);
    }
    if point.course.is_some() {
        crate::ouvrages::prendre_course(d, etat, flotte, point, sorte)?;
        return Ok(true);
    }
    if !sorte.besoin.is_empty() {
        crate::ouvrages::ravitailler(d, etat, flotte, point, sorte)?;
        return Ok(true);
    }
    let butin = Butin {
        id: format!("{}-{}", point.sorte, point.numero),
        sorte: point.sorte.clone(),
        point: point.point,
        centre: point.point,
        debut: point.repere,
        fin: point.expire,
        haltes: Vec::new(),
        contenu: point.contenu(d),
    };
    let etape = crate::quetes::etape_du_point(d, point);
    let mut force = point.entame.unwrap_or(1.0);
    let pris = crate::evenements::ramasser_avec(d, etat, flotte, &butin, etape, &mut force)?;
    // D1878 : le camp d'une quête attend ; un autre laisse une seconde chance, puis s'en va.
    if !pris && sorte.prive_s > 0 && point.quete.is_none() {
        let instant = etat.calcule_le;
        let fin = match point.entame {
            None => instant + d.evenements.appels.repasse_s,
            Some(_) => instant,
        };
        point.expire = point.expire.min(fin);
        point.entame = Some(force);
    }
    Ok(pris)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::{donnees, donnees_de, PLANETES_OUVERTES};

    fn libre(t: i64) -> EtatBase {
        let mut etat = EtatBase::neuve(t);
        etat.tutoriel = TUTO_LIBRE;
        etat
    }

    /// Les siens : privés d'abord, publics ensuite, jamais plus que le maximum ; le même tirage en un morceau ou en dix.
    #[test]
    fn les_appels_sont_prives_puis_publics() {
        let t = 1_800_000_000;
        for planete in PLANETES_OUVERTES {
            let d = donnees_de(planete);
            let mut etat = libre(t);
            etat.planete = planete.to_string();
            let mut vus = 0;
            for h in 1..=48 {
                let (a, b) = (t + (h - 1) * 1800, t + h * 1800);
                crate::interet::expirer(&mut etat, b);
                let mut coupe = etat.clone();
                naitre(d, &mut etat, a, b);
                (0..10).for_each(|k| naitre(d, &mut coupe, a + k * 180, a + (k + 1) * 180));
                assert_eq!(etat.points_interet, coupe.points_interet);
                assert!(etat.points_interet.len() <= d.evenements.appels.max);
                for p in &etat.points_interet {
                    let prive_s = sorte(d, p).unwrap().prive_s;
                    assert!(!p.public(d, p.repere + prive_s - 1));
                    assert!(p.public(d, p.repere + prive_s));
                    assert!(!p.public(d, p.expire));
                }
                vus = etat.appels_vus;
            }
            assert!(vus >= 12, "{planete} : {vus} en un jour");
        }
    }

    /// Rien pendant la prise en main, rien de périmé au retour d'une longue absence.
    #[test]
    fn rien_avant_le_jeu_libre_ni_de_perime() {
        let d = donnees();
        let t = 1_800_000_000;
        let mut etat = EtatBase::neuve(t);
        etat.tutoriel = TUTO_LIBRE - 1;
        naitre(d, &mut etat, t, t + 86_400);
        assert!(etat.points_interet.is_empty());
        etat.tutoriel = TUTO_LIBRE;
        naitre(d, &mut etat, t, t + 30 * 86_400);
        assert!(etat.points_interet.len() <= d.evenements.appels.max);
        assert!(etat
            .points_interet
            .iter()
            .all(|p| p.expire > t + 30 * 86_400));
    }

    /// D1878 : un camp qui tient garde ses pertes et reste une minute : une deuxième flotte peut finir. Après elle, il s'en va.
    #[test]
    fn un_camp_laisse_une_seconde_chance() {
        use crate::flottes::{Flotte, Vaisseau};
        let d = donnees();
        let t = 1_800_000_000;
        let mut etat = libre(t);
        etat.batiments
            .get_mut(&crate::types::IdBatiment::Commandement)
            .unwrap()
            .niveau = 55;
        let ici = place(d, &etat, 120.0, 0.0, (t, t + 5400)).unwrap();
        let fox = || {
            let mut v = Vaisseau::d_usine(d, "buggy");
            let mw = [("cellule_energie".to_string(), 3.0)].into();
            v.contenus.insert("veh_generateur".into(), mw);
            v.equipements.push("veh_combat".into());
            let tourelles = [(crate::armes::objet("percante", 1), 2.0)].into();
            v.contenus.insert("veh_combat".into(), tourelles);
            v
        };
        let mut flotte = Flotte::vide(ici);
        flotte.vaisseaux = vec![fox(), fox(), fox(), fox()];
        flotte.soute.insert("munitions_percante".into(), 200.0);
        etat.flottes = vec![flotte.clone(), flotte];
        let mut point = PointInteret {
            numero: 7,
            sorte: "bandits".into(),
            point: ici,
            equipier: String::new(),
            expire: t + 5400,
            repere: t,
            contenu: std::collections::BTreeMap::from([("ferraille".to_string(), 60.0)]),
            tempete: None,
            prive: false,
            quete: None,
            course: None,
            entame: None,
        };
        assert_eq!(recuperer(d, &mut etat, 0, &mut point), Ok(false));
        assert_eq!(point.expire, t + 60);
        let reste = point.entame.unwrap();
        assert!(reste > 0.0 && reste < 1.0, "{reste}");
        // La deuxième, contre un camp presque à terre : elle finit le travail.
        let mut fini = etat.clone();
        let mut use_ = point.clone();
        use_.entame = Some(0.02);
        assert_eq!(recuperer(d, &mut fini, 1, &mut use_), Ok(true));
        // Trop faible elle aussi : il s'en va tout de suite.
        etat.flottes[1].vaisseaux.truncate(1);
        point.entame = Some(1.0);
        assert_eq!(recuperer(d, &mut etat, 1, &mut point), Ok(false));
        assert_eq!(point.expire, t);
    }
}
