//! L'état des Superviseurs (BIBLE §12.2 « un Superviseur peut être endommagé, état jusqu'à 0 % », D817).
//!
//! Les Superviseurs sont l'infrastructure de la carte que l'autre planète peut attaquer (Preda, 07/12) :
//! une flotte armée en escale dans une Métropole d'une autre planète part en saboter un, comme un raid
//! (D685) ; arrivée, elle lui ôte des points d'état selon ses armes, puis rentre à son escale. Le
//! Superviseur se répare ensuite de lui-même, sauf tombé à 0 % : D1127, il est alors infesté par l'Essaim jusqu'à ce
//! qu'une flotte de la planète détruise la horde en soutien sur lui ; il se répare ensuite. Tant
//! qu'il est à 0 %, les colons dont la base est dans son rayon ne reçoivent plus les infos de la planète et
//! ne peuvent plus parler sur son tchat. Le serveur garde les coups portés ; ce module en tire l'état.
//!
//! D829 : les autres **structures d'État**, les **Métropoles** et la **Capitale**, se sabotent de la même façon,
//! plus solides encore. Elles suivent les Superviseurs dans la liste des structures de la planète (même rang
//! pour un Superviseur que dans la carte). Les forts ne sont pas encore sur la carte (leur dessin est en création).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::{Donnees, Point};
use crate::etat::EtatBase;
use crate::trajets;

/// Les chiffres des Superviseurs (les mêmes sur toutes les planètes). PROVISOIRE (Q-K92).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesSuperviseurs {
    /// Le rayon d'un Superviseur : les bases qu'il couvre.
    pub rayon_u: f64,
    /// D1110 : une attaque lui ôte au plus tant de points d'état.
    pub degats_max_pct: f64,
    /// Il se répare de tant de points par heure (sauf infesté, D1127).
    pub reparation_pct_h: f64,
    /// D1160 (lot T6) : les plaques qu'un Superviseur pose par point d'état réparé (prises à sa gare), ce qu'il en garde
    /// (en points) et ce que la Capitale lui en envoie au plus par lot.
    #[serde(default)]
    pub plaques_par_pct: f64,
    #[serde(default)]
    pub plaques_reserve_pct: f64,
    #[serde(default)]
    pub plaques_par_lot: f64,
    /// D844 : la chance (%) qu'un Superviseur repère une flotte d'une autre planète qu'il a en vue.
    /// D936 : celle d'un Radar au niveau de départ (`radar_depart`).
    pub reperage_pct: f64,
    /// D1842 : la distance faite sous les yeux d'un Superviseur (unités de carte) au bout de laquelle sa chance est entière ; avant,
    /// elle monte avec le chemin. 0 : entière dès qu'il voit la flotte.
    #[serde(default)]
    pub pleine_vue_u: f64,
    /// D936 (Preda, Q-K144 : « départ niveau 10, et au niveau 100 on est dans les 85 % ») : le bâtiment Radar de
    /// chaque Superviseur part de `radar_depart`, chaque projet de la Capitale dans sa région lui ajoute
    /// `radar_par_projet` niveaux, jusqu'à `radar_max`, où la chance vaut `reperage_max_pct` (toujours un échec possible).
    pub radar_depart: u32,
    pub radar_par_projet: u32,
    pub radar_max: u32,
    pub reperage_max_pct: f64,
    /// D936 : la chance de chaque Superviseur, par rang, d'après le Radar de sa région (vide : `reperage_pct` pour tous).
    #[serde(skip)]
    #[ts(skip)]
    pub reperage_par_rang: Vec<f64>,
    /// D851 : un radar de bord qui marche multiplie le rayon de détection de la flotte.
    pub detection_radar_x: f64,
}

impl ReglesSuperviseurs {
    /// D936 : le niveau du bâtiment Radar après tant de projets de la Capitale dans sa région.
    pub fn niveau_radar(&self, projets: u32) -> u32 {
        self.radar_depart
            .saturating_add(self.radar_par_projet.saturating_mul(projets))
            .min(self.radar_max)
    }

    /// D936 : la chance (%) de repérage d'un Superviseur dont le Radar est à ce niveau : `reperage_pct` au départ,
    /// `reperage_max_pct` au niveau maximal, en ligne droite entre les deux.
    pub fn chance_reperage(&self, niveau: u32) -> f64 {
        let etendue = f64::from(self.radar_max.saturating_sub(self.radar_depart).max(1));
        let part = (f64::from(niveau.saturating_sub(self.radar_depart)) / etendue).clamp(0.0, 1.0);
        (self.reperage_pct + (self.reperage_max_pct - self.reperage_pct) * part).clamp(0.0, 100.0)
    }

    /// Les mêmes règles, tous les Superviseurs au Radar d'une région qui a reçu tant de projets.
    pub fn au_niveau(&self, projets: u32) -> Self {
        Self {
            reperage_pct: self.chance_reperage(self.niveau_radar(projets)),
            reperage_par_rang: Vec::new(),
            ..self.clone()
        }
    }

    /// D936 : les mêmes règles, chaque Superviseur de la planète `ici` au Radar de sa région (`niveaux` : ceux des
    /// chantiers de la planète, clés `radar@{région}`).
    pub fn par_region(&self, ici: &Donnees, niveaux: &crate::batiments_etat::Niveaux) -> Self {
        let reperage_par_rang = (0..ici.carte.superviseurs.len())
            .map(|rang| {
                let region = crate::regions::du_superviseur(ici, rang).unwrap_or_default();
                let projets = niveaux
                    .get(&crate::regions::cle(crate::chantiers::RADAR, &region))
                    .copied()
                    .unwrap_or(0);
                self.chance_reperage(self.niveau_radar(projets))
            })
            .collect();
        Self {
            reperage_pct: self.chance_reperage(self.radar_depart),
            reperage_par_rang,
            ..self.clone()
        }
    }

    /// D1842 : la part de sa chance qu'a un Superviseur après avoir eu une flotte sous les yeux sur `vu_u`.
    pub fn part_vue(&self, vu_u: f64) -> f64 {
        if self.pleine_vue_u > 0.0 {
            (vu_u / self.pleine_vue_u).clamp(0.0, 1.0)
        } else {
            1.0
        }
    }

