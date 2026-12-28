//! Le front de l'Essaim côté serveur (D848, D861, D862). Le serveur tient l'état des bastions de chaque planète
//! (table `bastions`), comme celui des couvées (D682) : à chaque passage d'un colon, il compte ses livraisons (prime
//! du Trésor, civisme), regarde la chaîne de ravitaillement (la Capitale et le Superviseur de chaque bastion en
//! service ?) et la force des couvées qui les pressent, avance tous les bastions jusqu'à l'heure, y verse ce qui est
//! arrivé, leur porte les attaques des autres planètes et use les couvées que tiennent les bastions renforcés. La base
//! reçoit ensuite l'état de chaque bastion.
//!
//! D864 : la Capitale partage la production de ses usines (les bastions en service d'abord, puis les abonnés des
//! réseaux) et envoie ses lots de Superviseur en Superviseur ; les dépôts des colons font de même. Le moteur fait
//! voyager les lots (`moteur::logistique`), le serveur garde l'acheminement de la planète (table `logistique`).

use std::collections::BTreeMap;

use axum::extract::State;
use axum::Json;
use moteur::donnees::donnees_de;
use moteur::etat::EtatBase;
use moteur::front::{self, EtatBastion, LivraisonBastion, Voie};
use moteur::logistique::Production;
use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::{maintenant_ms, mouvement_tresor};
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

mod etapes;

use etapes::Passage;

/// D1122 : l'assaillant d'un bastion, dans le journal d'une flotte en soutien.
const ESSAIM: &str = "l'Essaim";

fn voie_texte(v: Voie) -> &'static str {
    match v {
        Voie::Moi => "moi",
        Voie::Superviseur => "superviseur",
        Voie::Train => "train",
    }
}

fn voie_de(texte: &str) -> Voie {
    if texte == "superviseur" {
        Voie::Superviseur
    } else if texte == "train" {
        Voie::Train
    } else {
        Voie::Moi
    }
}

type LigneBastion = (
    i32,
    f64,
    f64,
    f64,
    f64,
    i64,
    Option<i64>,
    Option<i64>,
    f64,
    f64,
    Option<f64>,
    Option<i32>,
    String,
    Option<String>,
);

/// Les livraisons de la base (D861) : comptées une fois, avec leur prime (dans la limite du Trésor) et leur civisme.
/// Rend les dépôts faits à un Superviseur (D864), qui partent en lots.
async fn compter_livraisons(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    compte_id: Uuid,
    base: &mut EtatBase,
) -> Resultat<Vec<(i64, LivraisonBastion)>> {
    let mut depots = Vec::new();
    let livraisons = std::mem::take(&mut base.livraisons_bastions);
    if livraisons.is_empty() {
        return Ok(depots);
    }
    let base_id: Option<Uuid> = sqlx::query_scalar("select id from bases where compte_id = $1")
        .bind(compte_id)
        .fetch_optional(&mut *connexion)
        .await?;
    for l in livraisons {
        let nouvelle: Option<i64> = sqlx::query_scalar(
            "insert into bastion_livraisons (planete, bastion, compte_id, instant, arrivee, munitions_kg, \
             carburant_kg, plaques, voie, prime_tx, civisme, acheminement_tx, nettoyage, superviseur) \
             values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14) on conflict do nothing returning id",
        )
        .bind(planete)
        .bind(i32::try_from(l.bastion).unwrap_or(i32::MAX))
        .bind(compte_id)
        .bind(l.instant)
        .bind(l.arrivee)
        .bind(l.munitions_kg)
        .bind(l.carburant_kg)
        .bind(l.plaques)
        .bind(voie_texte(l.voie))
        .bind(l.prime_tx)
        .bind(l.civisme)
        .bind(l.acheminement_tx)
        .bind(l.nettoyage)
        .bind(l.superviseur.and_then(|s| i32::try_from(s).ok()))
        .fetch_optional(&mut *connexion)
        .await?;
        let Some(id) = nouvelle else {
            continue;
        };
        if l.voie == Voie::Superviseur && l.superviseur.is_some() {
            depots.push((id, l.clone()));
        }
        verser_prime(&mut *connexion, planete, base_id, base, &l).await?;
    }
    Ok(depots)
}

/// La prime d'une livraison, payée par le Trésor de la planète dans la limite de sa caisse, et son civisme.
async fn verser_prime(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    base_id: Option<Uuid>,
    base: &mut EtatBase,
    l: &LivraisonBastion,
) -> Resultat<()> {
    let caisse: i64 =
        sqlx::query_scalar("select coalesce((select tx from tresor where planete = $1), 0)")
            .bind(planete)
            .fetch_one(&mut *connexion)
            .await?;
    // D1173 (Q-K215) : la prime va au colon ; la Capitale paie ensuite sa part de la course au Trésor (le colon n'a
    // payé au dépôt que le reste, rien d'office).
    let verse = l.prime_tx.max(0).min(caisse.max(0));
    if verse > 0 {
        base.tx += verse;
        moteur::transactions::relever(base, base.calcule_le, "prime_front", None);
    }
    let course = moteur::front::part_capitale(&base.donnees().front, l.acheminement_tx)
        .min(caisse.max(0) - verse);
    if verse + course.max(0) > 0 {
        mouvement_tresor(&mut *connexion, planete, -(verse + course.max(0))).await?;
    }
    // Le civisme compte avec celui des chantiers (D651) : classement et rang.
    if let (Some(base_id), true) = (base_id, l.civisme > 0) {
        sqlx::query(
            "insert into chantier_dons (planete, chantier, base_id, niveau, tx, quantite, points) \
             values ($1, 'front', $2, 0, 0, $3, $4)",
        )
        .bind(planete)
        .bind(base_id)
        .bind(l.munitions_kg + l.carburant_kg + l.plaques)
        .bind(l.civisme)
        .execute(&mut *connexion)
        .await?;
    }
    let note = moteur::journal::Evenement::PrimeFront {
        bastion: l.bastion,
        tx: verse,
        civisme: l.civisme,
    };
    moteur::journal::noter(base, l.instant, note);
    // D1174 (Q-K209) : ravitailler un bastion rapporte de la réputation.
    let gain = moteur::front::reputation_livraison(base.donnees(), l);
    moteur::capitale::reputation(base, "ravitaillement", gain, l.instant);
    Ok(())
}

