//! Le serveur de discussion : il garde les messages et les transmet en temps réel.
use axum::extract::ws::{Message as Trame, WebSocket, WebSocketUpgrade};
use axum::extract::{FromRef, Path, State};
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::{any, get};
use axum::{Json, Router};
use comptes::{ouvrir, Base, Compte, Erreur};
use discussion_types::{Message, VersApp, VersServeur};
use rusqlite::{params, OptionalExtension, Row};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::mpsc::{channel, Sender};
use tower_http::cors::CorsLayer;

const TABLES: &str = "CREATE TABLE IF NOT EXISTS messages (
    id INTEGER PRIMARY KEY, de INTEGER NOT NULL REFERENCES comptes(id), a INTEGER NOT NULL REFERENCES comptes(id),
    texte TEXT NOT NULL, date INTEGER NOT NULL);
    CREATE INDEX IF NOT EXISTS messages_de ON messages (de, a);
    CREATE INDEX IF NOT EXISTS messages_a ON messages (a, de);";

const COLONNES: &str = "SELECT m.id, d.nom, a.nom, m.texte, m.date FROM messages m
    JOIN comptes d ON d.id = m.de JOIN comptes a ON a.id = m.a";

fn lire(l: &Row) -> rusqlite::Result<Message> {
    Ok(Message { id: l.get(0)?, de: l.get(1)?, a: l.get(2)?, texte: l.get(3)?, date: l.get(4)? })
}

#[derive(Clone)]
struct Etat {
    base: Base,
    /// Les connexions ouvertes de chaque compte : une personne peut avoir plusieurs appareils.
    presents: Arc<Mutex<HashMap<i64, Vec<Sender<VersApp>>>>>,
}

impl FromRef<Etat> for Base {
    fn from_ref(etat: &Etat) -> Base {
        etat.base.clone()
    }
}

impl axum::extract::FromRequestParts<Etat> for Moi {
    type Rejection = Erreur;

    async fn from_request_parts(parts: &mut axum::http::request::Parts, etat: &Etat) -> Result<Self, Erreur> {
        Compte::from_request_parts(parts, &etat.base).await.map(Moi)
    }
}

/// Le compte qui fait la requête.
struct Moi(Compte);

/// Le dernier message de chaque conversation, du plus récent au plus ancien.
async fn conversations(State(etat): State<Etat>, Moi(moi): Moi) -> Result<Json<Vec<Message>>, Erreur> {
    let base = etat.base.lock().unwrap();
    let mut requete = base.prepare(&format!(
        "{COLONNES} WHERE m.id IN (SELECT max(id) FROM messages WHERE de = ?1 OR a = ?1
         GROUP BY CASE WHEN de = ?1 THEN a ELSE de END) ORDER BY m.id DESC"
    ))?;
    let messages = requete.query_map([moi.id], lire)?.collect::<Result<_, _>>()?;
    Ok(Json(messages))
}

fn trouver(etat: &Etat, nom: &str) -> Result<Option<(i64, String)>, Erreur> {
    let base = etat.base.lock().unwrap();
    Ok(base
        .query_row("SELECT id, nom FROM comptes WHERE nom = ?1", [nom], |l| Ok((l.get(0)?, l.get(1)?)))
        .optional()?)
}

const INCONNU: Erreur = Erreur(StatusCode::NOT_FOUND, "Personne n'a ce nom.");

/// Le nom exact d'un compte, pour commencer une conversation.
async fn compte(State(etat): State<Etat>, _: Moi, Path(nom): Path<String>) -> Result<Json<String>, Erreur> {
    trouver(&etat, nom.trim())?.map(|(_, nom)| Json(nom)).ok_or(INCONNU)
}

/// Les 200 derniers messages échangés avec quelqu'un, du plus ancien au plus récent.
async fn messages(
    State(etat): State<Etat>,
    Moi(moi): Moi,
    Path(nom): Path<String>,
) -> Result<Json<Vec<Message>>, Erreur> {
    let (autre, _) = trouver(&etat, &nom)?.ok_or(INCONNU)?;
    let base = etat.base.lock().unwrap();
    let mut requete = base.prepare(&format!(
        "{COLONNES} WHERE (m.de = ?1 AND m.a = ?2) OR (m.de = ?2 AND m.a = ?1) ORDER BY m.id DESC LIMIT 200"
    ))?;
    let mut messages: Vec<_> = requete.query_map([moi.id, autre], lire)?.collect::<Result<_, _>>()?;
    messages.reverse();
    Ok(Json(messages))
}

