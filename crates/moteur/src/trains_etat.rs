//! D1155 (lot T2, PLAN-ECONOMIE-TERRAN § 3.3 ; Jonathan, 17/12 : « les produits vont aux bastions par trains, qui
//! passent par les gares des Superviseurs » ; « trains d'État ok » ; une traçabilité « de A à Z, sans spawn ») : les
//! trains d'État remplacent les lots virtuels de D864.
//!
//! - **Une flotte par planète** (`nombre`, 6), chaque train avec les wagons du train des Logistic. Les trains d'État
//!   ne brûlent pas de carburant (Q-K236, D1152).
//! - **Une seule route** : celle des courses ([`crate::lignes::route`], Dijkstra sur les gares ouvertes). Un train
//!   d'État attend que chaque Superviseur de sa route ait une ligne libre pour tout son trajet
//!   ([`crate::lignes::premier_depart`]) ; il prend toutes les lignes ouvertes, les deux réservées à la Capitale
//!   comprises (D953), que les trains des joueurs ne lui prennent pas.
//! - **Les gares des Superviseurs sont des entrepôts de transit** : un train y décharge ses envois ; la gare livre le
//!   bastion de sa région par convoi routier, un envoi à la fois (`livraison_s`) ; elle en tient au plus ce que permet
//!   sa Gare (`capacite_de`), à quai ou en route vers elle. Hors service, elle garde ce qu'elle a.
//! - **Les envois** : ce que la Capitale fabrique pour un bastion (D864), ce qu'un colon dépose à une gare (D862), la
//!   roche du stock d'État d'une mine pour la Capitale. Un train charge à une gare les envois qui vont au même endroit,
//!   tant qu'ils tiennent dans ses wagons.
//! - **Les mines d'État** : leurs robots d'État de plus (`robots_etat`, aux mêmes postes que ceux des colons) remplissent
//!   le stock de l'État de la mine ; quand il remplit les wagons d'un train (`minerai_depart_kg`), un train vient le
//!   chercher à la gare du Superviseur de la mine et le porte à la Capitale.
//! - **Le registre** : chaque fabrication, dépôt, chargement, passage en gare, déchargement, livraison et pillage est
//!   une ligne ([`crate::registre`]). Le stock tenu de chaque lieu de l'État ([`ReseauEtat::stocks_tenus`]) vaut ce
//!   que ses lignes y laissent.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::{Donnees, Point};
use crate::infrastructures::FicheMine;
use crate::logistique::{duree_etape, Production, ReglesLogistique, LIVRER};
use crate::registre::{self, Cause, Mouvement, CAPITALE};
use crate::trajets::distance;

/// Les règles de la flotte d'État (bloc `[logistique.trains]` de `front.toml`).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesTrainsEtat {
    /// Les trains de la planète.
    pub nombre: u32,
    /// Charger un train à une gare.
    #[ts(type = "number")]
    pub chargement_s: i64,
    /// Un train de minerai part d'une mine quand son stock d'État en a autant (kg).
    pub minerai_depart_kg: f64,
}

/// Ce que porte un train d'État : les wagons du train des Logistic (kg).
pub fn capacite_kg(d: &Donnees) -> f64 {
    d.ligues.train.wagon_kg * f64::from(d.ligues.train.wagons_max)
}

/// La structure d'État d'un lieu du réseau : `gare:N` → `superviseur:N` ; `capitale` reste `capitale`.
pub fn structure(lieu: &str) -> String {
    match lieu.strip_prefix("gare:") {
        Some(n) => format!("superviseur:{n}"),
        None => lieu.to_string(),
    }
}

/// La place d'un lieu du réseau (une gare, la Capitale).
pub fn point_lieu(d: &Donnees, lieu: &str) -> Option<Point> {
    crate::logistique::point(d, &structure(lieu))
}

/// La gare qui livre un bastion : celle du Superviseur le plus proche (la Capitale s'il n'y en a pas).
pub fn gare_du_bastion(d: &Donnees, bastion: Point) -> String {
    d.carte
        .superviseurs
        .iter()
        .enumerate()
        .min_by(|a, b| distance(*a.1, bastion).total_cmp(&distance(*b.1, bastion)))
        .map_or_else(|| CAPITALE.to_string(), |(k, _)| registre::gare(k))
}

/// La gare d'une mine : celle de son Superviseur.
pub fn gare_de_mine(d: &Donnees, mine: &FicheMine) -> Option<String> {
    let n = d.carte.superviseurs.len();
    (n > 0).then(|| registre::gare(mine.superviseur % n))
}

/// Les mines d'État (pas les fermes) : la mine, sa gare, le stock d'État qu'elle tient au plus de chaque objet.
fn mines_etat(d: &Donnees) -> Vec<(&FicheMine, String, f64)> {
    d.capitale
        .mines
        .iter()
        .filter(|m| !m.ferme)
        .filter_map(|m| {
            let robots = crate::infrastructures::regles_stock(d, &m.id)
                .robots
                .as_ref()?;
            let gare = gare_de_mine(d, m)?;
            Some((m, gare, robots.stock_etat_max_kg))
        })
        .collect()
}

/// D1156 : ce que les robots d'État de chaque mine extraient pour la Capitale (mine → objet → kg/h) : sa matière brute
/// (roche et charbon) partagée entre les mines d'État, exactement ce qu'il faut pour les bastions en service (« pas de
/// réserve »). Le décideur leur donne autant de robots et de postes qu'il faut.
pub fn extraction_voulue(
    d: &Donnees,
    plan: &crate::capitale_production::PlanCapitale,
) -> BTreeMap<String, BTreeMap<String, f64>> {
    let mines = mines_etat(d);
    let k = mines.len().max(1) as f64;
    mines
        .into_iter()
        .map(|(m, ..)| {
            let objets: BTreeMap<String, f64> = [
                (crate::capitale_production::ROCHE, plan.roche_kg_h / k),
                (crate::capitale_production::CHARBON, plan.charbon_kg_h / k),
            ]
            .into_iter()
            .filter(|(_, q)| *q > 1e-9)
            .map(|(o, q)| (o.to_string(), q))
            .collect();
            (m.id.clone(), objets)
        })
        .filter(|(_, o)| !o.is_empty())
        .collect()
}

/// Les étapes d'un train d'un lieu à l'autre, départ et arrivée compris, par la route des courses (D953) ; aucune s'il
/// n'y a pas de route ouverte.
pub fn etapes(
    d: &Donnees,
    de: &str,
    vers: &str,
    ouvert: &dyn Fn(usize) -> bool,
) -> Option<Vec<String>> {
    if de == vers {
        return Some(vec![de.to_string()]);
    }
    let rangs = crate::lignes::route(
        d,
        &d.ligues.lignes,
        &structure(de),
        &structure(vers),
        ouvert,
    )?;
    let mut e = vec![de.to_string()];
    for k in rangs {
        let g = registre::gare(k);
        if e.last() != Some(&g) {
            e.push(g);
        }
    }
    if e.last().map(String::as_str) != Some(vers) {
        e.push(vers.to_string());
    }
    Some(e)
}

/// Le temps d'un tronçon (D961 : à la vitesse du train, au moins `relais_s`).
pub fn duree_troncon(d: &Donnees, r: &ReglesLogistique, a: &str, b: &str) -> i64 {
    match (point_lieu(d, a), point_lieu(d, b)) {
        (Some(p), Some(q)) => crate::fret::duree_points_s(d, p, q).max(r.relais_s),
        _ => r.relais_s,
    }
}

