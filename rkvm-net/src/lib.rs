// This is not really public API.
#![allow(async_fn_in_trait)]

pub mod abs;
pub mod auth;
pub mod bus;
pub mod event;
pub mod key;
pub mod message;
pub mod property;
pub mod rel;
pub mod sync;
pub mod version;

use crate::abs::{AbsAxis, AbsInfo};
use crate::auth::AuthResponse;
use crate::bus::BusType;
use crate::event::Event;
use crate::key::Key;
use crate::property::Property;
use crate::rel::RelAxis;

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::ffi::CString;
use std::future::Future;
use std::io::{Error, ErrorKind};
use std::time::Duration;
use tokio::time;

pub const PING_INTERVAL: Duration = Duration::from_secs(1);

// Message read timeout (does not apply to updates, only auth negotiation and replies).
pub const READ_TIMEOUT: Duration = Duration::from_millis(500);

// Message write timeout (applies to all messages).
pub const WRITE_TIMEOUT: Duration = Duration::from_millis(500);

// TLS negotiation timeout.
pub const TLS_TIMEOUT: Duration = Duration::from_millis(500);

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct ClientStart {
    pub auth: AuthResponse,
    pub leds: LedState,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone, Copy)]
pub struct LedState {
    pub num_lock: bool,
    pub caps_lock: bool,
    pub scroll_lock: bool,
}

impl LedState {
    pub fn set(&mut self, leds: &LedState) {
        self.num_lock = leds.num_lock;
        self.caps_lock = leds.caps_lock;
        self.scroll_lock = leds.scroll_lock;
    }
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub enum ServerMessage {
    CreateDevice {
        id: usize,
        name: CString,
        bus_type: BusType,
        vendor: u16,
        product: u16,
        version: u16,
        rel: HashSet<RelAxis>,
        abs: HashMap<AbsAxis, AbsInfo>,
        keys: HashSet<Key>,
        properties: HashSet<Property>,
        delay: Option<i32>,
        period: Option<i32>,
    },
    DestroyDevice {
        id: usize,
    },
    Event {
        id: usize,
        event: Event,
    },
    Ping,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub enum ClientMessage {
    State{leds: LedState},
    Pong,
}

pub async fn timeout<T: Future<Output = Result<U, Error>>, U>(
    duration: Duration,
    future: T,
) -> Result<U, Error> {
    time::timeout(duration, future)
        .await
        .map_err(|_| Error::new(ErrorKind::TimedOut, "Message timeout"))?
}


#[cfg(test)]
mod test {
    use super::message::Message;
    use super::*;

    #[tokio::test]
    async fn pong_is_not_empty() {
        let mut data = Vec::new();
        ClientMessage::Pong.encode(&mut data).await.unwrap();

        assert!(!data.is_empty());
    }
}
