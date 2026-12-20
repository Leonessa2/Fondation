//! D902, D903 : les bâtiments d'une couvée de l'Essaim (Jonathan, 11/12), sur le modèle de ceux d'une base :
//! - l'**Extracteur** : il produit la biomasse ;
//! - la **Couveuse**, comme l'Excavation : à la place des robots mineurs, des reines. Chaque reine est de l'Essaim de
//!   sa couvée (reine de Teide, d'Aliare…) et pond les larves de cet Essaim ; plus elle est âgée (sa génération, comme
//!   les robots Gen I à V), plus elle pond ;
//! - le **Bassin génétique** : il consomme les larves et la biomasse et en fait les unités de la horde ;
//! - l'**Essaimoir**, comme le Spatioport : combien de hordes la couvée a en marche en même temps, et combien d'unités
//!   dans chacune ;
//! - la **Frontière**, comme le Périmètre : ses tourelles vivantes, les Aiguillons contre ce qui roule et les
//!   Sporuleurs contre ce qui vole, qui défendent la couvée quand une flotte l'attaque.
//!
//! Les bâtiments sont au niveau de la couvée (elle grandit d'elle-même, D654). D903 : pas de Cœur ; comme une base ou
//! un bastion, la couvée est faite de ses bâtiments, chacun avec sa barre de fonctionnement et sa barre de dégâts, et la
//! couvée a les siennes, qui les rassemblent. Ses dégâts (ce que les colons et les bastions lui ont ôté, la « santé »
//! partagée du serveur, D682) se répartissent sur ses bâtiments, la Frontière en premier. Tous les chiffres sont
//! PROVISOIRES (Q-K133, Q-K134), le nom de l'Essaimoir aussi.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::armes::Contre;
use crate::donnees::Donnees;

/// D1109 (Jonathan, 15/12 : « passe toutes les tourelles en Fortifiée, il faudra rework les tourelles des zergs pour
/// qu'elles soient sur le même système que celui des terranes (perçante, etc.) ») : les tourelles vivantes de la
/// Frontière sont des tourelles du système terran (D841, D972) : une famille (son type d'attaque), contre le sol
/// (l'Aiguillon) ou contre l'air (le Sporuleur), une génération ; leur puissance et leurs tirs sont ceux de
/// leur armure celle des bâtiments (Fortifiée). Elles ne prennent pas de munitions. Leur puissance par génération est
/// la leur (la Gen. I d'une couvée de niveau 1 vaut l'ancienne tourelle vivante, 15 points), leurs tirs ceux de
/// `[tourelles]`.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct TourellesCouvee {
    /// Les familles, dans l'ordre où les couvées les prennent : la k-ième tourelle de la couvée n° r est de la famille
    /// (r + k) modulo leur nombre (parmi celles qui visent ce qu'elle vise : le Siège ne vise pas l'air).
    pub familles: Vec<String>,
    /// Le niveau de la couvée à partir duquel ses tourelles sont de génération II (avant : génération I).
    pub generation_ii_niveau: usize,
    /// Leur puissance (points, × `puissance_par_point` au combat), en génération I puis II.
    pub puissance: Vec<f64>,
}

/// Les règles des bâtiments d'une couvée (bloc `[couvee]` de `donnees/front.toml`). PROVISOIRE (Q-K133).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesCouvee {
    /// Couveuse : places de reines, `reines_base` au niveau 1, puis `reines_par_niveau` de plus à chaque niveau.
    pub reines_base: usize,
    pub reines_par_niveau: usize,
    /// Une reine prend une génération tous les `generation_s` (secondes réelles), jusqu'à la dernière de `larves_h`.
    #[ts(type = "number")]
    pub generation_s: i64,
    /// Les larves qu'une reine pond par heure réelle, à chaque génération (I, II…). D903 : génération II au plus
    /// pendant le développement.
    pub larves_h: Vec<f64>,
    /// Extracteur : la biomasse produite par heure réelle, `biomasse_base_h` au niveau 1 puis `biomasse_par_niveau_h`
    /// de plus à chaque niveau.
    pub biomasse_base_h: f64,
    pub biomasse_par_niveau_h: f64,
    /// Bassin génétique : une unité coûte une larve et `biomasse_par_unite` de biomasse ; il en fait au plus
    /// `bassin_base_h` par heure au niveau 1, puis `bassin_par_niveau_h` de plus à chaque niveau.
    pub biomasse_par_unite: f64,
    pub bassin_base_h: f64,
    pub bassin_par_niveau_h: f64,
    /// La part des dégâts de la couvée que prend chaque bâtiment, en poids (la Frontière, devant, en prend plus).
    pub poids_degats: Vec<(String, f64)>,
    /// Essaimoir : hordes en marche en même temps, `hordes_base` puis une de plus tous les `hordes_tous_les` niveaux.
    pub hordes_base: usize,
    pub hordes_tous_les: usize,
    /// Essaimoir : unités dans une horde, `unites_base` au niveau 1, puis `unites_par_niveau` de plus à chaque niveau.
    pub unites_base: usize,
    pub unites_par_niveau: usize,
    /// Frontière : Aiguillons (contre le sol) et Sporuleurs (contre les airs), `…_base` au niveau 1 puis
    /// `…_par_niveau` de plus à chaque niveau.
    pub aiguillons_base: usize,
    pub aiguillons_par_niveau: usize,
    pub sporuleurs_base: usize,
    pub sporuleurs_par_niveau: usize,
    pub tourelles: TourellesCouvee,
    /// D1320 (lot L1) : la production de la couvée (larves, biomasse, Bassin) multipliée par ce facteur.
    #[serde(default = "un")]
    pub production_x: f64,
    /// D1320 : attirée par un bastion, elle y jette ses masses (D1113) : sa production est multipliée par ce facteur (à la
    /// place de l'ancien `echelle_bastion`, qui multipliait les unités sans les produire).
    #[serde(default = "un")]
    pub production_bastion_x: f64,
    /// D1320 : le stock d'unités prêtes tient au plus ce nombre de fois les unités d'une horde de son Essaimoir ; les
    /// larves et la biomasse, autant d'unités à faire.
    #[serde(default = "soixante_quatre")]
    pub stock_max_x: f64,
    /// D1321 (lot L2) : grandir coûte de la biomasse : par heure, cette part de ce que son Extracteur tire à pleine santé
    /// et à plein rythme. Ce qu'elle ne paie pas, elle ne le grandit pas (sa naissance recule d'autant).
    #[serde(default = "croissance_part")]
    pub croissance_part: f64,
    /// D1321 : blessée, elle se soigne de `soin_pct_h` points par heure au plus, chacun pour `biomasse_par_pct` de biomasse.
    #[serde(default)]
    pub soin_pct_h: f64,
    #[serde(default)]
    pub biomasse_par_pct: f64,
    /// D1321 : chaque tourelle vivante de sa Frontière (Aiguillon, Sporuleur) coûte cette biomasse ; perdue au combat, elle
    /// est refaite.
    #[serde(default)]
    pub biomasse_par_tourelle: f64,
    /// D1322 (lot L3) : le grand nid (la couvée de l'Essaim de la planète la plus proche du centre du nid, `carte.nid`)
    /// fait `reines_jour` reines par jour ; il en garde `reserve_reines` au plus, et les envoie aux couvées de son Essaim
    /// qui ont une place de reine vide. Sans grand nid, plus de nouvelles reines.
    #[serde(default)]
    pub reines_jour: f64,
    #[serde(default)]
    pub reserve_reines: f64,
    /// D1322 : un essaimage refonde une couvée détruite (au plus tôt `repousse_s` après) : la couvée de son Essaim la plus
    /// proche, qui a au moins `essaimage_seuil_hordes` hordes de son Essaimoir en stock, y envoie
    /// `essaimage_hordes` hordes d'unités, `essaimage_biomasse` de biomasse et une reine du grand nid. Les nids des
    /// événements (D639) éclosent de la même façon : sans couvée pour payer, ils n'éclosent pas.
    #[serde(default)]
    pub essaimage_hordes: f64,
    #[serde(default)]
    pub essaimage_seuil_hordes: f64,
    #[serde(default)]
    pub essaimage_biomasse: f64,
    /// D1320 : le stock de départ d'une couvée qui n'en avait pas (une couvée d'avant L1, ou une nouvelle) : ce nombre de
    /// hordes de son Essaimoir.
    #[serde(default = "un")]
    pub dotation_hordes: f64,
    /// D939 : inactive (rien à attaquer), sa Couveuse pond à cette part de son rythme (« elle se développe très
    /// lentement, pour être prête si une de ses sœurs tombe »).
    pub rythme_inactive: f64,
}

