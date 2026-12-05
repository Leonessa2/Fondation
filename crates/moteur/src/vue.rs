//! La vue d'une base : tout ce que l'écran affiche, calculé par le moteur.
//!
//! Le serveur envoie l'état ; l'interface appelle cette fonction (en WebAssembly) chaque seconde
//! avec l'heure courante. Les chiffres à l'écran sont donc ceux des vraies règles, sans requête
//! au serveur et sans rien réécrire côté JavaScript.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::{self, Cout, Refus};
use crate::bilan::{self, Bilan};
use crate::donnees::{donnees, Donnees};
use crate::etat::EtatBase;
use crate::stockage::{self, Stockage};
use crate::temps;
use crate::types::IdBatiment;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VueBatiment {
    pub id: IdBatiment,
    pub famille: String,
    pub niveau: u32,
    /// État = intégrité − malus de surcharge.
    pub etat_pct: f64,
    pub consommation_mw: f64,
    /// Consommation du bâtiment seul au niveau suivant (absent au niveau maximal).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub consommation_suivante_mw: Option<f64>,
    pub cpu: u32,
    pub cpu_suivant: u32,
    /// Secondes de recharge restantes (0 = prêt).
    #[ts(type = "number")]
    pub recharge_restante_s: i64,
    /// Prix du niveau suivant (absent au niveau maximal).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub amelioration: Option<Cout>,
    /// Pourquoi l'amélioration est impossible maintenant (absent si elle est possible).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub refus: Option<Refus>,
    /// Faux tant que le bâtiment n'est pas reconnecté (prise en main, D524) : l'interface le cache.
    pub connecte: bool,
    /// Son stockage (D546) ; absent pour le Quai et le Spatioport.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub stockage: Option<Stockage>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VueCentrale {
    pub generation_max: u8,
    /// Niveau auquel la prochaine ligne se débloque (absent au maximum).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub prochaine_ligne_niveau: Option<u32>,
    /// Secondes avant de pouvoir régler à nouveau la puissance (0 = libre).
    #[ts(type = "number")]
    pub verrou_restant_s: i64,
    /// Prix de la réparation complète chez Linoi Repair (0 = rien à réparer).
    #[ts(type = "number")]
    pub reparation_tx: i64,
}

/// Nombre de places de chaque sorte, au niveau actuel des bâtiments.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Places {
    pub robots: u32,
    pub personnel: u32,
    pub baies: u32,
    pub vaisseaux: u32,
    pub flottes: u32,
    pub tourelles: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VueBase {
    #[ts(type = "number")]
    pub maintenant: i64,
    /// L'état avancé jusqu'à `maintenant`.
    pub etat: EtatBase,
    pub bilan: Bilan,
    pub batiments: Vec<VueBatiment>,
    pub centrale: VueCentrale,
    pub places: Places,
}

/// Points du classement : un point par tranche de 10 TX investis dans les niveaux des bâtiments
/// (comme les points d'OGame : ce qui a été construit, pas ce qui dort en stock).
pub fn points(etat: &EtatBase) -> i64 {
    let d = donnees();
    let mut tx = 0_i64;
    for (id, batiment) in &etat.batiments {
        let base_tx = d.batiments.fiche(*id).base_tx;
        for niveau in 1..=batiment.niveau {
            tx += crate::batiments::cout_amelioration(base_tx, niveau).unwrap_or(0) as i64;
        }
    }
    tx / 10
}

/// Construit la vue de la base à l'instant `maintenant` (l'état donné n'est pas modifié).
pub fn construire(etat: &EtatBase, maintenant: i64) -> VueBase {
    construire_avec(donnees(), etat, maintenant)
}

