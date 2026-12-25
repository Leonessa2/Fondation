//! D952 : le pillage d'un train par une autre planète (D948, Preda, 12/12 : « le train est visible et attaquable
//! par les autres planètes, mais rapide » ; « pillé : l'expéditeur perd son colis sans remboursement, le Logistic
//! n'est pas payé, le voleur gagne »).
//!
//! Une flotte armée en escale sur la planète part couper la route d'un train chargé d'une course. Le moteur cherche le
//! premier point de sa ligne qu'elle atteint avant lui (sinon le train est trop rapide), joue le combat tout de suite
//! (le train ne change plus en route : ses tourelles et ses munitions sont celles du départ) et le garde sur la flotte.
//! Ses suites tombent à l'heure de la rencontre, quand le temps de la base de l'assaillant y arrive : blessures,
//! munitions brûlées, et le contenu du colis dans sa soute si la motrice est tombée. Le serveur tient la course, le
//! colis et le train du Logistic.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::combat::{self, Camp, Cible, Combat, Hasard, Profil, UniteCombat};
use crate::donnees::{Donnees, Point};
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::flottes::Flotte;
use crate::trajets;

/// Les points de la ligne essayés pour la rencontre.
const ESSAIS: usize = 64;
/// Le genre de la motrice et celui de ses tourelles, au combat.
pub const MOTRICE: &str = "train";
pub const TOURELLE: &str = "tourelle";

/// Un train en route, tel que le serveur le décrit : sa ligne, ses heures, son armement.
#[derive(Debug, Clone, PartialEq)]
pub struct TrainEnRoute {
    pub de: Point,
    pub vers: Point,
    /// L'heure où il part chargé de la gare `de`, et celle où il arrive à `vers`.
    pub depart: i64,
    pub arrivee: i64,
    pub tourelles: Vec<String>,
    pub munitions: BTreeMap<String, f64>,
    /// D1862 : la flotte du Support qui l'escorte, dans l'état où elle sera.
    pub escorte: Option<crate::escortes::EscorteEnRoute>,
}

impl TrainEnRoute {
    /// Où il est à cet instant (en gare avant son départ, à l'arrivée après).
    pub fn position(&self, instant: i64) -> Point {
        let part = ((instant - self.depart) as f64 / (self.arrivee - self.depart).max(1) as f64)
            .clamp(0.0, 1.0);
        [
            self.de[0] + (self.vers[0] - self.de[0]) * part,
            self.de[1] + (self.vers[1] - self.de[1]) * part,
        ]
    }
}

/// Un pillage en cours : la flotte file vers le point de rencontre. Le combat est déjà joué.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PillageTrain {
    /// La course visée (tenue par le serveur).
    pub course: String,
    /// Le Logistic dont c'est le train.
    pub logistic: String,
    #[ts(type = "[number, number]")]
    pub point: Point,
    #[ts(type = "number")]
    pub depart: i64,
    #[ts(type = "number")]
    pub rencontre: i64,
    /// La motrice est tombée : le colis est pris.
    pub pille: bool,
    /// Ce que la flotte emporte (ce qui tient dans sa soute).
    pub butin: BTreeMap<String, f64>,
    pub combat: Combat,
    /// D957 : une flotte de la planète du train lui a coupé la route : le combat, à son heure.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub interception: Option<Combat>,
}

/// D1479 : l'issue de l'attaque d'un train, dans le compte rendu que reçoivent le pilleur et le Logistic.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(default)]
pub struct IssueTrain {
    /// La base du pilleur (vide : un pillage parti avant D1479) et sa planète.
    pub pilleur: String,
    pub planete_pilleur: String,
    /// Le Logistic dont c'est le train (« Capitale » : un train d'État).
    pub logistic: String,
    /// La planète du train.
    pub planete: String,
    pub motrice_detruite: bool,
    /// La motrice est tombée et le pilleur tient encore : le colis est pris.
    pub pille: bool,
    /// Ce que le pilleur emporte.
    pub butin: BTreeMap<String, f64>,
    /// D1862 : le Support qui l'escortait.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub escorte: Option<crate::escortes::EscorteTrain>,
}

/// D957 : une flotte de la planète du train partie couper la route d'un pilleur : le combat, joué au départ, et le
/// pillage visé (tenu par le serveur).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Chasse {
    #[ts(type = "number")]
    pub pillage: i64,
    pub combat: Combat,
}

