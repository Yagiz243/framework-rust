//! Le projet du dossier courant, lu avec `cargo metadata`.
use crate::nouveau::ecrire;
use crate::outils::lire;
use crate::Resultat;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct Projet {
    /// Le nom du paquet, par exemple `mon-app`.
    pub paquet: String,
    /// Le nom de la bibliothèque compilée, par exemple `mon_app`.
    pub bibliotheque: String,
    pub dossier: PathBuf,
    pub cible: PathBuf,
    pub nom: String,
    pub id: String,
    pub couleur: String,
    /// L'icône de l'application : un PNG carré, de 512 pixels ou plus.
    pub icone: Option<Vec<u8>>,
    pub description: String,
    pub version: String,
    pub code: u32,
    /// Les lignes à mettre dans le manifeste Android.
    pub permissions: String,
    /// Les mêmes, telles qu'écrites dans Cargo.toml.
    pub declarations: Vec<String>,
}

impl Projet {
    pub fn lire() -> Resultat<Self> {
        let ici = std::env::current_dir().map_err(|e| e.to_string())?;
        let json = lire(Command::new("cargo").args(["metadata", "--format-version", "1", "--no-deps"]))
            .map_err(|e| format!("ce dossier n'est pas un projet Rust.\n{e}"))?;
        let meta: Value = serde_json::from_str(&json).map_err(|e| e.to_string())?;
        // Dans un espace de travail, on prend le paquet dont le dossier contient le dossier courant.
        let paquet = meta["packages"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|p| {
                let dossier = Path::new(p["manifest_path"].as_str().unwrap_or_default()).parent();
                dossier.is_some_and(|d| ici.starts_with(d) && !p["metadata"]["p-rust"].is_null())
            })
            .ok_or("ce dossier n'est pas une application P-Rust. Va dans son dossier, ou crée-la avec « p-rust new ».")?;
        let texte = |cle: &str, defaut: &str| {
            paquet["metadata"]["p-rust"][cle].as_str().unwrap_or(defaut).to_string()
        };
        let bibliotheque = paquet["targets"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|c| c["crate_types"].as_array().is_some_and(|t| t.iter().any(|t| t == "cdylib")))
            .and_then(|c| c["name"].as_str())
            .ok_or("il manque crate-type = [\"cdylib\", \"rlib\"] dans Cargo.toml.")?;
        let version = paquet["version"].as_str().unwrap_or("0.1.0").to_string();
        let manifeste = Path::new(paquet["manifest_path"].as_str().unwrap_or_default());
        let nom_paquet = paquet["name"].as_str().unwrap_or_default().to_string();
        let projet = Projet {
            nom: texte("nom", &nom_paquet),
            id: texte("id", ""),
            couleur: texte("couleur", "#2447D6"),
            icone: match paquet["metadata"]["p-rust"]["icone"].as_str() {
                None => None,
                Some(chemin) => {
                    let contenu = std::fs::read(manifeste.with_file_name(chemin)).map_err(|e| format!("icône « {chemin} » : {e}"))?;
                    if !contenu.starts_with(b"\x89PNG") {
                        return Err(format!("l'icône « {chemin} » doit être une image PNG."));
                    }
                    Some(contenu)
                }
            },
            description: texte("description", ""),
            bibliotheque: bibliotheque.replace('-', "_"),
            dossier: manifeste.parent().unwrap_or(Path::new(".")).to_path_buf(),
            cible: PathBuf::from(meta["target_directory"].as_str().unwrap_or("target")),
            code: code_version(&version),
            permissions: permissions(&paquet["metadata"]["p-rust"]["permissions"])?,
            declarations: paquet["metadata"]["p-rust"]["permissions"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|p| p.as_str().map(String::from))
                .collect(),
            version,
            paquet: nom_paquet,
        };
        if !id_valide(&projet.id) {
            return Err(format!("identifiant « {} » invalide. Exemple : com.exemple.mon_app", projet.id));
        }
        if !couleur_valide(&projet.couleur) {
            return Err(format!("couleur « {} » invalide. Exemple : #2447D6", projet.couleur));
        }
        Ok(projet)
    }

    /// Le dossier où P-Rust range ce qu'il fabrique.
    pub fn sortie(&self) -> PathBuf {
        self.cible.join("p-rust")
    }

    pub fn compiler(&self, cible: &str, reglages: &[(String, String)]) -> Resultat<PathBuf> {
        crate::outils::cible(cible)?;
        crate::outils::executer(
            Command::new("cargo")
                .args(["build", "--release", "--lib", "--package", &self.paquet, "--target", cible])
                .current_dir(&self.dossier)
                .envs(reglages.iter().cloned()),
        )?;
        Ok(self.cible.join(cible).join("release"))
    }
}

/// Copie un dossier entier, par-dessus ce qui existe.
pub fn copier(source: &Path, destination: &Path) -> Resultat {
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

/// Traduit `permissions = ["notifications", "position"]` pour Android.
fn permissions(liste: &Value) -> Resultat<String> {
    let mut lignes = Vec::new();
    for nom in liste.as_array().into_iter().flatten() {
        let android: &[&str] = match nom.as_str() {
            Some("notifications") => &["POST_NOTIFICATIONS"],
            Some("micro") => &["RECORD_AUDIO"],
            Some("position") => &["ACCESS_COARSE_LOCATION", "ACCESS_FINE_LOCATION"],
            _ => return Err(format!("permission {nom} inconnue. Choisis parmi : notifications, position, micro.")),
        };
        lignes.extend(android.iter().map(|p| format!("<uses-permission android:name=\"android.permission.{p}\" />")));
    }
    Ok(lignes.join("\n    "))
}

/// 1.2.3 devient 10203. Android refuse d'installer une version plus petite que l'actuelle.
fn code_version(version: &str) -> u32 {
    let base = version.split(['-', '+']).next().unwrap_or_default();
    let code = base.split('.').fold(0, |total, n| total * 100 + n.parse::<u32>().unwrap_or(0).min(99));
    code.max(1)
}

fn id_valide(id: &str) -> bool {
    let partie = |p: &str| {
        p.starts_with(|c: char| c.is_ascii_alphabetic()) && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    };
    id.split('.').count() >= 2 && id.split('.').all(partie)
}

fn couleur_valide(couleur: &str) -> bool {
    couleur.len() == 7 && couleur.starts_with('#') && couleur[1..].chars().all(|c| c.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calcule_les_versions() {
        assert_eq!(code_version("0.1.0"), 100);
        assert_eq!(code_version("1.2.3-beta"), 10203);
        assert_eq!(code_version("0.0.0"), 1);
    }

    #[test]
    fn traduit_les_permissions() {
        let position = permissions(&serde_json::json!(["position"])).unwrap();
        assert_eq!(position.matches("uses-permission").count(), 2);
        assert_eq!(permissions(&Value::Null).unwrap(), "");
        assert!(permissions(&serde_json::json!(["camera"])).is_err());
    }

    #[test]
    fn verifie_les_reglages() {
        assert!(id_valide("com.exemple.mon_app"));
        assert!(!id_valide("monapp") && !id_valide("com.2app") && !id_valide("com..a") && !id_valide("com.mon-app"));
        assert!(couleur_valide("#2447D6") && !couleur_valide("2447D6") && !couleur_valide("#12345é"));
    }
}
