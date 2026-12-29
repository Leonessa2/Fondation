//! D1837 à D1839 (Preda, 24/12 : « il faut que les Raiders puissent avoir un module détecteur de radar dans leurs flottes,
//! pour voir dans le champ de vision le périmètre des Superviseurs et les couloirs où ils ont le plus de chance de naviguer
//! sans être détectés », « que les Supports aient un outil similaire, mais dans leur bâtiment Support à leur colonie, pour
//! voir l'ensemble de la carte », « les Supports doivent avoir des radars plus puissants »).
//!
//! - **Le détecteur** (D1837) : un objet de l'Atelier d'un véhicule, réservé aux Raiders. Autour de la flotte, il montre ce
//!   que les Superviseurs voient vraiment (leur rayon moins ce que cachent le relief et, au sol, la forêt dense). Il ne dit
//!   rien des plateformes du Support : elles restent le piège du défenseur.
//! - **La veille** (D1838) : le bâtiment Radar d'un Support montre la même carte pour toute sa planète.
//! - **La portée** (D1839) : les radars d'un Support portent plus loin, et plus encore avec le niveau de ce bâtiment.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::{Article, Donnees, FicheObjet, Point};
use crate::etat::EtatBase;
use crate::flottes::{Flotte, RADAR};
use crate::metiers::est;
use crate::routes::Regards;
use crate::trajets;
use crate::types::{IdBatiment, Ligue};

/// D1837 : un détecteur de radar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct DetecteurRadar {
    pub id: String,
    /// Autour de la flotte, jusqu'où il montre ce que voient les Superviseurs.
    pub portee_u: f64,
    pub poids_kg: f64,
    pub achat: f64,
}

/// D1839 : la portée des radars d'un Support, en fois celle des autres.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesRadarSupport {
    /// Sans bâtiment Radar.
    pub portee_x: f64,
    /// En plus par niveau de son bâtiment Radar.
    pub portee_par_niveau: f64,
    pub portee_max_x: f64,
}

/// Les détecteurs deviennent des objets vendus aux seuls Raiders, par la compagnie des tourelles, comme les Radars.
pub(crate) fn deployer(d: &mut Donnees) {
    let compagnie = d.flottes.tourelles.compagnie.clone();
    let rachat = d.flottes.tourelles.rachat_pct;
    for r in d.metiers.raider.detecteurs.clone() {
        d.objets.objets.push(FicheObjet {
            id: r.id.clone(),
            categorie: "defense".into(),
            vrac: false,
            poids_kg: r.poids_kg,
            liquide: false,
        });
        d.metropole.articles.push(Article {
            objet: r.id,
            compagnie: compagnie.clone(),
            ligue: Some(Ligue::Raider),
            aussi: Vec::new(),
            achat: Some(r.achat),
            vente: None,
            valeur: Some((r.achat * rachat / 100.0).round()),
            secours: false,
        });
    }
}

/// D1839 : ce que multiplie la portée des radars d'un Support dont le bâtiment Radar est à ce niveau (0 : il n'en a pas).
pub fn portee_au_niveau(d: &Donnees, niveau: u32) -> f64 {
    let r = &d.metiers.support.radar;
    (r.portee_x + r.portee_par_niveau * f64::from(niveau)).min(r.portee_max_x)
}

/// D1839 : ce que multiplie la portée des radars de ce colon : ceux de son Périmètre, de ses véhicules et de ses plateformes.
pub fn portee_x(d: &Donnees, etat: &EtatBase) -> f64 {
    if !est(etat, Ligue::Support) {
        return 1.0;
    }
    let niveau = if etat.connecte(IdBatiment::Radar) {
        etat.niveau(IdBatiment::Radar)
    } else {
        0
    };
    portee_au_niveau(d, niveau)
}

/// D851, D1839 : le rayon où cette flotte voit passer une flotte ennemie : le sien, plus grand si un Support y a un radar
/// (dans un Atelier, ou une station radar déployée).
pub fn detection_u(d: &Donnees, etat: &EtatBase, flotte: &Flotte) -> f64 {
    let rayon = flotte.detection_u(d);
    if flotte.detecte() || flotte.deployee {
        rayon * portee_x(d, etat)
    } else {
        rayon
    }
}

