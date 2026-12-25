//! D1850 (Preda, 24/12 : « développer le Trader avec la Bourse, les actions des entreprises de la Métropole, et des cours
//! qui fluctuent légèrement d'une planète à l'autre, ainsi que des monnaies différentes ») : le marché des actions,
//! commun à tous les colons.
//!
//! Une cloche sonne toutes les `cloche_s` secondes : les cours et les monnaies ne bougent qu'à elle. Le cours d'une action
//! sur une planète est la valeur commune de la compagnie, plus l'écart propre à cette planète (il revient vers zéro en
//! quelques heures), plus les nouvelles (une part tout de suite, le reste en quelques heures), plus une part du poids des
//! ordres des Traders. Les tirages viennent du serveur, au hasard : rien ne se calcule d'avance.
//!
//! D1853, D1854 (Preda, 24/12) : certaines compagnies ont un caractère, une règle qui les fait monter ou baisser d'une séance
//! à l'autre sur toutes les planètes, et ce que les colons font à l'État peut toucher une compagnie, tirée au hasard.
//!
//! Tous les écarts sont des logarithmes : 0,04 est « 4 % plus cher ». Le poids des ordres, lui, s'ajoute tel quel (D1855).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::bourse::{Caractere, Cotee};
use crate::donnees::{Donnees, PLANETES_OUVERTES};
use crate::locales::{self, Affaire, Affaires, Fin, Finies};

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
    /// Une affaire de la compagnie (« 0 », « 1 »…), un fait de la planète (« mine », « bastion »…) ou une [`RUMEUR`].
    pub sujet: String,
}

/// D1853 : une rumeur sur le caractère d'une compagnie. Elle ne fait bouger aucun cours.
pub const RUMEUR: &str = "rumeur";

/// Une semaine, et l'heure où la courbe de [`Caractere::Semaine`] est au plus haut : le vendredi, 17 h UTC (le 1er janvier
/// 1970 était un jeudi).
const SEMAINE_S: i64 = 7 * 86_400;
const VENDREDI_S: i64 = 86_400 + 17 * 3_600;

/// Un effet qui arrive peu à peu, puis s'oublie : ce qu'il a déjà fait au cours, et ce qu'il va encore faire.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Effet {
    pub fait: f64,
    pub a_venir: f64,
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
#[serde(default)]
pub struct Marche {
    /// Le numéro de la dernière cloche (l'heure réelle divisée par `cloche_s`).
    pub cloche: i64,
    pub communs: BTreeMap<String, f64>,
    pub titres: BTreeMap<String, Titre>,
    pub monnaies: BTreeMap<String, f64>,
    /// Les Traders actifs, qui se partagent `poids_commun`.
    pub traders: u32,
    /// D1853 : ce que les caractères font à la valeur commune de chaque compagnie.
    pub humeurs: BTreeMap<String, Effet>,
    /// Ce que valait chaque compagnie à la dernière séance.
    pub seance: BTreeMap<String, f64>,
    /// Ce que tous les Traders en tiennent (au prix de référence), que le serveur compte, et ce qu'ils en tenaient alors.
    pub tenus: BTreeMap<String, f64>,
    pub tenus_avant: BTreeMap<String, f64>,
    /// Les attaques des colons depuis la dernière séance.
    pub troubles: u32,
    /// D1854 : l'heure du dernier fait de chaque genre, et du dernier qui a touché chaque compagnie, par planète.
    pub faits: BTreeMap<String, i64>,
    /// D1856 : la petite compagnie de chaque Métropole, et celles qui sont finies.
    pub locales: Affaires,
    pub finies: Finies,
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
    /// D1856 : les petites compagnies finies : leurs actions sont payées, puis disparaissent.
    #[serde(default, skip_serializing_if = "Finies::is_empty")]
    pub finies: Finies,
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

