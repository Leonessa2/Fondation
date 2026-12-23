// Les deux chiffres d'un bâtiment, en haut à droite de sa page (maquette v4, D577) : ce qu'il fait,
// puis ce qu'il consomme (ou, pour la Centrale, la base et le combustible ; pour le Quai et la Tour
// de drones, sans chiffre de travail, ce que donnera le niveau suivant).
import { nomObjet } from './base.svelte';
import { ligneCuisine, lignesCuisine } from './cuisine';
import { ligneSauvee, nbLignesFaconneuse, piecesParLigne } from './faconneuse';
import { AUTONOMIE_COURTE_H, type Portrait, uniteCadence } from './batiments';
import { courantPossible } from './courant';
import { duree, nombre, poids, remplir } from './format';
import textes from '../textes/fr.json';
import type { Donnees } from '../types/Donnees';
import type { VueBase } from '../types/VueBase';

export type Chiffre = { libelle: string; valeur: string; unite: string; sous: string; ton?: 'vert' | 'orange' | 'rouge' };

const t = textes.jeu.page_batiment.chiffres;

/** Un nombre de MW ou de kg/h, avec une décimale seulement quand elle compte. */
function court(n: number): string {
  return nombre(n, Math.abs(n) < 10 && Math.abs(n % 1) >= 0.05 ? 1 : 0);
}

function tonnes(kg: number): string {
  return nombre(kg / 1000, 1);
}

/** D1559 : ce que garde le bâtiment, en pour cent de ce qu'il peut garder. */
function stockageRempli(vue: VueBase, id: string): Chiffre {
  const s = vue.batiments.find((b) => b.id === id)?.stockage;
  const part = s && s.capacite_kg > 0 ? (s.poids_kg / s.capacite_kg) * 100 : 0;
  return {
    libelle: t.stockage_rempli,
    valeur: part >= 99.5 && part < 100 - 1e-6 ? '99' : nombre(part),
    unite: '%',
    sous: s ? remplir(t.sur, { max: poids(s.capacite_kg) }) : '',
    ton: part >= 100 - 1e-6 ? 'rouge' : part >= 90 ? 'orange' : undefined,
  };
}

