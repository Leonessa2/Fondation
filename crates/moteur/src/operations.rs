//! D1829 : l'opération de la semaine. Du mardi au lundi (`effort::semaine`), la Capitale de chaque planète désigne un Superviseur
//! d'une autre planète : ses colons l'attaquent ensemble, ceux de la planète visée le défendent. Chaque geste qui compte donne des
//! points d'opération ; trois étoiles par colon, payées une fois. À la clôture, l'objectif atteint ou non dit quel Trésor reçoit
//! la somme. Le serveur garde les gestes (`serveur::operations`) ; les règles sont dans `donnees/operation.toml`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::{Donnees, PLANETES_OUVERTES};
use crate::etat::EtatBase;

/// Contenu de `donnees/operation.toml`.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesOperation {
    pub objectif: ObjectifOperation,
    pub points: PointsOperation,
    pub etoiles: EtoilesOperation,
    pub tresor: TresorOperation,
}

/// Les points d'état à ôter à la cible, tous ensemble.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ObjectifOperation {
    pub par_colon: f64,
    pub min: f64,
    pub max: f64,
}

/// Ce que vaut chaque geste, en points d'opération.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct PointsOperation {
    pub degat: f64,
    pub ote: f64,
    pub repare: f64,
    pub contremesure: f64,
}

/// Les trois étoiles d'un colon.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct EtoilesOperation {
    pub paliers: [f64; 3],
    #[ts(type = "[number, number, number]")]
    pub tx: [i64; 3],
}

/// Ce que reçoit le Trésor public de la planète qui l'emporte.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct TresorOperation {
    #[ts(type = "number")]
    pub tx: i64,
}

/// Un geste qui compte pour l'opération.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Geste {
    /// Des points d'état ôtés à la cible.
    Degat,
    /// Des points d'état ôtés aux véhicules qui l'attaquent.
    Ote,
    /// Des points d'état réparés sur une flotte engagée.
    Repare,
    /// Des missiles contre-mesure chargés dans la cible.
    Contremesure,
}

impl Geste {
    /// Son nom dans la base de données.
    pub fn nom(self) -> &'static str {
        match self {
            Self::Degat => "degat",
            Self::Ote => "ote",
            Self::Repare => "repare",
            Self::Contremesure => "contremesure",
        }
    }

    pub fn de(nom: &str) -> Option<Self> {
        [Self::Degat, Self::Ote, Self::Repare, Self::Contremesure]
            .into_iter()
            .find(|g| g.nom() == nom)
    }
}

/// La planète que celle-ci attaque cette semaine : la suivante, puis la précédente, à tour de rôle. Chacune en attaque une et se
/// défend d'une seule.
pub fn visee(planete: &str, semaine: i64) -> Option<&'static str> {
    let n = PLANETES_OUVERTES.len();
    let rang = PLANETES_OUVERTES.iter().position(|p| *p == planete)?;
    let pas = if semaine.rem_euclid(2) == 0 { 1 } else { n - 1 };
    Some(PLANETES_OUVERTES[(rang + pas) % n])
}

/// La planète qui attaque celle-ci cette semaine.
pub fn attaquante(planete: &str, semaine: i64) -> Option<&'static str> {
    PLANETES_OUVERTES
        .into_iter()
        .find(|p| visee(p, semaine) == Some(planete))
}

/// Le Superviseur que la Capitale désigne sur la planète `ici` : un autre chaque semaine et sur chaque planète, le premier encore
/// debout de la liste.
pub fn cible(ici: &Donnees, semaine: i64, debout: impl Fn(&str) -> bool) -> String {
    let n = ici.carte.superviseurs.len().max(1);
    // Un pas premier avec les petites tailles : chaque Superviseur a son tour avant de revenir.
    let rang = PLANETES_OUVERTES
        .iter()
        .position(|p| *p == ici.planete)
        .unwrap_or(0);
    let depart = (semaine.rem_euclid(n as i64) as usize + rang * n / PLANETES_OUVERTES.len()) % n;
    (0..n)
        .map(|k| crate::superviseurs::cible((depart + k) % n))
        .find(|c| debout(c))
        .unwrap_or_else(|| crate::superviseurs::cible(depart))
}

/// Les points d'état à ôter dans la semaine, pour tant de colons actifs sur la planète qui attaque.
pub fn objectif(d: &Donnees, colons: usize) -> f64 {
    let r = &d.operation.objectif;
    (r.par_colon * colons as f64).clamp(r.min, r.max)
}

