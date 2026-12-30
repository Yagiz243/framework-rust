//! `p-rust build windows` et `p-rust run windows` : une vraie application d'ordinateur, en un seul fichier.
use crate::nouveau::ecrire;
use crate::outils::executer;
use crate::projet::Projet;
use crate::Resultat;
use std::path::{Path, PathBuf};
use std::process::Command;

const MODELE: &str = include_str!("../modeles/bureau/Cargo.modele.toml");
const REGLAGES: &str = include_str!("../modeles/bureau/config.toml");
const PREPARATION: &str = include_str!("../modeles/bureau/build.rs");
const FENETRE: &str = include_str!("../modeles/bureau/src/main.rs");

/// `windows` demande un PC sous Windows ; `desktop` fabrique pour l'ordinateur où l'on est.
pub fn systeme(nom: &str) -> Resultat {
    if nom == "linux" && !cfg!(target_os = "linux") {
        return Err("the Linux version is built on a Linux computer. Without Linux, GitHub can do it (see the documentation).".into());
    }
    if nom == "mac" && !cfg!(target_os = "macos") {
        return Err("Apple only allows Mac apps to be built on a Mac. Without a Mac, GitHub can do it (see the documentation).".into());
    }
    if nom == "windows" && !cfg!(windows) {
        return Err("a Windows computer is needed to build an .exe. Without a PC, GitHub can do it (see the documentation).".into());
    }
    Ok(())
}

/// `partager` : sur Mac, fabrique aussi pour l'autre sorte de processeur, et un `.zip`.
pub fn construire(partager: bool) -> Resultat<PathBuf> {
    let projet = Projet::lire()?;
    let dossier = projet.sortie().join("bureau").join(&projet.paquet);
    let page = dossier.join("page");
    if page.exists() {
        std::fs::remove_dir_all(&page).map_err(|e| e.to_string())?;
    }
    crate::web::pages(&projet, "", &page)?;
    // Rien de tout ça ne sert dans une fenêtre.
    for inutile in ["sw.js", "manifest.webmanifest"] {
        let _ = std::fs::remove_file(page.join(inutile));
    }

    let texte = |t: &str| format!("{t:?}");
    let version = projet.version.split(['-', '+']).next().unwrap_or("0.1.0");
    let modele = MODELE
        .replace("@PAQUET@", &projet.paquet)
        .replace("@VERSION@", version)
        .replace("@DOSSIER@", &projet.dossier.display().to_string());
    let mut reglages = format!("const NOM: &str = {};\nconst ID: &str = {};\nconst LANGUE: &str = {};\n", texte(&projet.nom), texte(&projet.id), texte(&projet.langue));
    reglages += "static FICHIERS: &[(&str, &[u8])] = &[\n";
    let mut fichiers = Vec::new();
    lister(&page, "", &mut fichiers)?;
    for nom in fichiers {
        reglages += &format!("    ({}, include_bytes!({})),\n", texte(&nom), texte(&format!("../page/{nom}")));
    }
    reglages += "];\n";
    ecrire(&dossier.join("Cargo.toml"), modele.as_bytes())?;
    ecrire(&dossier.join(".cargo/config.toml"), REGLAGES.as_bytes())?;
    ecrire(&dossier.join("build.rs"), PREPARATION.replace("@NOM@", &texte(&projet.nom)).as_bytes())?;
    ecrire(&dossier.join("src/main.rs"), FENETRE.as_bytes())?;
    ecrire(&dossier.join("src/reglages.rs"), reglages.as_bytes())?;

    // Un seul dossier de compilation : la deuxième application se fabrique bien plus vite.
    let cible = projet.sortie().join("bureau-cible");
    if cfg!(target_os = "macos") {
        return mac(&projet, &dossier, &cible, partager);
    }
    executer(
        Command::new("cargo").args(["build", "--release", "--target-dir"]).arg(&cible).current_dir(&dossier),
    )?;
    let fabrique = cible.join("release").join(format!("bureau{}", std::env::consts::EXE_SUFFIX));
    let fini = projet.sortie().join(format!("{}{}", nom_de_fichier(&projet.nom), std::env::consts::EXE_SUFFIX));
    std::fs::copy(&fabrique, &fini).map_err(|e| {
        format!("cannot write {}: {e}. If the app is open, close it.", fini.display())
    })?;
    Ok(fini)
}

