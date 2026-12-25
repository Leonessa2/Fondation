//! D1862 (plan du Logistic, « oui » de Preda le 25/12) : un Support escorte le train d'un Logistic en tournée.
//!
//! Il offre une flotte armée, à sa base, pour une part de la paie ([`proposer`]). Le Logistic la choisit en partant
//! ([`accompagner`]) : la flotte voyage sur le train, ne reçoit plus d'ordre et ne garde plus sa base, puis rentre seule. La part
//! est ôtée de la paie de chaque livraison et versée au Support à la même heure : rien n'est créé.
//!
//! Attaqué, le train a l'escorte avec lui (`pillages::jouer`) ; le Support en garde les dégâts, et sa ligue lui verse la prime
//! d'une interception (D1810, D1824). Détruite, elle touche encore sa part si le train passe.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::{flotte_arretee, Refus};
use crate::combat::{self, Camp, Combat};
use crate::donnees::{Donnees, Point};
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::flottes::{Flotte, Trajet};
use crate::metiers;
use crate::tournees::Tournee;
use crate::trajets;
use crate::types::Ligue;

/// `metiers.toml [support.escorte]`.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesEscorte {
    /// Les parts qu'un Support peut demander (%).
    pub parts_pct: Vec<f64>,
}

/// Sur une flotte : son offre, ou l'escorte en cours.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Escorte {
    pub part_pct: f64,
    /// Partie avec un train : l'heure où elle est rentrée.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub fin: Option<i64>,
}

/// Chez le Support : un train escorté.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MissionEscorte {
    pub logistic: String,
    pub flotte: usize,
    #[ts(type = "number")]
    pub depart: i64,
    #[ts(type = "number")]
    pub fin: i64,
    /// Ses parts à venir : [heure, TX].
    #[ts(type = "Array<[number, number]>")]
    pub versements: Vec<(i64, i64)>,
    #[ts(type = "number")]
    pub recu_tx: i64,
    /// Le train pillé à cet instant : plus rien après.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub pille_le: Option<i64>,
    /// Les attaques du train déjà jouées, qui attendent leur heure.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<Combat>>", optional)]
    pub attaques: Vec<Combat>,
}

/// Chez le Logistic : l'escorte de sa tournée. `base` : la base du Support, pour le serveur.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EscorteTournee {
    pub base: String,
    pub nom: String,
    pub flotte: usize,
    pub vehicules: usize,
    pub part_pct: f64,
}

/// Au combat : la flotte `numero` de la base `base`, telle qu'elle sera à la rencontre.
#[derive(Debug, Clone, PartialEq)]
pub struct EscorteEnRoute {
    pub base: String,
    pub numero: usize,
    pub flotte: Flotte,
}

/// Dans le compte rendu : ses unités vont de `premier` à `premier + nombre` ; la prime de sa ligue, réparations comprises.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(default)]
pub struct EscorteTrain {
    pub base: String,
    pub flotte: usize,
    pub premier: usize,
    pub nombre: usize,
    #[ts(type = "number")]
    pub prime_tx: i64,
    #[ts(type = "number")]
    pub soin_tx: i64,
}

impl Flotte {
    /// Partie avec un train : elle ne reçoit plus d'ordre.
    pub fn en_escorte(&self) -> bool {
        self.escorte.as_ref().is_some_and(|e| e.fin.is_some())
    }
}

/// Peut-elle escorter un train maintenant ? À la base, en état de partir, armée, sans unité à pied ni colis.
pub fn prete(d: &Donnees, etat: &EtatBase, flotte: &Flotte) -> Result<(), Refus> {
    if etat.tutoriel < TUTO_LIBRE || !metiers::est(etat, Ligue::Support) {
        return Err(Refus::LigueRequise);
    }
    if !flotte.est_a(d, etat.position(d)) {
        return Err(Refus::PasSurPlace);
    }
    if flotte.colis.is_some() || flotte.vaisseaux.iter().any(|v| v.est_unite(d)) {
        return Err(Refus::FlotteOccupee);
    }
    flotte.depart_possible(d)?;
    if combat::combattants(d, flotte).is_empty() {
        return Err(Refus::SansArme);
    }
    Ok(())
}

