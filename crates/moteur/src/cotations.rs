//! D1850 (Preda, 24/12 : « développer le Trader avec la Bourse, les actions des entreprises de la Métropole, et des cours
//! qui fluctuent légèrement d'une planète à l'autre, ainsi que des monnaies différentes ») : le marché des actions,
//! commun à tous les colons.
//!
//! Une cloche sonne toutes les `cloche_s` secondes : les cours et les monnaies ne bougent qu'à elle. Le cours d'une action
//! sur une planète est la valeur commune de la compagnie, plus l'écart propre à cette planète (il revient vers zéro en
//! quelques heures), plus les nouvelles (une part tout de suite, le reste en quelques heures), plus une part du poids des
//! ordres des Traders. Les tirages viennent du serveur, au hasard : rien ne se calcule d'avance.
//!
//! Tous les écarts sont des logarithmes : 0,04 est « 4 % plus cher ».

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::{Donnees, PLANETES_OUVERTES};

/// Dans les cotations, ce que vaut la monnaie d'une planète se range avec les actions : « planète:monnaie ».
pub const MONNAIE: &str = "monnaie";

/// Les cloches qu'une panne du serveur fait rattraper, au plus (sept jours) : au-delà, elles ne changent plus rien.
pub const RATTRAPAGE_MAX: i64 = 672;

/// La clé d'une cotation : « planète:compagnie ».
pub fn cle(planete: &str, compagnie: &str) -> String {
    format!("{planete}:{compagnie}")
}

/// Une nouvelle d'une compagnie : elle fait monter ou baisser son action sur une planète.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NouvelleBourse {
    /// L'heure réelle de la cloche qui l'a annoncée.
    #[ts(type = "number")]
    pub le: i64,
    pub planete: String,
    pub compagnie: String,
    pub hausse: bool,
    pub forte: bool,
    /// Une affaire de la compagnie (« 0 », « 1 »…) ou un fait de la planète (« mine », « bastion »…).
    pub sujet: String,
}

/// L'action d'une compagnie sur une planète : ce qui l'écarte de la valeur commune.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Titre {
    pub ecart: f64,
    /// Ce que les nouvelles ont déjà fait, et ce qu'elles vont encore faire.
    pub nouvelle: f64,
    pub a_venir: f64,
    /// Le poids des ordres de tous les Traders.
    pub poids: f64,
}

/// Le marché, tel que le serveur le garde. Un joueur n'en voit que [`MarcheVu`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Marche {
    /// Le numéro de la dernière cloche (l'heure réelle divisée par `cloche_s`).
    pub cloche: i64,
    pub communs: BTreeMap<String, f64>,
    pub titres: BTreeMap<String, Titre>,
    pub monnaies: BTreeMap<String, f64>,
    /// Les Traders actifs, qui se partagent `poids_commun`.
    pub traders: u32,
}

/// Ce que chaque base sait du marché : le serveur l'écrit à chaque lecture et avant chaque action.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MarcheVu {
    /// L'heure réelle de la dernière cloche (0 : pas de marché, chaque action est à son prix de référence).
    #[ts(type = "number")]
    pub le: i64,
    /// La part du poids d'un ordre que les autres Traders ressentent.
    pub part: f64,
    /// Chaque cotation, rapportée à sa référence (1,04 : 4 % plus cher), et celle d'il y a 24 h. Les monnaies de tous, les
    /// actions seulement pour une base qui a une Bourse.
    #[ts(type = "Record<string, number>")]
    pub cotes: BTreeMap<String, f64>,
    #[ts(type = "Record<string, number>")]
    pub hier: BTreeMap<String, f64>,
    /// Les nouvelles récentes, la dernière d'abord.
    pub nouvelles: Vec<NouvelleBourse>,
}

/// Ce qui reste, à chaque cloche, d'un écart qui perd sa moitié en `demi_h` heures.
fn garde(cloche_s: i64, demi_h: f64) -> f64 {
    libm::pow(0.5, cloche_s as f64 / 3600.0 / demi_h.max(1e-6))
}

