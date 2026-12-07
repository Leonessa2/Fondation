<script lang="ts">
  // Le Parlement de la planète (BIBLE §12.3, D23, D649), à la Capitale, au dessin de la maquette
  // « Capitale · Parlement » : à gauche la session (cycle de 7 jours) et les lois avec leurs options,
  // les voix et le quorum ; à droite l'Ambassade élue (D650), les aides publiques qu'elle règle et le
  // Trésor public. Pas encore : propositions libres.
  import { onMount } from 'svelte';
  import { api, ErreurApi } from '../../lib/api';
  import { avatarDe } from '../../lib/avatar';
  import { annoncer, jeu } from '../../lib/base.svelte';
  import { duree, nombre, pourMille, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { Parlement } from '../../types/Parlement';
  import type { LoiSession } from '../../types/LoiSession';
  import type { AideVue } from '../../types/AideVue';

  const t = textes.jeu.parlement;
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

  function libelle(loi: LoiSession, i: number): string {
    const v = loi.options[i];
    if (loi.id === 'traders_etrangers') return v ? t.ouvertes : t.fermees;
    if (loi.id === 'prime_support') return v ? remplir(t.prime_tx_h, { tx: String(v) }) : t.sans_prime;
    if (loi.id === 'taxe_superviseurs') return `${pourMille(v)} %`;
    return `${v} %`;
  }
  const total = (loi: LoiSession) => loi.voix.reduce((a, b) => a + b, 0);
  const pct = (loi: LoiSession, i: number) => (total(loi) ? Math.round((loi.voix[i] * 100) / total(loi)) : 0);

  const nomsAides: Record<string, { nom: string; texte: string }> = t.aides;

  // Une démarche à l'Ambassade (candidature, vote, réglage d'une aide) : la réponse est la session.
  async function demarche(appel: () => Promise<Parlement>, succes: string) {
    if (envoi) return;
    envoi = true;
    try {
      recevoir(await appel());
      annoncer({ genre: 'succes', texte: succes });
    } catch (e) {
      const refus: Record<string, string> = textes.jeu.refus;
      annoncer({ genre: 'erreur', texte: (e instanceof ErreurApi && refus[e.code]) || t.demarche_ratee });
    } finally {
      envoi = false;
    }
  }

  let suppleant = $state('');
  let programme = $state('');
  // Les réglages en cours de saisie, par aide (l'ambassadeur seulement).
  let reglages = $state<Record<string, { active: boolean; taux_pct: number; plafond_tx: number }>>({});
  function recevoir(p: Parlement) {
    session = p;
    reglages = Object.fromEntries(
      p.ambassade.aides.map((a: AideVue) => [a.id, { active: a.active, taux_pct: a.taux_pct, plafond_tx: a.plafond_tx }]),
    );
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
  {@const a = s.ambassade}
  {@const planete = planetes[s.planete] ?? s.planete}
  {@const plus = Math.max(1, ...a.tresor_jours.map(([e, v]) => Math.max(e, v)))}
  <div class="cols">
    <div class="gauche">
      <section class="glass cycle">
        <div class="tete">
          <span class="lbl">{remplir(t.session, { n: s.session })}</span>
          <strong>{t.phases[phase]}</strong>
          <span class="mono">
            {#if phase === 1}
              {remplir(t.cloture_dans, { temps: duree(Math.max(0, s.cloture - s.maintenant)) })}
            {:else if phase === 0}
              {remplir(t.vote_dans, { temps: duree(Math.max(0, s.cloture - 3 * 86400 - s.maintenant)) })}
            {:else}
              {remplir(t.prochaine_dans, { temps: duree(Math.max(0, s.fin - s.maintenant)) })}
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
              <b class="mono" class:ok={atteint}>{remplir(t.voix, { n: total(loi) })} {atteint ? '✓' : '✗'}</b>
            </span>
          </div>
          <div class="options">
            {#each loi.options as _, i (i)}
              {@const mien = loi.mon_vote === i}
              <button
                class="option"
                class:mien
                aria-pressed={mien}
                disabled={!s.vote_ouvert || envoi || jeu.occupe}
                onclick={() => void voter(loi, i)}
              >
                <span class="anneau" aria-hidden="true"><span></span></span>
                <span class="jauge"><span style:width="{pct(loi, i)}%"></span></span>
                <span class="nom">{libelle(loi, i)}{mien ? t.mon_vote : ''}</span>
                <span class="mono">{pct(loi, i)} %</span>
              </button>
            {/each}
          </div>
          <span class="statut" class:ok={atteint && loi.mon_vote != null}>
            {#if !s.vote_ouvert}
              {phase === 0 ? t.statut_debat : t.statut_clos}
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
      <section class="glass">
        <span class="lbl">{remplir(t.ambassade, { planete })}</span>
        {#if a.elus}
          <div class="elus">
            {#each [{ nom: a.elus.nom, role: t.ambassadeur }, { nom: a.elus.suppleant, role: t.suppleant }] as e, i (i)}
              <div class="elu" class:premier={i === 0}>
                <img src={avatarDe(e.nom)} alt={remplir(t.portrait, { nom: e.nom })} />
                <span class="voile" aria-hidden="true"></span>
                <span class="legende-elu"><b>{e.nom}</b><span>{e.role}</span></span>
              </div>
            {/each}
          </div>
          <p class="citation">« {a.elus.programme} »</p>
        {:else}
          <p class="texte">{t.sans_ambassadeur}</p>
        {/if}
        <div class="mandat">
          <span>{t.mandat_fin} <b>{duree(Math.max(0, a.fin_mandat - s.maintenant))}</b></span>
          {#if a.candidatures_ouvertes || a.vote_ouvert}
            <b>{t.election_en_cours}</b>
          {:else}
            <span>{t.election_dans} <b>{duree(Math.max(0, a.prochaine_election - s.maintenant))}</b></span>
          {/if}
        </div>

        {#if a.candidatures_ouvertes || a.vote_ouvert || a.candidats.length}
          <div class="election">
            <span class="lbl">{t.candidats}</span>
            {#each a.candidats as c (c.nom)}
              {@const mien = a.mon_vote === c.nom}
              <div class="candidat" class:mien>
                <img src={avatarDe(c.nom)} alt="" />
                <div>
                  <b>{remplir(t.binome, { nom: c.nom, suppleant: c.suppleant })}</b>
                  <span class="texte">« {c.programme} »</span>
                </div>
                <span class="mono">{remplir(t.voix, { n: c.voix })}</span>
                {#if a.vote_ouvert}
                  <button
                    class="petit"
                    aria-pressed={mien}
                    disabled={envoi || jeu.occupe}
                    onclick={() => void demarche(() => api.elire({ candidat: c.nom }), remplir(t.election_faite, { nom: c.nom }))}
                  >
                    {mien ? '✓' : t.voter_pour}
                  </button>
                {/if}
              </div>
            {:else}
              <p class="texte">{t.aucun_candidat}</p>
            {/each}
          </div>
        {/if}

        {#if a.candidatures_ouvertes}
          <form
            class="candidature"
            onsubmit={(e) => {
              e.preventDefault();
              void demarche(() => api.candidater({ suppleant, programme }), t.candidature_faite);
            }}
          >
            <span class="lbl">{t.candidature}</span>
            <span class="texte">{t.candidature_texte}</span>
            {#if a.colons.length}
              <label>
                <span class="mono">{t.choisir_suppleant}</span>
                <select bind:value={suppleant} required>
                  <option value="" disabled>—</option>
                  {#each a.colons as c (c)}<option value={c}>{c}</option>{/each}
                </select>
              </label>
              <label>
                <span class="mono">{t.programme} · {remplir(t.caracteres, { n: [...programme].length, max: a.programme_max })}</span>
                <textarea bind:value={programme} rows="3" maxlength={a.programme_max} required></textarea>
              </label>
              <button class="petit" disabled={envoi || jeu.occupe || !suppleant || !programme.trim()}>{t.deposer}</button>
            {:else}
              <span class="texte">{t.seul}</span>
            {/if}
          </form>
        {/if}
      </section>

      <section class="glass aides">
        <span class="lbl">{t.aides_titre}</span>
        {#each a.aides as aide (aide.id)}
          {@const statut = !aide.active ? 'inactive' : s.tresor_tx > 0 ? 'active' : 'suspendue'}
          <div class="aide">
            <div class="ligne-aide">
              <b>{nomsAides[aide.id]?.nom ?? aide.id}</b>
              <span class="badge {statut}">{t[statut]}</span>
            </div>
            <div class="mono chiffres">
              <span>{t.taux} <b>{aide.active ? `${aide.taux_pct} %` : '—'}</b></span>
              <span>{t.plafond} <b>{aide.active ? `${nombre(aide.plafond_tx)} TX${aide.par_semaine ? t.par_semaine : ''}` : '—'}</b></span>
            </div>
            <span class="note">{nomsAides[aide.id]?.texte ?? ''}</span>
            {#if a.au_pouvoir && reglages[aide.id]}
              <form
                class="reglage"
                onsubmit={(e) => {
                  e.preventDefault();
                  void demarche(
                    () => api.reglerAide({ aide: aide.id, ...reglages[aide.id] }),
                    remplir(t.aide_reglee, { aide: nomsAides[aide.id]?.nom ?? aide.id }),
                  );
                }}
              >
                <label class="case"><input type="checkbox" bind:checked={reglages[aide.id].active} /> {t.activer}</label>
                <label>
                  <span class="mono">{t.taux} ({remplir(t.maximum, { n: aide.taux_max_pct })} %)</span>
                  <input type="number" min="0" max={aide.taux_max_pct} step="1" bind:value={reglages[aide.id].taux_pct} />
                </label>
                <label>
                  <span class="mono">{t.plafond} ({remplir(t.maximum, { n: nombre(aide.plafond_max_tx) })} TX)</span>
                  <input type="number" min="0" max={aide.plafond_max_tx} step="50" bind:value={reglages[aide.id].plafond_tx} />
                </label>
                <button class="petit" disabled={envoi || jeu.occupe}>{t.regler}</button>
              </form>
            {/if}
          </div>
        {/each}
      </section>

      <section class="glass tresor">
        <div class="tete"><span class="lbl">{t.tresor}</span><b class="mono">{nombre(s.tresor_tx)} TX</b></div>
        <div class="graphe" role="img" aria-label={t.tresor_graphe}>
          {#each a.tresor_jours as [entree, sortie], i (i)}
            <div class="jour-tresor">
              <span class="entree" style:height="{(entree / plus) * 60}%"></span>
              <span class="sortie" style:height="{(sortie / plus) * 38}%"></span>
            </div>
          {/each}
        </div>
        <div class="mono totaux">
          <span><span class="vert">■</span> {t.recettes} <b>+ {nombre(a.tresor_jours.reduce((x, [e]) => x + e, 0))}</b></span>
          <span><span class="orange">■</span> {t.versements} <b>− {nombre(a.tresor_jours.reduce((x, [, v]) => x + v, 0))}</b></span>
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
    cursor: default;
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
  .elus {
    display: flex;
    gap: 10px;
  }
  .elu {
    position: relative;
    flex: 1;
    min-width: 0;
    height: 110px;
    overflow: hidden;
    border: 1px solid rgba(120, 190, 255, 0.22);
  }
  .elu.premier {
    border-color: rgba(240, 180, 41, 0.5);
  }
  .elu img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .voile {
    position: absolute;
    inset: 0;
    background: linear-gradient(180deg, transparent 45%, rgba(4, 10, 22, 0.95));
  }
  .legende-elu {
    position: absolute;
    left: 8px;
    bottom: 6px;
    display: flex;
    flex-direction: column;
    line-height: 1.1;
  }
  .legende-elu b {
    font: 700 16px var(--titre);
    letter-spacing: 0.12em;
  }
  .legende-elu span {
    font: 600 10px var(--titre);
    letter-spacing: 0.12em;
    color: #7fb2ff;
    text-transform: uppercase;
  }
  .elu.premier .legende-elu span {
    color: #f0b429;
  }
  .citation {
    margin: 0;
    font-size: 12px;
    font-style: italic;
    line-height: 1.45;
    color: #c9dbef;
  }
  .mandat {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 4px 12px;
    font-size: 12px;
    color: #8fb0d3;
  }
  .mandat b {
    color: #e8f3ff;
  }
  .election,
  .candidature {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding-top: 10px;
    border-top: 1px solid rgba(120, 190, 255, 0.1);
  }
  .candidat {
    display: grid;
    grid-template-columns: 36px 1fr auto auto;
    align-items: center;
    gap: 8px;
  }
  .candidat img {
    width: 36px;
    height: 36px;
    object-fit: cover;
    border: 1px solid rgba(120, 190, 255, 0.22);
  }
  .candidat > div {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .candidat .texte {
    font-size: 12px;
  }
  .candidat.mien img {
    border-color: #f0b429;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  select,
  textarea,
  input[type='number'] {
    padding: 6px 8px;
    background: rgba(120, 190, 255, 0.05);
    border: 1px solid rgba(120, 190, 255, 0.22);
    color: #e8f3ff;
    font: 13px var(--texte, inherit);
  }
  textarea {
    resize: vertical;
  }
  .petit {
    align-self: flex-start;
    padding: 6px 12px;
    background: rgba(240, 180, 41, 0.12);
    border: 1px solid #f0b429;
    color: #ffe2a0;
    font: 700 12px var(--titre);
    letter-spacing: 0.1em;
    text-transform: uppercase;
    cursor: pointer;
  }
  .petit:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .aides {
    gap: 0;
  }
  .aide {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 8px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.1);
  }
  .aides .lbl {
    padding-bottom: 8px;
  }
  .ligne-aide {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .ligne-aide b {
    flex: 1;
    font: 700 15px var(--titre);
    letter-spacing: 0.04em;
  }
  .badge {
    padding: 1px 8px;
    border: 1px solid currentColor;
    font: 700 10px var(--titre);
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  .badge.active {
    color: #5fe0a0;
  }
  .badge.suspendue {
    color: #ffb547;
  }
  .chiffres {
    display: flex;
    gap: 14px;
    text-transform: uppercase;
  }
  .chiffres b,
  .totaux b {
    color: #e8f3ff;
  }
  .note {
    font-size: 12px;
    color: #6f88ad;
  }
  .reglage {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    align-items: end;
    gap: 8px;
    padding-top: 6px;
  }
  .reglage .case,
  .reglage .petit {
    grid-column: 1 / -1;
  }
  .reglage .case {
    flex-direction: row;
    align-items: center;
    font-size: 12px;
    color: #c9d8ea;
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