/// `Action::ProposerEscorte`.
pub fn proposer(
    d: &Donnees,
    etat: &mut EtatBase,
    numero: usize,
    part_pct: Option<f64>,
) -> Result<(), Refus> {
    let Some(part_pct) = part_pct else {
        let f = etat.flottes.get_mut(numero).ok_or(Refus::EmplacementVide)?;
        if f.en_escorte() {
            return Err(Refus::FlotteOccupee);
        }
        f.escorte = None;
        return Ok(());
    };
    if !d.metiers.support.escorte.parts_pct.contains(&part_pct) {
        return Err(Refus::QuantiteInvalide);
    }
    flotte_arretee(etat, numero)?;
    prete(d, etat, &etat.flottes[numero])?;
    etat.flottes[numero].escorte = Some(Escorte {
        part_pct,
        fin: None,
    });
    Ok(())
}

/// Où passe la flotte, et quand : elle rejoint le train à sa première gare, le suit d'arrêt en arrêt, puis rentre à sa vitesse.
fn trajet(d: &Donnees, tournee: &Tournee, base: Point, vitesse_u_s: f64) -> Result<Trajet, Refus> {
    let mut points = vec![[base[0], base[1], 0.0]];
    let mut elans = Vec::new();
    let mut vers = |lieu: Point, le: i64, elans: &mut Vec<[f64; 2]>| {
        let [x, y, fait] = points[points.len() - 1];
        let e = trajets::ecart(trajets::ramener([x, y]), lieu);
        let long = fait + e[0].hypot(e[1]);
        if long > fait + 1e-6 {
            points.push([x + e[0], y + e[1], long]);
        }
        elans.push([le as f64, long]);
        long
    };
    for (k, e) in tournee.etapes.iter().enumerate() {
        let gare = crate::fret::point(d, &e.gare).ok_or(Refus::DemandeInvalide)?;
        let (arrivee, depart) = (tournee.depart + e.arrivee, tournee.depart + e.depart);
        // Le train charge à sa première gare : la flotte l'y rejoint pendant ce temps.
        let la = if k == 0 && e.arrivee == 0 {
            depart
        } else {
            arrivee
        };
        let long = vers(gare, la, &mut elans);
        if depart > la {
            elans.push([depart as f64, long]);
        }
    }
    let fin = elans.last().map_or(tournee.fin as f64, |e| e[0]);
    let avant = elans.last().map_or(0.0, |e| e[1]);
    let long = vers(base, 0, &mut elans);
    elans.pop();
    let arrivee = fin as i64 + ((long - avant) / vitesse_u_s.max(1e-6)).ceil() as i64;
    Ok(Trajet {
        points,
        depart: tournee.depart,
        arrivee: arrivee.max(tournee.fin),
        barrage: None,
        attaque: None,
        front: None,
        vers: Vec::new(),
        equipe: Vec::new(),
        elan: None,
        elans,
        marche_u: 0.0,
        dangers: Vec::new(),
        carburant: None,
        maree: None,
    })
}

/// La flotte `numero` du Support part avec la tournée du Logistic `logistic`, qui vient d'être décidée, pour `part_pct` de sa
/// paie : le prix qu'il a vu. Rien ne change si un refus tombe.
pub fn accompagner(
    d: &Donnees,
    (tournee, logistic): (&mut Tournee, &str),
    (support, base, nom): (&mut EtatBase, &str, &str),
    (numero, part_pct): (usize, f64),
) -> Result<(), Refus> {
    let f = support.flottes.get(numero).ok_or(Refus::EscortePartie)?;
    if f.escorte
        .as_ref()
        .is_none_or(|e| e.fin.is_some() || e.part_pct != part_pct)
    {
        return Err(Refus::EscortePartie);
    }
    prete(d, support, f).map_err(|_| Refus::EscortePartie)?;
    let vitesse = f.vitesse_u_s(d, support.tutoriel);
    let vehicules = combat::combattants(d, f).len();
    let trajet = trajet(d, tournee, support.position(d), vitesse)?;
    let fin = trajet.arrivee;
    let mut versements = Vec::new();
    for l in &mut tournee.livraisons {
        let part = (l.paie_tx as f64 * part_pct / 100.0).floor() as i64;
        l.paie_tx -= part;
        versements.push((tournee.depart + l.le, part));
    }
    let f = &mut support.flottes[numero];
    f.partir(trajet, tournee.depart);
    f.escorte = Some(Escorte {
        part_pct,
        fin: Some(fin),
    });
    support.escortes.push(MissionEscorte {
        logistic: logistic.to_string(),
        flotte: numero,
        depart: tournee.depart,
        fin,
        versements,
        recu_tx: 0,
        pille_le: None,
        attaques: Vec::new(),
    });
    tournee.escorte = Some(EscorteTournee {
        base: base.to_string(),
        nom: nom.to_string(),
        flotte: numero,
        vehicules,
        part_pct,
    });
    Ok(())
}

