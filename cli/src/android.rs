//! `p-rust build android` et `p-rust run android`
use crate::nouveau::ecrire;
use crate::outils::{adb, executer, java, lire, ndk, sdk};
use crate::projet::{copier, Projet};
use crate::Resultat;
use std::path::{Path, PathBuf};
use std::process::Command;

const FICHIERS: [(&str, &[u8]); 30] = [
    ("app/build.gradle.kts", include_bytes!("../modeles/android/app/build.gradle.kts")),
    ("app/src/main/AndroidManifest.xml", include_bytes!("../modeles/android/app/src/main/AndroidManifest.xml")),
    ("app/src/main/java/prust/Browser.kt", include_bytes!("../modeles/android/app/src/main/java/prust/Browser.kt")),
    ("app/src/main/java/prust/Device.kt", include_bytes!("../modeles/android/app/src/main/java/prust/Device.kt")),
    ("app/src/main/java/prust/Form.kt", include_bytes!("../modeles/android/app/src/main/java/prust/Form.kt")),
    ("app/src/main/java/prust/Kit.kt", include_bytes!("../modeles/android/app/src/main/java/prust/Kit.kt")),
    ("app/src/main/java/prust/Live.kt", include_bytes!("../modeles/android/app/src/main/java/prust/Live.kt")),
    ("app/src/main/java/prust/MainActivity.kt", include_bytes!("../modeles/android/app/src/main/java/prust/MainActivity.kt")),
    ("app/src/main/java/prust/Media.kt", include_bytes!("../modeles/android/app/src/main/java/prust/Media.kt")),
    ("app/src/main/java/prust/Native.kt", include_bytes!("../modeles/android/app/src/main/java/prust/Native.kt")),
    ("app/src/main/java/prust/Network.kt", include_bytes!("../modeles/android/app/src/main/java/prust/Network.kt")),
    ("app/src/main/java/prust/Parts.kt", include_bytes!("../modeles/android/app/src/main/java/prust/Parts.kt")),
    ("app/src/main/java/prust/PinMap.kt", include_bytes!("../modeles/android/app/src/main/java/prust/PinMap.kt")),
    ("app/src/main/res/drawable/icon_background.xml", include_bytes!("../modeles/android/app/src/main/res/drawable/icon_background.xml")),
    ("app/src/main/res/drawable/icon_foreground.xml", include_bytes!("../modeles/android/app/src/main/res/drawable/icon_foreground.xml")),
    ("app/src/main/res/drawable/icon_notification.xml", include_bytes!("../modeles/android/app/src/main/res/drawable/icon_notification.xml")),
    ("app/src/main/res/font/figtree_400.ttf", include_bytes!("../modeles/android/app/src/main/res/font/figtree_400.ttf")),
    ("app/src/main/res/font/figtree_600.ttf", include_bytes!("../modeles/android/app/src/main/res/font/figtree_600.ttf")),
    ("app/src/main/res/font/figtree_700.ttf", include_bytes!("../modeles/android/app/src/main/res/font/figtree_700.ttf")),
    ("app/src/main/res/font/figtree_800.ttf", include_bytes!("../modeles/android/app/src/main/res/font/figtree_800.ttf")),
    ("app/src/main/res/mipmap-anydpi-v26/ic_launcher.xml", include_bytes!("../modeles/android/app/src/main/res/mipmap-anydpi-v26/ic_launcher.xml")),
    ("app/src/main/res/xml/camera.xml", include_bytes!("../modeles/android/app/src/main/res/xml/camera.xml")),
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
    assembler(&Projet::lire()?, seulement, None)
}

const AIDE_CLE: &str = "pour le Play Store, il faut ta clé de signature. Indique-la avec :
  P_RUST_CLE               le fichier de la clé
  P_RUST_CLE_ALIAS         son alias
  P_RUST_CLE_MOT_DE_PASSE  son mot de passe
Pour créer une clé, voir « Publier sur le Play Store » dans le guide.";