/// D939 : où en est la horde d'une couvée, de 0 à 1 : le temps passé depuis la dernière sortie (`depuis`), au
/// ralenti depuis qu'elle est inactive (`pause`), sur le temps de remplir son Essaimoir (`plein_s`).
pub fn avancement_horde(
    d: &Donnees,
    depuis: i64,
    pause: Option<i64>,
    plein_s: i64,
    instant: i64,
) -> f64 {
    let actif = pause.unwrap_or(instant).min(instant) - depuis;
    let lent = pause.map_or(0, |p| (instant - p).max(0)) as f64 * d.front.couvee.rythme_inactive;
    ((actif as f64 + lent) / plein_s.max(1) as f64).clamp(0.0, 1.0)
}

/// Une reine de la Couveuse.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Reine {
    /// Sa place dans la Couveuse (à partir de 0).
    pub place: usize,
    /// Quand elle est née (heure du jeu) : avec la couvée, ou quand sa place s'est ouverte.
    #[ts(type = "number")]
    pub nee_le: i64,
    /// Sa génération, à partir de 1.
    pub generation: usize,
    /// Les larves qu'elle pond par heure réelle.
    pub larves_h: f64,
}

/// Les bâtiments d'une couvée, dans l'ordre de sa page.
pub const EXTRACTEUR: &str = "extracteur";
pub const COUVEUSE: &str = "couveuse";
pub const BASSIN: &str = "bassin";
pub const ESSAIMOIR: &str = "essaimoir";
pub const FRONTIERE: &str = "frontiere";
pub const BATIMENTS: [&str; 5] = [EXTRACTEUR, COUVEUSE, BASSIN, ESSAIMOIR, FRONTIERE];

/// Un bâtiment de la couvée : sa barre de fonctionnement et sa barre de dégâts (0 à 100).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BatimentCouvee {
    pub id: String,
    pub fonctionnement_pct: f64,
    pub degats_pct: f64,
}

/// Ce que produit la couvée par heure réelle, ses bâtiments abîmés compris.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProductionCouvee {
    pub larves_h: f64,
    pub biomasse_h: f64,
    /// Ce que le Bassin génétique peut faire au plus, et ce qu'il fait (selon les larves et la biomasse).
    pub bassin_h: f64,
    pub unites_h: f64,
}

fn regles(d: &Donnees) -> &ReglesCouvee {
    &d.front.couvee
}

fn un() -> f64 {
    1.0
}

fn soixante_quatre() -> f64 {
    64.0
}

fn croissance_part() -> f64 {
    0.1
}

/// D1320 (lot L1, ETUDE-ECONOMIES-CAMPS § 4.2 ; Jonathan, 17/12 : « une traçabilité de A à Z sans possibilité de faire
/// spawn illimité ») : le stock d'une couvée, tenu par le serveur (colonne `couvees.stock`). La Couveuse pond les larves,
/// l'Extracteur tire la biomasse, le Bassin génétique en fait des unités prêtes (une larve et `biomasse_par_unite` de
/// biomasse chacune) ; une horde part avec des unités prises sur ce stock, ses survivantes y reviennent. Les compteurs
/// tiennent la trace : unités = dotation + produites − parties + rentrées.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export)]
pub struct StockCouvee {
    pub biomasse: f64,
    pub larves: f64,
    /// Les unités prêtes, toutes classes confondues (une horde les prend selon sa composition).
    pub unites: f64,
    /// Jusqu'où le stock est calculé (heure du jeu).
    #[ts(type = "number")]
    pub calcule_le: i64,
    /// Les survivantes d'une horde, en route vers la couvée : (arrivée, unités).
    #[serde(default)]
    #[ts(type = "Array<[number, number]>")]
    pub retours: Vec<(i64, f64)>,
    #[serde(default)]
    pub dotation: f64,
    #[serde(default)]
    pub produites: f64,
    #[serde(default)]
    pub parties: f64,
    #[serde(default)]
    pub mortes: f64,
    #[serde(default)]
    pub rentrees: f64,
    /// D1321 (lot L2) : les unités de sa garde tuées chez elle (elles sortent du stock).
    #[serde(default)]
    pub garde_mortes: f64,
    /// D1321 : ses tourelles vivantes debout (aucune : pas encore comptées, elle a toutes celles de son niveau).
    #[serde(default)]
    pub tourelles: Option<usize>,
    #[serde(default)]
    pub tourelles_faites: usize,
    /// D1321 : la biomasse déjà mise dans la prochaine tourelle.
    #[serde(default)]
    pub tourelle_avance: f64,
    #[serde(default)]
    pub tourelles_perdues: usize,
    /// D1321 : la biomasse qu'elle a mise à grandir, à se soigner, et le temps de croissance qu'elle n'a pas pu payer.
    #[serde(default)]
    pub biomasse_croissance: f64,
    #[serde(default)]
    pub biomasse_soins: f64,
    #[serde(default)]
    #[ts(type = "number")]
    pub retard_s: i64,
    /// D1322 (lot L3) : ses reines (aucune : pas encore comptées, une par place ouverte).
    #[serde(default)]
    pub reines: Option<usize>,
    #[serde(default)]
    pub reines_recues: usize,
    /// D1322 : le grand nid : les reines prêtes à partir, celles qu'il a faites, et jusqu'où il les a comptées.
    #[serde(default)]
    pub reserve_reines: f64,
    #[serde(default)]
    pub reines_faites: usize,
    #[serde(default)]
    #[ts(type = "number")]
    pub reines_le: i64,
}

