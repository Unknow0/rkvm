use rkvm_net::{LedState, ServerMessage};
use rkvm_input::writer::{DeviceWriter, EventWriter};

use crate::server::ClientError;

#[cfg(target_os = "linux")]
use rkvm_input::linux::writer::WriterUInput;
#[cfg(target_os = "windows")]
use rkvm_input::windows::writer_simple::WriterWindowsSimple;

pub struct LocalClient {
    #[cfg(target_os = "linux")]
    writer: WriterUInput,
    #[cfg(target_os = "windows")]
    writer: WriterWindowsSimple,
    pub leds: LedState,
}

impl LocalClient {
    #[cfg(target_os = "linux")]
    pub fn new(registry: rkvm_input::linux::registry::Registry) -> Self {
        let mut writer= WriterUInput::new();
        writer.set_registry(registry);
        LocalClient { writer: writer, leds: rkvm_input::led_state() }
    }

    #[cfg(target_os = "windows")]
    pub fn new() -> Self {
        let writer = WriterWindowsSimple::new();
        LocalClient { writer: writer, leds: rkvm_input::led_state() }
    }
    
    pub async fn send(&mut self, update: ServerMessage) -> Result<(), ClientError> {
        match update {
            ServerMessage::CreateDevice {
                id,
                ref name,
                bus_type,
                vendor,
                product,
                version,
                ref rel,
                ref abs,
                ref keys,
                ref properties,
                delay,
                period,
            } => self.writer.create_device(id, name, bus_type, vendor, product, version, rel.clone(), abs.clone(), keys.clone(), properties.clone(), delay, period)
                    .await.map_err(ClientError::Io),
            ServerMessage::Event { id, event } => self.writer.event(id, event).await.map_err(ClientError::Io),
            ServerMessage::DestroyDevice { id } => self.writer.destroy_device(id).await.map_err(ClientError::Io),
            _ => Ok(()),
        }
    }
}