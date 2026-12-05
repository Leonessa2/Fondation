<script lang="ts">
  // La page d'un bâtiment sur PC, en jeu libre (D560, maquette v3 « Pages bâtiment PC — la Centrale
  // et ses onglets ») : à gauche le retour à la base, le nom et le niveau ; à droite les onglets. Chaque
  // onglet commence par un verdict en une phrase. L'Aperçu montre le bâtiment, une seule jauge et une
  // seule action conseillée (la seule zone cyan) ; les fiches et réglages s'ouvrent dans le visiophone.
  import { jeu } from '../../lib/base.svelte';
  import { couleurEtat, nomFamille, type Portrait, TEINTES } from '../../lib/batiments';
  import { CHEMIN_RESUME } from '../../lib/ecrans';
  import { duree, mw, nombre, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { BATIMENTS, SIGNES } from '../../lib/icones';
  import { BANNIERES } from '../../lib/images';
  import { basculer } from '../../lib/interface.svelte';
  import Lien from '../../lib/Lien.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Centrale from './Centrale.svelte';
  import EtatBatiment from './EtatBatiment.svelte';
  import PageBatiment from './PageBatiment.svelte';
  import Travaux from './Travaux.svelte';

  let { vue, portrait }: { vue: VueBase; portrait: Portrait } = $props();

  const t = textes.jeu.page_batiment;
  const v = t.verdicts;
  const freins: Record<string, string> = textes.jeu.freins;
  const statuts = textes.jeu.reglage.statuts as Record<string, string>;

  const id = $derived(portrait.id);
  const image = $derived(BANNIERES[id]);
  const machine = $derived(vue.bilan.machines[id]);
  const stockage = $derived(vue.batiments.find((b) => b.id === id)?.stockage ?? null);
  const frein = $derived(machine?.frein && machine.frein !== 'sans_recette' ? machine.frein : null);
  const sante = $derived(
    portrait.statut === 'danger' ? TEINTES.danger.point : portrait.statut === 'attention' ? TEINTES.attention.point : '#5fe0a0',
  );
  const statut = $derived(
    machine && machine.debit_h <= 0 && portrait.statut === 'ok' ? t.arret : statuts[portrait.statut],
  );
  const fiche = $derived(portrait.fiche);
  const peutRetaper = $derived(!!fiche.amelioration && fiche.refus === undefined && fiche.recharge_restante_s <= 0);

  // --- La Centrale : ce que la base consomme sur ce qu'elle produit -----------------------------
  const net = $derived(vue.bilan.centrale.net_mw);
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
    if (frein !== null) {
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
    const liste: Onglet[] = [{ id: 'apercu', nom: o.apercu }];
    if (id === 'centrale') {
      liste.push(
        { id: 'machines', nom: o.machines },
        {
          id: 'combustible',
          nom: o.combustible,
          probleme: vue.bilan.autonomie_h !== undefined && vue.bilan.autonomie_h < 1,
        },
        {
          id: 'puissance',
          nom: o.puissance,
          probleme: marge < 0,
        },
        { id: 'outils', nom: o.outils },
      );
    } else if (id === 'entrepot') {
      liste.push({ id: 'contenu', nom: o.contenu, probleme: portrait.statut !== 'ok' });
    } else {
      liste.push({ id: 'fonction', nom: o.fonction, probleme: frein !== null });
      if (stockage) liste.push({ id: 'stockage', nom: o.stockage, probleme: pctStock >= 90 });
    }
    liste.push({ id: 'niveau', nom: o.niveau });
    return liste;
  });

  // L'onglet ouvert, gardé par bâtiment le temps de la session.
  const ouverts = $state<Record<string, string>>({});
  const onglet = $derived(onglets.some((o) => o.id === ouverts[id]) ? ouverts[id] : 'apercu');
  function ouvrir(o: string) {
    ouverts[id] = o;
  }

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
        return frein !== null
          ? { titre: freins[frein] ?? frein, texte: v.fonction_frein }
          : { titre: portrait.texte, texte: v.fonction_texte };
      case 'stockage':
        return {
          titre: remplir(v.stockage, { n: nombre(pctStock) }),
          texte: pctStock >= 90 ? v.stockage_plein : v.stockage_texte,
        };
      case 'contenu':
        return { titre: portrait.texte, texte: portrait.pied };
      default:
        return { titre: portrait.texte, texte: conseil?.texte ?? '' };
    }
  });

  // Le lien discret sous l'action : retaper, quand l'action conseillée est autre chose.
  const plusLoin = $derived(
    conseil?.onglet !== 'niveau' && peutRetaper && fiche.amelioration
      ? remplir(t.plus_loin, { n: fiche.niveau + 1, tx: nombre(fiche.amelioration.tx) })
      : null,
  );
