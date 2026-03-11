pub mod test;

pub mod control;
pub mod levitation;
pub mod powertrain;
pub mod propulsion;
pub mod thermal;
pub mod traits;

#[derive(serde::Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum Telegram {
    BarcodeSensor(propulsion::barcode_sensor::BarcodeSensor),
    OffsetSensor(levitation::offset_sensor::OffsetSensor),
}