    /// La chance de repérage du Superviseur de ce rang.
    pub fn chance_de(&self, rang: usize) -> f64 {
        self.reperage_par_rang
            .get(rang)
            .copied()
            .unwrap_or(self.reperage_pct)
    }
}

/// Les structures d'État d'une planète qu'on peut saboter (D822, D829), par rang : ses Superviseurs (`superviseur:N`),
/// puis ses Métropoles (`metropole:ID`), puis sa Capitale (`capitale`), avec leur place sur la carte.
pub fn structures(ici: &Donnees) -> Vec<(String, Point)> {
    let mut liste: Vec<(String, Point)> = ici
        .carte
        .superviseurs
        .iter()
        .enumerate()
        .map(|(rang, &p)| (cible(rang), p))
        .collect();
    liste.extend(
        ici.carte
            .villes
            .iter()
            .map(|(id, &p)| (format!("metropole:{id}"), p)),
    );
    liste.push((CAPITALE.to_string(), ici.carte.capitale));
    liste
}

/// L'identifiant de la Capitale parmi les structures d'État.
pub const CAPITALE: &str = "capitale";

/// L'identifiant d'une Métropole parmi les structures d'État.
pub fn metropole(ville: &str) -> String {
    format!("metropole:{ville}")
}

/// Le rang d'une structure d'État de la planète, d'après son identifiant.
pub fn rang_de(ici: &Donnees, id: &str) -> Option<usize> {
    structures(ici).iter().position(|(s, _)| s == id)
}

/// D1112 : la sorte (`structures.rs`) d'une structure d'État, d'après son identifiant.
pub fn sorte_de(id: &str) -> &'static str {
    if id == CAPITALE {
        crate::structures::CAPITALE
    } else if id.starts_with("metropole:") {
        crate::structures::METROPOLE
    } else {
        crate::structures::SUPERVISEUR
    }
}

/// D1112 : la structure d'État `rang` de la planète `ici` comme cible d'un combat, ses bâtiments aux niveaux de sa
/// région (`niveaux` : ceux des chantiers de la planète).
pub fn cible_infra(
    ici: &Donnees,
    niveaux: &crate::batiments_etat::Niveaux,
    rang: usize,
) -> Option<CibleInfra> {
    let (id, _) = structures(ici).into_iter().nth(rang)?;
    let sorte = sorte_de(&id);
    // D1151 : une Métropole ou la Capitale prend les bâtiments de sa ville (ses Remparts, son Port), comme sa page ;
    // avant, le combat les cherchait dans la région du Superviseur le plus proche et ne trouvait aucun projet.
    let region = crate::batiments_etat::region_structure(ici, rang);
    Some(CibleInfra {
        sorte: sorte.into(),
        niveau: crate::batiments_etat::niveau_structure(ici, niveaux, sorte, &region),
        tourelles: Vec::new(),
        tourelles_rangees: 0,
        escouades: 0,
        combats_escouades: 0,
        blesses: None,
        nourries: false,
        graine: rang,
        soutiens: Vec::new(),
        contremesures: Vec::new(),
    })
}

/// D1110, D1112 : ce qu'une flotte attaque : une structure de cette sorte, à ce niveau, avec ces tourelles (vide :
/// celles de sa fiche), et la graine de son combat (son rang ; un bastion : `front::graine`).
#[derive(Debug, Clone, PartialEq)]
pub struct CibleInfra {
    pub sorte: String,
    pub niveau: u32,
    pub tourelles: Vec<String>,
    /// D1303 : sans `tourelles` à elle, les dernières tourelles de sa fiche que son gérant a rangées au Dépôt.
    pub tourelles_rangees: usize,
    /// D1114 : ses escouades de Prédaciens (un bastion : celles de sa Caserne ; avant, D1113, des gardes).
    pub escouades: usize,
    /// D1121 : les combats survécus de ces escouades (leur Expérience).
    pub combats_escouades: u32,
    /// D1431 : leurs blessures au dernier combat.
    pub blesses: Option<crate::rations::Blessures>,
    /// D1460 : elles ont des rations.
    pub nourries: bool,
    pub graine: usize,
    /// D1122 (Preda, 16/12, Q-K205 : « les joueurs peuvent mettre des flottes véhicule ou unité en support sur les
    /// bastions ou autres bâtiments pour les protéger ») : les flottes de colons en soutien, sur place.
    pub soutiens: Vec<crate::flottes::Flotte>,
    /// D1821 : les générations des missiles contre-mesure de son magasin, la plus haute d'abord : ils partent à la rencontre
    /// des missiles que porte la flotte.
    pub contremesures: Vec<u8>,
}

/// Un coup porté à un Superviseur : à `instant` (temps universel, secondes), `degats_pct` points d'état
/// en moins.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Coup {
    pub instant: i64,
    pub degats_pct: f64,
}

/// D1127 : les points d'un « coup » qui est en fait une désinfection (une flotte a détruit la horde en soutien).
pub const DESINFECTION: f64 = -1.0;
/// D1160 : un « coup » de `-(SOIN + p)` est un soin : `p` points réparés avec les plaques de sa gare.
pub const SOIN: f64 = 1000.0;

impl Coup {
    /// D1127 : une flotte de la planète a détruit la horde de l'Essaim en soutien sur la structure infestée.
    pub fn desinfection(instant: i64) -> Coup {
        Coup {
            instant,
            degats_pct: DESINFECTION,
        }
    }

    pub fn desinfecte(&self) -> bool {
        self.degats_pct < 0.0 && self.degats_pct > -SOIN
    }

    /// D1160 : `pct` points réparés avec des plaques à `instant`.
    pub fn soin(instant: i64, pct: f64) -> Coup {
        Coup {
            instant,
            degats_pct: -(SOIN + pct.max(0.0)),
        }
    }

    /// D1160 : les points d'un soin.
    pub fn soin_pct(&self) -> Option<f64> {
        (self.degats_pct <= -SOIN).then(|| -self.degats_pct - SOIN)
    }
}