    /// Une cloche : chaque écart revient un peu vers zéro et reçoit sa part de hasard. Rend les nouvelles qu'elle annonce.
    pub fn sonner(&mut self, d: &Donnees, hasard: &mut impl FnMut() -> f64) -> Vec<NouvelleBourse> {
        let r = &d.ligues.bourse;
        let s = r.cloche_s;
        self.cloche += 1;
        let par_jour = 86_400.0 / s as f64;
        let commun = garde(s, r.commun_demi_h);
        let (ecart, vieille) = (garde(s, r.ecart_demi_h), garde(s, r.nouvelle_oubli_h));
        let (a_venir, poids) = (garde(s, r.nouvelle_demi_h), garde(s, r.poids_demi_h));
        let humeur = garde(s, r.caractere_oubli_h);
        for e in self.humeurs.values_mut() {
            let passe = e.a_venir * (1.0 - a_venir);
            e.a_venir -= passe;
            e.fait = e.fait * humeur + passe;
        }
        for c in &r.compagnies {
            let x = self.communs.entry(c.id.clone()).or_default();
            *x = pas(*x, commun, c.vivacite * r.commun_pct / 100.0, hasard);
            for p in PLANETES_OUVERTES {
                let t = self.titres.entry(cle(p, &c.id)).or_default();
                t.ecart = pas(t.ecart, ecart, c.vivacite * r.ecart_pct / 100.0, hasard);
            }
        }
        for t in self.titres.values_mut() {
            let passe = t.a_venir * (1.0 - a_venir);
            t.a_venir -= passe;
            t.nouvelle = t.nouvelle * vieille + passe;
            t.poids *= poids;
        }
        let mut nouvelles = self.sonner_locales(d, hasard);
        let change = &d.capitale.change;
        let monnaie = garde(s, change.demi_h);
        for p in PLANETES_OUVERTES {
            let x = self.monnaies.entry(p.to_string()).or_default();
            *x = pas(*x, monnaie, change.ecart_pct / 100.0, hasard);
        }
        if (self.cloche * s) % (r.seance_h * 3600.0) as i64 == 0 {
            nouvelles.extend(self.ouvrir_seance(d, hasard));
        }
        // Une nouvelle au plus par cloche, sur une planète et une compagnie prises au hasard.
        if hasard() >= r.nouvelles_jour * PLANETES_OUVERTES.len() as f64 / par_jour {
            return nouvelles;
        }
        let planete = PLANETES_OUVERTES[rang(hasard(), PLANETES_OUVERTES.len())];
        let (compagnie, sujets) = self.une_compagnie(d, planete, hasard());
        let nouvelle = NouvelleBourse {
            le: self.cloche * s,
            planete: planete.to_string(),
            compagnie,
            hausse: hasard() < 0.5,
            forte: hasard() < 0.4,
            sujet: rang(hasard(), sujets.max(1)).to_string(),
        };
        let taille = if nouvelle.forte {
            r.nouvelle_forte_pct
        } else {
            r.nouvelle_pct
        };
        self.annoncer(d, &nouvelle, taille);
        nouvelles.push(nouvelle);
        nouvelles
    }

    /// La compagnie dont on parle : une grande, ou une petite de cette planète ; et le nombre de nouvelles écrites pour elle.
    fn une_compagnie(&self, d: &Donnees, planete: &str, tirage: f64) -> (String, usize) {
        let r = &d.ligues.bourse;
        let ici = locales::villes(d).filter(|(p, _)| *p == planete);
        let petites: Vec<String> = ici
            .filter_map(|(_, v)| Some(locales::id(v, self.locales.get(v)?.numero)))
            .collect();
        let n = rang(tirage, r.compagnies.len() + petites.len());
        match r.compagnies.get(n) {
            Some(c) => (c.id.clone(), r.sujets),
            None => (petites[n - r.compagnies.len()].clone(), r.locales.sujets),
        }
    }

    /// La cote d'une petite compagnie, sans le poids des ordres : c'est elle qui décide de sa fin.
    fn cote_locale(&self, planete: &str, compagnie: &str, x: f64) -> f64 {
        let t = self.titres.get(&cle(planete, compagnie)).copied();
        libm::exp(x + t.unwrap_or_default().nouvelle)
    }

