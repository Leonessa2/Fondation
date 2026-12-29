//! Les hordes de l'Essaim en marche (D896, demande de Preda du 11/12) : chaque couvée produit ses unités (sa
//! Couveuse, D892) ; quand elle en a assez, une horde part, aérienne (seulement ses unités volantes, tout droit) ou
//! terrestre (ses unités au sol, par les chemins de la carte du moment : saison, marée, barrages, D893). Toute la
//! planète la voit marcher vers sa cible sur la carte.
//!
//! Les cibles :
//! - les bastions **actifs** ne sont que ceux proches du grand nid (`rayon_nid_u`) ; les autres attendent en réserve.
//!   Un bastion actif en service **attire** les attaques des couvées dans son rayon (`rayon_attraction_u`) ;
//! - une couvée **isolée** (dans le rayon d'aucun bastion actif) attaque les colons de ses environs (`portee_u`),
//!   avec une horde à leur mesure (la plus grande que leur défense tient, `ratio_defense`). Un colon
//!   dans le rayon d'un bastion actif est protégé : le bastion attire la horde.
//!
//! - D938 (Preda, Q-K130 : « priorité aux bastions, puis aux joueurs, et très rarement aux Superviseurs ») : une
//!   couvée qui viserait une base frappe parfois (`superviseur_pct`) le Superviseur le plus proche à sa portée ; une
//!   couvée attirée par un bastion pond ses hordes `cadence_bastion` fois plus vite (« une pression forte et
//!   intense : ils doivent être en difficulté et décliner lentement, sur plusieurs jours, pour mobiliser les joueurs »).
//!
//! Le serveur lance les hordes et les tient pour toute la planète ; une horde vers une base devient la vague de
//! cette base (D607), que son moteur joue à l'arrivée. Une horde vers un bastion l'abîme à l'arrivée.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::{Donnees, Point};
use crate::front::{EtatBastion, GenreBastion};
use crate::trajets::{self, Chemin};

fn un() -> f64 {
    1.0
}

/// Les règles des hordes (bloc `[hordes]` de `donnees/front.toml`). PROVISOIRE (Q-K130).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesHordes {
    /// Un bastion actif ou du grand nid n'est en service qu'à moins de cette distance du grand nid.
    pub rayon_nid_u: f64,
    /// Un bastion actif en service attire les attaques des couvées à moins de cette distance.
    pub rayon_attraction_u: f64,
    /// Une couvée isolée attaque les bases des colons à moins de cette distance.
    pub portee_u: f64,
    /// Les vitesses des hordes, en unités par heure réelle (sur le coût des cases pour une horde au sol).
    pub vitesse_sol_u_h: f64,
    pub vitesse_air_u_h: f64,
    /// La part des hordes qui partent par les airs (quand la couvée a des unités volantes), en %.
    pub part_aerienne_pct: f64,
    /// Contre une base : la horde, en part de la plus grande que sa défense tient (combat rejoué).
    pub ratio_defense: f64,
    /// D1368 : la base attaquée au moins toutes les tant d'heures réelles : l'écart est tiré entre ces deux bornes, donc jamais
    /// à la même heure ; et jamais deux hordes à moins de `ecart_min_h`.
    pub attaque_h: [f64; 2],
    pub ecart_min_h: f64,
    /// Une défense « tient » une horde quand elle la repousse et que celle-ci n'ôte pas plus de ces points de dégâts à la base.
    pub degats_geres_pct: f64,
    /// D2047 : la part (en %) de la taille d'une horde qui suit le niveau de la base, pas sa défense ; et la force de la horde
    /// qu'attend une base bien défendue, selon son niveau : des couples (niveau, force), en ligne droite entre deux.
    pub part_niveau_pct: f64,
    pub force_niveau: Vec<[f64; 2]>,
    /// La puissance la plus petite d'une horde contre une base (une base sans tourelle reçoit quand même quelque chose).
    pub force_min: f64,
    /// D1113 : contre un bastion, une horde est un vrai combat ; elle lui ôte au plus ces points d'état.
    pub degats_bastion_pct: f64,
    /// D1113 : une horde lancée contre un bastion a ce nombre de fois les unités de son Essaimoir (la couvée y jette
    /// ses masses : un bastion est bien plus solide qu'une colonie).
    pub echelle_bastion: f64,
    /// D938 : une couvée attirée par un bastion pond ses hordes ce nombre de fois plus vite.
    pub cadence_bastion: f64,
    /// D1179 : attirée par le front principal de l'Esprit (ordre E1), elle pond encore ce nombre de fois plus vite.
    #[serde(default = "un")]
    pub cadence_front: f64,
    /// D938 : la chance (en %) qu'une horde qui viserait une base frappe plutôt le Superviseur le plus proche.
    pub superviseur_pct: f64,
    /// D938, D1113 : contre un Superviseur, un vrai combat ; une horde lui ôte au plus ces points d'état.
    pub degats_superviseur_pct: f64,
    /// D991 : le Ver de l'Essaim. Une couvée de ce niveau au moins fait sortir ses hordes au sol par un ver, sur un
    /// point de base (un emplacement) à moins de `ver_rayon_u` d'elle, le plus proche de sa cible ; jamais à moins de
    /// `ver_ecart_u` de la cible.
    pub ver_niveau: usize,
    /// D994 (Preda : « jamais seul ») : faux, aucune couvée ne s'en sert d'elle-même ; seuls l'équipe d'animation
    /// ou un joueur Essaim (à venir) le feront.
    pub ver_auto: bool,
    pub ver_rayon_u: f64,
    pub ver_ecart_u: f64,
    /// D1300 : le rayon que couvre une horde dépend de ses unités : chacune prend cette place au sol (u²) selon sa
    /// classe ; jamais moins de `rayon_min_u`.
    #[serde(default)]
    pub rayon_min_u: f64,
    #[serde(default)]
    pub emprise_u2: std::collections::BTreeMap<crate::armes::ClasseEssaim, f64>,
    /// D1420 : une horde au sol qui passe à moins de cette distance d'une flotte au sol l'attaque peut-être…
    pub contact_u: f64,
    /// … avec cette chance (en %), tirée une fois par horde et par flotte.
    pub attaque_pct: f64,
    /// D1426 : la biomasse (kg) que laisse une unité tuée, selon sa classe.
    pub biomasse_kg: std::collections::BTreeMap<crate::armes::ClasseEssaim, f64>,
}

/// La classe d'une unité de l'Essaim.
pub fn classe(d: &Donnees, genre: &str) -> Option<crate::armes::ClasseEssaim> {
    d.flottes
        .combat
        .essaim
        .iter()
        .find(|g| g.genre == genre)
        .map(|g| g.classe)
}

/// D1300 (Preda, 18/12 : « le rayon de la horde doit dépendre de sa composition ») : le rayon (u) du disque que
/// couvre une horde : la place au sol de toutes ses unités (selon leur classe), jamais moins que le minimum.
pub fn rayon_u(d: &Donnees, unites: &[(String, usize)]) -> f64 {
    let r = &d.front.hordes;
    let surface: f64 = unites
        .iter()
        .map(|(genre, n)| {
            let classe = d
                .flottes
                .combat
                .essaim
                .iter()
                .find(|g| g.genre == *genre)
                .map(|g| g.classe);
            classe
                .and_then(|c| r.emprise_u2.get(&c))
                .copied()
                .unwrap_or(0.0)
                * *n as f64
        })
        .sum();
    (surface / std::f64::consts::PI).sqrt().max(r.rayon_min_u)
}

