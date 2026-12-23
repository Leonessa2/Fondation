//! D1588 (Preda, 23/12 : « il doit être l'investigateur du déclenchement de la quête et pas juste cliquer pour faire venir la
//! horde à lui ; il doit par exemple charger une toxine et la porter jusqu'à un nid de la couvée pour déclencher l'attaque de
//! la couvée sur sa base ; la première quête, ce sera sur une petite couvée, ensuite une plus grosse, et après la couvée
//! mère ») : la quête de la toxine. Trois étapes, trois doses : une flotte charge la toxine (une mission de Preum's), la porte
//! au nid et la verse ; le nid se réveille `reveil_s` plus tard et marche sur la base du colon. Rien n'est payé, ni avant ni
//! après : le colon se défend avec ce qu'il a, ou n'y va pas. L'étape est faite quand la horde est repoussée.
//!
//! D1545 (« réveiller un nid pour subir sa vague afin de soulager un front / des bastions ») : le nid qui pressait un bastion
//! le laisse tranquille `repit_h` heures. La quête finie, une dose à la fois reste à porter à ces nids-là.
//!
//! Le nid, ses unités et sa marche sont ceux du serveur (`serveur::toxine`) ; ici, les règles, le choix du nid, l'aperçu et
//! l'issue.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::combat::{EstimationVague, TIRAGES};
use crate::donnees::{Donnees, Mission, Point};
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::hordes;
use crate::trajets::{self, distance};

/// Les règles de la quête (bloc `[toxine]` de `donnees/missions.toml`). PROVISOIRE.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesToxine {
    /// Le temps que met la toxine à agir : la flotte s'éloigne, puis la horde part.
    #[ts(type = "number")]
    pub reveil_s: i64,
    /// Le temps pendant lequel le nid réveillé ne frappe plus son bastion, depuis le départ de sa horde (heures réelles).
    pub repit_h: f64,
    /// La quête finie : le temps entre deux doses (heures réelles).
    pub repos_h: f64,
    /// La toxine rend le nid fou : sa horde court, ce nombre de fois plus vite qu'une horde qui marche.
    pub course: f64,
    /// Et elle est là au plus tard ce temps après son départ (heures réelles), aussi loin que soit le nid.
    pub trajet_max_h: f64,
    /// La quête finie, la dose se règle sur la base (D1570) : la plus grande horde qu'elle repousse encore ce nombre de fois
    /// sur cent.
    pub chances_visees_pct: f64,
}

/// Le nid où porter une dose.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum NidVise {
    /// La plus jeune des couvées proches de la base.
    Petit,
    /// Une couvée qui presse un bastion : le bastion le plus abîmé d'abord.
    Front,
    /// La couvée mère : le grand nid.
    Mere,
}

/// Ce qu'une mission de toxine a de plus qu'une course.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct DoseToxine {
    pub nid: NidVise,
    /// La force de la horde que cette dose réveille (la puissance de ses unités). Zéro : réglée sur la base.
    pub force: f64,
    /// Le niveau de couvée, au plus, dont viennent ses unités : une petite dose ne réveille pas les monstres.
    pub niveau_max: usize,
    #[ts(type = "number")]
    pub reputation: i64,
    /// La quête finie : cette dose se reporte autant de fois qu'on veut.
    #[serde(default)]
    pub repete: bool,
}

/// Une dose versée, dont la horde n'est pas encore partie.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DoseVersee {
    pub mission: String,
    pub ruche: usize,
    #[ts(type = "number")]
    pub le: i64,
}

/// Où en est la quête d'une base (les étapes faites sont dans `EtatBase::missions_faites`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EtatToxine {
    /// Le nid de la mission marquée : il ne change plus en route.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub nid: Option<usize>,
    /// Versée : le serveur fait partir la horde tout de suite après l'action.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub versee: Option<DoseVersee>,
    /// La dernière dose versée.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub le: Option<i64>,
}

/// D'où vient une horde réveillée : la mission, et le bastion que son nid pressait.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VagueToxine {
    pub mission: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub bastion: Option<usize>,
}

