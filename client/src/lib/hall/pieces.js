// L'atelier des modèles du replay, qui retient en plus à quel morceau appartient chaque sommet : le Constructeur monte
// le vrai véhicule morceau par morceau.
import { Atelier as Base } from './atelier3d.js';
export * from './atelier3d.js';
export class Atelier extends Base {
  constructor() { super(); this.K = []; this.morceau = -1; this.fond = 0; }
  som(p, n, mat, use) { if (this.morceau < 0) this.morceau = 0; super.som(p, n, mat, use); this.K.push(this.morceau); }
  fini() { return { P: this.P, N: this.N, E: this.E, K: this.K, I: this.I, morceaux: this.morceau + 1 }; }
}
for (const f of ['solide', 'boite', 'profil', 'dalle', 'cyl', 'peau', 'coque', 'plaque', 'aile', 'anneau', 'chenille', 'pieces', 'garnit']) {
  const d = Base.prototype[f];
  Atelier.prototype[f] = function (...a) { if (!this.fond) this.morceau++; this.fond++; try { return d.apply(this, a); } finally { this.fond--; } };
}