/// D958, D1155 : le train d'État `id` de la planète, sur le tronçon qu'il roule à l'instant `t` : sa ligne, ses heures,
/// ses tourelles ; et ce qu'il porte. Aucun s'il n'est pas en route (en gare, ou qu'il charge).
pub fn train_etat(
    d: &Donnees,
    res: &crate::trains_etat::ReseauEtat,
    id: u32,
    t: i64,
) -> Option<(TrainEnRoute, BTreeMap<String, f64>)> {
    let (de, point_vers, depart, arrivee) = crate::trains_etat::troncon(d, res, id, t)?;
    let t = &d.ligues.train;
    let mut munitions = BTreeMap::new();
    for objet in &t.capitale_tourelles {
        if let Some(m) = crate::armes::munition(&d.flottes.tourelles, objet) {
            *munitions.entry(m).or_insert(0.0) += t.capitale_munitions_kg;
        }
    }
    let contenu: BTreeMap<String, f64> = res
        .a_bord(id)
        .into_iter()
        .map(|(o, q)| {
            if o == "plaque" {
                (o, q.floor())
            } else {
                (o, q)
            }
        })
        .filter(|(_, q)| *q > 1e-9)
        .collect();
    Some((
        TrainEnRoute {
            de,
            vers: point_vers,
            depart,
            arrivee,
            tourelles: t.capitale_tourelles.clone(),
            munitions,
            escorte: None,
        },
        contenu,
    ))
}

/// L'issue d'un pillage, pour le serveur : la rencontre, si le train tombe, ce que ses tourelles n'ont pas tiré.
#[derive(Debug, Clone, PartialEq)]
pub struct Issue {
    pub point: Point,
    pub rencontre: i64,
    pub pille: bool,
    pub munitions: BTreeMap<String, f64>,
}

/// Le profil de la motrice : pas d'arme, l'armure et le blindage du train.
fn profil_motrice(d: &Donnees) -> Profil {
    let r = &d.ligues.train;
    let c = &d.flottes.combat;
    Profil {
        missiles: Vec::new(),
        contremesures: Vec::new(),
        armes: Vec::new(),
        armure: r.armure,
        blindage: (r.blindage / (r.blindage + c.blindage_moitie)).min(c.blindage_max),
        vole: false,
        kamikaze: false,
        pv: 1.0,
    }
}

/// Le premier point de la ligne du train que la flotte `numero`, partie de `depuis`, atteint avant lui.
pub fn rencontre(
    d: &Donnees,
    flotte: &Flotte,
    tutoriel: u8,
    depuis: Point,
    train: &TrainEnRoute,
    maintenant: i64,
) -> Option<(Point, i64)> {
    let vitesse = flotte.vitesse_u_s(d, tutoriel).max(1e-6);
    let debut = maintenant.max(train.depart);
    if train.arrivee <= debut {
        return None;
    }
    (1..ESSAIS).find_map(|k| {
        let quand = debut + (train.arrivee - debut) * k as i64 / ESSAIS as i64;
        let point = train.position(quand);
        let arrivee = maintenant + (trajets::distance(depuis, point) / vitesse).ceil() as i64;
        (arrivee <= quand && quand > maintenant).then_some((point, quand))
    })
}

/// Joue le combat de la flotte contre le train à la rencontre ; ne change rien. Rend le combat et les munitions qui
/// restent au train.
pub fn jouer(
    d: &Donnees,
    flotte: &Flotte,
    numero: usize,
    train: &TrainEnRoute,
    point: Point,
    instant: i64,
) -> (Combat, BTreeMap<String, f64>) {
    let mut unites = Vec::new();
    let mut profils = Vec::new();
    let mut sante = Vec::new();
    let mut soute = flotte.reserve();
    for i in combat::combattants(d, flotte) {
        let v = &flotte.vaisseaux[i];
        unites.push(UniteCombat {
            camp: Camp::Assaillant,
            genre: "tank".into(),
            vaisseau: Some(i),
            modele: Some(v.modele.clone()),
        });
        profils.push(soute.profil(d, v));
        sante.push(1.0 - v.degats_pct.clamp(0.0, 100.0) / 100.0);
    }
    unites.push(UniteCombat {
        camp: Camp::Defenseur,
        genre: MOTRICE.into(),
        vaisseau: None,
        modele: None,
    });
    profils.push(profil_motrice(d));
    sante.push(1.0);
    let mut munitions = train.munitions.clone();
    for objet in &train.tourelles {
        unites.push(UniteCombat {
            camp: Camp::Defenseur,
            genre: TOURELLE.into(),
            vaisseau: None,
            modele: None,
        });
        profils.push(combat::profil_tourelle(d, objet, &mut munitions));
        sante.push(1.0);
    }
    // D1862 : son escorte se bat avec lui.
    let mut escorte = None;
    if let Some(e) = &train.escorte {
        let premier = unites.len();
        let mut soute = e.flotte.reserve();
        for i in combat::combattants(d, &e.flotte) {
            let v = &e.flotte.vaisseaux[i];
            unites.push(UniteCombat {
                camp: Camp::Defenseur,
                genre: combat::SOUTIEN.into(),
                vaisseau: Some(i),
                modele: Some(v.modele.clone()),
            });
            profils.push(soute.profil(d, v));
            sante.push(1.0 - v.degats_pct.clamp(0.0, 100.0) / 100.0);
        }
        escorte = Some(crate::escortes::EscorteTrain {
            base: e.base.clone(),
            flotte: e.numero,
            premier,
            nombre: unites.len() - premier,
            prime_tx: 0,
            soin_tx: 0,
        });
    }
    // Ses tourelles et son escorte gardent la motrice : tant qu'il en reste une debout, elle est moins touchée.
    let gardes = [TOURELLE.to_string(), combat::SOUTIEN.to_string()];
    let regle = Cible {
        genre: MOTRICE,
        gardes: &gardes,
        gardes_max: 0,
    };
    let meteo = crate::dangers::meteo(d, point, instant);
    let (sante, salves) = combat::echanger(
        d,
        &unites,
        &profils,
        sante,
        &regle,
        Hasard::nouveau(instant, 0x7a1, numero),
        meteo.as_ref(),
    );
    let fin = sante.last().cloned().unwrap_or_default();
    let flotte_detruite = !combat::debout(&unites, &fin, Camp::Assaillant);
    let motrice_tombee = unites
        .iter()
        .zip(&fin)
        .any(|(u, &h)| u.genre == MOTRICE && h <= 0.0);
    let combat = Combat {
        train: Some(IssueTrain {
            motrice_detruite: motrice_tombee,
            pille: motrice_tombee && !flotte_detruite,
            escorte: escorte.filter(|e| e.nombre > 0),
            ..IssueTrain::default()
        }),
        horde: None,
        structure: None,
        instant,
        ruche: 0,
        niveau: 0,
        flotte: numero,
        unites,
        sante,
        salves,
        ruche_detruite: false,
        lieu: Some(point),
        flotte_detruite,
        defense: None,
        raid: None,
        interception: None,
        meteo,
        modeles: Vec::new(),
    };
    (combat, munitions)
}