/// Ce que fera la dose du moment : le nid, ce qui en sort, et ce que vaut la base contre elle à cet instant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ApercuToxine {
    pub mission: String,
    pub ruche: usize,
    pub niveau: usize,
    /// Le bastion que ce nid presse, et son état.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub bastion: Option<(usize, f64)>,
    pub aerienne: bool,
    pub unites: Vec<(String, usize)>,
    /// Du moment où la dose est versée à l'arrivée de la horde sur la base.
    #[ts(type = "number")]
    pub delai_s: i64,
    pub chances: EstimationVague,
}

/// Pourquoi une dose ne se verse pas maintenant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum EmpecheToxine {
    /// Une horde vient déjà sur la base.
    Attaque,
    /// La dernière dose est trop récente (`repos_h`, la quête finie).
    Repos,
}

/// Les couvées les plus proches parmi lesquelles se choisit la plus jeune.
const VOISINES: usize = 6;
/// D1570 : les unités ajoutées une par une à une horde, au plus (chacune se rejoue `TIRAGES` fois).
const RENFORTS_MAX: usize = 30;

pub fn regles(d: &Donnees) -> &ReglesToxine {
    &d.missions.toxine
}

/// La dose à porter maintenant : la première étape qui n'est pas faite ; la quête finie, celle qui se reporte.
pub fn du_moment<'a>(d: &'a Donnees, etat: &EtatBase) -> Option<&'a Mission> {
    d.missions.missions.iter().find(|m| {
        m.toxine
            .as_ref()
            .is_some_and(|x| x.repete || !etat.missions_faites.contains(&m.id))
    })
}

/// Les étapes de la quête déjà faites.
pub fn etapes_faites(d: &Donnees, etat: &EtatBase) -> usize {
    d.missions
        .missions
        .iter()
        .filter(|m| m.toxine.is_some() && etat.missions_faites.contains(&m.id))
        .count()
}

/// Les couvées debout, la plus proche de `de` d'abord.
fn debout(d: &Donnees, etat: &EtatBase, de: Point, instant: i64) -> Vec<(usize, Point, f64)> {
    let mut v: Vec<(usize, Point, f64)> = crate::combat::toutes_ruches(d, etat)
        .into_iter()
        .filter(|&r| !crate::combat::repousse(d, etat, r, instant))
        .filter(|r| etat.couvees.get(r).is_none_or(|c| c.nee_le <= instant))
        .filter_map(|r| crate::combat::lieu_ruche(d, etat, r).map(|p| (r, p, distance(de, p))))
        .collect();
    v.sort_by(|a, b| a.2.total_cmp(&b.2));
    v
}

/// Le nid où porter cette dose, choisi pour cette base à cet instant.
pub fn choisir(d: &Donnees, etat: &EtatBase, vise: NidVise, instant: i64) -> Option<usize> {
    let base = etat.position(d);
    if vise == NidVise::Mere {
        return debout(d, etat, d.carte.nid, instant).first().map(|x| x.0);
    }
    let tous = debout(d, etat, base, instant);
    if vise == NidVise::Front {
        let presse = tous
            .iter()
            .filter_map(|&(r, p, e)| {
                let b = hordes::bastion_attire(d, &etat.bastions, p)?;
                Some((r, etat.bastions.get(&b)?.etat_pct, e))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1).then(a.2.total_cmp(&b.2)));
        if let Some((r, _, _)) = presse {
            return Some(r);
        }
    }
    // Celles qu'une route mène à la base, s'il y en a.
    let terrain = etat.terrain(d, instant);
    let par_route: Vec<(usize, Point, f64)> = tous
        .iter()
        .filter(|x| trajets::atteignable(base, x.1, terrain))
        .take(VOISINES)
        .copied()
        .collect();
    let voisines = if par_route.is_empty() {
        &tous[..tous.len().min(VOISINES)]
    } else {
        &par_route[..]
    };
    let niveau = |r: usize| crate::combat::niveau_ruche(d, etat, r, instant);
    let ordre = |a: &&(usize, Point, f64), b: &&(usize, Point, f64)| {
        let n = niveau(a.0).cmp(&niveau(b.0));
        // Une plus grosse couvée quand aucune ne presse un bastion ; la plus petite pour la première étape.
        let n = if vise == NidVise::Front {
            n.reverse()
        } else {
            n
        };
        n.then(a.2.total_cmp(&b.2))
    };
    voisines.iter().min_by(ordre).map(|x| x.0)
}

