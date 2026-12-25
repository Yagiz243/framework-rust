#!/bin/sh
# Compile les applications en WebAssembly et fabrique les pages de docs/
set -e
cd "$(dirname "$0")/.."
cargo build --release --target wasm32-unknown-unknown -p compteur -p taches -p boutique
python3 - <<'P'
import base64
modele = open('web/modele.html').read()
for app, titre, resume, page in [
    ('compteur', 'Compteur', 'Un compteur tout simple.', 'index'),
    ('taches', 'Mes tâches', 'Une liste de tâches avec des notes et des thèmes.', 'taches'),
    ('boutique', 'Wenze', 'Le marché frais, dans ta poche. Application de démonstration.', 'boutique'),
]:
    wasm = open(f'target/wasm32-unknown-unknown/release/{app}.wasm', 'rb').read()
    sortie = modele.replace('@@TITRE@@', titre).replace('@@RESUME@@', resume).replace('@@APP@@', app)
    sortie = sortie.replace('@@WASM@@', base64.b64encode(wasm).decode())
    open(f'docs/{page}.html', 'w').write(sortie)
P