/// Les heures d'un train qui quitte la première étape à `depart` : l'heure où il est à chacune.
fn heures(d: &Donnees, r: &ReglesLogistique, etapes: &[String], depart: i64) -> Vec<i64> {
    let mut h = vec![depart];
    for p in etapes.windows(2) {
        let avant = h.last().copied().unwrap_or(depart);
        h.push(avant + duree_troncon(d, r, &p[0], &p[1]));
    }
    h
}

/// La route qu'un envoi déposé à `depuis` (un lieu) suit jusqu'au bastion, sans panne : les gares de son train, puis
/// celle qui le livre.
pub fn route_estimee(d: &Donnees, depuis: &str, bastion: Point) -> Vec<String> {
    let gare = gare_du_bastion(d, bastion);
    etapes(d, depuis, &gare, &|_| true).unwrap_or_else(|| vec![depuis.to_string(), gare])
}

/// Le temps qu'il faut, sans panne ni attente, à un envoi déposé à `depuis` pour arriver au bastion : son train
/// (chargement compris) jusqu'à la gare du bastion, puis le convoi routier.
pub fn duree_estimee(d: &Donnees, depuis: &str, bastion: Point) -> i64 {
    let r = &d.front.logistique;
    let route = route_estimee(d, depuis, bastion);
    let train = if route.len() > 1 {
        r.trains.chargement_s
            + route
                .windows(2)
                .map(|p| duree_troncon(d, r, &p[0], &p[1]))
                .sum::<i64>()
    } else {
        0
    };
    let gare = route.last().map_or(depuis, String::as_str);
    train + duree_etape(d, r, &structure(gare), LIVRER, bastion)
}

/// Ce qu'on envoie : un bastion à ravitailler (ou la Capitale), un contenu, où il est.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Envoi {
    pub id: u64,
    /// Le bastion qu'il ravitaille ; aucun : il va au stock de son lieu d'arrivée (la roche pour la Capitale).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bastion: Option<usize>,
    /// Où il va : la gare qui livre son bastion, ou la Capitale.
    pub vers: String,
    /// Où il est : `capitale`, `gare:N`, `train:K`.
    pub lieu: String,
    /// Objet → quantité (`munitions` et `carburant` en kg, `plaque` à l'unité, `roche_brute` en kg).
    pub contenu: BTreeMap<String, f64>,
    /// La livraison d'un colon qu'il porte (son numéro chez le serveur).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub livraison: Option<i64>,
    pub depuis: i64,
    /// Sur la route du bastion, le convoi de sa gare arrive à cet instant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub livre_le: Option<i64>,
}

/// Le trajet d'un train d'État : ses gares et l'heure où il est à chacune.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Trajet {
    pub etapes: Vec<String>,
    /// `heures[0]` : son départ, chargé ; `heures[i]` : son arrivée à `etapes[i]`.
    pub heures: Vec<i64>,
    /// Il commence à charger (il occupe dès lors une ligne de chaque Superviseur de sa route).
    pub charge_le: i64,
    /// La dernière étape atteinte.
    #[serde(default)]
    pub passe: usize,
    /// Il roule à vide chercher un chargement.
    #[serde(default)]
    pub vide: bool,
    /// D958 : pillé en route par une autre planète : il perd sa cargaison à cet instant (la rencontre).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pille_le: Option<i64>,
}

impl Trajet {
    pub fn fin(&self) -> i64 {
        self.heures.last().copied().unwrap_or(self.charge_le)
    }

    /// Les Superviseurs qu'il occupe, par rang.
    pub fn rangs(&self) -> Vec<usize> {
        self.etapes
            .iter()
            .filter_map(|e| e.strip_prefix("gare:")?.parse().ok())
            .collect()
    }
}

/// Un train d'État.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrainEtat {
    pub id: u32,
    /// La gare où il est, ou celle d'où il est parti.
    pub gare: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trajet: Option<Trajet>,
}

/// Le réseau d'État d'une planète : sa flotte, ses envois, la production de la Capitale.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ReseauEtat {
    pub maj_le: i64,
    pub prochain_envoi: i64,
    pub prochain_id: u64,
    pub trains: Vec<TrainEtat>,
    pub envois: Vec<Envoi>,
    /// Quand l'extraction d'État de chaque mine a été inscrite pour la dernière fois.
    #[serde(default)]
    pub mines: BTreeMap<String, i64>,
    /// D1156 : ce que les robots d'État de chaque mine extraient (mine → objet → kg/h), réglé par le décideur.
    #[serde(default)]
    pub extraction: BTreeMap<String, BTreeMap<String, f64>>,
    /// D1156 (Q-TER10) : la Capitale a reçu sa dotation de départ (3 jours de production), une seule fois.
    #[serde(default)]
    pub dote: bool,
    /// La dernière répartition de la production de la Capitale (D864), pour la page des usines.
    #[serde(default)]
    pub production: Production,
    /// Les stocks de l'État hors des gares et des trains : la Capitale, la part de l'État de chaque mine. Le serveur
    /// les garde dans la table `etat_stocks` (lieu → objet → quantité).
    #[serde(skip)]
    pub stocks: BTreeMap<String, BTreeMap<String, f64>>,
}

/// Un envoi arrivé au bastion.
#[derive(Debug, Clone, PartialEq)]
pub struct Arrivee {
    pub bastion: usize,
    pub instant: i64,
    pub munitions_kg: f64,
    pub carburant_kg: f64,
    pub plaques: f64,
    pub livraison: Option<i64>,
}

/// Une ligne du registre, à son heure.
#[derive(Debug, Clone, PartialEq)]
pub struct Inscription {
    pub instant: i64,
    pub mouvement: Mouvement,
}

/// Ce qu'un passage du temps a fait : les envois livrés, les lignes à inscrire au registre.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Bilan {
    pub arrivees: Vec<Arrivee>,
    pub registre: Vec<Inscription>,
}

impl Bilan {
    fn inscrire(&mut self, instant: i64, mouvement: Mouvement) {
        if mouvement.quantite > 1e-9 {
            self.registre.push(Inscription { instant, mouvement });
        }
    }
}

/// Ce que le serveur sait de la planète pendant le passage du temps.
pub struct Contexte<'a> {
    /// Une structure (`capitale`, `superviseur:N`) hors service à cet instant : sa gare ne charge ni ne livre.
    pub hs: &'a dyn Fn(&str, i64) -> bool,
    /// Les lignes ouvertes d'un Superviseur à cet instant (D953) ; aucune : on n'y passe pas.
    pub places: &'a dyn Fn(usize, i64) -> u32,
    /// Les lignes prises par les trains des joueurs : (Superviseur, début, fin).
    pub joueurs: &'a [(usize, i64, i64)],
    /// Ce que la Capitale envoie à cet instant : (bastion, munitions, carburant) ; D1156 : pris sur son stock.
    pub envoi: &'a dyn Fn(i64) -> Vec<(usize, f64, f64)>,
    /// D1156 : les bastions en service, pour lesquels le décideur règle la Capitale et ses mines.
    pub en_service: usize,
    /// D1156 : l'allure de ses bâtiments (son état, ses chantiers).
    pub allure: crate::capitale_production::Allure,
}

fn kg(d: &Donnees, contenu: &BTreeMap<String, f64>) -> f64 {
    contenu.iter().map(|(o, q)| q * d.poids_kg(o)).sum()
}

impl ReseauEtat {
    pub fn neuf(r: &ReglesLogistique, instant: i64) -> Self {
        let pas = r.lot_toutes_s.max(1);
        let mut res = ReseauEtat {
            maj_le: instant,
            prochain_envoi: (instant.div_euclid(pas) + 1) * pas,
            ..ReseauEtat::default()
        };
        // Rien n'a encore manqué aux bastions.
        res.production.part_munitions = 1.0;
        res.production.part_carburant = 1.0;
        res.completer_flotte(r);
        res
    }