/// D991 (Preda, 14/12 : « Superviseur = Ver de Nydus : permet au zerg de faire sortir sur un des points de base un
/// ver dans le rayon de sa couvée ; le ver permet de faire sortir les hordes de la couvée depuis l'emplacement du
/// ver ») : où sort le Ver d'une couvée de ce niveau, en `lieu`, pour une horde au sol vers `cible`. Rien si la couvée
/// est trop jeune, ou si aucun point de base à sa portée n'est plus près de la cible qu'elle, sur une terre d'où la
/// horde peut l'atteindre (`terrain`).
pub fn sortie_ver(
    d: &Donnees,
    lieu: Point,
    cible: Point,
    niveau: usize,
    terrain: crate::marees::Terrain,
) -> Option<Point> {
    let r = regles(d);
    if niveau < r.ver_niveau {
        return None;
    }
    let depuis_couvee = trajets::distance(lieu, cible);
    d.carte
        .emplacements
        .iter()
        .map(|e| e.point)
        .filter(|&p| trajets::distance(p, lieu) <= r.ver_rayon_u)
        .map(|p| (p, trajets::distance(p, cible)))
        .filter(|&(_, e)| e >= r.ver_ecart_u && e < depuis_couvee)
        .filter(|&(p, _)| trajets::atteignable(p, cible, terrain))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(p, _)| p)
}

/// Une horde en marche, telle que toute la planète la voit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Horde {
    #[ts(type = "number")]
    pub id: i64,
    /// La couvée d'où elle part (rang des ruches de la carte, ou couvée née d'un nid).
    pub ruche: usize,
    pub aerienne: bool,
    /// Ses unités : genre de l'Essaim et nombre.
    pub unites: Vec<(String, usize)>,
    /// Le bastion visé (rang à partir de 0).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub bastion: Option<usize>,
    /// D938 : le Superviseur visé (rang à partir de 0).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub superviseur: Option<usize>,
    /// D1157, D1554 : l'infrastructure visée (son identifiant).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub infra: Option<String>,
    /// D1322, D1420 : un essaimage : le site de la couvée qu'elle va refonder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub essaimage: Option<usize>,
    /// La base visée : son nom.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub base: Option<String>,
    /// Vrai si elle vient sur la base du colon qui la voit.
    #[serde(default)]
    pub vers_moi: bool,
    /// D1120 : coupée de toute cible, elle rentre à sa couvée.
    #[serde(default)]
    pub retour: bool,
    /// D2032 : un petit groupe qui rôde : il ne vise rien, il cherche des flottes au sol, puis rentre à sa couvée.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<bool>", optional)]
    pub maraude: bool,
    /// D2032 : la mission d'extermination lancée contre lui.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub mission: Option<crate::maraudes::MissionGroupe>,
    #[ts(type = "number")]
    pub depart: i64,
    #[ts(type = "number")]
    pub arrivee: i64,
    /// Son chemin : [x, y, coût parcouru depuis le départ].
    #[ts(type = "Array<[number, number, number]>")]
    pub chemin: Chemin,
}

impl Horde {
    /// Où elle est à cet instant (au départ avant, à l'arrivée après).
    pub fn ou(&self, instant: i64) -> Point {
        let total = trajets::longueur(&self.chemin);
        let duree = (self.arrivee - self.depart).max(1) as f64;
        let part = ((instant - self.depart) as f64 / duree).clamp(0.0, 1.0);
        trajets::point_a(&self.chemin, total * part)
    }
}

pub(crate) fn regles(d: &Donnees) -> &ReglesHordes {
    &d.front.hordes
}

/// D896 : un bastion actif ou du grand nid n'est en service que proche du grand nid ; les autres sont en réserve.
pub fn proche_du_nid(d: &Donnees, rang: usize) -> bool {
    d.carte.bastions.get(rang).is_some_and(|f| {
        f.genre != GenreBastion::Repli
            && trajets::distance(f.point, d.carte.nid) <= regles(d).rayon_nid_u
    })
}

/// Le bastion en service (et debout) qui attire les attaques sur ce point : le plus proche dans son rayon.
pub fn bastion_attire(
    d: &Donnees,
    bastions: &std::collections::BTreeMap<usize, EtatBastion>,
    point: Point,
) -> Option<usize> {
    let r = regles(d);
    d.carte
        .bastions
        .iter()
        .enumerate()
        .filter(|(rang, _)| {
            crate::front::en_service(d, bastions, *rang)
                && bastions.get(rang).is_some_and(|b| b.tombe_le.is_none())
        })
        .map(|(rang, f)| (rang, trajets::distance(f.point, point)))
        .filter(|(_, e)| *e <= r.rayon_attraction_u)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(rang, _)| rang)
}

/// D901 : une couvée est active quand elle a de quoi attaquer : un bastion en service qui l'attire, ou la base d'un
/// colon (`bases`, hors prise en main) à sa portée et pas protégée par un bastion. Inactive, sa Couveuse est en pause.
pub fn active(
    d: &Donnees,
    bastions: &std::collections::BTreeMap<usize, EtatBastion>,
    lieu: Point,
    bases: &[Point],
) -> bool {
    let r = regles(d);
    bastion_attire(d, bastions, lieu).is_some()
        || bases.iter().any(|&p| {
            trajets::distance(p, lieu) <= r.portee_u && bastion_attire(d, bastions, p).is_none()
        })
}

/// Le niveau d'une couvée née à `nee_le` (D654) : D1152, la somme de ceux de ses bâtiments, qui grandissent à tour de rôle.
pub fn niveau(d: &Donnees, nee_le: i64, instant: i64) -> usize {
    crate::couvees::niveau_age(d, instant - nee_le)
}

fn vole(d: &Donnees, genre: &str) -> bool {
    d.flottes
        .combat
        .essaim
        .iter()
        .any(|g| g.genre == genre && g.vole)
}

/// Les unités d'une horde de ce niveau, aérienne (ses unités volantes) ou terrestre (ses unités au sol) : le mélange
/// de la couvée à ce niveau, porté au nombre que tient son Essaimoir (D902). Vide si la couvée n'a pas d'unités de
/// cette sorte à ce niveau.
pub fn unites(d: &Donnees, niveau: usize, aerienne: bool) -> Vec<(String, usize)> {
    a_la_capacite(d, niveau, Some(aerienne))
}

