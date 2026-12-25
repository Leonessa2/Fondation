//! D1844 (Preda, 24/12 : « les missiles Raider doivent être envoyés depuis le bâtiment lance-missiles », « un tir utilise un
//! emplacement de flotte », « une fois lancés ils ne peuvent pas être contrôlés ») : les salves en vol (table `tirs`). Un
//! colon tire ; la salve frappe à son arrivée, avec ce qui défend alors la cible. D1845 : le Support tire ses missiles courte
//! distance sur ce qui vient vers sa planète.

use std::collections::HashMap;
use std::time::Duration;

use axum::extract::State;
use axum::Json;
use moteur::donnees::{donnees_de, Point};
use moteur::etat::EtatBase;
use moteur::frappes::{self, CibleFrappe};
use moteur::journal::{noter, Evenement};
use moteur::raids::RaidEnRoute;
use moteur::tirs::{self, ContreTir, Tir};
use moteur::types::{IdBatiment, Ligue};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::bases::{
    enregistrer, lire_etat, maintenant_ms, regle, temps_reglable, Horloge, ReponseBase,
};
use crate::comptes::Connecte;
use crate::contremesures as structures;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;
use crate::raids::LigneBase;

/// Ce que vise une salve.
#[derive(Deserialize, TS)]
#[ts(export)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CibleTir {
    /// Longue distance : une colonie d'une autre planète (son nom).
    Colonie { base: String, sur: CibleFrappe },
    /// Longue distance : une structure de l'État d'une autre planète (`bastion:3`, `superviseur:1`, `infra:x`…).
    Structure { planete: String, structure: String },
    /// Longue distance : une couvée de sa planète.
    Couvee { ruche: usize },
    /// Courte distance : des missiles qui viennent sur sa planète.
    Missiles {
        #[ts(type = "number")]
        tir: i64,
    },
    /// Courte distance : une flotte ennemie en route (sa clé, comme pour l'intercepter).
    Flotte {
        #[ts(type = "number")]
        raid: i64,
    },
    /// Courte distance : une horde de l'Essaim en marche.
    Horde {
        #[ts(type = "number")]
        horde: i64,
    },
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeTir {
    pub cible: CibleTir,
    /// D1816 : la génération des missiles ; aucune : la plus haute chargée.
    #[serde(default)]
    #[ts(optional)]
    pub generation: Option<u8>,
}

/// Une salve en vol qu'un colon peut voir : en hyperespace vers sa planète ou partie d'elle, ou au-dessus de sa planète, en vue
/// d'un radar.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct MissilesVus {
    #[ts(type = "number")]
    pub id: i64,
    pub tireur: String,
    /// D'où elle part, et où elle va.
    pub origine: String,
    pub planete: String,
    pub courte: bool,
    pub nombre: usize,
    #[ts(type = "number")]
    pub depart: i64,
    #[ts(type = "number")]
    pub entree: i64,
    #[ts(type = "number")]
    pub arrivee: i64,
    /// Sur la planète seulement : d'où, vers quel point, et ce qu'elle vise (une colonie ou une structure).
    #[ts(optional, type = "[number, number]")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depuis: Option<Point>,
    #[ts(optional, type = "[number, number]")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub point: Option<Point>,
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cible: Option<String>,
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub structure: Option<String>,
    /// Elle vient sur ma colonie.
    pub mienne: bool,
    /// D1845 : l'heure où mes missiles courte distance l'abattraient, tirés maintenant ; aucune : hors de portée.
    #[ts(optional, type = "number")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rencontre: Option<i64>,
}

/// Une ligne de `tirs`.
#[derive(sqlx::FromRow, Clone)]
struct Ligne {
    id: i64,
    tireur: Uuid,
    courte: bool,
    planete: String,
    cible: String,
    nom: String,
    sur: Option<String>,
    generation: i16,
    nombre: i32,
    depuis_x: f64,
    depuis_y: f64,
    x: f64,
    y: f64,
    depart: i64,
    entree: i64,
    arrivee: i64,
}

impl Ligne {
    fn depuis(&self) -> Point {
        [self.depuis_x, self.depuis_y]
    }

    fn point(&self) -> Point {
        [self.x, self.y]
    }

    /// Où elle est sur la planète visée ; rien avant qu'elle y entre.
    fn ou(&self, reel: i64) -> Option<Point> {
        let heures = (self.entree, self.arrivee);
        (reel >= self.entree).then(|| tirs::position(self.depuis(), self.point(), heures, reel))
    }

    /// Sa génération et ses missiles.
    fn salve(&self) -> (u8, usize) {
        (
            u8::try_from(self.generation).unwrap_or(1),
            usize::try_from(self.nombre).unwrap_or(0),
        )
    }

    /// Son survol, comme la route d'un pillard : pour les radars.
    fn route(&self) -> RaidEnRoute {
        RaidEnRoute {
            base: self.cible.clone(),
            nom: self.nom.clone(),
            point: self.point(),
            depart: self.entree,
            arrivee: self.arrivee,
            ..RaidEnRoute::default()
        }
    }
}

fn reel_s() -> i64 {
    maintenant_ms().div_euclid(1000)
}

