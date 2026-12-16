//! PredaMillion, la loterie au Tiki Bar, commune à toutes les planètes (D1101, D1102 ; Jonathan, 14/12 : « avec des rangs », puis « je valide »
//! les règles proposées ; D1103 : 4 numéros sur 20, trois rangs) : un ticket de 5 numéros de 1 à 25, 50 TX, 5 tickets par semaine au plus ; tirage chaque
//! lundi ; la cagnotte reçoit 90 % des tickets (le reste va au Trésor public) ; quatre rangs (5, 4, 3, 2 bons numéros)
//! se partagent 60, 20, 12 et 8 % de la cagnotte ; la part d'un rang sans gagnant est reportée à la semaine suivante.
//! Le gagnant du premier rang reçoit aussi un haut fait. D1102 (Jonathan : « plutôt que TeideMillion faire le
//! PredaMillion, commun à toutes les planètes ») : une seule cagnotte et un seul tirage pour tout Preda.
//!
//! Le temps de la loterie est le temps **réel** (comme les heures du Tiki Bar, D741) : la même semaine pour tous les
//! colons, quelle que soit l'horloge de leur base. Le tirage est déterministe (semaine) : le
//! serveur le fait une fois et l'enregistre.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;

const SEMAINE_S: i64 = 7 * 86_400;

/// Les règles de PredaMillion. PROVISOIRE (Q-K193) : tous les chiffres.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesLoterie {
    #[ts(type = "number")]
    pub prix_tx: i64,
    /// Les numéros vont de 1 à `numeros_max`.
    pub numeros_max: u8,
    /// Le nombre de numéros d'un ticket (et du tirage).
    pub choix: usize,
    /// Au plus tant de tickets par colon et par semaine.
    pub tickets_semaine: u32,
    /// La part du prix d'un ticket qui va à la cagnotte (le reste au Trésor public), en %.
    pub cagnotte_pct: f64,
    /// La part de la cagnotte de chaque rang, en % : le premier pour `choix` bons numéros, puis un de moins…
    pub rangs_pct: Vec<f64>,
    /// D1120 : ce qu'un ticket gagne au plus, en TX : la cagnotte n'est jamais gagnée, seulement de petits lots.
    #[ts(type = "number")]
    pub gain_max_tx: i64,
    /// Le premier tirage (secondes Unix, un lundi à l'heure du tirage) ; la semaine `s` se tire à `origine + s × 7 j`.
    #[ts(type = "number")]
    pub origine: i64,
    /// Le haut fait du gagnant du premier rang.
    pub haut_fait: String,
}

/// La semaine en cours à l'instant réel `reel` (secondes Unix) : celle dont les tickets partent au prochain tirage.
/// La semaine `s` se tire à `tirage_de(s)`.
pub fn semaine(r: &ReglesLoterie, reel: i64) -> i64 {
    let s = (reel - r.origine).div_euclid(SEMAINE_S) + 1;
    // D1128 : l'heure d'été avance le tirage d'une heure (UTC).
    if reel >= tirage_de(r, s) {
        s + 1
    } else if reel < tirage_de(r, s - 1) {
        s - 1
    } else {
        s
    }
}

/// L'instant réel du tirage de la semaine `s` : `origine` est un lundi à 20 h à Paris en hiver ; D1128, en été le
/// tirage reste à 20 h à Paris, une heure plus tôt en temps universel.
pub fn tirage_de(r: &ReglesLoterie, s: i64) -> i64 {
    let hiver = r.origine + s * SEMAINE_S;
    hiver - (crate::heure::decalage_paris_h(hiver - 3600) - 1) * 3600
}

/// Un ticket valide : `choix` numéros différents de 1 à `numeros_max`, rangés dans l'ordre.
pub fn valider(r: &ReglesLoterie, numeros: &[u8]) -> Result<Vec<u8>, Refus> {
    let mut n = numeros.to_vec();
    n.sort_unstable();
    n.dedup();
    if n.len() != r.choix || n.iter().any(|&x| x == 0 || x > r.numeros_max) {
        return Err(Refus::DemandeInvalide);
    }
    Ok(n)
}

fn hasard(graine: u64) -> u64 {
    let mut x = graine.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

/// Les numéros tirés pour la planète et la semaine, rangés dans l'ordre (toujours les mêmes).
pub fn tirer(r: &ReglesLoterie, planete: &str, s: i64) -> Vec<u8> {
    let mut graine = (s as u64).wrapping_mul(0x0100_0000_01b3) ^ 0x7e1d_e111_1110_0000;
    for octet in planete.bytes() {
        graine = hasard(graine ^ u64::from(octet));
    }
    let mut urne: Vec<u8> = (1..=r.numeros_max).collect();
    let mut tires = Vec::with_capacity(r.choix);
    for k in 0..r.choix.min(urne.len()) {
        graine = hasard(graine.wrapping_add(k as u64));
        let i = (graine % urne.len() as u64) as usize;
        tires.push(urne.swap_remove(i));
    }
    tires.sort_unstable();
    tires
}

/// Le rang d'un ticket (0 : le premier), ou aucun.
pub fn rang(r: &ReglesLoterie, ticket: &[u8], tirage: &[u8]) -> Option<usize> {
    let bons = ticket.iter().filter(|n| tirage.contains(n)).count();
    let k = r.choix.checked_sub(bons)?;
    (k < r.rangs_pct.len()).then_some(k)
}

/// Ce que verse un tirage : le gain de chaque ticket (0 s'il ne gagne rien), le nombre de gagnants et le gain d'un
/// ticket gagnant de chaque rang, et ce qui est reporté à la semaine suivante.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Repartition {
    #[ts(type = "Array<number>")]
    pub gains: Vec<i64>,
    pub gagnants: Vec<u32>,
    #[ts(type = "Array<number>")]
    pub gain_par_rang: Vec<i64>,
    #[ts(type = "number")]
    pub report_tx: i64,
}

