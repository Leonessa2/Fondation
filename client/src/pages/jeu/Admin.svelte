<script lang="ts">
  // Le panneau admin des serveurs d'essai (D830 ; Preda, 08/12 : « un panneau admin pour déclencher les events
  // et autres, afin qu'on puisse les tester à notre guise »). Réservé aux comptes qui règlent le temps (D556),
  // jamais en production. Les événements tirés au sort d'après l'heure se voient en avançant l'horloge de la
  // base ; les sabotages, vers surgis, projet contre les vers et nouvelles de PNN s'écrivent directement.
  import { onMount } from 'svelte';
  import { api } from '../../lib/api';
  import { commanderAdmin, jeu, nomObjet } from '../../lib/base.svelte';
  import { duree, dureeJeuReel, nombre, remplir } from '../../lib/format';
  import { bastions } from '../../lib/front';
  import { nomStructure } from '../../lib/villes';
  import { progression, TUTO } from '../../lib/visio.svelte';
  import AdminBadges from './AdminBadges.svelte';
  import RegistreEtat from './RegistreEtat.svelte';
  import textes from '../../textes/fr.json';
  import type { DemandeAdmin } from '../../types/DemandeAdmin';
  import type { Ligue } from '../../types/Ligue';
  import type { PanneauAdmin } from '../../types/PanneauAdmin';
  import type { Prochain } from '../../types/Prochain';

  const t = textes.jeu.admin;
  const sortes: Record<string, string> = t.sortes;
  const dangers: Record<string, { nom: string }> = textes.jeu.planete.dangers;
  const heure = new Intl.DateTimeFormat('fr-FR', { weekday: 'short', day: '2-digit', month: '2-digit', hour: '2-digit', minute: '2-digit' });

  let panneau = $state<PanneauAdmin | null>(null);
  let ferme = $state(false);
  const ONGLETS = ['evenements', 'structures', 'donner', 'badges', 'signalements', 'mesures'] as const;
  let onglet = $state<(typeof ONGLETS)[number]>('evenements');
  /** La structure d'État choisie, par son rang dans le panneau. */
  let lieu = $state(0);
  let don = $state({ tx: 0, objet: '', quantite: 0 });
  // D1117 : la ligue choisie dans le panneau (vide : sans ligue).
  const nomsLigues = textes.jeu.ligues.liste as Record<Ligue, { nom: string }>;
  let ligue = $state<string>(jeu.vue?.etat.ligue ?? '');
  // D847 : le bastion à faire tomber.
  let bastion = $state(0);
  const prises = $derived(new Set(jeu.vue?.etat.structures_prises ?? []));

  async function charger() {
    try {
      panneau = await api.admin();
    } catch {
      ferme = true;
    }
  }
  onMount(() => void charger());

  async function commander(demande: DemandeAdmin, message: string) {
    if (await commanderAdmin(demande, message)) await charger();
  }

  /** D867 : la base de données à neuf ; on repart de l'accueil (le tutoriel, ou l'inscription sans compte). */
  async function remettre(comptes: boolean) {
    if (jeu.occupe || !confirm(comptes ? t.remise_confirmer_comptes : t.remise_confirmer)) return;
    if (comptes) {
      jeu.occupe = true;
      // Le compte n'existe plus : le serveur répond « non connecté », c'est attendu.
      await api.commanderAdmin({ type: 'remettre_a_zero', comptes }).catch(() => null);
    } else if (!(await commanderAdmin({ type: 'remettre_a_zero', comptes }, t.remise_faite))) {
      return;
    }
    location.assign('/');
  }

  const nom = (p: Prochain) => sortes[p.sorte] ?? dangers[p.sorte]?.nom ?? p.sorte;
  const kmParU = jeu.catalogue?.flottes.regles.km_par_u ?? 1;
  const date = (s: number) => heure.format(new Date(s * 1000));
  const objets = $derived((jeu.catalogue?.objets.objet ?? []).map((o) => o.id).sort((a, b) => nomObjet(a).localeCompare(nomObjet(b))));
  const pct = (i: number) => Math.round(panneau?.etats[i]?.pct ?? 100);
  const etatLieu = (rang: number) => (prises.has(panneau?.structures[rang] ?? '') ? -1 : pct(rang));
  const rangs = $derived((panneau?.structures ?? []).map((_, rang) => rang).sort((a, b) => etatLieu(a) - etatLieu(b) || a - b));
  /** D1346 : le nom d'une étape de la prise en main (son chapitre). */
  const nomEtape = (etape: number) =>
    etape === 0 ? t.tuto_arrivee : etape >= TUTO.FINI ? t.tuto_fini : etape >= TUTO.LIBRE ? t.tuto_libre : (progression(etape)?.titre ?? '');
  const departs = $derived(panneau?.tuto.find((e) => e.etape === 0)?.comptes ?? 0);
