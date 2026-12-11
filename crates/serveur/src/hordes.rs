//! Les hordes de l'Essaim côté serveur (D896). À chaque passage d'un colon, après le front et les couvées : chaque
//! couvée qui a produit sa horde la lance (table `hordes`), vers le bastion actif qui l'attire ou vers la base d'un
//! colon des environs, à sa mesure ; une horde vers la base du colon devient sa vague (le moteur la joue à
//! l'arrivée) ; puis la base reçoit les hordes en marche sur la planète, pour la carte. Les hordes arrivées sur un
//! bastion l'abîment dans `front::synchroniser`. Le calcul est dans `moteur::hordes`.

use moteur::donnees::{donnees_de, Donnees, Point};
use moteur::etat::{EtatBase, TUTO_LIBRE};
use moteur::hordes::{self, Horde};
use uuid::Uuid;

use crate::erreurs::Resultat;

/// Une horde arrivée sur un bastion, pas encore comptée : id, bastion, arrivée, unités.
pub(crate) type FrappeBastion = (i64, usize, i64, Vec<(String, usize)>);

fn lire_unites(texte: &str) -> Vec<(String, usize)> {
    serde_json::from_str(texte).unwrap_or_default()
}

/// Les hordes arrivées sur les bastions de la planète jusqu'à `instant`, pas encore comptées, dans l'ordre. Celles dont
/// la couvée a été détruite après leur départ s'arrêtent (D607) : elles sont marquées sans frapper.
pub(crate) async fn arrivees_bastions(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    instant: i64,
) -> Resultat<Vec<FrappeBastion>> {
    type Ligne = (i64, String, i64, String, bool);
    let lignes: Vec<Ligne> = sqlx::query_as(
        "select h.id, h.cible, h.arrivee, h.unites::text, \
         coalesce(c.detruite_le > h.depart, false) or c.ruche is null \
         from hordes h left join couvees c on c.planete = h.planete and c.ruche = h.ruche \
         where h.planete = $1 and h.cible like 'bastion:%' and not h.appliquee and h.arrivee <= $2 \
         order by h.arrivee, h.id for update of h",
    )
    .bind(planete)
    .bind(instant)
    .fetch_all(&mut *connexion)
    .await?;
    let mut frappes = Vec::new();
    for (id, cible, arrivee, unites, arretee) in lignes {
        sqlx::query("update hordes set appliquee = true where id = $1")
            .bind(id)
            .execute(&mut *connexion)
            .await?;
        let rang = cible
            .strip_prefix("bastion:")
            .and_then(|n| n.parse::<usize>().ok());
        if let (Some(rang), false) = (rang, arretee) {
            frappes.push((id, rang, arrivee, lire_unites(&unites)));
        }
    }
    Ok(frappes)
}

fn position(d: &Donnees, emplacement: Option<i64>) -> Point {
    emplacement
        .and_then(|e| u32::try_from(e).ok())
        .and_then(|e| d.emplacement(e))
        .map_or(d.carte.base, |e| e.point)
}

