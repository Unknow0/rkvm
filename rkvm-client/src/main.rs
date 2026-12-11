mod client;
mod init;
#[cfg(any(target_os="linux",not(feature="windows-service")))]
mod connection;
#[cfg(any(target_os="linux",not(feature="windows-service")))]
mod config;
#[cfg(any(target_os="linux",not(feature="windows-service")))]
mod stream;

use clap::Parser;
use std::path::PathBuf;
use std::io::Error;
use std::process::ExitCode;

use tokio::io::split;
use tokio::signal;
#[cfg(target_os="linux")]
use tokio::signal::unix::{self, SignalKind};

#[derive(Parser)]
#[structopt(name = "rkvm-client", about = "The rkvm client application")]
struct Args {
    #[clap(help = "Path to configuration file")]
    config_path: PathBuf,
    #[clap(long, default_value = "info", help = "log filter")]
    log_level: String,
    #[clap(long, help = "output file for the logs")]
    log_file: Option<PathBuf>,
}

#[cfg(target_os="linux")]
async fn shutdown_signal() -> Result<(), Error> {
    let mut terminate = unix::signal(SignalKind::terminate())?;
    tokio::select! {
        result = signal::ctrl_c() => result,
        _ = terminate.recv() => Ok(()),
    }
}

#[cfg(target_os="windows")]
async fn shutdown_signal() -> Result<(), Error> {
    signal::ctrl_c().await
}

#[tokio::main]
async fn main() -> ExitCode {
    let args = Args::parse();
    client::init_tracing(&args.log_level, &args.log_file);

    let (stream,writers) = match init::init(&args.config_path).await {
        Ok(result) => result,
        Err(err) => {
            tracing::error!("Error Failed to init: {}", err);
            return ExitCode::FAILURE;
        }
    };

    let (mut r, mut w) = split(stream);
    tokio::select! {
        result = client::run(&mut r, &mut w, writers) => {
            if let Err(err) = result {
                tracing::error!("Error: {}", err);
                return ExitCode::FAILURE;
            }
        }
        result = shutdown_signal() => {
            if let Err(err) = result {
                tracing::error!("Error setting up signal handler: {}", err);
                return ExitCode::FAILURE;
            }

            tracing::info!("Exiting on signal");
        }
    }

    ExitCode::SUCCESS
}

