//! `simuler --soiree 4 --vrai` : les joueurs de `soiree.toml` sur le VRAI serveur (`crates/serveur/examples/banc_soiree.rs`), ensemble, sur
//! la même base de données. Chacun crée son compte, fait la prise en main, puis joue ; chaque geste est une vraie demande HTTP.
//!
//! Comme l'interface, le joueur fait avancer sa base chez lui avec le moteur et n'interroge le serveur que pour agir ; un geste que
//! le moteur refuse déjà n'est pas envoyé. Quand le serveur ne répond pas comme le moteur, c'est noté (`ecarts`).
//!
//! Une seule horloge pour tous (`heure.c`) : c'est toujours le joueur le plus en retard qui parle, puis l'heure passe au suivant.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::sync::{Condvar, Mutex, OnceLock};
use std::time::Duration;

use moteur::actions::{jouer_avec, prise_en_main_par, Action, Refus};
use moteur::donnees::Donnees;
use moteur::etat::EtatBase;
use moteur::journal::Evenement;
use moteur::temps::avancer_avec;
use moteur::types::IdBatiment;
use serde_json::{json, Value};

use crate::joueur::{Joueur, Tentatives};
use crate::mesure::{nom_geste, Suivi};
use crate::profils::Profil;

/// BANC_PORT : pour deux bancs côte à côte.
fn serveur() -> String {
    let port = std::env::var("BANC_PORT").unwrap_or_else(|_| "8099".into());
    format!("127.0.0.1:{port}")
}
const MDP: &str = "un-bon-mot-de-passe";

/// L'horloge commune : où en est chaque joueur.
struct Horloge {
    temps: Mutex<Vec<i64>>,
    tour: Condvar,
    fichier: Mutex<std::fs::File>,
}

static HORLOGE: OnceLock<Horloge> = OnceLock::new();

#[repr(C)]
struct Timespec {
    s: i64,
    ns: i64,
}

extern "C" {
    fn clock_gettime(horloge: i32, t: *mut Timespec) -> i32;
}

fn monotone_us() -> i64 {
    let mut t = Timespec { s: 0, ns: 0 };
    // SAFETY : `t` est un `timespec` valide ; 1 = CLOCK_MONOTONIC (Linux 64 bits, le seul système du banc).
    unsafe { clock_gettime(1, &mut t) };
    t.s * 1_000_000 + t.ns / 1000
}

impl Horloge {
    /// Attend que tous les autres aient dépassé `t`, puis met l'heure du serveur à `t`.
    fn attendre(&self, rang: usize, t: i64) {
        use std::os::unix::fs::FileExt;
        let mut temps = self.temps.lock().expect("horloge");
        temps[rang] = temps[rang].max(t);
        let t = temps[rang];
        self.tour.notify_all();
        while temps
            .iter()
            .enumerate()
            .any(|(i, x)| i != rang && (*x, i) < (t, rang))
        {
            temps = self.tour.wait(temps).expect("horloge");
        }
        let mut octets = [0u8; 16];
        octets[..8].copy_from_slice(&(t * 1_000_000).to_le_bytes());
        octets[8..].copy_from_slice(&monotone_us().to_le_bytes());
        self.fichier
            .lock()
            .expect("heure")
            .write_all_at(&octets, 0)
            .expect("heure");
    }

    fn finir(&self, rang: usize) {
        self.temps.lock().expect("horloge")[rang] = i64::MAX;
        self.tour.notify_all();
    }
}

/// Un joueur parti (même sur une erreur) n'arrête pas les autres.
struct Place(usize);

impl Drop for Place {
    fn drop(&mut self) {
        if let Some(h) = HORLOGE.get() {
            h.finir(self.0);
        }
    }
}

/// Une connexion au serveur, et ce qui s'y est passé.
struct Client {
    rang: usize,
    cookie: Option<String>,
    flux: Option<BufReader<TcpStream>>,
    t: i64,
    demandes: u32,
    trop: u32,
    /// Le vrai temps (ms) passé à attendre les réponses, et la plus longue.
    attente_ms: f64,
    pire_ms: f64,
    /// Réponses inattendues : « geste : moteur → serveur ».
    ecarts: BTreeMap<String, (u32, String)>,
    /// Première fois (secondes) de chaque étape.
    etapes: BTreeMap<String, i64>,
    vol: Vol,
    suivi: Releve,
}

/// Ce qu'on relève de sa base, à chaque lecture.
#[derive(Default)]
struct Releve {
    debut: i64,
    mesure: i64,
    serie: Vec<Value>,
    vu: i64,
    journal: BTreeMap<String, u32>,
}

