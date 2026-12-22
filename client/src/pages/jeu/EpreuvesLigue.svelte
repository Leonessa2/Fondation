<script lang="ts">
  // D1549, D1550 : les épreuves de ligue de la semaine, un des deux onglets de l'EDG (l'autre : la guerre des drapeaux). En haut les planètes
  // face à face, par leurs étoiles ; puis l'épreuve de la semaine de ma ligue, à relever en un clic ; puis celles des autres
  // ligues, à essayer. Le moteur du navigateur fabrique et juge les mêmes épreuves que le serveur.
  import { onMount } from 'svelte';
  import { api } from '../../lib/api';
  import { jeu } from '../../lib/base.svelte';
  import { nomGenre } from '../../lib/combat.svelte';
  import { epreuves } from '../../lib/epreuves';
  import { atteint, COULEURS, LIGUES, maSemaine, mots, NOMS, titre } from '../../lib/epreuves-ligue';
  import { nombre, remplir } from '../../lib/format';
  import { BANNIERES } from '../../lib/images';
  import { chargerMoteur, type Moteur } from '../../lib/moteur';
  import { monnaie } from '../../lib/monnaie.svelte';
  import textes from '../../textes/fr.json';
    import type { EpreuveSemaine } from '../../types/EpreuveSemaine';
  import type { Ligue } from '../../types/Ligue';
  import type { PageEtoiles } from '../../types/PageEtoiles';
  import type { VueBase } from '../../types/VueBase';
  import EpreuveOuverte from './EpreuveOuverte.svelte';
  import EtoilesLigue from './EtoilesLigue.svelte';
  import { echeance } from './institutions';
  import MontageEpreuve from './MontageEpreuve.svelte';
  import MontagesWorker from './MontagesWorker.svelte';
  import Panne from './Panne.svelte';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.semaine_ligues;
  const te = textes.jeu.epreuves_ligue;
  const planetes: Record<string, string> = textes.jeu.planetes;
  const regles = $derived(jeu.catalogue!.epreuves_ligue);
  const maLigue = $derived(vue.etat.ligue ?? null);

  let page = $state.raw<PageEtoiles | null>(null);
  let erreur = $state(false);
  let maintenant = $state(0);
  /** L'instant des épreuves : il ne bouge qu'avec la semaine, une épreuve ouverte n'est pas refaite à chaque relecture. */
  let instant = $state(0);
  let moteur = $state.raw<Moteur | null>(null);
  const lire = () =>
    api
      .etoilesLigue()
      .then((e) => {
        if (page?.semaine !== e.semaine) instant = e.maintenant;
        page = e;
        maintenant = e.maintenant;
        erreur = false;
      })
      .catch(() => (erreur = true));
  onMount(() => {
    void lire();
    void chargerMoteur().then((m) => (moteur = m));
    const tic = setInterval(() => (maintenant += 1), 1000);
    return () => clearInterval(tic);
  });

  const TEINTES: Record<string, string> = { teide: '#43d1ff', aliare: '#e0803a', celean: '#b8ccff' };
  const teinte = (p: string) => TEINTES[p] ?? '#8fb0d3';
  const nomPlanete = (p: string) => planetes[p] ?? p;
  const nomLigue = (l: Ligue) => NOMS[l].nom;

  const semaine = $derived<EpreuveSemaine[]>(moteur && instant > 0 ? LIGUES.flatMap((l) => moteur!.epreuveLigue(l, instant) ?? []) : []);
  const mienne = $derived(semaine.find((e) => e.ligue === maLigue) ?? null);
  const autres = $derived(semaine.filter((e) => e.ligue !== maLigue));
  const fait = $derived(maSemaine(vue, mienne));
  const gagnees = $derived(mienne && fait ? fait.valeurs.map((v, i) => atteint(mienne!, i, v)) : [false, false, false]);
  const prime = $derived(`${nombre(regles.etoile_tx)} ${monnaie.sigle}`);

  /** Une ligne qui dit l'épreuve : la horde, les postes, les marchés, les gares ou la pièce. */
  function resume(e: EpreuveSemaine): string {
    return e.enonce.genre === 'assaut' ? e.enonce.ennemis.map(([g, n]) => `${n} ${nomGenre(g, n)}`).join(', ') : mots(e.ligue).quoi;
  }
  const IMAGES: Record<Ligue, string | undefined> = { raider: BANNIERES.chantier, trader: BANNIERES.quai, worker: BANNIERES.faconneuse, support: BANNIERES.perimetre, logistic: BANNIERES.entrepot };

  let ouverte = $state<Ligue | null>(null);
  const choisie = $derived(semaine.find((e) => e.ligue === ouverte) ?? null);
  const montage = $derived.by(() => {
    const en = choisie?.enonce;
    return en?.genre === 'montage' ? (epreuves(vue).find((x) => x.fiche.piece === en.piece) ?? null) : null;
  });
  const fermer = () => (ouverte = null);

  const max = $derived(page ? Math.max(1, ...page.semaines.flatMap((s) => s.camps.map((c) => c.etoiles))) : 1);
  const derniere = $derived(page?.semaines[0]);
  const plafond = $derived(regles.meilleurs * 3 * LIGUES.length);