</script>

<div class="batiment">
  <header class="tete">
    <div class="identite">
      <Lien vers={CHEMIN_RESUME} classe="retour">
        <Icone trace={SIGNES.gauche} taille={13} />
        {jeu.nom}
        <span style:color={couleurEtat(vue.bilan.etat_base_pct)}>
          {remplir(t.retour, { n: nombre(vue.bilan.etat_base_pct) })}
        </span>
      </Lien>
      <div class="titre">
        <Icone trace={BATIMENTS[id].trace} couleur={BATIMENTS[id].couleur} taille={24} />
        <h2>{portrait.nom}</h2>
      </div>
      <p class="sous">{remplir(t.sous_titre, { n: portrait.niveau, famille: nomFamille(portrait.famille) })}</p>
    </div>
    <div class="onglets" role="tablist" aria-label={t.onglets_aide}>
      {#each onglets as o (o.id)}
        <button role="tab" aria-selected={onglet === o.id} class:choisi={onglet === o.id} onclick={() => ouvrir(o.id)}>
          {o.nom}
          {#if conseil?.onglet === o.id && o.id !== 'apercu'}
            <span class="point cyan" title={t.point_conseil} aria-label={t.point_conseil}></span>
          {:else if o.probleme}
            <span class="point orange" title={t.point_probleme} aria-label={t.point_probleme}></span>
          {/if}
        </button>
      {/each}
    </div>
  </header>

  {#if onglet === 'apercu'}
    <section class="apercu">
      <figure class="illustration">
        <div class="halo" aria-hidden="true"></div>
        {#if image}
          <img src={image} alt={portrait.nom} />
        {:else}
          <span class="picto"><Icone trace={BATIMENTS[id].trace} couleur={BATIMENTS[id].couleur} taille={180} /></span>
        {/if}
        <figcaption>
          <span class="point" style:background={sante}></span>
          {remplir(t.etat_court, { statut, n: nombre(portrait.etat) })}
        </figcaption>
      </figure>

      <div class="resume">
        <div class="verdict">
          <h3 style:color={portrait.statut === 'ok' ? null : TEINTES[portrait.statut].texte}>{verdict.titre}</h3>
          {#if verdict.texte}<p>{verdict.texte}</p>{/if}
        </div>

        <div class="jauge">
          {#if id === 'centrale'}
            <p class="grand"><b>{nombre(demande)}</b> <span>/ {mw(net)}</span></p>
            <div class="barre" role="img" aria-label={t.consomme}>
              <span class="plein" style:flex={Math.max(0, Math.min(demande, net))} class:rouge={marge < 0}></span>
              {#if marge > 0}<span class="reste" class:calme={marge >= net * 0.1} style:flex={marge}></span>{/if}
            </div>
            <p class="legende">
              <span>{t.consomme}</span>
              <span class:alerte={marge < net * 0.1}>
                {remplir(marge < 0 ? t.manque : t.marge, { mw: mw(Math.abs(marge)) })}
              </span>
            </p>
          {:else}
            <p class="grand"><b>{portrait.chiffre}</b> <span>{portrait.unite}</span></p>
            {#if portrait.usage !== null && id !== 'entrepot'}
              <div class="barre" role="img" aria-label={portrait.libelleUsage}>
                <span class="plein" class:rouge={portrait.usage > 100} style:width="{Math.min(100, portrait.usage)}%"></span>
              </div>
              <p class="legende">
                <span>{portrait.libelleUsage} · {nombre(portrait.usage)} %</span>
                <span>{remplir(t.energie_legende, { mw: mw(fiche.consommation_mw) })}</span>
              </p>
            {:else}
              <p class="legende"><span>{portrait.pied}</span></p>
            {/if}
          {/if}
        </div>

        {#if conseil}
          <div class="conseil">
            <span class="sur">{t.conseil_titre}</span>
            <span class="titre">{conseil.titre}</span>
            {#if conseil.texte !== verdict.texte}<span class="texte">{conseil.texte}</span>{/if}
            <button class="cta" onclick={conseil.agir}>{conseil.bouton}</button>
          </div>
        {/if}
        {#if plusLoin}
          <button class="plus-loin" onclick={() => basculer({ genre: 'travaux', batiment: id, sens: 1 })}>
            <span>{plusLoin}</span>
            <Icone trace={SIGNES.droite} taille={16} />
          </button>
        {/if}

        <!-- Les avertissements de l'état (frein, état de la base trop bas), sans les jauges. -->
        <div class="avertis"><EtatBatiment {vue} {portrait} avertissements /></div>
      </div>
    </section>
  {:else}
    <section class="partie">
      <div class="verdict">
        <h3>{verdict.titre}</h3>
        <p>{verdict.texte}</p>
      </div>
      {#if onglet === 'niveau'}
        <Travaux {fiche} />
        {#if id === 'centrale'}
          <EtatBatiment {vue} {portrait} />
        {:else}
          <PageBatiment {vue} {portrait} onglet="niveau" />
        {/if}
      {:else if id === 'centrale'}
        <Centrale {vue} {onglet} />
      {:else}
        <PageBatiment {vue} {portrait} {onglet} />
      {/if}
    </section>
  {/if}
</div>

<style>
  /* Blocs simples (D565) : à côté du visiophone, chaque bloc se rétrécit ; plus bas, il prend toute la largeur. */
  .batiment > :global(* + *) {
    margin-top: 16px;
  }

  /* --- En-tête : nom à gauche, onglets à droite (maquette v3) ------------------------------ */
  .tete {
    display: flex;
    align-items: flex-end;
    gap: 10px 22px;
    flex-wrap: wrap;
  }
  .identite {
    display: flex;
    flex-direction: column;
    line-height: 1.1;
    padding-bottom: 7px;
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
    font: 700 26px var(--titre);
    letter-spacing: 0.1em;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .titre {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .sous {
    font-size: 13px;
    color: #8fb0d3;
  }
  /* Les onglets restent entiers : faute de place à côté du nom, ils passent dessous. */
  .onglets {
    flex: 1 0 auto;
    max-width: 100%;
    display: flex;
    gap: 2px;
    border-bottom: 1px solid rgba(120, 190, 255, 0.14);
    overflow-x: auto;
    scrollbar-width: none;
  }
  .onglets button {
    flex: none;
    height: 44px;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 14px;
    margin-bottom: -1px;
    border: 0;
    border-bottom: 2px solid transparent;
    background: none;
    color: #8fb0d3;
    font: 400 15px var(--corps);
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
    box-shadow: 0 0 8px #43d1ff;
  }
  .point.orange {
    background: #ffb547;
  }

  /* --- Verdict en une phrase, en tête de chaque onglet --------------------------------------- */
  .verdict {
    display: flex;
    flex-direction: column;
    gap: 6px;
    max-width: 760px;
  }
  .verdict h3 {
    font: 600 28px/1.15 var(--corps);
    letter-spacing: 0;
    color: #e8f3ff;
    text-transform: none;
  }
  .verdict p {
    font-size: 16px;
    line-height: 1.5;
    color: #c9dbef;
  }

  /* --- Aperçu : le bâtiment à gauche, une colonne de 450 px à droite ------------------------- */
  .apercu {
    flex: 1;
    display: grid;
    grid-template-columns: minmax(0, 1fr) 450px;
    gap: 20px;
    align-items: center;
    min-height: 480px;
    padding-top: 6px;
  }
  .illustration {
    position: relative;
    margin: 0;
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
  }
  .halo {
    position: absolute;
    inset: 10% 4%;
    background: radial-gradient(ellipse at 50% 62%, rgba(67, 209, 255, 0.14), transparent 62%);
  }
  .illustration img {
    position: relative;
    width: 100%;
    max-width: 520px;
    height: 340px;
    object-fit: cover;
    filter: drop-shadow(0 24px 30px rgba(0, 0, 0, 0.65));
    mask-image: radial-gradient(ellipse 72% 68% at 50% 50%, #000 55%, transparent 100%);
  }
  .illustration .picto {
    position: relative;
    display: grid;
    place-items: center;
    height: 340px;
    opacity: 0.8;
  }
  figcaption {
    position: relative;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 5px 12px;
    background: rgba(2, 6, 14, 0.45);
    border: 1px solid rgba(120, 190, 255, 0.16);
    font-size: 14px;
    color: #c9dbef;
  }
  .resume {
    display: flex;
    flex-direction: column;
    gap: 20px;
  }
  .jauge {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .grand {
    display: flex;
    align-items: baseline;
    gap: 8px;
    font-family: var(--mono);
  }
  .grand b {
    font-size: 44px;
    font-weight: 400;
    line-height: 1;
    color: #e8f3ff;
  }
  .grand span {
    font-size: 22px;
    color: #8fb0d3;
  }
  .barre {
    display: flex;
    gap: 2px;
    height: 14px;
    background: rgba(120, 190, 255, 0.08);
  }
  .barre .plein {
    background: #8fb0d3;
  }
  .barre .plein.rouge {
    background: #ff6b6b;
  }
  .barre .reste {
    background: #ffb547;
  }
  .barre .reste.calme {
    background: rgba(120, 190, 255, 0.25);
  }
  .legende {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    font-size: 13px;
    color: #8fb0d3;
  }
  .legende .alerte {
    color: #ffb547;
  }
  /* La seule zone cyan de la page : l'action conseillée. */
  .conseil {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 20px 22px;
    background: linear-gradient(180deg, rgba(67, 209, 255, 0.1), rgba(4, 10, 22, 0.85));
    border: 1px solid #43d1ff;
    box-shadow: 0 0 0 4px rgba(67, 209, 255, 0.08);
  }
  .conseil .sur {
    font: 600 12px var(--titre);
    letter-spacing: 0.12em;
    color: #43d1ff;
    text-transform: uppercase;
  }
  .conseil .titre {
    font: 600 22px/1.25 var(--corps);
    letter-spacing: 0;
    text-transform: none;
    color: #e8f3ff;
  }
  .conseil .texte {
    font-size: 14px;
    line-height: 1.5;
    color: #c9dbef;
  }
  .cta {
    height: 52px;
    border: 0;
    background: #43d1ff;
    color: #03101c;
    font: 700 16px var(--titre);
    letter-spacing: 0.14em;
    text-transform: uppercase;
    cursor: pointer;
  }
  .cta:hover {
    filter: brightness(1.1);
  }
  .plus-loin {
    display: flex;
    justify-content: space-between;
    align-items: center;
    min-height: 32px;
    padding: 0 2px;
    border: 0;
    background: none;
    color: #8fb0d3;
    font: 14px var(--corps);
    text-align: left;
    cursor: pointer;
  }
  .plus-loin:hover {
    color: #e8f3ff;
  }
  .avertis:empty {
    display: none;
  }

  /* --- Les autres onglets -------------------------------------------------------------------- */
  .partie {
    padding-top: 6px;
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
    .apercu {
      grid-template-columns: minmax(0, 1fr);
      min-height: 0;
    }
    .illustration img,
    .illustration .picto {
      height: 240px;
    }
  }
</style>
