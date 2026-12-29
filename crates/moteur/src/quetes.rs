//! D1871 (Preda, 26/12 : « une quête principale pour donner un second vaisseau au joueur, un châssis de Chasseur qu'il va
//! retaper, et il trouve les pièces dans les camps ; le loot des camps dépend de la quête en cours, sans donner directement
//! l'objet dont on a besoin ») : les quêtes, étape par étape (`donnees/quetes.toml`). Les points d'une quête ne sont qu'à
//! son colon : ils ne deviennent jamais publics et n'expirent pas.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::carnet::{mesurer, MesureCarnet};
use crate::donnees::Donnees;
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::interet::PointInteret;
use crate::journal::{noter, Evenement};

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FichierQuetes {
    #[serde(rename = "quete")]
    pub quetes: Vec<FicheQuete>,
    /// D2053 : la quête de métier de chaque ligue.
    #[serde(rename = "metier")]
    pub metiers: Vec<crate::quetes_ligue::QueteLigue>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheQuete {
    pub id: String,
    /// Elle commence quand cette mesure du carnet atteint `cible`.
    pub apres: MesureCarnet,
    pub cible: f64,
    #[serde(rename = "etape")]
    pub etapes: Vec<EtapeQuete>,
}

/// Une étape : un point à prendre sur la carte, puis, s'il y a une `demande`, une pièce à remonter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct EtapeQuete {
    pub id: String,
    /// Le point : une sorte de trouvaille, ou un camp. Aucun : le premier saut de ce véhicule (`saute`).
    #[serde(default)]
    pub sorte: String,
    /// À quelle distance de la base, en unités.
    #[serde(default)]
    pub loin_u: f64,
    /// Le niveau du camp : fixé par l'étape, pas par la colonie.
    #[serde(default)]
    pub niveau: usize,
    /// Ce que la flotte y prend, en soute.
    #[serde(default)]
    pub contenu: BTreeMap<String, f64>,
    /// Ce qui est remorqué jusqu'à l'Entrepôt.
    #[serde(default)]
    pub remorque: BTreeMap<String, f64>,
    /// Ce qu'il faut à l'Entrepôt pour remonter la pièce, et la pièce.
    #[serde(default)]
    pub demande: BTreeMap<String, f64>,
    #[serde(default)]
    pub rend: BTreeMap<String, f64>,
    /// Le véhicule dont le premier saut finit la quête.
    #[serde(default)]
    pub saute: String,
}

/// La quête en cours d'une base.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EtatQuete {
    pub id: String,
    pub etape: usize,
    /// Le point de l'étape est pris : reste à remonter la pièce.
    #[serde(default)]
    pub pris: bool,
}

/// Un point de quête n'expire pas.
const JAMAIS: i64 = 4_102_444_800;

fn fiche<'a>(d: &'a Donnees, id: &str) -> Option<&'a FicheQuete> {
    d.quetes.quetes.iter().find(|q| q.id == id)
}

/// L'étape en cours.
pub fn etape<'a>(d: &'a Donnees, etat: &EtatBase) -> Option<&'a EtapeQuete> {
    let q = etat.quete.as_ref()?;
    fiche(d, &q.id)?.etapes.get(q.etape)
}

/// L'étape dont ce point est le but : le sien est « quête:étape ».
pub fn etape_du_point<'a>(d: &'a Donnees, point: &PointInteret) -> Option<&'a EtapeQuete> {
    let (quete, id) = point.quete.as_deref()?.split_once(':')?;
    fiche(d, quete)?.etapes.iter().find(|e| e.id == id)
}

/// Ce qui manque à l'Entrepôt pour la pièce de l'étape : la table des butins le cherche d'abord.
pub fn manque(d: &Donnees, etat: &EtatBase) -> BTreeMap<String, f64> {
    etape(d, etat)
        .map(|e| {
            e.demande
                .iter()
                .map(|(o, q)| (o.clone(), q - etat.stock(o)))
                .filter(|(_, q)| *q > 0.0)
                .collect()
        })
        .unwrap_or_default()
}

/// D2028 (Preda, 29/12 : « s'il loupe, qu'il puisse refaire : je ne veux pas que le joueur se retrouve bloqué ») : ce que le
/// camp de l'étape avait donné n'est plus ni à l'Entrepôt ni dans une soute (flotte tombée, objet jeté ou servi à autre chose).
/// Aucun de ces composants ne se vend : le camp revient.
fn butin_perdu(etat: &EtatBase, e: &EtapeQuete) -> bool {
    e.demande.iter().any(|(objet, q)| {
        let donne = e.contenu.get(objet).copied().unwrap_or(0.0).min(*q);
        let porte: f64 = etat.flottes.iter().filter_map(|f| f.soute.get(objet)).sum();
        etat.stock(objet) + porte < donne - 1e-9
    })
}

