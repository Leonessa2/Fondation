<script lang="ts">
  // La page d'un bâtiment sur PC, en jeu libre, comme la maquette v4 (D577) : la bannière du bâtiment
  // fondue derrière le titre, son rôle en une phrase, ses deux chiffres en haut à droite, les onglets
  // dessous ; puis l'état en une ligne, et le contenu de l'onglet. Plus d'onglet Aperçu (D568) : la
  // page s'ouvre sur l'onglet de travail, et l'action conseillée tient dans un bandeau, sur tous les onglets.
  // Pendant la prise en main (`debut`, D869) : même en-tête, mais ni chiffres ni onglets ; le bouton de remise
  // en route (Allumer, Activer…) se place sous le nom, et le contenu est celui que l'IA a déjà rallumé.
  import { jeu } from '../../lib/base.svelte';
  import { chiffresTete } from '../../lib/chiffres';
  import { couleurEtat, nomFamille, type Portrait, TEINTES, texteFrein, A_LIGNES, nombreLignes } from '../../lib/batiments';
  import { rangeesLignes } from '../../lib/lignes';
  import { CHEMIN_RESUME, cheminBatiment } from '../../lib/ecrans';
  import { aller } from '../../lib/etat.svelte';
  import { nbPostesFonderie } from '../../lib/faconneuse';
  import { duree, mw, nombre, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { BATIMENTS, SIGNES } from '../../lib/icones';
  import { BANNIERES } from '../../lib/images';
  import { basculer, ui } from '../../lib/interface.svelte';
  import Lien from '../../lib/Lien.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import { batimentVise, pret, statutDebut, TUTO } from '../../lib/visio.svelte';
  import ActionDebut from './ActionDebut.svelte';
  import Centrale from './Centrale.svelte';
  import Debut from './Debut.svelte';
  import EtatBatiment from './EtatBatiment.svelte';
  import NiveauBatiment from './NiveauBatiment.svelte';
  import PageBatiment from './PageBatiment.svelte';
  import Travaux from './Travaux.svelte';

  let { vue, portrait, debut = false }: { vue: VueBase; portrait: Portrait; debut?: boolean } = $props();

  const t = textes.jeu.page_batiment;
  const v = t.verdicts;
  const statuts = textes.jeu.reglage.statuts as Record<string, string>;

  const id = $derived(portrait.id);
  const etape = $derived(vue.etat.tutoriel);
  // Prise en main : l'état que l'IA donne au bâtiment (éteint, en marche…), à la place de son état chiffré.
  const eteint = $derived(debut ? statutDebut(etape, id) : null);
  // Le seul « Retaper » de la prise en main : celui du bâtiment choisi par le joueur (TUTO.RETAPER, D1365).
  const retaperDebut = $derived(debut && etape === TUTO.RETAPER && id === batimentVise(etape));
  // D1191 (Preda, 18/12 : « il manque les sous-pages à la Centrale lors du tuto ») : dès que l'IA fait découvrir la
  // Salle des machines, la Centrale a ses sous-pages du jeu libre (Machines, Pompes, Chaudières, Turbines, Puissance).
  const sousPages = $derived(!debut || (id === 'centrale' && etape >= TUTO.REGLER_CHARGE));
  const machine = $derived(vue.bilan.machines[id]);
  const stockage = $derived(vue.batiments.find((b) => b.id === id)?.stockage ?? null);
  const frein = $derived(machine?.frein && machine.frein !== 'sans_recette' ? machine.frein : null);
  // V5 (16) : un frein « discret » n'est pas un problème (pas de robot, pas de recette, commande terminée).
  const discret = $derived(frein === 'sans_robot' || frein === 'commande_finie');
  const sante = $derived(
    portrait.statut === 'danger' ? TEINTES.danger.point : portrait.statut === 'attention' ? TEINTES.attention.point : '#5fe0a0',
  );
  const statut = $derived(
    machine && machine.debit_h <= 0 && portrait.statut === 'ok' ? t.arret : statuts[portrait.statut],
  );
  const fiche = $derived(portrait.fiche);
  const peutRetaper = $derived(!!fiche.amelioration && fiche.refus === undefined && fiche.recharge_restante_s <= 0);
  // `ordre` : la réplique de l'Ordre des Bénédictrices, qui appelle chaque machine par son vrai nom (D873,
  // docs/LANGUE-PREDACIENNE.md §2).
  const roles: Record<string, { role?: string; ordre?: string }> = textes.jeu.batiments;
  const chiffres = $derived(chiffresTete(vue, jeu.catalogue!, portrait));

  // --- La Centrale : ce que la base consomme sur ce qu'elle produit -----------------------------
  const net = $derived(vue.bilan.centrale.net_mw + vue.bilan.reseau_mw);
  const demande = $derived(vue.bilan.demande_mw);
  const marge = $derived(net - demande);
  const centrale = $derived(vue.etat.centrale);
  const placesLibres = $derived(centrale.outils.filter((x) => x === null).length);
  const pctStock = $derived(
    stockage && stockage.capacite_kg > 0 ? (stockage.poids_kg / stockage.capacite_kg) * 100 : 0,
  );

  // --- La prochaine action conseillée (une seule) --------------------------------------------
  type Conseil = { onglet: string; titre: string; texte: string; bouton: string; agir: () => void };
  const conseil = $derived.by((): Conseil | null => {
    const c = t.conseils;
    // Infesté par l'Essaim (D694, D1127) : l'équipe de maintenance du Chantier le désinfecte.
    if (fiche.corrompu) {
      return {
        onglet: 'reprendre',
        titre: c.corrompu_titre,
        texte: c.corrompu_texte,
        bouton: c.corrompu_bouton,
        agir: () => aller(cheminBatiment('chantier')),
      };
    }
    if (id === 'centrale' && net > 0 && marge < net * 0.1) {
      const manque = marge < 0;
      return {
        onglet: 'puissance',
        titre: manque ? c.manque_titre : c.marge_titre,
        texte: manque ? c.manque_texte : remplir(c.marge_texte, { mw: mw(marge) }),
        bouton: c.puissance_bouton,
        agir: () => ouvrir('puissance'),
      };
    }
    if (frein !== null && !discret) {
      const o = id === 'centrale' ? 'machines' : id === 'entrepot' ? 'contenu' : 'fonction';
      return {
        onglet: o,
        titre: c.frein_titre,
        texte: c.frein_texte,
        bouton: c.frein_bouton,
        agir: () => ouvrir(o),
      };
    }
    if (peutRetaper) {
      return {
        onglet: 'niveau',
        titre: remplir(c.retaper_titre, { n: fiche.niveau + 1 }),
        texte: c.retaper_texte,
        bouton: c.retaper_bouton,
        agir: () => basculer({ genre: 'travaux', batiment: id, sens: 1 }),
      };
    }
    return null;
  });

  // --- Les onglets : le nom seul (D566) ; point cyan = action conseillée, orange = problème ----
  type Onglet = { id: string; nom: string; probleme?: boolean };
  const onglets = $derived.by((): Onglet[] => {
    const o = t.onglets;
    const liste: Onglet[] = [];
    if (id === 'centrale') {
      liste.push(
        // D908 : Machines (le résumé des lignes), puis une sous-page par étage ; le combustible va dans
        // Chaudières, les outils deviennent la ligne Modules de chaque sous-page.
        { id: 'machines', nom: o.machines },
        { id: 'pompe', nom: o.pompes },
        {
          id: 'chaudiere',
          nom: o.chaudieres,
          probleme: vue.bilan.autonomie_h !== undefined && vue.bilan.autonomie_h < 1,
        },
        { id: 'turbine', nom: o.turbines },
        {
          id: 'puissance',
          nom: o.puissance,
          probleme: marge < 0,
        },
      );
    } else if (id === 'entrepot') {
      liste.push({ id: 'contenu', nom: o.contenu, probleme: portrait.statut !== 'ok' });
    } else {
      liste.push({ id: 'fonction', nom: o.fonction, probleme: frein !== null && !discret });
      // D917 (Preda : « l'Excavation et les autres bâtiments s'organisent comme la Centrale : une sous-page
      // Fonctionnement qui résume tout, et des sous-pages pour leurs lignes »).
      // D1148 : la Fonderie de la maquette : un onglet par poste de coulée, puis les moules ; son minerai et ses coulées
      // sont à l'Entrepôt (Stockage seulement s'il reste quelque chose de chargé d'avant).
      if (id === 'fonderie') {
        for (let i = 0; i < nbPostesFonderie(vue); i++) liste.push({ id: `poste_${i}`, nom: remplir(o.poste, { n: i + 1 }) });
        liste.push({ id: 'moules', nom: o.moules });
        if (stockage && stockage.poids_kg > 0) liste.push({ id: 'stockage', nom: o.stockage, probleme: pctStock >= 90 });
        liste.push({ id: 'niveau', nom: o.niveau });
        return liste;
      }
      if (A_LIGNES.includes(id)) {
        const etats = rangeesLignes(jeu.catalogue!, vue, id);
        for (let i = 0; i < nombreLignes(jeu.catalogue!, vue, id); i++)
          liste.push({ id: `ligne_${i}`, nom: remplir(o.ligne, { n: i + 1 }), probleme: etats[i]?.ton === 'orange' });
      }
      if (stockage) liste.push({ id: 'stockage', nom: o.stockage, probleme: pctStock >= 90 });
      // D1433 : la Cuisine a son livre de recettes ; ses denrées et ses rations sont à l'Entrepôt.
      if (id === 'cuisine') liste.push({ id: 'livre', nom: textes.jeu.cuisine.livre }, { id: 'denrees', nom: o.stockage });
    }
    // Pendant la prise en main, pas de travaux : pas de sous-page Niveau.
    if (!debut) liste.push({ id: 'niveau', nom: o.niveau });
    return liste;
  });

  // L'onglet ouvert, gardé par bâtiment le temps de la session.
  const ouverts = $state<Record<string, string>>({});
  const onglet = $derived(onglets.some((o) => o.id === ouverts[id]) ? ouverts[id] : onglets[0].id);
  function ouvrir(o: string) {
    ouverts[id] = o;
  }
  // D913 : l'inventaire ne propose que ce qui va dans l'onglet ouvert.
  $effect(() => {
    ui.onglet = onglet;
    return () => {
      ui.onglet = null;
    };
  });

  // --- Le verdict en une phrase de chaque onglet (règle v3) ------------------------------------
  const verdict = $derived.by((): { titre: string; texte: string } => {
    switch (onglet) {
      case 'machines': {
        const n = centrale.lignes.length;
        return {
          titre: remplir(n === 1 ? v.machines_une : v.machines, { n, mw: mw(net) }),
          texte: v.machines_texte,
        };
      }
      case 'combustible':
        return vue.bilan.autonomie_h === undefined
          ? { titre: v.combustible_aucun, texte: v.combustible_aucun_texte }
          : {
              titre: remplir(v.combustible, { duree: duree(vue.bilan.autonomie_h * 3600) }),
              texte: v.combustible_texte,
            };
      case 'puissance':
        return {
          titre:
            centrale.mode === 'auto' ? v.puissance_auto : remplir(v.puissance, { n: centrale.charge_pct }),
          texte: remplir(marge < 0 ? v.puissance_manque : v.puissance_marge, { mw: mw(Math.abs(marge)) }),
        };
      case 'outils':
        return {
          titre:
            placesLibres === 0
              ? v.outils_plein
              : remplir(placesLibres === 1 ? v.outils_un : v.outils, { n: placesLibres }),
          texte: v.outils_texte,
        };
      case 'niveau':
        return {
          titre: remplir(v.niveau, { n: portrait.niveau }),
          texte: fiche.amelioration ? remplir(v.niveau_suivant, { n: fiche.niveau + 1 }) : v.niveau_max,
        };
      case 'fonction':
        return { titre: frein !== null ? texteFrein(vue, jeu.catalogue!, id, frein) : portrait.texte, texte: '' };
      case 'stockage':
        return {
          titre: remplir(v.stockage, { n: nombre(pctStock) }),
          texte: pctStock >= 90 ? v.stockage_plein : '',
        };
      case 'contenu':
        return { titre: portrait.texte, texte: portrait.pied };
      default:
        // D1416 : le titre dit déjà ce qui bloque ; « ouvre son fonctionnement » n'aidait pas.
        return { titre: portrait.texte, texte: frein !== null ? '' : (conseil?.texte ?? '') };
    }
  });

  // La couleur de la ligne d'état (v4) : vert en service, orange à surveiller, rouge en danger, gris sinon.
  const ton = $derived.by((): 'vert' | 'orange' | 'rouge' | 'neutre' => {
    switch (onglet) {
      case 'niveau':
      case 'outils':
        return 'neutre';
      case 'stockage':
        return pctStock >= 90 ? 'orange' : 'neutre';
      case 'combustible':
        return vue.bilan.autonomie_h === undefined ? 'neutre' : vue.bilan.autonomie_h < 1 ? 'orange' : 'vert';
      case 'puissance':
        return marge < 0 ? 'rouge' : marge < net * 0.1 ? 'orange' : 'vert';
      default:
        if (portrait.statut === 'danger') return 'rouge';
        if (portrait.statut === 'attention' || (frein !== null && !discret)) return 'orange';
        return machine && machine.debit_h <= 0 ? 'neutre' : 'vert';
    }
  });

  // D997 (Preda : « enlève les "Prochaine action conseillée", ça déconcentre ») : plus de bandeau de conseil ; reste
  // l'alerte d'un bâtiment pris par l'Essaim, seul endroit d'où on le reprend.
  const bandeau = $derived(conseil?.onglet === 'reprendre' ? conseil : null);

  // Le lien discret sous l'action : retaper, quand l'action conseillée est autre chose.
</script>

<div class="batiment">
  {#if BANNIERES[id]}
    <div class="banniere" aria-hidden="true"><img src={BANNIERES[id]} alt="" /></div>
  {/if}
  <header class="tete">
    <div class="haut">
    <div class="identite">
      {#if !debut}
        <Lien vers={CHEMIN_RESUME} classe="retour">
          <Icone trace={SIGNES.gauche} taille={13} />
          {jeu.nom}
          <span style:color={couleurEtat(vue.bilan.etat_base_pct)}>
            {remplir(t.retour, { n: nombre(vue.bilan.etat_base_pct) })}
          </span>
        </Lien>
      {/if}
      <div class="titre">
        <Icone trace={BATIMENTS[id].trace} couleur={BATIMENTS[id].couleur} taille={34} />
        <h2>{portrait.nom}</h2>
      </div>
      {#if roles[id]?.role}<p class="role">{roles[id].role}</p>{/if}
      <!-- D881 : la citation de l'Ordre des Bénédictrices (D873) n'est plus affichée sous le rôle (Preda, 10/12) ;
           les textes restent dans fr.json (batiments.*.ordre). -->
      <p class="sous">
        {remplir(t.sous_titre, { n: portrait.niveau, famille: nomFamille(portrait.famille) })}
        {#if eteint}
          <span class="sante" style:color={eteint.ok ? '#5fe0a0' : TEINTES.attention.texte}>
            <span class="point" style:background={eteint.ok ? '#5fe0a0' : TEINTES.attention.point}></span>{eteint.texte}
          </span>
        {:else}
          <span class="sante"><span class="point" style:background={sante}></span>{debut ? statut : remplir(t.etat_court, { statut, n: nombre(portrait.etat) })}</span>
          {#if !debut}
            <!-- D1414 : la barre d'état du bâtiment. -->
            <span class="barre-etat" aria-hidden="true"><span style:width="{Math.min(100, portrait.etat)}%" style:background={couleurEtat(portrait.etat)}></span></span>
          {/if}
        {/if}
      </p>
      {#if debut}
        <!-- Le bouton de remise en route, toujours sous le nom (il clignote quand l'IA le désigne). -->
        <div class="action-debut">
          {#if retaperDebut}
            <Travaux fiche={portrait.fiche} vise={pret() && batimentVise(etape) === id} />
          {:else}
            <ActionDebut {vue} batiment={id} />
          {/if}
        </div>
      {/if}
    </div>
    {#if !debut && chiffres.length > 0}
      <div class="chiffres">
        {#each chiffres as c (c.libelle)}
          <div class="chiffre">
            <span class="lib">{c.libelle}</span>
            <span class="val {c.ton ?? ''}">{c.valeur}{#if c.unite}<small> {c.unite}</small>{/if}</span>
            {#if c.sous}<span class="pied {c.ton ?? ''}">{c.sous}</span>{/if}
          </div>
        {/each}
      </div>
    {/if}
    </div>
    {#if sousPages}
    <div class="onglets" role="tablist" aria-label={t.onglets_aide}>
      {#each onglets as o (o.id)}
        <button role="tab" aria-selected={onglet === o.id} class:choisi={onglet === o.id} onclick={() => ouvrir(o.id)}>
          {o.nom}
          {#if o.probleme}
            <span class="point orange" title={t.point_probleme} aria-label={t.point_probleme}></span>
          {/if}
        </button>
      {/each}
    </div>
    {/if}
  </header>

  {#if !sousPages}
    <section class="partie"><Debut {vue} batiment={id} /></section>
  {:else}
  {#if bandeau}
    <!-- D997 : seulement l'alerte d'un bâtiment pris par l'Essaim (le reprendre). -->
    <div class="conseil alerte" class:sobre={!bandeau}>
      {#if bandeau}
        <div class="mots">
          <span class="sur">{t.alerte_titre}</span>
          <span class="titre">{bandeau.titre}</span>
          {#if bandeau.texte !== verdict.texte}<span class="texte">{bandeau.texte}</span>{/if}
        </div>
        <button class="cta" onclick={bandeau.agir}>{bandeau.bouton}</button>
      {/if}
    </div>
  {/if}
  <!-- Les avertissements de l'état (frein, état de la base trop bas), sans les jauges. -->
  {#if onglet !== 'niveau' || id !== 'centrale'}<div class="avertis"><EtatBatiment {vue} {portrait} avertissements /></div>{/if}

    <section class="partie">
      <!-- L'état en une ligne (v4) ; la Salle des machines dit déjà tout de ses lignes. -->
      <!-- D916, D917 (Preda : « pas besoin de renseigner combien consomme un bâtiment dans sa page ») : pas de ligne
           « Niveau 0 · consomme … MW » ; seulement s'il y a un souci. -->
      {#if !(id === 'centrale' && ['machines', 'pompe', 'chaudiere', 'turbine'].includes(onglet)) && !(portrait.banal && ton === 'vert' && verdict.titre === portrait.texte)}
        <div class="etat-ligne {ton}" role="status">
          <span class="pt"></span>
          <b>{verdict.titre}</b>
          {#if verdict.texte}<span>{verdict.texte}</span>{/if}
        </div>
      {/if}
      {#if onglet === 'niveau'}
        <NiveauBatiment {vue} {portrait} />
      {:else if id === 'centrale'}
        <Centrale {vue} {onglet} {ouvrir} />
      {:else}
        <PageBatiment {vue} {portrait} {onglet} {ouvrir} toutes={debut} />
      {/if}
    </section>
  {/if}
</div>

<style>
  /* Blocs simples (D565) : à côté du visiophone, chaque bloc se rétrécit ; plus bas, il prend toute la largeur. */
  .batiment > :global(* + *) {
    margin-top: 16px;
  }

  /* --- La bannière du bâtiment, fondue derrière le titre (v4) ------------------------------ */
  .batiment {
    position: relative;
    isolation: isolate;
  }
  .banniere {
    position: absolute;
    z-index: -1;
    top: -40px;
    left: -32px;
    right: -24px; /* jusqu'au bord de la page (marge droite du contenu), pas au-delà : pas de défilement de côté */
    height: 420px;
    overflow: hidden;
    pointer-events: none;
    -webkit-mask-image: linear-gradient(180deg, transparent 0, #000 12%, #000 52%, transparent 100%);
    mask-image: linear-gradient(180deg, transparent 0, #000 12%, #000 52%, transparent 100%);
  }
  .banniere img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: center 40%;
    filter: saturate(0.95) brightness(0.9);
  }
  .banniere::after {
    content: '';
    position: absolute;
    inset: 0;
    background: linear-gradient(90deg, rgba(2, 6, 14, 0.94) 0%, rgba(2, 6, 14, 0.62) 32%, rgba(2, 6, 14, 0.18) 62%, rgba(2, 6, 14, 0.5) 100%);
  }

  /* --- En-tête : nom, rôle et état à gauche, chiffres à droite, onglets dessous (v4) -------- */
  .tete {
    display: flex;
    flex-direction: column;
    gap: 20px;
    padding-top: 14px;
  }
  .haut {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 16px 32px;
  }
  .identite {
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-width: 0;
    line-height: 1.1;
  }
  .identite :global(.retour) {
    display: flex;
    align-items: center;
    gap: 4px;
    height: 22px;
    margin-bottom: 2px;
    font: 700 12px var(--titre);
    letter-spacing: 0.14em;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  .identite :global(.retour span) {
    font: 500 12px var(--corps);
    letter-spacing: 0;
    text-transform: none;
  }
  .identite :global(.retour:hover) {
    color: #e8f3ff;
  }
  h2 {
    font: 700 48px/1 var(--titre);
    letter-spacing: 0.08em;
    color: #e8f3ff;
    text-transform: uppercase;
    text-shadow: 0 2px 18px rgba(2, 6, 14, 0.8);
  }
  .titre {
    display: flex;
    align-items: center;
    gap: 14px;
  }
  .role {
    max-width: 820px;
    font-size: 17px;
    line-height: 1.4;
    color: #dbe8f6;
    text-shadow: 0 1px 10px rgba(2, 6, 14, 0.9);
  }
  .sous {
    font-size: 14px;
    color: #c9dbef;
  }
  /* Prise en main : le bouton de remise en route, sous le nom. */
  .action-debut {
    margin-top: 8px;
  }
  .action-debut:empty {
    display: none;
  }
  .action-debut :global(.btn) {
    min-width: 186px;
    min-height: 44px;
  }
  /* D877 : sous le nom, « Retaper » a la taille des autres boutons de remise en route, pas toute la largeur. */
  .action-debut :global(.travaux) {
    display: inline-flex;
    margin-left: 0;
  }
  /* Les deux chiffres du bâtiment, sur un fond sombre. */
  .chiffres {
    display: flex;
    gap: 24px;
    padding: 12px 22px 12px 0;
    background: rgba(2, 6, 14, 0.72);
    border: 1px solid rgba(120, 190, 255, 0.16);
    backdrop-filter: blur(10px);
  }
  .chiffre {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding-left: 24px;
    border-left: 1px solid rgba(120, 190, 255, 0.2);
  }
  .chiffre:first-child {
    border-left: 0;
  }
  .lib {
    font: 600 12px/1.2 var(--titre);
    letter-spacing: 0.12em;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  .val {
    font: 30px/1 var(--mono);
    color: #e8f3ff;
    white-space: nowrap;
  }
  .val small {
    font-size: 14px;
    color: #8fb0d3;
  }
  .chiffre .pied {
    font-size: 13px;
    color: #c9dbef;
  }
  .vert {
    color: #5fe0a0;
  }
  .val.orange,
  .pied.orange {
    color: #ffb547;
  }
  .val.rouge,
  .pied.rouge {
    color: #ff6b6b;
  }
  .val.vert {
    color: #e8f3ff;
  }
  /* Les onglets, sous l'en-tête, sur toute la largeur. */
  .onglets {
    display: flex;
    gap: 4px;
    border-bottom: 1px solid rgba(120, 190, 255, 0.2);
    background: rgba(2, 6, 14, 0.66);
    overflow-x: auto;
    scrollbar-width: none;
  }
  .onglets button {
    flex: none;
    height: 46px;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 18px;
    margin-bottom: -1px;
    border: 0;
    border-bottom: 2px solid transparent;
    background: none;
    color: #8fb0d3;
    font: 500 16px var(--corps);
    white-space: nowrap;
    cursor: pointer;
  }
  .onglets button:hover {
    color: #e8f3ff;
  }
  .onglets button.choisi {
    color: #e8f3ff;
    font-weight: 600;
    border-bottom-color: #e8f3ff;
  }
  .point {
    flex: none;
    display: inline-block;
    width: 7px;
    height: 7px;
    border-radius: 50%;
  }
  .point.cyan {
    background: #43d1ff;
  }
  .point.orange {
    background: #ffb547;
  }

  /* --- L'état en une ligne, en tête de chaque onglet (v4) ----------------------------------- */
  .etat-ligne {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 12px;
    min-height: 46px;
    padding: 8px 18px;
    background: rgba(4, 10, 22, 0.7);
    border: 1px solid rgba(120, 190, 255, 0.22);
    backdrop-filter: blur(10px);
    font-size: 15px;
    color: #c9dbef;
  }
  .etat-ligne .pt {
    flex: none;
    width: 9px;
    height: 9px;
    border-radius: 50%;
    background: #c9dbef;
  }
  .etat-ligne b {
    font: 600 15px var(--corps);
    color: #e8f3ff;
  }
  .etat-ligne.vert {
    background: rgba(95, 224, 160, 0.06);
    border-color: rgba(95, 224, 160, 0.3);
  }
  .etat-ligne.vert .pt {
    background: #5fe0a0;
  }
  .etat-ligne.vert b {
    color: #5fe0a0;
  }
  .etat-ligne.orange {
    background: rgba(255, 181, 71, 0.08);
    border-color: rgba(255, 181, 71, 0.45);
  }
  .etat-ligne.orange .pt {
    background: #ffb547;
  }
  .etat-ligne.orange b {
    color: #ffb547;
  }
  .etat-ligne.rouge {
    background: rgba(255, 107, 107, 0.08);
    border-color: rgba(255, 107, 107, 0.5);
  }
  .etat-ligne.rouge .pt {
    background: #ff6b6b;
  }
  .etat-ligne.rouge b {
    color: #ff6b6b;
  }

  /* --- L'état, sous le nom ----------------------------------------------------------------- */
  .barre-etat {
    display: inline-block;
    width: 110px;
    height: 5px;
    margin-left: 8px;
    vertical-align: middle;
    background: rgba(255, 107, 107, 0.28);
  }
  .barre-etat > span {
    display: block;
    height: 100%;
  }
  .sante {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    margin-left: 10px;
    color: #c9dbef;
  }

  /* --- D997 : l'alerte d'un bâtiment pris par l'Essaim (l'ancien bandeau de conseil de D568, en rouge) ---- */
  .conseil {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px 20px;
    max-width: 1100px;
    padding: 12px 16px;
    background: linear-gradient(90deg, rgba(255, 107, 107, 0.12), rgba(4, 10, 22, 0.85));
    border: 1px solid #ff6b6b;
  }
  .conseil.sobre {
    padding: 4px 12px;
    background: rgba(4, 10, 22, 0.6);
    border-color: rgba(120, 190, 255, 0.16);
  }
  .mots {
    flex: 1 1 320px;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .conseil .sur {
    font: 600 12px var(--titre);
    letter-spacing: 0.12em;
    color: #ff8a8a;
    text-transform: uppercase;
  }
  .conseil .titre {
    font: 600 18px/1.25 var(--corps);
    letter-spacing: 0;
    text-transform: none;
    color: #e8f3ff;
  }
  .conseil .texte {
    font-size: 14px;
    line-height: 1.45;
    color: #c9dbef;
  }
  .cta {
    flex: none;
    height: 44px;
    padding: 0 22px;
    border: 0;
    background: #43d1ff;
    color: #03101c;
    font: 700 15px var(--titre);
    letter-spacing: 0.14em;
    text-transform: uppercase;
    cursor: pointer;
  }
  .cta:hover {
    filter: brightness(1.1);
  }
  .avertis:empty {
    display: none;
  }

  /* --- Les autres onglets -------------------------------------------------------------------- */
  .partie {
    container-type: inline-size;
  }
  .partie > :global(* + *) {
    margin-top: 16px;
  }

  @media (max-width: 1180px) {
    .onglets button {
      padding: 0 9px;
      font-size: 14px;
      gap: 6px;
    }
  }
</style>
