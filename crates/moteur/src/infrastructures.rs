//! Les infrastructures de la Capitale sur la carte (D989 ; Preda, 14/12, N9 : « Iris (une stargate verrouillée par
//! un iris) sur la map surface ; des mines industrielles qui vendent des roches brutes (chaque mine a deux ou trois
//! gisements différents et vend très cher) » ; et pour le véhicule Logistique : « pas d'hyperespace, peut utiliser
//! l'Iris »).
//!
//! - L'**Iris**, près de la Capitale : une flotte arrêtée devant passe vers une Métropole d'une autre planète ouverte,
//!   sans voler ni brûler de carburant, contre un péage ; elle revient de même depuis son escale, en payant le péage
//!   dans la monnaie de la planète où elle se trouve (D987). Passage officiel : pas d'alerte, pas d'interception.
//! - Les **mines industrielles**, près de Superviseurs : une flotte arrêtée devant y achète leurs roches brutes, cher.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
#[cfg(not(target_arch = "wasm32"))]
use crate::donnees::PLANETES_OUVERTES;
use crate::donnees::{donnees_de, Donnees, Point};
use crate::etat::{EtatBase, TUTO_LIBRE};

/// L'Iris. PROVISOIRE (Q-K187).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesIris {
    /// D1849 : fermée, elle n'est plus sur la carte et aucune flotte n'y entre ; une flotte déjà passée peut rentrer.
    pub ouverte: bool,
    /// Sa place, par rapport à la Capitale (unités de carte).
    pub decalage_u: [f64; 2],
    /// Le péage d'un passage, dans la monnaie de la planète d'où l'on part.
    #[ts(type = "number")]
    pub peage_tx: i64,
    /// La durée du passage, en secondes réelles.
    #[ts(type = "number")]
    pub duree_s: i64,
    /// D993 : les seuls véhicules qui passent l'Iris (toute la flotte en est faite) ; eux ne sautent pas dans
    /// l'hyperespace.
    pub vehicules: Vec<String>,
}

/// D993 : une flotte qui ne saute pas dans l'hyperespace (elle compte un véhicule réservé à l'Iris).
pub fn sans_hyperespace(d: &Donnees, flotte: &crate::flottes::Flotte) -> bool {
    flotte
        .vaisseaux
        .iter()
        .any(|v| d.capitale.iris.vehicules.contains(&v.modele))
}

/// D993 : une flotte que l'Iris laisse passer : rien que des véhicules qui lui sont réservés.
pub fn passe_l_iris(d: &Donnees, flotte: &crate::flottes::Flotte) -> bool {
    !flotte.vaisseaux.is_empty()
        && flotte
            .vaisseaux
            .iter()
            .all(|v| d.capitale.iris.vehicules.contains(&v.modele))
}

/// Une roche que vend une mine, au kg.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ArticleMine {
    pub objet: String,
    pub prix_tx: f64,
    /// D1104 : un produit d'une ferme hydroponique ne se vend qu'en sa saison.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub saison: Option<crate::saisons::Saison>,
}

/// D1104 : l'article est-il en vente à l'instant `instant` (hors saison, une ferme ne le cultive pas) ?
pub fn de_saison(article: &ArticleMine, instant: i64) -> bool {
    article
        .saison
        .is_none_or(|s| s == crate::saisons::saison(instant))
}

/// D994 : le stock partagé des mines. PROVISOIRE (Q-K191).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesStockMine {
    /// Le stock plein d'une roche d'une mine (kg).
    pub max_kg: f64,
    /// Ce qui revient par heure réelle (kg). D1154 : pour les mines, calculé au chargement d'après leurs robots
    /// ([`RobotsMine::production_kg_h`]) ; les fermes le donnent directement.
    #[serde(default)]
    pub refait_kg_h: f64,
    /// D1154 : les robots d'État qui extraient la roche de chaque mine (les fermes n'en ont pas).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub robots: Option<RobotsMine>,
}

/// D1154 (Preda, 17/12 : « l'État a des infrastructures minières sur la carte, qui extraient et ravitaillent la
/// Capitale, les joueurs peuvent s'y rendre et acheter de la roche brute » ; « inspire-toi de StarCraft 2 ») : les robots
/// d'État d'une mine travaillent à ses postes. Jusqu'à `optimal_par_poste` robots par poste, chacun extrait
/// `robot_kg_h` ; au-delà (jusqu'à `max_par_poste`), chaque robot de plus n'en extrait que `rendement_surplus` (la
/// saturation) ; au-delà encore, plus rien. PROVISOIRE (Q-K243).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct RobotsMine {
    /// Les robots d'État au travail dans chaque mine.
    pub robots: u32,
    pub postes: u32,
    pub optimal_par_poste: u32,
    pub max_par_poste: u32,
    pub robot_kg_h: f64,
    pub rendement_surplus: f64,
}

impl RobotsMine {
    /// Ce que `robots` robots extraient par heure réelle (kg), répartis sur les postes : chaque poste reçoit d'abord ses
    /// robots optimaux, puis le surplus.
    pub fn production_kg_h(&self, robots: u32) -> f64 {
        let pleins = self.postes * self.optimal_par_poste;
        let surplus = self.postes * self.max_par_poste.saturating_sub(self.optimal_par_poste);
        let utiles = f64::from(robots.min(pleins));
        let de_trop = f64::from(robots.saturating_sub(pleins).min(surplus));
        self.robot_kg_h * (utiles + self.rendement_surplus * de_trop)
    }
}

/// D994 : ce qui manque au stock d'une roche d'une mine, à l'heure `le` (la planète entière l'a acheté).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ManqueMine {
    pub kg: f64,
    #[ts(type = "number")]
    pub le: i64,
}

/// Les manques des mines de la planète, par `mine/objet` ; vide : tout est plein.
pub type ManquesMines = std::collections::BTreeMap<String, ManqueMine>;

/// Un achat fait à une mine : le serveur l'ajoute au manque de la planète.
#[derive(Debug, Clone, PartialEq)]
pub struct AchatMine {
    pub cle: String,
    pub kg: f64,
    /// D1154 : ce que le colon a payé ; le serveur le verse au Trésor de la planète (avant : ces TX disparaissaient).
    pub tx: i64,
}

pub fn cle(mine: &str, objet: &str) -> String {
    format!("{mine}/{objet}")
}

