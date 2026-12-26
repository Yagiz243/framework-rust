//! Les fonctions du téléphone : photos, notifications, position, partage.
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};

use crate::http::Response;

/// Une photo gardée par l'application. Seul son nom passe par Rust : l'image reste sur le téléphone.
/// Elle peut être enregistrée avec `save`, affichée avec `photo` et envoyée avec `Request::photo`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Photo {
    pub id: String,
}

/// Un son enregistré, une vidéo ou un document choisi, gardé par l'application.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Media {
    pub id: String,
    /// Par exemple `audio/mp4` ou `video/mp4`.
    pub mime: String,
    /// Durée d'un son enregistré, en secondes.
    #[serde(default)]
    pub seconds: u32,
    /// Le nom d'un document, comme `devis.pdf`. Vide pour le reste.
    #[serde(default)]
    pub name: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Position {
    pub latitude: f64,
    pub longitude: f64,
    /// Rayon d'erreur, en mètres.
    pub accuracy: f64,
}

/// Une notification. Une nouvelle notification remplace celle qui a le même `id`.
#[derive(Clone, Debug, PartialEq)]
pub struct Notification {
    pub id: u32,
    pub title: String,
    pub body: String,
    pub delay: u32,
}

impl Notification {
    pub fn new(id: u32, title: impl Into<String>, body: impl Into<String>) -> Self {
        Notification { id, title: title.into(), body: body.into(), delay: 0 }
    }

    /// Affiche la notification plus tard, même si l'application est fermée. Android peut la
    /// retarder un peu pour économiser la batterie, et l'oublie si le téléphone redémarre.
    pub fn after_seconds(mut self, seconds: u32) -> Self {
        self.delay = seconds;
        self
    }
}

/// Une demande faite au téléphone.
#[derive(Clone, Debug, PartialEq)]
pub enum Device {
    TakePhoto,
    PickPhoto,
    PickVideo,
    PickFile,
    /// Commence à enregistrer le micro.
    Record,
    StopRecord,
    CancelRecord,
    DeletePhoto(Photo),
    Notify(Notification),
    CancelNotification(u32),
    /// Demande l'accord pour les notifications envoyées par un serveur.
    SubscribePush(String),
    Locate,
    Share(String),
    Open(String),
    Copy(String),
    Vibrate,
    /// Attend, en millisecondes.
    Wait(u32),
    Connect { name: String, url: String },
    Emit { name: String, text: String },
    Disconnect(String),
}

impl Device {
    pub(crate) fn to_json(&self, id: u32) -> String {
        let mut json = match self {
            Device::TakePhoto => json!({ "kind": "take_photo" }),
            Device::PickPhoto => json!({ "kind": "pick_photo" }),
            Device::PickVideo => json!({ "kind": "pick_video" }),
            Device::PickFile => json!({ "kind": "pick_file" }),
            Device::Record => json!({ "kind": "record" }),
            Device::StopRecord => json!({ "kind": "stop_record" }),
            Device::CancelRecord => json!({ "kind": "cancel_record" }),
            Device::DeletePhoto(photo) => json!({ "kind": "delete_photo", "photo": photo.id }),
            Device::Notify(n) => json!({
                "kind": "notify", "notification": n.id, "title": n.title, "body": n.body, "delay": n.delay,
            }),
            Device::CancelNotification(n) => json!({ "kind": "cancel_notification", "notification": n }),
            Device::SubscribePush(key) => json!({ "kind": "subscribe_push", "key": key }),
            Device::Locate => json!({ "kind": "locate" }),
            Device::Share(text) => json!({ "kind": "share", "text": text }),
            Device::Open(url) => json!({ "kind": "open", "url": url }),
            Device::Copy(text) => json!({ "kind": "copy", "text": text }),
            Device::Vibrate => json!({ "kind": "vibrate" }),
            Device::Wait(delay) => json!({ "kind": "wait", "delay": delay }),
            Device::Connect { name, url } => json!({ "kind": "connect", "name": name, "url": url }),
            Device::Emit { name, text } => json!({ "kind": "emit", "name": name, "text": text }),
            Device::Disconnect(name) => json!({ "kind": "disconnect", "name": name }),
        };
        json["id"] = Value::from(id);
        json.to_string()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Error {
    /// L'utilisateur a refusé l'autorisation.
    Denied,
    /// L'utilisateur est revenu en arrière.
    Cancelled,
    /// Cet appareil ne peut pas le faire, ou pas maintenant.
    Unavailable,
    /// L'autorisation manque dans `permissions`, dans Cargo.toml.
    NotDeclared,
}

pub(crate) fn result<T: DeserializeOwned>(response: Response) -> Result<T, Error> {
    match response.status {
        200 => serde_json::from_str(&response.body).map_err(|_| Error::Unavailable),
        403 => Err(Error::Denied),
        499 => Err(Error::Cancelled),
        501 => Err(Error::NotDeclared),
        _ => Err(Error::Unavailable),
    }
}

/// Garde les lettres et les chiffres, et code le reste comme dans une adresse web.
pub(crate) fn encode(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}
