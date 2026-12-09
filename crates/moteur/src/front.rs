//! Le front de l'Essaim (D848, D861), d'après la maquette « Front de l'Essaim ». Des bastions de la Capitale au
//! bord du mucus, posés une fois pour toutes par l'outil de cartes (D294) : l'Intendance les ravitaille en partie,
//! les colons font le reste. Ravitaillé, un bastion actif use la couvée qu'il tient ; à sec, il s'abîme, puis
//! l'Essaim le prend ; une ruine se rebâtit avec des plaques. Un bastion de repli n'entre en service que si l'un des
//! actifs qu'il couvre est tombé.
//!
//! Le serveur tient l'état des bastions pour toute la planète (comme les couvées, D682) : il l'avance, y verse les
//! livraisons des colons, paie leur prime et use les couvées. Le moteur ne fait que préparer les livraisons.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::{Donnees, Point};
use crate::etat::EtatBase;

const EPSILON: f64 = 1e-6;
/// Le pas de calcul quand le serveur avance un bastion.
const PAS_S: i64 = 300;

/// Les règles du front (`donnees/front.toml`). PROVISOIRE (Q-K113).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesFront {
    pub munitions_kg: f64,
    pub carburant_kg: f64,
    pub plaques: f64,
    pub munitions_kg_h: f64,
    pub carburant_kg_h: f64,
    pub plaques_h: f64,
    pub intendance_pct: f64,
    pub depart_pct: f64,
    pub seuil_pct: f64,
    pub usure_h: f64,
    pub degats_sec_pct_h: f64,
    pub reparation_pct_h: f64,
    pub reconstruction_plaques: f64,
    pub etat_releve_pct: f64,
    pub prime_tx_par_t: f64,
    pub prime_tx_par_plaque: f64,
    pub civisme_par_t: f64,
    pub civisme_par_100_plaques: f64,
    pub taxe_confort_pct: f64,
    pub civisme_confort_pct: f64,
    #[ts(type = "number")]
    pub convoi_toutes_s: i64,
    pub convoi_u_h: f64,
}

/// Ce que fait un bastion (D294) : il tient une couvée, garde une Métropole loin du grand nid, ou attend en repli.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum GenreBastion {
    Actif,
    Nid,
    Repli,
}

/// Un bastion de la carte (bloc « bastions » de `carte*.toml`, `outils/bastions.mjs`).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheBastion {
    pub nom: String,
    pub point: Point,
    pub genre: GenreBastion,
    /// Les ruches de la carte que tient un bastion actif.
    #[serde(default)]
    pub ruches: Vec<usize>,
    /// Les bastions actifs (numéros à partir de 1) que couvre un repli.
    #[serde(default)]
    pub couvre: Vec<usize>,
}

/// L'état d'un bastion, tenu par le serveur pour toute la planète.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EtatBastion {
    pub munitions_kg: f64,
    pub carburant_kg: f64,
    pub plaques: f64,
    /// L'état des murs, de 0 à 100.
    pub etat_pct: f64,
    /// Jusqu'où le serveur l'a avancé.
    #[ts(type = "number")]
    pub maj_le: i64,
    /// Pris par l'Essaim : une ruine, à rebâtir avec des plaques.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub tombe_le: Option<i64>,
}

impl EtatBastion {
    /// Un bastion au départ du serveur.
    pub fn neuf(r: &ReglesFront, instant: i64) -> Self {
        let part = r.depart_pct / 100.0;
        EtatBastion {
            munitions_kg: r.munitions_kg * part,
            carburant_kg: r.carburant_kg * part,
            plaques: r.plaques * part,
            etat_pct: 100.0,
            maj_le: instant,
            tombe_le: None,
        }
    }

    /// Le ravitaillement, en % : la moyenne des munitions et du carburant.
    pub fn ravitaillement_pct(&self, r: &ReglesFront) -> f64 {
        50.0 * (self.munitions_kg / r.munitions_kg.max(EPSILON)
            + self.carburant_kg / r.carburant_kg.max(EPSILON))
    }