/// Quand il met de côté pour un vaisseau qui vole.
#[derive(Default, Clone, Copy, PartialEq, Debug)]
enum Quand {
    /// Dès la fin de la prise en main, avec l'argent du départ.
    DEntree,
    /// Dans l'ordre de Preda : Buggy armé et première attaque repoussée d'abord.
    DansLOrdre,
    /// Une fois Major (le grade qu'il faut pour piller).
    #[default]
    UneFoisMajor,
}

#[derive(Default)]
struct Vol {
    quand: Quand,
    reserve: Option<i64>,
    issue: Vec<String>,
    raids: u32,
    prochain: i64,
}

thread_local! {
    static MOI: RefCell<Option<Client>> = const { RefCell::new(None) };
}

pub fn actif() -> bool {
    MOI.with_borrow(Option::is_some)
}

fn moi<T>(f: impl FnOnce(&mut Client) -> T) -> T {
    MOI.with_borrow_mut(|c| f(c.as_mut().expect("client")))
}

impl Client {
    fn nouveau(rang: usize) -> Client {
        Client {
            rang,
            cookie: None,
            flux: None,
            t: 0,
            demandes: 0,
            trop: 0,
            attente_ms: 0.0,
            pire_ms: 0.0,
            ecarts: BTreeMap::new(),
            etapes: BTreeMap::new(),
            vol: Vol::default(),
            suivi: Releve::default(),
        }
    }

    fn echange(
        &mut self,
        methode: &str,
        chemin: &str,
        corps: Option<&str>,
    ) -> std::io::Result<(u16, String)> {
        if self.flux.is_none() {
            let flux = TcpStream::connect(serveur())?;
            flux.set_nodelay(true)?;
            flux.set_read_timeout(Some(Duration::from_secs(60)))?;
            self.flux = Some(BufReader::new(flux));
        }
        let flux = self.flux.as_mut().expect("flux");
        let corps = corps.unwrap_or("");
        let cookie = self
            .cookie
            .as_ref()
            .map_or(String::new(), |c| format!("cookie: {c}\r\n"));
        // Chacun chez soi : une adresse par joueur, comme derrière Cloudflare.
        let demande = format!(
            "{methode} {chemin} HTTP/1.1\r\nhost: localhost\r\ncf-connecting-ip: 10.0.0.{}\r\n{cookie}content-type: application/json\r\ncontent-length: {}\r\n\r\n{corps}",
            self.rang + 1,
            corps.len()
        );
        flux.get_mut().write_all(demande.as_bytes())?;
        let mut ligne = String::new();
        if flux.read_line(&mut ligne)? == 0 {
            return Err(std::io::ErrorKind::UnexpectedEof.into());
        }
        let statut = ligne
            .split(' ')
            .nth(1)
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        let (mut longueur, mut morceaux) = (0usize, false);
        loop {
            ligne.clear();
            flux.read_line(&mut ligne)?;
            let l = ligne.trim_end();
            if l.is_empty() {
                break;
            }
            let (nom, valeur) = l.split_once(':').unwrap_or((l, ""));
            let valeur = valeur.trim();
            match nom.to_ascii_lowercase().as_str() {
                "content-length" => longueur = valeur.parse().unwrap_or(0),
                "transfer-encoding" => morceaux = valeur == "chunked",
                "set-cookie" => {
                    self.cookie = valeur.split(';').next().map(str::to_string);
                }
                _ => {}
            }
        }
        let mut octets = vec![0; longueur];
        flux.read_exact(&mut octets)?;
        while morceaux {
            ligne.clear();
            flux.read_line(&mut ligne)?;
            let n = usize::from_str_radix(ligne.trim(), 16).unwrap_or(0);
            let mut morceau = vec![0; n + 2];
            flux.read_exact(&mut morceau)?;
            octets.extend_from_slice(&morceau[..n]);
            morceaux = n > 0;
        }
        Ok((statut, String::from_utf8_lossy(&octets).into_owned()))
    }