pub fn construire_avec(d: &Donnees, etat: &EtatBase, maintenant: i64) -> VueBase {
    let mut etat = etat.clone();
    temps::avancer_avec(d, &mut etat, maintenant);
    let bilan = bilan::calculer_avec(d, &etat);
    let regles = &d.batiments.regles;

    let batiments = d
        .batiments
        .batiments
        .iter()
        .map(|fiche| {
            let b = &etat.batiments[&fiche.id];
            let surcharge = match fiche.id {
                IdBatiment::Centrale => bilan.surcharge_centrale_pct,
                IdBatiment::Entrepot => bilan.entrepot_surcharge_pct,
                _ => 0.0,
            };
            let au_max = b.niveau >= regles.niveau_max;
            let (amelioration, refus) =
                match actions::peut_ameliorer(d, &etat, fiche.id, maintenant) {
                    Ok(cout) => (Some(cout), None),
                    Err(refus) => (
                        actions::cout_amelioration(d, fiche.id, b.niveau + 1).filter(|_| !au_max),
                        Some(refus),
                    ),
                };
            let cpu = |niveau| {
                if fiche.id == IdBatiment::Commandement {
                    0
                } else {
                    bilan::cpu_du_niveau(niveau, regles.cpu_tranche_niveaux)
                }
            };
            VueBatiment {
                id: fiche.id,
                famille: fiche.famille.clone(),
                niveau: b.niveau,
                etat_pct: (b.integrite - surcharge).clamp(0.0, 100.0),
                consommation_mw: bilan.consommation_mw.get(&fiche.id).copied().unwrap_or(0.0),
                consommation_suivante_mw: (!au_max)
                    .then(|| bilan::consommation_batiment_mw(d, fiche.id, b.niveau + 1)),
                cpu: cpu(b.niveau),
                cpu_suivant: cpu((b.niveau + 1).min(regles.niveau_max)),
                recharge_restante_s: (b.fin_recharge - maintenant).max(0),
                amelioration,
                refus,
                connecte: etat.connecte(fiche.id),
                stockage: stockage::stockage(d, &etat, fiche.id),
            }
        })
        .collect();

    let niveau_centrale = etat.niveau(IdBatiment::Centrale);
    let prochaine = (niveau_centrale / d.centrale.lignes_tous_les + 1) * d.centrale.lignes_tous_les;
    let manque = (100.0 - etat.integrite(IdBatiment::Centrale))
        .ceil()
        .max(0.0) as i64;
    let centrale = VueCentrale {
        generation_max: d.centrale.generation_max(niveau_centrale),
        prochaine_ligne_niveau: (prochaine <= regles.niveau_max).then_some(prochaine),
        verrou_restant_s: (etat.centrale.fin_verrou - maintenant).max(0),
        reparation_tx: manque * d.centrale.reparation_tx_par_pct,
    };
    let commandement = etat.niveau(IdBatiment::Commandement);
    let places = Places {
        robots: d
            .production
            .foreuse
            .places_robots(etat.niveau(IdBatiment::Foreuse)) as u32,
        personnel: d.production.commandement.places_personnel(commandement) as u32,
        baies: d.production.commandement.places_baies(commandement) as u32,
        vaisseaux: d
            .production
            .spatioport
            .places(etat.niveau(IdBatiment::Spatioport)) as u32,
        flottes: d
            .production
            .spatioport
            .flottes(etat.niveau(IdBatiment::Spatioport)),
        tourelles: d
            .production
            .perimetre
            .places(etat.niveau(IdBatiment::Perimetre)) as u32,
    };

    VueBase {
        maintenant,
        etat,
        bilan,
        batiments,
        centrale,
        places,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vue_d_une_base_neuve() {
        let etat = EtatBase::neuve(0);
        let vue = construire(&etat, 3600);
        assert_eq!(vue.maintenant, 3600);
        assert_eq!(vue.etat.calcule_le, 3600);
        // L'état d'origine n'a pas bougé.
        assert_eq!(etat.calcule_le, 0);
        assert_eq!(vue.batiments.len(), 14);
        let centrale = vue
            .batiments
            .iter()
            .find(|b| b.id == IdBatiment::Centrale)
            .unwrap();
        assert_eq!(centrale.refus, None);
        assert_eq!(centrale.amelioration.as_ref().unwrap().tx, 300);
        assert_eq!(centrale.amelioration.as_ref().unwrap().recharge_s, 60);
        assert_eq!(vue.centrale.generation_max, 0);
        assert_eq!(vue.centrale.prochaine_ligne_niveau, Some(5));
        assert_eq!(vue.places.robots, 3);
        assert_eq!(vue.places.personnel, 2);
        assert_eq!(vue.places.baies, 1);
        assert_eq!(vue.places.vaisseaux, 2);
        assert_eq!(points(&etat), 0);
        // La vue voyage en JSON vers l'interface.
        let texte = serde_json::to_string(&vue).unwrap();
        assert!(texte.contains("\"commandement\""));
    }
}