/// Le nid de cette mission : celui choisi en la marquant, tant qu'il est debout.
pub fn nid(d: &Donnees, etat: &EtatBase, dose: &DoseToxine, instant: i64) -> Option<usize> {
    let en_cours = etat.toxine.nid.filter(|&r| {
        crate::combat::lieu_ruche(d, etat, r).is_some()
            && !crate::combat::repousse(d, etat, r, instant)
    });
    en_cours.or_else(|| choisir(d, etat, dose.nid, instant))
}

/// Ce qui empêche de verser cette dose à cet instant.
pub fn empeche(
    d: &Donnees,
    etat: &EtatBase,
    dose: &DoseToxine,
    instant: i64,
) -> Option<EmpecheToxine> {
    if etat.tutoriel < TUTO_LIBRE || etat.vague.is_some() || etat.toxine.versee.is_some() {
        return Some(EmpecheToxine::Attaque);
    }
    (dose.repete && libre_le(d, etat).is_some_and(|t| instant < t)).then_some(EmpecheToxine::Repos)
}

/// La quête finie : quand la dose suivante peut être versée.
pub fn libre_le(d: &Donnees, etat: &EtatBase) -> Option<i64> {
    etat.toxine
        .le
        .map(|t| t + (regles(d).repos_h * 3600.0) as i64)
}

/// Vrai si un nid réveillé par une horde partie à `depart` laisse encore son bastion tranquille.
pub fn en_repit(d: &Donnees, depart: i64, instant: i64) -> bool {
    depart <= instant && instant < depart + (regles(d).repit_h * 3600.0) as i64
}

/// La horde que réveille cette dose, prise aux unités que ce nid a prêtes (`dispo`). Sa force est celle de la dose, pas celle
/// de la base : le colon qui n'est pas prêt n'y va pas.
pub fn horde(
    d: &Donnees,
    etat: &EtatBase,
    dose: &DoseToxine,
    (ruche, aerienne): (usize, bool),
    instant: i64,
    dispo: usize,
) -> Vec<(String, usize)> {
    let niveau = crate::combat::niveau_ruche(d, etat, ruche, instant).min(dose.niveau_max);
    let melange = hordes::unites(d, niveau, aerienne);
    let unites = if dose.force > 0.0 {
        a_cette_force(d, &melange, dose.force)
    } else {
        a_sa_mesure(d, etat, ruche, &melange, instant, dispo)
    };
    hordes::ramener(&unites, dispo)
}

/// Une horde de cette force : le mélange du nid à l'échelle, puis les plus faibles une par une jusqu'au compte. Les gros
/// monstres d'un vieux nid tombaient tous à l'arrondi : sa petite horde n'était plus qu'une bête seule.
fn a_cette_force(d: &Donnees, melange: &[(String, usize)], voulue: f64) -> Vec<(String, usize)> {
    let mut horde = hordes::a_l_echelle(d, melange, voulue / hordes::force(d, melange).max(1e-9));
    let Some(g) = hordes::plus_faible_frappeur(d, melange) else {
        return horde;
    };
    let une = hordes::force(d, &[(g.clone(), 1)]).max(1e-9);
    let manque = ((voulue - hordes::force(d, &horde)) / une).round().max(0.0) as usize;
    match horde.iter_mut().find(|(u, _)| u == g) {
        Some((_, n)) => *n += manque,
        None if manque > 0 => horde.push((g.clone(), manque)),
        None => {}
    }
    horde
}

/// D1570 : la plus grande horde que cette base repousse encore `chances_visees_pct` fois sur cent, telle qu'elle est.
fn a_sa_mesure(
    d: &Donnees,
    etat: &EtatBase,
    ruche: usize,
    unites: &[(String, usize)],
    instant: i64,
    dispo: usize,
) -> Vec<(String, usize)> {
    let visees = regles(d).chances_visees_pct;
    let tenue = |h: &[(String, usize)]| chances(d, etat, ruche, h, instant).repoussee_pct >= visees;
    let k = hordes::la_plus_grande(unites, tenue);
    let mut horde = hordes::a_l_echelle(d, unites, k);
    // Les gros monstres d'un vieux nid entrent d'un bloc : entre deux échelles, la horde passait de « sans danger » à
    // « perdu ». Elle se complète avec les plus faibles du nid, une par une.
    let Some(g) = hordes::plus_faible_frappeur(d, unites) else {
        return horde;
    };
    for _ in 0..RENFORTS_MAX {
        if hordes::total(&horde) >= dispo {
            break;
        }
        let mut plus = horde.clone();
        match plus.iter_mut().find(|(u, _)| u == g) {
            Some((_, n)) => *n += 1,
            None => plus.push((g.clone(), 1)),
        }
        if !tenue(&plus) {
            break;
        }
        horde = plus;
    }
    horde
}

