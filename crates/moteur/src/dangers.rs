//! Les dangers de la carte (D615) : tempêtes, incendies, séismes… Ils naissent et s'éteignent tout seuls,
//! tirés au sort période par période : les mêmes pour tous les colons d'une planète, sans rien garder dans
//! l'état d'une base. Un trajet les prend en compte au départ : il contourne ceux qu'on ne franchit pas,
//! ralentit dans les autres, et ses véhicules prennent des dégâts dans certains.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::{Donnees, Point};
use crate::flottes::tirage;
use crate::trajets::{self, Chemin};

/// PROVISOIRE (Q-K40) : tous les chiffres.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesDangers {
    #[ts(type = "number")]
    pub periode_s: i64,
    pub places: u32,
    pub chance_pct: f64,
    pub degats_max_pct: f64,
}

/// La Tempête solaire (BIBLE §14, D815). PROVISOIRE (Q-K90).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesSolaire {
    pub chance_pct: f64,
    #[ts(type = "number")]
    pub duree_s: i64,
    /// Combien de feux elle allume, et les sortes de danger du feu et de la pluie qui les éteint.
    pub feux: u32,
    pub feu: String,
    pub pluie: String,
    /// Les brasiers (D827) : des feux qui naissent près des Superviseurs et avancent vers eux.
    pub brasiers: ReglesBrasiers,
    /// L'eau pour éteindre (D827) : prise gratuitement dans une Métropole pendant la tempête.
    pub eau: ReglesEau,
}

/// Les brasiers d'une Tempête solaire (D827) : chacun naît à `depart_u` d'un Superviseur et avance vers
/// lui de `pas_u` toutes les `pas_s` ; arrivé à `atteint_u`, il l'abîme de `degats_pct_h` par heure
/// jusqu'à ce qu'on l'éteigne ou que la pluie tombe. PROVISOIRE (Q-K90).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesBrasiers {
    pub nombre: u32,
    pub depart_u: f64,
    pub pas_u: f64,
    #[ts(type = "number")]
    pub pas_s: i64,
    pub atteint_u: f64,
    pub degats_pct_h: f64,
}

/// L'eau qui éteint les feux (D827, D332 à D334, D853). PROVISOIRE (Q-K90, Q-K106).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesEau {
    /// L'objet chargé dans la cuve (1 kg = 1 litre).
    pub objet: String,
    /// Le module qui la porte (D332) : une cuve pleine = un largage (D334).
    pub cuve: String,
    /// Un largage éteint les flammes à moins de tant d'unités du feu visé (D333 : 2 km).
    pub rayon_u: f64,
    /// Au sol, la flotte arrêtée à moins de tant d'unités du bord du feu peut l'arroser.
    pub portee_u: f64,
    /// La forêt mouillée ne reprend pas feu pendant ce temps (D333).
    #[ts(type = "number")]
    pub mouillee_s: i64,
}

/// Une sorte de danger et ses effets.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct SorteDanger {
    pub id: String,
    /// ciel, feu, eau, sol.
    pub famille: String,
    pub rayon_u: f64,
    #[ts(type = "number")]
    pub duree_s: i64,
    pub poids: f64,
    #[serde(default)]
    pub infranchissable: bool,
    /// Même ce qui vole le contourne (D637) : le cyclone.
    #[serde(default)]
    pub infranchissable_air: bool,
    #[serde(default)]
    pub vitesse_sol_pct: f64,
    #[serde(default)]
    pub vitesse_air_pct: f64,
    #[serde(default)]
    pub degats_sol_pct: f64,
    #[serde(default)]
    pub degats_air_pct: f64,
    #[serde(default)]
    pub cache: bool,
    /// D1841 (Preda, 24/12 : « le brouillard et d'autres événements peuvent offrir de la couverture ») : jusqu'à cette distance de
    /// son centre, les Superviseurs ne voient pas une flotte au sol, ou une flotte en vol (0 : ils la voient).
    #[serde(default)]
    pub couvert_sol_u: f64,
    #[serde(default)]
    pub couvert_air_u: f64,
    /// D1766 (Preda, 25/12 : « il doit surtout apparaître non loin des structures gouvernementales ») : sa chance de naître près d'un
    /// Superviseur, d'une Métropole ou de la Capitale (0 : n'importe où). Son bord frôle la structure, sans la recouvrir.
    #[serde(default)]
    pub pres_etat_pct: f64,
    /// D1795 : le seul terrain où il naît (rien : partout où l'on va).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub terrain: Option<TerrainDanger>,
    /// La précision perdue par les tirs d'un combat joué dedans (BIBLE §11.2, D810) : l'orage.
    #[serde(default)]
    pub tirs_pct: f64,
    /// Après son passage, pendant ce temps, la terre balayée laisse voir un trésor (BIBLE §14, D813).
    #[serde(default)]
    #[ts(type = "number")]
    pub deterre_s: i64,
    /// Son poids est multiplié selon la saison (D633) : la neige en hiver, le feu en été.
    #[serde(default)]
    pub saisons: PoidsSaisons,
}

/// Le multiplicateur du poids d'un danger, saison par saison ; 1 si rien n'est dit.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct PoidsSaisons {
    #[serde(default = "un")]
    pub printemps: f64,
    #[serde(default = "un")]
    pub ete: f64,
    #[serde(default = "un")]
    pub automne: f64,
    #[serde(default = "un")]
    pub hiver: f64,
}