/// Un tirage normal (moyenne 0, écart-type 1) à partir de deux tirages uniformes entre 0 et 1.
fn normal(hasard: &mut impl FnMut() -> f64) -> f64 {
    let (a, b) = (hasard(), hasard());
    libm::sqrt(-2.0 * libm::log(a.max(1e-12))) * libm::cos(std::f64::consts::TAU * b)
}

/// Une marche rappelée vers zéro, d'écart-type `ecart` à la longue.
fn pas(x: f64, garde: f64, ecart: f64, hasard: &mut impl FnMut() -> f64) -> f64 {
    x * garde + ecart * libm::sqrt(1.0 - garde * garde) * normal(hasard)
}

impl Marche {
    /// Un marché qui ouvre à cette cloche, déjà en mouvement.
    pub fn ouvrir(d: &Donnees, cloche: i64, hasard: &mut impl FnMut() -> f64) -> Self {
        let mut m = Marche {
            cloche: cloche - 2 * RATTRAPAGE_MAX,
            ..Marche::default()
        };
        while m.cloche < cloche {
            m.sonner(d, hasard);
        }
        m
    }

    /// Les cloches à sonner pour arriver à `cloche` ; après une longue panne, les plus anciennes sont sautées.
    pub fn retard(&mut self, cloche: i64) -> i64 {
        self.cloche = self.cloche.max(cloche - RATTRAPAGE_MAX);
        (cloche - self.cloche).max(0)
    }

    /// Une cloche : chaque écart revient un peu vers zéro et reçoit sa part de hasard. Rend la nouvelle qu'elle annonce.
    pub fn sonner(
        &mut self,
        d: &Donnees,
        hasard: &mut impl FnMut() -> f64,
    ) -> Option<NouvelleBourse> {
        let r = &d.ligues.bourse;
        let s = r.cloche_s;
        self.cloche += 1;
        let par_jour = 86_400.0 / s as f64;
        let commun = garde(s, r.commun_demi_h);
        let (ecart, vieille) = (garde(s, r.ecart_demi_h), garde(s, r.nouvelle_oubli_h));
        let (a_venir, poids) = (garde(s, r.nouvelle_demi_h), garde(s, r.poids_demi_h));
        for c in &r.compagnies {
            let x = self.communs.entry(c.id.clone()).or_default();
            *x = pas(*x, commun, c.vivacite * r.commun_pct / 100.0, hasard);
            for p in PLANETES_OUVERTES {
                let t = self.titres.entry(cle(p, &c.id)).or_default();
                t.ecart = pas(t.ecart, ecart, c.vivacite * r.ecart_pct / 100.0, hasard);
                let passe = t.a_venir * (1.0 - a_venir);
                t.a_venir -= passe;
                t.nouvelle = t.nouvelle * vieille + passe;
                t.poids *= poids;
            }
        }
        let change = &d.capitale.change;
        let monnaie = garde(s, change.demi_h);
        for p in PLANETES_OUVERTES {
            let x = self.monnaies.entry(p.to_string()).or_default();
            *x = pas(*x, monnaie, change.ecart_pct / 100.0, hasard);
        }
        // Une nouvelle au plus par cloche, sur une planète et une compagnie prises au hasard.
        if hasard() >= r.nouvelles_jour * PLANETES_OUVERTES.len() as f64 / par_jour {
            return None;
        }
        let planete = PLANETES_OUVERTES[rang(hasard(), PLANETES_OUVERTES.len())];
        let compagnie = &r.compagnies[rang(hasard(), r.compagnies.len())];
        let nouvelle = NouvelleBourse {
            le: self.cloche * s,
            planete: planete.to_string(),
            compagnie: compagnie.id.clone(),
            hausse: hasard() < 0.5,
            forte: hasard() < 0.4,
            sujet: rang(hasard(), r.sujets.max(1)).to_string(),
        };
        self.annoncer(d, &nouvelle);
        Some(nouvelle)
    }