/// Les chances de la base contre cette horde, comme pour une vague annoncée (D1437).
pub fn chances(
    d: &Donnees,
    etat: &EtatBase,
    ruche: usize,
    unites: &[(String, usize)],
    arrivee: i64,
) -> EstimationVague {
    crate::combat::estimer_horde(d, etat, ruche, unites, arrivee, TIRAGES)
}

/// Une horde réveillée, prête à partir.
#[derive(Debug, Clone)]
pub struct Reveillee {
    pub aerienne: bool,
    pub unites: Vec<(String, usize)>,
    pub chemin: trajets::Chemin,
    pub depart: i64,
    pub arrivee: i64,
}

/// La horde de ce nid, son chemin vers la base et ses heures, la dose étant versée à `instant` : au sol, ou par les airs si
/// aucun chemin n'y mène. Rien si le nid n'a aucune unité prête (`dispo`) ou aucun chemin.
pub fn reveiller(
    d: &Donnees,
    etat: &EtatBase,
    dose: &DoseToxine,
    ruche: usize,
    instant: i64,
    dispo: usize,
) -> Option<Reveillee> {
    let de = crate::combat::lieu_ruche(d, etat, ruche)?;
    let vers = etat.position(d);
    let depart = instant + regles(d).reveil_s;
    let max_s = regles(d).trajet_max_h * 3600.0;
    let tracer = |air: bool| {
        let unites = horde(d, etat, dose, (ruche, air), instant, dispo);
        if unites.is_empty() || !hordes::frappe_au_sol(d, &unites) {
            return None;
        }
        let (chemin, arrivee) = hordes::tracer(d, &etat.ruptures, de, vers, air, depart)
            .filter(|(c, _)| !c.is_empty())?;
        let court = (arrivee - depart) as f64 / regles(d).course.max(1.0);
        let arrivee = depart + court.min(max_s).round() as i64;
        Some(Reveillee {
            aerienne: air,
            unites,
            chemin,
            depart,
            arrivee,
        })
    };
    tracer(false).or_else(|| tracer(true))
}

/// L'aperçu de la dose du moment, versée à `instant`.
pub fn apercu(d: &Donnees, etat: &EtatBase, instant: i64, dispo: usize) -> Option<ApercuToxine> {
    let m = du_moment(d, etat)?;
    let dose = m.toxine.as_ref()?;
    let ruche = nid(d, etat, dose, instant)?;
    let h = reveiller(d, etat, dose, ruche, instant, dispo)?;
    let bastion = bastion_presse(d, etat, ruche);
    Some(ApercuToxine {
        mission: m.id.clone(),
        ruche,
        niveau: crate::combat::niveau_ruche(d, etat, ruche, instant),
        bastion: bastion.and_then(|b| etat.bastions.get(&b).map(|x| (b, x.etat_pct))),
        aerienne: h.aerienne,
        chances: chances(d, etat, ruche, &h.unites, h.arrivee),
        unites: h.unites,
        delai_s: h.arrivee - instant,
    })
}

/// Le bastion que ce nid presse.
pub fn bastion_presse(d: &Donnees, etat: &EtatBase, ruche: usize) -> Option<usize> {
    let p = crate::combat::lieu_ruche(d, etat, ruche)?;
    hordes::bastion_attire(d, &etat.bastions, p)
}

/// La horde devient celle qui marche sur la base.
pub fn annoncer(d: &Donnees, etat: &mut EtatBase, versee: &DoseVersee, h: &Reveillee) {
    let bastion = bastion_presse(d, etat, versee.ruche);
    etat.vague = Some(crate::combat::Vague {
        ruche: versee.ruche,
        arrivee: h.arrivee,
        unites: h.unites.clone(),
        aerienne: h.aerienne,
        tutoriel: false,
        toxine: Some(VagueToxine {
            mission: versee.mission.clone(),
            bastion,
        }),
    });
}

