<script lang="ts">
  // D1632 (Preda, 22/12 : « la Façonneuse et l'assembleuse ont un gameplay original chacun ») : le programme des bras de
  // l'Assembleuse, sur la planche de la maquette de l'atelier. Le moteur donne ce qu'il faut monter, le montage d'usine et
  // celui à deux bras ; « Sauvegarder » repasse par le serveur, qui rejoue le programme.
  import { agirPour, jeu, nomObjet } from '../../lib/base.svelte';
  import { photoObjet } from '../../lib/images';
  import { ui } from '../../lib/interface.svelte';
  import { pourPlanche, type Speciale } from '../../lib/speciales';
  import textes from '../../textes/fr.json';
  import type { AtelierBras } from '../../types/AtelierBras';
  import type { Programme } from '../../types/Programme';
  import type { Prototype } from '../../types/Prototype';
  import CadreAtelier from './CadreAtelier.svelte';

  /** D1636 : `speciale` : un prototype à rendre, avec les bras prêtés ; le programme sauvegardé ne bouge pas. */
  type Props = { recette: string; sortie: string; atelier: AtelierBras; speciale?: Speciale; rendre?: (p: Prototype) => Promise<{ ok: boolean; texte: string }>; fermer: () => void };
  let { recette, sortie, atelier, speciale, rendre, fermer }: Props = $props();

  const { regles, outils } = jeu.catalogue!.programmes;
  const tactile = ui.etroit || matchMedia('(hover: none) and (pointer: coarse)').matches;
  // Le cadre lit ces données une fois, à son ouverture.
  // svelte-ignore state_referenced_locally
  const objets = [...atelier.modele.pieces.map((p) => p.objet), ...atelier.modele.vrac];
  // svelte-ignore state_referenced_locally
  const lien = {
    bras: {
      recette,
      nom: nomObjet(sortie),
      photo: photoObjet(sortie),
      noms: Object.fromEntries(objets.map((o) => [o, nomObjet(o)])),
      photos: Object.fromEntries(objets.map((o) => [o, photoObjet(o)])),
      modele: atelier.modele,
      usine: atelier.usine,
      deux_bras: atelier.deux_bras,
      rythme_usine: atelier.rythme_usine,
      rythme_deux_bras: atelier.rythme_deux_bras,
      sauve: speciale ? null : (atelier.sauve?.programme ?? null),
      rythme_sauve: speciale ? null : (atelier.sauve?.rythme ?? null),
      nb: speciale?.fiche.bras ?? atelier.bras,
      outils: { ...outils },
      essai: regles.essai,
      temps_min: regles.temps_min,
      etoiles: [...regles.etoiles],
      en_plus: [...regles.objets_en_plus_pct],
      depart_max: regles.depart_max,
      longueur_max: regles.longueur_max,
    },
    speciale: speciale ? pourPlanche(speciale) : null,
    sauvegarder: (programme: Programme) => rendre ? rendre({ sorte: 'programme', programme }) : agirPour({ type: 'sauvegarder_programme', recette, programme }),
    fermer: () => fermer(),
    tactile,
  };
</script>

<CadreAtelier {lien} {tactile} {fermer} titre={`${textes.jeu.programme.titre} · ${nomObjet(sortie)}`} />
