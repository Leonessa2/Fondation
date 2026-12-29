<script lang="ts">
  // La barre du haut (maquette TopBar / MobileHaut) : marque, ressources de la base, compte. Sur PC,
  // l'en-tête a l'identité d'un navigateur (D101 à D107, D547) : un bouton bascule entre les
  // ressources et la barre d'adresse, et les Favoris sont sous le nom du joueur. Pas pendant la
  // prise en main.
  import { api } from '../../lib/api';
  import { untrack } from 'svelte';
  import { jeu, primesDues, reglerVitesse } from '../../lib/base.svelte';
  import {
    CHEMIN_ADMIN,
    CHEMIN_DOSSIER,
    CHEMIN_WIKI,
    CHEMIN_METROPOLE,
    CHEMIN_TRANSACTIONS,
    CHEMIN_PLANETE,
    CHEMIN_RESUME,
    cheminBatiment,
    cheminCompagnie,
    cheminFlotte,
    cheminVille,
    lieuDe,
    TOUS_BATIMENTS,
    type Lieu,
    type Sujet,
  } from '../../lib/ecrans';
  import { aller, fermable, route, session } from '../../lib/etat.svelte';
  import { couleurEtat, excavationPleine } from '../../lib/batiments';
  import { nomFlotte } from '../../lib/flottes';
  import { nomBastion } from '../../lib/front';
  import { nombre, rebours, remplir } from '../../lib/format';
  // D1561 (Preda, 23/12) : l'en-tête dit la monnaie de la planète du joueur : TX sur Teide, AX sur Aliare…
  import { monnaie } from '../../lib/monnaie.svelte';
  import Icone from '../../lib/Icone.svelte';
  import { RESSOURCES, SIGNES } from '../../lib/icones';
  import { ui } from '../../lib/interface.svelte';
  import { totalNouveaux } from '../../lib/radio.svelte';
  import { vagueReperee } from '../../lib/combat.svelte';
  import { barres } from '../../lib/tasser.svelte';
  import { vibrer } from '../../lib/vibration';
  import { favoris, garderFavoris } from '../../lib/favoris.svelte';
  import Reglages from './Reglages.svelte';
  import SuppressionCompte from './SuppressionCompte.svelte';
  import Lien from '../../lib/Lien.svelte';
  import { avatarDe } from '../../lib/avatar';
  import { musique } from '../../lib/musique.svelte';
  import Smartphone from './Smartphone.svelte';
  import { nomVille } from '../../lib/villes';
  import { montre, oublierLecture, pret, TUTO, visio } from '../../lib/visio.svelte';
  import { numeroCouvee } from '../../lib/couvees';
  import textes from '../../textes/fr.json';
  import { nomInfra } from '../../lib/infrastructures';
  import type { Moi } from '../../types/Moi';
  import type { VueBase } from '../../types/VueBase';

  let { moi, vue, lieu, quitter }: { moi: Moi; vue: VueBase; lieu: Lieu; quitter: () => void } = $props();

  const t = textes.jeu.cadre;
  const planetes: Record<string, string> = textes.jeu.planetes;

  const batiments: Record<string, { nom: string }> = textes.jeu.batiments;
  let menu = $state(false);
  let reglages = $state(false);
  let sortirSur = $state(false);
  /** D1432 : l'attaque annoncée reste écrite tant que la vague est en route. */
  const vague = $derived(vue.etat.tutoriel >= TUTO.LIBRE ? vagueReperee(vue) : null);
  const excavationArretee = $derived(vue.etat.tutoriel >= TUTO.LIBRE && excavationPleine(vue));
  const nNouveaux = $derived(vue.etat.tutoriel >= TUTO.LIBRE ? totalNouveaux() : jeu.non_lus);

  const saisons: Record<string, string> = textes.jeu.planete.saisons;
  /** La date du jeu (D831 : 7 jours réels = 90 jours de jeu) ; « ×10 » à côté quand le temps de la base est
   *  accéléré (D556). */
  const horloge = $derived(
    // D1345 : pendant la prise en main, sans le jour de la saison (« J85 » faisait croire à une partie déjà commencée).
    remplir(vue.etat.tutoriel < TUTO.LIBRE ? t.date_arrivee : t.date_jeu, {
      saison: saisons[vue.date.saison] ?? vue.date.saison,
      jour: vue.date.jour,
    }) +
      (jeu.vitesse > 1 ? ` · ${remplir(t.vitesse_courte, { n: jeu.vitesse })}` : ''),
  );
  const planete = $derived(planetes[jeu.planete] ?? jeu.planete);
  const pastille = $derived(
    session.infos?.environnement === 'test'
      ? textes.commun.serveur_test
      : session.infos?.environnement === 'local'
        ? textes.commun.serveur_local
        : null,
  );

  type Ressource = {
    cle: keyof typeof RESSOURCES;
    valeur: string;
    alerte: boolean;
    bulle?: string;
    vers: string;
    /** D1551 : la part de la barre, et sa couleur (l'état et les dégâts de la colonie). */
    barre?: { pct: number; couleur: string };
  };

  // D1464 : sur la carte du téléphone, la rangée des ressources laisse la place au terrain.
  const surCarte = $derived(ui.etroit && vue.etat.tutoriel >= TUTO.LIBRE && ['planete', 'espace', 'galaxie', 'surface'].includes(lieu.vue));

  let tx = $state<{ gagne: number; montre: number | null }>({ gagne: 0, montre: null });
  let txAvant: { base: string; tx: number } | null = null;
  let finTx: ReturnType<typeof setTimeout> | undefined;
  let image = 0;
  $effect(() => {
    const ici = `${jeu.planete}/${jeu.nom}`;
    const a = vue.etat.tx;
    untrack(() => {
      const de = txAvant?.base === ici ? txAvant.tx : a;
      txAvant = { base: ici, tx: a };
      if (a === de) return;
      cancelAnimationFrame(image);
      clearTimeout(finTx);
      if (a < de) {
        tx = { gagne: 0, montre: null };
        return;
      }
      const depuis = tx.montre ?? de;
      tx = { gagne: tx.gagne + a - de, montre: depuis };
      vibrer(20);
      const debut = performance.now();
      const lent = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
      const monter = (t: number): void => {
        const k = lent ? 1 : Math.min(1, Math.max(0, (t - debut) / 900));
        tx.montre = Math.round(depuis + (a - depuis) * (1 - (1 - k) ** 3));
        if (k < 1) image = requestAnimationFrame(monter);
      };
      image = requestAnimationFrame(monter);
      finTx = setTimeout(() => (tx = { gagne: 0, montre: null }), 2600);
    });
  });
  $effect(() => () => {
    cancelAnimationFrame(image);
    clearTimeout(finTx);
  });

  const ressources = $derived.by((): Ressource[] => {
    const b = vue.bilan;
    // Pendant la prise en main, une ressource ne s'affiche qu'une fois utile (D529).
    const etape = vue.etat.tutoriel;
    // D1345 : l'État de la colonie attend la fin de la prise en main : les Dégâts, que l'IA explique, disent la même chose à l'envers.
    // D2005 : les androïdes du premier choix se lisent aussitôt : le CPU s'affiche avec eux.
    const depuis = { tx: TUTO.OUVRIR_METROPOLE, etat: TUTO.LIBRE, degats: TUTO.ACTIVER_QUAI, watt: TUTO.REBRANCHER_COMMANDEMENT, cpu: vue.etat.choix.piste === 'calcul' ? TUTO.OUVRIR_METROPOLE : TUTO.RETAPER };
    const toutes: Ressource[] = [
      { cle: 'tx', valeur: nombre(vue.etat.tx), alerte: false, vers: etape >= TUTO.LIBRE ? CHEMIN_TRANSACTIONS : CHEMIN_METROPOLE, bulle: primesDues() > 0 ? remplir(textes.jeu.transactions.dues, { tx: nombre(primesDues()) }) : undefined },
      // D1197 (Preda, 18/12) : l'état de la colonie à la place de l'Entrepôt (D750, D934).
      { cle: 'etat', valeur: `${nombre(b.etat_base_pct)}\u00a0%`, alerte: b.etat_base_pct < 50, vers: CHEMIN_RESUME, bulle: t.etat_bulle, barre: { pct: b.etat_base_pct, couleur: couleurEtat(b.etat_base_pct) } },
      // D1416 (Preda, 21/12) : les dégâts à côté de l'état. D1551 (Preda, 22/12 : « il manque dans le header la signalisation de la
      // barre de dégât ») : toujours là, même à 0 %, avec leur barre ; l'état a la sienne.
      {
        cle: 'degats',
        valeur: `${nombre(vue.etat.degats_pct)}\u00a0%`,
        alerte: vue.etat.degats_pct >= 0.5,
        // D1768 (Preda, 25/12) : les dégâts mènent au Chantier, là où l'on répare.
        vers: cheminBatiment(etape >= TUTO.LIBRE ? 'chantier' : 'commandement'),
        bulle: t.degats_bulle,
        barre: { pct: vue.etat.degats_pct, couleur: '#ff7b6b' },
      },
      {
        cle: 'watt',
        // Preda, 20/12 : l’énergie se lit en MW, pas en watts.
        valeur: `${nombre(b.demande_mw)} / ${nombre(b.centrale.net_mw + b.reseau_mw)} MW`,
        alerte: b.alimentation < 0.999,
        vers: cheminBatiment('centrale'),
      },
      {
        cle: 'cpu',
        valeur: `${b.cpu_utilise} / ${b.cpu_total}`,
        alerte: b.cpu_utilise > b.cpu_total,
        vers: cheminBatiment('commandement'),
      },
    ];
    return toutes.filter((r) => etape >= depuis[r.cle]);
  });
  const viserRadio = $derived(vue.etat.tutoriel === TUTO.OUVRIR_RADIO && pret());

  const titre = $derived(
    lieu.vue === 'metropole' ? nomVille(lieu.ville ?? '') : lieu.vue === 'rapport' ? textes.jeu.rapport.titre : lieu.vue === 'bastion' ? remplir(textes.jeu.front.titre, { nom: nomBastion(lieu.numero) }) : lieu.vue === 'superviseur' ? remplir(textes.jeu.raid.nom_superviseur, { n: lieu.numero + 1 }) : lieu.vue === 'couvee' ? remplir(textes.jeu.couvee.titre, { n: numeroCouvee(lieu.numero, vue) }) : lieu.vue === 'marchenoir' ? textes.jeu.marche_noir_essai.titre : lieu.vue === 'reseau' ? textes.jeu.reseau[lieu.sorte] : lieu.vue === 'infrastructures' ? textes.jeu.infra.titre : lieu.vue === 'gouvernement' ? textes.jeu.gouvernement.titre : lieu.vue === 'infrastructure' ? nomInfra(lieu.id) : lieu.vue === 'dossier' ? textes.jeu.dossier.titre : lieu.vue === 'capitale' ? textes.jeu.capitale.titre : lieu.vue === 'planete' ? t.vues.planete : lieu.vue === 'espace' ? t.vues.espace : lieu.vue === 'galaxie' ? t.vues.galaxie : lieu.vue === 'surface' ? planetes[lieu.planete] : lieu.vue === 'flotte' ? nomFlotte(vue, lieu.numero) : lieu.vue === 'composant' && vue.etat.tutoriel >= TUTO.LIBRE ? (lieu.batiment ? batiments[lieu.batiment].nom : t.base) : jeu.nom,
  );
  // Sur téléphone la bande défile : on amène sous les yeux ce que l'IA encadre.
  let bande = $state<HTMLElement | null>(null);
  $effect(() => {
    if (visio.file[0]?.montre === undefined) return;
    bande?.querySelector('.encadre')?.scrollIntoView({ inline: 'center', block: 'nearest' });
  });

  let sur = $state<'debut' | 'milieu' | null>(null);
  let remise = $state(false);
  /** Au premier clic, on demande confirmation ; au second, la base repart du début ou du milieu. */
  async function recommencer(depuis: 'debut' | 'milieu') {
    if (sur !== depuis) {
      sur = depuis;
      return;
    }
    remise = true;
    try {
      await api.recommencer(depuis === 'milieu');
      oublierLecture();
      // On repart d'une page neuve : base, visiophone et sélection sont relus.
      window.location.assign('/');
    } catch (erreur) {
      console.error('Remise à zéro impossible', erreur);
      remise = false;
      sur = null;
    }
  }
  $effect(() => {
    if (!menu) {
      sur = null;
      sortirSur = false;
      reglages = false;
    }
  });
  function echap(e: KeyboardEvent) {
    if (e.key !== 'Escape') return;
    menu = false;
    favOuvert = false;
    telOuvert = false;
  }
  // Changer de page referme le menu. D1532 : c'est l'adresse qui compte ; à la Métropole, `lieu` est refait à chaque
  // seconde, et le menu se refermait aussitôt ouvert.
  $effect(() => {
    void route.chemin;
    menu = false;
  });


  // --- Le navigateur (PC) ------------------------------------------------------------------------
  const tn = textes.jeu.navigateur;
  const tp = textes.jeu.smartphone;
  const WEB = 'M12 3a9 9 0 100 18 9 9 0 000-18zM3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18';
  // D743 : le smartphone remplace l'icône Extensions (D105) ; il porte les applis et la Playlist (D744).
  const SMARTPHONE = 'M8.7 2.5h6.6a2.2 2.2 0 012.2 2.2v14.6a2.2 2.2 0 01-2.2 2.2H8.7a2.2 2.2 0 01-2.2-2.2V4.7a2.2 2.2 0 012.2-2.2zM10.5 5.5h3M11 18.5h2';
  const compagnies: Record<string, { nom: string }> = textes.jeu.compagnies;
  const navigateur = $derived(vue.etat.tutoriel >= TUTO.LIBRE);
  let adresse = $state(false);
  let saisie = $state<string | null>(null);
  let favOuvert = $state(false);
  let telOuvert = $state(false);
  let annonce = $state('');
  let minuterie: ReturnType<typeof setTimeout> | undefined;
  function dire(texte: string) {
    clearTimeout(minuterie);
    annonce = texte;
    minuterie = setTimeout(() => (annonce = ''), 2600);
  }
  const tiret = (s: string) => s.replaceAll('_', '-');
  /** L'adresse « web » d'un lieu du jeu : schéma, hôte, chemin. */
  function url(l: Lieu): [string, string, string] {
    switch (l.vue) {
      case 'composant':
        return ['fondation://', jeu.planete, l.batiment ? `/avant-poste/${tiret(l.batiment)}` : '/avant-poste'];
      case 'metropole': {
        const ville = tiret(l.ville ?? jeu.vue?.etat.metropole ?? jeu.catalogue!.metropole.ville[0].id);
        return ['https://', `${ville}.${jeu.planete.slice(0, 3)}`, l.compagnie ? `/${tiret(l.compagnie)}` : '/'];
      }
      case 'planete':
        return ['fondation://', jeu.planete, `/carte${suite(l.sujet)}`];
      case 'espace':
        return ['fondation://', 'helia', `/espace${suite(l.sujet)}`];
      case 'galaxie':
        return ['fondation://', 'galaxie', `/${suite(l.sujet)}`];
      case 'surface':
        return ['fondation://', l.planete, '/carte'];
      case 'flotte':
        return ['fondation://', `flotte-${l.numero + 1}`, l.vehicule === null ? '/' : `/vehicule-${l.vehicule + 1}`];
      case 'capitale':
        return ['https://', `capitale.${jeu.planete}.gov`, l.service ? `/${tiret(l.service)}` : '/'];
      case 'dossier':
        return ['fondation://', 'dossier', `/${moi.pseudo.toLowerCase()}`];
      case 'wiki':
        return ['fondation://', 'admin', '/wiki'];
      case 'admin':
        return ['fondation://', 'admin', '/panneau'];
      case 'rapport':
        return ['fondation://', 'rapports', `/${l.instant}`];
      case 'bastion':
        return ['https://', `front.${jeu.planete}.gov`, `/${nomBastion(l.numero).toLowerCase()}`];
      case 'couvee':
        return ['https://', `front.${jeu.planete}.gov`, `/couvee-${l.numero + 1}`];
      case 'marchenoir':
        return ['fondation://', 'admin', '/marche-noir'];
      case 'superviseur':
        return ['https://', `reseau.${jeu.planete}.gov`, `/superviseur-${l.numero + 1}`];
      case 'reseau':
        return ['https://', `${l.sorte === 'superviseurs' ? 'reseau' : 'front'}.${jeu.planete}.gov`, `/${l.sorte}`];
      case 'infrastructures':
        return ['https://', `infra.${jeu.planete}.gov`, '/'];
      case 'infrastructure':
        return ['https://', `infra.${jeu.planete}.gov`, `/${l.id.replaceAll('_', '-')}`];
      case 'gouvernement':
        return ['https://', `gouvernement.${jeu.planete}.gov`, '/'];
    }
  }
  /** Le nom d'une page, pour les Favoris. */
  function nomDe(l: Lieu): string {
    switch (l.vue) {
      case 'composant':
        return l.batiment ? batiments[l.batiment].nom : textes.jeu.composant.type_base;
      case 'metropole':
        return l.compagnie ? (compagnies[l.compagnie]?.nom ?? l.compagnie) : nomVille(l.ville ?? jeu.vue?.etat.metropole ?? '');
      case 'planete':
        return t.vues.planete;
      case 'espace':
        return t.vues.espace;
      case 'galaxie':
        return t.vues.galaxie;
      case 'surface':
        return planetes[l.planete] ?? l.planete;
      case 'flotte':
        return l.vehicule === null ? nomFlotte(vue, l.numero) : `${nomFlotte(vue, l.numero)} · ${l.vehicule + 1}`;
      case 'capitale':
        return l.service ? (textes.jeu.capitale.services as Record<string, { nom: string }>)[l.service]?.nom ?? textes.jeu.capitale.titre : textes.jeu.capitale.titre;
      case 'dossier':
        return textes.jeu.dossier.titre;
      case 'wiki':
        return textes.jeu.wiki.titre;
      case 'admin':
        return textes.jeu.admin.titre;
      case 'rapport':
        return textes.jeu.rapport.titre;
      case 'bastion':
        return remplir(textes.jeu.front.titre, { nom: nomBastion(l.numero) });
      case 'superviseur':
        return remplir(textes.jeu.raid.nom_superviseur, { n: l.numero + 1 });
      case 'couvee':
        return remplir(textes.jeu.couvee.titre, { n: numeroCouvee(l.numero, vue) });
      case 'marchenoir':
        return textes.jeu.marche_noir_essai.titre;
      case 'reseau':
        return textes.jeu.reseau[l.sorte];
      case 'infrastructures':
        return textes.jeu.infra.titre;
      case 'infrastructure':
        return nomInfra(l.id);
      case 'gouvernement':
        return textes.jeu.gouvernement.titre;
    }
  }
  /** Le sujet dans l'adresse « web » : rien pour la base. */
  function suite(s: Sujet): string {
    return s.genre === 'flotte' ? `/flotte-${s.numero + 1}` : s.genre === 'metropole' ? `/${tiret(s.ville ?? 'metropole')}` : '';
  }
  const ici = $derived(url(lieu));
  const sombre = $derived(ici[0] === 'https://');
  const etoile = $derived(favoris.liste.some((f) => f.chemin === route.chemin));
  function basculerEtoile() {
    if (etoile) {
      garderFavoris(favoris.liste.filter((f) => f.chemin !== route.chemin));
      dire(tn.retire);
    } else {
      garderFavoris([...favoris.liste, { chemin: route.chemin, nom: nomDe(lieu) }]);
      dire(tn.ajoute);
    }
  }
  /** Une adresse ou un mot tapé : la page du jeu qui y répond (aucune : introuvable). */
  function trouver(texte: string): string | null {
    const q = texte
      .toLowerCase()
      .normalize('NFD')
      .replace(/[\u0300-\u036f]/g, '')
      .replace(/^[a-z]+:\/\//, '')
      .trim();
    if (!q) return null;
    const exact = lieuDe(q.startsWith('/') ? q : `/${q}`);
    if (exact) return q.startsWith('/') ? q : `/${q}`;
    const simple = (s: string) => s.toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, '');
    const flotte = /flotte[- ]?([1-9])(?:\/vehicule-([1-9]))?/.exec(q);
    if (flotte) return cheminFlotte(Number(flotte[1]) - 1, flotte[2] ? Number(flotte[2]) - 1 : null);
    const batiment = TOUS_BATIMENTS.find((id) => q.includes(tiret(id)) || q.includes(simple(batiments[id].nom)));
    if (batiment) return cheminBatiment(batiment);
    const compagnie = Object.keys(compagnies).find((id) => q.includes(tiret(id)) || q.includes(simple(compagnies[id].nom)));
    if (compagnie) return cheminCompagnie(compagnie);
    const ville = Object.keys(jeu.catalogue!.carte.villes).find((id) => q.includes(tiret(id)) || q.includes(simple(nomVille(id))));
    if (ville) return cheminVille(ville);
    if (/(carte|planete)/.test(q)) return CHEMIN_PLANETE;
    if (/(metropole|\.tei)/.test(q)) return CHEMIN_METROPOLE;
    if (/dossier/.test(q)) return CHEMIN_DOSSIER;
    if (/wiki/.test(q) && session.moi?.admin) return CHEMIN_WIKI;
    if (/(avant-poste|base|composant|teide)/.test(q)) return CHEMIN_RESUME;
    return null;
  }
  function valider(texte: string) {
    saisie = null;
    const chemin = trouver(texte);
    if (chemin === null) {
      dire(tn.introuvable);
      return;
    }
    aller(chemin);
  }
  /** Le champ s'ouvre avec l'adresse entière sélectionnée : taper la remplace. */
  function commencerSaisie(champ: HTMLInputElement) {
    setTimeout(() => {
      champ.focus();
      champ.select();
    });
  }
  // D2041 : au téléphone, Retour referme le menu du compte.
  $effect(() => (menu ? fermable(() => (menu = false)) : undefined));
  // Changer de page referme les menus du navigateur.
  $effect(() => {
    void route.chemin;
    favOuvert = false;
  });
