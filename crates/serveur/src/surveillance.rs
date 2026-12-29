//! D2055 : ce que l'équipe surveille : les comptes qui se connectent du même endroit, et ce qui passe d'un colon à un autre sans
//! contrepartie. Rien ne punit tout seul : la page de modération montre, un modérateur décide.
//!
//! L'adresse et le navigateur ne sont gardés que sous forme d'empreinte salée, trente jours au plus.

use moteur::donnees::Donnees;
use serde::Serialize;
use sha2::{Digest, Sha256};
use sqlx::PgConnection;
use ts_rs::TS;
use uuid::Uuid;

use crate::erreurs::Resultat;
use crate::etat::Etat;

/// PROVISOIRE : ce qu'un colon donne à un autre en trente jours, sans contrepartie, avant qu'on le montre (TX).
pub const DON_SUSPECT_TX: f64 = 100_000.0;
/// PROVISOIRE : les raids d'un colon sur le même autre, en trente jours, avant qu'on les montre.
pub const RAIDS_SUSPECTS: i64 = 6;
/// Au-delà, une adresse est un lieu public (école, opérateur mobile) : elle ne lie plus personne.
const COMPTES_PAR_ADRESSE: i64 = 12;

/// Deux comptes à regarder.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct PaireSuspecte {
    pub a: String,
    pub b: String,
    /// Vus à la même adresse ; au même navigateur en plus.
    pub adresse: bool,
    pub appareil: bool,
    /// Ce que `a` a donné à `b` sans contrepartie en trente jours, et l'inverse (TX).
    #[ts(type = "number")]
    pub donne_tx: i64,
    #[ts(type = "number")]
    pub recu_tx: i64,
    /// Les échanges entre eux, et les raids parmi eux.
    #[ts(type = "number")]
    pub echanges: i64,
    #[ts(type = "number")]
    pub raids: i64,
    /// Les cinq derniers.
    pub derniers: Vec<EchangeVu>,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct EchangeVu {
    #[ts(type = "number")]
    pub instant: i64,
    pub de: String,
    pub canal: String,
    pub objet: String,
    pub quantite: f64,
    #[ts(type = "number")]
    pub valeur_tx: i64,
    #[ts(type = "number")]
    pub contre_tx: i64,
}

/// L'adresse telle qu'on la compare : en IPv6, un foyer a tout un /64.
fn foyer(ip: &str) -> String {
    match ip.parse::<std::net::Ipv6Addr>() {
        Ok(v6) => {
            let s = v6.segments();
            format!("{:x}:{:x}:{:x}:{:x}", s[0], s[1], s[2], s[3])
        }
        Err(_) => ip.to_string(),
    }
}

fn empreinte(sel: &str, texte: &str) -> Vec<u8> {
    Sha256::digest(format!("{sel}\n{texte}").as_bytes()).to_vec()
}

/// Le compte s'ouvre à cette adresse, avec ce navigateur. Une panne ici n'empêche jamais de jouer.
pub async fn tracer(etat: &Etat, compte_id: Uuid, ip: &str, navigateur: &str) {
    if ip == "inconnue" {
        return;
    }
    if let Err(erreur) = noter_trace(etat, compte_id, ip, navigateur).await {
        tracing::error!("trace de connexion : {erreur}");
    }
}

async fn noter_trace(
    etat: &Etat,
    compte_id: Uuid,
    ip: &str,
    navigateur: &str,
) -> Result<(), sqlx::Error> {
    let sel: Option<String> = sqlx::query_scalar("select sel from sel_traces")
        .fetch_optional(&etat.base)
        .await?;
    let sel = match sel {
        Some(sel) => sel,
        None => {
            sqlx::query(
                "insert into sel_traces (sel) values (gen_random_uuid()::text || gen_random_uuid()::text) \
                 on conflict do nothing",
            )
            .execute(&etat.base)
            .await?;
            sqlx::query_scalar("select sel from sel_traces")
                .fetch_one(&etat.base)
                .await?
        }
    };
    let ip = foyer(ip);
    sqlx::query(
        "insert into traces_connexion (compte_id, adresse, appareil) values ($1, $2, $3) \
         on conflict (compte_id, adresse, appareil) do update set vue_le = now() \
         where traces_connexion.vue_le < now() - interval '1 hour'",
    )
    .bind(compte_id)
    .bind(empreinte(&sel, &ip))
    .bind(empreinte(&sel, &format!("{ip}\n{navigateur}")))
    .execute(&etat.base)
    .await?;
    Ok(())
}

