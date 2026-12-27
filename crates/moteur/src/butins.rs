//! D1187 (Preda, 18/12, Q-K279 : « une table des loots pour la cartographie, les camps, épaves etc. doit exister et
//! être en lien avec le niveau du joueur pour ne pas l'arrêter dans son développement ») : ce que chaque source de butin
//! donne en plus de son contenu de base, selon le niveau du Commandement du colon (`donnees/butins.toml`).
//! D1872 (Preda, 26/12 : « une table de loot toujours adaptée au joueur, afin qu'il acquière ce qui lui est utile
//! actuellement et pour se développer ; prendre en compte aussi sa ligue ») : une ligne ne compte que si l'objet sert à ce
//! colon à cet instant, et un butin cherche d'abord ce qui lui manque pour sa quête et ses prochains niveaux.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::Donnees;
use crate::etat::EtatBase;
use crate::types::{IdBatiment, Ligue};

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FichierButins {
    pub besoin: ReglesBesoin,
    #[serde(rename = "ligne")]
    pub lignes: Vec<LigneButin>,
}

/// D1872 : ce qui manque au colon, cherché en plus de la table.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesBesoin {
    pub sources: Vec<String>,
    /// La chance (%) qu'un butin donne une des choses qui manquent.
    pub chance: f64,
    /// La part (%) de ce qui manque, et le poids le plus lourd, en kg (une unité au moins).
    pub part_pct: f64,
    pub poids_max_kg: f64,
    /// Après autant de camps sans rien d'utile, le suivant donne forcément.
    pub camps_vides_max: u32,
}

/// Une ligne de la table : un objet que ces sources donnent, à ce niveau, à cette chance.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct LigneButin {
    /// Les sortes de points d'intérêt (Savanah) ou d'événements qui la donnent.
    pub sources: Vec<String>,
    pub objet: String,
    pub quantite: f64,
    /// La chance (%) de la trouver, tirée une fois par butin.
    pub chance: f64,
    /// Les niveaux du Commandement où elle compte (inclus).
    #[serde(default)]
    pub niveau_min: u32,
    #[serde(default = "sans_max")]
    pub niveau_max: u32,
    /// Les ligues pour qui elle compte ; aucune : tout le monde.
    #[serde(default)]
    pub ligues: Vec<Ligue>,
    /// L'objet sert tant que l'Entrepôt en a moins que cela ; absent : deux fois la quantité, dix en vrac.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub jusqu_a: Option<f64>,
}

impl LigneButin {
    /// Au-delà de ce stock, l'objet ne sert plus à grand-chose : la ligne ne compte pas.
    pub fn plafond(&self, d: &Donnees) -> f64 {
        let vrac = d.objet(&self.objet).is_some_and(|o| o.vrac);
        self.jusqu_a
            .unwrap_or(self.quantite * if vrac { 10.0 } else { 2.0 })
    }
}

fn sans_max() -> u32 {
    u32::MAX
}

/// Les lignes de cette source ouvertes à ce niveau et à cette ligue.
pub fn lignes<'a>(
    d: &'a Donnees,
    source: &'a str,
    niveau: u32,
    ligue: Option<Ligue>,
) -> impl Iterator<Item = &'a LigneButin> {
    d.butins.lignes.iter().filter(move |l| {
        l.sources.iter().any(|s| s == source)
            && niveau >= l.niveau_min
            && niveau <= l.niveau_max
            && (l.ligues.is_empty() || ligue.is_some_and(|x| l.ligues.contains(&x)))
    })
}

/// Ce qui manque au colon : la pièce de sa quête d'abord ; sinon, les matériaux du prochain niveau de ses bâtiments (pour
/// chaque matériau, le plus proche d'être payé).
pub fn besoins(d: &Donnees, etat: &EtatBase) -> BTreeMap<String, f64> {
    let quete = crate::quetes::manque(d, etat);
    if !quete.is_empty() {
        return quete;
    }
    let mut besoins: BTreeMap<String, f64> = BTreeMap::new();
    for (id, b) in &etat.batiments {
        if b.niveau == 0 || b.niveau >= d.batiments.regles.niveau_max {
            continue;
        }
        let Some(cout) = crate::actions::cout_amelioration(d, *id, b.niveau + 1) else {
            continue;
        };
        for m in cout.materiaux {
            let manque = m.quantite - etat.stock(&m.objet);
            if manque > 0.0 {
                let q = besoins.entry(m.objet).or_insert(manque);
                *q = q.min(manque);
            }
        }
    }
    besoins
}

