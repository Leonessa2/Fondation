//! D1628 (Preda, 22/12/2026) : le plan de montage du Constructeur. Le joueur donne chaque étape d'un objet à un bras.
//! Une étape attend celles dont elle dépend et la zone où elle travaille ; changer d'outil prend du temps. Sans plan,
//! le montage d'usine : un seul bras, sans rien à faire. Le plan sauvegardé sert à chaque exemplaire.

use std::collections::BTreeMap;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::{Donnees, Ingredient};
use crate::etat::EtatBase;
use crate::types::IdBatiment;

/// `donnees/montages.toml`.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct CatalogueMontages {
    pub regles: ReglesMontage,
    #[serde(rename = "gabarit")]
    pub gabarits: Vec<GabaritMontage>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesMontage {
    /// Changer d'outil, en part d'une étape moyenne de l'objet.
    pub outil: f64,
    /// Une étape dure `poids` × (1 + ses composants) ^ exposant.
    pub exposant: f64,
    /// Au-delà, ses composants ne la rallongent plus (le composite se compte par dizaines).
    pub pieces_max: f64,
    /// Bras au niveau 0, et un de plus à chacun de ces niveaux du Constructeur.
    pub bras: u32,
    pub bras_aux_niveaux: Vec<u32>,
    /// Les étoiles : le temps gagné sur l'usine, en part de ce que gagne le meilleur plan connu.
    pub etoiles: [f64; 3],
}

/// Les étapes d'une famille d'objets.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct GabaritMontage {
    pub id: String,
    /// Les objets de la famille ; « * » : n'importe quelle suite.
    pub objets: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub exposant: Option<f64>,
    pub etapes: Vec<EtapeGabarit>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum OutilMontage {
    Soudure,
    Vissage,
    Levage,
    Cablage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum ZoneMontage {
    Bas,
    Milieu,
    Haut,
    Toit,
    Avant,
    Arriere,
    Gauche,
    Droite,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct EtapeGabarit {
    pub id: String,
    pub nom: String,
    pub outil: OutilMontage,
    pub zone: ZoneMontage,
    /// Ce qui doit être fini avant.
    pub apres: Vec<String>,
    pub poids: f64,
    /// Les composants que cette étape pose.
    #[serde(default)]
    pub pour: Vec<String>,
}

/// Une étape du montage d'un objet donné.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EtapeMontage {
    pub id: String,
    pub nom: String,
    pub outil: OutilMontage,
    pub zone: ZoneMontage,
    pub apres: Vec<String>,
    /// Sa part du montage d'usine (0 à 1).
    pub temps: f64,
    pub composants: Vec<Ingredient>,
}

/// Ce que le joueur sauvegarde : les étapes de chaque bras, dans l'ordre.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct PlanMontage {
    pub bras: Vec<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "sorte", rename_all = "snake_case")]
pub enum TempsBras {
    Etape {
        id: String,
        debut: f64,
        fin: f64,
    },
    Outil {
        outil: OutilMontage,
        debut: f64,
        fin: f64,
    },
    /// Il attend la fin d'une étape (`etape`), ou qu'un autre bras quitte la zone.
    Attente {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        etape: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        zone: Option<ZoneMontage>,
        debut: f64,
        fin: f64,
    },
}

/// Un plan déroulé dans le temps ; les durées sont en part du montage d'usine.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Deroule {
    pub etapes: Vec<EtapeMontage>,
    /// Le temps d'un changement d'outil.
    pub changement: f64,
    pub bras: Vec<Vec<TempsBras>>,
    /// Ce que chaque bras ne pourra jamais faire : il manque une étape, ou deux bras s'attendent.
    pub bloques: Vec<Vec<String>>,
    pub total: f64,
    pub complet: bool,
    /// Le meilleur temps que l'on sait atteindre avec ces bras.
    pub meilleur: f64,
    /// De 0 à 3 (0 : pas mieux que l'usine).
    pub etoiles: u32,
}

fn couvre(motif: &str, objet: &str) -> bool {
    match motif.split_once('*') {
        None => motif == objet,
        Some((debut, fin)) => {
            objet.len() >= debut.len() + fin.len()
                && objet.starts_with(debut)
                && objet.ends_with(fin)
        }
    }
}

