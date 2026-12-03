#!/bin/sh
# Atelier local SANS installer Rust sur le PC : deux conteneurs Docker.
#   fondation-dev : Rust (version de rust-toolchain.toml), le dépôt monté sur /code
#   fondation-pg  : PostgreSQL de test (base jetable, mot de passe sans valeur)
# À lancer depuis Git Bash, Docker Desktop démarré :   sh outils/atelier.sh
# Ensuite, par exemple :
#   docker exec fondation-dev sh -c "cargo fmt --all && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace"
#   docker exec fondation-dev sh outils/moteur-wasm.sh
set -eu
export MSYS_NO_PATHCONV=1
cd "$(dirname "$0")/.."
if command -v cygpath >/dev/null 2>&1; then DEPOT="$(cygpath -w "$PWD")"; else DEPOT="$PWD"; fi
RUST="$(sed -n 's/^channel *= *"\(.*\)"/\1/p' rust-toolchain.toml)"
WASM_BINDGEN="$(sed -n 's/^wasm-bindgen *= *"=\(.*\)"/\1/p' crates/moteur-wasm/Cargo.toml)"

docker network inspect fondation-net >/dev/null 2>&1 || docker network create fondation-net >/dev/null
docker rm -f fondation-dev fondation-pg >/dev/null 2>&1 || true
docker run -d --name fondation-pg --network fondation-net \
  -e POSTGRES_PASSWORD=essai -e POSTGRES_DB=fondation postgres:16-alpine >/dev/null
docker run -d --name fondation-dev --network fondation-net \
  -v "${DEPOT}:/code" -v fondation-cargo:/usr/local/cargo/registry \
  -v fondation-rustup:/usr/local/rustup -v fondation-cible:/cible \
  -e CARGO_TARGET_DIR=/cible \
  -e DATABASE_URL=postgres://postgres:essai@fondation-pg:5432/fondation \
  -w /code "rust:${RUST}-bookworm" sleep infinity >/dev/null
docker exec fondation-dev sh -c "cargo install --locked wasm-bindgen-cli --version ${WASM_BINDGEN} 2>&1 | tail -n 1"
echo "Atelier prêt : conteneurs fondation-dev (Rust ${RUST}) et fondation-pg."
