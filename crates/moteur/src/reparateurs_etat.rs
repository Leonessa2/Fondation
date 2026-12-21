//! D1169 (Preda, 17/12 : « l'État peut composer une flotte de vaisseaux réparateurs et l'envoyer sur place pour aider
//! aux réparations ») : les flottes de Réparateurs de l'État.
//!
//! Le Constructeur de la Capitale fabrique des Réparateurs (`capitale_production`). Quand une structure d'État (bastion,
//! Superviseur, Métropole, la Capitale elle-même, infrastructure) passe sous `seuil_pct`, la Capitale compose une flotte
//! (au plus `par_flotte` Réparateurs) avec des plaques en soute et le carburant du trajet et du travail, et l'envoie. Sur
//! place, chaque Réparateur travaille comme `robots_par_vaisseau` robots ouvriers du Chantier : il pose les plaques de sa
//! soute et brûle `carburant_kg_h` par heure. Elle repart quand la structure est réparée, ou quand elle n'a plus de
//! plaques ou de carburant ; à son retour, ses Réparateurs et ce qui reste dans sa soute rentrent au stock de la Capitale.
//! Chaque mouvement est inscrit au registre de l'État.
//!
//! PROVISOIRE (Q-K263) : tous les chiffres de `capitale.toml [ateliers_capitale.reparateurs]`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::{Donnees, Point};
use crate::registre::{self, Cause, Mouvement};
use crate::trains_etat::{Bilan, Inscription, ReseauEtat};

/// `capitale.toml [ateliers_capitale.reparateurs]`.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesReparateursEtat {
    /// Le vaisseau (`flottes.toml` : sa soute, sa vitesse) et son objet au stock (`objets.toml`).
    pub vaisseau: String,
    /// Le Constructeur : sa recette, sa cadence, sa réserve à quai.
    pub vaisseau_plaques: f64,
    pub vaisseau_vis: f64,
    pub vaisseaux_h: f64,
    pub reserve: f64,
    /// Une flotte : au plus tant de Réparateurs.
    pub par_flotte: u32,
    /// La Capitale envoie une flotte à une structure sous ce seuil (en %).
    pub seuil_pct: f64,
    /// Sur place, chaque Réparateur travaille comme tant de robots ouvriers.
    pub robots_par_vaisseau: u32,
    /// Et brûle tant de carburant par heure de travail.
    pub carburant_kg_h: f64,
    /// D1170 : la flotte d'un colon garde pour rentrer tant de fois le carburant de la ligne droite jusqu'à sa base.
    pub marge_retour: f64,
}

/// Une flotte de Réparateurs de l'État (gardée dans `ReseauEtat.reparateurs`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FlotteReparatrice {
    #[ts(type = "number")]
    pub id: u64,
    /// La structure : `bastion:3`, `superviseur:2`, `metropole:<ville>`, `capitale`, `infra:<id>`.
    pub cible: String,
    pub vaisseaux: u32,
    /// Dans sa soute.
    pub plaques: f64,
    pub carburant_kg: f64,
    #[ts(type = "number")]
    pub part_le: i64,
    #[ts(type = "number")]
    pub arrive_le: i64,
    /// Jusqu'où son travail est compté (son carburant brûlé).
    #[ts(type = "number")]
    pub travail_le: i64,
    /// Elle a quitté le chantier ; et quand elle sera rentrée à la Capitale.
    #[ts(type = "number | null")]
    pub repart_le: Option<i64>,
    #[ts(type = "number | null")]
    pub rentre_le: Option<i64>,
    /// Les plaques posées sur place.
    #[serde(default)]
    pub posees: f64,
    /// D1170 : la flotte d'un colon (elle est déjà sur place et ne rentre pas à la Capitale) ; aucune : de l'État.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub colon: Option<ColonReparateur>,
}

/// D1170 : à qui est une flotte de Réparateurs d'un colon.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ColonReparateur {
    /// Son compte et sa base (le serveur les efface avant de montrer la flotte aux autres).
    #[serde(default)]
    pub compte: String,
    #[serde(default)]
    pub base: String,
    /// Le nom de sa base.
    pub nom: String,
    /// Le rang de sa flotte.
    pub flotte: usize,
    /// Le carburant de sa soute (l'objet).
    pub carburant: String,
}

/// D1170 : une flotte d'un colon mise au Chantier, que le serveur ajoute aux flottes de Réparateurs de la planète.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Engagement {
    pub flotte: usize,
    pub cible: String,
    pub vaisseaux: u32,
    pub plaques: f64,
    pub carburant: String,
    pub carburant_kg: f64,
}

