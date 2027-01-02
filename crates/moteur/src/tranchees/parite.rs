//! Le serveur et l'écran trouvent-ils la même chose ? Les fichiers viennent de la maquette (`outils/parite.mjs`).

use super::calcul::*;
use super::terrain::*;
use serde_json::Value;

/// Une empreinte de nombres, bit à bit (la même que celle de la maquette).
pub struct Empreinte(u32);
impl Empreinte {
    pub fn neuve() -> Self {
        Empreinte(0x811c9dc5)
    }
    pub fn n(&mut self, v: f64) {
        for b in (if v == 0.0 { 0.0 } else { v }).to_be_bytes() {
            self.0 = (self.0 ^ b as u32).wrapping_mul(16777619);
        }
    }
    pub fn v(&self) -> String {
        format!("{:x}", self.0)
    }
}
fn lu(s: &str) -> Value {
    serde_json::from_str(s).unwrap()
}
/// Le terrain que décrivent les gestes de la maquette.
pub fn terrain(s: &Value) -> Terrain {
    let mut t = Terrain::neuf();
    for g in s["G"].as_array().unwrap() {
        let l = tournee(
            piece_de(g[0].as_str().unwrap()).unwrap(),
            g[1].as_u64().unwrap() as u8,
        );
        assert!(
            t.pose(&l, g[2].as_u64().unwrap() as usize).is_some(),
            "pose refusée {g}"
        );
    }
    for p in s["PG"].as_array().unwrap() {
        let k = Piege::lu(p[0].as_str().unwrap()).unwrap();
        let (c, a) = (p[1].as_u64().unwrap() as usize, p[2] == 1);
        assert!(t.accepte(k, c, a), "piège refusé {p}");
        let l = t.ou(k, c, a);
        assert_eq!(l.nom(), p[3].as_str().unwrap());
        t.met(c, l, Some(k));
    }
    for q in s["m"].as_array().unwrap() {
        t.m[q[0].as_u64().unwrap() as usize] = f(&q[1]) as f32;
    }
    t.change();
    t
}

#[test]
fn les_calculs_sont_les_memes() {
    let v = lu(include_str!("parite_terrain.json"));
    let (mut r, mut e) = (Alea::neuf(5), Empreinte::neuve());
    for _ in 0..20000 {
        let a = (r.tire() - 0.5) * 90.0;
        let b = (r.tire() - 0.5) * 20.0;
        for x in [
            sin(a),
            cos(a),
            atan2(a, b),
            exp(b),
            atan(b),
            hexa(a, b),
            cel(a, b) as f64,
        ] {
            e.n(x);
        }
    }
    assert_eq!(e.v(), v["calcul"].as_str().unwrap());
}

#[test]
fn le_terrain_est_le_meme() {
    let v = lu(include_str!("parite_terrain.json"));
    for s in v["S"].as_array().unwrap() {
        let g = s["g"].as_i64().unwrap();
        let t = terrain(s);
        let fronts = t.fronts();
        let ids: Vec<usize> = fronts.iter().map(|f| f.c * 6 + f.k).collect();
        assert_eq!(
            serde_json::to_value(ids).unwrap(),
            s["fronts"],
            "fronts {g}"
        );
        let mut e = Empreinte::neuve();
        for f in &fronts {
            for sens in [false, true] {
                let r = t.route(Entree::Front(*f), &t.champ_de(sens, None));
                e.n(r.l);
                e.n(r.d0);
                let mut d = -2.0;
                while d < r.l {
                    let p = r.point(d, 0.3, None);
                    for x in [p.x, p.z, p.t, p.k] {
                        e.n(x);
                    }
                    d += 0.7;
                }
                if sens {
                    for q in t.detours(f, &r, &t.approche(f)) {
                        e.n(q.l);
                        q.cases.iter().for_each(|&c| e.n(c as f64));
                    }
                }
            }
        }
        for p in t.pieges() {
            for x in [p.c as f64, p.x, p.z, p.dx, p.dz, p.nx, p.nz] {
                e.n(x);
            }
        }
        assert_eq!(e.v(), s["emp"].as_str().unwrap(), "routes {g}");
        let poss: Vec<u8> = PIECES.iter().map(|p| t.posable(p) as u8).collect();
        assert_eq!(serde_json::to_value(poss).unwrap(), s["poss"], "pièces {g}");
        for (i, m) in s["mains"].as_array().unwrap().iter().enumerate() {
            let k = main(&t, g * 1000 + i as i64 + 1, &[]);
            assert_eq!(&serde_json::to_value(k).unwrap(), m, "main {g} {i}");
        }
    }
}

use super::bataille::*;
use super::troupes::*;

