<script lang="ts">
  // D1607 : l'Assembleuse et le Constructeur ; D1610 : la Façonneuse et son carnet de plans. À gauche, les produits par
  // rayon ; au milieu, la fiche du produit choisi (ce qu'il faut, ce qu'on a, d'où ça vient) et un seul bouton, qui choisit,
  // charge et lance ; à droite, l'Entrée et la Sortie. En haut, la commande en cours et la file.
  import { untrack } from 'svelte';
  import { agir, atelierBras, jeu, nomObjet, descriptionObjet, plansMontage, programmesBras, quantiteCourte, seProgramme } from '../../lib/base.svelte';
  import {
    aRamener,
    auxSorties,
    commande,
    dureeLot,
    faisables,
    ligneLibre,
    lotsPour,
    possede,
    rachat,
    recettesDe,
    sortieDe,
    sources,
    type Atelier,
    type Fiche,
    type Source,
  } from '../../lib/ateliers';
  import { effetObjet, generationDe, resteCommande } from '../../lib/batiments';
  import { aller, fermable } from '../../lib/etat.svelte';
  import { cpuLigne, machinesDuColon, moulesDuColon, piecesParCoulee } from '../../lib/faconneuse';
  import { duree, nombre, remplir } from '../../lib/format';
  import { noterFabrication } from '../../lib/refaire.svelte';
  import { ui } from '../../lib/interface.svelte';
  import textes from '../../textes/fr.json';
  import type { Action } from '../../types/Action';
  import type { VueBase } from '../../types/VueBase';
  import { annoncerPrincipale } from '../../lib/principal.svelte';
  import { visee, viser } from '../../lib/viser.svelte';
  import BoiteStockage from './circuit/BoiteStockage.svelte';
  import ColonneTete from './circuit/ColonneTete.svelte';
  import Chaine from './Chaine.svelte';
  import Demandes from './Demandes.svelte';
  import FileAtelier from './FileAtelier.svelte';
  import EtoilesMontage from './EtoilesMontage.svelte';
  import Garder from './Garder.svelte';
  import ImageObjet from './ImageObjet.svelte';
  import MontageAssembleuse from './MontageAssembleuse.svelte';
  import MontageConstructeur from './MontageConstructeur.svelte';
  import MontageFaconneuse from './MontageFaconneuse.svelte';

  let { vue, batiment }: { vue: VueBase; batiment: Atelier } = $props();

  const t = textes.jeu.atelier;
  const rayons: Record<string, string> = t.rayons;
  const metauxNoms: Record<string, string> = textes.jeu.faconneuse.metaux;
  const nomsBatiments: Record<string, { nom: string }> = textes.jeu.batiments;
  const catalogue = jeu.catalogue!;
  const PRETS = 'prets';

  /** D1609 : le métal choisi pour chaque pièce de la Façonneuse. */
  let metaux = $state<Record<string, string>>({});
  // D2082 (Preda, 01/01) : les pièges se fabriquent au Chantier, par ses Robx.
  const recettes = $derived(recettesDe(catalogue, vue, batiment, metaux).filter((r) => r.rayon !== 'pieges'));
  /** Ce qui désigne un produit dans la liste : la pièce à la Façonneuse (quel que soit son métal), sinon la recette. */
  const cle = (r: Fiche) => (r.piece ? r.sortie : r.id);
  const niveau = $derived(vue.etat.batiments[batiment]?.niveau ?? 0);
  const machine = $derived(vue.etat[batiment]);
  const suite = $derived(machine.suite ?? []);
  const file = catalogue.production.file_ateliers;
  const places = $derived(file.places + Math.floor(niveau / file.tous_les));
  const enCours = $derived(machine.recette ? (recettes.find((r) => r.sortie === sortieDe(catalogue, vue, batiment, machine.recette!)) ?? null) : null);
  const occupe = $derived(!!machine.recette && (!machine.quantite || resteCommande(vue, batiment) > 1e-6));

  const ouverte = (r: Fiche) => niveau >= (r.niveau ?? 0) && (!r.ligue || vue.etat.ligue === r.ligue);
  const pretes = $derived(new Map(recettes.map((r) => [cle(r), ouverte(r) ? faisables(catalogue, vue, batiment, r) : 0])));
  const nbPretes = $derived([...pretes.values()].filter((n) => n > 0).length);
  /** D1627 : la collection du Constructeur : ce que la base a déjà monté au moins une fois. */
  const montes = $derived(recettes.filter((r) => vue.etat.sorties_faites?.[r.sortie] !== undefined).length);
  /** D1628, D1632 : les plans du Constructeur, les programmes des bras de l'Assembleuse : recette → [temps en part de l'usine, étoiles]. */
  const plans = $derived(batiment === 'constructeur' ? plansMontage(vue) : batiment === 'assembleuse' ? programmesBras(vue) : {});
  const tm = $derived(batiment === 'assembleuse' ? textes.jeu.programme : textes.jeu.montage);
  /** D1634 : les étoiles d'un programme donnent aussi des objets en plus. */
  function gagne([part, n]: [number, number]): string {
    const temps = remplir(tm.gagne, { p: nombre((1 - part) * 100) });
    const plus = batiment === 'assembleuse' && n > 0 ? catalogue.programmes.regles.objets_en_plus_pct[n - 1] : 0;
    return plus ? `${temps} · ${remplir(textes.jeu.programme.en_plus, { p: nombre(plus) })}` : temps;
  }
  const seMonte = (r: Fiche) => batiment === 'constructeur' || (batiment === 'assembleuse' && seProgramme(vue, r.id));
  const nbAMonter = $derived(recettes.filter(seMonte).length);
  const etoiles = $derived(Object.values(plans).reduce((n, p) => n + p[1], 0));
  let plan = $state<Fiche | null>(null);
  function touche(e: KeyboardEvent) {
    const ecrit = e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement || e.target instanceof HTMLSelectElement;
    if (!seMonte(vise) || plan || ecrit || e.ctrlKey || e.altKey || e.metaKey || e.key.toLowerCase() !== 'm') return;
    if (document.querySelector('[role="dialog"], [aria-modal="true"]') || !ouverte(vise)) return;
    e.preventDefault();
    plan = vise;
  }
  /** Les rayons, dans l'ordre des données du jeu. */
  const listeRayons = $derived([...new Set(recettes.map((r) => r.rayon ?? 'divers'))]);

  let rayonVu = $state<string | null>(null);
  let cherche = $state('');
  let choisie = $state<string | null>(null);
  /** Le chemin suivi d'une matière à l'autre, pour revenir. */
  let pile = $state<string[]>([]);
  const rayon = $derived(rayonVu ?? enCours?.rayon ?? (nbPretes > 0 ? PRETS : listeRayons[0]));
  const plat = (s: string) => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase();
  /** Les générations d'un même objet se suivent ; le reste garde l'ordre des données du jeu. */
  function parGeneration(liste: Fiche[]): Fiche[] {
    const racine = (r: Fiche) => generationDe(r.sortie)?.racine ?? r.sortie;
    const rang = new Map<string, number>();
    for (const r of liste) if (!rang.has(racine(r))) rang.set(racine(r), rang.size);
    const generation = (r: Fiche) => generationDe(r.sortie)?.generation ?? 0;
    return [...liste].sort((x, y) => rang.get(racine(x))! - rang.get(racine(y))! || generation(x) - generation(y));
  }
  const montrees = $derived.by(() => {
    const mot = plat(cherche.trim());
    if (mot) return recettes.filter((r) => plat(nomObjet(r.sortie)).includes(mot));
    if (rayon === PRETS) return recettes.filter((r) => (pretes.get(cle(r)) ?? 0) > 0);
    return parGeneration(recettes.filter((r) => (r.rayon ?? 'divers') === rayon));
  });
  const vise = $derived(
    recettes.find((r) => cle(r) === choisie) ?? (cherche ? montrees[0] : undefined) ?? (rayonVu === null ? enCours : null) ?? montrees[0] ?? recettes[0],
  );

  /** D2041 : au téléphone, la fiche du produit choisi est ouverte ; Retour la ferme. */
  let tiroir = $state(false);
  $effect(() => (ui.etroit && tiroir ? fermable(() => (tiroir = false)) : undefined));
  /** Posé dans le cadre du jeu, hors de la page qui défile. */
  function portail(n: HTMLElement) {
    document.querySelector('.fd')?.appendChild(n);
    return { destroy: () => n.remove() };
  }

  let voulu = $state<number | null>(null);
  /** Une pièce peut prendre plusieurs coulées, ou une coulée en donner un nombre à virgule : on commande alors à la pièce. */
  const pas = $derived(Number.isInteger(vise.quantite) ? vise.quantite : 1);
  const max = $derived(pretes.get(cle(vise)) ?? 0);
  /** Ce qui est déjà commandé ici : la chaîne ne se repropose que si on demande un autre nombre. */
  const commandes = $derived(commande(catalogue, vue, batiment, vise.sortie));
  const quantite = $derived(Math.max(pas, Math.ceil((voulu ?? pas) / pas) * pas));
  const lots = $derived(lotsPour(vise, quantite));
  const heures = $derived.by(() => {
    const h = dureeLot(catalogue, vue, batiment, vise);
    return h === null ? null : h * lots;
  });
  const valeur = $derived(rachat(catalogue, vise.sortie) * quantite);
  const valeurMatieres = $derived(vise.entrees.reduce((s, e) => s + rachat(catalogue, e.objet) * e.quantite * lots, 0));
  const effet = $derived(effetObjet(catalogue, vise.sortie) || descriptionObjet(vise.sortie) || '');

  function choisir(id: string, depuis = false, combien: number | null = null) {
    pile = depuis ? [...pile, cle(vise)] : [];
    // Le rayon ouvert reste ouvert, même quand ce qui est prêt change ; sinon celui du produit.
    rayonVu = rayon;
    if (!cherche && !montrees.some((r) => cle(r) === id)) rayonVu = recettes.find((r) => cle(r) === id)?.rayon ?? rayonVu;
    choisie = id;
    voulu = combien;
    tiroir = true;
  }
  function revenir() {
    const avant = pile.at(-1);
    pile = pile.slice(0, -1);
    choisie = avant ?? null;
    voulu = null;
  }
  function changerRayon(id: string) {
    rayonVu = id;
    cherche = '';
    choisie = null;
    pile = [];
    voulu = null;
  }
  /** D1610 : la matière qui manque s'ouvre chez elle, avec la quantité qu'il faut. */
  function suivre(s: Source, objet: string, manque: number) {
    if (s.recette) choisir(s.recette, true, manque > 0 ? Math.ceil(manque - 1e-6) : null);
    else if (s.chemin) {
      if (s.batiment) viser(s.batiment, objet, manque);
      aller(s.chemin);
    }
  }
  $effect(() => {
    if (visee.batiment !== batiment) return;
    untrack(() => {
      const r = recettes.find((x) => x.sortie === visee.objet);
      if (r) choisir(cle(r), false, visee.quantite);
      visee.batiment = null;
    });
  });
  function lancer(ensuite: boolean) {
    const lancement: Action = { type: 'lancer_atelier', batiment, recette: vise.id, quantite, ensuite };
    const ramener = ensuite && occupe ? [] : aRamener(vue, batiment, vise, quantite);
    const action: Action = ramener.length
      ? { type: 'lot', actions: [...ramener.map((b): Action => ({ type: 'vider', batiment: b, partie: 'sortie' })), lancement] }
      : lancement;
    const faite = { recette: vise.id, quantite };
    void agir(action, remplir(ensuite && occupe ? t.en_file : t.lance, { n: nombre(quantite), nom: nomObjet(vise.sortie) })).then(
      (ok) => {
        if (!ok) return;
        noterFabrication(batiment, faite.recette, faite.quantite);
        tiroir = false;
      },
    );
  }

  /** Le panneau « Reste à préparer » est là : son bouton lance tout, celui d'en dessous ne ferait rien. */
  let enChaine = $state(false);

  // D1610 : la Façonneuse et son carnet.
  let montage = $state(false);
  const aMonter = $derived(!!vise.piece && !vise.plan);
  const libre = $derived(batiment === 'faconneuse' && ligneLibre(vue));
  const machines = $derived(batiment === 'faconneuse' ? machinesDuColon(catalogue, vue) : {});
  const moules = $derived(batiment === 'faconneuse' ? moulesDuColon(catalogue, vue) : []);
  const nomMachine = (k: string) => catalogue.faconneuse_lignes.machine.find((m) => m.id === k)?.nom ?? k;
  // Le bouton de la fiche, gardé dans la barre des onglets quand la page défile.
  let place = $state<HTMLElement | null>(null);
  annoncerPrincipale(() => {
    if (aMonter) return { bouton: t.monter, agir: () => (montage = true) };
    if (!ouverte(vise) || max < pas || (occupe && suite.length >= places)) return null;
    const nom = { n: nombre(quantite), nom: nomObjet(vise.sortie) };
    return { bouton: remplir(occupe ? t.mettre_en_file : t.lancer, nom), agir: () => lancer(occupe) };
  }, () => place);
  /** Les machines d'un montage possible : celui à qui il en manque le moins. */
  const besoin = $derived.by(() => {
    if (!vise.piece) return null;
    const chemins = vise.piece.chemin.map((c) => {
      const liste = [...new Set(c.machines)].map((k) => ({ k, faut: c.machines.filter((x) => x === k).length, ai: machines[k] ?? 0 }));
      const moule = c.moule ?? vise.piece!.moule;
      const manque = liste.reduce((s, m) => s + Math.max(0, m.faut - m.ai), 0) + (moules.includes(moule) ? 0 : 1);
      return { liste, moule, manque };
    });
    return chemins.sort((a, b) => a.manque - b.manque)[0] ?? null;
  });