/// La famille d'un objet : la première qui le nomme.
pub fn gabarit<'a>(d: &'a Donnees, objet: &str) -> Option<&'a GabaritMontage> {
    d.montages
        .gabarits
        .iter()
        .find(|g| g.objets.iter().any(|m| couvre(m, objet)))
}

/// Les étapes d'un objet du Constructeur : celles de sa famille, qui durent plus ou moins selon ce qu'elles posent.
pub fn etapes(d: &Donnees, recette: &str) -> Vec<EtapeMontage> {
    let recettes = &d.production.constructeur.recettes;
    let Some((r, g)) = recettes
        .iter()
        .find(|r| r.id == recette)
        .and_then(|r| Some((r, gabarit(d, &r.sortie)?)))
    else {
        return Vec::new();
    };
    let mut composants = vec![Vec::<Ingredient>::new(); g.etapes.len()];
    for e in &r.entrees {
        let qui: Vec<usize> = (0..g.etapes.len())
            .filter(|&i| g.etapes[i].pour.contains(&e.objet))
            .collect();
        // Personne ne le réclame : il se pose à la première étape.
        let qui = if qui.is_empty() { vec![0] } else { qui };
        let n = qui.len() as f64;
        let part = (e.quantite / n).floor();
        for (rang, i) in qui.iter().enumerate() {
            let q = part + (e.quantite - part * n - rang as f64).clamp(0.0, 1.0);
            if q > 1e-9 {
                composants[*i].push(Ingredient {
                    objet: e.objet.clone(),
                    quantite: q,
                });
            }
        }
    }
    let exposant = g.exposant.unwrap_or(d.montages.regles.exposant);
    let durees: Vec<f64> = g
        .etapes
        .iter()
        .zip(&composants)
        .map(|(e, c)| {
            let pieces: f64 = c.iter().map(|i| i.quantite).sum();
            e.poids * (1.0 + pieces.min(d.montages.regles.pieces_max)).powf(exposant)
        })
        .collect();
    let total: f64 = durees.iter().sum();
    g.etapes
        .iter()
        .zip(composants)
        .zip(durees)
        .map(|((e, composants), t)| EtapeMontage {
            id: e.id.clone(),
            nom: e.nom.clone(),
            outil: e.outil,
            zone: e.zone,
            apres: e.apres.clone(),
            temps: t / total,
            composants,
        })
        .collect()
}

/// Combien de bras a le Constructeur à ce niveau.
pub fn bras(d: &Donnees, niveau: u32) -> usize {
    let r = &d.montages.regles;
    r.bras as usize + r.bras_aux_niveaux.iter().filter(|n| niveau >= **n).count()
}

fn changement(d: &Donnees, etapes: &[EtapeMontage]) -> f64 {
    d.montages.regles.outil / etapes.len().max(1) as f64
}

/// Les étapes d'un objet, préparées pour le calcul : tout y est un rang.
struct Piste {
    temps: Vec<f64>,
    outil: Vec<OutilMontage>,
    zone: Vec<usize>,
    apres: Vec<Vec<usize>>,
    change: f64,
}

/// Une étape posée : le bras, l'étape, le début de l'attente, du travail, et ce qu'il attendait.
struct Pose {
    bras: usize,
    etape: usize,
    libre: f64,
    change: f64,
    debut: f64,
    attend: Option<usize>,
}

/// Combien de plans de départ essaie la recherche du meilleur montage.
const DEPARTS: usize = 48;

impl Piste {
    fn de(etapes: &[EtapeMontage], change: f64) -> Self {
        let rang = |id: &String| etapes.iter().position(|e| &e.id == id);
        Self {
            temps: etapes.iter().map(|e| e.temps).collect(),
            outil: etapes.iter().map(|e| e.outil).collect(),
            zone: etapes.iter().map(|e| e.zone as usize).collect(),
            apres: etapes
                .iter()
                .map(|e| e.apres.iter().filter_map(rang).collect())
                .collect(),
            change,
        }
    }

