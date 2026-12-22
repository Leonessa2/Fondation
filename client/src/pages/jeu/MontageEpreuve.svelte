<script lang="ts">
  // D1525 : une épreuve de l'Ordre dans l'éditeur de la Façonneuse (client/public/faconneuse/, epreuve.js), en plein écran.
  // « Présenter » passe par le serveur, qui rejoue les 12 coulées ; le résultat s'affiche par-dessus, avec la suite en un clic.
  import { onDestroy } from 'svelte';
  import { agirPour, jeu } from '../../lib/base.svelte';
  import { compter, type Epreuve, epreuves, medailles, type Medailles, MESURES, prochaine } from '../../lib/epreuves';
  import { nombre, remplir } from '../../lib/format';
  import { ui } from '../../lib/interface.svelte';
  import { chargerMoteur } from '../../lib/moteur';
  import { monnaie } from '../../lib/monnaie.svelte';
  import textes from '../../textes/fr.json';
  import type { EtatEpreuve } from '../../types/EtatEpreuve';
  import type { MontageLigne } from '../../types/MontageLigne';
  import type { RecordsEpreuve } from '../../types/RecordsEpreuve';
  import type { VueBase } from '../../types/VueBase';
  import ImageObjet from './ImageObjet.svelte';
  import MedaillesEpreuve from './Medailles.svelte';

  // `essai` (D1549) : un colon d'une autre ligue ; son montage est jugé ici, rien n'est présenté.
  let { vue, epreuve, records, relire, ouvrir, fermer, essai = false }: { vue: VueBase; epreuve: Epreuve; records: Record<string, RecordsEpreuve>; relire: () => Promise<unknown>; ouvrir?: (piece: string) => void; fermer: () => void; essai?: boolean } = $props();

  const t = textes.jeu.epreuves;
  const mots: Record<string, string> = t.mots;
  const tactile = ui.etroit || matchMedia('(hover: none) and (pointer: coarse)').matches;

  type Resultat = { premiere: boolean; neuves: Medailles; gagnees: Medailles; tx: number; suivante: Epreuve | null; etat: EtatEpreuve; record: boolean };
  let resultat = $state.raw<Resultat | null>(null);

  // Le cadre lit ces données une fois, à son ouverture (la page remonte ce composant à chaque épreuve).
  // svelte-ignore state_referenced_locally
  const fiche = epreuve.fiche;
  const piece = jeu.catalogue!.faconneuse_lignes.piece.find((p) => p.id === fiche.piece)!;
  // svelte-ignore state_referenced_locally
  const lien = {
    ligne: 0,
    niveau: 1,
    stock: fiche.machines,
    moules: [piece.moule],
    sauve: epreuve.etat?.montage ?? null,
    fermer: () => fermer(),
    tactile,
    sauvegarder: async (montage: MontageLigne): Promise<{ ok: boolean; texte: string; etat?: EtatEpreuve }> => {
      const avant = medailles(fiche, vue.etat.epreuves?.[fiche.piece] ?? null);
      if (essai) {
        const j = (await chargerMoteur()).jugerEpreuve('worker', vue.maintenant, { genre: 'montage', montage });
        if (!j) return { ok: false, texte: t.editeur.non_valide };
        const juge: EtatEpreuve = { montage, cycles: j.valeurs[0], perte: j.valeurs[1], cases: j.valeurs[2] };
        const m = medailles(fiche, juge);
        resultat = { record: false, premiere: true, neuves: m, gagnees: m, etat: juge, tx: 0, suivante: null };
        return { ok: true, texte: '', etat: juge };
      }
      const premiere = !vue.etat.epreuves?.[fiche.piece];
      const payees = vue.etat.semaine_ligue?.payees ?? 0;
      const semaine = vue.etat.semaine_ligue?.semaine;
      const registre = records[fiche.piece];
      const r = await agirPour({ type: 'presenter_epreuve', piece: fiche.piece, montage });
      const etat = jeu.vue?.etat.epreuves?.[fiche.piece];
      if (!r.ok || !etat) return r;
      const gagnees = medailles(fiche, etat);
      const neuves = gagnees.map((g, i) => g && !avant[i]) as Medailles;
      const suivante = ouvrir ? prochaine(epreuves(jeu.vue!)) : null;
      // D1549 : la pièce de la semaine paie aussi ses étoiles.
      const s = jeu.vue?.etat.semaine_ligue;
      const etoiles = s ? s.payees - (s.semaine === semaine ? payees : 0) : 0;
      await relire();
      const neuf = records[fiche.piece];
      resultat = {
        // D1529 : une valeur que personne n'avait atteinte ; seul à avoir réussi l'épreuve, ce n'est pas un record.
        record: !!neuf && neuf.reussites > 1 && MESURES.some((m) => neuf[m].moi && neuf[m].colons.length === 0 && (!registre?.[m].moi || neuf[m].valeur < registre[m].valeur - 1e-9)),
        premiere,
        neuves,
        gagnees,
        etat,
        tx: (premiere ? fiche.tx : 0) + compter(neuves) * jeu.catalogue!.epreuves.medaille_tx + etoiles * jeu.catalogue!.epreuves_ligue.etoile_tx,
        suivante: suivante?.fiche.piece === fiche.piece ? null : suivante,
      };
      return { ...r, etat };
    },
    epreuve: {
      fiche,
      rang: epreuve.rang,
      etat: epreuve.etat,
      metal: piece.metaux[0],
      moule: piece.moule,
      mot: mots[fiche.piece] ?? '',
      t: { ...t.editeur, titre: remplir(t.titre_n, { n: epreuve.rang, total: jeu.catalogue!.epreuves.epreuve.length }) },
    },
  };
  type Porte = { __faconneuse?: typeof lien };
  (window as unknown as Porte).__faconneuse = lien;
  onDestroy(() => {
    if ((window as unknown as Porte).__faconneuse === lien) delete (window as unknown as Porte).__faconneuse;
  });

  /** Posé sous <body>, hors des cadres flous de la page (comme MontageFaconneuse). */
  function portail(n: HTMLElement) {
    document.body.appendChild(n);
    return { destroy: () => n.remove() };
  }
  function touche(e: KeyboardEvent) {
    if (e.key === 'Escape' && e.target === document.body) {
      if (resultat) resultat = null;
      else fermer();
    }
  }
  const foyer = (n: HTMLElement) => n.focus();