    /// Une demande au serveur, à l'heure `t`. La limite d'abus compte en vrai temps, or le banc va plus vite : on attend.
    fn demander(
        &mut self,
        methode: &str,
        chemin: &str,
        corps: Option<Value>,
        t: i64,
    ) -> (u16, Value) {
        self.t = self.t.max(t);
        HORLOGE.get().expect("horloge").attendre(self.rang, self.t);
        let corps = corps.map(|c| c.to_string());
        loop {
            self.demandes += 1;
            let debut = std::time::Instant::now();
            let rendu = self.echange(methode, chemin, corps.as_deref());
            let ms = debut.elapsed().as_secs_f64() * 1000.0;
            self.attente_ms += ms;
            self.pire_ms = self.pire_ms.max(ms);
            let (statut, texte) = rendu.unwrap_or_else(|e| {
                crate::arreter(&format!("{methode} {chemin} : serveur injoignable ({e})"))
            });
            if statut == 429 {
                self.trop += 1;
                std::thread::sleep(Duration::from_secs(2));
                continue;
            }
            return (
                statut,
                serde_json::from_str(&texte).unwrap_or(Value::String(texte)),
            );
        }
    }

    fn etape(&mut self, quoi: impl Into<String>, t: i64) {
        self.etapes.entry(quoi.into()).or_insert(t);
    }

    fn ecart(&mut self, quoi: String, exemple: impl FnOnce() -> String) {
        let e = self.ecarts.entry(quoi).or_insert_with(|| (0, exemple()));
        e.0 += 1;
    }
}

fn lire_reponse(v: &mut Value) -> Option<EtatBase> {
    serde_json::from_value(v.get_mut("etat")?.take()).ok()
}

/// L'état tel que le serveur le donne à l'interface.
pub fn relire(etat: &mut EtatBase, t: i64) {
    if !actif() {
        return;
    }
    let (statut, mut v) = moi(|c| c.demander("GET", "/api/base", None, t));
    match lire_reponse(&mut v) {
        Some(e) if statut == 200 => *etat = e,
        _ => crate::arreter(&format!("GET /api/base : {statut} {v}")),
    }
    journal(etat);
    moi(|c| {
        if etat.tutoriel >= moteur::etat::TUTO_LIBRE
            && moteur::vue::grade(etat) == moteur::vue::Grade::Major
        {
            c.etape("major", t);
        }
        while c.suivi.mesure <= t {
            let min = (c.suivi.mesure - c.suivi.debut) / 60;
            c.suivi.serie.push(
                json!({ "min": min, "tx": etat.tx, "niveau": etat.niveau_base(),
                "points": moteur::vue::points(etat), "ventes": etat.ventes_tx.round() }),
            );
            c.suivi.mesure += 1800;
        }
    });
}

/// Une étape franchie, notée à sa première fois.
pub fn etape(nom: &str, t: i64) {
    if actif() {
        moi(|c| c.etape(nom.to_string(), t));
    }
}

/// Les butins de la planète déjà ramassés : l'interface ne les montre plus.
pub fn butins_pris(t: i64) -> Vec<String> {
    if !actif() {
        return Vec::new();
    }
    let (_, v) = moi(|c| c.demander("GET", "/api/voisins", None, t));
    serde_json::from_value(v["butins_pris"].clone()).unwrap_or_default()
}

/// L'aperçu de la dose, que l'interface montre avant de partir : le nid a-t-il de quoi répondre ?
pub fn nid_pret(t: i64) -> bool {
    if !actif() {
        return true;
    }
    let (_, v) = moi(|c| c.demander("GET", "/api/toxine", None, t));
    let pret = v["apercu"].is_object();
    moi(|c| c.etape(if pret { "nid_pret" } else { "nid_vide" }, t));
    pret
}

fn refus_de(v: &Value) -> Refus {
    serde_json::from_value(v["erreur"].clone()).unwrap_or(Refus::DemandeInvalide)
}

/// Un geste : le moteur seul hors du banc ; sinon le moteur d'abord (l'interface grise ses boutons), puis le serveur.
pub fn jouer(d: &Donnees, etat: &mut EtatBase, action: &Action, t: i64) -> Result<(), Refus> {
    if !actif() {
        return jouer_avec(d, etat, action, t);
    }
    let mut chez_lui = etat.clone();
    jouer_avec(d, &mut chez_lui, action, t)?;
    let (statut, mut v) = moi(|c| {
        c.demander(
            "POST",
            "/api/base/action",
            Some(serde_json::to_value(action).expect("action")),
            t,
        )
    });
    let nom = nom_geste(action);
    if statut != 200 {
        moi(|c| {
            c.ecart(
                format!("{nom} : accepté chez lui, {statut} {}", v["erreur"]),
                || format!("{action:?}"),
            );
        });
        let refus = refus_de(&v);
        relire(etat, t);
        return Err(refus);
    }
    let Some(neuf) = lire_reponse(&mut v) else {
        crate::arreter(&format!("{nom} : réponse illisible"));
    };
    if neuf.tx != chez_lui.tx {
        moi(|c| {
            c.ecart(format!("{nom} : TX différents"), || {
                format!(
                    "{action:?} : {} chez lui, {} au serveur",
                    chez_lui.tx, neuf.tx
                )
            });
        });
    }
    *etat = neuf;
    noter(action, etat, t);
    Ok(())
}