/// L'état d'un Superviseur à un instant.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EtatSuperviseur {
    /// En %, de 0 à 100.
    pub pct: f64,
    /// D1127 : tombé à 0 %, infesté par l'Essaim (une horde en soutien sur lui) : il ne se répare pas avant d'être
    /// désinfecté.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<bool>", optional)]
    pub infeste: bool,
}

impl EtatSuperviseur {
    pub const NEUF: EtatSuperviseur = EtatSuperviseur {
        pct: 100.0,
        infeste: false,
    };

    /// À 0 % : plus d'infos ni de tchat dans son rayon.
    pub fn hors_service(&self) -> bool {
        self.pct <= 0.0
    }
}

/// L'état d'un Superviseur à l'instant `t`, d'après les coups qu'il a reçus (dans n'importe quel ordre).
pub fn etat(r: &ReglesSuperviseurs, coups: &[Coup], t: i64) -> EtatSuperviseur {
    let mut recus: Vec<Coup> = coups.iter().filter(|c| c.instant <= t).copied().collect();
    recus.sort_by_key(|c| c.instant);
    let mut pct = 100.0_f64;
    // La réparation court depuis cet instant (après le dernier coup, ou après la désinfection).
    let mut repare_des: Option<i64> = None;
    let mut infeste = false;
    let reparer = |pct: f64, des: Option<i64>, jusqu_a: i64| match des {
        Some(des) if jusqu_a > des => {
            (pct + r.reparation_pct_h * (jusqu_a - des) as f64 / 3600.0).min(100.0)
        }
        _ => pct,
    };
    for c in recus {
        // D1160 : un soin, avec les plaques de sa gare (rien s'il est infesté).
        if let Some(p) = c.soin_pct() {
            if !infeste {
                pct = (reparer(pct, repare_des, c.instant) + p).min(100.0);
                repare_des = Some(c.instant);
            }
            continue;
        }
        // D1127 : la désinfection libère la structure infestée, qui se répare dès lors ; à 0 %, les coups suivants
        // ne lui font plus rien.
        if c.desinfecte() {
            if infeste {
                infeste = false;
                repare_des = Some(c.instant);
            }
            continue;
        }
        if infeste {
            continue;
        }
        pct = reparer(pct, repare_des, c.instant);
        pct = (pct - c.degats_pct).max(0.0);
        if pct <= 0.0 {
            infeste = true;
            repare_des = None;
        } else {
            repare_des = Some(c.instant);
        }
    }
    EtatSuperviseur {
        pct: if infeste {
            0.0
        } else {
            reparer(pct, repare_des, t)
        },
        infeste,
    }
}

/// D1160 (lot T6), D1167 : une structure d'État réparée par les robots de son Chantier avec ses plaques (`plaques`), de
/// `depuis` à `jusqua`, par pas de 10 min : à chaque pas, au plus `robots_pct_h` (ses robots), ce qui lui manque, et ce que
/// ses plaques permettent ; elle se répare seule en plus (`etat`). Rend ses soins et les plaques posées.
pub fn soigner(
    r: &ReglesSuperviseurs,
    coups: &[Coup],
    (depuis, jusqua): (i64, i64),
    plaques: f64,
    robots_pct_h: f64,
) -> (Vec<Coup>, f64) {
    const PAS: i64 = 600;
    let mut soins = Vec::new();
    let mut reste = plaques.max(0.0);
    if r.plaques_par_pct <= 0.0 || robots_pct_h <= 0.0 {
        return (soins, 0.0);
    }
    let mut tous: Vec<Coup> = coups.to_vec();
    let mut t = depuis;
    while t < jusqua && reste > 1e-9 {
        let pas = PAS.min(jusqua - t);
        let e = etat(r, &tous, t);
        t += pas;
        if e.infeste || e.pct >= 100.0 - 1e-9 {
            continue;
        }
        let gain = (robots_pct_h * pas as f64 / 3600.0)
            .min(100.0 - e.pct)
            .min(reste / r.plaques_par_pct);
        if gain > 1e-9 {
            let soin = Coup::soin(t, gain);
            tous.push(soin);
            soins.push(soin);
            reste -= gain * r.plaques_par_pct;
        }
    }
    (soins, plaques.max(0.0) - reste)
}

/// D1127 (Preda, 16/12, Q-K75 : « une infrastructure à 0 % devient infestée ; une horde zerg va en support dessus, ce
/// support doit être détruit pour retirer l'infection ») : la flotte `numero`, arrêtée à la structure d'État `id` de sa
/// planète, se bat contre la horde en soutien sur elle (une horde de la couvée la plus forte de la planète et le cœur
/// de l'infestation, comme au bastion infecté, D1113). Ses véhicules gardent les dégâts, et le journal le dit. Le serveur
/// vérifie que la structure est infestée et note la désinfection.
/// D1181 (Preda, 18/12, Q-K275 : « partagée selon l'infection enlevée ») : l'infection se réduit par morceaux. La
/// horde entre à `reste_pct` (ce qu'il en reste, de 0 à 100) ; la flotte en enlève une part. Rend la part enlevée (en
/// points) et vrai si la structure est désinfectée (le nid abattu).
pub fn desinfecter(
    d: &Donnees,
    etat: &mut EtatBase,
    numero: usize,
    id: &str,
    instant: i64,
    reste_pct: f64,
) -> Result<(f64, bool), Refus> {
    let rang = rang_de(d, id).ok_or(Refus::DemandeInvalide)?;
    let (_, point) = structures(d)
        .into_iter()
        .nth(rang)
        .ok_or(Refus::DemandeInvalide)?;
    let f = etat
        .flottes
        .get(numero)
        .filter(|f| !f.vaisseaux.is_empty())
        .ok_or(Refus::EmplacementVide)?;
    if f.trajet.is_some() || f.saut.is_some() {
        return Err(Refus::FlotteEnRoute);
    }
    if !f.est_a(d, point) {
        return Err(Refus::PasSurPlace);
    }
    if crate::combat::combattants(d, f).is_empty() {
        return Err(Refus::SansArme);
    }
    let niveau = (0..d.carte.ruches.len())
        .map(|ruche| crate::combat::niveau_ruche(d, etat, ruche, instant))
        .max()
        .unwrap_or(1);
    let depart = (reste_pct / 100.0).clamp(0.01, 1.0);
    let (abattu, reste, santes) =
        crate::combat::infection_depuis(d, f, niveau, (instant, 10_000 + rang, numero), depart);
    // Sous le reste minimum, les restes de la horde s'enfuient.
    let gagne = abattu || reste * 100.0 < d.capitale.desinfection.reste_min_pct;
    let reste = if gagne { 0.0 } else { reste };
    let enleve_pct = ((depart - reste) * 100.0).max(0.0);
    for (i, sante) in santes {
        if let Some(v) = etat.flottes[numero].vaisseaux.get_mut(i) {
            let unite = d.flottes.vaisseau(&v.modele).is_some_and(|f| f.unite);
            v.degats_pct = ((1.0 - sante) * 100.0).clamp(0.0, if unite { 100.0 } else { 99.0 });
        }
    }
    etat.enterrer(d, instant);
    crate::journal::noter(
        etat,
        instant,
        crate::journal::Evenement::Desinfection {
            flotte: numero,
            structure: id.to_string(),
            manque: !gagne,
            enleve_pct,
            reste_pct: (reste * 100.0).max(0.0),
        },
    );
    // D1139 : désinfecter une structure de la planète rapporte de la réputation.
    if gagne {
        let gain = d.capitale.reputation.desinfection;
        crate::capitale::reputation(etat, "desinfection", gain, instant);
    }
    Ok((enleve_pct, gagne))
}