fn un() -> f64 {
    1.0
}

impl Default for PoidsSaisons {
    fn default() -> Self {
        PoidsSaisons {
            printemps: 1.0,
            ete: 1.0,
            automne: 1.0,
            hiver: 1.0,
        }
    }
}

impl PoidsSaisons {
    pub fn de(&self, saison: crate::saisons::Saison) -> f64 {
        use crate::saisons::Saison;
        match saison {
            Saison::Printemps => self.printemps,
            Saison::Ete => self.ete,
            Saison::Automne => self.automne,
            Saison::Hiver => self.hiver,
        }
    }
}

impl SorteDanger {
    /// Son poids à cette saison (D633).
    pub fn poids_a(&self, saison: crate::saisons::Saison) -> f64 {
        self.poids * self.saisons.de(saison)
    }

    pub fn vitesse_pct(&self, air: bool) -> f64 {
        if air {
            self.vitesse_air_pct
        } else {
            self.vitesse_sol_pct
        }
    }
    pub fn degats_pct(&self, air: bool) -> f64 {
        if air {
            self.degats_air_pct
        } else {
            self.degats_sol_pct
        }
    }
}

/// `donnees/dangers.toml`.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FichierDangers {
    pub regles: ReglesDangers,
    #[serde(default)]
    pub tempete_solaire: Option<ReglesSolaire>,
    /// Les vers des sables (D820).
    #[serde(default)]
    pub ver: Option<crate::vers::ReglesVer>,
    #[serde(rename = "sorte")]
    pub sortes: Vec<SorteDanger>,
}

impl FichierDangers {
    pub fn sorte(&self, id: &str) -> Option<&SorteDanger> {
        self.sortes.iter().find(|s| s.id == id)
    }
}

/// Un danger sur la carte.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Danger {
    /// « période-place » : le même d'une vue à l'autre.
    pub id: String,
    pub sorte: String,
    pub point: Point,
    #[ts(type = "number")]
    pub debut: i64,
    #[ts(type = "number")]
    pub fin: i64,
}

/// Ce qu'un trajet subit en traversant un danger.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Traversee {
    pub sorte: String,
    /// Le temps perdu dedans, en secondes.
    #[ts(type = "number")]
    pub retard_s: i64,
    /// L'état perdu par chaque véhicule.
    pub degats_pct: f64,
}

/// Les dangers présents à un moment de [`de`, `a`].
pub fn entre(d: &Donnees, de: i64, a: i64) -> Vec<Danger> {
    tires(d, de, a, |debut, fin| debut <= a && fin > de)
}

/// Les dangers présents à l'instant `t`.
pub fn actifs(d: &Donnees, t: i64) -> Vec<Danger> {
    tires(d, t, t, |debut, fin| debut <= t && t < fin)
}

/// D1841 : un danger qui cache les flottes aux radars, le temps qu'il dure.
#[derive(Debug, Clone, PartialEq)]
pub struct Couvert {
    point: Point,
    sol_u: f64,
    air_u: f64,
    debut: i64,
    fin: i64,
}

impl Couvert {
    /// Vrai s'il cache une flotte à ce point, à cet instant.
    pub fn cache(&self, point: Point, vole: bool, t: i64) -> bool {
        let rayon = if vole { self.air_u } else { self.sol_u };
        rayon > 0.0
            && self.debut <= t
            && t < self.fin
            && trajets::distance(self.point, point) <= rayon
    }
}

/// Les couverts présents à un moment de [`de`, `a`].
pub fn couverts(d: &Donnees, de: i64, a: i64) -> Vec<Couvert> {
    entre(d, de, a)
        .into_iter()
        .filter_map(|g| {
            let s = d.dangers.sorte(&g.sorte)?;
            (s.couvert_sol_u > 0.0 || s.couvert_air_u > 0.0).then_some(Couvert {
                point: g.point,
                sol_u: s.couvert_sol_u,
                air_u: s.couvert_air_u,
                debut: g.debut,
                fin: g.fin,
            })
        })
        .collect()
}

/// Les zones qu'un danger a balayées et qui laissent voir un trésor (D813) à un moment de [`de`, `a`] :
/// le danger est passé, il y a moins de `deterre_s` de sa sorte.
pub fn deblayes(d: &Donnees, de: i64, a: i64) -> Vec<Danger> {
    let plus = d
        .dangers
        .sortes
        .iter()
        .map(|s| s.deterre_s)
        .max()
        .unwrap_or(0);
    if plus <= 0 {
        return Vec::new();
    }
    tires(d, de - plus, a, |_, fin| fin <= a && fin + plus > de)
        .into_iter()
        .filter(|g| {
            d.dangers
                .sorte(&g.sorte)
                .is_some_and(|s| s.deterre_s > 0 && g.fin + s.deterre_s > de)
        })
        .collect()
}