    /// La flotte au complet : les trains qui manquent attendent à la Capitale.
    pub fn completer_flotte(&mut self, r: &ReglesLogistique) {
        while self.trains.len() < r.trains.nombre as usize {
            let id = self.trains.iter().map(|t| t.id).max().unwrap_or(0) + 1;
            self.trains.push(TrainEtat {
                id,
                gare: CAPITALE.to_string(),
                trajet: None,
            });
        }
    }

    /// Un envoi qui entre à `lieu` à `instant`, pour aller à `vers`. Rend son numéro.
    #[allow(clippy::too_many_arguments)]
    pub fn deposer(
        &mut self,
        lieu: &str,
        vers: &str,
        bastion: Option<usize>,
        contenu: BTreeMap<String, f64>,
        livraison: Option<i64>,
        instant: i64,
    ) -> u64 {
        self.prochain_id += 1;
        self.envois.push(Envoi {
            id: self.prochain_id,
            bastion,
            vers: vers.to_string(),
            lieu: lieu.to_string(),
            contenu,
            livraison,
            depuis: instant,
            livre_le: None,
        });
        self.prochain_id
    }

    /// Ce que porte le train `id`.
    pub fn a_bord(&self, id: u32) -> BTreeMap<String, f64> {
        let lieu = registre::train(id);
        let mut tout = BTreeMap::new();
        for e in self.envois.iter().filter(|e| e.lieu == lieu) {
            for (o, q) in &e.contenu {
                *tout.entry(o.clone()).or_insert(0.0) += q;
            }
        }
        tout
    }

    /// Ce que tient chaque lieu de l'État, `(lieu, objet)` → quantité : les stocks de la Capitale et des mines, plus
    /// les envois en gare, à la Capitale ou dans un train. Le registre doit en refaire exactement autant.
    pub fn stocks_tenus(&self) -> BTreeMap<(String, String), f64> {
        let mut tout = BTreeMap::new();
        for (lieu, objets) in &self.stocks {
            for (o, q) in objets {
                *tout.entry((lieu.clone(), o.clone())).or_insert(0.0) += q;
            }
        }
        for e in &self.envois {
            for (o, q) in &e.contenu {
                *tout.entry((e.lieu.clone(), o.clone())).or_insert(0.0) += q;
            }
        }
        tout
    }

    fn stock(&self, lieu: &str, objet: &str) -> f64 {
        self.stocks
            .get(lieu)
            .and_then(|s| s.get(objet))
            .copied()
            .unwrap_or(0.0)
    }

    fn ajouter(&mut self, lieu: &str, objet: &str, q: f64) {
        *self
            .stocks
            .entry(lieu.to_string())
            .or_default()
            .entry(objet.to_string())
            .or_insert(0.0) += q;
    }

    /// Les objets que tient ou qu'extrait la mine pour l'État.
    fn objets_mine(&self, mine: &str) -> Vec<String> {
        let mut o: BTreeSet<String> = self
            .extraction
            .get(mine)
            .map(|m| m.keys().cloned().collect())
            .unwrap_or_default();
        if let Some(s) = self.stocks.get(&registre::mine(mine)) {
            o.extend(s.iter().filter(|(_, q)| **q > 1e-9).map(|(k, _)| k.clone()));
        }
        o.into_iter().collect()
    }

    /// Le débit d'État d'une mine (kg/h, tous objets).
    fn debit_mine(&self, mine: &str) -> f64 {
        self.extraction.get(mine).map_or(0.0, |m| m.values().sum())
    }

    /// Le stock d'État d'un objet d'une mine à l'instant `t` : ce qui est inscrit, plus ce que ses robots d'État ont
    /// extrait depuis (jusqu'à son plafond).
    pub fn stock_mine_objet(&self, d: &Donnees, mine: &str, objet: &str, t: i64) -> f64 {
        let Some((m, _, max)) = mines_etat(d).into_iter().find(|m| m.0.id == mine) else {
            return 0.0;
        };
        let tenu = self.stock(&registre::mine(&m.id), objet);
        let debit = self
            .extraction
            .get(mine)
            .and_then(|e| e.get(objet))
            .copied()
            .unwrap_or(0.0);
        let depuis = self.mines.get(&m.id).copied().unwrap_or(t);
        let extrait = debit * (t - depuis).max(0) as f64 / 3600.0;
        (tenu + extrait).min(max.max(tenu))
    }

    /// Le stock d'État d'une mine à l'instant `t` (kg, tous objets).
    pub fn stock_mine(&self, d: &Donnees, mine: &str, t: i64) -> f64 {
        self.objets_mine(mine)
            .iter()
            .map(|o| self.stock_mine_objet(d, mine, o, t) * d.poids_kg(o))
            .sum()
    }

    /// Inscrit ce que les robots d'État de la mine ont extrait jusqu'à `t`.
    fn extraire(&mut self, d: &Donnees, mine: &str, t: i64, bilan: &mut Bilan) {
        let lieu = registre::mine(mine);
        let objets = self.objets_mine(mine);
        let apres: Vec<(String, f64, f64)> = objets
            .into_iter()
            .map(|o| {
                let avant = self.stock(&lieu, &o);
                let apres = self.stock_mine_objet(d, mine, &o, t);
                (o, avant, apres)
            })
            .collect();
        self.mines.insert(mine.to_string(), t);
        for (objet, avant, apres) in apres {
            if apres > avant + 1e-9 {
                self.ajouter(&lieu, &objet, apres - avant);
                bilan.inscrire(
                    t,
                    Mouvement::new(
                        &objet,
                        apres - avant,
                        registre::sol(mine),
                        lieu.clone(),
                        Cause::Extraction,
                    )
                    .par("robots_etat"),
                );
            }
        }
    }

    /// Les lignes que les trains d'État occupent : (Superviseur, début, fin).
    pub fn occupations(&self) -> Vec<(usize, i64, i64)> {
        self.trains
            .iter()
            .filter_map(|t| t.trajet.as_ref())
            .flat_map(|j| {
                let (debut, fin) = (j.charge_le, j.fin());
                j.rangs().into_iter().map(move |k| (k, debut, fin))
            })
            .collect()
    }

    /// Les envois qui vont à `vers`, à quai ou dans un train.
    fn attendus(&self, vers: &str) -> usize {
        self.envois
            .iter()
            .filter(|e| e.vers == vers && (e.lieu == vers || e.lieu.starts_with("train:")))
            .count()
    }
}

/// D954 : les lignes que prennent les trains d'État à l'instant `t`, par rang de Superviseur.
pub fn lignes_prises(res: &ReseauEtat, t: i64) -> BTreeMap<usize, u32> {
    let mut prises = BTreeMap::new();
    for (k, debut, fin) in res.occupations() {
        if debut <= t && t < fin {
            *prises.entry(k).or_insert(0) += 1;
        }
    }
    prises
}

/// Le tronçon que roule le train `id` à l'instant `t` : d'où, vers où, son départ et son arrivée. Aucun s'il est en
/// gare (ou qu'il charge).
pub fn troncon(d: &Donnees, res: &ReseauEtat, id: u32, t: i64) -> Option<(Point, Point, i64, i64)> {
    let j = res.trains.iter().find(|x| x.id == id)?.trajet.as_ref()?;
    let i = j.heures.iter().rposition(|&h| h <= t)?;
    let (a, b) = (j.etapes.get(i)?, j.etapes.get(i + 1)?);
    Some((
        point_lieu(d, a)?,
        point_lieu(d, b)?,
        j.heures[i],
        j.heures[i + 1],
    ))
}