</script>

<section class="fabrique">
  <FileAtelier {vue} {batiment} />
  <!-- Ce que demandent les compagnies tient en une ligne ; les produits et « Fabriquer » d'abord. -->
  <Demandes {vue} {batiment} />

  <div class="corps">
    <div class="liste">
      {#if batiment === 'constructeur' || etoiles}<p class="collection">{#if batiment === 'constructeur'}{remplir(textes.jeu.moment.collection, { n: montes, total: recettes.length })}{#if etoiles} · {/if}{/if}{#if etoiles}{remplir(textes.jeu.montage.total, { n: etoiles, total: nbAMonter * 3 })}{/if}</p>{/if}
      <input type="search" placeholder={t.chercher} aria-label={t.chercher} bind:value={cherche} oninput={() => ((choisie = null), (pile = []))} />
      <div class="rayons" role="tablist" aria-label={t.plans}>
        {#each [PRETS, ...listeRayons] as id (id)}
          <button role="tab" aria-selected={!cherche && rayon === id} class:prets={id === PRETS} onclick={() => changerRayon(id)}>
            {id === PRETS ? t.prets : (rayons[id] ?? id)}{#if id === PRETS}<small>{nbPretes}</small>{/if}
          </button>
        {/each}
      </div>
      <ul>
        {#each montrees as r (cle(r))}
          {@const n = pretes.get(cle(r)) ?? 0}
          <li>
            <button class="produit" aria-current={cle(vise) === cle(r)} class:ferme={!ouverte(r)} onclick={() => choisir(cle(r))}>
              <ImageObjet objet={r.sortie} taille={34} />
              <span class="nom">{nomObjet(r.sortie)}{#if batiment === 'constructeur' && vue.etat.sorties_faites?.[r.sortie] !== undefined}<i class="fait" title={t.deja_monte}>&nbsp;✓</i>{/if}{#if plans[r.id]}&nbsp;&nbsp;<EtoilesMontage n={plans[r.id][1]} taille={11} />{/if}</span>
              {#if niveau < (r.niveau ?? 0)}<small class="verrou">{remplir(t.niv, { n: r.niveau ?? 0 })}</small>
              {:else if !ouverte(r)}<small class="verrou">{t.workers}</small>
              {:else if r.piece && !r.plan}<small class="verrou">{t.a_monter}</small>
              {:else if n > 0}<small class="pret">{nombre(n)}</small>{/if}
            </button>
          </li>
        {:else}
          <li class="aucun">{cherche ? t.aucun_nom : t.aucun_pret}</li>
        {/each}
      </ul>
    </div>

    <!-- D2041 : au téléphone, la fiche était plus bas que l'écran : choisir un produit l'ouvre en bas, par-dessus la liste. -->
    {#snippet fiche()}
      {#if pile.length > 0}
        <button class="retour" onclick={revenir}>← {nomObjet(recettes.find((r) => cle(r) === pile.at(-1))?.sortie ?? '')}</button>
      {/if}
      <header>
        <ImageObjet objet={vise.sortie} taille={84} />
        <div>
          <h3>{nomObjet(vise.sortie)}</h3>
          <p class="effet">{effet}</p>
          <p class="faits">
            <span>{remplir(t.tu_en_as, { n: quantiteCourte(vise.sortie, possede(vue, batiment, vise.sortie)) })}</span>
            {#if commandes > 0}<span class="bon">{remplir(t.deja_commandes, { n: nombre(commandes) })}</span>{/if}
            {#if vise.niveau}<span class:wa={niveau < vise.niveau}>{remplir(t.niveau_requis, { nom: nomsBatiments[batiment].nom, n: vise.niveau })}</span>{/if}
          </p>
          {#if seMonte(vise) && ouverte(vise)}
            <p class="faits montage">
              {#if plans[vise.id]}<EtoilesMontage n={plans[vise.id][1]} /><span class="bon">{gagne(plans[vise.id])}</span>{:else}<span>{tm.aide_usine}</span>{/if}
              <button class="btn ghost" onclick={() => (plan = vise)}>{tm.ouvrir}{ui.etroit ? '' : ' [M]'}</button>
            </p>
          {/if}
          {#if vise.plan}
            <p class="faits">
              <span>{remplir(vise.plan.mesures.perte > 0 ? t.plan_donne : t.plan_sans_perte, { n: nombre(piecesParCoulee(vise.plan), piecesParCoulee(vise.plan) % 1 ? 1 : 0), p: nombre(vise.plan.mesures.perte * 100) })}</span>
              <span>{remplir(t.plan_coute, { cpu: cpuLigne(catalogue, vise.plan), mw: nombre(vise.plan.mesures.mw, 1) })}</span>
              <button class="lien" onclick={() => (montage = true)}>{t.revoir_plan}</button>
            </p>
          {/if}
        </div>
      </header>

      {#if vise.piece && vise.piece.metaux.length > 1}
        <div class="metaux" role="radiogroup" aria-label={t.metal}>
          {#each vise.piece.metaux as m (m)}
            <button role="radio" aria-checked={vise.metal === m} onclick={() => (metaux[vise.sortie] = m)}>{metauxNoms[m] ?? m}</button>
          {/each}
        </div>
      {/if}
      {#if aMonter && besoin}
        <p class="effet">{t.monter_aide}</p>
        <ul class="matieres">
          {#each besoin.liste as m (m.k)}
            {@const objet = `machine_${m.k}`}
            <li class:manque={m.ai < m.faut}>
              <ImageObjet objet={objet} taille={40} />
              <span class="quoi">
                <b>{nomMachine(m.k)}</b>
                {#if m.ai < m.faut}
                  <span class="ou">
                    {#each sources(catalogue, batiment, objet).slice(0, 3) as s (s.nom)}<button onclick={() => suivre(s, objet, m.faut - m.ai)}>{s.nom}</button>{/each}
                  </span>
                {/if}
              </span>
              <span class="compte mono"><b>{nombre(m.ai)}</b> / {m.faut}</span>
            </li>
          {/each}
          {#if besoin.moule !== 'lingot'}
            {@const objet = `moule_${besoin.moule}`}
            {@const ai = moules.includes(besoin.moule)}
            <li class:manque={!ai}>
              <ImageObjet objet={objet} taille={40} />
              <span class="quoi">
                <b>{nomObjet(objet)}</b>
                {#if !ai}
                  <span class="ou">
                    {#each sources(catalogue, batiment, objet).slice(0, 3) as s (s.nom)}<button onclick={() => suivre(s, objet, 1)}>{s.nom}</button>{/each}
                  </span>
                {/if}
              </span>
              <span class="compte mono"><b>{ai ? 1 : 0}</b> / 1</span>
            </li>
          {/if}
        </ul>
        <div class="boutons"><button class="btn plein" disabled={jeu.occupe} onclick={() => (montage = true)}>{t.monter}</button></div>
      {:else}
      <ul class="matieres">
        {#each vise.entrees as e (e.objet)}
          {@const faut = e.quantite * lots}
          {@const ai = possede(vue, batiment, e.objet)}
          {@const ailleurs = auxSorties(vue, e.objet, batiment)}
          <li class:manque={ai + 1e-6 < faut}>
            <ImageObjet objet={e.objet} taille={40} />
            <span class="quoi">
              <b>{nomObjet(e.objet)}</b>
              <span class="ou">
                {#each sources(catalogue, batiment, e.objet).slice(0, 3) as s (s.nom)}
                  <button onclick={() => suivre(s, e.objet, faut - ai)}>{s.nom}</button>
                {/each}
              </span>
              {#if ailleurs.length}<small>{ailleurs.map(([b, q]) => remplir(t.a_la_sortie, { n: quantiteCourte(e.objet, q), nom: nomsBatiments[b].nom })).join(' · ')}</small>{/if}
            </span>
            <span class="compte mono"><b>{quantiteCourte(e.objet, ai)}</b> / {quantiteCourte(e.objet, faut)}</span>
          </li>
        {/each}
      </ul>

      <div class="commande">
        <span class="pas">
          <button aria-label={t.moins} disabled={quantite <= pas} onclick={() => (voulu = Math.max(pas, quantite - pas))}>−</button>
          <input type="number" min={pas} step={pas} max="1000000" value={quantite} onchange={(ev) => (voulu = Math.min(1_000_000, Math.max(pas, Number(ev.currentTarget.value) || pas)))} aria-label={t.nombre} />
          <button aria-label={t.plus} onclick={() => (voulu = Math.min(1_000_000, quantite + pas))}>+</button>
          {#if max > 0}<button class="max" title={t.max_aide_tout} onclick={() => (voulu = max)}>{remplir(t.max, { n: nombre(max) })}</button>{/if}
        </span>
        <span class="chiffres">
          {#if heures !== null}<span>{remplir(t.temps, { temps: duree(heures * 3600) })}</span>{/if}
          {#if valeur > 0}<span>{remplir(t.rachat, { tx: nombre(Math.round(valeur)) })}</span>{/if}
          {#if valeur > 0 && valeurMatieres > 0}<span class="doux">{remplir(t.matieres_valent, { tx: nombre(Math.round(valeurMatieres)) })}</span>{/if}
        </span>
      </div>
      <!-- D1613 : il manque des matières : la chaîne entière part d'un geste. -->
      {#if max < quantite && ouverte(vise) && (commandes === 0 || voulu !== null)}<Chaine {vue} {batiment} recette={vise.id} sortie={vise.sortie} {quantite} bind:affichee={enChaine} lancee={() => (voulu = null)} />{/if}
      {#if max >= pas || !enChaine}
      <div class="boutons" bind:this={place}>
        {#if occupe}
          <button class="btn plein" class:ghost={max < quantite} disabled={jeu.occupe || !ouverte(vise) || suite.length >= places} onclick={() => lancer(true)}>
            {suite.length >= places ? t.file_pleine : remplir(t.mettre_en_file, { n: nombre(quantite), nom: nomObjet(vise.sortie) })}
          </button>
          <button class="btn ghost" disabled={jeu.occupe || !ouverte(vise) || max < pas} title={libre ? t.en_meme_temps_aide : undefined} onclick={() => lancer(false)}>{libre ? t.en_meme_temps : t.tout_de_suite}</button>
        {:else}
          <button class="btn plein" class:ghost={max < quantite} disabled={jeu.occupe || !ouverte(vise) || max < pas} onclick={() => lancer(false)}>
            {remplir(t.lancer, { n: nombre(quantite), nom: nomObjet(vise.sortie) })}
          </button>
        {/if}
      </div>
      {/if}
      {#if ouverte(vise)}<Garder {vue} {batiment} recette={vise.id} sortie={vise.sortie} depart={Math.max(quantite, pas * 10)} />{/if}
      {/if}
    {/snippet}
    {#if !ui.etroit}
      <div class="fiche">{@render fiche()}</div>
    {:else if tiroir}
      <div class="tiroir" use:portail>
        <button class="dehors" aria-label={textes.jeu.fiche.fermer} tabindex="-1" onclick={() => (tiroir = false)}></button>
        <div class="fiche panneau" role="dialog" aria-label={nomObjet(vise.sortie)}>
          <button class="fermer" aria-label={textes.jeu.fiche.fermer} onclick={() => (tiroir = false)}>✕</button>
          {@render fiche()}
        </div>
      </div>
    {/if}

    <div class="stock">
      <ColonneTete titre={textes.jeu.stockage.entree} />
      <BoiteStockage {vue} {batiment} partie="entree" />
      <ColonneTete titre={textes.jeu.stockage.sortie} couleur="#b48cff" />
      <BoiteStockage {vue} {batiment} partie="sortie" />
    </div>
  </div>
</section>

<svelte:window onkeydown={touche} />

{#if plan && batiment === 'assembleuse'}
  {@const atelier = untrack(() => atelierBras(vue, plan!.id))}
  {#if atelier}<MontageAssembleuse recette={plan.id} sortie={plan.sortie} {atelier} fermer={() => (plan = null)} />{/if}
{:else if plan}
  <MontageConstructeur {vue} recette={plan.id} sortie={plan.sortie} fermer={() => (plan = null)} />
{/if}
{#if montage && vise.piece}
  <MontageFaconneuse {vue} piece={{ id: vise.sortie, metal: vise.metal ?? 'fer', moule: moules.includes(vise.piece.moule) ? vise.piece.moule : 'lingot' }} fermer={() => (montage = false)} />
{/if}

<style>
  .fabrique {
    display: flex;
    flex-direction: column;
    gap: 16px;
    container-type: inline-size;
  }
  .mono {
    font-family: var(--mono);
  }
  .doux {
    color: #8fb0d3;
  }
  .wa {
    color: #ffcf7a;
  }
  .bon {
    color: #5fe0a0;
  }

  /* Les trois colonnes. */
  .corps {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 18px;
  }
  .liste {
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-width: 0;
  }
  .liste input {
    width: 100%;
    height: 36px;
    padding: 0 12px;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: rgba(4, 10, 22, 0.8);
    color: #e8f3ff;
    font: 14px var(--corps);
  }
  .collection {
    margin: 0;
    font-size: 13px;
    color: #8fb0d3;
  }
  .rayons {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .rayons button {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 4px 9px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: none;
    color: #8fb0d3;
    font: 13px var(--corps);
    cursor: pointer;
  }
  .rayons button:hover {
    border-color: rgba(67, 209, 255, 0.45);
  }
  .rayons button[aria-selected='true'] {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.12);
    color: #e8f3ff;
  }
  .rayons .prets small {
    font: 12px var(--mono);
    color: #5fe0a0;
  }
  .liste ul {
    display: flex;
    flex-direction: column;
    max-height: 250px;
    overflow-y: auto;
    border: 1px solid rgba(120, 190, 255, 0.14);
    background: rgba(4, 10, 22, 0.55);
  }
  .produit {
    display: grid;
    grid-template-columns: 34px minmax(0, 1fr) auto;
    align-items: center;
    gap: 10px;
    width: 100%;
    padding: 5px 10px 5px 5px;
    border: 0;
    border-bottom: 1px solid rgba(120, 190, 255, 0.07);
    background: none;
    color: #c9dbef;
    font: 14px var(--corps);
    text-align: left;
    cursor: pointer;
  }
  .produit:hover {
    background: rgba(67, 209, 255, 0.06);
  }
  .produit[aria-current='true'] {
    background: rgba(67, 209, 255, 0.14);
    color: #e8f3ff;
  }
  .produit.ferme {
    color: #6f88ad;
  }
  .produit .nom {
    overflow-wrap: anywhere;
    line-height: 1.25;
  }
  .fait {
    font-style: normal;
    color: #5fe0a0;
  }
  .produit small {
    font: 12px var(--mono);
    white-space: nowrap;
  }
  .pret {
    color: #5fe0a0;
  }
  .verrou {
    color: #ffcf7a;
  }
  .aucun {
    padding: 14px;
    color: #6f88ad;
    font-size: 13px;
  }

  .fiche {
    display: flex;
    flex-direction: column;
    gap: 14px;
    min-width: 0;
  }
  .retour {
    align-self: flex-start;
    border: 0;
    background: none;
    color: #43d1ff;
    font: 14px var(--corps);
    cursor: pointer;
  }
  .tiroir {
    position: fixed;
    inset: 0;
    z-index: 50;
    display: flex;
    align-items: flex-end;
  }
  .dehors {
    position: absolute;
    inset: 0;
    border: 0;
    background: rgba(2, 6, 14, 0.6);
  }
  .panneau {
    position: relative;
    width: 100%;
    max-height: 82dvh;
    padding: 18px 14px calc(18px + env(safe-area-inset-bottom));
    overflow-y: auto;
    overscroll-behavior: contain;
    background: #050c19;
    border-top: 1px solid rgba(67, 209, 255, 0.45);
  }
  .panneau .fermer {
    position: absolute;
    z-index: 1;
    top: 6px;
    right: 6px;
    width: 44px;
    height: 44px;
    border: 0;
    background: none;
    color: #b9c6d8;
    font: 16px var(--corps);
    cursor: pointer;
  }
  .panneau header {
    padding-right: 40px;
  }
  .fiche header {
    display: grid;
    grid-template-columns: 84px minmax(0, 1fr);
    gap: 14px;
  }
  .fiche header > div {
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 5px;
    min-width: 0;
  }
  h3 {
    font: 700 20px/1.15 var(--titre);
    letter-spacing: 0.04em;
    color: #e8f3ff;
  }
  .effet {
    font-size: 14px;
    line-height: 1.4;
    color: #a9c0da;
  }
  .lien {
    padding: 0;
    border: 0;
    background: none;
    color: #43d1ff;
    font: inherit;
    cursor: pointer;
  }
  .lien:hover {
    text-decoration: underline;
  }
  .metaux {
    display: inline-flex;
    align-self: flex-start;
    border: 1px solid rgba(120, 190, 255, 0.22);
  }
  .metaux button {
    height: 32px;
    padding: 0 16px;
    border: 0;
    background: none;
    color: #8fb0d3;
    font: 14px var(--corps);
    cursor: pointer;
  }
  .metaux button[aria-checked='true'] {
    background: rgba(67, 209, 255, 0.16);
    color: #e8f3ff;
  }
  .faits {
    display: flex;
    flex-wrap: wrap;
    gap: 2px 14px;
    font-size: 13px;
    color: #8fb0d3;
  }
  .matieres {
    display: flex;
    flex-direction: column;
  }
  .matieres li {
    display: grid;
    grid-template-columns: 40px minmax(0, 1fr) auto;
    align-items: center;
    gap: 12px;
    padding: 7px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.1);
  }
  .quoi {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 2px 12px;
    min-width: 0;
  }
  .quoi > b {
    font: 600 15px var(--corps);
    color: #e8f3ff;
  }
  .quoi small {
    width: 100%;
    font-size: 12px;
    color: #b48cff;
  }
  .ou {
    display: inline-flex;
    flex-wrap: wrap;
    gap: 0 10px;
  }
  .ou button {
    padding: 0;
    border: 0;
    background: none;
    color: #7fb4d8;
    font: 13px var(--corps);
    text-decoration: underline;
    text-decoration-color: rgba(127, 180, 216, 0.35);
    text-underline-offset: 3px;
    cursor: pointer;
  }
  .ou button:hover {
    color: #43d1ff;
  }
  .compte {
    font-size: 14px;
    color: #8fb0d3;
    white-space: nowrap;
  }
  .compte b {
    font-weight: 400;
    font-size: 17px;
    color: #5fe0a0;
  }
  .manque .compte b {
    color: #ff8a8a;
  }
  .commande {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 10px 18px;
    padding-top: 12px;
    border-top: 1px solid rgba(120, 190, 255, 0.18);
  }
  .chiffres {
    display: flex;
    flex-wrap: wrap;
    gap: 2px 14px;
    font: 13px var(--mono);
    color: #c9dbef;
  }
  .pas {
    display: inline-flex;
    align-items: center;
    border: 1px solid rgba(120, 190, 255, 0.22);
  }
  .pas button {
    min-width: 36px;
    height: 36px;
    border: 0;
    background: none;
    color: #8fb0d3;
    font-size: 16px;
    cursor: pointer;
  }
  .pas button:disabled {
    opacity: 0.35;
  }
  .pas input {
    width: 74px;
    height: 36px;
    border: 0;
    background: none;
    color: #e8f3ff;
    font: 17px var(--mono);
    text-align: center;
    appearance: textfield;
  }
  .pas input::-webkit-inner-spin-button {
    display: none;
  }
  .pas .max {
    padding: 0 12px;
    border-left: 1px solid rgba(120, 190, 255, 0.22);
    font: 700 12px var(--titre);
    letter-spacing: 0.08em;
    color: #43d1ff;
  }
  .boutons {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .boutons .plein {
    flex: 1 1 240px;
    width: auto;
  }
  .stock {
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-width: 0;
  }
  @container (min-width: 680px) {
    .corps {
      grid-template-columns: minmax(210px, 270px) minmax(0, 1fr);
    }
    .stock {
      grid-column: 1 / -1;
      display: grid;
      grid-template-columns: 1fr 1fr;
      grid-template-rows: auto auto;
      grid-auto-flow: column;
      gap: 10px 18px;
    }
    .liste ul {
      max-height: 440px;
    }
  }
  @container (min-width: 1000px) {
    .corps {
      grid-template-columns: 280px minmax(0, 1fr) 240px;
    }
    .stock {
      grid-column: auto;
      display: flex;
    }
  }
  :global(.fd.etroit) :is(.produit, .rayons button, .liste input, .pas button, .pas input, .btn, .retour, .metaux button) {
    min-height: 44px;
  }
  :global(.fd.etroit) .ou button {
    min-height: 32px;
  }
</style>