/// Les points d'opération d'un geste de cette valeur.
pub fn points(d: &Donnees, geste: Geste, valeur: f64) -> f64 {
    let r = &d.operation.points;
    valeur.max(0.0)
        * match geste {
            Geste::Degat => r.degat,
            Geste::Ote => r.ote,
            Geste::Repare => r.repare,
            Geste::Contremesure => r.contremesure,
        }
}

/// Les étoiles d'un colon qui a ces points.
pub fn etoiles(d: &Donnees, points: f64) -> usize {
    d.operation
        .etoiles
        .paliers
        .iter()
        .filter(|p| points >= **p - 1e-9)
        .count()
}

/// Un geste de plus : le colon avait `avant` points cette semaine, il en a `apres`. Chaque étoile passée est payée, une fois.
/// Rend les étoiles nouvelles.
pub fn recompenser(
    d: &Donnees,
    etat: &mut EtatBase,
    (avant, apres): (f64, f64),
    instant: i64,
) -> usize {
    let (deja, total) = (etoiles(d, avant), etoiles(d, apres));
    if total <= deja {
        return 0;
    }
    let tx: i64 = d.operation.etoiles.tx[deja..total].iter().sum();
    crate::tresor::devoir(etat, "operation", tx);
    crate::journal::noter(
        etat,
        instant,
        crate::journal::Evenement::EtoileOperation { etoiles: total, tx },
    );
    total - deja
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::{donnees, donnees_de};

    #[test]
    fn chaque_planete_attaque_et_se_defend_une_fois() {
        for semaine in 2_900..2_912 {
            for p in PLANETES_OUVERTES {
                let v = visee(p, semaine).unwrap();
                assert_ne!(v, p);
                assert_eq!(attaquante(v, semaine), Some(p));
            }
            // L'adversaire change chaque semaine.
            assert_ne!(visee("teide", semaine), visee("teide", semaine + 1));
        }
        assert_eq!(visee("ailleurs", 0), None);
    }

    #[test]
    fn la_cible_est_un_superviseur_debout_et_change() {
        let ici = donnees_de("aliare");
        let n = ici.carte.superviseurs.len();
        assert!(n > 1);
        let vues: std::collections::BTreeSet<String> =
            (0..n as i64).map(|s| cible(ici, s, |_| true)).collect();
        assert_eq!(vues.len(), n, "{vues:?}");
        for c in &vues {
            assert!(crate::superviseurs::rang_de(ici, c).is_some());
        }
        let prevue = cible(ici, 7, |_| true);
        assert_ne!(cible(ici, 7, |c| c != prevue), prevue);
        assert_eq!(cible(ici, 7, |_| false), prevue);
    }

    #[test]
    fn les_etoiles_se_paient_une_fois() {
        let d = donnees();
        let r = &d.operation.etoiles;
        assert!(r.paliers.windows(2).all(|p| p[0] < p[1]));
        assert!(r.tx.windows(2).all(|p| p[0] < p[1]));
        let mut etat = EtatBase::neuve_avec(d, 0);
        let avant = etat.tx;
        assert_eq!(recompenser(d, &mut etat, (0.0, r.paliers[0] - 1.0), 10), 0);
        assert_eq!(etat.tx, avant);
        // Deux étoiles d'un coup, puis rien tant qu'il n'atteint pas la troisième.
        assert_eq!(recompenser(d, &mut etat, (0.0, r.paliers[1]), 20), 2);
        crate::tresor::tout_regler(&mut etat);
        assert_eq!(etat.tx, avant + r.tx[0] + r.tx[1]);
        assert_eq!(
            recompenser(d, &mut etat, (r.paliers[1], r.paliers[2] - 1.0), 30),
            0
        );
        assert_eq!(
            recompenser(d, &mut etat, (r.paliers[2] - 1.0, r.paliers[2] * 9.0), 40),
            1
        );
        crate::tresor::tout_regler(&mut etat);
        assert_eq!(etat.tx, avant + r.tx.iter().sum::<i64>());
        assert_eq!(
            recompenser(d, &mut etat, (r.paliers[2], r.paliers[2] * 99.0), 50),
            0
        );
    }

    #[test]
    fn l_objectif_suit_les_colons() {
        let d = donnees();
        let r = &d.operation.objectif;
        assert_eq!(objectif(d, 0), r.min);
        assert_eq!(objectif(d, 10_000), r.max);
        assert!(objectif(d, 20) >= objectif(d, 6));
        for g in [Geste::Degat, Geste::Ote, Geste::Repare, Geste::Contremesure] {
            assert_eq!(Geste::de(g.nom()), Some(g));
            assert!(points(d, g, 1.0) > 0.0);
            assert_eq!(points(d, g, -1.0), 0.0);
        }
    }
}
