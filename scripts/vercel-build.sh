#!/usr/bin/env bash
# Build Tiny Acres for Vercel. Runs on Vercel's Linux build image, which does
# not include Rust or Trunk by default. Only the release WASM bundle is needed.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

export CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}"
export RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}"
export PATH="$CARGO_HOME/bin:$PATH"

if ! command -v rustup >/dev/null 2>&1; then
  echo "==> Installing Rust via rustup"
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
    | sh -s -- -y --profile minimal --default-toolchain stable --no-modify-path
fi

if ! rustup show active-toolchain >/dev/null 2>&1; then
  echo "==> Selecting the stable Rust toolchain"
  rustup default stable
fi

echo "==> Ensuring the wasm32 target is installed"
rustup target add wasm32-unknown-unknown

if ! command -v trunk >/dev/null 2>&1; then
  echo "==> Installing Trunk from source"
  cargo install trunk --locked
fi

rustc --version
trunk --version

# Trunk downloads its matching wasm-bindgen and wasm-opt tools on first use and
# caches them (under $HOME/.cache/trunk on Linux), then applies the wasm-opt
# flags declared in index.html.
trunk build --release

test -f dist/index.html
echo "==> Tiny Acres built into dist/"