impl FlotteReparatrice {
    /// Elle travaille sur place à l'instant `t` (arrivée, pas encore repartie).
    pub fn au_travail(&self, t: i64) -> bool {
        self.arrive_le <= t && self.repart_le.is_none()
    }

    /// Les robots ouvriers qu'elle vaut sur place.
    pub fn robots(&self, r: &ReglesReparateursEtat) -> u32 {
        self.vaisseaux * r.robots_par_vaisseau
    }

    /// Le lieu de sa soute, au registre.
    pub fn lieu(&self) -> String {
        if self.colon.is_some() {
            format!("flotte_colon:{}", self.id)
        } else {
            format!("flotte_etat:{}", self.id)
        }
    }

    /// Le carburant qu'elle garde pour rentrer à la Capitale (aucun pour celle d'un colon, déjà sur place, D1170).
    pub fn retour_kg(&self, d: &Donnees) -> f64 {
        if self.colon.is_some() {
            0.0
        } else {
            carburant_trajet_kg(d, &self.cible, self.vaisseaux)
        }
    }

    /// Les secondes de travail que permet encore son carburant (en gardant celui du retour).
    pub fn secondes_possibles(&self, d: &Donnees, r: &ReglesReparateursEtat) -> f64 {
        let kg_s = f64::from(self.vaisseaux) * r.carburant_kg_h / 3600.0;
        let libre = (self.carburant_kg - self.retour_kg(d)).max(0.0);
        if kg_s <= 1e-12 {
            f64::INFINITY
        } else {
            libre / kg_s
        }
    }
}

/// Où est une structure d'État.
pub fn point_cible(d: &Donnees, id: &str) -> Option<Point> {
    if let Some(k) = id.strip_prefix("bastion:") {
        return d
            .carte
            .bastions
            .get(k.parse::<usize>().ok()?)
            .map(|b| b.point);
    }
    if let Some(i) = id.strip_prefix("infra:") {
        let m = crate::infrastructures::attaquables(d).find(|m| m.id == i)?;
        return crate::infrastructures::point_mine(d, m);
    }
    crate::superviseurs::structures(d)
        .into_iter()
        .find(|(s, _)| s == id)
        .map(|(_, p)| p)
}

/// Les secondes de son trajet entre la Capitale et la structure (à la vitesse du Réparateur, D831).
pub fn trajet_s(d: &Donnees, cible: &str) -> i64 {
    let r = &d.capitale.ateliers_capitale.reparateurs;
    let Some(p) = point_cible(d, cible) else {
        return 0;
    };
    let u = crate::trajets::distance(d.carte.capitale, p);
    let kmh = d
        .flottes
        .vaisseaux
        .iter()
        .find(|v| v.id == r.vaisseau)
        .map_or(0.0, |v| v.vitesse_terre_kmh.max(v.vitesse_air_kmh));
    let u_s = kmh * crate::calendrier::JEU_PAR_REEL / d.flottes.regles.km_par_u.max(1e-9) / 3600.0;
    if u_s <= 1e-12 {
        return 0;
    }
    (u / u_s).ceil() as i64
}

/// Le carburant de son trajet, aller ou retour (kg).
pub fn carburant_trajet_kg(d: &Donnees, cible: &str, vaisseaux: u32) -> f64 {
    let Some(p) = point_cible(d, cible) else {
        return 0.0;
    };
    let km = crate::trajets::distance(d.carte.capitale, p) * d.flottes.regles.km_par_u;
    let kg_km = d
        .flottes
        .vitesse
        .carburants
        .first()
        .map_or(0.0, |c| c.kg_km);
    km * kg_km * f64::from(vaisseaux)
}

/// Une structure abîmée : son identifiant, son état (en %), ses plaques par point.
pub type Abimee = (String, f64, f64);

/// La Capitale compose ses flottes de Réparateurs : vers les structures sous `seuil_pct`, les plus abîmées d'abord,
/// une flotte au plus par structure, tant qu'elle a des Réparateurs à quai. `garde` : les plaques qu'elle ne donne pas.
pub fn composer(
    d: &Donnees,
    res: &mut ReseauEtat,
    abimees: &[Abimee],
    garde: f64,
    instant: i64,
) -> Vec<Inscription> {
    let seuil = d.capitale.ateliers_capitale.reparateurs.seuil_pct;
    composer_au_seuil(d, res, abimees, garde, seuil, instant)
}

