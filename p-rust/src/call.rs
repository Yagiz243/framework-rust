//! Voice calls between two people. The sound goes straight from one phone to the other (WebRTC).
//! Your server only carries a few texts from one app to the other: the signals.
use crate::live;

/// What the phone does while someone waits for an answer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ring {
    /// Someone calls: the ringtone of the phone, and vibration.
    Incoming,
    /// The other phone rings: the usual tone in the earpiece.
    Outgoing,
    Off,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// Send this text to the other person, who gives it to `Ctx::call_signal`.
    Signal(String),
    /// Both people can hear each other.
    Connected,
    /// The sound is lost for good, or this device cannot make calls.
    Failed,
}

impl Event {
    pub(crate) fn from(event: live::Event) -> Self {
        match event {
            live::Event::Open => Event::Connected,
            live::Event::Message(text) => Event::Signal(text),
            live::Event::Closed => Event::Failed,
        }
    }
}
