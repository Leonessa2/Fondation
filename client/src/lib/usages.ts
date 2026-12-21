// D970 (Preda, 14/12 : « il faut marquer sur les fiches objet où ils peuvent s'utiliser ») : où un objet sert,
// lu dans les données du jeu (recettes, Bâtiments-Véhicule, Centrale…) plutôt qu'écrit à la main, pour rester juste
// quand les données changent.
import textes from '../textes/fr.json';
import { lingotDesLignes } from './batiments';
import type { Donnees } from '../types/Donnees';
import { nomObjet } from './base.svelte';

const t = textes.jeu.usages;
const batiments: Record<string, { nom: string }> = textes.jeu.batiments;
const nomBatiment = (id: string) => batiments[id]?.nom ?? id;

/** Les endroits où cet objet s'utilise, sans doublon ; vide si rien de connu. */
export function ouSUtilise(c: Donnees, objet: string): string[] {
  const lieux = new Set<string>();
  const fiche = c.objets.objet.find((o) => o.id === objet);
  const categorie = fiche?.categorie ?? '';
  const p = c.production;

  // La chaîne de production.
  if (p.raffinerie.entree === objet || categorie === 'roche' || (p.raffinerie.matiere ?? []).some((m) => m.entree === objet)) lieux.add(nomBatiment('raffinerie'));
  if (p.fonderie.recette.some((r) => r.entree === objet)) lieux.add(nomBatiment('fonderie'));
  if (p.faconneuse.recette.some((r) => r.entrees.some((i) => i.objet === objet)) || lingotDesLignes(c, objet)) lieux.add(nomBatiment('faconneuse'));
  if (p.assembleuse.recette.some((r) => r.entrees.some((i) => i.objet === objet))) lieux.add(nomBatiment('assembleuse'));
  if (p.constructeur.recette.some((r) => r.entrees.some((i) => i.objet === objet))) lieux.add(nomBatiment('constructeur'));
  if (p.chantier.recette.some((r) => r.entrees.some((i) => i.objet === objet))) lieux.add(nomBatiment('chantier'));
  if (p.recycleur.objet === objet || p.recycleur.broyables.includes(objet)) lieux.add(nomBatiment('recycleur'));
  if (categorie === 'piece') lieux.add(t.retaper);

  // D1433 : les denrées de la Cuisine, ses machines, et ses plats, qui nourrissent les Marines.
  if (c.cuisine.denree.some((x) => x.objet === objet) || c.cuisine.machine.some((m) => m.id === objet) || [c.cuisine.regles.huile, c.cuisine.regles.eau].includes(objet)) lieux.add(nomBatiment('cuisine'));
  // La Centrale, l'Excavation, le Commandement.
  if (categorie === 'combustible') lieux.add(t.chaudieres);
  if (categorie === 'equipement') lieux.add(t.lignes_centrale);
  if (categorie === 'outil') lieux.add(t.outils_centrale);
  if (categorie === 'robot') lieux.add(nomBatiment('foreuse'));
  if (objet.startsWith('robx_')) lieux.add(t.maintenance);
  if (categorie === 'baie' || categorie === 'personnel') lieux.add(nomBatiment('commandement'));

  // Les véhicules : un Bâtiment-Véhicule, ou ce qui se range dans l'un d'eux.
  if (c.flottes.equipement.some((e) => e.id === objet)) lieux.add(t.batiment_vehicule);
  for (const e of c.flottes.equipement) {
    if (e.accepte.includes(objet)) lieux.add(`${t.vehicule} ${nomObjet(e.id)}`);
  }

  // Le reste, par catégorie.
  if (categorie === 'defense' || objet.startsWith('tourelle_')) lieux.add(nomBatiment('perimetre'));
  if (categorie === 'munition') lieux.add(t.munitions);
  if (categorie === 'vaisseau') lieux.add(nomBatiment('spatioport'));
  if (categorie === 'kit') lieux.add(t.kit);
  if (categorie === 'module') lieux.add(t.module);
  if (categorie === 'document') lieux.add(t.document);
  if (categorie === 'train') lieux.add(t.train);
  return [...lieux];
}
