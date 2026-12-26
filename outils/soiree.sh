#!/bin/bash
# Lancé par outils/soiree.ps1 dans le conteneur `simulation-dev` : soiree.sh <heures> [profils.toml]
# Compile, démarre le vrai serveur sur une base neuve (heure du banc), puis fait jouer les joueurs automatiques.
set -e
cd /code
export CARGO_TARGET_DIR=/cible HEURE_FICHIER=/cible/banc/heure
mkdir -p /cible/banc
rm -f /cible/soiree-vraie/vrai.json
gcc -shared -fPIC -O2 -o /cible/heure.so.neuf crates/simulateur/heure.c -ldl && mv /cible/heure.so.neuf /cible/heure.so
cargo build --release -p simulateur
cargo build --release -p serveur --example banc_soiree
BANC_BASE=postgres://postgres:essai@127.0.0.1:5432/banc LD_PRELOAD=/cible/heure.so \
  /cible/release/examples/banc_soiree > /cible/banc/serveur.log 2>&1 &
serveur=$!
trap 'kill $serveur 2>/dev/null' EXIT
for _ in $(seq 60); do (echo > /dev/tcp/127.0.0.1/8099) 2>/dev/null && break; sleep 0.5; done
/cible/release/simuler --soiree "$1" --vrai --sortie /cible/soiree-vraie ${2:+--profils "$2"}
echo "Erreurs du serveur : $(grep -c ERROR /cible/banc/serveur.log || true)"
