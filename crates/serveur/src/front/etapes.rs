//! Les étapes du passage d'un colon sur le front, dans l'ordre où `front::synchroniser` les appelle.

use std::collections::BTreeSet;

use moteur::donnees::{Donnees, Point};
use moteur::front::ReglesFront;

use super::*;

/// Ce que partagent les étapes d'un même passage.
pub(super) struct Passage<'a> {
    pub(super) d: &'static Donnees,
    pub(super) planete: &'a str,
    pub(super) instant: i64,
    /// Les règles du front au niveau des chantiers de la planète (D891).
    pub(super) r: &'a ReglesFront,
    pub(super) niveaux: &'a moteur::batiments_etat::Niveaux,
    /// D847 : les structures prises par l'Essaim.
    pub(super) prises: &'a BTreeSet<String>,
    pub(super) structures: &'a [(String, Point)],
}

/// Les bastions encore inconnus du serveur naissent, à moitié pleins, avec leur dotation (D1158).
pub(super) async fn naitre(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    r: &ReglesFront,
    instant: i64,
) -> Resultat<()> {
    let d = donnees_de(planete);
    // Les bastions encore inconnus du serveur naissent maintenant, à moitié pleins (depart_pct).
    let connus: i64 = sqlx::query_scalar("select count(*) from bastions where planete = $1")
        .bind(planete)
        .fetch_one(&mut *connexion)
        .await?;
    let manquants = if usize::try_from(connus).unwrap_or(0) < d.carte.bastions.len() {
        0..d.carte.bastions.len()
    } else {
        0..0
    };
    for rang in manquants {
        let b = EtatBastion::neuf(r.bastion(rang), instant);
        let cree = sqlx::query(
            "insert into bastions (planete, bastion, munitions_kg, carburant_kg, plaques, etat_pct, maj_le, tourelles) \
             values ($1, $2, $3, $4, $5, $6, $7, $8) on conflict do nothing",
        )
        .bind(planete)
        .bind(i32::try_from(rang).unwrap_or(i32::MAX))
        .bind(b.munitions_kg)
        .bind(b.carburant_kg)
        .bind(b.plaques)
        .bind(b.etat_pct)
        .bind(b.maj_le)
        .bind(b.tourelles)
        .execute(&mut *connexion)
        .await?
        .rows_affected();
        // D1158 : sa dotation initiale, une seule fois, inscrite au registre de l'État.
        if cree > 0 {
            let lignes: Vec<moteur::trains_etat::Inscription> = [
                ("munitions_normale", b.munitions_kg),
                ("carburant", b.carburant_kg),
                ("plaque", b.plaques),
                (d.capitale.ateliers_capitale.tourelle.as_str(), b.tourelles),
            ]
            .into_iter()
            .filter(|(_, q)| *q > 1e-9)
            .map(|(o, q)| moteur::trains_etat::Inscription {
                instant,
                mouvement: moteur::registre::Mouvement::new(
                    o,
                    q,
                    moteur::registre::CREATION.to_string(),
                    moteur::registre::bastion(rang),
                    moteur::registre::Cause::DotationInitiale,
                ),
            })
            .collect();
            crate::trains_etat::inscrire(&mut *connexion, planete, &lignes).await?;
        }
    }
    Ok(())
}

