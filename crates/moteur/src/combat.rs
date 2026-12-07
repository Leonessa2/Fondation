//! Le combat contre l'Essaim (BIBLE §11, D603) : une flotte terrestre attaque une ruche et sa horde.
//! Échanges simultanés, salve par salve : chaque unité vivante tire une fois sur un ennemi encore
//! debout, choisi selon ce qu'elle frappe le mieux ; les dégâts tombent tous à la fin de la salve.
//! Tout est tiré d'un hasard fixé par l'heure, la ruche et la flotte : le même combat se rejoue
//! à l'identique (le replay le montre tel qu'il s'est passé).
//!
//! Les genres d'unités sont ceux du replay de la maquette (`maquettes/combat`) : « tank » pour les
//! véhicules terrestres, « gru », « cra », « beh » et « ruche » pour l'Essaim.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::{Domaine, Donnees};
use crate::etat::EtatBase;
use crate::flottes::Flotte;

/// Le camp d'une unité : l'assaillant (la flotte du joueur) ou le défenseur (l'Essaim).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Camp {
    Assaillant,
    Defenseur,
}

/// Une unité du combat. `vaisseau` : son rang dans la flotte, pour l'assaillant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct UniteCombat {
    pub camp: Camp,
    pub genre: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub vaisseau: Option<usize>,
}

/// Un tir d'une salve : de qui, sur qui, touché ou non, et les dégâts (part de la santé, 0 à 1).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Tir {
    pub de: usize,
    pub vers: usize,
    pub touche: bool,
    pub degats: f64,
}

/// L'issue d'une vague de l'Essaim contre la base (D607).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Defense {
    /// Toute la horde est tombée.
    pub repoussee: bool,
    /// Ce que les dégâts généraux de la base ont pris, en %.
    pub degats_pct: f64,
}

/// Une vague de l'Essaim en route vers la base (D607).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Vague {
    pub ruche: usize,
    #[ts(type = "number")]
    pub arrivee: i64,
}

/// Le compte rendu d'un combat, de quoi le rejouer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Combat {
    #[ts(type = "number")]
    pub instant: i64,
    pub ruche: usize,
    /// Le niveau de la couvée au moment du combat (D654) ; 0 : combat d'avant les couvées.
    #[serde(default)]
    pub niveau: usize,
    pub flotte: usize,
    pub unites: Vec<UniteCombat>,
    /// La santé de chaque unité (0 à 1) avant la première salve, puis après chacune.
    pub sante: Vec<Vec<f64>>,
    pub salves: Vec<Vec<Tir>>,
    /// La ruche est détruite.
    pub ruche_detruite: bool,
    /// Tous les véhicules sont à 0 % : la flotte est rapatriée, sa soute perdue (D40).
    pub flotte_detruite: bool,
    /// Une vague contre la base (D607) : son issue. Sinon, une flotte contre une ruche.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub defense: Option<Defense>,
}

/// Les forces d'une couvée de ce niveau : sa horde grandit avec lui (D654).
pub fn horde(d: &Donnees, niveau: usize) -> Vec<(String, usize)> {
    let r = &d.flottes.combat;
    let niveau = niveau.clamp(1, r.niveaux.max(1));
    r.essaim
        .iter()
        .map(|g| {
            let n = g.nombre + g.par_niveau * (niveau - 1);
            (g.genre.clone(), n)
        })
        .filter(|(_, n)| *n > 0)
        .collect()
}

/// Le niveau d'une couvée de l'Essaim à cet instant (D654, D674), de 1 à `niveaux` : elle grandit
/// d'un niveau tous les `palier_s` depuis sa naissance. Détruite par ce colon, elle renaît jeune à
/// sa repousse ; sinon elle a déjà un âge à l'arrivée du colon (les anciennes et les jeunes se
/// mêlent sur la carte).
pub fn niveau_ruche(d: &Donnees, etat: &EtatBase, ruche: usize, instant: i64) -> usize {
    let r = &d.flottes.combat;
    let n = r.niveaux.max(1);
    let palier = r.palier_s.max(1);
    let naissance = match etat.ruches_detruites.get(&ruche) {
        Some(&t) => t + r.repousse_s,
        None => etat.couvees_depuis - (ruche % n) as i64 * palier,
    };
    let age = (instant - naissance).max(0);
    (1 + (age / palier) as usize).min(n)
}

