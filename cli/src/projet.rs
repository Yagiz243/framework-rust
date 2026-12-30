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
    /// La langue de l'application, comme `fr`. Vide : celle de l'appareil.
    pub langue: String,
    /// L'icône de l'application : un PNG carré, de 512 pixels ou plus.
    pub icone: Option<Vec<u8>>,
    pub description: String,
    pub version: String,
    pub code: u32,
    /// Les lignes à mettre dans le manifeste Android.
    pub permissions: String,
    /// Les filtres du manifeste Android pour les liens de l'application.
    pub liens: String,
    /// Les réglages de Firebase pour Gradle. Vide : pas de notifications envoyées par un serveur.
    pub firebase: String,
    /// Les mêmes, telles qu'écrites dans Cargo.toml.
    pub declarations: Vec<String>,
}

impl Projet {
    pub fn lire() -> Resultat<Self> {
        let ici = std::env::current_dir().map_err(|e| e.to_string())?;
        let json = lire(Command::new("cargo").args(["metadata", "--format-version", "1", "--no-deps"]))
            .map_err(|e| format!("this folder is not a Rust project.\n{e}"))?;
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
            .ok_or("this folder is not a P-Rust app. Go to its folder, or create it with \"p-rust new\".")?;
        // Chaque réglage a un nom anglais. L'ancien nom, en français, marche encore.
        let reglage = |cle: &str, ancien: &str| {
            let reglages = &paquet["metadata"]["p-rust"];
            reglages[cle].as_str().or(reglages[ancien].as_str())
        };
        let bibliotheque = paquet["targets"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|c| c["crate_types"].as_array().is_some_and(|t| t.iter().any(|t| t == "cdylib")))
            .and_then(|c| c["name"].as_str())
            .ok_or("crate-type = [\"cdylib\", \"rlib\"] is missing from Cargo.toml.")?;
        let version = paquet["version"].as_str().unwrap_or("0.1.0").to_string();
        let manifeste = Path::new(paquet["manifest_path"].as_str().unwrap_or_default());
        let nom_paquet = paquet["name"].as_str().unwrap_or_default().to_string();
        let projet = Projet {
            nom: reglage("name", "nom").unwrap_or(&nom_paquet).to_string(),
            id: reglage("id", "id").unwrap_or_default().to_string(),
            couleur: reglage("color", "couleur").unwrap_or("#2447D6").to_string(),
            langue: reglage("language", "language").unwrap_or_default().to_string(),
            icone: match reglage("icon", "icone") {
                None => None,
                Some(chemin) => {
                    let contenu = std::fs::read(manifeste.with_file_name(chemin)).map_err(|e| format!("icon \"{chemin}\": {e}"))?;
                    if !contenu.starts_with(b"\x89PNG") {
                        return Err(format!("the icon \"{chemin}\" must be a PNG image."));
                    }
                    Some(contenu)
                }
            },
            description: reglage("description", "description").unwrap_or_default().to_string(),
            bibliotheque: bibliotheque.replace('-', "_"),
            dossier: manifeste.parent().unwrap_or(Path::new(".")).to_path_buf(),
            cible: PathBuf::from(meta["target_directory"].as_str().unwrap_or("target")),
            code: code_version(&version),
            permissions: permissions(&paquet["metadata"]["p-rust"]["permissions"])?,
            liens: liens(&paquet["metadata"]["p-rust"]["links"])?,
            firebase: match reglage("google_services", "google_services") {
                None => String::new(),
                Some(chemin) => {
                    let texte = std::fs::read_to_string(manifeste.with_file_name(chemin)).map_err(|e| format!("\"{chemin}\": {e}"))?;
                    firebase(&texte, reglage("id", "id").unwrap_or_default()).ok_or(format!("\"{chemin}\" does not describe this app. Download it from Firebase for the same id."))?
                }
            },
            declarations: paquet["metadata"]["p-rust"]["permissions"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|p| p.as_str().map(|p| nom_interne(p).to_string()))
                .collect(),
            version,
            paquet: nom_paquet,
        };
        if !id_valide(&projet.id) {
            return Err(format!("invalid identifier \"{}\". Example: com.example.my_app", projet.id));
        }
        if projet.langue.chars().any(|c| !c.is_ascii_alphanumeric() && c != '-') {
            return Err(format!("invalid language \"{}\". Example: en", projet.langue));
        }
        if !couleur_valide(&projet.couleur) {
            return Err(format!("invalid colour \"{}\". Example: #2447D6", projet.couleur));
        }
        Ok(projet)
    }

    /// La langue que le système donne à ses propres textes.
    pub fn region(&self) -> &str {
        if self.langue.is_empty() { "en" } else { &self.langue }
    }

    /// Les langues déclarées au système : celle de l'application, ou les deux que P-Rust connaît.
    pub fn langues(&self) -> Vec<&str> {
        if self.langue.is_empty() { vec!["en", "fr"] } else { vec![&self.langue] }
    }

