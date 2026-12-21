mod client;
mod remote;
mod local;

pub use client::Client;
pub use remote::RemoteClient;
pub use local::LocalClient;

use rkvm_net::LedState;
use std::net::SocketAddr;

pub enum ClientEvent {
    Connected{idx: usize, client: Client},
    Disconnected{idx: usize, addr: SocketAddr},
    LedsUpdate{idx: usize, leds: LedState},
}