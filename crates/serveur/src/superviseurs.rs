//! L'état des Superviseurs (BIBLE §12.2, D817) : l'infrastructure de la carte que l'autre planète peut
//! attaquer. Une flotte armée en escale dans une Métropole d'une autre planète part saboter un de ses
//! Superviseurs ; PNN (Preda Network News) l'annonce à toute la planète à l'heure de l'attaque. Tombé à 0 %,
//! le Superviseur coupe les colons de son rayon des infos de la planète et du tchat (Canal Radio). Le moteur
//! calcule l'état à partir des coups ; le serveur les garde.

use std::time::Duration;

use axum::extract::{Path, State};
use axum::Json;
use moteur::donnees::donnees_de;
use moteur::superviseurs::{Coup, EtatSuperviseur, ReglesSuperviseurs};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::{lire_etat, maintenant_ms, regle, temps_reglable, Horloge, ReponseBase};
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Les chiffres des Superviseurs (les mêmes sur toutes les planètes).
pub fn regles() -> &'static ReglesSuperviseurs {
    &moteur::donnees::donnees().flottes.combat.sabotage
}

/// D936 : les règles des Superviseurs de la planète, chacun avec le Radar de sa région (projets de la Capitale).
pub async fn regles_radar(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
) -> Resultat<ReglesSuperviseurs> {
    let niveaux = crate::front::niveaux_chantiers(connexion, planete).await?;
    Ok(regles().par_region(donnees_de(planete), &niveaux))
}

/// Les Superviseurs d'une planète : leur état, par rang.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct Superviseurs {
    /// Par rang : les Superviseurs, puis les Métropoles et la Capitale (D829).
    pub etats: Vec<EtatSuperviseur>,
    /// Les structures d'État, par rang : `superviseur:N`, `metropole:ID`, `capitale` (D829).
    pub structures: Vec<String>,
    /// Leur rayon, en unités de carte.
    pub rayon_u: f64,
    /// D847 : celles que l'Essaim de la planète a prises (hors service tant qu'il les tient).
    pub prises: Vec<String>,
    /// D891 : par Superviseur, les frais d'acheminement prélevés sur les dépôts des colons ces dernières 24 h (sa Douane).
    #[ts(type = "Array<number>")]
    pub taxes_24h: Vec<i64>,
    /// D1160 : par Superviseur, les plaques de sa gare pour se réparer.
    pub plaques_gares: Vec<f64>,
}

/// Envoyer une flotte en escale saboter un Superviseur de cette planète (D817).
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeSabotage {
    pub flotte: usize,
    pub planete: String,
    pub superviseur: usize,
    /// D829 : une Métropole (`metropole:ID`) ou la Capitale (`capitale`) plutôt que le Superviseur ; D862 : un
    /// bastion (`bastion:N`, à partir de 0).
    #[serde(default)]
    #[ts(optional)]
    pub cible: Option<String>,
    /// D1837 : par la route discrète (les Raiders), ou par le couloir `par`, choisi sur la carte d'un détecteur de radar.
    #[serde(default)]
    #[ts(optional, as = "Option<bool>")]
    pub discrete: bool,
    #[serde(default)]
    #[ts(optional, type = "[number, number]")]
    pub par: Option<moteur::donnees::Point>,
}

/// L'heure réelle, en secondes.
fn maintenant_s() -> i64 {
    maintenant_ms().div_euclid(1000)
}