fn mission<'a>(
    etat: &'a mut EtatBase,
    logistic: &str,
    depart: i64,
) -> Option<&'a mut MissionEscorte> {
    etat.escortes
        .iter_mut()
        .find(|m| m.depart == depart && m.logistic == logistic)
}

/// L'escorte du train parti à `depart`, telle qu'elle sera après les attaques déjà jouées ; aucune si elle n'est plus là.
pub fn en_route(
    d: &Donnees,
    support: &EtatBase,
    nom: &str,
    (logistic, depart): (&str, i64),
) -> Option<EscorteEnRoute> {
    let m = support
        .escortes
        .iter()
        .find(|m| m.depart == depart && m.logistic == logistic)?;
    let mut flotte = support
        .flottes
        .get(m.flotte)
        .filter(|f| f.en_escorte())?
        .clone();
    for combat in &m.attaques {
        subir(d, &mut flotte, combat);
    }
    Some(EscorteEnRoute {
        base: nom.to_string(),
        numero: m.flotte,
        flotte,
    })
}

fn subir(d: &Donnees, flotte: &mut Flotte, combat: &Combat) {
    combat::consommer(d, flotte, combat, Camp::Defenseur);
    crate::interceptions::blesser(flotte, combat, Camp::Defenseur);
}

/// La prime de la ligue pour ce combat : les points ôtés au pilleur par l'escorte, et ses propres réparations. `pilleur` : sa
/// flotte avant le combat.
pub fn payer(d: &Donnees, support: &EtatBase, pilleur: &Flotte, combat: &mut Combat) {
    let Some(e) = combat.train.as_ref().and_then(|t| t.escorte.clone()) else {
        return;
    };
    if !metiers::est(support, Ligue::Support) {
        return;
    }
    let (otes, _) = metiers::points_otes(
        combat,
        Camp::Assaillant,
        Some(e.premier..e.premier + e.nombre),
    );
    let points = otes * metiers::part_a_reparer(d, pilleur, combat);
    let perdus = support.flottes.get(e.flotte).map_or(0.0, |f| {
        metiers::points_a_reparer(d, f, metiers::santes_finales(combat, Camp::Defenseur))
    });
    let soin_tx = metiers::soin_tx(d, perdus);
    if let Some(e) = combat.train.as_mut().and_then(|t| t.escorte.as_mut()) {
        e.soin_tx = soin_tx;
        e.prime_tx = metiers::prime_defense(d, support, points) + soin_tx;
    }
}

/// L'attaque du train attend son heure chez le Support.
pub fn prevenir(support: &mut EtatBase, (logistic, depart): (&str, i64), combat: Combat) {
    if let Some(m) = mission(support, logistic, depart) {
        if combat.train.as_ref().is_some_and(|t| t.pille) {
            m.pille_le = Some(combat.instant);
        }
        m.attaques.push(combat);
    }
}

/// Le pilleur est tombé avant la rencontre : l'attaque n'a pas lieu. `sauve` : le train devait y rester. Vrai si quelque chose
/// a changé.
pub fn oublier(
    support: &mut EtatBase,
    (logistic, depart): (&str, i64),
    (pilleur, rencontre): (&str, i64),
    sauve: bool,
) -> bool {
    let Some(m) = mission(support, logistic, depart) else {
        return false;
    };
    let avant = m.attaques.len();
    m.attaques.retain(|c| {
        c.instant != rencontre || c.train.as_ref().is_none_or(|t| t.pilleur != pilleur)
    });
    if sauve {
        m.pille_le = None;
    }
    sauve || m.attaques.len() < avant
}