</script>

<svelte:window onkeydown={touche} />

<div class="montage" class:tactile use:portail role="dialog" aria-modal="true" aria-label={remplir(t.montage, { piece: epreuve.nom })}>
  {#if tactile}
    <header>
      <b>{remplir(t.titre_n, { n: epreuve.rang, total: jeu.catalogue!.epreuves.epreuve.length })} · {epreuve.nom}</b>
      <button onclick={fermer}>{t.fermer}</button>
    </header>
  {/if}
  <iframe src="/faconneuse/index.html" title={remplir(t.montage, { piece: epreuve.nom })}></iframe>

  {#if resultat}
    {@const r = resultat}
    <div class="voile fd" class:etroit={ui.etroit}>
      <section class="resultat" aria-live="polite">
        <ImageObjet objet={fiche.piece} taille={96} />
        <p class="sur">{epreuve.nom}</p>
        <h2>{r.premiere ? t.reussie : compter(r.neuves) > 0 ? t.mieux : t.retenu}</h2>
        {#if r.record}<p class="record">{t.records.battu}</p>{/if}
        <MedaillesEpreuve {fiche} gagnees={r.gagnees} neuves={r.neuves} valeurs={r.etat} records={records[fiche.piece]} />
        {#if r.tx > 0}<p class="gain">+ {nombre(r.tx)}<small>{monnaie.sigle}</small></p>{/if}
        {#if essai}<p class="sur">{textes.jeu.epreuves_ligue.essai_montage}</p>{/if}
        <div class="gestes">
          {#if r.suivante}
            {@const s = r.suivante}
            <button class="btn plein bloc" use:foyer onclick={() => ouvrir?.(s.fiche.piece)}>{remplir(t.suivante, { piece: s.nom })}</button>
          {/if}
          {#if compter(r.gagnees) < 3}
            <button class="btn bloc" onclick={() => (resultat = null)}>{t.ameliorer}</button>
          {/if}
          <button class="btn ghost bloc" onclick={fermer}>{t.revenir}</button>
        </div>
      </section>
    </div>
  {/if}
</div>

<style>
  .montage {
    position: fixed;
    inset: 0;
    z-index: 900;
    display: flex;
    flex-direction: column;
    background: #02060d;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: calc(5px + env(safe-area-inset-top, 0px)) 10px 5px 14px;
    border-bottom: 1px solid rgba(120, 190, 255, 0.25);
    color: #e8f3ff;
    font: 700 16px var(--titre, sans-serif);
  }
  header button {
    min-width: 86px;
    min-height: 44px;
    border: 1px solid #43d1ff;
    background: rgba(67, 209, 255, 0.12);
    color: #e8f3ff;
    font: 700 15px var(--titre, sans-serif);
    cursor: pointer;
  }
  iframe {
    flex: 1;
    min-height: 0;
    width: 100%;
    border: 0;
    display: block;
  }
  .voile {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    padding: 12px;
    overflow: auto;
    background: rgba(2, 6, 13, 0.78);
    animation: venir 0.25s both;
  }
  .resultat {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
    width: min(460px, 100%);
    padding: 26px 26px 22px;
    border: 1px solid rgba(255, 211, 107, 0.55);
    background: radial-gradient(circle at 50% 0, rgba(255, 211, 107, 0.16), transparent 60%), #071223;
    box-shadow: 0 30px 80px rgba(0, 0, 0, 0.7);
    color: #e8f3ff;
  }
  .sur {
    margin: 0;
    font-size: 15px;
    color: #b9cbe0;
  }
  .resultat h2 {
    margin: -8px 0 4px;
    font: 700 30px/1.1 var(--titre);
    text-align: center;
  }
  .record {
    margin: -8px 0 2px;
    font: 600 17px/1.2 var(--titre);
    color: #ffd36b;
  }
  .resultat :global(ul) {
    width: 100%;
  }
  .gain {
    margin: 2px 0 0;
    font: 700 30px/1 var(--titre);
    color: #ffd36b;
  }
  .gain small {
    margin-left: 5px;
    font-size: 17px;
  }
  .gestes {
    display: grid;
    gap: 8px;
    width: 100%;
    margin-top: 6px;
  }
  .gestes .btn {
    min-height: 46px;
    font-size: 14px;
    letter-spacing: 1.2px;
  }
  @keyframes venir {
    from {
      opacity: 0;
    }
  }
  @media (orientation: landscape) and (max-height: 480px) {
    .resultat {
      gap: 6px;
      width: min(600px, 100%);
      padding: 12px 18px;
    }
    .resultat > :global(.image) {
      display: none;
    }
    .gestes {
      grid-auto-flow: column;
      grid-auto-columns: minmax(0, 1fr);
    }
  }
</style>