    /// Chaque bras suit sa liste. À chaque tour, l'étape qui peut commencer le plus tôt ; à égalité, le premier bras.
    fn derouler(&self, bras: &[Vec<usize>], mut poser: impl FnMut(Pose)) -> (f64, usize) {
        let n = self.temps.len();
        let mut fin = vec![f64::INFINITY; n];
        let mut zones = [0.0f64; 8];
        let mut libre = vec![0.0f64; bras.len()];
        let mut outil: Vec<Option<OutilMontage>> = vec![None; bras.len()];
        let mut rang = vec![0usize; bras.len()];
        let (mut total, mut faites) = (0.0f64, 0);
        loop {
            let mut mieux: Option<(f64, usize, usize, f64)> = None;
            for (b, liste) in bras.iter().enumerate() {
                let Some(&e) = liste.get(rang[b]) else {
                    continue;
                };
                let avant = self.apres[e].iter().map(|&a| fin[a]).fold(0.0, f64::max);
                if avant.is_infinite() {
                    continue;
                }
                let change = match outil[b] {
                    Some(o) if o != self.outil[e] => self.change,
                    _ => 0.0,
                };
                let debut = (libre[b] + change).max(avant).max(zones[self.zone[e]]);
                if mieux.is_none_or(|m| debut < m.0 - 1e-12) {
                    mieux = Some((debut, b, e, change));
                }
            }
            let Some((debut, b, e, change)) = mieux else {
                return (total, faites);
            };
            let avant = self.apres[e].iter().map(|&a| fin[a]).fold(0.0, f64::max);
            poser(Pose {
                bras: b,
                etape: e,
                libre: libre[b],
                change,
                debut,
                attend: (zones[self.zone[e]] <= avant)
                    .then(|| self.apres[e].iter().copied().find(|&a| fin[a] >= avant))
                    .flatten(),
            });
            let bout = debut + self.temps[e];
            fin[e] = bout;
            zones[self.zone[e]] = bout;
            libre[b] = bout;
            outil[b] = Some(self.outil[e]);
            rang[b] += 1;
            total = total.max(bout);
            faites += 1;
        }
    }

    fn duree(&self, bras: &[Vec<usize>]) -> f64 {
        let (total, faites) = self.derouler(bras, |_| {});
        if faites == self.temps.len() {
            total
        } else {
            f64::INFINITY
        }
    }

