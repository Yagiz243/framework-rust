# Framework mobile en Rust (étape 4)

- `ui/` : le framework (composants, messages, description de l'écran en JSON)
- `compteur/`, `taches/` et `boutique/` : les applications d’exemple
- `web/` : l’afficheur web (modèle et script de construction)
- `docs/` : la page construite, mise en ligne par GitHub Pages

Tests : `cargo test`

Page web : `rustup target add wasm32-unknown-unknown`, puis `sh web/construire.sh`

Android : `android/` affiche les mêmes applications avec Jetpack Compose.
GitHub Actions compile les APK et les essaie dans un émulateur à chaque envoi ;
les captures vont dans la branche `captures`.

Suite : le backend en Rust, avec les types partagés, puis iOS avec SwiftUI.