/// Un objet qui manque, tiré au sort, et combien ce butin en donne.
fn chercher(d: &Donnees, etat: &EtatBase, hasard: f64) -> Option<(String, f64)> {
    let r = &d.butins.besoin;
    let besoins = besoins(d, etat);
    let rang = ((hasard * besoins.len() as f64) as usize).min(besoins.len().checked_sub(1)?);
    let (objet, manque) = besoins.into_iter().nth(rang)?;
    let place = (r.poids_max_kg / d.poids_kg(&objet).max(1e-9)).floor();
    let q = (manque * r.part_pct / 100.0).ceil().min(place).max(1.0);
    Some((objet, q))
}

/// Ce que la table ajoute à un butin de `source` pour ce colon, tiré de `graine` et `cle` (le même tirage pour le même
/// butin). Vide : rien d'utile cette fois.
pub fn tirer(
    d: &Donnees,
    etat: &EtatBase,
    source: &str,
    graine: i64,
    cle: &str,
) -> BTreeMap<String, f64> {
    let r = &d.butins.besoin;
    let tire =
        |quoi: &str, k: usize| crate::flottes::tirage(graine, &format!("{cle}:butin:{quoi}"), k);
    let niveau = etat.niveau(IdBatiment::Commandement);
    let utiles: Vec<&LigneButin> = lignes(d, source, niveau, etat.ligue)
        .filter(|l| etat.stock(&l.objet) < l.plafond(d))
        .collect();
    let mut extra: BTreeMap<String, f64> = BTreeMap::new();
    for (k, l) in utiles.iter().enumerate() {
        if tire(&l.objet, k) < l.chance {
            *extra.entry(l.objet.clone()).or_insert(0.0) += l.quantite;
        }
    }
    let cherche = r.sources.iter().any(|s| s == source);
    if cherche && tire("besoin", 0) < r.chance {
        if let Some((objet, q)) = chercher(d, etat, tire("besoin", 1) / 100.0) {
            *extra.entry(objet).or_insert(0.0) += q;
        }
    }
    // Pas de malchance sans fin (Preda : « oui ») : ce qui manque, ou une des lignes utiles selon leurs chances.
    if extra.is_empty() && source == "bandits" && etat.camps_vides >= r.camps_vides_max {
        let force = chercher(d, etat, tire("besoin", 1) / 100.0).or_else(|| {
            let total: f64 = utiles.iter().map(|l| l.chance).sum();
            let mut reste = tire("force", 0) / 100.0 * total;
            utiles
                .iter()
                .find(|l| {
                    reste -= l.chance;
                    reste < 0.0
                })
                .map(|l| (l.objet.clone(), l.quantite))
        });
        extra.extend(force);
    }
    extra
}

