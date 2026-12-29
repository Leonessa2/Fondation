//! Sécurité commune à toutes les réponses : en-têtes, origine des demandes, adresse du visiteur.

use std::convert::Infallible;
use std::net::{IpAddr, SocketAddr};

use axum::extract::{ConnectInfo, FromRequestParts, Request, State};
use axum::http::header::{self, HeaderName, HeaderValue};
use axum::http::request::Parts;
use axum::http::Method;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::config::Environnement;
use crate::erreurs::ErreurApi;
use crate::etat::Etat;

/// Ce que le navigateur a le droit de charger : uniquement nos propres fichiers.
/// `wasm-unsafe-eval` autorise le moteur WebAssembly ; `unsafe-inline` ne concerne que les styles.
const CSP: &str = "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; \
                   img-src 'self' data:; font-src 'self'; connect-src 'self'; frame-ancestors 'none'; \
                   base-uri 'self'; form-action 'self'; object-src 'none'";

/// Le replay de combat (D603) et le montage des lignes de la Façonneuse (D1124) s'affichent dans un cadre du jeu : même règle, mais le cadre est permis
/// depuis notre propre site.
const CSP_CADRE: &str = "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline';                    img-src 'self' data:; font-src 'self'; connect-src 'self'; frame-ancestors 'self';                    base-uri 'self'; form-action 'self'; object-src 'none'";

/// D1904 : les fichiers du replay et de l'Excavation sont rangés, à la construction, dans un dossier nommé d'après leur contenu
/// (client/outils/ranger-replay.mjs) : `/combat/9317c98e36/…`. Ils ne changent jamais sous le même nom.
fn range_par_empreinte(chemin: &str) -> bool {
    ["/combat/", "/excavation/"]
        .iter()
        .find_map(|d| chemin.strip_prefix(d))
        .and_then(|reste| reste.split_once('/'))
        .is_some_and(|(dossier, _)| {
            dossier.len() == 10 && dossier.bytes().all(|b| b.is_ascii_hexdigit())
        })
}

/// Ajoute les en-têtes de sécurité et de cache à chaque réponse.
pub async fn en_tetes(State(etat): State<Etat>, requete: Request, suite: Next) -> Response {
    let chemin = requete.uri().path().to_owned();
    let mut reponse = suite.run(requete).await;

    let est_html = reponse
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.starts_with("text/html"));
    let cache = if chemin.starts_with("/api/") {
        "no-store"
    } else if chemin.starts_with("/cartes/") && chemin != "/cartes/manifeste.json" {
        // D1118 : une tuile de carte change rarement (une reprise des Cartes) : une heure de cache.
        "public, max-age=3600"
    } else if (chemin.starts_with("/assets/") || range_par_empreinte(&chemin)) && !est_html {
        // Les fichiers de /assets/ portent une empreinte dans leur nom : cache long sans risque. D1904 : ceux du replay et de
        // l'Excavation aussi, dans celui de leur dossier.
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };

    let en_tetes = reponse.headers_mut();
    let mut poser = |nom: HeaderName, valeur: &'static str| {
        en_tetes.insert(nom, HeaderValue::from_static(valeur));
    };
    poser(header::CACHE_CONTROL, cache);
    // D1124 : le montage d'une ligne de la Façonneuse s'ouvre lui aussi dans un cadre du jeu. D1651 : la descente aussi.
    let cadre = ["/combat/", "/faconneuse/", "/excavation/"]
        .iter()
        .any(|debut| chemin.starts_with(debut));
    // D1152 : les cartes hébergées ailleurs (`CARTES_ADRESSE`) : le navigateur peut y prendre images et manifeste.
    let csp = if cadre { CSP_CADRE } else { CSP };
    let csp = match etat.config.cartes_adresse.as_deref() {
        Some(adresse) if !cadre => {
            let origine = crate::config::origine(adresse);
            HeaderValue::from_str(
                &csp.replace(
                    "img-src 'self' data:",
                    &format!("img-src 'self' data: {origine}"),
                )
                .replace(
                    "connect-src 'self'",
                    &format!("connect-src 'self' {origine}"),
                ),
            )
            .unwrap_or(HeaderValue::from_static(csp))
        }
        _ => HeaderValue::from_static(csp),
    };
    poser(header::X_CONTENT_TYPE_OPTIONS, "nosniff");
    poser(
        header::X_FRAME_OPTIONS,
        if cadre { "SAMEORIGIN" } else { "DENY" },
    );
    // Les liens reçus par mail contiennent un jeton : ne jamais le laisser fuir vers un autre site.
    poser(header::REFERRER_POLICY, "no-referrer");
    poser(
        HeaderName::from_static("permissions-policy"),
        "camera=(), microphone=(), geolocation=()",
    );
    // D2040 : un onglet resté ouvert y voit qu'une version neuve est en ligne.
    if chemin.starts_with("/api/") {
        poser(
            HeaderName::from_static("x-fondation-version"),
            crate::config::VERSION,
        );
    }
    if etat.config.securise() {
        poser(header::STRICT_TRANSPORT_SECURITY, "max-age=31536000");
    }
    if etat.config.environnement != Environnement::Prod || chemin.starts_with("/api/") {
        // L'adresse de test ne doit pas apparaître dans les moteurs de recherche.
        poser(HeaderName::from_static("x-robots-tag"), "noindex, nofollow");
    }
    en_tetes.insert(header::CONTENT_SECURITY_POLICY, csp);
    reponse
}

