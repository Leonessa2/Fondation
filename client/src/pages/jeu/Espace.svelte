<script lang="ts">
  // La vue Espace (D569, D816) : le plan cinématique de la maquette v4 (D726–D729), le secteur Hélia en relief, ses trois
  // systèmes, leurs planètes et portes de saut. Le moteur et le DOM viennent tels quels des planches (lib/espace/cinematique.js,
  // fabriqué par gen_client.js) ; le jeu y met la planète du colon (D684), le nom du sujet choisi dans la colonne, les liens
  // « Vue surface » (la carte du sujet, ou la visite d'une autre planète, D570) et « Galaxie », et les flottes en saut (D600).
  import { jeu } from '../../lib/base.svelte';
  import { cheminSurface, cheminVue, PLANETES, type Sujet } from '../../lib/ecrans';
  import { DOM_ESPACE, MoteurEspace } from '../../lib/espace/cinematique';
  import { domA, lancer, suivreLien, suivreTaille, type Taille } from '../../lib/espace/cinema';
  import { dessinerRoutes, type Route } from '../../lib/espace/routes';
  import { escale, flottesFormees, nomFlotte } from '../../lib/flottes';
  import { remplir } from '../../lib/format';
  import { nomVille } from '../../lib/villes';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue, sujet }: { vue: VueBase; sujet: Sujet } = $props();

  const t = textes.jeu.espace;

  let cadre = $state<HTMLDivElement | null>(null);
  let taille = $state<Taille | null>(null);

  $effect(() => {
    if (cadre === null) return;
    return suivreTaille(cadre, (nouvelle) => {
      if (taille === null || nouvelle.w !== taille.w || nouvelle.h !== taille.h || nouvelle.mob !== taille.mob) taille = nouvelle;
    });
  });

  /** Le nom du sujet, pour la fiche de sa planète. */
  const nomSujet = $derived(
    sujet.genre === 'flotte'
      ? nomFlotte(vue, sujet.numero)
      : sujet.genre === 'metropole'
        ? nomVille(sujet.ville ?? vue.etat.metropole)
        : jeu.nom,
  );

  /** Une flotte en saut ou en escale n'est plus sur la planète du colon (D600). */
  const enSaut = $derived(sujet.genre === 'flotte' && !!vue.etat.flottes[sujet.numero]?.saut);
  const ici = $derived(enSaut ? '' : remplir(t.ici, { nom: nomSujet }));

  // Les flottes en saut (D600) : une route animée entre la planète du colon et celle visée, avec leur nom.
  const routes = $derived.by((): Route[] => {
    const decalage = vue.maintenant - Date.now() / 1000;
    const planetes = jeu.catalogue!.metropole.planete;
    return flottesFormees(vue).flatMap(({ numero, flotte }) => {
      const s = flotte.saut;
      if (!s || s.raid || escale(flotte, vue.maintenant)) return [];
      const ailleurs = planetes.find((p) => p.villes.includes(s.ville))?.id;
      if (!ailleurs) return [];
      const label = remplir(s.retour ? t.saut_retour : t.saut_vers, { nom: nomFlotte(vue, numero), ville: nomVille(s.ville) });
      return [{ de: s.retour ? ailleurs : jeu.planete, vers: s.retour ? jeu.planete : ailleurs, depart: s.depart, arrivee: s.arrivee, decalage, label }];
    });
  });
  // Lues à chaque image par le moteur, hors de la réactivité.
  let enCours: { routes: Route[]; ici: string } = { routes: [], ici: '' };
  $effect(() => {
    enCours = { routes, ici };
    const el = cadre?.querySelector('#es-c-ici');
    if (el) el.textContent = ici;
  });

  /** L'arrivée (la plongée sur la planète) ne se joue qu'à l'ouverture, pas quand la fenêtre change de taille. */
  let jouee = false;

  /** Une nouvelle vue à chaque taille d'écran (le moteur la fixe au départ), et pour un autre sujet. */
  const cle = $derived(taille ? `${taille.w}×${taille.h}·${taille.mob}·${jeu.planete}·${JSON.stringify(sujet)}` : '');

  function demarrer(racine: HTMLElement) {
    const { w, h } = taille!;
    const chez = jeu.planete;
    const m = new MoteurEspace({});
    // La planète du colon est « la sienne » (D684) ; les fiches et les étiquettes des planches la donnent à Teide.
    for (const id of PLANETES) {
      const f = m.FI[id];
      if (!f) continue;
      f.info = f.info.replace(t.siege, '') + (id === chez ? t.siege : '');
      if (id === chez) f.tag = t.ma_planete;
      else if (f.tag === t.ma_planete) f.tag = t.rivale;
      f.href = id === chez ? cheminVue('planete', sujet) : cheminSurface(id);
      const statut = racine.querySelector(`#es-lb-${id} span`);
      if (statut && id === chez) statut.textContent = t.ma_planete;
      else if (statut && statut.textContent === t.ma_planete) statut.textContent = t.colonisee;
    }
    racine.querySelector('#es-c-ici')!.textContent = enCours.ici;
    racine.querySelector('#es-gal')?.setAttribute('href', cheminVue('galaxie', sujet));
    racine.querySelector('#es-c-go')?.setAttribute('href', '#');
    racine.dataset.fin = jouee ? '1' : '0';
    const toile = racine.querySelector<HTMLCanvasElement>('canvas.routes')!;
    m.parImage = (image) => dessinerRoutes(toile, w, h, enCours.routes, image);
    racine.addEventListener('click', suivreLien);
    const arreter = lancer(m, racine);
    jouee = true;
    return {
      destroy() {
        racine.removeEventListener('click', suivreLien);
        arreter();
      },
    };
  }
</script>

<div class="espace" class:mob={taille?.mob} bind:this={cadre}>
  {#if taille}
    {#key cle}
      <div id="es-root" data-w={taille.w} data-h={taille.h} data-mob={taille.mob ? '1' : '0'} data-chez={jeu.planete} style:width="{taille.w}px" style:height="{taille.h}px" use:demarrer>
        <canvas class="routes" aria-hidden="true"></canvas>
        <!-- Le DOM de la planche (gen_espace.js), tel quel. -->
        {@html domA(DOM_ESPACE, taille)}
      </div>
    {/key}
  {/if}
</div>

<style>
  .espace {
    position: absolute;
    inset: 0;
    overflow: hidden;
    background: #010309;
  }
  /* La racine des planches (gen_espace.js). */
  .espace :global(#es-root) {
    position: relative;
    overflow: hidden;
    background: #010309;
    color: #e8f3ff;
    font: 14px/1.45 var(--corps);
    touch-action: none;
    user-select: none;
  }
  .espace :global(.m) {
    font-family: var(--mono);
    font-variant-numeric: tabular-nums;
  }
  .routes {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    z-index: 2;
    pointer-events: none;
  }
  /* Le décor passe sous la colonne des vues (Rail) et l'en-tête : les outils commencent après elle, comme sur la planche
     (164 px = la colonne de la maquette ; 72 px = sous l'en-tête). */
  .espace:not(.mob) :global(#es-bar),
  .espace:not(.mob) :global(#es-tabs) {
    left: 74px !important;
  }
  .espace:not(.mob) :global(#es-bar) {
    top: 16px !important;
  }
  .espace:not(.mob) :global(#es-tabs) {
    top: 58px !important;
  }
  @media (max-width: 900px) {
    .espace:not(.mob) :global(#es-bar),
    .espace:not(.mob) :global(#es-tabs) {
      left: 10px !important;
    }
  }
</style>