/// Le mélange de la couvée à ce niveau (seulement ses unités volantes ou au sol, ou toutes), porté au nombre que tient
/// son Essaimoir.
fn a_la_capacite(d: &Donnees, niveau: usize, aerienne: Option<bool>) -> Vec<(String, usize)> {
    let melange: Vec<(String, usize)> = crate::combat::horde_vague(d, niveau)
        .into_iter()
        .filter(|(g, _)| aerienne.is_none_or(|a| vole(d, g) == a))
        .collect();
    let total: usize = melange.iter().map(|(_, n)| n).sum();
    let voulu = crate::couvees::capacite(d, niveau);
    if total == 0 || voulu == 0 {
        return Vec::new();
    }
    // Chaque genre à sa part, arrondie vers le bas ; le reste aux plus grosses parts perdues.
    let k = voulu as f64 / total as f64;
    let mut parts: Vec<(String, usize, f64)> = melange
        .into_iter()
        .map(|(g, n)| {
            let x = n as f64 * k;
            (g, x.floor() as usize, x - x.floor())
        })
        .collect();
    let mut reste = voulu.saturating_sub(parts.iter().map(|p| p.1).sum());
    let mut ordre: Vec<usize> = (0..parts.len()).collect();
    ordre.sort_by(|&a, &b| parts[b].2.total_cmp(&parts[a].2));
    for i in ordre.into_iter().cycle().take(parts.len() * 2) {
        if reste == 0 {
            break;
        }
        parts[i].1 += 1;
        reste -= 1;
    }
    parts
        .into_iter()
        .filter(|p| p.1 > 0)
        .map(|(g, n, _)| (g, n))
        .collect()
}

/// D940 (Preda, Q-K129 : « elle n'envoie que les aériennes ; les terrestres restent en stock jusqu'à ce qu'un
/// chemin existe ») : sans chemin au sol vers sa cible, la couvée n'envoie que les unités volantes de sa horde
/// complète (le mélange de ses deux sortes) ; renvoie ces unités et la part de la horde qui reste en stock (ses
/// unités au sol, de 0 à 1). Aucune unité si elle n'en a pas qui volent.
pub fn sans_chemin(d: &Donnees, niveau: usize) -> (Vec<(String, usize)>, f64) {
    let tout = a_la_capacite(d, niveau, None);
    let total: usize = tout.iter().map(|(_, n)| n).sum();
    let (air, sol): (Vec<_>, Vec<_>) = tout.into_iter().partition(|(g, _)| vole(d, g));
    let au_sol: usize = sol.iter().map(|(_, n)| n).sum();
    let reste = if total > 0 {
        au_sol as f64 / total as f64
    } else {
        0.0
    };
    (air, reste)
}

/// La horde part-elle par les airs ? Tirée au sort (`part_aerienne_pct`), seulement si la couvée a des unités volantes.
pub fn aerienne(d: &Donnees, ruche: usize, instant: i64, niveau: usize) -> bool {
    aerienne_pct(d, ruche, instant, niveau, regles(d).part_aerienne_pct)
}

/// D1179 : la même, avec la part aérienne que l'Esprit a ordonnée (`ordres::part_aerienne_pct`).
pub fn aerienne_pct(d: &Donnees, ruche: usize, instant: i64, niveau: usize, part_pct: f64) -> bool {
    !unites(d, niveau, true).is_empty()
        && (unites(d, niveau, false).is_empty()
            || crate::flottes::tirage(instant, "horde", ruche) < part_pct)
}

/// D938 : une horde qui viserait une base frappe plutôt un Superviseur (très rarement, `superviseur_pct`).
pub fn vise_superviseur(d: &Donnees, ruche: usize, instant: i64) -> bool {
    vise_superviseur_pct(ruche, instant, regles(d).superviseur_pct)
}

/// D1179 : la même, avec la chance que l'Esprit a ordonnée (`ordres::superviseur_pct`).
pub fn vise_superviseur_pct(ruche: usize, instant: i64, pct: f64) -> bool {
    crate::flottes::tirage(instant, "horde_superviseur", ruche) < pct
}

/// D938 : le Superviseur le plus proche d'une couvée, à sa portée (`portee_u`).
pub fn superviseur_a_portee(d: &Donnees, lieu: Point) -> Option<usize> {
    d.carte
        .superviseurs
        .iter()
        .enumerate()
        .map(|(k, &p)| (k, trajets::distance(p, lieu)))
        .filter(|(_, e)| *e <= regles(d).portee_u)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(k, _)| k)
}

/// D1166 (D1164 : « causé par les zergs ») : l'infrastructure la plus proche d'une couvée, à sa portée, et sa distance.
pub fn infrastructure_a_portee(d: &Donnees, lieu: Point) -> Option<(String, Point, f64)> {
    crate::infrastructures::attaquables(d)
        .filter_map(|m| {
            let p = crate::infrastructures::point_mine(d, m)?;
            Some((m.id.clone(), p, trajets::distance(p, lieu)))
        })
        .filter(|(_, _, e)| *e <= regles(d).portee_u)
        .min_by(|a, b| a.2.total_cmp(&b.2))
}

/// D938, D1113 : les points d'état qu'une horde ôte à un Superviseur à son arrivée : un vrai combat contre lui (`cible`,
/// à son niveau, ses tourelles), `degats_superviseur_pct` au plus (il répare ensuite, comme après une attaque).
pub fn degats_superviseur(
    d: &Donnees,
    unites: &[(String, usize)],
    cible: &crate::superviseurs::CibleInfra,
    instant: i64,
) -> f64 {
    crate::combat::horde_contre_structure(
        d,
        unites,
        cible,
        true,
        instant,
        regles(d).degats_superviseur_pct,
    )
    .0
}

/// D1113 : une horde lancée contre un bastion : `echelle_bastion` fois les unités de son Essaimoir.
pub fn contre_bastion(d: &Donnees, unites: &[(String, usize)]) -> Vec<(String, usize)> {
    let k = regles(d).echelle_bastion.max(1.0);
    unites
        .iter()
        .map(|(g, n)| (g.clone(), (*n as f64 * k).round() as usize))
        .collect()
}

/// D1368 : la horde a de quoi frapper la base : des unités qui ne visent que ce qui vole passeraient au-dessus sans rien
/// faire.
pub fn frappe_au_sol(d: &Donnees, unites: &[(String, usize)]) -> bool {
    unites.iter().any(|(genre, _)| {
        crate::combat::profil_essaim(d, genre)
            .armes
            .iter()
            .any(|a| a.vise(false))
    })
}

/// D1368 : quand la prochaine horde doit arriver au plus tard sur cette base, la dernière étant arrivée à `derniere`.
pub fn attaque_voulue(d: &Donnees, derniere: i64, base: &str) -> i64 {
    let [court, long] = regles(d).attaque_h;
    let part = crate::flottes::tirage(derniere, base, 1368) / 100.0;
    derniere + ((court + (long - court).max(0.0) * part) * 3600.0) as i64
}

/// La force d'une horde : la somme de la puissance de ses unités.
pub fn force(d: &Donnees, unites: &[(String, usize)]) -> f64 {
    unites
        .iter()
        .map(|(g, n)| {
            let p = d
                .flottes
                .combat
                .essaim
                .iter()
                .find(|e| &e.genre == g)
                .map_or(0.0, |e| e.puissance);
            p * *n as f64
        })
        .sum()
}

pub(crate) fn echelle(unites: &[(String, usize)], k: f64) -> Vec<(String, usize)> {
    unites
        .iter()
        .map(|(g, n)| (g.clone(), (*n as f64 * k).round() as usize))
        .filter(|(_, n)| *n > 0)
        .collect()
}

