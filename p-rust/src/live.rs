//! Connexions en temps réel (WebSocket) : le serveur peut parler à l'application quand il veut.
use crate::http::Response;
use serde::de::DeserializeOwned;

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// La connexion est prête : on peut envoyer.
    Open,
    Message(String),
    /// La connexion est coupée. Pour la reprendre, rappelle `connect` après un moment.
    Closed,
}

impl Event {
    /// Le message reçu, lu comme du JSON. `None` pour les autres événements.
    pub fn json<T: DeserializeOwned>(&self) -> Option<T> {
        match self {
            Event::Message(text) => serde_json::from_str(text).ok(),
            _ => None,
        }
    }

    pub(crate) fn from(response: Response) -> Self {
        match response.status {
            1 => Event::Open,
            2 => Event::Message(response.body),
            _ => Event::Closed,
        }
    }
}
