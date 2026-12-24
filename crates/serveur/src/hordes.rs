//! Les hordes de l'Essaim côté serveur (D896). À chaque passage d'un colon, après le front et les couvées : chaque
//! couvée qui a produit sa horde la lance (table `hordes`), vers le bastion actif qui l'attire ou vers la base d'un
//! colon des environs, à sa mesure ; une horde vers la base du colon devient sa vague (le moteur la joue à
//! l'arrivée) ; puis la base reçoit les hordes en marche sur la planète, pour la carte. Les hordes arrivées sur un
//! bastion l'abîment dans `front::synchroniser`. Le calcul est dans `moteur::hordes`.

use moteur::couvees::StockCouvee;
use moteur::donnees::{donnees_de, Donnees, Point};
use moteur::etat::{EtatBase, TUTO_LIBRE};
use moteur::gestion_structures::GestionCouvee;
use moteur::hordes::{self, Horde};
use moteur::registre::{self as reg, Cause, Mouvement};
use uuid::Uuid;

use crate::erreurs::Resultat;

/// Une horde arrivée sur un bastion, pas encore comptée : id, bastion, arrivée, unités ; D1320 : sa couvée et son départ.
pub(crate) type FrappeBastion = (i64, usize, i64, Vec<(String, usize)>, i32, i64);

pub(crate) fn lire_unites(texte: &str) -> Vec<(String, usize)> {
    serde_json::from_str(texte).unwrap_or_default()
}

/// D1322 (lot L3) : une couvée debout de la planète, avec son stock.
#[derive(Clone)]
pub(crate) struct Vivante {
    pub(crate) ruche: i32,
    pub(crate) nee_le: i64,
    pub(crate) point: Point,
    /// Son Essaim (vide : celui de la planète).
    pub(crate) essaim: String,
    pub(crate) stock: Option<StockCouvee>,
    /// D1917 : le stock que garde la base de données : seul un stock qui en diffère s'écrit.
    garde: Option<StockCouvee>,
}

/// D1322 : les couvées debout de la planète (verrouillées).
pub(crate) async fn vivantes(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
) -> Resultat<Vec<Vivante>> {
    let d = donnees_de(planete);
    type Ligne = (
        i32,
        i64,
        Option<f64>,
        Option<f64>,
        Option<String>,
        Option<String>,
    );
    let lignes: Vec<Ligne> = sqlx::query_as(
        "select ruche, nee_le, x, y, essaim, stock::text from couvees \
         where planete = $1 and detruite_le is null order by ruche for update",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    Ok(lignes
        .into_iter()
        .filter_map(|(ruche, nee_le, x, y, essaim, stock)| {
            let point = x.zip(y).map(|(x, y)| [x, y]).or_else(|| {
                usize::try_from(ruche)
                    .ok()
                    .and_then(|r| d.carte.ruches.get(r).copied())
            })?;
            let stock: Option<StockCouvee> = stock.and_then(|s| serde_json::from_str(&s).ok());
            Some(Vivante {
                ruche,
                nee_le,
                point,
                essaim: essaim.unwrap_or_default(),
                garde: stock.clone(),
                stock,
            })
        })
        .collect())
}

/// D1911 : les stocks de ces couvées, d'un coup, et seulement ceux qui ont changé.
pub(crate) async fn ecrire_stocks<'a>(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    vivantes: impl IntoIterator<Item = &'a Vivante>,
) -> Resultat<()> {
    let (ruches, stocks): (Vec<i32>, Vec<String>) = vivantes
        .into_iter()
        .filter(|v| v.stock != v.garde)
        .filter_map(|v| {
            let stock = v.stock.as_ref()?;
            Some((v.ruche, serde_json::to_string(stock).unwrap_or_default()))
        })
        .unzip();
    if ruches.is_empty() {
        return Ok(());
    }
    sqlx::query(
        "update couvees c set stock = t.stock::jsonb from unnest($2::int[], $3::text[]) as t(ruche, stock) \
         where c.planete = $1 and c.ruche = t.ruche and c.stock is distinct from t.stock::jsonb",
    )
    .bind(planete)
    .bind(&ruches)
    .bind(&stocks)
    .execute(&mut *connexion)
    .await?;
    Ok(())
}

/// D1322 : le grand nid : la couvée de l'Essaim de la planète (sans autre Essaim) la plus proche du centre du nid.
pub(crate) fn grand_nid(d: &Donnees, vivantes: &[Vivante]) -> Option<usize> {
    vivantes
        .iter()
        .enumerate()
        .filter(|(_, v)| v.essaim.is_empty())
        .min_by(|a, b| {
            moteur::trajets::distance(a.1.point, d.carte.nid)
                .total_cmp(&moteur::trajets::distance(b.1.point, d.carte.nid))
        })
        .map(|(i, _)| i)
}

/// D1322 (lot L3, Q-ECO2) : le grand nid fait ses reines ; il remplit ses places vides, puis celles des couvées de son
/// Essaim, les plus proches d'abord (une reine arrive tout de suite : PROVISOIRE). Sans grand nid, plus de reines.
async fn distribuer_reines(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    instant: i64,
) -> Resultat<()> {
    let d = donnees_de(planete);
    let mut vivantes = vivantes(&mut *connexion, planete).await?;
    let mut lignes = Vec::new();
    // Les couvées d'avant L3 : une reine par place ouverte, comptée une fois.
    for v in vivantes.iter_mut() {
        let (Some(s), Ok(rang)) = (v.stock.as_mut(), usize::try_from(v.ruche)) else {
            continue;
        };
        if s.reines.is_none() {
            let n = moteur::couvees::places_reines(d, hordes::niveau(d, v.nee_le, instant));
            s.reines = Some(n);
            lignes.push(Mouvement::new(
                reg::REINES_ESSAIM,
                n as f64,
                reg::CREATION.to_string(),
                reg::couvee(rang),
                Cause::DotationInitiale,
            ));
        }
    }
    let Some(g) = grand_nid(d, &vivantes) else {
        crate::bases::inscrire_registre(&mut *connexion, planete, instant, &lignes).await?;
        return Ok(());
    };
    let grand_rang = usize::try_from(vivantes[g].ruche).unwrap_or(0);
    let grand_point = vivantes[g].point;
    let Some(mut reserve) = vivantes[g].stock.clone() else {
        crate::bases::inscrire_registre(&mut *connexion, planete, instant, &lignes).await?;
        return Ok(());
    };
    let faites = reserve.pondre_reines(d, instant);
    if faites > 0 {
        lignes.push(Mouvement::new(
            reg::REINES_ESSAIM,
            faites as f64,
            reg::ponte(grand_rang),
            reg::couvee(grand_rang),
            Cause::PonteReine,
        ));
    }
    // Ses propres places d'abord (la reine reste chez lui).
    let niveau = hordes::niveau(d, vivantes[g].nee_le, instant);
    while reserve.places_vides(d, niveau) > 0 && reserve.donner_reine() {
        reserve.reines = Some(reserve.reines.unwrap_or(0) + 1);
    }
    // Puis les couvées de son Essaim, les plus proches d'abord.
    let mut ordre: Vec<usize> = (0..vivantes.len())
        .filter(|&i| i != g && vivantes[i].essaim.is_empty() && vivantes[i].stock.is_some())
        .collect();
    ordre.sort_by(|&a, &b| {
        moteur::trajets::distance(vivantes[a].point, grand_point)
            .total_cmp(&moteur::trajets::distance(vivantes[b].point, grand_point))
    });
    for i in ordre {
        let niveau = hordes::niveau(d, vivantes[i].nee_le, instant);
        let rang = usize::try_from(vivantes[i].ruche).unwrap_or(0);
        let Some(s) = vivantes[i].stock.as_mut() else {
            continue;
        };
        let mut recues = 0;
        while s.places_vides(d, niveau) > 0 && reserve.donner_reine() {
            s.reines = Some(s.reines.unwrap_or(0) + 1);
            s.reines_recues += 1;
            recues += 1;
        }
        if recues > 0 {
            lignes.push(Mouvement::new(
                reg::REINES_ESSAIM,
                recues as f64,
                reg::couvee(grand_rang),
                reg::couvee(rang),
                Cause::EnvoiReine,
            ));
        }
    }
    vivantes[g].stock = Some(reserve);
    ecrire_stocks(&mut *connexion, planete, &vivantes).await?;
    crate::bases::inscrire_registre(&mut *connexion, planete, instant, &lignes).await
}

