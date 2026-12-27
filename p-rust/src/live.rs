//! Real-time connections (WebSocket): the server can talk to the app whenever it wants.
use crate::http::Response;
use serde::de::DeserializeOwned;

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// The connection is ready: you can send.
    Open,
    Message(String),
    /// The connection is cut. To resume it, call `connect` again after a moment.
    Closed,
}

impl Event {
    /// The received message, read as JSON. `None` for other events.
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