/// Ce que la soute de la flotte peut prendre du contenu du colis : objet par objet, tant qu'il y a de la place.
pub fn butin(
    d: &Donnees,
    flotte: &Flotte,
    contenu: &BTreeMap<String, f64>,
) -> BTreeMap<String, f64> {
    let mut libre = (flotte.soute_max_kg(d) - flotte.soute_kg(d)).max(0.0);
    let mut pris = BTreeMap::new();
    for (objet, &quantite) in contenu {
        let unite = d.poids_kg(objet);
        let n = if unite <= 0.0 {
            quantite
        } else {
            let tient = libre / unite;
            let vrac = d.objet(objet).is_some_and(|f| f.vrac);
            quantite.min(if vrac { tient } else { tient.floor() })
        };
        if n > 1e-9 {
            libre -= n * unite;
            pris.insert(objet.clone(), n);
        }
    }
    pris
}

/// La flotte `numero`, en escale sur la planète `ici`, part piller le train d'une course. Vérifie tout, joue le combat
/// et le garde sur la flotte ; rend l'issue pour le serveur. Rien ne change si un refus tombe.
#[allow(clippy::too_many_arguments)]
pub fn partir(
    d: &Donnees,
    ici: &Donnees,
    etat: &mut EtatBase,
    numero: usize,
    course: &str,
    logistic: &str,
    train: &TrainEnRoute,
    contenu: &BTreeMap<String, f64>,
    maintenant: i64,
) -> Result<Issue, Refus> {
    let combat = |flotte: &Flotte, point: Point, quand: i64| {
        let (c, munitions) = jouer(d, flotte, numero, train, point, quand);
        let pille = c.train.as_ref().is_some_and(|t| t.pille);
        (c, munitions, pille)
    };
    lancer(
        d,
        ici,
        etat,
        (numero, course, logistic),
        train,
        contenu,
        maintenant,
        &combat,
    )
}

/// D960 (D955 : la flotte qui porte un colis à la gare est « attaquable en route ») : la flotte `numero`, en escale
/// sur la planète `ici`, part piller le convoi `convoi` (la flotte `numero_convoi` de l'expéditeur `expediteur`, sur sa
/// `route` de la base à la gare). Flotte contre flotte (le combat d'une interception, D688) : le convoi tombé, le colis
/// est pris. Rien ne change si un refus tombe.
#[allow(clippy::too_many_arguments)]
pub fn partir_convoi(
    d: &Donnees,
    ici: &Donnees,
    etat: &mut EtatBase,
    numero: usize,
    course: &str,
    expediteur: &str,
    (convoi, numero_convoi): (&Flotte, usize),
    route: &TrainEnRoute,
    contenu: &BTreeMap<String, f64>,
    maintenant: i64,
) -> Result<(Issue, Combat), Refus> {
    let combat = |flotte: &Flotte, point: Point, quand: i64| {
        let mut c = crate::interceptions::jouer(d, flotte, numero, convoi, numero_convoi, quand);
        c.lieu = Some(point);
        let pille =
            c.interception.as_ref().is_some_and(|i| i.pillard_detruit) && !c.flotte_detruite;
        (c, BTreeMap::new(), pille)
    };
    let issue = lancer(
        d,
        ici,
        etat,
        (numero, course, expediteur),
        route,
        contenu,
        maintenant,
        &combat,
    )?;
    let joue = etat.flottes[numero]
        .saut
        .as_ref()
        .and_then(|s| s.pillage.as_ref())
        .map(|p| p.combat.clone())
        .ok_or(Refus::DemandeInvalide)?;
    Ok((issue, joue))
}

