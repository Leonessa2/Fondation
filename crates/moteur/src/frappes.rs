//! D1804 (Preda, 23/12 : le Raider « dispose d'un bâtiment lance-missiles pour affaiblir le bouclier des colonies ou les
//! flottes en support ») : une salve du Lance-missiles sur une colonie d'une autre planète. Une flotte du Raider en escale
//! là-bas désigne la cible ; les missiles entament le bouclier dôme allumé, ou les flottes venues en renfort, jamais la
//! colonie elle-même : pour la piller, il faut y aller. D1816 : le Raider choisit la génération de sa salve. D1817 : le
//! système contre-mesure du Périmètre visé tire sur chaque missile qui arrive, tant qu'il est armé et chargé. D1821 : la salve
//! peut viser aussi une structure de l'État ennemi, avec ou sans contre-mesures (`contremesures_etat.rs`).

use std::collections::BTreeMap;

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
    /// D1816 : la génération des missiles tirés (0 : une salve d'avant).
    #[serde(default)]
    pub generation: u8,
    /// D1817 : les contre-mesures parties à leur rencontre, et les missiles qu'elles ont arrêtés.
    #[serde(default)]
    pub contremesures: usize,
    pub interceptes: usize,
    /// Les PV ôtés au bouclier.
    pub bouclier_pv: f64,
    /// Les points de dégâts faits aux véhicules en renfort, tous ensemble.
    pub renforts_pct: f64,
    /// D1821 : les points d'état ôtés à une structure de l'État, et l'état où la salve la laisse.
    #[serde(default)]
    pub structure_pct: f64,
    #[serde(default)]
    pub etat_pct: f64,
    /// D1720, pour le replay de la salve : la planète visée, le bouclier avant elle (ses PV, et ses PV pleins) et le nombre de
    /// véhicules en renfort. Rien : une salve d'avant.
    #[serde(default)]
    pub planete: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub bouclier: Option<(f64, f64)>,
    #[serde(default)]
    pub vehicules: usize,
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

/// Ce qu'il faut pour tirer sur la planète de `ici` ; rend les missiles chargés de la génération choisie (aucune : la plus
/// haute).
fn chargee(
    d: &Donnees,
    ici: &Donnees,
    etat: &EtatBase,
    generation: Option<u8>,
    instant: i64,
) -> Result<Vec<u8>, Refus> {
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
    let assaut = missiles::colonie::de_generation(d, etat, generation);
    if assaut.is_empty() {
        return Err(Refus::MissileManquant);
    }
    Ok(assaut)
}

/// D1821 : tire une salve sur une structure de l'État de la planète de `ici`, à `etat_pct` % : `fiche` dit ce qu'un missile
/// lui ôte et jusqu'où, `magasin` ses contre-mesures, qui partent une par missile.
#[allow(clippy::too_many_arguments)]
pub fn tirer_structure(
    d: &Donnees,
    ici: &Donnees,
    etat: &mut EtatBase,
    fiche: &crate::contremesures_etat::CibleMissile,
    magasin: &mut BTreeMap<String, f64>,
    etat_pct: f64,
    generation: Option<u8>,
    instant: i64,
) -> Result<IssueFrappe, Refus> {
    let assaut = chargee(d, ici, etat, generation, instant)?;
    let g = assaut[0];
    let par_missile = fiche.pct.get(usize::from(g) - 1).copied().unwrap_or(0.0);
    let mut hasard = Hasard::nouveau(instant, 0xf1a9, assaut.len());
    let mut issue = IssueFrappe {
        generation: g,
        etat_pct,
        planete: ici.planete.clone(),
        ..Default::default()
    };
    for _ in 0..assaut.len().min(missiles_par_salve(d, etat)) {
        // Au plancher, les missiles suivants restent dans le silo.
        if issue.etat_pct <= fiche.plancher_pct + 1e-9 {
            break;
        }
        issue.tires += 1;
        if let Some(gc) = crate::contremesures::sortir(&ici.flottes.combat.missiles, magasin) {
            issue.contremesures += 1;
            if hasard.suivant() < crate::contremesures::chance(d, gc, g) {
                issue.interceptes += 1;
                continue;
            }
        }
        issue.etat_pct = (issue.etat_pct - par_missile).max(fiche.plancher_pct);
    }
    if issue.tires == 0 {
        return Err(Refus::DemandeInvalide);
    }
    issue.structure_pct = etat_pct - issue.etat_pct;
    missiles::colonie::retirer_tires(d, etat, &vec![g; issue.tires]);
    etat.frappe_le = Some(instant);
    Ok(issue)
}

