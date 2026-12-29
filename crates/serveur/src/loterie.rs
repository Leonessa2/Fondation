//! PredaMillion, la loterie au Tiki Bar, commune à toutes les planètes (D1101, D1102). Les règles et le tirage sont dans
//! [`moteur::loterie`] ; ici, les tickets (`loterie_tickets`), les tirages enregistrés (`loterie_tirages`) et les gains
//! (`loterie_gains`), versés au gagnant à son prochain geste comme les remboursements d'un prêt (D985).
//!
//! Le tirage d'une semaine se fait la première fois qu'un colon regarde la loterie ou y joue après
//! l'heure du tirage : une seule fois (verrou), au hasard, puis enregistré. PNN l'annonce sur toutes les planètes. Le dixième du ticket qui
//! ne va pas à la cagnotte va au Trésor public de la planète du joueur.

use std::time::Duration;

use axum::extract::State;
use axum::Json;
use moteur::actions::Refus;
use moteur::etat::EtatBase;
use moteur::loterie::{self, ReglesLoterie};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::{enregistrer, ma_base, maintenant_ms, mouvement_tresor, regle, ReponseBase};
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Un tirage, tel que le voit un colon.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct TirageVu {
    #[ts(type = "number")]
    pub semaine: i64,
    pub numeros: Vec<u8>,
    #[ts(type = "number")]
    pub cagnotte_tx: i64,
    /// Le nombre de gagnants et le gain d'un ticket gagnant, rang par rang (le premier : 5 bons numéros).
    pub gagnants: Vec<u32>,
    #[ts(type = "Array<number>")]
    pub gain_par_rang: Vec<i64>,
    #[ts(type = "number")]
    pub report_tx: i64,
    /// Les colons du premier rang.
    pub premiers: Vec<String>,
}

/// Un ticket du colon.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct TicketVu {
    #[ts(type = "number")]
    pub semaine: i64,
    pub numeros: Vec<u8>,
    /// Une semaine tirée : le rang (0 : le premier) et le gain ; aucun : pas encore tiré, ou perdant.
    #[ts(optional)]
    pub rang: Option<u8>,
    #[ts(optional, type = "number")]
    pub gain_tx: Option<i64>,
}

/// `GET /api/loterie` : la semaine en cours, sa cagnotte, ses tickets, et le dernier tirage.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct Loterie {
    #[ts(type = "number")]
    pub semaine: i64,
    /// L'heure réelle (secondes Unix) du prochain tirage.
    #[ts(type = "number")]
    pub tirage_le: i64,
    /// La cagnotte du prochain tirage : les tickets de la semaine et le report.
    #[ts(type = "number")]
    pub cagnotte_tx: i64,
    #[ts(type = "number")]
    pub tickets_semaine: i64,
    /// Les tickets du colon : ceux de la semaine, puis ceux des dernières semaines.
    pub mes_tickets: Vec<TicketVu>,
    #[ts(optional)]
    pub dernier: Option<TirageVu>,
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeTicket {
    pub numeros: Vec<u8>,
}

/// D1102 : une seule loterie pour toutes les planètes ; ses tickets et tirages sont rangés sous ce nom.
const COMMUNE: &str = "preda";

fn regles() -> &'static ReglesLoterie {
    &moteur::donnees::donnees().tiki.predamillion
}

fn reel_s() -> i64 {
    maintenant_ms() / 1000
}

/// La graine d'un tirage, que personne ne peut prévoir. Le générateur du système en panne : pas de tirage.
fn graine() -> Resultat<u64> {
    let mut octets = [0u8; 8];
    getrandom::fill(&mut octets).map_err(|e| {
        tracing::error!("générateur aléatoire : {e}");
        ErreurApi::Interne
    })?;
    Ok(u64::from_le_bytes(octets))
}

