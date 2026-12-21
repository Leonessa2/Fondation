// D1457 : planches des unités du replay de combat (outils/unites-replay.html), rendues d'avance par Edge sans fenêtre.
// Une planche par type : une rangée par orientation, puis les images de marche, de pose (tir, souffle) et le corps à terre.
// usage : node outils/unites-replay.mjs [gru cra …]      essai : node outils/unites-replay.mjs essai <sortie> <type> <case> <images>
import { execFile } from 'node:child_process';
import { mkdtempSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, dirname } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
const ICI = dirname(fileURLToPath(import.meta.url));
const EDGE = 'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe';
const PAGE = pathToFileURL(join(ICI, 'unites-replay.html')).href;
// yaw : 0 = vers la droite (assaillant), 180 = vers la gauche (défenseur) ; deux angles par camp pour casser l'alignement.
export const PLANCHES = {
  gru: { cell: 160, marche: 8, pose: 5, yaw: '-16,14,196,166' }, cra: { cell: 208, marche: 8, pose: 5, yaw: '-16,14,196,166' }, beh: { cell: 288, marche: 8, pose: 5, yaw: '-14,12,194,168' },
  tank: { cell: 256, marche: 2, pose: 4, yaw: '-14,12,194,168' }, inf: { cell: 112, marche: 8, pose: 4, yaw: '-14,14,194,166' },
  aig: { cell: 160, marche: 0, pose: 6, yaw: '180' }, spo: { cell: 160, marche: 0, pose: 6, yaw: '180' }, ruche: { cell: 640, marche: 0, pose: 1, yaw: '180' },
};
const rendre = (h) => new Promise((ok, non) => {
  const profil = mkdtempSync(join(tmpdir(), 'unites-'));
  execFile(EDGE, ['--headless=new', '--ignore-gpu-blocklist', '--use-angle=vulkan', `--user-data-dir=${profil}`, '--virtual-time-budget=800000', '--dump-dom', PAGE + '#' + h],
    { encoding: 'utf8', maxBuffer: 1 << 29, timeout: 600000 }, (e, html) => { try { rmSync(profil, { recursive: true, force: true }); } catch {}
      if (e) return non(e); const m = html.replace(/<script[\s\S]*?<\/script>/g, '').match(/(RESULTAT|ERREUR)([\s\S]*?)#FIN#/); if (!m || m[1] === 'ERREUR') return non(Error(m ? m[2] : 'aucun résultat')); ok(JSON.parse(m[2].replace(/&quot;/g, '"').replace(/&amp;/g, '&'))); });
});
const [a, ...r] = process.argv.slice(2);
if (a === 'essai') { const [f, t, c, seul, yaw] = r, P = PLANCHES[t], o = await rendre(`type=${t}&cell=${c}&marche=${P.marche}&pose=${P.pose}&yaw=${yaw || P.yaw.split(',')[0]}&seul=${seul}&q=.95`); writeFileSync(f, Buffer.from(o.img.split(',')[1], 'base64')); console.log(t, o.n, 'formes'); }
else for (const t of a ? [a, ...r] : Object.keys(PLANCHES)) { const P = PLANCHES[t], o = await rendre(`type=${t}&` + Object.entries(P).map(([k, v]) => k + '=' + v).join('&')), b = Buffer.from(o.img.split(',')[1], 'base64'); writeFileSync(join(ICI, `../client/public/combat/unite_${t}.webp`), b); console.log(t, o.n, 'formes', (b.length / 1024).toFixed(0) + ' Ko'); }