/// La Tempête solaire du jour `jour` (jours depuis l'origine, temps universel) sur la planète : (début, fin).
fn solaire_du_jour(d: &Donnees, jour: i64) -> Option<(i64, i64)> {
    let r = d.dangers.tempete_solaire.as_ref()?;
    let cle = format!("solaire-{}", d.planete);
    if tirage(jour, &cle, 0) >= r.chance_pct {
        return None;
    }
    let debut = jour * 86_400 + (tirage(jour, &cle, 1) / 100.0 * 86_400.0) as i64;
    Some((debut, debut + r.duree_s))
}

/// La Tempête solaire en cours à l'instant `t` : (début, fin).
pub fn tempete_solaire(d: &Donnees, t: i64) -> Option<(i64, i64)> {
    solaires_entre(d, t, t)
        .into_iter()
        .find(|&(debut, fin)| debut <= t && t < fin)
}

/// Les Tempêtes solaires qui durent à un moment de [`de`, `a`].
pub fn solaires_entre(d: &Donnees, de: i64, a: i64) -> Vec<(i64, i64)> {
    let Some(r) = d.dangers.tempete_solaire.as_ref() else {
        return Vec::new();
    };
    let premier = (de - r.duree_s).div_euclid(86_400);
    (premier..=a.div_euclid(86_400))
        .filter_map(|j| solaire_du_jour(d, j))
        .filter(|&(debut, fin)| debut <= a && fin > de)
        .collect()
}

/// Les feux d'une Tempête solaire, puis la pluie qui les éteint (D815).
fn feux_solaires(d: &Donnees, (debut, fin): (i64, i64)) -> Vec<Danger> {
    let Some(r) = d.dangers.tempete_solaire.as_ref() else {
        return Vec::new();
    };
    let (Some(_), Some(pluie)) = (d.dangers.sorte(&r.feu), d.dangers.sorte(&r.pluie)) else {
        return Vec::new();
    };
    let cle = format!("feu-{}", d.planete);
    let (largeur, hauteur) = trajets::taille();
    let mut liste = Vec::new();
    for i in 0..r.feux {
        let tire = |n: u32| tirage(debut, &cle, (i * 16 + n) as usize) / 100.0;
        let allume = debut + (tire(0) * (fin - debut) as f64 / 2.0) as i64;
        let point = (0..6)
            .map(|essai| [tire(1 + 2 * essai) * largeur, tire(2 + 2 * essai) * hauteur])
            .find(|&p| trajets::praticable(p, d.terrain(allume)));
        let Some(point) = point else {
            continue;
        };
        liste.push(Danger {
            id: format!("solaire-{debut}-{i}"),
            sorte: r.feu.clone(),
            point,
            debut: allume,
            fin,
        });
        liste.push(Danger {
            id: format!("pluie-{debut}-{i}"),
            sorte: r.pluie.clone(),
            point,
            debut: fin,
            fin: fin + pluie.duree_s,
        });
    }
    // D827 : les brasiers avancent vers leur Superviseur, un feu de plus à chaque pas.
    for b in brasiers(d, (debut, fin)) {
        for (j, &(point, allume)) in b.pas.iter().enumerate() {
            liste.push(Danger {
                id: format!("{}-{j}", b.id),
                sorte: r.feu.clone(),
                point,
                debut: allume,
                fin,
            });
        }
    }
    liste
}

/// Un brasier d'une Tempête solaire (D827) : il naît près d'un Superviseur et avance vers lui.
#[derive(Debug, Clone, PartialEq)]
pub struct Brasier {
    /// « brasier-début-rang » ; ses feux s'appellent « brasier-début-rang-pas ».
    pub id: String,
    pub superviseur: usize,
    /// Chaque feu du brasier : où, et quand il s'allume.
    pub pas: Vec<(Point, i64)>,
    /// L'heure où il atteint le Superviseur et commence à l'abîmer.
    pub atteint: i64,
    /// La fin de la tempête : la pluie l'éteint.
    pub fin: i64,
}

/// Les brasiers d'une Tempête solaire (D827), tirés au sort comme ses feux.
pub fn brasiers(d: &Donnees, (debut, fin): (i64, i64)) -> Vec<Brasier> {
    let Some(r) = d.dangers.tempete_solaire.as_ref() else {
        return Vec::new();
    };
    let b = &r.brasiers;
    let n = d.carte.superviseurs.len();
    if n == 0 || b.pas_u <= 0.0 || b.pas_s <= 0 {
        return Vec::new();
    }
    let cle = format!("brasier-{}", d.planete);
    let mut deja = Vec::new();
    let mut liste = Vec::new();
    for i in 0..b.nombre {
        let tire = |k: u32| tirage(debut, &cle, (i * 16 + k) as usize) / 100.0;
        // Un Superviseur, pas deux fois le même.
        let mut rang = ((tire(0) * n as f64) as usize).min(n - 1);
        for _ in 0..n {
            if !deja.contains(&rang) {
                break;
            }
            rang = (rang + 1) % n;
        }
        if deja.contains(&rang) {
            break;
        }
        deja.push(rang);
        let s = d.carte.superviseurs[rang];
        let allume = debut + (tire(1) * (fin - debut) as f64 / 3.0) as i64;
        let terrain = d.terrain(allume);
        let depart = (0..8).find_map(|essai| {
            let angle = (tire(2) + essai as f64 / 8.0) * std::f64::consts::TAU;
            let p = [
                s[0] + b.depart_u * angle.cos(),
                s[1] + b.depart_u * angle.sin(),
            ];
            trajets::praticable(p, terrain).then_some(p)
        });
        let Some(depart) = depart else {
            continue;
        };
        let pas_n = ((b.depart_u - b.atteint_u) / b.pas_u).ceil().max(0.0) as i64;
        let pas: Vec<(Point, i64)> = (0..=pas_n)
            .map(|j| {
                let reste = (b.depart_u - j as f64 * b.pas_u).max(b.atteint_u) / b.depart_u;
                let p = [
                    s[0] + (depart[0] - s[0]) * reste,
                    s[1] + (depart[1] - s[1]) * reste,
                ];
                (p, allume + j * b.pas_s)
            })
            // Il saute l'eau : pas de feu là où le sol ne porte pas.
            .filter(|&(p, t)| t < fin && trajets::praticable(p, d.terrain(t)))
            .collect();
        let atteint = allume + pas_n * b.pas_s;
        liste.push(Brasier {
            id: format!("brasier-{debut}-{i}"),
            superviseur: rang,
            pas,
            atteint,
            fin,
        });
    }
    liste
}

