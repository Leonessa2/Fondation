<script lang="ts">
  import { monnaie, nomMonnaie } from '../../lib/monnaie.svelte';
  // La Bourse des Traders (D983), en sous-pages (D996 ; Preda : « il faut améliorer le bâtiment Bourse avec des
  // sous-pages car sinon trop compliqué, il faut pouvoir voir les graphiques des compagnies ainsi qu'un historique des
  // actions entreprises ») : Marché, Compagnie (graphique et ordre), Portefeuille, Historique, Prêts, Change. D1850 : les
  // trois planètes côte à côte, les nouvelles, le passage d'une planète à l'autre et (D1851) les ordres en attente.
  import { api } from '../../lib/api';
  import { agir, demander, jeu } from '../../lib/base.svelte';
  import { duree, nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { CoursVu } from '../../types/CoursVu';
  import type { GesteBourse } from '../../types/GesteBourse';
  import type { NouvelleBourse } from '../../types/NouvelleBourse';
  import type { Prets } from '../../types/Prets';
  import type { VueBase } from '../../types/VueBase';
  import Panneau from './circuit/Panneau.svelte';
  import Change from './Change.svelte';
  import Courbe from './Courbe.svelte';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.bourse;
  const planetes: Record<string, string> = textes.jeu.planetes;
  const compagnies: Record<string, { nom: string }> = textes.jeu.compagnies;
  // D1856 : le fonds « S&NP », et les petites compagnies (« ville.numéro »), cotées sur leur seule planète.
  const FONDS = 'snp';
  const villes: Record<string, { nom: string }> = textes.jeu.villes;
  const villeDe = (id: string) => (id.includes('.') ? id.split('.')[0] : '');
  function nomCompagnie(id: string): string {
    if (id === FONDS) return t.fonds;
    const noms = (t.locales as Record<string, string[]>)[villeDe(id)];
    return noms?.[Number(id.split('.')[1]) % noms.length] ?? compagnies[id]?.nom ?? id;
  }
  /** Où elle est cotée : sa Métropole, ou la planète. */
  const lieu = (id: string, p: string) => villes[villeDe(id)]?.nom ?? nomPlanete(p);
  const nomPlanete = (id: string) => planetes[id] ?? id;

  type Onglet = 'marche' | 'compagnie' | 'portefeuille' | 'historique' | 'prets' | 'change';
  const ONGLETS: Onglet[] = ['portefeuille', 'marche', 'compagnie', 'historique', 'prets', 'change'];
  // B-BOU (D1432) : un colon qui a des actions arrive sur les siennes.
  // svelte-ignore state_referenced_locally
  let onglet = $state<Onglet>(Object.keys(vue.etat.portefeuille).length > 0 ? 'portefeuille' : 'marche');

  const PERIODES = [
    { id: 'j1', s: 86_400 },
    { id: 'j7', s: 7 * 86_400 },
    { id: 'j30', s: 30 * 86_400 },
  ] as const;
  let periode = $state<(typeof PERIODES)[number]['id']>('j1');
  const dureePeriode = $derived(PERIODES.find((p) => p.id === periode)?.s ?? 86_400);
  const nomPeriode = $derived((t.periodes as Record<string, string>)[periode] ?? periode);

  const bourse = $derived(vue.bourse ?? null);
  const listees = $derived(bourse?.planetes ?? []);
  let choisie = $state('');
  const planete = $derived(listees.includes(choisie) ? choisie : (listees[0] ?? ''));
  const lignes = $derived(bourse?.cours.filter((c) => c.planete === planete) ?? []);
  let compagnieChoisie = $state('');
  const compagnie = $derived(lignes.some((c) => c.compagnie === compagnieChoisie) ? compagnieChoisie : (lignes[0]?.compagnie ?? ''));
  const coursChoisi = $derived(lignes.find((c) => c.compagnie === compagnie) ?? null);
  /** Le nombre d'actions de chaque ordre, par compagnie. */
  let quantites = $state<Record<string, number>>({});

  // D1850 : les courbes viennent du serveur, une nouvelle à chaque cloche. Elles se lisent au prix de référence de l'action
  // (1 000 pour l'indice).
  let series = $state<Record<string, [number, number][]>>({});
  const quoi = $derived(onglet === 'marche' ? 'indice' : onglet === 'compagnie' ? compagnie : '');
  const cloche = $derived(vue.etat.marche.le);
  $effect(() => {
    void cloche;
    const [q, heures] = [quoi, dureePeriode / 3600];
    if (!q) return;
    let perime = false;
    api.courbesBourse(q, heures).then(
      (c) => {
        if (!perime) series = c.planetes;
      },
      () => {
        if (!perime) series = {};
      },
    );
    return () => (perime = true);
  });
  const regles = jeu.catalogue!.ligues.bourse;
  function prixDepart(id: string): number {
    if (id === 'indice') return 1000;
    if (id === FONDS) return regles.fonds.prix;
    if (villeDe(id)) return regles.locales.prix;
    return regles.compagnie.find((c) => c.id === id)?.prix ?? 1;
  }
  const echelle = $derived(prixDepart(quoi));
  const petites = $derived(bourse?.cours.filter((c) => villeDe(c.compagnie)) ?? []);
  const serie = (p: string) => (series[p] ?? []).map(([le, v]): [number, number] => [le, v * echelle]);
  const autres = $derived(listees.filter((p) => p !== planete).map(serie));

  function signe(pct: number): string {
    return `${pct >= 0 ? '+' : ''}${nombre(pct, 2)} %`;
  }
  // D987 : les actions d'une autre planète se paient dans sa monnaie.
  const etrangere = $derived(planete !== vue.etat.planete);
  const caisse = $derived(etrangere ? (vue.etat.devises[planete] ?? 0) : vue.etat.tx);
  const unite = $derived(nomMonnaie(planete));
  function position(compagnie: string) {
    return vue.etat.portefeuille[`${planete}:${compagnie}`] ?? null;
  }
  /** Le prix moyen d'un ordre de `n` actions (négatif : une vente) : le cours glisse à mesure (comme le moteur). */
  function prixMoyen(c: CoursVu, n: number): number {
    const pente = c.glisse * n;
    const propre = Math.abs(pente) < 1e-9 ? 0 : Math.expm1(pente) / pente - 1;
    return c.prix + c.propre * propre + (c.commune * n) / 2;
  }
  const coursDe = (p: string, co: string) => bourse?.cours.find((c) => c.planete === p && c.compagnie === co) ?? null;
  function quantite(compagnie: string): number {
    return Math.max(1, Math.floor(quantites[compagnie] ?? 10));
  }
  function ouvrir(c: string, p = planete) {
    compagnieChoisie = c;
    choisie = p;
    onglet = 'compagnie';
  }

  // Le portefeuille, toutes planètes.
  const positions = $derived(
    Object.entries(vue.etat.portefeuille).map(([cle, p]) => {
      const [pl, co] = cle.split(':');
      const prix = coursDe(pl, co)?.prix ?? 0;
      return { cle, planete: pl, compagnie: co, nombre: p.nombre, cout: p.cout_tx, valeur: p.nombre * prix };
    }),
  );

  const dividendes = $derived(Object.entries(vue.etat.dividendes ?? {}).filter(([, tx]) => tx >= 1));
  const passages = $derived(vue.etat.passages_bourse ?? []);
  const attente = $derived(vue.etat.ordres_bourse ?? []);

  // Les nouvelles : une affaire de la compagnie (un numéro), un fait de la planète (D1854), ou une rumeur (D1853).
  function texteNouvelle(n: NouvelleBourse): string {
    const l = t.nouvelles_locales;
    if (villeDe(n.compagnie)) {
      if (n.sujet === 'proche') return remplir(l.proche, { ville: lieu(n.compagnie, n.planete) });
      if (n.sujet === 'rachat' || n.sujet === 'faillite') return l[n.sujet];
      return l[n.hausse ? 'hausse' : 'baisse'][Number(n.sujet)] ?? '';
    }
    if (n.sujet === 'rumeur') return (t.rumeurs as Record<string, string>)[n.compagnie] ?? '';
    const fait = (t.faits as Record<string, Record<string, string>>)[n.sujet]?.[`${n.compagnie}_${n.hausse ? 'hausse' : 'baisse'}`];
    const affaires = (t.nouvelles as Record<string, { hausse: string[]; baisse: string[] }>)[n.compagnie];
    return fait ?? affaires?.[n.hausse ? 'hausse' : 'baisse'][Number(n.sujet)] ?? '';
  }
  function age(le: number): string {
    const s = Date.now() / 1000 - le;
    return s < 60 ? t.a_l_instant : remplir(t.il_y_a, { temps: duree(s) });
  }

  // L'historique, le plus récent d'abord.
  const historique = $derived([...(vue.etat.historique_bourse ?? [])].reverse());
  const date = (s: number) =>
    new Date(s * 1000).toLocaleString('fr-FR', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' });
  function detail(g: GesteBourse): string {
    const h = t.historique;
    switch (g.genre) {
      case 'achat':
      case 'vente':
      case 'rachat':
      case 'faillite':
        return remplir(h.ordre, { n: nombre(g.nombre), nom: nomCompagnie(g.compagnie), planete: nomPlanete(g.planete), prix: nombre(g.prix, 2) });
      case 'pret_offert':
        return remplir(h.offre, { taux: nombre(g.taux_pct ?? 0, 1), jours: g.jours ?? 0 });
      case 'passage': {
        const [compagnie, vers] = g.compagnie.split(':');
        return remplir(h.passage, { n: nombre(g.nombre), nom: nomCompagnie(compagnie), de: nomPlanete(g.planete), vers: nomPlanete(vers) });
      }
      case 'dividende':
        return nomPlanete(g.planete);
      case 'change':
        return remplir(h.change, { de: nomMonnaie(g.planete), recu: nombre(g.nombre), vers: nomMonnaie(g.compagnie) });
      default:
        return '';
    }
  }
  const sortant = (g: GesteBourse) => g.genre === 'achat' || g.genre === 'pret_offert' || g.genre === 'change' || g.genre === 'passage';
  const uniteGeste = (g: GesteBourse) => (['change', 'achat', 'vente', 'passage', 'dividende', 'rachat', 'faillite'].includes(g.genre) ? nomMonnaie(g.planete) : monnaie.sigle);

  // D985 : le Trader prête ses TX ; ses offres paraissent chez Floresance.
  const tp = textes.jeu.prets_trader;
  const rp = jeu.catalogue!.capitale.prets;
  let prets = $state<Prets | null>(null);
  async function chargerPrets() {
    try {
      prets = await api.prets();
    } catch {
      prets = null;
    }
  }
  $effect(() => {
    void chargerPrets();
  });
  const miennes = $derived(prets?.offres.filter((o) => o.mienne) ?? []);
  let offre = $state({ montant: 5000, taux: 10, jours: 7 });
  /** D1447 : la prime d'assurance du prêt proposé (comme le moteur). */
  const prime = $derived(Math.ceil((Math.max(0, offre.montant || 0) * rp.assurance_pct) / 100 - 1e-9));
  async function offrir() {
    const demande = { montant_tx: Math.floor(offre.montant), taux_pct: offre.taux, jours: Math.floor(offre.jours) };
    await demander(() => api.offrirPret(demande), tp.offert);
    void chargerPrets();
  }
  async function retirer(id: number) {
    await demander(() => api.retirerPret({ offre: id }), tp.retire);
    void chargerPrets();
  }

  function ordre(achat: boolean, compagnie: string) {
    const n = quantite(compagnie);
    void agir(
      { type: achat ? 'acheter_actions' : 'vendre_actions', planete, compagnie, nombre: n },
      remplir(achat ? t.achete : t.vendu, { n, nom: nomCompagnie(compagnie) }),
    );
  }
  function passer(vers: string) {
    const n = quantite(compagnie);
    void agir(
      { type: 'passer_actions', planete, vers, compagnie, nombre: n },
      remplir(t.passe, { n, nom: nomCompagnie(compagnie), planete: nomPlanete(vers) }),
    );
  }
  /** Ce qu'il faut changer de sa monnaie pour payer `cout` dans celle de la planète (0 : rien ne manque). */
  function manque(cout: number): number {
    const c = vue.change;
    if (!etrangere || caisse >= cout || c.frais_bourse_pct == null) return 0;
    const taux = (c.taux[planete] ?? 1) / (c.taux[vue.etat.planete] ?? 1);
    return Math.ceil(((cout - caisse) * taux) / (1 - c.frais_bourse_pct / 100)) + 1;
  }
  /** D1851 : le prix d'un ordre en attente, par action ; au départ, le cours arrondi. */
  let limites = $state<Record<string, number>>({});
  const limite = $derived(Math.round((limites[`${planete}:${compagnie}`] ?? coursChoisi?.prix ?? 0) * 10) / 10);
  function attendre(achat: boolean) {
    void agir({ type: 'poser_ordre', achat, planete, compagnie, nombre: quantite(compagnie), limite }, t.ordre_pose);
  }
</script>

{#snippet periodes()}
  <div class="periodes" role="group" aria-label={t.periode}>
    {#each PERIODES as p (p.id)}
      <button class="btn sm ghost" class:choisi={p.id === periode} aria-pressed={p.id === periode} onclick={() => (periode = p.id)}>
        {(t.periodes as Record<string, string>)[p.id]}
      </button>
    {/each}
  </div>
{/snippet}

{#snippet indices()}
  <div class="planetes" role="tablist">
    {#each listees as p (p)}
      {@const variation = bourse?.variations_indices[p] ?? 0}
      <button role="tab" aria-selected={p === planete} class="indice" class:choisi={p === planete} onclick={() => (choisie = p)}>
        <span>{remplir(t.indice, { planete: nomPlanete(p) })}</span>
        <b>{nombre(bourse?.indices[p] ?? 0, 1)}</b>
        <em class:hausse={variation >= 0} class:baisse={variation < 0}>{signe(variation)}</em>
      </button>
    {/each}
  </div>
{/snippet}

{#if bourse}
  <Panneau titre={t.titre} badge={remplir(t.frais, { pct: nombre(bourse.frais_pct, 2) })}>
    <div class="onglets" role="tablist" aria-label={t.titre}>
      {#each ONGLETS as o (o)}
        <button role="tab" aria-selected={o === onglet} class:choisi={o === onglet} onclick={() => (onglet = o)}>
          {(t.onglets as Record<string, string>)[o]}
        </button>
      {/each}
    </div>

    {#if onglet === 'marche'}
      <table class="marche">
        <thead>
          <tr><th>{t.compagnie}</th>{#each listees as p (p)}<th>{nomPlanete(p)} · {nomMonnaie(p)}</th>{/each}</tr>
        </thead>
        <tbody>
          {#each [FONDS, ...regles.compagnie.map((c) => c.id)] as id (id)}
            <tr>
              <td><b>{nomCompagnie(id)}</b></td>
              {#each listees as p (p)}
                {@const c = coursDe(p, id)}
                {@const n = vue.etat.portefeuille[`${p}:${id}`]?.nombre ?? 0}
                <td>
                  {#if c}
                    <button class="cours" class:tenue={n > 0} onclick={() => ouvrir(id, p)}>
                      <span>{nombre(c.prix, 2)}</span>
                      <em class:bas={c.ecart_pct < 0} class:cher={c.ecart_pct >= 0}>{signe(c.ecart_pct)}</em>
                      {#if n > 0}<small>× {nombre(n)}</small>{/if}
                    </button>
                  {/if}
                </td>
              {/each}
            </tr>
          {/each}
        </tbody>
      </table>
      <p class="note">{t.ecart}</p>
      <h4>{t.petites}</h4>
      <div class="petites">
        {#each listees as p (p)}
          <div>
            <small>{nomPlanete(p)}</small>
            {#each petites.filter((c) => c.planete === p) as c (c.compagnie)}
              {@const n = vue.etat.portefeuille[`${p}:${c.compagnie}`]?.nombre ?? 0}
              <button class="petite" class:tenue={n > 0} onclick={() => ouvrir(c.compagnie, p)}>
                <span><b>{nomCompagnie(c.compagnie)}</b><small>{lieu(c.compagnie, p)}{n > 0 ? ` · × ${nombre(n)}` : ''}</small></span>
                {#if c.tension}<i class={c.tension}>{t.tensions[c.tension]}</i>{/if}
                <span class="prix">{nombre(c.prix, 2)}<em class:hausse={c.variation_pct >= 0} class:baisse={c.variation_pct < 0}>{signe(c.variation_pct)}</em></span>
              </button>
            {/each}
          </div>
        {/each}
      </div>
      <h4>{t.nouvelles_titre}</h4>
      {#if vue.etat.marche.nouvelles.length === 0}
        <p class="note">{t.sans_nouvelle}</p>
      {:else}
        <ul class="nouvelles">
          {#each vue.etat.marche.nouvelles as n, i (i)}
            <li>
              <button onclick={() => ouvrir(n.compagnie, n.planete)}>
                {#if n.sujet === 'rumeur'}
                  <b>?</b>
                  <span><strong>{t.rumeur}</strong> {texteNouvelle(n)}</span>
                {:else}
                  <b class:hausse={n.hausse} class:baisse={!n.hausse}>{(n.hausse ? '▲' : '▼').repeat(n.forte ? 2 : 1)}</b>
                  <span><strong>{nomCompagnie(n.compagnie)} · {lieu(n.compagnie, n.planete)}</strong> {texteNouvelle(n)}</span>
                {/if}
                <small>{age(n.le)}</small>
              </button>
            </li>
          {/each}
        </ul>
      {/if}
      <div class="tete">
        <h4>{remplir(t.courbe_indice, { planete: nomPlanete(planete), periode: nomPeriode })}</h4>
        {@render periodes()}
      </div>
      {@render indices()}
      <Courbe points={serie(planete)} {autres} />
    {:else if onglet === 'compagnie'}
      <div class="compagnies" role="tablist">
        {#each lignes as c (c.compagnie)}
          <button role="tab" aria-selected={c.compagnie === compagnie} class="btn sm ghost" class:choisi={c.compagnie === compagnie} onclick={() => (compagnieChoisie = c.compagnie)}>
            {nomCompagnie(c.compagnie)}
          </button>
        {/each}
      </div>
      {#if coursChoisi}
        {@const p = position(compagnie)}
        {@const valeur = p ? p.nombre * coursChoisi.prix : 0}
        {@const n = quantite(compagnie)}
        {@const cout = Math.ceil(prixMoyen(coursChoisi, n) * n * (1 + bourse.frais_pct / 100))}
        {@const change = manque(cout)}
        {@const passage = Math.ceil((coursChoisi.prix * n * jeu.catalogue!.ligues.bourse.passage_pct) / 100 - 1e-9)}
        <div class="planetes" role="tablist">
          {#each listees as pl (pl)}
            {@const c = coursDe(pl, compagnie)}
            {#if c}
              <button role="tab" aria-selected={pl === planete} class="indice" class:choisi={pl === planete} onclick={() => (choisie = pl)}>
                <span>{nomPlanete(pl)}</span>
                <b>{nombre(c.prix, 2)} {nomMonnaie(pl)}</b>
                <em class:bas={c.ecart_pct < 0} class:cher={c.ecart_pct >= 0}>{signe(c.ecart_pct)}</em>
              </button>
            {/if}
          {/each}
        </div>
        <div class="deux">
        <div>
        <div class="tete">
          <h4>{nomCompagnie(compagnie)} · {lieu(compagnie, planete)}</h4>
          <span>{#if coursChoisi.tension}<i class={coursChoisi.tension}>{t.tensions[coursChoisi.tension]}</i> {/if}<b>{nombre(coursChoisi.prix, 2)}</b> {unite} <em class:hausse={coursChoisi.variation_pct >= 0} class:baisse={coursChoisi.variation_pct < 0}>{signe(coursChoisi.variation_pct)} · {t.jour}</em></span>
        </div>
        <div class="chiffres">
          <span><small>{t.detenues}</small><b>{p ? nombre(p.nombre) : '—'}</b></span>
          <span><small>{t.paye}</small><b>{p ? `${nombre(p.cout_tx)} ${unite}` : '—'}</b></span>
          <span><small>{t.valeur}</small><b>{p ? `${nombre(valeur)} ${unite}` : '—'}</b></span>
          {#if p}<span><small>{t.gain}</small><b class:hausse={valeur >= p.cout_tx} class:baisse={valeur < p.cout_tx}>{signe((valeur / Math.max(1, p.cout_tx) - 1) * 100)}</b></span>{/if}
        </div>
        <div class="ordre grand">
          <input
            type="number"
            min="1"
            step="1"
            aria-label={t.nombre}
            value={quantite(compagnie)}
            oninput={(e) => (quantites[compagnie] = Number((e.currentTarget as HTMLInputElement).value))}
          />
          <button class="btn sm" disabled={jeu.occupe || caisse < cout} onclick={() => ordre(true, compagnie)}>
            {remplir(t.acheter_pour, { tx: nombre(cout), unite })}
          </button>
          <button class="btn sm" disabled={jeu.occupe || !p || p.nombre < n} onclick={() => ordre(false, compagnie)}>
            {remplir(t.vendre_pour, { tx: nombre(Math.floor(prixMoyen(coursChoisi, -n) * n * (1 - bourse.frais_pct / 100))), unite })}
          </button>
        </div>
        {#if etrangere}
          <div class="ordre grand">
            <span>{remplir(t.caisse_etrangere, { tx: nombre(caisse), unite })}</span>
            {#if change > 0}
              <button class="btn sm ghost" disabled={jeu.occupe || vue.etat.tx < change} onclick={() => void agir({ type: 'changer', de: vue.etat.planete, vers: planete, montant: change, bourse: true }, textes.jeu.change.change)}>
                {remplir(t.changer, { tx: nombre(change), unite: monnaie.sigle })}
              </button>
            {/if}
          </div>
        {/if}
        {#if !villeDe(compagnie)}
        <div class="ordre grand">
          <span>{t.faire_passer}</span>
          {#each listees.filter((x) => x !== planete) as vers (vers)}
            <button class="btn sm ghost" disabled={jeu.occupe || !p || p.nombre < n || caisse < passage} onclick={() => passer(vers)}>
              {remplir(t.vers, { planete: nomPlanete(vers), temps: duree(bourse.passages_s[`${planete}:${vers}`] ?? 0), tx: nombre(passage), unite })}
            </button>
          {/each}
        </div>
        {/if}
        <div class="ordre grand">
          <span>{t.a_ce_prix}</span>
          <input
            type="number"
            min="0"
            step="0.1"
            aria-label={t.a_ce_prix}
            value={limite}
            oninput={(e) => (limites[`${planete}:${compagnie}`] = Number((e.currentTarget as HTMLInputElement).value))}
          />
          <button class="btn sm ghost" disabled={jeu.occupe || limite <= 0 || attente.length >= bourse.ordres_max} onclick={() => attendre(true)}>{t.acheter}</button>
          <button class="btn sm ghost" disabled={jeu.occupe || limite <= 0 || attente.length >= bourse.ordres_max} onclick={() => attendre(false)}>{t.vendre}</button>
          <small>{remplir(t.attente, { n: attente.length, max: bourse.ordres_max })}</small>
        </div>
        </div>
        <div>
          {@render periodes()}
          <Courbe points={serie(planete)} {autres} {unite} />
        </div>
        </div>
      {/if}
    {:else if onglet === 'portefeuille'}
      <div class="tete">
        <span class="nb">{remplir(t.portefeuille_plein, { pct: nombre((100 * bourse.engage_tx) / Math.max(1, bourse.plafond_tx)), n: nombre(bourse.engage_tx), max: nombre(bourse.plafond_tx), unite: monnaie.sigle })}</span>
        {#if dividendes.length > 0}
          <span class="nb">{t.dividendes} : {dividendes.map(([p, tx]) => `${nombre(tx)} ${nomMonnaie(p)}`).join(' · ')}</span>
        {/if}
      </div>
      <div class="jauge"><i style:width="{Math.min(100, (100 * bourse.engage_tx) / Math.max(1, bourse.plafond_tx))}%"></i></div>
      {#if positions.length === 0}
        <p class="note">{t.portefeuille_vide}</p>
      {:else}
        <table>
          <thead>
            <tr><th>{t.compagnie}</th><th>{t.planete}</th><th>{t.detenues}</th><th>{t.paye}</th><th>{t.valeur}</th><th>{t.gain}</th></tr>
          </thead>
          <tbody>
            {#each positions as p (p.cle)}
              <tr class="cliquable" onclick={() => { choisie = p.planete; ouvrir(p.compagnie); }}>
                <td><b>{nomCompagnie(p.compagnie)}</b></td>
                <td>{nomPlanete(p.planete)}</td>
                <td class="nb">{nombre(p.nombre)}</td>
                <td class="nb">{nombre(p.cout)} {nomMonnaie(p.planete)}</td>
                <td class="nb">{nombre(p.valeur)} {nomMonnaie(p.planete)}</td>
                <td class="nb" class:hausse={p.valeur >= p.cout} class:baisse={p.valeur < p.cout}>
                  {p.valeur - p.cout >= 0 ? '+' : ''}{nombre(p.valeur - p.cout)} {nomMonnaie(p.planete)}
                  <small>{signe((p.valeur / Math.max(1, p.cout) - 1) * 100)}</small>
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      {/if}
      {#if passages.length > 0}
        <h4>{t.en_route}</h4>
        <ul class="liste">
          {#each passages as x, i (i)}
            <li>
              {remplir(t.ligne_route, { n: nombre(x.nombre), nom: nomCompagnie(x.compagnie), de: nomPlanete(x.planete), vers: nomPlanete(x.vers), temps: duree(x.arrivee - vue.maintenant) })}
            </li>
          {/each}
        </ul>
      {/if}
      {#if attente.length > 0}
        <h4>{remplir(t.attente, { n: attente.length, max: bourse.ordres_max })}</h4>
        <ul class="liste">
          {#each attente as o (o.numero)}
            <li>
              {remplir(o.achat ? t.ordre_achat : t.ordre_vente, { n: nombre(o.nombre), nom: nomCompagnie(o.compagnie), planete: nomPlanete(o.planete), prix: nombre(o.limite, 2), unite: nomMonnaie(o.planete) })}
              <button class="btn sm ghost" disabled={jeu.occupe} onclick={() => void agir({ type: 'retirer_ordre', numero: o.numero }, t.ordre_retire)}>{t.retirer}</button>
            </li>
          {/each}
        </ul>
      {/if}
    {:else if onglet === 'historique'}
      {#if historique.length === 0}
        <p class="note">{t.historique.vide}</p>
      {:else}
        <table>
          <thead>
            <tr><th>{t.historique.date}</th><th>{t.historique.geste}</th><th>{t.historique.detail}</th><th>{t.historique.montant}</th><th>{t.historique.frais}</th><th>{t.gain}</th></tr>
          </thead>
          <tbody>
            {#each historique as g, i (i)}
              <tr>
                <td class="nb">{date(g.le)}</td>
                <td><b>{(t.historique.genres as Record<string, string>)[g.genre] ?? g.genre}</b></td>
                <td>{detail(g)}</td>
                <td class="nb" class:baisse={sortant(g)} class:hausse={!sortant(g)}>{sortant(g) ? '−' : '+'}{nombre(g.montant_tx)} {uniteGeste(g)}</td>
                <td class="nb">{g.frais_tx ? `${nombre(g.frais_tx)} ${uniteGeste(g)}` : '—'}</td>
                <td class="nb" class:hausse={(g.gain_tx ?? 0) >= 0} class:baisse={(g.gain_tx ?? 0) < 0}>
                  {g.gain_tx != null ? `${g.gain_tx >= 0 ? '+' : ''}${nombre(g.gain_tx)} ${uniteGeste(g)}` : '—'}
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      {/if}
    {:else if onglet === 'prets'}
      <p class="note">{tp.aide}</p>
      <div class="offre">
        <label>{tp.montant} <input type="number" min="1" max={rp.trader_montant_max_tx} step="100" bind:value={offre.montant} /></label>
        <label>{tp.taux} <input type="number" min={rp.trader_taux_min_pct} max={rp.trader_taux_max_pct} step="0.5" bind:value={offre.taux} /></label>
        <label>{tp.jours} <input type="number" min="1" max={rp.trader_jours_max} step="1" bind:value={offre.jours} /></label>
        <button
          class="btn sm"
          disabled={jeu.occupe || miennes.length >= rp.trader_offres_max || vue.etat.tx < offre.montant + prime || offre.taux < rp.trader_taux_min_pct}
          onclick={() => void offrir()}
        >
          {tp.offrir}
        </button>
      </div>
      <!-- D1447 : la prime d'assurance, payée avec le prêt. -->
      <p class="note">{remplir(tp.total, { total: nombre(offre.montant + prime), prime: nombre(prime), pct: nombre(rp.assurance_pct, 1) })}</p>
      <h4>{tp.mes_offres} · {remplir(tp.offres, { n: miennes.length, max: rp.trader_offres_max })}</h4>
      {#if miennes.length === 0}
        <p class="note">{tp.aucune}</p>
      {:else}
        <ul class="liste">
          {#each miennes as o (o.id)}
            <li>
              {remplir(tp.ligne, { montant: nombre(o.montant_tx), taux: nombre(o.taux_pct, 1), jours: o.jours })}
              <button class="btn sm" disabled={jeu.occupe} onclick={() => void retirer(o.id)}>{tp.retirer}</button>
            </li>
          {/each}
        </ul>
      {/if}
      {#if prets && prets.accordes.length > 0}
        <h4>{tp.accordes}</h4>
        <table>
          <thead><tr><th>{tp.emprunteur}</th><th>{tp.montant}</th><th>{tp.taux}</th><th>{tp.verse}</th><th>{tp.assure}</th></tr></thead>
          <tbody>
            {#each prets.accordes as a, i (i)}
              <tr>
                <td><b>{a.emprunteur || textes.jeu.suppression.parti}</b></td>
                <td class="nb">{nombre(a.montant_tx)} {monnaie.sigle}</td>
                <td class="nb">{nombre(a.taux_pct, 1)} %</td>
                <td class="nb">{nombre(a.verse_tx)} {monnaie.sigle}</td>
                <td class="nb">{a.assure_tx ? `${nombre(a.assure_tx)} ${monnaie.sigle}` : '—'}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      {/if}
    {:else if onglet === 'change'}
      {#if vue.change.frais_bourse_pct != null}<Change {vue} bourse />{:else}<p class="note">{t.change_ferme}</p>{/if}
    {/if}
  </Panneau>
{/if}

<style>
  .planetes {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-bottom: 12px;
  }
  .indice {
    display: grid;
    gap: 2px;
    min-width: 140px;
    padding: 8px 12px;
    text-align: left;
    color: inherit;
    background: rgba(255, 255, 255, 0.03);
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 6px;
    cursor: pointer;
  }
  .indice.choisi {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.08);
  }
  .indice span {
    font: 600 11px var(--titre);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    opacity: 0.75;
  }
  .indice b {
    font: 18px var(--mono);
  }
  .indice em {
    font: normal 12px var(--mono);
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 13px;
  }
  th {
    text-align: left;
    font: 600 11px var(--titre);
    letter-spacing: 0.06em;
    text-transform: uppercase;
    opacity: 0.7;
    padding: 6px 8px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.1);
  }
  td {
    padding: 6px 8px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.05);
  }
  .nb {
    font-family: var(--mono);
    white-space: nowrap;
  }
  .nb small {
    display: block;
    font-size: 11px;
  }
  .hausse {
    color: #5be49b;
  }
  .baisse {
    color: #ff6b6b;
  }
  /* L'écart avec les autres planètes : bleu, c'est là qu'on achète ; orange, là qu'on vend. */
  .bas {
    color: #6cc7ff;
  }
  .cher {
    color: #ffb45e;
  }
  .marche td {
    padding: 3px 4px;
  }
  .cours {
    display: flex;
    flex-wrap: wrap;
    gap: 2px 10px;
    align-items: baseline;
    width: 100%;
    padding: 5px 8px;
    text-align: left;
    color: inherit;
    font: 13px var(--mono);
    background: none;
    border: 1px solid transparent;
    border-radius: 4px;
    cursor: pointer;
  }
  .cours:hover {
    background: rgba(67, 209, 255, 0.08);
  }
  .cours.tenue {
    border-color: rgba(67, 209, 255, 0.45);
  }
  .cours em {
    font-style: normal;
    font-size: 12px;
    white-space: nowrap;
  }
  @media (max-width: 700px) {
    .marche td {
      padding: 3px 0;
    }
    .cours {
      padding: 5px 4px;
    }
  }
  .cours small {
    margin-left: auto;
    opacity: 0.8;
  }
  /* D1856 : les petites compagnies, une colonne par planète. */
  .petites {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 230px), 1fr));
    gap: 10px 16px;
  }
  .petites > div {
    display: grid;
    gap: 4px;
    align-content: start;
  }
  .petites small {
    font-size: 11px;
    opacity: 0.7;
  }
  .petite {
    display: flex;
    gap: 8px;
    align-items: center;
    padding: 6px 8px;
    text-align: left;
    color: inherit;
    font-size: 13px;
    background: rgba(255, 255, 255, 0.03);
    border: 1px solid transparent;
    border-radius: 4px;
    cursor: pointer;
  }
  .petite:hover {
    background: rgba(67, 209, 255, 0.08);
  }
  .petite.tenue {
    border-color: rgba(67, 209, 255, 0.45);
  }
  .petite > span {
    display: grid;
    gap: 1px;
    min-width: 0;
  }
  .petite .prix {
    margin-left: auto;
    text-align: right;
    font-family: var(--mono);
  }
  .petite em {
    font-style: normal;
    font-size: 12px;
  }
  .fragile,
  .convoitee {
    padding: 1px 6px;
    font: normal 600 11px var(--titre);
    letter-spacing: 0.04em;
    color: #ff6b6b;
    border: 1px solid currentColor;
    border-radius: 3px;
    white-space: nowrap;
  }
  .convoitee {
    color: #5be49b;
  }
  .nouvelles {
    display: grid;
    margin: 0 0 14px;
    padding: 0;
    list-style: none;
  }
  .nouvelles button {
    display: grid;
    grid-template-columns: 28px 1fr auto;
    gap: 10px;
    align-items: baseline;
    width: 100%;
    padding: 6px 8px;
    text-align: left;
    color: inherit;
    font-size: 13px;
    background: none;
    border: none;
    border-bottom: 1px solid rgba(255, 255, 255, 0.05);
    cursor: pointer;
  }
  .nouvelles button:hover {
    background: rgba(67, 209, 255, 0.05);
  }
  .nouvelles b {
    font-size: 11px;
  }
  .nouvelles small {
    opacity: 0.7;
    white-space: nowrap;
  }
  .jauge {
    height: 4px;
    margin-bottom: 12px;
    background: rgba(255, 255, 255, 0.08);
    border-radius: 2px;
    overflow: hidden;
  }
  .jauge i {
    display: block;
    height: 100%;
    background: #43d1ff;
  }
  .ordre {
    display: flex;
    gap: 6px;
    align-items: center;
  }
  .ordre input {
    width: 64px;
    font: 13px var(--mono);
    color: inherit;
    background: rgba(0, 0, 0, 0.3);
    border: 1px solid rgba(255, 255, 255, 0.15);
    border-radius: 4px;
    padding: 4px 6px;
  }
  .offre {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
    align-items: center;
    font-size: 13px;
  }
  .offre input {
    width: 90px;
    margin-left: 4px;
    font: 13px var(--mono);
    color: inherit;
    background: rgba(0, 0, 0, 0.3);
    border: 1px solid rgba(255, 255, 255, 0.15);
    border-radius: 4px;
    padding: 4px 6px;
  }
  h4 {
    margin: 14px 0 6px;
    font: 600 11px var(--titre);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    opacity: 0.75;
  }
  .liste {
    display: grid;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .liste li {
    display: flex;
    gap: 12px;
    align-items: center;
    font: 13px var(--mono);
  }
  .note {
    margin-top: 10px;
    font-size: 12px;
    opacity: 0.75;
  }
  .onglets {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin-bottom: 14px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.1);
  }
  .onglets button {
    padding: 8px 14px;
    color: inherit;
    background: none;
    border: none;
    border-bottom: 2px solid transparent;
    font: 600 12px var(--titre);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    opacity: 0.7;
    cursor: pointer;
  }
  .onglets button.choisi {
    opacity: 1;
    border-bottom-color: #43d1ff;
  }
  .periodes {
    display: flex;
    gap: 6px;
    margin: 4px 0 8px;
  }
  .periodes button.choisi {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.12);
  }
  .tete {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    justify-content: space-between;
    gap: 10px;
    margin-bottom: 6px;
  }
  .tete h4 {
    margin: 0;
  }
  .tete b {
    font: 20px var(--mono);
  }
  .compagnies {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-bottom: 12px;
  }
  .compagnies button.choisi {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.12);
  }
  tr.cliquable {
    cursor: pointer;
  }
  tr.cliquable:hover td {
    background: rgba(67, 209, 255, 0.05);
  }
  .deux {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 400px), 1fr));
    gap: 24px;
  }
  .ordre.grand {
    margin-top: 12px;
    flex-wrap: wrap;
  }
  .ordre.grand span {
    min-width: 90px;
    font-size: 13px;
    opacity: 0.8;
  }
  .ordre.grand small {
    opacity: 0.7;
  }
  .chiffres {
    display: flex;
    flex-wrap: wrap;
    gap: 18px;
    margin: 10px 0 0;
    font-size: 13px;
  }
  .chiffres span {
    display: grid;
    gap: 2px;
  }
  .chiffres small {
    opacity: 0.7;
    font-size: 11px;
  }
  .chiffres b {
    font: 15px var(--mono);
  }
  :global(.fd.etroit) table {
    display: block;
    overflow-x: auto;
  }
  :global(.fd.etroit) :is(.onglets button, .btn, .petite) {
    min-height: 44px;
  }
  :global(.fd.etroit) :is(.ordre, .offre) input {
    height: 44px;
    font-size: 16px;
  }
  :global(.fd.etroit) :is(th, h4, .indice span, .nb small, .chiffres small, .petites small) {
    font-size: 12px;
  }
</style>
