pub mod test;

pub mod control;
pub mod levitation;
pub mod powertrain;
pub mod propulsion;
pub mod thermal;
pub mod traits;

use std::fmt;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum Telegram {
    BarcodeSensor(propulsion::barcode_sensor::BarcodeSensor),
    OffsetSensor(levitation::offset_sensor::OffsetSensor),
    Command(control::CommandTelegram),
}

impl fmt::Display for Telegram {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Telegram::BarcodeSensor(s) => write!(
                f, "[BarcodeSensor] id={}, position={:.2}, velocity={}",
                s.sensor_id, s.position, s.velocity
            ),
            Telegram::OffsetSensor(s) => write!(
                f, "[OffsetSensor] id={}, offset={:.2}",
                s.id, s.offset
            ),
            Telegram::Command(cmd) => write!(f, "[Command] {:?}", cmd),
        }
    }
}