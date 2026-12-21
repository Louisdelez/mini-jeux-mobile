#!/usr/bin/env bash
# Compile un mini-jeu en WebAssembly et prépare sa PWA.
# Usage : ./build.sh [nom-du-jeu]   (défaut : tri-potions)
set -euo pipefail
cd "$(dirname "$0")"

JEU="${1:-tri-potions}"
CRATE="${JEU//-/_}"
WEB="jeux/$JEU/web"

cargo build --release --target wasm32-unknown-unknown -p "$JEU"
wasm-bindgen --target web --no-typescript --out-dir "$WEB/pkg" \
  "target/wasm32-unknown-unknown/release/$CRATE.wasm"

if command -v wasm-opt >/dev/null 2>&1; then
  wasm-opt -O3 --enable-bulk-memory --enable-nontrapping-float-to-int \
    "$WEB/pkg/${CRATE}_bg.wasm" -o "$WEB/pkg/${CRATE}_bg.wasm"
fi

# Nouvelle version du cache hors ligne → les PWA installées se mettent à jour.
VERSION="$(date +%Y%m%d-%H%M%S)"
perl -pi -e "s/^const VERSION = '[^']*';/const VERSION = '$VERSION';/" "$WEB/sw.js"

echo "✓ $JEU compilé ($(du -h "$WEB/pkg/${CRATE}_bg.wasm" | cut -f1)) — version $VERSION"
echo "  Lancer : ./serve.sh $JEU"
