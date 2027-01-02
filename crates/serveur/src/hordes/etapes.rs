//! Les étapes d'un passage de l'Essaim, dans l'ordre où `hordes::avancer` les appelle.

use std::collections::BTreeMap;

use super::*;

/// Une couvée telle que la table la garde : numéro, naissance, santé, destruction, lieu, sortie, pause, gestion, stock.
pub(super) type Couvee = (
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

/// Un colon vu par l'Essaim : compte, nom, emplacement, étape de la prise en main, heure de la première horde, et si elle est venue.
pub(super) type Colon = (
    Uuid,
    String,
    Option<i64>,
    Option<i64>,
    Option<i64>,
    Option<bool>,
);

/// Ce que partagent les étapes d'un même passage.
pub(super) struct Passage<'a> {
    pub(super) d: &'static Donnees,
    pub(super) planete: &'a str,
    pub(super) compte_id: Uuid,
    pub(super) instant: i64,
    pub(super) ruptures: Vec<moteur::marees::Rupture>,
    pub(super) colons: Vec<Colon>,
    /// D1368 : l'arrivée de la dernière horde sur chaque base (ou de celle en marche).
    pub(super) dernieres: BTreeMap<String, i64>,
    pub(super) ordres: moteur::ordres::OrdresEsprit,
    pub(super) part_aerienne_pct: f64,
}

impl Passage<'_> {
    /// La dernière horde sur la base d'un colon ; la première du jeu libre compte.
    fn derniere(&self, c: &Colon) -> Option<i64> {
        self.dernieres
            .get(&format!("base:{}", c.0))
            .copied()
            .max(c.4)
    }
}

/// Les bases que l'Essaim peut viser : prise en main finie.
fn visable(c: &Colon) -> bool {
    c.3.unwrap_or(0) >= i64::from(TUTO_LIBRE)
}

/// Les hordes finies : celles d'un nid réveillé (D1588), les survivantes et celles rentrées chez elles (D1320).
pub(super) async fn retours(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    compte_id: Uuid,
    base: &mut EtatBase,
    instant: i64,
) -> Resultat<()> {
    let d = donnees_de(planete);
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
        "select id, ruche, unites::text, arrivee from hordes where planete = $1 \
         and (cible like 'retour:%' or cible like 'maraude:%') \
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
    Ok(())
}

