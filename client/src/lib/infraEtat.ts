// D1193 (Jonathan, 18/12) : l'infrastructure d'une structure d'État : « un bâtiment Chantier pour les réparations, une
// Enceinte pour les tourelles, le bouclier, le radar et les munitions, une Caserne pour les unités, un Dépôt pour stocker
// items et liquides, un Commandement pour y mettre des androïdes afin d'avoir du CPU ». La Capitale et les Métropoles les
// ont au niveau de leur ville (chantiers.toml : rempart, etat_*) ; une infrastructure de la carte à un niveau fixe.
import type { LigneBatiment } from '../pages/jeu/LignesBatiments.svelte';
import textes from '../textes/fr.json';
import type { ChantierEtat } from '../types/ChantierEtat';
import {
  CASERNE_ETAT,
  COMMANDEMENT_ETAT,
  DEPOT_ETAT,
  effetEtat,
  ENCEINTE_ETAT,
  niveauEtat,
  niveauMaxEtat,
  REMPART,
  reparationVilles,
} from './batimentsEtat';
import { texteChantier } from './chantierEtat';
import { nombre, remplir } from './format';
import { BANNIERES, IMAGES } from './images';

export type OptionsInfra = {
  /** Son Chantier (robots, plaques), s'il en a un. */
  chantier: ChantierEtat | null;
  etatPct: number;
  maintenant: number;
  tourelles: number;
  /** La page d'un bâtiment, s'il en a une. */
  vers?: Partial<Record<'chantier' | 'enceinte' | 'caserne' | 'depot' | 'commandement', string>>;
  /** Un niveau fixe pour chaque bâtiment (une infrastructure de la carte) ; sinon celui de la ville. */
  niveauFixe?: number;
  /** Ce que dit chaque bâtiment de son état (sinon « en service »). */
  etats?: Partial<Record<'enceinte' | 'caserne' | 'depot' | 'commandement', string>>;
};

/** Les cinq bâtiments de l'infrastructure d'une ville (`region` : son id) ou d'une infrastructure. */
export function lignesInfrastructure(region: string, o: OptionsInfra): LigneBatiment[] {
  const t = textes.jeu.batiments_etat;
  const hs = o.etatPct <= 0;
  const service = hs ? t.hors_service : t.en_service;
  const niv = (id: string) =>
    o.niveauFixe != null ? remplir(t.niv, { n: o.niveauFixe, max: o.niveauFixe }) : remplir(t.niv, { n: niveauEtat(id, region), max: niveauMaxEtat(id) });
  const pct = (id: string) => nombre(o.niveauFixe != null ? (effetEtat(id, region, 0) ?? 100) : (effetEtat(id, region) ?? 100));
  return [
    {
      id: 'chantier',
      image: BANNIERES.chantier,
      nom: t.chantier.nom,
      niveau: niv(REMPART),
      role: t.chantier.role,
      etat: o.chantier ? remplir(textes.jeu.chantier_etat.robots, { n: o.chantier.robots }) : service,
      pouvoir: o.chantier ? texteChantier(o.chantier, o.etatPct, 'capitale', o.maintenant) : remplir(t.pouvoirs.chantier, { v: nombre(reparationVilles(region), 1) }),
      ok: !hs && (o.chantier == null || o.chantier.robots > 0),
      vers: o.vers?.chantier,
      gros: o.chantier ? { val: nombre(o.chantier.plaques), lib: textes.jeu.chantier_etat.plaques_court } : undefined,
    },
    {
      id: 'enceinte',
      image: BANNIERES.perimetre,
      nom: t.enceinte.nom,
      niveau: niv(ENCEINTE_ETAT),
      role: t.enceinte.role,
      etat: o.etats?.enceinte ?? service,
      pouvoir: remplir(t.pouvoirs.enceinte, { pct: pct(ENCEINTE_ETAT), tourelles: o.tourelles }),
      ok: !hs,
      vers: o.vers?.enceinte,
      jauge: { lib: t.etat, val: `${nombre(o.etatPct)} %`, pct: o.etatPct, couleur: o.etatPct < 100 ? '#ffb547' : '#5fe0a0' },
    },
    {
      id: 'caserne',
      image: IMAGES.predaciens,
      nom: t.caserne.nom,
      niveau: niv(CASERNE_ETAT),
      role: t.caserne.role,
      etat: o.etats?.caserne ?? service,
      pouvoir: remplir(t.pouvoirs.caserne, { pct: pct(CASERNE_ETAT) }),
      ok: !hs,
      vers: o.vers?.caserne,
    },
    {
      id: 'depot',
      image: BANNIERES.entrepot,
      nom: t.depot.nom,
      niveau: niv(DEPOT_ETAT),
      role: t.depot.role,
      etat: o.etats?.depot ?? service,
      pouvoir: remplir(t.pouvoirs.depot, { pct: pct(DEPOT_ETAT) }),
      ok: !hs,
      vers: o.vers?.depot,
    },
    {
      id: 'commandement',
      image: BANNIERES.commandement,
      nom: t.commandement.nom,
      niveau: niv(COMMANDEMENT_ETAT),
      role: t.commandement.role,
      etat: o.etats?.commandement ?? service,
      pouvoir: remplir(t.pouvoirs.commandement, { pct: pct(COMMANDEMENT_ETAT) }),
      ok: !hs,
      vers: o.vers?.commandement,
    },
  ];
}
