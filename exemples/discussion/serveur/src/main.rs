//! Le serveur de Palabre : comptes par numéro, messages en temps réel, photos, sons et vidéos.
//! Il donne aussi la page web de l'application : un seul lien suffit.
mod journal;
mod push;

use argon2::password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use axum::body::Bytes;
use axum::extract::ws::{Message as Trame, WebSocket, WebSocketUpgrade};
use axum::extract::{DefaultBodyLimit, FromRequestParts, Path, State};
use axum::http::{header, request::Parts, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{any, get, post};
use axum::{Json, Router};
use discussion_types::*;
use journal::{Journal, Resultat};
use push::{Abonnement, Cle, Echec};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::mpsc::{channel, Sender};
use tokio::sync::Mutex;
use tower_http::services::ServeDir;

/// Taille maximale d'une photo, d'un son ou d'une vidéo.
const TAILLE_MAX: usize = 16 * 1024 * 1024;

/// Une erreur : le statut HTTP et la phrase que l'application affichera.
struct Erreur(StatusCode, &'static str);

impl IntoResponse for Erreur {
    fn into_response(self) -> Response {
        (self.0, self.1).into_response()
    }
}

impl From<Box<dyn std::error::Error + Send + Sync>> for Erreur {
    fn from(e: Box<dyn std::error::Error + Send + Sync>) -> Self {
        eprintln!("journal : {e}");
        Erreur(StatusCode::INTERNAL_SERVER_ERROR, "Le serveur a eu un problème.")
    }
}

/// Une ligne du journal.
#[derive(Serialize, Deserialize)]
enum Ligne {
    Compte { numero: String, nom: String, hache: String },
    Session { empreinte: String, numero: String, expire: i64 },
    Fin { empreinte: String },
    Message(Message),
    /// Les messages de `de` à `a` sont maintenant dans cet état.
    Etat { de: String, a: String, etat: Etat },
    /// La clé du serveur pour les notifications, créée au premier démarrage.
    Cle(String),
    Abonne { empreinte: String, abonnement: Abonnement },
    Desabonne { endpoint: String },
}

struct Compte {
    nom: String,
    hache: String,
}

/// Toutes les données, en mémoire. Le journal permet de les retrouver.
#[derive(Default)]
struct Memoire {
    comptes: HashMap<String, Compte>,
    /// Empreinte d'un jeton : numéro et date de fin.
    sessions: HashMap<String, (String, i64)>,
    /// Les messages de deux personnes, rangées par ordre de numéro.
    fils: HashMap<(String, String), Vec<Message>>,
    dernier_id: u64,
    /// Les connexions ouvertes : une personne peut avoir plusieurs appareils.
    presents: HashMap<String, Vec<Sender<VersApp>>>,
    /// Essais de mot de passe ratés : nombre et début.
    essais: HashMap<String, (u32, i64)>,
    depots: HashMap<String, u32>,
    cle: Option<Cle>,
    /// Un abonnement par appareil, rangé par adresse, avec l'empreinte de sa session.
    abonnements: HashMap<String, (String, Abonnement)>,
}

fn paire(a: &str, b: &str) -> (String, String) {
    if a < b { (a.into(), b.into()) } else { (b.into(), a.into()) }
}

impl Memoire {
    fn appliquer(&mut self, ligne: Ligne) {
        match ligne {
            Ligne::Compte { numero, nom, hache } => drop(self.comptes.insert(numero, Compte { nom, hache })),
            Ligne::Session { empreinte, numero, expire } => drop(self.sessions.insert(empreinte, (numero, expire))),
            Ligne::Fin { empreinte } => {
                self.sessions.remove(&empreinte);
                self.abonnements.retain(|_, (e, _)| *e != empreinte);
            }
            Ligne::Cle(texte) => self.cle = Cle::lire(&texte),
            Ligne::Abonne { empreinte, abonnement } => {
                self.abonnements.insert(abonnement.endpoint.clone(), (empreinte, abonnement));
            }
            Ligne::Desabonne { endpoint } => drop(self.abonnements.remove(&endpoint)),
            Ligne::Message(m) => {
                self.dernier_id = self.dernier_id.max(m.id);
                self.fils.entry(paire(&m.de, &m.a)).or_default().push(m);
            }
            Ligne::Etat { de, a, etat } => {
                for m in self.fils.get_mut(&paire(&de, &a)).into_iter().flatten() {
                    if m.de == de && m.etat < etat {
                        m.etat = etat;
                    }
                }
            }
        }
    }

    fn profil(&self, numero: &str) -> Profil {
        let nom = self.comptes.get(numero).map_or(numero, |c| &c.nom);
        Profil { numero: numero.into(), nom: nom.into() }
    }

    /// Les personnes avec qui ce numéro a déjà parlé.
    fn contacts(&self, numero: &str) -> Vec<String> {
        let autre = |(a, b): &(String, String)| match (a == numero, b == numero) {
            (true, _) => Some(b.clone()),
            (_, true) => Some(a.clone()),
            _ => None,
        };
        self.fils.keys().filter_map(autre).collect()
    }

    fn dire(&mut self, numero: &str, message: &VersApp) {
        if let Some(appareils) = self.presents.get_mut(numero) {
            // Un appareil trop lent ou parti est retiré : il rechargera tout en revenant.
            appareils.retain(|s| s.try_send(message.clone()).is_ok());
        }
    }

    fn en_ligne(&self, numero: &str) -> bool {
        self.presents.get(numero).is_some_and(|a| !a.is_empty())
    }

    /// Les appareils à prévenir pour cette personne.
    fn appareils(&self, numero: &str) -> Vec<Abonnement> {
        let sien = |e: &str| self.sessions.get(e).is_some_and(|(n, expire)| n == numero && *expire > maintenant());
        self.abonnements.values().filter(|(e, _)| sien(e)).map(|(_, a)| a.clone()).collect()
    }

    fn non_lus(&self, numero: &str) -> usize {
        self.fils.values().flatten().filter(|m| m.a == numero && m.de != numero && m.etat < Etat::Lu).count()
    }

    fn a_des_messages(&self, de: &str, a: &str, etat: Etat) -> bool {
        self.fils.get(&paire(de, a)).into_iter().flatten().any(|m| m.de == de && m.a == a && m.etat < etat)
    }
}

struct Palabre {
    memoire: Mutex<Memoire>,
    journal: Journal,
    http: reqwest::Client,
}

type Serveur = Arc<Palabre>;

impl Palabre {
    async fn ouvrir(journal: Journal) -> Resultat<Serveur> {
        let mut memoire = Memoire::default();
        for texte in journal.lire().await? {
            match serde_json::from_str(&texte) {
                Ok(ligne) => memoire.appliquer(ligne),
                Err(e) => eprintln!("ligne du journal ignorée : {e}"),
            }
        }
        if memoire.cle.is_none() {
            let ligne = Ligne::Cle(Cle::nouvelle().ecrire());
            journal.ajouter(serde_json::to_string(&ligne)?).await?;
            memoire.appliquer(ligne);
        }
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(15))
            .redirect(reqwest::redirect::Policy::none())
            .build()?;
        Ok(Arc::new(Palabre { memoire: Mutex::new(memoire), journal, http }))
    }

    /// Écrit dans le journal, puis change la mémoire. La mémoire reste verrouillée pendant ce temps.
    async fn noter(&self, memoire: &mut Memoire, ligne: Ligne) -> Resultat<()> {
        self.journal.ajouter(serde_json::to_string(&ligne)?).await?;
        memoire.appliquer(ligne);
        Ok(())
    }

    /// Marque les messages de `de` à `a` comme reçus ou lus, et prévient `de`.
    async fn marquer(&self, memoire: &mut Memoire, de: &str, a: &str, etat: Etat) -> Resultat<()> {
        if memoire.a_des_messages(de, a, etat) {
            self.noter(memoire, Ligne::Etat { de: de.into(), a: a.into(), etat }).await?;
            memoire.dire(de, &VersApp::Etat { avec: a.into(), etat });
        }
        Ok(())
    }

    async fn ouvrir_session(&self, numero: &str) -> Result<Json<Session>, Erreur> {
        let jeton = hasard(32);
        let mut memoire = self.memoire.lock().await;
        let ligne = Ligne::Session { empreinte: empreinte(&jeton), numero: numero.into(), expire: maintenant() + 90 * 86400 };
        self.noter(&mut memoire, ligne).await?;
        Ok(Json(Session { moi: memoire.profil(numero), jeton }))
    }

    /// Prévient quelqu'un qui n'a pas Palabre à l'écran. Se fait à part, sans retarder le message.
    fn prevenir(self: &Arc<Self>, memoire: &Memoire, message: &Message) {
        let Some(cle) = memoire.cle.clone() else { return };
        let texte = serde_json::json!({
            "title": memoire.profil(&message.de).nom,
            "body": resume(&message.contenu),
            "tag": message.de,
            "badge": memoire.non_lus(&message.a),
        })
        .to_string();
        for abonnement in memoire.appareils(&message.a) {
            let (serveur, cle, texte) = (self.clone(), cle.clone(), texte.clone());
            tokio::spawn(async move {
                match push::envoyer(&serveur.http, &cle, &abonnement, &texte, maintenant()).await {
                    Ok(()) => println!("notification remise au service du navigateur"),
                    Err(Echec::Autre(e)) => eprintln!("notification : {e}"),
                    Err(Echec::Parti) => {
                        let mut memoire = serveur.memoire.lock().await;
                        let ligne = Ligne::Desabonne { endpoint: abonnement.endpoint };
                        if let Err(e) = serveur.noter(&mut memoire, ligne).await {
                            eprintln!("journal : {e}");
                        }
                    }
                }
            });
        }
    }

    async fn poster(self: &Arc<Self>, moi: &str, a: &str, contenu: Contenu) -> Result<(), Erreur> {
        verifier(&contenu)?;
        let mut memoire = self.memoire.lock().await;
        if !memoire.comptes.contains_key(a) {
            return Err(INCONNU);
        }
        let mut message = Message {
            id: memoire.dernier_id + 1,
            de: moi.into(),
            a: a.into(),
            contenu,
            date: maintenant(),
            etat: Etat::Envoye,
        };
        if memoire.en_ligne(a) && a != moi {
            message.etat = Etat::Recu;
        }
        self.noter(&mut memoire, Ligne::Message(message.clone())).await?;
        let pour_moi = VersApp::Message { avec: memoire.profil(a), message: message.clone() };
        memoire.dire(moi, &pour_moi);
        if a != moi {
            if !memoire.en_ligne(a) {
                self.prevenir(&memoire, &message);
            }
            let pour_lui = VersApp::Message { avec: memoire.profil(moi), message };
            memoire.dire(a, &pour_lui);
        }
        Ok(())
    }
}

/// Ce qu'on lit dans la notification.
fn resume(contenu: &Contenu) -> String {
    match contenu {
        Contenu::Texte(t) if t.chars().count() > 160 => t.chars().take(160).collect::<String>() + "…",
        Contenu::Texte(t) => t.clone(),
        Contenu::Photo { .. } => "📷 Photo".into(),
        Contenu::Audio { .. } => "🎤 Message vocal".into(),
        Contenu::Video { .. } => "🎬 Vidéo".into(),
        Contenu::Position { .. } => "📍 Position".into(),
    }
}

fn maintenant() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

fn hasard(octets: usize) -> String {
    let mut o = vec![0u8; octets];
    rand::rngs::OsRng.fill_bytes(&mut o);
    o.iter().map(|o| format!("{o:02x}")).collect()
}

/// Le journal ne garde que l'empreinte des jetons : une copie volée ne permet pas de se connecter.
fn empreinte(jeton: &str) -> String {
    Sha256::digest(jeton).iter().map(|o| format!("{o:02x}")).collect()
}

fn nom_valide(nom: &str) -> bool {
    nom.split_once('.').is_some_and(|(base, suffixe)| {
        base.len() == 32 && base.chars().all(|c| c.is_ascii_hexdigit()) && genre(suffixe).is_some()
    })
}

/// Les seuls fichiers acceptés : rien qu'un navigateur pourrait exécuter.
const GENRES: [(&str, &str); 7] = [
    ("jpg", "image/jpeg"),
    ("m4a", "audio/mp4"),
    ("weba", "audio/webm"),
    ("ogg", "audio/ogg"),
    ("mp4", "video/mp4"),
    ("mov", "video/quicktime"),
    ("webm", "video/webm"),
];

fn genre(suffixe: &str) -> Option<&'static str> {
    GENRES.iter().find(|(s, _)| *s == suffixe).map(|(_, g)| *g)
}