/// D947 : inscrit d'office la livraison d'un envoi de la bourse de fret à un bastion (un train l'a pris, ou les
/// Superviseurs le finissent) ; sa prime est due à l'expéditeur, versée à son prochain passage.
pub(crate) async fn inscrire_livraison(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    compte_id: Uuid,
    l: &LivraisonBastion,
) -> Resultat<()> {
    sqlx::query(
        "insert into bastion_livraisons (planete, bastion, compte_id, instant, arrivee, munitions_kg, \
         carburant_kg, plaques, voie, prime_tx, civisme, acheminement_tx, nettoyage, superviseur, a_payer) \
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, 0, false, null, true) on conflict do nothing",
    )
    .bind(planete)
    .bind(i32::try_from(l.bastion).unwrap_or(i32::MAX))
    .bind(compte_id)
    .bind(l.instant)
    .bind(l.arrivee)
    .bind(l.munitions_kg)
    .bind(l.carburant_kg)
    .bind(l.plaques)
    .bind(voie_texte(l.voie))
    .bind(l.prime_tx)
    .bind(l.civisme)
    .execute(&mut *connexion)
    .await?;
    Ok(())
}

/// D947 : les primes dues à ce colon pour ses envois de la bourse de fret livrés aux bastions. Seulement là où la base
/// est enregistrée dans la même transaction (ses actions), jamais à la simple lecture.
pub(crate) async fn payer_dues(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    compte_id: Uuid,
    base: &mut EtatBase,
) -> Resultat<()> {
    type Due = (i32, i64, i64, f64, f64, f64, String, i64, i64);
    let dues: Vec<Due> = sqlx::query_as(
        "update bastion_livraisons set a_payer = false where planete = $1 and compte_id = $2 and a_payer \
         returning bastion, instant, arrivee, munitions_kg, carburant_kg, plaques, voie, prime_tx, civisme",
    )
    .bind(planete)
    .bind(compte_id)
    .fetch_all(&mut *connexion)
    .await?;
    if dues.is_empty() {
        return Ok(());
    }
    let base_id: Option<Uuid> = sqlx::query_scalar("select id from bases where compte_id = $1")
        .bind(compte_id)
        .fetch_optional(&mut *connexion)
        .await?;
    for (bastion, instant, arrivee, munitions_kg, carburant_kg, plaques, voie, prime_tx, civisme) in
        dues
    {
        let l = LivraisonBastion {
            bastion: usize::try_from(bastion).unwrap_or(0),
            instant,
            arrivee,
            munitions_kg,
            carburant_kg,
            plaques,
            voie: voie_de(&voie),
            prime_tx,
            civisme,
            acheminement_tx: 0,
            nettoyage: false,
            superviseur: None,
        };
        verser_prime(&mut *connexion, planete, base_id, base, &l).await?;
    }
    Ok(())
}

/// D864 : les abonnés des réseaux de la planète, et ce que chaque réseau leur doit au plus (MW, m³/h, kg/h).
async fn demande_abonnes(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    instant: i64,
) -> Resultat<(usize, BTreeMap<String, f64>)> {
    let d = donnees_de(planete);
    let mut demande: BTreeMap<String, f64> = BTreeMap::new();
    let mut abonnes = 0;
    for c in crate::etats_lus::colonies(&mut *connexion, Some(planete)).await? {
        let e = &c.etat;
        let mut abonne = false;
        for fiche in &d.capitale.reseaux {
            if moteur::reseaux::actif(e, &fiche.id, instant) {
                abonne = true;
                *demande.entry(fiche.id.clone()).or_default() +=
                    moteur::reseaux::capacite_h(d, e, fiche);
            }
        }
        if abonne {
            abonnes += 1;
        }
    }
    Ok((abonnes, demande))
}

/// D891 : les niveaux des chantiers d'une planète (ceux des bâtiments de ses structures d'État).
pub(crate) async fn niveaux_chantiers(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
) -> Resultat<moteur::batiments_etat::Niveaux> {
    let lignes: Vec<(String, i32)> =
        sqlx::query_as("select id, niveau from chantiers_a_jour where planete = $1")
            .bind(planete)
            .fetch_all(&mut *connexion)
            .await?;
    Ok(lignes
        .into_iter()
        .map(|(id, n)| (id, u32::try_from(n).unwrap_or(0)))
        .collect())
}

/// D1917 : ces deux états d'un bastion se gardent pareil (sa chaîne coupée et ses Réparateurs ne se gardent pas).
fn garde_pareil(garde: &EtatBastion, b: &EtatBastion) -> bool {
    let garde = EtatBastion {
        coupe: b.coupe,
        renfort: b.renfort.clone(),
        ..garde.clone()
    };
    garde == *b
}

