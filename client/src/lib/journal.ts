// Le journal du Canal Radio (D610) : ce que le moteur a noté, même hors connexion, mis en phrases
// comme la maquette CanalRadio (heure, source, message, bouton qui mène où agir).

import textes from "../textes/fr.json";
import type { Commande } from "../types/Commande";
import type { Message } from "../types/Message";
import type { VueBase } from "../types/VueBase";
import { contenuCargo, nomObjet, quantiteCourte } from "./base.svelte";
import {
  cheminBatiment,
  cheminFlotte,
  cheminRapport,
  cheminVue,
} from "./ecrans";
import { coordonnees } from "./carte";
import { nomFlotte } from "./flottes";
import { duree, nombre, remplir } from "./format";
import { nomVille } from "./villes";

const t = textes.jeu.radio;
const tj = textes.jeu.journal;
const compagnies: Record<string, { nom: string }> = textes.jeu.compagnies;

/** Un message prêt à afficher. `ton` : vert (bien), orange (alerte), bleu (information). */
export type Ligne = {
  instant: number;
  source: string;
  ton: "ok" | "alerte" | "info";
  texte: string;
  lien?: { chemin: string; libelle: string };
};

function nomCompagnie(id: string): string {
  return compagnies[id]?.nom ?? id;
}

/** Ce qu'un cargo arrivé a fait : vente payée, achat livré, réparation (D529, D553, D571, D574). */
export function texteCargo(c: Commande): string {
  const compagnie = nomCompagnie(c.compagnie);
  if (c.compagnie === "repair")
    return remplir(t.repare, { points: nombre(c.quantite) });
  if (c.lignes.length > 1) {
    return remplir(c.achat ? t.livre_panier : t.paye_lot, {
      compagnie,
      contenu: contenuCargo(c.lignes),
      tx: nombre(c.net_tx),
    });
  }
  if (c.achat) {
    return remplir(t.livre, {
      compagnie,
      quantite: quantiteCourte(c.objet, c.quantite),
      objet: nomObjet(c.objet).toLowerCase(),
    });
  }
  return remplir(t.paye, {
    compagnie,
    quantite: nombre(c.quantite),
    objet: nomObjet(c.objet).toLowerCase(),
    tx: nombre(c.net_tx),
  });
}