/// Ce qui passe d'une base à une autre, dans la transaction de l'échange.
pub struct Passage<'a> {
    pub de: Uuid,
    pub vers: Uuid,
    pub canal: &'static str,
    pub objet: &'a str,
    pub quantite: f64,
    pub valeur_tx: f64,
    pub contre_tx: f64,
}

pub async fn noter(c: &mut PgConnection, p: Passage<'_>) -> Resultat<()> {
    sqlx::query(
        "insert into echanges (de, vers, canal, objet, quantite, valeur_tx, contre_tx) \
         select a.compte_id, b.compte_id, $3, $4, $5, $6, $7 from bases a, bases b where a.id = $1 and b.id = $2",
    )
    .bind(p.de)
    .bind(p.vers)
    .bind(p.canal)
    .bind(p.objet)
    .bind(p.quantite)
    .bind(p.valeur_tx)
    .bind(p.contre_tx)
    .execute(&mut *c)
    .await?;
    Ok(())
}

/// Plusieurs objets d'un coup, sans contrepartie : un dépôt, le butin d'un raid.
pub async fn noter_objets<'a>(
    c: &mut PgConnection,
    d: &Donnees,
    (de, vers): (Uuid, Uuid),
    canal: &'static str,
    objets: impl Iterator<Item = (&'a String, &'a f64)>,
) -> Resultat<()> {
    for (objet, quantite) in objets.filter(|(_, q)| **q > 0.0) {
        let valeur_tx = moteur::comptoir::valeur(d, objet) * quantite;
        let p = Passage {
            de,
            vers,
            canal,
            objet,
            quantite: *quantite,
            valeur_tx,
            contre_tx: 0.0,
        };
        noter(&mut *c, p).await?;
    }
    Ok(())
}

