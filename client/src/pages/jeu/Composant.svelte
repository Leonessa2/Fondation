<script lang="ts">
  // La vue Composant sur PC (maquette « Base · vue Composant ») : bannière du bâtiment ouvert,
  // sélecteur de bâtiments par famille, contenu, puis l'inventaire en bas.
  import { jeu } from '../../lib/base.svelte';
  import { alertes, couleurEtat, nomFamille, parFamille, portraits, TEINTES } from '../../lib/batiments';
  import { CHEMIN_RESUME, cheminBatiment } from '../../lib/ecrans';
  import { nombre, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { BATIMENTS, SIGNES } from '../../lib/icones';
  import { BANNIERES, IMAGES } from '../../lib/images';
  import Lien from '../../lib/Lien.svelte';
  import { batimentCache, batimentVise, pret, statutDebut, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { VueBase } from '../../types/VueBase';
  import Cases from './Cases.svelte';
  import Centrale from './Centrale.svelte';
  import Chargement from './Chargement.svelte';
  import Stockage from './Stockage.svelte';
  import ActionDebut from './ActionDebut.svelte';
  import Debut from './Debut.svelte';
  import Defense from './Defense.svelte';
  import Hangar from './Hangar.svelte';
  import Inventaire from './Inventaire.svelte';
  import Maintenance from './Maintenance.svelte';
  import Operateur from './Operateur.svelte';
  import Raffinage from './Raffinage.svelte';
  import Reglage from './Reglage.svelte';
  import Resume from './Resume.svelte';
  import Travaux from './Travaux.svelte';

  let { vue, batiment }: { vue: VueBase; batiment: IdBatiment | null } = $props();

  const t = textes.jeu.composant;
  const planetes: Record<string, string> = textes.jeu.planetes;

  // Prise en main (D529) : pages allégées, et le bâtiment que l'IA montre clignote.
  const debut = $derived(vue.etat.tutoriel < TUTO.LIBRE);
  const etape = $derived(vue.etat.tutoriel);
  const vise = $derived(pret() ? batimentVise(etape) : null);
  // Un bâtiment n'apparaît qu'au message où l'IA l'annonce (D531).
  const cache = $derived(debut ? batimentCache(etape) : null);
  const liste = $derived(portraits(vue, jeu.catalogue!).filter((p) => p.id !== cache));
  const groupes = $derived(parFamille(liste));
  const ouvert = $derived(batiment === null ? null : (liste.find((p) => p.id === batiment) ?? null));
  const eteint = $derived(debut && ouvert !== null ? statutDebut(etape, ouvert.id) : null);
  const aFaire = $derived(alertes(vue));
  const image = $derived(ouvert === null ? IMAGES.base : BANNIERES[ouvert.id]);
  const etatBase = $derived(vue.bilan.etat_base_pct);
  const teinte = $derived(
    ouvert !== null
      ? TEINTES[ouvert.statut]
      : TEINTES[aFaire.some((a) => a.grave) ? 'danger' : aFaire.length > 0 ? 'attention' : 'ok'],
  );
</script>

<section class="detail">
  <div class="defile">
    <div class="hero" class:sans-image={image === undefined}>
      {#if image}
        <img src={image} alt="" />
      {:else if ouvert}
        <span class="grand-picto">
          <Icone trace={BATIMENTS[ouvert.id].trace} couleur={BATIMENTS[ouvert.id].couleur} taille={150} />
        </span>
      {/if}
      <div class="ombre"></div>

      <div class="haut">
        {#if ouvert && !debut}
          <Lien vers={CHEMIN_RESUME} classe="jeton">
            <Icone trace={SIGNES.gauche} taille={14} />
            {jeu.nom}
            <span class="pct" style:color={couleurEtat(etatBase)}>
              {remplir(t.etat_pct, { n: nombre(etatBase) })}
            </span>
          </Lien>
          <span class="jeton mono">{remplir(t.batiment_pct, { n: nombre(ouvert.etat) })}</span>
        {/if}
      </div>

      <div class="milieu">
        <div class="identite">
          {#if ouvert}
            <p class="famille">{nomFamille(ouvert.famille)}</p>
            <h2>
              <Icone trace={BATIMENTS[ouvert.id].trace} couleur={BATIMENTS[ouvert.id].couleur} taille={30} />
              {ouvert.nom}
              <span class="niv">{remplir(t.niv, { n: ouvert.niveau })}</span>
            </h2>
            <p class="statut" style:color={eteint ? (eteint.ok ? '#5fe0a0' : TEINTES.attention.texte) : teinte.texte}>
              <span class="point" style:background={eteint ? (eteint.ok ? '#5fe0a0' : TEINTES.attention.point) : teinte.point}></span>
              {eteint?.texte ?? ouvert.texte}
            </p>
          {:else}
            <p class="famille">{remplir(t.base_sur, { planete: planetes[jeu.planete] ?? jeu.planete })}</p>
            <h2>{jeu.nom}</h2>
            <p class="statut" style:color={teinte.texte}>
              <span class="point" style:background={teinte.point}></span>
              {aFaire.length === 0
                ? t.rien_a_signaler
                : aFaire.length === 1
                  ? t.une_alerte
                  : remplir(t.alertes, { n: aFaire.length })}
            </p>
          {/if}
        </div>

        <div class="chiffre">
          {#if debut}
            <!-- Pas de chiffres tant que la base n'est pas remise en route. -->
          {:else if ouvert}
            <p>
              <span class="valeur">{ouvert.chiffre}</span>
              <span class="unite">{ouvert.unite}</span>
            </p>
            <p class="pied">{ouvert.pied}</p>
          {:else}
            <p>
              <span class="valeur" style:color={couleurEtat(etatBase)}>{nombre(etatBase)}</span>
              <span class="unite">%</span>
            </p>
            <p class="pied">{t.etat_base}</p>
          {/if}
        </div>

        <!-- En bas à droite de la bannière : « Retaper », ou pendant la prise en main le bouton de remise en route. -->
        {#if ouvert && debut && !(etape === TUTO.RETAPER && ouvert.id === 'foreuse')}
          <ActionDebut {vue} batiment={ouvert.id} />
        {:else if ouvert}
          <Travaux fiche={ouvert.fiche} vise={etape === TUTO.RETAPER && pret() && ouvert.id === batimentVise(etape)} />
        {/if}
      </div>
    </div>

    <nav class="familles" aria-label={t.batiments}>
      {#each groupes as groupe (groupe.famille)}
        <div class="groupe">
          <p>{groupe.nom}</p>
          <div class="tuiles">
            {#each groupe.batiments as p (p.id)}
              <Lien
                vers={cheminBatiment(p.id === batiment && !debut ? null : p.id)}
                classe={`tuile${p.id === batiment ? ' choisie' : ''}${p.id === vise && p.id !== batiment ? ' clignote' : ''}`}
              >
                {#if BANNIERES[p.id]}
                  <img class="photo" src={BANNIERES[p.id]} alt="" />
                  <span class="pastille">
                    <Icone trace={BATIMENTS[p.id].trace} couleur={BATIMENTS[p.id].couleur} taille={13} />
                  </span>
                {:else}
                  <Icone
                    trace={BATIMENTS[p.id].trace}
                    couleur={p.id === batiment ? '#fff' : BATIMENTS[p.id].couleur}
                    taille={24}
                  />
                {/if}
                {#if p.statut === 'attention' || p.statut === 'danger'}
                  <span class="alerte" style:background={TEINTES[p.statut].point}></span>
                {/if}
                <span class="hors-ecran">{p.nom}</span>
              </Lien>
            {/each}
          </div>
        </div>
      {/each}
    </nav>

    <div class="contenu">
      {#if ouvert === null}
        <Resume {vue} />
      {:else if debut}
        <Debut {vue} batiment={ouvert.id} />
      {:else if ouvert.id === 'centrale'}
        <Centrale {vue} />
      {:else}
        <!-- L'état du bâtiment d'abord : c'est l'information la plus importante (D526). -->
        <p class="usage">
          <span class="lab">{textes.jeu.reglage.etat_batiment}</span>
          <span class="fil">
            <span style:width="{Math.min(100, ouvert.etat)}%" style:background={couleurEtat(ouvert.etat)}></span>
          </span>
          <span class="mono" style:color={couleurEtat(ouvert.etat)}>{nombre(ouvert.etat)} %</span>
        </p>
        {#if ouvert.usage !== null && ouvert.id !== 'entrepot'}
          <p class="usage">
            <span class="lab">{ouvert.libelleUsage}</span>
            <span class="fil">
              <span
                style:width="{Math.min(100, ouvert.usage)}%"
                style:background={ouvert.usage > 100 ? '#ff6b6b' : TEINTES[ouvert.statut === 'ok' ? 'travail' : ouvert.statut].point}
              ></span>
            </span>
            <span class="mono">{nombre(ouvert.usage)} %</span>
          </p>
        {/if}
        {#if ouvert.id !== 'entrepot'}<Stockage {vue} batiment={ouvert.id} />{/if}
        {#if ouvert.id === 'commandement'}<Operateur {vue} />{/if}
        <Cases {vue} batiment={ouvert.id} />
        {#if ouvert.id === 'commandement'}<Maintenance {vue} />{/if}
        {#if ouvert.id === 'spatioport'}<Hangar {vue} />{/if}
        {#if ouvert.id === 'quai'}<Chargement {vue} />{/if}
        {#if ouvert.id === 'perimetre'}<Defense {vue} />{/if}
        {#if ouvert.id === 'raffinerie'}<Raffinage />{/if}
        {#if ouvert.id === 'entrepot'}
          <Inventaire {vue} batiment={ouvert.id} grand />
        {/if}
        <Reglage {vue} portrait={ouvert} />
      {/if}
    </div>
  </div>

  {#if debut ? (batiment === 'foreuse' && etape >= TUTO.POSER_ROBOTS) || (batiment === 'commandement' && etape >= TUTO.AFFECTER_MAINTENANCE) || (batiment === 'perimetre' && etape >= TUTO.POSER_TOURELLES) || batiment === 'raffinerie' : batiment !== null && batiment !== 'entrepot'}
    <Inventaire {vue} {batiment} />
  {/if}
</section>

<style>
  .detail {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    background: rgba(4, 10, 22, 0.78);
    backdrop-filter: blur(12px);
    border: 1px solid rgba(120, 190, 255, 0.16);
    border-bottom: 0;
  }
  .defile {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    overscroll-behavior: contain;
  }
  .hors-ecran {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  /* --- Bannière ------------------------------------------------------------------------------ */
  .hero {
    position: relative;
    min-height: 300px;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    overflow: hidden;
  }
  @media (max-height: 860px) {
    .hero {
      min-height: 230px;
    }
  }
  @media (max-height: 700px) {
    .hero {
      min-height: 180px;
    }
  }
  .hero > img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .hero.sans-image {
    background: radial-gradient(ellipse at 80% 40%, rgba(67, 209, 255, 0.12), transparent 60%);
  }
  .grand-picto {
    position: absolute;
    right: 6%;
    top: 50%;
    transform: translateY(-50%);
    opacity: 0.45;
  }
  .ombre {
    position: absolute;
    inset: 0;
    background:
      linear-gradient(90deg, rgba(4, 10, 22, 0.95) 0%, rgba(4, 10, 22, 0.6) 45%, rgba(4, 10, 22, 0.15) 75%),
      linear-gradient(0deg, rgba(4, 10, 22, 0.95), transparent 60%);
  }
  .haut {
    position: relative;
    display: flex;
    justify-content: space-between;
    gap: 10px;
    min-height: 28px;
    padding: 12px 14px 0;
  }
  .haut :global(.jeton),
  .jeton {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    height: 28px;
    padding: 0 10px;
    background: rgba(0, 0, 0, 0.6);
    border: 1px solid rgba(120, 190, 255, 0.2);
    color: #e8f3ff;
    font: 700 11px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
    white-space: nowrap;
  }
  .haut :global(a.jeton:hover) {
    border-color: #43d1ff;
  }
  .jeton.mono {
    background: rgba(0, 0, 0, 0.7);
    font: 12px var(--mono);
    letter-spacing: 1px;
  }
  .milieu {
    position: relative;
    display: flex;
    align-items: flex-end;
    flex-wrap: wrap;
    gap: 14px 20px;
    padding: 14px 20px 12px;
  }
  .identite {
    flex: 1 1 320px;
    min-width: 0;
  }
  .famille {
    font: 600 11px var(--titre);
    letter-spacing: 3px;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  h2 {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px 12px;
    margin-top: 4px;
    font-size: 34px;
    line-height: 1;
    letter-spacing: 5px;
  }
  .niv {
    font-size: 15px;
    letter-spacing: 2px;
    color: #43d1ff;
  }
  .statut {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 8px;
    font-size: 13px;
  }
  .point {
    flex: none;
    width: 8px;
    height: 8px;
    border-radius: 50%;
  }
  .chiffre {
    text-align: right;
  }
  .valeur {
    font: 34px/1 var(--mono);
    color: #e8f3ff;
  }
  .unite {
    font: 14px var(--mono);
    color: #8fb0d3;
  }
  .pied {
    margin-top: 4px;
    font: 600 11px var(--titre);
    letter-spacing: 2px;
    color: #8fb0d3;
    text-transform: uppercase;
  }

  /* --- Sélecteur de bâtiments ---------------------------------------------------------------- */
  .familles {
    position: sticky;
    top: 0;
    z-index: 3;
    display: flex;
    flex-wrap: wrap;
    gap: 6px 16px;
    padding: 8px 14px 10px;
    background: rgba(2, 6, 14, 0.94);
    border-top: 1px solid rgba(120, 190, 255, 0.12);
    border-bottom: 1px solid rgba(120, 190, 255, 0.12);
  }
  .groupe p {
    margin-bottom: 4px;
    font: 700 9px var(--titre);
    letter-spacing: 2.5px;
    color: #6f88ad;
    text-transform: uppercase;
  }
  .tuiles {
    display: flex;
    gap: 4px;
  }
  .tuiles :global(.tuile) {
    position: relative;
    display: grid;
    place-items: center;
    width: 56px;
    height: 48px;
    overflow: hidden;
    background: rgba(255, 255, 255, 0.03);
    border: 1px solid rgba(120, 190, 255, 0.12);
    transition:
      border-color 0.15s,
      background 0.15s;
  }
  .tuiles :global(.tuile:hover) {
    border-color: rgba(67, 209, 255, 0.6);
  }
  .tuiles :global(.tuile.choisie) {
    background: rgba(67, 209, 255, 0.2);
    border-color: #43d1ff;
    box-shadow:
      inset 0 0 0 1px #43d1ff,
      0 0 14px rgba(67, 209, 255, 0.25);
  }
  .photo {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    filter: saturate(0.9) brightness(0.8);
  }
  .tuiles :global(.tuile:hover .photo),
  .tuiles :global(.tuile.choisie .photo) {
    filter: none;
  }
  .pastille {
    position: absolute;
    left: 0;
    bottom: 0;
    display: grid;
    place-items: center;
    width: 19px;
    height: 19px;
    background: rgba(2, 6, 14, 0.85);
  }
  .alerte {
    z-index: 1;
    box-shadow: 0 0 0 2px rgba(2, 6, 14, 0.85);
    position: absolute;
    top: 3px;
    right: 3px;
    width: 6px;
    height: 6px;
    border-radius: 50%;
  }

  /* --- Contenu ------------------------------------------------------------------------------- */
  .contenu {
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding: 16px 18px 20px;
  }
  .usage {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .usage .lab {
    width: 150px;
    flex: none;
    white-space: nowrap;
  }
  .usage .fil {
    flex: 1;
  }
  .usage .mono {
    width: 52px;
    font: 13px var(--mono);
    color: #e8f3ff;
    text-align: right;
  }
</style>
