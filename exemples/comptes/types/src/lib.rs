//! Ce que les applications et les serveurs s'échangent pour se connecter.
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct Identifiants {
    pub nom: String,
    pub mot_de_passe: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Session {
    pub nom: String,
    pub jeton: String,
}