/// Le stock (kg) d'une roche d'une mine à l'heure `instant`.
pub fn disponible(
    d: &Donnees,
    manques: &ManquesMines,
    mine: &str,
    objet: &str,
    instant: i64,
) -> f64 {
    let r = regles_stock(d, mine);
    let manque = manques.get(&cle(mine, objet)).map_or(0.0, |m| {
        (m.kg - r.refait_kg_h * (instant - m.le).max(0) as f64 / 3600.0).max(0.0)
    });
    (r.max_kg - manque).max(0.0)
}

/// D1104 : le stock d'une mine, ou d'une ferme hydroponique (les siennes) ; D1157 : celui que donne sa fiche.
pub fn regles_stock<'a>(d: &'a Donnees, mine: &str) -> &'a ReglesStockMine {
    let fiche = d.capitale.mines.iter().find(|m| m.id == mine);
    if let Some(stock) = fiche.and_then(|m| m.stock.as_ref()) {
        stock
    } else if fiche.is_some_and(|m| m.ferme) {
        &d.capitale.ferme_stock
    } else {
        &d.capitale.mine_stock
    }
}

/// Les règles du stock d'une clé `mine/objet` (pour le serveur).
pub fn regles_stock_cle<'a>(d: &'a Donnees, cle: &str) -> &'a ReglesStockMine {
    regles_stock(d, cle.split('/').next().unwrap_or(""))
}

/// Une mine industrielle. Le code la place (Preda, 14/12 : « si ce n'est pas bon je retoucherai »).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheMine {
    pub id: String,
    /// Le Superviseur près duquel elle est (son rang, modulo leur nombre sur la planète). D1182 : seulement si le placement
    /// automatique (`placement`) ne lui en trouve pas ; son décalage n'en donne plus que la longueur.
    pub superviseur: usize,
    pub decalage_u: [f64; 2],
    pub article: Vec<ArticleMine>,
    /// D1104 : une ferme hydroponique (fruits et légumes de saison) plutôt qu'une mine.
    #[serde(default)]
    pub ferme: bool,
    /// D1157 : sa sorte, si ce n'est ni une mine ni une ferme : `raffinerie` (pétrolière), `usine_munitions`,
    /// `habitation` (D1402 : une Résidence), `arsenal` (D1402).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub sorte: Option<String>,
    /// D1157 : son propre stock (sinon celui des mines ou des fermes).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub stock: Option<ReglesStockMine>,
    /// D1402, D1404 : posée après toutes les autres (elles ne bougent pas), près de la Capitale et loin des ruches.
    #[serde(default)]
    pub en_dernier: bool,
}

impl FicheMine {
    /// D1157 : `mine`, `ferme`, `raffinerie`, `usine_munitions` ou `habitation`.
    pub fn sorte(&self) -> &str {
        match &self.sorte {
            Some(s) => s,
            None if self.ferme => "ferme",
            None => "mine",
        }
    }
}

/// D1157 : l'identifiant d'une infrastructure comme cible d'une attaque (`infra:<id>`).
pub fn cible(id: &str) -> String {
    format!("infra:{id}")
}

/// D1157 : l'infrastructure visée par une cible `infra:<id>`.
pub fn de_cible(cible: &str) -> Option<&str> {
    cible.strip_prefix("infra:")
}

/// D1157 : les infrastructures attaquables (toutes sauf les fermes, qui ne servent pas la Capitale).
pub fn attaquables(d: &Donnees) -> impl Iterator<Item = &FicheMine> {
    d.capitale.mines.iter().filter(|m| !m.ferme)
}

/// D1157 : le niveau d'une infrastructure au combat. PROVISOIRE (Q-K250).
pub const NIVEAU: u32 = 40;

/// D1157 : l'infrastructure `id` comme cible d'un combat (graine : son rang, après les structures d'État).
pub fn cible_infra(d: &Donnees, id: &str) -> Option<crate::superviseurs::CibleInfra> {
    // D1458 : les barrages après toutes les autres.
    let rang = match crate::barrages::numero(d, id) {
        Some(n) => attaquables(d).count() + usize::from(n) - 1,
        None => attaquables(d).position(|m| m.id == id)?,
    };
    Some(crate::superviseurs::CibleInfra {
        sorte: crate::structures::INFRASTRUCTURE.into(),
        niveau: NIVEAU,
        tourelles: Vec::new(),
        tourelles_rangees: 0,
        escouades: 0,
        combats_escouades: 0,
        blesses: None,
        nourries: false,
        graine: crate::superviseurs::structures(d).len() + rang,
        soutiens: Vec::new(),
        contremesures: Vec::new(),
    })
}

/// D1157 : la flotte `numero`, en escale sur la planète de `ici`, part attaquer l'infrastructure `id` (sa cible
/// `infra:<id>`, à `point`), comme un Superviseur (D817). Rend l'instant de son arrivée et les points d'état qu'elle lui
/// ôtera.
pub fn attaquer(
    d: &Donnees,
    ici: &Donnees,
    etat: &mut EtatBase,
    numero: usize,
    (id, point): (&str, Point),
    cible: &crate::superviseurs::CibleInfra,
    maintenant: i64,
) -> Result<(i64, f64), Refus> {
    let arrivee = crate::raids::partir(d, ici, etat, numero, id, id, point, maintenant)?;
    let degats = etat.flottes.get(numero).map_or(0.0, |f| {
        crate::combat::infrastructure(d, f, cible, (arrivee, numero)).0
    });
    Ok((arrivee, degats))
}

/// D1157 (Preda : « le temps que la mine se fasse réparer ») : l'état d'une infrastructure à l'instant `t`, d'après
/// les coups reçus ; même tombée à 0 %, elle n'est pas infestée. D1166, D1167 : elle se répare seule (`seule_h` du
/// Chantier, 100 % en 24 h), et ses soins (les plaques posées par ses robots ou données par un colon, `Coup::soin`) lui
/// rendent leurs points.
pub fn etat(
    r: &crate::front::ReglesChantierEtat,
    coups: &[crate::superviseurs::Coup],
    t: i64,
) -> f64 {
    let seule = r.seule_pct_h();
    let mut recus: Vec<_> = coups
        .iter()
        .filter(|c| c.instant <= t && !c.desinfecte())
        .copied()
        .collect();
    recus.sort_by_key(|c| c.instant);
    let mut pct = 100.0_f64;
    let mut depuis: Option<i64> = None;
    let reparer = |pct: f64, depuis: Option<i64>, a: i64| match depuis {
        Some(de) if a > de => (pct + seule * (a - de) as f64 / 3600.0).min(100.0),
        _ => pct,
    };
    for c in recus {
        pct = match c.soin_pct() {
            Some(p) => (reparer(pct, depuis, c.instant) + p).min(100.0),
            None => (reparer(pct, depuis, c.instant) - c.degats_pct).max(0.0),
        };
        depuis = Some(c.instant);
    }
    reparer(pct, depuis, t)
}