    /// À sec : plus de munitions ou plus de carburant.
    pub fn a_sec(&self) -> bool {
        self.munitions_kg <= EPSILON || self.carburant_kg <= EPSILON
    }

    /// La place libre du dépôt : munitions, carburant, plaques. Une ruine n'accepte que des plaques, jusqu'à de quoi
    /// la rebâtir.
    pub fn place(&self, r: &ReglesFront) -> (f64, f64, f64) {
        if self.tombe_le.is_some() {
            return (0.0, 0.0, (r.reconstruction_plaques - self.plaques).max(0.0));
        }
        (
            (r.munitions_kg - self.munitions_kg).max(0.0),
            (r.carburant_kg - self.carburant_kg).max(0.0),
            (r.plaques - self.plaques).max(0.0),
        )
    }
}

/// Le ravitaillement que consomme le bastion par heure, une fois retirée la part de l'Intendance.
fn conso_nette_h(r: &ReglesFront) -> (f64, f64) {
    let reste = 1.0 - r.intendance_pct.clamp(0.0, 100.0) / 100.0;
    (r.munitions_kg_h * reste, r.carburant_kg_h * reste)
}

/// Dans combien de secondes le bastion sera à sec, s'il ne reçoit rien (None : jamais, ou déjà).
pub fn a_sec_dans_s(r: &ReglesFront, b: &EtatBastion) -> Option<i64> {
    if b.tombe_le.is_some() || b.a_sec() {
        return None;
    }
    let (m, c) = conso_nette_h(r);
    let heures = [(b.munitions_kg, m), (b.carburant_kg, c)]
        .into_iter()
        .filter(|(_, h)| *h > EPSILON)
        .map(|(stock, h)| stock / h)
        .fold(f64::INFINITY, f64::min);
    heures.is_finite().then(|| (heures * 3600.0).round() as i64)
}

/// Le bastion `rang` (à partir de 0) est-il en service ? Un actif ou un bastion du grand nid toujours ; un repli
/// seulement quand l'un des actifs qu'il couvre est tombé.
pub fn en_service(d: &Donnees, bastions: &BTreeMap<usize, EtatBastion>, rang: usize) -> bool {
    let Some(fiche) = d.carte.bastions.get(rang) else {
        return false;
    };
    match fiche.genre {
        GenreBastion::Actif | GenreBastion::Nid => true,
        GenreBastion::Repli => fiche
            .couvre
            .iter()
            .any(|&n| n >= 1 && bastions.get(&(n - 1)).is_some_and(|b| b.tombe_le.is_some())),
    }
}

/// Avance un bastion jusqu'à `jusqua` (D861) : il consomme, se répare, s'abîme à sec, tombe à 0 %. Renvoie la santé
/// (0 à 1) qu'il a retirée à chacune des couvées qu'il tient.
pub fn avancer(
    r: &ReglesFront,
    fiche: &FicheBastion,
    b: &mut EtatBastion,
    jusqua: i64,
    en_service: bool,
) -> f64 {
    let mut usure = 0.0;
    let (m_h, c_h) = conso_nette_h(r);
    while b.maj_le < jusqua {
        let pas = PAS_S.min(jusqua - b.maj_le);
        let instant = b.maj_le + pas;
        b.maj_le = instant;
        if b.tombe_le.is_some() || !en_service {
            continue;
        }
        let h = pas as f64 / 3600.0;
        let tient = !b.a_sec() && b.ravitaillement_pct(r) >= r.seuil_pct;
        b.munitions_kg = (b.munitions_kg - m_h * h).max(0.0);
        b.carburant_kg = (b.carburant_kg - c_h * h).max(0.0);
        if tient && fiche.genre == GenreBastion::Actif {
            usure += r.usure_h * h;
        }
        // Les plaques réparent les murs, au rythme où elles arrivent à les poser.
        if b.etat_pct < 100.0 && b.plaques > EPSILON && r.plaques_h > 0.0 {
            let besoin = r.plaques_h * h;
            let posees = besoin.min(b.plaques);
            b.plaques -= posees;
            b.etat_pct = (b.etat_pct + r.reparation_pct_h * h * posees / besoin).min(100.0);
        }
        if b.a_sec() {
            b.etat_pct -= r.degats_sec_pct_h * h;
            if b.etat_pct <= 0.0 {
                b.etat_pct = 0.0;
                b.tombe_le = Some(instant);
                b.munitions_kg = 0.0;
                b.carburant_kg = 0.0;
                b.plaques = 0.0;
            }
        }
    }
    usure
}