const PROCESSEURS: [&str; 2] = ["aarch64-apple-darwin", "x86_64-apple-darwin"];

/// Le dossier `.app` d'un Mac. Pour le partager, il contient le programme des Mac Apple et celui des Mac Intel.
fn mac(projet: &Projet, dossier: &Path, cible: &Path, partager: bool) -> Resultat<PathBuf> {
    let ici = if cfg!(target_arch = "aarch64") { PROCESSEURS[0] } else { PROCESSEURS[1] };
    let voulus = if partager { PROCESSEURS.to_vec() } else { vec![ici] };
    let mut programmes = Vec::new();
    for processeur in voulus {
        crate::outils::cible(processeur)?;
        println!("Compiling for {processeur}…");
        executer(
            Command::new("cargo")
                .args(["build", "--release", "--target", processeur, "--target-dir"])
                .arg(cible)
                .current_dir(dossier)
                .env("MACOSX_DEPLOYMENT_TARGET", "11.0"),
        )?;
        programmes.push(cible.join(processeur).join("release/bureau"));
    }
    let nom = nom_de_fichier(&projet.nom);
    let app = projet.sortie().join(format!("{nom}.app"));
    if app.exists() {
        std::fs::remove_dir_all(&app).map_err(|e| format!("impossible de remplacer {} : {e}", app.display()))?;
    }
    let contenu = app.join("Contents");
    ecrire(&contenu.join("Info.plist"), fiche_mac(projet).as_bytes())?;
    for sous in ["MacOS", "Resources"] {
        std::fs::create_dir_all(contenu.join(sous)).map_err(|e| e.to_string())?;
    }
    executer(Command::new("lipo").arg("-create").args(&programmes).arg("-output").arg(contenu.join("MacOS").join(&projet.paquet)))?;

    // Une icône de Mac réunit le même dessin en plusieurs tailles.
    let tailles = dossier.join("icone.iconset");
    std::fs::create_dir_all(&tailles).map_err(|e| e.to_string())?;
    for cote in [16, 32, 128, 256, 512] {
        for (suffixe, pixels) in [("", cote), ("@2x", cote * 2)] {
            crate::outils::lire(
                Command::new("sips")
                    .args(["-z", &pixels.to_string(), &pixels.to_string()])
                    .arg(dossier.join("icone-mac.png"))
                    .arg("--out")
                    .arg(tailles.join(format!("icon_{cote}x{cote}{suffixe}.png"))),
            )?;
        }
    }
    executer(Command::new("iconutil").args(["-c", "icns", "-o"]).arg(contenu.join("Resources/icone.icns")).arg(&tailles))?;
    // Sans compte Apple : cette signature suffit pour ouvrir l'application sur ce Mac.
    executer(Command::new("codesign").args(["--force", "--sign", "-"]).arg(&app))?;
    if partager {
        let zip = projet.sortie().join(format!("{nom}-mac.zip"));
        let _ = std::fs::remove_file(&zip);
        executer(Command::new("ditto").args(["-c", "-k", "--keepParent"]).arg(&app).arg(&zip))?;
        println!("To share: {}", zip.display());
    }
    Ok(app)
}

