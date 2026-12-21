<script lang="ts">
  // Les vagues de l'Essaim contre la base (D607), sous les tourelles du Périmètre : la vague que le
  // Superviseur a repérée (d'où elle part, ce qu'elle amène, quand elle arrive), puis la dernière, à revoir.
  import { hordeEnMots, niveauCouvee, ouvrirReplay, superviseurDe, vagueReperee } from '../../lib/combat.svelte';
  import { cleVague, estimerVague } from '../../lib/estimation';
  import { nouveau } from '../../lib/rapports.svelte';
  import { cheminCompagnie, cheminRapport, cheminVue, SUJET_BASE } from '../../lib/ecrans';
  import Lien from '../../lib/Lien.svelte';
  import { aller } from '../../lib/etat.svelte';
  import { ui } from '../../lib/interface.svelte';
  import { agir, jeu, nomObjet } from '../../lib/base.svelte';
  import { duree, nombre, poids, remplir } from '../../lib/format';
  import { lireTourelle } from '../../lib/tourelles';
  import { TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { EstimationVague } from '../../types/EstimationVague';
  import type { VueBase } from '../../types/VueBase';
  import Panneau from './circuit/Panneau.svelte';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.combat.vague;
  const vague = $derived(vagueReperee(vue));
  const libre = $derived(vue.etat.tutoriel >= TUTO.LIBRE);
  /** La carte, ouverte sur la ruche d'où part la vague : « Attaquer la ruche » y est à un clic (D606). */
  function voirRuche(ruche: number): void {
    ui.ouvrirLieu = `essaim${ruche}`;
    aller(cheminVue('planete', SUJET_BASE));
  }
  /** B-PER (D1432) : la base est-elle prête ? Ses tourelles, et leurs munitions au Périmètre pour un combat (D862, D1435). */
  const perimetre = $derived(vue.batiments.find((x) => x.id === 'perimetre')?.stockage?.contenu ?? {});
  const familles = $derived([...new Set(vue.etat.tourelles.flatMap((o) => lireTourelle(jeu.catalogue!, o)?.famille.id ?? []))].map((f) => `munitions_${f}`));
  /** Ce que l'Entrepôt peut charger au Périmètre. */
  const aCharger = $derived(familles.filter((m) => (vue.etat.entrepot[m] ?? 0) >= 1));
  function charger(): void {
    void agir({ type: 'charger_munitions' }, t.charge);
  }
  const manques = $derived.by((): string[] => {
    const tourelles = vue.etat.tourelles;
    if (tourelles.length === 0) return [t.sans_tourelle];
    const besoins: Record<string, number> = {};
    for (const o of tourelles) {
      const f = lireTourelle(jeu.catalogue!, o)?.famille.id;
      if (f) besoins[`munitions_${f}`] = (besoins[`munitions_${f}`] ?? 0) + jeu.catalogue!.flottes.tourelles.munitions_kg;
    }
    return Object.entries(besoins)
      .filter(([m, kg]) => (perimetre[m] ?? 0) < kg - 1e-6)
      .map(([m, kg]) => remplir(t.sans_munitions, { nom: nomObjet(m), a: poids(perimetre[m] ?? 0), kg: poids(kg) }));
  });
  // D1437 (Z17) : ce que la défense vaut contre la vague annoncée, jouée à blanc par le moteur : des chances, pas l'issue.
  let chances = $state.raw<EstimationVague | null>(null);
  const cle = $derived(vague ? cleVague(vue) : '');
  $effect(() => {
    if (cle === '') {
      chances = null;
      return;
    }
    let fini = false;
    void estimerVague(vue).then((e) => {
      if (!fini) chances = e;
    });
    return () => (fini = true);
  });
  /** Sous cette part de vagues repoussées, l'aide est proposée (le seuil « favorable » du moteur). */
  const faible = $derived(chances !== null && chances.repoussee_pct < 70);
  const derniere = $derived([...(vue.etat.combats ?? [])].reverse().find((c) => c.defense) ?? null);
</script>

<Panneau titre={t.titre} badge={vague ? duree(vague.arrivee - vue.maintenant) : ''} ton={vague ? 'orange' : 'neutre'}>
  <p class="pret" class:non={manques.length > 0 || faible} role="status"><b>{manques.length > 0 || faible ? t.pas_pret : t.pret}</b> {manques.join(' ')}</p>
  {#if libre && familles.length > 0}
    <p class="note">{remplir(t.reserve, { liste: familles.map((m) => `${nomObjet(m)} ${poids(perimetre[m] ?? 0)}`).join(' · ') })}</p>
    <div class="boutons">
      <button class="btn sm" class:plein={manques.length > 0 && aCharger.length > 0} disabled={jeu.occupe || aCharger.length === 0} onclick={charger}>{t.charger}</button>
      {#if aCharger.length === 0}<Lien vers={cheminCompagnie('defense_steel')} classe="btn sm ghost">{t.acheter}</Lien>{/if}
    </div>
  {/if}
  {#if vague}
    <p class="alerte">
      {remplir(t.reperee, {
        superviseur: superviseurDe(vague.ruche),
        horde: hordeEnMots(vague.ruche, vague.unites),
        temps: duree(vague.arrivee - vue.maintenant),
      })}
    </p>
    {#if chances}
      <p class="chances" class:faible role="status">
        <b>{remplir(t.chances, { pct: nombre(chances.repoussee_pct) })}</b>
        {chances.degats_pct >= 0.5 ? remplir(t.chances_degats, { pct: nombre(chances.degats_pct) }) : t.chances_intacte}
      </p>
      {#if faible}
        <p class="aide">{t.renforcer} <Lien vers={cheminCompagnie('open_security')} classe="btn sm">{textes.jeu.compagnies.open_security.nom}</Lien></p>
      {/if}
    {/if}
    <p>{remplir(t.depart, { n: niveauCouvee(vague.ruche) })}</p>
    <p class="note">{remplir(t.tourelles, { n: vue.etat.tourelles.length })}</p>
    <div><button class="btn sm ghost" onclick={() => voirRuche(vague.ruche)}>{t.carte}</button></div>
  {:else}
    <p class="note">{t.calme}</p>
  {/if}
  {#if derniere?.defense}
    <p class="note">
      {remplir(t.derniere, {
        issue: derniere.defense.repoussee
          ? t.repoussee_court
          : remplir(t.passee_court, { pct: nombre(derniere.defense.degats_pct, 1) }),
      })}
    </p>
    <div class="boutons">
      <button class="btn sm ghost" onclick={() => ouvrirReplay(vue, derniere)}>{t.revoir}</button>
      <Lien vers={cheminRapport(derniere.instant)} classe="btn sm ghost">{textes.jeu.combat.rapport}{#if nouveau(derniere)} · {textes.jeu.rapport.nouveau}{/if}</Lien>
    </div>
  {/if}
</Panneau>

<style>
  .pret {
    color: #c9dbef;
  }
  .pret b {
    margin-right: 6px;
    font: 700 13px var(--titre);
    letter-spacing: 1px;
    text-transform: uppercase;
    color: #5fe0a0;
  }
  .pret.non b {
    color: #ffb547;
  }
  :global(.fd.etroit) :global(.btn) {
    min-height: 44px;
  }
  p {
    margin: 0 0 8px;
    font-size: 14px;
    color: #e8f3ff;
  }
  .alerte {
    color: #ffb547;
  }
  .chances b {
    color: #5fe0a0;
  }
  .chances.faible b {
    color: #ff8a95;
  }
  .aide {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
  }
  .note {
    font-size: 13px;
    color: #6f88ad;
  }
  .boutons {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
</style>
