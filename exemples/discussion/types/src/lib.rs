//! Ce que Palabre et son serveur s'échangent.
use serde::{Deserialize, Serialize};

/// Met un numéro sous sa forme internationale : `0812 345 678` devient `+243812345678`.
/// Un numéro qui commence par un seul zéro est compris comme un numéro de RD Congo.
pub fn numero(texte: &str) -> Option<String> {
    let texte = texte.trim();
    let chiffres: String = texte.chars().filter(char::is_ascii_digit).collect();
    let propre = |c: char| c.is_ascii_digit() || " +-.()\u{a0}\u{202f}".contains(c);
    if !texte.chars().all(propre) {
        return None;
    }
    let complet = if texte.starts_with('+') {
        chiffres
    } else if let Some(reste) = chiffres.strip_prefix("00") {
        reste.to_string()
    } else if let Some(reste) = chiffres.strip_prefix('0') {
        format!("243{reste}")
    } else {
        chiffres
    };
    ((9..=15).contains(&complet.len()) && !complet.starts_with('0')).then(|| format!("+{complet}"))
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Inscription {
    pub numero: String,
    pub nom: String,
    pub mot_de_passe: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Connexion {
    pub numero: String,
    pub mot_de_passe: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Profil {
    pub numero: String,
    pub nom: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Session {
    pub moi: Profil,
    pub jeton: String,
}

/// `media` est le nom d'un fichier envoyé au serveur, lisible à l'adresse `/media/{nom}`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Contenu {
    Texte(String),
    Photo { media: String },
    Audio { media: String, secondes: u32 },
    Video { media: String },
    Position { latitude: f64, longitude: f64 },
}

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum Etat {
    Envoye = 1,
    Recu = 2,
    Lu = 3,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub id: u64,
    pub de: String,
    pub a: String,
    pub contenu: Contenu,
    /// Secondes depuis 1970.
    pub date: i64,
    pub etat: Etat,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Conversation {
    pub avec: Profil,
    pub en_ligne: bool,
    pub dernier: Message,
    pub non_lus: u32,
}

/// Le nom donné par le serveur à un fichier envoyé.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Depot {
    pub media: String,
}

/// Ce que l'application envoie en temps réel. Le premier message est toujours `Entrer`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum VersServeur {
    Entrer { jeton: String },
    Envoyer { a: String, contenu: Contenu },
    /// J'ai lu tous les messages de cette personne.
    Lu { de: String },
    /// Je suis en train d'écrire à cette personne.
    Ecrit { a: String },
}

/// Ce que le serveur envoie en temps réel.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum VersApp {
    Bienvenue,
    /// Un message, avec le profil de l'autre personne.
    Message { avec: Profil, message: Message },
    /// Mes messages à cette personne ont été reçus ou lus.
    Etat { avec: String, etat: Etat },
    Ecrit { de: String },
    Present { numero: String, en_ligne: bool },
    Refuse(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comprend_les_numeros() {
        for texte in ["+243 812 345 678", "0812345678", "00243812345678", "243-812-345-678"] {
            assert_eq!(numero(texte).as_deref(), Some("+243812345678"), "{texte}");
        }
        assert_eq!(numero("+33 6 12 34 56 78").as_deref(), Some("+33612345678"));
        for faux in ["", "12", "abc", "+243 812 345 678 999 999", "0812345x78"] {
            assert_eq!(numero(faux), None, "{faux}");
        }
    }
}
