// Mise en forme des nombres, des poids et des durées (à la française).

const entier = new Intl.NumberFormat('fr-FR', { maximumFractionDigits: 0 });
const decimale = new Intl.NumberFormat('fr-FR', { minimumFractionDigits: 1, maximumFractionDigits: 1 });

export function nombre(valeur: number, decimales = 0): string {
  if (!Number.isFinite(valeur)) return '—';
  // Arrondi fait ici pour ne jamais afficher « -0 ».
  const facteur = decimales === 0 ? 1 : 10;
  const arrondi = Math.round(valeur * facteur) / facteur || 0;
  return decimales === 0 ? entier.format(arrondi) : decimale.format(arrondi);
}

/** « 350 kg », « 2,4 t », « 86 t ». */
export function poids(kg: number): string {
  if (!Number.isFinite(kg)) return '—';
  const absolu = Math.abs(kg);
  if (absolu >= 1000) return `${nombre(kg / 1000, absolu >= 100_000 ? 0 : 1)} t`;
  return `${nombre(kg, absolu < 10 && kg % 1 !== 0 ? 1 : 0)} kg`;
}

/** « 39 MW », « 2,5 MW ». */
export function mw(valeur: number): string {
  return `${nombre(valeur, Math.abs(valeur) < 10 && valeur % 1 !== 0 ? 1 : 0)} MW`;
}

/** Un taux en pour mille, en pour cent : 5 → « 0,5 », 10 → « 1 ». */
export function pourMille(pm: number): string {
  return nombre(pm / 10, pm % 10 === 0 ? 0 : 1);
}

export function pourcent(part: number): string {
  return `${nombre(part)} %`;
}

/** Durée lisible : « 45 s », « 17 min », « 1 h 14 », « 3 j 2 h ». */
export function duree(secondes: number): string {
  if (!Number.isFinite(secondes)) return '∞';
  if (secondes < 60) return `${Math.max(0, Math.round(secondes))} s`;
  const minutes = Math.round(secondes / 60);
  if (minutes < 60) return `${minutes} min`;
  const heures = Math.floor(minutes / 60);
  if (heures < 48) {
    const reste = minutes % 60;
    return reste === 0 ? `${heures} h` : `${heures} h ${String(reste).padStart(2, '0')}`;
  }
  const jours = Math.floor(heures / 24);
  return `${jours} j ${heures % 24} h`;
}

/** D831 : secondes de jeu par seconde réelle (7 jours réels = 90 jours de jeu, comme calendrier.rs). */
export const JEU_PAR_REEL = 90 / 7;

/** Une durée réelle, dite en temps de jeu (D831) : « 26 min » pour 2 min réelles. */
export function dureeJeu(secondesReelles: number): string {
  return duree(secondesReelles * JEU_PAR_REEL);
}

/** Une durée réelle dite en temps de jeu, avec le temps réel à côté (D831, D832) : « 3 j 5 h (6 h réelles) ». */
export function dureeJeuReel(secondesReelles: number): string {
  const reel = duree(secondesReelles);
  return `${dureeJeu(secondesReelles)} (${reel} ${/^[01] \S+$/.test(reel) ? 'réelle' : 'réelles'})`;
}

/** Compte à rebours précis : « 0:42 », « 12:05 », « 1:02:09 ». */
export function rebours(secondes: number): string {
  const s = Math.max(0, Math.ceil(secondes));
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const reste = String(s % 60).padStart(2, '0');
  return h > 0 ? `${h}:${String(m).padStart(2, '0')}:${reste}` : `${m}:${reste}`;
}

/** Débit signé par heure : « +12 kg/h », « −3,5 kg/h ». */
export function debit(parHeure: number, unite: string): string {
  const signe = parHeure > 0 ? '+' : parHeure < 0 ? '−' : '';
  const absolu = Math.abs(parHeure);
  return `${signe}${nombre(absolu, absolu < 10 && absolu % 1 !== 0 ? 1 : 0)} ${unite}/h`;
}

/** Remplit les trous d'une phrase de textes/fr.json : « Niveau {n} » + { n: 3 } → « Niveau 3 ». */
const tauxFin = new Intl.NumberFormat('fr-FR', { maximumFractionDigits: 3 });
const tauxGros = new Intl.NumberFormat('fr-FR', { maximumFractionDigits: 2 });

/** Un prix unitaire (TX par kg ou par unité) : 3 décimales sous 1 TX, pour qu'un cours du jour se voie
 * même sur le charbon (D582), 2 au-dessus. */
export function taux(valeur: number): string {
  return (Math.abs(valeur) < 1 ? tauxFin : tauxGros).format(valeur);
}

const tauxFinFixe = new Intl.NumberFormat('fr-FR', { minimumFractionDigits: 3, maximumFractionDigits: 3 });
const tauxGrosFixe = new Intl.NumberFormat('fr-FR', { minimumFractionDigits: 2, maximumFractionDigits: 2 });

/** Comme `taux`, mais avec toutes ses décimales (« 7,50 ») : pour aligner une colonne de prix. */
export function tauxFixe(valeur: number): string {
  return (Math.abs(valeur) < 1 ? tauxFinFixe : tauxGrosFixe).format(valeur);
}

/** « 1 véhicule(s) » → « 1 véhicule », « 3 escouade(s) morte(s) » → « 3 escouades mortes » : chaque « (s) » suit le dernier
 *  nombre écrit avant lui. */
function accorder(texte: string): string {
  if (!texte.includes('(s)')) return texte;
  let plusieurs = true;
  return texte.replace(/\d[\d\u00a0\u202f]*(?:,\d+)?|\(s\)/g, (bout) => {
    if (bout === '(s)') return plusieurs ? 's' : '';
    plusieurs = Number(bout.replace(/[\u00a0\u202f]/g, '').replace(',', '.')) >= 2;
    return bout;
  });
}

const VOYELLE = /^[aeiouyàâéèêëîïôöûü]/i;
export function remplir(phrase: string, valeurs: Record<string, string | number>): string {
  // D1452 : « de {nom} » s'élide devant une voyelle : « d’Aliare », « d’Ilsa ».
  const plein = phrase.replace(/\b([Dd])e \{(\w+)\}|\{(\w+)\}/g, (trou, d: string | undefined, apresDe: string, seule: string) => {
    const cle = d === undefined ? seule : apresDe;
    if (!(cle in valeurs)) return trou;
    const valeur = String(valeurs[cle]);
    return d === undefined ? valeur : VOYELLE.test(valeur) ? `${d}’${valeur}` : `${d}e ${valeur}`;
  });
  // « 1 point d'état », « 0,4 point » : le pluriel commence à deux.
  return accorder(plein).replace(/(?<![\d,.])([01](?:,\d+)?)([ \u00a0\u202f])points\b/g, '$1$2point');
}

/** « 1 point », « 1,6 point », « 2 points » : le pluriel commence à deux. */
export function points(n: number, decimales = 1): string {
  return `${nombre(n, decimales)} ${Math.abs(n) >= 2 ? 'points' : 'point'}`;
}

/** « de Teide », « d’Aliare » : la préposition devant un nom propre. */
export function de(nom: string): string {
  return VOYELLE.test(nom) ? `d’${nom}` : `de ${nom}`;
}
