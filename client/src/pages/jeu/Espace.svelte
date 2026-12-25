<script lang="ts" module>
  // D1432 : l'arrivée (la plongée sur la planète) se joue une fois par visite du jeu ; ensuite la vue s'ouvre posée sur la
  // planète du joueur. D1555 (Preda, 23/12) : les noms viennent quand la scène est jouée, pas avant.
  // D1769 (Preda, 25/12 : « ma planète met du temps à s'afficher ») : elle ne se joue plus qu'une fois par appareil.
  const CLE_ARRIVEE = 'fondation.espace.arrivee';
  let jouee = lue();
  function lue(): boolean {
    try {
      return localStorage.getItem(CLE_ARRIVEE) === '1';
    } catch {
      return false;
    }
  }
  function garder() {
    jouee = true;
    try {
      localStorage.setItem(CLE_ARRIVEE, '1');
    } catch {
      // Stockage refusé : elle se rejouera à la prochaine visite.
    }
  }
</script>

<script lang="ts">
  // La vue Espace (D569, D816) : le plan cinématique de la maquette v4 (D726–D729), le secteur Hélia en relief, ses trois
  // systèmes, leurs planètes et portes de saut. Le moteur et le DOM viennent tels quels des planches (lib/espace/cinematique.js,
  // fabriqué par gen_client.js) ; le jeu y met la planète du colon (D684), le nom du sujet choisi dans la colonne, les liens
  // « Vue surface » (la carte du sujet, ou la visite d'une autre planète, D570) et « Galaxie », et les flottes en saut (D600).
  import { jeu } from '../../lib/base.svelte';
  import { cheminSurface, cheminVue, PLANETES, type Sujet } from '../../lib/ecrans';
  import { DOM_ESPACE, MoteurEspace } from '../../lib/espace/cinematique';
  import { domA, lancer, suivreLien, suivreTaille, type Taille } from '../../lib/espace/cinema';
  import { dessinerRoutes, ENNEMIS, MIENS, type Fenetre, type Route } from '../../lib/espace/routes';
  import { dureeSaut, escale, fenetreSaut, flottesFormees, nomFlotte, planetesASauter } from '../../lib/flottes';
  import { duree, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { menaces } from '../../lib/menaces.svelte';
  import { mesVols, volsVus } from '../../lib/tirs';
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
    // D1844 : les salves en hyperespace, les miennes et celles des autres.
    const missiles = [...mesVols(vue), ...volsVus(menaces.missiles)]
      .filter((v) => !v.courte && v.planete !== v.origine && v.entree > vue.maintenant)
      .map((v): Route => ({ de: v.origine, vers: v.planete, depart: v.depart, arrivee: v.entree, decalage, label: v.emplacement === null ? remplir(textes.jeu.tirs.de, { nom: v.tireur }) : v.cible, teinte: v.emplacement === null ? ENNEMIS : MIENS }));
    return missiles.concat(flottesFormees(vue).flatMap(({ numero, flotte }) => {
      const s = flotte.saut;
      if (!s || s.raid || escale(flotte, vue.maintenant)) return [];
      const ailleurs = planetes.find((p) => p.villes.includes(s.ville))?.id;
      if (!ailleurs) return [];
      const label = remplir(s.retour ? t.saut_retour : t.saut_vers, { nom: nomFlotte(vue, numero), ville: nomVille(s.ville) });
      return [{ de: s.retour ? ailleurs : jeu.planete, vers: s.retour ? jeu.planete : ailleurs, depart: s.depart, arrivee: s.arrivee, decalage, label }];
    }));
  });
  // Lues à chaque image par le moteur, hors de la réactivité.
  // D1566 (Preda, 23/12 : « une option visible que quand j'en ai besoin, sinon ça gâche la beauté de la scène ») : rien
  // n'en paraît tant que le bouton « Sauts courts » n'est pas ouvert ; il se referme à chaque visite.
  let sautsVus = $state(false);
  let boutonSauts = $state<HTMLElement | null>(null);
  /** À droite des onglets des systèmes, à la même hauteur. */
  let placeSauts = $state<{ gauche: number; haut: number; hauteur: number } | null>(null);
  const nomsPlanetes = textes.jeu.planetes as Record<string, string>;
  const sauts = $derived(
    planetesASauter().map((p) => {
      const f = fenetreSaut(p, vue.maintenant);
      return {
        planete: p,
        nom: nomsPlanetes[p] ?? p,
        ouverte: f?.ouverte ?? false,
        quand: f?.ouverte
          ? remplir(t.court_ouvert, { temps: duree(dureeSaut(p, vue.maintenant) ?? 0), reste: duree(f.ferme) })
          : remplir(t.court_dans, { temps: duree(Math.ceil((f?.dans ?? 0) / 60) * 60) }),
      };
    }),
  );
  const fenetres = $derived(sautsVus ? sauts.filter((x) => x.ouverte).map((x): Fenetre => ({ de: jeu.planete, vers: x.planete })) : []);
  let enCours: { routes: Route[]; fenetres: Fenetre[]; ici: string } = { routes: [], fenetres: [], ici: '' };
  $effect(() => {
    enCours = { routes, fenetres, ici };
    const el = cadre?.querySelector('#es-c-ici');
    if (el) el.textContent = ici;
  });

  /** En revenant de la Galaxie, le moteur enchaîne son propre mouvement : on le laisse le jouer. */
  const depuisGalaxie = () => (window as unknown as { __fondationVue?: string | null }).__fondationVue?.includes('"versEspace"') ?? false;

  /** Une nouvelle vue à chaque taille d'écran (le moteur la fixe au départ), et pour un autre sujet. */
  const cle = $derived(taille ? `${taille.w}×${taille.h}·${taille.mob}·${jeu.planete}·${JSON.stringify(sujet)}` : '');

  function demarrer(racine: HTMLElement) {
    const { w, h } = taille!;
    const chez = jeu.planete;
    const m = new MoteurEspace({});
    const habitees = new Map(jeu.catalogue!.metropole.planete.map((p) => [p.id, p.villes.length]));
    // La planète du colon est « la sienne » (D684) ; les fiches et les étiquettes des planches la donnent à Teide.
    for (const id of PLANETES) {
      const f = m.FI[id];
      if (!f) continue;
      f.info = f.info.replace(t.siege, '').replace(' Siège de votre Avant-poste.', '') + (id === chez ? t.siege : '');
      if (id === chez) f.tag = t.ma_planete;
      else if (f.tag === t.ma_planete) f.tag = t.rivale;
      f.href = id === chez ? cheminVue('planete', sujet) : cheminSurface(id);
      const statut = racine.querySelector(`#es-lb-${id} span`);
      if (statut && id === chez) statut.textContent = t.ma_planete;
      // D1566 (Preda, 23/12) : ni « colonisée » ni « non colonisée » sous le nom des planètes habitées.
      else if (statut && habitees.has(id)) statut.remove();
    }
    // Celean a ses colons et ses Métropoles (D684) : la fiche des planches la disait encore verrouillée.
    const celean = m.FI.celean;
    if (celean && habitees.has('celean')) {
      if (chez !== 'celean') celean.tag = t.rivale;
      celean.info = celean.info.replace(' Ouverture prévue avec une future mise à jour.', '');
      celean.rows = [[t.metropoles, String(habitees.get('celean'))], ...(celean.rows ?? []).filter(([nom]) => nom !== 'Statut')];
    }
    const onglets = racine.querySelector<HTMLElement>('#es-tabs');
    placeSauts = onglets === null ? null : { gauche: onglets.offsetLeft + onglets.offsetWidth + 8, haut: onglets.offsetTop, hauteur: onglets.offsetHeight };
    racine.querySelector('#es-c-ici')!.textContent = enCours.ici;
    racine.querySelector('#es-gal')?.setAttribute('href', cheminVue('galaxie', sujet));
    racine.querySelector('#es-c-go')?.setAttribute('href', '#');
    racine.dataset.fin = jouee && !depuisGalaxie() ? '1' : '0';
    const toile = racine.querySelector<HTMLCanvasElement>('canvas.routes')!;
    // D1563 : les planètes sont dessinées là où la règle du saut les met, à l'heure du jeu.
    const decalageJeu = vue.maintenant - Date.now() / 1000;
    const maintenantJeu = () => Date.now() / 1000 + decalageJeu;
    for (const o of jeu.catalogue!.flottes.saut.orbite) {
      const p = m.PM[o.planete];
      if (p) Object.assign(p, { a: o.rayon_u, N: 24 / o.periode_h, L0: o.phase });
    }
    m.heure = () => maintenantJeu() / 3600;
    // D1566 : les sauts courts ne sont plus dans les fiches ; leur bouton paraît avec les autres outils de la scène.
    m.face = () => [];
    m.parImage = (image) => {
      if (boutonSauts) {
        boutonSauts.style.opacity = String(image.ui);
        boutonSauts.style.visibility = image.ui < 0.02 ? 'hidden' : 'visible';
      }
      dessinerRoutes(toile, w, h, enCours.routes, image, enCours.fenetres);
    };
    racine.addEventListener('click', suivreLien);
    const arreter = lancer(m, racine);
    garder();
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
    {#if placeSauts && sauts.length > 0}
      <div class="sauts" bind:this={boutonSauts} style:left="{placeSauts.gauche}px" style:top="{placeSauts.haut}px">
        <button aria-expanded={sautsVus} aria-label={t.sauts} title={t.sauts_aide} class:choisi={sautsVus} style:height="{placeSauts.hauteur}px" onclick={() => (sautsVus = !sautsVus)}>
          <Icone trace="M3 18C6 6 18 6 21 18 M1.5 19.5a1.8 1.8 0 1 0 3.6 0a1.8 1.8 0 1 0-3.6 0 M18.9 19.5a1.8 1.8 0 1 0 3.6 0a1.8 1.8 0 1 0-3.6 0" taille={16} />
          {#if !taille.mob}<span>{t.sauts}</span>{/if}
        </button>
        {#if sautsVus}
          <!-- Au téléphone, la liste prend la largeur des onglets, au-dessus de la fiche. -->
          <ul style:min-width={taille.mob ? `${placeSauts.gauche + placeSauts.hauteur - 10}px` : null}>
            {#each sauts as x (x.planete)}
              <li class:ouverte={x.ouverte}><b>{x.nom}</b><span>{x.quand}</span></li>
            {/each}
          </ul>
        {/if}
      </div>
    {/if}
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
  /* D1566 : le bouton des sauts courts, dans le style des onglets de la scène ; sa liste s'ouvre dessous. */
  .sauts {
    position: absolute;
    z-index: 6;
    visibility: hidden;
  }
  .sauts button {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 12px;
    background: rgba(4, 10, 22, 0.62);
    -webkit-backdrop-filter: blur(10px);
    backdrop-filter: blur(10px);
    border: 1px solid rgba(120, 190, 255, 0.12);
    color: #9fb6d2;
    font: 700 11px/1 var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    white-space: nowrap;
    cursor: pointer;
  }
  .sauts button:hover {
    color: #e8f3ff;
  }
  .sauts button.choisi {
    color: #5fe0a0;
    border-color: rgba(95, 224, 160, 0.5);
  }
  .sauts ul {
    position: absolute;
    top: calc(100% + 6px);
    left: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin: 0;
    padding: 12px 14px;
    list-style: none;
    background: rgba(4, 10, 22, 0.97);
    border: 1px solid rgba(120, 190, 255, 0.16);
    font-size: 14px;
    white-space: nowrap;
  }
  .sauts li {
    display: flex;
    justify-content: space-between;
    gap: 18px;
    color: #ffd696;
  }
  .sauts li b {
    font-weight: 600;
    color: #e8f3ff;
  }
  .sauts li.ouverte {
    color: #5fe0a0;
  }
  .espace.mob .sauts ul {
    right: 0;
    left: auto;
  }
  /* Le décor passe sous la colonne des vues (Rail) et l'en-tête : les outils commencent après elle, comme sur la planche
     (164 px = la colonne de la maquette ; 72 px = sous l'en-tête). */
  /* D1432 (M10) : au doigt, des boutons de 40 px ; les styles de la planche sont écrits dans ses balises. */
  .espace.mob :global(button),
  .espace.mob :global(#es-bar a) {
    min-height: 40px;
    font-size: 12px !important;
  }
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
