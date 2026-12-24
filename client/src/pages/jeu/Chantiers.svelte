<script lang="ts">
  import { monnaie } from '../../lib/monnaie.svelte';
  // Les chantiers planétaires de la Capitale (BIBLE §12.1, D23, D224, D651), au dessin de la maquette
  // « Capitale · Chantiers » : en haut mon civisme et mon rang sur la planète, puis une carte par
  // chantier (niveau, effet actuel → suivant, jauges des TX et des pièces réunies, contributeurs, don).
  // Les radars des Superviseurs (D651). Le projet qui repousse les vers (D828) revient à chaque
  // financement : sa carte dit s'il agit encore.
  import Panne from './Panne.svelte';
  import { ui } from '../../lib/interface.svelte';
  import { onMount } from 'svelte';
  import { api } from '../../lib/api';
  import { agir, jeu, nomObjet } from '../../lib/base.svelte';
  import { chanceReperage, niveauRadar, niveauRegion, RADAR } from '../../lib/batimentsEtat';
  import { dureeJeuReel, nombre, remplir } from '../../lib/format';
  import { chantierDe, nomRegion, rangRegion, regionDe, regions } from '../../lib/regions';
  import type { Point } from '../../lib/carte';
  import sRadars from '../../images/s_radars_sup.webp';
  import sVers from '../../images/s_sup_vers.webp';
  import { BANNIERES, IMAGES as IMG } from '../../lib/images';
  import imagePompe from '../../images/cen_pompe.webp';
  import imageGaz from '../../images/obj_gaz.jpg';
  import imageMunitions from '../../images/obj_munitions.webp';
  import textes from '../../textes/fr.json';
  import type { Chantiers } from '../../types/Chantiers';
  import type { ChantierVue } from '../../types/ChantierVue';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.chantiers_planetaires;
  const categories: Record<string, string> = t.categories;
  /** D984 (Preda : « à trier par catégorie superviseur/bastion/etc., puis par région ») : la famille d'un chantier. */
  const ORDRE = ['superviseur', 'bastion', 'capitale', 'metropole', 'planete'];
  function categorie(c: ChantierVue): string {
    const famille = chantierDe(c.id).split('_')[0];
    return ORDRE.includes(famille) ? famille : 'planete';
  }
  const fiches: Record<string, { nom: string; tag: string; texte: string; effet: string; effets?: string[] }> = t.fiches;
  // D746, D747 : une illustration sci-fi libre par chantier (docs/IMAGES.md).
  // D891 : les bâtiments d'État ont l'image de leur bâtiment.
  const IMAGES: Record<string, string | undefined> = {
    radar: sRadars,
    repousse_vers: sVers,
    bastion_depot: IMG.soute,
    bastion_enceinte: BANNIERES.perimetre,
    bastion_generateur: BANNIERES.centrale,
    bastion_commandement: BANNIERES.commandement,
    bastion_caserne: IMG.predaciens,
    superviseur_gare: IMG.supGare,
    superviseur_depot: BANNIERES.entrepot,
    capitale_centrale: BANNIERES.centrale,
    capitale_eaux: imagePompe,
    capitale_usine_gaz: imageGaz,
    capitale_arsenal: imageMunitions,
    capitale_raffinerie: BANNIERES.raffinerie,
    metropole_port: BANNIERES.spatioport,
    rempart: BANNIERES.chantier,
    etat_enceinte: BANNIERES.perimetre,
    etat_caserne: IMG.predaciens,
    etat_depot: BANNIERES.entrepot,
    etat_commandement: BANNIERES.commandement,
  };
  const planete = $derived((textes.jeu.planetes as Record<string, string>)[jeu.planete] ?? jeu.planete);

  let donnees = $state<Chantiers | null>(null);
  // D1138 : une région par Superviseur, soit plus de 200 cartes : on montre celles d'une région à la fois (celle de la
  // base d'abord), avec les chantiers de toute la planète et ceux des villes.
  const maRegion = $derived(regionDe(vue.base as Point));
  let choisie = $state<string | null>(null);
  const regionChoisie = $derived(choisie ?? maRegion);
  const groupes = $derived.by(() => {
    const tous = (donnees?.chantiers ?? []).filter((c) => c.region == null || rangRegion(c.region) == null || c.region === regionChoisie);
    return ORDRE.map((k) => ({
          k,
          liste: tous
            .filter((c) => categorie(c) === k)
            .sort((a, b) => (a.region ?? '').localeCompare(b.region ?? '', 'fr', { numeric: true })),
        })).filter((g) => g.liste.length > 0);
  });
  let erreur = $state(false);
  // Le don en cours de saisie, par chantier.
  // D1432 (A9) : au téléphone, une carte montre ses jauges ; « Contribuer » ouvre ses champs, une à la fois.
  let ouvert = $state<string | null>(null);
  let dons = $state<Record<string, { tx: number; quantite: number }>>({});

  async function charger() {
    try {
      donnees = await api.chantiers();
      for (const c of donnees.chantiers) dons[c.id] ??= { tx: 0, quantite: 0 };
      erreur = false;
    } catch {
      erreur = true;
    }
  }
  onMount(() => void charger());

  const pct = (a: number, b: number) => (b > 0 ? Math.min(100, Math.round((a * 100) / b)) : 100);
  const fini = (c: ChantierVue) => !c.projet && c.niveau >= c.niveau_max;
  // D936 : un chantier par région a pour id `{chantier}@{région}` ; sa fiche et son image sont celles du chantier.
  const fiche = (c: ChantierVue) => fiches[chantierDe(c.id)];
  const radar = (c: ChantierVue) => chantierDe(c.id) === RADAR && c.region != null;
  // Un effet en mots (le Relais : « blackout total », « radio maintenue ») ou en chiffre ; le Radar d'une région : son
  // repérage des étrangers et sa détection de l'exotique, au niveau du bâtiment après ce nombre de projets.
  function effet(c: ChantierVue, v: number, projets = c.niveau): string {
    if (radar(c)) return remplir(t.radar_effet, { reperage: nombre(chanceReperage(niveauRadar(c.region!, projets)), 1), pct: nombre(v) });
    return fiche(c)?.effets?.[v] ?? remplir(fiche(c)?.effet ?? '{n}', { n: nombre(v) });
  }
  // « NIV 1 → 2 », ou pour un bâtiment par région (D936, D937) son niveau : « Radar NIV 10 → 20 / 100 ».
  function niveau(c: ChantierVue): string {
    const r = jeu.catalogue!.flottes.combat.sabotage;
    if (radar(c)) {
      const n = niveauRadar(c.region!, c.niveau);
      return fini(c) ? remplir(t.radar_niveau_max, { n }) : remplir(t.radar_niveau, { n, suivant: niveauRadar(c.region!, c.niveau + 1), max: r.radar_max });
    }
    if (c.region != null) {
      const n = niveauRegion(c.niveau);
      return fini(c) ? remplir(t.niveau_region_max, { n }) : remplir(t.niveau_region, { n, suivant: niveauRegion(c.niveau + 1), max: r.radar_max });
    }
    return fini(c) ? remplir(t.niveau_max, { n: c.niveau }) : remplir(t.niveau, { n: c.niveau, suivant: c.niveau + 1 });
  }
  const titre = (c: ChantierVue) => (c.region ? `${fiche(c)?.nom ?? c.id} · ${nomRegion(c.region)}` : (fiche(c)?.nom ?? c.id));

  const maxTx = (c: ChantierVue) => Math.max(0, Math.floor(Math.min(vue.etat.tx, c.besoin_tx - c.tx)));
  const maxObjet = (c: ChantierVue) => Math.max(0, Math.floor(Math.min(vue.etat.entrepot[c.objet] ?? 0, c.besoin_quantite - c.quantite)));

  // « Contribuer · 500 TX », « Contribuer · 20 Plaque », « Contribuer · 500 TX + 20 Plaque ».
  function libelleDon(c: ChantierVue, don: { tx: number; quantite: number }): string {
    const tx = Math.max(0, Math.floor(don.tx || 0));
    const n = Math.max(0, Math.floor(don.quantite || 0));
    const parts = [tx > 0 ? `${nombre(tx)} ${monnaie.sigle}` : '', n > 0 ? `${nombre(n)} ${nomObjet(c.objet)}` : ''].filter(Boolean);
    return remplir(t.contribuer, { montant: parts.join(' + ') });
  }

  async function contribuer(c: ChantierVue) {
    const don = dons[c.id];
    if (!don) return;
    const tx = Math.max(0, Math.floor(don.tx || 0));
    const quantite = Math.max(0, Math.floor(don.quantite || 0));
    const fait = await agir(
      { type: 'contribuer_chantier', chantier: c.id, tx, quantite },
      remplir(t.merci, { nom: titre(c) }),
    );
    if (fait) {
      dons[c.id] = { tx: 0, quantite: 0 };
      await charger();
    }
  }