/// D896 : une horde contre une base, à sa mesure, pour qu'elle reste à peu près gérable. On rejoue le combat contre
/// la base telle qu'elle est (ses tourelles, ses gardes, son bouclier) : la plus grande horde (les nombres de la
/// couvée mis à l'échelle) que sa défense tient (elle n'ôte pas plus de `degats_geres_pct` à la base), × `ratio_defense` ;
/// au moins `force_min` de puissance, et au moins une unité.
/// D2047 : pour moitié seulement ; l'autre moitié suit le niveau de la base. Avant, une grande base sans tourelle ne recevait
/// presque rien (0,3 % par horde) et une base armée bien plus : se défendre faisait venir les coups.
pub fn a_sa_mesure(
    d: &Donnees,
    etat: &crate::etat::EtatBase,
    ruche: usize,
    unites: &[(String, usize)],
    instant: i64,
) -> Vec<(String, usize)> {
    let r = regles(d);
    let mut k = r.ratio_defense
        * la_plus_grande(unites, |horde| {
            crate::combat::jouer_horde(d, etat, ruche, horde, instant)
                .defense
                .is_some_and(|x| x.nette && x.degats_pct <= r.degats_geres_pct)
        });
    let f = force(d, unites);
    if f > 0.0 {
        let part = r.part_niveau_pct / 100.0;
        k = k * (1.0 - part) + part * force_du_niveau(r, etat.niveau_base()) / f;
        k = k.max(r.force_min / f);
    }
    // D1368 : plus petite contre un nouveau joueur, dans les deux semaines qui suivent sa première horde (plancher compris).
    a_l_echelle(d, unites, k * crate::carnet::part_horde(d, etat, instant))
}

/// D2047 : la force de la horde qu'attend une base bien défendue de ce niveau.
fn force_du_niveau(r: &ReglesHordes, niveau: u32) -> f64 {
    let n = f64::from(niveau);
    let table = &r.force_niveau;
    let Some(i) = table.iter().position(|p| p[0] >= n) else {
        return table.last().map_or(0.0, |p| p[1]);
    };
    let [haut, force] = table[i];
    match i.checked_sub(1).map(|j| table[j]) {
        Some([bas, avant]) => avant + (force - avant) * (n - bas) / (haut - bas).max(1e-9),
        None => force,
    }
}

/// La plus grande échelle de ces unités (de 1/64 à 64) que `tenue` accepte encore, cherchée en doublant puis par moitiés.
pub(crate) fn la_plus_grande(
    unites: &[(String, usize)],
    tenue: impl Fn(&[(String, usize)]) -> bool,
) -> f64 {
    let repousse = |k: f64| {
        let horde = echelle(unites, k);
        horde.is_empty() || tenue(&horde)
    };
    let (mut bas, mut haut) = (0.0_f64, 1.0 / 64.0);
    while haut < 64.0 && repousse(haut) {
        bas = haut;
        haut *= 2.0;
    }
    for _ in 0..6 {
        let milieu = (bas + haut) / 2.0;
        if repousse(milieu) {
            bas = milieu;
        } else {
            haut = milieu;
        }
    }
    bas
}

/// La horde à cette échelle : au moins une unité, et de quoi frapper sa cible.
pub(crate) fn a_l_echelle(d: &Donnees, unites: &[(String, usize)], k: f64) -> Vec<(String, usize)> {
    if unites.is_empty() {
        return Vec::new();
    }
    let mut mises = echelle(unites, k);
    if mises.is_empty() {
        mises.push((unites[0].0.clone(), 1));
    }
    // D1545 : une horde peut toujours frapper sa cible. Réduite, une horde aérienne n'avait parfois plus que des nuées, qui
    // passent au-dessus de la base (D842) : aucun tir, un replay vide, et la prime d'une mission pour rien. L'une d'elles
    // laisse sa place à la plus faible des unités du nid qui touche le sol.
    if !frappe_au_sol(d, &mises) {
        if let Some(g) = plus_faible_frappeur(d, unites) {
            mises[0].1 -= 1;
            mises.retain(|(_, n)| *n > 0);
            mises.push((g.clone(), 1));
        }
    }
    mises
}

/// La plus faible des unités de ce mélange qui peut frapper une base (D842 : les nuées passent au-dessus).
pub(crate) fn plus_faible_frappeur<'a>(
    d: &Donnees,
    unites: &'a [(String, usize)],
) -> Option<&'a String> {
    let f = |g: &String| force(d, &[(g.clone(), 1)]);
    unites
        .iter()
        .map(|(g, _)| g)
        .filter(|g| frappe_au_sol(d, &[((*g).clone(), 1)]))
        .min_by(|a, b| f(a).total_cmp(&f(b)))
}

/// Le chemin d'une horde de `de` à `vers`, partie à `depart`, et son arrivée. Par les airs : tout droit, en
/// contournant les montagnes (D1795). Au sol : par
/// la carte de chaque moment (saison, marée, barrages connus au départ) ; à chaque changement en route, la suite
/// repart du point atteint sur la nouvelle carte (comme les flottes des colons, D893). Aucun si le sol ne mène pas
/// à la cible.
pub fn tracer(
    d: &Donnees,
    ruptures: &[crate::marees::Rupture],
    de: Point,
    vers: Point,
    aerienne: bool,
    depart: i64,
) -> Option<(Chemin, i64)> {
    let r = regles(d);
    if aerienne {
        let chemin = trajets::survoler(de, vers, d.terrain(depart).planete);
        let duree = trajets::longueur(&chemin) / r.vitesse_air_u_h.max(1e-6) * 3600.0;
        let arrivee = depart + duree.round() as i64;
        return Some((chemin, arrivee));
    }
    tracer_autour(d, ruptures, de, vers, &[], depart)
}

/// Le chemin au sol d'une horde, en restant hors de ces `obstacles` (D2032).
pub(crate) fn tracer_autour(
    d: &Donnees,
    ruptures: &[crate::marees::Rupture],
    de: Point,
    vers: Point,
    obstacles: &[(Point, f64)],
    depart: i64,
) -> Option<(Chemin, i64)> {
    let v = regles(d).vitesse_sol_u_h;
    let duree = |chemin: &Chemin| (trajets::longueur(chemin) / v.max(1e-6) * 3600.0).round() as i64;
    let mut chemin =
        trajets::chercher_autour(de, vers, obstacles, d.terrain_rompu(depart, ruptures))?;
    let prochain = |t: i64| {
        let maree = crate::marees::fin_maree(t);
        crate::marees::prochaine_rupture(ruptures, t).map_or(maree, |x| x.min(maree))
    };
    let mut change = prochain(depart);
    for _ in 0..12 {
        if change >= depart + duree(&chemin) {
            break;
        }
        let fait = (change - depart) as f64 / 3600.0 * v;
        let ici = trajets::point_a(&chemin, fait);
        if let Some(suite) =
            trajets::chercher_autour(ici, vers, obstacles, d.terrain_rompu(change, ruptures))
        {
            chemin = crate::flottes::raccorder(&chemin, fait, suite);
        }
        change = prochain(change);
    }
    let arrivee = depart + duree(&chemin);
    Some((chemin, arrivee))
}