    /// Le meilleur plan trouvé : on part de plans posés au plus tôt, puis d'autres posés au hasard des bras (D1636 : le
    /// plus tôt mène parfois tous les départs dans le même creux), et on déplace une étape tant que ça aide. D1652 : quand
    /// plus rien ne se déplace, on en échange deux ; sans cela, un plan sur six avait mieux que « le meilleur ».
    fn chercher(&self, nb: usize) -> (f64, Vec<Vec<usize>>) {
        let n = self.temps.len();
        let mut graine = 0x9e37_79b9_u32;
        let mut hasard = move |max: usize| {
            graine ^= graine << 13;
            graine ^= graine >> 17;
            graine ^= graine << 5;
            graine as usize % max.max(1)
        };
        let mut mieux = (f64::INFINITY, Vec::new());
        for essai in 0..DEPARTS {
            let mut plan = vec![Vec::new(); nb];
            let mut reste: Vec<usize> = (0..n).collect();
            while !reste.is_empty() {
                let mut pretes: Vec<usize> = (0..reste.len())
                    .filter(|&i| !self.apres[reste[i]].iter().any(|a| reste.contains(a)))
                    .collect();
                if pretes.is_empty() {
                    return mieux;
                }
                let i = if essai == 0 {
                    pretes.remove(0)
                } else {
                    pretes[hasard(pretes.len())]
                };
                let e = reste.remove(i);
                if essai >= DEPARTS / 2 {
                    plan[hasard(nb)].push(e);
                    continue;
                }
                let mut choix = (f64::INFINITY, 0);
                for b in 0..nb {
                    plan[b].push(e);
                    let (_, mut bout) = (0, 0.0);
                    self.derouler(&plan, |p| {
                        if p.etape == e {
                            bout = p.debut + self.temps[e];
                        }
                    });
                    plan[b].pop();
                    if bout < choix.0 - 1e-12 {
                        choix = (bout, b);
                    }
                }
                plan[choix.1].push(e);
            }
            let mut temps = self.duree(&plan);
            loop {
                let mut gagne = false;
                'tour: for b in 0..nb {
                    for i in 0..plan[b].len() {
                        let e = plan[b].remove(i);
                        for vers in 0..nb {
                            for j in 0..=plan[vers].len() {
                                if vers == b && j == i {
                                    continue;
                                }
                                plan[vers].insert(j, e);
                                let t = self.duree(&plan);
                                if t < temps - 1e-9 {
                                    temps = t;
                                    gagne = true;
                                    break 'tour;
                                }
                                plan[vers].remove(j);
                            }
                        }
                        plan[b].insert(i, e);
                    }
                }
                if !gagne && !self.echanger(&mut plan, &mut temps) {
                    break;
                }
            }
            if temps < mieux.0 - 1e-9 {
                mieux = (temps, plan);
            }
        }
        mieux
    }

    /// Échange deux étapes du plan si cela raccourcit le montage ; vrai au premier échange utile.
    fn echanger(&self, plan: &mut [Vec<usize>], temps: &mut f64) -> bool {
        let places: Vec<(usize, usize)> = plan
            .iter()
            .enumerate()
            .flat_map(|(b, l)| (0..l.len()).map(move |i| (b, i)))
            .collect();
        for (x, &(a, i)) in places.iter().enumerate() {
            for &(b, j) in &places[x + 1..] {
                let (p, q) = (plan[a][i], plan[b][j]);
                (plan[a][i], plan[b][j]) = (q, p);
                let t = self.duree(plan);
                if t < *temps - 1e-9 {
                    *temps = t;
                    return true;
                }
                (plan[a][i], plan[b][j]) = (p, q);
            }
        }
        false
    }
}

/// Le plan en rangs d'étapes ; `None` : une étape inconnue ou placée deux fois.
fn rangs(etapes: &[EtapeMontage], plan: &PlanMontage) -> Option<Vec<Vec<usize>>> {
    let mut vues = vec![false; etapes.len()];
    plan.bras
        .iter()
        .map(|liste| {
            liste
                .iter()
                .map(|id| {
                    let i = etapes.iter().position(|e| &e.id == id)?;
                    (!std::mem::replace(&mut vues[i], true)).then_some(i)
                })
                .collect()
        })
        .collect()
}

/// Le meilleur plan que le moteur sait trouver avec ce nombre de bras, et son temps.
pub fn meilleur(d: &Donnees, recette: &str, bras: usize) -> (f64, PlanMontage) {
    let etapes = etapes(d, recette);
    if etapes.is_empty() {
        return (1.0, PlanMontage::default());
    }
    let (temps, plan) = Piste::de(&etapes, changement(d, &etapes)).chercher(bras.max(1));
    let bras = plan
        .iter()
        .map(|l| l.iter().map(|&i| etapes[i].id.clone()).collect())
        .collect();
    (temps, PlanMontage { bras })
}

