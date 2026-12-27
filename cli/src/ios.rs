//! `p-rust build ios` et `p-rust run ios` (sur un Mac, avec Xcode)
use crate::nouveau::ecrire;
use crate::outils::{executer, lire};
use crate::projet::{copier, Projet};
use crate::web::html;
use crate::Resultat;
use serde_json::Value;
use std::path::PathBuf;
use std::process::Command;

const FICHIERS: [(&str, &[u8]); 18] = [
    ("App.xcodeproj/project.pbxproj", include_bytes!("../modeles/ios/App.xcodeproj/project.pbxproj")),
    ("Info.plist", include_bytes!("../modeles/ios/Info.plist")),
    ("App/Rust.h", include_bytes!("../modeles/ios/App/Rust.h")),
    ("App/Bridge.swift", include_bytes!("../modeles/ios/App/Bridge.swift")),
    ("App/Drawing.swift", include_bytes!("../modeles/ios/App/Drawing.swift")),
    ("App/Screens.swift", include_bytes!("../modeles/ios/App/Screens.swift")),
    ("App/Widgets.swift", include_bytes!("../modeles/ios/App/Widgets.swift")),
    ("App/Kit.swift", include_bytes!("../modeles/ios/App/Kit.swift")),
    ("App/Parts.swift", include_bytes!("../modeles/ios/App/Parts.swift")),
    ("App/Media.swift", include_bytes!("../modeles/ios/App/Media.swift")),
    ("App/Form.swift", include_bytes!("../modeles/ios/App/Form.swift")),
    ("App/Device.swift", include_bytes!("../modeles/ios/App/Device.swift")),
    ("App/Assets.xcassets/Contents.json", include_bytes!("../modeles/ios/App/Assets.xcassets/Contents.json")),
    ("App/Assets.xcassets/AppIcon.appiconset/Contents.json", include_bytes!("../modeles/ios/App/Assets.xcassets/AppIcon.appiconset/Contents.json")),
    ("App/figtree_400.ttf", include_bytes!("../modeles/android/app/src/main/res/font/figtree_400.ttf")),
    ("App/figtree_600.ttf", include_bytes!("../modeles/android/app/src/main/res/font/figtree_600.ttf")),
    ("App/figtree_700.ttf", include_bytes!("../modeles/android/app/src/main/res/font/figtree_700.ttf")),
    ("App/figtree_800.ttf", include_bytes!("../modeles/android/app/src/main/res/font/figtree_800.ttf")),
];

const SIMULATEUR: (&str, &str) = ("aarch64-apple-ios-sim", "iphonesimulator");
const APPAREIL: (&str, &str) = ("aarch64-apple-ios", "iphoneos");

/// Prépare le projet Xcode, avec le code Rust compilé pour the iPhone et le simulateur.
pub fn construire() -> Resultat<PathBuf> {
    let projet = Projet::lire()?;
    preparer(&projet, &[APPAREIL, SIMULATEUR])
}

/// Les identifiants d'Apple n'acceptent pas `_`.
fn identifiant(projet: &Projet) -> String {
    projet.id.replace('_', "-")
}

