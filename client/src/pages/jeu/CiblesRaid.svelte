<script lang="ts">
  // D1834 : sur la planète visitée, tout ce qu'une flotte en escale peut attaquer, en une liste : le temps de route, ce qu'on
  // sait de la cible, ce qu'elle rapporte. Un clic ouvre sa fiche sur la carte, avec ses ordres.
  import { jeu } from '../../lib/base.svelte';
  import { duree, nombre, rebours, remplir } from '../../lib/format';
  import { butinMine, journee } from '../../lib/gainsMetiers';
  import { monnaie } from '../../lib/monnaie.svelte';
  import { nomOperation, operation } from '../../lib/operation.svelte';
  import textes from '../../textes/fr.json';
  import type { CibleVue } from '../../types/CibleVue';
  import type { Colonie } from '../../types/Colonie';
  import type { FicheInfrastructure } from '../../types/FicheInfrastructure';
  import type { VueBase } from '../../types/VueBase';

  interface Lieu {
    id: string;
    nom: string;
    point: [number, number];
    colonie?: Colonie;
  }
  interface Ligne {
    lieu: Lieu;
    temps: number | null;
    dit: string;
    gain?: string;
  }

  let {
    vue,
    planete,
    lieux,
    cibles,
    infras,
    cleDe,
    secondes,
    onvoir,
    onfermer,
  }: {
    vue: VueBase;
    planete: string;
    lieux: Lieu[];
    /** Les structures de l'État, par clé (`bastion:3`). */
    cibles: Record<string, CibleVue>;
    infras: Record<string, FicheInfrastructure>;
    /** La clé d'une structure de l'État que montre la carte ; aucune pour le reste. */
    cleDe: (l: Lieu) => string | null;
    /** La route de la plus rapide des flottes en escale ; aucune flotte : rien. */
    secondes: (point: [number, number]) => number | null;
    onvoir: (id: string) => void;
    onfermer: () => void;
  } = $props();

  const t = textes.jeu.raid.liste;
  /** Les structures montrées, au plus : les plus proches. */
  const STRUCTURES = 8;
  const raider = $derived(vue.etat.ligue === 'raider');
  const fait = $derived(journee(vue.etat, vue.maintenant));
  /** « 8 t », « 1,4 t », « 550 kg ». */
  const gros = (kg: number) => {
    const t = Math.round(kg / 100) / 10;
    return kg >= 1000 ? `${nombre(t, Number.isInteger(t) ? 0 : 1)} t` : `${nombre(kg)} kg`;
  };
  const parTemps = (a: Ligne, b: Ligne) => (a.temps ?? 0) - (b.temps ?? 0) || a.lieu.nom.localeCompare(b.lieu.nom, 'fr', { numeric: true });

  /** Ce qu'on sait d'une colonie : ce qu'un éclaireur y a vu, sinon ce que la flotte en escale voit de sa défense. */
  function sait(c: Colonie): string {
    const vu = vue.etat.reconnaissances?.find((r) => r.nom === c.nom && vue.maintenant - r.instant < jeu.catalogue!.metiers.raider.eclaireur.garde_s);
    const d = c.defense;
    const bouclier = d ? (d.bouclier && d.bouclier[0] > 0 ? remplir(t.bouclier, { pv: nombre(d.bouclier[0]) }) : t.sans_bouclier) : '';
    const renforts = d && d.renforts > 0 ? remplir(t.renforts, { n: d.renforts }) : '';
    const etat = vu ? remplir(t.vue, { temps: duree(Math.max(60, vue.maintenant - vu.instant)), pct: nombre(vu.etat_pct) }) : '';
    return [etat, bouclier, renforts].filter(Boolean).join(' · ') || t.jamais;
  }
  const minerai = (c: Colonie) => vue.etat.reconnaissances?.find((r) => r.nom === c.nom && vue.maintenant - r.instant < jeu.catalogue!.metiers.raider.eclaireur.garde_s)?.minerai_kg ?? 0;

  const colonies = $derived(
    lieux
      .filter((l) => l.colonie && !l.colonie.abri)
      .map((l): Ligne => {
        const c = l.colonie!;
        const gains = [minerai(c) > 0 ? `≈ ${gros(minerai(c))}` : '', c.prime_tx >= 1 ? `+${nombre(c.prime_tx)} ${monnaie.sigle}` : ''];
        return { lieu: l, temps: secondes(l.point), dit: sait(c), gain: gains.filter(Boolean).join(' · ') };
      })
      .sort(parTemps),
  );
  const abritees = $derived(lieux.filter((l) => l.colonie?.abri).length);
  const mines = $derived(
    lieux
      .filter((l) => (infras[l.id]?.exotique_kg ?? 0) >= 1)
      .map((l): Ligne => {
        const f = infras[l.id];
        const kg = Math.min(butinMine(jeu.catalogue!, 5, fait.points), f.exotique_kg);
        return { lieu: l, temps: secondes(l.point), dit: remplir(t.mine, { pct: nombre(f.etat_pct), stock: gros(f.exotique_kg) }), gain: raider && secondes(l.point) !== null ? remplir(t.mine_gain, { kg: gros(kg) }) : '' };
      })
      .sort(parTemps),
  );
  const uneStructure = (l: Lieu, c: CibleVue): Ligne => ({
    lieu: l,
    temps: secondes(l.point),
    dit: [remplir(t.etat, { pct: nombre(c.etat_pct) }), c.armee ? t.armee : ''].filter(Boolean).join(' · '),
  });
  /** D1829 : l'opération que mène sa planète contre celle-ci, tant qu'elle n'est pas gagnée. */
  const mienne = $derived(operation.page && operation.page.attaque.visee === planete && !operation.page.attaque.reussie ? operation.page.attaque : null);
  const structures = $derived(
    lieux
      .flatMap((l): (Ligne & { cle: string })[] => {
        const cle = cleDe(l);
        const c = cle ? cibles[cle] : undefined;
        return cle && c && c.etat_pct > 0 ? [{ ...uneStructure(l, c), cle }] : [];
      })
      .filter((s) => !mines.some((m) => m.lieu.id === s.lieu.id))
      .sort(parTemps),
  );
  const sansRoute = $derived(structures.every((s) => s.temps === null));
  const visee = $derived(mienne ? structures.filter((s) => s.cle === mienne.cible).map((s) => ({ ...s, gain: remplir(t.operation, { n: nombre(Math.max(0, mienne.objectif - mienne.degats), 1) }) })) : []);
  const groupes = $derived(
    [
      { titre: mienne ? nomOperation(operation.page!.semaine, mienne.attaquante) : '', lignes: visee, or: true },
      { titre: t.colonies, lignes: colonies },
      { titre: t.mines, lignes: mines },
      // D1844 : sans flotte sur place, il n'y a que les missiles : pas de route, donc toutes.
      { titre: sansRoute ? t.toutes_structures : t.structures, lignes: structures.filter((s) => s.cle !== mienne?.cible).slice(0, sansRoute ? undefined : STRUCTURES) },
    ].filter((g) => g.lignes.length > 0),
  );
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && onfermer()} />

