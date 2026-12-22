<script lang="ts">
  // D1193 (Preda, 18/12 : « les Métropoles doivent avoir, comme la Capitale, une sous-page Composants où l'on voit les
  // bâtiments qui la composent ; ce sont les mêmes que ceux de l'infrastructure de la Capitale ») : Chantier, Enceinte,
  // Caserne, Dépôt, Commandement, et son Port des cargos, présentés comme ceux d'un Superviseur.
  import { api } from '../../lib/api';
  import { jeu } from '../../lib/base.svelte';
  import { baissePortPct, niveauEtat, niveauMaxEtat, niveauStructure, PORT, tourellesStructure } from '../../lib/batimentsEtat';
  import { CHEMIN_RESUME, cheminVille } from '../../lib/ecrans';
  import { nombre, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { BANNIERES, IMAGES } from '../../lib/images';
  import { lignesInfrastructure } from '../../lib/infraEtat';
  import Lien from '../../lib/Lien.svelte';
  import { nomVille, sousVille } from '../../lib/villes';
  import textes from '../../textes/fr.json';
  import type { ChantierEtat } from '../../types/ChantierEtat';
  import type { GestionStructure } from '../../types/GestionStructure';
  import type { Ville } from '../../types/Ville';
  import type { VueBase } from '../../types/VueBase';
  import LignesBatiments from './LignesBatiments.svelte';
  import GererVille from './GererVille.svelte';
  import GestionChantier from './GestionChantier.svelte';
  import ReparerAvecFlotte from './ReparerAvecFlotte.svelte';
  import ResumeStructure from './ResumeStructure.svelte';

  let { vue, ville }: { vue: VueBase; ville: Ville } = $props();
  const t = textes.jeu.batiments_etat;
  const tm = textes.jeu.metropole;
  const tv = textes.jeu.ville_v5;
  const planetes: Record<string, string> = textes.jeu.planetes;
  const planete = $derived(planetes[jeu.planete] ?? jeu.planete);
  const de = $derived(/^[aeiouyâéèêîôû]/i.test(planete) ? 'd’' : 'de ');

  let chantier = $state<ChantierEtat | null>(null);
  // D1304 : celui de la Capitale, pour son stock (d'où la Métropole fait venir).
  let chantierCapitale = $state<ChantierEtat | null>(null);
  let relire = $state(0);
  $effect(() => {
    const cible = `metropole:${ville.id}`;
    void vue.maintenant;
    void relire;
    api
      .chantiersEtat(jeu.planete)
      .then((liste) => {
        chantier = liste.find((c) => c.id === cible) ?? null;
        chantierCapitale = liste.find((c) => c.id === 'capitale') ?? null;
      })
      .catch(() => (chantier = null));
  });
  const etatPct = $derived(chantier?.etat_pct ?? 100);
  // D1303 : après un geste, la gestion rendue (le Chantier relu ensuite à l'heure suivante).
  const rendu = (r: { gestion: GestionStructure; robots: number }) => {
    if (chantier) chantier = { ...chantier, gestion: r.gestion, robots: r.robots };
  };
  const niveau = $derived(niveauStructure('metropole', ville.id));
  const point = $derived((jeu.catalogue!.carte.villes as Record<string, [number, number]>)[ville.id] ?? null);
  const lignes = $derived([
    ...lignesInfrastructure(ville.id, { chantier, etatPct, maintenant: vue.maintenant, tourelles: Math.max(0, tourellesStructure('metropole').length - (chantier?.gestion.reserve_tourelles ?? 0)) }),
    {
      id: 'port',
      image: BANNIERES.spatioport,
      nom: tv.composants.port,
      niveau: remplir(t.niv, { n: niveauEtat(PORT, ville.id), max: niveauMaxEtat(PORT) }),
      role: tv.composants.port_role,
      etat: etatPct > 0 ? t.en_service : t.hors_service,
      pouvoir: remplir(tv.annuaire.port_val, { pct: nombre(baissePortPct(jeu.catalogue!, vue.etat.chantiers, ville.id)) }),
      ok: etatPct > 0,
    },
  ]);
</script>

<div class="ville">
  <img class="decor" src={IMAGES.metropole} alt="" />
  <div class="voile"></div>
  <div class="place-visio" aria-hidden="true"></div>
  <header class="tete">
    <Lien vers={CHEMIN_RESUME} classe="retour">
      <Icone trace={SIGNES.gauche} taille={14} />
      {tm.retour_base}
    </Lien>
    <p class="surtitre">{remplir(tm.surtitre_planete, { de, planete })}{sousVille(ville.id) ? ` · ${sousVille(ville.id)}` : ''}</p>
    <h1>{nomVille(ville.id)}</h1>
    <nav class="onglets-cap" aria-label={t.titre}>
      <Lien vers={cheminVille(ville.id)} classe="onglet">{t.onglet_enseignes}</Lien>
      <span class="onglet choisi" aria-current="page">{t.onglet_composants}</span>
    </nav>
    <p class="sous">{remplir(t.metropole_sous, { n: niveau })}</p>
    <ResumeStructure sorte="metropole" {niveau} cible={`metropole:${ville.id}`} forme="bandeau" />
  </header>
  <div class="corps">
    <LignesBatiments titre={t.titre} {lignes}>
      {#snippet apres(id)}
        {#if id === 'chantier'}<ReparerAvecFlotte {vue} cible={`metropole:${ville.id}`} {point} abimee={etatPct < 99.95} /><GestionChantier {vue} id={`metropole:${ville.id}`} {chantier} onrendu={rendu} />{/if}
        {#if id === 'enceinte' || id === 'caserne' || id === 'depot'}<GererVille id={`metropole:${ville.id}`} {chantier} partie={id} onrendu={rendu} capitale={chantierCapitale} onstock={() => relire++} />{/if}
      {/snippet}
    </LignesBatiments>
  </div>
</div>

<style>
  /* Les mesures de l'annuaire (Annuaire.svelte) : la page passe sous la colonne des vues. */
  .ville {
    position: relative;
    isolation: isolate;
    min-height: 100%;
    padding: 22px 22px 40px 80px;
    color: #e8f3ff;
  }
  .decor,
  .voile {
    position: absolute;
    inset: 0;
    z-index: -1;
    width: 100%;
    height: 100%;
  }
  .decor {
    object-fit: cover;
    object-position: center top;
  }
  .voile {
    background:
      linear-gradient(90deg, rgba(2, 6, 14, 0.75), rgba(2, 6, 14, 0.2) 55%, rgba(2, 6, 14, 0.35)),
      linear-gradient(0deg, rgba(2, 6, 14, 0.95), rgba(2, 6, 14, 0.4) 50%, rgba(2, 6, 14, 0.2));
  }
  .place-visio {
    float: right;
    width: var(--place-visio, 286px);
    /* D1521 : replié (hauteur 0), le visiophone ne garde plus de place : la barre du haut s’arrêtait 28 px avant le bord. */
    height: min(var(--haut-visio, 0px) * 2, var(--haut-visio, 0px) + 8px);
    margin-left: 14px;
  }
  .tete {
    display: flow-root;
    margin-bottom: 18px;
    padding-top: 26px;
  }
  .tete :global(.retour) {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font: 600 12px var(--mono);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: #8fb3d6;
  }
  .surtitre {
    margin: 14px 0 0;
    font: 600 12px var(--mono);
    letter-spacing: 0.16em;
    text-transform: uppercase;
    color: #7fe8ff;
  }
  h1 {
    margin: 2px 0 6px;
    font: 700 48px var(--titre);
    letter-spacing: 2px;
    color: #e8f3ff;
  }
  .onglets-cap {
    display: flex;
    gap: 26px;
    margin: 6px 0 10px;
  }
  .onglets-cap :global(.onglet),
  .onglets-cap .onglet {
    padding-bottom: 4px;
    font: 700 13px var(--titre);
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: #8fb3d6;
  }
  .onglets-cap .choisi {
    color: #e8f3ff;
    border-bottom: 2px solid #43d1ff;
  }
  .sous {
    margin: 0 0 10px;
    font-size: 13px;
    color: #c9dbef;
  }
  .corps {
    margin-top: 16px;
  }
  @media (max-width: 900px) {
    .ville {
      padding: 14px 12px 24px;
    }
    .place-visio {
      display: none;
    }
    .tete {
      padding-top: 4px;
    }
    .tete :global(.retour) {
      min-height: 44px;
    }
    h1 {
      font-size: 32px;
    }
    .corps :global(.btn.sm) {
      font-size: 12px;
    }
    .onglets-cap :global(.onglet),
    .onglets-cap .onglet {
      display: inline-flex;
      align-items: center;
      min-height: 44px;
      box-sizing: border-box;
    }
  }
</style>