/// Ce que le combat d'un pillage rend : le compte rendu, les munitions qui restent à la cible, et si elle tombe.
type Combattre<'a> = dyn Fn(&Flotte, Point, i64) -> (Combat, BTreeMap<String, f64>, bool) + 'a;

#[allow(clippy::too_many_arguments)]
fn lancer(
    d: &Donnees,
    ici: &Donnees,
    etat: &mut EtatBase,
    (numero, course, logistic): (usize, &str, &str),
    train: &TrainEnRoute,
    contenu: &BTreeMap<String, f64>,
    maintenant: i64,
    combattre: &Combattre,
) -> Result<Issue, Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    let tutoriel = etat.tutoriel;
    let flotte = etat
        .flottes
        .get(numero)
        .filter(|f| !f.vaisseaux.is_empty())
        .ok_or(Refus::EmplacementVide)?;
    if flotte
        .saut
        .as_ref()
        .is_some_and(|s| s.raid.is_some() || s.pillage.is_some())
    {
        return Err(Refus::FlotteOccupee);
    }
    let ville = flotte
        .escale(maintenant)
        .ok_or(Refus::PasSurPlace)?
        .to_string();
    if d.planete_de_ville(&ville).map(|p| p.id.as_str()) != Some(ici.planete.as_str()) {
        return Err(Refus::PasSurPlace);
    }
    if combat::combattants(d, flotte).is_empty() {
        return Err(Refus::SansArme);
    }
    let depuis = ici
        .carte
        .villes
        .get(&ville)
        .copied()
        .ok_or(Refus::PasSurPlace)?;
    let (point, quand) =
        rencontre(d, flotte, tutoriel, depuis, train, maintenant).ok_or(Refus::TrainTropRapide)?;
    let (mut combat, munitions, pille) = combattre(flotte, point, quand);
    let butin = if pille {
        butin(d, flotte, contenu)
    } else {
        BTreeMap::new()
    };
    if let Some(t) = combat.train.as_mut() {
        t.planete_pilleur = d.planete.clone();
        t.logistic = logistic.to_string();
        t.planete = ici.planete.clone();
        t.butin = butin.clone();
    }
    if let Some(saut) = etat.flottes[numero].saut.as_mut() {
        saut.pillage = Some(PillageTrain {
            course: course.to_string(),
            logistic: logistic.to_string(),
            point,
            depart: maintenant,
            rencontre: quand,
            pille,
            butin,
            combat,
            interception: None,
        });
    }
    Ok(Issue {
        point,
        rencontre: quand,
        pille,
        munitions,
    })
}

/// D1479 : le serveur signe l'attaque d'un train : le nom de la base du pilleur, que le moteur ne connaît pas. Rend le
/// combat, pour le Logistic (`prevenir`).
pub fn signer(etat: &mut EtatBase, numero: usize, pilleur: &str) -> Option<Combat> {
    let p = etat
        .flottes
        .get_mut(numero)?
        .saut
        .as_mut()?
        .pillage
        .as_mut()?;
    p.combat.train.as_mut()?.pilleur = pilleur.to_string();
    Some(p.combat.clone())
}

/// D1479 : l'attaque attend son heure sur le train du Logistic.
pub fn prevenir(etat: &mut EtatBase, combat: Combat) {
    if let Some(t) = etat.train.as_mut() {
        t.attaques.push(combat);
    }
}

/// D1479 : le pilleur est tombé avant la rencontre : le train n'est pas attaqué. Vrai si une attaque est effacée.
pub fn oublier(etat: &mut EtatBase, pilleur: &str, rencontre: i64) -> bool {
    let Some(t) = etat.train.as_mut() else {
        return false;
    };
    let avant = t.attaques.len();
    t.attaques.retain(|c| {
        c.instant != rencontre || c.train.as_ref().is_none_or(|x| x.pilleur != pilleur)
    });
    t.attaques.len() < avant
}

/// D1479 : les attaques de son train arrivées à leur heure : le rapport du Logistic.
fn recevoir(d: &Donnees, etat: &mut EtatBase, maintenant: i64) {
    let Some(train) = etat.train.as_mut() else {
        return;
    };
    let (dues, attendent): (Vec<_>, Vec<_>) = std::mem::take(&mut train.attaques)
        .into_iter()
        .partition(|c| c.instant <= maintenant);
    train.attaques = attendent;
    for combat in dues {
        if let Some(t) = &combat.train {
            let note = crate::journal::Evenement::TrainAttaque {
                pilleur: t.pilleur.clone(),
                pille: t.pille,
                flotte_detruite: combat.flotte_detruite,
            };
            crate::journal::noter(etat, combat.instant, note);
        }
        combat::garder(d, etat, combat, Camp::Defenseur);
    }
}

