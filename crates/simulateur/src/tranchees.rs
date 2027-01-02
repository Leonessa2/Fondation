//! D2061 : le joueur automatique défend sa colonie comme un joueur ordinaire : deux ROBX au chantier, quelques tuiles d'avance
//! qui prolongent ses tranchées, et les pièges de son Entrepôt au plus près de la base.

use moteur::actions::{Action, OrdreTranchees};
use moteur::donnees::Donnees;
use moteur::etat::EtatBase;
use moteur::recherches::FicheRecherche;
use moteur::tranchees::regles;
use moteur::tranchees::terrain::{anneau, piece_de, tournee, NB};
use moteur::tranchees::terriers;
use moteur::types::IdBatiment;

use crate::joueur::Tentatives;

/// Les ROBX qu'il envoie dehors, et les tuiles qu'il prévoit d'avance.
const DEHORS: usize = 2;
const AVANCE: usize = 4;
/// Ce qu'il garde en caisse avant d'acheter un ROBX, ou un piège ; et les pièges qu'il achète, à tour de rôle.
const AISE_ROBX: i64 = 700;
const AISE_PIEGES: i64 = 1_500;
const ACHATS: [&str; 4] = [
    "piege_pics_1",
    "piege_feu_1",
    "piege_goudron_1",
    "piege_belier_1",
];
/// Les poses qu'il compare avant d'en choisir une.
const CHOIX: usize = 40;
/// D2080 : il accepte jusqu'à tant d'entrées pour garder ses tuiles là où ses lignes lui laissent poser des pièges.
const ENTREES: usize = 2;
/// Il ne creuse pas plus loin.
const LOIN: i32 = 16;
/// Au-delà de tant de % de dégâts, il répare avant de réveiller un terrier.
const PROPRE: f64 = 10.0;

/// D2091 : les étages qu'il peut rechercher dans ses mines libérées, du moins cher au plus cher.
pub(crate) fn etages<'a>(d: &'a Donnees, etat: &EtatBase) -> Vec<&'a FicheRecherche> {
    use moteur::recherches;
    let lignes = terriers::lignes(d, etat);
    let mut v: Vec<&FicheRecherche> = d
        .production
        .recherche
        .iter()
        .filter(|r| {
            r.id.starts_with("sous_sol")
                && recherches::ligne_de(&r.id) < lignes.max(1)
                && !etat.recherches.contains(&r.id)
                && recherches::faite(etat, r.avant.as_deref())
        })
        .collect();
    v.sort_by_key(|r| r.prix_tx);
    v
}

/// D2089 : il réveille le terrier de sa prochaine ligne dès que le niveau de l'Excavation l'ouvre, une vague par passage. Une
/// vague passée l'arrête jusqu'au lendemain, et il ne tente rien avec une base abîmée.
pub(crate) fn nettoyer(j: &mut Tentatives, etat: &mut EtatBase, t: i64) {
    let d = j.d;
    let vides = terriers::videes(d, &etat.tranchees);
    let niveau = etat.niveau(IdBatiment::Foreuse);
    if vides >= etat.tranchees.mines.len()
        || vides >= d.production.foreuse.lignes(niveau)
        || etat.degats_pct > PROPRE
    {
        return;
    }
    let passee = etat.tranchees.sortie.as_ref().is_some_and(|s| !s.tenue);
    if passee && t.rem_euclid(86_400) >= 3_600 {
        return;
    }
    let reveiller = Action::Tranchees {
        ordre: OrdreTranchees::Reveiller,
    };
    if j.essai(etat, &reveiller, t, true) && std::env::var_os("SIM_TERRIERS").is_some() {
        if let Some(s) = &etat.tranchees.sortie {
            eprintln!(
                "terrier {} vague {} au jour {:.1} (Excavation {niveau}) : {} {:.1} points",
                s.ligne + 1,
                s.vague + 1,
                t as f64 / 86_400.0,
                if s.tenue { "tenue" } else { "passée" },
                s.degats_pct
            );
        }
    }
}