/// Les escortes à l'heure `maintenant` : ce qu'elles subissent, ce qu'elles touchent, et leur retour.
pub fn avancer(d: &Donnees, etat: &mut EtatBase, maintenant: i64) {
    if etat.escortes.is_empty() {
        return;
    }
    let base = etat.position(d);
    for mut m in std::mem::take(&mut etat.escortes) {
        m.attaques.sort_by_key(|c| c.instant);
        while m.attaques.first().is_some_and(|c| c.instant <= maintenant) {
            let combat = m.attaques.remove(0);
            encaisser(d, etat, &m, base, combat);
        }
        let (dus, restent): (Vec<_>, Vec<_>) = std::mem::take(&mut m.versements)
            .into_iter()
            .partition(|v| v.0 <= maintenant);
        m.versements = restent;
        for (_, tx) in dus
            .into_iter()
            .filter(|v| m.pille_le.is_none_or(|p| v.0 <= p))
        {
            etat.tx += tx;
            crate::transactions::relever(etat, maintenant, "escorte", None);
            m.recu_tx += tx;
        }
        if maintenant < m.fin {
            etat.escortes.push(m);
            continue;
        }
        // Rentrée, elle s'offre de nouveau au même prix.
        if let Some(e) = etat
            .flottes
            .get_mut(m.flotte)
            .and_then(|f| f.escorte.as_mut())
            .filter(|e| e.fin == Some(m.fin))
        {
            e.fin = None;
        }
        let note = crate::journal::Evenement::EscorteFinie {
            flotte: m.flotte,
            logistic: m.logistic,
            tx: m.recu_tx,
        };
        crate::journal::noter(etat, m.fin, note);
    }
}

