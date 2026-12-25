# Framework mobile en Rust

Écris la logique et l'interface d'une application en Rust. Le framework l'affiche
avec Jetpack Compose sur Android, et dans une page web pour l'essayer partout.

## Essayer

| Application | Web | Android |
|---|---|---|
| Wenze, un marché | [ouvrir](https://raw.githack.com/Yagiz243/framework-rust/main/docs/boutique.html) | [wenze.apk](https://github.com/Yagiz243/framework-rust/releases/download/essai/wenze.apk) |
| Mes tâches | [ouvrir](https://raw.githack.com/Yagiz243/framework-rust/main/docs/taches.html) | [taches.apk](https://github.com/Yagiz243/framework-rust/releases/download/essai/taches.apk) |
| Compteur | [ouvrir](https://raw.githack.com/Yagiz243/framework-rust/main/docs/index.html) | [compteur.apk](https://github.com/Yagiz243/framework-rust/releases/download/essai/compteur.apk) |

Ce sont des démonstrations : les produits et les prix sont inventés, et rien n'est payé.

## Le projet

- `ui/` : le framework (composants, messages, thèmes, illustrations, enregistrement)
- `compteur/`, `taches/` et `boutique/` : les applications d'exemple
- `web/` : l'afficheur web ; `docs/` : les pages construites
- `android/` : l'afficheur Jetpack Compose

Tests : `cargo test`. Pages web : `rustup target add wasm32-unknown-unknown`, puis `sh web/construire.sh`.

À chaque envoi, GitHub Actions compile les APK et les essaie dans un émulateur. Les captures
vont dans la branche `captures`, et les APK de `main` dans la version « essai ».

Police : Figtree (SIL Open Font License, voir `docs/fonts`). Icônes : Material Icons (Apache 2.0).