const INCONNU: Erreur = Erreur(StatusCode::NOT_FOUND, "Ce numéro n'est pas encore inscrit sur Palabre.");
const NUMERO: Erreur = Erreur(StatusCode::BAD_REQUEST, "Vérifie le numéro, par exemple +243 812 345 678.");

fn verifier(contenu: &Contenu) -> Result<(), Erreur> {
    let correct = match contenu {
        Contenu::Texte(t) => !t.trim().is_empty() && t.chars().count() <= 4000,
        Contenu::Photo { media } | Contenu::Audio { media, .. } | Contenu::Video { media } => nom_valide(media),
        Contenu::Position { latitude, longitude } => latitude.abs() <= 90.0 && longitude.abs() <= 180.0,
    };
    correct.then_some(()).ok_or(Erreur(StatusCode::BAD_REQUEST, "Ce message ne peut pas être envoyé."))
}

/// La personne connectée, trouvée grâce au jeton de la requête.
struct Moi {
    numero: String,
    empreinte: String,
}

impl FromRequestParts<Serveur> for Moi {
    type Rejection = Erreur;

    async fn from_request_parts(parts: &mut Parts, serveur: &Serveur) -> Result<Self, Erreur> {
        let entete = parts.headers.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok());
        let empreinte = empreinte(entete.and_then(|v| v.strip_prefix("Bearer ")).unwrap_or_default());
        match serveur.memoire.lock().await.sessions.get(&empreinte) {
            Some((numero, expire)) if *expire > maintenant() => Ok(Moi { numero: numero.clone(), empreinte }),
            _ => Err(Erreur(StatusCode::UNAUTHORIZED, "Connecte-toi.")),
        }
    }
}

