//! D1827 : les attaques d'une flotte d'une autre planète sur une structure de l'État (table `sabotages`, D817, D862, D1157).
//! Avant, le combat se jouait au départ : personne ne la voyait venir, et rien de ce qu'on faisait ensuite n'y changeait.
//! Elle se joue désormais à son arrivée, avec ce qui défend alors la structure. En route, elle se voit et s'intercepte comme
//! un raid (`raids`), dont elle partage les interceptions : là, sa clé est son numéro en négatif.

use std::collections::HashMap;

use moteur::donnees::{donnees_de, Donnees};
use moteur::etat::EtatBase;
use moteur::superviseurs::CibleInfra;
use uuid::Uuid;

use crate::bases::{enregistrer, lire_etat, maintenant_ms, Horloge};
use crate::erreurs::Resultat;
use crate::raids::{AIntercepter, But, LigneBase, LigneProie, Pendante, Proie};

/// Une attaque pas encore jouée.
#[derive(sqlx::FromRow)]
struct Attaque {
    attaquant: Uuid,
    flotte: i32,
    planete: String,
    superviseur: i32,
    bastion: Option<i32>,
    infrastructure: Option<String>,
    /// L'arrivée, à l'heure du jeu de l'attaquant puis à l'heure réelle, et si elle est passée.
    arrivee: i64,
    arrivee_s: i64,
    arrivee_passee: bool,
    /// Les contre-mesures déjà tirées pour elle (les attaques parties avant D1827).
    contremesures: Option<String>,
    /// D1832 : partie avant D1827 : les dégâts de son combat, joué au départ, et les flottes en soutien d'alors.
    deja_jouee: Option<f64>,
    soutiens_d_alors: Option<String>,
}

/// Ce qu'une attaque vise.
enum Visee {
    Bastion(usize),
    Infrastructure(String),
    /// Un Superviseur, une Métropole ou la Capitale, à son rang.
    Structure(usize),
}

/// La cible d'une ligne de `sabotages`, et son identifiant (`bastion:3`, `superviseur:1`, `capitale`, `infra:<id>`).
fn visee(
    ici: &Donnees,
    (superviseur, bastion, infrastructure): (i32, Option<i32>, Option<&str>),
) -> Option<(Visee, String)> {
    if let Some(id) = infrastructure {
        let cible = moteur::infrastructures::cible(id);
        return Some((Visee::Infrastructure(id.to_string()), cible));
    }
    if let Some(n) = bastion {
        let n = usize::try_from(n).ok()?;
        return Some((Visee::Bastion(n), moteur::front::cible(n)));
    }
    let rang = usize::try_from(superviseur).ok()?;
    let (id, _) = moteur::superviseurs::structures(ici)
        .into_iter()
        .nth(rang)?;
    Some((Visee::Structure(rang), id))
}

