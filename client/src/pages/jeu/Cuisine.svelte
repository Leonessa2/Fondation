<script lang="ts">
  // D1433 (maquette v5.4 de l'atelier) : la page de la Cuisine, présentée comme celles de la Façonneuse et de l'Assembleuse :
  // le Fonctionnement (lignes, machines, stockage), un onglet par ligne, le livre de recettes, le stockage.
  import { agir, jeu, nomObjet } from '../../lib/base.svelte';
  import {
    besoins,
    calculer,
    cat,
    enStock,
    ferme,
    ficheRation,
    fourneesPossibles,
    fraicheur,
    garderBrouillon,
    ligneCuisine,
    lignesCuisine,
    lireBrouillon,
    memesEntrees,
    mesurer,
    niveauCuisine,
    nomMachine,
    perissable,
    possede,
    produit,
    quantites,
    VERBES,
    versions,
  } from '../../lib/cuisine';
  import { cheminCompagnie } from '../../lib/ecrans';
  import { duree, nombre, remplir } from '../../lib/format';
  import Lien from '../../lib/Lien.svelte';
  import { rangeesLignes } from '../../lib/lignes';
  import textes from '../../textes/fr.json';
  import type { MontageCuisine } from '../../types/MontageCuisine';
  import type { VueBase } from '../../types/VueBase';
  import Panneau from './circuit/Panneau.svelte';
  import EtoilesCuisine from './EtoilesCuisine.svelte';
  import PlanCuisine from './PlanCuisine.svelte';
  import Signes from './Signes.svelte';
  import TuileCuisine from './TuileCuisine.svelte';

  /** `partie` : le Fonctionnement, le livre, le stockage, ou le numéro d'une ligne. */
  let { vue, partie, ouvrir }: { vue: VueBase; partie: 'fonction' | 'livre' | 'stockage' | number; ouvrir: (o: string) => void } = $props();

  const t = textes.jeu.cuisine;
  const tl = textes.jeu.resume_lignes;
  const regles = cat().regles;
  const niveau = $derived(niveauCuisine(vue));
  const n = $derived(lignesCuisine(niveau));
  const rangees = $derived(rangeesLignes(jeu.catalogue!, vue, 'cuisine'));
  const possedees = $derived(cat().machine.filter((m) => possede(vue, m)));
  const suivante = $derived(n < regles.lignes_max ? n * regles.lignes_niveaux : null);
  const entier = (x: number) => nombre(Math.floor(x + 1e-6));

  // --- Une ligne ----------------------------------------------------------------------------------
  const i = $derived(typeof partie === 'number' ? partie : 0);
  const ligne = $derived(ligneCuisine(vue, i));
  const recette = $derived(ligne.recette ?? null);
  const x = $derived(recette ? mesurer(vue, recette) : null);
  const max = $derived(recette ? Math.max(0, fourneesPossibles(vue, besoins(vue, recette))) : 0);
  let voulu = $state(1);
  const q = $derived(Math.max(0, Math.min(max, Math.floor(voulu || 0))));
  const manquent = $derived(recette ? besoins(vue, recette).filter(([o, k]) => enStock(vue, o) + 1e-6 < k) : []);
  let plan = $state(false);
  // Le brouillon se relit quand on referme le plan de travail.
  const brouillon = $derived.by(() => {
    void plan;
    return lireBrouillon(vue, i);
  });
  const montre = $derived(recette ?? (brouillon.entrees.length ? brouillon : null));

  const fournee = (r: string) => quantites(Object.entries(ficheRation(r).fournee).map(([o, k]) => [o, k ?? 0]));

  function produire() {
    if (!recette || !x || q <= 0) return;
    void agir({ type: 'lancer_cuisine', ligne: i, fournees: q }, remplir(t.lance, { n: i + 1, q: x.rations * q, nom: nomObjet(produit(recette)) }));
  }
  /** Poser une version du livre sur une ligne : elle est prête à produire. */
  async function poser(vers: number, ration: string, entrees: MontageCuisine['entrees']) {
    const montage: MontageCuisine = { ration, entrees, huile: false };
    if (await agir({ type: 'sauvegarder_cuisine', ligne: vers, montage }, remplir(t.posee, { nom: nomObjet(ration), n: vers + 1 }))) garderBrouillon(vers, montage);
  }
  const toutesVersions = $derived(cat().ration.flatMap((r) => versions(vue, r.id).map((v) => ({ r, v }))));

  // --- Le stockage --------------------------------------------------------------------------------
  const lignesStock = $derived.by(() => {
    const plats = cat().ration.flatMap((r) => [r.id, `${r.id}_sup`]).filter((o) => enStock(vue, o) > 0);
    const denrees = cat().denree.map((d) => d.objet);
    return { denrees: [...denrees, regles.eau, regles.huile], plats, restes: [regles.epluchures, regles.compost] };
  });
  function detail(objet: string): { texte: string; alerte: boolean } {
    if (objet === regles.eau) return { texte: remplir(t.eau_detail, { n: nombre(regles.eau_l) }), alerte: false };
    if (objet === regles.huile) return { texte: t.huile_detail, alerte: false };
    if (objet === regles.epluchures) return { texte: t.epluchures_detail, alerte: false };
    if (objet === regles.compost) return { texte: t.compost_detail, alerte: false };
    if (cat().denree.some((d) => d.objet === objet)) {
      if (!perissable(objet)) return { texte: t.synthese, alerte: false };
      const f = fraicheur(vue, objet);
      if (f) return f.bientot > 0 ? { texte: remplir(t.bientot, { q: entier(f.bientot) }), alerte: true } : { texte: remplir(t.frais, { duree: duree(f.reste_s) }), alerte: false };
      const ou = ferme(vue, objet);
      return { texte: ou ? remplir(ou.ouverte ? t.ferme_saison : t.ferme_hors, { nom: ou.nom }) : '', alerte: false };
    }
    const plat = jeu.catalogue!.flottes.unites.repas.plats.find((p) => p.objet === objet);
    return { texte: plat ? remplir(t.plat_detail, { km: nombre(plat.km) }) : '', alerte: false };
  }