/// Les feux éteints de la planète (D827, D853) : le feu (avant D853, parfois le brasier entier), et l'heure où
/// on l'a éteint ; un feu mouillé avant de s'allumer ne s'allume pas.
pub type Eteints = std::collections::BTreeMap<String, i64>;

/// Le feu, ou le brasier, auquel appartient ce danger : c'est lui qu'on éteint.
pub fn foyer(id: &str) -> &str {
    if id.starts_with("brasier-") {
        id.rsplit_once('-').map_or(id, |(foyer, _)| foyer)
    } else {
        id
    }
}

/// Vrai si ce danger est un feu qu'on a éteint (ou mouillé) à l'instant `t` ou avant (D827, D853).
pub fn eteint(eteints: &Eteints, g: &Danger, t: i64) -> bool {
    eteints
        .get(&g.id)
        .or_else(|| eteints.get(foyer(&g.id)))
        .is_some_and(|&le| le <= t)
}

/// Les dangers présents à l'instant `t`, sans les feux déjà éteints par les colons (D827).
pub fn actifs_sans(d: &Donnees, eteints: &Eteints, t: i64) -> Vec<Danger> {
    let mut liste = actifs(d, t);
    if !eteints.is_empty() {
        liste.retain(|g| !eteint(eteints, g, t));
    }
    liste
}

/// Les coups que les brasiers ont portés aux Superviseurs jusqu'à `a` (D827), pour les tempêtes depuis
/// `de` : un coup toutes les 10 minutes de feu sur lui, jusqu'à la pluie ou à l'heure où on a éteint son dernier
/// feu, celui qui touche le Superviseur (D853 ; avant, tout le brasier d'un coup).
pub fn coups_des_brasiers(
    d: &Donnees,
    eteints: &Eteints,
    de: i64,
    a: i64,
) -> Vec<(usize, crate::superviseurs::Coup)> {
    let Some(r) = d.dangers.tempete_solaire.as_ref() else {
        return Vec::new();
    };
    const PAS: i64 = 600;
    let par_coup = r.brasiers.degats_pct_h * PAS as f64 / 3600.0;
    let mut coups = Vec::new();
    for tempete in solaires_entre(d, de, a) {
        for b in brasiers(d, tempete) {
            let dernier = format!("{}-{}", b.id, b.pas.len().saturating_sub(1));
            let fin = [eteints.get(&b.id), eteints.get(&dernier)]
                .into_iter()
                .flatten()
                .copied()
                .fold(b.fin, i64::min)
                .min(a);
            let mut t = b.atteint + PAS;
            while t <= fin {
                coups.push((
                    b.superviseur,
                    crate::superviseurs::Coup {
                        instant: t,
                        degats_pct: par_coup,
                    },
                ));
                t += PAS;
            }
        }
    }
    coups
}

/// Les dangers tirés au sort qui commencent au plus tôt vers `de` et au plus tard à `a`, et que `garder`
/// (début, fin) retient ; avec les feux des Tempêtes solaires (D815).
fn tires(d: &Donnees, de: i64, a: i64, garder: impl Fn(i64, i64) -> bool) -> Vec<Danger> {
    let mut liste = tires_par_periode(d, de, a, &garder);
    let pluie = d
        .dangers
        .tempete_solaire
        .as_ref()
        .and_then(|r| d.dangers.sorte(&r.pluie))
        .map_or(0, |s| s.duree_s);
    for tempete in solaires_entre(d, de - pluie, a) {
        liste.extend(
            feux_solaires(d, tempete)
                .into_iter()
                .filter(|g| garder(g.debut, g.fin)),
        );
    }
    liste
}

/// D1795 (Preda, 27/12 : « elle doit avoir lieu que depuis une montagne et pas en pleine plaine ») : le terrain d'un danger.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum TerrainDanger {
    /// Une montagne : la coulée de lave, l'éboulement.
    Montagne,
    /// La forêt dense de la saison : l'incendie.
    Foret,
    /// Une terre au bord de l'eau : l'inondation.
    Rive,
}