async fn inscription(State(s): State<Serveur>, Json(i): Json<Inscription>) -> Result<Json<Session>, Erreur> {
    let numero = numero(&i.numero).ok_or(NUMERO)?;
    let nom = i.nom.trim().to_string();
    if nom.is_empty() || nom.chars().count() > 40 {
        return Err(Erreur(StatusCode::BAD_REQUEST, "Écris ton nom, en 40 caractères au plus."));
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
    {
        let mut memoire = s.memoire.lock().await;
        if memoire.comptes.contains_key(&numero) {
            return Err(Erreur(StatusCode::CONFLICT, "Ce numéro est déjà inscrit. Connecte-toi."));
        }
        s.noter(&mut memoire, Ligne::Compte { numero: numero.clone(), nom, hache }).await?;
    }
    s.ouvrir_session(&numero).await
}

async fn connexion(State(s): State<Serveur>, Json(c): Json<Connexion>) -> Result<Json<Session>, Erreur> {
    let numero = numero(&c.numero).ok_or(NUMERO)?;
    let hache = {
        let mut memoire = s.memoire.lock().await;
        // Dix essais par quart d'heure : deviner un mot de passe devient impossible.
        let essai = memoire.essais.entry(numero.clone()).or_insert((0, maintenant()));
        if maintenant() - essai.1 > 900 {
            *essai = (0, maintenant());
        }
        if essai.0 >= 10 {
            return Err(Erreur(StatusCode::TOO_MANY_REQUESTS, "Trop d'essais. Attends un quart d'heure."));
        }
        essai.0 += 1;
        memoire.comptes.get(&numero).map(|c| c.hache.clone())
    };
    let juste = tokio::task::spawn_blocking(move || {
        let hache = hache.unwrap_or_default();
        PasswordHash::new(&hache)
            .is_ok_and(|h| Argon2::default().verify_password(c.mot_de_passe.as_bytes(), &h).is_ok())
    })
    .await
    .unwrap_or(false);
    if !juste {
        return Err(Erreur(StatusCode::UNAUTHORIZED, "Numéro ou mot de passe incorrect."));
    }
    s.memoire.lock().await.essais.remove(&numero);
    s.ouvrir_session(&numero).await
}

async fn deconnexion(State(s): State<Serveur>, moi: Moi) -> Result<StatusCode, Erreur> {
    let mut memoire = s.memoire.lock().await;
    s.noter(&mut memoire, Ligne::Fin { empreinte: moi.empreinte }).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn profil(State(s): State<Serveur>, _: Moi, Path(texte): Path<String>) -> Result<Json<Profil>, Erreur> {
    let numero = numero(&texte).ok_or(NUMERO)?;
    let memoire = s.memoire.lock().await;
    memoire.comptes.contains_key(&numero).then(|| Json(memoire.profil(&numero))).ok_or(INCONNU)
}

async fn conversations(State(s): State<Serveur>, moi: Moi) -> Json<Vec<Conversation>> {
    let memoire = s.memoire.lock().await;
    let mut liste: Vec<_> = memoire
        .contacts(&moi.numero)
        .into_iter()
        .filter_map(|autre| {
            let fil = memoire.fils.get(&paire(&moi.numero, &autre))?;
            Some(Conversation {
                avec: memoire.profil(&autre),
                en_ligne: memoire.en_ligne(&autre),
                dernier: fil.last()?.clone(),
                non_lus: fil.iter().filter(|m| m.de == autre && m.a == moi.numero && m.etat < Etat::Lu).count() as u32,
            })
        })
        .collect();
    liste.sort_by_key(|c| std::cmp::Reverse(c.dernier.id));
    Json(liste)
}

/// Les 200 derniers messages échangés avec quelqu'un.
async fn messages(State(s): State<Serveur>, moi: Moi, Path(autre): Path<String>) -> Json<Vec<Message>> {
    let memoire = s.memoire.lock().await;
    let fil = memoire.fils.get(&paire(&moi.numero, &autre)).map_or(&[][..], |f| f);
    Json(fil[fil.len().saturating_sub(200)..].to_vec())
}

async fn deposer(State(s): State<Serveur>, moi: Moi, entetes: HeaderMap, corps: Bytes) -> Result<Json<Depot>, Erreur> {
    let genre = entetes.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or_default();
    let genre = genre.split(';').next().unwrap_or_default().trim();
    let Some((suffixe, _)) = GENRES.iter().find(|(_, g)| *g == genre) else {
        return Err(Erreur(StatusCode::UNSUPPORTED_MEDIA_TYPE, "Ce genre de fichier n'est pas accepté."));
    };
    {
        let mut memoire = s.memoire.lock().await;
        let depots = memoire.depots.entry(moi.numero).or_default();
        if *depots >= 300 {
            return Err(Erreur(StatusCode::TOO_MANY_REQUESTS, "Tu as envoyé trop de fichiers."));
        }
        *depots += 1;
    }
    // Un nom impossible à deviner : seules les personnes de la conversation le connaissent.
    let media = format!("{}.{suffixe}", hasard(16));
    s.journal.deposer(&media, &corps).await?;
    Ok(Json(Depot { media }))
}

/// La clé publique que le navigateur demande pour s'abonner.
async fn cle_push(State(s): State<Serveur>) -> Json<Option<String>> {
    Json(s.memoire.lock().await.cle.as_ref().map(Cle::publique))
}

async fn abonner(State(s): State<Serveur>, moi: Moi, Json(abonnement): Json<Abonnement>) -> Result<StatusCode, Erreur> {
    if !abonnement.valide() {
        return Err(Erreur(StatusCode::BAD_REQUEST, "Ce navigateur n'est pas reconnu."));
    }
    let mut memoire = s.memoire.lock().await;
    let deja = memoire.abonnements.get(&abonnement.endpoint).is_some_and(|(e, a)| {
        *e == moi.empreinte && a.keys.p256dh == abonnement.keys.p256dh && a.keys.auth == abonnement.keys.auth
    });
    if !deja {
        // Une session, un appareil : le nouvel abonnement remplace l'ancien.
        let anciens = memoire.abonnements.iter().filter(|(_, (e, _))| *e == moi.empreinte).map(|(a, _)| a.clone());
        for endpoint in anciens.collect::<Vec<_>>() {
            s.noter(&mut memoire, Ligne::Desabonne { endpoint }).await?;
        }
        s.noter(&mut memoire, Ligne::Abonne { empreinte: moi.empreinte, abonnement }).await?;
    }
    Ok(StatusCode::NO_CONTENT)
}

/// Lit `bytes=debut-fin`. Safari demande toujours les vidéos par morceaux.
fn morceau(demande: &str, taille: usize) -> Option<(usize, usize)> {
    let (debut, fin) = demande.strip_prefix("bytes=")?.split_once('-')?;
    let dernier = taille.checked_sub(1)?;
    let (debut, fin) = match (debut, fin) {
        ("", n) => (taille.saturating_sub(n.parse().ok()?), dernier),
        (d, "") => (d.parse().ok()?, dernier),
        (d, f) => (d.parse().ok()?, f.parse::<usize>().ok()?.min(dernier)),
    };
    (debut <= fin).then_some((debut, fin))
}

async fn media(State(s): State<Serveur>, Path(nom): Path<String>, entetes: HeaderMap) -> Result<Response, Erreur> {
    let absent = Erreur(StatusCode::NOT_FOUND, "Fichier introuvable.");
    if !nom_valide(&nom) {
        return Err(absent);
    }
    let contenu = Bytes::from(s.journal.reprendre_media(&nom).await?.ok_or(absent)?);
    let taille = contenu.len();
    let demande = entetes.get(header::RANGE).and_then(|v| v.to_str().ok());
    let mut reponse = match demande.and_then(|d| morceau(d, taille)) {
        Some((debut, fin)) => {
            let place = format!("bytes {debut}-{fin}/{taille}");
            (StatusCode::PARTIAL_CONTENT, [(header::CONTENT_RANGE, place)], contenu.slice(debut..=fin)).into_response()
        }
        None => contenu.into_response(),
    };
    let genre = nom.split_once('.').and_then(|(_, s)| genre(s)).unwrap_or("application/octet-stream");
    let h = reponse.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static(genre));
    h.insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("private, max-age=31536000, immutable"));
    h.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    Ok(reponse)
}

