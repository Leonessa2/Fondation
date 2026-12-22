<script lang="ts">
  // D1537 : l'imprévu qui attend le joueur : deux ou trois réponses, chacune avec son prix, ce qu'elle rapporte et ses
  // chances. Un au plus toutes les huit heures. Une fois répondu, la carte dit ce qui est arrivé.
  import { agir, fiche, jeu, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { nombre, points, pourcent, remplir } from '../../lib/format';
  import { IMAGES_IMPREVUS } from '../../lib/images';
  import { monnaie } from '../../lib/monnaie.svelte';
  import { dureeBreche } from '../../lib/plan.svelte';
  import textes from '../../textes/fr.json';
  import type { IssueIncident } from '../../types/IssueIncident';
  import type { OptionIncident } from '../../types/OptionIncident';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  type Mots = { titre: string; texte: string; options: Record<string, { nom: string; issues: string[] }> };
  const t = textes.jeu.incidents;
  const liste = t.liste as Record<string, Mots>;
  /** Répondu à l'instant : ce qui est arrivé reste à l'écran jusqu'au clic. */
  let fait = $state.raw<{ id: string; option: OptionIncident; issue: number; breche: string | null } | null>(null);
  const ouvert = $derived(fait === null ? (vue.incident ?? null) : null);
  const mots = $derived(ouvert ? liste[ouvert.id] : fait ? liste[fait.id] : null);
  const image = $derived(IMAGES_IMPREVUS[ouvert?.id ?? fait?.id ?? '']);

  const signe = (objet: string, n: number, s: string) => `${s}${quantiteCourte(objet, n)} ${nomObjet(objet)}`;
  function cout(o: OptionIncident): string[] {
    return [...(o.cout_tx > 0 ? [`−${nombre(o.cout_tx)} ${monnaie.sigle}`] : []), ...Object.entries(o.cout_objets).map(([x, n]) => signe(x, n ?? 0, '−'))];
  }
  function gains(i: IssueIncident, nom: string | null = null): string[] {
    return [
      ...(i.tx > 0 ? [`+${nombre(i.tx)} ${monnaie.sigle}`] : []),
      ...Object.entries(i.objets).map(([x, n]) => signe(x, n ?? 0, '+')),
      ...(i.centrale ? [t.centrale] : []),
      ...(i.degats_pct < 0 ? [remplir(t.repares, { n: points(-i.degats_pct) })] : []),
      ...(i.degats_pct > 0 ? [remplir(t.degats, { n: points(i.degats_pct) })] : []),
      ...(i.breche ? [nom ? remplir(t.breche_nom, { nom, temps: dureeBreche() }) : remplir(t.breche, { temps: dureeBreche() })] : []),
    ];
  }
  const suites = (o: OptionIncident) => o.issue.map((i) => ({ pct: o.issue.length > 1 ? pourcent(i.pct) : null, quoi: gains(i).join(' · ') || t.rien }));
  /** Ce qui manque pour payer cette réponse. */
  function manque(o: OptionIncident): string[] {
    const tx = o.cout_tx - vue.etat.tx;
    return [
      ...(tx > 0 ? [`${nombre(tx)} ${monnaie.sigle}`] : []),
      ...Object.entries(o.cout_objets)
        .filter(([x, n]) => (vue.etat.entrepot[x] ?? 0) + 1e-9 < (n ?? 0))
        .map(([x, n]) => `${quantiteCourte(x, Math.max(fiche(x)?.vrac ? 1 : 0, Math.ceil((n ?? 0) - (vue.etat.entrepot[x] ?? 0))))} ${nomObjet(x)}`),
    ];
  }

  async function repondre(o: OptionIncident): Promise<void> {
    if (!ouvert) return;
    const id = ouvert.id;
    if (!(await agir({ type: 'repondre_incident', incident: id, option: o.id }))) return;
    const quoi = [...(jeu.vue?.etat.journal ?? [])].reverse().find((m) => m.quoi.type === 'incident')?.quoi;
    if (quoi?.type !== 'incident') return;
    fait = { id, option: o, issue: quoi.issue, breche: quoi.breche ? textes.jeu.batiments[quoi.breche].nom : null };
  }
</script>

{#if mots}
  <section class="imprevu" class:fait={fait !== null} aria-live="polite">
    {#if image}<img src={image} alt="" />{/if}
    <div class="corps">
      <p class="lab">{t.titre}</p>
      <h3>{mots.titre}</h3>
      {#if ouvert}
        <p class="texte">{mots.texte}</p>
        <div class="reponses">
          {#each ouvert.option as o (o.id)}
            {@const m = manque(o)}
            {@const c = cout(o)}
            <button disabled={jeu.occupe || m.length > 0} onclick={() => void repondre(o)}>
              <b>{mots.options[o.id].nom}</b>
              <small>{#if m.length > 0}<i class="manque">{remplir(t.manque, { quoi: m.join(', ') })}</i>{:else}{#if c.length > 0}<i class="cout">{c.join(' · ')}</i>{/if}{#each suites(o) as s, k (k)}<i>{#if s.pct}<em>{s.pct}</em>{/if}{s.quoi}</i>{/each}{/if}</small>
            </button>
          {/each}
        </div>
      {:else if fait}
        {@const g = [...cout(fait.option), ...gains(fait.option.issue[fait.issue], fait.breche)]}
        <p class="texte">{mots.options[fait.option.id].issues[fait.issue]}</p>
        {#if g.length > 0}<p class="bilan">{g.join(' · ')}</p>{/if}
        <button class="btn sm" onclick={() => (fait = null)}>{t.fermer}</button>
      {/if}
    </div>
  </section>
{/if}

<style>
  .imprevu {
    container-type: inline-size;
    position: relative;
    display: block;
    overflow: hidden;
    border: 1px solid rgba(180, 140, 255, 0.4);
    background: #070d1a;
  }
  /* L'image derrière le titre : elle s'éteint vers le texte. */
  img {
    position: absolute;
    inset: 0 0 auto;
    width: 100%;
    height: 132px;
    object-fit: cover;
    -webkit-mask-image: linear-gradient(180deg, #000 20%, transparent);
    mask-image: linear-gradient(180deg, #000 20%, transparent);
    opacity: 0.55;
  }
  .corps {
    position: relative;
    display: grid;
    gap: 6px;
    padding: 14px 16px 16px;
  }
  .lab {
    font: 700 12px var(--titre);
    letter-spacing: 0.22em;
    text-transform: uppercase;
    color: #cdb4ff;
    text-shadow: 0 1px 4px #000;
  }
  h3 {
    margin: 18px 0 0;
    font: 700 22px/1.15 var(--titre);
    letter-spacing: 0.02em;
    color: #f2f7ff;
    text-shadow: 0 1px 8px #000;
  }
  .texte {
    max-width: 60ch;
    font-size: 14.5px;
    line-height: 1.45;
    color: #dbe8f7;
    text-shadow: 0 1px 4px #000;
  }
  .reponses {
    display: grid;
    gap: 6px;
    margin-top: 6px;
  }
  .reponses button {
    display: grid;
    gap: 2px;
    min-height: 48px;
    padding: 8px 12px;
    border: 1px solid rgba(180, 140, 255, 0.32);
    background: rgba(9, 16, 32, 0.92);
    color: #e8f3ff;
    text-align: left;
    cursor: pointer;
    transition:
      border-color 0.15s,
      background 0.15s;
  }
  .reponses button:hover:enabled,
  .reponses button:focus-visible {
    border-color: #cdb4ff;
    background: rgba(54, 34, 96, 0.55);
  }
  .reponses button:disabled {
    cursor: default;
    opacity: 0.6;
  }
  .reponses b {
    font: 600 15px var(--titre);
    letter-spacing: 0.02em;
  }
  .reponses small {
    display: flex;
    flex-wrap: wrap;
    gap: 2px 16px;
    font-size: 13px;
    color: #a9c1dc;
  }
  i {
    font-style: normal;
  }
  em {
    margin-right: 6px;
    font: 700 13px var(--titre);
    color: #cdb4ff;
  }
  .cout {
    color: #ffb58a;
  }
  .manque {
    color: #ff9a9a;
  }
  .bilan {
    font-weight: 600;
    font-size: 14.5px;
    color: #ffd36b;
  }
  .fait .btn {
    justify-self: start;
    min-height: 44px;
    margin-top: 6px;
  }
</style>
