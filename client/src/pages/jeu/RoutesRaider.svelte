<script lang="ts">
  // D1803, D1837 : partir attaquer une cible d'une autre planète, une colonie ou une structure de l'État. Tout colon y va tout
  // droit ; un Raider choisit aussi la route discrète, qui contourne les Superviseurs, et, si sa flotte porte un détecteur de
  // radar, le couloir où passer, touché sur la carte. La carte trace ces routes tant que la fiche est ouverte.
  import { untrack, type Snippet } from 'svelte';
  import { api } from '../../lib/api';
  import { jeu } from '../../lib/base.svelte';
  import type { Point } from '../../lib/carte';
  import { couloir, oublierCouloir, type RouteTracee, type Sorte } from '../../lib/couloir.svelte';
  import { nomFlotte } from '../../lib/flottes';
  import { nombre, rebours, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { DemandeRoutes } from '../../types/DemandeRoutes';
  import type { RouteRaid } from '../../types/RouteRaid';
  import type { RoutesRaid } from '../../types/RoutesRaid';
  import type { VueBase } from '../../types/VueBase';

  let {
    vue,
    cible,
    arrivee,
    flottes,
    detecteurs,
    libelle,
    depuis,
    dureeDroite,
    onpartir,
    oncadrer,
    plus,
  }: {
    vue: VueBase;
    /** Une colonie, ou une structure de l'État d'une planète. */
    cible: Pick<DemandeRoutes, 'base' | 'planete' | 'cible'>;
    arrivee: Point;
    flottes: number[];
    /** Celles qui portent un détecteur de radar. */
    detecteurs: number[];
    /** « Raider avec {nom} ». */
    libelle: string;
    /** L'escale d'où part une flotte. */
    depuis: (numero: number) => Point | null;
    dureeDroite: (numero: number) => string;
    onpartir: (numero: number, par: { discrete: boolean; par?: Point }) => void;
    /** Montre tout le trajet ; vrai : la fiche reste ouverte à côté. */
    oncadrer: (points: Point[], aCote: boolean) => void;
    /** D'autres ordres par la route discrète (l'éclaireur), sous les routes. */
    plus?: Snippet<[number, string]>;
  } = $props();

  const t = textes.jeu.raid;
  const raider = $derived(vue.etat.ligue === 'raider');
  const nomCible = $derived(cible.base ?? `${cible.planete}/${cible.cible}`);
  const cle = $derived(raider ? `${nomCible}|${flottes.join(',')}` : '');
  const passage = $derived(couloir.cible === nomCible ? couloir.point : null);
  /** Ce qu'a répondu le serveur, et le couloir pour lequel il l'a dit. */
  let routes = $state<Record<number, RoutesRaid & { pour: string }>>({});
  const lieuDit = (p: Point | null) => p?.join(',') ?? '';
  $effect(() => {
    if (!cle) return;
    const demandee = cle;
    const par = passage;
    // Une demande par cible et par flotte : la liste des flottes, elle, est refaite à chaque seconde.
    untrack(() => {
      for (const flotte of flottes)
        void api
          .routesRaid({ flotte, ...cible, ...(par && detecteurs.includes(flotte) ? { par } : {}) })
          .then((r) => {
            if (demandee === cle && par === passage) routes[flotte] = { ...r, pour: lieuDit(par) };
          })
          // Sans réponse, il reste le départ tout droit.
          .catch(() => {});
    });
  });
  // Une autre cible : ses routes ne sont pas celles-ci.
  $effect(() => {
    void cle;
    return () => {
      routes = {};
      oublierCouloir();
    };
  });
  // La carte trace les routes de la première flotte : celle qu'on commande.
  $effect(() => {
    const f = flottes[0];
    const r = f === undefined ? undefined : routes[f];
    const escale = f === undefined ? null : untrack(() => depuis(f));
    const trace = (sorte: Sorte, route: RouteRaid | undefined): RouteTracee[] => (route && escale ? [{ sorte, points: [escale, ...(route.detour as Point[]), arrivee] }] : []);
    couloir.routes = r ? [...trace('discrete', r.discrete), ...trace('par', r.par), ...trace('directe', r.directe)] : [];
  });
  const detail = (r: RouteRaid, s: number) => remplir(r.superviseurs > 0 ? t.route_vue : t.route_libre, { temps: rebours(s), pct: nombre(r.chance_pct) });
  function choisir() {
    couloir.cible = nomCible;
    couloir.choix = true;
    // La carte se cadre sur tout le trajet : on choisit en voyant d'où l'on part et où l'on va.
    const escale = flottes[0] === undefined ? null : depuis(flottes[0]);
    if (escale) oncadrer([escale, arrivee], false);
  }
  // Le couloir choisi : la fiche revient, et la carte montre les trois routes à côté d'elle.
  $effect(() => {
    const par = passage;
    if (!par) return;
    untrack(() => {
      const escale = flottes[0] === undefined ? null : depuis(flottes[0]);
      if (escale) oncadrer([escale, [par[0], par[1]], arrivee], true);
    });
  });
  const montrer = (sorte: Sorte | null) => () => (couloir.montree = sorte);
</script>

{#each flottes as f (f)}
  {@const r = routes[f]}
  {#if r}
    <div class="route">
      <span>{remplir(libelle, { nom: nomFlotte(vue, f) })}</span>
      <div class="choix">
        <button class="btn plein rouge" disabled={jeu.occupe} onpointerenter={montrer('directe')} onpointerleave={montrer(null)} onclick={() => onpartir(f, { discrete: false })}>
          <span class="nom"><i class="trait directe"></i>{t.route_directe}</span><small>{detail(r.directe, r.directe_s)}</small>
        </button>
        <button class="btn plein rouge" disabled={jeu.occupe} onpointerenter={montrer('discrete')} onpointerleave={montrer(null)} onclick={() => onpartir(f, { discrete: true })}>
          <span class="nom"><i class="trait discrete"></i>{t.route_discrete}</span><small>{detail(r.discrete, r.discrete_s)}</small>
        </button>
        {#if passage && r.par && r.par_s != null}
          <button class="btn plein rouge large" disabled={jeu.occupe} onpointerenter={montrer('par')} onpointerleave={montrer(null)} onclick={() => onpartir(f, { discrete: true, par: passage })}>
            <span class="nom"><i class="trait par"></i>{t.route_couloir}</span><small>{detail(r.par, r.par_s)}</small>
          </button>
        {:else if passage && detecteurs.includes(f) && r.pour === lieuDit(passage)}
          <p class="note large">{t.couloir_trop_long}</p>
        {/if}
        {#if detecteurs.includes(f)}
          <button class="btn large" onclick={choisir}>{passage ? t.couloir_changer : t.couloir_choisir}</button>
        {/if}
        {@render plus?.(f, detail(r.discrete, r.discrete_s))}
      </div>
    </div>
  {:else}
    <button class="btn plein rouge" disabled={jeu.occupe} onclick={() => onpartir(f, { discrete: false })}>
      {remplir(libelle, { nom: nomFlotte(vue, f) })}{dureeDroite(f)}
    </button>
  {/if}
{/each}

<style>
  .route {
    display: grid;
    gap: 4px;
    font-size: 13px;
  }
  .choix {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(130px, 1fr));
    gap: 6px;
  }
  .choix > :global(.btn) {
    display: grid;
    gap: 2px;
    justify-items: center;
    height: auto;
    min-height: 44px;
    padding: 6px 8px;
    line-height: 1.2;
    white-space: normal;
  }
  .choix > :global(.large) {
    grid-column: 1 / -1;
  }
  /* Attaquer est rouge partout sur la carte. */
  .btn.rouge {
    border-color: #ff5263;
    background: #a81f30;
    color: #fff;
  }
  .btn.rouge:hover:not(:disabled) {
    background: #c42a3a;
  }
  .nom {
    display: inline-flex;
    align-items: center;
    gap: 8px;
  }
  /* Le même trait que sur la carte : on sait laquelle est laquelle sans légende. */
  .trait {
    width: 20px;
    height: 10px;
    border: 3px solid rgba(2, 8, 18, 0.8);
    background: #fff;
  }
  .trait.directe {
    background: repeating-linear-gradient(90deg, #fff 0 3px, rgba(2, 8, 18, 0.8) 3px 6px);
  }
  .trait.discrete {
    background: #48e8a0;
  }
  .trait.par {
    background: #ffd25a;
  }
  .note {
    margin: 0;
    color: #9fb6cf;
    font-size: 12px;
  }
  .choix :global(small) {
    font: 400 12px var(--mono, monospace);
    letter-spacing: 0;
    text-transform: none;
    opacity: 0.85;
  }
</style>