/// Refuse les demandes d'écriture venues d'un autre site (protection CSRF, en plus du cookie SameSite).
pub async fn verifier_origine(State(etat): State<Etat>, requete: Request, suite: Next) -> Response {
    let ecriture = !matches!(
        *requete.method(),
        Method::GET | Method::HEAD | Method::OPTIONS
    );
    if ecriture {
        if let Some(origine) = requete.headers().get(header::ORIGIN) {
            if origine.as_bytes() != etat.config.url_publique.as_bytes() {
                return ErreurApi::Refuse("origine_refusee").into_response();
            }
        }
    }
    suite.run(requete).await
}

/// Les adresses de Cloudflare (https://www.cloudflare.com/ips/) : début et longueur du préfixe.
const CLOUDFLARE_V4: [([u8; 4], u32); 15] = [
    ([173, 245, 48, 0], 20),
    ([103, 21, 244, 0], 22),
    ([103, 22, 200, 0], 22),
    ([103, 31, 4, 0], 22),
    ([141, 101, 64, 0], 18),
    ([108, 162, 192, 0], 18),
    ([190, 93, 240, 0], 20),
    ([188, 114, 96, 0], 20),
    ([197, 234, 240, 0], 22),
    ([198, 41, 128, 0], 17),
    ([162, 158, 0, 0], 15),
    ([104, 16, 0, 0], 13),
    ([104, 24, 0, 0], 14),
    ([172, 64, 0, 0], 13),
    ([131, 0, 72, 0], 22),
];
const CLOUDFLARE_V6: [([u16; 2], u32); 7] = [
    ([0x2400, 0xcb00], 32),
    ([0x2606, 0x4700], 32),
    ([0x2803, 0xf800], 32),
    ([0x2405, 0xb500], 32),
    ([0x2405, 0x8100], 32),
    ([0x2a06, 0x98c0], 29),
    ([0x2c0f, 0xf248], 32),
];

/// Un relais à nous : le réseau interne (le proxy de Coolify) ou Cloudflare.
fn relais(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let n = u32::from(v4);
            v4.is_private()
                || v4.is_loopback()
                || v4.is_link_local()
                || CLOUDFLARE_V4
                    .iter()
                    .any(|(d, l)| (n ^ u32::from_be_bytes(*d)) >> (32 - l) == 0)
        }
        IpAddr::V6(v6) => {
            let s = v6.segments();
            let n = (u32::from(s[0]) << 16) | u32::from(s[1]);
            v6.is_loopback()
                || s[0] & 0xfe00 == 0xfc00
                || s[0] & 0xffc0 == 0xfe80
                || CLOUDFLARE_V6.iter().any(|(d, l)| {
                    (n ^ ((u32::from(d[0]) << 16) | u32::from(d[1]))) >> (32 - l) == 0
                })
        }
    }
}

