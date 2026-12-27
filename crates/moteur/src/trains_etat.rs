//! D1155 (lot T2, PLAN-ECONOMIE-TERRAN § 3.3 ; Preda, 17/12 : « les produits vont aux bastions par trains, qui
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
//! - **Les envois** : ce que la Capitale envoie à un bastion, pris sur son stock (D1156), ce qu'un colon dépose à une
//!   gare (D862). Un train charge à une gare les envois qui vont au même endroit, tant qu'ils tiennent dans ses wagons.
//! - **La Capitale** (D1157) : ses ateliers ([`crate::capitale_production`]) tirent sa roche du sol et en font ce
//!   qu'elle envoie ; ses niveaux partent sous le besoin et se développent. Les mines de la carte ne la livrent plus :
//!   leur état règle sa productivité.
//! - **Le registre** : chaque fabrication, dépôt, chargement, passage en gare, déchargement, livraison et pillage est
//!   une ligne ([`crate::registre`]). Le stock tenu de chaque lieu de l'État ([`ReseauEtat::stocks_tenus`]) vaut ce
//!   que ses lignes y laissent.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::{Donnees, Point};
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
    /// D1165 (D1164) : le rayon où une base voit passer un train d'État (unités) ; ses véhicules voient au leur.
    pub detection_base_u: f64,
}

/// D1165 (D1164, Preda : « ils sont visibles par tout véhicule ou base dans son champ de détection ») : un colon voit
/// un train d'État de sa planète, au point `train`, quand il passe à `detection_base_u` de sa base, ou dans le rayon de
/// détection d'une de ses flottes restée sur la planète (pas en saut).
pub fn en_vue(d: &Donnees, etat: &crate::etat::EtatBase, train: Point, instant: i64) -> bool {
    // D1337 : le Radar de la colonie élargit ce rayon.
    if distance(etat.position(d), train) <= etat.rayon_vue_u(d) {
        return true;
    }
    etat.flottes.iter().any(|f| {
        let rayon = crate::veille::detection_u(d, etat, f);
        !f.vaisseaux.is_empty()
            && f.saut.is_none()
            && rayon > 0.0
            && distance(f.position_a(instant), train) <= rayon
    })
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
    /// D1305 : la Métropole qu'il ravitaille (`metropole:<ville>`) : de sa gare (`vers`), un convoi routier l'y porte.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ville: Option<String>,
    /// D1305 : parti d'une Métropole (`lieu`), le convoi routier le porte à cette gare (à `livre_le`) ; de là, un train
    /// le mène à `vers` (la Capitale).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relais: Option<String>,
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
    /// D1156 (Q-TER10) : la Capitale a reçu sa dotation de départ (sa réserve, D1157), une seule fois.
    #[serde(default)]
    pub dote: bool,
    /// D1157 : les niveaux de ses ateliers (vides tant qu'elle n'a pas de bastion à servir), et quand elle a gagné son
    /// dernier niveau.
    #[serde(default)]
    pub niveaux: crate::capitale_production::Niveaux,
    #[serde(default)]
    pub developpe_le: i64,
    /// D1160 (lot T6) : jusqu'où les Superviseurs ont posé les plaques de leur gare (0 : leurs gares n'ont pas encore reçu
    /// leur dotation).
    #[serde(default)]
    pub soigne_le: i64,
    /// D1166 : jusqu'où la Capitale a posé ses plaques sur ses infrastructures abîmées (0 : pas encore commencé).
    #[serde(default)]
    pub infras_soignees_le: i64,
    /// D1167 : les robots ouvriers du Chantier de chaque structure d'État (`superviseur:2`, `metropole:x`, `capitale`,
    /// `infra:<id>` ; ceux des bastions sont dans leur état) ; aucun dit : `robots_depart`.
    #[serde(default)]
    pub robots: BTreeMap<String, u32>,
    /// D1301 : la gestion des structures à Chantier (leur Dépôt de robots, leur gérant), par structure.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub gestions: BTreeMap<String, crate::gestion_structures::GestionStructure>,
    /// D1460 : jusqu'où les garnisons des villes ont mangé.
    #[serde(default)]
    pub vivres_le: i64,
    /// D1169 : ses flottes de Réparateurs (en route, au travail, sur le retour).
    #[serde(default)]
    pub reparateurs: Vec<crate::reparateurs_etat::FlotteReparatrice>,
    /// D1161 (lot T7) : ses besoins du jour, publiés pour les colons, et la période où ils ont été choisis.
    #[serde(default)]
    pub besoins: Vec<crate::decideur_etat::BesoinCapitale>,
    #[serde(default)]
    pub besoins_periode: Option<i64>,
    /// La dernière répartition de la production de la Capitale (D864), pour la page des usines.
    #[serde(default)]
    pub production: Production,
    /// D1859 : ses marchandises dans les trains des Logistics, jusqu'à leur livraison.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fret: Vec<crate::tournees::FretColon>,
    /// Les stocks de l'État hors des gares et des trains : la Capitale. Le serveur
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
    /// D1158 : les tourelles de garnison.
    pub tourelles: f64,
    /// D1159 : les escouades de Prédaciens.
    pub escouades: f64,
    /// D1168 : les robots ouvriers de son Chantier.
    pub robots: f64,
    pub livraison: Option<i64>,
}

