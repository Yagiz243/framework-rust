# @NOM@

Application mobile écrite avec [P-Rust](https://github.com/Yagiz243/framework-rust).

```
p-rust run web        # essayer dans le navigateur
p-rust run android    # installer sur un téléphone branché ou un émulateur
p-rust run ios        # dans le simulateur d'iPhone, sur un Mac
p-rust run windows    # dans une fenêtre, sur un PC
p-rust run linux      # dans une fenêtre, sur Linux
p-rust run mac        # dans une fenêtre, sur un Mac
p-rust build android  # fabriquer l'APK
cargo test            # lancer les tests
```

- `src/lib.rs` : toute l'application
- `Cargo.toml` : le nom, l'identifiant et la couleur de l'icône, sous `[package.metadata.p-rust]`
- `AGENTS.md` : le résumé de P-Rust à donner à un assistant IA

Sans Android Studio : envoie ce dossier sur GitHub. L'onglet **Actions** fabrique l'APK à chaque envoi.