    /// D1856 : une cloche des petites compagnies. Celle qui est rachetée ou en faillite laisse sa place à une autre.
    fn sonner_locales(
        &mut self,
        d: &Donnees,
        hasard: &mut impl FnMut() -> f64,
    ) -> Vec<NouvelleBourse> {
        let r = &d.ligues.bourse.locales;
        let s = d.ligues.bourse.cloche_s;
        let jour = s as f64 / 86_400.0;
        let (garde, elan) = (garde(s, r.elan_demi_h), r.elan_pct / 100.0);
        let mut nouvelles = Vec::new();
        for (planete, ville) in locales::villes(d) {
            let mut a = match self.locales.get(ville) {
                Some(a) => *a,
                None => Affaire {
                    elan: elan * normal(hasard),
                    ..Affaire::default()
                },
            };
            a.elan = pas(a.elan, garde, elan, hasard);
            a.x += a.elan * jour + r.pas_pct / 100.0 * libm::sqrt(jour) * normal(hasard);
            let id = locales::id(ville, a.numero);
            let cote = self.cote_locale(planete, &id, a.x);
            let faillite = cote <= 1.0 - r.faillite_pct / 100.0;
            if faillite || cote >= 1.0 + r.rachat_pct / 100.0 {
                let rend = if faillite {
                    r.liquidation_pct / 100.0
                } else {
                    1.0 + r.prime_pct / 100.0
                };
                let le = self.cloche * s;
                self.titres.remove(&cle(planete, &id));
                self.finies.insert(
                    id.clone(),
                    Fin {
                        le,
                        faillite,
                        cote: cote * rend,
                    },
                );
                nouvelles.push(NouvelleBourse {
                    le,
                    planete: planete.to_string(),
                    compagnie: id,
                    hausse: !faillite,
                    forte: true,
                    sujet: if faillite { "faillite" } else { "rachat" }.into(),
                });
                a = Affaire {
                    numero: a.numero + 1,
                    x: 0.0,
                    elan: elan * normal(hasard),
                };
            }
            self.locales.insert(ville.to_string(), a);
        }
        while self.finies.len() > locales::FINIES_MAX {
            let vieille = self.finies.iter().min_by_key(|(_, f)| f.le);
            let Some(id) = vieille.map(|(id, _)| id.clone()) else {
                break;
            };
            self.finies.remove(&id);
        }
        nouvelles
    }

    /// D1856 : une attaque près d'une Métropole fait parfois baisser sa petite compagnie.
    pub fn toucher_ville(
        &mut self,
        d: &Donnees,
        (planete, genre, cible): (&str, &str, Option<&str>),
        maintenant: i64,
        hasard: &mut impl FnMut() -> f64,
    ) -> Option<NouvelleBourse> {
        let r = &d.ligues.bourse;
        let ville = locales::ville_touchee(planete, genre, cible.unwrap_or(""))?;
        let affaire = *self.locales.get(&ville)?;
        let fait = cle(planete, &ville);
        let repos = maintenant - (r.fait_compagnie_repos_h * 3600.0) as i64;
        if self.faits.get(&fait).is_some_and(|le| *le > repos) {
            return None;
        }
        self.faits.insert(fait, maintenant);
        if hasard() >= r.locales.fait_chance {
            return None;
        }
        let nouvelle = NouvelleBourse {
            le: self.cloche * r.cloche_s,
            planete: planete.to_string(),
            compagnie: locales::id(&ville, affaire.numero),
            hausse: false,
            forte: false,
            sujet: "proche".into(),
        };
        let (bas, haut) = (r.locales.fait_min_pct, r.locales.fait_max_pct);
        self.annoncer(d, &nouvelle, bas + (haut - bas) * hasard());
        Some(nouvelle)
    }

    /// Ce que vaut une compagnie, toutes planètes ensemble.
    pub fn valeur(&self, d: &Donnees, c: &Cotee) -> f64 {
        let part = self.part(d);
        let titres = PLANETES_OUVERTES.map(|p| {
            let t = self.titres.get(&cle(p, &c.id)).copied();
            t.map_or(0.0, |t| t.ecart + t.nouvelle + part * t.poids)
        });
        self.commune(d, c) + titres.iter().sum::<f64>() / titres.len() as f64
    }

    /// La valeur commune d'une compagnie : son hasard à elle, son caractère, et sa courbe de la semaine si elle en a une.
    fn commune(&self, d: &Donnees, c: &Cotee) -> f64 {
        let semaine = if c.caractere == Some(Caractere::Semaine) {
            let le = self.cloche * d.ligues.bourse.cloche_s;
            let tour = (le - VENDREDI_S).rem_euclid(SEMAINE_S) as f64 / SEMAINE_S as f64;
            d.ligues.bourse.semaine_pct / 100.0 * libm::cos(std::f64::consts::TAU * tour)
        } else {
            0.0
        };
        self.communs.get(&c.id).copied().unwrap_or(0.0)
            + self.humeurs.get(&c.id).map_or(0.0, |e| e.fait)
            + semaine
    }

