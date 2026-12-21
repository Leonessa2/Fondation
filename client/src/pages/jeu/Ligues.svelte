<script lang="ts">
  // La Chambre de Commerce : les cinq ligues (D944 : Logistic) (maquette « Ligues », BIBLE §10, D24, D584). À gauche
  // les ligues, à droite celle qu'on regarde : ses avantages (ceux qui comptent déjà sont « actifs »),
  // ses cadeaux d'adhésion (une fois par compte), sa compagnie réservée, et le bouton pour adhérer.
  import { agir, jeu, libelleQuantite } from '../../lib/base.svelte';
  import { duree, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { Ligue } from '../../types/Ligue';
  import type { VueBase } from '../../types/VueBase';
  import { echeance } from './institutions';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.ligues;
  type Texte = {
    nom: string;
    devise: string;
    compagnie: string;
    compagnie_note: string;
    avantages: string[][];
  };
  const liste = t.liste as Record<Ligue, Texte>;
  const ORDRE: Ligue[] = ['raider', 'trader', 'worker', 'logistic', 'support'];
  /** Couleurs de la maquette : le trait et le texte de chaque ligue. */
  const COULEURS: Record<Ligue, { c: string; tc: string }> = {
    raider: { c: '#e5484d', tc: '#ff8a8d' },
    trader: { c: '#3d8bff', tc: '#7fb2ff' },
    worker: { c: '#f0b429', tc: '#f0b429' },
    support: { c: '#3fbf6f', tc: '#5fe0a0' },
    logistic: { c: '#9d6bff', tc: '#c4a6ff' },
  };
  const regles = jeu.catalogue!.ligues;

  const mienne = $derived(vue.etat.ligue ?? null);
  let regardee = $state<Ligue | null>(null);
  const choisie = $derived<Ligue>(regardee ?? mienne ?? 'trader');
  const fiche = $derived(regles.ligue.find((l) => l.id === choisie) ?? null);
  const texte = $derived(liste[choisie]);
  const couleur = $derived(COULEURS[choisie]);
  /** Les avantages déjà appliqués par le moteur : leur ligne est « active ». */
  function actif(ligue: Ligue, rang: number): boolean {
    const f = regles.ligue.find((l) => l.id === ligue);
    if (f === undefined) return false;
    // D944 à D946 : le lien des Superviseurs, le train, la bourse de fret et le ravitaillement du front.
    if (ligue === 'logistic') return rang <= 3;
    // Les avantages appliqués sont en tête de liste : frais de port, débit, butin ; puis le délai du Raider (D690).
    if (rang === 0) return f.frais_port_pct > 0 || f.debit_pct > 0 || f.butin_pct > 0;
    return rang === 1 && f.delai_raid_pct > 0;
  }
  /** D1432 (A14) : les avantages qui comptent déjà d'abord ; leur rang d'origine dit s'ils sont actifs. */
  const avantages = $derived(
    texte.avantages.map((a, rang) => ({ a, on: actif(choisie, rang) })).sort((x, y) => Number(y.on) - Number(x.on)),
  );
  const recus = $derived(vue.etat.cadeaux_ligue ?? []);
  const attente = $derived(
    mienne === null ? 0 : Math.max(0, vue.etat.ligue_depuis + regles.changement_jours * 86_400 - vue.maintenant),
  );
  /** Les ligues s'ouvrent à la moitié du jeu : Commandement au niveau voulu (D614). PROVISOIRE (D750) : la maquette
   * dit « Rang 25 requis » (le rang = le niveau du joueur, gagné avec les chapitres) ; le moteur compte encore le
   * niveau du Commandement, le seuil affiché est le sien. */
  const tropTot = $derived((vue.etat.batiments.commandement?.niveau ?? 0) < regles.niveau_commandement);
  /** D1146 : la ligue d'un bâtiment, celle de l'article de son kit (comme le moteur, `sommeil::ligue_du_batiment`). */
  function ligueDu(id: string): Ligue | null {
    const objet = jeu.catalogue!.batiments.batiment.find((b) => b.id === id)?.objet;
    return (objet && jeu.catalogue!.metropole.article.find((a) => a.objet === objet && a.ligue != null)?.ligue) || null;
  }
  const nomBat = (id: string) => (textes.jeu.batiments as Record<string, { nom: string }>)[id]?.nom ?? id;
  /** Ce que le changement ferait : les bâtiments qui s'endorment, ceux qui se réveillent. */
  const endormis = $derived(vue.etat.installes.filter((b) => { const l = ligueDu(b); return l !== null && l !== choisie; }));
  const reveilles = $derived((vue.etat.en_sommeil ?? []).filter((b) => ligueDu(b) === choisie));
  /** D1146 : un avertissement à accepter avant de changer de ligue. */
  let avertir = $state(false);
  let accepte = $state(false);
  function adherer() {
    if (!avertir) {
      avertir = true;
      accepte = false;
      return;
    }
    avertir = false;
    void agir({ type: 'rejoindre_ligue', ligue: choisie }, remplir(t.fait, { nom: texte.nom }));
  }
</script>

<div class="ligues">
  <section class="cartes" aria-label={t.titre}>
    <p class="intro">{t.intro}</p>
    {#each ORDRE as id (id)}
      {@const c = COULEURS[id]}
      <button
        class="carte"
        class:on={choisie === id}
        style:--c={c.c}
        style:--tc={c.tc}
        aria-pressed={choisie === id}
        onclick={() => {
          regardee = id;
          avertir = false;
        }}
      >
        <span class="nom">{liste[id].nom}</span>
        {#if mienne === id}<span class="mienne">{t.ma_ligue}</span>{/if}
        <span class="devise">{liste[id].devise}</span>
      </button>
    {/each}
  </section>

  <section class="detail" style:--c={couleur.c} style:--tc={couleur.tc} aria-label={texte.nom}>
    <header>
      <h2>{texte.nom}</h2>
      <p>{texte.devise}</p>
      {#if mienne === choisie}
        <span class="badge">{remplir(t.membre_depuis, { temps: duree(Math.max(0, vue.maintenant - vue.etat.ligue_depuis)) })}</span>
      {/if}
    </header>

    <div class="bloc">
      <h3>{t.avantages}</h3>
      <ul class="avantages">
        {#each avantages as { a: [titre, detail, valeur], on } (titre)}
          <li class:on>
            <span class="quoi"><b>{titre}</b><span>{detail}</span></span>
            <span class="valeur">{valeur}</span>
            <span class="etat">{on ? t.actif : t.bientot}</span>
          </li>
        {/each}
      </ul>
    </div>

    <div class="bloc deux">
      <div>
        <h3>{t.offert}</h3>
        {#if (fiche?.cadeaux ?? []).length === 0}
          <p class="note">{t.rien_offert}</p>
        {:else}
          <ul class="cadeaux">
            {#each fiche?.cadeaux ?? [] as c (c.objet)}
              <li>
                <b>{libelleQuantite(c.objet, c.quantite)}</b>
                {#if recus.includes(choisie)}<span class="recu">{t.deja_recu}</span>{/if}
              </li>
            {/each}
          </ul>
        {/if}
        <p class="note">{t.offert_note}</p>
      </div>
      <div>
        <h3>{t.compagnie}</h3>
        <p class="compagnie"><b>{texte.compagnie}</b><span>{texte.compagnie_note}</span></p>
      </div>
    </div>

    <div class="action">
      <!-- D1432 (A14) : les conditions du changement, à côté du bouton. -->
      <p class="regle">{t.regle}</p>
      {#if mienne === choisie}
        <p><b>{t.votre}</b> · {t.votre_texte}</p>
        <button class="btn desactive" disabled>{t.membre}</button>
      {:else if tropTot}
        <p><b>{remplir(t.adherer, { nom: texte.nom })}</b> · {remplir(t.mi_jeu, { n: regles.niveau_commandement })}</p>
        <button class="btn desactive" disabled>{remplir(t.mi_jeu_bouton, { n: regles.niveau_commandement })}</button>
      {:else}
        <p>
          <b>{remplir(t.adherer, { nom: texte.nom })}</b> ·
          {mienne === null ? t.adherer_texte : remplir(t.quitter_texte, { ancienne: liste[mienne].nom })}
        </p>
        {#if avertir}
          <div class="avertir" role="alertdialog" aria-label={t.avertissement}>
            <b>{t.avertissement}</b>
            {#if endormis.length}
              <p>{remplir(t.endormis, { ancienne: mienne ? liste[mienne].nom : '', liste: endormis.map(nomBat).join(', ') })}</p>
            {/if}
            {#if reveilles.length}<p>{remplir(t.reveilles, { nom: texte.nom, liste: reveilles.map(nomBat).join(', ') })}</p>{/if}
            {#if !endormis.length && !reveilles.length}<p>{t.rien_ne_change}</p>{/if}
            <p>{mienne === null ? t.adherer_texte : remplir(t.quitter_texte, { ancienne: liste[mienne].nom })}</p>
            <label><input type="checkbox" bind:checked={accepte} /> {t.accepte}</label>
            <div class="boutons">
              <button class="btn ghost" onclick={() => (avertir = false)}>{t.annuler}</button>
              <button class="btn plein" class:desactive={!accepte} disabled={jeu.occupe || !accepte} onclick={adherer}>{t.confirmer}</button>
            </div>
          </div>
        {:else}
          <button class="btn plein" class:desactive={attente > 0} disabled={jeu.occupe || attente > 0} onclick={adherer}>
            {attente > 0 ? remplir(t.attendre, { temps: echeance(attente) }) : remplir(t.adherer, { nom: texte.nom })}
          </button>
        {/if}
      {/if}
    </div>
  </section>
</div>

<style>
  /* D1146 : l'avertissement avant de changer de ligue. */
  .avertir {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 12px 14px;
    border: 1px solid #ffb547;
    background: rgba(255, 181, 71, 0.08);
    color: #ffe2b3;
    font-size: 13px;
    line-height: 1.45;
  }
  .avertir b {
    color: #ffb547;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    font-size: 12px;
  }
  .avertir p {
    margin: 0;
  }
  .avertir label {
    display: flex;
    gap: 8px;
    align-items: center;
    color: #e8f3ff;
  }
  .avertir .boutons {
    display: flex;
    gap: 8px;
    justify-content: flex-end;
  }
  .ligues {
    display: grid;
    grid-template-columns: minmax(260px, 340px) minmax(0, 1fr);
    gap: 16px;
    padding: 0 20px;
  }
  .cartes {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .intro,
  .regle {
    margin: 0 0 4px;
    font-size: 13px;
    line-height: 1.45;
    color: #8fb0d3;
  }
  .action .regle {
    flex: 1 1 100%;
    font-size: 13px;
    color: #c9dbef;
  }
  .carte {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 4px 10px;
    padding: 14px 16px;
    border: 1px solid rgba(120, 190, 255, 0.2);
    border-left: 3px solid var(--c);
    background: rgba(4, 10, 22, 0.72);
    color: #e8f3ff;
    text-align: left;
    cursor: pointer;
  }
  .carte.on {
    border-color: var(--c);
    background: linear-gradient(135deg, color-mix(in srgb, var(--c) 22%, transparent), rgba(4, 10, 22, 0.82));
  }
  .carte .nom {
    font: 700 16px var(--titre);
    letter-spacing: 0.16em;
    color: var(--tc);
    text-transform: uppercase;
  }
  .mienne {
    align-self: center;
    padding: 2px 8px;
    border: 1px solid var(--c);
    font: 600 11px var(--corps);
    letter-spacing: 0.06em;
    color: var(--tc);
    text-transform: uppercase;
  }
  .devise {
    grid-column: 1 / -1;
    font-size: 13px;
    color: #8fb0d3;
  }
  .detail {
    display: flex;
    flex-direction: column;
    gap: 14px;
    padding: 18px 20px;
    border: 1px solid color-mix(in srgb, var(--c) 45%, transparent);
    background: rgba(4, 10, 22, 0.82);
  }
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 4px 14px;
  }
  h2 {
    margin: 0;
    font: 700 24px var(--titre);
    letter-spacing: 0.16em;
    color: var(--tc);
    text-transform: uppercase;
  }
  header p {
    margin: 0;
    color: #c9dbef;
  }
  .badge {
    margin-left: auto;
    font-size: 12px;
    color: #8fb0d3;
  }
  h3 {
    margin: 0 0 8px;
    font: 700 12px var(--titre);
    letter-spacing: 0.14em;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  .avantages,
  .cadeaux {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .avantages li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto 64px;
    align-items: center;
    gap: 12px;
    padding: 8px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.1);
  }
  .quoi {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .quoi b {
    font-weight: 600;
    color: #e8f3ff;
  }
  .quoi span {
    font-size: 13px;
    color: #8fb0d3;
  }
  .valeur {
    font: 15px var(--mono);
    color: #c9dbef;
  }
  li.on .valeur {
    color: var(--tc);
  }
  .etat {
    font-size: 12px;
    color: #7d95b8;
    text-align: right;
  }
  li.on .etat {
    color: #5fe0a0;
  }
  .deux {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 18px;
  }
  .cadeaux li {
    display: flex;
    gap: 10px;
    align-items: baseline;
    padding: 4px 0;
    color: #e8f3ff;
  }
  .recu {
    font-size: 12px;
    color: #7d95b8;
  }
  .note {
    margin: 6px 0 0;
    font-size: 12px;
    line-height: 1.45;
    color: #7d95b8;
  }
  .compagnie {
    display: flex;
    flex-direction: column;
    gap: 2px;
    margin: 0;
  }
  .compagnie b {
    font: 700 14px var(--titre);
    letter-spacing: 0.12em;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .compagnie span {
    font-size: 13px;
    color: #8fb0d3;
  }
  .action {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 10px 16px;
    padding-top: 12px;
    border-top: 1px solid rgba(120, 190, 255, 0.14);
  }
  .action p {
    margin: 0;
    font-size: 14px;
    color: #c9dbef;
  }
  .action .btn.plein {
    background: var(--c);
    border-color: var(--c);
  }
  @media (max-width: 900px) {
    .ligues {
      grid-template-columns: 1fr;
      padding: 0 12px;
    }
    .deux {
      grid-template-columns: 1fr;
    }
  }
  @media (max-width: 900px) {
    .mienne {
      font-size: 12px;
    }
  }
</style>
