<script lang="ts">
  // D888 : la page de distribution des Superviseurs ou des Bastions de la planète, ouverte depuis le rail. Il y en a
  // beaucoup (23 Superviseurs, 31 Bastions sur Teide) : en cartes, les plus proches de la base ; puis tous, en liste
  // compacte rangée par danger (D1432), avec des filtres. Une ligne ouvre la page du lieu.
  import { api } from '../../lib/api';
  import { heure, jeu, niveauCouveeStructure } from '../../lib/base.svelte';
  import { ecart, coordonnees, type Point } from '../../lib/carte';
  import { cheminBastion, cheminCouvee, cheminSuperviseur, cheminVue, SUJET_BASE } from '../../lib/ecrans';
  import { santeRuche, toutesRuches } from '../../lib/combat.svelte';
  import { avancementHorde, etatCouvee, naissanceRuche, numeroCouvee } from '../../lib/couvees';
  import type { Couveuse } from '../../types/Couveuse';
  import { aller } from '../../lib/etat.svelte';
  import { dureeJeuReel, nombre, remplir } from '../../lib/format';
  import {
    bastions,
    COULEURS_FRONT,
    etatBastion,
    ravitaillement,
    statutBastion,
    superviseurProche,
    type StatutBastion,
  } from '../../lib/front';
  import { IMAGES, PHOTOS_ESSAIM } from '../../lib/images';
  import Lien from '../../lib/Lien.svelte';
  import { ui } from '../../lib/interface.svelte';
  import textes from '../../textes/fr.json';
  import type { EtatSuperviseur } from '../../types/EtatSuperviseur';
  import type { GenreBastion } from '../../types/GenreBastion';
  import type { VueBase } from '../../types/VueBase';

  let { vue, sorte }: { vue: VueBase; sorte: 'superviseurs' | 'bastions' | 'couvees' } = $props();

  const t = textes.jeu.reseau;
  const tf = textes.jeu.front;
  /** Combien de « proches » en tête de page. */
  const PROCHES = 4;
  const carte = jeu.catalogue!.carte;

  let instant = $state(Math.floor(heure()));
  $effect(() => {
    const minuteur = setInterval(() => (instant = Math.floor(heure())), 5000);
    return () => clearInterval(minuteur);
  });

  /** La distance à la base, en km (1 u = 100 m, D831), par le plus court chemin (les bords se touchent). */
  function km(p: Point): number {
    const e = ecart(vue.base as Point, p);
    return Math.hypot(e[0], e[1]) / 10;
  }
  const kmTexte = (k: number) => remplir(t.km, { km: nombre(k, k < 10 ? 1 : 0) });

  // --- Superviseurs : leur état vient du serveur (D817), relu chaque minute. ---
  let etats = $state<EtatSuperviseur[]>([]);
  let prises = $state<string[]>([]);
  let rayon = $state(0);
  // D1432 : tant que rien n'est lu, la page ne dit pas que tout va bien ; en panne, elle le dit et se relit.
  let lecture = $state<'charge' | 'ok' | 'erreur'>('charge');
  let essai = $state(0);
  function relire() {
    lecture = 'charge';
    essai += 1;
  }
  $effect(() => {
    void sorte;
    lecture = 'charge';
  });
  const pret = $derived(sorte === 'bastions' || lecture === 'ok');
  $effect(() => {
    void essai;
    if (sorte !== 'superviseurs') return;
    const planete = jeu.planete;
    const lire = () =>
      void api
        .superviseurs(planete)
        .then((r) => {
          etats = r.etats;
          prises = r.prises;
          rayon = r.rayon_u;
          lecture = 'ok';
        })
        .catch(() => {
          if (lecture !== 'ok') lecture = 'erreur';
        });
    lire();
    const minuteur = setInterval(lire, 60_000);
    return () => clearInterval(minuteur);
  });

  type EtatSup = 'service' | 'abimes' | 'hs';
  const sups = $derived(
    (carte.superviseurs as Point[])
      .map((point, i) => {
        const e = etats[i];
        const prise = prises.includes(`superviseur:${i}`);
        const infeste = e?.infeste ?? false;
        const pct = prise ? 0 : (e?.pct ?? 100);
        const etat: EtatSup = prise || infeste || pct <= 0 ? 'hs' : pct < 100 ? 'abimes' : 'service';
        const d = km(point);
        return {
          i,
          point,
          km: d,
          pct,
          infeste,
          prise,
          etat,
          couvre: rayon > 0 && d * 10 <= rayon,
          region: [] as number[],
        };
      })
      .sort((a, b) => a.km - b.km),
  );
  /** Les bastions de la région d'un Superviseur : ceux dont il est le plus proche (sa liaison, D862). */
  const regions = $derived.by(() => {
    const parSup = new Map<number, number[]>();
    bastions().forEach((b, rang) => {
      const s = superviseurProche(b.point as Point);
      if (s) parSup.set(s.numero, [...(parSup.get(s.numero) ?? []), rang]);
    });
    return parSup;
  });
  const COULEUR_SUP: Record<EtatSup, string> = { service: '#5fe0a0', abimes: '#ffb547', hs: '#ff6b78' };

  // --- Bastions : l'état estimé à l'heure du jeu (front.ts), comme sur leur page. ---
  const forts = $derived(
    bastions()
      .map((fiche, rang) => {
        const b = etatBastion(vue, rang, instant);
        const statut = statutBastion(vue, rang, b);
        return {
          rang,
          fiche,
          km: km(fiche.point as Point),
          statut,
          tombe: b.tombe_le != null,
          ravit: ravitaillement(b, rang),
          etat: b.etat_pct,
          // D899 : les hordes de l'Essaim qui marchent sur lui.
          hordes: (vue.etat.hordes ?? []).filter((h) => h.bastion === rang && h.depart <= instant && instant < h.arrivee).length,
        };
      })
      .sort((a, b) => a.km - b.km),
  );
  const imageGenre = (g: GenreBastion) => (g === 'repli' ? IMAGES.bastionReserve : g === 'nid' ? IMAGES.bastionNid : IMAGES.bastion);

  // --- Couvées (D901, essai) : leur Couveuse vient du panneau d'essai, relu toutes les 10 s. ---
  let couveuses = $state<Couveuse[]>([]);
  $effect(() => {
    void essai;
    if (sorte !== 'couvees' || !jeu.tempsReglable) return;
    let fini = false;
    const lire = () =>
      void api
        .admin()
        .then((p) => {
          if (fini) return;
          couveuses = p.couveuses;
          lecture = 'ok';
        })
        .catch(() => {
          if (!fini && lecture !== 'ok') lecture = 'erreur';
        });
    lire();
    const minuteur = setInterval(lire, 10_000);
    return () => {
      fini = true;
      clearInterval(minuteur);
    };
  });
  type EtatCouvee = 'active' | 'inactive' | 'detruite';
  const COULEUR_COUVEE: Record<EtatCouvee, string> = { active: '#ff6b78', inactive: '#8fa3b8', detruite: '#5a6472' };
  const couvees = $derived.by(() => {
    const lieux = new Map(toutesRuches(vue).map((r) => [r.ruche, r]));
    return couveuses
      .flatMap((c) => {
        const r = lieux.get(c.ruche);
        if (!r) return [];
        const etat: EtatCouvee = c.detruite ? 'detruite' : c.pause !== undefined ? 'inactive' : 'active';
        // D939 : inactive, elle pond au ralenti.
        const part = avancementHorde(c, instant);
        // D903 : les barres de la couvée, la moyenne de celles de ses bâtiments.
        const barres = etatCouvee(naissanceRuche(c.ruche, vue), c.detruite ? 0 : santeRuche(c.ruche, vue), instant);
        return [{ c, point: r.point as Point, nid: r.nid, etat, part, km: km(r.point as Point), fonctionnement: barres.fonctionnement, degats: barres.degats }];
      })
      .sort((a, b) => a.km - b.km);
  });

  // --- Filtres ---
  let filtre = $state('tous');
  $effect(() => {
    void sorte;
    filtre = 'tous';
  });
  const filtres = $derived(Object.entries(sorte === 'superviseurs' ? t.filtres_sup : sorte === 'couvees' ? t.filtres_couvee : t.filtres_bastion));
  // D1432 : la liste va du plus au moins dangereux, puis du plus proche au plus loin (l'ordre reçu, que le tri garde).
  /** Sa première horde : celle qui marche sur la base du joueur d'abord, sinon la première arrivée. */
  const premiereHorde = (k: (typeof couvees)[number]) =>
    k.c.hordes.slice().sort((a, b) => Number(b.base === jeu.nom) - Number(a.base === jeu.nom) || a.arrivee - b.arrivee)[0] ?? null;
  const dangerCouvee = (k: (typeof couvees)[number]) => {
    const h = premiereHorde(k);
    return h ? (h.base === jeu.nom ? 0 : 1) : k.etat === 'active' ? 2 : k.etat === 'inactive' ? 3 : 4;
  };
  const couveesFiltrees = $derived(
    couvees.filter((c) => filtre === 'tous' || c.etat === filtre).sort((a, b) => dangerCouvee(a) - dangerCouvee(b) || a.km - b.km || b.c.niveau - a.c.niveau),
  );
  const DANGER_SUP: Record<EtatSup, number> = { hs: 0, abimes: 1, service: 2 };
  const supsFiltres = $derived(
    sups.filter((s) => filtre === 'tous' || s.etat === filtre).sort((a, b) => DANGER_SUP[a.etat] - DANGER_SUP[b.etat] || a.pct - b.pct || a.km - b.km),
  );
  // Ce qu'on peut encore sauver d'abord ; les tombés à la fin.
  const DANGER_FORT: Record<StatutBastion, number> = { sec: 0, faible: 1, ok: 2, reserve: 3, infecte: 4, ruine: 5 };
  const fortsFiltres = $derived(
    forts
      .filter((f) => (filtre === 'tous' ? true : filtre === 'tombes' ? f.tombe : !f.tombe && f.fiche.genre === filtre))
      .sort(
        (a, b) =>
          Number(a.tombe) - Number(b.tombe) || Number(b.hordes > 0) - Number(a.hordes > 0) || DANGER_FORT[a.statut] - DANGER_FORT[b.statut] || a.km - b.km,
      ),
  );
  const nombreFiltre = (cle: string) =>
    sorte === 'couvees'
      ? cle === 'tous'
        ? couvees.length
        : couvees.filter((c) => c.etat === cle).length
      : sorte === 'superviseurs'
      ? cle === 'tous'
        ? sups.length
        : sups.filter((s) => s.etat === cle).length
      : cle === 'tous'
        ? forts.length
        : cle === 'tombes'
          ? forts.filter((f) => f.tombe).length
          : forts.filter((f) => !f.tombe && f.fiche.genre === cle).length;

  /** Les compteurs de l'en-tête. */
  const compteurs = $derived(
    sorte === 'couvees'
      ? (['active', 'inactive', 'detruite'] as const).map((k) => ({ n: couvees.filter((c) => c.etat === k).length, nom: t.compte_couvee[k], couleur: COULEUR_COUVEE[k] }))
      : sorte === 'superviseurs'
      ? (['service', 'abimes', 'hs'] as const).map((k) => ({ n: sups.filter((s) => s.etat === k).length, nom: t.compte_sup[k], couleur: COULEUR_SUP[k] }))
      : [
          { n: forts.filter((f) => !f.tombe && f.statut !== 'reserve').length, nom: t.compte_bastion.service, couleur: COULEURS_FRONT.ok },
          { n: forts.filter((f) => f.statut === 'reserve').length, nom: t.compte_bastion.repli, couleur: COULEURS_FRONT.reserve },
          { n: forts.filter((f) => f.tombe).length, nom: t.compte_bastion.tombes, couleur: COULEURS_FRONT.infecte },
        ],
  );
  function texteHorde(k: (typeof couvees)[number]): string {
    const h = premiereHorde(k);
    return h ? remplir(h.base === jeu.nom ? t.horde_vers_toi : t.horde_dans, { temps: dureeJeuReel(Math.max(0, h.arrivee - instant)) }) : '';
  }
  const texteSup: Record<EtatSup, string> = t.statuts_sup;
  const texteStatut = (s: StatutBastion) => (tf.statuts as Record<StatutBastion, string>)[s];
  const nomSup = (i: number) => remplir(textes.jeu.raid.nom_superviseur, { n: i + 1 });