/// L'adresse du visiteur. Un en-tête s'invente : on ne croit que ce qu'un relais à nous a écrit. `pair` est celui qui nous
/// parle ; chaque relais ajoute à la fin de `suivi` (`X-Forwarded-For`) l'adresse de celui qui lui a parlé.
fn visiteur(pair: Option<IpAddr>, suivi: &str, cloudflare: Option<&str>) -> Option<IpAddr> {
    let lire = |v: &str| v.trim().parse::<IpAddr>().ok().map(|ip| ip.to_canonical());
    let pair = pair.map(|ip| ip.to_canonical());
    if let Some(ip) = pair.filter(|ip| !relais(*ip)) {
        return Some(ip);
    }
    let mut dernier = pair;
    for maillon in suivi.rsplit(',').map(lire) {
        let Some(ip) = maillon else { break };
        dernier = Some(ip);
        if !relais(ip) {
            return dernier;
        }
    }
    // Que des relais : Cloudflare dit qui est derrière.
    cloudflare.and_then(lire).or(dernier)
}

/// L'adresse IP du visiteur, pour les limites d'abus.
///
/// Le serveur est derrière Cloudflare puis le proxy de Coolify : la vraie adresse est dans `CF-Connecting-IP`, si la
/// demande vient bien de Cloudflare ; sinon, c'est celle qui a parlé au proxy.
pub struct IpClient(pub String);

impl<S: Send + Sync> FromRequestParts<S> for IpClient {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _etat: &S) -> Result<Self, Self::Rejection> {
        let suivi = parts
            .headers
            .get_all("x-forwarded-for")
            .iter()
            .filter_map(|v| v.to_str().ok())
            .collect::<Vec<_>>()
            .join(",");
        let cloudflare = parts
            .headers
            .get("cf-connecting-ip")
            .and_then(|v| v.to_str().ok());
        let pair = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|info| info.0.ip());
        let ip = visiteur(pair, &suivi, cloudflare)
            .map_or_else(|| "inconnue".to_string(), |ip| ip.to_string());
        Ok(IpClient(ip))
    }
}

#[cfg(test)]
mod tests {
    use super::{range_par_empreinte, visiteur};

    /// Un en-tête inventé ne change pas l'adresse comptée.
    #[test]
    fn un_visiteur_ne_choisit_pas_son_adresse() {
        let ip = |s: &str| s.parse().ok();
        let vu = |pair: &str, suivi: &str, cf: Option<&str>| {
            visiteur(ip(pair), suivi, cf).map(|v: std::net::IpAddr| v.to_string())
        };
        let traefik = "10.0.1.5";
        // Le chemin normal : Cloudflare, puis le proxy.
        assert_eq!(
            vu(traefik, "162.158.9.9", Some("203.0.113.7")).unwrap(),
            "203.0.113.7"
        );
        assert_eq!(
            vu(traefik, "203.0.113.7, 162.158.9.9", Some("203.0.113.7")).unwrap(),
            "203.0.113.7"
        );
        assert_eq!(
            vu(traefik, "2606:4700::1", Some("2001:db8::7")).unwrap(),
            "2001:db8::7"
        );
        // Le serveur appelé en direct, en-têtes inventés.
        assert_eq!(
            vu(traefik, "198.51.100.4", Some("1.2.3.4")).unwrap(),
            "198.51.100.4"
        );
        assert_eq!(
            vu(traefik, "1.2.3.4, 198.51.100.4", None).unwrap(),
            "198.51.100.4"
        );
        assert_eq!(
            vu("198.51.100.4", "1.2.3.4", Some("1.2.3.4")).unwrap(),
            "198.51.100.4"
        );
        // En local, sans proxy.
        assert_eq!(vu("127.0.0.1", "", None).unwrap(), "127.0.0.1");
        assert_eq!(visiteur(None, "", None), None);
    }

    /// D1904 : seuls les fichiers rangés par empreinte se gardent un an ; les pages et les fichiers de travail, jamais.
    #[test]
    fn seuls_les_dossiers_a_empreinte_se_gardent() {
        assert!(range_par_empreinte("/combat/9317c98e36/cinema.js"));
        assert!(range_par_empreinte("/excavation/6806a19ef4/sons/pas.mp3"));
        for chemin in [
            "/combat/cinema.html",
            "/combat/cinema.js",
            "/combat/images/a.webp",
            "/combat/9317c98e36",
            "/faconneuse/9317c98e36/a.js",
            "/9317c98e36/a.js",
        ] {
            assert!(!range_par_empreinte(chemin), "{chemin}");
        }
    }
}