/// Le plan déroulé, pour l'écran. Un plan incomplet se déroule jusqu'où il peut.
pub fn derouler(d: &Donnees, recette: &str, plan: &PlanMontage) -> Option<Deroule> {
    let etapes = etapes(d, recette);
    let bras = rangs(&etapes, plan)?;
    if etapes.is_empty() {
        return None;
    }
    let piste = Piste::de(&etapes, changement(d, &etapes));
    let mut temps: Vec<Vec<TempsBras>> = vec![Vec::new(); bras.len()];
    let (total, faites) = piste.derouler(&bras, |p| {
        let e = &etapes[p.etape];
        let ici = &mut temps[p.bras];
        let pret = p.libre + p.change;
        if p.change > 0.0 {
            ici.push(TempsBras::Outil {
                outil: e.outil,
                debut: p.libre,
                fin: pret,
            });
        }
        if p.debut > pret + 1e-9 {
            ici.push(TempsBras::Attente {
                etape: p.attend.map(|a| etapes[a].id.clone()),
                zone: p.attend.is_none().then_some(e.zone),
                debut: pret,
                fin: p.debut,
            });
        }
        ici.push(TempsBras::Etape {
            id: e.id.clone(),
            debut: p.debut,
            fin: p.debut + e.temps,
        });
    });
    let bloques = bras
        .iter()
        .zip(&temps)
        .map(|(liste, fait)| {
            let n = fait
                .iter()
                .filter(|t| matches!(t, TempsBras::Etape { .. }))
                .count();
            liste[n..].iter().map(|&i| etapes[i].id.clone()).collect()
        })
        .collect();
    let complet = faites == etapes.len();
    let mieux = record(&piste, recette, bras.len().max(1));
    let etoiles = if complet { etoiles(d, total, mieux) } else { 0 };
    Some(Deroule {
        changement: piste.change,
        etapes,
        bras: temps,
        bloques,
        total,
        complet,
        meilleur: mieux,
        etoiles,
    })
}

/// Le temps du meilleur plan connu, cherché une fois par objet et par nombre de bras.
fn record(piste: &Piste, recette: &str, bras: usize) -> f64 {
    static CONNUS: Mutex<BTreeMap<(String, usize), f64>> = Mutex::new(BTreeMap::new());
    let cle = (recette.to_string(), bras);
    if let Some(t) = CONNUS.lock().ok().and_then(|c| c.get(&cle).copied()) {
        return t;
    }
    let t = piste.chercher(bras).0;
    if let Ok(mut c) = CONNUS.lock() {
        c.insert(cle, t);
    }
    t
}

fn etoiles(d: &Donnees, total: f64, mieux: f64) -> u32 {
    let gagne = (1.0 - total) / (1.0 - mieux).max(1e-9);
    if total >= 1.0 - 1e-9 {
        return 0;
    }
    let paliers = &d.montages.regles.etoiles;
    paliers.iter().filter(|p| gagne >= **p - 1e-6).count() as u32
}

/// Le temps de montage de cette recette avec le plan de la base, en part du montage d'usine. Jamais pire que l'usine.
pub fn part(d: &Donnees, etat: &EtatBase, recette: &str) -> f64 {
    let Some(plan) = etat.plans_montage.get(recette) else {
        return 1.0;
    };
    let etapes = etapes(d, recette);
    let Some(bras) = rangs(&etapes, plan) else {
        return 1.0;
    };
    Piste::de(&etapes, changement(d, &etapes))
        .duree(&bras)
        .min(1.0)
}

/// Sauvegarder le plan d'un objet : toutes ses étapes, sur les bras que le Constructeur possède.
pub fn sauvegarder(
    d: &Donnees,
    etat: &mut EtatBase,
    recette: &str,
    plan: &PlanMontage,
) -> Result<(), Refus> {
    let ici = IdBatiment::Constructeur;
    if !etat.installe(ici) || plan.bras.len() > bras(d, etat.niveau(ici)) {
        return Err(Refus::DemandeInvalide);
    }
    let etapes = etapes(d, recette);
    if etapes.is_empty() {
        return Err(Refus::RecetteInconnue);
    }
    let rangs = rangs(&etapes, plan).ok_or(Refus::DemandeInvalide)?;
    let temps = Piste::de(&etapes, changement(d, &etapes)).duree(&rangs);
    if temps.is_infinite() {
        return Err(Refus::MontageIncomplet);
    }
    etat.plans_montage.insert(recette.to_string(), plan.clone());
    Ok(())
}

