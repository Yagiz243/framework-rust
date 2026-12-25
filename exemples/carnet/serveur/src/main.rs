//! Le serveur du carnet : des notes, dans une base SQLite.
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{delete, get};
use axum::{Json, Router};
use carnet_types::{Note, NouvelleNote};
use comptes::{ouvrir, Base, Compte, Erreur};
use rusqlite::params;
use tower_http::cors::CorsLayer;

const TABLES: &str = "CREATE TABLE IF NOT EXISTS notes (
    id INTEGER PRIMARY KEY, compte INTEGER NOT NULL REFERENCES comptes(id), texte TEXT NOT NULL);";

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
        .merge(comptes::routes())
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
    let base = ouvrir(&chemin, TABLES).expect("impossible d'ouvrir la base de données");
    let ecoute = tokio::net::TcpListener::bind(&adresse).await.expect("adresse déjà utilisée ?");
    println!("Serveur du carnet : http://{adresse}");
    axum::serve(ecoute, routes(base)).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{to_bytes, Body};
    use axum::http::Request;
    use comptes_types::Session;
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
        let app = routes(ouvrir(":memory:", TABLES).unwrap());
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
        let app = routes(ouvrir(":memory:", TABLES).unwrap());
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
