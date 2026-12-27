//! `p-rust new`
use crate::Resultat;
use std::path::Path;

const DEPOT: &str = "https://github.com/Yagiz243/p-rust";

struct Modele {
    nom: &'static str,
    /// Son nom avant le passage à l'anglais.
    ancien: &'static str,
    couleur: &'static str,
    permissions: &'static str,
    fichiers: &'static [(&'static str, &'static str)],
}

const MODELES: [Modele; 6] = [
    Modele {
        nom: "starter",
        ancien: "depart",
        couleur: "#2447D6",
        permissions: "",
        fichiers: &[("src/lib.rs", include_str!("../modeles/depart/lib.rs"))],
    },
    Modele {
        nom: "counter",
        ancien: "compteur",
        couleur: "#FFC91F",
        permissions: "",
        fichiers: &[("src/lib.rs", include_str!("../modeles/exemples/counter.rs"))],
    },
    Modele {
        nom: "todo",
        ancien: "taches",
        couleur: "#FFC91F",
        permissions: "",
        fichiers: &[("src/lib.rs", include_str!("../modeles/exemples/todo.rs"))],
    },
    Modele {
        nom: "booking",
        ancien: "formulaire",
        couleur: "#0B6E8F",
        permissions: "",
        fichiers: &[("src/lib.rs", include_str!("../modeles/exemples/booking.rs"))],
    },
    Modele {
        nom: "phone",
        ancien: "telephone",
        couleur: "#5B2A86",
        permissions: r#""notifications", "location""#,
        fichiers: &[("src/lib.rs", include_str!("../modeles/exemples/phone.rs"))],
    },
    Modele {
        nom: "shop",
        ancien: "boutique",
        couleur: "#0E4B33",
        permissions: "",
        fichiers: &[
            ("src/lib.rs", include_str!("../modeles/exemples/shop/lib.rs")),
            ("src/art.rs", include_str!("../modeles/exemples/shop/art.rs")),
            (
                "android/app/src/main/res/drawable/icon_foreground.xml",
                include_str!("../modeles/exemples/shop/icon_foreground.xml"),
            ),
        ],
    },
];

/// Les noms que Rust ou Cargo refusent, et ceux de nos dépendances.
const RESERVES: [&str; 20] = [
    "test", "core", "std", "alloc", "self", "super", "crate", "type", "match", "move", "loop", "impl", "enum",
    "struct", "trait", "p-rust", "p_rust", "serde", "serde_json", "app",
];

fn verifier_nom(nom: &str) -> Resultat {
    let correct = nom.starts_with(|c: char| c.is_ascii_lowercase())
        && nom.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_');
    if !correct {
        return Err(format!("\"{nom}\" does not work: use lowercase letters without accents, digits and hyphens, like my-app."));
    }
    if RESERVES.contains(&nom) {
        return Err(format!("\"{nom}\" is a reserved name. Try my-{nom}."));
    }
    Ok(())
}

/// mon-app devient « Mon app ».
fn titre(nom: &str) -> String {
    let phrase = nom.replace(['-', '_'], " ");
    let mut lettres = phrase.chars();
    lettres.next().map(|c| c.to_ascii_uppercase().to_string() + lettres.as_str()).unwrap_or_default()
}

fn cargo_toml(nom: &str, modele: &Modele, framework: Option<&str>) -> String {
    let source = match framework {
        // {:?} ajoute les guillemets et protège les barres obliques inversées de Windows.
        Some(chemin) => format!("{{ path = {chemin:?} }}"),
        None => format!("{{ git = \"{DEPOT}\" }}"),
    };
    format!(
        r#"[package]
name = "{nom}"
version = "0.1.0"
edition = "2021"
publish = false

[lib]
crate-type = ["cdylib", "rlib"]

[dependencies]
p-rust = {source}
serde = {{ version = "1", features = ["derive"] }}
serde_json = "1"

[package.metadata.p-rust]
name = "{titre}"
# Unique identifier of the app. Change "example" before publishing it.
id = "com.example.{id}"
# Background of the icon.
color = "{couleur}"
description = ""
# What the app will ask the user: "notifications", "location", "microphone".
permissions = [{permissions}]

[profile.release]
opt-level = "z"
lto = true
panic = "abort"
strip = true

[workspace]
"#,
        couleur = modele.couleur,
        permissions = modele.permissions,
        titre = titre(nom),
        id = nom.replace('-', "_"),
    )
}

pub fn creer(args: &[&str]) -> Resultat {
    let (mut nom, mut modele, mut framework) = (None, "starter", None);
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match *arg {
            "--template" | "--modele" => modele = args.next().ok_or("--template expects a name.")?,
            "--framework" => framework = Some(*args.next().ok_or("--framework expects a folder.")?),
            option if option.starts_with('-') => return Err(format!("unknown option: {option}")),
            texte if nom.is_none() => nom = Some(texte),
            texte => return Err(format!("\"{texte}\" is one word too many. The name must be a single word, like my-app.")),
        }
    }
    let nom = nom.ok_or("give a name: p-rust new my-app")?;
    verifier_nom(nom)?;
    let modele = MODELES.iter().find(|m| m.nom == modele || m.ancien == modele).ok_or_else(|| {
        let noms: Vec<_> = MODELES.iter().map(|m| m.nom).collect();
        format!("unknown template \"{modele}\". Choose from: {}.", noms.join(", "))
    })?;
    let framework = match framework {
        Some(chemin) => {
            let absolu = std::path::absolute(chemin).map_err(|e| e.to_string())?;
            if !absolu.join("Cargo.toml").exists() {
                return Err(format!("{} does not contain P-Rust.", absolu.display()));
            }
            Some(absolu.to_string_lossy().into_owned())
        }
        None => None,
    };
    let dossier = Path::new(nom);
    if dossier.exists() {
        return Err(format!("the folder {nom} already exists."));
    }

    let cargo = cargo_toml(nom, modele, framework.as_deref());
    let lisez_moi = include_str!("../modeles/depart/README.md").replace("@NOM@", &titre(nom));
    let communs = [
        ("Cargo.toml", cargo.as_str()),
        ("README.md", &lisez_moi),
        ("AGENTS.md", include_str!("../modeles/depart/AGENTS.md")),
        (".gitignore", "/target\n*.jks\n"),
        (".github/workflows/android.yml", include_str!("../modeles/depart/android.yml")),
    ];
    for (chemin, contenu) in communs.iter().chain(modele.fichiers) {
        ecrire(&dossier.join(chemin), contenu.as_bytes())?;
    }
    println!("App created in {nom}/\n\n  cd {nom}\n  p-rust run web\n");
    Ok(())
}

/// Écrit un fichier et crée les dossiers qui manquent.
pub fn ecrire(chemin: &Path, contenu: &[u8]) -> Resultat {
    let erreur = |e: std::io::Error| format!("cannot write {}: {e}", chemin.display());
    if let Some(parent) = chemin.parent() {
        std::fs::create_dir_all(parent).map_err(erreur)?;
    }
    std::fs::write(chemin, contenu).map_err(erreur)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verifie_les_noms() {
        assert!(verifier_nom("mon-app2").is_ok());
        for mauvais in ["Mon-app", "2app", "été", "mon app", "", "test", "../x"] {
            assert!(verifier_nom(mauvais).is_err(), "{mauvais}");
        }
        assert_eq!(titre("mon-app"), "Mon app");
    }
}