/// Où passe et ce que vise la salve qu'on demande.
struct But {
    planete: String,
    cible: String,
    nom: String,
    sur: Option<CibleFrappe>,
    /// Ses heures réelles d'entrée et d'arrivée.
    entree: i64,
    arrivee: i64,
    depuis: Point,
    point: Point,
}

/// `POST /api/tirer` — une salve part du Lance-missiles de la colonie.
pub async fn tirer(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(demande): Json<DemandeTir>,
) -> Resultat<Json<ReponseBase>> {
    let cle = format!("tirer:{}", connecte.compte_id);
    if !etat.limites.autoriser(&cle, 20, Duration::from_secs(60)) {
        return Err(ErreurApi::TropDeDemandes);
    }
    crate::raids::resoudre(&etat, connecte.compte_id).await;
    // Les pillards que je vois, avant de verrouiller ma base.
    let menace = match demande.cible {
        CibleTir::Flotte { raid } => crate::raids::menaces_de(&etat, connecte.compte_id)
            .await?
            .into_iter()
            .find(|m| m.id == raid),
        _ => None,
    };
    let mut transaction = etat.base.begin().await?;
    let moi: LigneBase = sqlx::query_as(
        "select id, compte_id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
         from bases where compte_id = $1 for update",
    )
    .bind(connecte.compte_id)
    .fetch_optional(&mut *transaction)
    .await?
    .ok_or(ErreurApi::Introuvable)?;
    let horloge = Horloge {
        decalage_s: moi.5,
        vitesse: moi.6,
        vitesse_depuis: moi.7,
    };
    let (instant, reel) = (horloge.heure(maintenant_ms()), reel_s());
    let mut base = lire_etat(&moi.4)?;
    let d = base.donnees();
    moteur::temps::avancer_avec(d, &mut base, instant);
    let courte = matches!(
        demande.cible,
        CibleTir::Missiles { .. } | CibleTir::Flotte { .. } | CibleTir::Horde { .. }
    );
    let salve = tirs::preparer(d, &base, courte, demande.generation).map_err(regle)?;
    let ici = base.position(d);
    let trop_loin = || ErreurApi::Regle("tir_hors_de_portee".into());
    let r = &d.metiers.support.tir;
    let courtes = (r.vitesse_u_s, tirs::portee_u(d, &base));
    // Une salve courte distance vers une cible qui bouge.
    let au_devant = |cible: String, nom: String, fin: i64, ou: &dyn Fn(i64) -> Option<Point>| {
        let vu = tirs::rencontre(ici, courtes, (reel, fin), ou).ok_or_else(trop_loin)?;
        Ok::<But, ErreurApi>(But {
            planete: moi.3.clone(),
            cible,
            nom,
            sur: None,
            entree: tirs::decollage(ici, r.vitesse_u_s, vu).max(reel),
            arrivee: vu.1,
            depuis: ici,
            point: vu.0,
        })
    };
    let but = match demande.cible {
        CibleTir::Colonie { base: nom, sur } => {
            major(&base)?;
            let (id, planete, texte): (Uuid, String, String) =
                sqlx::query_as("select id, planete, etat::text from bases where nom = $1")
                    .bind(&nom)
                    .fetch_optional(&mut *transaction)
                    .await?
                    .filter(|l: &(Uuid, String, String)| l.1 != moi.3)
                    .ok_or(ErreurApi::Invalide("base"))?;
            let visee = lire_etat(&texte)?;
            // La même protection que contre un raid (D687).
            if let Some((raison, _)) =
                crate::raids::abri(&mut transaction, id, &visee, instant).await?
            {
                return Err(ErreurApi::Regle(format!("raid_{raison}")));
            }
            let la = donnees_de(&planete);
            let point = visee.position(la);
            let vol = tirs::trajet(d, la, ici, point, (reel, &id.to_string())).map_err(regle)?;
            longue(planete, format!("base:{id}"), (nom, Some(sur)), point, vol)
        }
        CibleTir::Structure { planete, structure } => {
            major(&base)?;
            if !moteur::donnees::PLANETES_OUVERTES.contains(&planete.as_str()) || planete == moi.3 {
                return Err(ErreurApi::Invalide("planete"));
            }
            let la = donnees_de(&planete);
            let fiche = moteur::contremesures_etat::fiche(la, &structure)
                .ok_or(ErreurApi::Invalide("structure"))?;
            let etat_pct = structures::etat_de(&mut transaction, &planete, &structure).await?;
            if etat_pct <= fiche.plancher_pct {
                return Err(ErreurApi::Regle("tir_plancher".into()));
            }
            let point = moteur::contremesures_etat::point(la, &structure)
                .ok_or(ErreurApi::Invalide("structure"))?;
            let vol = tirs::trajet(d, la, ici, point, (reel, &structure)).map_err(regle)?;
            longue(planete, structure.clone(), (structure, None), point, vol)
        }
        CibleTir::Couvee { ruche } => {
            let debout = base.couvees.get(&ruche).is_none_or(|c| c.nee_le <= instant);
            let point = moteur::combat::lieu_ruche(d, &base, ruche)
                .filter(|_| debout)
                .ok_or(ErreurApi::Invalide("ruche"))?;
            let cible = format!("couvee:{ruche}");
            let vol = tirs::trajet(d, d, ici, point, (reel, &cible)).map_err(regle)?;
            longue(moi.3.clone(), cible.clone(), (cible, None), point, vol)
        }
        CibleTir::Missiles { tir } => {
            let ligne: Option<Ligne> = sqlx::query_as(
                "select * from tirs where id = $1 and not resolu and not courte and planete = $2 and tireur <> $3 \
                 and arrivee > $4",
            )
            .bind(tir)
            .bind(&moi.3)
            .bind(moi.0)
            .bind(reel)
            .fetch_optional(&mut *transaction)
            .await?;
            let cache = || ErreurApi::Regle("missiles_caches".into());
            let ligne = ligne.ok_or_else(cache)?;
            let mut radars = Radars::default();
            if reel >= ligne.entree
                && !radars
                    .voient(&mut transaction, &etat, &base, &ligne, reel)
                    .await?
            {
                return Err(cache());
            }
            let nom: String = sqlx::query_scalar("select nom from bases where id = $1")
                .bind(ligne.tireur)
                .fetch_one(&mut *transaction)
                .await?;
            au_devant(format!("tir:{tir}"), nom, ligne.arrivee, &|t| ligne.ou(t))?
        }
        CibleTir::Flotte { raid } => {
            let m = menace.ok_or_else(|| ErreurApi::Regle("pillard_cache".into()))?;
            let route = RaidEnRoute {
                point: m.point,
                depart: m.depart,
                arrivee: m.arrivee,
                demi_tour: m.demi_tour,
                charge: m.charge,
                detour: m.detour,
                ..RaidEnRoute::default()
            };
            let fin = route.fin();
            au_devant(format!("raid:{raid}"), m.pillard, fin, &|t| {
                Some(route.position(m.depuis, t))
            })?
        }
        CibleTir::Horde { horde } => {
            let ligne: Option<(String, i64, i64)> = sqlx::query_as(
                "select chemin::text, depart, arrivee from hordes where id = $1 and planete = $2 and not appliquee \
                 and arrivee > $3 and jsonb_array_length(unites) > 0",
            )
            .bind(horde)
            .bind(&moi.3)
            .bind(reel)
            .fetch_optional(&mut *transaction)
            .await?;
            let (chemin, depart, arrivee) = ligne.ok_or(ErreurApi::Invalide("horde"))?;
            let chemin: moteur::trajets::Chemin = serde_json::from_str(&chemin).unwrap_or_default();
            au_devant(format!("horde:{horde}"), String::new(), arrivee, &|t| {
                Some(moteur::hordes::point_atteint(&chemin, (depart, arrivee), t))
            })?
        }
    };
    let id: i64 = sqlx::query_scalar(
        "insert into tirs (tireur, courte, planete, cible, nom, sur, generation, nombre, depuis_x, depuis_y, x, y, depart, \
         entree, arrivee) values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15) returning id",
    )
    .bind(moi.0)
    .bind(courte)
    .bind(&but.planete)
    .bind(&but.cible)
    .bind(&but.nom)
    .bind(but.sur.map(|s| match s {
        CibleFrappe::Bouclier => "bouclier",
        CibleFrappe::Renforts => "renforts",
    }))
    .bind(i16::from(salve.generation))
    .bind(i32::try_from(salve.nombre).unwrap_or(1))
    .bind(but.depuis[0])
    .bind(but.depuis[1])
    .bind(but.point[0])
    .bind(but.point[1])
    .bind(reel)
    .bind(but.entree)
    .bind(but.arrivee)
    .fetch_one(&mut *transaction)
    .await?;
    // Sur l'horloge de sa base, que le compte d'essai peut accélérer.
    let heure = |t: i64| instant + (t - reel) * i64::from(horloge.vitesse());
    let tir = Tir {
        id,
        courte,
        planete: but.planete,
        cible: but.nom,
        generation: salve.generation,
        nombre: salve.nombre,
        depart: instant,
        entree: heure(but.entree),
        arrivee: heure(but.arrivee),
        depuis: but.depuis,
        point: but.point,
    };
    tirs::lancer(d, &mut base, salve, tir);
    // D1748 : un 14 juillet, c'est un feu d'artifice.
    moteur::badges::a_la_salve(d, &mut base, reel, instant);
    enregistrer(&mut transaction, moi.0, &base).await?;
    transaction.commit().await?;
    Ok(Json(ReponseBase {
        nom: moi.2.clone(),
        planete: moi.3.clone(),
        etat: base,
        maintenant: instant,
        vitesse: horloge.vitesse(),
        temps_reglable: temps_reglable(&etat, &connecte),
    }))
}