/// La fiche d'identité d'une application de Mac.
fn fiche_mac(projet: &Projet) -> String {
    let propre = |t: &str| t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    let version = projet.version.split(['-', '+']).next().unwrap_or("0.1.0");
    let lignes = [
        ("CFBundleName", projet.nom.clone()),
        ("CFBundleDisplayName", projet.nom.clone()),
        ("CFBundleIdentifier", projet.id.replace('_', "-")),
        ("CFBundleExecutable", projet.paquet.clone()),
        ("CFBundleIconFile", "icone".into()),
        ("CFBundlePackageType", "APPL".into()),
        ("CFBundleInfoDictionaryVersion", "6.0".into()),
        ("CFBundleDevelopmentRegion", projet.region().into()),
        ("CFBundleShortVersionString", version.into()),
        ("CFBundleVersion", projet.code.to_string()),
        ("LSMinimumSystemVersion", "11.0".into()),
        ("NSCameraUsageDescription", projet.mot("To take a photo in the app.", "Pour prendre une photo dans l'application.").into()),
        ("NSMicrophoneUsageDescription", projet.mot("To record a sound in the app.", "Pour enregistrer un son dans l'application.").into()),
    ];
    let langues: String = projet.langues().iter().map(|l| format!("<string>{l}</string>")).collect();
    let lignes: String = lignes.iter().map(|(cle, valeur)| format!("\t<key>{cle}</key>\n\t<string>{}</string>\n", propre(valeur))).collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \
         \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n{lignes}\
         \t<key>CFBundleLocalizations</key>\n\t<array>{langues}</array>\n\
         \t<key>NSHighResolutionCapable</key>\n\t<true/>\n\
         \t<key>NSAppTransportSecurity</key>\n\t<dict>\n\t\t<key>NSAllowsLocalNetworking</key>\n\t\t<true/>\n\t</dict>\n\
         </dict>\n</plist>\n"
    )
}

pub fn lancer() -> Resultat {
    let programme = construire(false)?;
    println!("\n{} is opening. Close its window to come back here.", programme.display());
    if cfg!(target_os = "macos") {
        return executer(Command::new("open").args(["-W", "-n"]).arg(programme));
    }
    executer(&mut Command::new(programme))
}

fn lister(dossier: &Path, debut: &str, noms: &mut Vec<String>) -> Resultat {
    for entree in std::fs::read_dir(dossier).map_err(|e| e.to_string())?.flatten() {
        let nom = format!("{debut}{}", entree.file_name().to_string_lossy());
        if entree.path().is_dir() {
            lister(&entree.path(), &format!("{nom}/"), noms)?;
        } else {
            noms.push(nom);
        }
    }
    noms.sort();
    Ok(())
}

/// Windows refuse certains signes dans un nom de fichier.
fn nom_de_fichier(nom: &str) -> String {
    let propre: String = nom.chars().filter(|c| c.is_alphanumeric() || " -_".contains(*c)).collect();
    if propre.trim().is_empty() { "application".into() } else { propre.trim().into() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nomme_le_fichier() {
        assert_eq!(nom_de_fichier("Mes tâches : 2/3 ?"), "Mes tâches  23");
        assert_eq!(nom_de_fichier("???"), "application");
    }

    #[test]
    fn ecrit_la_fiche_mac() {
        let projet = Projet {
            paquet: "mes-notes".into(),
            bibliotheque: "mes_notes".into(),
            dossier: PathBuf::new(),
            cible: PathBuf::new(),
            nom: "Notes & idées".into(),
            id: "com.exemple.mes_notes".into(),
            couleur: "#000000".into(),
            icone: None,
            langue: String::new(),
            description: String::new(),
            version: "1.2.3-beta".into(),
            code: 10203,
            permissions: String::new(),
            liens: String::new(),
            firebase: String::new(),
            declarations: Vec::new(),
        };
        let fiche = fiche_mac(&projet);
        assert!(fiche.contains("<key>CFBundleName</key>\n\t<string>Notes &amp; idées</string>"));
        assert!(fiche.contains("<string>com.exemple.mes-notes</string>") && fiche.contains("<string>1.2.3</string>"));
        assert_eq!(fiche.matches("<dict>").count(), fiche.matches("</dict>").count());
    }
}
