//! Les événements publics de la planète (D636) : un cargo qui s'écrase, un convoi que l'Essaim a
//! attaqué, une pluie de météorites. Comme les dangers (D615), ils naissent tout seuls, période par
//! période, les mêmes pour tous les colons d'une planète ; le Canal Radio les annonce avec leurs
//! coordonnées. Leur butin se ramasse : le premier colon qui arrête une flotte dessus l'emporte (le
//! serveur retient ce qui est pris). Une pluie de météorites éparpille son butin, du minerai raffiné,
//! sur une grande zone.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::{Donnees, Point};
use crate::flottes::tirage;
use crate::marees::Terrain;
use crate::trajets;

/// `donnees/evenements.toml`.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FichierEvenements {
    pub regles: ReglesEvenements,
    /// D1870 : les camps et les sauvetages de chaque colon.
    pub appels: crate::appels::ReglesAppels,
    #[serde(rename = "sorte")]
    pub sortes: Vec<SorteEvenement>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesEvenements {
    /// Les événements à ramasser (D652) : leur nombre est fixé à chaque période (secondes) par le
    /// serveur, selon l'activité des colons et ce qui reste à ramasser.
    #[ts(type = "number")]
    pub periode_s: i64,
    /// Un événement planétaire par période (D653) : une fois par jour réel.
    #[ts(type = "number")]
    pub periode_planetaire_s: i64,
    /// Événements à ramasser par colon actif et par période, et au plus.
    pub par_colon: f64,
    pub max_par_periode: u32,
    /// La carte coupée en secteurs (colonnes, lignes) : chaque événement d'une période tombe dans
    /// un secteur différent, pour que chaque colon en ait un pas trop loin.
    pub secteurs: [u32; 2],
    /// Ce que la Métropole paie par survivant ramené d'un appel de détresse.
    #[ts(type = "number")]
    pub prime_survivant_tx: i64,
    /// D2074 : le temps pour les ramener, une fois à bord ; ensuite un transport de l'État vient les chercher.
    #[ts(type = "number")]
    pub delai_survivants_s: i64,
    /// D1875 : ce que paie la Métropole ou la Capitale pour un fugitif livré.
    #[ts(type = "number")]
    pub prime_fugitif_tx: i64,
    /// D1186 : un camp de bandits est du niveau 1 + (niveau du Commandement du colon qui l'attaque) / ceci.
    #[serde(default = "cinq")]
    pub bandits_niveaux: u32,
}

fn cinq() -> u32 {
    5
}

/// D1186 : le niveau d'un camp de bandits pour ce colon (proportionnel à ce que sa colonie peut remporter).
pub fn niveau_bandits(d: &Donnees, etat: &crate::etat::EtatBase) -> usize {
    let n = etat.niveau(crate::types::IdBatiment::Commandement);
    1 + (n / d.evenements.regles.bandits_niveaux.max(1)) as usize
}

/// Une sorte d'événement et son butin.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct SorteEvenement {
    pub id: String,
    /// Son poids dans le tirage parmi les sortes de sa famille.
    pub poids: f64,
    /// Un événement planétaire (D653) : un par jour pour toute la planète ; sinon, à ramasser.
    #[serde(default)]
    pub planetaire: bool,
    /// D1870 : il naît pour un seul colon, qui est seul à le voir pendant ce temps, puis devient public (`appels`). Zéro : un
    /// événement de la planète, à tous dès le début.
    #[serde(default)]
    #[ts(type = "number")]
    pub prive_s: i64,
    /// Combien de temps le butin reste là.
    #[ts(type = "number")]
    pub duree_s: i64,
    /// En combien de morceaux le butin est éparpillé, et sur quel rayon autour du point d'impact.
    #[serde(default = "un")]
    pub morceaux: u32,
    #[serde(default)]
    pub rayon_u: f64,
    /// Le butin de chaque morceau.
    #[serde(default)]
    pub contenu: BTreeMap<String, f64>,
    /// Ou bien : un seul de ces objets par morceau, tiré au sort, en `quantite` kg.
    #[serde(default)]
    pub au_choix: Vec<String>,
    #[serde(default)]
    pub quantite: f64,
    /// Il faut une flotte armée (un nid de l'Essaim).
    #[serde(default)]
    pub arme: bool,
    /// Ce que la Métropole paie à qui s'en charge.
    #[serde(default)]
    #[ts(type = "number")]
    pub prime_tx: i64,
    /// Un nid qui éclot (D639) : les bases à moins de `eclosion_rayon_u` voient la vague de
    /// l'Essaim arriver `eclosion_delai_s` après l'éclosion, au plus tard.
    #[serde(default)]
    pub eclosion_rayon_u: f64,
    #[serde(default)]
    #[ts(type = "number")]
    pub eclosion_delai_s: i64,
    /// D1873 : un filon : un de ces minerais, en `quantite` kg, le suivant tous les `minerais_niveaux` niveaux du
    /// Commandement. `vole` : un astéroïde, pour un Extracteur qui vole.
    #[serde(default)]
    pub minerais: Vec<String>,
    #[serde(default = "cinq")]
    pub minerais_niveaux: u32,
    /// D2029 : il ne naît pas tout seul : c'est cette part (%) des trouvailles de l'équipier qui cartographie.
    #[serde(default)]
    pub trouvaille_pct: f64,
    #[serde(default)]
    pub vole: bool,
    /// D1874, D1876 : ce que la flotte doit donner (le carburant d'un convoi, les plaques d'une réparation).
    #[serde(default)]
    pub besoin: BTreeMap<String, f64>,
    /// D1874 : pour un colon qui a un Ravitailleur, tant de fois la demande et tant de fois la prime.
    #[serde(default)]
    pub gros_x: f64,
    #[serde(default)]
    pub gros_prime_x: f64,
    /// D1876 : une réparation publique : le temps qu'elle prend à un Réparateur.
    #[serde(default)]
    #[ts(type = "number")]
    pub travail_s: i64,
    /// D1876 : elle tombe sur une infrastructure de l'État.
    #[serde(default)]
    pub infrastructure: bool,
    /// D1875 : un fugitif va de halte en halte (au plus à `rayon_u` l'une de l'autre), `halte_s` à chacune, dans un véhicule
    /// à cette santé (de 0 à 1).
    #[serde(default)]
    pub haltes: u32,
    #[serde(default)]
    #[ts(type = "number")]
    pub halte_s: i64,
    #[serde(default)]
    pub sante: f64,
    /// D1877 : un médicament à porter à un lieu de l'État, à cette distance (au plus près, au plus loin), en ce que met un Fox
    /// par la route, multiplié par `course_marge`.
    #[serde(default)]
    pub course_u: [f64; 2],
    #[serde(default)]
    pub course_marge: f64,
}

