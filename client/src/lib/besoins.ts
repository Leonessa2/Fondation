// D1790 : ce qui manque à la colonie en ce moment et se vend en Métropole. L'annuaire marque les enseignes qui l'ont, et
// leur vitrine le met devant. Seulement là : aucun écran de la base ne pousse vers une boutique (D1560).

import { attentes, aUneFile } from './ateliers';
import { AUTONOMIE_COURTE_H, munitionsManquantes } from './batiments';
import { enStock } from './base.svelte';
import { besoins as besoinsCuisine, ligneCuisine, lignesCuisine, niveauCuisine } from './cuisine';
import { manquants, PAS, PROPULSION } from './flottes';
import type { Donnees } from '../types/Donnees';
import type { IdBatiment } from '../types/IdBatiment';
import type { VueBase } from '../types/VueBase';

/** Les objets qui manquent, qui s'achètent, et qu'aucun cargo n'apporte déjà. */
export function objetsManquants(vue: VueBase, catalogue: Donnees): Set<string> {
  const la = (b: IdBatiment) => vue.batiments.some((x) => x.id === b && x.connecte);
  const manque = new Set<string>();
  /** Un objet à poser ou à monter : rien à acheter s'il attend à l'Entrepôt. */
  const aPoser = (objet: string) => {
    if (enStock(objet) < 1) manque.add(objet);
  };

  // La Centrale : le combustible qu'elle brûle, et l'étage vide d'une ligne commencée.
  if (la('centrale')) {
    const b = vue.bilan;
    const aSec = b.centrale.lignes.some((l) => l.chaudieres_a_sec > 0);
    if (aSec || (b.autonomie_h !== undefined && b.autonomie_h < AUTONOMIE_COURTE_H)) {
      const brule = Object.entries(b.centrale.combustibles_kg_h).filter(([, kg]) => (kg ?? 0) > 0);
      for (const c of brule.length > 0 ? brule.map(([c]) => c) : ['charbon']) aPoser(c);
    }
    for (const l of vue.etat.centrale.lignes) {
      const etages = { pompe_1: l.pompes, chaudiere_1: l.chaudieres, turbine_1: l.turbines };
      const vide = (e: (number | null)[]) => e.every((x) => x === null);
      if (Object.values(etages).every(vide)) continue;
      for (const [objet, e] of Object.entries(etages)) if (e.length > 0 && vide(e)) aPoser(objet);
    }
  }
  if (la('commandement') && vue.bilan.cpu_utilise > vue.bilan.cpu_total) aPoser('baie_1');
  if (la('foreuse') && vue.etat.foreuse.robots.length === 0) aPoser('robx_1');
  if (la('perimetre')) for (const o of munitionsManquantes(vue)) aPoser(o);
  // Les ateliers et la Cuisine : ce que leurs commandes attendent.
  for (const b of vue.batiments) if (b.connecte && aUneFile(b.id)) for (const o of attentes(catalogue, vue, b.id)) manque.add(o);
  if (la('cuisine')) {
    for (let i = 0; i < lignesCuisine(niveauCuisine(vue)); i++) {
      const recette = ligneCuisine(vue, i).recette;
      if (recette) for (const [o, q] of besoinsCuisine(vue, recette)) if ((vue.etat.entrepot[o] ?? 0) + 1e-6 < q) manque.add(o);
    }
  }
  // Les véhicules qui ne peuvent pas partir.
  for (const v of [...vue.etat.hangar, ...vue.etat.flottes.flatMap((f) => f.vaisseaux)]) {
    for (const m of manquants(v)) {
      const choix = m === PROPULSION ? ['veh_moteur', 'veh_turbine'] : m === PAS ? catalogue.flottes.unites.deplacement.map((p) => p.id) : [m];
      if (choix.every((o) => enStock(o) < 1)) manque.add(choix[0]);
    }
  }

  const enRoute = new Set(vue.etat.commandes.filter((c) => c.achat).flatMap((c) => (c.lignes.length > 0 ? c.lignes : [c]).map((l) => l.objet)));
  const vendus = new Set(catalogue.metropole.article.filter((a) => a.achat != null).map((a) => a.objet));
  return new Set([...manque].filter((o) => vendus.has(o) && !enRoute.has(o)));
}
