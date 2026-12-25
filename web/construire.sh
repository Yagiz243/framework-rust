#!/bin/sh
# Compile les applications en WebAssembly et fabrique les pages de docs/
set -e
cd "$(dirname "$0")/.."
cargo build --release --target wasm32-unknown-unknown -p compteur -p taches -p boutique
mkdir -p docs
python3 - <<'P'
import base64, html
modele = open('web/modele.html').read()
for app, titre, page in [('compteur', 'Compteur en Rust', 'index'), ('taches', 'Mes tâches en Rust', 'taches'), ('boutique', 'Boutique en Rust', 'boutique')]:
    code = open(f'{app}/src/lib.rs').read().split('#[cfg(test)]')[0].strip()
    wasm = open(f'target/wasm32-unknown-unknown/release/{app}.wasm', 'rb').read()
    sortie = modele.replace('@@TITRE@@', titre).replace('@@APP@@', app).replace('@@CODE@@', html.escape(code))
    sortie = sortie.replace('@@WASM@@', base64.b64encode(wasm).decode())
    open(f'docs/{page}.html', 'w').write(sortie)
P