</script>

<div class="page-reseau" class:etroit={ui.etroit}>
  <section class="hero">
    <img class="fond" src={sorte === 'superviseurs' ? IMAGES.supRelais : sorte === 'couvees' ? (PHOTOS_ESSAIM.ruche ?? IMAGES.hordeTete) : IMAGES.bastion} alt="" />
    <div class="voile"></div>
    <div class="contenu">
      <h1>{t[sorte]}</h1>
      <p class="role">{sorte === 'superviseurs' ? t.role_superviseurs : sorte === 'couvees' ? t.role_couvees : t.role_bastions}</p>
      <ul class="compteurs">
        {#each compteurs as c (c.nom)}
          <li><b style:color={c.couleur}>{c.n}</b> {c.nom}</li>
        {/each}
      </ul>
    </div>
  </section>

  {#snippet carteSup(s: (typeof sups)[number], grande: boolean)}
    {@const region = regions.get(s.i) ?? []}
    <!-- D891 : un clic ouvre la page du Superviseur (ses bâtiments). D918 : un clic n'importe où sur la carte, sans
         passer par « Ouvrir le Superviseur ». -->
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
    <article
      class="carte bouton"
      class:grande
      class:hs={s.etat === 'hs'}
      style:--ton={COULEUR_SUP[s.etat]}
      title={t.ouvrir_sup}
      onclick={(e) => {
        if (!(e.target as HTMLElement).closest('a, button')) aller(cheminSuperviseur(s.i));
      }}
    >
      <div class="photo">
        <img src={IMAGES.superviseur} alt="" loading="lazy" />
        <span class="dist">{kmTexte(s.km)}</span>
        {#if s.couvre}<span class="badge">{t.couvre_base}</span>{/if}
      </div>
      <div class="texte">
        <h3><Lien vers={cheminSuperviseur(s.i)}>{nomSup(s.i)}</Lien></h3>
        <p class="coord">{coordonnees(s.point, 1)}</p>
        {#if s.prise}
          <p class="alerte">{t.prise}</p>
        {:else if s.infeste}
          <p class="alerte">{t.hs}</p>
        {:else}
          <div class="jauge">
            <span>{t.etat}</span><b>{Math.round(s.pct)} %</b>
            <i><em style:width="{s.pct}%"></em></i>
          </div>
        {/if}
        {#if grande}
          <p class="region">
            <span>{t.region}</span>
            {#if region.length === 0}{t.aucun}{/if}
            {#each region as r, k (r)}{k > 0 ? ' · ' : ''}<Lien vers={cheminBastion(r)}>{bastions()[r].nom}</Lien>{/each}
          </p>
          <button class="lien" onclick={() => aller(cheminVue('planete', SUJET_BASE))}>{t.voir_carte} ›</button>
        {/if}
      </div>
    </article>
  {/snippet}

  {#snippet carteBastion(f: (typeof forts)[number], grande: boolean)}
    <button
      class="carte bouton"
      class:grande
      class:tombe={f.tombe}
      style:--ton={COULEURS_FRONT[f.statut]}
      onclick={() => aller(cheminBastion(f.rang))}
      title={t.ouvrir}
    >
      <span class="photo">
        <img src={imageGenre(f.fiche.genre)} alt="" loading="lazy" />
        <span class="dist">{kmTexte(f.km)}</span>
        <!-- D1432 : ce qu'il garde, pas un état : son état est le mot en dessous, le même que sur sa page. -->
        <span class="genre">{tf.genres[f.fiche.genre]}</span>
      </span>
      <span class="texte">
        <span class="h3">{remplir(tf.titre, { nom: f.fiche.nom })}</span>
        <span class="statut">{texteStatut(f.statut)}</span>
        {#if f.hordes > 0}<span class="hordes">{remplir(f.hordes > 1 ? t.hordes_n : t.hordes_1, { n: f.hordes })}</span>{/if}
        {#if !f.tombe}
          <span class="jauge">
            <span>{t.ravitaillement}</span><b>{Math.round(f.ravit)} %</b>
            <i><em style:width="{Math.min(100, f.ravit)}%"></em></i>
          </span>
          {#if grande}
            <span class="jauge">
              <span>{t.etat}</span><b>{Math.round(f.etat)} %</b>
              <i><em style:width="{f.etat}%"></em></i>
            </span>
          {/if}
        {/if}
      </span>
    </button>
  {/snippet}

  {#snippet carteCouvee(k: (typeof couvees)[number], grande: boolean)}
    <button
      class="carte bouton"
      class:grande
      class:tombe={k.etat === 'detruite'}
      class:dort={k.etat === 'inactive'}
      style:--ton={COULEUR_COUVEE[k.etat]}
      onclick={() => aller(cheminCouvee(k.c.ruche))}
      title={t.ouvrir_couvee}
    >
      <span class="photo">
        <img src={PHOTOS_ESSAIM.ruche ?? IMAGES.hordeTete} alt="" loading="lazy" />
        <span class="dist">{kmTexte(k.km)}</span>
        <span class="genre">{remplir(t.niveau, { n: niveauCouveeStructure(k.c.niveau) })}</span>
      </span>
      <span class="texte">
        <span class="h3">{remplir(textes.jeu.couvee.titre, { n: numeroCouvee(k.c.ruche, vue) })}</span>
        <span class="statut">{t.statuts_couvee[k.etat]}</span>
        {#if k.nid}<span class="origine">{t.genres_couvee.nid}</span>{/if}
        {#if k.c.hordes.length > 0}<span class="hordes menace">{texteHorde(k)}</span>{/if}
        {#if k.etat !== 'detruite'}
          <span class="jauge">
            <span>{t.couveuse}</span><b>{Math.round(k.part * 100)} %</b>
            <i><em style:width="{k.part * 100}%"></em></i>
          </span>
          {#if grande}
            <span class="jauge">
              <span>{t.fonctionnement}</span><b>{Math.round(k.fonctionnement)} %</b>
              <i><em style:width="{k.fonctionnement}%"></em></i>
            </span>
            <span class="jauge">
              <span>{t.degats}</span><b>{Math.round(k.degats)} %</b>
              <i><em style:width="{k.degats}%"></em></i>
            </span>
          {/if}
        {/if}
      </span>
    </button>
  {/snippet}

  <!-- D1432 : une ligne par lieu : son nom, son état, ce qui presse, sa mesure, sa distance. -->
  {#snippet rangee(vers: string, ton: string, nom: string, statut: string, alerte: string, mesure: string, d: number, eteint: boolean, tonAlerte = '#ffb547')}
    <Lien {vers} classe={`rangee${eteint ? ' eteint' : ''}`}>
      <i class="marque" style:background={ton}></i>
      <b>{nom}</b>
      <span class="etat" style:color={ton}>{statut}</span>
      <span class="alerte-ligne" style:color={tonAlerte}>{alerte}</span>
      <span class="mesure">{mesure}</span>
      <span class="dist-ligne">{kmTexte(d)}</span>
    </Lien>
  {/snippet}

  {#if !pret}
    <section class="bloc">
      {#if sorte === 'couvees' && !jeu.tempsReglable}
        <p class="vide">{t.couvees_essai}</p>
      {:else if lecture === 'erreur'}
        <p class="vide" role="alert">{t.erreur}</p>
        <button class="btn relire" onclick={relire}>{textes.jeu.reessayer}</button>
      {:else}
        <p class="vide" role="status">{t.charge}</p>
      {/if}
    </section>
  {:else}
  <section class="bloc">
    <header>
      <h2>{t.proches}</h2>
      <span class="aide">{remplir(t.proches_aide, { n: PROCHES })}</span>
    </header>
    <div class="grille proches">
      {#if sorte === 'couvees'}
        {#each couvees.slice(0, PROCHES) as k (k.c.ruche)}{@render carteCouvee(k, true)}{/each}
      {:else if sorte === 'superviseurs'}
        {#each sups.slice(0, PROCHES) as s (s.i)}{@render carteSup(s, true)}{/each}
      {:else}
        {#each forts.slice(0, PROCHES) as f (f.rang)}{@render carteBastion(f, true)}{/each}
      {/if}
    </div>
  </section>

  <!-- D1432 : les Superviseurs hors service passent avant les cartes : la liste monte en tête. -->
  <section class="bloc" class:en-tete={sorte === 'superviseurs' && nombreFiltre('hs') > 0}>
    <header>
      <h2>{t.tous}</h2>
      <div class="filtres" role="group" aria-label={t.tous}>
        {#each filtres as [cle, nom] (cle)}
          <button aria-pressed={filtre === cle} class:actif={filtre === cle} onclick={() => (filtre = cle)}>
            {nom} <small>{nombreFiltre(cle)}</small>
          </button>
        {/each}
      </div>
    </header>
    <div class="liste">
      {#if sorte === 'couvees'}
        {#each couveesFiltrees as k (k.c.ruche)}
          {@render rangee(
            cheminCouvee(k.c.ruche),
            COULEUR_COUVEE[k.etat],
            remplir(textes.jeu.couvee.titre, { n: numeroCouvee(k.c.ruche, vue) }),
            t.statuts_couvee[k.etat],
            texteHorde(k),
            remplir(t.niveau, { n: niveauCouveeStructure(k.c.niveau) }),
            k.km,
            k.etat === 'detruite',
          )}
        {:else}<p class="vide">{t.vide}</p>{/each}
      {:else if sorte === 'superviseurs'}
        {#each supsFiltres as s (s.i)}
          {@render rangee(
            cheminSuperviseur(s.i),
            COULEUR_SUP[s.etat],
            nomSup(s.i),
            texteSup[s.etat],
            s.prise ? t.prise : s.infeste ? t.hs : s.couvre ? t.couvre_base : '',
            `${t.etat} ${Math.round(s.pct)} %`,
            s.km,
            false,
            COULEUR_SUP[s.etat],
          )}
        {:else}<p class="vide">{t.vide}</p>{/each}
      {:else}
        {#each fortsFiltres as f (f.rang)}
          {@render rangee(
            cheminBastion(f.rang),
            COULEURS_FRONT[f.statut],
            f.fiche.nom,
            texteStatut(f.statut),
            f.hordes > 0 ? remplir(f.hordes > 1 ? t.hordes_n : t.hordes_1, { n: f.hordes }) : '',
            f.tombe ? '' : `${t.ravitaillement} ${Math.round(f.ravit)} %`,
            f.km,
            f.tombe,
          )}
        {:else}<p class="vide">{t.vide}</p>{/each}
      {/if}
    </div>
  </section>
  {/if}
</div>

<style>
  .page-reseau {
    container-type: inline-size;
    display: flex;
    flex-direction: column;
    gap: 14px;
    padding: 22px 18px 28px;
  }
  .page-reseau.etroit {
    padding: 8px 10px 16px;
  }
  /* L'illustration de tête reste devant la liste montée (ordre 0). */
  .bloc:not(.en-tete) {
    order: 1;
  }

  /* --- En-tête illustré --- */
  .hero {
    position: relative;
    min-height: 220px;
    overflow: hidden;
    border: 1px solid rgba(120, 190, 255, 0.18);
  }
  .fond {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: center 40%;
  }
  .voile {
    position: absolute;
    inset: 0;
    background: linear-gradient(90deg, rgba(3, 8, 18, 0.94) 0%, rgba(3, 8, 18, 0.72) 45%, rgba(3, 8, 18, 0.1) 100%);
  }
  .contenu {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 10px;
    max-width: 620px;
    padding: 18px 22px 20px;
  }
  h1 {
    margin: 0;
    font-size: 48px;
    line-height: 1;
    letter-spacing: 4px;
    text-transform: uppercase;
  }
  .role {
    margin: 0;
    font-size: 14px;
    line-height: 1.45;
    color: #c9dbef;
  }
  .compteurs {
    display: flex;
    flex-wrap: wrap;
    gap: 16px;
    margin: 0;
    padding: 0;
    list-style: none;
    font-size: 13px;
    color: #9fb6cf;
  }
  .compteurs b {
    font: 700 20px var(--mono, monospace);
  }

  /* --- Blocs --- */
  .bloc {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px;
    background: rgba(4, 10, 22, 0.78);
    border: 1px solid rgba(120, 190, 255, 0.14);
  }
  .bloc header {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 6px 14px;
  }
  h2 {
    margin: 0;
    font: 700 13px var(--titre);
    letter-spacing: 3px;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  .aide {
    font-size: 12.5px;
    color: #7f97b3;
  }
  .filtres {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-left: auto;
  }
  .filtres button {
    padding: 4px 10px;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: rgba(4, 10, 22, 0.7);
    color: #9fb6cf;
    font: 600 12px var(--corps);
    cursor: pointer;
  }
  .filtres button.actif {
    border-color: #43d1ff;
    color: #e8f3ff;
  }
  .filtres small {
    margin-left: 4px;
    font-family: var(--mono, monospace);
    color: #6f88ad;
  }
  .grille {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(190px, 1fr));
    gap: 10px;
  }
  .grille.proches {
    grid-template-columns: repeat(4, minmax(0, 1fr));
  }
  .vide {
    margin: 0;
    font-size: 13px;
    color: #7f97b3;
  }

  /* --- Cartes --- */
  .carte {
    display: flex;
    flex-direction: column;
    padding: 0;
    border: 1px solid rgba(120, 190, 255, 0.18);
    border-top: 3px solid var(--ton);
    background: rgba(6, 14, 28, 0.9);
    color: #e8f3ff;
    text-align: left;
  }
  .carte.bouton {
    align-items: stretch;
    font: inherit;
    letter-spacing: normal;
    text-transform: none;
    cursor: pointer;
  }
  .carte.bouton:hover {
    border-color: #43d1ff;
    border-top-color: var(--ton);
  }
  .photo {
    position: relative;
    display: block;
    width: 100%;
    height: 96px;
    overflow: hidden;
  }
  .grande .photo {
    height: 132px;
  }
  .photo img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
  .hs .photo img,
  .tombe .photo img {
    filter: grayscale(0.85) brightness(0.6);
  }
  .dort .photo img {
    filter: grayscale(0.7) brightness(0.75);
  }
  .dist,
  .genre,
  .badge {
    position: absolute;
    padding: 2px 7px;
    background: rgba(2, 6, 14, 0.85);
    font: 700 11px var(--mono, monospace);
  }
  .dist {
    right: 6px;
    bottom: 6px;
    color: #e8f3ff;
  }
  .genre {
    left: 6px;
    top: 6px;
    font-family: var(--titre);
    letter-spacing: 1.2px;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  .badge {
    left: 6px;
    top: 6px;
    font-family: var(--titre);
    letter-spacing: 1.2px;
    text-transform: uppercase;
    color: #5fe0a0;
  }
  .texte {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 5px;
    padding: 8px 10px 10px;
  }
  h3,
  .h3 {
    margin: 0;
    font: 700 14px var(--titre);
    letter-spacing: 1px;
  }
  .grande h3,
  .grande .h3 {
    font-size: 16px;
  }
  .coord {
    margin: 0;
    font: 12px var(--mono, monospace);
    color: #7f97b3;
  }
  .statut {
    font: 700 11px var(--titre);
    letter-spacing: 1.2px;
    text-transform: uppercase;
    color: var(--ton);
  }
  .alerte {
    margin: 0;
    font-size: 12.5px;
    color: #ff8a6c;
  }
  .jauge {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 3px 8px;
    font-size: 12px;
    color: #9fb6cf;
  }
  .jauge b {
    font: 700 12px var(--mono, monospace);
    color: #e8f3ff;
  }
  .jauge i {
    grid-column: 1 / 3;
    height: 4px;
    background: rgba(120, 190, 255, 0.12);
  }
  .jauge em {
    display: block;
    height: 100%;
    background: var(--ton);
  }
  .region {
    margin: 2px 0 0;
    font-size: 12.5px;
    color: #c9dbef;
  }
  .region span {
    display: block;
    font: 600 10.5px var(--titre);
    letter-spacing: 1.2px;
    text-transform: uppercase;
    color: #7f97b3;
  }
  .lien {
    align-self: flex-start;
    padding: 0;
    border: 0;
    background: none;
    color: #43d1ff;
    font: 600 12.5px var(--corps);
    cursor: pointer;
  }
  .relire {
    align-self: flex-start;
  }
  .origine {
    font-size: 12px;
    color: #9fb6cf;
  }

  /* --- La liste compacte (D1432) --- */
  .liste {
    display: grid;
    border-top: 1px solid rgba(120, 190, 255, 0.12);
  }
  .liste > .vide {
    padding: 10px 0;
  }
  .liste :global(.rangee) {
    display: grid;
    grid-template-columns: 4px minmax(120px, 1fr) minmax(110px, 0.9fr) minmax(0, 1.7fr) minmax(120px, 0.9fr) 66px;
    align-items: center;
    gap: 2px 14px;
    min-height: 44px;
    padding: 6px 10px 6px 0;
    border-bottom: 1px solid rgba(120, 190, 255, 0.1);
    color: #c9dbef;
    font-size: 13px;
  }
  .liste :global(.rangee:hover) {
    background: rgba(67, 209, 255, 0.07);
  }
  .liste :global(.rangee.eteint) {
    opacity: 0.7;
  }
  .marque {
    align-self: stretch;
  }
  .liste b {
    font: 700 15px var(--titre);
    letter-spacing: 0.5px;
    color: #e8f3ff;
  }
  .etat {
    font: 700 12px var(--titre);
    letter-spacing: 1px;
    text-transform: uppercase;
  }
  .mesure {
    font: 12px var(--mono, monospace);
    text-align: right;
  }
  .dist-ligne {
    font: 12px var(--mono, monospace);
    text-align: right;
    color: #9fb6cf;
  }
  @container (max-width: 700px) {
    .liste :global(.rangee) {
      grid-template-columns: 4px minmax(0, 1fr) auto;
      grid-template-areas:
        'm nom dist'
        'm etat mesure'
        'm alerte alerte';
      padding: 8px 6px 8px 0;
    }
    .marque {
      grid-area: m;
    }
    .liste b {
      grid-area: nom;
    }
    .etat {
      grid-area: etat;
    }
    .mesure {
      grid-area: mesure;
    }
    .dist-ligne {
      grid-area: dist;
    }
    .alerte-ligne {
      grid-area: alerte;
    }
    .alerte-ligne:empty {
      display: none;
    }
  }

  /* --- Téléphone (M10, M14) --- */
  .etroit .hero {
    min-height: 0;
  }
  .etroit h1 {
    font-size: clamp(28px, 9.4vw, 40px);
    letter-spacing: 2px;
  }
  .etroit .contenu {
    padding: 14px;
  }
  .etroit .filtres {
    margin-left: 0;
  }
  .etroit .filtres button {
    min-height: 44px;
    padding: 4px 12px;
  }
  .etroit .grille.proches {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
  .etroit .grande .photo {
    height: 92px;
  }
  .etroit .region :global(a),
  .etroit h3 :global(a) {
    display: inline-flex;
    align-items: center;
    min-height: 44px;
  }
  .etroit .lien {
    min-height: 44px;
    font-size: 13px;
  }
  .etroit .genre,
  .etroit .badge,
  .etroit .statut,
  .etroit .region span {
    font-size: 12px;
    letter-spacing: 0.4px;
  }

  /* D899 : des hordes de l'Essaim marchent sur ce bastion. */
  .hordes {
    font: 600 12px var(--mono);
    color: #9be05f;
  }
  .hordes.menace {
    color: #ffb547;
  }
  @media (max-width: 900px) {
    .filtres small {
      font-size: 12px;
    }
  }
</style>
