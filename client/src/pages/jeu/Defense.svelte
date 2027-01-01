<script lang="ts">
  // La défense de la base au Périmètre. D2083 (Preda, 01/01 : « Périmètre commence à devenir trop compliqué, il faut revoir sa
  // présentation » ; « grouper le bouclier et les contre-mesures, tout en gardant la possibilité de les améliorer et de les
  // désactiver indépendamment ») : trois panneaux. Les tourelles : la colonie vue de haut (PlanDefense) et, à côté, une rangée
  // par ligne, du plus près au plus loin ; la réserve (ReserveDefense) ; la protection, le bouclier et les contre-mesures
  // côte à côte, chacun son interrupteur. Le radar est au Commandement (RadarColonie).
  // D575 : rien ne se retire depuis sa case, un clic ouvre la fiche. D1551 : seul ce qui est posé se voit.
  // D1548 : une ligne tient ses tourelles et un module de tir.
  import { agir, jeu, nomObjet } from '../../lib/base.svelte';
  import { tropDeCourant } from '../../lib/courant';
  import { etatsTourelles, nomDistance } from '../../lib/defense';
  import { mw, nombre, remplir } from '../../lib/format';
  import { TUTO } from '../../lib/visio.svelte';
  import { photoObjet } from '../../lib/images';
  import { basculer, estSelection } from '../../lib/interface.svelte';
  import { aCharger, chargerMagasin, magasin, placesMagasin, total } from '../../lib/missiles';
  import { effetModuleTir } from '../../lib/tourelles';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Panneau from './circuit/Panneau.svelte';
  import ImageObjet from './ImageObjet.svelte';
  import PlanDefense from './PlanDefense.svelte';
  import ReserveDefense from './ReserveDefense.svelte';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.defense;
  const catalogue = jeu.catalogue!;
  const regles = catalogue.production.perimetre;
  const libre = $derived(vue.etat.tutoriel >= TUTO.LIBRE);
  const b = $derived(vue.bilan);

  // ---- les lignes de tourelles ----
  const lignes = $derived(vue.places.perimetre);
  const etats = $derived(etatsTourelles(catalogue, vue));
  /** Le niveau du Périmètre qui ouvre la ligne suivante. */
  const suivante = $derived(regles.places_tous_les * (regles.par_ligne * lignes.length + 1 - regles.places_base));
  let survolee = $state<number | null>(null);
  /** Une tourelle en chantier que personne ne monte encore. */
  const attend = (i: number) => (vue.equipe_defense?.partage.tours[vue.etat.tranchees.tours?.findIndex((q) => q.i === i) ?? -1] ?? 0) === 0;
  const travail = (i: number) => Math.round((vue.etat.tranchees.tours?.find((q) => q.i === i)?.f ?? 0) * 100);

  // ---- le bouclier ----
  const allume = $derived(vue.etat.bouclier ?? false);
  const generateurs = $derived(vue.etat.dome ?? []);
  const fiches = $derived(generateurs.map((g) => regles.generateur.find((x) => x.id === g)).filter((g) => g !== undefined));
  const pvMax = $derived(fiches.reduce((s, g) => s + g.pv, 0));
  const rechargeH = $derived(fiches.reduce((s, g) => s + g.recharge_pv_h, 0));
  const mwDome = $derived(fiches.reduce((s, g) => s + g.mw, 0));
  const pv = $derived(Math.min(pvMax, vue.etat.bouclier_pv ?? 0));
  /** Allumer le bouclier ferait dépasser ce que la Centrale fournit. */
  const tropMw = $derived(!allume && tropDeCourant(vue, mwDome));
  const basculerBouclier = () => void agir({ type: 'bouclier', actif: !allume }, allume ? t.bouclier_eteint : t.bouclier_allume);

  // ---- les contre-mesures (D1817) : elles partent d'elles-mêmes sur les missiles des Raiders ----
  const contre = $derived(magasin(catalogue, vue));
  const chargees = $derived(total(contre));
  const placesContre = $derived(placesMagasin(catalogue, vue));
  const recharge = $derived(aCharger(catalogue, vue));
  const arme = $derived(!(vue.etat.contremesures_coupees ?? false));
  const interception = catalogue.flottes.combat.missiles;
  const basculerContre = () => void agir({ type: 'armer_contremesures', actif: !arme }, arme ? t.contre_desarme : t.contre_arme);
</script>

