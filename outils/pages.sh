#!/bin/sh
# Refait les pages de docs/ avec l'outil p-rust de ce dépôt.
set -e
cd "$(dirname "$0")/.."
racine=$(pwd)
cargo build --quiet --package p-rust-cli
for paire in compteur:index taches:taches boutique:wenze telephone:telephone formulaire:formulaire vitrine:vitrine; do
    app="${paire%%:*}"
    (cd "exemples/$app" && "$racine/target/debug/p-rust" build web)
    cp "target/p-rust/web/$app/index.html" "docs/${paire##*:}.html"
    cp target/p-rust/web/"$app"/fonts/* docs/fonts/
done
# Palabre : son serveur donne lui-même cette page.
(cd exemples/discussion/app && "$racine/target/debug/p-rust" build web)
mkdir -p docs/palabre && cp -R target/p-rust/web/discussion/. docs/palabre/