/// Verse une livraison dans le dépôt (ce qui dépasse la place est perdu) ; une ruine qui a ses plaques se relève.
/// Renvoie ce qui est entré : munitions, carburant, plaques.
pub fn recevoir(r: &ReglesFront, b: &mut EtatBastion, l: &LivraisonBastion) -> (f64, f64, f64) {
    let (pm, pc, pp) = b.place(r);
    let entre = (
        l.munitions_kg.min(pm).max(0.0),
        l.carburant_kg.min(pc).max(0.0),
        l.plaques.min(pp).max(0.0),
    );
    b.munitions_kg += entre.0;
    b.carburant_kg += entre.1;
    b.plaques += entre.2;
    if b.tombe_le.is_some() && b.plaques + EPSILON >= r.reconstruction_plaques {
        b.tombe_le = None;
        b.plaques = 0.0;
        b.etat_pct = r.etat_releve_pct;
    }
    entre
}

/// Comment le colon livre (maquette, planche « Livrer ») : lui-même jusqu'au bastion (la marge, le risque), ou au
/// Superviseur, d'où le convoi de l'Intendance l'emporte à heure fixe (le confort, une taxe sur la prime).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Voie {
    Moi,
    Superviseur,
}

/// Une livraison à un bastion, préparée par le moteur ; le serveur la verse à son arrivée et paie la prime.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LivraisonBastion {
    pub bastion: usize,
    #[ts(type = "number")]
    pub instant: i64,
    /// Quand elle entre au dépôt : tout de suite si le colon l'a portée, à l'arrivée du convoi sinon.
    #[ts(type = "number")]
    pub arrivee: i64,
    pub munitions_kg: f64,
    pub carburant_kg: f64,
    pub plaques: f64,
    pub voie: Voie,
    /// La prime que le Trésor doit (le serveur la paie, dans la limite de sa caisse) et le civisme gagné.
    #[ts(type = "number")]
    pub prime_tx: i64,
    #[ts(type = "number")]
    pub civisme: i64,
}

/// La prime et le civisme d'une livraison.
pub fn prime(
    r: &ReglesFront,
    munitions_kg: f64,
    carburant_kg: f64,
    plaques: f64,
    voie: Voie,
) -> (i64, i64) {
    let tonnes = (munitions_kg + carburant_kg) / 1000.0;
    let mut tx = tonnes * r.prime_tx_par_t + plaques * r.prime_tx_par_plaque;
    let mut civisme = tonnes * r.civisme_par_t + plaques / 100.0 * r.civisme_par_100_plaques;
    if voie == Voie::Superviseur {
        tx *= 1.0 - r.taxe_confort_pct / 100.0;
        civisme *= r.civisme_confort_pct / 100.0;
    }
    ((tx + 1e-9).floor() as i64, civisme.round() as i64)
}

/// Le départ du prochain convoi de l'Intendance, à partir de `instant`.
pub fn prochain_convoi(r: &ReglesFront, instant: i64) -> i64 {
    let pas = r.convoi_toutes_s.max(1);
    instant.div_euclid(pas) * pas + if instant.rem_euclid(pas) == 0 { 0 } else { pas }
}

/// L'heure d'arrivée au bastion d'un dépôt fait au Superviseur `depuis` à `instant`.
pub fn arrivee_convoi(r: &ReglesFront, depuis: Point, bastion: Point, instant: i64) -> i64 {
    let route_s = crate::trajets::distance(depuis, bastion) / r.convoi_u_h.max(EPSILON) * 3600.0;
    prochain_convoi(r, instant) + route_s.round() as i64
}