</script>

{#if erreur}
  <Panne texte={t.erreur} relire={charger} />
{:else if donnees === null}
  <p class="charge" role="status">{t.charge}</p>
{:else}
  <div class="chantiers">
    <section class="glass civisme">
      <span class="chiffre"><span class="lbl">{t.mon_civisme}</span><b class="mono or">{remplir(t.points, { n: nombre(donnees.civisme) })}</b></span>
      <span class="chiffre">
        <span class="lbl">{remplir(t.rang, { planete })}</span>
        <b class="mono">{donnees.rang ? remplir(t.rang_n, { n: donnees.rang }) : '—'}</b>
      </span>
      <span class="intro">{t.intro}</span>
      <label class="choix-region">
        <span class="lbl">{textes.jeu.regions.choisir}</span>
        <select value={regionChoisie} onchange={(e) => (choisie = e.currentTarget.value)}>
          {#each regions() as r (r)}
            <option value={r}>{r === maRegion ? remplir(textes.jeu.regions.ma_region, { nom: nomRegion(r) }) : nomRegion(r)}</option>
          {/each}
        </select>
      </label>
    </section>

    {#each groupes as g (g.k)}
    <h3 class="categorie">{categories[g.k]}</h3>
    <div class="grille">
      {#each g.liste as c (c.id)}
        {@const don = dons[c.id]}
        {@const stock = vue.etat.entrepot[c.objet] ?? 0}
        {@const deplie = !ui.etroit || ouvert === c.id}
        {#if !deplie}
          <!-- D1437 : au téléphone, une ligne par chantier : son nom, son niveau, ses jauges ; un toucher le déplie. -->
          <button class="glass rangee" aria-expanded="false" onclick={() => (ouvert = c.id)}>
            <span class="nom-r">{fiche(c)?.nom ?? titre(c)}</span>
            <span class="mono niv-r">{c.projet ? (c.actif_reste_s ? remplir(t.projet_actif, { temps: dureeJeuReel(c.actif_reste_s) }) : t.projet_repos) : niveau(c)}</span>
            {#if c.travaux_reste_s}
              <span class="mono suite-r">{remplir(t.travaux, { temps: dureeJeuReel(c.travaux_reste_s) })}</span>
            {:else if !fini(c)}
              <span class="jauges-r">
                <span class="jauge"><span class="or" style:width="{pct(c.tx, c.besoin_tx)}%"></span></span>
                <span class="jauge"><span style:width="{pct(c.quantite, c.besoin_quantite)}%"></span></span>
              </span>
              <span class="mono suite-r">{monnaie.sigle} {pct(c.tx, c.besoin_tx)} % · {nomObjet(c.objet)} {pct(c.quantite, c.besoin_quantite)} %</span>
            {/if}
          </button>
        {:else}
        <article class="glass carte deplie">
          <div class="visuel">
            {#if IMAGES[chantierDe(c.id)]}<img src={IMAGES[chantierDe(c.id)]} alt="" />{/if}
            <span class="voile" aria-hidden="true"></span>
            <span class="tag">{fiche(c)?.tag ?? ''}</span>
            <span class="mono niveau">
              {#if c.projet}
                {c.actif_reste_s ? remplir(t.projet_actif, { temps: dureeJeuReel(c.actif_reste_s) }) : t.projet_repos}
              {:else}
                {niveau(c)}
              {/if}
            </span>
            <h3>{titre(c)}</h3>
          </div>
          <div class="corps">
            <span class="texte">{fiche(c)?.texte ?? ''}</span>
            {#if !c.projet}
              <div class="mono effets">
                <span>{effet(c, c.effet)}</span>
                {#if !fini(c)}<span class="vert">→ {effet(c, c.effet_suivant, c.niveau + 1)}</span>{/if}
              </div>
            {/if}
            {#if c.travaux_reste_s}
              <!-- D1427 : financé, le projet prend effet à la fin de ses travaux. -->
              <div class="mono travaux" role="status">{remplir(t.travaux, { temps: dureeJeuReel(c.travaux_reste_s) })}</div>
            {:else if !fini(c)}
              {#each [{ nom: monnaie.sigle, a: c.tx, b: c.besoin_tx, or: true }, { nom: nomObjet(c.objet), a: c.quantite, b: c.besoin_quantite, or: false }] as j (j.nom)}
                <div class="besoin">
                  <div class="mono ligne"><span>{j.nom}</span><span class="clair">{nombre(j.a)} / {nombre(j.b)}</span></div>
                  <div class="jauge"><span class:or={j.or} style:width="{pct(j.a, j.b)}%"></span></div>
                </div>
              {/each}
              {#if don}
                <form
                  class="don"
                  onsubmit={(e) => {
                    e.preventDefault();
                    void contribuer(c);
                  }}
                >
                  <label>
                    <span class="mono">{remplir(t.donner_tx, { n: nombre(vue.etat.tx) })}</span>
                    <input type="number" min="0" max={Math.min(vue.etat.tx, c.besoin_tx - c.tx)} step="100" bind:value={don.tx} />
                  </label>
                  <!-- D1432 (A9) : le don rapide remplit le champ ; « Contribuer » le verse. -->
                  <div class="rapide">
                    {#each [100, 1000].filter((n) => n < maxTx(c)) as n (n)}
                      <button type="button" aria-pressed={don.tx === n} onclick={() => (don.tx = n)}>{nombre(n)}</button>
                    {/each}
                    {#if maxTx(c) > 0}<button type="button" aria-pressed={don.tx === maxTx(c)} onclick={() => (don.tx = maxTx(c))}>{t.maximum}</button>{/if}
                  </div>
                  <label>
                    <span class="mono">{remplir(t.donner_objet, { objet: nomObjet(c.objet), n: nombre(stock) })}</span>
                    <input type="number" min="0" max={Math.min(stock, c.besoin_quantite - c.quantite)} step="1" disabled={stock < 1} bind:value={don.quantite} />
                  </label>
                  <div class="rapide">
                    {#if maxObjet(c) > 0}
                      <button type="button" aria-pressed={don.quantite === maxObjet(c)} onclick={() => (don.quantite = maxObjet(c))}>{t.maximum}</button>
                    {/if}
                  </div>
                </form>
              {/if}
            {/if}
            <div class="pied">
              <span class="note">{remplir(t.contributeurs, { n: c.contributeurs })}</span>
              {#if ui.etroit}<button class="replier" aria-expanded="true" onclick={() => (ouvert = null)}>{t.replier}</button>{/if}
              {#if !fini(c) && !c.travaux_reste_s}
                {@const vide = !don || (!(don.tx > 0) && !(don.quantite > 0))}
                <!-- D746, D747 : « verbe · montant » ; sans montant, la raison est écrite dans le bouton. -->
                <button class="donner" class:desactive={vide} disabled={jeu.occupe || vide} onclick={() => void contribuer(c)}>
                  {vide ? textes.jeu.capitale.indique_montant : libelleDon(c, don)}
                </button>
              {/if}
            </div>
          </div>
        </article>
        {/if}
      {/each}
    </div>
    {/each}
  </div>
{/if}

<style>
  .travaux {
    padding: 10px 12px;
    border-left: 2px solid #ffb547;
    background: rgba(255, 181, 71, 0.08);
    color: #ffd79a;
  }
  .categorie {
    position: static;
    margin: 8px 0 0;
    font: 700 12px/1 var(--titre);
    letter-spacing: 0.16em;
    text-transform: uppercase;
    color: #9fb3cf;
  }
  .charge {
    padding: 18px;
    color: #c9d8ea;
  }
  .chantiers {
    display: flex;
    flex-direction: column;
    gap: 14px;
    padding: 0 18px 18px;
    color: #e8f3ff;
  }
  .glass {
    background: rgba(6, 13, 26, 0.78);
    border: 1px solid rgba(120, 190, 255, 0.16);
  }
  .lbl {
    font: 600 11px var(--titre);
    letter-spacing: 0.16em;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  .mono {
    font: 12px var(--mono);
    color: #8fb0d3;
  }
  .choix-region {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .choix-region select {
    padding: 0 8px;
    background: #0a1424;
    border: 1px solid rgba(120, 190, 255, 0.3);
    color: #e8f3ff;
    font: 14px var(--corps);
    min-height: 34px;
  }
  .civisme {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 18px;
    padding: 12px 16px;
  }
  .chiffre {
    display: flex;
    flex-direction: column;
  }
  .chiffre b {
    font-size: 20px;
    color: #e8f3ff;
  }
  .chiffre b.or {
    color: #f0b429;
  }
  .intro {
    flex: 1;
    min-width: 240px;
    font-size: 13px;
    color: #c9dbef;
  }
  .grille {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(320px, 1fr));
    gap: 14px;
  }
  .rangee {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 4px 10px;
    align-items: center;
    min-height: 56px;
    padding: 9px 12px;
    color: #e8f3ff;
    text-align: left;
    cursor: pointer;
  }
  .nom-r {
    font: 700 15px/1.2 var(--titre);
    letter-spacing: 0.05em;
  }
  .niv-r {
    color: #f0b429;
  }
  .jauges-r {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 6px;
  }
  .suite-r {
    text-align: right;
  }
  .replier {
    min-height: 44px;
    padding: 0 12px;
    background: none;
    border: 1px solid rgba(120, 190, 255, 0.3);
    color: #c9dbef;
    font: 600 13px var(--corps);
    cursor: pointer;
  }
  .carte {
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }
  .visuel {
    position: relative;
    height: 120px;
    background: radial-gradient(ellipse at 50% 70%, rgba(240, 180, 41, 0.18), #02060e 70%);
  }
  .visuel img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .voile {
    position: absolute;
    inset: 0;
    background: linear-gradient(180deg, transparent 50%, rgba(4, 10, 22, 0.95));
  }
  .tag {
    position: absolute;
    top: 0;
    left: 0;
    padding: 3px 8px;
    background: rgba(2, 6, 14, 0.85);
    color: #f0b429;
    font: 700 11px var(--titre);
    letter-spacing: 0.16em;
    text-transform: uppercase;
  }
  .niveau {
    position: absolute;
    top: 6px;
    right: 8px;
    color: #f0b429;
  }
  h3 {
    position: absolute;
    left: 12px;
    bottom: 8px;
    margin: 0;
    font: 700 20px var(--titre);
    letter-spacing: 0.1em;
    text-transform: uppercase;
  }
  .corps {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 8px;
    padding: 10px 12px 12px;
  }
  .texte {
    font-size: 13px;
    line-height: 1.45;
    color: #c9dbef;
  }
  .effets {
    display: flex;
    justify-content: space-between;
  }
  .vert {
    color: #5fe0a0;
  }
  .besoin {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  .ligne {
    display: flex;
    justify-content: space-between;
    font-size: 11px;
  }
  .clair {
    color: #e8f3ff;
  }
  .jauge {
    height: 6px;
    overflow: hidden;
    background: rgba(120, 190, 255, 0.12);
  }
  .jauge span {
    display: block;
    height: 100%;
    background: #43d1ff;
    transition: width 0.4s;
  }
  .jauge span.or {
    background: #f0b429;
  }
  .don {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: end;
    gap: 8px;
  }
  .rapide {
    display: flex;
  }
  .rapide button {
    height: 32px;
    padding: 0 9px;
    background: rgba(240, 180, 41, 0.08);
    border: 1px solid rgba(240, 180, 41, 0.45);
    color: #ffe2a0;
    font: 600 12px/1 var(--corps);
    white-space: nowrap;
    cursor: pointer;
  }
  .rapide button + button {
    border-left: 0;
  }
  .rapide button:hover,
  .rapide button[aria-pressed='true'] {
    background: rgba(240, 180, 41, 0.24);
  }
  .don input {
    width: 100%;
    min-width: 0;
    box-sizing: border-box;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  label .mono {
    font-size: 11px;
  }
  input {
    padding: 6px 8px;
    background: rgba(120, 190, 255, 0.05);
    border: 1px solid rgba(120, 190, 255, 0.22);
    color: #e8f3ff;
    font: 13px var(--mono);
  }
  .pied {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: auto;
  }
  .note {
    flex: 1;
    font-size: 12px;
    color: #6f88ad;
  }
  .donner {
    height: 36px;
    padding: 0 14px;
    background: #f0b429;
    border: 1px solid #f0b429;
    color: #1a1203;
    font: 700 12px var(--titre);
    letter-spacing: 0.16em;
    text-transform: uppercase;
    cursor: pointer;
  }
  .donner:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
  input:disabled {
    opacity: 0.45;
    border-style: dashed;
    cursor: not-allowed;
  }
  @media (max-width: 900px) {
    .chantiers {
      padding: 0 12px 18px;
    }
    .grille,
    .don {
      grid-template-columns: minmax(0, 1fr);
    }
    .grille {
      gap: 8px;
    }
    .visuel {
      height: 84px;
    }
    .rapide button {
      flex: 1;
      height: 44px;
      font-size: 14px;
    }
    .choix-region {
      width: 100%;
    }
    .don input,
    .choix-region select {
    padding: 0 8px;
    background: #0a1424;
    border: 1px solid rgba(120, 190, 255, 0.3);
    color: #e8f3ff;
    font: 14px var(--corps);
      height: 44px;
      font-size: 16px;
    }
    .ligne,
    label .mono,
    .tag,
    .lbl {
      font-size: 12px;
    }
    .donner {
      height: auto;
      min-height: 44px;
      letter-spacing: 0.06em;
    }
  }
</style>
