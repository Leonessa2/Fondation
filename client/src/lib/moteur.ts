// Le moteur de règles (Rust compilé en WebAssembly) : les mêmes calculs que le serveur.
// Il n'est téléchargé que par les écrans de jeu.

import type { AtelierBras } from '../types/AtelierBras';
import type { Bilan } from '../types/Bilan';
import type { BilanCarburant } from '../types/BilanCarburant';
import type { Refus } from '../types/Refus';
import type { Donnees } from '../types/Donnees';
import type { EcranDefense } from '../types/EcranDefense';
import type { Estimation } from '../types/Estimation';
import type { EstimationVague } from '../types/EstimationVague';
import type { Deroule } from '../types/Deroule';
import type { EpreuveSemaine } from '../types/EpreuveSemaine';
import type { EtatBase } from '../types/EtatBase';
import type { Jugement } from '../types/Jugement';
import type { Ligue } from '../types/Ligue';
import type { Reponse } from '../types/Reponse';
import type { Chaine } from '../types/Chaine';
import type { Ingredient } from '../types/Ingredient';
import type { FusionKits } from '../types/FusionKits';
import type { PlanMontage } from '../types/PlanMontage';
import type { PrixMarche } from '../types/PrixMarche';
import type { ResumeCombat } from '../types/ResumeCombat';
import type { Vaisseau } from '../types/Vaisseau';
import type { StockExotique } from '../types/StockExotique';
import type { CommandeVille } from '../types/CommandeVille';
import type { EssaiTournee } from '../types/EssaiTournee';
import type { GesteTournee } from '../types/GesteTournee';
import type { Trajet } from '../types/Trajet';
import type { VueBase } from '../types/VueBase';
import * as module from '../moteur-wasm/moteur_wasm.js';
import { fichierMoteur } from './moteur-fichier';