fn un() -> u32 {
    1
}

/// Un morceau de butin sur la carte.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Butin {
    /// « crash-6123-0 » : la sorte, la période, le morceau.
    pub id: String,
    pub sorte: String,
    pub point: Point,
    /// Le point d'impact (le centre de la zone pour une pluie de météorites).
    pub centre: Point,
    #[ts(type = "number")]
    pub debut: i64,
    #[ts(type = "number")]
    pub fin: i64,
    pub contenu: BTreeMap<String, f64>,
    /// D1875 : les haltes d'un fugitif ; `point` est l'endroit où il est.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub haltes: Vec<crate::ouvrages::Halte>,
}

/// Le nombre d'événements à ramasser de chaque période, fixé par le serveur (D652). D1178 : les bits au-dessus de
/// `DECALAGE_SECTEURS` disent les secteurs où des colons étaient actifs (un bit par secteur) : ses événements y
/// tombent d'abord (`valeur`, `nombre_de`, `secteurs_de`). Sans bit, comme avant.
pub type Activite = BTreeMap<i64, u32>;

/// D1178 : où commencent les bits des secteurs actifs dans une valeur d'`Activite`.
pub const DECALAGE_SECTEURS: u32 = 8;

/// D1178 : la valeur d'une période : son nombre d'événements et les secteurs de ses colons actifs.
pub fn valeur(nombre: u32, secteurs: &[u32]) -> u32 {
    let masque = secteurs
        .iter()
        .filter(|&&s| s < 32 - DECALAGE_SECTEURS)
        .fold(0u32, |m, &s| m | (1 << s));
    nombre.min((1 << DECALAGE_SECTEURS) - 1) | (masque << DECALAGE_SECTEURS)
}

/// D1178 : le nombre d'événements d'une période.
pub fn nombre_de(valeur: u32) -> u32 {
    valeur & ((1 << DECALAGE_SECTEURS) - 1)
}

/// D1178 : les secteurs où des colons étaient actifs pendant la période.
pub fn secteurs_de(valeur: u32) -> Vec<u32> {
    let masque = valeur >> DECALAGE_SECTEURS;
    (0..32 - DECALAGE_SECTEURS)
        .filter(|s| masque & (1 << s) != 0)
        .collect()
}

/// D1178 : le secteur d'un point de la carte (colonne + ligne × colonnes).
pub fn secteur(d: &Donnees, p: Point) -> u32 {
    let [colonnes, lignes] = [
        d.evenements.regles.secteurs[0].max(1),
        d.evenements.regles.secteurs[1].max(1),
    ];
    let (largeur, hauteur) = trajets::taille();
    let col = ((p[0] / largeur * f64::from(colonnes)).floor().max(0.0) as u32).min(colonnes - 1);
    let lig = ((p[1] / hauteur * f64::from(lignes)).floor().max(0.0) as u32).min(lignes - 1);
    col + lig * colonnes
}

/// Combien d'événements à ramasser faire naître dans une période (D652) : selon les colons actifs
/// sur la planète, moins ceux qui attendent encore d'être ramassés.
pub fn nombre(d: &Donnees, actifs: u32, en_cours: usize) -> u32 {
    let r = &d.evenements.regles;
    let voulu = (f64::from(actifs.max(1)) * r.par_colon).ceil() as i64;
    (voulu - en_cours as i64).clamp(0, i64::from(r.max_par_periode)) as u32
}

/// La période des événements à ramasser à l'instant `t`.
pub fn periode(d: &Donnees, t: i64) -> i64 {
    t.div_euclid(d.evenements.regles.periode_s.max(1))
}

/// Les butins présents à l'instant `t` (tous, même ceux déjà pris : le serveur le sait).
pub fn actifs(d: &Donnees, activite: &Activite, t: i64) -> Vec<Butin> {
    let mut liste = entre(d, activite, t, t);
    for b in &mut liste {
        b.point = crate::ouvrages::position(b, t);
    }
    liste
}

/// Une sorte tirée selon les poids, parmi les planétaires ou parmi les autres.
fn choisir(d: &Donnees, planetaire: bool, hasard: f64) -> Option<(usize, &SorteEvenement)> {
    let famille: Vec<(usize, &SorteEvenement)> = d
        .evenements
        .sortes
        .iter()
        .enumerate()
        .filter(|(_, s)| s.planetaire == planetaire && s.prive_s == 0 && s.poids > 0.0)
        .collect();
    let total: f64 = famille.iter().map(|(_, s)| s.poids).sum();
    let mut reste = hasard * total;
    for &(rang, s) in &famille {
        if reste < s.poids {
            return Some((rang, s));
        }
        reste -= s.poids;
    }
    famille.last().copied()
}

/// Les butins présents à un moment entre `de` et `a` (inclus) : l'événement planétaire de chaque
/// jour (D653), et les événements à ramasser de chaque période, autant que le serveur l'a fixé (D652).
pub fn entre(d: &Donnees, activite: &Activite, de: i64, a: i64) -> Vec<Butin> {
    let r = &d.evenements.regles;
    if r.periode_s <= 0 || r.periode_planetaire_s <= 0 {
        return Vec::new();
    }
    let Some(&ville) = d.carte.villes.values().next() else {
        return Vec::new();
    };
    let (largeur, hauteur) = trajets::taille();
    let plus_long = |planetaire: bool| {
        d.evenements
            .sortes
            .iter()
            .filter(|s| s.planetaire == planetaire)
            .map(|s| s.duree_s)
            .max()
            .unwrap_or(0)
    };
    let mut liste = Vec::new();
    // Un événement planétaire par jour, n'importe où sur la terre ferme.
    let p = r.periode_planetaire_s;
    let premier = de.div_euclid(p) - plus_long(true).div_euclid(p) - 1;
    for jour in premier..=a.div_euclid(p) {
        let tire = |n: usize| tirage(jour, "planetaire", n) / 100.0;
        let Some((_, sorte)) = choisir(d, true, tire(0)) else {
            break;
        };
        let debut = jour * p + (tire(1) * p as f64) as i64;
        let zone = [0.0, 0.0, largeur, hauteur];
        poser(
            d,
            ville,
            sorte,
            &format!("j{jour}"),
            debut,
            zone,
            &tire,
            de,
            a,
            &mut liste,
        );
    }
    // Les événements à ramasser, chacun dans un secteur différent.
    let p = r.periode_s;
    let [colonnes, lignes] = [r.secteurs[0].max(1), r.secteurs[1].max(1)];
    let secteurs = colonnes * lignes;
    let premiere = de.div_euclid(p) - plus_long(false).div_euclid(p) - 1;
    // Un pas premier avec le nombre de secteurs : les événements d'une période ne se répètent pas.
    let pgcd = |mut x: u32, mut y: u32| {
        while y != 0 {
            (x, y) = (y, x % y);
        }
        x
    };
    let pas = (secteurs / 2..=secteurs)
        .find(|&k| k > 0 && pgcd(k, secteurs) == 1)
        .unwrap_or(1);
    for (&periode, &v) in activite.range(premiere..=a.div_euclid(p)) {
        let decalage = (tirage(periode, "ramasser", 0) / 100.0 * f64::from(secteurs)) as u32;
        // D1178 (Preda, 18/12 : un joueur actif sur la carte est récompensé par des spots d'activité) : les
        // secteurs des colons actifs d'abord, dans l'ordre du tirage ; les autres ensuite.
        let actifs = secteurs_de(v);
        let mut ordre: Vec<u32> = (0..secteurs)
            .map(|j| (decalage + j * pas) % secteurs)
            .collect();
        ordre.sort_by_key(|s| !actifs.contains(s));
        for j in 0..nombre_de(v).min(r.max_par_periode) {
            let tire = |k: usize| tirage(periode, "ramasser", 1 + j as usize * 512 + k) / 100.0;
            let Some((_, sorte)) = choisir(d, false, tire(0)) else {
                break;
            };
            let debut = periode * p + (tire(1) * p as f64) as i64;
            let s = ordre[(j % secteurs) as usize];
            let (col, lig) = (f64::from(s % colonnes), f64::from(s / colonnes));
            let (lc, lh) = (largeur / f64::from(colonnes), hauteur / f64::from(lignes));
            let zone = [col * lc, lig * lh, lc, lh];
            poser(
                d,
                ville,
                sorte,
                &format!("{periode}.{j}"),
                debut,
                zone,
                &tire,
                de,
                a,
                &mut liste,
            );
        }
    }
    liste
}

