//! D1155 (lot T2) : le réseau des trains d'État d'une planète, tel que le serveur le garde (table `etat_trains`, et
//! `etat_stocks` pour les stocks de la Capitale et des mines), et ses lignes du registre (`etat_registre`).

use std::collections::BTreeMap;

use moteur::donnees::{donnees_de, Donnees};
use moteur::registre::{self, Cause, Mouvement};
use moteur::trains_etat::{Inscription, ReseauEtat};
use serde::Deserialize;

use crate::erreurs::Resultat;

/// Un lot de l'ancien acheminement (D864), repris une fois dans le réseau des trains.
#[derive(Deserialize)]
struct AncienLot {
    bastion: usize,
    munitions_kg: f64,
    carburant_kg: f64,
    #[serde(default)]
    plaques: f64,
    noeud: String,
    #[serde(default)]
    livraison: Option<i64>,
    depuis: i64,
    #[serde(default)]
    pille_le: Option<i64>,
}

#[derive(Deserialize)]
struct AncienneLogistique {
    #[serde(default)]
    prochain_envoi: i64,
    #[serde(default)]
    lots: Vec<AncienLot>,
    #[serde(default)]
    production: moteur::logistique::Production,
}

/// Le réseau neuf, avec les lots que l'ancien acheminement avait en route : chacun devient un envoi là où il était (à
/// la gare de son Superviseur, sinon à la Capitale), inscrit au registre comme une dotation (il n'y avait pas de
/// registre avant).
fn reprendre(d: &Donnees, texte: &str, instant: i64) -> (ReseauEtat, Vec<Inscription>) {
    let r = &d.front.logistique;
    let mut res = ReseauEtat::neuf(r, instant);
    let mut lignes = Vec::new();
    let Ok(ancien) = serde_json::from_str::<AncienneLogistique>(texte) else {
        return (res, lignes);
    };
    if ancien.prochain_envoi > 0 {
        res.prochain_envoi = ancien.prochain_envoi;
    }
    res.production = ancien.production;
    for lot in ancien.lots.into_iter().filter(|l| l.pille_le.is_none()) {
        let Some(point) = d.carte.bastions.get(lot.bastion).map(|b| b.point) else {
            continue;
        };
        let lieu = moteur::superviseurs::rang_vise(&lot.noeud)
            .map_or_else(|| registre::CAPITALE.to_string(), registre::gare);
        let contenu: BTreeMap<String, f64> = [
            ("munitions_normale", lot.munitions_kg),
            ("carburant", lot.carburant_kg),
            ("plaque", lot.plaques),
        ]
        .into_iter()
        .filter(|(_, q)| *q > 1e-9)
        .map(|(o, q)| (o.to_string(), q))
        .collect();
        for (o, q) in &contenu {
            lignes.push(Inscription {
                instant,
                mouvement: Mouvement::new(
                    o,
                    *q,
                    registre::CREATION.into(),
                    lieu.clone(),
                    Cause::DotationInitiale,
                )
                .par("logistique_d864"),
            });
        }
        let vers = moteur::trains_etat::gare_du_bastion(d, point);
        res.deposer(
            &lieu,
            &vers,
            Some(lot.bastion),
            contenu,
            lot.livraison,
            lot.depuis,
        );
    }
    (res, lignes)
}

/// Le réseau de la planète (verrouillé si `ecriture`). Au premier passage, il reprend l'ancien acheminement ; en
/// écriture, les lignes de cette reprise vont au registre.
pub(crate) async fn lire(
    c: &mut sqlx::PgConnection,
    planete: &str,
    instant: i64,
    ecriture: bool,
) -> Resultat<ReseauEtat> {
    Ok(lire_ou_naitre(c, planete, instant, ecriture).await?.0)
}

/// D1917 : ce que la base de données garde déjà du réseau, verrouillé depuis : seul ce qui en diffère s'écrit.
pub(crate) struct DejaGarde {
    etat: Option<String>,
    stocks: BTreeMap<String, BTreeMap<String, f64>>,
}

/// D1917 : le réseau verrouillé, et ce que la base de données en garde.
pub(crate) async fn lire_pour_ecrire(
    c: &mut sqlx::PgConnection,
    planete: &str,
    instant: i64,
) -> Resultat<(ReseauEtat, DejaGarde)> {
    let (res, connu) = lire_ou_naitre(c, planete, instant, true).await?;
    // Au premier passage, rien n'est encore gardé : tout s'écrit.
    let mut garde = DejaGarde {
        etat: None,
        stocks: BTreeMap::new(),
    };
    if connu {
        garde.etat = Some(serde_json::to_string(&res).unwrap_or_default());
        garde.stocks.clone_from(&res.stocks);
    }
    Ok((res, garde))
}

