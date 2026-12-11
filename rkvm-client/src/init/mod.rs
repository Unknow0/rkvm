#[cfg(target_os="linux")]
mod linux;
#[cfg(target_os="linux")]
pub use linux::init;

#[cfg(all(target_os="windows",feature="windows-service"))]
mod windows_service;
#[cfg(all(target_os="windows",feature="windows-service"))]
pub use windows_service::init;

#[cfg(all(target_os="windows",not(feature="windows-service")))]
mod windows;
#[cfg(all(target_os="windows",not(feature="windows-service")))]
pub use windows::init;

use std::fs::{rename, OpenOptions};
use std::io::{stdout, BufWriter};
use std::path::Path;

use tracing_subscriber::{fmt, Registry,EnvFilter};
use tracing_subscriber::fmt::time::LocalTime;
use tracing_subscriber::prelude::*;

pub fn tracing<P: AsRef<Path>>(log_level: &String, log_file: &Option<P>) {
    let filter = EnvFilter::new(log_level);
    if let Some(path) = log_file {
        let path = path.as_ref();
        // rotate log
        for i in (1..10).rev() {
            let old = format!("{}.{}", path.display(), i);
            let old = Path::new(&old);
            if old.exists() {
                let new = format!("{}.{}", path.display(), i + 1);
                let _ = rename(&old, &new);
            }
        }

        if path.exists() {
            let new = format!("{}.1", path.display());
            let _ = rename(path, &new);
        }
        let file = OpenOptions::new().create(true).append(true).open(path).unwrap();
        let fmt_layer = fmt::layer().with_ansi(false).with_timer(LocalTime::rfc_3339()).with_writer(move || BufWriter::new(file.try_clone().unwrap()));
        let registry = Registry::default().with(filter).with(fmt_layer);
        tracing::subscriber::set_global_default(registry).unwrap();
    } else {
        let fmt_layer = fmt::layer().with_writer(stdout).without_time();
        let registry = Registry::default().with(filter).with(fmt_layer);
        tracing::subscriber::set_global_default(registry).unwrap();
    }
}