impl StockCouvee {
    /// Le stock de départ d'une couvée de ce niveau, à cet instant : `dotation_hordes` hordes de son Essaimoir.
    pub fn dote(d: &Donnees, niveau: usize, instant: i64) -> StockCouvee {
        let n = capacite(d, niveau) as f64 * regles(d).dotation_hordes.max(0.0);
        StockCouvee {
            unites: n,
            dotation: n,
            calcule_le: instant,
            ..StockCouvee::default()
        }
    }

    /// La trace tient : unités prêtes = dotation + produites − parties + rentrées − garde tuée (D1321).
    pub fn trace_tient(&self) -> bool {
        let attendu =
            self.dotation + self.produites - self.parties + self.rentrees - self.garde_mortes;
        (self.unites - attendu).abs() < 1e-6
    }

    /// D1322 : une couvée refondée par un essaimage : les unités, la biomasse et la reine qu'il lui a portées.
    pub fn essaimee(unites: f64, biomasse: f64, instant: i64) -> StockCouvee {
        StockCouvee {
            unites,
            dotation: unites,
            biomasse,
            calcule_le: instant,
            reines: Some(1),
            reines_recues: 1,
            ..StockCouvee::default()
        }
    }

    /// D1322 : ses places de reine vides à ce niveau.
    pub fn places_vides(&self, d: &Donnees, niveau: usize) -> usize {
        let places = places_reines(d, niveau);
        places.saturating_sub(self.reines.unwrap_or(places))
    }

    /// D1322 : le grand nid fait ses reines jusqu'à `instant` (au plus `reserve_reines` prêtes).
    pub fn pondre_reines(&mut self, d: &Donnees, instant: i64) -> usize {
        let r = regles(d);
        let depuis = if self.reines_le > 0 {
            self.reines_le
        } else {
            instant
        };
        let avant = self.reserve_reines.floor();
        let plafond = r.reserve_reines.max(0.0);
        self.reserve_reines = (self.reserve_reines
            + r.reines_jour.max(0.0) * (instant - depuis).max(0) as f64 / 86_400.0)
            .min(plafond.max(self.reserve_reines));
        self.reines_le = instant.max(self.reines_le);
        let faites = (self.reserve_reines.floor() - avant).max(0.0) as usize;
        self.reines_faites += faites;
        faites
    }

    /// D1322 : prend une reine prête du grand nid (faux s'il n'en a pas).
    pub fn donner_reine(&mut self) -> bool {
        if self.reserve_reines + 1e-9 < 1.0 {
            return false;
        }
        self.reserve_reines -= 1.0;
        true
    }

    /// D1321 : sa garde a perdu `n` unités chez elle.
    pub fn perdre_garde(&mut self, n: f64) {
        let n = n.clamp(0.0, self.unites);
        self.unites -= n;
        self.garde_mortes += n;
    }

    /// D1321 : `n` de ses tourelles vivantes sont tombées.
    pub fn perdre_tourelles(&mut self, d: &Donnees, niveau: usize, n: usize) {
        let debout = self
            .tourelles
            .unwrap_or_else(|| nombre_tourelles(d, niveau));
        let n = n.min(debout);
        self.tourelles = Some(debout - n);
        self.tourelles_perdues += n;
    }

    /// Une horde part avec `n` unités : faux (rien ne change) si le stock n'en a pas assez.
    pub fn prendre(&mut self, n: f64) -> bool {
        if n <= 0.0 || self.unites + 1e-9 < n {
            return false;
        }
        self.unites = (self.unites - n).max(0.0);
        self.parties += n;
        true
    }

    /// Les `survivantes` d'une horde de `parties` unités rentrent à `arrivee` ; les autres sont mortes.
    pub fn rentrer(&mut self, parties: f64, survivantes: f64, arrivee: i64) {
        let s = survivantes.clamp(0.0, parties.max(0.0));
        self.mortes += parties.max(0.0) - s;
        if s > 0.0 {
            self.retours.push((arrivee, s));
        }
    }
}

/// D1320 : le rythme de production d'une couvée : 1 active ; endormie (rien à sa portée, D901), `rythme_inactive` ;
/// attirée par un bastion (D938), `cadence_bastion × production_bastion_x`, et `cadence_front` de plus sur le front
/// principal de l'Esprit (D1179).
pub fn rythme(d: &Donnees, active: bool, attiree: bool, front: bool) -> f64 {
    let h = &d.front.hordes;
    if !active {
        return regles(d).rythme_inactive.clamp(0.0, 1.0);
    }
    if !attiree {
        return 1.0;
    }
    let front = if front { h.cadence_front.max(1.0) } else { 1.0 };
    h.cadence_bastion.max(1.0) * regles(d).production_bastion_x.max(0.0) * front
}

/// D1320 : les unités qu'une couvée de ce niveau met dans une horde : contre un bastion, `echelle_bastion` hordes de son
/// Essaimoir (D1113, elle y jette ses masses) ; sinon, une.
pub fn taille_horde(d: &Donnees, niveau: usize, bastion: bool) -> f64 {
    let k = if bastion {
        d.front.hordes.echelle_bastion.max(1.0)
    } else {
        1.0
    };
    capacite(d, niveau) as f64 * k
}

/// D1320 : le temps (s) qu'il faut à une couvée pour produire `n` unités à ce rythme, à cet instant.
pub fn temps_pour(d: &Donnees, nee_le: i64, sante: f64, rythme: f64, n: f64, instant: i64) -> i64 {
    let par_h = production(d, nee_le, sante, instant).unites_h
        * rythme.max(0.0)
        * regles(d).production_x.max(0.0);
    if n <= 0.0 {
        return 0;
    }
    if par_h <= 0.0 {
        return i64::MAX / 4;
    }
    (n / par_h * 3600.0).ceil() as i64
}