/// Comme pour raider (D687) et saboter (D817) : il faut être Major.
fn major(base: &EtatBase) -> Resultat<()> {
    if moteur::vue::grade(base) == moteur::vue::Grade::Major {
        Ok(())
    } else {
        Err(ErreurApi::Regle("raid_grade".into()))
    }
}

fn longue(
    planete: String,
    cible: String,
    (nom, sur): (String, Option<CibleFrappe>),
    point: Point,
    (entree, depuis, arrivee): (i64, Point, i64),
) -> But {
    But {
        planete,
        cible,
        nom,
        sur,
        entree,
        arrivee,
        depuis,
        point,
    }
}

/// Les radars d'une planète, lus une fois pour toutes ses salves.
#[derive(Default)]
struct Radars {
    superviseurs: Option<(
        Vec<moteur::superviseurs::EtatSuperviseur>,
        moteur::superviseurs::ReglesSuperviseurs,
    )>,
    plateformes: Option<Vec<moteur::metiers::Plateforme>>,
}

impl Radars {
    /// Une salve qui survole la planète de `moi` est-elle en vue : de ses flottes, de sa colonie, d'une plateforme de
    /// surveillance, ou d'un Superviseur (sans hasard : des missiles à pleine vitesse ne se cachent que du regard) ?
    async fn voient(
        &mut self,
        connexion: &mut sqlx::PgConnection,
        etat: &Etat,
        moi: &EtatBase,
        ligne: &Ligne,
        reel: i64,
    ) -> Resultat<bool> {
        let d = donnees_de(&ligne.planete);
        let (depuis, route) = (ligne.depuis(), ligne.route());
        if moteur::raids::vu_par_mes_flottes(d, moi, depuis, &route, reel).is_some()
            || moteur::raids::vu_par_ma_colonie(d, moi, depuis, &route, reel)
        {
            return Ok(true);
        }
        if self.plateformes.is_none() {
            let toutes = crate::metiers::plateformes(&mut *connexion, &ligne.planete).await?;
            self.plateformes = Some(toutes);
        }
        let plateformes = self.plateformes.as_deref().unwrap_or_default();
        if moteur::raids::vu_par_plateforme(d, plateformes, depuis, &route, reel) {
            return Ok(true);
        }
        if etat.config.reperage_pct.is_some_and(|p| p >= 100.0) {
            return Ok(true);
        }
        if moteur::reseaux::blackout(d, reel).is_some() {
            return Ok(false);
        }
        if self.superviseurs.is_none() {
            self.superviseurs = Some((
                crate::superviseurs::etats(&mut *connexion, &ligne.planete, reel).await?,
                crate::superviseurs::regles_radar(&mut *connexion, &ligne.planete).await?,
            ));
        }
        let (Some((etats, r)), Some(ou)) = (&self.superviseurs, ligne.ou(reel)) else {
            return Ok(false);
        };
        let couverts = moteur::dangers::couverts(d, ligne.entree, reel);
        Ok(moteur::superviseurs::detecte(
            d, r, ou, true, reel, etats, &couverts,
        ))
    }
}

