//! Les badges qui tombent tout seuls (D1740 ; Preda, 24/12, D460 : 88 automatiques, 41 de l'équipe d'animation ; D1748,
//! D475 à D477 : 145 automatiques de plus). Un badge est un haut fait (`capitale.rs`). Les automatiques se gagnent de quatre
//! façons :
//! - au moment où le journal note l'événement (`du_journal`, appelé par `journal::noter`) ;
//! - sur un total que la base tient déjà (`a_l_etat`, à chaque écriture du serveur) : sa mesure et ses seuils sont dans
//!   `donnees/capitale.toml`. Un seuil : obtenu ou non. Trois seuils : bronze, argent, or, et le badge change de métal ;
//! - sur un geste du colon, une fois accepté (`de_l_action`, appelé par `actions::jouer_avec`) ;
//! - à l'endroit où le serveur seul le sait (le vote d'une loi, le trésor d'une tempête, Prem's, Légende), ou sur un total
//!   que seules ses tables tiennent (`au_total`).

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Action;
use crate::bourse::{GenreGeste, GesteBourse};
use crate::capitale::{accorder_niveau, FicheHautFait};
use crate::combat::{Camp, Combat};
use crate::donnees::Donnees;
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::flottes::{Flotte, ESCOUADE};
use crate::journal::Evenement;
use crate::tirs::ContreTir;
use crate::types::IdBatiment;

/// Ce qu'un badge compte dans la base.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum MesureBadge {
    Raids,
    Interceptions,
    Vagues,
    Victoires,
    CouvertureH,
    PointsInteret,
    Trouvailles,
    /// Une flotte en escale sur une autre planète.
    Escale,
    /// Une flotte passée par l'Iris.
    Iris,
    Train,
    Pieces,
    /// Les objets différents sortis du Constructeur.
    SortiesConstructeur,
    Gouts,
    /// La part des rations inscrites au livre de recettes (1 : toutes).
    LivreRecettes,
    NiveauCommandement,
    /// Les étoiles de son meilleur programme de l'Assembleuse.
    EtoilesProgramme,
    VentesTx,
    /// Les actions tenues à la Bourse.
    Actions,
    Tx,
    /// Les monnaies étrangères tenues.
    Monnaies,
    /// Les ligues par où il est passé.
    Ligues,
    Reputation,
    /// La part des buts atteints au carnet de colonie (1 : tous).
    Carnet,
    EtoilesLigue,
    /// D1748 : les cadeaux reçus d'autres colons.
    CadeauxRecus,
    /// Les imprévus réglés.
    Imprevus,
    /// Les étoiles de sa meilleure commande spéciale de la semaine.
    EtoilesSpeciale,
    MechaEnPanne,
    /// Les commandes du jour livrées, encore affichées.
    CommandesJour,
    /// Les dividendes de l'historique de la Bourse.
    Dividendes,
    DegatsPct,
    Plateformes,
    /// Ses flottes, si toutes sont en route.
    FlottesDehors,
    /// La plus forte perte d'une action gardée, en % de son prix d'achat.
    PerteActionPct,
    /// Les lignes du casier.
    Infractions,
    /// Tenus par les tables du serveur (`au_total`) : les courses livrées à temps, le civisme, les colis oubliés en gare.
    CoursesLivrees,
    Civisme,
    SecondeMain,
    /// Les combats de sa plus vieille unité encore en vie.
    CombatsUnite,
    /// Sa soute la plus pleine, en %.
    SoutePct,
    /// Les véhicules de sa plus grande flotte.
    VehiculesFlotte,
    /// Les ventes à perte de l'historique de la Bourse.
    VentesAPerte,
    /// Les ventes à moitié plus cher que le prix payé, ou mieux.
    BellesVentes,
    /// Les prêts offerts aux autres colons, à l'historique de la Bourse.
    PretsOfferts,
    /// Les prêts dont l'échéance est passée.
    PretsEnRetard,
    /// La réputation, comptée vers le bas.
    MauvaiseReputation,
    /// Les badges obtenus.
    Badges,
    /// D1749 : le niveau de la Centrale.
    NiveauCentrale,
    /// D2053 : les livraisons de ses trains en tournée.
    LivraisonsTrain,
}

fn part(faits: usize, total: usize) -> f64 {
    if total == 0 {
        0.0
    } else {
        faits as f64 / total as f64
    }
}

/// Les gestes de l'historique de la Bourse qui répondent à la question.
fn gestes(etat: &EtatBase, bon: impl Fn(&GesteBourse) -> bool) -> f64 {
    etat.historique_bourse.iter().filter(|g| bon(g)).count() as f64
}

/// Où en est la base sur une mesure.
pub fn mesurer(d: &Donnees, etat: &EtatBase, mesure: MesureBadge, instant: i64) -> f64 {
    let armes = etat.faits_armes.unwrap_or_default();
    let sauts = || etat.flottes.iter().filter_map(|f| f.saut.as_ref());
    match mesure {
        MesureBadge::Raids => f64::from(armes.raids),
        MesureBadge::Interceptions => f64::from(armes.interceptions),
        MesureBadge::Vagues => f64::from(armes.vagues),
        MesureBadge::Victoires => f64::from(armes.victoires),
        MesureBadge::CouvertureH => etat.couverture_h,
        MesureBadge::PointsInteret => f64::from(etat.points_interet_vus),
        MesureBadge::Trouvailles => f64::from(etat.trouvailles),
        MesureBadge::Escale => sauts()
            .filter(|s| !s.retour && s.arrivee <= instant)
            .count() as f64,
        MesureBadge::Iris => sauts().filter(|s| s.iris).count() as f64,
        MesureBadge::Train => f64::from(u8::from(etat.train.is_some())),
        MesureBadge::Pieces => etat.pieces_fabriquees,
        // Les paliers de fusion sont aussi dans `sorties_faites` : ils ne sortent pas du Constructeur.
        MesureBadge::SortiesConstructeur => {
            let recettes = &d.production.constructeur.recettes;
            let sorties: BTreeSet<&str> = recettes.iter().map(|r| r.sortie.as_str()).collect();
            let faites = |o: &&str| etat.sorties_faites.contains_key(*o);
            sorties.into_iter().filter(faites).count() as f64
        }
        MesureBadge::Gouts => f64::from(etat.cuisine.gouts),
        MesureBadge::LivreRecettes => {
            let au_livre = |id: &String| etat.cuisine.livre.get(id).is_some_and(|v| !v.is_empty());
            let rations = &d.cuisine.rations;
            part(
                rations.iter().filter(|r| au_livre(&r.id)).count(),
                rations.len(),
            )
        }
        MesureBadge::NiveauCommandement => f64::from(etat.niveau(IdBatiment::Commandement)),
        MesureBadge::EtoilesProgramme => crate::programmes::resume(d, etat)
            .values()
            .map(|(_, etoiles)| f64::from(*etoiles))
            .fold(0.0, f64::max),
        MesureBadge::VentesTx => etat.ventes_tx,
        MesureBadge::Actions => etat
            .portefeuille
            .values()
            .map(|p| f64::from(p.nombre))
            .sum(),
        MesureBadge::Tx => etat.tx as f64,
        MesureBadge::Monnaies => etat.devises.values().filter(|n| **n > 0).count() as f64,
        MesureBadge::Ligues => etat.cadeaux_ligue.len() as f64,
        MesureBadge::Reputation => etat.reputation as f64,
        MesureBadge::Carnet => {
            let buts = &d.carnet.buts;
            part(
                buts.iter().filter(|b| etat.carnet.contains(&b.id)).count(),
                buts.len(),
            )
        }
        MesureBadge::EtoilesLigue => f64::from(etat.etoiles_ligue),
        // Les bases d'avant D990 n'ont pas le total.
        MesureBadge::CadeauxRecus => (etat.cadeaux_total as usize).max(etat.cadeaux.len()) as f64,
        MesureBadge::Imprevus => f64::from(etat.incidents.n),
        MesureBadge::EtoilesSpeciale => {
            let etoiles = etat.speciales.liste.iter().map(|s| s.etoiles);
            f64::from(etoiles.max().unwrap_or(0))
        }
        MesureBadge::MechaEnPanne => f64::from(u8::from(
            etat.excavation.mecha.as_ref().is_some_and(|m| m.panne),
        )),
        MesureBadge::CommandesJour => {
            let liste = &etat.commandes_jour.liste;
            liste.iter().filter(|c| c.livree).count() as f64
        }
        MesureBadge::Dividendes => gestes(etat, |g| g.genre == GenreGeste::Dividende),
        // D2006 : toute colonie commence à 99 % de dégâts ; ce n'est pas son colon qui l'a laissée descendre.
        MesureBadge::DegatsPct if etat.tutoriel < TUTO_LIBRE => 0.0,
        MesureBadge::DegatsPct => etat.degats_pct,
        MesureBadge::Plateformes => {
            let tenues = etat.plateformes.iter().filter(|p| p.fin > instant);
            tenues.count() as f64
        }
        MesureBadge::FlottesDehors => {
            let siennes = || etat.flottes.iter().filter(|f| !f.vaisseaux.is_empty());
            if siennes().all(|f| f.en_route(instant)) {
                siennes().count() as f64
            } else {
                0.0
            }
        }
        MesureBadge::PerteActionPct => crate::bourse::pire_perte_pct(d, etat, instant),
        MesureBadge::Infractions => etat.casier.len() as f64,
        MesureBadge::CombatsUnite => {
            let vehicules = etat.flottes.iter().flat_map(|f| &f.vaisseaux);
            let unites = vehicules.filter(|v| v.est_unite(d));
            f64::from(unites.map(|v| v.combats).max().unwrap_or(0))
        }
        // La prise en main donne une flotte déjà chargée.
        MesureBadge::SoutePct if etat.tutoriel < TUTO_LIBRE => 0.0,
        MesureBadge::SoutePct => {
            let pleine = |f: &Flotte| 100.0 * f.fret_kg(d) / f.soute_max_kg(d);
            let flottes = etat.flottes.iter().filter(|f| f.soute_max_kg(d) > 0.0);
            flottes.map(pleine).fold(0.0, f64::max)
        }
        MesureBadge::VehiculesFlotte => {
            let vehicules = |f: &Flotte| f.vaisseaux.iter().filter(|v| !v.est_unite(d)).count();
            etat.flottes.iter().map(vehicules).max().unwrap_or(0) as f64
        }
        MesureBadge::VentesAPerte => gestes(etat, |g| {
            g.genre == GenreGeste::Vente && g.gain_tx.is_some_and(|gain| gain < 0)
        }),
        // Payé 100, vendu 150 : le gain vaut un tiers de ce qui est reçu.
        MesureBadge::BellesVentes => gestes(etat, |g| {
            let gain = g.gain_tx.unwrap_or(0);
            g.genre == GenreGeste::Vente && gain > 0 && gain * 3 >= g.montant_tx
        }),
        MesureBadge::PretsOfferts => gestes(etat, |g| g.genre == GenreGeste::PretOffert),
        MesureBadge::PretsEnRetard => etat.prets.iter().filter(|p| p.penalite).count() as f64,
        MesureBadge::MauvaiseReputation => -(etat.reputation as f64),
        MesureBadge::Badges => etat.hauts_faits.len() as f64,
        MesureBadge::LivraisonsTrain => f64::from(etat.livraisons_train),
        MesureBadge::NiveauCentrale => f64::from(etat.niveau(IdBatiment::Centrale)),
        // La base ne les connaît pas : le serveur les apporte (`au_total`).
        MesureBadge::CoursesLivrees | MesureBadge::Civisme | MesureBadge::SecondeMain => 0.0,
    }
}

