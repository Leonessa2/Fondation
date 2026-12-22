//! D1500 : le plan de défense de la base. Une horde se joue en trois temps ; à chacun, le joueur donne un ordre à ses
//! tourelles, et l'Essaim fait sa manœuvre (tirée de ce qui compose la horde). Les ordres se donnent avant l'attaque ; le
//! combat se joue d'un coup et se regarde en replay (Preda, 22/12). Sans plan : « Feu à volonté », comme avant.
//!
//! D1516 : le même plan sert à l'assaut d'une couvée : la flotte donne les ordres, la couvée fait ses manœuvres.
//!
//! Le hasard d'une salve ne dépend que des salves d'avant : l'ordre d'un temps ne change rien aux temps qui le précèdent.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::armes::ClasseEssaim;
use crate::combat::{Camp, Hasard};
use crate::donnees::Donnees;
use crate::etat::EtatBase;

/// Les temps d'un combat : l'approche, le choc, le corps à corps.
pub const TEMPS: usize = 3;

/// Un ordre donné aux tourelles pour un temps du combat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum OrdreTir {
    #[default]
    Volonte,
    Barrage,
    Concentre,
    Surcharge,
    Rempart,
}

/// Ce que fait la horde pendant un temps du combat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Manoeuvre {
    #[default]
    Meute,
    Ruee,
    Carapace,
    Nuee,
}

/// Les ordres des trois temps.
pub type Ordres = [OrdreTir; TEMPS];

fn un() -> f64 {
    1.0
}
fn un_tir() -> usize {
    1
}

/// La fiche d'un ordre.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheOrdre {
    pub id: OrdreTir,
    /// Les coups de chaque arme par salve.
    #[serde(default = "un_tir")]
    pub tirs: usize,
    /// La puissance de chaque coup.
    #[serde(default = "un")]
    pub puissance: f64,
    #[serde(default)]
    pub precision_pts: f64,
    /// La part des dégâts que la base et ses gardes reçoivent.
    #[serde(default = "un")]
    pub recu: f64,
    /// Toutes les armes visent la même cible jusqu'à ce qu'elle tombe.
    #[serde(default)]
    pub concentre: bool,
    /// La manœuvre dont l'ordre annule l'effet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub perce: Option<Manoeuvre>,
    /// La puissance qu'il reste au temps suivant.
    #[serde(default = "un")]
    pub apres: f64,
    /// L'état que la base y laisse, en points.
    #[serde(default)]
    pub usure_pct: f64,
    /// Les munitions brûlées en plus, en part de celles d'un combat.
    #[serde(default)]
    pub munitions: f64,
}

/// La fiche d'une manœuvre de l'Essaim.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheManoeuvre {
    pub id: Manoeuvre,
    /// Ses coups.
    #[serde(default = "un")]
    pub degats: f64,
    /// Ce qu'elle change à nos chances de toucher, en points.
    #[serde(default)]
    pub precision_pts: f64,
    /// La part de nos dégâts qui passe.
    #[serde(default = "un")]
    pub resiste: f64,
    /// Sa chance d'être choisie, et ce que chaque classe y ajoute selon sa part de la horde.
    pub poids: f64,
    #[serde(default)]
    pub classes: BTreeMap<ClasseEssaim, f64>,
}

/// D1516 : ce que l'assaut a de différent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesAssaut {
    /// L'usure d'un ordre sur chaque véhicule : tant de fois celle de la base.
    pub usure_x: f64,
}

/// Contenu de `donnees/plan_defense.toml`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesPlan {
    pub salves_par_temps: [usize; TEMPS - 1],
    pub vus_sans_radar: usize,
    /// Les manœuvres de la première horde du jeu libre.
    pub premiere: [Manoeuvre; TEMPS],
    #[serde(rename = "ordre")]
    pub ordres: Vec<FicheOrdre>,
    #[serde(rename = "manoeuvre")]
    pub manoeuvres: Vec<FicheManoeuvre>,
    pub assaut: ReglesAssaut,
    pub appeau: crate::appeau::ReglesAppeau,
}

/// Les ordres donnés pour une seule horde : celle qui arrive à cette heure.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OrdresHorde {
    #[ts(type = "number")]
    pub arrivee: i64,
    pub ordres: Ordres,
}

