<script lang="ts">
  // La page d'un bastion du front de l'Essaim (D861), maquette « Front de l'Essaim », planche Bastion : en tête
  // le nom, son rôle et son état ; puis comme un bâtiment, Entrée (le dépôt) → le bastion → Sortie (son effet sur
  // la couvée qu'il tient) ; dessous les colons qui l'ont ravitaillé et les convois en route ; en bas, Livrer.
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
    COULEURS_FRONT,
    enService,
    etatBastion,
    nomBastion,
    ravitaillement,
    regles,
    statutBastion,
    superviseurProche,
    usureH,
  } from '../../lib/front';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import { ui } from '../../lib/interface.svelte';
  import Lien from '../../lib/Lien.svelte';
  import textes from '../../textes/fr.json';
  import type { FrontBastion } from '../../types/FrontBastion';
  import type { VueBase } from '../../types/VueBase';
  import imageBastion from '../../images/front_bastion.jpg';
  import LivrerBastion from './LivrerBastion.svelte';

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
  const reste = 1 - r.intendance_pct / 100;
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
          <b style:color={couleur}>{t.tombe}</b>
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
        {#each [{ objet: 'munitions', titre: t.munitions, q: b.munitions_kg, max: r.munitions_kg, conso: remplir(t.conso_munitions, { q: poids(r.munitions_kg_h * reste) }) }, { objet: 'carburant', titre: t.carburant, q: b.carburant_kg, max: r.carburant_kg, conso: remplir(t.conso_carburant, { q: poids(r.carburant_kg_h * reste) }) }] as s (s.objet)}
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
        <p class="note">{remplir(t.intendance, { pct: r.intendance_pct })}</p>
      </section>
      <span class="fleche" aria-hidden="true"><Icone trace={SIGNES.droite} taille={22} /></span>
      <section class="carte">
        <h2 class="k">{t.le_bastion}</h2>
        <div class="photo"><img src={imageBastion} alt="" /></div>
        <div class="paire"><span>{t.murs}</span><span class="m">{Math.round(b.etat_pct)} %</span></div>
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
        {#if b.tombe_le != null}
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
          <span>{t.usure}</span>
          <span class="m" class:vert={statut === 'ok' && fiche.genre === 'actif'}>
            {statut === 'ok' && fiche.genre === 'actif' ? remplir(t.usure_val, { n: nombre(usureH(), 1) }) : t.usure_aucune}
          </span>
        </div>
        <div class="paire"><span>{remplir(t.sous_seuil, { pct: r.seuil_pct })}</span><span class="m orange">{t.sous_seuil_val}</span></div>
        <div class="paire"><span>{t.sec}</span><span class="m rouge">{remplir(t.sec_val, { pct: r.degats_sec_pct_h })}</span></div>
        <div class="paire"><span>{t.zero}</span><span class="m rouge">{t.zero_val}</span></div>
      </section>
    </div>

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
        {#if !front || front.convois.length === 0}
          <p class="note">{t.convois_vide}</p>
        {:else}
          {#each front.convois as c (`${c.pseudo}-${c.arrivee}`)}
            <div class="paire" class:moi={c.moi}>
              <span>{remplir(t.convoi, { pseudo: c.moi ? remplir(t.toi, { pseudo: c.pseudo }) : c.pseudo, poids: poids(c.kg), temps: duree(Math.max(0, c.arrivee - instant)) })}</span>
            </div>
          {/each}
        {/if}
      </section>
    </div>

    <div class="actions">
      <button class="btn" onclick={() => (livrer = true)}><Icone trace={SIGNES.droite} taille={16} />{t.livrer}</button>
      {#if sup}<button class="btn2" onclick={() => (livrer = true)}>{remplir(t.deposer, { n: sup.numero + 1 })}</button>{/if}
    </div>
  </div>
  {#if livrer}<LivrerBastion {vue} {numero} fermer={() => (livrer = false)} />{/if}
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