</script>

<svelte:window onkeydown={echap} />

{#snippet compte()}
  <!-- L'avatar du colon (D550) : un portrait illustré qui mène à son dossier ; la flèche ouvre le menu. -->
  <div class="compte">
    {#if ui.etroit}
      <!-- D1432 : au doigt, tout l'avatar ouvre le menu ; « Mon dossier » en est la première ligne. -->
      <button class="avatar" aria-expanded={menu} aria-label={t.menu} onclick={() => (menu = !menu)}><img class="portrait" src={avatarDe(moi.pseudo)} alt="" /></button>
    {:else if vue.etat.tutoriel >= TUTO.LIBRE}
      <Lien vers={CHEMIN_DOSSIER} classe="vers-dossier">
        <span class="avatar" title={t.mon_dossier}><img class="portrait" src={avatarDe(moi.pseudo)} alt={t.mon_dossier} /></span>
      </Lien>
    {:else}
      <span class="avatar"><img class="portrait" src={avatarDe(moi.pseudo)} alt="" /></span>
    {/if}
    {#if !ui.etroit}
    <button class="ouvrir" aria-expanded={menu} aria-label={t.menu} title={t.menu} onclick={() => (menu = !menu)}>
      <Icone trace={menu ? SIGNES.haut : SIGNES.bas} taille={12} />
    </button>
    {/if}
  </div>
  {#if menu}
    <button class="dehors" aria-label={t.fermer_menu} tabindex="-1" onclick={() => (menu = false)}></button>
    <div class="menu">
      <p class="pseudo">{moi.pseudo}</p>
      <p class="lab">{jeu.nom} · {planete}</p>
      {#if pastille}<p class="pastille">{pastille}</p>{/if}
      {#if vue.etat.tutoriel >= TUTO.LIBRE}
        <!-- Le seul chemin vers le dossier (D86) ; il s'ouvre avec le jeu libre. -->
        <Lien vers={CHEMIN_DOSSIER} classe="btn plein bloc">{t.mon_dossier}</Lien>
      {/if}
      {#if vue.etat.tutoriel >= TUTO.LIBRE}
        <!-- D1152, D1432 : les réglages du joueur. -->
        <button class="btn bloc" aria-expanded={reglages} onclick={() => (reglages = !reglages)}>{t.reglages}</button>
        {#if reglages}<Reglages />{/if}
      {/if}
      {#if session.moi?.admin}
        <!-- Le wiki technique de l'administration (D549) : D1325, le compte de Preda seulement. -->
        <Lien vers={CHEMIN_WIKI} classe="btn bloc">{textes.jeu.wiki.ouvrir}</Lien>
      {/if}
      {#if session.moi?.moderation}<Lien vers="/moderation" classe="btn bloc">{textes.moderation.titre}</Lien>{/if}
      <!-- D1432 : se déconnecter demande un second toucher ; les outils d'essai viennent après. -->
      <button class="btn ghost bloc" onclick={() => (sortirSur ? quitter() : (sortirSur = true))}>{sortirSur ? t.quitter_sur : t.quitter}</button>
      {#if vue.etat.tutoriel < TUTO.LIBRE}
        <!-- D1714 : pendant la prise en main, les réglages ne sont pas encore là. -->
        <SuppressionCompte />
      {/if}
      {#if session.infos && session.infos.environnement !== 'prod'}
        <!-- Outil de développement (D528) : deux clics, pour ne pas tout effacer par erreur. -->
        <button class="btn warn bloc" disabled={remise} onclick={() => recommencer('debut')}>
          {sur === 'debut' ? t.recommencer_sur : t.recommencer}
        </button>
        <p class="note">{t.recommencer_note}</p>
        <button class="btn bloc" disabled={remise} onclick={() => recommencer('milieu')}>
          {sur === 'milieu' ? t.recommencer_sur : t.milieu}
        </button>
        <p class="note">{t.milieu_note}</p>
      {/if}
      {#if jeu.tempsReglable}
        <!-- D830 : le panneau admin des serveurs d'essai, pour déclencher les événements. -->
        <Lien vers={CHEMIN_ADMIN} classe="btn bloc">{textes.jeu.admin.ouvrir}</Lien>
        <!-- Outil d'essai (D556) : la vitesse du temps de cette base seulement. -->
        <div class="vitesses" role="radiogroup" aria-label={t.vitesse}>
          <span class="lab">{t.vitesse}</span>
          {#each [1, 5, 10] as n (n)}
            <button
              class="btn sm"
              role="radio"
              aria-checked={jeu.vitesse === n}
              disabled={jeu.occupe}
              onclick={() => jeu.vitesse !== n && void reglerVitesse(n)}
            >
              {remplir(t.vitesse_courte, { n })}
            </button>
          {/each}
        </div>
        <p class="note">{t.vitesse_note}</p>
      {/if}
      {#if session.infos}<p class="version">v {session.infos.version}</p>{/if}
    </div>
  {/if}
{/snippet}

<!-- D1464 : des TX gagnés se voient : le compteur monte, et ce qui vient d'entrer s'écrit à la place du nom. -->
{#snippet chiffre(r: Ressource)}
  {#if r.cle === 'tx' && tx.gagne > 0}
    <span class="lab gagne">+{nombre(tx.gagne)}</span>
    <span class="valeur gagne">{nombre(tx.montre ?? vue.etat.tx)}</span>
  {:else}
    <span class="lab" style:color={ui.etroit ? RESSOURCES[r.cle].couleur : null}>{r.cle === 'tx' ? monnaie.sigle.toUpperCase() : t.ressources[r.cle]}</span>
    <span class="valeur">{r.valeur}</span>
    {#if r.barre}<i class="fil" aria-hidden="true"><i style:width="{Math.min(100, Math.max(0, r.barre.pct))}%" style:background={r.barre.couleur}></i></i>{/if}
  {/if}
{/snippet}

{#snippet attaque()}
  {@const temps = rebours(Math.max(0, vague!.arrivee - vue.maintenant))}
  {@const dit = remplir(t.vague, { temps })}
  <!-- D1459 : une horde annoncée se prépare au Périmètre. -->
  <Lien vers={cheminBatiment('perimetre')} classe="attaque">{#if ui.etroit}<small>{t.vague_court}</small>{temps}{:else}{dit}{/if}</Lien>
{/snippet}

{#snippet pleine()}
  <!-- D2002 (Preda, 27/12) : l'Excavation pleine s'est arrêtée ; elle se vide depuis sa page. -->
  <Lien vers={cheminBatiment('foreuse')} classe="attaque pleine">{#if ui.etroit}<small>{textes.jeu.batiments.foreuse.nom}</small>{t.pleine_court}{:else}{t.excavation_pleine}{/if}</Lien>
{/snippet}

{#if ui.etroit}
  <header class="haut mobile">
    <div class="rang">
      {#if vue.etat.tutoriel >= TUTO.LIBRE || vue.etat.tutoriel === TUTO.FERMER_RADIO || viserRadio}
        <button class="radio" class:clignote={viserRadio} aria-label={textes.jeu.radio.ouvrir} onclick={() => (ui.radio = true)}>
          <Icone trace={SIGNES.radio} taille={22} />
          {#if nNouveaux > 0}<span class="badge">{nNouveaux > 9 ? '9+' : nNouveaux}</span>{/if}
        </button>
      {/if}
      <div class="titre">
        <h1>{titre}</h1>
        <p>{horloge}</p>
      </div>
      <!-- D1542 : l'attaque tient dans la première rangée ; avant, elle prenait une barre de plus et poussait la page. -->
      {#if vague}{@render attaque()}{:else if excavationArretee}{@render pleine()}{/if}
      {@render compte()}
    </div>
    <ul class="bande" class:rangee-haut={barres.rangees || surCarte} inert={barres.rangees || surCarte} bind:this={bande} aria-label={t.ressources_titre}>
      {#each ressources as r (r.cle)}
        <li class:ba={r.alerte} class:encadre={montre(r.cle)}>
          <Lien vers={r.vers} classe="vers-page">
            {@render chiffre(r)}
          </Lien>
        </li>
      {/each}
    </ul>
  </header>
{:else}
  <header class="haut pc">
    <div class="marque">
      <svg viewBox="0 0 40 40" width="38" height="38" aria-hidden="true">
        <path
          d="M20 2.5 35.5 11.2v17.6L20 37.5 4.5 28.8V11.2z"
          fill="none"
          stroke="rgba(120,190,255,.6)"
          stroke-width="1.2"
          stroke-dasharray="3 3"
        />
        <path d="M20 11l8 4.5v9L20 29l-8-4.5v-9z" fill="none" stroke="#43d1ff" stroke-width="2" />
      </svg>
      <div>
        <p class="nom">{textes.commun.nom}</p>
        <!-- D743 : sous le nom du jeu, la date seule (plus la planète) ; D749 : « J31 ». D1584 : plus d'heure, elle courait treize
             fois plus vite que les durées écrites. -->
        <p class="heure">{horloge}</p>
      </div>
    </div>
    <span class="hachures" aria-hidden="true"></span>
    {#if vague}{@render attaque()}{/if}
    {#if excavationArretee}{@render pleine()}{/if}

    <div class="centre">
    <ul class="ressources" class:cache={navigateur && adresse} aria-hidden={navigateur && adresse} aria-label={t.ressources_titre}>
      {#each ressources as r (r.cle)}
        <!-- Le cadre est sur la case : le bouton biseauté le couperait. -->
        <li class:encadre={montre(r.cle)} title={r.bulle}>
          <Lien vers={r.vers} classe={`jeton${r.alerte ? ' alerte' : ''}`}>
            <Icone trace={RESSOURCES[r.cle].trace} couleur={RESSOURCES[r.cle].couleur} taille={16} />
            <span class="deux">{@render chiffre(r)}</span>
          </Lien>
        </li>
      {/each}
    </ul>
    <!-- D1444 (Preda, 21/12 : « le système de favoris dans le header, je préférerais l'ancien ») : la barre d'adresse prend la
         place des ressources, l'étoile est dedans (défait ce point de D1432). -->
    {#if navigateur && adresse}
      <!-- La barre d'adresse : on y tape une adresse ou un mot (« sellr », « carte »…). -->
      <label class="url" class:web={sombre}>
        <svg width="10" height="10" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" aria-hidden="true">
          <rect x="5" y="11" width="14" height="10" rx="1" />
          <path d="M8 11V7a4 4 0 018 0v4" />
        </svg>
        <span class="hors-ecran">{tn.adresse}</span>
        {#if saisie !== null}
          <!-- svelte-ignore a11y_autofocus -->
          <input
            use:commencerSaisie
            bind:value={saisie}
            spellcheck="false"
            autofocus
            aria-label={tn.adresse}
            onkeydown={(e) => {
              if (e.key === 'Enter') valider(saisie ?? '');
              if (e.key === 'Escape') saisie = null;
            }}
            onblur={() => (saisie = null)}
          />
        {:else}
          <button class="lien" title={tn.taper} onclick={() => (saisie = ici.join(''))}>
            <span class="schema">{ici[0]}</span><span class="hote">{ici[1]}</span><span class="chemin">{ici[2]}</span>
          </button>
        {/if}
        <button
          class="etoile"
          class:pleine={etoile}
          aria-pressed={etoile}
          aria-label={etoile ? tn.retirer : tn.ajouter}
          title={etoile ? tn.retirer : tn.ajouter}
          onclick={basculerEtoile}
        >
          <svg width="12" height="12" viewBox="0 0 24 24" fill={etoile ? 'currentColor' : 'none'} stroke="currentColor" stroke-width="2" aria-hidden="true">
            <path d="M12 3l2.7 5.6 6.1.9-4.4 4.3 1 6.1L12 17l-5.4 2.9 1-6.1-4.4-4.3 6.1-.9z" />
          </svg>
        </button>
      </label>
    {/if}
    </div>
    {#if navigateur}
      <button
        class="bascule"
        aria-label={adresse ? tn.voir_ressources : tn.voir_adresse}
        title={adresse ? tn.voir_ressources : tn.voir_adresse}
        onclick={() => {
          adresse = !adresse;
          saisie = null;
        }}
      >
        <Icone trace={adresse ? RESSOURCES.etat.trace : WEB} taille={15} />
      </button>
    {/if}

    <span class="hachures droite" aria-hidden="true"></span>
    {#if navigateur}
      <div class="tiroir">
        <button
          class="icone-tel"
          class:ouvert={telOuvert}
          aria-label={tp.nom}
          aria-expanded={telOuvert}
          title={tp.nom}
          onclick={() => {
            telOuvert = !telOuvert;
            favOuvert = false;
          }}
        >
          <Icone trace={SMARTPHONE} taille={20} />
          <!-- La musique continue téléphone rangé : un point bleu le dit (D744). -->
          {#if musique.lecture}<span class="point" aria-hidden="true"></span>{/if}
        </button>
        {#if telOuvert}
          <Smartphone jour={vue.date.jour} fermer={() => (telOuvert = false)} />
        {/if}
      </div>
    {/if}
    <div class="joueur-bloc">
      <span class="joueur">{moi.pseudo}</span>
      {#if navigateur}
        <button class="fav" aria-expanded={favOuvert} onclick={() => { favOuvert = !favOuvert; telOuvert = false; }}>
          {tn.favoris} {favOuvert ? '▴' : '▾'}
        </button>
        {#if favOuvert}
          <button class="dehors" aria-label={t.fermer_menu} tabindex="-1" onclick={() => (favOuvert = false)}></button>
          <div class="volet favoris" role="menu" aria-label={tn.favoris}>
            {#each favoris.liste as f (f.chemin)}
              <div class="favori">
                <button class="aller" role="menuitem" onclick={() => { favOuvert = false; aller(f.chemin); }}>
                  <span class="pastille-fav"><Icone trace={WEB} taille={14} /></span>
                  <span class="txt"><b>{f.nom}</b><small>{(() => { const l = lieuDe(f.chemin); return l ? url(l).slice(1).join('') : f.chemin; })()}</small></span>
                </button>
                <button class="retirer" aria-label={remplir(tn.retirer_nom, { nom: f.nom })} title={tn.retirer} onclick={() => garderFavoris(favoris.liste.filter((x) => x.chemin !== f.chemin))}>✕</button>
              </div>
            {:else}
              <p class="note">{tn.aucun_favori}</p>
            {/each}
          </div>
        {/if}
      {/if}
    </div>
    {@render compte()}
    {#if annonce}<p class="annonce" role="status">{annonce}</p>{/if}
  </header>
{/if}

<style>
  .haut {
    position: relative;
    z-index: 40;
    flex: none;
    border-bottom: 1px solid rgba(120, 190, 255, 0.12);
  }
  /* Le flou est sur un calque à part : posé sur l'en-tête, il enfermerait dans ses 64 px le voile
     qui referme les menus quand on clique ailleurs dans la page (D568). */
  .haut::before {
    content: '';
    position: absolute;
    inset: 0;
    z-index: -1;
    background: linear-gradient(180deg, rgba(2, 6, 14, 0.94), rgba(4, 10, 22, 0.8));
    backdrop-filter: blur(12px);
  }

  /* --- PC ------------------------------------------------------------------------------------ */
  .pc {
    display: flex;
    align-items: center;
    gap: 14px;
    height: 64px;
    padding: 0 18px;
  }
  .marque {
    display: flex;
    align-items: center;
    gap: 12px;
    flex: none;
  }
  .nom {
    font: 700 22px/1 var(--titre);
    letter-spacing: 6px;
    color: #e8f3ff;
  }
  .heure {
    margin-top: 3px;
    font: 11px var(--mono);
    letter-spacing: 2px;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  .hachures {
    flex: 1 1 40px;
    min-width: 0;
    /* V5 (14) : un simple trait au lieu des hachures. */
    height: 0;
    border-top: 1px solid rgba(120, 190, 255, 0.22);
    mask-image: linear-gradient(90deg, #000, transparent);
  }
  .hachures.droite {
    mask-image: linear-gradient(270deg, #000, transparent);
  }
  .ressources {
    display: flex;
    gap: 6px;
    min-width: 0;
  }
  .ressources :global(.jeton) {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 40px;
    padding: 0 12px 0 10px;
    background: rgba(120, 190, 255, 0.06);
    border: 1px solid rgba(120, 190, 255, 0.14);
    clip-path: polygon(8px 0, 100% 0, calc(100% - 8px) 100%, 0 100%);
    color: #e8f3ff;
    white-space: nowrap;
    transition: background 0.15s;
  }
  .ressources :global(.jeton:hover) {
    background: rgba(67, 209, 255, 0.14);
  }
  .deux {
    position: relative;
    min-width: 52px;
    display: flex;
    flex-direction: column;
    line-height: 1.1;
  }
  .deux .lab {
    font: 600 11px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  .valeur {
    font: 14px var(--mono);
  }
  /* D1551 : la barre se pose sous le chiffre, sans décaler le nom par rapport aux autres cases. */
  .fil {
    position: absolute;
    right: 0;
    bottom: -6px;
    left: 0;
    height: 4px;
    background: rgba(143, 176, 211, 0.26);
  }
  .fil > i {
    display: block;
    height: 100%;
    transition: width 0.6s ease;
  }
  .ressources :global(.jeton.alerte .valeur) {
    color: #ff9a9a;
  }
  .pastille {
    flex: none;
    padding: 2px 8px;
    border: 1px solid rgba(255, 181, 71, 0.5);
    color: #ffcf7a;
    font: 600 11px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
    white-space: nowrap;
  }
  .joueur {
    flex: none;
    max-width: 160px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font: 700 14px var(--titre);
    letter-spacing: 3px;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  /* Quand la place manque, les hachures et le nom du jeu partent ; les chiffres restent au centre
     et le joueur reste collé à droite (D568). */
  @media (max-width: 1180px) {
    .pc {
      gap: 10px;
    }
    .nom,
    .hachures {
      display: none;
    }
    .centre {
      flex: 1 1 auto;
      justify-items: center;
    }
    .ressources :global(.jeton) {
      padding: 0 10px 0 8px;
      gap: 6px;
    }
    /* D1432 : une attaque annoncée ne recouvre pas les compteurs : elle tient sur deux lignes, le reste se serre. */
    .pc:has(:global(.attaque)) {
      gap: 6px;
    }
    .haut.pc :global(.attaque) {
      width: 100px;
      padding: 4px 6px;
      letter-spacing: 0.5px;
      line-height: 1.15;
      text-align: center;
      white-space: normal;
    }
    /* Une seule des deux tient ici : l'attaque passe devant. */
    .pc:has(:global(.attaque:not(.pleine))) :global(.attaque.pleine) {
      display: none;
    }
    .pc:has(:global(.attaque)) .ressources :global(.jeton) {
      padding: 0 8px;
      gap: 4px;
    }
    /* D1551 : avec les dégâts toujours là, les cases gardent leur nom et leur chiffre, et laissent leur icône. */
    .pc:has(:global(.attaque)) .ressources :global(.jeton svg) {
      display: none;
    }
  }

  /* --- Navigateur (D547) ---------------------------------------------------------------------- */
  .centre {
    display: grid;
    min-width: 0;
  }
  .centre > * {
    grid-area: 1 / 1;
  }
  .ressources.cache {
    visibility: hidden;
  }
  .url {
    align-self: center;
    display: flex;
    align-items: center;
    gap: 8px;
    height: 30px;
    min-width: 0;
    padding: 0 12px;
    background: rgba(2, 6, 14, 0.55);
    border: 1px solid rgba(120, 190, 255, 0.1);
    border-radius: 15px;
    color: #43d1ff;
    cursor: text;
  }
  .url.web {
    color: #5fe0a0;
  }
  .url:focus-within {
    border-color: rgba(67, 209, 255, 0.6);
  }
  .url input,
  .url .lien {
    flex: 1;
    min-width: 0;
    height: 26px;
    padding: 0;
    border: 0;
    outline: 0;
    background: transparent;
    color: #c9dbef;
    font: 12px var(--mono);
    text-align: left;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    cursor: text;
  }
  .schema {
    color: #6f88ad;
  }
  .web .schema {
    color: #5fe0a0;
  }
  .chemin {
    color: #6f88ad;
  }
  .etoile {
    display: grid;
    place-items: center;
    width: 18px;
    height: 18px;
    padding: 0;
    border: 0;
    background: transparent;
    color: #6f88ad;
    cursor: pointer;
  }
  .etoile.pleine {
    color: #f0b429;
  }
  .haut :global(.attaque) {
    flex: none;
    display: flex;
    align-items: center;
    min-height: 40px;
    padding: 0 12px;
    border: 1px solid rgba(255, 107, 107, 0.6);
    background: rgba(255, 107, 107, 0.14);
    color: #ffb3b3;
    font: 700 13px var(--titre);
    letter-spacing: 1px;
    white-space: nowrap;
  }
  .haut :global(.attaque.pleine) {
    border-color: rgba(255, 181, 71, 0.6);
    background: rgba(255, 181, 71, 0.14);
    color: #ffd394;
  }
  .mobile :global(.attaque.pleine small) {
    color: #ffb547;
  }
  .mobile :global(.attaque) {
    flex-direction: column;
    justify-content: center;
    gap: 1px;
    min-height: 44px;
    padding: 0 10px;
    font-size: 15px;
    font-variant-numeric: tabular-nums;
  }
  .mobile :global(.attaque small) {
    font-size: 12px;
    letter-spacing: 0.04em;
    color: #ff9a9a;
  }
  .bascule {
    flex: none;
    display: grid;
    place-items: center;
    width: 48px;
    height: 40px;
    padding: 0;
    border: 1px solid rgba(120, 190, 255, 0.14);
    background: rgba(120, 190, 255, 0.06);
    clip-path: polygon(8px 0, 100% 0, calc(100% - 8px) 100%, 0 100%);
    color: #8fb0d3;
    cursor: pointer;
  }
  .bascule:hover,
  .icone-tel:hover {
    background: rgba(120, 190, 255, 0.14);
    color: #fff;
  }
  .tiroir,
  .joueur-bloc {
    position: relative;
    flex: none;
  }
  /* Le smartphone (D743, D746 : icône de 32 px) ; allumé quand il est sorti. */
  .icone-tel {
    position: relative;
    z-index: 2;
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    padding: 0;
    border: 1px solid transparent;
    border-radius: 16px;
    background: transparent;
    color: #d6e6f7;
    cursor: pointer;
  }
  .icone-tel.ouvert {
    border-color: rgba(67, 209, 255, 0.45);
    background: rgba(67, 209, 255, 0.12);
    color: #43d1ff;
  }
  .point {
    position: absolute;
    top: 2px;
    right: 2px;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: #43d1ff;
  }
  .joueur-bloc {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    line-height: 1;
  }
  .fav {
    position: relative;
    z-index: 2;
    margin-top: 3px;
    padding: 2px 0;
    border: 0;
    background: transparent;
    color: #8fb0d3;
    font: 11px var(--mono);
    letter-spacing: 2px;
    cursor: pointer;
  }
  .fav:hover,
  .fav[aria-expanded='true'] {
    color: #fff;
  }
  .volet {
    position: absolute;
    top: calc(100% + 10px);
    right: -58px;
    z-index: 3;
    width: 290px;
    padding: 6px;
    background: rgba(4, 10, 22, 0.96);
    backdrop-filter: blur(16px);
    border: 1px solid rgba(120, 190, 255, 0.14);
    box-shadow: 0 18px 40px rgba(0, 0, 0, 0.6);
    line-height: 1.3;
  }
  .volet .note {
    padding: 4px 6px;
  }
  .favori small {
    font: 11px var(--mono);
    color: #6f88ad;
  }
  .favori {
    display: flex;
    align-items: center;
  }
  .favori:hover {
    background: rgba(120, 190, 255, 0.08);
  }
  .aller {
    flex: 1;
    min-width: 0;
    min-height: 38px;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 6px;
    border: 0;
    background: transparent;
    color: #e8f3ff;
    text-align: left;
    cursor: pointer;
  }
  .pastille-fav {
    flex: none;
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    background: rgba(67, 209, 255, 0.16);
    color: #7fe8ff;
  }
  .txt {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .txt b {
    font: 700 13px var(--titre);
    letter-spacing: 1px;
  }
  .txt small {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .retirer {
    width: 28px;
    height: 28px;
    border: 0;
    background: transparent;
    color: #6f88ad;
    cursor: pointer;
  }
  .annonce {
    position: absolute;
    left: 50%;
    top: 66px;
    z-index: 41;
    transform: translateX(-50%);
    padding: 6px 12px;
    background: rgba(4, 10, 22, 0.95);
    border: 1px solid rgba(255, 181, 71, 0.5);
    color: #ffd28a;
    font-size: 12px;
    white-space: nowrap;
  }
  .hors-ecran {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }

  /* --- Compte -------------------------------------------------------------------------------- */
  .compte {
    position: relative;
    z-index: 2;
    flex: none;
    display: block;
  }
  .avatar {
    display: block;
    width: 48px;
    height: 48px;
    border: 2px solid #43d1ff;
    border-radius: 50%;
    background: #050d1a;
    /* V5 (13) : un anneau net au lieu du halo. */
    box-shadow: 0 0 0 3px rgba(67, 209, 255, 0.16);
    overflow: hidden;
    transition: box-shadow 0.15s;
  }
  .compte:has(:global(.vers-dossier:hover)) .avatar {
    box-shadow: 0 0 0 3px rgba(67, 209, 255, 0.4);
  }
  .portrait {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  /* Le bouton du menu, posé sur le coin de l'avatar ; sa zone de clic déborde un peu autour. */
  .ouvrir {
    position: absolute;
    right: -4px;
    bottom: -4px;
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    padding: 0;
    border: 2px solid #43d1ff;
    box-shadow: 0 0 0 2px #02060e;
    border-radius: 50%;
    background: #07111f;
    color: #9fdcff;
    cursor: pointer;
  }
  .ouvrir:hover,
  .ouvrir[aria-expanded='true'] {
    background: #43d1ff;
    color: #03101c;
  }
  .dehors {
    position: fixed;
    inset: 0;
    z-index: 1;
    border: 0;
    background: transparent;
    cursor: default;
  }
  .menu {
    position: absolute;
    top: calc(100% + 6px);
    right: 12px;
    z-index: 2;
    width: 280px;
    /* D1714 : Réglages ouverts, le menu dépasse l'écran : il défile. */
    max-height: calc(100dvh - 86px);
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 16px;
    background: rgba(4, 10, 22, 0.97);
    border: 1px solid rgba(120, 190, 255, 0.3);
    box-shadow: 0 16px 40px rgba(0, 0, 0, 0.7);
  }
  .menu .pastille {
    align-self: flex-start;
  }
  .pseudo {
    font: 700 18px var(--titre);
    letter-spacing: 3px;
    color: #e8f3ff;
    text-transform: uppercase;
    overflow-wrap: anywhere;
  }
  .vitesses {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }
  .vitesses .lab {
    flex: 1 1 100%;
  }
  .vitesses .btn {
    flex: 1;
  }
  .vitesses .btn[aria-checked='true'] {
    border-color: #5fe0a0;
    color: #5fe0a0;
  }
  .version {
    font: 11px var(--mono);
    color: #5c7a9c;
    overflow-wrap: anywhere;
  }

  /* --- Téléphone ----------------------------------------------------------------------------- */
  .rang {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 56px;
    padding: 0 10px;
  }
  .radio {
    position: relative;
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    flex: none;
    border: 1px solid rgba(120, 190, 255, 0.2);
    background: rgba(120, 190, 255, 0.06);
    color: #9fdcff;
    cursor: pointer;
  }
  .badge {
    position: absolute;
    top: -5px;
    right: -5px;
    min-width: 18px;
    height: 18px;
    padding: 0 4px;
    border-radius: 9px;
    background: #ffb547;
    color: #03101c;
    font: 11px/18px var(--mono);
    text-align: center;
  }
  .titre {
    flex: 1;
    min-width: 0;
  }
  .titre h1 {
    font-size: 17px;
    letter-spacing: 3px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .titre p {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
    font: 11px var(--mono);
    letter-spacing: 1.5px;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  .mobile .avatar {
    width: 44px;
    height: 44px;
    padding: 0;
    cursor: pointer;
  }
  .menu > :global(*) {
    flex: none;
  }
  .mobile .menu {
    max-height: calc(100dvh - 130px);
  }
  .bande .fil {
    bottom: 2px;
  }
  .bande :global(.vers-page) {
    position: relative;
    min-width: 48px;
    display: flex;
    flex-direction: column;
    justify-content: center;
    min-height: 44px;
    color: inherit;
  }
  .bande {
    display: flex;
    align-items: center;
    gap: 18px;
    height: 44px;
    padding: 0 12px;
    overflow-x: auto;
    scrollbar-width: none;
    border-top: 1px solid rgba(120, 190, 255, 0.1);
    font: 11px var(--mono);
    color: #e8f3ff;
    white-space: nowrap;
  }
  .bande li {
    display: flex;
    flex-direction: column;
    line-height: 1.15;
  }
  .bande .lab {
    font: 600 12px var(--titre);
    letter-spacing: 1.2px;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  .bande .valeur {
    font: 12px var(--mono);
  }
  /* D1432 (M17) : téléphone couché, une seule rangée : la page garde la hauteur. */
  @media (max-height: 480px) and (min-width: 600px) {
    .haut.mobile {
      display: flex;
      align-items: center;
      flex-wrap: wrap;
      gap: 0 10px;
      min-height: 52px;
      padding: 0 10px;
    }
    .mobile .rang {
      display: contents;
    }
    .mobile .rang > :global(*) {
      order: 1;
    }
    .mobile .rang > :global(:last-child) {
      order: 3;
    }
    .mobile .titre {
      flex: 0 1 190px;
    }
    .mobile .bande {
      order: 2;
      flex: 1 1 0;
      min-width: 0;
      border-top: 0;
    }
  }
  /* D1464 : rangée pendant qu'on descend dans la page, et sur les cartes. */
  .bande {
    transition: height 0.2s ease;
  }
  .bande.rangee-haut {
    height: 0;
    overflow: hidden;
    border-top-width: 0;
  }
  .lab.gagne,
  .valeur.gagne {
    color: #5fe0a0;
  }
  .lab.gagne {
    animation: gagner 0.5s cubic-bezier(0.2, 1.4, 0.4, 1) both;
  }
  @keyframes gagner {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }
  /* La bande coupe ce qui dépasse : le cadre reste à l'intérieur. */
  .bande .encadre {
    padding: 3px 8px;
    outline-offset: -2px;
    background: rgba(255, 196, 20, 0.22);
    box-shadow: none;
    animation: encadre-bande 1.2s ease-in-out infinite;
  }
  @keyframes encadre-bande {
    50% {
      background: rgba(255, 196, 20, 0.05);
    }
  }
</style>