/// Le badge de cette fiche n'est pas encore au plus haut : il reste quelque chose à mesurer.
fn a_gagner(etat: &EtatBase, fiche: &FicheHautFait) -> bool {
    let tenu = etat.hauts_faits.iter().find(|h| h.id == fiche.id);
    tenu.is_none_or(|h| h.niveau < fiche.niveau_max())
}

/// Donne le badge de cette fiche, au métal que vaut ce total. Rend vrai s'il y a du nouveau.
fn relever(
    d: &Donnees,
    etat: &mut EtatBase,
    fiche: &FicheHautFait,
    valeur: f64,
    instant: i64,
) -> bool {
    let atteints = fiche.seuils.iter().filter(|s| valeur >= **s).count() as u8;
    atteints > 0 && accorder_niveau(d, etat, &fiche.id, atteints, instant)
}

/// D1748 : vrai si un badge attend encore ce total. Sinon, le serveur n'a pas à le compter.
pub fn attendu(d: &Donnees, etat: &EtatBase, mesure: MesureBadge) -> bool {
    let mut fiches = d.capitale.hauts_faits.iter();
    fiches.any(|f| f.mesure == Some(mesure) && a_gagner(etat, f))
}

/// D1748 : un total que seules les tables du serveur tiennent.
pub fn au_total(d: &Donnees, etat: &mut EtatBase, mesure: MesureBadge, valeur: f64, instant: i64) {
    for fiche in &d.capitale.hauts_faits {
        if fiche.mesure == Some(mesure) && a_gagner(etat, fiche) {
            relever(d, etat, fiche, valeur, instant);
        }
    }
}

/// Décerne les badges dont un seuil est atteint ; rend ceux qui sont nouveaux, ou qui ont changé de métal.
pub fn a_l_etat(d: &Donnees, etat: &mut EtatBase, instant: i64) -> Vec<String> {
    let mut nouveaux = Vec::new();
    for fiche in &d.capitale.hauts_faits {
        let Some(mesure) = fiche.mesure else { continue };
        if !a_gagner(etat, fiche) {
            continue;
        }
        let valeur = mesurer(d, etat, mesure, instant);
        if relever(d, etat, fiche, valeur, instant) {
            nouveaux.push(fiche.id.clone());
        }
    }
    nouveaux
}

/// Les badges que vaut un événement du journal (deux au plus).
pub fn du_journal(etat: &EtatBase, quoi: &Evenement) -> [Option<&'static str>; 2] {
    let si = |vrai: bool, id: &'static str| vrai.then_some(id);
    let un = |id: &'static str| [Some(id), None];
    match quoi {
        // La guerre.
        Evenement::FrappeMenee { issue, .. } => [
            si(issue.interceptes < issue.tires, "accuse_reception"),
            si(issue.tires >= 3 && issue.interceptes == 0, "gros_bisous"),
        ],
        Evenement::FrappeSubie { issue, renfort, .. } => {
            let toute = issue.tires > 0 && issue.interceptes >= issue.tires;
            [si(toute && !renfort, "parapluie"), None]
        }
        Evenement::TrainPille { pille, .. } => [si(*pille, "diligence"), None],
        Evenement::DrapeauxDeposes { n, .. } => [si(*n > 0, "souvenir_de_voyage"), None],
        Evenement::DrapeauVole { .. } => un("ou_est_le_drapeau"),
        // Une autre structure qu'un Superviseur a sa cible (`du_journal_d1748`).
        Evenement::Sabotage {
            etat_pct,
            riposte_pct,
            cible: None,
            ..
        } => [
            si(*etat_pct == 0, "court_circuit"),
            si(*riposte_pct > 0, "souriez"),
        ],
        Evenement::MinePillee { .. } => un("gouter"),
        Evenement::PrimeBastion { .. } => un("debout_la_garde"),
        Evenement::DemiTour { .. } => un("demi_tour"),
        Evenement::Victoire { .. } => un("defile"),
        // L'Essaim et les vers.
        Evenement::Combat {
            ruche_detruite,
            flotte_detruite,
            ..
        } => [
            si(*ruche_detruite, "apiculteur"),
            si(*flotte_detruite && !ruche_detruite, "allergie"),
        ],
        Evenement::RencontreHorde {
            reste,
            flotte_detruite,
            ..
        } => [
            si(*reste == 0 && !flotte_detruite, "priorite_a_droite"),
            si(*flotte_detruite, "pique_nique"),
        ],
        Evenement::VagueArretee { .. } => un("annule"),
        Evenement::NidReveille {
            mission,
            repoussee: true,
            ..
        } => [
            Some("tournee_generale"),
            si(mission.as_deref() == Some("toxine_mere"), "fete_des_meres"),
        ],
        Evenement::PrimeDesinfection { .. } => un("grand_menage"),
        Evenement::VerSeme { .. } => un("il_court_toujours"),
        Evenement::VerAttaque { .. } => un("aperitif"),
        // La route.
        Evenement::FeuEteint { brasier } => [Some("pompier"), si(*brasier, "fin_du_barbecue")],
        Evenement::ColisDepose { .. } => un("chef_de_gare"),
        Evenement::DepannageRecu { .. } => un("panne_seche"),
        Evenement::DepannageMene { .. } => un("depanneur"),
        Evenement::Affamees { .. } => un("regime_sec"),
        Evenement::Poursuite { semee, .. } => [si(*semee, "retroviseur"), si(!semee, "papiers")],
        // L'atelier et le sous-sol.
        Evenement::StockagePresquePlein { batiment, .. } => {
            [si(*batiment == IdBatiment::Entrepot, "grenier_plein"), None]
        }
        Evenement::EtageOuvert { m, .. } => [
            si(*m == 100, "cave_a_vin"),
            si(*m == 1_000, "toucher_le_fond"),
        ],
        Evenement::RechercheFinie { .. } => {
            // D2091 : chaque profondeur une fois, dans la mine de son choix.
            let recherches = &etat.donnees().production.recherche;
            let toutes = recherches.iter().all(|r| {
                etat.recherches
                    .iter()
                    .any(|f| crate::recherches::commune(f) == crate::recherches::commune(&r.id))
            });
            [si(toutes, "rat_de_laboratoire"), None]
        }
        Evenement::DenreesPerimees { .. } => un("date_limite"),
        Evenement::FactureReseau { reseau, coupe, .. } => [
            si(*coupe && reseau == "electricite", "dernier_rappel"),
            None,
        ],
        Evenement::Blackout { .. } => un("qui_a_eteint"),
        // Les affaires.
        Evenement::PretRembourse { preteur, .. } => {
            [si(preteur == "Floresance", "sans_rancune"), None]
        }
        Evenement::LoterieGagnee { rang, .. } => [si(*rang >= 1, "lot_de_consolation"), None],
        Evenement::CasierEfface { .. } => un("page_blanche"),
        // La cité.
        Evenement::CadeauOffert { cadeau, .. } => [
            Some("main_sur_le_coeur"),
            si(cadeau == "poupee_maudite", "avec_le_ticket"),
        ],
        Evenement::CadeauRecu { cadeau, .. } => {
            [si(cadeau == "poupee_maudite", "elle_est_chez_vous"), None]
        }
        Evenement::RationsGarnison { .. } => un("cantinier"),
        Evenement::CivismePlaques { .. } => un("rustine"),
        Evenement::Reinstallee { .. } => un("retour_de_vacances"),
        _ => du_journal_d1748(etat, quoi),
    }
}

/// D1748 (Preda, 25/12, D475 à D477) : la suite de `du_journal`. Le message ne suffit pas à décider Frigo vide, Essuyez vos
/// pieds et Visite guidée (`raids`), ni Sous cloche (`combat::arrivee_vague`).
fn du_journal_d1748(etat: &EtatBase, quoi: &Evenement) -> [Option<&'static str>; 2] {
    let si = |vrai: bool, id: &'static str| vrai.then_some(id);
    let un = |id: &'static str| [Some(id), None];
    match quoi {
        // La guerre.
        Evenement::TirCourt {
            contre: ContreTir::Missiles,
            touches,
            ..
        } => [si(*touches > 0.0, "chasse_aux_mouches"), None],
        Evenement::TirPerdu { .. } => un("a_cote"),
        Evenement::SalveArretee { .. } => un("bien_attrape"),
        Evenement::StructureFrappee { issue, .. } => {
            [si(issue.structure_pct > 0.0, "art_moderne"), None]
        }
        Evenement::RaidRepousse { .. } => un("apres_la_fermeture"),
        Evenement::Reconnaissance { .. } => un("incognito"),
        Evenement::Observee { .. } => un("pot_de_fleurs"),
        Evenement::UnitesMortes { .. } => un("place_gardee"),
        Evenement::EtoileOperation { etoiles, .. } => {
            [si(*etoiles >= 3, "operation_reussie"), None]
        }
        Evenement::CouvertureCombat { repousse, .. } => [si(*repousse, "attention_au_chien"), None],
        Evenement::InterceptionMenee {
            pillard_detruit,
            flotte_detruite,
            repris,
            ..
        } => [
            si(!repris.is_empty(), "service_apres_vol"),
            si(*pillard_detruit && *flotte_detruite, "match_nul"),
        ],
        Evenement::Interceptee { charge, .. } => [si(!charge, "vous_tombez_bien"), None],
        Evenement::PillardEchappe { .. } => un("un_lapin"),
        Evenement::DrapeauxPerdus { n, .. } => [si(*n > 0, "drapeau_a_pied"), None],
        Evenement::MissilesAbattus { .. } => un("lampe_de_salon"),
        Evenement::RaidSubi { base_pct, .. } => [si(*base_pct <= 1e-6, "toit_ouvrant"), None],
        // Chargé, le pillard rentrait déjà : personne n'a été sauvé.
        Evenement::RaidIntercepte {
            pillard_detruit,
            charge,
            ..
        } => [si(*pillard_detruit && !charge, "a_votre_sante"), None],
        Evenement::Poursuivie { .. } => un("clignotant"),
        Evenement::Interception { .. } => un("rien_a_declarer"),
        Evenement::Sabotage {
            cible: Some(cible), ..
        } => [si(cible.starts_with("metropole:"), "travaux_publics"), None],
        Evenement::Ravitaillement { .. } => un("livre_chaud"),
        Evenement::ContremesuresPosees { .. } => un("casque_obligatoire"),
        // L'Essaim.
        Evenement::CouveeFrappee { .. } => un("omelette"),
        Evenement::Eclosion { menace, .. } => [si(*menace, "heureux_evenement"), None],
        Evenement::Nettoyage { manque, .. } => [si(!manque, "ne_pas_deranger"), None],
        Evenement::Desinfection { manque, .. } => [si(*manque, "les_gants"), None],
        // La démonstration de la prise en main ne raye jamais rien : elle ne compte pas.
        Evenement::Vague {
            repoussee,
            degats_pct,
            corrompus,
            ..
        } => {
            let gagnee = *repoussee && etat.tutoriel >= TUTO_LIBRE;
            [
                si(!corrompus.is_empty(), "colocataire"),
                si(gagnee && *degats_pct <= 0.0, "sans_une_rayure")
                    .or(si(gagnee && *degats_pct >= 50.0, "et_la_cuisine")),
            ]
        }
        // La route.
        Evenement::TrainAttaque { pille, .. } => [si(!pille, "controle_des_billets"), None],
        Evenement::ColisPerdu { .. } => un("fragile"),
        Evenement::EauChargee { .. } => un("creme_solaire"),
        Evenement::PriseParLaMaree { .. } => un("gare_sur_la_plage"),
        Evenement::DangerTraverse {
            retard_s,
            degats_pct,
            ..
        } => [si(*retard_s > 0 && *degats_pct > 0.0, "tout_droit"), None],
        Evenement::Bandits { gagne, .. } => [si(!gagne, "detrousse"), None],
        Evenement::Survivants { nombre, .. } => [si(*nombre >= 8, "covoiturage"), None],
        // L'atelier et les affaires.
        Evenement::PremiereSortie { objet } => {
            let kit = crate::kits::lire(etat.donnees(), objet);
            [
                si(kit.is_some_and(|(_, n)| n >= 10), "tout_est_dedans"),
                None,
            ]
        }
        Evenement::PleinAutomatique { .. } => un("gardez_la_monnaie"),
        Evenement::VenteComptoir { .. } => un("marchand_de_sable"),
        Evenement::VenteStation { .. } => un("ouvert_la_nuit"),
        Evenement::AssurancePret { .. } => un("a_demain"),
        Evenement::RemboursementsRecus { .. } => un("les_bons_comptes"),
        // La cité.
        Evenement::InspectionBase {
            saisi, manque_kg, ..
        } => {
            let manque = *manque_kg > 0.0;
            [
                si(saisi.is_empty() && !manque, "rien_a_signaler"),
                si(manque, "sous_le_tapis"),
            ]
        }
        Evenement::DechetsEnleves { .. } => un("jour_des_poubelles"),
        Evenement::FinAideNouveaux { .. } => un("sevre"),
        Evenement::AbandonneeAttaquee {
            flotte_detruite,
            detruite,
            ..
        } => [
            si(*detruite, "avis_d_expulsion"),
            si(*flotte_detruite, "maison_hantee"),
        ],
        Evenement::DepotRecu { .. } => un("beau_caillou"),
        Evenement::DepotRendu { refuse, .. } => [si(*refuse, "le_pull"), None],
        Evenement::Incident {
            id, option, issue, ..
        } => [imprevu(id, option, *issue), None],
        _ => [None, None],
    }
}

