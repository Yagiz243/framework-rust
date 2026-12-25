#!/bin/sh
# Compile le compteur en WebAssembly et fabrique docs/index.html
set -e
cd "$(dirname "$0")/.."
cargo build --release --target wasm32-unknown-unknown -p compteur
mkdir -p docs
python3 - <<'P'
import base64, html
code = open('compteur/src/lib.rs').read().split('#[cfg(test)]')[0].strip()
wasm = base64.b64encode(open('target/wasm32-unknown-unknown/release/compteur.wasm','rb').read()).decode()
page = open('web/modele.html').read().replace('@@CODE@@', html.escape(code)).replace('@@WASM@@', wasm)
open('docs/index.html','w').write(page)
P
