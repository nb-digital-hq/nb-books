#!/usr/bin/env bash
# Empaqueta NB Books para Linux dentro de un Ubuntu 22.04: los paquetes que se publican.
#
# Por qué en un contenedor: lo compilado en una distribución de actualización continua
# exige su glibc (2.43) y no arranca en Ubuntu 24.04 (2.39) ni en Debian 13 (2.41). Se
# compila en la distribución más antigua que se soporta, y lo compilado ahí corre en todo
# lo posterior. `procedencia.mjs` rechaza un paquete que pida más.
#
# Uso: pnpm empaquetar:publicacion        (necesita podman)
# Deja el .deb, el .rpm, la AppImage y el .tar.gz en
# src-tauri/target/ubuntu-22.04/release/bundle/.
set -euo pipefail

RAIZ="$(cd "$(dirname "$0")/.." && pwd)"
IMAGEN="docker.io/library/ubuntu:22.04"
mkdir -p "$RAIZ/src-tauri/target/ubuntu-22.04"

# `target` y `node_modules` van aparte de los del equipo: los programas auxiliares que
# compila cada sistema no arrancan en el otro.
podman run --rm \
  --memory 8g \
  -v "$RAIZ":/repo:Z \
  -v "$RAIZ/src-tauri/target/ubuntu-22.04":/repo/src-tauri/target:Z \
  -v nb-books-node:/repo/node_modules \
  -v nb-books-cargo:/root/.cargo \
  -v nb-books-rustup:/root/.rustup \
  -v nb-books-tauri:/root/.cache/tauri \
  -w /repo \
  -e DEBIAN_FRONTEND=noninteractive \
  -e APPIMAGE_EXTRACT_AND_RUN=1 \
  -e CI=true \
  "$IMAGEN" bash -euo pipefail -c '
    apt-get update -qq
    apt-get install -y -qq curl ca-certificates git build-essential cmake pkg-config file xz-utils \
      desktop-file-utils xdg-utils patchelf libwebkit2gtk-4.1-dev libayatana-appindicator3-dev \
      librsvg2-dev libssl-dev gstreamer1.0-plugins-base gstreamer1.0-plugins-good \
      gstreamer1.0-alsa gstreamer1.0-pulseaudio >/dev/null
    curl -fsSL https://deb.nodesource.com/setup_22.x | bash - >/dev/null
    apt-get install -y -qq nodejs >/dev/null
    corepack enable
    export PATH=/root/.cargo/bin:$PATH
    command -v cargo >/dev/null || curl -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain none >/dev/null
    git config --global --add safe.directory /repo
    pnpm install --frozen-lockfile >/dev/null
    # Antes de compilar: si falta un complemento de sonido, se sabe en segundos.
    node scripts/preparar-gstreamer.mjs
    node scripts/empaquetar-linux.mjs
  '
