//! Les raids entre colons de planètes différentes (BIBLE §11.2 ter, D35, D673, D685).
//!
//! Une flotte terrestre armée, en escale dans une Métropole d'une autre planète (D598), part raider
//! une colonie de cette planète. Arrivée, elle se bat contre les défenses de la base : tourelles du
//! Périmètre, gardes d'Open Security, véhicules des flottes arrêtées à la base. La base y perd de son
//! état ; sous un seuil, la flotte pille du minerai brut ou raffiné (jamais de TX), au plus ce que le
//! « train » laisse (une part du minerai stocké pour tout le raid). Le serveur tient le train (la
//! fenêtre avant l'arrivée des forces de sécurité), la sécurisation et les primes (D673) : ce module
//! ne fait que les calculs et leurs effets sur chacune des deux bases.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::combat::{self, Camp, Cible, Combat, Hasard, Profil, UniteCombat};
use crate::donnees::{Donnees, Point, ReglesRaid};
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::trajets;

/// Une flotte partie de son escale raider une colonie (D685).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RaidEnRoute {
    /// L'identifiant de la base visée (tenu par le serveur).
    pub base: String,
    /// Son nom, pour l'afficher.
    pub nom: String,
    #[ts(type = "[number, number]")]
    pub point: Point,
    #[ts(type = "number")]
    pub depart: i64,
    #[ts(type = "number")]
    pub arrivee: i64,
    /// L'instant où la flotte a fait demi-tour (D693, D43) : elle rentre à son escale, au même pas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub demi_tour: Option<i64>,
    /// D1135 : le retour chargé du pillard après son raid (un demi-tour pris à l'arrivée, au pas de la flotte chargée) :
    /// il se poursuit comme à l'aller.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<bool>", optional)]
    pub charge: bool,
    /// D1173 : ce qu'il rapporte de son raid (le minerai volé), que reprend celui qui l'abat sur le chemin du retour.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[ts(as = "Option<BTreeMap<String, f64>>", optional)]
    pub pille: BTreeMap<String, f64>,
    /// D1840 : les points de passage de la route qu'il a tracée, de l'escale à la colonie ; aucun : tout droit.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<[f64; 2]>>", optional)]
    pub detour: Vec<Point>,
    /// D1830 : un éclaireur : arrivé, il observe la colonie sans combattre, puis rentre.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<bool>", optional)]
    pub eclaireur: bool,
}

/// D851 : la première de mes flottes qui a eu ce pillard (parti de `depuis`) dans son rayon de détection, de son
/// départ jusqu'à `instant` : à ses arrêts, en route, et quand leurs trajets se croisent, même s'il va plus vite.
/// Vu une fois, il reste suivi. Les flottes en saut ne voient rien sur la planète.
pub fn vu_par_mes_flottes(
    d: &Donnees,
    etat: &EtatBase,
    depuis: Point,
    raid: &RaidEnRoute,
    instant: i64,
) -> Option<usize> {
    let fin = instant.min(raid.fin());
    if fin < raid.depart {
        return None;
    }
    let duree = (raid.arrivee - raid.depart).max(1) as f64;
    let v_raid = trajets::longueur(&raid.chemin(depuis)) / duree;
    etat.flottes.iter().position(|f| {
        if f.vaisseaux.is_empty() || f.saut.is_some() {
            return false;
        }
        let rayon = crate::veille::detection_u(d, etat, f);
        if rayon <= 0.0 {
            return false;
        }
        // Assez de points pour ne pas laisser passer deux flottes qui se croisent entre deux regards.
        let v = v_raid + f.vitesse_u_s(d, TUTO_LIBRE).max(0.0);
        let pas = ((rayon / v.max(1e-6)) / 2.0).floor().clamp(1.0, 600.0) as i64;
        let voit = |t: i64| trajets::distance(raid.position(depuis, t), f.position_a(t)) <= rayon;
        (raid.depart..=fin).step_by(pas as usize).any(voit) || voit(fin)
    })
}

/// D1189 (Q-K268) : le radar du Périmètre de ma colonie a-t-il eu ce pillard (parti de `depuis`) dans son rayon, de son
/// départ jusqu'à `instant` ? Vu une fois, il reste suivi. D1300 : sans radar, la vue de la colonie (plus courte) ne le
/// voit qu'avec une chance, tirée une fois pour ce pillard et cette colonie.
pub fn vu_par_ma_colonie(
    d: &Donnees,
    etat: &EtatBase,
    depuis: Point,
    raid: &RaidEnRoute,
    instant: i64,
) -> bool {
    let (rayon, chance) = crate::dome::vue(d, etat);
    let fin = instant.min(raid.fin());
    if rayon <= 0.0 || fin < raid.depart {
        return false;
    }
    let ici = etat.position(d);
    if chance < 100.0 {
        let observateur = (ici[0].to_bits() ^ ici[1].to_bits().rotate_left(17)) as usize;
        if crate::flottes::tirage(raid.depart, &raid.base, observateur) >= chance {
            return false;
        }
    }
    passe_pres(depuis, raid, ici, rayon, fin)
}

/// Le raid est-il passé à moins de `rayon` de ce point, de son départ jusqu'à `fin` ?
fn passe_pres(depuis: Point, raid: &RaidEnRoute, ici: Point, rayon: f64, fin: i64) -> bool {
    let duree = (raid.arrivee - raid.depart).max(1) as f64;
    let v = trajets::longueur(&raid.chemin(depuis)) / duree;
    let pas = ((rayon / v.max(1e-6)) / 2.0).floor().clamp(1.0, 600.0) as i64;
    let voit = |t: i64| trajets::distance(raid.position(depuis, t), ici) <= rayon;
    (raid.depart..=fin).step_by(pas as usize).any(voit) || voit(fin)
}

/// D1812 : une plateforme de surveillance de la planète a-t-elle eu ce pillard dans son rayon ? Vu une fois, il reste suivi.
pub fn vu_par_plateforme(
    d: &Donnees,
    plateformes: &[crate::metiers::Plateforme],
    depuis: Point,
    raid: &RaidEnRoute,
    instant: i64,
) -> bool {
    let fin = instant.min(raid.fin());
    fin >= raid.depart
        && plateformes.iter().any(|p| {
            let rayon = crate::metiers::rayon_plateforme_u(d, p);
            rayon > 0.0 && passe_pres(depuis, raid, p.point, rayon, fin.min(p.fin))
        })
}

impl RaidEnRoute {
    /// Une route sans nom ni heure, à remplir.
    pub fn vide() -> RaidEnRoute {
        RaidEnRoute {
            base: String::new(),
            nom: String::new(),
            point: [0.0, 0.0],
            depart: 0,
            arrivee: 0,
            demi_tour: None,
            charge: false,
            pille: BTreeMap::new(),
            detour: Vec::new(),
            eclaireur: false,
        }
    }

    /// D1135 : chargée de son pillage, elle rentre à son escale `depuis` par le même chemin, à sa nouvelle allure.
    fn rentrer_charge(
        &mut self,
        depuis: Point,
        vitesse: f64,
        pille: BTreeMap<String, f64>,
        instant: i64,
    ) {
        let duree = ((trajets::longueur(&self.chemin(depuis)) / vitesse).ceil() as i64).max(1);
        self.depart = instant - duree;
        self.arrivee = instant;
        self.demi_tour = Some(instant);
        self.charge = true;
        self.pille = pille;
    }

    /// L'heure où le raid finit : à la colonie, ou de retour à l'escale après un demi-tour.
    pub fn fin(&self) -> i64 {
        self.demi_tour.map_or(self.arrivee, |t| 2 * t - self.depart)
    }

    /// Sa route, de son escale `depuis` à la colonie : tout droit, ou par les étapes que le Raider a tracées (D1840).
    pub fn chemin(&self, depuis: Point) -> trajets::Chemin {
        let mut chemin = vec![[depuis[0], depuis[1], 0.0]];
        for &p in self.detour.iter().chain(std::iter::once(&self.point)) {
            let [x, y, cout] = chemin[chemin.len() - 1];
            let [dx, dy] = trajets::ecart([x, y], p);
            chemin.push([x + dx, y + dy, cout + dx.hypot(dy)]);
        }
        chemin
    }

    /// Où en est la flotte à `instant`, sur sa route de son escale `depuis` à la colonie ; elle
    /// revient au même pas après un demi-tour (D693).
    pub fn position(&self, depuis: Point, instant: i64) -> Point {
        let duree = (self.arrivee - self.depart).max(1) as f64;
        let part = match self.demi_tour {
            Some(_) => (self.fin() - instant) as f64 / duree,
            None => (instant - self.depart) as f64 / duree,
        }
        .clamp(0.0, 1.0);
        if part <= 0.0 || part >= 1.0 {
            return if part <= 0.0 { depuis } else { self.point };
        }
        let chemin = self.chemin(depuis);
        trajets::point_a(&chemin, trajets::longueur(&chemin) * part)
    }
}

/// L'issue d'un raid (D685), dans le compte rendu du combat que reçoivent les deux colons.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IssueRaid {
    /// Le nom de la base de l'assaillant.
    pub attaquant: String,
    /// Le nom de la base attaquée.
    pub cible: String,
    /// La planète de la base attaquée.
    pub planete: String,
    /// L'état de la base avant et après le combat, en %.
    pub base_avant_pct: f64,
    pub base_apres_pct: f64,
    /// D974 : ce que le bouclier dôme de la cible a arrêté (ses PV perdus), en points.
    #[serde(default)]
    pub bouclier_pct: f64,
    /// D1445 : le bouclier dôme allumé au début du combat : ses PV, et ses PV pleins (le replay le montre à part de la base).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub bouclier: Option<(f64, f64)>,
    /// D1454 : les tourelles de la base, soudées à elle (elles tirent d'une seule voix, l'unité « bat ») : pour le replay.
    #[serde(default)]
    pub tourelles: usize,
    /// D1720 : le type d'attaque de chaque tourelle qui tire, pour le replay (à court de munitions, elle n'y est pas ; vide : un
    /// combat d'avant).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<crate::armes::Attaque>>")]
    pub attaques: Vec<crate::armes::Attaque>,
    /// Ce que l'assaillant a pillé.
    pub pille: BTreeMap<String, f64>,
    /// D1426 : les débris de la flotte de l'assaillant (kg) ; chez le défenseur, ce qui est entré à l'Entrepôt.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[ts(optional, as = "Option<BTreeMap<String, f64>>")]
    pub debris: BTreeMap<String, f64>,
    /// La base est tombée à 0 % : les forces de sécurité la sécurisent (D35).
    pub tombee: bool,
    /// Les véhicules du défenseur au combat (flotte, véhicule), dans l'ordre de ses unités « tank ».
    #[serde(default)]
    pub defenseurs: Vec<(usize, usize)>,
    /// Les flottes d'autres colons en couverture chez lui (D689), après ses propres véhicules.
    #[serde(default)]
    pub renforts: Vec<crate::couvertures::Renfort>,
    /// La prime touchée par l'assaillant pour avoir raidé un pillard (D673), en TX.
    #[serde(default)]
    #[ts(type = "number")]
    pub prime_tx: i64,
}

