//! `p-rust build android` et `p-rust run android`
use crate::nouveau::ecrire;
use crate::outils::{adb, executer, java, lire, ndk, sdk};
use crate::projet::Projet;
use crate::Resultat;
use std::path::{Path, PathBuf};
use std::process::Command;

const FICHIERS: [(&str, &[u8]); 19] = [
    ("app/build.gradle.kts", include_bytes!("../modeles/android/app/build.gradle.kts")),
    ("app/src/main/AndroidManifest.xml", include_bytes!("../modeles/android/app/src/main/AndroidManifest.xml")),
    ("app/src/main/java/prust/MainActivity.kt", include_bytes!("../modeles/android/app/src/main/java/prust/MainActivity.kt")),
    ("app/src/main/java/prust/Native.kt", include_bytes!("../modeles/android/app/src/main/java/prust/Native.kt")),
    ("app/src/main/res/drawable/icon_background.xml", include_bytes!("../modeles/android/app/src/main/res/drawable/icon_background.xml")),
    ("app/src/main/res/drawable/icon_foreground.xml", include_bytes!("../modeles/android/app/src/main/res/drawable/icon_foreground.xml")),
    ("app/src/main/res/font/figtree_400.ttf", include_bytes!("../modeles/android/app/src/main/res/font/figtree_400.ttf")),
    ("app/src/main/res/font/figtree_600.ttf", include_bytes!("../modeles/android/app/src/main/res/font/figtree_600.ttf")),
    ("app/src/main/res/font/figtree_700.ttf", include_bytes!("../modeles/android/app/src/main/res/font/figtree_700.ttf")),
    ("app/src/main/res/font/figtree_800.ttf", include_bytes!("../modeles/android/app/src/main/res/font/figtree_800.ttf")),
    ("app/src/main/res/mipmap-anydpi-v26/ic_launcher.xml", include_bytes!("../modeles/android/app/src/main/res/mipmap-anydpi-v26/ic_launcher.xml")),
    ("app/src/main/res/xml/network.xml", include_bytes!("../modeles/android/app/src/main/res/xml/network.xml")),
    ("build.gradle.kts", include_bytes!("../modeles/android/build.gradle.kts")),
    ("gradle.properties", include_bytes!("../modeles/android/gradle.properties")),
    ("gradle/wrapper/gradle-wrapper.jar", include_bytes!("../modeles/android/gradle/wrapper/gradle-wrapper.jar")),
    ("gradle/wrapper/gradle-wrapper.properties", include_bytes!("../modeles/android/gradle/wrapper/gradle-wrapper.properties")),
    ("gradlew", include_bytes!("../modeles/android/gradlew")),
    ("gradlew.bat", include_bytes!("../modeles/android/gradlew.bat")),
    ("settings.gradle.kts", include_bytes!("../modeles/android/settings.gradle.kts")),
];

/// Cible Rust, nom Android de l'architecture, préfixe du compilateur du NDK.
const ARCHITECTURES: [(&str, &str, &str); 3] = [
    ("aarch64-linux-android", "arm64-v8a", "aarch64-linux-android26"),
    ("armv7-linux-androideabi", "armeabi-v7a", "armv7a-linux-androideabi26"),
    ("x86_64-linux-android", "x86_64", "x86_64-linux-android26"),
];

/// Fabrique l'APK. Avec `seulement`, pour une seule architecture : c'est plus rapide.
pub fn construire(seulement: Option<&str>) -> Resultat<PathBuf> {
    let projet = Projet::lire()?;
    let (sdk, ndk) = (sdk()?, ndk()?);
    let dossier = projet.sortie().join("android").join(&projet.paquet);
    preparer(&projet, &dossier)?;
    ecrire(
        &dossier.join("local.properties"),
        format!("sdk.dir={}\n", sdk.display().to_string().replace('\\', "/")).as_bytes(),
    )?;

    let bibliotheques = dossier.join("app/src/main/jniLibs");
    if bibliotheques.exists() {
        std::fs::remove_dir_all(&bibliotheques).map_err(|e| e.to_string())?;
    }
    for (cible, abi, prefixe) in ARCHITECTURES {
        if seulement.is_some_and(|s| s != abi) {
            continue;
        }
        println!("Compilation de Rust pour {abi}…");
        let sortie = projet.compiler(cible, &[reglage(&ndk, cible, prefixe)?, pages_16k(cible)])?;
        let source = sortie.join(format!("lib{}.so", projet.bibliotheque));
        let contenu = std::fs::read(&source).map_err(|e| format!("{} : {e}", source.display()))?;
        ecrire(&bibliotheques.join(abi).join("libapp.so"), &contenu)?;
    }

    println!("Fabrication de l'APK (la première fois est longue)…");
    let mut gradle = if cfg!(windows) {
        Command::new(dossier.join("gradlew.bat"))
    } else {
        let mut sh = Command::new("sh");
        sh.arg("gradlew");
        sh
    };
    gradle.args(["--console=plain", "--quiet", "assembleRelease"]).current_dir(&dossier).env("ANDROID_HOME", &sdk);
    if let Some(java) = java() {
        gradle.env("JAVA_HOME", java);
    }
    executer(&mut gradle)?;
    let apk = projet.sortie().join(format!("{}.apk", projet.paquet));
    std::fs::copy(dossier.join("app/build/outputs/apk/release/app-release.apk"), &apk).map_err(|e| e.to_string())?;
    Ok(apk)
}