/// Les étapes du début de partie demandées par Preda, à leur première fois.
fn noter(action: &Action, etat: &EtatBase, t: i64) {
    let etape = match action {
        _ if etat.tutoriel < moteur::etat::TUTO_LIBRE => return,
        Action::MonterEquipement { objet, .. } => format!("monte:{objet}"),
        Action::RecupererInteret { .. } => "trouvaille".into(),
        Action::Vendre { objet, .. } => format!("vend:{objet}"),
        Action::VendreLot { .. } => "vend:lot".into(),
        Action::Ameliorer { .. } => "amelioration".into(),
        Action::Acheter { objet, .. } => format!("achat:{objet}"),
        Action::PoserTourelle { .. } => "tourelle".into(),
        Action::Sauter { .. } => "saut".into(),
        _ => return,
    };
    moi(|c| c.etape(etape, t));
}

/// Le butin d'un événement public, le premier arrivé l'emporte.
pub fn butin(etat: &mut EtatBase, id: &str, t: i64) -> Result<bool, Refus> {
    let (statut, mut v) = moi(|c| {
        c.demander(
            "POST",
            "/api/butin/recuperer",
            Some(json!({ "id": id, "flotte": 0 })),
            t,
        )
    });
    let bandits = id.contains("bandits");
    if statut != 200 {
        moi(|c| c.ecart(format!("butin : {statut} {}", v["erreur"]), || id.into()));
        return Err(refus_de(&v));
    }
    let avant: f64 = etat.flottes[0].vaisseaux.iter().map(|v| v.degats_pct).sum();
    let avant_kg: f64 = etat.flottes[0].soute.values().sum();
    *etat = lire_reponse(&mut v).ok_or(Refus::DemandeInvalide)?;
    let apres: f64 = etat
        .flottes
        .first()
        .map_or(999.0, |f| f.vaisseaux.iter().map(|v| v.degats_pct).sum());
    let apres_kg: f64 = etat.flottes.first().map_or(0.0, |f| f.soute.values().sum());
    // Un combat perdu : des dégâts, et rien de plus en soute.
    let pris = !(apres > avant && apres_kg <= avant_kg);
    moi(|c| {
        if bandits || apres > avant {
            c.etape(if pris { "camp_gagne" } else { "camp_perdu" }, t);
        }
    });
    Ok(pris)
}

/// Les pièces d'un Chasseur prêt à sauter, dans l'ordre où elles se montent.
const CHASSEUR: [(&str, f64, f64); 11] = [
    ("chasseur", 1.0, 3000.0),
    ("veh_turbine", 1.0, 900.0),
    ("veh_poste", 1.0, 400.0),
    ("veh_generateur", 1.0, 400.0),
    ("veh_quai", 1.0, 200.0),
    ("veh_cuve", 1.0, 200.0),
    ("moteur_z8", 1.0, 1200.0),
    ("ia_bord", 1.0, 400.0),
    ("cellule_energie", 3.0, 150.0),
    ("veh_combat", 1.0, 800.0),
    ("tourelle_percante_1", 1.0, 800.0),
];
const LUI: usize = 1;