/// D1321 : le nombre de tourelles vivantes de sa Frontière à ce niveau.
pub fn nombre_tourelles(d: &Donnees, niveau: usize) -> usize {
    aiguillons(d, niveau) + sporuleurs(d, niveau)
}

/// D1320 : le plus d'unités prêtes que garde une couvée de ce niveau.
pub fn stock_max(d: &Donnees, niveau: usize) -> f64 {
    capacite(d, niveau) as f64 * regles(d).stock_max_x.max(1.0)
}

/// D1320 : fait avancer le stock jusqu'à `a`, au `rythme` donné (1 : active ; `rythme_inactive` ; attirée par un bastion :
/// `cadence_bastion × production_bastion_x`), heure par heure ; les survivantes arrivées rentrent. Rend les unités
/// produites.
/// D1321 (lot L2) : la biomasse passe d'abord à grandir (sa part, `croissance_part` ; ce qu'elle ne peut pas payer recule
/// sa naissance `nee_le` d'autant), puis à se soigner (`sante` remonte), puis à refaire ses tourelles, enfin au Bassin.
pub fn avancer_stock(
    d: &Donnees,
    stock: &mut StockCouvee,
    nee_le: &mut i64,
    sante: &mut f64,
    rythme: f64,
    a: i64,
) -> f64 {
    let r = regles(d);
    let par_unite = r.biomasse_par_unite.max(0.0);
    let mut t = stock.calcule_le.max(*nee_le);
    let mut faites = 0.0;
    while t < a {
        let dt = (a - t).min(3600);
        let h = dt as f64 / 3600.0;
        let niveau = crate::hordes::niveau(d, *nee_le, t);
        let max = stock_max(d, niveau);
        // D1322 : sa Couveuse ne pond qu'avec ses reines.
        let p = production_reines(d, *nee_le, *sante, t, stock.reines);
        let k = rythme.max(0.0) * r.production_x.max(0.0) * h;
        stock.larves = (stock.larves + p.larves_h * k).min(max);
        stock.biomasse = (stock.biomasse + p.biomasse_h * k).min(max * par_unite.max(1.0));
        // D1321 : grandir se paie (sa part de ce que tire un Extracteur à pleine santé, à plein rythme).
        let cout = production(d, *nee_le, 1.0, t).biomasse_h * r.croissance_part.max(0.0) * h;
        if cout > 0.0 {
            let paye = stock.biomasse.min(cout);
            stock.biomasse -= paye;
            stock.biomasse_croissance += paye;
            let retard = ((1.0 - paye / cout) * dt as f64).round() as i64;
            *nee_le += retard;
            stock.retard_s += retard;
        }
        // D1321 : se soigner se paie.
        if *sante > 0.0 && *sante < 1.0 && r.soin_pct_h > 0.0 {
            let voulu = (r.soin_pct_h * h).min((1.0 - *sante) * 100.0);
            let possible = if r.biomasse_par_pct > 0.0 {
                stock.biomasse / r.biomasse_par_pct
            } else {
                voulu
            };
            let pct = voulu.min(possible).max(0.0);
            stock.biomasse = (stock.biomasse - pct * r.biomasse_par_pct).max(0.0);
            stock.biomasse_soins += pct * r.biomasse_par_pct;
            *sante = (*sante + pct / 100.0).min(1.0);
        }
        // D1321 : ses tourelles vivantes, refaites une à une : tant qu'il en manque, la moitié de la biomasse libre y va.
        let voulues = nombre_tourelles(d, niveau);
        let mut debout = stock.tourelles.unwrap_or(voulues);
        if debout < voulues {
            let part = stock.biomasse * 0.5;
            stock.biomasse -= part;
            stock.tourelle_avance += part;
            while debout < voulues && stock.tourelle_avance + 1e-9 >= r.biomasse_par_tourelle {
                stock.tourelle_avance = (stock.tourelle_avance - r.biomasse_par_tourelle).max(0.0);
                debout += 1;
                stock.tourelles_faites += 1;
            }
            if debout >= voulues {
                stock.biomasse += stock.tourelle_avance;
                stock.tourelle_avance = 0.0;
            }
        }
        stock.tourelles = Some(debout);
        let possible = if par_unite > 0.0 {
            stock.biomasse / par_unite
        } else {
            f64::INFINITY
        };
        let n = (p.bassin_h * k)
            .min(stock.larves)
            .min(possible)
            .min((max - stock.unites).max(0.0))
            .max(0.0);
        stock.unites += n;
        stock.larves -= n;
        stock.biomasse = (stock.biomasse - n * par_unite).max(0.0);
        stock.produites += n;
        faites += n;
        t += dt;
    }
    let (arrivees, encore): (Vec<_>, Vec<_>) = std::mem::take(&mut stock.retours)
        .into_iter()
        .partition(|(q, _)| *q <= a);
    for (_, n) in arrivees {
        stock.unites += n;
        stock.rentrees += n;
    }
    stock.retours = encore;
    stock.calcule_le = stock.calcule_le.max(a);
    faites
}

fn au_niveau(base: usize, par_niveau: usize, niveau: usize) -> usize {
    base + par_niveau * niveau.max(1).saturating_sub(1)
}

/// D1152 (Jonathan, 17/12, Q-K234 : « fais-les grandir de manière organique, un niveau pour l'un puis un niveau pour
/// l'autre, afin de simuler une progression réaliste ») : le niveau d'une couvée est la somme de ceux de ses cinq
/// bâtiments (D1151). Ils grandissent chacun à son tour, dans l'ordre de `BATIMENTS` : un bâtiment prend un niveau
/// tous les `palier_s` / 5. Partout, le « niveau » d'une couvée est cette somme (5 à 25) ; chaque pouvoir prend le
/// niveau de son bâtiment (`niveau_de`).
pub fn niveau_min() -> usize {
    BATIMENTS.len()
}

/// Le plus haut niveau d'une couvée : tous ses bâtiments au dernier niveau. D1193 : plus de 5/5, ils montent comme ceux
/// des Terrans (`niveau_batiment_max`, 100).
pub fn niveau_max(d: &Donnees) -> usize {
    BATIMENTS.len() * d.flottes.combat.niveau_batiment_max.max(1)
}

/// Le niveau d'une couvée de cet âge (secondes réelles depuis sa naissance).
pub fn niveau_age(d: &Donnees, age: i64) -> usize {
    let palier = d.flottes.combat.palier_s.max(1);
    let pas = (age.max(0).saturating_mul(BATIMENTS.len() as i64) / palier) as usize;
    (niveau_min() + pas).min(niveau_max(d))
}

