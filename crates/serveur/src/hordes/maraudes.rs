//! D2032 : les petits groupes de l'Essaim (`moteur::maraudes`) : le départ. Leurs unités sont prises au stock de leur couvée
//! (`partir`, inscrit au registre) ; à la fin de la promenade, les survivantes y rentrent (`etapes::retours`).

use super::*;

/// La cible d'un groupe : `maraude:<couvée>`. Il ne vise personne et ne compte pas parmi les hordes de son Essaimoir.
pub(crate) const MARAUDE: &str = "maraude:";

/// Un groupe de plus, si la planète en a la place et qu'une couvée loin de tout a des unités de reste. Au plus un par tour
/// d'horloge.
pub(super) async fn envoyer(
    connexion: &mut sqlx::PgConnection,
    p: &Passage<'_>,
    pretes: &mut [Prete],
) -> Resultat<()> {
    let &Passage {
        d,
        planete,
        instant,
        ..
    } = p;
    let r = moteur::maraudes::regles(d);
    let sorties: Vec<(i32, i64, i64, bool)> = sqlx::query_as(
        "select ruche, depart, arrivee, appliquee from hordes where planete = $1 and cible like 'maraude:%'",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    let dehors = sorties.iter().filter(|s| !s.3 && s.2 > instant).count();
    if dehors >= r.max || sorties.iter().any(|s| s.1 + r.ecart_s > instant) {
        return Ok(());
    }
    let lieux = moteur::maraudes::habites(d, p.colons.iter().map(|c| position(d, c.2)));
    // Les couvées reposées, dans un ordre tiré au hasard.
    let mut ordre: Vec<usize> = (0..pretes.len())
        .filter(|&i| {
            let c = &pretes[i];
            sorties
                .iter()
                .all(|s| s.0 != c.ruche || s.2 + r.repos_s <= instant)
                && moteur::maraudes::nombre(d, c.stock.unites, c.rang, instant) > 0
        })
        .collect();
    ordre.sort_by(|&a, &b| {
        let tire = |i: usize| moteur::flottes::tirage(instant, "maraude", pretes[i].rang);
        tire(a).total_cmp(&tire(b))
    });
    for i in ordre.into_iter().take(6) {
        let c = &mut pretes[i];
        let n = moteur::maraudes::nombre(d, c.stock.unites, c.rang, instant);
        let unites = moteur::maraudes::composition(d, c.niveau, n);
        if unites.is_empty() || !hordes::frappe_au_sol(d, &unites) {
            continue;
        }
        let Some((chemin, arrivee)) =
            moteur::maraudes::promenade(d, &p.ruptures, c.lieu, &lieux, instant, c.rang)
        else {
            continue;
        };
        let cible = format!("{MARAUDE}{}", c.ruche);
        let horde = Depart {
            ruche: c.ruche,
            cible: &cible,
            aerienne: false,
            unites: &unites,
            chemin: &chemin,
            arrivee,
        };
        partir(&mut *connexion, planete, horde, &mut c.stock, instant).await?;
        break;
    }
    Ok(())
}

/// Les groupes dehors à `instant`, pour prévenir les colons dont une flotte va les croiser.
pub(crate) async fn dehors(
    base: &sqlx::PgPool,
    planete: &str,
    instant: i64,
) -> Resultat<Vec<Horde>> {
    let lignes: Vec<(i64, i32, String, String, i64, i64)> = sqlx::query_as(
        "select id, ruche, unites::text, chemin::text, depart, arrivee from hordes \
         where planete = $1 and cible like 'maraude:%' and not appliquee and arrivee > $2",
    )
    .bind(planete)
    .bind(instant)
    .fetch_all(base)
    .await?;
    Ok(lignes
        .into_iter()
        .filter_map(|(id, ruche, unites, chemin, depart, arrivee)| {
            Some(Horde {
                id,
                ruche: usize::try_from(ruche).ok()?,
                aerienne: false,
                unites: lire_unites(&unites),
                bastion: None,
                superviseur: None,
                infra: None,
                essaimage: None,
                base: None,
                vers_moi: false,
                retour: false,
                maraude: true,
                mission: None,
                depart,
                arrivee,
                chemin: serde_json::from_str(&chemin).ok()?,
            })
        })
        .collect())
}