{#snippet protection(nom: string, actif: boolean, pret: boolean, part: number, compte: string, conso: number, geste: () => void, dit: string)}
  <header>
    <h4>{nom}</h4>
    <button class="interrupteur-btn" aria-pressed={actif} aria-label={dit} title={dit} disabled={jeu.occupe} onclick={geste}>
      <span class="interrupteur"><span></span></span>
    </button>
  </header>
  <div class="charge" class:pret>
    <b>{compte}</b><span class="mono">{mw(conso)}</span>
    <span class="jauge"><span style:width="{part}%"></span></span>
  </div>
{/snippet}

<Panneau titre={t.tourelles} badge="{vue.etat.tourelles.length} / {vue.places.tourelles}" aide={libre ? '' : t.protege}>
  <div class="tourelles" class:seules={!libre}>
    {#if libre}
      <div class="plan">
        <PlanDefense
          {lignes}
          {etats}
          bouclier={allume && pvMax > 0 ? pv / pvMax : 0}
          {suivante}
          vue={survolee}
          survole={(n) => (survolee = n)}
          choisir={(position) => basculer({ genre: 'tourelle', position })}
        />
      </div>
    {/if}
    <ol class="lignes">
      {#each lignes as l, n (n)}
        <li class:survolee={survolee === n} onpointerenter={() => (survolee = n)} onpointerleave={() => (survolee = null)}>
          <span class="tete">
            <b>{remplir(t.ligne, { n: n + 1 })}</b>
            {#if libre}<span>{nomDistance(n)}</span>{/if}
            <span class="mono">{l.tourelles.length} / {l.places}</span>
          </span>
          <ul>
            {#each l.tourelles as position (position)}
              {@const objet = vue.etat.tourelles[position]}
              {@const e = libre ? etats[position] : 'bon'}
              {@const choisie = estSelection({ genre: 'tourelle', position })}
              <li>
                <button class="tourelle {e}" class:choisie aria-pressed={choisie} title={nomObjet(objet)} onclick={() => basculer({ genre: 'tourelle', position })}>
                  <img src={photoObjet(objet)} alt="" />
                  <b>{nomObjet(objet)}</b>
                  {#if e === 'monte' || e === 'demonte'}
                    <span class="mot" class:seule={attend(position)}>{attend(position) ? t.attend_robx : remplir(e === 'monte' ? t.montage : t.demontage, { n: travail(position) })}</span>
                  {:else if e !== 'bon'}<span class="mot">{e === 'vide' ? t.sans_munition : t.peu_munitions}</span>{/if}
                </button>
              </li>
            {/each}
            {#if libre && l.module}
              {@const choisie = estSelection({ genre: 'module_tir', ligne: n })}
              <li class="a-part">
                <button class="module" class:choisie class:inutile={l.tourelles.length === 0} aria-pressed={choisie} onclick={() => basculer({ genre: 'module_tir', ligne: n })}>
                  <img src={photoObjet(l.module)} alt="" />
                  <span><b>{nomObjet(l.module)}</b><small>{l.tourelles.length === 0 ? t.module_seul : effetModuleTir(catalogue, l.module)}</small></span>
                </button>
              </li>
            {/if}
            {#if libre && l.tourelles.length < l.places && l.socles <= l.tourelles.length}<li class="note">{t.sans_socle}</li>
            {:else if l.tourelles.length === 0}<li class="note">{t.ligne_vide}</li>{/if}
          </ul>
        </li>
      {/each}
      {#if libre}<li class="fermee">{remplir(t.ligne_fermee, { n: lignes.length + 1, niveau: suivante })}</li>{/if}
    </ol>
  </div>
</Panneau>

{#if libre}
  <ReserveDefense {vue} />

  <Panneau titre={t.protection}>
    <div class="protections">
      <section class:actif={allume && pvMax > 0}>
        {@render protection(t.bouclier, allume, allume && pv > 0, pvMax > 0 ? (pv / pvMax) * 100 : 0, `${nombre(pv)} / ${nombre(pvMax)} PV`, mwDome, basculerBouclier, allume ? t.eteindre : t.allumer)}
        {#if generateurs.length > 0}
          <ul class="pieces" aria-label={t.generateurs}>
            {#each generateurs as objet, position (position)}
              {@const choisie = estSelection({ genre: 'generateur', position })}
              <li>
                <button class:choisie aria-pressed={choisie} title={nomObjet(objet)} onclick={() => basculer({ genre: 'generateur', position })}><ImageObjet {objet} taille={64} /><span>{nomObjet(objet)}</span></button>
              </li>
            {/each}
          </ul>
          <p class="note">{remplir(t.bouclier_effet, { recharge: nombre(rechargeH, 1), eteint: nombre(rechargeH * regles.recharge_eteint, 1) })}</p>
        {:else}<p class="note">{t.bouclier_vide}</p>{/if}
        {#if tropMw && pvMax > 0}<p class="wa">{remplir(t.bouclier_trop, { mw: nombre(b.centrale.net_mw + b.reseau_mw) })}</p>{/if}
      </section>

      <section class:actif={arme && chargees > 0}>
        {@render protection(t.contre, arme, arme && chargees > 0, Math.min(100, (chargees / Math.max(1, placesContre)) * 100), `${chargees} / ${placesContre}`, regles.contremesures.mw, basculerContre, arme ? t.contre_desarmer : t.contre_armer)}
        {#if chargees > 0}
          <ul class="pieces" aria-label={t.contre_magasin}>
            {#each contre.filter((x) => x.n > 0) as x (x.objet)}
              {@const choisie = estSelection({ genre: 'contremesure', objet: x.objet })}
              <li>
                <button class:choisie aria-pressed={choisie} title={nomObjet(x.objet)} onclick={() => basculer({ genre: 'contremesure', objet: x.objet })}><ImageObjet objet={x.objet} taille={64} /><span>{nomObjet(x.objet)} ×{x.n}</span></button>
              </li>
            {/each}
          </ul>
        {/if}
        <p class="note">{chargees === 0 && recharge.length === 0 ? t.contre_sans_stock : remplir(t.contre_effet, { pct: nombre(interception.interception_pct) })}</p>
        {#if recharge.length > 0}
          <button class="btn sm" class:plein={chargees === 0} disabled={jeu.occupe} onclick={() => void agir(chargerMagasin(recharge), t.contre_charge)}>{remplir(t.contre_ravitailler, { n: total(recharge) })}</button>
        {/if}
      </section>
    </div>
  </Panneau>
{/if}

<style>
  ul,
  ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .tourelles {
    display: grid;
    grid-template-columns: minmax(190px, 250px) minmax(0, 1fr);
    align-items: center;
    gap: 20px 28px;
  }
  .tourelles.seules {
    grid-template-columns: minmax(0, 1fr);
  }
  .plan {
    width: 100%;
    max-width: 250px;
    justify-self: center;
  }
  .lignes {
    display: grid;
    align-content: center;
  }
  .lignes > li {
    display: grid;
    grid-template-columns: 118px minmax(0, 1fr);
    align-items: center;
    gap: 8px 16px;
    min-height: 84px;
    padding: 8px 10px;
    border-top: 1px solid rgba(120, 190, 255, 0.14);
  }
  .lignes > li:first-child {
    border-top: 0;
  }
  .lignes > li.survolee {
    background: rgba(67, 209, 255, 0.07);
  }
  .lignes > li.fermee {
    display: block;
    min-height: 0;
    font-size: 13px;
    color: #7f97b5;
  }
  .tete {
    display: grid;
    gap: 3px;
    font-size: 13px;
    color: #a9bfd9;
  }
  .tete b {
    font: 700 14px var(--titre);
    color: #e8f3ff;
  }
  .mono {
    font-family: var(--mono);
  }
  .lignes ul {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  .tourelle {
    position: relative;
    display: block;
    width: 108px;
    height: 92px;
    padding: 0;
    overflow: hidden;
    border: 1px solid rgba(67, 209, 255, 0.4);
    background: #04101f;
    color: #e8f3ff;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .tourelle img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .tourelle b {
    position: absolute;
    inset: auto 0 0;
    padding: 16px 7px 5px;
    overflow: hidden;
    background: linear-gradient(transparent, rgba(2, 6, 14, 0.92) 60%);
    font: 400 12px/1.2 var(--corps);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .mot {
    position: absolute;
    inset: 0 0 auto;
    padding: 4px 6px;
    background: rgba(4, 10, 22, 0.88);
    font-size: 12px;
    color: #c9dbef;
  }
  .mot.seule {
    color: #ffcf7a;
  }
  .tourelle.vide {
    border-color: #ff8a3c;
  }
  .tourelle.vide .mot {
    background: #ff8a3c;
    color: #1b0c02;
  }
  .tourelle.court {
    border-color: #ffcf5a;
  }
  .tourelle.court .mot {
    color: #ffcf5a;
  }
  .tourelle.monte,
  .tourelle.demonte {
    border-style: dashed;
  }
  .tourelle.monte img,
  .tourelle.demonte img {
    opacity: 0.45;
  }
  .tourelle:hover,
  .choisie.tourelle,
  .pieces button:hover,
  .pieces .choisie {
    border-color: #43d1ff;
    box-shadow: 0 0 14px rgba(67, 209, 255, 0.35);
  }
  /* D1551 : le module, sur la même ligne mais derrière un trait : il ne se prend pas pour une tourelle. */
  .a-part {
    flex: 0 1 270px;
    padding-left: 12px;
    border-left: 1px solid rgba(255, 181, 71, 0.45);
  }
  .module {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    min-height: 64px;
    padding: 5px;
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
    width: 54px;
    height: 54px;
    object-fit: cover;
  }
  .module.inutile img {
    opacity: 0.45;
  }
  .module span {
    display: grid;
    gap: 2px;
    min-width: 0;
  }
  .module b {
    font: 600 13px/1.2 var(--corps);
    color: #ffcf7a;
  }
  .module small {
    font-size: 12px;
    line-height: 1.3;
    color: #c9dbef;
  }
  .note {
    font-size: 13px;
    color: #8fb0d3;
  }
  .protections {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 14px;
  }
  .protections section {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 14px 16px;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: rgba(4, 10, 22, 0.7);
  }
  .protections .actif {
    border-color: rgba(95, 224, 160, 0.5);
    background: radial-gradient(ellipse at 50% 0%, rgba(95, 224, 160, 0.13), rgba(4, 10, 22, 0.8) 70%);
  }
  .protections header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  h4 {
    margin: 0;
    font: 700 15px var(--titre);
    color: #e8f3ff;
  }
  .protections .btn {
    align-self: start;
    min-height: 40px;
  }
  .charge {
    display: grid;
    grid-template-columns: 1fr auto;
    align-items: baseline;
    gap: 8px;
  }
  .charge b {
    font: 24px/1 var(--mono);
    color: #a9bfd9;
  }
  .charge.pret b {
    color: #5fe0a0;
  }
  .charge > .mono {
    font-size: 14px;
    color: #ffb547;
  }
  .jauge {
    grid-column: 1 / -1;
    height: 8px;
    background: rgba(120, 190, 255, 0.15);
  }
  .jauge span {
    display: block;
    height: 100%;
    background: #6f88ad;
  }
  .pret .jauge span {
    background: #5fe0a0;
  }
  .pieces {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .pieces button {
    display: flex;
    align-items: center;
    gap: 8px;
    max-width: 210px;
    padding: 5px 10px 5px 5px;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: rgba(4, 10, 22, 0.9);
    color: #e8f3ff;
    font: 13px/1.25 var(--corps);
    text-align: left;
    cursor: pointer;
  }
  .wa {
    font-size: 13px;
    color: #ffcf7a;
  }
  /* M10 (D1432) : la zone touchée fait 44 px, le dessin ne grossit pas. */
  .interrupteur-btn {
    display: grid;
    place-items: center end;
    min-width: 56px;
    min-height: 44px;
    padding: 0;
    border: 0;
    background: none;
    cursor: pointer;
  }
  .interrupteur-btn:disabled {
    cursor: default;
    opacity: 0.6;
  }
  .interrupteur {
    position: relative;
    width: 48px;
    height: 26px;
    border-radius: 13px;
    background: rgba(120, 190, 255, 0.18);
  }
  .interrupteur span {
    position: absolute;
    top: 4px;
    left: 4px;
    width: 18px;
    height: 18px;
    border-radius: 50%;
    background: #6f88ad;
    transition: left 0.15s;
  }
  [aria-pressed='true'] .interrupteur {
    background: rgba(95, 224, 160, 0.35);
  }
  [aria-pressed='true'] .interrupteur span {
    left: 26px;
    background: #5fe0a0;
  }
  @container (max-width: 699.98px) {
    .tourelles,
    .protections {
      grid-template-columns: minmax(0, 1fr);
    }
    .plan {
      max-width: 260px;
    }
    .lignes > li {
      grid-template-columns: minmax(0, 1fr);
      padding: 10px 0;
    }
    .tete {
      grid-template-columns: auto 1fr auto;
      align-items: baseline;
      gap: 10px;
    }
    .a-part {
      flex-basis: 100%;
      padding-left: 0;
      border-left: 0;
    }
  }
</style>