/// Les bastions de la planète, verrouillés ; et ceux dont la base de données a l'état complet, tels qu'elle les garde (D1917).
pub(super) async fn lire_bastions(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    r: &ReglesFront,
) -> Resultat<(BTreeMap<usize, EtatBastion>, BTreeMap<usize, EtatBastion>)> {
    let lignes: Vec<LigneBastion> = sqlx::query_as(
        "select bastion, munitions_kg, carburant_kg, plaques, etat_pct, maj_le, tombe_le, nettoye_le, escouades_perdues, combats_escouades, tourelles, robots, gestion::text, garnison::text from bastions \
         where planete = $1 order by bastion for update",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    let mut bastions: BTreeMap<usize, EtatBastion> = BTreeMap::new();
    // D1917 : les bastions tels que la base de données les garde : seuls ceux qui en diffèrent s'écrivent.
    let mut gardes: BTreeMap<usize, EtatBastion> = BTreeMap::new();
    let coupes = chaine(&mut *connexion, planete).await?;
    for (
        rang,
        munitions_kg,
        carburant_kg,
        plaques,
        etat_pct,
        maj_le,
        tombe_le,
        nettoye_le,
        escouades_perdues,
        combats_escouades,
        tourelles,
        robots,
        gestion,
        garnison,
    ) in lignes
    {
        if let Ok(rang) = usize::try_from(rang) {
            // D1158 : sans valeur, sa garnison entière (les bastions d'avant le lot T4) ; tombé, aucune.
            let garde = tourelles.is_some();
            let tourelles = tourelles.unwrap_or(if tombe_le.is_some() {
                0.0
            } else {
                f64::from(r.bastion(rang).garnison.emplacements)
            });
            let b = EtatBastion {
                munitions_kg,
                carburant_kg,
                plaques,
                etat_pct,
                maj_le,
                tombe_le,
                nettoye_le,
                coupe: coupes.get(rang).copied().unwrap_or(false),
                escouades_perdues,
                combats_escouades,
                tourelles,
                // D1167, D1168 : ses robots ouvriers (aucun dit : ceux de départ).
                robots: robots.and_then(|n: i32| u32::try_from(n).ok()),
                renfort: None,
                // D1198 : son Dépôt et son gérant.
                gestion: serde_json::from_str(&gestion).unwrap_or_default(),
                // D1322 : la horde restée en garnison.
                garnison: garnison
                    .and_then(|g| serde_json::from_str(&g).ok())
                    .unwrap_or_default(),
            };
            if garde {
                gardes.insert(rang, b.clone());
            }
            bastions.insert(rang, b);
        }
    }
    Ok((bastions, gardes))
}

/// D1160 : les Superviseurs posent les plaques de leur gare pour se réparer.
pub(super) async fn reparer_superviseurs(
    connexion: &mut sqlx::PgConnection,
    p: &Passage<'_>,
    coups: &mut [Vec<moteur::superviseurs::Coup>],
    res: &mut moteur::trains_etat::ReseauEtat,
) -> Resultat<()> {
    let Passage {
        d,
        planete,
        instant,
        prises,
        ..
    } = *p;
    let rs = |rang: usize| moteur::batiments_etat::regles_structure(d, p.niveaux, rang);
    // D1160 (lot T6) : les Superviseurs posent les plaques de leur gare pour se réparer, jusqu'à maintenant.
    let (soins, lignes) = moteur::trains_etat::reparer_superviseurs(
        d,
        res,
        coups,
        &rs,
        &|k| prises.contains(&moteur::superviseurs::cible(k)),
        instant,
    );
    for (k, soin) in soins {
        sqlx::query(
                "insert into soins_structures (planete, structure, instant, pct) values ($1, $2, $3, $4)",
            )
            .bind(planete)
            .bind(i32::try_from(k).unwrap_or(i32::MAX))
            .bind(soin.instant)
            .bind(soin.soin_pct().unwrap_or(0.0))
            .execute(&mut *connexion)
            .await?;
    }
    crate::trains_etat::inscrire(&mut *connexion, planete, &lignes).await?;
    Ok(())
}

/// D1166 : la Capitale pose ses plaques sur ses infrastructures abîmées, en gardant de quoi servir le front.
pub(super) async fn reparer_infrastructures(
    connexion: &mut sqlx::PgConnection,
    p: &Passage<'_>,
    res: &mut moteur::trains_etat::ReseauEtat,
) -> Resultat<()> {
    let Passage { d, planete, .. } = *p;
    // D1166 (D1164) : la Capitale pose ses plaques sur ses infrastructures abîmées, en gardant de quoi servir le front.
    let t = maintenant_ms().div_euclid(1000);
    let mut coups_infra = crate::infrastructures::coups(&mut *connexion, planete, t).await?;
    let r = &d.capitale.ateliers_capitale.reparation;
    let garde = moteur::capitale_production::reserves(
        d,
        &res.production.capitale.besoins,
        res.production.capitale.reserve_h,
    )
    .get(moteur::infrastructures::PLAQUE)
    .copied()
    .unwrap_or(0.0)
        * r.garde_pct
        / 100.0;
    let (soins, lignes) =
        moteur::trains_etat::reparer_infrastructures(d, res, &mut coups_infra, garde, t);
    for (id, soin) in soins {
        crate::infrastructures::noter_soin(&mut *connexion, planete, &id, soin, "plaques", None)
            .await?;
    }
    crate::trains_etat::inscrire(&mut *connexion, planete, &lignes).await?;
    Ok(())
}

/// D1169 : les flottes de Réparateurs rentrées, puis celles qu'elle envoie aux structures abîmées.
pub(super) async fn envoyer_reparateurs(
    connexion: &mut sqlx::PgConnection,
    p: &Passage<'_>,
    coups: &[Vec<moteur::superviseurs::Coup>],
    bastions: &BTreeMap<usize, EtatBastion>,
    res: &mut moteur::trains_etat::ReseauEtat,
) -> Resultat<()> {
    let Passage {
        d,
        planete,
        instant,
        r,
        prises,
        structures,
        ..
    } = *p;
    let rs = |rang: usize| moteur::batiments_etat::regles_structure(d, p.niveaux, rang);
    // D1169 : ses flottes de Réparateurs rentrées, puis celles qu'elle envoie aux structures abîmées.
    let mut lignes = moteur::reparateurs_etat::rentrer(d, res, instant);
    let mut abimees: Vec<moteur::reparateurs_etat::Abimee> = structures
        .iter()
        .enumerate()
        .filter(|(k, (id, _))| !prises.contains(id) && *k < coups.len())
        .map(|(k, (id, _))| {
            let regles = rs(k);
            let pct = moteur::superviseurs::etat(&regles, &coups[k], instant).pct;
            (id.clone(), pct, regles.plaques_par_pct)
        })
        .collect();
    let par_pct = d.capitale.ateliers_capitale.reparation.plaques_par_pct;
    for (id, pct) in crate::infrastructures::etats(&mut *connexion, planete, instant).await? {
        // D1458 : un barrage ne se refait qu'avec les plaques des colons.
        if moteur::barrages::numero(d, &id).is_some() {
            continue;
        }
        abimees.push((moteur::infrastructures::cible(&id), pct, par_pct));
    }
    for (&k, b) in bastions {
        if b.tombe_le.is_none() && front::en_service(d, bastions, k) {
            abimees.push((
                format!("bastion:{k}"),
                b.etat_pct,
                r.bastion(k).plaques_par_pct,
            ));
        }
    }
    let garde = moteur::capitale_production::reserves(
        d,
        &res.production.capitale.besoins,
        res.production.capitale.reserve_h,
    )
    .get("plaque")
    .copied()
    .unwrap_or(0.0)
        * d.capitale.ateliers_capitale.reparation.garde_pct
        / 100.0;
    // D1406 : au seuil que règle le Gouvernement, s'il en a donné un.
    let seuil = crate::ordres::gouvernement(&mut *connexion, planete, instant)
        .await?
        .seuil_reparateurs_pct
        .unwrap_or(d.capitale.ateliers_capitale.reparateurs.seuil_pct);
    lignes.extend(moteur::reparateurs_etat::composer_au_seuil(
        d, res, &abimees, garde, seuil, instant,
    ));
    crate::trains_etat::inscrire(&mut *connexion, planete, &lignes).await?;
    Ok(())
}

/// Les dépôts des colons aux Superviseurs montent dans les trains d'État (D1155).
pub(super) async fn embarquer_depots(
    connexion: &mut sqlx::PgConnection,
    p: &Passage<'_>,
    depots: &[(i64, LivraisonBastion)],
    res: &mut moteur::trains_etat::ReseauEtat,
) -> Resultat<()> {
    let Passage { d, planete, .. } = *p;
    for (id, l) in depots {
        if let (Some(s), Some(point)) = (
            l.superviseur,
            d.carte.bastions.get(l.bastion).map(|b| b.point),
        ) {
            let gare = moteur::registre::gare(s);
            let contenu: BTreeMap<String, f64> = [
                ("munitions_normale", l.munitions_kg),
                ("carburant", l.carburant_kg),
                ("plaque", l.plaques),
            ]
            .into_iter()
            .filter(|(_, q)| *q > 1e-9)
            .map(|(o, q)| (o.to_string(), q))
            .collect();
            let lignes: Vec<moteur::trains_etat::Inscription> = contenu
                .iter()
                .map(|(o, q)| moteur::trains_etat::Inscription {
                    instant: l.instant,
                    mouvement: moteur::registre::Mouvement::new(
                        o,
                        *q,
                        format!("livraison:{id}"),
                        gare.clone(),
                        moteur::registre::Cause::LivraisonColon,
                    )
                    .par(moteur::registre::bastion(l.bastion)),
                })
                .collect();
            crate::trains_etat::inscrire(&mut *connexion, planete, &lignes).await?;
            let vers = moteur::trains_etat::gare_du_bastion(d, point);
            res.deposer(&gare, &vers, Some(l.bastion), contenu, Some(*id), l.instant);
        }
        sqlx::query("update bastion_livraisons set appliquee = true where id = $1")
            .bind(id)
            .execute(&mut *connexion)
            .await?;
    }
    Ok(())
}

/// Le délestage des réseaux : le Canal Radio de l’abonné le dit quand il commence.
pub(super) fn delester(base: &mut EtatBase, production: &Production, instant: i64) {
    for (id, &p) in &production.parts {
        let avant = moteur::reseaux::part(base, id);
        if p < 0.999 && avant >= 0.999 && moteur::reseaux::actif(base, id, instant) {
            let note = moteur::journal::Evenement::Delestage {
                reseau: id.clone(),
                pct: p * 100.0,
            };
            moteur::journal::noter(base, instant, note);
        }
    }
    base.parts_reseaux = production
        .parts
        .iter()
        .filter(|(_, &p)| p < 0.999)
        .map(|(id, &p)| (id.clone(), p))
        .collect();
}

/// Un bastion avance jusqu'à cet instant. D937 : avec ses bâtiments au niveau de sa région.
pub(super) fn avancer_bastion(
    p: &Passage<'_>,
    bastions: &mut BTreeMap<usize, EtatBastion>,
    rang: usize,
    jusqua: i64,
) {
    let service = front::en_service(p.d, bastions, rang);
    if let Some(b) = bastions.get_mut(&rang) {
        front::avancer(p.r.bastion(rang), b, jusqua, service);
    }
}

/// Les livraisons arrivées, dans l'ordre : chaque bastion avance jusqu'à l'arrivée, puis les reçoit.
pub(super) async fn recevoir_livraisons(
    connexion: &mut sqlx::PgConnection,
    p: &Passage<'_>,
    bastions: &mut BTreeMap<usize, EtatBastion>,
    lots_arrives: Vec<moteur::trains_etat::Arrivee>,
) -> Resultat<()> {
    let Passage {
        d,
        planete,
        instant,
        r,
        ..
    } = *p;
    // Les livraisons arrivées, dans l'ordre : chaque bastion avance jusqu'à l'arrivée, puis les reçoit.
    // D864 : les dépôts aux Superviseurs voyagent en trains d'État (D1155) ; restent ici ceux portés par le colon (et les
    // anciens convois).
    type LigneLivraison = (i64, i32, i64, f64, f64, f64, String, bool);
    // D1158, D1159 : les tourelles de garnison et les escouades arrivées par les trains, par (bastion, instant).
    let mut unites_arrivees: BTreeMap<(i32, i64), (f64, f64, f64)> = BTreeMap::new();
    let lignes: Vec<LigneLivraison> = sqlx::query_as(
        "select id, bastion, arrivee, munitions_kg, carburant_kg, plaques, voie, nettoyage from bastion_livraisons \
         where planete = $1 and not appliquee and arrivee <= $2 and (voie = 'moi' or superviseur is null) \
         order by arrivee, id",
    )
    .bind(planete)
    .bind(instant)
    .fetch_all(&mut *connexion)
    .await?;
    let mut arrivees: Vec<LigneLivraison> = lignes;
    for a in lots_arrives {
        if a.tourelles > 1e-9 || a.escouades > 1e-9 || a.robots > 1e-9 {
            let u = unites_arrivees
                .entry((i32::try_from(a.bastion).unwrap_or(i32::MAX), a.instant))
                .or_default();
            u.0 += a.tourelles;
            u.1 += a.escouades;
            u.2 += a.robots;
        }
        arrivees.push((
            -1,
            i32::try_from(a.bastion).unwrap_or(i32::MAX),
            a.instant,
            a.munitions_kg,
            a.carburant_kg,
            a.plaques,
            "superviseur".to_string(),
            false,
        ));
    }
    arrivees.sort_by_key(|l| (l.2, l.0));
    for (id, rang, arrivee, munitions_kg, carburant_kg, plaques, voie, nettoyage) in arrivees {
        let Ok(rang) = usize::try_from(rang) else {
            continue;
        };
        avancer_bastion(p, bastions, rang, arrivee);
        if let Some(b) = bastions.get_mut(&rang) {
            let l = LivraisonBastion {
                bastion: rang,
                instant: arrivee,
                arrivee,
                munitions_kg,
                carburant_kg,
                plaques,
                voie: voie_de(&voie),
                prime_tx: 0,
                civisme: 0,
                acheminement_tx: 0,
                nettoyage,
                superviseur: None,
            };
            // D1322 : nettoyé, sa garnison est morte.
            let garnison = moteur::hordes::total(&b.garnison) as f64;
            front::recevoir(r.bastion(rang), b, &l);
            if garnison > 0.0 && b.garnison.is_empty() {
                let ligne = [moteur::registre::Mouvement::new(
                    moteur::registre::UNITES_ESSAIM,
                    garnison,
                    moteur::registre::garnison(rang),
                    moteur::registre::MORTS_ESSAIM.to_string(),
                    moteur::registre::Cause::MortHorde,
                )];
                crate::bases::inscrire_registre(&mut *connexion, planete, arrivee, &ligne).await?;
            }
            if id < 0 {
                if let Some((t, e, robots)) = unites_arrivees.remove(&(l.bastion as i32, arrivee)) {
                    // D1168 : ses robots ouvriers, dans son Chantier. D1198 : géré à la main, tout reste au Dépôt.
                    b.recevoir_unites(
                        r.bastion(rang),
                        (t, e, robots),
                        d.capitale.ateliers_capitale.constructeur.robots_max,
                        arrivee,
                    );
                }
            }
        }
        if id >= 0 {
            sqlx::query("update bastion_livraisons set appliquee = true where id = $1")
                .bind(id)
                .execute(&mut *connexion)
                .await?;
        }
    }
    Ok(())
}

/// D862 : les attaques des flottes d'autres planètes arrivées sur les bastions.
pub(super) async fn subir_attaques(
    connexion: &mut sqlx::PgConnection,
    p: &Passage<'_>,
    bastions: &mut BTreeMap<usize, EtatBastion>,
) -> Resultat<()> {
    let Passage {
        planete, instant, ..
    } = *p;
    // D862 : les attaques des flottes d'autres planètes arrivées sur les bastions.
    type LigneAttaque = (i64, i32, i64, f64);
    let attaques: Vec<LigneAttaque> = sqlx::query_as(
        "select id, bastion, arrivee, degats from sabotages where planete = $1 and bastion is not null \
         and resolu and not applique and arrivee_le <= now() order by arrivee_le, id for update",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    for (id, rang, arrivee, degats) in attaques {
        if let Ok(rang) = usize::try_from(rang) {
            avancer_bastion(p, bastions, rang, arrivee.min(instant));
            if let Some(b) = bastions.get_mut(&rang) {
                front::subir(b, degats, arrivee.min(instant).max(b.maj_le));
            }
        }
        sqlx::query("update sabotages set applique = true where id = $1")
            .bind(id)
            .execute(&mut *connexion)
            .await?;
    }
    Ok(())
}

/// D896 : les hordes de l'Essaim arrivées sur les bastions. Rend les bases des autres colons touchées par ces combats.
pub(super) async fn combattre_hordes(
    connexion: &mut sqlx::PgConnection,
    p: &Passage<'_>,
    compte_id: Uuid,
    base: &mut EtatBase,
    bastions: &mut BTreeMap<usize, EtatBastion>,
) -> Resultat<crate::soutiens::Autres> {
    let Passage {
        d,
        planete,
        instant,
        r,
        niveaux,
        ..
    } = *p;
    // D896 : les hordes de l'Essaim arrivées sur les bastions.
    let mut autres = crate::soutiens::Autres::new();
    for (id, rang, arrivee, unites, ruche, depart) in
        crate::hordes::arrivees_bastions(&mut *connexion, planete, instant).await?
    {
        // D1320 : ce qui reste debout de la horde rentre à sa couvée (un bastion tombé ne lui ôte personne).
        let mut parties = moteur::hordes::total(&unites) as f64;
        let mut debout = parties;
        avancer_bastion(p, bastions, rang, arrivee.min(instant));
        if let Some(b) = bastions.get_mut(&rang) {
            // D1113 : un vrai combat contre le bastion à son niveau, sa garnison et ses escouades ; D1114 : ses
            // tourelles tirent leurs munitions ; D1122 : les flottes des colons en soutien se battent avec lui.
            let degats = match moteur::front::cible_infra(d, niveaux, rang) {
                Some(mut cible) if b.tombe_le.is_none() => {
                    let cle = front::cible(rang);
                    let postes = crate::soutiens::rassembler(
                        &mut *connexion,
                        (planete, &cle),
                        (compte_id, &*base),
                        &mut autres,
                        arrivee,
                    )
                    .await?;
                    cible.soutiens = postes.iter().map(|p| p.copie.clone()).collect();
                    let avant_combat = b.clone();
                    let ((degats, blessures, survivantes), vue) =
                        moteur::hordes::combat_bastion_a_revoir(
                            d,
                            r.bastion(rang),
                            b,
                            &unites,
                            &cible,
                            arrivee,
                            (&cle, planete),
                        );
                    let nom = d
                        .carte
                        .bastions
                        .get(rang)
                        .map_or(String::new(), |f| format!("Bastion {}", f.nom));
                    // D1813 : la Capitale paie les Supports.
                    let valu = crate::metiers::payer_soutiens(
                        d,
                        r.bastion(rang),
                        base,
                        &mut autres,
                        &postes,
                        (&avant_combat, &unites, &cible),
                        ((degats, survivantes), &blessures),
                        (&nom, arrivee),
                    );
                    if let Some((combat, horde)) = &vue {
                        crate::soutiens::garder(base, &mut autres, &postes, (combat, horde), &valu);
                    }
                    crate::soutiens::blesser(
                        base,
                        &mut autres,
                        &postes,
                        &blessures,
                        (&nom, ESSAIM, false),
                        arrivee,
                    );
                    // D1174 (Q-K209) : chaque flotte en soutien du bastion attaqué gagne de la réputation.
                    crate::soutiens::recompenser(base, &mut autres, &postes, arrivee);
                    debout = survivantes as f64;
                    degats
                }
                _ => 0.0,
            };
            let debout_avant = b.tombe_le.is_none();
            front::subir(b, degats, arrivee.min(instant).max(b.maj_le));
            // D1322 (lot L3) : la horde qui le fait tomber y reste en garnison (ses unités encore debout).
            if debout_avant && b.tombe_le.is_some() && debout > 0.0 {
                b.garnison = moteur::hordes::ramener(&unites, debout.floor() as usize);
                let restees = moteur::hordes::total(&b.garnison) as f64;
                let ligne = [moteur::registre::Mouvement::new(
                    moteur::registre::UNITES_ESSAIM,
                    restees,
                    moteur::registre::horde(id),
                    moteur::registre::garnison(rang),
                    moteur::registre::Cause::Garnison,
                )];
                crate::bases::inscrire_registre(&mut *connexion, planete, arrivee, &ligne).await?;
                // Ce qu'elle a laissé en garnison ne rentre pas (le reste de ses survivantes, s'il y en a, rentre).
                debout = (debout - restees).max(0.0);
                parties -= restees;
            }
            // D898 : la page du bastion montre les coups reçus.
            sqlx::query("update hordes set degats = $2 where id = $1")
                .bind(id)
                .bind(degats)
                .execute(&mut *connexion)
                .await?;
        }
        let retour = arrivee + (arrivee - depart).max(0);
        crate::hordes::rendre(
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
    Ok(autres)
}

/// D1911 : tous les bastions d'un coup, et seulement ceux qui ont changé.
pub(super) async fn ecrire_bastions(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    bastions: &BTreeMap<usize, EtatBastion>,
    gardes: &BTreeMap<usize, EtatBastion>,
) -> Resultat<()> {
    let (rangs, etats): (Vec<i32>, Vec<&EtatBastion>) = bastions
        .iter()
        .filter(|(rang, b)| !gardes.get(rang).is_some_and(|g| garde_pareil(g, b)))
        .map(|(&rang, b)| (i32::try_from(rang).unwrap_or(i32::MAX), b))
        .unzip();
    if !rangs.is_empty() {
        let nombres = |f: fn(&EtatBastion) -> f64| etats.iter().map(|b| f(b)).collect::<Vec<_>>();
        sqlx::query(
        "update bastions b set munitions_kg = t.munitions_kg, carburant_kg = t.carburant_kg, plaques = t.plaques, \
         etat_pct = t.etat_pct, maj_le = t.maj_le, tombe_le = t.tombe_le, nettoye_le = t.nettoye_le, \
         escouades_perdues = t.escouades_perdues, combats_escouades = t.combats_escouades, tourelles = t.tourelles, \
         robots = t.robots, gestion = t.gestion::jsonb, garnison = t.garnison::jsonb \
         from unnest($2::int[], $3::float8[], $4::float8[], $5::float8[], $6::float8[], $7::bigint[], $8::bigint[], \
         $9::bigint[], $10::float8[], $11::float8[], $12::float8[], $13::int[], $14::text[], $15::text[]) \
         as t(bastion, munitions_kg, carburant_kg, plaques, etat_pct, maj_le, tombe_le, nettoye_le, \
         escouades_perdues, combats_escouades, tourelles, robots, gestion, garnison) \
         where b.planete = $1 and b.bastion = t.bastion and (b.munitions_kg, b.carburant_kg, b.plaques, b.etat_pct, \
         b.maj_le, b.tombe_le, b.nettoye_le, b.escouades_perdues, b.combats_escouades, b.tourelles, b.robots, \
         b.gestion, b.garnison) is distinct from (t.munitions_kg, t.carburant_kg, t.plaques, t.etat_pct, t.maj_le, \
         t.tombe_le, t.nettoye_le, t.escouades_perdues, t.combats_escouades, t.tourelles, t.robots, \
         t.gestion::jsonb, t.garnison::jsonb)",
    )
    .bind(planete)
    .bind(&rangs)
    .bind(nombres(|b| b.munitions_kg))
    .bind(nombres(|b| b.carburant_kg))
    .bind(nombres(|b| b.plaques))
    .bind(nombres(|b| b.etat_pct))
    .bind(etats.iter().map(|b| b.maj_le).collect::<Vec<_>>())
    .bind(etats.iter().map(|b| b.tombe_le).collect::<Vec<_>>())
    .bind(etats.iter().map(|b| b.nettoye_le).collect::<Vec<_>>())
    .bind(nombres(|b| b.escouades_perdues))
    .bind(nombres(|b| b.combats_escouades))
    .bind(nombres(|b| b.tourelles))
    .bind(
        etats
            .iter()
            .map(|b| b.robots.and_then(|n| i32::try_from(n).ok()))
            .collect::<Vec<_>>(),
    )
    .bind(
        etats
            .iter()
            .map(|b| serde_json::to_string(&b.gestion).unwrap_or_else(|_| "{}".into()))
            .collect::<Vec<_>>(),
    )
    .bind(
        etats
            .iter()
            .map(|b| {
                (!b.garnison.is_empty())
                    .then(|| serde_json::to_string(&b.garnison).unwrap_or_default())
            })
            .collect::<Vec<_>>(),
    )
    .execute(&mut *connexion)
    .await?;
    }
    Ok(())
}