    /// D1853 : ce que chaque caractère fait à sa compagnie si une séance s'ouvre maintenant : de −1 (elle baisse) à 1.
    pub fn caracteres(&self, d: &Donnees) -> Vec<(String, f64)> {
        let compagnies = &d.ligues.bourse.compagnies;
        let bouge = |c: &Cotee| {
            let avant = self.seance.get(&c.id).copied();
            avant.map_or(0.0, |x| self.valeur(d, c) - x)
        };
        let tenu = |id: &str| self.tenus.get(id).copied().unwrap_or(0.0);
        let avant = |id: &str| self.tenus_avant.get(id).copied().unwrap_or(0.0);
        let (tout, tout_avant) = (
            self.tenus.values().sum::<f64>(),
            self.tenus_avant.values().sum::<f64>(),
        );
        let hausses = compagnies.iter().filter(|c| bouge(c) > 0.0).count();
        let mut forces = Vec::new();
        for c in compagnies {
            let Some(caractere) = c.caractere else {
                continue;
            };
            let regarde = c.regarde.as_deref().unwrap_or_default();
            let force = match caractere {
                // Un dixième de tout l'argent placé qui entre ou qui sort suffit à l'effet entier.
                Caractere::Contraire if tout.max(tout_avant) > 0.0 => {
                    let part = (tenu(&c.id) - avant(&c.id)) / tout.max(tout_avant);
                    -(10.0 * part).clamp(-1.0, 1.0)
                }
                Caractere::Suiveuse => match compagnies.iter().find(|x| x.id == regarde) {
                    Some(x) if bouge(x) > 0.0 => 1.0,
                    _ => -1.0,
                },
                // Une part égale à celle des autres compagnies, à moitié près.
                Caractere::Mesure if tout > 0.0 => {
                    let egal = tenu(&c.id) / tout * compagnies.len() as f64;
                    if (0.5..=1.5).contains(&egal) {
                        1.0
                    } else {
                        -0.7
                    }
                }
                Caractere::Rivale if tout > 0.0 => {
                    if tenu(&c.id) > tenu(regarde) {
                        1.0
                    } else {
                        -0.5
                    }
                }
                Caractere::Desordre => {
                    if self.troubles > 0 {
                        1.0
                    } else {
                        -0.5
                    }
                }
                Caractere::Tendance => {
                    if 10 * hausses >= 6 * compagnies.len() {
                        1.0
                    } else if 10 * hausses <= 4 * compagnies.len() {
                        -0.5
                    } else {
                        0.0
                    }
                }
                // Personne ne place d'argent, ou la courbe est tracée d'avance.
                _ => 0.0,
            };
            forces.push((c.id.clone(), force));
        }
        forces
    }

    /// D1853 : une séance s'ouvre : chaque compagnie suit son caractère, ou pas ; parfois, une rumeur en trahit un.
    fn ouvrir_seance(
        &mut self,
        d: &Donnees,
        hasard: &mut impl FnMut() -> f64,
    ) -> Option<NouvelleBourse> {
        let r = &d.ligues.bourse;
        for (id, force) in self.caracteres(d) {
            let (suit, taille) = (hasard() < r.caractere_chance, 0.5 + hasard());
            let vivacite = r.compagnies.iter().find(|c| c.id == id)?.vivacite;
            if suit {
                let plus = force * taille * vivacite * r.caractere_pct / 100.0;
                let au_plus = vivacite * r.caractere_max_pct / 100.0;
                let effet = self.humeurs.entry(id).or_default();
                let tout = effet.fait + effet.a_venir;
                effet.a_venir = (tout + plus).clamp(-au_plus, au_plus) - effet.fait;
            }
        }
        let valeurs = r.compagnies.iter();
        self.seance = valeurs.map(|c| (c.id.clone(), self.valeur(d, c))).collect();
        self.tenus_avant = self.tenus.clone();
        self.troubles = 0;
        let bavardes: Vec<&Cotee> = r
            .compagnies
            .iter()
            .filter(|c| c.caractere.is_some())
            .collect();
        if hasard() >= r.rumeur_chance || bavardes.is_empty() {
            return None;
        }
        Some(NouvelleBourse {
            le: self.cloche * r.cloche_s,
            planete: PLANETES_OUVERTES[rang(hasard(), PLANETES_OUVERTES.len())].to_string(),
            compagnie: bavardes[rang(hasard(), bavardes.len())].id.clone(),
            hausse: true,
            forte: false,
            sujet: RUMEUR.into(),
        })
    }