/// Le premier saut : une fois son Buggy armé et la première vague passée, il met de côté pour un Chasseur (le Buggy ne vole pas),
/// le monte, fait le plein, saute, cherche une colonie à piller et rentre.
pub(crate) fn preparer_le_saut(
    joueur: &mut Joueur,
    j: &mut Tentatives,
    etat: &mut EtatBase,
    t: i64,
) {
    if !actif() {
        return;
    }
    if en_voyage(j, etat, t) {
        return;
    }
    // D1871 : son Chasseur vient de la quête ; il ne l'achète pas en double.
    if moteur::quetes::etape(j.d, etat).is_some_and(|e| e.saute.is_empty()) {
        return;
    }
    let vague = etat
        .journal
        .iter()
        .any(|m| matches!(m.quoi, Evenement::Vague { .. }));
    let buggy_arme = etat.flottes.first().is_some_and(|f| {
        f.vaisseaux
            .first()
            .is_some_and(|v| v.contenus.get("veh_combat").is_some_and(|c| !c.is_empty()))
    });
    if moi(|c| c.vol.reserve.is_none()) {
        let major = moteur::vue::grade(etat) == moteur::vue::Grade::Major;
        if !match moi(|c| c.vol.quand) {
            Quand::DEntree => true,
            Quand::DansLOrdre => vague && buggy_arme,
            Quand::UneFoisMajor => major,
        } {
            return;
        }
        moi(|c| c.vol.reserve = Some(joueur.profil.reserve_tx));
    }
    monter(j, etat, t);
    let ordinaire = moi(|c| c.vol.reserve).unwrap_or(0);
    let presse = moi(|c| c.vol.quand) == Quand::DEntree;
    loop {
        let mut reste = CHASSEUR
            .iter()
            .map(|(o, n, prix)| (*o, (n - avoir(etat, o)).max(0.0), *prix))
            .filter(|(_, n, _)| *n > 1e-9);
        let Some((objet, quantite, prix)) = reste.next() else {
            break;
        };
        // Pressé, il met de côté pour tout ; sinon pour la pièce suivante, et le reste continue d'aller à sa base.
        let suite: f64 = reste.map(|(_, n, prix)| n * prix).sum();
        let cout = quantite * prix;
        joueur.profil.reserve_tx = (cout + if presse { suite } else { 0.0 }) as i64 + 50;
        let acheter = Action::Acheter {
            objet: objet.into(),
            quantite,
            ville: None,
        };
        if (etat.tx as f64) < cout || !j.essai(etat, &acheter, t, true) {
            return;
        }
    }
    joueur.profil.reserve_tx = ordinaire;
    decoller(j, etat, t);
}

/// Combien il en a, en route, au hangar, en soute ou monté sur le Chasseur.
fn avoir(etat: &EtatBase, objet: &str) -> f64 {
    let route: f64 = etat
        .commandes
        .iter()
        .flat_map(|c| c.articles())
        .filter(|(o, _)| *o == objet)
        .map(|(_, q)| q)
        .sum();
    let hangar = etat.hangar.iter().filter(|v| v.modele == objet).count() as f64;
    let flotte = etat.flottes.get(LUI).map_or(0.0, |f| {
        f.soute.get(objet).copied().unwrap_or(0.0)
            + f.vaisseaux
                .iter()
                .map(|v| {
                    f64::from(u8::from(v.modele == objet))
                        + v.equipements.iter().filter(|e| *e == objet).count() as f64
                        + v.contenus
                            .values()
                            .filter_map(|c| c.get(objet))
                            .sum::<f64>()
                })
                .sum::<f64>()
    });
    etat.stock(objet) + route + hangar + flotte
}

fn monter(j: &mut Tentatives, etat: &mut EtatBase, t: i64) {
    if etat.stock("chasseur") >= 1.0 {
        let objet = "chasseur".into();
        j.essai(etat, &Action::ActiverVaisseau { objet }, t, true);
    }
    if etat.flottes.get(LUI).is_none_or(|f| f.vaisseaux.is_empty()) {
        if let Some(position) = etat.hangar.iter().position(|v| v.modele == "chasseur") {
            let former = Action::FormerFlotte {
                flotte: LUI,
                position,
            };
            j.essai(etat, &former, t, true);
        }
    }
    if etat.flottes.get(LUI).is_none_or(|f| f.vaisseaux.is_empty()) {
        return;
    }
    // Dans l'ordre, et rien avant que ce qui précède soit monté : les pièces de son Buggy restent au Buggy.
    for (objet, n, _) in &CHASSEUR[1..] {
        let v = &etat.flottes[LUI].vaisseaux[0];
        let montes = v.equipements.iter().filter(|e| e == objet).count() as f64
            + v.contenus
                .values()
                .filter_map(|c| c.get(*objet))
                .sum::<f64>();
        for _ in montes.round() as usize..*n as usize {
            let en_soute = etat.flottes[LUI]
                .soute
                .get(*objet)
                .is_some_and(|q| *q >= 1.0);
            let charger = Action::ChargerSoute {
                flotte: LUI,
                objet: (*objet).into(),
                quantite: 1.0,
                position: None,
            };
            let monter = Action::MonterEquipement {
                flotte: LUI,
                position: 0,
                objet: (*objet).into(),
            };
            if !en_soute && (etat.stock(objet) < 1.0 || !j.essai(etat, &charger, t, true)) {
                return;
            }
            if !j.essai(etat, &monter, t, true) {
                return;
            }
        }
    }
}

fn autre_planete(etat: &EtatBase) -> &'static Donnees {
    moteur::donnees::donnees_de(if etat.donnees().planete == "teide" {
        "aliare"
    } else {
        "teide"
    })
}

