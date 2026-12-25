//! Comptes et sessions, partagés par les serveurs d'exemple.
use argon2::password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use axum::extract::{FromRequestParts, State};
use axum::http::{header, request::Parts, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use comptes_types::{Identifiants, Session};
use rand::RngCore;
use rusqlite::{params, Connection, OptionalExtension};
use sha2::{Digest, Sha256};
use std::sync::{Arc, Mutex};

pub type Base = Arc<Mutex<Connection>>;

/// Une erreur : le statut HTTP et la phrase que l'application affichera.
pub struct Erreur(pub StatusCode, pub &'static str);

impl IntoResponse for Erreur {
    fn into_response(self) -> Response {
        (self.0, self.1).into_response()
    }
}

impl From<rusqlite::Error> for Erreur {
    fn from(e: rusqlite::Error) -> Self {
        eprintln!("base de données : {e}");
        Erreur(StatusCode::INTERNAL_SERVER_ERROR, "Le serveur a eu un problème.")
    }
}

const REFUS: Erreur = Erreur(StatusCode::UNAUTHORIZED, "Nom ou mot de passe incorrect.");

/// Ouvre la base. `tables` crée celles de l'application.
pub fn ouvrir(chemin: &str, tables: &str) -> rusqlite::Result<Base> {
    let base = Connection::open(chemin)?;
    base.execute_batch(
        "PRAGMA foreign_keys = ON;
         CREATE TABLE IF NOT EXISTS comptes (
             id INTEGER PRIMARY KEY, nom TEXT NOT NULL UNIQUE COLLATE NOCASE, mot_de_passe TEXT NOT NULL);
         CREATE TABLE IF NOT EXISTS sessions (
             empreinte BLOB PRIMARY KEY, compte INTEGER NOT NULL REFERENCES comptes(id),
             expire INTEGER NOT NULL);",
    )?;
    base.execute_batch(tables)?;
    Ok(Arc::new(Mutex::new(base)))
}

/// La base ne garde que l'empreinte des jetons : une copie volée ne permet pas de se connecter.
fn empreinte(jeton: &str) -> Vec<u8> {
    Sha256::digest(jeton).to_vec()
}

fn creer_session(base: &Base, compte: i64, nom: String) -> Result<Json<Session>, Erreur> {
    let mut octets = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut octets);
    let jeton: String = octets.iter().map(|o| format!("{o:02x}")).collect();
    base.lock().unwrap().execute(
        "INSERT INTO sessions VALUES (?1, ?2, unixepoch() + 30 * 86400)",
        params![empreinte(&jeton), compte],
    )?;
    Ok(Json(Session { nom, jeton }))
}

/// Le compte connecté, trouvé grâce au jeton de la requête.
pub struct Compte {
    pub id: i64,
    pub nom: String,
    empreinte: Vec<u8>,
}

impl FromRequestParts<Base> for Compte {
    type Rejection = Erreur;

    async fn from_request_parts(parts: &mut Parts, base: &Base) -> Result<Self, Erreur> {
        let refus = Erreur(StatusCode::UNAUTHORIZED, "Connecte-toi.");
        let entete = parts.headers.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok());
        let Some(jeton) = entete.and_then(|v| v.strip_prefix("Bearer ")) else {
            return Err(refus);
        };
        Compte::du_jeton(base, jeton)?.ok_or(refus)
    }
}

impl Compte {
    pub fn du_jeton(base: &Base, jeton: &str) -> Result<Option<Self>, Erreur> {
        let empreinte = empreinte(jeton);
        let trouve = base
            .lock()
            .unwrap()
            .query_row(
                "SELECT id, nom FROM sessions JOIN comptes ON comptes.id = compte
                 WHERE empreinte = ?1 AND expire > unixepoch()",
                [&empreinte],
                |l| Ok((l.get(0)?, l.get(1)?)),
            )
            .optional()?;
        Ok(trouve.map(|(id, nom)| Compte { id, nom, empreinte }))
    }
}

async fn inscription(State(base): State<Base>, Json(i): Json<Identifiants>) -> Result<Json<Session>, Erreur> {
    let nom = i.nom.trim().to_string();
    if nom.is_empty() || nom.chars().count() > 40 {
        return Err(Erreur(StatusCode::BAD_REQUEST, "Écris un nom de 40 caractères au plus."));
    }
    if !(8..=200).contains(&i.mot_de_passe.chars().count()) {
        return Err(Erreur(StatusCode::BAD_REQUEST, "Choisis un mot de passe de 8 caractères ou plus."));
    }
    // Argon2 est lent exprès : on le fait hors des fils qui répondent aux requêtes.
    let hache = tokio::task::spawn_blocking(move || {
        let sel = SaltString::generate(&mut OsRng);
        Argon2::default().hash_password(i.mot_de_passe.as_bytes(), &sel).map(|h| h.to_string())
    })
    .await;
    let Ok(Ok(hache)) = hache else {
        return Err(Erreur(StatusCode::INTERNAL_SERVER_ERROR, "Le serveur a eu un problème."));
    };
    let id = {
        let base = base.lock().unwrap();
        let ajoutes = base.execute(
            "INSERT OR IGNORE INTO comptes (nom, mot_de_passe) VALUES (?1, ?2)",
            params![nom, hache],
        )?;
        if ajoutes == 0 {
            return Err(Erreur(StatusCode::CONFLICT, "Ce nom est déjà pris."));
        }
        base.last_insert_rowid()
    };
    creer_session(&base, id, nom)
}

async fn connexion(State(base): State<Base>, Json(i): Json<Identifiants>) -> Result<Json<Session>, Erreur> {
    let compte: Option<(i64, String, String)> = base
        .lock()
        .unwrap()
        .query_row(
            "SELECT id, nom, mot_de_passe FROM comptes WHERE nom = ?1",
            [i.nom.trim()],
            |l| Ok((l.get(0)?, l.get(1)?, l.get(2)?)),
        )
        .optional()?;
    let Some((id, nom, hache)) = compte else {
        return Err(REFUS);
    };
    let juste = tokio::task::spawn_blocking(move || {
        PasswordHash::new(&hache)
            .is_ok_and(|h| Argon2::default().verify_password(i.mot_de_passe.as_bytes(), &h).is_ok())
    })
    .await
    .unwrap_or(false);
    if !juste {
        return Err(REFUS);
    }
    creer_session(&base, id, nom)
}

async fn deconnexion(State(base): State<Base>, compte: Compte) -> Result<StatusCode, Erreur> {
    base.lock().unwrap().execute("DELETE FROM sessions WHERE empreinte = ?1", [compte.empreinte])?;
    Ok(StatusCode::NO_CONTENT)
}

/// `/inscription`, `/connexion` et `/deconnexion`.
pub fn routes() -> Router<Base> {
    Router::new()
        .route("/inscription", post(inscription))
        .route("/connexion", post(connexion))
        .route("/deconnexion", post(deconnexion))
}