/// Les attaques en route vers une structure de l'État de cette planète, rangées comme des pillards.
pub(crate) async fn en_route(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
) -> Resultat<Vec<LigneProie>> {
    type Ligne = (
        i64,
        String,
        String,
        String,
        i32,
        Uuid,
        i32,
        Option<i32>,
        Option<String>,
        i64,
    );
    let lignes: Vec<Ligne> = sqlx::query_as(
        "select s.id, a.nom, a.planete, a.etat::text, s.flotte, a.compte_id, s.superviseur, s.bastion, s.infrastructure, \
         s.arrivee from sabotages s join bases a on a.id = s.attaquant \
         where s.planete = $1 and not s.resolu and s.arrivee_le > now() order by s.arrivee_le",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    let ici = donnees_de(planete);
    Ok(lignes
        .into_iter()
        .filter_map(
            |(id, nom, origine, etat, flotte, compte_id, s, b, i, arrivee)| {
                let (_, cible) = visee(ici, (s, b, i.as_deref()))?;
                Some(LigneProie {
                    id: -id,
                    nom,
                    planete: origine,
                    etat,
                    flotte,
                    compte_id,
                    nom_cible: cible.clone(),
                    structure: Some(cible.clone()),
                    cible,
                    mienne: false,
                    ici: planete.to_string(),
                    depart: None,
                    arrivee,
                })
            },
        )
        .collect())
}

/// L'attaque `id`, à intercepter (verrouillée).
pub(crate) async fn a_intercepter(
    connexion: &mut sqlx::PgConnection,
    id: i64,
) -> Resultat<Option<AIntercepter>> {
    type Ligne = (i32, Uuid, String, i32, Option<i32>, Option<String>, i64);
    let ligne: Option<Ligne> = sqlx::query_as(
        "select flotte, attaquant, planete, superviseur, bastion, infrastructure, arrivee from sabotages \
         where id = $1 and not resolu for update",
    )
    .bind(id)
    .fetch_optional(&mut *connexion)
    .await?;
    Ok(
        ligne.and_then(|(flotte, attaquant, planete, s, b, i, arrivee)| {
            let (_, cible) = visee(donnees_de(&planete), (s, b, i.as_deref()))?;
            Some((
                flotte,
                attaquant,
                cible.clone(),
                cible,
                planete,
                None,
                arrivee,
            ))
        }),
    )
}

/// L'attaque que mène la flotte `flotte` de ce compte (verrouillée).
pub(crate) async fn en_route_de(
    connexion: &mut sqlx::PgConnection,
    compte_id: Uuid,
    flotte: i32,
) -> Resultat<Option<i64>> {
    Ok(sqlx::query_scalar(
        "select s.id from sabotages s join bases b on b.id = s.attaquant \
         where b.compte_id = $1 and s.flotte = $2 and not s.resolu for update of s",
    )
    .bind(compte_id)
    .bind(flotte)
    .fetch_optional(connexion)
    .await?)
}

/// Elle a fait demi-tour : elle est à son escale à `retour`.
pub(crate) async fn revenir(
    connexion: &mut sqlx::PgConnection,
    id: i64,
    retour: i64,
    instant: i64,
) -> Resultat<()> {
    sqlx::query(
        "update sabotages set arrivee = $2, arrivee_le = now() + make_interval(secs => $3) where id = $1",
    )
    .bind(id)
    .bind(retour)
    .bind((retour - instant).max(0) as f64)
    .execute(connexion)
    .await?;
    Ok(())
}

/// Une flotte part attaquer la structure `cible` : sa ligne, puis les embuscades tendues sur sa route (D691).
pub(crate) async fn partir(
    pool: &sqlx::PgPool,
    mut transaction: sqlx::Transaction<'_, sqlx::Postgres>,
    (base_id, base, flotte): (Uuid, &EtatBase, usize),
    (planete, cible): (&str, &str),
    (instant, arrivee): (i64, i64),
) -> Resultat<()> {
    let rang = moteur::superviseurs::rang_de(donnees_de(planete), cible);
    let id: i64 = sqlx::query_scalar(
        "insert into sabotages (attaquant, flotte, planete, superviseur, bastion, infrastructure, arrivee, arrivee_le, \
         degats) values ($1, $2, $3, $4, $5, $6, $7, now() + make_interval(secs => $8), 0) returning id",
    )
    .bind(base_id)
    .bind(i32::try_from(flotte).unwrap_or(0))
    .bind(planete)
    .bind(rang.and_then(|r| i32::try_from(r).ok()).unwrap_or(-1))
    .bind(moteur::front::bastion_de(cible).and_then(|k| i32::try_from(k).ok()))
    .bind(moteur::infrastructures::de_cible(cible))
    .bind(arrivee)
    .bind((arrivee - instant).max(0) as f64)
    .fetch_one(&mut *transaction)
    .await?;
    enregistrer(&mut transaction, base_id, base).await?;
    transaction.commit().await?;
    // L'attaque est partie, quoi qu'il arrive ensuite.
    if let Err(erreur) = guetter(pool, id, instant).await {
        tracing::error!("attaque {id} : embuscades non tendues : {erreur}");
    }
    if let Err(erreur) = resoudre_une(pool, id).await {
        tracing::error!("attaque {id} : alerte non donnée : {erreur}");
    }
    Ok(())
}

/// Les flottes en embuscade de la planète visée guettent sa route.
async fn guetter(pool: &sqlx::PgPool, id: i64, instant: i64) -> Resultat<()> {
    let mut transaction = pool.begin().await?;
    let Some((flotte, attaquant, cible, _, planete, _, _)) =
        a_intercepter(&mut transaction, id).await?
    else {
        return Ok(());
    };
    let (nom, origine, texte): (String, String, String) =
        sqlx::query_as("select nom, planete, etat::text from bases where id = $1")
            .bind(attaquant)
            .fetch_one(&mut *transaction)
            .await?;
    let base = lire_etat(&texte)?;
    let n = usize::try_from(flotte).unwrap_or(usize::MAX);
    if let Some((route, ville, _)) = crate::raids::raid_en_route(&base, n, &cible, None) {
        let depuis = donnees_de(&planete).carte.villes.get(&ville);
        let proie = Proie {
            raid: -id,
            pillard: &nom,
            planete: &origine,
            cible: &cible,
            depuis: depuis.copied().unwrap_or(route.point),
            route: &route,
        };
        crate::raids::guetter(&mut transaction, &planete, attaquant, &proie, instant).await?;
    }
    transaction.commit().await?;
    Ok(())
}

/// Joue tout ce qui est dû : les interceptions dont l'heure est venue, et les attaques arrivées. Une attaque qui échoue
/// n'arrête pas les autres : elle est notée, et reprise au passage suivant. Rend combien en ont été reprises.
pub async fn avancer(pool: &sqlx::PgPool) -> Resultat<usize> {
    let dues: Vec<i64> = sqlx::query_scalar(
        "select s.id from sabotages s where not s.resolu and (s.arrivee_le <= now() or exists ( \
           select 1 from interceptions i where i.sabotage = s.id and not i.resolu \
           and i.rencontre <= extract(epoch from now())::bigint)) order by s.arrivee_le",
    )
    .fetch_all(pool)
    .await?;
    for id in &dues {
        if let Err(erreur) = resoudre_une(pool, *id).await {
            tracing::error!("attaque {id} non jouée : {erreur}");
        }
    }
    Ok(dues.len())
}

/// L'attaque est jouée, avec ces dégâts (0 : elle n'a pas eu lieu, ou la structure a tout encaissé).
async fn finie(connexion: &mut sqlx::PgConnection, id: i64, degats: f64) -> Resultat<()> {
    sqlx::query("update sabotages set resolu = true, degats = $2 where id = $1")
        .bind(id)
        .bind(degats)
        .execute(&mut *connexion)
        .await?;
    sqlx::query("update interceptions set resolu = true where sabotage = $1 and not resolu")
        .bind(id)
        .execute(&mut *connexion)
        .await?;
    Ok(())
}

/// Joue ce qui est dû sur l'attaque `id` : ses interceptions, puis le combat contre la structure si elle est arrivée.
pub(crate) async fn resoudre_une(pool: &sqlx::PgPool, id: i64) -> Resultat<()> {
    let mut transaction = pool.begin().await?;
    let ligne: Option<Attaque> = sqlx::query_as(
        "select attaquant, flotte, planete, superviseur, bastion, infrastructure, arrivee, \
         floor(extract(epoch from arrivee_le))::bigint as arrivee_s, arrivee_le <= now() as arrivee_passee, \
         contremesures::text as contremesures, case when ancienne then degats end as deja_jouee, \
         case when ancienne then soutiens::text end as soutiens_d_alors \
         from sabotages where id = $1 and not resolu for update skip locked",
    )
    .bind(id)
    .fetch_optional(&mut *transaction)
    .await?;
    let Some(l) = ligne else {
        return Ok(());
    };
    let ici = donnees_de(&l.planete);
    let vers = visee(ici, (l.superviseur, l.bastion, l.infrastructure.as_deref()));
    let Some((vers, cible)) = vers else {
        finie(&mut transaction, id, 0.0).await?;
        transaction.commit().await?;
        return Ok(());
    };
    let pendantes: Vec<Pendante> = sqlx::query_as(
        "select id, intercepteur, flotte, rencontre, signale from interceptions \
         where sabotage = $1 and not resolu order by rencontre, id for update",
    )
    .bind(id)
    .fetch_all(&mut *transaction)
    .await?;
    let soutiens: Vec<(Uuid, i32)> = sqlx::query_as(
        "select couvreur, flotte from soutiens where planete = $1 and structure = $2 order by couvreur, flotte",
    )
    .bind(&l.planete)
    .bind(&cible)
    .fetch_all(&mut *transaction)
    .await?;
    let mut ids = vec![l.attaquant];
    ids.extend(pendantes.iter().map(|p| p.1));
    ids.extend(soutiens.iter().map(|s| s.0));
    ids.sort_unstable();
    ids.dedup();
    let lignes: Vec<LigneBase> = sqlx::query_as(
        "select id, compte_id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
         from bases where id = any($1) order by id for update",
    )
    .bind(&ids)
    .fetch_all(&mut *transaction)
    .await?;
    let Some(a) = lignes.iter().find(|b| b.0 == l.attaquant) else {
        return Ok(());
    };
    let horloge = Horloge {
        decalage_s: a.5,
        vitesse: a.6,
        vitesse_depuis: a.7,
    };
    let mut maintenant = horloge.heure(maintenant_ms());
    if l.arrivee_passee {
        maintenant = maintenant.max(l.arrivee);
    }
    let n = usize::try_from(l.flotte).unwrap_or(usize::MAX);
    let mut etats: HashMap<Uuid, EtatBase> = HashMap::new();
    for b in &lignes {
        etats.insert(b.0, lire_etat(&b.4)?);
    }
    let mut changees: Vec<Uuid> = Vec::new();
    crate::raids::semer(
        &mut transaction,
        &pendantes,
        (-id, &a.2),
        (l.arrivee, maintenant),
        &mut etats,
        &mut changees,
    )
    .await?;
    let but = But {
        id: cible.clone(),
        depart: None,
        nom: &cible,
        base: None,
    };
    for &(interception, intercepteur, fl, rencontre, _) in &pendantes {
        if rencontre > maintenant.min(l.arrivee) {
            break;
        }
        let Some(i) = lignes.iter().find(|b| b.0 == intercepteur) else {
            continue;
        };
        crate::raids::jouer_interception(
            &mut transaction,
            interception,
            -id,
            (a, i),
            &but,
            &mut etats,
            n,
            usize::try_from(fl).unwrap_or(usize::MAX),
            rencontre,
        )
        .await?;
        for b in [intercepteur, l.attaquant] {
            if !changees.contains(&b) {
                changees.push(b);
            }
        }
    }
    // Tombée en route, la flotte est rapatriée : il n'y a plus d'attaque.
    let sur_la_route = |etats: &HashMap<Uuid, EtatBase>| {
        etats
            .get(&l.attaquant)
            .and_then(|e| crate::raids::raid_en_route(e, n, &cible, None))
            .map(|(route, _, _)| route)
    };
    let route = sur_la_route(&etats);
    if route.is_some() && !l.arrivee_passee {
        crate::raids::signaler(
            &mut transaction,
            &pendantes,
            &lignes,
            (-id, l.attaquant, n),
            maintenant,
            &mut etats,
            &mut changees,
        )
        .await?;
        crate::raids::sauver(&mut transaction, &etats, &changees).await?;
        transaction.commit().await?;
        return Ok(());
    }
    crate::raids::lacher(&pendantes, -id, &mut etats, &mut changees);
    let rentree = route.as_ref().is_some_and(|r| r.demi_tour.is_some());
    if rentree {
        if let Some(base) = etats.get_mut(&l.attaquant) {
            moteur::raids::rentrer(base, n);
            // Sa charge de brèche n'a pas servi (D1458).
            if let Visee::Infrastructure(infra) = &vers {
                moteur::barrages::reprendre_charge(ici, base, n, infra);
            }
        }
        changees.push(l.attaquant);
    }
    if route.is_none() || rentree {
        finie(&mut transaction, id, 0.0).await?;
    } else {
        let sur_place = Arrivee {
            id,
            vers: &vers,
            cible: &cible,
            a,
            n,
            soutiens: &soutiens,
            lignes: &lignes,
        };
        porter(&mut transaction, &l, sur_place, &mut etats, &mut changees).await?;
    }
    crate::raids::sauver(&mut transaction, &etats, &changees).await?;
    transaction.commit().await?;
    Ok(())
}

/// Une attaque arrivée devant sa structure.
struct Arrivee<'a> {
    id: i64,
    vers: &'a Visee,
    cible: &'a str,
    /// L'attaquant et sa flotte.
    a: &'a LigneBase,
    n: usize,
    soutiens: &'a [(Uuid, i32)],
    lignes: &'a [LigneBase],
}