/// D1406 : `composer`, au seuil réglé par le Gouvernement (`OrdresGouvernement::seuil_reparateurs_pct`).
pub fn composer_au_seuil(
    d: &Donnees,
    res: &mut ReseauEtat,
    abimees: &[Abimee],
    garde: f64,
    seuil_pct: f64,
    instant: i64,
) -> Vec<Inscription> {
    let r = &d.capitale.ateliers_capitale.reparateurs;
    let mut bilan = Bilan::default();
    let mut liste: Vec<&Abimee> = abimees
        .iter()
        .filter(|(id, pct, _)| {
            *pct < seuil_pct
                && !res
                    .reparateurs
                    .iter()
                    .any(|f| f.colon.is_none() && &f.cible == id)
        })
        .collect();
    liste.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
    let plaque_kg = d.objet("plaque").map_or(32.0, |o| o.poids_kg).max(1e-9);
    let soute_kg = d
        .flottes
        .vaisseaux
        .iter()
        .find(|v| v.id == r.vaisseau)
        .map_or(0.0, |v| v.soute_kg);
    for (id, pct, par_pct) in liste {
        let a_quai = res.stock(registre::CAPITALE, &r.vaisseau).floor();
        if a_quai < 1.0 || point_cible(d, id).is_none() {
            continue;
        }
        let n = (a_quai as u32).min(r.par_flotte.max(1));
        // Ses plaques : ce qu'il faut pour revenir à 100 %, dans sa soute, sur ce que la Capitale peut donner.
        let voulues = ((100.0 - pct).max(0.0) * par_pct)
            .min(f64::from(n) * soute_kg / plaque_kg)
            .min((res.stock(registre::CAPITALE, "plaque") - garde).max(0.0))
            .floor();
        if voulues < 1.0 {
            continue;
        }
        // Son carburant : l'aller, le retour et les heures de travail que demandent ces plaques.
        let robots_pct_h = f64::from(n * r.robots_par_vaisseau) * d.front.chantier.robot_pct_h;
        let heures = if robots_pct_h > 0.0 && *par_pct > 0.0 {
            voulues / par_pct / robots_pct_h
        } else {
            0.0
        };
        let voulu_kg =
            2.0 * carburant_trajet_kg(d, id, n) + heures * f64::from(n) * r.carburant_kg_h;
        let carburant = voulu_kg.min(res.stock(registre::CAPITALE, "carburant").max(0.0));
        if carburant + 1e-9 < voulu_kg {
            continue;
        }
        res.prochain_id += 1;
        let duree = trajet_s(d, id);
        let f = FlotteReparatrice {
            id: res.prochain_id,
            cible: id.clone(),
            vaisseaux: n,
            plaques: voulues,
            carburant_kg: carburant,
            part_le: instant,
            arrive_le: instant + duree,
            travail_le: instant + duree,
            repart_le: None,
            rentre_le: None,
            posees: 0.0,
            colon: None,
        };
        for (objet, q) in [
            (r.vaisseau.as_str(), f64::from(n)),
            ("plaque", voulues),
            ("carburant", carburant),
        ] {
            if q > 1e-9 {
                res.ajouter(registre::CAPITALE, objet, -q);
                bilan.inscrire(
                    instant,
                    Mouvement::new(
                        objet,
                        q,
                        registre::CAPITALE.into(),
                        f.lieu(),
                        Cause::Chargement,
                    )
                    .par(format!("reparation:{id}")),
                );
            }
        }
        // L'aller brûle son carburant.
        let mut f = f;
        let aller = carburant_trajet_kg(d, id, n).min(f.carburant_kg);
        f.carburant_kg -= aller;
        if aller > 1e-9 {
            bilan.inscrire(
                instant,
                Mouvement::new(
                    "carburant",
                    aller,
                    f.lieu(),
                    registre::CONSOMMATION.into(),
                    Cause::Trajet,
                ),
            );
        }
        res.reparateurs.push(f);
    }
    bilan.registre
}