/// Le plan tel qu'il s'est joué, gardé avec le combat (rapport et replay).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlanJoue {
    pub ordres: Ordres,
    pub manoeuvres: [Manoeuvre; TEMPS],
    /// La première salve de chaque temps (dans la liste des salves du combat) ; au-delà de la dernière : pas atteint.
    pub debuts: [usize; TEMPS],
    /// L'état que les ordres ont coûté à la base (points), compté dans les dégâts du combat ; dans un assaut (D1516), à
    /// chaque véhicule.
    #[serde(default)]
    pub usure_pct: f64,
}

/// Un plan prêt à jouer.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Plan<'a> {
    pub regles: &'a ReglesPlan,
    /// Le camp du joueur : celui qui obéit aux ordres.
    pub camp: Camp,
    pub ordres: Ordres,
    pub manoeuvres: [Manoeuvre; TEMPS],
}

/// Ce qu'un temps change aux tirs.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Effet {
    pub tirs: usize,
    pub puissance: f64,
    pub precision_pts: f64,
    pub concentre: bool,
    /// Les coups de l'Essaim, ordre et manœuvre compris.
    pub recu: f64,
}

impl Effet {
    pub(crate) const NEUTRE: Effet = Effet {
        tirs: 1,
        puissance: 1.0,
        precision_pts: 0.0,
        concentre: false,
        recu: 1.0,
    };
}

impl ReglesPlan {
    pub fn ordre(&self, id: OrdreTir) -> Option<&FicheOrdre> {
        self.ordres.iter().find(|o| o.id == id)
    }
    pub fn manoeuvre(&self, id: Manoeuvre) -> Option<&FicheManoeuvre> {
        self.manoeuvres.iter().find(|m| m.id == id)
    }
    /// Le temps d'une salve (sans compter celle des missiles).
    pub fn temps(&self, salve: usize) -> usize {
        let mut reste = salve;
        for (k, n) in self.salves_par_temps.iter().enumerate() {
            if reste < *n {
                return k;
            }
            reste -= n;
        }
        TEMPS - 1
    }
}

impl Plan<'_> {
    /// Ce que ce temps change aux tirs de chacun.
    pub(crate) fn effet(&self, temps: usize) -> Effet {
        let (Some(o), Some(m)) = (
            self.regles.ordre(self.ordres[temps]),
            self.regles.manoeuvre(self.manoeuvres[temps]),
        ) else {
            return Effet::NEUTRE;
        };
        let perce = o.perce == Some(m.id);
        let chauffe = temps
            .checked_sub(1)
            .and_then(|t| self.regles.ordre(self.ordres[t]))
            .map_or(1.0, |avant| avant.apres);
        Effet {
            tirs: o.tirs.max(1),
            puissance: o.puissance * chauffe * if perce { 1.0 } else { m.resiste },
            // Percer une manœuvre n'ôte que ce qu'elle a de mauvais pour la base.
            precision_pts: o.precision_pts
                + if perce {
                    m.precision_pts.max(0.0)
                } else {
                    m.precision_pts
                },
            concentre: o.concentre,
            recu: o.recu * if perce { 1.0 } else { m.degats },
        }
    }

    /// Le plan joué, pour le rapport : `missiles` : une salve de missiles a précédé ; `salves` : toutes celles du combat.
    pub(crate) fn joue(&self, missiles: bool, salves: usize) -> PlanJoue {
        let mut debuts = [usize::from(missiles); TEMPS];
        for k in 1..TEMPS {
            debuts[k] = debuts[k - 1] + self.regles.salves_par_temps[k - 1];
        }
        let usure_x = match self.camp {
            Camp::Assaillant => self.regles.assaut.usure_x,
            Camp::Defenseur => 1.0,
        };
        let usure_pct = (0..TEMPS)
            .filter(|&k| debuts[k] < salves)
            .filter_map(|k| self.regles.ordre(self.ordres[k]))
            .map(|o| o.usure_pct * usure_x)
            .sum();
        PlanJoue {
            ordres: self.ordres,
            manoeuvres: self.manoeuvres,
            debuts,
            usure_pct,
        }
    }
}