/// La structure telle qu'elle est à l'arrivée de l'attaque : son niveau, ses tourelles, ses escouades.
async fn defenses(
    c: &mut sqlx::PgConnection,
    planete: &str,
    vers: &Visee,
    cible: &str,
    instant: i64,
) -> Resultat<Option<CibleInfra>> {
    let ici = donnees_de(planete);
    let niveaux = crate::front::niveaux_chantiers(&mut *c, planete).await?;
    Ok(match vers {
        Visee::Infrastructure(id) => moteur::infrastructures::cible_infra(ici, id),
        Visee::Bastion(k) => {
            let mut combat = moteur::front::cible_infra(ici, &niveaux, *k);
            if let Some(x) = combat.as_mut() {
                crate::front::garder_tourelles_posees(&mut *c, planete, *k, x).await?;
            }
            combat
        }
        Visee::Structure(rang) => {
            let mut combat = moteur::superviseurs::cible_infra(ici, &niveaux, *rang);
            if let Some(x) = combat.as_mut() {
                // D1303 : une ville n'a que ce que son gérant a laissé en place.
                crate::trains_etat::lire(&mut *c, planete, instant, false)
                    .await?
                    .equiper(ici, cible, x);
            }
            combat
        }
    })
}

/// Le combat contre la structure, et tout ce qu'il change : la structure, la flotte qui rentre, celles venues en soutien, le
/// butin d'une mine, et la nouvelle de PNN.
async fn porter(
    c: &mut sqlx::PgConnection,
    l: &Attaque,
    ou: Arrivee<'_>,
    etats: &mut HashMap<Uuid, EtatBase>,
    changees: &mut Vec<Uuid>,
) -> Resultat<()> {
    let (a, n, cible) = (ou.a, ou.n, ou.cible);
    let ici = donnees_de(&l.planete);
    for id in std::iter::once(l.attaquant).chain(ou.soutiens.iter().map(|s| s.0)) {
        if let Some(b) = etats.get_mut(&id) {
            if b.calcule_le < l.arrivee {
                moteur::temps::avancer_avec(b.donnees(), b, l.arrivee);
            }
        }
        if !changees.contains(&id) {
            changees.push(id);
        }
    }
    let Some(mut combat) = defenses(&mut *c, &l.planete, ou.vers, cible, l.arrivee_s).await? else {
        if let Some(b) = etats.get_mut(&l.attaquant) {
            moteur::raids::rentrer(b, n);
        }
        return finie(c, ou.id, 0.0).await;
    };
    // D1122 : les flottes en soutien, sur place à cet instant ; la ligne d'une flotte partie ailleurs s'efface.
    let mut postes: Vec<(Uuid, usize)> = Vec::new();
    for &(couvreur, fl) in ou.soutiens {
        let k = usize::try_from(fl).unwrap_or(usize::MAX);
        let Some((b, f)) = etats
            .get(&couvreur)
            .and_then(|b| Some((b, b.flottes.get(k)?)))
        else {
            continue;
        };
        if !f
            .couverture
            .as_ref()
            .is_some_and(|x| x.structure && x.base == cible)
        {
            // D1832 : seulement cette ligne-ci : la flotte vient peut-être de partir en soutenir une autre.
            sqlx::query(
                "delete from soutiens where couvreur = $1 and flotte = $2 and planete = $3 and structure = $4",
            )
            .bind(couvreur)
            .bind(fl)
            .bind(&l.planete)
            .bind(cible)
            .execute(&mut *c)
            .await?;
        } else if moteur::couvertures::en_soutien(b.donnees(), f, cible) {
            combat.soutiens.push(f.clone());
            postes.push((couvreur, k));
        }
    }
    // D1832 : partie avant D1827, elle s'est battue au départ, contre les flottes d'alors.
    if l.deja_jouee.is_some() {
        postes.clear();
        let alors: Vec<crate::soutiens::Poste> = l
            .soutiens_d_alors
            .as_deref()
            .and_then(|t| serde_json::from_str(t).ok())
            .unwrap_or_default();
        combat.soutiens = alors.into_iter().map(|p| p.copie).collect();
    }
    // Les verrous dans l'ordre où un colon les prend en jouant : le front, les trains de l'État, puis les contre-mesures.
    match ou.vers {
        Visee::Bastion(_) => {
            sqlx::query("select 1 from bastions where planete = $1 order by bastion for update")
                .bind(&l.planete)
                .execute(&mut *c)
                .await?;
        }
        Visee::Structure(_) if moteur::gestion_structures::est_ville(cible) => {
            sqlx::query("select 1 from etat_trains where planete = $1 for update")
                .bind(&l.planete)
                .execute(&mut *c)
                .await?;
        }
        _ => {}
    }
    let Some(base) = etats.get_mut(&l.attaquant) else {
        return Ok(());
    };
    let flotte = base.flottes.get(n).cloned();
    // Sa route, avant que le combat ne la ramène à son escale.
    let route = crate::raids::raid_en_route(base, n, cible, None);
    let d = base.donnees();
    // D1821 : son système contre-mesure, contre les missiles de la flotte.
    if l.contremesures.is_some() {
        combat.contremesures = crate::contremesures::relire(l.contremesures.as_deref());
    } else {
        crate::contremesures::armer(&mut *c, &l.planete, cible, &mut combat).await?;
        let vue = (&*base, n);
        crate::contremesures::engager(&mut *c, &l.planete, cible, vue, &combat, l.arrivee).await?;
    }
    let subis = |combat: &CibleInfra| {
        base.flottes.get(n).map_or(0.0, |f| {
            moteur::combat::infrastructure(d, f, combat, (l.arrivee, n)).0
        })
    };
    let mut degats = subis(&combat);
    // D1828 : ce que les flottes en soutien lui ont épargné.
    let epargnes = if postes.is_empty() {
        0.0
    } else {
        let mut seule = combat.clone();
        seule.soutiens.clear();
        (subis(&seule) - degats).max(0.0)
    };
    if let Visee::Infrastructure(id) = ou.vers {
        degats = moteur::barrages::avec_charge(ici, id, degats);
    }
    degats = l.deja_jouee.unwrap_or(degats);
    // D1829 : c'est la cible de l'opération de la semaine que mène sa planète ; on ne lui ôte pas plus que ce qui lui reste.
    let operation = match ou.vers {
        Visee::Structure(rang) if l.deja_jouee.is_none() => {
            crate::operations::visant(&mut *c, &l.planete, cible, l.arrivee_s)
                .await?
                .filter(|o| o.planete == a.3)
                .map(|o| (*rang, o))
        }
        _ => None,
    };
    let compte = match &operation {
        Some((rang, _)) => crate::superviseurs::etats(&mut *c, &l.planete, l.arrivee_s)
            .await?
            .get(*rang)
            .map_or(degats, |e| degats.min(e.pct)),
        None => 0.0,
    };
    finie(&mut *c, ou.id, degats).await?;
    // L'état où l'attaque la laisse.
    let pct = match ou.vers {
        Visee::Infrastructure(id) => {
            crate::infrastructures::etats(&mut *c, &l.planete, l.arrivee_s)
                .await?
                .get(id)
                .copied()
                .unwrap_or(100.0)
        }
        Visee::Structure(rang) => crate::superviseurs::etats(&mut *c, &l.planete, l.arrivee_s)
            .await?
            .get(*rang)
            .map_or(100.0, |e| e.pct),
        Visee::Bastion(_) => crate::contremesures::etat_de(&mut *c, &l.planete, cible).await?,
    };
    let (rang, autre) = match ou.vers {
        Visee::Structure(rang) if cible.starts_with("superviseur:") => (*rang, None),
        Visee::Structure(rang) => (*rang, Some(cible.to_string())),
        _ => (0, Some(cible.to_string())),
    };
    let (_, mortes) = moteur::superviseurs::rentrer_avec_pertes(
        d,
        base,
        n,
        (rang, autre),
        pct,
        Some(&combat),
        l.arrivee,
    );
    if let Some((_, o)) = &operation {
        let geste = (moteur::operations::Geste::Degat, compte);
        crate::operations::compter(
            &mut *c,
            o,
            (l.attaquant, &a.3, &mut *base),
            geste,
            None,
            l.arrivee_s,
        )
        .await?;
    }
    match ou.vers {
        // D1805 : un Raider repart avec l'exotique de la mine ; D1831 : par la route, et on peut le lui reprendre.
        Visee::Infrastructure(infra) => {
            let pille = crate::metiers::piller_mine(
                &mut *c,
                (l.attaquant, base, n),
                (&l.planete, infra),
                pct,
                (l.arrivee, l.arrivee_s),
            )
            .await?;
            if let (false, Some((route, ville, _))) = (pille.is_empty(), route) {
                let depuis = ici.carte.villes.get(&ville).copied();
                let depuis = depuis.unwrap_or(route.point);
                let retour =
                    moteur::raids::repartir_charge(d, base, n, route, depuis, pille, l.arrivee);
                if let Some(retour) = retour {
                    sqlx::query(
                        "insert into sabotages (attaquant, flotte, planete, superviseur, infrastructure, arrivee, \
                         arrivee_le, degats) select attaquant, flotte, planete, superviseur, infrastructure, $2, \
                         arrivee_le + make_interval(secs => $3), 0 from sabotages where id = $1",
                    )
                    .bind(ou.id)
                    .bind(retour)
                    .bind((retour - l.arrivee).max(0) as f64)
                    .execute(&mut *c)
                    .await?;
                }
            }
        }
        // D1305 : ses escouades mortes au combat manquent à sa Caserne ; D1304 : celles d'une ville aussi.
        Visee::Bastion(k) => {
            crate::front::perdre_escouades_bastion(&mut *c, &l.planete, *k, mortes).await?;
        }
        Visee::Structure(_) if moteur::gestion_structures::est_ville(cible) => {
            let mut res = crate::trains_etat::lire(&mut *c, &l.planete, l.arrivee_s, true).await?;
            res.perdre_escouades(cible, mortes);
            crate::trains_etat::ecrire(&mut *c, &l.planete, &res).await?;
        }
        Visee::Structure(_) => {}
    }
    let trace = base
        .combats
        .last()
        .filter(|x| x.instant == l.arrivee && x.structure.is_some())
        .cloned();
    let mut defenseurs: Vec<&str> = Vec::new();
    if let Some(trace) = &trace {
        // D1828 : les flottes venues en soutien gardent leurs dégâts, revoient le combat, et la ligue Support paie les siennes.
        let rangs = moteur::combat::rangs_soutiens(ici, trace, &combat.soutiens);
        let vehicules: usize = rangs.iter().map(std::iter::ExactSizeIterator::len).sum();
        let a_reparer = flotte
            .as_ref()
            .map_or(0.0, |f| moteur::metiers::part_a_reparer(ici, f, trace));
        for (&(couvreur, k), rangs) in postes.iter().zip(rangs) {
            let part = rangs.len() as f64 / vehicules.max(1) as f64;
            let Some(b) = etats.get_mut(&couvreur) else {
                continue;
            };
            let d = b.donnees();
            let otes = moteur::couvertures::defendre_structure(
                d,
                b,
                k,
                trace,
                rangs,
                (&a.2, &a.3),
                (epargnes * part, a_reparer),
            );
            if let Some((_, o)) = &operation {
                let geste = (moteur::operations::Geste::Ote, otes);
                crate::operations::compter(
                    &mut *c,
                    o,
                    (couvreur, &l.planete, &mut *b),
                    geste,
                    Some(&a.2),
                    l.arrivee_s,
                )
                .await?;
            }
            // D1832 : une attaque pour rire, dont l'attaquant repart sans rien à réparer, ne rapporte pas de réputation.
            if otes * a_reparer > 0.0 {
                let gain = d.capitale.reputation.soutien;
                moteur::capitale::reputation(b, "soutien", gain, l.arrivee);
            }
            if let Some(nom) = ou.lignes.iter().find(|b| b.0 == couvreur) {
                if !defenseurs.contains(&nom.2.as_str()) {
                    defenseurs.push(&nom.2);
                }
            }
        }
    }
    // D1832 : celle-là, PNN l'a déjà annoncée, à son départ.
    if l.deja_jouee.is_some() {
        return Ok(());
    }
    // D817, D826 : PNN l'annonce à toute la planète, à l'heure de l'attaque. Repoussée par des colons, elle les nomme.
    let repoussee = trace.is_some_and(|t| t.flotte_detruite) && !defenseurs.is_empty();
    let defenseurs = defenseurs.join(", ");
    let superviseur = match ou.vers {
        Visee::Structure(rang) => Some(*rang),
        _ => None,
    };
    let nouvelle = crate::superviseurs::Nouvelle {
        planete: &l.planete,
        genre: if repoussee { "defense" } else { "sabotage" },
        pillard: &a.2,
        origine: &a.3,
        superviseur: superviseur.filter(|_| !repoussee),
        cible: (repoussee || !cible.starts_with("superviseur:")).then_some(cible),
        defenseur: repoussee.then_some(defenseurs.as_str()),
        dans_s: (l.arrivee_s - maintenant_ms().div_euclid(1000)).min(0) as f64,
    };
    crate::superviseurs::annoncer(c, &nouvelle).await
}