/// Le travail d'une flotte sur place : `posees` plaques posées jusqu'à `jusqua` ; elle brûle son carburant, et repart si
/// la structure est réparée (`etat_pct`) ou si elle n'a plus de plaques ou de carburant.
pub fn travailler(
    d: &Donnees,
    f: &mut FlotteReparatrice,
    posees: f64,
    jusqua: i64,
    etat_pct: f64,
    bilan: &mut Bilan,
) {
    let r = &d.capitale.ateliers_capitale.reparateurs;
    if !f.au_travail(jusqua) {
        return;
    }
    let posees = posees.clamp(0.0, f.plaques);
    if posees > 1e-9 {
        f.plaques -= posees;
        f.posees += posees;
        bilan.inscrire(
            jusqua,
            Mouvement::new(
                "plaque",
                posees,
                f.lieu(),
                format!("reparation:{}", f.cible),
                Cause::Reparation,
            ),
        );
    }
    let depuis = f.travail_le.max(f.arrive_le);
    let secondes = (jusqua - depuis).max(0) as f64;
    let brule = (secondes * f64::from(f.vaisseaux) * r.carburant_kg_h / 3600.0).min(f.carburant_kg);
    if brule > 1e-9 {
        f.carburant_kg -= brule;
        bilan.inscrire(
            jusqua,
            Mouvement::new(
                "carburant",
                brule,
                f.lieu(),
                registre::CONSOMMATION.into(),
                Cause::Reparation,
            ),
        );
    }
    f.travail_le = f.travail_le.max(jusqua);
    let retour = f.retour_kg(d);
    if etat_pct >= 99.95 || f.plaques <= 1e-6 || f.carburant_kg <= retour + 1e-6 {
        f.repart_le = Some(jusqua);
        let trajet = if f.colon.is_some() {
            0
        } else {
            trajet_s(d, &f.cible)
        };
        f.rentre_le = Some(jusqua + trajet);
        let q = retour.min(f.carburant_kg);
        f.carburant_kg -= q;
        if q > 1e-9 {
            bilan.inscrire(
                jusqua,
                Mouvement::new(
                    "carburant",
                    q,
                    f.lieu(),
                    registre::CONSOMMATION.into(),
                    Cause::Trajet,
                ),
            );
        }
    }
}

/// Une flotte dont la structure n'existe plus (tombée, prise) repart tout de suite.
pub fn rappeler(d: &Donnees, f: &mut FlotteReparatrice, instant: i64, bilan: &mut Bilan) {
    if f.repart_le.is_none() {
        travailler(d, f, 0.0, instant.max(f.arrive_le), 100.0, bilan);
    }
}

/// Les flottes rentrées à la Capitale : leurs Réparateurs et ce qui reste dans leur soute retournent à son stock.
pub fn rentrer(d: &Donnees, res: &mut ReseauEtat, instant: i64) -> Vec<Inscription> {
    let r = &d.capitale.ateliers_capitale.reparateurs;
    let mut bilan = Bilan::default();
    let (rentrees, restent): (Vec<_>, Vec<_>) = std::mem::take(&mut res.reparateurs)
        .into_iter()
        .partition(|f| f.colon.is_none() && f.rentre_le.is_some_and(|t| t <= instant));
    res.reparateurs = restent;
    for f in rentrees {
        let t = f.rentre_le.unwrap_or(instant);
        for (objet, q) in [
            (r.vaisseau.as_str(), f64::from(f.vaisseaux)),
            ("plaque", f.plaques),
            ("carburant", f.carburant_kg),
        ] {
            if q > 1e-9 {
                res.ajouter(registre::CAPITALE, objet, q);
                bilan.inscrire(
                    t,
                    Mouvement::new(
                        objet,
                        q,
                        f.lieu(),
                        registre::CAPITALE.into(),
                        Cause::Dechargement,
                    ),
                );
            }
        }
    }
    bilan.registre
}

