// D1436 : les réglages de confort suivent le compte d'un appareil à l'autre. Ceux qui dépendent de la machine (qualité de
// la carte, visiophone replié) restent sur l'appareil.
import type { ReglagesCompte } from '../types/ReglagesCompte';
import { api } from './api';
import { favoris, garderFavoris } from './favoris.svelte';
import { activerConseils, ui } from './interface.svelte';
import { musique, reglerVolume } from './musique.svelte';
import { radio, taire } from './radio.svelte';
import { garderLus, rapports } from './rapports.svelte';
import { choisirTaille, reglages } from './reglages.svelte';
import { effets, reglerEffets } from './son.svelte';

/** Le compte dont les réglages sont sur cet appareil. */
const CLE_COMPTE = 'fondation.reglages.compte';
const NEUFS: ReglagesCompte = { texte: 100, conseils: true, musique: 0.6, effets: 0.5, favoris: [], tus: [], rapports_lus: [] };

const actuels = (): ReglagesCompte => ({
  texte: reglages.texte,
  conseils: ui.conseils,
  musique: musique.volume,
  effets: effets.volume,
  favoris: $state.snapshot(favoris.liste),
  tus: $state.snapshot(radio.tus),
  rapports_lus: $state.snapshot(rapports.lus),
});

function poser(r: ReglagesCompte): void {
  choisirTaille(r.texte);
  activerConseils(r.conseils);
  reglerVolume(r.musique);
  reglerEffets(r.effets);
  garderFavoris(r.favoris);
  taire(r.tus);
  garderLus(r.rapports_lus);
}

function autreCompte(pseudo: string): boolean {
  try {
    const avant = localStorage.getItem(CLE_COMPTE);
    localStorage.setItem(CLE_COMPTE, pseudo);
    return avant !== null && avant !== pseudo;
  } catch {
    return false;
  }
}

/** Lit les réglages du compte, puis garde chaque changement. Rend de quoi arrêter. À appeler dans un composant. */
export function suivreReglages(pseudo: string): () => void {
  let fini = false;
  let garde = '';
  let minuterie: ReturnType<typeof setTimeout> | undefined;
  let arreter = () => {};
  const envoyer = () => {
    clearTimeout(minuterie);
    minuterie = undefined;
    const r = actuels();
    const texte = JSON.stringify(r);
    if (texte === garde) return;
    api.garderReglages(r).then(
      () => (garde = texte),
      // Le changement reste sur l'appareil ; le prochain le renverra avec lui.
      (erreur) => console.error('Réglages non enregistrés', erreur),
    );
  };
  const partir = () => {
    if (minuterie !== undefined && document.hidden) envoyer();
  };
  api.reglages().then(
    (lus) => {
      if (fini) return;
      const autre = autreCompte(pseudo);
      if (lus) poser(lus);
      // Les réglages d'un autre joueur de cet appareil ne passent pas à ce compte.
      else if (autre) poser(NEUFS);
      // Les réglages d'avant D1436 entrent au compte tout de suite.
      garde = lus ? JSON.stringify(actuels()) : '';
      rapports.pret = true;
      arreter = $effect.root(() => {
        $effect(() => {
          if (JSON.stringify(actuels()) === garde) return;
          clearTimeout(minuterie);
          minuterie = setTimeout(envoyer, 800);
        });
      });
      document.addEventListener('visibilitychange', partir);
    },
    // Illisibles : on ne garde rien, pour ne pas écraser ceux du compte.
    (erreur) => console.error('Lecture des réglages impossible', erreur),
  );
  return () => {
    fini = true;
    clearTimeout(minuterie);
    arreter();
    document.removeEventListener('visibilitychange', partir);
  };
}
