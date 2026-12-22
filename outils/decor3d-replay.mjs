// D1457 : sols du replay de combat, tirés de la vraie carte de chaque planète (moteur de rendu des cartes K421, carte graphique).
// Les cartes ne sont que LUES (dossiers montés en lecture seule) ; le travail se fait dans un dossier temporaire.
// usage, depuis code/ : node outils/decor3d-replay.mjs [teide-ete teide-essaim aliare celean]      ~2 minutes par lieu
import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync, mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
const ICI = dirname(fileURLToPath(import.meta.url)), CARTE = join(ICI, '../../maquettes/outils/carte'), SORTIE = join(ICI, '../client/public/combat');
// [planète, saison, x, y] : centre du combat sur la carte, en unités.
const LIEUX = { 'teide-ete': ['teide', 'ete', 1785, 2534], 'teide-essaim': ['teide', 'hiver', 3498, 797], aliare: ['aliare', 'ete', 898, 628], celean: ['celean', 'ete', 1746, 1257] };
const ids = process.argv.length > 2 ? process.argv.slice(2) : Object.keys(LIEUX), t = mkdtempSync(join(tmpdir(), 'decor3d-'));
const docker = (...a) => execFileSync('docker', ['run', '--rm', ...a], { stdio: 'inherit' });
try {
  mkdirSync(join(t, 'cache')); for (const f of ['decor3d-lieu.py', 'decor3d-emballe.py']) copyFileSync(join(ICI, f), join(t, f));
  for (const id of ids) { if (!LIEUX[id]) throw Error('lieu inconnu : ' + id); const [p, s, x, y] = LIEUX[id];
    docker('--gpus', 'all', '-e', 'CUPY_CACHE_DIR=/s/cache', '-e', 'GPU_MEM_GO=5', '-e', 'PYTHONDONTWRITEBYTECODE=1', '-e', 'PLANET=' + p, '-e', 'PYTHONPATH=/v3', '-v', join(CARTE, 'v3') + ':/v3:ro', '-v', join(CARTE, 'd327') + ':/d:ro',
      '-v', join(CARTE, 'd327/rendu') + ':/r:ro', '-v', t + ':/s', '-w', '/r/travail/riv/cible16/mix/' + p, 'fondation-cartes-gpu', 'python', '-u', '/s/decor3d-lieu.py', id, s, String(x), String(y)); }
  docker('-v', t + ':/s:ro', '-v', SORTIE + ':/o', '--entrypoint', 'python3', 'fondation-cartes-rendu', '/s/decor3d-emballe.py', ...ids);
} finally { rmSync(t, { recursive: true, force: true }); }
