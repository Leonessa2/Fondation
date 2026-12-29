//! D1616 : les commandes d'un Worker. Trois compagnies lui demandent chacune un produit de ses ateliers : une pièce pour
//! demain, un objet de l'Assembleuse sous deux jours, un objet du Constructeur sous trois jours. Elles paient plus que Sellr,
//! et la plus grosse ajoute un lot. Elles donnent un but à la journée, et changent ce qu'on fabrique.
//!
//! - Elles ne demandent que ce que la base sait faire ce jour-là : ses ateliers, leurs niveaux, son carnet et ses machines.
//!   Leur taille suit la roche que son Excavation sort : on peut les tenir toutes les trois.
//! - Une commande livrée est remplacée au prochain renouvellement, une par jour ; une commande qu'on ne livre pas disparaît à
//!   son terme, sans pénalité.
//! - Elles sont tirées au sort d'après la base et le jour : rien à partager entre les joueurs.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::{Materiau, Refus};
use crate::ateliers;
use crate::chaine;
use crate::commandes_metropoles;
use crate::donnees::{Donnees, RecetteFaconneuse};
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::faconneuse;
use crate::types::{IdBatiment, Ligue};

/// Les règles des commandes du jour (`donnees/production.toml`).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesCommandesJour {
    /// D2043 : au-delà de cette roche par heure, le reste ne compte que pour cette part (en %) dans ce que valent les commandes.
    pub roche_pleine_kg_h: f64,
    pub part_au_dela_pct: f64,
    #[serde(rename = "rang")]
    pub rangs: Vec<RangCommande>,
    /// Les lots que la plus grosse commande ajoute, un au hasard.
    #[serde(rename = "lot")]
    pub lots: Vec<Materiau>,
}

/// Une des commandes de la journée.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct RangCommande {
    /// Le temps qu'on a pour la livrer, en jours (des renouvellements, comme les commandes de la Capitale).
    pub jours: i64,
    /// Les ateliers qui la font, dans l'ordre : le premier que la base a.
    pub ateliers: Vec<IdBatiment>,
    /// Ce qu'elle vaut chez Sellr, par jour et par kilo de roche que l'Excavation sort en une heure.
    pub valeur_tx: f64,
    /// Et jamais plus que cette part de la roche de ces jours-là, de la roche au produit fini.
    pub roche_part_max: f64,
    /// Ce qu'elle paie de plus que Sellr.
    pub prime_pct: f64,
    /// Les compagnies qui passent commande.
    pub clients: Vec<String>,
    /// Elle ajoute un lot.
    #[serde(default)]
    pub lot: bool,
}

/// Une commande.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct CommandeJour {
    /// Son rang dans les règles : un jour, deux jours, trois jours.
    pub rang: usize,
    /// Quand elle disparaît.
    #[ts(type = "number")]
    pub fin: i64,
    pub client: String,
    pub batiment: IdBatiment,
    pub objet: String,
    pub quantite: u32,
    /// Ce qu'elle paie, avant la taxe de la vente.
    #[ts(type = "number")]
    pub prix_tx: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub lot: Option<Materiau>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub livree: bool,
}

/// Les commandes de la base, et le dernier jour où elles ont été renouvelées.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct CommandesJour {
    #[ts(type = "number")]
    pub jour: i64,
    pub liste: Vec<CommandeJour>,
}

impl CommandesJour {
    pub fn vide(&self) -> bool {
        self.liste.is_empty()
    }
}

/// Une base sans robot reçoit les commandes d'une petite Excavation.
const ROCHE_MIN_KG_H: f64 = 50.0;

/// Un nombre au hasard, toujours le même pour la même graine (splitmix64).
fn hasard(graine: u64) -> u64 {
    let mut x = graine.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

fn choisir<'a, T>(liste: &'a [T], graine: &mut u64) -> Option<&'a T> {
    if liste.is_empty() {
        return None;
    }
    *graine = hasard(*graine);
    liste.get((*graine % liste.len() as u64) as usize)
}