fn preparer(projet: &Projet, cibles: &[(&str, &str)]) -> Resultat<PathBuf> {
    if !cfg!(target_os = "macos") {
        return Err("Apple only allows iPhone apps to be compiled on a Mac, with Xcode. Without a Mac, GitHub can compile the project (see the documentation).".into());
    }
    let dossier = projet.sortie().join("ios").join(&projet.paquet);
    let declarations: String = projet.declarations.iter().map(|p| format!("<string>{p}</string>")).collect();
    let langues: String = projet.langues().iter().map(|l| format!("<string>{l}</string>")).collect();
    for (chemin, contenu) in FICHIERS {
        let modifie = matches!(chemin, "Info.plist" | "App.xcodeproj/project.pbxproj");
        let contenu = if modifie {
            String::from_utf8_lossy(contenu)
                .replace("@NOM@", &html(&projet.nom))
                .replace("@LANGUE@", &projet.langue)
                .replace("@REGION@", projet.region())
                .replace("@LANGUES@", &langues)
                .replace("@CAMERA@", projet.mot("To take a photo in the app.", "Pour prendre une photo dans l'application."))
                .replace("@MICRO@", projet.mot("To record a sound in the app.", "Pour enregistrer un son dans l'application."))
                .replace("@POSITION@", projet.mot("To use your location in the app.", "Pour utiliser ta position dans l'application."))
                .replace("@IDIOS@", &identifiant(projet))
                .replace("@VERSION@", projet.version.split(['-', '+']).next().unwrap_or("0.1.0"))
                .replace("@CODE@", &projet.code.to_string())
                .replace("@DECLARATIONS@", &declarations)
                .into_bytes()
        } else {
            contenu.to_vec()
        };
        ecrire(&dossier.join(chemin), &contenu)?;
    }
    ecrire(&dossier.join("App/Assets.xcassets/AppIcon.appiconset/icon.png"), &projet.icone.clone().unwrap_or_else(|| icone(&projet.couleur)))?;
    let ajouts = projet.dossier.join("ios");
    if ajouts.is_dir() {
        copier(&ajouts, &dossier)?;
    }
    for (cible, plateforme) in cibles {
        println!("Compiling Rust for {plateforme}…");
        crate::outils::cible(cible)?;
        executer(
            Command::new("cargo")
                .args(["rustc", "--release", "--lib", "--crate-type", "staticlib", "--package", &projet.paquet, "--target", cible])
                .current_dir(&projet.dossier)
                .env("IPHONEOS_DEPLOYMENT_TARGET", "17.0"),
        )?;
        let source = projet.cible.join(cible).join("release").join(format!("lib{}.a", projet.bibliotheque));
        let contenu = std::fs::read(&source).map_err(|e| format!("{} : {e}", source.display()))?;
        ecrire(&dossier.join("rust").join(plateforme).join("libapp.a"), &contenu)?;
    }
    Ok(dossier)
}

pub fn lancer() -> Resultat {
    let projet = Projet::lire()?;
    let dossier = preparer(&projet, &[SIMULATEUR])?;
    let telephone = simulateur()?;
    println!("Building the app…");
    executer(
        Command::new("xcodebuild")
            .args(["-quiet", "-project", "App.xcodeproj", "-target", "App", "-configuration", "Release", "-sdk", "iphonesimulator"])
            .args(["SYMROOT=build", "OBJROOT=build/obj", "CODE_SIGNING_ALLOWED=NO", "build"])
            .current_dir(&dossier),
    )?;
    let app = dossier.join("build/Release-iphonesimulator/App.app");
    executer(Command::new("xcrun").args(["simctl", "install", &telephone]).arg(&app))?;
    executer(Command::new("xcrun").args(["simctl", "launch", &telephone, &identifiant(&projet)]))?;
    let _ = Command::new("open").args(["-a", "Simulator"]).status();
    println!("{} is running in the simulator.", projet.nom);
    Ok(())
}

/// Le simulateur déjà ouvert, ou le premier iPhone disponible, qu'on démarre.
fn simulateur() -> Resultat<String> {
    let json = lire(Command::new("xcrun").args(["simctl", "list", "devices", "available", "--json"]))
        .map_err(|e| format!("Xcode is not ready: {e}"))?;
    let liste: Value = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    let iphones: Vec<&Value> = liste["devices"]
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(systeme, _)| systeme.contains("iOS"))
        .flat_map(|(_, appareils)| appareils.as_array().into_iter().flatten())
        .filter(|a| a["name"].as_str().is_some_and(|n| n.starts_with("iPhone")))
        .collect();
    let udid = |a: &Value| a["udid"].as_str().unwrap_or_default().to_string();
    if let Some(ouvert) = iphones.iter().find(|a| a["state"] == "Booted") {
        return Ok(udid(ouvert));
    }
    // Un iPhone récent plutôt qu'un SE, dont l'écran est petit.
    let recent = iphones.iter().rfind(|a| a["name"].as_str().is_some_and(|n| n.contains("Pro")));
    let choisi = recent.or(iphones.last()).ok_or("no iPhone simulator. Add one in Xcode > Settings > Components.")?;
    println!("Starting {}…", choisi["name"].as_str().unwrap_or("the iPhone"));
    executer(Command::new("xcrun").args(["simctl", "bootstatus", &udid(choisi), "-b"]))?;
    Ok(udid(choisi))
}