/// Tire les semaines passées de la planète qui ne l'ont pas encore été (dans l'ordre, pour que les reports suivent),
/// verse les gains dans `loterie_gains` et fait annoncer chaque tirage par PNN.
pub(crate) async fn tirer_dues(c: &mut sqlx::PgConnection) -> Resultat<()> {
    let planete = COMMUNE;
    let r = regles();
    let courante = loterie::semaine(r, reel_s());
    sqlx::query("select pg_advisory_xact_lock(hashtext($1))")
        .bind(format!("loterie:{planete}"))
        .execute(&mut *c)
        .await?;
    let derniere: Option<(i64, i64)> = sqlx::query_as(
        "select semaine, report_tx from loterie_tirages where planete = $1 order by semaine desc limit 1",
    )
    .bind(planete)
    .fetch_optional(&mut *c)
    .await?;
    let premiere_ticket: Option<i64> =
        sqlx::query_scalar("select min(semaine) from loterie_tickets where planete = $1")
            .bind(planete)
            .fetch_one(&mut *c)
            .await?;
    let (debut, mut report) = match (derniere, premiere_ticket) {
        (Some((s, report)), _) => (s + 1, report),
        (None, Some(s)) => (s, 0),
        (None, None) => return Ok(()),
    };
    for s in debut..courante {
        let tickets: Vec<(i64, Uuid, Vec<i16>, String)> = sqlx::query_as(
            "select t.id, t.base_id, t.numeros, b.nom from loterie_tickets t join bases b on b.id = t.base_id \
             where t.planete = $1 and t.semaine = $2 order by t.id",
        )
        .bind(planete)
        .bind(s)
        .fetch_all(&mut *c)
        .await?;
        let cagnotte = report + loterie::part_cagnotte(r) * tickets.len() as i64;
        let tirage = loterie::tirer(r, graine()?);
        let grilles: Vec<Vec<u8>> = tickets
            .iter()
            .map(|t| t.2.iter().map(|&n| n as u8).collect())
            .collect();
        let p = loterie::repartir(r, cagnotte, &grilles, &tirage);
        let mut premiers = Vec::new();
        for ((id, base, _, nom), (grille, gain)) in tickets.iter().zip(grilles.iter().zip(&p.gains))
        {
            if *gain <= 0 {
                continue;
            }
            let rang = loterie::rang(r, grille, &tirage).unwrap_or(0) as i16;
            if rang == 0 {
                premiers.push(nom.clone());
            }
            sqlx::query(
                "insert into loterie_gains (ticket, base_id, planete, semaine, rang, tx) values ($1, $2, $3, $4, $5, $6)",
            )
            .bind(id)
            .bind(base)
            .bind(planete)
            .bind(s)
            .bind(rang)
            .bind(gain)
            .execute(&mut *c)
            .await?;
        }
        sqlx::query(
            "insert into loterie_tirages (planete, semaine, numeros, cagnotte_tx, report_tx, gagnants, gain_par_rang, premiers) \
             values ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(planete)
        .bind(s)
        .bind(tirage.iter().map(|&n| i16::from(n)).collect::<Vec<_>>())
        .bind(cagnotte)
        .bind(p.report_tx)
        .bind(p.gagnants.iter().map(|&n| n as i32).collect::<Vec<_>>())
        .bind(&p.gain_par_rang)
        .bind(&premiers)
        .execute(&mut *c)
        .await?;
        report = p.report_tx;
        // PNN annonce le tirage : les numéros, la cagnotte, les gagnants du premier rang.
        let numeros = tirage
            .iter()
            .map(u8::to_string)
            .collect::<Vec<_>>()
            .join(" ");
        let annonce = loterie::tirage_de(r, s) - reel_s();
        // PNN l'annonce sur toutes les planètes.
        for planete in moteur::donnees::PLANETES {
            crate::superviseurs::annoncer(
                &mut *c,
                &crate::superviseurs::Nouvelle {
                    planete,
                    genre: "predamillion",
                    pillard: &premiers.join(", "),
                    // D1120 : la cagnotte qui reste après les petits lots.
                    origine: &p.report_tx.to_string(),
                    superviseur: None,
                    cible: Some(&numeros),
                    defenseur: None,
                    // Un tirage fait tard paraît quand même dans les nouvelles du jour.
                    dans_s: annonce.clamp(-82_800, 0) as f64,
                },
            )
            .await?;
        }
    }
    Ok(())
}

/// Verse au colon ce que ses tickets ont gagné depuis la dernière fois, avec le haut fait du premier rang.
pub(crate) async fn payer(
    c: &mut sqlx::PgConnection,
    id: Uuid,
    etat: &mut EtatBase,
    instant: i64,
) -> Resultat<()> {
    let gains: Vec<(i16, i64)> = sqlx::query_as(
        "update loterie_gains set paye = true where base_id = $1 and not paye returning rang, tx",
    )
    .bind(id)
    .fetch_all(&mut *c)
    .await?;
    let d = etat.donnees();
    for (rang, tx) in gains {
        etat.tx += tx;
        moteur::transactions::relever(etat, instant, "loterie", None);
        moteur::journal::noter(
            etat,
            instant,
            moteur::journal::Evenement::LoterieGagnee {
                rang: rang as u8,
                tx,
            },
        );
        if rang == 0 {
            moteur::capitale::accorder(d, etat, &d.tiki.predamillion.haut_fait, instant);
        }
    }
    Ok(())
}

/// `GET /api/loterie`.
pub async fn voir(State(etat): State<Etat>, connecte: Connecte) -> Resultat<Json<Loterie>> {
    let mut transaction = etat.base.begin().await?;
    let moi: Option<Uuid> = sqlx::query_scalar("select id from bases where compte_id = $1")
        .bind(connecte.compte_id)
        .fetch_optional(&mut *transaction)
        .await?;
    let id = moi.ok_or(ErreurApi::Introuvable)?;
    let planete = COMMUNE;
    tirer_dues(&mut transaction).await?;
    let r = regles();
    let semaine = loterie::semaine(r, reel_s());
    let report: i64 = sqlx::query_scalar(
        "select coalesce((select report_tx from loterie_tirages where planete = $1 and semaine = $2), 0)",
    )
    .bind(planete)
    .bind(semaine - 1)
    .fetch_one(&mut *transaction)
    .await?;
    let tickets_semaine: i64 = sqlx::query_scalar(
        "select count(*) from loterie_tickets where planete = $1 and semaine = $2",
    )
    .bind(planete)
    .bind(semaine)
    .fetch_one(&mut *transaction)
    .await?;
    type LigneTicket = (i64, Vec<i16>, Option<i16>, Option<i64>);
    let miens: Vec<LigneTicket> = sqlx::query_as(
        "select t.semaine, t.numeros, g.rang, g.tx from loterie_tickets t \
         left join loterie_gains g on g.ticket = t.id \
         where t.base_id = $1 and t.semaine >= $2 order by t.semaine desc, t.id",
    )
    .bind(id)
    .bind(semaine - 4)
    .fetch_all(&mut *transaction)
    .await?;
    type LigneTirage = (i64, Vec<i16>, i64, Vec<i32>, Vec<i64>, i64, Vec<String>);
    let dernier: Option<LigneTirage> = sqlx::query_as(
        "select semaine, numeros, cagnotte_tx, gagnants, gain_par_rang, report_tx, premiers from loterie_tirages \
         where planete = $1 order by semaine desc limit 1",
    )
    .bind(planete)
    .fetch_optional(&mut *transaction)
    .await?;
    transaction.commit().await?;
    Ok(Json(Loterie {
        semaine,
        tirage_le: loterie::tirage_de(r, semaine),
        cagnotte_tx: report + loterie::part_cagnotte(r) * tickets_semaine,
        tickets_semaine,
        mes_tickets: miens
            .into_iter()
            .map(|(s, numeros, rang, gain)| TicketVu {
                semaine: s,
                numeros: numeros.into_iter().map(|n| n as u8).collect(),
                rang: rang.map(|r| r as u8),
                gain_tx: gain,
            })
            .collect(),
        dernier: dernier.map(
            |(semaine, numeros, cagnotte_tx, gagnants, gain_par_rang, report_tx, premiers)| {
                TirageVu {
                    semaine,
                    numeros: numeros.into_iter().map(|n| n as u8).collect(),
                    cagnotte_tx,
                    gagnants: gagnants.into_iter().map(|n| n.max(0) as u32).collect(),
                    gain_par_rang,
                    report_tx,
                    premiers,
                }
            },
        ),
    }))
}

/// `POST /api/loterie/ticket` : jouer un ticket (au Tiki Bar, pendant ses heures d'ouverture).
pub async fn jouer(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeTicket>,
) -> Resultat<Json<ReponseBase>> {
    let cle = format!("loterie:{}", connecte.compte_id);
    if !etat.limites.autoriser(&cle, 20, Duration::from_secs(60)) {
        return Err(ErreurApi::TropDeDemandes);
    }
    let mut transaction = etat.base.begin().await?;
    let mut moi = ma_base(&mut transaction, connecte.compte_id).await?;
    let d = moi.etat.donnees();
    if !etat.config.tiki_toujours_ouvert && !moteur::tiki::ouvert(d, reel_s()) {
        return Err(regle(Refus::TikiFerme));
    }
    if moi.etat.tutoriel < moteur::etat::TUTO_LIBRE {
        return Err(regle(Refus::DemandeInvalide));
    }
    tirer_dues(&mut transaction).await?;
    let r = regles();
    let numeros = loterie::valider(r, &demande.numeros).map_err(regle)?;
    let semaine = loterie::semaine(r, reel_s());
    let deja: i64 = sqlx::query_scalar(
        "select count(*) from loterie_tickets where base_id = $1 and semaine = $2",
    )
    .bind(moi.id)
    .bind(semaine)
    .fetch_one(&mut *transaction)
    .await?;
    if deja >= i64::from(r.tickets_semaine) {
        return Err(regle(Refus::TicketsEpuises));
    }
    if moi.etat.tx < r.prix_tx {
        return Err(regle(Refus::TxInsuffisants));
    }
    moi.etat.tx -= r.prix_tx;
    moteur::transactions::relever(&mut moi.etat, moi.instant, "loterie", None);
    sqlx::query(
        "insert into loterie_tickets (planete, semaine, base_id, numeros) values ($1, $2, $3, $4)",
    )
    .bind(COMMUNE)
    .bind(semaine)
    .bind(moi.id)
    .bind(numeros.iter().map(|&n| i16::from(n)).collect::<Vec<_>>())
    .execute(&mut *transaction)
    .await?;
    // Ce qui ne va pas à la cagnotte va au Trésor public.
    mouvement_tresor(
        &mut transaction,
        &moi.planete,
        r.prix_tx - loterie::part_cagnotte(r),
    )
    .await?;
    // D1748.
    moi.badge("un_de_ces_jours");
    enregistrer(&mut transaction, moi.id, &moi.etat).await?;
    transaction.commit().await?;
    Ok(moi.reponse(&etat, &connecte))
}
