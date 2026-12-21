use rkvm_net::{LedState, ServerMessage};
use rkvm_net::key::{Key, Keyboard};

use std::io;

use crate::server::ClientError;
use crate::client::local::LocalClient;
use crate::client::remote::RemoteClient;

pub enum Client {
    Local(LocalClient),
    Remote(RemoteClient),
    Reserved,
    Connecting,
}

impl Client {
    pub fn is_connected(&self) -> bool {
        match self {
            Client::Local(_) => true,
            Client::Remote(_) => true,
            Client::Reserved => false,
            Client::Connecting => true,
        }
    }

    pub fn set_leds(&mut self, leds: &LedState) {
        match self {
                Client::Local(local) => local.leds.set(leds),
                Client::Remote(remote) => remote.leds.set(leds),
                _ => {},
        }
    }

    pub fn update_leds(&mut self, key: &Key, down: &bool) -> Option<LedState> {
        if *down {
            match self {
                Client::Local(local) => update_leds(&mut local.leds, &key),
                Client::Remote(remote) => update_leds(&mut remote.leds, &key),
                Client::Reserved => None,
                Client::Connecting => None,
            }
        }else {
            None
        }
    }

    pub async fn send(&mut self, update: ServerMessage) -> Result<(), ClientError> {
        match self {
            Client::Local(local) => local.send(update).await,
            Client::Remote(remote) => remote.send(update).await,
            Client::Reserved => Err(ClientError::Io(io::Error::new(io::ErrorKind::BrokenPipe, "Client disconnected"))),
            Client::Connecting => Err(ClientError::Io(io::Error::new(io::ErrorKind::BrokenPipe, "Client connecting"))),
        }
    }

    pub fn leds(&self) -> Result<LedState,ClientError> {
        match self {
            Client::Local(local) => Ok(local.leds),
            Client::Remote(remote) => Ok(remote.leds),
            Client::Reserved => Err(ClientError::Io(io::Error::new(io::ErrorKind::BrokenPipe, "Client disconnected"))),
            Client::Connecting => Err(ClientError::Io(io::Error::new(io::ErrorKind::BrokenPipe, "Client connecting"))),
        }
    }
}

fn update_leds(leds: &mut LedState, key: &Key) -> Option<LedState> {
    if let Key::Key(key) = key {
        match key {
            Keyboard::NumLock => {
                leds.num_lock=!leds.num_lock;
                Some(*leds)
            }
            Keyboard::CapsLock => {
                leds.caps_lock=!leds.caps_lock;
                Some(*leds)
            }
            Keyboard::ScrollLock => {
                leds.scroll_lock=!leds.scroll_lock;
                Some(*leds)
            }
            _ => None
        }
    } else {
        None
    }
}