<aside class="cibles" aria-label={t.titre}>
  <header>
    <strong>{t.titre}</strong>
    <button aria-label={textes.jeu.planete.fermer} onclick={onfermer}>×</button>
  </header>
  {#each groupes as g (g.titre)}
    <section class:or={g.or}>
      <h4>{g.titre}</h4>
      {#each g.lignes as l (l.lieu.id)}
        <button class="cible" onclick={() => onvoir(l.lieu.id)}>
          <span><b>{l.lieu.nom}</b><span class="temps">{l.temps === null ? '' : l.temps < 1 ? t.sur_place : rebours(l.temps)}</span></span>
          <span><small>{l.dit}</small>{#if l.gain}<span class="gain">{l.gain}</span>{/if}</span>
        </button>
      {/each}
    </section>
  {/each}
  {#if abritees > 0}<p>{remplir(abritees > 1 ? t.abritees : t.abritee, { n: abritees })}</p>{/if}
</aside>

<style>
  .cibles {
    position: absolute;
    left: 60px;
    top: 74px;
    bottom: 92px;
    z-index: 4;
    width: 312px;
    height: fit-content;
    max-height: calc(100% - 166px);
    overflow-y: auto;
    overscroll-behavior: contain;
    padding: 10px 12px 12px;
    background: rgba(4, 10, 22, 0.9);
    backdrop-filter: blur(14px);
    border: 1px solid rgba(120, 190, 255, 0.2);
    font-size: 13px;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  strong {
    font: 700 16px var(--titre);
    letter-spacing: 1px;
  }
  header button {
    width: 28px;
    height: 28px;
    border: 1px solid rgba(120, 190, 255, 0.25);
    background: none;
    color: #c9dbef;
    font-size: 16px;
    cursor: pointer;
  }
  h4 {
    margin: 12px 0 2px;
    font: 700 12px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
    color: #43d1ff;
  }
  .or h4 {
    color: #ffc414;
  }
  .cible {
    display: grid;
    gap: 1px;
    width: 100%;
    padding: 7px 6px;
    border: 0;
    border-bottom: 1px solid rgba(120, 190, 255, 0.1);
    background: none;
    color: #e8f3ff;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .cible:hover,
  .cible:focus-visible {
    background: rgba(67, 209, 255, 0.1);
  }
  .cible > span {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 10px;
  }
  .cible b {
    font-weight: 600;
  }
  .temps {
    font: 13px var(--mono);
    color: #c9dbef;
    white-space: nowrap;
  }
  small {
    font-size: 12px;
    color: #9fb6cf;
  }
  .gain {
    font: 12px var(--mono);
    color: #5fe0a0;
    white-space: nowrap;
  }
  p {
    margin: 10px 0 0;
    font-size: 12px;
    color: #9fb6cf;
  }
  :global(.etroit) .cibles {
    left: 12px;
    right: 12px;
    top: 56px;
    width: auto;
    max-height: calc(100% - 208px);
  }
  :global(.etroit) .cible {
    padding: 10px 4px;
  }
  :global(.etroit) header button {
    width: 44px;
    height: 44px;
  }
</style>