fn avancer(d: &Donnees, etat: &mut EtatBase, instant: i64) {
    let Some(q) = etat.quete.as_mut() else { return };
    q.etape += 1;
    q.pris = false;
    let id = q.id.clone();
    if fiche(d, &id).is_none_or(|f| q.etape >= f.etapes.len()) {
        etat.quete = None;
        etat.quetes_faites.push(id.clone());
        noter(
            etat,
            instant,
            Evenement::Quete {
                quete: id,
                etape: None,
                point: None,
            },
        );
    }
}

/// Après une action : commence la quête dont le moment est venu, pose le point de l'étape, voit le premier saut.
pub fn suivre(d: &Donnees, etat: &mut EtatBase, instant: i64) {
    if etat.tutoriel < TUTO_LIBRE {
        return;
    }
    crate::quetes_ligue::suivre(d, etat, instant);
    if etat.quete.is_none() {
        let Some(q) = d
            .quetes
            .quetes
            .iter()
            .find(|q| !etat.quetes_faites.contains(&q.id) && mesurer(etat, q.apres) >= q.cible)
        else {
            return;
        };
        etat.quete = Some(EtatQuete {
            id: q.id.clone(),
            etape: 0,
            pris: false,
        });
    }
    if etape(d, etat).is_some_and(|e| {
        !e.saute.is_empty()
            && etat
                .flottes
                .iter()
                .any(|f| f.saut.is_some() && f.vaisseaux.iter().any(|v| v.modele == e.saute))
    }) {
        avancer(d, etat, instant);
        return;
    }
    let (Some(e), Some(mut q)) = (etape(d, etat), etat.quete.clone()) else {
        return;
    };
    if q.pris && butin_perdu(etat, e) {
        q.pris = false;
        etat.quete = Some(q.clone());
    }
    if q.pris || e.sorte.is_empty() || etat.points_interet.iter().any(|p| p.quete.is_some()) {
        return;
    }
    let tour = crate::flottes::tirage(
        i64::from(etat.emplacement),
        &format!("quete:{}", q.id),
        q.etape,
    ) / 100.0;
    // Une journée de marées et de saison : au-delà, une route finit toujours par se rouvrir.
    let Some(point) = crate::appels::place(d, etat, e.loin_u, tour, (instant, instant + 86_400))
    else {
        return;
    };
    let numero = crate::appels::numero(etat);
    etat.points_interet.push(PointInteret {
        numero,
        sorte: e.sorte.clone(),
        point,
        equipier: String::new(),
        expire: JAMAIS,
        repere: instant,
        contenu: e.contenu.clone(),
        tempete: None,
        prive: true,
        quete: Some(format!("{}:{}", q.id, e.id)),
        course: None,
        entame: None,
    });
    noter(
        etat,
        instant,
        Evenement::Quete {
            quete: q.id,
            etape: Some(e.id.clone()),
            point: Some(point),
        },
    );
}

/// Le point de l'étape vient d'être pris : la carcasse part à l'Entrepôt ; sans rien à remonter, l'étape est finie.
pub(crate) fn point_pris(d: &Donnees, etat: &mut EtatBase, point: &PointInteret, instant: i64) {
    let Some(e) = etape_du_point(d, point) else {
        return;
    };
    for (objet, q) in &e.remorque {
        etat.ajouter(objet, *q);
    }
    if etape(d, etat) != Some(e) {
        return;
    }
    if e.demande.is_empty() {
        avancer(d, etat, instant);
    } else if let Some(q) = etat.quete.as_mut() {
        q.pris = true;
    }
}

