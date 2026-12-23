<script lang="ts">
  // D892 : une couvée de l'Essaim en vue Composant, comme un bastion ou un Superviseur. D902, D903 : ses Bâtiments-
  // Couvée, comme ceux d'une base, au niveau de la couvée (qui grandit d'elle-même, D654) : l'Extracteur (la biomasse),
  // la Couveuse (ses reines pondent les larves de leur Essaim), le Bassin génétique (larves + biomasse = unités),
  // l'Essaimoir (ses hordes en marche), la Frontière (Aiguillons et Sporuleurs). Pas de Cœur : chaque bâtiment a sa
  // barre de fonctionnement et sa barre de dégâts, et la couvée a les siennes, qui les rassemblent.
  import { heure, jeu, nomObjet, resumeStructure } from '../../lib/base.svelte';
  import GererCouvee from './GererCouvee.svelte';
  import ResumeCombat from './ResumeCombat.svelte';
  import { coordonnees, type Point } from '../../lib/carte';
  import {
    horde,
    lieuRuche,
    niveauRuche,
    nomGenre,
    prochainNiveauRuche,
    quandRepousse,
    repousse,
    santeRuche,
    superviseurDe,
  } from '../../lib/combat.svelte';
  import { api } from '../../lib/api';
  import { cheminBastion, cheminVue } from '../../lib/ecrans';
  import {
    aiguillons,
    avancementHorde,
    batiments,
    capacite,
    debout,
    etatCouvee,
    hordesMax,
    naissanceRuche,
    niveauDe,
    niveauMaxCouvee,
    niveauPlace,
    numeroCouvee,
    placesReines,
    production,
    reines,
    remplissage,
    romain,
    sporuleurs,
    tourellesCouvee,
    type IdBatimentCouvee,
  } from '../../lib/couvees';
  import type { Couveuse } from '../../types/Couveuse';
  import { aller } from '../../lib/etat.svelte';
  import { dureeJeuReel, nombre, remplir } from '../../lib/format';
  import { bastions, nomBastion } from '../../lib/front';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { IMAGES, PHOTOS_ESSAIM } from '../../lib/images';
  import { nomInfra } from '../../lib/infrastructures';
  import { ui } from '../../lib/interface.svelte';
  import Lien from '../../lib/Lien.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue, ruche }: { vue: VueBase; ruche: number } = $props();

  const t = textes.jeu.couvee;
  const tf = textes.jeu.front;
  const tv = textes.jeu.vehicule;
  const rc = jeu.catalogue!.flottes.combat;
  const re = jeu.catalogue!.front.essaims;
  const photo = (g: string) => PHOTOS_ESSAIM[g] ?? IMAGES.hordeTete;
  const jours = (s: number) => nombre(s / 86400, 1);

  let instant = $state(Math.floor(heure()));
  $effect(() => {
    const minuteur = setInterval(() => (instant = Math.floor(heure())), 5000);
    return () => clearInterval(minuteur);
  });

  const point = $derived(lieuRuche(ruche, vue));
  const titre = $derived(remplir(t.titre, { n: numeroCouvee(ruche, vue) }));
  const essaim = $derived(re.liste.find((e) => e.planete === jeu.planete) ?? null);
  const niveau = $derived(niveauRuche(ruche, vue));
  // D1109 : ses tourelles, du système terran (une famille, une génération), Fortifiées.
  const tourelles = $derived(tourellesCouvee(ruche, niveau));
  const lesquelles = (genre: string) =>
    tourelles
      .filter((x) => x.genre === genre)
      .map((x) => nomObjet(x.objet))
      .join(', ');
  // D1151 : chaque bâtiment va du niveau 1 à `niveaux` ; la couvée, de la somme des leurs (5 à 25).
  // D1193 : ses bâtiments montent jusqu’au niveau 100 (avant D1193 : 5).
  const max = Math.max(1, rc.niveau_batiment_max);
  const total = $derived(niveau);
  const totalMax = niveauMaxCouvee();
  const prochain = $derived((void instant, prochainNiveauRuche(ruche, vue)));
  const morte = $derived(repousse(vue, ruche));
  const monstres = $derived(horde(ruche).filter(([g]) => g !== 'ruche'));
  const tenue = $derived(
    bastions()
      .map((b, rang) => ({ b, rang }))
      .filter(({ b }) => b.ruches.includes(ruche))
      .map(({ rang }) => rang),
  );
  const sante01 = $derived(santeRuche(ruche, vue));
  // D903 : les barres de la couvée (la moyenne de celles de ses bâtiments).
  const barres = $derived(etatCouvee(naissanceRuche(ruche, vue), morte !== null ? 0 : sante01, instant));
  const couleur = $derived(morte !== null ? '#ff6b78' : barres.fonctionnement < 50 ? '#ffb547' : '#ec5bbd');
  const couleurPct = (pct: number) => (pct < 50 ? '#ff6b78' : pct < 100 ? '#ffb547' : '#5fe0a0');

  // D902 : la Couveuse et ses reines, l'Essaimoir, la Frontière.
  const nee = $derived(naissanceRuche(ruche, vue));
  const lesReines = $derived(reines(nee, instant));
  const prod = $derived(production(nee, morte !== null ? 0 : sante01, instant));
  const barresBat = $derived(new Map(batiments(nee, morte !== null ? 0 : sante01, instant).map((b) => [b.id, b])));
  const couvee = $derived(vue.etat.couvees?.[ruche]);
  const fiche = $derived(re.liste.find((e) => e.id === couvee?.essaim) ?? essaim);
  const enMarche = $derived((vue.etat.hordes ?? []).filter((h) => h.ruche === ruche && h.arrivee > instant));
  const nomReine = $derived(fiche?.reine ?? '');

  /** L'accord français : singulier sous 2 (« 1 reine », « 0,3 larve »), pluriel au-delà. */
  const accorder = (formes: string[], n: number, decimales = 0) => remplir(formes[n < 2 ? 0 : 1], { n: nombre(n, decimales) });
  type Organe = { id: IdBatimentCouvee; nom: string; role: string; pouvoir: string };
  const organes = $derived.by((): Organe[] => {
    const o = t.organes;
    const p = t.pouvoirs;
    const hm = hordesMax(niveau);
    const sv = morte !== null ? 0 : sante01;
    return [
      { id: 'extracteur', nom: o.extracteur.nom, role: o.extracteur.role, pouvoir: remplir(p.extracteur, { biomasse: nombre(prod.biomasse_h, 2) }) },
      { id: 'couveuse', nom: o.couveuse.nom, role: o.couveuse.role, pouvoir: remplir(p.couveuse, { n: accorder(p.reines, lesReines.length), larves: accorder(p.larves, prod.larves_h, 2) }) },
      { id: 'bassin', nom: o.bassin.nom, role: remplir(o.bassin.role, { b: nombre(jeu.catalogue!.front.couvee.biomasse_par_unite) }), pouvoir: remplir(p.bassin, { unites: accorder(p.unites_h, prod.unites_h, 2), max: nombre(prod.bassin_h, 2), temps: dureeJeuReel(remplissage(nee, sv, instant)) }) },
      { id: 'essaimoir', nom: o.essaimoir.nom, role: o.essaimoir.role, pouvoir: remplir(hm > 1 ? p.essaimoir : p.essaimoir_1, { hordes: hm, unites: capacite(niveau) }) },
      { id: 'frontiere', nom: o.frontiere.nom, role: o.frontiere.role, pouvoir: remplir(p.frontiere, { a: accorder(p.aiguillons, debout(aiguillons(niveau), sv)), s: accorder(p.sporuleurs, debout(sporuleurs(niveau), sv)), gardes: rc.gardes.map((g) => nomGenre(g, 2)).join(', ') }) },
    ];
  });

  // D897 (essai seulement) : la production de la Couveuse, lue dans le panneau d'essai toutes les 10 s.
  const te = t.essai;
  let couveuses = $state<Couveuse[]>([]);
  $effect(() => {
    if (!jeu.tempsReglable) return;
    let fini = false;
    const lire = async () => {
      try {
        const p = await api.admin();
        if (!fini) couveuses = p.couveuses;
      } catch {
        // Le panneau n'est pas ouvert à ce compte : rien à montrer.
      }
    };
    void lire();
    const minuteur = setInterval(lire, 10_000);
    return () => {
      fini = true;
      clearInterval(minuteur);
    };
  });
  const part = (c: Couveuse) => avancementHorde(c, instant);
  const couveuse = $derived(couveuses.find((c) => c.ruche === ruche) ?? null);
  const remplie = $derived(couveuse ? part(couveuse) : 0);
  /** D1432 (audit, O12) : ses hordes en marche, la première arrivée d'abord ; du panneau d'essai s'il est là. */
  const hordesVues = $derived((couveuse?.hordes ?? enMarche).filter((h) => h.arrivee > instant).sort((a, b) => a.arrivee - b.arrivee));
  /** Quand part la prochaine, ou pourquoi elle attend. */
  const prochaineHorde = $derived.by(() => {
    const c = couveuse;
    if (!c) return '';
    if (c.detruite) return te.detruite;
    if (c.depuis === undefined) return te.pas_commence;
    if (remplie >= 1) return te.pleine;
    const reste = c.plein_s * (1 - remplie);
    return c.pause !== undefined
      ? remplir(te.lent, { temps: dureeJeuReel(reste / jeu.catalogue!.front.couvee.rythme_inactive), pct: Math.round(jeu.catalogue!.front.couvee.rythme_inactive * 100) })
      : remplir(te.dans, { temps: dureeJeuReel(reste), total: dureeJeuReel(c.plein_s) });
  });
  const entier = (n: number) => nombre(Math.floor(n));
  /** Son stock, ses pertes, sa garde, ses reines, sa biomasse (D1320 à D1322) : un petit tableau, plus huit phrases. */
  const tableau = $derived.by((): { nom: string; valeur: string }[] => {
    const s = couveuse?.stock;
    if (!couveuse || !s) return [];
    const places = placesReines(niveauRuche(ruche, vue, instant));
    const l = te.tableau;
    return [
      { nom: l.unites, valeur: `${entier(s.unites)} / ${nombre(Math.ceil(couveuse.taille))}` },
      { nom: l.larves, valeur: entier(s.larves) },
      { nom: l.biomasse, valeur: entier(s.biomasse) },
      { nom: l.parties, valeur: entier(s.parties) },
      { nom: l.mortes, valeur: entier(s.mortes) },
      { nom: l.retour, valeur: entier(s.retours.reduce((a: number, [, n]: [number, number]) => a + n, 0)) },
      { nom: l.garde, valeur: entier(s.garde_mortes) },
      { nom: l.tourelles, valeur: remplir(l.tourelles_val, { n: nombre(s.tourelles ?? 0), perdues: nombre(s.tourelles_perdues), faites: nombre(s.tourelles_faites) }) },
      { nom: l.reines, valeur: remplir(l.reines_val, { n: nombre(s.reines ?? places), places: nombre(places), recues: nombre(s.reines_recues) }) },
      ...(s.reines_le > 0
        ? [{ nom: l.grand_nid, valeur: remplir(l.grand_nid_val, { pretes: entier(s.reserve_reines), max: nombre(jeu.catalogue!.front.couvee.reserve_reines), faites: nombre(s.reines_faites) }) }]
        : []),
      { nom: l.croissance, valeur: entier(s.biomasse_croissance) },
      { nom: l.soins, valeur: entier(s.biomasse_soins) },
      { nom: l.retard, valeur: dureeJeuReel(s.retard_s) },
    ];
  });
  const cibleHorde = (h: { bastion?: number; superviseur?: number; infra?: string; base?: string; retour?: boolean; essaimage?: number }) =>
    h.retour
      ? te.vers_retour
      : h.essaimage !== undefined
      ? te.vers_essaimage
      : h.bastion !== undefined
      ? remplir(te.vers_bastion, { nom: nomBastion(h.bastion) })
      : h.superviseur !== undefined
        ? remplir(te.vers_superviseur, { n: h.superviseur + 1 })
        : h.infra !== undefined
        ? nomInfra(h.infra)
        : remplir(te.vers_base, { nom: h.base ?? '?' });

  function voirCarte() {
    ui.lieuCarte = `essaim${ruche}`;
    aller(cheminVue('planete', { genre: 'base' }));
  }
