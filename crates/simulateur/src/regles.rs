//! Changer un chiffre des données pour une simulation, sans toucher aux fichiers : `--regle capitale.inspection.taux_raffine=0.7`.
//! Le premier mot est le fichier de `donnees/` (sans `.toml`), la suite le chemin dans ce fichier ; un nombre entre
//! crochets désigne un élément d'une liste (`batiments.batiment[0].base_tx=300`).

use moteur::donnees::Donnees;
use serde_json::Value;

/// Applique une règle `chemin=valeur` à une copie des données.
pub fn appliquer(d: &mut Donnees, regle: &str) -> Result<(), String> {
    let (chemin, valeur) = regle
        .split_once('=')
        .ok_or_else(|| format!("« {regle} » : il manque « = »"))?;
    let valeur: Value = serde_json::from_str(valeur.trim())
        .unwrap_or_else(|_| Value::String(valeur.trim().to_string()));
    let (fichier, reste) = chemin
        .trim()
        .split_once('.')
        .ok_or_else(|| format!("« {chemin} » : fichier.chemin"))?;
    macro_rules! changer {
        ($($nom:literal => $champ:ident),* $(,)?) => {
            match fichier {
                $($nom => {
                    let mut v = serde_json::to_value(&d.$champ).map_err(|e| e.to_string())?;
                    poser(&mut v, reste, valeur)?;
                    d.$champ = serde_json::from_value(v).map_err(|e| format!("{chemin} : {e}"))?;
                })*
                autre => return Err(format!("fichier de données inconnu : {autre}")),
            }
        };
    }
    changer! {
        "batiments" => batiments, "centrale" => centrale, "production" => production, "objets" => objets,
        "metropole" => metropole, "depart" => depart, "missions" => missions, "flottes" => flottes,
        "roches" => roches, "ligues" => ligues, "dangers" => dangers, "evenements" => evenements,
        "marche_noir" => marche_noir, "capitale" => capitale, "tiki" => tiki, "recyclage" => recyclage,
        "securite" => securite, "parlement" => parlement, "chantiers" => chantiers, "front" => front,
        "metiers" => metiers,
        "excavation" => excavation,
    }
    Ok(())
}

/// Pose `valeur` au bout de `chemin` (`a.b[2].c`) ; la case doit déjà exister.
fn poser(v: &mut Value, chemin: &str, valeur: Value) -> Result<(), String> {
    let mut ici = v;
    for morceau in chemin.split('.') {
        let (nom, rang) = match morceau.split_once('[') {
            Some((nom, r)) => (
                nom,
                Some(
                    r.trim_end_matches(']')
                        .parse::<usize>()
                        .map_err(|_| format!("rang invalide : {morceau}"))?,
                ),
            ),
            None => (morceau, None),
        };
        if !nom.is_empty() {
            ici = ici
                .get_mut(nom)
                .ok_or_else(|| format!("« {nom} » introuvable dans {chemin}"))?;
        }
        if let Some(r) = rang {
            ici = ici
                .get_mut(r)
                .ok_or_else(|| format!("rang {r} introuvable dans {chemin}"))?;
        }
    }
    *ici = valeur;
    Ok(())
}
