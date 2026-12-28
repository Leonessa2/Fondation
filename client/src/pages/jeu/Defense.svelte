<script lang="ts">
  // Les tourelles du Périmètre (BIBLE §5.4.3, D544) : posées depuis l'Entrepôt, elles gardent la base.
  // D575 : une tourelle se clique ; c'est la fiche (panneau d'interaction) qui propose de la retirer.
  // Dessin de la maquette v4 (D591) : un panneau « Tourelles · n / m », une carte par emplacement.
  // D627 : deux lignes, les tourelles puis le bouclier dôme, qui s'allume et s'éteint. D974 : le Dôme a des places de
  // générateurs de bouclier ; ils lui donnent ses PV, sa recharge et sa consommation.
  // D1548 (Preda, 22/12 : « ligne 1, 2, 3 sont dédiées aux tourelles ; le bouclier a sa propre catégorie mais ne prend pas de
  // ligne, tout comme le radar ») : une ligne tient ses tourelles et un module de tir ; le bouclier et le radar suivent.
  // D1551 (Preda, 22/12 : « pas besoin de montrer les places libres » ; « les modules doivent être présentés dans les lignes, mais un
  // peu séparés des items ») : seul ce qui est posé se voit, le compte dit la place qui reste ; tout se pose depuis l'inventaire.
  import type { Snippet } from 'svelte';
  import { agir, jeu, nomObjet } from '../../lib/base.svelte';
  import { tropDeCourant } from '../../lib/courant';
  import { mw, nombre, remplir } from '../../lib/format';
  import { TUTO } from '../../lib/visio.svelte';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import { basculer, estSelection } from '../../lib/interface.svelte';
  import { aCharger, chargerMagasin, magasin, placesMagasin, total } from '../../lib/missiles';
  import { effetModuleTir, generationTourelle } from '../../lib/tourelles';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Panneau from './circuit/Panneau.svelte';

  /** `children` : les munitions, sous les lignes de tourelles qui les tirent (D2013, Preda, 28/12). */
  let { vue, children }: { vue: VueBase; children?: Snippet } = $props();

  const t = textes.jeu.defense;
  const consommation = jeu.catalogue!.production.perimetre.tourelle_mw;
  const posees = $derived(vue.etat.tourelles);
  const lignes = $derived(vue.places.perimetre);

  const regles = jeu.catalogue!.production.perimetre;
  const allume = $derived(vue.etat.bouclier ?? false);
  const b = $derived(vue.bilan);
  const generateurs = $derived(vue.etat.dome ?? []);
  const radar = $derived(vue.etat.radar_perimetre ?? null);
  const fiches = $derived(generateurs.map((g) => regles.generateur.find((x) => x.id === g)).filter((g) => g !== undefined));
  const pvMax = $derived(fiches.reduce((s, g) => s + g.pv, 0));
  const rechargeH = $derived(fiches.reduce((s, g) => s + g.recharge_pv_h, 0));
  const mwDome = $derived(fiches.reduce((s, g) => s + g.mw, 0));
  const pv = $derived(Math.min(pvMax, vue.etat.bouclier_pv ?? 0));
  /** Allumer le bouclier ferait dépasser ce que la Centrale fournit. */
  const tropMw = $derived(!allume && tropDeCourant(vue, mwDome));
  // D1817 (Preda, 23/12) : le système contre-mesure, présenté comme le bouclier ; il part de lui-même sur les missiles des Raiders.
  const contre = $derived(magasin(jeu.catalogue!, vue));
  const chargees = $derived(total(contre));
  const placesContre = $derived(placesMagasin(jeu.catalogue!, vue));
  const recharge = $derived(aCharger(jeu.catalogue!, vue));
  const arme = $derived(!(vue.etat.contremesures_coupees ?? false));
  const pctContre = $derived(Math.min(100, (chargees / Math.max(1, placesContre)) * 100));
  const interception = jeu.catalogue!.flottes.combat.missiles;
  function basculerContre() {
    void agir({ type: 'armer_contremesures', actif: !arme }, arme ? t.contre_desarme : t.contre_arme);
  }
  function basculerBouclier() {
    void agir({ type: 'bouclier', actif: !allume }, allume ? t.bouclier_eteint : t.bouclier_allume);
  }
</script>

