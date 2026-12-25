# Framework mobile en Rust (étape 1)

- `ui/` : le framework (composants, messages, description de l'écran en JSON)
- `compteur/` : l'application d'exemple
- `web/` : l’afficheur web (modèle et script de construction)
- `docs/` : la page construite, mise en ligne par GitHub Pages

Tests : `cargo test`

Page web : `rustup target add wasm32-unknown-unknown`, puis `sh web/construire.sh`

Suite : un afficheur Android avec Jetpack Compose, qui utilisera les mêmes
fonctions `ui_ptr`, `ui_len` et `ui_click` à travers JNI.
