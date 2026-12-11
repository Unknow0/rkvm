use crate::client::Error;
use crate::config::Config;
use crate::stream::Stream;

use rkvm_net::message::Message;
use rkvm_net::auth::{AuthStatus, AuthChallenge};
use rkvm_net::ClientStart;
use rkvm_net::version::Version;

use std::net::IpAddr;
use std::sync::Arc;
use std::path::Path;
use tokio::fs;
use tokio::io::{AsyncWriteExt, BufStream};
use tokio::net::TcpStream;
use tokio_rustls::rustls::pki_types::pem::PemObject;
use tokio_rustls::rustls::pki_types::{CertificateDer, ServerName};
use tokio_rustls::rustls::{ClientConfig, RootCertStore};
use tokio_rustls::TlsConnector;

pub async fn init_config<P: AsRef<Path> + ?Sized> (path: &P) -> Result<Config,Error> {
    let config = fs::read_to_string(path).await?;
    let config = toml::from_str::<Config>(&config)?;
    return Ok(config);
}

async fn configure_tls(certificate: &Path) -> Result<TlsConnector, Error> {
    let certificate = fs::read(certificate).await?;

    let mut store = RootCertStore::empty();
    for certificate in CertificateDer::pem_slice_iter(&certificate) {
        store.add(certificate?)?;
    }

    let config = Arc::new(ClientConfig::builder().with_root_certificates(store).with_no_client_auth(),);

    Ok(config.into())
}

async fn connect(hostname: &ServerName<'_>, port: u16) -> Result<TcpStream,Error> {
    // Intentionally don't impose any timeout for TCP connect.
    match hostname {
        ServerName::DnsName(name) => TcpStream::connect(&(name.as_ref(), port)).await,
        ServerName::IpAddress(address) => TcpStream::connect(&(IpAddr::from(*address), port)).await,
        _ => unimplemented!("Unhandled rustls ServerName variant: {:?}", hostname),
    }.map_err(Error::Network)
}

async fn create_stream(config: &Config) -> Result<BufStream<Stream>,Error> {
     let connector = match &config.certificate {
        Some(certificate) => Some(configure_tls(certificate).await?),
        None => {
            tracing::warn!("TLS is disabled, all traffic including keystrokes is sent unencrypted");
            None
        }
    };

    let stream = connect(&config.server.hostname, config.server.port).await?;
    tracing::info!("Connected to server");
    
    let stream = match connector {
        Some(connector)=> {
            let stream = rkvm_net::timeout(
                rkvm_net::TLS_TIMEOUT,
                connector.connect(config.server.hostname.clone(), stream),
            )
            .await
            .map_err(Error::Network)?;
            tracing::info!("TLS connected");
            Stream::Tls(stream)
        },
        None => {
            Stream::Tcp(stream)
        }
    };
    Ok(BufStream::with_capacity(1024, 1024, stream))
}

pub async fn init_stream(config: &Config) -> Result<BufStream<Stream>,Error> {
   
    let mut stream = create_stream(config).await?;

    rkvm_net::timeout(rkvm_net::WRITE_TIMEOUT, async {
        Version::CURRENT.encode(&mut stream).await?;
        stream.flush().await?;

        Ok(())
    })
    .await
    .map_err(Error::Network)?;

    let version = rkvm_net::timeout(rkvm_net::READ_TIMEOUT, Version::decode(&mut stream))
        .await
        .map_err(Error::Network)?;

    if version != Version::CURRENT {
        return Err(Error::Version {
            server: Version::CURRENT,
            client: version,
        });
    }

    let challenge = rkvm_net::timeout(rkvm_net::READ_TIMEOUT, AuthChallenge::decode(&mut stream))
        .await
        .map_err(Error::Network)?;

    let start = ClientStart{ auth: challenge.respond(&config.password), leds: rkvm_input::led_state() };
    rkvm_net::timeout(rkvm_net::WRITE_TIMEOUT, async {
        start.encode(&mut stream).await?;
        stream.flush().await?;

        Ok(())
    })
    .await
    .map_err(Error::Network)?;

    let status = rkvm_net::timeout(rkvm_net::READ_TIMEOUT, AuthStatus::decode(&mut stream))
        .await
        .map_err(Error::Network)?;

    match status {
        AuthStatus::Passed => {}
        AuthStatus::Failed => return Err(Error::Auth),
    }

    tracing::info!("Authenticated successfully");
    Ok(stream)
}
