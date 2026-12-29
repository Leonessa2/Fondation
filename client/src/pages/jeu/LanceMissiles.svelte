<script lang="ts">
  // D1844, D1845 (Preda, 24/12) : le Lance-missiles. Un Raider y tire ses missiles longue distance : sur une autre planète (la
  // cible se choisit sur sa carte), ou sur une couvée de la sienne. Un Support y tire ses courtes distances sur ce qui vient
  // vers sa planète et passe à portée. Chaque salve prend un emplacement de flotte ; partie, rien ne la commande plus.
  import { agir, jeu } from '../../lib/base.svelte';
  import { distanceCarte, type Point } from '../../lib/carte';
  import { niveauCouvee, santeRuche, toutesRuches } from '../../lib/combat.svelte';
  import { cheminSurface, cheminVue, SUJET_BASE } from '../../lib/ecrans';
  import { aller } from '../../lib/etat.svelte';
  import { nombre, rebours, remplir } from '../../lib/format';
  import { cibleEnMots, hordeVue, nombreUnites } from '../../lib/hordes';
  import { ui } from '../../lib/interface.svelte';
  import Lien from '../../lib/Lien.svelte';
  import { menaces } from '../../lib/menaces.svelte';
  import { aChargerSilo, chargerSilo, total } from '../../lib/missiles';
  import { mesVols, prets, rencontreHorde, rencontrePillard, tirer, volsVus } from '../../lib/tirs';
  import { nomCible } from '../../lib/villes';
  import textes from '../../textes/fr.json';
  import type { CibleTir } from '../../types/CibleTir';
  import type { VueBase } from '../../types/VueBase';
  import ChoixMissile from './ChoixMissile.svelte';
  import FinAbri from './FinAbri.svelte';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.tirs;
  const c = jeu.catalogue!;
  const planetes = textes.jeu.planetes as Record<string, string>;
  const support = $derived(vue.etat.ligue === 'support');
  let voulue = $state<number | null>(null);
  const pret = $derived(prets(vue, voulue));
  const recharge = $derived(aChargerSilo(c, vue));
  const bloque = $derived(jeu.occupe || !pret?.tir || !pret.libre);
  const vols = $derived(mesVols(vue));
  const autres = $derived((c.metropole.peuplement.systemes.find((s) => s.includes(jeu.planete)) ?? []).filter((p) => p !== jeu.planete));

  type Ligne = { cle: string; nom: string; detail: string; quand: number | null; cible: CibleTir; lieu: string | null };
  const couvees = $derived(
    support
      ? []
      : toutesRuches(vue)
          .filter((r) => (vue.etat.couvees?.[r.ruche]?.nee_le ?? 0) <= vue.maintenant)
          .map((r) => ({ ...r, loin: distanceCarte(vue.base as Point, r.point as Point) }))
          .sort((a, b) => a.loin - b.loin)
          .slice(0, 5)
          .map((r): Ligne => ({ cle: `couvee${r.ruche}`, nom: remplir(t.couvee_a, { km: nombre(r.loin * c.flottes.regles.km_par_u) }), detail: remplir(t.couvee_etat, { n: niveauCouvee(r.ruche), pct: nombre(santeRuche(r.ruche, vue) * 100) }), quand: null, cible: { type: 'couvee', ruche: r.ruche }, lieu: `essaim${r.ruche}` })),
  );
  // Ce que mes courtes distances peuvent rejoindre, refait toutes les cinq secondes.
  const instant = $derived(Math.floor(vue.maintenant / 5) * 5);
  const approche = $derived.by((): Ligne[] => {
    if (!support) return [];
    const lignes: Ligne[] = volsVus(menaces.missiles)
      .filter((v) => !v.courte && v.rencontre !== null && v.rencontre > instant)
      .map((v) => ({ cle: `tir${v.id}`, nom: `${remplir(t.de, { nom: v.tireur })} · ${v.nombre}`, detail: v.cible || t.hyperespace, quand: v.rencontre, cible: { type: 'missiles', tir: v.id }, lieu: v.point ? `missiles${v.id}` : null }));
    for (const m of menaces.liste) {
      const quand = m.demi_tour != null && !m.charge ? null : rencontrePillard(vue, m, instant);
      if (quand !== null) lignes.push({ cle: `raid${m.id}`, nom: m.pillard, detail: m.mienne ? t.ta_base : nomCible(m.structure ?? m.cible, jeu.planete), quand, cible: { type: 'flotte', raid: m.id }, lieu: `pillard${m.id}` });
    }
    for (const h of vue.etat.hordes ?? []) {
      const quand = h.arrivee > instant && h.depart <= instant && hordeVue(vue, h, instant) ? rencontreHorde(vue, h, instant) : null;
      if (quand !== null) lignes.push({ cle: `horde${h.id}`, nom: `${textes.jeu.hordes.nom_sol} · ${nombre(nombreUnites(h))}`, detail: cibleEnMots(h), quand, cible: { type: 'horde', horde: h.id }, lieu: `horde-${h.id}` });
    }
    return lignes.sort((x, y) => x.quand! - y.quand!);
  });
  function voir(lieu: string) {
    ui.ouvrirLieu = lieu;
    aller(cheminVue('planete', SUJET_BASE));
  }