/// Les manœuvres d'une horde, selon ce qui la compose ; les mêmes à chaque appel pour la même horde (`graine`).
pub fn manoeuvres(
    d: &Donnees,
    unites: &[(String, usize)],
    graine: (i64, usize),
) -> [Manoeuvre; TEMPS] {
    let r = &d.plan_defense;
    let total = crate::hordes::total(unites).max(1) as f64;
    let mut parts: BTreeMap<ClasseEssaim, f64> = BTreeMap::new();
    for (genre, n) in unites {
        if let Some(c) = crate::hordes::classe(d, genre) {
            *parts.entry(c).or_default() += *n as f64 / total;
        }
    }
    let poids: Vec<f64> = r
        .manoeuvres
        .iter()
        .map(|m| {
            m.poids
                + m.classes
                    .iter()
                    .map(|(c, p)| p * parts.get(c).copied().unwrap_or(0.0))
                    .sum::<f64>()
        })
        .collect();
    let somme: f64 = poids.iter().sum();
    let mut hasard = Hasard::nouveau(graine.0, graine.1, 150);
    std::array::from_fn(|_| {
        let mut s = hasard.suivant() * somme;
        for (m, p) in r.manoeuvres.iter().zip(&poids) {
            s -= p;
            if s <= 0.0 {
                return m.id;
            }
        }
        Manoeuvre::Meute
    })
}

/// Les ordres qui serviront contre la horde qui arrive à cette heure : ceux donnés pour elle, sinon le plan de la base.
pub fn ordres_pour(etat: &EtatBase, arrivee: i64) -> Ordres {
    etat.ordres_horde
        .as_ref()
        .filter(|o| o.arrivee == arrivee)
        .map_or(etat.plan_defense, |o| o.ordres)
}

/// Les manœuvres de la horde de l'Essaim qui vient sur la base.
pub fn manoeuvres_vague(
    d: &Donnees,
    vague: &crate::combat::Vague,
    unites: &[(String, usize)],
) -> [Manoeuvre; TEMPS] {
    if vague.premiere {
        return d.plan_defense.premiere;
    }
    manoeuvres(d, unites, (vague.arrivee, vague.ruche))
}

/// Combien de manœuvres on connaît d'avance : toutes avec un radar qui marche, ou contre la première horde du jeu libre, que
/// l'Aide de camp a suivie.
pub fn manoeuvres_vues(d: &Donnees, etat: &EtatBase) -> usize {
    let suivie = etat.vague.as_ref().is_some_and(|v| v.premiere);
    if suivie || crate::dome::radar(d, etat).is_some() {
        TEMPS
    } else {
        d.plan_defense.vus_sans_radar.min(TEMPS)
    }
}

/// La horde de l'Essaim contre laquelle on donne des ordres. Celle que l'IA montre dans la prise en main n'en a pas.
pub fn vague_a_commander(etat: &EtatBase) -> Option<&crate::combat::Vague> {
    etat.vague.as_ref().filter(|v| !v.tutoriel || v.premiere)
}

/// Le plan qui se joue vraiment contre la horde de la base, à son arrivée. La horde de démonstration de la prise en main n'a
/// ni ordre ni manœuvre.
pub(crate) fn plan_de<'a>(
    d: &'a Donnees,
    etat: &EtatBase,
    vague: &crate::combat::Vague,
    unites: &[(String, usize)],
) -> Option<Plan<'a>> {
    if vague.tutoriel && !vague.premiere {
        return None;
    }
    Some(Plan {
        regles: &d.plan_defense,
        camp: Camp::Defenseur,
        ordres: ordres_pour(etat, vague.arrivee),
        manoeuvres: manoeuvres_vague(d, vague, unites),
    })
}

/// Le même plan pour une estimation : les manœuvres qu'on ne connaît pas encore sont tirées au sort à chaque tirage.
pub(crate) fn plan_estime<'a>(
    d: &'a Donnees,
    etat: &EtatBase,
    vague: &crate::combat::Vague,
    unites: &[(String, usize)],
    vues: usize,
    tirage: i64,
) -> Option<Plan<'a>> {
    let mut plan = plan_de(d, etat, vague, unites)?;
    let autres = manoeuvres(d, unites, (vague.arrivee - tirage, vague.ruche));
    for (k, m) in plan.manoeuvres.iter_mut().enumerate().skip(vues) {
        *m = autres[k];
    }
    Some(plan)
}

