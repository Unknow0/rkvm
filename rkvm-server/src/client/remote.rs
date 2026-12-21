use rkvm_net::{LedState, ClientMessage, ServerMessage};
use rkvm_net::message::Message;

use std::io;
use std::net::SocketAddr;
use std::time:: Instant;
use tokio::task::JoinHandle;
use tokio::io::{split, AsyncWriteExt, BufStream, WriteHalf, ReadHalf};
use tokio::time;
use tokio::sync::mpsc::{channel, Receiver, Sender};
use tracing::Instrument;

use crate::server::ClientError;
use crate::client::ClientEvent;
use crate::stream::Stream;

pub struct RemoteClient {
    sender: Sender<ServerMessage>,
    task: JoinHandle<Result<(),ClientError>>,
    pub leds: LedState,
}

impl RemoteClient {
    pub fn new(idx: usize, addr: SocketAddr, stream: BufStream<Stream>, leds: LedState, client_tx: Sender<ClientEvent>) -> Self {
        let (sender, receiver) = channel(16);
        let (r, w) = split(stream);
        let task = tokio::spawn(async move {
            let r = tokio::select!(
                r = RemoteClient::writer(receiver, w) => r,
                r = RemoteClient::reader(idx, client_tx.clone(), r) => r,
            );
            let _ = client_tx.send(ClientEvent::Disconnected{idx: idx,addr: addr}).await;
            match r {
                Ok(()) => tracing::info!("Disconnected"),
                Err(ref err) => tracing::error!("Disconnected: {}", err),
            };
            r
        }.in_current_span());
        RemoteClient { sender: sender, task: task, leds: leds }
    }

    pub async fn send(&self, update: ServerMessage) -> Result<(),ClientError> {
        self.sender.send(update).await.map_err(|_| ClientError::Io(io::Error::new(io::ErrorKind::BrokenPipe, "Client disconnected")))
    }

    async fn writer(mut receiver: Receiver<ServerMessage>, mut stream: WriteHalf<BufStream<Stream>>) -> Result<(), ClientError> {
        let mut interval = time::interval(rkvm_net::PING_INTERVAL);
        loop {
            let update = tokio::select! {
                // Make sure pings have priority.
                // The client could time out otherwise.
                biased;

                _ = interval.tick() => Some(ServerMessage::Ping),
                recv = receiver.recv() => recv,
            };

            let update = match update {
                Some(update) => update,
                None => break,
            };

            let start = Instant::now();
            rkvm_net::timeout(rkvm_net::WRITE_TIMEOUT, async {
                update.encode(&mut stream).await?;
                stream.flush().await?;

                Ok(())
            })
            .await?;
            tracing::trace!(duration = ?start.elapsed(), "Wrote an update");
            if matches!(update, ServerMessage::Ping) {
                
            }
        }

        Ok(())
    }
    async fn reader(idx: usize, client_tx: Sender<ClientEvent>, mut stream: ReadHalf<BufStream<Stream>>) -> Result<(), ClientError> {
        loop {
            // we should at least receive a ping every PING_INTERVAL else we assume the client left
            let response = time::timeout(rkvm_net::PING_INTERVAL + rkvm_net::READ_TIMEOUT, ClientMessage::decode(&mut stream))
                .await
                .map_err(|_| ClientError::Io(io::Error::new(io::ErrorKind::TimedOut,"Ping timeout")))?
                .map_err(ClientError::Io)?;
            
            match response {
                ClientMessage::Pong => {},
                ClientMessage::LedUpdate(leds) => {
                    let _ = client_tx.send(ClientEvent::LedsUpdate { idx: idx, leds }).await;
                }
            }
        }
    }
}

impl Drop for RemoteClient {
    fn drop(&mut self) {
        self.task.abort();
    }
}