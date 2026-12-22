<script lang="ts">
  // D1366 : le compte à rebours avant la première horde du jeu libre. L'IA dit franchement si la base tiendra, et propose
  // trois préparatifs, chacun à un clic ; ceux qui sont prêts quand la horde arrive valent une prime si elle est repoussée.
  // D1500 : le quatrième préparatif, gratuit : les ordres de tir, donnés ici même. Les chances viennent du moteur.
  // En tête de la base ; ailleurs, l'en-tête du jeu porte déjà le décompte de l'attaque (D1432).
  import { agir, jeu, nomObjet } from '../../lib/base.svelte';
  import { munitionsManquantes } from '../../lib/batiments';
  import { tropDeCourant } from '../../lib/courant';
  import { nombre, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { TUTO } from '../../lib/visio.svelte';
  import { cleDefense, lireAnnonce, type Ordres } from '../../lib/plan.svelte';
  import type { Annonce } from '../../types/Annonce';
  import PlanDefense from './PlanDefense.svelte';
  import Vise from './Vise.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.premiere_horde;
  const regles = $derived(jeu.catalogue!.carnet.premiere_horde);
  const vague = $derived(vue.etat.tutoriel >= TUTO.LIBRE && vue.etat.vague?.premiere ? vue.etat.vague : null);
  const reste = $derived(vague ? Math.max(0, Math.floor(vague.arrivee - vue.maintenant)) : 0);
  const decompte = $derived(`${Math.floor(reste / 60)}:${String(reste % 60).padStart(2, '0')}`);

  const louee = $derived(jeu.catalogue!.metropole.locations.tourelle[0]);
  const contrat = $derived(jeu.catalogue!.securite.contrat[0]);
  const tourelles = $derived(
    vue.etat.tourelles.length +
      vue.etat.locations.reduce((n, l) => n + (l.loue.genre === 'tourelle' && l.fin > vue.maintenant ? l.nombre : 0), 0),
  );
  const tourelle = $derived(tourelles >= regles.tourelles);
  const gardes = $derived((vue.etat.securite?.fin ?? 0) > vue.maintenant);
  const bouclier = $derived(vue.etat.bouclier && vue.etat.dome.length > 0);
  /** D1543 : sans munitions, rien d'autre ne sert : c'est la première ligne, et l'avis du moment. */
  const manquent = $derived(munitionsManquantes(vue));
  const enReserve = $derived(manquent.some((m) => (vue.etat.entrepot[m] ?? 0) >= 1));
  const pvDome = $derived(vue.etat.dome.reduce((s, g) => s + (jeu.catalogue!.production.perimetre.generateur.find((x) => x.id === g)?.pv ?? 0), 0));
  const regleDome = $derived({
    pct: nombre(pvDome > 0 ? (vue.etat.bouclier_pv / pvDome) * 100 : 0),
    fois: nombre(jeu.catalogue!.production.perimetre.recharge_eteint),
  });
  const prets = $derived([tourelle, gardes, bouclier].filter(Boolean).length);

  // D1500 : ce que la défense vaut, avec les ordres du moment.
  let annonce = $state.raw<Annonce | null>(null);
  const cle = $derived(vague ? cleDefense(vue) : '');
  $effect(() => {
    if (cle === '') {
      annonce = null;
      return;
    }
    let fini = false;
    void lireAnnonce(vue).then((a) => {
      if (!fini) annonce = a;
    });
    return () => (fini = true);
  });
  const pct = $derived(annonce?.chances.repoussee_pct ?? null);
  const ordres = $derived((annonce?.ordres ?? vue.etat.plan_defense) as Ordres);
  const donnes = $derived(ordres.some((o) => o !== 'volonte'));
  let ouverts = $state(false);

  /** Allumer le bouclier ferait dépasser ce que la Centrale fournit. */
  const mwDome = $derived(
    vue.etat.dome.reduce((s, g) => s + (jeu.catalogue!.production.perimetre.generateur.find((x) => x.id === g)?.mw ?? 0), 0),
  );
  const tropMw = $derived(tropDeCourant(vue, mwDome));

  const lignes = $derived([
    {
      id: 'tourelle',
      pret: tourelle,
      prix: louee.prix_jour_tx,
      ferme: '',
      agir: () => agir({ type: 'louer_tourelles', objet: louee.objet, nombre: 1, duree: 0 }, remplir(t.tourelle.fait, { objet: nomObjet(louee.objet) })),
    },
    {
      id: 'gardes',
      pret: gardes,
      prix: contrat.prix_tx,
      ferme: '',
      agir: () => agir({ type: 'contrat_securite', contrat: contrat.id }, t.gardes.fait),
    },
    {
      id: 'bouclier',
      pret: bouclier,
      prix: 0,
      ferme: vue.etat.dome.length === 0 ? t.sans_generateur : tropMw ? t.sans_courant : '',
      agir: () => agir({ type: 'bouclier', actif: true }, t.bouclier.fait),
    },
  ] as const);
</script>

{#if vague}
  <section class="horde" class:proche={reste < 300} class:pret={(pct ?? 0) >= 40} class:sur={(pct ?? 0) >= 80} aria-label={t.titre}>
    <div class="tete">
      <span class="titre">{t.titre}</span>
      <span class="decompte" role="timer">{decompte}</span>
    </div>
    <p class="avis">
      {#if pct !== null}<b>{remplir(textes.jeu.plan.chances, { pct: nombre(pct) })}</b>{/if}
      {manquent.length > 0 ? t.avis_munitions : pct === null || pct < 40 ? (bouclier ? t.avis_bouclier : t.avis_passe) : pct < 80 ? t.avis_moitie : prets === 3 ? t.avis_complet : t.avis_tient}
    </p>
    {#if annonce?.vise}<Vise nom={textes.jeu.batiments[annonce.vise].nom} pct={annonce.chances.breche_pct} />{/if}
    <ul>
      {#if manquent.length > 0}
        <li>
          <span class="quoi"><b>{t.munitions.nom}</b><small>{enReserve ? t.munitions.effet : t.munitions.nulle_part}</small></span>
          {#if enReserve}
            <button class="btn sm plein" disabled={jeu.occupe} onclick={() => void agir({ type: 'charger_munitions' }, textes.jeu.combat.vague.charge)}>{t.munitions.charger}</button>
          {/if}
        </li>
      {/if}
      {#each lignes as l (l.id)}
        <li class:fait={l.pret}>
          {#if l.pret}<span class="coche" aria-hidden="true"><Icone trace={SIGNES.coche} taille={12} /></span>{/if}
          <span class="quoi"><b>{t[l.id].nom}</b><small>{l.pret ? remplir(t[l.id].pret, regleDome) : l.ferme || remplir(t[l.id].effet, regleDome)}</small></span>
          {#if !l.pret}
            <button class="btn sm" disabled={jeu.occupe || l.ferme !== '' || vue.etat.tx < l.prix} onclick={() => void l.agir()}>
              {l.prix > 0 ? remplir(t.payer, { tx: nombre(l.prix) }) : t.allumer}
            </button>
          {/if}
        </li>
      {/each}
      <li class:fait={donnes}>
        {#if donnes}<span class="coche" aria-hidden="true"><Icone trace={SIGNES.coche} taille={12} /></span>{/if}
        <span class="quoi"><b>{t.ordres.nom}</b><small>{donnes ? t.ordres.pret : t.ordres.effet}</small></span>
        <button class="btn sm" aria-expanded={ouverts} onclick={() => (ouverts = !ouverts)}>{ouverts ? t.ordres.fermer : donnes ? t.ordres.changer : t.ordres.choisir}</button>
      </li>
    </ul>
    {#if ouverts}
      <PlanDefense {ordres} manoeuvres={annonce?.manoeuvres ?? null} occupe={jeu.occupe} changer={(o) => void agir({ type: 'plan_defense', ordres: o, garder: false })} />
    {/if}
    <p class="prime">{prets > 0 ? remplir(t.prime, { tx: nombre(prets * regles.prime_tx) }) : remplir(t.prime_chaque, { tx: nombre(regles.prime_tx) })}</p>
  </section>
{/if}

<style>
  .horde {
    --teinte: #ff6f7d;
    container-type: inline-size;
    margin-bottom: 14px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 12px 14px;
    background: linear-gradient(180deg, rgba(74, 14, 22, 0.72), rgba(4, 10, 22, 0.88) 60%);
    border: 1px solid rgba(255, 111, 125, 0.45);
    backdrop-filter: blur(12px);
  }
  .horde.pret {
    --teinte: #ffb547;
    background: linear-gradient(180deg, rgba(66, 42, 8, 0.7), rgba(4, 10, 22, 0.88) 60%);
    border-color: rgba(255, 181, 71, 0.4);
  }
  .horde.sur {
    --teinte: #5fe0a0;
    background: linear-gradient(180deg, rgba(10, 58, 40, 0.7), rgba(4, 10, 22, 0.88) 60%);
    border-color: rgba(95, 224, 160, 0.4);
  }
  .avis b {
    margin-right: 4px;
    font: 600 16px var(--titre);
    color: var(--teinte);
  }
  .tete {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 10px;
  }
  .titre {
    font: 700 12px var(--titre);
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: var(--teinte);
  }
  .decompte {
    font: 700 22px var(--mono);
    line-height: 1;
    color: #fff;
  }
  .proche .decompte {
    color: var(--teinte);
    animation: battre 1s ease-in-out infinite;
  }
  @keyframes battre {
    50% {
      opacity: 0.55;
    }
  }
  .avis {
    font-size: 13px;
    line-height: 1.4;
    color: #e8f3ff;
  }
  ul {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  li {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 8px;
    background: rgba(0, 0, 0, 0.3);
  }
  .coche {
    display: grid;
    place-items: center;
    flex: none;
    width: 16px;
    height: 16px;
    border: 1px solid #5fe0a0;
    color: #5fe0a0;
  }
  .quoi {
    flex: 1;
    min-width: 0;
    font-size: 13px;
    line-height: 1.3;
    color: #e8f3ff;
  }
  .quoi b,
  .quoi small {
    display: block;
  }
  .quoi small {
    font-size: 12px;
    color: #9fb6d1;
  }
  .fait small {
    color: #5fe0a0;
  }
  li .btn {
    flex: none;
    white-space: nowrap;
  }
  .prime {
    font-size: 12px;
    color: #ffd27a;
  }
  /* Sur PC : les préparatifs côte à côte. */
  @container (min-width: 620px) {
    ul {
      display: grid;
      grid-template-columns: repeat(2, 1fr);
      gap: 8px;
    }
    li {
      padding: 8px 10px;
    }
  }
  @container (min-width: 960px) {
    ul {
      grid-template-columns: repeat(4, 1fr);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .proche .decompte {
      animation: none;
    }
  }
</style>
