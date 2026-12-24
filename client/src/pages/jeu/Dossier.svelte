<script lang="ts">
  // Le dossier militaire du joueur (maquettes Main et MobileDossier, D84 à D91), avec le classement
  // des colons (D540). Il ne montre que ce qui existe dans le jeu : les capacités, les ordres et les
  // affectations viendront avec leurs règles.
  import { onMount } from 'svelte';
  import { api } from '../../lib/api';
  import { avatarDe } from '../../lib/avatar';
  import { metalBadge, MYSTERE, texteBadge } from '../../lib/badges';
  import { jeu } from '../../lib/base.svelte';
  import { CHEMIN_HISTORIQUE, CHEMIN_RESUME } from '../../lib/ecrans';
  import { nombre, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import ImageBadge from '../../lib/ImageBadge.svelte';
  import { SIGNES } from '../../lib/icones';
  import Lien from '../../lib/Lien.svelte';
  import { TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { Classement } from '../../types/Classement';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { Moi } from '../../types/Moi';
  import type { VueBase } from '../../types/VueBase';
  import Historique from './Historique.svelte';

  let { vue, moi, page }: { vue: VueBase; moi: Moi; page?: 'historique' } = $props();

  const t = textes.jeu.dossier;
  /** D1740 : les badges obtenus, le dernier d'abord ; et ceux qui restent (ceux de l'équipe d'animation n'y sont pas). */
  const obtenus = $derived([...vue.etat.hauts_faits].reverse());
  const fichesBadges = $derived(new Map((jeu.catalogue?.capitale.haut_fait ?? []).map((f) => [f.id, f])));
  const aDecouvrir = $derived.by(() => {
    const siens = new Set(vue.etat.hauts_faits.map((h) => h.id));
    return [...fichesBadges.values()].filter((f) => !f.equipe && !f.retire && !siens.has(f.id));
  });
  let voir = $state<'obtenus' | 'a_decouvrir'>('obtenus');
  const nomsCadeaux: Record<string, { nom: string }> = textes.jeu.tiki_bar.cadeaux;
  const motifs: Record<string, string> = t.casier_motifs;
  /** Les cadeaux reçus, par sorte : combien, et le dernier à en avoir offert un. */
  const cadeauxRecus = $derived.by(() => {
    const parSorte = new Map<string, { id: string; nombre: number; de: string }>();
    for (const c of vue.etat.cadeaux) {
      const deja = parSorte.get(c.id);
      parSorte.set(c.id, { id: c.id, nombre: (deja?.nombre ?? 0) + 1, de: c.de });
    }
    return [...parSorte.values()];
  });
  const planetes: Record<string, string> = textes.jeu.planetes;

  /** D1432 (audit, D3) : la liste des colons est à la Capitale (elle ouvre en jeu libre) ; ici, son rang. Pendant la prise
   *  en main, la Capitale ne la montre pas encore : la liste reste ici. */
  const libre = $derived(vue.etat.tutoriel >= TUTO.LIBRE);
  let classement = $state<Classement | null>(null);
  let panne = $state(false);
  let lecture = $state(false);

  async function lire() {
    lecture = true;
    panne = false;
    try {
      classement = await api.classement();
    } catch (erreur) {
      console.error('Lecture du classement impossible', erreur);
      panne = true;
    } finally {
      lecture = false;
    }
  }
  onMount(() => {
    void lire();
  });

  const planete = $derived(planetes[jeu.planete] ?? jeu.planete);
  const ligne = $derived(classement?.lignes.find((l) => l.moi) ?? null);
  /** Le colon juste devant (aucun si on est premier, ou trop loin des 50 premiers). */
  const devant = $derived(
    ligne && ligne.rang <= 51 ? (classement?.lignes.filter((l) => l.points > ligne.points).at(-1) ?? null) : null,
  );
  /** Jour de service : J1 le jour de l'arrivée. */
  const jour = $derived(classement ? Math.max(1, Math.floor((vue.maintenant - classement.arrivee) / 86400) + 1) : null);

  const faits = $derived([
    { nom: t.faits.grade, valeur: vue.grade === 'major' ? t.major : t.recrue },
    // D1139 : la réputation (tâches accomplies, moins les prises au casier).
    { nom: t.faits.reputation, valeur: nombre(vue.etat.reputation ?? 0) },
    { nom: t.faits.service, valeur: jour === null ? '—' : jour === 1 ? t.jour : remplir(t.jours, { n: nombre(jour) }) },
    { nom: t.faits.base, valeur: jeu.nom },
    { nom: t.faits.planete, valeur: planete },
    { nom: t.faits.rang, valeur: ligne && classement ? remplir(t.rang_valeur, { rang: ligne.rang, total: classement.total }) : '—' },
    { nom: t.faits.points, valeur: ligne ? nombre(ligne.points) : '—' },
  ]);

  const niveau = (id: IdBatiment) => vue.etat.batiments[id]?.niveau ?? 0;
  const branche = (id: IdBatiment) => vue.batiments.some((b) => b.id === id && b.connecte);
  const parcours = $derived.by(() => {
    const e = t.etapes;
    const etape = vue.etat.tutoriel;
    const fini = etape >= TUTO.FINI;
    return [
      { ...e.arrivee, jour: remplir(t.jour_court, { n: 1 }) },
      e.ia,
      ...(niveau('foreuse') > 0
        ? [{ ...e.foreuse, texte: remplir(e.foreuse.texte, { niveau: niveau('foreuse') }) }]
        : []),
      ...(branche('spatioport') ? [e.spatioport] : []),
      // D878 : les jalons des chapitres 6 à 9, pour que le dossier suive l'histoire jusqu'au bout.
      // Seulement avant FINI : « Passer » mène aussi à FINI, sans que rien de cela ait été joué.
      ...(!fini && etape > TUTO.MONTER ? [e.flotte] : []),
      ...(!fini && etape > TUTO.LIVRER ? [e.livraison] : []),
      ...(!fini && etape > TUTO.POSER_TOURELLES ? [e.perimetre] : []),
      ...(!fini && etape >= TUTO.LIBRE ? [e.autonome] : []),
      ...(etape >= TUTO.LIBRE ? [e.reconnectee] : []),
      {
        titre: e.suite.titre,
        texte: etape >= TUTO.LIBRE ? e.suite.texte_libre : e.suite.texte,
        jour: jour === null ? '' : remplir(t.jour_court, { n: jour }),
        encours: true,
      },
    ] as { titre: string; texte: string; jour?: string; encours?: boolean }[];
  });

  const niveaux = $derived(vue.batiments.map((b) => niveau(b.id)));
  // D1436 : comptés par le moteur depuis le début (les replays, eux, ne gardent que cinq combats).
  const armes = $derived(vue.etat.faits_armes ?? { raids: 0, victoires: 0, interceptions: 0, vagues: 0 });
  const compteurs = $derived([
    { nom: t.compteurs.raids, valeur: armes.raids },
    { nom: t.compteurs.victoires, valeur: armes.victoires },
    { nom: t.compteurs.interceptions, valeur: armes.interceptions },
    { nom: t.compteurs.vagues, valeur: armes.vagues },
    { nom: t.compteurs.retapes, valeur: niveaux.filter((n) => n > 0).length },
    { nom: t.compteurs.niveaux, valeur: niveaux.reduce((a, b) => a + b, 0) },
  ]);
</script>

{#snippet titre(numero: string, nom: string, precision = '')}
  <header class="section">
    <span class="numero">{numero}</span>
    <h2>{nom}</h2>
    {#if precision}<span class="precision">{precision}</span>{/if}
    <span class="trait" aria-hidden="true"></span>
  </header>
{/snippet}

{#if page === 'historique'}
  <Historique {vue} />
{:else}
<div class="cadre">
  <div class="dossier">
    <Lien vers={CHEMIN_RESUME} classe="retour">
      <Icone trace={SIGNES.gauche} taille={14} />
      {t.retour}
    </Lien>
    <!-- D967 : l'historique des actions de la base a sa sous-page. -->
    <Lien vers={CHEMIN_HISTORIQUE} classe="retour vers-historique">{textes.jeu.historique.lien} ›</Lien>

    <section class="identite">
      <p class="bandeau">
        <span><i>{t.titre}</i><i class="court">{t.titre_court}</i> · {planete} · {t.confidentiel}</span>
        {#if classement}<span>{remplir(t.matricule, { n: String(classement.matricule).padStart(4, '0') })}</span>{/if}
      </p>
      <!-- Le même portrait que l'avatar du haut de l'écran (D550). -->
      <div class="portrait"><img src={avatarDe(moi.pseudo)} alt="" /></div>
      <div class="nom">
        <h1>{moi.pseudo}</h1>
        <span class="ligue">
          {vue.etat.ligue ? remplir(t.ligue, { nom: textes.jeu.ligues.liste[vue.etat.ligue].nom }) : t.sans_ligue}
        </span>
      </div>
      <dl>
        {#each faits as fait (fait.nom)}
          <div>
            <dt>{fait.nom}</dt>
            <dd>{fait.valeur}</dd>
          </div>
        {/each}
      </dl>
      {#if ligne && devant}
        <div class="suivant">
          <p>
            <span>{remplir(t.rang_suivant, { rang: ligne.rang, suivant: devant.rang })}</span>
            <span>{remplir(t.rang_points, { points: nombre(ligne.points), cible: nombre(devant.points) })}</span>
          </p>
          <span class="jauge"><i style:width="{(ligne.points / devant.points) * 100}%"></i></span>
        </div>
      {/if}
      <span class="tampon">{t.actif}</span>
    </section>

    <div class="colonnes">
      <div class="colonne">
        <section>
          {@render titre('01', t.parcours)}
          <ol>
            {#each parcours as etape (etape.titre)}
              <li class:encours={etape.encours}>
                <span class="jour">{etape.jour ?? ''}</span>
                <span class="point" aria-hidden="true"></span>
                <div>
                  <b>{etape.titre}</b>
                  <p>{etape.texte}</p>
                </div>
              </li>
            {/each}
          </ol>
        </section>

        <section>
          {@render titre('02', t.armes)}
          <ul class="compteurs">
            {#each compteurs as compteur (compteur.nom)}
              <li><b>{nombre(compteur.valeur)}</b>{compteur.nom}</li>
            {/each}
          </ul>
          {#if armes.raids + armes.victoires + armes.interceptions + armes.vagues === 0}<p class="vide">{t.aucun_combat}</p>{/if}
        </section>

        <section class="or">
          {@render titre('03', t.badges)}
          <!-- D85, D91, D1740 : deux onglets, dans un conteneur à défilement. -->
          <div class="onglets" role="group" aria-label={t.badges}>
            <button class="btn sm" class:plein={voir === 'obtenus'} aria-pressed={voir === 'obtenus'} onclick={() => (voir = 'obtenus')}>{remplir(t.badges_obtenus, { n: obtenus.length })}</button>
            <button class="btn sm" class:plein={voir === 'a_decouvrir'} aria-pressed={voir === 'a_decouvrir'} onclick={() => (voir = 'a_decouvrir')}>{remplir(t.badges_a_decouvrir, { n: aDecouvrir.length })}</button>
          </div>
          {#if voir === 'obtenus'}
            {#if obtenus.length === 0}
              <p class="vide">{t.aucun_badge}</p>
            {:else}
              <ul class="badges">
                {#each obtenus as h (h.id)}
                  {@const fiche = texteBadge(h.id)}
                  <li>
                    <ImageBadge id={h.id} niveau={h.niveau} />
                    <div>
                      <b>{fiche.nom}</b>
                      <span>{fiche.texte}</span>
                      <!-- Un badge à paliers pas encore en or : ce qu'il reste à faire. -->
                      {#if h.niveau > 0 && h.niveau < (fichesBadges.get(h.id)?.seuils.length ?? 0) && fiche.condition}<span class="condition">{fiche.condition}</span>{/if}
                      <small>{h.niveau > 0 ? `${metalBadge(h.niveau)} · ` : ''}{remplir(t.obtenu_le, { date: new Date(h.instant * 1000).toLocaleDateString('fr-FR') })}</small>
                    </div>
                  </li>
                {/each}
              </ul>
            {/if}
          {:else if aDecouvrir.length === 0}
            <p class="vide">{t.badges_tous}</p>
          {:else}
            <ul class="badges">
              {#each aDecouvrir as f (f.id)}
                {@const fiche = texteBadge(f.id)}
                <li class="reste">
                  {#if f.cache}
                    <ImageBadge id={MYSTERE} />
                    <div><b>{t.badge_cache}</b><span>{fiche.indice ?? ''}</span></div>
                  {:else}
                    <ImageBadge id={f.id} eteint />
                    <div><b>{fiche.nom}</b><span>{fiche.condition ?? ''}</span></div>
                  {/if}
                </li>
              {/each}
            </ul>
          {/if}
          {#if cadeauxRecus.length > 0}
            <!-- Les cadeaux reçus au Tiki Bar (D642). -->
            <p class="cadeaux-titre">{t.cadeaux_recus}</p>
            <ul class="hauts-faits">
              {#each cadeauxRecus as c (c.id)}
                <li>
                  <b>{nomsCadeaux[c.id]?.nom ?? c.id} × {c.nombre}</b>
                  <span>{remplir(t.cadeau_dernier, { de: c.de })}</span>
                </li>
              {/each}
            </ul>
          {/if}
        </section>

        <section class:rouge={vue.etat.casier.length > 0}>
          <!-- Le casier (D657) : ce que la Capitale y a inscrit ; le marché noir l'efface, très cher (D656). -->
          {@render titre('04', t.casier, vue.etat.casier.length > 0 ? remplir(t.casier_nombre, { n: vue.etat.casier.length }) : '')}
          {#if vue.etat.casier.length === 0}
            <p class="vide">{t.casier_vierge}</p>
          {:else}
            <ul class="hauts-faits casier">
              {#each [...vue.etat.casier].reverse() as c, i (i)}
                <li>
                  <b>{motifs[c.motif] ?? c.motif}</b>
                  <span>{c.amende_tx > 0 ? remplir(t.casier_amende, { tx: nombre(c.amende_tx) }) : ''}</span>
                  <small>{new Date(c.instant * 1000).toLocaleDateString('fr-FR')}</small>
                </li>
              {/each}
            </ul>
            <p class="vide">{t.casier_effacer}</p>
          {/if}
        </section>
      </div>

      <section class="colonne classement">
        {@render titre('05', t.classement)}
        <div class="boite">
          <p class="note">{t.intro}</p>
          {#if panne}
            <p class="note ba" role="alert">{t.panne}</p>
          {:else if classement === null}
            <p class="lab" role="status">{t.charge}</p>
          {:else if libre}
            <p class="mon-rang">
              <b>{ligne ? remplir(t.rang_valeur, { rang: ligne.rang, total: classement.total }) : '—'}</b>
              <span>{ligne ? nombre(ligne.points) : '—'} {t.points.toLowerCase()}</span>
            </p>
            <Lien vers="/capitale/classements" classe="btn sm bloc">{t.classement_capitale}</Lien>
          {:else}
            <div class="defile">
              <table>
                <thead>
                  <tr>
                    <th scope="col" class="rang">{t.rang}</th>
                    <th scope="col">{t.colon}</th>
                    <th scope="col" class="points">{t.points}</th>
                  </tr>
                </thead>
                <tbody>
                  {#each classement.lignes as l (l.rang + l.pseudo)}
                    <tr class:moi={l.moi}>
                      <td class="rang">{l.rang}</td>
                      <td class="pseudo">
                        {l.pseudo}
                        {#if l.moi}<span class="toi">{t.toi}</span>{/if}
                      </td>
                      <td class="points">{nombre(l.points)}</td>
                    </tr>
                  {/each}
                </tbody>
              </table>
            </div>
          {/if}
          <button class="btn sm ghost bloc" disabled={lecture} onclick={() => void lire()}>{panne ? textes.jeu.reessayer : t.actualiser}</button>
        </div>
      </section>
    </div>
  </div>
</div>

{/if}

<style>
  .cadre {
    container-type: inline-size;
  }
  .dossier {
    display: flex;
    flex-direction: column;
    gap: 22px;
    padding: 18px 24px 32px;
  }
  .dossier > :global(.retour) {
    align-self: flex-start;
    display: inline-flex;
    align-items: center;
    gap: 8px;
    height: 36px;
    padding: 0 12px 0 8px;
    border: 1px solid rgba(120, 190, 255, 0.25);
    color: #9fdcff;
    font: 700 12px var(--titre);
    letter-spacing: 2.5px;
    text-transform: uppercase;
  }

  /* --- Fiche d'identité ------------------------------------------------------------------------ */
  .identite {
    position: relative;
    display: grid;
    grid-template: 'portrait nom tampon' auto 'portrait faits faits' auto 'portrait suivant suivant' 1fr / 150px minmax(0, 1fr) auto;
    gap: 12px 26px;
    padding: 44px 26px 22px;
    background: rgba(6, 13, 26, 0.7);
    border: 1px solid rgba(120, 190, 255, 0.14);
    overflow: hidden;
  }
  .bandeau {
    position: absolute;
    inset: 0 0 auto;
    display: flex;
    justify-content: space-between;
    gap: 12px;
    padding: 6px 26px;
    background: rgba(120, 190, 255, 0.05);
    border-bottom: 1px solid rgba(120, 190, 255, 0.1);
    font: 11px/14px var(--mono);
    letter-spacing: 2px;
    color: #8fb0d3;
    text-transform: uppercase;
    white-space: nowrap;
  }
  .bandeau i {
    font-style: normal;
  }
  .court {
    display: none;
  }
  .bandeau span:first-child {
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .portrait {
    grid-area: portrait;
    display: grid;
    place-items: center;
    height: 180px;
    border: 1px solid rgba(120, 190, 255, 0.3);
    background:
      repeating-linear-gradient(0deg, rgba(120, 190, 255, 0.05) 0 1px, transparent 1px 4px),
      radial-gradient(circle at 50% 35%, #12314d, #050c19);
    overflow: hidden;
  }
  .portrait img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    filter: saturate(0.85);
  }
  .nom {
    grid-area: nom;
    display: flex;
    align-items: baseline;
    flex-wrap: wrap;
    gap: 8px 14px;
    min-width: 0;
  }
  h1 {
    min-width: 0;
    font-size: 44px;
    line-height: 1;
    letter-spacing: 6px;
    text-transform: uppercase;
    overflow-wrap: anywhere;
  }
  .ligue {
    padding: 2px 10px;
    border: 1px solid #8fb0d3;
    color: #8fb0d3;
    font: 700 12px var(--titre);
    letter-spacing: 2.5px;
    text-transform: uppercase;
  }
  dl {
    grid-area: faits;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 10px 22px;
    margin: 0;
  }
  dl div {
    min-width: 0;
    padding-left: 10px;
    border-left: 1px solid rgba(120, 190, 255, 0.18);
  }
  dt {
    font: 600 10px var(--titre);
    letter-spacing: 2.5px;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  dd {
    margin: 1px 0 0;
    font: 600 15px var(--titre);
    letter-spacing: 1px;
    color: #e8f3ff;
    overflow-wrap: anywhere;
  }
  .suivant {
    grid-area: suivant;
    max-width: 420px;
  }
  .suivant p {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    font: 11px var(--mono);
    color: #8fb0d3;
  }
  .jauge {
    display: block;
    height: 4px;
    margin-top: 5px;
    background: rgba(120, 190, 255, 0.14);
  }
  .jauge i {
    display: block;
    height: 100%;
    background: #43d1ff;
  }
  .tampon {
    grid-area: tampon;
    align-self: start;
    transform: rotate(-8deg);
    padding: 6px 14px;
    border: 2px solid #5fe0a0;
    color: #5fe0a0;
    opacity: 0.85;
    font: 700 20px/1.1 var(--titre);
    letter-spacing: 5px;
    text-transform: uppercase;
  }

  /* --- Sections numérotées --------------------------------------------------------------------- */
  .colonnes {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 360px;
    gap: 26px 28px;
    align-items: start;
  }
  .colonne {
    display: flex;
    flex-direction: column;
    gap: 26px;
    min-width: 0;
  }
  .colonne.classement {
    gap: 0;
  }
  .section {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-bottom: 12px;
  }
  .numero {
    font: 12px var(--mono);
    color: #43d1ff;
  }
  h2 {
    font-size: 18px;
    letter-spacing: 5px;
    text-transform: uppercase;
  }
  .precision {
    font: 12px var(--mono);
    color: #8fb0d3;
  }
  .trait {
    flex: 1;
    height: 1px;
    background: linear-gradient(90deg, rgba(67, 209, 255, 0.4), transparent);
  }
  .or .numero {
    color: #f0b429;
  }
  .or .trait {
    background: linear-gradient(90deg, rgba(240, 180, 41, 0.4), transparent);
  }
  .vide {
    padding: 12px;
    background: rgba(6, 13, 26, 0.6);
    border: 1px solid rgba(120, 190, 255, 0.12);
    color: #a9bfd8;
    font-size: 13px;
  }
  .or .vide {
    border-color: rgba(240, 180, 41, 0.18);
  }
  .cadeaux-titre {
    margin: 10px 0 6px;
    color: #ffb03d;
    font: 700 13px/1 Rajdhani, sans-serif;
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }
  /* Les badges (D1740). */
  .onglets {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-bottom: 10px;
  }
  .badges {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 6px;
    max-height: 440px;
    margin: 0;
    padding: 0;
    overflow-y: auto;
    list-style: none;
  }
  .badges li {
    display: flex;
    align-items: center;
    gap: 12px;
    min-width: 0;
    padding: 8px 12px 8px 8px;
    background: rgba(6, 13, 26, 0.6);
    border: 1px solid rgba(240, 180, 41, 0.28);
  }
  .badges .reste {
    border-color: rgba(120, 190, 255, 0.14);
  }
  .badges div {
    display: grid;
    gap: 3px;
    min-width: 0;
  }
  .badges b {
    color: #ffd98a;
    font: 700 15px/1.2 var(--titre);
    letter-spacing: 0.04em;
    overflow-wrap: anywhere;
  }
  .badges .reste b {
    color: #c9d8ea;
  }
  .badges span {
    color: #c9d8ea;
    font-size: 13px;
    line-height: 1.35;
  }
  .badges .reste span,
  .badges .condition {
    color: #9fb3ca;
  }
  .badges small {
    color: #8ba1ba;
    font-size: 12px;
  }
  .hauts-faits {
    display: grid;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .hauts-faits li {
    display: grid;
    gap: 2px;
    padding: 8px 12px;
    background: rgba(6, 13, 26, 0.6);
    border: 1px solid rgba(240, 180, 41, 0.28);
    border-left: 3px solid #f0b429;
  }
  .hauts-faits b {
    color: #ffd98a;
    font: 700 14px/1.2 Rajdhani, sans-serif;
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }
  .hauts-faits span {
    color: #c9d8ea;
    font-size: 13px;
  }
  .hauts-faits small {
    color: #7f95ad;
    font-size: 11px;
  }
  /* Le casier (D657) : en rouge quand il n'est pas vierge. */
  .rouge .numero {
    color: #ff6b5a;
  }
  .rouge .trait {
    background: linear-gradient(90deg, rgba(255, 107, 90, 0.4), transparent);
  }
  .casier li {
    border-color: rgba(255, 107, 90, 0.28);
    border-left-color: #ff6b5a;
  }
  .casier b {
    color: #ffb4a8;
  }

  ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  ol li {
    position: relative;
    display: grid;
    grid-template-columns: 44px 18px minmax(0, 1fr);
    gap: 10px;
    padding-bottom: 14px;
  }
  .jour {
    font: 13px/20px var(--mono);
    color: #8fb0d3;
    text-align: right;
  }
  .point {
    justify-self: center;
    width: 9px;
    height: 9px;
    margin-top: 5px;
    transform: rotate(45deg);
    background: #43d1ff;
  }
  ol li:not(:last-child)::before {
    content: '';
    position: absolute;
    left: 62px;
    top: 18px;
    bottom: -2px;
    width: 1px;
    background: rgba(120, 190, 255, 0.2);
  }
  .encours .point {
    background: #f0b429;
  }
  ol b {
    font: 700 15px var(--titre);
    letter-spacing: 1.5px;
    color: #e8f3ff;
  }
  ol p {
    font-size: 13px;
    color: #a9bfd8;
  }

  .compteurs {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 8px;
    margin: 0 0 8px;
    padding: 0;
    list-style: none;
  }
  .compteurs li {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 10px 12px;
    background: rgba(6, 13, 26, 0.6);
    border: 1px solid rgba(120, 190, 255, 0.12);
    font: 600 11px var(--titre);
    letter-spacing: 1.5px;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  .compteurs b {
    font: 22px var(--mono);
    color: #e8f3ff;
  }

  /* --- Classement ------------------------------------------------------------------------------ */
  .boite {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px;
    background: rgba(6, 13, 26, 0.6);
    border: 1px solid rgba(120, 190, 255, 0.12);
  }
  .mon-rang {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 12px;
    margin: 0;
    color: #8fb0d3;
  }
  .mon-rang b {
    font: 34px var(--mono);
    color: #43d1ff;
  }
  .defile {
    max-height: 420px;
    overflow-y: auto;
  }
  table {
    width: 100%;
    border-collapse: collapse;
  }
  th {
    position: sticky;
    top: 0;
    padding: 6px 8px;
    background: #081222;
    font: 600 10px var(--titre);
    letter-spacing: 2px;
    color: #8fb0d3;
    text-align: left;
    text-transform: uppercase;
  }
  td {
    padding: 8px;
    border-top: 1px solid rgba(120, 190, 255, 0.08);
    color: #e8f3ff;
  }
  .rang {
    width: 52px;
    font-family: var(--mono);
    color: #8fb0d3;
  }
  th.points,
  td.points {
    font-family: var(--mono);
    text-align: right;
  }
  .pseudo {
    overflow-wrap: anywhere;
  }
  .toi {
    margin-left: 8px;
    padding: 1px 6px;
    border: 1px solid #43d1ff;
    color: #43d1ff;
    font: 700 10px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
  }
  tr.moi td {
    background: rgba(67, 209, 255, 0.08);
  }

  @container (max-width: 820px) {
    .colonnes {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  @container (max-width: 560px) {
    .dossier {
      gap: 20px;
      padding: 12px 12px 24px;
    }
    .dossier > :global(.retour) {
      height: 44px;
    }
    .boite :global(.btn) {
      height: 44px;
    }
    .onglets .btn {
      flex: 1;
      height: 44px;
    }
    .badges {
      grid-template-columns: minmax(0, 1fr);
      max-height: 70vh;
    }
    dt,
    .bandeau,
    .hauts-faits small {
      font-size: 12px;
    }
    .identite {
      grid-template: 'portrait nom' auto 'portrait tampon' 1fr 'faits faits' auto 'suivant suivant' auto / 86px minmax(0, 1fr);
      gap: 8px 12px;
      padding: 34px 12px 12px;
    }
    .bandeau {
      padding: 4px 12px;
      letter-spacing: 0;
    }
    .bandeau i {
      display: none;
    }
    .bandeau .court {
      display: inline;
    }
    .portrait {
      height: 104px;
      font-size: 52px;
    }
    h1 {
      font-size: 28px;
      letter-spacing: 4px;
    }
    .tampon {
      justify-self: start;
      transform: rotate(-6deg);
      padding: 3px 10px;
      font-size: 15px;
      letter-spacing: 4px;
    }
    dl {
      grid-template-columns: repeat(2, minmax(0, 1fr));
      gap: 8px 14px;
      margin-top: 4px;
    }
    .suivant {
      max-width: none;
    }
    .compteurs {
      gap: 6px;
    }
    .compteurs li {
      padding: 8px;
      font-size: 12px;
      letter-spacing: 0;
    }
    h2 {
      font-size: 16px;
      letter-spacing: 4px;
    }
  }
</style>
