<script lang="ts">
  // Le Parlement de la planète (BIBLE §12.3, D23, D649), à la Capitale, au dessin de la maquette
  // « Capitale · Parlement » : à gauche la session (cycle de 7 jours) et les lois avec leurs options,
  // les voix et le quorum ; à droite le Trésor public et les citoyens actifs. Pas d'Ambassade (D824) :
  // toute la politique passe par les votes. Pas encore : propositions libres.
  import { onMount } from 'svelte';
  import { api, ErreurApi } from '../../lib/api';
  import { annoncer, jeu } from '../../lib/base.svelte';
  import { nombre, pourMille, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { Parlement } from '../../types/Parlement';
  import type { LoiSession } from '../../types/LoiSession';
  import { echeance } from './institutions';

  const t = textes.jeu.parlement;
  /** Les points du grade Major (D687) : le palier par défaut du programme d'aide (D876). */
  const MAJOR = jeu.catalogue!.flottes.combat.raid.points_major;
  const noms: Record<string, { titre: string; texte: string }> = t.lois;
  const planetes: Record<string, string> = textes.jeu.planetes;

  let session = $state<Parlement | null>(null);
  let erreur = $state(false);
  let envoi = $state(false);
  onMount(() => {
    api
      .parlement()
      .then(recevoir)
      .catch(() => (erreur = true));
  });

  const PHASES = [0, 0, 0, 1, 1, 1, 2];
  const phase = $derived(session ? PHASES[session.jour] : 0);
  // L'ouverture du vote (J4), en compte à rebours (D746).
  const ouvre = $derived(session ? echeance(session.cloture - 3 * 86400 - session.maintenant) : '');

  function libelle(loi: LoiSession, i: number): string {
    const v = loi.options[i];
    // D1161 : les lois du front, une valeur nommée par option.
    const nommee = (t.valeurs as Record<string, Record<string, string>>)[loi.id]?.[String(v)];
    if (nommee) return nommee;
    if (loi.id === 'traders_etrangers') return v ? t.ouvertes : t.fermees;
    if (loi.id === 'prime_support') return v ? remplir(t.prime_tx_h, { tx: String(v) }) : t.sans_prime;
    if (loi.id === 'taxe_superviseurs') return `${pourMille(v)} %`;
    // D876 : le palier de sortie du programme d'aide, en points (1 500 : le grade Major).
    if (loi.id === 'aide_nouveaux') return remplir(v === MAJOR ? t.aide_major : t.aide_points, { n: nombre(v) });
    return `${v} %`;
  }
  const total = (loi: LoiSession) => loi.voix.reduce((a, b) => a + b, 0);
  const pct = (loi: LoiSession, i: number) => (total(loi) ? Math.round((loi.voix[i] * 100) / total(loi)) : 0);

  function recevoir(p: Parlement) {
    session = p;
  }

  async function voter(loi: LoiSession, choix: number) {
    if (!session?.vote_ouvert || envoi) return;
    envoi = true;
    try {
      recevoir(await api.voter({ loi: loi.id, choix }));
      annoncer({ genre: 'succes', texte: remplir(t.vote_fait, { option: libelle(loi, choix) }) });
    } catch (e) {
      const refus: Record<string, string> = textes.jeu.refus;
      annoncer({ genre: 'erreur', texte: (e instanceof ErreurApi && refus[e.code]) || t.vote_rate });
    } finally {
      envoi = false;
    }
  }
</script>

{#if erreur}
  <p class="charge">{t.erreur}</p>
{:else if session === null}
  <p class="charge" role="status">{t.charge}</p>
{:else}
  {@const s = session}
  {@const plus = Math.max(1, ...s.tresor_jours.map(([e, v]) => Math.max(e, v)))}
  <div class="cols">
    <div class="gauche">
      <section class="glass cycle">
        <div class="tete">
          <span class="lbl">{remplir(t.session, { n: s.session })}</span>
          <strong>{t.phases[phase]}</strong>
          <span class="mono">
            {#if phase === 1}
              {remplir(t.cloture_dans, { temps: echeance(s.cloture - s.maintenant) })}
            {:else if phase === 0}
              {remplir(t.vote_dans, { temps: ouvre })}
            {:else}
              {remplir(t.prochaine_dans, { temps: echeance(s.fin - s.maintenant) })}
            {/if}
          </span>
        </div>
        <div class="jours">
          {#each [0, 1, 2, 3, 4, 5, 6] as j (j)}
            <div class="jour" class:passe={j < s.jour} class:aujourdhui={j === s.jour}>
              <span class="barre"></span>
              <span class="mono">J{j + 1} · {t.etapes[PHASES[j]]}</span>
            </div>
          {/each}
        </div>
        <div class="legende">
          <span><b>J1–J3</b> {t.legende[0]}</span>
          <span><b>J4–J6</b> {t.legende[1]}</span>
          <span><b>J7</b> {t.legende[2]}</span>
        </div>
      </section>

      {#each s.lois as loi (loi.id)}
        {@const atteint = total(loi) >= s.quorum}
        <article class="glass loi">
          <div class="entete">
            <div>
              <h3>{remplir(noms[loi.id]?.titre ?? loi.id, { planete: planetes[s.planete] ?? s.planete })}</h3>
              <span class="texte">{remplir(noms[loi.id]?.texte ?? '', { planete: planetes[s.planete] ?? s.planete })}</span>
              <span class="vigueur">{remplir(t.en_vigueur, { option: libelle(loi, loi.en_vigueur) })}</span>
            </div>
            <span class="quorum">
              <span class="lbl">{remplir(t.quorum, { n: s.quorum })}</span>
              <!-- D746 : avant le vote, le quorum se dit sans alarme. -->
              <b class="mono" class:ok={atteint} class:neutre={!atteint && !s.vote_ouvert}>
                {remplir(atteint ? t.quorum_atteint : t.quorum_non, { n: total(loi) })}
              </b>
            </span>
          </div>
          <!-- D746 : vote fermé, un cadenas sur chaque choix et ses voix (plus de double pourcentage). -->
          <div class="options" class:verrou={!s.vote_ouvert}>
            {#each loi.options as _, i (i)}
              {@const mien = loi.mon_vote === i}
              <button
                class="option"
                class:mien
                aria-pressed={mien}
                disabled={!s.vote_ouvert || envoi || jeu.occupe}
                onclick={() => void voter(loi, i)}
              >
                <span class="anneau" aria-hidden="true">
                  {#if s.vote_ouvert}
                    <span></span>
                  {:else}
                    <svg viewBox="0 0 24 24" width="13" height="13" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><rect x="5" y="11" width="14" height="10" rx="2" /><path d="M8 11V8a4 4 0 0 1 8 0v3" /></svg>
                  {/if}
                </span>
                <span class="jauge"><span style:width="{pct(loi, i)}%"></span></span>
                <span class="nom">{libelle(loi, i)}{mien ? t.mon_vote : ''}</span>
                <span class="mono">{remplir(t.voix, { n: loi.voix[i] ?? 0 })}</span>
              </button>
            {/each}
          </div>
          <span class="statut" class:ok={atteint && loi.mon_vote != null}>
            {#if !s.vote_ouvert}
              {phase === 0 ? remplir(t.statut_debat, { temps: ouvre }) : t.statut_clos}
            {:else if !atteint}
              {t.statut_quorum}
            {:else if loi.mon_vote == null}
              {t.statut_pas_vote}
            {:else}
              {t.statut_vote}
            {/if}
          </span>
        </article>
      {/each}
    </div>

    <div class="droite">
      <section class="glass tresor">
        <div class="tete"><span class="lbl">{t.tresor}</span><b class="mono">{nombre(s.tresor_tx)} TX</b></div>
        <div class="graphe" role="img" aria-label={t.tresor_graphe}>
          {#each s.tresor_jours as [entree, sortie], i (i)}
            <div class="jour-tresor">
              <span class="entree" style:height="{(entree / plus) * 60}%"></span>
              <span class="sortie" style:height="{(sortie / plus) * 38}%"></span>
            </div>
          {/each}
        </div>
        <div class="mono totaux">
          <span><span class="vert">■</span> {t.recettes} <b>+ {nombre(s.tresor_jours.reduce((x, [e]) => x + e, 0))}</b></span>
          <span><span class="orange">■</span> {t.versements} <b>− {nombre(s.tresor_jours.reduce((x, [, v]) => x + v, 0))}</b></span>
        </div>
        <span class="note">{t.tresor_texte}</span>
      </section>
      <section class="glass">
        <span class="lbl">{t.citoyens}</span>
        <p class="texte">{remplir(t.citoyens_texte, { n: s.actifs, quorum: s.quorum })}</p>
      </section>
    </div>
  </div>
{/if}

<style>
  .charge {
    padding: 18px;
    color: #c9d8ea;
  }
  .cols {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-start;
    gap: 16px;
    padding: 0 18px 18px;
    color: #e8f3ff;
  }
  .gauche {
    flex: 2 1 460px;
  }
  .droite {
    flex: 1 1 260px;
  }
  .gauche,
  .droite {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .glass {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px 16px;
    background: rgba(6, 13, 26, 0.78);
    border: 1px solid rgba(120, 190, 255, 0.16);
  }
  .lbl {
    font: 600 11px var(--titre);
    letter-spacing: 0.16em;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  .mono {
    font: 12px var(--mono);
    color: #8fb0d3;
  }
  .tete {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 6px 14px;
  }
  .tete strong {
    font: 700 18px var(--titre);
    letter-spacing: 0.08em;
    color: #ffe2a0;
    text-transform: uppercase;
  }
  .tete .mono {
    margin-left: auto;
  }
  .jours {
    display: grid;
    grid-template-columns: repeat(7, minmax(0, 1fr));
    gap: 4px;
  }
  .jour {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .barre {
    height: 4px;
    background: rgba(120, 190, 255, 0.14);
  }
  .jour.passe .barre {
    background: #f0b429;
  }
  .jour.aujourdhui .barre {
    background: rgba(240, 180, 41, 0.5);
    box-shadow: 0 0 10px rgba(240, 180, 41, 0.7);
  }
  .jour.aujourdhui .mono {
    color: #ffe2a0;
  }
  .jour .mono {
    font-size: 10px;
    color: #6f88ad;
  }
  .legende {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 18px;
    font-size: 12px;
    color: #8fb0d3;
  }
  .legende b {
    color: #e8f3ff;
  }
  .entete {
    display: flex;
    justify-content: space-between;
    gap: 16px;
  }
  .entete > div {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  h3 {
    margin: 0;
    font: 700 16px var(--titre);
    letter-spacing: 0.04em;
    color: #fff6e0;
  }
  .texte {
    margin: 0;
    font-size: 13px;
    color: #c9d8ea;
  }
  .vigueur {
    font-size: 12px;
    color: #8fb0d3;
  }
  .quorum {
    display: flex;
    flex: none;
    flex-direction: column;
    align-items: flex-end;
    gap: 2px;
  }
  .quorum b {
    color: #ffb547;
  }
  .quorum b.ok {
    color: #5fe0a0;
  }
  .quorum b.neutre {
    color: #a9bcd3;
  }
  .verrou .option {
    opacity: 0.62;
    cursor: not-allowed;
  }
  .verrou .anneau {
    border: 0;
    color: #b4c6dc;
  }
  .options {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 8px;
  }
  .option {
    position: relative;
    display: grid;
    grid-template-columns: auto 1fr auto;
    align-items: center;
    gap: 8px;
    padding: 8px 10px;
    overflow: hidden;
    background: rgba(120, 190, 255, 0.04);
    border: 1px solid rgba(120, 190, 255, 0.16);
    color: #8fb0d3;
    font: 600 13px var(--titre);
    text-align: left;
    cursor: pointer;
  }
  .option:disabled {
    cursor: not-allowed;
  }
  .option.mien {
    border-color: #f0b429;
    color: #ffe2a0;
  }
  .anneau {
    display: grid;
    place-items: center;
    width: 14px;
    height: 14px;
    border: 2px solid #6f88ad;
    border-radius: 50%;
  }
  .option.mien .anneau {
    border-color: #f0b429;
  }
  .option.mien .anneau span {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: #f0b429;
  }
  .jauge {
    position: absolute;
    inset: 0;
    z-index: -1;
  }
  .jauge span {
    display: block;
    height: 100%;
    background: rgba(120, 190, 255, 0.1);
  }
  .option.mien .jauge span {
    background: rgba(240, 180, 41, 0.22);
  }
  .option {
    isolation: isolate;
  }
  .statut {
    font-size: 12px;
    color: #ffb547;
  }
  .statut.ok {
    color: #5fe0a0;
  }
  .totaux b {
    color: #e8f3ff;
  }
  .note {
    font-size: 12px;
    color: #6f88ad;
  }
  .graphe {
    display: flex;
    align-items: flex-end;
    gap: 6px;
    height: 80px;
  }
  .jour-tresor {
    display: flex;
    flex: 1;
    flex-direction: column;
    justify-content: flex-end;
    gap: 2px;
    height: 100%;
  }
  .entree {
    background: #5fe0a0;
    opacity: 0.85;
  }
  .sortie {
    background: #ffb547;
    opacity: 0.85;
  }
  .totaux {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 4px 12px;
    font-size: 11px;
  }
  .vert {
    color: #5fe0a0;
  }
  .orange {
    color: #ffb547;
  }
  .tresor .tete b {
    margin-left: auto;
    font: 700 18px var(--mono);
    color: #ffe2a0;
  }
</style>