fn decoller(j: &mut Tentatives, etat: &mut EtatBase, t: i64) {
    let d = j.d;
    if moi(|c| t < c.vol.prochain) || etat.flottes.get(LUI).is_none_or(|f| f.vaisseaux.is_empty()) {
        return;
    }
    // Une pièce encore en route : il attend.
    if etat.flottes[LUI].depart_possible(d).is_err() {
        return;
    }
    moi(|c| c.etape("chasseur_pret", t));
    let munitions = etat.flottes[LUI]
        .soute
        .get("munitions_percante")
        .copied()
        .unwrap_or(0.0);
    if munitions < 20.0 && etat.stock("munitions_percante") >= 1.0 {
        let charger = Action::ChargerSoute {
            flotte: LUI,
            objet: "munitions_percante".into(),
            quantite: etat.stock("munitions_percante").floor().min(20.0),
            position: None,
        };
        j.essai(etat, &charger, t, true);
    }
    j.essai(etat, &Action::RemplirReservoir { flotte: LUI }, t, false);
    let sauter = Action::Sauter {
        flotte: LUI,
        ville: autre_planete(etat).ville_proche().id.clone(),
        zone: None,
    };
    let essai = jouer_avec(d, &mut etat.clone(), &sauter, t);
    if essai == Err(Refus::CarburantInsuffisant) {
        moi(|c| c.etape("attend_carburant", t));
        let acheter = Action::Acheter {
            objet: "carburant".into(),
            quantite: 300.0,
            ville: None,
        };
        if etat.stock("carburant") < 300.0 && !etat.commandes.iter().any(|c| c.objet == "carburant")
        {
            j.essai(etat, &acheter, t, true);
        }
        return;
    }
    if j.essai(etat, &sauter, t, true) {
        let s = etat.flottes[LUI].saut.clone();
        moi(|c| {
            c.vol.issue.push(s.map_or(String::new(), |s| {
                format!("parti, {} min", (s.arrivee - t) / 60)
            }));
        });
    } else if let Err(r) = essai {
        moi(|c| c.vol.issue.push(format!("saut refusé : {r:?}")));
        moi(|c| c.vol.prochain = t + 1800);
    }
}

/// En saut, en raid ou en escale : vrai tant que le Chasseur n'est pas à la base.
fn en_voyage(j: &mut Tentatives, etat: &mut EtatBase, t: i64) -> bool {
    let Some(f) = etat.flottes.get(LUI) else {
        return false;
    };
    if f.saut.is_none() {
        return false;
    }
    if f.escale(t).is_none() {
        return true;
    }
    let la_bas = autre_planete(etat);
    moi(|c| c.etape("arrive_sur_l_autre_planete", t));
    let (_, v) = moi(|c| c.demander("GET", &format!("/api/colonies/{}", la_bas.planete), None, t));
    let mut abris: BTreeMap<String, u32> = BTreeMap::new();
    let colonies = v["colonies"].as_array().cloned().unwrap_or_default();
    for c in &colonies {
        *abris
            .entry(c["abri"].as_str().unwrap_or("aucun").into())
            .or_default() += 1;
    }
    let deja = moi(|c| c.etapes.contains_key("raid_parti") && c.vol.prochain == i64::MAX);
    // La première colonie sans abri ; sinon la première venue, pour entendre le refus du serveur.
    let cible = colonies
        .iter()
        .find(|c| c["abri"].is_null())
        .or(colonies.first())
        .and_then(|c| c["nom"].as_str())
        .map(str::to_string);
    if let (Some(cible), false) = (cible, deja) {
        let (statut, mut r) = moi(|c| {
            c.demander(
                "POST",
                "/api/raid",
                Some(json!({ "flotte": LUI, "base": cible })),
                t,
            )
        });
        if statut == 200 {
            if let Some(e) = lire_reponse(&mut r) {
                *etat = e;
            }
            moi(|c| {
                c.etape("raid_parti", t);
                c.vol.prochain = i64::MAX;
                c.vol.raids += 1;
                c.vol.issue.push(format!("raid contre {cible}"));
            });
            return true;
        }
        moi(|c| {
            c.etape("raid_refuse", t);
            c.vol
                .issue
                .push(format!("raid refusé : {} (abris {abris:?})", r["erreur"]));
        });
    }
    moi(|c| c.vol.prochain = t + 3600);
    let rentrer = Action::RentrerSaut { flotte: LUI };
    if let Err(r) = jouer_avec(j.d, &mut etat.clone(), &rentrer, t) {
        moi(|c| c.vol.issue.push(format!("retour refusé : {r:?}")));
    }
    if j.essai(etat, &rentrer, t, true) {
        moi(|c| c.etape("rentre", t));
    }
    true
}