/// Les paires à regarder, la plus parlante d'abord : comptes liés qui s'enrichissent, puis comptes liés, puis gros dons. Un don
/// ne compte que pour ce qui dépasse sa contrepartie ; un raid ne compte comme don qu'entre comptes liés.
pub async fn paires(c: &mut PgConnection) -> Resultat<Vec<PaireSuspecte>> {
    type Ligne = (Uuid, Uuid, String, String, bool, bool, f64, f64, i64, i64);
    let lignes: Vec<Ligne> = sqlx::query_as(
        "with lieux as ( \
             select adresse from traces_connexion group by adresse having count(distinct compte_id) between 2 and $3 \
         ), liens as ( \
             select x.compte_id a, y.compte_id b, bool_or(x.appareil = y.appareil) appareil \
             from traces_connexion x join lieux using (adresse) \
             join traces_connexion y on y.adresse = x.adresse and y.compte_id > x.compte_id \
             group by 1, 2 \
         ), passes as ( \
             select least(de, vers) a, greatest(de, vers) b, \
                 coalesce(sum(greatest(valeur_tx - contre_tx, 0)) filter (where de < vers and canal <> 'raid'), 0) ab, \
                 coalesce(sum(greatest(valeur_tx - contre_tx, 0)) filter (where de > vers and canal <> 'raid'), 0) ba, \
                 coalesce(sum(greatest(contre_tx - valeur_tx, 0)) filter (where de < vers), 0) trop_ba, \
                 coalesce(sum(greatest(contre_tx - valeur_tx, 0)) filter (where de > vers), 0) trop_ab, \
                 coalesce(sum(valeur_tx) filter (where de < vers and canal = 'raid'), 0) raid_ab, \
                 coalesce(sum(valeur_tx) filter (where de > vers and canal = 'raid'), 0) raid_ba, \
                 count(*) n, count(distinct fait_le) filter (where canal = 'raid') raids \
             from echanges where de <> vers and fait_le > now() - interval '30 days' group by 1, 2 \
         ), tout as ( \
             select coalesce(l.a, p.a) a, coalesce(l.b, p.b) b, l.a is not null adresse, coalesce(l.appareil, false) appareil, \
                 coalesce(p.ab + p.trop_ab, 0) + case when l.a is null then 0 else coalesce(p.raid_ab, 0) end ab, \
                 coalesce(p.ba + p.trop_ba, 0) + case when l.a is null then 0 else coalesce(p.raid_ba, 0) end ba, \
                 coalesce(p.n, 0) n, coalesce(p.raids, 0) raids \
             from liens l full join passes p on p.a = l.a and p.b = l.b \
         ) \
         select t.a, t.b, ca.pseudo, cb.pseudo, t.adresse, t.appareil, t.ab, t.ba, t.n, t.raids \
         from tout t join comptes ca on ca.id = t.a join comptes cb on cb.id = t.b \
         where (t.adresse or abs(t.ab - t.ba) >= $1 or t.raids >= $2) \
           and not exists (select 1 from paires_vues v where v.a = t.a and v.b = t.b and v.vue_le > now() - interval '30 days') \
         order by (t.adresse and t.n > 0) desc, t.appareil desc, t.adresse desc, greatest(t.ab, t.ba) desc, t.raids desc \
         limit 50",
    )
    .bind(DON_SUSPECT_TX)
    .bind(RAIDS_SUSPECTS)
    .bind(COMPTES_PAR_ADRESSE)
    .fetch_all(&mut *c)
    .await?;
    let mut liste = Vec::with_capacity(lignes.len());
    for (a, b, nom_a, nom_b, adresse, appareil, ab, ba, echanges, raids) in lignes {
        type Vu = (i64, Uuid, String, String, f64, f64, f64);
        let derniers: Vec<Vu> = sqlx::query_as(
            "select extract(epoch from fait_le)::bigint, de, canal, objet, quantite, valeur_tx, contre_tx from echanges \
             where (de = $1 and vers = $2) or (de = $2 and vers = $1) order by id desc limit 5",
        )
        .bind(a)
        .bind(b)
        .fetch_all(&mut *c)
        .await?;
        let derniers = derniers
            .into_iter()
            .map(|(instant, de, canal, objet, quantite, v, k)| EchangeVu {
                instant,
                de: if de == a {
                    nom_a.clone()
                } else {
                    nom_b.clone()
                },
                canal,
                objet,
                quantite,
                valeur_tx: v.round() as i64,
                contre_tx: k.round() as i64,
            })
            .collect();
        liste.push(PaireSuspecte {
            a: nom_a,
            b: nom_b,
            adresse,
            appareil,
            donne_tx: ab.round() as i64,
            recu_tx: ba.round() as i64,
            echanges,
            raids,
            derniers,
        });
    }
    Ok(liste)
}

/// Le ménage de chaque heure : rien ne se garde plus de trente jours.
pub async fn menage(base: &sqlx::PgPool) -> Result<(), sqlx::Error> {
    for requete in [
        "delete from traces_connexion where vue_le < now() - interval '30 days'",
        "delete from echanges where fait_le < now() - interval '30 days'",
        "delete from paires_vues where vue_le < now() - interval '30 days'",
        "delete from acces_depannage where expire_le < now()",
    ] {
        sqlx::query(requete).execute(base).await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::foyer;

    #[test]
    fn un_foyer_en_ipv6() {
        assert_eq!(foyer("203.0.113.7"), "203.0.113.7");
        assert_eq!(foyer("2001:db8:1:2:3::4"), foyer("2001:db8:1:2:ffff::9"));
        assert_ne!(foyer("2001:db8:1:2::1"), foyer("2001:db8:1:3::1"));
    }
}