/// Ce qu'un raid peut piller : le minerai brut ou raffiné (D35), pas les déchets ni les lingots.
/// PROVISOIRE (Q-K71).
pub fn pillable(d: &Donnees, objet: &str) -> bool {
    d.objet(objet)
        .is_some_and(|o| o.categorie == "roche" || o.categorie == "ressource")
        && !matches!(objet, "scories" | "ferraille")
        && !objet.starts_with("lingot_")
}

/// Le minerai que la base a en stock, en kg.
pub fn minerai_stocke_kg(d: &Donnees, etat: &EtatBase) -> f64 {
    etat.entrepot
        .iter()
        .filter(|(objet, _)| pillable(d, objet))
        .map(|(objet, quantite)| quantite * d.poids_kg(objet))
        .sum()
}

/// L'état de la base face à un raid, en % : ce que les dégâts généraux lui laissent.
pub fn etat_base_pct(etat: &EtatBase) -> f64 {
    (100.0 - etat.degats_pct).clamp(0.0, 100.0)
}

/// La prime mise sur la tête d'un pillard pour ce raid (D673).
pub fn prime(r: &ReglesRaid, pille_kg: f64) -> f64 {
    r.prime_tx + r.prime_par_tonne_tx * pille_kg / 1000.0
}

/// Ce qu'il reste d'une prime posée à `pose` : elle baisse jusqu'à rien (D673).
pub fn prime_restante(r: &ReglesRaid, prime_tx: f64, pose: i64, maintenant: i64) -> f64 {
    let ecoule = (maintenant - pose).max(0) as f64;
    let duree = r.prime_duree_s.max(1) as f64;
    (prime_tx * (1.0 - ecoule / duree)).max(0.0)
}

/// Envoie la flotte `numero`, en escale sur la planète de `ici`, raider la base `base` (au point
/// `point` de cette planète). Rend l'instant de son arrivée.
#[allow(clippy::too_many_arguments)]
pub fn partir(
    d: &Donnees,
    ici: &Donnees,
    etat: &mut EtatBase,
    numero: usize,
    base: &str,
    nom: &str,
    point: Point,
    maintenant: i64,
) -> Result<i64, Refus> {
    partir_par(
        d,
        ici,
        etat,
        numero,
        (base, nom),
        point,
        (Vec::new(), false),
        maintenant,
    )
}

/// D1840 : le même départ, par la route qu'a tracée un Raider (ses points de passage ; aucun : tout droit). D1830 : `eclaireur` : elle va seulement observer la colonie.
#[allow(clippy::too_many_arguments)]
pub fn partir_par(
    d: &Donnees,
    ici: &Donnees,
    etat: &mut EtatBase,
    numero: usize,
    (base, nom): (&str, &str),
    point: Point,
    (etapes, eclaireur): (Vec<Point>, bool),
    maintenant: i64,
) -> Result<i64, Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    let tutoriel = etat.tutoriel;
    let flotte = etat
        .flottes
        .get_mut(numero)
        .filter(|f| !f.vaisseaux.is_empty())
        .ok_or(Refus::EmplacementVide)?;
    let ville = flotte
        .escale(maintenant)
        .ok_or(Refus::PasSurPlace)?
        .to_string();
    if d.planete_de_ville(&ville).map(|p| p.id.as_str()) != Some(ici.planete.as_str()) {
        return Err(Refus::PasSurPlace);
    }
    combat::prete_a_tirer(d, flotte)?;
    // D1775 : elle finit d'abord de charger ou de décharger.
    if flotte.fin_du_quai() > maintenant {
        return Err(Refus::AuQuai);
    }
    let depuis = ici.carte.villes.get(&ville).copied().unwrap_or(point);
    let vitesse = flotte.vitesse_u_s(d, tutoriel).max(1e-6);
    let route = RaidEnRoute {
        point,
        detour: etapes,
        ..RaidEnRoute::vide()
    };
    let arrivee = maintenant + (trajets::longueur(&route.chemin(depuis)) / vitesse).ceil() as i64;
    let detour = route.detour;
    let saut = flotte.saut.as_mut().ok_or(Refus::PasSurPlace)?;
    etat.a_attaque |= !eclaireur;
    saut.raid = Some(RaidEnRoute {
        base: base.to_string(),
        nom: nom.to_string(),
        point,
        depart: maintenant,
        arrivee,
        demi_tour: None,
        charge: false,
        pille: Default::default(),
        detour,
        eclaireur,
    });
    Ok(arrivee)
}

/// D2044 : jusqu'à quand cette colonie, sortie de la prise en main, est à l'abri des raids et des missiles. Rien si l'abri est
/// passé, ou si elle a attaqué une autre planète.
pub fn abri_des_debuts(d: &Donnees, etat: &EtatBase, instant: i64) -> Option<i64> {
    let fin = etat.premiere_horde_le? + d.flottes.combat.raid.abri_debut_s;
    (!etat.a_attaque && instant < fin).then_some(fin)
}

/// D1840 : une flotte qui vient de partir attaquer une structure de l'État prend la route qu'a tracée un Raider. Rend sa nouvelle
/// heure d'arrivée.
pub fn passer_par(
    d: &Donnees,
    ici: &Donnees,
    etat: &mut EtatBase,
    numero: usize,
    detour: Vec<Point>,
) -> Result<i64, Refus> {
    let tutoriel = etat.tutoriel;
    let flotte = etat.flottes.get_mut(numero).ok_or(Refus::EmplacementVide)?;
    let vitesse = flotte.vitesse_u_s(d, tutoriel).max(1e-6);
    let saut = flotte.saut.as_mut().ok_or(Refus::PasSurPlace)?;
    let depuis = ici.carte.villes.get(&saut.ville).copied();
    let raid = saut.raid.as_mut().ok_or(Refus::PasSurPlace)?;
    raid.detour = detour;
    let depuis = depuis.unwrap_or(raid.point);
    raid.arrivee = raid.depart + (trajets::longueur(&raid.chemin(depuis)) / vitesse).ceil() as i64;
    Ok(raid.arrivee)
}

/// Le pillard fait demi-tour (D693, D43) : la flotte `numero`, en route vers sa colonie, rentre à son
/// escale au même pas. Rend l'heure de son retour. Un poursuivant qui arrive au point de rencontre
/// avant ce retour le rattrape quand même (le serveur compare les deux heures).
pub fn demi_tour(etat: &mut EtatBase, numero: usize, maintenant: i64) -> Result<i64, Refus> {
    let raid = etat
        .flottes
        .get_mut(numero)
        .and_then(|f| f.saut.as_mut())
        .and_then(|s| s.raid.as_mut())
        .filter(|r| r.demi_tour.is_none() && r.depart <= maintenant && maintenant < r.arrivee)
        .ok_or(Refus::DemandeInvalide)?;
    raid.demi_tour = Some(maintenant);
    let retour = raid.fin();
    let raconte = crate::journal::Evenement::DemiTour {
        flotte: numero,
        cible: raid.nom.clone(),
        retour,
    };
    crate::journal::noter(etat, maintenant, raconte);
    Ok(retour)
}

/// La flotte qui a fait demi-tour est de retour à son escale (D693) : plus de raid.
pub fn rentrer(etat: &mut EtatBase, numero: usize) {
    if let Some(saut) = etat.flottes.get_mut(numero).and_then(|f| f.saut.as_mut()) {
        saut.raid = None;
    }
}

/// Les tourelles que la colonie oppose à un raid : celles du Périmètre avec leurs munitions et leurs modules, et les louées.
pub(crate) fn tourelles(d: &Donnees, cible: &EtatBase, instant: i64) -> Vec<Profil> {
    let mut stock = combat::munitions_perimetre(cible);
    let mut tours = combat::profils_tourelles(d, cible, &cible.tourelles, &mut stock);
    // D1548 : les modules de tir des lignes.
    crate::perimetre::regler(d, cible, &mut tours);
    // D986 : les tourelles louées à Open Security.
    tours.extend(
        crate::locations::tourelles(cible, instant)
            .iter()
            .map(|objet| combat::profil_tourelle_louee(d, objet)),
    );
    tours
}

/// Joue le raid de la flotte `numero` de l'assaillant contre la base `cible`, telle qu'elle est à
/// `instant` ; ne change rien. `ici` : les chiffres de la planète de la cible. `plafond_kg` : ce que
/// le train laisse encore piller. `renforts` : les flottes d'autres colons en couverture à la base
/// (nom de leur base, numéro, flotte), qui la défendent aussi (D689). `butin_pct` : le butin en plus
/// de l'assaillant (Raider, D690).
#[allow(clippy::too_many_arguments)]
pub fn jouer(
    ici: &Donnees,
    flotte: &crate::flottes::Flotte,
    numero: usize,
    cible: &EtatBase,
    plafond_kg: f64,
    instant: i64,
    renforts: &[(String, usize, &crate::flottes::Flotte)],
    butin_pct: f64,
) -> Combat {
    jouer_avec(
        ici, flotte, numero, cible, plafond_kg, instant, renforts, butin_pct, false,
    )
}

/// D2092 : d'où débouche cette flotte : le bout de la route qu'elle suit vraiment, depuis son escale.
fn venue(d: &Donnees, flotte: &crate::flottes::Flotte) -> Option<Point> {
    let saut = flotte.saut.as_ref()?;
    let ville = d.carte.villes.get(&saut.ville).copied();
    match &saut.raid {
        Some(r) => {
            let depuis = ville.or_else(|| r.detour.first().copied())?;
            trajets::venue(&r.chemin(depuis)).or(Some(depuis))
        }
        None => ville,
    }
}

