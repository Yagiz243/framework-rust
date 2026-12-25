//! Ce que l'application et le serveur de discussion s'échangent.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub id: i64,
    pub de: String,
    pub a: String,
    pub texte: String,
    /// Secondes depuis 1970.
    pub date: i64,
}

/// Ce que l'application envoie en temps réel. Le premier message est toujours `Entrer`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum VersServeur {
    Entrer { jeton: String },
    Envoyer { a: String, texte: String },
}

/// Ce que le serveur envoie en temps réel.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum VersApp {
    Bienvenue,
    Message(Message),
    Refuse(String),
}
