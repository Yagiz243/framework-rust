//! `p-rust` : crée, essaie et construit des applications P-Rust.
mod android;
mod bureau;
mod ios;
mod nouveau;
mod outils;
mod projet;
mod web;

type Resultat<T = ()> = Result<T, String>;

const AIDE: &str = "P-Rust: write one app in Rust for phones, the web and computers

  p-rust new <name>             create an app
      --template <template>     starter (default), counter, todo, booking, phone, shop
      --framework <folder>      use a local copy of P-Rust
  p-rust run web                try the app in the browser
  p-rust run android            install it on a phone or an emulator
  p-rust run ios                try it in the iPhone simulator (on a Mac)
  p-rust run windows            open it in a window (on a PC)
  p-rust run linux              open it in a window (on Linux)
  p-rust run mac                open it in a window (on a Mac)
  p-rust build web              build the web pages
  p-rust build android          build the APK, to install or share
  p-rust build play             build the file for Google Play
  p-rust build windows          build the .exe, to share (on a PC)
  p-rust build linux            build the program for Linux (on Linux)
  p-rust build mac              build the .app and a .zip to share (on a Mac)
  p-rust build ios              prepare the Xcode project (on a Mac)
  p-rust doctor                 check what is installed

Documentation: https://yagiz243.github.io/p-rust-docs/";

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
            .map(|programme| println!("App ready: {}", programme.display())),
        ["build", "ios"] => ios::construire().map(|d| {
            println!("Xcode project ready: {}\nOpen App.xcodeproj, choose your team in Signing, then Product > Archive.", d.display())
        }),
        ["build", "web"] => web::construire().map(|d| println!("Pages ready: {}", d.display())),
        ["build", "android"] => android::construire(None).map(|apk| println!("APK ready: {}", apk.display())),
        ["build", "play"] => android::construire_play().map(|aab| println!("Google Play file ready: {}", aab.display())),
        ["doctor"] => outils::verifier(),
        [] | ["help" | "--help" | "-h"] => {
            println!("{AIDE}");
            Ok(())
        }
        ["--version" | "-V"] => {
            println!("p-rust {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        _ => Err(format!("unknown command: {}\n\n{AIDE}", mots.join(" "))),
    };
    if let Err(message) = resultat {
        eprintln!("Error: {message}");
        std::process::exit(1);
    }
}