/// D1802 : le même raid ; `exotique_d_abord` : l'assaillant (un Raider) charge d'abord l'exotique de la planète, puis les
/// autres minerais avec la place qui reste.
#[allow(clippy::too_many_arguments)]
pub fn jouer_avec(
    ici: &Donnees,
    flotte: &crate::flottes::Flotte,
    numero: usize,
    cible: &EtatBase,
    plafond_kg: f64,
    instant: i64,
    renforts: &[(String, usize, &crate::flottes::Flotte)],
    butin_pct: f64,
    exotique_d_abord: bool,
) -> Combat {
    let d = ici;
    let r = &d.flottes.combat;
    let mut unites = Vec::new();
    let mut profils: Vec<Profil> = Vec::new();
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
    // D980 (Preda, R11 : « vu que le % de la base est descendu, sa puissance défensive n'est plus la même ») : les
    // tourelles et les gardes entrent dans le combat à l'état de la base ; le passage suivant d'un train les trouve
    // affaiblies. D1454 : les tourelles font corps avec la base.
    let defense = (etat_base_pct(cible) / 100.0).clamp(0.0, 1.0);
    let tours = tourelles(d, cible, instant);
    let nombre = tours.len();
    let attaques = combat::attaques(&tours);
    for _ in 0..crate::securite::en_poste(cible, instant) {
        unites.push(UniteCombat {
            camp: Camp::Defenseur,
            genre: "garde".into(),
            vaisseau: None,
            modele: None,
        });
        profils.push(combat::profil_garde(d));
        sante.push(defense);
    }
    // Les flottes du colon arrêtées à sa base la défendent (BIBLE §11.2 : flotte de couverture).
    let chez_lui = cible.position(d);
    let mut defenseurs = Vec::new();
    let mut rentrees = [unites.len(); 2];
    for (f, defense) in cible.flottes.iter().enumerate() {
        if !defense.est_a(d, chez_lui) {
            continue;
        }
        let mut soute = defense.reserve();
        for i in combat::combattants(d, defense) {
            let v = &defense.vaisseaux[i];
            unites.push(UniteCombat {
                camp: Camp::Defenseur,
                genre: "tank".into(),
                vaisseau: None,
                modele: Some(v.modele.clone()),
            });
            profils.push(soute.profil(d, v));
            sante.push(1.0 - v.degats_pct.clamp(0.0, 100.0) / 100.0);
            defenseurs.push((f, i));
        }
    }
    let mut aides = Vec::new();
    rentrees[1] = unites.len();
    let mut dehors = [unites.len(); 2];
    for (base, f, renfort) in renforts {
        let vaisseaux = combat::combattants(d, renfort);
        let mut soute = renfort.reserve();
        for &i in &vaisseaux {
            let v = &renfort.vaisseaux[i];
            unites.push(UniteCombat {
                camp: Camp::Defenseur,
                genre: "tank".into(),
                vaisseau: None,
                modele: Some(v.modele.clone()),
            });
            profils.push(soute.profil(d, v));
            sante.push(1.0 - v.degats_pct.clamp(0.0, 100.0) / 100.0);
        }
        if !vaisseaux.is_empty() {
            aides.push(crate::couvertures::Renfort {
                base: base.clone(),
                flotte: *f,
                vaisseaux,
            });
        }
    }
    dehors[1] = unites.len();
    let avant = etat_base_pct(cible) / 100.0;
    unites.push(UniteCombat {
        camp: Camp::Defenseur,
        genre: "bat".into(),
        vaisseau: None,
        modele: None,
    });
    // D1112 : la colonie, au modèle commun des structures, à son niveau.
    let mut colonie = Profil::structure(d, crate::structures::COLONIE, cible.niveau_base());
    colonie.souder(d, tours, defense);
    colonie.pv /= crate::perimetre::recu(d, cible);
    // D1821 : son système contre-mesure part à la rencontre des missiles que porte la flotte.
    if crate::contremesures::pret(cible) {
        colonie.contremesures =
            crate::contremesures::generations(&r.missiles, &cible.contremesures);
    }
    profils.push(colonie);
    // D1454 : le bouclier dôme allumé est touché le premier.
    let devant = crate::dome::devant(cible);
    sante.push(avant + devant);
    let gardes = ["garde".to_string()];
    let regle = Cible {
        genre: "bat",
        gardes: &gardes,
        gardes_max: 0,
    };
    let meteo = crate::dangers::meteo(d, cible.position(d), instant);
    // D1728 : tant qu'il tient, les gardes sont à l'abri derrière lui ; D1847 : les renforts sont dehors ; D1879 : les flottes
    // du colon, rentrées, tirent sans être touchées.
    let abri = combat::Abri {
        base: unites.len() - 1,
        sans: avant,
        dehors,
        rentrees,
    };
    let mut hasard = Hasard::nouveau(instant, 0x7a1d, numero);
    // D2084 : les tranchées ouvertes, la flotte doit y passer ; ses missiles d'assaut partent avant elle.
    let (mut sante, salves, scene) = if cible.tranchees.ouvertes {
        let (apres, missiles) =
            crate::missiles::salve(d, &unites, &profils, &sante, &mut hasard, Some(abri));
        let premier = rentrees[0];
        let forces = crate::tranchees::raid::Forces {
            unites: &unites,
            profils: &profils,
            sante: &apres,
            siens: defenseurs
                .iter()
                .enumerate()
                .map(|(k, &(f, i))| (premier + k, f * 100 + i))
                .collect(),
            aides: dehors[0]..dehors[1],
        };
        let (s, _, fin) =
            crate::tranchees::raid::raid(d, cible, &forces, (instant, numero), venue(d, flotte));
        let mut toutes = vec![sante];
        let mut salves = Vec::new();
        if !missiles.is_empty() {
            toutes.push(apres);
            salves.push(missiles);
        }
        toutes.push(fin);
        salves.push(Vec::new());
        (toutes, salves, Some(Box::new(s)))
    } else {
        let (sante, salves) = combat::echanger_abrites(
            d,
            &unites,
            &profils,
            sante,
            &regle,
            hasard,
            meteo.as_ref(),
            Some(abri),
        );
        (sante, salves, None)
    };
    let fin = sante.last().cloned().unwrap_or_default();
    let reste = fin.last().copied().unwrap_or(avant + devant);
    crate::dome::sans_bouclier(&mut sante, devant);
    // D974 : le bouclier dôme allumé de la cible prend les coups avant la base, tant qu'il a des PV.
    let perte_pct = (avant + devant - reste).max(0.0) * 100.0;
    let bouclier_pct = crate::dome::absorbe(cible, perte_pct);
    let apres = (avant - (perte_pct - bouclier_pct) / 100.0).clamp(0.0, 1.0);
    let flotte_detruite = !combat::debout(&unites, &fin, Camp::Assaillant);
    let mut pille = BTreeMap::new();
    if !flotte_detruite && apres * 100.0 <= r.raid.seuil_pillage_pct + 1e-9 {
        // La flotte pille selon son état et la place qui reste dans sa soute.
        let etats: Vec<f64> = unites
            .iter()
            .zip(&fin)
            .filter(|(u, _)| u.camp == Camp::Assaillant)
            .map(|(_, &h)| h)
            .collect();
        let etat_flotte = etats.iter().sum::<f64>() / etats.len().max(1) as f64;
        // Plus la base est à terre, plus on emporte : de part_au_seuil_pct juste au seuil à
        // part_a_zero_pct quand elle tombe, tiré entre les deux bornes.
        let x = ((r.raid.seuil_pillage_pct - apres * 100.0) / r.raid.seuil_pillage_pct.max(1e-9))
            .clamp(0.0, 1.0);
        let borne = |i: usize| {
            r.raid.part_au_seuil_pct[i]
                + (r.raid.part_a_zero_pct[i] - r.raid.part_au_seuil_pct[i]) * x
        };
        let tirage = Hasard::nouveau(instant, 0x91e, numero).suivant();
        let portee =
            (borne(0) + (borne(1) - borne(0)) * tirage) / 100.0 * (1.0 + butin_pct / 100.0);
        // Jamais plus que la place libre, même avec le butin du Raider (D690).
        let libre = (flotte.soute_max_kg(d) - flotte.fret_kg(d)).max(0.0);
        let place = (libre * etat_flotte * portee).min(libre);
        let total = minerai_stocke_kg(d, cible);
        let kg = place.min(plafond_kg.max(0.0)).min(total);
        if kg > 1e-6 && total > 0.0 {
            // D1802 : l'exotique d'abord ; le reste se partage entre les autres minerais.
            let exotique = exotique_d_abord
                .then(|| d.ici().map(|p| p.exotique.as_str()))
                .flatten();
            let poids = |o: &str| cible.stock(o).max(0.0) * d.poids_kg(o);
            let precieux = exotique.map_or(0.0, poids).min(kg);
            let part = (kg - precieux) / (total - exotique.map_or(0.0, poids)).max(1e-9);
            for (objet, &quantite) in &cible.entrepot {
                if !pillable(d, objet) || quantite <= 0.0 {
                    continue;
                }
                let pris = if exotique == Some(objet.as_str()) {
                    precieux / d.poids_kg(objet).max(1e-9)
                } else {
                    quantite * part.min(1.0)
                };
                if pris > 1e-9 {
                    pille.insert(objet.clone(), pris);
                }
            }
        }
    }
    let mut debris = BTreeMap::new();
    for (u, &h) in unites.iter().zip(&fin) {
        if let (Camp::Assaillant, Some(v)) =
            (u.camp, u.vaisseau.and_then(|i| flotte.vaisseaux.get(i)))
        {
            let depart = 1.0 - v.degats_pct.clamp(0.0, 100.0) / 100.0;
            crate::restes::ajouter_debris(d, &mut debris, v, depart, h);
        }
    }
    Combat {
        train: None,
        camp: None,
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
        lieu: Some(chez_lui),
        flotte_detruite,
        defense: None,
        raid: Some(IssueRaid {
            attaquant: String::new(),
            cible: String::new(),
            planete: d.planete.clone(),
            base_avant_pct: avant * 100.0,
            base_apres_pct: apres * 100.0,
            bouclier_pct,
            bouclier: crate::dome::au_combat(d, cible),
            tourelles: nombre,
            attaques,
            pille,
            debris,
            tombee: apres <= 1e-9,
            defenseurs,
            renforts: aides,
            prime_tx: 0,
        }),
        interception: None,
        meteo,
        modeles: Vec::new(),
        tranchees: scene,
    }
}

/// Le kg d'un pillage.
pub fn kg_pille(d: &Donnees, pille: &BTreeMap<String, f64>) -> f64 {
    pille.iter().map(|(o, q)| q * d.poids_kg(o)).sum()
}

fn garder(d: &Donnees, etat: &mut EtatBase, combat: &Combat, camp: Camp) {
    combat::garder(d, etat, combat.clone(), camp);
}