/// Les véhicules qui combattent : les terrestres, encore debout, avec de quoi tirer.
pub fn combattants(d: &Donnees, flotte: &Flotte) -> Vec<usize> {
    flotte
        .vaisseaux
        .iter()
        .enumerate()
        .filter(|(_, v)| {
            v.degats_pct < 100.0
                && d.flottes
                    .vaisseau(&v.modele)
                    .is_some_and(|f| f.domaine == Domaine::Terre)
                && v.apports(d).puissance > 0.0
        })
        .map(|(i, _)| i)
        .collect()
}

/// Vrai si la ruche a été détruite et n'a pas encore repoussé à cet instant.
pub fn repousse(d: &Donnees, etat: &EtatBase, ruche: usize, instant: i64) -> bool {
    etat.ruches_detruites
        .get(&ruche)
        .is_some_and(|&t| instant < t + d.flottes.combat.repousse_s)
}

/// Joue le combat de la flotte `numero` contre la ruche et en applique l'issue (D603) : les dégâts
/// des véhicules ; tous à 0 %, la soute perdue et la flotte rapatriée (D40) ; la ruche détruite.
/// Les vérifications (sur place, armée, ruche debout) sont faites avant.
pub fn livrer(d: &Donnees, etat: &mut EtatBase, numero: usize, ruche: usize, instant: i64) {
    let base = etat.position(d);
    let niveau = niveau_ruche(d, etat, ruche, instant);
    let choisie = &mut etat.flottes[numero];
    let combat = jouer(d, choisie, numero, ruche, niveau, instant);
    let fin = combat.sante.last().cloned().unwrap_or_default();
    for (u, h) in combat.unites.iter().zip(&fin) {
        if let Some(i) = u.vaisseau {
            choisie.vaisseaux[i].degats_pct = ((1.0 - h) * 100.0).clamp(0.0, 100.0);
        }
    }
    if combat.flotte_detruite {
        choisie.tomber(d, base);
    }
    if combat.ruche_detruite {
        etat.ruches_detruites.insert(ruche, instant);
    }
    let raconte = crate::journal::Evenement::Combat {
        flotte: numero,
        ruche,
        ruche_detruite: combat.ruche_detruite,
        flotte_detruite: combat.flotte_detruite,
    };
    crate::journal::noter(etat, instant, raconte);
    etat.combats.push(combat);
    let trop = etat.combats.len().saturating_sub(5);
    etat.combats.drain(..trop);
}

/// Un petit hasard déterministe (splitmix64).
struct Hasard(u64);

impl Hasard {
    fn nouveau(instant: i64, ruche: usize, flotte: usize) -> Hasard {
        Hasard(instant as u64 ^ ((ruche as u64) << 40) ^ ((flotte as u64) << 56) ^ 0x5eed)
    }

