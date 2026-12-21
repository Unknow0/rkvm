use rkvm_net::{LedState, Update};
use rkvm_net::message::Message;

use std::io;
use std::net::SocketAddr;
use std::time:: Instant;
use tokio::task::JoinHandle;
use tokio::io::{AsyncWriteExt, BufStream};
use tokio::time;
use tokio::sync::mpsc::{channel, Receiver, Sender};
use tracing::Instrument;

use crate::server::ClientError;
use crate::client::ClientEvent;
use crate::stream::Stream;

pub struct RemoteClient {
    sender: Sender<Update>,
    task: JoinHandle<Result<(),ClientError>>,
    client_tx: Sender<ClientEvent>,
    pub leds: LedState,
}

impl RemoteClient {
    pub fn new(idx: usize, addr: SocketAddr, stream: BufStream<Stream>, leds: LedState, client_tx: Sender<ClientEvent>) -> Self {
        let (sender, receiver) = channel(16);
        let tx= client_tx.clone();
        let task = tokio::spawn(async move {
            let r = RemoteClient::run(receiver, stream).await;
            let _ = client_tx.send(ClientEvent::Disconnected{idx: idx,addr: addr}).await;
            match r {
                Ok(()) => tracing::info!("Disconnected"),
                Err(ref err) => tracing::error!("Disconnected: {}", err),
            };
            r
        }.in_current_span());
        RemoteClient { sender: sender, task: task, client_tx: tx, leds: leds }
    }

    pub async fn send(&self, update: Update) -> Result<(),ClientError> {
        self.sender.send(update).await.map_err(|_| ClientError::Io(io::Error::new(io::ErrorKind::BrokenPipe, "Client disconnected")))
    }

    async fn run(mut receiver: Receiver<Update>, mut stream: BufStream<Stream>) -> Result<(), ClientError> {
        let mut interval = time::interval(rkvm_net::PING_INTERVAL);
        loop {
            let update = tokio::select! {
                // Make sure pings have priority.
                // The client could time out otherwise.
                biased;

                _ = interval.tick() => Some(Update::Ping),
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
            if matches!(update, Update::Ping) {
                let response = time::timeout(rkvm_net::READ_TIMEOUT, Update::decode(&mut stream))
                    .await
                    .map_err(|_| ClientError::Io(io::Error::new(io::ErrorKind::TimedOut,"Ping timeout")))?
                    .map_err(ClientError::Io)?;
                
                match response {
                    Update::Pong => {}
                    _ => {
                        return Err(ClientError::Io(io::Error::new(
                            io::ErrorKind::InvalidData,
                            "Unexpected update from client",
                        ))); 
                    }
                }
            }
        }

        Ok(())
    }
}

impl Drop for RemoteClient {
    fn drop(&mut self) {
        self.task.abort();
    }
}