/// Garde un message, puis le transmet aux deux personnes.
fn poster(etat: &Etat, moi: &Compte, a: &str, texte: &str) -> Result<(), Erreur> {
    let texte = texte.trim();
    if texte.is_empty() || texte.chars().count() > 2000 {
        return Err(Erreur(StatusCode::BAD_REQUEST, "Écris un message de 2000 caractères au plus."));
    }
    let (autre, _) = trouver(etat, a)?.ok_or(INCONNU)?;
    let message = {
        let base = etat.base.lock().unwrap();
        base.execute(
            "INSERT INTO messages (de, a, texte, date) VALUES (?1, ?2, ?3, unixepoch())",
            params![moi.id, autre, texte],
        )?;
        base.query_row(&format!("{COLONNES} WHERE m.id = ?1"), [base.last_insert_rowid()], lire)?
    };
    let mut presents = etat.presents.lock().unwrap();
    let mut destinataires = vec![autre];
    if autre != moi.id {
        destinataires.push(moi.id);
    }
    for compte in destinataires {
        if let Some(appareils) = presents.get_mut(&compte) {
            // Un appareil trop lent ou parti est retiré : il rechargera tout en revenant.
            appareils.retain(|s| s.try_send(VersApp::Message(message.clone())).is_ok());
        }
    }
    Ok(())
}

async fn direct(State(etat): State<Etat>, demande: WebSocketUpgrade) -> Response {
    demande.max_message_size(16 * 1024).on_upgrade(move |prise| suivre(etat, prise))
}

fn trame(message: &VersApp) -> Trame {
    Trame::text(serde_json::to_string(message).expect("message lisible"))
}

/// Une connexion ouverte : elle dure tant que l'application est là.
async fn suivre(etat: Etat, mut prise: WebSocket) {
    // Le navigateur ne peut pas mettre le jeton dans un en-tête : il arrive dans le premier message.
    let premier = tokio::time::timeout(Duration::from_secs(10), prise.recv()).await;
    let Ok(Some(Ok(Trame::Text(texte)))) = premier else { return };
    let Ok(VersServeur::Entrer { jeton }) = serde_json::from_str(&texte) else { return };
    let Ok(Some(moi)) = Compte::du_jeton(&etat.base, &jeton) else {
        let _ = prise.send(trame(&VersApp::Refuse("Reconnecte-toi.".into()))).await;
        return;
    };
    let (envoi, mut reception) = channel(64);
    etat.presents.lock().unwrap().entry(moi.id).or_default().push(envoi.clone());
    if prise.send(trame(&VersApp::Bienvenue)).await.is_ok() {
        // On garde le lien vivant, et on remarque vite une application partie sans prévenir.
        let mut pouls = tokio::time::interval(Duration::from_secs(25));
        // Après un gel du serveur, on ne rattrape pas les battements manqués : ils couperaient tout le monde.
        pouls.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let mut silence = 0;
        loop {
            tokio::select! {
                _ = pouls.tick() => {
                    silence += 1;
                    if silence > 3 || prise.send(Trame::Ping(Default::default())).await.is_err() {
                        break;
                    }
                }
                message = reception.recv() => {
                    let Some(message) = message else { break };
                    if prise.send(trame(&message)).await.is_err() {
                        break;
                    }
                }
                recu = prise.recv() => {
                    silence = 0;
                    match recu {
                        Some(Ok(Trame::Text(texte))) => {
                            if let Ok(VersServeur::Envoyer { a, texte }) = serde_json::from_str(&texte) {
                                if let Err(Erreur(_, raison)) = poster(&etat, &moi, &a, &texte) {
                                    let _ = envoi.try_send(VersApp::Refuse(raison.into()));
                                }
                            }
                        }
                        Some(Ok(Trame::Close(_)) | Err(_)) | None => break,
                        Some(Ok(_)) => {}
                    }
                }
            }
        }
    }
    let mut presents = etat.presents.lock().unwrap();
    if let Some(appareils) = presents.get_mut(&moi.id) {
        appareils.retain(|s| !s.same_channel(&envoi));
        if appareils.is_empty() {
            presents.remove(&moi.id);
        }
    }
}