export function lire(vue: VueBase, m: Message): Ligne {
  const q = m.quoi;
  const ligne = (
    source: string,
    ton: Ligne["ton"],
    texte: string,
    lien?: Ligne["lien"],
  ): Ligne => ({
    instant: m.instant,
    source: source.toUpperCase(),
    ton,
    texte,
    lien,
  });
  const carte = (flotte: number) => ({
    chemin: cheminVue("planete", { genre: "flotte", numero: flotte }),
    libelle: tj.carte,
  });
  const rapport = { chemin: cheminRapport(m.instant), libelle: tj.rapport };
  switch (q.type) {
    case "cargo":
      return ligne(
        nomCompagnie(q.commande.compagnie),
        "ok",
        texteCargo(q.commande),
        {
          chemin: cheminBatiment("entrepot"),
          libelle: tj.entrepot,
        },
      );
    case "flotte_arrivee":
      return ligne(
        nomFlotte(vue, q.flotte),
        "info",
        tj.arrivee,
        carte(q.flotte),
      );
    case "combat":
      return ligne(
        nomFlotte(vue, q.flotte),
        q.ruche_detruite ? "ok" : "alerte",
        q.ruche_detruite
          ? tj.ruche_detruite
          : q.flotte_detruite
            ? tj.flotte_detruite
            : tj.repli,
        rapport,
      );
    case "vague":
      return ligne(
        tj.perimetre,
        q.repoussee ? "ok" : "alerte",
        q.repoussee
          ? tj.vague_repoussee
          : remplir(tj.vague_passee, { pct: nombre(q.degats_pct, 1) }),
        rapport,
      );
    case "vague_arretee":
      return ligne(tj.perimetre, "ok", tj.vague_arretee);
    case "interception":
      return ligne(
        nomFlotte(vue, q.flotte),
        "alerte",
        remplir(tj.interception, { ville: nomVille(q.ville) }),
        {
          chemin: cheminFlotte(q.flotte),
          libelle: tj.flotte,
        },
      );
    case "equipage":
      return ligne(tj.equipage, "ok", textes.jeu.equipage.radio_arrivee, {
        chemin: cheminBatiment("quai"),
        libelle: tj.quai,
      });
    case "gisement":
      return ligne(
        nomObjet(q.equipier),
        "info",
        remplir(textes.jeu.equipage.radio_gisement, {
          roche: nomObjet(q.roche),
        }),
        {
          chemin: cheminBatiment("foreuse"),
          libelle: tj.mine,
        },
      );
    case "plein_automatique":
      // LePlein fait le plein de la Centrale (D644).
      return ligne(
        tj.quai,
        "info",
        remplir(textes.jeu.metropole.plein.radio, {
          quoi: `${quantiteCourte(q.objet, q.quantite)} · ${nomObjet(q.objet)}`,
        }),
      );
    case "saison": {
      // La saison change sur Teide (D632).
      const tp = textes.jeu.planete;
      const nom = (tp.saisons as Record<string, string>)[q.saison] ?? q.saison;
      return ligne(
        tj.saison,
        "info",
        remplir(tp.radio_saison, { saison: nom }),
        {
          chemin: cheminVue("planete", { genre: "base" }),
          libelle: tj.carte,
        },
      );
    }
    case "eclosion":
      // Un nid de l'Essaim a éclos (D639).
      return ligne(
        tj.saison,
        q.menace ? "alerte" : "info",
        remplir(
          q.menace
            ? textes.jeu.planete.radio_eclosion_proche
            : textes.jeu.planete.radio_eclosion,
          {
            position: coordonnees(q.point, 2),
          },
        ),
        { chemin: cheminVue("planete", { genre: "base" }), libelle: tj.carte },
      );
    case "inspection": {
      // Une inspection de la Capitale à l'arrivée en ville (D640).
      const saisi = Object.entries(q.saisi)
        .map(([o, n]) => `${nomObjet(o)} ${quantiteCourte(o, n ?? 0)}`)
        .join(", ");
      return saisi
        ? ligne(
            tj.saison,
            "alerte",
            remplir(textes.jeu.planete.radio_inspection, {
              n: q.flotte + 1,
              saisi,
              amende: q.amende_tx,
            }),
          )
        : ligne(
            tj.saison,
            "info",
            remplir(textes.jeu.planete.radio_inspection_ok, {
              n: q.flotte + 1,
            }),
          );
    }
    case "cadeau_offert":
      return ligne(
        tj.saison,
        "ok",
        remplir(textes.jeu.tiki_bar.radio_offert, {
          nom:
            textes.jeu.tiki_bar.cadeaux[q.cadeau as "fleurs"]?.nom ?? q.cadeau,
          colon: q.a,
        }),
      );
    case "cadeau_recu":
      return ligne(
        tj.saison,
        "ok",
        remplir(textes.jeu.tiki_bar.radio_recu, {
          nom:
            textes.jeu.tiki_bar.cadeaux[q.cadeau as "fleurs"]?.nom ?? q.cadeau,
          colon: q.de,
        }),
      );
    case "haut_fait": {
      // Un haut fait (D641).
      const fiches: Record<string, { nom: string }> =
        textes.jeu.dossier.hauts_faits;
      return ligne(
        tj.saison,
        "ok",
        remplir(textes.jeu.planete.radio_haut_fait, {
          nom: fiches[q.id]?.nom ?? q.id,
        }),
      );
    }
    case "camp_decouvert":
      // Un camp de marché noir découvert en passant (D638).
      return ligne(
        tj.saison,
        "info",
        remplir(textes.jeu.planete.radio_camp, {
          n: q.flotte + 1,
          position: coordonnees(q.point, 2),
        }),
        {
          chemin: cheminVue("planete", { genre: "base" }),
          libelle: tj.carte,
        },
      );
    case "camp_denonce":
      return ligne(
        tj.saison,
        "ok",
        remplir(textes.jeu.planete.radio_camp_denonce, { prime: q.prime_tx }),
      );
    case "amende":
      return ligne(
        tj.saison,
        "alerte",
        remplir(textes.jeu.planete.radio_amende, { amende: q.amende_tx }),
      );
    case "survivants":
      // Des survivants ramenés dans une Métropole (D636).
      return ligne(
        tj.saison,
        "ok",
        remplir(textes.jeu.planete.radio_survivants, {
          n: q.nombre,
          prime: q.prime_tx,
        }),
      );
    case "annonce": {
      // Un événement public (D636), annoncé par NNN avec ses coordonnées.
      const radio: Record<string, string> = textes.jeu.planete.radio_butins;
      const texte = remplir(radio[q.sorte] ?? radio.crash, {
        position: coordonnees(q.point, 2),
      });
      return ligne(
        tj.saison,
        q.sorte === "attaque" ? "alerte" : "info",
        texte,
        {
          chemin: cheminVue("planete", { genre: "base" }),
          libelle: tj.carte,
        },
      );
    }
    case "maree":
      // La mer monte ou descend sur Teide (D633).
      return ligne(
        tj.saison,
        "info",
        q.haute
          ? textes.jeu.planete.radio_maree_haute
          : textes.jeu.planete.radio_maree_basse,
        {
          chemin: cheminVue("planete", { genre: "base" }),
          libelle: tj.carte,
        },
      );
    case "point_interet": {
      const interets: Record<string, string> = textes.jeu.planete.interets;
      const texte = remplir(textes.jeu.equipage.radio_interet, {
        nom: (interets[q.sorte] ?? q.sorte).toLowerCase(),
        position: coordonnees(q.point, 2),
      });
      return ligne(nomObjet(q.equipier), "info", texte, carte(q.flotte));
    }
    case "danger_traverse": {
      // Une flotte arrivée après un danger (D615) : le temps perdu, l'état perdu par véhicule.
      const tp = textes.jeu.planete;
      const nom =
        (tp.dangers as Record<string, { nom: string }>)[q.sorte]?.nom ??
        q.sorte;
      const effets = [
        q.retard_s > 0
          ? remplir(tp.danger_retard, { temps: duree(q.retard_s) })
          : "",
        q.degats_pct > 0
          ? remplir(tp.danger_degats, { pct: nombre(q.degats_pct) })
          : "",
      ].filter(Boolean);
      return ligne(
        nomFlotte(vue, q.flotte),
        q.degats_pct > 0 ? "alerte" : "info",
        remplir(tp.radio_danger, { danger: nom, effets: effets.join(", ") }),
        carte(q.flotte),
      );
    }
  }
}
