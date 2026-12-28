// Ce que la carte Planète lit au serveur et relit pendant qu'elle est ouverte : voisins, colonies, trains, infrastructures,
// cibles, structures de l'État, veille des radars, pillards. À créer pendant l'ouverture de la page (ses effets s'arrêtent avec elle).
import type { CibleVue } from '../../types/CibleVue';
import type { Colonie } from '../../types/Colonie';
import type { EtatSuperviseur } from '../../types/EtatSuperviseur';
import type { FicheInfrastructure } from '../../types/FicheInfrastructure';
import type { Menace } from '../../types/Menace';
import type { PilleurVu } from '../../types/PilleurVu';
import type { TrainVu } from '../../types/TrainVu';
import type { Veille } from '../../types/Veille';
import type { Voisin } from '../../types/Voisin';
import { api } from '../api';
import { publics } from '../base.svelte';
import { lireMenaces as lireRadars } from '../menaces.svelte';
import { enRonde } from '../ronde';

/** Ce dont dépendent les lectures, lu au moment voulu. */
interface Contexte {
  readonly planete: string;
  /** Une autre planète que celle du colon. */
  readonly visite: boolean;
  readonly libreCarte: boolean;
  readonly aVeille: boolean;
  readonly enRaid: readonly unknown[];
  readonly mesTirs: readonly unknown[];
}