/// La roche que l'Excavation de la base sort en une heure (kg) : la taille et le prix des commandes la suivent.
pub(crate) fn roche_h(d: &Donnees, etat: &EtatBase) -> f64 {
    crate::bilan::calculer_avec(d, etat)
        .machines
        .get(&IdBatiment::Foreuse)
        .map_or(0.0, |m| m.capacite_h)
        .min(crate::recherches::sous_sol_kg_h(d, etat))
        .max(ROCHE_MIN_KG_H)
}

/// D2043 : la roche qui compte dans ce que valent les commandes et les prototypes : toute celle d'une petite Excavation, une part
/// seulement de ce qu'une grande sort en plus. Le métier du Worker rapporte alors comme ceux des autres ligues.
pub(crate) fn roche_comptee(d: &Donnees, etat: &EtatBase) -> f64 {
    let r = &d.production.commandes_jour;
    let roche = roche_h(d, etat);
    let pleine = roche.min(r.roche_pleine_kg_h);
    pleine + (roche - pleine) * r.part_au_dela_pct / 100.0
}

/// À la première heure du jour (celle des commandes de la Capitale), les commandes livrées et celles qui sont à leur terme
/// laissent la place à des nouvelles. Seulement en ligue Worker, une fois la prise en main finie.
pub fn publier(d: &Donnees, etat: &mut EtatBase, maintenant: i64) {
    if etat.ligue != Some(Ligue::Worker) || etat.tutoriel < TUTO_LIBRE {
        etat.commandes_jour = CommandesJour::default();
        return;
    }
    let jour = commandes_metropoles::semaine(d, maintenant);
    if etat.commandes_jour.jour == jour && !etat.commandes_jour.vide() {
        return;
    }
    let garde = std::mem::take(&mut etat.commandes_jour.liste)
        .into_iter()
        .filter(|c| !c.livree && c.fin > maintenant)
        .collect();
    let liste = tirer(d, etat, jour, maintenant, garde);
    etat.commandes_jour = CommandesJour { jour, liste };
}

/// D1914 : les commandes du jour à garder pour cette base, quand le jour a changé depuis sa dernière action. Rien sinon. Sans
/// ça, le tirage se refait à chaque lecture, et chaque seconde chez le joueur, jusqu'à sa prochaine action.
pub fn du_jour(d: &Donnees, etat: &EtatBase, maintenant: i64) -> Option<CommandesJour> {
    if etat.ligue != Some(Ligue::Worker)
        || etat.tutoriel < TUTO_LIBRE
        || etat.commandes_jour.jour == commandes_metropoles::semaine(d, maintenant)
    {
        return None;
    }
    let mut e = etat.clone();
    crate::temps::avancer_avec(d, &mut e, maintenant);
    (!e.commandes_jour.vide()).then_some(e.commandes_jour)
}

/// D1914 : la base sans ce qu'elle sait de sa planète (couvées, bastions, hordes, journal…), que les ateliers ne regardent pas :
/// le tirage essaie des centaines de recettes, chacune sur une copie de la base.
fn sans_la_planete(etat: &EtatBase) -> EtatBase {
    let mut e = etat.clone();
    e.couvees.clear();
    e.bastions.clear();
    e.hordes.clear();
    e.contremesures_etat.clear();
    e.vivres.clear();
    e.journal.clear();
    e.activite.clear();
    e.combats.clear();
    e
}

