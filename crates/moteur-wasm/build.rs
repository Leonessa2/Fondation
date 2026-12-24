//! D1900 : lit les chiffres du jeu (`donnees/*.toml`) pendant la construction et les range pour le navigateur, qui n'a plus
//! ni les fichiers ni de quoi les lire. Les mêmes types écrivent ici et relisent là-bas (`moteur::compact`).

use std::path::Path;

fn main() {
    // Rien d'autre à surveiller : les fichiers sont embarqués dans le moteur, qui relance cette étape quand ils changent.
    println!("cargo::rerun-if-changed=build.rs");
    let dossier = std::env::var_os("OUT_DIR").expect("OUT_DIR");
    let paquets = moteur::donnees::paquets().expect("les fichiers de donnees/ se rangent");
    for (nom, octets) in moteur::donnees::PAQUETS.iter().zip(paquets) {
        std::fs::write(Path::new(&dossier).join(format!("{nom}.bin")), octets).expect("écriture");
    }
}
