# Recopie les documents du projet (dossier Fondation\docs, l'ORIGINAL) dans code\docs (la COPIE
# du dépôt). Sens unique : on ne modifie jamais code\docs à la main.
# À lancer avant un envoi quand les documents ont changé :
#   powershell -File outils\copier-docs.ps1
$ErrorActionPreference = 'Stop'
$code = Split-Path -Parent $PSScriptRoot
$source = Join-Path (Split-Path -Parent $code) 'docs'
$cible = Join-Path $code 'docs'
if (-not (Test-Path $source)) { throw "Dossier des documents introuvable : $source" }
New-Item -ItemType Directory -Force $cible | Out-Null
# Seulement les documents (.md) du premier niveau : pas la corbeille, pas les sous-dossiers.
Get-ChildItem $cible -Filter *.md -File | Remove-Item -Force
Get-ChildItem $source -Filter *.md -File | Copy-Item -Destination $cible
$entete = @"
# docs/ — COPIE

Ces fichiers sont une **copie** des documents du projet Fondation (dossier ``docs`` du projet,
hors dépôt). Ne pas les modifier ici : modifier l'original, puis relancer
``outils/copier-docs.ps1``.

Dernière copie : $(Get-Date -Format 'dd/MM/yyyy HH:mm').
"@
Set-Content -Path (Join-Path $cible 'LISEZMOI.md') -Value $entete -Encoding utf8
"{0} documents copiés vers {1}" -f (Get-ChildItem $cible -Filter *.md -File).Count, $cible
