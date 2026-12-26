//! `p-rust` : crée, essaie et construit des applications P-Rust.
mod android;
mod bureau;
mod ios;
mod nouveau;
mod outils;
mod projet;
mod web;

type Resultat<T = ()> = Result<T, String>;

const AIDE: &str = "P-Rust : des applications écrites en Rust, pour téléphone, web et ordinateur

  p-rust new <nom>              crée une application
      --modele <modele>         depart (par défaut), compteur, taches, boutique,
                                formulaire, telephone
      --framework <dossier>     utilise une copie locale de P-Rust
  p-rust run web                essaie l'application dans le navigateur
  p-rust run android            l'installe sur un téléphone ou un émulateur
  p-rust run ios                l'essaie dans le simulateur d'iPhone (sur un Mac)
  p-rust run windows            l'ouvre dans une fenêtre (sur un PC)
  p-rust run linux              l'ouvre dans une fenêtre (sur Linux)
  p-rust run mac                l'ouvre dans une fenêtre (sur un Mac)
  p-rust build web              fabrique les pages web
  p-rust build android          fabrique l'APK, à installer ou à partager
  p-rust build play             fabrique le fichier pour le Play Store
  p-rust build windows          fabrique le .exe, à partager (sur un PC)
  p-rust build linux            fabrique le programme pour Linux (sur Linux)
  p-rust build mac              fabrique le .app et un .zip à partager (sur un Mac)
  p-rust build ios              prépare le projet Xcode (sur un Mac)
  p-rust doctor                 vérifie ce qui est installé

Guide : https://github.com/Yagiz243/framework-rust/blob/main/GUIDE.md";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mots: Vec<&str> = args.iter().map(String::as_str).collect();
    let resultat = match mots.as_slice() {
        ["new", reste @ ..] => nouveau::creer(reste),
        ["run", "web"] => web::lancer(),
        ["run", "android"] => android::lancer(),
        ["run", "ios"] => ios::lancer(),
        ["run", nom @ ("windows" | "linux" | "mac" | "desktop")] => bureau::systeme(nom).and_then(|()| bureau::lancer()),
        ["build", nom @ ("windows" | "linux" | "mac" | "desktop")] => bureau::systeme(nom)
            .and_then(|()| bureau::construire(true))
            .map(|programme| println!("Application prête : {}", programme.display())),
        ["build", "ios"] => ios::construire().map(|d| {
            println!("Projet Xcode prêt : {}\nOuvre App.xcodeproj, choisis ton équipe dans Signing, puis Product > Archive.", d.display())
        }),
        ["build", "web"] => web::construire().map(|d| println!("Pages prêtes : {}", d.display())),
        ["build", "android"] => android::construire(None).map(|apk| println!("APK prêt : {}", apk.display())),
        ["build", "play"] => android::construire_play().map(|aab| println!("Fichier prêt pour le Play Store : {}", aab.display())),
        ["doctor"] => outils::verifier(),
        [] | ["help" | "--help" | "-h"] => {
            println!("{AIDE}");
            Ok(())
        }
        ["--version" | "-V"] => {
            println!("p-rust {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        _ => Err(format!("Commande inconnue : {}\n\n{AIDE}", mots.join(" "))),
    };
    if let Err(message) = resultat {
        eprintln!("Erreur : {message}");
        std::process::exit(1);
    }
}