/// D1158 : ce que la Capitale veut envoyer à un bastion : (bastion, objet → quantité).
pub type DemandeEnvoi = (usize, BTreeMap<String, f64>);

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
    pub(crate) fn inscrire(&mut self, instant: i64, mouvement: Mouvement) {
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
    /// Ce que la Capitale envoie à cet instant, les plus pressés d'abord ; D1156 : pris sur son stock ; D1158 : munitions,
    /// carburant, plaques et tourelles de garnison, ce qui manque au bastion.
    pub envoi: &'a dyn Fn(i64) -> Vec<DemandeEnvoi>,
    /// D1160 : les plaques que la Capitale envoie aux gares des Superviseurs, pour leurs réparations : (rang, plaques).
    pub gares: &'a dyn Fn(i64) -> Vec<(usize, f64)>,
    /// D1156 : les bastions en service, pour lesquels la Capitale travaille.
    pub en_service: usize,
    /// D1156, D1157 : l'allure de ses ateliers (son état, son courant, ses chantiers, les infrastructures de la carte).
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
            ville: None,
            relais: None,
        });
        self.prochain_id
    }

    /// D1305 : la Capitale envoie `contenu` (pris sur son stock) à la Métropole `ville` : un train jusqu'à la gare la
    /// plus proche, puis un convoi routier. Rend le numéro de l'envoi.
    pub fn envoyer_ville(
        &mut self,
        d: &Donnees,
        ville: &str,
        contenu: BTreeMap<String, f64>,
        instant: i64,
    ) -> Option<u64> {
        let point = crate::logistique::point(d, ville)?;
        for (o, q) in &contenu {
            self.ajouter(CAPITALE, o, -q);
        }
        let gare = gare_du_bastion(d, point);
        let id = self.deposer(CAPITALE, &gare, None, contenu, None, instant);
        if let Some(e) = self.envois.iter_mut().find(|e| e.id == id) {
            e.ville = Some(ville.to_string());
        }
        Some(id)
    }

    /// D1305 : la Métropole `ville` renvoie `contenu` (pris sur son stock) à la Capitale : un convoi routier jusqu'à la
    /// gare la plus proche, puis un train.
    pub fn renvoyer_ville(
        &mut self,
        d: &Donnees,
        ville: &str,
        contenu: BTreeMap<String, f64>,
        instant: i64,
    ) -> Option<u64> {
        let point = crate::logistique::point(d, ville)?;
        for (o, q) in &contenu {
            self.ajouter(ville, o, -q);
        }
        let gare = gare_du_bastion(d, point);
        let convoi = crate::logistique::duree_etape(
            d,
            &d.front.logistique,
            &structure(&gare),
            crate::logistique::LIVRER,
            point,
        );
        let id = self.deposer(ville, CAPITALE, None, contenu, None, instant);
        if let Some(e) = self.envois.iter_mut().find(|e| e.id == id) {
            e.relais = Some(gare);
            e.livre_le = Some(instant + convoi);
        }
        Some(id)
    }

    /// D1305 : ce qui est en route vers la Métropole `ville` (objet → quantité).
    pub fn en_route_vers(&self, ville: &str) -> BTreeMap<String, f64> {
        let mut tout = BTreeMap::new();
        for e in self
            .envois
            .iter()
            .filter(|e| e.ville.as_deref() == Some(ville))
        {
            for (o, q) in &e.contenu {
                *tout.entry(o.clone()).or_insert(0.0) += q;
            }
        }
        tout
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

    /// Ce que tient chaque lieu de l'État, `(lieu, objet)` → quantité : le stock de la Capitale, plus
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

    /// D1167 : les robots ouvriers du Chantier de la structure `id` (aucun dit : `robots_depart`).
    pub fn robots_de(&self, d: &Donnees, id: &str) -> u32 {
        self.robots
            .get(id)
            .copied()
            .unwrap_or(d.front.chantier.robots_depart)
    }

    pub(crate) fn stock(&self, lieu: &str, objet: &str) -> f64 {
        self.stocks
            .get(lieu)
            .and_then(|s| s.get(objet))
            .copied()
            .unwrap_or(0.0)
    }

    pub(crate) fn ajouter(&mut self, lieu: &str, objet: &str, q: f64) {
        *self
            .stocks
            .entry(lieu.to_string())
            .or_default()
            .entry(objet.to_string())
            .or_insert(0.0) += q;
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
    let plan = capitale(d, res, ctx, a, &mut bilan);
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
            &ctx.allure,
            &mut fab,
        );
        res.stocks.insert(CAPITALE.to_string(), capitale);
        if t.div_euclid(3600) != fab_le.div_euclid(3600) || t >= a {
            inscrire_fabrication(&mut fab, t, &mut bilan);
        }
        fab_le = t;
        envois_capitale(d, r, res, t, ctx, &mut bilan);
        pillages(res, t, &mut bilan);
        crate::tournees::decharger(res, t, &mut bilan);
        rouler(d, res, t, &mut bilan);
        let attente = livrer(d, r, res, t, ctx, &mut bilan);
        convoyer_villes(d, r, res, t, &mut bilan);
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
        for f in &res.fret {
            suite = suite.min(f.arrive_le);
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
    res.production.stock = res.stocks.get(CAPITALE).cloned().unwrap_or_default();
    res.maj_le = a;
    bilan
}

/// D1157 : la Capitale pour ses bastions en service : ses niveaux de départ (la première fois), son développement (un
/// niveau toutes les `developpement_s` jusqu'à `a`), sa dotation unique (sa réserve, Q-TER10) ; rend ce qu'elle est.
fn capitale(
    d: &Donnees,
    res: &mut ReseauEtat,
    ctx: &Contexte,
    a: i64,
    bilan: &mut Bilan,
) -> crate::capitale_production::PlanCapitale {
    use crate::capitale_production as cp;
    let regles = &d.capitale.ateliers_capitale;
    let b = cp::besoins(d, ctx.en_service);
    if ctx.en_service > 0 && res.niveaux.is_empty() {
        res.niveaux = cp::niveaux_depart(d, &b);
        res.developpe_le = res.maj_le;
    }
    let pas = regles.developpement_s.max(1);
    let mut prochain = None;
    if !res.niveaux.is_empty() {
        while res.developpe_le + pas <= a {
            res.developpe_le += pas;
            cp::developper(d, &b, &mut res.niveaux);
        }
        // L'atelier qui aura son prochain niveau : celui qu'elle développerait maintenant.
        let mut essai = res.niveaux.clone();
        prochain = cp::developper(d, &b, &mut essai);
    }
    if !res.dote && ctx.en_service > 0 {
        // D1159 : et ses premiers habitants.
        let habitants = (
            regles.population.habitant.clone(),
            regles.population.habitants_depart,
        );
        for (objet, q) in cp::reserves(d, &b, regles.reserve_h)
            .into_iter()
            .chain([habitants])
        {
            if q <= 1e-9 {
                continue;
            }
            res.ajouter(CAPITALE, &objet, q);
            bilan.inscrire(
                res.maj_le,
                Mouvement::new(
                    &objet,
                    q,
                    registre::CREATION.into(),
                    CAPITALE.into(),
                    Cause::DotationInitiale,
                ),
            );
        }
        res.dote = true;
    }
    let mut plan = cp::planifier(d, &b, &res.niveaux, &ctx.allure);
    // D1306 (Q-K306) : sa Caserne forme aussi de quoi remplacer les escouades mortes de ses villes (sa réserve visée
    // en compte autant de plus, moins celles déjà en route vers elles).
    let manque = escouades_manquantes_villes(d, res);
    if manque > 0.0 && plan.reserve_h > 0.0 {
        plan.besoins.escouades_h += manque / plan.reserve_h;
        plan.population.escouades_h += manque / plan.reserve_h;
    }
    // D1159 : pas de naissances avant ses premiers habitants (sa dotation, avec ses premiers bastions en service).
    if !res.dote {
        plan.population.naissances_h = 0.0;
    }
    plan.prochain_le = if prochain.is_some() {
        res.developpe_le + pas
    } else {
        0
    };
    plan.prochain = prochain;
    res.production.capitale = plan.clone();
    plan
}

/// D1156 : les entrées et les sorties des bâtiments de la Capitale, au registre.
fn inscrire_fabrication(
    fab: &mut crate::capitale_production::Fabrication,
    t: i64,
    bilan: &mut Bilan,
) {
    use crate::capitale_production::EXPORT;
    for ((bat, objet), q) in std::mem::take(&mut fab.entrees) {
        // Ce qui dépasse sa réserve part aux Métropoles.
        let (vers, cause) = if bat == EXPORT {
            (EXPORT.to_string(), Cause::Export)
        } else {
            (registre::atelier(&bat), Cause::FabricationEntree)
        };
        bilan.inscrire(t, Mouvement::new(&objet, q, CAPITALE.into(), vers, cause));
    }
    for ((bat, objet), q) in std::mem::take(&mut fab.sorties) {
        // D1157 : la Foreuse tire sa roche du sol.
        let (de, cause) = if bat == "foreuse" {
            (registre::sol(CAPITALE), Cause::Extraction)
        } else {
            (registre::atelier(&bat), Cause::Fabrication)
        };
        bilan.inscrire(t, Mouvement::new(&objet, q, de, CAPITALE.into(), cause));
    }
    // Ses sous-produits (teidite, cuprite, scories…) ne passent pas par son stock : vendus aux Métropoles.
    for ((bat, objet), q) in std::mem::take(&mut fab.exportees) {
        bilan.inscrire(
            t,
            Mouvement::new(
                &objet,
                q,
                registre::atelier(&bat),
                EXPORT.into(),
                Cause::Export,
            ),
        );
    }
}

/// La Capitale prépare ses envois pour les bastions, pris sur son stock (D1156). D1157 : « une petite marge quand c'est
/// possible » : chacun porte `marge_pct` % de plus tant qu'elle garde `reserve_min_h` heures de réserve ; s'il ne
/// suffit pas, elle sert d'abord à plein les plus pressés (dans l'ordre que donne le serveur) : elle focalise.
fn envois_capitale(
    d: &Donnees,
    r: &ReglesLogistique,
    res: &mut ReseauEtat,
    t: i64,
    ctx: &Contexte,
    _bilan: &mut Bilan,
) {
    let regles = &d.capitale.ateliers_capitale;
    while res.prochain_envoi <= t {
        let quand = res.prochain_envoi;
        let demandes = (ctx.envoi)(quand);
        let b = res.production.capitale.besoins.clone();
        // Ce qu'il en faut par heure à ses bastions (pour garder sa réserve avant la marge).
        let flux = |objet: &str| match objet {
            "munitions_normale" => b.munitions_kg_h,
            "carburant" => b.carburant_kg_h,
            "plaque" => b.plaques_bastions_h,
            o if o == regles.tourelle => b.tourelles_h,
            o if o == regles.population.escouade => b.escouades_h,
            _ => 0.0,
        };
        // Les tourelles et les escouades vont une à une, sans marge.
        let a_l_unite = |o: &str| o == regles.tourelle || o == regles.population.escouade;
        let mut objets: Vec<String> = demandes.iter().flat_map(|x| x.1.keys().cloned()).collect();
        objets.sort();
        objets.dedup();
        let mut reste: BTreeMap<String, f64> = BTreeMap::new();
        let mut facteur: BTreeMap<String, f64> = BTreeMap::new();
        let mut parts: BTreeMap<String, f64> = BTreeMap::new();
        for objet in &objets {
            let voulu: f64 = demandes.iter().filter_map(|x| x.1.get(objet)).sum();
            let stock = res.stock(CAPITALE, objet).max(0.0);
            let garde = flux(objet) * regles.reserve_min_h;
            // Pas de marge sur les tourelles ni les escouades.
            let marge = if a_l_unite(objet) {
                1.0
            } else {
                1.0 + regles.marge_pct / 100.0
            };
            let k = if stock - voulu * marge >= garde {
                marge
            } else {
                1.0
            };
            facteur.insert(objet.clone(), k);
            reste.insert(objet.clone(), stock);
            parts.insert(
                objet.clone(),
                if voulu > 1e-9 {
                    (stock / voulu).min(1.0)
                } else {
                    1.0
                },
            );
        }
        let part = |o: &str| parts.get(o).copied().unwrap_or(1.0);
        res.production.part_munitions = part("munitions_normale");
        res.production.part_carburant = part("carburant");
        // D1161 : priorité aux réparations : les gares des Superviseurs avant les bastions.
        let gares_d_abord = ctx.allure.priorite == crate::decideur_etat::Priorite::Reparations;
        if gares_d_abord {
            servir_gares(res, &mut reste, (ctx.gares)(quand), quand);
        }
        for (bastion, voulu) in demandes {
            let Some(point) = d.carte.bastions.get(bastion).map(|x| x.point) else {
                continue;
            };
            let mut contenu = BTreeMap::new();
            for (objet, v) in voulu {
                let dispo = reste.get(&objet).copied().unwrap_or(0.0);
                let mut q = (v * facteur.get(&objet).copied().unwrap_or(1.0)).min(dispo);
                if a_l_unite(&objet) {
                    q = q.floor();
                }
                if q > 1e-9 {
                    reste.insert(objet.clone(), dispo - q);
                    contenu.insert(objet, q);
                }
            }
            if contenu.is_empty() {
                continue;
            }
            for (o, q) in &contenu {
                res.ajouter(CAPITALE, o, -q);
            }
            let vers = gare_du_bastion(d, point);
            res.deposer(CAPITALE, &vers, Some(bastion), contenu, None, quand);
        }
        // D1160 : les plaques des gares des Superviseurs, sur ce qui reste après les bastions.
        if !gares_d_abord {
            servir_gares(res, &mut reste, (ctx.gares)(quand), quand);
        }
        // D1305 : les villes sans gérant reçoivent de nouvelles escouades à la place de leurs mortes.
        remplacer_escouades_villes(d, res, quand);
        res.prochain_envoi += r.lot_toutes_s.max(1);
    }
}

/// D1306 : les escouades mortes de ses villes, moins celles en route vers elles.
pub fn escouades_manquantes_villes(d: &Donnees, res: &ReseauEtat) -> f64 {
    let escouade = &d.capitale.ateliers_capitale.population.escouade;
    crate::gestion_structures::structures(d)
        .into_iter()
        .filter(|id| crate::gestion_structures::est_ville(id))
        .map(|id| {
            let route = res.en_route_vers(&id).get(escouade).copied().unwrap_or(0.0);
            (res.gestion(&id).perdues().ceil() - route).max(0.0)
        })
        .sum()
}

/// D1305 : en automatique, la Capitale remplace les escouades mortes de ses villes par de nouvelles, prises sur son
/// stock : les siennes rejoignent aussitôt sa Caserne, celles d'une Métropole partent par train et convoi. D1406 :
/// une ville gérée aussi.
fn remplacer_escouades_villes(d: &Donnees, res: &mut ReseauEtat, t: i64) {
    let escouade = d.capitale.ateliers_capitale.population.escouade.clone();
    let villes: Vec<String> = crate::gestion_structures::structures(d)
        .into_iter()
        .filter(|id| crate::gestion_structures::est_ville(id))
        .collect();
    // D1406 : même une ville gérée à la main reçoit ses nouvelles escouades (elles s'installent).
    for ville in villes {
        let mortes = res.gestion(&ville).escouades_perdues.ceil();
        let en_route = res
            .en_route_vers(&ville)
            .get(&escouade)
            .copied()
            .unwrap_or(0.0);
        let q = (mortes - en_route)
            .min(res.stock(CAPITALE, &escouade))
            .floor();
        if q < 1.0 {
            continue;
        }
        if ville == CAPITALE {
            res.ajouter(CAPITALE, &escouade, -q);
            let reste = res.recevoir_escouades_ville(d, &ville, q, t);
            res.ajouter(CAPITALE, &escouade, reste);
        } else {
            res.envoyer_ville(d, &ville, BTreeMap::from([(escouade.clone(), q)]), t);
        }
    }
}

/// D1160 : la Capitale envoie aux gares des Superviseurs les plaques demandées, sur ce qui lui reste (`reste` : ce
/// que le lot n'a pas encore pris).
fn servir_gares(
    res: &mut ReseauEtat,
    reste: &mut BTreeMap<String, f64>,
    demandes: Vec<(usize, f64)>,
    quand: i64,
) {
    for (k, voulu) in demandes {
        let dispo = reste
            .get("plaque")
            .copied()
            .unwrap_or_else(|| res.stock(CAPITALE, "plaque"));
        let q = voulu.min(dispo).max(0.0);
        if q <= 1e-9 {
            continue;
        }
        reste.insert("plaque".to_string(), dispo - q);
        res.ajouter(CAPITALE, "plaque", -q);
        let gare = registre::gare(k);
        res.deposer(
            CAPITALE,
            &gare,
            None,
            BTreeMap::from([("plaque".to_string(), q)]),
            None,
            quand,
        );
    }
}

/// D1160 (lot T6) : les Superviseurs posent les plaques de leur gare pour se réparer, du dernier passage à `instant`.
/// Au premier passage, chaque gare reçoit sa dotation (de quoi reprendre `plaques_reserve_pct` points). `coups` : ceux de
/// chaque structure, par rang (les soins s'y ajoutent) ; `prise` : un Superviseur pris par l'Essaim ne se répare pas.
/// Rend les soins (rang, soin) à garder, et les lignes du registre.
pub fn reparer_superviseurs(
    d: &Donnees,
    res: &mut ReseauEtat,
    coups: &mut [Vec<crate::superviseurs::Coup>],
    regles: &dyn Fn(usize) -> crate::superviseurs::ReglesSuperviseurs,
    prise: &dyn Fn(usize) -> bool,
    instant: i64,
) -> (Vec<(usize, crate::superviseurs::Coup)>, Vec<Inscription>) {
    let mut soins = Vec::new();
    let mut bilan = Bilan::default();
    let n = d.carte.superviseurs.len();
    if res.soigne_le <= 0 {
        for k in 0..n {
            let r = regles(k);
            let q = r.plaques_reserve_pct * r.plaques_par_pct;
            if r.plaques_par_pct > 0.0 && q > 1e-9 {
                res.ajouter(&registre::gare(k), "plaque", q);
                bilan.inscrire(
                    instant,
                    Mouvement::new(
                        "plaque",
                        q,
                        registre::CREATION.into(),
                        registre::gare(k),
                        Cause::DotationInitiale,
                    ),
                );
            }
        }
        res.soigne_le = instant;
        return (soins, bilan.registre);
    }
    // D1167 : les robots du Chantier de chaque structure posent ses plaques : sa gare pour un Superviseur, le stock de la
    // Capitale pour les Métropoles et la Capitale.
    let structures = crate::superviseurs::structures(d);
    let robot_pct_h = d.front.chantier.robot_pct_h;
    let rr = &d.capitale.ateliers_capitale.reparateurs;
    for k in 0..structures.len().min(coups.len()) {
        let id = &structures[k].0;
        if prise(k) {
            // D1169 : ses Réparateurs repartent.
            for f in res.reparateurs.iter_mut().filter(|f| &f.cible == id) {
                crate::reparateurs_etat::rappeler(d, f, instant, &mut bilan);
            }
            continue;
        }
        let source = if k < n {
            registre::gare(k)
        } else {
            registre::CAPITALE.to_string()
        };
        let dispo = res.stock(&source, "plaque");
        let robots = f64::from(res.robots_de(d, id));
        let (faits, posees) = crate::superviseurs::soigner(
            &regles(k),
            &coups[k],
            (res.soigne_le, instant),
            dispo,
            robots * robot_pct_h,
        );
        if posees > 1e-9 {
            res.ajouter(&source, "plaque", -posees);
            bilan.inscrire(
                instant,
                Mouvement::new(
                    "plaque",
                    posees,
                    source.clone(),
                    format!("reparation:{id}"),
                    Cause::Reparation,
                ),
            );
        }
        for c in faits {
            coups[k].push(c);
            soins.push((k, c));
        }
        // D1169 : les Réparateurs de l'État au travail posent les plaques de leur soute.
        for f in res
            .reparateurs
            .iter_mut()
            .filter(|f| &f.cible == id && f.au_travail(instant))
        {
            let depuis = res.soigne_le.max(f.travail_le).max(f.arrive_le);
            let fin = instant.min(depuis.saturating_add(f.secondes_possibles(d, rr) as i64));
            let (faits, posees) = crate::superviseurs::soigner(
                &regles(k),
                &coups[k],
                (depuis, fin),
                f.plaques,
                f64::from(f.robots(rr)) * robot_pct_h,
            );
            for c in faits {
                coups[k].push(c);
                soins.push((k, c));
            }
            let pct = crate::superviseurs::etat(&regles(k), &coups[k], fin).pct;
            crate::reparateurs_etat::travailler(d, f, posees, fin, pct, &mut bilan);
        }
    }
    res.soigne_le = res.soigne_le.max(instant);
    (soins, bilan.registre)
}

/// D1166 (D1164) : la Capitale pose ses plaques sur ses infrastructures abîmées, de la dernière fois à `instant`, en
/// gardant `garde` plaques (pour le front) ; les plus abîmées d'abord. Rend leurs soins et les lignes du registre.
pub fn reparer_infrastructures(
    d: &Donnees,
    res: &mut ReseauEtat,
    coups: &mut BTreeMap<String, Vec<crate::superviseurs::Coup>>,
    garde: f64,
    instant: i64,
) -> (Vec<(String, crate::superviseurs::Coup)>, Vec<Inscription>) {
    let mut soins = Vec::new();
    let mut bilan = Bilan::default();
    let depuis = if res.infras_soignees_le <= 0 {
        instant
    } else {
        res.infras_soignees_le
    };
    let mut ordre: Vec<(String, f64)> = crate::infrastructures::attaquables(d)
        .map(|m| {
            let c = coups.get(&m.id).map_or(&[][..], Vec::as_slice);
            (
                m.id.clone(),
                crate::infrastructures::etat(&d.front.chantier, c, depuis),
            )
        })
        .filter(|(id, pct)| {
            *pct < 100.0 - 1e-9
                || res
                    .reparateurs
                    .iter()
                    .any(|f| f.cible == crate::infrastructures::cible(id))
        })
        .collect();
    ordre.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
    let rr = &d.capitale.ateliers_capitale.reparateurs;
    for (id, _) in ordre {
        let dispo =
            (res.stock(registre::CAPITALE, crate::infrastructures::PLAQUE) - garde).max(0.0);
        let liste = coups.entry(id.clone()).or_default();
        let cible = crate::infrastructures::cible(&id);
        // D1169 : les Réparateurs de l'État au travail posent les plaques de leur soute.
        for f in res
            .reparateurs
            .iter_mut()
            .filter(|f| f.cible == cible && f.au_travail(instant))
        {
            let debut = depuis.max(f.travail_le).max(f.arrive_le);
            let fin = instant.min(debut.saturating_add(f.secondes_possibles(d, rr) as i64));
            let (faits, posees) =
                crate::infrastructures::soigner(d, liste, (debut, fin), f.plaques, f.robots(rr));
            for c in faits {
                liste.push(c);
                soins.push((id.clone(), c));
            }
            let pct = crate::infrastructures::etat(&d.front.chantier, liste, fin);
            crate::reparateurs_etat::travailler(d, f, posees, fin, pct, &mut bilan);
        }
        if dispo <= 1e-9 {
            continue;
        }
        let robots = res.robots_de(d, &cible);
        let (faits, posees) =
            crate::infrastructures::soigner(d, liste, (depuis, instant), dispo, robots);
        if posees > 1e-9 {
            res.ajouter(registre::CAPITALE, crate::infrastructures::PLAQUE, -posees);
            bilan.inscrire(
                instant,
                Mouvement::new(
                    crate::infrastructures::PLAQUE,
                    posees,
                    registre::CAPITALE.into(),
                    format!("reparation:{}", crate::infrastructures::cible(&id)),
                    Cause::Reparation,
                ),
            );
        }
        for c in faits {
            liste.push(c);
            soins.push((id.clone(), c));
        }
    }
    res.infras_soignees_le = res.infras_soignees_le.max(instant);
    (soins, bilan.registre)
}

/// D1168 (Preda, 17/12 : « l'État les donne au bastion et autres infrastructures ») : la Capitale installe les robots
/// ouvriers de sa réserve dans les Chantiers des structures qui en ont moins de `robots_max` (Superviseurs, Métropoles,
/// elle-même, infrastructures ; les bastions reçoivent les leurs par leurs lots), les moins pourvues d'abord.
pub fn installer_robots(d: &Donnees, res: &mut ReseauEtat, instant: i64) -> Vec<Inscription> {
    let rc = &d.capitale.ateliers_capitale.constructeur;
    let mut bilan = Bilan::default();
    // D1301 : sans gérant, le Dépôt d'une structure installe d'abord ses robots.
    res.installer_reserves(d, instant);
    let mut ids = crate::gestion_structures::structures(d);
    // D1301 : ses robots, au Chantier et au Dépôt.
    let compte = |res: &ReseauEtat, id: &str| res.robots_de(d, id) + res.gestion(id).reserve_robots;
    loop {
        if res.stock(registre::CAPITALE, &rc.robot) < 1.0 - 1e-9 {
            break;
        }
        ids.sort_by_key(|id| (compte(res, id), id.clone()));
        let Some(id) = ids.first().cloned() else {
            break;
        };
        if compte(res, &id) >= rc.robots_max {
            break;
        }
        res.ajouter(registre::CAPITALE, &rc.robot, -1.0);
        // D1406 : le robot s'installe au Chantier, même si un gérant tient la structure.
        let vers = {
            let n = res.robots_de(d, &id);
            res.robots.insert(id.clone(), n + 1);
            format!("chantier:{id}")
        };
        bilan.inscrire(
            instant,
            Mouvement::new(
                &rc.robot,
                1.0,
                registre::CAPITALE.into(),
                vers,
                Cause::Chantier,
            ),
        );
    }
    bilan.registre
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
            // Ce qui va au stock de son lieu d'arrivée y entre (D1160 : les plaques d'une gare pour son Superviseur).
            let mut entre = Vec::new();
            res.envois.retain(|e| {
                let stock = e.bastion.is_none()
                    && e.ville.is_none()
                    && e.lieu == e.vers
                    && e.livraison.is_none();
                if stock {
                    entre.push((e.lieu.clone(), e.contenu.clone()));
                }
                !stock
            });
            for (ou, contenu) in entre {
                for (o, q) in contenu {
                    res.ajouter(&ou, &o, q);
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
                munitions_kg: q("munitions_normale"),
                carburant_kg: q("carburant"),
                plaques: q("plaque"),
                tourelles: q(&d.capitale.ateliers_capitale.tourelle),
                escouades: q(&d.capitale.ateliers_capitale.population.escouade),
                robots: q(&d.capitale.ateliers_capitale.constructeur.robot),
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

/// D1305 : les convois routiers des Métropoles. À sa gare, un envoi pour une Métropole part sur la route ; arrivé, il
/// entre dans son stock (une escouade rejoint sa Caserne, à la place d'une morte). Un renvoi d'une Métropole arrivé à
/// sa gare y attend le train de la Capitale.
pub(crate) fn convoyer_villes(
    d: &Donnees,
    r: &ReglesLogistique,
    res: &mut ReseauEtat,
    t: i64,
    bilan: &mut Bilan,
) {
    let escouade = d.capitale.ateliers_capitale.population.escouade.clone();
    let mut arrives = Vec::new();
    for e in res.envois.iter_mut() {
        // Le retour : le convoi arrive à la gare.
        if let (Some(gare), Some(f)) = (e.relais.clone(), e.livre_le) {
            if f <= t {
                for (o, q) in &e.contenu {
                    bilan.inscrire(
                        f,
                        Mouvement::new(o, *q, e.lieu.clone(), gare.clone(), Cause::Convoi)
                            .par(format!("envoi:{}", e.id)),
                    );
                }
                e.lieu = gare;
                e.relais = None;
                e.livre_le = None;
                e.depuis = f;
            }
            continue;
        }
        let Some(ville) = e.ville.clone() else {
            continue;
        };
        if e.lieu != e.vers {
            continue;
        }
        match e.livre_le {
            None => {
                let point = crate::logistique::point(d, &ville).unwrap_or(d.carte.capitale);
                e.livre_le = Some(t + duree_etape(d, r, &structure(&e.lieu), LIVRER, point));
            }
            Some(f) if f <= t => arrives.push(e.id),
            Some(_) => {}
        }
    }
    for id in arrives {
        let Some(i) = res.envois.iter().position(|e| e.id == id) else {
            continue;
        };
        let e = res.envois.remove(i);
        let ville = e.ville.clone().unwrap_or_default();
        let fin = e.livre_le.unwrap_or(t);
        for (o, q) in &e.contenu {
            bilan.inscrire(
                fin,
                Mouvement::new(o, *q, e.lieu.clone(), ville.clone(), Cause::Convoi)
                    .par(format!("envoi:{}", e.id)),
            );
            let mut reste = *q;
            if *o == escouade {
                reste = res.recevoir_escouades_ville(d, &ville, reste, fin);
            }
            if reste > 1e-9 {
                res.ajouter(&ville, o, reste);
            }
        }
    }
}

/// Une demande de train : un chargement qui attend à une gare.
struct Demande {
    depuis: i64,
    quai: String,
    vers: String,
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
        .filter(|e| !e.lieu.starts_with("train:") && e.lieu != e.vers && e.livre_le.is_none())
        .collect();
    ordre.sort_by_key(|e| (e.depuis, e.id));
    for e in ordre {
        if vues.insert((e.lieu.clone(), e.vers.clone())) {
            demandes.push(Demande {
                depuis: e.depuis,
                quai: e.lieu.clone(),
                vers: e.vers.clone(),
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
    // Ce qu'il prend : les envois du quai pour la même gare, tant qu'ils tiennent dans ses wagons et dans la gare
    // d'arrivée.
    let mut pris: Vec<usize> = Vec::new();
    {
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

    /// D1165 : un train d'État se voit près de la base, ou dans le rayon d'un véhicule sur la planète, pas ailleurs.
    #[test]
    fn un_train_se_voit_dans_le_champ_de_detection() {
        let d = donnees();
        let mut etat = crate::etat::EtatBase::neuve(0);
        let base = etat.position(d);
        let r = d.front.logistique.trains.detection_base_u;
        assert!(en_vue(d, &etat, [base[0] + r * 0.9, base[1]], 0));
        let loin = [base[0] + r * 3.0, base[1]];
        assert!(!en_vue(d, &etat, loin, 0));
        // Un buggy posé à côté du train le voit (son rayon de détection).
        let mut f = crate::flottes::Flotte::vide(loin);
        f.vaisseaux
            .push(crate::flottes::Vaisseau::d_usine(d, "buggy"));
        etat.flottes.push(f);
        assert!(en_vue(d, &etat, [loin[0] + 1.0, loin[1]], 0));
        // Une flotte vide ne voit rien.
        etat.flottes[0].vaisseaux.clear();
        assert!(!en_vue(d, &etat, loin, 0));
    }

    /// D1337 : le Radar installé élargit le rayon de vue de la base, et plus encore avec ses niveaux.
    #[test]
    fn le_radar_elargit_la_vue_de_la_base() {
        let d = donnees();
        let mut etat = crate::etat::EtatBase::neuve(0);
        let base = etat.position(d);
        let r = d.front.logistique.trains.detection_base_u;
        let train = [base[0] + r * 1.4, base[1]];
        // La base seule, sans Radar (la base d'essai a tous les kits).
        etat.flottes.clear();
        etat.installes
            .retain(|b| *b != crate::types::IdBatiment::Radar);
        assert!(!en_vue(d, &etat, train, 0));
        etat.installes.push(crate::types::IdBatiment::Radar);
        assert!(etat.rayon_vue_u(d) > r);
        assert!(en_vue(d, &etat, train, 0));
        let niveau_0 = etat.rayon_vue_u(d);
        etat.batiments
            .get_mut(&crate::types::IdBatiment::Radar)
            .unwrap()
            .niveau = 10;
        assert!(etat.rayon_vue_u(d) > niveau_0);
    }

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
            BTreeMap::from([("munitions_normale".to_string(), 400.0)]),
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
            gares: &|_| Vec::new(),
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
            "munitions_normale",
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
            BTreeMap::from([("munitions_normale".to_string(), 400.0)]),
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
            gares: &|_| Vec::new(),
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
            gares: &|_| Vec::new(),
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
        let lot = |m: f64, c: f64| {
            BTreeMap::from([
                ("munitions_normale".to_string(), m),
                ("carburant".to_string(), c),
            ])
        };
        // D1158 : le bastion 1 attend aussi des plaques et deux tourelles.
        let tourelle = d.capitale.ateliers_capitale.tourelle.clone();
        let envoi = |_| {
            let mut un = lot(400.0, 200.0);
            un.insert("plaque".to_string(), 12.5);
            un.insert(tourelle.clone(), 2.0);
            // D1159 : et une escouade de sa Caserne.
            un.insert(
                d.capitale.ateliers_capitale.population.escouade.clone(),
                1.0,
            );
            vec![(0, lot(400.0, 200.0)), (1, un)]
        };
        let ctx = Contexte {
            hs: &hs,
            places: &places,
            joueurs: &[],
            envoi: &envoi,
            gares: &|_| Vec::new(),
            en_service: 2,
            allure: Default::default(),
        };
        let bilan = avancer(d, r, &mut res, 5 * 3600 + 1800, &ctx);
        assert_eq!(bilan.arrivees.len(), 10, "{:?}", bilan.arrivees);
        // D1157 : sa réserve (sa dotation) le permet : chaque envoi porte sa marge.
        let marge = 1.0 + d.capitale.ateliers_capitale.marge_pct / 100.0;
        assert!(
            bilan
                .arrivees
                .iter()
                .all(|a| (a.munitions_kg - 400.0 * marge).abs() < 1e-6),
            "{:?}",
            bilan.arrivees
        );
        // Les plaques ont leur marge ; les tourelles, non (elles se posent une à une).
        assert!(bilan.arrivees.iter().filter(|a| a.bastion == 1).all(|a| {
            (a.plaques - 12.5 * marge).abs() < 1e-6 && (a.tourelles - 2.0).abs() < 1e-9
        }));
        assert!(bilan
            .arrivees
            .iter()
            .filter(|a| a.bastion == 1)
            .any(|a| (a.escouades - 1.0).abs() < 1e-9));
        assert!(bilan
            .arrivees
            .iter()
            .filter(|a| a.bastion == 0)
            .all(|a| a.plaques == 0.0 && a.tourelles == 0.0));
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
            allure: crate::capitale_production::Allure {
                etat: 0.0,
                ..Default::default()
            },
            ..ctx
        };
        avancer(d, r, &mut res, 7 * 3600, &sec);
        assert!(res.envois.len() <= avant);
        assert_eq!(res.production.part_munitions, 0.0);
    }

    /// D1157 : la Capitale part sous son besoin, tire sa roche du sol et la raffine, se développe d'un niveau toutes les
    /// `developpement_s`, vend ses sous-produits ; le registre refait son stock. Plus aucun train de roche.
    #[test]
    fn la_capitale_tire_sa_roche_et_se_developpe() {
        let d = donnees();
        let r = &d.front.logistique;
        let mut res = ReseauEtat::neuf(r, 0);
        res.prochain_envoi = i64::MAX / 4;
        // Sans dotation : elle part de rien.
        res.dote = true;
        let (hs, places) = sans_panne();
        let envoi = |_| Vec::new();
        let ctx = Contexte {
            hs: &hs,
            places: &places,
            joueurs: &[],
            envoi: &envoi,
            gares: &|_| Vec::new(),
            en_service: 7,
            allure: Default::default(),
        };
        let mut lignes = Vec::new();
        let mut t = 0;
        lignes.extend(avancer(d, r, &mut res, t, &ctx).registre);
        let depart = res.niveaux.clone();
        assert_eq!(depart.len(), 5);
        let pas = d.capitale.ateliers_capitale.developpement_s;
        while t < 3 * pas {
            t += 1_800;
            lignes.extend(avancer(d, r, &mut res, t, &ctx).registre);
        }
        let gagnes: u32 = res.niveaux.values().sum::<u32>() - depart.values().sum::<u32>();
        assert_eq!(gagnes, 3, "{depart:?} → {:?}", res.niveaux);
        let m: Vec<Mouvement> = lignes.iter().map(|l| l.mouvement.clone()).collect();
        assert!(m
            .iter()
            .any(|x| x.cause == Cause::Extraction && x.de == registre::sol(CAPITALE)));
        assert!(m.iter().any(|x| x.cause == Cause::Export));
        assert!(!m
            .iter()
            .any(|x| x.de.starts_with("mine:") || x.vers.starts_with("mine:")));
        assert!(res.trains.iter().all(|t| t.trajet.is_none()));
        // Le contrôle : le registre refait son stock.
        let compte = registre::bilan(&m);
        let tenus = res.stocks_tenus();
        for (cle, c) in &compte {
            let q = tenus.get(cle).copied().unwrap_or(0.0);
            assert!(
                (q - c).abs() < 1e-6 * c.abs().max(1.0),
                "{cle:?} : {q} ≠ {c}"
            );
        }
        for (cle, q) in &tenus {
            let c = compte.get(cle).copied().unwrap_or(0.0);
            assert!(
                (q - c).abs() < 1e-6 * c.abs().max(1.0),
                "{cle:?} : {q} ≠ {c}"
            );
        }
        // Sans bastion en service, rien.
        let mut rien = ReseauEtat::neuf(r, 0);
        let sans = Contexte {
            en_service: 0,
            ..ctx
        };
        assert!(avancer(d, r, &mut rien, 7 * 24 * 3600, &sans)
            .registre
            .is_empty());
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
            BTreeMap::from([("munitions_normale".to_string(), 400.0)]),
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
            gares: &|_| Vec::new(),
            en_service: 0,
            allure: Default::default(),
        };
        let depart = r.trains.chargement_s + 1;
        avancer(d, r, &mut res, depart, &ctx);
        let train = res.trains.iter().find(|t| t.trajet.is_some()).unwrap().id;
        let (_, _, de, a) = troncon(d, &res, train, depart).expect("en route");
        assert!(de <= depart && depart < a);
        assert_eq!(res.a_bord(train)["munitions_normale"], 400.0);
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

    /// D1160 (lot T6) : au premier passage, chaque gare reçoit sa dotation de plaques ; un Superviseur abîmé les pose,
    /// le registre le suit ; la Capitale envoie des plaques aux gares, qui entrent à leur stock.
    #[test]
    fn la_capitale_installe_ses_robots_dans_les_chantiers() {
        let d = donnees();
        let rc = &d.capitale.ateliers_capitale.constructeur;
        let mut res = ReseauEtat::neuf(&d.front.logistique, 0);
        // Sans robot en réserve, rien.
        assert!(installer_robots(d, &mut res, 10).is_empty());
        let ids: Vec<String> = crate::superviseurs::structures(d)
            .into_iter()
            .map(|(id, _)| id)
            .chain(
                crate::infrastructures::attaquables(d)
                    .map(|m| crate::infrastructures::cible(&m.id)),
            )
            .collect();
        // Trois robots : les trois premières structures (à égalité, dans l'ordre des noms), un chacune.
        res.ajouter(registre::CAPITALE, &rc.robot, 3.0);
        let lignes = installer_robots(d, &mut res, 20);
        assert_eq!(lignes.len(), 3);
        assert!(res.stock(registre::CAPITALE, &rc.robot) < 1e-9);
        let depart = d.front.chantier.robots_depart;
        let plus: Vec<&String> = ids
            .iter()
            .filter(|id| res.robots_de(d, id) == depart + 1)
            .collect();
        assert_eq!(plus.len(), 3, "{:?}", res.robots);
        // Beaucoup de robots : chacune jusqu'à robots_max, le reste en réserve.
        res.ajouter(registre::CAPITALE, &rc.robot, 10_000.0);
        installer_robots(d, &mut res, 30);
        assert!(ids.iter().all(|id| res.robots_de(d, id) == rc.robots_max));
        let poses = f64::from(rc.robots_max - depart) * ids.len() as f64;
        assert!((res.stock(registre::CAPITALE, &rc.robot) - (10_003.0 - poses)).abs() < 1e-6);
    }

    #[test]
    fn les_superviseurs_posent_les_plaques_de_leur_gare() {
        use crate::superviseurs::Coup;
        let d = donnees();
        let r = &d.front.logistique;
        let mut res = ReseauEtat::neuf(r, 0);
        res.prochain_envoi = i64::MAX / 4;
        let n = d.carte.superviseurs.len();
        let regles = |k: usize| crate::batiments_etat::regles_structure(d, &Default::default(), k);
        let mut coups: Vec<Vec<Coup>> = vec![Vec::new(); n];
        let (soins, lignes) =
            reparer_superviseurs(d, &mut res, &mut coups, &regles, &|_| false, 100);
        assert!(soins.is_empty());
        assert_eq!(lignes.len(), n);
        let reserve = regles(0).plaques_reserve_pct * regles(0).plaques_par_pct;
        assert!((res.stock(&registre::gare(0), "plaque") - reserve).abs() < 1e-9);
        // Le Superviseur 0 perd 30 points : seul, il se répare ; ses robots posent en plus les plaques de sa gare.
        coups[0].push(Coup {
            instant: 200,
            degats_pct: 30.0,
        });
        let (soins, mut tout) = reparer_superviseurs(
            d,
            &mut res,
            &mut coups,
            &regles,
            &|_| false,
            200 + 10 * 3600,
        );
        assert!(!soins.is_empty() && soins.iter().all(|(k, _)| *k == 0));
        assert!(res.stock(&registre::gare(0), "plaque") < reserve - 1.0);
        let e = crate::superviseurs::etat(&regles(0), &coups[0], 200 + 10 * 3600);
        assert!(e.pct > 99.9, "{e:?}");
        // La Capitale lui en envoie par ses trains : à l'arrivée, elles entrent au stock de la gare.
        let (hs, places) = sans_panne();
        let envoi = |_| Vec::new();
        let gares = |_| vec![(0usize, 15.0)];
        let ctx = Contexte {
            hs: &hs,
            places: &places,
            joueurs: &[],
            envoi: &envoi,
            gares: &gares,
            en_service: 7,
            allure: Default::default(),
        };
        res.prochain_envoi = 3600;
        let fin = 5 * 3600;
        let bilan = avancer(d, r, &mut res, fin, &ctx);
        tout.extend(lignes);
        tout.extend(bilan.registre);
        assert!(
            res.stock(&registre::gare(0), "plaque") > 1.0,
            "{:?}",
            res.stocks.get(&registre::gare(0))
        );
        // Le registre refait les stocks (gares comprises).
        let m: Vec<Mouvement> = tout.iter().map(|l| l.mouvement.clone()).collect();
        let compte = registre::bilan(&m);
        for ((lieu, objet), q) in res.stocks_tenus() {
            if !lieu.starts_with("gare:") {
                continue;
            }
            let c = compte
                .get(&(lieu.clone(), objet.clone()))
                .copied()
                .unwrap_or(0.0);
            assert!((q - c).abs() < 1e-6, "{lieu} {objet} : {q} ≠ {c}");
        }
    }

    /// D1411 : la réserve réglée par le Gouvernement est celle que vise la chaîne : plus haute, elle garde plus de stock.
    #[test]
    fn la_reserve_du_gouvernement_regle_la_chaine() {
        let d = donnees();
        let r = &d.front.logistique;
        let (hs, places) = sans_panne();
        let envoi = |_| Vec::new();
        let gares = |_| Vec::new();
        let stock = |reserve_h: Option<f64>| {
            let mut res = ReseauEtat::neuf(r, 0);
            res.prochain_envoi = i64::MAX / 4;
            let ctx = Contexte {
                hs: &hs,
                places: &places,
                joueurs: &[],
                envoi: &envoi,
                gares: &gares,
                en_service: 7,
                allure: crate::capitale_production::Allure {
                    reserve_h,
                    ..Default::default()
                },
            };
            avancer(d, r, &mut res, 10 * 86_400, &ctx);
            (
                res.production.capitale.reserve_h,
                res.stock(CAPITALE, "munitions_normale"),
            )
        };
        let (sans, base) = stock(None);
        let (h, haute) = stock(Some(96.0));
        let (_, basse) = stock(Some(12.0));
        assert_eq!(sans, d.capitale.ateliers_capitale.reserve_h);
        assert_eq!(h, 96.0);
        assert!(
            haute > base * 1.2 && basse < haute,
            "{basse} {base} {haute}"
        );
    }

    /// D1306 : la Caserne de la Capitale vise aussi les escouades mortes de ses villes, moins celles en route.
    #[test]
    fn la_caserne_forme_pour_les_mortes_des_villes() {
        let d = donnees();
        let mut res = ReseauEtat::neuf(&d.front.logistique, 0);
        assert_eq!(escouades_manquantes_villes(d, &res), 0.0);
        let m = crate::gestion_structures::structures(d)
            .into_iter()
            .find(|s| s.starts_with("metropole:"))
            .unwrap();
        let mortes = |mortes| crate::rations::Pertes {
            mortes,
            blesses: None,
        };
        res.perdre_escouades(CAPITALE, mortes(2));
        res.perdre_escouades(&m, mortes(3));
        assert_eq!(escouades_manquantes_villes(d, &res), 5.0);
        let escouade = d.capitale.ateliers_capitale.population.escouade.clone();
        res.ajouter(CAPITALE, &escouade, 1.0);
        res.envoyer_ville(d, &m, BTreeMap::from([(escouade, 1.0)]), 0);
        assert_eq!(escouades_manquantes_villes(d, &res), 4.0);
    }
}