/// Partage la cagnotte entre les tickets : chaque rang reçoit sa part, à parts égales entre ses gagnants (arrondi au
/// TX inférieur) ; la part d'un rang sans gagnant, et ce que l'arrondi laisse, sont reportés.
pub fn repartir(
    r: &ReglesLoterie,
    cagnotte_tx: i64,
    tickets: &[Vec<u8>],
    tirage: &[u8],
) -> Repartition {
    let rangs: Vec<Option<usize>> = tickets.iter().map(|t| rang(r, t, tirage)).collect();
    let mut gagnants = vec![0u32; r.rangs_pct.len()];
    for k in rangs.iter().flatten() {
        gagnants[*k] += 1;
    }
    let gain_par_rang: Vec<i64> = r
        .rangs_pct
        .iter()
        .zip(&gagnants)
        .map(|(pct, &n)| {
            if n == 0 {
                0
            } else {
                ((cagnotte_tx as f64 * pct / 100.0 / f64::from(n)).floor() as i64)
                    .min(r.gain_max_tx)
            }
        })
        .collect();
    let gains: Vec<i64> = rangs
        .iter()
        .map(|k| k.map_or(0, |k| gain_par_rang[k]))
        .collect();
    let verse: i64 = gains.iter().sum();
    Repartition {
        gains,
        gagnants,
        gain_par_rang,
        report_tx: (cagnotte_tx - verse).max(0),
    }
}

/// Ce que la cagnotte reçoit d'un ticket (le reste va au Trésor public).
pub fn part_cagnotte(r: &ReglesLoterie) -> i64 {
    (r.prix_tx as f64 * r.cagnotte_pct / 100.0).round() as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn regles() -> ReglesLoterie {
        crate::donnees::donnees().tiki.predamillion.clone()
    }

    #[test]
    fn un_ticket_valide_a_quatre_numeros_differents() {
        let r = regles();
        assert_eq!(r.choix, 4);
        assert_eq!(valider(&r, &[4, 1, 3, 2]).unwrap(), vec![1, 2, 3, 4]);
        assert!(valider(&r, &[1, 1, 2, 3]).is_err());
        assert!(valider(&r, &[0, 1, 2, 3]).is_err());
        assert!(valider(&r, &[1, 2, 3, r.numeros_max + 1]).is_err());
        assert!(valider(&r, &[1, 2, 3]).is_err());
        assert!(valider(&r, &[1, 2, 3, 4, 5]).is_err());
    }

    #[test]
    fn le_tirage_est_toujours_le_meme_et_differe_d_une_planete_a_l_autre() {
        let r = regles();
        let t = tirer(&r, "teide", 3);
        assert_eq!(t, tirer(&r, "teide", 3));
        assert_eq!(t.len(), r.choix);
        assert!(valider(&r, &t).is_ok());
        assert_ne!(t, tirer(&r, "aliare", 3));
        assert_ne!(t, tirer(&r, "teide", 4));
        // La semaine change le lundi à l'heure du tirage.
        assert_eq!(semaine(&r, r.origine - 1), 0);
        assert_eq!(semaine(&r, r.origine), 1);
        assert_eq!(tirage_de(&r, 1), r.origine + SEMAINE_S);
        // D1128 : toute l'année, le tirage est le lundi à 20 h à Paris (une heure plus tôt en UTC l'été).
        for s in 0..60 {
            let t = tirage_de(&r, s);
            assert_eq!(crate::heure::heure_paris(t), 20, "semaine {s}");
            assert_eq!(semaine(&r, t - 1), s);
            assert_eq!(semaine(&r, t), s + 1);
        }
    }

    #[test]
    fn les_rangs_se_partagent_la_cagnotte_et_le_reste_est_reporte() {
        let r = regles();
        let tirage = vec![1, 2, 3, 4];
        let tickets = vec![
            vec![1, 2, 3, 4],     // rang 1
            vec![1, 2, 3, 9],     // rang 2
            vec![1, 2, 8, 9],     // rang 3
            vec![1, 2, 10, 11],   // rang 3
            vec![1, 6, 7, 8],     // rien
            vec![16, 17, 18, 19], // rien
        ];
        let p = repartir(&r, 10_000, &tickets, &tirage);
        assert_eq!(p.gagnants, vec![1, 1, 2]);
        assert_eq!(p.gains, vec![6_000, 2_500, 750, 750, 0, 0]);
        assert_eq!(p.report_tx, 0);
        // Sans gagnant au rang 2, sa part (25 %) est reportée.
        let sans = repartir(
            &r,
            10_000,
            &[tickets[0].clone(), tickets[2].clone()],
            &tirage,
        );
        assert_eq!(sans.gagnants, vec![1, 0, 1]);
        assert_eq!(sans.report_tx, 2_500);
        // D1120 : une grosse cagnotte n'est jamais gagnée : 10 000 TX au plus par ticket, le reste est reporté.
        let grosse = repartir(&r, 1_000_000, &tickets, &tirage);
        assert_eq!(grosse.gains, vec![10_000, 10_000, 10_000, 10_000, 0, 0]);
        assert_eq!(grosse.report_tx, 960_000);
        let personne = repartir(&r, 10_000, &[vec![6, 7, 8, 9]], &tirage);
        assert_eq!(personne.report_tx, 10_000);
        assert_eq!(part_cagnotte(&r), 45);
    }
}