export function creerLectures(contexte: Contexte) {
  /** Les bases des autres colons (D583), demandées une fois en jeu libre. */
  let voisins = $state<Voisin[]>([]);
  $effect(() => {
    if (contexte.visite || !contexte.libreCarte) return;
    void api
      .voisins()
      .then((r) => {
        voisins = publics.colonies = r.voisins;
        publics.liste = r.interets;
        publics.pris = r.butins_pris;
        publics.raids = r.raids;
        publics.stations = r.stations;
        publics.abandonnees = r.voisins.filter((v) => v.abandonnee);
      })
      .catch(() => (voisins = []));
  });
  // Les points devenus publics (D631) changent vite : la carte les redemande chaque minute.
  $effect(() => {
    if (contexte.visite || !contexte.libreCarte) return;
    return enRonde(() => {
      void api
        .voisins()
        .then((r) => {
          voisins = publics.colonies = r.voisins;
          publics.liste = r.interets;
          publics.pris = r.butins_pris;
          publics.raids = r.raids;
          publics.stations = r.stations;
          publics.abandonnees = r.voisins.filter((v) => v.abandonnee);
        })
        .catch(() => {});
    }, 60_000);
  });

  let colonies = $state<Colonie[]>([]);
  $effect(() => {
    if (!contexte.visite || !contexte.libreCarte) return;
    const visitee = contexte.planete;
    // D1452 : relues quand un raid part ou s'achève : le délai avant d'y revenir a changé.
    void contexte.enRaid.length;
    // D1804 : et après une salve de mon Lance-missiles, sa défense.
    void contexte.mesTirs.length;
    void api
      .colonies(visitee)
      .then((r) => {
        if (visitee === contexte.planete) colonies = r.colonies;
      })
      .catch(() => (colonies = []));
  });

  let trainsVus = $state<TrainVu[]>([]);
  $effect(() => {
    if (!contexte.libreCarte) return;
    const visitee = contexte.planete;
    const lireTrains = () =>
      void api
        .trains(visitee)
        .then((r) => {
          if (visitee === contexte.planete) trainsVus = r.trains;
        })
        .catch(() => (trainsVus = []));
    lireTrains();
    return enRonde(lireTrains, 30_000);
  });

  // D1165 : l'état des infrastructures de l'État de sa planète (abîmées : liseré rouge, ce qu'elles coûtent à la Capitale).
  let fichesInfra = $state<Record<string, FicheInfrastructure>>({});
  $effect(() => {
    if (!contexte.libreCarte) return;
    const ici = contexte.planete;
    void api
      .infrastructures(ici)
      .then((r) => {
        if (ici === contexte.planete) fichesInfra = Object.fromEntries(r.map((f) => [f.id, f]));
      })
      .catch(() => (fichesInfra = {}));
  });

  // D1821 : les structures de l'État de la planète visitée, comme cibles : leur état, leur système contre-mesure, et ses bastions.
  let cibles = $state<Record<string, CibleVue>>({});
  $effect(() => {
    if (!contexte.visite || !contexte.libreCarte) return;
    const visitee = contexte.planete;
    // Relues après une salve, et quand une de mes flottes part ou revient.
    void contexte.mesTirs.length;
    void contexte.enRaid.length;
    void api
      .cibles(visitee)
      .then((r) => {
        if (visitee === contexte.planete) cibles = r;
      })
      .catch(() => (cibles = {}));
  });

  // L'état des Superviseurs de la planète montrée (D817) : l'autre planète peut les saboter.
  let etatsSup = $state<EtatSuperviseur[]>([]);
  // D829 : les structures d'État par rang (Superviseurs, puis Métropoles et Capitale).
  let structuresSup = $state<string[]>([]);
  let rayonSup = $state(0);
  // D847 : les structures d'État que l'Essaim de la planète montrée a prises.
  let prisesSup = $state<string[]>([]);
  $effect(() => {
    if (!contexte.libreCarte) return;
    const montree = contexte.planete;
    const lireSup = () =>
      void api
        .superviseurs(montree)
        .then((r) => {
          if (montree === contexte.planete) {
            etatsSup = r.etats;
            structuresSup = r.structures;
            prisesSup = r.prises;
            rayonSup = r.rayon_u;
          }
        })
        .catch(() => {});
    lireSup();
    return enRonde(lireSup, 60_000);
  });

  // D1837, D1838 : ce que voient les radars de cette planète : autour des détecteurs de mes flottes de Raider, chez les autres ;
  // partout chez moi, si je suis Support et que ma colonie a un bâtiment Radar.
  let veille = $state.raw<Veille | null>(null);
  $effect(() => {
    const ou = contexte.planete;
    if (!contexte.aVeille) {
      veille = null;
      return;
    }
    const lire = () =>
      void api
        .veille(ou)
        .then((r) => {
          if (ou === contexte.planete) veille = r.sol.length > 0 ? r : null;
        })
        .catch(() => {});
    lire();
    return enRonde(lire, 30_000);
  });

  let menaces = $state<Menace[]>([]);
  const lireMenaces = () =>
    void lireRadars()
      .then((liste) => (menaces = liste))
      .catch(() => {});
  $effect(() => {
    if (contexte.visite || !contexte.libreCarte) return;
    lireMenaces();
    return enRonde(lireMenaces, 10_000);
  });
  // D957 : les pilleurs d'autres planètes en route vers un train d'ici ; une flotte armée peut leur couper la route.
  let pilleursTrains = $state<PilleurVu[]>([]);
  $effect(() => {
    if (contexte.visite || !contexte.libreCarte) return;
    const lire = () =>
      void api
        .pilleursTrains()
        .then((r) => (pilleursTrains = r.pilleurs))
        .catch(() => {});
    lire();
    return enRonde(lire, 15_000);
  });

  return {
    lireMenaces,
    get voisins() {
      return voisins;
    },
    get colonies() {
      return colonies;
    },
    get trainsVus() {
      return trainsVus;
    },
    get fichesInfra() {
      return fichesInfra;
    },
    get cibles() {
      return cibles;
    },
    get structuresSup() {
      return structuresSup;
    },
    get rayonSup() {
      return rayonSup;
    },
    get prisesSup() {
      return prisesSup;
    },
    get veille() {
      return veille;
    },
    get menaces() {
      return menaces;
    },
    get etatsSup() {
      return etatsSup;
    },
    set etatsSup(v) {
      etatsSup = v;
    },
    get pilleursTrains() {
      return pilleursTrains;
    },
    set pilleursTrains(v) {
      pilleursTrains = v;
    },
  };
}