    /// D1854 : ce qu'un fait de la planète (une nouvelle de PNN : son genre et sa cible) fait à la Bourse : une compagnie au
    /// plus, tirée dans celles que ce fait peut toucher. Rend la nouvelle qui l'annonce ; parfois, rien ne bouge.
    pub fn reagir(
        &mut self,
        d: &Donnees,
        (planete, genre, cible): (&str, &str, Option<&str>),
        maintenant: i64,
        hasard: &mut impl FnMut() -> f64,
    ) -> Option<NouvelleBourse> {
        let r = &d.ligues.bourse;
        let famille = famille(d, genre, cible.unwrap_or(""))?;
        let depuis = |heures: f64| maintenant - (heures * 3600.0) as i64;
        let oubli = depuis(r.fait_repos_h.max(r.fait_compagnie_repos_h));
        self.faits.retain(|_, le| *le > oubli);
        let dernier = |k: &str| self.faits.get(&cle(planete, k)).copied();
        if !PLANETES_OUVERTES.contains(&planete)
            || dernier(famille).is_some_and(|le| le > depuis(r.fait_repos_h))
        {
            return None;
        }
        self.faits.insert(cle(planete, famille), maintenant);
        self.troubles += 1;
        let mut tirage = hasard();
        let suite = r
            .faits
            .iter()
            .find(|f| f.famille == famille)?
            .suites
            .iter()
            .find(|s| {
                tirage -= s.chance;
                tirage < 0.0
            })?;
        let touchee = cle(planete, &suite.compagnie);
        if self.faits.contains_key(&touchee)
            && self.faits[&touchee] > depuis(r.fait_compagnie_repos_h)
        {
            return None;
        }
        self.faits.insert(touchee, maintenant);
        let nouvelle = NouvelleBourse {
            le: self.cloche * r.cloche_s,
            planete: planete.to_string(),
            compagnie: suite.compagnie.clone(),
            hausse: suite.hausse,
            forte: false,
            sujet: famille.to_string(),
        };
        let taille = r.fait_min_pct + (r.fait_max_pct - r.fait_min_pct) * hasard();
        self.annoncer(d, &nouvelle, taille);
        Some(nouvelle)
    }

    /// Une nouvelle tombe, de `taille` % : une part passe tout de suite dans le cours, le reste suivra.
    pub fn annoncer(&mut self, d: &Donnees, n: &NouvelleBourse, taille: f64) {
        let r = &d.ligues.bourse;
        let vivacite = match r.compagnies.iter().find(|c| c.id == n.compagnie) {
            Some(c) => c.vivacite,
            None if locales::ville(&n.compagnie).is_some() => 1.0,
            None => return,
        };
        let x = vivacite * taille / 100.0 * if n.hausse { 1.0 } else { -1.0 };
        let t = self
            .titres
            .entry(cle(&n.planete, &n.compagnie))
            .or_default();
        t.nouvelle += x * r.nouvelle_choc;
        t.a_venir += x * (1.0 - r.nouvelle_choc);
    }