/// La base attaquée subit le raid : son état, le minerai pillé, ses défenseurs blessés.
pub fn subir(d: &Donnees, etat: &mut EtatBase, combat: &Combat) {
    let Some(issue) = &combat.raid else {
        return;
    };
    etat.degats_pct = (100.0 - issue.base_apres_pct).clamp(0.0, 100.0);
    etat.bouclier_pv = (etat.bouclier_pv - issue.bouclier_pct).max(0.0);
    match &combat.tranchees {
        Some(s) => crate::tranchees::raid::subir(d, etat, s, &issue.defenseurs),
        None => combat::consommer_tourelles(d, etat),
    }
    crate::perimetre::user(d, etat);
    crate::contremesures::depenser(d, etat, combat);
    for (objet, quantite) in &issue.pille {
        let pris = quantite.min(etat.stock(objet));
        etat.ajouter(objet, -pris);
    }
    let fin = combat.sante.last().cloned().unwrap_or_default();
    let blesses = combat
        .unites
        .iter()
        .zip(&fin)
        .filter(|(u, _)| u.camp == Camp::Defenseur && u.genre == "tank")
        .map(|(_, &h)| h);
    // D982 : l'indice de chacun dans le combat, pour ses missiles et contre-mesures dépensés.
    let rangs = combat
        .unites
        .iter()
        .enumerate()
        .filter(|(_, u)| u.camp == Camp::Defenseur && u.genre == "tank")
        .map(|(j, _)| j);
    // D2077 : et les munitions de chaque flotte.
    let mut siens: BTreeMap<usize, Vec<(usize, usize)>> = BTreeMap::new();
    for ((&(f, i), h), j) in issue.defenseurs.iter().zip(blesses).zip(rangs) {
        if let Some(v) = etat
            .flottes
            .get_mut(f)
            .and_then(|fl| fl.vaisseaux.get_mut(i))
        {
            v.degats_pct = ((1.0 - h) * 100.0).clamp(0.0, 100.0);
            siens.entry(f).or_default().push((i, j));
        }
    }
    for (f, siens) in siens {
        combat::consommer_unites(d, &mut etat.flottes[f], combat, &siens);
    }
    // D1426 : les débris de la flotte de l'assaillant, dans la place libre de l'Entrepôt.
    let debris = crate::restes::a_l_entrepot(d, etat, &issue.debris);
    let raconte = crate::journal::Evenement::RaidSubi {
        attaquant: issue.attaquant.clone(),
        base_pct: issue.base_apres_pct,
        pille_kg: kg_pille(d, &issue.pille),
        debris_kg: debris.values().sum(),
    };
    crate::journal::noter(etat, combat.instant, raconte);
    // D1748 : deux badges que le message ne suffit pas à décider (la flotte du pillard est-elle tombée ?).
    if combat.flotte_detruite {
        crate::capitale::accorder(d, etat, "essuyez_vos_pieds", combat.instant);
    } else if les_mains_vides(d, combat) {
        crate::capitale::accorder(d, etat, "frigo_vide", combat.instant);
    }
    let mut garde = combat.clone();
    if let Some(r) = garde.raid.as_mut() {
        r.debris = debris;
    }
    garder(d, etat, &garde, Camp::Defenseur);
}

/// D1748 : le pillard a ouvert la colonie, sa flotte est debout, et il n'y avait rien à prendre.
fn les_mains_vides(d: &Donnees, combat: &Combat) -> bool {
    let seuil = d.flottes.combat.raid.seuil_pillage_pct;
    !combat.flotte_detruite
        && combat.raid.as_ref().is_some_and(|issue| {
            issue.base_apres_pct <= seuil + 1e-9 && kg_pille(d, &issue.pille) <= 1e-6
        })
}

/// La flotte de l'assaillant revient de son raid : blessée, chargée de son pillage ; à 0 %, sa soute perdue, elle est
/// rapatriée à la base (D40). D1135 (Preda, 16/12, Q-K74 : « quand il rentre chez lui son vaisseau est plus lourd,
/// chargé de minerai volé, donc il vole un peu moins vite ; s'il ne se fait pas intercepter il rentre ») : avec un
/// pillage et son escale `escale`, elle y rentre au pas de la flotte chargée (la charge la ralentit, D671), et peut être
/// interceptée en route ; sinon elle est tout de suite en escale.
pub fn mener(
    d: &Donnees,
    etat: &mut EtatBase,
    numero: usize,
    combat: &Combat,
    escale: Option<Point>,
) {
    let tutoriel = etat.tutoriel;
    let Some(issue) = &combat.raid else {
        return;
    };
    let base = etat.position(d);
    let Some(flotte) = etat.flottes.get_mut(numero) else {
        return;
    };
    let fin = combat.sante.last().cloned().unwrap_or_default();
    combat::consommer(d, flotte, combat, Camp::Assaillant);
    for (u, h) in combat.unites.iter().zip(&fin) {
        if let (Camp::Assaillant, Some(i)) = (u.camp, u.vaisseau) {
            if let Some(v) = flotte.vaisseaux.get_mut(i) {
                v.degats_pct = ((1.0 - h) * 100.0).clamp(0.0, 100.0);
            }
        }
    }
    if combat.flotte_detruite {
        flotte.tomber(d, base);
        flotte.saut = None;
    } else {
        for (objet, quantite) in &issue.pille {
            *flotte.soute.entry(objet.clone()).or_insert(0.0) += quantite;
        }
        let vitesse = flotte.vitesse_u_s(d, tutoriel).max(1e-6);
        let charge = kg_pille(d, &issue.pille) > 1e-6;
        if let Some(saut) = flotte.saut.as_mut() {
            match (escale, saut.raid.as_mut()) {
                (Some(depuis), Some(raid)) if charge => {
                    raid.rentrer_charge(depuis, vitesse, issue.pille.clone(), combat.instant);
                }
                _ => saut.raid = None,
            }
        }
    }
    let retour = etat
        .flottes
        .get(numero)
        .and_then(|f| f.saut.as_ref())
        .and_then(|s| s.raid.as_ref())
        .filter(|r| r.charge)
        .map(RaidEnRoute::fin);
    crate::tresor::devoir(etat, "prime", issue.prime_tx);
    let raconte = crate::journal::Evenement::RaidMene {
        flotte: numero,
        cible: issue.cible.clone(),
        pille_kg: kg_pille(d, &issue.pille),
        flotte_detruite: combat.flotte_detruite,
        prime_tx: issue.prime_tx,
        retour,
    };
    crate::journal::noter(etat, combat.instant, raconte);
    if les_mains_vides(d, combat) {
        crate::capitale::accorder(d, etat, "visite_guidee", combat.instant);
    }
    garder(d, etat, combat, Camp::Assaillant);
}

/// D1831 : la flotte `numero` vient de piller une mine de l'État : elle rentre à son escale `depuis` par la `route` de son
/// attaque, chargée, et on peut lui reprendre ce qu'elle porte. Rend l'heure de son retour.
pub fn repartir_charge(
    d: &Donnees,
    etat: &mut EtatBase,
    numero: usize,
    mut route: RaidEnRoute,
    depuis: Point,
    pille: BTreeMap<String, f64>,
    instant: i64,
) -> Option<i64> {
    let tutoriel = etat.tutoriel;
    let flotte = etat.flottes.get_mut(numero)?;
    let vitesse = flotte.vitesse_u_s(d, tutoriel).max(1e-6);
    let saut = flotte.saut.as_mut()?;
    route.rentrer_charge(depuis, vitesse, pille, instant);
    let fin = route.fin();
    saut.raid = Some(route);
    Some(fin)
}

/// Arrivée, la flotte trouve la base hors d'atteinte (sécurisée, protégée, partie) : elle revient
/// en escale sans combattre.
/// D980 (Preda, R11 : « une minute après, la planète déploie les forces de sécurité, une flotte hyper costaude qui
/// fait tomber n'importe quel attaquant à 0 % ») : la flotte arrivée sur une base sécurisée tombe à 0 % et rentre.
pub fn repousser(etat: &mut EtatBase, numero: usize, instant: i64) {
    let Some(flotte) = etat.flottes.get_mut(numero) else {
        return;
    };
    let cible = flotte
        .saut
        .as_mut()
        .and_then(|s| s.raid.take())
        .map(|r| r.nom)
        .unwrap_or_default();
    for v in &mut flotte.vaisseaux {
        v.degats_pct = 100.0;
    }
    let raconte = crate::journal::Evenement::RaidRepousse {
        flotte: numero,
        cible,
    };
    crate::journal::noter(etat, instant, raconte);
}

