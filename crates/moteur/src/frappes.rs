//! D1804 (Preda, 23/12 : le Raider « dispose d'un bâtiment lance-missiles pour affaiblir le bouclier des colonies ou les
//! flottes en support ») : une salve du Lance-missiles sur une colonie d'une autre planète. Une flotte du Raider en escale
//! là-bas désigne la cible ; les missiles entament le bouclier dôme allumé, ou les flottes venues en renfort, jamais la
//! colonie elle-même : pour la piller, il faut y aller. Les contre-mesures des véhicules sur place peuvent les arrêter.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::combat::{Hasard, Profil};
use crate::donnees::Donnees;
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::flottes::Flotte;
use crate::missiles;
use crate::types::{IdBatiment, Ligue};

/// Ce que vise la salve.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum CibleFrappe {
    Bouclier,
    Renforts,
}

/// Ce qu'a fait la salve.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IssueFrappe {
    pub tires: usize,
    pub interceptes: usize,
    /// Les PV ôtés au bouclier.
    pub bouclier_pv: f64,
    /// Les points de dégâts faits aux véhicules en renfort, tous ensemble.
    pub renforts_pct: f64,
}

/// Un véhicule en renfort n'est jamais mis hors de combat par des missiles tirés de loin : il garde ces points d'état.
const RESTE_PCT: f64 = 5.0;

/// Les missiles d'une salve, à son niveau.
pub fn missiles_par_salve(d: &Donnees, etat: &EtatBase) -> usize {
    let r = &d.metiers.raider.frappe;
    r.salve + etat.niveau(IdBatiment::LanceMissiles) as usize / r.salve_tous_les.max(1)
}

/// L'heure de la prochaine salve ; aucune : il peut tirer.
pub fn recharge(d: &Donnees, etat: &EtatBase, instant: i64) -> Option<i64> {
    let fin = etat.frappe_le? + d.metiers.raider.frappe.recharge_s;
    (instant < fin).then_some(fin)
}

/// Une flotte de ce colon en escale sur cette planète : ses yeux là-bas.
pub fn observe(d: &Donnees, etat: &EtatBase, planete: &str, instant: i64) -> bool {
    etat.flottes.iter().any(|f| {
        !f.vaisseaux.is_empty()
            && f.escale(instant)
                .and_then(|v| d.planete_de_ville(v))
                .is_some_and(|p| p.id == planete)
    })
}