    /// Le poids d'un ordre (part de `poids_tx`, négatif pour une vente, le même quel que soit le niveau de la Bourse qui le
    /// passe : D1855) s'ajoute à celui des autres.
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
        let arrondi = |x: f64| (x * 1e5).round() / 1e5;
        let mut cotes = BTreeMap::new();
        for c in &d.ligues.bourse.compagnies {
            let commun = self.commune(d, c);
            for p in PLANETES_OUVERTES {
                let k = cle(p, &c.id);
                let t = self.titres.get(&k).copied().unwrap_or_default();
                // D1855 : le poids des ordres s'ajoute, il ne multiplie pas.
                cotes.insert(
                    k,
                    arrondi(libm::exp(commun + t.ecart + t.nouvelle) + part * t.poids),
                );
            }
        }
        for (planete, ville) in locales::villes(d) {
            if let Some(a) = self.locales.get(ville) {
                let id = locales::id(ville, a.numero);
                let k = cle(planete, &id);
                let poids = self.titres.get(&k).map_or(0.0, |t| t.poids);
                let cote = self.cote_locale(planete, &id, a.x);
                cotes.insert(k, arrondi(cote + part * poids));
            }
        }
        for p in PLANETES_OUVERTES {
            let x = self.monnaies.get(p).copied().unwrap_or(0.0);
            cotes.insert(cle(p, MONNAIE), arrondi(libm::exp(x)));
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
            finies: if bourse {
                self.finies.clone()
            } else {
                Finies::new()
            },
        }
    }
}

fn rang(tirage: f64, nombre: usize) -> usize {
    ((tirage * nombre as f64) as usize).min(nombre.saturating_sub(1))
}