/// Fabrique le fichier AAB demandé par le Play Store, signé avec la clé du développeur.
pub fn construire_play() -> Resultat<PathBuf> {
    let projet = Projet::lire()?;
    if projet.id.starts_with("com.exemple.") {
        return Err(format!("change l'identifiant « {} » dans Cargo.toml : il est définitif après la publication.", projet.id));
    }
    let lire = |nom: &str| std::env::var(nom).ok().filter(|v| !v.is_empty()).ok_or(AIDE_CLE);
    lire("P_RUST_CLE_ALIAS")?;
    lire("P_RUST_CLE_MOT_DE_PASSE")?;
    let cle = std::path::absolute(lire("P_RUST_CLE")?).map_err(|e| e.to_string())?;
    if !cle.is_file() {
        return Err(format!("clé introuvable : {}", cle.display()));
    }
    assembler(&projet, None, Some(&cle))
}

fn assembler(projet: &Projet, seulement: Option<&str>, cle: Option<&Path>) -> Resultat<PathBuf> {
    let (sdk, ndk) = (sdk()?, ndk()?);
    let dossier = projet.sortie().join("android").join(&projet.paquet);
    preparer(projet, &dossier)?;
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

    println!("Fabrication pour Android (la première fois est longue)…");
    let mut gradle = if cfg!(windows) {
        Command::new(dossier.join("gradlew.bat"))
    } else {
        let mut sh = Command::new("sh");
        sh.arg("gradlew");
        sh
    };
    gradle.args(["--console=plain", "--quiet", if cle.is_some() { "bundleRelease" } else { "assembleRelease" }]).current_dir(&dossier).env("ANDROID_HOME", &sdk);
    if let Some(java) = java() {
        gradle.env("JAVA_HOME", java);
    }
    match cle {
        Some(cle) => gradle.env("P_RUST_CLE", cle),
        None => gradle.env_remove("P_RUST_CLE"),
    };
    executer(&mut gradle)?;
    let (fabrique, extension) = match cle {
        Some(_) => ("app/build/outputs/bundle/release/app-release.aab", "aab"),
        None => ("app/build/outputs/apk/release/app-release.apk", "apk"),
    };
    let sortie = projet.sortie().join(format!("{}.{extension}", projet.paquet));
    std::fs::copy(dossier.join(fabrique), &sortie).map_err(|e| e.to_string())?;
    Ok(sortie)
}

/// Écrit le projet Gradle, puis les fichiers du dossier `android/` de l'application par-dessus.
fn preparer(projet: &Projet, dossier: &Path) -> Resultat {
    for (chemin, contenu) in FICHIERS {
        let destination = dossier.join(chemin);
        let contenu = match std::str::from_utf8(contenu) {
            Ok(texte) if texte.contains('@') && !chemin.starts_with("gradlew") => texte
                .replace("@NOM@", &chaine(&projet.nom))
                .replace("@ID@", &projet.id)
                .replace("<!--@PERMISSIONS@-->", &projet.permissions)
                .replace("@COULEUR@", &projet.couleur)
                .replace("@TRAIT@", trait_visible(&projet.couleur))
                .replace("@VERSION@", &chaine(&projet.version))
                .replace("@CODE@", &projet.code.to_string())
                .into_bytes(),
            _ => contenu.to_vec(),
        };
        ecrire(&destination, &contenu)?;
    }
    if let Some(icone) = &projet.icone {
        // Android découpe l'icône en rond ou en carré arrondi : l'image reste au centre, sur la couleur de l'application.
        let res = dossier.join("app/src/main/res");
        ecrire(&res.join("drawable-nodpi/icon_image.png"), icone)?;
        ecrire(
            &res.join("drawable/icon_foreground.xml"),
            b"<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<inset xmlns:android=\"http://schemas.android.com/apk/res/android\" android:drawable=\"@drawable/icon_image\" android:inset=\"12dp\" />\n",
        )?;
    }
    let ajouts = projet.dossier.join("android");
    if ajouts.is_dir() {
        copier(&ajouts, dossier)?;
    }
    Ok(())
}

/// Protège un texte pour une chaîne Kotlin, puis pour une ressource Android.
fn chaine(texte: &str) -> String {
    texte.replace('\\', "").replace('\'', "\\\\'").replace('"', "\\\\\\\"").replace('$', "\\$").replace('\n', " ")
}

/// Un dessin clair sur un fond sombre, et l'inverse.
pub fn trait_visible(couleur: &str) -> &'static str {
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