/// Le front de la planète au passage d'un colon (D861) : ses livraisons, l'avancée des bastions jusqu'à `instant`, les
/// hordes arrivées (des vrais combats, D1113), puis l'état des bastions dans sa base.
pub(crate) async fn synchroniser(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    compte_id: Uuid,
    base: &mut EtatBase,
    instant: i64,
) -> Resultat<()> {
    let d = donnees_de(planete);
    // D891 : les bâtiments des bastions et des Superviseurs au niveau des chantiers de la planète.
    let niveaux = niveaux_chantiers(&mut *connexion, planete).await?;
    let mut regles = moteur::batiments_etat::regles_front(d, &niveaux);
    // D1331 : sous-alimenté par la Capitale, son Relais énergétique ne le remet en état que d'autant (la part reçue au
    // dernier partage de la Capitale).
    let part_relais: Option<f64> = sqlx::query_scalar(
        "select case when jsonb_array_length(etat -> 'production' -> 'usines') > 0 \
         then (etat -> 'production' ->> 'part_relais')::float8 end from etat_trains where planete = $1",
    )
    .bind(planete)
    .fetch_optional(&mut *connexion)
    .await?
    .flatten();
    regles.tenue_pct_h *= part_relais.unwrap_or(1.0).clamp(0.0, 1.0);
    let r = &regles;
    if d.carte.bastions.is_empty() {
        base.bastions.clear();
        base.livraisons_bastions.clear();
        return Ok(());
    }
    etapes::naitre(&mut *connexion, planete, r, instant).await?;
    let depots = compter_livraisons(&mut *connexion, planete, compte_id, base).await?;

    let (mut bastions, gardes) = etapes::lire_bastions(&mut *connexion, planete, r).await?;
    // D864 : la production de la Capitale partagée ; D1155 : ses envois et les dépôts des colons dans ses trains
    // d'État, de gare en gare, jusqu'à maintenant.
    let mut coups = crate::superviseurs::coups(&mut *connexion, planete).await?;
    // D891, D892 : chaque structure répare au niveau de son Globe ou de ses Remparts.
    let rs = |rang: usize| moteur::batiments_etat::regles_structure(d, &niveaux, rang);
    let structures = moteur::superviseurs::structures(d);
    // D847 : une structure prise par l'Essaim est hors service.
    let prises = crate::essaims::prises(&mut *connexion, planete).await?;
    let (mut res, mut garde) =
        crate::trains_etat::lire_pour_ecrire(&mut *connexion, planete, instant).await?;
    let p = Passage {
        d,
        planete,
        instant,
        r,
        niveaux: &niveaux,
        prises: &prises,
        structures: &structures,
    };
    etapes::reparer_superviseurs(&mut *connexion, &p, &mut coups, &mut res).await?;
    etapes::reparer_infrastructures(&mut *connexion, &p, &mut res).await?;
    // D1168 : la Capitale installe les robots de sa réserve dans les Chantiers de ses structures (sauf les bastions).
    {
        let lignes = moteur::trains_etat::installer_robots(d, &mut res, instant);
        crate::trains_etat::inscrire(&mut *connexion, planete, &lignes).await?;
    }
    etapes::envoyer_reparateurs(&mut *connexion, &p, &coups, &bastions, &mut res).await?;
    // D954 : un Superviseur sans ligne ouverte (75 % de dégâts ou plus, D953) ne fait plus passer les trains de la
    // Capitale non plus ; une Métropole ou la Capitale, seulement hors service.
    let rl = &d.ligues.lignes;
    let hs = |id: &str, t: i64| {
        prises.contains(id)
            || structures
                .iter()
                .position(|(s, _)| s == id)
                .and_then(|rang| coups.get(rang))
                .is_some_and(|c| {
                    let rang = structures.iter().position(|(s, _)| s == id).unwrap_or(0);
                    let e = moteur::superviseurs::etat(&rs(rang), c, t);
                    match moteur::superviseurs::rang_vise(id) {
                        Some(k) => {
                            moteur::lignes::coupe(rl, moteur::lignes::niveau(d, &niveaux, k), e.pct)
                        }
                        None => e.hors_service(),
                    }
                })
    };
    let capitale_pct = coups.last().map_or(100.0, |c| {
        moteur::superviseurs::etat(&rs(structures.len().saturating_sub(1)), c, instant).pct
    });
    let en_service: Vec<usize> = (0..d.carte.bastions.len())
        .filter(|&rang| {
            front::en_service(d, &bastions, rang)
                && bastions.get(&rang).is_some_and(|b| b.tombe_le.is_none())
        })
        .collect();
    // D1161 (lot T7) : le décideur de l'État, par règles, avec les lois du Parlement.
    let lois = crate::bases::lois_en_vigueur(&mut *connexion)
        .await?
        .get(planete)
        .copied()
        .unwrap_or_default();
    // D1157 : quand elle manque, la Capitale sert d'abord les plus abîmés ; D1161 : ou le secteur voté.
    let en_service = moteur::decideur_etat::ordre_bastions(
        d,
        &en_service,
        &|k| bastions.get(&k).map_or(100.0, |x| x.etat_pct),
        lois.front_prioritaire,
    );
    // D1179 (G1) : les bastions que le Gouvernement sert d'abord, juste après le secteur voté par le Parlement.
    let ordres = crate::ordres::gouvernement(&mut *connexion, planete, instant).await?;
    let en_service = moteur::ordres::avec_priorites(&en_service, &ordres.priorites, &|k| {
        lois.front_prioritaire != 0
            && moteur::decideur_etat::secteur(d, k) == lois.front_prioritaire
    });
    let (abonnes, demande) = demande_abonnes(&mut *connexion, planete, instant).await?;
    // D1156, D1157 : les ateliers de la Capitale prennent d'abord leur électricité ; ils tournent à l'allure de son
    // état, de son courant, de ses chantiers et des infrastructures de la carte.
    let besoins = moteur::capitale_production::besoins(d, en_service.len());
    let niveaux_capitale = if res.niveaux.is_empty() {
        moteur::capitale_production::niveaux_depart(d, &besoins)
    } else {
        res.niveaux.clone()
    };
    // D1406 : la réserve que vise la Capitale, si le Gouvernement l'a réglée.
    let plan = moteur::capitale_production::planifier(
        d,
        &besoins,
        &niveaux_capitale,
        &moteur::capitale_production::Allure {
            reserve_h: ordres.reserve_capitale_h,
            ..Default::default()
        },
    );
    // D1458 : les barrages ne servent pas la Capitale (ni atelier, ni Relais).
    let mut infra = crate::infrastructures::etats(&mut *connexion, planete, instant).await?;
    infra.retain(|id, _| moteur::barrages::numero(d, id).is_none());
    // D1331 : les Relais énergétiques des structures de la planète.
    let mw_relais =
        moteur::logistique::mw_relais(d, en_service.len(), d.carte.superviseurs.len(), infra.len());
    let production = moteur::logistique::repartir(
        d,
        &niveaux,
        instant,
        capitale_pct,
        en_service.len(),
        abonnes,
        &demande,
        (plan.mw, mw_relais),
        lois.mobilisation,
    );
    // D1341 : le courant de ses ateliers, sans celui des Relais (servis avant eux).
    let courant = production
        .usines
        .iter()
        .filter(|u| u.produit == "electricite")
        .map(|u| u.bastions_h)
        .sum::<f64>()
        - mw_relais * production.part_relais;
    let allure = moteur::capitale_production::Allure {
        etat: if plan.mw > 1e-9 {
            (courant / plan.mw).min(capitale_pct / 100.0)
        } else {
            capitale_pct / 100.0
        },
        raffinerie: moteur::batiments_etat::production_usine(d, &niveaux, "raffinerie"),
        arsenal: moteur::batiments_etat::production_usine(d, &niveaux, "arsenal"),
        // D1341 : une infrastructure dont le Relais est sous-alimenté travaille moins.
        productivite: moteur::capitale_production::productivite_alimentee(
            d,
            &infra,
            production.part_relais,
        ),
        // D1159 : sa Résidence, au niveau de son chantier.
        residence: moteur::batiments_etat::effet(d, &niveaux, "capitale_residence").unwrap_or(0.0),
        // D1161 : l'atelier que le Parlement a voté.
        priorite: moteur::decideur_etat::Priorite::de_loi(lois.priorite_capitale),
        // D1411 : la réserve réglée par le Gouvernement, jusque dans la chaîne (elle s'arrêtait à ses besoins du jour).
        reserve_h: ordres.reserve_capitale_h,
    };
    etapes::embarquer_depots(&mut *connexion, &p, &depots, &mut res).await?;
    // D1114, D1158, D1159 : à chaque lot, la Capitale envoie à chaque bastion en service ce qui manque à son dépôt, moins ce
    // qui est déjà en route, au plus un lot par période (D1156 : pris sur son stock ; D1157 : avec sa marge). Plus rien de
    // gratuit. D1161 : le décideur de l'État le calcule.
    let envois = std::sync::Mutex::new(moteur::decideur_etat::EnvoisBastions::nouveaux(
        d,
        r,
        &bastions,
        &en_service,
        &res,
    ));
    let envoi = |_t: i64| -> Vec<moteur::trains_etat::DemandeEnvoi> {
        envois.lock().unwrap_or_else(|e| e.into_inner()).lot()
    };
    // D1155 : un train d'État prend toutes les lignes ouvertes (les deux de la Capitale comprises), moins celles des
    // trains des joueurs.
    let places = |k: usize, t: i64| -> u32 {
        let id = moteur::superviseurs::cible(k);
        if prises.contains(&id) {
            return 0;
        }
        let pct = coups
            .get(k)
            .map_or(100.0, |c| moteur::superviseurs::etat(&rs(k), c, t).pct);
        let totales = moteur::lignes::totales(rl, moteur::lignes::niveau(d, &niveaux, k));
        moteur::lignes::ouvertes(rl, totales, pct)
    };
    let joueurs = crate::lignes::occupees(&mut *connexion, planete, instant).await?;
    // D1160 : les plaques que la Capitale envoie à chaque gare de Superviseur (D1161 : par le décideur).
    let superviseurs: Vec<(moteur::superviseurs::ReglesSuperviseurs, f64, bool)> =
        (0..d.carte.superviseurs.len())
            .map(|k| {
                let r = rs(k);
                let pct = coups
                    .get(k)
                    .map_or(100.0, |c| moteur::superviseurs::etat(&r, c, instant).pct);
                let prise = prises.contains(&moteur::superviseurs::cible(k));
                (r, pct, prise)
            })
            .collect();
    let plaques_gares = std::sync::Mutex::new(moteur::decideur_etat::PlaquesGares::nouvelles(
        &res,
        &superviseurs,
    ));
    let gares = |_t: i64| -> Vec<(usize, f64)> {
        plaques_gares
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .lot()
    };
    // Le contexte (des fonctions sans Sync) ne passe aucune attente.
    let passage = {
        let contexte = moteur::trains_etat::Contexte {
            hs: &hs,
            places: &places,
            joueurs: &joueurs,
            envoi: &envoi,
            gares: &gares,
            en_service: en_service.len(),
            allure,
        };
        moteur::trains_etat::avancer(d, &r.logistique, &mut res, instant, &contexte)
    };
    crate::trains_etat::inscrire(&mut *connexion, planete, &passage.registre).await?;
    let lots_arrives = passage.arrivees;
    let coinces = moteur::trains_etat::coinces(&res, &|id| hs(id, instant));
    for (rang, b) in bastions.iter_mut() {
        if coinces.contains(rang) {
            b.coupe = true;
        }
    }
    // Ce que le moteur a fait de la Capitale (son plan, son stock, la part des bastions), avec le partage des réseaux.
    let fait = std::mem::take(&mut res.production);
    res.production = Production {
        capitale: fait.capitale,
        stock: fait.stock,
        part_munitions: fait.part_munitions,
        part_carburant: fait.part_carburant,
        ..production.clone()
    };
    // D1161 : ses besoins du jour, choisis une fois par période (celle de la commande du jour), sur son stock et la caisse
    // du Trésor.
    let periode = moteur::commandes_metropoles::semaine(d, instant);
    if res.besoins_periode != Some(periode) {
        let caisse: i64 =
            sqlx::query_scalar("select coalesce((select tx from tresor where planete = $1), 0)")
                .bind(planete)
                .fetch_one(&mut *connexion)
                .await?;
        let vide = BTreeMap::new();
        let stock = res.stocks.get(moteur::registre::CAPITALE).unwrap_or(&vide);
        let visees = moteur::capitale_production::reserves(d, &besoins, plan.reserve_h);
        res.besoins = moteur::decideur_etat::besoins_du_jour(
            d,
            planete,
            periode,
            stock,
            &visees,
            caisse,
            lois.budget_front_pct,
        );
        res.besoins_periode = Some(periode);
    }
    base.besoins_capitale = res.besoins.clone();
    // D1460 : ses garnisons mangent, puis la Capitale partage les rations qu'elle a reçues.
    res.nourrir_villes(d, instant);
    let rations = res.distribuer_rations(d, &mut bastions, &en_service, instant);
    crate::trains_etat::inscrire(&mut *connexion, planete, &rations).await?;
    crate::trains_etat::ecrire_changes(&mut *connexion, planete, &res, &mut garde).await?;
    etapes::delester(base, &production, instant);
    let avant: BTreeMap<usize, bool> = bastions
        .iter()
        .map(|(&k, b)| (k, b.tombe_le.is_some()))
        .collect();
    // D1169 : les Réparateurs de l'État au travail sur un bastion posent les plaques de leur soute.
    let rr = &d.capitale.ateliers_capitale.reparateurs;
    for f in res.reparateurs.iter().filter(|f| f.au_travail(instant)) {
        let Some(k) = f
            .cible
            .strip_prefix("bastion:")
            .and_then(|k| k.parse::<usize>().ok())
        else {
            continue;
        };
        if let Some(b) = bastions.get_mut(&k) {
            let rf = b.renfort.get_or_insert_with(Default::default);
            rf.robots += f.robots(rr);
            rf.plaques += f.plaques;
        }
    }

    etapes::recevoir_livraisons(&mut *connexion, &p, &mut bastions, lots_arrives).await?;
    etapes::subir_attaques(&mut *connexion, &p, &mut bastions).await?;
    let autres =
        etapes::combattre_hordes(&mut *connexion, &p, compte_id, base, &mut bastions).await?;
    let rangs: Vec<usize> = bastions.keys().copied().collect();
    for rang in rangs {
        etapes::avancer_bastion(&p, &mut bastions, rang, instant);
    }
    // D1169 : ce que les Réparateurs ont posé sur chaque bastion (partagé entre ses flottes au prorata de leur soute) ;
    // elles repartent s'il est réparé ou tombé.
    {
        let mut bilan = moteur::trains_etat::Bilan::default();
        let mut totaux: BTreeMap<usize, f64> = BTreeMap::new();
        for f in res.reparateurs.iter().filter(|f| f.au_travail(instant)) {
            if let Some(k) = f
                .cible
                .strip_prefix("bastion:")
                .and_then(|k| k.parse::<usize>().ok())
            {
                *totaux.entry(k).or_default() += f.plaques;
            }
        }
        for f in res.reparateurs.iter_mut().filter(|f| f.au_travail(instant)) {
            let Some(k) = f
                .cible
                .strip_prefix("bastion:")
                .and_then(|k| k.parse::<usize>().ok())
            else {
                continue;
            };
            let Some(b) = bastions.get(&k) else {
                moteur::reparateurs_etat::rappeler(d, f, instant, &mut bilan);
                continue;
            };
            let avant = totaux.get(&k).copied().unwrap_or(0.0);
            let part = if avant > 1e-9 { f.plaques / avant } else { 0.0 };
            let posees = (avant - b.renfort.as_ref().map_or(0.0, |rf| rf.plaques)).max(0.0) * part;
            let pct = if b.tombe_le.is_some() {
                100.0
            } else {
                b.etat_pct
            };
            moteur::reparateurs_etat::travailler(d, f, posees, instant, pct, &mut bilan);
        }
        // D1170 : ses flottes revenues du Chantier lui rendent ce qui reste dans leur soute.
        bilan.registre.extend(crate::chantiers_etat::rendre(
            &mut res, compte_id, base, instant,
        ));
        crate::trains_etat::inscrire(&mut *connexion, planete, &bilan.registre).await?;
        crate::trains_etat::ecrire_changes(&mut *connexion, planete, &res, &mut garde).await?;
    }

    // D1198 : sans gérant (ou abandonné), ce que garde le Dépôt s'installe.
    for (&rang, b) in &mut bastions {
        b.installer_reserves(
            r.bastion(rang),
            d.capitale.ateliers_capitale.constructeur.robots_max,
            instant,
        );
    }
    etapes::ecrire_bastions(&mut *connexion, planete, &bastions, &gardes).await?;
    for (&rang, b) in &bastions {
        // Un bastion qui vient de tomber : le Canal Radio de la planète l'annonce (PNN).
        if b.tombe_le.is_some() && avant.get(&rang) == Some(&false) {
            let nom = d.carte.bastions.get(rang).map_or("", |f| f.nom.as_str());
            sqlx::query(
                "insert into nouvelles (planete, genre, pillard, origine, cible) values ($1, 'bastion_tombe', '', '', $2)",
            )
            .bind(planete)
            .bind(nom)
            .execute(&mut *connexion)
            .await?;
        }
    }

    crate::soutiens::enregistrer_autres(&mut *connexion, &autres).await?;
    // D1113 : les bastions n'usent plus les couvées qu'ils tiennent (seules les flottes des colons les abattent).
    // D847 : la prise des structures d'État, la rivalité des Essaims, et la seule mauvaise fin.
    crate::essaims::avancer(&mut *connexion, planete, &bastions, instant).await?;
    base.bastions = bastions;
    Ok(())
}

