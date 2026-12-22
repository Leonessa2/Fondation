<script lang="ts">
  // La Centrale (maquette : brique Centrale) : énergie de la base, salle des machines (lignes
  // pompe → chaudière → turbine), outils, combustible et réglage de la puissance.
  // Un clic sur une case ouvre sa fiche (poser, retirer) ; rien ne se règle ici à l'aveugle.
  import { regieOuverte } from '../../lib/abonnements';
  import { agir, enStock, jeu, nomObjet } from '../../lib/base.svelte';
  import { couleurEtat } from '../../lib/batiments';
  import { duree, mw, nombre, poids, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { COMBUSTIBLES, OUTILS, SIGNES } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import { basculer, estSelection } from '../../lib/interface.svelte';
  import textes from '../../textes/fr.json';
  import type { Bilan } from '../../types/Bilan';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { VueBase } from '../../types/VueBase';
  import Salle from './Salle.svelte';
  import Programme from './Programme.svelte';
  import Lien from '../../lib/Lien.svelte';
  import { TUTO } from '../../lib/visio.svelte';

  // `onglet` (D558, PC) : machines, pompe, chaudiere, turbine ou puissance (D908) ; sinon tout. `ouvrir` change d'onglet.
  let {
    vue,
    compact = false,
    onglet = null,
    ouvrir,
  }: { vue: VueBase; compact?: boolean; onglet?: string | null; ouvrir?: (onglet: string) => void } = $props();
  const voir = (partie: string) => onglet === null || onglet === partie;
  // D908 : la ligne Modules sur Machines et chaque sous-page d'étage ; le combustible dans Chaudières.
  const ETAGES = ['pompe', 'chaudiere', 'turbine'] as const;
  const etage = $derived(ETAGES.find((e) => e === onglet) ?? null);
  const voirModules = $derived(onglet === null || onglet === 'machines' || etage !== null);

  const t = textes.jeu.centrale;
  const regles = jeu.catalogue!.centrale;

  const centrale = $derived(vue.etat.centrale);
  const bilan = $derived(vue.bilan);

  // --- Énergie de la base ----------------------------------------------------------------------

  // Le courant du réseau de la Capitale (D697) s'ajoute à celui de la Centrale.
  const net = $derived(bilan.centrale.net_mw + bilan.reseau_mw);
  const branches = $derived(vue.reseaux.filter((r) => r.fin != null));
  // D877 : pendant le programme d'aide (D876), la Centrale est bel et bien branchée : réseaux offerts.
  const aide = $derived(
    vue.etat.tutoriel > TUTO.ALLUMER_CENTRALE && (vue.etat.sortie_aide == null || vue.maintenant < vue.etat.sortie_aide),
  );
  const tr = textes.jeu.reseaux;
  const fichesReseau: Record<string, { nom: string }> = tr.fiches;
  const demande = $derived(bilan.demande_mw);
  const deficit = $derived(bilan.alimentation < 0.999);
  const echelle = $derived(Math.max(net, demande, bilan.capacite_mw, 1) * 1.1);

  const consommateurs = $derived(
    (Object.entries(bilan.consommation_mw) as [IdBatiment, number][])
      .filter(([, valeur]) => valeur > 0)
      .sort((x, y) => y[1] - x[1]),
  );
  const plusGros = $derived(Math.max(1, ...consommateurs.map(([, valeur]) => valeur)));

  // --- Combustible -----------------------------------------------------------------------------

  // Le stock de chaque combustible, dans l'ordre de priorité, pour la jauge à plusieurs couleurs.
  const capacite = $derived(Math.max(bilan.capacite_combustible_kg, bilan.stock_combustible_kg, 1));
  const presents = $derived(
    centrale.priorites
      .map((c) => [c, centrale.stock[c] ?? 0] as const)
      .filter(([, kg]) => kg > 0),
  );

  // D1441 : au téléphone, les combustibles qu'on n'a nulle part tiennent en une ligne.
  const absents = $derived(centrale.priorites.filter((c) => (centrale.stock[c] ?? 0) <= 0 && enStock(c) <= 0));
  const montres = $derived(compact ? centrale.priorites.filter((c) => !absents.includes(c)) : centrale.priorites);

  // --- Puissance -------------------------------------------------------------------------------

  const modeActuel = $derived(centrale.mode);

  function autonomie(b: Bilan): string {
    return b.autonomie_h === undefined ? t.autonomie_infinie : duree(b.autonomie_h * 3600);
  }
  function usure(b: Bilan): string {
    return b.usure_pct_h > 0 ? remplir(t.usure_h, { pct: nombre(b.usure_pct_h, 1) }) : t.aucune_usure;
  }

  const reglageApplique = $derived(
    modeActuel === 'auto' ? t.auto : `${t.manuel} · ${centrale.charge_pct} %`,
  );
</script>

<!-- D624 : les onglets Combustible, Puissance et Outils au dessin de la maquette v4, lus de gauche à droite. -->
<div class="cjx" class:m={compact}>
  <!-- Énergie de la base : la jauge à gauche, les chiffres à droite. -->
  {#if voir('puissance')}
  <section class="panel">
    <div class="ph">
      <h3>{t.energie_base}</h3>
      <span class="badge-c" class:ba={deficit}>{nombre(demande)} / {mw(net)}</span>
    </div>
    <div class="pb energie">
      <div class="barre-e">
        <div class="en-bar" role="img" aria-label={t.jauge}>
          <span class="plein" class:rouge={deficit} style:width="{(net / echelle) * 100}%"></span>
          <span class="zone" style:left="{(bilan.capacite_mw / echelle) * 100}%"></span>
          <span class="repere" style:left="{(demande / echelle) * 100}%"></span>
        </div>
        <div class="graduation" aria-hidden="true">
          <span style:left="0%">0</span>
          <span style:left="{(demande / echelle) * 100}%">{nombre(demande)}</span>
          <!-- B-CEN4 (D1432) : au téléphone, un seul repère écrit, la demande ; les autres chiffres sont dessous. -->
          {#if !compact && Math.abs(bilan.capacite_mw - demande) / echelle > 0.06 && 1 - bilan.capacite_mw / echelle > 0.12}
            <span style:left="{(bilan.capacite_mw / echelle) * 100}%">{nombre(bilan.capacite_mw)}</span>
          {/if}
          {#if !compact}<span class="fin">{mw(echelle)}</span>{/if}
        </div>
        <p class="legende">
          <span><i class="l-plein"></i>{t.legende_produit}</span>
          <span><i class="l-repere"></i>{t.legende_demande}</span>
          <span><i class="l-zone"></i>{t.legende_capacite}</span>
        </p>
      </div>
      <dl class="nombres">
        <div>
          <dt class="lab">{t.produit}</dt>
          <dd class:ba={deficit}>{nombre(net)}<small> MW</small></dd>
        </div>
        <div>
          <dt class="lab">{t.consomme_court}</dt>
          <dd>{nombre(demande)}<small> MW</small></dd>
        </div>
        <div>
          <dt class="lab">{t.capacite}</dt>
          <dd>{nombre(bilan.capacite_mw)}<small> MW</small></dd>
        </div>
        <div>
          <dt class="lab">{deficit ? t.manque : t.reserve}</dt>
          <dd class={deficit ? 'ba' : 'ok'}>{nombre(Math.abs(net - demande))}<small> MW</small></dd>
        </div>
      </dl>
    </div>
    <!-- D697 : la Centrale branchée (ou non) au réseau de la Capitale, et le chemin vers la Régie. -->
    <p class="reseau">
      <span class="lab">{tr.centrale}</span>
      <span class="quoi">
        {branches.length > 0
            ? branches.map((r) => (r.id === 'electricite' ? `${fichesReseau[r.id].nom} ${nombre(r.mw)} MW` : (fichesReseau[r.id]?.nom ?? r.id))).join(' · ')
            : aide
              ? tr.centrale_offert
              : tr.centrale_aucun}
      </span>
      {#if regieOuverte(vue)}<Lien vers="/capitale/reseaux" classe="vers-regie">{tr.centrale_voir} <Icone trace={SIGNES.droite} taille={12} /></Lien>{/if}
    </p>
    {#if aide}<div class="aide"><Programme {vue} /></div>{/if}
  </section>
  {/if}

  {#if onglet === null}
    <Salle {vue} />
  {:else if onglet === 'machines'}
    <Salle {vue} mode="resume" {ouvrir} />
  {:else if etage !== null}
    <Salle {vue} mode={etage} {ouvrir} />
  {/if}

  <!-- Combustible : le stock, puis l'ordre de priorité de gauche à droite. -->
  {#if onglet === null || onglet === 'chaudiere'}
  <section class="panel">
    <div class="ph">
      <h3>{t.stockage}</h3>
      <span class="badge-c">{poids(bilan.stock_combustible_kg)} / {poids(bilan.capacite_combustible_kg)}</span>
      <!-- D913 : les réglages généraux ne sont que sur Machines (depuis le panneau des réglages généraux). -->
      {#if onglet === null}
      <button
        class="lien-d"
        aria-pressed={estSelection({ genre: 'combustibles', ligne: null })}
        onclick={() => basculer({ genre: 'combustibles', ligne: null })}
      >
        {t.reglages_generaux} ›
      </button>
      {/if}
    </div>
    <div class="pb">
      <div class="rempli">
        <span class="lab">{t.rempli}</span>
        <span class="leg">
          {#each presents as [combustible, kg] (combustible)}
            <span><i style:background={COMBUSTIBLES[combustible].couleur}></i>{nomObjet(combustible)} {poids(kg)}</span>
          {/each}
        </span>
      </div>
      <div class="jauge" role="img" aria-label={t.stock_jauge}>
        {#each presents as [combustible, kg] (combustible)}
          <span style:width="{(kg / capacite) * 100}%" style:background={COMBUSTIBLES[combustible].couleur}></span>
        {/each}
      </div>
      <!-- D914 (Preda : « cet emplacement doit être un stockage que les lignes de chaudières consomment et qu'il faut
           ravitailler manuellement ») : une case par combustible, ce qu'elle contient, ce que les lignes en brûlent, ce qui
           attend à l'Entrepôt. D916 : pas de bouton « Ravitailler » ; on charge depuis l'inventaire (un clic sur le combustible). L'ordre de priorité est dans les réglages des lignes. -->
      <p class="aide-c"><Icone trace={SIGNES.info} taille={14} />{t.stockage_aide}</p>
      <div class="stockage">
        {#each montres as combustible (combustible)}
          {@const enCentrale = centrale.stock[combustible] ?? 0}
          {@const reserve = enStock(combustible)}
          {@const brule = bilan.centrale.combustibles_kg_h[combustible] ?? 0}
          {@const photo = photoObjet(combustible)}
          <div class="carte-c" class:absent={enCentrale <= 0 && reserve <= 0} class:choisie={estSelection({ genre: 'combustible', combustible })}>
            <button class="ouvre" onclick={() => basculer({ genre: 'combustible', combustible })}>
              <span class="vue">
                {#if photo && enCentrale > 0}
                  <img src={photo} alt="" />
                {:else}
                  <Icone trace={COMBUSTIBLES[combustible].trace} couleur={COMBUSTIBLES[combustible].couleur} taille={24} />
                {/if}
              </span>
              <span class="nom">{nomObjet(combustible)}</span>
              <span class="kg">{poids(enCentrale)}</span>
              <span class="sous" class:wa={brule > 0}>
                {brule > 0 ? remplir(t.brule_tient, { kg: nombre(brule, 1), duree: duree((enCentrale / brule) * 3600) }) : t.ne_brule_pas}
              </span>
              <span class="sous">{remplir(t.a_l_entrepot, { kg: poids(reserve) })}</span>
            </button>
          </div>
        {/each}
      </div>
      {#if compact && absents.length > 0}<p class="sous">{remplir(t.rien_de, { noms: absents.map((c) => nomObjet(c)).join(', ') })}</p>{/if}
    </div>
  </section>
  {/if}

  <!-- Outils : une carte par emplacement. D908 : la ligne « Modules » de chaque sous-page (l'onglet Outils disparaît). -->
  {#if voirModules}
  <section class="panel">
    <div class="ph">
      <h3>{t.modules}</h3>
      <span class="badge-c">{centrale.outils.filter((outil) => outil !== null).length} / {centrale.outils.length}</span>
    </div>
    <div class="pb outils">
      {#each centrale.outils as outil, emplacement (emplacement)}
        {#if outil === null}
          <!-- D1151 : l'emplacement libre ne se clique pas ; l'outil se pose depuis l'inventaire. -->
          <span class="slot vide">
            <span class="nom">{t.outil_vide_aide}</span>
            <span class="desc">{remplir(t.emplacement_outil, { n: emplacement + 1 })}</span>
          </span>
        {:else}
          <button
            class="slot"
            class:choisie={estSelection({ genre: 'outil', emplacement })}
            onclick={() => basculer({ genre: 'outil', emplacement })}
          >
            <Icone trace={OUTILS[outil].trace} couleur={OUTILS[outil].couleur} taille={26} />
            <span class="nom">{nomObjet(outil)}</span>
            <span class="desc">{remplir(t.emplacement_outil, { n: emplacement + 1 })}</span>
          </button>
        {/if}
      {/each}
    </div>
  </section>
  {/if}

  <!-- Qui consomme ? et Puissance, côte à côte. -->
  {#if voir('puissance')}
  <div class="duo">
    <section class="panel">
      <div class="ph"><h3>{t.qui_consomme}</h3></div>
      <div class="pb">
        <ul class="cons-box">
          {#each consommateurs as [id, valeur] (id)}
            <li>
              <span class="nom" title={textes.jeu.batiments[id].nom}>{textes.jeu.batiments[id].nom}{#if bilan.au_ralenti.includes(id)}<small>{t.au_ralenti}</small>{/if}</span>
              <span class="fil"><span style:width="{(valeur / plusGros) * 100}%"></span></span>
              <span class="mono">{mw(valeur)}</span>
            </li>
          {/each}
        </ul>
        {#if bilan.au_ralenti.length > 0}
          <p class="aide-c"><Icone trace={SIGNES.info} taille={14} />{remplir(t.ralenti_aide, { mw: mw(bilan.demande_pleine_mw) })}</p>
        {/if}
        <p class="aide-c"><Icone trace={SIGNES.info} taille={14} />{t.priorite_energie}</p>
      </div>
    </section>

    <section class="panel">
      <div class="ph">
        <h3>{t.puissance}</h3>
        <span class="suite">{reglageApplique}</span>
      </div>
      <div class="pb">
        <dl class="kvl">
          <dt>{t.brut}</dt>
          <dd>{mw(bilan.centrale.brut_mw)}</dd>
          <dt>{t.pompes}</dt>
          <dd>{bilan.centrale.pompes_mw > 0 ? `−${mw(bilan.centrale.pompes_mw)}` : mw(0)}</dd>
          <dt>{t.combustible_h}</dt>
          <dd>{nombre(bilan.centrale.combustible_kg_h)} kg/h</dd>
          <dt>{t.autonomie}</dt>
          <dd>{autonomie(bilan)}</dd>
          <dt>{t.usure}</dt>
          <dd class:wa={bilan.usure_pct_h > 0}>{usure(bilan)}</dd>
          <dt>{t.etat}</dt>
          <dd style:color={couleurEtat(bilan.etat_centrale_pct)}>{nombre(bilan.etat_centrale_pct)} %</dd>
        </dl>
        <button
          class="btn sm ghost"
          aria-pressed={estSelection({ genre: 'puissance' })}
          onclick={() => basculer({ genre: 'puissance' })}
        >
          {t.regler}
        </button>
        {#if vue.centrale.reparation_tx > 0}
          <button
            class="btn warn"
            disabled={jeu.occupe || vue.etat.tx < vue.centrale.reparation_tx}
            onclick={() => void agir({ type: 'reparer_centrale' }, t.repare)}
          >
            {remplir(t.reparer, { tx: nombre(vue.centrale.reparation_tx) })}
          </button>
          <p class="note">{t.reparer_par}</p>
        {/if}
        <p class="aide-c"><Icone trace={SIGNES.info} taille={14} />{remplir(t.etat_aide, { n: regles.etat_min_surcadence_pct })}</p>
      </div>
    </section>
  </div>
  {/if}
</div>

<style>
  .reseau {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 14px;
    margin: 0;
    padding: 10px 16px;
    border-top: 1px solid rgba(120, 190, 255, 0.12);
    font-size: 13px;
    color: #c9dbef;
  }
  .aide {
    padding: 0 16px 12px;
  }
  .reseau .quoi {
    flex: 1;
  }
  :global(.fd.etroit) .reseau :global(.vers-regie) {
    min-height: 44px;
  }
  .reseau :global(.vers-regie) {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font: 700 12px var(--titre);
    letter-spacing: 0.12em;
    color: #ffcf7a;
    text-transform: uppercase;
  }
  .cjx {
    container-type: inline-size;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  /* V5 (15) : les panneaux au même fond que les autres bâtiments, sur les quatre onglets. */
  .cjx > .panel {
    background: rgba(4, 10, 22, 0.8);
    backdrop-filter: blur(12px);
  }
  small {
    font-size: 0.6em;
    color: #8fb0d3;
  }
  .badge-c {
    padding: 2px 8px;
    border: 1px solid rgba(143, 176, 211, 0.5);
    font: 700 11px var(--mono);
    letter-spacing: 0.12em;
    color: #c9dbef;
    text-transform: uppercase;
  }
  .badge-c.ba {
    border-color: rgba(255, 107, 107, 0.6);
    color: #ff6b6b;
  }
  .lien-d {
    margin-left: auto;
    padding: 0;
    border: 0;
    background: none;
    color: #43d1ff;
    font-size: 13px;
    cursor: pointer;
  }
  .lien-d:hover,
  .lien-d[aria-pressed='true'] {
    color: #e8f3ff;
  }
  .aide-c {
    display: flex;
    align-items: center;
    gap: 8px;
    padding-top: 12px;
    border-top: 1px solid rgba(120, 190, 255, 0.12);
    font-size: 13px;
    color: #c9dbef;
  }

  /* --- Énergie : la jauge à gauche, les chiffres à droite -------------------------------------- */
  .pb.energie {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: start;
    gap: 14px 24px;
  }
  .barre-e {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
  }
  .nombres {
    display: grid;
    grid-template-columns: repeat(4, auto);
    margin: 0;
  }
  .nombres > div {
    padding: 0 14px;
    border-left: 1px solid rgba(120, 190, 255, 0.14);
  }
  .nombres dd {
    margin: 4px 0 0;
    font: 22px/1.1 var(--mono);
    color: #e8f3ff;
  }
  .en-bar {
    position: relative;
    height: 16px;
    background: rgba(120, 190, 255, 0.1);
    overflow: hidden;
  }
  .plein {
    position: absolute;
    left: 0;
    top: 0;
    bottom: 0;
    background: #43d1ff;
    transition: width 0.4s;
  }
  .plein.rouge {
    background: #ff6b6b;
  }
  .zone,
  .l-zone {
    /* V5 (14) : la surcadence en aplat, sans rayures. */
    background: rgba(255, 181, 71, 0.32);
  }
  .zone {
    position: absolute;
    top: 0;
    bottom: 0;
    right: 0;
  }
  .repere {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 2px;
    margin-left: -1px;
    background: #fff;
    box-shadow: 0 0 0 1px #000;
  }
  .graduation {
    position: relative;
    height: 14px;
    font: 11px var(--mono);
    color: #8fb0d3;
  }
  .graduation span {
    position: absolute;
    top: 0;
    transform: translateX(-50%);
    white-space: nowrap;
  }
  .graduation span:first-child {
    transform: none;
  }
  .graduation .fin {
    right: 0;
    transform: none;
  }
  .legende {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 16px;
    font-size: 12px;
    color: #8fb0d3;
  }
  .legende span {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .legende i {
    display: block;
    width: 12px;
    height: 8px;
  }
  .l-plein {
    background: #43d1ff;
  }
  .legende .l-repere {
    width: 2px;
    height: 10px;
    background: #fff;
  }

  /* --- Qui consomme ? : deux colonnes ------------------------------------------------------- */
  .cons-box {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 6px 18px;
  }
  .cons-box li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 36px auto;
    align-items: center;
    gap: 8px;
    font-size: 12px;
    color: #c9dbef;
  }
  .cons-box .nom {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .fil {
    height: 4px;
    background: rgba(120, 190, 255, 0.12);
  }
  .fil span {
    display: block;
    height: 100%;
    background: #8fb0d3;
  }
  .cons-box .nom small {
    margin-left: 6px;
    font-size: 12px;
    color: #ffc861;
  }
  .cons-box .mono {
    min-width: 40px;
    text-align: right;
    color: #e8f3ff;
  }
  .btn[aria-pressed='true'] {
    border-color: #43d1ff;
    color: #e8f3ff;
  }

  /* --- Outils : une carte par emplacement ---------------------------------------------------- */
  .pb.outils {
    flex-direction: row;
    flex-wrap: wrap;
    gap: 8px;
  }
  .slot {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 4px;
    width: 124px;
    min-height: 84px;
    padding: 8px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(255, 255, 255, 0.03);
    color: #c9dbef;
    text-align: center;
    cursor: pointer;
  }
  .slot:hover,
  .slot.choisie {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.1);
  }
  .slot.vide {
    border-style: dashed;
  }
  .slot .nom {
    font-size: 13px;
    color: #e8f3ff;
  }
  .desc {
    font-size: 11px;
    color: #8fb0d3;
  }

  /* --- Combustible : jauge à plusieurs couleurs, ordre de priorité ------------------------------ */
  .duo {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 12px;
    align-items: stretch;
  }
  .rempli {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 12px;
  }
  .leg {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 14px;
    font-size: 12px;
    color: #c9dbef;
  }
  .leg span {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .leg i {
    display: block;
    width: 8px;
    height: 8px;
  }
  .jauge {
    display: flex;
    height: 10px;
    background: rgba(120, 190, 255, 0.1);
    overflow: hidden;
  }
  .jauge span {
    display: block;
    height: 100%;
    transition: width 0.4s;
  }
  .stockage {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 8px;
  }
  .carte-c {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 6px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(255, 255, 255, 0.03);
  }
  .carte-c.choisie,
  .carte-c:has(.ouvre:hover) {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.1);
  }
  .carte-c.absent {
    opacity: 0.55;
  }
  .ouvre {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 2px;
    padding: 0;
    border: 0;
    background: none;
    color: #c9dbef;
    text-align: left;
    cursor: pointer;
  }
  .sous {
    font-size: 11px;
    color: #8fb0d3;
  }
  .sous.wa {
    color: #ffb547;
  }
  .vue {
    display: grid;
    place-items: center;
    align-self: stretch;
    height: 46px;
    overflow: hidden;
    background: radial-gradient(circle, rgba(67, 209, 255, 0.1), transparent 70%);
  }
  .vue img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .cjx.m .stockage {
    grid-template-columns: minmax(0, 1fr);
  }
  .cjx.m .ouvre {
    display: grid;
    grid-template-columns: 64px minmax(0, 1fr) auto;
    gap: 2px 10px;
    align-items: center;
    min-height: 52px;
  }
  .cjx.m .vue {
    grid-row: 1 / span 3;
    height: 52px;
  }
  .cjx.m .sous {
    grid-column: 2 / -1;
    font-size: 12px;
  }
  .carte-c .nom {
    max-width: 100%;
    margin-top: 4px;
    font-size: 13px;
    color: #e8f3ff;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .kg {
    font: 12px var(--mono);
    color: #e8f3ff;
  }

  /* --- Étroit -------------------------------------------------------------------------------- */
  @container (max-width: 700px) {
    .cons-box {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  @container (max-width: 640px) {
    .pb.energie {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  @container (max-width: 760px) {
    .duo {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  @container (max-width: 560px) {
    .nombres {
      grid-template-columns: repeat(2, auto);
      row-gap: 10px;
    }
  }
</style>