export interface Moteur {
  version: string;
  /** Tous les chiffres du jeu (donnees/*.toml), tels que Teide les voit. */
  catalogue: Donnees;
  /** Les chiffres vus d'une planète ouverte : sa carte, ses villes, son minerai propre (D684). */
  catalogueDe(planete: string): Donnees;
  /** La vue complète de la base à l'instant donné (secondes), calculée par les vraies règles. */
  vue(etatJson: string, maintenant: number): VueBase | null;
  /** Le bilan d'un état tel quel : pour les aperçus (« si je règle la charge à 70 %… »). */
  bilan(etat: EtatBase): Bilan | null;
  /** Le trajet que ferait une flotte partie maintenant (aucun : inaccessible par la terre). */
  trajet(etatJson: string, flotte: number, x: number, y: number, maintenant: number): Trajet | null;
  /** D1462 : le carburant du trajet, du retour et du plein le plus proche (aucun : pas de moteur, ou prise en main). */
  /** D2035 : pourquoi cette flotte n'a pas de trajet vers ce point. */
  refusTrajet(etatJson: string, flotte: number, x: number, y: number, maintenant: number): Refus | null;
  /** Le prix total le plus bas et le plus haut d'une annonce au Comptoir (aucun : l'objet ne s'y vend pas). */
  bornesComptoir(planete: string, objet: string, quantite: number): [number, number] | null;
  /** D2054 : les prix permis d'une unité à l'étal d'une station, dans cette monnaie. */
  bornesEtal(planete: string, objet: string, cours: number): [number, number] | null;
  bilanCarburant(etatJson: string, flotte: number, x: number, y: number, maintenant: number): BilanCarburant | null;
  /** D1458 : les cases inondées par les barrages rompus (1 : lente, 2 : fermée) ; vide s'ils tiennent. */
  crue(etatJson: string, maintenant: number): Uint8Array;
  /** D966 : les cases (480 × 300, 1 : atteignable) qu'une flotte au sol peut atteindre ; vide pour une flotte qui vole. */
  atteignables(etatJson: string, flotte: number, maintenant: number): Uint8Array;
  /** D1432 : l'attaque d'une ruche jouée à blanc : les deux camps et les chances (aucune : la ruche est détruite). */
  estimerAttaque(etatJson: string, flotte: number, ruche: number, maintenant: number): Estimation | null;
  /** D1437 : les chances de la base contre sa vague (aucune : pas de vague). */
  estimerVague(etatJson: string): EstimationVague | null;
  /** D2061 : tout ce que montre l'écran de la défense de la colonie. */
  ecranDefense(etat: EtatBase): EcranDefense | null;
  /** D1549 : l'épreuve de la semaine d'une ligue, et ce que vaut une réponse. */
  epreuveLigue(ligue: Ligue, maintenant: number): EpreuveSemaine | null;
  jugerEpreuve(ligue: Ligue, maintenant: number, reponse: Reponse): Jugement | null;
  /** D1859 : ce que donnerait cette tournée du train, ou pourquoi elle ne part pas ; et la ligne régulière. */
  essayerTournee(etatJson: string, gestes: GesteTournee[], maintenant: number): EssaiTournee | null;
  ligneReguliere(etatJson: string): GesteTournee[];
  /** D1606 : les fusions d'un kit de véhicule avec les kits de la base, du niveau 2 au plus haut. */
  fusionsKit(etat: EtatBase, kit: string): FusionKits[];
  /** D1628 : un plan de montage du Constructeur, déroulé dans le temps (en parts du montage d'usine). */
  deroulerMontage(recette: string, plan: PlanMontage): Deroule | null;
  /** D1628 : le plan que l'écran ouvre d'abord pour cet objet. */
  proposerMontage(etat: EtatBase, recette: string): PlanMontage | null;
  /** D1628 : les plans de la base : recette → [temps en part du montage d'usine, étoiles]. */
  plansMontage(etat: EtatBase): Record<string, [number, number]>;
  /** D1632 : ce que l'écran des bras de l'Assembleuse ouvre pour cette recette (rien : elle ne se programme pas). */
  atelierBras(etat: EtatBase, recette: string): AtelierBras | null;
  /** D1632 : les recettes de l'Assembleuse qui se programment. */
  programmables(etat: EtatBase): string[];
  /** D1632 : les programmes de la base : recette → [temps en part du montage d'usine, étoiles]. */
  programmes(etat: EtatBase): Record<string, [number, number]>;
  /** D1617 : ce que les ateliers et les compagnies attendent : objet → quantité. */
  reserveAteliers(etat: EtatBase): Record<string, number>;
  /** D1624 : combien de lignes du sous-sol gagneraient à changer de profondeur. */
  lignesARepartir(etat: EtatBase, maintenant: number): number;
  /** D1618 : ce que cet atelier attend et que plus rien ne prépare. */
  attenduPar(etat: EtatBase, batiment: string): Ingredient[];
  /** D1613 : ce qu'il faut préparer, atelier par atelier, pour une commande. */
  chaineAtelier(etat: EtatBase, batiment: string, recette: string, quantite: number): Chaine | null;
  /** Les prix du jour d'une Métropole, de n'importe quelle planète (D585). */
  marche(ville: string, maintenant: number, stocks: Record<string, StockExotique>): PrixMarche[];
  commandes(ville: string, maintenant: number): CommandeVille[];
  /** D844 : pour chaque zone des étrangers de la ville, les Superviseurs qui ont en vue la route d'approche. */
  /** D1112 : le résumé de combat d'une structure (sa sorte, son niveau, ses tourelles — aucune : celles de sa fiche —,
   *  son état). */
  resumeStructure(planete: string, sorte: string, niveau: number, tourelles: string[], etatPct: number): ResumeCombat | null;
  /** D1112 : le niveau d'une couvée comme structure (la somme des niveaux de ses bâtiments). */
  niveauCouvee(planete: string, niveau: number): number;
  /** D1112 : les bâtiments d'État dont les niveaux s'ajoutent pour faire celui d'une structure. */
  batimentsStructure(planete: string, sorte: string): string[];
  /** D1112 : le résumé de combat d'un véhicule, le même que celui des structures. */
  resumeVehicule(planete: string, v: Vaisseau): ResumeCombat | null;
}

let chargement: Promise<Moteur> | null = null;

function lire<T>(texte: string): T | null {
  return texte === '' ? null : (JSON.parse(texte) as T);
}