/// Remonter la pièce de l'étape avec ce qu'il y a à l'Entrepôt.
pub fn remonter(d: &Donnees, etat: &mut EtatBase, instant: i64) -> Result<(), Refus> {
    let e = etape(d, etat).ok_or(Refus::DemandeInvalide)?;
    if e.demande.is_empty() || !etat.quete.as_ref().is_some_and(|q| q.pris) {
        return Err(Refus::DemandeInvalide);
    }
    if !manque(d, etat).is_empty() {
        return Err(Refus::ObjetAbsent);
    }
    for (objet, q) in &e.demande {
        crate::actions::prendre(etat, objet, *q)?;
    }
    for (objet, q) in &e.rend {
        etat.ajouter(objet, *q);
    }
    avancer(d, etat, instant);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{jouer_avec, prise_en_main_jouee, Action};
    use crate::donnees::{donnees, donnees_de, PLANETES_OUVERTES};

    const DEBUT: i64 = 1_797_206_400;

    #[test]
    fn les_quetes_se_tiennent() {
        let d = donnees();
        for q in &d.quetes.quetes {
            for (i, e) in q.etapes.iter().enumerate() {
                let connue = d.flottes.sortes_interet.iter().any(|s| s.id == e.sorte)
                    || d.evenements.sortes.iter().any(|s| s.id == e.sorte);
                assert!(
                    connue != (e.sorte.is_empty() && !e.saute.is_empty()),
                    "{}",
                    e.id
                );
                assert!(q.etapes[..i].iter().all(|a| a.id != e.id));
                assert_eq!(e.demande.is_empty(), e.rend.is_empty());
                for objet in e
                    .contenu
                    .keys()
                    .chain(e.remorque.keys())
                    .chain(e.demande.keys())
                    .chain(e.rend.keys())
                {
                    assert!(d.objet(objet).is_some(), "{objet}");
                }
                // Le camp donne une partie de ce qu'il faut, jamais la pièce, ni de quoi la finir sans rien chercher.
                assert!(e.rend.keys().all(|o| !e.contenu.contains_key(o)));
                if !e.demande.is_empty() {
                    assert!(e.demande.iter().any(|(o, q)| e
                        .contenu
                        .get(o)
                        .copied()
                        .unwrap_or(0.0)
                        < *q));
                }
            }
        }
    }

    /// D2028 : les composants d'un camp perdus en route (flotte tombée), le camp revient, et se reprend.
    #[test]
    fn un_butin_de_quete_perdu_ramene_son_camp() {
        let d = donnees();
        let quete = d.quetes.quetes.iter().find(|q| q.id == "chasseur").unwrap();
        for (rang, e) in quete.etapes.iter().enumerate() {
            if e.demande.is_empty() {
                continue;
            }
            let (mut etat, t) = prise_en_main_jouee("teide", DEBUT).unwrap();
            jouer_avec(d, &mut etat, &Action::PasserTutoriel, t).unwrap();
            etat.points_interet.clear();
            etat.entrepot.retain(|o, _| !e.demande.contains_key(o));
            etat.quete = Some(EtatQuete {
                id: quete.id.clone(),
                etape: rang,
                pris: true,
            });
            // En soute, rien n'est perdu.
            etat.flottes[0].soute.extend(e.contenu.clone());
            suivre(d, &mut etat, t);
            assert!(etat.quete.as_ref().unwrap().pris, "{}", e.id);
            assert!(etat.points_interet.is_empty());
            // Moitié à l'Entrepôt, moitié en soute : non plus.
            for (o, q) in &e.contenu {
                etat.ajouter(o, q / 2.0);
                *etat.flottes[0].soute.get_mut(o).unwrap() = q / 2.0;
            }
            suivre(d, &mut etat, t);
            assert!(etat.quete.as_ref().unwrap().pris, "{}", e.id);
            // La flotte tombe : le camp revient, avec de quoi reprendre l'étape, et il n'y en a qu'un.
            let base = etat.position(d);
            etat.flottes[0].tomber(d, base);
            suivre(d, &mut etat, t);
            suivre(d, &mut etat, t + 60);
            assert!(!etat.quete.as_ref().unwrap().pris, "{}", e.id);
            assert_eq!(etat.points_interet.len(), 1, "{}", e.id);
            assert_eq!(etat.points_interet[0].contenu, e.contenu);
            let point = etat.points_interet.remove(0);
            etat.flottes[0].soute.extend(e.contenu.clone());
            point_pris(d, &mut etat, &point, t + 120);
            suivre(d, &mut etat, t + 180);
            assert!(etat.quete.as_ref().unwrap().pris, "{}", e.id);
            assert!(etat.points_interet.is_empty(), "{}", e.id);
        }
    }

    /// Un colon neuf, son Buggy armé du canon de la carcasse, mène la quête jusqu'au bout ; ses points restent à lui.
    #[test]
    fn la_quete_du_chasseur_se_joue_en_entier() {
        for planete in PLANETES_OUVERTES {
            let d = donnees_de(planete);
            let (mut etat, t) = prise_en_main_jouee(planete, DEBUT).unwrap();
            jouer_avec(d, &mut etat, &Action::PasserTutoriel, t).unwrap();
            suivre(d, &mut etat, t);
            assert!(etat.quete.is_none(), "pas avant les premières trouvailles");
            etat.trouvailles = 2;
            suivre(d, &mut etat, t);
            etat.points_interet.retain(|p| p.quete.is_some());
            assert_eq!(etat.points_interet.len(), 1);
            let mut essais = 0;
            while etape(d, &etat).is_some_and(|e| e.saute.is_empty()) {
                let e = etape(d, &etat).unwrap().clone();
                let p = etat
                    .points_interet
                    .iter()
                    .find(|p| p.quete.is_some())
                    .unwrap()
                    .clone();
                assert!(!p.public(d, t + 30 * 86_400));
                assert_eq!(
                    jouer_avec(d, &mut etat, &Action::RemonterPiece, t),
                    Err(Refus::DemandeInvalide)
                );
                let f = &mut etat.flottes[0];
                f.position = p.point;
                f.soute
                    .retain(|o, _| d.liquide(o) || o == "munitions_normale");
                f.vaisseaux[0].degats_pct = 0.0;
                let prendre = Action::RecupererInteret {
                    flotte: 0,
                    numero: p.numero,
                };
                jouer_avec(d, &mut etat, &prendre, t + 60 * essais).unwrap();
                essais += 1;
                assert!(essais < 60, "{planete} {} : trop dur", e.id);
                if etat.points_interet.iter().any(|x| x.numero == p.numero) {
                    // Perdu : le camp est toujours là, et le combat suivant n’est pas le même.
                    continue;
                }
                if e.id == "carcasse" {
                    assert_eq!(etat.stock("chasseur"), 1.0);
                    // Le canon de la carcasse se monte sur le Buggy avec les gestes du jeu, et il roule encore.
                    etat.flottes[0].position = etat.position(d);
                    for (objet, n) in [
                        ("cellule_energie", 1.0),
                        ("veh_combat", 1.0),
                        ("tourelle_normale_1", 1.0),
                        ("munitions_normale", 80.0),
                    ] {
                        let charger = Action::ChargerSoute {
                            flotte: 0,
                            objet: objet.into(),
                            quantite: n,
                            position: None,
                        };
                        jouer_avec(d, &mut etat, &charger, t).unwrap();
                        if n > 1.0 {
                            continue;
                        }
                        let monter = Action::MonterEquipement {
                            flotte: 0,
                            position: 0,
                            objet: objet.into(),
                        };
                        jouer_avec(d, &mut etat, &monter, t).unwrap();
                    }
                    etat.flottes[0].depart_possible(d).unwrap();
                }
                if !e.demande.is_empty() {
                    // Le butin rentre ; il manque encore quelque chose, que les autres butins cherchent.
                    for (o, q) in &e.contenu {
                        assert_eq!(etat.flottes[0].soute.get(o), Some(q), "{o}");
                        etat.ajouter(o, *q);
                    }
                    etat.entrepot
                        .retain(|o, _| e.contenu.contains_key(o) || !e.demande.contains_key(o));
                    let manque = manque(d, &etat);
                    assert!(!manque.is_empty());
                    assert_eq!(crate::butins::besoins(d, &etat), manque);
                    assert_eq!(
                        jouer_avec(d, &mut etat, &Action::RemonterPiece, t),
                        Err(Refus::ObjetAbsent)
                    );
                    manque.iter().for_each(|(o, q)| etat.ajouter(o, *q));
                    jouer_avec(d, &mut etat, &Action::RemonterPiece, t).unwrap();
                    assert!(e.rend.iter().all(|(o, q)| etat.stock(o) >= *q));
                }
                suivre(d, &mut etat, t);
            }
            println!("{planete} : {essais} assauts pour 4 camps et une carcasse");
            assert_eq!(etape(d, &etat).unwrap().saute, "chasseur");
            // D2027 (Preda, 29/12 : « vérifie qu'on obtient bien le moteur dans la quête ») : ce qu'elle a rendu, monté avec les
            // gestes du jeu, fait un Chasseur qui part.
            assert_eq!(etat.stock("moteur_z8"), 1.0);
            let position = etat.hangar.len();
            let objet = "chasseur".to_string();
            jouer_avec(d, &mut etat, &Action::ActiverVaisseau { objet }, t).unwrap();
            let former = Action::FormerFlotte {
                flotte: 1,
                position,
            };
            jouer_avec(d, &mut etat, &former, t).unwrap();
            let quete = d.quetes.quetes.iter().find(|q| q.id == "chasseur").unwrap();
            let rendues: Vec<(String, f64)> =
                quete.etapes.iter().flat_map(|e| e.rend.clone()).collect();
            // Les Bâtiments-Véhicule d'abord : le reste se range dedans.
            let (batiments, contenus): (Vec<_>, Vec<_>) = rendues
                .into_iter()
                .partition(|(o, _)| d.flottes.equipement(o).is_some());
            for (objet, n) in batiments.into_iter().chain(contenus) {
                for _ in 0..n as usize {
                    let charger = Action::ChargerSoute {
                        flotte: 1,
                        objet: objet.clone(),
                        quantite: 1.0,
                        position: None,
                    };
                    jouer_avec(d, &mut etat, &charger, t).unwrap();
                    let monter = Action::MonterEquipement {
                        flotte: 1,
                        position: 0,
                        objet: objet.clone(),
                    };
                    jouer_avec(d, &mut etat, &monter, t).unwrap();
                }
            }
            let chasseur = &etat.flottes[1];
            assert_eq!(chasseur.vaisseaux[0].modele, "chasseur");
            assert!(chasseur.vole(d));
            assert_eq!(chasseur.depart_possible(d), Ok(()), "{planete}");
        }
    }
}