/// L'état connu d'un bastion : celui que le serveur a donné, plus ce que le colon y a déjà porté depuis.
pub fn connu(d: &Donnees, etat: &EtatBase, bastion: usize, instant: i64) -> EtatBastion {
    let mut b = etat
        .bastions
        .get(&bastion)
        .cloned()
        .unwrap_or_else(|| EtatBastion::neuf(&d.front, instant));
    for l in etat
        .livraisons_bastions
        .iter()
        .filter(|l| l.bastion == bastion)
    {
        recevoir(&d.front, &mut b, l);
    }
    b
}

/// Livre au bastion ce que la flotte porte (munitions, carburant, plaques), dans la limite de la place de son dépôt
/// (D861). `depuis` : le Superviseur où la flotte dépose, pour la voie du confort.
pub fn livrer(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: usize,
    bastion: usize,
    voie: Voie,
    depuis: Point,
    instant: i64,
) -> Result<(), Refus> {
    let fiche = d
        .carte
        .bastions
        .get(bastion)
        .ok_or(Refus::DemandeInvalide)?;
    let r = &d.front;
    let (pm, pc, pp) = connu(d, etat, bastion, instant).place(r);
    let soute = &mut etat
        .flottes
        .get_mut(flotte)
        .ok_or(Refus::DemandeInvalide)?
        .soute;
    let porte =
        |soute: &BTreeMap<String, f64>, objet: &str| soute.get(objet).copied().unwrap_or(0.0);
    let munitions = porte(soute, "munitions").min(pm);
    let carburant = porte(soute, "carburant").min(pc);
    let plaques = porte(soute, "plaque").floor().min(pp.floor());
    if munitions + carburant + plaques <= EPSILON {
        let rien = porte(soute, "munitions") + porte(soute, "carburant") + porte(soute, "plaque");
        return Err(if rien > EPSILON {
            Refus::DepotPlein
        } else {
            Refus::ObjetAbsent
        });
    }
    for (objet, n) in [
        ("munitions", munitions),
        ("carburant", carburant),
        ("plaque", plaques),
    ] {
        if n > 0.0 {
            let reste = porte(soute, objet) - n;
            if reste <= EPSILON {
                soute.remove(objet);
            } else {
                soute.insert(objet.to_string(), reste);
            }
        }
    }
    let arrivee = match voie {
        Voie::Moi => instant,
        Voie::Superviseur => arrivee_convoi(r, depuis, fiche.point, instant),
    };
    let (prime_tx, civisme) = prime(r, munitions, carburant, plaques, voie);
    etat.livraisons_bastions.push(LivraisonBastion {
        bastion,
        instant,
        arrivee,
        munitions_kg: munitions,
        carburant_kg: carburant,
        plaques,
        voie,
        prime_tx,
        civisme,
    });
    let note = crate::journal::Evenement::Ravitaillement {
        bastion,
        voie,
        munitions_kg: munitions,
        carburant_kg: carburant,
        plaques,
        arrivee,
    };
    crate::journal::noter(etat, instant, note);
    Ok(())
}

/// Le Superviseur le plus proche d'un point : où la flotte dépose pour la voie du confort.
pub fn superviseur_proche(d: &Donnees, point: Point) -> Option<Point> {
    d.carte.superviseurs.iter().copied().min_by(|a, b| {
        crate::trajets::distance(*a, point).total_cmp(&crate::trajets::distance(*b, point))
    })
}