/// Sans serveur (le joueur simulé, les essais) : la horde de la dose versée part, d'un nid qui a tout ce qu'il faut.
pub fn lancer_seul(d: &Donnees, etat: &mut EtatBase) {
    let Some(versee) = etat.toxine.versee.take() else {
        return;
    };
    let dose = d.mission(&versee.mission).and_then(|m| m.toxine.as_ref());
    if let Some(h) =
        dose.and_then(|dose| reveiller(d, etat, dose, versee.ruche, versee.le, usize::MAX))
    {
        annoncer(d, etat, &versee, &h);
    }
}

/// La horde réveillée est passée. Repoussée : l'étape est faite, et la réputation du colon monte. Sinon, elle reste à refaire.
pub fn conclure(
    d: &Donnees,
    etat: &mut EtatBase,
    toxine: &VagueToxine,
    repoussee: bool,
    instant: i64,
) {
    let dose = d.mission(&toxine.mission).and_then(|m| m.toxine.as_ref());
    if let Some(dose) = dose.filter(|_| repoussee) {
        if !dose.repete && !etat.missions_faites.contains(&toxine.mission) {
            etat.missions_faites.push(toxine.mission.clone());
        }
        crate::capitale::reputation(etat, "toxine", dose.reputation, instant);
    }
    let fait = crate::journal::Evenement::NidReveille {
        mission: Some(toxine.mission.clone()),
        bastion: toxine.bastion,
        repoussee,
    };
    crate::journal::noter(etat, instant, fait);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{jouer_avec, prise_en_main_jouee, Action, Refus};
    use crate::donnees::{donnees, donnees_de, PLANETES_OUVERTES};
    use crate::types::IdBatiment;

    fn base(tourelles: usize) -> EtatBase {
        let mut e = EtatBase::arrivee_sur("teide", 0);
        e.tutoriel = TUTO_LIBRE;
        e.premiere_horde = true;
        e.vague = None;
        e.tourelles = vec!["tourelle_magique_0".into(); tourelles];
        e.installes.push(IdBatiment::Perimetre);
        for b in e.batiments.values_mut() {
            b.integrite = 100.0;
        }
        e.entrepot
            .insert("perimetre:munitions_magique".into(), 5_000.0);
        e
    }

    fn doses(d: &Donnees) -> Vec<&Mission> {
        d.missions
            .missions
            .iter()
            .filter(|m| m.toxine.is_some())
            .collect()
    }

    /// Une base sortie de la prise en main, la horde de démonstration passée.
    fn sortie(planete: &str, depart: i64) -> (EtatBase, i64) {
        let (mut e, t) = prise_en_main_jouee(planete, depart).unwrap();
        let t = t + 60;
        crate::temps::avancer_avec(donnees_de(planete), &mut e, t);
        (e, t)
    }

    #[test]
    #[ignore = "banc de mesure"]
    fn banc_de_la_toxine() {
        for planete in PLANETES_OUVERTES {
            let d = donnees_de(planete);
            let (depart, t) = sortie(planete, 1_797_206_400);
            for m in doses(d) {
                let dose = m.toxine.as_ref().unwrap();
                let (mut aller, mut porter, mut horde_h) = (vec![], vec![], vec![]);
                let (mut sans_route, mut par_air, mut memes) = (0, 0, 0);
                for e in &d.carte.emplacements {
                    let mut etat = depart.clone();
                    etat.emplacement = e.lieu;
                    etat.flottes[0].position = e.point;
                    let Some(ruche) = choisir(d, &etat, dose.nid, t) else {
                        sans_route += 1;
                        continue;
                    };
                    memes += usize::from(
                        dose.nid == NidVise::Front
                            && choisir(d, &etat, NidVise::Petit, t) == Some(ruche),
                    );
                    let s = crate::missions::situer(d, &etat, m, t).unwrap();
                    let route = |etat: &EtatBase, vers| {
                        crate::flottes::trajet_ou_refus(d, etat, 0, vers, t).map(|r| r.arrivee - t)
                    };
                    let a = route(&etat, s.retrait);
                    etat.flottes[0].position = s.retrait;
                    let b = route(&etat, s.livraison);
                    match (a, b) {
                        (Ok(a), Ok(b)) => {
                            aller.push(a);
                            porter.push(b);
                        }
                        x => {
                            sans_route += 1;
                            if sans_route < 4 {
                                println!("  {planete} {} {} : {x:?}", m.id, e.lieu);
                            }
                        }
                    }
                    if dose.force > 0.0 {
                        if let Some(h) = reveiller(d, &etat, dose, ruche, t, usize::MAX) {
                            horde_h.push(h.arrivee - t);
                            par_air += usize::from(h.aerienne);
                        }
                    }
                }
                let q = |v: &mut Vec<i64>| {
                    v.sort_unstable();
                    let g = |p: usize| v.get(v.len() * p / 100).map_or(0, |x| x / 60);
                    format!("{}/{}/{} min", g(0), g(50), g(99))
                };
                println!("{planete} {:15} aller {} · porter {} · horde {} · sans route {sans_route} · par air {par_air} · même nid {memes}", m.id, q(&mut aller), q(&mut porter), q(&mut horde_h));
            }
        }
        let d = donnees();
        for m in doses(d) {
            let dose = m.toxine.as_ref().unwrap();
            for force in [0.4, 0.5, 0.7, 1.0, 1.1, 1.2, 1.4, 1.5, 1.6, 2.0] {
                let mut dose = dose.clone();
                if dose.force == 0.0 {
                    continue;
                }
                dose.force = force;
                let mut ligne = String::new();
                let mut unites = vec![];
                for (n, g) in [
                    (3, 0),
                    (3, 1),
                    (4, 0),
                    (4, 1),
                    (5, 1),
                    (6, 1),
                    (7, 1),
                    (8, 1),
                    (6, 2),
                    (8, 2),
                    (10, 2),
                ] {
                    let mut e = base(n);
                    e.tourelles = vec![format!("tourelle_magique_{g}"); n];
                    let mut c = (0.0, 0.0);
                    for k in 0..4 {
                        let t = 30 * 86_400 + k * 7_919;
                        let h = horde(d, &e, &dose, (0, false), t, usize::MAX);
                        let x = chances(d, &e, 0, &h, t + 9_000);
                        c.0 += x.repoussee_pct / 4.0;
                        c.1 += x.degats_pct / 4.0;
                        unites = h;
                    }
                    ligne += &format!(" {n}×{g} {:.0}%", c.0);
                }
                println!("{} force {force} :{ligne} · {unites:?}", m.id);
            }
        }
    }

    /// Les étapes viennent dans l'ordre, puis la dose de rappel, sans fin.
    #[test]
    fn les_doses_viennent_dans_l_ordre() {
        let d = donnees();
        let mut e = base(4);
        let ordre: Vec<&str> = doses(d).iter().map(|m| m.id.as_str()).collect();
        assert_eq!(ordre.len(), 4);
        for (k, id) in ordre.iter().enumerate() {
            assert_eq!(du_moment(d, &e).unwrap().id, *id);
            assert_eq!(etapes_faites(d, &e), k);
            let hors: Vec<_> = ordre.iter().filter(|x| *x != id).collect();
            for autre in hors {
                let suivre = Action::SuivreMission {
                    mission: autre.to_string(),
                };
                assert!(jouer_avec(d, &mut e.clone(), &suivre, 10).is_err());
            }
            let toxine = VagueToxine {
                mission: id.to_string(),
                bastion: Some(0),
            };
            let avant = (e.tx, e.reputation);
            conclure(d, &mut e, &toxine, false, 10);
            assert_eq!((e.tx, e.reputation), avant, "passée : rien n'est fait");
            assert_eq!(du_moment(d, &e).unwrap().id, *id);
            conclure(d, &mut e, &toxine, true, 10);
            assert_eq!(e.tx, avant.0, "rien n'est payé");
            assert!(e.reputation > avant.1);
        }
        assert_eq!(du_moment(d, &e).unwrap().id, ordre[3]);
    }

    /// La première étape entière, depuis chacune des trois planètes : charger la toxine, la porter, la verser ; le nid
    /// marche sur la base dix minutes plus tard, et rien n'est payé.
    #[test]
    fn la_premiere_dose_se_porte_au_nid() {
        for planete in PLANETES_OUVERTES {
            let d = donnees_de(planete);
            let (mut e, t) = sortie(planete, 1_797_206_400);
            let m = du_moment(d, &e).unwrap().clone();
            let suivre = Action::SuivreMission {
                mission: m.id.clone(),
            };
            jouer_avec(d, &mut e, &suivre, t).unwrap();
            let vise = e.toxine.nid.expect("le nid est choisi");
            let s = crate::missions::trouver(d, &e, &m.id, t).unwrap();
            assert_eq!(
                Some(s.livraison),
                crate::combat::lieu_ruche(d, &e, vise),
                "{planete}"
            );
            // Loin du nid, ou sans la dose, rien ne se verse.
            let livrer = Action::Livrer { flotte: 0 };
            assert!(jouer_avec(d, &mut e, &livrer, t).is_err());
            let mut t = t;
            for (lieu, geste) in [
                (s.retrait, Action::Recuperer { flotte: 0 }),
                (s.livraison, livrer.clone()),
            ] {
                let aller = Action::Deplacer {
                    flotte: 0,
                    x: lieu[0],
                    y: lieu[1],
                };
                jouer_avec(d, &mut e, &aller, t).unwrap();
                t = e.flottes[0].trajet.as_ref().unwrap().arrivee + 1;
                jouer_avec(d, &mut e, &geste, t).unwrap();
            }
            let tx = e.tx;
            assert_eq!(e.flottes[0].mission, None);
            assert_eq!(e.mission, None);
            lancer_seul(d, &mut e);
            let v = e.vague.clone().expect("la horde vient");
            assert_eq!(v.ruche, vise);
            assert!(v.arrivee > t + regles(d).reveil_s, "{planete}");
            assert_eq!(
                empeche(d, &e, m.toxine.as_ref().unwrap(), t),
                Some(EmpecheToxine::Attaque)
            );
            crate::temps::avancer_avec(d, &mut e, v.arrivee + 5);
            let x = e.combats.last().unwrap().defense.clone().unwrap();
            assert_eq!(x.toxine.unwrap().mission, m.id);
            assert_eq!(e.missions_faites.contains(&m.id), x.repoussee, "{planete}");
            let verse = e.journal.iter().any(|x| {
                matches!(&x.quoi, crate::journal::Evenement::AideDeveloppement { tx, .. } if *tx > 0)
            });
            assert!(verse || e.tx <= tx, "{planete} : rien n'est payé");
        }
    }

    /// Une seule horde à la fois ; la quête finie, un temps entre deux doses.
    #[test]
    fn une_dose_attend_la_fin_de_l_attaque() {
        let d = donnees();
        let (mut e, t) = sortie("teide", 1_797_206_400);
        e.vague = None;
        let (premiere, rappel) = (doses(d)[0].clone(), doses(d)[3].clone());
        let (premiere, rappel) = (premiere.toxine.unwrap(), rappel.toxine.unwrap());
        e.toxine.le = Some(t - 60);
        assert_eq!(empeche(d, &e, &premiere, t), None);
        assert_eq!(empeche(d, &e, &rappel, t), Some(EmpecheToxine::Repos));
        let libre = libre_le(d, &e).unwrap();
        assert_eq!(empeche(d, &e, &rappel, libre), None);
        e.flottes[0].mission = Some("toxine_petite".into());
        e.vague = Some(crate::combat::Vague {
            ruche: 0,
            arrivee: t + 600,
            unites: vec![("gru".into(), 1)],
            aerienne: false,
            tutoriel: false,
            toxine: None,
        });
        assert_eq!(empeche(d, &e, &premiere, t), Some(EmpecheToxine::Attaque));
        let nid = nid(d, &e, &premiere, t).unwrap();
        e.flottes[0].position = crate::combat::lieu_ruche(d, &e, nid).unwrap();
        e.calcule_le = t;
        assert_eq!(
            jouer_avec(d, &mut e, &Action::Livrer { flotte: 0 }, t),
            Err(Refus::HordeDejaLa)
        );
    }

    #[test]
    fn le_nid_reveille_laisse_le_bastion_tranquille_un_temps() {
        let d = donnees();
        let fin = (regles(d).repit_h * 3600.0) as i64;
        assert!(en_repit(d, 100, 100));
        assert!(en_repit(d, 100, 99 + fin));
        assert!(!en_repit(d, 100, 100 + fin));
    }
}