/// Les bastions dont un envoi est coincé à une gare hors service (ou à la Capitale hors service).
pub fn coinces(res: &ReseauEtat, hs: &dyn Fn(&str) -> bool) -> BTreeSet<usize> {
    res.envois
        .iter()
        .filter(|e| {
            e.livre_le.is_none() && !e.lieu.starts_with("train:") && hs(&structure(&e.lieu))
        })
        .filter_map(|e| e.bastion)
        .collect()
}

/// L'arrivée prévue d'un envoi au bastion, sans nouvelle panne ni attente.
pub fn arrivee_prevue(d: &Donnees, res: &ReseauEtat, e: &Envoi, instant: i64) -> i64 {
    let Some(point) = e
        .bastion
        .and_then(|b| d.carte.bastions.get(b))
        .map(|b| b.point)
    else {
        return instant;
    };
    let r = &d.front.logistique;
    if let Some(f) = e.livre_le {
        return f;
    }
    let livrer = |gare: &str| duree_etape(d, r, &structure(gare), LIVRER, point);
    if let Some(j) = res
        .trains
        .iter()
        .find(|t| registre::train(t.id) == e.lieu)
        .and_then(|t| t.trajet.as_ref())
    {
        return j.fin() + livrer(&e.vers);
    }
    let maintenant = instant.max(res.maj_le);
    if e.lieu == e.vers {
        return maintenant + livrer(&e.vers);
    }
    maintenant + duree_estimee(d, &e.lieu, point)
}

/// Fait passer le temps jusqu'à `a` : la Capitale envoie, les trains roulent, chargent et déchargent, les gares
/// livrent. Rend les envois arrivés aux bastions et les lignes du registre, dans l'ordre.
pub fn avancer(
    d: &Donnees,
    r: &ReglesLogistique,
    res: &mut ReseauEtat,
    a: i64,
    ctx: &Contexte,
) -> Bilan {
    let mut bilan = Bilan::default();
    res.completer_flotte(r);
    for (m, ..) in mines_etat(d) {
        res.mines.entry(m.id.clone()).or_insert(res.maj_le);
    }
    // D1156 : le décideur règle la Capitale et ses mines pour les bastions en service ; un nouveau débit des mines
    // part de maintenant (l'ancien est inscrit jusque-là).
    let plan = crate::capitale_production::planifier(d, ctx.en_service);
    let voulue = extraction_voulue(d, &plan);
    if voulue != res.extraction {
        for (m, ..) in mines_etat(d) {
            res.extraire(d, &m.id, res.maj_le, &mut bilan);
        }
        res.extraction = voulue;
    }
    // Q-TER10 : la dotation de départ de la Capitale, une seule fois : 3 jours de production.
    if !res.dote && ctx.en_service > 0 {
        for (objet, q) in [
            ("munitions", plan.munitions_kg_h * DOTATION_H),
            ("carburant", plan.carburant_kg_h * DOTATION_H),
        ] {
            res.ajouter(CAPITALE, objet, q);
            bilan.inscrire(
                res.maj_le,
                Mouvement::new(
                    objet,
                    q,
                    registre::CREATION.into(),
                    CAPITALE.into(),
                    Cause::DotationInitiale,
                ),
            );
        }
        res.dote = true;
    }
    res.production.capitale = plan.clone();
    if a <= res.maj_le {
        res.production.stock = res.stocks.get(CAPITALE).cloned().unwrap_or_default();
        return bilan;
    }
    if a - res.maj_le > r.rattrapage_s {
        res.maj_le = a - r.rattrapage_s;
        res.prochain_envoi = res.prochain_envoi.max(res.maj_le);
    }
    let mut t = res.maj_le;
    let mut fab_le = t;
    let mut fab = crate::capitale_production::Fabrication::default();
    let pas = r.pas_s.max(1);
    loop {
        // Ses bâtiments tournent sur son stock depuis le dernier pas ; le registre l'inscrit d'heure en heure.
        let mut capitale = res.stocks.remove(CAPITALE).unwrap_or_default();
        crate::capitale_production::produire(
            d,
            &plan,
            &mut capitale,
            t - fab_le,
            ctx.allure,
            &mut fab,
        );
        res.stocks.insert(CAPITALE.to_string(), capitale);
        if t.div_euclid(3600) != fab_le.div_euclid(3600) || t >= a {
            inscrire_fabrication(&mut fab, t, &mut bilan);
        }
        fab_le = t;
        envois_capitale(d, r, res, t, ctx, &mut bilan);
        pillages(res, t, &mut bilan);
        rouler(d, res, t, &mut bilan);
        let attente = livrer(d, r, res, t, ctx, &mut bilan);
        let (attend, reveil) = partir(d, r, res, t, ctx, &mut bilan);
        let attente = attente || attend;
        if t >= a {
            break;
        }
        // Le prochain moment où il se passe quelque chose.
        let mut suite = res.prochain_envoi.min(a);
        for tr in &res.trains {
            if let Some(j) = &tr.trajet {
                if let Some(&h) = j.heures.get(j.passe + 1) {
                    suite = suite.min(h);
                }
                if let Some(p) = j.pille_le {
                    suite = suite.min(p);
                }
            }
        }
        for e in &res.envois {
            if let Some(f) = e.livre_le {
                suite = suite.min(f);
            }
        }
        for (m, ..) in mines_etat(d) {
            let seuil = r.trains.minerai_depart_kg;
            let debit = res.debit_mine(&m.id);
            let stock = res.stock_mine(d, &m.id, t);
            if debit > 1e-9 && stock < seuil {
                suite = suite.min(t + ((seuil - stock) / debit * 3600.0).ceil().max(1.0) as i64);
            }
        }
        if let Some(q) = reveil {
            suite = suite.min(q);
        }
        if attente {
            suite = suite.min(t + pas);
        }
        // La fabrication s'inscrit au moins d'heure en heure.
        suite = suite.min((t.div_euclid(3600) + 1) * 3600);
        t = suite.max(t + 1).min(a);
    }
    // L'extraction d'État des mines, inscrite au plus une fois l'heure (et à chaque chargement).
    for (m, ..) in mines_etat(d) {
        if res.mines.get(&m.id).is_some_and(|&le| a - le >= 3600) {
            res.extraire(d, &m.id, a, &mut bilan);
        }
    }
    res.production.stock = res.stocks.get(CAPITALE).cloned().unwrap_or_default();
    res.maj_le = a;
    bilan
}

/// Q-TER10 : la dotation de départ de la Capitale, en heures de production. PROVISOIRE.
pub const DOTATION_H: f64 = 72.0;

/// D1156 : les entrées et les sorties des bâtiments de la Capitale, au registre.
fn inscrire_fabrication(
    fab: &mut crate::capitale_production::Fabrication,
    t: i64,
    bilan: &mut Bilan,
) {
    for ((bat, objet), q) in std::mem::take(&mut fab.entrees) {
        bilan.inscrire(
            t,
            Mouvement::new(
                &objet,
                q,
                CAPITALE.into(),
                registre::atelier(&bat),
                Cause::FabricationEntree,
            ),
        );
    }
    for ((bat, objet), q) in std::mem::take(&mut fab.sorties) {
        bilan.inscrire(
            t,
            Mouvement::new(
                &objet,
                q,
                registre::atelier(&bat),
                CAPITALE.into(),
                Cause::Fabrication,
            ),
        );
    }
}