/// Tire une salve sur la colonie `cible` (de la planète de `ici`). `renforts` : les flottes d'autres colons qui la couvrent,
/// sur place. Change les deux bases et les renforts.
pub fn tirer(
    d: &Donnees,
    ici: &Donnees,
    etat: &mut EtatBase,
    cible: &mut EtatBase,
    renforts: &mut [&mut Flotte],
    sur: CibleFrappe,
    instant: i64,
) -> Result<IssueFrappe, Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    if etat.ligue != Some(Ligue::Raider) {
        return Err(Refus::LigueRequise);
    }
    if !etat.connecte(IdBatiment::LanceMissiles) {
        return Err(Refus::LanceMissilesRequis);
    }
    if !observe(d, etat, &ici.planete, instant) {
        return Err(Refus::PasSurPlace);
    }
    if recharge(d, etat, instant).is_some() {
        return Err(Refus::RechargeEnCours);
    }
    let (assaut, _) = missiles::colonie::arsenal(d, etat);
    if assaut.is_empty() {
        return Err(Refus::MissileManquant);
    }
    if match sur {
        CibleFrappe::Bouclier => crate::dome::devant(cible) <= 0.0,
        CibleFrappe::Renforts => renforts.iter().all(|f| f.vaisseaux.is_empty()),
    } {
        return Err(Refus::DemandeInvalide);
    }
    let r = &d.flottes.combat;
    let m = &r.missiles;
    let regles = &d.metiers.raider.frappe;
    let puissance = |g: u8| {
        m.puissance
            .get(usize::from(g).saturating_sub(1))
            .copied()
            .unwrap_or(0.0)
    };
    // Les contre-mesures sur place : celles des renforts, puis des flottes que le colon a chez lui.
    let chez_lui = cible.position(ici);
    let gardiens: Vec<(bool, usize, usize, u8)> = renforts
        .iter()
        .enumerate()
        .map(|(f, flotte)| (true, f, &**flotte))
        .chain(
            cible
                .flottes
                .iter()
                .enumerate()
                .filter(|(_, f)| f.est_a(ici, chez_lui))
                .map(|(f, flotte)| (false, f, flotte)),
        )
        .flat_map(|(renfort, f, flotte)| {
            flotte.vaisseaux.iter().enumerate().flat_map(move |(i, v)| {
                missiles::arsenal(d, v)
                    .1
                    .into_iter()
                    .map(move |g| (renfort, f, i, g))
            })
        })
        .collect();
    let mut gardiens = gardiens.into_iter();
    let mut hasard = Hasard::nouveau(instant, 0xf1a9, assaut.len());
    let mut issue = IssueFrappe::default();
    let mut partis = Vec::new();
    for g in assaut.into_iter().take(missiles_par_salve(d, etat)) {
        // Plus rien à entamer : les missiles suivants restent dans le silo.
        let vise = match sur {
            CibleFrappe::Bouclier => (cible.bouclier_pv > 1e-9).then_some((0, 0)),
            CibleFrappe::Renforts => plus_solide(d, renforts),
        };
        let Some((f, i)) = vise else { break };
        issue.tires += 1;
        partis.push(g);
        if let Some((renfort, gf, gi, gc)) = gardiens.next() {
            let v = if renfort {
                &mut renforts[gf].vaisseaux[gi]
            } else {
                &mut cible.flottes[gf].vaisseaux[gi]
            };
            missiles::retirer_contremesure(d, v, gc);
            let chance = (m.interception_pct + (f64::from(gc) - f64::from(g)) * m.ecart_pct)
                .clamp(0.0, 100.0)
                / 100.0;
            if hasard.suivant() < chance {
                issue.interceptes += 1;
                continue;
            }
        }
        match sur {
            CibleFrappe::Bouclier => {
                let ote = (puissance(g) * regles.bouclier_par_puissance).min(cible.bouclier_pv);
                cible.bouclier_pv -= ote;
                issue.bouclier_pv += ote;
            }
            CibleFrappe::Renforts => {
                let v = &mut renforts[f].vaisseaux[i];
                let p = profil(d, v);
                let degats = puissance(g)
                    * r.part(m.attaque, p.armure)
                    * (1.0 - p.blindage)
                    * r.facteur_degats
                    * r.puissance_par_point
                    / p.pv.max(1e-9)
                    * 100.0;
                let apres = (v.degats_pct + degats).min(100.0 - RESTE_PCT);
                issue.renforts_pct += apres - v.degats_pct;
                v.degats_pct = apres;
            }
        }
    }
    missiles::colonie::retirer_tires(d, etat, &partis);
    etat.frappe_le = Some(instant);
    Ok(issue)
}

fn profil(d: &Donnees, v: &crate::flottes::Vaisseau) -> Profil {
    crate::combat::profil_vehicule(d, v, &mut Default::default())
}