/// Vrai si un véhicule au sol va de `de` à `p` à marée basse comme à marée haute (D634), du début à la fin.
pub(crate) fn toujours_relies(planete: u8, de: Point, p: Point, debut: i64, fin: i64) -> bool {
    let saisons = [
        crate::saisons::saison(debut),
        crate::saisons::saison(fin - 1),
    ];
    saisons.iter().all(|&saison| {
        crate::marees::Maree::TOUTES.iter().all(|&maree| {
            trajets::relies(
                de,
                p,
                Terrain {
                    planete,
                    saison,
                    maree,
                    barrages: 0,
                },
            )
        })
    })
}

/// Pose un événement dans une zone [x, y, largeur, hauteur] : là où un véhicule au sol peut aller
/// depuis les Métropoles, à marée basse comme à marée haute (D634), sur ses deux saisons.
#[allow(clippy::too_many_arguments)]
fn poser(
    d: &Donnees,
    ville: Point,
    sorte: &SorteEvenement,
    cle: &str,
    debut: i64,
    zone: [f64; 4],
    tire: &dyn Fn(usize) -> f64,
    de: i64,
    a: i64,
    liste: &mut Vec<Butin>,
) {
    let fin = debut + sorte.duree_s;
    if a < debut || de >= fin {
        return;
    }
    let terre = |p: Point| toujours_relies(d.rang_planete(), ville, p, debut, fin);
    // D1876 : une avarie tombe sur une infrastructure de l'État, la plus proche du point tiré.
    let lieux: Vec<Point> = if sorte.infrastructure {
        crate::infrastructures::attaquables(d)
            .filter_map(|m| crate::infrastructures::point_mine(d, m))
            .collect()
    } else {
        Vec::new()
    };
    if sorte.infrastructure && lieux.is_empty() {
        return;
    }
    let Some(centre) = (0..12)
        .map(|e| {
            [
                zone[0] + tire(2 + 2 * e) * zone[2],
                zone[1] + tire(3 + 2 * e) * zone[3],
            ]
        })
        .map(|p| {
            let loin = |l: &&Point| trajets::distance(**l, p);
            lieux
                .iter()
                .min_by(|a, b| loin(a).total_cmp(&loin(b)))
                .copied()
                .unwrap_or(p)
        })
        .find(|&p| terre(p))
    else {
        return;
    };
    let haltes = if sorte.haltes > 0 {
        crate::ouvrages::haltes(sorte, centre, debut, &|k| tire(60 + k), &terre)
    } else {
        Vec::new()
    };
    for morceau in 0..sorte.morceaux {
        let m = 30 + morceau as usize * 12;
        let point = if sorte.morceaux <= 1 {
            Some(centre)
        } else {
            (0..4)
                .map(|e| {
                    let loin = sorte.rayon_u * tire(m + 2 * e).sqrt();
                    let angle = tire(m + 2 * e + 1) * std::f64::consts::TAU;
                    trajets::ramener([
                        centre[0] + loin * angle.cos(),
                        centre[1] + loin * angle.sin(),
                    ])
                })
                .find(|&p| terre(p))
        };
        let Some(point) = point else {
            continue;
        };
        let contenu = if !sorte.besoin.is_empty() {
            sorte.besoin.clone()
        } else if sorte.au_choix.is_empty() {
            sorte.contenu.clone()
        } else {
            let i = (tire(m + 9) * sorte.au_choix.len() as f64) as usize;
            let objet = &sorte.au_choix[i.min(sorte.au_choix.len() - 1)];
            BTreeMap::from([(objet.clone(), sorte.quantite)])
        };
        liste.push(Butin {
            id: format!("{}-{cle}-{morceau}", sorte.id),
            sorte: sorte.id.clone(),
            point,
            centre,
            debut,
            fin: debut + sorte.duree_s,
            contenu,
            haltes: haltes.clone(),
        });
    }
}

/// Ramasser un butin avec une flotte arrêtée dessus (D636) : son contenu va en soute, et sa prime
/// s'il en a une. Un nid de l'Essaim ne se détruit qu'avec une flotte armée.
/// D1186 : rend faux si la flotte a perdu contre un camp de bandits : elle garde ses dégâts, le camp reste là.
pub fn ramasser(
    d: &Donnees,
    etat: &mut crate::etat::EtatBase,
    flotte: usize,
    butin: &Butin,
) -> Result<bool, crate::actions::Refus> {
    ramasser_avec(d, etat, flotte, butin, None, &mut 1.0)
}

