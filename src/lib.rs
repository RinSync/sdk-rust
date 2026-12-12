//! Experimental event envelope model; authentication is a separate layer.
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub version: String,
    pub id: String,
    pub origin: String,
    pub audience: String,
    #[serde(rename = "type")]
    pub event_type: String,
    pub data: Map<String, Value>,
}

impl Event {
    pub fn validate(&self) -> bool {
        let origin = |s: &str| url::Url::parse(s).is_ok_and(|u|
            u.scheme() == "https" && u.host_str().is_some() && u.username().is_empty()
            && u.password().is_none() && u.origin().ascii_serialization() == s);
        let mut chars = self.event_type.bytes();
        self.version == "0.1" && !self.id.is_empty() && self.id.len() <= 256
            && origin(&self.origin) && origin(&self.audience)
            && self.event_type.len() <= 128
            && chars.next().is_some_and(|c| c.is_ascii_lowercase())
            && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || b"_.-".contains(&c))
    }
}

pub mod client;
pub use client::{BotClient,QueuedEvent,SendMessage,SendReceipt};