pub fn annuler(etat: &mut EtatBase, numero: usize, instant: i64) {
    let Some(flotte) = etat.flottes.get_mut(numero) else {
        return;
    };
    let Some(raid) = flotte.saut.as_mut().and_then(|s| s.raid.take()) else {
        return;
    };
    let raconte = crate::journal::Evenement::RaidAnnule {
        flotte: numero,
        cible: raid.nom,
    };
    crate::journal::noter(etat, instant, raconte);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::{donnees, donnees_de};
    use crate::flottes::{Flotte, Saut, Vaisseau};

    /// Une flotte de `n` véhicules armés, en escale à Cendrelune (Aliare).
    fn raiders(n: usize, tourelles: usize) -> Flotte {
        raiders_de(n, tourelles, crate::armes::VIEUX_STOCK)
    }

    /// Pareil, avec ces tourelles (D841).
    fn raiders_de(n: usize, tourelles: usize, objet: &str) -> Flotte {
        let d = donnees();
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
        // D862 : leurs munitions, pour un combat.
        if let Some(m) = crate::armes::munition(&d.flottes.tourelles, objet) {
            let kg = d.flottes.tourelles.munitions_kg * (n * tourelles) as f64;
            if kg > 0.0 {
                f.soute.insert(m, kg);
            }
        }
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
        f
    }

    fn cible() -> EtatBase {
        let mut etat = EtatBase::arrivee_sur("aliare", 1_000);
        etat.tutoriel = TUTO_LIBRE;
        etat.degats_pct = 0.0;
        // D1112 : une colonie de Major (ses bâtiments au niveau 3, D687) : elle se défend à son niveau.
        for b in etat.batiments.values_mut() {
            b.niveau = b.niveau.max(3);
        }
        etat.ajouter("ferrite", 2_000.0);
        etat.ajouter("aliarium", 500.0);
        etat.ajouter("perimetre:munitions_magique", 1_000.0);
        etat.ajouter("scories", 300.0);
        etat
    }

    /// D1819 : les missiles que porte la flotte rencontrent le système contre-mesure du Périmètre ; ceux qu'il a tirés
    /// quittent son magasin. Vide ou désarmé, tout passe.
    #[test]
    fn le_systeme_contre_mesure_arrete_les_missiles_du_raid() {
        let d = donnees_de("aliare");
        let m = &d.flottes.combat.missiles;
        let mut f = raiders(4, 1);
        for v in &mut f.vaisseaux {
            v.equipements.push(m.lanceur.clone());
            v.contenus
                .insert(m.lanceur.clone(), [(m.assaut[0].clone(), 2.0)].into());
        }
        let raid = |coupees: bool| {
            let mut base = cible();
            base.contremesures = [(m.contremesures[1].clone(), 5.0)].into();
            base.contremesures_coupees = coupees;
            let combat = jouer(d, &f, 0, &base, 1e9, 1_000, &[], 0.0);
            let missiles: Vec<_> = combat
                .salves
                .iter()
                .flatten()
                .filter(|t| t.missile)
                .cloned()
                .collect();
            subir(d, &mut base, &combat);
            (missiles, crate::contremesures::charges(&base))
        };
        let (tirs, reste) = raid(false);
        assert_eq!(tirs.len(), 8);
        let contre = tirs.iter().filter(|t| t.contremesure.is_some()).count();
        assert!(contre > 0, "{tirs:?}");
        assert_eq!(reste, 5 - contre);
        assert!(tirs.iter().any(|t| !t.touche));
        let (tirs, reste) = raid(true);
        assert!(tirs.iter().all(|t| t.touche && t.contremesure.is_none()));
        assert_eq!(reste, 5);
    }

    /// D1426 : l'assaillant blessé laisse des débris métalliques à l'Entrepôt de la base attaquée.
    #[test]
    fn l_assaillant_blesse_laisse_des_debris() {
        let d = donnees_de("aliare");
        let mut base = cible();
        base.entrepot.clear();
        base.tourelles = vec![crate::armes::VIEUX_STOCK.to_string(); 3];
        base.ajouter("perimetre:munitions_magique", 500.0);
        let combat = jouer(d, &raiders(2, 1), 0, &base, 1e9, 1_000, &[], 0.0);
        let issue = combat.raid.as_ref().unwrap();
        assert!(issue.debris["debris_fer"] > 1.0, "{:?}", issue.debris);
        subir(d, &mut base, &combat);
        assert!(base.stock("debris_fer") >= 1.0);
        let garde = base.combats.last().unwrap().raid.as_ref().unwrap();
        assert_eq!(garde.debris["debris_fer"], base.stock("debris_fer"));
    }

    /// D1748 : Essuyez vos pieds si la flotte du pillard tombe, Frigo vide s'il passe et ne trouve rien ; sinon rien.
    #[test]
    fn un_raid_subi_vaut_un_badge_selon_son_issue() {
        let ici = donnees_de("aliare");
        let obtenus = |degats_pct: f64, minerai: bool, tombe: bool| {
            let mut base = cible();
            base.degats_pct = degats_pct;
            if !minerai {
                base.entrepot.clear();
            }
            base.tourelles = vec!["tourelle_percante_2".to_string(); if tombe { 12 } else { 0 }];
            let mut combat = jouer(ici, &raiders(3, 2), 0, &base, 1_000.0, 5_000, &[], 0.0);
            combat.flotte_detruite = tombe;
            subir(ici, &mut base, &combat);
            // Le pillard, de son côté.
            let mut pillard = cible();
            pillard.flottes = vec![raiders(3, 2)];
            mener(ici, &mut pillard, 0, &combat, None);
            [base, pillard].map(|b| {
                let ids = b.hauts_faits.iter().map(|h| h.id.clone());
                ids.filter(|id| id != "toit_ouvrant").collect::<Vec<_>>()
            })
        };
        let vide: [&str; 0] = [];
        assert_eq!(obtenus(70.0, true, false), [vide, vide]);
        assert_eq!(
            obtenus(70.0, false, false),
            [["frigo_vide"], ["visite_guidee"]]
        );
        let [colonie, pillard] = obtenus(0.0, false, true);
        assert_eq!(colonie, ["essuyez_vos_pieds"]);
        assert_eq!(pillard, vide);
    }

    #[test]
    fn on_pille_le_minerai_pas_les_dechets() {
        let d = donnees();
        assert!(pillable(d, "ferrite"));
        assert!(pillable(d, "minerai_brut"));
        assert!(!pillable(d, "scories"));
        assert!(!pillable(d, "lingot_fer"));
        assert!(!pillable(d, "charbon"));
    }

    #[test]
    fn un_raid_entame_la_base_et_pille_sous_le_seuil() {
        let ici = donnees_de("aliare");
        let mut base = cible();
        // Une base sans défense, déjà bien abîmée.
        base.degats_pct = 70.0;
        let flotte = raiders(3, 2);
        let combat = jouer(ici, &flotte, 0, &base, 1_000.0, 5_000, &[], 0.0);
        let issue = combat.raid.clone().unwrap();
        assert!(!combat.flotte_detruite);
        assert!(issue.base_apres_pct < issue.base_avant_pct);
        assert!(issue.base_apres_pct <= ici.flottes.combat.raid.seuil_pillage_pct);
        let kg = kg_pille(ici, &issue.pille);
        assert!(kg > 0.0 && kg <= 1_000.0 + 1e-6);
        assert!(!issue.pille.contains_key("scories"));
        // Le même raid se rejoue à l'identique.
        assert_eq!(
            jouer(ici, &flotte, 0, &base, 1_000.0, 5_000, &[], 0.0),
            combat
        );
        // La base le subit, l'assaillant l'emporte.
        let ferrite = base.stock("ferrite");
        subir(ici, &mut base, &combat);
        assert!(base.stock("ferrite") < ferrite);
        assert!((base.degats_pct - (100.0 - issue.base_apres_pct)).abs() < 1e-9);
        let mut assaillant = EtatBase::neuve(1_000);
        assaillant.flottes.push(flotte.clone());
        mener(donnees(), &mut assaillant, 0, &combat, None);
        let soute: f64 = assaillant.flottes[0].soute.values().sum();
        assert!(soute > 0.0);
        assert!(assaillant.flottes[0].escale(5_000).is_some());
        // D1135 : avec son escale, la flotte chargée y rentre au pas de la charge, et n'y est qu'à la fin du retour.
        let point = base.position(ici);
        let depuis = ici.carte.villes["cendrelune"];
        let mut charge = EtatBase::neuve(1_000);
        let mut f = flotte.clone();
        let vide = f.vitesse_u_s(donnees(), TUTO_LIBRE);
        f.saut.as_mut().unwrap().raid = Some(RaidEnRoute {
            base: "cible".into(),
            nom: "Cible".into(),
            point,
            depart: 1_000,
            arrivee: combat.instant,
            demi_tour: None,
            charge: false,
            pille: Default::default(),
            detour: Vec::new(),
            eclaireur: false,
        });
        charge.flottes.push(f);
        mener(donnees(), &mut charge, 0, &combat, Some(depuis));
        let raid = charge.flottes[0]
            .saut
            .as_ref()
            .unwrap()
            .raid
            .clone()
            .unwrap();
        assert!(raid.charge);
        assert_eq!(raid.demi_tour, Some(combat.instant));
        let a_vide = trajets::distance(depuis, point) / vide;
        assert!(
            (raid.fin() - combat.instant) as f64 > a_vide,
            "la charge ralentit"
        );
        assert_eq!(raid.position(depuis, combat.instant), point);
        assert!(trajets::distance(raid.position(depuis, raid.fin()), depuis) < 1e-6);
        assert!(charge.flottes[0].escale(raid.fin() - 1).is_none());
        rentrer(&mut charge, 0);
        assert!(charge.flottes[0].escale(raid.fin()).is_some());
    }

    /// D2084 : les tranchées ouvertes, une flotte ennemie y passe. Le récit se rejoue à l'identique, la base prend les dégâts de
    /// la bataille et ses tourelles brûlent leurs munitions.
    #[test]
    fn un_raid_passe_par_les_tranchees() {
        let ici = donnees_de("aliare");
        let mut base = crate::tranchees::assaut::essais::base(8, 1);
        base.planete = "aliare".into();
        base.tranchees.ouvertes = true;
        let flotte = raiders(4, 2);
        let joue = |b: &EtatBase| jouer(ici, &flotte, 0, b, 1_000.0, 5_000, &[], 0.0);
        let combat = joue(&base);
        let scene = combat.tranchees.as_ref().expect("la scène est gardée");
        assert!(scene.horde.as_ref().is_some_and(|h| h.raid.is_some()));
        assert_eq!(joue(&base), combat);
        let issue = combat.raid.clone().unwrap();
        assert!(issue.base_apres_pct <= issue.base_avant_pct);
        // Chaque véhicule de l'assaillant a sa santé, avant et après.
        let (debut, fin) = (combat.sante.first().unwrap(), combat.sante.last().unwrap());
        for (i, u) in combat.unites.iter().enumerate() {
            assert!(fin[i] <= debut[i] + 1e-9, "{:?}", u.modele);
        }
        let munitions = |b: &EtatBase| -> f64 {
            b.entrepot
                .iter()
                .filter(|(o, _)| o.contains("munitions_"))
                .map(|(_, q)| q)
                .sum()
        };
        let avant = munitions(&base);
        subir(ici, &mut base, &combat);
        assert!((base.degats_pct - (100.0 - issue.base_apres_pct)).abs() < 1e-6);
        assert!(munitions(&base) < avant, "les tourelles ont tiré");
        // Fermées, l'ancien combat : pas de scène.
        base.tranchees.ouvertes = false;
        assert!(joue(&base).tranchees.is_none());
    }

    /// D2084 : une colonie à terre, sans tourelle : un véhicule seul n'y passe pas devant ceux d'un allié venu la garder.
    #[test]
    fn un_allie_garde_une_colonie_a_terre() {
        let ici = donnees_de("aliare");
        let mut base = crate::tranchees::assaut::essais::base(1, 1);
        base.planete = "aliare".into();
        base.tranchees.ouvertes = true;
        base.tourelles.clear();
        base.degats_pct = 99.0;
        let (seul, garde) = (raiders(1, 1), raiders(3, 1));
        for k in 0..40 {
            let t = 5_000 + k * 7_919;
            let aides = [("Voisin".to_string(), 0, &garde)];
            let combat = jouer(ici, &seul, 0, &base, 1_000.0, t, &aides, 0.0);
            assert!(combat.flotte_detruite, "attaque {k}");
        }
    }

    #[test]
    fn on_emporte_plus_quand_la_base_tombe() {
        let ici = donnees_de("aliare");
        let r = &ici.flottes.combat.raid;
        let flotte = raiders(1, 1);
        let porte = flotte.soute_max_kg(ici);
        let kg_apres = |degats: f64| {
            let mut base = cible();
            base.degats_pct = degats;
            base.ajouter("ferrite", 1_000_000.0);
            let issue = jouer(ici, &flotte, 0, &base, 1e12, 5_000, &[], 0.0)
                .raid
                .unwrap();
            (issue.base_apres_pct, kg_pille(ici, &issue.pille))
        };
        // Juste sous le seuil : une petite part de ce que la flotte peut porter.
        let (apres, peu) = kg_apres(100.0 - r.seuil_pillage_pct + 0.5);
        assert!(apres > 15.0, "la base reste près du seuil : {apres}");
        assert!(peu > 0.0 && peu <= porte * 0.4, "{peu} sur {porte}");
        // La base tombe à 0 % : presque tout ce qu'elle peut porter.
        let (apres, beaucoup) = kg_apres(99.5);
        assert!(apres <= 1e-9);
        assert!(
            beaucoup >= porte * r.part_a_zero_pct[0] / 100.0 - 1e-6,
            "{beaucoup} sur {porte}"
        );
        assert!(beaucoup > peu * 2.0);
    }

    #[test]
    fn le_raider_emporte_plus_de_butin() {
        let ici = donnees_de("aliare");
        let r = &ici.flottes.combat.raid;
        let flotte = raiders(1, 1);
        let mut base = cible();
        base.degats_pct = 100.0 - r.seuil_pillage_pct + 0.5;
        base.ajouter("ferrite", 1_000_000.0);
        let kg = |base: &EtatBase, butin: f64| {
            let issue = jouer(ici, &flotte, 0, base, 1e12, 5_000, &[], butin)
                .raid
                .unwrap();
            kg_pille(ici, &issue.pille)
        };
        let (simple, raider) = (kg(&base, 0.0), kg(&base, 15.0));
        assert!(simple > 0.0);
        assert!((raider / simple - 1.15).abs() < 1e-6, "{simple} → {raider}");
        // Jamais plus que la soute.
        base.degats_pct = 99.5;
        assert!(kg(&base, 1_000.0) <= flotte.soute_max_kg(ici) + 1e-6);
    }

    #[test]
    fn une_base_intacte_ne_se_pille_pas_d_un_coup() {
        let ici = donnees_de("aliare");
        let base = cible();
        let combat = jouer(ici, &raiders(1, 1), 0, &base, 10_000.0, 5_000, &[], 0.0);
        let issue = combat.raid.unwrap();
        assert!(issue.base_apres_pct > ici.flottes.combat.raid.seuil_pillage_pct);
        assert!(issue.pille.is_empty());
    }

    #[test]
    fn les_tourelles_et_les_flottes_a_la_base_defendent() {
        let ici = donnees_de("aliare");
        let mut base = cible();
        let nue = jouer(ici, &raiders(2, 1), 0, &base, 0.0, 7_000, &[], 0.0)
            .raid
            .unwrap();
        base.tourelles = vec!["tourelle_percante_2".to_string(); 4];
        let point = base.position(ici);
        let mut garde = raiders(2, 2);
        garde.saut = None;
        garde.position = point;
        base.flottes.push(garde);
        let combat = jouer(ici, &raiders(2, 1), 0, &base, 0.0, 7_000, &[], 0.0);
        let defendue = combat.raid.clone().unwrap();
        assert_eq!(defendue.defenseurs.len(), 2);
        assert!(defendue.base_apres_pct > nue.base_apres_pct);
        let avant = base.flottes[0].soute.clone();
        subir(ici, &mut base, &combat);
        // D2077 : elle y a tiré ses munitions.
        assert_ne!(base.flottes[0].soute, avant);
        // D1879 : rentrée, elle défend sans être touchée.
        assert!(base.flottes[0]
            .vaisseaux
            .iter()
            .all(|v| v.degats_pct == 0.0));
    }

    /// D980 : dans un train, le passage suivant trouve des tourelles affaiblies (à l'état de la base) ; et après la
    /// minute, les forces de sécurité mettent le pillard à 0 %.
    #[test]
    fn le_train_affaiblit_la_defense() {
        let ici = donnees_de("aliare");
        let mut base = cible();
        base.tourelles = vec!["tourelle_percante_2".to_string(); 4];
        // D1454 : la base et ses quatre tourelles, d'un seul bloc, à l'état de la base.
        let tours = |c: &Combat| -> f64 {
            assert_eq!(c.raid.as_ref().unwrap().tourelles, 4);
            let bat = c.unites.iter().position(|u| u.genre == "bat").unwrap();
            c.sante[0][bat] * 4.0
        };
        let intacte = jouer(ici, &raiders(2, 1), 0, &base, 0.0, 7_000, &[], 0.0);
        base.degats_pct = 60.0;
        let entamee = jouer(ici, &raiders(2, 1), 0, &base, 0.0, 7_000, &[], 0.0);
        assert!((tours(&entamee) - 0.4 * 4.0).abs() < 1e-9);
        assert!(tours(&intacte) > tours(&entamee));
        // Et la base, moins défendue, descend plus bas.
        let apres = |c: &Combat| c.raid.as_ref().unwrap().base_apres_pct;
        assert!(apres(&entamee) < apres(&intacte));
        // Les forces de sécurité : la flotte tombe à 0 % et rentre.
        let mut chez_moi = crate::etat::EtatBase::neuve(0);
        chez_moi.flottes.push(raiders(2, 1));
        repousser(&mut chez_moi, 0, 7_000);
        assert!(chez_moi.flottes[0]
            .vaisseaux
            .iter()
            .all(|v| v.degats_pct >= 100.0));
    }

    /// D1720 : le rapport dit comment tire chaque tourelle ; celle qui n'a pas ses munitions n'y est pas.
    #[test]
    fn le_rapport_dit_le_type_des_tourelles_qui_tirent() {
        let ici = donnees_de("aliare");
        let mut base = cible(); // des munitions magiques, aucune perçante
        base.tourelles = vec![
            "tourelle_percante_2".to_string(),
            "tourelle_magique_2".to_string(),
        ];
        let combat = jouer(ici, &raiders(2, 1), 0, &base, 0.0, 7_000, &[], 0.0);
        let raid = combat.raid.unwrap();
        assert_eq!(raid.tourelles, 2);
        assert_eq!(raid.attaques, vec![crate::armes::Attaque::Magique]);
    }

    #[test]
    fn partir_d_une_escale_seulement() {
        let d = donnees();
        let ici = donnees_de("aliare");
        let mut etat = EtatBase::neuve(1_000);
        etat.tutoriel = TUTO_LIBRE;
        etat.flottes.push(raiders(1, 1));
        let point = [1_000.0, 1_000.0];
        let arrivee = partir(d, ici, &mut etat, 0, "b1", "Cible", point, 100).unwrap();
        assert!(arrivee > 100);
        assert!(etat.flottes[0].escale(100).is_none());
        // Déjà en route : on ne repart pas.
        assert_eq!(
            partir(d, ici, &mut etat, 0, "b1", "Cible", point, 100),
            Err(Refus::PasSurPlace)
        );
        annuler(&mut etat, 0, arrivee);
        assert!(etat.flottes[0].escale(arrivee).is_some());
        // Le demi-tour (D693) : le retour prend le temps déjà roulé ; une seule fois, et pas à l'arrivée.
        let arrivee = partir(d, ici, &mut etat, 0, "b1", "Cible", point, 200).unwrap();
        assert_eq!(
            demi_tour(&mut etat, 0, arrivee),
            Err(Refus::DemandeInvalide)
        );
        assert_eq!(demi_tour(&mut etat, 0, 230), Ok(260));
        assert_eq!(demi_tour(&mut etat, 0, 240), Err(Refus::DemandeInvalide));
        assert!(etat.journal.iter().any(|m| matches!(
            m.quoi,
            crate::journal::Evenement::DemiTour { retour: 260, .. }
        )));
        assert!(etat.flottes[0].escale(250).is_none());
        rentrer(&mut etat, 0);
        assert!(etat.flottes[0].escale(260).is_some());
        // Celean n'est pas la planète de l'escale.
        assert_eq!(
            partir(
                d,
                donnees_de("celean"),
                &mut etat,
                0,
                "b1",
                "Cible",
                point,
                100
            ),
            Err(Refus::PasSurPlace)
        );
    }

    /// D1728 : tant que le bouclier dôme tient, les véhicules au sol de la colonie sont à l'abri derrière lui ; tombé, ils
    /// prennent les coups. Ce qui vole n'est jamais à l'abri.
    #[test]
    fn les_flottes_rentrees_ne_sont_jamais_touchees() {
        let ici = donnees_de("aliare");
        let partie = |vole: bool, pv: f64| {
            let mut base = cible();
            base.dome = vec!["gen_bouclier_2".to_string(); 2];
            base.bouclier = pv > 0.0;
            base.bouclier_pv = pv;
            let garde = garnison(ici, &base, 2, vole);
            base.flottes.push(garde);
            let mut assaut = raiders_de(6, 2, "tourelle_siege_1");
            for v in &mut assaut.vaisseaux {
                v.contenus
                    .get_mut("veh_combat")
                    .unwrap()
                    .insert("tourelle_percante_1".into(), 1.0);
            }
            jouer(ici, &assaut, 0, &base, 0.0, 7_000, &[], 0.0)
        };
        // À l'abri, ils tirent quand même.
        let c = partie(false, 1e6);
        assert!(c.salves[0]
            .iter()
            .any(|t| c.unites[t.de].camp == Camp::Defenseur && c.unites[t.de].genre == "tank"));
        // Bouclier levé, tombé ou absent, au sol ou en l'air : on ne les atteint jamais.
        for (vole, pv) in [
            (false, 1e6),
            (false, 5.0),
            (false, 0.0),
            (true, 1e6),
            (true, 0.0),
        ] {
            let c = partie(vole, pv);
            assert!(c
                .salves
                .iter()
                .flatten()
                .all(|t| c.unites[t.vers].camp == Camp::Assaillant
                    || c.unites[t.vers].genre != "tank"));
        }
    }

    /// D1847 : la flotte d'un autre colon en couverture est hors du bouclier : on l'atteint quand la garnison, elle, est à l'abri.
    #[test]
    fn les_renforts_sont_hors_du_bouclier() {
        let ici = donnees_de("aliare");
        let mut base = cible();
        base.dome = vec!["gen_bouclier_2".to_string(); 2];
        base.bouclier = true;
        base.bouclier_pv = 1e6;
        base.flottes.push(garnison(ici, &base, 2, false));
        let aide = garnison(ici, &base, 2, false);
        let mut assaut = raiders_de(6, 2, "tourelle_siege_1");
        for v in &mut assaut.vaisseaux {
            v.contenus
                .get_mut("veh_combat")
                .unwrap()
                .insert("tourelle_percante_1".into(), 1.0);
        }
        let renforts = [("Avant-poste d'Ilsa".to_string(), 0, &aide)];
        let c = jouer(ici, &assaut, 0, &base, 0.0, 7_000, &renforts, 0.0);
        let bat = c.unites.len() - 1;
        let recus = |i: usize| c.salves.iter().flatten().filter(|t| t.vers == i).count();
        assert_eq!(
            recus(bat - 4) + recus(bat - 3),
            0,
            "la garnison est à l'abri"
        );
        assert!(
            recus(bat - 2) + recus(bat - 1) > 0,
            "les renforts sont dehors"
        );
        assert!(recus(bat) > 0);
    }

    /// Des véhicules de la colonie, arrêtés chez elle : au sol, ou en l'air.
    fn garnison(ici: &Donnees, base: &EtatBase, n: usize, vole: bool) -> Flotte {
        let mut f = raiders_de(n, 2, "tourelle_siege_1");
        if vole {
            for v in &mut f.vaisseaux {
                for e in &ici.flottes.equipements {
                    match e.propulsion {
                        Some(crate::donnees::Domaine::Terre) => {
                            v.equipements.retain(|x| *x != e.id);
                            v.contenus.remove(&e.id);
                        }
                        Some(_) if !v.equipements.contains(&e.id) => {
                            v.equipements.push(e.id.clone());
                            v.contenus.insert(e.id.clone(), e.origine.clone());
                        }
                        _ => {}
                    }
                }
            }
        }
        f.saut = None;
        f.position = base.position(ici);
        f
    }

    /// D1728 : combien de véhicules de l'assaillant pour battre la colonie et sa garnison (elle est à terre, il en réchappe), une fois
    /// sur deux, selon le bouclier. `cargo test -p moteur --lib banc_du_siege -- --ignored --nocapture`
    #[test]
    #[ignore = "banc de mesure"]
    fn banc_du_siege() {
        let ici = donnees_de("aliare");
        let colonne = |modele: &str, n: usize| {
            let mut f = raiders_de(n, 2, "tourelle_siege_1");
            for v in &mut f.vaisseaux {
                let equipements = std::mem::take(&mut v.equipements);
                let contenus = std::mem::take(&mut v.contenus);
                *v = Vaisseau::d_usine(donnees(), modele);
                for e in equipements {
                    if !v.equipements.contains(&e) {
                        v.equipements.push(e.clone());
                    }
                    if let Some(c) = contenus.get(&e) {
                        v.contenus.insert(e, c.clone());
                    }
                }
            }
            f
        };
        for modele in ["buggy", "cuirasse"] {
            for (g, tours) in [(0, 4), (2, 0), (2, 4), (4, 4), (4, 6), (8, 6)] {
                let mut ligne = format!("{modele:>9} contre {g} véhicules, {tours} tourelles :");
                for pv in [0.0, 30.0, 60.0, 120.0] {
                    let mut base = cible();
                    base.ajouter("perimetre:munitions_percante", 5_000.0);
                    base.tourelles = vec!["tourelle_percante_1".to_string(); tours];
                    base.dome = vec!["gen_bouclier_2".to_string(); 2];
                    base.bouclier = pv > 0.0;
                    base.bouclier_pv = pv;
                    if g > 0 {
                        let garde = garnison(ici, &base, g, false);
                        base.flottes.push(garde);
                    }
                    let gagne = |n: usize| {
                        let assaut = colonne(modele, n);
                        (0..12)
                            .filter(|k| {
                                let c =
                                    jouer(ici, &assaut, 0, &base, 1e9, 1_000 + k * 7919, &[], 0.0);
                                let fin = c.sante.last().unwrap();
                                !c.flotte_detruite
                                    && c.unites.iter().zip(fin).all(|(u, &h)| {
                                        u.camp == Camp::Assaillant || u.genre == "bat" || h <= 0.0
                                    })
                                    && (g > 0 || c.raid.as_ref().unwrap().base_apres_pct <= 25.0)
                            })
                            .count()
                            >= 6
                    };
                    let mut n = 1;
                    while n < 64 && !gagne(n) {
                        n += 1 + n / 8;
                    }
                    ligne += &format!(" bouclier {pv:.0} -> {n:>2} |");
                }
                println!("{ligne}");
            }
        }
        // Un train de trois passages (D980) : ce que valent la colonie, son bouclier et sa garnison après chacun.
        for (g, tours, n) in [(2, 4, 14), (4, 4, 18), (4, 6, 22)] {
            let mut base = cible();
            base.ajouter("perimetre:munitions_percante", 50_000.0);
            base.tourelles = vec!["tourelle_percante_1".to_string(); tours];
            base.dome = vec!["gen_bouclier_2".to_string(); 2];
            base.bouclier = true;
            base.bouclier_pv = 60.0;
            let garde = garnison(ici, &base, g, false);
            base.flottes.push(garde);
            let mut ligne =
                format!("train de 3 x {n} buggys contre {g} véhicules, {tours} tourelles :");
            for k in 0..3 {
                let c = jouer(
                    ici,
                    &colonne("buggy", n),
                    0,
                    &base,
                    1e9,
                    1_000 + k * 7919,
                    &[],
                    0.0,
                );
                subir(ici, &mut base, &c);
                let abimes = base.flottes[0]
                    .vaisseaux
                    .iter()
                    .map(|v| v.degats_pct)
                    .sum::<f64>()
                    / g as f64;
                ligne += &format!(
                    " base {:.0} bouclier {:.0} garnison abîmée {abimes:.0} % |",
                    100.0 - base.degats_pct,
                    base.bouclier_pv
                );
            }
            println!("{ligne}");
        }
        // Les hordes, elles, se mettent à la mesure de la colonie (D896).
        for (g, tours) in [(0, 4), (2, 4), (4, 4)] {
            let mut ligne = format!("horde contre {g} véhicules, {tours} tourelles :");
            for pv in [0.0, 30.0, 60.0, 120.0] {
                let mut base = cible();
                base.ajouter("perimetre:munitions_percante", 5_000.0);
                base.tourelles = vec!["tourelle_percante_1".to_string(); tours];
                base.dome = vec!["gen_bouclier_2".to_string(); 2];
                base.bouclier = pv > 0.0;
                base.bouclier_pv = pv;
                if g > 0 {
                    let garde = garnison(ici, &base, g, false);
                    base.flottes.push(garde);
                }
                let nid = [
                    ("gru".to_string(), 8),
                    ("cra".to_string(), 4),
                    ("beh".to_string(), 1),
                ];
                let h = crate::hordes::a_sa_mesure(ici, &base, &nid, 5_000_000);
                let issue = crate::combat::jouer_horde(ici, &base, 0, &h, 5_000_000)
                    .defense
                    .unwrap();
                ligne += &format!(
                    " bouclier {pv:.0} -> {:>3} créatures, base -{:.1}, bouclier -{:.1} |",
                    h.iter().map(|x| x.1).sum::<usize>(),
                    issue.degats_pct,
                    issue.bouclier_pct
                );
            }
            println!("{ligne}");
        }
    }

    #[test]
    fn equilibre_des_raids() {
        let ici = donnees_de("aliare");
        // D841 : avec le vieux stock UV (magique : la base fortifiée n'en prend que 35 %), puis des obus.
        for arme in [crate::armes::VIEUX_STOCK, "tourelle_siege_1"] {
            println!("{arme} :");
            for (n, t, tours) in [
                (1, 1, 0),
                (2, 2, 0),
                (3, 2, 0),
                (2, 2, 2),
                (3, 2, 4),
                (5, 2, 4),
            ] {
                let mut base = cible();
                base.tourelles = vec!["tourelle_percante_1".to_string(); tours];
                let mut moy = 0.0;
                let mut detruites = 0;
                for k in 0..20 {
                    let c = jouer(
                        ici,
                        &raiders_de(n, t, arme),
                        0,
                        &base,
                        0.0,
                        1_000 + k * 7919,
                        &[],
                        0.0,
                    );
                    let i = c.raid.unwrap();
                    moy += i.base_avant_pct - i.base_apres_pct;
                    detruites += usize::from(c.flotte_detruite);
                }
                println!("{n} x {t} contre {tours} tourelles : base -{:.1} %, flottes perdues {detruites}/20", moy / 20.0);
            }
        }
    }

    #[test]
    fn la_prime_baisse_jusqu_a_rien() {
        let r = &donnees().flottes.combat.raid;
        let p = prime(r, 2_000.0);
        assert!((p - (r.prime_tx + 2.0 * r.prime_par_tonne_tx)).abs() < 1e-9);
        assert_eq!(prime_restante(r, p, 0, 0), p);
        assert!(prime_restante(r, p, 0, r.prime_duree_s / 2) < p);
        assert_eq!(prime_restante(r, p, 0, r.prime_duree_s), 0.0);
    }

    /// D1300 : sans radar, la colonie voit un pillard qui passe à moins de `vue_u` avec sa chance : toujours à 100 %,
    /// jamais à 0 %, et pas plus loin que sa vue.
    #[test]
    fn la_vue_de_la_colonie_voit_avec_une_chance() {
        let mut d = donnees().clone();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = TUTO_LIBRE;
        let ici = etat.position(&d);
        let ecart = d.production.perimetre.vue_u * 0.6;
        let raid = |dy: f64| RaidEnRoute {
            base: "b".into(),
            nom: "Autre".into(),
            point: [ici[0] + 1000.0, ici[1] + dy],
            depart: 0,
            arrivee: 1000,
            demi_tour: None,
            charge: false,
            pille: Default::default(),
            detour: Vec::new(),
            eclaireur: false,
        };
        let depuis = |dy: f64| [ici[0] - 1000.0, ici[1] + dy];
        assert_eq!(crate::dome::vue(&d, &etat).0, d.production.perimetre.vue_u);
        d.production.perimetre.vue_chance_pct = 100.0;
        assert!(
            vu_par_ma_colonie(&d, &etat, depuis(ecart), &raid(ecart), 1000),
            "à 100 %"
        );
        assert!(
            !vu_par_ma_colonie(&d, &etat, depuis(ecart * 3.0), &raid(ecart * 3.0), 1000),
            "hors de vue"
        );
        d.production.perimetre.vue_chance_pct = 0.0;
        assert!(
            !vu_par_ma_colonie(&d, &etat, depuis(ecart), &raid(ecart), 1000),
            "à 0 %"
        );
        assert_eq!(
            crate::bilan::calculer_avec(&d, &etat).vue_u,
            d.production.perimetre.vue_u
        );
    }

    /// D1189 (Q-K268) : le radar posé dans le Périmètre repère le pillard qui passe dans son rayon autour de la colonie ;
    /// sans radar, ou Périmètre éteint, rien. Il compte au bilan (rayon, MW).
    #[test]
    fn le_radar_du_perimetre_voit_le_pillard() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = TUTO_LIBRE;
        for b in etat.batiments.values_mut() {
            b.integrite = 100.0;
        }
        let ici = etat.position(d);
        // Le pillard passe à 150 u de la colonie, sans s'y arrêter.
        let depuis = [ici[0] - 1000.0, ici[1] + 150.0];
        let raid = RaidEnRoute {
            base: "b".into(),
            nom: "Autre".into(),
            point: [ici[0] + 1000.0, ici[1] + 150.0],
            depart: 0,
            arrivee: 1000,
            demi_tour: None,
            charge: false,
            pille: Default::default(),
            detour: Vec::new(),
            eclaireur: false,
        };
        assert!(
            !vu_par_ma_colonie(d, &etat, depuis, &raid, 1000),
            "sans radar"
        );
        let bilan_avant = crate::bilan::calculer_avec(d, &etat);
        assert_eq!(bilan_avant.radar_u, 0.0);
        etat.ajouter("radar_perimetre_1", 1.0);
        crate::actions::jouer(
            &mut etat,
            &crate::actions::Action::PoserRadar {
                objet: "radar_perimetre_1".into(),
            },
            0,
        )
        .unwrap();
        assert_eq!(etat.stock("radar_perimetre_1"), 0.0);
        assert!(
            !vu_par_ma_colonie(d, &etat, depuis, &raid, 300),
            "pas encore à portée"
        );
        assert!(
            vu_par_ma_colonie(d, &etat, depuis, &raid, 600),
            "il passe à 150 u"
        );
        let bilan = crate::bilan::calculer_avec(d, &etat);
        assert_eq!(bilan.radar_u, 2.0 * d.production.perimetre.vue_u);
        let commandement = |b: &crate::bilan::Bilan| {
            b.consommation_mw
                .get(&crate::types::IdBatiment::Commandement)
                .copied()
                .unwrap_or(0.0)
        };
        assert!((commandement(&bilan) - commandement(&bilan_avant) - 4.0).abs() < 1e-9);
        // Un meilleur radar prend sa place ; l'ancien retourne à l'Entrepôt.
        etat.ajouter("radar_perimetre_2", 1.0);
        crate::actions::jouer(
            &mut etat,
            &crate::actions::Action::PoserRadar {
                objet: "radar_perimetre_2".into(),
            },
            0,
        )
        .unwrap();
        assert_eq!(etat.stock("radar_perimetre_1"), 1.0);
        crate::actions::jouer(&mut etat, &crate::actions::Action::RetirerRadar, 0).unwrap();
        assert_eq!(
            (
                etat.radar_perimetre.as_deref(),
                etat.stock("radar_perimetre_2")
            ),
            (None, 1.0)
        );
    }

    /// D851 : une de mes flottes voit le pillard passer dans son rayon : arrêtée près de sa route, ou quand leurs
    /// trajets se croisent, même s'il va bien plus vite qu'elle ; loin, ou pas encore croisé, elle ne voit rien.
    #[test]
    fn mes_flottes_voient_le_pillard_qui_passe() {
        let d = donnees();
        let depuis = [1000.0, 1000.0];
        let raid = RaidEnRoute {
            base: "b".into(),
            nom: "Cible".into(),
            point: [3000.0, 1000.0],
            depart: 0,
            arrivee: 1000,
            demi_tour: None,
            charge: false,
            pille: Default::default(),
            detour: Vec::new(),
            eclaireur: false,
        };
        let buggy = |position| {
            let mut f = Flotte::vide(position);
            f.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
            f
        };
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = TUTO_LIBRE;
        // Loin de sa route : rien.
        etat.flottes = vec![buggy([2000.0, 1300.0])];
        assert_eq!(vu_par_mes_flottes(d, &etat, depuis, &raid, 1000), None);
        // Arrêtée à 4,5 km de sa route : vue quand il passe, pas avant.
        etat.flottes.push(buggy([2000.0, 1045.0]));
        assert_eq!(vu_par_mes_flottes(d, &etat, depuis, &raid, 400), None);
        assert_eq!(vu_par_mes_flottes(d, &etat, depuis, &raid, 520), Some(1));
        // Les trajets se croisent : la flotte roule en sens inverse, à 1 km de sa route ; il va 2 u/s.
        let mut croise = buggy([2600.0, 990.0]);
        croise.trajet = Some(crate::flottes::Trajet {
            points: vec![[2600.0, 990.0, 0.0], [2000.0, 990.0, 600.0]],
            depart: 0,
            arrivee: 1200,
            barrage: None,
            attaque: None,
            front: None,
            vers: Vec::new(),
            equipe: Vec::new(),
            elan: None,
            elans: Vec::new(),
            marche_u: 0.0,
            dangers: Vec::new(),
            carburant: None,
            maree: None,
        });
        etat.flottes = vec![buggy([2000.0, 1300.0]), croise];
        // Ils se croisent vers t = 640 s (pillard à 2280, flotte à 2280).
        assert_eq!(vu_par_mes_flottes(d, &etat, depuis, &raid, 600), None);
        assert_eq!(vu_par_mes_flottes(d, &etat, depuis, &raid, 700), Some(1));
        // Vu une fois, il reste suivi.
        assert_eq!(vu_par_mes_flottes(d, &etat, depuis, &raid, 999), Some(1));
        // Un radar de bord double le rayon (D851) : à 9 km de sa route, vu seulement avec lui.
        let mut loin = buggy([2000.0, 1090.0]);
        etat.flottes = vec![loin.clone()];
        assert_eq!(vu_par_mes_flottes(d, &etat, depuis, &raid, 999), None);
        let v = &mut loin.vaisseaux[0];
        v.equipements.push(crate::flottes::RADAR.into());
        v.contenus.insert(
            crate::flottes::RADAR.into(),
            [(crate::flottes::OBJET_RADAR.to_string(), 1.0)].into(),
        );
        etat.flottes = vec![loin];
        assert_eq!(vu_par_mes_flottes(d, &etat, depuis, &raid, 999), Some(0));
    }

    /// D2084 : ce que valent les véhicules, avec une tourelle Gen I, et ce que le raid donne dans les tranchées, à côté de
    /// l'ancien combat. Banc de mesure.
    #[test]
    #[ignore]
    fn banc_du_raid_dans_les_tranchees() {
        let d = donnees();
        let arme = |modele: &str, g: u8| {
            let mut v = Vaisseau::d_usine(d, modele);
            if v.est_unite(d) {
                v.equipements.push("uni_armement".into());
                v.contenus.insert(
                    "uni_armement".into(),
                    [(format!("arme_normale_{g}"), 1.0)].into(),
                );
            } else {
                v.equipements.push("veh_combat".into());
                v.equipements.push("veh_structure".into());
                for f in ["percante", "siege", "normale", "magique"] {
                    let t = format!("tourelle_{f}_{g}");
                    if v.porte(d, &t) {
                        v.contenus.insert("veh_combat".into(), [(t, 1.0)].into());
                        break;
                    }
                }
            }
            v
        };
        for m in [
            "predaciens",
            "buggy",
            "maraudeur",
            "destroyer",
            "cuirasse",
            "chasseur",
            "bombardier",
            "furtif",
        ] {
            for g in [1, 2] {
                let mut stock: BTreeMap<String, f64> =
                    ["normale", "percante", "siege", "magique", "heros"]
                        .iter()
                        .map(|f| (format!("munitions_{f}"), 999.0))
                        .collect();
                let p = combat::profil_vehicule(d, &arme(m, g), &mut stock);
                let (s, f) = crate::tranchees::raid::valeur(&p);
                println!(
                    "VALEUR {m} gen {g} : solide {s:.2}, frappe {f:.2}, vole {}",
                    p.vole
                );
            }
        }
        let seul: Option<String> = std::env::var("BANC").ok();
        let depart = std::time::Instant::now();
        for (niveau, tuiles, pieges) in [
            (1u32, 0usize, 0usize),
            (5, 6, 4),
            (10, 20, 12),
            (20, 40, 25),
            (40, 80, 50),
        ] {
            let mut cible =
                crate::tranchees::assaut::essais::base(niveau, if niveau < 10 { 1 } else { 2 });
            crate::tranchees::assaut::essais::amenager(&mut cible.tranchees, 7, tuiles, pieges, 1);
            cible.ajouter("minerai_brut", 4_000.0);
            let p = Profil::structure(d, crate::structures::COLONIE, cible.niveau_base());
            println!(
                "== bâtiments {niveau} (base {}), {} tourelles, colonie solide {:.2}",
                cible.niveau_base(),
                cible.tourelles.len(),
                crate::tranchees::raid::valeur(&p).0
            );
            for m in [
                "predaciens",
                "buggy",
                "maraudeur",
                "destroyer",
                "cuirasse",
                "chasseur",
                "bombardier",
            ] {
                if seul.as_ref().is_some_and(|s| s != m) {
                    continue;
                }
                let mut ligne = format!("{m:>11}");
                for n in [2usize, 4, 8, 16] {
                    let mut f = Flotte::vide([0.0, 0.0]);
                    f.vaisseaux = vec![arme(m, 1); n];
                    for g in ["normale", "percante", "siege", "magique", "heros"] {
                        f.soute.insert(format!("munitions_{g}"), 5_000.0);
                    }
                    let mut dit = |ouvertes: bool| {
                        cible.tranchees.ouvertes = ouvertes;
                        let (mut base, mut reste) = (0.0, 0.0);
                        for k in 0..3 {
                            let c = jouer(d, &f, 0, &cible, 1000.0, 1_000_000 + k * 7919, &[], 0.0);
                            base += c.raid.as_ref().unwrap().base_apres_pct / 3.0;
                            let fin = c.sante.last().unwrap();
                            reste += c
                                .unites
                                .iter()
                                .zip(fin)
                                .filter(|q| q.0.camp == Camp::Assaillant)
                                .map(|q| q.1)
                                .sum::<f64>()
                                / n as f64
                                / 3.0
                                * 100.0;
                        }
                        format!("{base:3.0}/{reste:3.0}")
                    };
                    let (a, b) = (dit(false), dit(true));
                    ligne += &format!(" | {n:>2} : {a} → {b}");
                }
                println!("{ligne}");
            }
        }
        println!("{:?}", depart.elapsed());
    }

    /// Des raids et ce que le serveur en dit, pour vérifier que l'écran trouve pareil (outils/vrai.mjs de la maquette).
    #[test]
    #[ignore]
    fn exemples_de_raids_pour_l_ecran() {
        let d = donnees();
        let flottes = [
            vec!["buggy", "buggy", "predaciens", "maraudeur"],
            vec![
                "destroyer",
                "destroyer",
                "cuirasse",
                "chasseur",
                "bombardier",
            ],
            vec!["chasseur", "furtif", "bombardier"],
            vec![
                "buggy",
                "maraudeur",
                "destroyer",
                "predaciens",
                "buggy",
                "destroyer",
                "cuirasse",
                "chasseur",
            ],
        ];
        for (k, niveau) in [1u32, 4, 8, 14, 25, 40, 3, 6].into_iter().enumerate() {
            let mut e = crate::tranchees::assaut::essais::base(niveau, 1 + (k % 2) as u8);
            crate::tranchees::assaut::essais::amenager(
                &mut e.tranchees,
                k as i64 + 3,
                4 + k * 6,
                3 + k * 4,
                1 + (k % 3) as u8,
            );
            if k % 2 == 1 {
                e.dome = vec!["gen_bouclier_1".into(); 2];
                e.bouclier = true;
                e.bouclier_pv = crate::dome::pv_max(d, &e);
            }
            let chez_lui = e.position(d);
            let arme = |m: &str| {
                let mut v = Vaisseau::d_usine(d, m);
                if v.est_unite(d) {
                    v.equipements.push("uni_armement".into());
                    v.contenus.insert(
                        "uni_armement".into(),
                        [("arme_normale_1".to_string(), 1.0)].into(),
                    );
                } else {
                    v.equipements.push("veh_combat".into());
                    for t in [
                        "tourelle_percante_1",
                        "tourelle_siege_1",
                        "tourelle_normale_1",
                    ] {
                        if v.porte(d, t) {
                            v.contenus
                                .insert("veh_combat".into(), [(t.to_string(), 1.0)].into());
                            break;
                        }
                    }
                }
                v
            };
            let pleine = |l: &[&str], p| {
                let mut f = Flotte::vide(p);
                f.vaisseaux = l.iter().map(|m| arme(m)).collect();
                for g in ["normale", "percante", "siege", "magique", "heros"] {
                    f.soute.insert(format!("munitions_{g}"), 5_000.0);
                }
                f
            };
            if k > 2 {
                let mut f = pleine(&["buggy", "destroyer", "chasseur", "predaciens"], chez_lui);
                f.vaisseaux[0].poste = Some("anneau".into());
                f.vaisseaux[1].poste = Some("v2".into());
                e.flottes = vec![f];
            }
            let aide = pleine(&["maraudeur", "bombardier"], chez_lui);
            let renforts = if k > 4 {
                vec![("b".to_string(), 0, &aide)]
            } else {
                Vec::new()
            };
            let c = jouer(
                d,
                &pleine(&flottes[k % 4], [0.0, 0.0]),
                0,
                &e,
                1000.0,
                1_000_000 + k as i64 * 50_021,
                &renforts,
                0.0,
            );
            let s = c.tranchees.as_ref().unwrap();
            let i = crate::tranchees::assaut::jouer(s, None);
            let ecran = crate::tranchees::assaut::ecran(d, &e).unwrap();
            println!(
                "EXEMPLE {}",
                serde_json::to_string(&(ecran, s, (i.tenue, i.part, i.degats, i.bouclier)))
                    .unwrap()
            );
        }
    }
}