/// Les salves des autres que ce compte voit.
pub(crate) async fn vus(etat: &Etat, compte_id: Uuid) -> Resultat<Vec<MissilesVus>> {
    let reel = reel_s();
    let mut connexion = etat.base.acquire().await?;
    let Some(ma_colonie) = crate::etats_lus::du_joueur(&mut connexion, compte_id).await? else {
        return Ok(Vec::new());
    };
    let (moi, ma_planete, base) = (ma_colonie.id, ma_colonie.planete, ma_colonie.etat);
    let lignes: Vec<Ligne> = sqlx::query_as(
        "select t.* from tirs t join bases b on b.id = t.tireur \
         where not t.resolu and t.arrivee > $1 and t.tireur <> $2 and (t.planete = $3 or b.planete = $3) \
         order by t.arrivee, t.id",
    )
    .bind(reel)
    .bind(moi)
    .bind(&ma_planete)
    .fetch_all(&mut *connexion)
    .await?;
    if lignes.is_empty() {
        return Ok(Vec::new());
    }
    let d = base.donnees();
    let arme = base.ligue == Some(Ligue::Support) && base.connecte(IdBatiment::LanceMissiles);
    let courtes = (d.metiers.support.tir.vitesse_u_s, tirs::portee_u(d, &base));
    let mut radars = Radars::default();
    let mut vus = Vec::new();
    for l in lignes {
        let ici = l.planete == ma_planete;
        let en_vol = reel >= l.entree;
        // En hyperespace, elle se voit de partout ; une courte distance encore sur sa rampe, non.
        if (l.courte || en_vol) && !(ici && en_vol) {
            continue;
        }
        if en_vol && !l.courte && !radars.voient(&mut connexion, etat, &base, &l, reel).await? {
            continue;
        }
        let (tireur, origine): (String, String) =
            sqlx::query_as("select nom, planete from bases where id = $1")
                .bind(l.tireur)
                .fetch_one(&mut *connexion)
                .await?;
        let rencontre = (arme && ici && !l.courte)
            .then(|| {
                let fin = (reel, l.arrivee);
                tirs::rencontre(base.position(d), courtes, fin, |t| l.ou(t)).map(|x| x.1)
            })
            .flatten();
        let mienne = l.cible == format!("base:{moi}");
        let structure = !l.courte && !l.cible.starts_with("base:");
        vus.push(MissilesVus {
            id: l.id,
            tireur,
            origine,
            planete: l.planete.clone(),
            courte: l.courte,
            nombre: l.salve().1,
            depart: l.depart,
            entree: l.entree,
            arrivee: l.arrivee,
            depuis: en_vol.then(|| l.depuis()),
            point: en_vol.then(|| l.point()),
            cible: (en_vol && !structure).then(|| l.nom.clone()),
            structure: (en_vol && structure).then(|| l.nom.clone()),
            mienne: en_vol && mienne,
            rencontre,
        });
    }
    Ok(vus)
}