/// D1837 : le meilleur détecteur que cette flotte porte dans un Atelier, si le colon est Raider.
pub fn detecteur<'a>(
    d: &'a Donnees,
    etat: &EtatBase,
    flotte: &Flotte,
) -> Option<&'a DetecteurRadar> {
    if !est(etat, Ligue::Raider) {
        return None;
    }
    let porte = |id: &str| {
        flotte.vaisseaux.iter().any(|v| {
            v.equipements.iter().any(|e| e == RADAR)
                && v.contenus
                    .get(RADAR)
                    .and_then(|c| c.get(id))
                    .is_some_and(|q| *q >= 1.0 - 1e-9)
        })
    };
    d.metiers
        .raider
        .detecteurs
        .iter()
        .filter(|r| porte(&r.id))
        .max_by(|a, b| a.portee_u.total_cmp(&b.portee_u))
}

/// D1837 : où se trouve cette flotte sur la planète `ici`, à `instant` : en escale à une Métropole, ou en route vers sa cible.
pub fn lieu_sur(d: &Donnees, ici: &Donnees, flotte: &Flotte, instant: i64) -> Option<Point> {
    let saut = flotte.saut.as_ref()?;
    if saut.retour
        || saut.arrivee > instant
        || d.planete_de_ville(&saut.ville).map(|p| p.id.as_str()) != Some(ici.planete.as_str())
    {
        return None;
    }
    let ville = ici.carte.villes.get(&saut.ville).copied()?;
    Some(match &saut.raid {
        Some(r) if r.depart <= instant && instant < r.fin() => r.position(ville, instant),
        _ => ville,
    })
}

/// Hors de portée de l'appareil.
pub const HORS: u8 = 255;

/// D1837, D1838 : pour chaque case de 1 km (480 × 300, ligne par ligne), la chance (%, au moins 1) qu'un Superviseur en
/// service y repère une flotte, 0 si aucun ne la voit, `HORS` là où `dans` est faux.
pub fn cases(regards: &Regards, dans: &dyn Fn(Point) -> bool) -> Vec<u8> {
    let (cx, cy) = crate::routes::grille();
    let mut sortie = vec![HORS; cx * cy];
    for y in 0..cy {
        for x in 0..cx {
            let p = crate::routes::centre(x, y);
            if dans(p) {
                sortie[y * cx + x] = regards.chance_en(p).ceil().clamp(0.0, 100.0) as u8;
            }
        }
    }
    sortie
}

/// Les cases, en plages : une valeur, puis combien de cases de suite la portent.
pub fn plages(cases: &[u8]) -> Vec<u32> {
    let mut sortie = Vec::new();
    for groupe in cases.chunk_by(|a, b| a == b) {
        sortie.push(u32::from(groupe[0]));
        sortie.push(u32::try_from(groupe.len()).unwrap_or(u32::MAX));
    }
    sortie
}

/// D1837 : où est une structure de l'État qu'on attaque (`superviseur:N`, `metropole:ID`, `capitale`, `bastion:N`, `infra:ID`).
pub fn point_structure(ici: &Donnees, cible: &str) -> Option<Point> {
    crate::superviseurs::structures(ici)
        .into_iter()
        .find(|(id, _)| id == cible)
        .map(|(_, p)| p)
        .or_else(|| crate::gestion_structures::point_cible(ici, cible))
}