/// Le niveau d'un bâtiment dans une couvée de ce niveau (la somme) : 1, puis un de plus à chaque tour.
pub fn niveau_de(niveau: usize, id: &str) -> usize {
    let n = BATIMENTS.len();
    let i = BATIMENTS.iter().position(|b| *b == id).unwrap_or(0);
    let pas = niveau.saturating_sub(n);
    if pas > i {
        (pas - 1 - i) / n + 2
    } else {
        1
    }
}

/// L'âge (secondes) où le bâtiment `id` d'une couvée atteint ce niveau.
pub fn age_du_niveau(d: &Donnees, id: &str, niveau: usize) -> i64 {
    if niveau <= 1 {
        return 0;
    }
    let n = BATIMENTS.len();
    let i = BATIMENTS.iter().position(|b| *b == id).unwrap_or(0);
    let pas = (n * (niveau - 2) + i + 1) as i64;
    let palier = d.flottes.combat.palier_s.max(1);
    (pas * palier + n as i64 - 1) / n as i64
}

/// Les places de reines de la Couveuse dans une couvée de ce niveau.
pub fn places_reines(d: &Donnees, niveau: usize) -> usize {
    let r = regles(d);
    au_niveau(
        r.reines_base,
        r.reines_par_niveau,
        niveau_de(niveau, COUVEUSE),
    )
}

/// Les reines d'une couvée née à `nee_le`, à cet instant : une par place ouverte. La place `k` s'ouvre au niveau où
/// la Couveuse en a assez ; sa reine y naît, puis prend une génération tous les `generation_s`.
pub fn reines(d: &Donnees, nee_le: i64, instant: i64) -> Vec<Reine> {
    let r = regles(d);
    let niveau = crate::hordes::niveau(d, nee_le, instant);
    let derniere = r.larves_h.len().max(1);
    (0..places_reines(d, niveau))
        .map(|place| {
            // Le premier niveau où la place existe.
            let ouverte = if place < r.reines_base {
                1
            } else {
                1 + (place + 1 - r.reines_base).div_ceil(r.reines_par_niveau.max(1))
            };
            let nee = nee_le + age_du_niveau(d, COUVEUSE, ouverte);
            let age = (instant - nee).max(0);
            let generation = (1 + (age / r.generation_s.max(1)) as usize).min(derniere);
            Reine {
                place,
                nee_le: nee,
                generation,
                larves_h: r.larves_h.get(generation - 1).copied().unwrap_or(0.0),
            }
        })
        .collect()
}

/// Les larves que pond toute la Couveuse par heure réelle (intacte).
pub fn larves_h(d: &Donnees, nee_le: i64, instant: i64) -> f64 {
    reines(d, nee_le, instant).iter().map(|r| r.larves_h).sum()
}

/// D903 : les dégâts de chaque bâtiment, la couvée ayant encore `sante` (0 à 1) : ses dégâts (1 − santé) répartis
/// selon `poids_degats`, aucun au-delà de 100 % (le surplus va aux autres) ; leur moyenne est celle de la couvée.
pub fn degats(d: &Donnees, sante: f64) -> Vec<(&'static str, f64)> {
    let r = regles(d);
    let poids = |id: &str| {
        r.poids_degats
            .iter()
            .find(|(b, _)| b == id)
            .map_or(1.0, |(_, w)| w.max(0.0))
    };
    let total = (1.0 - sante).clamp(0.0, 1.0) * 100.0 * BATIMENTS.len() as f64;
    let mut pleins: Vec<&str> = Vec::new();
    let mut reste = total;
    // Remplissage par paliers : un bâtiment à 100 % n'en prend plus, les autres se partagent le reste.
    for _ in 0..BATIMENTS.len() {
        let somme: f64 = BATIMENTS
            .iter()
            .filter(|b| !pleins.contains(b))
            .map(|b| poids(b))
            .sum();
        if somme <= 0.0 {
            break;
        }
        let k = reste / somme;
        let deborde: Vec<&str> = BATIMENTS
            .iter()
            .copied()
            .filter(|b| !pleins.contains(b) && k * poids(b) > 100.0)
            .collect();
        if deborde.is_empty() {
            break;
        }
        reste -= 100.0 * deborde.len() as f64;
        pleins.extend(deborde);
    }
    let somme: f64 = BATIMENTS
        .iter()
        .filter(|b| !pleins.contains(b))
        .map(|b| poids(b))
        .sum();
    let k = if somme > 0.0 {
        reste.max(0.0) / somme
    } else {
        0.0
    };
    BATIMENTS
        .iter()
        .map(|&b| {
            let x = if pleins.contains(&b) {
                100.0
            } else {
                (k * poids(b)).min(100.0)
            };
            (b, x)
        })
        .collect()
}

fn degats_de(d: &Donnees, sante: f64, id: &str) -> f64 {
    degats(d, sante)
        .into_iter()
        .find(|(b, _)| *b == id)
        .map_or(0.0, |(_, x)| x)
}

/// D903 : ce que produit la couvée : les larves de la Couveuse, la biomasse de l'Extracteur, et les unités que le
/// Bassin génétique en fait (le moins des trois : larves, biomasse, sa capacité), chaque bâtiment au prorata de ses
/// dégâts.
pub fn production(d: &Donnees, nee_le: i64, sante: f64, instant: i64) -> ProductionCouvee {
    production_reines(d, nee_le, sante, instant, None)
}

/// D1322 (lot L3) : comme `production`, avec seulement ses `reines` premières reines (les plus anciennes) ; aucune
/// borne : une par place ouverte.
pub fn production_reines(
    d: &Donnees,
    nee_le: i64,
    sante: f64,
    instant: i64,
    reines_presentes: Option<usize>,
) -> ProductionCouvee {
    let r = regles(d);
    let niveau = crate::hordes::niveau(d, nee_le, instant);
    let marche = |id: &str| 1.0 - degats_de(d, sante, id) / 100.0;
    let plus = |id: &str| (niveau_de(niveau, id) - 1) as f64;
    let pondent: f64 = reines(d, nee_le, instant)
        .iter()
        .take(reines_presentes.unwrap_or(usize::MAX))
        .map(|q| q.larves_h)
        .sum();
    let larves = pondent * marche(COUVEUSE);
    let biomasse =
        (r.biomasse_base_h + r.biomasse_par_niveau_h * plus(EXTRACTEUR)) * marche(EXTRACTEUR);
    let bassin = (r.bassin_base_h + r.bassin_par_niveau_h * plus(BASSIN)) * marche(BASSIN);
    let unites = larves
        .min(biomasse / r.biomasse_par_unite.max(0.01))
        .min(bassin)
        .max(0.0);
    ProductionCouvee {
        larves_h: larves,
        biomasse_h: biomasse,
        bassin_h: bassin,
        unites_h: unites,
    }
}

