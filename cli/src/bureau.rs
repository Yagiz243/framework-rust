//! `p-rust build windows` et `p-rust run windows` : une vraie application d'ordinateur, en un seul fichier.
use crate::nouveau::ecrire;
use crate::outils::executer;
use crate::projet::Projet;
use crate::Resultat;
use std::path::{Path, PathBuf};
use std::process::Command;

const MODELE: &str = include_str!("../modeles/bureau/Cargo.toml");
const REGLAGES: &str = include_str!("../modeles/bureau/config.toml");
const PREPARATION: &str = include_str!("../modeles/bureau/build.rs");
const FENETRE: &str = include_str!("../modeles/bureau/src/main.rs");

/// `windows` demande un PC sous Windows ; `desktop` fabrique pour l'ordinateur où l'on est.
pub fn systeme(nom: &str) -> Resultat {
    if nom == "linux" && !cfg!(target_os = "linux") {
        return Err("La version Linux se fabrique sur un ordinateur sous Linux. Sans Linux, GitHub peut le faire (voir le guide).".into());
    }
    if nom == "windows" && !cfg!(windows) {
        return Err("il faut un ordinateur sous Windows pour fabriquer un .exe. Sans PC, GitHub peut le faire (voir le guide).".into());
    }
    Ok(())
}

pub fn construire() -> Resultat<PathBuf> {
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
    let mut reglages = format!("const NOM: &str = {};\nconst ID: &str = {};\n", texte(&projet.nom), texte(&projet.id));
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
    executer(
        Command::new("cargo").args(["build", "--release", "--target-dir"]).arg(&cible).current_dir(&dossier),
    )?;
    let fabrique = cible.join("release").join(format!("bureau{}", std::env::consts::EXE_SUFFIX));
    let fini = projet.sortie().join(format!("{}{}", nom_de_fichier(&projet.nom), std::env::consts::EXE_SUFFIX));
    std::fs::copy(&fabrique, &fini).map_err(|e| {
        format!("impossible d'écrire {} : {e}. Si l'application est ouverte, ferme-la.", fini.display())
    })?;
    Ok(fini)
}

pub fn lancer() -> Resultat {
    let programme = construire()?;
    println!("\n{} s'ouvre. Ferme sa fenêtre pour revenir ici.", programme.display());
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
}
