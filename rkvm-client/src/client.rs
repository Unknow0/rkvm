use rkvm_input::writer::{DeviceWriter};
use rkvm_net::message::Message;
use rkvm_net::version::Version;
use rkvm_net::Update;

use async_trait::async_trait;
use std::io;
use std::time::Instant;
use thiserror::Error;
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt};
use tokio::time;
use tokio_rustls::rustls;


#[derive(Error, Debug)]
pub enum Error {
    #[error("Network error: {0}")]
    Network(io::Error),
    #[error("Io error: {0}")]
    Io(#[from] io::Error),
    #[error(transparent)]
    RustlsPem(#[from] rustls::pki_types::pem::Error),
    #[error(transparent)]
    Rustls(#[from] rustls::Error),
    #[error("Toml error: {0}")]
    Toml(#[from] toml::de::Error),
    #[cfg(target_os="windows")]
    #[error("Windows API error: {0}")]
    Windows(#[from] windows::core::Error),
    #[cfg(all(target_os="windows",feature="windows-service"))]
    #[error("Windows Service error: {0}")]
    WindowsService(#[from] windows_service::Error),
    #[allow(dead_code)]
    #[error("Incompatible server version (got {server}, expected {client})")]
    Version { server: Version, client: Version },
    #[allow(dead_code)]
    #[error("Invalid password")]
    Auth,
}

pub async fn run<R,W,H>(reader: &mut R, writer: &mut W, mut handler: H) -> Result<(), Error> 
    where
        R: AsyncRead + Send + Unpin,
        W: RkvmWriter + Send,
        H: DeviceWriter {

    let mut start = Instant::now();

    let timeout_duration = rkvm_net::PING_INTERVAL + rkvm_net::READ_TIMEOUT;

    loop {
        let update = match time::timeout(timeout_duration, Update::decode(reader)).await {
            Err(_) => Err(Error::Network(io::Error::new(io::ErrorKind::TimedOut, "Ping timeout"))),
            Ok(res) => res.map_err(Error::Network)
        }?;

        let duration = start.elapsed();
        tracing::debug!(duration = ?duration, "received {:?}", update);
        start = Instant::now();

        match update {
            Update::CreateDevice { id,name, bus_type,vendor,product,version,rel,abs,keys,properties,delay,period,} => {
                handler.create_device(id, &name, bus_type, vendor, product, version, rel, abs, keys, properties, delay, period).await?;
                tracing::info!(id = %id, name = ?name, vendor = %vendor, product = %product, version = %version, "Created new device");
            }
            Update::DestroyDevice { id } => {
                handler.destroy_device(id).await?;
                tracing::info!(id = %id, "Destroyed device");
            }
            Update::Event { id, event } => {
                handler.event(id, event).await?;
                tracing::trace!(id = %id, "Wrote an event to device");
            }
            Update::Ping => {
                writer.send(Update::Pong).await?;
                let duration = start.elapsed();
                tracing::debug!(?duration, "Sent pong");
            }
            Update::Pong => {}
        }
    }
}

#[async_trait]
pub trait RkvmWriter {
    async fn send(&mut self, update: Update) -> Result<(), Error>;
}

#[async_trait]
impl<W> RkvmWriter for W
where
    W: AsyncWrite + Unpin + Send,
{
    async fn send(&mut self, update: Update) -> Result<(), Error> {
        update.encode(self).await?;
        self.flush().await?;
        Ok(())
    }
}