    /// Un texte écrit une fois pour toutes dans l'application.
    pub fn mot<'a>(&self, anglais: &'a str, francais: &'a str) -> &'a str {
        if self.langue.starts_with("fr") { francais } else { anglais }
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

/// Le nom que les afficheurs connaissent.
fn nom_interne(permission: &str) -> &str {
    match permission {
        "location" => "position",
        "microphone" => "micro",
        autre => autre,
    }
}

/// Traduit `permissions = ["notifications", "position"]` pour Android.
fn permissions(liste: &Value) -> Resultat<String> {
    let mut lignes = Vec::new();
    for nom in liste.as_array().into_iter().flatten() {
        let android: &[&str] = match nom.as_str().map(nom_interne) {
            Some("notifications") => &["POST_NOTIFICATIONS"],
            Some("micro") => &["RECORD_AUDIO"],
            Some("calls") => &[
                "RECORD_AUDIO", "MODIFY_AUDIO_SETTINGS", "ACCESS_NETWORK_STATE", "WAKE_LOCK", "VIBRATE",
                "FOREGROUND_SERVICE", "FOREGROUND_SERVICE_MICROPHONE",
            ],
            Some("updates") => &["REQUEST_INSTALL_PACKAGES"],
            Some("position") => &["ACCESS_COARSE_LOCATION", "ACCESS_FINE_LOCATION"],
            _ => return Err(format!("unknown permission {nom}. Choose from: notifications, location, microphone, calls, updates.")),
        };
        for ligne in android.iter().map(|p| format!("<uses-permission android:name=\"android.permission.{p}\" />")) {
            if !lignes.contains(&ligne) {
                lignes.push(ligne);
            }
        }
    }
    Ok(lignes.join("\n    "))
}

/// Traduit `links = ["exemple.com/p/"]` pour Android : les adresses qui commencent ainsi s'ouvrent dans l'application.
fn liens(liste: &Value) -> Resultat<String> {
    let mut filtres = Vec::new();
    for lien in liste.as_array().into_iter().flatten() {
        let texte = lien.as_str().unwrap_or_default();
        let (site, chemin) = texte.split_once('/').unwrap_or((texte, ""));
        let propre = |t: &str, plus: &str| t.chars().all(|c| c.is_ascii_alphanumeric() || plus.contains(c));
        if !site.contains('.') || !propre(site, ".-") || !propre(chemin, "/._-@~") {
            return Err(format!("invalid link {lien}. Example: example.com/p/"));
        }
        filtres.push(format!(
            "<intent-filter android:autoVerify=\"true\">\n                <action android:name=\"android.intent.action.VIEW\" />\n                \
             <category android:name=\"android.intent.category.DEFAULT\" />\n                <category android:name=\"android.intent.category.BROWSABLE\" />\n                \
             <data android:scheme=\"https\" android:host=\"{site}\" android:pathPrefix=\"/{chemin}\" />\n            </intent-filter>"
        ));
    }
    Ok(filtres.join("\n            "))
}

/// Lit `google-services.json` comme le fait l'outil de Google : ces textes suffisent à Firebase pour démarrer.
fn firebase(texte: &str, id: &str) -> Option<String> {
    let v: Value = serde_json::from_str(texte).ok()?;
    let client = v["client"].as_array()?.iter().find(|c| c["client_info"]["android_client_info"]["package_name"] == id)?;
    let valeurs = [
        ("google_app_id", client["client_info"]["mobilesdk_app_id"].as_str()?),
        ("google_api_key", client["api_key"][0]["current_key"].as_str()?),
        ("gcm_defaultSenderId", v["project_info"]["project_number"].as_str()?),
        ("project_id", v["project_info"]["project_id"].as_str()?),
    ];
    let propre = |t: &str| !t.is_empty() && t.chars().all(|c| c.is_ascii_alphanumeric() || ":_-.".contains(c));
    if !valeurs.iter().all(|(_, t)| propre(t)) {
        return None;
    }
    Some(valeurs.map(|(nom, t)| format!("resValue(\"string\", \"{nom}\", \"{t}\")")).join("\n        "))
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
        assert_eq!(permissions(&serde_json::json!(["location"])).unwrap(), position);
        assert_eq!(permissions(&Value::Null).unwrap(), "");
        assert!(permissions(&serde_json::json!(["camera"])).is_err());
    }

    #[test]
    fn lit_les_reglages_de_firebase() {
        let texte = r#"{"project_info":{"project_number":"12","project_id":"essai-1"},"client":[{"client_info":{"mobilesdk_app_id":"1:12:android:ab",
            "android_client_info":{"package_name":"com.exemple.app"}},"api_key":[{"current_key":"AIza_x-1"}]}]}"#;
        let valeurs = firebase(texte, "com.exemple.app").unwrap();
        assert!(valeurs.contains("resValue(\"string\", \"gcm_defaultSenderId\", \"12\")") && valeurs.matches("resValue").count() == 4);
        assert!(firebase(texte, "com.exemple.autre").is_none() && firebase("{}", "com.exemple.app").is_none());
        assert!(firebase(&texte.replace("essai-1", "a\\\"b"), "com.exemple.app").is_none());
    }

    #[test]
    fn traduit_les_liens() {
        let l = liens(&serde_json::json!(["exemple.com/@", "www.exemple.com/p/"])).unwrap();
        assert_eq!(l.matches("<intent-filter").count(), 2);
        assert!(l.contains("android:host=\"exemple.com\" android:pathPrefix=\"/@\""));
        assert_eq!(liens(&Value::Null).unwrap(), "");
        assert!(liens(&serde_json::json!(["https://exemple.com"])).is_err() && liens(&serde_json::json!(["a.com/\"x"])).is_err());
    }

    #[test]
    fn verifie_les_reglages() {
        assert!(id_valide("com.exemple.mon_app"));
        assert!(!id_valide("monapp") && !id_valide("com.2app") && !id_valide("com..a") && !id_valide("com.mon-app"));
        assert!(couleur_valide("#2447D6") && !couleur_valide("2447D6") && !couleur_valide("#12345é"));
    }
}