    /// Une nouvelle tombe : une part passe tout de suite dans le cours, le reste suivra.
    pub fn annoncer(&mut self, d: &Donnees, n: &NouvelleBourse) {
        let r = &d.ligues.bourse;
        let Some(c) = r.compagnies.iter().find(|c| c.id == n.compagnie) else {
            return;
        };
        let taille = if n.forte {
            r.nouvelle_forte_pct
        } else {
            r.nouvelle_pct
        };
        let x = c.vivacite * taille / 100.0 * if n.hausse { 1.0 } else { -1.0 };
        let t = self
            .titres
            .entry(cle(&n.planete, &n.compagnie))
            .or_default();
        t.nouvelle += x * r.nouvelle_choc;
        t.a_venir += x * (1.0 - r.nouvelle_choc);
    }

    /// Le poids d'un ordre (part de `poids_tx`, négatif pour une vente) s'ajoute à celui des autres.
    pub fn peser(&mut self, planete: &str, compagnie: &str, poids: f64) {
        self.titres
            .entry(cle(planete, compagnie))
            .or_default()
            .poids += poids;
    }

    /// La part du poids d'un ordre que tous ressentent : plus les Traders sont nombreux, moins chacun pèse sur les autres.
    pub fn part(&self, d: &Donnees) -> f64 {
        d.ligues.bourse.poids_commun / (2.0 + f64::from(self.traders))
    }

    /// Toutes les cotations du moment, rapportées à leur référence.
    pub fn cotes(&self, d: &Donnees) -> BTreeMap<String, f64> {
        let part = self.part(d);
        let arrondi = |x: f64| (libm::exp(x) * 1e5).round() / 1e5;
        let mut cotes = BTreeMap::new();
        for c in &d.ligues.bourse.compagnies {
            let commun = self.communs.get(&c.id).copied().unwrap_or(0.0);
            for p in PLANETES_OUVERTES {
                let k = cle(p, &c.id);
                let t = self.titres.get(&k).copied().unwrap_or_default();
                cotes.insert(k, arrondi(commun + t.ecart + t.nouvelle + part * t.poids));
            }
        }
        for p in PLANETES_OUVERTES {
            let x = self.monnaies.get(p).copied().unwrap_or(0.0);
            cotes.insert(cle(p, MONNAIE), arrondi(x));
        }
        cotes
    }

    /// Ce qu'en sait une base : tout pour une Bourse, les seules monnaies sinon.
    pub fn vu(
        &self,
        d: &Donnees,
        hier: BTreeMap<String, f64>,
        nouvelles: Vec<NouvelleBourse>,
        bourse: bool,
    ) -> MarcheVu {
        let (mut cotes, mut hier) = (self.cotes(d), hier);
        if !bourse {
            let monnaies = |k: &String, _: &mut f64| k.ends_with(&format!(":{MONNAIE}"));
            cotes.retain(monnaies);
            hier.retain(monnaies);
        }
        MarcheVu {
            le: self.cloche * d.ligues.bourse.cloche_s,
            part: self.part(d),
            cotes,
            hier,
            nouvelles: if bourse { nouvelles } else { Vec::new() },
        }
    }
}

fn rang(tirage: f64, nombre: usize) -> usize {
    ((tirage * nombre as f64) as usize).min(nombre.saturating_sub(1))
}