export function chargerMoteur(): Promise<Moteur> {
  chargement ??= fichierMoteur().then(async (fichier) => {
    await module.default({ module_or_path: fichier });
    const catalogues = new Map<string, Donnees>();
    const catalogueDe = (planete: string): Donnees => {
      let c = catalogues.get(planete);
      if (c === undefined) {
        const lu = lire<Donnees>(module.catalogue(planete));
        if (lu === null) throw new Error('catalogue du moteur illisible');
        c = lu;
        catalogues.set(planete, c);
      }
      return c;
    };
    return {
      version: module.version_moteur(),
      catalogue: catalogueDe('teide'),
      catalogueDe,
      vue: (etatJson, maintenant) => lire<VueBase>(module.vue_base(etatJson, maintenant)),
      bilan: (etat) => lire<Bilan>(module.bilan_base(JSON.stringify(etat))),
      trajet: (etatJson, flotte, x, y, maintenant) =>
        lire<Trajet>(module.trajet_flotte(etatJson, flotte, x, y, maintenant)),
      refusTrajet: (etatJson, flotte, x, y, maintenant) => lire<Refus>(module.refus_trajet(etatJson, flotte, x, y, maintenant)),
      bornesEtal: (planete, objet, cours) => lire<[number, number]>(module.bornes_etal(planete, objet, cours)),
      bornesComptoir: (planete, objet, quantite) => lire<[number, number]>(module.bornes_comptoir(planete, objet, quantite)),
      bilanCarburant: (etatJson, flotte, x, y, maintenant) =>
        lire<BilanCarburant>(module.bilan_carburant(etatJson, flotte, x, y, maintenant)),
      crue: (etatJson, maintenant) => module.cases_crue(etatJson, maintenant),
      atteignables: (etatJson, flotte, maintenant) => module.cases_atteignables(etatJson, flotte, maintenant),
      estimerAttaque: (etatJson, flotte, ruche, maintenant) =>
        lire<Estimation>(module.estimer_attaque(etatJson, flotte, ruche, maintenant)),
      estimerVague: (etatJson) => lire<EstimationVague>(module.estimer_vague(etatJson)),
      ecranDefense: (etat) => lire<EcranDefense>(module.ecran_defense(JSON.stringify(etat))),
      epreuveLigue: (ligue, maintenant) => lire<EpreuveSemaine>(module.epreuve_ligue(ligue, maintenant)),
      jugerEpreuve: (ligue, maintenant, reponse) => lire<Jugement>(module.juger_epreuve(ligue, maintenant, JSON.stringify(reponse))),
      essayerTournee: (etatJson, gestes, maintenant) => lire<EssaiTournee>(module.essayer_tournee(etatJson, JSON.stringify(gestes), maintenant)),
      ligneReguliere: (etatJson) => lire<GesteTournee[]>(module.ligne_reguliere(etatJson)) ?? [],
      reserveAteliers: (etat) => lire<Record<string, number>>(module.reserve_ateliers(JSON.stringify(etat))) ?? {},
      lignesARepartir: (etat, maintenant) => module.lignes_a_repartir(JSON.stringify(etat), maintenant),
      attenduPar: (etat, batiment) => lire<Ingredient[]>(module.attendu_par(JSON.stringify(etat), batiment)) ?? [],
      chaineAtelier: (etat, batiment, recette, quantite) => lire<Chaine>(module.chaine_atelier(JSON.stringify(etat), batiment, recette, quantite)),
      fusionsKit: (etat, kit) => lire<FusionKits[]>(module.fusions_kit(JSON.stringify(etat), kit)) ?? [],
      deroulerMontage: (recette, plan) => lire<Deroule>(module.derouler_montage(recette, JSON.stringify(plan))),
      proposerMontage: (etat, recette) => lire<PlanMontage>(module.proposer_montage(JSON.stringify(etat), recette)),
      plansMontage: (etat) => lire<Record<string, [number, number]>>(module.plans_montage(JSON.stringify(etat))) ?? {},
      atelierBras: (etat, recette) => lire<AtelierBras>(module.atelier_bras(JSON.stringify(etat), recette)),
      programmables: (etat) => lire<string[]>(module.programmables(JSON.stringify(etat))) ?? [],
      programmes: (etat) => lire<Record<string, [number, number]>>(module.programmes(JSON.stringify(etat))) ?? {},
      commandes: (ville, maintenant) => lire<CommandeVille[]>(module.commandes_ville(ville, maintenant)) ?? [],
      resumeStructure: (planete, sorte, niveau, tourelles, etatPct) =>
        lire<ResumeCombat>(module.resume_structure(planete, sorte, niveau, JSON.stringify(tourelles), etatPct)),
      niveauCouvee: (planete, niveau) => module.niveau_couvee(planete, niveau),
      batimentsStructure: (planete, sorte) => lire<string[]>(module.batiments_structure(planete, sorte)) ?? [],
      resumeVehicule: (planete, v) => lire<ResumeCombat>(module.resume_vehicule(planete, JSON.stringify(v))),
      marche: (ville, maintenant, stocks) => lire<PrixMarche[]>(module.marche_ville(ville, maintenant, JSON.stringify(stocks))) ?? [],
    };
  });
  // Coupure pendant le téléchargement : « Réessayer » le redemande.
  chargement.catch(() => (chargement = null));
  return chargement;
}