/// Joue l'arrivée de toutes les salves dues, dans l'ordre : une salve abattue en route n'arrive plus. Une salve qui échoue
/// n'arrête pas les autres : elle est notée, et reprise au passage suivant.
pub async fn avancer(pool: &sqlx::PgPool) -> Resultat<usize> {
    let dues: Vec<i64> = sqlx::query_scalar(
        "select id from tirs where not resolu and arrivee <= $1 order by arrivee, courte desc, id",
    )
    .bind(reel_s())
    .fetch_all(pool)
    .await?;
    for id in &dues {
        if let Err(erreur) = arriver(pool, *id).await {
            tracing::error!("salve {id} non jouée : {erreur}");
        }
    }
    Ok(dues.len())
}

/// Les bases que touche une salve, verrouillées et avancées jusqu'à son arrivée.
struct Bases {
    lignes: Vec<LigneBase>,
    etats: HashMap<Uuid, EtatBase>,
    changees: Vec<Uuid>,
}

impl Bases {
    async fn lire(
        connexion: &mut sqlx::PgConnection,
        ids: &[Uuid],
        arrivee: i64,
    ) -> Resultat<Bases> {
        let lignes: Vec<LigneBase> = sqlx::query_as(
            "select id, compte_id, nom, planete, etat::text, decalage_s, vitesse, vitesse_depuis \
             from bases where id = any($1) order by id for update",
        )
        .bind(ids)
        .fetch_all(&mut *connexion)
        .await?;
        let mut etats = HashMap::new();
        for l in &lignes {
            let mut e = lire_etat(&l.4)?;
            if e.calcule_le < arrivee {
                moteur::temps::avancer_avec(e.donnees(), &mut e, arrivee);
            }
            etats.insert(l.0, e);
        }
        Ok(Bases {
            lignes,
            etats,
            changees: Vec::new(),
        })
    }

    fn ligne(&self, id: Uuid) -> Option<&LigneBase> {
        self.lignes.iter().find(|l| l.0 == id)
    }

    fn nom(&self, id: Uuid) -> String {
        self.ligne(id).map(|l| l.2.clone()).unwrap_or_default()
    }

    fn planete(&self, id: Uuid) -> String {
        self.ligne(id).map(|l| l.3.clone()).unwrap_or_default()
    }

    /// Change une base : elle sera enregistrée.
    fn changer(&mut self, id: Uuid) -> Option<&mut EtatBase> {
        if !self.changees.contains(&id) {
            self.changees.push(id);
        }
        self.etats.get_mut(&id)
    }

    fn noter(&mut self, id: Uuid, instant: i64, quoi: Evenement) {
        if let Some(e) = self.changer(id) {
            noter(e, instant, quoi);
        }
    }

    async fn enregistrer(&self, connexion: &mut sqlx::PgConnection) -> Resultat<()> {
        crate::raids::sauver(connexion, &self.etats, &self.changees).await
    }
}

/// Une salve arrive : elle frappe, ou se perd. Elle rend son emplacement de flotte.
async fn arriver(pool: &sqlx::PgPool, id: i64) -> Resultat<()> {
    let mut transaction = pool.begin().await?;
    // Tant qu'une courte distance qui l'a rejointe n'est pas jouée, elle n'arrive pas.
    let ligne: Option<Ligne> = sqlx::query_as(
        "select * from tirs t where id = $1 and not resolu and not exists (select 1 from tirs c \
         where c.cible = 'tir:' || t.id and not c.resolu and c.arrivee <= t.arrivee) for update skip locked",
    )
    .bind(id)
    .fetch_optional(&mut *transaction)
    .await?;
    let Some(l) = ligne else {
        return Ok(());
    };
    let c = &mut transaction;
    match l.cible.split_once(':') {
        Some(("base", x)) if !l.courte => sur_colonie(c, &l, Uuid::parse_str(x).ok()).await?,
        Some(("couvee", x)) if !l.courte => sur_couvee(c, &l, x.parse().unwrap_or(0)).await?,
        _ if !l.courte => sur_structure(c, &l).await?,
        Some(("tir", x)) => sur_missiles(c, &l, x.parse().unwrap_or(0)).await?,
        Some(("raid", x)) => sur_flotte(c, &l, x.parse().unwrap_or(0)).await?,
        Some(("horde", x)) => sur_horde(c, &l, x.parse().unwrap_or(0)).await?,
        _ => {}
    }
    finir(&mut transaction, id).await?;
    transaction.commit().await?;
    Ok(())
}

async fn finir(connexion: &mut sqlx::PgConnection, id: i64) -> Resultat<()> {
    sqlx::query("update tirs set resolu = true where id = $1")
        .bind(id)
        .execute(connexion)
        .await?;
    Ok(())
}

/// La salve rend son emplacement, et le journal de son tireur dit ce qu'elle a fait.
fn rentrer(bases: &mut Bases, l: &Ligne, quoi: Evenement) {
    if let Some(base) = bases.changer(l.tireur) {
        tirs::liberer(base, i64::MIN, Some(l.id));
        noter(base, l.arrivee, quoi);
    }
}