/// D1166 (D1164 : « ou event de la planète ») : les coups que les dangers de la planète portent à ses infrastructures de
/// `de` à `a` : un coup toutes les 10 minutes tant qu'un des dangers retenus (`evenements`) la couvre.
pub fn coups_des_dangers(d: &Donnees, de: i64, a: i64) -> Vec<(String, crate::superviseurs::Coup)> {
    const PAS: i64 = 600;
    let par_coup = d.capitale.ateliers_capitale.reparation.evenement_pct_h * PAS as f64 / 3600.0;
    let mut coups = Vec::new();
    if par_coup <= 0.0 {
        return coups;
    }
    let places: Vec<(&str, Point)> = attaquables(d)
        .filter_map(|m| Some((m.id.as_str(), point_mine(d, m)?)))
        .collect();
    for g in crate::dangers::entre(d, de, a) {
        let Some(s) = d.dangers.sorte(&g.sorte) else {
            continue;
        };
        if !d
            .capitale
            .ateliers_capitale
            .reparation
            .evenements
            .contains(&g.sorte)
        {
            continue;
        }
        for (id, p) in &places {
            if crate::trajets::distance(*p, g.point) > s.rayon_u {
                continue;
            }
            let mut t = (g.debut.max(de) / PAS + 1) * PAS;
            while t <= g.fin.min(a) {
                coups.push((
                    (*id).to_string(),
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

/// D1166, D1167 : une infrastructure réparée par `robots` robots de son Chantier avec `plaques` plaques de la Capitale, de
/// `depuis` à `jusqua`, par pas de 10 min : à chaque pas, au plus `robots` × `robot_pct_h`, ce qui lui manque et ce que
/// les plaques permettent. Rend ses soins et les plaques posées.
pub fn soigner(
    d: &Donnees,
    coups: &[crate::superviseurs::Coup],
    (depuis, jusqua): (i64, i64),
    plaques: f64,
    robots: u32,
) -> (Vec<crate::superviseurs::Coup>, f64) {
    const PAS: i64 = 600;
    let c = &d.front.chantier;
    let r = &d.capitale.ateliers_capitale.reparation;
    let vitesse = f64::from(robots) * c.robot_pct_h;
    let mut soins = Vec::new();
    let mut reste = plaques.max(0.0);
    if r.plaques_par_pct <= 0.0 || vitesse <= 0.0 {
        return (soins, 0.0);
    }
    let mut tous: Vec<_> = coups.to_vec();
    let mut t = depuis;
    while t < jusqua && reste > 1e-9 {
        let pas = PAS.min(jusqua - t);
        let pct = etat(c, &tous, t);
        t += pas;
        if pct >= 100.0 - 1e-9 {
            continue;
        }
        let gain = (vitesse * pas as f64 / 3600.0)
            .min(100.0 - pct)
            .min(reste / r.plaques_par_pct);
        if gain > 1e-9 {
            let soin = crate::superviseurs::Coup::soin(t, gain);
            tous.push(soin);
            soins.push(soin);
            reste -= gain * r.plaques_par_pct;
        }
    }
    (soins, plaques.max(0.0) - reste)
}

/// D1166 (D1164 : « les joueurs peuvent aider à réparer ») : un don de plaques à une infrastructure de sa planète,
/// posées tout de suite ; le serveur l'inscrit (registre de l'État) et en fait un soin.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DonInfra {
    pub infra: String,
    pub plaques: f64,
    /// Les points d'état qu'elles lui rendent.
    pub pct: f64,
    #[ts(type = "number")]
    pub instant: i64,
}

/// D1166 : le colon donne au plus `plaques` plaques de son Entrepôt à l'infrastructure `id` de sa planète : autant qu'il
/// lui en manque (son état, `etat.infras_pct`, écrit par le serveur avant l'action).
pub fn donner_plaques(
    d: &Donnees,
    etat: &mut EtatBase,
    id: &str,
    plaques: f64,
    instant: i64,
) -> Result<DonInfra, Refus> {
    if etat.tutoriel < TUTO_LIBRE || !plaques.is_finite() || plaques <= 0.0 {
        return Err(Refus::DemandeInvalide);
    }
    // D1458 : un barrage aussi se refait avec des plaques.
    if !attaquables(d).any(|m| m.id == id) && crate::barrages::numero(d, id).is_none() {
        return Err(Refus::DemandeInvalide);
    }
    let r = &d.capitale.ateliers_capitale.reparation;
    let manque = 100.0 - etat.infras_pct.get(id).copied().unwrap_or(100.0);
    if manque <= 1e-6 || r.plaques_par_pct <= 0.0 {
        return Err(Refus::RienAReparer);
    }
    let q = plaques
        .min(manque * r.plaques_par_pct)
        .min(etat.stock(PLAQUE));
    if q <= 1e-9 {
        return Err(Refus::ObjetAbsent);
    }
    etat.ajouter(PLAQUE, -q);
    let don = DonInfra {
        infra: id.to_string(),
        plaques: q,
        pct: q / r.plaques_par_pct,
        instant,
    };
    *etat.infras_pct.entry(id.to_string()).or_insert(100.0) += don.pct;
    etat.dons_infra.push(don.clone());
    crate::front::civisme_plaques(d, etat, q, instant);
    Ok(don)
}

/// Les plaques (les mêmes que celles du front).
pub const PLAQUE: &str = "plaque";

/// Une place près de `centre` : le décalage voulu, ou s'il tombe dans l'eau ou la roche d'une des cartes de la planète
/// (saisons, marées), le même tourné d'un quart de tour, puis moitié moins loin ; à défaut, le centre lui-même.
/// Toujours joignable par la route depuis la Capitale.
fn place(d: &Donnees, centre: Point, decalage: [f64; 2]) -> Point {
    let terrains = crate::marees::Terrain::toutes(d.rang_planete());
    let [x, y] = decalage;
    let essais = [[x, y], [-y, x], [-x, -y], [y, -x]];
    let capitale = d.carte.capitale;
    for k in [1.0, 0.5] {
        for [dx, dy] in essais {
            let p = [centre[0] + dx * k, centre[1] + dy * k];
            if terrains
                .iter()
                .all(|t| crate::trajets::relies(p, capitale, *t))
            {
                return p;
            }
        }
    }
    centre
}

/// La place de l'Iris, puis celles des mines, dans l'ordre de leurs fiches.
type Places = (Point, Vec<Option<Point>>);

/// D1902 : les places de chaque planète ouverte, cherchées une seule fois. Le navigateur les reçoit toutes faites : chercher
/// où il y a de la terre ferme prenait un cinquième du démarrage du jeu.
fn toutes() -> &'static [Places] {
    static PLACES: OnceLock<Vec<Places>> = OnceLock::new();
    PLACES.get_or_init(|| {
        #[cfg(target_arch = "wasm32")]
        return crate::donnees::prepare(4).expect("les places sont prêtes");
        #[cfg(not(target_arch = "wasm32"))]
        toutes_les_places()
    })
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn toutes_les_places() -> Vec<Places> {
    PLANETES_OUVERTES
        .iter()
        .map(|p| {
            let d = donnees_de(p);
            let mines = d.capitale.mines.iter().map(|m| placer_mine(d, m));
            (placer_iris(d), mines.collect())
        })
        .collect()
}

/// Les places de ces chiffres-là, si ce sont ceux du jeu (un essai peut en avoir changé).
fn gardees(d: &Donnees) -> Option<&'static Places> {
    std::ptr::eq(d, donnees_de(&d.planete)).then(|| &toutes()[usize::from(d.rang_planete())])
}

/// L'Iris de la planète.
pub fn point_iris(d: &Donnees) -> Point {
    gardees(d).map_or_else(|| placer_iris(d), |p| p.0)
}

fn placer_iris(d: &Donnees) -> Point {
    place(d, d.carte.capitale, d.capitale.iris.decalage_u)
}

/// D1778 : les Résidences de l'État sur la planète.
pub fn residences(d: &Donnees) -> impl Iterator<Item = Point> + '_ {
    residences_nommees(d).map(|(_, p)| p)
}

/// D1797 : les mêmes, avec leur identifiant (`infra:ID`).
pub fn residences_nommees(d: &Donnees) -> impl Iterator<Item = (String, Point)> + '_ {
    d.capitale
        .mines
        .iter()
        .filter(|m| m.sorte() == "habitation")
        .filter_map(|m| Some((format!("infra:{}", m.id), point_mine(d, m)?)))
}

/// La place d'une mine sur la planète.
pub fn point_mine(d: &Donnees, mine: &FicheMine) -> Option<Point> {
    if let Some((_, places)) = gardees(d) {
        let mines = &d.capitale.mines;
        if let Some(rang) = mines.iter().position(|m| std::ptr::eq(m, mine)) {
            return places[rang];
        }
    }
    placer_mine(d, mine)
}

fn placer_mine(d: &Donnees, mine: &FicheMine) -> Option<Point> {
    let s = &d.carte.superviseurs;
    if s.is_empty() {
        return None;
    }
    let rang = d.capitale.mines.iter().position(|m| m.id == mine.id);
    let places = placement(d);
    let (sup, decalage) = rang
        .and_then(|r| places.get(r).copied())
        .unwrap_or((mine.superviseur % s.len(), mine.decalage_u));
    Some(place(d, s[sup], decalage))
}

/// D1182 (Preda, 18/12, Q-K277 : « équilibrage à la charge de Code ») : la règle de D1163 appliquée à chaque planète
/// (« répartis équitablement sur toute la planète et logiquement, pas à côté des zergs »). Pour chaque fiche des
/// infrastructures, dans l'ordre : son Superviseur et son décalage.
/// - Les habitations d'abord, aux Superviseurs les plus près de la Capitale à plus de `LOIN_DES_RUCHES` d'une ruche.
/// - Les autres (mines, fermes, raffinerie, usine), aux Superviseurs les plus loin des ruches, à plus de `ECART` l'une
///   de l'autre et de la Capitale (puis de la moitié, puis sans écart s'il le faut).
/// - D1402, D1404 : celles marquées `en_dernier` (l'Arsenal, la troisième Résidence) après toutes les autres, comme les
///   habitations (près de la Capitale, loin des ruches).
/// - Chacune décalée à l'opposé de sa ruche la plus proche, de la longueur du décalage de sa fiche.
pub fn placement(d: &Donnees) -> Vec<(usize, [f64; 2])> {
    let sups = &d.carte.superviseurs;
    let fiches = &d.capitale.mines;
    if sups.is_empty() {
        return Vec::new();
    }
    let ruche_proche = |p: Point| -> Option<(f64, Point)> {
        d.carte
            .ruches
            .iter()
            .map(|&r| (crate::trajets::distance(r, p), r))
            .min_by(|a, b| a.0.total_cmp(&b.0))
    };
    let loin = |i: usize| ruche_proche(sups[i]).map_or(f64::INFINITY, |r| r.0);
    let mut pris: Vec<usize> = Vec::new();
    let mut choix: Vec<Option<usize>> = vec![None; fiches.len()];
    // Les habitations, près de la Capitale.
    let mut pres: Vec<usize> = (0..sups.len()).collect();
    pres.sort_by(|&a, &b| {
        crate::trajets::distance(sups[a], d.carte.capitale)
            .total_cmp(&crate::trajets::distance(sups[b], d.carte.capitale))
    });
    for (k, f) in fiches.iter().enumerate() {
        if f.sorte() != "habitation" || f.en_dernier {
            continue;
        }
        let i = pres
            .iter()
            .copied()
            .find(|i| !pris.contains(i) && loin(*i) >= LOIN_DES_RUCHES)
            .or_else(|| pres.iter().copied().find(|i| !pris.contains(i)));
        if let Some(i) = i {
            pris.push(i);
            choix[k] = Some(i);
        }
    }
    // Les autres, loin des ruches et l'une de l'autre.
    let mut eloignes: Vec<usize> = (0..sups.len()).collect();
    eloignes.sort_by(|&a, &b| loin(b).total_cmp(&loin(a)).then(a.cmp(&b)));
    let mut points: Vec<Point> = vec![d.carte.capitale];
    for (k, f) in fiches.iter().enumerate() {
        if f.sorte() == "habitation" || f.en_dernier {
            continue;
        }
        let libre = |i: &usize, ecart: f64| {
            !pris.contains(i)
                && points
                    .iter()
                    .all(|&p| crate::trajets::distance(p, sups[*i]) >= ecart)
        };
        let i = [ECART, ECART / 2.0, 0.0]
            .iter()
            .find_map(|&e| eloignes.iter().copied().find(|i| libre(i, e)));
        if let Some(i) = i {
            pris.push(i);
            points.push(sups[i]);
            choix[k] = Some(i);
        }
    }
    // D1402, D1404 : l'Arsenal et la troisième Résidence en dernier (les autres ne bougent pas), près de la Capitale et
    // loin des ruches.
    for (k, f) in fiches.iter().enumerate() {
        if !f.en_dernier {
            continue;
        }
        let i = pres
            .iter()
            .copied()
            .find(|i| !pris.contains(i) && loin(*i) >= LOIN_DES_RUCHES)
            .or_else(|| pres.iter().copied().find(|i| !pris.contains(i)));
        if let Some(i) = i {
            pris.push(i);
            choix[k] = Some(i);
        }
    }
    fiches
        .iter()
        .zip(choix)
        .map(|(f, c)| {
            let sup = c.unwrap_or(f.superviseur % sups.len());
            let longueur = f.decalage_u[0].hypot(f.decalage_u[1]);
            // La carte boucle : l'écart à la ruche, replié.
            let (largeur, hauteur) = crate::trajets::taille();
            let replie = |e: f64, t: f64| {
                let e = e.rem_euclid(t);
                if e > t / 2.0 {
                    e - t
                } else {
                    e
                }
            };
            let decalage = match ruche_proche(sups[sup]) {
                Some((dist, r)) if dist > 1e-6 => [
                    replie(sups[sup][0] - r[0], largeur) / dist * longueur,
                    replie(sups[sup][1] - r[1], hauteur) / dist * longueur,
                ],
                _ => f.decalage_u,
            };
            (sup, decalage)
        })
        .collect()
}

/// D1182 : une infrastructure à moins de cette distance d'une ruche est « à côté des zergs » (u ; D1163).
pub const LOIN_DES_RUCHES: f64 = 350.0;

/// D1402 : la sorte de l'Arsenal de la carte.
pub const ARSENAL: &str = "arsenal";
/// D1182 : l'écart voulu entre deux infrastructures de la périphérie, et avec la Capitale (u ; D1163).
pub const ECART: f64 = 440.0;

/// Acheter `quantite` d'une roche à une mine, avec une flotte arrêtée devant.
pub fn acheter(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: usize,
    mine: &str,
    objet: &str,
    quantite: f64,
    instant: i64,
) -> Result<(), Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    let fiche = d
        .capitale
        .mines
        .iter()
        .find(|m| m.id == mine)
        .ok_or(Refus::DemandeInvalide)?;
    // D1433 : une ferme peut vendre la même denrée en plusieurs saisons.
    let articles = || fiche.article.iter().filter(|a| a.objet == objet);
    articles().next().ok_or(Refus::PasEnVente)?;
    let article = articles()
        .find(|a| de_saison(a, instant))
        .ok_or(Refus::HorsSaison)?;
    let o = d.objet(objet).ok_or(Refus::PasEnVente)?;
    if !(quantite.is_finite() && quantite > 0.0 && quantite <= 1e9)
        || (!o.vrac && quantite.fract() != 0.0)
    {
        return Err(Refus::QuantiteInvalide);
    }
    let kg = quantite * o.poids_kg;
    let reste = disponible(d, &etat.manques_mines, mine, objet, instant);
    if kg > reste + 1e-6 {
        return Err(Refus::MineVide);
    }
    let cout = (quantite * article.prix_tx - 1e-9).ceil() as i64;
    if etat.tx < cout {
        return Err(Refus::TxInsuffisants);
    }
    let point = point_mine(d, fiche).ok_or(Refus::DemandeInvalide)?;
    let choisie = crate::actions::flotte_sur_place(d, etat, flotte, point)?;
    if !choisie.a_la_place(d, objet, quantite * o.poids_kg) {
        return Err(Refus::SoutePleine);
    }
    *choisie.soute.entry(objet.to_string()).or_insert(0.0) += quantite;
    etat.tx -= cout;
    let k = cle(mine, objet);
    etat.manques_mines.insert(
        k.clone(),
        ManqueMine {
            kg: regles_stock(d, mine).max_kg - reste + kg,
            le: instant,
        },
    );
    etat.achats_mines.push(AchatMine {
        cle: k,
        kg,
        tx: cout,
    });
    Ok(())
}

/// Passer l'Iris vers une Métropole d'une autre planète ouverte.
pub fn franchir(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: usize,
    ville: &str,
    instant: i64,
) -> Result<(), Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    let planete = d.planete_de_ville(ville).ok_or(Refus::DemandeInvalide)?;
    if planete.id == etat.planete
        || !crate::donnees::PLANETES_OUVERTES.contains(&planete.id.as_str())
    {
        return Err(Refus::HorsDePortee);
    }
    let r = &d.capitale.iris;
    if !r.ouverte {
        return Err(Refus::IrisFermee);
    }
    if etat.tx < r.peage_tx {
        return Err(Refus::TxInsuffisants);
    }
    let iris = point_iris(d);
    let choisie = crate::actions::flotte_sur_place(d, etat, flotte, iris)?;
    if !passe_l_iris(d, choisie) {
        return Err(Refus::IrisLogistique);
    }
    if choisie.colis.is_some() {
        return Err(Refus::FlotteOccupee);
    }
    if crate::stations::station(d, choisie).is_some() {
        return Err(Refus::StationSansSaut);
    }
    choisie.depart_possible(d)?;
    choisie.interception = None;
    choisie.saut = Some(crate::flottes::Saut {
        ville: ville.to_string(),
        depart: instant,
        arrivee: instant + r.duree_s,
        retour: false,
        alerte: false,
        risque_pct: 0.0,
        resolu: true,
        zone: None,
        raid: None,
        pillage: None,
        iris: true,
    });
    etat.tx -= r.peage_tx;
    Ok(())
}