/// D1871 : pareil pour le point d'une quête : le camp est au niveau de son étape, et le butin est le sien, sans la table.
/// D1878 : `force` : ce qu'il reste au camp (0 à 1), avant puis après le combat.
pub(crate) fn ramasser_avec(
    d: &Donnees,
    etat: &mut crate::etat::EtatBase,
    flotte: usize,
    butin: &Butin,
    etape: Option<&crate::quetes::EtapeQuete>,
    force: &mut f64,
) -> Result<bool, crate::actions::Refus> {
    let sorte = d.evenements.sortes.iter().find(|s| s.id == butin.sorte);
    if sorte.is_some_and(|s| s.arme) {
        // D1792 : une tourelle, et de quoi tirer.
        match etat.flottes.get(flotte) {
            Some(f) => crate::combat::prete_a_tirer(d, f)?,
            None => return Err(crate::actions::Refus::SansArme),
        }
    }
    // D1876 : une réparation publique ne se ramasse pas, elle se fait.
    if let Some(s) = sorte.filter(|s| s.travail_s > 0) {
        crate::ouvrages::reparer(d, etat, flotte, butin, s)?;
        return Ok(true);
    }
    // D1875 : le fugitif : son véhicule tombe à 0 %, et il monte à bord.
    if let Some(s) = sorte.filter(|s| s.haltes > 0) {
        let niveau = niveau_bandits(d, etat);
        let instant = etat.calcule_le;
        let f = crate::actions::flotte_arretee(etat, flotte)?;
        if trajets::distance(f.position, butin.point) > d.flottes.regles.portee_u {
            return Err(crate::actions::Refus::PasSurPlace);
        }
        if ce_qui_tient(d, f, &butin.contenu) != butin.contenu {
            return Err(crate::actions::Refus::SoutePleine);
        }
        let (gagne, santes, trace) =
            crate::combat::fugitif(d, f, niveau, s.sante, (instant, 21_000, flotte));
        let issue = crate::combat::IssueCamp {
            niveau,
            pris: gagne,
            fugitif: true,
            butin: BTreeMap::new(),
            prime_tx: 0,
        };
        crate::combat::garder_camp(etat, flotte, butin.point, trace, issue);
        blesser(d, etat, flotte, santes);
        let note = crate::journal::Evenement::Fugitif { flotte, gagne };
        crate::journal::noter(etat, instant, note);
        if gagne {
            crate::actions::recuperer_dans(d, etat, flotte, &comme_point(butin))?;
        }
        return Ok(gagne);
    }
    // D977 (Preda, 14/12 : « les épaves doivent fournir un contenu en fonction du grade du joueur ») : le butin d'un
    // événement, le même pour tous sur la carte, se ramasse à la mesure du colon, comme les trouvailles de l'équipage
    // (D631) : plus de quantité et des générations plus hautes avec le niveau du Commandement.
    let mut point = comme_point(butin);
    let niveau = etat.niveau(crate::types::IdBatiment::Commandement);
    let sorte_adaptee = crate::interet::SorteInteret {
        id: butin.sorte.clone(),
        contenu: butin.contenu.clone(),
        tempete: false,
        poids: 0.0,
        rares: Default::default(),
    };
    // D1187, D1872 : la table des butins ajoute ce qui sert à ce colon.
    let mut vide = false;
    if etape.is_none() {
        point.contenu = crate::interet::contenu_adapte(d, &sorte_adaptee, niveau);
        let extra = crate::butins::tirer(d, etat, &butin.sorte, butin.debut, &butin.id);
        vide = extra.is_empty();
        crate::butins::ajouter(&mut point.contenu, extra);
    }
    // D1186 : un camp de bandits se prend par un vrai combat, à la mesure du colon.
    if butin.sorte == "bandits" {
        let niveau = etape.map_or_else(|| niveau_bandits(d, etat), |e| e.niveau.max(1));
        let instant = etat.calcule_le;
        let f = crate::actions::flotte_arretee(etat, flotte)?;
        if crate::trajets::distance(f.position, butin.point) > d.flottes.regles.portee_u {
            return Err(crate::actions::Refus::PasSurPlace);
        }
        // D1318 : la place pour le butin se voit avant le combat ; sans quoi un combat gagné était refusé après coup
        // (« soute pleine »), effacé, et se rejouait. D1415 : il suffit d'une place pour une partie du butin.
        // D1871 : le butin d'une quête ne revient pas : il doit tenir en entier.
        let tient = ce_qui_tient(d, f, &point.contenu);
        if tient.is_empty() || (etape.is_some() && tient != point.contenu) {
            return Err(crate::actions::Refus::SoutePleine);
        }
        // D1871 : le camp d'une quête attend le colon : chaque assaut se rejoue, sinon une défaite l'arrêterait pour toujours.
        let depart = etape.map_or(butin.debut, |_| instant);
        let graine = (depart, 20_000 + (butin.fin % 1000) as usize, flotte);
        let (gagne, reste, santes, trace) =
            crate::combat::bandits(d, f, niveau, *force, butin.debut ^ butin.fin, graine);
        *force = reste;
        let issue = crate::combat::IssueCamp {
            niveau,
            pris: gagne,
            fugitif: false,
            butin: BTreeMap::new(),
            prime_tx: if gagne {
                sorte.map_or(0, |s| s.prime_tx)
            } else {
                0
            },
        };
        crate::combat::garder_camp(etat, flotte, butin.point, trace, issue);
        blesser(d, etat, flotte, santes);
        let t = etat.calcule_le;
        crate::journal::noter(
            etat,
            t,
            crate::journal::Evenement::Bandits {
                flotte,
                niveau,
                gagne,
            },
        );
        if !gagne {
            return Ok(false);
        }
        // D1872 : après deux camps sans rien d'utile, le suivant donne forcément.
        if etape.is_none() {
            etat.camps_vides = if vide { etat.camps_vides + 1 } else { 0 };
        }
        // D1415 : la flotte emporte ce qui tient, le reste est perdu.
        point.contenu = ce_qui_tient(d, &etat.flottes[flotte], &point.contenu);
        if let Some(c) = etat.combats.last_mut().and_then(|c| c.camp.as_mut()) {
            c.butin = point.contenu.clone();
        }
    }
    crate::actions::recuperer_dans(d, etat, flotte, &point)?;
    crate::tresor::devoir(etat, "prime_point", sorte.map_or(0, |s| s.prime_tx));
    let id = match butin.sorte.as_str() {
        // D1178 : nettoyer un camp de bandits, c'est aussi un haut fait de soldat.
        "nid" | "bandits" => "exterminateur",
        _ => "ferrailleur",
    };
    crate::capitale::accorder(d, etat, id, etat.calcule_le);
    Ok(true)
}

/// Les dégâts d'un combat de la carte, véhicule par véhicule ; une escouade à 0 % meurt. D1792 : ils y ont tiré leurs
/// munitions.
pub(crate) fn blesser(
    d: &Donnees,
    etat: &mut crate::etat::EtatBase,
    flotte: usize,
    santes: Vec<(usize, f64)>,
) {
    let rangs: Vec<usize> = santes.iter().map(|(i, _)| *i).collect();
    crate::combat::depenser_munitions(d, &mut etat.flottes[flotte], &rangs);
    for (i, sante) in santes {
        if let Some(v) = etat.flottes[flotte].vaisseaux.get_mut(i) {
            let unite = d.flottes.vaisseau(&v.modele).is_some_and(|f| f.unite);
            v.degats_pct = ((1.0 - sante) * 100.0).clamp(0.0, if unite { 100.0 } else { 99.0 });
        }
    }
    let t = etat.calcule_le;
    etat.enterrer(d, t);
}