/// Donne des ordres : pour toutes les hordes (`garder`), ou pour celle qui arrive seulement.
pub fn regler(
    etat: &mut EtatBase,
    ordres: Ordres,
    garder: bool,
) -> Result<(), crate::actions::Refus> {
    if !etat.connecte(crate::types::IdBatiment::Perimetre) || !permis(&ordres) {
        return Err(crate::actions::Refus::DemandeInvalide);
    }
    match vague_a_commander(etat).map(|v| v.arrivee) {
        Some(arrivee) => etat.ordres_horde = Some(OrdresHorde { arrivee, ordres }),
        None if !garder => return Err(crate::actions::Refus::DemandeInvalide),
        None => {}
    }
    if garder {
        etat.plan_defense = ordres;
    }
    Ok(())
}

/// D1516 : les manœuvres d'une couvée qu'on attaque, selon la garde de son niveau. Les mêmes à chaque assaut tant qu'elle ne
/// grandit pas : un échec apprend quelque chose.
pub fn manoeuvres_couvee(d: &Donnees, ruche: usize, niveau: usize) -> [Manoeuvre; TEMPS] {
    manoeuvres(d, &crate::combat::horde(d, niveau), (niveau as i64, ruche))
}

/// D1516 : ce que la flotte sait des manœuvres de la couvée : toutes avec un Sonar à bord ; sinon celles des premiers temps,
/// et celles qu'un assaut récent contre elle a déjà montrées (tant qu'elle n'a pas grandi).
pub fn manoeuvres_vues_assaut(
    d: &Donnees,
    etat: &EtatBase,
    flotte: &crate::flottes::Flotte,
    ruche: usize,
    niveau: usize,
) -> usize {
    if flotte.detecte() {
        return TEMPS;
    }
    let deja = etat
        .combats
        .iter()
        .filter(|c| c.ruche == ruche && c.niveau == niveau)
        .filter_map(|c| {
            let plan = c.assaut.as_ref()?;
            Some(plan.debuts.iter().filter(|&&k| k < c.salves.len()).count())
        })
        .max()
        .unwrap_or(0);
    d.plan_defense.vus_sans_radar.max(deja).min(TEMPS)
}

/// D1516 : le plan de l'assaut de cette flotte contre cette couvée.
pub(crate) fn plan_assaut<'a>(
    d: &'a Donnees,
    flotte: &crate::flottes::Flotte,
    ruche: usize,
    niveau: usize,
) -> Plan<'a> {
    Plan {
        regles: &d.plan_defense,
        camp: Camp::Assaillant,
        ordres: flotte.assaut,
        manoeuvres: manoeuvres_couvee(d, ruche, niveau),
    }
}

/// D1516 : le même pour une estimation : les manœuvres qu'elle ne voit pas sont tirées au sort à chaque tirage.
pub(crate) fn plan_assaut_estime<'a>(
    d: &'a Donnees,
    flotte: &crate::flottes::Flotte,
    ruche: usize,
    niveau: usize,
    (vues, tirage): (usize, i64),
) -> Plan<'a> {
    let mut plan = plan_assaut(d, flotte, ruche, niveau);
    let autres = manoeuvres(d, &crate::combat::horde(d, niveau), (-1 - tirage, ruche));
    for (k, m) in plan.manoeuvres.iter_mut().enumerate().skip(vues) {
        *m = autres[k];
    }
    plan
}

/// D1516 : donne à une flotte ses ordres d'assaut. Ils servent à toutes ses attaques, jusqu'à ce qu'on les change ; en route,
/// ils peuvent encore changer.
pub fn regler_assaut(
    etat: &mut EtatBase,
    flotte: usize,
    ordres: Ordres,
) -> Result<(), crate::actions::Refus> {
    if !permis(&ordres) {
        return Err(crate::actions::Refus::DemandeInvalide);
    }
    etat.flottes
        .get_mut(flotte)
        .ok_or(crate::actions::Refus::DemandeInvalide)?
        .assaut = ordres;
    Ok(())
}

/// La part d'un combat que les ordres joués brûlent en plus.
fn munitions_en_plus(d: &Donnees, plan: &PlanJoue, salves: usize) -> f64 {
    (0..TEMPS)
        .filter(|&k| plan.debuts[k] < salves)
        .filter_map(|k| d.plan_defense.ordre(plan.ordres[k]))
        .map(|o| o.munitions)
        .sum()
}