    fn suivant(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        x ^= x >> 31;
        (x >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Les caractéristiques d'une unité au combat : puissance, blindage (0 à 1).
struct Profil {
    puissance: f64,
    blindage: f64,
}

/// Joue le combat de `flotte` contre la ruche `ruche` ; ne change rien à l'état.
pub fn jouer(
    d: &Donnees,
    flotte: &Flotte,
    numero: usize,
    ruche: usize,
    niveau: usize,
    instant: i64,
) -> Combat {
    let r = &d.flottes.combat;
    let mut unites = Vec::new();
    let mut profils = Vec::new();
    let mut sante = Vec::new();
    for i in combattants(d, flotte) {
        let v = &flotte.vaisseaux[i];
        let blindage = d.flottes.vaisseau(&v.modele).map_or(0.0, |f| f.blindage)
            + v.equipements
                .iter()
                .filter_map(|e| d.flottes.equipement(e))
                .map(|e| e.blindage)
                .sum::<f64>();
        unites.push(UniteCombat {
            camp: Camp::Assaillant,
            genre: "tank".into(),
            vaisseau: Some(i),
        });
        profils.push(Profil {
            puissance: v.apports(d).puissance * r.puissance_par_point,
            blindage: (blindage / (blindage + r.blindage_moitie)).min(r.blindage_max),
        });
        sante.push(1.0 - v.degats_pct.clamp(0.0, 100.0) / 100.0);
    }
    for (genre, n) in horde(d, niveau) {
        for _ in 0..n {
            unites.push(UniteCombat {
                camp: Camp::Defenseur,
                vaisseau: None,
                genre: genre.clone(),
            });
            profils.push(profil_essaim(d, &genre));
            sante.push(1.0);
        }
    }
    let regle = Cible {
        genre: "ruche",
        gardes: &r.gardes,
        gardes_max: r.gardes_max,
    };
    let (sante, salves) = echanger(
        d,
        &unites,
        &profils,
        sante,
        &regle,
        Hasard::nouveau(instant, ruche, numero),
    );
    let fin = sante.last().cloned().unwrap_or_default();
    let ruche_detruite = unites
        .iter()
        .zip(&fin)
        .any(|(u, &h)| u.genre == "ruche" && h <= 0.0);
    let flotte_detruite = !debout(&unites, &fin, Camp::Assaillant);
    Combat {
        instant,
        ruche,
        niveau,
        flotte: numero,
        unites,
        sante,
        salves,
        ruche_detruite,
        flotte_detruite,
        defense: None,
    }
}

/// Le profil d'un genre de l'Essaim.
fn profil_essaim(d: &Donnees, genre: &str) -> Profil {
    let fiche = d.flottes.combat.essaim.iter().find(|g| g.genre == genre);
    Profil {
        puissance: fiche.map_or(0.0, |g| g.puissance),
        blindage: fiche.map_or(0.0, |g| g.blindage),
    }
}

/// Vrai si une unité de ce camp est encore debout.
fn debout(unites: &[UniteCombat], sante: &[f64], camp: Camp) -> bool {
    unites
        .iter()
        .zip(sante)
        .any(|(u, &h)| u.camp == camp && h > 0.0)
}

/// Ce que le défenseur protège : le combat finit quand il tombe. Tant que plus de `gardes_max`
/// de ses `gardes` tiennent, on l'atteint mal.
struct Cible<'a> {
    genre: &'a str,
    gardes: &'a [String],
    gardes_max: usize,
}

/// Les salves, jusqu'à ce que l'assaillant ou la cible tombe (au plus `salves_max`) : la santé avant
/// la première salve puis après chacune, et les tirs.
fn echanger(
    d: &Donnees,
    unites: &[UniteCombat],
    profils: &[Profil],
    sante: Vec<f64>,
    cible: &Cible,
    mut hasard: Hasard,
) -> (Vec<Vec<f64>>, Vec<Vec<Tir>>) {
    let r = &d.flottes.combat;
    let mut toutes = vec![sante];
    let mut salves = Vec::new();
    for _ in 0..r.salves_max {
        let avant = toutes.last().cloned().unwrap_or_default();
        let cible_debout = unites
            .iter()
            .zip(&avant)
            .any(|(u, &h)| u.genre == cible.genre && h > 0.0);
        if !debout(unites, &avant, Camp::Assaillant) || !cible_debout {
            break;
        }
        let gardes = unites
            .iter()
            .zip(&avant)
            .filter(|(u, &h)| h > 0.0 && cible.gardes.contains(&u.genre))
            .count();
        let mut apres = avant.clone();
        let mut tirs = Vec::new();
        for (de, u) in unites.iter().enumerate() {
            if avant[de] <= 0.0 || profils[de].puissance <= 0.0 {
                continue;
            }
            let cibles: Vec<usize> = (0..unites.len())
                .filter(|&t| unites[t].camp != u.camp && avant[t] > 0.0)
                .collect();
            if cibles.is_empty() {
                continue;
            }
            let poids: Vec<f64> = cibles
                .iter()
                .map(|&t| {
                    let m = r.multiplicateur(&u.genre, &unites[t].genre);
                    let garde = if unites[t].genre == cible.genre && gardes > cible.gardes_max {
                        r.ruche_gardee
                    } else {
                        1.0
                    };
                    m * m * m * garde
                })
                .collect();
            let mut s = poids.iter().sum::<f64>() * hasard.suivant();
            let mut j = 0;
            while j + 1 < cibles.len() {
                s -= poids[j];
                if s <= 0.0 {
                    break;
                }
                j += 1;
            }
            let vers = cibles[j];
            let touche = hasard.suivant() < r.precision;
            let alea = hasard.suivant();
            let degats = if touche {
                profils[de].puissance
                    * r.multiplicateur(&u.genre, &unites[vers].genre)
                    * (0.7 + 0.6 * alea)
                    * (1.0 - profils[vers].blindage)
                    * r.facteur_degats
            } else {
                0.0
            };
            apres[vers] -= degats;
            tirs.push(Tir {
                de,
                vers,
                touche,
                degats,
            });
        }
        for h in &mut apres {
            *h = h.max(0.0);
        }
        toutes.push(apres);
        salves.push(tirs);
    }
    (toutes, salves)
}

/// La ruche debout la plus proche de la base à cet instant : d'où partent les vagues (D607).
pub fn ruche_proche(d: &Donnees, etat: &EtatBase, instant: i64) -> Option<usize> {
    let base = etat.position(d);
    (0..d.carte.ruches.len())
        .filter(|&i| !repousse(d, etat, i, instant))
        .min_by(|&a, &b| {
            let da = crate::trajets::distance(base, d.carte.ruches[a]);
            let db = crate::trajets::distance(base, d.carte.ruches[b]);
            da.total_cmp(&db)
        })
}

/// La horde d'une vague : une part de celle de sa couvée, sans la couvée (D607).
pub fn horde_vague(d: &Donnees, niveau: usize) -> Vec<(String, usize)> {
    let part = d.flottes.combat.defense.part_horde;
    horde(d, niveau)
        .into_iter()
        .filter(|(g, _)| g != "ruche")
        .map(|(g, n)| (g, (n as f64 * part - 1e-9).ceil() as usize))
        .filter(|(_, n)| *n > 0)
        .collect()
}

/// La vague d'une ruche contre la base : sa horde (sans la ruche) contre les tourelles du Périmètre
/// et la base elle-même ; ne change rien à l'état (D607).
pub fn jouer_vague(d: &Donnees, etat: &EtatBase, ruche: usize, instant: i64) -> Combat {
    let r = &d.flottes.combat;
    let mut unites = Vec::new();
    let mut profils = Vec::new();
    let niveau = niveau_ruche(d, etat, ruche, instant);
    for (genre, n) in horde_vague(d, niveau) {
        for _ in 0..n {
            unites.push(UniteCombat {
                camp: Camp::Assaillant,
                genre: genre.clone(),
                vaisseau: None,
            });
            profils.push(profil_essaim(d, &genre));
        }
    }
    let base_tourelle = d.flottes.apport("tourelle_0").map_or(0.0, |a| a.puissance);
    for &g in &etat.tourelles {
        let puissance = d
            .flottes
            .apport(&format!("tourelle_{g}"))
            .map_or(base_tourelle * (1.0 + f64::from(g)), |a| a.puissance);
        unites.push(UniteCombat {
            camp: Camp::Defenseur,
            genre: "tour".into(),
            vaisseau: None,
        });
        profils.push(Profil {
            puissance: puissance * r.puissance_par_point,
            blindage: r.defense.blindage_tourelle,
        });
    }
    // Les gardes d'Open Security en poste (D647).
    let garde = &d.securite.garde;
    for _ in 0..crate::securite::en_poste(etat, instant) {
        unites.push(UniteCombat {
            camp: Camp::Defenseur,
            genre: "garde".into(),
            vaisseau: None,
        });
        profils.push(Profil {
            puissance: garde.puissance * r.puissance_par_point,
            blindage: garde.blindage,
        });
    }
    unites.push(UniteCombat {
        camp: Camp::Defenseur,
        genre: "bat".into(),
        vaisseau: None,
    });
    profils.push(Profil {
        puissance: 0.0,
        blindage: r.defense.blindage_base,
    });
    let gardes = ["tour".to_string(), "garde".to_string()];
    let regle = Cible {
        genre: "bat",
        gardes: &gardes,
        gardes_max: 0,
    };
    let sante = vec![1.0; unites.len()];
    let (sante, salves) = echanger(
        d,
        &unites,
        &profils,
        sante,
        &regle,
        Hasard::nouveau(instant, ruche, 255),
    );
    let fin = sante.last().cloned().unwrap_or_default();
    let base = fin.last().copied().unwrap_or(1.0);
    // Le bouclier dôme allumé (D627) : la base ne prend plus qu'une part des dégâts.
    let part = if etat.bouclier {
        d.production.perimetre.bouclier_degats
    } else {
        1.0
    };
    Combat {
        instant,
        ruche,
        niveau,
        flotte: 0,
        flotte_detruite: false,
        ruche_detruite: false,
        defense: Some(Defense {
            repoussee: !debout(&unites, &fin, Camp::Assaillant),
            degats_pct: (1.0 - base) * r.defense.degats_max_pct * part,
        }),
        unites,
        sante,
        salves,
    }
}

/// Prévoit la prochaine vague, si aucune ne vient : partie de la ruche debout la plus proche, elle
/// arrive `periode_s` après `depuis`, ou à la fin de la marée haute si la mer est haute à ce
/// moment-là : l'Essaim ne traverse pas l'eau (D633). Seulement après la prise en main (D607).
pub fn prevoir_vague(d: &Donnees, etat: &mut EtatBase, depuis: i64) {
    if etat.vague.is_some() || etat.tutoriel < crate::etat::TUTO_LIBRE {
        return;
    }
    if let Some(ruche) = ruche_proche(d, etat, depuis) {
        etat.vague = Some(Vague {
            ruche,
            arrivee: apres_maree(depuis + d.flottes.combat.defense.periode_s),
        });
    }
}

/// L'instant `t`, ou la fin de la marée haute si la mer est haute à cet instant (D633).
pub fn apres_maree(t: i64) -> i64 {
    if crate::marees::haute(t) {
        crate::marees::fin_maree(t)
    } else {
        t
    }
}

/// La vague arrive : si sa ruche a été détruite entre-temps, elle ne vient pas ; sinon le combat, et
/// les dégâts généraux de la base montent (D531). Puis la suivante est prévue (D607).
pub fn arrivee_vague(d: &Donnees, etat: &mut EtatBase) {
    let Some(vague) = etat.vague.take() else {
        return;
    };
    if !repousse(d, etat, vague.ruche, vague.arrivee) {
        let combat = jouer_vague(d, etat, vague.ruche, vague.arrivee);
        if let Some(defense) = &combat.defense {
            etat.degats_pct = (etat.degats_pct + defense.degats_pct).min(100.0);
            let issue = crate::journal::Evenement::Vague {
                repoussee: defense.repoussee,
                degats_pct: defense.degats_pct,
            };
            crate::journal::noter(etat, vague.arrivee, issue);
        }
        etat.combats.push(combat);
        let trop = etat.combats.len().saturating_sub(5);
        etat.combats.drain(..trop);
    } else {
        let arretee = crate::journal::Evenement::VagueArretee { ruche: vague.ruche };
        crate::journal::noter(etat, vague.arrivee, arretee);
    }
    prevoir_vague(d, etat, vague.arrivee);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;
    use crate::flottes::Vaisseau;

    /// Une flotte de `n` véhicules terrestres, chacun avec `tourelles` tourelles.
    fn flotte(n: usize, tourelles: usize) -> Flotte {
        let d = donnees();
        let mut f = Flotte::vide([0.0, 0.0]);
        for _ in 0..n {
            let mut v = Vaisseau::d_usine(d, "buggy");
            v.equipements.push("veh_combat".into());
            if tourelles > 0 {
                v.contenus.insert(
                    "veh_combat".into(),
                    [("tourelle_0".to_string(), tourelles as f64)].into(),
                );
            }
            f.vaisseaux.push(v);
        }
        f
    }

    #[test]
    fn equilibre_contre_les_ruches() {
        let d = donnees();
        for (n, t) in [(1, 1), (1, 2), (2, 2), (3, 2)] {
            for ruche in 0..3 {
                let mut gagne = 0;
                let essais = 20;
                for k in 0..essais {
                    let c = jouer(d, &flotte(n, t), 0, ruche, 1 + ruche, 1_000 + k * 7919);
                    gagne += usize::from(c.ruche_detruite);
                }
                println!(
                    "{n} véhicule(s) × {t} tourelle(s), ruche niveau {} : {gagne}/{essais}",
                    1 + ruche
                );
            }
        }
    }

    #[test]
    fn equilibre_des_vagues_contre_la_base() {
        let d = donnees();
        for tourelles in [0, 3, 4, 6, 9] {
            for ruche in 0..3 {
                let mut etat = EtatBase::neuve(0);
                etat.tourelles = vec![0; tourelles];
                let (mut repoussees, mut degats) = (0, 0.0);
                let essais = 20;
                for k in 0..essais {
                    let c = jouer_vague(d, &etat, ruche, 1_000 + k * 7919);
                    let issue = c.defense.unwrap();
                    repoussees += usize::from(issue.repoussee);
                    degats += issue.degats_pct;
                }
                println!(
                    "{tourelles} tourelle(s), ruche niveau {} : {repoussees}/{essais} repoussées, {:.1} % de dégâts en moyenne",
                    niveau_ruche(d, &etat, ruche, 1_000),
                    degats / essais as f64
                );
            }
        }
    }

    /// D627 : le bouclier dôme allumé réduit les dégâts d'une vague, et consomme beaucoup.
    #[test]
    fn le_bouclier_amortit_la_vague() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        let sans = jouer_vague(d, &etat, 0, 4_242).defense.unwrap().degats_pct;
        assert!(sans > 0.0);
        let avant = crate::bilan::calculer_avec(d, &etat).consommation_mw
            [&crate::types::IdBatiment::Perimetre];
        crate::actions::jouer_avec(
            d,
            &mut etat,
            &crate::actions::Action::Bouclier { actif: true },
            0,
        )
        .unwrap();
        assert!(etat.bouclier);
        let avec = jouer_vague(d, &etat, 0, 4_242).defense.unwrap().degats_pct;
        assert!((avec - sans * d.production.perimetre.bouclier_degats).abs() < 1e-9);
        let apres = crate::bilan::calculer_avec(d, &etat).consommation_mw
            [&crate::types::IdBatiment::Perimetre];
        assert!((apres - avant - d.production.perimetre.bouclier_mw).abs() < 1e-9);
    }

    /// D607 : la vague vient de la ruche la plus proche, arrive, frappe la base ; détruire sa ruche
    /// avant l'arrivée l'arrête.
    #[test]
    fn la_vague_arrive_ou_s_arrete() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        crate::temps::avancer_avec(d, &mut etat, 10);
        let vague = etat.vague.clone().expect("une vague est prévue");
        assert_eq!(Some(vague.ruche), ruche_proche(d, &etat, 0));
        assert_eq!(
            vague.arrivee,
            apres_maree(d.flottes.combat.defense.periode_s)
        );
        assert!(!crate::marees::haute(vague.arrivee));
        // Sans tourelle, la horde atteint la base.
        crate::temps::avancer_avec(d, &mut etat, vague.arrivee + 60);
        let c = etat.combats.last().expect("la vague a frappé");
        assert!(c
            .defense
            .as_ref()
            .is_some_and(|x| !x.repoussee && x.degats_pct > 0.0));
        assert!(etat.degats_pct > 0.0);
        let suivante = etat.vague.clone().expect("la suivante est prévue");
        assert_eq!(
            suivante.arrivee,
            apres_maree(vague.arrivee + d.flottes.combat.defense.periode_s)
        );
        // Sa ruche détruite avant qu'elle arrive : pas de combat.
        etat.ruches_detruites
            .insert(suivante.ruche, suivante.arrivee - 10);
        let avant = etat.combats.len();
        crate::temps::avancer_avec(d, &mut etat, suivante.arrivee + 60);
        assert_eq!(etat.combats.len(), avant);
        // Pendant la prise en main, rien ne vient.
        let mut neuve = EtatBase::neuve(0);
        neuve.tutoriel = 0;
        crate::temps::avancer_avec(d, &mut neuve, 10);
        assert!(neuve.vague.is_none());
    }