/// Le véhicule en renfort le plus solide encore debout (comme au combat, D982).
fn plus_solide(d: &Donnees, renforts: &[&mut Flotte]) -> Option<(usize, usize)> {
    renforts
        .iter()
        .enumerate()
        .flat_map(|(f, flotte)| {
            flotte
                .vaisseaux
                .iter()
                .enumerate()
                .map(move |(i, v)| (f, i, v))
        })
        .filter(|(_, _, v)| v.degats_pct < 100.0 - RESTE_PCT - 1e-9)
        .map(|(f, i, v)| (f, i, (1.0 - v.degats_pct / 100.0) * profil(d, v).pv))
        .max_by(|a, b| a.2.total_cmp(&b.2))
        .map(|(f, i, _)| (f, i))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::{donnees, donnees_de};
    use crate::etat::TUTO_FINI;
    use crate::flottes::{Saut, Vaisseau};

    fn raider(missiles: f64) -> EtatBase {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = TUTO_FINI;
        etat.ligue = Some(Ligue::Raider);
        etat.installes.push(IdBatiment::LanceMissiles);
        etat.ajouter(
            &format!("lance_missiles:{}", d.flottes.combat.missiles.assaut[0]),
            missiles,
        );
        let mut f = Flotte::vide([0.0, 0.0]);
        f.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        f.saut = Some(Saut {
            ville: "cendrelune".into(),
            depart: 0,
            arrivee: 10,
            retour: false,
            alerte: false,
            risque_pct: 0.0,
            resolu: true,
            zone: None,
            raid: None,
            pillage: None,
            iris: false,
        });
        etat.flottes = vec![f];
        etat
    }

    fn colonie(pv: f64) -> EtatBase {
        let mut cible = EtatBase::neuve(0);
        cible.planete = "aliare".into();
        cible.tutoriel = TUTO_FINI;
        cible.bouclier = pv > 0.0;
        cible.bouclier_pv = pv;
        cible
    }

    /// D1804 : la salve entame le bouclier, puis le Lance-missiles recharge ; les missiles partis manquent au silo.
    #[test]
    fn une_salve_entame_le_bouclier() {
        let (d, ici) = (donnees(), donnees_de("aliare"));
        let mut etat = raider(10.0);
        let mut cible = colonie(60.0);
        let n = missiles_par_salve(d, &etat);
        let tir = |etat: &mut EtatBase, cible: &mut EtatBase, t: i64| {
            tirer(d, ici, etat, cible, &mut [], CibleFrappe::Bouclier, t)
        };
        let issue = tir(&mut etat, &mut cible, 100).unwrap();
        assert_eq!((issue.tires, issue.interceptes), (n, 0));
        assert!((cible.bouclier_pv - (60.0 - 12.0 * n as f64)).abs() < 1e-9);
        assert_eq!(missiles::colonie::arsenal(d, &etat).0.len(), 10 - n);
        assert_eq!(cible.degats_pct, 0.0);
        assert_eq!(tir(&mut etat, &mut cible, 200), Err(Refus::RechargeEnCours));
        // Un bouclier presque vide : un seul missile part.
        cible.bouclier_pv = 5.0;
        let plus_tard = 100 + d.metiers.raider.frappe.recharge_s;
        assert_eq!(tir(&mut etat, &mut cible, plus_tard).unwrap().tires, 1);
        assert_eq!(cible.bouclier_pv, 0.0);
        // Bouclier tombé : rien à frapper.
        assert_eq!(
            tir(&mut etat, &mut cible, plus_tard * 3),
            Err(Refus::DemandeInvalide)
        );
    }

    /// Il faut être Raider, avoir des yeux sur la planète, et des missiles.
    #[test]
    fn la_frappe_demande_des_yeux_et_des_missiles() {
        let (d, ici) = (donnees(), donnees_de("aliare"));
        let essai = |etat: &mut EtatBase| {
            tirer(
                d,
                ici,
                etat,
                &mut colonie(60.0),
                &mut [],
                CibleFrappe::Bouclier,
                100,
            )
        };
        let mut autre = raider(4.0);
        autre.ligue = Some(Ligue::Support);
        assert_eq!(essai(&mut autre), Err(Refus::LigueRequise));
        let mut aveugle = raider(4.0);
        aveugle.flottes[0].saut = None;
        assert_eq!(essai(&mut aveugle), Err(Refus::PasSurPlace));
        assert_eq!(essai(&mut raider(0.0)), Err(Refus::MissileManquant));
    }

    /// Les renforts sont blessés, jamais mis hors de combat ; leurs contre-mesures partent à la rencontre des missiles.
    #[test]
    fn les_renforts_encaissent_et_se_defendent() {
        let (d, ici) = (donnees(), donnees_de("aliare"));
        let m = &d.flottes.combat.missiles;
        let mut renfort = Flotte::vide([0.0, 0.0]);
        renfort.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        let mut etat = raider(10.0);
        let issue = tirer(
            d,
            ici,
            &mut etat,
            &mut colonie(0.0),
            &mut [&mut renfort],
            CibleFrappe::Renforts,
            100,
        )
        .unwrap();
        let v = &renfort.vaisseaux[0];
        assert!(
            issue.renforts_pct > 0.0 && v.degats_pct <= 95.0,
            "{issue:?}"
        );
        let mut garde = Flotte::vide([0.0, 0.0]);
        let mut v = Vaisseau::d_usine(d, "cuirasse");
        v.equipements.push(m.lanceur.clone());
        v.contenus.insert(
            m.lanceur.clone(),
            [(m.contremesures[1].clone(), 20.0)].into(),
        );
        garde.vaisseaux.push(v);
        let mut etat = raider(10.0);
        let issue = tirer(
            d,
            ici,
            &mut etat,
            &mut colonie(60.0),
            &mut [&mut garde],
            CibleFrappe::Bouclier,
            100,
        )
        .unwrap();
        assert!(issue.interceptes > 0, "{issue:?}");
        let reste = garde.vaisseaux[0].contenus[&m.lanceur][&m.contremesures[1]];
        assert_eq!(reste, 20.0 - issue.tires as f64);
    }
}
