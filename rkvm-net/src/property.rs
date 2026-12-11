use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub enum Property {
    Pointer,
    Direct,
    ButtonPad,
    SemiMt,
    TopButtonPad,
    PointingStick,
    Accelerometer,
    PressurePad,
}