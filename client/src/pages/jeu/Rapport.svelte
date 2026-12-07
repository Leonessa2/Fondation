<script lang="ts">
  // Le rapport d'un combat (D608), au dessin de la maquette « Rapport de combat »
  // (maquettes/principale/project/Combat.dc.html) : le bandeau de l'issue, le détail salve par salve (on
  // le lit en lecture, pas à pas, ou en cliquant une salve), le bilan par modèle et « Après le combat ».
  // Pas de butin ni de raid à plusieurs contre l'Essaim. Un raid entre planètes (D685) se lit du côté de
  // l'assaillant ou de la base raidée : état de la base, pillage, prime.
  import { onDestroy } from 'svelte';
  import { jeu, nomObjet } from '../../lib/base.svelte';
  import { coordonnees } from '../../lib/carte';
  import { niveauCombat, ouvrirReplay } from '../../lib/combat.svelte';
  import { cheminBatiment, cheminFlotte } from '../../lib/ecrans';
  import { nomFlotte } from '../../lib/flottes';
  import { duree, nombre, poids, remplir } from '../../lib/format';
  import { photoObjet } from '../../lib/images';
  import Lien from '../../lib/Lien.svelte';
  import {
    bilan,
    campDuJoueur,
    issue,
    journal,
    modeleUnite,
    modeles,
    neutralises,
    nomAdverse,
    pointsPerdus,
    prixReparation,
    santeModele,
  } from '../../lib/rapport';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue, instant }: { vue: VueBase; instant: number } = $props();

  const t = textes.jeu.rapport;
  const combat = $derived((vue.etat.combats ?? []).find((c) => c.instant === instant) ?? null);
  const n = $derived(combat?.salves.length ?? 0);
  const liste = $derived(combat ? modeles(vue, combat) : []);
  const lignes = $derived(combat ? bilan(vue, combat) : []);
  const plusFort = $derived(Math.max(1, ...lignes.map((l) => l.degats)));
  const fin = $derived(combat ? issue(combat) : null);

  // La lecture : une salve toutes les 1,5 s, comme la maquette.
  let salve = $state(0);
  let lecture = $state(true);
  const minuteur = setInterval(() => {
    if (!lecture) return;
    if (salve >= n) lecture = false;
    else salve += 1;
  }, 1500);
  onDestroy(() => clearInterval(minuteur));

  const date = new Intl.DateTimeFormat('fr-FR', { day: '2-digit', month: '2-digit', hour: '2-digit', minute: '2-digit' });
  const ligne = $derived.by(() => {
    if (!combat) return '';
    const quand = date.format(new Date(combat.instant * 1000));
    if (combat.raid) {
      const planete = (textes.jeu.planetes as Record<string, string>)[combat.raid.planete] ?? combat.raid.planete;
      return remplir(t.ligne_raid, { date: quand, attaquant: combat.raid.attaquant, cible: combat.raid.cible, planete });
    }
    if (combat.defense) return remplir(t.ligne_vague, { date: quand, n: niveauCombat(combat), base: jeu.nom });
    const lieu = combat.lieu ?? jeu.catalogue!.carte.ruches[combat.ruche];
    return remplir(t.ligne_ruche, { date: quand, flotte: nomFlotte(vue, combat.flotte), lieu: lieu ? coordonnees(lieu, 2) : '' });
  });
  const retour = $derived(
    combat && campDuJoueur(combat) === 'defenseur' ? cheminBatiment('perimetre') : cheminFlotte(combat?.flotte ?? 0),
  );
  /** Le nom d'un camp au-dessus de la scène : « Vous · nom », l'Essaim ou la base d'en face. */
  const nomCamp = (camp: 'assaillant' | 'defenseur') =>
    combat && campDuJoueur(combat) === camp ? remplir(t.vous, { nom: jeu.nom }) : combat ? nomAdverse(combat) : '';

  /** Les tirs de la salve affichée, pour les traits de la maquette (6 de chaque côté au plus). */
  const traits = $derived.by(() => {
    if (!combat || salve === 0) return [];
    const moi = campDuJoueur(combat);
    const tirs = (combat.salves[salve - 1] ?? []).filter((x) => x.touche);
    const de = (joueur: boolean) => tirs.filter((x) => (combat.unites[x.de].camp === moi) === joueur).slice(0, 6);
    return [
      ...de(true).map((_, i) => ({ y: 16 + i * 13 + (salve % 3) * 2, joueur: true, retard: i * 0.12 })),
      ...de(false).map((_, i) => ({ y: 22 + i * 13 + (salve % 2) * 3, joueur: false, retard: 0.3 + i * 0.12 })),
    ];
  });

  /** L'après-combat, comme les cartes de la maquette : un titre, une phrase, une valeur. */
  const apres = $derived.by(() => {
    if (!combat) return [];
    const liste: { titre: string; texte: string; valeur: string; ton: string }[] = [];
    if (combat.raid) {
      const r = combat.raid;
      const assaillant = campDuJoueur(combat) === 'assaillant';
      const pille = Object.entries(r.pille).filter(([, kg]) => (kg ?? 0) > 1e-6);
      const total = pille.reduce((somme, [, kg]) => somme + (kg ?? 0), 0);
      const baisse = r.base_apres_pct < r.base_avant_pct - 1e-9;
      liste.push({
        titre: t.etat_base,
        texte: t.etat_base_d,
        valeur: `${nombre(r.base_avant_pct)} % → ${nombre(r.base_apres_pct)} %`,
        ton: baisse ? (assaillant ? '#5fe0a0' : '#ff7a7a') : '#5fe0a0',
      });
      liste.push(
        total > 0
          ? {
              titre: t.pillage,
              texte: pille.map(([o, kg]) => `${nomObjet(o)} ${poids(kg ?? 0)}`).join(', '),
              valeur: `${assaillant ? '+' : '−'}${poids(total)}`,
              ton: assaillant ? '#5fe0a0' : '#ff7a7a',
            }
          : { titre: t.pillage, texte: t.pillage_vide, valeur: '', ton: '#ffb547' },
      );
      if (r.tombee) {
        const regles = jeu.catalogue!.flottes.combat.raid;
        liste.push({ titre: t.securisee, texte: remplir(t.securisee_d, { duree: duree(regles.securisee_s) }), valeur: '', ton: '#ffb547' });
      }
      if (assaillant && r.prime_tx > 0) {
        liste.push({ titre: t.prime_touchee, texte: remplir(t.prime_touchee_d, { cible: r.cible }), valeur: `+${nombre(r.prime_tx)} TX`, ton: '#5fe0a0' });
      }
      if (!assaillant && (baisse || total > 0)) {
        liste.push({ titre: t.recherche, texte: remplir(t.recherche_d, { attaquant: r.attaquant }), valeur: '', ton: '#43d1ff' });
      }
      const points = pointsPerdus(combat);
      if (points > 0.5) {
        liste.push({
          titre: t.reparations,
          texte: remplir(t.reparations_d, { points: nombre(points) }),
          valeur: `−${nombre(prixReparation(points))} TX`,
          ton: '#ffb547',
        });
      }
      if (assaillant && combat.flotte_detruite) liste.push({ titre: t.rapatriee, texte: t.rapatriee_d, valeur: '', ton: '#ff7a7a' });
      return liste;
    }
    if (combat.defense) {
      liste.push(
        combat.defense.degats_pct > 0.05
          ? { titre: t.base_touchee, texte: t.base_touchee_d, valeur: `+${nombre(combat.defense.degats_pct, 1)} %`, ton: '#ff7a7a' }
          : { titre: t.base_tenue, texte: t.base_tenue_d, valeur: '', ton: '#5fe0a0' },
      );
      return liste;
    }
    const regles = jeu.catalogue!.flottes.combat;
    liste.push(
      combat.ruche_detruite
        ? { titre: t.ruche_detruite, texte: remplir(t.ruche_detruite_d, { duree: duree(regles.repousse_s) }), valeur: '', ton: '#5fe0a0' }
        : { titre: t.ruche_debout, texte: t.ruche_debout_d, valeur: '', ton: '#ffb547' },
    );
    const points = pointsPerdus(combat);
    liste.push(
      points > 0.5
        ? {
            titre: t.reparations,
            texte: remplir(t.reparations_d, { points: nombre(points) }),
            valeur: `−${nombre(prixReparation(points))} TX`,
            ton: '#ffb547',
          }
        : { titre: t.reparations, texte: t.aucun_degat, valeur: '', ton: '#5fe0a0' },
    );
    if (combat.flotte_detruite) liste.push({ titre: t.rapatriee, texte: t.rapatriee_d, valeur: '', ton: '#ff7a7a' });
    return liste;
  });