/// D1170 (Preda, 17/12 : « les joueurs peuvent aider à réparer en envoyant une flotte de vaisseaux réparateurs pour
/// agir comme des robots ouvriers, mais il faut aussi avoir des plaques en soute pour réparer (elles se consomment, et le
/// carburant aussi) ») : un colon met au Chantier d'une structure d'État abîmée une flotte arrêtée sur place, qui a des
/// Réparateurs, des plaques et du carburant. Les plaques de sa soute et son carburant, moins celui qu'il lui faut pour
/// rentrer à la base (`marge_retour` fois la ligne droite), passent au Chantier ; elle ne bouge plus jusqu'à la fin du
/// travail ou jusqu'à ce qu'il la rappelle.
pub fn engager(
    d: &Donnees,
    etat: &mut crate::etat::EtatBase,
    flotte: usize,
    cible: &str,
) -> Result<(), crate::actions::Refus> {
    use crate::actions::Refus;
    if etat.tutoriel < crate::etat::TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    let point = point_cible(d, cible).ok_or(Refus::DemandeInvalide)?;
    let r = &d.capitale.ateliers_capitale.reparateurs;
    let pct = etat.chantiers_pct.get(cible).copied().unwrap_or(100.0);
    let base = etat.position(d);
    let f = etat
        .flottes
        .get_mut(flotte)
        .filter(|f| !f.vaisseaux.is_empty())
        .ok_or(Refus::EmplacementVide)?;
    if f.trajet.is_some() || f.saut.is_some() {
        return Err(Refus::FlotteEnRoute);
    }
    if f.chantier.is_some() || f.deployee {
        return Err(Refus::FlotteOccupee);
    }
    if !f.est_a(d, point) {
        return Err(Refus::PasSurPlace);
    }
    if pct >= 99.95 {
        return Err(Refus::RienAReparer);
    }
    let n = f
        .vaisseaux
        .iter()
        .filter(|v| v.modele == r.vaisseau)
        .count() as u32;
    if n == 0 {
        return Err(Refus::ReparateurRequis);
    }
    let plaques = f.soute.get("plaque").copied().unwrap_or(0.0).floor();
    if plaques < 1.0 {
        return Err(Refus::ObjetAbsent);
    }
    let c = f
        .carburant_utilisable(d)
        .ok_or(Refus::CarburantInsuffisant)?;
    let par_u = c.kg_km * d.flottes.regles.km_par_u * f.moteurs(d).len() as f64;
    let retour = crate::trajets::distance(f.position, base) * par_u * r.marge_retour;
    let objet = c.objet.clone();
    let carburant = (f.carburant_a_bord(d, &objet) - retour).max(0.0);
    if carburant <= 1e-6 {
        return Err(Refus::CarburantInsuffisant);
    }
    for (o, q) in [("plaque", plaques), (objet.as_str(), carburant)] {
        if let Some(s) = f.soute.get_mut(o) {
            *s -= q;
            if *s <= 1e-9 {
                f.soute.remove(o);
            }
        }
    }
    f.chantier = Some(cible.to_string());
    etat.engagements_chantier.push(Engagement {
        flotte,
        cible: cible.to_string(),
        vaisseaux: n,
        plaques,
        carburant: objet,
        carburant_kg: carburant,
    });
    Ok(())
}

/// D1170 : un colon rappelle sa flotte du Chantier ; le serveur lui rend ce qui reste dans la soute.
pub fn quitter(
    etat: &mut crate::etat::EtatBase,
    flotte: usize,
) -> Result<(), crate::actions::Refus> {
    let f = etat
        .flottes
        .get_mut(flotte)
        .ok_or(crate::actions::Refus::EmplacementVide)?;
    if f.chantier.take().is_none() {
        return Err(crate::actions::Refus::DemandeInvalide);
    }
    etat.rappels_chantier.push(flotte);
    Ok(())
}

/// D1170 : la flotte d'un colon revenue du Chantier : ce qui reste dans sa soute lui revient, elle peut repartir.
/// D1427 : les plaques qu'elle a posées lui valent du civisme.
pub fn restituer(etat: &mut crate::etat::EtatBase, f: &FlotteReparatrice, instant: i64) {
    let Some(c) = &f.colon else {
        return;
    };
    let d = etat.donnees();
    crate::front::civisme_plaques(d, etat, f.posees, instant);
    let Some(flotte) = etat.flottes.get_mut(c.flotte) else {
        return;
    };
    if flotte.chantier.as_deref() == Some(f.cible.as_str()) {
        flotte.chantier = None;
    }
    for (o, q) in [
        ("plaque", f.plaques),
        (c.carburant.as_str(), f.carburant_kg),
    ] {
        if q > 1e-9 {
            *flotte.soute.entry(o.to_string()).or_insert(0.0) += q;
        }
    }
}