fn journal(etat: &EtatBase) {
    let vu = moi(|c| c.suivi.vu);
    let mut dernier = vu;
    for m in etat.journal.iter().filter(|m| m.instant > vu) {
        dernier = dernier.max(m.instant);
        let quoi = match &m.quoi {
            Evenement::Vague { repoussee, .. } => {
                if *repoussee {
                    "vague_repoussee"
                } else {
                    "vague_perdue"
                }
            }
            Evenement::RaidSubi { .. } => "raid_subi",
            Evenement::RaidMene { .. } => "raid_mene",
            Evenement::RaidAnnule { .. } => "raid_annule",
            Evenement::RaidRepousse { .. } => "raid_repousse",
            Evenement::RaidIntercepte { .. } => "raid_intercepte",
            _ => continue,
        };
        moi(|c| {
            *c.suivi.journal.entry(quoi.into()).or_default() += 1;
            c.etape(quoi, m.instant);
        });
        if quoi.starts_with("raid") {
            moi(|c| {
                c.vol
                    .issue
                    .push(format!("{:?}", m.quoi).chars().take(600).collect())
            });
        }
    }
    moi(|c| c.suivi.vu = dernier);
}

fn inscrire(c: &mut Client, planete: &str, t: i64) {
    let n = c.rang + 1;
    let email = format!("colon{n:02}@exemple.fr");
    let corps = json!({ "email": email, "pseudo": format!("Colon{n:02}"), "mot_de_passe": MDP, "planete": planete });
    let (s, v) = c.demander("POST", "/api/inscription", Some(corps), t);
    if s != 200 {
        crate::arreter(&format!("inscription : {s} {v}"));
    }
    let (_, jeton) = c.demander("GET", &format!("/banc/mail/{email}"), None, t);
    // Un jeton tout en chiffres se lirait comme un nombre : on garde le texte.
    let jeton = jeton.as_str().map_or(jeton.to_string(), str::to_string);
    let (s, v) = c.demander(
        "POST",
        "/api/confirmation",
        Some(json!({ "jeton": jeton })),
        t,
    );
    if s != 200 || c.cookie.is_none() {
        crate::arreter(&format!("confirmation : {s} {v}"));
    }
}

fn une_partie(
    d: &Donnees,
    planete: &str,
    profil: &Profil,
    rang: usize,
    debut: i64,
    heures: f64,
) -> Value {
    let _place = Place(rang);
    let mut client = Client::nouveau(rang);
    inscrire(&mut client, planete, debut);
    // Trois façons de viser le premier saut, à parts égales.
    client.vol.quand = [Quand::DEntree, Quand::DansLOrdre, Quand::UneFoisMajor][rang % 3];
    client.suivi.debut = debut;
    client.suivi.mesure = debut + 1800;
    MOI.set(Some(client));
    let arrivee = debut + 60 + (profil.retard_min * 60.0) as i64;
    let fin = debut + (heures * 3600.0) as i64;
    let mut etat = EtatBase::arrivee_avec(d, arrivee);
    relire(&mut etat, arrivee);
    let fin_tuto = prise_en_main_par(&mut etat, arrivee, profil.depart, &mut |e, a, t| {
        jouer(d, e, a, t)
    })
    .and_then(|t| jouer(d, &mut etat, &Action::PasserTutoriel, t).map(|()| t))
    .unwrap_or_else(|r| crate::arreter(&format!("prise en main de {} : {r:?}", profil.nom)));
    // Le début de partie que Preda décrit (26/12) : tous sortent avec Savanah et tous défendent leur Périmètre.
    let mut profil = profil.clone();
    profil.explore = true;
    profil.defense = true;
    let mut joueur = Joueur::nouveau(profil.clone(), rang as u64);
    joueur.tour_min = Some(profil.pause_min);
    let mut suivi = Suivi::nouveau();
    let mut t = fin_tuto;
    while t < fin {
        let apres = joueur.jouer(d, &mut etat, t, &mut suivi);
        suivi.mesurer(d, &etat, apres, debut, true);
        t = apres + (profil.pause_min * 60.0) as i64;
    }
    relire(&mut etat, t.max(fin));
    avancer_avec(d, &mut etat, t.max(fin));
    let c = MOI.take().expect("client");
    let premieres: BTreeMap<String, i64> = joueur
        .premieres
        .iter()
        .map(|(k, x)| ((*k).to_string(), *x))
        .chain(c.etapes)
        .map(|(k, x)| (k, (x - arrivee) / 60))
        .collect();
    json!({
        "nom": profil.nom, "planete": planete, "vise_le_saut": format!("{:?}", c.vol.quand),
        "prise_en_main_min": (fin_tuto - arrivee) as f64 / 60.0,
        "tx": etat.tx, "niveau": etat.niveau_base(), "points": moteur::vue::points(&etat),
        "commandement": etat.niveau(IdBatiment::Commandement),
        "robots": etat.foreuse.robots.len(), "tourelles": etat.tourelles, "ventes": etat.ventes_tx.round(),
        "trouvailles": joueur.trouvailles, "evenements": joueur.evenements, "camps": joueur.camps,
        "journal": c.suivi.journal, "etapes_min": premieres, "vol": c.vol.issue, "raids": c.vol.raids,
        "refus": suivi.refus, "blocages": suivi.blocages, "gestes": suivi.gestes, "serie": c.suivi.serie,
        "demandes": c.demandes, "trop_de_demandes": c.trop, "reponse_ms": c.attente_ms / f64::from(c.demandes.max(1)),
        "pire_reponse_ms": c.pire_ms, "ecarts": c.ecarts,
    })
}