/// D1322 : le lieu de passage d'un essaimage vers le site de la couvée \`ruche\` (au registre).
fn lieu_essaimage(ruche: usize) -> String {
    format!("essaimage:{ruche}")
}

/// D1322 (lot L3, Q-ECO3) : paie un essaimage vers \`point\` (le site de la couvée \`site\`, de l'Essaim \`essaim\`, vide : celui
/// de la planète) : la couvée de cet Essaim la plus proche (ou \`par\`) qui a assez d'unités et de biomasse donne
/// \`essaimage_hordes\` hordes de son Essaimoir et \`essaimage_biomasse\`, le grand nid une reine. Rend le stock de la
/// couvée à refonder, la couvée qui paie et son niveau ; rien si personne ne peut payer.
pub(crate) async fn payer_essaimage(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    (point, essaim, site): (Point, Option<&str>, usize),
    instant: i64,
) -> Resultat<Option<StockCouvee>> {
    Ok(payer(
        &mut *connexion,
        planete,
        (point, essaim, site),
        None,
        instant,
    )
    .await?
    .map(|(s, _)| s))
}

async fn payer(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    (point, essaim, site): (Point, Option<&str>, usize),
    par: Option<i32>,
    instant: i64,
) -> Resultat<Option<(StockCouvee, (i32, Point, usize))>> {
    let d = donnees_de(planete);
    let r = &d.front.couvee;
    let mut vivantes = vivantes(&mut *connexion, planete).await?;
    let Some(g) = grand_nid(d, &vivantes) else {
        return Ok(None);
    };
    if vivantes[g]
        .stock
        .as_ref()
        .is_none_or(|s| s.reserve_reines + 1e-9 < 1.0)
    {
        return Ok(None);
    }
    let essaim = essaim.unwrap_or("");
    let peut = |v: &Vivante| {
        let niveau = hordes::niveau(d, v.nee_le, instant);
        let capacite = moteur::couvees::capacite(d, niveau) as f64;
        v.essaim == essaim
            && v.stock.as_ref().is_some_and(|s| {
                s.unites + 1e-9 >= capacite * (r.essaimage_seuil_hordes + r.essaimage_hordes)
                    && s.biomasse + 1e-9 >= r.essaimage_biomasse
            })
    };
    let choisie = vivantes
        .iter()
        .enumerate()
        .filter(|(_, v)| par.is_none_or(|p| p == v.ruche) && peut(v))
        .min_by(|a, b| {
            moteur::trajets::distance(a.1.point, point)
                .total_cmp(&moteur::trajets::distance(b.1.point, point))
        })
        .map(|(i, _)| i);
    let Some(i) = choisie else {
        return Ok(None);
    };
    let niveau = hordes::niveau(d, vivantes[i].nee_le, instant);
    let n = (moteur::couvees::capacite(d, niveau) as f64 * r.essaimage_hordes.max(0.0)).floor();
    let rang = usize::try_from(vivantes[i].ruche).unwrap_or(0);
    let grand_rang = usize::try_from(vivantes[g].ruche).unwrap_or(0);
    if let Some(s) = vivantes[i].stock.as_mut() {
        s.prendre(n);
        s.biomasse = (s.biomasse - r.essaimage_biomasse).max(0.0);
    }
    if let Some(s) = vivantes[g].stock.as_mut() {
        s.donner_reine();
    }
    ecrire_stocks(&mut *connexion, planete, [&vivantes[i], &vivantes[g]]).await?;
    let lignes = [
        Mouvement::new(
            reg::UNITES_ESSAIM,
            n,
            reg::couvee(rang),
            lieu_essaimage(site),
            Cause::Essaimage,
        ),
        Mouvement::new(
            reg::REINES_ESSAIM,
            1.0,
            reg::couvee(grand_rang),
            lieu_essaimage(site),
            Cause::EnvoiReine,
        ),
    ];
    crate::bases::inscrire_registre(&mut *connexion, planete, instant, &lignes).await?;
    Ok(Some((
        StockCouvee::essaimee(n, r.essaimage_biomasse, instant),
        (vivantes[i].ruche, vivantes[i].point, niveau),
    )))
}

/// D1322 : une couvée refondée reçoit ce que l'essaimage lui porte (au registre).
async fn refonder(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    site: usize,
    stock: &StockCouvee,
    instant: i64,
) -> Resultat<()> {
    let lignes = [
        Mouvement::new(
            reg::UNITES_ESSAIM,
            stock.unites,
            lieu_essaimage(site),
            reg::couvee(site),
            Cause::Essaimage,
        ),
        Mouvement::new(
            reg::REINES_ESSAIM,
            1.0,
            lieu_essaimage(site),
            reg::couvee(site),
            Cause::Essaimage,
        ),
    ];
    crate::bases::inscrire_registre(&mut *connexion, planete, instant, &lignes).await
}

/// D1322 : un essaimage qui n'arrive pas (sa couvée détruite en route, ou le site déjà repris) : ses unités et sa reine
/// sont perdues (au registre).
async fn perdre_essaimage(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    site: usize,
    unites: f64,
    instant: i64,
) -> Resultat<()> {
    let lignes = [
        Mouvement::new(
            reg::UNITES_ESSAIM,
            unites,
            lieu_essaimage(site),
            reg::MORTS_ESSAIM.to_string(),
            Cause::MortHorde,
        ),
        Mouvement::new(
            reg::REINES_ESSAIM,
            1.0,
            lieu_essaimage(site),
            reg::MORTS_ESSAIM.to_string(),
            Cause::MortHorde,
        ),
    ];
    crate::bases::inscrire_registre(&mut *connexion, planete, instant, &lignes).await
}