/// Les Superviseurs dont le rayon couvre `point`, du plus proche au plus loin.
pub fn couvrent(ici: &Donnees, r: &ReglesSuperviseurs, point: Point) -> Vec<usize> {
    let mut liste: Vec<(f64, usize)> = ici
        .carte
        .superviseurs
        .iter()
        .enumerate()
        .map(|(rang, &s)| (trajets::distance(s, point), rang))
        .filter(|&(d, _)| d <= r.rayon_u)
        .collect();
    liste.sort_by(|a, b| a.0.total_cmp(&b.0));
    liste.into_iter().map(|(_, rang)| rang).collect()
}

/// Le Superviseur hors service qui coupe la base au point `point` de la planète `ici` des infos et du
/// tchat ; `etats` : ceux de la planète, par rang.
pub fn coupe(
    ici: &Donnees,
    r: &ReglesSuperviseurs,
    point: Point,
    etats: &[EtatSuperviseur],
) -> Option<usize> {
    couvrent(ici, r, point)
        .into_iter()
        .find(|&rang| etats.get(rang).is_some_and(EtatSuperviseur::hors_service))
}

/// D1002, D1010 : une flotte au sol dans la forêt dense de la saison est cachée aux radars (les flottes qui volent,
/// jamais) ; D1841 : dans un brouillard, une tempête, une aurore… aussi, selon qu'elle roule ou qu'elle vole.
pub fn cachee(
    ici: &Donnees,
    point: Point,
    vole: bool,
    instant: i64,
    couverts: &[crate::dangers::Couvert],
) -> bool {
    couverts.iter().any(|c| c.cache(point, vole, instant))
        || (!vole && trajets::dans_la_foret(point, ici.terrain(instant)))
}

/// Le sonar (D826, D326) : un Superviseur en service qui a `point` en vue (dans son rayon, sans montagne
/// entre son antenne et la flotte, D326 ; hors de la forêt dense pour une flotte au sol, D1010) y voit passer les
/// flottes à l'instant `instant` ; `vole` : la flotte vole ; `couverts` : le temps qu'il fait (D1841).
#[allow(clippy::too_many_arguments)]
pub fn detecte(
    ici: &Donnees,
    r: &ReglesSuperviseurs,
    point: Point,
    vole: bool,
    instant: i64,
    etats: &[EtatSuperviseur],
    couverts: &[crate::dangers::Couvert],
) -> bool {
    if cachee(ici, point, vole, instant, couverts) {
        return false;
    }
    couvrent(ici, r, point).into_iter().any(|rang| {
        !etats.get(rang).is_some_and(EtatSuperviseur::hors_service) && voit(ici, rang, point, vole)
    })
}

/// D326 : les couvertures radar des planètes ouvertes, calculées par `outils/couverture-radar.mjs` depuis le
/// relief des Cartes (ligne de vue depuis l'antenne, seules les montagnes coupent les ondes).
const COUVERTURES: [&[u8]; 3] = [
    include_bytes!("../../../donnees/radar_teide.bin"),
    include_bytes!("../../../donnees/radar_aliare.bin"),
    include_bytes!("../../../donnees/radar_celean.bin"),
];
const CASES_X: i64 = 480;
const CASES_Y: i64 = 300;
const CASE_U: f64 = 10.0;

/// Pour chaque case de 1 km de la planète, les Superviseurs qui y voient le sol, puis les airs (un bit par rang).
fn couverture(rang_planete: u8) -> &'static (Vec<u32>, Vec<u32>) {
    static LUES: [OnceLock<(Vec<u32>, Vec<u32>)>; 3] = [const { OnceLock::new() }; 3];
    let rang = usize::from(rang_planete).min(2);
    LUES[rang].get_or_init(|| {
        let (mut sol, mut air) = (Vec::new(), Vec::new());
        for suite in COUVERTURES[rang].as_chunks::<10>().0 {
            let n = usize::from(u16::from_le_bytes([suite[0], suite[1]]));
            let s = u32::from_le_bytes([suite[2], suite[3], suite[4], suite[5]]);
            let a = u32::from_le_bytes([suite[6], suite[7], suite[8], suite[9]]);
            sol.extend(std::iter::repeat_n(s, n));
            air.extend(std::iter::repeat_n(a, n));
        }
        (sol, air)
    })
}

