#!/usr/bin/env bash
# Shrinks the web build's WebAssembly with binaryen's wasm-opt (-Oz, no debug sections).
#
#   scripts/optimize-wasm.sh target/dx/theo-manager/release/web/public
#
# `dx build --release` is meant to do this, but its step does not run (the 0.0.10 release shipped
# the file unoptimised, with its debug sections), so the workflows run it themselves. The binaryen
# version is the one dx 0.7 pins. The file keeps its name: the app's other files point to it.
set -euo pipefail

public="${1:?usage: optimize-wasm.sh <web public folder>}"
version="${BINARYEN_VERSION:-129}"
tools="${RUNNER_TEMP:-${TMPDIR:-/tmp}}/binaryen-$version"

case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) platform=x86_64-linux ;;
  Linux-aarch64) platform=aarch64-linux ;;
  Darwin-arm64) platform=arm64-macos ;;
  Darwin-x86_64) platform=x86_64-macos ;;
  MINGW*|MSYS*|CYGWIN*) platform=x86_64-windows ;;
  *) echo "No binaryen build for $(uname -s)-$(uname -m)"; exit 1 ;;
esac

wasm_opt="$tools/binaryen-version_$version/bin/wasm-opt"
if [[ ! -x "$wasm_opt" && ! -x "$wasm_opt.exe" ]]; then
  mkdir -p "$tools"
  curl -fsSL "https://github.com/WebAssembly/binaryen/releases/download/version_$version/binaryen-version_$version-$platform.tar.gz" \
    | tar -xz -C "$tools"
fi
[[ -x "$wasm_opt.exe" ]] && wasm_opt="$wasm_opt.exe"

shopt -s nullglob
files=("$public"/assets/*.wasm "$public"/wasm/*.wasm)
[[ ${#files[@]} -gt 0 ]] || { echo "No .wasm in $public"; exit 1; }
for wasm in "${files[@]}"; do
  before=$(wc -c < "$wasm")
  "$wasm_opt" "$wasm" -Oz --strip-debug --strip-producers \
    --enable-reference-types --enable-bulk-memory --enable-mutable-globals \
    --enable-nontrapping-float-to-int --enable-sign-ext \
    -o "$wasm.opt"
  mv "$wasm.opt" "$wasm"
  echo "$(basename "$wasm"): $before -> $(wc -c < "$wasm") bytes"
done
