<script lang="ts">
  // Les vagues de l'Essaim contre la base (D607), sous les tourelles du Périmètre : la vague que le
  // Superviseur a repérée (d'où elle part, ce qu'elle amène, quand elle arrive), puis la dernière, à revoir.
  import { hordeEnMots, niveauCouvee, ouvrirReplay, superviseurDe, vagueReperee } from '../../lib/combat.svelte';
  import { cheminRapport, cheminVue, SUJET_BASE } from '../../lib/ecrans';
  import Lien from '../../lib/Lien.svelte';
  import { aller } from '../../lib/etat.svelte';
  import { ui } from '../../lib/interface.svelte';
  import { jeu, nomObjet } from '../../lib/base.svelte';
  import { duree, nombre, poids, remplir } from '../../lib/format';
  import { lireTourelle } from '../../lib/tourelles';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Panneau from './circuit/Panneau.svelte';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.combat.vague;
  const vague = $derived(vagueReperee(vue));
  /** La carte, ouverte sur la ruche d'où part la vague : « Attaquer la ruche » y est à un clic (D606). */
  function voirRuche(ruche: number): void {
    ui.ouvrirLieu = `essaim${ruche}`;
    aller(cheminVue('planete', SUJET_BASE));
  }
  /** B-PER (D1432) : la base est-elle prête ? Ses tourelles, et leurs munitions à l'Entrepôt pour un combat (D862). */
  const manques = $derived.by((): string[] => {
    const tourelles = vue.etat.tourelles;
    if (tourelles.length === 0) return [t.sans_tourelle];
    const besoins: Record<string, number> = {};
    for (const o of tourelles) {
      const f = lireTourelle(jeu.catalogue!, o)?.famille.id;
      if (f) besoins[`munitions_${f}`] = (besoins[`munitions_${f}`] ?? 0) + jeu.catalogue!.flottes.tourelles.munitions_kg;
    }
    return Object.entries(besoins)
      .filter(([m, kg]) => (vue.etat.entrepot[m] ?? 0) < kg - 1e-6)
      .map(([m, kg]) => remplir(t.sans_munitions, { nom: nomObjet(m), a: poids(vue.etat.entrepot[m] ?? 0), kg: poids(kg) }));
  });
  const derniere = $derived([...(vue.etat.combats ?? [])].reverse().find((c) => c.defense) ?? null);
</script>

<Panneau titre={t.titre} badge={vague ? duree(vague.arrivee - vue.maintenant) : ''} ton={vague ? 'orange' : 'neutre'}>
  <p class="pret" class:non={manques.length > 0} role="status"><b>{manques.length > 0 ? t.pas_pret : t.pret}</b> {manques.join(' ')}</p>
  {#if vague}
    <p class="alerte">
      {remplir(t.reperee, {
        superviseur: superviseurDe(vague.ruche),
        horde: hordeEnMots(vague.ruche, vague.unites),
        temps: duree(vague.arrivee - vue.maintenant),
      })}
    </p>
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
      <Lien vers={cheminRapport(derniere.instant)} classe="btn sm ghost">{textes.jeu.combat.rapport}</Lien>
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