/// Un nombre à virgule est écrit en toutes lettres : la lecture du JSON se trompe parfois d’un dernier chiffre.
fn f(v: &Value) -> f64 {
    v.as_str()
        .map_or_else(|| v.as_f64().unwrap(), |s| s.parse().unwrap())
}
fn colonie(v: &Value) -> Colonie {
    let gen = |t: &Value| {
        (
            famille(t["g"].as_str().unwrap()).unwrap(),
            PUISSANCE[t["gen"].as_u64().unwrap() as usize],
        )
    };
    let mut mun = [0.0; 5];
    for (k, q) in v["mun"].as_object().unwrap() {
        mun[famille(k).unwrap() as usize] = f(q);
    }
    Colonie {
        parc: v["parc"].as_array().unwrap().iter().map(gen).collect(),
        poses: v["poses"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(k, i)| (PlaceTour::lu(k).unwrap(), i.as_u64().unwrap() as usize))
            .collect(),
        lignes: v["lignes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| module(m.as_str().unwrap()))
            .collect(),
        bouclier: f(&v["bouclier"]),
        mun,
        dur: Dur::lu(v["dur"].as_str().unwrap()),
        unites: v["unites"]
            .as_array()
            .unwrap()
            .iter()
            .map(|u| Engage {
                x: (1.0, 1.0),
                id: u[0].as_u64().unwrap() as usize,
                s: UNITES
                    .iter()
                    .position(|q| q.id == u[1].as_str().unwrap())
                    .unwrap(),
                poste: Poste::lu(u[2].as_str().unwrap()).unwrap(),
            })
            .collect(),
        bunkers: v["bunkers"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(c, b)| EtatBunker {
                c: c.parse().unwrap(),
                n: b["n"].as_u64().unwrap() as u8,
                etat: f(&b["etat"]),
            })
            .collect(),
    }
}
fn nom(p: Porte) -> String {
    match p {
        Porte::Front(n) => n.to_string(),
        Porte::Galerie(c) => format!("g{c}"),
        Porte::Ciel(i) => format!("c{i}"),
    }
}

/// Le serveur rejoue, pas à pas, les batailles jouées par l'écran.
#[test]
fn les_batailles_sont_les_memes() {
    let l = lu(include_str!("parite_bataille.json"));
    std::thread::scope(|e| {
        for s in l.as_array().unwrap() {
            e.spawn(move || bataille(s));
        }
    });
}
fn bataille(s: &Value) {
    let g = &s["g"];
    let (t, tv) = (terrain(s), terrain(&s["V"]));
    let (d, dv) = (colonie(&s["D"]), colonie(&s["Dv"]));
    let a = &s["a"];
    let h = Horde {
        terrier: None,
        cuir: f(&a["cuir"]),
        graine: a["graine"].as_i64().unwrap(),
        ciel: ciel(a["ciel"].as_str().unwrap()),
        raid: a["raid"] == 1,
        enjeu: None,
        seisme: Some(f(&a["seisme"])).filter(|&v| v > 0.0),
        cote: None,
        g: a["G"]
            .as_array()
            .unwrap()
            .iter()
            .map(|q| Groupe {
                x: Vec::new(),
                gal: q["gal"] == 1,
                l: q["L"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| {
                        (
                            troupe(v[0].as_str().unwrap()).unwrap(),
                            v[1].as_u64().unwrap() as usize,
                            f(&v[2]),
                            f(&v[3]),
                        )
                    })
                    .collect(),
            })
            .collect(),
    };
    let gal = h.g.iter().any(|q| q.gal);
    let nu = |d: &Colonie| Colonie {
        dur: if h.raid { None } else { d.dur },
        ..d.clone()
    };
    let fo = forces(&t, &nu(&d), h.ciel, gal);
    let mut e = Empreinte::neuve();
    for v in &fo.0 {
        for q in 0..3 {
            e.n(v.f[q]);
            e.n(v.las[q]);
        }
    }
    fo.1.iter().for_each(|v| e.n(v.f[3]));
    assert_eq!(e.v(), s["forces"].as_str().unwrap(), "forces {g}");
    let vu = forces(&tv, &nu(&dv), ciel("clair"), gal);
    let choix = annonce(&h, &vu, &fo, s["partie"].as_i64().unwrap());
    let noms: Vec<String> = choix.iter().map(|c| nom(c.id)).collect();
    let attendu: Vec<String> = s["choix"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().map_or_else(|| v.to_string(), String::from))
        .collect();
    assert_eq!(noms, attendu, "choix {g}");
    let mut b = Bataille::neuve(&t, &d, &monte(&h, &choix));
    let (mut e, mut i) = (Empreinte::neuve(), 0);
    while b.fin == 0.0 {
        b.pas(0.05);
        i += 1;
        if i % 100 == 0 {
            for q in &b.e {
                [q.x, q.z, q.pv].into_iter().for_each(|v| e.n(v));
            }
            for q in &b.amis {
                [q.x, q.z, q.pv].into_iter().for_each(|v| e.n(v));
            }
            assert_eq!(
                e.v(),
                s["h"][i / 100 - 1].as_str().unwrap_or("fini"),
                "bataille {g}, {} s",
                b.t
            );
        }
    }
    let n = |v: &[f64]| serde_json::to_value(v).unwrap();
    let fin = [
        b.t,
        b.tues as f64,
        b.arrives as f64,
        b.degats,
        b.bou,
        b.tirs as f64,
        b.rates as f64,
        b.part,
    ];
    for (i, v) in fin.iter().enumerate() {
        assert_eq!(*v, f(&s["fin"][i]), "fin {g} {i}");
    }
    for (l, k) in [
        (b.mun.to_vec(), "mun"),
        (b.amis.iter().map(|w| w.pv).collect(), "amis"),
        (b.bunkers.iter().map(|w| w.pv).collect(), "bunkers"),
    ] {
        for (i, v) in l.iter().enumerate() {
            assert_eq!(*v, f(&s[k][i]), "{k} {g} {}", n(&l));
        }
    }
    assert_eq!(b.tenue as u8, s["tenue"].as_u64().unwrap() as u8);
    assert_eq!(b.combo as u64, s["combo"].as_u64().unwrap());
    assert_eq!(
        b.endurcit().map_or("", Dur::nom),
        s["dur"].as_str().unwrap()
    );
    let mut e = Empreinte::neuve();
    b.morts.iter().for_each(|&v| e.n(v as f64));
    assert_eq!(e.v(), s["morts"].as_str().unwrap(), "morts {g}");
}
