use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub enum BusType {
    Pci,
    IsaPnp,
    Usb,
    Hil,
    Bluetooth,
    Virtual,
    Isa,
    I8042,
    XtKbd,
    Rs232,
    GamePort,
    ParPort,
    Amiga,
    Adb,
    I2c,
    Host,
    Gsc,
    Atari,
    Spi,
    Rmi,
    Cec,
    IntelIshtp,
    AmdSfh,
    Sdw,
}