/// D1516 : ce que les ordres coûtent à la flotte après l'assaut : des munitions en plus de celles qu'elle a tirées (`avant` :
/// elle, avant le combat), et l'usure de ses véhicules encore debout.
pub(crate) fn payer_assaut(
    d: &Donnees,
    flotte: &mut crate::flottes::Flotte,
    avant: &crate::flottes::Flotte,
    combat: &crate::combat::Combat,
) {
    let Some(plan) = &combat.assaut else {
        return;
    };
    let part = munitions_en_plus(d, plan, combat.salves.len());
    if part > 0.0 {
        let tirees: Vec<(String, f64)> = avant
            .soute
            .iter()
            .filter(|(o, _)| o.starts_with("munitions_"))
            .map(|(o, q)| (o.clone(), q - flotte.soute.get(o).copied().unwrap_or(0.0)))
            .filter(|(_, q)| *q > 0.0)
            .collect();
        for (o, q) in tirees {
            if let Some(reste) = flotte.soute.get_mut(&o) {
                *reste -= (q * part).min(*reste);
            }
        }
        flotte.soute.retain(|_, q| *q > 1e-9);
    }
    if plan.usure_pct > 0.0 {
        for i in combat.unites.iter().filter_map(|u| u.vaisseau) {
            let degats = &mut flotte.vaisseaux[i].degats_pct;
            // L'usure n'achève jamais un véhicule.
            if *degats < 99.0 {
                *degats = (*degats + plan.usure_pct).min(99.0);
            }
        }
    }
}

/// Les munitions que les ordres brûlent en plus d'un combat ordinaire (« Barrage »), pour les temps qui se sont joués.
pub(crate) fn bruler(d: &Donnees, etat: &mut EtatBase, plan: &PlanJoue, salves: usize) {
    let part = munitions_en_plus(d, plan, salves);
    if part <= 0.0 {
        return;
    }
    let avant = crate::combat::munitions_perimetre(etat);
    let mut stock = avant.clone();
    for objet in &etat.tourelles {
        crate::combat::armer(d, objet, part, &mut stock);
    }
    for (objet, q) in avant {
        let tire = q - stock.get(&objet).copied().unwrap_or(0.0);
        etat.ajouter(
            &crate::etat::cle_dans(crate::types::IdBatiment::Perimetre, &objet),
            -tire,
        );
    }
}

