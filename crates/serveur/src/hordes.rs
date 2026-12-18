//! Les hordes de l'Essaim côté serveur (D896). À chaque passage d'un colon, après le front et les couvées : chaque
//! couvée qui a produit sa horde la lance (table `hordes`), vers le bastion actif qui l'attire ou vers la base d'un
//! colon des environs, à sa mesure ; une horde vers la base du colon devient sa vague (le moteur la joue à
//! l'arrivée) ; puis la base reçoit les hordes en marche sur la planète, pour la carte. Les hordes arrivées sur un
//! bastion l'abîment dans `front::synchroniser`. Le calcul est dans `moteur::hordes`.

use moteur::donnees::{donnees_de, Donnees, Point};
use moteur::etat::{EtatBase, TUTO_LIBRE};
use moteur::gestion_structures::GestionCouvee;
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

/// D1120 : la cible d'une horde coupée qui rentre à sa couvée (« retour:<ruche> »).
const RETOUR: &str = "retour:";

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
        Option<i64>,
        String,
    );
    let couvees: Vec<Couvee> = sqlx::query_as(
        "select ruche, nee_le, sante, detruite_le, x, y, sortie_le, pause_le, gestion::text from couvees \
         where planete = $1 \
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
         from bases where planete = $1 and etat->>'detruite_le' is null",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    let regles = &d.front.hordes;
    // D1179 : les ordres de l'Esprit (front principal, part des Superviseurs, part aérienne), bornés ; aucun : les règles.
    let ordres = crate::ordres::esprit(&mut *connexion, planete, instant).await?;
    let superviseur_pct = moteur::ordres::superviseur_pct(d, &ordres);
    let part_aerienne_pct = moteur::ordres::part_aerienne_pct(d, &ordres);
    // D901 : les bases qui réveillent les couvées (hors prise en main).
    let bases_libres: Vec<Point> = colons
        .iter()
        .filter(|c| c.3.unwrap_or(0) >= i64::from(TUTO_LIBRE))
        .map(|c| position(d, c.2))
        .collect();
    for (ruche, nee_le, sante, detruite_le, x, y, sortie_le, pause_le, gestion) in couvees {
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
        // D1302 : son gérant (un compte admin, ou l'Esprit) : ses choix comptent tant qu'il ne l'a pas laissée 48 h.
        let gestion: GestionCouvee = serde_json::from_str(&gestion).unwrap_or_default();
        let gere = gestion.manuel(d, instant);
        // D902 : le temps de pondre une horde de l'Essaimoir, au rythme de ses reines.
        let plein = moteur::couvees::remplissage_s(d, nee_le, sante, instant).max(1);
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
        // D901 : inactive, sa Couveuse se met en pause ; réveillée, elle reprend où elle en était. D939 : pendant la
        // pause, elle a pondu au ralenti (`rythme_inactive`) : sa prochaine sortie avance d'autant.
        let active = hordes::active(d, &base.bastions, lieu, &bases_libres);
        let sortie_le = match (active, pause_le) {
            (false, None) => {
                sqlx::query("update couvees set pause_le = $3 where planete = $1 and ruche = $2")
                    .bind(planete)
                    .bind(ruche)
                    .bind(instant)
                    .execute(&mut *connexion)
                    .await?;
                continue;
            }
            (false, Some(_)) => continue,
            (true, Some(pause)) => {
                let lent = d.front.couvee.rythme_inactive.clamp(0.0, 1.0);
                let reprise =
                    sortie_le + ((instant - pause).max(0) as f64 * (1.0 - lent)).round() as i64;
                sqlx::query(
                    "update couvees set sortie_le = $3, pause_le = null where planete = $1 and ruche = $2",
                )
                .bind(planete)
                .bind(ruche)
                .bind(reprise)
                .execute(&mut *connexion)
                .await?;
                reprise
            }
            (true, None) => sortie_le,
        };
        // D938 : attirée par un bastion, elle pond ses hordes plus vite (une pression forte sur le front).
        let attire = hordes::bastion_attire(d, &base.bastions, lieu);
        // D1179 (E1) : le front principal de l'Esprit presse plus encore.
        let plein = match attire {
            Some(b) if ordres.front_principal == Some(b) => ((plein as f64)
                / (regles.cadence_bastion.max(1.0) * regles.cadence_front.max(1.0)))
            .round() as i64,
            Some(_) => ((plein as f64) / regles.cadence_bastion.max(1.0)).round() as i64,
            None => plein,
        }
        .max(1);
        // D902 : l'Essaimoir tient un nombre de hordes en marche en même temps.
        let en_marche = en_route.iter().filter(|(r, _)| *r == ruche).count();
        if instant < sortie_le + plein || en_marche >= moteur::couvees::hordes_max(d, niveau) {
            continue;
        }
        // D1302 : retenue par son gérant, la horde prête attend.
        if gere && gestion.retenue {
            continue;
        }
        // D1302 : la cible choisie par son gérant (une base : par son nom, hors prise en main) ; introuvable :
        // l'automatique.
        let choisie: Option<(String, Point, Option<Uuid>)> = gestion
            .cible
            .as_deref()
            .filter(|_| gere)
            .and_then(|c| match c.strip_prefix("base:") {
                Some(nom) => colons
                    .iter()
                    .find(|x| x.1 == nom && x.3.unwrap_or(0) >= i64::from(TUTO_LIBRE))
                    .map(|x| (format!("base:{}", x.0), position(d, x.2), Some(x.0))),
                None => {
                    moteur::gestion_structures::point_cible(d, c).map(|p| (c.to_string(), p, None))
                }
            });
        // La cible : le bastion actif qui l'attire, sinon la base la plus proche à sa portée (pas protégée par un
        // bastion, hors prise en main, sans horde déjà en route vers elle) ; D938 : très rarement, à la place de la
        // base, le Superviseur le plus proche à sa portée.
        // D1166 (D1164 : « causé par les zergs ») : ou l'infrastructure de la Capitale la plus proche, si elle l'est plus.
        let vers_superviseur = || {
            let libre = |id: &str| !en_route.iter().any(|(_, x)| x == id);
            let sup = hordes::superviseur_a_portee(d, lieu)
                .filter(|s| libre(&format!("superviseur:{s}")))
                .map(|s| {
                    let p = d.carte.superviseurs[s];
                    (
                        format!("superviseur:{s}"),
                        p,
                        moteur::trajets::distance(p, lieu),
                    )
                });
            let infra = hordes::infrastructure_a_portee(d, lieu)
                .map(|(id, p, e)| (moteur::infrastructures::cible(&id), p, e))
                .filter(|(id, _, _)| libre(id));
            [sup, infra]
                .into_iter()
                .flatten()
                .min_by(|a, b| a.2.total_cmp(&b.2))
                .map(|(id, p, _)| (id, p, None))
        };
        let cible: Option<(String, Point, Option<Uuid>)> = match (choisie, attire) {
            (Some(c), _) => Some(c),
            (None, attire) => match attire {
                Some(b) => Some((format!("bastion:{b}"), d.carte.bastions[b].point, None)),
                None => {
                    let base_visee = colons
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
                        .map(|(c, p, _)| (format!("base:{}", c.0), p, Some(c.0)));
                    match base_visee {
                        Some(b) if hordes::vise_superviseur_pct(rang, instant, superviseur_pct) => {
                            vers_superviseur().or(Some(b))
                        }
                        autre => autre,
                    }
                }
            },
        };
        let Some((cible, point, colon)) = cible else {
            continue;
        };
        // D1302 : la voie qu'impose son gérant, si elle a des unités pour elle.
        let mut aerienne = moteur::gestion_structures::voie(
            d,
            rang,
            instant,
            niveau,
            part_aerienne_pct,
            gestion.aerienne.filter(|_| gere),
        );
        let mut unites = hordes::unites(d, niveau, aerienne);
        // D940 (Q-K129) : sans chemin au sol, seules ses unités volantes partent ; les autres restent en stock
        // jusqu'à ce qu'un chemin existe (sa Couveuse garde cette part de sa horde).
        let mut garde = 0.0;
        if !aerienne
            && !moteur::trajets::atteignable(lieu, point, d.terrain_rompu(instant, &ruptures))
        {
            let (air, reste) = hordes::sans_chemin(d, niveau);
            if air.is_empty() {
                continue;
            }
            aerienne = true;
            unites = air;
            garde = reste;
        }
        // D1113 : contre un bastion, la couvée y jette ses masses.
        if cible.starts_with("bastion:") {
            unites = hordes::contre_bastion(d, &unites);
        }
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
        // D991 : une horde au sol sort par le Ver de sa couvée, s'il en a un près de sa cible ; D994 : jamais d'elle-même.
        let depart = if aerienne || !d.front.hordes.ver_auto {
            lieu
        } else {
            hordes::sortie_ver(d, lieu, point, niveau, d.terrain_rompu(instant, &ruptures))
                .unwrap_or(lieu)
        };
        let Some((chemin, arrivee)) =
            hordes::tracer(d, &ruptures, depart, point, aerienne, instant)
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
        if garde > 0.0 {
            sqlx::query("update couvees set sortie_le = $3 where planete = $1 and ruche = $2")
                .bind(planete)
                .bind(ruche)
                .bind(instant - (plein as f64 * garde).round() as i64)
                .execute(&mut *connexion)
                .await?;
        }
        en_route.push((ruche, cible));
    }

    // D900 : un barrage qui cède après le dernier tracé d'une horde au sol la fait repartir du point atteint.
    if let Some(derniere) = ruptures
        .iter()
        .map(|r| r.debut)
        .filter(|&t| t <= instant)
        .max()
    {
        type Marche = (i64, String, String, i64, i64, i32, String);
        let marches: Vec<Marche> = sqlx::query_as(
            "select id, cible, chemin::text, depart, coalesce(trace_le, depart), ruche, unites::text from hordes \
             where planete = $1 and not aerienne and depart < $2 and arrivee > $2 \
             and coalesce(trace_le, depart) < $3 for update",
        )
        .bind(planete)
        .bind(instant)
        .bind(derniere)
        .fetch_all(&mut *connexion)
        .await?;
        for (id, cible, chemin, depart, _, ruche, unites) in marches {
            let vers = match cible.split_once(':') {
                Some(("bastion", n)) => n
                    .parse::<usize>()
                    .ok()
                    .and_then(|b| d.carte.bastions.get(b))
                    .map(|b| b.point),
                Some(("base", c)) => colons
                    .iter()
                    .find(|x| x.0.to_string() == c)
                    .map(|x| position(d, x.2)),
                Some(("superviseur", n)) => n
                    .parse::<usize>()
                    .ok()
                    .and_then(|s| d.carte.superviseurs.get(s).copied()),
                _ => None,
            };
            let ancien: moteur::trajets::Chemin = serde_json::from_str(&chemin).unwrap_or_default();
            let nouveau =
                vers.and_then(|v| hordes::retracer(d, &ruptures, &ancien, depart, instant, v));
            if let Some((chemin, arrivee)) = nouveau {
                sqlx::query(
                    "update hordes set chemin = $2::jsonb, arrivee = $3, trace_le = $4 where id = $1",
                )
                .bind(id)
                .bind(serde_json::to_string(&chemin).unwrap_or_default())
                .bind(arrivee)
                .bind(instant)
                .execute(&mut *connexion)
                .await?;
                continue;
            }
            // D940 (Jonathan, Q-K131 : « la horde change de cible ») : plus de chemin au sol vers sa cible, elle
            // vise la plus proche qu'elle peut atteindre d'où elle est : un autre bastion en service (si elle allait
            // sur un bastion), sinon une autre base à sa portée, à sa mesure. Aucune : elle garde son ancien chemin.
            let ici = hordes::point_atteint(d, &ancien, depart, instant);
            let mut candidates: Vec<(String, Point, Option<Uuid>)> =
                if cible.starts_with("bastion:") {
                    (0..d.carte.bastions.len())
                        .filter(|&b| format!("bastion:{b}") != cible)
                        .filter(|&b| {
                            moteur::front::en_service(d, &base.bastions, b)
                                && base.bastions.get(&b).is_none_or(|e| e.tombe_le.is_none())
                        })
                        .map(|b| (format!("bastion:{b}"), d.carte.bastions[b].point, None))
                        .collect()
                } else {
                    colons
                        .iter()
                        .filter(|c| c.3.unwrap_or(0) >= i64::from(TUTO_LIBRE))
                        .map(|c| (format!("base:{}", c.0), position(d, c.2), Some(c.0)))
                        .filter(|(id, p, _)| {
                            *id != cible
                                && moteur::trajets::distance(*p, ici) <= regles.portee_u
                                && hordes::bastion_attire(d, &base.bastions, *p).is_none()
                                && !en_route.iter().any(|(_, x)| x == id)
                        })
                        .collect()
                };
            candidates.sort_by(|a, b| {
                moteur::trajets::distance(a.1, ici).total_cmp(&moteur::trajets::distance(b.1, ici))
            });
            let mut trouvee = None;
            for (nouvelle, p, colon) in candidates.into_iter().take(4) {
                if let Some(trace) = hordes::retracer(d, &ruptures, &ancien, depart, instant, p) {
                    trouvee = Some((nouvelle, trace, colon));
                    break;
                }
            }
            let Some((nouvelle, (chemin, arrivee), colon)) = trouvee else {
                // D1120 (Jonathan, 16/12, Q-K151 : « elle rentre chez elle et repartira au prochain changement de marée ») :
                // aucune autre cible : elle rentre à sa couvée ; la couvée ne ressort qu'au changement de marée qui suit.
                let couvee: Option<(i64, f64, Option<f64>, Option<f64>)> = sqlx::query_as(
                    "select nee_le, sante, x, y from couvees where planete = $1 and ruche = $2",
                )
                .bind(planete)
                .bind(ruche)
                .fetch_optional(&mut *connexion)
                .await?;
                let chez_elle = couvee.and_then(|(nee_le, sante, x, y)| {
                    let lieu = x.zip(y).map(|(x, y)| [x, y]).or_else(|| {
                        usize::try_from(ruche)
                            .ok()
                            .and_then(|r| d.carte.ruches.get(r).copied())
                    })?;
                    let trace = hordes::retracer(d, &ruptures, &ancien, depart, instant, lieu)?;
                    Some((nee_le, sante, trace))
                });
                match chez_elle {
                    Some((nee_le, sante, (chemin, arrivee))) => {
                        sqlx::query(
                            "update hordes set cible = $2, chemin = $3::jsonb, arrivee = $4, trace_le = $5, remise = false                              where id = $1",
                        )
                        .bind(id)
                        .bind(format!("{RETOUR}{ruche}"))
                        .bind(serde_json::to_string(&chemin).unwrap_or_default())
                        .bind(arrivee)
                        .bind(instant)
                        .execute(&mut *connexion)
                        .await?;
                        // La sortie suivante : au changement de marée qui suit son retour.
                        let plein =
                            moteur::couvees::remplissage_s(d, nee_le, sante, instant).max(1);
                        sqlx::query(
                            "update couvees set sortie_le = greatest(sortie_le, $3) where planete = $1 and ruche = $2",
                        )
                        .bind(planete)
                        .bind(ruche)
                        .bind(moteur::marees::fin_maree(arrivee) - plein)
                        .execute(&mut *connexion)
                        .await?;
                        en_route.retain(|(r, x)| !(*r == ruche && *x == cible));
                    }
                    None => {
                        sqlx::query("update hordes set trace_le = $2 where id = $1")
                            .bind(id)
                            .bind(instant)
                            .execute(&mut *connexion)
                            .await?;
                    }
                }
                continue;
            };
            let mut unites = lire_unites(&unites);
            if let Some(colon) = colon {
                let etat = if colon == compte_id {
                    Some(base.clone())
                } else {
                    let texte: Option<String> =
                        sqlx::query_scalar("select etat::text from bases where compte_id = $1")
                            .bind(colon)
                            .fetch_optional(&mut *connexion)
                            .await?;
                    texte.and_then(|t| crate::bases::lire_etat(&t).ok())
                };
                if let (Some(e), Ok(rang)) = (etat, usize::try_from(ruche)) {
                    unites = hordes::a_sa_mesure(d, &e, rang, &unites, instant);
                }
            }
            sqlx::query(
                "update hordes set cible = $2, chemin = $3::jsonb, arrivee = $4, trace_le = $5, \
                 unites = $6::jsonb, remise = false where id = $1",
            )
            .bind(id)
            .bind(&nouvelle)
            .bind(serde_json::to_string(&chemin).unwrap_or_default())
            .bind(arrivee)
            .bind(instant)
            .bind(serde_json::to_string(&unites).unwrap_or_default())
            .execute(&mut *connexion)
            .await?;
            en_route.retain(|(r, x)| !(*r == ruche && *x == cible));
            en_route.push((ruche, nouvelle));
        }
    }
    // Une horde déjà remise au colon, retracée depuis : sa vague arrive à la nouvelle heure.
    if let Some(v) = base.vague.as_mut().filter(|v| !v.unites.is_empty()) {
        let arrivee: Option<i64> = sqlx::query_scalar(
            "select arrivee from hordes where planete = $1 and cible = $2 and remise and ruche = $3 \
             and arrivee > $4 order by arrivee limit 1",
        )
        .bind(planete)
        .bind(format!("base:{compte_id}"))
        .bind(i32::try_from(v.ruche).unwrap_or(i32::MAX))
        .bind(base.calcule_le)
        .fetch_optional(&mut *connexion)
        .await?;
        match arrivee {
            Some(a) => v.arrivee = a,
            // D940 : la horde a changé de cible (un barrage l'a coupée de cette base) : sa vague ne vient plus.
            None if v.arrivee > base.calcule_le => base.vague = None,
            None => {}
        }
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
                let superviseur = cible
                    .strip_prefix("superviseur:")
                    .and_then(|n| n.parse::<usize>().ok());
                let retour = cible.starts_with(RETOUR);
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
                    superviseur,
                    base: nom,
                    vers_moi: cible == moi,
                    retour,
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
    /// D901 : inactive (rien à attaquer à sa portée), sa Couveuse est en pause depuis cette heure du jeu.
    #[ts(optional, type = "number")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pause: Option<i64>,
    /// Le temps qu'il lui faut pour remplir sa Couveuse, à son niveau.
    #[ts(type = "number")]
    pub plein_s: i64,
    /// Ce qu'elle produit : une horde complète de son Essaimoir (au sol, ou volante si elle n'a rien au sol).
    pub production: Vec<(String, usize)>,
    /// D902 : ses hordes en marche (son Essaimoir en tient plusieurs en même temps).
    pub hordes: Vec<HordeEnRoute>,
}

/// Essai (D897) : une horde en marche, vue de sa couvée.
#[derive(serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct HordeEnRoute {
    /// Le bastion visé (son rang), ou le nom de la base visée.
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bastion: Option<usize>,
    /// D938 : le Superviseur visé (son rang).
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub superviseur: Option<usize>,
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
    bastions: &std::collections::BTreeMap<usize, moteur::front::EtatBastion>,
    instant: i64,
) -> Resultat<Vec<Couveuse>> {
    let d = donnees_de(planete);
    type Ligne = (
        i32,
        i64,
        f64,
        Option<i64>,
        Option<i64>,
        Option<i64>,
        Option<f64>,
        Option<f64>,
    );
    let couvees: Vec<Ligne> = sqlx::query_as(
        "select ruche, nee_le, sante, detruite_le, sortie_le, pause_le, x, y from couvees where planete = $1 \
         order by ruche",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    type Marche = (i32, String, bool, i64, i64, String, Option<String>);
    let marches: Vec<Marche> = sqlx::query_as(
        "select h.ruche, h.cible, h.aerienne, h.depart, h.arrivee, h.unites::text, b.nom \
         from hordes h left join bases b on h.cible = 'base:' || b.compte_id::text \
         where h.planete = $1 and h.depart <= $2 and h.arrivee > $2",
    )
    .bind(planete)
    .bind(instant)
    .fetch_all(&mut *connexion)
    .await?;
    let mut liste = Vec::new();
    for (ruche, nee_le, sante, detruite_le, sortie_le, pause, x, y) in couvees {
        let Ok(rang) = usize::try_from(ruche) else {
            continue;
        };
        if nee_le > instant {
            continue;
        }
        let niveau = hordes::niveau(d, nee_le, instant);
        let hordes_en_marche = marches.iter().filter(|m| m.0 == ruche).map(
            |(_, cible, aerienne, depart, arrivee, unites, nom)| HordeEnRoute {
                bastion: cible.strip_prefix("bastion:").and_then(|b| b.parse().ok()),
                superviseur: cible
                    .strip_prefix("superviseur:")
                    .and_then(|b| b.parse().ok()),
                base: nom.clone(),
                aerienne: *aerienne,
                depart: *depart,
                arrivee: *arrivee,
                unites: lire_unites(unites),
            },
        );
        let sol = hordes::unites(d, niveau, false);
        liste.push(Couveuse {
            ruche: rang,
            niveau,
            detruite: detruite_le.is_some_and(|t| t <= instant),
            depuis: sortie_le,
            pause,
            plein_s: {
                // D938 : attirée par un bastion, elle pond plus vite (comme dans `avancer`).
                let plein = moteur::couvees::remplissage_s(d, nee_le, sante, instant).max(1);
                let lieu = x
                    .zip(y)
                    .map(|(x, y)| [x, y])
                    .or_else(|| d.carte.ruches.get(rang).copied());
                match lieu.and_then(|l| hordes::bastion_attire(d, bastions, l)) {
                    Some(_) => {
                        ((plein as f64) / d.front.hordes.cadence_bastion.max(1.0)).round() as i64
                    }
                    None => plein,
                }
                .max(1)
            },
            production: if sol.is_empty() {
                hordes::unites(d, niveau, true)
            } else {
                sol
            },
            hordes: hordes_en_marche.collect(),
        });
    }
    Ok(liste)
}
