// Le registre d'un étage : ce que ses cubes contiennent, ce qui est déjà remonté, ce qui reste dû. Lui seul crédite une ressource.
// Dans le jeu, le serveur le tiendra : le navigateur demande, le registre accepte ou refuse. Remonté + reste = total, toujours.
import { MINERAIS } from './regles.js';
/** Un cube de roche brute ; les minerais gardent leur numéro (1 à 5). */
export const ROC = 7;
/** Ce qu'une foreuse de force 1 peut arracher au mieux : trois cubes de tuf toutes les demi-secondes. Un cinquième de marge, et vingt cubes. */
const CADENCE = 6 * 1.2, MARGE = 20;
const vide = () => ({ cubes: 0, roche: 0, minerais: {} });
const compter = (o, c) => { o.cubes++; if (c === ROC) o.roche++; else { const k = MINERAIS[c].id; o.minerais[k] = (o.minerais[k] ?? 0) + 1; } return o; };
export class Registre {
  /** cases : le contenu de chaque case (0 : rien). caisses : le matériel perdu dans les cavernes. */
  constructor(e, cases, caisses = []) { this.e = e; this.cases = Uint8Array.from(cases); this.caisses = caisses.map((don) => ({ don, du: true })); this.total = vide(); for (const c of this.cases) if (c) compter(this.total, c); this.pris = vide(); this.permis = MARGE; this.solde = false; }
  /** Une remontée : les cubes et les caisses à bord. Refusée en bloc au moindre doute ; ce qui est refusé reste dû.
   *  place : ce que le mécha peut porter. fore : la force de sa foreuse. secondes : le temps passé aux commandes depuis la dernière remontée. */
  remonter({ cubes, caisses = [] }, { place, fore, secondes }) {
    if (this.solde) return { refus: 'étage déjà soldé' }; this.permis += CADENCE * fore * secondes; if (cubes.length > place) return { refus: 'plus que la soute' }; if (this.pris.cubes + cubes.length > this.permis) return { refus: 'plus vite que la foreuse' };
    const vus = new Set(); for (const i of cubes) { if (!Number.isInteger(i) || !this.cases[i]) return { refus: 'cube vide ou déjà remonté' }; if (vus.has(i)) return { refus: 'cube compté deux fois' }; vus.add(i); } const vk = new Set(); for (const k of caisses) { if (!this.caisses[k]?.du || vk.has(k)) return { refus: 'caisse déjà remontée' }; vk.add(k); }
    const lot = vide(); for (const i of cubes) { compter(lot, this.cases[i]); compter(this.pris, this.cases[i]); this.cases[i] = 0; } lot.caisses = caisses.map((k) => { this.caisses[k].du = false; return this.caisses[k].don; }); return { lot };
  }
  /** Ce qui sera donné à la fin du chantier si personne ne creuse plus. */
  reste() { const r = vide(); for (const c of this.cases) if (c) compter(r, c); r.caisses = this.caisses.filter((k) => k.du).map((k) => k.don); return r; }
  /** La fin du chantier : tout ce qui restait, en une fois. Ensuite, plus rien ne sort de cet étage. */
  solder() { if (this.solde) return null; const r = this.reste(); this.cases.fill(0); for (const k of this.caisses) k.du = false; this.solde = true; return r; }
  garder() { return { e: this.e, c: Array.from(this.cases).join(''), k: this.caisses, t: this.total, p: this.pris, d: this.permis, s: this.solde }; }
  static reprendre(o) { if (!o) return null; const r = new Registre(o.e, [...o.c].map(Number)); r.caisses = o.k; r.total = o.t; r.pris = o.p; r.permis = o.d; r.solde = o.s; return r; }
}
