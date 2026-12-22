<script lang="ts">
  import { monnaie } from '../../lib/monnaie.svelte';
  // L'Effort de Guerre (BIBLE §13, D699), à la Capitale, au dessin de la maquette « Capitale · Effort de
  // Guerre » : en haut les planètes face à face (drapeaux détenus, Flag Points) et la semaine avec sa
  // clôture ; à gauche les drapeaux en transit et les semaines précédentes ; à droite mon drapeau, les
  // porte-drapeaux de ma planète et les règles. Les bonus de la gagnante sont dits sous les semaines
  // précédentes tant qu'ils durent (D800). Un drapeau en transit montre sa barre et le temps qui reste
  // quand la flotte rentre, ou l'escale où elle attend (D805). Pas encore : les boutons Intercepter /
  // Escorter (Q-K79).
  import Panne from './Panne.svelte';
  import { onMount } from 'svelte';
  import { api } from '../../lib/api';
  import { jeu } from '../../lib/base.svelte';
  // D749 (maquette V5) : c'est la guerre des drapeaux, une par saison (une semaine réelle, D831), organisée par
  // l'Imperium ; encadré « Ce que rapporte la saison » : une somme au Trésor public de chaque planète (D1422).
  import { nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { DrapeauTransit } from '../../types/DrapeauTransit';
  import type { EffortGuerre } from '../../types/EffortGuerre';
  import type { VueBase } from '../../types/VueBase';
  import { nomVille } from '../../lib/villes';
  import { echeance } from './institutions';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.effort;
  const planetes: Record<string, string> = textes.jeu.planetes;
  const saisons: Record<string, string> = textes.jeu.planete.saisons;

  let page = $state<EffortGuerre | null>(null);
  let erreur = $state(false);
  let maintenant = $state(0);
  const lire = () =>
    api
      .effort()
      .then((e) => {
        page = e;
        maintenant = e.maintenant;
        erreur = false;
      })
      .catch(() => (erreur = true));
  onMount(() => {
    void lire();
    const tic = setInterval(() => (maintenant += 1), 1000);
    return () => clearInterval(tic);
  });

  const COULEURS: Record<string, string> = { teide: '#43d1ff', aliare: '#e0803a', celean: '#b8ccff' };
  const couleur = (p: string) => COULEURS[p] ?? '#8fb0d3';
  const nomPlanete = (p: string) => planetes[p] ?? p;
  const max = $derived(page ? Math.max(1, ...page.semaines.flatMap((s) => s.camps.map((c) => c.drapeaux))) : 1);
  const derniere = $derived(page?.semaines[0]);

  // Le retour d'une porteuse (D805) : sa part du chemin et le temps qui reste, en hh:mm:ss comme la maquette.
  const part = (d: DrapeauTransit) =>
    d.depart !== undefined && d.arrivee !== undefined && d.arrivee > d.depart
      ? Math.min(100, Math.max(0, ((maintenant - d.depart) / (d.arrivee - d.depart)) * 100))
      : 0;
  function reste(d: DrapeauTransit): string {
    const s = Math.max(0, (d.arrivee ?? 0) - maintenant);
    const h = Math.floor(s / 3600);
    const m = Math.floor((s % 3600) / 60);
    return [h, m, s % 60].map((n) => String(n).padStart(2, '0')).join(':');
  }

  // Un texte à trous découpé en morceaux, pour mettre en forme les noms des colons sans jamais les
  // injecter en HTML.
  function morceaux(modele: string): { texte: string; cle?: string }[] {
    return modele
      .split(/({[a-z_]+})/)
      .filter(Boolean)
      .map((m) => (/^{[a-z_]+}$/.test(m) ? { texte: '', cle: m.slice(1, -1) } : { texte: m }));
  }
</script>

{#snippet drapeau(c: string, taille: number)}
  <svg width={taille * 0.875} height={taille} viewBox="0 0 56 64" aria-hidden="true">
    <path d="M8 4v58" stroke="#c9dbef" stroke-width={taille < 30 ? 5 : 2} />
    <path d="M9 6h38l-8 12 8 12H9z" fill={c} />
  </svg>
{/snippet}

{#if erreur}
  <Panne texte={t.erreur} relire={lire} />
{:else if !page}
  <p class="vide">{t.charge}</p>
{:else}
  <div class="effort">
    <section class="carte face">
      {#each page.camps as c (c.planete)}
        <div class="camp" style:--c={couleur(c.planete)}>
          {@render drapeau(couleur(c.planete), 64)}
          <div class="nom">
            <span class="lbl">{c.planete === page.planete ? t.ma_planete : t.adversaire}</span>
            <b>{nomPlanete(c.planete)}</b>
            <span class="mono fp">{remplir(t.flag_points, { n: nombre(c.flag_points) })}</span>
          </div>
          <b class="mono compte">{c.drapeaux}</b>
        </div>
      {/each}
      <div class="semaine">
        <span class="lbl">{remplir(t.semaine, { saison: saisons[vue.date.saison] ?? vue.date.saison })}</span>
        <b>{t.drapeaux}</b>
        <span class="mono cloture">{t.cloture}</span>
        <span class="mono reste">{echeance(page.cloture - maintenant)}</span>
      </div>
    </section>

    <div class="cols">
      <div class="col">
        <section class="carte">
          <div class="entete">
            <span class="lbl">{t.transit}</span>
            {#if page.transit.length > 0}<span class="point"></span>{/if}
            <span class="note">{t.transit_note}</span>
          </div>
          {#each page.transit as d, i (i)}
            <div class="transit">
              {@render drapeau(couleur(d.origine), 20)}
              <span class="chemin">
                <span>
                  {#each morceaux(t.emporte) as m, j (j)}
                    {#if m.cle === 'qui'}<b style:color={couleur(d.planete_porteur)}>{d.porteur}</b>{:else if m.cle === 'de'}<b>{d.colon}</b>{:else if m.cle === 'vers'}{nomPlanete(d.planete_porteur)}{:else}{m.texte}{/if}
                  {/each}
                </span>
                {#if d.arrivee !== undefined}
                  <span class="progression" style:--c={couleur(d.planete_porteur)}>
                    <span style:width="{part(d)}%"></span>
                    <i style:left="{part(d)}%"></i>
                  </span>
                {:else if d.escale}
                  <small>{remplir(t.en_escale, { ville: nomVille(d.escale) })}</small>
                {/if}
              </span>
              {#if d.arrivee !== undefined}
                <span class="eta" title={t.eta}>{reste(d)}</span>
              {/if}
            </div>
          {:else}
            <p class="rien">{t.aucun_transit}</p>
          {/each}
        </section>

        <section class="carte">
          <span class="lbl">{t.precedentes}</span>
          {#if page.semaines.length}
            <div class="barres">
              {#each [...page.semaines].reverse() as s (s.semaine)}
                <div class="paquet">
                  <div class="haut">
                    {#each s.camps as c (c.planete)}
                      <span class="barre" style:height="{(c.drapeaux / max) * 100}%" style:background={couleur(c.planete)} title="{nomPlanete(c.planete)} · {c.drapeaux}"></span>
                    {/each}
                  </div>
                  <span class="mono">{remplir(t.s, { n: String(s.semaine) })}</span>
                </div>
              {/each}
            </div>
            {#if derniere}
              <p class="bilan">
                {#if derniere.gagnante}
                  {@const g = derniere.gagnante}
                  {@const effort = jeu.catalogue?.capitale.effort}
                  {@const bonus = page.victoire?.semaine === derniere.semaine && effort && (effort.extraction_pct > 0 || effort.exotique_pct > 0) ? effort : undefined}
                  {#each morceaux(bonus ? t.gagnee_bonus : t.gagnee) as m, j (j)}
                    {#if m.cle === 'planete'}<b style:color={couleur(g)}>{nomPlanete(g)}</b>{:else if m.cle === 'n'}{derniere.semaine}{:else if m.cle === 'ext'}{nombre(bonus?.extraction_pct ?? 0)}{:else if m.cle === 'exo'}{nombre(bonus?.exotique_pct ?? 0)}{:else}{m.texte}{/if}
                  {/each}
                {:else}
                  {remplir(t.egalite, { n: String(derniere.semaine) })}
                {/if}
                {#if derniere.gain_tx > 0}{remplir(t.recu, { planete: nomPlanete(page.planete), tx: `${nombre(derniere.gain_tx)} ${monnaie.sigle}` })}{/if}
              </p>
            {/if}
          {:else}
            <p class="rien">{t.aucune_semaine}</p>
          {/if}
        </section>

        <!-- D749, D1422 : ce que la saison rapporte à chaque planète, selon son rang. -->
        <section class="carte">
          <span class="lbl">{t.rapporte}</span>
          <p class="note">{t.rapporte_texte}</p>
          <ul class="gains">
            {#each jeu.catalogue?.capitale.effort.gains_tx ?? [] as tx, i (i)}
              <li><b>{t.rapporte_rangs[i]}</b> <span class="mono">{nombre(tx)} {monnaie.sigle}</span></li>
            {/each}
          </ul>
          <p class="note">{t.rapporte_note}</p>
        </section>
      </div>

      <div class="col">
        <section class="carte">
          <span class="lbl">{t.mon_drapeau}</span>
          {#if !page.a_le_grade}
            <div class="verrou">
              <span class="cadenas">
                <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true"><rect x="5" y="11" width="14" height="10" rx="1" /><path d="M8 11V7a4 4 0 018 0v4" /></svg>
              </span>
              <span>{t.reserve}</span>
            </div>
            <p class="note">{t.en_attendant}</p>
          {:else}
            <div class="mien">
              {@render drapeau(couleur(page.planete), 40)}
              <span>
                {#if !page.mon_drapeau}
                  {t.pas_encore}
                {:else if page.mon_drapeau.a_moi}
                  {t.chez_moi}
                {:else if page.mon_drapeau.flotte != null}
                  {remplir(t.emporte_par, { chez: page.mon_drapeau.chez })}
                {:else}
                  {remplir(t.chez_lui, { chez: page.mon_drapeau.chez })}
                {/if}
              </span>
            </div>
            {#each page.tenus as d, i (i)}
              <div class="tenu">
                {@render drapeau(couleur(d.origine), 18)}
                <span>{d.colon}</span>
                <span class="mono etat">{d.flotte != null ? remplir(t.en_chemin, { n: String(d.flotte + 1) }) : t.a_la_base}</span>
              </div>
            {/each}
            <p class="note">{remplir(t.mes_points, { n: nombre(page.flag_points) })}</p>
          {/if}
        </section>

        <section class="carte">
          <span class="lbl">{remplir(t.porte_drapeaux, { planete: nomPlanete(page.planete) })}</span>
          {#each page.porte_drapeaux as p, i (p.nom)}
            <div class="porteur">
              <span class="mono rang">{i + 1}</span>
              <b>{p.nom}</b>
              <span class="mono">{remplir(t.drap, { n: String(p.drapeaux) })}</span>
            </div>
          {:else}
            <p class="rien">{t.personne}</p>
          {/each}
        </section>

        <section class="carte">
          <span class="lbl">{t.regles_titre}</span>
          <p class="regles">{remplir(t.regles, { temps: echeance(page.cloture - maintenant) })}</p>
        </section>
      </div>
    </div>
  </div>
{/if}

<style>
  .vide {
    color: #8fb0d3;
  }
  .effort {
    display: flex;
    flex-direction: column;
    gap: 14px;
    /* Le visiophone est posé sur la page : une gouttière à droite, la marge du titre à gauche (D747). */
    padding: 0 14px 18px 18px;
  }
  .gains {
    display: flex;
    flex-direction: column;
    gap: 2px;
    margin: 0;
    padding: 0;
    list-style: none;
    font-size: 13px;
    line-height: 1.55;
    color: #c9dbef;
  }
  .gains b {
    font-weight: 700;
    color: #e8f3ff;
  }
  .carte {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px 16px;
    background: rgba(4, 10, 22, 0.72);
    border: 1px solid rgba(120, 190, 255, 0.16);
    backdrop-filter: blur(10px);
  }
  .lbl {
    font: 600 12px var(--titre);
    letter-spacing: 0.14em;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  .mono {
    font-family: var(--mono);
  }
  .face {
    flex-direction: row;
    flex-wrap: wrap;
    align-items: center;
    gap: 18px 28px;
    padding: 18px 22px;
  }
  .camp {
    display: flex;
    align-items: center;
    gap: 12px;
    flex: 1 1 220px;
  }
  .nom {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .nom b {
    font: 700 24px var(--titre);
    letter-spacing: 0.12em;
    color: var(--c);
    text-transform: uppercase;
  }
  .fp {
    font-size: 12px;
    color: #8fb0d3;
  }
  .compte {
    margin-left: auto;
    font-size: 44px;
    color: var(--c);
  }
  .semaine {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    flex: 0 0 auto;
    padding: 0 10px;
    border-left: 1px solid rgba(120, 190, 255, 0.16);
  }
  .semaine b {
    font: 700 22px var(--titre);
    letter-spacing: 0.2em;
    color: #e8f3ff;
  }
  .cloture {
    font-size: 12px;
    color: #8fb0d3;
  }
  .reste {
    font-size: 15px;
    color: #ffb547;
  }
  .cols {
    display: grid;
    grid-template-columns: minmax(0, 1.6fr) minmax(0, 1fr);
    gap: 14px;
  }
  @media (max-width: 900px) {
    .effort {
      padding: 0 0 18px;
    }
  }
  @media (max-width: 1100px) {
    .cols {
      grid-template-columns: minmax(0, 1fr);
    }
    /* D1550 : sans la place d'une quatrième colonne, la saison et sa clôture tiennent en une ligne au-dessus des planètes. */
    .semaine {
      order: -1;
      flex: 1 0 100%;
      flex-direction: row;
      flex-wrap: wrap;
      align-items: baseline;
      gap: 4px 10px;
      padding: 0;
      border-left: 0;
    }
    .semaine b {
      display: none;
    }
    .semaine .cloture {
      margin-left: auto;
    }
  }
  .col {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .entete {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }
  .point {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: #ff5f5f;
  }
  .note {
    font-size: 12px;
    color: #8fb0d3;
  }
  .entete .note {
    margin-left: auto;
  }
  .transit,
  .tenu,
  .porteur {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.07);
    font-size: 13px;
    color: #e8f3ff;
  }
  .rien {
    font-size: 13px;
    color: #8fb0d3;
  }
  .chemin {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .chemin small {
    font-size: 12px;
    color: #8fb0d3;
  }
  .progression {
    position: relative;
    height: 4px;
    background: rgba(120, 190, 255, 0.12);
  }
  .progression span {
    display: block;
    height: 100%;
    background: var(--c);
  }
  .progression i {
    position: absolute;
    top: -3px;
    width: 10px;
    height: 10px;
    margin-left: -5px;
    border-radius: 50%;
    background: var(--c);
    box-shadow: 0 0 8px var(--c);
  }
  .eta {
    font: 12px var(--mono);
    color: #8fb0d3;
    white-space: nowrap;
  }
  .barres {
    display: flex;
    align-items: flex-end;
    gap: 14px;
    height: 110px;
  }
  .paquet {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    flex: 1;
    height: 100%;
    font-size: 12px;
    color: #8fb0d3;
  }
  .paquet .haut {
    display: flex;
    align-items: flex-end;
    gap: 3px;
    flex: 1;
    width: 100%;
    justify-content: center;
  }
  .barre {
    width: 12px;
    min-height: 2px;
  }
  .bilan,
  .regles {
    font-size: 13px;
    line-height: 1.55;
    color: #c9dbef;
  }
  .verrou {
    display: flex;
    align-items: center;
    gap: 12px;
    font-size: 13px;
    color: #c9dbef;
  }
  .cadenas {
    display: flex;
    align-items: center;
    justify-content: center;
    flex: none;
    width: 46px;
    height: 46px;
    border: 1px dashed rgba(255, 181, 71, 0.5);
    color: #ffb547;
  }
  .mien {
    display: flex;
    align-items: center;
    gap: 12px;
    font-size: 14px;
    color: #e8f3ff;
  }
  .etat {
    margin-left: auto;
    font-size: 12px;
    color: #8fb0d3;
  }
  .rang {
    width: 20px;
    color: #f0b429;
  }
  .porteur b {
    font-weight: 600;
  }
  .porteur .mono:last-child {
    margin-left: auto;
    color: #8fb0d3;
  }
</style>