pub(crate) fn amenager(j: &mut Tentatives, etat: &mut EtatBase, t: i64) {
    if !etat.tranchees.ouvertes {
        return;
    }
    let (reserve, d) = (j.reserve, j.d);
    let j = std::cell::RefCell::new(j);
    let ordre = |etat: &mut EtatBase, ordre| {
        j.borrow_mut()
            .essai(etat, &Action::Tranchees { ordre }, t, false)
    };
    let achat = |etat: &mut EtatBase, objet: &str| {
        let achat = Action::Acheter {
            objet: objet.into(),
            quantite: 1.0,
            ville: None,
        };
        j.borrow_mut().essai(etat, &achat, t, false)
    };
    // Son premier ROBX creuse à l'Excavation, qui nourrit la base.
    while etat.tranchees.robx.len() < DEHORS
        && !etat.foreuse.robots.is_empty()
        && etat.stock("robx_1") >= 1.0
        && ordre(
            etat,
            OrdreTranchees::Affecter {
                generation: 1,
                metier: None,
            },
        )
    {}
    // Il en achète un quand la mine a le sien, puis des pièges, une fois la caisse à l'aise.
    let manque = etat.tranchees.robx.len() < DEHORS && !etat.foreuse.robots.is_empty();
    let poses = etat
        .tranchees
        .tuiles
        .iter()
        .filter(|x| x.contains(" - "))
        .count();
    let voulu = if manque {
        (etat.tx >= reserve + AISE_ROBX).then_some("robx_1")
    } else {
        (poses >= AVANCE && etat.tx >= reserve + AISE_PIEGES)
            .then(|| ACHATS[(t / 86_400) as usize % ACHATS.len()])
    };
    if let Some(objet) =
        voulu.filter(|o| etat.stock(o) < 1.0 && !etat.commandes.iter().any(|c| c.objet == *o))
    {
        achat(etat, objet);
    }
    if etat.tranchees.robx.is_empty() {
        return;
    }
    for _ in 0..AVANCE {
        if etat.tranchees.prevu.len() >= AVANCE {
            break;
        }
        let terrain = etat.tranchees.projet();
        let mut l: Vec<(i32, usize, u8, String)> = Vec::new();
        for (k, _) in &etat.tranchees.main {
            let Some(p) = piece_de(k) else { continue };
            for c in (0..NB).filter(|&c| anneau(c) <= LOIN && terrain.creusable(c)) {
                for r in 0..6u8 {
                    if terrain.plan(&tournee(p, r), c).is_some_and(|x| x.suit > 0) {
                        l.push((anneau(c), c, r, k.clone()));
                    }
                }
            }
        }
        l.sort();
        l.truncate(CHOIX);
        // Il serre ses tuiles sur ses lignes ouvertes, sans ouvrir trop d'entrées : chaque entrée se défend.
        let mieux = l.into_iter().min_by_key(|(a, c, r, k)| {
            let mut apres = terrain.clone();
            if let Some(p) = piece_de(k) {
                apres.pose(&tournee(p, *r), *c);
            }
            let entrees = apres.fronts().len();
            let loin = !moteur::perimetre::a_portee(d, etat, *c);
            (entrees > ENTREES, loin, entrees, *a, *c)
        });
        let Some((_, c, r, piece)) = mieux else { break };
        let pose = OrdreTranchees::Prevoir {
            piece,
            r,
            c,
            courte: false,
        };
        if !ordre(etat, pose) {
            break;
        }
    }
    // D2081 : ceux de l'Entrepôt et ceux que le Périmètre garde.
    let pieges: Vec<String> = j
        .borrow()
        .d
        .objets
        .objets
        .iter()
        .map(|o| o.id.clone())
        .filter(|o| regles::piege(o).is_some() && moteur::perimetre::stock(etat, o) >= 1.0)
        .collect();
    for objet in pieges {
        let Some(p) = regles::piege(&objet) else {
            continue;
        };
        let terrain = etat.tranchees.pret();
        let place = (0..NB)
            // D2080 : aussi loin que ses lignes ouvertes le permettent.
            .filter(|&c| moteur::perimetre::a_portee(d, etat, c) && terrain.accepte(p, c, false))
            .min_by_key(|&c| (anneau(c), c));
        if let Some(c) = place {
            ordre(
                etat,
                OrdreTranchees::PoserPiege {
                    objet,
                    c,
                    autre: false,
                },
            );
        }
    }
}