/// Les coups reçus par les Superviseurs d'une planète, par rang (les 90 derniers jours : il se répare bien avant ;
/// D1127, une structure infestée laissée 90 jours sans désinfection est oubliée par l'Essaim, PROVISOIRE Q-K212).
pub(crate) async fn coups(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
) -> Resultat<Vec<Vec<Coup>>> {
    let n = moteur::superviseurs::structures(donnees_de(planete)).len();
    let lignes: Vec<(i32, i64, f64)> = sqlx::query_as(
        "select superviseur, floor(extract(epoch from arrivee_le))::bigint, degats from sabotages \
         where planete = $1 and superviseur >= 0 and arrivee_le > now() - interval '90 days'",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    let mut par_rang = vec![Vec::new(); n];
    // D827 : les brasiers des Tempêtes solaires des 7 derniers jours qui ont atteint un Superviseur.
    let ici = donnees_de(planete);
    let eteints = feux_eteints(connexion, planete).await?;
    let t = maintenant_s();
    for (rang, coup) in moteur::dangers::coups_des_brasiers(ici, &eteints, t - 7 * 86_400, t) {
        if let Some(liste) = par_rang.get_mut(rang) {
            liste.push(coup);
        }
    }
    for (rang, instant, degats_pct) in lignes {
        if let Some(liste) = usize::try_from(rang).ok().and_then(|r| par_rang.get_mut(r)) {
            liste.push(Coup {
                instant,
                degats_pct,
            });
        }
    }
    // D938 : les hordes de l'Essaim arrivées sur un Superviseur (très rarement) l'abîment comme une attaque ; D1113 : un
    // vrai combat contre lui, à son niveau et avec ses tourelles.
    // D1160 : leurs soins, avec les plaques de leur gare.
    let soins: Vec<(i32, i64, f64)> = sqlx::query_as(
        "select structure, instant, pct from soins_structures where planete = $1 and instant > $2",
    )
    .bind(planete)
    .bind(t - 90 * 86_400)
    .fetch_all(&mut *connexion)
    .await?;
    for (rang, instant, pct) in soins {
        if let Some(liste) = usize::try_from(rang).ok().and_then(|r| par_rang.get_mut(r)) {
            liste.push(Coup::soin(instant, pct));
        }
    }
    let niveaux = crate::front::niveaux_chantiers(&mut *connexion, planete).await?;
    let hordes: Vec<(String, i64, String)> = sqlx::query_as(
        "select cible, arrivee, unites::text from hordes where planete = $1 \
         and cible like 'superviseur:%' and arrivee <= $2",
    )
    .bind(planete)
    .bind(t)
    .fetch_all(&mut *connexion)
    .await?;
    for (cible, instant, unites) in hordes {
        let unites: Vec<(String, usize)> = serde_json::from_str(&unites).unwrap_or_default();
        let rang = cible
            .strip_prefix("superviseur:")
            .and_then(|n| n.parse::<usize>().ok());
        let cible = rang.and_then(|r| moteur::superviseurs::cible_infra(ici, &niveaux, r));
        if let (Some(liste), Some(cible)) = (rang.and_then(|r| par_rang.get_mut(r)), cible) {
            liste.push(Coup {
                instant,
                degats_pct: moteur::hordes::degats_superviseur(ici, &unites, &cible, instant),
            });
        }
    }
    Ok(par_rang)
}

/// Les feux de la Tempête solaire éteints sur cette planète ces 7 derniers jours (D827).
pub async fn feux_eteints(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
) -> Resultat<moteur::dangers::Eteints> {
    let lignes: Vec<(String, i64)> = sqlx::query_as(
        "select foyer, eteint_le from feux_eteints          where planete = $1 and cree_le > now() - interval '7 days'",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    Ok(lignes.into_iter().collect())
}

/// Garde les feux que la base a éteints pendant l'action (D827) : le premier qui l'éteint compte.
pub async fn garder_feux_eteints(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    base_id: Uuid,
    eteints: &moteur::dangers::Eteints,
) -> Resultat<()> {
    for (foyer, le) in eteints {
        sqlx::query(
            "insert into feux_eteints (planete, foyer, eteint_le, base_id) \
             values ($1, $2, $3, $4) on conflict do nothing",
        )
        .bind(planete)
        .bind(foyer)
        .bind(le)
        .bind(base_id)
        .execute(&mut *connexion)
        .await?;
    }
    Ok(())
}

/// L'état des Superviseurs d'une planète à l'instant `t` (secondes, temps réel).
pub async fn etats(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    t: i64,
) -> Resultat<Vec<EtatSuperviseur>> {
    // D891, D892 : un Superviseur répare au niveau de son Globe, une Métropole ou la Capitale de ses Remparts.
    let niveaux = crate::front::niveaux_chantiers(&mut *connexion, planete).await?;

    // D847 : une structure prise par l'Essaim est hors service tant qu'elle n'est pas reprise.
    let prises = crate::essaims::prises(&mut *connexion, planete).await?;
    let liste = moteur::superviseurs::structures(donnees_de(planete));
    Ok(coups(&mut *connexion, planete)
        .await?
        .iter()
        .zip(liste)
        .enumerate()
        .map(|(rang, (c, (id, _)))| {
            let r = &moteur::batiments_etat::regles_structure(donnees_de(planete), &niveaux, rang);
            if prises.contains(&id) {
                EtatSuperviseur {
                    pct: 0.0,
                    infeste: false,
                }
            } else {
                moteur::superviseurs::etat(r, c, t)
            }
        })
        .collect())
}

/// Les Métropoles et la Capitale de la planète hors service à l'instant (D829), pour le moteur.
pub async fn structures_hs(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
) -> Resultat<std::collections::BTreeSet<String>> {
    let liste = moteur::superviseurs::structures(donnees_de(planete));
    let n = donnees_de(planete).carte.superviseurs.len();
    Ok(etats(connexion, planete, maintenant_s())
        .await?
        .iter()
        .zip(liste)
        .skip(n)
        .filter(|(e, _)| e.hors_service())
        .map(|(_, (id, _))| id)
        .collect())
}

/// D893 (D1000) : les barrages endommagés de la planète, réparés ou non (ceux du dernier mois), pour le moteur.
pub async fn ruptures(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
) -> Resultat<Vec<moteur::marees::Rupture>> {
    let lignes: Vec<(i16, i64, i64)> = sqlx::query_as(
        "select barrage, debut, fin from barrages_rompus where planete = $1 and fin > $2 order by debut",
    )
    .bind(planete)
    .bind(maintenant_s() - 31 * 86_400)
    .fetch_all(&mut *connexion)
    .await?;
    // D1458 : ceux que les attaques ont fait céder, en plus de ceux du panneau d'essai.
    let crues = crate::infrastructures::crues(&mut *connexion, planete, maintenant_s()).await?;
    Ok(lignes
        .into_iter()
        .map(|(barrage, debut, fin)| moteur::marees::Rupture {
            barrage: u8::try_from(barrage).unwrap_or(0),
            debut,
            fin,
        })
        .chain(crues)
        .collect())
}

/// Le Superviseur hors service qui coupe cette base des infos et du tchat de sa planète, et s'il est infesté (D1127).
pub async fn coupure(
    connexion: &mut sqlx::PgConnection,
    base_id: Uuid,
) -> Resultat<Option<(usize, bool)>> {
    let (planete, texte): (String, String) =
        sqlx::query_as("select planete, etat::text from bases where id = $1")
            .bind(base_id)
            .fetch_one(&mut *connexion)
            .await?;
    let ici = donnees_de(&planete);
    let point = lire_etat(&texte)?.position(ici);
    let etats = etats(connexion, &planete, maintenant_s()).await?;
    Ok(moteur::superviseurs::coupe(ici, regles(), point, &etats)
        .map(|rang| (rang, etats[rang].infeste)))
}

/// `GET /api/superviseurs/{planete}` — l'état des Superviseurs d'une planète (la sienne ou une autre).
pub async fn superviseurs(
    State(etat): State<Etat>,
    _connecte: Connecte,
    Path(planete): Path<String>,
) -> Resultat<Json<Superviseurs>> {
    if !moteur::donnees::PLANETES_OUVERTES.contains(&planete.as_str()) {
        return Err(ErreurApi::Invalide("planete"));
    }
    let mut connexion = etat.base.acquire().await?;
    Ok(Json(Superviseurs {
        etats: etats(&mut connexion, &planete, maintenant_s()).await?,
        structures: moteur::superviseurs::structures(donnees_de(&planete))
            .into_iter()
            .map(|(id, _)| id)
            .collect(),
        rayon_u: regles().rayon_u,
        prises: crate::essaims::prises(&mut connexion, &planete)
            .await?
            .into_iter()
            .collect(),
        taxes_24h: taxes_24h(&mut connexion, &planete).await?,
        plaques_gares: {
            let d = donnees_de(&planete);
            let lignes: Vec<(String, f64)> = sqlx::query_as(
                "select lieu, quantite from etat_stocks where planete = $1 and objet = 'plaque' and lieu like 'gare:%'",
            )
            .bind(&planete)
            .fetch_all(&mut *connexion)
            .await?;
            (0..d.carte.superviseurs.len())
                .map(|k| {
                    let gare = moteur::registre::gare(k);
                    lignes
                        .iter()
                        .find(|(l, _)| *l == gare)
                        .map_or(0.0, |(_, q)| q.max(0.0))
                })
                .collect()
        },
    }))
}

/// D891 : les frais d'acheminement prélevés par chaque Superviseur ces dernières 24 h (dépôts des colons).
async fn taxes_24h(connexion: &mut sqlx::PgConnection, planete: &str) -> Resultat<Vec<i64>> {
    let mut taxes = vec![0; donnees_de(planete).carte.superviseurs.len()];
    let lignes: Vec<(i32, i64)> = sqlx::query_as(
        "select superviseur, sum(acheminement_tx)::bigint from bastion_livraisons \
         where planete = $1 and superviseur is not null and cree_le > now() - interval '24 hours' group by superviseur",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    for (rang, tx) in lignes {
        if let Some(t) = usize::try_from(rang).ok().and_then(|r| taxes.get_mut(r)) {
            *t = tx;
        }
    }
    Ok(taxes)
}

/// `POST /api/saboter` — une flotte armée en escale part saboter un Superviseur de cette planète (D817).
/// PNN l'annoncera à toute la planète à l'heure de l'attaque.
pub async fn saboter(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeSabotage>,
) -> Resultat<Json<ReponseBase>> {
    let cle = format!("raid:{}", connecte.compte_id);
    if !etat.limites.autoriser(&cle, 30, Duration::from_secs(60)) {
        return Err(ErreurApi::TropDeDemandes);
    }
    if !moteur::donnees::PLANETES_OUVERTES.contains(&demande.planete.as_str()) {
        return Err(ErreurApi::Invalide("planete"));
    }
    crate::raids::resoudre(&etat, connecte.compte_id).await;
    let mut transaction = etat.base.begin().await?;
    type Ligne = (Uuid, String, String, String, i64, i16, i64);
    let (id, nom, planete, texte, decalage_s, vitesse, vitesse_depuis): Ligne = sqlx::query_as(
        "select id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
         from bases where compte_id = $1 for update",
    )
    .bind(connecte.compte_id)
    .fetch_optional(&mut *transaction)
    .await?
    .ok_or(ErreurApi::Introuvable)?;
    if planete == demande.planete {
        return Err(ErreurApi::Invalide("planete"));
    }
    let horloge = Horloge {
        decalage_s,
        vitesse,
        vitesse_depuis,
    };
    let instant = horloge.heure(maintenant_ms());
    let mut base = lire_etat(&texte)?;
    moteur::temps::avancer_avec(base.donnees(), &mut base, instant);
    // Comme pour raider (D687) : il faut être Major.
    if moteur::vue::grade(&base) != moteur::vue::Grade::Major {
        return Err(ErreurApi::Regle("raid_grade".into()));
    }
    let ici = donnees_de(&demande.planete);
    let d = base.donnees();
    // D1112 : la cible à son niveau (les chantiers de la planète). D1827 : le combat se joue à l'arrivée (`attaques`).
    let niveaux = crate::front::niveaux_chantiers(&mut transaction, &demande.planete).await?;
    let inconnue = || ErreurApi::Invalide("cible");
    let vise = demande.cible.as_deref();
    let flotte = demande.flotte;
    // D1837 : la route discrète se cherche avant le départ, depuis l'escale.
    let detour = if demande.discrete {
        let id = demande
            .cible
            .clone()
            .unwrap_or_else(|| moteur::superviseurs::cible(demande.superviseur));
        let point = moteur::veille::point_structure(ici, &id).ok_or_else(inconnue)?;
        let detour = crate::metiers::en_silence(
            &mut transaction,
            &base,
            flotte,
            &demande.planete,
            (point, demande.par),
            instant,
        )
        .await?;
        Some(detour)
    } else {
        None
    };
    let (cible, depart) = if let Some(bastion) = vise.and_then(moteur::front::bastion_de) {
        // D862 : un bastion du front, attaqué comme un Superviseur.
        let combat = moteur::front::cible_infra(ici, &niveaux, bastion).ok_or_else(inconnue)?;
        (
            moteur::front::cible(bastion),
            moteur::front::attaquer(d, ici, &mut base, flotte, &combat, instant),
        )
    } else if let Some(infra) = vise.and_then(moteur::infrastructures::de_cible) {
        // D1157 : une infrastructure de la carte (`infra:<id>`).
        let combat = moteur::infrastructures::cible_infra(ici, infra).ok_or_else(inconnue)?;
        let cible = moteur::infrastructures::cible(infra);
        let depart = if moteur::barrages::numero(ici, infra).is_some() {
            // D1458 : un barrage, avec une charge de brèche.
            moteur::barrages::attaquer(d, ici, &mut base, flotte, infra, &combat, instant)
        } else {
            let point = moteur::infrastructures::attaquables(ici)
                .find(|m| m.id == infra)
                .and_then(|m| moteur::infrastructures::point_mine(ici, m))
                .ok_or_else(inconnue)?;
            let vers = (cible.as_str(), point);
            moteur::infrastructures::attaquer(d, ici, &mut base, flotte, vers, &combat, instant)
        };
        (cible, depart)
    } else {
        // D829 : une Métropole ou la Capitale, à son rang parmi les structures d'État.
        let rang = match vise {
            Some(id) if !id.starts_with("superviseur:") => {
                moteur::superviseurs::rang_de(ici, id).ok_or_else(inconnue)?
            }
            _ => demande.superviseur,
        };
        let structure = moteur::superviseurs::structures(ici)
            .into_iter()
            .nth(rang)
            .map(|(id, _)| id)
            .ok_or_else(inconnue)?;
        let combat = moteur::superviseurs::cible_infra(ici, &niveaux, rang).ok_or_else(inconnue)?;
        (
            structure,
            moteur::superviseurs::partir(d, ici, &mut base, flotte, &combat, instant),
        )
    };
    let (mut arrivee, _) = depart.map_err(regle)?;
    if let Some(detour) = detour {
        arrivee = moteur::raids::en_silence(d, ici, &mut base, flotte, detour).map_err(regle)?;
    }
    crate::attaques::partir(
        &etat.base,
        transaction,
        (id, &base, flotte),
        (&demande.planete, &cible),
        (instant, arrivee),
    )
    .await?;
    // Une embuscade tendue : le radar de bord a peut-être prévenu (D692).
    let base = crate::raids::relire(&etat, id).await.unwrap_or(base);
    Ok(Json(ReponseBase {
        nom,
        planete,
        etat: base,
        maintenant: instant,
        vitesse: horloge.vitesse(),
        temps_reglable: temps_reglable(&etat, &connecte),
    }))
}

/// Une nouvelle de PNN pour une planète (D817).
pub struct Nouvelle<'a> {
    pub planete: &'a str,
    /// « sabotage », « raid », « missiles », « defense »…
    pub genre: &'a str,
    pub pillard: &'a str,
    /// La planète du pillard.
    pub origine: &'a str,
    pub superviseur: Option<usize>,
    pub cible: Option<&'a str>,
    /// D1827 : ceux qui l'ont arrêtée (genres « defense » et, s'il repartait chargé, « reprise », D1831).
    pub defenseur: Option<&'a str>,
    /// Elle paraît dans tant de secondes (l'heure de l'attaque) ; négatif : elle a paru il y a tant de
    /// secondes (un raid joué après son arrivée, D826).
    pub dans_s: f64,
}

/// PNN annonce une attaque à toute la planète, à son heure.
pub async fn annoncer(connexion: &mut sqlx::PgConnection, n: &Nouvelle<'_>) -> Resultat<()> {
    sqlx::query(
        "insert into nouvelles (planete, genre, pillard, origine, superviseur, cible, paru_le, defenseur) \
         values ($1, $2, $3, $4, $5, $6, now() + make_interval(secs => $7), $8)",
    )
    .bind(n.planete)
    .bind(n.genre)
    .bind(n.pillard)
    .bind(n.origine)
    .bind(n.superviseur.and_then(|s| i32::try_from(s).ok()))
    .bind(n.cible)
    .bind(n.dans_s)
    .bind(n.defenseur)
    .execute(&mut *connexion)
    .await?;
    Ok(())
}