    /// D633 : une vague qui tomberait à marée haute arrive quand la mer redescend.
    #[test]
    fn la_vague_attend_la_maree_basse() {
        let d = donnees();
        let periode = d.flottes.combat.defense.periode_s;
        // Un départ calculé pour que l'arrivée tombe au début d'une marée haute.
        let haute = (0..crate::marees::CYCLE_S)
            .map(|k| 1_800_000_000 + k)
            .find(|&t| crate::marees::haute(t) && !crate::marees::haute(t - 1))
            .unwrap();
        let mut etat = EtatBase::neuve(haute - periode);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        crate::temps::avancer_avec(d, &mut etat, haute - periode + 10);
        let vague = etat.vague.clone().expect("une vague est prévue");
        assert_eq!(vague.arrivee, haute + crate::marees::HAUTE_S);
    }

    #[test]
    fn le_combat_se_rejoue_a_l_identique() {
        let d = donnees();
        let f = flotte(2, 2);
        assert_eq!(jouer(d, &f, 0, 1, 2, 42), jouer(d, &f, 0, 1, 2, 42));
        // Sans tourelle, personne ne se bat.
        assert!(combattants(d, &flotte(1, 0)).is_empty());
        let c = jouer(d, &f, 0, 1, 2, 42);
        assert_eq!(c.sante.len(), c.salves.len() + 1);
        assert!(c.salves.len() <= d.flottes.combat.salves_max);
    }

