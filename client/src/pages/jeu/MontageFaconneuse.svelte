<script lang="ts">
  // D1124 : le montage d'une ligne de la Façonneuse ; D1147 (Preda, 17/12 : « quand je configure la ligne, je dois voir ça
  // dans l'interface du jeu, pas une nouvelle page qui n'a rien à voir avec le jeu ») : dans la zone de contenu du jeu,
  // sous la barre des bâtiments et au-dessus de l'inventaire ; D1432 (B-FAC2) : elle passe en plein écran, les textes y
  // étaient illisibles en 1366. C'est la page de la maquette de l'atelier (v27, la
  // maquette fait foi), servie par `client/public/faconneuse/` et ouverte dans un cadre ; elle lit ici la ligne, le niveau,
  // les machines libres et les moules, et « Sauvegarder » repasse par le serveur, qui rejoue les 12 coulées.
  import { agirPour, jeu } from '../../lib/base.svelte';
  import { ligneSauvee, machinesARanger, machinesDuColon, machinesLibres, moulesDuColon } from '../../lib/faconneuse';
  import { remplir } from '../../lib/format';
  import { ui } from '../../lib/interface.svelte';
  import { pourPlanche, type Speciale } from '../../lib/speciales';
  import textes from '../../textes/fr.json';
  import type { Action } from '../../types/Action';
  import type { MontageLigne } from '../../types/MontageLigne';
  import type { Prototype } from '../../types/Prototype';
  import type { VueBase } from '../../types/VueBase';
  import CadreAtelier from './CadreAtelier.svelte';

  // D1610 : `piece` : le montage s'ouvre depuis le carnet de plans, sur cette pièce ; sauvegarder garde son plan au carnet.
  type Piece = { id: string; metal: string; moule: string };
  /** D1636 : `speciale` : un prototype à rendre, avec les machines prêtées ; ni la ligne ni le carnet ne bougent. */
  type Props = { vue: VueBase; ligne?: number; piece?: Piece; speciale?: Speciale; rendre?: (p: Prototype) => Promise<{ ok: boolean; texte: string }>; fermer: () => void };
  let { vue, ligne = 0, piece, speciale, rendre, fermer }: Props = $props();

  const catalogue = jeu.catalogue!;
  type Lien = {
    ligne: number;
    niveau: number;
    stock: Record<string, number>;
    moules: string[];
    sauve: MontageLigne | null;
    piece?: Piece;
    sauvegarder: (m: MontageLigne) => Promise<{ ok: boolean; texte: string }>;
    fermer: () => void;
    /** D1432 (Q-MOB1) : au toucher, la page montre ses montages d'exemple et non la planche. */
    tactile: boolean;
    speciale: ReturnType<typeof pourPlanche> | null;
  };
  // svelte-ignore state_referenced_locally
  const pretees = speciale && Object.fromEntries(catalogue.faconneuse_lignes.machine.map((m) => [m.id, speciale.fiche.interdites.includes(m.id) ? 0 : Infinity]));
  const t = textes.jeu.faconneuse;
  const tactile = ui.etroit || matchMedia('(hover: none) and (pointer: coarse)').matches;
  // Le cadre lit ces données une fois, à son ouverture.
  // svelte-ignore state_referenced_locally
  const lien: Lien = {
    ligne,
    niveau: Math.max(1, vue.etat.batiments.faconneuse?.niveau ?? 1),
    piece,
    stock: pretees ? pretees : piece ? machinesDuColon(catalogue, vue) : machinesLibres(catalogue, vue, ligne),
    moules: speciale && piece ? [piece.moule] : moulesDuColon(catalogue, vue),
    speciale: speciale ? pourPlanche(speciale) : null,
    sauve: speciale ? null : (piece ? vue.etat.plans_faconneuse?.[piece.id]?.montage : ligneSauvee(vue, ligne)?.montage) ?? null,
    sauvegarder: (montage) => {
      if (rendre) return rendre({ sorte: 'ligne', montage });
      const sauver: Action = piece ? { type: 'sauvegarder_plan', montage } : { type: 'sauvegarder_ligne', ligne, montage };
      // Une machine tout juste fabriquée attend peut-être à la Sortie de son atelier : on la range d'abord.
      const ranger = jeu.vue ? machinesARanger(catalogue, jeu.vue).map((batiment): Action => ({ type: 'vider', batiment, partie: 'sortie' })) : [];
      return agirPour(ranger.length ? { type: 'lot', actions: [...ranger, sauver] } : sauver);
    },
    fermer: () => fermer(),
    tactile,
  };
</script>

<CadreAtelier {lien} {tactile} {fermer} titre={tactile ? (piece ? textes.jeu.atelier.carnet : remplir(t.titre_ligne, { n: ligne + 1 })) : t.montage} />