/// D326 : vrai si l'antenne du Superviseur `rang` voit une flotte au point `point` (au sol, ou dans les airs
/// si `vole`) : dans son rayon, sans montagne entre eux.
pub fn voit(ici: &Donnees, rang: usize, point: Point, vole: bool) -> bool {
    if rang >= 32 {
        return false;
    }
    let p = trajets::ramener(point);
    let x = ((p[0] / CASE_U).floor() as i64).rem_euclid(CASES_X);
    let y = ((p[1] / CASE_U).floor() as i64).rem_euclid(CASES_Y);
    let (sol, air) = couverture(ici.rang_planete());
    let masques = if vole { air } else { sol };
    masques
        .get(usize::try_from(y * CASES_X + x).unwrap_or(usize::MAX))
        .is_some_and(|m| m & (1 << rang) != 0)
}

/// D844 : le tirage d'un Superviseur pour un passage (de 0 à 100), toujours le même pour cette `graine`.
fn tirage_reperage(graine: i64, rang: usize) -> f64 {
    crate::flottes::tirage(graine, "reperage", rang)
}

/// D844 : l'instant où une flotte d'une autre planète est repérée par les Superviseurs, entre `debut` et `fin`
/// (`ou` : où elle est à chaque instant ; `pas_s` : le temps qu'elle met à faire 1 km) ; aucun : elle passe
/// inaperçue. Chaque Superviseur en service qui la voit (D326 : dans son rayon, sans montagne entre eux) tire sa
/// chance une seule fois ; `graine` fixe les tirages de ce passage. D1842 : sa chance monte avec le chemin qu'elle fait sous
/// ses yeux : raser le bord de son rayon, c'est risquer moins que le traverser. Elle peut donc échapper aux Superviseurs en
/// restant derrière le relief, au sol dans la forêt dense (D1010), ou sous un couvert (D1841).
#[allow(clippy::too_many_arguments)]
pub fn reperage(
    ici: &Donnees,
    r: &ReglesSuperviseurs,
    debut: i64,
    fin: i64,
    pas_s: i64,
    vole: bool,
    graine: i64,
    etats: &[EtatSuperviseur],
    couverts: &[crate::dangers::Couvert],
    ou: impl Fn(i64) -> Point,
) -> Option<i64> {
    // Ce qu'elle a fait sous les yeux de chacun.
    let mut vues: BTreeMap<usize, f64> = BTreeMap::new();
    let mut t = debut;
    let mut avant = ou(t);
    loop {
        let point = ou(t);
        let fait = trajets::distance(avant, point);
        if !cachee(ici, point, vole, t, couverts) {
            for rang in couvrent(ici, r, point) {
                if etats.get(rang).is_some_and(EtatSuperviseur::hors_service)
                    || !voit(ici, rang, point, vole)
                {
                    continue;
                }
                let vue = vues.entry(rang).or_default();
                *vue += fait;
                if tirage_reperage(graine, rang) < r.chance_de(rang) * r.part_vue(*vue) {
                    return Some(t);
                }
            }
        }
        if t >= fin {
            return None;
        }
        avant = point;
        t = (t + pas_s.max(1)).min(fin);
    }
}

/// D844 : combien de Superviseurs ont en vue (D326) une flotte qui vole tout droit de `depuis` à `vers`.
pub fn en_vue(
    ici: &Donnees,
    r: &ReglesSuperviseurs,
    depuis: Point,
    vers: Point,
    vole: bool,
) -> usize {
    let chemin = trajets::voler(depuis, vers, &[]);
    let longueur = trajets::longueur(&chemin);
    let pas = (longueur / CASE_U).ceil().max(1.0) as usize;
    let mut vus = BTreeSet::new();
    for k in 0..=pas {
        let point = trajets::point_a(&chemin, longueur * k as f64 / pas as f64);
        for rang in couvrent(ici, r, point) {
            if voit(ici, rang, point, vole) {
                vus.insert(rang);
            }
        }
    }
    vus.len()
}

/// L'identifiant d'un Superviseur comme cible d'une flotte (celui d'une base pour un raid).
pub fn cible(rang: usize) -> String {
    format!("superviseur:{rang}")
}

/// Le rang du Superviseur que vise une flotte en route, si c'est un sabotage.
pub fn rang_vise(base: &str) -> Option<usize> {
    base.strip_prefix("superviseur:")?.parse().ok()
}

/// Envoie la flotte `numero`, en escale sur la planète de `ici`, saboter la structure d'État `rang` (un
/// Superviseur, une Métropole ou la Capitale, D829). Rend l'instant de son arrivée et les points d'état qu'elle
/// lui ôtera.
pub fn partir(
    d: &Donnees,
    ici: &Donnees,
    etat: &mut EtatBase,
    numero: usize,
    cible: &CibleInfra,
    maintenant: i64,
) -> Result<(i64, f64), Refus> {
    let rang = cible.graine;
    let (id, point) = structures(ici)
        .into_iter()
        .nth(rang)
        .ok_or(Refus::DemandeInvalide)?;
    let nom = if rang < ici.carte.superviseurs.len() {
        format!("Superviseur {}", rang + 1)
    } else {
        id.clone()
    };
    let arrivee = crate::raids::partir(d, ici, etat, numero, &id, &nom, point, maintenant)?;
    let degats = etat.flottes.get(numero).map_or(0.0, |f| {
        crate::combat::infrastructure(d, f, cible, (arrivee, numero)).0
    });
    Ok((arrivee, degats))
}

/// La flotte arrivée a attaqué la structure `rang` (ou `cible`), laissée à `pct` % ; D1110 : le combat, joué à son
/// départ, se rejoue à l'identique (`combat` : la même cible) et
/// ses véhicules en gardent les dégâts ; elle rentre à son escale.
pub fn rentrer(
    d: &Donnees,
    etat: &mut EtatBase,
    numero: usize,
    quoi: (usize, Option<String>),
    pct: f64,
    combat: Option<&CibleInfra>,
    instant: i64,
) -> Vec<Vec<(usize, f64)>> {
    rentrer_avec_pertes(d, etat, numero, quoi, pct, combat, instant).0
}