</script>

{#snippet etoile(taille: number)}
  <svg class="etoile" width={taille} height={taille} viewBox="0 0 24 24" aria-hidden="true"><path d="M12 2.6l2.9 6.1 6.6.9-4.8 4.6 1.2 6.6L12 17.6l-5.9 3.2 1.2-6.6L2.5 9.6l6.6-.9z" /></svg>
{/snippet}

{#if erreur}
  <Panne texte={t.erreur} relire={lire} />
{:else if !page || !moteur}
  <p class="vide">{t.charge}</p>
{:else}
  <div class="edg">
    <section class="face">
      {#each page.camps as c (c.planete)}
        <div class="camp" class:moi={c.planete === page.planete} style:--c={teinte(c.planete)}>
          <span>{c.planete === page.planete ? t.ma_planete : t.adversaire}</span>
          <b>{nomPlanete(c.planete)}</b>
          <strong>{@render etoile(30)}{c.etoiles}<small>{remplir(t.etoiles_sur, { n: plafond })}</small></strong>
          <i class="part"><i style:width="{(c.etoiles / plafond) * 100}%"></i></i>
        </div>
      {/each}
      <div class="reste">
        <span>{t.semaine}</span>
        <b>{echeance(page.cloture - maintenant)}</b>
        <small>{t.cloture} {echeance(page.cloture - maintenant)}</small>
      </div>
    </section>

    {#if mienne}
      {@const e = mienne}
      <section class="une" style:--c={COULEURS[e.ligue]} style:--image="url({IMAGES[e.ligue]})">
        <div class="dit">
          <p class="sur">{te.ta_ligue} · {nomLigue(e.ligue)}</p>
          <h3>{titre(e)}</h3>
          <p class="quoi">{mots(e.ligue).quoi}</p>
          {#if e.enonce.genre === 'assaut'}<p class="quoi fort">{resume(e)}</p>{/if}
          <button class="btn plein grand" onclick={() => (ouverte = e.ligue)}>{fait ? te.ameliorer : te.relever}</button>
          <p class="prime">{gagnees.every(Boolean) ? te.parfaite : remplir(te.prime, { tx: prime })}</p>
        </div>
        <div class="but"><EtoilesLigue epreuve={e} {gagnees} mieux={fait?.valeurs ?? null} /></div>
      </section>
    {:else}
      <p class="sans">{(vue.etat.batiments.commandement?.niveau ?? 0) >= jeu.catalogue!.ligues.niveau_commandement ? te.choisir : remplir(te.sans_ligue, { n: jeu.catalogue!.ligues.niveau_commandement })}</p>
    {/if}

    <section>
      <h4>{mienne ? te.autres : te.toutes}</h4>
      <ul class="autres">
        {#each autres as e (e.ligue)}
          <li style:--c={COULEURS[e.ligue]} style:--image="url({IMAGES[e.ligue]})">
            <button onclick={() => (ouverte = e.ligue)}>
              <span class="sur">{nomLigue(e.ligue)}</span>
              <b>{titre(e)}</b>
              <span class="quoi">{resume(e)}</span>
              <span class="essai">{te.essayer}</span>
            </button>
          </li>
        {/each}
      </ul>
    </section>

    {#if maLigue === 'worker'}<MontagesWorker {vue} />{/if}

    <div class="cols">
      <section>
        <h4>{remplir(t.meilleurs, { planete: nomPlanete(page.planete) })}</h4>
        <ul class="ligues">
          {#each LIGUES as l (l)}
            {@const siens = page.colons.filter((c) => c.ligue === l)}
            <li style:--c={COULEURS[l]}>
              <b class="ligue">{nomLigue(l)}</b>
              <span class="noms">
                {#each siens as c (c.nom)}<span class:moi={c.moi}>{c.moi ? t.toi : c.nom} <em>{@render etoile(13)}{c.etoiles}</em></span>{:else}<span class="rien">{t.personne}</span>{/each}
              </span>
            </li>
          {/each}
        </ul>
        <p class="note">{remplir(t.meilleurs_note, { n: regles.meilleurs })}</p>
      </section>

      <section>
        <h4>{t.rapporte}</h4>
        <p class="note">{t.rapporte_texte}</p>
        <ul class="gains">
          {#each regles.gains_tx as tx, i (i)}
            <li><b>{t.rapporte_rangs[i]}</b><span>{nombre(tx)} {monnaie.sigle}</span></li>
          {/each}
        </ul>
        <p class="note">{t.rapporte_note}</p>
      </section>

      <section>
        <h4>{t.precedentes}</h4>
        {#if derniere}
          <div class="barres">
            {#each [...page.semaines].reverse() as s (s.semaine)}
              <div class="paquet">
                <div class="haut">
                  {#each s.camps as c (c.planete)}
                    <span class="barre" style:height="{(c.etoiles / max) * 100}%" style:background={teinte(c.planete)} title="{nomPlanete(c.planete)} · {c.etoiles}"></span>
                  {/each}
                </div>
                <span>{remplir(t.s, { n: s.semaine })}</span>
              </div>
            {/each}
          </div>
          <p class="note">{remplir(derniere.gagnante ? t.gagnee : t.egalite, { n: derniere.semaine, planete: nomPlanete(derniere.gagnante ?? '') })}{#if derniere.gain_tx > 0}{remplir(t.recu, { planete: nomPlanete(page.planete), tx: `${nombre(derniere.gain_tx)} ${monnaie.sigle}` })}{/if}</p>
        {:else}
          <p class="note">{t.aucune_semaine}</p>
        {/if}
      </section>
    </div>
  </div>

  {#if choisie && montage}
    <MontageEpreuve {vue} epreuve={montage} essai={maLigue !== 'worker'} records={{}} relire={lire} {fermer} />
  {:else if choisie}
    {#key ouverte}
      <EpreuveOuverte {vue} epreuve={choisie} {moteur} {instant} depart={maSemaine(vue, choisie)?.reponse ?? null} relire={lire} {fermer} />
    {/key}
  {/if}
{/if}

<style>
  .vide {
    color: #8fb0d3;
  }
  .edg {
    display: flex;
    flex-direction: column;
    gap: 30px;
    padding: 0 14px 24px 18px;
  }
  :global(.etroit) .edg {
    padding: 0 12px 20px;
  }
  h4 {
    margin: 0 0 12px;
    font: 700 22px/1.1 var(--titre);
    color: #fff;
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .etoile {
    flex: none;
    fill: #f2c14e;
  }
  .face {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr)) auto;
    gap: 28px;
    align-items: end;
    padding: 16px 18px;
    background: rgba(4, 10, 22, 0.84);
  }
  .camp,
  .reste {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 0;
    font-size: 14px;
    color: #9db9d8;
  }
  .camp b {
    font: 700 24px/1.1 var(--titre);
    color: var(--c);
  }
  .camp strong {
    display: flex;
    align-items: center;
    gap: 8px;
    font: 700 42px/1 var(--titre);
    color: #fff;
  }
  .camp small {
    align-self: flex-end;
    padding-bottom: 5px;
    font: 500 15px var(--corps);
    color: #9db9d8;
  }
  .part {
    display: block;
    height: 4px;
    margin-top: 6px;
    background: rgba(143, 176, 211, 0.18);
  }
  .part i {
    display: block;
    height: 100%;
    background: var(--c);
  }
  .reste b {
    font: 700 28px/1.1 var(--titre);
    white-space: nowrap;
    color: #ffb547;
  }
  .reste small {
    display: none;
  }
  .une {
    display: grid;
    grid-template-columns: minmax(0, 1.25fr) minmax(280px, 1fr);
    gap: 32px;
    align-items: center;
    padding: 28px 28px 24px;
    border: 1px solid color-mix(in srgb, var(--c) 45%, transparent);
    background: linear-gradient(90deg, rgba(4, 9, 20, 0.9) 30%, rgba(4, 9, 20, 0.72)), var(--image) center / cover;
  }
  .dit {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
  }
  .sur {
    margin: 0;
    font-size: 15px;
    color: var(--c);
  }
  h3 {
    margin: 4px 0 8px;
    font: 700 38px/1.05 var(--titre);
    color: #fff;
  }
  .une .quoi {
    margin: 0 0 6px;
    font-size: 16px;
    line-height: 1.5;
    color: #d3e2f3;
  }
  .une .fort {
    color: #ffc2bf;
  }
  .grand {
    min-width: 240px;
    min-height: 52px;
    margin-top: 14px;
  }
  .prime {
    margin: 8px 0 0;
    font-size: 14px;
    color: #ffd98a;
  }
  .sans {
    margin: 0;
    padding: 16px 18px;
    border: 1px solid rgba(255, 181, 71, 0.4);
    background: rgba(4, 10, 22, 0.72);
    font-size: 16px;
    line-height: 1.5;
    color: #ffe0b0;
  }
  .autres {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(210px, 1fr));
    gap: 12px;
  }
  .autres button {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 4px;
    width: 100%;
    height: 100%;
    min-height: 172px;
    padding: 14px;
    border: 1px solid rgba(120, 190, 255, 0.2);
    background: linear-gradient(rgba(4, 9, 20, 0.62), rgba(4, 9, 20, 0.92) 62%), var(--image) center / cover;
    color: #e8f3ff;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .autres button:hover,
  .autres button:focus-visible {
    border-color: var(--c);
  }
  .autres .sur {
    font-size: 14px;
  }
  .autres b {
    font: 600 20px/1.15 var(--titre);
  }
  .autres .quoi {
    font-size: 14px;
    line-height: 1.4;
    color: #c0d2e6;
  }
  .essai {
    margin-top: auto;
    padding-top: 8px;
    font-size: 14px;
    font-weight: 600;
    color: var(--c);
  }
  .cols {
    display: grid;
    grid-template-columns: minmax(0, 1.4fr) minmax(0, 1fr) minmax(0, 1fr);
    gap: 30px;
  }
  .ligues li {
    display: flex;
    gap: 14px;
    padding: 9px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.14);
    font-size: 15px;
    line-height: 1.4;
  }
  .ligue {
    flex: 0 0 84px;
    font-weight: 600;
    color: var(--c);
  }
  .noms {
    display: flex;
    flex-wrap: wrap;
    gap: 2px 16px;
    min-width: 0;
    color: #e8f3ff;
  }
  .noms em {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    font-style: normal;
    color: #ffd97a;
  }
  .moi {
    font-weight: 700;
  }
  .rien {
    color: #8fa9c6;
  }
  .note {
    margin: 10px 0 0;
    font-size: 14px;
    line-height: 1.5;
    color: #b9cbe0;
  }
  .gains {
    margin-top: 10px;
  }
  .gains li {
    display: flex;
    justify-content: space-between;
    padding: 9px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.14);
    font-size: 15px;
    color: #ffd98a;
  }
  .gains b {
    font-weight: 600;
    color: #e8f3ff;
  }
  .barres {
    display: flex;
    gap: 14px;
    height: 120px;
  }
  .paquet {
    display: flex;
    flex: 1;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    font-size: 13px;
    color: #9db9d8;
  }
  .haut {
    display: flex;
    flex: 1;
    align-items: flex-end;
    justify-content: center;
    gap: 3px;
    width: 100%;
  }
  .barre {
    width: 12px;
    min-height: 2px;
  }
  @media (max-width: 1100px) {
    .cols {
      grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    }
    .cols section:first-child {
      grid-column: 1 / -1;
    }
  }
  @media (max-width: 760px) {
    .edg {
      gap: 24px;
    }
    .face {
      grid-template-columns: repeat(3, minmax(0, 1fr));
      gap: 14px 12px;
      padding: 12px;
    }
    .camp > span {
      display: none;
    }
    .camp b {
      font-size: 18px;
    }
    .camp strong {
      gap: 5px;
      font-size: 30px;
    }
    .camp strong :global(svg) {
      width: 20px;
      height: 20px;
    }
    .camp small {
      display: none;
    }
    .reste {
      grid-column: 1 / -1;
      order: -1;
    }
    .reste b {
      display: none;
    }
    .reste small {
      display: block;
      font-size: 16px;
      color: #ffb547;
    }
    .une {
      grid-template-columns: minmax(0, 1fr);
      gap: 20px;
      padding: 18px 14px;
    }
    h3 {
      font-size: 30px;
    }
    .grand {
      width: 100%;
    }
    .autres {
      grid-template-columns: minmax(0, 1fr);
    }
    .autres button {
      min-height: 0;
    }
    .cols {
      grid-template-columns: minmax(0, 1fr);
      gap: 24px;
    }
  }
</style>