/// Le réseau, et s'il était déjà dans la base de données.
async fn lire_ou_naitre(
    c: &mut sqlx::PgConnection,
    planete: &str,
    instant: i64,
    ecriture: bool,
) -> Resultat<(ReseauEtat, bool)> {
    let d = donnees_de(planete);
    let requete = if ecriture {
        "select etat::text from etat_trains where planete = $1 for update"
    } else {
        "select etat::text from etat_trains where planete = $1"
    };
    let texte: Option<String> = sqlx::query_scalar(requete)
        .bind(planete)
        .fetch_optional(&mut *c)
        .await?;
    let mut connu = true;
    let mut res = match texte.and_then(|t| serde_json::from_str::<ReseauEtat>(&t).ok()) {
        Some(res) => res,
        None => {
            connu = false;
            let ancien: Option<String> =
                sqlx::query_scalar("select etat::text from logistique where planete = $1")
                    .bind(planete)
                    .fetch_optional(&mut *c)
                    .await?;
            let (res, lignes) = match ancien {
                Some(t) => reprendre(d, &t, instant),
                None => (ReseauEtat::neuf(&d.front.logistique, instant), Vec::new()),
            };
            if ecriture {
                inscrire(&mut *c, planete, &lignes).await?;
            }
            res
        }
    };
    let stocks: Vec<(String, String, f64)> =
        sqlx::query_as("select lieu, objet, quantite from etat_stocks where planete = $1")
            .bind(planete)
            .fetch_all(&mut *c)
            .await?;
    for (lieu, objet, q) in stocks {
        res.stocks.entry(lieu).or_default().insert(objet, q);
    }
    Ok((res, connu))
}

/// Garde le réseau et ses stocks.
pub(crate) async fn ecrire(
    c: &mut sqlx::PgConnection,
    planete: &str,
    res: &ReseauEtat,
) -> Resultat<()> {
    let mut rien = DejaGarde {
        etat: None,
        stocks: BTreeMap::new(),
    };
    ecrire_changes(c, planete, res, &mut rien).await
}

/// D1917 : garde du réseau et de ses stocks ce qui a changé depuis `garde`.
pub(crate) async fn ecrire_changes(
    c: &mut sqlx::PgConnection,
    planete: &str,
    res: &ReseauEtat,
    garde: &mut DejaGarde,
) -> Resultat<()> {
    let texte = serde_json::to_string(res).unwrap_or_default();
    if garde.etat.as_ref() != Some(&texte) {
        sqlx::query(
            "insert into etat_trains (planete, etat) values ($1, $2::jsonb) \
             on conflict (planete) do update set etat = excluded.etat where etat_trains.etat is distinct from excluded.etat",
        )
        .bind(planete)
        .bind(&texte)
        .execute(&mut *c)
        .await?;
        garde.etat = Some(texte);
    }
    // D1911 : toutes les lignes d'un coup, et seulement celles qui ont changé.
    let (mut lieux, mut objets, mut quantites) = (Vec::new(), Vec::new(), Vec::new());
    for (lieu, contenu) in &res.stocks {
        let avant = garde.stocks.get(lieu);
        for (objet, q) in contenu {
            if avant.and_then(|a| a.get(objet)) == Some(q) {
                continue;
            }
            lieux.push(lieu.as_str());
            objets.push(objet.as_str());
            quantites.push(*q);
        }
    }
    if lieux.is_empty() {
        return Ok(());
    }
    sqlx::query(
        "insert into etat_stocks (planete, lieu, objet, quantite) \
         select $1, * from unnest($2::text[], $3::text[], $4::float8[]) \
         on conflict (planete, lieu, objet) do update set quantite = excluded.quantite \
         where etat_stocks.quantite is distinct from excluded.quantite",
    )
    .bind(planete)
    .bind(&lieux)
    .bind(&objets)
    .bind(&quantites)
    .execute(&mut *c)
    .await?;
    garde.stocks.clone_from(&res.stocks);
    Ok(())
}