/// Lance les hordes prêtes, donne au colon celles qui viennent sur sa base, et lui montre celles en marche.
pub(crate) async fn avancer(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    compte_id: Uuid,
    base: &mut EtatBase,
    instant: i64,
) -> Resultat<()> {
    let d = donnees_de(planete);
    let ruptures = crate::superviseurs::ruptures(&mut *connexion, planete).await?;
    // Une vague prévue par l'ancien moteur (sans unités) laisse place aux hordes.
    if base.vague.as_ref().is_some_and(|v| v.unites.is_empty()) {
        base.vague = None;
    }
    type Couvee = (
        i32,
        i64,
        f64,
        Option<i64>,
        Option<f64>,
        Option<f64>,
        Option<i64>,
    );
    let couvees: Vec<Couvee> = sqlx::query_as(
        "select ruche, nee_le, sante, detruite_le, x, y, sortie_le from couvees where planete = $1 \
         order by ruche for update",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    let mut en_route: Vec<(i32, String)> =
        sqlx::query_as("select ruche, cible from hordes where planete = $1 and arrivee > $2")
            .bind(planete)
            .bind(instant)
            .fetch_all(&mut *connexion)
            .await?;
    type Colon = (Uuid, String, Option<i64>, Option<i64>);
    let colons: Vec<Colon> = sqlx::query_as(
        "select compte_id, nom, (etat->>'emplacement')::bigint, (etat->>'tutoriel')::bigint \
         from bases where planete = $1",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    let regles = &d.front.hordes;
    for (ruche, nee_le, sante, detruite_le, x, y, sortie_le) in couvees {
        let Ok(rang) = usize::try_from(ruche) else {
            continue;
        };
        if detruite_le.is_some() || nee_le > instant || sante <= 0.0 {
            continue;
        }
        let Some(lieu) = x
            .zip(y)
            .map(|(x, y)| [x, y])
            .or_else(|| d.carte.ruches.get(rang).copied())
        else {
            continue;
        };
        let niveau = hordes::niveau(d, nee_le, instant);
        let plein = hordes::remplissage_s(d, niveau).max(1);
        let Some(sortie_le) = sortie_le else {
            // La première fois : les couvées sont décalées, pour ne pas toutes sortir ensemble.
            let decale = instant - (i64::from(ruche).wrapping_mul(7919)).rem_euclid(plein);
            sqlx::query("update couvees set sortie_le = $3 where planete = $1 and ruche = $2")
                .bind(planete)
                .bind(ruche)
                .bind(decale)
                .execute(&mut *connexion)
                .await?;
            continue;
        };
        if instant < sortie_le + plein || en_route.iter().any(|(r, _)| *r == ruche) {
            continue;
        }
        // La cible : le bastion actif qui l'attire, sinon la base la plus proche à sa portée (pas protégée par un
        // bastion, hors prise en main, sans horde déjà en route vers elle).
        let cible: Option<(String, Point, Option<Uuid>)> =
            match hordes::bastion_attire(d, &base.bastions, lieu) {
                Some(b) => Some((format!("bastion:{b}"), d.carte.bastions[b].point, None)),
                None => colons
                    .iter()
                    .filter(|c| c.3.unwrap_or(0) >= i64::from(TUTO_LIBRE))
                    .filter(|c| {
                        let id = format!("base:{}", c.0);
                        !en_route.iter().any(|(_, x)| *x == id)
                    })
                    .map(|c| (c, position(d, c.2)))
                    .map(|(c, p)| (c, p, moteur::trajets::distance(p, lieu)))
                    .filter(|&(_, p, e)| {
                        e <= regles.portee_u
                            && hordes::bastion_attire(d, &base.bastions, p).is_none()
                    })
                    .min_by(|a, b| a.2.total_cmp(&b.2))
                    .map(|(c, p, _)| (format!("base:{}", c.0), p, Some(c.0))),
            };
        let Some((cible, point, colon)) = cible else {
            continue;
        };
        let mut aerienne = hordes::aerienne(d, rang, instant, niveau);
        if !aerienne
            && !moteur::trajets::atteignable(lieu, point, d.terrain_rompu(instant, &ruptures))
        {
            if hordes::unites(d, niveau, true).is_empty() {
                continue;
            }
            aerienne = true;
        }
        let mut unites = hordes::unites(d, niveau, aerienne);
        if let Some(colon) = colon {
            // À la mesure de la base visée, telle qu'elle est maintenant.
            let cible_etat = if colon == compte_id {
                Some(base.clone())
            } else {
                let texte: Option<String> =
                    sqlx::query_scalar("select etat::text from bases where compte_id = $1")
                        .bind(colon)
                        .fetch_optional(&mut *connexion)
                        .await?;
                texte.and_then(|t| crate::bases::lire_etat(&t).ok())
            };
            if let Some(e) = cible_etat {
                unites = hordes::a_sa_mesure(d, &e, rang, &unites, instant);
            }
        }
        let Some((chemin, arrivee)) = hordes::tracer(d, &ruptures, lieu, point, aerienne, instant)
        else {
            continue;
        };
        sqlx::query(
            "insert into hordes (planete, ruche, cible, aerienne, unites, chemin, depart, arrivee) \
             values ($1, $2, $3, $4, $5::jsonb, $6::jsonb, $7, $8)",
        )
        .bind(planete)
        .bind(ruche)
        .bind(&cible)
        .bind(aerienne)
        .bind(serde_json::to_string(&unites).unwrap_or_default())
        .bind(serde_json::to_string(&chemin).unwrap_or_default())
        .bind(instant)
        .bind(arrivee)
        .execute(&mut *connexion)
        .await?;
        sqlx::query("update couvees set sortie_le = $3 where planete = $1 and ruche = $2")
            .bind(planete)
            .bind(ruche)
            .bind(instant)
            .execute(&mut *connexion)
            .await?;
        en_route.push((ruche, cible));
    }

    // Les hordes qui viennent sur la base du colon deviennent sa vague (la plus proche d'abord).
    type Remise = (i64, i32, bool, String, i64);
    let remises: Vec<Remise> = sqlx::query_as(
        "select id, ruche, aerienne, unites::text, arrivee from hordes \
         where planete = $1 and cible = $2 and not remise order by arrivee",
    )
    .bind(planete)
    .bind(format!("base:{compte_id}"))
    .fetch_all(&mut *connexion)
    .await?;
    for (id, ruche, aerienne, unites, arrivee) in remises {
        let libre = base
            .vague
            .as_ref()
            .is_none_or(|v| v.arrivee <= base.calcule_le);
        if !libre {
            continue;
        }
        if let Ok(ruche) = usize::try_from(ruche) {
            base.vague = Some(moteur::combat::Vague {
                ruche,
                arrivee,
                unites: lire_unites(&unites),
                aerienne,
            });
        }
        sqlx::query("update hordes set remise = true where id = $1")
            .bind(id)
            .execute(&mut *connexion)
            .await?;
    }

    // Les hordes en marche (et celles arrivées depuis peu), pour la carte.
    type Ligne = (i64, i32, String, bool, String, String, i64, i64);
    let lignes: Vec<Ligne> = sqlx::query_as(
        "select id, ruche, cible, aerienne, unites::text, chemin::text, depart, arrivee from hordes \
         where planete = $1 and arrivee > $2 order by arrivee",
    )
    .bind(planete)
    .bind(instant - 600)
    .fetch_all(&mut *connexion)
    .await?;
    let moi = format!("base:{compte_id}");
    base.hordes = lignes
        .into_iter()
        .filter_map(
            |(id, ruche, cible, aerienne, unites, chemin, depart, arrivee)| {
                let ruche = usize::try_from(ruche).ok()?;
                let bastion = cible
                    .strip_prefix("bastion:")
                    .and_then(|n| n.parse::<usize>().ok());
                let nom = cible.strip_prefix("base:").and_then(|id| {
                    colons
                        .iter()
                        .find(|c| c.0.to_string() == id)
                        .map(|c| c.1.clone())
                });
                Some(Horde {
                    id,
                    ruche,
                    aerienne,
                    unites: lire_unites(&unites),
                    bastion,
                    base: nom,
                    vers_moi: cible == moi,
                    depart,
                    arrivee,
                    chemin: serde_json::from_str(&chemin).ok()?,
                })
            },
        )
        .collect();
    sqlx::query("delete from hordes where planete = $1 and arrivee < $2")
        .bind(planete)
        .bind(instant - 2 * 86_400)
        .execute(&mut *connexion)
        .await?;
    Ok(())
}

/// Essai (D897) : la Couveuse d'une couvée, pour suivre sa production depuis le panneau d'essai.
#[derive(serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct Couveuse {
    pub ruche: usize,
    pub niveau: usize,
    pub detruite: bool,
    /// Depuis quand elle remplit sa Couveuse (heure du jeu) ; absent tant qu'aucun colon n'est passé.
    #[ts(optional, type = "number")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depuis: Option<i64>,
    /// Le temps qu'il lui faut pour remplir sa Couveuse, à son niveau.
    #[ts(type = "number")]
    pub plein_s: i64,
    /// Ce qu'elle produit : une horde complète de son niveau (au sol et volante).
    pub production: Vec<(String, usize)>,
    /// Sa horde en marche, si elle en a une.
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub horde: Option<HordeEnRoute>,
}

/// Essai (D897) : une horde en marche, vue de sa couvée.
#[derive(serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct HordeEnRoute {
    /// Le bastion visé (son rang), ou le nom de la base visée.
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bastion: Option<usize>,
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
    pub aerienne: bool,
    #[ts(type = "number")]
    pub depart: i64,
    #[ts(type = "number")]
    pub arrivee: i64,
    pub unites: Vec<(String, usize)>,
}