/// D862 : pour chaque bastion, la chaîne de ravitaillement est-elle coupée (la Capitale, ou le Superviseur le plus
/// proche, hors service) ? D1113 : la « pression » de la couvée n'est plus comptée.
async fn chaine(connexion: &mut sqlx::PgConnection, planete: &str) -> Resultat<Vec<bool>> {
    let d = donnees_de(planete);
    let etats =
        crate::superviseurs::etats(&mut *connexion, planete, maintenant_ms().div_euclid(1000))
            .await?;
    let capitale = etats.last().is_some_and(|e| e.hors_service());
    let mut coupes = Vec::new();
    for fiche in &d.carte.bastions {
        let sup = front::superviseur_de(d, fiche.point)
            .and_then(|rang| etats.get(rang))
            .is_some_and(|e| e.hors_service());
        coupes.push(capitale || sup);
    }
    Ok(coupes)
}

/// Un colon qui a ravitaillé un bastion ces dernières 24 h.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct ColonFront {
    pub pseudo: String,
    pub moi: bool,
    /// Ce qu'il a livré : munitions et carburant en kg, plus les plaques.
    pub kg: f64,
    #[ts(type = "number")]
    pub civisme: i64,
}

/// Une livraison en route vers un bastion, dans un convoi de l'Intendance.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct ConvoiFront {
    pub pseudo: String,
    pub moi: bool,
    pub kg: f64,
    #[ts(type = "number")]
    pub arrivee: i64,
}

