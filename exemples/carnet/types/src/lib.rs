//! Ce que l'application et le serveur s'échangent. Les deux utilisent ce même code :
//! si un champ change, le compilateur signale tous les endroits à corriger.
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

#[derive(Clone, Serialize, Deserialize)]
pub struct NouvelleNote {
    pub texte: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Note {
    pub id: i64,
    pub texte: String,
}
