use rkvm_input::writer::EventWriter;
use rkvm_net::event::Event;
use rkvm_net::ServerMessage;

use async_trait::async_trait;
use std::io::Error;
use tokio::sync::mpsc::Sender;

pub struct ClientWriter {
    sender: Sender<ServerMessage>,
}

impl ClientWriter {
    pub fn new(sender: Sender<ServerMessage>) -> Self {
        ClientWriter { sender: sender }
    }
}

#[async_trait]
impl EventWriter for ClientWriter {
    async fn event(&mut self, id: usize, event: Event) -> Result<(), Error> {
            tracing::debug!("Forward {:?}", event);
            if let Err(e) = self.sender.send(ServerMessage::Event {id, event}).await {
                tracing::warn!("Failed to send update to client {:?}", e);
            }
            Ok(())
    }
}
