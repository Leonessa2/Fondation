<script lang="ts">
  // Les Décrets et le registre des lois de la Capitale (D23, D698), au dessin de la maquette « Capitale ·
  // Décrets et registre » : les décrets en vigueur en cartes (la source en étiquette : Impératrice ou
  // Parlement, sa durée à droite), puis le registre de toutes les lois mises aux voix, refait par le
  // serveur à partir des sessions closes. Seulement du vrai : les règles de l'Impératrice sont celles que
  // le jeu applique, les lois sont celles du Parlement ; Angie annonce les bonus d'une victoire à l'Effort
  // de Guerre tant qu'ils durent (D800). Pas encore : ses autres décrets (Q-K78).
  import Panne from './Panne.svelte';
  import { onMount } from 'svelte';
  import { api } from '../../lib/api';
  import { jeu } from '../../lib/base.svelte';
  import { nombre, pourMille, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { Decrets } from '../../types/Decrets';
  import type { EntreeRegistre } from '../../types/EntreeRegistre';
  import { echeance } from './institutions';

  const t = textes.jeu.decrets;
  const tp = textes.jeu.parlement;
  /** Les points du grade Major (D687) : le palier par défaut du programme d'aide (D876). */
  const MAJOR = jeu.catalogue!.flottes.combat.raid.points_major;
  const noms: Record<string, { titre: string; texte: string }> = tp.lois;
  const planetes: Record<string, string> = textes.jeu.planetes;

  let page = $state<Decrets | null>(null);
  let erreur = $state(false);
  const lire = () =>
    api
      .decrets()
      .then((d) => {
        page = d;
        erreur = false;
      })
      .catch(() => (erreur = true));
  onMount(() => void lire());

  /** D1432 (A12) : ce que l'abri des jeunes colonies change pour ce colon. */
  const pourToi = $derived(
    jeu.vue === null
      ? ''
      : jeu.vue.grade === 'major'
        ? t.pour_toi_major
        : remplir(t.pour_toi_recrue, { points: nombre(jeu.vue.points), palier: nombre(MAJOR) }),
  );
  const planete = $derived(page ? (planetes[page.planete] ?? page.planete) : '');
  const titre = (loi: string) => remplir(noms[loi]?.titre ?? loi, { planete });
  const texte = (loi: string) => remplir(noms[loi]?.texte ?? '', { planete });
  function option(loi: string, options: number[], i: number): string {
    const v = options[i];
    const nommee = (tp.valeurs as Record<string, Record<string, string>>)[loi]?.[String(v)];
    if (nommee) return nommee;
    if (loi === 'traders_etrangers') return v ? tp.ouvertes : tp.fermees;
    if (loi === 'prime_support') return v ? remplir(tp.prime_tx_h, { tx: String(v) }) : tp.sans_prime;
    if (loi === 'taxe_superviseurs') return `${pourMille(v)} %`;
    if (loi === 'aide_nouveaux') return remplir(v === MAJOR ? tp.aide_major : tp.aide_points, { n: nombre(v) });
    return `${v} %`;
  }
  const optionsDe = (loi: string) => page?.lois.find((l) => l.id === loi)?.options ?? [];
  const numero = (e: EntreeRegistre) => `L-${String(e.numero).padStart(2, '0')}`;

  type Statut = { texte: string; ton: string };
  function statut(e: EntreeRegistre): Statut {
    if (e.issue === 'adoptee') return e.en_vigueur ? { texte: t.statuts.en_vigueur, ton: 'vert' } : { texte: t.statuts.remplacee, ton: 'gris' };
    if (e.issue === 'maintenue') return { texte: t.statuts.maintenue, ton: 'bleu' };
    if (e.issue === 'egalite') return { texte: t.statuts.egalite, ton: 'ambre' };
    return { texte: t.statuts.sans_quorum, ton: 'ambre' };
  }

  // Les décrets en vigueur : les règles de l'Impératrice, puis chaque loi du Parlement telle qu'elle
  // s'applique, avec la session qui l'a adoptée (ou la règle de départ).
  type Carte = { source: 'imperatrice' | 'angie' | 'parlement'; duree: string; titre: string; texte: string; pourquoi: string };
  const cartes = $derived.by((): Carte[] => {
    if (!page) return [];
    const p = page;
    const imperiaux: Carte[] = [
      {
        source: 'imperatrice',
        duree: t.permanent,
        titre: t.imperatrice.pillage.titre,
        texte: remplir(t.imperatrice.pillage.texte, { pct: String(p.plafond_pillage_pct) }),
        pourquoi: t.imperatrice.partout,
      },
      {
        source: 'imperatrice',
        duree: t.permanent,
        titre: t.imperatrice.abri.titre,
        texte: t.imperatrice.abri.texte,
        pourquoi: t.imperatrice.partout,
      },
    ];
    const lois: Carte[] = p.lois.map((l) => {
      const adoption = p.registre.find((e) => e.loi === l.id && e.en_vigueur);
      return {
        source: 'parlement',
        duree: t.en_vigueur,
        titre: titre(l.id),
        texte: `${remplir(tp.en_vigueur, { option: option(l.id, l.options, l.en_vigueur) })}. ${texte(l.id)}`,
        pourquoi: adoption
          ? remplir(t.adoptee, { numero: numero(adoption), session: String(adoption.session), pct: String(adoption.pour_pct) })
          : t.depart,
      };
    });
    // Angie annonce les bonus de la victoire à l'Effort de Guerre, tant qu'ils durent (D800) ; à 0 %, rien (D859).
    const v = p.victoire;
    const bonus = jeu.catalogue?.capitale.effort;
    const angie: Carte[] =
      v && bonus && (bonus.extraction_pct > 0 || bonus.exotique_pct > 0)
        ? [
            {
              source: 'angie',
              duree: echeance(v.fin - Math.floor(Date.now() / 1000)),
              titre: t.victoire.titre,
              texte: remplir(t.victoire.texte, { ext: nombre(bonus.extraction_pct), exo: nombre(bonus.exotique_pct) }),
              pourquoi: remplir(t.victoire.pourquoi, { n: String(v.semaine) }),
            },
          ]
        : [];
    return [...imperiaux, ...angie, ...lois];
  });
</script>

{#if erreur}
  <Panne texte={t.erreur} relire={lire} />
{:else if !page}
  <p class="vide">{t.charge}</p>
{:else}
  <section class="decrets">
    {#if pourToi}<p class="pour-toi">{pourToi}</p>{/if}
    <div class="titre">
      <h2>{t.titre}</h2>
      <span class="trait"></span>
      <span class="devise">{t.devise}</span>
    </div>
    <div class="cartes">
      {#each cartes as c, i (i)}
        <article class="carte {c.source}">
          <div class="haut">
            <span class="source">{t.sources[c.source]}</span>
            <span class="duree">{c.duree}</span>
          </div>
          <h3>{c.titre}</h3>
          <p class="texte">{c.texte}</p>
          <p class="pourquoi">{c.pourquoi}</p>
        </article>
      {/each}
    </div>

    <div class="titre">
      <h2>{t.registre}</h2>
      <span class="trait bleu"></span>
    </div>
    <div class="registre">
      <div class="ligne entete">
        <span>{t.colonnes.numero}</span><span>{t.colonnes.loi}</span><span>{t.colonnes.session}</span><span>{t.colonnes.pour}</span><span>{t.colonnes.statut}</span>
      </div>
      {#each page.registre as e (e.numero)}
        {@const s = statut(e)}
        <div class="ligne">
          <span class="num">{numero(e)}</span>
          <span class="loi">
            <b>{titre(e.loi)}</b>
            <small>{remplir(t.option, { option: option(e.loi, optionsDe(e.loi), e.choix), voix: String(e.voix) })}</small>
          </span>
          <span class="session">{remplir(t.session, { n: String(e.session) })}</span>
          <span class="pour">{e.pour_pct} %</span>
          <span class="statut {s.ton}">{s.texte}</span>
        </div>
      {:else}
        <p class="aucune">{remplir(t.aucune, { planete })}</p>
      {/each}
    </div>
  </section>
{/if}

<style>
  .vide {
    color: #8fb0d3;
  }
  .decrets {
    display: flex;
    flex-direction: column;
    gap: 14px;
    /* Le visiophone est posé sur la page : une gouttière à droite, la marge du titre à gauche (D747). */
    padding: 0 14px 18px 18px;
  }
  .titre {
    display: flex;
    align-items: center;
    gap: 12px;
    flex-wrap: wrap;
  }
  .pour-toi {
    max-width: 820px;
    margin: 0;
    padding: 12px 16px;
    background: rgba(4, 10, 22, 0.82);
    border: 1px solid rgba(67, 209, 255, 0.4);
    font-size: 15px;
    line-height: 1.4;
    color: #e8f3ff;
  }
  .titre:not(:first-child) {
    margin-top: 6px;
  }
  h2 {
    font: 700 16px var(--titre);
    letter-spacing: 0.16em;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .trait {
    flex: 1;
    min-width: 40px;
    height: 1px;
    background: linear-gradient(90deg, rgba(185, 152, 255, 0.4), transparent);
  }
  .trait.bleu {
    background: linear-gradient(90deg, rgba(120, 190, 255, 0.35), transparent);
  }
  .devise {
    font-size: 12px;
    font-style: italic;
    color: #a9bcd3;
  }
  .cartes {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
    gap: 14px;
  }
  .carte {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 14px 16px;
    background: rgba(4, 10, 22, 0.72);
    border: 1px solid rgba(120, 190, 255, 0.25);
    backdrop-filter: blur(10px);
  }
  .carte.imperatrice {
    border-color: rgba(240, 180, 41, 0.35);
  }
  .carte.angie {
    border-color: rgba(185, 152, 255, 0.35);
  }
  .haut {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .source {
    padding: 2px 8px;
    font: 700 11px var(--titre);
    letter-spacing: 0.16em;
    text-transform: uppercase;
    background: #43d1ff;
    color: #03101c;
  }
  .imperatrice .source {
    background: #f0b429;
    color: #1a1203;
  }
  .angie .source {
    background: #b998ff;
    color: #160a2e;
  }
  .angie .duree {
    color: #5fe0a0;
  }
  .duree {
    margin-left: auto;
    font: 12px var(--mono);
    color: #8fb0d3;
  }
  h3 {
    font: 700 19px var(--titre);
    letter-spacing: 0.06em;
    color: #e8f3ff;
  }
  .texte {
    font-size: 13px;
    line-height: 1.45;
    color: #c9dbef;
  }
  .pourquoi {
    font-size: 12px;
    color: #8fb0d3;
  }
  .registre {
    display: flex;
    flex-direction: column;
    background: rgba(4, 10, 22, 0.72);
    border: 1px solid rgba(120, 190, 255, 0.16);
    backdrop-filter: blur(10px);
  }
  .ligne {
    display: grid;
    grid-template-columns: 70px minmax(0, 2.4fr) 110px 70px 130px;
    gap: 10px;
    align-items: center;
    padding: 10px 14px;
    border-bottom: 1px solid rgba(120, 190, 255, 0.07);
    font-size: 13px;
    color: #e8f3ff;
  }
  .ligne.entete {
    border-bottom-color: rgba(120, 190, 255, 0.12);
    font: 600 12px var(--titre);
    letter-spacing: 0.12em;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  .num {
    font-family: var(--mono);
    color: #f0b429;
  }
  .loi {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .loi b {
    font-weight: 600;
  }
  .loi small {
    font-size: 12px;
    color: #8fb0d3;
  }
  .session,
  .pour {
    font-family: var(--mono);
    color: #8fb0d3;
  }
  .pour {
    color: #e8f3ff;
  }
  .statut {
    font: 700 12px var(--titre);
    letter-spacing: 0.14em;
    text-transform: uppercase;
  }
  .statut.vert {
    color: #5fe0a0;
  }
  .statut.gris {
    color: #8fa3bb;
  }
  .statut.bleu {
    color: #78beff;
  }
  .statut.ambre {
    color: #ffb547;
  }
  .aucune {
    padding: 14px;
    font-size: 13px;
    color: #8fb0d3;
  }
  /* Téléphone : le registre s'empile, la loi puis son numéro, sa session et son issue (D1432). */
  @media (max-width: 900px) {
    .decrets {
      padding: 0 12px 18px;
    }
    .cartes {
      grid-template-columns: minmax(0, 1fr);
    }
    .ligne {
      grid-template-columns: auto auto 1fr auto;
      gap: 4px 12px;
    }
    .ligne.entete {
      display: none;
    }
    .loi {
      grid-column: 1 / -1;
      grid-row: 1;
    }
    .statut {
      letter-spacing: 0.04em;
    }
    .source {
      font-size: 12px;
    }
  }
</style>