/// Revenir par l'Iris depuis une escale sur une autre planète : le péage dans la monnaie de cette planète.
pub fn rentrer(d: &Donnees, etat: &mut EtatBase, flotte: usize, instant: i64) -> Result<(), Refus> {
    let r = &d.capitale.iris;
    let ville = etat
        .flottes
        .get(flotte)
        .and_then(|f| f.escale(instant))
        .ok_or(Refus::DemandeInvalide)?
        .to_string();
    let planete = d
        .planete_de_ville(&ville)
        .ok_or(Refus::DemandeInvalide)?
        .id
        .clone();
    if crate::change::solde(etat, &planete) < r.peage_tx {
        return Err(Refus::TxInsuffisants);
    }
    let (choisie, _) = crate::actions::flotte_en_escale(etat, flotte, instant)?;
    choisie.depart_possible(d)?;
    choisie.saut = Some(crate::flottes::Saut {
        ville,
        depart: instant,
        arrivee: instant + r.duree_s,
        retour: true,
        alerte: false,
        risque_pct: 0.0,
        resolu: true,
        zone: None,
        raid: None,
        pillage: None,
        iris: true,
    });
    crate::change::debiter(etat, &planete, r.peage_tx)?;
    Ok(())
}

/// Une mine, vue sur la carte.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MineVue {
    pub id: String,
    pub point: Point,
    pub article: Vec<ArticleMine>,
    pub ferme: bool,
    /// D1157 : `mine`, `ferme`, `raffinerie`, `usine_munitions` ou `habitation` ; D1458 : `barrage`.
    pub sorte: String,
}