/// D1852 : ce qu'un fait de la planète (une nouvelle de PNN : son genre et sa cible) fait à une compagnie.
pub fn fait(genre: &str, cible: Option<&str>) -> Option<(&'static str, bool, &'static str)> {
    let cible = cible.unwrap_or("");
    match genre {
        // Une infrastructure de l'État touchée : la compagnie qui en vit baisse.
        "sabotage" | "missiles" if cible.starts_with("infra:") => {
            let quoi = &cible["infra:".len()..];
            [
                ("raffinerie", ("total", false, "raffinerie")),
                ("usine", ("defense_steel", false, "usine")),
                ("mine", ("coop_miniere", false, "mine")),
                ("ferme", ("sellr", false, "ferme")),
            ]
            .into_iter()
            .find_map(|(debut, effet)| quoi.starts_with(debut).then_some(effet))
        }
        // L'État touché ailleurs, ou une planète qui tient bon : on commande des plaques et des tourelles.
        "sabotage" | "missiles" => Some(("defense_steel", true, "attaque")),
        "defense" => Some(("agency", true, "defense")),
        "bastion_tombe" => Some(("defense_steel", true, "bastion")),
        "raid" => Some(("orebay", true, "raid")),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    /// Un hasard d'essai, toujours le même.
    pub(crate) fn hasard(graine: u64) -> impl FnMut() -> f64 {
        let mut x = graine.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
        move || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            (x >> 11) as f64 / (1u64 << 53) as f64
        }
    }

    #[test]
    fn les_cours_different_un_peu_d_une_planete_a_l_autre() {
        let d = donnees();
        let r = &d.ligues.bourse;
        let mut h = hasard(3);
        let mut m = Marche::ouvrir(d, 2_000_000, &mut h);
        assert_eq!(m.cloche, 2_000_000);
        let (mut ecarts, mut nouvelles, mut mesures) = (0.0, 0, 0.0);
        let jours = 60;
        for _ in 0..jours * 96 {
            nouvelles += usize::from(m.sonner(d, &mut h).is_some());
            let cotes = m.cotes(d);
            for c in &r.compagnies {
                let [a, b, e] = PLANETES_OUVERTES.map(|p| libm::log(cotes[&cle(p, &c.id)]));
                let moyenne = (a + b + e) / 3.0;
                ecarts += [a, b, e].map(|x| (x - moyenne).abs()).iter().sum::<f64>() / 3.0;
                mesures += 1.0;
                // Rien ne s'envole : chaque cours reste autour de sa référence.
                assert!([a, b, e].iter().all(|x| x.abs() < 0.5), "{a} {b} {e}");
            }
            for p in PLANETES_OUVERTES {
                assert!((cotes[&cle(p, MONNAIE)] - 1.0).abs() < 0.15);
            }
        }
        // « Légèrement » : l'écart que le tableau du Marché affiche, en moyenne.
        let ecart = 100.0 * ecarts / mesures;
        assert!((2.0..5.0).contains(&ecart), "{ecart} %");
        let par_jour = nouvelles as f64 / f64::from(jours) / PLANETES_OUVERTES.len() as f64;
        assert!((par_jour - r.nouvelles_jour).abs() < 0.8, "{par_jour}");
    }

    #[test]
    fn une_nouvelle_agit_en_partie_tout_de_suite() {
        let d = donnees();
        let mut m = Marche::default();
        let n = NouvelleBourse {
            le: 0,
            planete: "aliare".into(),
            compagnie: "total".into(),
            hausse: false,
            forte: true,
            sujet: "raffinerie".into(),
        };
        m.annoncer(d, &n);
        let k = cle("aliare", "total");
        let choc = 1.0 - m.cotes(d)[&k];
        let reste = -m.titres[&k].a_venir;
        assert!(choc > 0.005 && reste > choc, "{choc} puis {reste}");
        assert_eq!(m.cotes(d)[&cle("teide", "total")], 1.0);
    }

    #[test]
    fn une_base_sans_bourse_ne_voit_que_les_monnaies() {
        let d = donnees();
        let m = Marche::ouvrir(d, 1_000, &mut hasard(5));
        let nouvelle = m.vu(d, m.cotes(d), Vec::new(), false);
        assert_eq!(nouvelle.cotes.len(), PLANETES_OUVERTES.len());
        assert_eq!(nouvelle.hier.len(), PLANETES_OUVERTES.len());
        let tout = m.vu(d, m.cotes(d), Vec::new(), true);
        assert_eq!(
            tout.cotes.len(),
            PLANETES_OUVERTES.len() * (1 + d.ligues.bourse.compagnies.len())
        );
        // Une longue panne ne fait pas rejouer un mois de cloches.
        let mut m = m;
        assert_eq!(m.retard(1_000_000), RATTRAPAGE_MAX);
    }
}