/// D903 : les bâtiments de la couvée, leurs barres de fonctionnement et de dégâts. Le fonctionnement est ce que le
/// bâtiment donne de ce qu'il donnerait intact ; pour le Bassin génétique, ce qu'il fait de ce qu'il pourrait faire
/// intact (il attend les larves ou la biomasse).
pub fn batiments(d: &Donnees, nee_le: i64, sante: f64, instant: i64) -> Vec<BatimentCouvee> {
    let r = regles(d);
    let niveau = crate::hordes::niveau(d, nee_le, instant);
    let p = production(d, nee_le, sante, instant);
    let bassin_intact =
        r.bassin_base_h + r.bassin_par_niveau_h * (niveau_de(niveau, BASSIN) - 1) as f64;
    degats(d, sante)
        .into_iter()
        .map(|(id, x)| {
            let fonctionnement = if id == BASSIN {
                if bassin_intact > 0.0 {
                    (p.unites_h / bassin_intact * 100.0).min(100.0)
                } else {
                    0.0
                }
            } else {
                100.0 - x
            };
            BatimentCouvee {
                id: id.to_string(),
                fonctionnement_pct: fonctionnement,
                degats_pct: x,
            }
        })
        .collect()
}

/// D903 : les barres de la couvée : la moyenne du fonctionnement de ses bâtiments, et celle de leurs dégâts.
pub fn etat(d: &Donnees, nee_le: i64, sante: f64, instant: i64) -> (f64, f64) {
    let b = batiments(d, nee_le, sante, instant);
    let n = b.len().max(1) as f64;
    (
        b.iter().map(|x| x.fonctionnement_pct).sum::<f64>() / n,
        b.iter().map(|x| x.degats_pct).sum::<f64>() / n,
    )
}

/// Essaimoir : les hordes qu'une couvée de ce niveau peut avoir en marche en même temps.
pub fn hordes_max(d: &Donnees, niveau: usize) -> usize {
    let r = regles(d);
    r.hordes_base + (niveau_de(niveau, ESSAIMOIR) - 1) / r.hordes_tous_les.max(1)
}

/// Essaimoir : les unités d'une horde d'une couvée de ce niveau.
pub fn capacite(d: &Donnees, niveau: usize) -> usize {
    let r = regles(d);
    au_niveau(
        r.unites_base,
        r.unites_par_niveau,
        niveau_de(niveau, ESSAIMOIR),
    )
}

/// Frontière : ses Aiguillons et ses Sporuleurs dans une couvée de ce niveau.
pub fn aiguillons(d: &Donnees, niveau: usize) -> usize {
    let r = regles(d);
    au_niveau(
        r.aiguillons_base,
        r.aiguillons_par_niveau,
        niveau_de(niveau, FRONTIERE),
    )
}

pub fn sporuleurs(d: &Donnees, niveau: usize) -> usize {
    let r = regles(d);
    au_niveau(
        r.sporuleurs_base,
        r.sporuleurs_par_niveau,
        niveau_de(niveau, FRONTIERE),
    )
}

/// D1112, D1151, D1152 : le niveau de la couvée comme structure : la somme des niveaux de ses cinq bâtiments (5 à 25),
/// le même que partout ailleurs.
pub fn niveau_structure(_d: &Donnees, niveau: usize) -> u32 {
    niveau.max(niveau_min()) as u32
}

/// D1109 : les tourelles de la Frontière de la couvée n° `ruche` à ce niveau, Aiguillons puis Sporuleurs : leur genre
/// (« aiguillon », « sporuleur ») et leur objet de tourelle (`tourelle_percante_sol_1`…).
pub fn tourelles(d: &Donnees, ruche: usize, niveau: usize) -> Vec<(&'static str, String)> {
    let r = &regles(d).tourelles;
    let generation = if niveau_de(niveau, FRONTIERE) >= r.generation_ii_niveau {
        2
    } else {
        1
    };
    let mut liste = Vec::new();
    for (genre, contre, n) in [
        ("aiguillon", Contre::Sol, aiguillons(d, niveau)),
        ("sporuleur", Contre::Air, sporuleurs(d, niveau)),
    ] {
        let familles: Vec<&String> = r
            .familles
            .iter()
            .filter(|f| {
                d.flottes
                    .tourelles
                    .familles
                    .iter()
                    .any(|t| &t.id == *f && t.contre.contains(&contre))
            })
            .collect();
        if familles.is_empty() {
            continue;
        }
        for k in 0..n {
            let famille = familles[(ruche + k) % familles.len()];
            liste.push((genre, crate::armes::objet(famille, contre, generation)));
        }
    }
    liste
}

/// D903 : les tourelles de la Frontière encore debout, selon ses dégâts (arrondi au plus proche).
pub fn debout(d: &Donnees, n: usize, sante: f64) -> usize {
    let marche = 1.0 - degats_de(d, sante, FRONTIERE) / 100.0;
    (n as f64 * marche).round() as usize
}