/// Où en est une horde partie à `depart` sur ce chemin, à `instant`.
pub fn point_atteint(chemin: &Chemin, (depart, arrivee): (i64, i64), instant: i64) -> Point {
    trajets::point_a(chemin, parcouru(chemin, (depart, arrivee), instant))
}

/// Ce qu'elle a parcouru : elle va d'un pas égal de son départ à son arrivée (D1588 : une horde réveillée par la toxine court).
fn parcouru(chemin: &Chemin, (depart, arrivee): (i64, i64), instant: i64) -> f64 {
    let part = (instant - depart) as f64 / (arrivee - depart).max(1) as f64;
    trajets::longueur(chemin) * part.clamp(0.0, 1.0)
}

/// D1554 : une horde ne marche plus sur un bastion qui vient de tomber, ou qui a quitté le service (un repli rendu à la
/// réserve) : vrai si `rang` n'est plus une cible.
pub fn cible_perdue(
    d: &Donnees,
    bastions: &std::collections::BTreeMap<usize, EtatBastion>,
    rang: usize,
) -> bool {
    !crate::front::en_service(d, bastions, rang)
        || bastions.get(&rang).is_some_and(|b| b.tombe_le.is_some())
}

/// D900 : une horde au sol en marche reprend son chemin à `instant` (un barrage vient de céder) : la part faite du
/// chemin, puis le meilleur chemin du point atteint vers `vers` sur la carte du moment ; son arrivée suit, à la même
/// vitesse. D1554 : une horde aérienne aussi.
/// Rien s'il n'y a plus de chemin au sol (elle garde alors l'ancien).
pub fn retracer(
    d: &Donnees,
    ruptures: &[crate::marees::Rupture],
    chemin: &Chemin,
    aerienne: bool,
    (depart, arrivee): (i64, i64),
    instant: i64,
    vers: Point,
) -> Option<(Chemin, i64)> {
    let fait = parcouru(chemin, (depart, arrivee), instant);
    let ici = trajets::point_a(chemin, fait);
    let (suite, _) = tracer(d, ruptures, ici, vers, aerienne, instant)?;
    let tout = crate::flottes::raccorder(chemin, fait, suite);
    let par_u = (arrivee - depart).max(1) as f64 / trajets::longueur(chemin).max(1e-6);
    let arrivee = depart + (trajets::longueur(&tout) * par_u).round() as i64;
    Some((tout, arrivee))
}

/// Les points d'état qu'une horde ôte à un bastion à son arrivée. D1113 : un vrai combat contre le bastion (`cible` :
/// à son niveau, sa garnison, les escouades de sa Caserne) ; `degats_bastion_pct` au plus. D1114 : seules les
/// tourelles qui ont leurs munitions tirent, et elles les prennent dans son dépôt (`front::tirer`).
pub fn degats_bastion(
    d: &Donnees,
    r: &crate::front::ReglesFront,
    b: &mut EtatBastion,
    unites: &[(String, usize)],
    cible: &crate::superviseurs::CibleInfra,
    instant: i64,
) -> f64 {
    combat_bastion(d, r, b, unites, cible, instant).0
}

/// D1320 : le nombre d'unités d'une horde.
pub fn total(unites: &[(String, usize)]) -> usize {
    unites.iter().map(|(_, n)| n).sum()
}

/// D1320 : la horde ramenée à `max` unités au plus (ce que le stock de sa couvée a), dans ses proportions.
pub fn ramener(unites: &[(String, usize)], max: usize) -> Vec<(String, usize)> {
    let n = total(unites);
    if n <= max {
        return unites.to_vec();
    }
    let k = max as f64 / n as f64;
    unites
        .iter()
        .map(|(g, n)| (g.clone(), (*n as f64 * k).floor() as usize))
        .filter(|(_, n)| *n > 0)
        .collect()
}

/// D1122 : comme `degats_bastion`, avec la santé finale des véhicules des flottes en soutien (`cible.soutiens`), par
/// flotte et par numéro de véhicule ; D1320 : et les unités de la horde encore debout.
pub fn combat_bastion(
    d: &Donnees,
    r: &crate::front::ReglesFront,
    b: &mut EtatBastion,
    unites: &[(String, usize)],
    cible: &crate::superviseurs::CibleInfra,
    instant: i64,
) -> IssueBastion {
    combat_bastion_a_revoir(d, r, b, unites, cible, instant, ("", "")).0
}

/// L'issue d'une horde contre un bastion : les points qu'il perd, la santé des flottes en soutien, les bêtes encore debout.
pub type IssueBastion = (f64, Vec<Vec<(usize, f64)>>, usize);