/// Vrai si ce point est à moins de `rayon` de l'un de ces centres (la carte se referme sur elle-même).
pub fn a_portee(centres: &[(Point, f64)], p: Point) -> bool {
    centres
        .iter()
        .any(|(c, rayon)| trajets::distance(*c, p) <= *rayon)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::{donnees, donnees_de};
    use crate::flottes::Vaisseau;

    fn flotte_avec(objet: &str) -> Flotte {
        let d = donnees();
        let mut v = Vaisseau::d_usine(d, "buggy");
        v.equipements.push(RADAR.into());
        v.contenus
            .insert(RADAR.into(), [(objet.to_string(), 1.0)].into());
        let mut f = Flotte::vide([0.0, 0.0]);
        f.vaisseaux.push(v);
        f
    }

    /// D1837 : le détecteur ne sert qu'à un Raider, il tient dans l'Atelier, et ne remplace pas un Radar.
    #[test]
    fn un_detecteur_est_au_raider() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        assert!(!d.metiers.raider.detecteurs.is_empty());
        for r in &d.metiers.raider.detecteurs {
            let f = flotte_avec(&r.id);
            assert!(!f.detecte(), "un détecteur ne voit pas les flottes");
            etat.ligue = Some(Ligue::Support);
            assert_eq!(detecteur(d, &etat, &f), None);
            etat.ligue = Some(Ligue::Raider);
            assert_eq!(detecteur(d, &etat, &f).map(|x| &x.id), Some(&r.id));
            let article = d.article(&r.id).unwrap();
            assert_eq!(article.ligue, Some(Ligue::Raider));
            let atelier = d.flottes.equipement(RADAR).unwrap();
            assert!(atelier.accepte.contains(&r.id));
            assert!(atelier.stockage_kg >= r.poids_kg);
        }
        assert_eq!(detecteur(d, &etat, &flotte_avec("radar_perimetre_1")), None);
    }

    /// D1839 : les radars d'un Support portent plus loin, un peu plus à chaque niveau de son bâtiment, jusqu'à une limite ;
    /// ceux des autres ligues ne changent pas.
    #[test]
    fn les_radars_du_support_portent_plus_loin() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_FINI;
        etat.radar_perimetre = Some("radar_perimetre_2".into());
        let f = flotte_avec("radar_perimetre_1");
        for ligue in [None, Some(Ligue::Raider), Some(Ligue::Logistic)] {
            etat.ligue = ligue;
            assert_eq!(portee_x(d, &etat), 1.0);
            assert_eq!(crate::dome::rayon_radar(d, &etat), 300.0);
            assert_eq!(detection_u(d, &etat, &f), f.detection_u(d));
        }
        etat.ligue = Some(Ligue::Support);
        let r = &d.metiers.support.radar;
        assert_eq!(portee_x(d, &etat), r.portee_x);
        assert_eq!(crate::dome::rayon_radar(d, &etat), 300.0 * r.portee_x);
        // D1794 : un Radar Gen II multiplie plus la vue d'un véhicule qu'un Gen I.
        let vue = d.flottes.vaisseau("buggy").unwrap().detection_u;
        assert_eq!(f.detection_u(d), 2.0 * vue);
        assert_eq!(flotte_avec("radar_perimetre_2").detection_u(d), 3.0 * vue);
        assert_eq!(detection_u(d, &etat, &f), f.detection_u(d) * r.portee_x);
        // Sans radar, une flotte du Support voit comme les autres.
        let mut nue = f.clone();
        nue.vaisseaux[0].contenus.clear();
        assert_eq!(detection_u(d, &etat, &nue), nue.detection_u(d));
        etat.installes.push(IdBatiment::Radar);
        let mut avant = portee_au_niveau(d, 0);
        for n in [1, 20, 50, 100] {
            let x = portee_au_niveau(d, n);
            assert!(x >= avant && x <= r.portee_max_x, "{n} : {x}");
            avant = x;
        }
        assert!(portee_x(d, &etat) >= r.portee_x);
    }

    /// D1837 : la grille dit la même chose que les règles du repérage, et ne montre rien hors de portée.
    #[test]
    fn la_grille_suit_les_superviseurs() {
        let ici = donnees_de("aliare");
        let regards =
            Regards::nouveau(ici, &ici.flottes.combat.sabotage, &[], false, 1_797_206_400);
        let couverts = crate::dangers::couverts(ici, 1_797_206_400, 1_797_206_400);
        let centre = ici.carte.superviseurs[0];
        let zone = [(centre, 700.0)];
        let grille = cases(&regards, &|p| a_portee(&zone, p));
        let (cx, cy) = crate::routes::grille();
        assert_eq!(grille.len(), cx * cy);
        let (mut vues, mut aveugles) = (0, 0);
        for (i, &v) in grille.iter().enumerate().step_by(37) {
            let p = crate::routes::centre(i % cx, i / cx);
            if v == HORS {
                assert!(!a_portee(&zone, p));
                continue;
            }
            let vue = crate::superviseurs::detecte(
                ici,
                &ici.flottes.combat.sabotage,
                p,
                false,
                1_797_206_400,
                &[],
                &couverts,
            );
            assert_eq!(v > 0, vue, "{p:?}");
            if vue {
                vues += 1;
            } else {
                aveugles += 1;
            }
        }
        assert!(
            vues > 20 && aveugles > 20,
            "{vues} vues, {aveugles} aveugles"
        );
        let plages = plages(&grille);
        assert_eq!(
            plages.iter().skip(1).step_by(2).sum::<u32>() as usize,
            grille.len()
        );
        assert!(plages.len() < 12_000, "{}", plages.len());
    }
}
