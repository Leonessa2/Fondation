//! Sécurité commune à toutes les réponses : en-têtes, origine des demandes, adresse du visiteur.

use std::convert::Infallible;
use std::net::SocketAddr;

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
    } else if chemin == "/modeles/excavation.bin" {
        // D1651 : son adresse porte sa version ; gardé par le navigateur du colon, jamais par un relais.
        "private, max-age=31536000, immutable"
    } else if chemin.starts_with("/assets/") && !est_html {
        // Les fichiers de /assets/ portent une empreinte dans leur nom : cache long sans risque.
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

/// L'adresse IP du visiteur, pour les limites d'abus.
///
/// Le serveur est derrière Cloudflare puis le proxy de Coolify : la vraie adresse est dans
/// `CF-Connecting-IP`, sinon dans le premier élément de `X-Forwarded-For`.
pub struct IpClient(pub String);

impl<S: Send + Sync> FromRequestParts<S> for IpClient {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _etat: &S) -> Result<Self, Self::Rejection> {
        let en_tete = |nom: &str| {
            parts
                .headers
                .get(nom)
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.split(',').next())
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty() && v.len() <= 45)
        };
        let ip = en_tete("cf-connecting-ip")
            .or_else(|| en_tete("x-forwarded-for"))
            .or_else(|| {
                parts
                    .extensions
                    .get::<ConnectInfo<SocketAddr>>()
                    .map(|info| info.0.ip().to_string())
            })
            .unwrap_or_else(|| "inconnue".to_string());
        Ok(IpClient(ip))
    }
}