/// Tire une salve de la génération choisie (aucune : la plus haute chargée) sur la colonie `cible` (de la planète de `ici`).
/// `renforts` : les flottes d'autres colons qui la couvrent, sur place. Change les deux bases et les renforts.
#[allow(clippy::too_many_arguments)]
pub fn tirer(
    d: &Donnees,
    ici: &Donnees,
    etat: &mut EtatBase,
    cible: &mut EtatBase,
    renforts: &mut [&mut Flotte],
    sur: CibleFrappe,
    generation: Option<u8>,
    instant: i64,
) -> Result<IssueFrappe, Refus> {
    let assaut = chargee(d, ici, etat, generation, instant)?;
    let g = assaut[0];
    if match sur {
        CibleFrappe::Bouclier => crate::dome::devant(cible) <= 0.0,
        CibleFrappe::Renforts => renforts.iter().all(|f| f.vaisseaux.is_empty()),
    } {
        return Err(Refus::DemandeInvalide);
    }
    let r = &d.flottes.combat;
    let m = &r.missiles;
    let regles = &d.metiers.raider.frappe;
    let puissance = m
        .puissance
        .get(usize::from(g).saturating_sub(1))
        .copied()
        .unwrap_or(0.0);
    let mut hasard = Hasard::nouveau(instant, 0xf1a9, assaut.len());
    let mut issue = IssueFrappe {
        generation: g,
        planete: ici.planete.clone(),
        bouclier: crate::dome::au_combat(ici, cible),
        vehicules: renforts.iter().map(|f| f.vaisseaux.len()).sum(),
        ..Default::default()
    };
    for _ in 0..assaut.len().min(missiles_par_salve(d, etat)) {
        // Plus rien à entamer : les missiles suivants restent dans le silo.
        let vise = match sur {
            CibleFrappe::Bouclier => (cible.bouclier_pv > 1e-9).then_some((0, 0)),
            CibleFrappe::Renforts => plus_solide(d, renforts),
        };
        let Some((f, i)) = vise else { break };
        issue.tires += 1;
        // D1817 : le système contre-mesure de la colonie part à sa rencontre, qu'il vise le bouclier ou les renforts.
        if let Some(gc) = crate::contremesures::riposter(ici, cible) {
            issue.contremesures += 1;
            if hasard.suivant() < crate::contremesures::chance(d, gc, g) {
                issue.interceptes += 1;
                continue;
            }
        }
        match sur {
            CibleFrappe::Bouclier => {
                let ote = (puissance * regles.bouclier_par_puissance).min(cible.bouclier_pv);
                cible.bouclier_pv -= ote;
                issue.bouclier_pv += ote;
            }
            CibleFrappe::Renforts => {
                let v = &mut renforts[f].vaisseaux[i];
                let p = profil(d, v);
                let degats = puissance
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
    missiles::colonie::retirer_tires(d, etat, &vec![g; issue.tires]);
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
            tirer(d, ici, etat, cible, &mut [], CibleFrappe::Bouclier, None, t)
        };
        let issue = tir(&mut etat, &mut cible, 100).unwrap();
        assert_eq!((issue.tires, issue.interceptes), (n, 0));
        assert!((cible.bouclier_pv - (60.0 - 12.0 * n as f64)).abs() < 1e-9);
        assert_eq!(missiles::colonie::arsenal(d, &etat).len(), 10 - n);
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
                None,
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

    /// Les renforts sont blessés, jamais mis hors de combat.
    #[test]
    fn les_renforts_encaissent() {
        let (d, ici) = (donnees(), donnees_de("aliare"));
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
            None,
            100,
        )
        .unwrap();
        let v = &renfort.vaisseaux[0];
        assert!(
            issue.renforts_pct > 0.0 && v.degats_pct <= 95.0,
            "{issue:?}"
        );
        // D1720 : ce que le replay montre.
        assert_eq!((issue.planete.as_str(), issue.vehicules), ("aliare", 1));
    }

    /// D1816 : la salve part tout entière dans la génération choisie ; une Gen II entame davantage le bouclier.
    #[test]
    fn le_raider_choisit_sa_generation() {
        let (d, ici) = (donnees(), donnees_de("aliare"));
        let m = &d.flottes.combat.missiles;
        let essai = |generation: Option<u8>| {
            let mut etat = raider(10.0);
            etat.ajouter(&format!("lance_missiles:{}", m.assaut[1]), 2.0);
            let sur = CibleFrappe::Bouclier;
            let issue = tirer(
                d,
                ici,
                &mut etat,
                &mut colonie(500.0),
                &mut [],
                sur,
                generation,
                100,
            );
            (issue, missiles::colonie::arsenal(d, &etat))
        };
        let n = missiles_par_salve(d, &raider(0.0));
        let (un, reste) = essai(Some(1));
        let un = un.unwrap();
        assert_eq!((un.generation, un.tires), (1, n));
        assert_eq!(reste.iter().filter(|g| **g == 2).count(), 2);
        // Sans choix : la plus haute chargée, et elle seule (deux missiles ici).
        let (deux, reste) = essai(None);
        let deux = deux.unwrap();
        assert_eq!((deux.generation, deux.tires, reste.len()), (2, 2, 10));
        assert!(deux.bouclier_pv / 2.0 > un.bouclier_pv / n as f64);
        assert_eq!(essai(Some(3)).0, Err(Refus::MissileManquant));
    }

    /// D1817 : le système contre-mesure de la colonie part à la rencontre de chaque missile, qu'il vise le bouclier ou les
    /// renforts ; vide ou désarmé, tout passe.
    #[test]
    fn le_systeme_contre_mesure_defend_la_colonie() {
        let (d, ici) = (donnees(), donnees_de("aliare"));
        let m = &d.flottes.combat.missiles;
        let salve = |cible: &mut EtatBase, sur: CibleFrappe, t: i64| {
            let mut renfort = Flotte::vide([0.0, 0.0]);
            renfort.vaisseaux.push(Vaisseau::d_usine(d, "cuirasse"));
            let mut etat = raider(10.0);
            tirer(d, ici, &mut etat, cible, &mut [&mut renfort], sur, None, t).unwrap()
        };
        let armee = |n: f64| {
            let mut c = colonie(500.0);
            c.contremesures = [(m.contremesures[1].clone(), n)].into();
            c
        };
        for sur in [CibleFrappe::Bouclier, CibleFrappe::Renforts] {
            let mut arretes = 0;
            for t in 0..50 {
                let mut cible = armee(20.0);
                let issue = salve(&mut cible, sur, 100 + t);
                assert_eq!(issue.contremesures, issue.tires);
                assert_eq!(
                    crate::contremesures::charges(&cible),
                    20 - issue.contremesures
                );
                arretes += issue.interceptes;
            }
            // Gen II contre Gen I : 85 % à peu près.
            assert!(arretes > 150 && arretes < 190, "{arretes}");
        }
        // Un magasin presque vide ne couvre que le début de la salve.
        let mut cible = armee(1.0);
        let issue = salve(&mut cible, CibleFrappe::Bouclier, 100);
        assert_eq!((issue.contremesures, issue.tires), (1, 4));
        assert!(cible.contremesures.is_empty());
        let mut cible = armee(20.0);
        cible.contremesures_coupees = true;
        let issue = salve(&mut cible, CibleFrappe::Bouclier, 100);
        assert_eq!((issue.contremesures, issue.interceptes), (0, 0));
        assert_eq!(crate::contremesures::charges(&cible), 20);
    }

    /// D1821 : une mine sans protection encaisse toute la salve ; la Capitale armée en arrête la plupart. Un missile n'achève
    /// jamais une structure, et ne fait jamais céder un barrage.
    #[test]
    fn des_cibles_faciles_et_des_cibles_difficiles() {
        use crate::contremesures_etat::fiche;
        let (d, ici) = (donnees(), donnees_de("aliare"));
        let contre = &d.flottes.combat.missiles.contremesures[1];
        let salve = |cible: &str, armes: f64, etat_pct: f64, t: i64| {
            let mut magasin: BTreeMap<String, f64> = [(contre.clone(), armes)].into();
            let mut etat = raider(10.0);
            let f = fiche(ici, cible).unwrap();
            tirer_structure(d, ici, &mut etat, f, &mut magasin, etat_pct, None, t).map(|i| {
                (
                    i,
                    crate::contremesures::total(&d.flottes.combat.missiles, &magasin),
                )
            })
        };
        let mine = crate::infrastructures::cible(
            &crate::infrastructures::attaquables(ici).next().unwrap().id,
        );
        let n = missiles_par_salve(d, &raider(0.0));
        let (facile, _) = salve(&mine, 0.0, 100.0, 100).unwrap();
        assert_eq!((facile.tires, facile.contremesures), (n, 0));
        assert!((facile.structure_pct - 1.2 * n as f64).abs() < 1e-9);
        assert!((facile.etat_pct + facile.structure_pct - 100.0).abs() < 1e-9);
        let mut ote = 0.0;
        for t in 0..50 {
            let (issue, reste) = salve("capitale", 18.0, 100.0, 100 + t).unwrap();
            assert_eq!((issue.contremesures, reste), (n, 18 - n));
            ote += issue.structure_pct;
        }
        assert!(ote / 50.0 < facile.structure_pct / 10.0, "{ote}");
        // Le plancher : le dernier missile s'y arrête, les suivants ne partent plus.
        let (bas, _) = salve("superviseur:0", 0.0, 25.5, 100).unwrap();
        assert_eq!((bas.tires, bas.etat_pct), (1, 25.0));
        assert_eq!(
            salve("superviseur:0", 0.0, 25.0, 100),
            Err(Refus::DemandeInvalide)
        );
        let barrage = crate::infrastructures::cible(&crate::barrages::id(1));
        let (b, _) = salve(&barrage, 0.0, 50.3, 100).unwrap();
        assert!(b.etat_pct >= crate::barrages::RUPTURE_PCT);
    }
}