fn tirer(
    d: &Donnees,
    etat: &EtatBase,
    jour: i64,
    maintenant: i64,
    mut liste: Vec<CommandeJour>,
) -> Vec<CommandeJour> {
    let r = &d.production.commandes_jour;
    let mut graine = hasard(jour as u64 ^ (u64::from(etat.emplacement) << 32));
    for octet in etat.planete.bytes() {
        graine = hasard(graine ^ u64::from(octet));
    }
    let roche_h = roche_h(d, etat);
    let comptee = roche_comptee(d, etat);
    let etat = &sans_la_planete(etat);
    for (i, rang) in r.rangs.iter().enumerate() {
        if liste.iter().any(|c| c.rang == i) {
            continue;
        }
        // Le premier atelier de la base qui a de quoi répondre.
        let tiree = rang.ateliers.iter().find_map(|&b| {
            let valeur = comptee * rang.valeur_tx * rang.jours as f64;
            let roche_max = 24.0 * roche_h * rang.roche_part_max * rang.jours as f64;
            let mut possibles: BTreeMap<String, (u32, f64)> = BTreeMap::new();
            // Un seul objet trop gros, ou un objet déjà commandé : écarté tout de suite (D1914).
            let utile = |x: &RecetteFaconneuse| {
                !liste.iter().any(|c| c.objet == x.sortie)
                    && d.valeur(&x.sortie).is_some_and(|prix| {
                        let par_lot = prix * x.quantite;
                        (valeur / par_lot).round().max(1.0) * par_lot <= valeur * 1.5
                    })
            };
            for x in faisables(d, etat, b, maintenant, utile) {
                let Some(prix) = d.valeur(&x.sortie) else {
                    continue;
                };
                let par_lot = prix * x.quantite;
                let mut lots = (valeur / par_lot).round().max(1.0);
                // Plusieurs recettes pour le même objet (deux métaux) : la plus grosse commande.
                let deja = possibles.get(&x.sortie).map_or(0, |p| p.0);
                // Moins, si la roche d'une journée n'y suffit pas ; pas du tout si la commande devient trop petite.
                loop {
                    let quantite = (lots * x.quantite) as u32;
                    if lots * par_lot < valeur * 0.5 || quantite <= deja {
                        break;
                    }
                    let Some(roche) = chaine::roche_kg(d, etat, b, &x, lots) else {
                        break;
                    };
                    if roche <= roche_max {
                        possibles.insert(x.sortie.clone(), (quantite, prix));
                        break;
                    }
                    lots = (lots * roche_max / roche).floor().min(lots - 1.0);
                    if lots < 1.0 {
                        break;
                    }
                }
            }
            let possibles: Vec<(String, (u32, f64))> = possibles.into_iter().collect();
            let (objet, (quantite, prix)) = choisir(&possibles, &mut graine)?.clone();
            let lot = rang.lot.then(|| choisir(&r.lots, &mut graine).cloned());
            Some(CommandeJour {
                rang: i,
                fin: commandes_metropoles::debut(d, jour + rang.jours),
                client: choisir(&rang.clients, &mut graine)?.clone(),
                batiment: b,
                objet,
                quantite,
                prix_tx: (f64::from(quantite) * prix * (1.0 + rang.prime_pct / 100.0)).round()
                    as i64,
                lot: lot.flatten(),
                livree: false,
            })
        });
        liste.extend(tiree);
    }
    liste.sort_by_key(|c| c.rang);
    liste
}

/// Ce que cet atelier sait faire d'utile dans cette base ; à la Façonneuse, les pièces du carnet, et celles dont elle a les machines.
fn faisables(
    d: &Donnees,
    etat: &EtatBase,
    b: IdBatiment,
    maintenant: i64,
    utile: impl Fn(&RecetteFaconneuse) -> bool,
) -> Vec<RecetteFaconneuse> {
    if !etat.connecte(b) {
        return Vec::new();
    }
    if b != IdBatiment::Faconneuse {
        return ateliers::recettes(d, b)
            .iter()
            .filter(|r| utile(r) && ateliers::permis(d, etat, b, &r.id, maintenant).is_ok())
            .cloned()
            .collect();
    }
    d.faconneuse_lignes
        .piece
        .iter()
        .flat_map(|p| faconneuse::fiches_piece(d, etat, p))
        .filter(utile)
        .collect()
}

