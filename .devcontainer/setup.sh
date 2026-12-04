#!/usr/bin/env bash
# Installs the tools of the development container (run once by devcontainer.json).
set -euo pipefail

# Desktop renderer libraries (for `cargo check --features desktop` and the workspace clippy),
# and Chromium for the browser tests.
sudo apt-get update -y
sudo apt-get install -y --no-install-recommends \
  libwebkit2gtk-4.1-dev libxdo-dev libglib2.0-dev libayatana-appindicator3-dev librsvg2-dev \
  chromium python3

# The Rust version of rust-toolchain.toml, with clippy and the WebAssembly target.
rustup show active-toolchain || rustup toolchain install
rustup target add wasm32-unknown-unknown

# Prebuilt tools (much faster than compiling them).
curl -L --proto '=https' --tlsv1.2 -sSf https://raw.githubusercontent.com/cargo-bins/cargo-binstall/main/install-from-binstall-release.sh | bash
cargo binstall -y --force "dioxus-cli@0.7.10" cargo-deny

echo
echo "Ready. Try:"
echo "  cd theo-app && dx serve --platform web --release --addr 0.0.0.0 --port 8080"
echo "  cargo test --workspace"