/// Ajoute `extra` à `contenu`.
pub fn ajouter(contenu: &mut BTreeMap<String, f64>, extra: BTreeMap<String, f64>) {
    for (objet, q) in extra {
        *contenu.entry(objet).or_insert(0.0) += q;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    /// Chaque objet de la table existe, chaque source aussi, et chaque palier a de quoi.
    #[test]
    fn la_table_des_butins_tient() {
        let d = donnees();
        let sources: Vec<&str> = d
            .flottes
            .sortes_interet
            .iter()
            .map(|s| s.id.as_str())
            .chain(d.evenements.sortes.iter().map(|s| s.id.as_str()))
            .collect();
        for l in &d.butins.lignes {
            assert!(d.objet(&l.objet).is_some(), "objet inconnu : {}", l.objet);
            for s in &l.sources {
                assert!(sources.contains(&s.as_str()), "source inconnue : {s}");
            }
            assert!(l.niveau_min <= l.niveau_max && l.chance > 0.0 && l.chance <= 100.0);
        }
        for s in &d.butins.besoin.sources {
            assert!(sources.contains(&s.as_str()), "source inconnue : {s}");
        }
        for niveau in [0, 15, 40] {
            for (source, n) in [("epave", 2), ("bandits", 4)] {
                let pour = |ligue| lignes(d, source, niveau, ligue).count();
                assert!(pour(None) >= n, "{source} au niveau {niveau}");
            }
            // Chaque ligue a ses lignes en plus, dans les camps.
            for f in &d.ligues.ligues {
                assert!(
                    lignes(d, "bandits", niveau.max(5), Some(f.id)).count()
                        > lignes(d, "bandits", niveau.max(5), None).count(),
                    "{:?} au niveau {niveau}",
                    f.id
                );
            }
        }
    }

    fn colon(niveau: u32) -> EtatBase {
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        etat.batiments
            .get_mut(&IdBatiment::Commandement)
            .unwrap()
            .niveau = niveau;
        etat
    }

    /// Le tirage est le même pour le même butin ; sur beaucoup de butins, les chances sont tenues ; un débutant ne trouve
    /// pas ce qui sert au colon avancé ; et ce qu'on a déjà en nombre ne tombe plus.
    #[test]
    fn le_tirage_suit_les_chances_le_niveau_et_le_stock() {
        let d = donnees();
        let mut etat = colon(0);
        assert_eq!(
            tirer(d, &etat, "bandits", 7, "a"),
            tirer(d, &etat, "bandits", 7, "a")
        );
        let n: i64 = 4000;
        let part = |etat: &EtatBase, source: &str, objet: &str| {
            let oui = (0..n)
                .filter(|g| tirer(d, etat, source, *g, "camp").contains_key(objet))
                .count();
            oui as f64 / n as f64 * 100.0
        };
        assert!((part(&etat, "bandits", "moule_disque") - 8.0).abs() < 2.0);
        assert_eq!(part(&etat, "epave", "machine_formeuse2"), 0.0);
        assert!(part(&colon(40), "epave", "machine_formeuse2") > 0.0);
        etat.ajouter("moule_disque", 1.0);
        assert_eq!(part(&etat, "bandits", "moule_disque"), 0.0);
    }

    /// Une ligue trouve ses objets, les autres non.
    #[test]
    fn la_ligue_change_le_butin() {
        let d = donnees();
        let mut etat = colon(6);
        let l = d
            .butins
            .lignes
            .iter()
            .find(|l| l.ligues == [Ligue::Support] && l.niveau_min <= 6)
            .unwrap();
        let trouve = |etat: &EtatBase| {
            (0..400).any(|g| tirer(d, etat, &l.sources[0], g, "x").contains_key(&l.objet))
        };
        assert!(!trouve(&etat));
        etat.ligue = Some(Ligue::Support);
        assert!(trouve(&etat));
    }

    /// Les butins cherchent ce qui manque : la pièce de la quête d'abord, sinon les prochains niveaux ; et après deux camps
    /// sans rien, le suivant donne toujours.
    #[test]
    fn les_butins_cherchent_ce_qui_manque() {
        let d = donnees();
        let mut etat = colon(6);
        assert!(besoins(d, &etat).contains_key("lingot_fer"));
        etat.quete = Some(crate::quetes::EtatQuete {
            id: "chasseur".into(),
            etape: 1,
            pris: false,
        });
        let manque = besoins(d, &etat);
        assert!(manque.contains_key("capteur") && !manque.contains_key("lingot_fer"));
        let vides = |etat: &EtatBase| {
            (0..2000)
                .filter(|g| tirer(d, etat, "bandits", *g, "c").is_empty())
                .count()
        };
        assert!(vides(&etat) > 0);
        etat.camps_vides = d.butins.besoin.camps_vides_max;
        assert_eq!(vides(&etat), 0);
    }
}