/// D1304 : le même retour, et les escouades de la structure mortes au combat (une ville les compte), ou blessées (D1431).
pub fn rentrer_avec_pertes(
    d: &Donnees,
    etat: &mut EtatBase,
    numero: usize,
    (rang, cible): (usize, Option<String>),
    pct: f64,
    combat: Option<&CibleInfra>,
    instant: i64,
) -> (Vec<Vec<(usize, f64)>>, crate::rations::Pertes) {
    let mut riposte = 0.0;
    let mut soutiens = Vec::new();
    let mut mortes = crate::rations::Pertes::default();
    if let (Some(flotte), Some(combat)) = (etat.flottes.get_mut(numero), combat) {
        let ((degats_pct, santes, aides), tombees, trace) =
            crate::combat::infrastructure_pertes(d, flotte, combat, (instant, numero));
        soutiens = aides;
        mortes = tombees;
        for &(i, sante) in &santes {
            if let Some(v) = flotte.vaisseaux.get_mut(i) {
                let apres = (100.0 * (1.0 - sante)).clamp(v.degats_pct, 100.0);
                riposte += apres - v.degats_pct;
                v.degats_pct = apres;
            }
        }
        riposte /= santes.len().max(1) as f64;
        // D1463 : le combat se garde, pour son rapport et son replay.
        if let Some(trace) = trace {
            let planete = etat.flottes[numero]
                .saut
                .as_ref()
                .and_then(|s| d.planete_de_ville(&s.ville))
                .map_or_else(|| etat.planete.clone(), |p| p.id.clone());
            let structure = crate::combat::AttaqueStructure {
                cible: cible.clone().unwrap_or_else(|| self::cible(rang)),
                sorte: combat.sorte.clone(),
                niveau: combat.niveau,
                planete,
                etat_pct: pct,
                degats_pct,
                soutien: None,
                pille: Default::default(),
            };
            crate::combat::garder_structure(etat, numero, instant, trace, structure);
        }
    }
    crate::raids::rentrer(etat, numero);
    let quoi = crate::journal::Evenement::Sabotage {
        flotte: numero,
        superviseur: rang,
        etat_pct: pct.round() as u32,
        riposte_pct: riposte.round() as u32,
        cible,
    };
    crate::journal::noter(etat, instant, quoi);
    (soutiens, mortes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::{donnees, donnees_de};

    fn regles() -> &'static ReglesSuperviseurs {
        &donnees().flottes.combat.sabotage
    }

    /// D1463 : l'attaque d'une structure se garde, avec ses tirs, pour son rapport et son replay ; les faits d'armes et
    /// l'Expérience n'en bougent pas, et les véhicules ont les dégâts que le replay montre.
    #[test]
    fn l_attaque_d_une_structure_se_garde_pour_son_replay() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        let mut flotte = crate::flottes::Flotte::vide([0.0, 0.0]);
        for _ in 0..8 {
            let mut v = crate::flottes::Vaisseau::d_usine(d, "bombardier");
            v.equipements.push("veh_combat".into());
            flotte.vaisseaux.push(v);
        }
        etat.flottes = vec![flotte];
        let combat = CibleInfra {
            sorte: crate::structures::SUPERVISEUR.into(),
            niveau: 30,
            tourelles: Vec::new(),
            tourelles_rangees: 0,
            escouades: 0,
            combats_escouades: 0,
            blesses: None,
            nourries: false,
            graine: 2,
            soutiens: Vec::new(),
            contremesures: Vec::new(),
        };
        let quoi = (0, Some("superviseur:2".to_string()));
        let faits = etat.faits_armes;
        rentrer_avec_pertes(d, &mut etat, 0, quoi, 97.0, Some(&combat), 1000);
        assert_eq!(etat.combats.len(), 1);
        let c = &etat.combats[0];
        let s = c.structure.as_ref().unwrap();
        assert_eq!((s.cible.as_str(), s.etat_pct), ("superviseur:2", 97.0));
        assert!(s.degats_pct > 0.0);
        assert!(!c.salves.is_empty() && c.sante.len() == c.salves.len() + 1);
        assert_eq!(c.modeles[0].len(), 8);
        let fin = c.sante.last().unwrap();
        for (u, &h) in c.unites.iter().zip(fin) {
            if let Some(i) = u.vaisseau {
                assert!((etat.flottes[0].vaisseaux[i].degats_pct - 100.0 * (1.0 - h)).abs() < 1e-9);
            }
        }
        assert_eq!(etat.faits_armes, faits);
        assert!(etat.flottes[0].vaisseaux.iter().all(|v| v.combats == 0));
    }

    /// D817 : les coups l'abîment, il se répare, et tombé à 0 % il reste en panne un temps.
    #[test]
    fn un_superviseur_s_abime_et_se_repare() {
        let r = regles();
        assert_eq!(etat(r, &[], 1000), EtatSuperviseur::NEUF);
        let coup = Coup {
            instant: 1000,
            degats_pct: 40.0,
        };
        assert!(!coup.desinfecte());
        assert_eq!(etat(r, &[coup], 999), EtatSuperviseur::NEUF);
        assert_eq!(etat(r, &[coup], 1000).pct, 60.0);
        let une_heure = etat(r, &[coup], 4600).pct;
        assert!(
            (une_heure - (60.0 + r.reparation_pct_h)).abs() < 1e-9,
            "{une_heure}"
        );
        // Trois coups de suite : à 0 %, infesté ; il ne se répare pas tant qu'il n'est pas désinfecté.
        let coups = [
            coup,
            Coup {
                instant: 1100,
                ..coup
            },
            Coup {
                instant: 1200,
                ..coup
            },
        ];
        let tombe = etat(r, &coups, 1300);
        assert!(tombe.hors_service() && tombe.infeste);
        let longtemps = etat(r, &coups, 1300 + 30 * 86_400);
        assert!(longtemps.infeste && longtemps.pct == 0.0);
        let mut nettoye = coups.to_vec();
        nettoye.push(Coup::desinfection(5000));
        // Un coup de plus pendant l'infestation n'y change rien.
        nettoye.push(Coup {
            instant: 4000,
            ..coup
        });
        let apres = etat(r, &nettoye, 5000 + 3600);
        assert!(!apres.hors_service() && !apres.infeste);
        assert!((apres.pct - r.reparation_pct_h).abs() < 1e-9);
    }

    /// D817 : à 0 %, il coupe les bases dans son rayon, pas les autres.
    #[test]
    fn un_superviseur_hors_service_coupe_son_rayon() {
        let r = regles();
        let ici = donnees_de("teide");
        let s = ici.carte.superviseurs[2];
        let mut etats = vec![EtatSuperviseur::NEUF; ici.carte.superviseurs.len()];
        assert_eq!(coupe(ici, r, s, &etats), None);
        etats[2] = EtatSuperviseur {
            pct: 0.0,
            infeste: true,
        };
        assert_eq!(
            coupe(ici, r, [s[0] + r.rayon_u / 2.0, s[1]], &etats),
            Some(2)
        );
        assert_eq!(
            coupe(ici, r, [s[0] + r.rayon_u * 1.5, s[1] + r.rayon_u], &etats),
            None
        );
        assert_eq!(sorte_de("capitale"), crate::structures::CAPITALE);
        assert_eq!(
            sorte_de("metropole:port_selene"),
            crate::structures::METROPOLE
        );
        assert_eq!(rang_vise(&cible(7)), Some(7));
        assert_eq!(rang_vise("1234-abcd"), None);
    }

    /// D829 : les Métropoles et la Capitale suivent les Superviseurs, plus solides.
    #[test]
    fn metropoles_et_capitale_se_sabotent_aussi() {
        let r = regles();
        let ici = donnees_de("teide");
        let liste = structures(ici);
        let n = ici.carte.superviseurs.len();
        assert_eq!(liste.len(), n + ici.carte.villes.len() + 1);
        assert_eq!(rang_de(ici, &cible(1)), Some(1));
        let ville = ici.carte.villes.keys().next().unwrap();
        assert_eq!(rang_de(ici, &metropole(ville)), Some(n));
        assert_eq!(rang_de(ici, CAPITALE), Some(liste.len() - 1));
        // D1112 : leur solidité vient du modèle commun ; chacune se prend comme cible à son niveau.
        let _ = r;
        let niveaux = crate::batiments_etat::Niveaux::new();
        let sorte = |rang| cible_infra(ici, &niveaux, rang).unwrap().sorte;
        assert_eq!(sorte(0), crate::structures::SUPERVISEUR);
        assert_eq!(sorte(n), crate::structures::METROPOLE);
        assert_eq!(sorte(liste.len() - 1), crate::structures::CAPITALE);
        assert_eq!(cible_infra(ici, &niveaux, 0).unwrap().niveau, 30); // D1401 : trois bâtiments sans la Douane.
    }
}