</script>

{#if !combat}
  <section class="pnl vide"><p>{t.introuvable}</p></section>
{:else}
  <div class="rapport">
    <section class="pnl tete {fin?.ton}">
      <div class="titres">
        <Lien vers={retour} classe="retour">{t.retour}</Lien>
        <h1>
          {combat.raid
            ? remplir(t.titre_raid, { cible: combat.raid.cible })
            : combat.defense
              ? t.titre_vague
              : remplir(t.titre_ruche, { n: niveauCombat(combat) })}
        </h1>
        <span class="ligne">{ligne}</span>
      </div>
      <span class="issue">{fin?.texte}</span>
    </section>

    <h2 class="ttl">{remplir(t.detail, { n })}</h2>
    <section class="pnl scene">
      <div class="lueurs" aria-hidden="true"></div>
      <div class="lbl haut-g">{nomCamp('assaillant')}</div>
      <div class="lbl haut-d">{nomCamp('defenseur')}</div>
      <div class="round"><span class="lbl">{t.salve}</span><b>{salve} / {n}</b></div>
      {#each ['assaillant', 'defenseur'] as const as camp (camp)}
        <div class="colonne {camp}">
          {#each liste.filter((m) => m.camp === camp) as m (m.cle)}
            {@const sante = santeModele(combat, m, salve)}
            {@const tombes = neutralises(combat, m, salve)}
            {@const modele = modeleUnite(vue, combat, m.unites[0])}
            {@const photo = modele
              ? photoObjet(modele)
              : combat.unites[m.unites[0]].genre === 'tour'
                ? photoObjet('tourelle_0')
                : undefined}
            <div class="unite" class:joueur={m.joueur} class:hors={tombes === m.unites.length}>
              {#if photo}
                <span class="image">
                  <img src={photo} alt="" />
                  {#if tombes === m.unites.length}<span class="neutre">{t.neutralise}</span>{/if}
                </span>
              {/if}
              <span class="infos">
                <b>{m.nom} <span class="nb">×{m.unites.length}</span></b>
                <span class="barre"><span style:width="{sante * 100}%"></span></span>
                <span class="pv">
                  {remplir(t.sante, { pct: nombre(sante * 100), restants: m.unites.length - tombes, total: m.unites.length })}
                </span>
              </span>
            </div>
          {/each}
        </div>
      {/each}
      {#key salve}
        {#each traits as trait, i (i)}
          <span
            class="trait"
            class:adverse={!trait.joueur}
            class:inverse={(campDuJoueur(combat) === 'assaillant') !== trait.joueur}
            style:top="{trait.y}%"
            style:animation-delay="{trait.retard}s"
            aria-hidden="true"
          ></span>
        {/each}
      {/key}
      <div class="commandes">
        <button class="pas" aria-label={t.debut} title={t.debut} onclick={() => ((salve = 0), (lecture = true))}>
          <svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M6 5h2v14H6zM20 5v14L9 12z" /></svg>
        </button>
        <button
          class="lire"
          aria-label={lecture ? t.pause : t.lecture}
          title={lecture ? t.pause : t.lecture}
          onclick={() => {
            if (!lecture && salve >= n) salve = 0;
            lecture = !lecture;
          }}
        >
          <svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
            <path d={lecture ? 'M7 5h4v14H7zM13 5h4v14h-4z' : 'M7 4l13 8-13 8z'} />
          </svg>
        </button>
        <button class="pas" aria-label={t.suivante} title={t.suivante} onclick={() => ((salve = Math.min(n, salve + 1)), (lecture = false))}>
          <svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M16 5h2v14h-2zM4 5v14l11-7z" /></svg>
        </button>
        <div class="crans">
          {#each { length: n + 1 }, i (i)}
            <button
              class:passe={i <= salve}
              aria-label={remplir(t.aller, { n: i })}
              onclick={() => ((salve = i), (lecture = false))}
            ></button>
          {/each}
        </div>
        <span class="journal">{journal(vue, combat, salve)}</span>
      </div>
    </section>

    <div class="bas">
      <section class="pnl bilan">
        <h2 class="ttl">{t.bilan}</h2>
        <div class="lbl rangee entete">
          <span>{t.modele}</span><span>{t.camp}</span><span>{t.engages}</span><span>{t.neutralises}</span><span>{t.restants}</span><span>{t.infliges}</span>
        </div>
        {#each lignes as l (l.modele.cle)}
          <div class="rangee" class:joueur={l.modele.joueur}>
            <b>{l.modele.nom}</b>
            <span class="camp">{l.modele.joueur ? t.camp_vous : combat.raid ? nomAdverse(combat) : t.camp_essaim}</span>
            <span class="mono">{l.engages}</span>
            <span class="mono" class:perte={l.neutralises > 0}>{l.neutralises || '—'}</span>
            <span class="mono">{l.restants}</span>
            <span class="degats">
              <span class="jauge"><span style:width="{(l.degats / plusFort) * 100}%"></span></span>
              <span class="mono">{nombre(l.degats)}</span>
            </span>
          </div>
        {/each}
      </section>

      <section class="pnl apres">
        <h2 class="ttl">{t.apres}</h2>
        {#each apres as a (a.titre)}
          <div class="carte" style:border-left-color={a.ton}>
            <span class="mots"><b style:color={a.ton}>{a.titre}</b><span>{a.texte}</span></span>
            {#if a.valeur}<span class="mono valeur" style:color={a.ton}>{a.valeur}</span>{/if}
          </div>
        {/each}
        <button class="btn plein" onclick={() => ouvrirReplay(vue, combat)}>{t.revoir}</button>
      </section>
    </div>
  </div>
{/if}

<style>
  .rapport {
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding: 22px 24px 28px;
  }
  .pnl {
    background: rgba(4, 10, 22, 0.78);
    border: 1px solid rgba(120, 190, 255, 0.2);
  }
  .vide {
    margin: 24px;
    padding: 20px;
    color: #c9dbef;
  }
  .ttl {
    margin: 0;
    font: 700 13px var(--titre);
    letter-spacing: 3px;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  .lbl {
    font: 600 10px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  .mono {
    font-family: var(--mono);
  }

  /* Le bandeau : l'issue à droite, verte, rouge ou orange. */
  .tete {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 22px;
    padding: 16px 20px;
    --ton: #5fe0a0;
    border-color: color-mix(in srgb, var(--ton) 35%, transparent);
  }
  .tete.defaite {
    --ton: #ff7a7a;
  }
  .tete.repli {
    --ton: #ffb547;
  }
  .titres {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .titres :global(.retour) {
    font: 700 12px var(--titre);
    letter-spacing: 4px;
    text-transform: uppercase;
    color: #43d1ff;
    text-decoration: none;
  }
  .titres :global(.retour:hover) {
    color: #fff;
  }
  h1 {
    margin: 0;
    font: 700 34px var(--titre);
    letter-spacing: 5px;
    line-height: 1;
    text-transform: uppercase;
    color: #e8f3ff;
  }
  .ligne {
    font-size: 13px;
    color: #c9dbef;
  }
  .issue {
    margin-left: auto;
    padding: 8px 18px;
    border: 1px solid var(--ton);
    background: color-mix(in srgb, var(--ton) 8%, transparent);
    color: var(--ton);
    font: 700 22px var(--titre);
    letter-spacing: 6px;
    text-transform: uppercase;
  }

  /* Le détail : les deux camps face à face, la salve au milieu, la lecture en bas. */
  .scene {
    position: relative;
    height: 340px;
    overflow: hidden;
  }
  .lueurs {
    position: absolute;
    inset: 0;
    background:
      radial-gradient(ellipse at 15% 50%, rgba(67, 209, 255, 0.14), transparent 45%),
      radial-gradient(ellipse at 85% 50%, rgba(255, 140, 60, 0.14), transparent 45%);
  }
  .haut-g {
    position: absolute;
    left: 16px;
    top: 12px;
  }
  .haut-d {
    position: absolute;
    right: 16px;
    top: 12px;
  }
  .round {
    position: absolute;
    left: 50%;
    top: 10px;
    transform: translateX(-50%);
    display: flex;
    flex-direction: column;
    align-items: center;
  }
  .round b {
    font: 26px var(--mono);
    color: #e8f3ff;
  }
  .colonne {
    position: absolute;
    top: 50px;
    bottom: 60px;
    display: flex;
    flex-direction: column;
    justify-content: space-around;
  }
  .colonne.assaillant {
    left: 28px;
  }
  .colonne.defenseur {
    right: 28px;
  }
  .unite {
    --c: #ff9a3d;
    display: flex;
    align-items: center;
    gap: 10px;
    transition: opacity 0.6s;
  }
  .unite.joueur {
    --c: #43d1ff;
  }
  .defenseur .unite {
    flex-direction: row-reverse;
  }
  .unite.hors {
    opacity: 0.45;
  }
  .image {
    position: relative;
    width: 84px;
    height: 60px;
    flex-shrink: 0;
  }
  .image img {
    width: 100%;
    height: 100%;
    object-fit: contain;
    mix-blend-mode: screen;
    filter: drop-shadow(0 0 8px var(--c));
  }
  .defenseur .image img {
    transform: scaleX(-1);
  }
  .neutre {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    background: rgba(2, 6, 14, 0.55);
    color: #ff7a7a;
    font: 700 12px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
  }
  .infos {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 110px;
    align-items: flex-start;
  }
  .defenseur .infos {
    align-items: flex-end;
  }
  .infos b {
    font: 700 14px var(--titre);
    letter-spacing: 1.5px;
    color: #e8f3ff;
  }
  .nb {
    font-family: var(--mono);
    color: var(--c);
  }
  .barre {
    width: 110px;
    height: 5px;
    background: rgba(255, 255, 255, 0.1);
  }
  .barre span {
    display: block;
    height: 100%;
    background: var(--c);
    transition: width 0.8s;
  }
  .defenseur .barre span {
    margin-left: auto;
  }
  .pv {
    font: 10px var(--mono);
    color: #8fb0d3;
  }
  .trait {
    position: absolute;
    left: 27%;
    width: 46%;
    height: 2px;
    background: linear-gradient(90deg, transparent, #43d1ff, #fff);
    box-shadow: 0 0 8px #43d1ff;
    transform-origin: left center;
    opacity: 0;
    animation: tir 0.9s ease-out forwards;
  }
  .trait.adverse {
    background: linear-gradient(90deg, transparent, #ff9a3d, #fff);
    box-shadow: 0 0 8px #ff9a3d;
  }
  .trait.inverse {
    transform-origin: right center;
    background: linear-gradient(270deg, transparent, #ff9a3d, #fff);
  }
  .trait.inverse:not(.adverse) {
    background: linear-gradient(270deg, transparent, #43d1ff, #fff);
  }
  @keyframes tir {
    0% {
      opacity: 0;
      transform: scaleX(0);
    }
    25% {
      opacity: 1;
    }
    100% {
      opacity: 0;
      transform: scaleX(1);
    }
  }
  .commandes {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    height: 50px;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 14px;
    background: rgba(2, 6, 14, 0.75);
    border-top: 1px solid rgba(120, 190, 255, 0.15);
  }
  .pas {
    width: 32px;
    height: 32px;
    display: flex;
    align-items: center;
    justify-content: center;
    background: transparent;
    border: 1px solid rgba(120, 190, 255, 0.12);
    color: #c9dbef;
    cursor: pointer;
  }
  .lire {
    width: 36px;
    height: 36px;
    display: flex;
    align-items: center;
    justify-content: center;
    border: 0;
    border-radius: 50%;
    background: #43d1ff;
    color: #03101c;
    cursor: pointer;
  }
  .crans {
    flex: 1;
    display: flex;
    gap: 4px;
  }
  .crans button {
    flex: 1;
    height: 8px;
    padding: 0;
    border: 0;
    background: rgba(120, 190, 255, 0.15);
    cursor: pointer;
  }
  .crans button.passe {
    background: #43d1ff;
  }
  .journal {
    min-width: 320px;
    max-width: 46%;
    font-size: 13px;
    color: #c9dbef;
  }

  /* Le bas : le bilan par modèle à gauche, l'après-combat à droite. */
  .bas {
    display: grid;
    grid-template-columns: minmax(0, 1.4fr) minmax(0, 1fr);
    gap: 16px;
    align-items: start;
  }
  .bilan .ttl {
    padding: 12px 14px;
  }
  .rangee {
    --c: #ff9a3d;
    display: grid;
    grid-template-columns: 1.6fr 90px 0.7fr 0.7fr 0.7fr 1fr;
    gap: 10px;
    align-items: center;
    padding: 7px 14px;
    border-bottom: 1px solid rgba(120, 190, 255, 0.06);
    color: #e8f3ff;
  }
  .rangee.joueur {
    --c: #43d1ff;
  }
  .rangee.entete {
    padding: 8px 14px;
    border-top: 1px solid rgba(120, 190, 255, 0.12);
    border-bottom: 1px solid rgba(120, 190, 255, 0.12);
  }
  .rangee b {
    font: 700 14px var(--titre);
    letter-spacing: 1px;
  }
  .camp {
    font: 700 11px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
    color: var(--c);
  }
  .perte {
    color: #ff7a7a;
  }
  .degats {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .jauge {
    flex: 1;
    height: 5px;
    background: rgba(255, 255, 255, 0.08);
  }
  .jauge span {
    display: block;
    height: 100%;
    background: var(--c);
  }
  .degats .mono {
    width: 52px;
    font-size: 12px;
    text-align: right;
  }
  .apres {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px;
  }
  .carte {
    display: flex;
    align-items: flex-start;
    gap: 10px;
    padding: 8px 10px;
    background: rgba(2, 6, 14, 0.5);
    border-left: 3px solid;
  }
  .mots {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .mots b {
    font: 700 13px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
  }
  .mots span {
    font-size: 12px;
    line-height: 1.45;
    color: #c9dbef;
  }
  .valeur {
    font-size: 13px;
    white-space: nowrap;
  }
  @media (max-width: 900px) {
    .bas {
      grid-template-columns: 1fr;
    }
    .journal {
      display: none;
    }
    h1 {
      font-size: 24px;
    }
  }
</style>
