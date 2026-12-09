<script lang="ts">
  // La page d'un bastion du front de l'Essaim (D861, D862), maquette « Front de l'Essaim », planche Bastion : en
  // tête le nom, son rôle et son état ; puis comme un bâtiment, Entrée (le dépôt, la chaîne de ravitaillement) → le
  // bastion → Sortie (la couvée qui le presse, son effet sur elle) ; ses composants, comme ceux d'un véhicule (D862) ;
  // dessous les colons qui l'ont ravitaillé et les convois en route ; en bas, Livrer, ou Nettoyer s'il est infecté.
  // Les commandes ouvertes, les réserves d'Alliance, les tourelles et le front sur 3 jours viendront ensuite.
  import { onMount } from 'svelte';
  import { api } from '../../lib/api';
  import { heure } from '../../lib/base.svelte';
  import { niveauRuche, repousse, santeRuche } from '../../lib/combat.svelte';
  import { cheminBastion, cheminVue } from '../../lib/ecrans';
  import { aller } from '../../lib/etat.svelte';
  import { duree, nombre, poids, remplir } from '../../lib/format';
  import {
    aSecDans,
    bastions,
    bilanH,
    COULEURS_FRONT,
    enService,
    etatBastion,
    fourniH,
    infecte,
    nomBastion,
    puiseH,
    routeLot,
    ravitaillement,
    regles,
    statutBastion,
    superviseurProche,
    tient,
    usureH,
  } from '../../lib/front';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { BANNIERES, IMAGES, photoObjet } from '../../lib/images';
  import { ui } from '../../lib/interface.svelte';
  import Lien from '../../lib/Lien.svelte';
  import textes from '../../textes/fr.json';
  import type { FrontBastion } from '../../types/FrontBastion';
  import type { VueBase } from '../../types/VueBase';
  import { nomStructure } from '../../lib/villes';
  import imageBastion from '../../images/front_bastion.jpg';
  import LivrerBastion from './LivrerBastion.svelte';
  import NettoyerBastion from './NettoyerBastion.svelte';

  let { vue, numero }: { vue: VueBase; numero: number } = $props();

  const t = textes.jeu.front;
  const r = regles();
  const fiche = $derived(bastions()[numero] ?? null);
  const nom = $derived(nomBastion(numero));
  // L'heure, pour que les stocks baissent à l'écran entre deux réponses du serveur.
  let instant = $state(Math.floor(heure()));
  onMount(() => {
    const minuteur = setInterval(() => (instant = Math.floor(heure())), 5000);
    return () => clearInterval(minuteur);
  });
  const b = $derived(etatBastion(vue, numero, instant));
  const statut = $derived(statutBastion(vue, numero, b));
  const couleur = $derived(COULEURS_FRONT[statut]);
  const ravit = $derived(ravitaillement(b));
  const sec = $derived(aSecDans(b));
  const service = $derived(enService(vue, numero));
  const sup = $derived(fiche ? superviseurProche(fiche.point as [number, number]) : null);
  // D864 : la route des lots de la Capitale, sans panne : « la Capitale, Hautbourg, le Superviseur 4… ».
  const chaine = $derived(fiche ? routeLot('capitale', fiche.point as [number, number]).map(nomStructure).join(', ') : '');
  const puise = $derived(puiseH(b));
  const fourni = $derived(fourniH(b));
  const bilan = $derived(bilanH(b));
  const tenue = $derived(tient(b));
  const sale = $derived(infecte(b));
  const signe = (n: number) => `${n >= 0 ? '+' : '−'}${nombre(Math.abs(n), 1)}`;
  const maxP = $derived(b.tombe_le != null ? r.reconstruction_plaques : r.plaques);

  let front = $state<FrontBastion | null>(null);
  async function charger() {
    try {
      front = (await api.front())[numero] ?? null;
    } catch {
      front = null;
    }
  }
  $effect(() => {
    void numero;
    void vue.etat.livraisons_bastions?.length;
    charger();
  });

  let livrer = $state(false);
  let nettoyer = $state(false);
  /** Les composants du bastion (D862), comme ceux d'un véhicule : leur état suit le dépôt et les murs. */
  const composants = $derived.by(() => {
    const tc = t.comp;
    const tombe = b.tombe_le != null;
    const murs = Math.round(b.etat_pct);
    return [
      { id: 'stockage', image: IMAGES.soute, nom: tc.stockage.nom, role: tc.stockage.role, pct: Math.round(ravit), etat: tombe ? t.detruit : `${poids(b.munitions_kg)} · ${poids(b.carburant_kg)} · ${nombre(b.plaques)} pl.`, ok: !tombe && ravit >= r.seuil_pct },
      { id: 'commandement', image: BANNIERES.commandement, nom: tc.commandement.nom, role: remplir(tc.commandement.role, { n: (sup?.numero ?? 0) + 1 }), pct: tombe || b.coupe ? 0 : 100, etat: tombe ? t.detruit : b.coupe ? t.liaison_coupee : t.liaison, ok: !tombe && !b.coupe },
      { id: 'generateur', image: BANNIERES.centrale, nom: tc.generateur.nom, role: tc.generateur.role, pct: tombe ? 0 : Math.round((b.carburant_kg / r.carburant_kg) * 100), etat: tombe ? t.detruit : b.carburant_kg > 1e-6 ? t.en_marche : t.a_l_arret, ok: !tombe && b.carburant_kg > 1e-6 },
      { id: 'tourelles', image: BANNIERES.perimetre, nom: tc.tourelles.nom, role: tc.tourelles.role, pct: tombe ? 0 : Math.round((b.munitions_kg / r.munitions_kg) * 100), etat: tombe ? t.detruit : b.munitions_kg > 1e-6 ? t.a_feu : t.sans_munitions, ok: !tombe && b.munitions_kg > 1e-6 },
      { id: 'murs', image: imageBastion, nom: tc.murs.nom, role: tc.murs.role, pct: murs, etat: `${murs} %`, ok: murs >= r.chute_pct },
    ];
  });
  const couleurStock = (part: number) => (part < r.seuil_pct / 100 ? '#ff6b78' : part < 0.5 ? '#ffb547' : '#5fe0a0');
  const role = $derived(fiche?.genre === 'nid' ? t.role_nid : fiche?.genre === 'repli' ? t.role_repli : t.role_actif);
  function voirCarte() {
    ui.lieuCarte = `bastion${numero}`;
    aller(cheminVue('planete', { genre: 'base' }));
  }
