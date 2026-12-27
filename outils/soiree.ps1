# 40 joueurs automatiques sur le VRAI serveur, en local, sans IA (tout est calcule par le processeur).
#   powershell -ExecutionPolicy Bypass -File outils\soiree.ps1            (4 heures de jeu)
#   powershell -ExecutionPolicy Bypass -File outils\soiree.ps1 -Heures 12
# Il faut Docker et Node. Rien ne touche le site ni ses donnees : la base est jetable, en memoire.
# Autres joueurs, ou davantage : copier crates/simulateur/soiree.toml dans le depot, puis -Profils /code/crates/simulateur/ma-copie.toml
param([double]$Heures = 4, [string]$Profils = '')
$code = (Resolve-Path "$PSScriptRoot\..").Path
$h = $Heures.ToString([Globalization.CultureInfo]::InvariantCulture)
if (-not (docker ps -aq -f 'name=^simulation-dev$')) {
  docker run -d --name simulation-dev -v "${code}:/code" -v simulation-cible:/cible -v fondation-cargo:/usr/local/cargo/registry -v fondation-rustup:/usr/local/rustup rust:1.100.1-bookworm sleep infinity | Out-Null
}
docker start simulation-dev | Out-Null
# L'heure de depart (26 decembre 2026, 20 h a Paris), avant que PostgreSQL ne la lise.
docker exec simulation-dev bash -c 'mkdir -p /cible/banc; [ -f /cible/heure.so ] || gcc -shared -fPIC -O2 -o /cible/heure.so /code/crates/simulateur/heure.c -ldl; perl -e "print pack(q(q<q<), 1798311600*1000000, 0)" | dd of=/cible/banc/heure status=none'
if (docker ps -aq -f 'name=^simulation-pg$') { docker rm -f simulation-pg | Out-Null }
docker run -d --name simulation-pg --network container:simulation-dev -v simulation-cible:/cible:ro -e POSTGRES_PASSWORD=essai -e POSTGRES_DB=banc -e LD_PRELOAD=/cible/heure.so -e HEURE_FICHIER=/cible/banc/heure --tmpfs /var/lib/postgresql/data postgres:16 -c fsync=off -c synchronous_commit=off -c full_page_writes=off | Out-Null
do { Start-Sleep 1; docker exec simulation-pg psql -h 127.0.0.1 -U postgres banc -Atc 'select 1' 2>$null | Out-Null } until ($LASTEXITCODE -eq 0)
if ($Profils) { docker exec simulation-dev bash /code/outils/soiree.sh $h $Profils } else { docker exec simulation-dev bash /code/outils/soiree.sh $h }
$sortie = Join-Path $env:TEMP 'fondation-soiree.json'
if (Test-Path $sortie) { Remove-Item $sortie }
docker cp simulation-dev:/cible/soiree-vraie/vrai.json $sortie | Out-Null
if (Test-Path $sortie) { node "$PSScriptRoot\soiree-lire.mjs" $sortie } else { Write-Host "La partie n a pas abouti : voir les messages ci-dessus." }
docker rm -f simulation-pg | Out-Null
docker stop -t 1 simulation-dev | Out-Null