/// D1852, D1854 : le genre d'un fait, pour la Bourse : la sorte de l'infrastructure de l'État qu'on vient de toucher, ou ce
/// qui est arrivé à la planète.
fn famille(d: &Donnees, genre: &str, cible: &str) -> Option<&'static str> {
    match (genre, crate::infrastructures::de_cible(cible)) {
        ("sabotage" | "missiles", Some(id)) => {
            if crate::barrages::numero(d, id).is_some() {
                return Some("barrage");
            }
            let sorte = d.capitale.mines.iter().find(|m| m.id == id)?.sorte();
            let connues = [
                "mine",
                "raffinerie",
                "usine_munitions",
                "arsenal",
                "habitation",
            ];
            connues.into_iter().find(|s| *s == sorte)
        }
        ("sabotage" | "missiles", None) => Some("attaque"),
        ("defense", _) => Some("defense"),
        ("bastion_tombe", _) => Some("bastion"),
        ("raid", _) => Some("raid"),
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
            nouvelles += m.sonner(d, &mut h).len();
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
        let avant = m.cotes(d);
        m.annoncer(d, &n, 7.0);
        let k = cle("aliare", "total");
        let choc = avant[&k] - m.cotes(d)[&k];
        let reste = -m.titres[&k].a_venir;
        assert!(choc > 0.005 && reste > choc, "{choc} puis {reste}");
        let ailleurs = cle("teide", "total");
        assert_eq!(m.cotes(d)[&ailleurs], avant[&ailleurs]);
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
            // Les dix grandes, la monnaie et trois petites compagnies par planète.
            PLANETES_OUVERTES.len() * (1 + d.ligues.bourse.compagnies.len() + 3)
        );
        // Une longue panne ne fait pas rejouer un mois de cloches.
        let mut m = m;
        assert_eq!(m.retard(1_000_000), RATTRAPAGE_MAX);
    }
    /// D1856 : les petites compagnies finissent toutes, rachetées ou en faillite, à peu près autant ; une autre les remplace, et
    /// qui en tient une au hasard n'y gagne rien de sûr.
    #[test]
    fn les_petites_compagnies_naissent_et_finissent() {
        let d = donnees();
        let mut h = hasard(8);
        let mut m = Marche::ouvrir(d, 1_000_000, &mut h);
        let (mut rachats, mut faillites, mut rendu) = (0, 0, 0.0);
        let jours = 700;
        for _ in 0..jours * 96 {
            for n in m.sonner(d, &mut h) {
                if n.sujet == "rachat" || n.sujet == "faillite" {
                    let fin = m.finies[&n.compagnie];
                    assert_eq!(fin.faillite, n.sujet == "faillite");
                    rachats += i32::from(!fin.faillite);
                    faillites += i32::from(fin.faillite);
                    rendu += fin.cote;
                    // Elle n'est plus cotée ; une autre l'est à sa place.
                    let cotes = m.cotes(d);
                    assert!(!cotes.contains_key(&cle(&n.planete, &n.compagnie)));
                    assert_eq!(cotes.len(), PLANETES_OUVERTES.len() * 14);
                }
            }
        }
        let toutes = rachats + faillites;
        let duree = f64::from(9 * jours) / f64::from(toutes);
        let moyenne = rendu / f64::from(toutes);
        println!("{rachats} rachats, {faillites} faillites, {duree:.0} jours, {moyenne:.2}");
        assert!((8.0..40.0).contains(&duree), "{duree}");
        assert!((0.9..1.12).contains(&moyenne), "{moyenne}");
        assert!(m.finies.len() <= locales::FINIES_MAX);
    }

    /// D1854 : chaque infrastructure attaquable de l'État peut toucher la Bourse, jamais à coup sûr, jamais deux fois de suite.
    #[test]
    fn attaquer_l_etat_touche_parfois_une_compagnie() {
        let d = donnees();
        let r = &d.ligues.bourse;
        for f in &r.faits {
            let chances: f64 = f.suites.iter().map(|s| s.chance).sum();
            assert!(chances <= 0.75, "{} : {chances}", f.famille);
            for s in &f.suites {
                assert!(s.chance <= 0.4, "{} : trop prévisible", f.famille);
                assert!(r.compagnies.iter().any(|c| c.id == s.compagnie));
            }
        }
        let mut h = hasard(11);
        let infras = crate::infrastructures::attaquables(d).map(|m| m.id.clone());
        for id in infras.chain([crate::barrages::id(1)]) {
            let cible = crate::infrastructures::cible(&id);
            let mut touchees = std::collections::BTreeSet::new();
            let mut muettes = 0;
            for _ in 0..200 {
                let mut m = Marche::default();
                let avant = m.cotes(d);
                let fait = ("teide", "sabotage", Some(cible.as_str()));
                match m.reagir(d, fait, 1_000_000, &mut h) {
                    Some(n) => {
                        let k = cle("teide", &n.compagnie);
                        let x = (m.cotes(d)[&k] - avant[&k]).abs();
                        assert!(x > 0.0 && x < 0.02, "{x}");
                        touchees.insert((n.compagnie, n.hausse));
                    }
                    None => muettes += 1,
                }
                assert_eq!(m.troubles, 1);
                // Le même genre de fait, aussitôt après : la Bourse n'écoute plus.
                assert_eq!(m.reagir(d, fait, 1_000_100, &mut h), None);
                assert_eq!(m.troubles, 1);
            }
            assert!(touchees.len() >= 3, "{id} : {touchees:?}");
            assert!((40..150).contains(&muettes), "{id} : {muettes}");
        }
    }

    /// D1854 : même si tout ce que l'État possède sur une planète est attaqué à chaque cloche pendant deux mois, aucune
    /// compagnie ne s'y éloigne longtemps de son prix.
    #[test]
    fn des_attaques_sans_fin_ne_faussent_pas_les_cours() {
        let d = donnees();
        let r = &d.ligues.bourse;
        let cibles: Vec<String> = crate::infrastructures::attaquables(d)
            .map(|m| crate::infrastructures::cible(&m.id))
            .chain([
                crate::infrastructures::cible(&crate::barrages::id(1)),
                "superviseur:3".into(),
            ])
            .collect();
        let mut h = hasard(21);
        let mut m = Marche::default();
        // Quatre fois deux mois, pour que le hasard des nouvelles ordinaires ne compte plus.
        let (mut sommes, cloches) = (BTreeMap::<String, f64>::new(), 4 * 96 * 60);
        for _ in 0..cloches {
            m.sonner(d, &mut h);
            let t = m.cloche * r.cloche_s;
            for cible in &cibles {
                m.reagir(d, ("teide", "sabotage", Some(cible)), t, &mut h);
            }
            for genre in ["defense", "bastion_tombe", "raid"] {
                m.reagir(d, ("teide", genre, None), t, &mut h);
            }
            for c in &r.compagnies {
                let x = m
                    .titres
                    .get(&cle("teide", &c.id))
                    .map_or(0.0, |t| t.nouvelle);
                *sommes.entry(c.id.clone()).or_default() += x / f64::from(cloches);
            }
        }
        println!("{sommes:.3?}");
        for (id, x) in sommes {
            assert!(x.abs() < 0.08, "{id} : {x}");
        }
    }

    /// D1853 : chaque caractère suit sa règle.
    #[test]
    fn chaque_caractere_suit_sa_regle() {
        let d = donnees();
        let r = &d.ligues.bourse;
        for c in &r.compagnies {
            let regarde = matches!(c.caractere, Some(Caractere::Suiveuse | Caractere::Rivale));
            assert_eq!(regarde, c.regarde.is_some(), "{}", c.id);
            let vue = |x: &String| r.compagnies.iter().any(|c| c.id == *x);
            assert!(c.regarde.iter().all(vue));
        }
        let force = |m: &Marche, id: &str| {
            let toutes = m.caracteres(d);
            toutes.iter().find(|(c, _)| c == id).unwrap().1
        };
        // Sans argent placé, celles qui regardent les Traders ne bougent pas.
        let mut m = Marche::default();
        for id in ["defense_steel", "latter_electronics", "coyotech"] {
            assert_eq!(force(&m, id), 0.0, "{id}");
        }
        assert_eq!(force(&m, "cashcaillou"), -0.5);
        m.troubles = 2;
        assert_eq!(force(&m, "cashcaillou"), 1.0);
        // Les Traders se ruent sur Defense Steel : elle baisse ; Latter en a trop peu, CoyoTech la bat.
        m.tenus = [("defense_steel", 9_000.0), ("coyotech", 500.0)]
            .map(|(c, x)| (c.to_string(), x))
            .into();
        assert_eq!(force(&m, "defense_steel"), -1.0);
        assert_eq!(force(&m, "latter_electronics"), -0.7);
        assert_eq!(force(&m, "coyotech"), 1.0);
        m.tenus_avant = m.tenus.clone();
        m.tenus.insert("defense_steel".into(), 1_000.0);
        m.tenus.insert("latter_electronics".into(), 150.0);
        assert_eq!(force(&m, "defense_steel"), 1.0);
        assert_eq!(force(&m, "latter_electronics"), 1.0);
        // Defense Steel monte : AstroCasse suivra. Toutes montent : Sellr aussi.
        m.seance = r.compagnies.iter().map(|c| (c.id.clone(), 0.0)).collect();
        assert_eq!(force(&m, "astrocasse"), -1.0);
        assert_eq!(force(&m, "sellr"), -0.5);
        m.seance.values_mut().for_each(|x| *x = -0.1);
        assert_eq!(force(&m, "astrocasse"), 1.0);
        assert_eq!(force(&m, "sellr"), 1.0);
    }

    /// D1853 : une règle qui joue des semaines dans le même sens ne pousse jamais sa compagnie au-delà de son plafond.
    #[test]
    fn un_caractere_ne_s_emballe_pas() {
        let d = donnees();
        let r = &d.ligues.bourse;
        let mut h = hasard(3);
        let mut m = Marche::ouvrir(d, 1_000_000, &mut h);
        // Tout l'argent chez CoyoTech, et des attaques sans arrêt.
        m.tenus = [("coyotech".to_string(), 50_000.0)].into();
        let mut plus_haut: f64 = 0.0;
        for _ in 0..96 * 30 {
            m.troubles = 1;
            m.sonner(d, &mut h);
            for c in &r.compagnies {
                let x = m.humeurs.get(&c.id).map_or(0.0, |e| e.fait.abs());
                assert!(
                    x <= c.vivacite * r.caractere_max_pct / 100.0,
                    "{} : {x}",
                    c.id
                );
                plus_haut = plus_haut.max(x);
            }
        }
        assert!(plus_haut > 0.04, "{plus_haut}");
    }

    /// D1853 : LePlein est au plus haut le vendredi soir, et ses voisines n'ont pas de semaine.
    #[test]
    fn une_courbe_revient_chaque_semaine() {
        let d = donnees();
        let s = d.ligues.bourse.cloche_s;
        // Le vendredi 25 décembre 2026, 17 h UTC.
        let vendredi = 1_798_218_000 / s;
        let cote = |cloche: i64, c: &str| {
            let m = Marche {
                cloche,
                ..Marche::default()
            };
            m.cotes(d)[&cle("celean", c)]
        };
        let jour = 86_400 / s;
        let haut = cote(vendredi, "total");
        assert!((haut - 1.0305).abs() < 0.001, "{haut}");
        assert!((1..7).all(|j| cote(vendredi + j * jour, "total") < haut));
        assert_eq!(cote(vendredi + 7 * jour, "total"), haut);
        assert_eq!(cote(vendredi, "agency"), 1.0);
    }
}
