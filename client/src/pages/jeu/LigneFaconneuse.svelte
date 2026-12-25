<script lang="ts">
  // D1124 : l'onglet « Ligne N » de la Façonneuse (maquette de l'atelier v27, D342) : ce que donne la ligne sauvegardée,
  // « Configurer la ligne » (le montage, dans un cadre plein écran), puis « Produire » avec la dernière sauvegarde.
  import { agir, jeu, nomObjet } from '../../lib/base.svelte';
  import { dansBatiment, resteCommande } from '../../lib/batiments';
  import {
    cleCommandeLigne,
    cpuLigne,
    debrisParCoulee,
    enParallele,
    ligneEnMarche,
    ligneSauvee,
    nomPieces,
    piecesParCoulee,
    PREFIXE,
    tempsCoulee,
  } from '../../lib/faconneuse';
  import { duree, nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Panneau from './circuit/Panneau.svelte';
  import MontageFaconneuse from './MontageFaconneuse.svelte';

  let { vue, seule }: { vue: VueBase; seule: number } = $props();

  const t = textes.jeu.faconneuse;
  const catalogue = jeu.catalogue!;
  const metaux: Record<string, string> = t.metaux_de;

  const l = $derived(ligneSauvee(vue, seule));
  // Une commande finie (plus rien à produire) n'est plus « en production ».
  const marche = $derived(
    ligneEnMarche(vue) === seule && !(vue.etat.faconneuse.quantite && resteCommande(vue, 'faconneuse') <= 1e-9),
  );
  // D1183 : elle tourne en même temps que la principale ; la principale est prise par autre chose.
  const parallele = $derived(enParallele(vue, seule));
  // En production seulement si elle produit : une ligne lancée sans lingots ou sans courant est à l'arrêt, et dit pourquoi.
  const machine = $derived(marche ? vue.bilan.machines.faconneuse : vue.bilan.lignes_paralleles.find((x) => x.recette === `${PREFIXE}${seule}`)?.machine);
  const produit = $derived((marche || parallele) && (machine?.debit_h ?? 0) > 1e-9);
  const freins: Record<string, string> = textes.jeu.freins;
  const etat = $derived(produit ? (parallele ? t.en_parallele : t.en_production) : t.a_l_arret);
  const occupee = $derived(
    !!vue.etat.faconneuse.recette && !marche && !(vue.etat.faconneuse.quantite && resteCommande(vue, 'faconneuse') <= 1e-9),
  );
  const resteParallele = $derived(vue.etat.entrepot[cleCommandeLigne(seule)] ?? 0);
  const quantiteParallele = $derived(
    (vue.etat.faconneuse_paralleles ?? []).find((x) => x.recette === `${PREFIXE}${seule}`)?.quantite,
  );
  const parCoulee = $derived(l ? piecesParCoulee(l) : 0);
  const temps = $derived(l ? tempsCoulee(catalogue, vue, l) : null);
  // D1144 : la coulée du moule de la ligne (le lingot, ou « coulee_disque_fer »…), comme le moteur.
  const lingot = $derived(
    l ? (l.montage.moule === 'lingot' ? `lingot_${l.montage.metal}` : `coulee_${l.montage.moule}_${l.montage.metal}`) : '',
  );
  const lingots = $derived(l ? Math.floor(dansBatiment(vue, 'faconneuse', lingot) + 1e-9) : 0);
  let voulu = $state(24);
  const n = $derived(Math.max(0, Math.min(lingots, Math.floor(voulu || 0))));
  const reste = $derived(resteCommande(vue, 'faconneuse'));
  let montage = $state(false);

  const nb = (x: number) => nombre(x, x % 1 ? 1 : 0);
  /** D1148 (maquette de l'atelier) : la miniature du plan sauvegardé, à gauche de l'onglet de la ligne. */
  const familleDe = (k: string) => catalogue.faconneuse_lignes.machine.find((m) => m.id === k)?.famille ?? '';
  const COULEURS: Record<string, string> = { tapis: '#2f7fd8', poubelle: '#6f86a3' };
  /** Les facteurs du temps, avec leurs décimales (1,05 ; 0,995). */
  const fin = (x: number, d: number) => x.toLocaleString('fr-FR', { minimumFractionDigits: d, maximumFractionDigits: d });

  function produire() {
    if (!l || n <= 0) return;
    const pieces = Math.max(1, Math.floor(n * parCoulee + 1e-9));
    const nom = nomPieces(catalogue, l.montage.piece).toLowerCase();
    // D1183 : la principale est prise : celle-ci tourne en même temps.
    if (occupee) {
      void agir(
        { type: 'faire_tourner_ligne', ligne: seule, marche: true, quantite: pieces },
        remplir(t.lance_parallele, { n: seule + 1, q: pieces, nom }),
      );
      return;
    }
    void agir(
      { type: 'choisir_recette', batiment: 'faconneuse', recette: `${PREFIXE}${seule}`, quantite: pieces },
      remplir(t.lance, { n: seule + 1, q: pieces, nom: nomPieces(catalogue, l.montage.piece).toLowerCase() }),
    );
  }
  function arreter() {
    if (parallele) {
      void agir({ type: 'faire_tourner_ligne', ligne: seule, marche: false }, t.arrete);
      return;
    }
    void agir({ type: 'choisir_recette', batiment: 'faconneuse' }, t.arrete);
  }
</script>

<Panneau
  titre={remplir(t.titre_ligne, { n: seule + 1 })}
  droite={l ? remplir(t.produit, { piece: nomPieces(catalogue, l.montage.piece), metal: metaux[l.montage.metal] ?? l.montage.metal }) : ''}
  badge={marche || parallele ? etat : l ? t.prete : t.a_configurer_court}
  ton={produit ? 'vert' : marche || parallele || !l ? 'orange' : 'neutre'}
>
  <div class="avec-plan">
  {#if l}
    {@const p = l.montage.plan}
    <svg class="mini" viewBox="-0.5 -0.5 {p.largeur + 1} {p.hauteur + 1}" role="img" aria-label={t.plan_mini}>
      {#each Array.from({ length: p.largeur * p.hauteur }, (_, i) => i) as i (i)}
        <rect x={i % p.largeur + 0.04} y={Math.floor(i / p.largeur) + 0.04} width="0.92" height="0.92" class="case" />
      {/each}
      {#each p.grille as c (c.x + ',' + c.y)}
        <rect x={c.x + 0.08} y={c.y + 0.08} width="0.84" height="0.84" rx="0.12" fill={COULEURS[familleDe(c.k)] ?? '#e0a23a'} opacity={c.de ? 0.7 : 1} />
      {/each}
      <rect x={p.entree.x + 0.2} y={p.entree.y + 0.2} width="0.6" height="0.6" class="entree" />
      <rect x={p.sortie.x + 0.2} y={p.sortie.y + 0.2} width="0.6" height="0.6" class="sortie" />
    </svg>
  {/if}
  <div class="ligne">
    {#if l && temps}
      <div class="chiffres">
        <div>
          <span class="k">{t.par_lingot}</span>
          <b>{remplir(l.mesures.perte > 0 ? t.par_lingot_v : t.rien_perdu, { n: nb(parCoulee), pieces: nomPieces(catalogue, l.montage.piece).toLowerCase(), p: nombre(l.mesures.perte * 100) })}</b>
        </div>
        <div>
          <span class="k">{t.temps}</span>
          <b>{remplir(t.temps_v, { s: nombre(temps.s, 1) })}</b>
          <small>{remplir(t.temps_f, { base: nombre(temps.base), surface: fin(temps.surface, 2), cases: l.mesures.cases, niveau: fin(temps.niveau, 3) })}</small>
        </div>
        <div>
          <span class="k">{t.puissance}</span>
          <b>{remplir(t.puissance_v, { mw: nombre(l.mesures.mw, 1) })}</b>
        </div>
        <div>
          <span class="k">{t.cpu}</span>
          <b>{remplir(t.cpu_v, { n: cpuLigne(catalogue, l) })}</b>
        </div>
      </div>
    {:else}
      <p class="vide">{t.vide}</p>
    {/if}

    <button class="btn" class:plein={!l} disabled={jeu.occupe} onclick={() => (montage = true)}>{t.configurer}</button>

    {#if l && temps}
      <div class="prod">
        {#if marche || parallele}
          <p class="en-cours">
            <b>{etat}</b>
            · {parallele
              ? quantiteParallele
                ? remplir(t.reste, { n: nombre(Math.ceil(resteParallele - 1e-9)) })
                : t.sans_fin
              : vue.etat.faconneuse.quantite
                ? remplir(t.reste, { n: nombre(Math.ceil(reste - 1e-9)) })
                : t.sans_fin}{#if !produit && machine?.frein}<span class="wa">&nbsp;· {freins[machine.frein] ?? machine.frein}</span>{/if}
          </p>
          <button class="btn sm ghost" disabled={jeu.occupe} onclick={arreter}>{t.arreter}</button>
        {:else}
          <div class="qte">
            <span class="k">{t.lingots}</span>
            <button class="pas" aria-label={t.moins} onclick={() => (voulu = Math.max(0, n - 1))}>−</button>
            <b>{n}</b>
            <button class="pas" aria-label={t.plus} onclick={() => (voulu = Math.min(lingots, n + 1))}>+</button>
            <button class="pas max" onclick={() => (voulu = lingots)}>{remplir(t.max, { n: lingots })}</button>
          </div>
          {#if n > 0}
            <div class="res">
              <div>
                <span class="k">{t.resultat}</span>
                <b>{remplir(t.resultat_v, { q: nb(Math.floor(n * parCoulee + 1e-9)), nom: nomPieces(catalogue, l.montage.piece).toLowerCase(), debris: nombre(n * debrisParCoulee(catalogue, l), 1), metal: metaux[l.montage.metal] ?? l.montage.metal })}</b>
              </div>
              <div><span class="k">{t.duree}</span><b>{duree(n * temps.s)}</b></div>
              <div><span class="k">{t.prend}</span><b>{remplir(t.prend_v, { n, nom: nomObjet(lingot).toLowerCase() })}</b></div>
            </div>
            <p class="note">{remplir(t.garde_fou, { cubes: n * catalogue.faconneuse_lignes.cubes_coulee, perdus: Math.round(n * debrisParCoulee(catalogue, l) * catalogue.faconneuse_lignes.cubes_coulee) })}</p>
          {:else}
            <p class="note wa">{remplir(t.pas_de_lingots, { nom: nomObjet(lingot).toLowerCase() })}</p>
          {/if}
          {#if occupee}<p class="note">{remplir(t.autre, { cpu: cpuLigne(catalogue, l), mw: nombre(l.mesures.mw, 1) })}</p>{/if}
          <button class="btn plein" disabled={jeu.occupe || n <= 0} onclick={produire}>{occupee ? t.produire_parallele : t.produire}</button>
        {/if}
      </div>
    {/if}
  </div>
  </div>
</Panneau>

{#if montage}<MontageFaconneuse {vue} ligne={seule} fermer={() => (montage = false)} />{/if}

<style>
  .avec-plan {
    display: flex;
    gap: 18px;
    align-items: flex-start;
  }
  .mini {
    flex: none;
    width: 240px;
    max-height: 240px;
    background: rgba(4, 10, 22, 0.7);
    border: 1px solid rgba(120, 190, 255, 0.16);
  }
  .mini .case {
    fill: rgba(120, 190, 255, 0.06);
  }
  .mini .entree {
    fill: none;
    stroke: #5fe0a0;
    stroke-width: 0.12;
  }
  .mini .sortie {
    fill: none;
    stroke: #43d1ff;
    stroke-width: 0.12;
  }
  .ligne {
    display: flex;
    flex-direction: column;
    gap: 14px;
    max-width: 760px;
  }
  .chiffres {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 12px;
  }
  .chiffres div,
  .res div {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  .k {
    font: 600 11px var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: #8fa6c2;
  }
  b {
    color: #e8f3ff;
  }
  small {
    color: #8fa6c2;
    font-size: 12px;
  }
  .vide,
  .note {
    color: #8fa6c2;
    font-size: 13px;
    margin: 0;
  }
  .note.wa {
    color: #ffb547;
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
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 12px;
  }
  .en-cours {
    margin: 0;
    color: #5fe0a0;
  }
  /* M2 (D1432) : au téléphone, le plan au-dessus, les réglages dessous, des boutons au doigt. */
  :global(.fd.etroit) .avec-plan {
    flex-direction: column;
    align-items: stretch;
  }
  :global(.fd.etroit) .mini {
    width: 100%;
  }
  :global(.fd.etroit) .ligne {
    min-width: 0;
  }
  :global(.fd.etroit) .chiffres,
  :global(.fd.etroit) .res {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
  :global(.fd.etroit) .qte {
    flex-wrap: wrap;
  }
  :global(.fd.etroit) .qte .k {
    flex: 1 1 100%;
  }
  :global(.fd.etroit) .pas {
    min-width: 44px;
    height: 44px;
  }
  :global(.fd.etroit) .ligne .btn {
    min-height: 44px;
  }
  :global(.fd.etroit) .k {
    font-size: 12px;
  }
</style>
