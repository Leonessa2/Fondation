//! Les rations des garnisons de l'État (D1460 ; Preda, 16/12, Q-K196 : « les fruits et légumes servent à produire les
//! rations pour ravitailler les bastions et infrastructures qui ont des unités ; la Capitale passe souvent des commandes
//! publiques de rations »).
//!
//! - Un bastion, une Métropole et la Capitale ont des escouades : chacune mange `par_jour` ration par jour. On compte en
//!   rations simples : un plat de la Cuisine en vaut autant de fois qu'il fait marcher plus loin.
//! - Nourrie, une garnison guérit plus vite (`soin_pct_h` en plus) et tire plus fort (`force_pct`). Sans rations, elle
//!   reste comme avant : rien ne se perd.
//! - Un colon livre lui-même, avec une flotte arrêtée devant (payé `prime_pct` % du prix de la ration par le Trésor), ou
//!   remplit la commande de la Capitale, qui partage ce qu'elle reçoit entre ses garnisons.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::Donnees;
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::front::EtatBastion;
use crate::rations::Blessures;
use crate::registre::{Cause, Mouvement, CAPITALE};
use crate::trains_etat::{Inscription, ReseauEtat};

const RIEN: f64 = 1e-9;

/// Les règles des rations des garnisons (`front.toml [vivres]`). PROVISOIRE.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesVivres {
    /// Ce que mange une escouade par jour réel.
    pub par_jour: f64,
    /// Une garnison garde au plus tant de jours de rations.
    pub jours: f64,
    /// Nourrie, ses blessures guérissent de tant de points de plus par heure.
    pub soin_pct_h: f64,
    /// Nourrie, elle tire tant de % plus fort.
    pub force_pct: f64,
    /// Ce que le Trésor paie au colon qui livre lui-même, en % du prix de la ration.
    pub prime_pct: f64,
}

/// Les rations d'une garnison, vues du colon.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Vivres {
    pub rations: f64,
    pub max: f64,
}

/// Un don de rations d'un colon à une garnison, que le serveur y porte après l'action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DonRations {
    pub structure: String,
    pub rations: f64,
}

/// Ce que tient la garnison de `escouades` escouades.
pub fn place_max(r: &ReglesVivres, escouades: f64) -> f64 {
    escouades.max(0.0) * r.par_jour * r.jours
}

/// Une garnison mange pendant `heures` ; nourrie, elle guérit plus vite.
pub fn manger(
    r: &ReglesVivres,
    vivres: &mut f64,
    blesses: &mut Option<Blessures>,
    escouades: f64,
    heures: f64,
) {
    if *vivres <= RIEN || escouades <= RIEN || heures <= 0.0 {
        return;
    }
    let faim = escouades * r.par_jour / 24.0;
    let nourries = if faim > RIEN {
        (*vivres / faim).min(heures)
    } else {
        heures
    };
    *vivres = (*vivres - faim * nourries).max(0.0);
    if let Some(b) = blesses {
        b.degats_pct = (b.degats_pct - r.soin_pct_h * nourries).max(0.0);
    }
}

/// Ce que vaut un aliment, en rations simples.
fn valeurs(d: &Donnees) -> Vec<(String, f64)> {
    let r = &d.flottes.unites.repas;
    r.aliments()
        .map(|(o, km)| (o.to_string(), km / r.km.max(RIEN)))
        .collect()
}

/// Les rations simples de ce stock (les plats comptés à leur valeur).
pub fn total(d: &Donnees, stock: &BTreeMap<String, f64>) -> f64 {
    valeurs(d)
        .iter()
        .map(|(o, v)| stock.get(o).copied().unwrap_or(0.0).max(0.0).floor() * v)
        .sum()
}

/// Ce qui est pris (objet, nombre), et sa valeur en rations simples.
pub type Pris = (Vec<(String, f64)>, f64);

/// Prend `voulu` rations simples dans ce stock, en unités entières, les moins nourrissantes d'abord ; la dernière peut
/// dépasser un peu. Rien s'il n'y en a pas, ou pas assez quand il faut `tout`.
pub fn prendre(
    d: &Donnees,
    stock: &mut BTreeMap<String, f64>,
    voulu: f64,
    tout: bool,
) -> Option<Pris> {
    if voulu <= RIEN || (tout && total(d, stock) + 1e-6 < voulu) {
        return None;
    }
    let mut pris = Vec::new();
    let mut fait = 0.0;
    for (o, v) in valeurs(d) {
        if fait + 1e-6 >= voulu {
            break;
        }
        let la = stock.get(&o).copied().unwrap_or(0.0).max(0.0);
        let n = la.floor().min(((voulu - fait) / v - 1e-6).ceil().max(0.0));
        if n < 1.0 {
            continue;
        }
        if la - n <= RIEN {
            stock.remove(&o);
        } else {
            stock.insert(o.clone(), la - n);
        }
        fait += n * v;
        pris.push((o, n));
    }
    (!pris.is_empty()).then_some((pris, fait))
}

