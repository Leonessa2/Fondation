//! D1128 (Preda, 16/12, Q-K110 : « l'heure de Paris, en hiver puis en été au changement d'heure ») : l'heure réelle
//! du jeu (Tiki Bar, badge Nocturne, tirage du PredaMillion) est celle de Paris, UTC + 1 en hiver et UTC + 2 en été,
//! du dernier dimanche de mars au dernier dimanche d'octobre (1 h UTC, la règle européenne).

const JOUR_S: i64 = 86_400;

/// Le jour (depuis le 1er janvier 1970) de la date (année, mois de 1 à 12, jour de 1 à 31) du calendrier grégorien.
fn jour_de(annee: i64, mois: i64, jour: i64) -> i64 {
    let a = if mois <= 2 { annee - 1 } else { annee };
    let ere = a.div_euclid(400);
    let ae = a - ere * 400;
    let m = (mois + 9) % 12;
    let ja = (153 * m + 2) / 5 + jour - 1;
    let je = ae * 365 + ae / 4 - ae / 100 + ja;
    ere * 146_097 + je - 719_468
}

/// L'année (grégorienne) du jour `j` depuis le 1er janvier 1970.
fn annee_de(j: i64) -> i64 {
    date_de(j).0
}

/// La date (année, mois de 1 à 12, jour de 1 à 31) du jour `j` depuis le 1er janvier 1970.
fn date_de(j: i64) -> (i64, i64, i64) {
    let z = j + 719_468;
    let ere = z.div_euclid(146_097);
    let je = z - ere * 146_097;
    let ae = (je - je / 1460 + je / 36_524 - je / 146_096) / 365;
    let ja = je - (365 * ae + ae / 4 - ae / 100);
    let m = (5 * ja + 2) / 153;
    let mois = if m < 10 { m + 3 } else { m - 9 };
    let jour = ja - (153 * m + 2) / 5 + 1;
    (ae + ere * 400 + i64::from(mois <= 2), mois, jour)
}

/// L'instant (secondes Unix) du dernier dimanche du mois, à 1 h UTC.
fn dernier_dimanche(annee: i64, mois: i64) -> i64 {
    let dernier = jour_de(annee, mois + 1, 1) - 1;
    // Le 1er janvier 1970 était un jeudi : (jour + 4) mod 7 vaut 0 le dimanche.
    let dimanche = dernier - (dernier + 4).rem_euclid(7);
    dimanche * JOUR_S + 3600
}

/// Le décalage de l'heure de Paris sur UTC à l'instant `t` (secondes Unix), en heures : 2 en été, 1 en hiver.
pub fn decalage_paris_h(t: i64) -> i64 {
    let annee = annee_de(t.div_euclid(JOUR_S));
    if (dernier_dimanche(annee, 3)..dernier_dimanche(annee, 10)).contains(&t) {
        2
    } else {
        1
    }
}

/// Le jour réel à Paris à l'instant `t` : il change à minuit.
pub fn jour(t: i64) -> i64 {
    (t + decalage_paris_h(t) * 3600).div_euclid(JOUR_S)
}

/// Le mois (de 1 à 12) et le jour du mois à Paris à l'instant `t` (D1740).
pub fn mois_et_jour(t: i64) -> (i64, i64) {
    let (_, mois, jour) = date_de(self::jour(t));
    (mois, jour)
}

/// D1748 : le jour de la semaine à Paris à l'instant `t`, de 0 (dimanche) à 6 (samedi) ; le 1er janvier 1970 était un jeudi.
pub fn jour_semaine(t: i64) -> i64 {
    (jour(t) + 4).rem_euclid(7)
}

/// D1748 : les minutes depuis minuit à Paris à l'instant `t`.
pub fn minute_paris(t: i64) -> i64 {
    (t + decalage_paris_h(t) * 3600).rem_euclid(JOUR_S) / 60
}

/// L'heure (de 0 à 23) à Paris à l'instant `t` (secondes Unix).
pub fn heure_paris(t: i64) -> i64 {
    (t + decalage_paris_h(t) * 3600).rem_euclid(JOUR_S) / 3600
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D1128 : l'heure change le dernier dimanche de mars et d'octobre, à 1 h UTC.
    #[test]
    fn l_heure_de_paris_change_au_printemps_et_a_l_automne() {
        // 29 mars 2026, 0 h 59 UTC : encore l'hiver ; 1 h UTC : l'été.
        let printemps = jour_de(2026, 3, 29) * JOUR_S + 3600;
        assert_eq!(decalage_paris_h(printemps - 1), 1);
        assert_eq!(decalage_paris_h(printemps), 2);
        // 25 octobre 2026, 1 h UTC : retour à l'hiver.
        let automne = jour_de(2026, 10, 25) * JOUR_S + 3600;
        assert_eq!(decalage_paris_h(automne - 1), 2);
        assert_eq!(decalage_paris_h(automne), 1);
        // 16 décembre 2026, 19 h UTC : 20 h à Paris ; 16 juillet, 18 h UTC : 20 h à Paris.
        assert_eq!(heure_paris(jour_de(2026, 12, 16) * JOUR_S + 19 * 3600), 20);
        assert_eq!(heure_paris(jour_de(2026, 7, 16) * JOUR_S + 18 * 3600), 20);
        assert_eq!(annee_de(jour_de(2028, 2, 29)), 2028);
        assert_eq!(jour_de(1970, 1, 1), 0);
        // D1748 : le 13 février 2026 est un vendredi, jusqu'à minuit à Paris (23 h UTC).
        let soir = jour_de(2026, 2, 13) * JOUR_S + 22 * 3600;
        assert_eq!((jour_semaine(soir), jour_semaine(soir + 3600)), (5, 6));
        assert_eq!(minute_paris(soir + 1_320), 23 * 60 + 22);
    }
}