</script>

{#if fiche === null}
  <p class="introuvable">{remplir(t.titre, { nom: `${numero + 1}` })}</p>
{:else}
  <div class="bastion">
    <div class="tete">
      <div class="identite">
        <button class="retour" onclick={voirCarte}><Icone trace={SIGNES.gauche} taille={14} />{t.retour}</button>
        <h1>{remplir(t.titre, { nom })}</h1>
        <p class="role">{role}</p>
      </div>
      <p class="m resume">
        {#if b.tombe_le != null}
          <b style:color={couleur}>{sale ? t.tombe : t.nettoye}</b>
        {:else}
          {t.etat} <b>{Math.round(b.etat_pct)} %</b> · {t.ravitaillement} <b style:color={couleur}>{Math.round(ravit)} %</b>
          {#if !service}· <b style:color={couleur}>{t.en_reserve}</b>
          {:else if sec !== null}· {t.a_sec_dans} <b style:color={couleur}>{duree(sec)}</b>
          {:else}· <b style:color={couleur}>{t.a_sec}</b>{/if}
        {/if}
      </p>
    </div>

    <div class="flux">
      <section class="carte">
        <h2 class="k">{t.entree}</h2>
        {#each [{ objet: 'munitions', titre: t.munitions, q: b.munitions_kg, max: r.munitions_kg, conso: remplir(t.conso_munitions, { q: poids(puise[0]), f: poids(fourni[0]) }) }, { objet: 'carburant', titre: t.carburant, q: b.carburant_kg, max: r.carburant_kg, conso: remplir(t.conso_carburant, { q: poids(puise[1]), f: poids(fourni[1]) }) }] as s (s.objet)}
          {@const part = s.q / s.max}
          <div class="stock">
            <img src={photoObjet(s.objet)} alt="" />
            <span class="barre-stock">
              <span class="ligne"><b>{s.titre}</b><span class="m" style:color={couleurStock(part)}>{poids(s.q)} / {poids(s.max)}</span></span>
              <span class="jauge"><span style:width="{Math.min(100, part * 100)}%" style:background={couleurStock(part)}></span></span>
              <span class="note">{s.conso}</span>
            </span>
          </div>
        {/each}
        <div class="stock">
          <img src={photoObjet('plaque')} alt="" />
          <span class="barre-stock">
            <span class="ligne"><b>{t.plaques}</b><span class="m" style:color={couleurStock(b.plaques / maxP)}>{nombre(b.plaques)} / {nombre(maxP)}</span></span>
            <span class="jauge"><span style:width="{Math.min(100, (b.plaques / maxP) * 100)}%" style:background={couleurStock(b.plaques / maxP)}></span></span>
            <span class="note">{remplir(t.conso_plaques, { q: nombre(r.plaques_h) })}</span>
          </span>
        </div>
        {#if b.coupe}
          <p class="note rouge">{remplir(t.chaine_coupee, { n: (sup?.numero ?? 0) + 1 })}</p>
        {:else}
          <p class="note">{remplir(t.chaine_ok, { route: chaine, renfort: r.renfort_pct })}</p>
        {/if}
      </section>
      <span class="fleche" aria-hidden="true"><Icone trace={SIGNES.droite} taille={22} /></span>
      <section class="carte">
        <h2 class="k">{t.le_bastion}</h2>
        <div class="photo"><img src={imageBastion} alt="" /></div>
        <div class="paire"><span>{t.murs}</span><span class="m">{Math.round(b.etat_pct)} %</span></div>
        {#if b.tombe_le == null && service}
          <div class="paire">
            <span>{t.bilan}</span>
            <span class="m" class:vert={bilan > 0} class:orange={bilan <= 0}>{signe(bilan)} % / h</span>
          </div>
        {/if}
        <div class="paire"><span>{t.role}</span><span class="m">{t.genres[fiche.genre]}</span></div>
        {#if fiche.genre === 'repli'}
          <div class="paire">
            <span>{t.couvre}</span>
            <span class="m">
              {#each fiche.couvre as n, i (n)}{i > 0 ? ' · ' : ''}<Lien vers={cheminBastion(n - 1)}>{nomBastion(n - 1)}</Lien>{/each}
            </span>
          </div>
          <div class="paire"><span>{t.service}</span><span class="m">{service ? t.oui : t.non}</span></div>
        {/if}
        {#if sale}
          <p class="note violet">{remplir(t.infecte_texte, { p: nombre(r.nettoyage_puissance) })}</p>
        {:else if b.tombe_le != null}
          <p class="note rouge">{remplir(t.ruine, { plaques: nombre(b.plaques), total: nombre(r.reconstruction_plaques), pct: r.etat_releve_pct })}</p>
        {/if}
      </section>
      <span class="fleche" aria-hidden="true"><Icone trace={SIGNES.droite} taille={22} /></span>
      <section class="carte">
        <h2 class="k">{t.sortie}</h2>
        {#if fiche.genre === 'nid'}
          <p class="note">{t.nid_texte}</p>
        {:else}
          {#each fiche.ruches as ruche (ruche)}
            {@const morte = repousse(vue, ruche) !== null}
            {@const force = Math.round(santeRuche(ruche, vue) * 100)}
            <div class="couvee">
              <span class="ligne"><b>{remplir(t.couvee, { n: niveauRuche(ruche, vue) })}</b><span class="m rose">{morte ? t.couvee_morte : remplir(t.force, { n: force })}</span></span>
              <span class="jauge rose"><span style:width="{morte ? 0 : force}%"></span></span>
            </div>
          {/each}
        {/if}
        <div class="paire">
          <span>{t.pression}</span>
          <span class="m rose">{remplir(t.pression_val, { n: nombre(r.pression_pct_h * Math.min(1, Math.max(0, b.pression ?? 1)), 1) })}</span>
        </div>
        <div class="paire">
          <span>{t.usure}</span>
          <span class="m" class:vert={tenue.renfort && fiche.genre === 'actif' && b.tombe_le == null}>
            {tenue.renfort && fiche.genre === 'actif' && b.tombe_le == null ? remplir(t.usure_val, { n: nombre(usureH(), 1) }) : t.usure_aucune}
          </span>
        </div>
        <div class="paire"><span>{remplir(t.renfort, { pct: r.renfort_pct })}</span><span class="m vert">{t.renfort_val}</span></div>
        <div class="paire"><span>{remplir(t.sous_seuil, { pct: r.seuil_pct })}</span><span class="m orange">{t.sous_seuil_val}</span></div>
        <div class="paire"><span>{t.sec}</span><span class="m rouge">{remplir(t.sec_val, { pct: r.degats_sec_pct_h })}</span></div>
        <div class="paire"><span>{remplir(t.chute, { pct: r.chute_pct })}</span><span class="m orange">{t.chute_val}</span></div>
        <div class="paire"><span>{t.zero}</span><span class="m rouge">{t.zero_val}</span></div>
      </section>
    </div>

    <section class="carte composants">
      <h2 class="k">{t.composants}</h2>
      <p class="note">{t.composants_texte}</p>
      <div class="grille-comp">
        {#each composants as c (c.id)}
          <article class:hs={!c.ok}>
            <img src={c.image} alt="" />
            <div class="nom-comp"><b>{c.nom}</b><span class="note">{c.role}</span></div>
            <span class="ligne"><span class="m" class:vert={c.ok} class:rouge={!c.ok}>{c.etat}</span></span>
            <span class="jauge"><span style:width="{Math.min(100, Math.max(0, c.pct))}%" style:background={c.ok ? '#5fe0a0' : '#ff6b78'}></span></span>
          </article>
        {/each}
      </div>
    </section>

    <div class="bas">
      <section class="carte">
        <h2 class="k">{t.colons}</h2>
        {#if !front || front.colons.length === 0}
          <p class="note">{t.colons_vide}</p>
        {:else}
          <ol>
            {#each front.colons as c, i (c.pseudo)}
              <li class:moi={c.moi}>
                <span class="m note">{i + 1}</span>
                <span>{c.moi ? remplir(t.toi, { pseudo: c.pseudo }) : c.pseudo}</span>
                <span class="m">{poids(c.kg)}</span>
                <span class="m vert">+{nombre(c.civisme)}</span>
              </li>
            {/each}
          </ol>
        {/if}
      </section>
      <section class="carte">
        <h2 class="k">{t.convois}</h2>
        {#if !front || front.convois.length + front.lots.length === 0}
          <p class="note">{t.convois_vide}</p>
        {:else}
          {#each front.convois as c (`${c.pseudo}-${c.arrivee}`)}
            <div class="paire" class:moi={c.moi}>
              <span>{remplir(t.convoi, { pseudo: c.moi ? remplir(t.toi, { pseudo: c.pseudo }) : c.pseudo, poids: poids(c.kg), temps: duree(Math.max(0, c.arrivee - instant)) })}</span>
            </div>
          {/each}
          <!-- D864 : les lots de la Capitale et des colons, de Superviseur en Superviseur ; coincés en rouge. -->
          {#each front.lots as l, i (i)}
            {@const qui = l.pseudo ? (l.moi ? remplir(t.toi, { pseudo: l.pseudo }) : l.pseudo) : t.lot_capitale}
            <div class="paire" class:moi={l.moi} class:coince={l.coince}>
              <span>{remplir(l.coince ? t.lot_coince : t.lot, { qui, poids: poids(l.kg), noeud: nomStructure(l.noeud), temps: duree(Math.max(0, l.arrivee - instant)) })}</span>
            </div>
          {/each}
        {/if}
      </section>
    </div>

    <div class="actions">
      {#if sale}
        <button class="btn" onclick={() => (nettoyer = true)}><Icone trace={SIGNES.droite} taille={16} />{t.nettoyer}</button>
      {:else}
        <button class="btn" onclick={() => (livrer = true)}><Icone trace={SIGNES.droite} taille={16} />{t.livrer}</button>
        {#if sup && b.tombe_le == null}<button class="btn2" onclick={() => (livrer = true)}>{remplir(t.deposer, { n: sup.numero + 1 })}</button>{/if}
      {/if}
    </div>
  </div>
  {#if livrer}<LivrerBastion {vue} {numero} fermer={() => (livrer = false)} />{/if}
  {#if nettoyer}<NettoyerBastion {vue} {numero} fermer={() => (nettoyer = false)} />{/if}
{/if}

<style>
  .bastion {
    display: flex;
    flex-direction: column;
    gap: 18px;
    padding: 24px 40px 24px;
  }
  .introuvable {
    padding: 24px 40px;
  }
  .tete {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 24px;
  }
  .identite {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .retour {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 0;
    border: 0;
    background: none;
    color: #43d1ff;
    font-size: 13px;
    cursor: pointer;
  }
  h1 {
    margin: 0;
    font: 700 48px/1.05 var(--titre);
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }
  .role {
    margin: 0;
    max-width: 900px;
    font-size: 16px;
    line-height: 1.5;
    color: #c9dbef;
  }
  .resume {
    flex: none;
    max-width: 340px;
    margin: 0;
    font-size: 15px;
    line-height: 1.5;
    color: #c9dbef;
    text-align: right;
  }
  .resume b {
    color: #e8f3ff;
  }
  .k {
    margin: 0;
    font: 600 13px/1.2 var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  .m {
    font-family: var(--mono, 'Share Tech Mono', monospace);
    font-variant-numeric: tabular-nums;
  }
  .flux {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 40px minmax(0, 1fr) 40px minmax(0, 1fr);
    align-items: stretch;
  }
  .fleche {
    display: grid;
    place-items: center;
    color: #43d1ff;
  }
  .carte {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 16px 18px;
    background: rgba(6, 14, 28, 0.82);
    border: 1px solid rgba(120, 190, 255, 0.18);
  }
  .grille-comp {
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    gap: 12px;
  }
  .grille-comp article {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border: 1px solid rgba(120, 190, 255, 0.18);
    background: rgba(10, 22, 40, 0.6);
  }
  .grille-comp article.hs {
    border-color: rgba(255, 107, 120, 0.45);
  }
  .grille-comp img {
    width: 100%;
    height: 84px;
    object-fit: cover;
  }
  .nom-comp {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .violet {
    color: #c06bff;
  }
  .stock {
    display: grid;
    grid-template-columns: 56px minmax(0, 1fr);
    gap: 12px;
    align-items: center;
  }
  .stock img {
    width: 56px;
    height: 56px;
    object-fit: cover;
    border: 1px solid rgba(120, 190, 255, 0.22);
  }
  .barre-stock,
  .couvee {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .ligne {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 2px 8px;
    font-size: 15px;
  }
  .ligne .m {
    white-space: nowrap;
  }
  .ligne b {
    font-weight: 600;
  }
  .jauge {
    display: block;
    height: 6px;
    background: rgba(120, 190, 255, 0.1);
  }
  .jauge > span {
    display: block;
    height: 100%;
  }
  .jauge.rose {
    height: 8px;
    background: rgba(236, 91, 189, 0.18);
  }
  .jauge.rose > span {
    background: #ec5bbd;
  }
  .rose {
    color: #ffc2e8;
  }
  .note {
    margin: 0;
    font-size: 12px;
    color: #8fb0d3;
  }
  .photo {
    height: 150px;
    overflow: hidden;
  }
  .photo img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    filter: saturate(0.7) brightness(0.8);
  }
  .paire {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 12px;
    padding: 7px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.1);
    font-size: 14px;
    color: #c9dbef;
  }
  .paire.coince {
    color: #ff6b78;
  }
  .paire .m {
    font-size: 15px;
    color: #e8f3ff;
    text-align: right;
  }
  .vert {
    color: #5fe0a0 !important;
  }
  .orange {
    color: #ffb547 !important;
  }
  .rouge {
    color: #ff6b78 !important;
  }
  .bas {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    gap: 18px;
  }
  ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: grid;
    grid-template-columns: 24px 1fr auto auto;
    gap: 10px;
    align-items: center;
    padding: 7px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.1);
    font-size: 14px;
  }
  .moi {
    color: #43d1ff;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    align-items: center;
    padding-top: 12px;
    border-top: 1px solid rgba(120, 190, 255, 0.14);
  }
  .btn {
    height: 44px;
    display: inline-flex;
    align-items: center;
    gap: 8px;
    padding: 0 20px;
    background: #43d1ff;
    color: #03101c;
    border: 0;
    font: 700 14px var(--titre);
    letter-spacing: 0.14em;
    text-transform: uppercase;
    cursor: pointer;
  }
  .btn2 {
    height: 40px;
    display: inline-flex;
    align-items: center;
    padding: 0 16px;
    background: rgba(120, 190, 255, 0.06);
    color: #e8f3ff;
    border: 1px solid rgba(120, 190, 255, 0.3);
    font-size: 13px;
    cursor: pointer;
  }
  @media (max-width: 900px) {
    .bastion {
      padding: 14px 12px 30px;
    }
    h1 {
      font-size: 32px;
    }
    .tete {
      flex-direction: column;
      align-items: flex-start;
    }
    .resume {
      max-width: none;
      text-align: left;
    }
    .flux,
    .bas {
      grid-template-columns: minmax(0, 1fr);
      gap: 12px;
    }
    .fleche {
      transform: rotate(90deg);
    }
  }
</style>
