# syntax=docker/dockerfile:1
#
# Image du jeu Fondation : UN programme (serveur + fichiers de l'interface), rien d'autre.
# Construite par GitHub Actions et publiée sur ghcr.io — le VPS ne compile jamais.
#
# Versions figées. Rust : la même que rust-toolchain.toml. wasm-bindgen : la même que
# crates/moteur-wasm/Cargo.toml.
ARG RUST_VERSION=1.100.1
ARG NODE_VERSION=24
ARG WASM_BINDGEN_VERSION=0.2.130
ARG CARGO_CHEF_VERSION=0.1.78

# --- Outils de construction (couche gardée en cache : ne se refait presque jamais) ---------
FROM rust:${RUST_VERSION}-bookworm AS outils
ARG WASM_BINDGEN_VERSION
ARG CARGO_CHEF_VERSION
RUN rustup target add wasm32-unknown-unknown \
 && cargo install --locked cargo-chef --version ${CARGO_CHEF_VERSION} \
 && cargo install --locked wasm-bindgen-cli --version ${WASM_BINDGEN_VERSION} \
 && rm -rf /usr/local/cargo/registry
WORKDIR /app

# --- Liste des bibliothèques (ne change que si Cargo.toml / Cargo.lock changent) ------------
FROM outils AS plan
COPY Cargo.toml Cargo.lock ./
COPY crates crates
RUN cargo chef prepare --recipe-path recette.json

# --- Compilation : serveur + moteur en WebAssembly ------------------------------------------
FROM outils AS construction
COPY --from=plan /app/recette.json recette.json
# Les bibliothèques d'abord : cette couche reste en cache tant qu'elles ne changent pas.
RUN cargo chef cook --release --locked --package serveur --recipe-path recette.json \
 && cargo chef cook --profile web --locked --package moteur-wasm --target wasm32-unknown-unknown --recipe-path recette.json
COPY Cargo.toml Cargo.lock ./
COPY crates crates
COPY donnees donnees
COPY migrations migrations
# D1900 : le moteur du navigateur a son profil, « web » : le plus léger (comme outils/moteur-wasm.sh).
RUN cargo build --profile web --locked --package moteur-wasm --target wasm32-unknown-unknown \
 && wasm-bindgen --target web --remove-name-section --remove-producers-section --out-dir /wasm \
      target/wasm32-unknown-unknown/web/moteur_wasm.wasm
# La version (empreinte du dépôt + date) est gravée dans le programme.
ARG FONDATION_VERSION=dev
ENV FONDATION_VERSION=${FONDATION_VERSION}
RUN cargo build --release --locked --package serveur

# --- Interface (Svelte) ---------------------------------------------------------------------
FROM node:${NODE_VERSION}-bookworm-slim AS interface
WORKDIR /app/client
COPY client/package.json client/package-lock.json ./
RUN npm ci --no-fund --no-audit
COPY client ./
COPY --from=construction /wasm ./src/moteur-wasm
RUN npm run build

# --- Image finale : minuscule, sans shell, utilisateur sans droits --------------------------
FROM gcr.io/distroless/cc-debian12:nonroot
WORKDIR /app
COPY --from=construction /app/target/release/fondation /app/fondation
COPY --from=interface /app/client/dist /app/client
ENV DOSSIER_CLIENT=/app/client \
    ADRESSE_ECOUTE=0.0.0.0:8080
EXPOSE 8080
# L'image n'a ni curl ni wget : le programme se contrôle lui-même.
HEALTHCHECK --interval=30s --timeout=5s --start-period=20s --retries=3 CMD ["/app/fondation", "sante"]
ENTRYPOINT ["/app/fondation"]
