# Framework mobile en Rust (étape 3)

- `ui/` : le framework (composants, messages, description de l'écran en JSON)
- `compteur/` et `taches/` : les applications d’exemple
- `web/` : l’afficheur web (modèle et script de construction)
- `docs/` : la page construite, mise en ligne par GitHub Pages

Tests : `cargo test`

Page web : `rustup target add wasm32-unknown-unknown`, puis `sh web/construire.sh`

Suite : un afficheur Android avec Jetpack Compose, qui utilisera les mêmes
fonctions `ui_ptr`, `ui_len`, `ui_click`, `ui_input_buffer`, `ui_input`, `ui_saved_ptr`, `ui_saved_len` et `ui_load` à travers JNI.