impl TerrainDanger {
    fn est(self, d: &Donnees, p: Point, t: i64) -> bool {
        let terrain = d.terrain(t);
        match self {
            TerrainDanger::Montagne => trajets::dans_la_montagne(p, terrain.planete),
            TerrainDanger::Foret => trajets::dans_la_foret(p, terrain),
            TerrainDanger::Rive => trajets::sur_la_rive(p, terrain),
        }
    }
}

/// D1795 : où naît un danger lié à un terrain : tiré au sort jusqu'à y tomber. Rien si le sort ne l'y mène pas : il n'a pas
/// lieu, plutôt qu'ailleurs.
fn sur_son_terrain(
    d: &Donnees,
    voulu: TerrainDanger,
    (periode, place): (i64, u32),
    debut: i64,
) -> Option<Point> {
    const ESSAIS: u32 = 40;
    let (largeur, hauteur) = trajets::taille();
    let tire =
        |n: u32| tirage(periode, "danger-terrain", (place * 2 * ESSAIS + n) as usize) / 100.0;
    (0..ESSAIS)
        .map(|essai| [tire(2 * essai) * largeur, tire(2 * essai + 1) * hauteur])
        .find(|&p| voulu.est(d, p, debut))
}

/// Les dangers ordinaires, tirés période par période.
fn tires_par_periode(
    d: &Donnees,
    de: i64,
    a: i64,
    garder: &impl Fn(i64, i64) -> bool,
) -> Vec<Danger> {
    let r = &d.dangers.regles;
    if r.periode_s <= 0 {
        return Vec::new();
    }
    let plus_long = d
        .dangers
        .sortes
        .iter()
        .map(|s| s.duree_s)
        .max()
        .unwrap_or(0);
    let k = a.div_euclid(r.periode_s);
    let premiere = de.div_euclid(r.periode_s) - plus_long.div_euclid(r.periode_s) - 1;
    let mut liste = Vec::new();
    for periode in premiere..=k {
        // La saison du début de la période choisit les sortes (D633).
        let saison = crate::saisons::saison(periode * r.periode_s);
        let total: f64 = d.dangers.sortes.iter().map(|s| s.poids_a(saison)).sum();
        if total <= 0.0 {
            continue;
        }
        for place in 0..r.places {
            let tire = |n: u32| tirage(periode, "danger", (place * 16 + n) as usize) / 100.0;
            if tire(0) * 100.0 >= r.chance_pct {
                continue;
            }
            let mut cumul = tire(1) * total;
            let Some(sorte) = d.dangers.sortes.iter().find(|s| {
                cumul -= s.poids_a(saison);
                cumul < 0.0
            }) else {
                continue;
            };
            let debut = periode * r.periode_s + (tire(2) * r.periode_s as f64) as i64;
            let fin = debut + sorte.duree_s;
            if !garder(debut, fin) {
                continue;
            }
            let (largeur, hauteur) = trajets::taille();
            let point = match sorte.terrain {
                Some(t) => sur_son_terrain(d, t, (periode, place), debut),
                None => pres_de_l_etat(d, sorte, (periode, place), debut).or_else(|| {
                    (0..6)
                        .map(|essai| [tire(3 + 2 * essai) * largeur, tire(4 + 2 * essai) * hauteur])
                        .find(|&p| trajets::praticable(p, d.terrain(debut)))
                }),
            };
            if let Some(point) = point {
                liste.push(Danger {
                    id: format!("{periode}-{place}"),
                    sorte: sorte.id.clone(),
                    point,
                    debut,
                    fin,
                });
            }
        }
    }
    liste
}

/// D1766 : où naît un danger lié à l'État (la fumée de pollution) : contre un Superviseur, une Métropole ou la Capitale, à une
/// distance d'un rayon à un rayon et demi. Rien si le sort l'envoie ailleurs, ou si aucun côté ne porte.
fn pres_de_l_etat(
    d: &Donnees,
    sorte: &SorteDanger,
    (periode, place): (i64, u32),
    debut: i64,
) -> Option<Point> {
    // Son propre tirage : les autres dangers gardent leur place.
    let tire = |n: u32| tirage(periode, "danger-etat", (place * 16 + n) as usize) / 100.0;
    if sorte.pres_etat_pct <= 0.0 || tire(0) * 100.0 >= sorte.pres_etat_pct {
        return None;
    }
    let structures = crate::superviseurs::structures(d);
    let rang = (tire(1) * structures.len() as f64) as usize;
    let (_, s) = structures.get(rang.min(structures.len().saturating_sub(1)))?;
    let loin = sorte.rayon_u * (1.0 + 0.5 * tire(2));
    let (largeur, hauteur) = trajets::taille();
    (0..8).find_map(|essai| {
        let angle = (tire(3) + f64::from(essai) / 8.0) * std::f64::consts::TAU;
        let p = [
            (s[0] + loin * angle.cos()).rem_euclid(largeur),
            (s[1] + loin * angle.sin()).rem_euclid(hauteur),
        ];
        trajets::praticable(p, d.terrain(debut)).then_some(p)
    })
}

/// Le temps qu'il fait sur un combat (BIBLE §11.2, D810) : le danger qui gêne le plus les tirs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Meteo {
    pub sorte: String,
    /// La précision perdue par tous les tirs, des deux camps.
    pub tirs_pct: f64,
}

