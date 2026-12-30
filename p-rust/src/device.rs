//! Phone features: photos, notifications, location, sharing.
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};

use crate::http::Response;

/// A photo kept by the app. Only its name goes through Rust: the image stays on the phone.
/// It can be stored with `save`, shown with `photo` and sent with `Request::photo`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Photo {
    pub id: String,
}

/// A recorded sound, a video or a picked document, kept by the app.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Media {
    pub id: String,
    /// For example `audio/mp4` or `video/mp4`.
    pub mime: String,
    /// Length of a recorded sound, in seconds.
    #[serde(default)]
    pub seconds: u32,
    /// The name of a document, such as `quote.pdf`. Empty for the rest.
    #[serde(default)]
    pub name: String,
    /// The size of the file, in bytes. Zero if unknown.
    #[serde(default)]
    pub size: u64,
}

/// A file picked just before the phone closed the app. See `App::picked`.
#[derive(Clone, Debug, PartialEq)]
pub enum Picked {
    Photo(Photo),
    Media(Media),
}

impl Picked {
    pub(crate) fn read(json: &[u8]) -> Option<Self> {
        serde_json::from_slice(json).map(Picked::Media).or_else(|_| serde_json::from_slice(json).map(Picked::Photo)).ok()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Position {
    pub latitude: f64,
    pub longitude: f64,
    /// Error radius, in metres.
    pub accuracy: f64,
}

/// A notification. A new notification replaces the one with the same `id`.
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

    /// Shows the notification later, even if the app is closed. Android may
    /// delay it a little to save battery, and forgets it if the phone restarts.
    pub fn after_seconds(mut self, seconds: u32) -> Self {
        self.delay = seconds;
        self
    }
}

/// A request made to the phone.
#[derive(Clone, Debug, PartialEq)]
pub enum Device {
    TakePhoto,
    PickPhoto,
    PickVideo,
    PickFile,
    /// Starts recording the microphone.
    Record,
    StopRecord,
    CancelRecord,
    DeletePhoto(Photo),
    Notify(Notification),
    CancelNotification(u32),
    /// Asks permission for notifications sent by a server.
    SubscribePush(String),
    /// Downloads a new version of the app and installs it.
    Install(String),
    Locate,
    Share(String),
    Open(String),
    Copy(String),
    Vibrate,
    /// Deletes every photo and media kept by the app.
    ClearFiles,
    /// The page of this app in the settings of the phone.
    OpenSettings,
    /// Waits, in milliseconds.
    Wait(u32),
    Connect { name: String, url: String },
    Emit { name: String, text: String },
    Disconnect(String),
    /// Asks permission for the microphone, without recording.
    AllowMicrophone,
    /// Starts the sound of a voice call. `servers` is the JSON list of ICE servers.
    Call { offer: bool, servers: String },
    CallSignal(String),
    MuteCall(bool),
    CallSpeaker(bool),
    HangUp,
    Ring(crate::call::Ring),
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
            Device::Install(url) => json!({ "kind": "install", "url": url }),
            Device::Locate => json!({ "kind": "locate" }),
            Device::Share(text) => json!({ "kind": "share", "text": text }),
            Device::Open(url) => json!({ "kind": "open", "url": url }),
            Device::Copy(text) => json!({ "kind": "copy", "text": text }),
            Device::Vibrate => json!({ "kind": "vibrate" }),
            Device::ClearFiles => json!({ "kind": "clear_files" }),
            Device::OpenSettings => json!({ "kind": "open_settings" }),
            Device::Wait(delay) => json!({ "kind": "wait", "delay": delay }),
            Device::Connect { name, url } => json!({ "kind": "connect", "name": name, "url": url }),
            Device::Emit { name, text } => json!({ "kind": "emit", "name": name, "text": text }),
            Device::Disconnect(name) => json!({ "kind": "disconnect", "name": name }),
            Device::AllowMicrophone => json!({ "kind": "allow_microphone" }),
            Device::Call { offer, servers } => json!({ "kind": "call", "offer": offer, "servers": servers }),
            Device::CallSignal(text) => json!({ "kind": "call_signal", "text": text }),
            Device::MuteCall(on) => json!({ "kind": "mute_call", "on": on }),
            Device::CallSpeaker(on) => json!({ "kind": "call_speaker", "on": on }),
            Device::HangUp => json!({ "kind": "hang_up" }),
            Device::Ring(ring) => json!({ "kind": "ring", "ring": match ring {
                crate::call::Ring::Incoming => "incoming",
                crate::call::Ring::Outgoing => "outgoing",
                crate::call::Ring::Off => "off",
            } }),
        };
        json["id"] = Value::from(id);
        json.to_string()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Error {
    /// The user refused the permission.
    Denied,
    /// The user went back.
    Cancelled,
    /// This device cannot do it, or not now.
    Unavailable,
    /// The permission is missing from `permissions`, in Cargo.toml.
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

/// Keeps letters and digits, and encodes the rest as in a web address.
pub(crate) fn encode(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}