/// Le temps qu'il faut à la couvée, au rythme de son Bassin génétique à cet instant, pour faire une horde complète de
/// l'Essaimoir (en secondes réelles).
pub fn remplissage_s(d: &Donnees, nee_le: i64, sante: f64, instant: i64) -> i64 {
    let niveau = crate::hordes::niveau(d, nee_le, instant);
    let rythme = production(d, nee_le, sante, instant).unites_h.max(0.01);
    (capacite(d, niveau) as f64 / rythme * 3600.0).round() as i64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    /// D939 : inactive, une couvée continue de remplir sa horde, mais au ralenti (D1120 : au vingtième).
    #[test]
    fn inactive_elle_avance_au_ralenti() {
        let d = donnees();
        let lent = d.front.couvee.rythme_inactive;
        assert!(lent > 0.0 && lent < 1.0);
        let plein = 10_000;
        assert_eq!(avancement_horde(d, 0, None, plein, 5_000), 0.5);
        // En pause depuis 5 000 s : 5 000 s plus tard, elle n'a gagné que 5 000 × lent s de ponte.
        let a = avancement_horde(d, 0, Some(5_000), plein, 10_000);
        assert!(
            (a - (5_000.0 + 5_000.0 * lent) / 10_000.0).abs() < 1e-9,
            "{a}"
        );
        // Assez longtemps inactive, elle finit prête.
        assert_eq!(
            avancement_horde(d, 0, Some(5_000), plein, 5_000 + 120_000),
            1.0
        );
    }

    /// D902 : une couvée jeune a une reine de génération I ; en grandissant, elle en a d'autres, et les plus
    /// anciennes ont pris des générations : elle pond de plus en plus vite.
    #[test]
    fn les_reines_vieillissent_et_pondent_plus() {
        let d = donnees();
        let palier = d.flottes.combat.palier_s;
        let jeunes = reines(d, 0, 0);
        assert_eq!(jeunes.len(), places_reines(d, 1));
        assert!(jeunes.iter().all(|r| r.generation == 1 && r.nee_le == 0));
        let vieilles = reines(d, 0, palier * 10);
        // D1193 : plus de plafond à 5, les places suivent son âge.
        assert_eq!(vieilles.len(), places_reines(d, niveau_age(d, palier * 10)));
        assert!(vieilles.len() > jeunes.len());
        // La première est la plus âgée, donc de la plus haute génération ; les autres sont nées après.
        assert!(vieilles
            .windows(2)
            .all(|w| w[0].generation >= w[1].generation && w[0].nee_le <= w[1].nee_le));
        assert!(vieilles[0].generation > 1);
        assert!(larves_h(d, 0, palier * 10) > larves_h(d, 0, 0));
        // Une horde complète vient plus vite, et elle est plus grande.
        assert!(remplissage_s(d, 0, 1.0, palier * 10) < remplissage_s(d, 0, 1.0, 0));
        // D903 : génération II au plus pendant le développement.
        assert!(vieilles.iter().all(|r| r.generation <= 2));
        assert!(capacite(d, niveau_max(d)) > capacite(d, 1));
        assert!(hordes_max(d, niveau_max(d)) > hordes_max(d, 1));
        assert!(aiguillons(d, niveau_max(d)) > aiguillons(d, 1));
    }

    /// D903 : les dégâts de la couvée se répartissent sur ses bâtiments, la Frontière en premier ; leur moyenne est
    /// celle de la couvée, aucun au-delà de 100 %. Une couvée abîmée produit moins, et ses tourelles tombent.
    #[test]
    fn les_degats_de_la_couvee_vont_a_ses_batiments() {
        let d = donnees();
        for sante in [1.0, 0.9, 0.5, 0.2, 0.0] {
            let b = degats(d, sante);
            let moyenne = b.iter().map(|x| x.1).sum::<f64>() / b.len() as f64;
            assert!(
                (moyenne - (1.0 - sante) * 100.0).abs() < 1e-6,
                "{sante} {b:?}"
            );
            assert!(b.iter().all(|x| (0.0..=100.0 + 1e-9).contains(&x.1)));
        }
        let b = degats(d, 0.9);
        let f = b.iter().find(|x| x.0 == FRONTIERE).unwrap().1;
        assert!(b.iter().all(|x| x.1 <= f));
        let palier = d.flottes.combat.palier_s;
        let intacte = production(d, 0, 1.0, palier * 10);
        let abimee = production(d, 0, 0.5, palier * 10);
        assert!(intacte.unites_h > abimee.unites_h);
        assert!(remplissage_s(d, 0, 0.5, palier * 10) > remplissage_s(d, 0, 1.0, palier * 10));
        assert!(debout(d, 5, 0.5) < 5);
        assert_eq!(debout(d, 5, 1.0), 5);
        let (fonctionnement, degats_moyens) = etat(d, 0, 0.7, palier * 10);
        assert!((degats_moyens - 30.0).abs() < 1e-6);
        assert!(fonctionnement < 100.0);
        assert_eq!(batiments(d, 0, 1.0, 0).len(), BATIMENTS.len());
    }

    /// D1109 : les tourelles de la Frontière sont des tourelles terranes ; chaque couvée a son mélange de familles, le
    /// Sporuleur n'est jamais de Siège, la génération II vient au niveau dit ; au combat, elles sont Fortifiées.
    #[test]
    fn les_tourelles_de_la_couvee_sont_terranes() {
        let d = donnees();
        let une = tourelles(d, 0, 1);
        assert_eq!(une.len(), aiguillons(d, 1) + sporuleurs(d, 1));
        for (_, objet) in tourelles(d, 0, niveau_max(d)).iter().chain(&une) {
            assert!(
                crate::armes::lire(&d.flottes.tourelles, objet).is_some(),
                "{objet}"
            );
        }
        assert!(une.iter().all(|(_, o)| o.ends_with("_1")));
        let n = d.front.couvee.tourelles.generation_ii_niveau;
        assert!(tourelles(d, 0, niveau_min() * n)
            .iter()
            .all(|(_, o)| o.ends_with("_2")));
        assert!(tourelles(d, 3, niveau_max(d))
            .iter()
            .filter(|(g, _)| *g == "sporuleur")
            .all(|(_, o)| !o.contains("siege") && o.contains("_air_")));
        assert_ne!(tourelles(d, 0, 1), tourelles(d, 1, 1));
        let profil = crate::combat::profil_tourelle_couvee(d, &une[0].1);
        assert_eq!(profil.armure, crate::armes::Armure::Fortifiee);
        assert!(!profil.armes.is_empty());
    }

    /// D1320 (lot L1) : le stock se remplit au rythme de la couvée (jamais au-delà de son plafond), une horde y prend
    /// ses unités, ses survivantes y rentrent à leur arrivée, et la trace tient toujours.
    #[test]
    fn le_stock_de_la_couvee_se_remplit_et_se_vide() {
        let d = donnees();
        let jour = 86_400;
        let mut s = StockCouvee::dote(d, 1, 0);
        assert_eq!(s.unites, capacite(d, 1) as f64);
        let faites = avancer_stock(d, &mut s, &mut 0, &mut 1.0, 1.0, 3 * jour);
        let attendu = production(d, 0, 1.0, 0).unites_h * 72.0;
        assert!(
            faites > 0.5 * attendu && faites < 2.0 * attendu,
            "{faites} {attendu}"
        );
        assert!(s.trace_tient());
        // Endormie, elle pond au ralenti ; attirée par un bastion, bien plus vite.
        let mut lent = StockCouvee::dote(d, 1, 0);
        let mut vite = lent.clone();
        avancer_stock(
            d,
            &mut lent,
            &mut 0,
            &mut 1.0,
            rythme(d, false, false, false),
            3 * jour,
        );
        avancer_stock(
            d,
            &mut vite,
            &mut 0,
            &mut 1.0,
            rythme(d, true, true, false),
            3 * jour,
        );
        assert!(lent.produites < faites && vite.produites > faites);
        // Une horde prend ce que le stock a, pas plus.
        let avant = s.unites;
        assert!(!s.prendre(avant + 1.0));
        assert!(s.prendre(avant));
        assert_eq!(s.unites, 0.0);
        // Ses survivantes rentrent à leur arrivée ; les autres sont mortes.
        s.rentrer(avant, avant - 3.0, 3 * jour + 600);
        assert_eq!(s.mortes, 3.0);
        avancer_stock(d, &mut s, &mut 0, &mut 1.0, 0.0, 3 * jour + 300);
        assert_eq!(s.rentrees, 0.0);
        avancer_stock(d, &mut s, &mut 0, &mut 1.0, 0.0, 3 * jour + 600);
        assert_eq!(s.rentrees, avant - 3.0);
        assert!(s.trace_tient());
        // Le plafond : jamais plus de stock_max unités faites, même en un an.
        let mut plein = StockCouvee::dote(d, 1, 0);
        avancer_stock(d, &mut plein, &mut 0, &mut 1.0, 1.0, 365 * jour);
        let niveau = crate::hordes::niveau(d, 0, 365 * jour);
        assert!(plein.unites <= stock_max(d, niveau) + 1e-6);
    }

    /// D1320 : sans larves ou sans biomasse, rien ne se fait ; une couvée détruite (santé nulle) ne produit plus.
    #[test]
    fn sans_sante_rien_ne_se_fait() {
        let d = donnees();
        let mut s = StockCouvee::dote(d, 1, 0);
        assert_eq!(avancer_stock(d, &mut s, &mut 0, &mut 0.0, 1.0, 86_400), 0.0);
        assert_eq!(temps_pour(d, 0, 1.0, 1.0, 0.0, 0), 0);
        assert!(temps_pour(d, 0, 1.0, 1.0, 10.0, 0) > 0);
    }

    /// D1321 (lot L2) : grandir se paie : bien nourrie, elle grandit à son âge ; endormie, deux fois moins vite ; sans
    /// Extracteur (presque détruite), à peine.
    #[test]
    fn grandir_se_paie() {
        let d = donnees();
        let semaine = 7 * 86_400;
        let grandir = |rythme: f64, sante: f64| {
            let mut s = StockCouvee::dote(d, 1, 0);
            let (mut nee, mut sv) = (0, sante);
            avancer_stock(d, &mut s, &mut nee, &mut sv, rythme, semaine);
            (nee, s)
        };
        let (pleine, s) = grandir(1.0, 1.0);
        assert_eq!(pleine, 0, "bien nourrie, elle grandit à son âge");
        assert!(s.biomasse_croissance > 0.0);
        let (endormie, _) = grandir(rythme(d, false, false, false), 1.0);
        assert!(
            endormie > semaine / 3 && endormie < 2 * semaine / 3,
            "{endormie}"
        );
        let (affamee, _) = grandir(1.0, 0.02);
        assert!(affamee > endormie, "{affamee}");
        assert!(crate::hordes::niveau(d, affamee, semaine) <= crate::hordes::niveau(d, 0, semaine));
    }

    /// D1321 : blessée, elle se soigne en payant de la biomasse ; ses tourelles tombées sont refaites.
    #[test]
    fn soins_et_tourelles_se_paient() {
        let d = donnees();
        let r = regles(d);
        let mut s = StockCouvee::dote(d, 1, 0);
        s.perdre_tourelles(d, 1, 99);
        assert_eq!(s.tourelles, Some(0));
        assert_eq!(s.tourelles_perdues, nombre_tourelles(d, 1));
        let (mut nee, mut sante) = (0, 0.5);
        avancer_stock(d, &mut s, &mut nee, &mut sante, 1.0, 10 * 86_400);
        assert!(sante > 0.5, "{sante}");
        assert!((s.biomasse_soins - (sante - 0.5) * 100.0 * r.biomasse_par_pct).abs() < 1e-6);
        assert!(s.tourelles.unwrap() >= nombre_tourelles(d, 1));
        // Un mois plus tard, sa Frontière suit son niveau, qui grandit encore (à 10 % près).
        avancer_stock(d, &mut s, &mut nee, &mut sante, 1.0, 40 * 86_400);
        let niveau = crate::hordes::niveau(d, nee, 40 * 86_400);
        let debout = s.tourelles.unwrap();
        assert!(debout * 10 >= nombre_tourelles(d, niveau) * 9, "{debout}");
        assert!(s.tourelles_faites >= nombre_tourelles(d, 1));
        // Sa garde tuée sort du stock ; la trace tient.
        let avant = s.unites;
        s.perdre_garde(2.0);
        assert_eq!(s.unites, avant - 2.0);
        assert!(s.trace_tient());
    }

    /// D1322 (lot L3) : une couvée ne pond qu'avec ses reines ; le grand nid en fait, en garde une réserve bornée et
    /// les donne une à une.
    #[test]
    fn les_reines_viennent_du_grand_nid() {
        let d = donnees();
        let r = regles(d);
        let jour = 86_400;
        // Une couvée de niveau élevé : plusieurs places de reine.
        let t = 30 * jour;
        let niveau = crate::hordes::niveau(d, 0, t);
        let places = places_reines(d, niveau);
        assert!(places > 1);
        let toutes = production_reines(d, 0, 1.0, t, None).larves_h;
        let une = production_reines(d, 0, 1.0, t, Some(1)).larves_h;
        let aucune = production_reines(d, 0, 1.0, t, Some(0)).larves_h;
        assert!(toutes > une && une > 0.0 && aucune == 0.0);
        let mut s = StockCouvee::dote(d, niveau, t);
        s.reines = Some(1);
        assert_eq!(s.places_vides(d, niveau), places - 1);
        // Le grand nid : reines_jour par jour, jamais plus que sa réserve.
        let mut nid = StockCouvee::dote(d, niveau, 0);
        nid.reines_le = 1;
        let faites = nid.pondre_reines(d, 1 + 3 * jour);
        assert_eq!(
            faites,
            (3.0 * r.reines_jour).min(r.reserve_reines).floor() as usize
        );
        nid.pondre_reines(d, 1 + 365 * jour);
        assert!(nid.reserve_reines <= r.reserve_reines + 1e-9);
        let mut donnees_reines = 0;
        while nid.donner_reine() {
            donnees_reines += 1;
        }
        assert_eq!(donnees_reines, r.reserve_reines.floor() as usize);
        // Refondée par un essaimage : ce qu'il porte, et une reine.
        let e = StockCouvee::essaimee(12.0, 10.0, t);
        assert_eq!((e.unites, e.dotation, e.reines), (12.0, 12.0, Some(1)));
        assert!(e.trace_tient());
    }
}