/// Une compagnie paie : la taxe de la Métropole, celle des Superviseurs et les prêts sont retirés.
pub(crate) fn encaisser(d: &Donnees, etat: &mut EtatBase, prix_tx: i64, maintenant: i64) {
    let superviseurs = crate::comptoir::taxe_superviseurs(etat, prix_tx);
    let taxe = prix_tx * d.metropole.regles.taxe_pct / 100;
    let net = prix_tx - taxe - superviseurs;
    etat.tx += crate::prets::sur_vente(d, etat, net, maintenant);
    let planete = etat.planete.clone();
    crate::parlement::verser(etat, &planete, superviseurs + taxe);
}

/// Livre la commande de cet objet avec ce que l'Entrepôt a : le prix (taxe et prêts retirés), et le lot.
pub fn livrer(d: &Donnees, etat: &mut EtatBase, objet: &str, maintenant: i64) -> Result<(), Refus> {
    let i = etat
        .commandes_jour
        .liste
        .iter()
        .position(|c| !c.livree && c.objet == objet)
        .ok_or(Refus::DemandeInvalide)?;
    let c = etat.commandes_jour.liste[i].clone();
    let q = f64::from(c.quantite);
    if etat.stock(&c.objet) < q - 1e-6 {
        return Err(Refus::MateriauxInsuffisants);
    }
    etat.ajouter(&c.objet, -q);
    encaisser(d, etat, c.prix_tx, maintenant);
    if let Some(lot) = &c.lot {
        etat.ajouter(&lot.objet, lot.quantite);
    }
    etat.commandes_jour.liste[i].livree = true;
    // D1618 : si un atelier attendait ces pièces, elles se refont ; files pleines, sa page le propose.
    let _ = crate::chaine::completer(d, etat, maintenant);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{jouer, Action};
    use crate::ateliers::tests::chaine;
    use crate::donnees::donnees;
    use crate::temps;

    const JOUR: i64 = 86_400;

    /// Un Worker équipé : toutes les machines de la Façonneuse et tous les moules, deux plans seulement au carnet.
    fn equipe() -> EtatBase {
        let d = donnees();
        let mut etat = chaine(&[]);
        for m in &d.faconneuse_lignes.machine {
            etat.ajouter(&format!("machine_{}", m.id), 12.0);
        }
        for m in &d.faconneuse_lignes.moule {
            etat.ajouter(&format!("moule_{}", m.id), 1.0);
        }
        etat
    }

    /// Trois commandes à la fois, à la portée de la base, mieux payées que chez Sellr, chacune à son rythme.
    #[test]
    fn trois_commandes_a_la_fois() {
        let d = donnees();
        let mut etat = equipe();
        let mut objets = std::collections::BTreeSet::new();
        for jour in 1..=30 {
            temps::avancer(&mut etat, jour * JOUR);
            let liste = etat.commandes_jour.liste.clone();
            assert_eq!(liste.len(), 3, "jour {jour} : {liste:?}");
            for c in &liste {
                let sellr = d.valeur(&c.objet).unwrap() * f64::from(c.quantite);
                assert!(c.prix_tx as f64 > sellr * 1.3, "{c:?}");
                assert!(
                    d.metropole.articles.iter().any(|a| a.compagnie == c.client),
                    "{c:?}"
                );
                // D1798 : jamais un objet que seule la casse estime, au quart de son prix neuf.
                assert!(
                    d.valeur(&c.objet) != d.rachat(&c.objet, "recyclage"),
                    "{c:?}"
                );
                objets.insert(c.objet.clone());
            }
            assert!(liste[2].lot.is_some());
            for (c, jours) in liste.iter().zip([1, 2, 3]) {
                assert!(
                    c.fin > jour * JOUR && c.fin <= (jour + jours) * JOUR,
                    "{c:?}"
                );
            }
            // Rien ne change dans la journée.
            temps::avancer(&mut etat, jour * JOUR + 3600);
            assert_eq!(etat.commandes_jour.liste, liste);
        }
        assert!(objets.len() >= 15, "de la variété : {objets:?}");
        for lot in &d.production.commandes_jour.lots {
            assert!(d.objet(&lot.objet).is_some(), "{lot:?}");
        }
    }

    /// D1914 : gardées d'avance, elles sont celles que la prochaine action aurait tirées, et rien d'autre ne change.
    #[test]
    fn gardees_d_avance() {
        let d = donnees();
        let mut etat = equipe();
        temps::avancer(&mut etat, JOUR);
        assert!(du_jour(d, &etat, JOUR + 3600).is_none(), "le même jour");
        let demain = 2 * JOUR + 3600;
        let garde = du_jour(d, &etat, demain).expect("le jour a changé");
        let mut avec = etat.clone();
        avec.commandes_jour = garde.clone();
        assert!(du_jour(d, &avec, demain).is_none(), "une seule fois");
        temps::avancer(&mut etat, demain);
        temps::avancer(&mut avec, demain);
        assert_eq!(etat.commandes_jour, garde);
        assert_eq!(
            serde_json::to_string(&etat).unwrap(),
            serde_json::to_string(&avec).unwrap()
        );
    }

    /// Livrer prend les objets, paie, ajoute le lot, et ne se fait qu'une fois. Les autres ligues n'en ont pas.
    #[test]
    fn livrer_une_commande() {
        let mut etat = equipe();
        temps::avancer(&mut etat, JOUR);
        let c = etat.commandes_jour.liste[2].clone();
        let livrer = Action::LivrerCommandeJour {
            objet: c.objet.clone(),
        };
        assert_eq!(
            jouer(&mut etat, &livrer, JOUR),
            Err(Refus::MateriauxInsuffisants)
        );
        let avant = etat.stock(&c.objet);
        etat.ajouter(&c.objet, f64::from(c.quantite));
        let lot = c.lot.unwrap();
        let (tx, eu) = (etat.tx, etat.stock(&lot.objet));
        jouer(&mut etat, &livrer, JOUR).unwrap();
        assert!(etat.tx > tx + c.prix_tx / 2);
        assert!((etat.stock(&c.objet) - avant).abs() < 1e-6 || lot.objet == c.objet);
        assert!(etat.stock(&lot.objet) > eu);
        assert!(jouer(&mut etat, &livrer, JOUR).is_err());
        // Livrée, elle est remplacée dès le lendemain ; celle de deux jours, pas livrée, reste.
        let deux = etat.commandes_jour.liste[1].clone();
        temps::avancer(&mut etat, 2 * JOUR);
        let liste = &etat.commandes_jour.liste;
        assert!(!liste[2].livree && liste[2].fin > c.fin);
        assert!(deux.fin <= 2 * JOUR || liste[1] == deux);

        let mut autre = chaine(&[]);
        temps::avancer(&mut autre, JOUR);
        // Un débutant, trois pièces à sa portée : une pièce et un composite.
        assert_eq!(autre.commandes_jour.liste.len(), 2);
        autre.ligue = Some(Ligue::Raider);
        temps::avancer(&mut autre, 2 * JOUR);
        assert!(autre.commandes_jour.vide());
    }

    /// Relevé (à lancer à la main) : ce que chaque atelier peut se voir demander, son prix et sa roche.
    #[test]
    #[ignore]
    fn releve_des_commandes() {
        let d = donnees();
        let etat = equipe();
        for b in ateliers::ATELIERS {
            let liste = faisables(d, &etat, b, 0, |_| true);
            eprintln!("{b:?} : {}", liste.len());
            for x in liste {
                let prix = d.valeur(&x.sortie).map(|p| p * x.quantite);
                let neuf = crate::recyclage::prix_neuf(d, &x.sortie).map(|p| p * x.quantite);
                eprintln!(
                    "  {} {prix:?} TX, neuf {neuf:?} TX, {:?} kg",
                    x.id,
                    chaine::roche_kg(d, &etat, b, &x, 1.0)
                );
            }
        }
    }
}