/// Les robots en renfort sur une structure à l'instant `t` (ses flottes au travail).
pub fn renfort(d: &Donnees, res: &ReseauEtat, cible: &str, t: i64) -> u32 {
    let r = &d.capitale.ateliers_capitale.reparateurs;
    res.reparateurs
        .iter()
        .filter(|f| f.cible == cible && f.au_travail(t))
        .map(|f| f.robots(r))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;
    use crate::superviseurs::Coup;
    use crate::trains_etat::reparer_superviseurs;

    fn reseau(d: &Donnees) -> ReseauEtat {
        let r = &d.capitale.ateliers_capitale.reparateurs;
        let mut res = ReseauEtat::neuf(&d.front.logistique, 0);
        res.prochain_envoi = i64::MAX / 4;
        res.ajouter(registre::CAPITALE, &r.vaisseau, 6.0);
        res.ajouter(registre::CAPITALE, "plaque", 1000.0);
        res.ajouter(registre::CAPITALE, "carburant", 1000.0);
        res
    }

    /// D1169 : la Capitale envoie ses Réparateurs aux structures sous le seuil, les plus abîmées d'abord, une flotte
    /// par structure, avec des plaques en soute et le carburant du trajet et du travail.
    #[test]
    fn la_capitale_envoie_ses_reparateurs_aux_plus_abimees() {
        let d = donnees();
        let r = &d.capitale.ateliers_capitale.reparateurs;
        let mut res = reseau(d);
        let infra = crate::infrastructures::cible(
            &crate::infrastructures::attaquables(d).next().unwrap().id,
        );
        let abimees: Vec<Abimee> = vec![
            ("superviseur:0".into(), 50.0, 2.0),
            ("superviseur:1".into(), 90.0, 2.0),
            (infra.clone(), 30.0, 2.0),
        ];
        let lignes = composer(d, &mut res, &abimees, 0.0, 100);
        assert_eq!(res.reparateurs.len(), 2);
        assert_eq!(res.reparateurs[0].cible, infra);
        assert_eq!(res.reparateurs[1].cible, "superviseur:0");
        assert!(res.reparateurs.iter().all(|f| f.vaisseaux == r.par_flotte));
        assert!(res.stock(registre::CAPITALE, &r.vaisseau) < 1e-9);
        // Sa soute : ce qu'il faut, dans la limite de ses Réparateurs.
        let f = &res.reparateurs[0];
        let soute = f64::from(r.par_flotte) * 500.0 / 32.0;
        assert!((f.plaques - soute.floor()).abs() < 1e-9, "{f:?}");
        assert!(f.arrive_le > f.part_le && f.carburant_kg > 0.0);
        assert!(lignes
            .iter()
            .any(|l| l.mouvement.cause == Cause::Chargement));
        // Plus de Réparateurs à quai : rien de plus ; déjà une flotte en route : pas une deuxième.
        res.ajouter(registre::CAPITALE, &r.vaisseau, 3.0);
        composer(d, &mut res, &abimees, 0.0, 200);
        assert_eq!(res.reparateurs.len(), 2);
        // Une Capitale qui garde toutes ses plaques n'en envoie pas.
        let mut sobre = reseau(d);
        composer(d, &mut sobre, &abimees, 1000.0, 100);
        assert!(sobre.reparateurs.is_empty());
    }

    /// D1406 : au seuil réglé par le Gouvernement (95 %), la structure à 90 % reçoit aussi ses Réparateurs.
    #[test]
    fn le_gouvernement_regle_le_seuil_des_reparateurs() {
        let d = donnees();
        let abimees: Vec<Abimee> = vec![("superviseur:1".into(), 90.0, 2.0)];
        let mut res = reseau(d);
        composer(d, &mut res, &abimees, 0.0, 100);
        assert!(res.reparateurs.is_empty());
        composer_au_seuil(d, &mut res, &abimees, 0.0, 95.0, 100);
        assert_eq!(res.reparateurs.len(), 1);
    }

    /// D1169 : sur place, la flotte répare le Superviseur avec les plaques de sa soute (plus vite que ses robots seuls),
    /// repart quand il est réparé et rentre : ses Réparateurs et ce qui reste dans sa soute reviennent à la Capitale.
    #[test]
    fn une_flotte_repare_un_superviseur_puis_rentre() {
        let d = donnees();
        let r = &d.capitale.ateliers_capitale.reparateurs;
        let regles = |k: usize| crate::batiments_etat::regles_structure(d, &Default::default(), k);
        let n = crate::superviseurs::structures(d).len();
        let essai = |avec_flotte: bool| {
            let mut res = reseau(d);
            let mut coups: Vec<Vec<Coup>> = vec![Vec::new(); n];
            reparer_superviseurs(d, &mut res, &mut coups, &regles, &|_| false, 100);
            coups[0].push(Coup {
                instant: 200,
                degats_pct: 60.0,
            });
            if avec_flotte {
                composer(
                    d,
                    &mut res,
                    &[("superviseur:0".into(), 40.0, 2.0)],
                    0.0,
                    200,
                );
                assert_eq!(res.reparateurs.len(), 1);
            }
            let arrivee = res.reparateurs.first().map_or(200, |f| f.arrive_le);
            let t = arrivee + 3 * 3600;
            reparer_superviseurs(d, &mut res, &mut coups, &regles, &|_| false, t);
            (
                crate::superviseurs::etat(&regles(0), &coups[0], t).pct,
                res,
                coups,
                t,
            )
        };
        let (seul, _, _, _) = essai(false);
        let (aide, mut res, mut coups, t) = essai(true);
        assert!(aide > seul + 5.0, "{aide} contre {seul}");
        let f = res.reparateurs[0].clone();
        assert!(f.posees > 1.0 && f.carburant_kg > 0.0, "{f:?}");
        // Jusqu'à 100 % : elle repart, puis rentre.
        let tard = t + 48 * 3600;
        reparer_superviseurs(d, &mut res, &mut coups, &regles, &|_| false, tard);
        let f = res.reparateurs[0].clone();
        assert!(f.repart_le.is_some(), "{f:?}");
        let quai = res.stock(registre::CAPITALE, &r.vaisseau);
        let lignes = rentrer(d, &mut res, f.rentre_le.unwrap());
        assert!(res.reparateurs.is_empty());
        assert!(
            (res.stock(registre::CAPITALE, &r.vaisseau) - quai - f64::from(f.vaisseaux)).abs()
                < 1e-9
        );
        assert!(lignes
            .iter()
            .any(|l| l.mouvement.cause == Cause::Dechargement));
    }

    /// D1169 : une flotte dont la structure est prise repart tout de suite.
    #[test]
    fn une_structure_prise_renvoie_ses_reparateurs() {
        let d = donnees();
        let regles = |k: usize| crate::batiments_etat::regles_structure(d, &Default::default(), k);
        let n = crate::superviseurs::structures(d).len();
        let mut res = reseau(d);
        let mut coups: Vec<Vec<Coup>> = vec![Vec::new(); n];
        reparer_superviseurs(d, &mut res, &mut coups, &regles, &|_| false, 100);
        composer(
            d,
            &mut res,
            &[("superviseur:0".into(), 40.0, 2.0)],
            0.0,
            200,
        );
        let arrivee = res.reparateurs[0].arrive_le;
        reparer_superviseurs(d, &mut res, &mut coups, &regles, &|k| k == 0, arrivee + 60);
        assert!(res.reparateurs[0].repart_le.is_some());
        assert_eq!(renfort(d, &res, "superviseur:0", arrivee + 60), 0);
    }

    /// D1170 : un colon met au Chantier une flotte arrêtée sur une structure abîmée, avec des Réparateurs, des plaques et
    /// du carburant ; elle garde celui du retour, ne bouge plus, et ce qui reste lui revient quand il la rappelle.
    #[test]
    fn un_colon_met_sa_flotte_au_chantier_puis_la_rappelle() {
        use crate::actions::{jouer_avec, Action, Refus};
        use crate::etat::{EtatBase, TUTO_LIBRE};
        use crate::flottes::{Flotte, Vaisseau};
        let d = donnees();
        let r = &d.capitale.ateliers_capitale.reparateurs;
        let mut etat = EtatBase::arrivee_avec(d, 0);
        etat.tutoriel = TUTO_LIBRE;
        let cible = "superviseur:0";
        let mut f = Flotte::vide(point_cible(d, cible).unwrap());
        f.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        f.soute.insert("plaque".into(), 20.0);
        f.soute.insert("carburant".into(), 400.0);
        etat.flottes.push(f);
        let n = etat.flottes.len() - 1;
        let a = Action::ReparerStructure {
            flotte: n,
            cible: cible.into(),
        };
        // Intacte : rien à réparer ; abîmée, sans Réparateur : refusé.
        assert_eq!(jouer_avec(d, &mut etat, &a, 10), Err(Refus::RienAReparer));
        etat.chantiers_pct.insert(cible.into(), 60.0);
        assert_eq!(
            jouer_avec(d, &mut etat, &a, 10),
            Err(Refus::ReparateurRequis)
        );
        etat.flottes[n].vaisseaux = vec![
            Vaisseau::d_usine(d, &r.vaisseau),
            Vaisseau::d_usine(d, &r.vaisseau),
        ];
        jouer_avec(d, &mut etat, &a, 10).unwrap();
        let e = etat.engagements_chantier[0].clone();
        assert_eq!((e.vaisseaux, e.plaques), (2, 20.0));
        assert!(e.carburant_kg > 0.0 && e.carburant_kg < 400.0, "{e:?}");
        let flotte = &etat.flottes[n];
        assert!(!flotte.soute.contains_key("plaque"));
        assert!((flotte.soute["carburant"] + e.carburant_kg - 400.0).abs() < 1e-6);
        assert_eq!(flotte.chantier.as_deref(), Some(cible));
        assert_eq!(flotte.depart_possible(d), Err(Refus::FlotteOccupee));
        assert_eq!(jouer_avec(d, &mut etat, &a, 20), Err(Refus::FlotteOccupee));
        // Ailleurs que sur place : refusé.
        let loin = Action::ReparerStructure {
            flotte: n,
            cible: "capitale".into(),
        };
        etat.chantiers_pct.insert("capitale".into(), 50.0);
        etat.flottes[n].chantier = None;
        assert_eq!(jouer_avec(d, &mut etat, &loin, 20), Err(Refus::PasSurPlace));
        etat.flottes[n].chantier = Some(cible.into());
        // Rappelée : elle peut repartir ; le serveur lui rend ce qui reste.
        jouer_avec(d, &mut etat, &Action::QuitterChantier { flotte: n }, 30).unwrap();
        assert_eq!(etat.rappels_chantier, vec![n]);
        assert!(etat.flottes[n].chantier.is_none());
        let fr = FlotteReparatrice {
            id: 1,
            cible: cible.into(),
            vaisseaux: 2,
            plaques: 5.0,
            carburant_kg: 10.0,
            part_le: 10,
            arrive_le: 10,
            travail_le: 30,
            repart_le: Some(30),
            rentre_le: Some(30),
            posees: 15.0,
            colon: Some(ColonReparateur {
                compte: String::new(),
                base: String::new(),
                nom: "Essai".into(),
                flotte: n,
                carburant: e.carburant.clone(),
            }),
        };
        let avant = etat.flottes[n].soute["carburant"];
        restituer(&mut etat, &fr, 0);
        assert_eq!(etat.plaques_civisme, vec![(15.0, 7)]);
        assert_eq!(etat.flottes[n].soute["plaque"], 5.0);
        assert!((etat.flottes[n].soute["carburant"] - avant - 10.0).abs() < 1e-9);
    }

    /// D1170 : la flotte d'un colon travaille comme celle de l'État, mais ne rentre pas à la Capitale : elle reste dans
    /// la liste jusqu'à ce que le serveur la rende au colon, et ne bloque pas les flottes de l'État.
    #[test]
    fn la_flotte_d_un_colon_ne_rentre_pas_a_la_capitale() {
        let d = donnees();
        let regles = |k: usize| crate::batiments_etat::regles_structure(d, &Default::default(), k);
        let n = crate::superviseurs::structures(d).len();
        let mut res = reseau(d);
        let mut coups: Vec<Vec<Coup>> = vec![Vec::new(); n];
        reparer_superviseurs(d, &mut res, &mut coups, &regles, &|_| false, 100);
        coups[0].push(Coup {
            instant: 150,
            degats_pct: 30.0,
        });
        res.reparateurs.push(FlotteReparatrice {
            id: 99,
            cible: "superviseur:0".into(),
            vaisseaux: 2,
            plaques: 100.0,
            carburant_kg: 500.0,
            part_le: 200,
            arrive_le: 200,
            travail_le: 200,
            repart_le: None,
            rentre_le: None,
            posees: 0.0,
            colon: Some(ColonReparateur {
                compte: "c".into(),
                base: "b".into(),
                nom: "Essai".into(),
                flotte: 0,
                carburant: "carburant".into(),
            }),
        });
        // Elle ne bloque pas une flotte de l'État.
        composer(
            d,
            &mut res,
            &[("superviseur:0".into(), 40.0, 2.0)],
            0.0,
            200,
        );
        assert_eq!(res.reparateurs.len(), 2);
        res.reparateurs.truncate(1);
        reparer_superviseurs(
            d,
            &mut res,
            &mut coups,
            &regles,
            &|_| false,
            200 + 48 * 3600,
        );
        let f = res.reparateurs[0].clone();
        assert!(f.posees > 1.0 && f.repart_le.is_some(), "{f:?}");
        assert_eq!(f.rentre_le, f.repart_le);
        assert!(f.lieu().starts_with("flotte_colon:"));
        let quai = res.stock(
            registre::CAPITALE,
            &d.capitale.ateliers_capitale.reparateurs.vaisseau,
        );
        rentrer(d, &mut res, 200 + 49 * 3600);
        assert_eq!(res.reparateurs.len(), 1);
        assert_eq!(
            res.stock(
                registre::CAPITALE,
                &d.capitale.ateliers_capitale.reparateurs.vaisseau
            ),
            quai
        );
    }
}