/// Le colon livre à la garnison `structure` (`bastion:3`, `metropole:x`, `capitale`) les rations d'une flotte arrêtée
/// devant, autant qu'il lui en manque ; le Trésor de la planète les paie, dans la limite de sa caisse.
pub fn livrer(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: usize,
    structure: &str,
    instant: i64,
) -> Result<(), Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    let vu = etat
        .vivres
        .get(structure)
        .copied()
        .ok_or(Refus::DemandeInvalide)?;
    let point = crate::reparateurs_etat::point_cible(d, structure).ok_or(Refus::DemandeInvalide)?;
    let choisie = crate::actions::flotte_sur_place(d, etat, flotte, point)?;
    if total(d, &choisie.soute) < 1.0 {
        return Err(Refus::ObjetAbsent);
    }
    let manque = vu.max - vu.rations;
    if manque < 1.0 {
        return Err(Refus::DepotPlein);
    }
    let (_, rations) = prendre(d, &mut choisie.soute, manque, false).ok_or(Refus::ObjetAbsent)?;
    let paye = rations * d.flottes.unites.repas.achat * d.front.vivres.prime_pct / 100.0;
    let caisse = (etat.caisse.tresor_tx - etat.caisse.verse_tx).max(0);
    let prime = ((paye + RIEN).floor() as i64).min(caisse);
    if prime > 0 {
        etat.tx += prime;
        etat.caisse.verse_tx += prime;
    }
    crate::journal::noter(
        etat,
        instant,
        crate::journal::Evenement::RationsGarnison {
            structure: structure.to_string(),
            rations,
            tx: prime,
        },
    );
    if let Some(v) = etat.vivres.get_mut(structure) {
        v.rations += rations;
    }
    etat.dons_rations.push(DonRations {
        structure: structure.to_string(),
        rations,
    });
    Ok(())
}

impl ReseauEtat {
    /// Les escouades en place dans une ville.
    fn escouades_en_place(&self, d: &Donnees, id: &str) -> f64 {
        let g = self.gestion(id);
        (f64::from(crate::gestion_structures::escouades_ville(d, id)) - g.perdues()).max(0.0)
    }

    /// Les garnisons des Métropoles et de la Capitale mangent jusqu'à `instant`.
    pub fn nourrir_villes(&mut self, d: &Donnees, instant: i64) {
        let depuis = std::mem::replace(&mut self.vivres_le, instant);
        if depuis <= 0 || instant <= depuis {
            return;
        }
        let heures = (instant - depuis) as f64 / 3600.0;
        let ids: Vec<String> = self.gestions.keys().cloned().collect();
        for id in ids {
            let n = self.escouades_en_place(d, &id);
            if let Some(g) = self.gestions.get_mut(&id) {
                manger(&d.front.vivres, &mut g.vivres, &mut g.blesses, n, heures);
            }
        }
    }

    /// Les rations de chaque garnison des villes : `metropole:x`, `capitale`.
    pub fn vivres_villes(&self, d: &Donnees) -> BTreeMap<String, Vivres> {
        crate::superviseurs::structures(d)
            .into_iter()
            .filter_map(|(id, _)| {
                let n = crate::gestion_structures::escouades_ville(d, &id);
                let v = Vivres {
                    rations: self.gestion(&id).vivres,
                    max: place_max(&d.front.vivres, f64::from(n)),
                };
                (n > 0).then_some((id, v))
            })
            .collect()
    }