/// La météo à cet endroit et à cet instant : le danger présent qui gêne le plus les tirs, s'il y en a.
pub fn meteo(d: &Donnees, lieu: Point, t: i64) -> Option<Meteo> {
    actifs(d, t)
        .into_iter()
        .filter_map(|g| {
            let s = d.dangers.sorte(&g.sorte)?;
            (s.tirs_pct > 0.0 && trajets::distance(g.point, lieu) <= s.rayon_u).then(|| Meteo {
                sorte: s.id.clone(),
                tirs_pct: s.tirs_pct.min(100.0),
            })
        })
        .max_by(|a, b| a.tirs_pct.total_cmp(&b.tirs_pct))
}

/// Ce qu'on ne franchit pas : (centre, rayon).
pub fn obstacles(d: &Donnees, dangers: &[Danger], air: bool) -> Vec<(Point, f64)> {
    dangers
        .iter()
        .filter_map(|g| {
            let s = d.dangers.sorte(&g.sorte)?;
            let bloque = if air {
                s.infranchissable_air
            } else {
                s.infranchissable
            };
            bloque.then_some((g.point, s.rayon_u))
        })
        .collect()
}

/// Ce que subit un chemin parcouru à `vitesse` (unités par seconde) : retard et dégâts, danger par danger.
pub fn traverser(
    d: &Donnees,
    dangers: &[Danger],
    chemin: &Chemin,
    vitesse: f64,
    air: bool,
) -> Vec<Traversee> {
    const PAS: f64 = 4.0;
    let longueur = trajets::longueur(chemin);
    let mut liste = Vec::new();
    for g in dangers {
        let Some(s) = d.dangers.sorte(&g.sorte) else {
            continue;
        };
        let (lent, degats) = (s.vitesse_pct(air), s.degats_pct(air));
        if lent <= 0.0 && degats <= 0.0 {
            continue;
        }
        let pas = (longueur / PAS).ceil().max(1.0) as usize;
        let dedans = (0..pas)
            .filter(|&k| {
                let p = trajets::point_a(chemin, (k as f64 + 0.5) * longueur / pas as f64);
                trajets::distance(p, g.point) <= s.rayon_u
            })
            .count() as f64
            * longueur
            / pas as f64;
        if dedans <= 0.0 {
            continue;
        }
        let retard = if lent > 0.0 && vitesse > 0.0 {
            dedans / (vitesse * (1.0 - lent.min(90.0) / 100.0)) - dedans / vitesse
        } else {
            0.0
        };
        liste.push(Traversee {
            sorte: s.id.clone(),
            retard_s: retard.round() as i64,
            degats_pct: degats,
        });
    }
    liste
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D1795 : sur un an et trois planètes, une coulée ou un éboulement naît sur une montagne, un incendie dans la forêt dense,
    /// une inondation au bord de l'eau ; et la coulée reste rare.
    #[test]
    fn un_danger_nait_sur_son_terrain() {
        const JOUR: i64 = 86_400;
        for planete in crate::donnees::PLANETES_OUVERTES {
            let d = crate::donnees::donnees_de(planete);
            let t = 1_800_000_000;
            let mut coulees = 0;
            for semaine in 0..52 {
                let de = t + semaine * 7 * JOUR;
                for g in tires_par_periode(d, de, de + JOUR, &|debut, _| debut >= de) {
                    let s = d.dangers.sorte(&g.sorte).unwrap();
                    if let Some(voulu) = s.terrain {
                        assert!(voulu.est(d, g.point, g.debut), "{planete} {g:?}");
                    }
                    coulees += usize::from(g.sorte == "coulee");
                }
            }
            assert!((1..=30).contains(&coulees), "{planete} : {coulees}");
        }
    }
    use crate::donnees::donnees;

    /// D815 : une Tempête solaire allume des feux partout, puis une pluie les éteint au même endroit.
    #[test]
    fn la_tempete_solaire_allume_des_feux() {
        let d = donnees();
        let r = d.dangers.tempete_solaire.as_ref().unwrap();
        let (debut, fin) = (0..2000)
            .find_map(|j| solaire_du_jour(d, j))
            .expect("une tempête solaire");
        assert_eq!(fin - debut, r.duree_s);
        assert_eq!(tempete_solaire(d, debut), Some((debut, fin)));
        assert_eq!(tempete_solaire(d, fin), None);
        let au_milieu = actifs(d, debut + r.duree_s / 2 + 1);
        let feux: Vec<_> = au_milieu
            .iter()
            .filter(|g| g.id.starts_with("solaire-"))
            .collect();
        assert!(feux.len() as u32 > r.feux / 2, "{}", feux.len());
        assert!(feux.iter().all(|g| g.sorte == r.feu && g.fin == fin));
        let apres = actifs(d, fin + 1);
        assert!(apres.iter().all(|g| !g.id.starts_with("solaire-")));
        let pluies: Vec<_> = apres
            .iter()
            .filter(|g| g.id.starts_with("pluie-"))
            .collect();
        assert_eq!(pluies.len(), feux.len());
        assert!(pluies
            .iter()
            .all(|p| feux.iter().any(|f| f.point == p.point)));
        // Environ chance_pct jours sur 100.
        let n = (0..1000).filter_map(|j| solaire_du_jour(d, j)).count();
        assert!((40..=140).contains(&n), "{n}");
    }

    #[test]
    fn la_tempete_gene_les_tirs() {
        let d = donnees();
        // Une tempête quelque part, un jour ou l'autre.
        let (t, tempete) = (0..2_000)
            .map(|k| k * 3_600)
            .find_map(|t| {
                actifs(d, t)
                    .into_iter()
                    .find(|g| g.sorte == "tempete")
                    .map(|g| (t, g))
            })
            .expect("une tempête");
        let m = meteo(d, tempete.point, t).expect("la météo du combat");
        assert_eq!(m.tirs_pct, 30.0);
        let precision = crate::combat::precision(d, Some(&m));
        assert!((precision - d.flottes.combat.precision * 0.7).abs() < 1e-9);
        assert_eq!(
            crate::combat::precision(d, None),
            d.flottes.combat.precision
        );
        // D1140 : d'autres dangers météo gênent aussi les tirs (le brouillard, le nuage magnétique…), pas l'aurore.
        for sorte in [
            "brouillard",
            "nuage_magnetique",
            "fumees",
            "pluie",
            "neige",
            "vent",
        ] {
            assert!(d.dangers.sorte(sorte).unwrap().tirs_pct > 0.0, "{sorte}");
        }
        assert_eq!(d.dangers.sorte("aurore").unwrap().tirs_pct, 0.0);
        let (t, brouillard) = (0..4_000)
            .map(|k| k * 3_600)
            .find_map(|t| {
                actifs(d, t)
                    .into_iter()
                    .find(|g| g.sorte == "brouillard")
                    .map(|g| (t, g))
            })
            .expect("un brouillard");
        let m = meteo(d, brouillard.point, t).expect("la météo du combat");
        assert!(m.tirs_pct >= d.dangers.sorte("brouillard").unwrap().tirs_pct);
    }

    /// D1766 (Preda, 25/12) : la fumée de pollution est un grand nuage, né surtout près des structures de l'État ; dedans, aucun
    /// Superviseur ne voit une flotte, qu'elle roule ou qu'elle vole.
    #[test]
    fn la_fumee_nait_pres_de_l_etat_et_cache_les_flottes() {
        for planete in ["teide", "aliare", "celean"] {
            let d = crate::donnees::donnees_de(planete);
            let s = d.dangers.sorte("fumees").unwrap();
            // Ce qu'on voit est ce qui cache.
            assert_eq!(s.couvert_sol_u, s.rayon_u);
            assert_eq!(s.couvert_air_u, s.rayon_u);
            let structures = crate::superviseurs::structures(d);
            let radar = &d.flottes.combat.sabotage;
            let (mut n, mut pres, mut sauvees, mut avec) = (0, 0, 0, 0);
            const HEURES: i64 = 6_000;
            for h in 0..HEURES {
                let t = 1_800_000_000 + h * 3_600;
                let ici: Vec<_> = actifs(d, t)
                    .into_iter()
                    .filter(|g| g.sorte == "fumees")
                    .collect();
                avec += i64::from(!ici.is_empty());
                for g in ici.iter().filter(|g| t - g.debut < 3_600) {
                    n += 1;
                    let proche = structures
                        .iter()
                        .map(|(_, p)| trajets::distance(*p, g.point))
                        .fold(f64::INFINITY, f64::min);
                    pres += i32::from(proche <= s.rayon_u * 1.5 + 1.0);
                    let couverts = couverts(d, t, t);
                    // Au centre, et presque au bord.
                    for p in [g.point, [g.point[0] + s.rayon_u * 0.95, g.point[1]]] {
                        for vole in [false, true] {
                            let vue = |c: &[Couvert]| {
                                crate::superviseurs::detecte(d, radar, p, vole, t, &[], c)
                            };
                            assert!(!vue(&couverts), "{planete} {g:?} {vole}");
                            sauvees += i32::from(vue(&[]));
                        }
                    }
                }
            }
            println!("{planete} : {n} nuages, {pres} près de l'État, {sauvees} vues évitées, un nuage présent {} % du temps", avec * 100 / HEURES);
            assert!(pres * 100 >= n * 80, "{planete} : {pres} sur {n}");
            assert!(sauvees > n, "{planete} : {sauvees} pour {n}");
        }
    }

    #[test]
    fn la_saison_choisit_les_dangers() {
        use crate::saisons::Saison;
        let d = donnees();
        let neige = d.dangers.sorte("neige").unwrap();
        assert_eq!(neige.poids_a(Saison::Ete), 0.0);
        assert!(neige.poids_a(Saison::Hiver) > neige.poids);
        // Sur une semaine d'été, jamais de neige.
        let ete = (0..400)
            .map(|k| 1_800_000_000 + k * 3600)
            .find(|&t| {
                crate::saisons::saison(t) == Saison::Ete
                    && crate::saisons::saison(t - 86_400) == Saison::Ete
            })
            .unwrap();
        for h in 0..120 {
            let t = ete + h * 3600;
            if crate::saisons::saison(t) == Saison::Ete {
                assert!(actifs(d, t)
                    .iter()
                    .all(|g| g.sorte != "neige" || crate::saisons::saison(g.debut) != Saison::Ete));
            }
        }
    }

    #[test]
    fn les_dangers_sont_les_memes_pour_tous_et_passent() {
        let d = donnees();
        let t = 1_800_000_000;
        let ici = actifs(d, t);
        assert_eq!(ici, actifs(d, t));
        // Sur une journée, il y en a toujours quelques-uns, et ils changent.
        let mut vus = std::collections::BTreeSet::new();
        for h in 0..24 {
            let la = actifs(d, t + h * 3600);
            assert!(!la.is_empty(), "aucun danger à {h} h");
            for g in &la {
                assert!(g.debut <= t + h * 3600 && t + h * 3600 < g.fin);
                // (La pluie tombe là où brûlait le feu, même si la marée l'a recouvert depuis.)
                let pluie = d
                    .dangers
                    .tempete_solaire
                    .as_ref()
                    .is_some_and(|r| r.pluie == g.sorte);
                // D1795 : une montagne n'est pas toujours praticable.
                let montagne = d
                    .dangers
                    .sorte(&g.sorte)
                    .is_some_and(|s| s.terrain == Some(TerrainDanger::Montagne));
                assert!(
                    pluie || montagne || trajets::praticable(g.point, d.terrain(g.debut)),
                    "{g:?}"
                );
                vus.insert(g.id.clone());
            }
        }
        assert!(vus.len() > 8, "{}", vus.len());
        assert!(d
            .dangers
            .sortes
            .iter()
            .all(|s| s.duree_s > 0 && s.rayon_u > 0.0));
    }

    #[test]
    fn la_flotte_arrive_abimee_et_la_radio_le_dit() {
        use crate::actions::{jouer, Action};
        use crate::etat::{EtatBase, TUTO_LIBRE};
        use crate::flottes::{Flotte, Vaisseau};
        let d = donnees();
        let t0 = 1_000_000;
        let mut etat = EtatBase::neuve(t0);
        etat.tutoriel = TUTO_LIBRE;
        let mut flotte = Flotte::vide(etat.position(d));
        // D1129 : à sec, une flotte ne part pas.
        flotte.soute.insert("carburant".into(), 200.0);
        flotte.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        etat.flottes.push(flotte);
        let base = etat.position(d);
        let action = Action::Deplacer {
            flotte: 0,
            x: base[0] + 150.0,
            y: base[1],
        };
        if jouer(&mut etat, &action, t0).is_err() {
            let action = Action::Deplacer {
                flotte: 0,
                x: base[0],
                y: base[1] + 150.0,
            };
            jouer(&mut etat, &action, t0).unwrap();
        }
        let trajet = etat.flottes[0].trajet.as_mut().unwrap();
        trajet.dangers = vec![Traversee {
            sorte: "vers".into(),
            retard_s: 60,
            degats_pct: 15.0,
        }];
        let arrivee = trajet.arrivee;
        crate::temps::avancer_avec(d, &mut etat, arrivee + 1);
        assert!(etat.flottes[0].trajet.is_none());
        assert_eq!(etat.flottes[0].vaisseaux[0].degats_pct, 15.0);
        assert!(etat.journal.iter().any(|m| matches!(
            &m.quoi,
            crate::journal::Evenement::DangerTraverse { sorte, .. } if sorte == "vers"
        )));
    }

    #[test]
    fn un_chemin_qui_traverse_ralentit_et_abime() {
        let d = donnees();
        let depart = d.carte.base;
        let arrivee = d
            .carte
            .emplacements
            .iter()
            .filter(|e| e.metropole == 1)
            .map(|e| e.point)
            .max_by(|a, b| trajets::distance(depart, *a).total_cmp(&trajets::distance(depart, *b)))
            .unwrap();
        let chemin = trajets::chercher(
            depart,
            arrivee,
            &[],
            0.0,
            crate::marees::Terrain::mi(0, crate::saisons::Saison::Ete),
        )
        .unwrap();
        let milieu = trajets::point_a(&chemin, trajets::longueur(&chemin) / 2.0);
        let sur = |sorte: &str| Danger {
            id: "0-0".into(),
            sorte: sorte.into(),
            point: milieu,
            debut: 0,
            fin: 1,
        };
        let seisme = traverser(d, &[sur("seisme")], &chemin, 1.0, false);
        assert_eq!(seisme.len(), 1);
        assert!(seisme[0].retard_s > 0 && seisme[0].degats_pct > 0.0);
        // Le séisme ne gêne que ceux qui roulent ; le ver ne gêne plus en traversée (il chasse, D820).
        assert!(traverser(d, &[sur("seisme")], &chemin, 1.0, true).is_empty());
        assert!(traverser(d, &[sur("vers")], &chemin, 1.0, false).is_empty());
        // L'aurore ne fait rien ; un incendie se contourne.
        assert!(traverser(d, &[sur("aurore")], &chemin, 1.0, false).is_empty());
        let feu = obstacles(d, &[sur("incendie")], false);
        let detour = trajets::chercher_autour(
            depart,
            arrivee,
            &feu,
            crate::marees::Terrain::mi(0, crate::saisons::Saison::Ete),
        )
        .unwrap();
        let rayon = d.dangers.sorte("incendie").unwrap().rayon_u;
        for pas in 0..=200 {
            let p = trajets::point_a(&detour, trajets::longueur(&detour) * f64::from(pas) / 200.0);
            assert!(trajets::distance(p, milieu) > rayon - 10.0);
        }
    }
}