</script>

{#snippet jauge(libelle: string, valeur: string, pct: number, teinte: string)}
  <div class="jauge">
    <p><span>{libelle}</span><b>{valeur}</b></p>
    <span class="fil"><span style:width="{Math.min(100, Math.max(0, pct))}%" style:background={teinte}></span></span>
  </div>
{/snippet}

{#if point === null}
  <p class="introuvable">{titre}</p>
{:else}
  <div class="page-couvee" class:etroit={ui.etroit}>
    <nav class="retour">
      <button class="jeton" onclick={voirCarte}><Icone trace={SIGNES.gauche} taille={14} />{tf.retour}</button>
      <span class="jeton mono">{titre}</span>
      <span class="jeton mono" style:color={couleur}>{morte !== null ? remplir(t.detruite, { temps: quandRepousse(morte) }) : `${tf.niv.replace('{n}', String(total))} / ${totalMax}`}</span>
    </nav>

    <section class="hero">
      <div class="photo" class:carcasse={morte !== null}><img src={photo('ruche')} alt="" /></div>
      <div class="identite">
        <h1>{titre}</h1>
        <p class="texte">{remplir(t.role, { jours: jours(rc.palier_s / 5), max, total: totalMax })}</p>
        <dl>
          {#if essaim}<div><dt>{t.essaim}</dt><dd style:color={essaim.couleur}>{essaim.nom}</dd></div>{/if}
          <div><dt>{tv.position}</dt><dd>{coordonnees(point as Point, 1)}</dd></div>
          <div><dt>{t.superviseur}</dt><dd>{superviseurDe(ruche)}</dd></div>
          <div>
            <dt>{t.tenue_par}</dt>
            <dd>
              {#if tenue.length === 0}{t.aucun_bastion}{/if}
              {#each tenue as r, k (r)}{k > 0 ? ' · ' : ''}<Lien vers={cheminBastion(r)}>{nomBastion(r)}</Lien>{/each}
            </dd>
          </div>
        </dl>
        <!-- D1112 (Preda : la couvée « fonctionne comme un bastion », Fortifiée, sa puissance vient de ses tourelles) :
             son résumé de combat, comme un véhicule. Ses hordes restées chez elle la défendent en plus. -->
        <ResumeCombat
          resume={resumeStructure(
            'couvee',
            total,
            tourelles.map((x) => x.objet),
            morte !== null ? 0 : sante01 * 100,
          )}
        />
      </div>
      <div class="mesures">
        {@render jauge(t.niveau, `${total} / ${totalMax}`, (total / totalMax) * 100, '#ec5bbd')}
        <p class="note">{remplir(t.somme, { max })}</p>
        <p class="note">{t.prochain} : {prochain === null ? t.max : dureeJeuReel(prochain)}</p>
        <h3>{t.etat_couvee}</h3>
        {#if morte !== null}
          <p class="note rouge">{remplir(t.detruite, { temps: quandRepousse(morte) })}</p>
        {:else}
          {@render jauge(t.fonctionnement, `${Math.round(barres.fonctionnement)} %`, barres.fonctionnement, couleurPct(barres.fonctionnement))}
          {@render jauge(t.degats, `${Math.round(barres.degats)} %`, barres.degats, '#ff6b6b')}
        {/if}
      </div>
    </section>

    <!-- D1432 (audit, O12, O13) : la menace d'abord, avec ses commandes à côté. -->
    {#if hordesVues.length > 0 || morte === null}
      <section class="marche" class:menace={hordesVues.length > 0}>
        <h3>{t.hordes_titre} <span class="compte">{remplir(t.en_marche, { k: hordesVues.length, max: hordesMax(niveau) })}</span></h3>
        {#each hordesVues as h, i (i)}
          <p class="horde">
            {remplir(te.en_marche, {
              voie: h.aerienne ? te.aerienne : te.terrestre,
              n: h.unites.reduce((s: number, [, k]: [string, number]) => s + k, 0),
              cible: cibleHorde(h),
              temps: dureeJeuReel(Math.max(0, h.arrivee - instant)),
            })}
          </p>
          <div class="cases">
            {#each h.unites as [g, n] (g)}
              <span class="case" title={nomGenre(g, n)}><img src={photo(g)} alt="" /><small>×{n}</small></span>
            {/each}
          </div>
        {:else}
          <p class="note">{te.aucune_horde}</p>
        {/each}
        {#if morte === null}<GererCouvee {vue} {ruche} />{/if}
      </section>
    {/if}

    {#if couveuse}
      <!-- D897 (essai) : la Couveuse se remplit ; pleine, la horde part dès qu'elle a une cible. -->
      <section class="production">
        <h3>{te.titre} <span class="essai">{te.essai}</span></h3>
        {@render jauge(te.couveuse, `${Math.floor(remplie * 100)} %`, remplie * 100, '#9be05f')}
        <p class="note">{prochaineHorde}</p>
        {#if tableau.length > 0}
          <dl class="tableau">
            {#each tableau as l (l.nom)}<div><dt>{l.nom}</dt><dd>{l.valeur}</dd></div>{/each}
          </dl>
        {/if}
        <div class="cases">
          {#each couveuse.production as [g, n] (g)}
            <span class="case" title={nomGenre(g, n)}><img src={photo(g)} alt="" /><small>{Math.floor(n * remplie)}/{n}</small></span>
          {/each}
        </div>
        <!-- D918 (Preda : « pas besoin, dans chaque couvée, de Toutes les couvées de la planète : je passe d'une à l'autre »). -->
      </section>
    {/if}

    <section class="equipements">
      <h3>{t.organes_titre}</h3>
      {#each organes as o (o.id)}
        <article class:absent={morte !== null}>
          <span class="vue">
            <img src={o.id === 'extracteur' ? photo('chancre') : o.id === 'bassin' ? photo('ruche') : o.id === 'essaimoir' ? IMAGES.hordeTete : o.id === 'frontiere' ? photo('cra') : photo('beh')} alt="" />
          </span>
          <div class="nom">
            <b>{o.nom} <span class="niv">{remplir(tf.niv, { n: niveauDe(niveau, o.id) })} / {max}</span></b>
          </div>
          <div class="apports">
            <span>{o.role}</span>
            <span class="pouvoir">{o.pouvoir}</span>
          </div>
          <div class="stock">
            {#if barresBat.get(o.id)}
              {@const b = barresBat.get(o.id)!}
              {@render jauge(t.fonctionnement, `${Math.round(b.fonctionnement_pct)} %`, b.fonctionnement_pct, couleurPct(b.fonctionnement_pct))}
              {@render jauge(t.degats, `${Math.round(b.degats_pct)} %`, b.degats_pct, '#ff6b6b')}
            {/if}
            {#if o.id === 'couveuse'}
              <!-- Une case par reine en place ; D1432 (audit, O11) : les places à venir en une ligne, plus en cases vides. -->
              <div class="cases">
                {#each lesReines as q (q.place)}
                  <span
                    class="case reine"
                    title={remplir(t.reine_titre, { nom: nomReine, g: romain(q.generation), larves: nombre(q.larves_h, 2), age: dureeJeuReel(Math.max(0, instant - q.nee_le)) })}
                  >
                    <img src={photo('beh')} alt="" /><small>{remplir(t.reine_gen, { g: romain(q.generation) })}</small>
                  </span>
                {/each}
              </div>
              {#if nomReine}<p class="note">{nomReine}</p>{/if}
              {#if placesReines(totalMax) > lesReines.length}
                <p class="note">{remplir(t.places_a_venir, { n: placesReines(totalMax) - lesReines.length, niv: niveauPlace(lesReines.length) })}</p>
              {/if}
            {:else if o.id === 'essaimoir'}
              <p class="note">{remplir(t.en_marche, { k: hordesVues.length, max: hordesMax(niveau) })}</p>
              <!-- Les genres qu'elle mêle dans ses hordes à ce niveau (au sol et dans les airs). -->
              <div class="cases">
                {#each monstres as [g] (g)}
                  <span class="case" title={nomGenre(g, 2)}><img src={photo(g)} alt="" /></span>
                {/each}
              </div>
            {:else if o.id === 'frontiere'}
              <div class="cases">
                <span class="case" title={`${nomGenre('aiguillon', aiguillons(niveau))} : ${lesquelles('aiguillon')}`}><img src={photo('cra')} alt="" /><small>×{debout(aiguillons(niveau), morte !== null ? 0 : sante01)}</small></span>
                <span class="case" title={`${nomGenre('sporuleur', sporuleurs(niveau))} : ${lesquelles('sporuleur')}`}><img src={photo('cra_aile')} alt="" /><small>×{debout(sporuleurs(niveau), morte !== null ? 0 : sante01)}</small></span>
              </div>
            {/if}
          </div>
        </article>
      {/each}
      <p class="note">{remplir(t.organes_note, { jours: jours(rc.repousse_s) })}</p>
    </section>
  </div>
{/if}

<style>
  .page-couvee {
    container-type: inline-size;
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 22px 18px 28px;
  }
  .page-couvee.etroit {
    padding: 8px 10px 16px;
    gap: 10px;
  }
  .introuvable {
    padding: 24px 18px;
  }
  .hero {
    display: grid;
    grid-template-columns: minmax(220px, 1.15fr) minmax(210px, 1fr) minmax(210px, 1fr);
    background: rgba(4, 10, 22, 0.78);
    border: 1px solid rgba(236, 91, 189, 0.22);
  }
  @container (max-width: 760px) {
    .hero {
      grid-template-columns: 1fr 1fr;
    }
    .photo {
      grid-column: 1 / -1;
      max-height: 210px;
    }
  }
  @container (max-width: 480px) {
    .hero {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  h1 {
    margin: 0;
    font-size: clamp(22px, 3vw, 30px);
    line-height: 1.1;
    letter-spacing: 4px;
  }
  h3 {
    margin: 0;
    font: 700 12px var(--titre);
    letter-spacing: 3px;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  .retour {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .retour .jeton {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-height: 34px;
    padding: 0 12px;
    border: 1px solid rgba(120, 190, 255, 0.25);
    background: rgba(4, 10, 22, 0.8);
    color: #e8f3ff;
    font: 700 13px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
  }
  .retour button.jeton {
    cursor: pointer;
  }
  .retour .mono {
    font: 12px var(--mono);
    letter-spacing: 0;
    text-transform: none;
    color: #9db6d8;
  }
  .photo {
    position: relative;
    min-height: 190px;
    overflow: hidden;
    background: #02060e;
  }
  .photo img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .carcasse img {
    filter: grayscale(0.85) brightness(0.6);
  }
  .identite,
  .mesures {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px;
    min-width: 0;
  }
  .texte {
    margin: 0;
    font-size: 13px;
    line-height: 1.45;
    color: #b4cde6;
  }
  dl {
    margin: 0;
  }
  dl div {
    display: flex;
    justify-content: space-between;
    gap: 10px;
    padding: 4px 0;
    border-bottom: 1px solid rgba(120, 190, 255, 0.1);
    font-size: 14px;
  }
  dt {
    color: #9db6d8;
  }
  dd {
    margin: 0;
    color: #e8f3ff;
    font-weight: 600;
    text-align: right;
  }
  .jauge p {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    margin: 0;
    font: 12px var(--mono);
    color: #9db6d8;
  }
  .jauge b {
    font-weight: 400;
    color: #e8f3ff;
  }
  .fil {
    display: block;
    height: 6px;
    background: rgba(120, 190, 255, 0.14);
  }
  .fil span {
    display: block;
    height: 100%;
    transition: width 0.6s;
  }
  .note {
    margin: 0;
    font-size: 12px;
    color: #9db6d8;
  }
  .note.rouge {
    color: #ff8a94;
  }
  .production {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 14px;
    background: rgba(4, 10, 22, 0.82);
    border: 1px dashed rgba(255, 181, 71, 0.55);
  }
  .marche {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 14px;
    background: rgba(4, 10, 22, 0.82);
    border: 1px solid rgba(236, 91, 189, 0.2);
  }
  .marche.menace {
    border-color: rgba(255, 107, 120, 0.7);
  }
  .horde {
    margin: 0;
    font-size: 15px;
    color: #ff9ea6;
  }
  .compte {
    margin-left: 8px;
    font: 12px var(--mono);
    letter-spacing: 0;
    text-transform: none;
    color: #9db6d8;
  }
  .tableau {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(250px, 1fr));
    gap: 0 22px;
  }
  .tableau div {
    font-size: 13px;
  }
  .etroit .retour button.jeton,
  .etroit dd :global(a) {
    min-height: 44px;
  }
  .etroit dd :global(a) {
    display: inline-flex;
    align-items: center;
  }
  .etroit .niv,
  .etroit .case small {
    font-size: 12px;
  }
  .essai {
    margin-left: 8px;
    font: 11px var(--mono);
    letter-spacing: 0;
    text-transform: none;
    color: #ffb547;
  }
  .equipements {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  article {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 16px;
    padding: 0 14px 0 0;
    background: rgba(4, 10, 22, 0.82);
    border: 1px solid rgba(236, 91, 189, 0.2);
  }
  .absent {
    border: 1px dashed rgba(255, 107, 120, 0.6);
  }
  .vue {
    flex: none;
    display: grid;
    place-items: center;
    width: var(--item);
    height: var(--item);
    overflow: hidden;
    background: #02060e;
  }
  .vue img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .nom {
    flex: 0 1 210px;
    display: flex;
    flex-direction: column;
  }
  .nom b {
    font: 700 16px var(--titre);
    letter-spacing: 1px;
    color: #e8f3ff;
  }
  .niv {
    margin-left: 6px;
    padding: 1px 5px;
    border: 1px solid rgba(236, 91, 189, 0.5);
    font: 600 10px var(--mono);
    letter-spacing: 0.06em;
    color: #f59ad6;
    vertical-align: middle;
  }
  .apports {
    flex: 1 1 160px;
    display: flex;
    flex-wrap: wrap;
    gap: 2px 14px;
    padding: 4px 0;
    font-size: 13px;
    color: #c9dbef;
  }
  .pouvoir {
    color: #f59ad6;
  }
  .stock {
    flex: 1 1 220px;
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 6px 0;
  }
  .cases {
    display: grid;
    grid-template-columns: repeat(auto-fill, 44px);
    gap: 5px;
  }
  .case {
    position: relative;
    display: block;
    width: 44px;
    height: 44px;
    overflow: hidden;
    border: 1px solid rgba(236, 91, 189, 0.3);
    background: #02060e;
  }
  .case img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .case small {
    position: absolute;
    right: 1px;
    bottom: 0;
    padding: 0 2px;
    background: rgba(2, 6, 14, 0.85);
    font: 700 10px var(--mono);
    color: #e8f3ff;
  }
</style>