/// D1156 (PLAN-ECONOMIE-TERRAN § 3.3) : le minerai d'une commande du jour livrée par un colon entre dans le stock de
/// la Capitale (cause `commande_jour`). Le réseau est verrouillé le temps de l'ajout, pour qu'un passage du temps en
/// cours ne l'écrase pas.
pub(crate) async fn commande_du_jour(
    c: &mut sqlx::PgConnection,
    d: &Donnees,
    planete: &str,
    base: uuid::Uuid,
    l: &moteur::commandes_metropoles::Livraison,
    besoins: &[moteur::decideur_etat::BesoinCapitale],
    instant: i64,
) -> Resultat<()> {
    let semaine = moteur::commandes_metropoles::semaine(d, instant);
    // D1161 : un besoin de la Capitale se compte en unités de l'objet, comme son stock.
    let (objet, q) = if let Some(b) = besoins.iter().find(|b| b.id == l.commande) {
        (b.objet.clone(), l.kg)
    } else {
        let Some(commande) = d
            .metropole
            .planetes
            .iter()
            .flat_map(|p| moteur::commandes_metropoles::de_la_semaine(d, &p.id, semaine))
            .find(|c| c.id == l.commande)
        else {
            return Ok(());
        };
        // Le minerai se compte à l'unité de son objet (kg pour le vrac).
        let poids = d.poids_kg(&commande.objet);
        (
            commande.objet.clone(),
            if poids > 0.0 { l.kg / poids } else { l.kg },
        )
    };
    if q <= 1e-9 {
        return Ok(());
    }
    sqlx::query("select 1 from etat_trains where planete = $1 for update")
        .bind(planete)
        .fetch_optional(&mut *c)
        .await?;
    sqlx::query(
        "insert into etat_stocks (planete, lieu, objet, quantite) values ($1, $2, $3, $4) \
         on conflict (planete, lieu, objet) do update set quantite = etat_stocks.quantite + excluded.quantite",
    )
    .bind(planete)
    .bind(moteur::registre::CAPITALE)
    .bind(&objet)
    .bind(q)
    .execute(&mut *c)
    .await?;
    let ligne = Inscription {
        instant,
        mouvement: Mouvement::new(
            &objet,
            q,
            moteur::registre::colon(&base.to_string()),
            moteur::registre::CAPITALE.into(),
            Cause::CommandeJour,
        )
        .par(l.commande.clone()),
    };
    inscrire(c, planete, &[ligne]).await
}

/// D1161 : les besoins du jour de la Capitale de la planète (ceux que le dernier passage du front a choisis).
pub(crate) async fn besoins(
    c: &mut sqlx::PgConnection,
    planete: &str,
) -> Resultat<Vec<moteur::decideur_etat::BesoinCapitale>> {
    let texte: Option<String> =
        sqlx::query_scalar("select (etat -> 'besoins')::text from etat_trains where planete = $1")
            .bind(planete)
            .fetch_optional(&mut *c)
            .await?
            .flatten();
    Ok(texte
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default())
}

/// Inscrit au registre des lignes datées, d'un seul coup.
pub(crate) async fn inscrire(
    c: &mut sqlx::PgConnection,
    planete: &str,
    lignes: &[Inscription],
) -> Resultat<()> {
    if lignes.is_empty() {
        return Ok(());
    }
    let instants: Vec<i64> = lignes.iter().map(|l| l.instant).collect();
    let objets: Vec<String> = lignes.iter().map(|l| l.mouvement.objet.clone()).collect();
    let quantites: Vec<f64> = lignes.iter().map(|l| l.mouvement.quantite).collect();
    let de: Vec<String> = lignes.iter().map(|l| l.mouvement.de.clone()).collect();
    let vers: Vec<String> = lignes.iter().map(|l| l.mouvement.vers.clone()).collect();
    let causes: Vec<String> = lignes
        .iter()
        .map(|l| l.mouvement.cause.texte().to_string())
        .collect();
    let references: Vec<Option<String>> = lignes
        .iter()
        .map(|l| l.mouvement.reference.clone())
        .collect();
    sqlx::query(
        "insert into etat_registre (planete, instant, objet, quantite, de, vers, cause, reference) \
         select $1, * from unnest($2::bigint[], $3::text[], $4::float8[], $5::text[], $6::text[], $7::text[], \
         $8::text[])",
    )
    .bind(planete)
    .bind(&instants)
    .bind(&objets)
    .bind(&quantites)
    .bind(&de)
    .bind(&vers)
    .bind(&causes)
    .bind(&references)
    .execute(&mut *c)
    .await?;
    Ok(())
}