/// D1833 : `combat_bastion`, avec le combat à revoir si une flotte était en soutien. `(id, planete)` : le bastion.
pub fn combat_bastion_a_revoir(
    d: &Donnees,
    r: &crate::front::ReglesFront,
    b: &mut EtatBastion,
    unites: &[(String, usize)],
    cible: &crate::superviseurs::CibleInfra,
    instant: i64,
    (id, planete): (&str, &str),
) -> (
    IssueBastion,
    Option<(crate::combat::Combat, crate::combat::HordeGardee)>,
) {
    let mut cible = cible.clone();
    let garnison = cible.escouades;
    cible.tourelles = crate::front::tirer(r, b, &cible.tourelles);
    // D1115 : les escouades mortes aux combats précédents, que la Caserne n'a pas encore reformées, manquent.
    cible.escouades = cible
        .escouades
        .saturating_sub(b.escouades_perdues.ceil().max(0.0) as usize);
    cible.combats_escouades = b.combats_escouades.round().max(0.0) as u32;
    cible.blesses = b.gestion.blesses;
    cible.nourries = b.gestion.vivres > 0.0;
    let presentes = cible.escouades;
    let armee = !cible.tourelles.is_empty();
    let (degats, pertes, soutiens, survivantes, vue) = crate::combat::horde_contre_structure(
        d,
        unites,
        &cible,
        armee,
        instant,
        regles(d).degats_bastion_pct,
    );
    let mortes = pertes.mortes;
    b.escouades_perdues += mortes as f64;
    b.gestion.blesses = pertes.blesses;
    // D1121 : les survivantes ont un combat de plus ; les mortes seront reformées en Recrues.
    if garnison > 0 && presentes > 0 {
        let survivantes = presentes.saturating_sub(mortes) as f64;
        b.combats_escouades = (b.combats_escouades + 1.0) * survivantes / garnison as f64;
    }
    let vue = vue.map(|(trace, horde)| {
        let structure = crate::combat::AttaqueStructure {
            cible: id.to_string(),
            sorte: cible.sorte.clone(),
            niveau: cible.niveau,
            planete: planete.to_string(),
            etat_pct: (b.etat_pct - degats).max(0.0),
            degats_pct: degats,
            soutien: None,
            pille: Default::default(),
        };
        (
            crate::combat::contre_structure(instant, trace, structure),
            horde,
        )
    });
    ((degats, soutiens, survivantes), vue)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    /// D1300 : plus une horde a d'unités, et de grosses, plus elle couvre ; jamais moins que le minimum.
    #[test]
    fn le_rayon_d_une_horde_depend_de_ses_unites() {
        let d = donnees();
        let genre = |c: crate::armes::ClasseEssaim| {
            d.flottes
                .combat
                .essaim
                .iter()
                .find(|g| g.classe == c)
                .map(|g| g.genre.clone())
                .unwrap()
        };
        let masse = genre(crate::armes::ClasseEssaim::Masse);
        let tank = genre(crate::armes::ClasseEssaim::Tank);
        assert_eq!(rayon_u(d, &[]), d.front.hordes.rayon_min_u);
        let petite = rayon_u(d, &[(masse.clone(), 50)]);
        let grande = rayon_u(d, &[(masse.clone(), 900)]);
        assert!(petite < grande, "{petite} {grande}");
        assert!(rayon_u(d, &[(tank, 900)]) > grande);
        let attendu = (900.0 * d.front.hordes.emprise_u2[&crate::armes::ClasseEssaim::Masse]
            / std::f64::consts::PI)
            .sqrt();
        assert!((grande - attendu).abs() < 1e-9);
    }

    /// D991 : une couvée assez grande fait sortir sa horde par un Ver, sur un point de base à sa portée, plus près
    /// de la cible ; trop jeune, elle n'en a pas.
    #[test]
    fn le_ver_sort_sur_un_point_de_base_pres_de_la_cible() {
        let d = donnees();
        let r = regles(d);
        let terrain = d.terrain(0);
        let mut vus = 0;
        for (i, &cible) in d
            .carte
            .emplacements
            .iter()
            .map(|e| &e.point)
            .enumerate()
            .take(40)
        {
            let Some(&lieu) = d
                .carte
                .ruches
                .iter()
                .filter(|&&c| trajets::distance(c, cible) <= r.portee_u)
                .min_by(|a, b| {
                    trajets::distance(**a, cible).total_cmp(&trajets::distance(**b, cible))
                })
            else {
                continue;
            };
            assert_eq!(sortie_ver(d, lieu, cible, r.ver_niveau - 1, terrain), None);
            if let Some(ver) = sortie_ver(d, lieu, cible, r.ver_niveau, terrain) {
                vus += 1;
                assert!(trajets::distance(ver, lieu) <= r.ver_rayon_u, "{i}");
                assert!(trajets::distance(ver, cible) >= r.ver_ecart_u, "{i}");
                assert!(
                    trajets::distance(ver, cible) < trajets::distance(lieu, cible),
                    "{i}"
                );
                assert!(d.carte.emplacements.iter().any(|e| e.point == ver));
            }
        }
        assert!(vus > 0, "aucun ver sur les 40 premiers emplacements");
    }

    /// D896 : seuls les bastions proches du grand nid sont actifs ; les autres attendent en réserve.
    #[test]
    fn seuls_les_bastions_du_grand_nid_sont_actifs() {
        let d = donnees();
        let actifs: Vec<usize> = (0..d.carte.bastions.len())
            .filter(|&r| proche_du_nid(d, r))
            .collect();
        assert!(!actifs.is_empty());
        assert!(actifs.len() < d.carte.bastions.len());
        let vide = std::collections::BTreeMap::new();
        for (rang, f) in d.carte.bastions.iter().enumerate() {
            let service = crate::front::en_service(d, &vide, rang);
            if f.genre == GenreBastion::Repli {
                assert!(!service);
            } else {
                assert_eq!(
                    service,
                    trajets::distance(f.point, d.carte.nid) <= regles(d).rayon_nid_u
                );
            }
        }
    }

    /// Une couvée près d'un bastion actif est attirée par lui ; une couvée loin de tout est isolée.
    #[test]
    fn les_bastions_attirent_les_couvees_proches() {
        let d = donnees();
        let mut bastions = std::collections::BTreeMap::new();
        for rang in 0..d.carte.bastions.len() {
            bastions.insert(rang, EtatBastion::neuf(&d.front, 0));
        }
        let rang = (0..d.carte.bastions.len())
            .find(|&r| proche_du_nid(d, r))
            .unwrap();
        let ici = d.carte.bastions[rang].point;
        assert!(bastion_attire(d, &bastions, ici).is_some());
        let isolees = d
            .carte
            .ruches
            .iter()
            .filter(|&&p| bastion_attire(d, &bastions, p).is_none())
            .count();
        assert!(isolees > 0, "aucune couvée isolée");
        // Un bastion tombé n'attire plus rien.
        for b in bastions.values_mut() {
            b.tomber(10);
        }
        assert!(bastion_attire(d, &bastions, ici).is_none());
        // D1554 : tombé, il n'est plus une cible ; un repli en réserve non plus.
        assert!(cible_perdue(d, &bastions, rang));
    }

    /// Une horde aérienne n'a que des unités volantes, une horde terrestre aucune.
    #[test]
    fn hordes_aeriennes_et_terrestres() {
        let d = donnees();
        let n = crate::couvees::niveau_max(d);
        let air = unites(d, n, true);
        let sol = unites(d, n, false);
        assert!(!air.is_empty() && !sol.is_empty());
        assert!(air.iter().all(|(g, _)| vole(d, g)));
        assert!(sol.iter().all(|(g, _)| !vole(d, g)));
        let aeriennes = (0..200)
            .filter(|&k| aerienne(d, k, 1_800_000_000, n))
            .count();
        assert!(aeriennes > 0 && aeriennes < 200);
    }

    /// D1368 : la suivante arrive 14 à 22 h après la précédente, à une heure qui change, jamais plus d'un jour après.
    #[test]
    fn une_attaque_par_jour_a_heure_changeante() {
        let d = donnees();
        let mut t = 1_800_000_000;
        let mut heures = std::collections::BTreeSet::new();
        for _ in 0..30 {
            let suite = attaque_voulue(d, t, "base:essai");
            assert!(
                (14 * 3600..=22 * 3600).contains(&(suite - t)),
                "{}",
                suite - t
            );
            t = suite;
            heures.insert(t.rem_euclid(86_400) / 3600);
        }
        assert!(heures.len() >= 12, "{heures:?}");
    }

    /// D1368 : une base qui se défend repousse le plus souvent la horde qu'on lui envoie, faible ou forte ; une base sans
    /// défense n'y perd que quelques points.
    #[test]
    fn la_horde_reste_gerable() {
        let d = donnees();
        let (depart, t) = crate::actions::prise_en_main_jouee("teide", 1_797_206_400).unwrap();
        for (objet, nombre, tenues_min) in [
            ("tourelle_normale_1", 0, 0),
            ("tourelle_normale_1", 6, 9),
            ("tourelle_normale_2", 12, 9),
        ] {
            let mut etat = depart.clone();
            etat.vague = None;
            etat.tourelles = vec![objet.to_string(); nombre];
            etat.ajouter("perimetre:munitions_normale", 3_000.0);
            let mut tenues = 0;
            for k in 0..12 {
                let i = t + k * 7_919;
                let horde = a_sa_mesure(d, &etat, 0, &unites(d, 18, false), i);
                let x = crate::combat::jouer_horde(d, &etat, 0, &horde, i + 9_000);
                let x = x.defense.unwrap();
                assert!(x.degats_pct <= 5.0 + 1e-9, "{}", x.degats_pct);
                tenues += usize::from(x.repoussee);
            }
            assert!(tenues >= tenues_min, "{nombre} × {objet} : {tenues}");
        }
        // Des unités qui ne visent que ce qui vole ne frappent pas une base.
        assert!(!frappe_au_sol(d, &[("gru_aile".into(), 5)]));
        assert!(frappe_au_sol(d, &[("gru".into(), 5)]));
    }

    /// D1545 : même taillée au plus petit, une horde aérienne garde de quoi frapper la base : il y a un combat, et un replay.
    #[test]
    fn une_petite_horde_aerienne_frappe_quand_meme() {
        let d = donnees();
        for niveau in 1..=crate::couvees::niveau_max(d) {
            let nid = unites(d, niveau, true);
            if !frappe_au_sol(d, &nid) {
                continue;
            }
            for tourelles in [0, 3] {
                let mut etat = crate::etat::EtatBase::neuve(0);
                etat.tutoriel = crate::etat::TUTO_LIBRE;
                etat.tourelles = vec![crate::armes::VIEUX_STOCK.to_string(); tourelles];
                let horde = a_sa_mesure(d, &etat, 0, &nid, 5_000);
                assert!(frappe_au_sol(d, &horde), "niveau {niveau} : {horde:?}");
                let combat = crate::combat::jouer_horde(d, &etat, 0, &horde, 5_000);
                assert!(!combat.salves.is_empty(), "niveau {niveau} : aucun tir");
            }
        }
    }

    /// D896 : contre une base, la horde est à sa mesure : une base sans tourelle reçoit une petite horde, une base
    /// défendue une plus grande, qu'elle tient encore (ratio 1).
    #[test]
    fn la_horde_est_a_la_mesure_du_colon() {
        let d = donnees();
        let n = crate::couvees::niveau_max(d);
        let sol = unites(d, n, false);
        let mut etat = crate::etat::EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        let nue = a_sa_mesure(d, &etat, 0, &sol, 5_000);
        assert!(!nue.is_empty());
        etat.tourelles = vec![crate::armes::VIEUX_STOCK.to_string(); 6];
        etat.ajouter("perimetre:munitions_magique", 3_000.0);
        let defendue = a_sa_mesure(d, &etat, 0, &sol, 5_000);
        assert!(force(d, &nue) <= force(d, &defendue));
        let combat = crate::combat::jouer_horde(d, &etat, 0, &defendue, 5_000);
        assert!(combat
            .defense
            .is_some_and(|x| x.degats_pct <= regles(d).degats_geres_pct + 1e-9));
    }

    /// D2047 : une grande base sans tourelle reçoit une horde à la taille de son niveau, et y perd plus que la même base armée.
    #[test]
    fn se_defendre_vaut_mieux_que_ne_rien_poser() {
        let d = donnees();
        let r = regles(d);
        assert_eq!(force_du_niveau(r, 0), r.force_niveau[0][1]);
        assert_eq!(force_du_niveau(r, 9_999), r.force_niveau.last().unwrap()[1]);
        let [[bas, a], [haut, b]] = [r.force_niveau[1], r.force_niveau[2]];
        let milieu = force_du_niveau(r, ((bas + haut) / 2.0) as u32);
        assert!((milieu - (a + b) / 2.0).abs() < 0.05, "{milieu}");

        let sol = unites(d, crate::couvees::niveau_max(d), false);
        let mut etat = crate::etat::EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        for b in etat.batiments.values_mut() {
            b.niveau = 20;
        }
        let perte = |etat: &crate::etat::EtatBase| {
            let horde = a_sa_mesure(d, etat, 0, &sol, 5_000);
            let combat = crate::combat::jouer_horde(d, etat, 0, &horde, 5_000);
            (
                force(d, &horde),
                combat.defense.map_or(0.0, |x| x.degats_pct),
            )
        };
        let (taille, nue) = perte(&etat);
        let attendue = r.part_niveau_pct / 100.0 * force_du_niveau(r, etat.niveau_base());
        assert!(taille >= attendue * 0.8, "{taille} pour {attendue}");
        etat.tourelles = vec!["tourelle_normale_2".to_string(); 8];
        etat.ajouter("perimetre:munitions_normale", 9_000.0);
        let (_, armee) = perte(&etat);
        assert!(armee < nue, "{armee} contre {nue}");
    }

    /// Une horde terrestre suit le sol, une horde aérienne va tout droit et plus vite.
    #[test]
    fn la_horde_trace_son_chemin() {
        let d = donnees();
        let base = d.carte.base;
        let ruche = d
            .carte
            .ruches
            .iter()
            .copied()
            .filter(|&p| trajets::atteignable(p, base, d.terrain(1_800_000_000)))
            .min_by(|a, b| trajets::distance(*a, base).total_cmp(&trajets::distance(*b, base)))
            .unwrap();
        let (sol, arrivee_sol) = tracer(d, &[], ruche, base, false, 1_800_000_000).unwrap();
        let (air, arrivee_air) = tracer(d, &[], ruche, base, true, 1_800_000_000).unwrap();
        assert!(trajets::longueur(&sol) + 1e-6 >= trajets::longueur(&air));
        assert!(arrivee_air < arrivee_sol);
        let h = Horde {
            id: 1,
            ruche: 0,
            aerienne: false,
            unites: Vec::new(),
            bastion: None,
            superviseur: None,
            infra: None,
            essaimage: None,
            maraude: false,
            mission: None,
            base: None,
            vers_moi: true,
            retour: false,
            depart: 1_800_000_000,
            arrivee: arrivee_sol,
            chemin: sol,
        };
        assert!(trajets::distance(h.ou(arrivee_sol), base) < 15.0);
        assert!(trajets::distance(h.ou(1_800_000_000), ruche) < 15.0);
    }

    /// D940 : sans chemin au sol, seules les unités volantes partent ; les autres restent en stock.
    #[test]
    fn sans_chemin_seules_les_volantes_partent() {
        let d = donnees();
        for niveau in crate::couvees::niveau_min()..=crate::couvees::niveau_max(d) {
            let (air, reste) = sans_chemin(d, niveau);
            assert!(air.iter().all(|(g, _)| vole(d, g)));
            assert!((0.0..=1.0).contains(&reste));
            let n: usize = air.iter().map(|(_, n)| n).sum();
            let plein = crate::couvees::capacite(d, niveau);
            if !air.is_empty() {
                assert!(n <= plein);
                assert!(
                    ((plein - n) as f64 / plein as f64 - reste).abs() < 0.2,
                    "{niveau}"
                );
            }
        }
    }

    /// D938 : très rarement, une horde frappe un Superviseur à sa portée ; ses dégâts suivent sa force.
    #[test]
    fn les_superviseurs_sont_rarement_vises() {
        let d = donnees();
        let r = regles(d);
        let n = (0..2000)
            .filter(|&k| vise_superviseur(d, 3, 1_800_000_000 + k * 3600))
            .count();
        let pct = n as f64 / 20.0;
        assert!(pct > 0.0 && pct < r.superviseur_pct * 2.0, "{pct}");
        let s = d.carte.superviseurs[0];
        assert_eq!(superviseur_a_portee(d, s), Some(0));
        let (sol, air) = (
            unites(d, crate::couvees::niveau_max(d), false),
            unites(d, crate::couvees::niveau_max(d), true),
        );
        let haut = if force(d, &sol) >= force(d, &air) {
            sol
        } else {
            air
        };
        // D1113 : un vrai combat contre le Superviseur ; une grosse horde lui ôte plus qu'une petite, au plus le plafond.
        let cible =
            crate::superviseurs::cible_infra(d, &crate::batiments_etat::Niveaux::new(), 0).unwrap();
        let fort = degats_superviseur(d, &haut, &cible, 1_000);
        let faible = degats_superviseur(d, &unites(d, 1, false), &cible, 1_000);
        assert!(
            fort > faible && fort <= r.degats_superviseur_pct,
            "{fort} / {faible}"
        );
        assert!(r.cadence_bastion >= 1.0);
    }

    /// Un bastion qui tient prend moins qu'un bastion à sec.
    #[test]
    fn un_bastion_qui_tient_souffre_moins() {
        let d = donnees();
        let r = &d.front;
        let sol = contre_bastion(d, &unites(d, 3, false));
        let cible =
            crate::front::cible_infra(d, &crate::batiments_etat::Niveaux::new(), 0).unwrap();
        let plein = EtatBastion::neuf(r, 0);
        let mut sec = plein.clone();
        sec.munitions_kg = 0.0;
        sec.carburant_kg = 0.0;
        let (a, b) = (
            degats_bastion(d, r, &mut plein.clone(), &sol, &cible, 1_000),
            degats_bastion(d, r, &mut sec.clone(), &sol, &cible, 1_000),
        );
        assert!(a < b && b > 0.0, "{a} / {b}");
    }

    /// D1122 : des flottes de colons en soutien se battent avec le bastion : il perd moins, elles prennent des coups.
    #[test]
    fn des_flottes_en_soutien_defendent_le_bastion() {
        let d = donnees();
        let r = &d.front;
        let sol = contre_bastion(d, &unites(d, 5, false));
        let cible =
            crate::front::cible_infra(d, &crate::batiments_etat::Niveaux::new(), 0).unwrap();
        let mut sec = EtatBastion::neuf(r, 0);
        sec.munitions_kg = 0.0;
        let (seul, _, _) = combat_bastion(d, r, &mut sec.clone(), &sol, &cible, 1_000);
        let mut aidee = cible.clone();
        let mut f = crate::flottes::Flotte::vide([0.0, 0.0]);
        for _ in 0..6 {
            let mut v = crate::flottes::Vaisseau::d_usine(d, "cuirasse");
            v.equipements.push("veh_combat".into());
            f.vaisseaux.push(v);
        }
        crate::combat::armer_essai(d, &mut f);
        aidee.soutiens = vec![f.clone(), f];
        let (aide, blessures, _) = combat_bastion(d, r, &mut sec.clone(), &sol, &aidee, 1_000);
        assert!(aide < seul, "{aide} contre {seul}");
        assert_eq!(blessures.len(), 2);
        assert!(blessures.iter().flatten().any(|&(_, h)| h < 1.0));
        // D1833 : sans flotte en soutien, rien à revoir ; avec, le même combat, la horde en paquets.
        let revoir = |cible: &crate::superviseurs::CibleInfra, sol: &[(String, usize)]| {
            let lieu = ("bastion:0", "teide");
            combat_bastion_a_revoir(d, r, &mut sec.clone(), sol, cible, 1_000, lieu)
        };
        assert!(revoir(&cible, &sol).1.is_none());
        let (issue, vue) = revoir(&aidee, &sol);
        assert_eq!(issue, (aide, blessures, issue.2));
        let (combat, horde) = vue.unwrap();
        let venues: usize = horde.genres.iter().map(|g| g.venues).sum();
        let debout: usize = horde.genres.iter().map(|g| g.debout).sum();
        assert_eq!((venues, debout), (total(&sol), issue.2));
        let paquets = |c: &crate::combat::Combat| {
            let a = crate::combat::Camp::Assaillant;
            c.unites.iter().filter(|u| u.camp == a).count()
        };
        assert!(paquets(&combat) <= 18 + horde.genres.len());
        assert_eq!(combat.sante.len(), combat.salves.len() + 1);
        assert!(combat.sante.iter().all(|s| s.len() == combat.unites.len()));
        let fin = combat.sante.last().unwrap();
        let tombes = fin[..paquets(&combat)].iter().all(|&h| h <= 0.0);
        assert_eq!((tombes, combat.flotte_detruite), (debout == 0, debout == 0));
        // Un tir par tireur et par salve : un rapport tient dans quelques dizaines de ko, quelle que soit la horde.
        let seuls = |s: &Vec<crate::combat::Tir>| {
            let mut de: Vec<usize> = s.iter().map(|t| t.de).collect();
            de.dedup();
            de.len() == s.len()
        };
        assert!(combat.salves.iter().all(seuls));
        let rangs = crate::combat::rangs_soutiens(d, &combat, &aidee.soutiens);
        assert_eq!(rangs.iter().map(|r| r.len()).collect::<Vec<_>>(), [6, 6]);
        let grande = revoir(&aidee, &contre_bastion(d, &unites(d, 8, false)))
            .1
            .unwrap();
        let poids = serde_json::to_string(&grande.0).unwrap().len();
        println!(
            "{} bêtes : {poids} octets",
            grande.1.genres.iter().map(|g| g.venues).sum::<usize>()
        );
        assert!(poids < 60_000, "{poids}");
    }

    /// D900 : une horde au sol qui reprend son chemin garde la part faite, et repart du point atteint.
    #[test]
    fn une_horde_reprend_son_chemin_la_ou_elle_est() {
        let d = donnees();
        let de = d.carte.ruches[0];
        let vers = d.carte.bastions[0].point;
        let (chemin, arrivee) = tracer(d, &[], de, vers, false, 10_000).unwrap();
        let instant = 10_000 + (arrivee - 10_000) / 2;
        let (nouveau, fin) =
            retracer(d, &[], &chemin, false, (10_000, arrivee), instant, vers).unwrap();
        let v = regles(d).vitesse_sol_u_h;
        let fait = (instant - 10_000) as f64 / 3600.0 * v;
        let (a, b) = (
            trajets::point_a(&chemin, fait),
            trajets::point_a(&nouveau, fait),
        );
        assert!(trajets::distance(a, b) < 1.0, "{a:?} {b:?}");
        assert!(fin > instant);
        let bout = trajets::point_a(&nouveau, trajets::longueur(&nouveau));
        assert!(trajets::distance(bout, vers) < 30.0, "{bout:?} {vers:?}");
    }

    /// D901 : une couvée loin de tout (ni bastion en service, ni base à portée) est inactive ; une base qui
    /// s'installe près d'elle la réveille.
    #[test]
    fn une_couvee_sans_cible_est_inactive() {
        let d = donnees();
        let r = regles(d);
        let bastions = std::collections::BTreeMap::new();
        let lieu = d.carte.ruches[0];
        // Sans état de bastion, aucun n'est en service : seule une base proche la réveille.
        assert!(!active(d, &bastions, lieu, &[]));
        let loin = [lieu[0] + r.portee_u * 2.0, lieu[1]];
        assert!(!active(d, &bastions, lieu, &[loin]));
        let pres = [lieu[0] + r.portee_u / 2.0, lieu[1]];
        assert!(active(d, &bastions, lieu, &[pres]));
    }
}