/// Où va une flotte qui part ravitailler le bastion par cette voie.
pub fn destination(d: &Donnees, depuis: Point, bastion: usize, voie: Voie) -> Option<Point> {
    let fiche = d.carte.bastions.get(bastion)?;
    match voie {
        Voie::Moi => Some(fiche.point),
        Voie::Superviseur => superviseur_proche(d, depuis),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    fn actif(d: &Donnees) -> usize {
        d.carte
            .bastions
            .iter()
            .position(|b| b.genre == GenreBastion::Actif)
            .unwrap()
    }

    /// D294 : les bastions de Teide sont sur la carte, chaque actif tient au moins une ruche.
    #[test]
    fn les_bastions_sont_sur_la_carte() {
        let d = donnees();
        assert_eq!(d.carte.bastions.len(), 31);
        for b in &d.carte.bastions {
            match b.genre {
                GenreBastion::Actif => assert!(
                    b.ruches.iter().all(|&r| r < d.carte.ruches.len()) && !b.ruches.is_empty()
                ),
                // Un repli posé près d'une ville peut ne couvrir aucun actif : il reste en réserve.
                GenreBastion::Repli => assert!(b.couvre.iter().all(|n| (1..=31).contains(n))),
                GenreBastion::Nid => {}
            }
        }
        assert_eq!(d.carte.bastions[0].nom, "Halden");
    }

    /// D861 : sans les colons, un bastion plein se vide en 20 h, s'abîme à sec et tombe ; ravitaillé, il use la couvée.
    #[test]
    fn un_bastion_se_vide_puis_tombe() {
        let d = donnees();
        let r = &d.front;
        let fiche = &d.carte.bastions[actif(d)];
        let mut b = EtatBastion::neuf(r, 0);
        b.munitions_kg = r.munitions_kg;
        b.carburant_kg = r.carburant_kg;
        assert_eq!(a_sec_dans_s(r, &b), Some(20 * 3600));
        let usure = avancer(r, fiche, &mut b, 10 * 3600, true);
        assert!((usure - 0.2).abs() < 1e-9, "{usure}");
        assert!((b.ravitaillement_pct(r) - 50.0).abs() < 1e-9);
        avancer(r, fiche, &mut b, 20 * 3600, true);
        assert!(b.a_sec());
        assert_eq!(b.tombe_le, None);
        // À sec, ses plaques (240) le réparent encore 24 h (−1 %/h), puis −3 %/h : il tombe vers 69 h.
        avancer(r, fiche, &mut b, 60 * 3600, true);
        assert_eq!(b.tombe_le, None);
        avancer(r, fiche, &mut b, 80 * 3600, true);
        assert!(b.tombe_le.is_some());
        assert_eq!(b.etat_pct, 0.0);
        // Une ruine se rebâtit avec ses plaques.
        let l = LivraisonBastion {
            bastion: 0,
            instant: 0,
            arrivee: 0,
            munitions_kg: 500.0,
            carburant_kg: 0.0,
            plaques: 500.0,
            voie: Voie::Moi,
            prime_tx: 0,
            civisme: 0,
        };
        assert_eq!(
            recevoir(r, &mut b, &l),
            (0.0, 0.0, r.reconstruction_plaques)
        );
        assert_eq!(b.tombe_le, None);
        assert_eq!(b.etat_pct, r.etat_releve_pct);
    }

    /// Maquette : 2 t de munitions livrées soi-même = 180 TX et +12 de civisme ; par le Superviseur, 153 TX et +8.
    #[test]
    fn la_prime_suit_la_voie() {
        let r = &donnees().front;
        assert_eq!(prime(r, 2000.0, 0.0, 0.0, Voie::Moi), (180, 12));
        assert_eq!(prime(r, 2000.0, 0.0, 0.0, Voie::Superviseur), (153, 8));
        assert_eq!(prochain_convoi(r, 1200), 1200);
        assert_eq!(prochain_convoi(r, 1201), 1800);
    }

    /// Un repli n'entre en service que si l'un des actifs qu'il couvre est tombé.
    #[test]
    fn un_repli_attend_qu_un_actif_tombe() {
        let d = donnees();
        let repli = d
            .carte
            .bastions
            .iter()
            .position(|b| b.genre == GenreBastion::Repli)
            .unwrap();
        let mut bastions = BTreeMap::new();
        assert!(!en_service(d, &bastions, repli));
        let couvert = d.carte.bastions[repli].couvre[0] - 1;
        let mut tombe = EtatBastion::neuf(&d.front, 0);
        tombe.tombe_le = Some(0);
        bastions.insert(couvert, tombe);
        assert!(en_service(d, &bastions, repli));
    }
}