</script>

{#if pret}
  <section class="lance">
    {#if total(pret.charges) > 0}
      <ChoixMissile charges={pret.charges} choisie={pret.tir?.generation ?? 0} effet={support ? null : undefined} onchoix={(g) => (voulue = g)} />
    {:else}
      <p class="note">{t.vide}</p>
    {/if}
    {#if recharge.length > 0}
      <button class="btn charger" class:plein={total(pret.charges) === 0} disabled={jeu.occupe} onclick={() => void agir(chargerSilo(recharge), t.charges)}>{total(recharge) === 1 ? t.charger_un : remplir(t.charger, { n: total(recharge) })}</button>
    {/if}
    {#if pret.tir && !pret.libre}<p class="note wa">{t.plein}</p>{/if}
    {#if !support && pret.tir}<FinAbri {vue} />{/if}

    {#each vols as v (v.id)}
      <div class="vol">
        <div><b>{v.cible}</b><span>{v.nombre === 1 ? t.salve_un : remplir(t.salve, { n: v.nombre })}{v.planete === jeu.planete ? '' : ` · ${planetes[v.planete] ?? v.planete}`}</span></div>
        <em>{rebours(Math.max(0, v.arrivee - vue.maintenant))}</em>
      </div>
    {/each}

    {#snippet liste(lignes: Ligne[])}
      <ul>
        {#each lignes as l (l.cle)}
          <li>
            <div><b>{l.nom}</b><span>{l.detail}</span></div>
            {#if l.lieu}<button class="btn sm ghost" onclick={() => voir(l.lieu!)}>{t.voir}</button>{/if}
            <button class="btn sm rouge" disabled={bloque} onclick={() => void tirer(l.cible, pret.tir!.generation)}>{t.tirer}{#if l.quand !== null}<small>{remplir(textes.jeu.interception.ordre_intercepter_temps, { temps: rebours(Math.max(0, l.quand - vue.maintenant)) })}</small>{/if}</button>
          </li>
        {/each}
      </ul>
    {/snippet}
    {#if support}
      <h3>{t.approche}</h3>
      {#if approche.length > 0}{@render liste(approche)}{:else}<p class="note">{t.rien}</p>{/if}
    {:else}
      <h3>{t.autres_planetes}</h3>
      <div class="viser">
        {#each autres as p (p)}<Lien vers={cheminSurface(p)} classe="btn">{planetes[p] ?? p}</Lien>{/each}
      </div>
      {#if couvees.length > 0}
        <h3>{t.couvees}</h3>
        {@render liste(couvees)}
      {/if}
    {/if}
  </section>
{/if}

<style>
  .lance {
    display: grid;
    gap: 10px;
    margin-top: 14px;
    padding: 14px;
    border: 1px solid rgba(255, 255, 255, 0.12);
    background: rgba(255, 255, 255, 0.03);
  }
  h3 {
    margin: 6px 0 0;
    font: 600 12px var(--titre);
    letter-spacing: 0.1em;
    text-transform: uppercase;
  }
  ul {
    display: grid;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .charger {
    justify-self: start;
  }
  .viser {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  li,
  .vol {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 12px;
  }
  .vol {
    padding: 8px 10px;
    border-left: 2px solid #43d1ff;
    background: rgba(67, 209, 255, 0.07);
  }
  .vol em {
    font: 600 15px var(--mono, monospace);
    color: #43d1ff;
  }
  li > div,
  .vol > div {
    display: grid;
    margin-right: auto;
  }
  li .btn {
    display: inline-flex;
    align-items: center;
    gap: 8px;
  }
  li small {
    font: 400 12px var(--mono, monospace);
    letter-spacing: 0;
  }
  :global(.fd.etroit) li .btn {
    min-height: 44px;
  }
  li span,
  .vol span {
    color: #9fb6cf;
    font-size: 12px;
  }
  .note {
    margin: 0;
    color: #9fb6cf;
    font-size: 12px;
  }
  .wa {
    color: #ffc46b;
  }
</style>