    /// La Capitale partage ses rations entre ses garnisons, à chacune la même part de ce qui lui manque : les bastions en
    /// service (pas ceux dont la chaîne est coupée) et les villes.
    pub fn distribuer_rations(
        &mut self,
        d: &Donnees,
        bastions: &mut BTreeMap<usize, EtatBastion>,
        en_service: &[usize],
        instant: i64,
    ) -> Vec<Inscription> {
        let objet = d.flottes.unites.repas.objet.clone();
        let la = self
            .stocks
            .get(CAPITALE)
            .and_then(|s| s.get(&objet))
            .copied()
            .unwrap_or(0.0);
        if la < 1.0 {
            return Vec::new();
        }
        let max = place_max(&d.front.vivres, d.front.escouades);
        let mut manques: Vec<(String, Option<usize>, f64)> = en_service
            .iter()
            .filter_map(|&k| {
                let b = bastions.get(&k)?;
                (b.tombe_le.is_none() && !b.coupe).then(|| {
                    let m = (max - b.gestion.vivres).max(0.0);
                    (crate::registre::bastion(k), Some(k), m)
                })
            })
            .collect();
        manques.extend(
            self.vivres_villes(d)
                .into_iter()
                .map(|(id, v)| (id, None, (v.max - v.rations).max(0.0))),
        );
        let en_tout: f64 = manques.iter().map(|m| m.2).sum();
        if en_tout < 1.0 {
            return Vec::new();
        }
        let part = (la / en_tout).min(1.0);
        let mut lignes = Vec::new();
        let mut donne = 0.0;
        for (id, rang, manque) in manques {
            let q = manque * part;
            if q <= RIEN {
                continue;
            }
            match rang {
                Some(k) => {
                    if let Some(b) = bastions.get_mut(&k) {
                        b.gestion.vivres += q;
                    }
                }
                None => self.gestions.entry(id.clone()).or_default().vivres += q,
            }
            donne += q;
            lignes.push(Inscription {
                instant,
                mouvement: Mouvement::new(
                    &objet,
                    q,
                    CAPITALE.to_string(),
                    format!("vivres:{id}"),
                    Cause::LivraisonBastion,
                ),
            });
        }
        if let Some(s) = self.stocks.get_mut(CAPITALE) {
            s.insert(objet, (la - donne).max(0.0));
        }
        lignes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    const T: i64 = 1_797_206_400;

    /// Nourrie, elle guérit plus vite ; ses rations finies, elle guérit comme avant.
    #[test]
    fn une_garnison_mange() {
        let r = donnees().front.vivres;
        let mut v = 5.0;
        let mut b = Some(Blessures {
            degats_pct: 80.0,
            le: T,
        });
        let escouades = 24.0 / r.par_jour;
        manger(&r, &mut v, &mut b, escouades, 2.0);
        assert!((v - 3.0).abs() < 1e-9);
        assert!((b.unwrap().degats_pct - (80.0 - 2.0 * r.soin_pct_h)).abs() < 1e-9);
        manger(&r, &mut v, &mut b, escouades, 10.0);
        assert_eq!(v, 0.0);
    }

    /// Un plat vaut plusieurs rations simples ; on prend les moins nourrissantes d'abord.
    #[test]
    fn un_plat_vaut_plus_qu_une_ration() {
        let d = donnees();
        let mut s = BTreeMap::from([("ration".to_string(), 2.0), ("tarte_fraises".into(), 3.0)]);
        let tarte = 200.0 / d.flottes.unites.repas.km;
        assert!((total(d, &s) - (2.0 + 3.0 * tarte)).abs() < 1e-9);
        assert!(prendre(d, &mut s, 100.0, true).is_none());
        let (pris, fait) = prendre(d, &mut s, 5.0, true).unwrap();
        assert_eq!(
            pris,
            [
                ("ration".to_string(), 2.0),
                ("tarte_fraises".to_string(), 1.0)
            ]
        );
        assert!((fait - (2.0 + tarte)).abs() < 1e-9);
        assert_eq!(s.get("tarte_fraises"), Some(&2.0));
    }

    /// Une flotte devant un bastion lui laisse ses rations ; le Trésor les paie dans la limite de sa caisse.
    #[test]
    fn un_colon_nourrit_un_bastion() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = TUTO_LIBRE;
        let mut f = crate::flottes::Flotte::vide(d.carte.bastions[0].point);
        f.vaisseaux
            .push(crate::flottes::Vaisseau::d_usine(d, "intercepteur"));
        f.soute.insert("ration".into(), 30.0);
        etat.flottes.push(f);
        let n = etat.flottes.len() - 1;
        assert_eq!(
            livrer(d, &mut etat, n, "bastion:0", T),
            Err(Refus::DemandeInvalide)
        );
        etat.vivres.insert(
            "bastion:0".into(),
            Vivres {
                rations: 90.0,
                max: 100.0,
            },
        );
        etat.caisse.tresor_tx = 50;
        let tx = etat.tx;
        livrer(d, &mut etat, n, "bastion:0", T).unwrap();
        assert_eq!(etat.flottes[n].soute.get("ration"), Some(&20.0));
        assert_eq!(etat.dons_rations[0].rations, 10.0);
        assert_eq!(etat.tx, tx + 50);
        assert_eq!(
            livrer(d, &mut etat, n, "bastion:0", T),
            Err(Refus::DepotPlein)
        );
    }

    /// La Capitale partage ses rations entre ses garnisons, sans en créer ni en perdre.
    #[test]
    fn la_capitale_partage() {
        let d = donnees();
        let mut res = ReseauEtat::neuf(&d.front.logistique, T);
        res.stocks
            .entry(CAPITALE.into())
            .or_default()
            .insert("ration".into(), 40.0);
        let mut bastions = BTreeMap::from([
            (0, EtatBastion::neuf(&d.front, T)),
            (1, EtatBastion::neuf(&d.front, T)),
        ]);
        bastions.get_mut(&1).unwrap().coupe = true;
        let lignes = res.distribuer_rations(d, &mut bastions, &[0, 1], T);
        assert!(bastions[&0].gestion.vivres > 0.0 && bastions[&1].gestion.vivres == 0.0);
        let somme = |r: &ReseauEtat| r.vivres_villes(d).values().map(|v| v.rations).sum::<f64>();
        let villes = somme(&res);
        assert!((bastions[&0].gestion.vivres + villes - 40.0).abs() < 1e-6);
        assert!((lignes.iter().map(|l| l.mouvement.quantite).sum::<f64>() - 40.0).abs() < 1e-6);
        assert!(res.stocks[CAPITALE]["ration"] < 1e-9);
        res.nourrir_villes(d, T);
        res.nourrir_villes(d, T + 86_400);
        assert!(somme(&res) < villes);
    }
}