fn encaisser(
    d: &Donnees,
    etat: &mut EtatBase,
    m: &MissionEscorte,
    base: Point,
    mut combat: Combat,
) {
    let Some(issue) = combat.train.clone() else {
        return;
    };
    let mut detruite = false;
    if let Some(f) = etat.flottes.get_mut(m.flotte).filter(|f| f.en_escorte()) {
        subir(d, f, &combat);
        if f.vaisseaux.iter().all(|v| v.degats_pct >= 100.0 - 1e-9) {
            f.tomber(d, base);
            detruite = true;
        }
    }
    let prime_tx = issue.escorte.as_ref().map_or(0, |e| e.prime_tx);
    etat.tx += prime_tx;
    let instant = etat.calcule_le;
    crate::transactions::relever(etat, instant, "escorte", None);
    let note = crate::journal::Evenement::EscorteAttaquee {
        flotte: m.flotte,
        logistic: m.logistic.clone(),
        pilleur: issue.pilleur,
        pille: issue.pille,
        detruite,
        prime_tx,
    };
    crate::journal::noter(etat, combat.instant, note);
    combat.flotte = m.flotte;
    combat::garder(d, etat, combat, Camp::Defenseur);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;
    use crate::flottes::Vaisseau;
    use crate::pillages::{self, TrainEnRoute};
    use crate::tournees::{DemandeTournee, EtapeTournee, LivraisonTournee, MotifFret};

    const T0: i64 = 1_800_000_000;

    fn flotte(n: usize) -> Flotte {
        let d = donnees();
        let objet = "tourelle_percante_2";
        let mut f = Flotte::vide([0.0, 0.0]);
        for _ in 0..n {
            let mut v = Vaisseau::d_usine(d, "buggy");
            for (e, o, n) in [
                ("veh_poste", "ia_bord", 1.0),
                ("veh_generateur", "cellule_energie", 3.0),
                ("veh_moteur", "moteur_m4", 1.0),
                ("veh_combat", objet, 2.0),
            ] {
                if !v.equipements.iter().any(|x| x == e) {
                    v.equipements.push(e.into());
                }
                v.contenus.insert(e.into(), [(o.to_string(), n)].into());
            }
            f.vaisseaux.push(v);
        }
        f.soute.insert("carburant".into(), 200.0);
        let m = crate::armes::munition(&d.flottes.tourelles, objet).unwrap();
        f.soute
            .insert(m, d.flottes.tourelles.munitions_kg * n as f64 * 6.0);
        f
    }

    fn support(n: usize) -> EtatBase {
        let d = donnees();
        let mut e = EtatBase::neuve(T0);
        e.tutoriel = TUTO_LIBRE;
        e.ligue = Some(Ligue::Support);
        e.tx = 0;
        let mut f = flotte(n);
        f.position = e.position(d);
        e.flottes = vec![f];
        e
    }

    fn tournee() -> Tournee {
        let etape = |gare: &str, arrivee: i64, depart: i64, wagons: Vec<u32>| EtapeTournee {
            gare: gare.into(),
            arrivee,
            depart,
            a_sec: false,
            route: Vec::new(),
            livrees: Vec::new(),
            chargees: Vec::new(),
            ecartes: 0,
            wagons,
        };
        let demande = |id: u32, vers: &str| DemandeTournee {
            id,
            motif: MotifFret::Commerce,
            de: "superviseur:0".into(),
            vers: vers.into(),
            objet: "acier".into(),
            quantite: 1_000.0,
            wagons: 1,
            delai_s: 9_000,
            paie_tx: 1_000,
        };
        let livraison = |demande: u32, le: i64| LivraisonTournee {
            demande,
            le,
            a_l_heure: true,
            paie_tx: 1_000,
            faite: false,
        };
        Tournee {
            depart: T0,
            fin: T0 + 7_200,
            origine: "superviseur:0".into(),
            etapes: vec![
                etape("superviseur:0", 0, 600, vec![1, 2]),
                etape("superviseur:3", 3_600, 4_200, vec![2]),
                etape("capitale", 7_200, 7_200, vec![]),
            ],
            demandes: vec![demande(1, "superviseur:3"), demande(2, "capitale")],
            livraisons: vec![livraison(1, 3_600), livraison(2, 7_200)],
            pille_le: None,
            escorte: None,
        }
    }

    fn partie(n: usize) -> (EtatBase, Tournee) {
        let d = donnees();
        let (mut s, mut t) = (support(n), tournee());
        proposer(d, &mut s, 0, Some(20.0)).unwrap();
        accompagner(d, (&mut t, "L"), (&mut s, "id", "S"), (0, 20.0)).unwrap();
        (s, t)
    }

    #[test]
    fn la_part_est_prise_sur_la_paie_et_la_flotte_suit_le_train() {
        let d = donnees();
        let (mut s, t) = partie(2);
        let paie: i64 = t.livraisons.iter().map(|l| l.paie_tx).sum();
        assert_eq!(paie, 1_600);
        let f = &s.flottes[0];
        assert_eq!(f.depart_possible(d), Err(Refus::FlotteOccupee));
        let arret = crate::actions::Action::Arreter { flotte: 0 };
        assert_eq!(
            crate::actions::jouer_avec(d, &mut s, &arret, T0 + 10),
            Err(Refus::FlotteOccupee)
        );
        // À chaque arrêt, elle est à la gare du train.
        let f = &s.flottes[0];
        for (quand, gare) in [(900, "superviseur:0"), (3_900, "superviseur:3")] {
            let ici = f.position_a(T0 + quand);
            let la = crate::fret::point(d, gare).unwrap();
            let ecart = trajets::distance(ici, la);
            let marge = if quand == 900 { 400.0 } else { 1.0 };
            assert!(ecart <= marge, "{gare} : {ecart}");
        }
        crate::temps::avancer_avec(d, &mut s, T0 + 3_700);
        assert_eq!(s.escortes[0].recu_tx, 200);
        let fin = s.escortes[0].fin;
        crate::temps::avancer_avec(d, &mut s, fin + 1);
        assert!(s.escortes.is_empty());
        let f = &s.flottes[0];
        assert!(f.est_a(d, s.position(d)));
        // Rentrée, elle s'offre au même prix.
        assert_eq!(
            f.escorte,
            Some(Escorte {
                part_pct: 20.0,
                fin: None
            })
        );
        assert!(s.journal.iter().any(|m| matches!(
            m.quoi,
            crate::journal::Evenement::EscorteFinie { tx: 400, .. }
        )));
    }

    #[test]
    fn un_prix_change_ou_une_flotte_partie_se_refusent() {
        let d = donnees();
        let (mut s, mut t) = (support(1), tournee());
        assert_eq!(
            proposer(d, &mut s, 0, Some(55.0)),
            Err(Refus::QuantiteInvalide)
        );
        proposer(d, &mut s, 0, Some(10.0)).unwrap();
        let avant = t.clone();
        for (part, loin) in [(20.0, false), (10.0, true)] {
            if loin {
                s.flottes[0].position[0] += 900.0;
            }
            assert_eq!(
                accompagner(d, (&mut t, "L"), (&mut s, "id", "S"), (0, part)),
                Err(Refus::EscortePartie)
            );
        }
        assert_eq!(t, avant);
        assert!(s.escortes.is_empty());
    }

    fn attaque(s: &EtatBase, pilleurs: &Flotte, seule: bool) -> Combat {
        let d = donnees();
        let train = TrainEnRoute {
            de: [0.0, 0.0],
            vers: [500.0, 0.0],
            depart: T0,
            arrivee: T0 + 3_600,
            tourelles: Vec::new(),
            munitions: Default::default(),
            escorte: (!seule).then(|| en_route(d, s, "S", ("L", T0)).unwrap()),
        };
        pillages::jouer(d, pilleurs, 0, &train, [100.0, 0.0], T0 + 1_800).0
    }

    #[test]
    fn l_escorte_se_bat_et_touche_sa_prime() {
        let d = donnees();
        let (mut s, _) = partie(6);
        let pilleurs = flotte(1);
        assert!(attaque(&s, &pilleurs, true).train.unwrap().pille);
        let mut combat = attaque(&s, &pilleurs, false);
        payer(d, &s, &pilleurs, &mut combat);
        let issue = combat.train.clone().unwrap();
        assert!(!issue.pille && combat.flotte_detruite);
        let e = issue.escorte.unwrap();
        assert_eq!((e.nombre, e.flotte, e.base.as_str()), (6, 0, "S"));
        assert!(e.prime_tx - e.soin_tx > 0 && e.prime_tx - e.soin_tx <= 250);
        let munitions = s.flottes[0].soute.clone();
        prevenir(&mut s, ("L", T0), combat);
        crate::temps::avancer_avec(d, &mut s, T0 + 1_801);
        assert_eq!(s.tx, e.prime_tx);
        assert!(s.flottes[0].soute != munitions);
        assert_eq!(s.combats.len(), 1);
        assert!(s.flottes[0].en_escorte());
    }

    #[test]
    fn pille_plus_rien_apres_et_un_pilleur_abattu_rend_la_part() {
        let d = donnees();
        let (s, _) = partie(1);
        let pilleurs = flotte(12);
        let mut combat = attaque(&s, &pilleurs, false);
        payer(d, &s, &pilleurs, &mut combat);
        combat.train.as_mut().unwrap().pilleur = "P".into();
        assert!(combat.train.as_ref().unwrap().pille);
        let prime = combat
            .train
            .as_ref()
            .unwrap()
            .escorte
            .as_ref()
            .unwrap()
            .prime_tx;
        let mut perdue = s.clone();
        prevenir(&mut perdue, ("L", T0), combat.clone());
        let mut sauve = perdue.clone();
        crate::temps::avancer_avec(d, &mut perdue, T0 + 90_000);
        assert_eq!(perdue.tx, prime);
        assert!(perdue.flottes[0].escorte.is_none());
        assert!(oublier(&mut sauve, ("L", T0), ("P", combat.instant), true));
        crate::temps::avancer_avec(d, &mut sauve, T0 + 90_000);
        assert_eq!(sauve.tx, 400);
    }

    /// Le banc : la part des trains pillés (%), selon les pilleurs, l'escorte et les tourelles du train. `cargo test -p moteur --lib
    /// -- --ignored banc_escorte --nocapture`.
    #[test]
    #[ignore = "mesure"]
    fn banc_escorte() {
        let d = donnees();
        let objet = "tourelle_percante_2";
        let m = crate::armes::munition(&d.flottes.tourelles, objet).unwrap();
        for tourelles in [0usize, 2, 4] {
            for n in [1, 2, 3, 5] {
                let mut ligne = format!("{tourelles} tourelles, {n} pilleurs :");
                for e in [0, 1, 2, 3, 5, 8] {
                    let pilleurs = flotte(n);
                    let (mut pilles, mut prime) = (0, 0);
                    for k in 0..300 {
                        let train = TrainEnRoute {
                            de: [0.0, 0.0],
                            vers: [500.0, 0.0],
                            depart: T0,
                            arrivee: T0 + 3_600,
                            tourelles: vec![objet.to_string(); tourelles],
                            munitions: [(m.clone(), 1_000.0)].into(),
                            escorte: (e > 0).then(|| EscorteEnRoute {
                                base: "S".into(),
                                numero: 0,
                                flotte: flotte(e),
                            }),
                        };
                        let quand = T0 + 1_800 + k * 61;
                        let mut c = pillages::jouer(d, &pilleurs, 0, &train, [100.0, 0.0], quand).0;
                        payer(d, &support(e.max(1)), &pilleurs, &mut c);
                        let i = c.train.unwrap();
                        pilles += u32::from(i.pille);
                        prime += i.escorte.map_or(0, |x| x.prime_tx - x.soin_tx);
                    }
                    ligne += &format!("  {e}: {:3} % ({} TX)", pilles / 3, prime / 300);
                }
                println!("{ligne}");
            }
        }
    }
}