/// La Capitale prépare ses envois pour les bastions, pris sur son stock (D1156 : plus de fabrication sans entrées) ;
/// s'il ne suffit pas, chacun en reçoit la même part.
fn envois_capitale(
    d: &Donnees,
    r: &ReglesLogistique,
    res: &mut ReseauEtat,
    t: i64,
    ctx: &Contexte,
    _bilan: &mut Bilan,
) {
    while res.prochain_envoi <= t {
        let quand = res.prochain_envoi;
        let demandes = (ctx.envoi)(quand);
        let voulu = |k: usize| {
            demandes
                .iter()
                .map(|x| if k == 0 { x.1 } else { x.2 })
                .sum::<f64>()
        };
        let part = |objet: &str, voulu: f64| {
            if voulu > 1e-9 {
                (res.stock(CAPITALE, objet) / voulu).clamp(0.0, 1.0)
            } else {
                1.0
            }
        };
        let (pm, pc) = (part("munitions", voulu(0)), part("carburant", voulu(1)));
        res.production.part_munitions = pm;
        res.production.part_carburant = pc;
        for (b, m, c) in demandes {
            let Some(point) = d.carte.bastions.get(b).map(|x| x.point) else {
                continue;
            };
            let contenu: BTreeMap<String, f64> = [("munitions", m * pm), ("carburant", c * pc)]
                .into_iter()
                .filter(|(_, q)| *q > 1e-9)
                .map(|(o, q)| (o.to_string(), q))
                .collect();
            if contenu.is_empty() {
                continue;
            }
            for (o, q) in &contenu {
                res.ajouter(CAPITALE, o, -q);
            }
            let vers = gare_du_bastion(d, point);
            res.deposer(CAPITALE, &vers, Some(b), contenu, None, quand);
        }
        res.prochain_envoi += r.lot_toutes_s.max(1);
    }
}

/// D958 : un train pillé perd sa cargaison à la rencontre.
fn pillages(res: &mut ReseauEtat, t: i64, bilan: &mut Bilan) {
    for k in 0..res.trains.len() {
        let id = res.trains[k].id;
        let Some(p) = res.trains[k]
            .trajet
            .as_ref()
            .and_then(|j| j.pille_le)
            .filter(|&p| p <= t)
        else {
            continue;
        };
        let lieu = registre::train(id);
        for e in res.envois.iter().filter(|e| e.lieu == lieu) {
            for (o, q) in &e.contenu {
                bilan.inscrire(
                    p,
                    Mouvement::new(
                        o,
                        *q,
                        lieu.clone(),
                        registre::PILLAGE.into(),
                        Cause::Pillage,
                    )
                    .par(format!("envoi:{}", e.id)),
                );
            }
        }
        res.envois.retain(|e| e.lieu != lieu);
        if let Some(j) = res.trains[k].trajet.as_mut() {
            j.pille_le = None;
        }
    }
}

/// Les trains passent leurs gares et arrivent : ils déchargent à la dernière.
fn rouler(d: &Donnees, res: &mut ReseauEtat, t: i64, bilan: &mut Bilan) {
    let _ = d;
    for k in 0..res.trains.len() {
        let id = res.trains[k].id;
        let lieu = registre::train(id);
        let Some(mut j) = res.trains[k].trajet.clone() else {
            continue;
        };
        let mut arrive = false;
        while j.passe + 1 < j.etapes.len() && j.heures[j.passe + 1] <= t {
            j.passe += 1;
            let ici = j.etapes[j.passe].clone();
            let quand = j.heures[j.passe];
            if j.passe + 1 < j.etapes.len() {
                // Il passe une gare : le registre le suit.
                for (o, q) in res.a_bord(id) {
                    bilan.inscrire(
                        quand,
                        Mouvement::new(&o, q, lieu.clone(), lieu.clone(), Cause::Passage)
                            .par(ici.clone()),
                    );
                }
                continue;
            }
            // Il arrive : il décharge.
            for e in res.envois.iter_mut().filter(|e| e.lieu == lieu) {
                for (o, q) in &e.contenu {
                    bilan.inscrire(
                        quand,
                        Mouvement::new(o, *q, lieu.clone(), ici.clone(), Cause::Dechargement)
                            .par(format!("envoi:{}", e.id)),
                    );
                }
                e.lieu = ici.clone();
            }
            // Ce qui va au stock de la Capitale y entre.
            let mut entre = Vec::new();
            res.envois.retain(|e| {
                let stock = e.bastion.is_none() && e.lieu == e.vers && e.lieu == CAPITALE;
                if stock {
                    entre.push(e.contenu.clone());
                }
                !stock
            });
            for contenu in entre {
                for (o, q) in contenu {
                    res.ajouter(CAPITALE, &o, q);
                }
            }
            res.trains[k].gare = ici;
            arrive = true;
            break;
        }
        res.trains[k].trajet = if arrive { None } else { Some(j) };
    }
}

/// Les gares livrent les bastions de leur région, un envoi à la fois. Rend vrai si l'une attend (hors service).
fn livrer(
    d: &Donnees,
    r: &ReglesLogistique,
    res: &mut ReseauEtat,
    t: i64,
    ctx: &Contexte,
    bilan: &mut Bilan,
) -> bool {
    let mut attente = false;
    let quais: BTreeSet<String> = res
        .envois
        .iter()
        .filter(|e| e.bastion.is_some() && e.lieu == e.vers)
        .map(|e| e.lieu.clone())
        .collect();
    for quai in quais {
        // Le convoi en route arrive.
        if let Some(i) = res
            .envois
            .iter()
            .position(|e| e.lieu == quai && e.livre_le.is_some_and(|f| f <= t))
        {
            let e = res.envois.remove(i);
            let b = e.bastion.unwrap_or_default();
            let fin = e.livre_le.unwrap_or(t);
            for (o, q) in &e.contenu {
                bilan.inscrire(
                    fin,
                    Mouvement::new(
                        o,
                        *q,
                        quai.clone(),
                        registre::bastion(b),
                        Cause::LivraisonBastion,
                    )
                    .par(format!("envoi:{}", e.id)),
                );
            }
            let q = |o: &str| e.contenu.get(o).copied().unwrap_or(0.0);
            bilan.arrivees.push(Arrivee {
                bastion: b,
                instant: fin,
                munitions_kg: q("munitions"),
                carburant_kg: q("carburant"),
                plaques: q("plaque"),
                livraison: e.livraison,
            });
        }
        if res
            .envois
            .iter()
            .any(|e| e.lieu == quai && e.livre_le.is_some())
        {
            continue;
        }
        let suivant = res
            .envois
            .iter()
            .enumerate()
            .filter(|(_, e)| e.lieu == quai && e.vers == quai && e.bastion.is_some())
            .min_by_key(|(_, e)| (e.depuis, e.id))
            .map(|(i, _)| i);
        let Some(i) = suivant else {
            continue;
        };
        if (ctx.hs)(&structure(&quai), t) {
            attente = true;
            continue;
        }
        let point = res.envois[i]
            .bastion
            .and_then(|b| d.carte.bastions.get(b))
            .map(|b| b.point);
        let duree = point.map_or(r.livraison_s, |p| {
            duree_etape(d, r, &structure(&quai), LIVRER, p)
        });
        res.envois[i].livre_le = Some(t + duree);
    }
    attente
}

/// Une demande de train : un chargement qui attend à une gare.
struct Demande {
    depuis: i64,
    quai: String,
    vers: String,
    mine: Option<String>,
}

/// Pourquoi un train ne part pas.
enum Echec {
    /// Pas de route ouverte : on réessaie au pas suivant.
    Route,
    /// Une ligne est prise : la première heure où elles seront toutes libres.
    Ligne(i64),
    /// Rien à charger pour l'instant (la gare d'arrivée est pleine) : un autre événement le débloquera.
    Rien,
}

