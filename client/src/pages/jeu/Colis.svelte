<script lang="ts">
  // Les colis (D949, cadre D948), au Quai : on achète un paquet et on y met ce qu'on veut de l'Entrepôt. Seul son
  // propriétaire en connaît le contenu. Chaque colis garde son historique, que la base de données écrit elle-même.
  import { api } from '../../lib/api';
  import { demander, fiche, jeu, libelleQuantite, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { duree, nombre, poids, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { Colis } from '../../types/Colis';
  import type { VueBase } from '../../types/VueBase';

  let { vue, objets, tic, changer }: { vue: VueBase; objets: string[]; tic: number; changer: () => void } = $props();
  const t = textes.jeu.colis;
  const regles = jeu.catalogue!.ligues.colis;

  let liste = $state<Colis[]>([]);
  function charger() {
    api
      .colis()
      .then((r) => (liste = r.colis))
      .catch(() => (liste = []));
  }
  $effect(() => {
    void tic;
    charger();
  });

  const enStockN = (o: string) => (vue.etat.entrepot as Record<string, number>)[o] ?? 0;
  const EN_COURS = ['pret', 'vers_gare', 'en_course', 'en_gare'];
  const enCours = $derived(liste.filter((c) => EN_COURS.includes(c.etat)));
  const finis = $derived(liste.filter((c) => !EN_COURS.includes(c.etat)).slice(0, 5));

  // Les lignes du paquet en préparation.
  let lignes = $state<{ objet: string; quantite: number }[]>([]);
  const libres = $derived(objets.filter((o) => !lignes.some((l) => l.objet === o)));
  function ajouter() {
    const o = libres[0];
    if (o) lignes.push({ objet: o, quantite: Math.min(1, enStockN(o)) || 1 });
  }
  const poidsPaquet = $derived(lignes.reduce((s, l) => s + (fiche(l.objet)?.poids_kg ?? 0) * (l.quantite || 0), 0));
  const ligneOk = (l: { objet: string; quantite: number }) =>
    l.quantite > 0 &&
    l.quantite <= enStockN(l.objet) + 1e-9 &&
    (fiche(l.objet)?.vrac || Number.isInteger(l.quantite));
  // D978 : on emballe avec le Packageur posé au Chantier.
  const packageur = $derived((vue.etat.modules.chantier ?? []).includes(jeu.catalogue!.production.chantier.packageur));
  // D1132 : le plus petit paquet qui contient tout ; son prix suit sa taille.
  const grand = regles.taille[regles.taille.length - 1];
  const paquet = $derived(regles.taille.find((p) => poidsPaquet <= p.poids_max_kg + 1e-6 && lignes.length <= p.objets_max) ?? null);
  const pret = $derived(
    packageur &&
    paquet !== null &&
    lignes.length > 0 &&
      lignes.every(ligneOk) &&
      new Set(lignes.map((l) => l.objet)).size === lignes.length &&
      vue.etat.tx >= paquet.prix_tx &&
      enCours.length < regles.par_colon_max,
  );

  async function emballer() {
    const contenu = Object.fromEntries(lignes.map((l) => [l.objet, l.quantite]));
    const ok = await demander(() => api.emballerColis({ contenu }), remplir(t.emballe, { kg: poids(poidsPaquet) }));
    if (ok) {
      lignes = [];
      changer();
    }
  }
  async function deballer(c: Colis) {
    if (await demander(() => api.deballerColis({ colis: c.id }), t.deballe)) changer();
  }

  let ouvert = $state<string | null>(null);
  const code = (c: Colis) => c.id.slice(0, 6).toUpperCase();
  const contenu = (c: Colis) =>
    Object.entries(c.contenu)
      .map(([o, q]) => libelleQuantite(o, q))
      .join(', ');
  const etatDe = (e: string) => (t.etats as Record<string, string>)[e] ?? e;
  const evenementDe = (e: string) => (t.evenements as Record<string, string>)[e] ?? e;
  const ilYA = (instant: number) => remplir(t.il_y_a, { temps: duree(Math.max(0, vue.maintenant - instant)) });
</script>

{#snippet carte(c: Colis)}
  <li>
    <div class="quoi">
      <b>{remplir(t.nom, { code: code(c) })} · {poids(c.poids_kg)} · <span class="etat">{etatDe(c.etat)}</span></b>
      <span>{contenu(c)}</span>
    </div>
    <div class="boutons">
      {#if c.etat === 'pret' && c.lieu === 'base'}
        <button class="btn sm" disabled={jeu.occupe} onclick={() => void deballer(c)}>{t.defaire}</button>
      {/if}
      <button class="btn sm" aria-expanded={ouvert === c.id} onclick={() => (ouvert = ouvert === c.id ? null : c.id)}>
        {t.historique}
      </button>
    </div>
    {#if ouvert === c.id}
      <ol class="historique">
        {#each c.historique as e, i (i)}
          <li>
            <span class="quand">{ilYA(e.instant)}</span>
            {evenementDe(e.evenement)}{e.acteur ? ` · ${e.acteur}` : ''}{e.detail ? ` · ${e.detail}` : ''}
          </li>
        {/each}
      </ol>
    {/if}
  </li>
{/snippet}

<div class="bloc colis">
  <h4>{remplir(t.titre, { n: enCours.length, max: regles.par_colon_max })}</h4>
  <p class="note">{remplir(t.aide, { tailles: regles.taille.map((p) => remplir(t.taille, { nom: (t.tailles as Record<string, string>)[p.id] ?? p.id, kg: poids(p.poids_max_kg), n: p.objets_max, tx: nombre(p.prix_tx) })).join(' ; ') })}</p>

  {#if lignes.length > 0}
    <ul class="lignes">
      {#each lignes as l, i (i)}
        <li>
          <select bind:value={l.objet} aria-label={t.objet}>
            {#each objets.filter((o) => o === l.objet || !lignes.some((m) => m.objet === o)) as o (o)}
              <option value={o}>{nomObjet(o)} · {quantiteCourte(o, enStockN(o))}</option>
            {/each}
          </select>
          <input type="number" min="0" step={fiche(l.objet)?.vrac ? 10 : 1} bind:value={l.quantite} aria-label={t.quantite} />
          <button class="btn sm" class:faux={!ligneOk(l)} onclick={() => (l.quantite = Math.floor(enStockN(l.objet)))}>{t.tout}</button>
          <button class="btn sm" aria-label={t.retirer} onclick={() => lignes.splice(i, 1)}>✕</button>
        </li>
      {/each}
    </ul>
  {/if}
  {#if !packageur}<p class="note wa">{t.sans_packageur}</p>{/if}
  <div class="rangee">
    <button class="btn sm" disabled={libres.length === 0 || lignes.length >= grand.objets_max} onclick={ajouter}>{t.ajouter}</button>
    {#if lignes.length > 0}
      <span class="note">{remplir(t.poids, { kg: poids(poidsPaquet), max: poids((paquet ?? grand).poids_max_kg) })}</span>
      <button class="btn plein" disabled={jeu.occupe || !pret} onclick={() => void emballer()}>
        {paquet ? remplir(t.emballer, { nom: (t.tailles as Record<string, string>)[paquet.id] ?? paquet.id, tx: nombre(paquet.prix_tx) }) : t.trop_gros}
      </button>
    {/if}
  </div>

  {#if enCours.length > 0 || finis.length > 0}
    <ul class="liste">
      {#each enCours as c (c.id)}{@render carte(c)}{/each}
      {#each finis as c (c.id)}{@render carte(c)}{/each}
    </ul>
  {/if}
</div>

<style>
  /* Le cadre des blocs du Quai (Fret.svelte), et le violet de la ligue Logistic (D948). */
  .bloc {
    display: grid;
    gap: 8px;
    padding: 10px 12px;
    background: rgba(6, 13, 26, 0.6);
    border: 1px solid rgba(120, 190, 255, 0.15);
    border-left: 3px solid #9d6bff;
  }
  h4 {
    margin: 0;
    font: 700 13px/1.2 Rajdhani, sans-serif;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  .note {
    margin: 0;
    color: #8fb0d3;
    font-size: 13px;
    line-height: 1.45;
  }
  input,
  select {
    padding: 6px 8px;
    color: #e6f0ff;
    background: rgba(4, 10, 20, 0.8);
    border: 1px solid rgba(120, 190, 255, 0.25);
    font: inherit;
  }
  .colis .lignes,
  .colis .liste,
  .historique {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .lignes li {
    display: grid;
    grid-template-columns: 1fr 120px auto auto;
    gap: 8px;
    margin-bottom: 6px;
  }
  .rangee {
    display: flex;
    gap: 10px;
    align-items: center;
    flex-wrap: wrap;
  }
  .liste > li {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 6px 10px;
    padding: 8px 0;
    border-top: 1px solid rgba(157, 107, 255, 0.25);
  }
  .quoi {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .quoi span {
    font-size: 12px;
    opacity: 0.8;
  }
  .etat {
    color: #c4a6ff;
  }
  .boutons {
    display: flex;
    gap: 6px;
    align-items: start;
  }
  .historique {
    grid-column: 1 / -1;
    font-size: 12px;
    border-left: 2px solid #9d6bff;
    padding-left: 10px;
  }
  .quand {
    opacity: 0.6;
    margin-right: 6px;
  }
  .faux {
    outline: 1px solid #e5484d;
  }
</style>