/// L'icône par défaut : une coche sur la couleur de l'application, en PNG de 1024 pixels.
pub fn icone(couleur: &str) -> Vec<u8> {
    const COTE: usize = 1024;
    let rouge_vert_bleu = |c: &str| {
        let n = u32::from_str_radix(&c[1..], 16).unwrap_or(0);
        [(n >> 16) as u8, (n >> 8) as u8, n as u8]
    };
    let (fond, trait_) = (rouge_vert_bleu(couleur), rouge_vert_bleu(crate::android::trait_visible(couleur)));
    // Seize nuances entre le fond et le trait donnent des bords lisses.
    let palette: Vec<u8> = (0..16u16)
        .flat_map(|i| (0..3).map(move |c| ((fond[c] as u16 * (15 - i) + trait_[c] as u16 * i) / 15) as u8))
        .collect();
    let distance = |x: f32, y: f32, (ax, ay): (f32, f32), (bx, by): (f32, f32)| {
        let (dx, dy) = (bx - ax, by - ay);
        let t = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        (x - ax - t * dx).hypot(y - ay - t * dy)
    };
    let nuance = |x: usize, y: usize| {
        let (x, y) = (x as f32 + 0.5, y as f32 + 0.5);
        let (a, b, c) = ((300.0, 530.0), (455.0, 685.0), (735.0, 360.0));
        let d = distance(x, y, a, b).min(distance(x, y, b, c));
        ((62.5 - d).clamp(0.0, 1.0) * 15.0) as u8
    };
    let mut lignes = Vec::with_capacity(COTE * (COTE / 2 + 1));
    for y in 0..COTE {
        lignes.push(0);
        lignes.extend((0..COTE / 2).map(|x| nuance(2 * x, y) << 4 | nuance(2 * x + 1, y)));
    }
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut entete = Vec::new();
    entete.extend((COTE as u32).to_be_bytes());
    entete.extend((COTE as u32).to_be_bytes());
    entete.extend([4, 3, 0, 0, 0]);
    bloc(&mut png, b"IHDR", &entete);
    bloc(&mut png, b"PLTE", &palette);
    bloc(&mut png, b"IDAT", &zlib(&lignes));
    bloc(&mut png, b"IEND", &[]);
    png
}

fn bloc(png: &mut Vec<u8>, nom: &[u8; 4], contenu: &[u8]) {
    png.extend((contenu.len() as u32).to_be_bytes());
    let debut = png.len();
    png.extend(nom);
    png.extend(contenu);
    let crc = !png[debut..].iter().fold(!0u32, |mut crc, o| {
        crc ^= *o as u32;
        for _ in 0..8 {
            crc = if crc & 1 == 1 { crc >> 1 ^ 0xEDB8_8320 } else { crc >> 1 };
        }
        crc
    });
    png.extend(crc.to_be_bytes());
}

/// Le format zlib, sans compression : l'icône reste petite grâce à sa palette.
fn zlib(donnees: &[u8]) -> Vec<u8> {
    let mut sortie = vec![0x78, 0x01];
    let mut morceaux = donnees.chunks(65535).peekable();
    while let Some(m) = morceaux.next() {
        sortie.push(morceaux.peek().is_none() as u8);
        sortie.extend((m.len() as u16).to_le_bytes());
        sortie.extend((!(m.len() as u16)).to_le_bytes());
        sortie.extend(m);
    }
    let (a, b) = donnees.iter().fold((1u32, 0u32), |(a, b), o| {
        let a = (a + *o as u32) % 65521;
        (a, (b + a) % 65521)
    });
    sortie.extend((b << 16 | a).to_be_bytes());
    sortie
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dessine_une_icone() {
        let png = icone("#0E4B33");
        assert!(png.len() < 600_000);
        if let Ok(chemin) = std::env::var("P_RUST_ICONE") {
            std::fs::write(chemin, png).unwrap();
        }
    }
}