</script>

{#snippet rangeeStock(objet: string)}
  {@const d = detail(objet)}
  <div class="stock">
    <TuileCuisine {objet} l={40} h={34} />
    <div><b>{nomObjet(objet)}</b><span class:alerte={d.alerte}>{d.texte}</span></div>
    <em class:bas={enStock(vue, objet) < 1}>{entier(enStock(vue, objet))}</em>
  </div>
{/snippet}

{#snippet apercu(m: MontageCuisine)}
  {@const voies = calculer(vue, m)}
  <div class="apercu">
    {#each m.entrees as e, k (k)}
      <div class="voie">
        <span class="num">{k + 1}</span>
        <TuileCuisine objet={e.objet} l={50} h={44} />
        {#each e.machines as id, j (j)}<span class="fl" aria-hidden="true"></span><TuileCuisine objet={id} l={56} h={44} />{/each}
        <span class="fl" aria-hidden="true"></span>
        {#if voies[k].dans !== null}<span class="vers">{remplir(t.vers_mixeur, { n: (voies[k].dans ?? 0) + 1 })}</span>{:else}<Signes code={voies[k].code} />{/if}
      </div>
    {/each}
    <div class="plat"><TuileCuisine objet={m.ration} l={50} h={44} /><span class="k">{t.le_plat}</span><Signes code={ficheRation(m.ration).code} /></div>
  </div>
{/snippet}

{#if partie === 'fonction'}
  <Panneau titre={tl.lignes} droite={remplir(n === 1 ? t.total_1 : t.total, { n, p: rangees.filter((r) => ligneCuisine(vue, r.i).recette).length })}>
    <div class="table">
      {#each rangees as r (r.i)}
        <button class="rangee" onclick={() => ouvrir(`ligne_${r.i}`)}>
          <span class="nom">{remplir(tl.ligne, { n: r.i + 1 })}</span>
          <span class="quoi">
            {#if ligneCuisine(vue, r.i).recette}<TuileCuisine objet={ligneCuisine(vue, r.i).recette!.ration} l={40} h={34} />{/if}
            <span><b>{r.quoi}</b><small>{r.detail}</small></span>
          </span>
          <span class="kg">{#if r.kg > 0}<b>{nombre(r.kg)}</b> {r.unite}{/if}</span>
          <span class="badge {r.ton}">{r.etat}</span>
          <span class="ouvrir">{tl.ouvrir} ›</span>
        </button>
      {/each}
      {#if suivante !== null}
        <div class="rangee verrou">
          <span class="nom">{remplir(tl.ligne, { n: n + 1 })}</span>
          <span class="quoi"><span><b>{tl.verrouillee}</b><small>{remplir(tl.debloquee, { n: suivante })}</small></span></span>
        </div>
      {/if}
    </div>
  </Panneau>
  <div class="deux">
    <Panneau titre={tl.machines} droite="{possedees.length} / {cat().machine.length}">
      <div class="liste">
        {#each possedees as m (m.id)}
          <div class="stock">
            <TuileCuisine objet={m.id} l={40} h={34} />
            <div><b>{nomMachine(m.id)} <i>{VERBES[m.famille]}</i></b><span>{remplir(t.machine_detail, { g: 'I'.repeat(m.gen), p: nombre(m.pertes, 1), s: nombre(m.temps_s), mw: nombre(m.mw, 1) })}</span></div>
          </div>
        {/each}
      </div>
      <Lien vers={cheminCompagnie(regles.compagnie)} classe="btn">{t.enseigne}</Lien>
      <p class="note">{t.machines_note}</p>
    </Panneau>
    <Panneau titre={tl.stockage}>
      <div class="liste">
        {#each [...lignesStock.denrees, ...lignesStock.plats].filter((o) => enStock(vue, o) >= 1).slice(0, 10) as o (o)}{@render rangeeStock(o)}{:else}<p class="note">{t.rien_stock}</p>{/each}
      </div>
      <button class="lien" onclick={() => ouvrir('stockage')}>{tl.voir_stockage} ›</button>
    </Panneau>
  </div>
{:else if partie === 'stockage'}
  <Panneau titre={tl.stockage} droite={t.stockage_droite}>
    <div class="liste large">
      {#each [...lignesStock.denrees, ...lignesStock.plats, ...lignesStock.restes] as o (o)}{@render rangeeStock(o)}{/each}
    </div>
    <p class="note">{t.stockage_note}</p>
  </Panneau>
{:else if partie === 'livre'}
  <Panneau titre={t.livre} droite={remplir(t.livre_droite, { n: cat().ration.filter((r) => versions(vue, r.id).length).length, total: cat().ration.length, v: toutesVersions.length })}>
    <p class="note texte">{t.livre_texte}</p>
    <div class="cartes">
      {#each cat().ration as r (r.id)}
        {@const vs = versions(vue, r.id)}
        <div class="carte" class:inconnue={!vs.length}>
          <TuileCuisine objet={r.id} l={64} h={56} />
          <div>
            <b>{nomObjet(r.id)}</b>
            {#if !vs.length}
              <span>{r.niveau > niveau ? remplir(t.au_niveau, { n: r.niveau }) : t.a_decouvrir}</span>
              <span class="petit"><Signes code={r.code} />{fournee(r.id)}</span>
            {/if}
            {#each vs as v, k (k)}
              <div class="version">
                <EtoilesCuisine x={v.x} />
                <span>{remplir(t.version, { prend: fournee(r.id), q: v.x.rations, h: nombre((v.x.rations * 3600) / v.x.temps_s), e: nombre(v.x.energie) })}</span>
                <small>{[...new Set(v.entrees.flatMap((e) => e.machines))].map(nomMachine).join(', ') || t.sans_machine}</small>
                <span class="poser">
                  <span class="k">{t.poser_sur}</span>
                  {#each Array.from({ length: n }, (_, j) => j) as j (j)}
                    {@const l = ligneCuisine(vue, j)}
                    {@const la = !!l.recette && l.recette.ration === r.id && memesEntrees(l.recette.entrees, v.entrees)}
                    <button class="btn sm ghost" class:la aria-pressed={la} disabled={jeu.occupe || !!l.serie || la} title={l.serie ? t.en_prod_titre : undefined} onclick={() => poser(j, r.id, v.entrees)}>{remplir(tl.ligne, { n: j + 1 })}</button>
                  {/each}
                </span>
              </div>
            {/each}
          </div>
        </div>
      {/each}
    </div>
  </Panneau>
{:else}
  <Panneau
    titre={remplir(textes.jeu.faconneuse.titre_ligne, { n: i + 1 })}
    droite={montre ? nomObjet(produit(montre)) : ''}
    badge={rangees[i]?.etat ?? ''}
    ton={rangees[i]?.ton ?? 'neutre'}
  >
    <div class="corps">
      {#if montre}{@render apercu(montre)}{:else}<div class="apercu vide">{t.plan_vide}</div>{/if}
      <div class="droite">
        {#if recette && x}
          <div class="chiffres">
            <div><span class="k">{t.notes}</span><EtoilesCuisine {x} /><small>{remplir(t.energie, { e: nombre(x.energie), r: nombre(ficheRation(recette.ration).ref_energie) })}</small></div>
            <div><span class="k">{t.par_fournee}</span><b>{remplir(t.par_fournee_v, { prend: quantites(besoins(vue, recette)), q: x.rations })}</b><small>{remplir(t.pertes_v, { p: nombre(x.pertes, 1), r: nombre(ficheRation(recette.ration).ref_pertes, 1) })}</small></div>
            <div><span class="k">{textes.jeu.faconneuse.temps}</span><b>{duree(x.temps_s)}</b></div>
            <div><span class="k">{textes.jeu.faconneuse.puissance}</span><b>{nombre(x.mw, 1)} MW</b></div>
          </div>
        {:else}
          <p class="note">{t.a_trouver_texte}</p>
        {/if}
        <button class="btn" class:plein={!recette} disabled={jeu.occupe} onclick={() => (plan = true)}>{t.configurer}</button>
        {#if ligne.serie}
          {@const s = ligne.serie}
          <div class="prod" role="status">
            <p class="en-cours"><b>{remplir(t.serie, { f: s.fournees, q: s.rations, nom: nomObjet(s.objet).toLowerCase() })}</b><span>{vue.bilan.regime_cuisine > 0 ? remplir(t.reste, { duree: duree(s.reste_s / vue.bilan.regime_cuisine) }) : t.attend}</span></p>
            <div class="progres"><i style:width="{Math.min(100, 100 * (1 - s.reste_s / s.duree_s))}%"></i></div>
          </div>
        {:else if recette && x}
          <div class="prod">
            <div class="qte">
              <span class="k">{t.fournees}</span>
              <button class="pas" aria-label={textes.jeu.faconneuse.moins} onclick={() => (voulu = Math.max(1, q - 1))}>−</button>
              <b>{q}</b>
              <button class="pas" aria-label={textes.jeu.faconneuse.plus} onclick={() => (voulu = Math.min(max, q + 1))}>+</button>
              <button class="pas max" onclick={() => (voulu = max)}>{remplir(textes.jeu.faconneuse.max, { n: max })}</button>
            </div>
            {#if q > 0}
              <div class="res">
                <div><span class="k">{textes.jeu.faconneuse.resultat}</span><b>{x.rations * q} × {nomObjet(produit(recette)).toLowerCase()}</b></div>
                <div><span class="k">{textes.jeu.faconneuse.duree}</span><b>{duree(x.temps_s * q)}</b></div>
                <div><span class="k">{textes.jeu.faconneuse.prend}</span><b>{quantites(besoins(vue, recette), q)}</b></div>
              </div>
            {:else}
              <p class="note alerte">{remplir(t.il_manque, { quoi: quantites(manquent.map(([o, k]) => [o, k - enStock(vue, o)])) })}</p>
            {/if}
            <button class="btn plein" disabled={jeu.occupe || q <= 0} onclick={produire}>{textes.jeu.faconneuse.produire}</button>
          </div>
        {/if}
        {#if !ligne.serie && toutesVersions.length}
          <div class="poser">
            <span class="k">{t.depuis_livre}</span>
            {#each toutesVersions as { r, v }, k (k)}
              {#if !recette || recette.ration !== r.id || !memesEntrees(recette.entrees, v.entrees)}
                <button class="btn sm ghost" disabled={jeu.occupe} onclick={() => poser(i, r.id, v.entrees)}>{nomObjet(r.id)} {'★'.repeat(v.x.productivite)} · {'★'.repeat(v.x.consommation)}</button>
              {/if}
            {/each}
          </div>
        {/if}
      </div>
    </div>
  </Panneau>
  {#if plan}<PlanCuisine {vue} ligne={i} fermer={() => (plan = false)} />{/if}
{/if}

<style>
  .k {
    font: 600 11px var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: #8fa6c2;
  }
  b {
    color: #e8f3ff;
    font-weight: 600;
  }
  small,
  .note {
    margin: 0;
    color: #8fa6c2;
    font-size: 12.5px;
  }
  .note.texte {
    max-width: 76ch;
    font-size: 13.5px;
    line-height: 1.5;
  }
  .alerte,
  .note.alerte {
    color: #ffb547;
  }
  .table {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .rangee {
    display: grid;
    grid-template-columns: 72px minmax(0, 1fr) 120px auto 72px;
    align-items: center;
    gap: 12px;
    padding: 10px 14px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(4, 10, 22, 0.6);
    color: #e8f3ff;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .rangee:hover {
    border-color: #43d1ff;
  }
  .rangee.verrou {
    cursor: default;
    opacity: 0.6;
    border: 1px dashed rgba(120, 190, 255, 0.16);
  }
  .nom {
    font: 700 13px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
  }
  .quoi {
    display: flex;
    align-items: center;
    gap: 12px;
    min-width: 0;
  }
  .quoi > span:last-child {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .kg {
    font: 13px var(--mono);
    color: #8fb0d3;
    text-align: right;
  }
  .badge {
    padding: 3px 8px;
    border: 1px solid rgba(120, 190, 255, 0.3);
    color: #9fb6d1;
    font: 600 11px var(--titre);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    white-space: nowrap;
  }
  .badge.vert {
    border-color: #5fe0a0;
    color: #5fe0a0;
  }
  .badge.orange {
    border-color: #ffb547;
    color: #ffcf7a;
  }
  .ouvrir {
    color: #43d1ff;
    font-size: 13px;
    text-align: right;
  }
  .deux {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(290px, 1fr));
    gap: 24px;
    align-items: start;
  }
  .liste {
    display: flex;
    flex-direction: column;
  }
  .liste.large {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(280px, 1fr));
    gap: 0 40px;
    max-width: 900px;
  }
  .stock {
    display: grid;
    grid-template-columns: 40px 1fr auto;
    align-items: center;
    gap: 10px;
    padding: 7px 0;
    border-bottom: 1px solid rgba(120, 190, 255, 0.08);
  }
  .stock b {
    display: block;
    font-size: 14px;
  }
  .stock i {
    margin-left: 6px;
    font: 600 11px var(--titre);
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: #43d1ff;
  }
  .stock div span {
    font-size: 12px;
    color: #9db9d8;
  }
  .stock div span.alerte {
    color: #ffb547;
  }
  .stock em {
    font: 16px var(--mono);
    color: #e8f3ff;
  }
  .stock em.bas {
    color: #8fa6c2;
  }
  .lien {
    align-self: flex-start;
    padding: 0;
    border: 0;
    background: none;
    color: #43d1ff;
    font: inherit;
    font-size: 13px;
    cursor: pointer;
  }
  .cartes {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(320px, 1fr));
    gap: 10px;
    align-items: start;
  }
  .carte {
    display: flex;
    gap: 14px;
    align-items: flex-start;
    padding: 12px 14px;
    border: 1px solid rgba(120, 190, 255, 0.2);
    background: rgba(2, 7, 13, 0.6);
    font-size: 13px;
    color: #c9dbef;
  }
  .carte > div {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }
  .carte.inconnue {
    border-style: dashed;
  }
  .carte.inconnue b {
    color: #8fa6c2;
  }
  .carte > div > b {
    font: 700 17px var(--titre);
    letter-spacing: 0.04em;
  }
  .petit {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
    color: #8fa6c2;
  }
  .version {
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding: 6px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.1);
  }
  .poser {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }
  .btn.la {
    border-color: #5fe0a0;
    color: #5fe0a0;
  }
  .corps {
    display: flex;
    flex-wrap: wrap;
    gap: 20px;
    align-items: flex-start;
  }
  .droite {
    display: flex;
    flex: 1 1 340px;
    flex-direction: column;
    gap: 14px;
    min-width: 0;
    max-width: 720px;
  }
  .droite > .btn {
    align-self: flex-start;
  }
  .apercu {
    flex: 0 1 auto;
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
    max-width: 100%;
    padding: 12px 14px;
    border: 1px solid rgba(120, 190, 255, 0.2);
    background: rgba(2, 7, 13, 0.6);
  }
  .apercu.vide {
    display: grid;
    place-items: center;
    flex: 0 1 320px;
    min-height: 160px;
    border-style: dashed;
    color: #8fa6c2;
    font: 600 14px var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
  }
  .voie {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    padding: 4px 0;
    border-bottom: 1px solid rgba(120, 190, 255, 0.07);
  }
  .num {
    width: 14px;
    font: 700 15px var(--titre);
    color: #8fa6c2;
  }
  .fl {
    flex: none;
    width: 14px;
    height: 2px;
    background: #4f6f92;
  }
  .vers {
    font-size: 12.5px;
    color: #43d1ff;
  }
  .plat {
    display: flex;
    align-items: center;
    gap: 10px;
    padding-top: 6px;
  }
  .chiffres {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
    gap: 12px;
  }
  .chiffres div,
  .res div {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  .prod {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(4, 10, 22, 0.6);
  }
  .qte {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .qte .k {
    flex: 1;
  }
  .qte b {
    min-width: 40px;
    text-align: center;
    font-size: 17px;
  }
  .pas {
    min-width: 32px;
    height: 30px;
    border: 1px solid rgba(120, 190, 255, 0.3);
    background: rgba(8, 18, 34, 0.8);
    color: #e8f3ff;
    cursor: pointer;
  }
  .pas.max {
    padding: 0 10px;
  }
  .res {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(130px, 1fr));
    gap: 12px;
  }
  .en-cours {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    margin: 0;
    font-size: 13.5px;
    color: #9db9d8;
  }
  .progres {
    height: 8px;
    background: rgba(120, 190, 255, 0.12);
  }
  .progres i {
    display: block;
    height: 100%;
    background: #43d1ff;
  }
  @media (max-width: 720px) {
    .rangee {
      grid-template-columns: 1fr auto;
      gap: 8px;
    }
    .rangee .quoi {
      grid-column: 1 / 3;
      grid-row: 2;
    }
    .rangee .kg,
    .rangee .ouvrir {
      display: none;
    }
    .pas {
      min-width: 44px;
      height: 44px;
    }
  }
</style>