/// Les trains libres partent : chargés là où un chargement les attend, ou à vide le chercher. Rend vrai si une
/// demande attend sans heure connue (gare hors service, pas de route), et l'heure où une ligne se libère.
fn partir(
    d: &Donnees,
    r: &ReglesLogistique,
    res: &mut ReseauEtat,
    t: i64,
    ctx: &Contexte,
    bilan: &mut Bilan,
) -> (bool, Option<i64>) {
    let mut demandes: Vec<Demande> = Vec::new();
    let mut vues: BTreeSet<(String, String)> = BTreeSet::new();
    let mut ordre: Vec<&Envoi> = res
        .envois
        .iter()
        .filter(|e| !e.lieu.starts_with("train:") && e.lieu != e.vers)
        .collect();
    ordre.sort_by_key(|e| (e.depuis, e.id));
    for e in ordre {
        if vues.insert((e.lieu.clone(), e.vers.clone())) {
            demandes.push(Demande {
                depuis: e.depuis,
                quai: e.lieu.clone(),
                vers: e.vers.clone(),
                mine: None,
            });
        }
    }
    // D1156 : un train de roche ne part que si la Capitale en manque (sous CIBLE_H heures de besoin, ce qui roule déjà
    // vers elle compris) : sinon la mine se remplit jusqu'à son plafond et ses robots s'arrêtent (« pas de réserve »).
    let plan = &res.production.capitale;
    let voulu_kg = (plan.roche_kg_h + plan.charbon_kg_h) * crate::capitale_production::CIBLE_H;
    let brut = [
        crate::capitale_production::ROCHE,
        crate::capitale_production::CHARBON,
    ];
    let kg_brut = |c: &BTreeMap<String, f64>| -> f64 {
        brut.iter()
            .map(|o| c.get(*o).copied().unwrap_or(0.0).max(0.0) * d.poids_kg(o))
            .sum()
    };
    let a_la_capitale = res.stocks.get(CAPITALE).map_or(0.0, kg_brut)
        + res
            .envois
            .iter()
            .filter(|e| e.vers == CAPITALE)
            .map(|e| kg_brut(&e.contenu))
            .sum::<f64>();
    let manque = a_la_capitale + 1e-6 < voulu_kg;
    for (m, gare, _) in mines_etat(d) {
        if manque && res.stock_mine(d, &m.id, t) + 1e-6 >= r.trains.minerai_depart_kg {
            demandes.push(Demande {
                depuis: t,
                quai: gare,
                vers: CAPITALE.to_string(),
                mine: Some(m.id.clone()),
            });
        }
    }
    // Le plus ancien d'abord.
    demandes.sort_by_key(|dem| dem.depuis);
    let mut attente = false;
    let mut reveil: Option<i64> = None;
    for dem in demandes {
        if (ctx.hs)(&structure(&dem.quai), t) {
            attente = true;
            continue;
        }
        // Un train vient déjà le chercher.
        let attendu = res.trains.iter().any(|tr| {
            tr.trajet
                .as_ref()
                .is_some_and(|j| j.vide && j.etapes.last() == Some(&dem.quai))
        });
        if attendu {
            continue;
        }
        let ici = res
            .trains
            .iter()
            .position(|tr| tr.trajet.is_none() && tr.gare == dem.quai);
        let parti = match ici {
            Some(k) => charger(d, r, res, k, &dem, t, ctx, bilan),
            None => {
                let mut libres: Vec<(i64, usize)> = res
                    .trains
                    .iter()
                    .enumerate()
                    .filter(|(_, tr)| tr.trajet.is_none())
                    .map(|(k, tr)| {
                        let p = (point_lieu(d, &tr.gare), point_lieu(d, &dem.quai));
                        let duree = match p {
                            (Some(a), Some(b)) => crate::fret::duree_points_s(d, a, b),
                            _ => i64::MAX,
                        };
                        (duree, k)
                    })
                    .collect();
                libres.sort_unstable();
                match libres.first() {
                    Some(&(_, k)) => lancer(d, r, res, k, &dem.quai, t, ctx, true),
                    // Aucun train libre : le prochain qui arrive le prendra.
                    None => Err(Echec::Rien),
                }
            }
        };
        match parti {
            Ok(()) | Err(Echec::Rien) => {}
            Err(Echec::Route) => attente = true,
            Err(Echec::Ligne(q)) => reveil = Some(reveil.map_or(q, |x| x.min(q))),
        }
    }
    (attente, reveil)
}

/// Le train `k` part de sa gare vers `vers` maintenant, si une route est ouverte et que chaque Superviseur de sa route
/// a une ligne libre pour tout son trajet.
#[allow(clippy::too_many_arguments)]
fn lancer(
    d: &Donnees,
    r: &ReglesLogistique,
    res: &mut ReseauEtat,
    k: usize,
    vers: &str,
    t: i64,
    ctx: &Contexte,
    vide: bool,
) -> Result<(), Echec> {
    let de = res.trains[k].gare.clone();
    let ouvert = |rang: usize| (ctx.places)(rang, t) > 0;
    let etapes = etapes(d, &de, vers, &ouvert).ok_or(Echec::Route)?;
    let depart = if vide { t } else { t + r.trains.chargement_s };
    let heures = heures(d, r, &etapes, depart);
    let j = Trajet {
        etapes,
        heures,
        charge_le: t,
        passe: 0,
        vide,
        pille_le: None,
    };
    let mut occupees: Vec<(usize, i64, i64)> = ctx.joueurs.to_vec();
    occupees.extend(res.occupations());
    let places = |rang: usize| (ctx.places)(rang, t);
    let quand = crate::lignes::premier_depart(t, j.fin() - t, &j.rangs(), &occupees, &places);
    if quand > t {
        return Err(Echec::Ligne(quand));
    }
    res.trains[k].trajet = Some(j);
    Ok(())
}

