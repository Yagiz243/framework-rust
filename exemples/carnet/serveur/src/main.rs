//! Le serveur du carnet : comptes, sessions et notes, dans une base SQLite.
use argon2::password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use axum::extract::{FromRequestParts, Path, State};
use axum::http::{header, request::Parts, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use carnet_types::{Identifiants, Note, NouvelleNote, Session};
use rand::RngCore;
use rusqlite::{params, Connection, OptionalExtension};
use sha2::{Digest, Sha256};
use std::sync::{Arc, Mutex};
use tower_http::cors::CorsLayer;

type Base = Arc<Mutex<Connection>>;

/// Une erreur : le statut HTTP et la phrase que l'application affichera.
struct Erreur(StatusCode, &'static str);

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

fn ouvrir(chemin: &str) -> rusqlite::Result<Base> {
    let base = Connection::open(chemin)?;
    base.execute_batch(
        "PRAGMA foreign_keys = ON;
         CREATE TABLE IF NOT EXISTS comptes (
             id INTEGER PRIMARY KEY, nom TEXT NOT NULL UNIQUE COLLATE NOCASE, mot_de_passe TEXT NOT NULL);
         CREATE TABLE IF NOT EXISTS sessions (
             empreinte BLOB PRIMARY KEY, compte INTEGER NOT NULL REFERENCES comptes(id),
             expire INTEGER NOT NULL);
         CREATE TABLE IF NOT EXISTS notes (
             id INTEGER PRIMARY KEY, compte INTEGER NOT NULL REFERENCES comptes(id), texte TEXT NOT NULL);",
    )?;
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
struct Compte {
    id: i64,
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
        let empreinte = empreinte(jeton);
        let id = base
            .lock()
            .unwrap()
            .query_row(
                "SELECT compte FROM sessions WHERE empreinte = ?1 AND expire > unixepoch()",
                [&empreinte],
                |l| l.get(0),
            )
            .optional()?;
        id.map(|id| Compte { id, empreinte }).ok_or(refus)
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

async fn lister(State(base): State<Base>, compte: Compte) -> Result<Json<Vec<Note>>, Erreur> {
    let base = base.lock().unwrap();
    let mut requete = base.prepare("SELECT id, texte FROM notes WHERE compte = ?1 ORDER BY id DESC")?;
    let notes = requete
        .query_map([compte.id], |l| Ok(Note { id: l.get(0)?, texte: l.get(1)? }))?
        .collect::<Result<_, _>>()?;
    Ok(Json(notes))
}

async fn ajouter(
    State(base): State<Base>,
    compte: Compte,
    Json(note): Json<NouvelleNote>,
) -> Result<Json<Note>, Erreur> {
    let texte = note.texte.trim().to_string();
    if texte.is_empty() || texte.chars().count() > 2000 {
        return Err(Erreur(StatusCode::BAD_REQUEST, "Écris une note de 2000 caractères au plus."));
    }
    let base = base.lock().unwrap();
    base.execute("INSERT INTO notes (compte, texte) VALUES (?1, ?2)", params![compte.id, texte])?;
    Ok(Json(Note { id: base.last_insert_rowid(), texte }))
}

async fn supprimer(State(base): State<Base>, compte: Compte, Path(id): Path<i64>) -> Result<StatusCode, Erreur> {
    // La condition sur le compte empêche de toucher aux notes des autres.
    base.lock()
        .unwrap()
        .execute("DELETE FROM notes WHERE id = ?1 AND compte = ?2", params![id, compte.id])?;
    Ok(StatusCode::NO_CONTENT)
}

fn routes(base: Base) -> Router {
    Router::new()
        .route("/inscription", post(inscription))
        .route("/connexion", post(connexion))
        .route("/deconnexion", post(deconnexion))
        .route("/notes", get(lister).post(ajouter))
        .route("/notes/{id}", delete(supprimer))
        // Permet à la version web d'appeler le serveur. L'accès dépend du jeton, pas de cookies.
        .layer(CorsLayer::permissive())
        .with_state(base)
}

#[tokio::main]
async fn main() {
    let chemin = std::env::var("CARNET_BASE").unwrap_or_else(|_| "carnet.db".into());
    let adresse = std::env::var("CARNET_ADRESSE").unwrap_or_else(|_| "127.0.0.1:3000".into());
    let base = ouvrir(&chemin).expect("impossible d'ouvrir la base de données");
    let ecoute = tokio::net::TcpListener::bind(&adresse).await.expect("adresse déjà utilisée ?");
    println!("Serveur du carnet : http://{adresse}");
    axum::serve(ecoute, routes(base)).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{to_bytes, Body};
    use axum::http::Request;
    use tower::ServiceExt;

    async fn appel(app: &Router, methode: &str, chemin: &str, jeton: &str, corps: &str) -> (u16, String) {
        let requete = Request::builder()
            .method(methode)
            .uri(chemin)
            .header("Authorization", format!("Bearer {jeton}"))
            .header("Content-Type", "application/json")
            .body(Body::from(corps.to_string()))
            .unwrap();
        let reponse = app.clone().oneshot(requete).await.unwrap();
        let statut = reponse.status().as_u16();
        let corps = to_bytes(reponse.into_body(), 1 << 20).await.unwrap();
        (statut, String::from_utf8(corps.to_vec()).unwrap())
    }

    async fn compte(app: &Router, nom: &str) -> String {
        let corps = format!(r#"{{"nom":"{nom}","mot_de_passe":"motdepasse"}}"#);
        let (statut, texte) = appel(app, "POST", "/inscription", "", &corps).await;
        assert_eq!(statut, 200);
        serde_json::from_str::<Session>(&texte).unwrap().jeton
    }

    #[tokio::test]
    async fn chacun_ne_voit_que_ses_notes() {
        let app = routes(ouvrir(":memory:").unwrap());
        let (awa, ben) = (compte(&app, "Awa").await, compte(&app, "Ben").await);
        assert_eq!(appel(&app, "POST", "/notes", &awa, r#"{"texte":"Pain"}"#).await.0, 200);
        assert_eq!(appel(&app, "GET", "/notes", &ben, "").await.1, "[]");
        appel(&app, "DELETE", "/notes/1", &ben, "").await;
        assert!(appel(&app, "GET", "/notes", &awa, "").await.1.contains("Pain"));
        appel(&app, "DELETE", "/notes/1", &awa, "").await;
        assert_eq!(appel(&app, "GET", "/notes", &awa, "").await.1, "[]");
        appel(&app, "POST", "/deconnexion", &awa, "").await;
        assert_eq!(appel(&app, "GET", "/notes", &awa, "").await.0, 401);
    }

    #[tokio::test]
    async fn refuse_les_mauvais_identifiants() {
        let app = routes(ouvrir(":memory:").unwrap());
        compte(&app, "Awa").await;
        let essai = |nom: &str, mdp: &str| format!(r#"{{"nom":"{nom}","mot_de_passe":"{mdp}"}}"#);
        assert_eq!(appel(&app, "POST", "/connexion", "", &essai("Awa", "motdepasse")).await.0, 200);
        assert_eq!(appel(&app, "POST", "/connexion", "", &essai("Awa", "autre chose")).await.0, 401);
        assert_eq!(appel(&app, "POST", "/connexion", "", &essai("Inconnu", "motdepasse")).await.0, 401);
        assert_eq!(appel(&app, "POST", "/inscription", "", &essai("awa", "motdepasse")).await.0, 409);
        assert_eq!(appel(&app, "POST", "/inscription", "", &essai("Zoé", "court")).await.0, 400);
        assert_eq!(appel(&app, "GET", "/notes", "faux", "").await.0, 401);
    }
}