/// Essai (D897) : les Couveuses de toutes les couvées de la planète à `instant`.
pub(crate) async fn couveuses(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    instant: i64,
) -> Resultat<Vec<Couveuse>> {
    let d = donnees_de(planete);
    let couvees: Vec<(i32, i64, Option<i64>, Option<i64>)> = sqlx::query_as(
        "select ruche, nee_le, detruite_le, sortie_le from couvees where planete = $1 order by ruche",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    type Ligne = (i32, String, bool, i64, i64, String, Option<String>);
    let marches: Vec<Ligne> = sqlx::query_as(
        "select h.ruche, h.cible, h.aerienne, h.depart, h.arrivee, h.unites::text, b.nom \
         from hordes h left join bases b on h.cible = 'base:' || b.compte_id::text \
         where h.planete = $1 and h.depart <= $2 and h.arrivee > $2",
    )
    .bind(planete)
    .bind(instant)
    .fetch_all(&mut *connexion)
    .await?;
    let mut liste = Vec::new();
    for (ruche, nee_le, detruite_le, sortie_le) in couvees {
        let Ok(rang) = usize::try_from(ruche) else {
            continue;
        };
        if nee_le > instant {
            continue;
        }
        let niveau = hordes::niveau(d, nee_le, instant);
        let horde = marches.iter().find(|m| m.0 == ruche).map(
            |(_, cible, aerienne, depart, arrivee, unites, nom)| HordeEnRoute {
                bastion: cible.strip_prefix("bastion:").and_then(|b| b.parse().ok()),
                base: nom.clone(),
                aerienne: *aerienne,
                depart: *depart,
                arrivee: *arrivee,
                unites: lire_unites(unites),
            },
        );
        liste.push(Couveuse {
            ruche: rang,
            niveau,
            detruite: detruite_le.is_some_and(|t| t <= instant),
            depuis: sortie_le,
            plein_s: hordes::remplissage_s(d, niveau).max(1),
            production: moteur::combat::horde_vague(d, niveau),
            horde,
        });
    }
    Ok(liste)
}