#[cfg(test)]
mod tests_d844 {
    use super::*;
    use crate::donnees::{donnees, donnees_de, PLANETES_OUVERTES};

    /// D1002, D1010 : la forêt dense de la saison cache au radar une flotte au sol qu'il verrait ailleurs ; une
    /// flotte qui vole au-dessus reste vue.
    #[test]
    fn la_foret_dense_cache_au_sol() {
        let ici = donnees();
        let r = &ici.flottes.combat.sabotage;
        let t = 1_800_000_000;
        let terrain = ici.terrain(t);
        let (mut cachees, mut ailleurs) = (0, 0);
        for cy in 0..300 {
            for cx in 0..480 {
                let p = [f64::from(cx) * 10.0 + 5.0, f64::from(cy) * 10.0 + 5.0];
                let rangs = couvrent(ici, r, p);
                if !rangs.iter().any(|&rang| voit(ici, rang, p, false)) {
                    continue;
                }
                if trajets::dans_la_foret(p, terrain) {
                    cachees += 1;
                    assert!(!detecte(ici, r, p, false, t, &[], &[]));
                    assert!(
                        rangs.iter().any(|&rang| voit(ici, rang, p, true))
                            == detecte(ici, r, p, true, t, &[], &[])
                    );
                } else if ailleurs < 50 {
                    ailleurs += 1;
                    assert!(detecte(ici, r, p, false, t, &[], &[]));
                }
            }
        }
        assert!(cachees > 100, "{cachees}");
        // Tout droit à travers un bois : jamais repérée tant qu'elle y reste.
        let bois = (0..480 * 300)
            .map(|i| {
                [
                    f64::from(i % 480) * 10.0 + 5.0,
                    f64::from(i / 480) * 10.0 + 5.0,
                ]
            })
            .find(|&p| trajets::dans_la_foret(p, terrain) && !couvrent(ici, r, p).is_empty())
            .unwrap();
        assert_eq!(
            reperage(ici, r, t, t + 600, 10, false, 1, &[], &[], |_| bois),
            None
        );
    }

    /// D326 : chaque Superviseur voit son pied, rien hors de son rayon, et le relief lui cache des cases au
    /// sol qu'il voit dans les airs (la flotte aérienne vole à 3 000 m).
    #[test]
    fn le_relief_masque_le_radar() {
        let r = &donnees().flottes.combat.sabotage;
        for planete in PLANETES_OUVERTES {
            let ici = donnees_de(planete);
            let (mut cache_sol, mut vu_air) = (0, 0);
            for (rang, &s) in ici.carte.superviseurs.iter().enumerate() {
                assert!(voit(ici, rang, s, false), "{planete} {rang}");
                assert!(!voit(ici, rang, [s[0] + r.rayon_u * 1.2, s[1]], true));
                for k in 0..200 {
                    let a = k as f64 * 0.0314;
                    for distance in [150.0, 300.0, 450.0] {
                        let p = [s[0] + distance * a.cos(), s[1] + distance * a.sin()];
                        if !voit(ici, rang, p, false) {
                            cache_sol += 1;
                            if voit(ici, rang, p, true) {
                                vu_air += 1;
                            }
                        }
                    }
                }
            }
            assert!(cache_sol > 0, "{planete} : le relief ne cache rien");
            assert!(
                vu_air > 0,
                "{planete} : rien de caché au sol n'est vu en l'air"
            );
        }
    }