/// Les infrastructures de la Capitale sur la carte de la planète.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VueInfrastructures {
    /// D1849 : aucune tant que l'Iris est fermée.
    #[ts(optional)]
    pub iris: Option<Point>,
    pub mines: Vec<MineVue>,
}

pub fn vue(d: &Donnees) -> VueInfrastructures {
    VueInfrastructures {
        iris: d.capitale.iris.ouverte.then(|| point_iris(d)),
        mines: d
            .capitale
            .mines
            .iter()
            .filter_map(|m| {
                Some(MineVue {
                    id: m.id.clone(),
                    point: point_mine(d, m)?,
                    article: m.article.clone(),
                    ferme: m.ferme,
                    sorte: m.sorte().to_string(),
                })
            })
            // D1458 : les trois barrages.
            .chain(
                (1..)
                    .zip(crate::barrages::points(d))
                    .map(|(n, &point)| MineVue {
                        id: crate::barrages::id(n),
                        point,
                        article: Vec::new(),
                        ferme: false,
                        sorte: crate::barrages::SORTE.to_string(),
                    }),
            )
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{jouer_avec, Action};
    use crate::flottes::{Flotte, Vaisseau};

    const T: i64 = 1_797_206_400;

    /// Une base en jeu libre avec un véhicule à sa porte.
    fn avec(d: &Donnees, modele: &str) -> EtatBase {
        let mut etat = EtatBase::arrivee_avec(d, T);
        etat.tutoriel = TUTO_LIBRE;
        etat.tx = 10_000;
        let mut flotte = Flotte::vide(etat.position(d));
        flotte.vaisseaux.push(Vaisseau::d_usine(d, modele));
        flotte.soute.insert("carburant".into(), 500.0);
        etat.flottes.push(flotte);
        etat
    }

    /// D1902 : les places gardées en mémoire sont celles du calcul, et des chiffres modifiés ne s'y mêlent pas.
    #[test]
    fn les_places_des_mines_gardees_sont_les_bonnes() {
        for planete in PLANETES_OUVERTES {
            let d = donnees_de(planete);
            assert_eq!(point_iris(d), placer_iris(d), "{planete}");
            for m in &d.capitale.mines {
                assert_eq!(point_mine(d, m), placer_mine(d, m), "{planete} : {}", m.id);
            }
            let mut autre = d.clone();
            autre.carte.superviseurs.clear();
            assert_eq!(point_mine(&autre, &autre.capitale.mines[0]), None);
        }
    }

    #[test]
    fn l_iris_et_les_mines_sont_joignables_sur_chaque_planete() {
        for planete in PLANETES_OUVERTES {
            let d = donnees_de(planete);
            let etat = avec(d, "buggy");
            let n = etat.flottes.len() - 1;
            let mut points = vec![("iris".to_string(), point_iris(d))];
            for m in &d.capitale.mines {
                points.push((m.id.clone(), point_mine(d, m).unwrap()));
            }
            for (id, p) in points {
                assert!(
                    crate::flottes::preparer(d, &etat, n, p, T).is_some(),
                    "{planete} : {id} injoignable"
                );
            }
        }
    }

    #[test]
    fn une_ferme_ne_vend_que_le_produit_de_la_saison() {
        // D1104 : une ferme hydroponique vend un produit par saison, avec son propre stock.
        let d = crate::donnees::donnees();
        let ferme = d.capitale.mines.iter().find(|m| m.ferme).unwrap();
        assert!(ferme.article.len() >= 4);
        assert!(std::ptr::eq(
            regles_stock(d, &ferme.id),
            &d.capitale.ferme_stock
        ));
        assert!(std::ptr::eq(
            regles_stock(d, &d.capitale.mines[0].id),
            &d.capitale.mine_stock
        ));
        let mut etat = avec(d, "buggy");
        let n = etat.flottes.len() - 1;
        etat.flottes[n].position = point_mine(d, ferme).unwrap();
        for k in 0..4 {
            // La semaine k après le premier printemps : la saison k.
            let t = crate::saisons::PRINTEMPS_0 + k * crate::saisons::SEMAINE_S + 3600;
            let saison = crate::saisons::saison(t);
            for a in &ferme.article {
                let r = acheter(d, &mut etat, n, &ferme.id, &a.objet, 5.0, t);
                if ferme
                    .article
                    .iter()
                    .any(|b| b.objet == a.objet && b.saison == Some(saison))
                {
                    assert!(r.is_ok(), "{:?} en {:?} : {:?}", a.objet, saison, r);
                } else {
                    assert_eq!(r, Err(Refus::HorsSaison));
                }
            }
        }
        // Chaque produit d'une ferme est un objet que Sellr rachète.
        for m in d.capitale.mines.iter().filter(|m| m.ferme) {
            for a in &m.article {
                assert_eq!(
                    d.objet(&a.objet).map(|o| o.categorie.as_str()),
                    Some("vivre")
                );
                assert!(a.saison.is_some());
            }
        }
    }

    #[test]
    fn une_mine_vend_ses_roches_a_une_flotte_arretee_devant() {
        let d = crate::donnees::donnees();
        let mut etat = avec(d, "buggy");
        let n = etat.flottes.len() - 1;
        let mine = &d.capitale.mines[0];
        let a = &mine.article[0];
        let acheter = |etat: &mut EtatBase| acheter(d, etat, n, &mine.id, &a.objet, 10.0, 0);
        assert!(acheter(&mut etat).is_err());
        etat.flottes[n].position = point_mine(d, mine).unwrap();
        acheter(&mut etat).unwrap();
        assert_eq!(etat.flottes[n].soute.get(&a.objet), Some(&10.0));
        assert_eq!(etat.tx, 10_000 - (10.0 * a.prix_tx - 1e-9).ceil() as i64);
        let kg = 10.0 * d.objet(&a.objet).unwrap().poids_kg;
        assert_eq!(
            etat.achats_mines,
            vec![AchatMine {
                cle: cle(&mine.id, &a.objet),
                kg,
                tx: (10.0 * a.prix_tx - 1e-9).ceil() as i64,
            }]
        );
        // D994 : le stock est partagé par la planète ; vidé, il refuse, puis revient avec le temps.
        let r = &d.capitale.mine_stock;
        etat.manques_mines.insert(
            cle(&mine.id, &a.objet),
            ManqueMine {
                kg: r.max_kg,
                le: 0,
            },
        );
        etat.tx = 10_000;
        assert_eq!(acheter(&mut etat), Err(Refus::MineVide));
        let plus_tard = (kg / r.refait_kg_h * 3600.0).ceil() as i64;
        assert!(disponible(d, &etat.manques_mines, &mine.id, &a.objet, plus_tard) >= kg - 1e-6);
        etat.flottes[n].soute.clear();
        super::acheter(d, &mut etat, n, &mine.id, &a.objet, 10.0, plus_tard).unwrap();
        assert!(disponible(d, &etat.manques_mines, &mine.id, &a.objet, plus_tard) < 1.0);
    }

    #[test]
    fn une_flotte_passe_l_iris_et_revient_en_payant_sur_place() {
        // D1849 : fermée, personne ne passe et la carte ne la montre pas.
        let ferme = crate::donnees::donnees();
        assert!(!ferme.capitale.iris.ouverte && vue(ferme).iris.is_none());
        let mut etat = avec(ferme, "logistique");
        let n = etat.flottes.len() - 1;
        etat.flottes[n].position = point_iris(ferme);
        let ailleurs = &ferme.metropole.planetes[1].villes[0];
        assert_eq!(
            franchir(ferme, &mut etat, n, ailleurs, T),
            Err(Refus::IrisFermee)
        );
        let mut ouvert = ferme.clone();
        ouvert.capitale.iris.ouverte = true;
        let d = &ouvert;
        // D993 : un buggy ne passe pas l'Iris ; un Logistique, si.
        let mut etat = avec(d, "buggy");
        let n = etat.flottes.len() - 1;
        etat.flottes[n].position = point_iris(d);
        let ville = d
            .metropole
            .planetes
            .iter()
            .find(|p| p.id == "aliare")
            .unwrap()
            .villes[0]
            .clone();
        assert_eq!(
            franchir(d, &mut etat, n, &ville, T),
            Err(Refus::IrisLogistique)
        );
        let mut etat = avec(d, "logistique");
        let n = etat.flottes.len() - 1;
        // Pas d'hyperespace pour lui.
        assert_eq!(
            jouer_avec(
                d,
                &mut etat,
                &Action::Sauter {
                    flotte: n,
                    ville: ville.clone(),
                    zone: None,
                },
                T
            ),
            Err(Refus::SansHyperespace)
        );
        etat.flottes[n].position = point_iris(d);
        let ville = d
            .metropole
            .planetes
            .iter()
            .find(|p| p.id == "aliare")
            .unwrap()
            .villes[0]
            .clone();
        let passer = Action::FranchirIris {
            flotte: n,
            ville: ville.clone(),
        };
        jouer_avec(d, &mut etat, &passer, T).unwrap();
        assert_eq!(etat.tx, 10_000 - d.capitale.iris.peage_tx);
        let arrivee = etat.flottes[n].saut.as_ref().unwrap().arrivee;
        // Revenir : il faut des TX d'Aliare.
        let rentrer = Action::RentrerIris { flotte: n };
        assert_eq!(
            jouer_avec(d, &mut etat, &rentrer, arrivee),
            Err(Refus::TxInsuffisants)
        );
        // D993 : un Logistique ne rentre pas par l'hyperespace.
        assert!(jouer_avec(d, &mut etat, &Action::RentrerSaut { flotte: n }, arrivee).is_err());
        crate::change::crediter(&mut etat, "aliare", 1_000);
        jouer_avec(d, &mut etat, &rentrer, arrivee).unwrap();
        let retour = etat.flottes[n].saut.as_ref().unwrap().arrivee;
        crate::temps::avancer_avec(d, &mut etat, retour + 1);
        assert!(etat.flottes[n].saut.is_none());
        assert_eq!(etat.flottes[n].position, point_iris(d));
        assert_eq!(
            crate::change::solde(&etat, "aliare"),
            1_000 - d.capitale.iris.peage_tx
        );
    }

    /// D1163 (Preda, 17/12 : « répartis-les équitablement sur toute la planète, logiquement, pas à côté des zergs ») :
    /// sur Teide, chaque mine, ferme et infrastructure d'État est loin des ruches et des autres.
    #[test]
    fn une_infrastructure_se_repare_seule_en_24_h_ou_avec_ses_robots() {
        use crate::superviseurs::Coup;
        let d = crate::donnees::donnees();
        let c = &d.front.chantier;
        let r = &d.capitale.ateliers_capitale.reparation;
        let coups = [Coup {
            instant: 0,
            degats_pct: 100.0,
        }];
        // D1167 : seule, sans robot ni plaque, 100 % en 24 h environ.
        assert!((etat(c, &coups, 12 * 3600) - 50.0).abs() < 0.1);
        assert!(etat(c, &coups, 24 * 3600) > 99.9);
        // Ses robots posent des plaques : bien plus vite ; sans plaques ou sans robots, rien de plus.
        let (soins, posees) = soigner(d, &coups, (0, 6 * 3600), 1_000.0, 2);
        let mut tous = coups.to_vec();
        tous.extend(soins);
        let avec = etat(c, &tous, 6 * 3600);
        assert!((avec - 3.0 * c.seule_pct_h() * 6.0).abs() < 0.5, "{avec}");
        assert!(
            (posees - (avec - c.seule_pct_h() * 6.0) * r.plaques_par_pct).abs() < 1.0,
            "{posees}"
        );
        assert_eq!(soigner(d, &coups, (0, 6 * 3600), 0.0, 2).1, 0.0);
        assert_eq!(soigner(d, &coups, (0, 6 * 3600), 1_000.0, 0).1, 0.0);
    }

    #[test]
    fn un_colon_donne_ce_qui_manque_a_une_infrastructure() {
        let d = crate::donnees::donnees();
        let r = &d.capitale.ateliers_capitale.reparation;
        let id = attaquables(d).next().unwrap().id.clone();
        let mut etat = EtatBase::arrivee_avec(d, T);
        etat.tutoriel = TUTO_LIBRE;
        etat.ajouter(PLAQUE, 500.0);
        let don = Action::DonnerPlaquesInfra {
            infra: id.clone(),
            plaques: 100.0,
        };
        // Intacte : rien à réparer.
        assert_eq!(jouer_avec(d, &mut etat, &don, T), Err(Refus::RienAReparer));
        // À 90 % : il ne pose que ce qui manque.
        etat.infras_pct.insert(id.clone(), 90.0);
        jouer_avec(d, &mut etat, &don, T).unwrap();
        assert!((etat.stock(PLAQUE) - (500.0 - 10.0 * r.plaques_par_pct)).abs() < 1e-6);
        assert_eq!(etat.dons_infra.len(), 1);
        // D1427 : comme au front, 48 points pour 100 plaques.
        let (plaques, points) = etat.plaques_civisme[0];
        assert_eq!(points, (plaques * 0.48).round() as i64);
        assert!((etat.dons_infra[0].pct - 10.0).abs() < 1e-6);
        assert_eq!(jouer_avec(d, &mut etat, &don, T), Err(Refus::RienAReparer));
        // Une infrastructure inconnue est refusée.
        let faux = Action::DonnerPlaquesInfra {
            infra: "nulle_part".into(),
            plaques: 1.0,
        };
        assert_eq!(
            jouer_avec(d, &mut etat, &faux, T),
            Err(Refus::DemandeInvalide)
        );
    }

    #[test]
    fn les_dangers_abiment_les_infrastructures_qu_ils_couvrent() {
        let d = crate::donnees::donnees();
        // Sur deux mois, des événements de la planète touchent ses infrastructures ; chaque coup est petit.
        let coups = coups_des_dangers(d, T, T + 60 * 86_400);
        assert!(!coups.is_empty());
        let par_coup = d.capitale.ateliers_capitale.reparation.evenement_pct_h / 6.0;
        assert!(coups
            .iter()
            .all(|(id, c)| attaquables(d).any(|m| &m.id == id)
                && (c.degats_pct - par_coup).abs() < 1e-9));
    }

    #[test]
    fn les_infrastructures_sont_reparties_loin_des_zergs() {
        let d = crate::donnees::donnees();
        let largeur = d.carte.largeur;
        let ecart = |a: Point, b: Point| {
            let dx = (a[0] - b[0]).abs();
            (dx.min(largeur - dx)).hypot(a[1] - b[1])
        };
        let points: Vec<(String, Point)> = d
            .capitale
            .mines
            .iter()
            .map(|m| (m.id.clone(), point_mine(d, m).unwrap()))
            .collect();
        assert!(points.len() >= 10);
        for (id, p) in &points {
            let ruche = d
                .carte
                .ruches
                .iter()
                .map(|r| ecart(*p, *r))
                .fold(f64::MAX, f64::min);
            assert!(ruche > 300.0, "{id} à {ruche:.0} u d'une ruche");
            assert!(p[1] > 0.0 && p[1] < d.carte.hauteur, "{id}");
        }
        for (i, (a, p)) in points.iter().enumerate() {
            for (b, q) in &points[i + 1..] {
                assert!(ecart(*p, *q) > 400.0, "{a} et {b}");
            }
        }
    }
}

#[cfg(test)]
mod tests_d1182 {
    /// D1182 : sur chaque planète, les infrastructures sont à des Superviseurs différents, toutes à plus de 200 u (20 km)
    /// d'une ruche (Celean, la plus infestée, n'a que trois Superviseurs à plus de 350 u).
    #[test]
    fn les_infrastructures_sont_loin_des_ruches_sur_chaque_planete() {
        for p in crate::donnees::PLANETES {
            let d = crate::donnees::donnees_de(p);
            let places = super::placement(d);
            assert_eq!(places.len(), d.capitale.mines.len(), "{p}");
            let mut sups: Vec<usize> = places.iter().map(|x| x.0).collect();
            sups.sort_unstable();
            sups.dedup();
            assert_eq!(
                sups.len(),
                places.len().min(d.carte.superviseurs.len()),
                "{p} : deux au même Superviseur"
            );
            let ruche = |pt| {
                d.carte
                    .ruches
                    .iter()
                    .map(|&r| crate::trajets::distance(r, pt))
                    .fold(f64::INFINITY, f64::min)
            };
            for m in &d.capitale.mines {
                let pt = super::point_mine(d, m).unwrap();
                assert!(
                    ruche(pt) >= 200.0,
                    "{p} {} à {:.0} u d'une ruche",
                    m.id,
                    ruche(pt)
                );
            }
        }
    }
}