/// D1415 (Q-K310) : la part d'un butin qu'une flotte peut emporter : les objets entiers d'abord (machines, moules), du plus
/// léger au plus lourd, puis le vrac, chaque sorte à proportion de la place qui reste ; les liquides vont au Réservoir.
/// D1777 : tout ce qui se ramasse sur la carte suit cette règle, les survivants d'un appel de détresse compris.
pub(crate) fn ce_qui_tient(
    d: &Donnees,
    flotte: &crate::flottes::Flotte,
    contenu: &BTreeMap<String, f64>,
) -> BTreeMap<String, f64> {
    let mut pris = BTreeMap::new();
    // Jamais plus que ce qu'elle soulève : elle resterait sur place.
    let mut souleve = (flotte.portance_kg(d) - flotte.charge_kg(d)).max(0.0);
    let places = [
        // D1438 : la soute se surcharge.
        (false, flotte.soute_limite_kg(d) - flotte.fret_kg(d)),
        (true, flotte.reservoir_max_kg(d) - flotte.liquides_kg(d)),
    ];
    for (liquide, place) in places {
        let place = place.clamp(0.0, souleve.max(0.0));
        let mut libre = place;
        let (vrac, mut entiers): (Vec<_>, Vec<_>) = contenu
            .iter()
            .filter(|(objet, _)| d.liquide(objet) == liquide)
            .map(|(objet, quantite)| (objet, *quantite, d.poids_kg(objet)))
            .partition(|(objet, _, _)| d.objet(objet).is_some_and(|o| o.vrac));
        entiers.sort_by(|a, b| a.2.total_cmp(&b.2));
        for (objet, quantite, poids) in entiers {
            let n = if poids > 0.0 {
                quantite.min((libre / poids + 1e-9).floor())
            } else {
                quantite
            };
            if n > 0.0 {
                libre = (libre - n * poids).max(0.0);
                pris.insert(objet.clone(), n);
            }
        }
        let total: f64 = vrac.iter().map(|(_, q, poids)| q * poids).sum();
        let part = if total > libre { libre / total } else { 1.0 };
        for (objet, quantite, _) in vrac {
            if quantite * part > 1e-6 {
                pris.insert(objet.clone(), quantite * part);
            }
        }
        souleve -= place - (libre - total * part).max(0.0);
    }
    pris
}

/// Les nids éclos entre `de` (exclu) et `a` (inclus) : ceux que personne n'a détruits à temps
/// (le serveur le sait), D639.
pub fn eclos(d: &Donnees, de: i64, a: i64) -> Vec<Butin> {
    entre(d, &Activite::new(), de, a)
        .into_iter()
        .filter(|b| b.sorte == "nid" && b.fin > de && b.fin <= a)
        .collect()
}

/// Un nid a éclos sans être détruit (D639) : le Canal Radio l'annonce, en disant si la base est assez près pour
/// être menacée. Le nid devient une couvée (D683), qui produit ses hordes comme les autres (D896). Une seule fois
/// par nid. Rend vrai si l'état a changé.
pub fn eclore(d: &Donnees, etat: &mut crate::etat::EtatBase, nid: &Butin) -> bool {
    if etat.nids_eclos.contains(&nid.id) || etat.tutoriel < crate::etat::TUTO_LIBRE {
        return false;
    }
    let Some(sorte) = d.evenements.sortes.iter().find(|s| s.id == nid.sorte) else {
        return false;
    };
    etat.nids_eclos.push(nid.id.clone());
    let trop = etat.nids_eclos.len().saturating_sub(20);
    etat.nids_eclos.drain(..trop);
    let menace = trajets::distance(etat.position(d), nid.point) <= sorte.eclosion_rayon_u;
    let note = crate::journal::Evenement::Eclosion {
        point: nid.point,
        menace,
    };
    crate::journal::noter(etat, nid.fin, note);
    true
}

