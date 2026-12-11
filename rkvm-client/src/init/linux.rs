use rkvm_input::linux::writer::WriterUInput;
use rkvm_input::linux::usb::Usb;
use rkvm_input::writer::{DeviceWriter, EventWriter};

use rkvm_net::abs::{AbsAxis, AbsInfo};
use rkvm_net::bus::BusType;
use rkvm_net::event::Event;
use rkvm_net::key::Key;
use rkvm_net::property::Property;
use rkvm_net::rel::RelAxis;

use crate::client::Error;
use crate::config::Output;
use crate::connection::{init_config, init_stream};
use crate::stream::Stream;

use async_trait::async_trait;
use std::collections::{HashMap, HashSet};
use std::ffi::CString;
use std::io;
use std::path::Path;
use tokio::io::BufStream;

pub enum WriterLinux {
    UInput(WriterUInput),
    Usb(Usb),
}

#[async_trait]
impl DeviceWriter for WriterLinux {
    async fn create_device(&mut self, id: usize, name: &CString, bus_type: BusType, vendor: u16, product: u16, version: u16, rel: HashSet<RelAxis>, abs: HashMap<AbsAxis, AbsInfo>, keys: HashSet<Key>, properties: HashSet<Property>, delay: Option<i32>, period: Option<i32>) -> Result<(), io::Error>{
        match self {
            WriterLinux::UInput(w) => w.create_device(id, name, bus_type, vendor, product, version, rel, abs, keys, properties, delay, period).await,
           WriterLinux::Usb(w) => w.create_device(id, name, bus_type, vendor, product, version, rel, abs, keys, properties, delay, period).await,
        }
    }
    async fn destroy_device(&mut self, id: usize) -> Result<(), io::Error> {
        match self {
            WriterLinux::UInput(w) => w.destroy_device(id).await,
            WriterLinux::Usb(w) => w.destroy_device(id).await,
        }
    }
}
#[async_trait]
impl EventWriter for WriterLinux {
    async fn event(&mut self, id: usize, event: Event) -> Result<(), io::Error> {
        match self {
            WriterLinux::UInput(w) => w.event(id, event).await,
            WriterLinux::Usb(w) => w.event(id, event).await,
        }
    }
}

pub async fn init<P: AsRef<Path> + ?Sized>(config_path: &P) -> Result<(BufStream<Stream>,WriterLinux),Error> {
    let config = init_config(config_path).await?;
    let stream = init_stream(&config).await?;
    let writer = match config.output {
        Output::Usb(usb) => WriterLinux::Usb(Usb::new(usb.udc, usb.vendor_id, usb.product_id, usb.manufacturer, usb.product, usb.serial_number).await?),
        Output::Uinput => WriterLinux::UInput(WriterUInput::new()),
    };
    Ok((stream, writer))
}