/// D1479 : le compte rendu d'un pillage parti avant D1479 : la motrice y tenait la place de la ruche.
fn rapport(d: &Donnees, p: PillageTrain, ville: &str) -> Combat {
    let mut combat = p.combat;
    if combat.train.is_none() {
        combat.train = Some(IssueTrain {
            pilleur: String::new(),
            planete_pilleur: d.planete.clone(),
            logistic: p.logistic,
            planete: d
                .planete_de_ville(ville)
                .map_or_else(String::new, |x| x.id.clone()),
            motrice_detruite: combat.ruche_detruite,
            pille: p.pille,
            butin: p.butin,
            escorte: None,
        });
        combat.ruche_detruite = false;
    }
    combat
}

/// D957 : la flotte `numero` de la planète du train coupe la route du pilleur (`pilleur`, sa flotte `numero_pilleur`,
/// partie de `depuis` vers le point de son pillage). Rend le trajet de l'intercepteur, le point et l'heure de la
/// rencontre ; aucun s'il n'arrive nulle part avant lui.
pub fn rattraper(
    d: &Donnees,
    etat: &EtatBase,
    numero: usize,
    depuis: Point,
    pillage: &PillageTrain,
    maintenant: i64,
) -> Result<Option<(crate::flottes::Trajet, Point, i64)>, Refus> {
    let raid = crate::raids::RaidEnRoute {
        base: String::new(),
        nom: pillage.logistic.clone(),
        point: pillage.point,
        depart: pillage.depart,
        arrivee: pillage.rencontre,
        demi_tour: None,
        charge: false,
        pille: Default::default(),
        detour: Vec::new(),
        eclaireur: false,
    };
    crate::interceptions::rencontre(d, etat, numero, depuis, &raid, maintenant)
}

/// D957 : le pilleur intercepté : le combat est gardé sur son pillage ; tombé à 0 %, il ne pille plus (il tombe à
/// l'heure de l'interception).
pub fn intercepte(etat: &mut EtatBase, numero: usize, combat: &Combat) {
    let detruit = combat
        .interception
        .as_ref()
        .is_some_and(|i| i.pillard_detruit);
    if let Some(p) = etat
        .flottes
        .get_mut(numero)
        .and_then(|f| f.saut.as_mut())
        .and_then(|s| s.pillage.as_mut())
    {
        if detruit {
            p.pille = false;
            p.butin.clear();
            p.rencontre = combat.instant;
        }
        p.interception = Some(combat.clone());
    }
}