<div class="lignes">
  {#each lignes as l, n (n)}
    <Panneau titre={remplir(t.ligne, { n: n + 1 })} badge="{l.tourelles.length} / {l.places}" aide={n === 0 ? t.protege : undefined}>
      <div class="rang">
        {#if l.tourelles.length > 0}
        <ul>
          {#each l.tourelles as position (position)}
            {@const objet = posees[position]}
            {@const choisie = estSelection({ genre: 'tourelle', position })}
            <li>
              <button class="place" class:choisie aria-pressed={choisie} title={nomObjet(objet)} onclick={() => basculer({ genre: 'tourelle', position })}>
                <span class="photo"><img src={photoObjet(objet)} alt="" /></span>
                <span class="nom">
                  <b>{nomObjet(objet)}</b>
                  <span class="v">{nombre(consommation[generationTourelle(objet)] ?? 0, 1)}<small>&nbsp;MW</small></span>
                </span>
              </button>
            </li>
          {/each}
        </ul>
        {:else}<p class="vide">{t.ligne_vide}</p>{/if}
        {#if vue.etat.tutoriel >= TUTO.LIBRE && l.module}
          {@const choisie = estSelection({ genre: 'module_tir', ligne: n })}
          <div class="a-part">
            <span class="genre">{t.module}</span>
            <button class="module" class:choisie class:inutile={l.tourelles.length === 0} aria-pressed={choisie} onclick={() => basculer({ genre: 'module_tir', ligne: n })}>
              <img src={photoObjet(l.module)} alt="" />
              <span><b>{nomObjet(l.module)}</b><small>{l.tourelles.length === 0 ? t.module_seul : effetModuleTir(jeu.catalogue!, l.module)}</small></span>
            </button>
          </div>
        {/if}
      </div>
    </Panneau>
  {/each}
</div>
{@render children?.()}

{#if vue.etat.tutoriel >= TUTO.LIBRE}
  <Panneau
    titre={t.bouclier}
    badge={allume ? t.allume : t.eteint}
    ton={allume ? 'vert' : 'neutre'}
  >
    <div class="bouclier" class:allume>
      <button class="interrupteur-btn" aria-pressed={allume} disabled={jeu.occupe} onclick={basculerBouclier}>
        <span class="interrupteur"><span></span></span>
        <b>{allume ? t.eteindre : t.allumer}</b>
      </button>
      <div class="conso">
        <span class="gros">{mw(mwDome)}</span>
        <span class="k">{t.bouclier_conso}</span>
      </div>
      <div class="charge">
        <span class="k">{t.bouclier_pv}</span>
        <span class="jauge"><span style:width="{pvMax > 0 ? (pv / pvMax) * 100 : 0}%"></span></span>
        <span class="mono">{nombre(pv)} / {nombre(pvMax)} PV</span>
      </div>
      <p class="effet">{pvMax > 0 ? remplir(t.bouclier_effet, { recharge: nombre(rechargeH, 1), eteint: nombre(rechargeH * regles.recharge_eteint, 1) }) : t.bouclier_vide}</p>
      {#if tropMw}<p class="wa">{remplir(t.bouclier_trop, { mw: nombre(b.centrale.net_mw + b.reseau_mw) })}</p>{/if}
    </div>
    <!-- D974 : les générateurs de bouclier posés dans le Dôme ; un clic ouvre leur fiche (D575 : retirer depuis la fiche). -->
    {#if generateurs.length > 0}
    <ul class="generateurs" aria-label={t.generateurs}>
      {#each generateurs as objet, position (position)}
        {@const choisie = estSelection({ genre: 'generateur', position })}
        {@const g = regles.generateur.find((x) => x.id === objet)}
        <li>
          <button class="place" class:choisie aria-pressed={choisie} title={nomObjet(objet)} onclick={() => basculer({ genre: 'generateur', position })}>
            <span class="photo">{#if photoObjet(objet)}<img src={photoObjet(objet)} alt="" />{:else}<Icone trace={SIGNES.hexagone} taille={26} couleur="#43d1ff" />{/if}</span>
            <span class="nom">
              <b>{nomObjet(objet)}</b>
              {#if g}<span class="v">{remplir(t.generateur_fiche, { pv: nombre(g.pv), recharge: nombre(g.recharge_pv_h, 1), mw: mw(g.mw) })}</span>{/if}
            </span>
          </button>
        </li>
      {/each}
    </ul>
    {/if}
  </Panneau>

  <Panneau
    titre={t.contre}
    badge={!arme ? t.contre_coupe : chargees > 0 ? t.contre_pret : t.contre_vide}
    ton={!arme ? 'neutre' : chargees > 0 ? 'vert' : 'orange'}
  >
    <div class="bouclier" class:allume={arme && chargees > 0}>
      <button class="interrupteur-btn" aria-pressed={arme} disabled={jeu.occupe} onclick={basculerContre}>
        <span class="interrupteur"><span></span></span>
        <b>{arme ? t.contre_desarmer : t.contre_armer}</b>
      </button>
      <div class="conso">
        <span class="gros">{mw(regles.contremesures.mw)}</span>
        <span class="k">{t.contre_conso}</span>
      </div>
      {#if recharge.length > 0}
        <button class="btn ravitailler" class:plein={chargees === 0} disabled={jeu.occupe} onclick={() => void agir(chargerMagasin(recharge), t.contre_charge)}>{remplir(t.contre_ravitailler, { n: total(recharge) })}</button>
      {/if}
      <div class="charge">
        <span class="k">{t.contre_magasin}</span>
        <span class="jauge"><span style:width="{pctContre}%"></span></span>
        <span class="mono">{nombre(pctContre)} %</span>
      </div>
      <p class="effet">{remplir(t.contre_effet, { places: placesContre, pct: nombre(interception.interception_pct), ecart: nombre(interception.ecart_pct) })}</p>
      {#if chargees === 0 && recharge.length === 0}<p class="wa">{t.contre_sans_stock}</p>{/if}
    </div>
    <!-- Les missiles chargés, par génération ; un clic ouvre leur fiche (D575 : retirer depuis la fiche). -->
    {#if chargees > 0}
      <ul class="generateurs" aria-label={t.contre_magasin}>
        {#each contre.filter((x) => x.n > 0) as x (x.objet)}
          {@const choisie = estSelection({ genre: 'contremesure', objet: x.objet })}
          <li>
            <button class="place" class:choisie aria-pressed={choisie} title={nomObjet(x.objet)} onclick={() => basculer({ genre: 'contremesure', objet: x.objet })}>
              <span class="photo">{#if photoObjet(x.objet)}<img src={photoObjet(x.objet)} alt="" />{:else}<Icone trace={SIGNES.hexagone} taille={26} couleur="#43d1ff" />{/if}</span>
              <span class="nom">
                <b>{nomObjet(x.objet)}</b>
                <span class="v">×{x.n}</span>
              </span>
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  </Panneau>

  <!-- D1189 (Q-K268) : le radar du Périmètre ; un clic ouvre sa fiche (D575 : retirer depuis la fiche). -->
  <Panneau
    titre={t.radar}
    badge={radar ? t.radar_actif : t.radar_absent}
    ton={radar && b.radar_u > 0 ? 'vert' : 'neutre'}
  >
    <p class="effet">{radar ? (b.radar_u > 0 ? remplir(t.radar_effet, { km: nombre(b.radar_u / 10) }) : t.radar_coupe) : t.radar_vide}</p>
    <!-- D1300 : la vue de la colonie, sans radar. -->
    {#if b.vue_pct < 100}<p class="effet">{remplir(t.vue_colonie, { km: nombre(b.vue_u / 10), pct: nombre(b.vue_pct) })}</p>{/if}
    {#if radar}
      {@const choisie = estSelection({ genre: 'radar' })}
      {@const fiche = regles.radar.find((x) => x.id === radar)}
      <ul class="generateurs" aria-label={t.radar}>
        <li>
          <button class="place" class:choisie aria-pressed={choisie} title={nomObjet(radar)} onclick={() => basculer({ genre: 'radar' })}>
            <span class="photo">{#if photoObjet(radar)}<img src={photoObjet(radar)} alt="" />{:else}<Icone trace={SIGNES.hexagone} taille={26} couleur="#43d1ff" />{/if}</span>
            <span class="nom">
              <b>{nomObjet(radar)}</b>
              {#if fiche}<span class="v">{remplir(t.radar_fiche, { x: nombre(fiche.vue_x, 1), mw: mw(fiche.mw) })}</span>{/if}
            </span>
          </button>
        </li>
      </ul>
    {/if}
  </Panneau>
{/if}

<style>
  .lignes {
    display: grid;
    /* D1551 : une ligne par rangée, sur toute la largeur : ses tourelles, puis son module derrière le trait. */
    grid-template-columns: minmax(0, 1fr);
    gap: inherit;
  }
  .rang {
    display: flex;
    flex-wrap: wrap;
    align-items: stretch;
    gap: 16px 28px;
  }
  .rang ul {
    display: flex;
    flex-wrap: wrap;
  }
  /* D1551 : le module, sur la même ligne mais derrière un trait et sous son nom de genre : il ne se prend pas pour une tourelle. */
  .a-part {
    display: flex;
    flex: 1 1 260px;
    flex-direction: column;
    gap: 8px;
    max-width: 460px;
    padding-left: 28px;
    border-left: 1px solid rgba(255, 181, 71, 0.45);
  }
  .genre {
    font: 600 13px/1 var(--titre);
    color: #ffb547;
  }
  /* D1548 : ce qu'il change se lit sans l'ouvrir. */
  .module {
    display: flex;
    gap: 12px;
    min-height: 84px;
    padding: 6px;
    border: 1px solid rgba(255, 181, 71, 0.4);
    background: rgba(4, 10, 22, 0.9);
    color: #e8f3ff;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .module:hover,
  .module.choisie {
    border-color: #ffb547;
  }
  .module img {
    flex: none;
    width: 84px;
    object-fit: cover;
  }
  .module.inutile img {
    opacity: 0.45;
  }
  .module span {
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 4px;
    min-width: 0;
  }
  .module b {
    font: 600 14px/1.2 var(--corps);
    color: #ffcf7a;
  }
  .module small {
    font-size: 13px;
    line-height: 1.35;
    color: #c9dbef;
  }
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, var(--item-largeur));
    gap: 8px;
  }
  .place {
    display: flex;
    flex-direction: column;
    width: var(--item-largeur);
    min-height: var(--item-hauteur);
    padding: 6px;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: rgba(4, 10, 22, 0.9);
    color: #e8f3ff;
    font: inherit;
    text-align: left;
  }
  button.place {
    cursor: pointer;
  }
  button.place:hover,
  .place.choisie {
    border-color: #43d1ff;
  }
  .photo {
    display: block;
    flex: none;
    height: var(--item-photo);
    overflow: hidden;
  }
  .photo img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  /* V5 (9) : le nom en entier (deux lignes au plus), la puissance dessous. */
  .nom {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    min-width: 0;
    padding: 4px 0 0;
  }
  .nom b {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow: hidden;
    font: 400 13px/1.2 var(--corps);
  }
  .v {
    font: 12px var(--mono);
    white-space: normal; /* D1410 : PV, recharge et MW passent à la ligne, ils ne sortent plus de la case. */
  }
  .v small {
    font-size: 11px;
    color: #6f88ad;
  }
  .bouclier {
    display: grid;
    grid-template-columns: auto auto minmax(0, 1fr);
    align-items: center;
    gap: 12px 28px;
    padding: 16px;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: rgba(4, 10, 22, 0.7);
  }
  /* Le texte sous la jauge, sur toute la largeur : dans la première colonne, il poussait la consommation sous le bouton. */
  .bouclier .effet {
    grid-column: 1 / -1;
  }
  .bouclier.allume {
    border-color: rgba(95, 224, 160, 0.5);
    background: radial-gradient(ellipse at 20% 0%, rgba(95, 224, 160, 0.12), rgba(4, 10, 22, 0.8) 70%);
  }
  .interrupteur-btn {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 0;
    border: 0;
    background: none;
    color: #e8f3ff;
    cursor: pointer;
  }
  .interrupteur-btn:disabled {
    cursor: default;
    opacity: 0.6;
  }
  .interrupteur-btn b {
    font: 700 12px var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
  }
  .interrupteur {
    flex: none;
    position: relative;
    width: 40px;
    height: 22px;
    border-radius: 11px;
    background: rgba(120, 190, 255, 0.15);
  }
  .interrupteur span {
    position: absolute;
    top: 3px;
    left: 3px;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: #6f88ad;
    transition: left 0.15s;
  }
  [aria-pressed='true'] .interrupteur {
    background: rgba(95, 224, 160, 0.3);
  }
  [aria-pressed='true'] .interrupteur span {
    left: 21px;
    background: #5fe0a0;
  }
  .conso {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .gros {
    font: 28px/1 var(--mono);
    color: #ffb547;
  }
  .k {
    font: 600 11px var(--titre);
    letter-spacing: 0.12em;
    color: #ffb547;
    text-transform: uppercase;
  }
  .vide {
    align-self: center;
    font-size: 14px;
    color: #8fb0d3;
  }
  .effet {
    font-size: 14px;
    color: #c9dbef;
  }
  .wa {
    grid-column: 1 / -1;
    font-size: 14px;
    color: #ffcf7a;
  }
  /* M10 (D1432) : la zone touchée fait 44 px, le dessin ne grossit pas. */
  .interrupteur-btn {
    min-height: 44px;
  }
  @container (max-width: 619.98px) {
    .bouclier {
      grid-template-columns: minmax(0, 1fr);
    }
    .ravitailler {
      justify-self: stretch;
    }
    .a-part {
      flex-basis: 100%;
      max-width: none;
      padding: 12px 0 0;
      border-left: 0;
      border-top: 1px solid rgba(255, 181, 71, 0.45);
    }
  }
  .ravitailler {
    justify-self: end;
    min-height: 44px;
  }
  .charge {
    grid-column: 1 / -1;
    display: grid;
    grid-template-columns: auto 1fr auto;
    gap: 8px;
    align-items: center;
  }
  .charge .jauge {
    height: 6px;
    background: rgba(120, 190, 255, 0.15);
  }
  .charge .jauge span {
    display: block;
    height: 100%;
    background: #43d1ff;
  }
  .generateurs {
    margin-top: 10px;
  }
</style>