export function chiffresTete(vue: VueBase, catalogue: Donnees, p: Portrait): Chiffre[] {
  const b = vue.bilan;
  const id = p.id;
  const fiche = p.fiche;
  const energie: Chiffre = {
    libelle: t.energie,
    valeur: court(b.consommation_mw[id] ?? fiche.consommation_mw),
    unite: 'MW',
    sous: t.consommee,
  };

  if (id === 'centrale') {
    // Avec le courant de l'abonnement, comme en haut de l'écran.
    const net = b.centrale.net_mw + b.reseau_mw;
    const marge = net - b.demande_mw;
    const possible = courantPossible(vue);
    const centrale = vue.etat.centrale;
    const brule = centrale.priorites.find((c) => (centrale.stock[c] ?? 0) > 1e-9) ?? null;
    return [
      {
        libelle: t.base,
        valeur: `${court(b.demande_mw)} / ${court(net)}`,
        unite: 'MW',
        sous: remplir(marge >= 0 ? t.marge : t.manque, { mw: court(Math.abs(marge)) }),
        ton: marge < 0 ? 'rouge' : possible - b.demande_mw < possible * 0.1 ? 'orange' : 'vert',
      },
      {
        libelle: brule === null ? t.combustible : nomObjet(brule),
        valeur: b.autonomie_h === undefined ? '—' : duree(b.autonomie_h * 3600),
        unite: '',
        sous: b.autonomie_h === undefined ? t.rien_ne_brule : t.autonomie,
        ton: b.autonomie_h !== undefined && b.autonomie_h < AUTONOMIE_COURTE_H ? 'orange' : undefined,
      },
    ];
  }

  if (id === 'commandement') {
    return [
      {
        libelle: t.cpu_base,
        valeur: `${b.cpu_utilise} / ${b.cpu_total}`,
        unite: '',
        sous: remplir(t.utilise, { n: nombre(b.cpu_total > 0 ? (b.cpu_utilise / b.cpu_total) * 100 : 0) }),
        ton: b.cpu_utilise > b.cpu_total ? 'rouge' : undefined,
      },
      energie,
    ];
  }

  if (id === 'entrepot') {
    const part = b.entrepot_capacite_kg > 0 ? (b.entrepot_kg / b.entrepot_capacite_kg) * 100 : 0;
    const reste = b.entrepot_capacite_kg - b.entrepot_kg;
    const signe = b.entrepot_kg_h >= 0 ? '+' : '−';
    return [
      {
        libelle: t.rempli,
        valeur: `${tonnes(b.entrepot_kg)} / ${tonnes(b.entrepot_capacite_kg)}`,
        unite: 't',
        sous: `${nombre(part)} % · ${signe}${court(Math.abs(b.entrepot_kg_h))} kg/h`,
        ton: part >= 100 ? 'rouge' : part >= 90 ? 'orange' : undefined,
      },
      b.entrepot_kg_h > 0.01 && reste > 0
        ? { libelle: t.plein_dans, valeur: duree((reste / b.entrepot_kg_h) * 3600), unite: '', sous: t.au_rythme }
        : { libelle: t.plein_dans, valeur: '—', unite: '', sous: t.rien_n_entre },
    ];
  }

  const machine = b.machines[id];
  if (id === 'foreuse' && machine) {
    const robots = vue.etat.foreuse.robots.length;
    return [
      {
        libelle: t.production,
        valeur: `+${court(machine.debit_h)}`,
        unite: 'kg/h',
        sous: remplir(robots === 1 ? t.robot_1 : t.robots_n, { n: robots }),
      },
      // D1551, D1557 : pas de places libres ; ce qui arrête l'Excavation, c'est son stockage plein.
      stockageRempli(vue, id),
    ];
  }
  // D1148 : les chiffres de la maquette de l'atelier : la fonte et les coulées de la Fonderie ; la production en pièces
  // et les lignes prêtes de la Façonneuse.
  if (id === 'fonderie' && machine) {
    const parCoulee = catalogue.production.fonderie.minerai_par_lingot;
    const coulees = machine.capacite_h / parCoulee;
    return [
      { libelle: t.fonte, valeur: court(machine.capacite_h), unite: 'kg/h', sous: remplir(t.fonte_sous, { n: fiche.niveau }) },
      {
        libelle: t.coulees,
        valeur: nombre(coulees, 1),
        unite: '/h',
        sous: coulees > 0 ? remplir(t.coulees_sous, { temps: duree(3600 / coulees) }) : '',
      },
    ];
  }
  if (id === 'faconneuse' && machine) {
    const n = nbLignesFaconneuse(fiche.niveau);
    const pretes = Array.from({ length: n }, (_, i) => ligneSauvee(vue, i)).filter((l) => l !== null).length;
    const lignes = piecesParLigne(vue).filter((x) => x > 1e-6);
    const suivante = n < 11 ? n * 10 : null;
    return [
      {
        libelle: t.production_pieces,
        valeur: `+${court(lignes.reduce((s, x) => s + x, 0))}`,
        unite: t.pieces_h,
        sous: remplir(lignes.length > 1 ? t.lignes_en_prod_n : t.lignes_en_prod, { n: lignes.length }),
      },
      {
        libelle: t.lignes_pretes,
        valeur: String(pretes),
        unite: `/ ${n}`,
        sous: suivante === null ? t.toutes : remplir(t.suivante, { n: suivante }),
      },
    ];
  }
  // D1433 : la Cuisine : ses rations par heure, ses lignes prêtes (maquette v5.4).
  if (id === 'cuisine') {
    const n = lignesCuisine(fiche.niveau);
    const lignes = Array.from({ length: n }, (_, i) => ligneCuisine(vue, i));
    const r = catalogue.cuisine.regles;
    return [
      { libelle: t.production_pieces, valeur: `+${court(machine?.debit_h ?? 0)}`, unite: textes.jeu.cuisine.unite, sous: remplir(t.lignes_en_prod, { n: lignes.filter((l) => l.serie).length }) },
      { libelle: t.lignes_pretes, valeur: String(lignes.filter((l) => l.recette).length), unite: `/ ${n}`, sous: n < r.lignes_max ? remplir(t.suivante, { n: n * r.lignes_niveaux }) : t.toutes },
    ];
  }
  if (machine) {
    return [
      {
        libelle: t.capacite,
        valeur: court(machine.capacite_h),
        unite: uniteCadence(vue, id),
        sous: remplir(t.utilisation, {
          n: nombre(machine.capacite_h > 0 ? (machine.debit_h / machine.capacite_h) * 100 : 0),
        }),
      },
      energie,
    ];
  }

  if (id === 'chantier') {
    const r = catalogue.batiments.regles;
    const n = fiche.niveau * r.chantier_vitesse_par_niveau * 100;
    return [{ libelle: t.ameliorations, valeur: nombre(n), unite: '%', sous: t.plus_rapides }, energie];
  }
  if (id === 'fusionneur') {
    const f = catalogue.production.fusionneur;
    return [
      {
        libelle: t.regle,
        valeur: `${f.nombre} → 1`,
        unite: '',
        sous: remplir(f.saut === 1 ? t.generation_1 : t.generations_n, { n: f.saut }),
      },
      energie,
    ];
  }
  if (id === 'spatioport') {
    // D1328 : il raccourcit aussi les améliorations des véhicules (l'Atelier n'est plus un bâtiment de la colonie).
    const n = fiche.niveau * catalogue.batiments.regles.atelier_vitesse_par_niveau * 100;
    return [
      { libelle: t.flottes, valeur: String(vue.places.flottes), unite: '', sous: t.possibles },
      { libelle: t.ameliorations_vehicules, valeur: nombre(n), unite: '%', sous: t.plus_rapides },
      energie,
    ];
  }
  if (id === 'caserne') {
    // D1338 : ses recrues (des humains) ; un Marine en prend caserne_recrues_par_unite.
    const r = catalogue.batiments.regles;
    const niveau = fiche.niveau;
    const max = r.caserne_recrues_max + r.caserne_recrues_max_par_niveau * niveau;
    const parJour = r.caserne_recrues_h * (1 + r.caserne_recrues_par_niveau * niveau) * 24;
    const n = Math.floor(vue.etat.entrepot['caserne:recrue'] ?? 0);
    return [
      { libelle: t.recrues, valeur: `${n} / ${nombre(max)}`, unite: '', sous: remplir(t.recrues_jour, { n: nombre(parJour, 1) }) },
      { libelle: t.marine, valeur: nombre(r.caserne_recrues_par_unite), unite: t.recrues_unite, sous: t.par_marine },
      energie,
    ];
  }
  if (id === 'perimetre') {
    // D1543 : une tourelle louée tire aussi : sans elle, « 3 / 3 » faisait croire à une location perdue.
    const louees = vue.etat.locations.reduce((n, l) => n + (l.loue.genre === 'tourelle' && l.fin > vue.maintenant ? l.nombre : 0), 0);
    return [
      { libelle: t.tourelles, valeur: `${vue.etat.tourelles.length} / ${vue.places.tourelles}`, unite: '', sous: louees > 0 ? remplir(t.posees_louees, { n: louees }) : t.posees },
      energie,
    ];
  }

  // Le Quai et la Tour de drones : leur consommation, puis ce que donnera le niveau suivant.
  if (fiche.consommation_suivante_mw === undefined) return [energie];
  return [
    energie,
    {
      libelle: remplir(t.au_niveau, { n: fiche.niveau + 1 }),
      valeur: court(fiche.consommation_suivante_mw),
      unite: 'MW',
      sous: remplir(t.cpu, { avant: fiche.cpu, apres: fiche.cpu_suivant }),
    },
  ];
}
