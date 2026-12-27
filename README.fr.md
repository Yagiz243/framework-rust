# P-Rust

[English](README.md)

Écris ton application une seule fois en Rust, pour Android, iPhone, le web, Windows, macOS et Linux.

Tu décris les écrans en Rust. P-Rust les dessine avec Jetpack Compose sur Android, SwiftUI sur iPhone, et une page web dans le navigateur et les fenêtres d'ordinateur.

```rust
use p_rust::*;

#[derive(Default)]
struct Compteur { total: i32 }

#[derive(Clone)]
enum Msg { Ajouter }

impl App for Compteur {
    type Msg = Msg;

    fn update(&mut self, msg: Msg, _ctx: &mut Ctx<Msg>) {
        match msg {
            Msg::Ajouter => self.total += 1,
        }
    }

    fn view(&self) -> Widget<Msg> {
        screen("Compteur", [
            text(self.total).style(Style::Display),
            button("Ajouter").primary().on_click(Msg::Ajouter),
        ])
    }
}

export_app!(Compteur);
```

## Installer

Avec [Rust](https://rustup.rs) installé :

```
cargo install --git https://github.com/Yagiz243/p-rust p-rust-cli
p-rust new mon-app
cd mon-app
p-rust run web
```

Remplace ensuite `web` par `android`, `ios`, `windows`, `mac` ou `linux`. `p-rust doctor` dit ce qui manque pour chaque plateforme.

## Continuer

- [Lire le guide](https://github.com/Yagiz243/p-rust-docs/blob/main/fr/guide.md)
- [Essayer les exemples](https://github.com/Yagiz243/p-rust-examples)

P-Rust est jeune : l'API peut encore changer, et les applications ont été essayées sur peu de vrais téléphones.

## Licence

[MIT](LICENSE). P-Rust est un projet indépendant, ni affilié à la Rust Foundation, ni approuvé par elle.
