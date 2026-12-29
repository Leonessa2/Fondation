<script lang="ts">
  // La Métropole : l'annuaire de ses enseignes rangées par quartier (maquette V5, D740), puis la page de
  // chaque enseigne à ses couleurs (Enseigne.svelte). Ventes et achats partent par cargo (D529, D553) ; une
  // flotte en ville emporte ses achats tout de suite (D544). D870 : la même présentation pendant la prise
  // en main, où l'enseigne visée par l'IA clignote. D875 : toutes les enseignes y sont, celles que la prise en
  // main n'utilise pas en « Accès restreint ». D1191 : plus maintenant, elles sont cachées pendant la prise en main.
  import { untrack } from 'svelte';
  import { jeu } from '../../lib/base.svelte';
  import { ENSEIGNES, ouvreDans, type Enseigne } from '../../lib/enseignes';
  import { ui } from '../../lib/interface.svelte';
  import { noterAchats, ouvertA } from '../../lib/ventes.svelte';
  import { villeProche } from '../../lib/villes';
  import { choixVille, pret, TUTO } from '../../lib/visio.svelte';
  import Annuaire from './Annuaire.svelte';
  import EnseignePage from './Enseigne.svelte';
  import MetropoleComposants from './MetropoleComposants.svelte';
  import type { Ville } from '../../types/Ville';
  import type { VueBase } from '../../types/VueBase';

  let { vue, ville, compagnie }: { vue: VueBase; ville: Ville; compagnie: string | null } = $props();

  const catalogue = jeu.catalogue!;
  const articles = catalogue.metropole.article;
  const etape = $derived(vue.etat.tutoriel);

  /** D2020 (Preda, 28/12 : « des entreprises dédiées à un bâtiment de ligue : inutile de les afficher si on n'est pas de la
   * ligue ») : cachée tant que son bâtiment est réservé à une autre ligue et n'est pas dans la colonie. */
  function pourMaLigue(e: Enseigne): boolean {
    if (e.batiment === null || vue.batiments.some((b) => b.id === e.batiment && b.connecte)) return true;
    const objet = catalogue.batiments.batiment.find((b) => b.id === e.batiment)?.objet;
    const kits = articles.filter((a) => a.objet === objet && a.achat != null);
    return kits.length === 0 || kits.some((a) => ouvertA(a, vue.etat.ligue));
  }
  // Chaque Métropole a sa propre compagnie d'achat de minerai ; les autres enseignes sont partout (D539).
  const toutes = $derived(
    ENSEIGNES.filter(
      (enseigne) =>
        pourMaLigue(enseigne) &&
        (['repair', 'chambre', 'tiki_bar', 'comptoir', 'recyclage', 'open_security'].includes(enseigne.id) ||
        (articles.some((article) => article.compagnie === enseigne.id) &&
          (enseigne.id === ville.acheteur || !catalogue.metropole.ville.some((v) => v.acheteur === enseigne.id)))),
    ),
  );
  // Pendant la prise en main, seul l'acheteur de minerai répond (D524), puis Repair ; et pour la
  // deuxième vente, seulement celui de la Métropole la plus proche.
  const acheteurOuvert = $derived(
    etape < TUTO.REVENDRE || (etape < TUTO.OUVRIR_ANNONCES && ville.id === villeProche().id),
  );
  const ouvertes = $derived(
    etape < TUTO.LIBRE
      ? toutes.filter(
          (e) =>
            (e.id === ville.acheteur && acheteurOuvert) ||
            (e.id === 'repair' && etape >= TUTO.COMMANDER_REPAIR) ||
            // Total ouvre quand on vient chercher du carburant (D544). Toutes les autres ouvrent avec le jeu libre (D1530).
            (e.id === 'total' && etape >= TUTO.ACHETER_CARBURANT),
        )
      : toutes,
  );
  /** L'heure réelle, relue à chaque battement : une enseigne qui ferme (le Tiki Bar, D742) fait sortir le joueur. */
  const heure = $derived((void vue.maintenant, new Date()));
  const enseigne = $derived(ouvertes.find((e) => e.id === compagnie && ouvreDans(e.id, heure) === 0) ?? null);
  /** D1435 (Preda : « je peux accéder au Tiki Bar alors qu'il est fermé ») : l'adresse d'une enseigne fermée le dit. */
  const porteClose = $derived(enseigne === null ? (toutes.find((e) => e.id === compagnie && e.id !== 'chambre') ?? null) : null);
  /** D875 : pendant la prise en main, une enseigne fermée l'est en « Accès restreint ». */
  const restreint = $derived(etape < TUTO.LIBRE);
  // D626 : la Chambre de Commerce est à la Capitale (on y entre depuis la carte), plus dans les quartiers.
  const enVille = $derived(toutes.filter((e) => e.id !== 'chambre'));
  const ouvertesEnVille = $derived(ouvertes.filter((e) => e.id !== 'chambre'));
  // D1191 (Preda, 18/12 : « lors du tuto il ne doit pas voir toutes les entreprises de la Métropole, sinon il va être
  // perdu ») : pendant la prise en main, seules les enseignes ouvertes sont montrées (D875 les montrait en « Accès
  // restreint »).
  const visibles = $derived(restreint ? ouvertesEnVille : enVille);

  // Les paniers (D574, D746) viennent avec le jeu libre : le visiophone les montre sur la page de la
  // Métropole, et celui de l'enseigne ouverte quand elle vend.
  const libre = $derived(etape >= TUTO.LIBRE);
  $effect(() => {
    ui.paniersVille = libre && enseigne === null ? ville.id : null;
    return () => {
      ui.paniersVille = null;
    };
  });
  const vend = $derived(
    libre &&
      enseigne !== null &&
      enseigne.id !== 'repair' &&
      articles.some((a) => a.compagnie === enseigne.id && a.achat != null),
  );
  $effect(() => {
    // D1432 : au téléphone, le panier est au bas de la page (PanierTelephone), pas dans le visiophone.
    ui.panier = !ui.etroit && vend && enseigne !== null ? { enseigne: enseigne.id, ville: ville.id } : null;
    return () => {
      ui.panier = null;
    };
  });

  // D1432 : « le même panier que la dernière fois » lit les cargos d'achat, d'où que la commande soit partie.
  $effect(() => {
    const commandes = vue.etat.commandes;
    untrack(() => noterAchats(catalogue, commandes));
  });

  // --- Où l'IA envoie le joueur (D529) ---------------------------------------------------------
  const viser = $derived((etape === TUTO.VENDRE_MINERAI || etape === TUTO.REVENDRE) && pret() && !choixVille());
  const viserTotal = $derived(etape === TUTO.ACHETER_CARBURANT && pret());
  const viserRepair = $derived(etape === TUTO.COMMANDER_REPAIR && pret());
  /** L'enseigne visée clignote sur l'annuaire et dans la barre des enseignes (D870). */
  const cible = $derived(
    viser ? ville.acheteur : viserTotal ? 'total' : viserRepair ? 'repair' : null,
  );
</script>

<!-- D870 : pendant la prise en main aussi, l'annuaire et les pages d'enseigne du jeu libre. -->
<!-- D1193 : la sous-page Composants (ses bâtiments). -->
<!-- D1435 : comme son onglet, pas pendant la prise en main. -->
{#if compagnie === 'composants' && !restreint}
  <MetropoleComposants {vue} {ville} />
{:else if enseigne === null}
  <Annuaire {vue} {ville} toutes={visibles} ouvertes={ouvertesEnVille} {cible} restreint={false} {porteClose} />
{:else}
  {#key enseigne.id}
    <EnseignePage
      {vue}
      {ville}
      {enseigne}
      toutes={visibles}
      ouvertes={ouvertesEnVille}
      {cible}
      restreint={false}
    />
  {/key}
{/if}