/// Les tâches de fond du serveur, à l'heure du banc.
fn fond(rang: usize, debut: i64, fin: i64) -> Vec<String> {
    let _place = Place(rang);
    let mut c = Client::nouveau(rang);
    let mut erreurs = Vec::new();
    let mut t = debut;
    while t < fin {
        for s in [15, 60, 600, 3600] {
            if (t - debut) % s == 0 {
                let (statut, v) = c.demander("POST", &format!("/banc/tic/{s}"), None, t);
                let dit = v.as_str().unwrap_or("");
                if statut != 200 || !dit.is_empty() {
                    erreurs.push(format!("{} min, {s} s : {statut} {dit}", (t - debut) / 60));
                }
            }
        }
        t += 15;
    }
    erreurs
}

pub fn lancer(
    planetes: &BTreeMap<String, Donnees>,
    defaut: &str,
    profils: &[Profil],
    heures: f64,
    sortie: &Path,
) {
    // VRAI_DEBUT : l'heure de départ (secondes Unix) ; d'office le 26 décembre 2026, 20 h à Paris.
    let debut: i64 = std::env::var("VRAI_DEBUT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1_798_311_600);
    let chemin = std::env::var("HEURE_FICHIER").unwrap_or_else(|_| "/cible/banc/heure".into());
    let fichier = std::fs::OpenOptions::new()
        .write(true)
        .open(&chemin)
        .unwrap_or_else(|e| crate::arreter(&format!("{chemin} : {e}")));
    HORLOGE
        .set(Horloge {
            temps: Mutex::new(vec![debut; profils.len() + 1]),
            tour: Condvar::new(),
            fichier: Mutex::new(fichier),
        })
        .ok()
        .expect("horloge");
    let fin = debut + (heures * 3600.0) as i64;
    let montre = std::time::Instant::now();
    let (bilans, erreurs) = std::thread::scope(|s| {
        let joueurs: Vec<_> = profils
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let nom = p.planete.as_deref().unwrap_or(defaut);
                std::thread::Builder::new()
                    .stack_size(64 << 20)
                    .spawn_scoped(s, move || {
                        une_partie(&planetes[nom], nom, p, i, debut, heures)
                    })
                    .expect("fil")
            })
            .collect();
        let fond = s.spawn(move || fond(profils.len(), debut, fin));
        let bilans: Vec<Value> = joueurs
            .into_iter()
            .zip(profils)
            .map(|(j, p)| {
                j.join()
                    .unwrap_or_else(|_| json!({ "nom": p.nom, "plantage": true }))
            })
            .collect();
        (bilans, fond.join().unwrap_or_default())
    });
    eprintln!(
        "fini en {} s, {} erreurs de fond",
        montre.elapsed().as_secs(),
        erreurs.len()
    );
    let rapport = json!({ "heures": heures, "debut": debut, "joueurs": bilans, "fond": erreurs });
    std::fs::create_dir_all(sortie)
        .and_then(|()| {
            std::fs::write(
                sortie.join("vrai.json"),
                serde_json::to_string_pretty(&rapport).expect("json"),
            )
        })
        .unwrap_or_else(|e| crate::arreter(&format!("{}: {e}", sortie.display())));
}