fn perdue(l: &Ligne) -> Evenement {
    Evenement::TirPerdu {
        planete: l.planete.clone(),
        cible: l.nom.clone(),
        n: l.salve().1,
    }
}

/// Longue distance, sur une colonie : son bouclier ou les flottes qui la renforcent, avec ses contre-mesures.
async fn sur_colonie(
    connexion: &mut sqlx::PgConnection,
    l: &Ligne,
    cible: Option<Uuid>,
) -> Resultat<()> {
    let vise = cible.unwrap_or_default();
    let couvreurs = crate::metiers::en_renfort(&mut *connexion, vise).await?;
    let mut ids: Vec<Uuid> = couvreurs.iter().map(|c| c.0).collect();
    ids.extend([l.tireur, vise]);
    let mut bases = Bases::lire(&mut *connexion, &ids, l.arrivee).await?;
    let ici = donnees_de(&l.planete);
    let sur = if l.sur.as_deref() == Some("renforts") {
        CibleFrappe::Renforts
    } else {
        CibleFrappe::Bouclier
    };
    let Some(mut visee) = bases.etats.remove(&vise) else {
        let quoi = perdue(l);
        rentrer(&mut bases, l, quoi);
        return bases.enregistrer(connexion).await;
    };
    // Protégée entre-temps (D687, D980) : la salve se perd.
    if crate::raids::abri(&mut *connexion, vise, &visee, l.arrivee)
        .await?
        .is_some()
    {
        let quoi = perdue(l);
        rentrer(&mut bases, l, quoi);
        return bases.enregistrer(connexion).await;
    }
    let la = vise.to_string();
    // Les flottes en renfort encore sur place, sorties de leur base le temps de la salve.
    let mut postes: Vec<(Uuid, usize, moteur::flottes::Flotte)> = couvreurs
        .iter()
        .filter_map(|&(couvreur, fl)| {
            let f = bases.etats.get(&couvreur)?.flottes.get(fl)?;
            moteur::couvertures::en_poste(ici, f, &la).then(|| (couvreur, fl, f.clone()))
        })
        .collect();
    let issue = {
        let mut renforts: Vec<&mut moteur::flottes::Flotte> =
            postes.iter_mut().map(|p| &mut p.2).collect();
        frappes::sur_colonie(ici, &mut visee, &mut renforts, sur, l.salve(), l.arrivee)
    };
    if issue.contremesures == 0 && issue.bouclier_pv <= 0.0 && issue.renforts_pct <= 0.0 {
        let quoi = perdue(l);
        rentrer(&mut bases, l, quoi);
        return bases.enregistrer(connexion).await;
    }
    // Son magasin de contre-mesures après la salve : lui seul le sait, pas les flottes qui le couvrent.
    let reste = moteur::contremesures::charges(&visee);
    let attaquant = bases.nom(l.tireur);
    let subie = |renfort: bool| Evenement::FrappeSubie {
        attaquant: attaquant.clone(),
        base: l.nom.clone(),
        sur,
        issue: issue.clone(),
        renfort,
        a_sec: !renfort && issue.contremesures > 0 && reste == 0,
    };
    let mut prevenus: Vec<Uuid> = Vec::new();
    for (couvreur, fl, flotte) in postes {
        if let Some(e) = bases.changer(couvreur) {
            e.flottes[fl] = flotte;
        }
        if !prevenus.contains(&couvreur) {
            bases.noter(couvreur, l.arrivee, subie(true));
            prevenus.push(couvreur);
        }
    }
    noter(&mut visee, l.arrivee, subie(false));
    let menee = Evenement::FrappeMenee {
        base: l.nom.clone(),
        sur,
        issue: issue.clone(),
    };
    bases.etats.insert(vise, visee);
    bases.changer(vise);
    rentrer(&mut bases, l, menee);
    bases.enregistrer(connexion).await
}

/// Longue distance, sur une structure de l'État : PNN l'annonce à la planète, comme un sabotage.
async fn sur_structure(connexion: &mut sqlx::PgConnection, l: &Ligne) -> Resultat<()> {
    let mut bases = Bases::lire(&mut *connexion, &[l.tireur], l.arrivee).await?;
    let ici = donnees_de(&l.planete);
    let issue = match moteur::contremesures_etat::fiche(ici, &l.cible) {
        Some(fiche) => {
            structures::encaisser(
                &mut *connexion,
                &l.planete,
                &l.cible,
                fiche,
                l.salve(),
                l.arrivee,
            )
            .await?
        }
        None => None,
    };
    let Some(issue) = issue else {
        let quoi = perdue(l);
        rentrer(&mut bases, l, quoi);
        return bases.enregistrer(connexion).await;
    };
    let rang = moteur::superviseurs::rang_de(ici, &l.cible);
    // Un coup déjà porté : aucune flotte à faire rentrer (`resolu`) ; un bastion l'encaisse au prochain passage du front.
    sqlx::query(
        "insert into sabotages (attaquant, flotte, planete, superviseur, bastion, infrastructure, arrivee, arrivee_le, \
         degats, resolu) values ($1, 0, $2, $3, $4, $5, $6, to_timestamp($6), $7, true)",
    )
    .bind(l.tireur)
    .bind(&l.planete)
    .bind(rang.and_then(|r| i32::try_from(r).ok()).unwrap_or(-1))
    .bind(moteur::front::bastion_de(&l.cible).and_then(|k| i32::try_from(k).ok()))
    .bind(moteur::infrastructures::de_cible(&l.cible))
    .bind(l.arrivee)
    .bind(issue.structure_pct)
    .execute(&mut *connexion)
    .await?;
    let (pillard, origine) = (bases.nom(l.tireur), bases.planete(l.tireur));
    crate::superviseurs::annoncer(
        &mut *connexion,
        &crate::superviseurs::Nouvelle {
            planete: &l.planete,
            genre: "missiles",
            pillard: &pillard,
            origine: &origine,
            superviseur: rang.filter(|_| l.cible.starts_with("superviseur:")),
            cible: Some(&l.cible),
            defenseur: None,
            dans_s: 0.0,
        },
    )
    .await?;
    let quoi = Evenement::StructureFrappee {
        planete: l.planete.clone(),
        structure: l.cible.clone(),
        issue,
    };
    rentrer(&mut bases, l, quoi);
    bases.enregistrer(connexion).await
}