/// Le front d'un bastion pour sa page (D861).
#[derive(Serialize, TS)]
#[ts(export)]
pub struct FrontBastion {
    pub bastion: usize,
    pub colons: Vec<ColonFront>,
    pub convois: Vec<ConvoiFront>,
    /// D864 : les lots en route vers lui, de la Capitale ou des colons.
    pub lots: Vec<LotFront>,
    /// D898 : les hordes de l'Essaim arrivées sur lui (2 jours, 10 au plus), de la plus récente à la plus ancienne.
    pub coups: Vec<CoupHorde>,
}

/// D898 : une horde arrivée sur un bastion : ce qu'elle lui a ôté, ou rien si sa couvée a été détruite avant.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct CoupHorde {
    #[ts(type = "number")]
    pub arrivee: i64,
    pub aerienne: bool,
    pub unites: usize,
    /// Les points d'état ôtés ; absent : la horde s'est arrêtée (couvée détruite).
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub degats: Option<f64>,
}

/// Un lot en route vers un bastion (D864) : où il est, s'il est coincé à un Superviseur en panne. D1155 : un envoi des
/// trains d'État.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct LotFront {
    /// Le colon qui l'a déposé ; rien pour un lot de la Capitale.
    #[ts(optional)]
    pub pseudo: Option<String>,
    pub moi: bool,
    pub kg: f64,
    /// La structure où il est (`capitale`, `superviseur:N` pour sa gare) ; à bord, celle d'où son train est parti.
    pub noeud: String,
    /// D1155 : à bord de ce train d'État.
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub train: Option<u32>,
    pub coince: bool,
    /// L'arrivée prévue, sans nouvelle panne.
    #[ts(type = "number")]
    pub arrivee: i64,
}

