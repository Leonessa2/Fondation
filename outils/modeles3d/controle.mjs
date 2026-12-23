// Contrôle des modèles dessinés par le code (ouvrages, villes, véhicules, Marine) : aucun point invalide, taille et poids affichés.
// Un seul point invalide suffit à faire disparaître un modèle entier de l'écran, sans message. Usage : node outils/modeles3d/controle.mjs
const C = new URL('../../client/public/combat/', import.meta.url); let mal = 0;
for (const f of ['colonie', 'infras', 'villes', 'vehicules', 'marine', 'missiles']) for (const [n, faire] of Object.entries(await import(new URL(`cinema-${f}.js`, C)))) {
  if (typeof faire !== 'function') continue; let r; try { r = faire(n === 'colonie' ? 1 : 3); } catch (e) { console.log(`${f}.${n} : ne se construit pas sans argument (${e.message})`); continue; }
  const L = r && Object.entries(r).map(([k, v]) => [k, typeof v === 'number' ? [v] : v]).filter(([, v]) => v?.BYTES_PER_ELEMENT || (Array.isArray(v) && typeof v[0] === 'number')); if (!L?.length) continue;
  const faux = L.filter(([, v]) => v.some((x) => !Number.isFinite(x))).map(([k]) => k); if (faux.length) mal++;
  console.log(`${f}.${n}`.padEnd(26), L.map(([k, v]) => `${k} ${v.length}`).join(', '), faux.length ? `INVALIDE : ${faux.join(', ')}` : 'ok');
}
process.exit(mal ? 1 : 0);