/// Les couvées de la planète, verrouillées.
pub(super) async fn lire_couvees(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
) -> Resultat<Vec<Couvee>> {
    let couvees: Vec<Couvee> = sqlx::query_as(
        "select ruche, nee_le, sante, detruite_le, x, y, sortie_le, pause_le, gestion::text, stock::text from couvees \
         where planete = $1 \
         order by ruche for update",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    Ok(couvees)
}

/// Les colons de la planète dont la base tient debout.
pub(super) async fn lire_colons(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
) -> Resultat<Vec<Colon>> {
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
    Ok(colons)
}

/// D1911 : toutes les couvées avancent d'abord (stock, biomasse, ponte), écrites d'un coup.
pub(super) async fn avancer_couvees(
    connexion: &mut sqlx::PgConnection,
    p: &Passage<'_>,
    base: &EtatBase,
    couvees: Vec<Couvee>,
) -> Resultat<Vec<Avancee>> {
    let &Passage {
        d,
        planete,
        instant,
        ..
    } = p;
    let Passage { colons, ordres, .. } = p;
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
    Ok(avancees)
}

/// Les couvées qui ont de quoi lancent leur horde. Rend celles qui peuvent encore en envoyer une (D1368).
pub(super) async fn lancer(
    connexion: &mut sqlx::PgConnection,
    p: &Passage<'_>,
    base: &EtatBase,
    avancees: Vec<Avancee>,
    en_repit: &[i32],
    en_route: &mut Vec<(i32, String)>,
) -> Resultat<Vec<Prete>> {
    let &Passage {
        d,
        planete,
        compte_id,
        instant,
        part_aerienne_pct,
        ..
    } = p;
    let Passage {
        ruptures,
        colons,
        ordres,
        ..
    } = p;
    let regles = &d.front.hordes;
    let ecart_s = (regles.ecart_min_h * 3600.0) as i64;
    let superviseur_pct = moteur::ordres::superviseur_pct(d, ordres);
    let mut pretes: Vec<Prete> = Vec::new();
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
                                && p.derniere(c).is_none_or(|t| instant >= t + ecart_s)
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
            && !moteur::trajets::atteignable(lieu, point, d.terrain_rompu(instant, ruptures))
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
            if !moteur::trajets::atteignable(lieu, point, d.terrain_rompu(instant, ruptures)) {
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
                unites = hordes::a_sa_mesure(d, &e, &unites, instant);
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
            hordes::sortie_ver(d, lieu, point, niveau, d.terrain_rompu(instant, ruptures))
                .unwrap_or(lieu)
        };
        let Some((chemin, arrivee)) = hordes::tracer(d, ruptures, depart, point, aerienne, instant)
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
    Ok(pretes)
}

/// D1368 : l’attaque du jour des bases que rien n’a visées.
pub(super) async fn attaque_du_jour(
    connexion: &mut sqlx::PgConnection,
    p: &Passage<'_>,
    base: &EtatBase,
    pretes: &mut [Prete],
    en_route: &mut Vec<(i32, String)>,
) -> Resultat<()> {
    let &Passage {
        d,
        planete,
        compte_id,
        instant,
        part_aerienne_pct,
        ..
    } = p;
    let Passage {
        ruptures, colons, ..
    } = p;
    let regles = &d.front.hordes;
    // D1368 (Preda, 21/12 : « une attaque tous les jours à différents horaires minimum ») : une base que rien n'a visée
    // d'elle-même reçoit sa horde, à une heure tirée au sort 14 à 22 h après la précédente. La couvée la plus proche qui a
    // assez d'unités l'envoie ; aucune n'en a assez : la plus proche qui en a, avec ce qu'elle a.
    for c in colons.iter().filter(|c| visable(c) && c.5 == Some(true)) {
        let cible = format!("base:{}", c.0);
        if en_route.iter().any(|(_, x)| *x == cible) {
            continue;
        }
        let point = position(d, c.2);
        let voulue = p
            .derniere(c)
            .map_or(instant, |t| hordes::attaque_voulue(d, t, &cible));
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
                let sol =
                    moteur::trajets::atteignable(p.lieu, point, d.terrain_rompu(instant, ruptures));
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
                let voulues = hordes::a_sa_mesure(d, &etat, &melange, instant);
                if assez && hordes::total(&voulues) > dispo {
                    continue;
                }
                let unites = hordes::ramener(&voulues, dispo);
                if unites.is_empty() {
                    continue;
                }
                let Some((chemin, arrivee)) =
                    hordes::tracer(d, ruptures, p.lieu, point, par_air, instant)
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
    Ok(())
}

/// Les hordes en marche dont le chemin ou la cible a disparu (D900, D940, D1120, D1554).
pub(super) async fn retracer_marches(
    connexion: &mut sqlx::PgConnection,
    p: &Passage<'_>,
    base: &EtatBase,
    en_route: &mut Vec<(i32, String)>,
) -> Resultat<()> {
    let &Passage {
        d,
        planete,
        compte_id,
        instant,
        ..
    } = p;
    let Passage {
        ruptures, colons, ..
    } = p;
    let regles = &d.front.hordes;
    // D900 : un barrage qui cède après le dernier tracé d'une horde au sol la fait repartir du point atteint.
    // D1554 (Preda, 23/12 : « deux hordes partent attaquer un bastion qui n'existe pas ») : un bastion qui tombe ou
    // quitte le service pendant qu'une horde marche sur lui n'est plus sa cible : un autre l'attire, ou elle rentre.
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
             and cible not like 'maraude:%' \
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
        let retracer =
            |v: Point| hordes::retracer(d, ruptures, &ancien, aerienne, (depart, fin), instant, v);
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
            if let Some(e) = etat {
                // D1320 : à la mesure de la nouvelle base, jamais plus que ce qu'elle avait ; le reste rentre.
                let avant = hordes::total(&unites);
                unites = hordes::ramener(&hordes::a_sa_mesure(d, &e, &unites, instant), avant);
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
    Ok(())
}

/// La vague déjà remise au colon suit la horde de la table.
pub(super) async fn suivre_vague(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    compte_id: Uuid,
    base: &mut EtatBase,
) -> Resultat<()> {
    // Une horde déjà remise au colon, retracée depuis : sa vague arrive à la nouvelle heure.
    // D1354 : la horde de démonstration de la prise en main n’est pas dans la table : elle arrive telle quelle.
    if let Some(v) = base
        .vague
        .as_mut()
        .filter(|v| !v.unites.is_empty() && !v.tutoriel)
    {
        let arrivee: Option<(i64, String, String)> = sqlx::query_as(
            "select arrivee, unites::text, chemin::text from hordes where planete = $1 and cible = $2 and remise and ruche = $3 \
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
            Some((a, unites, chemin)) => {
                v.depuis = venue(&chemin);
                v.arrivee = a;
                v.unites = lire_unites(&unites);
            }
            // D940 : la horde a changé de cible (un barrage l'a coupée de cette base) : sa vague ne vient plus.
            None if v.arrivee > base.calcule_le => base.vague = None,
            None => {}
        }
    }
    Ok(())
}

/// D2092 : d'où cette horde débouche devant la colonie, lu sur le chemin qu'elle suit vraiment.
fn venue(chemin: &str) -> Option<[f64; 2]> {
    let chemin: moteur::trajets::Chemin = serde_json::from_str(chemin).ok()?;
    moteur::trajets::venue(&chemin)
}

/// Les hordes qui viennent sur la base du colon deviennent sa vague.
pub(super) async fn remettre(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    compte_id: Uuid,
    base: &mut EtatBase,
) -> Resultat<()> {
    // Les hordes qui viennent sur la base du colon deviennent sa vague (la plus proche d'abord).
    // D1523 : `remise` ne suffit pas. Lire sa base (`GET /api/base`) passe aussi par ici, mais ne l'enregistre pas : la
    // horde était notée remise, la vague jetée, et l'attaque disparaissait à la lecture suivante. Tant que la base
    // enregistrée n'a pas dépassé l'heure d'arrivée, elle n'a pas joué cette horde : on la lui redonne.
    type Remise = (
        i64,
        i32,
        bool,
        String,
        i64,
        Option<String>,
        Option<i32>,
        String,
    );
    let remises: Vec<Remise> = sqlx::query_as(
        "select id, ruche, aerienne, unites::text, arrivee, \
         case when 'base:' || reveillee_par::text = cible then toxine end, soulage, chemin::text from hordes \
         where planete = $1 and cible = $2 and (not remise or (not appliquee and arrivee > $3)) order by arrivee",
    )
    .bind(planete)
    .bind(format!("base:{compte_id}"))
    .bind(base.calcule_le)
    .fetch_all(&mut *connexion)
    .await?;
    for (id, ruche, aerienne, unites, arrivee, toxine, soulage, chemin) in remises {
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
                depuis: venue(&chemin),
            });
        }
        sqlx::query("update hordes set remise = true where id = $1")
            .bind(id)
            .execute(&mut *connexion)
            .await?;
    }
    Ok(())
}

/// Les hordes que montre la carte.
pub(super) async fn montrer(
    connexion: &mut sqlx::PgConnection,
    p: &Passage<'_>,
    base: &mut EtatBase,
) -> Resultat<()> {
    let &Passage {
        planete,
        compte_id,
        instant,
        ..
    } = p;
    let Passage { colons, .. } = p;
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
    // D2032 : les missions d'extermination des Superviseurs contre les petits groupes.
    let mut missions = if lignes.iter().any(|l| l.2.starts_with(MARAUDE)) {
        crate::exterminations::missions(&mut *connexion, planete, compte_id, instant).await?
    } else {
        Default::default()
    };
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
                    maraude: cible.starts_with(MARAUDE),
                    mission: missions.remove(&id),
                    depart,
                    arrivee,
                    chemin: serde_json::from_str(&chemin).ok()?,
                })
            },
        )
        .collect();
    Ok(())
}