/// D1322 (lot L3) : les couvées détruites perdent leur stock (unités et reines, au registre) ; une couvée de la carte
/// détruite depuis au moins \`repousse_s\` est refondée par un essaimage (une horde qui part de la couvée qui paie, que les
/// colons voient venir et arrêtent en détruisant sa couvée avant qu'il arrive) ; les essaimages arrivés la refondent.
async fn essaimer(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    ruptures: &[moteur::marees::Rupture],
    instant: i64,
) -> Resultat<()> {
    let d = donnees_de(planete);
    // Les stocks des couvées détruites (par un colon, une rivale, un nettoyage) sont perdus.
    let detruites: Vec<(i32, String)> = sqlx::query_as(
        "select ruche, stock::text from couvees where planete = $1 and detruite_le is not null \
         and stock is not null for update",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    for (ruche, texte) in detruites {
        let rang = usize::try_from(ruche).unwrap_or(0);
        if let Ok(s) = serde_json::from_str::<StockCouvee>(&texte) {
            let unites = s.unites + s.retours.iter().map(|r| r.1).sum::<f64>();
            let reines = s.reines.unwrap_or(0) as f64 + s.reserve_reines.floor();
            let mut lignes = Vec::new();
            for (objet, q) in [(reg::UNITES_ESSAIM, unites), (reg::REINES_ESSAIM, reines)] {
                if q > 0.0 {
                    lignes.push(Mouvement::new(
                        objet,
                        q,
                        reg::couvee(rang),
                        reg::MORTS_ESSAIM.to_string(),
                        Cause::MortHorde,
                    ));
                }
            }
            crate::bases::inscrire_registre(&mut *connexion, planete, instant, &lignes).await?;
        }
        sqlx::query("update couvees set stock = null where planete = $1 and ruche = $2")
            .bind(planete)
            .bind(ruche)
            .execute(&mut *connexion)
            .await?;
    }
    // Les essaimages arrivés.
    let arrives: Vec<(i64, String, String, i64, bool)> = sqlx::query_as(
        "select h.id, h.cible, h.unites::text, h.arrivee, \
         coalesce(c.detruite_le > h.depart, false) or c.ruche is null \
         from hordes h left join couvees c on c.planete = h.planete and c.ruche = h.ruche \
         where h.planete = $1 and h.cible like 'essaimage:%' and not h.appliquee and h.arrivee <= $2 \
         for update of h",
    )
    .bind(planete)
    .bind(instant)
    .fetch_all(&mut *connexion)
    .await?;
    for (id, cible, unites, arrivee, arretee) in arrives {
        sqlx::query("update hordes set appliquee = true where id = $1")
            .bind(id)
            .execute(&mut *connexion)
            .await?;
        let Some(site) = cible
            .strip_prefix("essaimage:")
            .and_then(|n| n.parse::<usize>().ok())
        else {
            continue;
        };
        let n = hordes::total(&lire_unites(&unites)) as f64;
        let attend: Option<i32> = sqlx::query_scalar(
            "select ruche from couvees where planete = $1 and ruche = $2 and detruite_le is not null",
        )
        .bind(planete)
        .bind(i32::try_from(site).unwrap_or(i32::MAX))
        .fetch_optional(&mut *connexion)
        .await?;
        if arretee || attend.is_none() {
            perdre_essaimage(&mut *connexion, planete, site, n, arrivee).await?;
            continue;
        }
        let stock = StockCouvee::essaimee(n, d.front.couvee.essaimage_biomasse, arrivee);
        sqlx::query(
            "update couvees set detruite_le = null, nee_le = $3, sante = 1, stock = $4::jsonb, \
             sortie_le = null, pause_le = null where planete = $1 and ruche = $2",
        )
        .bind(planete)
        .bind(i32::try_from(site).unwrap_or(i32::MAX))
        .bind(arrivee)
        .bind(serde_json::to_string(&stock).unwrap_or_default())
        .execute(&mut *connexion)
        .await?;
        refonder(&mut *connexion, planete, site, &stock, arrivee).await?;
    }
    // Les sites qui attendent un essaimage : les couvées de la carte détruites depuis au moins \`repousse_s\`, sans
    // essaimage en route.
    let sites: Vec<(i32, Option<String>)> = sqlx::query_as(
        "select c.ruche, c.essaim from couvees c where c.planete = $1 and c.x is null \
         and c.detruite_le is not null and c.detruite_le + $2 <= $3 and not exists \
         (select 1 from hordes h where h.planete = c.planete and not h.appliquee \
          and h.cible = 'essaimage:' || c.ruche::text) order by c.ruche",
    )
    .bind(planete)
    .bind(d.flottes.combat.repousse_s)
    .bind(instant)
    .fetch_all(&mut *connexion)
    .await?;
    for (ruche, essaim) in sites {
        let Some(site) = usize::try_from(ruche).ok() else {
            continue;
        };
        let Some(point) = d.carte.ruches.get(site).copied() else {
            continue;
        };
        let Some((stock, (par, depuis, niveau))) = payer(
            &mut *connexion,
            planete,
            (point, essaim.as_deref(), site),
            None,
            instant,
        )
        .await?
        else {
            continue;
        };
        // Sa horde : au sol si un chemin existe, sinon par les airs (tout droit).
        let trace = hordes::tracer(d, ruptures, depuis, point, false, instant)
            .map(|t| (t, false))
            .or_else(|| {
                hordes::tracer(d, ruptures, depuis, point, true, instant).map(|t| (t, true))
            });
        let Some(((chemin, arrivee), aerienne)) = trace else {
            perdre_essaimage(&mut *connexion, planete, site, stock.unites, instant).await?;
            continue;
        };
        let unites = hordes::ramener(
            &hordes::unites(d, niveau, aerienne),
            stock.unites.floor() as usize,
        );
        sqlx::query(
            "insert into hordes (planete, ruche, cible, aerienne, unites, chemin, depart, arrivee) \
             values ($1, $2, $3, $4, $5::jsonb, $6::jsonb, $7, $8)",
        )
        .bind(planete)
        .bind(par)
        .bind(format!("essaimage:{site}"))
        .bind(aerienne)
        .bind(serde_json::to_string(&unites).unwrap_or_default())
        .bind(serde_json::to_string(&chemin).unwrap_or_default())
        .bind(instant)
        .bind(arrivee)
        .execute(&mut *connexion)
        .await?;
        // Ce que la horde ne porte pas (arrondi de sa composition) est perdu en route.
        let porte = hordes::total(&unites) as f64;
        if stock.unites - porte > 0.0 {
            let ligne = [Mouvement::new(
                reg::UNITES_ESSAIM,
                stock.unites - porte,
                lieu_essaimage(site),
                reg::MORTS_ESSAIM.to_string(),
                Cause::MortHorde,
            )];
            crate::bases::inscrire_registre(&mut *connexion, planete, instant, &ligne).await?;
        }
    }
    Ok(())
}

/// D1321 (lot L2) : un colon a frappé la couvée `ruche` : sa garde tuée (`garde_mortes`) et ses tourelles tombées sortent
/// de son stock ; rasée (`detruite`), elle perd tout son stock, survivantes en route comprises (registre de l'État).
pub(crate) async fn pertes_couvee(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    ruche: i32,
    (garde_mortes, tourelles_perdues, detruite): (f64, usize, bool),
    instant: i64,
) -> Resultat<()> {
    let Ok(rang) = usize::try_from(ruche) else {
        return Ok(());
    };
    let ligne: Option<(Option<String>, i64)> = sqlx::query_as(
        "select stock::text, nee_le from couvees where planete = $1 and ruche = $2 \
         and detruite_le is null for update",
    )
    .bind(planete)
    .bind(ruche)
    .fetch_optional(&mut *connexion)
    .await?;
    let Some((Some(texte), nee_le)) = ligne else {
        return Ok(());
    };
    let Ok(mut stock) = serde_json::from_str::<StockCouvee>(&texte) else {
        return Ok(());
    };
    let d = donnees_de(planete);
    let avant = stock.unites;
    stock.perdre_garde(garde_mortes);
    stock.perdre_tourelles(d, hordes::niveau(d, nee_le, instant), tourelles_perdues);
    let mut mortes = avant - stock.unites;
    let nouveau = if detruite {
        mortes += stock.unites + stock.retours.iter().map(|r| r.1).sum::<f64>();
        None
    } else {
        Some(serde_json::to_string(&stock).unwrap_or_default())
    };
    sqlx::query("update couvees set stock = $3::jsonb where planete = $1 and ruche = $2")
        .bind(planete)
        .bind(ruche)
        .bind(nouveau)
        .execute(&mut *connexion)
        .await?;
    if mortes > 0.0 {
        let ligne = [Mouvement::new(
            reg::UNITES_ESSAIM,
            mortes,
            reg::couvee(rang),
            reg::MORTS_ESSAIM.to_string(),
            Cause::MortHorde,
        )];
        crate::bases::inscrire_registre(&mut *connexion, planete, instant, &ligne).await?;
    }
    Ok(())
}

/// D1320 (lot L1) : une horde (`id`) de la couvée `ruche` a fini son combat : de ses `(parties, survivantes)`, les
/// survivantes rentrent au stock de leur couvée à `retour_le`, les autres sont mortes (registre de l'État). Une couvée
/// détruite (ou sans stock) ne les reprend pas : elles se perdent.
pub(crate) async fn rendre(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    ruche: i32,
    id: i64,
    (parties, survivantes): (f64, f64),
    retour_le: i64,
    instant: i64,
) -> Resultat<()> {
    let Ok(rang) = usize::try_from(ruche) else {
        return Ok(());
    };
    let ligne: Option<(Option<String>, Option<i64>)> = sqlx::query_as(
        "select stock::text, detruite_le from couvees where planete = $1 and ruche = $2 for update",
    )
    .bind(planete)
    .bind(ruche)
    .fetch_optional(&mut *connexion)
    .await?;
    let survivantes = survivantes.clamp(0.0, parties.max(0.0));
    let mut lignes = Vec::new();
    if parties - survivantes > 0.0 {
        lignes.push(Mouvement::new(
            reg::UNITES_ESSAIM,
            parties - survivantes,
            reg::horde(id),
            reg::MORTS_ESSAIM.to_string(),
            Cause::MortHorde,
        ));
    }
    let stock = match ligne {
        Some((Some(texte), None)) => serde_json::from_str::<StockCouvee>(&texte).ok(),
        _ => None,
    };
    match stock {
        Some(mut s) => {
            s.rentrer(parties, survivantes, retour_le);
            sqlx::query("update couvees set stock = $3::jsonb where planete = $1 and ruche = $2")
                .bind(planete)
                .bind(ruche)
                .bind(serde_json::to_string(&s).unwrap_or_default())
                .execute(&mut *connexion)
                .await?;
            if survivantes > 0.0 {
                lignes.push(Mouvement::new(
                    reg::UNITES_ESSAIM,
                    survivantes,
                    reg::horde(id),
                    reg::couvee(rang),
                    Cause::RetourHorde,
                ));
            }
        }
        None if survivantes > 0.0 => lignes.push(Mouvement::new(
            reg::UNITES_ESSAIM,
            survivantes,
            reg::horde(id),
            reg::MORTS_ESSAIM.to_string(),
            Cause::MortHorde,
        )),
        None => {}
    }
    crate::bases::inscrire_registre(&mut *connexion, planete, instant, &lignes).await
}

/// Les hordes arrivées sur les bastions de la planète jusqu'à `instant`, pas encore comptées, dans l'ordre. Celles dont
/// la couvée a été détruite après leur départ s'arrêtent (D607) : elles sont marquées sans frapper.
pub(crate) async fn arrivees_bastions(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    instant: i64,
) -> Resultat<Vec<FrappeBastion>> {
    type Ligne = (i64, String, i64, String, bool, i32, i64);
    let lignes: Vec<Ligne> = sqlx::query_as(
        "select h.id, h.cible, h.arrivee, h.unites::text, \
         coalesce(c.detruite_le > h.depart, false) or c.ruche is null, h.ruche, h.depart \
         from hordes h left join couvees c on c.planete = h.planete and c.ruche = h.ruche \
         where h.planete = $1 and h.cible like 'bastion:%' and not h.appliquee and h.arrivee <= $2 \
         order by h.arrivee, h.id for update of h",
    )
    .bind(planete)
    .bind(instant)
    .fetch_all(&mut *connexion)
    .await?;
    let mut frappes = Vec::new();
    for (id, cible, arrivee, unites, arretee, ruche, depart) in lignes {
        sqlx::query("update hordes set appliquee = true where id = $1")
            .bind(id)
            .execute(&mut *connexion)
            .await?;
        let rang = cible
            .strip_prefix("bastion:")
            .and_then(|n| n.parse::<usize>().ok());
        if let (Some(rang), false) = (rang, arretee) {
            frappes.push((id, rang, arrivee, lire_unites(&unites), ruche, depart));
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

/// D1420 : une horde a croisé une flotte d'un colon : ses mortes la quittent (registre de l'État). Anéantie, elle s'arrête
/// là ; un essaimage perd alors aussi sa reine. Déjà arrivée ou déjà jouée, rien ne change.
pub(crate) async fn reprendre(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    r: &moteur::rencontres::Rencontre,
    instant: i64,
) -> Resultat<()> {
    let ligne: Option<(String, String)> = sqlx::query_as(
        "select unites::text, cible from hordes where planete = $1 and id = $2 and not appliquee \
         and arrivee >= $3 for update",
    )
    .bind(planete)
    .bind(r.horde)
    .bind(r.instant)
    .fetch_optional(&mut *connexion)
    .await?;
    let Some((unites, cible)) = ligne else {
        return Ok(());
    };
    let avant = lire_unites(&unites);
    // Un autre colon a pu la combattre entre-temps : jamais plus que ce qu'elle a encore.
    let apres: Vec<(String, usize)> = avant
        .iter()
        .map(|(g, n)| {
            let reste = r.restent.iter().find(|(x, _)| x == g).map_or(0, |x| x.1);
            (g.clone(), (*n).min(reste))
        })
        .filter(|(_, n)| *n > 0)
        .collect();
    let mortes = hordes::total(&avant).saturating_sub(hordes::total(&apres)) as f64;
    let site = cible
        .strip_prefix("essaimage:")
        .and_then(|n| n.parse::<usize>().ok());
    if apres.is_empty() {
        sqlx::query(
            "update hordes set unites = '[]'::jsonb, appliquee = true, arrivee = $2 where id = $1",
        )
        .bind(r.horde)
        .bind(r.instant)
        .execute(&mut *connexion)
        .await?;
        if let Some(site) = site {
            // Le site attend de nouveau `repousse_s` avant qu'un autre essaimage parte vers lui.
            sqlx::query(
                "update couvees set detruite_le = $3 where planete = $1 and ruche = $2 and detruite_le is not null",
            )
            .bind(planete)
            .bind(i32::try_from(site).unwrap_or(i32::MAX))
            .bind(r.instant)
            .execute(&mut *connexion)
            .await?;
            return perdre_essaimage(&mut *connexion, planete, site, mortes, instant).await;
        }
    } else {
        sqlx::query("update hordes set unites = $2::jsonb where id = $1")
            .bind(r.horde)
            .bind(serde_json::to_string(&apres).unwrap_or_default())
            .execute(&mut *connexion)
            .await?;
    }
    if mortes <= 0.0 {
        return Ok(());
    }
    let ligne = [Mouvement::new(
        reg::UNITES_ESSAIM,
        mortes,
        site.map_or_else(|| reg::horde(r.horde), lieu_essaimage),
        reg::MORTS_ESSAIM.to_string(),
        Cause::MortHorde,
    )];
    crate::bases::inscrire_registre(&mut *connexion, planete, instant, &ligne).await
}

/// D1368 : une couvée qui peut tenir l'attaque du jour.
struct Prete {
    ruche: i32,
    rang: usize,
    lieu: Point,
    niveau: usize,
    stock: StockCouvee,
}

/// Une horde qui part.
pub(crate) struct Depart<'a> {
    pub(crate) ruche: i32,
    pub(crate) cible: &'a str,
    pub(crate) aerienne: bool,
    pub(crate) unites: &'a [(String, usize)],
    pub(crate) chemin: &'a moteur::trajets::Chemin,
    pub(crate) arrivee: i64,
}

/// L'état d'une base visée, telle qu'elle est maintenant : celle du passage, ou relue.
async fn etat_de(
    connexion: &mut sqlx::PgConnection,
    colon: Uuid,
    compte_id: Uuid,
    base: &EtatBase,
) -> Resultat<Option<EtatBase>> {
    if colon == compte_id {
        return Ok(Some(base.clone()));
    }
    let texte: Option<String> =
        sqlx::query_scalar("select etat::text from bases where compte_id = $1")
            .bind(colon)
            .fetch_optional(&mut *connexion)
            .await?;
    Ok(texte.and_then(|t| crate::bases::lire_etat(&t).ok()))
}

/// D1588 : la dose qui a réveillé cette horde, et le bastion que son nid pressait.
fn vague_toxine(
    toxine: Option<String>,
    soulage: Option<i32>,
) -> Option<moteur::toxine::VagueToxine> {
    toxine.map(|mission| moteur::toxine::VagueToxine {
        mission,
        bastion: soulage.and_then(|b| usize::try_from(b).ok()),
    })
}

/// Une horde quitte sa couvée : elle est sur la carte, et ses unités sont prises au stock (D1320). Rend son numéro.
pub(crate) async fn partir(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    horde: Depart<'_>,
    stock: &mut StockCouvee,
    instant: i64,
) -> Resultat<i64> {
    let id: i64 = sqlx::query_scalar(
        "insert into hordes (planete, ruche, cible, aerienne, unites, chemin, depart, arrivee) \
         values ($1, $2, $3, $4, $5::jsonb, $6::jsonb, $7, $8) returning id",
    )
    .bind(planete)
    .bind(horde.ruche)
    .bind(horde.cible)
    .bind(horde.aerienne)
    .bind(serde_json::to_string(horde.unites).unwrap_or_default())
    .bind(serde_json::to_string(horde.chemin).unwrap_or_default())
    .bind(instant)
    .bind(horde.arrivee)
    .fetch_one(&mut *connexion)
    .await?;
    let parties = hordes::total(horde.unites) as f64;
    stock.prendre(parties);
    sqlx::query(
        "update couvees set sortie_le = $3, stock = $4::jsonb where planete = $1 and ruche = $2",
    )
    .bind(planete)
    .bind(horde.ruche)
    .bind(instant)
    .bind(serde_json::to_string(stock).unwrap_or_default())
    .execute(&mut *connexion)
    .await?;
    let depart = [Mouvement::new(
        reg::UNITES_ESSAIM,
        parties,
        reg::couvee(usize::try_from(horde.ruche).unwrap_or(usize::MAX)),
        reg::horde(id),
        Cause::DepartHorde,
    )];
    crate::bases::inscrire_registre(&mut *connexion, planete, instant, &depart).await?;
    Ok(id)
}

/// D1911 : une couvée debout, avancée jusqu'à l'instant du passage.
struct Avancee {
    ruche: i32,
    rang: usize,
    lieu: Point,
    niveau: usize,
    nee_le: i64,
    sante: f64,
    sortie_le: Option<i64>,
    gestion: GestionCouvee,
    active: bool,
    attire: Option<usize>,
    stock: StockCouvee,
    /// D1917 : elle diffère de ce que garde la base de données.
    changee: bool,
}

/// D1911 : les couvées avancées, écrites d'un coup ; D1917 : celles qui ont changé.
async fn ecrire_avancees(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    avancees: &[Avancee],
    instant: i64,
) -> Resultat<()> {
    let avancees: Vec<&Avancee> = avancees.iter().filter(|a| a.changee).collect();
    if avancees.is_empty() {
        return Ok(());
    }
    sqlx::query(
        "update couvees c set stock = t.stock::jsonb, nee_le = t.nee_le, sante = t.sante, \
         pause_le = case when t.active then null else coalesce(c.pause_le, $7) end \
         from unnest($2::int[], $3::text[], $4::bool[], $5::bigint[], $6::float8[]) \
         as t(ruche, stock, active, nee_le, sante) \
         where c.planete = $1 and c.ruche = t.ruche and (c.stock, c.nee_le, c.sante, c.pause_le is null) \
         is distinct from (t.stock::jsonb, t.nee_le, t.sante, t.active)",
    )
    .bind(planete)
    .bind(avancees.iter().map(|a| a.ruche).collect::<Vec<_>>())
    .bind(
        avancees
            .iter()
            .map(|a| serde_json::to_string(&a.stock).unwrap_or_default())
            .collect::<Vec<_>>(),
    )
    .bind(avancees.iter().map(|a| a.active).collect::<Vec<_>>())
    .bind(avancees.iter().map(|a| a.nee_le).collect::<Vec<_>>())
    .bind(avancees.iter().map(|a| a.sante).collect::<Vec<_>>())
    .bind(instant)
    .execute(&mut *connexion)
    .await?;
    Ok(())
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
    // D1420 : les hordes que ses flottes ont combattues en route.
    for r in std::mem::take(&mut base.rencontres) {
        reprendre(&mut *connexion, planete, &r, instant).await?;
    }
    // D1588 : la horde d'un nid qu'il a réveillé, anéantie en route (par ses flottes ou celles d'un autre) : l'étape est
    // faite, comptée une fois.
    let aneanties: Vec<(Option<String>, Option<i32>, i64)> = sqlx::query_as(
        "update hordes set reveillee_par = null where planete = $1 and reveillee_par = $2 \
         and unites = '[]'::jsonb returning toxine, soulage, arrivee",
    )
    .bind(planete)
    .bind(compte_id)
    .fetch_all(&mut *connexion)
    .await?;
    for (toxine, soulage, arrivee) in aneanties {
        if let Some(toxine) = vague_toxine(toxine, soulage) {
            moteur::toxine::conclure(d, base, &toxine, true, arrivee);
        }
    }
    // D1320 : les survivantes des hordes jouées contre la base rentrent à leur couvée.
    for (rang, arrivee, parties, debout) in std::mem::take(&mut base.survivantes_hordes) {
        let ruche = i32::try_from(rang).unwrap_or(i32::MAX);
        let trouvee: Option<(i64, i64)> = sqlx::query_as(
            "select id, depart from hordes where planete = $1 and ruche = $2 and cible = $3 and arrivee = $4 \
             order by id limit 1",
        )
        .bind(planete)
        .bind(ruche)
        .bind(format!("base:{compte_id}"))
        .bind(arrivee)
        .fetch_optional(&mut *connexion)
        .await?;
        let (id, depart) = trouvee.unwrap_or((0, arrivee));
        let retour = arrivee + (arrivee - depart).max(0);
        rendre(
            &mut *connexion,
            planete,
            ruche,
            id,
            (parties, debout),
            retour,
            instant,
        )
        .await?;
    }
    // D1320 : les hordes qui rentrent chez elles (D1120) arrivées : toutes leurs unités retournent au stock.
    let rentrees: Vec<(i64, i32, String, i64)> = sqlx::query_as(
        "select id, ruche, unites::text, arrivee from hordes where planete = $1 and cible like 'retour:%' \
         and not appliquee and arrivee <= $2 for update",
    )
    .bind(planete)
    .bind(instant)
    .fetch_all(&mut *connexion)
    .await?;
    for (id, ruche, unites, arrivee) in rentrees {
        sqlx::query("update hordes set appliquee = true where id = $1")
            .bind(id)
            .execute(&mut *connexion)
            .await?;
        let n = hordes::total(&lire_unites(&unites)) as f64;
        rendre(
            &mut *connexion,
            planete,
            ruche,
            id,
            (n, n),
            arrivee,
            instant,
        )
        .await?;
    }
    // D1322 (lot L3) : les essaimages d'abord (départs et arrivées : refonder une couvée passe avant), puis les reines
    // du grand nid.
    essaimer(&mut *connexion, planete, &ruptures, instant).await?;
    distribuer_reines(&mut *connexion, planete, instant).await?;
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
        Option<String>,
    );
    let couvees: Vec<Couvee> = sqlx::query_as(
        "select ruche, nee_le, sante, detruite_le, x, y, sortie_le, pause_le, gestion::text, stock::text from couvees \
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
    type Colon = (
        Uuid,
        String,
        Option<i64>,
        Option<i64>,
        Option<i64>,
        Option<bool>,
    );
    let colons: Vec<Colon> = crate::etats_lus::colonies(&mut *connexion, Some(planete))
        .await?
        .into_iter()
        .filter(|c| c.etat.detruite_le.is_none())
        .map(|c| {
            (
                c.compte_id,
                c.nom,
                Some(i64::from(c.etat.emplacement)),
                Some(i64::from(c.etat.tutoriel)),
                c.etat.premiere_horde_le,
                Some(c.etat.premiere_horde),
            )
        })
        .collect();
    // Les bases que l'Essaim peut viser : prise en main finie.
    let visable = |c: &Colon| c.3.unwrap_or(0) >= i64::from(TUTO_LIBRE);
    // D1368 : l'arrivée de la dernière horde sur chaque base (ou de celle en marche) ; la première du jeu libre compte.
    let dernieres: std::collections::BTreeMap<String, i64> = sqlx::query_as::<_, (String, i64)>(
        "select cible, max(arrivee) from hordes where planete = $1 and cible like 'base:%' group by cible",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?
    .into_iter()
    .collect();
    let derniere = |c: &Colon| dernieres.get(&format!("base:{}", c.0)).copied().max(c.4);
    let ecart_s = (d.front.hordes.ecart_min_h * 3600.0) as i64;
    let mut pretes: Vec<Prete> = Vec::new();
    let regles = &d.front.hordes;
    // D1179 : les ordres de l'Esprit (front principal, part des Superviseurs, part aérienne), bornés ; aucun : les règles.
    let ordres = crate::ordres::esprit(&mut *connexion, planete, instant).await?;
    let superviseur_pct = moteur::ordres::superviseur_pct(d, &ordres);
    let part_aerienne_pct = moteur::ordres::part_aerienne_pct(d, &ordres);
    // D1545, D1588 : les nids réveillés par la toxine : ils laissent leur bastion tranquille un temps.
    let en_repit = crate::toxine::en_repit(&mut *connexion, planete, instant).await?;
    // D901 : les bases qui réveillent les couvées.
    let bases_libres: Vec<Point> = colons
        .iter()
        .filter(|c| visable(c))
        .map(|c| position(d, c.2))
        .collect();
    // D1911 : toutes les couvées avancent d'abord, écrites d'un coup ; leurs hordes partent ensuite.
    let mut avancees: Vec<Avancee> = Vec::new();
    let mut lignes = Vec::new();
    for (ruche, mut nee_le, mut sante, detruite_le, x, y, sortie_le, pause_le, gestion, stock) in
        couvees
    {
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
        // D901 : inactive (rien à sa portée), elle dort ; D939 : elle pond alors au ralenti. D938 : attirée par un
        // bastion, elle y jette ses masses ; D1179 (E1) : le front principal de l'Esprit presse plus encore.
        let active = hordes::active(d, &base.bastions, lieu, &bases_libres);
        let attire = hordes::bastion_attire(d, &base.bastions, lieu);
        let front = attire.is_some() && ordres.front_principal == attire;
        let rythme = moteur::couvees::rythme(d, active, attire.is_some(), front);
        // D1320 (lot L1) : son stock avance depuis le dernier passage (larves, biomasse, unités prêtes, retours).
        let garde: Option<StockCouvee> = stock.and_then(|s| serde_json::from_str(&s).ok());
        let avant = (nee_le, sante, pause_le.is_none());
        let mut stock: StockCouvee = match garde.clone() {
            Some(s) => s,
            None => {
                // Une couvée sans stock (d'avant L1, ou nouvelle) : sa dotation, plus ou moins entamée d'une couvée à
                // l'autre pour qu'elles ne sortent pas toutes ensemble.
                let mut s = StockCouvee::dote(d, niveau, instant);
                let part = (i64::from(ruche).wrapping_mul(7919)).rem_euclid(1000) as f64 / 1000.0;
                s.unites *= part;
                s.dotation = s.unites;
                if s.dotation > 0.0 {
                    lignes.push(Mouvement::new(
                        reg::UNITES_ESSAIM,
                        s.dotation,
                        reg::CREATION.to_string(),
                        reg::couvee(rang),
                        Cause::DotationInitiale,
                    ));
                }
                s
            }
        };
        // D1321 (lot L2) : grandir et se soigner se paient en biomasse : sa naissance recule de ce qu'elle n'a pas pu
        // payer, sa santé remonte de ce qu'elle a payé.
        let faites =
            moteur::couvees::avancer_stock(d, &mut stock, &mut nee_le, &mut sante, rythme, instant);
        if faites > 0.0 {
            lignes.push(Mouvement::new(
                reg::UNITES_ESSAIM,
                faites,
                reg::ponte(rang),
                reg::couvee(rang),
                Cause::Ponte,
            ));
        }
        let changee = (nee_le, sante, active) != avant || garde.is_none_or(|garde| garde != stock);
        avancees.push(Avancee {
            changee,
            ruche,
            rang,
            lieu,
            niveau,
            nee_le,
            sante,
            sortie_le,
            gestion,
            active,
            attire,
            stock,
        });
    }
    ecrire_avancees(&mut *connexion, planete, &avancees, instant).await?;
    crate::bases::inscrire_registre(&mut *connexion, planete, instant, &lignes).await?;
    for a in avancees {
        let Avancee {
            ruche,
            rang,
            lieu,
            niveau,
            sortie_le,
            gestion,
            active,
            attire,
            mut stock,
            ..
        } = a;
        let gere = gestion.manuel(d, instant);
        // D1368 : de quoi tenir l'attaque du jour, après les hordes ordinaires.
        if !(gere && gestion.retenue) {
            pretes.push(Prete {
                ruche,
                rang,
                lieu,
                niveau,
                stock: stock.clone(),
            });
        }
        if !active {
            continue;
        }
        // D1120 : une horde rentrée chez elle ne ressort qu'au changement de marée qui suit (`sortie_le` dans le futur).
        if sortie_le.is_some_and(|s| s > instant) {
            continue;
        }
        // D1545, D1588 : réveillé par la toxine d'un colon, il ne frappe plus son bastion pendant le répit.
        if attire.is_some() && en_repit.contains(&ruche) {
            continue;
        }
        // D902 : l'Essaimoir tient un nombre de hordes en marche en même temps.
        let en_marche = en_route.iter().filter(|(r, _)| *r == ruche).count();
        if en_marche >= moteur::couvees::hordes_max(d, niveau) {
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
                    .find(|x| x.1 == nom && visable(x))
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
                        .filter(|c| visable(c))
                        .filter(|c| {
                            let id = format!("base:{}", c.0);
                            !en_route.iter().any(|(_, x)| *x == id)
                                && derniere(c).is_none_or(|t| instant >= t + ecart_s)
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
        // D940 (Q-K129) : sans chemin au sol, seules ses unités volantes partent ; les autres restent au stock (D1320)
        // jusqu'à ce qu'un chemin existe.
        if !aerienne
            && !moteur::trajets::atteignable(lieu, point, d.terrain_rompu(instant, &ruptures))
        {
            let (air, _) = hordes::sans_chemin(d, niveau);
            if air.is_empty() {
                continue;
            }
            aerienne = true;
            unites = air;
        }
        // D1368 : par les airs, des unités qui ne visent que ce qui vole ne feraient rien à une base : elle part au sol.
        if colon.is_some() && !hordes::frappe_au_sol(d, &unites) {
            if !moteur::trajets::atteignable(lieu, point, d.terrain_rompu(instant, &ruptures)) {
                continue;
            }
            aerienne = false;
            unites = hordes::unites(d, niveau, false);
        }
        // D1113 : contre un bastion, la couvée y jette ses masses.
        if cible.starts_with("bastion:") {
            unites = hordes::contre_bastion(d, &unites);
        }
        // D1320 : elle ne part qu'avec une horde pleine en stock (contre un bastion : toutes ses masses).
        let pleine = hordes::total(&unites) as f64;
        if pleine <= 0.0 || stock.unites + 1e-9 < pleine {
            continue;
        }
        if let Some(colon) = colon {
            // À la mesure de la base visée, telle qu'elle est maintenant.
            let cible_etat = etat_de(&mut *connexion, colon, compte_id, base).await?;
            if let Some(e) = cible_etat {
                unites = hordes::a_sa_mesure(d, &e, rang, &unites, instant);
            }
        }
        // D1320 : à sa mesure, jamais plus que ce que son stock a.
        unites = hordes::ramener(&unites, stock.unites.floor().max(0.0) as usize);
        let parties = hordes::total(&unites) as f64;
        if parties <= 0.0 {
            continue;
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
        let horde = Depart {
            ruche,
            cible: &cible,
            aerienne,
            unites: &unites,
            chemin: &chemin,
            arrivee,
        };
        partir(&mut *connexion, planete, horde, &mut stock, instant).await?;
        if let Some(p) = pretes.iter_mut().find(|p| p.ruche == ruche) {
            p.stock = stock;
        }
        en_route.push((ruche, cible));
    }

    // D1368 (Preda, 21/12 : « une attaque tous les jours à différents horaires minimum ») : une base que rien n'a visée
    // d'elle-même reçoit sa horde, à une heure tirée au sort 14 à 22 h après la précédente. La couvée la plus proche qui a
    // assez d'unités l'envoie ; aucune n'en a assez : la plus proche qui en a, avec ce qu'elle a.
    for c in colons.iter().filter(|c| visable(c) && c.5 == Some(true)) {
        let cible = format!("base:{}", c.0);
        if en_route.iter().any(|(_, x)| *x == cible) {
            continue;
        }
        let point = position(d, c.2);
        let voulue = derniere(c).map_or(instant, |t| hordes::attaque_voulue(d, t, &cible));
        pretes.sort_by(|a, b| {
            moteur::trajets::distance(a.lieu, point)
                .total_cmp(&moteur::trajets::distance(b.lieu, point))
        });
        let Some(loin) = pretes
            .first()
            .map(|p| moteur::trajets::distance(p.lieu, point))
        else {
            continue;
        };
        // Bien trop tôt, même par un long détour : rien à calculer.
        let detour_s = (loin / regles.vitesse_sol_u_h.max(1.0) * 3.0 * 3600.0) as i64;
        if instant + detour_s < voulue {
            continue;
        }
        let Some(etat) = etat_de(&mut *connexion, c.0, compte_id, base).await? else {
            continue;
        };
        'essais: for assez in [true, false] {
            for p in pretes.iter_mut().take(12) {
                let dispo = p.stock.unites.floor().max(0.0) as usize;
                if dispo == 0 {
                    continue;
                }
                let sol = moteur::trajets::atteignable(
                    p.lieu,
                    point,
                    d.terrain_rompu(instant, &ruptures),
                );
                let air = hordes::unites(d, p.niveau, true);
                let par_air = hordes::frappe_au_sol(d, &air)
                    && (!sol
                        || hordes::aerienne_pct(d, p.rang, instant, p.niveau, part_aerienne_pct));
                if !sol && !par_air {
                    continue;
                }
                let melange = if par_air {
                    air
                } else {
                    hordes::unites(d, p.niveau, false)
                };
                let voulues = hordes::a_sa_mesure(d, &etat, p.rang, &melange, instant);
                if assez && hordes::total(&voulues) > dispo {
                    continue;
                }
                let unites = hordes::ramener(&voulues, dispo);
                if unites.is_empty() {
                    continue;
                }
                let Some((chemin, arrivee)) =
                    hordes::tracer(d, &ruptures, p.lieu, point, par_air, instant)
                else {
                    continue;
                };
                // Elle arriverait trop tôt : elle attend, l'horloge des planètes repasse.
                if arrivee < voulue {
                    break 'essais;
                }
                let horde = Depart {
                    ruche: p.ruche,
                    cible: &cible,
                    aerienne: par_air,
                    unites: &unites,
                    chemin: &chemin,
                    arrivee,
                };
                partir(&mut *connexion, planete, horde, &mut p.stock, instant).await?;
                en_route.push((p.ruche, cible.clone()));
                break 'essais;
            }
        }
    }

    // D900 : un barrage qui cède après le dernier tracé d'une horde au sol la fait repartir du point atteint.
    // D1554 (Preda, 23/12 : « deux hordes partent attaquer un bastion qui n'existe pas ») : un bastion qui tombe ou
    // quitte le service pendant qu'une horde marche sur lui n'est plus sa cible : un autre l'attire, ou elle rentre.
    {
        let derniere = ruptures
            .iter()
            .map(|r| r.debut)
            .filter(|&t| t <= instant)
            .max()
            .unwrap_or(i64::MIN);
        let perdues: Vec<String> = (0..d.carte.bastions.len())
            .filter(|&b| hordes::cible_perdue(d, &base.bastions, b))
            .map(|b| format!("bastion:{b}"))
            .collect();
        type Marche = (i64, String, String, i64, i64, i32, String, bool);
        let marches: Vec<Marche> = sqlx::query_as(
            "select id, cible, chemin::text, depart, arrivee, ruche, unites::text, aerienne \
             from hordes where planete = $1 and depart < $2 and arrivee > $2 and cible not like 'essaimage:%' \
             and toxine is null \
             and ((not aerienne and coalesce(trace_le, depart) < $3) or cible = any($4)) \
             order by id for update",
        )
        .bind(planete)
        .bind(instant)
        .bind(derniere)
        .bind(&perdues)
        .fetch_all(&mut *connexion)
        .await?;
        // D1588 : la horde qu'un colon a réveillée garde le chemin et l'heure qu'on lui a dits.
        for (id, cible, chemin, depart, fin, ruche, unites, aerienne) in marches {
            let perdue = perdues.contains(&cible);
            let vers = match cible.split_once(':').filter(|_| !perdue) {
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
                Some(("infra", i)) => moteur::infrastructures::attaquables(d)
                    .find(|m| m.id == i)
                    .and_then(|m| moteur::infrastructures::point_mine(d, m)),
                _ => None,
            };
            let ancien: moteur::trajets::Chemin = serde_json::from_str(&chemin).unwrap_or_default();
            let retracer = |v: Point| {
                hordes::retracer(d, &ruptures, &ancien, aerienne, (depart, fin), instant, v)
            };
            let nouveau = vers.and_then(retracer);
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
            // D940 (Preda, Q-K131 : « la horde change de cible ») : plus de chemin au sol vers sa cible, elle
            // vise la plus proche qu'elle peut atteindre d'où elle est : un autre bastion en service (si elle allait
            // sur un bastion), sinon une autre base à sa portée, à sa mesure. Aucune : elle garde son ancien chemin.
            let ici = hordes::point_atteint(&ancien, (depart, fin), instant);
            let mut candidates: Vec<(String, Point, Option<Uuid>)> = if perdue {
                // D1554 : son bastion n'est plus là : celui qui l'attire d'où elle est, comme une couvée.
                hordes::bastion_attire(d, &base.bastions, ici)
                    .map(|b| (format!("bastion:{b}"), d.carte.bastions[b].point, None))
                    .into_iter()
                    .collect()
            } else if cible.starts_with("bastion:") {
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
                    .filter(|c| visable(c))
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
                if let Some(trace) = retracer(p) {
                    trouvee = Some((nouvelle, trace, colon));
                    break;
                }
            }
            let Some((nouvelle, (chemin, arrivee), colon)) = trouvee else {
                // D1120 (Preda, 16/12, Q-K151 : « elle rentre chez elle et repartira au prochain changement de marée ») :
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
                    let trace = retracer(lieu)?;
                    Some((nee_le, sante, trace))
                });
                match chez_elle {
                    Some((_, _, (chemin, arrivee))) => {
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
                        // La sortie suivante : au changement de marée qui suit son retour (D1320 : `sortie_le` est
                        // alors dans le futur, et la couvée attend jusque-là).
                        sqlx::query(
                            "update couvees set sortie_le = greatest(sortie_le, $3) where planete = $1 and ruche = $2",
                        )
                        .bind(planete)
                        .bind(ruche)
                        .bind(moteur::marees::fin_maree(arrivee))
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
                    // D1320 : à la mesure de la nouvelle base, jamais plus que ce qu'elle avait ; le reste rentre.
                    let avant = hordes::total(&unites);
                    unites =
                        hordes::ramener(&hordes::a_sa_mesure(d, &e, rang, &unites, instant), avant);
                    let reste = avant.saturating_sub(hordes::total(&unites)) as f64;
                    if reste > 0.0 {
                        let retour = instant + (instant - depart).max(0);
                        rendre(
                            &mut *connexion,
                            planete,
                            ruche,
                            id,
                            (reste, reste),
                            retour,
                            instant,
                        )
                        .await?;
                    }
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
    // D1354 : la horde de démonstration de la prise en main n’est pas dans la table : elle arrive telle quelle.
    if let Some(v) = base
        .vague
        .as_mut()
        .filter(|v| !v.unites.is_empty() && !v.tutoriel)
    {
        let arrivee: Option<(i64, String)> = sqlx::query_as(
            "select arrivee, unites::text from hordes where planete = $1 and cible = $2 and remise and ruche = $3 \
             and arrivee > $4 order by arrivee limit 1",
        )
        .bind(planete)
        .bind(format!("base:{compte_id}"))
        .bind(i32::try_from(v.ruche).unwrap_or(i32::MAX))
        .bind(base.calcule_le)
        .fetch_optional(&mut *connexion)
        .await?;
        match arrivee {
            // D1420 : et avec ce qu'un autre colon lui a laissé d'unités.
            Some((a, unites)) => {
                v.arrivee = a;
                v.unites = lire_unites(&unites);
            }
            // D940 : la horde a changé de cible (un barrage l'a coupée de cette base) : sa vague ne vient plus.
            None if v.arrivee > base.calcule_le => base.vague = None,
            None => {}
        }
    }

    // Les hordes qui viennent sur la base du colon deviennent sa vague (la plus proche d'abord).
    // D1523 : `remise` ne suffit pas. Lire sa base (`GET /api/base`) passe aussi par ici, mais ne l'enregistre pas : la
    // horde était notée remise, la vague jetée, et l'attaque disparaissait à la lecture suivante. Tant que la base
    // enregistrée n'a pas dépassé l'heure d'arrivée, elle n'a pas joué cette horde : on la lui redonne.
    type Remise = (i64, i32, bool, String, i64, Option<String>, Option<i32>);
    let remises: Vec<Remise> = sqlx::query_as(
        "select id, ruche, aerienne, unites::text, arrivee, \
         case when 'base:' || reveillee_par::text = cible then toxine end, soulage from hordes \
         where planete = $1 and cible = $2 and (not remise or (not appliquee and arrivee > $3)) order by arrivee",
    )
    .bind(planete)
    .bind(format!("base:{compte_id}"))
    .bind(base.calcule_le)
    .fetch_all(&mut *connexion)
    .await?;
    for (id, ruche, aerienne, unites, arrivee, toxine, soulage) in remises {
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
                tutoriel: false,
                toxine: vague_toxine(toxine, soulage),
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
                let unites = lire_unites(&unites);
                // D1420 : anéantie en route, elle quitte la carte.
                if unites.is_empty() {
                    return None;
                }
                let essaimage = cible
                    .strip_prefix("essaimage:")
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
                    unites,
                    bastion,
                    superviseur,
                    infra: moteur::infrastructures::de_cible(&cible).map(str::to_string),
                    essaimage,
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
    /// D1320 (lot L1) : son stock (biomasse, larves, unités prêtes, pertes) ; absent tant qu'aucun colon n'est passé.
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stock: Option<StockCouvee>,
    /// D1320 : les unités qu'il lui faut pour sa prochaine horde (contre un bastion : toutes ses masses).
    pub taille: f64,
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
    /// D1554 : l'infrastructure visée (son identifiant).
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub infra: Option<String>,
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
    /// D1120 : coupée de toute cible, elle rentre à sa couvée.
    pub retour: bool,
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
        Option<String>,
    );
    let couvees: Vec<Ligne> = sqlx::query_as(
        "select ruche, nee_le, sante, detruite_le, sortie_le, pause_le, x, y, stock::text from couvees \
         where planete = $1 order by ruche",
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
    for (ruche, nee_le, sante, detruite_le, sortie_le, pause, x, y, stock) in couvees {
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
                infra: moteur::infrastructures::de_cible(cible).map(str::to_string),
                retour: cible.starts_with(RETOUR),
                base: nom.clone(),
                aerienne: *aerienne,
                depart: *depart,
                arrivee: *arrivee,
                unites: lire_unites(unites),
            },
        );
        let sol = hordes::unites(d, niveau, false);
        // D1320 : où en est sa prochaine horde, d'après son stock : `depuis` et `plein_s` disent la part faite (le stock
        // sur la taille de la horde) et le temps d'en faire une au rythme d'une couvée réveillée (attirée par un
        // bastion : le sien) ; endormie, `pause` vaut maintenant et le client la fait avancer au ralenti.
        let lieu = x
            .zip(y)
            .map(|(x, y)| [x, y])
            .or_else(|| d.carte.ruches.get(rang).copied());
        let attiree = lieu
            .and_then(|l| hordes::bastion_attire(d, bastions, l))
            .is_some();
        let taille = moteur::couvees::taille_horde(d, niveau, attiree);
        let rythme = moteur::couvees::rythme(d, true, attiree, false);
        let plein_s = moteur::couvees::temps_pour(d, nee_le, sante, rythme, taille, instant).max(1);
        let stock: Option<StockCouvee> = stock.and_then(|s| serde_json::from_str(&s).ok());
        let part = stock
            .as_ref()
            .map_or(0.0, |s| (s.unites / taille.max(1.0)).clamp(0.0, 1.0));
        liste.push(Couveuse {
            ruche: rang,
            niveau,
            detruite: detruite_le.is_some_and(|t| t <= instant),
            depuis: match (&stock, sortie_le) {
                (Some(_), _) => Some(instant - (part * plein_s as f64).round() as i64),
                (None, s) => s,
            },
            pause: pause.map(|_| instant),
            plein_s,
            stock,
            taille,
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