async fn direct(State(s): State<Serveur>, demande: WebSocketUpgrade) -> Response {
    demande.max_message_size(32 * 1024).on_upgrade(move |prise| suivre(s, prise))
}

fn trame(message: &VersApp) -> Trame {
    Trame::text(serde_json::to_string(message).expect("message lisible"))
}

/// Une connexion ouverte : elle dure tant que l'application est là.
async fn suivre(s: Serveur, mut prise: WebSocket) {
    // Le navigateur ne peut pas mettre le jeton dans un en-tête : il arrive dans le premier message.
    let premier = tokio::time::timeout(Duration::from_secs(10), prise.recv()).await;
    let Ok(Some(Ok(Trame::Text(texte)))) = premier else { return };
    let Ok(VersServeur::Entrer { jeton }) = serde_json::from_str(&texte) else { return };
    let (envoi, mut reception) = channel(128);
    let moi = {
        let mut m = s.memoire.lock().await;
        match m.sessions.get(&empreinte(&jeton)).cloned() {
            Some((moi, expire)) if expire > maintenant() => {
                m.presents.entry(moi.clone()).or_default().push(envoi.clone());
                for contact in m.contacts(&moi) {
                    m.dire(&contact, &VersApp::Present { numero: moi.clone(), en_ligne: true });
                    // Ce qui attendait est maintenant reçu.
                    if let Err(e) = s.marquer(&mut m, &contact, &moi, Etat::Recu).await {
                        eprintln!("journal : {e}");
                    }
                }
                moi
            }
            _ => {
                drop(m);
                let _ = prise.send(trame(&VersApp::Refuse("Reconnecte-toi.".into()))).await;
                return;
            }
        }
    };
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
                            if let Ok(demande) = serde_json::from_str(&texte) {
                                if let Err(Erreur(_, raison)) = ecouter(&s, &moi, demande).await {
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
    let mut m = s.memoire.lock().await;
    if let Some(appareils) = m.presents.get_mut(&moi) {
        appareils.retain(|e| !e.same_channel(&envoi));
        if appareils.is_empty() {
            m.presents.remove(&moi);
            for contact in m.contacts(&moi) {
                m.dire(&contact, &VersApp::Present { numero: moi.clone(), en_ligne: false });
            }
        }
    }
}

async fn ecouter(s: &Serveur, moi: &str, demande: VersServeur) -> Result<(), Erreur> {
    match demande {
        VersServeur::Envoyer { a, contenu } => s.poster(moi, &a, contenu).await?,
        VersServeur::Lu { de } => {
            let mut memoire = s.memoire.lock().await;
            s.marquer(&mut memoire, &de, moi, Etat::Lu).await?;
        }
        VersServeur::Ecrit { a } => s.memoire.lock().await.dire(&a, &VersApp::Ecrit { de: moi.into() }),
        VersServeur::Entrer { .. } => {}
    }
    Ok(())
}

fn routes(serveur: Serveur, page: &str) -> Router {
    Router::new()
        .route("/inscription", post(inscription))
        .route("/connexion", post(connexion))
        .route("/deconnexion", post(deconnexion))
        .route("/profils/{numero}", get(profil))
        .route("/conversations", get(conversations))
        .route("/messages/{numero}", get(messages))
        .route("/media", post(deposer).layer(DefaultBodyLimit::max(TAILLE_MAX)))
        .route("/media/{nom}", get(media))
        .route("/push", get(cle_push).post(abonner))
        .route("/direct", any(direct))
        .route("/sante", get(|| async { "ok" }))
        .with_state(serveur)
        .fallback_service(ServeDir::new(page))
}

#[tokio::main]
async fn main() -> Resultat<()> {
    let reglage = |nom: &str, defaut: &str| std::env::var(nom).unwrap_or_else(|_| defaut.into());
    let journal = match std::env::var("DATABASE_URL") {
        Ok(adresse) => Journal::postgres(&adresse).await?,
        Err(_) => Journal::dossier(&reglage("PALABRE_DONNEES", "palabre-donnees")).await?,
    };
    let serveur = Palabre::ouvrir(journal).await?;
    // Un hébergeur donne le port ; sinon, le serveur reste sur cet ordinateur.
    let adresse = match std::env::var("PORT") {
        Ok(port) => format!("0.0.0.0:{port}"),
        Err(_) => reglage("PALABRE_ADRESSE", "127.0.0.1:3002"),
    };
    let ecoute = tokio::net::TcpListener::bind(&adresse).await?;
    println!("Palabre : http://{adresse}");
    axum::serve(ecoute, routes(serveur, &reglage("PALABRE_PAGE", "docs/palabre"))).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures_util::{SinkExt, StreamExt};
    use std::future::IntoFuture;
    use tokio_tungstenite::tungstenite::Message as Brut;

    type Lien = tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;
    const AWA: &str = "+243810000001";
    const BEN: &str = "+243810000002";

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

    async fn essayer(journal: Journal) {
        let ecoute = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let ici = ecoute.local_addr().unwrap().to_string();
        let serveur = Palabre::ouvrir(journal).await.unwrap();
        tokio::spawn(axum::serve(ecoute, routes(serveur.clone(), "rien")).into_future());
        let http = reqwest::Client::builder().no_proxy().build().unwrap();
        let mut jetons = Vec::new();
        for (numero, nom) in [("0810000001", "Awa"), (BEN, "Ben"), ("+243810000003", "Zoé")] {
            let corps = Inscription { numero: numero.into(), nom: nom.into(), mot_de_passe: "motdepasse".into() };
            let envoi = || http.post(format!("http://{ici}/inscription")).json(&corps).send();
            jetons.push(envoi().await.unwrap().json::<Session>().await.unwrap().jeton);
            assert_eq!(envoi().await.unwrap().status(), 409);
        }
        let lire = |chemin: String, qui: usize| http.get(format!("http://{ici}{chemin}")).bearer_auth(&jetons[qui]).send();
        let trouve: Profil = lire("/profils/0810000002".into(), 0).await.unwrap().json().await.unwrap();
        assert_eq!(trouve, Profil { numero: BEN.into(), nom: "Ben".into() });
        assert_eq!(lire("/profils/0899999999".into(), 0).await.unwrap().status(), 404);

        let entrer = |qui: usize| {
            let (ici, jeton) = (ici.clone(), jetons[qui].clone());
            async move {
                let (mut lien, _) = tokio_tungstenite::connect_async(format!("ws://{ici}/direct")).await.unwrap();
                dire(&mut lien, VersServeur::Entrer { jeton }).await;
                assert_eq!(entendre(&mut lien).await, VersApp::Bienvenue);
                lien
            }
        };
        // Ben est absent : le message attend, puis il est reçu, puis lu.
        let mut awa = entrer(0).await;
        dire(&mut awa, VersServeur::Envoyer { a: BEN.into(), contenu: Contenu::Texte("Salut 😀".into()) }).await;
        let VersApp::Message { avec, message } = entendre(&mut awa).await else { panic!() };
        assert_eq!((avec.nom.as_str(), message.etat), ("Ben", Etat::Envoye));
        let mut ben = entrer(1).await;
        assert_eq!(entendre(&mut awa).await, VersApp::Present { numero: BEN.into(), en_ligne: true });
        assert_eq!(entendre(&mut awa).await, VersApp::Etat { avec: BEN.into(), etat: Etat::Recu });
        let attente: Vec<Conversation> = lire("/conversations".into(), 1).await.unwrap().json().await.unwrap();
        assert_eq!((attente[0].avec.nom.as_str(), attente[0].non_lus), ("Awa", 1));
        dire(&mut ben, VersServeur::Lu { de: AWA.into() }).await;
        assert_eq!(entendre(&mut awa).await, VersApp::Etat { avec: BEN.into(), etat: Etat::Lu });
        dire(&mut ben, VersServeur::Ecrit { a: AWA.into() }).await;
        assert_eq!(entendre(&mut awa).await, VersApp::Ecrit { de: BEN.into() });

        // Un son : seul un genre connu passe, et Safari peut le lire par morceaux.
        let depot = |genre: &'static str| {
            http.post(format!("http://{ici}/media")).bearer_auth(&jetons[1]).header("Content-Type", genre).body("0123456789").send()
        };
        assert_eq!(depot("text/html").await.unwrap().status(), 415);
        let d: Depot = depot("audio/mp4").await.unwrap().json().await.unwrap();
        let bout = http.get(format!("http://{ici}/media/{}", d.media)).header("Range", "bytes=2-4").send().await.unwrap();
        assert_eq!((bout.status().as_u16(), bout.headers()["content-range"].to_str().unwrap()), (206, "bytes 2-4/10"));
        assert_eq!(bout.text().await.unwrap(), "234");
        dire(&mut ben, VersServeur::Envoyer { a: AWA.into(), contenu: Contenu::Audio { media: d.media, secondes: 3 } }).await;
        assert!(matches!(entendre(&mut awa).await, VersApp::Message { message, .. } if message.etat == Etat::Recu));
        dire(&mut ben, VersServeur::Envoyer { a: AWA.into(), contenu: Contenu::Photo { media: "../x".into() } }).await;
        assert!(matches!(entendre(&mut ben).await, VersApp::Message { .. }));
        assert!(matches!(entendre(&mut ben).await, VersApp::Refuse(_)));

        // Zoé ne voit rien de tout cela, et un faux jeton est refusé.
        let chez_zoe: Vec<Conversation> = lire("/conversations".into(), 2).await.unwrap().json().await.unwrap();
        assert!(chez_zoe.is_empty());
        let faux = http.get(format!("http://{ici}/conversations")).bearer_auth("faux").send().await.unwrap();
        assert_eq!(faux.status(), 401);

        // Après dix mots de passe faux, même le bon est refusé.
        let entrer = |mdp: &str| {
            let corps = Connexion { numero: AWA.into(), mot_de_passe: mdp.into() };
            http.post(format!("http://{ici}/connexion")).json(&corps).send()
        };
        assert_eq!(entrer("motdepasse").await.unwrap().status(), 200);
        for _ in 0..10 {
            assert_eq!(entrer("au hasard").await.unwrap().status(), 401);
        }
        assert_eq!(entrer("motdepasse").await.unwrap().status(), 429);
    }

    async fn relire(journal: Journal) {
        let serveur = Palabre::ouvrir(journal).await.unwrap();
        let m = serveur.memoire.lock().await;
        assert_eq!(m.comptes.len(), 3);
        let fil = &m.fils[&paire(AWA, BEN)];
        assert_eq!((fil.len(), fil[0].etat, m.dernier_id), (2, Etat::Lu, 2));
    }

    #[tokio::test]
    async fn en_memoire() {
        essayer(Journal::Memoire(Default::default())).await;
    }

    #[tokio::test]
    async fn dans_un_dossier() {
        let dossier = std::env::temp_dir().join(format!("palabre-{}", hasard(8)));
        let chemin = dossier.to_str().unwrap();
        essayer(Journal::dossier(chemin).await.unwrap()).await;
        relire(Journal::dossier(chemin).await.unwrap()).await;
        std::fs::remove_dir_all(dossier).unwrap();
    }

    /// Lancé seulement si `PALABRE_ESSAI_POSTGRES` donne l'adresse d'une base vide.
    #[tokio::test]
    async fn dans_postgres() {
        if let Ok(adresse) = std::env::var("PALABRE_ESSAI_POSTGRES") {
            essayer(Journal::postgres(&adresse).await.unwrap()).await;
            relire(Journal::postgres(&adresse).await.unwrap()).await;
        }
    }

    #[test]
    fn decoupe_les_morceaux() {
        assert_eq!(morceau("bytes=0-1", 10), Some((0, 1)));
        assert_eq!(morceau("bytes=5-", 10), Some((5, 9)));
        assert_eq!(morceau("bytes=-3", 10), Some((7, 9)));
        assert_eq!(morceau("bytes=20-", 10), None);
    }
}