/// D1748 : le badge que vaut une réponse à un imprévu (`donnees/incidents.toml` ; l'issue 1 est la mauvaise surprise).
fn imprevu(id: &str, option: &str, issue: usize) -> Option<&'static str> {
    Some(match (id, option, issue) {
        ("mise_a_jour", "reporter", _) => "plus_tard",
        ("inspecteur", "attendre", _) => "prenez_un_ticket",
        ("colporteur", "acheter", 1) => "ni_repris",
        ("drone", "abattre", _) => "c_etait_pour_vous",
        ("orage", "tourner", 1) => "grille_pain",
        ("ville_sans_courant", "encherir", _) => "prix_d_ami",
        ("mineurs", "heberger", _) => "chambre_d_hotes",
        ("oeufs", "vendre", _) => "oeufs_frais",
        ("fichier", "effacer", _) => "vous_ne_saurez_jamais",
        ("benedictrice", "donner", _) => "offrande",
        ("benedictrice", "ouvrir", _) => "confession",
        _ => return None,
    })
}

/// D1748 (D476, D477) : les badges que vaut un geste du colon, une fois accepté : `avant`, sa base avant lui, `apres`, après.
/// Pendant la prise en main, rien que l'on demande de faire ne compte : seulement la passer.
pub fn de_l_action(avant: &EtatBase, apres: &EtatBase, action: &Action) -> Vec<&'static str> {
    let si = |vrai: bool, id: &'static str| if vrai { vec![id] } else { Vec::new() };
    match action {
        Action::Lot { actions } => {
            let tous = actions.iter().map(|a| de_l_action(avant, apres, a));
            tous.flatten().collect()
        }
        Action::PasserTutoriel => si(avant.tutoriel < TUTO_LIBRE, "mode_d_emploi"),
        _ if avant.tutoriel < TUTO_LIBRE => Vec::new(),
        // La route.
        Action::RenommerVaisseau {
            flotte, position, ..
        } => {
            let flotte = apres.flottes.get(*flotte);
            let vehicule = flotte.and_then(|f| f.vaisseaux.get(*position));
            match vehicule.and_then(|v| v.nom.as_deref()) {
                Some(nom) if gerard(nom) => vec!["gerard", "un_autre_gerard"],
                Some(nom) if sans_accent(nom).starts_with("sainte") => vec!["gerard", "sainte"],
                Some(_) => vec!["gerard"],
                None => Vec::new(),
            }
        }
        Action::MonterTourelleTrain { .. } => vec!["compartiment_fumeur"],
        Action::RangerTrain => vec!["dans_le_tiroir"],
        Action::Remorquer { .. } => vec!["au_bout_de_la_corde"],
        Action::JeterObjet { .. } => vec!["du_lest"],
        // La défense.
        Action::ArmerContremesures { actif } => {
            si(!actif && !avant.contremesures_coupees, "moins_de_bruit")
        }
        Action::PoserRadar { .. } => vec!["grandes_oreilles"],
        Action::IntercepterHorde { .. } => vec!["halte"],
        // L'atelier.
        Action::Retrograder { .. } => vec!["un_etage_en_moins"],
        // D2022 : les locations n'existent plus ; leurs deux badges se gagnent avec le matériel qui les remplace.
        Action::Rechercher { acheter: true, .. } => vec!["la_pause"],
        Action::DesactiverVaisseau { .. } => vec!["rendu_propre"],
        Action::ChangerChassis { .. } => vec!["nouveau_costume"],
        Action::AbandonnerPreparation { .. } => vec!["bientot"],
        Action::DesinstallerBatiment { .. } => vec!["dans_le_carton"],
        Action::AffecterMaintenance { .. } => vec!["au_balai"],
        Action::QuitterChantier { .. } => vec!["cinq_heures_pile"],
        Action::SauvegarderPlan { .. } => vec!["plan_b"],
        // Les affaires.
        Action::EmprunterFloresance { .. } => vec!["avec_le_sourire"],
        Action::CommanderPanier { articles, .. } => {
            let objets: BTreeSet<&str> = articles.iter().map(|a| a.objet.as_str()).collect();
            let mut badges = si(objets.len() >= 5, "juste_une_vis");
            badges.extend(si(objets.contains(ESCOUADE), "pour_l_imperatrice"));
            badges
        }
        Action::Acheter { objet, .. } => si(objet == ESCOUADE, "pour_l_imperatrice"),
        // D1749 : le culte et la mécanique.
        Action::ReparerVehicules { flotte } => {
            let detruits = |e: &EtatBase| {
                let vehicules = e.flottes.get(*flotte).map(|f| f.vaisseaux.iter());
                let detruits = vehicules
                    .into_iter()
                    .flatten()
                    .filter(|v| v.degats_pct >= 100.0);
                detruits.count()
            };
            si(detruits(apres) < detruits(avant), "miracle")
        }
        Action::CommanderRepair { .. } => vec!["trois_gouttes"],
        Action::ContribuerChantier { tx, .. } => si(*tx > 0, "indulgence"),
        Action::RavitaillerBastionTrain { .. } => vec!["procession"],
        Action::Vider { .. } => vec!["encens"],
        Action::Fusionner { .. } => vec!["relique"],
        Action::AmeliorerEquipement {
            flotte,
            position,
            equipement,
        } if equipement == ARME => {
            let flotte = apres.flottes.get(*flotte);
            let vehicule = flotte.and_then(|f| f.vaisseaux.get(*position));
            let niveau = vehicule.map(|v| v.niveau(apres.donnees(), equipement));
            si(niveau.is_some_and(|n| n >= 30), "on_ne_juge_pas")
        }
        Action::PoserOrdre { .. } => si(
            apres.ordres_bourse.len() > avant.ordres_bourse.len(),
            "a_la_peche",
        ),
        Action::AbonnerReseau { .. } => vec!["page_214"],
        // Les fermes et les dépôts se servent du même geste.
        Action::AcheterMine { mine, .. } => si(mine.starts_with("mine_"), "roche_d_origine"),
        // La cité.
        Action::LivrerBesoin { .. } => vec!["cedez_le_passage"],
        Action::ContratSecurite { .. } => vec!["haute_surveillance"],
        Action::RejoindreLigue { .. } => si(avant.ligue.is_some(), "la_veste"),
        Action::ChoisirMetropole { .. } => si(apres.metropole != avant.metropole, "la_preferee"),
        _ => Vec::new(),
    }
}

/// L'emplacement des armes d'un véhicule.
const ARME: &str = "veh_combat";

/// Un texte en minuscules, sans accents, à l'apostrophe droite et aux espaces simples.
fn sans_accent(texte: &str) -> String {
    let lettre = |c: char| match c {
        'à' | 'â' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'î' | 'ï' => 'i',
        'ô' | 'ö' => 'o',
        'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        '’' => '\'',
        c => c,
    };
    // Un accent peut aussi être une lettre à part, après la sienne.
    let accent = |c: &char| !('\u{300}'..='\u{36f}').contains(c);
    let minuscules = texte.to_lowercase();
    let lettres: String = minuscules.chars().filter(accent).map(lettre).collect();
    lettres.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Un véhicule nommé Gérard, avec ou sans accent.
fn gerard(nom: &str) -> bool {
    sans_accent(nom) == "gerard"
}

/// D1749 (D480) : les badges que vaut un message du Canal Radio, une fois envoyé.
pub fn au_canal_radio(texte: &str) -> Vec<&'static str> {
    let dit = sans_accent(texte);
    let cas = [
        (dit.contains("gloire a l'imperatrice"), "gloire"),
        (dit.contains("ni couronne ni essaim"), "resistant"),
        (texte.chars().count() == 200, "tirade"),
    ];
    cas.into_iter()
        .filter(|(vrai, _)| *vrai)
        .map(|(_, id)| id)
        .collect()
}

/// D1749 (D480) : les badges que vaut un combat du colon, dans ce camp. Appelée une fois par combat (`combat::garder`).
pub fn au_combat(d: &Donnees, etat: &mut EtatBase, combat: &Combat, camp: Camp) {
    // La démonstration de la prise en main ne compte pas.
    if etat.tutoriel < TUTO_LIBRE || combat.defense.as_ref().is_some_and(|x| x.tutoriel) {
        return;
    }
    const UNE_HEURE_S: i64 = 3_600;
    let instant = combat.instant;
    let gagne = crate::faits::gagne(combat, camp);
    let attaque = camp == Camp::Assaillant;
    // Une ruche, une base et ses tourelles ne sont pas des combattants.
    let combattants = |c: Camp| {
        let siens = combat
            .unites
            .iter()
            .zip(0..)
            .filter(move |(u, _)| u.camp == c);
        siens.filter(|(u, _)| !matches!(u.genre.as_str(), "ruche" | "bat" | "tour"))
    };
    let adverse = if attaque {
        Camp::Defenseur
    } else {
        Camp::Assaillant
    };
    let (siens, ennemis) = (combattants(camp).count(), combattants(adverse).count());
    let fin = combat.sante.last();
    let a_terre = |rang: usize| fin.and_then(|s| s.get(rang)).is_some_and(|&h| h <= 1e-9);
    let betes = combattants(adverse)
        .filter(|(u, rang)| !matches!(u.genre.as_str(), "tank" | "garde") && a_terre(*rang))
        .count();
    let raid = combat.raid.as_ref().filter(|_| attaque);
    let perce = raid.is_some_and(|r| {
        let pv = r.bouclier.map_or(0.0, |(pv, _)| pv);
        pv > 0.0 && r.bouclier_pct >= pv - 1e-6
    });
    let ruche = attaque && combat.ruche_detruite;
    let cargo = combattants(camp).any(|(u, _)| u.modele.as_deref() == Some("cargo"));
    let sans_tourelle = combat
        .defense
        .as_ref()
        .is_some_and(|x| x.repoussee && x.tourelles == 0);
    let prime = combat.interception.as_ref().is_some_and(|i| i.prime_tx > 0);
    let revanche = etat
        .derniere_defaite
        .is_some_and(|t| (0..=UNE_HEURE_S).contains(&(instant - t)));
    // Le vent, la pluie ou des fumées ne suffisent pas.
    let couvert =
        |m: &crate::dangers::Meteo| matches!(m.sorte.as_str(), "tempete" | "brouillard" | "neige");
    let couvert = combat.meteo.as_ref().is_some_and(couvert);
    let printemps = crate::saisons::saison(instant) == crate::saisons::Saison::Printemps;
    let cas = [
        (perce, "frappez"),
        (raid.is_some_and(|r| r.tombee), "pas_de_quartier"),
        (attaque && prime, "mercenaire"),
        (betes >= 25, "vue_degagee"),
        (gagne && siens > 0 && ennemis >= 5 * siens, "et_alors"),
        (gagne && crate::heure::jour_semaine(instant) == 0, "maman"),
        (gagne && revanche, "tete_baissee"),
        (gagne && couvert, "vous_avez_du_feu"),
        (gagne && cargo, "il_ne_mord_pas"),
        (sans_tourelle, "pointure"),
        (ruche && printemps, "taille_de_printemps"),
        (ruche && siens == 1, "solo"),
        (ruche && combat.niveau >= 25, "au_dessus"),
    ];
    for (_, id) in cas.into_iter().filter(|(vrai, _)| *vrai) {
        crate::capitale::accorder(d, etat, id, instant);
    }
    if crate::faits::perdu(combat, camp) {
        etat.derniere_defaite = Some(instant);
    }
}