</script>

<section class="admin">
  <h2>{t.titre}</h2>
  {#if ferme}
    <p class="note">{t.ferme}</p>
  {:else if panneau === null}
    <p class="note" role="status">{t.charge}</p>
  {:else}
    {@const p = panneau}
    <p class="note">{t.intro}</p>
    <div class="heures">
      <span><span class="lab">{t.heure_jeu}</span> <b class="mono">{date(p.maintenant)}</b></span>
      <span><span class="lab">{t.heure_reelle}</span> <b class="mono">{date(p.reel)}</b></span>
    </div>

    <!-- D1432 (audit, O18) : les gestes d'abord, par onglets ; les mesures et le registre à part. -->
    <div class="onglets" role="group" aria-label={t.titre}>
      {#each ONGLETS as o (o)}
        <button class="btn" class:plein={onglet === o} aria-pressed={onglet === o} onclick={() => (onglet = o)}>{t.onglets[o]}{#if o === 'signalements' && p.signalements.length > 0}{' '}({p.signalements.length}){/if}</button>
      {/each}
    </div>

    {#if onglet === 'evenements'}
    <h3>{t.evenements}</h3>
    <div class="ligne">
      <span class="lab">{t.avancer}</span>
      {#each [3600, 6 * 3600, 86_400] as pas (pas)}
        <button class="btn sm" disabled={jeu.occupe} onclick={() => void commander({ type: 'sauter', jusqu_a: p.maintenant + pas }, t.saute)}>
          {remplir(t.plus, { temps: dureeJeuReel(pas) })}
        </button>
      {/each}
    </div>
    <table>
      <tbody>
        {#each p.prochains as e (e.sorte)}
          <tr>
            <td class="nom">{nom(e)}</td>
            <td class="mono">{e.en_cours ? t.en_cours : remplir(t.dans, { temps: dureeJeuReel(e.debut - p.maintenant) })}</td>
            <td class="mono">{e.distance_u !== undefined ? remplir(t.a_km, { km: nombre(e.distance_u * kmParU, 1) }) : ''}</td>
            <td>
              {#if !e.en_cours}
                <button class="btn sm" disabled={jeu.occupe} onclick={() => void commander({ type: 'sauter', jusqu_a: e.debut + 60 }, t.saute)}>
                  {t.y_aller}
                </button>
              {/if}
            </td>
          </tr>
        {/each}
      </tbody>
    </table>

    <h3>{t.vers}</h3>
    <div class="ligne">
      <button class="btn" disabled={jeu.occupe} onclick={() => void commander({ type: 'ver' }, t.ver_fait)}>{t.ver}</button>
      <span class="note">{p.projet_vers ? remplir(t.projet_actif, { temps: dureeJeuReel(Math.max(0, p.projet_vers - p.maintenant)) }) : t.projet_repos}</span>
      <button class="btn" disabled={jeu.occupe} onclick={() => void commander({ type: 'projet_vers', actif: !p.projet_vers }, t.projet_fait)}>
        {p.projet_vers ? t.projet_arreter : t.projet_lancer}
      </button>
    </div>

    <h3>{t.pnn}</h3>
    <div class="ligne">
      <button class="btn" disabled={jeu.occupe} onclick={() => void commander({ type: 'pnn', genre: 'raid' }, t.pnn_fait)}>{t.pnn_raid}</button>
      <button class="btn" disabled={jeu.occupe} onclick={() => void commander({ type: 'pnn', genre: 'sabotage' }, t.pnn_fait)}>{t.pnn_sabotage}</button>
    </div>
    {:else if onglet === 'structures'}
    <!-- D1432 (audit, O19) : le lieu se choisit, un seul jeu de boutons ; les abîmés en tête. -->
    <h3>{t.structures}</h3>
    <div class="ligne">
      <label>
        <span class="lab">{t.lieu}</span>
        <select class="large" bind:value={lieu}>
          {#each rangs as rang (rang)}<option value={rang}>{nomStructure(p.structures[rang])} · {prises.has(p.structures[rang]) ? t.prise : `${pct(rang)} %`}</option>{/each}
        </select>
      </label>
      <b class="mono" class:rouge={pct(lieu) <= 0}>{prises.has(p.structures[lieu]) ? t.prise : `${pct(lieu)} %`}</b>
      <button class="btn" disabled={jeu.occupe} onclick={() => void commander({ type: 'saboter', rang: lieu, degats: 12 }, t.sabotee)}>{t.abimer}</button>
      <button class="btn" disabled={jeu.occupe} onclick={() => void commander({ type: 'saboter', rang: lieu, degats: 100 }, t.sabotee)}>{t.hors_service}</button>
      <button class="btn" disabled={jeu.occupe} onclick={() => void commander({ type: 'reparer' }, t.repare)}>{t.reparer}</button>
    </div>

    <!-- D893 : les barrages de la planète (D1000), endommagés jusqu'à la fin de la saison. -->
    <h3>{t.barrages}</h3>
    <p class="note">{t.barrages_aide}</p>
    <div class="ligne">
      {#each Array.from({ length: p.barrages }, (_, i) => i + 1) as n (n)}
        <button
          class="btn"
          disabled={jeu.occupe || p.ruptures.some((r) => r.barrage === n)}
          onclick={() => void commander({ type: 'rompre_barrage', barrage: n }, t.barrage_fait)}>{remplir(t.rompre, { n })}</button
        >
      {/each}
      <button class="btn" disabled={jeu.occupe || p.ruptures.length === 0} onclick={() => void commander({ type: 'reparer_barrages' }, t.barrages_repares)}
        >{t.reparer_barrages}</button
      >
    </div>

    <!-- D847 : l'Essaim, la prise des structures d'État et la seule mauvaise fin. -->
    <h3>{t.essaim}</h3>
    <p class="note">{t.essaim_aide}</p>
    <div class="ligne">
      <label>
        <span class="lab">{t.bastion}</span>
        <select bind:value={bastion}>
          {#each bastions() as b, i (i)}<option value={i}>{b.nom}</option>{/each}
        </select>
      </label>
      <button class="btn" disabled={jeu.occupe} onclick={() => void commander({ type: 'tomber_bastion', rang: bastion }, t.bastion_tombe)}>{t.tomber}</button>
      <button class="btn" disabled={jeu.occupe} onclick={() => void commander({ type: 'hater_prises' }, t.prises_hatees)}>{t.hater}</button>
    </div>
    <div class="ligne">
      <button class="btn" disabled={jeu.occupe || !!jeu.vue?.etat.perdue} onclick={() => void commander({ type: 'perdre_planete' }, t.perdue_faite)}>{t.perdre}</button>
      <button class="btn" disabled={jeu.occupe} onclick={() => void commander({ type: 'rendre_planete' }, t.rendue)}>{t.rendre}</button>
    </div>
    {:else if onglet === 'donner'}
    <h3>{t.donner}</h3>
    <form
      class="ligne"
      onsubmit={(e) => {
        e.preventDefault();
        void commander({ type: 'donner', tx: Math.max(0, Math.floor(don.tx || 0)), objet: don.objet || undefined, quantite: Math.max(0, don.quantite || 0) }, t.donne);
      }}
    >
      <label><span class="lab">{t.tx}</span> <input type="number" min="0" step="1000" bind:value={don.tx} /></label>
      <label>
        <span class="lab">{t.objet}</span>
        <select bind:value={don.objet}>
          <option value="">{t.aucun}</option>
          {#each objets as o (o)}<option value={o}>{nomObjet(o)}</option>{/each}
        </select>
      </label>
      <label><span class="lab">{t.quantite}</span> <input type="number" min="0" step="1" bind:value={don.quantite} /></label>
      <button class="btn plein" type="submit" disabled={jeu.occupe}>{t.donner_bouton}</button>
    </form>

    <!-- D924 : tester les réglages sans attendre leurs délais. -->
    <h3>{t.delais}</h3>
    <div class="ligne">
      <span class="note">{t.delais_aide}</span>
      <button class="btn" disabled={jeu.occupe} onclick={() => void commander({ type: 'lever_delais' }, t.delais_leves)}>{t.lever_delais}</button>
    </div>

    <!-- D1651 : un chantier d'étage à essayer tout de suite, sans payer la recherche ni attendre celles d'avant. -->
    <h3>{t.etages}</h3>
    <div class="ligne">
      <span class="note">{t.etages_aide}</span>
      {#each jeu.catalogue!.excavation.etage.filter((e) => e.creuse) as e (e.m)}
        <button class="btn" disabled={jeu.occupe} onclick={() => void commander({ type: 'lancer_etage', m: e.m }, remplir(t.etage_lance, { m: e.m }))}>{remplir(t.lancer_etage, { m: e.m })}</button>
      {/each}
    </div>

    <!-- D1117 : changer de ligue tout de suite, sans délai ni niveau de Commandement. -->
    <h3>{t.ligue}</h3>
    <div class="ligne">
      <span class="note">{remplir(t.ligue_aide, { nom: jeu.vue?.etat.ligue ? nomsLigues[jeu.vue.etat.ligue].nom : t.sans_ligue })}</span>
      <select bind:value={ligue}>
        <option value="">{t.sans_ligue}</option>
        {#each Object.keys(nomsLigues) as l (l)}<option value={l}>{nomsLigues[l as Ligue].nom}</option>{/each}
      </select>
      <button
        class="btn"
        disabled={jeu.occupe}
        onclick={() =>
          void commander(
            ligue ? { type: 'changer_ligue', ligue: ligue as Ligue } : { type: 'changer_ligue' },
            remplir(t.ligue_changee, { nom: ligue ? nomsLigues[ligue as Ligue].nom : t.sans_ligue }),
          )}>{t.changer_ligue}</button
      >
    </div>

    <!-- D867 : repartir d'une base de données neuve. -->
    <h3>{t.remise}</h3>
    <p class="note">{t.remise_aide}</p>
    <div class="ligne">
      <button class="btn" disabled={jeu.occupe} onclick={() => void remettre(false)}>{t.remettre_monde}</button>
      <button class="btn warn" disabled={jeu.occupe} onclick={() => void remettre(true)}>{t.remettre_tout}</button>
    </div>
    {:else if onglet === 'badges'}
    <h3>{t.onglets.badges}</h3>
    <AdminBadges colons={p.colons} {commander} />
    {:else if onglet === 'signalements'}
    <!-- D1444 : les messages signalés, de toutes les planètes. -->
    <h3>{t.onglets.signalements}</h3>
    <p class="note">{t.signalements_aide}</p>
    <ul class="signalements">
      {#each p.signalements as s (s.message)}
        <li>
          <p><b>{s.vise}</b> <small>{textes.jeu.planetes[s.planete as keyof typeof textes.jeu.planetes] ?? s.planete} · {date(s.envoye_le)}</small></p>
          <q>{s.texte}</q>
          <p class="note">{remplir(t.signale_par, { noms: s.auteurs.join(', ') })}</p>
          <button class="btn sm" disabled={jeu.occupe} onclick={() => void commander({ type: 'classer_signalement', message: s.message }, t.signalement_classe)}>{t.classer}</button>
        </li>
      {:else}
        <li class="note">{t.signalements_vide}</li>
      {/each}
    </ul>
    {:else}
    <!-- D1346 : la mesure de la prise en main, sur tous les comptes du serveur. -->
    <h3>{t.tuto}</h3>
    <p class="note">{t.tuto_aide}</p>
    {#if p.tuto.length === 0}
      <p class="note">{t.tuto_vide}</p>
    {:else}
      <table class="tuto">
        <thead>
          <tr>
            <th>{t.tuto_etape}</th>
            <th>{t.tuto_comptes}</th>
            <th>{t.tuto_arretes}</th>
            <th>{t.tuto_sautes}</th>
            <th>{t.tuto_mediane}</th>
          </tr>
        </thead>
        <tbody>
          {#each p.tuto as e (e.etape)}
            <tr>
              <td class="nom"><b class="mono">{e.etape}</b> {nomEtape(e.etape)}</td>
              <td class="mono">{nombre(e.comptes)}{#if departs > 0}<small> · {Math.round((e.comptes / departs) * 100)} %</small>{/if}</td>
              <td class="mono" class:rouge={e.arretes > 0 && e.etape < TUTO.LIBRE}>{e.arretes || ''}</td>
              <td class="mono">{e.sautes || ''}</td>
              <td class="mono">{e.mediane_s !== undefined ? duree(e.mediane_s) : ''}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}

    <!-- D1165 (lot T8) : le registre de l'État de la planète. -->
    <div class="registre"><RegistreEtat planete={jeu.planete} /></div>
    {/if}
  {/if}
</section>

<style>
  .signalements {
    display: flex;
    flex-direction: column;
    gap: 10px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .signalements li {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 6px;
    padding: 12px;
    border: 1px solid rgba(120, 190, 255, 0.18);
  }
  .signalements p {
    margin: 0;
  }
  .signalements q {
    font-size: 15px;
    overflow-wrap: anywhere;
  }
  .registre {
    margin: 18px 0 14px;
  }
  .onglets {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .large {
    width: 260px;
  }
  .admin {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 18px 20px 40px;
    background: rgba(4, 10, 22, 0.86);
    border: 1px solid rgba(120, 190, 255, 0.16);
    color: #c9dbef;
  }
  h2 {
    font-size: 28px;
    letter-spacing: 4px;
  }
  h3 {
    margin-top: 14px;
    padding-top: 10px;
    border-top: 1px solid rgba(120, 190, 255, 0.16);
    font: 700 14px var(--titre);
    letter-spacing: 3px;
    color: #9fdcff;
    text-transform: uppercase;
  }
  .lab {
    font: 700 10px var(--titre);
    letter-spacing: 2px;
    color: #ffb547;
    text-transform: uppercase;
  }
  .note {
    color: #8fa6bf;
    font-size: 13px;
  }
  .heures,
  .ligne {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 14px;
  }
  table {
    border-collapse: collapse;
    width: 100%;
  }
  td {
    padding: 5px 10px 5px 0;
    border-bottom: 1px solid rgba(120, 190, 255, 0.08);
    font-size: 13px;
  }
  td.nom {
    color: #e6f1ff;
  }
  th {
    padding: 5px 10px 5px 0;
    text-align: left;
    font: 700 10px var(--titre);
    letter-spacing: 2px;
    color: #8fa6bf;
    text-transform: uppercase;
  }
  .tuto small {
    color: #8fa6bf;
  }
  .rouge {
    color: #ff6b5b;
  }
  input,
  select {
    background: rgba(8, 18, 34, 0.9);
    border: 1px solid rgba(120, 190, 255, 0.25);
    color: #e6f1ff;
    padding: 4px 6px;
    width: 120px;
  }
  select {
    width: 180px;
  }
  @media (max-width: 900px) {
    .admin {
      padding: 12px 12px 28px;
    }
    .onglets .btn {
      flex: 1 1 40%;
    }
    .admin .btn {
      height: auto;
      min-height: 44px;
      white-space: normal;
    }
    label,
    .ligne > select {
      flex: 1 1 100%;
    }
    label .lab {
      display: block;
      font-size: 12px;
    }
    input,
    select {
      width: 100%;
      min-height: 44px;
      font-size: 16px;
    }
    .tuto {
      display: block;
      overflow-x: auto;
    }
    th {
      font-size: 12px;
      letter-spacing: 0.5px;
    }
  }
</style>