/// Le butin, vu comme un point d'intérêt : on le récupère de la même façon (D611).
pub fn comme_point(b: &Butin) -> crate::interet::PointInteret {
    crate::interet::PointInteret {
        prive: false,
        quete: None,
        course: None,
        entame: None,
        numero: 0,
        sorte: b.sorte.clone(),
        point: b.point,
        equipier: String::new(),
        expire: b.fin,
        repere: b.debut,
        contenu: b.contenu.clone(),
        tempete: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    /// Trois événements à ramasser par période pendant `jours` jours.
    fn animee(d: &Donnees, t: i64, jours: i64) -> Activite {
        let p = periode(d, t);
        (p - 10..p + jours * 86_400 / d.evenements.regles.periode_s + 10)
            .map(|k| (k, 3))
            .collect()
    }

    #[test]
    fn les_evenements_sont_les_memes_pour_tous_et_passent() {
        let d = donnees();
        let t = 1_800_000_000;
        let activite = animee(d, t, 7);
        assert_eq!(actifs(d, &activite, t), actifs(d, &activite, t));
        let mut sortes = std::collections::BTreeSet::new();
        for h in 0..(24 * 7) {
            for b in actifs(d, &activite, t + h * 3600) {
                assert!(b.debut <= t + h * 3600 && t + h * 3600 < b.fin);
                // Toujours atteignable par la terre depuis la base de départ.
                let terrain = d.terrain(t + h * 3600);
                assert!(
                    trajets::chercher(d.carte.base, b.point, &[], 0.0, terrain).is_some(),
                    "{}",
                    b.id
                );
                assert!(!b.contenu.is_empty(), "{}", b.id);
                sortes.insert(b.sorte);
            }
        }
        // Sur une semaine, chaque sorte est venue au moins une fois.
        let publiques = d.evenements.sortes.iter().filter(|s| s.prive_s == 0);
        assert_eq!(sortes.len(), publiques.count(), "{sortes:?}");
    }

    /// Sans activité, rien à ramasser ; un événement planétaire par jour, pas plus (D652, D653).
    #[test]
    fn l_activite_fait_naitre_les_evenements_a_ramasser() {
        let d = donnees();
        let t = 1_800_000_000;
        let vide = Activite::new();
        let planetaires: std::collections::BTreeSet<String> = (0..(24 * 7))
            .flat_map(|h| actifs(d, &vide, t + h * 3600))
            .map(|b| {
                assert!(d
                    .evenements
                    .sortes
                    .iter()
                    .any(|s| s.id == b.sorte && s.planetaire));
                b.id.split('-').nth(1).unwrap().to_string()
            })
            .collect();
        // Un par jour (ceux qui commencent dans la semaine, et la veille encore en cours).
        assert!((6..=8).contains(&planetaires.len()), "{planetaires:?}");
        // Une période animée : autant d'événements à ramasser, dans des secteurs différents.
        let k = periode(d, t);
        let activite = Activite::from([(k, 3)]);
        let fin = (k + 1) * d.evenements.regles.periode_s;
        let a_ramasser: Vec<Butin> = entre(d, &activite, k * d.evenements.regles.periode_s, fin)
            .into_iter()
            .filter(|b| b.id.contains(&format!("-{k}.")))
            .collect();
        assert_eq!(
            a_ramasser.iter().filter(|b| b.id.ends_with("-0")).count(),
            3
        );
        let [c, l] = d.evenements.regles.secteurs;
        let secteur = |p: Point| {
            let (lc, lh) = (
                trajets::taille().0 / f64::from(c),
                trajets::taille().1 / f64::from(l),
            );
            ((p[0] / lc) as u32, (p[1] / lh) as u32)
        };
        let secteurs: std::collections::BTreeSet<_> =
            a_ramasser.iter().map(|b| secteur(b.centre)).collect();
        assert_eq!(secteurs.len(), 3);
        // Le nombre suit les colons actifs, moins ce qui attend encore.
        assert_eq!(nombre(d, 0, 0), 1);
        assert_eq!(nombre(d, 4, 0), 4);
        assert_eq!(nombre(d, 4, 2), 2);
        assert_eq!(nombre(d, 4, 4), 0);
        assert_eq!(nombre(d, 100, 0), d.evenements.regles.max_par_periode);
    }

    /// D1178 : une période garde son nombre d'événements et les secteurs de ses colons actifs ; ses événements y
    /// tombent d'abord. Sans secteur, comme avant.
    #[test]
    fn les_spots_tombent_d_abord_pres_des_colons_actifs() {
        let d = donnees();
        assert_eq!(nombre_de(valeur(3, &[1, 4])), 3);
        assert_eq!(secteurs_de(valeur(3, &[1, 4])), vec![1, 4]);
        assert_eq!(valeur(3, &[]), 3);
        assert!(secteurs_de(3).is_empty());
        let (largeur, hauteur) = trajets::taille();
        assert_eq!(secteur(d, [1.0, 1.0]), 0);
        let [c, l] = d.evenements.regles.secteurs;
        assert_eq!(secteur(d, [largeur - 1.0, hauteur - 1.0]), c * l - 1);
        let t = 1_800_000_000;
        let k = periode(d, t);
        let fin = (k + 1) * d.evenements.regles.periode_s;
        // Pour chaque secteur seul actif : le premier événement de la période y tombe (s'il a trouvé une terre).
        let mut vus = 0;
        for cible in 0..c * l {
            let activite = Activite::from([(k, valeur(1, &[cible]))]);
            let premier = entre(d, &activite, k * d.evenements.regles.periode_s, fin)
                .into_iter()
                .find(|b| b.id.contains(&format!("-{k}.0-")));
            if let Some(b) = premier {
                assert_eq!(secteur(d, b.centre), cible, "{b:?}");
                vus += 1;
            }
        }
        assert!(vus >= (c * l) / 2, "{vus}");
    }

    /// Un nid de l'Essaim ne se détruit qu'avec une flotte armée ; la prime est payée.
    #[test]
    fn le_nid_demande_une_flotte_armee() {
        use crate::flottes::{Flotte, Vaisseau};
        let d = donnees();
        let nid = (0..(24 * 30))
            .flat_map(|h| actifs(d, &Activite::new(), 1_800_000_000 + h * 3600))
            .find(|b| b.sorte == "nid")
            .expect("un nid dans le mois");
        let mut etat = crate::etat::EtatBase::neuve(0);
        let mut flotte = Flotte::vide(nid.point);
        flotte.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        etat.flottes = vec![flotte];
        assert_eq!(
            ramasser(d, &mut etat, 0, &nid),
            Err(crate::actions::Refus::SansArme)
        );
        let v = &mut etat.flottes[0].vaisseaux[0];
        v.equipements.push("veh_combat".into());
        v.contenus.insert(
            "veh_combat".into(),
            [(crate::armes::VIEUX_STOCK.to_string(), 2.0)].into(),
        );
        // D1792 : une tourelle sans munitions ne suffit pas ; le combat les brûle.
        assert_eq!(
            ramasser(d, &mut etat, 0, &nid),
            Err(crate::actions::Refus::SansMunitions)
        );
        crate::combat::armer_essai(d, &mut etat.flottes[0]);
        let avant = etat.tx;
        ramasser(d, &mut etat, 0, &nid).unwrap();
        crate::tresor::tout_regler(&mut etat);
        assert_eq!(etat.tx - avant, 200);
        assert_eq!(etat.flottes[0].soute["biomasse"], 12.0);
    }

    /// D1186 (Q-K279) : un camp de bandits se prend par un vrai combat, à la mesure du colon : une petite flotte bat un
    /// camp de débutant ; contre un colon avancé, elle perd, garde ses dégâts, et le camp reste (rien de ramassé).
    #[test]
    fn un_camp_de_bandits_se_prend_au_combat() {
        use crate::flottes::{Flotte, Vaisseau};
        let d = donnees();
        let mut camp = (0..(24 * 30))
            .flat_map(|h| actifs(d, &Activite::new(), 1_800_000_000 + h * 3600))
            .next()
            .expect("un butin dans le mois");
        camp.sorte = "bandits".into();
        camp.contenu = BTreeMap::from([("ferraille".to_string(), 60.0)]);
        let attaquer = |buggies: usize, commandement: u32| {
            let mut etat = crate::etat::EtatBase::neuve(0);
            etat.tutoriel = crate::etat::TUTO_LIBRE;
            etat.batiments
                .get_mut(&crate::types::IdBatiment::Commandement)
                .unwrap()
                .niveau = commandement;
            let mut flotte = Flotte::vide(camp.point);
            for _ in 0..buggies {
                let mut v = Vaisseau::d_usine(d, "buggy");
                v.contenus
                    .get_mut("veh_poste")
                    .unwrap()
                    .insert("androide_1".into(), 1.0);
                v.contenus
                    .get_mut("veh_generateur")
                    .unwrap()
                    .insert("cellule_energie".into(), 3.0);
                v.equipements.push("veh_combat".into());
                v.contenus.insert(
                    "veh_combat".into(),
                    [(crate::armes::objet("percante", 1), 2.0)].into(),
                );
                flotte.vaisseaux.push(v);
            }
            crate::combat::armer_essai(d, &mut flotte);
            etat.flottes = vec![flotte];
            let avant = etat.tx;
            let pris = ramasser(d, &mut etat, 0, &camp).unwrap();
            (pris, etat, avant)
        };
        assert_eq!(niveau_bandits(d, &crate::etat::EtatBase::neuve(0)), 1);
        // Quatre Buggys contre un camp de débutant : gagné, prime et butin.
        let (pris, mut etat, avant) = attaquer(4, 0);
        assert!(pris);
        crate::tresor::tout_regler(&mut etat);
        assert_eq!(etat.tx - avant, 250);
        assert!(etat.flottes[0].soute["ferraille"] >= 60.0);
        // D2037 : le combat se garde, pour son rapport et son replay.
        let garde = etat.combats.last().unwrap();
        let issue = garde.camp.as_ref().unwrap();
        assert!(issue.pris && issue.niveau == 1 && issue.prime_tx == 250);
        assert!(issue.butin["ferraille"] >= 60.0);
        assert!(!garde.salves.is_empty() && !garde.flotte_detruite);
        assert_eq!(garde.modeles[0], vec!["buggy"; 4]);
        // D1792 : les munitions tirées sont parties.
        assert!(etat.flottes[0].soute.get("munitions_percante") < Some(&100.0));
        // Quatre Buggys contre le camp d'un colon au Commandement 60 (niveau 13) : perdu (D1318 : un seul n'aurait pas la
        // place pour son butin, refusé avant le combat).
        let (pris, etat, avant) = attaquer(4, 60);
        assert!(!pris);
        assert_eq!(etat.tx, avant);
        assert!(etat
            .flottes
            .first()
            .is_none_or(|f| !f.soute.contains_key("ferraille")));
        assert!(etat.journal.iter().any(|m| matches!(
            m.quoi,
            crate::journal::Evenement::Bandits {
                niveau: 13,
                gagne: false,
                ..
            }
        )));
    }

    /// D2070 : un camp est à pied, avec de temps en temps une technique ou un blindé, un de chaque au plus ; le même camp aligne
    /// toujours les mêmes.
    #[test]
    fn un_camp_est_surtout_a_pied() {
        let d = donnees();
        let flotte = fox_armes(d, 2);
        let camp = |niveau: usize, graine: i64| -> (usize, usize) {
            let (_, _, _, trace) =
                crate::combat::bandits(d, &flotte, niveau, 1.0, graine, (graine, 20_000, 0));
            let compte = |g: &[&str]| {
                trace
                    .0
                    .iter()
                    .filter(|u| g.contains(&u.genre.as_str()))
                    .count()
            };
            (compte(&["pillard"]), compte(&["technique", "blinde"]))
        };
        for niveau in 1..=12 {
            let camps: Vec<_> = (0..200)
                .map(|g| camp(niveau, 1_800_000_000 + g * 977))
                .collect();
            assert!(camps
                .iter()
                .all(|(pied, roule)| *pied >= 1 && *roule <= 2 && pied >= roule));
            let motorises = camps.iter().filter(|(_, roule)| *roule > 0).count();
            if niveau < 3 {
                assert_eq!(motorises, 0);
            } else {
                assert!(
                    (40..=120).contains(&motorises),
                    "niveau {niveau} : {motorises}"
                );
            }
        }
        assert_eq!(camp(8, 42), camp(8, 42));
    }

    /// Des Fox avec deux tourelles perçantes chacun et leurs munitions.
    fn fox_armes(d: &Donnees, n: usize) -> crate::flottes::Flotte {
        let mut f = crate::flottes::Flotte::vide([0.0, 0.0]);
        for _ in 0..n {
            let mut v = crate::flottes::Vaisseau::d_usine(d, "buggy");
            v.contenus.insert(
                "veh_generateur".into(),
                [("cellule_energie".to_string(), 3.0)].into(),
            );
            v.equipements.push("veh_combat".into());
            v.contenus.insert(
                "veh_combat".into(),
                [(crate::armes::objet("percante", 1), 2.0)].into(),
            );
            f.vaisseaux.push(v);
        }
        crate::combat::armer_essai(d, &mut f);
        f
    }

    /// Mesure : les victoires de 1 à 6 Fox contre un camp de chaque niveau.
    #[test]
    #[ignore = "banc de mesure"]
    fn banc_des_camps() {
        let d = donnees();
        let mut avant = d.clone();
        for g in &mut avant.flottes.combat.bandits {
            g.chance_pct = 100.0;
            g.par_niveau = usize::from(g.genre != "blinde");
        }
        for niveau in 1..=13 {
            for (nom, d) in [("avant", &avant), ("après", d)] {
                let parts: Vec<i64> = [1, 2, 3, 4, 6]
                    .iter()
                    .map(|n| {
                        let f = fox_armes(d, *n);
                        let gagne = |g: i64| {
                            let g = 1_800_000_000 + g * 977;
                            crate::combat::bandits(d, &f, niveau, 1.0, g, (g, 20_000, 0)).0
                        };
                        (0..100).filter(|g| gagne(*g)).count() as i64
                    })
                    .collect();
                println!("niveau {niveau:2} {nom} : {parts:?}");
            }
        }
    }

    /// D1318 : sans place pour le butin, le camp est refusé avant le combat (rien ne change, pas de dégâts).
    #[test]
    fn sans_place_pas_de_combat() {
        use crate::flottes::{Flotte, Vaisseau};
        let d = donnees();
        let mut camp = (0..(24 * 30))
            .flat_map(|h| actifs(d, &Activite::new(), 1_800_000_000 + h * 3600))
            .next()
            .expect("un butin dans le mois");
        camp.sorte = "bandits".into();
        camp.contenu = BTreeMap::from([("ferraille".to_string(), 60.0)]);
        let mut etat = crate::etat::EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        let mut flotte = Flotte::vide(camp.point);
        let mut v = Vaisseau::d_usine(d, "buggy");
        v.equipements.push("veh_combat".into());
        flotte.vaisseaux.push(v);
        crate::combat::armer_essai(d, &mut flotte);
        // D1438 : pleine jusqu'à la surcharge permise.
        let pleine = flotte.soute_limite_kg(d);
        flotte.soute.insert("ferraille".into(), pleine);
        etat.flottes = vec![flotte];
        let avant = etat.clone();
        assert_eq!(
            ramasser(d, &mut etat, 0, &camp),
            Err(crate::actions::Refus::SoutePleine)
        );
        assert_eq!(etat.flottes[0].vaisseaux[0].degats_pct, 0.0);
        assert_eq!(etat.journal.len(), avant.journal.len());
    }

    /// D1415 (Q-K310) : un butin trop gros se prend en partie : les objets entiers d'abord, puis le vrac à proportion.
    #[test]
    fn une_petite_flotte_emporte_ce_qui_tient() {
        use crate::flottes::{Flotte, Vaisseau};
        let d = donnees();
        let mut flotte = Flotte::vide([0.0, 0.0]);
        flotte.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        let place = flotte.soute_limite_kg(d);
        let contenu = BTreeMap::from([
            ("ferraille".to_string(), place),
            ("munitions_normale".to_string(), place),
            ("circuit".to_string(), 1.0),
            ("carburant".to_string(), 1e6),
        ]);
        let pris = ce_qui_tient(d, &flotte, &contenu);
        assert_eq!(pris["circuit"], 1.0);
        assert!((pris["ferraille"] - pris["munitions_normale"]).abs() < 1e-6);
        for (objet, quantite) in pris {
            *flotte.soute.entry(objet).or_insert(0.0) += quantite;
        }
        assert!(flotte.debordee(d).is_ok());
        assert!((flotte.fret_kg(d) - place).abs() < 1e-3);
        assert!((flotte.liquides_kg(d) - flotte.reservoir_max_kg(d)).abs() < 1e-3);
        // Assez de place : tout est pris.
        let petit = BTreeMap::from([("ferraille".to_string(), 1.0)]);
        let vide = Flotte {
            soute: BTreeMap::new(),
            ..flotte.clone()
        };
        assert_eq!(ce_qui_tient(d, &vide, &petit), petit);
    }

    /// D1777 (Preda, 25/12 : « ça me marque plus de place en soute alors que j'ai 410 / 500 kg ») : un appel de détresse trop
    /// grand pour la flotte se prend en partie, surcharge comprise, au lieu d'être refusé.
    #[test]
    fn un_appel_de_detresse_se_prend_en_partie() {
        use crate::flottes::{Flotte, Vaisseau};
        let d = donnees();
        let mut appel = (0..(24 * 30))
            .flat_map(|h| actifs(d, &Activite::new(), 1_800_000_000 + h * 3600))
            .next()
            .expect("un butin dans le mois");
        appel.sorte = "detresse".into();
        appel.contenu = BTreeMap::from([("survivant".to_string(), 40.0)]);
        let mut etat = crate::etat::EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        let mut flotte = Flotte::vide(appel.point);
        flotte.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        flotte.soute.insert("ferraille".into(), 410.0);
        assert_eq!(flotte.soute_max_kg(d), 500.0);
        etat.flottes = vec![flotte];
        ramasser(d, &mut etat, 0, &appel).unwrap();
        let f = &etat.flottes[0];
        // 1 000 kg avec la surcharge, 80 kg chacun.
        assert_eq!(f.soute["survivant"], 7.0);
        assert_eq!(f.soute["ferraille"], 410.0);
        f.depart_possible(d).unwrap();
    }

    /// D977 : le butin d'une épave se ramasse à la mesure du colon (niveau du Commandement).
    #[test]
    fn l_epave_suit_le_niveau_du_colon() {
        use crate::flottes::{Flotte, Vaisseau};
        let d = donnees();
        // Un butin quelconque du mois, habillé en épave d'un crash.
        let mut epave = (0..(24 * 30))
            .flat_map(|h| actifs(d, &Activite::new(), 1_800_000_000 + h * 3600))
            .next()
            .expect("un butin dans le mois");
        epave.sorte = "crash".into();
        epave.contenu = BTreeMap::from([("ferraille".to_string(), 120.0)]);
        let ramasse = |niveau: u32| {
            let mut etat = crate::etat::EtatBase::neuve(0);
            etat.tutoriel = crate::etat::TUTO_LIBRE;
            etat.batiments
                .get_mut(&crate::types::IdBatiment::Commandement)
                .unwrap()
                .niveau = niveau;
            let mut flotte = Flotte::vide(epave.point);
            let mut v = Vaisseau::d_usine(d, "buggy");
            v.niveaux.insert("soute".into(), 30);
            flotte.vaisseaux.push(v);
            etat.flottes = vec![flotte];
            ramasser(d, &mut etat, 0, &epave).unwrap();
            etat.flottes[0].soute["ferraille"]
        };
        assert_eq!(ramasse(0), epave.contenu["ferraille"]);
        // D2078 : 4 % de plus par niveau.
        assert!(ramasse(10) > ramasse(0) * 1.3 && ramasse(10) < ramasse(0) * 1.5);
    }

    /// Une pluie de météorites éparpille plusieurs morceaux de minerai raffiné autour de son centre.
    #[test]
    fn un_nid_qui_eclot_est_annonce() {
        let d = donnees();
        let nid = (0..2000)
            .find_map(|h| {
                actifs(d, &Activite::new(), 1_800_000_000 + h * 3600)
                    .into_iter()
                    .find(|b| b.sorte == "nid")
            })
            .expect("un nid finit par venir");
        assert!(eclos(d, nid.fin - 1, nid.fin)
            .iter()
            .any(|b| b.id == nid.id));
        assert!(eclos(d, nid.fin, nid.fin + 10)
            .iter()
            .all(|b| b.id != nid.id));
        let mut etat = crate::etat::EtatBase::neuve(nid.debut);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        let sorte = d.evenements.sortes.iter().find(|s| s.id == "nid").unwrap();
        // D896 : l'annonce seulement ; la couvée née du nid enverra ses hordes (le serveur).
        etat.vague = None;
        let proche = trajets::distance(etat.position(d), nid.point) <= sorte.eclosion_rayon_u;
        assert!(eclore(d, &mut etat, &nid));
        assert!(!eclore(d, &mut etat, &nid));
        assert!(etat.vague.is_none());
        assert!(etat.journal.iter().any(|m| matches!(
            m.quoi,
            crate::journal::Evenement::Eclosion { menace, .. } if menace == proche
        )));
        assert!(etat
            .journal
            .iter()
            .any(|m| matches!(m.quoi, crate::journal::Evenement::Eclosion { .. })));
    }

    #[test]
    fn la_pluie_de_meteorites_s_eparpille() {
        let d = donnees();
        let pluie = (0..(24 * 30))
            .flat_map(|h| actifs(d, &Activite::new(), 1_800_000_000 + h * 3600))
            .filter(|b| b.sorte == "meteorites")
            .collect::<Vec<_>>();
        assert!(!pluie.is_empty());
        let sorte = d
            .evenements
            .sortes
            .iter()
            .find(|s| s.id == "meteorites")
            .unwrap();
        for b in &pluie {
            assert!(trajets::distance(b.point, b.centre) <= sorte.rayon_u + 1.0);
            let (objet, _) = b.contenu.iter().next().unwrap();
            assert!(sorte.au_choix.contains(objet));
        }
        let ids: std::collections::BTreeSet<_> = pluie.iter().map(|b| b.id.clone()).collect();
        assert!(ids.len() > 3);
    }
}