/// D1748 : Le bouquet final, une salve qui part un 14 juillet à Paris (`reel` : l'heure réelle, en secondes).
pub fn a_la_salve(d: &Donnees, etat: &mut EtatBase, reel: i64, instant: i64) {
    if crate::heure::mois_et_jour(reel) == (7, 14) {
        crate::capitale::accorder(d, etat, "bouquet_final", instant);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capitale::{accorder, hauts_faits_auto, retirer, Compteurs, HautFait};
    use crate::donnees::donnees;
    use crate::journal::noter;

    fn niveau(etat: &EtatBase, id: &str) -> Option<u8> {
        let tenu: Vec<&HautFait> = etat.hauts_faits.iter().filter(|h| h.id == id).collect();
        assert!(tenu.len() <= 1, "{id} : un seul badge");
        tenu.first().map(|h| h.niveau)
    }

    /// Le catalogue de Preda : 267 automatiques (D1740, D1748, D1749) et 52 de l'équipe, 20 à trois métaux, 35 cachés.
    #[test]
    fn le_catalogue_des_badges_est_complet() {
        let fiches = &donnees().capitale.hauts_faits;
        let ids: BTreeSet<&str> = fiches.iter().map(|f| f.id.as_str()).collect();
        assert_eq!((fiches.len(), ids.len()), (319, 319));
        assert_eq!(fiches.iter().filter(|f| f.equipe).count(), 52);
        assert_eq!(fiches.iter().filter(|f| f.seuils.len() == 3).count(), 20);
        assert_eq!(fiches.iter().filter(|f| f.cache).count(), 35);
        for f in fiches {
            assert_eq!(f.mesure.is_some(), !f.seuils.is_empty(), "{}", f.id);
            assert!(matches!(f.seuils.len(), 0 | 1 | 3), "{}", f.id);
            assert!(f.seuils.windows(2).all(|s| s[0] < s[1]), "{}", f.id);
            assert!(!(f.equipe && (f.auto || f.cache)), "{}", f.id);
        }
    }

    #[test]
    fn un_badge_a_paliers_change_de_metal_sans_se_dedoubler() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.trouvailles = 24;
        assert!(a_l_etat(d, &mut etat, 10).is_empty());
        etat.trouvailles = 25;
        assert_eq!(a_l_etat(d, &mut etat, 20), ["ca_peut_servir"]);
        assert_eq!(niveau(&etat, "ca_peut_servir"), Some(1));
        assert!(a_l_etat(d, &mut etat, 30).is_empty());
        // De bronze à or d'un coup.
        etat.trouvailles = 400;
        assert_eq!(a_l_etat(d, &mut etat, 40), ["ca_peut_servir"]);
        assert_eq!(niveau(&etat, "ca_peut_servir"), Some(3));
        assert_eq!(etat.hauts_faits.len(), 1);
        let annonces: Vec<u8> = etat
            .journal
            .iter()
            .filter_map(|m| match &m.quoi {
                Evenement::HautFait { niveau, .. } => Some(*niveau),
                _ => None,
            })
            .collect();
        assert_eq!(annonces, [1, 3]);
        // Un total qui redescend ne reprend rien.
        etat.trouvailles = 0;
        assert!(a_l_etat(d, &mut etat, 50).is_empty());
        assert_eq!(niveau(&etat, "ca_peut_servir"), Some(3));
    }

    #[test]
    fn l_equipe_donne_un_metal_et_peut_reprendre_un_badge() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        assert!(accorder_niveau(d, &mut etat, "videur", 2, 10));
        assert!(!accorder_niveau(d, &mut etat, "videur", 1, 20));
        assert_eq!(niveau(&etat, "videur"), Some(2));
        // Sans métal : le niveau demandé ne compte pas.
        assert!(accorder_niveau(d, &mut etat, "melon", 3, 30));
        assert_eq!(niveau(&etat, "melon"), Some(0));
        assert!(!accorder(d, &mut etat, "inconnu", 40));
        assert!(retirer(&mut etat, "melon"));
        assert!(!retirer(&mut etat, "melon"));
        assert_eq!(etat.hauts_faits.len(), 1);
    }

    /// Chaque événement donne son badge, et tous ces badges sont au catalogue.
    #[test]
    fn les_evenements_du_journal_donnent_leurs_badges() {
        let d = donnees();
        let sabotage = |etat_pct, riposte_pct, cible: Option<&str>| Evenement::Sabotage {
            flotte: 0,
            superviseur: 0,
            etat_pct,
            riposte_pct,
            cible: cible.map(str::to_string),
        };
        let nid = |mission: &str, repoussee| Evenement::NidReveille {
            mission: Some(mission.into()),
            bastion: None,
            repoussee,
        };
        let facture = |reseau: &str, coupe| Evenement::FactureReseau {
            reseau: reseau.into(),
            conso: 0.0,
            cout_tx: 0,
            rendu_tx: 0,
            avance_tx: 0,
            coupe,
            fin: false,
        };
        let etage = |m| Evenement::EtageOuvert {
            m,
            reste: Default::default(),
        };
        let plein = |batiment| Evenement::StockagePresquePlein {
            batiment,
            pct: 91.0,
        };
        let cadeau = |c: &str| Evenement::CadeauRecu {
            cadeau: c.into(),
            de: "Vera".into(),
        };
        let pret = |p: &str| Evenement::PretRembourse {
            preteur: p.into(),
            capital_tx: 1,
        };
        let train = |pille| Evenement::TrainPille {
            flotte: 0,
            logistic: "Vera".into(),
            pille,
            pille_kg: 0.0,
            flotte_detruite: false,
        };
        let cas: Vec<(Evenement, &[&str])> = vec![
            (sabotage(0, 0, None), &["court_circuit"]),
            (sabotage(0, 12, None), &["court_circuit", "souriez"]),
            (sabotage(40, 0, None), &[]),
            (
                sabotage(0, 12, Some("metropole:teide_1")),
                &["travaux_publics"],
            ),
            (sabotage(0, 12, Some("capitale")), &[]),
            (nid("toxine_dose", true), &["tournee_generale"]),
            (
                nid("toxine_mere", true),
                &["tournee_generale", "fete_des_meres"],
            ),
            (nid("toxine_mere", false), &[]),
            (facture("electricite", true), &["dernier_rappel"]),
            (facture("eau", true), &[]),
            (facture("electricite", false), &[]),
            (etage(100), &["cave_a_vin"]),
            (etage(200), &[]),
            (etage(1_000), &["toucher_le_fond"]),
            (plein(IdBatiment::Entrepot), &["grenier_plein"]),
            (plein(IdBatiment::Foreuse), &[]),
            (cadeau("poupee_maudite"), &["elle_est_chez_vous"]),
            (cadeau("chaton"), &[]),
            (pret("Floresance"), &["sans_rancune"]),
            (pret("Vera"), &[]),
            (train(true), &["diligence"]),
            (train(false), &[]),
            (Evenement::LoterieGagnee { rang: 0, tx: 1 }, &[]),
            (
                Evenement::LoterieGagnee { rang: 2, tx: 1 },
                &["lot_de_consolation"],
            ),
            (Evenement::VerSeme { flotte: 0 }, &["il_court_toujours"]),
            (Evenement::VerAttaque { flotte: 0 }, &["aperitif"]),
            (Evenement::VagueArretee { ruche: 0 }, &["annule"]),
            (Evenement::Equipage, &[]),
        ];
        for (quoi, attendus) in cas {
            let mut etat = EtatBase::neuve(0);
            let nom = format!("{quoi:?}");
            noter(&mut etat, 10, quoi);
            let obtenus: Vec<&str> = etat.hauts_faits.iter().map(|h| h.id.as_str()).collect();
            assert_eq!(obtenus, attendus, "{nom}");
        }
        // Rien ne se perd en route : chaque badge nommé dans `du_journal`, et après, existe.
        const AUTRES: [&str; 20] = [
            "electricite",
            "toxine_mere",
            "poupee_maudite",
            "Floresance",
            "metropole:",
            "mine_",
            "",
            " ",
            "gloire a l'imperatrice",
            "ni couronne ni essaim",
            "veh_combat",
            "cargo",
            "tank",
            "garde",
            "ruche",
            "bat",
            "tour",
            "tempete",
            "brouillard",
            "neige",
        ];
        let source = include_str!("badges.rs");
        let regles = source
            .split("pub fn du_journal")
            .nth(1)
            .and_then(|s| s.split("#[cfg(test)]").next())
            .unwrap();
        let imprevu = |s: &str| {
            let mut imprevus = d.incidents.incident.iter();
            imprevus.any(|i| i.id == s || i.option.iter().any(|o| o.id == s))
        };
        let nommes: BTreeSet<&str> = regles
            .split('"')
            .skip(1)
            .step_by(2)
            .filter(|s| !AUTRES.contains(s))
            .filter(|s| !imprevu(s))
            .collect();
        assert_eq!(nommes.len(), 41 + 55 + 38 + 28, "{nommes:?}");
        for id in nommes {
            let fiche = d.capitale.hauts_faits.iter().find(|f| f.id == id);
            assert!(fiche.is_some_and(|f| f.auto), "{id}");
        }
    }

    /// D1748 : les événements des quatre-vingts nouveaux, et ce qui ne suffit pas à les donner.
    #[test]
    fn les_nouveaux_evenements_donnent_leurs_badges() {
        use crate::frappes::IssueFrappe;
        use Evenement as E;
        let nom = || "Vera".to_string();
        let court = |contre, touches| E::TirCourt {
            contre,
            nom: nom(),
            n: 2,
            generation: 1,
            touches,
            reste: 0.0,
            tx: 0,
        };
        let structure = |structure_pct| E::StructureFrappee {
            planete: "aliare".into(),
            structure: "capitale".into(),
            issue: IssueFrappe {
                structure_pct,
                ..Default::default()
            },
        };
        let etoile = |etoiles| E::EtoileOperation { etoiles, tx: 0 };
        let couverture = |repousse| E::CouvertureCombat {
            flotte: 0,
            base: nom(),
            attaquant: nom(),
            repousse,
            flotte_detruite: false,
        };
        let interception = |pillard_detruit, flotte_detruite, kg: f64| E::InterceptionMenee {
            flotte: 0,
            pillard: nom(),
            pillard_detruit,
            flotte_detruite,
            prime_tx: 0,
            prime_ligue_tx: 0,
            soin_ligue_tx: 0,
            repris: (kg > 0.0)
                .then(|| ("ferrite".to_string(), kg))
                .into_iter()
                .collect(),
            charge: kg > 0.0,
        };
        let interceptee = |charge| E::Interceptee {
            flotte: 0,
            intercepteur: nom(),
            cible: nom(),
            flotte_detruite: false,
            charge,
        };
        let eclosion = |menace| E::Eclosion {
            point: [0.0, 0.0],
            menace,
        };
        let nettoyage = |manque| E::Nettoyage {
            flotte: 0,
            bastion: 0,
            manque,
        };
        let vague = |repoussee, degats_pct, pris: &[IdBatiment]| E::Vague {
            repoussee,
            degats_pct,
            corrompus: pris.to_vec(),
            biomasse_kg: 0.0,
        };
        let horde = |reste, flotte_detruite| E::RencontreHorde {
            flotte: 0,
            elle_attaque: true,
            tuees: 1,
            reste,
            flotte_detruite,
            biomasse_kg: 0.0,
            maraude: false,
        };
        let train = |pille| E::TrainAttaque {
            pilleur: nom(),
            pille,
            flotte_detruite: false,
        };
        let danger = |retard_s, degats_pct| E::DangerTraverse {
            flotte: 0,
            sorte: "vers".into(),
            retard_s,
            degats_pct,
        };
        let bandits = |gagne| E::Bandits {
            flotte: 0,
            niveau: 1,
            gagne,
        };
        let survivants = |nombre| E::Survivants {
            nombre,
            prime_tx: 0,
        };
        let sortie = |objet: &str| E::PremiereSortie {
            objet: objet.into(),
        };
        let inspection = |saisi: &[(&str, f64)], manque_kg| E::InspectionBase {
            saisi: saisi.iter().map(|(o, q)| (o.to_string(), *q)).collect(),
            manque_kg,
            amende_tx: 0,
        };
        let abandonnee = |detruite, flotte_detruite| E::AbandonneeAttaquee {
            flotte: 0,
            cible: nom(),
            base_pct: 0.0,
            pille_kg: 0.0,
            flotte_detruite,
            detruite,
            debris_kg: 0.0,
        };
        let rendu = |refuse| E::DepotRendu {
            par: nom(),
            kg: 1.0,
            refuse,
        };
        let poursuite = |semee| E::Poursuite {
            flotte: 0,
            semee,
            saisi: Default::default(),
            amende_tx: 0,
        };
        let imprevu = |id: &str, option: &str, issue| {
            let incidents = &donnees().incidents.incident;
            let fiche = incidents.iter().find(|i| i.id == id).expect(id);
            let reponse = fiche.option.iter().find(|o| o.id == option).expect(option);
            assert!(issue < reponse.issue.len(), "{id} {option} {issue}");
            E::Incident {
                id: id.into(),
                option: option.into(),
                issue,
                tx: 0,
            }
        };
        let combat = |ruche_detruite, flotte_detruite| E::Combat {
            flotte: 0,
            ruche: 0,
            ruche_detruite,
            flotte_detruite,
        };
        let offert = |cadeau: &str| E::CadeauOffert {
            cadeau: cadeau.into(),
            a: nom(),
        };
        let subi = |base_pct| E::RaidSubi {
            attaquant: nom(),
            base_pct,
            pille_kg: 0.0,
            debris_kg: 0.0,
        };
        let sauve = |pillard_detruit, charge| E::RaidIntercepte {
            intercepteur: nom(),
            pillard: nom(),
            pillard_detruit,
            charge,
        };
        let desinfection = |manque| E::Desinfection {
            flotte: 0,
            structure: "capitale".into(),
            manque,
            enleve_pct: 0.0,
            reste_pct: 0.0,
        };
        let kit = |n| crate::kits::objet(&donnees().production.fusionneur.kits.kits[0].id, n);
        let cas: Vec<(Evenement, &[&str])> = vec![
            (court(ContreTir::Missiles, 1.0), &["chasse_aux_mouches"]),
            (court(ContreTir::Missiles, 0.0), &[]),
            (court(ContreTir::Horde, 4.0), &[]),
            (
                E::TirPerdu {
                    planete: "aliare".into(),
                    cible: nom(),
                    n: 2,
                },
                &["a_cote"],
            ),
            (
                E::SalveArretee {
                    attaquant: nom(),
                    par: nom(),
                    n: 2,
                },
                &["bien_attrape"],
            ),
            (structure(4.0), &["art_moderne"]),
            (structure(0.0), &[]),
            (
                E::RaidRepousse {
                    flotte: 0,
                    cible: nom(),
                },
                &["apres_la_fermeture"],
            ),
            (
                E::Reconnaissance {
                    flotte: 0,
                    base: nom(),
                    planete: "aliare".into(),
                },
                &["incognito"],
            ),
            (E::Observee { par: nom() }, &["pot_de_fleurs"]),
            (
                E::UnitesMortes {
                    flotte: 0,
                    n: 1,
                    videe: false,
                },
                &["place_gardee"],
            ),
            (etoile(3), &["operation_reussie"]),
            (etoile(2), &[]),
            (couverture(true), &["attention_au_chien"]),
            (couverture(false), &[]),
            (interception(true, false, 0.0), &[]),
            (interception(true, false, 9.0), &["service_apres_vol"]),
            (interception(true, true, 0.0), &["match_nul"]),
            (interception(false, true, 0.0), &[]),
            (interceptee(false), &["vous_tombez_bien"]),
            (interceptee(true), &[]),
            (
                E::PillardEchappe {
                    flotte: 0,
                    pillard: nom(),
                },
                &["un_lapin"],
            ),
            (E::DrapeauxPerdus { flotte: 0, n: 1 }, &["drapeau_a_pied"]),
            (
                E::Ravitaillement {
                    bastion: 0,
                    voie: crate::front::Voie::Moi,
                    munitions_kg: 1.0,
                    carburant_kg: 0.0,
                    plaques: 0.0,
                    arrivee: 0,
                    acheminement_tx: 0,
                },
                &["livre_chaud"],
            ),
            (
                E::ContremesuresPosees {
                    structure: "capitale".into(),
                    nombre: 1,
                    tx: 0,
                },
                &["casque_obligatoire"],
            ),
            (
                E::CouveeFrappee {
                    ruche: 0,
                    n: 2,
                    generation: 1,
                    pct: 3.0,
                },
                &["omelette"],
            ),
            (eclosion(true), &["heureux_evenement"]),
            (eclosion(false), &[]),
            (nettoyage(false), &["ne_pas_deranger"]),
            (nettoyage(true), &[]),
            (vague(true, 0.0, &[]), &["sans_une_rayure"]),
            (vague(true, 0.5, &[]), &[]),
            (vague(false, 0.0, &[]), &[]),
            (vague(false, 80.0, &[IdBatiment::Foreuse]), &["colocataire"]),
            (horde(3, true), &["pique_nique"]),
            (horde(0, false), &["priorite_a_droite"]),
            (horde(3, false), &[]),
            (train(false), &["controle_des_billets"]),
            (train(true), &[]),
            (E::ColisPerdu { flotte: 0 }, &["fragile"]),
            (E::EauChargee { litres: 5.0 }, &["creme_solaire"]),
            (
                E::PriseParLaMaree {
                    flotte: 0,
                    liberation: 9,
                },
                &["gare_sur_la_plage"],
            ),
            (danger(60, 2.0), &["tout_droit"]),
            (danger(60, 0.0), &[]),
            (danger(0, 2.0), &[]),
            (bandits(false), &["detrousse"]),
            (bandits(true), &[]),
            (survivants(8), &["covoiturage"]),
            (survivants(7), &[]),
            (
                E::FeuEteint { brasier: true },
                &["pompier", "fin_du_barbecue"],
            ),
            (E::FeuEteint { brasier: false }, &["pompier"]),
            (sortie(&kit(10)), &["tout_est_dedans"]),
            (sortie(&kit(9)), &[]),
            (sortie("plaque"), &[]),
            (
                E::PleinAutomatique {
                    objet: "charbon".into(),
                    quantite: 1.0,
                },
                &["gardez_la_monnaie"],
            ),
            (
                E::VenteComptoir {
                    objet: "plaque".into(),
                    quantite: 1.0,
                    net_tx: 1,
                    acheteur: nom(),
                },
                &["marchand_de_sable"],
            ),
            (
                E::VenteStation {
                    objet: "plaque".into(),
                    quantite: 1.0,
                    net: 1,
                    monnaie: "teide".into(),
                    acheteur: nom(),
                },
                &["ouvert_la_nuit"],
            ),
            (E::AssurancePret { tx: 1 }, &["a_demain"]),
            (E::RemboursementsRecus { tx: 1 }, &["les_bons_comptes"]),
            (inspection(&[], 0.0), &["rien_a_signaler"]),
            (inspection(&[], 40.0), &["sous_le_tapis"]),
            (inspection(&[("aliarium", 1.0)], 0.0), &[]),
            (
                E::DechetsEnleves { kg: 1.0, tx: 1 },
                &["jour_des_poubelles"],
            ),
            (E::FinAideNouveaux { fin: 9, points: 1 }, &["sevre"]),
            (abandonnee(true, false), &["avis_d_expulsion"]),
            (abandonnee(false, true), &["maison_hantee"]),
            (abandonnee(false, false), &[]),
            (E::DepotRecu { de: nom(), kg: 1.0 }, &["beau_caillou"]),
            (rendu(true), &["le_pull"]),
            (rendu(false), &[]),
            (poursuite(true), &["retroviseur"]),
            (poursuite(false), &["papiers"]),
            (imprevu("mise_a_jour", "reporter", 0), &["plus_tard"]),
            (imprevu("mise_a_jour", "installer", 0), &[]),
            (imprevu("inspecteur", "attendre", 0), &["prenez_un_ticket"]),
            (imprevu("colporteur", "acheter", 1), &["ni_repris"]),
            (imprevu("colporteur", "acheter", 0), &[]),
            (imprevu("drone", "abattre", 1), &["c_etait_pour_vous"]),
            (imprevu("orage", "tourner", 1), &["grille_pain"]),
            (imprevu("orage", "tourner", 0), &[]),
            (
                imprevu("ville_sans_courant", "encherir", 0),
                &["prix_d_ami"],
            ),
            (imprevu("mineurs", "heberger", 0), &["chambre_d_hotes"]),
            (imprevu("oeufs", "vendre", 1), &["oeufs_frais"]),
            (imprevu("fichier", "effacer", 0), &["vous_ne_saurez_jamais"]),
            // D476 et D477.
            (vague(true, 50.0, &[]), &["et_la_cuisine"]),
            (vague(true, 49.0, &[]), &[]),
            (combat(false, true), &["allergie"]),
            (combat(true, true), &["apiculteur"]),
            (combat(false, false), &[]),
            (
                offert("poupee_maudite"),
                &["main_sur_le_coeur", "avec_le_ticket"],
            ),
            (offert("chaton"), &["main_sur_le_coeur"]),
            (
                E::MissilesAbattus {
                    par: nom(),
                    planete: "aliare".into(),
                    cible: nom(),
                    abattus: 1,
                    reste: 2,
                },
                &["lampe_de_salon"],
            ),
            (subi(0.0), &["toit_ouvrant"]),
            (subi(12.0), &[]),
            (sauve(true, false), &["a_votre_sante"]),
            (sauve(true, true), &[]),
            (sauve(false, false), &[]),
            (
                E::Poursuivie {
                    flotte: 0,
                    intercepteur: nom(),
                    rencontre: 9,
                },
                &["clignotant"],
            ),
            (
                E::Interception {
                    flotte: 0,
                    ville: "x".into(),
                },
                &["rien_a_declarer"],
            ),
            (desinfection(true), &["les_gants"]),
            (desinfection(false), &[]),
        ];
        let mut vus = BTreeSet::new();
        for (quoi, attendus) in cas {
            let mut etat = EtatBase::neuve(0);
            etat.tutoriel = TUTO_LIBRE;
            let nom = format!("{quoi:?}");
            noter(&mut etat, 10, quoi);
            let obtenus: Vec<&str> = etat.hauts_faits.iter().map(|h| h.id.as_str()).collect();
            assert_eq!(obtenus, attendus, "{nom}");
            vus.extend(attendus.iter().copied());
        }
        // Les 55 du premier lot, 9 des suivants, et cinq anciens (Pompier, Rétroviseur, Priorité à droite, Apiculteur, La main sur
        // le cœur).
        assert_eq!(vus.len(), 55 + 9 + 5, "{vus:?}");
        // La vague de démonstration de la prise en main ne vaut rien.
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = TUTO_LIBRE - 1;
        noter(&mut etat, 10, vague(true, 0.0, &[]));
        assert!(etat.hauts_faits.is_empty());
    }

    /// D1748 (D476, D477) : les gestes du colon, et ce qui ne suffit pas à donner leur badge.
    /// D1749 : ce que vaut chaque combat, juste au seuil et juste en dessous.
    #[test]
    fn les_combats_donnent_leurs_badges() {
        use crate::combat::UniteCombat;
        let d = donnees();
        // Le jour 1 est un mardi, le jour 6 un dimanche.
        const MARDI: i64 = 1_797_206_400 + 86_400 + 36_000;
        let ruche = |siens: usize, betes: usize, detruite: bool| {
            let unite = |camp, genre: &str, modele: Option<&str>| UniteCombat {
                camp,
                genre: genre.into(),
                vaisseau: None,
                modele: modele.map(str::to_string),
            };
            let mut unites = vec![unite(Camp::Assaillant, "tank", Some("buggy")); siens];
            unites.extend(vec![unite(Camp::Defenseur, "bete", None); betes]);
            unites.push(unite(Camp::Defenseur, "ruche", None));
            let mut fin = vec![1.0; siens];
            fin.resize(siens + betes + 1, if detruite { 0.0 } else { 1.0 });
            Combat {
                instant: MARDI,
                ruche: 0,
                niveau: 24,
                flotte: 0,
                sante: vec![vec![1.0; siens + betes + 1], fin],
                unites,
                salves: Vec::new(),
                ruche_detruite: detruite,
                lieu: None,
                flotte_detruite: false,
                defense: None,
                raid: None,
                interception: None,
                horde: None,
                structure: None,
                train: None,
                camp: None,
                meteo: None,
                modeles: Vec::new(),
                tranchees: None,
            }
        };
        let saison = |t| crate::saisons::saison(t) == crate::saisons::Saison::Printemps;
        let printemps = (0..60)
            .map(|n| MARDI + n * 86_400 * 7)
            .find(|t| saison(*t))
            .unwrap();
        let hors = (0..60)
            .map(|n| MARDI + n * 86_400 * 7)
            .find(|t| !saison(*t))
            .unwrap();
        let obtenus = |c: &Combat, defaite: Option<i64>, camp: Camp| {
            let mut etat = EtatBase::neuve(0);
            etat.tutoriel = TUTO_LIBRE;
            etat.derniere_defaite = defaite;
            au_combat(d, &mut etat, c, camp);
            let ids: Vec<String> = etat.hauts_faits.iter().map(|h| h.id.clone()).collect();
            ids
        };
        let cas = |siens, betes, detruite, geste: &dyn Fn(&mut Combat)| {
            let mut c = ruche(siens, betes, detruite);
            c.instant = hors;
            geste(&mut c);
            obtenus(&c, None, Camp::Assaillant)
        };
        let vide: [&str; 0] = [];
        let rien = |_: &mut Combat| {};
        assert_eq!(cas(2, 9, true, &rien), vide);
        assert_eq!(cas(2, 10, true, &rien), ["et_alors"]);
        assert_eq!(cas(2, 10, false, &rien), vide);
        assert_eq!(cas(1, 4, true, &rien), ["solo"]);
        assert_eq!(cas(9, 24, true, &rien), vide);
        assert_eq!(cas(9, 25, true, &rien), ["vue_degagee"]);
        assert_eq!(cas(2, 1, true, &|c| c.niveau = 25), ["au_dessus"]);
        assert_eq!(
            cas(2, 1, true, &|c| c.instant = printemps),
            ["taille_de_printemps"]
        );
        assert_eq!(
            cas(2, 1, true, &|c| c.unites[1].modele = Some("cargo".into())),
            ["il_ne_mord_pas"]
        );
        for (sorte, vaut) in [
            ("neige", true),
            ("brouillard", true),
            ("tempete", true),
            ("pluie", false),
        ] {
            let temps = cas(2, 1, true, &|c| {
                c.meteo = Some(crate::dangers::Meteo {
                    sorte: sorte.into(),
                    tirs_pct: 10.0,
                })
            });
            assert_eq!(!temps.is_empty(), vaut, "{sorte}");
        }
        let dimanche = (0..7).map(|n| hors + n * 86_400);
        let dimanche = dimanche
            .into_iter()
            .find(|t| crate::heure::jour_semaine(*t) == 0)
            .unwrap();
        assert!(cas(2, 1, true, &|c| c.instant = dimanche).contains(&"maman".to_string()));
        // Une défaite, puis une victoire dans l'heure.
        let mut c = ruche(2, 1, true);
        c.instant = hors;
        assert_eq!(
            obtenus(&c, Some(hors - 3_600), Camp::Assaillant),
            ["tete_baissee"]
        );
        assert_eq!(obtenus(&c, Some(hors - 3_601), Camp::Assaillant), vide);
        let mut perdue = ruche(2, 1, false);
        perdue.flotte_detruite = true;
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = TUTO_LIBRE;
        au_combat(d, &mut etat, &perdue, Camp::Assaillant);
        assert_eq!(etat.derniere_defaite, Some(MARDI));
        // Un raid : le bouclier percé, la base à 0 % ; rien pour celui qui le subit.
        let raid = |arrete: f64, tombee: bool| {
            let mut c = ruche(2, 0, false);
            c.instant = hors;
            c.raid = Some(crate::raids::IssueRaid {
                attaquant: "a".into(),
                cible: "b".into(),
                planete: "teide".into(),
                base_avant_pct: 50.0,
                base_apres_pct: 0.0,
                bouclier_pct: arrete,
                bouclier: Some((10.0, 20.0)),
                tourelles: 0,
                attaques: Vec::new(),
                pille: Default::default(),
                debris: Default::default(),
                tombee,
                defenseurs: Vec::new(),
                renforts: Vec::new(),
                prime_tx: 0,
            });
            c
        };
        assert_eq!(obtenus(&raid(9.0, false), None, Camp::Assaillant), vide);
        assert_eq!(
            obtenus(&raid(10.0, false), None, Camp::Assaillant),
            ["frappez"]
        );
        assert_eq!(
            obtenus(&raid(10.0, true), None, Camp::Assaillant),
            ["frappez", "pas_de_quartier"]
        );
        assert_eq!(obtenus(&raid(10.0, true), None, Camp::Defenseur), vide);
        // La prise en main ne compte pas.
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = TUTO_LIBRE - 1;
        au_combat(d, &mut etat, &ruche(1, 25, true), Camp::Assaillant);
        assert!(etat.hauts_faits.is_empty());
    }

    #[test]
    fn les_phrases_du_canal_radio() {
        assert_eq!(au_canal_radio("GLOIRE à l’Impératrice !"), ["gloire"]);
        assert_eq!(au_canal_radio("Ni  couronne, ni essaim"), [""; 0]);
        assert_eq!(au_canal_radio("ni couronne ni ESSAIM."), ["resistant"]);
        assert_eq!(au_canal_radio(&"é".repeat(200)), ["tirade"]);
        assert_eq!(au_canal_radio(&"é".repeat(199)), [""; 0]);
    }

    /// D1749 : les gestes du culte et de la mécanique, et les missiles tous au but.
    #[test]
    fn les_gestes_du_culte() {
        let d = donnees();
        let mut avant = EtatBase::neuve(0);
        avant.tutoriel = TUTO_LIBRE;
        avant.flottes = dehors(d, 1);
        avant.flottes[0].vaisseaux[0].degats_pct = 100.0;
        let mut apres = avant.clone();
        apres.flottes[0].vaisseaux[0].degats_pct = 0.0;
        let reparer = Action::ReparerVehicules { flotte: 0 };
        assert_eq!(de_l_action(&avant, &apres, &reparer), ["miracle"]);
        avant.flottes[0].vaisseaux[0].degats_pct = 99.0;
        assert!(de_l_action(&avant, &apres, &reparer).is_empty());
        let ameliorer = Action::AmeliorerEquipement {
            flotte: 0,
            position: 0,
            equipement: ARME.into(),
        };
        for (niveau, vaut) in [(29, false), (30, true)] {
            apres.flottes[0].vaisseaux[0]
                .niveaux
                .insert(ARME.into(), niveau);
            assert_eq!(!de_l_action(&avant, &apres, &ameliorer).is_empty(), vaut);
        }
        apres.flottes[0].vaisseaux[0].nom = Some("SAINTE Barbe".into());
        let renommer = Action::RenommerVaisseau {
            flotte: 0,
            position: 0,
            nom: String::new(),
        };
        assert_eq!(de_l_action(&avant, &apres, &renommer), ["gerard", "sainte"]);
        let don = |tx| Action::ContribuerChantier {
            chantier: "x".into(),
            tx,
            quantite: 1.0,
        };
        assert_eq!(de_l_action(&avant, &apres, &don(1)), ["indulgence"]);
        assert!(de_l_action(&avant, &apres, &don(0)).is_empty());
        let acheter = |objet: &str| Action::Acheter {
            objet: objet.into(),
            quantite: 1.0,
            ville: None,
        };
        assert_eq!(
            de_l_action(&avant, &apres, &acheter(ESCOUADE)),
            ["pour_l_imperatrice"]
        );
        assert!(de_l_action(&avant, &apres, &acheter("plaque")).is_empty());
        for (option, id) in [
            ("donner", Some("offrande")),
            ("ouvrir", Some("confession")),
            ("congedier", None),
        ] {
            assert_eq!(imprevu("benedictrice", option, 1), id);
        }
        let frappe = |tires, interceptes| Evenement::FrappeMenee {
            base: "x".into(),
            sur: crate::frappes::CibleFrappe::Bouclier,
            issue: crate::frappes::IssueFrappe {
                tires,
                interceptes,
                ..Default::default()
            },
        };
        let etat = EtatBase::neuve(0);
        let bisous = |t, i| du_journal(&etat, &frappe(t, i)).contains(&Some("gros_bisous"));
        assert!(bisous(3, 0) && !bisous(3, 1) && !bisous(2, 0));
        // L'Étincelle : la Centrale au niveau 25, 60 et 100.
        for (niveau, metal) in [(24, None), (25, Some(1)), (60, Some(2)), (100, Some(3))] {
            let mut etat = EtatBase::neuve(0);
            etat.batiments
                .get_mut(&IdBatiment::Centrale)
                .unwrap()
                .niveau = niveau;
            a_l_etat(d, &mut etat, 10);
            assert_eq!(super::tests::niveau(&etat, "etincelle"), metal);
        }
    }

    /// D1748 : jouée de bout en bout sur les trois planètes, la prise en main ne donne aucun badge sur un geste.
    #[test]
    fn la_prise_en_main_ne_donne_aucun_badge() {
        for planete in crate::donnees::PLANETES_OUVERTES {
            // Un mercredi à 15 h, heure de Paris : aucune date ni aucune heure à badge.
            let (etat, _) =
                crate::actions::prise_en_main_jouee(planete, 1_792_587_600).expect(planete);
            let tenus: Vec<&str> = etat.hauts_faits.iter().map(|h| h.id.as_str()).collect();
            assert_eq!(tenus, [""; 0], "{planete}");
        }
    }

    #[test]
    fn les_gestes_du_colon_donnent_leurs_badges() {
        use crate::actions::Materiau;
        use crate::types::Ligue;
        let d = donnees();
        let mut avant = EtatBase::neuve(0);
        avant.tutoriel = TUTO_LIBRE;
        avant.metropole = "teide_1".into();
        avant.flottes = dehors(d, 1);
        let rien = |_: &mut EtatBase| {};
        let nommer = |nom: &'static str| {
            move |e: &mut EtatBase| {
                e.flottes[0].vaisseaux[0].nom = (!nom.is_empty()).then(|| nom.to_string())
            }
        };
        let vus = |avant: &EtatBase, geste: &dyn Fn(&mut EtatBase), action: &Action| {
            let mut apres = avant.clone();
            geste(&mut apres);
            de_l_action(avant, &apres, action)
        };
        let renommer = Action::RenommerVaisseau {
            flotte: 0,
            position: 0,
            nom: String::new(),
        };
        let panier = |n: usize, m: usize| Action::CommanderPanier {
            compagnie: "x".into(),
            articles: (0..n)
                .map(|i| Materiau {
                    objet: format!("objet_{}", i % m),
                    quantite: 1.0,
                })
                .collect(),
            ville: None,
        };
        let mine = |id: &str| Action::AcheterMine {
            flotte: 0,
            mine: id.into(),
            objet: "x".into(),
            quantite: 1.0,
        };
        let armer = |actif| Action::ArmerContremesures { actif };
        let ligue = Action::RejoindreLigue {
            ligue: Ligue::Raider,
        };
        let ordre = Action::PoserOrdre {
            achat: true,
            planete: "teide".into(),
            compagnie: "sellr".into(),
            nombre: 1,
            limite: 1.0,
        };
        let ville = Action::ChoisirMetropole {
            ville: "teide_2".into(),
        };
        let titine = nommer("Titine");
        // Une action, ce qu'elle change, les badges attendus.
        type Cas<'a> = (&'a Action, &'a dyn Fn(&mut EtatBase), &'a [&'a str]);
        let cas: Vec<Cas> = vec![
            (&renommer, &rien, &[]),
            (&renommer, &titine, &["gerard"]),
            (&ordre, &rien, &[]),
            (&ligue, &rien, &[]),
            (&ville, &rien, &[]),
        ];
        for (action, geste, attendus) in cas {
            assert_eq!(vus(&avant, geste, action), attendus, "{action:?}");
        }
        for nom in ["Gérard", "gerard", "GÉRARD", "Ge\u{301}rard"] {
            let deux = ["gerard", "un_autre_gerard"];
            assert_eq!(vus(&avant, &nommer(nom), &renommer), deux, "{nom}");
        }
        assert_eq!(
            vus(&avant, &|e| e.metropole = "teide_2".into(), &ville),
            ["la_preferee"]
        );
        let pose = |e: &mut EtatBase| {
            e.ordres_bourse.push(crate::bourse::OrdreBourse {
                numero: 1,
                achat: true,
                planete: "teide".into(),
                compagnie: "sellr".into(),
                nombre: 1,
                limite: 1.0,
                protege: false,
            })
        };
        assert_eq!(vus(&avant, &pose, &ordre), ["a_la_peche"]);
        // Cinq fois la même vis ne font pas cinq articles.
        let vide: [&str; 0] = [];
        assert_eq!(vus(&avant, &rien, &panier(5, 5)), ["juste_une_vis"]);
        assert_eq!(vus(&avant, &rien, &panier(5, 1)), vide);
        assert_eq!(vus(&avant, &rien, &panier(4, 4)), vide);
        assert_eq!(
            vus(&avant, &rien, &mine("mine_legere")),
            ["roche_d_origine"]
        );
        assert_eq!(vus(&avant, &rien, &mine("ferme_nord")), vide);
        assert_eq!(vus(&avant, &rien, &armer(false)), ["moins_de_bruit"]);
        assert_eq!(vus(&avant, &rien, &armer(true)), vide);
        // Dans un lot, chaque geste compte.
        let lot = Action::Lot {
            actions: vec![armer(false), Action::RangerTrain],
        };
        assert_eq!(
            vus(&avant, &rien, &lot),
            ["moins_de_bruit", "dans_le_tiroir"]
        );
        avant.contremesures_coupees = true;
        avant.ligue = Some(Ligue::Worker);
        assert_eq!(vus(&avant, &rien, &armer(false)), vide);
        assert_eq!(vus(&avant, &rien, &ligue), ["la_veste"]);
        // Pendant la prise en main, seulement la passer ; après, on ne la passe plus.
        assert_eq!(vus(&avant, &rien, &Action::PasserTutoriel), vide);
        avant.tutoriel = TUTO_LIBRE - 1;
        assert_eq!(vus(&avant, &nommer("Gérard"), &renommer), vide);
        assert_eq!(
            vus(&avant, &rien, &Action::PasserTutoriel),
            ["mode_d_emploi"]
        );
    }

    /// D1748 : un geste accepté donne son badge tout de suite ; un geste refusé, rien.
    #[test]
    fn un_geste_accepte_donne_son_badge() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = TUTO_LIBRE;
        etat.flottes = dehors(d, 1);
        let renommer = |position| Action::RenommerVaisseau {
            flotte: 0,
            position,
            nom: " Gérard ".into(),
        };
        assert!(crate::actions::jouer(&mut etat, &renommer(3), 10).is_err());
        assert_eq!(niveau(&etat, "gerard"), None);
        crate::actions::jouer(&mut etat, &renommer(0), 20).unwrap();
        assert_eq!(niveau(&etat, "gerard"), Some(0));
        assert_eq!(niveau(&etat, "un_autre_gerard"), Some(0));
    }

    #[test]
    fn toutes_les_recherches_finies_font_un_rat_de_laboratoire() {
        let recherches = &donnees().production.recherche;
        let mut etat = EtatBase::neuve(0);
        let communes = recherches.iter().filter(|r| !r.id.contains('#'));
        for (i, r) in communes.enumerate() {
            assert_eq!(niveau(&etat, "rat_de_laboratoire"), None);
            etat.recherches.insert(r.id.clone());
            let finie = Evenement::RechercheFinie {
                recherche: r.id.clone(),
            };
            noter(&mut etat, i as i64, finie);
        }
        assert_eq!(niveau(&etat, "rat_de_laboratoire"), Some(0));
    }

    /// `n` flottes en plein saut jusqu'à l'instant 90.
    fn dehors(d: &Donnees, n: usize) -> Vec<crate::flottes::Flotte> {
        let mut f = crate::flottes::Flotte::vide([0.0, 0.0]);
        f.vaisseaux
            .push(crate::flottes::Vaisseau::d_usine(d, "buggy"));
        f.saut = Some(crate::flottes::Saut {
            ville: "x".into(),
            depart: 0,
            arrivee: 90,
            retour: true,
            alerte: false,
            risque_pct: 0.0,
            resolu: true,
            zone: None,
            raid: None,
            pillage: None,
            iris: false,
        });
        vec![f; n]
    }

    /// D1748 : Embouteillage veut trois flottes, toutes en route ; un emplacement vide ne compte pas.
    #[test]
    fn une_flotte_restee_a_la_base_n_est_pas_dans_l_embouteillage() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        let combien = |etat: &EtatBase, t| mesurer(d, etat, MesureBadge::FlottesDehors, t);
        etat.flottes = dehors(d, 3);
        etat.flottes.push(crate::flottes::Flotte::vide([0.0, 0.0]));
        assert_eq!(combien(&etat, 20), 3.0);
        assert_eq!(combien(&etat, 90), 0.0, "arrivées");
        etat.flottes[1].saut = None;
        assert_eq!(combien(&etat, 20), 0.0);
    }

    /// D1748 : Long terme compare le cours d'aujourd'hui au prix payé ; sans cotation, on ne juge pas.
    #[test]
    fn une_action_qui_perd_un_tiers_est_un_placement_a_long_terme() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        let position = crate::bourse::Position {
            nombre: 10,
            cout_tx: 800.0,
        };
        etat.portefeuille.insert("teide:sellr".into(), position);
        let perte = |etat: &EtatBase| mesurer(d, etat, MesureBadge::PerteActionPct, 20);
        assert_eq!(perte(&etat), 0.0);
        etat.marche.cotes.insert("teide:sellr".into(), 0.7);
        assert!((perte(&etat) - 30.0).abs() < 1e-6, "{}", perte(&etat));
        a_l_etat(d, &mut etat, 20);
        assert_eq!(niveau(&etat, "long_terme"), None);
        etat.marche.cotes.insert("teide:sellr".into(), 0.66);
        a_l_etat(d, &mut etat, 30);
        assert_eq!(niveau(&etat, "long_terme"), Some(0));
        // Une action qui monte n'est pas une perte.
        etat.marche.cotes.insert("teide:sellr".into(), 1.4);
        assert_eq!(perte(&etat), 0.0);
    }

    /// D1748 : les totaux que le serveur apporte, comptés seulement tant qu'un badge les attend.
    #[test]
    fn les_totaux_du_serveur_donnent_leurs_badges() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        let courses = MesureBadge::CoursesLivrees;
        for (total, attendu_) in [(4.0, None), (5.0, Some(1)), (150.0, Some(3))] {
            assert!(attendu(d, &etat, courses));
            au_total(d, &mut etat, courses, total, 10);
            assert_eq!(niveau(&etat, "pile_a_l_heure"), attendu_);
        }
        assert!(!attendu(d, &etat, courses));
        au_total(d, &mut etat, MesureBadge::Civisme, 500.0, 20);
        assert_eq!(niveau(&etat, "premiere_pierre"), Some(2));
        au_total(d, &mut etat, MesureBadge::SecondeMain, 0.0, 20);
        assert_eq!(niveau(&etat, "oublie_en_gare"), None);
        au_total(d, &mut etat, MesureBadge::SecondeMain, 1.0, 20);
        assert_eq!(niveau(&etat, "oublie_en_gare"), Some(0));
        assert!(!attendu(d, &etat, MesureBadge::SecondeMain));
        assert_eq!(etat.hauts_faits.len(), 3);
    }

    fn vente(montant_tx: i64, gain_tx: i64) -> GesteBourse {
        GesteBourse {
            gain_tx: Some(gain_tx),
            ..GesteBourse::simple(0, GenreGeste::Vente, montant_tx)
        }
    }

    /// D1748 : un gain sous la moitié du prix payé n'est pas Je le savais ; une réputation au-dessus de −200, pas Le paillasson.
    #[test]
    fn juste_sous_le_seuil_rien_ne_tombe() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.historique_bourse = vec![vente(149, 49), vente(100, 0)];
        etat.reputation = -199;
        assert!(a_l_etat(d, &mut etat, 10).is_empty());
    }

    /// Les badges qui se lisent sur la base : chacun tombe quand sa mesure y est, pas avant.
    #[test]
    fn les_totaux_de_la_base_donnent_leurs_badges() {
        let d = donnees();
        type Geste = fn(&crate::donnees::Donnees, &mut EtatBase);
        let cas: Vec<(&str, Geste)> = vec![
            ("matelas", |_, e| e.tx = 1_000_000),
            ("petite_monnaie", |_, e| {
                e.devises = [("a", 5), ("b", 1), ("c", 2)]
                    .map(|(k, n)| (k.to_string(), n))
                    .into()
            }),
            ("toque", |d, e| {
                for r in &d.cuisine.rations {
                    let version = crate::cuisine::VersionRecette {
                        entrees: Vec::new(),
                        le: 0,
                    };
                    e.cuisine.livre.insert(r.id.clone(), vec![version]);
                }
            }),
            ("premier_de_la_classe", |d, e| {
                e.carnet = d.carnet.buts.iter().map(|b| b.id.clone()).collect()
            }),
            ("touche_a_tout", |_, e| {
                use crate::types::Ligue::*;
                e.cadeaux_ligue = vec![Raider, Trader, Worker, Support, Logistic]
            }),
            ("costume", |_, e| {
                let position = crate::bourse::Position {
                    nombre: 1,
                    cout_tx: 10.0,
                };
                e.portefeuille.insert("teide:sellr".into(), position);
            }),
            // D1748.
            ("etagere", |_, e| e.cadeaux_total = 5),
            ("comme_prevu", |_, e| e.incidents.n = 7),
            ("en_bouteille", |_, e| {
                let speciale = |etoiles| crate::speciales::SpecialeOuverte {
                    id: "x".into(),
                    fin: 90,
                    prix_tx: [1, 2, 3],
                    etoiles,
                    mieux: None,
                };
                e.speciales.liste = vec![speciale(1), speciale(3)]
            }),
            ("arret_de_travail", |_, e| {
                e.excavation.mecha = Some(crate::excavation::Mecha {
                    chassis: "x".into(),
                    equipements: Vec::new(),
                    degats: 100.0,
                    degats_le: 0,
                    panne: true,
                })
            }),
            ("service_en_salle", |_, e| {
                let livree = |rang| crate::commandes_jour::CommandeJour {
                    rang,
                    fin: 90,
                    client: "x".into(),
                    batiment: IdBatiment::Assembleuse,
                    objet: "plaque".into(),
                    quantite: 1,
                    prix_tx: 1,
                    lot: None,
                    livree: true,
                };
                e.commandes_jour.liste = (0..3).map(livree).collect()
            }),
            ("main_verte", |_, e| {
                use crate::bourse::{GenreGeste, GesteBourse};
                e.historique_bourse = vec![GesteBourse::simple(0, GenreGeste::Dividende, 3)]
            }),
            ("n_eternuez_pas", |_, e| e.degats_pct = 95.0),
            ("oiseau_de_nuit", |_, e| {
                let plateforme = crate::metiers::Plateforme {
                    point: [0.0, 0.0],
                    radar: "x".into(),
                    fin: 90,
                    rayon_u: None,
                };
                e.plateformes = vec![plateforme; 3]
            }),
            ("embouteillage", |d, e| e.flottes = dehors(d, 3)),
            ("carte_de_fidelite", |_, e| {
                let infraction = crate::capitale::Infraction {
                    instant: 0,
                    motif: "police".into(),
                    amende_tx: 0,
                };
                e.casier = vec![infraction; 5]
            }),
            // D476 et D477.
            ("vieux_soldat", |d, e| {
                let mut v = crate::flottes::Vaisseau::d_usine(d, crate::flottes::ESCOUADE);
                v.combats = 20;
                e.flottes = vec![crate::flottes::Flotte::vide([0.0, 0.0])];
                e.flottes[0].vaisseaux = vec![v];
            }),
            ("assis_dessus", |d, e| {
                e.tutoriel = TUTO_LIBRE;
                e.flottes = dehors(d, 1);
                e.flottes[0].saut = None;
                let kg = e.flottes[0].soute_max_kg(d);
                e.flottes[0].soute.insert("ferraille".into(), kg);
            }),
            ("convoi_exceptionnel", |d, e| {
                e.flottes = dehors(d, 1);
                let v = e.flottes[0].vaisseaux[0].clone();
                e.flottes[0].vaisseaux = vec![v; 8];
            }),
            ("la_poule", |_, e| {
                e.historique_bourse = vec![vente(90, -10)]
            }),
            ("je_le_savais", |_, e| {
                e.historique_bourse = vec![vente(149, 49), vente(150, 50)]
            }),
            ("gros_stylo", |_, e| {
                e.historique_bourse = vec![GesteBourse::simple(0, GenreGeste::PretOffert, 3)]
            }),
            ("deux_messieurs", |_, e| {
                e.prets = vec![crate::prets::Pret {
                    preteur: crate::prets::Preteur::Floresance,
                    capital_tx: 1,
                    taux_pct: 0.0,
                    du_tx: 1,
                    debut: 0,
                    echeance: Some(0),
                    penalite: true,
                }]
            }),
            ("le_paillasson", |_, e| e.reputation = -200),
            ("poches_pleines", |d, e| {
                let equipe = d.capitale.hauts_faits.iter().filter(|f| f.equipe);
                for f in equipe.take(25) {
                    let tenu = HautFait {
                        id: f.id.clone(),
                        instant: 0,
                        niveau: 3,
                    };
                    e.hauts_faits.push(tenu);
                }
            }),
        ];
        for (id, geste) in cas {
            let mut etat = EtatBase::neuve(0);
            etat.tx = 0;
            assert!(a_l_etat(d, &mut etat, 10).is_empty(), "{id}");
            geste(d, &mut etat);
            assert_eq!(a_l_etat(d, &mut etat, 20), [id]);
        }
    }

    /// Les jours de fête à Paris, les 1 337 kg et les 24 heures d'absence.
    #[test]
    fn les_badges_caches_du_calendrier_et_de_l_absence() {
        let d = donnees();
        // 1 797 206 400 : le 14 décembre 2026 à 0 h UTC.
        let jour = |n: i64, h: i64| 1_797_206_400 + n * 86_400 + h * 3600;
        let obtenus = |reel: i64, absence_s: i64, roche: f64| {
            let mut etat = EtatBase::neuve(0);
            etat.entrepot.insert("roche_brute".into(), roche);
            let compteurs = Compteurs {
                reel,
                absence_s,
                ..Compteurs::default()
            };
            hauts_faits_auto(d, &mut etat, compteurs, 10)
        };
        let vide: [&str; 0] = [];
        assert_eq!(obtenus(jour(9, 10), 0, 0.0), vide);
        // Minuit passé à Paris, encore le 23 à Greenwich.
        assert_eq!(obtenus(jour(9, 23), 0, 0.0), ["pas_de_treve"]);
        assert_eq!(obtenus(jour(11, 10), 0, 0.0), ["pas_de_treve"]);
        assert_eq!(obtenus(jour(12, 10), 0, 0.0), vide);
        assert_eq!(obtenus(jour(18, 10), 0, 0.0), ["bonne_annee"]);
        assert_eq!(obtenus(jour(0, 10), 86_399, 0.0), vide);
        assert_eq!(obtenus(jour(0, 10), 86_400, 0.0), ["grand_air"]);
        assert_eq!(obtenus(jour(0, 10), 0, 1_337.3), ["nombre_1337"]);
        assert_eq!(obtenus(jour(0, 10), 0, 1_338.0), vide);
        // D1748 : le calendrier. Le jour 0 est le 14 décembre 2026, un lundi.
        for (n, id) in [
            (60, vide.as_slice()),
            (61, &vide),
            (62, &["diner_pour_un"]),
            (90, &["la_tarte"]),
            (108, &["poisson_d_avril"]),
            (120, &vide),
            (138, &["jour_ferie"]),
            (242, &["vendredi_13"]),
            (321, &["des_bonbons"]),
            (442, &["ca_n_existe_pas"]),
        ] {
            assert_eq!(obtenus(jour(n, 10), 0, 0.0), id, "jour {n}");
        }
        // Encore cinq minutes : de 2 h à 4 h à Paris (une heure de moins à Greenwich en hiver).
        assert_eq!(obtenus(jour(1, 0), 0, 0.0), vide);
        assert_eq!(obtenus(jour(1, 1), 0, 0.0), ["cinq_minutes"]);
        assert_eq!(obtenus(jour(1, 2), 0, 0.0), ["cinq_minutes"]);
        assert_eq!(obtenus(jour(1, 3), 0, 0.0), vide);
        // D476 et D477 : les heures écrites dans les textes, à la minute (à Paris, une heure de plus en hiver).
        let a = |n: i64, h: i64, min: i64| obtenus(jour(n, h) + min * 60, 0, 0.0);
        assert_eq!(a(0, 7, 59), vide);
        assert_eq!(a(0, 8, 0), ["lundi_matin"]);
        assert_eq!(a(0, 9, 0), vide);
        assert_eq!(a(1, 8, 30), vide, "un mardi");
        assert_eq!(a(1, 11, 29), vide);
        assert_eq!(a(1, 11, 30), ["des_miettes"]);
        assert_eq!(a(1, 12, 30), vide);
        assert_eq!(a(1, 21, 21), vide);
        assert_eq!(a(1, 21, 22), ["vingt_deux"]);
        assert_eq!(a(1, 21, 23), vide);
        assert_eq!(a(1, 16, 59), vide);
        assert_eq!(a(1, 17, 0), ["dix_huit_heures"]);
        assert_eq!(a(1, 17, 1), vide);
        // Le 14 juillet 2027 à Paris (l'été, deux heures de plus) : le jour 212.
        for (n, h, id) in [
            (212, 21, Some(0)),
            (212, 22, None),
            (211, 21, None),
            (211, 22, Some(0)),
        ] {
            let mut etat = EtatBase::neuve(0);
            a_la_salve(d, &mut etat, jour(n, h), 10);
            assert_eq!(niveau(&etat, "bouquet_final"), id, "{n} {h}");
        }
    }

    /// D476 et D477 : 404 kg de ferraille, 999 999 TX, la musique coupée et cent jours.
    #[test]
    fn les_nombres_exacts_et_les_reglages() {
        let d = donnees();
        let obtenus = |ferraille: f64, tx: i64, c: Compteurs| {
            let mut etat = EtatBase::neuve(0);
            etat.entrepot.insert("ferraille".into(), ferraille);
            etat.tx = tx;
            hauts_faits_auto(d, &mut etat, c, 10)
        };
        let c = Compteurs::default();
        let vide: [&str; 0] = [];
        assert_eq!(obtenus(404.2, 5, c), ["introuvable"]);
        assert_eq!(obtenus(405.0, 5, c), vide);
        assert_eq!(obtenus(0.0, 999_999, c), ["sous_le_canape"]);
        let muet = Compteurs {
            sans_musique: true,
            ..c
        };
        assert_eq!(obtenus(0.0, 5, muet), ["en_sourdine"]);
        let vieux = |anciennete_j| Compteurs { anciennete_j, ..c };
        assert_eq!(obtenus(0.0, 5, vieux(99)), vide);
        assert_eq!(obtenus(0.0, 5, vieux(100)), ["cent_jours"]);
    }

    /// D1748 : le premier message au Canal Radio, et zéro TX une fois qu'on a vendu.
    #[test]
    fn un_premier_message_et_un_portefeuille_vide() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tx = 0;
        let mut c = Compteurs::default();
        assert!(hauts_faits_auto(d, &mut etat, c, 10).is_empty());
        c.messages = 1;
        assert_eq!(hauts_faits_auto(d, &mut etat, c, 20), ["allo"]);
        etat.ventes_tx = 12.0;
        // D2006 : pas pendant la prise en main, qui vide le portefeuille et commence à 99 % de dégâts.
        etat.degats_pct = 99.0;
        etat.tutoriel = TUTO_LIBRE - 1;
        assert!(hauts_faits_auto(d, &mut etat, c, 25).is_empty());
        etat.degats_pct = 0.0;
        etat.tutoriel = TUTO_LIBRE;
        assert_eq!(hauts_faits_auto(d, &mut etat, c, 30), ["la_mite"]);
    }
}