fn routes(base: Base) -> Router {
    let etat = Etat { base: base.clone(), presents: Default::default() };
    Router::new()
        .route("/conversations", get(conversations))
        .route("/comptes/{nom}", get(compte))
        .route("/messages/{nom}", get(messages))
        .route("/direct", any(direct))
        .with_state(etat)
        .merge(comptes::routes().with_state(base))
        .layer(CorsLayer::permissive())
}

#[tokio::main]
async fn main() {
    let chemin = std::env::var("DISCUSSION_BASE").unwrap_or_else(|_| "discussion.db".into());
    let adresse = std::env::var("DISCUSSION_ADRESSE").unwrap_or_else(|_| "127.0.0.1:3002".into());
    let base = ouvrir(&chemin, TABLES).expect("impossible d'ouvrir la base de données");
    let ecoute = tokio::net::TcpListener::bind(&adresse).await.expect("adresse déjà utilisée ?");
    println!("Serveur de discussion : http://{adresse}");
    axum::serve(ecoute, routes(base)).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use comptes_types::{Identifiants, Session};
    use futures_util::{SinkExt, StreamExt};
    use std::future::IntoFuture;
    use tokio_tungstenite::tungstenite::Message as Brut;

    type Lien = tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

    async fn entrer(adresse: &str, jeton: &str) -> Lien {
        let (mut lien, _) = tokio_tungstenite::connect_async(format!("ws://{adresse}/direct")).await.unwrap();
        dire(&mut lien, VersServeur::Entrer { jeton: jeton.into() }).await;
        lien
    }

    async fn dire(lien: &mut Lien, message: VersServeur) {
        lien.send(Brut::text(serde_json::to_string(&message).unwrap())).await.unwrap();
    }

    async fn entendre(lien: &mut Lien) -> VersApp {
        loop {
            if let Brut::Text(texte) = lien.next().await.unwrap().unwrap() {
                return serde_json::from_str(&texte).unwrap();
            }
        }
    }

    #[tokio::test]
    async fn transmet_aux_deux_personnes_seulement() {
        let ecoute = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let adresse = ecoute.local_addr().unwrap().to_string();
        tokio::spawn(axum::serve(ecoute, routes(ouvrir(":memory:", TABLES).unwrap())).into_future());
        let http = reqwest::Client::builder().no_proxy().build().unwrap();
        let mut jetons = Vec::new();
        for nom in ["Awa", "Ben", "Zoé"] {
            let corps = Identifiants { nom: nom.into(), mot_de_passe: "motdepasse".into() };
            let reponse = http.post(format!("http://{adresse}/inscription")).json(&corps).send().await.unwrap();
            jetons.push(reponse.json::<Session>().await.unwrap().jeton);
        }
        let (mut awa, mut ben, mut zoe) =
            (entrer(&adresse, &jetons[0]).await, entrer(&adresse, &jetons[1]).await, entrer(&adresse, &jetons[2]).await);
        for lien in [&mut awa, &mut ben, &mut zoe] {
            assert_eq!(entendre(lien).await, VersApp::Bienvenue);
        }
        dire(&mut awa, VersServeur::Envoyer { a: "ben".into(), texte: "Salut 😀".into() }).await;
        for lien in [&mut awa, &mut ben] {
            let VersApp::Message(m) = entendre(lien).await else { panic!() };
            assert_eq!((m.de.as_str(), m.a.as_str(), m.texte.as_str()), ("Awa", "Ben", "Salut 😀"));
        }
        // Zoé n'a rien reçu : son premier message est la réponse à sa propre erreur.
        dire(&mut zoe, VersServeur::Envoyer { a: "Inconnu".into(), texte: "?".into() }).await;
        assert!(matches!(entendre(&mut zoe).await, VersApp::Refuse(_)));

        let lire = |chemin: &str, jeton: &str| http.get(format!("http://{adresse}{chemin}")).bearer_auth(jeton).send();
        let chez_ben: Vec<Message> = lire("/conversations", &jetons[1]).await.unwrap().json().await.unwrap();
        assert_eq!(chez_ben.len(), 1);
        let chez_zoe: Vec<Message> = lire("/messages/Awa", &jetons[2]).await.unwrap().json().await.unwrap();
        assert!(chez_zoe.is_empty());
        assert_eq!(lire("/messages/Awa", "faux").await.unwrap().status(), 401);
        let mut faux = entrer(&adresse, "faux").await;
        assert!(matches!(entendre(&mut faux).await, VersApp::Refuse(_)));
    }
}