/// D952 : les pillages arrivés à la rencontre : la flotte est blessée, a brûlé ses munitions, prend le butin et revient
/// à son escale ; à 0 %, sa soute perdue, elle est rapatriée à la base (D40). D957 : les interceptions de pilleurs
/// arrivées à leur heure, chez l'intercepteur comme chez le pilleur.
pub fn rentrer(d: &Donnees, etat: &mut EtatBase, maintenant: i64) {
    for numero in 0..etat.flottes.len() {
        let du = etat.flottes[numero]
            .chasse
            .as_ref()
            .is_some_and(|c| c.combat.instant <= maintenant);
        if du {
            if let Some(c) = etat.flottes[numero].chasse.take() {
                crate::interceptions::mener(d, etat, numero, &c.combat);
            }
        }
    }
    recevoir(d, etat, maintenant);
    let base = etat.position(d);
    for numero in 0..etat.flottes.len() {
        let du = etat.flottes[numero]
            .saut
            .as_ref()
            .and_then(|s| s.pillage.as_ref())
            .is_some_and(|p| p.rencontre <= maintenant);
        if !du {
            continue;
        }
        let Some((p, ville)) = etat.flottes[numero]
            .saut
            .as_mut()
            .and_then(|s| s.pillage.take().map(|p| (p, s.ville.clone())))
        else {
            continue;
        };
        // D957 : intercepté en route ; tombé, il ne va pas plus loin.
        if let Some(ic) = &p.interception {
            crate::interceptions::subir(d, etat, ic);
            if ic.interception.as_ref().is_some_and(|i| i.pillard_detruit) {
                continue;
            }
        }
        let flotte = &mut etat.flottes[numero];
        let fin = p.combat.sante.last().cloned().unwrap_or_default();
        combat::consommer(d, flotte, &p.combat, Camp::Assaillant);
        for (u, h) in p.combat.unites.iter().zip(&fin) {
            if let (Camp::Assaillant, Some(i)) = (u.camp, u.vaisseau) {
                if let Some(v) = flotte.vaisseaux.get_mut(i) {
                    // Blessé déjà par l'intercepteur : il garde le pire des deux.
                    v.degats_pct = v.degats_pct.max(((1.0 - h) * 100.0).clamp(0.0, 100.0));
                }
            }
        }
        let kg = crate::raids::kg_pille(d, &p.butin);
        if p.combat.flotte_detruite {
            flotte.tomber(d, base);
            flotte.saut = None;
        } else {
            for (objet, quantite) in &p.butin {
                *flotte.soute.entry(objet.clone()).or_insert(0.0) += quantite;
            }
        }
        let note = crate::journal::Evenement::TrainPille {
            flotte: numero,
            logistic: p.logistic.clone(),
            pille: p.pille,
            pille_kg: kg,
            flotte_detruite: p.combat.flotte_detruite,
        };
        crate::journal::noter(etat, p.rencontre, note);
        // D1479 : le combat rejoint les rapports, comme les autres. Pas celui d'un convoi (D960), flotte contre flotte.
        if p.combat.interception.is_none() {
            let combat = rapport(d, p, &ville);
            combat::garder(d, etat, combat, Camp::Assaillant);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::{donnees, donnees_de};
    use crate::flottes::{Saut, Vaisseau};

    /// Une flotte de `n` véhicules armés de `tourelles` tourelles chacun, en escale à `ville`.
    fn pilleurs(n: usize, tourelles: usize, ville: &str) -> Flotte {
        let d = donnees();
        let objet = "tourelle_percante_2";
        let mut f = Flotte::vide([0.0, 0.0]);
        for _ in 0..n {
            let mut v = Vaisseau::d_usine(d, "buggy");
            v.equipements.push("veh_combat".into());
            v.contenus.insert(
                "veh_combat".into(),
                [(objet.to_string(), tourelles as f64)].into(),
            );
            f.vaisseaux.push(v);
        }
        if let Some(m) = crate::armes::munition(&d.flottes.tourelles, objet) {
            f.soute.insert(
                m,
                d.flottes.tourelles.munitions_kg * (n * tourelles) as f64 * 3.0,
            );
        }
        f.saut = Some(Saut {
            ville: ville.into(),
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
        f
    }

    fn colon(flotte: Flotte) -> EtatBase {
        let mut etat = EtatBase::neuve(1_000);
        etat.tutoriel = TUTO_LIBRE;
        etat.flottes.push(flotte);
        etat
    }

    /// Un train d'Aliare qui part de Cendrelune dans `dans` secondes, pour un long trajet.
    fn train_d_aliare(dans: i64, tourelles: usize) -> (TrainEnRoute, &'static Donnees) {
        let ici = donnees_de("aliare");
        let ville = ici.carte.villes["cendrelune"];
        let loin = [ville[0] + 300.0, ville[1] + 200.0];
        let objet = "tourelle_percante_2";
        let munitions = crate::armes::munition(&donnees().flottes.tourelles, objet)
            .map(|m| (m, 1_000.0))
            .into_iter()
            .collect();
        (
            TrainEnRoute {
                de: ville,
                vers: loin,
                depart: 1_000 + dans,
                arrivee: 1_000 + dans + 3_600,
                tourelles: vec![objet.to_string(); tourelles],
                munitions,
                escorte: None,
            },
            ici,
        )
    }

    #[test]
    fn une_flotte_forte_pille_un_train_sans_tourelle() {
        let d = donnees();
        let (train, ici) = train_d_aliare(600, 0);
        let mut etat = colon(pilleurs(4, 2, "cendrelune"));
        let contenu: BTreeMap<String, f64> = [("plaque".to_string(), 3.0)].into();
        let issue = partir(d, ici, &mut etat, 0, "c1", "Toren", &train, &contenu, 1_000).unwrap();
        assert!(issue.pille);
        assert!(issue.rencontre > 1_000 && issue.rencontre < train.arrivee);
        // Pas deux fois.
        assert_eq!(
            partir(d, ici, &mut etat, 0, "c1", "Toren", &train, &contenu, 1_000),
            Err(Refus::FlotteOccupee)
        );
        // Rien avant la rencontre.
        rentrer(d, &mut etat, issue.rencontre - 1);
        assert_eq!(etat.flottes[0].soute.get("plaque"), None);
        rentrer(d, &mut etat, issue.rencontre);
        assert_eq!(etat.flottes[0].soute.get("plaque"), Some(&3.0));
        assert!(etat.flottes[0].saut.as_ref().unwrap().pillage.is_none());
    }

    #[test]
    fn un_train_trop_loin_ou_trop_rapide_s_echappe() {
        let d = donnees();
        let (mut train, ici) = train_d_aliare(0, 0);
        // Il file très loin en une seconde : personne ne le rattrape.
        train.vers = [train.de[0] + 4_000.0, train.de[1]];
        train.arrivee = train.depart + 60;
        let mut etat = colon(pilleurs(1, 1, "cendrelune"));
        assert_eq!(
            partir(
                d,
                ici,
                &mut etat,
                0,
                "c1",
                "Toren",
                &train,
                &BTreeMap::new(),
                1_000
            ),
            Err(Refus::TrainTropRapide)
        );
        // Une flotte sur sa planète, ou en escale ailleurs, ne pille pas ici.
        let mut ailleurs = colon(pilleurs(1, 1, "port_tesla"));
        let (train, _) = train_d_aliare(600, 0);
        assert_eq!(
            partir(
                d,
                ici,
                &mut ailleurs,
                0,
                "c1",
                "Toren",
                &train,
                &BTreeMap::new(),
                1_000
            ),
            Err(Refus::PasSurPlace)
        );
    }

    #[test]
    fn des_tourelles_defendent_le_train() {
        let d = donnees();
        let (train, ici) = train_d_aliare(600, d.ligues.train.tourelles_max);
        let flotte = pilleurs(1, 1, "cendrelune");
        let point = train.position(train.depart + 600);
        let (combat, munitions) = jouer(d, &flotte, 0, &train, point, train.depart + 600);
        // Les tourelles ont tiré leurs munitions.
        let avant: f64 = train.munitions.values().sum();
        let apres: f64 = munitions.values().sum();
        assert!(apres < avant);
        // Une seule petite flotte ne fait pas tomber la motrice gardée.
        assert!(!combat.train.as_ref().unwrap().motrice_detruite);
        let mut etat = colon(flotte);
        let issue = partir(
            d,
            ici,
            &mut etat,
            0,
            "c1",
            "Toren",
            &train,
            &BTreeMap::new(),
            1_000,
        )
        .unwrap();
        assert!(!issue.pille);
    }

    /// D957 : une flotte de la planète du train fait tomber le pilleur en route : il ne pille plus, et l'intercepteur
    /// a ses suites à l'heure de l'interception.
    #[test]
    fn la_planete_du_train_intercepte_le_pilleur() {
        let d = donnees();
        let (train, ici) = train_d_aliare(3_000, 0);
        let mut pilleur = colon(pilleurs(1, 1, "cendrelune"));
        let contenu: BTreeMap<String, f64> = [("plaque".to_string(), 3.0)].into();
        let issue = partir(
            d,
            ici,
            &mut pilleur,
            0,
            "c1",
            "Toren",
            &train,
            &contenu,
            1_000,
        )
        .unwrap();
        assert!(issue.pille);
        // L'intercepteur : six véhicules lourdement armés, sur la planète.
        let mut chasseur = pilleurs(6, 3, "cendrelune");
        chasseur.saut = None;
        let quand = 1_000 + (issue.rencontre - 1_000) / 2;
        let mut combat =
            crate::interceptions::jouer(d, &chasseur, 0, &pilleur.flottes[0], 0, quand);
        assert!(combat.interception.as_ref().unwrap().pillard_detruit);
        combat.interception.as_mut().unwrap().intercepteur = "Varek".into();
        intercepte(&mut pilleur, 0, &combat);
        let p = pilleur.flottes[0]
            .saut
            .as_ref()
            .unwrap()
            .pillage
            .as_ref()
            .unwrap();
        assert!(!p.pille && p.butin.is_empty());
        assert_eq!(p.rencontre, quand);
        rentrer(d, &mut pilleur, quand);
        assert!(pilleur.flottes[0].saut.is_none(), "rapatrié");
        assert!(!pilleur.flottes[0].soute.contains_key("plaque"));
        // L'intercepteur : rien avant l'heure, ses suites après.
        let mut garde = colon(chasseur);
        garde.flottes[0].chasse = Some(Chasse {
            pillage: 1,
            combat: combat.clone(),
        });
        rentrer(d, &mut garde, quand - 1);
        assert!(garde.flottes[0].chasse.is_some());
        rentrer(d, &mut garde, quand);
        assert!(garde.flottes[0].chasse.is_none());
        assert!(garde
            .journal
            .iter()
            .any(|m| matches!(m.quoi, crate::journal::Evenement::InterceptionMenee { .. })));
    }

    /// D1479 : le combat rejoint les rapports du pilleur et du Logistic, à l'heure de la rencontre, motrice détruite ou
    /// passée.
    #[test]
    fn l_attaque_d_un_train_donne_un_rapport_aux_deux() {
        let d = donnees();
        for (vehicules, tourelles, pille) in
            [(4, 0, true), (1, d.ligues.train.tourelles_max, false)]
        {
            let (train, ici) = train_d_aliare(600, tourelles);
            let mut pilleur = colon(pilleurs(vehicules, 1, "cendrelune"));
            let contenu: BTreeMap<String, f64> = [("plaque".to_string(), 3.0)].into();
            let issue = partir(
                d,
                ici,
                &mut pilleur,
                0,
                "c1",
                "Toren",
                &train,
                &contenu,
                1_000,
            )
            .unwrap();
            assert_eq!(issue.pille, pille);
            let combat = signer(&mut pilleur, 0, "Ilsa").unwrap();
            let mut logistic = EtatBase::neuve_avec(ici, 1_000);
            logistic.tutoriel = TUTO_LIBRE;
            logistic.train = Some(train_en_service());
            prevenir(&mut logistic, combat);
            // L'attente survit à une sauvegarde.
            let texte = serde_json::to_string(&logistic).unwrap();
            let mut logistic: EtatBase = serde_json::from_str(&texte).unwrap();
            for etat in [&mut pilleur, &mut logistic] {
                rentrer(d, etat, issue.rencontre - 1);
                assert!(etat.combats.is_empty());
                rentrer(d, etat, issue.rencontre);
                rentrer(d, etat, issue.rencontre + 1);
                assert_eq!(etat.combats.len(), 1);
                let c = &etat.combats[0];
                let t = c.train.as_ref().unwrap();
                assert_eq!((c.instant, c.ruche_detruite), (issue.rencontre, false));
                assert_eq!((t.pilleur.as_str(), t.logistic.as_str()), ("Ilsa", "Toren"));
                assert_eq!(t.planete, "aliare");
                assert_eq!((t.motrice_detruite, t.pille), (pille, pille));
                assert_eq!(t.butin.get("plaque"), pille.then_some(&3.0));
                assert_eq!(c.unites.iter().filter(|u| u.genre == MOTRICE).count(), 1);
                assert_eq!(
                    c.unites.iter().filter(|u| u.genre == TOURELLE).count(),
                    tourelles
                );
            }
            assert!(logistic.train.as_ref().unwrap().attaques.is_empty());
            assert!(logistic
                .journal
                .iter()
                .any(|m| matches!(&m.quoi, crate::journal::Evenement::TrainAttaque { pille: x, .. } if *x == pille)));
        }
    }

    /// D1479 : le pilleur tombé en route, le Logistic ne reçoit rien ; l'attaque d'un autre pilleur reste.
    #[test]
    fn un_pilleur_abattu_n_attaque_plus_le_train() {
        let d = donnees();
        let (train, ici) = train_d_aliare(600, 0);
        let mut pilleur = colon(pilleurs(4, 1, "cendrelune"));
        let vide = BTreeMap::new();
        let issue = partir(d, ici, &mut pilleur, 0, "c1", "Toren", &train, &vide, 1_000).unwrap();
        let mut logistic = colon(Flotte::vide([0.0, 0.0]));
        logistic.train = Some(train_en_service());
        let ilsa = signer(&mut pilleur, 0, "Ilsa").unwrap();
        let varek = signer(&mut pilleur, 0, "Varek").unwrap();
        prevenir(&mut logistic, ilsa);
        prevenir(&mut logistic, varek);
        assert!(oublier(&mut logistic, "Ilsa", issue.rencontre));
        assert!(!oublier(&mut logistic, "Ilsa", issue.rencontre));
        rentrer(d, &mut logistic, issue.rencontre);
        assert_eq!(logistic.combats.len(), 1);
        assert_eq!(logistic.combats[0].train.as_ref().unwrap().pilleur, "Varek");
    }

    /// D1479 : un pillage déjà en route dans une ancienne sauvegarde donne aussi son rapport.
    #[test]
    fn un_pillage_d_avant_donne_son_rapport() {
        let d = donnees();
        let (train, ici) = train_d_aliare(600, 0);
        let mut etat = colon(pilleurs(4, 1, "cendrelune"));
        let vide = BTreeMap::new();
        let issue = partir(d, ici, &mut etat, 0, "c1", "Toren", &train, &vide, 1_000).unwrap();
        let mut json = serde_json::to_value(&etat).unwrap();
        let combat = &mut json["flottes"][0]["saut"]["pillage"]["combat"];
        combat.as_object_mut().unwrap().remove("train");
        combat["ruche_detruite"] = true.into();
        let mut etat: EtatBase = serde_json::from_value(json).unwrap();
        rentrer(d, &mut etat, issue.rencontre);
        let c = etat.combats.last().unwrap();
        let t = c.train.as_ref().unwrap();
        assert!(!c.ruche_detruite && t.motrice_detruite && t.pille);
        assert_eq!(
            (t.logistic.as_str(), t.planete.as_str()),
            ("Toren", "aliare")
        );
    }

    /// Un train en service, tel que la sauvegarde d'avant D1479 le garde (sans `attaques`).
    fn train_en_service() -> crate::fret::Train {
        serde_json::from_value(
            serde_json::json!({ "wagons": 1, "gare": "superviseur:0", "libre_a": 0 }),
        )
        .unwrap()
    }

    #[test]
    fn le_butin_tient_dans_la_soute() {
        let d = donnees();
        let flotte = pilleurs(1, 1, "cendrelune");
        let place = flotte.soute_max_kg(d) - flotte.soute_kg(d);
        let plaque = d.poids_kg("plaque");
        let contenu: BTreeMap<String, f64> = [("plaque".to_string(), 1_000_000.0)].into();
        let pris = butin(d, &flotte, &contenu);
        assert_eq!(pris["plaque"], (place / plaque).floor());
    }
}
