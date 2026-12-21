//! `simuler --vagues` : quelles tourelles repoussent une vague de l'Essaim, selon le niveau de la ruche. Chaque case
//! joue 40 vagues (munitions à volonté) et dit combien sont repoussées et les dégâts moyens.

use moteur::combat::jouer_vague;
use moteur::donnees::Donnees;
use moteur::etat::EtatBase;

pub fn tableau(d: &Donnees) {
    let r = &d.flottes.combat;
    println!(
        "Vagues repoussées sur 40 (dégâts moyens), selon les tourelles et le niveau de la ruche :"
    );
    print!("{:<28}", "tourelles");
    for niveau in 1..=r.niveaux {
        print!(" | ruche {niveau:<10}");
    }
    println!();
    // D941 : les générations qui existent (Gen II au plus, D903).
    for generation in 0..d.flottes.tourelles.puissance.len() as u8 {
        for nombre in [3usize, 4, 6] {
            let objet = format!("tourelle_magique_{generation}");
            let mut etat = EtatBase::neuve(0);
            etat.tutoriel = moteur::etat::TUTO_LIBRE;
            etat.tourelles = vec![objet.clone(); nombre];
            etat.ajouter("perimetre:munitions_magique", 10_000.0);
            print!("{:<28}", format!("{nombre} × {objet}"));
            for niveau in 1..=r.niveaux {
                // La ruche 0 naît à couvees_depuis : son âge donne le niveau voulu.
                let instant = etat.couvees_depuis + (niveau as i64 - 1) * r.palier_s + 60;
                let (mut repoussees, mut degats) = (0, 0.0);
                for k in 0..40 {
                    let c = jouer_vague(d, &etat, 0, instant + k * 7919);
                    if let Some(def) = c.defense {
                        repoussees += usize::from(def.repoussee);
                        degats += def.degats_pct;
                    }
                }
                print!(" | {repoussees:>2}/40 ({:>4.1} %)", degats / 40.0);
            }
            println!();
        }
    }
}