/// `GET /api/front` — pour chaque bastion de la planète du colon : qui l'a ravitaillé ces dernières 24 h, et les
/// convois de l'Intendance en route (D861). L'état des bastions est dans la base.
pub async fn front_planete(
    State(etat): State<Etat>,
    connecte: Connecte,
) -> Resultat<Json<Vec<FrontBastion>>> {
    let mut connexion = etat.base.acquire().await?;
    let planete: String = sqlx::query_scalar("select planete from bases where compte_id = $1")
        .bind(connecte.compte_id)
        .fetch_optional(&mut *connexion)
        .await?
        .ok_or(ErreurApi::Introuvable)?;
    let d = donnees_de(&planete);
    let mut parts: Vec<FrontBastion> = (0..d.carte.bastions.len())
        .map(|bastion| FrontBastion {
            bastion,
            colons: Vec::new(),
            convois: Vec::new(),
            lots: Vec::new(),
            coups: Vec::new(),
        })
        .collect();
    type Colon = (i32, String, bool, f64, i64);
    let colons: Vec<Colon> = sqlx::query_as(
        "select l.bastion, c.pseudo, l.compte_id = $2, sum(l.munitions_kg + l.carburant_kg + l.plaques), \
         sum(l.civisme)::bigint from bastion_livraisons l join comptes c on c.id = l.compte_id \
         where l.planete = $1 and l.cree_le > now() - interval '24 hours' \
         group by l.bastion, c.pseudo, l.compte_id order by 4 desc",
    )
    .bind(&planete)
    .bind(connecte.compte_id)
    .fetch_all(&mut *connexion)
    .await?;
    for (bastion, pseudo, moi, kg, civisme) in colons {
        if let Some(p) = usize::try_from(bastion).ok().and_then(|b| parts.get_mut(b)) {
            p.colons.push(ColonFront {
                pseudo,
                moi,
                kg,
                civisme,
            });
        }
    }
    // D898 : les coups des hordes sur chaque bastion (les hordes sont effacées après 2 jours ; 10 au plus).
    type Coup = (String, i64, bool, String, Option<f64>);
    let coups: Vec<Coup> = sqlx::query_as(
        "select cible, arrivee, aerienne, unites::text, degats from hordes \
         where planete = $1 and cible like 'bastion:%' and appliquee \
         order by arrivee desc",
    )
    .bind(&planete)
    .fetch_all(&mut *connexion)
    .await?;
    for (cible, arrivee, aerienne, unites, degats) in coups {
        let rang = cible
            .strip_prefix("bastion:")
            .and_then(|n| n.parse::<usize>().ok());
        if let Some(p) = rang
            .and_then(|b| parts.get_mut(b))
            .filter(|p| p.coups.len() < 10)
        {
            let unites: Vec<(String, usize)> = serde_json::from_str(&unites).unwrap_or_default();
            p.coups.push(CoupHorde {
                arrivee,
                aerienne,
                unites: unites.iter().map(|(_, n)| n).sum(),
                degats,
            });
        }
    }
    let instant = maintenant_ms().div_euclid(1000);
    type Convoi = (i32, String, bool, f64, i64);
    let convois: Vec<Convoi> = sqlx::query_as(
        "select l.bastion, c.pseudo, l.compte_id = $2, l.munitions_kg + l.carburant_kg + l.plaques, l.arrivee \
         from bastion_livraisons l join comptes c on c.id = l.compte_id \
         where l.planete = $1 and not l.appliquee and l.arrivee > $3 order by l.arrivee",
    )
    .bind(&planete)
    .bind(connecte.compte_id)
    .bind(instant)
    .fetch_all(&mut *connexion)
    .await?;
    for (bastion, pseudo, moi, kg, arrivee) in convois {
        if let Some(p) = usize::try_from(bastion).ok().and_then(|b| parts.get_mut(b)) {
            p.convois.push(ConvoiFront {
                pseudo,
                moi,
                kg,
                arrivee,
            });
        }
    }
    // D864, D1155 : les envois en route, en gare ou dans un train d'État.
    let res = crate::trains_etat::lire(&mut connexion, &planete, instant, false).await?;
    let ids: Vec<i64> = res.envois.iter().filter_map(|e| e.livraison).collect();
    let qui: Vec<(i64, String, bool)> = sqlx::query_as(
        "select l.id, c.pseudo, l.compte_id = $2 from bastion_livraisons l join comptes c on c.id = l.compte_id \
         where l.id = any($1)",
    )
    .bind(&ids)
    .bind(connecte.compte_id)
    .fetch_all(&mut *connexion)
    .await?;
    let etats = crate::superviseurs::etats(&mut connexion, &planete, instant).await?;
    let structures = moteur::superviseurs::structures(d);
    let hs = |id: &str| {
        structures
            .iter()
            .position(|(s, _)| s == id)
            .and_then(|rang| etats.get(rang))
            .is_some_and(|e| e.hors_service())
    };
    for e in &res.envois {
        let Some(b) = e.bastion else {
            continue;
        };
        let train = e
            .lieu
            .strip_prefix("train:")
            .and_then(|k| k.parse::<u32>().ok());
        let noeud = match train.and_then(|k| res.trains.iter().find(|t| t.id == k)) {
            Some(t) => moteur::trains_etat::structure(&t.gare),
            None => moteur::trains_etat::structure(&e.lieu),
        };
        let (pseudo, moi) = e
            .livraison
            .and_then(|id| qui.iter().find(|q| q.0 == id))
            .map_or((None, false), |q| (Some(q.1.clone()), q.2));
        if let Some(p) = parts.get_mut(b) {
            p.lots.push(LotFront {
                pseudo,
                moi,
                kg: e.contenu.iter().map(|(o, q)| q * d.poids_kg(o)).sum(),
                coince: train.is_none() && e.livre_le.is_none() && hs(&noeud),
                noeud,
                train,
                arrivee: moteur::trains_etat::arrivee_prevue(d, &res, e, instant),
            });
        }
    }
    Ok(Json(parts))
}

