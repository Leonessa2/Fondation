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
  if (p.constructeur.recette.some((r) => r.rayon !== 'pieges' && r.entrees.some((i) => i.objet === objet))) lieux.add(nomBatiment('constructeur'));
  // D2082 : les pièges se fabriquent au Chantier.
  if (p.chantier.recette.some((r) => r.entrees.some((i) => i.objet === objet)) || p.constructeur.recette.some((r) => r.rayon === 'pieges' && r.entrees.some((i) => i.objet === objet))) lieux.add(nomBatiment('chantier'));
  if (p.recycleur.objet === objet || p.recycleur.broyables.includes(objet)) lieux.add(nomBatiment('recycleur'));
  if (categorie === 'piece') lieux.add(t.retaper);

  // D1433 : les denrées de la Cuisine, ses machines, et ses plats, qui nourrissent les Marines.
  if (c.cuisine.denree.some((x) => x.objet === objet) || c.cuisine.machine.some((m) => m.id === objet) || objet === c.cuisine.regles.eau) lieux.add(nomBatiment('cuisine'));
  // La Centrale, l'Excavation, le Commandement.
  if (categorie === 'combustible') lieux.add(t.chaudieres);
  if (categorie === 'equipement') lieux.add(t.lignes_centrale);
  if (categorie === 'outil') lieux.add(t.outils_centrale);
  if (objet.startsWith('robx_') || categorie === 'mecha') lieux.add(nomBatiment('foreuse'));
  if (objet.startsWith('robx_')) lieux.add(t.maintenance);
  if (categorie === 'baie' || categorie === 'personnel') lieux.add(nomBatiment('commandement'));

  // Les véhicules : un Bâtiment-Véhicule, ou ce qui se range dans l'un d'eux.
  if (c.flottes.equipement.some((e) => e.id === objet)) lieux.add(t.batiment_vehicule);
  for (const e of c.flottes.equipement) {
    if (e.accepte.includes(objet)) lieux.add(`${t.vehicule} ${nomObjet(e.id)}`);
  }

  // Le reste, par catégorie.
  // D2083 : le radar de la colonie se pose au Commandement.
  if (objet.startsWith('radar_perimetre_')) lieux.add(nomBatiment('commandement'));
  else if (categorie === 'defense' || objet.startsWith('tourelle_')) lieux.add(nomBatiment('perimetre'));
  // D1746 : les munitions d'une tourelle, là où elle les prend : le Périmètre, ou le Poste de combat (D2018).
  if (c.flottes.tourelles.famille.some((f) => objet === `munitions_${f.id}`)) {
    lieux.add(nomBatiment('perimetre'));
    lieux.add(`${t.vehicule} ${nomObjet('veh_combat')}`);
  }
  // D1456 : les missiles, les machines des lignes et les moules, l'Hexatag, l'équipement des Marines.
  // D1818 : les contre-mesures sont au Périmètre.
  if (/^missile_(assaut|court)_/.test(objet)) lieux.add(nomBatiment('lance_missiles'));
  if (objet.startsWith('contremesure_')) lieux.add(nomBatiment('perimetre'));
  if (categorie === 'ligne') lieux.add(nomBatiment(objet === 'machine_bras' ? 'assembleuse' : objet.startsWith('moule_') ? 'fonderie' : 'faconneuse'));
  if (categorie === 'ia') lieux.add(nomBatiment('commandement'));
  if (objet === 'recrue') lieux.add(nomBatiment('caserne'));
  if (categorie === 'plan') lieux.add(nomBatiment('chantier'));
  if (categorie === 'vaisseau') lieux.add(nomBatiment('spatioport'));
  if (categorie === 'kit') lieux.add(t.kit);
  if (categorie === 'module') lieux.add(t.module);
  if (categorie === 'document') lieux.add(t.document);
  if (categorie === 'train') lieux.add(t.train);
  return [...lieux];
}

/** D1456 : à quoi sert un objet, en une phrase : la sienne, celle de sa famille (`plan_`, `arme_`…), sinon celle de sa
 *  catégorie. */
export function usageObjet(c: Donnees, objet: string): string {
  const f = textes.jeu.fiche;
  const siens: Record<string, string> = f.usages_objet;
  const familles: Record<string, string> = f.usages_famille;
  const categories: Record<string, string> = f.usages;
  const famille = Object.keys(familles).find((k) => objet.startsWith(`${k}_`));
  const categorie = c.objets.objet.find((o) => o.id === objet)?.categorie ?? '';
  return siens[objet] ?? siens[objet.replace(/_\d+$/, '')] ?? (famille ? familles[famille] : undefined) ?? categories[categorie] ?? '';
}

/** D1456 : ce que les recettes du jeu font avec cet objet (« Sert à fabriquer : … »), lu dans les données ; vide si rien. */
export function sertAFabriquer(c: Donnees, objet: string): string {
  const p = c.production;
  const sorties = new Set<string>();
  for (const r of [...p.faconneuse.recette, ...p.assembleuse.recette, ...p.constructeur.recette, ...p.chantier.recette])
    if (r.entrees.some((i) => i.objet === objet)) sorties.add(nomObjet(r.sortie));
  if (sorties.size === 0) return '';
  const liste = [...sorties];
  const max = 5;
  return textes.jeu.fiche.sert_a.replace('{liste}', liste.slice(0, max).join(', ') + (liste.length > max ? '…' : ''));
}
