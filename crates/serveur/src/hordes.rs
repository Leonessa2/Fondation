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

mod etapes;
mod maraudes;

use etapes::Passage;
pub(crate) use maraudes::{dehors, MARAUDE};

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
    compte_id: Uuid,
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
        if cible.starts_with(MARAUDE) {
            crate::exterminations::aneanti(&mut *connexion, planete, r.horde, compte_id).await?;
        }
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
        reprendre(&mut *connexion, planete, compte_id, &r, instant).await?;
    }
    etapes::retours(&mut *connexion, planete, compte_id, base, instant).await?;
    // D1322 (lot L3) : les essaimages d'abord (départs et arrivées : refonder une couvée passe avant), puis les reines
    // du grand nid.
    essaimer(&mut *connexion, planete, &ruptures, instant).await?;
    distribuer_reines(&mut *connexion, planete, instant).await?;
    let couvees = etapes::lire_couvees(&mut *connexion, planete).await?;
    let mut en_route: Vec<(i32, String)> =
        sqlx::query_as("select ruche, cible from hordes where planete = $1 and arrivee > $2 and cible not like 'maraude:%'")
            .bind(planete)
            .bind(instant)
            .fetch_all(&mut *connexion)
            .await?;
    let colons = etapes::lire_colons(&mut *connexion, planete).await?;
    // D1368 : l'arrivée de la dernière horde sur chaque base (ou de celle en marche) ; la première du jeu libre compte.
    let dernieres: std::collections::BTreeMap<String, i64> = sqlx::query_as::<_, (String, i64)>(
        "select cible, max(arrivee) from hordes where planete = $1 and cible like 'base:%' group by cible",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?
    .into_iter()
    .collect();
    // D1179 : les ordres de l'Esprit (front principal, part des Superviseurs, part aérienne), bornés ; aucun : les règles.
    let ordres = crate::ordres::esprit(&mut *connexion, planete, instant).await?;
    // D1545, D1588 : les nids réveillés par la toxine : ils laissent leur bastion tranquille un temps.
    let en_repit = crate::toxine::en_repit(&mut *connexion, planete, instant).await?;
    let p = Passage {
        d,
        planete,
        compte_id,
        instant,
        part_aerienne_pct: moteur::ordres::part_aerienne_pct(d, &ordres),
        ruptures,
        colons,
        dernieres,
        ordres,
    };
    let avancees = etapes::avancer_couvees(&mut *connexion, &p, base, couvees).await?;
    let mut pretes = etapes::lancer(
        &mut *connexion,
        &p,
        base,
        avancees,
        &en_repit,
        &mut en_route,
    )
    .await?;
    // D2032, D2048 : l'attaque du jour, les petits groupes et leurs missions, à l'horloge des planètes seulement : aucun colon
    // n'attend ces calculs.
    if compte_id.is_nil() {
        etapes::attaque_du_jour(&mut *connexion, &p, base, &mut pretes, &mut en_route).await?;
        maraudes::envoyer(&mut *connexion, &p, &mut pretes).await?;
        crate::exterminations::avancer(&mut *connexion, planete, instant).await?;
    }
    etapes::retracer_marches(&mut *connexion, &p, base, &mut en_route).await?;
    etapes::suivre_vague(&mut *connexion, planete, compte_id, base).await?;
    etapes::remettre(&mut *connexion, planete, compte_id, base).await?;
    etapes::montrer(&mut *connexion, &p, base).await?;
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