/// `GET /api/capitale/usines` — les usines de la Capitale du colon et le partage de leur production (D864), tel que
/// le serveur l'a fait au dernier passage d'un colon de la planète.
pub async fn usines(State(etat): State<Etat>, connecte: Connecte) -> Resultat<Json<Production>> {
    let mut connexion = etat.base.acquire().await?;
    let planete: String = sqlx::query_scalar("select planete from bases where compte_id = $1")
        .bind(connecte.compte_id)
        .fetch_optional(&mut *connexion)
        .await?
        .ok_or(ErreurApi::Introuvable)?;
    let instant = maintenant_ms().div_euclid(1000);
    let reseau = crate::trains_etat::lire(&mut connexion, &planete, instant, false).await?;
    let mut production = reseau.production.clone();
    if production.usines.is_empty() {
        let d = donnees_de(&planete);
        let n = d.carte.bastions.len();
        let b = moteur::capitale_production::besoins(d, n);
        let plan = moteur::capitale_production::planifier(
            d,
            &b,
            &moteur::capitale_production::niveaux_depart(d, &b),
            &moteur::capitale_production::Allure::default(),
        );
        production = moteur::logistique::repartir(
            d,
            &moteur::batiments_etat::Niveaux::new(),
            0,
            100.0,
            n,
            0,
            &BTreeMap::new(),
            (
                plan.mw,
                moteur::logistique::mw_relais(d, n, d.carte.superviseurs.len(), 0),
            ),
            true,
        );
        production.capitale = plan;
    }
    // D1165 (lot T8) : la réserve qu'elle vise pour chaque objet, et ses envois pas encore livrés.
    let d = donnees_de(&planete);
    production.reserves = moteur::capitale_production::reserves(
        d,
        &production.capitale.besoins,
        production.capitale.reserve_h,
    );
    production.en_route = reseau
        .envois
        .iter()
        .map(|e| moteur::logistique::EnvoiVu {
            bastion: e.bastion,
            lieu: e.lieu.clone(),
            vers: e.vers.clone(),
            contenu: e.contenu.clone(),
            livre_le: e.livre_le,
        })
        .collect();
    Ok(Json(production))
}

