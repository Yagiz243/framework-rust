//! Les programmes dont P-Rust a besoin : Rust, le SDK Android, Java.
use crate::Resultat;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Lance un programme et s'arrête s'il échoue.
pub fn executer(commande: &mut Command) -> Resultat {
    let nom = commande.get_program().to_string_lossy().into_owned();
    match commande.status() {
        Ok(statut) if statut.success() => Ok(()),
        Ok(_) => Err(format!("{nom} a échoué (voir les messages au-dessus).")),
        Err(e) => Err(format!("impossible de lancer {nom} : {e}")),
    }
}

/// Lance un programme et rend ce qu'il écrit.
pub fn lire(commande: &mut Command) -> Resultat<String> {
    let nom = commande.get_program().to_string_lossy().into_owned();
    let sortie = commande.output().map_err(|e| format!("impossible de lancer {nom} : {e}"))?;
    if sortie.status.success() {
        Ok(String::from_utf8_lossy(&sortie.stdout).trim().to_string())
    } else {
        Err(String::from_utf8_lossy(&sortie.stderr).trim().to_string())
    }
}

/// Ajoute une cible à Rust si elle manque, par exemple WebAssembly.
pub fn cible(nom: &str) -> Resultat {
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".into());
    let racine = lire(Command::new(rustc).args(["--print", "sysroot"]))?;
    if Path::new(&racine).join("lib/rustlib").join(nom).join("lib").exists() {
        return Ok(());
    }
    println!("Ajout de la cible Rust {nom}…");
    executer(Command::new("rustup").args(["target", "add", nom]))
}

fn dossier_personnel() -> Option<PathBuf> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from)
}

pub fn sdk() -> Resultat<PathBuf> {
    let declares = ["ANDROID_HOME", "ANDROID_SDK_ROOT"].into_iter().filter_map(std::env::var_os).map(PathBuf::from);
    let habituels = dossier_personnel().into_iter().flat_map(|d| {
        [d.join("Android/Sdk"), d.join("Library/Android/sdk"), d.join("AppData/Local/Android/Sdk")]
    });
    declares.chain(habituels).find(|d| d.is_dir()).ok_or_else(|| {
        "SDK Android introuvable. Installe Android Studio, ou laisse GitHub fabriquer l'APK (voir le guide).".into()
    })
}

pub fn ndk() -> Resultat<PathBuf> {
    let declares = ["ANDROID_NDK_LATEST_HOME", "ANDROID_NDK_HOME"].into_iter().filter_map(std::env::var_os);
    if let Some(d) = declares.map(PathBuf::from).find(|d| d.is_dir()) {
        return Ok(d);
    }
    // Le plus récent : « 27.2.1 » passe après « 9.0.0 » car on compare les nombres.
    let numero = |d: &PathBuf| -> Vec<u32> {
        let nom = d.file_name().unwrap_or_default().to_string_lossy().into_owned();
        nom.split('.').map(|n| n.parse().unwrap_or(0)).collect()
    };
    let dossiers = std::fs::read_dir(sdk()?.join("ndk")).into_iter().flatten().flatten().map(|e| e.path());
    dossiers.max_by_key(numero).ok_or_else(|| {
        "NDK Android introuvable. Dans Android Studio : SDK Manager > SDK Tools > NDK (Side by side).".into()
    })
}

/// Java : celui du système, ou celui livré avec Android Studio.
pub fn java() -> Option<PathBuf> {
    let declare = std::env::var_os("JAVA_HOME").map(PathBuf::from);
    let habituels = [
        "/Applications/Android Studio.app/Contents/jbr/Contents/Home",
        "/opt/android-studio/jbr",
        "/usr/local/android-studio/jbr",
        "/snap/android-studio/current/jbr",
        "C:/Program Files/Android/Android Studio/jbr",
    ];
    declare.into_iter().chain(habituels.map(PathBuf::from)).find(|d| d.is_dir())
}

pub fn adb() -> Resultat<PathBuf> {
    let adb = sdk()?.join("platform-tools").join(if cfg!(windows) { "adb.exe" } else { "adb" });
    if adb.exists() {
        Ok(adb)
    } else {
        Err("adb introuvable. Installe « Android SDK Platform-Tools » dans Android Studio.".into())
    }
}

pub fn verifier() -> Resultat {
    fn ligne(nom: &str, resultat: Resultat<String>) {
        match resultat {
            Ok(detail) => println!("  ok       {nom} : {detail}"),
            Err(aide) => println!("  manque   {nom} : {aide}"),
        }
    }
    let chemin = |r: Resultat<PathBuf>| r.map(|d| d.display().to_string());
    println!("Pour le web :");
    ligne("Rust", lire(Command::new("rustc").arg("--version")).map_err(|_| "installe-le depuis https://rustup.rs".into()));
    println!("Pour fabriquer un APK sur cet ordinateur :");
    ligne("SDK Android", chemin(sdk()));
    ligne("NDK Android", chemin(ndk()));
    let java = java().map(|d| d.display().to_string());
    let systeme = || Command::new("java").arg("-version").output().ok().filter(|s| s.status.success());
    ligne("Java 17", java.or_else(|| systeme().map(|_| "celui du système".into())).ok_or("installe Android Studio, qui le contient".into()));
    ligne("adb", chemin(adb()));
    if cfg!(windows) {
        println!("Pour fabriquer un .exe :");
        // Rust pour Windows a besoin de l'éditeur de liens de Microsoft.
        let outils = std::env::var_os("ProgramFiles(x86)")
            .map(|d| PathBuf::from(d).join("Microsoft Visual Studio/Installer/vswhere.exe"))
            .filter(|p| p.exists())
            .and_then(|p| {
                let composant = "Microsoft.VisualStudio.Component.VC.Tools.x86.x64";
                lire(Command::new(p).args(["-latest", "-products", "*", "-requires", composant, "-property", "displayName"])).ok()
            })
            .filter(|nom| !nom.is_empty());
        ligne("Outils C++ de Microsoft", outils.ok_or("installe « Build Tools pour Visual Studio », avec « Développement Desktop en C++ »".into()));
    }
    if cfg!(target_os = "macos") {
        println!("Pour iPhone :");
        let xcode = lire(Command::new("xcodebuild").arg("-version")).map(|v| v.replace('\n', ", "));
        ligne("Xcode", xcode.map_err(|_| "installe-le depuis l'App Store".into()));
    }
    Ok(())
}