    #[test]
    fn les_couvees_grandissent_et_renaissent_jeunes() {
        let d = donnees();
        let r = &d.flottes.combat;
        let mut etat = EtatBase::neuve(1_000_000);
        // À l'arrivée du colon, des jeunes et des anciennes.
        let niveaux: Vec<usize> = (0..r.niveaux)
            .map(|k| niveau_ruche(d, &etat, k, 1_000_000))
            .collect();
        assert_eq!(niveaux.iter().min(), Some(&1));
        assert_eq!(niveaux.iter().max(), Some(&r.niveaux));
        // Un palier plus tard, la jeune a pris un niveau ; la plus vieille reste au sommet.
        let plus_tard = 1_000_000 + r.palier_s;
        assert_eq!(niveau_ruche(d, &etat, 0, plus_tard), 2);
        assert_eq!(niveau_ruche(d, &etat, r.niveaux - 1, plus_tard), r.niveaux);
        // Sa horde grossit avec le niveau.
        let total = |n| horde(d, n).iter().map(|(_, k)| k).sum::<usize>();
        assert!(total(r.niveaux) > total(1));
        // Détruite, elle renaît au niveau 1 à sa repousse.
        etat.ruches_detruites.insert(r.niveaux - 1, plus_tard);
        assert_eq!(
            niveau_ruche(d, &etat, r.niveaux - 1, plus_tard + r.repousse_s),
            1
        );
    }
}