/// Le train `k`, à quai, charge ce qui attend pour `dem.vers` et part.
#[allow(clippy::too_many_arguments)]
fn charger(
    d: &Donnees,
    r: &ReglesLogistique,
    res: &mut ReseauEtat,
    k: usize,
    dem: &Demande,
    t: i64,
    ctx: &Contexte,
    bilan: &mut Bilan,
) -> Result<(), Echec> {
    let cap = capacite_kg(d);
    let id = res.trains[k].id;
    let lieu = registre::train(id);
    // Ce qu'il prend : la roche de la mine, ou les envois du quai pour la même gare, tant qu'ils tiennent dans ses
    // wagons et dans la gare d'arrivée.
    let mut pris: Vec<usize> = Vec::new();
    if dem.mine.is_none() {
        let mut place = if dem.vers == CAPITALE {
            usize::MAX
        } else {
            r.capacite_de(&dem.vers)
                .saturating_sub(res.attendus(&dem.vers))
        };
        let mut charge = 0.0;
        let mut ordre: Vec<usize> = (0..res.envois.len())
            .filter(|&i| res.envois[i].lieu == dem.quai && res.envois[i].vers == dem.vers)
            .collect();
        ordre.sort_by_key(|&i| (res.envois[i].depuis, res.envois[i].id));
        for i in ordre {
            let poids = kg(d, &res.envois[i].contenu);
            if place == 0 || (!pris.is_empty() && charge + poids > cap) {
                break;
            }
            charge += poids;
            place -= 1;
            pris.push(i);
        }
        if pris.is_empty() {
            return Err(Echec::Rien);
        }
    }
    lancer(d, r, res, k, &dem.vers, t, ctx, false)?;
    if let Some(mine) = &dem.mine {
        res.extraire(d, mine, t, bilan);
        // Ce que tient la mine pour l'État (roche, charbon), à la même part de chacun s'il n'entre pas tout.
        let stock = registre::mine(mine);
        let tenu: Vec<(String, f64)> = res
            .objets_mine(mine)
            .into_iter()
            .map(|o| {
                let q = res.stock(&stock, &o);
                (o, q)
            })
            .filter(|(_, q)| *q > 1e-9)
            .collect();
        let kg: f64 = tenu.iter().map(|(o, q)| q * d.poids_kg(o)).sum();
        let f = if kg > cap { cap / kg } else { 1.0 };
        let mut contenu = BTreeMap::new();
        for (objet, q) in tenu {
            let q = q * f;
            res.ajouter(&stock, &objet, -q);
            bilan.inscrire(
                t,
                Mouvement::new(&objet, q, stock.clone(), lieu.clone(), Cause::Chargement)
                    .par(dem.quai.clone()),
            );
            contenu.insert(objet, q);
        }
        res.deposer(&lieu, CAPITALE, None, contenu, None, t);
        return Ok(());
    }
    for i in pris {
        let e = &mut res.envois[i];
        for (o, q) in &e.contenu {
            bilan.inscrire(
                t,
                Mouvement::new(o, *q, e.lieu.clone(), lieu.clone(), Cause::Chargement)
                    .par(format!("envoi:{}", e.id)),
            );
        }
        e.lieu = lieu.clone();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    fn sans_panne() -> (impl Fn(&str, i64) -> bool, impl Fn(usize, i64) -> u32) {
        (|_: &str, _: i64| false, |_: usize, _: i64| 10)
    }

    fn bastion_loin(d: &Donnees) -> usize {
        (0..d.carte.bastions.len())
            .max_by_key(|&b| route_estimee(d, CAPITALE, d.carte.bastions[b].point).len())
            .unwrap()
    }

    /// Un envoi de la Capitale : chargé, de gare en gare par la route des courses, déchargé à la gare du bastion,
    /// livré par convoi ; le registre le suit et refait les stocks.
    #[test]
    fn un_envoi_va_de_la_capitale_au_bastion_en_train() {
        let d = donnees();
        let r = &d.front.logistique;
        let b = bastion_loin(d);
        let point = d.carte.bastions[b].point;
        let route = route_estimee(d, CAPITALE, point);
        assert!(route.len() >= 2, "{route:?}");
        assert_eq!(route[0], CAPITALE);
        assert!(route[1..].iter().all(|g| g.starts_with("gare:")));
        let mut res = ReseauEtat::neuf(r, 0);
        res.prochain_envoi = i64::MAX / 4;
        res.deposer(
            CAPITALE,
            &gare_du_bastion(d, point),
            Some(b),
            BTreeMap::from([("munitions".to_string(), 400.0)]),
            None,
            0,
        );
        let (hs, places) = sans_panne();
        let envoi = |_| Vec::new();
        let ctx = Contexte {
            hs: &hs,
            places: &places,
            joueurs: &[],
            envoi: &envoi,
            en_service: 0,
            allure: Default::default(),
        };
        let bilan = avancer(d, r, &mut res, 3 * 3600, &ctx);
        assert_eq!(bilan.arrivees.len(), 1, "{bilan:?}");
        assert_eq!(bilan.arrivees[0].instant, duree_estimee(d, CAPITALE, point));
        assert_eq!(bilan.arrivees[0].munitions_kg, 400.0);
        assert!(res.envois.is_empty());
        // Le registre : chargé à la Capitale, une ligne par gare passée, déchargé, livré.
        let causes: Vec<Cause> = bilan.registre.iter().map(|l| l.mouvement.cause).collect();
        assert_eq!(causes.first(), Some(&Cause::Chargement));
        assert_eq!(
            causes.iter().filter(|c| **c == Cause::Passage).count(),
            route.len() - 2
        );
        assert_eq!(
            causes[causes.len() - 2..],
            [Cause::Dechargement, Cause::LivraisonBastion]
        );
        // Les mêmes lignes refont les stocks : rien en route, rien à quai.
        let lignes: Vec<Mouvement> = bilan.registre.iter().map(|l| l.mouvement.clone()).collect();
        let mut avec_depot = vec![Mouvement::new(
            "munitions",
            400.0,
            registre::USINES.into(),
            CAPITALE.into(),
            Cause::Fabrication,
        )];
        avec_depot.extend(lignes);
        assert!(registre::bilan(&avec_depot)
            .values()
            .all(|q| q.abs() < 1e-9));
    }

    /// Un Superviseur sans ligne libre : le train attend que les trains des joueurs la rendent.
    #[test]
    fn un_train_attend_une_ligne_libre() {
        let d = donnees();
        let r = &d.front.logistique;
        let b = bastion_loin(d);
        let point = d.carte.bastions[b].point;
        let route = route_estimee(d, CAPITALE, point);
        let rang: usize = route[1].strip_prefix("gare:").unwrap().parse().unwrap();
        let mut res = ReseauEtat::neuf(r, 0);
        res.prochain_envoi = i64::MAX / 4;
        res.deposer(
            CAPITALE,
            route.last().unwrap(),
            Some(b),
            BTreeMap::from([("munitions".to_string(), 400.0)]),
            None,
            0,
        );
        let (hs, _) = sans_panne();
        let places = |k: usize, _: i64| if k == rang { 1 } else { 10 };
        let joueurs = [(rang, 0, 1_000)];
        let envoi = |_| Vec::new();
        let ctx = Contexte {
            hs: &hs,
            places: &places,
            joueurs: &joueurs,
            envoi: &envoi,
            en_service: 0,
            allure: Default::default(),
        };
        let bilan = avancer(d, r, &mut res, 20_000, &ctx);
        assert_eq!(bilan.arrivees.len(), 1);
        assert_eq!(
            bilan.arrivees[0].instant,
            1_000 + duree_estimee(d, CAPITALE, point)
        );
    }

    /// Une gare hors service garde ce qu'elle a : le bastion est coupé, puis livré quand elle revient.
    #[test]
    fn une_gare_en_panne_garde_ses_envois() {
        let d = donnees();
        let r = &d.front.logistique;
        let b = bastion_loin(d);
        let point = d.carte.bastions[b].point;
        let gare = gare_du_bastion(d, point);
        let mut res = ReseauEtat::neuf(r, 0);
        res.prochain_envoi = i64::MAX / 4;
        res.deposer(
            &gare,
            &gare,
            Some(b),
            BTreeMap::from([("carburant".to_string(), 200.0)]),
            Some(7),
            0,
        );
        let sup = structure(&gare);
        let hs = |id: &str, t: i64| id == sup && t < 10_000;
        let (_, places) = sans_panne();
        let envoi = |_| Vec::new();
        let ctx = Contexte {
            hs: &hs,
            places: &places,
            joueurs: &[],
            envoi: &envoi,
            en_service: 0,
            allure: Default::default(),
        };
        let bilan = avancer(d, r, &mut res, 9_000, &ctx);
        assert!(bilan.arrivees.is_empty());
        assert_eq!(coinces(&res, &|id| hs(id, 9_000)), BTreeSet::from([b]));
        let bilan = avancer(d, r, &mut res, 20_000, &ctx);
        assert_eq!(bilan.arrivees.len(), 1);
        assert_eq!(bilan.arrivees[0].livraison, Some(7));
        assert!(bilan.arrivees[0].instant >= 10_000 + r.livraison_s);
    }

    /// La Capitale envoie à chaque bastion en service, sur son stock (D1156 : sa dotation de départ) ; ses trains
    /// portent tout.
    #[test]
    fn la_capitale_envoie_par_ses_trains() {
        let d = donnees();
        let r = &d.front.logistique;
        let mut res = ReseauEtat::neuf(r, 0);
        let (hs, places) = sans_panne();
        let envoi = |_| vec![(0, 400.0, 200.0), (1, 400.0, 200.0)];
        let ctx = Contexte {
            hs: &hs,
            places: &places,
            joueurs: &[],
            envoi: &envoi,
            en_service: 2,
            allure: Default::default(),
        };
        let bilan = avancer(d, r, &mut res, 5 * 3600 + 1800, &ctx);
        assert_eq!(bilan.arrivees.len(), 10, "{:?}", bilan.arrivees);
        assert!(bilan.arrivees.iter().all(|a| a.munitions_kg == 400.0));
        assert!(bilan
            .registre
            .iter()
            .any(|l| l.mouvement.cause == Cause::DotationInitiale && l.mouvement.vers == CAPITALE));
        // Le contrôle : le registre refait ce que tient chaque lieu de l'État.
        let lignes: Vec<Mouvement> = bilan.registre.iter().map(|l| l.mouvement.clone()).collect();
        let compte = registre::bilan(&lignes);
        for ((lieu, objet), q) in res.stocks_tenus() {
            let c = compte
                .get(&(lieu.clone(), objet.clone()))
                .copied()
                .unwrap_or(0.0);
            assert!((q - c).abs() < 1e-6, "{lieu} {objet} : {q} ≠ {c}");
        }
        for ((lieu, objet), c) in compte {
            let q = res
                .stocks_tenus()
                .get(&(lieu.clone(), objet.clone()))
                .copied()
                .unwrap_or(0.0);
            assert!((q - c).abs() < 1e-6, "{lieu} {objet} : {q} ≠ {c}");
        }
        // Sans stock, elle n'envoie plus rien.
        res.stocks.remove(CAPITALE);
        let avant = res.envois.len();
        let sec = Contexte {
            en_service: 0,
            ..ctx
        };
        avancer(d, r, &mut res, 7 * 3600, &sec);
        assert!(res.envois.len() <= avant);
        assert_eq!(res.production.part_munitions, 0.0);
    }

    /// D1155, D1156 : les robots d'État d'une mine remplissent son stock d'État de ce qu'il faut à la Capitale pour ses
    /// bastions en service ; plein comme les wagons d'un train, un train vient le chercher à la gare de son Superviseur
    /// et le porte à la Capitale, qui en fait des munitions. Le registre le suit gare par gare et refait chaque stock.
    #[test]
    fn un_train_de_roche_va_de_la_mine_a_la_capitale() {
        let d = donnees();
        let seuil = d.front.logistique.trains.minerai_depart_kg;
        let r = &d.front.logistique;
        let mine = d.capitale.mines.iter().find(|m| !m.ferme).unwrap();
        let plan = crate::capitale_production::planifier(d, 7);
        let debit: f64 = extraction_voulue(d, &plan)[&mine.id].values().sum();
        assert!(debit > 0.0);
        let mut res = ReseauEtat::neuf(r, 0);
        res.prochain_envoi = i64::MAX / 4;
        let (hs, places) = sans_panne();
        let envoi = |_| Vec::new();
        let ctx = Contexte {
            hs: &hs,
            places: &places,
            joueurs: &[],
            envoi: &envoi,
            en_service: 7,
            allure: Default::default(),
        };
        // Assez d'heures pour que la mine remplisse un train, et qu'il aille et revienne.
        let plein = (seuil / debit * 3600.0).ceil() as i64;
        let mut registre_total = Vec::new();
        let mut t = 0;
        while t < plein + 4 * 3600 {
            t += 1_800;
            let bilan = avancer(d, r, &mut res, t, &ctx);
            registre_total.extend(bilan.registre);
        }
        // La route : chargé à la gare de la mine, passé par des gares, déchargé à la Capitale.
        let gare = gare_de_mine(d, mine).unwrap();
        let lignes: Vec<&Mouvement> = registre_total.iter().map(|l| &l.mouvement).collect();
        let arrive: f64 = lignes
            .iter()
            .filter(|m| m.cause == Cause::Dechargement && m.vers == CAPITALE)
            .map(|m| m.quantite * d.poids_kg(&m.objet))
            .sum();
        assert!(arrive >= seuil - 1e-6, "la Capitale a reçu {arrive} kg");
        // Elle l'a raffiné, puis en a fait des pièces.
        for (atelier, objet) in [
            ("raffinerie", "roche_brute"),
            ("fonderie", "ferrite"),
            ("faconneuse", "lingot_fer"),
        ] {
            assert!(
                lignes.iter().any(|m| m.cause == Cause::FabricationEntree
                    && m.vers == registre::atelier(atelier)
                    && m.objet == objet),
                "{atelier}"
            );
        }
        assert!(lignes
            .iter()
            .any(|m| m.cause == Cause::Extraction && m.vers == registre::mine(&mine.id)));
        let charge = lignes
            .iter()
            .find(|m| m.cause == Cause::Chargement && m.de == registre::mine(&mine.id))
            .expect("un chargement à la mine");
        assert_eq!(charge.reference.as_deref(), Some(gare.as_str()));
        let train = charge.vers.clone();
        assert!(lignes
            .iter()
            .any(|m| m.cause == Cause::Dechargement && m.de == train && m.vers == CAPITALE));
        let passages = route_estimee(d, &gare, d.carte.capitale)
            .len()
            .saturating_sub(2);
        assert!(
            lignes
                .iter()
                .filter(|m| m.cause == Cause::Passage && m.de == train)
                .count()
                >= passages
        );
        // Le contrôle : chaque stock de l'État vaut ce que le registre y laisse.
        let compte = registre::bilan(lignes.iter().copied());
        let tenus = res.stocks_tenus();
        for (cle, c) in &compte {
            let q = tenus.get(cle).copied().unwrap_or(0.0);
            assert!((q - c).abs() < 1e-6, "{cle:?} : {q} ≠ {c}");
        }
        for (cle, q) in &tenus {
            let c = compte.get(cle).copied().unwrap_or(0.0);
            assert!((q - c).abs() < 1e-6, "{cle:?} : {q} ≠ {c}");
        }
        // Sans bastion en service, ni extraction ni train de roche.
        let mut res = ReseauEtat::neuf(r, 0);
        res.prochain_envoi = i64::MAX / 4;
        let rien = Contexte {
            en_service: 0,
            ..ctx
        };
        let bilan = avancer(d, r, &mut res, 7 * 24 * 3600, &rien);
        assert!(bilan.registre.is_empty());
    }

    /// D958 : un train pillé perd sa cargaison à la rencontre ; le registre l'inscrit.
    #[test]
    fn un_train_pille_perd_sa_cargaison() {
        let d = donnees();
        let r = &d.front.logistique;
        let b = bastion_loin(d);
        let point = d.carte.bastions[b].point;
        let mut res = ReseauEtat::neuf(r, 0);
        res.prochain_envoi = i64::MAX / 4;
        res.deposer(
            CAPITALE,
            &gare_du_bastion(d, point),
            Some(b),
            BTreeMap::from([("munitions".to_string(), 400.0)]),
            None,
            0,
        );
        let (hs, places) = sans_panne();
        let envoi = |_| Vec::new();
        let ctx = Contexte {
            hs: &hs,
            places: &places,
            joueurs: &[],
            envoi: &envoi,
            en_service: 0,
            allure: Default::default(),
        };
        let depart = r.trains.chargement_s + 1;
        avancer(d, r, &mut res, depart, &ctx);
        let train = res.trains.iter().find(|t| t.trajet.is_some()).unwrap().id;
        let (_, _, de, a) = troncon(d, &res, train, depart).expect("en route");
        assert!(de <= depart && depart < a);
        assert_eq!(res.a_bord(train)["munitions"], 400.0);
        res.trains
            .iter_mut()
            .find(|t| t.id == train)
            .unwrap()
            .trajet
            .as_mut()
            .unwrap()
            .pille_le = Some(depart + 5);
        let bilan = avancer(d, r, &mut res, 20_000, &ctx);
        assert!(bilan.arrivees.is_empty());
        assert!(res.envois.is_empty());
        assert!(bilan
            .registre
            .iter()
            .any(|l| l.mouvement.cause == Cause::Pillage && l.mouvement.quantite == 400.0));
    }
}
