<script lang="ts">
  // Le registre de l'État (D1154), maquette T8 (D1164, D1165) : chaque mouvement d'un stock de l'État, les plus récents
  // en tête, filtré par objet, lieu, cause et durée ; le bilan de la Capitale dit si son stock vaut ce que le registre y a
  // fait entrer et sortir. Dans le panneau d'essai (/admin) et, pour la ligue Logistic, dans l'Entrepôt de la Capitale.
  import { api, ErreurApi } from '../../lib/api';
  import { jeu, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { numeroCouvee } from '../../lib/couvees';
  import { bastions, nomBastion } from '../../lib/front';
  import { nomAtelier, nomInfra } from '../../lib/infrastructures';
  import { nomStructure, nomVille } from '../../lib/villes';
  import { nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { RegistreEtat } from '../../types/RegistreEtat';

  let { planete, lieu = '' }: { planete: string; lieu?: string } = $props();

  const t = textes.jeu.registre_etat;
  const causes: Record<string, string> = t.causes;
  const durees: Record<string, string> = t.durees;
  const planetes: Record<string, string> = textes.jeu.planetes;

  // D1432 (audit, O20) : les noms du jeu, plus ceux du code (`moteur/registre.rs`) ; un lieu inconnu garde le sien.
  const lieux: Record<string, string> = t.lieux;
  const objets: Record<string, string> = t.objets_essaim;
  const nomChose = (o: string) => objets[o] ?? nomObjet(o);
  function nomLieu(l: string): string {
    if (lieux[l]) return lieux[l];
    const i = l.indexOf(':');
    const genre = i < 0 ? '' : l.slice(0, i);
    const reste = l.slice(i + 1);
    const couvee = () => {
      const n = Number(reste);
      return remplir(textes.jeu.couvee.titre, { n: jeu.vue && Number.isFinite(n) ? numeroCouvee(n, jeu.vue) : reste });
    };
    switch (genre) {
      case 'gare':
        return remplir(t.gare, { n: Number(reste) + 1 });
      case 'train':
        return remplir(t.train, { n: reste });
      case 'bastion':
        return remplir(textes.jeu.front.titre, { nom: nomBastion(Number(reste)) || String(Number(reste) + 1) });
      case 'garnison':
        return remplir(t.garnison, { nom: nomBastion(Number(reste)) || String(Number(reste) + 1) });
      case 'superviseur':
      case 'infra':
        return nomStructure(l);
      case 'metropole':
        return nomVille(reste);
      case 'mine':
        return nomInfra(reste);
      case 'sol':
        return remplir(t.sol, { nom: nomInfra(reste) });
      case 'atelier':
        return nomAtelier(reste);
      case 'base':
      case 'colon':
        return t.colon;
      case 'couvee':
        return couvee();
      case 'ponte':
        return remplir(t.ponte, { nom: couvee() });
      case 'horde':
        return remplir(t.horde, { n: reste });
      case 'invasion':
        return remplir(t.invasion, { nom: planetes[reste] ?? reste });
      default:
        return l;
    }
  }
  /** Les lieux qu'on peut choisir : les stocks de l'État, et ceux que montrent les lignes. */
  const choixLieux = $derived.by(() => {
    const vus = new Set<string>(['capitale']);
    (jeu.catalogue?.carte.superviseurs ?? []).forEach((_, i) => vus.add(`gare:${i}`));
    bastions().forEach((_, i) => vus.add(`bastion:${i}`));
    for (const l of registre?.lignes ?? []) {
      vus.add(l.de);
      vus.add(l.vers);
    }
    if (ou) vus.add(ou);
    return [...vus].map((id) => ({ id, nom: nomLieu(id) })).sort((a, b) => a.nom.localeCompare(b.nom, 'fr', { numeric: true }));
  });

  let objet = $state('');
  let cause = $state('');
  let heures = $state(24);
  let ou = $state('');
  $effect(() => {
    ou = lieu;
  });

  let registre = $state<RegistreEtat | null>(null);
  let etat = $state<'charge' | 'ok' | 'refus' | 'erreur'>('charge');
  $effect(() => {
    void relire;
    const filtre = { objet, lieu: ou, cause, heures };
    etat = 'charge';
    api
      .registreEtat(filtre)
      .then((r) => {
        registre = r;
        etat = 'ok';
      })
      .catch((e: unknown) => (etat = e instanceof ErreurApi && e.statut === 403 ? 'refus' : 'erreur'));
  });

  const quand = (instant: number) =>
    new Date(instant * 1000).toLocaleString('fr-FR', { day: '2-digit', month: '2-digit', hour: '2-digit', minute: '2-digit' });
  let relire = $state(0);
  /** Une ligne dont la quantité s'écrirait 0 ne dit rien : elle est comptée, pas montrée. */
  const lignes = $derived((registre?.lignes ?? []).filter((l) => !/^0(\D|$)/.test(quantiteCourte(l.objet, l.quantite)) || /[1-9]/.test(quantiteCourte(l.objet, l.quantite))));
  const cachees = $derived((registre?.lignes.length ?? 0) - lignes.length);
  const ecarts = $derived(registre ? Object.entries(registre.ecarts).filter(([, e]) => Math.abs(e) > 1e-6) : []);
</script>

<section class="registre">
  <h3>{remplir(t.titre, { planete: planetes[planete] ?? planete })}</h3>
  <p class="aide">{t.aide}</p>
  {#if etat === 'refus'}
    <p class="note">{t.refus}</p>
  {:else if etat === 'erreur'}
    <p class="note" role="alert">{t.erreur}</p>
    <button class="btn relire" onclick={() => (relire += 1)}>{textes.jeu.reessayer}</button>
  {:else}
    <div class="filtres">
      <label>
        <span>{t.objet}</span>
        <select bind:value={objet}>
          <option value="">{t.tous}</option>
          {#each registre?.objets ?? [] as o (o)}<option value={o}>{nomChose(o)}</option>{/each}
        </select>
      </label>
      <label>
        <span>{t.lieu}</span>
        <select bind:value={ou}>
          <option value="">{t.tous}</option>
          {#each choixLieux as l (l.id)}<option value={l.id}>{l.nom}</option>{/each}
        </select>
      </label>
      <label>
        <span>{t.cause}</span>
        <select bind:value={cause}>
          <option value="">{t.toutes}</option>
          {#each registre?.causes ?? [] as c (c)}<option value={c}>{causes[c] ?? c}</option>{/each}
        </select>
      </label>
      <label>
        <span>{t.duree}</span>
        <select bind:value={heures}>
          {#each Object.entries(durees) as [h, nom] (h)}<option value={Number(h)}>{nom}</option>{/each}
        </select>
      </label>
      {#if registre}
        <span class="bilan" class:ecart={ecarts.length > 0}>
          {ecarts.length === 0 ? t.bilan_ok : remplir(t.bilan_ecart, { objets: ecarts.map(([o, e]) => `${nomChose(o)} ${nombre(e, 2)}`).join(', ') })}
        </span>
      {/if}
    </div>
    {#if etat === 'charge' && registre === null}
      <p class="note">{t.charge}</p>
    {:else if registre && lignes.length === 0}
      <p class="note">{t.vide}</p>
    {:else if registre}
      <div class="tableau" role="table">
        <div class="ligne tete" role="row">
          {#each Object.values(t.cols) as c (c)}<span role="columnheader">{c}</span>{/each}
        </div>
        {#each lignes as l, i (i)}
          <div class="ligne" role="row">
            <span class="mono" role="cell">{quand(l.instant)}</span>
            <span role="cell">{nomChose(l.objet)}</span>
            <span class="mono" role="cell">{quantiteCourte(l.objet, l.quantite)}</span>
            <span class="discret" role="cell">{nomLieu(l.de)}</span>
            <span class="discret" role="cell">{nomLieu(l.vers)}</span>
            <span class="discret" class:rouge={l.cause === 'pillage'} role="cell">{causes[l.cause] ?? l.cause}</span>
            <span class="discret" role="cell">{l.reference ? nomLieu(l.reference) : ''}</span>
          </div>
        {/each}
      </div>
      {#if cachees > 0}<p class="note">{remplir(t.cachees, { n: cachees })}</p>{/if}
      {#if registre.coupe}<p class="note">{remplir(t.coupe, { n: registre.lignes.length })}</p>{/if}
    {/if}
  {/if}
</section>

<style>
  .registre {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  h3 {
    margin: 0;
    font: 700 14px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
    color: #43d1ff;
  }
  .aide,
  .note {
    margin: 0;
    max-width: 860px;
    font-size: 13px;
    color: #c9dbef;
  }
  .note {
    color: #8fb0d3;
  }
  .filtres {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: 8px 12px;
  }
  .filtres label {
    display: flex;
    flex-direction: column;
    gap: 3px;
    font-size: 11px;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: #a9bcd3;
  }
  .relire {
    align-self: flex-start;
  }
  .filtres select {
    max-width: 230px;
    min-height: 32px;
    padding: 4px 8px;
    border: 1px solid rgba(120, 190, 255, 0.25);
    background: rgba(4, 10, 22, 0.74);
    color: #e8f3ff;
    font: 13px var(--corps);
  }
  .bilan {
    margin-left: auto;
    align-self: center;
    font: 12px var(--mono);
    color: #5fe0a0;
  }
  .bilan.ecart {
    color: #ffb547;
  }
  .tableau {
    padding: 0 12px 4px;
    border: 1px solid rgba(120, 190, 255, 0.2);
    background: rgba(4, 10, 22, 0.74);
    max-height: 420px;
    overflow: auto;
  }
  .ligne.tete {
    position: sticky;
    top: 0;
    background: rgb(6, 12, 24);
  }
  .ligne {
    display: grid;
    grid-template-columns: 96px minmax(100px, 1fr) 80px minmax(130px, 1.2fr) minmax(150px, 1.4fr) 130px minmax(100px, 1fr);
    gap: 10px;
    padding: 5px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.08);
    font-size: 13px;
    color: #e8f3ff;
  }
  .ligne.tete {
    border-top: none;
    padding: 8px 0;
    font: 700 11px/1 var(--corps);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: #a9bcd3;
  }
  .ligne span {
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .mono {
    font-family: var(--mono);
  }
  .discret {
    color: #8fb0d3;
  }
  .rouge {
    color: #ff5f5f;
  }
  /* Téléphone : une ligne du registre devient un bloc : quoi et combien, d'où vers où, pourquoi et quand. */
  @media (max-width: 900px) {
    .filtres label {
      flex: 1 1 42%;
      font-size: 12px;
    }
    .filtres select {
      max-width: none;
      width: 100%;
      min-height: 44px;
      font-size: 16px;
    }
    .bilan {
      margin-left: 0;
    }
    .ligne.tete {
      display: none;
    }
    .ligne {
      grid-template-columns: repeat(2, minmax(0, 1fr));
      gap: 2px 12px;
      padding: 8px 0;
    }
  }
</style>
