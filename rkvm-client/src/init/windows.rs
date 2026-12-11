use rkvm_input::windows::writer_simple::WriterWindowsSimple;
use rkvm_input::windows::writer::WriterWindows;

use crate::client::Error;
use crate::connection::{init_config, init_stream};
use crate::stream::Stream;

use std::path::Path;
use tokio::io::BufStream;

pub async fn init<P: AsRef<Path> + ?Sized>(config_path: &P) -> Result<(BufStream<Stream>, WriterWindows),Error> {
    let config = init_config(config_path).await?;
    let stream = init_stream(&config).await?;
    let writer = WriterWindows::new(WriterWindowsSimple::new());
    Ok((stream, writer))
}
