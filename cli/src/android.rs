//! `p-rust build android` et `p-rust run android`
use crate::nouveau::ecrire;
use crate::outils::{adb, executer, java, lire, ndk, sdk};
use crate::projet::{copier, Projet};
use crate::Resultat;
use std::path::{Path, PathBuf};
use std::process::Command;

const FICHIERS: [(&str, &[u8]); 33] = [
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
    ("app/src/main/java/prust/Films.kt", include_bytes!("../modeles/android/app/src/main/java/prust/Films.kt")),
    ("app/src/main/java/prust/Network.kt", include_bytes!("../modeles/android/app/src/main/java/prust/Network.kt")),
    ("app/src/main/java/prust/Parts.kt", include_bytes!("../modeles/android/app/src/main/java/prust/Parts.kt")),
    ("app/src/main/java/prust/PinMap.kt", include_bytes!("../modeles/android/app/src/main/java/prust/PinMap.kt")),
    ("app/src/main/java/prust/Call.kt", include_bytes!("../modeles/android/app/src/main/java/prust/Call.kt")),
    ("app/src/main/java/prust/Push.kt", include_bytes!("../modeles/android/app/src/main/java/prust/Push.kt")),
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

/// Le canal et l'icône des notifications que Firebase montre quand l'application est fermée.
const PUSH: &str = "<meta-data android:name=\"com.google.firebase.messaging.default_notification_channel_id\" android:value=\"general\" />
        <meta-data android:name=\"com.google.firebase.messaging.default_notification_icon\" android:resource=\"@drawable/icon_notification\" />";

/// Sans Firebase, l'application n'emporte pas sa bibliothèque.
const SANS_PUSH: &[u8] = b"package prust

import android.content.Context

object Push {
    fun token(context: Context, answer: (String?) -> Unit) = answer(null)
}
";

/// Garde le micro ouvert pendant un appel.
const APPELS: &str = "<service android:name=\"prust.CallService\" android:exported=\"false\" android:foregroundServiceType=\"microphone\" />";

/// Sans `permissions = ["calls"]`, l'application n'emporte pas la bibliothèque des appels, qui est lourde.
const SANS_APPELS: &[u8] = b"package prust

import android.annotation.SuppressLint
import android.content.Context
import org.json.JSONObject

@SuppressLint(\"StaticFieldLeak\")
object Call {
    val KINDS = setOf(\"call\", \"call_signal\", \"mute_call\", \"call_speaker\", \"hang_up\", \"ring\")
    lateinit var context: Context

    fun handle(id: Int, request: JSONObject) {
        if (request.getString(\"kind\") == \"call\") Bridge.onMain { Bridge.reply(id, 3) }
    }

    fun channel(context: Context) = Unit
}
";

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

const AIDE_CLE: &str = "Google Play needs your signing key. Give it with:
  P_RUST_KEY           the key file
  P_RUST_KEY_ALIAS     its alias
  P_RUST_KEY_PASSWORD  its password
To create a key, see https://yagiz243.github.io/p-rust-docs/en/android.html";

/// La clé, son alias et son mot de passe. Les anciens noms, en français, marchent encore.
fn signature() -> Resultat<(String, String, String)> {
    let lire = |nom: &str, ancien: &str| {
        [nom, ancien].iter().find_map(|n| std::env::var(n).ok().filter(|v| !v.is_empty())).ok_or(AIDE_CLE)
    };
    Ok((lire("P_RUST_KEY", "P_RUST_CLE")?, lire("P_RUST_KEY_ALIAS", "P_RUST_CLE_ALIAS")?, lire("P_RUST_KEY_PASSWORD", "P_RUST_CLE_MOT_DE_PASSE")?))
}

/// Fabrique le fichier AAB demandé par le Play Store, signé avec la clé du développeur.
pub fn construire_play() -> Resultat<PathBuf> {
    let projet = Projet::lire()?;
    if projet.id.starts_with("com.example.") || projet.id.starts_with("com.exemple.") {
        return Err(format!("change the identifier \"{}\" in Cargo.toml: it is permanent once published.", projet.id));
    }
    let (cle, _, _) = signature()?;
    let cle = std::path::absolute(cle).map_err(|e| e.to_string())?;
    if !cle.is_file() {
        return Err(format!("key not found: {}", cle.display()));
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
        println!("Compiling Rust for {abi}…");
        let sortie = projet.compiler(cible, &[reglage(&ndk, cible, prefixe)?, pages_16k(cible)])?;
        let source = sortie.join(format!("lib{}.so", projet.bibliotheque));
        let contenu = std::fs::read(&source).map_err(|e| format!("{} : {e}", source.display()))?;
        ecrire(&bibliotheques.join(abi).join("libapp.so"), &contenu)?;
    }

    println!("Building for Android (the first time is slow)…");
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
        Some(cle) => {
            let (_, alias, mot_de_passe) = signature()?;
            gradle.env("P_RUST_KEY", cle).env("P_RUST_KEY_ALIAS", alias).env("P_RUST_KEY_PASSWORD", mot_de_passe)
        }
        None => gradle.env_remove("P_RUST_KEY"),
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
    let appels = projet.declarations.iter().any(|d| d == "calls");
    for (chemin, contenu) in FICHIERS {
        let destination = dossier.join(chemin);
        let contenu = if !appels && chemin.ends_with("/Call.kt") { SANS_APPELS } else { contenu };
        let contenu = if projet.firebase.is_empty() && chemin.ends_with("/Push.kt") { SANS_PUSH } else { contenu };
        let contenu = match std::str::from_utf8(contenu) {
            Ok(texte) if texte.contains('@') && !chemin.starts_with("gradlew") => texte
                .replace("@NOM@", &chaine(&projet.nom))
                .replace("@ID@", &projet.id)
                .replace("@LANGUE@", &projet.langue)
                .replace("<!--@PERMISSIONS@-->", &projet.permissions)
                .replace("//@PUSH_VALUES@", &projet.firebase)
                .replace("//@PUSH_LIBRARY@", if projet.firebase.is_empty() { "" } else { "implementation(\"com.google.firebase:firebase-messaging:24.1.0\")\n    // Firebase amène une version trop ancienne, qui gêne les demandes d'autorisation.\n    implementation(\"androidx.fragment:fragment:1.8.5\")" })
                .replace("<!--@PUSH@-->", if projet.firebase.is_empty() { "" } else { PUSH })
                .replace("//@CALLS_LIBRARY@", if appels { "implementation(\"io.getstream:stream-webrtc-android:1.3.10\")" } else { "" })
                // La bibliothèque des appels pèse 11 Mo par processeur : seulement ceux de l'application, et compressée.
                .replace("//@CALLS_FILTER@", if appels { "ndk { abiFilters += listOf(\"arm64-v8a\", \"armeabi-v7a\", \"x86_64\") }" } else { "" })
                .replace("//@CALLS_PACKING@", if appels { "packaging { jniLibs { useLegacyPackaging = true } }" } else { "" })
                .replace("<!--@CALLS@-->", if appels { APPELS } else { "" })
                .replace("<!--@LINKS@-->", &projet.liens)
                // Un lien revient dans l'application déjà ouverte, au lieu d'en ouvrir une seconde.
                .replace("@LAUNCH@", if projet.liens.is_empty() && projet.firebase.is_empty() { "standard" } else { "singleTask" })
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
        return Err(format!("NDK compiler not found: {}", outil.display()));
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
        .map_err(|_| "connect a single Android phone with USB debugging turned on, or start an emulator.")?;
    if etat != "device" {
        return Err("the phone is not ready. Accept USB debugging on its screen.".into());
    }
    let abi = lire(Command::new(&adb).args(["shell", "getprop", "ro.product.cpu.abi"]))?;
    let apk = construire(Some(&abi))?;
    let projet = Projet::lire()?;
    executer(Command::new(&adb).args(["install", "-r"]).arg(&apk))?;
    executer(Command::new(&adb).args(["shell", "am", "start", "-n", &format!("{}/prust.MainActivity", projet.id)]))?;
    println!("{} is running on the phone.", projet.nom);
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