/// Longue distance, sur une couvée de sa planète.
async fn sur_couvee(connexion: &mut sqlx::PgConnection, l: &Ligne, ruche: usize) -> Resultat<()> {
    let mut bases = Bases::lire(&mut *connexion, &[l.tireur], l.arrivee).await?;
    let compte = bases.ligne(l.tireur).map(|b| b.1).unwrap_or_default();
    let ici = donnees_de(&l.planete);
    let (generation, n) = l.salve();
    let mut pct = 0.0;
    if let Some(base) = bases.changer(l.tireur) {
        pct = moteur::missiles::colonie::sur_couvee(ici, base, ruche, l.salve(), l.arrivee) * 100.0;
        crate::bases::porter_coups(&mut *connexion, &l.planete, compte, base).await?;
    }
    let quoi = if pct > 0.0 {
        Evenement::CouveeFrappee {
            ruche,
            n,
            generation,
            pct,
        }
    } else {
        perdue(l)
    };
    rentrer(&mut bases, l, quoi);
    bases.enregistrer(connexion).await
}

/// Courte distance, sur des missiles : ceux qu'elle abat n'arrivent pas.
async fn sur_missiles(connexion: &mut sqlx::PgConnection, l: &Ligne, visee: i64) -> Resultat<()> {
    let autre: Option<Ligne> =
        sqlx::query_as("select * from tirs where id = $1 and not resolu for update")
            .bind(visee)
            .fetch_optional(&mut *connexion)
            .await?;
    let Some(autre) = autre else {
        let mut bases = Bases::lire(&mut *connexion, &[l.tireur], l.arrivee).await?;
        let quoi = perdue(l);
        rentrer(&mut bases, l, quoi);
        return bases.enregistrer(connexion).await;
    };
    let colonie = autre
        .cible
        .strip_prefix("base:")
        .and_then(|x| Uuid::parse_str(x).ok());
    let mut ids = vec![l.tireur, autre.tireur];
    ids.extend(colonie);
    let mut bases = Bases::lire(&mut *connexion, &ids, l.arrivee).await?;
    let d = donnees_de(&l.planete);
    let (generation, n) = l.salve();
    let (g_autre, avant) = autre.salve();
    let abattus = tirs::contre_missiles(d, (generation, n), (g_autre, avant), l.arrivee ^ l.id);
    let reste = avant - abattus;
    let (support, raider) = (bases.nom(l.tireur), bases.nom(autre.tireur));
    if abattus > 0 {
        if reste == 0 {
            finir(&mut *connexion, autre.id).await?;
        } else {
            sqlx::query("update tirs set nombre = $2 where id = $1")
                .bind(autre.id)
                .bind(i32::try_from(reste).unwrap_or(0))
                .execute(&mut *connexion)
                .await?;
        }
        if let Some(base) = bases.changer(autre.tireur) {
            for f in &mut base.flottes {
                if let Some(t) = f.tir.as_mut().filter(|t| t.id == autre.id) {
                    t.nombre = reste;
                }
            }
            if reste == 0 {
                tirs::liberer(base, i64::MIN, Some(autre.id));
            }
        }
        let quoi = Evenement::MissilesAbattus {
            par: support.clone(),
            planete: l.planete.clone(),
            cible: autre.nom.clone(),
            abattus,
            reste,
        };
        bases.noter(autre.tireur, l.arrivee, quoi);
        // La colonie visée n'en aurait rien su.
        if let Some(c) = colonie.filter(|c| reste == 0 && *c != l.tireur) {
            let quoi = Evenement::SalveArretee {
                attaquant: raider.clone(),
                par: support,
                n: avant,
            };
            bases.noter(c, l.arrivee, quoi);
        }
    }
    let mut tx = 0;
    if let Some(base) = bases
        .changer(l.tireur)
        .filter(|_| colonie != Some(l.tireur))
    {
        // Comme sa prime contre un pillard (D1810) : pour la colonie d'un autre, ou l'État.
        tx = tirs::prime_missiles(d, base, (g_autre, abattus));
        base.tx += tx;
        moteur::transactions::relever(base, l.arrivee, "prime", None);
    }
    let quoi = Evenement::TirCourt {
        contre: ContreTir::Missiles,
        nom: raider,
        n,
        generation,
        touches: abattus as f64,
        reste: reste as f64,
        tx,
    };
    rentrer(&mut bases, l, quoi);
    bases.enregistrer(connexion).await
}