/// Ce que l'écran propose d'abord : le plan de cet objet, sinon le meilleur de la même famille, sinon des bras vides.
pub fn proposer(d: &Donnees, etat: &EtatBase, recette: &str) -> PlanMontage {
    let sortie = |id: &str| {
        let r = d
            .production
            .constructeur
            .recettes
            .iter()
            .find(|r| r.id == id)?;
        gabarit(d, &r.sortie)
    };
    let mut plan = etat.plans_montage.get(recette).cloned().or_else(|| {
        let famille = &sortie(recette)?.id;
        etat.plans_montage
            .iter()
            .filter(|(id, _)| sortie(id).is_some_and(|g| &g.id == famille))
            .max_by(|a, b| {
                let gain = |id: &str| -part(d, etat, id);
                gain(a.0).total_cmp(&gain(b.0))
            })
            .map(|(_, p)| p.clone())
    });
    let nb = bras(d, etat.niveau(IdBatiment::Constructeur));
    let mut plan = plan.take().unwrap_or_default();
    if plan.bras.len() < nb {
        plan.bras.resize(nb, Vec::new());
    }
    plan
}

/// Les plans de la base, et le temps de chacun (part du montage d'usine) avec ses étoiles : pour la liste du Constructeur.
pub fn resume(d: &Donnees, etat: &EtatBase) -> BTreeMap<String, (f64, u32)> {
    etat.plans_montage
        .iter()
        .filter_map(|(id, plan)| {
            let x = derouler(d, id, plan)?;
            x.complet
                .then(|| (id.clone(), (x.total.min(1.0), x.etoiles)))
        })
        .collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::actions::{jouer, Action};
    use crate::ateliers::tests::worker;
    use crate::donnees::donnees;
    use std::collections::BTreeSet;

    /// Le joueur qui clique les étapes dans l'ordre de la liste : chacune va au bras qui la finit le plus tôt.
    pub(crate) fn evident(d: &Donnees, recette: &str, nb: usize) -> f64 {
        let e = etapes(d, recette);
        let p = Piste::de(&e, changement(d, &e));
        let mut plan = vec![Vec::new(); nb];
        for i in 0..e.len() {
            let mut choix = (f64::INFINITY, 0);
            for b in 0..nb {
                plan[b].push(i);
                let mut bout = f64::INFINITY;
                p.derouler(&plan, |q| {
                    if q.etape == i {
                        bout = q.debut + p.temps[i];
                    }
                });
                plan[b].pop();
                if bout < choix.0 - 1e-12 {
                    choix = (bout, b);
                }
            }
            plan[choix.1].push(i);
        }
        p.duree(&plan)
    }

    /// Tout objet du Constructeur a ses étapes, sans cul-de-sac, et chaque composant est posé une fois.
    #[test]
    fn chaque_objet_a_son_montage() {
        let d = donnees();
        for g in &d.montages.gabarits {
            let ids: BTreeSet<&String> = g.etapes.iter().map(|e| &e.id).collect();
            assert_eq!(ids.len(), g.etapes.len(), "{} : étape en double", g.id);
            for (i, e) in g.etapes.iter().enumerate() {
                for a in &e.apres {
                    let avant = g.etapes[..i].iter().any(|x| &x.id == a);
                    assert!(avant, "{} : {} attend {a}, écrite après", g.id, e.id);
                }
                for o in &e.pour {
                    assert!(d.objet(o).is_some(), "{} : {o} inconnu", g.id);
                }
            }
        }
        let mut servis = BTreeSet::new();
        for r in &d.production.constructeur.recettes {
            let g = gabarit(d, &r.sortie).unwrap_or_else(|| panic!("{} : sans montage", r.id));
            servis.insert(&g.id);
            let e = etapes(d, &r.id);
            assert!((e.iter().map(|e| e.temps).sum::<f64>() - 1.0).abs() < 1e-9);
            for i in &r.entrees {
                let pose: f64 = e
                    .iter()
                    .flat_map(|e| &e.composants)
                    .filter(|c| c.objet == i.objet)
                    .map(|c| c.quantite)
                    .sum();
                assert!(
                    (pose - i.quantite).abs() < 1e-9,
                    "{} : {} {pose}",
                    r.id,
                    i.objet
                );
            }
        }
        assert_eq!(servis.len(), d.montages.gabarits.len(), "{servis:?}");
    }

    /// Un vrai casse-tête partout : cliquer dans l'ordre gagne déjà, réfléchir gagne plus.
    #[test]
    fn reflechir_paie_sur_chaque_objet() {
        let d = donnees();
        let (mut paresse, mut mieux) = (0.0, 0.0);
        let recettes = &d.production.constructeur.recettes;
        for r in recettes {
            for nb in [2, 3] {
                let facile = evident(d, &r.id, nb);
                let (bon, plan) = meilleur(d, &r.id, nb);
                assert!(
                    facile < 1.0,
                    "{} : {facile:.2} en cliquant dans l'ordre",
                    r.id
                );
                assert!(bon < 0.85, "{} : {bon:.2} au mieux", r.id);
                assert!(bon <= facile + 1e-9, "{} : {bon} contre {facile}", r.id);
                let x = derouler(d, &r.id, &plan).unwrap();
                assert!(x.complet && (x.total - bon).abs() < 1e-9 && x.etoiles == 3);
                if nb == 2 {
                    paresse += facile;
                    mieux += bon;
                }
            }
        }
        let n = recettes.len() as f64;
        assert!(paresse / n - mieux / n > 0.05, "{paresse} {mieux}");
    }

    /// Le « meilleur plan connu » règle les étoiles : aucun plan tiré au hasard ne doit le battre.
    #[test]
    fn rien_ne_bat_le_meilleur_plan() {
        let d = donnees();
        let (mut vus, mut graine, mut battus) = (BTreeSet::new(), 7_u32, Vec::new());
        for r in &d.production.constructeur.recettes {
            if !vus.insert(&gabarit(d, &r.sortie).unwrap().id) {
                continue;
            }
            let e = etapes(d, &r.id);
            let p = Piste::de(&e, changement(d, &e));
            for nb in 1..=4 {
                let bon = meilleur(d, &r.id, nb).0;
                let mut mieux = f64::INFINITY;
                for _ in 0..3000 {
                    let mut plan = vec![Vec::new(); nb];
                    let mut reste: Vec<usize> = (0..e.len()).collect();
                    while !reste.is_empty() {
                        let mut tirer = |max: usize| {
                            graine = graine.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                            (graine >> 16) as usize % max
                        };
                        let k = tirer(reste.len());
                        if !p.apres[reste[k]].iter().any(|a| reste.contains(a)) {
                            plan[tirer(nb)].push(reste.remove(k));
                        }
                    }
                    mieux = mieux.min(p.duree(&plan));
                }
                if mieux < bon - 0.002 {
                    battus.push(format!("{} à {nb} bras : {mieux:.3} bat {bon:.3}", r.id));
                }
            }
        }
        assert!(battus.is_empty(), "{battus:#?}");
    }

    /// Un relevé à lire, objet par objet.
    #[test]
    #[ignore = "un relevé à lire, pas une vérification"]
    fn releve() {
        let d = donnees();
        for r in &d.production.constructeur.recettes {
            let [a, b] = [2, 3].map(|n| (evident(d, &r.id, n), meilleur(d, &r.id, n).0));
            println!(
                "{:24} {:10} {:2} étapes | 2 bras {:.2} {:.2} | 3 bras {:.2} {:.2}",
                r.id,
                gabarit(d, &r.sortie).unwrap().id,
                etapes(d, &r.id).len(),
                a.0,
                a.1,
                b.0,
                b.1
            );
        }
    }

    fn atelier() -> EtatBase {
        worker(&[
            ("poutre", 6.0),
            ("plaque", 4.0),
            ("composite", 36.0),
            ("faisceau", 4.0),
            ("fixation", 8.0),
        ])
    }

    fn sauver(etat: &mut EtatBase, plan: &PlanMontage) -> Result<(), Refus> {
        let a = Action::SauvegarderMontage {
            recette: "buggy".into(),
            plan: plan.clone(),
        };
        let quand = etat.calcule_le;
        jouer(etat, &a, quand).map(|_| ())
    }

    /// Le plan sauvegardé raccourcit le montage ; incomplet, en double ou avec un bras de trop, il est refusé.
    #[test]
    fn un_plan_sauvegarde_fait_aller_plus_vite() {
        let d = donnees();
        let mut etat = atelier();
        let ici = IdBatiment::Constructeur;
        etat.batiments.get_mut(&ici).unwrap().niveau = 0;
        etat.constructeur.recette = Some("buggy".into());
        let cadence = |e: &EtatBase| crate::bilan::calculer(e).machines[&ici].capacite_h;
        let usine = cadence(&etat);
        let (temps, plan) = meilleur(d, "buggy", bras(d, 0));

        let mut trou = plan.clone();
        let retiree = trou.bras[0].pop().unwrap();
        assert_eq!(sauver(&mut etat, &trou), Err(Refus::MontageIncomplet));
        trou.bras[0].extend([retiree.clone(), retiree]);
        assert_eq!(sauver(&mut etat, &trou), Err(Refus::DemandeInvalide));
        let mut trop = plan.clone();
        trop.bras.push(Vec::new());
        assert_eq!(sauver(&mut etat, &trop), Err(Refus::DemandeInvalide));
        assert!((cadence(&etat) - usine).abs() < 1e-9);

        sauver(&mut etat, &plan).unwrap();
        assert!((cadence(&etat) * temps - usine).abs() < 1e-9);
        // Un autre objet garde le montage d'usine.
        assert_eq!(part(d, &etat, "eclaireur"), 1.0);
        // Et le plan passe par le stockage de la partie.
        let copie: EtatBase = serde_json::from_str(&serde_json::to_string(&etat).unwrap()).unwrap();
        assert_eq!(copie.plans_montage, etat.plans_montage);
    }

    /// Un plan absurde (tout sur un bras, en changeant d'outil sans cesse) n'est jamais pire que l'usine.
    #[test]
    fn jamais_pire_que_l_usine() {
        let d = donnees();
        let mut etat = atelier();
        let e = etapes(d, "buggy");
        let plan = PlanMontage {
            bras: vec![e.iter().map(|e| e.id.clone()).collect()],
        };
        assert!(derouler(d, "buggy", &plan).unwrap().total > 1.0);
        sauver(&mut etat, &plan).unwrap();
        assert_eq!(part(d, &etat, "buggy"), 1.0);
        assert_eq!(resume(d, &etat)["buggy"], (1.0, 0));
    }

    /// Une famille, un seul effort : le plan d'un robot se propose pour les autres, et s'y sauvegarde tel quel.
    #[test]
    fn le_plan_d_un_objet_se_propose_a_sa_famille() {
        let d = donnees();
        let mut etat = atelier();
        etat.batiments
            .get_mut(&IdBatiment::Constructeur)
            .unwrap()
            .niveau = 0;
        assert_eq!(
            proposer(d, &etat, "robot_ouvrier").bras,
            [vec![], vec![]] as [Vec<String>; 2]
        );
        let (_, plan) = meilleur(d, "robx_1", 2);
        sauvegarder(d, &mut etat, "robx_1", &plan).unwrap();
        assert_eq!(proposer(d, &etat, "robot_ouvrier"), plan);
        assert!(proposer(d, &etat, "buggy").bras.iter().all(Vec::is_empty));
        // Au niveau 10, un bras de plus, encore vide.
        etat.batiments
            .get_mut(&IdBatiment::Constructeur)
            .unwrap()
            .niveau = 10;
        let large = proposer(d, &etat, "robot_ouvrier");
        assert_eq!((large.bras.len(), large.bras[2].len()), (3, 0));
        sauvegarder(d, &mut etat, "robot_ouvrier", &large).unwrap();
        assert!(part(d, &etat, "robot_ouvrier") < 0.8);
    }

    /// Deux bras qui s'attendent : rien n'avance, et l'écran sait quoi.
    #[test]
    fn deux_bras_qui_s_attendent_sont_bloques() {
        let d = donnees();
        let bras = [["chassis", "verriere", "faisceaux"], ["caisse", "", ""]].map(|l| {
            l.iter()
                .filter(|x| !x.is_empty())
                .map(|x| x.to_string())
                .collect()
        });
        let x = derouler(d, "buggy", &PlanMontage { bras: bras.into() }).unwrap();
        assert!(!x.complet);
        assert_eq!(x.bloques[0], ["verriere", "faisceaux"]);
        assert_eq!(x.bloques[1], ["caisse"]);
    }
}