/// D1158 : les tourelles posées d'un bastion (aucune valeur : sa garnison entière, celles d'avant le lot T4), pour qu'une
/// flotte qui l'attaque ne trouve que celles-là.
pub(crate) async fn garder_tourelles_posees(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    bastion: usize,
    cible: &mut moteur::superviseurs::CibleInfra,
) -> Resultat<()> {
    let ligne: Option<(Option<f64>, f64, Option<String>, f64)> = sqlx::query_as(
        "select tourelles, escouades_perdues, (gestion->'blesses')::text, \
         coalesce((gestion->>'vivres')::float8, 0) from bastions where planete = $1 and bastion = $2",
    )
    .bind(planete)
    .bind(i32::try_from(bastion).unwrap_or(i32::MAX))
    .fetch_optional(&mut *connexion)
    .await?;
    let Some((posees, perdues, blesses, vivres)) = ligne else {
        return Ok(());
    };
    if let Some(n) = posees {
        cible
            .tourelles
            .truncate((n + 1e-6).floor().max(0.0) as usize);
    }
    // D1305 : ses escouades mortes (aux hordes, aux sabotages) ne se battent plus.
    cible.escouades = cible
        .escouades
        .saturating_sub(perdues.ceil().max(0.0) as usize);
    // D1431 : les autres se battent avec leurs blessures.
    cible.blesses = blesses.and_then(|b| serde_json::from_str(&b).ok());
    cible.nourries = vivres > 0.0;
    Ok(())
}

/// D1460 : les rations de chaque garnison de la planète : ses bastions en service (un bastion de repli n'a personne à
/// nourrir avant d'y entrer), ses villes.
pub(crate) async fn vivres(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    instant: i64,
) -> Resultat<BTreeMap<String, moteur::vivres::Vivres>> {
    let d = donnees_de(planete);
    let lignes: Vec<(i32, f64, Option<i64>)> = sqlx::query_as(
        "select bastion, coalesce((gestion->>'vivres')::float8, 0), tombe_le from bastions \
         where planete = $1",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    let bastions: BTreeMap<usize, moteur::front::EtatBastion> = lignes
        .iter()
        .map(|&(k, _, tombe_le)| {
            let mut b = moteur::front::EtatBastion::neuf(&d.front, instant);
            b.tombe_le = tombe_le;
            (k as usize, b)
        })
        .collect();
    let max = moteur::vivres::place_max(&d.front.vivres, d.front.escouades);
    let mut liste = crate::trains_etat::lire(&mut *connexion, planete, instant, false)
        .await?
        .vivres_villes(d);
    liste.extend(
        lignes
            .into_iter()
            .filter(|&(k, _, tombe_le)| {
                tombe_le.is_none() && moteur::front::en_service(d, &bastions, k as usize)
            })
            .map(|(k, rations, _)| {
                (
                    format!("bastion:{k}"),
                    moteur::vivres::Vivres { rations, max },
                )
            }),
    );
    Ok(liste)
}

/// D1460 : porte à une garnison les rations qu'un colon vient de lui livrer, et l'inscrit au registre de l'État.
pub(crate) async fn nourrir(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    base_id: Uuid,
    don: &moteur::vivres::DonRations,
    instant: i64,
) -> Resultat<()> {
    let d = donnees_de(planete);
    if let Some(k) = don
        .structure
        .strip_prefix("bastion:")
        .and_then(|k| k.parse::<i32>().ok())
    {
        sqlx::query(
            "update bastions set gestion = coalesce(gestion, '{}'::jsonb) || jsonb_build_object('vivres', \
             coalesce((gestion->>'vivres')::float8, 0) + $3) where planete = $1 and bastion = $2",
        )
        .bind(planete)
        .bind(k)
        .bind(don.rations)
        .execute(&mut *connexion)
        .await?;
    } else {
        let mut res = crate::trains_etat::lire(&mut *connexion, planete, instant, true).await?;
        res.gestions
            .entry(don.structure.clone())
            .or_default()
            .vivres += don.rations;
        crate::trains_etat::ecrire(&mut *connexion, planete, &res).await?;
    }
    let ligne = moteur::trains_etat::Inscription {
        instant,
        mouvement: moteur::registre::Mouvement::new(
            &d.flottes.unites.repas.objet,
            don.rations,
            moteur::registre::colon(&base_id.to_string()),
            format!("vivres:{}", don.structure),
            moteur::registre::Cause::LivraisonColon,
        ),
    };
    crate::trains_etat::inscrire(&mut *connexion, planete, &[ligne]).await
}

/// D1305 (Preda, 19/12 : « tout ce qui est units doit pouvoir mourir au combat ») : des escouades d'un bastion mortes
/// quand une flotte l'a saboté manquent à sa Caserne, comme celles que tuent les hordes (la Capitale en renvoie). D1431 :
/// les autres gardent leurs blessures.
pub(crate) async fn perdre_escouades_bastion(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    bastion: usize,
    pertes: moteur::rations::Pertes,
) -> Resultat<()> {
    if pertes == moteur::rations::Pertes::default() {
        return Ok(());
    }
    sqlx::query(
        "update bastions set escouades_perdues = escouades_perdues + $3, \
         gestion = (coalesce(gestion, '{}'::jsonb) - 'blesses') || $4::jsonb where planete = $1 and bastion = $2",
    )
    .bind(planete)
    .bind(i32::try_from(bastion).unwrap_or(i32::MAX))
    .bind(pertes.mortes as f64)
    .bind(match pertes.blesses {
        Some(b) => serde_json::json!({ "blesses": b }).to_string(),
        None => "{}".into(),
    })
    .execute(&mut *connexion)
    .await?;
    Ok(())
}