/// Courte distance, sur une flotte ennemie en route : elle continue, abîmée.
async fn sur_flotte(connexion: &mut sqlx::PgConnection, l: &Ligne, raid: i64) -> Resultat<()> {
    let proie = crate::raids::proie(&mut *connexion, raid).await?;
    let mut ids = vec![l.tireur];
    ids.extend(proie.as_ref().map(|p| p.1));
    let mut bases = Bases::lire(&mut *connexion, &ids, l.arrivee).await?;
    let d = donnees_de(&l.planete);
    let (generation, n) = l.salve();
    let support = bases.nom(l.tireur);
    let en_route = proie.and_then(|(flotte, attaquant, cible, nom, _, depart, _)| {
        let k = usize::try_from(flotte).ok()?;
        crate::raids::raid_en_route(bases.etats.get(&attaquant)?, k, &cible, depart)?;
        Some((attaquant, k, cible, nom))
    });
    let Some((attaquant, k, cible, nom)) = en_route else {
        let quoi = perdue(l);
        rentrer(&mut bases, l, quoi);
        return bases.enregistrer(connexion).await;
    };
    let (mut points, mut dus, mut reste) = (0.0, 0.0, 0.0);
    if let Some(base) = bases.changer(attaquant) {
        let f = &mut base.flottes[k];
        let avant = f.clone();
        points = tirs::contre_flotte(d, (generation, n), f);
        let santes = f
            .vaisseaux
            .iter()
            .enumerate()
            .map(|(i, v)| (i, 1.0 - v.degats_pct / 100.0));
        dus = moteur::metiers::points_a_reparer(d, &avant, santes);
        let etats: f64 = f.vaisseaux.iter().map(|v| 100.0 - v.degats_pct).sum();
        reste = etats / f.vaisseaux.len().max(1) as f64;
    }
    let quoi = Evenement::FlotteFrappee {
        par: support,
        flotte: k,
        n,
        points,
    };
    bases.noter(attaquant, l.arrivee, quoi);
    let (raider, origine) = (bases.nom(attaquant), bases.planete(attaquant));
    let mut tx = 0;
    if let Some(base) = bases
        .changer(l.tireur)
        .filter(|_| cible != l.tireur.to_string())
    {
        // D1810 : la prime de la ligue, sur les seuls points que le pillard devra réparer (D1824).
        tx = moteur::metiers::prime_defense(d, base, dus);
        base.tx += tx;
        moteur::transactions::relever(base, l.arrivee, "prime", None);
        // D1829 : il visait la cible de l'opération de la semaine.
        let operation =
            crate::operations::visant(&mut *connexion, &l.planete, &nom, l.arrivee).await?;
        if let Some(o) = operation.filter(|o| o.planete == origine) {
            let geste = (moteur::operations::Geste::Ote, points);
            let moi = (l.tireur, l.planete.as_str(), base);
            crate::operations::compter(&mut *connexion, &o, moi, geste, Some(&raider), l.arrivee)
                .await?;
        }
    }
    let quoi = Evenement::TirCourt {
        contre: ContreTir::Flotte,
        nom: raider,
        n,
        generation,
        touches: points,
        reste,
        tx,
    };
    rentrer(&mut bases, l, quoi);
    bases.enregistrer(connexion).await
}

/// Courte distance, sur une horde en marche : elle arrive moins nombreuse, ou n'arrive plus.
async fn sur_horde(connexion: &mut sqlx::PgConnection, l: &Ligne, horde: i64) -> Resultat<()> {
    let mut bases = Bases::lire(&mut *connexion, &[l.tireur], l.arrivee).await?;
    let unites: Option<String> = sqlx::query_scalar(
        "select unites::text from hordes where id = $1 and planete = $2 and not appliquee and arrivee >= $3 \
         and jsonb_array_length(unites) > 0",
    )
    .bind(horde)
    .bind(&l.planete)
    .bind(l.arrivee)
    .fetch_optional(&mut *connexion)
    .await?;
    let Some(unites) = unites else {
        let quoi = perdue(l);
        rentrer(&mut bases, l, quoi);
        return bases.enregistrer(connexion).await;
    };
    let avant: Vec<(String, usize)> = serde_json::from_str(&unites).unwrap_or_default();
    let (generation, n) = l.salve();
    let restent = tirs::contre_horde(donnees_de(&l.planete), (generation, n), &avant);
    let total = moteur::hordes::total;
    let quoi = Evenement::TirCourt {
        contre: ContreTir::Horde,
        nom: String::new(),
        n,
        generation,
        touches: (total(&avant) - total(&restent)) as f64,
        reste: total(&restent) as f64,
        tx: 0,
    };
    let r = moteur::rencontres::Rencontre {
        horde,
        instant: l.arrivee,
        restent,
    };
    crate::hordes::reprendre(&mut *connexion, &l.planete, &r, reel_s()).await?;
    rentrer(&mut bases, l, quoi);
    bases.enregistrer(connexion).await
}