/// Un plan permis : chaque ordre une fois au plus, sauf « Feu à volonté ».
pub fn permis(ordres: &Ordres) -> bool {
    (0..TEMPS).all(|k| ordres[k] == OrdreTir::Volonte || !ordres[..k].contains(&ordres[k]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    #[test]
    fn un_ordre_ne_sert_qu_une_fois() {
        use OrdreTir::*;
        assert!(permis(&[Volonte, Volonte, Volonte]));
        assert!(permis(&[Barrage, Volonte, Rempart]));
        assert!(!permis(&[Barrage, Volonte, Barrage]));
    }

    #[test]
    fn les_salves_ont_leur_temps() {
        let r = &donnees().plan_defense;
        let [a, b] = r.salves_par_temps;
        assert_eq!((r.temps(0), r.temps(a), r.temps(a + b)), (0, 1, 2));
        assert_eq!(r.temps(99), TEMPS - 1);
        // Chaque ordre et chaque manœuvre a sa fiche, et le premier de chaque liste ne change rien.
        let neutre = Plan {
            regles: r,
            camp: Camp::Defenseur,
            ordres: Default::default(),
            manoeuvres: Default::default(),
        };
        let e = neutre.effet(1);
        assert_eq!((e.tirs, e.puissance, e.recu), (1, 1.0, 1.0));
    }

    /// Le banc du plan : contre des hordes plus fortes que ce que la base tient seule (`force` : combien de fois), ce que
    /// rapporte le meilleur plan sur « Feu à volonté », et la part de chaque ordre dans les meilleurs plans. À lancer à la main.
    #[test]
    #[ignore]
    fn banc_du_plan_de_defense() {
        use OrdreTir::*;
        let d = donnees();
        let (depart, t) = crate::actions::prise_en_main_jouee("teide", 1_797_206_400).unwrap();
        let ordres = [Volonte, Barrage, Concentre, Surcharge, Rempart];
        let mut plans = Vec::new();
        for a in ordres {
            for b in ordres {
                for c in ordres {
                    if permis(&[a, b, c]) {
                        plans.push([a, b, c]);
                    }
                }
            }
        }
        /// Le nom, le niveau, la tourelle, leur nombre, la horde.
        type Sorte = (
            &'static str,
            u32,
            &'static str,
            usize,
            Vec<(&'static str, usize)>,
        );
        let sortes: [Sorte; 5] = [
            ("melange", 0, "tourelle_normale_1", 6, vec![]),
            ("masse", 0, "tourelle_normale_1", 6, vec![("gru", 40)]),
            (
                "tanks",
                0,
                "tourelle_normale_1",
                6,
                vec![("beh", 8), ("cafard", 4)],
            ),
            (
                "kamikazes",
                0,
                "tourelle_normale_1",
                6,
                vec![("chancre", 12), ("gru", 10)],
            ),
            ("melange fort", 14, "tourelle_normale_2", 10, vec![]),
        ];
        std::thread::scope(|s| {
            for (nom, niveau, objet, nombre, unites) in &sortes {
                let (depart, plans) = (&depart, &plans);
                s.spawn(move || {
                    let mut etat = depart.clone();
                    etat.vague = None;
                    if *niveau > 0 {
                        for b in etat.batiments.values_mut() {
                            b.niveau = *niveau;
                        }
                    }
                    etat.tourelles = vec![objet.to_string(); *nombre];
                    etat.ajouter("perimetre:munitions_normale", 3_000.0);
                    let i = t + 40 * 86_400;
                    let melange: Vec<(String, usize)> = if unites.is_empty() {
                        crate::hordes::unites(d, 18, false)
                    } else {
                        unites.iter().map(|(g, n)| (g.to_string(), *n)).collect()
                    };
                    let mesure = crate::hordes::a_sa_mesure(d, &etat, 0, &melange, i);
                    for force in [1.0, 1.5, 2.0] {
                        let horde = crate::hordes::echelle(&mesure, force);
                        let mut compte = [[0usize; 5]; 3];
                        let (mut def, mut best, mut longueur) = ((0, 0.0), (0, 0.0), 0);
                        let (tirages, essais) = (10, 12);
                        for g in 0..tirages {
                            let m = manoeuvres(d, &horde, (i + g * 991, 3));
                            let mut meilleur = (f64::MIN, 0, 0.0, plans[0]);
                            for o in plans {
                                let (mut tenues, mut degats) = (0, 0.0);
                                for k in 0..essais {
                                    let plan = Plan { regles: &d.plan_defense, camp: Camp::Defenseur, ordres: *o, manoeuvres: m };
                                    let c = crate::combat::jouer_au_plan(d, &etat, 0, &horde, i + 9_000 + k * 7_919, Some(plan));
                                    longueur += usize::from(*o == [Volonte; 3]) * c.salves.len();
                                    let x = c.defense.unwrap();
                                    tenues += usize::from(x.repoussee);
                                    degats += x.degats_pct + x.bouclier_pct;
                                }
                                if *o == [Volonte; 3] {
                                    def = (def.0 + tenues, def.1 + degats);
                                }
                                let note = tenues as f64 - degats * 0.15;
                                if note > meilleur.0 {
                                    meilleur = (note, tenues, degats, *o);
                                }
                            }
                            best = (best.0 + meilleur.1, best.1 + meilleur.2);
                            for (k, o) in meilleur.3.iter().enumerate() {
                                compte[k][ordres.iter().position(|x| x == o).unwrap()] += 1;
                            }
                        }
                        let n = (tirages * essais) as f64;
                        println!(
                            "{nom:<13} ×{force} {:>3} unités, {:>4.1} salves : défaut {:>3.0}% -{:.2} | meilleur {:>3.0}% -{:.2} | V/B/C/S/R par temps {compte:?}",
                            crate::hordes::total(&horde),
                            longueur as f64 / n,
                            100.0 * def.0 as f64 / n, def.1 / n,
                            100.0 * best.0 as f64 / n, best.1 / n,
                        );
                    }
                });
            }
        });
    }
}
