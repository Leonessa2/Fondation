//! D1651 : les modèles en 3D du mécha et du sous-sol. Ils viennent des packs achetés par Preda : leur licence interdit de les
//! poser dans un dépôt public. Ils sont donc rangés sur le serveur, à côté des cartes (`MODELES_DOSSIER`, sinon le dossier
//! `modeles` de `CARTES_DOSSIER`), et ne partent que vers un colon connecté. Sans eux, le chantier d'étage continue et se
//! finit seul : seule la descente est fermée.

use axum::extract::{Path, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};

use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Les seuls fichiers servis, et leur type. Écrits par `outils/modeles-excavation.mjs`.
const FICHIERS: [(&str, &str); 2] = [
    ("excavation.json", "application/json"),
    ("excavation.bin", "application/octet-stream"),
];

/// Le type d'un fichier permis ; rien pour tout autre nom.
fn permis(nom: &str) -> Option<&'static str> {
    FICHIERS.iter().find(|(f, _)| *f == nom).map(|(_, t)| *t)
}

/// `GET /modeles/{nom}` — un fichier de modèles.
pub async fn fichier(
    State(etat): State<Etat>,
    _connecte: Connecte,
    Path(nom): Path<String>,
) -> Resultat<Response> {
    let genre = permis(&nom).ok_or(ErreurApi::Introuvable)?;
    let dossier = etat
        .config
        .modeles_dossier
        .as_ref()
        .ok_or(ErreurApi::Introuvable)?;
    let octets = tokio::fs::read(dossier.join(&nom))
        .await
        .map_err(|_| ErreurApi::Introuvable)?;
    Ok((StatusCode::OK, [(header::CONTENT_TYPE, genre)], octets).into_response())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deux_fichiers_et_rien_d_autre() {
        assert!(permis("excavation.json").is_some());
        assert!(permis("excavation.bin").is_some());
        for nom in ["", "..", "../FINI", "excavation.json.br", "synty.fbx"] {
            assert!(permis(nom).is_none(), "{nom}");
        }
    }
}