    /// D844 : chaque Superviseur qui a la flotte en vue tire sa chance une fois ; à 100 %, le premier qui la
    /// voit la repère ; à 0 %, personne ; loin de tout Superviseur, elle passe inaperçue. Hors service, il ne
    /// voit rien.
    #[test]
    fn une_flotte_est_reperee_par_chance() {
        let ici = donnees_de("teide");
        let mut r = donnees().flottes.combat.sabotage.clone();
        let s = ici.carte.superviseurs[0];
        let depuis = [s[0] - 800.0, s[1]];
        let ou = |t: i64| [depuis[0] + t as f64, depuis[1]];
        r.reperage_pct = 100.0;
        let t = reperage(ici, &r, 0, 1600, 10, true, 1, &[], &[], ou).expect("repérée");
        assert!(couvrent(ici, &r, ou(t))
            .into_iter()
            .any(|rang| voit(ici, rang, ou(t), true)));
        let en_panne = vec![
            EtatSuperviseur {
                pct: 0.0,
                infeste: true,
            };
            ici.carte.superviseurs.len()
        ];
        assert_eq!(
            reperage(ici, &r, 0, 1600, 10, true, 1, &en_panne, &[], ou),
            None
        );
        r.reperage_pct = 0.0;
        assert_eq!(reperage(ici, &r, 0, 1600, 10, true, 1, &[], &[], ou), None);
        // À 50 % : la même graine donne toujours le même passage ; selon les graines, une partie passe.
        r.reperage_pct = 50.0;
        let fois = |g| reperage(ici, &r, 0, 1600, 10, true, g, &[], &[], ou);
        assert_eq!(fois(7), fois(7));
        let reperees = (0..200).filter(|&g| fois(g).is_some()).count();
        assert!((40..200).contains(&reperees), "{reperees} sur 200");
        // Les Superviseurs que la route d'une zone des étrangers croise.
        assert!(en_vue(ici, &r, s, s, true) >= 1);
    }

    /// D936 : le Radar part du niveau 10 (15 %), chaque projet de la région lui ajoute 10 niveaux, jusqu'au niveau 100
    /// (85 %, jamais 100 %) ; chaque Superviseur tire avec le Radar de sa région.
    #[test]
    fn la_chance_de_reperage_suit_le_radar_de_la_region() {
        let d = crate::donnees::donnees();
        let r = &d.flottes.combat.sabotage;
        assert_eq!(r.niveau_radar(0), 10);
        assert_eq!(r.niveau_radar(3), 40);
        assert_eq!(r.niveau_radar(50), 100);
        assert_eq!(r.chance_reperage(10), 15.0);
        assert!((r.chance_reperage(100) - 85.0).abs() < 1e-9);
        assert!(r.chance_reperage(55) > r.chance_reperage(20));
        assert_eq!(r.chance_reperage(1000), r.chance_reperage(100));
        assert_eq!(r.au_niveau(2).reperage_pct, r.chance_reperage(30));
        // Deux projets dans la région du Superviseur 0 : lui seul (et ceux de sa région) en profitent.
        let ici = donnees_de("teide");
        let region = crate::regions::du_superviseur(ici, 0).unwrap();
        let niveaux: crate::batiments_etat::Niveaux =
            [(crate::regions::cle(crate::chantiers::RADAR, &region), 2)].into();
        let rr = r.par_region(ici, &niveaux);
        assert_eq!(rr.chance_de(0), r.chance_reperage(30));
        for k in 1..ici.carte.superviseurs.len() {
            let meme = crate::regions::du_superviseur(ici, k).as_deref() == Some(region.as_str());
            let attendu = if meme { 30 } else { 10 };
            assert_eq!(rr.chance_de(k), r.chance_reperage(attendu), "{k}");
        }
    }
}

#[cfg(test)]
mod tests_d1160 {
    use super::*;
    use crate::donnees::donnees;

    /// D1160, D1167 : un Superviseur se répare seul, 100 % en 24 h ; les robots de son Chantier posent en plus les plaques de
    /// sa gare, `plaques_par_pct` par point, au plus leur vitesse ; sans plaques, ils ne font rien. Une Métropole se répare
    /// seule de même (ses Remparts l'accélèrent).
    #[test]
    fn un_superviseur_se_repare_seul_et_ses_robots_posent_ses_plaques() {
        let d = donnees();
        let r = crate::batiments_etat::regles_superviseurs(d, &Default::default(), "nulle_part");
        assert!(r.plaques_par_pct > 0.0);
        let coups = vec![Coup {
            instant: 0,
            degats_pct: 50.0,
        }];
        let seul = etat(&r, &coups, 6 * 3600).pct;
        assert!(
            (seul - (50.0 + 6.0 * r.reparation_pct_h)).abs() < 1e-6,
            "{seul}"
        );
        let robots = 2.0 * d.front.chantier.robot_pct_h;
        let (soins, posees) = soigner(&r, &coups, (0, 6 * 3600), 0.0, robots);
        assert!(soins.is_empty() && posees == 0.0);
        // Avec 20 points de plaques : 20 points de plus, au plus vite de ses robots.
        let plaques = 20.0 * r.plaques_par_pct;
        let (soins, posees) = soigner(&r, &coups, (0, 6 * 3600), plaques, robots);
        assert!((posees - plaques).abs() < 1e-9);
        let mut tous = coups.clone();
        tous.extend(soins.iter().copied());
        assert!((etat(&r, &tous, 6 * 3600).pct - (seul + 20.0)).abs() < 1e-6);
        let premiere_heure: f64 = soins
            .iter()
            .filter(|c| c.instant <= 3600)
            .filter_map(Coup::soin_pct)
            .sum();
        assert!(premiere_heure <= robots + 1e-9, "{premiere_heure}");
        // Un soin n'est pas une désinfection, et l'inverse.
        assert!(!Coup::soin(1, 5.0).desinfecte() && Coup::desinfection(1).soin_pct().is_none());
        // La Capitale et les Métropoles : seules aussi.
        let rang = d.carte.superviseurs.len();
        let rm = crate::batiments_etat::regles_structure(d, &Default::default(), rang);
        assert!(etat(&rm, &coups, 2 * 3600).pct > 50.0);
    }
}