/// Écrit le projet Gradle, puis les fichiers du dossier `android/` de l'application par-dessus.
fn preparer(projet: &Projet, dossier: &Path) -> Resultat {
    for (chemin, contenu) in FICHIERS {
        let destination = dossier.join(chemin);
        let contenu = match std::str::from_utf8(contenu) {
            Ok(texte) if texte.contains('@') && !chemin.starts_with("gradlew") => texte
                .replace("@NOM@", &chaine(&projet.nom))
                .replace("@ID@", &projet.id)
                .replace("@COULEUR@", &projet.couleur)
                .replace("@TRAIT@", trait_visible(&projet.couleur))
                .replace("@VERSION@", &chaine(&projet.version))
                .replace("@CODE@", &projet.code.to_string())
                .into_bytes(),
            _ => contenu.to_vec(),
        };
        ecrire(&destination, &contenu)?;
    }
    let ajouts = projet.dossier.join("android");
    if ajouts.is_dir() {
        copier(&ajouts, dossier)?;
    }
    Ok(())
}

fn copier(source: &Path, destination: &Path) -> Resultat {
    for entree in std::fs::read_dir(source).map_err(|e| e.to_string())?.flatten() {
        let cible = destination.join(entree.file_name());
        if entree.path().is_dir() {
            copier(&entree.path(), &cible)?;
        } else {
            ecrire(&cible, &std::fs::read(entree.path()).map_err(|e| e.to_string())?)?;
        }
    }
    Ok(())
}

/// Protège un texte pour une chaîne Kotlin, puis pour une ressource Android.
fn chaine(texte: &str) -> String {
    texte.replace('\\', "").replace('\'', "\\\\'").replace('"', "\\\\\\\"").replace('$', "\\$").replace('\n', " ")
}

/// Un dessin clair sur un fond sombre, et l'inverse.
fn trait_visible(couleur: &str) -> &'static str {
    let c = u32::from_str_radix(&couleur[1..], 16).unwrap_or(0);
    let clarte = (c >> 16 & 255) * 299 + (c >> 8 & 255) * 587 + (c & 255) * 114;
    if clarte > 140_000 {
        "#14212B"
    } else {
        "#FFFFFF"
    }
}

fn reglage(ndk: &Path, cible: &str, prefixe: &str) -> Resultat<(String, String)> {
    let (systeme, suffixe) = match std::env::consts::OS {
        "macos" => ("darwin-x86_64", ""),
        "windows" => ("windows-x86_64", ".cmd"),
        _ => ("linux-x86_64", ""),
    };
    let outil = ndk.join("toolchains/llvm/prebuilt").join(systeme).join("bin").join(format!("{prefixe}-clang{suffixe}"));
    if !outil.exists() {
        return Err(format!("compilateur du NDK introuvable : {}", outil.display()));
    }
    Ok((variable(cible, "LINKER"), outil.display().to_string()))
}

/// Les téléphones récents demandent des bibliothèques alignées sur 16 Ko.
fn pages_16k(cible: &str) -> (String, String) {
    (variable(cible, "RUSTFLAGS"), "-C link-arg=-Wl,-z,max-page-size=16384".into())
}

fn variable(cible: &str, nom: &str) -> String {
    format!("CARGO_TARGET_{}_{nom}", cible.to_uppercase().replace('-', "_"))
}

pub fn lancer() -> Resultat {
    let adb = adb()?;
    let etat = lire(Command::new(&adb).arg("get-state"))
        .map_err(|_| "branche un seul téléphone Android avec le débogage USB activé, ou démarre un émulateur.")?;
    if etat != "device" {
        return Err("le téléphone n'est pas prêt. Accepte le débogage USB sur son écran.".into());
    }
    let abi = lire(Command::new(&adb).args(["shell", "getprop", "ro.product.cpu.abi"]))?;
    let apk = construire(Some(&abi))?;
    let projet = Projet::lire()?;
    executer(Command::new(&adb).args(["install", "-r"]).arg(&apk))?;
    executer(Command::new(&adb).args(["shell", "am", "start", "-n", &format!("{}/prust.MainActivity", projet.id)]))?;
    println!("{} est lancée sur le téléphone.", projet.nom);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protege_les_textes() {
        assert_eq!(chaine("L'app"), r"L\\'app");
        assert_eq!(chaine("Prix $"), r"Prix \$");
        assert_eq!(trait_visible("#FFC91F"), "#14212B");
        assert_eq!(trait_visible("#0E4B33"), "#FFFFFF");
    }
}
